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

//! `parse-file pca`: the Program Compatibility Assistant's text logs that Windows 11 22H2 and
//! later keep in `C:\Windows\appcompat\pca`:
//!
//! - `PcaAppLaunchDic.txt`: one line per program, `<path>|<last launch time>`, in UTC. Windows
//!   writes it in the ANSI code page (CP-1252) and cuts a line at the first character outside it,
//!   leaving a partial path without a time.
//! - `PcaGeneralDb0.txt` and `PcaGeneralDb1.txt`, which take turns as the current file: one line
//!   per compatibility event, eight fields separated by `|`, in UTF-16LE: the time (UTC), the
//!   record type (0 installer failed, 1 driver blocked, 2 abnormal process exit, 3 PCA resolve
//!   called), the path (lower case, often with environment variables and the user name replaced),
//!   the file's description, vendor and version, its Amcache program ID, and a message.
//!
//! One record per line, in file order, with the values as written. Nothing is taken from the
//! files' own times.

use crate::cli::{PcaOptions, PcaOutputType};
use crate::color::JunteiColor;
use crate::powershell_history::parts;
use crate::progress;
use crate::util::{self, error_msg, fmt_num, p, p_label};
use chrono::{NaiveDateTime, Timelike};
use indicatif::ProgressBar;
use serde_json::{Map, Value as Json, json};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

/// Files that could not be read are printed up to this many; the rest are only counted.
const MAX_PRINTED_ERRORS: usize = 20;
/// Values listed per summary list.
const MAX_PRINTED_VALUES: usize = 10;
/// Larger files are not read. Windows starts the other general database at 2 MB.
const MAX_FILE_SIZE: u64 = 256 * 1024 * 1024;
/// The fields of a general database line.
const DB_FIELDS: usize = 8;

/// Which PCA file a file is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    LaunchDic,
    GeneralDb,
}

/// The kind of a file by its name: `PcaAppLaunchDic.txt`, or `PcaGeneralDb<n>.txt`.
fn kind_of(name: &str) -> Option<Kind> {
    let lower = name.to_ascii_lowercase();
    if lower == "pcaapplaunchdic.txt" {
        return Some(Kind::LaunchDic);
    }
    let number = lower.strip_prefix("pcageneraldb")?.strip_suffix(".txt")?;
    (!number.is_empty() && number.bytes().all(|b| b.is_ascii_digit())).then_some(Kind::GeneralDb)
}

fn is_log_name(name: &str) -> bool {
    kind_of(name).is_some()
}

/// The files `-d`, `auto-parse` and disk-image staging select, by name, in any folder.
pub(crate) fn is_log_path(path: &Path) -> bool {
    path.file_name()
        .is_some_and(|name| is_log_name(&name.to_string_lossy()))
}

/// One file to read.
struct Source {
    path: PathBuf,
    kind: Kind,
    /// `Log`: the file's name without `.txt`, as Windows names it (`PcaGeneralDb0`).
    log: String,
    /// `SourceFile`: the path below the input directory with `/` between its names, or the name
    /// of a file given with `-f`. Never an absolute path.
    shown: String,
}

impl Source {
    fn new(path: PathBuf, shown: String) -> Option<Self> {
        let name = path.file_name()?.to_string_lossy().into_owned();
        let kind = kind_of(&name)?;
        let log = match kind {
            Kind::LaunchDic => "PcaAppLaunchDic".to_owned(),
            Kind::GeneralDb => format!("PcaGeneralDb{}", &name[12..name.len() - 4]),
        };
        Some(Self {
            path,
            kind,
            log,
            shown,
        })
    }
}

/// The logs under `dir`, in path order.
fn find_logs(dir: &Path) -> Vec<Source> {
    util::find_files(dir, is_log_name)
        .into_iter()
        .filter_map(|path| {
            let shown = parts(path.strip_prefix(dir).unwrap_or(&path)).join("/");
            Source::new(path, shown)
        })
        .collect()
}

// --- text ----------------------------------------------------------------------------------

/// Whether the text is UTF-16LE without a byte order mark, as the general databases are: a run
/// of ASCII characters each followed by a zero byte.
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

/// The text of a file and what its decoding found. UTF-16LE (with or without a byte order mark),
/// UTF-8 with a byte order mark, and otherwise the launch dictionary's ANSI code page (CP-1252)
/// or, for a general database copied as 8-bit text, UTF-8.
fn decode(data: &[u8], kind: Kind) -> (String, Vec<String>) {
    let mut problems = Vec::new();
    if let Some(body) = data.strip_prefix(&[0xFF, 0xFE]) {
        return utf16(body, problems);
    }
    if looks_utf16le(data) {
        return utf16(data, problems);
    }
    if let Some(body) = data.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        return (utf8(body, &mut problems), problems);
    }
    let text = match kind {
        Kind::LaunchDic => encoding_rs::WINDOWS_1252
            .decode_without_bom_handling(data)
            .0
            .into_owned(),
        Kind::GeneralDb => utf8(data, &mut problems),
    };
    (text, problems)
}

fn utf8(data: &[u8], problems: &mut Vec<String>) -> String {
    match std::str::from_utf8(data) {
        Ok(text) => text.to_owned(),
        Err(_) => {
            problems
                .push("The file is not valid UTF-8; its invalid bytes are shown as U+FFFD".into());
            String::from_utf8_lossy(data).into_owned()
        }
    }
}

fn utf16(data: &[u8], mut problems: Vec<String>) -> (String, Vec<String>) {
    let (pairs, rest) = data.as_chunks::<2>();
    if !rest.is_empty() {
        problems.push("The file ends in the middle of a UTF-16 character".into());
    }
    let units: Vec<u16> = pairs.iter().map(|&p| u16::from_le_bytes(p)).collect();
    let text = String::from_utf16(&units).unwrap_or_else(|_| {
        problems.push(
            "The file is not valid UTF-16 (an unpaired surrogate); it is shown as U+FFFD".into(),
        );
        String::from_utf16_lossy(&units)
    });
    (text, problems)
}

// --- records -------------------------------------------------------------------------------

/// What a line records.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Event {
    /// A program's last launch, from the launch dictionary.
    LastLaunch,
    InstallerFailed,
    DriverBlocked,
    AbnormalExit,
    PcaResolve,
    /// A record type without a known meaning.
    Other,
}

impl Event {
    fn name(self) -> &'static str {
        match self {
            Event::LastLaunch => "LastLaunch",
            Event::InstallerFailed => "InstallerFailed",
            Event::DriverBlocked => "DriverBlocked",
            Event::AbnormalExit => "AbnormalExit",
            Event::PcaResolve => "PcaResolve",
            Event::Other => "Other",
        }
    }

    /// A general database line's event, by its record type.
    fn of_record_type(record_type: &str) -> Self {
        match record_type {
            "0" => Event::InstallerFailed,
            "1" => Event::DriverBlocked,
            "2" => Event::AbnormalExit,
            "3" => Event::PcaResolve,
            _ => Event::Other,
        }
    }
}

/// One record: a line of a PCA log.
#[derive(Clone, Debug)]
struct Record {
    time: String,
    event: Event,
    record_type: String,
    path: String,
    description: String,
    vendor: String,
    version: String,
    program_id: String,
    exit_code: String,
    message: String,
    line: usize,
    problems: Vec<String>,
}

impl Record {
    fn at(line: usize, event: Event) -> Self {
        Self {
            time: String::new(),
            event,
            record_type: String::new(),
            path: String::new(),
            description: String::new(),
            vendor: String::new(),
            version: String::new(),
            program_id: String::new(),
            exit_code: String::new(),
            message: String::new(),
            line,
            problems: Vec::new(),
        }
    }

    /// Set `Time` from the time written (`YYYY-MM-DD HH:MM:SS.fff`, UTC), or say why not.
    fn timed(&mut self, written: &str) {
        match utc_time(written) {
            Some(time) => self.time = time,
            None => self.problems.push(format!(
                "Not a time: {}",
                written.chars().take(64).collect::<String>()
            )),
        }
    }

    /// `PathUser`: the folder below `Users` in the path, unless the general database replaced
    /// it (`xxxx`) or the path starts with a variable such as `%USERPROFILE%`.
    fn path_user(&self) -> String {
        // A nested Users directory or share doesn't establish a local
        // profile. GeneralDb masks names, but LaunchDic keeps real names.
        let path = self
            .path
            .strip_prefix(r"\\?\")
            .or_else(|| self.path.strip_prefix(r"\??\"))
            .unwrap_or(&self.path);
        let rooted = match path.as_bytes() {
            [letter, b':', b'\\' | b'/', ..] if letter.is_ascii_alphabetic() => &path[3..],
            [b'\\' | b'/', ..] => &path[1..],
            _ => return String::new(),
        };
        let mut parts = rooted.split(['\\', '/']);
        let (Some(users), Some(name), Some(_)) = (parts.next(), parts.next(), parts.next()) else {
            return String::new();
        };
        if !users.eq_ignore_ascii_case("users")
            || matches!(name, "" | "." | "..")
            || name.contains(['%', '|', ':', '\u{fffd}'])
            || (self.event != Event::LastLaunch
                && name.bytes().all(|b| b.eq_ignore_ascii_case(&b'x')))
        {
            return String::new();
        }
        name.to_owned()
    }
}

/// Preserve the exact fractional precision of a valid PCA date and time.
fn utc_time(written: &str) -> Option<String> {
    let written = written.trim();
    let (clock, fraction) = match written.split_once('.') {
        Some((_, "")) => return None,
        Some(parts) => parts,
        None => (written, ""),
    };
    // Reject a truncated or malformed clock before assigning an instant.
    if clock.len() != 19 || fraction.len() > 9 || !fraction.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let at = NaiveDateTime::parse_from_str(clock, "%Y-%m-%d %H:%M:%S").ok()?;
    // Chrono accepts both variable-width fields and a leap second
    // (encoded as a full extra second of nanoseconds). A PCA clock has
    // fixed-width fields, with any fraction handled separately above.
    if at.nanosecond() != 0 || at.format("%Y-%m-%d %H:%M:%S").to_string() != clock {
        return None;
    }
    let mut time = written.to_owned();
    time.replace_range(10..11, "T");
    time.push('Z');
    Some(time)
}

// Recognize even a partial drive or UNC path when the entire dictionary
// consists of a single line cut before its timestamp.
fn launch_path(path: &str) -> bool {
    if path.contains(['|', '\0']) {
        return false;
    }
    // Also accept Windows native object paths, including \??\C:\...
    // and \Device\HarddiskVolumeN\..., without rewriting the evidence.
    let path = path.strip_prefix(r"\??\").unwrap_or(path);
    match path.as_bytes() {
        [letter, b':', b'\\' | b'/', ..] => letter.is_ascii_alphabetic(),
        [b'\\', b'\\', ..] => path.len() > 2,
        [b'\\', ..] => {
            path.get(..8)
                .is_some_and(|p| p.eq_ignore_ascii_case(r"\Device\"))
                && path.len() > 8
        }
        _ => false,
    }
}

fn db_identity(ty: &str, path: &str) -> bool {
    !ty.trim().is_empty()
        && ty.trim().bytes().all(|b| b.is_ascii_digit())
        && !path.trim().is_empty()
}

/// A launch dictionary line: `<path>|<time>`. A path holds no `|`, so the time follows the last.
fn launch_line(number: usize, line: &str) -> Record {
    let mut record = Record::at(number, Event::LastLaunch);
    match line.rsplit_once('|') {
        Some((path, written)) => {
            record.path = path.to_owned();
            if launch_path(path) {
                record.timed(written);
            } else {
                record
                    .problems
                    .push("Missing or invalid launch path".into());
            }
        }
        None => {
            record.path = line.to_owned();
            record.problems.push(
                "No time: incomplete launch entry, possibly cut at an unrepresentable character"
                    .into(),
            );
        }
    }
    record
}

/// A general database line: eight fields separated by `|`. The message, the last, keeps any `|`
/// it holds.
fn general_line(number: usize, line: &str) -> Record {
    let fields: Vec<&str> = line.splitn(DB_FIELDS, '|').collect();
    let field = |i: usize| fields.get(i).copied().unwrap_or_default().to_owned();
    let record_type = field(1);
    let mut record = Record::at(number, Event::of_record_type(record_type.trim()));
    record.record_type = record_type;
    record.path = field(2);
    record.description = field(3);
    record.vendor = field(4);
    record.version = field(5);
    record.program_id = field(6);
    record.message = field(7);
    if db_identity(&record.record_type, &record.path) {
        record.timed(fields[0]);
    } else {
        record
            .problems
            .push("Missing or invalid database record type or path".into());
    }
    if fields.len() < DB_FIELDS {
        record.problems.push(format!(
            "{} of {DB_FIELDS} fields: the line is cut short",
            fields.len()
        ));
    }
    if record.event == Event::AbnormalExit
        && let Some(code) = record
            .message
            .strip_prefix("Abnormal process exit with code ")
    {
        record.exit_code = code.trim().to_owned();
    }
    record
}

/// Hold only the decoded file. Construct and export one row at a time.
/// A log full of short or damaged lines need not allocate a Vec of Records.
struct Parsed {
    text: String,
    file_problems: Vec<String>,
}

impl Parsed {
    fn lines(&self) -> impl Iterator<Item = (usize, &str)> {
        self.text.lines().enumerate().filter_map(|(i, line)| {
            let line = line.trim_end_matches(['\r', '\0']);
            (!line.trim().is_empty()).then_some((i + 1, line))
        })
    }

    fn recognizable(&self, kind: Kind) -> bool {
        // Recognize structure independently of date validity. Otherwise
        // adding a valid sibling changes which damaged records survive.
        self.lines().any(|(_, line)| match kind {
            Kind::LaunchDic => launch_path(line.split_once('|').map_or(line, |(p, _)| p)),
            Kind::GeneralDb => {
                let mut fields = line.split('|').skip(1);
                db_identity(
                    fields.next().unwrap_or_default(),
                    fields.next().unwrap_or_default(),
                )
            }
        })
    }
    fn records(&self, kind: Kind) -> impl Iterator<Item = Record> {
        self.lines().map(move |(number, line)| {
            let mut record = match kind {
                Kind::LaunchDic => launch_line(number, line),
                Kind::GeneralDb => general_line(number, line),
            };
            record.problems.extend(self.file_problems.iter().cloned());
            record
        })
    }
}

/// Why a file gave no records.
enum Skip {
    /// No line in the format of the file its name says it is.
    NotLog(String),
    /// It could not be read.
    Unreadable(String),
}

/// Read one file. A file without a single line in its format (empty, or another file with the
/// same name) gives no records.
fn read_source(source: &Source) -> Result<Parsed, Skip> {
    let size = source
        .path
        .metadata()
        .map_err(|e| Skip::Unreadable(e.to_string()))?
        .len();
    if size > MAX_FILE_SIZE {
        return Err(Skip::Unreadable(format!(
            "too large for a PCA log ({size} bytes)"
        )));
    }
    let mut data = Vec::with_capacity(size as usize);
    File::open(&source.path)
        .and_then(|f| f.take(MAX_FILE_SIZE + 1).read_to_end(&mut data))
        .map_err(|e| Skip::Unreadable(e.to_string()))?;
    if data.len() as u64 > MAX_FILE_SIZE {
        return Err(Skip::Unreadable(
            "log grew beyond the size limit while reading".into(),
        ));
    }
    let (text, file_problems) = decode(&data, source.kind);
    let mut parsed = Parsed {
        text,
        file_problems,
    };
    if !parsed.recognizable(source.kind) {
        return Err(Skip::NotLog(if parsed.lines().next().is_none() {
            "empty".into()
        } else {
            format!("no line is in the format of {}.txt", source.log)
        }));
    }
    if source.path.to_str().is_none() {
        parsed.file_problems.push(
            "The source path contains non-Unicode bytes; its displayed spelling uses U+FFFD".into(),
        );
    }
    Ok(parsed)
}

/// Run the command; returns the exit status.
pub fn run(opts: &PcaOptions) -> i32 {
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
            let Some(source) = Source::new(f.clone(), shown) else {
                report_error(
                    None,
                    &format!(
                        "Not a PCA log this command reads (PcaAppLaunchDic.txt or PcaGeneralDb<n>.txt): {}",
                        f.display()
                    ),
                );
                return 1;
            };
            vec![source]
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
                        "No PCA logs (PcaAppLaunchDic.txt or PcaGeneralDb<n>.txt) were found in {}",
                        d.display()
                    ),
                );
                return 1;
            }
            found
        }
        (None, None) => unreachable!("clap requires -f or -d"),
    };
    // Wait for a usable record before creating/truncating output. The
    // shared sink still checks all inputs for aliases before any write.
    let start_output = || {
        crate::registry::sink(opts.output.as_ref(), opts.clobber, data_on_stdout, || {
            sources.iter().map(|source| source.path.clone()).collect()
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
        p_label(no_color, "PCA logs: ", &fmt_num(sources.len()));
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
        match read_source(source) {
            Ok(parsed) => {
                if stats.logs == 0 {
                    records = match start_output() {
                        Ok(writer) => writer,
                        Err(msg) => {
                            if let Some(b) = &bar {
                                b.abandon();
                            }
                            report_error(None, &msg);
                            return 1;
                        }
                    };
                }
                stats.count_source(source);
                for record in parsed.records(source.kind) {
                    stats.count_record(&record);
                    if let Some(records) = records.as_mut()
                        && let Err(e) = records.write(source, &record)
                    {
                        if let Some(b) = &bar {
                            b.abandon();
                        }
                        report_error(None, &format!("Could not write the records: {e}"));
                        return 1;
                    }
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

    if stats.logs == 0 && stats.unreadable == 0 {
        report_error(None, "No supported PCA records were found");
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
    "TimeZone",
    "Log",
    "EventType",
    "RecordType",
    "Path",
    "PathUser",
    "Description",
    "Vendor",
    "Version",
    "ProgramID",
    "ExitCode",
    "Message",
    "SourceFile",
    "Line",
    "Problems",
];

fn zone(r: &Record) -> &'static str {
    if r.time.is_empty() { "" } else { "UTC" }
}

fn csv_row(source: &Source, r: &Record) -> Vec<String> {
    vec![
        r.time.clone(),
        zone(r).to_owned(),
        source.log.clone(),
        r.event.name().to_owned(),
        r.record_type.clone(),
        r.path.clone(),
        r.path_user(),
        r.description.clone(),
        r.vendor.clone(),
        r.version.clone(),
        r.program_id.clone(),
        r.exit_code.clone(),
        r.message.clone(),
        source.shown.clone(),
        r.line.to_string(),
        r.problems.join("; "),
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

fn json_record(source: &Source, r: &Record) -> Json {
    let mut record = Map::new();
    for (key, value) in [
        ("Time", text(&r.time)),
        ("TimeZone", text(zone(r))),
        ("Log", json!(source.log)),
        ("EventType", json!(r.event.name())),
        ("RecordType", text(&r.record_type)),
        ("Path", text(&r.path)),
        ("PathUser", text(&r.path_user())),
        ("Description", text(&r.description)),
        ("Vendor", text(&r.vendor)),
        ("Version", text(&r.version)),
        ("ProgramID", text(&r.program_id)),
        ("ExitCode", text(&r.exit_code)),
        ("Message", text(&r.message)),
        ("SourceFile", json!(source.shown)),
        ("Line", json!(r.line)),
        ("Problems", json!(r.problems)),
    ] {
        record.insert(key.into(), value);
    }
    Json::Object(record)
}

/// Where the records go, written one file at a time.
enum Records {
    Csv(Box<csv::Writer<Box<dyn Write>>>),
    /// Pretty JSON objects when `true`, else one object per line.
    Json(Box<dyn Write>, bool),
}

impl Records {
    fn new(out: Box<dyn Write>, output_type: PcaOutputType) -> io::Result<Self> {
        Ok(match output_type {
            PcaOutputType::Csv => {
                let mut csv = csv::Writer::from_writer(out);
                csv.write_record(crate::output_schema::labels(CSV_HEADER.iter().copied())?)?;
                Records::Csv(Box::new(csv))
            }
            PcaOutputType::Json => Records::Json(out, true),
            PcaOutputType::Jsonl => Records::Json(out, false),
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

/// What the summary counts.
#[derive(Default)]
struct Stats {
    /// Logs read.
    logs: usize,
    not_logs: usize,
    unreadable: usize,
    files: BTreeMap<&'static str, usize>,
    events: BTreeMap<&'static str, usize>,
    /// Each launched program's latest launch.
    launches: BTreeMap<String, String>,
    exits: BTreeMap<String, usize>,
    untimed: usize,
    problems: usize,
}

impl Stats {
    fn count_source(&mut self, source: &Source) {
        self.logs += 1;
        let file = match source.kind {
            Kind::LaunchDic => "PcaAppLaunchDic",
            Kind::GeneralDb => "PcaGeneralDb",
        };
        *self.files.entry(file).or_default() += 1;
    }

    fn count_record(&mut self, r: &Record) {
        *self.events.entry(r.event.name()).or_default() += 1;
        if r.time.is_empty() {
            self.untimed += 1;
        }
        if !r.problems.is_empty() {
            self.problems += 1;
        }
        match r.event {
            Event::LastLaunch if !r.time.is_empty() => {
                let latest = self.launches.entry(r.path.clone()).or_default();
                if latest.trim_end_matches('Z') < r.time.trim_end_matches('Z') {
                    *latest = r.time.clone();
                }
            }
            Event::AbnormalExit if !r.path.is_empty() => {
                *self.exits.entry(r.path.clone()).or_default() += 1
            }
            _ => {}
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
        "Logs parsed: ",
        &if stats.logs == 0 {
            "0".to_owned()
        } else {
            format!("{} ({})", fmt_num(stats.logs), counts(&stats.files))
        },
    );
    if stats.not_logs > 0 {
        p_label(
            no_color,
            "Empty or not in a PCA log format: ",
            &fmt_num(stats.not_logs),
        );
    }
    if stats.unreadable > 0 {
        p_label(no_color, "Could not read: ", &fmt_num(stats.unreadable));
    }
    let total: usize = stats.events.values().sum();
    p_label(
        no_color,
        "Records: ",
        &if total == 0 {
            "0".to_owned()
        } else {
            format!("{} ({})", fmt_num(total), counts(&stats.events))
        },
    );
    if stats.untimed > 0 {
        p_label(
            no_color,
            "Records without a time: ",
            &fmt_num(stats.untimed),
        );
    }
    if stats.problems > 0 {
        p_label(
            no_color,
            "Records with problems (see Problems): ",
            &fmt_num(stats.problems),
        );
    }
    if !stats.launches.is_empty() {
        p(None, "", true);
        p(JunteiColor::Orange.rdg(no_color), "Latest launches:", true);
        let mut list: Vec<(&String, &String)> = stats.launches.iter().collect();
        // With variable precision, the Z in :00Z sorts after :00.123Z.
        list.sort_by(|a, b| {
            b.1.trim_end_matches('Z')
                .cmp(a.1.trim_end_matches('Z'))
                .then(a.0.cmp(b.0))
        });
        for (path, time) in list.iter().take(MAX_PRINTED_VALUES) {
            p(None, &format!("  {time}  {path}"), true);
        }
        if list.len() > MAX_PRINTED_VALUES {
            p(
                None,
                &format!("  … and {} more", fmt_num(list.len() - MAX_PRINTED_VALUES)),
                true,
            );
        }
    }
    if !stats.exits.is_empty() {
        p(None, "", true);
        p(JunteiColor::Orange.rdg(no_color), "Abnormal exits:", true);
        let mut list: Vec<(&String, &usize)> = stats.exits.iter().collect();
        list.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        for (path, n) in list.iter().take(MAX_PRINTED_VALUES) {
            p(None, &format!("  {path} ({})", fmt_num(**n)), true);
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

    #[test]
    fn files_are_recognized_by_name() {
        assert_eq!(kind_of("PcaAppLaunchDic.txt"), Some(Kind::LaunchDic));
        assert_eq!(kind_of("pcageneraldb0.TXT"), Some(Kind::GeneralDb));
        assert_eq!(kind_of("PcaGeneralDb1.txt"), Some(Kind::GeneralDb));
        for name in [
            "PcaGeneralDb.txt",
            "PcaGeneralDbX.txt",
            "PcaGeneralDic.txt",
            "PcaAppLaunchDic.txt.bak",
        ] {
            assert_eq!(kind_of(name), None, "{name}");
        }
        let source = Source::new(PathBuf::from("pca/PcaGeneralDb1.txt"), String::new()).unwrap();
        assert_eq!(source.log, "PcaGeneralDb1");
    }

    #[test]
    fn launch_lines_split_at_the_last_bar_and_keep_cut_lines() {
        let r = launch_line(
            3,
            r"C:\Program Files\Everything\Everything.exe|2022-12-28 16:06:24.212",
        );
        assert_eq!(r.path, r"C:\Program Files\Everything\Everything.exe");
        assert_eq!(r.time, "2022-12-28T16:06:24.212Z");
        assert!(r.problems.is_empty());
        let cut = launch_line(4, r"C:\Users\alice\Downloads\r");
        assert_eq!(cut.time, "");
        assert_eq!(cut.path, r"C:\Users\alice\Downloads\r");
        assert!(cut.problems[0].starts_with("No time"));
        assert_eq!(cut.path_user(), "alice");
        let bad = launch_line(5, r"C:\a.exe|2022-02-30 10:00:00.000");
        assert_eq!(bad.time, "");
        assert_eq!(bad.problems, ["Not a time: 2022-02-30 10:00:00.000"]);
    }

    #[test]
    fn general_lines_name_their_record_types_and_exit_codes() {
        let r = general_line(
            1,
            r"2022-11-14 23:37:11.789|2|%programfiles%\windowsapps\x\msteamsupdate.exe|microsoft teams updater|microsoft corporation|22287.702.1670.9453|0006132687b1e64961e910ee21d4352afe0800000904|Abnormal process exit with code 0x4c7",
        );
        assert_eq!(r.event, Event::AbnormalExit);
        assert_eq!(r.record_type, "2");
        assert_eq!(r.time, "2022-11-14T23:37:11.789Z");
        assert_eq!(r.vendor, "microsoft corporation");
        assert_eq!(r.program_id, "0006132687b1e64961e910ee21d4352afe0800000904");
        assert_eq!(r.exit_code, "0x4c7");
        assert!(r.problems.is_empty());
        for (record_type, event) in [
            ("0", Event::InstallerFailed),
            ("1", Event::DriverBlocked),
            ("3", Event::PcaResolve),
            ("4", Event::Other),
        ] {
            let r = general_line(
                1,
                &format!("2023-01-01 00:00:00.000|{record_type}|\\a.exe|||||m|x"),
            );
            assert_eq!(r.event, event);
            // The message keeps a `|` it holds.
            assert_eq!(r.message, "m|x");
            assert_eq!(r.exit_code, "");
        }
        let short = general_line(9, r"2023-01-01 00:00:00.000|2|\a.exe");
        assert_eq!(short.problems, ["3 of 8 fields: the line is cut short"]);
        assert_eq!(short.path, r"\a.exe");
    }

    #[test]
    fn path_users_skip_redacted_names_and_variables() {
        let user = |path: &str| {
            let mut r = Record::at(1, Event::LastLaunch);
            r.path = path.into();
            r.path_user()
        };
        assert_eq!(user(r"C:\Users\Bob\AppData\Local\a.exe"), "Bob");
        assert_eq!(user(r"C:\Users\x\app.exe"), "x");
        assert_eq!(user(r"D:\Data\Users\Support\app.exe"), "");
        assert_eq!(user(r"\\server\Users\Support\app.exe"), "");
        assert_eq!(
            general_line(1, r"2024-01-01 00:00:00|2|\users\xxxxxxxx\a.exe|||||").path_user(),
            ""
        );
        assert_eq!(user(r"%USERPROFILE%\appdata\a.exe"), "");
        assert_eq!(user(r"\users\%username%\a.exe"), "");
        assert_eq!(user(r"C:\Program Files\a.exe"), "");
    }

    #[test]
    fn decoding_follows_each_files_encoding() {
        // The launch dictionary is CP-1252: 0xE9 is é.
        let (text, problems) = decode(
            b"C:\\caf\xe9.exe|2023-01-01 00:00:00.000\r\n",
            Kind::LaunchDic,
        );
        assert_eq!(text, "C:\\café.exe|2023-01-01 00:00:00.000\r\n");
        assert!(problems.is_empty());
        // The general database is UTF-16LE without a byte order mark; an unpaired surrogate is
        // reported.
        let mut data: Vec<u8> = "2023-01-01 00:00:00.000|2|\\a"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        data.extend(0xD800u16.to_le_bytes());
        let (text, problems) = decode(&data, Kind::GeneralDb);
        assert!(text.starts_with("2023-01-01 00:00:00.000|2|\\a"));
        assert_eq!(problems.len(), 1, "{problems:?}");
        // A general database copied as UTF-8 text (as plaso keeps its test file).
        let (text, problems) = decode("2023|é".as_bytes(), Kind::GeneralDb);
        assert_eq!((text.as_str(), problems.len()), ("2023|é", 0));
    }
}
