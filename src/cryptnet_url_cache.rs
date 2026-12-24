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

//! `parse-file cryptnet-url-cache`: CryptoAPI's URL cache, where Windows keeps what it downloads
//! for certificate checks (CRLs, OCSP responses, certificates and the certificate trust lists)
//! and everything `certutil -urlcache` downloads. Each profile has one cache folder,
//! `…\AppData\LocalLow\Microsoft\CryptnetUrlCache` (AppContainer apps:
//! `…\AppData\Local\Packages\<package>\AC\Microsoft\CryptnetUrlCache`), with two subfolders:
//!
//! - `MetaData\<name>`: a 116-byte header, then the URL and the ETag in UTF-16LE, each with its
//!   NUL. After its size (112), the header holds the URL's size in bytes and the last sync time,
//!   then the three structures `wincrypt.h` documents, in this order:
//!   `CRYPTNET_URL_CACHE_PRE_FETCH_INFO` (40 bytes), `CRYPTNET_URL_CACHE_FLUSH_INFO` (16) and
//!   `CRYPTNET_URL_CACHE_RESPONSE_INFO` (32, with the ETag's size in bytes where the in-memory
//!   structure has its pointer), and last the size of the content.
//! - `Content\<name>`: the bytes downloaded, under the same name.
//!
//! Windows names an entry after the MD5 of its URL in UTF-16LE (upper-case hexadecimal); an OCSP
//! response's name is another hash, `_`, and that MD5. All times are FILETIMEs in UTC.
//!
//! One record per MetaData file, with its Content file's hashes and what it starts with, and one
//! per Content file that no MetaData file names.

use crate::cli::{CryptnetUrlCacheOptions, CryptnetUrlCacheOutputType};
use crate::color::JunteiColor;
use crate::lnk::filetime;
use crate::powershell_history::parts;
use crate::progress;
use crate::util::{self, error_msg, fmt_num, hex_lower, p, p_label};
use indicatif::ProgressBar;
use md5::Md5;
use serde_json::{Map, Value as Json, json};
use sha1::Sha1;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

/// Files that could not be read are printed up to this many; the rest are only counted.
const MAX_PRINTED_ERRORS: usize = 20;
/// Values listed per summary list.
const MAX_PRINTED_VALUES: usize = 10;
/// Larger files are not MetaData files: the header, a URL and an ETag.
const MAX_METADATA_SIZE: u64 = 1024 * 1024;
/// The header before the URL.
const HEADER: usize = 116;
/// The header's first value: the size of everything before the content size.
const HEADER_SIZE: u32 = 112;
/// `cbSize` of the three structures, as written on disk.
const PRE_FETCH_SIZE: u32 = 40;
const FLUSH_SIZE: u32 = 16;
const RESPONSE_SIZE: u32 = 32;
const LAYOUT: [u32; 4] = [HEADER_SIZE, PRE_FETCH_SIZE, FLUSH_SIZE, RESPONSE_SIZE];
/// `CRYPTNET_URL_CACHE_DISABLE_FLUSH`.
const DISABLE_FLUSH: u32 = 0xFFFF_FFFF;
/// `CRYPTNET_URL_CACHE_RESPONSE_VALIDATED`.
const RESPONSE_VALIDATED: u16 = 0x8000;
/// How much of a Content file decides what it starts with.
const HEAD_BYTES: usize = 4096;

// --- finding the caches -----------------------------------------------------------------------

fn named(path: &Path, name: &str) -> bool {
    path.file_name()
        .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(name))
}

/// The files `-d`, `auto-parse` and disk-image staging select: anything in the `MetaData` or
/// `Content` folder of a `CryptnetUrlCache` folder.
pub(crate) fn is_cache_path(path: &Path) -> bool {
    path.parent().is_some_and(|folder| {
        (named(folder, "MetaData") || named(folder, "Content"))
            && folder
                .parent()
                .is_some_and(|cache| named(cache, "CryptnetUrlCache"))
    })
}

/// All the inputs are kept, including case variants on a case-sensitive evidence drive.
/// A pair may have only one side when the other file is missing or ambiguous.
struct Pair {
    metadata: Option<PathBuf>,
    content: Option<PathBuf>,
    collision: bool,
}

impl Pair {
    fn paths(&self) -> impl Iterator<Item = &PathBuf> {
        self.metadata.iter().chain(&self.content)
    }
}

#[derive(Default)]
struct Candidates {
    metadata: Vec<PathBuf>,
    content: Vec<PathBuf>,
}

impl Candidates {
    fn groups(self, fold_case: bool) -> impl Iterator<Item = Self> {
        let mut groups = BTreeMap::<_, Self>::new();
        for (files, is_meta) in [(self.metadata, true), (self.content, false)] {
            for path in files {
                let name = path.file_name().unwrap_or_default();
                let key = if fold_case {
                    name.to_ascii_uppercase()
                } else {
                    name.to_owned()
                };
                let group = groups.entry(key).or_default();
                if is_meta {
                    group.metadata.push(path);
                } else {
                    group.content.push(path);
                }
            }
        }
        groups.into_values()
    }

    fn unique(&self) -> bool {
        self.metadata.len() <= 1 && self.content.len() <= 1
    }

    fn into_pair(mut self, collision: bool) -> Pair {
        debug_assert!(self.unique());
        Pair {
            metadata: self.metadata.pop(),
            content: self.content.pop(),
            collision,
        }
    }

    /// Match case-insensitively only when both names are unique. Where several
    /// spellings exist, use exact names only. Even an exact match can be
    /// ambiguous if e.g. Content/ABC and content/ABC both exist.
    fn pairs(self) -> Vec<Pair> {
        let mut pairs = Vec::new();
        for group in self.groups(true) {
            if group.unique() {
                pairs.push(group.into_pair(false));
                continue;
            }
            for mut exact in group.groups(false) {
                if exact.unique() {
                    pairs.push(exact.into_pair(true));
                } else {
                    // read_dir order can vary when the folders themselves
                    // differ only in case.
                    exact.metadata.sort();
                    exact.content.sort();
                    pairs.extend(exact.metadata.into_iter().map(|path| Pair {
                        metadata: Some(path),
                        content: None,
                        collision: true,
                    }));
                    pairs.extend(exact.content.into_iter().map(|path| Pair {
                        metadata: None,
                        content: Some(path),
                        collision: true,
                    }));
                }
            }
        }
        pairs
    }
}

/// One cache folder, including any problems listing its two sides.
struct Cache {
    shown: String,
    profile: String,
    package: String,
    entries: Vec<Pair>,
    /// Other entries in this cache, protected from clobbering even for -f.
    other_inputs: Vec<PathBuf>,
    errors: Vec<String>,
}

impl Cache {
    fn paths(&self) -> impl Iterator<Item = &PathBuf> {
        self.entries.iter().flat_map(Pair::paths)
    }
}

/// List just the two immediate cache subfolders. Keep the actual spelling of
/// every path. A directory we could not read does not establish a missing file.
fn cache_files(
    root: &Path,
    single: Option<&Path>,
    other_inputs: &mut Vec<PathBuf>,
    errors: &mut Vec<String>,
) -> Candidates {
    let mut files = Candidates::default();
    if let Some(single) = single
        && !single.parent().is_some_and(|p| named(p, "MetaData"))
    {
        files.metadata.push(single.to_owned());
        return files;
    }
    let dirs = match root.read_dir() {
        Ok(dirs) => dirs,
        Err(e) => {
            errors.push(format!("Could not list the cache: {e}"));
            return files;
        }
    };
    for dir in dirs {
        let dir = match dir {
            Ok(dir) => dir,
            Err(e) => {
                errors.push(format!("Could not list the cache: {e}"));
                continue;
            }
        };
        let path = dir.path();
        let side = if named(&path, "MetaData") {
            &mut files.metadata
        } else if named(&path, "Content") {
            &mut files.content
        } else {
            continue;
        };
        let result = (|| -> io::Result<()> {
            if !dir.file_type()?.is_dir() {
                return Err(io::Error::other(
                    "expected a directory, symbolic links are not followed",
                ));
            }
            for entry in path.read_dir()? {
                let entry = match entry {
                    Ok(entry) => entry,
                    Err(e) => {
                        errors.push(format!("Could not list a cache entry: {e}"));
                        continue;
                    }
                };
                if let Some(single) = single
                    && !entry
                        .file_name()
                        .eq_ignore_ascii_case(single.file_name().unwrap_or_default())
                {
                    // The output can be a hard link to a sibling. Keep its path
                    // for the identity check without parsing or hashing it.
                    other_inputs.push(entry.path());
                    continue;
                }
                // Retry unreadable entries individually when opening them.
                if !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                    side.push(entry.path());
                }
            }
            Ok(())
        })();
        if let Err(e) = result {
            errors.push(format!(
                "Could not list {}: {e}",
                dir.file_name().to_string_lossy()
            ));
        }
    }
    files
}

/// Work back from the cache, stopping at the profile boundary. A copy might
/// be in the examiner's own Users/.../Desktop or AppData/Local/Temp folder.
fn profile_of(root: &Path) -> (String, String) {
    let names = parts(root);
    let Some((_, parent)) = names.split_last() else {
        return Default::default();
    };
    let (profile, package) = match parent {
        [base @ .., data, low, ms]
            if data.eq_ignore_ascii_case("AppData")
                && low.eq_ignore_ascii_case("LocalLow")
                && ms.eq_ignore_ascii_case("Microsoft") =>
        {
            (base, String::new())
        }
        [base @ .., data, local, packages, app, ac, ms]
            if data.eq_ignore_ascii_case("AppData")
                && local.eq_ignore_ascii_case("Local")
                && packages.eq_ignore_ascii_case("Packages")
                && ac.eq_ignore_ascii_case("AC")
                && ms.eq_ignore_ascii_case("Microsoft") =>
        {
            (base, app.clone())
        }
        [base @ .., packages, app, ac, ms]
            if packages.eq_ignore_ascii_case("Packages")
                && ac.eq_ignore_ascii_case("AC")
                && ms.eq_ignore_ascii_case("Microsoft") =>
        {
            (base, app.clone())
        }
        // A collector may keep the profile folder but flatten its AppData tree.
        _ if named(root, "CryptnetUrlCache") => (parent, String::new()),
        _ => return Default::default(),
    };
    let account = match profile {
        [.., config, system]
            if config.eq_ignore_ascii_case("config")
                && system.eq_ignore_ascii_case("systemprofile") =>
        {
            if matches!(profile, [.., dir, _, _] if dir.eq_ignore_ascii_case("SysWOW64")) {
                "SYSTEM (SysWOW64)".to_owned()
            } else {
                "SYSTEM".to_owned()
            }
        }
        [.., dir, user]
            if ["Users", "ServiceProfiles"]
                .iter()
                .any(|d| dir.eq_ignore_ascii_case(d)) =>
        {
            user.clone()
        }
        _ => String::new(),
    };
    (account, package)
}

fn cache_at(root: &Path, input: &Path, single: Option<&Path>) -> Option<Cache> {
    let mut errors = Vec::new();
    let mut other_inputs = Vec::new();
    let mut files = cache_files(root, single, &mut other_inputs, &mut errors);
    // Resolve the spelling stored on disk before pairing. On Windows the
    // caller can supply a different case. If the directory couldn't be
    // listed, we can still try to open the explicitly requested file.
    let selected = single.map(|path| {
        if let Some(found) = files.metadata.iter().find(|p| *p == path).or_else(|| {
            files
                .metadata
                .iter()
                .find(|p| same_file::is_same_file(p, path).unwrap_or(false))
        }) {
            return found.clone();
        }
        files.metadata.push(path.to_owned());
        path.to_owned()
    });
    let mut entries = files.pairs();
    if let Some(path) = selected {
        entries.retain(|pair| {
            if pair.metadata.as_ref() == Some(&path) {
                true
            } else {
                other_inputs.extend(pair.paths().cloned());
                false
            }
        });
    }
    if entries.is_empty() && errors.is_empty() {
        return None;
    }
    let (profile, package) = profile_of(root);
    // A side selected directly (-d MetaData or -d Content) is below the
    // cache root. Never fall back to displaying the examiner's absolute path.
    let shown = root
        .strip_prefix(input)
        .map(|path| parts(path).join("/"))
        .unwrap_or_default();
    Some(Cache {
        shown,
        profile,
        package,
        entries,
        other_inputs,
        errors,
    })
}

/// A generic Content or MetaData folder might belong to a different
/// application. For a renamed cache require a plausible filename or header.
fn recognizable(cache: &Cache) -> bool {
    cache.paths().any(|path| {
        path.file_name()
            .and_then(|s| s.to_str())
            .and_then(cache_key)
            .is_some()
    }) || cache
        .entries
        .iter()
        .filter_map(|e| e.metadata.as_deref())
        .any(|path| {
            let mut header = [0; HEADER];
            regular_file(path).is_ok_and(|m| m.len() <= MAX_METADATA_SIZE)
                && File::open(path)
                    .and_then(|mut f| f.read_exact(&mut header))
                    .is_ok()
                && layout(&header) == LAYOUT
        })
}

/// Use an absolute input for discovery, even when the command was run from inside
/// the cache. The reported paths are always relative to the evidence.
fn find_caches(dir: &Path) -> Vec<Cache> {
    let mut roots = BTreeSet::new();
    // An evidence export can itself be named Content. Keep walking it for
    // actual caches, even when checking its parent for a matching side.
    if (named(dir, "MetaData") || named(dir, "Content"))
        && let Some(parent) = dir.parent()
    {
        roots.insert(parent.to_path_buf());
    }
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        if named(&d, "CryptnetUrlCache") {
            roots.insert(d);
            continue;
        }
        let Ok(entries) = d.read_dir() else {
            continue;
        };
        for entry in entries.flatten() {
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                let path = entry.path();
                if d == dir && (named(&path, "MetaData") || named(&path, "Content")) {
                    roots.insert(d.clone());
                }
                stack.push(path);
            }
        }
    }
    roots
        .iter()
        .filter_map(|root| {
            let cache = cache_at(root, dir, None)?;
            (named(root, "CryptnetUrlCache") || recognizable(&cache)).then_some(cache)
        })
        .collect()
}

// --- MetaData -----------------------------------------------------------------------------------

fn u16_at(data: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([data[offset], data[offset + 1]])
}

fn u32_at(data: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(data[offset..offset + 4].try_into().unwrap())
}

fn u64_at(data: &[u8], offset: usize) -> u64 {
    u64::from_le_bytes(data[offset..offset + 8].try_into().unwrap())
}

/// The three `wincrypt.h` structures, when the header has their sizes.
#[derive(Debug, Default)]
struct Info {
    /// `CRYPTNET_URL_CACHE_PRE_FETCH_INFO`.
    object_type: u32,
    pre_fetch_error: u32,
    this_update: u64,
    next_update: u64,
    publish_time: u64,
    /// `CRYPTNET_URL_CACHE_FLUSH_INFO`.
    exempt_seconds: u32,
    expire_time: u64,
    /// `CRYPTNET_URL_CACHE_RESPONSE_INFO`.
    response_type: u16,
    response_flags: u16,
    last_modified: u64,
    max_age: u32,
    proxy_id: u32,
}

/// What a MetaData file holds.
#[derive(Debug, Default)]
struct Meta {
    last_sync: u64,
    url: Option<String>,
    /// The decoded URL can be checked against the original cache key.
    url_intact: bool,
    etag: Option<String>,
    content_size: Option<u32>,
    info: Option<Info>,
    problems: Vec<String>,
}

/// UTF-16LE text without its NUL. A string that is not UTF-16 keeps its readable part.
fn utf16(bytes: &[u8], what: &str, problems: &mut Vec<String>) -> String {
    if bytes.is_empty() {
        return String::new();
    }
    let units = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_le_bytes(*pair));
    let mut bad = false;
    let text: String = char::decode_utf16(units)
        .map(|c| {
            c.unwrap_or_else(|_| {
                bad = true;
                char::REPLACEMENT_CHARACTER
            })
        })
        .collect();
    if bad {
        problems.push(format!(
            "The {what} contains invalid UTF-16. U+FFFD replaces invalid units."
        ));
    }
    let text = text.strip_suffix('\0').unwrap_or_else(|| {
        problems.push(format!("The {what} has no NUL terminator"));
        &text
    });
    if text.contains('\0') {
        problems.push(format!("The {what} contains an embedded NUL"));
        return text.replace('\0', "\u{FFFD}");
    }
    text.to_owned()
}

/// Structure sizes at their fixed offsets, after checking the minimum length.
fn layout(data: &[u8]) -> [u32; 4] {
    [0, 0x18, 0x40, 0x50].map(|offset| u32_at(data, offset))
}

/// Decode a MetaData file. A damaged one still gives what it can, with its problems.
fn parse_metadata(data: &[u8]) -> Meta {
    let mut meta = Meta::default();
    if data.len() < HEADER {
        meta.problems.push(format!(
            "Shorter than the {HEADER}-byte header ({} bytes)",
            data.len()
        ));
        return meta;
    }
    let sizes = layout(data);
    // Do not interpret arbitrary bytes at 0x10 as a download timestamp.
    // An intact outer header or all three inner sizes can identify the layout.
    if sizes[0] != HEADER_SIZE && sizes[1..] != LAYOUT[1..] {
        meta.problems
            .push("Unrecognized MetaData header. The offsets of its fields are unknown.".into());
        return meta;
    }
    let mut time = |offset, field| {
        let ticks = u64_at(data, offset);
        if ticks > crate::lnk::MAX_FILETIME {
            meta.problems
                .push(format!("{field} is outside the supported FILETIME range"));
            0
        } else {
            ticks
        }
    };
    meta.last_sync = time(0x10, "LastSyncTime");
    if sizes == LAYOUT {
        meta.info = Some(Info {
            object_type: u32_at(data, 0x1C),
            pre_fetch_error: u32_at(data, 0x20),
            this_update: time(0x28, "ThisUpdate"),
            next_update: time(0x30, "NextUpdate"),
            publish_time: time(0x38, "PublishTime"),
            exempt_seconds: u32_at(data, 0x44),
            expire_time: time(0x48, "ExpireTime"),
            response_type: u16_at(data, 0x54),
            response_flags: u16_at(data, 0x56),
            last_modified: time(0x58, "LastModified"),
            max_age: u32_at(data, 0x60),
            proxy_id: u32_at(data, 0x68),
        });
    } else {
        meta.problems.push(format!(
            "Not the known header layout (sizes {}, expected {HEADER_SIZE}, {PRE_FETCH_SIZE}, \
             {FLUSH_SIZE} and {RESPONSE_SIZE}); only the URL, ETag, last sync time and content \
             size were read",
            sizes.map(|s| s.to_string()).join(", ")
        ));
    }
    meta.content_size = Some(u32_at(data, 0x70));
    let url_size = u32_at(data, 0x0C) as usize;
    let etag_size = u32_at(data, 0x64) as usize;
    let rest = &data[HEADER..];
    if !url_size.is_multiple_of(2) || !etag_size.is_multiple_of(2) {
        meta.problems.push(format!(
            "The URL ({url_size} bytes) or ETag ({etag_size} bytes) has an odd size"
        ));
    }
    let Some(url) = rest.get(..url_size) else {
        meta.problems.push(format!(
            "The URL ({url_size} bytes) runs past the end of the file ({} bytes after the header)",
            rest.len()
        ));
        return meta;
    };
    let before = meta.problems.len();
    let decoded = utf16(url, "URL", &mut meta.problems);
    if decoded.is_empty() {
        meta.problems.push("The URL is empty".into());
    } else {
        meta.url_intact = url_size.is_multiple_of(2) && meta.problems.len() == before;
        meta.url = Some(decoded);
    }
    let rest = &rest[url_size..];
    let Some(etag) = rest.get(..etag_size) else {
        meta.problems.push(format!(
            "The ETag ({etag_size} bytes) runs past the end of the file ({} bytes after the URL)",
            rest.len()
        ));
        return meta;
    };
    meta.etag = Some(utf16(etag, "ETag", &mut meta.problems));
    if rest.len() > etag_size {
        meta.problems.push(format!(
            "{} bytes after the ETag",
            fmt_num(rest.len() - etag_size)
        ));
    }
    meta
}

/// The MD5 of a URL in UTF-16LE, as Windows names a cache entry.
fn url_md5(url: &str) -> String {
    let bytes: Vec<u8> = url.encode_utf16().flat_map(u16::to_le_bytes).collect();
    hex_lower(&Md5::digest(&bytes)).to_ascii_uppercase()
}

/// The URL hash in a cache name. An OCSP name has one additional hash.
fn cache_key(name: &str) -> Option<&str> {
    let hash = |s: &str| s.len() == 32 && s.bytes().all(|b| b.is_ascii_hexdigit());
    let key = match name.split_once('_') {
        Some((prefix, key)) if hash(prefix) => key,
        Some(_) => return None,
        None => name,
    };
    hash(key).then_some(key)
}

fn name_matches(name: &str, url: &str) -> bool {
    cache_key(name).is_some_and(|key| key.eq_ignore_ascii_case(&url_md5(url)))
}

/// The host of a URL, in lower case, without user information or port.
fn host(url: &str) -> String {
    let Some((_, rest)) = url.split_once("://") else {
        return String::new();
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host = authority.rsplit('@').next().unwrap_or_default();
    let host = if host.starts_with('[') {
        host.split_inclusive(']').next().unwrap_or(host)
    } else {
        host.split(':').next().unwrap_or(host)
    };
    host.to_ascii_lowercase()
}

/// `dwObjectType` of `CRYPTNET_URL_CACHE_PRE_FETCH_INFO`.
fn object_type(value: u32) -> String {
    match value {
        0 => "None".into(),
        1 => "Blob".into(),
        2 => "CRL".into(),
        3 => "OCSP".into(),
        5 => "AutoRootCab".into(),
        6 => "DisallowedCertCab".into(),
        7 => "PinRulesCab".into(),
        other => format!("Unknown ({other})"),
    }
}

/// Whether an object type is one of the certificate trust list CABs Windows Update publishes.
fn trust_list_cab(value: u32) -> bool {
    matches!(value, 5..=7)
}

/// `dwError` of `CRYPTNET_URL_CACHE_PRE_FETCH_INFO`; empty without pre-fetch information.
fn pre_fetch_status(info: &Info) -> String {
    if info.object_type == 0 {
        return String::new();
    }
    match info.pre_fetch_error {
        0 => "Pending".into(),
        4304 => "OCSP offline".into(),
        4350 => "Unchanged".into(),
        13 => "Invalid content".into(),
        other => format!("Error {other}"),
    }
}

/// `dwExemptSeconds` of `CRYPTNET_URL_CACHE_FLUSH_INFO`.
fn flush_exemption(value: u32) -> String {
    match value {
        0 => "Default".into(),
        DISABLE_FLUSH => "Disabled".into(),
        seconds => seconds.to_string(),
    }
}

/// `wResponseType` of `CRYPTNET_URL_CACHE_RESPONSE_INFO`.
fn response_type(value: u16) -> String {
    match value {
        0 => "None".into(),
        1 => "HTTP".into(),
        other => format!("Unknown ({other})"),
    }
}

/// `wResponseFlags`: `Validated`, and any other bits in hexadecimal.
fn response_flags(value: u16) -> String {
    let mut out = Vec::new();
    if value & RESPONSE_VALIDATED != 0 {
        out.push("Validated".to_owned());
    }
    let other = value & !RESPONSE_VALIDATED;
    if other != 0 {
        out.push(format!("0x{other:04X}"));
    }
    out.join(", ")
}

// --- Content ------------------------------------------------------------------------------------

/// A Content file's size, hashes and what it starts with.
#[derive(Debug, Default)]
struct Content {
    size: u64,
    md5: String,
    sha1: String,
    sha256: String,
    kind: &'static str,
}

/// Whether the file is one DER-encoded ASN.1 SEQUENCE: a certificate, a CRL, an OCSP response or
/// a PKCS #7 message.
fn single_der(head: &[u8], size: u64) -> bool {
    let (Some(&0x30), Some(&first)) = (head.first(), head.get(1)) else {
        return false;
    };
    let (header, length) = if first < 0x80 {
        (2, u64::from(first))
    } else if (0x81..=0x84).contains(&first) {
        let count = usize::from(first & 0x7F);
        let Some(bytes) = head.get(2..2 + count) else {
            return false;
        };
        (
            2 + count as u64,
            bytes.iter().fold(0u64, |n, &b| (n << 8) | u64::from(b)),
        )
    } else {
        return false;
    };
    header + length == size
}

/// Whether the start of the file is text: UTF-8 (a character cut at the end of what was read
/// counts) without control characters other than tab, line breaks and form feed, or UTF-16 with
/// a byte order mark.
fn text(head: &[u8], cut: bool) -> bool {
    if head.starts_with(&[0xFF, 0xFE]) || head.starts_with(&[0xFE, 0xFF]) {
        return true;
    }
    let valid = match std::str::from_utf8(head) {
        Ok(s) => s,
        Err(e) if cut && e.error_len().is_none() => {
            std::str::from_utf8(&head[..e.valid_up_to()]).unwrap_or_default()
        }
        Err(_) => return false,
    };
    !valid.is_empty()
        && valid
            .chars()
            .all(|c| !c.is_control() || matches!(c, '\t' | '\n' | '\r' | '\x0C'))
}

/// What a file starts with.
fn kind_of(head: &[u8], size: u64) -> &'static str {
    const SIGNATURES: &[(&[u8], &str)] = &[
        (b"MZ", "PE"),
        (b"\x7FELF", "ELF"),
        (b"MSCF", "CAB"),
        (b"PK\x03\x04", "ZIP"),
        (b"PK\x05\x06", "ZIP"),
        (b"7z\xBC\xAF\x27\x1C", "7z"),
        (b"Rar!\x1A\x07", "RAR"),
        (b"\x1F\x8B", "GZIP"),
        (b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1", "OLE"),
        (b"%PDF", "PDF"),
        (b"-----BEGIN", "PEM"),
    ];
    if size == 0 {
        return "Empty";
    }
    if let Some((_, kind)) = SIGNATURES.iter().find(|(magic, _)| head.starts_with(magic)) {
        return kind;
    }
    if single_der(head, size) {
        "ASN.1"
    } else if text(head, (head.len() as u64) < size) {
        "Text"
    } else {
        "Data"
    }
}

fn read_content(path: &Path) -> io::Result<Content> {
    regular_file(path)?;
    let mut file = File::open(path)?;
    let (mut md5, mut sha1, mut sha256) = (Md5::new(), Sha1::new(), Sha256::new());
    let mut head = Vec::with_capacity(HEAD_BYTES);
    let mut buffer = vec![0u8; 1024 * 1024];
    let mut size = 0u64;
    loop {
        let n = file.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        let chunk = &buffer[..n];
        if head.len() < HEAD_BYTES {
            head.extend_from_slice(&chunk[..chunk.len().min(HEAD_BYTES - head.len())]);
        }
        md5.update(chunk);
        sha1.update(chunk);
        sha256.update(chunk);
        size += n as u64;
    }
    Ok(Content {
        size,
        md5: hex_lower(&md5.finalize()),
        sha1: hex_lower(&sha1.finalize()),
        sha256: hex_lower(&sha256.finalize()),
        kind: kind_of(&head, size),
    })
}

// --- records ------------------------------------------------------------------------------------

/// One cache entry: a MetaData file with its Content file, or a Content file alone.
#[derive(Debug, Default)]
struct Record {
    profile: String,
    package: String,
    meta: Option<Meta>,
    /// The MetaData file's name; for a Content file alone, its own.
    name: String,
    content: Option<Content>,
    /// The MetaData file, shown as below the input directory.
    source: String,
    /// The Content file, shown the same way, when there is one.
    content_file: String,
    /// A name collision or incomplete listing prevents inferring a deletion.
    uncertain_pair: bool,
    problems: Vec<String>,
}

impl Record {
    fn url(&self) -> &str {
        self.meta
            .as_ref()
            .and_then(|m| m.url.as_deref())
            .unwrap_or_default()
    }

    fn info(&self) -> Option<&Info> {
        self.meta.as_ref().and_then(|m| m.info.as_ref())
    }

    fn last_sync(&self) -> String {
        self.meta
            .as_ref()
            .map_or_else(String::new, |m| filetime(m.last_sync))
    }

    fn object_type(&self) -> String {
        self.info()
            .map_or_else(String::new, |i| object_type(i.object_type))
    }

    fn content_kind(&self) -> &'static str {
        self.content.as_ref().map_or("", |c| c.kind)
    }

    /// The size the MetaData file gives, or a Content file's own size without one.
    fn content_size(&self) -> Option<u64> {
        self.meta
            .as_ref()
            .and_then(|m| m.content_size)
            .map(u64::from)
            .or_else(|| self.content.as_ref().map(|c| c.size))
    }

    fn name_matches(&self) -> Option<bool> {
        self.meta
            .as_ref()
            .filter(|m| m.url_intact)?
            .url
            .as_deref()
            .map(|url| name_matches(&self.name, url))
    }

    /// Content that is not certificate data: not a certificate, CRL or OCSP response (DER or
    /// PEM), not empty, and not a CAB unless it is one of Windows Update's trust list CABs.
    fn not_certificate_data(&self) -> bool {
        match self.content_kind() {
            "" | "ASN.1" | "PEM" | "Empty" => false,
            "CAB" => !self.info().is_some_and(|i| trust_list_cab(i.object_type)),
            _ => true,
        }
    }

    fn all_problems(&self) -> Vec<String> {
        let mut out: Vec<String> = self
            .meta
            .iter()
            .flat_map(|m| m.problems.iter().cloned())
            .collect();
        out.extend(self.problems.iter().cloned());
        out
    }
}

/// A cache copied onto another system can contain links or special files.
/// Never read bytes from outside the cache through an automatically paired file.
fn regular_file(path: &Path) -> io::Result<std::fs::Metadata> {
    let meta = path.symlink_metadata()?;
    if meta.is_symlink() {
        return Err(io::Error::other("symbolic links are not followed"));
    }
    if !meta.is_file() {
        return Err(io::Error::other("not a regular file"));
    }
    Ok(meta)
}

fn read_metadata(path: &Path) -> io::Result<Meta> {
    let size = regular_file(path)?.len();
    if size > MAX_METADATA_SIZE {
        return Err(io::Error::other(format!(
            "too large for a MetaData file ({size} bytes)"
        )));
    }
    let mut data = Vec::with_capacity(size as usize);
    File::open(path)?
        .take(MAX_METADATA_SIZE + 1)
        .read_to_end(&mut data)?;
    if data.len() as u64 > MAX_METADATA_SIZE {
        return Err(io::Error::other("grew beyond the size limit while reading"));
    }
    Ok(parse_metadata(&data))
}

/// Match the paths before reading either file. A damaged or unreadable side
/// must not hide its counterpart or make it look like an orphan.
fn read_entry(cache: &Cache, pair: &Pair) -> Record {
    let mut record = Record {
        profile: cache.profile.clone(),
        package: cache.package.clone(),
        uncertain_pair: pair.collision || !cache.errors.is_empty(),
        problems: cache.errors.clone(),
        ..Default::default()
    };
    if pair.collision {
        record.problems.push(
            "The cache name is ambiguous when ignoring case. Only unique exact names are paired."
                .into(),
        );
    }
    if let Some(path) = &pair.metadata {
        record.name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        record.source = if path.parent().is_some_and(|p| named(p, "MetaData")) {
            shown(&cache.shown, path)
        } else {
            record.name.clone()
        };
        match read_metadata(path) {
            Ok(meta) => {
                record.meta = Some(meta);
                if record.name_matches() == Some(false) {
                    record
                        .problems
                        .push("The file's name is not the MD5 of its URL".into());
                }
            }
            Err(e) => record
                .problems
                .push(format!("Could not read the MetaData file: {e}")),
        }
    } else if !record.uncertain_pair {
        record
            .problems
            .push("No MetaData file has this name".into());
    }
    if let Some(path) = &pair.content {
        record.content_file = shown(&cache.shown, path);
        add_content(&mut record, path);
    } else if !record.uncertain_pair {
        record.problems.push("No Content file has this name".into());
    }
    if pair.paths().any(|path| path.to_str().is_none()) {
        record.problems.push(
            "The source path contains non-Unicode bytes; its displayed spelling uses U+FFFD".into(),
        );
    }
    record
}

fn add_content(record: &mut Record, path: &Path) {
    match read_content(path) {
        Ok(content) => {
            if let Some(expected) = record.meta.as_ref().and_then(|m| m.content_size)
                && u64::from(expected) != content.size
            {
                record.problems.push(format!(
                    "The Content file has {} bytes; the MetaData file says {}",
                    content.size, expected
                ));
            }
            record.content = Some(content);
        }
        Err(e) => record
            .problems
            .push(format!("Could not read the Content file: {e}")),
    }
}

/// A path below the input (`base`, already shown), with `/` between its names.
fn shown(base: &str, path: &Path) -> String {
    let mut names = parts(path);
    // Keep the cache folder's own path and the file's two last names.
    let tail: Vec<String> = names.split_off(names.len().saturating_sub(2));
    if base.is_empty() {
        tail.join("/")
    } else {
        format!("{base}/{}", tail.join("/"))
    }
}

// --- run ----------------------------------------------------------------------------------------

/// Run the command; returns the exit status.
pub fn run(opts: &CryptnetUrlCacheOptions) -> i32 {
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
    let caches = match (&opts.filepath, &opts.directory) {
        (Some(f), _) => {
            if !f.is_file() {
                report_error(None, &format!("The file does not exist: {}", f.display()));
                return 1;
            }
            let path = match std::path::absolute(f) {
                Ok(p) => p,
                Err(e) => {
                    report_error(None, &format!("Could not resolve {}: {e}", f.display()));
                    return 1;
                }
            };
            let folder = path.parent().unwrap_or(Path::new(""));
            if named(folder, "Content") {
                report_error(
                    None,
                    "Use -f with a MetaData file or -d with the Content folder.",
                );
                return 1;
            }
            let root = if named(folder, "MetaData") {
                // The fallback for an unlistable cache must not undo the
                // directory walk's refusal to follow a linked MetaData folder.
                if folder.is_symlink() {
                    report_error(
                        None,
                        "The MetaData directory is a symbolic link. Links are not followed.",
                    );
                    return 1;
                }
                folder.parent().unwrap_or(folder)
            } else {
                folder
            };
            cache_at(root, root, Some(&path)).into_iter().collect()
        }
        (None, Some(d)) => {
            if !d.is_dir() {
                report_error(
                    None,
                    &format!("The directory does not exist: {}", d.display()),
                );
                return 1;
            }
            let found = match std::path::absolute(d) {
                Ok(path) => find_caches(&path),
                Err(e) => {
                    report_error(None, &format!("Could not resolve {}: {e}", d.display()));
                    return 1;
                }
            };
            if found.is_empty() {
                report_error(
                    None,
                    &format!(
                        "No CryptnetUrlCache folders (with MetaData or Content files) were found in {}",
                        d.display()
                    ),
                );
                return 1;
            }
            found
        }
        (None, None) => unreachable!("clap requires -f or -d"),
    };
    let reads = || {
        caches
            .iter()
            .flat_map(|cache| cache.paths().chain(&cache.other_inputs))
            .cloned()
            .collect()
    };
    let start_output = || {
        crate::registry::sink(opts.output.as_ref(), opts.clobber, data_on_stdout, reads)?
            .map(|sink| Records::new(sink, opts.output_type()))
            .transpose()
            .map_err(|e| format!("Could not write the records: {e}"))
    };
    let files: usize = caches.iter().map(|cache| cache.paths().count()).sum();
    if !data_on_stdout {
        let total: u64 = caches
            .iter()
            .flat_map(Cache::paths)
            .map(|path| path.symlink_metadata().map_or(0, |m| m.len()))
            .sum();
        p_label(no_color, "Caches: ", &fmt_num(caches.len()));
        p_label(
            no_color,
            "MetaData and Content files: ",
            &format!("{} ({})", fmt_num(files), util::size_display(total)),
        );
        p(None, "", true);
    }
    let bar = (!data_on_stdout).then(|| {
        p(
            JunteiColor::Orange.rdg(no_color),
            "Parsing in progress. Please wait.",
            true,
        );
        p(None, "", true);
        progress::progress_bar(files, no_color)
    });

    // --- read and write ---------------------------------------------------------------------
    let mut stats = Stats::default();
    let mut records = None;
    let mut started = false;
    let mut printed = 0usize;
    let fail = |bar: Option<&ProgressBar>, msg: &str| {
        if let Some(b) = bar {
            b.abandon();
        }
        report_error(None, msg);
    };
    for cache in &caches {
        for error in &cache.errors {
            stats.unreadable += 1;
            printed += 1;
            if printed <= MAX_PRINTED_ERRORS {
                report_error(bar.as_ref(), &format!("{}: {error}", cache.shown));
            }
        }
        let mut counted = false;
        for pair in &cache.entries {
            if let Some(b) = &bar
                && let Some(path) = pair.paths().next()
            {
                b.set_message(progress::message(path));
            }
            let record = read_entry(cache, pair);
            if let Some(b) = &bar {
                b.inc(pair.paths().count() as u64);
            }
            if record.content.is_none() && record.meta.is_none() {
                stats.unreadable += pair.paths().count();
                printed += 1;
                if printed <= MAX_PRINTED_ERRORS {
                    let file = if record.source.is_empty() {
                        &record.content_file
                    } else {
                        &record.source
                    };
                    report_error(
                        bar.as_ref(),
                        &format!("{file}: {}", record.problems.join("; ")),
                    );
                }
                continue;
            }
            if !counted {
                stats.count_cache(cache);
                counted = true;
            }
            if !started {
                started = true;
                records = match start_output() {
                    Ok(writer) => writer,
                    Err(msg) => {
                        fail(bar.as_ref(), &msg);
                        return 1;
                    }
                };
            }
            stats.count_record(&record);
            if let Some(records) = records.as_mut()
                && let Err(e) = records.write(&record)
            {
                fail(bar.as_ref(), &format!("Could not write the records: {e}"));
                return 1;
            }
        }
    }
    if printed > MAX_PRINTED_ERRORS {
        report_error(
            bar.as_ref(),
            &format!(
                "{} more files could not be read",
                fmt_num(printed - MAX_PRINTED_ERRORS)
            ),
        );
    }
    if let Some(b) = &bar {
        b.finish_with_message(progress::finished_message(no_color));
    }
    if let Some(records) = records
        && let Err(e) = records.finish()
    {
        report_error(None, &format!("Could not write the records: {e}"));
        return 1;
    }
    if stats.records == 0 && stats.unreadable == 0 {
        report_error(None, "No CryptnetUrlCache entries were found");
    }

    // --- summary ---------------------------------------------------------------------------
    if !data_on_stdout {
        print_summary(&stats, no_color);
        if stats.records > 0 {
            if let Some(out) = &opts.output {
                p_label(
                    no_color,
                    "Results saved: ",
                    &format!("{} ({})", out.display(), util::file_size_display(out)),
                );
            } else {
                p(
                    None,
                    "To save every record, add -o <FILE> (-t csv, json or jsonl).",
                    true,
                );
            }
        }
    }
    i32::from(stats.records == 0)
}

// --- output ---------------------------------------------------------------------------------

const CSV_HEADER: &[&str] = &[
    "LastSyncTime",
    "URL",
    "Host",
    "Profile",
    "Package",
    "ObjectType",
    "ContentKind",
    "ContentSize",
    "MD5",
    "SHA1",
    "SHA256",
    "ETag",
    "LastModified",
    "MaxAge",
    "ResponseType",
    "ResponseFlags",
    "ThisUpdate",
    "NextUpdate",
    "PublishTime",
    "PreFetchStatus",
    "ExpireTime",
    "FlushExemptSeconds",
    "ProxyID",
    "NameMatchesURL",
    "SourceFile",
    "ContentFile",
    "Problems",
];

/// The values of a record, in [`CSV_HEADER`] order; `None` for an empty value. Numbers and the
/// name check keep their type in JSON.
fn values(r: &Record) -> Vec<Json> {
    let s = |value: String| {
        if value.is_empty() {
            Json::Null
        } else {
            json!(value)
        }
    };
    let info = r.info();
    let time = |pick: fn(&Info) -> u64| info.map_or(Json::Null, |i| s(filetime(pick(i))));
    let content = r.content.as_ref();
    vec![
        s(r.last_sync()),
        s(r.url().to_owned()),
        s(host(r.url())),
        s(r.profile.clone()),
        s(r.package.clone()),
        s(r.object_type()),
        s(r.content_kind().to_owned()),
        r.content_size().map_or(Json::Null, |n| json!(n)),
        content.map_or(Json::Null, |c| json!(c.md5)),
        content.map_or(Json::Null, |c| json!(c.sha1)),
        content.map_or(Json::Null, |c| json!(c.sha256)),
        s(r.meta
            .as_ref()
            .and_then(|m| m.etag.clone())
            .unwrap_or_default()),
        time(|i| i.last_modified),
        info.filter(|i| i.max_age != 0)
            .map_or(Json::Null, |i| json!(i.max_age)),
        info.map_or(Json::Null, |i| s(response_type(i.response_type))),
        info.map_or(Json::Null, |i| s(response_flags(i.response_flags))),
        time(|i| i.this_update),
        time(|i| i.next_update),
        time(|i| i.publish_time),
        info.map_or(Json::Null, |i| s(pre_fetch_status(i))),
        time(|i| i.expire_time),
        info.map_or(Json::Null, |i| s(flush_exemption(i.exempt_seconds))),
        info.filter(|i| i.proxy_id != 0)
            .map_or(Json::Null, |i| json!(format!("{:08X}", i.proxy_id))),
        r.name_matches().map_or(Json::Null, |m| json!(m)),
        s(r.source.clone()),
        s(r.content_file.clone()),
        json!(r.all_problems()),
    ]
}

fn csv_row(r: &Record) -> Vec<String> {
    values(r)
        .into_iter()
        .map(|value| match value {
            Json::Null => String::new(),
            Json::String(s) => s,
            Json::Array(items) => items
                .iter()
                .filter_map(Json::as_str)
                .collect::<Vec<_>>()
                .join("; "),
            other => other.to_string(),
        })
        .collect()
}

fn json_record(r: &Record) -> Json {
    let mut record = Map::new();
    for (key, value) in CSV_HEADER.iter().zip(values(r)) {
        record.insert((*key).into(), value);
    }
    Json::Object(record)
}

/// Where the records go.
enum Records {
    Csv(Box<csv::Writer<Box<dyn Write>>>),
    /// Pretty JSON objects when `true`, else one object per line.
    Json(Box<dyn Write>, bool),
}

impl Records {
    fn new(out: Box<dyn Write>, output_type: CryptnetUrlCacheOutputType) -> io::Result<Self> {
        Ok(match output_type {
            CryptnetUrlCacheOutputType::Csv => {
                let mut csv = csv::Writer::from_writer(out);
                csv.write_record(crate::output_schema::labels(CSV_HEADER.iter().copied())?)?;
                Records::Csv(Box::new(csv))
            }
            CryptnetUrlCacheOutputType::Json => Records::Json(out, true),
            CryptnetUrlCacheOutputType::Jsonl => Records::Json(out, false),
        })
    }

    fn write(&mut self, record: &Record) -> io::Result<()> {
        match self {
            Records::Csv(csv) => csv.write_record(csv_row(record))?,
            Records::Json(out, pretty) => {
                crate::output_schema::write_json(&mut *out, &json_record(record), *pretty)?;
                out.write_all(b"\n")?;
            }
        }
        Ok(())
    }

    fn finish(self) -> io::Result<()> {
        match self {
            Records::Csv(mut csv) => csv.flush(),
            Records::Json(mut out, _) => out.flush(),
        }
    }
}

// --- summary --------------------------------------------------------------------------------

/// Keep only the rows that will be printed. Compare FILETIMEs directly:
/// RFC 3339 strings with and without fractional seconds sort differently.
#[derive(Default)]
struct SummaryList {
    count: usize,
    recent: Vec<SummaryEntry>,
}

struct SummaryEntry {
    ticks: u64,
    url: String,
    profile: String,
    kind: &'static str,
    size: Option<u64>,
}

impl SummaryList {
    fn add(&mut self, r: &Record) {
        self.count += 1;
        let ticks = r.meta.as_ref().map_or(0, |m| m.last_sync);
        let url = if r.url().is_empty() {
            r.content_file.as_str()
        } else {
            r.url()
        };
        let index = self
            .recent
            .partition_point(|e| e.ticks > ticks || (e.ticks == ticks && e.url.as_str() <= url));
        if index < MAX_PRINTED_VALUES {
            self.recent.insert(
                index,
                SummaryEntry {
                    ticks,
                    url: url.to_owned(),
                    profile: r.profile.clone(),
                    kind: r.content_kind(),
                    // Prefer the observed size of a downloaded file, even on mismatch.
                    size: r
                        .content
                        .as_ref()
                        .map(|c| c.size)
                        .or_else(|| r.content_size()),
                },
            );
            self.recent.truncate(MAX_PRINTED_VALUES);
        }
    }

    fn print(&self, heading: &str, no_color: bool) {
        if self.recent.is_empty() {
            return;
        }
        p(None, "", true);
        p(JunteiColor::Orange.rdg(no_color), heading, true);
        for row in &self.recent {
            let time = filetime(row.ticks);
            let when = if time.is_empty() { "(no time)" } else { &time };
            let url = if row.url.is_empty() {
                "(no URL)"
            } else {
                &row.url
            };
            let who = if row.profile.is_empty() {
                String::new()
            } else {
                format!("  [{}]", row.profile)
            };
            let size = row
                .size
                .map_or_else(|| "unknown size".to_owned(), util::size_display);
            let details = if row.kind.is_empty() {
                size
            } else {
                format!("{}, {size}", row.kind)
            };
            p(None, &format!("  {when}  {url}  ({details}){who}"), true);
        }
        if self.count > self.recent.len() {
            p(
                None,
                &format!("  … and {} more", fmt_num(self.count - self.recent.len())),
                true,
            );
        }
    }
}

#[derive(Default)]
struct Stats {
    caches: usize,
    /// Caches per profile (`AppContainer` ones marked).
    profiles: BTreeMap<String, usize>,
    records: usize,
    unreadable: usize,
    content_only: usize,
    object_types: BTreeMap<String, usize>,
    kinds: BTreeMap<&'static str, usize>,
    problems: usize,
    downloads: SummaryList,
    missing: SummaryList,
}

impl Stats {
    fn count_cache(&mut self, cache: &Cache) {
        self.caches += 1;
        let profile = match (cache.profile.is_empty(), cache.package.is_empty()) {
            (true, _) => "(unknown)".to_owned(),
            (false, true) => cache.profile.clone(),
            (false, false) => format!("{} (AppContainer)", cache.profile),
        };
        *self.profiles.entry(profile).or_default() += 1;
    }

    fn count_record(&mut self, r: &Record) {
        self.records += 1;
        self.unreadable += usize::from(r.meta.is_none() && !r.source.is_empty())
            + usize::from(r.content.is_none() && !r.content_file.is_empty());
        if r.source.is_empty() && !r.uncertain_pair {
            self.content_only += 1;
        } else if r.content_file.is_empty() && !r.uncertain_pair {
            self.missing.add(r);
        }
        if r.meta.is_some() {
            let object = r.object_type();
            *self
                .object_types
                .entry(if object.is_empty() {
                    "(not decoded)".to_owned()
                } else {
                    object
                })
                .or_default() += 1;
        }
        if let Some(content) = &r.content {
            *self.kinds.entry(content.kind).or_default() += 1;
        }
        if !r.all_problems().is_empty() {
            self.problems += 1;
        }
        if r.not_certificate_data() {
            self.downloads.add(r);
        }
    }
}

fn counts<K: std::fmt::Display>(map: &BTreeMap<K, usize>) -> String {
    map.iter()
        .map(|(k, n)| format!("{k}: {}", fmt_num(*n)))
        .collect::<Vec<_>>()
        .join(", ")
}

fn print_summary(stats: &Stats, no_color: bool) {
    p(JunteiColor::Green.rdg(no_color), "Results Summary:", true);
    p_label(
        no_color,
        "Caches with entries: ",
        &if stats.caches == 0 {
            "0".to_owned()
        } else {
            format!("{} ({})", fmt_num(stats.caches), counts(&stats.profiles))
        },
    );
    p_label(no_color, "Entries: ", &fmt_num(stats.records));
    if !stats.object_types.is_empty() {
        p_label(no_color, "Object types: ", &counts(&stats.object_types));
    }
    if !stats.kinds.is_empty() {
        p_label(no_color, "Content: ", &counts(&stats.kinds));
    }
    if stats.missing.count > 0 {
        p_label(
            no_color,
            "MetaData files without a Content file: ",
            &fmt_num(stats.missing.count),
        );
    }
    if stats.content_only > 0 {
        p_label(
            no_color,
            "Content files without a MetaData file: ",
            &fmt_num(stats.content_only),
        );
    }
    if stats.unreadable > 0 {
        p_label(no_color, "Could not read: ", &fmt_num(stats.unreadable));
    }
    if stats.problems > 0 {
        p_label(
            no_color,
            "Entries with problems (see Problems): ",
            &fmt_num(stats.problems),
        );
    }
    stats
        .downloads
        .print("Downloads that are not certificate data:", no_color);
    stats.missing.print(
        "Entries whose Content file is missing (deleted or quarantined?):",
        no_color,
    );
    p(None, "", true);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A MetaData file in the layout Windows writes.
    fn metadata(url: &str, etag: &str, size: u32, object: u32, error: u32) -> Vec<u8> {
        let utf16z = |s: &str| -> Vec<u8> {
            s.encode_utf16()
                .chain([0])
                .flat_map(u16::to_le_bytes)
                .collect()
        };
        let url = utf16z(url);
        let etag = if etag.is_empty() {
            Vec::new()
        } else {
            utf16z(etag)
        };
        let mut d = vec![0u8; HEADER];
        let put32 =
            |d: &mut Vec<u8>, o: usize, v: u32| d[o..o + 4].copy_from_slice(&v.to_le_bytes());
        let put64 =
            |d: &mut Vec<u8>, o: usize, v: u64| d[o..o + 8].copy_from_slice(&v.to_le_bytes());
        put32(&mut d, 0x00, HEADER_SIZE);
        put32(&mut d, 0x04, 0x2002_0101);
        put32(&mut d, 0x08, 1);
        put32(&mut d, 0x0C, url.len() as u32);
        put64(&mut d, 0x10, 133_740_000_000_000_000);
        put32(&mut d, 0x18, PRE_FETCH_SIZE);
        put32(&mut d, 0x1C, object);
        put32(&mut d, 0x20, error);
        put32(&mut d, 0x40, FLUSH_SIZE);
        put32(&mut d, 0x50, RESPONSE_SIZE);
        put32(&mut d, 0x54, 1 | (u32::from(RESPONSE_VALIDATED) << 16));
        put64(&mut d, 0x58, 133_730_000_000_000_000);
        put32(&mut d, 0x60, 300);
        put32(&mut d, 0x64, etag.len() as u32);
        put32(&mut d, 0x68, 0x1234_ABCD);
        put32(&mut d, 0x70, size);
        d.extend(url);
        d.extend(etag);
        d
    }

    #[test]
    fn the_header_is_decoded_with_the_wincrypt_structures() {
        let data = metadata("http://198.51.100.7/a.exe", "\"abc:0\"", 1234, 0, 0);
        let meta = parse_metadata(&data);
        assert!(meta.problems.is_empty(), "{:?}", meta.problems);
        assert_eq!(meta.url.as_deref(), Some("http://198.51.100.7/a.exe"));
        assert_eq!(meta.etag.as_deref(), Some("\"abc:0\""));
        assert_eq!(meta.content_size, Some(1234));
        assert_eq!(filetime(meta.last_sync), "2024-10-21T16:00:00Z");
        let info = meta.info.unwrap();
        assert_eq!(response_type(info.response_type), "HTTP");
        assert_eq!(response_flags(info.response_flags), "Validated");
        assert_eq!(filetime(info.last_modified), "2024-10-10T02:13:20Z");
        assert_eq!(info.max_age, 300);
        assert_eq!(info.proxy_id, 0x1234_ABCD);
    }

    #[test]
    fn damaged_headers_keep_what_can_be_read() {
        let mut data = metadata("http://example.org/x", "", 0, 3, 50);
        assert!(parse_metadata(&data[..100]).problems[0].starts_with("Shorter than"));
        let full = data.clone();
        data.truncate(HEADER + 4);
        let meta = parse_metadata(&data);
        assert!(meta.url.is_none());
        assert!(
            meta.problems[0].contains("runs past the end"),
            "{:?}",
            meta.problems
        );
        let mut odd = full.clone();
        odd[0x18] = 41;
        let meta = parse_metadata(&odd);
        assert!(meta.info.is_none());
        assert_eq!(meta.url.as_deref(), Some("http://example.org/x"));
        assert!(meta.problems[0].starts_with("Not the known header layout"));
        let mut extra = full;
        extra.extend([0, 0]);
        assert_eq!(parse_metadata(&extra).problems, ["2 bytes after the ETag"]);
    }

    #[test]
    fn names_are_the_md5_of_the_url_in_utf16() {
        // `-urlcache` entry and an OCSP response's `<hash>_<MD5 of the URL>` name (Python:
        // `hashlib.md5(url.encode("utf-16-le")).hexdigest().upper()`).
        let url = "http://198.51.100.23/tools/agent.exe";
        let md5 = url_md5(url);
        assert_eq!(md5, "42144B09D3FB4C625C8B9515846C4CD0");
        assert!(name_matches(&md5, url));
        assert!(name_matches(&md5.to_ascii_lowercase(), url));
        assert!(name_matches(
            &format!("0123456789ABCDEF0123456789ABCDEF_{md5}"),
            url
        ));
        assert!(!name_matches(&md5, "http://198.51.100.23/tools/agent.ex"));
    }

    #[test]
    fn summary_keeps_only_the_most_recent_entries() {
        let mut list = SummaryList::default();
        for i in 0..(MAX_PRINTED_VALUES * 2) {
            let ticks = if i.is_multiple_of(2) {
                i
            } else {
                MAX_PRINTED_VALUES * 2 - i
            };
            list.add(&Record {
                meta: Some(Meta {
                    last_sync: ticks as u64,
                    ..Default::default()
                }),
                ..Default::default()
            });
        }
        assert_eq!(list.count, MAX_PRINTED_VALUES * 2);
        let times = list.recent.iter().map(|row| row.ticks).collect::<Vec<_>>();
        assert_eq!(
            times,
            (MAX_PRINTED_VALUES as u64..(MAX_PRINTED_VALUES * 2) as u64)
                .rev()
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn names_require_a_cache_key_and_an_intact_url() {
        let url = "https://example.org/試験/a";
        let name = url_md5(url);
        for prefix in [
            "",
            "renamed",
            "0102",
            "ABC_DEF",
            "0123456789ABCDEF0123456789ABCDEG",
        ] {
            assert!(!name_matches(&format!("{prefix}_{name}"), url));
        }

        let original = metadata(url, "\"abc\"", 1, 0, 0);
        for (offset, bad) in [
            (HEADER + 6, 0u16),                            // embedded NUL
            (HEADER + 8, 0xd800),                          // invalid surrogate
            (HEADER + url.encode_utf16().count() * 2, 65), // no terminator
        ] {
            let mut data = original.clone();
            data[offset..offset + 2].copy_from_slice(&bad.to_le_bytes());
            let r = Record {
                meta: Some(parse_metadata(&data)),
                name: name.clone(),
                ..Default::default()
            };
            assert!(!r.url().is_empty());
            assert!(!r.url().contains('\0'));
            assert!(r.all_problems().iter().any(|p| p.contains("URL")));
            assert_eq!(r.name_matches(), None);
        }

        // Bad ETag bytes have no bearing on the URL's name check.
        let mut data = original;
        *data.last_mut().unwrap() = 1;
        let r = Record {
            meta: Some(parse_metadata(&data)),
            name,
            ..Default::default()
        };
        assert_eq!(r.name_matches(), Some(true));
        assert!(r.all_problems().iter().any(|p| p.contains("ETag")));
    }

    #[test]
    fn invalid_or_unrelated_bytes_do_not_create_timeline_events() {
        let mut data = metadata("http://example.org", "", 1, 0, 0);
        let mut unrelated = vec![0; HEADER];
        unrelated[16..24].copy_from_slice(&data[16..24]);
        let m = parse_metadata(&unrelated);
        assert_eq!(m.last_sync, 0);
        assert!(m.content_size.is_none());
        assert!(!m.problems.is_empty());
        data[16..24].copy_from_slice(&u64::MAX.to_le_bytes());
        let m = parse_metadata(&data);
        assert!(m.problems.iter().any(|p| p.contains("LastSyncTime")));
        assert_eq!(m.url.as_deref(), Some("http://example.org"));
    }

    #[test]
    fn content_kinds_come_from_the_first_bytes() {
        assert_eq!(kind_of(b"", 0), "Empty");
        assert_eq!(kind_of(b"MZ\x90\x00", 4), "PE");
        assert_eq!(kind_of(b"MSCF\0\0\0\0", 8), "CAB");
        assert_eq!(kind_of(b"PK\x03\x04", 4), "ZIP");
        assert_eq!(kind_of(b"\x30\x03\x02\x01\x00", 5), "ASN.1");
        assert_eq!(kind_of(b"\x30\x82\x00\x02\x05\x00", 6), "ASN.1");
        // A length that does not cover the file is not one DER object.
        assert_eq!(kind_of(b"\x30\x82\x00\x09\x05\x00", 6), "Data");
        assert_eq!(kind_of(b"0123 text\r\n", 11), "Text");
        assert_eq!(kind_of(b"-----BEGIN CERTIFICATE-----", 27), "PEM");
        assert_eq!(kind_of("Write-Host 'é'".as_bytes(), 15), "Text");
        assert_eq!(kind_of(b"\x00\x01\x02", 3), "Data");
        // A character cut by the end of what was read is still text.
        assert_eq!(kind_of(&"aé".as_bytes()[..2], 100), "Text");
    }

    #[test]
    fn profiles_come_from_the_folders_above_the_cache() {
        let cases = [
            (
                "C/Users/alice/AppData/LocalLow/Microsoft/CryptnetUrlCache",
                "alice",
                "",
            ),
            (
                "C/Users/alice/AppData/Local/Packages/Microsoft.WindowsStore_8wekyb3d8bbwe/AC/Microsoft/CryptnetUrlCache",
                "alice",
                "Microsoft.WindowsStore_8wekyb3d8bbwe",
            ),
            (
                "C/Windows/System32/config/systemprofile/AppData/LocalLow/Microsoft/CryptnetUrlCache",
                "SYSTEM",
                "",
            ),
            (
                "C/Windows/SysWOW64/config/systemprofile/AppData/LocalLow/Microsoft/CryptnetUrlCache",
                "SYSTEM (SysWOW64)",
                "",
            ),
            (
                "/Users/examiner/case/C/Windows/ServiceProfiles/NetworkService/AppData/LocalLow/Microsoft/CryptnetUrlCache",
                "NetworkService",
                "",
            ),
            (
                "Users/analyst/AppData/Local/Temp/evidence/CryptnetUrlCache",
                "",
                "",
            ),
            (
                "Users/analyst/AppData/Local/Packages/Explorer/AC/Temp/Case/CryptnetUrlCache",
                "",
                "",
            ),
            (
                "Users/analyst/Desktop/evidence/Users/real/AppData/LocalLow/Microsoft/CryptnetUrlCache",
                "real",
                "",
            ),
            ("cache", "", ""),
        ];
        for (path, profile, package) in cases {
            assert_eq!(
                profile_of(Path::new(path)),
                (profile.to_owned(), package.to_owned()),
                "{path}"
            );
        }
    }

    #[test]
    fn hosts_drop_user_information_and_ports() {
        assert_eq!(host("http://user:pw@Example.ORG:8080/a"), "example.org");
        assert_eq!(host("https://[2001:db8::1]:443/x"), "[2001:db8::1]");
        assert_eq!(host("http://198.51.100.7?x"), "198.51.100.7");
        assert_eq!(host("not a url"), "");
    }

    #[test]
    fn columns_keep_their_names_in_json() {
        for name in CSV_HEADER {
            assert_eq!(crate::output_schema::name(name), *name);
        }
    }

    #[test]
    fn cache_files_are_selected_by_folder() {
        for path in [
            "C/Users/a/AppData/LocalLow/Microsoft/CryptnetUrlCache/MetaData/ABC",
            "x/cryptneturlcache/content/abc",
        ] {
            assert!(is_cache_path(Path::new(path)), "{path}");
        }
        for path in [
            "C/Users/a/AppData/LocalLow/Microsoft/CryptnetUrlCache/ABC",
            "x/Other/MetaData/ABC",
            "x/CryptnetUrlCache/MetaData",
        ] {
            assert!(!is_cache_path(Path::new(path)), "{path}");
        }
    }
}
