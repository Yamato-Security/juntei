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

//! The ESE transaction logs beside a database (`edb.log`, `edbNNNNN.log`, `edbtmp.log`, the
//! checkpoint `edb.chk`). A database copied from a running domain controller is in dirty
//! shutdown state: its latest changes, such as a GPO created shortly before the image was
//! taken, may exist only in these logs. Independently of replay, search the original logs byte for
//! byte and without interpreting their records, for the GUIDs of GPOs that other evidence
//! names, in UTF-16LE (how ESE stores directory strings) and in ASCII.

use memchr::memmem::Finder;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

/// Bytes read per step; patterns that straddle two steps are found through an overlap.
const CHUNK: usize = 1024 * 1024;
/// The most log bytes searched in all.
const MAX_SCANNED: u64 = 16 * 1024 * 1024 * 1024;

/// A file of the log set.
#[derive(Clone, Debug, Default)]
pub struct LogFile {
    pub path: PathBuf,
    pub name: String,
    pub size: u64,
    pub modified: Option<String>,
    /// `current log`, `older log`, `temporary log`, `reserve log` or `checkpoint`.
    pub role: &'static str,
    /// The log generation in its header (offset 4).
    pub generation: Option<u32>,
}

/// Materialize candidate logs for the ESE reader and for independent GUID searches.
/// Some collections have a separate Windows/Logs beside Windows/NTDS.
pub fn find(database: &Path, times: &crate::image_metadata::SourceTimes) -> Vec<LogFile> {
    let mut out = Vec::new();
    for path in crate::ese_replay::log_files(database) {
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        let lower = name.to_ascii_lowercase();
        let role = if lower == "edb.log" {
            "current log"
        } else if lower == "edbtmp.log" {
            "temporary log"
        } else if lower == "edb.chk" {
            "checkpoint"
        } else if lower.starts_with("edbres") && lower.ends_with(".jrs") {
            "reserve log"
        } else if lower.starts_with("edb")
            && lower.ends_with(".log")
            && lower[3..lower.len() - 4]
                .bytes()
                .all(|b| b.is_ascii_hexdigit())
            && lower.len() > 7
        {
            "older log"
        } else {
            continue;
        };
        if !path.symlink_metadata().is_ok_and(|m| m.is_file()) {
            continue;
        }
        let _ = crate::image_files::materialize(&path);
        let meta = fs::metadata(&path).ok();
        let size = meta
            .as_ref()
            .map_or(0, |m| crate::image_files::len(&path, m.len()));
        let generation = (role.ends_with("log") && role != "reserve log")
            .then(|| {
                let mut head = [0u8; 8];
                fs::File::open(&path).ok()?.read_exact(&mut head).ok()?;
                Some(u32::from_le_bytes([head[4], head[5], head[6], head[7]]))
            })
            .flatten();
        out.push(LogFile {
            name,
            size,
            modified: meta
                .and_then(|m| times.for_file(&path, &m).ok()?[1])
                .map(|t| {
                    chrono::DateTime::<chrono::Utc>::from(t)
                        .to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
                }),
            role,
            generation,
            path,
        });
    }
    out.sort_by(|a, b| {
        a.name
            .to_ascii_lowercase()
            .cmp(&b.name.to_ascii_lowercase())
    });
    out
}

/// Another folder (`Windows\Logs`, or the folders a domain controller's registry names) can
/// hold other streams. Keep only the database's own stream there, even for a raw, no-replay
/// comparison: its logs, and its checkpoint.
pub fn select_sibling_logs(logs: &mut Vec<LogFile>, database: &Path, header: &ese::Header) {
    let folder = database
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let head = |path: &Path, len: u64| -> Option<Vec<u8>> {
        let mut bytes = Vec::new();
        fs::File::open(path)
            .ok()?
            .take(len)
            .read_to_end(&mut bytes)
            .ok()?;
        Some(bytes)
    };
    logs.retain(|log| {
        if log.path.parent() == Some(folder) {
            return true;
        }
        match log.role {
            "current log" | "older log" => head(&log.path, ese::log::SEGMENT_SIZE as u64)
                .is_some_and(|bytes| {
                    ese::log::LogFileHeader::parse(&bytes)
                        .is_ok_and(|h| h.signature == header.log_signature)
                }),
            "checkpoint" => {
                head(&log.path, 2 * ese::log::SEGMENT_SIZE as u64).is_some_and(|bytes| {
                    ese::log::Checkpoint::parse(&bytes)
                        .is_ok_and(|c| c.signature == header.log_signature)
                })
            }
            _ => false,
        }
    });
}

/// What the logs say about recovery: which generations the database needs from its header,
/// and which of them are present.
pub fn coverage(logs: &[LogFile], required: Option<(u32, u32)>) -> String {
    let mut present: Vec<u32> = logs
        .iter()
        .filter(|l| matches!(l.role, "current log" | "older log"))
        .filter_map(|l| l.generation)
        .collect();
    present.sort_unstable();
    present.dedup();
    let checkpoint = logs.iter().any(|l| l.role == "checkpoint");
    if present.is_empty() {
        return "No transaction logs (edb*.log) are beside the database".into();
    }
    let mut text = format!(
        "Log generations present: {}{}",
        present
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(", "),
        if checkpoint {
            "; checkpoint edb.chk present"
        } else {
            "; no checkpoint edb.chk"
        }
    );
    if let Some((from, through)) = required {
        // Generation numbers come from untrusted headers. Walk only the actual logs,
        // even if a corrupt field would otherwise describe billions of missing files.
        let mut next = u64::from(from);
        let mut missing = Vec::new();
        for generation in present
            .iter()
            .copied()
            .filter(|&g| g >= from && g <= through)
            .map(u64::from)
            .chain([u64::from(through) + 1])
        {
            if generation > next {
                let last = generation - 1;
                missing.push(if next == last {
                    next.to_string()
                } else {
                    format!("{next}-{last}")
                });
            }
            next = generation + 1;
        }
        if missing.is_empty() {
            text.push_str(&format!(
                "; required generations from {from} through {through} are all present"
            ));
        } else {
            text.push_str(&format!(
                "; missing required generations from {from} through {through}: {}",
                missing.join(", ")
            ));
        }
    }
    text
}

/// One GUID found in one log.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hit {
    pub key: String,
    pub file: String,
    pub generation: Option<u32>,
    pub utf16: u64,
    pub ascii: u64,
}

fn utf16(text: &str) -> Vec<u8> {
    text.encode_utf16().flat_map(u16::to_le_bytes).collect()
}

/// Search the logs for the GUIDs `keys` (upper case, without braces), ignoring case.
pub fn scan(logs: &[LogFile], keys: &[String]) -> (Vec<Hit>, Vec<String>) {
    let mut hits = Vec::new();
    let mut problems = Vec::new();
    if keys.is_empty() {
        return (hits, problems);
    }
    let patterns: Vec<(Vec<u8>, Vec<u8>)> = keys
        .iter()
        .map(|k| {
            let lower = k.to_ascii_lowercase();
            (utf16(&lower), lower.into_bytes())
        })
        .collect();
    let finders: Vec<(Finder, Finder)> = patterns
        .iter()
        .map(|(u, a)| (Finder::new(u), Finder::new(a)))
        .collect();
    let overlap = patterns.iter().map(|(u, _)| u.len()).max().unwrap_or(0);
    let mut scanned = 0u64;
    for log in logs
        .iter()
        .filter(|l| matches!(l.role, "current log" | "older log" | "temporary log"))
    {
        let mut counts = vec![(0u64, 0u64); keys.len()];
        let mut file = match fs::File::open(&log.path) {
            Ok(f) => f,
            Err(e) => {
                problems.push(format!(
                    "{}: {e}",
                    crate::ese_replay::report_path(&log.path)
                ));
                continue;
            }
        };
        let mut buffer: Vec<u8> = Vec::with_capacity(CHUNK + overlap);
        let mut chunk = vec![0u8; CHUNK];
        loop {
            if scanned >= MAX_SCANNED {
                problems.push(format!(
                    "The transaction log search stopped after {MAX_SCANNED} bytes"
                ));
                break;
            }
            let n = match file.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => n,
                Err(e) => {
                    problems.push(format!(
                        "{}: {e}",
                        crate::ese_replay::report_path(&log.path)
                    ));
                    break;
                }
            };
            scanned += n as u64;
            let carried = buffer.len();
            buffer.extend(chunk[..n].iter().map(u8::to_ascii_lowercase));
            for (i, (u, a)) in finders.iter().enumerate() {
                // count only matches that end in the new bytes, so overlap isn't counted twice
                let fresh = |at: usize, len: usize| at + len > carried;
                counts[i].0 += u
                    .find_iter(&buffer)
                    .filter(|&at| fresh(at, patterns[i].0.len()))
                    .count() as u64;
                counts[i].1 += a
                    .find_iter(&buffer)
                    .filter(|&at| fresh(at, patterns[i].1.len()))
                    .count() as u64;
            }
            let keep = overlap.saturating_sub(1).min(buffer.len());
            buffer.drain(..buffer.len() - keep);
        }
        for (i, (u, a)) in counts.into_iter().enumerate() {
            if u + a > 0 {
                hits.push(Hit {
                    key: keys[i].clone(),
                    file: log.name.clone(),
                    generation: log.generation,
                    utf16: u,
                    ascii: a,
                });
            }
        }
    }
    (hits, problems)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logs_are_found_and_searched_across_chunk_boundaries() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("ntds.dit");
        std::fs::write(&db, b"db").unwrap();
        let key = "D4FC302A-E668-4E39-B591-8727A952E04C".to_owned();
        // a UTF-16 GUID that straddles the first chunk boundary, then an ASCII one in lower case
        let mut current = vec![0u8; 8];
        current[4..8].copy_from_slice(&3u32.to_le_bytes());
        current.resize(CHUNK - 10, 0);
        current.extend(utf16(&format!("{{{key}}}")));
        current.extend(b"..");
        current.extend(key.to_ascii_lowercase().as_bytes());
        std::fs::write(dir.path().join("edb.log"), &current).unwrap();
        let mut older = vec![0u8; 8];
        older[4..8].copy_from_slice(&2u32.to_le_bytes());
        std::fs::write(dir.path().join("edb00002.log"), &older).unwrap();
        std::fs::write(dir.path().join("edb.chk"), [0u8; 16]).unwrap();
        std::fs::write(dir.path().join("edbres00001.jrs"), utf16(&key)).unwrap();
        std::fs::write(dir.path().join("notes.log"), utf16(&key)).unwrap();
        let logs = find(
            &db,
            &crate::image_metadata::SourceTimes::load(None).unwrap(),
        );
        let names: Vec<(&str, &str, Option<u32>)> = logs
            .iter()
            .map(|l| (l.name.as_str(), l.role, l.generation))
            .collect();
        assert_eq!(
            names,
            [
                ("edb.chk", "checkpoint", None),
                ("edb.log", "current log", Some(3)),
                ("edb00002.log", "older log", Some(2)),
                ("edbres00001.jrs", "reserve log", None),
            ]
        );
        let other = "6AC1786C-016F-11D2-945F-00C04FB984F9".to_owned();
        let (hits, problems) = scan(&logs, &[key.clone(), other]);
        assert!(problems.is_empty());
        assert_eq!(
            hits,
            [Hit {
                key,
                file: "edb.log".into(),
                generation: Some(3),
                utf16: 1,
                ascii: 1
            }]
        );
        assert_eq!(
            coverage(&logs, Some((3, 3))),
            "Log generations present: 2, 3; checkpoint edb.chk present; required generations from 3 through 3 are all present"
        );
        assert!(
            coverage(&logs, Some((1, 4)))
                .contains("missing required generations from 1 through 4: 1, 4")
        );
        assert!(coverage(&logs, Some((1, u32::MAX))).ends_with(": 1, 4-4294967295"));
        assert!(coverage(&[], Some((1, 1))).starts_with("No transaction logs"));
    }
}
