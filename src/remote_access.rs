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

//! `parse-file remote-access`: the text logs remote access tools write on the computer they run
//! on. AnyDesk (`connection_trace.txt`, `file_transfer_trace.txt` and its `*.trace` logs),
//! TeamViewer (`Connections_incoming.txt`, `Connections.txt` and `TeamViewer*_Logfile.log`),
//! Splashtop Streamer (`SPLog.txt` and `FTCLog.txt`), RustDesk (its `log` folder), Atera
//! (`AgentPackage*` logs) and ScreenConnect client settings (`user.config`).
//!
//! One record per event: a connection, a session request, the other side's ID, name or address,
//! an authentication, a file transfer, a session's end. With `--all-lines` every other line of the
//! logs too. Each record keeps its line as written, the time as written and the basis of the
//! UTC time: the tools write UTC (AnyDesk, TeamViewer's connection lists), an offset (RustDesk on
//! each line, TeamViewer in the `Start:` lines of its log) or the computer's local time with no
//! offset (Splashtop). A local time stays without an offset, and Splashtop's `SPLog.txt` writes no
//! year, so its records have no `Time`: nothing is guessed from the file's own times.

use crate::cli::{RemoteAccessOptions, RemoteAccessOutputType};
use crate::color::JunteiColor;
use crate::powershell_history::parts;
use crate::progress;
use crate::util::{self, error_msg, fmt_num, p, p_label};
use chrono::{Duration, FixedOffset, NaiveDate, NaiveDateTime, NaiveTime};
use indicatif::ProgressBar;
use regex::Regex;
use serde_json::{Value as Json, json};
use std::collections::{BTreeMap, HashMap};
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

/// Files that could not be read are printed up to this many; the rest are only counted.
const MAX_PRINTED_ERRORS: usize = 20;
/// Remote IDs, addresses and files listed in the summary.
const MAX_PRINTED_VALUES: usize = 10;
/// Larger files are not read (the tools rotate their logs at a few MiB to tens of MiB).
const MAX_FILE_SIZE: u64 = 512 * 1024 * 1024;

/// The remote access logs this command reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Kind {
    /// AnyDesk's `connection_trace.txt`: one line per connection request.
    AnyDeskConnections,
    /// AnyDesk's `file_transfer_trace.txt`: the start and finish of each file transfer.
    AnyDeskFileTransfers,
    /// AnyDesk's trace logs: `ad.trace`, `ad_svc.trace`, `ad_<name>.trace`, `anydesk.trace`.
    AnyDeskTrace,
    /// TeamViewer's `Connections_incoming.txt`: the incoming connections that ended.
    TeamViewerIncoming,
    /// TeamViewer's `Connections.txt` in a `TeamViewer` folder: the outgoing connections.
    TeamViewerOutgoing,
    /// TeamViewer's `TeamViewer<version>_Logfile.log` (and `_OLD.log`).
    TeamViewerLog,
    /// Splashtop Streamer's `SPLog.txt`.
    SplashtopLog,
    /// Splashtop Streamer's `FTCLog.txt`: file transfers.
    SplashtopFileTransfers,
    /// RustDesk's logs (`*.log` in a `RustDesk` folder).
    RustDeskLog,
    /// The `log.txt` of an Atera agent package (`Packages\AgentPackage<name>\log.txt`), such as
    /// the commands and output of the console's terminal (`AgentPackageRunCommandInteractive`).
    AteraPackageLog,
    /// A ScreenConnect client's `user.config` (in a `ScreenConnect Client (<id>)` folder).
    ScreenConnectConfig,
}

impl Kind {
    fn tool(self) -> &'static str {
        match self {
            Kind::AnyDeskConnections | Kind::AnyDeskFileTransfers | Kind::AnyDeskTrace => "AnyDesk",
            Kind::TeamViewerIncoming | Kind::TeamViewerOutgoing | Kind::TeamViewerLog => {
                "TeamViewer"
            }
            Kind::SplashtopLog | Kind::SplashtopFileTransfers => "Splashtop",
            Kind::RustDeskLog => "RustDesk",
            Kind::AteraPackageLog => "Atera",
            Kind::ScreenConnectConfig => "ScreenConnect",
        }
    }

    /// The `Log` column: which of the tool's logs a record is from.
    fn name(self) -> &'static str {
        match self {
            Kind::AnyDeskConnections => "connection_trace",
            Kind::AnyDeskFileTransfers => "file_transfer_trace",
            Kind::AnyDeskTrace => "trace",
            Kind::TeamViewerIncoming => "Connections_incoming",
            Kind::TeamViewerOutgoing => "Connections",
            Kind::TeamViewerLog => "Logfile",
            Kind::SplashtopLog => "SPLog",
            Kind::SplashtopFileTransfers => "FTCLog",
            Kind::RustDeskLog => "log",
            Kind::AteraPackageLog => "package log",
            Kind::ScreenConnectConfig => "user.config",
        }
    }
}

/// `ad.trace`, `ad_svc.trace`, `ad_<name>.trace`, `anydesk.trace`, `anydesk_ad_<name>.trace`
/// (custom builds on Linux and macOS) and their `.old` copies.
fn is_anydesk_trace(lower: &str) -> bool {
    let name = lower.strip_suffix(".old").unwrap_or(lower);
    matches!(name, "ad.trace" | "anydesk.trace")
        || ((name.starts_with("ad_") || name.starts_with("anydesk_ad_"))
            && name.ends_with(".trace"))
}

/// `TeamViewer15_Logfile.log`, `TeamViewer15_Logfile_OLD.log`, `TeamViewer_Logfile.log`.
fn is_teamviewer_log(lower: &str) -> bool {
    lower
        .strip_prefix("teamviewer")
        .map(|rest| rest.trim_start_matches(|c: char| c.is_ascii_digit()))
        .is_some_and(|rest| rest == "_logfile.log" || rest == "_logfile_old.log")
}

/// Whether `text` starts with `prefix`, ignoring ASCII case. Safe for any text.
fn starts_with_ignore_case(text: &str, prefix: &str) -> bool {
    text.get(..prefix.len())
        .is_some_and(|start| start.eq_ignore_ascii_case(prefix))
}

/// Avoid splitting and allocating every component of unrelated files in disk images.
fn log_extension(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(_, ext)| {
        ["txt", "log", "trace", "old", "config"]
            .iter()
            .any(|e| ext.eq_ignore_ascii_case(e))
    })
}

/// Which remote access log a file is, by its name and, for common names, its folders.
pub(crate) fn log_of(path: &Path) -> Option<Kind> {
    if !log_extension(&path.file_name()?.to_string_lossy()) {
        return None;
    }
    let parts = parts(path);
    let (name, folders) = parts.split_last()?;
    let lower = name.to_ascii_lowercase();
    let in_folder = |want: &str| folders.iter().any(|f| f.eq_ignore_ascii_case(want));
    Some(match lower.as_str() {
        "connection_trace.txt" => Kind::AnyDeskConnections,
        "file_transfer_trace.txt" => Kind::AnyDeskFileTransfers,
        "connections_incoming.txt" => Kind::TeamViewerIncoming,
        "connections.txt" if in_folder("TeamViewer") => Kind::TeamViewerOutgoing,
        _ if is_anydesk_trace(&lower) => Kind::AnyDeskTrace,
        _ if is_teamviewer_log(&lower) => Kind::TeamViewerLog,
        _ if lower.starts_with("splog") && lower.ends_with(".txt") => Kind::SplashtopLog,
        _ if lower.starts_with("ftclog") && lower.ends_with(".txt") => Kind::SplashtopFileTransfers,
        _ if lower.ends_with(".log") && in_folder("RustDesk") => Kind::RustDeskLog,
        "log.txt"
            if folders
                .last()
                .is_some_and(|f| f.len() > 12 && starts_with_ignore_case(f, "AgentPackage")) =>
        {
            Kind::AteraPackageLog
        }
        "user.config"
            if folders
                .iter()
                .any(|f| starts_with_ignore_case(f, "ScreenConnect Client")) =>
        {
            Kind::ScreenConnectConfig
        }
        _ => return None,
    })
}

/// The files `-d`, `auto-parse` and disk-image staging select.
pub(crate) fn is_log_path(path: &Path) -> bool {
    log_of(path).is_some()
}

/// The user whose profile a log is in: the folder above `AppData` (`Users\<name>\AppData`,
/// `ServiceProfiles\LocalService\AppData`, `config\systemprofile\AppData`), or above `.anydesk`.
///
/// The nearest such folder to the file counts: the path can start in another profile, such as
/// the examiner's, where the evidence is stored.
fn profile_user(parts: &[String]) -> Option<String> {
    let (_, folders) = parts.split_last()?;
    let (last, parents) = folders.split_last()?;
    if anydesk_home(last) {
        return parents.last().cloned();
    }
    let at = parents
        .iter()
        .rposition(|p| p.eq_ignore_ascii_case("AppData"))?;
    // A machine-wide log extracted under the examiner's AppData\Local\Temp must not
    // be attributed to the examiner. Respect the evidence's own drive layout.
    if folders[at + 1..].iter().any(|part| {
        [
            "ProgramData",
            "Program Files",
            "Program Files (x86)",
            "Windows",
            "Users",
            "Temp",
        ]
        .iter()
        .any(|name| part.eq_ignore_ascii_case(name))
    }) {
        return None;
    }
    at.checked_sub(1).map(|i| parents[i].clone())
}

fn anydesk_home(folder: &str) -> bool {
    folder.eq_ignore_ascii_case(".anydesk") || starts_with_ignore_case(folder, ".anydesk_ad_")
}

/// Linux and macOS AnyDesk folders: their `connection_trace.txt` and `file_transfer_trace.txt`
/// are written in local time, Windows' in UTC.
/// Only the file's own folder counts (`etc/anydesk`, `.anydesk`, `.anydesk_ad_<name>`), not where
/// the evidence is stored.
fn in_unix_anydesk_folder(parts: &[String]) -> bool {
    let folders = &parts[..parts.len().saturating_sub(1)];
    match folders {
        [.., parent] if anydesk_home(parent) => true,
        [.., grandparent, parent] => {
            grandparent.eq_ignore_ascii_case("etc") && parent.eq_ignore_ascii_case("anydesk")
        }
        _ => false,
    }
}

/// One log file to read.
struct Source {
    path: PathBuf,
    log: Kind,
    /// `SourceFile`: the path below the input directory with `/` between its names, or the name
    /// of a file given with `-f`. Never an absolute path.
    shown: String,
    profile_user: Option<String>,
    /// For AnyDesk's connection and file transfer lists: written in local time, not UTC.
    local_lists: bool,
}

impl Source {
    fn new(path: PathBuf, shown: String, log: Kind) -> Self {
        let absolute = parts(&std::path::absolute(&path).unwrap_or(path.clone()));
        Self {
            profile_user: profile_user(&absolute),
            local_lists: in_unix_anydesk_folder(&absolute),
            path,
            log,
            shown,
        }
    }
}

/// The logs under `dir`, in path order. The folders are looked for in the absolute path, so that
/// `-d` given a `RustDesk` or `TeamViewer` folder finds its logs too.
fn find_logs(dir: &Path) -> Vec<Source> {
    util::find_files(dir, log_extension)
        .into_iter()
        .filter_map(|path| {
            let log = log_of(&std::path::absolute(&path).unwrap_or(path.clone()))?;
            let shown = parts(path.strip_prefix(dir).unwrap_or(&path)).join("/");
            Some(Source::new(path, shown, log))
        })
        .collect()
}

// --- text ----------------------------------------------------------------------------------

/// The text of a log and the problem its decoding had. UTF-16 with or without a byte order mark
/// (AnyDesk writes its lists on Windows in UTF-16LE without one), otherwise UTF-8.
fn decode(data: &[u8]) -> (String, Option<String>) {
    if let Some(rest) = data.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        return utf8(rest);
    }
    if let Some(rest) = data.strip_prefix(&[0xFF, 0xFE]) {
        return utf16(rest, true);
    }
    if let Some(rest) = data.strip_prefix(&[0xFE, 0xFF]) {
        return utf16(rest, false);
    }
    if looks_utf16le(data) {
        return utf16(data, true);
    }
    utf8(data)
}

/// Detect the ASCII prefix (or a date) in a BOM-less UTF-16LE log. Non-Latin
/// names in the rest of the line need not have zero high bytes.
fn looks_utf16le(data: &[u8]) -> bool {
    let mut run = 0;
    for &[byte, high] in data[..data.len().min(512)].as_chunks::<2>().0 {
        if high == 0 && (byte.is_ascii_graphic() || byte.is_ascii_whitespace()) {
            run += 1;
            if run == 8 {
                return true;
            }
        } else {
            run = 0;
        }
    }
    false
}

fn utf8(data: &[u8]) -> (String, Option<String>) {
    match std::str::from_utf8(data) {
        Ok(text) => (text.to_owned(), None),
        Err(_) => (
            String::from_utf8_lossy(data).into_owned(),
            Some("The file is not valid UTF-8; its invalid bytes are shown as U+FFFD".into()),
        ),
    }
}

fn utf16(data: &[u8], little: bool) -> (String, Option<String>) {
    let units: Vec<u16> = data
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| {
            if little {
                u16::from_le_bytes([c[0], c[1]])
            } else {
                u16::from_be_bytes([c[0], c[1]])
            }
        })
        .collect();
    let mut problem = (data.len() % 2 == 1)
        .then(|| "The file ends in the middle of a UTF-16 character".to_owned());
    let text = match String::from_utf16(&units) {
        Ok(text) => text,
        Err(_) => {
            problem = Some(
                "The file is not valid UTF-16; its invalid characters are shown as U+FFFD".into(),
            );
            String::from_utf16_lossy(&units)
        }
    };
    (text, problem)
}

// --- times ---------------------------------------------------------------------------------

/// How a record's `Time` was made from the time written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Zone {
    /// The tool writes UTC.
    Utc,
    /// The log writes this offset from UTC (seconds east).
    Offset(i32),
    /// The computer's local time, with no offset written: `Time` has no offset either.
    Local,
    /// No date is written in full (Splashtop's `SPLog.txt` writes no year): no `Time`.
    NoYear,
}

impl Zone {
    fn label(self) -> String {
        match self {
            Zone::Utc => "UTC".into(),
            Zone::Offset(seconds) => {
                let sign = if seconds < 0 { '-' } else { '+' };
                let minutes = seconds.unsigned_abs() / 60;
                format!("{sign}{:02}:{:02}", minutes / 60, minutes % 60)
            }
            Zone::Local => "Local".into(),
            Zone::NoYear => "Local (no year)".into(),
        }
    }
}

/// A date and time as written, to the precision written.
struct Written {
    at: NaiveDateTime,
    /// The fractional second digits written, without the dot.
    fraction: String,
}

impl Written {
    /// `date` as `%Y-%m-%d` and `time` as `HH:MM`, `HH:MM:SS` or `HH:MM:SS.fff…`.
    fn new(date: NaiveDate, time: &str) -> Option<Self> {
        let (clock, fraction) = time.split_once('.').unwrap_or((time, ""));
        if !fraction.bytes().all(|b| b.is_ascii_digit()) || fraction.len() > 9 {
            return None;
        }
        let clock = NaiveTime::parse_from_str(clock, "%H:%M:%S")
            .or_else(|_| NaiveTime::parse_from_str(clock, "%H:%M"))
            .ok()?;
        Some(Self {
            at: date.and_time(clock),
            fraction: fraction.to_owned(),
        })
    }

    /// The `Time` column: RFC 3339 UTC with the precision written, or a local time without an
    /// offset (`YYYY-MM-DD HH:MM:SS`), as `super-timeline --assume-offset` reads it.
    fn time(&self, zone: Zone) -> String {
        let dot = if self.fraction.is_empty() { "" } else { "." };
        match zone {
            Zone::Utc => format!(
                "{}{dot}{}Z",
                self.at.format("%Y-%m-%dT%H:%M:%S"),
                self.fraction
            ),
            Zone::Offset(seconds) => {
                let utc = self.at - Duration::seconds(i64::from(seconds));
                format!("{}{dot}{}Z", utc.format("%Y-%m-%dT%H:%M:%S"), self.fraction)
            }
            Zone::Local => format!(
                "{}{dot}{}",
                self.at.format("%Y-%m-%d %H:%M:%S"),
                self.fraction
            ),
            Zone::NoYear => String::new(),
        }
    }
}

/// `+09:00`, `-08:00`, `UTC+9:30`, `UTC-8:00`, `UTC` as seconds east of UTC.
fn parse_offset(text: &str) -> Option<i32> {
    let text = text.trim();
    let rest = text.strip_prefix("UTC").unwrap_or(text);
    if text == "UTC" {
        return Some(0);
    }
    let sign = match rest.as_bytes().first()? {
        b'+' => 1,
        b'-' => -1,
        _ => return None,
    };
    let (hours, minutes) = rest[1..].split_once(':').unwrap_or((&rest[1..], "0"));
    if hours.len() > 2
        || minutes.len() > 2
        || !hours
            .bytes()
            .chain(minutes.bytes())
            .all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let hours: i32 = hours.parse().ok()?;
    let minutes: i32 = minutes.parse().ok()?;
    if hours > 23 || minutes > 59 {
        return None;
    }
    FixedOffset::east_opt(sign * (hours * 3600 + minutes * 60)).map(|o| o.local_minus_utc())
}

// --- records -------------------------------------------------------------------------------

/// One record: an event a log line writes, or with `--all-lines` any other line.
#[derive(Default, Clone, Debug)]
struct Event {
    time: String,
    end_time: String,
    time_written: String,
    zone: Option<Zone>,
    event: &'static str,
    direction: &'static str,
    remote_id: String,
    remote_name: String,
    remote_address: String,
    local_id: String,
    local_address: String,
    local_user: String,
    authentication: String,
    connection_type: String,
    connection_id: String,
    file: String,
    file_action: String,
    detail: String,
    message: String,
    line: usize,
    problems: Vec<String>,
}

/// The event type of a line that is no event (`--all-lines`).
const LINE: &str = "Line";

impl Event {
    fn at(line: usize, message: &str) -> Self {
        Self {
            line,
            message: message.to_owned(),
            ..Self::default()
        }
    }

    fn timed(mut self, written: &str, at: Option<&Written>, zone: Zone) -> Self {
        self.time_written = written.trim().to_owned();
        self.time = at.map(|w| w.time(zone)).unwrap_or_default();
        self.zone = Some(zone);
        self
    }

    /// A corrupt explicit offset is not evidence of local wall time. Keep
    /// the written value but do not let --assume-offset manufacture a timestamp.
    fn with_offset(self, written: &str, at: Option<&Written>, offset: Option<&str>) -> Self {
        match offset {
            None => self.timed(written, at, Zone::Local),
            Some(raw) => match parse_offset(raw) {
                Some(seconds) => self.timed(written, at, Zone::Offset(seconds)),
                None => {
                    let mut event = self;
                    event.time_written = written.to_owned();
                    event.problems.push(format!(
                        "Invalid UTC offset: {}",
                        raw.chars().take(32).collect::<String>()
                    ));
                    event
                }
            },
        }
    }
}

/// What one file gave.
#[derive(Default)]
struct Parsed {
    events: Vec<Event>,
    /// Lines in the log's line format.
    lines: usize,
    /// Non-blank lines in no format the log is known to write.
    other_lines: usize,
}

impl Parsed {
    /// A line that is no event: kept with `--all-lines`, appended to the line before it when
    /// it has no time of its own (a continued message, TeamViewer's `Start:` block).
    fn line(&mut self, all: bool, event: Event) {
        if all {
            self.events.push(event);
        }
    }

    fn continued(&mut self, all: bool, number: usize, text: &str) {
        self.other_lines += 1;
        if !all {
            return;
        }
        match self.events.last_mut() {
            Some(last) => {
                last.message.push('\n');
                last.message.push_str(text);
            }
            None => self.events.push(Event {
                event: LINE,
                ..Event::at(number, text)
            }),
        }
    }
}

/// The lines of a text, numbered from 1, without their line ends.
fn lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .enumerate()
        .map(|(i, l)| (i + 1, l))
}

fn ymd(text: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(text, "%Y-%m-%d").ok()
}

// --- AnyDesk -------------------------------------------------------------------------------

/// `Incoming    2026-10-31, 03:25    User    1000000002    1000000002`: the direction, the
/// date and minute, how the request ended (`User`, `Passwd`, `Token`, `REJECTED`…) and the other
/// side's ID twice. Fields are aligned with spaces (tabs in some versions).
static ANYDESK_CONNECTION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^\s*(?P<direction>Incoming|Outgoing)\s+(?P<date>\d{4}-\d{2}-\d{2}),\s*(?P<time>\d{2}:\d{2})\s+(?P<status>.+?)\s+(?P<id>\S+)\s+(?P<id2>\S+)\s*$",
    )
    .unwrap()
});

fn anydesk_connections(text: &str, source: &Source, all: bool) -> Parsed {
    let zone = if source.local_lists {
        Zone::Local
    } else {
        Zone::Utc
    };
    let mut parsed = Parsed::default();
    for (number, line) in lines(text) {
        if line.trim().is_empty() {
            continue;
        }
        let Some(c) = ANYDESK_CONNECTION.captures(line) else {
            parsed.continued(all, number, line);
            continue;
        };
        parsed.lines += 1;
        let written = format!("{}, {}", &c["date"], &c["time"]);
        let at = ymd(&c["date"]).and_then(|d| Written::new(d, &c["time"]));
        let mut event = Event {
            event: "Connection",
            direction: if &c["direction"] == "Incoming" {
                "Incoming"
            } else {
                "Outgoing"
            },
            authentication: c["status"].trim().to_owned(),
            remote_id: c["id"].to_owned(),
            ..Event::at(number, line)
        }
        .timed(&written, at.as_ref(), zone);
        if c["id2"] != c["id"] {
            event.detail = format!("second ID {}", &c["id2"]);
        }
        if at.is_none() {
            event
                .problems
                .push(format!("Not a valid date and time: {written}"));
        }
        parsed.events.push(event);
    }
    parsed
}

/// `File Manager<TAB>2026-10-31, 03:28<TAB>start <TAB>download<TAB>'name.txt' (~0 B out of 16.29 KiB)`:
/// how the file was sent (`File Manager`, `Clipboard`), the date and minute, `start` or
/// `finish`, `download` or `upload` (from the side of the computer that wrote the file), the file
/// name and AnyDesk's rounded progress.
static ANYDESK_TRANSFER_ITEM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^'(?P<file>.*)'\s*(?:\((?P<size>.*)\))?\s*$").unwrap());
static ANYDESK_TRANSFER_TIME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?P<date>\d{4}-\d{2}-\d{2}),\s*(?P<time>\d{2}:\d{2})$").unwrap()
});

fn anydesk_file_transfers(text: &str, source: &Source, all: bool) -> Parsed {
    let zone = if source.local_lists {
        Zone::Local
    } else {
        Zone::Utc
    };
    let mut parsed = Parsed::default();
    for (number, line) in lines(text) {
        if line.trim().is_empty() {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        let Some(at_field) = fields
            .iter()
            .position(|f| ANYDESK_TRANSFER_TIME.is_match(f.trim()))
            .filter(|i| fields.len() >= i + 4)
        else {
            parsed.continued(all, number, line);
            continue;
        };
        parsed.lines += 1;
        let c = ANYDESK_TRANSFER_TIME
            .captures(fields[at_field].trim())
            .unwrap();
        let written = fields[at_field].trim();
        let at = ymd(&c["date"]).and_then(|d| Written::new(d, &c["time"]));
        let mode: Vec<&str> = fields[..at_field]
            .iter()
            .map(|f| f.trim())
            .filter(|f| !f.is_empty())
            .collect();
        let status = fields[at_field + 1].trim();
        let way = fields[at_field + 2].trim();
        let item = fields[at_field + 3..].join("\t");
        let mut event = Event {
            event: "FileTransfer",
            file_action: [way, status]
                .iter()
                .filter(|s| !s.is_empty())
                .copied()
                .collect::<Vec<_>>()
                .join(" "),
            ..Event::at(number, line)
        }
        .timed(written, at.as_ref(), zone);
        let mut detail = Vec::new();
        if !mode.is_empty() {
            detail.push(mode.join(" "));
        }
        match ANYDESK_TRANSFER_ITEM.captures(item.trim()) {
            Some(i) => {
                event.file = i["file"].to_owned();
                if let Some(size) = i.name("size") {
                    detail.push(size.as_str().to_owned());
                }
            }
            None => event.file = item.trim().to_owned(),
        }
        event.detail = detail.join("; ");
        if at.is_none() {
            event
                .problems
                .push(format!("Not a valid date and time: {written}"));
        }
        parsed.events.push(event);
    }
    parsed
}

/// A trace line: the level, the date and time (UTC), the process (`gsvc`, `lsvc`, `front`,
/// `back`, `ctrl`; `ad main` on Linux), its process and thread IDs, sometimes a fiber number,
/// the component and the message.
static ANYDESK_TRACE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^\s*(?P<level>[a-z]+)\s+(?P<date>\d{4}-\d{2}-\d{2})\s+(?P<time>\d{2}:\d{2}:\d{2}(?:\.\d+)?)\s+(?P<fields>.*?)\s+(?P<component>[A-Za-z_][\w.]*) - (?P<message>.*)$",
    )
    .unwrap()
});

/// What the trace messages this command reports look like, as AnyDesk 7, 8 and 9 write them.
static AD_INCOMING_REQUEST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^Incoming session request: (?P<name>.*) \((?P<id>\d+)\)\s*$").unwrap()
});
static AD_OUTGOING_REQUEST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^Received outgoing connection request for address (?P<id>\S+?)(?: \((?P<how>[^)]*)\))?\.\s*$").unwrap()
});
static AD_CONNECTING: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^(?:\d+: )?Connecting to "?(?P<id>\d+)"?\.?\s*$"#).unwrap());
static AD_ACCEPT_REQUEST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^Accept request from (?P<id>\d+)(?: \((?P<how>[^)]*)\))?\.\s*$").unwrap()
});
static AD_ACCEPTING: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^Accepting from (?P<id>\d+)\.\s*$").unwrap());
static AD_CLIENT_ID: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^Client-ID: (?P<id>\d+) \(FPR: (?P<fpr>[0-9a-fA-F]+)\)\.?\s*$").unwrap()
});
static AD_LOGGED_IN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^Logged in from (?P<address>\S+) on relay (?P<relay>\S+?)\.?\s*$").unwrap()
});
static AD_PEER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\[(?P<address>[^\]]+)\] Incoming connection\.\s*$").unwrap());
static AD_OWN_ID: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^New user data\. Client-ID: (?P<id>\d+)\.?\s*$").unwrap());
static AD_EXTERNAL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^External address: (?P<address>\S+?)\.?\s*$").unwrap());
static AD_REMOTE_INFO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^Remote (?P<what>OS|version): (?P<value>.*?)\s*$").unwrap());
static AD_AUTHENTICATED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:\d+: )?(?P<how>Authenticated\b.*?)\.?\s*$").unwrap());
static AD_SESSION_CLOSED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^Session closed (?P<by>by remote side|locally): (?P<reason>\S+?)\.?\s*$").unwrap()
});
static AD_PREPARING: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^Preparing files in '(?P<path>.*)'\.?\s*$").unwrap());
static AD_PREPARED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^Preparation of (?P<count>\d+) files completed(?: \((?P<result>[^)]*)\))?\.?\s*$")
        .unwrap()
});
static AD_TRANSFER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?P<way>Download|Upload) (?P<state>started|finished)\b.*$").unwrap()
});
static AD_COMMAND_LINE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^Command Line params: (?P<args>.*?)\s*$").unwrap());

fn anydesk_context(fields: &str) -> Option<(&str, &str, Option<&str>)> {
    let mut ids = fields
        .split_ascii_whitespace()
        .filter(|s| s.bytes().all(|b| b.is_ascii_digit()));
    Some((ids.next()?, ids.next()?, ids.next()))
}

fn anydesk_trace(text: &str, all: bool) -> Parsed {
    let mut parsed = Parsed::default();
    let mut own_id = String::new();
    // Several sockets can share a process. Only pair consecutive ID/address
    // messages from the same process, thread and (when present) fiber.
    let mut pending_ids = HashMap::new();
    for (number, line) in lines(text) {
        if line.trim().is_empty() {
            continue;
        }
        let Some(c) = ANYDESK_TRACE.captures(line) else {
            parsed.continued(all, number, line);
            continue;
        };
        parsed.lines += 1;
        let written = format!("{} {}", &c["date"], &c["time"]);
        let at = ymd(&c["date"]).and_then(|d| Written::new(d, &c["time"]));
        let context = c.name("fields").and_then(|m| anydesk_context(m.as_str()));
        let pending = context.and_then(|key| pending_ids.remove(&key));
        let message = c["message"].trim_end();
        let mut e = Event::at(number, line).timed(&written, at.as_ref(), Zone::Utc);
        if let Some(m) = AD_INCOMING_REQUEST.captures(message) {
            e.event = "SessionRequest";
            e.direction = "Incoming";
            e.remote_id = m["id"].to_owned();
            if m["name"].trim() != "-" {
                e.remote_name = m["name"].trim().to_owned();
            }
        } else if let Some(m) = AD_OUTGOING_REQUEST.captures(message) {
            e.event = "SessionRequest";
            e.direction = "Outgoing";
            e.remote_id = m["id"].to_owned();
            e.detail = m
                .name("how")
                .map(|h| h.as_str().to_owned())
                .unwrap_or_default();
        } else if let Some(m) = AD_CONNECTING.captures(message) {
            e.event = "SessionRequest";
            e.direction = "Outgoing";
            e.remote_id = m["id"].to_owned();
        } else if let Some(m) = AD_ACCEPT_REQUEST.captures(message) {
            e.event = "ConnectionRequest";
            e.direction = "Incoming";
            e.remote_id = m["id"].to_owned();
            e.detail = m
                .name("how")
                .map(|h| h.as_str().to_owned())
                .unwrap_or_default();
        } else if let Some(m) = AD_ACCEPTING.captures(message) {
            e.event = "ConnectionAccepted";
            e.direction = "Incoming";
            e.remote_id = m["id"].to_owned();
        } else if let Some(m) = AD_CLIENT_ID.captures(message) {
            e.event = "RemoteID";
            e.remote_id = m["id"].to_owned();
            e.detail = format!("FPR {}", &m["fpr"]);
            if let Some(key) = context {
                pending_ids.insert(key, e.remote_id.clone());
            }
        } else if let Some(m) = AD_LOGGED_IN.captures(message) {
            e.event = "RemoteAddress";
            e.remote_address = m["address"].to_owned();
            e.remote_id = pending.unwrap_or_default();
            e.detail = format!("relay {}", &m["relay"]);
        } else if let Some(m) = AD_PEER.captures(message) {
            e.event = "RemoteAddress";
            e.direction = "Incoming";
            e.remote_address = m["address"].to_owned();
            e.detail = "direct connection".into();
        } else if let Some(m) = AD_OWN_ID.captures(message) {
            e.event = "LocalID";
            own_id = m["id"].to_owned();
        } else if let Some(m) = AD_EXTERNAL.captures(message) {
            e.event = "LocalAddress";
            e.local_address = m["address"].to_owned();
        } else if let Some(m) = AD_REMOTE_INFO.captures(message) {
            e.event = "RemoteInfo";
            e.detail = format!("{} {}", &m["what"], &m["value"]);
        } else if let Some(m) = AD_AUTHENTICATED.captures(message) {
            e.event = "Authentication";
            e.authentication = m["how"].to_owned();
        } else if message == "Passphrase not accepted." {
            e.event = "AuthenticationFailed";
            e.authentication = "Passphrase not accepted".into();
        } else if let Some(m) = AD_SESSION_CLOSED.captures(message) {
            e.event = "SessionEnd";
            e.detail = format!("closed {}: {}", &m["by"], &m["reason"]);
        } else if matches!(message, "Session stopped." | "Session started.") {
            e.event = if message == "Session started." {
                "SessionStart"
            } else {
                "SessionEnd"
            };
            e.detail = c["component"].to_owned();
        } else if let Some(m) = AD_PREPARING.captures(message) {
            e.event = "FileTransfer";
            e.file = m["path"].to_owned();
            e.file_action = "prepare".into();
        } else if let Some(m) = AD_PREPARED.captures(message) {
            e.event = "FileTransfer";
            e.file_action = "prepared".into();
            e.detail = match m.name("result") {
                Some(r) => format!("{} files ({})", &m["count"], r.as_str()),
                None => format!("{} files", &m["count"]),
            };
        } else if let Some(m) = AD_TRANSFER.captures(message) {
            e.event = "FileTransfer";
            e.file_action = format!("{} {}", m["way"].to_ascii_lowercase(), &m["state"]);
        } else if let Some(m) = AD_COMMAND_LINE.captures(message) {
            e.event = "CommandLine";
            e.detail = m["args"].to_owned();
        } else {
            e.event = LINE;
        }
        e.local_id = own_id.clone();
        if at.is_none() {
            e.problems
                .push(format!("Not a valid date and time: {written}"));
        }
        if e.event == LINE {
            parsed.line(all, e);
        } else {
            parsed.events.push(e);
        }
    }
    parsed
}

// --- TeamViewer ----------------------------------------------------------------------------

static TV_LIST_TIME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?P<d>\d{2})-(?P<m>\d{2})-(?P<y>\d{4}) (?P<time>\d{2}:\d{2}:\d{2})$").unwrap()
});
static TV_LIST_SPLIT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r" {2,}").unwrap());

/// `Connections_incoming.txt` (`ID, name, start, end, local user, type, connection ID`) and
/// `Connections.txt` (the same without the name), tab separated or aligned with spaces. The
/// times are UTC, `DD-MM-YYYY HH:MM:SS`.
fn teamviewer_list(text: &str, incoming: bool, all: bool) -> Parsed {
    let mut parsed = Parsed::default();
    let date = |t: &str| -> Option<(String, Option<Written>)> {
        let c = TV_LIST_TIME.captures(t.trim())?;
        let day = NaiveDate::from_ymd_opt(
            c["y"].parse().ok()?,
            c["m"].parse().ok()?,
            c["d"].parse().ok()?,
        );
        Some((
            t.trim().to_owned(),
            day.and_then(|d| Written::new(d, &c["time"])),
        ))
    };
    for (number, line) in lines(text) {
        if line.trim().is_empty() {
            continue;
        }
        // A tab separates columns even if the username or connection type
        // is empty. Spaces inside a tab-delimited display name are literal.
        let tabbed = line.trim_end().contains('\t');
        let fields: Vec<_> = if tabbed {
            line.split('\t').map(str::trim).collect()
        } else {
            TV_LIST_SPLIT.split(line.trim()).map(str::trim).collect()
        };
        // In tab-delimited records the display name may look like a date,
        // or the start may be corrupt. Never shift the end into the start.
        // Space-padded lists can collapse a blank name to no column at all.
        let expected = if incoming { 2 } else { 1 };
        let start_at = if tabbed && fields.len() >= expected + 5 {
            if !TV_LIST_TIME.is_match(fields[expected])
                && !TV_LIST_TIME.is_match(fields[expected + 1])
            {
                parsed.continued(all, number, line);
                continue;
            }
            expected
        } else if let Some(pos) = fields.iter().skip(1).position(|f| TV_LIST_TIME.is_match(f)) {
            pos + 1
        } else {
            parsed.continued(all, number, line);
            continue;
        };
        parsed.lines += 1;
        let written = fields[start_at];
        let start = date(written).and_then(|(_, at)| at);
        let mut e = Event {
            event: "Connection",
            direction: if incoming { "Incoming" } else { "Outgoing" },
            remote_id: fields[0].to_owned(),
            remote_name: fields[1..start_at].join(" "),
            ..Event::at(number, line)
        }
        .timed(written, start.as_ref(), Zone::Utc);
        let mut rest = &fields[start_at + 1..];
        if let Some((written_end, end)) = rest.first().and_then(|field| date(field)) {
            if let Some(end) = end {
                e.end_time = end.time(Zone::Utc);
            } else {
                e.problems
                    .push(format!("Not a valid end date and time: {written_end}"));
            }
            rest = &rest[1..];
        } else if rest.len() >= 4 && (rest[0].is_empty() || !rest[3].is_empty()) {
            // A missing/damaged end time still occupies a column.
            if !rest[0].is_empty() {
                e.problems
                    .push(format!("Not a valid end date and time: {}", rest[0]));
            }
            rest = &rest[1..];
        }
        e.local_user = rest.first().copied().unwrap_or_default().to_owned();
        e.connection_type = rest.get(1).copied().unwrap_or_default().to_owned();
        e.connection_id = rest.get(2).copied().unwrap_or_default().to_owned();
        if start.is_none() {
            e.problems
                .push(format!("Not a valid date and time: {written}"));
        }
        parsed.events.push(e);
    }
    parsed
}

/// A log line: `2024/02/16 06:16:32.444  2216       2492 S0   message` (date, local time,
/// process and thread IDs, a process tag, the message). Lines without a time continue the line
/// before them: the `Start:` block a process writes when it starts, multi-line messages.
static TV_LINE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?P<date>\d{4}/\d{2}/\d{2}) (?P<time>\d{2}:\d{2}:\d{2}(?:\.\d+)?)\s+(?P<pid>\d+)\s+(?P<tid>\d+)\s+(?P<tag>\S+)(?:\s+(?P<message>.*?))?\s*$",
    )
    .unwrap()
});
/// `Start:              2024/02/16 06:05:19.548 (UTC-8:00)`: the computer's offset from UTC.
static TV_START: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^Start:\s+\S+\s+\S+(?:\s+\((?P<zone>UTC[^)]*)\))?\s*$").unwrap());
static TV_HEADER_ID: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^ID:\s+(?P<id>\d+)\s*$").unwrap());
static TV_PASSIVE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"CreatePassiveSession\(\): incoming session via (?P<router>[^,\s]+)(?:, protocol (?P<protocol>\S+))?").unwrap()
});
static TV_TRYING: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^Trying connection to (?P<id>\d+)(?P<rest>.*)$").unwrap());
static TV_ADD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"CPersistentParticipantManager::AddParticipant: \[(?P<id>\d+),(?P<session>-?\d+)\] type=(?P<type>\d+) name=(?P<name>.*?)\s*$").unwrap()
});
static TV_REMOVE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"CPersistentParticipantManager::RemoveParticipant: \[(?P<id>\d+),(?P<session>-?\d+)\]",
    )
    .unwrap()
});
static TV_TERMINATE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:SessionManagerDesktop::SessionTerminate|SessionControl::TerminateSession)\b:?\s*(?P<rest>.*)$").unwrap()
});
static TV_LEFT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"We left session(?:, SLID=(?P<slid>\d+))?(?:, SessionUUID=(?P<uuid>\{[^}]*\}))?")
        .unwrap()
});
static TV_PUNCH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"punch received a=(?P<address>\S+?)(?::\s|\s|$)").unwrap());
static TV_FILE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?P<action>Send file|Write file) (?P<path>.+?)\s*$").unwrap());
static TV_LOGIN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"Login::Identify::ManageLogin\(\): ID: (?P<id>\d+)").unwrap());

fn teamviewer_log(text: &str, all: bool) -> Parsed {
    // The offsets the `Start:` lines write, by line number: a line takes the offset of the
    // `Start:` line before it, or of the first one when it is above them all. Every process of
    // TeamViewer on a computer writes the same zone, so lines of other processes take it too.
    let starts: Vec<_> = lines(text)
        .filter_map(|(number, line)| {
            TV_START
                .captures(line.trim())
                .map(|c| (number, c.name("zone").map(|z| z.as_str())))
        })
        .collect();
    let offset_at = |number| {
        let i = starts.partition_point(|(at, _)| *at < number);
        starts
            .get(i.saturating_sub(1))
            .and_then(|&(_, offset)| offset)
    };
    let mut parsed = Parsed::default();
    let mut own_id = String::new();
    for (number, line) in lines(text) {
        if line.trim().is_empty() {
            continue;
        }
        let Some(c) = TV_LINE.captures(line) else {
            if let Some(m) = TV_HEADER_ID.captures(line.trim())
                && &m["id"] != "0"
            {
                own_id = m["id"].to_owned();
            }
            parsed.continued(all, number, line);
            continue;
        };
        parsed.lines += 1;
        let written = format!("{} {}", &c["date"], &c["time"]);
        let at = NaiveDate::parse_from_str(&c["date"], "%Y/%m/%d")
            .ok()
            .and_then(|d| Written::new(d, &c["time"]));
        let message = c.name("message").map_or("", |m| m.as_str());
        let mut e = Event::at(number, line).with_offset(&written, at.as_ref(), offset_at(number));
        // A participant is this computer when its ID is the one TeamViewer logged in with.
        let participant = |e: &mut Event, id: &str, own: &str| {
            if !own.is_empty() && id == own {
                e.local_id = id.to_owned();
            } else {
                e.remote_id = id.to_owned();
            }
        };
        if let Some(m) = TV_LOGIN.captures(message) {
            own_id = m["id"].to_owned();
            e.event = "LocalID";
        } else if let Some(m) = TV_PASSIVE.captures(message) {
            e.event = "SessionRequest";
            e.direction = "Incoming";
            e.detail = match m.name("protocol") {
                Some(p) => format!("via {}, {}", &m["router"], p.as_str()),
                None => format!("via {}", &m["router"]),
            };
        } else if let Some(m) = TV_TRYING.captures(message) {
            e.event = "SessionRequest";
            e.direction = "Outgoing";
            e.remote_id = m["id"].to_owned();
            e.detail = m["rest"].trim_start_matches(',').trim().to_owned();
        } else if let Some(m) = TV_ADD.captures(message) {
            e.event = "Participant";
            participant(&mut e, &m["id"], &own_id);
            e.detail = if e.local_id.is_empty() {
                e.remote_name = m["name"].to_owned();
                format!("type {}, session {}", &m["type"], &m["session"])
            } else {
                format!(
                    "type {}, this computer ({}), session {}",
                    &m["type"], &m["name"], &m["session"]
                )
            };
        } else if let Some(m) = TV_REMOVE.captures(message) {
            e.event = "ParticipantRemoved";
            participant(&mut e, &m["id"], &own_id);
            e.detail = format!("session {}", &m["session"]);
        } else if let Some(m) = TV_LEFT.captures(message) {
            e.event = "SessionEnd";
            e.connection_id = m
                .name("uuid")
                .map(|u| u.as_str().to_owned())
                .unwrap_or_default();
            e.detail = "left session".into();
        } else if let Some(m) = TV_TERMINATE.captures(message) {
            e.event = "SessionEnd";
            e.detail = m["rest"].trim().to_owned();
        } else if let Some(m) = TV_PUNCH.captures(message) {
            e.event = "RemoteAddress";
            e.remote_address = m["address"].to_owned();
        } else if let Some(m) = TV_FILE.captures(message) {
            e.event = "FileTransfer";
            e.file = m["path"].to_owned();
            e.file_action = if &m["action"] == "Send file" {
                "send".into()
            } else {
                "write".into()
            };
        } else {
            e.event = LINE;
        }
        if e.local_id.is_empty() {
            e.local_id = own_id.clone();
        }
        if at.is_none() {
            e.problems
                .push(format!("Not a valid date and time: {written}"));
        }
        if e.event == LINE {
            parsed.line(all, e);
        } else {
            parsed.events.push(e);
        }
    }
    parsed
}

// --- Splashtop -----------------------------------------------------------------------------

/// `<1>Sep  1 11:40:53 [SM_04020]:[Auth-L] …` (Splashtop 3.5) and
/// `<1>Jul14 15:15:38.194 SM_03280[Network] …` (later versions): a level, the month, day and
/// local time without the year, the process and the message.
static SP_LINE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^<\d+>(?P<when>(?P<month>[A-Z][a-z]{2}) ?(?P<day>[ \d]\d) (?P<time>\d{2}:\d{2}:\d{2}(?:\.\d+)?))\s+(?P<message>.*?)\s*$",
    )
    .unwrap()
});
static SP_CONNECTED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"client connected from (?P<address>[^\s,;)]+)").unwrap());
static SP_PUBLIC_IP: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"Got client \S+ public IP (?P<address>[^\s,;)]+)").unwrap());
static SP_CAN_CONNECT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"ok, client \((?P<name>[^)]*)\) can connect").unwrap());
static SP_DISPLAY_NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bdisp name (?P<name>.+)$").unwrap());
static SP_SESSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[Session\] session ID:(?P<id>\d+)").unwrap());
static SP_DISCONNECT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"Recv disconnect from client").unwrap());
static SP_TRANSFER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?P<method>OnUploadRequest|OnUploadFileCPRequest|OnDownloadRequest)\b[^=]*=>(?P<json>\{.*\})").unwrap()
});

/// Accept an IP address or a complete socket endpoint. An initial run of
/// hexadecimal letters in a computer name is not an address.
fn endpoint(address: &str) -> Option<std::net::IpAddr> {
    address
        .parse()
        .ok()
        .or_else(|| address.parse::<std::net::SocketAddr>().ok().map(|s| s.ip()))
}

fn splashtop_log(text: &str, all: bool) -> Parsed {
    let mut parsed = Parsed::default();
    for (number, line) in lines(text) {
        if line.trim().is_empty() {
            continue;
        }
        let Some(c) = SP_LINE.captures(line) else {
            parsed.continued(all, number, line);
            continue;
        };
        parsed.lines += 1;
        let message = &c["message"];
        let mut e = Event::at(number, line).timed(&c["when"], None, Zone::NoYear);
        if let Some((m, public)) = SP_CONNECTED
            .captures(message)
            .map(|m| (m, false))
            .or_else(|| SP_PUBLIC_IP.captures(message).map(|m| (m, true)))
            && endpoint(&m["address"]).is_some_and(|ip| !ip.to_canonical().is_loopback())
        {
            e.event = "RemoteAddress";
            e.direction = "Incoming";
            e.remote_address = m["address"].to_owned();
            if public {
                e.detail = "public IP".into();
            }
        } else if let Some(m) = SP_CAN_CONNECT.captures(message) {
            e.event = "Authentication";
            e.direction = "Incoming";
            e.remote_name = m["name"].to_owned();
            e.authentication = "ok".into();
        } else if let Some(m) = SP_DISPLAY_NAME.captures(message) {
            e.event = "RemoteInfo";
            e.remote_name = m["name"].trim().to_owned();
            e.detail = "display name".into();
        } else if let Some(m) = SP_SESSION.captures(message) {
            e.event = "SessionStart";
            e.connection_id = m["id"].to_owned();
        } else if SP_DISCONNECT.is_match(message) {
            e.event = "SessionEnd";
        } else if let Some(m) = SP_TRANSFER.captures(message) {
            e.event = "FileTransfer";
            e.file_action = if &m["method"] == "OnDownloadRequest" {
                "download".into()
            } else {
                "upload".into()
            };
            match serde_json::from_str::<Json>(&m["json"]) {
                Ok(request) => {
                    let text = |key: &str| {
                        request
                            .get(key)
                            .and_then(Json::as_str)
                            .unwrap_or_default()
                            .to_owned()
                    };
                    e.file = [text("fullPath"), text("fileName")]
                        .into_iter()
                        .find(|f| !f.is_empty())
                        .unwrap_or_default();
                    let size = request
                        .get("fileSize")
                        .and_then(Json::as_u64)
                        .map_or_else(|| text("fileSize"), |n| n.to_string());
                    if !size.is_empty() {
                        e.detail = format!("{size} bytes");
                    }
                }
                Err(error) => e.problems.push(format!("The request is not JSON: {error}")),
            }
        } else {
            e.event = LINE;
        }
        if e.event == LINE {
            parsed.line(all, e);
        } else {
            parsed.events.push(e);
        }
    }
    parsed
}

/// `2022-09-01 11:42:14 C:\Users\lab\Desktop\file.7z 0.0 KB Upload Completed john doe (203.0.113.7)`
/// (separated by tabs in later versions): the local time, the file, its size, the direction, the
/// result, the other side's name and address.
static FTC_LINE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?P<date>\d{4}-\d{2}-\d{2}) (?P<time>\d{2}:\d{2}:\d{2})[\t ]+(?P<file>.*?)[\t ]+(?P<size>[\d.,]+ ?[KMGT]?B)[\t ]+(?P<way>Upload|Download)[\t ]+(?P<result>\S+)(?:[\t ]+(?P<peer>.*?))?\s*$",
    )
    .unwrap()
});

fn splashtop_file_transfers(text: &str, all: bool) -> Parsed {
    let mut parsed = Parsed::default();
    for (number, line) in lines(text) {
        if line.trim().is_empty() {
            continue;
        }
        let Some(c) = FTC_LINE.captures(line) else {
            parsed.continued(all, number, line);
            continue;
        };
        parsed.lines += 1;
        let written = format!("{} {}", &c["date"], &c["time"]);
        let at = ymd(&c["date"]).and_then(|d| Written::new(d, &c["time"]));
        let peer = c.name("peer").map_or("", |p| p.as_str().trim());
        let (name, address) = peer
            .strip_suffix(')')
            .and_then(|s| s.rsplit_once('('))
            .filter(|(_, addr)| endpoint(addr).is_some())
            .unwrap_or((peer, ""));
        let mut e = Event {
            event: "FileTransfer",
            file: c["file"].trim().to_owned(),
            file_action: format!(
                "{} {}",
                c["way"].to_ascii_lowercase(),
                c["result"].to_ascii_lowercase()
            ),
            remote_name: name.trim_end().to_owned(),
            remote_address: address.to_owned(),
            detail: c["size"].to_owned(),
            ..Event::at(number, line)
        }
        .timed(&written, at.as_ref(), Zone::Local);
        if at.is_none() {
            e.problems
                .push(format!("Not a valid date and time: {written}"));
        }
        parsed.events.push(e);
    }
    parsed
}

// --- RustDesk ------------------------------------------------------------------------------

/// `[2025-01-01 14:04:08.350802 +01:00] DEBUG [src\server\connection.rs:983] #1362 Connection opened from 192.0.2.4:6074.`
static RD_LINE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^\[(?P<date>\d{4}-\d{2}-\d{2}) (?P<time>\d{2}:\d{2}:\d{2}(?:\.\d+)?) (?P<offset>[+-]\d{2}:\d{2})\] (?P<level>\w+) \[(?P<source>[^\]]*)\] (?P<message>.*?)\s*$",
    )
    .unwrap()
});
static RD_OPENED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^#(?P<id>\d+) Connection opened from (?P<address>.+?)\.?$").unwrap()
});
static RD_CLOSED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^#(?P<id>\d+) Connection closed: (?P<reason>.*)$").unwrap());

fn rustdesk_log(text: &str, all: bool) -> Parsed {
    let mut parsed = Parsed::default();
    for (number, line) in lines(text) {
        if line.trim().is_empty() {
            continue;
        }
        let Some(c) = RD_LINE.captures(line) else {
            parsed.continued(all, number, line);
            continue;
        };
        parsed.lines += 1;
        let written = format!("{} {} {}", &c["date"], &c["time"], &c["offset"]);
        let at = ymd(&c["date"]).and_then(|d| Written::new(d, &c["time"]));
        let message = &c["message"];
        let mut e = Event::at(number, line).with_offset(&written, at.as_ref(), Some(&c["offset"]));
        if let Some(m) = RD_OPENED.captures(message) {
            e.event = "RemoteAddress";
            e.direction = "Incoming";
            e.remote_address = m["address"].to_owned();
            e.connection_id = format!("#{}", &m["id"]);
        } else if let Some(m) = RD_CLOSED.captures(message) {
            e.event = "SessionEnd";
            e.connection_id = format!("#{}", &m["id"]);
            e.detail = m["reason"].to_owned();
        } else if message == "Permanent password accepted via logon-screen fallback" {
            e.event = "Authentication";
            e.authentication = "permanent password".into();
        } else {
            e.event = LINE;
        }
        if at.is_none() {
            e.problems
                .push(format!("Not a valid date and time: {written}"));
        }
        if e.event == LINE {
            parsed.line(all, e);
        } else {
            parsed.events.push(e);
        }
    }
    parsed
}

// --- Atera -------------------------------------------------------------------------------

/// `2022/12/27 16:21:30 Command: whoami` or `01/09/2022 11:27:48 Command: whoami`: the agent writes
/// the computer's local time in its regional date format, so the date's order depends on the
/// computer: year first, day first or month first, with `/`, `.` or `-`, and a 12-hour clock with
/// `AM` or `PM` in some regions.
static AT_LINE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?P<when>(?P<a>\d{1,4})[/.\-](?P<b>\d{1,2})[/.\-](?P<c>\d{1,4})\.? (?P<h>\d{1,2}):(?P<m>\d{2}):(?P<s>\d{2})(?: ?(?P<ampm>[AaPp][Mm]))?)(?: (?P<message>.*?))?\s*$",
    )
    .unwrap()
});
static AT_COMMAND: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^Command: (?P<command>.*)$").unwrap());
static AT_OUTPUT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^ReadStreamOutputAndWrite Message: ?(?P<text>.*)$").unwrap());
static AT_DIRECTORY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^WorkingDirectory (?P<path>.*)$").unwrap());

/// The order of a date's day and month, decided for a whole file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DateOrder {
    DayFirst,
    MonthFirst,
    /// No day after the 12th shows which number is the day.
    Unknown,
    /// Some dates read only day first, others only month first.
    Conflicting,
}

/// Day first or month first, from the dates whose year is last: a first number above 12 can
/// only be a day, and so can a second one. Year-first dates are always year, month, day.
fn date_order(text: &str) -> DateOrder {
    let (mut day_first, mut month_first) = (false, false);
    for (_, line) in lines(text) {
        if let Some(c) = AT_LINE.captures(line)
            && c["c"].len() == 4
            && c["a"].len() <= 2
        {
            // A damaged date must not choose the order of every ambiguous date.
            let valid_day = atera_time(&c, DateOrder::DayFirst).is_ok();
            let valid_month = atera_time(&c, DateOrder::MonthFirst).is_ok();
            day_first |= valid_day && !valid_month;
            month_first |= valid_month && !valid_day;
        }
    }
    match (day_first, month_first) {
        (true, false) => DateOrder::DayFirst,
        (false, true) => DateOrder::MonthFirst,
        (false, false) => DateOrder::Unknown,
        (true, true) => DateOrder::Conflicting,
    }
}

/// A line's date and time, or why it has none.
fn atera_time(c: &regex::Captures<'_>, order: DateOrder) -> Result<Written, String> {
    let number = |name: &str| c[name].parse::<u32>().unwrap_or(u32::MAX);
    let (a, b, cc) = (number("a"), number("b"), number("c"));
    let (year, month, day) = if c["a"].len() == 4 && c["c"].len() <= 2 {
        (a, b, cc)
    } else if c["c"].len() == 4 && c["a"].len() <= 2 {
        match order {
            DateOrder::DayFirst => (cc, b, a),
            DateOrder::MonthFirst => (cc, a, b),
            DateOrder::Unknown => {
                if NaiveDate::from_ymd_opt(cc as i32, a, b).is_none()
                    && NaiveDate::from_ymd_opt(cc as i32, b, a).is_none()
                {
                    return Err(format!("Not a valid date and time: {}", &c["when"]));
                }
                return Err("The day and month order is not known: no valid date in this file has a day after the 12th".into());
            }
            DateOrder::Conflicting => {
                return Err(
                    "The dates in this file read day first in some lines and month first in others"
                        .into(),
                );
            }
        }
    } else {
        return Err(format!("Not a date with a four-digit year: {}", &c["when"]));
    };
    let mut hour = number("h");
    if let Some(ampm) = c.name("ampm") {
        if hour == 0 || hour > 12 {
            return Err(format!("Not a 12-hour time: {}", &c["when"]));
        }
        let pm = ampm.as_str().eq_ignore_ascii_case("PM");
        hour = match (hour, pm) {
            (12, false) => 0,
            (12, true) => 12,
            (h, true) => h + 12,
            (h, false) => h,
        };
    }
    NaiveDate::from_ymd_opt(year as i32, month, day)
        .and_then(|d| d.and_hms_opt(hour, number("m"), number("s")))
        .map(|at| Written {
            at,
            fraction: String::new(),
        })
        .ok_or_else(|| format!("Not a valid date and time: {}", &c["when"]))
}

fn atera_log(text: &str, all: bool) -> Parsed {
    let order = date_order(text);
    let mut parsed = Parsed::default();
    let mut output_line = None;
    for (number, line) in lines(text) {
        if line.trim().is_empty() {
            continue;
        }
        let Some(c) = AT_LINE.captures(line) else {
            // A command can write several lines in one logged chunk. Stop on
            // *any* timestamp, even one omitted from the default event list.
            if let (Some(previous), Some(e)) = (output_line, parsed.events.last_mut()) {
                for field in [&mut e.message, &mut e.detail] {
                    field.extend(std::iter::repeat_n('\n', number - previous));
                    field.push_str(line);
                }
                output_line = Some(number);
            } else {
                parsed.continued(all, number, line);
            }
            continue;
        };
        parsed.lines += 1;
        output_line = None;
        let message = c.name("message").map_or("", |m| m.as_str());
        let at = atera_time(&c, order);
        let mut e = Event::at(number, line).timed(&c["when"], at.as_ref().ok(), Zone::Local);
        if let Err(problem) = at {
            e.problems.push(problem);
        }
        if let Some(m) = AT_COMMAND.captures(message) {
            e.event = "Command";
            e.detail = m["command"].to_owned();
        } else if let Some(m) = AT_OUTPUT.captures(message) {
            output_line = Some(number);
            e.event = "CommandOutput";
            e.detail = m["text"].to_owned();
        } else if let Some(m) = AT_DIRECTORY.captures(message) {
            e.event = "WorkingDirectory";
            e.file = m["path"].to_owned();
        } else {
            e.event = LINE;
        }
        if e.event == LINE {
            parsed.line(all, e);
        } else {
            parsed.events.push(e);
        }
    }
    parsed
}

// --- ScreenConnect -------------------------------------------------------------------------

/// An address followed, in some versions, by a dash and an undocumented suffix.
/// Validate the entire address so a partial or malformed value never becomes an IOC.
static SC_HOST_ADDRESS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?:^|[,;|\s])(?P<pair>(?P<host>[A-Za-z0-9][A-Za-z0-9.\-]*)=(?P<address>[^,;|\s-]+)(?:-(?P<after>[0-9A-Za-z:.]+))?)",
    )
    .unwrap()
});

fn screenconnect_setting(
    parsed: &mut Parsed,
    all: bool,
    number: usize,
    raw: &str,
    name: &str,
    value: &str,
) {
    parsed.lines += 1;
    let setting = Event {
        event: "Setting",
        detail: format!("{name} = {value}"),
        ..Event::at(number, raw)
    };
    match name {
        "HostToAddressMap" => {
            // Retain the source setting once. Copying the full map into each
            // derived row would make memory use and output grow quadratically.
            parsed.events.push(setting);
            for m in SC_HOST_ADDRESS.captures_iter(value) {
                let raw_address = &m["address"];
                let address = raw_address
                    .strip_prefix('[')
                    .and_then(|s| s.strip_suffix(']'))
                    .unwrap_or(raw_address);
                if address.parse::<std::net::IpAddr>().is_err() {
                    continue;
                }
                parsed.events.push(Event {
                    event: "RemoteAddress",
                    remote_name: m["host"].to_owned(),
                    remote_address: address.to_owned(),
                    detail: match m.name("after") {
                        Some(after) => {
                            format!("relay; written after the address: {}", after.as_str())
                        }
                        None => "relay".into(),
                    },
                    ..Event::at(number, if &m["pair"] == value { raw } else { &m["pair"] })
                });
            }
        }
        "SendFilesDirectory" if !value.is_empty() => parsed.events.push(Event {
            file: value.to_owned(),
            file_action: "send files folder".into(),
            ..setting
        }),
        _ => parsed.line(
            all,
            Event {
                event: LINE,
                ..setting
            },
        ),
    }
}

/// Read active .NET settings. The XML reader skips comments, accepts either
/// attribute order and handles CDATA without interpreting its text as markup.
/// No external entities are loaded. Keep the raw setting and its start line.
fn screenconnect_config(text: &str, all: bool) -> Parsed {
    use quick_xml::events::Event as Xml;
    let mut parsed = Parsed::default();
    let mut reader = quick_xml::Reader::from_str(text);
    reader.config_mut().expand_empty_elements = true;
    let mut current = None;
    let mut value = String::new();
    let mut in_value = false;
    let (mut line, mut previous) = (1, 0);
    loop {
        let pos = reader.buffer_position() as usize;
        match reader.read_event() {
            Ok(Xml::Start(tag)) if tag.local_name().as_ref() == "setting" => {
                value.clear();
                in_value = false;
                current = tag.try_get_attribute("name").ok().flatten().and_then(|a| {
                    a.normalized_value(quick_xml::XmlVersion::Implicit1_0)
                        .ok()
                        .map(|name| (name.into_owned(), pos))
                });
            }
            Ok(Xml::Start(tag)) if current.is_some() && tag.local_name().as_ref() == "value" => {
                in_value = true;
            }
            Ok(Xml::Text(t)) if in_value => value.push_str(t.as_ref()),
            Ok(Xml::CData(t)) if in_value => value.push_str(t.as_ref()),
            Ok(Xml::GeneralRef(r)) if in_value => {
                let escaped = format!("&{};", r.as_ref());
                match quick_xml::escape::unescape(&escaped) {
                    Ok(resolved) => value.push_str(&resolved),
                    Err(_) => value.push_str(&escaped),
                }
            }
            Ok(Xml::End(tag)) if tag.local_name().as_ref() == "value" => in_value = false,
            Ok(Xml::End(tag)) if tag.local_name().as_ref() == "setting" => {
                in_value = false;
                if let Some((name, start)) = current.take() {
                    line += text[previous..start].matches('\n').count();
                    previous = start;
                    let raw = &text[start..reader.buffer_position() as usize];
                    screenconnect_setting(&mut parsed, all, line, raw, &name, value.trim());
                }
            }
            Ok(Xml::Eof) => break,
            Err(error) => {
                if let Some(event) = parsed.events.last_mut() {
                    event.problems.push(format!(
                        "Incomplete user.config at byte {}: {}",
                        reader.error_position(),
                        crate::util::xml_error(&error)
                    ));
                }
                break;
            }
            _ => {}
        }
    }
    parsed
}

// --- reading -------------------------------------------------------------------------------

/// Why a file gave no records.
enum Skip {
    /// No line in the format of the log its name says it is.
    NotLog(String),
    /// It could not be read.
    Unreadable(String),
}

fn parse_text(text: &str, source: &Source, all: bool) -> Parsed {
    match source.log {
        Kind::AnyDeskConnections => anydesk_connections(text, source, all),
        Kind::AnyDeskFileTransfers => anydesk_file_transfers(text, source, all),
        Kind::AnyDeskTrace => anydesk_trace(text, all),
        Kind::TeamViewerIncoming => teamviewer_list(text, true, all),
        Kind::TeamViewerOutgoing => teamviewer_list(text, false, all),
        Kind::TeamViewerLog => teamviewer_log(text, all),
        Kind::SplashtopLog => splashtop_log(text, all),
        Kind::SplashtopFileTransfers => splashtop_file_transfers(text, all),
        Kind::RustDeskLog => rustdesk_log(text, all),
        Kind::AteraPackageLog => atera_log(text, all),
        Kind::ScreenConnectConfig => screenconnect_config(text, all),
    }
}

/// Read one file's records. A file with no line in its log's format gives none: an empty log
/// (the tools create some before they write to them) or another file with the same name.
fn read_source(source: &Source, all: bool) -> Result<Parsed, Skip> {
    let size = source
        .path
        .metadata()
        .map_err(|e| Skip::Unreadable(e.to_string()))?
        .len();
    if size > MAX_FILE_SIZE {
        return Err(Skip::NotLog(format!(
            "too large for a log of this command ({size} bytes)"
        )));
    }
    let mut data = Vec::with_capacity(size as usize);
    File::open(&source.path)
        .and_then(|f| f.take(MAX_FILE_SIZE).read_to_end(&mut data))
        .map_err(|e| Skip::Unreadable(e.to_string()))?;
    let (text, problem) = decode(&data);
    let mut parsed = parse_text(&text, source, all);
    if parsed.lines == 0 {
        return Err(Skip::NotLog(if data.is_empty() {
            "empty".into()
        } else {
            format!(
                "no line is in the format of {} {}",
                source.log.tool(),
                source.log.name()
            )
        }));
    }
    let mut file_problems: Vec<String> = problem.into_iter().collect();
    if source.path.to_str().is_none() {
        file_problems.push(
            "The source path contains non-Unicode bytes; its displayed spelling uses U+FFFD".into(),
        );
    }
    if !file_problems.is_empty() {
        for event in &mut parsed.events {
            event.problems.extend(file_problems.iter().cloned());
        }
    }
    Ok(parsed)
}

/// Run the command; returns the exit status.
pub fn run(opts: &RemoteAccessOptions) -> i32 {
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
    let sources = match (&opts.filepath, &opts.directory) {
        (Some(f), _) => {
            if !f.is_file() {
                report_error(None, &format!("The file does not exist: {}", f.display()));
                return 1;
            }
            let Some(log) = log_of(&std::path::absolute(f).unwrap_or(f.clone())) else {
                report_error(
                    None,
                    &format!(
                        "Not a remote access log this command reads (see the file names in the help): {}",
                        f.display()
                    ),
                );
                return 1;
            };
            let shown = parts(f).last().cloned().unwrap_or_default();
            vec![Source::new(f.clone(), shown, log)]
        }
        (None, Some(d)) => {
            if !d.is_dir() {
                report_error(
                    None,
                    &format!("The directory does not exist: {}", d.display()),
                );
                return 1;
            }
            let found = find_logs(d);
            if found.is_empty() {
                report_error(
                    None,
                    &format!(
                        "No AnyDesk, TeamViewer, Splashtop, RustDesk, Atera or ScreenConnect logs were found in {}",
                        d.display()
                    ),
                );
                return 1;
            }
            found
        }
        (None, None) => unreachable!("clap requires -f or -d"),
    };
    // An output that is one of the inputs (by path, symbolic link or hard link) is refused
    // before anything is written, also with --clobber.
    let sink =
        match crate::registry::sink(opts.output.as_ref(), opts.clobber, data_on_stdout, || {
            sources.iter().map(|source| source.path.clone()).collect()
        }) {
            Ok(sink) => sink,
            Err(msg) => {
                report_error(None, &msg);
                return 1;
            }
        };
    let mut records = match sink
        .map(|sink| Records::new(sink, opts.output_type()))
        .transpose()
    {
        Ok(records) => records,
        Err(e) => {
            report_error(None, &format!("Could not write the records: {e}"));
            return 1;
        }
    };
    if !data_on_stdout {
        let total: u64 = sources
            .iter()
            .map(|source| source.path.metadata().map_or(0, |m| m.len()))
            .sum();
        p_label(no_color, "Remote access logs: ", &fmt_num(sources.len()));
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
    let mut stats = Stats::default();
    let mut printed = 0usize;
    for source in &sources {
        if let Some(b) = &bar {
            b.set_message(progress::message(&source.path));
        }
        match read_source(source, opts.all_lines) {
            Ok(parsed) => {
                stats.count(source, &parsed);
                if let Some(records) = records.as_mut()
                    && let Err(e) = records.write(source, &parsed.events)
                {
                    // The output is gone (a full disk, a closed pipe): reading on cannot save
                    // anything.
                    if let Some(b) = &bar {
                        b.abandon();
                    }
                    report_error(None, &format!("Could not write the records: {e}"));
                    return 1;
                }
            }
            Err(skip) => {
                let message = match skip {
                    Skip::NotLog(why) => {
                        stats.not_logs += 1;
                        format!("Not read: {}: {why}", source.shown)
                    }
                    Skip::Unreadable(why) => {
                        stats.unreadable += 1;
                        format!("Could not read {}: {why}", source.shown)
                    }
                };
                printed += 1;
                if printed <= MAX_PRINTED_ERRORS {
                    report_error(bar.as_ref(), &message);
                }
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

    // --- summary ---------------------------------------------------------------------------
    if !data_on_stdout {
        print_summary(&stats, no_color);
        if stats.logs > 0 {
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
    i32::from(stats.logs == 0)
}

// --- output ---------------------------------------------------------------------------------

const CSV_HEADER: &[&str] = &[
    "Time",
    "EndTime",
    "TimeWritten",
    "TimeZone",
    "Tool",
    "EventType",
    "Direction",
    "RemoteID",
    "RemoteName",
    "RemoteAddress",
    "LocalID",
    "LocalAddress",
    "LocalUser",
    "ProfileUser",
    "Authentication",
    "ConnectionType",
    "ConnectionID",
    "File",
    "FileAction",
    "Detail",
    "Message",
    "Log",
    "SourceFile",
    "Line",
    "Problems",
];

fn csv_row(source: &Source, e: &Event) -> Vec<String> {
    vec![
        e.time.clone(),
        e.end_time.clone(),
        e.time_written.clone(),
        e.zone.map(Zone::label).unwrap_or_default(),
        source.log.tool().to_owned(),
        e.event.to_owned(),
        e.direction.to_owned(),
        e.remote_id.clone(),
        e.remote_name.clone(),
        e.remote_address.clone(),
        e.local_id.clone(),
        e.local_address.clone(),
        e.local_user.clone(),
        source.profile_user.clone().unwrap_or_default(),
        e.authentication.clone(),
        e.connection_type.clone(),
        e.connection_id.clone(),
        e.file.clone(),
        e.file_action.clone(),
        e.detail.clone(),
        e.message.clone(),
        source.log.name().to_owned(),
        source.shown.clone(),
        e.line.to_string(),
        e.problems.join("; "),
    ]
}

/// A value, or `null` when it is empty.
fn text(value: &str) -> Json {
    if value.is_empty() {
        Json::Null
    } else {
        json!(value)
    }
}

fn json_record(source: &Source, e: &Event) -> Json {
    json!({
        "Time": text(&e.time),
        "EndTime": text(&e.end_time),
        "TimeWritten": text(&e.time_written),
        "TimeZone": e.zone.map(Zone::label),
        "Tool": source.log.tool(),
        "EventType": e.event,
        "Direction": text(e.direction),
        "RemoteID": text(&e.remote_id),
        "RemoteName": text(&e.remote_name),
        "RemoteAddress": text(&e.remote_address),
        "LocalID": text(&e.local_id),
        "LocalAddress": text(&e.local_address),
        "LocalUser": text(&e.local_user),
        "ProfileUser": source.profile_user,
        "Authentication": text(&e.authentication),
        "ConnectionType": text(&e.connection_type),
        "ConnectionID": text(&e.connection_id),
        "File": text(&e.file),
        "FileAction": text(&e.file_action),
        "Detail": text(&e.detail),
        "Message": e.message,
        "Log": source.log.name(),
        "SourceFile": source.shown,
        "Line": e.line,
        "Problems": e.problems,
    })
}

/// Where the records go, written one file at a time.
enum Records {
    Csv(Box<csv::Writer<Box<dyn Write>>>),
    /// Pretty JSON objects when `true`, else one object per line.
    Json(Box<dyn Write>, bool),
}

impl Records {
    /// A CSV gets its header now, so that it has one also without records.
    fn new(out: Box<dyn Write>, output_type: RemoteAccessOutputType) -> io::Result<Self> {
        Ok(match output_type {
            RemoteAccessOutputType::Csv => {
                let mut csv = csv::Writer::from_writer(out);
                csv.write_record(crate::output_schema::labels(CSV_HEADER.iter().copied())?)?;
                Records::Csv(Box::new(csv))
            }
            RemoteAccessOutputType::Json => Records::Json(out, true),
            RemoteAccessOutputType::Jsonl => Records::Json(out, false),
        })
    }

    fn write(&mut self, source: &Source, events: &[Event]) -> io::Result<()> {
        for event in events {
            match self {
                Records::Csv(csv) => csv.write_record(csv_row(source, event))?,
                Records::Json(out, pretty) => {
                    crate::output_schema::write_json(
                        &mut *out,
                        &json_record(source, event),
                        *pretty,
                    )?;
                    out.write_all(b"\n")?;
                }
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
    /// Logs read.
    logs: usize,
    not_logs: usize,
    unreadable: usize,
    tools: BTreeMap<&'static str, usize>,
    events: BTreeMap<&'static str, usize>,
    remote_ids: BTreeMap<String, usize>,
    remote_addresses: BTreeMap<String, usize>,
    files: BTreeMap<String, usize>,
    /// Non-blank lines in no format the logs are known to write.
    other_lines: usize,
    untimed: usize,
}

impl Stats {
    fn count(&mut self, source: &Source, parsed: &Parsed) {
        self.logs += 1;
        *self.tools.entry(source.log.tool()).or_default() += 1;
        self.other_lines += parsed.other_lines;
        for e in parsed.events.iter().filter(|e| e.event != LINE) {
            *self.events.entry(e.event).or_default() += 1;
            let tool = source.log.tool();
            if !e.remote_id.is_empty() {
                *self
                    .remote_ids
                    .entry(format!("{tool} {}", e.remote_id))
                    .or_default() += 1;
            }
            if !e.remote_address.is_empty() {
                *self
                    .remote_addresses
                    .entry(format!("{tool} {}", e.remote_address))
                    .or_default() += 1;
            }
            if !e.file.is_empty() && e.event == "FileTransfer" {
                *self.files.entry(format!("{tool} {}", e.file)).or_default() += 1;
            }
            if e.time.is_empty() {
                self.untimed += 1;
            }
        }
    }
}

fn counts<K: std::fmt::Display>(map: &BTreeMap<K, usize>) -> String {
    map.iter()
        .map(|(k, n)| format!("{k}: {}", fmt_num(*n)))
        .collect::<Vec<_>>()
        .join(", ")
}

fn print_list(title: &str, map: &BTreeMap<String, usize>, no_color: bool) {
    if map.is_empty() {
        return;
    }
    p(None, "", true);
    p(JunteiColor::Orange.rdg(no_color), title, true);
    let mut list: Vec<(&str, usize)> = map.iter().map(|(k, v)| (k.as_str(), *v)).collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    for (name, n) in list.iter().take(MAX_PRINTED_VALUES) {
        p(None, &format!("  {name} ({})", fmt_num(*n)), true);
    }
    if list.len() > MAX_PRINTED_VALUES {
        p(
            None,
            &format!("  … and {} more", fmt_num(list.len() - MAX_PRINTED_VALUES)),
            true,
        );
    }
}

fn print_summary(stats: &Stats, no_color: bool) {
    p(JunteiColor::Green.rdg(no_color), "Results Summary:", true);
    p_label(
        no_color,
        "Logs parsed: ",
        &if stats.logs == 0 {
            "0".to_owned()
        } else {
            format!("{} ({})", fmt_num(stats.logs), counts(&stats.tools))
        },
    );
    if stats.not_logs > 0 {
        p_label(
            no_color,
            "Not in a known log format: ",
            &fmt_num(stats.not_logs),
        );
    }
    if stats.unreadable > 0 {
        p_label(no_color, "Could not read: ", &fmt_num(stats.unreadable));
    }
    let total: usize = stats.events.values().sum();
    p_label(
        no_color,
        "Events: ",
        &if total == 0 {
            "0".to_owned()
        } else {
            format!("{} ({})", fmt_num(total), counts(&stats.events))
        },
    );
    if stats.untimed > 0 {
        p_label(
            no_color,
            "Records without a usable timestamp: ",
            &fmt_num(stats.untimed),
        );
    }
    if stats.other_lines > 0 {
        p_label(
            no_color,
            "Lines continuing another line or in no known format: ",
            &fmt_num(stats.other_lines),
        );
    }
    print_list("Remote IDs:", &stats.remote_ids, no_color);
    print_list("Remote addresses:", &stats.remote_addresses, no_color);
    print_list("Files transferred:", &stats.files, no_color);
    p(None, "", true);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source(path: &str) -> Source {
        let path = PathBuf::from(path);
        let log = log_of(&path).unwrap();
        Source::new(path.clone(), path.display().to_string(), log)
    }

    #[test]
    fn logs_are_recognized_by_name_and_folder() {
        for (path, log) in [
            (
                "C/ProgramData/AnyDesk/connection_trace.txt",
                Kind::AnyDeskConnections,
            ),
            (
                "C/ProgramData/AnyDesk/file_transfer_trace.txt",
                Kind::AnyDeskFileTransfers,
            ),
            ("C/ProgramData/AnyDesk/ad_svc.trace", Kind::AnyDeskTrace),
            (
                "C/Users/a/AppData/Roaming/AnyDesk/ad.trace",
                Kind::AnyDeskTrace,
            ),
            (
                "C/Users/a/AppData/Roaming/AnyDesk/ad_msi/ad_msi.trace",
                Kind::AnyDeskTrace,
            ),
            (
                "C/Users/a/AppData/Roaming/AnyDesk/ad.trace.old",
                Kind::AnyDeskTrace,
            ),
            ("home/a/.anydesk/anydesk.trace", Kind::AnyDeskTrace),
            ("var/log/anydesk_ad_abc.trace", Kind::AnyDeskTrace),
            (
                "home/a/.anydesk_ad_abc/anydesk_ad_abc.trace",
                Kind::AnyDeskTrace,
            ),
            (
                "C/Program Files/TeamViewer/Connections_incoming.txt",
                Kind::TeamViewerIncoming,
            ),
            (
                "C/Users/a/AppData/Roaming/TeamViewer/Connections.txt",
                Kind::TeamViewerOutgoing,
            ),
            (
                "C/Program Files/TeamViewer/TeamViewer15_Logfile.log",
                Kind::TeamViewerLog,
            ),
            (
                "C/Program Files/TeamViewer/TeamViewer15_Logfile_OLD.log",
                Kind::TeamViewerLog,
            ),
            (
                r"C:\Program Files (x86)\Splashtop\Splashtop Remote\Server\log\SPLog.txt",
                Kind::SplashtopLog,
            ),
            ("Splashtop/FTCLog.txt", Kind::SplashtopFileTransfers),
            (
                "C/Windows/ServiceProfiles/LocalService/AppData/Roaming/RustDesk/log/server/RustDesk_rCURRENT.log",
                Kind::RustDeskLog,
            ),
        ] {
            assert_eq!(log_of(Path::new(path)), Some(log), "{path}");
        }
        for path in [
            "C/Users/a/Documents/connections.txt",
            "C/Windows/Temp/admin.trace",
            "C/Users/a/Documents/anydesk_notes.trace",
            "C/Users/a/Documents/adobe.trace.old",
            "C/Program Files/TeamViewer/TeamViewerOutlookAddIn_Logfile.log",
            "C/Program Files/TeamViewer/TVNetwork.log",
            "C/Windows/Logs/CBS/CBS.log",
            "C/Users/a/AppData/Roaming/AnyDesk/user.conf",
            "C/Users/a/AppData/Roaming/AnyDesk/chat/x.txt",
            "",
        ] {
            assert_eq!(log_of(Path::new(path)), None, "{path}");
        }
    }

    #[test]
    fn profile_users_come_from_the_folder_above_appdata() {
        let user = |p: &str| profile_user(&parts(Path::new(p)));
        // Evidence stored in the examiner's own profile: the nearest AppData is the evidence's.
        assert_eq!(
            user("C/Users/examiner/AppData/Local/Temp/case/HOST1/C/Windows/ServiceProfiles/LocalService/AppData/Roaming/RustDesk/log/a.log")
                .as_deref(),
            Some("LocalService")
        );
        assert!(!in_unix_anydesk_folder(&parts(Path::new(
            "home/examiner/.anydesk-cases/HOST1/C/ProgramData/AnyDesk/connection_trace.txt"
        ))));
        assert!(in_unix_anydesk_folder(&parts(Path::new(
            "etc/anydesk/connection_trace.txt"
        ))));
        assert!(in_unix_anydesk_folder(&parts(Path::new(
            "home/u/.anydesk_ad_abc/connection_trace.txt"
        ))));
        assert_eq!(
            user("C/Users/lab/AppData/Roaming/AnyDesk/ad.trace").as_deref(),
            Some("lab")
        );
        assert_eq!(
            user("C/Windows/ServiceProfiles/LocalService/AppData/Roaming/RustDesk/log/a.log")
                .as_deref(),
            Some("LocalService")
        );
        assert_eq!(
            user("home/parallels/.anydesk/anydesk.trace").as_deref(),
            Some("parallels")
        );
        assert_eq!(user("C/ProgramData/AnyDesk/ad_svc.trace"), None);
    }

    #[test]
    fn utf16_without_a_byte_order_mark_is_recognized() {
        let text = "Incoming    2026-10-31, 03:25    User    1000000002    1000000002\r\n";
        let utf16: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
        assert_eq!(decode(&utf16), (text.to_owned(), None));
        assert_eq!(decode(text.as_bytes()), (text.to_owned(), None));
        let (_, problem) = decode(b"Incoming \xff\xfe\xfd");
        assert!(problem.is_some());
    }

    #[test]
    fn offsets_are_read_from_teamviewer_and_rustdesk_spellings() {
        assert_eq!(parse_offset("UTC-8:00"), Some(-8 * 3600));
        assert_eq!(parse_offset("UTC+9:30"), Some(9 * 3600 + 1800));
        assert_eq!(parse_offset("UTC"), Some(0));
        assert_eq!(parse_offset("+01:00"), Some(3600));
        assert_eq!(parse_offset("-03:30"), Some(-(3 * 3600 + 1800)));
        assert_eq!(parse_offset("UTC+25:00"), None);
        assert_eq!(parse_offset("JST"), None);
    }

    #[test]
    fn times_keep_their_precision_and_basis() {
        let date = NaiveDate::from_ymd_opt(2024, 2, 16).unwrap();
        let w = Written::new(date, "06:16:32.444").unwrap();
        assert_eq!(w.time(Zone::Utc), "2024-02-16T06:16:32.444Z");
        assert_eq!(w.time(Zone::Offset(-8 * 3600)), "2024-02-16T14:16:32.444Z");
        assert_eq!(w.time(Zone::Local), "2024-02-16 06:16:32.444");
        assert_eq!(w.time(Zone::NoYear), "");
        assert_eq!(
            Written::new(date, "03:25").unwrap().time(Zone::Utc),
            "2024-02-16T03:25:00Z"
        );
        assert!(Written::new(date, "24:00:00").is_none());
        assert_eq!(Zone::Offset(9 * 3600 + 1800).label(), "+09:30");
        assert_eq!(Zone::Offset(-8 * 3600).label(), "-08:00");
    }

    #[test]
    fn anydesk_connections_on_windows_are_utc_and_on_linux_local() {
        let text = "Incoming    2026-10-31, 03:25    User                             1000000002    1000000002\r\n\
                    Incoming 2022-08-23, 10:23 Passwd 547911884 547911884\r\n\
                    Outgoing    2026-10-30, 23:31    REJECTED                         1000000001    1000000009\r\n";
        let windows = anydesk_connections(
            text,
            &source("C/ProgramData/AnyDesk/connection_trace.txt"),
            false,
        );
        assert_eq!(windows.lines, 3);
        let e = &windows.events;
        assert_eq!(
            (
                e[0].time.as_str(),
                e[0].direction,
                e[0].authentication.as_str(),
                e[0].remote_id.as_str()
            ),
            ("2026-10-31T03:25:00Z", "Incoming", "User", "1000000002")
        );
        assert_eq!(e[1].authentication, "Passwd");
        assert_eq!(
            (e[2].direction, e[2].detail.as_str()),
            ("Outgoing", "second ID 1000000009")
        );
        let linux = anydesk_connections(text, &source("etc/anydesk/connection_trace.txt"), false);
        assert_eq!(linux.events[0].time, "2026-10-31 03:25:00");
        assert_eq!(linux.events[0].zone, Some(Zone::Local));
    }

    #[test]
    fn anydesk_file_transfers_read_both_layouts() {
        let text = "File Manager\t2026-10-31, 03:28\tstart \tdownload\t'kd_upload_to_windows.txt' (~0 B out of 16.29 KiB)\n\
                    Clipboard\t\t2025-01-01, 13:37\tfinish\tupload  \t'a b.exe' (~4.20 MiB out of 4.20 MiB)\n\
                    garbage\n";
        let parsed = anydesk_file_transfers(
            text,
            &source("C/ProgramData/AnyDesk/file_transfer_trace.txt"),
            false,
        );
        assert_eq!((parsed.lines, parsed.other_lines), (2, 1));
        let e = &parsed.events[0];
        assert_eq!(e.time, "2026-10-31T03:28:00Z");
        assert_eq!(e.file, "kd_upload_to_windows.txt");
        assert_eq!(e.file_action, "download start");
        assert_eq!(e.detail, "File Manager; ~0 B out of 16.29 KiB");
        assert_eq!(parsed.events[1].file, "a b.exe");
        assert_eq!(parsed.events[1].file_action, "upload finish");
    }

    #[test]
    fn anydesk_trace_events_carry_the_ids_and_addresses() {
        let text = "\
info 2022-09-28 12:38:44.228       lsvc   9952   9944    2            anynet.connection_mgr - New user data. Client-ID: 294433414.\n\
info 2022-09-28 12:39:26.845       lsvc   9952   9944   21                anynet.any_socket - Client-ID: 442226597 (FPR: 8e28a2a25b30).\n\
info 2022-09-28 12:39:26.845       lsvc   9952   9944   21                anynet.any_socket - Logged in from 203.0.113.21:59562 on relay 80e496c0. \n\
 * * * * * * * * * * * * * * * * * *\n\
   info 2025-09-21 23:51:13.504         ad   main   7625   7625                                  main - * AnyDesk Linux Startup *\n\
info 2024-04-19 08:01:02.003       back   5180   5432                   app.backend_session - Incoming session request: wctf24 (1234567890)\n\
info 2024-04-19 08:01:09.003       back   5180   5432                   app.backend_session - Remote OS: Windows, Connection flags: direct paid 3 4 \n\
info 2024-04-19 08:02:00.003      front   6252    496                      app.prepare_task - Preparing files in 'C:\\Users\\lab\\Downloads'.\n\
info 2026-10-31 03:31:40.001       gsvc   1234   5678   12                      app.session - Session closed by remote side: desk_rt_rejected.\n\
warning 2026-10-31 03:20:00.001    gsvc   1234   5678   12                      app.session - Passphrase not accepted.\n\
info 2024-04-19 08:00:00.000       main   1  2                                     main - Command Line params: \"C:\\AnyDesk.exe\" --set-password _full_access\n";
        let parsed = anydesk_trace(text, false);
        assert_eq!(parsed.lines, 10);
        assert_eq!(parsed.other_lines, 1);
        let kinds: Vec<&str> = parsed.events.iter().map(|e| e.event).collect();
        assert_eq!(
            kinds,
            [
                "LocalID",
                "RemoteID",
                "RemoteAddress",
                "SessionRequest",
                "RemoteInfo",
                "FileTransfer",
                "SessionEnd",
                "AuthenticationFailed",
                "CommandLine"
            ]
        );
        let address = &parsed.events[2];
        assert_eq!(address.time, "2022-09-28T12:39:26.845Z");
        assert_eq!(address.remote_address, "203.0.113.21:59562");
        assert_eq!(address.remote_id, "442226597");
        assert_eq!(address.local_id, "294433414");
        assert_eq!(address.detail, "relay 80e496c0");
        let request = &parsed.events[3];
        assert_eq!(
            (request.remote_name.as_str(), request.remote_id.as_str()),
            ("wctf24", "1234567890")
        );
        assert_eq!(parsed.events[5].file, r"C:\Users\lab\Downloads");
        assert_eq!(
            parsed.events[6].detail,
            "closed by remote side: desk_rt_rejected"
        );
        assert!(parsed.events[8].detail.contains("--set-password"));
        // Every line with --all-lines, the banner continuing the line before it.
        let all = anydesk_trace(text, true);
        assert_eq!(all.events.len(), 10);
        assert!(
            all.events[2]
                .message
                .ends_with("* * * * * * * * * * * * * * * * * *")
        );
    }

    #[test]
    fn teamviewer_lists_take_both_layouts() {
        let text = "\n1660360496\tTestUserRedacted\t16-02-2024 14:16:32\t16-02-2024 14:18:36\tIEUser\tRemoteControl\t{b3a4df33-d027-44d5-b50f-4e61115494d4}\t\n";
        let incoming = teamviewer_list(text, true, false);
        let e = &incoming.events[0];
        assert_eq!(
            (
                e.remote_id.as_str(),
                e.remote_name.as_str(),
                e.time.as_str(),
                e.end_time.as_str()
            ),
            (
                "1660360496",
                "TestUserRedacted",
                "2024-02-16T14:16:32Z",
                "2024-02-16T14:18:36Z"
            )
        );
        assert_eq!(
            (
                e.local_user.as_str(),
                e.connection_type.as_str(),
                e.connection_id.as_str()
            ),
            (
                "IEUser",
                "RemoteControl",
                "{b3a4df33-d027-44d5-b50f-4e61115494d4}"
            )
        );
        let text = "1660360496                      20-02-2024 13:10:33             20-02-2024 13:11:52             IEUser                          RemoteControl                   {b35110b2-7dc5-4bb9-8d54-ca80953f65f8}";
        let outgoing = teamviewer_list(text, false, false);
        let e = &outgoing.events[0];
        assert_eq!(
            (e.direction, e.remote_name.as_str(), e.local_user.as_str()),
            ("Outgoing", "", "IEUser")
        );
        assert_eq!(e.end_time, "2024-02-20T13:11:52Z");
        let named = teamviewer_list(
            "514162531   James Moriarty    20-08-2025 09:58:25   20-08-2025 10:14:27   Admin   RemoteControl   {7ca6431e-30f6-45e3-9ac6-0ef1e0cecb6a}",
            true,
            false,
        );
        assert_eq!(named.events[0].remote_name, "James Moriarty");
    }

    #[test]
    fn teamviewer_log_times_take_the_start_offset() {
        let text = "\
2024/02/16 06:05:19.349  2136       3688  0   Logger started.\n\
2024/02/16 06:05:19.561  2136       5868 S0   \n\
Start:              2024/02/16 06:05:19.548 (UTC-8:00)\n\
ID:                 1660388656\n\
2024/02/16 06:16:32.444  2216       2492 S0   CommandHandlerRouting[2]::CreatePassiveSession(): incoming session via gb-man-anx-r001.router.teamviewer.com, protocol Tcp\n\
2024/02/16 06:16:47.388  2216       2488 S0   CPersistentParticipantManager::AddParticipant: [1660388656,126302903] type=3 name=MSEDGEWIN10\n\
2024/02/16 06:16:47.413  2216       2488 S0   CPersistentParticipantManager::AddParticipant: [1660360496,115469523] type=6 name=TestAccountRedacted\n\
2024/02/16 06:17:00.000  2216       2488 S0   UDPv4: punch received a=192.0.2.213:55408: (*)\n\
2025/08/20 10:12:07.902 1052 5128 G1 Send file C:\\Windows\\Temp\\x.pdf\n\
2024/02/16 06:18:36.100  2216       2488 S0   CPersistentParticipantManager::RemoveParticipant: [1660360496,115469523]\n\
2024/02/16 06:18:36.136  1084       1436 D1   SessionManagerDesktop::SessionTerminate: removing session with tvsessionprotocol::TVSessionID = 126302903\n\
2025/08/20 10:14:27.585 2804 3076 S0 Net: RoutingSessions: We left session, SLID=2, SessionUUID={d92f133b-846b-45aa-b512-e24ccd7a84b4}\n";
        let parsed = teamviewer_log(text, false);
        let kinds: Vec<&str> = parsed.events.iter().map(|e| e.event).collect();
        assert_eq!(
            kinds,
            [
                "SessionRequest",
                "Participant",
                "Participant",
                "RemoteAddress",
                "FileTransfer",
                "ParticipantRemoved",
                "SessionEnd",
                "SessionEnd"
            ]
        );
        let request = &parsed.events[0];
        assert_eq!(request.time, "2024-02-16T14:16:32.444Z");
        assert_eq!(request.zone, Some(Zone::Offset(-8 * 3600)));
        assert_eq!(request.local_id, "1660388656");
        // This computer's participant is not the other side.
        assert_eq!(
            (
                parsed.events[1].local_id.as_str(),
                parsed.events[1].remote_id.as_str()
            ),
            ("1660388656", "")
        );
        let remote = &parsed.events[2];
        assert_eq!(
            (remote.remote_id.as_str(), remote.remote_name.as_str()),
            ("1660360496", "TestAccountRedacted")
        );
        assert_eq!(parsed.events[3].remote_address, "192.0.2.213:55408");
        assert_eq!(
            (
                parsed.events[4].file.as_str(),
                parsed.events[4].file_action.as_str()
            ),
            (r"C:\Windows\Temp\x.pdf", "send")
        );
        assert_eq!(parsed.events[5].remote_id, "1660360496");
        assert_eq!(
            parsed.events[7].connection_id,
            "{d92f133b-846b-45aa-b512-e24ccd7a84b4}"
        );
        // Without a Start line, the time stays local.
        let local = teamviewer_log(
            "2015/09/16 19:13:26.716    31    32 GX0   Trying connection to 149766676, mode = 1\n",
            false,
        );
        assert_eq!(local.events[0].time, "2015-09-16 19:13:26.716");
        assert_eq!(
            (
                local.events[0].remote_id.as_str(),
                local.events[0].detail.as_str()
            ),
            ("149766676", "mode = 1")
        );
    }

    #[test]
    fn splashtop_logs_have_no_year_but_transfers_do() {
        let text = "\
<1>Sep  1 11:40:53 [SM_04020]:[Auth-L] ok, client (mechant_host) can connect to AV server\n\
<1>Sep  1 11:40:53 [SM_04020]:[CoreMgr] disp name john doe\n\
<1>Sep  1 11:40:58 [AP_07144]:[Banner] Got client 1 public IP 203.0.113.231\n\
<1>Jul14 15:15:38.195 SM_03280[Network] *** client connected from 10.199.5.133, type 1 ***\n\
<1>Jul14 15:15:38.644 SM_03280[Network] [SRF-S][Server] client connected from 127.0.0.1 (2), 288\n\
<1>Jul14 15:17:30.766 SM_03280[FTCnnel] OnUploadFileCPRequest 1, 1 =>{\"fileID\":\"353841253\",\"fileName\":\"NOTE.txt\",\"fileSize\":\"34\",\"remotesessionFTC\":1,\"request\":\"uploadFile\"}\n\
<1>Jul14 15:18:31.188 SF_05940[Environ] Recv disconnect from client:2\n";
        let parsed = splashtop_log(text, false);
        assert_eq!(parsed.lines, 7);
        let kinds: Vec<&str> = parsed.events.iter().map(|e| e.event).collect();
        assert_eq!(
            kinds,
            [
                "Authentication",
                "RemoteInfo",
                "RemoteAddress",
                "RemoteAddress",
                "FileTransfer",
                "SessionEnd"
            ]
        );
        let e = &parsed.events[0];
        assert_eq!(
            (e.time.as_str(), e.time_written.as_str()),
            ("", "Sep  1 11:40:53")
        );
        assert_eq!(e.remote_name, "mechant_host");
        assert_eq!(parsed.events[2].remote_address, "203.0.113.231");
        assert_eq!(parsed.events[3].remote_address, "10.199.5.133");
        assert_eq!(
            (
                parsed.events[4].file.as_str(),
                parsed.events[4].detail.as_str()
            ),
            ("NOTE.txt", "34 bytes")
        );
        let ftc = splashtop_file_transfers(
            "2022-09-01 11:42:14 C:\\\\Users\\\\lab\\\\Desktop\\\\mechant.7z 0.0 KB Upload Completed john doe (203.0.113.231)\n",
            false,
        );
        let e = &ftc.events[0];
        assert_eq!(e.time, "2022-09-01 11:42:14");
        assert_eq!(e.file, r"C:\\Users\\lab\\Desktop\\mechant.7z");
        assert_eq!(
            (
                e.file_action.as_str(),
                e.remote_name.as_str(),
                e.remote_address.as_str(),
                e.detail.as_str()
            ),
            ("upload completed", "john doe", "203.0.113.231", "0.0 KB")
        );
    }

    #[test]
    fn rustdesk_lines_carry_their_offset() {
        let text = "\
[2025-01-01 14:04:08.350802 +01:00] DEBUG [src\\server\\connection.rs:983] #1362 Connection opened from 192.0.2.4:6074.\n\
[2025-01-01 14:10:00.000001 +01:00] INFO [src\\server\\connection.rs:5625] #1362 Connection closed: Closed manually by the peer\n";
        let parsed = rustdesk_log(text, false);
        let e = &parsed.events[0];
        assert_eq!(e.time, "2025-01-01T13:04:08.350802Z");
        assert_eq!(
            (e.remote_address.as_str(), e.connection_id.as_str()),
            ("192.0.2.4:6074", "#1362")
        );
        assert_eq!(parsed.events[1].event, "SessionEnd");
        assert_eq!(parsed.events[1].detail, "Closed manually by the peer");
    }

    #[test]
    fn atera_and_screenconnect_files_are_recognized() {
        for (path, log) in [
            (
                r"C:\Program Files\ATERA Networks\AteraAgent\Packages\AgentPackageRunCommandInteractive\log.txt",
                Kind::AteraPackageLog,
            ),
            (
                "C/Program Files/ATERA Networks/AteraAgent/Agent/Packages/AgentPackageInternalPoller/log.txt",
                Kind::AteraPackageLog,
            ),
            (
                "C/ProgramData/ScreenConnect Client (429d9ba6e9123fb4)/user.config",
                Kind::ScreenConnectConfig,
            ),
            (
                "C/Windows/SysWOW64/config/systemprofile/AppData/Local/ScreenConnect Client (429d9ba6e9123fb4)/user.config",
                Kind::ScreenConnectConfig,
            ),
        ] {
            assert_eq!(log_of(Path::new(path)), Some(log), "{path}");
        }
        for path in [
            "C/Users/a/Documents/log.txt",
            "C/Program Files/ATERA Networks/AteraAgent/Packages/log.txt",
            "C/Users/a/AppData/Local/mRemoteNG/user.config",
        ] {
            assert_eq!(log_of(Path::new(path)), None, "{path}");
        }
    }

    #[test]
    fn atera_dates_follow_the_order_the_file_shows() {
        // Year first (a Japanese computer): no ambiguity.
        let ja = "\
2022/12/27 16:21:30 Command: whoami\n\
2022/12/27 16:21:30 readBytesLength - 1\n\
2022/12/27 16:21:30 ReadStreamOutputAndWrite Message: nt authority\\system\n";
        let parsed = atera_log(ja, false);
        assert_eq!(parsed.lines, 3);
        let kinds: Vec<&str> = parsed.events.iter().map(|e| e.event).collect();
        assert_eq!(kinds, ["Command", "CommandOutput"]);
        assert_eq!(parsed.events[0].time, "2022-12-27 16:21:30");
        assert_eq!(parsed.events[0].detail, "whoami");
        assert_eq!(parsed.events[0].zone, Some(Zone::Local));
        assert_eq!(parsed.events[1].detail, r"nt authority\system");
        // Day first (a French computer): the 31st decides.
        let fr = "\
31/08/2022 17:02:11 WorkingDirectory C:\\Windows\\system32\n\
01/09/2022 11:27:48 Command: whoami\n";
        assert_eq!(date_order(fr), DateOrder::DayFirst);
        let parsed = atera_log(fr, false);
        assert_eq!(parsed.events[0].event, "WorkingDirectory");
        assert_eq!(parsed.events[0].file, r"C:\Windows\system32");
        assert_eq!(parsed.events[1].time, "2022-09-01 11:27:48");
        // Month first with a 12-hour clock (a US computer).
        let us = "8/31/2022 4:02:11 PM Command: dir\n9/1/2022 12:05:00 AM Command: whoami\n";
        assert_eq!(date_order(us), DateOrder::MonthFirst);
        let parsed = atera_log(us, false);
        assert_eq!(parsed.events[0].time, "2022-08-31 16:02:11");
        assert_eq!(parsed.events[1].time, "2022-09-01 00:05:00");
        assert_eq!(parsed.events[1].time_written, "9/1/2022 12:05:00 AM");
        // No day after the 12th: the date is kept as written, without a Time.
        let unknown = atera_log("01/09/2022 11:27:48 Command: whoami\n", false);
        assert_eq!(unknown.events[0].time, "");
        assert!(unknown.events[0].problems[0].contains("day and month order is not known"));
        assert_eq!(unknown.events[0].time_written, "01/09/2022 11:27:48");
    }

    #[test]
    fn screenconnect_settings_give_relays_and_the_send_folder() {
        let text = r#"<?xml version="1.0" encoding="utf-8"?>
<configuration>
    <userSettings>
        <ScreenConnect.ClientSettings>
            <setting name="HostToAddressMap" serializeAs="String">
                <value>instance-abc123-relay.screenconnect.com=192.0.2.15-638446237770000000,relay.example.net=198.51.100.7</value>
            </setting>
            <setting name="SendFilesDirectory" serializeAs="String">
                <value>C:\Users\lab\Documents\Q&amp;A</value>
            </setting>
            <setting name="ConsentLevel" serializeAs="String">
                <value />
            </setting>
        </ScreenConnect.ClientSettings>
    </userSettings>
</configuration>
"#;
        let parsed = screenconnect_config(text, false);
        assert_eq!(parsed.lines, 3);
        let kinds: Vec<&str> = parsed.events.iter().map(|e| e.event).collect();
        assert_eq!(
            kinds,
            ["Setting", "RemoteAddress", "RemoteAddress", "Setting"]
        );
        let relay = &parsed.events[1];
        assert_eq!(
            (
                relay.remote_name.as_str(),
                relay.remote_address.as_str(),
                relay.line
            ),
            ("instance-abc123-relay.screenconnect.com", "192.0.2.15", 5)
        );
        assert_eq!(
            relay.detail,
            "relay; written after the address: 638446237770000000"
        );
        assert_eq!(parsed.events[2].remote_address, "198.51.100.7");
        assert_eq!(parsed.events[2].detail, "relay");
        assert_eq!(parsed.events[3].file, r"C:\Users\lab\Documents\Q&A");
        assert!(
            parsed
                .events
                .iter()
                .all(|e| e.time.is_empty() && e.zone.is_none())
        );
        // Every other setting with --all-lines.
        assert_eq!(screenconnect_config(text, true).events.len(), 5);
        let xml = r#"<setting name="SendFilesDirectory"><value>&lt;a&gt; &#65;&#x42; &bogus;</value></setting>"#;
        assert_eq!(
            screenconnect_config(xml, false).events[0].file,
            "<a> AB &bogus;"
        );
    }

    #[test]
    fn an_examiners_appdata_is_not_the_evidence_profile() {
        for path in [
            "C/Users/examiner/AppData/Local/Temp/case/C/ProgramData/AnyDesk/ad_svc.trace",
            "C/Users/examiner/AppData/Local/Temp/case/C/Program Files/TeamViewer/Connections_incoming.txt",
            "home/examiner/.anydesk-cases/files/ad.trace",
        ] {
            assert_eq!(profile_user(&parts(Path::new(path))), None);
        }
    }

    #[test]
    fn anydesk_utf16le_with_international_filenames_needs_no_bom() {
        let text = "File Manager\t2026-10-31, 03:28\tstart\tdownload\t'調査ファイル顧客名簿一式のコピー.xlsx' (~0 B out of 16.29 KiB)\r\n";
        let data: Vec<_> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
        let (decoded, warning) = decode(&data);
        assert_eq!(warning, None);
        assert_eq!(decoded, text);
        assert_eq!(decode(text.as_bytes()).0, text);
    }

    #[test]
    fn anydesk_does_not_reuse_another_connections_id() {
        let text = "\
info 2025-01-01 00:00:00.001 gsvc 4628 3528 11 anynet.any_socket - Client-ID: 123 (FPR: a123).\n\
info 2025-01-01 00:00:00.001 gsvc 4628 3528 12 anynet.any_socket - Client-ID: 456 (FPR: a456).\n\
info 2025-01-01 00:00:00.001 gsvc  4628  3528 11 anynet.any_socket - Logged in from 192.0.2.1:1 on relay a.\n\
info 2025-01-01 00:00:00.001 gsvc 4628 3528 12 anynet.any_socket - Logged in from 192.0.2.2:2 on relay b.\n\
info 2025-01-01 00:00:05.001 gsvc 4628 3528 12 anynet.any_socket - Logged in from 192.0.2.3:3 on relay c.\n";
        let parsed = anydesk_trace(text, false);
        let ids: Vec<_> = parsed
            .events
            .iter()
            .filter(|e| e.event == "RemoteAddress")
            .map(|e| e.remote_id.as_str())
            .collect();
        assert_eq!(ids, ["123", "456", ""]);
    }

    #[test]
    fn teamviewer_keeps_blank_columns_and_flags_invalid_end_times() {
        let text = "123\tAlex  Tanaka\t16-02-2024 14:16:32\t16-02-2024 14:18:36\t\tRemoteControl\t{a}\t\n\
456\t\t16-02-2024 14:16:32\t\tAdmin\t\t{b}\n\
789\tSam\t16-02-2024 14:16:32\t31-02-2024 14:18:36\tLocal\tRemoteControl\t{c}\n\
123\t01-01-2001 12:00:00\t16-02-2024 14:16:32\ttruncated\tLocal\tRemoteControl\t{d}\n";
        let parsed = teamviewer_list(text, true, false);
        let [a, b, c, d] = parsed.events.as_slice() else {
            panic!("missing rows")
        };
        assert_eq!(a.remote_name, "Alex  Tanaka");
        assert!(a.local_user.is_empty());
        assert_eq!(a.connection_type, "RemoteControl");
        assert_eq!(a.connection_id, "{a}");
        assert!(b.remote_name.is_empty() && b.end_time.is_empty() && b.connection_type.is_empty());
        assert_eq!(b.local_user, "Admin");
        assert_eq!(b.connection_id, "{b}");
        assert!(c.end_time.is_empty() && !c.problems.is_empty());
        assert_eq!(c.local_user, "Local");
        assert_eq!(d.remote_name, "01-01-2001 12:00:00");
        assert_eq!(d.time, "2024-02-16T14:16:32Z");
        assert_eq!(d.local_user, "Local");
        assert!(!d.problems.is_empty());
    }

    #[test]
    fn teamviewer_never_uses_the_end_as_the_start() {
        for (text, incoming) in [
            (
                "123\tAlex\tbad start\t16-02-2024 14:18:36\tLocal\tRemoteControl\t{a}",
                true,
            ),
            (
                "123\t\t16-02-2024 14:18:36\tLocal\tRemoteControl\t{a}",
                false,
            ),
        ] {
            let parsed = teamviewer_list(text, incoming, false);
            let e = &parsed.events[0];
            assert!(e.time.is_empty() && !e.problems.is_empty());
            assert_eq!(e.end_time, "2024-02-16T14:18:36Z");
            assert_eq!(e.local_user, "Local");
        }
        let padded = teamviewer_list(
            "123    16-02-2024 14:16:32    16-02-2024 14:18:36    Local    RemoteControl    {b}",
            true,
            false,
        );
        assert_eq!(padded.events[0].time, "2024-02-16T14:16:32Z");
        assert_eq!(padded.events[0].end_time, "2024-02-16T14:18:36Z");
    }

    #[test]
    fn splashtop_keeps_whole_endpoints_and_does_not_turn_names_into_addresses() {
        let text = "\
<1>Jul14 15:17:30.766 SM_03280[Network] client connected from desktop-01\n\
<1>Jul14 15:17:30.779 SM_03280[Network] client connected from [::1]:1234\n\
<1>Jul14 15:17:30.790 SM_03280[Network] client connected from [2001:db8::1]:1234\n\
<1>Jul14 15:17:30.890 SM_03280[FTCnnel] OnUploadFileCPRequest 1, 1 =>{\"fileName\":\"doc.txt\",\"fileSize\":34}\n";
        let parsed = splashtop_log(text, false);
        assert_eq!(parsed.events.len(), 2);
        assert_eq!(parsed.events[0].remote_address, "[2001:db8::1]:1234");
        assert_eq!(parsed.events[1].detail, "34 bytes");
        let transfers = splashtop_file_transfers(
            "2022-09-01 11:42:14\ttext.txt\t0.0 KB\tUpload\tCompleted\tuser name\t(192.0.2.1)\n\
2022-09-01 11:42:14 other.txt 0.0 KB Upload Completed (192.0.2.2)\n",
            false,
        );
        assert_eq!(transfers.events[0].remote_name, "user name");
        assert_eq!(transfers.events[0].remote_address, "192.0.2.1");
        assert_eq!(transfers.events[1].remote_name, "");
        assert_eq!(transfers.events[1].remote_address, "192.0.2.2");
    }

    #[test]
    fn bad_offsets_do_not_turn_into_assumed_local_times() {
        for text in ["UTC--8:00", "UTC-8:-30", "UTC+-600000:00", "UTC+", ""] {
            assert_eq!(parse_offset(text), None);
        }
        let rust = rustdesk_log(
            "[2025-01-01 14:04:08.350802 +99:88] DEBUG [src/server/connection.rs:983] #1362 Connection opened from 192.0.2.4:6074.",
            false,
        );
        let tv = teamviewer_log(
            "Start: 2024/02/16 06:05:19.548 (UTC+88:00)\n2024/02/16 06:16:32.444 2216 2492 S0 Trying connection to 123",
            false,
        );
        for parsed in [rust, tv] {
            let e = &parsed.events[0];
            assert!(e.time.is_empty() && !e.time_written.is_empty());
            assert!(!e.problems.is_empty());
        }
    }

    #[test]
    fn invalid_atera_dates_cannot_decide_the_rest_of_the_file() {
        let text = "01/09/2022 16:21:30 Command: dir\n98/09/2022 16:21:32 Command: echo\n";
        assert_eq!(date_order(text), DateOrder::Unknown);
        let parsed = atera_log(text, false);
        assert!(
            parsed
                .events
                .iter()
                .all(|e| e.time.is_empty() && !e.problems.is_empty())
        );
        let valid = format!("{text}08/31/2022 16:22:33 Command: dir");
        assert_eq!(date_order(&valid), DateOrder::MonthFirst);
    }

    #[test]
    fn atera_multiline_output_stops_at_the_next_timestamp() {
        let text = "2022/09/01 16:21:30 ReadStreamOutputAndWrite Message: line one\r\n  line two\r\nline three\r\n2022/09/01 16:21:31 internal log\r\nunrelated\r\n2022/09/01 16:21:32 Command: echo\r\n";
        for all in [false, true] {
            let parsed = atera_log(text, all);
            let e = &parsed.events[0];
            assert_eq!(e.detail, "line one\n  line two\nline three");
            assert!(e.message.ends_with("line three"));
            assert_eq!(parsed.events.last().unwrap().line, 6);
        }
    }

    #[test]
    fn screenconnect_reads_active_settings_and_real_addresses_only() {
        let xml = r#"<configuration>
<!-- <setting name="SendFilesDirectory"><value>old</value></setting> -->
<setting serializeAs="String" name="SendFilesDirectory"><value><![CDATA[C:\Lab\A&B]]></value></setting>
<setting name='HostToAddressMap'><value>archived=999.123.2.1,live=[2001:db8::1],second=192.0.2.1-123,third=192.0.2.3.4</value></setting>
</configuration>"#;
        let parsed = screenconnect_config(xml, false);
        assert_eq!(parsed.lines, 2);
        let [folder, map, a, b] = parsed.events.as_slice() else {
            panic!("incorrect relay count")
        };
        assert_eq!(folder.line, 3);
        assert_eq!(folder.file, r"C:\Lab\A&B");
        assert_eq!(map.line, 4);
        assert!(map.message.contains("archived=999.123.2.1"));
        assert_eq!(a.remote_address, "2001:db8::1");
        assert_eq!(b.remote_address, "192.0.2.1");
        assert!(!a.message.contains("second="));
    }

    #[test]
    fn csv_and_json_name_the_same_fields_in_the_same_order() {
        let source = source("C/Users/lab/AppData/Roaming/AnyDesk/ad.trace");
        let event = Event {
            event: "RemoteAddress",
            remote_address: "203.0.113.1:1".into(),
            zone: Some(Zone::Utc),
            problems: vec!["x".into()],
            ..Event::at(3, "line")
        };
        let json = crate::output_schema::to_value(&json_record(&source, &event)).unwrap();
        let keys: Vec<&str> = json
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        let csv = crate::output_schema::labels(CSV_HEADER.iter().copied()).unwrap();
        assert_eq!(keys.len(), csv.len());
        let mut sorted_keys = keys.clone();
        sorted_keys.sort_unstable();
        let mut sorted_csv = csv.clone();
        sorted_csv.sort_unstable();
        assert_eq!(sorted_keys, sorted_csv);
        let cells = csv_row(&source, &event);
        assert_eq!(cells.len(), CSV_HEADER.len());
        assert_eq!(json["ProfileUser"], "lab");
        assert_eq!(json["TimeZone"], "UTC");
        assert_eq!(json["Line"], 3);
        assert_eq!(
            cells[CSV_HEADER.iter().position(|h| *h == "Tool").unwrap()],
            "AnyDesk"
        );
    }
}
