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

//! Dirty ESE databases: replaying their transaction logs in memory.
//!
//! A database copied from a running system (`SRUDB.dat`, `WebCacheV01.dat`, `Windows.edb`, the
//! UAL `.mdb` files) is usually left in a dirty shutdown: changes of committed transactions may
//! still be only in its transaction logs (`<base>*.log`, with the checkpoint `<base>.chk`, the
//! base name `SRU`, `V01`, `MSS`, `Svc` or `edb`). [`open`] finds the log stream of a dirty
//! database beside it (by its log signature, whatever the base name), and replays it in memory
//! with ys-srum-parser's ESE reader, as Windows' soft recovery (`esentutl /r`) would on a copy:
//! committed changes redone, transactions left open rolled back. The database file and the logs
//! are only read. When the replay is refused (a missing or damaged log, logs of another database,
//! an unsupported record), the database is read as the file is, and the reason is reported.
//!
//! A parser adopts it in a few lines:
//!
//! ```ignore
//! let data = std::fs::read(path)?;
//! let opened = crate::ese_replay::open(&data, path, !opts.no_log_replay)?;
//! if let Some(note) = opened.replay.note(&source) { /* print it */ }
//! opened.replay.emit(&source); // the auto-parse manifest's EseLogReplay entry
//! // read opened.db (an ese::Database) as before
//! ```
//!
//! Readers that take the file's bytes ([`read`]) get the recovered copy's bytes instead.

use ese::{Database, DatabaseState, LogSet, ReplayOutcome, ReplayReport};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

/// Before the JSON of a replay a parser run by auto-parse writes to stderr, one line per dirty
/// database, for the manifest's `EseLogReplay`.
pub(crate) const REPORT_PREFIX: &str = "JUNTEI_ESE_LOG_REPLAY: ";

/// Set by auto-parse for the parsers it runs: write [`REPORT_PREFIX`] lines.
pub(crate) const REPORT_ENV: &str = "JUNTEI_REPORT_ESE_LOG_REPLAY";

/// What became of a database's transaction logs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Replay {
    /// The database was not left dirty: nothing to replay.
    NotNeeded,
    /// Left dirty and read as it is: replay was turned off (`--no-log-replay`).
    Disabled,
    /// Left dirty, with no transaction logs of its own beside it: read as it is.
    NoLogs,
    /// Left dirty, its logs replayed in memory.
    Applied {
        /// The log and checkpoint files found.
        logs: Vec<String>,
        report: ReplayReport,
    },
    /// Left dirty, its logs beside it but not replayed: read as it is, for this reason.
    Refused {
        /// The log and checkpoint files found.
        logs: Vec<String>,
        reason: String,
    },
}

impl Replay {
    /// The console note for database `source`: what was replayed, or why a dirty database is
    /// read as it is. `None` when there is nothing to say (a database not left dirty; a dirty
    /// database without logs or with replay turned off already has its dirty-shutdown problem).
    pub fn note(&self, source: &str) -> Option<String> {
        match self {
            Self::NotNeeded | Self::Disabled | Self::NoLogs => None,
            Self::Applied { logs, report } => {
                let mut note = format!(
                    "{source}: recovered the dirty database in memory with its transaction logs ({})",
                    files(logs)
                );
                if let Some((first, last)) = report.generations {
                    note.push_str(&format!(": generations {first:#X} to {last:#X}"));
                }
                if let (Some(first), Some(last)) = (report.first_time, report.last_time) {
                    note.push_str(&format!(" ({first} to {last})"));
                }
                note.push_str(&format!(
                    ", {} log records, {} page changes redone ({} already in the file), {} \
                     transactions committed, {} left open and rolled back.",
                    report.records,
                    report.redone,
                    report.already_applied,
                    report.committed,
                    report.rolled_back.len()
                ));
                // Remarks (log files left out, an earlier start) as sentences.
                for remark in &report.notes {
                    let mut chars = remark.chars();
                    if let Some(first) = chars.next() {
                        note.push(' ');
                        note.extend(first.to_uppercase());
                        note.push_str(chars.as_str());
                        if !remark.ends_with('.') {
                            note.push('.');
                        }
                    }
                }
                Some(note)
            }
            Self::Refused { logs, reason } => Some(format!(
                "{source}: did not replay the transaction logs ({}): {reason}. The dirty database \
                 is read as it is; changes still only in the logs are missing.",
                files(logs)
            )),
        }
    }

    /// The manifest's record of database `source`: `None` for a database not left dirty.
    pub fn to_json(&self, source: &str) -> Option<Value> {
        let (outcome, logs) = match self {
            Self::NotNeeded => return None,
            Self::Disabled => ("disabled", None),
            Self::NoLogs => ("no-logs", None),
            Self::Applied { logs, .. } => ("applied", Some(logs)),
            Self::Refused { logs, .. } => ("refused", Some(logs)),
        };
        let mut value = json!({
            "Database": source,
            "Replay": outcome,
        });
        if let Some(logs) = logs {
            value["Logs"] = json!(logs);
        }
        match self {
            Self::Applied { report, .. } => {
                value["Generations"] = json!(report.generations.map(|(a, b)| [a, b]));
                value["FirstLogTime"] = json!(report.first_time.map(|t| t.to_string()));
                value["LastLogTime"] = json!(report.last_time.map(|t| t.to_string()));
                value["Records"] = json!(report.records);
                value["Redone"] = json!(report.redone);
                value["AlreadyInFile"] = json!(report.already_applied);
                value["Committed"] = json!(report.committed);
                value["RolledBack"] = json!(report.rolled_back.len());
                value["PagesChanged"] = json!(report.pages_changed);
                if !report.notes.is_empty() {
                    value["Notes"] = json!(report.notes);
                }
            }
            Self::Refused { reason, .. } => value["Reason"] = json!(reason),
            _ => {}
        }
        Some(value)
    }

    /// Under auto-parse, write the manifest's record of database `source` to stderr.
    pub fn emit(&self, source: &str) {
        if std::env::var_os(REPORT_ENV).is_some()
            && let Some(value) = self.to_json(source)
        {
            eprintln!("{REPORT_PREFIX}{value}");
        }
    }
}

/// `SRU.chk and 12 log files`, or the names when there are a few.
fn files(names: &[String]) -> String {
    let (checkpoints, logs): (Vec<&String>, Vec<&String>) = names
        .iter()
        .partition(|name| name.to_ascii_lowercase().ends_with(".chk"));
    if logs.len() <= 3 {
        return names.join(", ");
    }
    let mut text = checkpoints
        .iter()
        .map(|name| name.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    if !text.is_empty() {
        text.push_str(" and ");
    }
    text.push_str(&format!("{} log files", logs.len()));
    text
}

/// A database opened by [`open`], and what became of its logs.
pub struct Opened<'a> {
    pub db: Database<'a>,
    pub replay: Replay,
}

/// Open the ESE database `data`, read from `path`: when it was left dirty and `replay` is set,
/// with the transaction logs of its own found in its folder replayed in memory.
///
/// # Errors
/// When it isn't an ESE database or its header can't be used.
pub fn open<'a>(data: &'a [u8], path: &Path, replay: bool) -> Result<Opened<'a>, ese::Error> {
    open_with_logs_in(data, &directory_of(path), replay)
}

/// [`open`], with the logs looked for in `logs` instead of the database's folder.
///
/// # Errors
/// When it isn't an ESE database or its header can't be used.
pub fn open_with_logs_in<'a>(
    data: &'a [u8],
    logs: &Path,
    replay: bool,
) -> Result<Opened<'a>, ese::Error> {
    let db = Database::open(data)?;
    if db.header.state != DatabaseState::DirtyShutdown {
        return Ok(Opened {
            db,
            replay: Replay::NotNeeded,
        });
    }
    if !replay {
        return Ok(Opened {
            db,
            replay: Replay::Disabled,
        });
    }
    let set = match LogSet::for_database(logs, &db.header) {
        Ok(Some(set)) => set,
        Ok(None) => {
            return Ok(Opened {
                db,
                replay: Replay::NoLogs,
            });
        }
        Err(e) => {
            return Ok(Opened {
                db,
                replay: Replay::Refused {
                    logs: Vec::new(),
                    reason: format!("the transaction logs could not be read: {e}"),
                },
            });
        }
    };
    let mut names: Vec<String> = set
        .checkpoint_name()
        .into_iter()
        .chain(set.log_names())
        .map(str::to_owned)
        .collect();
    names.sort_by_key(|name| name.to_ascii_lowercase());
    let replayed = Database::open_with_logs(data, &set)?;
    let replay = match replayed.replay.clone() {
        Some(report) => match &report.outcome {
            ReplayOutcome::Applied => Replay::Applied {
                logs: names,
                report,
            },
            ReplayOutcome::Refused(reason) => Replay::Refused {
                logs: names,
                reason: reason.clone(),
            },
            ReplayOutcome::NotNeeded(_) => Replay::NotNeeded,
        },
        None => Replay::NotNeeded,
    };
    Ok(Opened {
        db: replayed,
        replay,
    })
}

/// The bytes of the ESE database at `path` for a reader that takes a file's bytes: when it was
/// left dirty and its logs could be replayed (`replay` set), those of the recovered copy, marked
/// as shut down cleanly; else the file's. A file that isn't an ESE database is returned as it is,
/// for the reader to report.
///
/// # Errors
/// When the file can't be read.
pub fn read(path: &Path, replay: bool) -> std::io::Result<(Vec<u8>, Replay)> {
    let data = std::fs::read(path)?;
    let (recovered, status) = match open(&data, path, replay) {
        Ok(opened) => (opened.db.recovered_file(), opened.replay),
        Err(_) => (None, Replay::NotNeeded),
    };
    Ok((recovered.unwrap_or(data), status))
}

/// The folder a database is in (`.` for a bare file name).
fn directory_of(path: &Path) -> PathBuf {
    path.parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}

/// Whether a file name is one of an ESE log stream's (any 3-character base name): a log
/// (`SRU.log`, `SRU00059.log`, `edb0000A.log`), a checkpoint (`SRU.chk`), a reserve log
/// (`SRUres00001.jrs`) or the next log being prepared (`SRUtmp.log`).
pub fn is_log_name(name: &str) -> bool {
    name.get(..3)
        .filter(|base| base.bytes().all(|byte| byte.is_ascii_alphanumeric()))
        .is_some_and(|base| ese::log::LogName::classify(name, base).is_some())
}

/// Whether a file name is one of the ESE databases Juntei's parsers read: `SRUDB.dat`, the UAL
/// `.mdb` files, `WebCacheV01.dat` and `Windows.edb`. Disk-image staging copies the log streams
/// beside them.
pub fn is_database_name(name: &str) -> bool {
    crate::srum::is_database_name(name)
        || crate::ual::is_database_name(name)
        || crate::webcache::is_database_name(name)
        || name.eq_ignore_ascii_case("Windows.edb")
}

/// The log stream files beside database `path` ([`is_log_name`]): inputs, never to be
/// overwritten by an output.
pub fn log_files(path: &Path) -> Vec<PathBuf> {
    log_files_in(&directory_of(path))
}

/// The log stream files in `directory` ([`is_log_name`]).
pub fn log_files_in(directory: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .filter(|entry| is_log_name(&entry.file_name().to_string_lossy()))
        .map(|entry| entry.path())
        .collect();
    files.sort();
    files
}

/// Dirty databases replayed and refused, for a parser's summary.
#[derive(Default, Debug)]
pub struct Counts {
    pub applied: usize,
    pub refused: usize,
}

impl Counts {
    pub fn add(&mut self, replay: &Replay) {
        match replay {
            Replay::Applied { .. } => self.applied += 1,
            Replay::Refused { .. } => self.refused += 1,
            _ => {}
        }
    }

    /// The summary lines, when a dirty database had logs.
    pub fn print(&self, no_color: bool) {
        if self.applied > 0 {
            crate::util::p_label(
                no_color,
                "Recovered with transaction logs (in memory): ",
                &crate::util::fmt_num(self.applied),
            );
        }
        if self.refused > 0 {
            crate::util::p_label(
                no_color,
                "Transaction log replay refused (read as they are): ",
                &crate::util::fmt_num(self.refused),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_stream_names_of_any_base_are_recognized() {
        for name in [
            "SRU.log",
            "SRU00059.log",
            "sru0005a.log",
            "SRU.chk",
            "SRUres00001.jrs",
            "SRUtmp.log",
            "V01.log",
            "V0100012.log",
            "MSS.chk",
            "MSS00012.log",
            "Svc.log",
            "edb.chk",
            "edb0000000A.log",
        ] {
            assert!(is_log_name(name), "{name}");
        }
        for name in [
            "SRUDB.dat",
            "SRUDB.jfm",
            "SYSTEM.LOG1",
            "setupapi.dev.log",
            "SRU0005G.log",
            "SRU059.log",
            "WindowsUpdate.log",
            "ab.log",
            "日本語.log",
            "",
        ] {
            assert!(!is_log_name(name), "{name}");
        }
    }

    #[test]
    fn the_four_parsers_databases_are_ese_databases() {
        for name in [
            "SRUDB.dat",
            "Current.mdb",
            "SystemIdentity.mdb",
            "WebCacheV01.dat",
            "windows.edb",
        ] {
            assert!(is_database_name(name), "{name}");
        }
        for name in ["Windows.db", "SRU.log", "NTUSER.DAT"] {
            assert!(!is_database_name(name), "{name}");
        }
    }

    #[test]
    fn many_logs_are_counted_in_the_note() {
        let names: Vec<String> = ["MSS.chk", "MSS.log", "MSS00001.log", "MSS00002.log"]
            .iter()
            .map(|s| (*s).to_owned())
            .collect();
        assert_eq!(files(&names[..3]), "MSS.chk, MSS.log, MSS00001.log");
        assert_eq!(
            files(&names),
            "MSS.chk, MSS.log, MSS00001.log, MSS00002.log"
        );
        let mut more = names.clone();
        more.push("MSS00003.log".into());
        assert_eq!(files(&more), "MSS.chk and 4 log files");
    }

    #[test]
    fn a_database_not_left_dirty_has_no_note_or_record() {
        assert_eq!(Replay::NotNeeded.note("x"), None);
        assert_eq!(Replay::NotNeeded.to_json("x"), None);
        assert_eq!(Replay::NoLogs.note("x"), None);
        let refused = Replay::Refused {
            logs: vec!["SRU.chk".into()],
            reason: "log generation 0x5A is missing".into(),
        };
        let note = refused.note("SRUDB.dat").unwrap();
        assert!(note.contains("log generation 0x5A is missing"), "{note}");
        let value = refused.to_json("SRUDB.dat").unwrap();
        assert_eq!(value["Replay"], "refused");
        assert_eq!(value["Logs"][0], "SRU.chk");
        assert_eq!(Replay::NoLogs.to_json("a").unwrap()["Replay"], "no-logs");
    }
}
