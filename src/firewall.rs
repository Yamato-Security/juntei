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

//! `parse-file firewall`: Windows Firewall's text logs, `pfirewall.log` and the `pfirewall.log.old`
//! Windows renames it to when it reaches its maximum size, in `Windows\System32\LogFiles\Firewall`
//! or at the path an administrator or a policy set. With logging turned on, Windows writes one line
//! per allowed connection and per dropped packet, and an `INFO-EVENTS-LOST` line when it could not
//! keep up.
//!
//! A log starts with a header (`#Version`, `#Software`, `#Time Format`, `#Fields`), and each line is
//! read by the `#Fields` list in force, so the 17 fields of Windows Vista to Windows 10 and the
//! `pid` field Windows 11 adds both work, as does a header repeated later in the file. Fields this
//! command doesn't know are kept in `Details` under their own names. One record per line; `-` (no
//! value) becomes empty. A value that doesn't fit its field is kept as written and reported in
//! `Problems`. The header says the times are local time: they stay as written, without an offset,
//! with `TimeZone` saying so, never shifted by a guess.
//!
//! Lines are streamed, so a log of any size is read in bounded memory.

use crate::cli::{FirewallOptions, FirewallOutputType};
use crate::color::JunteiColor;
use crate::powershell_history::parts;
use crate::progress;
use crate::util::{self, error_msg, fmt_num, p, p_label};
use chrono::{NaiveDate, NaiveTime, Timelike};
use indicatif::ProgressBar;
use serde_json::{Map, Value as Json, json};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

/// Files that could not be read are printed up to this many; the rest are only counted.
const MAX_PRINTED_ERRORS: usize = 20;
/// Values listed per summary list.
const MAX_PRINTED_VALUES: usize = 10;
/// Distinct values a summary list counts; later new values are counted together.
const MAX_COUNTED_VALUES: usize = 100_000;
/// The bytes of a line that are read. Windows' lines are shorter than 200 bytes; the rest of a
/// longer line is skipped and reported.
const MAX_LINE: usize = 8 * 1024;
/// The start of a file that discovery and recognition read for the header.
pub(crate) const HEAD_BYTES: usize = 4096;

/// The field list Windows Vista to Windows 10 write (`#Version: 1.5`). Windows 11 adds `pid`.
const CLASSIC_FIELDS: [&str; 17] = [
    "date", "time", "action", "protocol", "src-ip", "dst-ip", "src-port", "dst-port", "size",
    "tcpflags", "tcpsyn", "tcpack", "tcpwin", "icmptype", "icmpcode", "info", "path",
];
/// The field that comes after `path` in Windows 11's list.
const PID_FIELD: &str = "pid";

/// What a field's value must look like.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Check {
    /// Anything.
    Text,
    /// An IPv4 or IPv6 address.
    Address,
    /// 0 to 65535.
    Port,
    /// An unsigned decimal number.
    Number,
    /// 0 to 255.
    Byte,
    /// TCP flag letters.
    Flags,
}

/// The columns, in output order after `Time` and `TimeZone`: the Windows field each is read from,
/// its name and what its value must look like.
const COLUMNS: [(&str, &str, Check); 16] = [
    ("action", "Action", Check::Text),
    ("protocol", "Protocol", Check::Text),
    ("src-ip", "SourceIP", Check::Address),
    ("src-port", "SourcePort", Check::Port),
    ("dst-ip", "DestinationIP", Check::Address),
    ("dst-port", "DestinationPort", Check::Port),
    ("path", "Direction", Check::Text),
    ("pid", "ProcessID", Check::Number),
    ("size", "Size", Check::Number),
    ("tcpflags", "TcpFlags", Check::Flags),
    ("tcpsyn", "TcpSyn", Check::Number),
    ("tcpack", "TcpAck", Check::Number),
    ("tcpwin", "TcpWin", Check::Number),
    ("icmptype", "IcmpType", Check::Byte),
    ("icmpcode", "IcmpCode", Check::Byte),
    ("info", "Info", Check::Text),
];
const ACTION: usize = 0;
const PROTOCOL: usize = 1;
const SOURCE_IP: usize = 2;
#[cfg(test)]
const DESTINATION_IP: usize = 4;
const DESTINATION_PORT: usize = 5;
const DIRECTION: usize = 6;
const PID: usize = 7;
const INFO: usize = 15;

/// The action of the line Windows writes when its log buffer overflowed; `info` holds the number
/// of lines lost.
const EVENTS_LOST: &str = "INFO-EVENTS-LOST";

// --- discovery -------------------------------------------------------------------------------

/// Windows' own names: `pfirewall.log` and the rotated `pfirewall.log.old`, in any folder.
fn is_log_name(name: &str) -> bool {
    name.eq_ignore_ascii_case("pfirewall.log") || name.eq_ignore_ascii_case("pfirewall.log.old")
}

/// Names whose content is checked for the header: a log at a configured path keeps `.log` (the
/// name Windows' dialog and policies suggest), and its rotated copy ends in `.old`.
fn is_candidate_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    is_log_name(name) || lower.ends_with(".log") || lower.ends_with(".old")
}

/// The files `-d`, `auto-parse` and disk-image staging select by name.
pub(crate) fn is_log_path(path: &Path) -> bool {
    path.file_name()
        .is_some_and(|name| is_log_name(&name.to_string_lossy()))
}

/// Whether the start of a file has the firewall's header: `#Software: Microsoft Windows
/// Firewall`, or a `#Fields` line with the firewall's `action`, `src-ip` and `dst-ip` fields.
pub(crate) fn is_firewall_head(head: &[u8]) -> bool {
    head.split(|b| *b == b'\n').any(|line| {
        let line = trim_line(line);
        if let Some(software) = directive(line, b"Software") {
            software
                .get(..26)
                .is_some_and(|s| s.eq_ignore_ascii_case(b"Microsoft Windows Firewall"))
        } else if let Some(fields) = directive(line, b"Fields") {
            let names: Vec<&[u8]> = fields.split(u8::is_ascii_whitespace).collect();
            ["action", "src-ip", "dst-ip"].iter().all(|wanted| {
                names
                    .iter()
                    .any(|name| name.eq_ignore_ascii_case(wanted.as_bytes()))
            })
        } else {
            false
        }
    })
}

/// A file named like a firewall log, or a `.log` or `.old` file with the firewall's header in its
/// first 4 KiB. Disk-image staging calls [`is_staged_head`] with the head it read.
pub(crate) fn is_directory_input(path: &Path) -> bool {
    let Some(name) = path.file_name().map(|n| n.to_string_lossy()) else {
        return false;
    };
    if is_log_name(&name) {
        return true;
    }
    if !is_candidate_name(&name) {
        return false;
    }
    let mut head = Vec::new();
    File::open(path)
        .and_then(|f| f.take(HEAD_BYTES as u64).read_to_end(&mut head))
        .is_ok()
        && is_firewall_head(&head)
}

/// Disk-image staging: a `.log` or `.old` file whose first bytes have the firewall's header.
pub(crate) fn is_staged_head(name: &str, head: &[u8]) -> bool {
    is_candidate_name(name) && is_firewall_head(head)
}

/// One log to read.
struct Source {
    path: PathBuf,
    /// Named `pfirewall.log` or `pfirewall.log.old`: read also without a header when its lines
    /// look like the firewall's.
    named: bool,
    /// `SourceFile`: the path below the input directory with `/` between its names, or the name
    /// of a file given with `-f`. Never an absolute path.
    shown: String,
}

impl Source {
    fn new(path: PathBuf, shown: String) -> Self {
        Self {
            named: is_log_path(&path),
            path,
            shown,
        }
    }
}

/// The logs under `dir`, in path order.
fn find_logs(dir: &Path) -> Vec<Source> {
    util::find_files(dir, is_candidate_name)
        .into_iter()
        .filter(|path| is_directory_input(path))
        .map(|path| {
            let shown = parts(path.strip_prefix(dir).unwrap_or(&path)).join("/");
            Source::new(path, shown)
        })
        .collect()
}

// --- lines ---------------------------------------------------------------------------------

/// A line without its line break, padding NULs and surrounding white space.
fn trim_line(line: &[u8]) -> &[u8] {
    let start = line
        .iter()
        .position(|b| *b != 0 && !b.is_ascii_whitespace())
        .unwrap_or(line.len());
    let line = &line[start..];
    let line = line.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(line);
    let end = line
        .iter()
        .rposition(|b| *b != 0 && !b.is_ascii_whitespace())
        .map_or(0, |i| i + 1);
    &line[..end]
}

/// The value of a header line `#<name>: <value>`, the name in any case.
fn directive<'a>(line: &'a [u8], name: &[u8]) -> Option<&'a [u8]> {
    let rest = line.strip_prefix(b"#")?;
    let (key, value) = rest.split_at_checked(rest.iter().position(|b| *b == b':')?)?;
    key.trim_ascii()
        .eq_ignore_ascii_case(name)
        .then(|| value[1..].trim_ascii())
}

/// Whether a line starts like a firewall record: `YYYY-MM-DD HH:MM:SS <action>`.
fn looks_like_record(line: &[u8]) -> bool {
    let mut words = line
        .split(u8::is_ascii_whitespace)
        .filter(|w| !w.is_empty());
    let (Some(date), Some(time), Some(action)) = (words.next(), words.next(), words.next()) else {
        return false;
    };
    let shape = |word: &[u8], pattern: &[u8]| {
        word.len() == pattern.len()
            && word.iter().zip(pattern).all(|(b, p)| {
                if *p == b'9' {
                    b.is_ascii_digit()
                } else {
                    b == p
                }
            })
    };
    shape(date, b"9999-99-99")
        && shape(time, b"99:99:99")
        && [
            "ALLOW",
            "DROP",
            "OPEN",
            "CLOSE",
            "OPEN-INBOUND",
            EVENTS_LOST,
        ]
        .iter()
        .any(|a| action.eq_ignore_ascii_case(a.as_bytes()))
}

/// A rotated log can start in the middle of a record. Look for an intact record in the
/// prefix, but don't treat an unrelated log as firewall evidence just because it has a date.
fn headerless_log(head: &[u8]) -> bool {
    head.split(|b| matches!(b, b'\n' | 0))
        .map(trim_line)
        .any(looks_like_record)
}

/// Keep a bounded prefix, with room for CR and one byte to detect truncation. NUL runs can
/// span several input buffers. Keep one separator between records, ignoring leading padding.
fn next_line(reader: &mut impl BufRead, buf: &mut Vec<u8>) -> io::Result<bool> {
    buf.clear();
    let mut any = false;
    loop {
        let available = match reader.fill_buf() {
            Ok(available) => available,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        if available.is_empty() {
            return Ok(any);
        }
        any = true;
        let (chunk, end) = match memchr::memchr(b'\n', available) {
            Some(i) => (&available[..i], Some(i + 1)),
            None => (available, None),
        };
        let room = MAX_LINE + 2 - buf.len();
        if room > 0 {
            if memchr::memchr(0, chunk).is_none() {
                buf.extend_from_slice(&chunk[..chunk.len().min(room)]);
            } else {
                for &byte in chunk {
                    if byte == 0 && (buf.is_empty() || buf.last() == Some(&0)) {
                        continue;
                    }
                    buf.push(byte);
                    if buf.len() == MAX_LINE + 2 {
                        break;
                    }
                }
            }
        }
        let used = end.unwrap_or(available.len());
        reader.consume(used);
        if end.is_some() {
            return Ok(true);
        }
    }
}

// --- header ----------------------------------------------------------------------------------

/// The zone of the times, from `#Time Format`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Zone {
    Local,
    Utc,
    Unknown,
}

impl Zone {
    fn label(self) -> &'static str {
        match self {
            Zone::Local => "Local",
            Zone::Utc => "UTC",
            Zone::Unknown => "Unknown",
        }
    }
}

/// Where a field's value goes.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Slot {
    Date,
    Time,
    /// An index into [`COLUMNS`].
    Column(usize),
    /// A field this command doesn't know, or a field named twice: `Details` under this name.
    Other(String),
}

/// A `#Fields` list.
#[derive(Clone, Debug)]
struct Layout {
    /// Counts also reserve names used by a custom header when assigning surplus values.
    counts: BTreeMap<String, usize>,
    slots: Vec<Slot>,
    /// Problems of the list itself, given to every record it reads.
    problems: Vec<String>,
}

impl Layout {
    fn new(fields: &str) -> Self {
        let mut slots = Vec::with_capacity(CLASSIC_FIELDS.len() + 1);
        let mut problems = Vec::new();
        let mut counts = BTreeMap::<String, usize>::new();
        for name in fields.split_ascii_whitespace() {
            let lower = name.to_ascii_lowercase();
            let count = counts.entry(lower.clone()).or_default();
            *count += 1;
            if *count > 1 {
                if *count == 2 {
                    problems.push(format!("The #Fields line names {name} more than once"));
                }
                slots.push(Slot::Other(format!("{name} ({count})")));
                continue;
            }
            slots.push(match lower.as_str() {
                "date" => Slot::Date,
                "time" => Slot::Time,
                _ => COLUMNS
                    .iter()
                    .position(|(field, _, _)| *field == lower)
                    .map_or_else(|| Slot::Other(name.to_owned()), Slot::Column),
            });
        }
        if !slots.contains(&Slot::Date) || !slots.contains(&Slot::Time) {
            problems.push("The #Fields line has no date or no time field".into());
        }
        Self {
            counts,
            slots,
            problems,
        }
    }

    /// Windows' list for a line without a `#Fields` line before it: Windows 11's when the line
    /// has its 18 values, else that of Windows Vista to Windows 10.
    fn default_for(values: usize) -> &'static Self {
        static CLASSIC: LazyLock<Layout> = LazyLock::new(|| Layout::new(&CLASSIC_FIELDS.join(" ")));
        static WITH_PID: LazyLock<Layout> =
            LazyLock::new(|| Layout::new(&format!("{} {PID_FIELD}", CLASSIC_FIELDS.join(" "))));
        if values == CLASSIC_FIELDS.len() + 1 {
            &WITH_PID
        } else {
            &CLASSIC
        }
    }
}

/// The header lines in force.
struct Header {
    layout: Option<Layout>,
    zone: Zone,
    /// Why the zone is unknown when the header named a time format this command doesn't know.
    zone_problem: Option<String>,
    version: Option<String>,
}

impl Header {
    fn new() -> Self {
        Self {
            layout: None,
            zone: Zone::Unknown,
            zone_problem: None,
            version: None,
        }
    }

    /// Take a `#` line; other comment lines are skipped.
    fn read(&mut self, line: &str) {
        let bytes = line.as_bytes();
        if let Some(value) = directive(bytes, b"Fields") {
            self.layout = (!value.is_empty()).then(|| Layout::new(&String::from_utf8_lossy(value)));
        } else if let Some(value) = directive(bytes, b"Time Format") {
            let value = String::from_utf8_lossy(value);
            (self.zone, self.zone_problem) = if value.eq_ignore_ascii_case("local") {
                (Zone::Local, None)
            } else if value.eq_ignore_ascii_case("utc") || value.eq_ignore_ascii_case("gmt") {
                (Zone::Utc, None)
            } else {
                (
                    Zone::Unknown,
                    Some(format!(
                        "The header's time format is {:?}, which this command doesn't know: the zone of the times is unknown",
                        value.chars().take(64).collect::<String>()
                    )),
                )
            };
        } else if let Some(value) = directive(bytes, b"Version") {
            // A new log header starts a separate clock and field list. A missing directive
            // must never inherit a previous segment's UTC designation or column order.
            *self = Self::new();
            self.version = Some(String::from_utf8_lossy(value).chars().take(32).collect());
        }
    }
}

// --- records -------------------------------------------------------------------------------

/// One record: a log line.
#[derive(Clone, Debug, Default)]
struct Record {
    /// `YYYY-MM-DD HH:MM:SS` as written (local or unknown zone), or RFC 3339 UTC.
    time: String,
    zone: &'static str,
    columns: [String; COLUMNS.len()],
    /// Fields this command doesn't know, and values beyond the field list, in order.
    details: Vec<(String, String)>,
    line: u64,
    /// One-based position when a physical line contains multiple NUL-separated parts.
    line_part: Option<usize>,
    problems: Vec<String>,
}

impl Record {
    fn column(&self, index: usize) -> &str {
        &self.columns[index]
    }

    /// `Details` in the CSV: `name: value` in the order written.
    fn details_text(&self) -> String {
        self.details
            .iter()
            .map(|(name, value)| format!("{name}: {value}"))
            .collect::<Vec<_>>()
            .join("; ")
    }

    fn details_json(&self) -> Json {
        let mut map = Map::new();
        for (name, value) in &self.details {
            map.insert(name.clone(), json!(value));
        }
        Json::Object(map)
    }
}

/// A value shortened for a problem message.
fn shown(value: &str) -> String {
    let mut text: String = value.chars().take(64).collect();
    if text.len() < value.len() {
        text.push('…');
    }
    text
}

/// Whether a value fits its field; an empty value always does.
fn fits(check: Check, value: &str) -> bool {
    if value.is_empty() {
        return true;
    }
    let number = || value.len() <= 20 && value.bytes().all(|b| b.is_ascii_digit());
    match check {
        Check::Text => true,
        Check::Address => {
            // Windows writes no zone index, but a copy from another tool may.
            let address = value.split_once('%').map_or(value, |(address, _)| address);
            address.parse::<IpAddr>().is_ok()
        }
        Check::Port => number() && value.parse::<u16>().is_ok(),
        Check::Number => number() && value.parse::<u64>().is_ok(),
        Check::Byte => number() && value.parse::<u8>().is_ok(),
        Check::Flags => value.bytes().all(|b| b.is_ascii_alphabetic()),
    }
}

fn what(check: Check) -> &'static str {
    match check {
        Check::Text => "text",
        Check::Address => "an IP address",
        Check::Port => "a port number",
        Check::Number => "a number",
        Check::Byte => "a number from 0 to 255",
        Check::Flags => "TCP flag letters",
    }
}

/// The `Time` column from the date and time written, or a problem.
fn record_time(date: &str, time: &str, zone: Zone) -> Result<String, String> {
    let valid_date = date.len() == 10
        && NaiveDate::parse_from_str(date, "%Y-%m-%d")
            .is_ok_and(|d| d.format("%Y-%m-%d").to_string() == date);
    if !valid_date {
        return Err(if date.is_empty() {
            "No date".into()
        } else {
            format!("Not a date: {}", shown(date))
        });
    }
    // chrono accepts a leap second (:60), which Windows never writes.
    let valid_time = time.len() == 8
        && NaiveTime::parse_from_str(time, "%H:%M:%S")
            .is_ok_and(|t| t.nanosecond() == 0 && t.format("%H:%M:%S").to_string() == time);
    if !valid_time {
        return Err(if time.is_empty() {
            "No time".into()
        } else {
            format!("Not a time of day: {}", shown(time))
        });
    }
    Ok(match zone {
        Zone::Utc => format!("{date}T{time}Z"),
        Zone::Local | Zone::Unknown => format!("{date} {time}"),
    })
}

/// A record from the values of a line.
fn record(text: &str, line: u64, header: &Header) -> Record {
    let values: Vec<&str> = text.split_ascii_whitespace().collect();
    let layout = header
        .layout
        .as_ref()
        .unwrap_or_else(|| Layout::default_for(values.len()));
    let mut r = Record {
        zone: "",
        line,
        ..Record::default()
    };
    let mut date = "";
    let mut time = "";
    for (slot, value) in layout.slots.iter().zip(&values) {
        let value = if *value == "-" { "" } else { *value };
        match slot {
            Slot::Date => date = value,
            Slot::Time => time = value,
            Slot::Column(i) => r.columns[*i] = value.to_owned(),
            Slot::Other(name) => {
                if !value.is_empty() {
                    r.details.push((name.clone(), value.to_owned()));
                }
            }
        }
    }
    if header.layout.is_none() {
        r.problems.push(
            "No #Fields line before this line: its values are read in Windows' default field order"
                .into(),
        );
    }
    r.problems.extend(layout.problems.iter().cloned());
    let has_time = layout.slots.contains(&Slot::Date) && layout.slots.contains(&Slot::Time);
    if has_time {
        match record_time(date, time, header.zone) {
            Ok(written) => {
                r.time = written;
                r.zone = header.zone.label();
                if let Some(problem) = &header.zone_problem {
                    r.problems.push(problem.clone());
                }
            }
            Err(problem) => r.problems.push(problem),
        }
    }
    for (i, (field, _, check)) in COLUMNS.iter().enumerate() {
        let value = &r.columns[i];
        if !fits(*check, value) {
            r.problems
                .push(format!("{field} is not {}: {}", what(*check), shown(value)));
        }
    }
    let expected = layout.slots.len();
    if values.len() < expected {
        // Windows writes INFO-EVENTS-LOST with the 17 fields of the older list, also when the
        // header names pid: no field after path is missing from it.
        let only_pid_missing = r.column(ACTION).eq_ignore_ascii_case(EVENTS_LOST)
            && values.len() + 1 == expected
            && layout
                .slots
                .ends_with(&[Slot::Column(DIRECTION), Slot::Column(PID)]);
        if !only_pid_missing {
            r.problems.push(format!(
                "{} of {expected} fields: the line is cut short",
                values.len()
            ));
        }
    } else if values.len() > expected {
        let extra = &values[expected..];
        for (n, value) in extra.iter().enumerate() {
            let mut key = format!("Extra{}", n + 1);
            // Keep a custom column named "Extra1" as well as the first surplus value.
            // A field token cannot contain a space, so the suffix cannot be a header name.
            if let Some(count) = layout.counts.get(&key.to_ascii_lowercase()) {
                key.push_str(&format!(" ({})", count + 1));
            }
            r.details.push((key, (*value).to_owned()));
        }
        r.problems.push(format!(
            "{} values for {expected} fields: the values after the last field are in Details (Extra1 to Extra{})",
            values.len(),
            extra.len()
        ));
    }
    r
}

// --- reading -------------------------------------------------------------------------------

/// Why a file gave no records.
enum Skip {
    /// Not a log of this command (empty, or without the header).
    NotLog(String),
    /// It could not be read.
    Unreadable(String),
}

/// What reading one file found.
#[derive(Default)]
struct FileResult {
    records: usize,
    version: Option<String>,
    /// The file could not be read to its end.
    read_error: Option<String>,
}

/// Read one file, giving each record to `emit` as soon as it is read. `emit` fails only when the
/// output is gone.
fn read_source(
    source: &Source,
    mut emit: impl FnMut(Record) -> io::Result<()>,
) -> Result<io::Result<FileResult>, Skip> {
    let mut file = File::open(&source.path).map_err(|e| Skip::Unreadable(e.to_string()))?;
    let mut head = Vec::with_capacity(HEAD_BYTES);
    loop {
        (&mut file)
            .take((HEAD_BYTES - head.len()) as u64)
            .read_to_end(&mut head)
            .map_err(|e| Skip::Unreadable(e.to_string()))?;
        // Named logs are already selected. Skip any leading NUL allocation padding before
        // testing their header, without changing line numbers or expanding the probe buffer.
        if !source.named || head.len() < HEAD_BYTES || head[0] != 0 {
            break;
        }
        let padding = head.iter().take_while(|&&b| b == 0).count();
        head.drain(..padding);
    }
    if head.iter().all(|b| *b == 0 || b.is_ascii_whitespace()) {
        return Err(Skip::NotLog("empty".into()));
    }
    if !is_firewall_head(&head) && !(source.named && headerless_log(&head)) {
        return Err(Skip::NotLog(
            "no \"#Software: Microsoft Windows Firewall\" header or firewall #Fields line".into(),
        ));
    }
    let mut file_problems = Vec::new();
    if source.path.to_str().is_none() {
        file_problems.push(
            "The source path contains non-Unicode bytes; its displayed spelling uses U+FFFD".into(),
        );
    }

    let mut reader = BufReader::with_capacity(64 * 1024, io::Cursor::new(head).chain(file));
    let mut header = Header::new();
    let mut result = FileResult::default();
    let mut buf = Vec::with_capacity(512);
    let mut number = 0u64;
    loop {
        match next_line(&mut reader, &mut buf) {
            Ok(true) => {}
            Ok(false) => break,
            Err(e) => {
                result.read_error = Some(e.to_string());
                break;
            }
        };
        number += 1;
        let mut line: &[u8] = &buf;
        if number == 1 {
            line = line.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(line);
        }
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        let long = line.len() > MAX_LINE;
        let line = &line[..line.len().min(MAX_LINE)];
        // Windows leaves runs of NUL bytes where it reserved space it never wrote, usually
        // before the first record. A run between two parts of a line splits it.
        let parts: Vec<&[u8]> = line
            .split(|b| *b == 0)
            .map(trim_line)
            .filter(|part| !part.is_empty())
            .collect();
        for (index, part) in parts.iter().enumerate() {
            let text = String::from_utf8_lossy(part);
            if text.starts_with('#') {
                header.read(&text);
                if result.version.is_none() {
                    result.version.clone_from(&header.version);
                }
                continue;
            }
            let mut r = record(&text, number, &header);
            if parts.len() > 1 {
                r.line_part = Some(index + 1);
                r.problems.push(format!(
                    "NUL bytes split line {number} into {} parts: each part is a separate record",
                    parts.len()
                ));
            }
            if long {
                r.problems.push(format!(
                    "The line is longer than {} bytes: the rest of it was not read",
                    fmt_num(MAX_LINE)
                ));
            }
            if std::str::from_utf8(part).is_err() {
                r.problems.push(
                    "The line is not ASCII text; its invalid bytes are shown as U+FFFD".into(),
                );
            }
            r.problems.extend(file_problems.iter().cloned());
            result.records += 1;
            if let Err(e) = emit(r) {
                return Ok(Err(e));
            }
        }
    }
    Ok(Ok(result))
}

/// Run the command; returns the exit status.
pub fn run(opts: &FirewallOptions) -> i32 {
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
            let shown = parts(f).last().cloned().unwrap_or_default();
            vec![Source::new(f.clone(), shown)]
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
                        "No Windows Firewall logs (pfirewall.log, pfirewall.log.old or a .log or .old file with the firewall's header) were found in {}",
                        d.display()
                    ),
                );
                return 1;
            }
            found
        }
        (None, None) => unreachable!("clap requires -f or -d"),
    };
    // Wait for a record before creating/truncating output. The shared sink still checks all
    // inputs for aliases before any write.
    let start_output = || {
        crate::registry::sink(opts.output.as_ref(), opts.clobber, data_on_stdout, || {
            sources.iter().map(|source| source.path.clone()).collect()
        })?
        .map(|sink| Records::new(sink, opts.output_type()))
        .transpose()
        .map_err(|e| format!("Could not write the records: {e}"))
    };
    if !data_on_stdout {
        let total: u64 = sources
            .iter()
            .map(|source| source.path.metadata().map_or(0, |m| m.len()))
            .sum();
        p_label(no_color, "Windows Firewall logs: ", &fmt_num(sources.len()));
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
    let mut records: Option<Records> = None;
    let mut started = false;
    let mut printed = 0usize;
    for source in &sources {
        if let Some(b) = &bar {
            b.set_message(progress::message(&source.path));
        }
        let mut setup_error = None;
        let outcome = read_source(source, |r| {
            if !started {
                started = true;
                match start_output() {
                    Ok(writer) => records = writer,
                    Err(msg) => {
                        setup_error = Some(msg);
                        return Err(io::Error::other("no output"));
                    }
                }
            }
            stats.count(&r);
            match records.as_mut() {
                Some(records) => records.write(source, &r),
                None => Ok(()),
            }
        });
        let message = match outcome {
            Ok(Ok(result)) => {
                stats.file(&result);
                result.read_error.map(|why| {
                    stats.partial += 1;
                    format!(
                        "Could not read the rest of {} after {} records: {why}",
                        source.shown,
                        fmt_num(result.records)
                    )
                })
            }
            Ok(Err(e)) => {
                // The output is gone (a full disk, a closed pipe): reading on cannot save
                // anything.
                if let Some(b) = &bar {
                    b.abandon();
                }
                let msg =
                    setup_error.unwrap_or_else(|| format!("Could not write the records: {e}"));
                report_error(None, &msg);
                return 1;
            }
            Err(Skip::NotLog(why)) => {
                stats.not_logs += 1;
                Some(format!("Not read: {}: {why}", source.shown))
            }
            Err(Skip::Unreadable(why)) => {
                stats.unreadable += 1;
                Some(format!("Could not read {}: {why}", source.shown))
            }
        };
        if let Some(message) = message {
            printed += 1;
            if printed <= MAX_PRINTED_ERRORS {
                report_error(bar.as_ref(), &message);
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

    // A log with only its header is normal: Windows writes it when logging starts or the log
    // rotates. Let auto-parse tell no records from a failure to read or write.
    if stats.records == 0 && stats.unreadable == 0 {
        report_error(None, "No Windows Firewall log records were found");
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

/// The CSV header: `Time`, `TimeZone`, the [`COLUMNS`] and the record's own columns.
fn csv_header() -> Vec<&'static str> {
    let mut header = vec!["Time", "TimeZone"];
    header.extend(COLUMNS.iter().map(|(_, column, _)| *column));
    header.extend(["Details", "SourceFile", "Line", "LinePart", "Problems"]);
    header
}

fn csv_row(source: &Source, r: &Record) -> Vec<String> {
    let mut row = vec![r.time.clone(), r.zone.to_owned()];
    row.extend(r.columns.iter().cloned());
    row.extend([
        r.details_text(),
        source.shown.clone(),
        r.line.to_string(),
        r.line_part.map(|p| p.to_string()).unwrap_or_default(),
        r.problems.join("; "),
    ]);
    row
}

/// A value, or `null` when it is empty.
fn text(value: &str) -> Json {
    if value.is_empty() {
        Json::Null
    } else {
        json!(value)
    }
}

fn json_record(source: &Source, r: &Record) -> Json {
    let mut record = Map::new();
    record.insert("Time".into(), text(&r.time));
    record.insert("TimeZone".into(), text(r.zone));
    for ((_, column, _), value) in COLUMNS.iter().zip(&r.columns) {
        record.insert((*column).into(), text(value));
    }
    record.insert("Details".into(), r.details_json());
    record.insert("SourceFile".into(), json!(source.shown));
    record.insert("Line".into(), json!(r.line));
    record.insert("LinePart".into(), json!(r.line_part));
    record.insert("Problems".into(), json!(r.problems));
    Json::Object(record)
}

/// Where the records go, one at a time.
enum Records {
    Csv(Box<csv::Writer<Box<dyn Write>>>),
    /// Pretty JSON objects when `true`, else one object per line.
    Json(Box<dyn Write>, bool),
}

impl Records {
    fn new(out: Box<dyn Write>, output_type: FirewallOutputType) -> io::Result<Self> {
        Ok(match output_type {
            FirewallOutputType::Csv => {
                let mut csv = csv::Writer::from_writer(out);
                csv.write_record(crate::output_schema::labels(csv_header())?)?;
                Records::Csv(Box::new(csv))
            }
            FirewallOutputType::Json => Records::Json(out, true),
            FirewallOutputType::Jsonl => Records::Json(out, false),
        })
    }

    fn write(&mut self, source: &Source, record: &Record) -> io::Result<()> {
        match self {
            Records::Csv(csv) => csv.write_record(csv_row(source, record))?,
            Records::Json(out, pretty) => {
                crate::output_schema::write_json(&mut *out, &json_record(source, record), *pretty)?;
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

/// Counts by value, holding at most [`MAX_COUNTED_VALUES`] values.
#[derive(Default)]
struct Counter {
    counts: BTreeMap<String, usize>,
    /// Values counted after the map was full.
    others: usize,
}

impl Counter {
    fn add(&mut self, value: &str) {
        if let Some(n) = self.counts.get_mut(value) {
            *n += 1;
        } else if self.counts.len() < MAX_COUNTED_VALUES {
            self.counts.insert(value.to_owned(), 1);
        } else {
            self.others += 1;
        }
    }

    fn is_empty(&self) -> bool {
        self.counts.is_empty() && self.others == 0
    }

    /// `A: 1, B: 2` in value order.
    fn inline(&self) -> String {
        let mut text = self
            .counts
            .iter()
            .map(|(k, n)| format!("{k}: {}", fmt_num(*n)))
            .collect::<Vec<_>>()
            .join(", ");
        if self.others > 0 {
            text.push_str(&format!(", other values: {}", fmt_num(self.others)));
        }
        text
    }
}

/// What the summary counts.
#[derive(Default)]
struct Stats {
    /// Logs read (with or without records).
    logs: usize,
    /// Logs read that had only a header.
    without_records: usize,
    not_logs: usize,
    unreadable: usize,
    /// Logs that could not be read to their end.
    partial: usize,
    versions: Counter,
    records: usize,
    actions: Counter,
    directions: Counter,
    untimed: usize,
    not_local: usize,
    with_problems: usize,
    events_lost: u64,
    first: Option<String>,
    last: Option<String>,
    drop_sources: Counter,
    inbound_ports: Counter,
}

impl Stats {
    fn file(&mut self, result: &FileResult) {
        self.logs += 1;
        if result.records == 0 {
            self.without_records += 1;
        }
        self.versions
            .add(result.version.as_deref().unwrap_or("no #Version line"));
    }

    fn count(&mut self, r: &Record) {
        self.records += 1;
        let action = r.column(ACTION);
        self.actions
            .add(if action.is_empty() { "(none)" } else { action });
        let direction = r.column(DIRECTION);
        if !direction.is_empty() {
            self.directions.add(direction);
        }
        if r.time.is_empty() {
            self.untimed += 1;
        } else {
            if r.zone != "Local" {
                self.not_local += 1;
            }
            // Compare the clock values as printed. Sorting the raw strings puts every
            // space-separated local time before every UTC time on the same day.
            fn wall_time(time: &str) -> (&str, &str) {
                time.trim_end_matches('Z')
                    .split_once([' ', 'T'])
                    .unwrap_or_default()
            }
            let written = wall_time(&r.time);
            if self
                .first
                .as_ref()
                .is_none_or(|first| written < wall_time(first))
            {
                self.first = Some(r.time.clone());
            }
            if self
                .last
                .as_ref()
                .is_none_or(|last| written > wall_time(last))
            {
                self.last = Some(r.time.clone());
            }
        }
        if !r.problems.is_empty() {
            self.with_problems += 1;
        }
        if action.eq_ignore_ascii_case(EVENTS_LOST)
            && let Ok(lost) = r.column(INFO).parse::<u64>()
        {
            self.events_lost = self.events_lost.saturating_add(lost);
        }
        if action.eq_ignore_ascii_case("DROP") && !r.column(SOURCE_IP).is_empty() {
            self.drop_sources.add(r.column(SOURCE_IP));
        }
        if action.eq_ignore_ascii_case("ALLOW")
            && direction.eq_ignore_ascii_case("RECEIVE")
            && !r.column(DESTINATION_PORT).is_empty()
        {
            self.inbound_ports.add(&format!(
                "{} {}",
                r.column(PROTOCOL),
                r.column(DESTINATION_PORT)
            ));
        }
    }
}

fn print_list(title: &str, counter: &Counter, no_color: bool) {
    if counter.is_empty() {
        return;
    }
    p(None, "", true);
    p(JunteiColor::Orange.rdg(no_color), title, true);
    let mut list: Vec<(&str, usize)> = counter
        .counts
        .iter()
        .map(|(k, v)| (k.as_str(), *v))
        .collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    for (name, n) in list.iter().take(MAX_PRINTED_VALUES) {
        p(None, &format!("  {name} ({})", fmt_num(*n)), true);
    }
    if list.len() > MAX_PRINTED_VALUES || counter.others > 0 {
        p(
            None,
            &format!(
                "  … and {} more",
                fmt_num(list.len().saturating_sub(MAX_PRINTED_VALUES) + counter.others)
            ),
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
            format!(
                "{} (#Version {})",
                fmt_num(stats.logs),
                stats.versions.inline()
            )
        },
    );
    if stats.without_records > 0 {
        p_label(
            no_color,
            "Logs with only a header: ",
            &fmt_num(stats.without_records),
        );
    }
    if stats.not_logs > 0 {
        p_label(no_color, "Empty or not read: ", &fmt_num(stats.not_logs));
    }
    if stats.unreadable > 0 {
        p_label(no_color, "Could not read: ", &fmt_num(stats.unreadable));
    }
    if stats.partial > 0 {
        p_label(
            no_color,
            "Could not read to the end: ",
            &fmt_num(stats.partial),
        );
    }
    p_label(
        no_color,
        "Records: ",
        &if stats.records == 0 {
            "0".to_owned()
        } else {
            format!("{} ({})", fmt_num(stats.records), stats.actions.inline())
        },
    );
    if !stats.directions.is_empty() {
        p_label(no_color, "Directions: ", &stats.directions.inline());
    }
    if let (Some(first), Some(last)) = (&stats.first, &stats.last) {
        p_label(
            no_color,
            "First and last record (as written): ",
            &format!("{first} - {last}"),
        );
    }
    if stats.records > stats.untimed + stats.not_local {
        p(
            None,
            "Times are the computer's local time, as the log's header says: super-timeline needs --assume-offset.",
            true,
        );
    }
    if stats.not_local > 0 {
        p_label(
            no_color,
            "Records whose header doesn't say local time: ",
            &fmt_num(stats.not_local),
        );
    }
    if stats.untimed > 0 {
        p_label(
            no_color,
            "Records without a time: ",
            &fmt_num(stats.untimed),
        );
    }
    if stats.events_lost > 0 {
        p_label(
            no_color,
            "Lines Windows could not log (INFO-EVENTS-LOST): ",
            &stats.events_lost.to_string(),
        );
    }
    if stats.with_problems > 0 {
        p_label(
            no_color,
            "Records with problems (see Problems): ",
            &fmt_num(stats.with_problems),
        );
    }
    print_list("Sources of dropped packets:", &stats.drop_sources, no_color);
    print_list(
        "Allowed inbound connections by protocol and local port:",
        &stats.inbound_ports,
        no_color,
    );
    p(None, "", true);
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER_11: &str = "#Version: 1.5\r\n#Software: Microsoft Windows Firewall\r\n#Time Format: Local\r\n#Fields: date time action protocol src-ip dst-ip src-port dst-port size tcpflags tcpsyn tcpack tcpwin icmptype icmpcode info path pid\r\n\r\n";

    fn header(fields: &str, zone: &str) -> Header {
        let mut h = Header::new();
        h.read(&format!("#Time Format: {zone}"));
        h.read(&format!("#Fields: {fields}"));
        h
    }

    fn read_text(text: &[u8], name: &str) -> Vec<Record> {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(name);
        std::fs::write(&path, text).unwrap();
        let source = Source::new(path, name.into());
        let mut out = Vec::new();
        match read_source(&source, |r| {
            out.push(r);
            Ok(())
        }) {
            Ok(Ok(_)) => out,
            Ok(Err(e)) => panic!("{e}"),
            Err(Skip::NotLog(why) | Skip::Unreadable(why)) => panic!("{why}"),
        }
    }

    #[test]
    fn names_and_headers_are_recognized() {
        for path in [
            "C/Windows/System32/LogFiles/Firewall/pfirewall.log",
            "Firewall/pfirewall.log.old",
            "PFIREWALL.LOG",
        ] {
            assert!(is_log_path(Path::new(path)), "{path}");
        }
        for path in [
            "Firewall/pfirewall.txt",
            "Firewall/pfirewall.log.bak",
            "domainfw.log",
        ] {
            assert!(!is_log_path(Path::new(path)), "{path}");
        }
        assert!(is_firewall_head(HEADER_11.as_bytes()));
        assert!(is_firewall_head(
            b"\xEF\xBB\xBF#Software: Microsoft Windows Firewall\n"
        ));
        assert!(is_firewall_head(
            b"#fields: date time action src-ip dst-ip\n"
        ));
        assert!(!is_firewall_head(
            b"#Software: Microsoft Internet Information Services 10.0\n#Fields: date time s-ip cs-method cs-uri-stem c-ip\n"
        ));
        assert!(!is_firewall_head(b"2026-12-26 22:54:58 ALLOW TCP\n"));
        assert!(is_staged_head("domainfw.log", HEADER_11.as_bytes()));
        assert!(is_staged_head("domainfw.log.old", HEADER_11.as_bytes()));
        assert!(!is_staged_head("export.bin", HEADER_11.as_bytes()));
    }

    #[test]
    fn values_are_read_by_the_field_list_and_dashes_are_empty() {
        let h = header(
            "date time action protocol src-ip dst-ip src-port dst-port size tcpflags tcpsyn tcpack tcpwin icmptype icmpcode info path pid",
            "Local",
        );
        let r = record(
            "2026-12-26 22:55:41 DROP TCP 192.0.2.8 192.0.2.10 56690 139 60 S 2334052350 0 64240 - - - RECEIVE 4",
            9,
            &h,
        );
        assert_eq!(r.time, "2026-12-26 22:55:41");
        assert_eq!(r.zone, "Local");
        assert_eq!(
            r.columns,
            [
                "DROP",
                "TCP",
                "192.0.2.8",
                "56690",
                "192.0.2.10",
                "139",
                "RECEIVE",
                "4",
                "60",
                "S",
                "2334052350",
                "0",
                "64240",
                "",
                "",
                ""
            ]
        );
        assert!(r.problems.is_empty(), "{:?}", r.problems);
        assert_eq!(r.line, 9);
    }

    #[test]
    fn another_order_and_unknown_fields_are_kept() {
        let h = header("time date path action dst-ip src-ip uid info", "Local");
        let r = record(
            "08:05:57 2005-04-11 SEND ALLOW 2001:db8::1 2001:db8::2 S-1-5-18 - 99",
            3,
            &h,
        );
        assert_eq!(r.time, "2005-04-11 08:05:57");
        assert_eq!(r.column(DIRECTION), "SEND");
        assert_eq!(r.column(DESTINATION_IP), "2001:db8::1");
        assert_eq!(r.column(SOURCE_IP), "2001:db8::2");
        assert_eq!(
            r.details,
            [
                ("uid".to_owned(), "S-1-5-18".to_owned()),
                ("Extra1".to_owned(), "99".to_owned())
            ]
        );
        assert_eq!(r.problems.len(), 1, "{:?}", r.problems);
        assert!(r.problems[0].starts_with("9 values for 8 fields"));
    }

    #[test]
    fn events_lost_without_pid_is_not_a_short_line() {
        let h = header(
            "date time action protocol src-ip dst-ip src-port dst-port size tcpflags tcpsyn tcpack tcpwin icmptype icmpcode info path pid",
            "Local",
        );
        let r = record(
            "2026-12-26 22:59:47 INFO-EVENTS-LOST - - - - - - - - - - - - 495 -",
            7,
            &h,
        );
        assert_eq!(r.column(INFO), "495");
        assert!(r.problems.is_empty(), "{:?}", r.problems);
        let r = record("2026-12-26 22:59:47 ALLOW TCP 192.0.2.8", 8, &h);
        assert_eq!(r.problems, ["5 of 18 fields: the line is cut short"]);
        let reordered = header("date time action path info pid", "Local");
        let cut = record("2026-12-26 22:59:47 INFO-EVENTS-LOST -", 9, &reordered);
        assert_eq!(cut.problems, ["4 of 6 fields: the line is cut short"]);
    }

    #[test]
    fn mixed_headers_summarize_the_clocks_as_written() {
        let mut stats = Stats::default();
        for (time, zone) in [("00:00:00", "UTC"), ("23:59:59", "Local")] {
            let h = header("date time action", zone);
            stats.count(&record(&format!("2026-12-25 {time} DROP"), 1, &h));
        }
        assert_eq!(stats.first.as_deref(), Some("2026-12-25T00:00:00Z"));
        assert_eq!(stats.last.as_deref(), Some("2026-12-25 23:59:59"));
    }

    #[test]
    fn padding_before_the_header_does_not_hide_a_named_log() {
        let mut bytes = vec![0; HEAD_BYTES * 2 - 1];
        bytes.extend_from_slice(HEADER_11.as_bytes());
        bytes.extend_from_slice(
            b"2026-12-26 22:59:47 INFO-EVENTS-LOST - - - - - - - - - - - - 495 -\r\n",
        );
        let rows = read_text(&bytes, "pfirewall.log");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].line, 6);
        assert_eq!(rows[0].line_part, None);
        assert_eq!(rows[0].column(INFO), "495");
    }

    #[test]
    fn bad_values_are_kept_and_reported() {
        let h = header(
            "date time action protocol src-ip dst-ip src-port dst-port size tcpflags tcpsyn tcpack tcpwin icmptype icmpcode info path",
            "Local",
        );
        let r = record(
            "2026-02-30 25:00:00 DROP TCP 192.0.2.300 host 70000 -1 big S1 x 0 0 256 0 - RECEIVE",
            5,
            &h,
        );
        assert_eq!(r.time, "");
        assert_eq!(r.zone, "");
        assert_eq!(r.column(SOURCE_IP), "192.0.2.300");
        assert_eq!(
            r.problems,
            [
                "Not a date: 2026-02-30",
                "src-ip is not an IP address: 192.0.2.300",
                "src-port is not a port number: 70000",
                "dst-ip is not an IP address: host",
                "dst-port is not a port number: -1",
                "size is not a number: big",
                "tcpflags is not TCP flag letters: S1",
                "tcpsyn is not a number: x",
                "icmptype is not a number from 0 to 255: 256",
            ]
        );
        let r = record(
            "2026-12-26 23:59:60 DROP TCP - - - - - - - - - - - - RECEIVE",
            5,
            &h,
        );
        assert_eq!(r.problems, ["Not a time of day: 23:59:60"]);
    }

    #[test]
    fn times_follow_the_time_format() {
        let fields = "date time action";
        for (zone, time, label, problems) in [
            ("Local", "2026-12-26 22:54:58", "Local", 0),
            ("UTC", "2026-12-26T22:54:58Z", "UTC", 0),
            ("Solar", "2026-12-26 22:54:58", "Unknown", 1),
        ] {
            let r = record("2026-12-26 22:54:58 ALLOW", 1, &header(fields, zone));
            assert_eq!((r.time.as_str(), r.zone), (time, label));
            assert_eq!(r.problems.len(), problems, "{:?}", r.problems);
        }
        let mut h = Header::new();
        h.read("#Fields: date time action");
        let r = record("2026-12-26 22:54:58 ALLOW", 1, &h);
        assert_eq!(
            (r.time.as_str(), r.zone),
            ("2026-12-26 22:54:58", "Unknown")
        );
    }

    #[test]
    fn a_line_without_a_field_list_uses_windows_default_order() {
        let h = Header::new();
        let r = record(
            "2026-12-26 22:55:01 ALLOW ICMP 192.0.2.10 192.0.2.8 - - 0 - - - - 8 0 - SEND 4",
            1,
            &h,
        );
        assert_eq!(r.column(DIRECTION), "SEND");
        assert_eq!(r.columns[7], "4");
        assert_eq!(r.problems.len(), 1);
        assert!(r.problems[0].starts_with("No #Fields line"));
    }

    #[test]
    fn padding_headers_and_damage_in_a_file() {
        let mut text = HEADER_11.as_bytes().to_vec();
        text.extend([0u8; 300]);
        text.extend_from_slice(
            b"2026-12-26 22:54:58 ALLOW TCP 192.0.2.8 192.0.2.10 49182 5985 0 - 0 0 0 - - - RECEIVE 4\r\n",
        );
        text.extend_from_slice(b"2026-12-26 22:54:59 ALLOW TC");
        text.extend([0u8; 10]);
        text.extend_from_slice(b"2026-12-26 22:55:00 DROP UDP 192.0.2.8 192.0.2.10 40701 500 34 - - - - - - - RECEIVE 3236\r\n");
        text.extend_from_slice(b"#Fields: date time action info\r\n");
        text.extend_from_slice(b"2026-12-26 22:55:01 INFO-EVENTS-LOST 12\r\n");
        text.extend(std::iter::repeat_n(b'A', MAX_LINE + 10));
        text.extend_from_slice(b"\r\n2026-12-26 22:55:02 ALLOW \xff\xfe");
        let records = read_text(&text, "pfirewall.log");
        assert_eq!(records.len(), 6);
        assert_eq!((records[0].line, records[0].problems.len()), (6, 0));
        assert_eq!(records[1].line, 7);
        assert!(records[1].problems[0].starts_with("4 of 18 fields"));
        assert!(
            records[1]
                .problems
                .iter()
                .any(|p| p.starts_with("NUL bytes split line 7"))
        );
        assert_eq!(records[2].column(ACTION), "DROP");
        assert_eq!(records[3].column(INFO), "12");
        assert!(records[3].problems.is_empty(), "{:?}", records[3].problems);
        assert!(
            records[4]
                .problems
                .iter()
                .any(|p| p.contains("longer than 8,192 bytes"))
        );
        assert_eq!(records[5].line, 11);
        assert!(records[5].problems.iter().any(|p| p.contains("not ASCII")));
    }

    #[test]
    fn a_line_of_the_longest_length_with_its_carriage_return_is_whole() {
        let mut text = HEADER_11.as_bytes().to_vec();
        let mut line = b"2026-12-26 22:55:02 ALLOW ".to_vec();
        line.resize(MAX_LINE, b'Y');
        text.extend_from_slice(&line);
        text.extend_from_slice(b"\r\n");
        line.push(b'Z');
        text.extend_from_slice(&line);
        text.extend_from_slice(b"\r\n");
        let records = read_text(&text, "pfirewall.log");
        assert_eq!(records[0].column(PROTOCOL).len(), MAX_LINE - 26);
        assert!(!records[0].problems.iter().any(|p| p.contains("longer")));
        assert!(records[1].problems.iter().any(|p| p.contains("longer")));
        assert!(records[1].column(PROTOCOL).ends_with('Y'));
    }

    #[test]
    fn files_without_the_header_are_read_only_under_windows_name() {
        let line =
            b"2026-12-26 22:55:01 ALLOW ICMP 192.0.2.10 192.0.2.8 - - 0 - - - - 8 0 - SEND\r\n";
        assert_eq!(read_text(line, "pfirewall.log.old").len(), 1);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("other.log");
        std::fs::write(&path, line).unwrap();
        let source = Source::new(path, "other.log".into());
        assert!(matches!(
            read_source(&source, |_| Ok(())),
            Err(Skip::NotLog(_))
        ));
        let path = dir.path().join("pfirewall.log");
        std::fs::write(&path, b"hello\r\n").unwrap();
        let source = Source::new(path, "pfirewall.log".into());
        assert!(matches!(
            read_source(&source, |_| Ok(())),
            Err(Skip::NotLog(_))
        ));
    }

    #[test]
    fn repeated_field_names_go_to_details() {
        let h = header("date time action action", "Local");
        let r = record("2026-12-26 22:55:01 ALLOW DROP", 1, &h);
        assert_eq!(r.column(ACTION), "ALLOW");
        assert_eq!(r.details, [("action (2)".to_owned(), "DROP".to_owned())]);
        assert_eq!(r.problems, ["The #Fields line names action more than once"]);
        let h = header("date time action Extra1 Extra1", "Local");
        let r = record("2026-12-26 22:55:01 ALLOW one two three", 2, &h);
        assert_eq!(
            r.details_json(),
            json!({"Extra1":"one", "Extra1 (2)":"two", "Extra1 (3)":"three"})
        );
    }
}
