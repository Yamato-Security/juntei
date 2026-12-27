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

use ese::log::{LogFileHeader, LogName, MAX_LOG_BYTES, SEGMENT_SIZE};
use ese::{Database, DatabaseState, LogSet, ReplayOutcome, ReplayReport};
use serde_json::{Value, json};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

pub(crate) mod certsvc;
mod ntds;
pub(crate) use ntds::{
    Registration, Sysvol, external_database, is_volume, registered_sysvol, registration,
};

pub(crate) fn registry_inputs(database: &Path) -> Vec<PathBuf> {
    ntds::registry_inputs(database)
}

fn is_ntds_database(path: &Path) -> bool {
    path.file_name()
        .is_some_and(|n| n.eq_ignore_ascii_case("ntds.dit"))
}

/// The discovery paths are canonical, but an auto-parse report must remain portable.
pub(crate) fn report_path(path: &Path) -> String {
    if std::env::var_os(REPORT_ENV).is_some() {
        crate::auto_parse::shown(path)
    } else {
        path.display().to_string()
    }
}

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
    /// read as it is. The dirty-state warning alone does not explain why replay did not run.
    pub fn note(&self, source: &str) -> Option<String> {
        match self {
            Self::NotNeeded => None,
            Self::Disabled => Some(format!(
                "{source}: transaction log replay disabled (--no-log-replay). Reading the original dirty database."
            )),
            Self::NoLogs => Some(format!(
                "{source}: no matching transaction logs found. Reading the original dirty database."
            )),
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
    let (checkpoints, logs): (Vec<&String>, Vec<&String>) = names.iter().partition(|name| {
        name.to_ascii_lowercase().ends_with(".chk") || name.to_ascii_lowercase().ends_with(".jcp")
    });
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
    /// When the logs were found where a domain controller's registry says they are: which
    /// value named the folder, and in which hive.
    pub logs_named_by: Option<String>,
}

/// Open the ESE database `data`, read from `path`: when it was left dirty and `replay` is set,
/// with the transaction logs of its own found in its folder replayed in memory.
///
/// # Errors
/// When it isn't an ESE database or its header can't be used.
pub fn open<'a>(data: &'a [u8], path: &Path, replay: bool) -> Result<Opened<'a>, ese::Error> {
    open_with_logs_in(data, path, None, replay)
}

/// Some DCs store their logs in Windows/Logs and the checkpoint in Windows/NTDS.
/// Never traverse a link, search unrelated directories or choose between ambiguous names.
pub fn ntds_logs(path: &Path) -> Option<PathBuf> {
    let ntds = path.parent()?;
    let windows = ntds.parent()?;
    if !path.file_name()?.eq_ignore_ascii_case("ntds.dit")
        || !ntds.file_name()?.eq_ignore_ascii_case("NTDS")
        || !windows.file_name()?.eq_ignore_ascii_case("Windows")
    {
        return None;
    }
    let mut folders = std::fs::read_dir(windows).ok()?.flatten().filter(|e| {
        e.file_name().eq_ignore_ascii_case("Logs") && e.file_type().is_ok_and(|t| t.is_dir())
    });
    let folder = folders.next()?.path();
    folders.next().is_none().then_some(folder)
}

// Windows Search also uses .jtx and .jcp. Keep the original names and use
// the same rules as .log and .chk for numbered generations and spare files.
fn jtx_kind(name: &str) -> Option<LogName> {
    let (stem, ext) = name.rsplit_once('.')?;
    let base = stem.get(..3)?.as_bytes();
    if !base.iter().all(u8::is_ascii_alphanumeric) {
        return None;
    }
    if ext.eq_ignore_ascii_case("jcp") && stem.len() == 3 {
        Some(LogName::Checkpoint)
    } else if ext.eq_ignore_ascii_case("jtx") {
        LogName::classify(&format!("{stem}.log"), &stem[..3])
    } else {
        None
    }
}

const CHECKPOINT_BYTES: u64 = (2 * SEGMENT_SIZE) as u64;

fn prefix(path: &Path, len: u64) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take(len)
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// Probe headers before loading a stream. The ESE reader validates signatures,
/// checksums, continuity and replay operations exactly as for a .log stream.
fn jtx_set(folder: &Path, header: &ese::Header) -> io::Result<Option<LogSet<'static>>> {
    let mut candidates = Vec::new();
    for entry in std::fs::read_dir(folder)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if let Some(kind) = jtx_kind(&name)
            && kind != LogName::Spare
            && entry.file_type()?.is_file()
        {
            candidates.push((name, kind));
        }
    }
    candidates.sort_by(|a, b| a.0.cmp(&b.0));
    let mut base = None;
    for (name, kind) in &candidates {
        if *kind != LogName::Checkpoint
            && LogFileHeader::parse(&prefix(&folder.join(name), SEGMENT_SIZE as u64)?)
                .is_ok_and(|log| log.signature == header.log_signature)
        {
            base = Some(name[..3].to_owned());
            break;
        }
    }
    let Some(base) = base else { return Ok(None) };
    let mut set = LogSet::new();
    let mut remaining = MAX_LOG_BYTES;
    for (name, kind) in candidates {
        if !name[..3].eq_ignore_ascii_case(&base) {
            continue;
        }
        let path = folder.join(&name);
        if kind == LogName::Checkpoint {
            set.set_checkpoint(name, prefix(&path, CHECKPOINT_BYTES)?);
            continue;
        }
        let len = path.metadata()?.len();
        remaining = remaining
            .checked_sub(len)
            .ok_or_else(|| io::Error::other("the ESE log stream exceeds its size limit"))?;
        let bytes = prefix(&path, len)?;
        if bytes.len() as u64 != len {
            return Err(io::Error::other(format!(
                "{name} was truncated during reading"
            )));
        }
        // The crate checks generation numbers in .log names only.
        if let LogName::Generation(expected) = kind
            && let Ok(log) = LogFileHeader::parse(&bytes)
            && log.signature == header.log_signature
            && log.generation != expected
        {
            return Err(io::Error::other(format!(
                "{name}: log generation does not match its file name"
            )));
        }
        set.add_log(name, bytes);
    }
    Ok(Some(set))
}

/// Where the files of a log set are, when not in the folder searched first.
#[derive(Default)]
struct Placement {
    /// The folder of the logs.
    logs: Option<PathBuf>,
    /// The folder of the checkpoint.
    checkpoint: Option<PathBuf>,
    /// The registry value that named the log folder ([`ntds::Folders::named_by`]).
    named_by: Option<String>,
}

/// Probe the headers before reading entire streams. A valid checkpoint by itself is
/// insufficient: LogSet::for_database can otherwise return the unrelated logs next to it.
fn registered_stream<'a>(
    folders: &'a [PathBuf],
    header: &ese::Header,
) -> io::Result<Option<(&'a Path, String)>> {
    let mut selected: Option<(&Path, String)> = None;
    for dir in folders {
        for file in std::fs::read_dir(dir)? {
            let file = file?;
            let name = file.file_name();
            let Some(name) = name.to_str() else { continue };
            let Some(base) = name
                .get(..3)
                .filter(|b| b.bytes().all(|c| c.is_ascii_alphanumeric()))
            else {
                continue;
            };
            if !matches!(
                LogName::classify(name, base),
                Some(LogName::Current | LogName::Generation(_))
            ) || !file.file_type()?.is_file()
                || !LogFileHeader::parse(&prefix(&file.path(), SEGMENT_SIZE as u64)?)
                    .is_ok_and(|log| log.signature == header.log_signature)
            {
                continue;
            }
            if let Some((other, other_base)) = &selected {
                if *other != dir || !other_base.eq_ignore_ascii_case(base) {
                    return Err(io::Error::other(
                        "multiple matching ESE log streams in the registered locations",
                    ));
                }
            } else {
                selected = Some((dir, base.to_owned()));
            }
        }
    }
    Ok(selected)
}

/// DSA Working Directory can be separate even when the logs and ntds.dit are together.
/// Read only matching checkpoint headers, without loading a second set of log files.
fn registered_checkpoint(
    dirs: &[PathBuf],
    header: &ese::Header,
) -> io::Result<Option<(PathBuf, String, Vec<u8>)>> {
    let mut found = None;
    for dir in dirs {
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            if !entry.file_name().eq_ignore_ascii_case("edb.chk") || !entry.file_type()?.is_file() {
                continue;
            }
            let bytes = prefix(&entry.path(), CHECKPOINT_BYTES)?;
            if ese::log::Checkpoint::parse(&bytes)
                .is_ok_and(|c| c.signature == header.log_signature)
            {
                if found.is_some() {
                    return Err(io::Error::other(
                        "multiple matching ESE checkpoints in the registered working directories",
                    ));
                }
                found = Some((
                    dir.clone(),
                    entry.file_name().to_string_lossy().into_owned(),
                    bytes,
                ));
            }
        }
    }
    Ok(found)
}

/// Use one stream only, with an explicit directory taking priority over discovery.
fn log_set(
    path: &Path,
    explicit: Option<&Path>,
    header: &ese::Header,
    ca: Option<&certsvc::Streams>,
) -> io::Result<(Option<LogSet<'static>>, Placement)> {
    let folder = directory_of(path);
    let search = explicit.unwrap_or(&folder);
    let ntds = (explicit.is_none() && ca.is_none())
        .then(|| ntds::folders(path))
        .flatten();
    let registered = ntds
        .as_ref()
        .map(|d| (&d.logs, &d.working))
        .or_else(|| ca.map(|c| (&c.logs, &c.working)));
    let mut placement = Placement::default();
    let mut set = if let Some((logs, _)) = registered
        && let Some((dir, base)) = registered_stream(logs, header)?
    {
        let stream = LogSet::from_directory(dir, &base)?;
        if !same_folder(dir, &folder) {
            placement.logs = Some(dir.to_path_buf());
            placement.named_by = ntds.as_ref().map(ntds::Folders::named_by).or_else(|| {
                ca.map(|c| format!("DBLogDirectory (CertSvc in {})", report_path(&c.hive)))
            });
        }
        Some(stream)
    } else {
        let local = LogSet::for_database(search, header)?;
        if local.as_ref().is_none_or(LogSet::is_empty)
            && let Some(set) = jtx_set(search, header)?
        {
            return Ok((Some(set), Placement::default()));
        }
        if explicit.is_some() {
            return Ok((local, Placement::default()));
        }
        if local.as_ref().is_none_or(LogSet::is_empty)
            && registered.is_none()
            && let Some(other) = ntds_logs(path)
            && let Some(stream) = LogSet::for_database(&other, header)?
            && !stream.is_empty()
        {
            placement.logs = Some(other);
            Some(stream)
        } else {
            local
        }
    };

    if let Some(stream) = set.as_mut().filter(|s| !s.is_empty()) {
        placement.checkpoint = placement.logs.clone();
        if let Some((_, working)) = registered
            && let Some((dir, name, bytes)) = registered_checkpoint(working, header)?
        {
            stream.set_checkpoint(name, bytes);
            placement.checkpoint = Some(dir);
        } else if placement.logs.is_some()
            && stream.checkpoint_name().is_none()
            && let Some((_, name, bytes)) = registered_checkpoint(&[folder], header)?
        {
            stream.set_checkpoint(name, bytes);
            placement.checkpoint = None;
        }
    }
    Ok((set, placement))
}

/// Whether two paths are the same folder.
fn same_folder(a: &Path, b: &Path) -> bool {
    let full = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
    full(a) == full(b)
}

/// [`open`] with an optional explicit log directory. An explicit directory is authoritative.
pub fn open_with_logs_in<'a>(
    data: &'a [u8],
    path: &Path,
    explicit: Option<&Path>,
    replay: bool,
) -> Result<Opened<'a>, ese::Error> {
    open_registered(data, path, explicit, replay, None)
}

/// Read a CA database with its collected CertSvc log and checkpoint locations.
pub(crate) fn open_certlog<'a>(
    data: &'a [u8],
    path: &Path,
    replay: bool,
    ca: Option<&certsvc::Streams>,
) -> Result<Opened<'a>, ese::Error> {
    // An unregistered CA uses adjacent logs only, even if someone named the
    // database ntds.dit. Do not let it trigger Active Directory hive discovery.
    let local = ca.is_none().then(|| directory_of(path));
    open_registered(data, path, local.as_deref(), replay, ca)
}

fn open_registered<'a>(
    data: &'a [u8],
    path: &Path,
    explicit: Option<&Path>,
    replay: bool,
    ca: Option<&certsvc::Streams>,
) -> Result<Opened<'a>, ese::Error> {
    let db = Database::open(data)?;
    if db.header.state != DatabaseState::DirtyShutdown {
        return Ok(Opened {
            db,
            replay: Replay::NotNeeded,
            logs_named_by: None,
        });
    }
    if !replay {
        return Ok(Opened {
            db,
            replay: Replay::Disabled,
            logs_named_by: None,
        });
    }
    let (set, placement) = match log_set(path, explicit, &db.header, ca) {
        Ok((Some(set), placement)) => (set, placement),
        Ok((None, _)) => {
            return Ok(Opened {
                db,
                replay: Replay::NoLogs,
                logs_named_by: None,
            });
        }
        Err(e) => {
            return Ok(Opened {
                db,
                replay: Replay::Refused {
                    logs: Vec::new(),
                    reason: format!("the transaction logs could not be read: {e}"),
                },
                logs_named_by: None,
            });
        }
    };
    let folder = directory_of(path);
    let mut names: Vec<String> = set
        .checkpoint_name()
        .map(|name| shown_in(placement.checkpoint.as_deref(), &folder, name))
        .into_iter()
        .chain(
            set.log_names()
                .map(|name| shown_in(placement.logs.as_deref(), &folder, name)),
        )
        .collect();
    names.sort_by_key(|name| name.to_ascii_lowercase());
    drop(db);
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
        logs_named_by: placement.named_by,
    })
}

/// How a log or checkpoint file is named in the replay's list: by its name when it is in the
/// database's folder, `../Logs/edb.log` beside it, else by its full path.
fn shown_in(dir: Option<&Path>, folder: &Path, name: &str) -> String {
    let Some(dir) = dir.filter(|dir| !same_folder(dir, folder)) else {
        return name.to_owned();
    };
    let full = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
    let (dir_full, folder_full) = (full(dir), full(folder));
    match dir_full.file_name() {
        Some(last) if dir_full.parent().is_some() && dir_full.parent() == folder_full.parent() => {
            format!("../{}/{name}", last.to_string_lossy())
        }
        _ => report_path(&dir.join(name)),
    }
}

/// The folder a database is in (`.` for a bare file name).
pub(crate) fn directory_of(path: &Path) -> PathBuf {
    path.parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}

/// Whether a file name is one of an ESE log stream's (any 3-character base name): a log
/// (`SRU.log`, `SRU00059.log`, `edb0000A.log`), a checkpoint (`SRU.chk`), a reserve log
/// (`SRUres00001.jrs`) or the next log being prepared (`SRUtmp.log`). Windows Search may
/// use `.jtx` and `.jcp` for its log and checkpoint files.
pub fn is_log_name(name: &str) -> bool {
    name.get(..3)
        .filter(|base| base.bytes().all(|byte| byte.is_ascii_alphanumeric()))
        .is_some_and(|base| LogName::classify(name, base).is_some() || jtx_kind(name).is_some())
}

/// Whether a file is a domain controller's transaction log or checkpoint (`edb.log`,
/// `edbNNNNN.log`, `edb.chk`), by its name and the first 4 KiB of it. Disk-image staging copies
/// them wherever they are: a domain controller's registry can put them on another volume than
/// `ntds.dit`.
pub fn is_ntds_log_head(name: &str, head: &[u8]) -> bool {
    match LogName::classify(name, "edb") {
        Some(LogName::Current | LogName::Generation(_)) => LogFileHeader::parse(head).is_ok(),
        Some(LogName::Checkpoint) => ese::log::Checkpoint::parse(head).is_ok(),
        _ => false,
    }
}

/// Whether a file name is one of the ESE databases Juntei's parsers read: `SRUDB.dat`, the UAL
/// `.mdb` files, `WebCacheV01.dat`, `Windows.edb`, `ntds.dit` and BITS's `qmgr.db`. Disk-image
/// staging copies the log streams beside them.
pub fn is_database_name(name: &str) -> bool {
    crate::srum::is_database_name(name)
        || crate::bits::is_database_name(name)
        || crate::ual::is_database_name(name)
        || crate::webcache::is_database_name(name)
        || name.eq_ignore_ascii_case("Windows.edb")
        || name.eq_ignore_ascii_case("ntds.dit")
}

/// The log stream files beside database `path` ([`is_log_name`]): inputs, never to be
/// overwritten by an output.
pub fn log_files(path: &Path) -> Vec<PathBuf> {
    let folder = directory_of(path);
    let mut files = log_files_in(&folder);
    let mut others: Vec<PathBuf> = ntds_logs(path).into_iter().collect();
    if let Some(found) = ntds::folders(path) {
        others.extend(found.logs);
        others.extend(found.working);
    }
    let mut seen = vec![folder];
    for dir in others {
        if !seen.iter().any(|done| same_folder(done, &dir)) {
            files.extend(log_files_in(&dir));
            seen.push(dir);
        }
    }
    files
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
    fn the_parsers_databases_are_ese_databases() {
        for name in [
            "SRUDB.dat",
            "Current.mdb",
            "SystemIdentity.mdb",
            "WebCacheV01.dat",
            "windows.edb",
            "NTDS.dit",
            "qmgr.db",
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
        assert!(
            Replay::NoLogs
                .note("x")
                .unwrap()
                .contains("no matching transaction logs")
        );
        assert!(
            Replay::Disabled
                .note("x")
                .unwrap()
                .contains("--no-log-replay")
        );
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
