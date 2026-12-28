// Copyright (C) 2026 Shirofune Security Co., Ltd.
//
// Unless explicitly acquired and licensed from Licensor under another license, the contents of this
// file are subject to the Reciprocal Public License ("RPL") Version 1.5, or subsequent versions as
// allowed by the RPL, and You may not copy or use this file in either source code or executable
// form, except in compliance with the terms and conditions of the RPL.
//
// All software distributed under the RPL is provided strictly on an "AS IS" basis, WITHOUT WARRANTY
// OF ANY KIND, EITHER EXPRESS OR IMPLIED, AND LICENSOR HEREBY DISCLAIMS ALL SUCH WARRANTIES,
// INCLUDING WITHOUT LIMITATION, ANY WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR
// PURPOSE, QUIET ENJOYMENT, OR NON-INFRINGEMENT. See the RPL for specific language governing rights
// and limitations under the RPL.

//! Vista+ (CIM repository 2.2). Read the two maps as a pair, follow only live index
//! children and locate each object by the record ID in its page directory. The index
//! has other paths to the same instances (KI/I, IR/R). They are not additional rows.
//! Format references: libyal/dtformats, Mandiant FLARE python-cim and Sootmark WMI.

use super::{Input, Issues};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

const PAGE: usize = 8192;
const MAX_MAP_PAGES: usize = 524_288;
const MAX_OBJECT: usize = 8 << 20;

type Result<T> = std::result::Result<T, String>;

/// Budgets for one repository. The minimums bound damaged or hostile input. A healthy server
/// repository can exceed a gigabyte, so each budget also grows with the file it applies to.
/// Input of a given size can then never use more than a fixed multiple of that size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Limits {
    /// Index pages to visit.
    pub index_pages: usize,
    /// Object locators to keep. Real indexes hold one per few hundred bytes.
    pub keys: usize,
    /// Object bytes to read, including repeated continuation pages.
    pub object_bytes: usize,
    /// Decoded classes and subscription-related instances kept until output.
    pub retained: usize,
}

impl Limits {
    pub fn new(objects_len: u64, index_len: u64) -> Self {
        let size = |n: u64| usize::try_from(n).unwrap_or(usize::MAX);
        Self {
            index_pages: size(index_len / PAGE as u64 + 1).max(32_768),
            keys: size(index_len / 64).max(200_000),
            object_bytes: size(objects_len.saturating_mul(2)).max(512 << 20),
            retained: size(objects_len.saturating_mul(2)).max(192 << 20),
        }
    }
}

/// A bounded cursor over a page, record or subregion. Offsets in one region must
/// never be able to read through into the next one.
pub(super) struct Bytes<'a>(pub &'a [u8]);

impl<'a> Bytes<'a> {
    pub fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let (data, rest) = self.0.split_at_checked(n).ok_or("truncated structure")?;
        self.0 = rest;
        Ok(data)
    }

    pub fn at(&self, offset: u32) -> Result<Self> {
        self.0
            .get(offset as usize..)
            .map(Self)
            .ok_or_else(|| "offset outside data region".into())
    }

    pub fn int<const N: usize>(&mut self) -> Result<[u8; N]> {
        self.take(N)?
            .try_into()
            .map_err(|_| "invalid integer".into())
    }

    pub fn byte(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }

    pub fn short(&mut self) -> Result<u16> {
        self.int().map(u16::from_le_bytes)
    }

    pub fn word(&mut self) -> Result<u32> {
        self.int().map(u32::from_le_bytes)
    }

    pub fn count(&mut self, limit: usize) -> Result<usize> {
        let n = self.word()? as usize;
        if n > limit {
            return Err(format!("count {n} exceeds {limit}"));
        }
        Ok(n)
    }

    pub fn block(&mut self) -> Result<()> {
        let n = self.word()?.checked_sub(4).ok_or("invalid block length")?;
        self.take(n as usize)?;
        Ok(())
    }
}

fn words(data: &[u8]) -> impl Iterator<Item = u32> + '_ {
    data.as_chunks::<4>()
        .0
        .iter()
        .copied()
        .map(u32::from_le_bytes)
}

#[derive(Debug, PartialEq, Eq)]
struct Map {
    generation: u32,
    pages: Vec<u32>,
    root: u32,
}

impl Map {
    fn read(b: &mut Bytes<'_>) -> Result<Self> {
        if b.word()? != 0xabcd {
            return Err("invalid mapping signature".into());
        }
        let generation = b.word()?;
        b.take(12)?; // transaction IDs and physical file size in pages
        let count = b.count(MAX_MAP_PAGES)?;
        let table = b.take(count * 24)?;
        // In the index map only, the used-space field of entry zero gives the root.
        let root = Bytes(table).at(12)?.word()?;
        let pages = words(table).step_by(6).map(|v| v & 0x3fff_ffff).collect();
        let n = b.count(MAX_MAP_PAGES)?;
        b.take(n * 4)?;
        if b.word()? != 0xdcba {
            return Err("invalid mapping footer".into());
        }
        Ok(Self {
            generation,
            pages,
            root,
        })
    }

    fn physical(&self, logical: u32) -> Result<u32> {
        self.pages
            .get(logical as usize)
            .copied()
            .filter(|&n| n != 0x3fff_ffff)
            .ok_or_else(|| format!("logical page {logical} is unmapped"))
    }
}

fn maps(path: &Path) -> Result<(Map, Map)> {
    let mut raw = Vec::new();
    const LIMIT: u64 = 32 << 20;
    File::open(path)
        .and_then(|file| file.take(LIMIT + 1).read_to_end(&mut raw))
        .map_err(|e| e.to_string())?;
    if raw.len() as u64 > LIMIT {
        return Err("mapping exceeds 32 MiB".into());
    }
    let mut data = Bytes(&raw);
    let objects = Map::read(&mut data)?;
    let index = Map::read(&mut data)?;
    if objects.generation != index.generation {
        return Err("mapping generations disagree".into());
    }
    Ok((objects, index))
}

/// Keep one page in memory per file. A sparse file is never sized into a buffer.
struct Pages {
    file: File,
    last: Option<u32>,
    data: Box<[u8; PAGE]>,
}

impl Pages {
    fn open(path: &Path) -> Result<Self> {
        let file = File::open(path).map_err(|e| format!("{}: {e}", super::basename(path)))?;
        Ok(Self {
            file,
            last: None,
            data: Box::new([0; PAGE]),
        })
    }

    fn len(&self) -> u64 {
        self.file.metadata().map_or(0, |m| m.len())
    }

    fn page(&mut self, physical: u32) -> Result<&[u8]> {
        if self.last != Some(physical) {
            self.last = None;
            self.file
                .seek(SeekFrom::Start(u64::from(physical) * PAGE as u64))
                .and_then(|_| self.file.read_exact(&mut self.data[..]))
                .map_err(|e| format!("cannot read physical page {physical}: {e}"))?;
            self.last = Some(physical);
        }
        Ok(&self.data[..])
    }
}

/// An object-bearing CD (class) or IL (instance) index path. The final three
/// decimal components identify the first page, the ID in its directory and size.
#[derive(Clone, Debug)]
pub(super) struct Key {
    pub path: String,
    pub index_page: u32,
    pub logical: u32,
    pub id: u32,
    pub size: u32,
    pub offset: Option<u64>,
}

impl Key {
    fn parse(path: String, index_page: u32) -> Result<Option<Self>> {
        let mut pieces = path.split('.');
        let name = pieces.next().unwrap_or_default();
        let parts: Vec<_> = name.split('/').collect();
        let expected: &[&str] = if name.contains("/CD_") {
            &["NS_", "CD_"]
        } else if name.contains("/IL_") {
            &["NS_", "CI_", "IL_"]
        } else {
            return Ok(None);
        };
        if parts.len() != expected.len()
            || parts.iter().zip(expected).any(|(value, prefix)| {
                !value
                    .strip_prefix(prefix)
                    .is_some_and(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
            })
        {
            return Err("unsupported key layout".into());
        }
        let mut number = || {
            pieces
                .next()
                .and_then(|s| s.parse::<u32>().ok())
                .ok_or("bad object locator")
        };
        let (logical, id, size) = (number()?, number()?, number()?);
        if pieces.next().is_some() || size == 0 || id == 0 {
            return Err("invalid object locator".into());
        }
        Ok(Some(Self {
            path,
            index_page,
            logical,
            id,
            size,
            offset: None,
        }))
    }

    // parse() verified the ASCII prefixes and their fixed-width name hashes.
    pub fn ns(&self) -> &str {
        &self.path[3..67]
    }
    pub fn class(&self) -> &str {
        &self.path[71..135]
    }
    pub fn definition(&self) -> bool {
        self.path.as_bytes()[69] == b'D'
    }
    pub fn record_id(&self) -> String {
        format!("{}.{}", self.logical, self.id)
    }
}

struct Node<'a> {
    children: &'a [u8],
    starts: Vec<u16>,
    parts: Vec<u16>,
    offsets: Vec<u16>,
    strings: &'a [u8],
}

impl<'a> Node<'a> {
    fn read(page: &'a [u8], logical: u32) -> Result<Self> {
        let mut data = Bytes(page);
        if data.word()? != 0xaccc || data.word()? != logical {
            return Err("wrong index page signature or identity".into());
        }
        data.take(8)?;
        let count = data.count(PAGE / 10)?;
        data.take(count * 4)?;
        let children = data.take((count + 1) * 4)?;
        let starts = Self::shorts(&mut data, count)?;
        let n = data.short()? as usize;
        let parts = Self::shorts(&mut data, n)?;
        let n = data.short()? as usize;
        // The final u16 after the offsets is the length of the strings,
        // not another string ID. Do not read through it into index slack.
        let offsets = Self::shorts(&mut data, n)?;
        let string_bytes = data.short()? as usize;
        Ok(Self {
            children,
            starts,
            parts,
            offsets,
            strings: data.take(string_bytes)?,
        })
    }

    fn shorts(bytes: &mut Bytes<'_>, n: usize) -> Result<Vec<u16>> {
        Ok(bytes
            .take(n * 2)?
            .as_chunks::<2>()
            .0
            .iter()
            .copied()
            .map(u16::from_le_bytes)
            .collect())
    }

    fn path(&self, start: u16) -> Result<String> {
        let (&n, ids) = self
            .parts
            .get(start as usize..)
            .and_then(|v| v.split_first())
            .ok_or("bad key start")?;
        if n == 0 || n > 16 {
            return Err("bad key component count".into());
        }
        let mut path = String::new();
        for &id in ids.get(..n as usize).ok_or("truncated key")? {
            let offset = *self.offsets.get(id as usize).ok_or("bad string number")? as usize;
            let s = self.strings.get(offset..).ok_or("bad string offset")?;
            if offset != 0 && self.strings[offset - 1] != 0 {
                return Err("index key points into the middle of a string".into());
            }
            let end = s
                .iter()
                .take(512)
                .position(|&c| c == 0)
                .ok_or("unterminated or oversized key part")?;
            if !s[..end].is_ascii() || path.len() + end > 1024 {
                return Err("unsupported index text".into());
            }
            if !path.is_empty() {
                path.push('/');
            }
            path.push_str(std::str::from_utf8(&s[..end]).map_err(|_| "invalid key text")?);
        }
        path.make_ascii_uppercase();
        Ok(path)
    }
}

fn index(file: &mut Pages, map: &Map, limits: Limits, issues: &mut Issues) -> Result<Vec<Key>> {
    let mut todo = vec![map.root];
    let mut visited = HashSet::from([map.root]);
    let mut keys = Vec::new();
    let mut identities = BTreeSet::new();
    let mut total = 0usize;
    while let Some(p) = todo.pop() {
        let parsed = map
            .physical(p)
            .and_then(|n| file.page(n))
            .and_then(|bytes| Node::read(bytes, p));
        let node = match parsed {
            Ok(node) => node,
            Err(e) if p == map.root => return Err(format!("INDEX.BTR root {p}: {e}")),
            Err(e) => {
                issues.add(format!("INDEX.BTR page {p}: {e}"));
                continue;
            }
        };
        for child in words(node.children).filter(|&c| c != 0 && c != u32::MAX) {
            if visited.len() >= limits.index_pages {
                issues.add("index traversal limit reached");
                break;
            }
            if visited.insert(child) {
                todo.push(child);
            } else {
                issues.add(format!("duplicate or cyclic index page {child}"));
            }
        }
        for &start in &node.starts {
            total += 1;
            if total > limits.keys.saturating_mul(3) || keys.len() == limits.keys {
                issues.add("index key limit reached");
                return Ok(keys);
            }
            match node.path(start).and_then(|s| Key::parse(s, p)) {
                Ok(Some(key)) => {
                    if identities.insert((key.logical, key.id)) {
                        keys.push(key);
                    } else {
                        issues.add(format!("duplicate object locator {}", key.record_id()));
                    }
                }
                Ok(None) => (),
                Err(e) => issues.add(format!("INDEX.BTR page {p}, key {start}: {e}")),
            }
        }
    }
    Ok(keys)
}

pub(super) struct Store {
    objects: Pages,
    data: Map,
    left: usize,
    pub limits: Limits,
    pub mapping: String,
    pub generation: u32,
}

/// The object map and index map describe one snapshot. Never combine parts of two files.
pub(super) struct Mapping {
    pub name: String,
    data: Map,
    index: Map,
}

impl Mapping {
    pub fn generations(input: &Input, issues: &mut Issues) -> Result<BTreeMap<u32, Vec<Self>>> {
        if input.path.is_none() {
            return Err("missing OBJECTS.DATA".into());
        }
        if input.index.is_none() {
            return Err("missing INDEX.BTR".into());
        }
        if input.mappings.is_empty() {
            return Err("missing MAPPING1.MAP to MAPPING3.MAP".into());
        }
        let mut generations = BTreeMap::<u32, Vec<Self>>::new();
        for path in &input.mappings {
            let name = super::basename(path);
            match maps(path) {
                Ok((data, index)) => {
                    let pairs = generations.entry(data.generation).or_default();
                    // Identical copies are common and do not warrant a second traversal.
                    if !pairs.iter().any(|m| m.data == data && m.index == index) {
                        pairs.push(Self { name, data, index });
                    }
                }
                // The generation of an unreadable map is unknown, so it may have been the
                // newest. The selected one could then lack recent objects: report a gap.
                Err(e) => issues.add(format!("{name}: invalid or unsupported mapping: {e}")),
            }
        }
        Ok(generations)
    }
}

impl Store {
    pub fn open(input: &Input, mapping: Mapping, issues: &mut Issues) -> Result<(Self, Vec<Key>)> {
        let objects = Pages::open(input.path.as_deref().ok_or("missing OBJECTS.DATA")?)?;
        let mut tree = Pages::open(input.index.as_deref().ok_or("missing INDEX.BTR")?)?;
        let limits = Limits::new(objects.len(), tree.len());
        let mut keys = index(&mut tree, &mapping.index, limits, issues)?;
        if keys.is_empty() {
            return Err("index has no supported object locators".into());
        }
        keys.sort_by_key(|k| (!k.definition(), k.logical, k.id));
        Ok((
            Self {
                objects,
                generation: mapping.data.generation,
                data: mapping.data,
                mapping: mapping.name,
                left: limits.object_bytes,
                limits,
            },
            keys,
        ))
    }

    /// Probing the deferred instances in a contested mapping must not use up the
    /// selected inventory's read budget. Each pass is still bounded independently.
    pub fn probe<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        let remaining = self.left;
        let result = f(self);
        self.left = remaining;
        result
    }

    pub fn read(&mut self, key: &mut Key) -> Result<Vec<u8>> {
        let n = key.size as usize;
        if n > MAX_OBJECT {
            return Err("object exceeds 8 MiB".into());
        }
        self.left = self
            .left
            .checked_sub(n)
            .ok_or("object read limit exceeded")?;
        let physical = self.data.physical(key.logical)?;
        let page = self.objects.page(physical)?;
        let at = object_offset(page, key.id, key.size)?;
        key.offset = Some(u64::from(physical) * PAGE as u64 + at as u64);
        let mut data = page[at..PAGE.min(at + n)].to_vec();
        let mut next = key.logical;
        let mut seen = HashSet::new();
        if data.len() < n {
            seen.insert(physical);
        }
        while data.len() < n {
            next = next.checked_add(1).ok_or("page number overflow")?;
            let physical = self.data.physical(next)?;
            if !seen.insert(physical) {
                return Err("repeated physical continuation page".into());
            }
            let continuation = self.objects.page(physical)?;
            data.extend_from_slice(&continuation[..PAGE.min(n - data.len())]);
        }
        Ok(data)
    }
}

/// The directory ends in a zero entry. A matching ID alone is insufficient:
/// a damaged index may point into the directory or into a different object.
fn object_offset(page: &[u8], id: u32, size: u32) -> Result<usize> {
    let entries = page.as_chunks::<16>().0;
    let end = entries
        .iter()
        .position(|row| row[..4] == [0; 4])
        .ok_or("unterminated object directory")?;
    let directory = &entries[..end];
    let mut target = None;
    for row in directory {
        let mut entry = Bytes(row);
        if entry.word()? != id {
            continue;
        }
        let offset = entry.word()? as usize;
        if target.is_some() {
            return Err("ambiguous record ID on object page".into());
        }
        if offset < (end + 1) * 16 || offset >= PAGE || entry.word()? != size {
            return Err("invalid object directory offset or size".into());
        }
        target = Some(offset);
    }
    let offset = target.ok_or("record ID absent from object page")?;
    for row in directory {
        let mut entry = Bytes(row);
        if entry.word()? == id {
            continue;
        }
        let other = entry.word()? as usize;
        let len = entry.word()? as usize;
        if other >= (end + 1) * 16
            && other < PAGE
            && other < offset.saturating_add(size as usize)
            && offset < other.saturating_add(len)
        {
            return Err("overlapping objects on page".into());
        }
    }
    Ok(offset)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn budgets_grow_with_the_repository_files() {
        let workstation = Limits::new(36 << 20, 6 << 20);
        assert_eq!(
            workstation,
            Limits {
                index_pages: 32_768,
                keys: 200_000,
                object_bytes: 512 << 20,
                retained: 192 << 20,
            }
        );
        // Microsoft describes server repositories of up to 1.5 GB as healthy. Real files
        // decode to under one byte per byte of OBJECTS.DATA.
        let (objects, index) = (1536u64 << 20, 400u64 << 20);
        let server = Limits::new(objects, index);
        assert!(server.object_bytes as u64 >= 2 * objects);
        assert!(server.retained as u64 >= 2 * objects);
        assert!(server.index_pages as u64 > index / PAGE as u64);
        assert!(server.keys as u64 >= index / 64);
        assert_eq!(Limits::new(u64::MAX, u64::MAX).object_bytes, usize::MAX);
    }
}
