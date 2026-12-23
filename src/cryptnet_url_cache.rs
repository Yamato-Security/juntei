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

/// One cache folder: the profile it belongs to, its MetaData files and its Content files.
struct Cache {
    /// The cache folder below the input directory, with `/` between its names.
    shown: String,
    profile: String,
    package: String,
    metadata: Vec<PathBuf>,
    /// Content files by their upper-case name: Windows names are hexadecimal, and a copy may
    /// have changed their case.
    content: BTreeMap<String, PathBuf>,
}

/// The files of a folder (not subfolders), in name order. Files reached through a symbolic link
/// count, as in [`util::find_files`].
fn files_in(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = dir
        .read_dir()
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| {
            entry
                .file_type()
                .is_ok_and(|kind| kind.is_file() || (kind.is_symlink() && entry.path().is_file()))
        })
        .map(|entry| entry.path())
        .collect();
    out.sort();
    out
}

/// A subfolder by name, in any case.
fn child_dir(dir: &Path, name: &str) -> Option<PathBuf> {
    dir.read_dir().ok()?.flatten().find_map(|entry| {
        (entry.file_type().is_ok_and(|kind| kind.is_dir())
            && entry
                .file_name()
                .to_string_lossy()
                .eq_ignore_ascii_case(name))
        .then(|| entry.path())
    })
}

/// The account (and AppContainer package) a cache belongs to, from the folders above it:
/// `Users\<user>`, `Documents and Settings\<user>`, `config\systemprofile` (SYSTEM, the
/// SysWOW64 copy marked) or `ServiceProfiles\<service account>`, whichever is closest to it.
fn profile_of(root: &Path) -> (String, String) {
    let names = parts(root);
    let lower: Vec<String> = names.iter().map(|n| n.to_ascii_lowercase()).collect();
    let package = (0..lower.len())
        .rev()
        .find(|&i| lower[i] == "packages" && lower.get(i + 2).is_some_and(|n| n == "ac"))
        .map(|i| names[i + 1].clone())
        .unwrap_or_default();
    let profile = (0..lower.len())
        .rev()
        .find_map(|i| match lower[i].as_str() {
            "systemprofile" if i >= 2 && lower[i - 1] == "config" => {
                Some(if lower[i - 2] == "syswow64" {
                    "SYSTEM (SysWOW64)".to_owned()
                } else {
                    "SYSTEM".to_owned()
                })
            }
            "users" | "documents and settings" | "serviceprofiles" => names.get(i + 1).cloned(),
            _ => None,
        });
    (profile.unwrap_or_default(), package)
}

fn cache_at(root: &Path, input: &Path) -> Option<Cache> {
    let metadata = child_dir(root, "MetaData").map_or_else(Vec::new, |d| files_in(&d));
    let content: BTreeMap<String, PathBuf> = child_dir(root, "Content")
        .map_or_else(Vec::new, |d| files_in(&d))
        .into_iter()
        .map(|path| {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            (name.to_ascii_uppercase(), path)
        })
        .collect();
    if metadata.is_empty() && content.is_empty() {
        return None;
    }
    let (profile, package) = profile_of(root);
    let shown = parts(root.strip_prefix(input).unwrap_or(root)).join("/");
    Some(Cache {
        shown,
        profile,
        package,
        metadata,
        content,
    })
}

/// The caches under `dir`, in path order: every `CryptnetUrlCache` folder, `dir` itself when it
/// holds a `MetaData` or `Content` folder (a cache folder under another name), and the folder
/// above `dir` when `dir` is one of those two.
fn find_caches(dir: &Path) -> Vec<Cache> {
    let mut roots = BTreeSet::new();
    if named(dir, "MetaData") || named(dir, "Content") {
        if let Some(parent) = dir.parent() {
            roots.insert(parent.to_path_buf());
        }
    } else if child_dir(dir, "MetaData").is_some() || child_dir(dir, "Content").is_some() {
        roots.insert(dir.to_path_buf());
    }
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(entries) = d.read_dir() else {
            continue;
        };
        for entry in entries.flatten() {
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                let path = entry.path();
                if named(&path, "CryptnetUrlCache") {
                    roots.insert(path);
                } else {
                    stack.push(path);
                }
            }
        }
    }
    let base = if named(dir, "MetaData") || named(dir, "Content") {
        dir.parent().unwrap_or(dir)
    } else {
        dir
    };
    roots
        .iter()
        .filter_map(|root| cache_at(root, base))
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
    etag: Option<String>,
    content_size: Option<u32>,
    info: Option<Info>,
    problems: Vec<String>,
}

/// UTF-16LE text without its NUL. A string that is not UTF-16 keeps its readable part.
fn utf16(bytes: &[u8], what: &str, problems: &mut Vec<String>) -> String {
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
            "The {what} is not valid UTF-16; U+FFFD replaces the rest"
        ));
    }
    text.trim_end_matches('\0').to_owned()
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
    let sizes = [
        u32_at(data, 0x00),
        u32_at(data, 0x18),
        u32_at(data, 0x40),
        u32_at(data, 0x50),
    ];
    if sizes == [HEADER_SIZE, PRE_FETCH_SIZE, FLUSH_SIZE, RESPONSE_SIZE] {
        meta.info = Some(Info {
            object_type: u32_at(data, 0x1C),
            pre_fetch_error: u32_at(data, 0x20),
            this_update: u64_at(data, 0x28),
            next_update: u64_at(data, 0x30),
            publish_time: u64_at(data, 0x38),
            exempt_seconds: u32_at(data, 0x44),
            expire_time: u64_at(data, 0x48),
            response_type: u16_at(data, 0x54),
            response_flags: u16_at(data, 0x56),
            last_modified: u64_at(data, 0x58),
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
    meta.last_sync = u64_at(data, 0x10);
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
    meta.url = Some(utf16(url, "URL", &mut meta.problems));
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

/// Whether the file's name (its part after `_`, for an OCSP response) is the MD5 of the URL.
fn name_matches(name: &str, url: &str) -> bool {
    let key = name.rsplit('_').next().unwrap_or(name);
    key.eq_ignore_ascii_case(&url_md5(url))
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
        match &self.meta {
            Some(meta) => meta.content_size.map(u64::from),
            None => self.content.as_ref().map(|c| c.size),
        }
    }

    fn name_matches(&self) -> Option<bool> {
        self.meta
            .as_ref()?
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

/// Read one MetaData file and its Content file.
fn read_entry(cache: &Cache, path: &Path, base: &str) -> Result<Record, String> {
    let size = path.metadata().map_err(|e| e.to_string())?.len();
    if size > MAX_METADATA_SIZE {
        return Err(format!("too large for a MetaData file ({size} bytes)"));
    }
    let mut data = Vec::with_capacity(size as usize);
    File::open(path)
        .and_then(|f| f.take(MAX_METADATA_SIZE + 1).read_to_end(&mut data))
        .map_err(|e| e.to_string())?;
    if data.len() as u64 > MAX_METADATA_SIZE {
        return Err("grew beyond the size limit while reading".into());
    }
    let name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let mut record = Record {
        profile: cache.profile.clone(),
        package: cache.package.clone(),
        meta: Some(parse_metadata(&data)),
        name: name.clone(),
        source: shown(base, path),
        ..Default::default()
    };
    if record.name_matches() == Some(false) {
        record
            .problems
            .push("The file's name is not the MD5 of its URL".into());
    }
    match cache.content.get(&name.to_ascii_uppercase()) {
        Some(content_path) => {
            record.content_file = shown(base, content_path);
            add_content(&mut record, content_path);
        }
        None => record.problems.push("No Content file has this name".into()),
    }
    if path.to_str().is_none() {
        record.problems.push(
            "The source path contains non-Unicode bytes; its displayed spelling uses U+FFFD".into(),
        );
    }
    Ok(record)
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

/// A Content file that no MetaData file names.
fn content_only(cache: &Cache, path: &Path, base: &str) -> Record {
    let mut record = Record {
        profile: cache.profile.clone(),
        package: cache.package.clone(),
        name: path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned(),
        content_file: shown(base, path),
        problems: vec!["No MetaData file has this name".into()],
        ..Default::default()
    };
    add_content(&mut record, path);
    record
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
            // A MetaData file, with the Content file of the same name when it is in a cache.
            let folder = f.parent().unwrap_or(Path::new(""));
            let root = if named(folder, "MetaData") {
                folder.parent().map(Path::to_path_buf)
            } else {
                None
            };
            let name = f
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_ascii_uppercase();
            let content = root
                .as_deref()
                .and_then(|r| child_dir(r, "Content"))
                .map_or_else(Vec::new, |d| files_in(&d))
                .into_iter()
                .filter(|path| {
                    path.file_name()
                        .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(&name))
                })
                .map(|path| (name.clone(), path))
                .collect();
            let (profile, package) = profile_of(root.as_deref().unwrap_or(folder));
            vec![Cache {
                shown: String::new(),
                profile,
                package,
                metadata: vec![f.clone()],
                content,
            }]
        }
        (None, Some(d)) => {
            if !d.is_dir() {
                report_error(
                    None,
                    &format!("The directory does not exist: {}", d.display()),
                );
                return 1;
            }
            let found = find_caches(d);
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
            .flat_map(|cache| cache.metadata.iter().chain(cache.content.values()).cloned())
            .collect()
    };
    let start_output = || {
        crate::registry::sink(opts.output.as_ref(), opts.clobber, data_on_stdout, reads)?
            .map(|sink| Records::new(sink, opts.output_type()))
            .transpose()
            .map_err(|e| format!("Could not write the records: {e}"))
    };
    let files: usize = caches
        .iter()
        .map(|cache| cache.metadata.len() + cache.content.len())
        .sum();
    if !data_on_stdout {
        let total: u64 = caches
            .iter()
            .flat_map(|cache| cache.metadata.iter().chain(cache.content.values()))
            .map(|path| path.metadata().map_or(0, |m| m.len()))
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
        let mut named_content = BTreeSet::new();
        let mut entries = Vec::new();
        for path in &cache.metadata {
            if let Some(b) = &bar {
                b.set_message(progress::message(path));
            }
            match read_entry(cache, path, &cache.shown) {
                Ok(record) => {
                    named_content.insert(record.name.to_ascii_uppercase());
                    entries.push(record);
                }
                Err(why) => {
                    stats.unreadable += 1;
                    printed += 1;
                    if printed <= MAX_PRINTED_ERRORS {
                        report_error(
                            bar.as_ref(),
                            &format!("Could not read {}: {why}", shown(&cache.shown, path)),
                        );
                    }
                }
            }
            if let Some(b) = &bar {
                b.inc(1);
            }
        }
        for (key, path) in &cache.content {
            if named_content.contains(key) {
                if let Some(b) = &bar {
                    b.inc(1);
                }
                continue;
            }
            // `-f` reads one MetaData file: other Content files are not its input.
            if opts.filepath.is_none() {
                entries.push(content_only(cache, path, &cache.shown));
            }
            if let Some(b) = &bar {
                b.inc(1);
            }
        }
        if !entries.is_empty() {
            stats.count_cache(cache);
        }
        for record in &entries {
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
            stats.count_record(record);
            if let Some(records) = records.as_mut()
                && let Err(e) = records.write(record)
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

/// What the summary counts.
#[derive(Default)]
struct Stats {
    caches: usize,
    /// Caches per profile (`AppContainer` ones marked).
    profiles: BTreeMap<String, usize>,
    records: usize,
    unreadable: usize,
    content_only: usize,
    no_content: usize,
    object_types: BTreeMap<String, usize>,
    kinds: BTreeMap<&'static str, usize>,
    problems: usize,
    /// (last sync time, profile, URL, content kind, size) of content that is not certificate data.
    downloads: Vec<(String, String, String, &'static str, u64)>,
    /// (last sync time, profile, URL, size the MetaData file gives) of entries without content.
    missing: Vec<(String, String, String, u64)>,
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
        if r.meta.is_none() {
            self.content_only += 1;
        } else if r.content.is_none() && r.content_file.is_empty() {
            self.no_content += 1;
            self.missing.push((
                r.last_sync(),
                r.profile.clone(),
                r.url().to_owned(),
                r.content_size().unwrap_or_default(),
            ));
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
            self.downloads.push((
                r.last_sync(),
                r.profile.clone(),
                if r.url().is_empty() {
                    r.content_file.clone()
                } else {
                    r.url().to_owned()
                },
                r.content_kind(),
                r.content.as_ref().map_or(0, |c| c.size),
            ));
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
    if stats.no_content > 0 {
        p_label(
            no_color,
            "MetaData files without a Content file: ",
            &fmt_num(stats.no_content),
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
    if !stats.downloads.is_empty() {
        p(None, "", true);
        p(
            JunteiColor::Orange.rdg(no_color),
            "Downloads that are not certificate data:",
            true,
        );
        let mut list: Vec<_> = stats.downloads.iter().collect();
        list.sort_by(|a, b| b.0.cmp(&a.0).then(a.2.cmp(&b.2)));
        for (time, profile, url, kind, size) in list.iter().take(MAX_PRINTED_VALUES) {
            let when = if time.is_empty() { "(no time)" } else { time };
            let who = if profile.is_empty() {
                String::new()
            } else {
                format!("  [{profile}]")
            };
            p(
                None,
                &format!(
                    "  {when}  {url}  ({kind}, {}){who}",
                    util::size_display(*size)
                ),
                true,
            );
        }
        if list.len() > MAX_PRINTED_VALUES {
            p(
                None,
                &format!("  … and {} more", fmt_num(list.len() - MAX_PRINTED_VALUES)),
                true,
            );
        }
    }
    if !stats.missing.is_empty() {
        p(None, "", true);
        p(
            JunteiColor::Orange.rdg(no_color),
            "Entries whose Content file is missing (deleted or quarantined?):",
            true,
        );
        let mut list: Vec<_> = stats.missing.iter().collect();
        list.sort_by(|a, b| b.0.cmp(&a.0).then(a.2.cmp(&b.2)));
        for (time, profile, url, size) in list.iter().take(MAX_PRINTED_VALUES) {
            let when = if time.is_empty() { "(no time)" } else { time };
            let url = if url.is_empty() { "(no URL)" } else { url };
            let who = if profile.is_empty() {
                String::new()
            } else {
                format!("  [{profile}]")
            };
            p(
                None,
                &format!("  {when}  {url}  ({}){who}", util::size_display(*size)),
                true,
            );
        }
        if list.len() > MAX_PRINTED_VALUES {
            p(
                None,
                &format!("  … and {} more", fmt_num(list.len() - MAX_PRINTED_VALUES)),
                true,
            );
        }
    }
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
