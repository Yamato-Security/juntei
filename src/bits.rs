// Copyright (C) 2026 Shirofune Security Co., Ltd.
// SPDX-License-Identifier: RPL-1.5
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

//! `parse-ese bits`: the Background Intelligent Transfer Service's job queue.
//!
//! Windows 10 and later keep BITS jobs in the ESE database
//! `ProgramData\Microsoft\Network\Downloader\qmgr.db`: one row per job in its `Jobs` table and one
//! per file in its `Files` table, each a GUID (`Id`) and a binary record (`Blob`, read in
//! [`format`]). A job's record lists the GUIDs of its files.
//!
//! One output record is written per file of each job, the job's fields repeated, and one for a
//! job without files. The rows of the two tables are the current jobs (`Record` `Current`). Job
//! and file records also stay in the database's bytes after BITS rewrote or removed them: they
//! are found by their class GUIDs and written as `Carved` records, each distinct record once,
//! leaving out copies of a current record. A carved job is never joined to files by GUID (the
//! files of an old version may have changed); it lists its file GUIDs, and a carved file shows
//! its GUID when the row holding it is still around it.
//!
//! The times are the job's own (creation, last modification, transfer completion) and the time
//! of the transferred file at its source, all UTC as BITS stored them. Windows Vista to 8.1 kept
//! the queue in `qmgr0.dat` and `qmgr1.dat`, a different format that is not read.

mod format;

use crate::cli::{BitsOptions, BitsOutputType};
use crate::color::JunteiColor;
use crate::ese_replay;
use crate::progress;
use crate::util::{self, error_msg, fmt_num, p, p_label};
use ese::Value;
use format::{FileRecord, Found, Job};
use indicatif::ProgressBar;
use serde_json::{Map, Value as Json, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

/// Larger files are refused: a queue database of many gigabytes exists (BITS can leave one to
/// grow), but the file is mapped whole and a damaged size must not become an unbounded read.
const MAX_FILE_SIZE: u64 = 16 * 1024 * 1024 * 1024;
/// The most one row's `Blob` may hold (BITS records are a few kilobytes).
const ROW_LONG_VALUE_LIMIT: usize = 16 * 1024 * 1024;
/// Carved records kept per database; past it the rest are counted as a problem.
const MAX_CARVED: usize = 200_000;
const MAX_PRINTED_ERRORS: usize = 10;
/// Notification command lines listed in the summary.
const MAX_PRINTED: usize = 20;
const ESE_SIGNATURE: [u8; 4] = [0xEF, 0xCD, 0xAB, 0x89];

/// The queue database of Windows 10 and later, as `-d` finds it.
pub fn is_database_name(name: &str) -> bool {
    name.eq_ignore_ascii_case("qmgr.db")
}

/// The queue files of Windows Vista to 8.1, which are not read.
fn is_legacy_name(name: &str) -> bool {
    name.eq_ignore_ascii_case("qmgr0.dat") || name.eq_ignore_ascii_case("qmgr1.dat")
}

/// A GUID as BITS and `bitsadmin` show it: `{E10956A1-AF43-42C9-92E6-6F9856EBA7F6}`. Persistence
/// Hunter writes carved job GUIDs the same way.
pub(crate) fn guid_text(raw: &[u8; 16]) -> String {
    format!(
        "{{{:08X}-{:04X}-{:04X}-{:02X}{:02X}-{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}}}",
        u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]),
        u16::from_le_bytes([raw[4], raw[5]]),
        u16::from_le_bytes([raw[6], raw[7]]),
        raw[8],
        raw[9],
        raw[10],
        raw[11],
        raw[12],
        raw[13],
        raw[14],
        raw[15]
    )
}

/// The command a job's notification runs: BITS starts the program with the parameters as the
/// command line, which by convention begin with the program; when they do not, the program is
/// put in front. Persistence Hunter shows carved notification commands the same way.
pub(crate) fn notify_command_line(program: &str, parameters: &str) -> String {
    let program = program.trim();
    let parameters = parameters.trim();
    let executable = program.trim_matches('"').to_lowercase();
    let command = parameters.to_lowercase();
    let has_program = if let Some(quoted) = command.strip_prefix('"') {
        quoted
            .strip_prefix(&executable)
            .and_then(|s| s.strip_prefix('"'))
    } else {
        command.strip_prefix(&executable)
    }
    .is_some_and(|tail| tail.is_empty() || tail.starts_with(char::is_whitespace));
    if executable.is_empty() || has_program {
        parameters.to_string()
    } else {
        format!("{program} {parameters}").trim().to_string()
    }
}

// --- inputs -------------------------------------------------------------------------------------

/// One database file to read.
struct Source {
    path: PathBuf,
    /// `SourceFile`: the path below the input directory with `/` between its names, or the name
    /// of a file given with `-f`. Never an absolute path.
    shown: String,
}

impl Source {
    fn under(root: &Path, path: PathBuf) -> Self {
        let shown =
            crate::powershell_history::parts(path.strip_prefix(root).unwrap_or(&path)).join("/");
        Self { path, shown }
    }

    fn given(path: PathBuf) -> Self {
        let shown = crate::powershell_history::parts(&path)
            .last()
            .cloned()
            .unwrap_or_default();
        Self { path, shown }
    }
}

/// Why a file produced no records.
enum Skip {
    /// Not an ESE database, or one without BITS's tables.
    NotBits(String),
    Unreadable(String),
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

fn open(path: &Path) -> Result<Mapped, Skip> {
    let file = File::open(path).map_err(|e| Skip::Unreadable(e.to_string()))?;
    let size = file
        .metadata()
        .map_err(|e| Skip::Unreadable(e.to_string()))?
        .len();
    if size == 0 {
        return Err(Skip::NotBits("the file is empty".into()));
    }
    if size > MAX_FILE_SIZE {
        return Err(Skip::Unreadable(format!(
            "the file is {} and the limit is {}",
            util::size_display(size),
            util::size_display(MAX_FILE_SIZE)
        )));
    }
    let length = usize::try_from(size)
        .map_err(|_| Skip::Unreadable("the file is too large for this platform".into()))?;
    // SAFETY: this parser operates on immutable evidence copies. The backing file must not be
    // modified or truncated while mapped; a read-only mapping does not protect against another
    // process truncating it. Fix the mapping length to the size checked above.
    match unsafe { memmap2::MmapOptions::new().len(length).map(&file) } {
        Ok(map) => Ok(Mapped::Map(map)),
        // Read the same open handle and enforce the limit again: the path may have been
        // replaced or the file may have grown since metadata was read.
        Err(_) => {
            let mut bytes = Vec::new();
            file.take(MAX_FILE_SIZE.saturating_add(1))
                .read_to_end(&mut bytes)
                .map_err(|e| Skip::Unreadable(e.to_string()))?;
            if bytes.len() as u64 > MAX_FILE_SIZE {
                return Err(Skip::Unreadable(
                    "the file grew beyond the size limit while being read".into(),
                ));
            }
            Ok(Mapped::Read(bytes))
        }
    }
}

// --- reading ------------------------------------------------------------------------------------

/// Where a record came from.
#[derive(Clone, Copy)]
enum Origin {
    /// A row of the `Jobs` or `Files` table, on this leaf page.
    Current { page: u32 },
    /// Found in the file's bytes at this offset.
    Carved { offset: usize, page_size: u32 },
}

impl Origin {
    fn record(self) -> &'static str {
        match self {
            Origin::Current { .. } => "Current",
            Origin::Carved { .. } => "Carved",
        }
    }

    /// The database page: a leaf page number, or the page a carved record starts in (page 1
    /// follows the header and its shadow copy).
    fn page(self) -> Option<u64> {
        match self {
            Origin::Current { page } => Some(u64::from(page)),
            Origin::Carved { offset, page_size } => (offset as u64 / u64::from(page_size.max(1)))
                .checked_sub(1)
                .filter(|page| *page > 0),
        }
    }

    fn offset(self) -> Option<usize> {
        match self {
            Origin::Current { .. } => None,
            Origin::Carved { offset, .. } => Some(offset),
        }
    }
}

/// A job read from a row or carved, or a `Jobs` row whose `Blob` holds no readable job.
struct JobEntry {
    job: Option<Job>,
    /// The row's `Id`: the job GUID the database keys it by.
    row_id: Option<[u8; 16]>,
    origin: Origin,
    problems: Vec<String>,
}

/// A file read from a row or carved.
struct FileEntry {
    file: Option<FileRecord>,
    id: Option<[u8; 16]>,
    origin: Origin,
    problems: Vec<String>,
}

/// One output record: a job with one of its files, a job without files, or a file no job lists.
struct Row<'a> {
    job: Option<&'a JobEntry>,
    file: Option<&'a FileEntry>,
    /// The file's position in the job's list (from 1) and its GUID.
    file_index: Option<usize>,
    file_id: Option<[u8; 16]>,
    source: &'a str,
    /// Problems of joining the job and the file.
    link_problems: Vec<String>,
}

/// What one database held.
#[derive(Default)]
struct Parsed {
    jobs: Vec<JobEntry>,
    files: Vec<FileEntry>,
    dirty: bool,
    replay: Option<ese_replay::Replay>,
    problems: Vec<String>,
}

/// A row of the `Jobs` or `Files` table: its `Id`, its `Blob` and its leaf page.
type TableRow = (Option<[u8; 16]>, Option<Vec<u8>>, u32);

/// The rows of `table`, with the problems met.
fn table_rows(
    db: &ese::Database<'_>,
    table: &str,
    problems: &mut Vec<String>,
) -> Result<Vec<TableRow>, Skip> {
    let schema = db
        .table(table)
        .ok_or_else(|| Skip::NotBits("no Jobs and Files tables: not a BITS queue".into()))?;
    let (Some(id), Some(blob)) = (schema.column_index("Id"), schema.column_index("Blob")) else {
        return Err(Skip::NotBits(format!(
            "the {table} table has no Id and Blob columns: not a BITS queue"
        )));
    };
    let mut rows = db
        .rows(&schema.name)
        .map_err(|e| Skip::Unreadable(format!("{table}: {e:?}")))?
        .long_value_limit(ROW_LONG_VALUE_LIMIT);
    let mut out = Vec::new();
    for row in &mut rows {
        let id = match row.values.get(id) {
            Some(Value::Guid(raw)) => Some(*raw),
            _ => None,
        };
        let blob = match row.values.get(blob) {
            Some(Value::Binary(bytes)) => Some(bytes.clone()),
            _ => None,
        };
        out.push((id, blob, row.page));
    }
    problems.extend(rows.problems().iter().map(|p| format!("{table}: {p}")));
    Ok(out)
}

/// Read one database: its current jobs and files, then the records carved from its bytes.
fn parse(source: &Source, replay: bool) -> Result<Parsed, Skip> {
    let mapped = open(&source.path)?;
    let data = mapped.bytes();
    if data.len() < 8 || data[4..8] != ESE_SIGNATURE {
        return Err(Skip::NotBits(
            "not an ESE database (no ESE signature at offset 4)".into(),
        ));
    }
    // A dirty database is read with its transaction logs replayed in memory.
    let opened = ese_replay::open(data, &source.path, replay)
        .map_err(|e| Skip::NotBits(format!("{e:?}")))?;
    let db = opened.db;
    let page_size = db.header.page_size;
    let mut parsed = Parsed {
        dirty: db.dirty(),
        replay: Some(opened.replay),
        problems: db.problems.clone(),
        ..Parsed::default()
    };
    let job_rows = table_rows(&db, "Jobs", &mut parsed.problems)?;
    let file_rows = table_rows(&db, "Files", &mut parsed.problems)?;

    // Current records, and the bytes of each, to leave their copies out of the carving.
    let mut current: HashSet<Vec<u8>> = HashSet::new();
    for (id, blob, page) in job_rows {
        let origin = Origin::Current { page };
        let mut problems = Vec::new();
        let job = match &blob {
            None => {
                problems.push("the row's Blob could not be read".into());
                None
            }
            Some(bytes) => match format::job(bytes) {
                None => {
                    problems.push("the row's Blob does not hold a job record".into());
                    None
                }
                Some(job) => {
                    if job.complete && job.length != bytes.len() {
                        problems.push(format!(
                            "{} bytes after the end of the job record",
                            bytes.len() - job.length
                        ));
                    }
                    if id.is_some_and(|id| id != job.id) {
                        problems.push(format!(
                            "the row's Id is {}, the record's job GUID {}",
                            id.map(|id| guid_text(&id)).unwrap_or_default(),
                            guid_text(&job.id)
                        ));
                    }
                    current.insert(bytes[..job.length].to_vec());
                    Some(job)
                }
            },
        };
        parsed.jobs.push(JobEntry {
            job,
            row_id: id,
            origin,
            problems,
        });
    }
    for (id, blob, page) in file_rows {
        let origin = Origin::Current { page };
        let mut problems = Vec::new();
        let file = match &blob {
            None => {
                problems.push("the row's Blob could not be read".into());
                None
            }
            Some(bytes) => match format::file(bytes) {
                None => {
                    problems.push("the row's Blob does not hold a file record".into());
                    None
                }
                Some(file) => {
                    if file.complete && file.length != bytes.len() {
                        problems.push(format!(
                            "{} bytes after the end of the file record",
                            bytes.len() - file.length
                        ));
                    }
                    current.insert(bytes[..file.length].to_vec());
                    Some(file)
                }
            },
        };
        parsed.files.push(FileEntry {
            file,
            id,
            origin,
            problems,
        });
    }

    // Carved records: each distinct one once, copies of the current records left out.
    let mut seen: HashSet<&[u8]> = HashSet::new();
    let mut carved = 0usize;
    let mut dropped = 0usize;
    let mut keep = |offset: usize, length: usize| {
        let bytes = &data[offset..offset + length];
        if current.contains(bytes) || seen.contains(bytes) {
            return false;
        }
        if carved >= MAX_CARVED {
            dropped += 1;
            return false;
        }
        seen.insert(bytes);
        carved += 1;
        true
    };
    for Found { offset, record } in format::carve_jobs(data) {
        if keep(offset, record.length) {
            parsed.jobs.push(JobEntry {
                job: Some(record),
                row_id: None,
                origin: Origin::Carved { offset, page_size },
                problems: Vec::new(),
            });
        }
    }
    for (Found { offset, record }, id) in format::carve_files(data) {
        if keep(offset, record.length) {
            parsed.files.push(FileEntry {
                file: Some(record),
                id,
                origin: Origin::Carved { offset, page_size },
                problems: Vec::new(),
            });
        }
    }
    if dropped > 0 {
        parsed.problems.push(format!(
            "{} more carved records were not kept (the limit is {})",
            fmt_num(dropped),
            fmt_num(MAX_CARVED)
        ));
    }
    Ok(parsed)
}

/// The output records of one database: each current job with its files (joined by the file
/// GUIDs it lists), the current files no job lists, each carved job with the file GUIDs it
/// lists, and each carved file.
fn for_each_row<'a>(
    parsed: &'a Parsed,
    source: &'a str,
    mut emit: impl FnMut(Row<'a>) -> Result<(), String>,
) -> Result<(), String> {
    let current_files: HashMap<[u8; 16], &FileEntry> = parsed
        .files
        .iter()
        .filter(|f| matches!(f.origin, Origin::Current { .. }))
        .filter_map(|f| f.id.map(|id| (id, f)))
        .collect();
    let mut listed: HashSet<[u8; 16]> = HashSet::new();
    for entry in &parsed.jobs {
        let is_current = matches!(entry.origin, Origin::Current { .. });
        let ids = entry
            .job
            .as_ref()
            .and_then(|job| job.file_ids.as_deref())
            .unwrap_or_default();
        if ids.is_empty() {
            emit(Row {
                job: Some(entry),
                file: None,
                file_index: None,
                file_id: None,
                source,
                link_problems: Vec::new(),
            })?;
            continue;
        }
        for (index, id) in ids.iter().enumerate() {
            let mut link_problems = Vec::new();
            let file = if is_current {
                listed.insert(*id);
                let file = current_files.get(id).copied();
                if file.is_none() {
                    link_problems.push("the Files table has no row for this file".to_string());
                }
                file
            } else {
                None
            };
            emit(Row {
                job: Some(entry),
                file,
                file_index: Some(index + 1),
                file_id: Some(*id),
                source,
                link_problems,
            })?;
        }
    }
    for entry in &parsed.files {
        let is_current = matches!(entry.origin, Origin::Current { .. });
        if is_current && entry.id.is_some_and(|id| listed.contains(&id)) {
            continue;
        }
        emit(Row {
            job: None,
            file: Some(entry),
            file_index: None,
            file_id: entry.id,
            source,
            link_problems: if is_current {
                vec!["no job in the Jobs table lists this file".into()]
            } else {
                Vec::new()
            },
        })?;
    }
    Ok(())
}

// --- values -------------------------------------------------------------------------------------

fn job_type(value: u32) -> String {
    match value {
        0 => "Download".into(),
        1 => "Upload".into(),
        2 => "UploadReply".into(),
        other => format!("Unknown ({other})"),
    }
}

fn state(value: u32) -> String {
    [
        "Queued",
        "Connecting",
        "Transferring",
        "Suspended",
        "Error",
        "TransientError",
        "Transferred",
        "Acknowledged",
        "Cancelled",
    ]
    .get(value as usize)
    .map_or_else(|| format!("Unknown ({value})"), |s| (*s).to_string())
}

fn priority(value: u32) -> String {
    ["Foreground", "High", "Normal", "Low"]
        .get(value as usize)
        .map_or_else(|| format!("Unknown ({value})"), |s| (*s).to_string())
}

/// The owner's mandatory integrity level, by its RID.
fn integrity(rid: u32) -> String {
    match rid {
        0x0000 => "Untrusted".into(),
        0x1000 => "Low".into(),
        0x2000 => "Medium".into(),
        0x2100 => "MediumPlus".into(),
        0x3000 => "High".into(),
        0x4000 => "System".into(),
        0x5000 => "Protected".into(),
        other => format!("0x{other:X}"),
    }
}

/// Flag names joined with ", "; bits without a name as hexadecimal; `None` for no flags.
fn flags(value: u32, names: &[(u32, &str)]) -> String {
    if value == 0 {
        return "None".into();
    }
    let mut parts: Vec<String> = names
        .iter()
        .filter(|(bit, _)| value & bit != 0)
        .map(|(_, name)| (*name).to_string())
        .collect();
    let rest = names.iter().fold(value, |v, (bit, _)| v & !bit);
    if rest != 0 {
        parts.push(format!("0x{rest:X}"));
    }
    parts.join(", ")
}

const NOTIFY_FLAGS: &[(u32, &str)] = &[
    (0x1, "JobTransferred"),
    (0x2, "JobError"),
    (0x4, "Disable"),
    (0x8, "JobModification"),
    (0x10, "FileTransferred"),
    (0x20, "FileRangesTransferred"),
];
const ACL_FLAGS: &[(u32, &str)] = &[(0x1, "Owner"), (0x2, "Group"), (0x4, "Dacl"), (0x8, "Sacl")];

fn proxy_usage(value: u32) -> String {
    ["Preconfig", "NoProxy", "Override", "AutoDetect"]
        .get(value as usize)
        .map_or_else(|| format!("Unknown ({value})"), |s| (*s).to_string())
}

/// `BG_ERROR_CONTEXT`.
fn error_context(value: u32) -> String {
    [
        "None",
        "Unknown",
        "GeneralQueueManager",
        "QueueManagerNotification",
        "LocalFile",
        "RemoteFile",
        "GeneralTransport",
        "RemoteApplication",
        "ServerCertificateCallback",
    ]
    .get(value as usize)
    .map_or_else(|| format!("Unknown ({value})"), |s| (*s).to_string())
}

fn time(ft: Option<u64>) -> Json {
    ft.map(crate::lnk::filetime)
        .filter(|t| !t.is_empty())
        .map_or(Json::Null, Json::String)
}

/// A string, `null` when absent or empty (BITS stores an unset string either way).
fn text(value: Option<&str>) -> Json {
    value
        .filter(|v| !v.is_empty())
        .map_or(Json::Null, |v| json!(v))
}

/// The output columns, in order.
const CSV_HEADER: &[&str] = &[
    "CreationTime",
    "ModificationTime",
    "TransferCompletionTime",
    "JobName",
    "Description",
    "JobID",
    "JobType",
    "State",
    "Priority",
    "OwnerSID",
    "User",
    "OwnerIntegrity",
    "OwnerElevated",
    "CreatorProgram",
    "NotifyCommandLine",
    "NotifyProgram",
    "NotifyParameters",
    "NotifyFlags",
    "FileCount",
    "FileIndex",
    "FileID",
    "RemoteName",
    "LocalName",
    "TempName",
    "BytesTotal",
    "BytesTransferred",
    "Ranges",
    "SourceFileTime",
    "VolumePath",
    "ReplyFile",
    "HttpMethod",
    "ProxyUsage",
    "ProxyList",
    "ProxyBypassList",
    "CustomHeaders",
    "ACL-Flags",
    "ErrorCode",
    "ErrorContext",
    "TransientErrorCount",
    "RetryDelay",
    "NoProgressTimeout",
    "MaxDownloadTime",
    "TransferPolicy",
    "Record",
    "Page",
    "Offset",
    "SourceFile",
    "Problems",
];

impl Row<'_> {
    /// The values in [`CSV_HEADER`] order: `null` for an empty value, numbers and booleans
    /// typed, lists as arrays.
    fn values(&self) -> Vec<Json> {
        let entry = self.job;
        let job = entry.and_then(|e| e.job.as_ref());
        let file = self.file.and_then(|f| f.file.as_ref());
        let number = |n: Option<u32>| n.map_or(Json::Null, |n| json!(n));
        let job_id = job.map(|j| j.id).or_else(|| entry.and_then(|e| e.row_id));
        let owner = job.and_then(|j| j.owner_sid.as_deref());
        let command = job.and_then(|j| match (&j.notify_program, &j.notify_parameters) {
            (None, None) => None,
            (program, parameters) => Some(notify_command_line(
                program.as_deref().unwrap_or_default(),
                parameters.as_deref().unwrap_or_default(),
            ))
            .filter(|c| !c.is_empty()),
        });
        let total = file.and_then(|f| f.bytes_total);
        let transferred = file.and_then(|f| f.bytes_transferred);
        let ranges = file.and_then(|f| f.ranges.as_ref()).map(|ranges| {
            Json::Array(
                ranges
                    .iter()
                    .map(|(offset, length)| {
                        if *length < 0 {
                            json!(format!("{offset}:eof"))
                        } else {
                            json!(format!("{offset}:{length}"))
                        }
                    })
                    .collect(),
            )
        });
        // The job's origin, or the file's for a file without a job.
        let origin = entry.map(|e| e.origin).or(self.file.map(|f| f.origin));
        let mut problems: Vec<String> = Vec::new();
        if let Some(entry) = entry {
            problems.extend(entry.problems.iter().cloned());
            if let Some(job) = job {
                problems.extend(job.problems.iter().map(|p| format!("job record: {p}")));
            }
        }
        if let Some(f) = self.file {
            problems.extend(f.problems.iter().cloned());
            if let Some(file) = file {
                problems.extend(file.problems.iter().map(|p| format!("file record: {p}")));
            }
        }
        problems.extend(self.link_problems.iter().cloned());
        vec![
            time(job.and_then(|j| j.created)),
            time(job.and_then(|j| j.modified)),
            time(job.and_then(|j| j.completed)),
            text(job.and_then(|j| j.name.as_deref())),
            text(job.and_then(|j| j.description.as_deref())),
            job_id.map_or(Json::Null, |id| json!(guid_text(&id))),
            job.map_or(Json::Null, |j| json!(job_type(j.job_type))),
            job.map_or(Json::Null, |j| json!(state(j.state))),
            job.map_or(Json::Null, |j| json!(priority(j.priority))),
            text(owner),
            text(owner.and_then(crate::security_descriptor::well_known_name)),
            job.and_then(|j| j.owner_integrity)
                .map_or(Json::Null, |rid| json!(integrity(rid))),
            job.and_then(|j| j.owner_elevated)
                .map_or(Json::Null, |b| json!(b)),
            text(job.and_then(|j| j.creator.as_deref())),
            text(command.as_deref()),
            text(job.and_then(|j| j.notify_program.as_deref())),
            text(job.and_then(|j| j.notify_parameters.as_deref())),
            job.and_then(|j| j.notify_flags)
                .map_or(Json::Null, |f| json!(flags(f, NOTIFY_FLAGS))),
            job.and_then(|j| j.file_ids.as_ref())
                .map_or(Json::Null, |ids| json!(ids.len())),
            self.file_index.map_or(Json::Null, |i| json!(i)),
            self.file_id.map_or(Json::Null, |id| json!(guid_text(&id))),
            text(file.and_then(|f| f.remote_name.as_deref())),
            text(file.and_then(|f| f.local_name.as_deref())),
            text(file.and_then(|f| f.temp_name.as_deref())),
            total.filter(|t| *t >= 0).map_or(Json::Null, |t| json!(t)),
            transferred.map_or(Json::Null, |t| json!(t)),
            ranges.unwrap_or(Json::Null),
            time(file.and_then(|f| f.source_time)),
            text(file.and_then(|f| f.volume_path.as_deref())),
            text(job.and_then(|j| j.reply_file.as_deref())),
            text(job.and_then(|j| j.http_method.as_deref())),
            job.and_then(|j| j.proxy_usage)
                .map_or(Json::Null, |u| json!(proxy_usage(u))),
            text(job.and_then(|j| j.proxy_list.as_deref())),
            text(job.and_then(|j| j.proxy_bypass.as_deref())),
            job.and_then(|j| j.custom_headers)
                .map_or(Json::Null, |b| json!(b)),
            job.and_then(|j| j.acl_flags)
                .map_or(Json::Null, |f| json!(flags(f, ACL_FLAGS))),
            job.and_then(|j| j.error)
                .map_or(Json::Null, |(code, _)| json!(format!("0x{code:08X}"))),
            job.and_then(|j| j.error)
                .map_or(Json::Null, |(_, context)| json!(error_context(context))),
            number(job.and_then(|j| j.transient_errors)),
            number(job.and_then(|j| j.retry_delay)),
            number(job.and_then(|j| j.no_progress_timeout)),
            number(job.and_then(|j| j.max_download_time)),
            job.and_then(|j| j.transfer_policy)
                .map_or(Json::Null, |p| json!(format!("0x{p:08X}"))),
            origin.map_or(Json::Null, |o| json!(o.record())),
            origin
                .and_then(Origin::page)
                .map_or(Json::Null, |p| json!(p)),
            origin
                .and_then(Origin::offset)
                .map_or(Json::Null, |o| json!(o)),
            json!(self.source),
            if problems.is_empty() {
                Json::Null
            } else {
                json!(problems.join("; "))
            },
        ]
    }

    fn cells(&self) -> Vec<String> {
        self.values()
            .into_iter()
            .map(|value| match value {
                Json::Null => String::new(),
                Json::String(s) => s,
                Json::Array(items) => items
                    .iter()
                    .map(|item| {
                        item.as_str()
                            .map_or_else(|| item.to_string(), str::to_string)
                    })
                    .collect::<Vec<_>>()
                    .join("; "),
                other => other.to_string(),
            })
            .collect()
    }

    fn json(&self) -> Json {
        let mut object = Map::new();
        for (name, value) in CSV_HEADER.iter().zip(self.values()) {
            object.insert((*name).to_string(), value);
        }
        Json::Object(object)
    }
}

// --- output -------------------------------------------------------------------------------------

enum Records {
    Csv(Box<csv::Writer<Box<dyn Write>>>),
    /// Pretty JSON objects when `true`, else one object per line.
    Json(Box<dyn Write>, bool),
}

impl Records {
    /// A CSV gets its header now, so that it has one also without records.
    fn new(out: Box<dyn Write>, output_type: BitsOutputType) -> io::Result<Self> {
        Ok(match output_type {
            BitsOutputType::Csv => {
                let mut csv = csv::Writer::from_writer(out);
                csv.write_record(crate::output_schema::labels(CSV_HEADER.iter().copied())?)?;
                Records::Csv(Box::new(csv))
            }
            BitsOutputType::Json => Records::Json(out, true),
            BitsOutputType::Jsonl => Records::Json(out, false),
        })
    }

    fn write(&mut self, row: &Row<'_>) -> io::Result<()> {
        match self {
            Records::Csv(csv) => csv.write_record(row.cells()).map_err(io::Error::other),
            Records::Json(out, pretty) => {
                crate::output_schema::write_json(&mut *out, &row.json(), *pretty)?;
                out.write_all(b"\n")
            }
        }
    }

    fn finish(self) -> io::Result<()> {
        match self {
            Records::Csv(mut csv) => csv.flush(),
            Records::Json(mut out, _) => out.flush(),
        }
    }
}

// --- command ------------------------------------------------------------------------------------

/// Counts for the summary.
#[derive(Default)]
struct Stats {
    databases: usize,
    not_bits: usize,
    unreadable: usize,
    legacy: usize,
    dirty: usize,
    replays: ese_replay::Counts,
    current_jobs: usize,
    carved_jobs: usize,
    current_files: usize,
    carved_files: usize,
    records: usize,
    states: BTreeMap<String, usize>,
    owners: BTreeMap<String, usize>,
    /// Keep the first examples in input order without scanning the whole list per job.
    seen_commands: HashSet<([u8; 16], String)>,
    /// (job GUID, job name, record, command line), each once.
    commands: Vec<(String, String, &'static str, String)>,
    problems: usize,
}

impl Stats {
    fn count(&mut self, parsed: &Parsed) {
        for entry in &parsed.jobs {
            let current = matches!(entry.origin, Origin::Current { .. });
            if current {
                self.current_jobs += 1;
            } else {
                self.carved_jobs += 1;
            }
            let Some(job) = &entry.job else { continue };
            if current {
                *self.states.entry(state(job.state)).or_default() += 1;
                let owner = job.owner_sid.clone().unwrap_or_default();
                let owner = crate::security_descriptor::well_known_name(&owner)
                    .map_or(owner, str::to_string);
                *self.owners.entry(owner).or_default() += 1;
            }
            if job.notify_program.is_some() || job.notify_parameters.is_some() {
                let command = notify_command_line(
                    job.notify_program.as_deref().unwrap_or_default(),
                    job.notify_parameters.as_deref().unwrap_or_default(),
                );
                if !command.is_empty()
                    && self.seen_commands.insert((job.id, command.clone()))
                    && self.commands.len() < MAX_PRINTED
                {
                    self.commands.push((
                        guid_text(&job.id),
                        job.name.clone().unwrap_or_default(),
                        entry.origin.record(),
                        command,
                    ));
                }
            }
        }
        for entry in &parsed.files {
            if matches!(entry.origin, Origin::Current { .. }) {
                self.current_files += 1;
            } else {
                self.carved_files += 1;
            }
        }
    }
}

/// Run the command; returns the exit status.
pub fn run(opts: &BitsOptions) -> i32 {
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
    let mut legacy = Vec::new();
    let sources = match (&opts.filepath, &opts.directory) {
        (Some(f), _) => {
            if !f.is_file() {
                report_error(None, &format!("The file does not exist: {}", f.display()));
                return 1;
            }
            vec![Source::given(f.clone())]
        }
        (None, Some(d)) => {
            if !d.is_dir() {
                report_error(
                    None,
                    &format!("The directory does not exist: {}", d.display()),
                );
                return 1;
            }
            let (mut found, old): (Vec<Source>, Vec<Source>) =
                util::find_files(d, |name| is_database_name(name) || is_legacy_name(name))
                    .into_iter()
                    .map(|path| Source::under(d, path))
                    .partition(|s| {
                        s.path
                            .file_name()
                            .is_some_and(|n| n.eq_ignore_ascii_case("qmgr.db"))
                    });
            found.sort_by(|a, b| a.shown.cmp(&b.shown));
            legacy = old;
            legacy.sort_by(|a, b| a.shown.cmp(&b.shown));
            if found.is_empty() {
                for old in &legacy {
                    report_error(None, &legacy_note(&old.shown));
                }
                report_error(
                    None,
                    &format!("No BITS databases (qmgr.db) were found in {}", d.display()),
                );
                return 1;
            }
            found
        }
        (None, None) => unreachable!("clap requires -f or -d"),
    };
    // Wait for a readable record. A bad queue must not
    // truncate a previous export when -C is set.
    let start_output = || -> Result<Option<Records>, String> {
        crate::registry::sink(opts.output.as_ref(), opts.clobber, data_on_stdout, || {
            sources
                .iter()
                .flat_map(|source| {
                    // The transaction logs beside the database are inputs too.
                    std::iter::once(source.path.clone()).chain(ese_replay::log_files(&source.path))
                })
                .chain(legacy.iter().map(|s| s.path.clone()))
                .collect()
        })?
        .map(|sink| Records::new(sink, opts.output_type()))
        .transpose()
        .map_err(|e| format!("Could not write the records: {e}"))
    };
    let mut records = None;
    if !data_on_stdout {
        let total: u64 = sources
            .iter()
            .map(|source| source.path.metadata().map_or(0, |m| m.len()))
            .sum();
        p_label(no_color, "BITS databases: ", &fmt_num(sources.len()));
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
        progress::progress_bar(sources.len(), no_color)
    });

    // --- read and write ---------------------------------------------------------------------
    let mut stats = Stats {
        legacy: legacy.len(),
        ..Stats::default()
    };
    let mut printed = 0usize;
    let report = |bar: Option<&ProgressBar>, printed: &mut usize, message: &str| {
        *printed += 1;
        if *printed <= MAX_PRINTED_ERRORS {
            report_error(bar, message);
        }
    };
    for old in &legacy {
        report(bar.as_ref(), &mut printed, &legacy_note(&old.shown));
    }
    for source in &sources {
        if let Some(b) = &bar {
            b.set_message(progress::message(&source.path));
        }
        match parse(source, !opts.no_log_replay) {
            Ok(parsed) => {
                stats.databases += 1;
                if let Some(replay) = &parsed.replay {
                    if let Some(note) = replay.note(&source.shown) {
                        if data_on_stdout {
                            eprintln!("{note}");
                        } else {
                            progress::suspended(bar.as_ref(), || p(None, &note, true));
                        }
                    }
                    replay.emit(&source.shown);
                    stats.replays.add(replay);
                }
                if parsed.dirty {
                    stats.dirty += 1;
                }
                stats.count(&parsed);
                stats.problems += parsed.problems.len();
                for problem in &parsed.problems {
                    report(
                        bar.as_ref(),
                        &mut printed,
                        &format!("{}: {problem}", source.shown),
                    );
                }
                let result = for_each_row(&parsed, &source.shown, |row| {
                    if stats.records == 0 {
                        records = start_output()?;
                    }
                    stats.records += 1;
                    if let Some(records) = &mut records {
                        records
                            .write(&row)
                            .map_err(|e| format!("Could not write the records: {e}"))?;
                    }
                    Ok(())
                });
                if let Err(e) = result {
                    if let Some(b) = &bar {
                        b.abandon();
                    }
                    report_error(None, &e);
                    return 1;
                }
            }
            Err(Skip::NotBits(why)) => {
                stats.not_bits += 1;
                report(
                    bar.as_ref(),
                    &mut printed,
                    &format!("Not read as a BITS database: {}: {why}", source.shown),
                );
            }
            Err(Skip::Unreadable(why)) => {
                stats.unreadable += 1;
                report(
                    bar.as_ref(),
                    &mut printed,
                    &format!("Could not read {}: {why}", source.shown),
                );
            }
        }
        if let Some(b) = &bar {
            b.inc(1);
        }
    }
    if printed > MAX_PRINTED_ERRORS {
        report_error(
            bar.as_ref(),
            &format!(
                "{} more messages were not printed",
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

fn legacy_note(shown: &str) -> String {
    format!(
        "Not read: {shown}: the BITS queue file of Windows Vista to Windows 8.1, a format this command does not read"
    )
}

fn print_summary(stats: &Stats, no_color: bool) {
    p(None, "", true);
    p_label(no_color, "Databases read: ", &fmt_num(stats.databases));
    if stats.not_bits > 0 {
        p_label(no_color, "Not BITS databases: ", &fmt_num(stats.not_bits));
    }
    if stats.unreadable > 0 {
        p_label(no_color, "Could not read: ", &fmt_num(stats.unreadable));
    }
    if stats.legacy > 0 {
        p_label(
            no_color,
            "Not read (qmgr0.dat, qmgr1.dat of Windows Vista to 8.1): ",
            &fmt_num(stats.legacy),
        );
    }
    stats.replays.print(no_color);
    if stats.dirty > 0 {
        p_label(
            no_color,
            "Dirty shutdown (transaction logs not replayed): ",
            &fmt_num(stats.dirty),
        );
    }
    p_label(
        no_color,
        "Jobs: ",
        &format!(
            "{} current, {} carved",
            fmt_num(stats.current_jobs),
            fmt_num(stats.carved_jobs)
        ),
    );
    p_label(
        no_color,
        "Files: ",
        &format!(
            "{} current, {} carved",
            fmt_num(stats.current_files),
            fmt_num(stats.carved_files)
        ),
    );
    p_label(no_color, "Records: ", &fmt_num(stats.records));
    let list = |counts: &BTreeMap<String, usize>| {
        let mut counts: Vec<_> = counts.iter().collect();
        counts.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        counts
            .iter()
            .map(|(name, n)| format!("{name} {}", fmt_num(**n)))
            .collect::<Vec<_>>()
            .join(", ")
    };
    if !stats.states.is_empty() {
        p_label(no_color, "Current job states: ", &list(&stats.states));
    }
    if !stats.owners.is_empty() {
        p_label(no_color, "Current job owners: ", &list(&stats.owners));
    }
    if stats.problems > 0 {
        p_label(no_color, "Database problems: ", &fmt_num(stats.problems));
    }
    if !stats.commands.is_empty() {
        p(None, "", true);
        p(
            JunteiColor::Orange.rdg(no_color),
            "Notification command lines (BITS runs them when a job completes or fails):",
            true,
        );
        for (id, name, record, command) in &stats.commands {
            p(None, &format!("  {id} {name} ({record}): {command}"), true);
        }
        if stats.seen_commands.len() > MAX_PRINTED {
            p(
                None,
                &format!(
                    "  … and {} more",
                    fmt_num(stats.seen_commands.len() - MAX_PRINTED)
                ),
                true,
            );
        }
    }
    p(None, "", true);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guids_are_written_as_bits_shows_them() {
        assert_eq!(
            guid_text(&format::JOB_CLASS),
            "{E10956A1-AF43-42C9-92E6-6F9856EBA7F6}"
        );
    }

    #[test]
    fn notification_program_matching_respects_quotes_and_token_boundaries() {
        let path = r"C:\Program Files\Tools\notify.exe";
        let quoted = r#""C:\Program Files\Tools\notify.exe" --done"#;
        assert_eq!(notify_command_line(path, quoted), quoted);
        assert_eq!(
            notify_command_line("foo.exe", "foo.exe.bak /v"),
            "foo.exe foo.exe.bak /v"
        );
        assert_eq!(notify_command_line("foo.exe", "FOO.exe\t/v"), "FOO.exe\t/v");
    }

    #[test]
    fn notification_command_lines_put_the_program_first_once() {
        let cmd = r"C:\Windows\System32\cmd.exe";
        assert_eq!(
            notify_command_line(cmd, r"C:\Windows\System32\cmd.exe /c echo x"),
            r"C:\Windows\System32\cmd.exe /c echo x"
        );
        assert_eq!(
            notify_command_line(cmd, "/c echo x"),
            format!("{cmd} /c echo x")
        );
        assert_eq!(notify_command_line(cmd, ""), cmd);
        assert_eq!(notify_command_line("", "x.exe -a"), "x.exe -a");
    }

    #[test]
    fn names_of_the_queue_files() {
        assert!(is_database_name("qmgr.db"));
        assert!(is_database_name("QMGR.DB"));
        assert!(!is_database_name("qmgr.jfm"));
        assert!(is_legacy_name("qmgr0.dat") && is_legacy_name("QMGR1.DAT"));
        assert!(!is_legacy_name("qmgr2.dat"));
    }

    #[test]
    fn flag_names_keep_unknown_bits() {
        assert_eq!(flags(3, NOTIFY_FLAGS), "JobTransferred, JobError");
        assert_eq!(flags(0, ACL_FLAGS), "None");
        assert_eq!(flags(0x41, ACL_FLAGS), "Owner, 0x40");
    }

    #[test]
    fn carved_records_name_their_page() {
        let origin = Origin::Carved {
            offset: 3 * 16384 + 100,
            page_size: 16384,
        };
        assert_eq!(origin.page(), Some(2));
        let header = Origin::Carved {
            offset: 100,
            page_size: 16384,
        };
        assert_eq!(header.page(), None);
    }

    #[test]
    fn a_job_row_lists_its_files_and_unlisted_files_get_their_own_row() {
        let raw = format::tests::job_bytes("job", &[[1; 16], [2; 16]], false);
        let job = format::job(&raw).unwrap();
        let parsed = Parsed {
            jobs: vec![JobEntry {
                job: Some(job),
                row_id: Some([0x11; 16]),
                origin: Origin::Current { page: 5 },
                problems: Vec::new(),
            }],
            files: vec![
                FileEntry {
                    file: Some(FileRecord::default()),
                    id: Some([1; 16]),
                    origin: Origin::Current { page: 6 },
                    problems: Vec::new(),
                },
                FileEntry {
                    file: Some(FileRecord::default()),
                    id: Some([3; 16]),
                    origin: Origin::Current { page: 6 },
                    problems: Vec::new(),
                },
            ],
            ..Parsed::default()
        };
        let mut rows = Vec::new();
        for_each_row(&parsed, "qmgr.db", |row| {
            rows.push(row);
            Ok(())
        })
        .unwrap();
        assert_eq!(rows.len(), 3);
        assert!(rows[0].file.is_some() && rows[0].link_problems.is_empty());
        assert!(rows[1].file.is_none());
        assert_eq!(
            rows[1].link_problems,
            ["the Files table has no row for this file"]
        );
        assert!(rows[2].job.is_none());
        assert_eq!(rows[2].file_id, Some([3; 16]));
        let json = rows[0].json();
        assert_eq!(json["JobName"], "job");
        assert_eq!(json["FileIndex"], 1);
        assert_eq!(json["JobID"], "{11111111-1111-1111-1111-111111111111}");
        assert_eq!(
            json["NotifyCommandLine"],
            r"C:\Windows\System32\cmd.exe /c echo test"
        );
        assert_eq!(json["User"], r"NT AUTHORITY\SYSTEM");
        assert_eq!(json["ErrorCode"], "0x80072EE2");
        assert_eq!(json["Record"], "Current");
        assert_eq!(rows[0].cells().len(), CSV_HEADER.len());
    }
}
