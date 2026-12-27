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

//! `parse-file thumbcache`: Explorer's thumbnail caches (`thumbcache_*.db` in
//! `AppData\Local\Microsoft\Windows\Explorer`) from Windows Vista through Windows 11. One row per
//! cached entry, and with `--extract` each entry's image as Windows stored it.
//!
//! - A cache file (`thumbcache_16.db` … `thumbcache_2560.db`, `_sr`, `_wide`, `_exif`,
//!   `_wide_alternate`, `_custom_stream`): `CMMM`, the format version (20 Vista, 21 Windows 7,
//!   30 Windows 8, 31 Windows 8.1, 32 Windows 10 and 11), the cache type, and the offsets of the
//!   first entry and of the free space. Each entry is `CMMM`, its size, the 64-bit cache ID
//!   (Windows Search's `System.ThumbnailCacheId` of the file), the sizes of its identifier string,
//!   padding and data, from version 30 the thumbnail's width and height, and CRC-64 checksums of
//!   its data and of its header. Version 20 also keeps the file's extension.
//! - `thumbcache_idx.db`: `IMMM` and a hash table of fixed-size slots, each a cache ID, flags and
//!   the offset of the entry in each cache file (-1 when that cache has none). Version 20 also
//!   keeps a FILETIME, the last modification time of the thumbnail's source file.
//!
//! The format follows Joachim Metz's libwtcdb documentation and Eric Kutcher's Thumbcache Viewer;
//! the version 30 and later cache header (first entry at offset 16) and the checksums were checked
//! on caches written by Windows.

use crate::cli::{ThumbcacheOptions, ThumbcacheOutputType};
use crate::color::JunteiColor;
use crate::powershell_history::parts;
use crate::progress;
use crate::util::{self, check_output, error_msg, fmt_num, p, p_label};
use indicatif::ProgressBar;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::ops::Range;
use std::path::{Path, PathBuf};

/// Parse errors printed; the rest are only counted.
const MAX_PRINTED_ERRORS: usize = 20;
/// The index keeps 32-bit offsets, so no cache file Windows reads is larger than 4 GiB.
const MAX_CACHE_SIZE: u64 = 1 << 32;
/// Windows grows the index by its slot count; 64 MiB holds about a million slots.
const MAX_INDEX_SIZE: u64 = 64 << 20;
/// Entries read from one cache file, walked and carved together.
const MAX_ENTRIES: usize = 1_000_000;
/// The longest identifier string shown, in bytes (Windows writes a few dozen).
const MAX_IDENTIFIER: usize = 64 * 1024;
/// The cache file header: signature, version, cache type and three 32-bit values.
const FILE_HEADER: usize = 24;
const CACHE_SIGNATURE: &[u8; 4] = b"CMMM";
const INDEX_SIGNATURE: &[u8; 4] = b"IMMM";
/// An index slot's offset of a cache without the entry.
const NOT_CACHED: u32 = u32::MAX;
/// The CRC-64 polynomial of the entry checksums (reflected), the value `thumbcache.dll`'s table
/// holds at index 128.
const CRC_POLY: u64 = 0x92C6_4265_D321_39A4;
static CRC_TABLE: [u64; 256] = crc_table();

/// `thumbcache_*.db`: the names `-d`, `auto-parse` and disk-image staging select.
pub fn is_thumbcache_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower
        .strip_prefix("thumbcache_")
        .and_then(|rest| rest.strip_suffix(".db"))
        .is_some_and(|middle| !middle.is_empty())
}

fn is_index_name(name: &str) -> bool {
    name.eq_ignore_ascii_case("thumbcache_idx.db")
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

// --- format versions ------------------------------------------------------------------------

/// The format versions Windows Vista through Windows 11 write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Version {
    Vista,
    Seven,
    Eight,
    EightOne,
    Ten,
}

impl Version {
    fn new(number: u32) -> Result<Self, String> {
        match number {
            20 => Ok(Self::Vista),
            21 => Ok(Self::Seven),
            30 => Ok(Self::Eight),
            31 => Ok(Self::EightOne),
            32 => Ok(Self::Ten),
            26 | 28 => Err(format!(
                "format version {number} (a Windows 8 pre-release) is not supported"
            )),
            _ => Err(format!(
                "format version {number} is not supported (Windows Vista through Windows 11 write 20, 21, 30, 31 and 32)"
            )),
        }
    }

    fn number(self) -> u32 {
        match self {
            Self::Vista => 20,
            Self::Seven => 21,
            Self::Eight => 30,
            Self::EightOne => 31,
            Self::Ten => 32,
        }
    }

    fn written_by(self) -> &'static str {
        match self {
            Self::Vista => "Windows Vista",
            Self::Seven => "Windows 7",
            Self::Eight => "Windows 8",
            Self::EightOne => "Windows 8.1",
            Self::Ten => "Windows 10 or 11",
        }
    }

    /// Versions 20 and 21: the cache header keeps the first entry's offset at 12, and the index
    /// its signature at 0.
    fn early(self) -> bool {
        matches!(self, Self::Vista | Self::Seven)
    }

    /// The caches by type number: the `<name>` of `thumbcache_<name>.db`, and the order of the
    /// offsets in an index slot.
    fn caches(self) -> &'static [&'static str] {
        match self {
            Self::Vista | Self::Seven => &["32", "96", "256", "1024", "sr"],
            Self::Eight => &["16", "32", "48", "96", "256", "1024", "sr", "wide", "exif"],
            Self::EightOne => &[
                "16",
                "32",
                "48",
                "96",
                "256",
                "1024",
                "1600",
                "sr",
                "wide",
                "exif",
                "wide_alternate",
            ],
            Self::Ten => &[
                "16",
                "32",
                "48",
                "96",
                "256",
                "768",
                "1280",
                "1920",
                "2560",
                "sr",
                "wide",
                "exif",
                "wide_alternate",
                "custom_stream",
            ],
        }
    }

    fn cache_name(self, cache_type: usize) -> String {
        self.caches()
            .get(cache_type)
            .map_or_else(|| format!("type {cache_type}"), |name| (*name).to_owned())
    }

    /// The size of a cache entry's header, ending with its header checksum.
    fn entry_header(self) -> usize {
        match self {
            Self::Seven => 48,
            _ => 56,
        }
    }

    fn slot_size(self) -> usize {
        match self {
            Self::Vista => 40,
            Self::Seven => 32,
            Self::Eight => 56,
            Self::EightOne => 64,
            Self::Ten => 72,
        }
    }

    /// Where the index's slots start, where the version fixes it.
    fn index_header(self) -> Option<usize> {
        match self {
            Self::Vista | Self::Seven => Some(24),
            Self::EightOne => Some(120),
            Self::Ten => Some(144),
            // Windows 8.0's header size is not documented: the slots end the file.
            Self::Eight => None,
        }
    }
}

// --- checksums ------------------------------------------------------------------------------

const fn crc_table() -> [u64; 256] {
    let mut table = [0u64; 256];
    let mut i = 0;
    while i < 256 {
        let mut crc = i as u64;
        let mut bit = 0;
        while bit < 8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ CRC_POLY
            } else {
                crc >> 1
            };
            bit += 1;
        }
        table[i] = crc;
        i += 1;
    }
    table
}

fn crc64(mut crc: u64, bytes: &[u8]) -> u64 {
    for &byte in bytes {
        crc = CRC_TABLE[((crc ^ u64::from(byte)) & 0xFF) as usize] ^ (crc >> 8);
    }
    crc
}

/// The header checksum: the header up to the checksum itself, starting from all ones.
fn header_checksum(header: &[u8]) -> u64 {
    crc64(u64::MAX, &header[..header.len() - 8])
}

/// The data checksum: the first 1,024 bytes, and for longer data, XORed with it, a second CRC of
/// the first 4 bytes of every 400 after them.
fn data_checksum(data: &[u8]) -> u64 {
    if data.len() <= 1024 {
        return crc64(0, data);
    }
    let first = crc64(0, &data[..1024]);
    let second = data[1024..]
        .chunks(400)
        .fold(0, |crc, chunk| crc64(crc, &chunk[..chunk.len().min(4)]));
    first ^ second
}

// --- bytes ----------------------------------------------------------------------------------

fn u16_le(data: &[u8], at: usize) -> Option<u16> {
    data.get(at..at.checked_add(2)?)
        .map(|b| u16::from_le_bytes([b[0], b[1]]))
}

fn u16_be(data: &[u8], at: usize) -> Option<u16> {
    data.get(at..at.checked_add(2)?)
        .map(|b| u16::from_be_bytes([b[0], b[1]]))
}

fn u32_le(data: &[u8], at: usize) -> Option<u32> {
    data.get(at..at.checked_add(4)?)
        .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

fn u32_be(data: &[u8], at: usize) -> Option<u32> {
    data.get(at..at.checked_add(4)?)
        .map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
}

fn u64_le(data: &[u8], at: usize) -> Option<u64> {
    data.get(at..at.checked_add(8)?).map(|b| {
        let mut bytes = [0u8; 8];
        bytes.copy_from_slice(b);
        u64::from_le_bytes(bytes)
    })
}

/// A value inside a header already checked to be long enough.
fn u32_at(data: &[u8], at: usize) -> u32 {
    u32_le(data, at).unwrap_or_default()
}

fn u64_at(data: &[u8], at: usize) -> u64 {
    u64_le(data, at).unwrap_or_default()
}

fn utf16(bytes: &[u8]) -> String {
    let units: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|b| u16::from_le_bytes(*b))
        .collect();
    String::from_utf16_lossy(&units)
}

fn all_zero(bytes: &[u8]) -> bool {
    bytes.iter().all(|&b| b == 0)
}

/// The file's bytes: mapped when the operating system allows it, read otherwise.
enum Mapped {
    Map(memmap2::Mmap),
    Read(Vec<u8>),
}

impl Mapped {
    fn bytes(&self) -> &[u8] {
        match self {
            Mapped::Map(map) => map,
            Mapped::Read(data) => data,
        }
    }
}

fn open(path: &Path, limit: u64) -> Result<Mapped, Unparsed> {
    let failed = |e: io::Error| Unparsed::Failed(e.to_string());
    let file = File::open(path).map_err(failed)?;
    let size = file.metadata().map_err(failed)?.len();
    if size == 0 {
        return Ok(Mapped::Read(Vec::new()));
    }
    if size > limit {
        return Err(Unparsed::NotACache(format!(
            "the file is {} and the limit is {}",
            util::size_display(size),
            util::size_display(limit)
        )));
    }
    let length = usize::try_from(size)
        .map_err(|_| Unparsed::Failed("the file is too large for this platform".into()))?;
    // SAFETY: this parser operates on immutable evidence copies. The backing file must not be
    // modified or truncated while mapped; a read-only mapping does not protect against another
    // process truncating it. Fix the mapping length to the size checked above.
    match unsafe { memmap2::MmapOptions::new().len(length).map(&file) } {
        Ok(map) => Ok(Mapped::Map(map)),
        // Read the same open handle and enforce the limit again: the path may have been
        // replaced or the file may have grown since metadata was read.
        Err(_) => {
            let mut bytes = Vec::new();
            file.take(limit.saturating_add(1))
                .read_to_end(&mut bytes)
                .map_err(failed)?;
            if bytes.len() as u64 > limit {
                return Err(Unparsed::Failed(
                    "the file grew beyond the size limit while being read".into(),
                ));
            }
            Ok(Mapped::Read(bytes))
        }
    }
}

// --- cache files ----------------------------------------------------------------------------

/// Why a file gave no records.
#[derive(Debug)]
enum Unparsed {
    /// Not a thumbnail cache or index at all (for `-d`, another program's file with the name).
    NotACache(String),
    /// A cache or index that could not be read.
    Failed(String),
}

impl Unparsed {
    fn message(&self) -> &str {
        match self {
            Unparsed::NotACache(e) | Unparsed::Failed(e) => e,
        }
    }
}

/// A cache file's entries, in file order.
#[derive(Debug)]
struct CacheFile {
    version: Version,
    cache_type: u32,
    entries: Vec<Entry>,
    /// Damage outside any one entry.
    problems: Vec<String>,
}

impl CacheFile {
    fn name(&self) -> String {
        self.version.cache_name(self.cache_type as usize)
    }
}

/// One entry, as its header describes it.
#[derive(Debug)]
struct Entry {
    offset: usize,
    hash: u64,
    /// Version 20: the source file's extension.
    extension: Option<String>,
    identifier: String,
    data_size: u32,
    /// The data, when it lies within the entry and the file.
    data: Option<Range<usize>>,
    /// Version 30 and later: the width and height in the header.
    stored: Option<(u32, u32)>,
    header_valid: bool,
    data_valid: Option<bool>,
    /// Found by searching free space or a damaged part of the file, not by walking the entries.
    carved: bool,
    problems: Vec<String>,
}

/// The fixed fields of an entry header.
struct EntryHeader {
    size: u32,
    hash: u64,
    identifier_size: u32,
    padding_size: u32,
    data_size: u32,
}

impl EntryHeader {
    fn read(header: &[u8], version: Version) -> Self {
        let sizes = if version == Version::Vista { 24 } else { 16 };
        Self {
            size: u32_at(header, 4),
            hash: u64_at(header, 8),
            identifier_size: u32_at(header, sizes),
            padding_size: u32_at(header, sizes + 4),
            data_size: u32_at(header, sizes + 8),
        }
    }

    /// The entry at the start of the free space: no cache ID, identifier or data.
    fn is_free(&self) -> bool {
        self.hash == 0 && self.identifier_size == 0 && self.data_size == 0
    }
}

fn parse_cache(data: &[u8]) -> Result<CacheFile, Unparsed> {
    if data.get(..4) != Some(CACHE_SIGNATURE.as_slice()) {
        return Err(Unparsed::NotACache(
            "the file does not start with a thumbnail cache signature (CMMM)".into(),
        ));
    }
    if data.len() < FILE_HEADER {
        return Err(Unparsed::Failed("the file header is cut short".into()));
    }
    let version = Version::new(u32_at(data, 4)).map_err(Unparsed::Failed)?;
    let cache_type = u32_at(data, 8);
    let first = u32_at(data, if version.early() { 12 } else { 16 });
    let header_size = version.entry_header();
    let mut problems = Vec::new();
    let mut entries = Vec::new();
    // Free space and damaged parts, searched for entries afterwards.
    let mut search: Vec<Range<usize>> = Vec::new();
    let mut at = match usize::try_from(first) {
        Ok(0) => FILE_HEADER,
        Ok(offset) if (FILE_HEADER..=data.len()).contains(&offset) => offset,
        _ => {
            problems.push(format!(
                "the first entry's offset ({first}) is outside the file; the file was searched for entries"
            ));
            search.push(FILE_HEADER..data.len());
            data.len()
        }
    };
    while at < data.len() {
        if entries.len() >= MAX_ENTRIES {
            problems.push(format!(
                "more than {} entries; the rest of the file was not read",
                fmt_num(MAX_ENTRIES)
            ));
            search.clear();
            break;
        }
        let rest = &data[at..];
        if rest.get(..4) != Some(CACHE_SIGNATURE.as_slice()) {
            if !all_zero(rest) {
                problems.push(format!(
                    "no entry at offset {at}; the rest of the file was searched for entries"
                ));
                search.push(at..data.len());
            }
            break;
        }
        if rest.len() < header_size {
            problems.push(format!("the entry at offset {at} is cut short"));
            break;
        }
        let header = EntryHeader::read(&rest[..header_size], version);
        let size = header.size as usize;
        if header.is_free() && size >= header_size {
            // The free space: searched for remnants of earlier entries.
            let end = at.saturating_add(size).min(data.len());
            search.push(at + header_size..end);
            at = at.saturating_add(size);
            continue;
        }
        let (entry, next) = read_entry(data, at, version, false);
        entries.push(entry);
        match next {
            Some(next) => at = next,
            None => {
                // An entry whose size cannot be followed: look for the next one.
                search.push(at + 4..data.len());
                break;
            }
        }
    }
    for range in search {
        carve(data, range, version, &mut entries, &mut problems);
    }
    entries.sort_by_key(|e| e.offset);
    Ok(CacheFile {
        version,
        cache_type,
        entries,
        problems,
    })
}

/// The entry at `at` (its signature and a whole header are there), and where the next one starts
/// when its size can be followed.
fn read_entry(data: &[u8], at: usize, version: Version, carved: bool) -> (Entry, Option<usize>) {
    let header_size = version.entry_header();
    let raw = &data[at..at + header_size];
    let header = EntryHeader::read(raw, version);
    let mut problems = Vec::new();
    let size = header.size as usize;
    let mut next = Some(at.saturating_add(size));
    let mut end = at.saturating_add(size);
    if size < header_size {
        problems.push(format!(
            "the entry claims {size} bytes, less than its {header_size}-byte header"
        ));
        next = None;
        end = at + header_size;
    } else if end > data.len() {
        problems.push(format!(
            "the entry claims {size} bytes; the file ends {} bytes after its start",
            data.len() - at
        ));
        next = None;
        end = data.len();
    }
    let body = at + header_size;
    let identifier_end = body.saturating_add(header.identifier_size as usize);
    let identifier = if size < header_size {
        // Nothing of the entry can be trusted beyond its header.
        String::new()
    } else if identifier_end > end {
        problems.push(format!(
            "the identifier ({} bytes) runs past the end of the entry",
            header.identifier_size
        ));
        utf16(&data[body..end.min(body + MAX_IDENTIFIER)])
    } else if identifier_end - body > MAX_IDENTIFIER {
        problems.push(format!(
            "the identifier is {} bytes; only the first {} are shown",
            header.identifier_size,
            fmt_num(MAX_IDENTIFIER)
        ));
        utf16(&data[body..body + MAX_IDENTIFIER])
    } else {
        utf16(&data[body..identifier_end])
    };
    let data_start = identifier_end.saturating_add(header.padding_size as usize);
    let data_end = data_start.saturating_add(header.data_size as usize);
    let range = if size < header_size {
        None
    } else if data_end <= end {
        Some(data_start..data_end)
    } else {
        if identifier_end <= end {
            problems.push(format!(
                "the image data ({} bytes) runs past the end of the entry",
                header.data_size
            ));
        }
        None
    };
    let extension = (version == Version::Vista).then(|| {
        let units: Vec<u16> = raw[16..24]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|b| u16::from_le_bytes(*b))
            .take_while(|&u| u != 0)
            .collect();
        String::from_utf16_lossy(&units)
    });
    let stored = (!version.early()).then(|| (u32_at(raw, 28), u32_at(raw, 32)));
    let checksum_at = header_size - 16;
    let data_valid = range
        .as_ref()
        .map(|r| data_checksum(&data[r.clone()]) == u64_at(raw, checksum_at));
    let entry = Entry {
        offset: at,
        hash: header.hash,
        extension,
        identifier,
        data_size: header.data_size,
        data: range,
        stored,
        header_valid: header_checksum(raw) == u64_at(raw, header_size - 8),
        data_valid,
        carved,
        problems,
    };
    (entry, next)
}

/// Entries in free space or a damaged part (`range`): a signature whose header checksum matches.
fn carve(
    data: &[u8],
    range: Range<usize>,
    version: Version,
    entries: &mut Vec<Entry>,
    problems: &mut Vec<String>,
) {
    let header_size = version.entry_header();
    let end = range.end.min(data.len());
    // A surviving header can describe a thumbnail that has since been partly
    // overwritten. Never include the following live block in its image or hash.
    let data = &data[..end];
    let mut at = range.start;
    let finder = memchr::memmem::Finder::new(CACHE_SIGNATURE);
    while at < end {
        let Some(found) = finder.find(&data[at..end]) else {
            break;
        };
        let start = at + found;
        at = start + 4;
        let Some(raw) = data.get(start..start + header_size) else {
            continue;
        };
        let header = EntryHeader::read(raw, version);
        if header.is_free() || header_checksum(raw) != u64_at(raw, header_size - 8) {
            continue;
        }
        if entries.len() >= MAX_ENTRIES {
            problems.push(format!(
                "more than {} entries; the rest of the file was not searched",
                fmt_num(MAX_ENTRIES)
            ));
            return;
        }
        let (entry, next) = read_entry(data, start, version, true);
        entries.push(entry);
        if let Some(next) = next {
            at = next.max(at);
        }
    }
}

// --- the index ------------------------------------------------------------------------------

/// `thumbcache_idx.db`: its used slots.
#[derive(Debug)]
struct Index {
    version: Version,
    slots: Vec<Slot>,
    problems: Vec<String>,
}

/// One used slot of the index.
#[derive(Debug)]
struct Slot {
    /// Where the slot starts in the index.
    offset: usize,
    hash: u64,
    /// Version 20: the FILETIME of the source file's last modification.
    modified: Option<u64>,
    /// The flags as hexadecimal: 32 bits in versions 20 and 21, 64 bits later.
    flags: String,
    /// The entry's offset in each cache file, by cache type.
    caches: Vec<Option<u32>>,
}

impl Slot {
    fn cache_names(&self, version: Version) -> Vec<String> {
        self.caches
            .iter()
            .enumerate()
            .filter(|(_, offset)| offset.is_some())
            .map(|(cache_type, _)| version.cache_name(cache_type))
            .collect()
    }
}

fn parse_index(data: &[u8]) -> Result<Index, Unparsed> {
    let base = if data.get(..4) == Some(INDEX_SIGNATURE.as_slice()) {
        0
    } else if data.get(4..8) == Some(INDEX_SIGNATURE.as_slice()) {
        4
    } else {
        return Err(Unparsed::NotACache(
            "the file does not have a thumbnail cache index signature (IMMM)".into(),
        ));
    };
    let number = u32_le(data, base + 4)
        .ok_or_else(|| Unparsed::Failed("the file header is cut short".into()))?;
    let version = Version::new(number).map_err(Unparsed::Failed)?;
    if version.early() != (base == 0) {
        return Err(Unparsed::Failed(format!(
            "the signature is at offset {base}, where format version {number} does not keep it"
        )));
    }
    let (minimum, used_at) = if version.early() { (24, 12) } else { (28, 20) };
    if data.len() < minimum {
        return Err(Unparsed::Failed("the file header is cut short".into()));
    }
    let used = u32_at(data, used_at);
    let total = u32_at(data, used_at + 4) as usize;
    let slot_size = version.slot_size();
    let start = match version.index_header() {
        Some(start) => start,
        None => match total.checked_mul(slot_size) {
            Some(length) if length <= data.len() && data.len() - length >= minimum => {
                data.len() - length
            }
            _ => {
                return Err(Unparsed::Failed(format!(
                    "the file is too small for the {} slots its header counts",
                    fmt_num(total)
                )));
            }
        },
    };
    let mut problems = Vec::new();
    let room = data.len().saturating_sub(start) / slot_size;
    let count = if total > room {
        problems.push(format!(
            "the header counts {} slots; the file has room for {}",
            fmt_num(total),
            fmt_num(room)
        ));
        room
    } else {
        let after = data.len().saturating_sub(start + total * slot_size);
        if after > 0 {
            problems.push(format!("{} bytes follow the last slot", fmt_num(after)));
        }
        total
    };
    let (offsets_at, caches) = match version {
        Version::Vista => (20, 5),
        Version::Seven => (12, 5),
        _ => (16, version.caches().len()),
    };
    let mut slots = Vec::new();
    for n in 0..count {
        let at = start + n * slot_size;
        let raw = &data[at..at + slot_size];
        let hash = u64_at(raw, 0);
        if hash == 0 {
            continue;
        }
        let (modified, flags) = match version {
            Version::Vista => (Some(u64_at(raw, 8)), format!("0x{:08X}", u32_at(raw, 16))),
            Version::Seven => (None, format!("0x{:08X}", u32_at(raw, 8))),
            _ => (None, format!("0x{:016X}", u64_at(raw, 8))),
        };
        let caches = (0..caches)
            .map(|k| {
                let offset = u32_at(raw, offsets_at + 4 * k);
                (offset != NOT_CACHED && offset != 0).then_some(offset)
            })
            .collect();
        slots.push(Slot {
            offset: at,
            hash,
            modified,
            flags,
            caches,
        });
    }
    if used as usize != slots.len() {
        problems.push(format!(
            "the header counts {} used slots; the index holds {}",
            fmt_num(used as usize),
            fmt_num(slots.len())
        ));
    }
    Ok(Index {
        version,
        slots,
        problems,
    })
}

// --- images ---------------------------------------------------------------------------------

/// The image type of cached data, and its width and height when its header gives them.
fn image_info(bytes: &[u8]) -> (&'static str, Option<(u32, u32)>) {
    if bytes.starts_with(b"BM") {
        ("BMP", bmp_size(bytes))
    } else if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        let size = (bytes.get(12..16) == Some(b"IHDR".as_slice()))
            .then(|| Some((u32_be(bytes, 16)?, u32_be(bytes, 20)?)))
            .flatten();
        ("PNG", size)
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        ("JPEG", jpeg_size(bytes))
    } else {
        ("unknown", None)
    }
}

fn extension_of(image_type: &str) -> &'static str {
    match image_type {
        "BMP" => "bmp",
        "PNG" => "png",
        "JPEG" => "jpg",
        _ => "bin",
    }
}

fn bmp_size(bytes: &[u8]) -> Option<(u32, u32)> {
    match u32_le(bytes, 14)? {
        12 => Some((u32::from(u16_le(bytes, 18)?), u32::from(u16_le(bytes, 20)?))),
        n if n >= 40 => {
            let width = i32::from_le_bytes(u32_le(bytes, 18)?.to_le_bytes());
            let height = i32::from_le_bytes(u32_le(bytes, 22)?.to_le_bytes());
            // A negative height is a top-down bitmap.
            (width > 0).then(|| (width.unsigned_abs(), height.unsigned_abs()))
        }
        _ => None,
    }
}

/// A JPEG's size from its start-of-frame segment, found before the scan data.
fn jpeg_size(bytes: &[u8]) -> Option<(u32, u32)> {
    let mut at = 2;
    while at + 4 <= bytes.len() {
        if bytes[at] != 0xFF {
            return None;
        }
        let marker = bytes[at + 1];
        match marker {
            0xFF => at += 1,
            0x01 | 0xD0..=0xD8 => at += 2,
            0xD9 | 0xDA => return None,
            _ => {
                let length = usize::from(u16_be(bytes, at + 2)?);
                if length < 2 {
                    return None;
                }
                if matches!(marker, 0xC0..=0xCF) && !matches!(marker, 0xC4 | 0xC8 | 0xCC) {
                    let height = u16_be(bytes, at + 5)?;
                    let width = u16_be(bytes, at + 7)?;
                    return Some((u32::from(width), u32::from(height)));
                }
                at += 2 + length;
            }
        }
    }
    None
}

// --- inputs ---------------------------------------------------------------------------------

/// A file to read, and its `SourceFile`: the path below the input directory with `/` between
/// its names, or the name of a file given with `-f`. Never an absolute path.
#[derive(Clone)]
struct Input {
    path: PathBuf,
    shown: String,
}

/// One folder's files: its index and its cache files.
struct Group {
    index: Option<Input>,
    caches: Vec<Input>,
    /// Rows for index slots that point to no entry found (`-d`, or `-f` on the index). With
    /// `-f` on a cache file the index beside it only fills that file's index columns.
    index_rows: bool,
}

/// Which signature a file given with `-f` starts with, whatever its name.
fn is_index_file(path: &Path) -> bool {
    let mut head = [0u8; 8];
    let read = File::open(path)
        .and_then(|mut f| f.read(&mut head))
        .unwrap_or(0);
    let head = &head[..read];
    head.get(..4) == Some(INDEX_SIGNATURE.as_slice())
        || head.get(4..8) == Some(INDEX_SIGNATURE.as_slice())
}

/// The `thumbcache_idx.db` beside a cache file, under any case of its name.
fn companion_index(cache: &Path) -> Option<PathBuf> {
    let folder = match cache.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.to_path_buf(),
        _ => PathBuf::from("."),
    };
    let mut found: Vec<PathBuf> = fs::read_dir(&folder)
        .ok()?
        .flatten()
        .filter(|entry| is_index_name(&entry.file_name().to_string_lossy()))
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .collect();
    found.sort();
    found.into_iter().next()
}

/// The groups of a file given with `-f`.
fn file_groups(file: &Path) -> Vec<Group> {
    let input = Input {
        path: file.to_path_buf(),
        shown: file_name(file),
    };
    if is_index_file(file) {
        return vec![Group {
            index: Some(input),
            caches: Vec::new(),
            index_rows: true,
        }];
    }
    let index = companion_index(file).map(|path| Input {
        shown: file_name(&path),
        path,
    });
    vec![Group {
        index,
        caches: vec![input],
        index_rows: false,
    }]
}

/// The groups under a directory: one per folder, in path order.
fn directory_groups(dir: &Path, files: &[PathBuf]) -> Vec<Group> {
    let mut folders: BTreeMap<PathBuf, Vec<Input>> = BTreeMap::new();
    for path in files {
        let shown = parts(path.strip_prefix(dir).unwrap_or(path)).join("/");
        let folder = path.parent().map(Path::to_path_buf).unwrap_or_default();
        folders.entry(folder).or_default().push(Input {
            path: path.clone(),
            shown,
        });
    }
    let mut groups = Vec::new();
    for (_, inputs) in folders {
        let (indexes, caches): (Vec<Input>, Vec<Input>) = inputs
            .into_iter()
            .partition(|input| is_index_name(&file_name(&input.path)));
        let mut indexes = indexes.into_iter();
        groups.push(Group {
            index: indexes.next(),
            caches,
            index_rows: true,
        });
        // Another case of the name, on a case-sensitive file system: its slots stand alone.
        for index in indexes {
            groups.push(Group {
                index: Some(index),
                caches: Vec::new(),
                index_rows: true,
            });
        }
    }
    groups
}

// --- run ------------------------------------------------------------------------------------

/// Run the command; returns the exit status.
pub fn run(opts: &ThumbcacheOptions) -> i32 {
    let no_color = opts.common.no_color;
    let data_on_stdout = opts.data_on_stdout();
    let report_error = |bar: Option<&ProgressBar>, msg: &str| {
        if data_on_stdout {
            eprintln!("{msg}");
        } else {
            progress::suspended(bar, || error_msg(no_color, msg));
        }
    };

    // --- inputs ---------------------------------------------------------------------------
    let given_file = opts.filepath.is_some();
    let (groups, input) = match (&opts.filepath, &opts.directory) {
        (Some(f), _) => {
            if !f.is_file() {
                report_error(None, &format!("The file does not exist: {}", f.display()));
                return 1;
            }
            (file_groups(f), f.clone())
        }
        (None, Some(d)) => {
            if !d.is_dir() {
                report_error(
                    None,
                    &format!("The directory does not exist: {}", d.display()),
                );
                return 1;
            }
            let found = util::find_files(d, is_thumbcache_name);
            if found.is_empty() {
                report_error(
                    None,
                    &format!(
                        "No thumbnail caches (thumbcache_*.db) were found in {}",
                        d.display()
                    ),
                );
                return 1;
            }
            (directory_groups(d, &found), d.clone())
        }
        (None, None) => unreachable!("clap requires -f or -d"),
    };
    let files: Vec<PathBuf> = groups
        .iter()
        .flat_map(|g| g.index.iter().chain(&g.caches))
        .map(|input| input.path.clone())
        .collect();
    if let Some(out) = &opts.output {
        if let Err(msg) = check_output(out, false, opts.clobber) {
            report_error(None, &msg);
            return 1;
        }
        if opts.extract.is_some()
            && out
                .symlink_metadata()
                .is_ok_and(|m| !m.is_file() || is_reparse_point(&m))
        {
            report_error(
                None,
                &format!("Not a regular output file: {}", out.display()),
            );
            return 1;
        }
        if let Err(msg) = crate::registry::check_not_read(out, || files.clone()) {
            report_error(None, &msg);
            return 1;
        }
    }
    let mut extractor = match &opts.extract {
        Some(dir) => {
            if dir.is_file() {
                report_error(
                    None,
                    &format!("{} is a file, not a directory.", dir.display()),
                );
                return 1;
            }
            if let Err(e) = fs::create_dir_all(dir) {
                report_error(None, &format!("Could not create {}: {e}", dir.display()));
                return 1;
            }
            let table = match opts
                .output
                .as_deref()
                .map(crate::auto_parse::absolute_candidate)
                .transpose()
            {
                Ok(table) => table,
                Err(e) => {
                    report_error(None, &format!("Could not resolve the output path: {e}"));
                    return 1;
                }
            };
            Some(Extractor {
                dir: dir.clone(),
                shown: opts.extract_shown_as.clone().unwrap_or_else(|| dir.clone()),
                clobber: opts.clobber,
                table,
                conflict: false,
                inputs: files.clone(),
                folders: HashSet::new(),
                images: 0,
            })
        }
        None => None,
    };
    if !data_on_stdout {
        let total: u64 = files
            .iter()
            .map(|p| p.metadata().map_or(0, |m| m.len()))
            .sum();
        p_label(no_color, "Thumbnail cache files: ", &fmt_num(files.len()));
        p_label(no_color, "Total file size: ", &util::size_display(total));
        p(None, "", true);
    }
    let bar = (!data_on_stdout).then(|| {
        p(
            JunteiColor::Orange.rdg(no_color),
            "Parsing in progress. Please wait.",
            true,
        );
        p(None, "", true);
        progress::progress_bar(files.len(), no_color)
    });

    // --- parse -----------------------------------------------------------------------------
    let mut stats = Stats::default();
    let mut records: Vec<Record> = Vec::new();
    let fail = |bar: Option<&ProgressBar>, stats: &mut Stats, path: &Path, e: &Unparsed| {
        stats.failed += 1;
        if stats.failed <= MAX_PRINTED_ERRORS {
            report_error(
                bar,
                &format!("Could not parse {}: {}", path.display(), e.message()),
            );
        }
    };
    for group in &groups {
        let index = group.index.as_ref().and_then(|input| {
            if let Some(b) = &bar {
                b.set_message(progress::message(&input.path));
            }
            let parsed = open(&input.path, MAX_INDEX_SIZE).and_then(|data| {
                if data.bytes().is_empty() {
                    return Err(Unparsed::Failed("the file is empty".into()));
                }
                parse_index(data.bytes())
            });
            if let Some(b) = &bar {
                b.inc(1);
            }
            match parsed {
                Ok(index) => {
                    stats.indexes += 1;
                    for problem in &index.problems {
                        report_error(
                            bar.as_ref(),
                            &format!("{}: {problem}", input.path.display()),
                        );
                    }
                    Some(index)
                }
                Err(Unparsed::NotACache(_)) if !given_file => {
                    stats.other += 1;
                    None
                }
                Err(e) => {
                    fail(bar.as_ref(), &mut stats, &input.path, &e);
                    None
                }
            }
        });
        let slots: HashMap<u64, &Slot> = index.as_ref().map_or_else(HashMap::new, |index| {
            let mut slots = HashMap::with_capacity(index.slots.len());
            for slot in &index.slots {
                slots.entry(slot.hash).or_insert(slot);
            }
            slots
        });
        // The entries of the index's version found in each cache type: offset → cache ID.
        let mut found: HashMap<usize, HashMap<usize, u64>> = HashMap::new();
        for input in &group.caches {
            if let Some(b) = &bar {
                b.set_message(progress::message(&input.path));
            }
            let parsed = open(&input.path, MAX_CACHE_SIZE).and_then(|data| {
                if data.bytes().is_empty() {
                    return Err(Unparsed::NotACache("the file is empty".into()));
                }
                parse_cache(data.bytes()).map(|cache| (data, cache))
            });
            if let Some(b) = &bar {
                b.inc(1);
            }
            let (data, cache) = match parsed {
                Ok(parsed) => parsed,
                Err(Unparsed::NotACache(_)) if !given_file => {
                    stats.other += 1;
                    continue;
                }
                Err(e) => {
                    fail(bar.as_ref(), &mut stats, &input.path, &e);
                    continue;
                }
            };
            for problem in &cache.problems {
                report_error(
                    bar.as_ref(),
                    &format!("{}: {problem}", input.path.display()),
                );
            }
            stats.caches += 1;
            if cache.entries.is_empty() {
                stats.empty += 1;
            }
            let index = index
                .as_ref()
                .filter(|index| index.version == cache.version);
            if index.is_some() {
                let offsets = found.entry(cache.cache_type as usize).or_default();
                if offsets.is_empty() {
                    offsets.extend(cache.entries.iter().map(|e| (e.offset, e.hash)));
                }
            }
            let context = CacheContext {
                input,
                user: crate::browser::path_user(&input.path),
                index: index.map(|_| &slots),
            };
            let (rows, unsaved) = cache_records(&context, &cache, data.bytes(), extractor.as_mut());
            if let Some((first, count)) = unsaved {
                stats.unsaved += count;
                let more = if count > 1 {
                    format!(
                        " ({} more images of this file were not saved)",
                        fmt_num(count - 1)
                    )
                } else {
                    String::new()
                };
                report_error(
                    bar.as_ref(),
                    &format!("{}: {first}{more}", input.path.display()),
                );
            }
            records.extend(rows);
        }
        if let (Some(index), Some(input), true) = (&index, &group.index, group.index_rows) {
            records.extend(index_records(input, index, &found));
        }
    }
    if stats.failed > MAX_PRINTED_ERRORS {
        report_error(
            bar.as_ref(),
            &format!(
                "{} more files could not be parsed",
                fmt_num(stats.failed - MAX_PRINTED_ERRORS)
            ),
        );
    }
    if let Some(b) = &bar {
        b.finish_with_message(progress::finished_message(no_color));
    }
    let summary = |records: &[Record], extractor: Option<&Extractor>| {
        if !data_on_stdout {
            print_summary(records, &stats, extractor, no_color);
        }
    };
    if records.is_empty() {
        summary(&records, extractor.as_ref());
        if stats.failed == 0 {
            if stats.caches + stats.indexes == 0 && !given_file {
                report_error(
                    None,
                    "None of the files with thumbnail cache names are thumbnail caches.",
                );
            } else {
                report_error(
                    None,
                    &format!(
                        "No thumbnail cache entries were found in {}",
                        input.display()
                    ),
                );
            }
        }
        return 1;
    }

    // --- write -----------------------------------------------------------------------------
    if extractor.as_ref().is_some_and(|x| x.conflict) {
        report_error(
            None,
            "The records and extracted images must have different paths. Choose another -o file.",
        );
        return 1;
    }
    let sink =
        match crate::registry::sink(opts.output.as_ref(), opts.clobber, data_on_stdout, || {
            files.clone()
        }) {
            Ok(sink) => sink,
            Err(msg) => {
                report_error(None, &msg);
                return 1;
            }
        };
    if let Some(sink) = sink
        && let Err(e) = write_records(sink, opts.output_type(), &records)
    {
        report_error(None, &format!("Could not write the records: {e}"));
        return 1;
    }

    // --- summary ---------------------------------------------------------------------------
    summary(&records, extractor.as_ref());
    if !data_on_stdout {
        match &opts.output {
            Some(out) => p_label(
                no_color,
                "Results saved: ",
                &format!("{} ({})", out.display(), util::file_size_display(out)),
            ),
            None if opts.extract.is_none() => p(
                None,
                "To save every entry's record, add -o <FILE> (-t csv, json or jsonl); to save the images, add --extract <DIR>.",
                true,
            ),
            None => {}
        }
    }
    // Keep the records and individual diagnostics, but tell scripts that an
    // explicitly requested extraction did not complete.
    i32::from(stats.unsaved != 0)
}

/// What was read, for the summary.
#[derive(Default)]
struct Stats {
    caches: usize,
    indexes: usize,
    /// Cache files without entries.
    empty: usize,
    failed: usize,
    unsaved: usize,
    /// Files with a thumbnail cache name that are not thumbnail caches (`-d`).
    other: usize,
}

/// What the rows of one cache file share.
struct CacheContext<'a> {
    input: &'a Input,
    user: Option<String>,
    /// The slots of the folder's index, when it has the cache file's version.
    index: Option<&'a HashMap<u64, &'a Slot>>,
}

/// One row: a cache entry, or an index slot that points to no entry found.
#[derive(Debug)]
struct Record {
    source: String,
    user: Option<String>,
    cache: Option<String>,
    entry_index: Option<usize>,
    cache_id: u64,
    identifier: Option<String>,
    image_type: Option<&'static str>,
    width: Option<u32>,
    height: Option<u32>,
    data_size: Option<u32>,
    sha256: Option<String>,
    image_file: Option<String>,
    file_modified: Option<String>,
    in_index: Option<bool>,
    index_caches: Vec<String>,
    index_flags: Option<String>,
    header_checksum: Option<bool>,
    data_checksum: Option<bool>,
    extension: Option<String>,
    stored_width: Option<u32>,
    stored_height: Option<u32>,
    format_version: u32,
    written_by: &'static str,
    offset: usize,
    carved: bool,
    problems: Vec<String>,
}

fn cache_records(
    context: &CacheContext<'_>,
    cache: &CacheFile,
    data: &[u8],
    mut extractor: Option<&mut Extractor>,
) -> (Vec<Record>, Option<(String, usize)>) {
    let name = cache.name();
    // The first image that could not be saved, and how many were not.
    let mut unsaved: Option<(String, usize)> = None;
    let file = safe_name(&file_name(&context.input.path));
    let folder = match extractor.as_mut() {
        Some(x) if cache.entries.iter().any(|e| e.data_size > 0) => {
            Some(x.folder(&context.input.path, context.user.as_deref()))
        }
        _ => None,
    };
    let mut records = Vec::with_capacity(cache.entries.len());
    for (n, entry) in cache.entries.iter().enumerate() {
        let bytes = entry
            .data
            .as_ref()
            .map(|r| &data[r.clone()])
            .filter(|b| !b.is_empty());
        let (image_type, size) = bytes.map_or((None, None), |b| {
            let (kind, size) = image_info(b);
            (Some(kind), size)
        });
        let slot = context
            .index
            .and_then(|slots| slots.get(&entry.hash).copied());
        let indexed = slot.filter(|s| {
            s.caches.get(cache.cache_type as usize).copied().flatten()
                == u32::try_from(entry.offset).ok()
        });
        let mut record = Record {
            source: context.input.shown.clone(),
            user: context.user.clone(),
            cache: Some(name.clone()),
            entry_index: Some(n),
            cache_id: entry.hash,
            identifier: Some(entry.identifier.clone()),
            image_type,
            width: size.map(|s| s.0),
            height: size.map(|s| s.1),
            data_size: Some(entry.data_size),
            sha256: bytes.map(|b| util::hex_lower(&Sha256::digest(b))),
            image_file: None,
            // Older copies can have the same cache ID. The time is evidence
            // for the entry the Vista index points to, not for every copy.
            file_modified: indexed
                .and_then(|s| s.modified)
                .map(crate::lnk::filetime)
                .filter(|t| !t.is_empty()),
            in_index: context.index.map(|_| indexed.is_some()),
            index_caches: slot.map_or_else(Vec::new, |s| s.cache_names(cache.version)),
            index_flags: slot.map(|s| s.flags.clone()),
            header_checksum: Some(entry.header_valid),
            data_checksum: entry.data_valid,
            extension: entry.extension.clone(),
            stored_width: entry.stored.map(|s| s.0),
            stored_height: entry.stored.map(|s| s.1),
            format_version: cache.version.number(),
            written_by: cache.version.written_by(),
            offset: entry.offset,
            carved: entry.carved,
            problems: entry.problems.clone(),
        };
        if let (Some(x), Some(folder), Some(bytes), Some(kind)) =
            (extractor.as_mut(), &folder, bytes, image_type)
        {
            let image = format!("{file}_{n:04}.{}", extension_of(kind));
            match folder
                .as_ref()
                .map_err(Clone::clone)
                .and_then(|folder| x.write(folder, &image, bytes))
            {
                Ok(shown) => {
                    x.images += 1;
                    record.image_file = Some(shown);
                }
                Err(e) => {
                    match &mut unsaved {
                        Some((_, count)) => *count += 1,
                        None => unsaved = Some((e.clone(), 1)),
                    }
                    record.problems.push(e);
                }
            }
        }
        records.push(record);
    }
    (records, unsaved)
}

/// Rows for the index slots that point to no entry of the cache files read beside it, or to an
/// offset where a cache file read has no entry with the slot's cache ID.
fn index_records(
    input: &Input,
    index: &Index,
    found: &HashMap<usize, HashMap<usize, u64>>,
) -> Vec<Record> {
    let user = crate::browser::path_user(&input.path);
    let mut records = Vec::new();
    for slot in &index.slots {
        let mut linked = false;
        let mut problems = Vec::new();
        for (cache_type, offset) in slot.caches.iter().enumerate() {
            let Some(offset) = offset else {
                continue;
            };
            let Some(entries) = found.get(&cache_type) else {
                // That cache file was not read: not collected, or not given.
                continue;
            };
            if entries.get(&(*offset as usize)) == Some(&slot.hash) {
                linked = true;
            } else {
                problems.push(format!(
                    "thumbcache_{}.db has no entry with this cache ID at offset {offset}",
                    index.version.cache_name(cache_type)
                ));
            }
        }
        if linked && problems.is_empty() {
            continue;
        }
        records.push(Record {
            source: input.shown.clone(),
            user: user.clone(),
            cache: None,
            entry_index: None,
            cache_id: slot.hash,
            identifier: None,
            image_type: None,
            width: None,
            height: None,
            data_size: None,
            sha256: None,
            image_file: None,
            file_modified: slot
                .modified
                .map(crate::lnk::filetime)
                .filter(|t| !t.is_empty()),
            in_index: None,
            index_caches: slot.cache_names(index.version),
            index_flags: Some(slot.flags.clone()),
            header_checksum: None,
            data_checksum: None,
            extension: None,
            stored_width: None,
            stored_height: None,
            format_version: index.version.number(),
            written_by: index.version.written_by(),
            offset: slot.offset,
            carved: false,
            problems,
        });
    }
    records
}

// --- extraction -----------------------------------------------------------------------------

/// `--extract`: a folder per cache file (`<user>/<cache file>`) with its images.
struct Extractor {
    dir: PathBuf,
    /// The directory as the records show it: `dir` unless `--extract-shown-as` is given.
    shown: PathBuf,
    clobber: bool,
    /// Resolved records file, including when it does not exist yet.
    table: Option<PathBuf>,
    conflict: bool,
    /// The files read, which are never overwritten.
    inputs: Vec<PathBuf>,
    folders: HashSet<String>,
    images: usize,
}

impl Extractor {
    /// The folder of a cache file, relative to the extraction directory: the user's and the
    /// file's names, numbered when two cache files would share them.
    fn folder(&mut self, cache: &Path, user: Option<&str>) -> Result<PathBuf, String> {
        let name = safe_name(&file_name(cache));
        let base = match user {
            Some(user) => Path::new(&safe_name(user)).join(&name),
            None => PathBuf::from(&name),
        };
        let mut folder = base.clone();
        let mut n = 1;
        while !self.folders.insert(folder.to_string_lossy().to_lowercase()) {
            n += 1;
            folder = base.with_file_name(format!("{name}_{n}"));
        }
        // Only the root is specified by the analyst. Do not follow links or
        // junctions in either of the directories named by the evidence.
        let mut directory = self.dir.clone();
        for part in &folder {
            directory.push(part);
            if let Err(e) = fs::create_dir(&directory) {
                if e.kind() != io::ErrorKind::AlreadyExists {
                    return Err(format!("Could not create {}: {e}", directory.display()));
                }
                let meta = fs::symlink_metadata(&directory)
                    .map_err(|e| format!("Could not inspect {}: {e}", directory.display()))?;
                if !meta.is_dir() || is_reparse_point(&meta) {
                    return Err(format!("Not a regular directory: {}", directory.display()));
                }
            }
        }
        Ok(folder)
    }

    /// Return the displayed path only after publishing the entire image.
    fn write(&mut self, folder: &Path, name: &str, bytes: &[u8]) -> Result<String, String> {
        let directory = self.dir.join(folder);
        let path = directory.join(name);
        if let Some(table) = &self.table
            && table
                .file_name()
                .is_some_and(|n| n.eq_ignore_ascii_case(name))
            && crate::auto_parse::absolute_candidate(&path)
                .map_err(|e| format!("Could not resolve {}: {e}", path.display()))?
                .as_os_str()
                .eq_ignore_ascii_case(table.as_os_str())
        {
            self.conflict = true;
            return Err(format!("The records file would replace {}", path.display()));
        }
        if let Ok(meta) = fs::symlink_metadata(&path) {
            if !meta.is_file() || is_reparse_point(&meta) {
                return Err(format!("Not a regular file: {}", path.display()));
            }
            if !self.clobber {
                return Err(format!(
                    "{} already exists; add -C to overwrite it",
                    path.display()
                ));
            }
            crate::registry::check_not_read(&path, || self.inputs.clone())?;
        }
        // Replace an existing image only after the new one is complete. This
        // also leaves the other names of a hard-linked file untouched.
        let mut file = tempfile::NamedTempFile::new_in(&directory)
            .map_err(|e| format!("Could not create {}: {e}", path.display()))?;
        file.write_all(bytes)
            .map_err(|e| format!("Could not write {}: {e}", path.display()))?;
        if self.clobber {
            file.persist(&path)
        } else {
            file.persist_noclobber(&path)
        }
        .map_err(|e| format!("Could not save {}: {e}", path.display()))?;
        Ok(self
            .shown
            .join(folder)
            .join(name)
            .to_string_lossy()
            .into_owned())
    }
}

fn is_reparse_point(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
        meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
    }
    #[cfg(not(windows))]
    meta.is_symlink()
}

/// A name for a folder: Windows' reserved characters and control characters as `_`.
fn safe_name(name: &str) -> String {
    let name: String = name
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
                '_'
            } else {
                c
            }
        })
        .collect();
    if name.is_empty() || name == "." || name == ".." {
        "_".into()
    } else {
        name
    }
}

// --- output ---------------------------------------------------------------------------------

const CSV_HEADER: &[&str] = &[
    "SourceFile",
    "User",
    "Cache",
    "EntryIndex",
    "CacheID",
    "Identifier",
    "ImageType",
    "Width",
    "Height",
    "DataSize",
    "SHA256",
    "ImageFile",
    "FileModified",
    "InIndex",
    "IndexCaches",
    "IndexFlags",
    "HeaderChecksum",
    "DataChecksum",
    "Extension",
    "StoredWidth",
    "StoredHeight",
    "FormatVersion",
    "WrittenBy",
    "Offset",
    "Carved",
    "Problems",
];

fn checksum(valid: Option<bool>) -> Option<&'static str> {
    valid.map(|valid| if valid { "valid" } else { "invalid" })
}

fn values(r: &Record) -> Vec<Value> {
    vec![
        json!(r.source),
        json!(r.user),
        json!(r.cache),
        json!(r.entry_index),
        json!(format!("{:016X}", r.cache_id)),
        json!(r.identifier),
        json!(r.image_type),
        json!(r.width),
        json!(r.height),
        json!(r.data_size),
        json!(r.sha256),
        json!(r.image_file),
        json!(r.file_modified),
        json!(r.in_index),
        json!(r.index_caches),
        json!(r.index_flags),
        json!(checksum(r.header_checksum)),
        json!(checksum(r.data_checksum)),
        json!(r.extension),
        json!(r.stored_width),
        json!(r.stored_height),
        json!(r.format_version),
        json!(r.written_by),
        json!(r.offset),
        json!(r.carved),
        json!(r.problems),
    ]
}

fn csv_cell(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Array(items) => items.iter().map(csv_cell).collect::<Vec<_>>().join("; "),
        other => other.to_string(),
    }
}

fn write_records(
    w: Box<dyn Write>,
    output_type: ThumbcacheOutputType,
    records: &[Record],
) -> io::Result<()> {
    if output_type == ThumbcacheOutputType::Csv {
        let mut csv = csv::Writer::from_writer(w);
        csv.write_record(crate::output_schema::labels(CSV_HEADER.iter().copied())?)?;
        for record in records {
            csv.write_record(values(record).iter().map(csv_cell))?;
        }
        return csv.flush();
    }
    let mut w = w;
    for record in records {
        let object: serde_json::Map<String, Value> = CSV_HEADER
            .iter()
            .map(|name| (*name).to_owned())
            .zip(values(record))
            .collect();
        crate::output_schema::write_json(
            &mut w,
            &Value::Object(object),
            output_type == ThumbcacheOutputType::Json,
        )?;
        w.write_all(b"\n")?;
    }
    w.flush()
}

fn print_summary(records: &[Record], stats: &Stats, extractor: Option<&Extractor>, no_color: bool) {
    p(JunteiColor::Green.rdg(no_color), "Results Summary:", true);
    let mut files = fmt_num(stats.caches);
    if stats.empty > 0 {
        files.push_str(&format!(" (without entries: {})", fmt_num(stats.empty)));
    }
    if stats.failed > 0 {
        files.push_str(&format!(" (could not parse: {})", fmt_num(stats.failed)));
    }
    p_label(no_color, "Cache files parsed: ", &files);
    p_label(no_color, "Indexes parsed: ", &fmt_num(stats.indexes));
    if stats.other > 0 {
        p_label(
            no_color,
            "Other files with thumbnail cache names (not thumbnail caches): ",
            &fmt_num(stats.other),
        );
    }
    let entries: Vec<&Record> = records.iter().filter(|r| r.cache.is_some()).collect();
    let images = entries.iter().filter(|r| r.sha256.is_some()).count();
    let carved = entries.iter().filter(|r| r.carved).count();
    let mut line = format!(
        "{} (with image data: {}",
        fmt_num(entries.len()),
        fmt_num(images)
    );
    if carved > 0 {
        line.push_str(&format!(", carved: {}", fmt_num(carved)));
    }
    line.push(')');
    p_label(no_color, "Cache entries: ", &line);
    let slots = records.len() - entries.len();
    if slots > 0 {
        p_label(
            no_color,
            "Index entries without a cache entry read: ",
            &fmt_num(slots),
        );
    }
    let mismatches = entries
        .iter()
        .filter(|r| r.header_checksum == Some(false) || r.data_checksum == Some(false))
        .count();
    if mismatches > 0 {
        p_label(
            no_color,
            "Entries with a checksum mismatch: ",
            &fmt_num(mismatches),
        );
    }
    let mut users: BTreeMap<&str, usize> = BTreeMap::new();
    for record in &entries {
        *users
            .entry(record.user.as_deref().unwrap_or("(unknown)"))
            .or_default() += 1;
    }
    let mut shown: Vec<String> = users
        .iter()
        .take(5)
        .map(|(user, n)| format!("{user}: {}", fmt_num(*n)))
        .collect();
    if users.len() > shown.len() {
        shown.push("…".into());
    }
    if !users.is_empty() {
        p_label(no_color, "Cache entries by user: ", &shown.join(", "));
    }
    let damaged = records.iter().filter(|r| !r.problems.is_empty()).count();
    p_label(no_color, "With problems: ", &fmt_num(damaged));
    if let Some(x) = extractor {
        p_label(
            no_color,
            "Images saved: ",
            &format!("{} ({})", x.shown.display(), fmt_num(x.images)),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A version 32 entry with valid checksums.
    fn entry(cache_id: u64, identifier: &str, data: &[u8], width: u32, height: u32) -> Vec<u8> {
        let ident: Vec<u8> = identifier
            .encode_utf16()
            .flat_map(|u| u.to_le_bytes())
            .collect();
        let size = 56 + ident.len() + data.len();
        let mut out = b"CMMM".to_vec();
        out.extend((size as u32).to_le_bytes());
        out.extend(cache_id.to_le_bytes());
        for value in [ident.len() as u32, 0, data.len() as u32, width, height, 0] {
            out.extend(value.to_le_bytes());
        }
        out.extend(data_checksum(data).to_le_bytes());
        let checksum = crc64(u64::MAX, &out);
        out.extend(checksum.to_le_bytes());
        out.extend(ident);
        out.extend(data);
        out
    }

    /// A version 32 cache file of `entries` and a free entry holding `free` after its header.
    fn cache_with(entries: &[Vec<u8>], free: &[u8]) -> Vec<u8> {
        let body: Vec<u8> = entries.concat();
        let mut out = b"CMMM".to_vec();
        for value in [32u32, 4, 0, 24, 24 + body.len() as u32] {
            out.extend(value.to_le_bytes());
        }
        out.extend(body);
        let mut header = b"CMMM".to_vec();
        header.extend((56 + free.len() as u32).to_le_bytes());
        header.extend([0u8; 40]);
        let checksum = crc64(u64::MAX, &header);
        header.extend(checksum.to_le_bytes());
        out.extend(header);
        out.extend(free);
        out
    }

    fn cache(entries: &[Vec<u8>]) -> Vec<u8> {
        cache_with(entries, &[0u8; 64])
    }

    fn png(width: u32, height: u32) -> Vec<u8> {
        let mut out = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
        out.extend(width.to_be_bytes());
        out.extend(height.to_be_bytes());
        out.extend([8, 2, 0, 0, 0]);
        out
    }

    #[test]
    fn the_crc_table_is_thumbcache_dlls() {
        assert_eq!(CRC_TABLE[128], CRC_POLY);
        assert_eq!(CRC_TABLE[0], 0);
        // Each entry is the CRC of its index byte.
        for (i, value) in CRC_TABLE.iter().enumerate() {
            let mut crc = i as u64;
            for _ in 0..8 {
                crc = if crc & 1 == 1 {
                    (crc >> 1) ^ CRC_POLY
                } else {
                    crc >> 1
                };
            }
            assert_eq!(*value, crc);
        }
    }

    #[test]
    fn the_data_checksum_samples_four_bytes_of_every_400_after_the_first_1024() {
        let data: Vec<u8> = (0..1024 + 400 * 3 + 2)
            .map(|i| (i * 7 % 251) as u8)
            .collect();
        let mut second = 0;
        for start in [1024, 1424, 1824, 2224] {
            let end = (start + 4).min(data.len());
            second = crc64(second, &data[start..end]);
        }
        assert_eq!(data_checksum(&data), crc64(0, &data[..1024]) ^ second);
        assert_eq!(data_checksum(&data[..1024]), crc64(0, &data[..1024]));
        // Bytes outside the samples do not change it.
        let mut changed = data.clone();
        changed[1030] ^= 0xFF;
        assert_eq!(data_checksum(&changed), data_checksum(&data));
        changed[1425] ^= 0xFF;
        assert_ne!(data_checksum(&changed), data_checksum(&data));
    }

    #[test]
    fn cache_names_are_selected() {
        for name in [
            "thumbcache_256.db",
            "THUMBCACHE_IDX.DB",
            "thumbcache_wide_alternate.db",
            "thumbcache_custom_stream.db",
        ] {
            assert!(is_thumbcache_name(name), "{name}");
        }
        for name in [
            "thumbcache_.db",
            "thumbcache_256.db-journal",
            "iconcache_32.db",
            "Thumbs.db",
        ] {
            assert!(!is_thumbcache_name(name), "{name}");
        }
        assert!(is_index_name("Thumbcache_Idx.db"));
        assert!(!is_index_name("thumbcache_256.db"));
    }

    #[test]
    fn columns_keep_their_names_in_json() {
        for name in CSV_HEADER {
            assert_eq!(crate::output_schema::name(name), *name);
        }
    }

    #[test]
    fn every_version_names_as_many_caches_as_its_index_slots_hold() {
        for (version, slots) in [
            (Version::Vista, 5),
            (Version::Seven, 5),
            (Version::Eight, 9),
            (Version::EightOne, 11),
            (Version::Ten, 14),
        ] {
            assert_eq!(version.caches().len(), slots);
            let offsets = if version.early() { 5 } else { slots };
            let first = match version {
                Version::Vista => 20,
                Version::Seven => 12,
                _ => 16,
            };
            assert!(first + 4 * offsets <= version.slot_size());
            assert_eq!(Version::new(version.number()), Ok(version));
        }
        assert_eq!(Version::Ten.cache_name(9), "sr");
        assert_eq!(Version::Ten.cache_name(20), "type 20");
        assert!(Version::new(28).unwrap_err().contains("pre-release"));
        assert!(Version::new(33).is_err());
    }

    #[test]
    fn image_types_and_sizes_come_from_their_headers() {
        let mut bmp = b"BM".to_vec();
        bmp.extend([0u8; 12]);
        bmp.extend(40u32.to_le_bytes());
        bmp.extend(96i32.to_le_bytes());
        bmp.extend((-54i32).to_le_bytes());
        bmp.extend([0u8; 28]);
        assert_eq!(image_info(&bmp), ("BMP", Some((96, 54))));
        let mut core = b"BM".to_vec();
        core.extend([0u8; 12]);
        core.extend(12u32.to_le_bytes());
        core.extend(16u16.to_le_bytes());
        core.extend(9u16.to_le_bytes());
        assert_eq!(image_info(&core), ("BMP", Some((16, 9))));
        assert_eq!(image_info(&png(2400, 600)), ("PNG", Some((2400, 600))));
        // A JPEG: segments before the frame header, a fill byte and a progressive frame.
        let mut jpeg = vec![
            0xFF, 0xD8, 0xFF, 0xE0, 0, 4, 1, 2, 0xFF, 0xFF, 0xC2, 0, 11, 8,
        ];
        jpeg.extend(600u16.to_be_bytes());
        jpeg.extend(900u16.to_be_bytes());
        jpeg.extend([1, 1, 0x11, 0]);
        assert_eq!(image_info(&jpeg), ("JPEG", Some((900, 600))));
        // Huffman tables (0xC4) are not a frame header; the scan ends the search.
        let tables = [0xFF, 0xD8, 0xFF, 0xC4, 0, 4, 0, 0, 0xFF, 0xDA, 0, 2];
        assert_eq!(image_info(&tables), ("JPEG", None));
        assert_eq!(image_info(&jpeg[..12]), ("JPEG", None));
        assert_eq!(image_info(b"GIF89a"), ("unknown", None));
        assert_eq!(image_info(b"BM"), ("BMP", None));
    }

    #[test]
    fn entries_are_walked_and_free_space_is_searched() {
        let first = entry(0x1122334455667788, "1122334455667788", &png(32, 32), 32, 32);
        let second = entry(0x99, "::{645FF040-5081-101B-9F08-00AA002F954E}", b"", 0, 0);
        // An earlier entry left in the free space.
        let remnant = entry(0xAB, "ab", &png(8, 8), 8, 8);
        let mut free = vec![0u8; 16];
        free.extend(&remnant);
        free.extend([0u8; 16]);
        let data = cache_with(&[first.clone(), second.clone()], &free);
        let parsed = parse_cache(&data).unwrap();
        assert_eq!(parsed.version, Version::Ten);
        assert_eq!(parsed.name(), "256");
        assert!(parsed.problems.is_empty(), "{:?}", parsed.problems);
        let ids: Vec<(u64, bool)> = parsed.entries.iter().map(|e| (e.hash, e.carved)).collect();
        assert_eq!(
            ids,
            [(0x1122334455667788, false), (0x99, false), (0xAB, true)]
        );
        let walked = &parsed.entries[0];
        assert!(walked.header_valid);
        assert_eq!(walked.data_valid, Some(true));
        assert_eq!(walked.stored, Some((32, 32)));
        assert_eq!(walked.identifier, "1122334455667788");
        assert_eq!(walked.data, Some(24 + 56 + 32..24 + first.len()));
        let empty = &parsed.entries[1];
        assert_eq!(empty.data_size, 0);
        assert_eq!(empty.data_valid, Some(true));
        let carved = &parsed.entries[2];
        assert_eq!(carved.offset, 24 + first.len() + second.len() + 56 + 16);
        assert_eq!(carved.data_valid, Some(true));
    }

    #[test]
    fn carved_images_cannot_consume_the_next_live_cache_entry() {
        let old = entry(0xAB, "ab", &png(8, 8), 8, 8);
        let current = entry(0xCD, "cd", &png(16, 16), 16, 16);
        // Only part of a previous image survives in the free block. Its intact
        // header still gives its old length, extending into the next live entry.
        let mut data = cache_with(&[], &old[..old.len() - 8]);
        data.extend(current);
        let cache = parse_cache(&data).unwrap();
        assert_eq!(cache.entries.len(), 2);
        let stale = &cache.entries[0];
        assert!(stale.carved && stale.header_valid);
        assert!(stale.data.is_none() && stale.data_valid.is_none());
        assert!(!stale.problems.is_empty());
        let live = &cache.entries[1];
        assert!(!live.carved && live.data_valid == Some(true));
    }

    #[test]
    fn index_slots_are_read_by_version() {
        // Version 21: header, then 32-byte slots (hash, flags, 5 offsets).
        let mut data = b"IMMM".to_vec();
        for value in [21u32, 0, 1, 3, 0] {
            data.extend(value.to_le_bytes());
        }
        data.extend([0u8; 32]);
        data.extend(0x1234u64.to_le_bytes());
        data.extend(0x8000_0002u32.to_le_bytes());
        for offset in [24u32, u32::MAX, 0, 96, u32::MAX] {
            data.extend(offset.to_le_bytes());
        }
        data.extend([0u8; 32]);
        let index = parse_index(&data).unwrap();
        assert!(index.problems.is_empty(), "{:?}", index.problems);
        assert_eq!(index.slots.len(), 1);
        let slot = &index.slots[0];
        assert_eq!(slot.offset, 56);
        assert_eq!(slot.flags, "0x80000002");
        assert_eq!(slot.cache_names(index.version), ["32", "1024"]);
        assert_eq!(slot.modified, None);

        // Version 30: the slots end the file, whatever the header's size.
        let mut data = 0x0020_300Cu32.to_le_bytes().to_vec();
        data.extend(b"IMMM");
        data.extend(30u32.to_le_bytes());
        data.extend([0u8; 8]);
        data.extend(1u32.to_le_bytes());
        data.extend(2u32.to_le_bytes());
        data.extend([0u8; 100]);
        let mut slot = 0x77u64.to_le_bytes().to_vec();
        slot.extend(0x1E01Eu64.to_le_bytes());
        for n in 0..9u32 {
            slot.extend(if n == 3 { 24 } else { u32::MAX }.to_le_bytes());
        }
        slot.extend([0u8; 4]);
        data.extend(&slot);
        data.extend([0u8; 56]);
        let index = parse_index(&data).unwrap();
        assert_eq!(index.version, Version::Eight);
        assert_eq!(index.slots.len(), 1);
        assert_eq!(index.slots[0].flags, "0x000000000001E01E");
        assert_eq!(index.slots[0].cache_names(Version::Eight), ["96"]);
    }

    #[test]
    fn damaged_input_never_panics() {
        let first = entry(0x10, "10", &png(16, 16), 16, 16);
        let long: Vec<u8> = (0..3000).map(|i| (i % 256) as u8).collect();
        let second = entry(0x20, "20", &long, 0, 0);
        let data = cache(&[first, second]);
        for end in 0..data.len() {
            let _ = parse_cache(&data[..end]);
        }
        // Every byte of the headers changed.
        for at in 0..200 {
            let mut changed = data.clone();
            changed[at] ^= 0xA5;
            let _ = parse_cache(&changed);
            changed[at] = 0xFF;
            let _ = parse_cache(&changed);
        }
        let mut index = 0x0020_300Cu32.to_le_bytes().to_vec();
        index.extend(b"IMMM");
        index.extend(32u32.to_le_bytes());
        index.extend([0u8; 8]);
        index.extend(1u32.to_le_bytes());
        index.extend(2u32.to_le_bytes());
        index.resize(144 + 2 * 72, 0);
        index[144] = 1;
        for end in 0..index.len() {
            let _ = parse_index(&index[..end]);
        }
        for at in 0..32 {
            let mut changed = index.clone();
            changed[at] = 0xFF;
            let _ = parse_index(&changed);
        }
        let _ = parse_cache(b"CMMM\xff\xff\xff\xff");
        let _ = parse_index(b"\0\0\0\0IMMM\x1e\0\0\0");
    }
}
