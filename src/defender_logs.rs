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

//! `parse-file defender-logs`: Microsoft Defender's protection logs (`MPLog-*.log`) and detection
//! logs (`MPDetection-*.log`) in `ProgramData\Microsoft\Windows Defender\Support`, read with Yamato
//! Security's ys-defender-history-parser. Defender keeps these text logs for weeks, apart from the
//! event logs, so they often still hold what ran and what was found after the event logs have
//! rolled over or were cleared: the programs Defender scanned files for, detections and what was
//! done about them, cloud lookups with file hashes, blocked files, exclusions, behavior monitoring
//! telemetry, and the service's starts, stops and versions.
//!
//! One record per entry the parser reads; the many other lines are Defender's own troubleshooting
//! noise and are not exported. The values most used in investigations have columns of their own
//! (threat, process, process ID, path, command line, hashes, action); every other value is kept in
//! `Details` under the label Defender wrote. Times are the ones Defender wrote: UTC when the line
//! says so, otherwise without an offset and marked as such, never shifted by a guess.

use crate::cli::{DefenderLogsOptions, DefenderLogsOutputType};
use crate::color::JunteiColor;
use crate::powershell_history::parts;
use crate::progress;
use crate::util::{self, error_msg, fmt_num, p, p_label};
use defender::{Entry, EntryKind, MpLog, Time};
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
/// Larger files are not read.
const MAX_FILE_SIZE: u64 = 512 * 1024 * 1024;

/// The files `-d`, `auto-parse` and disk-image staging select: `MPLog-<date>-<time>.log` and
/// `MPDetection-<date>-<time>.log`, by name, in any folder.
pub(crate) fn is_log_path(path: &Path) -> bool {
    path.file_name()
        .is_some_and(|name| defender::is_mplog_name(&name.to_string_lossy()))
}

/// `Log`: which of the two logs a file is, by its name.
fn log_name(path: &Path) -> &'static str {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    if name.starts_with("mpdetection-") {
        "MPDetection"
    } else {
        "MPLog"
    }
}

/// One log to read.
struct Source {
    path: PathBuf,
    log: &'static str,
    /// `SourceFile`: the path below the input directory with `/` between its names, or the name
    /// of a file given with `-f`. Never an absolute path.
    shown: String,
}

impl Source {
    fn new(path: PathBuf, shown: String) -> Self {
        Self {
            log: log_name(&path),
            path,
            shown,
        }
    }
}

/// The logs under `dir`, in path order.
fn find_logs(dir: &Path) -> Vec<Source> {
    util::find_files(dir, defender::is_mplog_name)
        .into_iter()
        .map(|path| {
            let shown = parts(path.strip_prefix(dir).unwrap_or(&path)).join("/");
            Source::new(path, shown)
        })
        .collect()
}

// --- records -------------------------------------------------------------------------------

/// The columns read from the labels Defender writes, each from the first of its labels an entry
/// has. A value read into a column is not repeated in `Details`.
const COLUMNS: [(&str, &[&str]); 8] = [
    ("ThreatName", &["ThreatName", "Threat Name"]),
    ("Process", &["ProcessImageName", "Process", "ImagePath"]),
    ("ProcessID", &["Pid", "pid", "ProcessID", "PID"]),
    ("Path", &["Path", "Resource Path"]),
    ("CommandLine", &["CommandLine"]),
    ("SHA1", &["Sha1", "File to act on SHA1"]),
    ("SHA256", &["Sha256", "ImagePathHash"]),
    ("Action", &["Action"]),
];

/// Whether `value` can stand in column `column`: a hash column takes only a hash of its length,
/// so that a value of another kind stays in `Details` under its own label.
fn fits(column: &str, value: &str) -> bool {
    let hex = |len: usize| value.len() == len && value.bytes().all(|b| b.is_ascii_hexdigit());
    match column {
        "SHA1" => hex(40),
        "SHA256" => hex(64),
        _ => !value.is_empty(),
    }
}

/// Detection events can contain both the command and Defender's internal
/// representation in one Target. Keep Target verbatim in Details. A literal
/// semicolon inside a command is not a delimiter by itself.
fn detection_command(entry: &Entry) -> Option<&str> {
    if !matches!(
        entry.kind,
        EntryKind::DetectionAdd | EntryKind::DetectionEvent | EntryKind::DetectionClean
    ) {
        return None;
    }
    let command = entry.get("Target")?.strip_prefix("CmdLine:")?;
    let command = command
        .split_once(";internalCmdLine:")
        .map_or(command, |(text, _)| text);
    (!command.trim().is_empty()).then_some(command)
}

/// One record: an entry, its column values and the rest of its values.
struct Record<'a> {
    entry: &'a Entry,
    columns: [&'a str; COLUMNS.len()],
    /// The values not in a column, in the order Defender wrote them.
    details: Vec<(&'a str, &'a str)>,
    problems: Vec<String>,
}

impl<'a> Record<'a> {
    fn new(entry: &'a Entry, problems: Vec<String>) -> Self {
        let mut used = vec![false; entry.fields.len()];
        let mut columns = [""; COLUMNS.len()];
        for (slot, (column, labels)) in columns.iter_mut().zip(COLUMNS) {
            let found = labels.iter().find_map(|label| {
                entry
                    .fields
                    .iter()
                    .enumerate()
                    .find(|(i, (l, v))| !used[*i] && l == label && fits(column, v))
            });
            if let Some((i, (_, value))) = found {
                used[i] = true;
                *slot = value;
            } else if column == "CommandLine"
                && let Some(command) = detection_command(entry)
            {
                *slot = command;
            }
        }
        let details = entry
            .fields
            .iter()
            .zip(&used)
            .filter(|(_, used)| !**used)
            .map(|((label, value), _)| (label.as_str(), value.as_str()))
            .collect();
        Self {
            entry,
            columns,
            details,
            problems,
        }
    }

    fn time(&self) -> String {
        self.entry.time.map(time_text).unwrap_or_default()
    }

    fn zone(&self) -> &'static str {
        self.entry
            .time
            .map_or("", |time| zone_label(self.entry.kind, time))
    }

    /// `Details` in the CSV: `Label: value` in the order written.
    fn details_text(&self) -> String {
        self.details
            .iter()
            .map(|(label, value)| format!("{label}: {value}"))
            .collect::<Vec<_>>()
            .join("; ")
    }

    /// `Details` in JSON: the values by label, a label written more than once (a block's
    /// resources, its lists of exclusions) with all its values in order.
    fn details_json(&self) -> Json {
        let mut map: Map<String, Json> = Map::new();
        for (label, value) in &self.details {
            match map.get_mut(*label) {
                None => {
                    map.insert((*label).to_owned(), json!(value));
                }
                Some(Json::Array(values)) => values.push(json!(value)),
                Some(first) => *first = json!([first.take(), value]),
            }
        }
        Json::Object(map)
    }
}

/// The `Time` column: RFC 3339 UTC to the precision written, or without an offset
/// (`YYYY-MM-DD HH:MM:SS[.fff]`) when the log doesn't say the zone, as
/// `super-timeline --assume-offset` reads it.
fn time_text(time: Time) -> String {
    let iso = time.to_iso8601();
    if time.is_utc() {
        iso
    } else {
        iso.replacen('T', " ", 1)
    }
}

/// The `TimeZone` column. Defender writes the resource scan and threat action blocks in the
/// computer's local time; other times without a zone are newer logs' lines whose service log
/// header doesn't show them to be UTC, or a detection log's, and their zone is not known.
fn zone_label(kind: EntryKind, time: Time) -> &'static str {
    if time.is_utc() {
        "UTC"
    } else if matches!(kind, EntryKind::ResourceScan | EntryKind::ThreatAction) {
        "Local"
    } else {
        "Unknown"
    }
}

/// What one file gave.
struct Parsed {
    log: MpLog,
    /// The log's problems for each entry (by its index), and the file's own problems.
    entry_problems: BTreeMap<usize, Vec<String>>,
    file_problems: Vec<String>,
}

impl Parsed {
    /// A problem about a block cut short (`line <n>: …`) goes to the entry starting on that line;
    /// the others are the file's and go to every entry.
    fn new(log: MpLog, mut file_problems: Vec<String>) -> Self {
        let mut entry_problems: BTreeMap<usize, Vec<String>> = BTreeMap::new();
        for problem in &log.problems {
            let line = problem
                .strip_prefix("line ")
                .and_then(|rest| rest.split_once(':'))
                .and_then(|(n, _)| n.parse::<usize>().ok());
            // Entries follow source line order. Repeatedly searching from the
            // start makes damaged logs with many cut blocks quadratic.
            match line.and_then(|line| log.entries.binary_search_by_key(&line, |e| e.line).ok()) {
                Some(index) => entry_problems
                    .entry(index)
                    .or_default()
                    .push(problem.clone()),
                None => file_problems.push(problem.clone()),
            }
        }
        Self {
            log,
            entry_problems,
            file_problems,
        }
    }

    fn records(&self) -> impl Iterator<Item = Record<'_>> {
        self.log.entries.iter().enumerate().map(|(i, entry)| {
            let mut problems = self.entry_problems.get(&i).cloned().unwrap_or_default();
            problems.extend(self.file_problems.iter().cloned());
            Record::new(entry, problems)
        })
    }
}

// --- reading -------------------------------------------------------------------------------

/// Why a file gave no records.
enum Skip {
    /// Not a log of this command (empty, or no text).
    NotLog(String),
    /// It could not be read.
    Unreadable(String),
}

/// Read one file. An empty log (Defender creates the detection log before it writes to it, with
/// a byte order mark only) gives no records.
fn read_source(source: &Source) -> Result<Parsed, Skip> {
    let size = source
        .path
        .metadata()
        .map_err(|e| Skip::Unreadable(e.to_string()))?
        .len();
    if size > MAX_FILE_SIZE {
        return Err(Skip::Unreadable(format!(
            "too large for a log of this command ({size} bytes)"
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
    let body = data
        .strip_prefix(&[0xFF, 0xFE])
        .or_else(|| data.strip_prefix(&[0xEF, 0xBB, 0xBF]))
        .unwrap_or(&data);
    if body.iter().all(|b| b.is_ascii_whitespace() || *b == 0) {
        return Err(Skip::NotLog("empty".into()));
    }
    let mut file_problems = Vec::new();
    if source.path.to_str().is_none() {
        file_problems.push(
            "The source path contains non-Unicode bytes; its displayed spelling uses U+FFFD".into(),
        );
    }
    let log = defender::read_mplog(&data);
    if log.entries.is_empty() {
        let mut why = String::from("no supported Defender entries in this file");
        for problem in log.problems.iter().chain(&file_problems) {
            why.push_str(". ");
            why.push_str(problem);
        }
        return Err(Skip::NotLog(why));
    }
    Ok(Parsed::new(log, file_problems))
}

/// Run the command; returns the exit status.
pub fn run(opts: &DefenderLogsOptions) -> i32 {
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
            if !is_log_path(f) {
                report_error(
                    None,
                    &format!(
                        "Not a Defender log this command reads (MPLog-*.log or MPDetection-*.log): {}",
                        f.display()
                    ),
                );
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
                        "No Defender logs (MPLog-*.log or MPDetection-*.log) were found in {}",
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
        p_label(no_color, "Defender logs: ", &fmt_num(sources.len()));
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
                stats.count(source, &parsed);
                if let Some(records) = records.as_mut()
                    && let Err(e) = records.write(source, &parsed)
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

    // An empty detection log is normal. Let auto-parse distinguish no
    // usable evidence from failure to open a log or write the output.
    if stats.logs == 0 && stats.unreadable == 0 {
        report_error(None, "No supported Defender log entries were found");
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
    "EntryType",
    "ThreatName",
    "Process",
    "ProcessID",
    "Path",
    "CommandLine",
    "SHA1",
    "SHA256",
    "Action",
    "Details",
    "SourceFile",
    "Line",
    "Problems",
];

fn csv_row(source: &Source, r: &Record<'_>) -> Vec<String> {
    let mut row = vec![
        r.time(),
        r.zone().to_owned(),
        source.log.to_owned(),
        r.entry.kind.name().to_owned(),
    ];
    row.extend(r.columns.iter().map(|value| (*value).to_owned()));
    row.extend([
        r.details_text(),
        source.shown.clone(),
        r.entry.line.to_string(),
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

fn json_record(source: &Source, r: &Record<'_>) -> Json {
    let mut record = Map::new();
    record.insert("Time".into(), text(&r.time()));
    record.insert("TimeZone".into(), text(r.zone()));
    record.insert("Log".into(), json!(source.log));
    record.insert("EntryType".into(), json!(r.entry.kind.name()));
    for ((column, _), value) in COLUMNS.iter().zip(r.columns) {
        record.insert((*column).into(), text(value));
    }
    record.insert("Details".into(), r.details_json());
    record.insert("SourceFile".into(), json!(source.shown));
    record.insert("Line".into(), json!(r.entry.line));
    record.insert("Problems".into(), json!(r.problems));
    Json::Object(record)
}

/// Where the records go, written one file at a time.
enum Records {
    Csv(Box<csv::Writer<Box<dyn Write>>>),
    /// Pretty JSON objects when `true`, else one object per line.
    Json(Box<dyn Write>, bool),
}

impl Records {
    fn new(out: Box<dyn Write>, output_type: DefenderLogsOutputType) -> io::Result<Self> {
        Ok(match output_type {
            DefenderLogsOutputType::Csv => {
                let mut csv = csv::Writer::from_writer(out);
                csv.write_record(crate::output_schema::labels(CSV_HEADER.iter().copied())?)?;
                Records::Csv(Box::new(csv))
            }
            DefenderLogsOutputType::Json => Records::Json(out, true),
            DefenderLogsOutputType::Jsonl => Records::Json(out, false),
        })
    }

    fn write(&mut self, source: &Source, parsed: &Parsed) -> io::Result<()> {
        for record in parsed.records() {
            match self {
                Records::Csv(csv) => csv.write_record(csv_row(source, &record))?,
                Records::Json(out, pretty) => {
                    crate::output_schema::write_json(
                        &mut *out,
                        &json_record(source, &record),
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
    kinds: BTreeMap<&'static str, usize>,
    entries: BTreeMap<&'static str, usize>,
    threats: BTreeMap<String, usize>,
    exclusions: BTreeMap<String, usize>,
    untimed: usize,
    zone_unknown: usize,
    problems: usize,
}

impl Stats {
    fn count(&mut self, source: &Source, parsed: &Parsed) {
        self.logs += 1;
        *self.kinds.entry(source.log).or_default() += 1;
        if !parsed.file_problems.is_empty() || !parsed.entry_problems.is_empty() {
            self.problems += 1;
        }
        for entry in &parsed.log.entries {
            *self.entries.entry(entry.kind.name()).or_default() += 1;
            match entry.time {
                None => self.untimed += 1,
                Some(time) if !time.is_utc() => self.zone_unknown += 1,
                Some(_) => {}
            }
            let threat = entry.get("ThreatName").or_else(|| entry.get("Threat Name"));
            if let Some(threat) = threat.filter(|t| !t.is_empty()) {
                *self.threats.entry(threat.to_owned()).or_default() += 1;
            }
            if matches!(
                entry.kind,
                EntryKind::Exclusion | EntryKind::ProcessExclusion
            ) && let Some(path) = entry.get("Path")
            {
                *self.exclusions.entry(path.to_owned()).or_default() += 1;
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
            format!("{} ({})", fmt_num(stats.logs), counts(&stats.kinds))
        },
    );
    if stats.not_logs > 0 {
        p_label(no_color, "Empty or not read: ", &fmt_num(stats.not_logs));
    }
    if stats.unreadable > 0 {
        p_label(no_color, "Could not read: ", &fmt_num(stats.unreadable));
    }
    if stats.problems > 0 {
        p_label(
            no_color,
            "Logs with problems (see Problems): ",
            &fmt_num(stats.problems),
        );
    }
    let total: usize = stats.entries.values().sum();
    p_label(
        no_color,
        "Entries: ",
        &if total == 0 {
            "0".to_owned()
        } else {
            format!("{} ({})", fmt_num(total), counts(&stats.entries))
        },
    );
    if stats.zone_unknown > 0 {
        p_label(
            no_color,
            "Entries with a time written without its zone: ",
            &fmt_num(stats.zone_unknown),
        );
    }
    if stats.untimed > 0 {
        p_label(
            no_color,
            "Entries without a time: ",
            &fmt_num(stats.untimed),
        );
    }
    print_list("Threats:", &stats.threats, no_color);
    print_list(
        "Exclusions logged (Defender's own included):",
        &stats.exclusions,
        no_color,
    );
    p(None, "", true);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logs_are_recognized_by_name() {
        for path in [
            "C/ProgramData/Microsoft/Windows Defender/Support/MPLog-20220310-113238.log",
            "Support/MPDetection-20210213-115635.log",
            "mplog-20231017-224350.LOG",
        ] {
            assert!(is_log_path(Path::new(path)), "{path}");
        }
        for path in [
            "Support/MPLog-20220310-113238.log.bak",
            "Support/MpCmdRun.log",
            "Support/MPLog.txt",
        ] {
            assert!(!is_log_path(Path::new(path)), "{path}");
        }
        assert_eq!(log_name(Path::new("a/MPDetection-1-2.log")), "MPDetection");
        assert_eq!(log_name(Path::new("a/MPLog-1-2.log")), "MPLog");
    }

    fn entry(kind: EntryKind, fields: &[(&str, &str)]) -> Entry {
        Entry {
            line: 7,
            time: None,
            kind,
            fields: fields
                .iter()
                .map(|(l, v)| ((*l).to_owned(), (*v).to_owned()))
                .collect(),
        }
    }

    #[test]
    fn columns_take_the_first_label_found_and_details_keep_the_rest_in_order() {
        let e = entry(
            EntryKind::BmTelemetry,
            &[
                ("GUID", "{842EBF60-073D-2EB3-9A53-F0AFAC69CE17}"),
                ("TelemetryName", "Behavior:Win32/ConsoleDrop.B"),
                ("ProcessID", "6384"),
                ("ImagePath", "C:\\Windows\\System32\\cmd.exe"),
                (
                    "ImagePathHash",
                    "B99D61D874728EDC0918CA0EB10EAB93D381E7367E377406E65963366C874450",
                ),
            ],
        );
        let r = Record::new(&e, vec![]);
        assert_eq!(
            r.columns,
            [
                "",
                "C:\\Windows\\System32\\cmd.exe",
                "6384",
                "",
                "",
                "",
                "B99D61D874728EDC0918CA0EB10EAB93D381E7367E377406E65963366C874450",
                "",
            ]
        );
        assert_eq!(
            r.details_text(),
            "GUID: {842EBF60-073D-2EB3-9A53-F0AFAC69CE17}; TelemetryName: Behavior:Win32/ConsoleDrop.B"
        );
    }

    #[test]
    fn a_hash_column_takes_only_a_hash_and_repeated_labels_stay_in_details() {
        let e = entry(
            EntryKind::ResourceScan,
            &[
                ("Resource Schema", "file"),
                ("Resource Path", "C:\\a.bat"),
                ("Threat Name", "Trojan:BAT/Vigorf.A"),
                ("Resource Schema", "file"),
                ("Resource Path", "C:\\b.bat"),
                ("Sha1", "not a hash"),
            ],
        );
        let r = Record::new(&e, vec![]);
        assert_eq!(r.columns[0], "Trojan:BAT/Vigorf.A");
        assert_eq!(r.columns[3], "C:\\a.bat");
        assert_eq!(r.columns[5], "");
        assert_eq!(
            r.details_json(),
            json!({
                "Resource Schema": ["file", "file"],
                "Resource Path": "C:\\b.bat",
                "Sha1": "not a hash",
            })
        );
    }

    #[test]
    fn cut_short_blocks_are_the_entrys_problem_and_others_the_files() {
        let text = "BEGIN BM telemetry\nGUID:{1}\nProcessID:4\n\
            2022-03-10T16:34:25.386Z Service started - Microsoft Defender Antivirus (A-B)\n";
        let parsed = Parsed::new(defender::read_mplog(text.as_bytes()), vec!["path".into()]);
        let records: Vec<_> = parsed.records().collect();
        assert_eq!(records.len(), 2);
        assert_eq!(records[0].problems.len(), 2, "{:?}", records[0].problems);
        assert!(records[0].problems[0].starts_with("line 1: BmTelemetry without its end"));
        assert_eq!(records[1].problems, ["path"]);
    }

    #[test]
    fn times_without_a_zone_have_no_offset_and_say_whether_they_are_local() {
        let text = "Begin Resource Scan\nStart Time:03-10-2022 14:49:22\nEnd Scan\n\
            2022-03-10T19:49:22.665Z Service started - Microsoft Defender Antivirus (A-B)\n";
        let log = defender::read_mplog(text.as_bytes());
        let scan = Record::new(&log.entries[0], vec![]);
        assert_eq!(
            (scan.time().as_str(), scan.zone()),
            ("2022-03-10 14:49:22", "Local")
        );
        let started = Record::new(&log.entries[1], vec![]);
        assert_eq!(
            (started.time().as_str(), started.zone()),
            ("2022-03-10T19:49:22.665Z", "UTC")
        );
    }
}
