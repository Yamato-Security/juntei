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

//! `parse-file powershell-transcript`: the transcripts PowerShell writes with `Start-Transcript`
//! or when transcription is turned on by policy (`PowerShell_transcript.<host>.<id>.<time>.txt`).
//!
//! A transcript holds one or more sessions. Each starts with a header between lines of 22
//! asterisks: a title, the start time, the user, the run-as user, the configuration name, the
//! machine and its OS version, the host application's command line (which can span lines), the
//! process ID and the `$PSVersionTable` values. After it come the commands, each as the prompt
//! followed by the command text, and their output. With invocation headers, each command is
//! preceded by its start time between lines of asterisks. A footer gives the end time.
//!
//! Windows PowerShell 5.1 translates the labels and titles (German writes `Startzeit` and
//! `Befehlsstartzeit`), so the header is read by position, and times are recognized by their
//! fixed 14-digit form. All times are the machine's local time, without an offset.
//!
//! One record per header, command, block of output and footer, in file order, with the text as
//! written. Nothing is taken from the files' own times.

use crate::cli::{PowerShellTranscriptOptions, PowerShellTranscriptOutputType};
use crate::color::JunteiColor;
use crate::powershell_history::parts;
use crate::progress;
use crate::util::{self, error_msg, fmt_num, p, p_label};
use chrono::NaiveDate;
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
const MAX_FILE_SIZE: u64 = 256 * 1024 * 1024;
/// The most lines one command can continue onto when its text is incomplete on its prompt line.
const MAX_COMMAND_LINES: usize = 1000;
/// The line PowerShell writes around headers, footers and command start times.
const SEPARATOR: &str = "**********************";
/// Longest summary value shown on one line.
const MAX_SHOWN_CHARS: usize = 100;

fn is_transcript_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.len() > "powershell_transcript..txt".len()
        && lower.starts_with("powershell_transcript.")
        && lower.ends_with(".txt")
}

/// The files `-d`, `auto-parse` and disk-image staging select: `PowerShell_transcript.*.txt`, the
/// name PowerShell gives a transcript without `-Path`, in any folder.
pub(crate) fn is_transcript_path(path: &Path) -> bool {
    path.file_name()
        .is_some_and(|name| is_transcript_name(&name.to_string_lossy()))
}

/// One file to read.
struct Source {
    path: PathBuf,
    /// `SourceFile`: the path below the input directory with `/` between its names, or the name
    /// of a file given with `-f`. Never an absolute path.
    shown: String,
}

/// The transcripts under `dir`, in path order.
fn find_transcripts(dir: &Path) -> Vec<Source> {
    util::find_files(dir, is_transcript_name)
        .into_iter()
        .map(|path| {
            let shown = parts(path.strip_prefix(dir).unwrap_or(&path)).join("/");
            Source { path, shown }
        })
        .collect()
}

// --- text ----------------------------------------------------------------------------------

/// Whether the text is UTF-16LE without a byte order mark: a run of ASCII characters each
/// followed by a zero byte.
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

/// The text of a file and what its decoding found. PowerShell writes UTF-8 (Windows PowerShell
/// with a byte order mark), or keeps the encoding of a file it appends to.
fn decode(data: &[u8]) -> (String, Vec<String>) {
    let mut problems = Vec::new();
    if let Some(body) = data.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        return (utf8(body, &mut problems), problems);
    }
    if let Some(body) = data.strip_prefix(&[0xFF, 0xFE]) {
        return utf16(body, false, problems);
    }
    if let Some(body) = data.strip_prefix(&[0xFE, 0xFF]) {
        return utf16(body, true, problems);
    }
    if looks_utf16le(data) {
        return utf16(data, false, problems);
    }
    (utf8(data, &mut problems), problems)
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

fn utf16(data: &[u8], big_endian: bool, mut problems: Vec<String>) -> (String, Vec<String>) {
    let (pairs, rest) = data.as_chunks::<2>();
    if !rest.is_empty() {
        problems.push("The file ends in the middle of a UTF-16 character".into());
    }
    let units: Vec<u16> = pairs
        .iter()
        .map(|&p| {
            if big_endian {
                u16::from_be_bytes(p)
            } else {
                u16::from_le_bytes(p)
            }
        })
        .collect();
    let text = String::from_utf16(&units).unwrap_or_else(|_| {
        problems.push(
            "The file is not valid UTF-16 (an unpaired surrogate); it is shown as U+FFFD".into(),
        );
        String::from_utf16_lossy(&units)
    });
    (text, problems)
}

// --- times ---------------------------------------------------------------------------------

/// A `label: yyyyMMddHHmmss` line's time as written: the start, end and command start times.
fn stamp(line: &str) -> Option<&str> {
    let (label, value) = split_label(line)?;
    let value = value.trim();
    (!label.trim().is_empty()
        && label.chars().count() <= 64
        && value.len() == 14
        && value.bytes().all(|b| b.is_ascii_digit()))
    .then_some(value)
}

/// `yyyyMMddHHmmss` as `YYYY-MM-DD HH:MM:SS`, when it is a real date and time.
fn local_time(written: &str) -> Option<String> {
    let n = |range: std::ops::Range<usize>| written.get(range)?.parse::<u32>().ok();
    let date = NaiveDate::from_ymd_opt(n(0..4)? as i32, n(4..6)?, n(6..8)?)?;
    let at = date.and_hms_opt(n(8..10)?, n(10..12)?, n(12..14)?)?;
    Some(at.format("%Y-%m-%d %H:%M:%S").to_string())
}

/// A time for a record: the formatted time, or a problem saying why there is none.
fn timed(written: &str, problems: &mut Vec<String>) -> String {
    local_time(written).unwrap_or_else(|| {
        problems.push(format!("Not a valid time: {written}"));
        String::new()
    })
}

// --- headers -------------------------------------------------------------------------------

/// A session's header. Windows PowerShell translates the labels, so the values are taken by
/// position.
#[derive(Clone, Debug, Default, PartialEq)]
struct Header {
    /// The session's number in the file, from 1.
    number: usize,
    start: String,
    username: String,
    run_as: String,
    configuration: String,
    machine: String,
    os_version: String,
    host_application: String,
    process_id: String,
    ps_version: String,
    ps_edition: String,
    /// The title, the other `$PSVersionTable` values and any line in no known place, by label.
    details: Vec<(String, String)>,
}

/// A line's label and value, at its first colon (or full-width colon).
fn split_label(line: &str) -> Option<(&str, &str)> {
    let at = line.find([':', '\u{FF1A}'])?;
    let colon = line[at..].chars().next()?.len_utf8();
    Some((&line[..at], &line[at + colon..]))
}

/// A header line's value, without the spaces around it.
fn value(line: &str) -> &str {
    split_label(line).map_or("", |(_, v)| v.trim())
}

fn digits(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit())
}

/// A `$PSVersionTable` line: a name of ASCII letters and digits, and a value other than a number
/// (the process ID before them has a translated label and a number).
fn version_line(line: &str) -> Option<(&str, &str)> {
    let (key, value) = split_label(line)?;
    let value = value.trim();
    (key.starts_with(|c: char| c.is_ascii_alphabetic())
        && key.bytes().all(|b| b.is_ascii_alphanumeric())
        && !digits(value))
    .then_some((key, value))
}

/// `NAME (OS version)`, as the machine line's value is.
fn machine_value(value: &str) -> Option<(&str, &str)> {
    let (name, os) = value.split_once(" (")?;
    let os = os.strip_suffix(')')?;
    (!name.is_empty() && !name.contains(char::is_whitespace)).then_some((name, os))
}

impl Header {
    fn set_machine(&mut self, value: &str) {
        match machine_value(value) {
            Some((name, os)) => {
                self.machine = name.to_owned();
                self.os_version = os.to_owned();
            }
            None => self.machine = value.to_owned(),
        }
    }

    fn set_version(&mut self, key: &str, value: &str) {
        match key {
            "PSVersion" => self.ps_version = value.to_owned(),
            "PSEdition" => self.ps_edition = value.to_owned(),
            _ => self.details.push((key.to_owned(), value.to_owned())),
        }
    }

    /// Read a header: its title, and the lines after it up to the closing line of asterisks,
    /// the first of them the start time.
    fn read(title: &str, lines: &[&str], problems: &mut Vec<String>) -> Self {
        let mut header = Header::default();
        header
            .details
            .push(("Title".into(), title.trim().to_owned()));
        header.start = timed(value(lines[0]), problems);
        let rest = &lines[1..];
        // Windows PowerShell 5.x and PowerShell 7: the user, the run-as user, the configuration
        // name, the machine, the host application's command line (on as many lines as it has),
        // the process ID, then the `$PSVersionTable` values. The values are found from the end,
        // so that nothing in the command line can move the other fields.
        let mut versions = rest.len();
        while versions > 0 && version_line(rest[versions - 1]).is_some() {
            versions -= 1;
        }
        let pid = versions
            .checked_sub(1)
            .filter(|&pid| pid >= 3 && digits(value(rest[pid])));
        if let Some(pid) = pid {
            let machine_at = |at: usize| at < pid && machine_value(value(rest[at])).is_some();
            // Without a configuration name line, the machine is the third line.
            let machine = if machine_at(3) {
                3
            } else if machine_at(2) {
                2
            } else {
                3.min(pid - 1)
            };
            header.username = value(rest[0]).to_owned();
            header.run_as = value(rest[1]).to_owned();
            if machine == 3 {
                header.configuration = value(rest[2]).to_owned();
            }
            header.set_machine(value(rest[machine]));
            if machine + 1 < pid {
                let first = split_label(rest[machine + 1]).map_or("", |(_, v)| v.trim_start());
                let mut host = vec![first];
                host.extend(&rest[machine + 2..pid]);
                header.host_application = host.join("\n").trim_end().to_owned();
            }
            header.process_id = value(rest[pid]).to_owned();
            for line in &rest[versions..] {
                if let Some((key, v)) = version_line(line) {
                    header.set_version(key, v);
                }
            }
            return header;
        }
        // Any other layout (PowerShell 2.0 to 4.0 wrote only the user and the machine, with
        // spaces before the colons): by the English and German labels.
        let mut in_host = false;
        for &line in rest {
            let Some((label, v)) = split_label(line) else {
                // A line without a label continues the host application, or is kept as it is.
                if in_host {
                    header.host_application.push('\n');
                    header.host_application.push_str(line);
                } else if !line.trim().is_empty() {
                    header.details.push(("Text".into(), line.trim().to_owned()));
                }
                continue;
            };
            let v = v.trim();
            in_host = false;
            match label.trim().to_lowercase().as_str() {
                "username" | "benutzername" => header.username = v.to_owned(),
                "runas user" | "runas-benutzer" => header.run_as = v.to_owned(),
                "configuration name" | "konfigurationsname" => header.configuration = v.to_owned(),
                "machine" | "computer" => header.set_machine(v),
                "host application" | "hostanwendung" => {
                    header.host_application = v.to_owned();
                    in_host = true;
                }
                "process id" | "prozess-id" => header.process_id = v.to_owned(),
                _ => match version_line(line) {
                    Some((key, v)) => header.set_version(key, v),
                    None => header.details.push((label.trim().to_owned(), v.to_owned())),
                },
            }
        }
        header.host_application = header.host_application.trim_end().to_owned();
        header
    }
}

// --- commands ------------------------------------------------------------------------------

/// The default prompt at the start of a command line: `PS C:\path> `, `PS>` (without a host
/// prompt, as in remote and policy transcripts), `PS C:\>> ` (a nested prompt) and
/// `[server]: PS C:\path> ` (a remote session). A custom prompt is not recognized.
#[derive(Debug, PartialEq)]
struct Prompt<'a> {
    /// The prompt as written, without the space after it.
    text: &'a str,
    /// The location in the prompt, if it has one.
    location: &'a str,
    /// The computer in a remote session's prompt.
    remote: &'a str,
    /// The command after the prompt.
    command: &'a str,
}

fn prompt(line: &str) -> Option<Prompt<'_>> {
    let mut rest = line;
    let mut remote = "";
    if let Some(after) = rest.strip_prefix('[') {
        let close = after.find("]: ")?;
        remote = &after[..close];
        if remote.is_empty() || remote.contains(['[', ']']) {
            return None;
        }
        rest = &after[close + 3..];
    }
    rest = rest.strip_prefix("PS")?;
    let mut location = "";
    if let Some(after) = rest.strip_prefix(' ') {
        let end = after.find('>')?;
        location = &after[..end];
        if location.trim().is_empty() || location.ends_with(char::is_whitespace) {
            return None;
        }
        rest = &after[end..];
    }
    rest = rest.strip_prefix('>')?;
    rest = rest.trim_start_matches('>');
    let text = &line[..line.len() - rest.len()];
    Some(Prompt {
        text,
        location,
        remote,
        command: rest.strip_prefix(' ').unwrap_or(rest),
    })
}

/// Where PowerShell's parser is in a command, to tell whether the command goes on to the next
/// line as the console lets it: in an open bracket, string, here-string or comment, or after a
/// line that ends with a backtick, a pipe or `&&`.
#[derive(Debug)]
struct Completeness {
    /// The innermost last; the command itself at the bottom.
    modes: Vec<Mode>,
    /// The last line ends with a backtick, a pipe or `&&`.
    continues: bool,
}

#[derive(Debug, PartialEq)]
enum Mode {
    /// Code, with its open brackets. `sub` marks a `$(...)` in a double-quoted string.
    Code {
        open: Vec<char>,
        sub: bool,
    },
    Single,
    Double,
    HereSingle,
    HereDouble,
    Comment,
}

fn single_quote(c: char) -> bool {
    matches!(c, '\'' | '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}')
}

fn double_quote(c: char) -> bool {
    matches!(c, '"' | '\u{201C}' | '\u{201D}' | '\u{201E}')
}

/// A `#` here starts a comment: at the start of a token.
fn comment_at(chars: &[char], i: usize) -> bool {
    i == 0
        || chars[i - 1].is_whitespace()
        || matches!(
            chars[i - 1],
            ';' | '|' | '&' | '(' | ')' | '{' | '}' | '[' | ',' | '='
        )
}

impl Completeness {
    fn new() -> Self {
        Self {
            modes: vec![Mode::Code {
                open: Vec::new(),
                sub: false,
            }],
            continues: false,
        }
    }

    fn complete(&self) -> bool {
        !self.continues
            && matches!(self.modes.as_slice(), [Mode::Code { open, .. }] if open.is_empty())
    }

    fn feed(&mut self, line: &str) {
        self.continues = false;
        let chars: Vec<char> = line.chars().collect();
        let mut i = 0;
        // A here-string ends at a line that starts with its quote and `@`.
        let closes = |quote: fn(char) -> bool| {
            chars.first().is_some_and(|&c| quote(c)) && chars.get(1) == Some(&'@')
        };
        match self.modes.last() {
            Some(Mode::HereSingle) if closes(single_quote) => {
                self.modes.pop();
                i = 2;
            }
            Some(Mode::HereDouble) if closes(double_quote) => {
                self.modes.pop();
                i = 2;
            }
            Some(Mode::HereSingle | Mode::HereDouble) => return,
            _ => {}
        }
        let mut last_code = [' ', ' '];
        while i < chars.len() {
            let c = chars[i];
            let next = chars.get(i + 1).copied();
            let Some(mode) = self.modes.last_mut() else {
                return;
            };
            match mode {
                Mode::Code { open, sub } => {
                    if !c.is_whitespace() {
                        last_code = [last_code[1], c];
                    }
                    match c {
                        '`' if next.is_none() => {
                            self.continues = true;
                            return;
                        }
                        '`' => i += 1,
                        '#' if comment_at(&chars, i) => break,
                        '<' if next == Some('#') => {
                            self.modes.push(Mode::Comment);
                            i += 1;
                        }
                        '@' if next.is_some_and(|n| single_quote(n) || double_quote(n))
                            && chars[i + 2..].iter().all(|c| c.is_whitespace()) =>
                        {
                            self.modes.push(if next.is_some_and(single_quote) {
                                Mode::HereSingle
                            } else {
                                Mode::HereDouble
                            });
                            return;
                        }
                        '(' | '{' | '[' => open.push(c),
                        ')' | '}' | ']' => {
                            let opening = match c {
                                ')' => '(',
                                '}' => '{',
                                _ => '[',
                            };
                            if open.last() == Some(&opening) {
                                open.pop();
                                if open.is_empty() && *sub {
                                    self.modes.pop();
                                }
                            }
                        }
                        c if single_quote(c) => self.modes.push(Mode::Single),
                        c if double_quote(c) => self.modes.push(Mode::Double),
                        _ => {}
                    }
                }
                Mode::Single => {
                    if single_quote(c) {
                        if next.is_some_and(single_quote) {
                            i += 1;
                        } else {
                            self.modes.pop();
                        }
                    }
                }
                Mode::Double => match c {
                    '`' => i += 1,
                    '$' if next == Some('(') => {
                        self.modes.push(Mode::Code {
                            open: vec!['('],
                            sub: true,
                        });
                        i += 1;
                    }
                    c if double_quote(c) => {
                        if next.is_some_and(double_quote) {
                            i += 1;
                        } else {
                            self.modes.pop();
                        }
                    }
                    _ => {}
                },
                Mode::Comment => {
                    if c == '#' && next == Some('>') {
                        self.modes.pop();
                        i += 1;
                    }
                }
                Mode::HereSingle | Mode::HereDouble => return,
            }
            i += 1;
        }
        self.continues = matches!(self.modes.last(), Some(Mode::Code { .. }))
            && (last_code[1] == '|' || last_code == ['&', '&']);
    }
}

// --- records -------------------------------------------------------------------------------

/// What a record is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Entry {
    TranscriptStart,
    Command,
    Output,
    TranscriptEnd,
}

impl Entry {
    fn name(self) -> &'static str {
        match self {
            Entry::TranscriptStart => "TranscriptStart",
            Entry::Command => "Command",
            Entry::Output => "Output",
            Entry::TranscriptEnd => "TranscriptEnd",
        }
    }
}

/// One record: a session's header (with the output before its first command), a command with
/// its output, a footer, or text outside any session.
#[derive(Debug)]
struct Record<'a> {
    entry: Entry,
    /// The session, as an index into `Transcript::sessions`.
    session: Option<usize>,
    time: String,
    prompt: &'a str,
    location: &'a str,
    remote: &'a str,
    command: Vec<&'a str>,
    /// Without blank lines before and after it.
    output: Vec<&'a str>,
    /// A footer's title.
    title: &'a str,
    /// The first and last line, from 1.
    first: usize,
    last: usize,
    problems: Vec<String>,
}

impl<'a> Record<'a> {
    fn new(entry: Entry, session: Option<usize>, first: usize) -> Self {
        Self {
            entry,
            session,
            time: String::new(),
            prompt: "",
            location: "",
            remote: "",
            command: Vec::new(),
            output: Vec::new(),
            title: "",
            first,
            last: first,
            problems: Vec::new(),
        }
    }
}

/// What a line of asterisks starts.
#[derive(Debug, PartialEq)]
enum Block {
    /// A command's start time. `end` is the closing line of asterisks.
    CommandTime { end: usize },
    /// A header: its lines after the title up to `body_end`, and the last line it takes. A
    /// header without its closing line of asterisks is `cut`.
    Start {
        body_end: usize,
        end: usize,
        cut: bool,
    },
    /// A footer. `end` is its last line.
    End { end: usize },
}

/// The block a line of asterisks at `at` starts, if it starts one. `open`: a session is open,
/// so that a title and time at the end of a file are its footer.
fn block(lines: &[&str], at: usize, open: bool) -> Option<Block> {
    let title = *lines.get(at + 1)?;
    if stamp(title).is_some() && lines.get(at + 2) == Some(&SEPARATOR) {
        return Some(Block::CommandTime { end: at + 2 });
    }
    let time = *lines.get(at + 2)?;
    if title.trim().is_empty()
        || title == SEPARATOR
        || stamp(title).is_some()
        || stamp(time).is_none()
    {
        return None;
    }
    let after = at + 3;
    match lines.get(after) {
        // A footer, or PowerShell 7's minimal header (`-UseMinimalHeader`), which is always in
        // English.
        Some(&SEPARATOR) if title.to_ascii_lowercase().contains("transcript start") => {
            Some(Block::Start {
                body_end: after,
                end: after,
                cut: false,
            })
        }
        Some(&SEPARATOR) => Some(Block::End { end: after }),
        None if open => Some(Block::End { end: at + 2 }),
        _ => {
            // A header ends at its line of asterisks. One cut short ends before the next
            // prompt, or with the file.
            let mut end = after;
            while end < lines.len() && lines[end] != SEPARATOR && prompt(lines[end]).is_none() {
                end += 1;
            }
            Some(if lines.get(end) == Some(&SEPARATOR) {
                Block::Start {
                    body_end: end,
                    end,
                    cut: false,
                }
            } else {
                Block::Start {
                    body_end: end,
                    end: end - 1,
                    cut: true,
                }
            })
        }
    }
}

const NO_START: &str = "Before any transcript start in the file: its start is missing";
const NO_COMMAND: &str = "No command after this command start time";
const CUT_HEADER: &str = "The header has no closing line of asterisks: the file is cut short";

/// What one file gave.
struct Transcript<'a> {
    records: Vec<Record<'a>>,
    sessions: Vec<Header>,
    /// Headers, footers and command start times.
    blocks: usize,
    /// Sessions the file has no footer for.
    unended: usize,
}

struct Parser<'a> {
    lines: Vec<&'a str>,
    out: Transcript<'a>,
    /// The open session.
    session: Option<usize>,
    /// Whether any session has started, or a footer has been read.
    seen: bool,
    /// The open session writes command start times: a line is a command only after one.
    timed: bool,
    /// The record that the next lines of output belong to.
    current: Option<Record<'a>>,
}

impl<'a> Parser<'a> {
    fn close(&mut self) {
        if let Some(record) = self.current.take() {
            self.out.records.push(record);
        }
    }

    fn end_session(&mut self) {
        if self.session.take().is_some() {
            self.out.unended += 1;
        }
    }

    fn output(&mut self, at: usize) {
        let line = self.lines[at];
        let blank = line.trim().is_empty();
        if self.current.is_none() {
            if blank {
                return;
            }
            let mut record = Record::new(Entry::Output, self.session, at + 1);
            if !self.seen {
                record.problems.push(NO_START.into());
            }
            self.current = Some(record);
        }
        let record = self.current.as_mut().expect("just set");
        if blank && record.output.is_empty() {
            return;
        }
        record.output.push(line);
        if !blank {
            record.last = at + 1;
        }
    }

    /// Read a command at `at`, which starts its record at `first`; returns the next line.
    fn command(&mut self, at: usize, first: usize, time: String, problems: Vec<String>) -> usize {
        self.close();
        let line = self.lines[at];
        let mut record = Record::new(Entry::Command, self.session, first + 1);
        record.time = time;
        record.problems = problems;
        if !self.seen {
            record.problems.push(NO_START.into());
        }
        // After a command start time, the line is the command even with a custom prompt.
        let text = match prompt(line) {
            Some(found) => {
                record.prompt = found.text.trim_end();
                record.location = found.location;
                record.remote = found.remote;
                found.command
            }
            None => line,
        };
        record.command.push(text);
        let mut next = at + 1;
        let mut scan = Completeness::new();
        scan.feed(text);
        if !scan.complete() {
            let mut end = next;
            while end < self.lines.len() && end - at <= MAX_COMMAND_LINES {
                let more = self.lines[end];
                if more == SEPARATOR || prompt(more).is_some() {
                    break;
                }
                scan.feed(more);
                end += 1;
                if scan.complete() {
                    break;
                }
            }
            // Text that never completes is not a command as PowerShell read it: only its
            // first line is taken.
            if scan.complete() {
                record.command.extend(&self.lines[next..end]);
                next = end;
            }
        }
        // More commands PowerShell wrote before the first one's output.
        while next < self.lines.len() && self.lines[next].starts_with(">> ") {
            record.command.push(self.lines[next]);
            next += 1;
        }
        record.last = next;
        self.current = Some(record);
        next
    }

    fn run(mut self) -> Transcript<'a> {
        let mut i = 0;
        while i < self.lines.len() {
            let line = self.lines[i];
            let found = (line == SEPARATOR)
                .then(|| block(&self.lines, i, self.session.is_some()))
                .flatten();
            match found {
                Some(Block::CommandTime { end }) => {
                    self.out.blocks += 1;
                    self.close();
                    self.timed = true;
                    let mut problems = Vec::new();
                    let time = timed(stamp(self.lines[i + 1]).unwrap_or_default(), &mut problems);
                    let at = end + 1;
                    let command = at < self.lines.len()
                        && (self.lines[at] != SEPARATOR
                            || block(&self.lines, at, self.session.is_some()).is_none());
                    if command {
                        i = self.command(at, i, time, problems);
                    } else {
                        let mut record = Record::new(Entry::Command, self.session, i + 1);
                        record.last = end + 1;
                        record.time = time;
                        record.problems = problems;
                        if !self.seen {
                            record.problems.push(NO_START.into());
                        }
                        record.problems.push(NO_COMMAND.into());
                        self.out.records.push(record);
                        i = at;
                    }
                }
                Some(Block::Start { body_end, end, cut }) => {
                    self.out.blocks += 1;
                    self.close();
                    let mut record = Record::new(Entry::TranscriptStart, None, i + 1);
                    record.last = end + 1;
                    let mut header = Header::read(
                        self.lines[i + 1],
                        &self.lines[i + 2..body_end],
                        &mut record.problems,
                    );
                    if cut {
                        record.problems.push(CUT_HEADER.into());
                    }
                    // The same process can write its header again (PowerShell 7 does when
                    // policy transcription is on): that session did not end.
                    let repeated = self.session.is_some_and(|open| {
                        let before = &self.out.sessions[open];
                        !header.process_id.is_empty()
                            && before.process_id == header.process_id
                            && before.machine == header.machine
                    });
                    if repeated {
                        self.session = None;
                    }
                    self.end_session();
                    header.number = self.out.sessions.len() + 1;
                    record.time = header.start.clone();
                    self.out.sessions.push(header);
                    self.session = Some(self.out.sessions.len() - 1);
                    record.session = self.session;
                    self.seen = true;
                    self.timed = false;
                    self.current = Some(record);
                    i = end + 1;
                }
                Some(Block::End { end }) => {
                    self.out.blocks += 1;
                    self.close();
                    let mut record = Record::new(Entry::TranscriptEnd, self.session, i + 1);
                    record.last = end + 1;
                    record.title = self.lines[i + 1].trim();
                    record.time = timed(
                        stamp(self.lines[i + 2]).unwrap_or_default(),
                        &mut record.problems,
                    );
                    if !self.seen {
                        record.problems.push(NO_START.into());
                    }
                    self.out.records.push(record);
                    self.session = None;
                    self.seen = true;
                    self.timed = false;
                    i = end + 1;
                }
                None => {
                    match prompt(line) {
                        Some(found) if !self.timed && !found.command.trim().is_empty() => {
                            i = self.command(i, i, String::new(), Vec::new());
                            continue;
                        }
                        // A bare prompt runs nothing, and ends the output before it.
                        Some(_) if !self.timed => self.close(),
                        _ => self.output(i),
                    }
                    i += 1;
                }
            }
        }
        self.close();
        self.end_session();
        self.out
    }
}

/// Split the text into lines (without their CR) and read its records.
fn parse_text(text: &str) -> Transcript<'_> {
    let mut lines: Vec<&str> = text
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .collect();
    // A line break at the end does not start another line.
    if lines.last() == Some(&"") {
        lines.pop();
    }
    Parser {
        lines,
        out: Transcript {
            records: Vec::new(),
            sessions: Vec::new(),
            blocks: 0,
            unended: 0,
        },
        session: None,
        seen: false,
        timed: false,
        current: None,
    }
    .run()
}

// --- reading -------------------------------------------------------------------------------

/// A file's text and what its decoding found.
struct Decoded {
    text: String,
    file_problems: Vec<String>,
}

/// Why a file gave no records.
enum Skip {
    /// Not a transcript: no header, footer or command start time.
    NotTranscript(String),
    /// It could not be read.
    Unreadable(String),
    /// The records could not be written: the run stops.
    Output(String),
}

fn read_source(source: &Source) -> Result<Decoded, Skip> {
    let size = source
        .path
        .metadata()
        .map_err(|e| Skip::Unreadable(e.to_string()))?
        .len();
    if size > MAX_FILE_SIZE {
        return Err(Skip::Unreadable(format!(
            "too large for a PowerShell transcript ({size} bytes)"
        )));
    }
    let mut data = Vec::with_capacity(size as usize);
    File::open(&source.path)
        .and_then(|f| f.take(MAX_FILE_SIZE + 1).read_to_end(&mut data))
        .map_err(|e| Skip::Unreadable(e.to_string()))?;
    if data.len() as u64 > MAX_FILE_SIZE {
        return Err(Skip::Unreadable(
            "transcript grew beyond the size limit while reading".into(),
        ));
    }
    let (text, mut file_problems) = decode(&data);
    if source.path.to_str().is_none() {
        file_problems.push(
            "The source path contains non-Unicode bytes; its displayed spelling uses U+FFFD".into(),
        );
    }
    Ok(Decoded {
        text,
        file_problems,
    })
}

/// Run the command; returns the exit status.
pub fn run(opts: &PowerShellTranscriptOptions) -> i32 {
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
            vec![Source {
                path: f.clone(),
                shown,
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
            let found = find_transcripts(d);
            if found.is_empty() {
                report_error(
                    None,
                    &format!(
                        "No PowerShell transcripts (PowerShell_transcript.*.txt) were found in {}",
                        d.display()
                    ),
                );
                return 1;
            }
            found
        }
        (None, None) => unreachable!("clap requires -f or -d"),
    };
    // Wait for a transcript before creating/truncating output. The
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
        p_label(
            no_color,
            "PowerShell transcripts: ",
            &fmt_num(sources.len()),
        );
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
        let read = read_source(source).and_then(|decoded| {
            let transcript = parse_text(&decoded.text);
            if transcript.blocks == 0 {
                return Err(Skip::NotTranscript(if decoded.text.trim().is_empty() {
                    "empty".into()
                } else {
                    "no PowerShell transcript header, footer or command start time".into()
                }));
            }
            stats.count_transcript(&transcript, &decoded.file_problems);
            if stats.transcripts == 1 {
                records = start_output().map_err(Skip::Output)?;
            }
            if let Some(records) = records.as_mut() {
                for record in &transcript.records {
                    records
                        .write(source, &transcript.sessions, &decoded.file_problems, record)
                        .map_err(|e| Skip::Output(format!("Could not write the records: {e}")))?;
                }
            }
            Ok(())
        });
        if let Err(skip) = read {
            let message = match skip {
                Skip::NotTranscript(why) => {
                    stats.not_transcripts += 1;
                    format!("Not read: {}: {why}", source.shown)
                }
                Skip::Output(why) => {
                    if let Some(b) = &bar {
                        b.abandon();
                    }
                    report_error(None, &why);
                    return 1;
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

    if stats.transcripts == 0 && stats.unreadable == 0 {
        report_error(
            None,
            "No supported PowerShell transcript records were found",
        );
    }

    // --- summary ---------------------------------------------------------------------------
    if !data_on_stdout {
        print_summary(&stats, no_color);
        if stats.transcripts > 0 {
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
    i32::from(stats.transcripts == 0)
}

// --- output ---------------------------------------------------------------------------------

const CSV_HEADER: &[&str] = &[
    "Time",
    "TimeZone",
    "EntryType",
    "Session",
    "SessionStart",
    "Prompt",
    "Location",
    "RemoteComputer",
    "Command",
    "Output",
    "User",
    "RunAsUser",
    "ConfigurationName",
    "Machine",
    "OperatingSystem",
    "HostApplication",
    "ProcessID",
    "PowerShellVersion",
    "PowerShellEdition",
    "Details",
    "SourceFile",
    "FirstLine",
    "LastLine",
    "Problems",
];

/// A record with what it shows of its session and file.
struct Row<'r, 'a> {
    record: &'r Record<'a>,
    header: Option<&'r Header>,
    problems: Vec<String>,
}

impl<'r, 'a> Row<'r, 'a> {
    fn new(sessions: &'r [Header], file_problems: &[String], record: &'r Record<'a>) -> Self {
        let mut problems = file_problems.to_vec();
        problems.extend(record.problems.iter().cloned());
        Self {
            record,
            header: record.session.map(|i| &sessions[i]),
            problems,
        }
    }

    fn zone(&self) -> &'static str {
        if self.record.time.is_empty() {
            ""
        } else {
            "Local"
        }
    }

    fn session<T>(&self, value: impl Fn(&Header) -> T) -> Option<T> {
        self.header.map(value)
    }

    fn field(&self, value: impl Fn(&Header) -> &str) -> &str {
        self.header.map_or("", value)
    }

    /// `Details`: a header's title and other values, or a footer's title.
    fn details(&self) -> Vec<(&str, &str)> {
        match self.record.entry {
            Entry::TranscriptStart => self
                .header
                .map(|h| {
                    h.details
                        .iter()
                        .map(|(k, v)| (k.as_str(), v.as_str()))
                        .collect()
                })
                .unwrap_or_default(),
            Entry::TranscriptEnd => vec![("Title", self.record.title)],
            _ => Vec::new(),
        }
    }

    /// The columns between `SessionStart` and `Details`, in order.
    fn columns(&self) -> [(&'static str, String); 14] {
        let r = self.record;
        [
            ("Prompt", r.prompt.to_owned()),
            ("Location", r.location.to_owned()),
            ("RemoteComputer", r.remote.to_owned()),
            ("Command", r.command.join("\n")),
            ("Output", r.output.join("\n").trim_end().to_owned()),
            ("User", self.field(|h| &h.username).to_owned()),
            ("RunAsUser", self.field(|h| &h.run_as).to_owned()),
            (
                "ConfigurationName",
                self.field(|h| &h.configuration).to_owned(),
            ),
            ("Machine", self.field(|h| &h.machine).to_owned()),
            ("OperatingSystem", self.field(|h| &h.os_version).to_owned()),
            (
                "HostApplication",
                self.field(|h| &h.host_application).to_owned(),
            ),
            ("ProcessID", self.field(|h| &h.process_id).to_owned()),
            (
                "PowerShellVersion",
                self.field(|h| &h.ps_version).to_owned(),
            ),
            (
                "PowerShellEdition",
                self.field(|h| &h.ps_edition).to_owned(),
            ),
        ]
    }
}

fn csv_row(source: &Source, row: &Row<'_, '_>) -> Vec<String> {
    let r = row.record;
    let mut out = vec![
        r.time.clone(),
        row.zone().to_owned(),
        r.entry.name().to_owned(),
        row.session(|h| h.number.to_string()).unwrap_or_default(),
        row.field(|h| &h.start).to_owned(),
    ];
    out.extend(row.columns().into_iter().map(|(_, value)| value));
    out.extend([
        row.details()
            .iter()
            .map(|(label, value)| format!("{label}: {value}"))
            .collect::<Vec<_>>()
            .join("; "),
        source.shown.clone(),
        r.first.to_string(),
        r.last.to_string(),
        row.problems.join("; "),
    ]);
    out
}

/// A value, or `null` when it is empty.
fn text(value: &str) -> Json {
    if value.is_empty() {
        Json::Null
    } else {
        json!(value)
    }
}

fn json_record(source: &Source, row: &Row<'_, '_>) -> Json {
    let r = row.record;
    let mut record = Map::new();
    record.insert("Time".into(), text(&r.time));
    record.insert("TimeZone".into(), text(row.zone()));
    record.insert("EntryType".into(), json!(r.entry.name()));
    record.insert("Session".into(), json!(row.session(|h| h.number)));
    record.insert("SessionStart".into(), text(row.field(|h| &h.start)));
    for (name, value) in row.columns() {
        record.insert(name.into(), text(&value));
    }
    let mut details = Map::new();
    for (label, value) in row.details() {
        match details.get_mut(label) {
            None => {
                details.insert(label.to_owned(), json!(value));
            }
            Some(Json::Array(values)) => values.push(json!(value)),
            Some(first) => *first = json!([first.take(), value]),
        }
    }
    record.insert("Details".into(), Json::Object(details));
    record.insert("SourceFile".into(), json!(source.shown));
    record.insert("FirstLine".into(), json!(r.first));
    record.insert("LastLine".into(), json!(r.last));
    record.insert("Problems".into(), json!(row.problems));
    Json::Object(record)
}

/// Where the records go, written one file at a time.
enum Records {
    Csv(Box<csv::Writer<Box<dyn Write>>>),
    /// Pretty JSON objects when `true`, else one object per line.
    Json(Box<dyn Write>, bool),
}

impl Records {
    fn new(out: Box<dyn Write>, output_type: PowerShellTranscriptOutputType) -> io::Result<Self> {
        Ok(match output_type {
            PowerShellTranscriptOutputType::Csv => {
                let mut csv = csv::Writer::from_writer(out);
                csv.write_record(crate::output_schema::labels(CSV_HEADER.iter().copied())?)?;
                Records::Csv(Box::new(csv))
            }
            PowerShellTranscriptOutputType::Json => Records::Json(out, true),
            PowerShellTranscriptOutputType::Jsonl => Records::Json(out, false),
        })
    }

    fn write(
        &mut self,
        source: &Source,
        sessions: &[Header],
        file_problems: &[String],
        record: &Record<'_>,
    ) -> io::Result<()> {
        let row = Row::new(sessions, file_problems, record);
        match self {
            Records::Csv(csv) => csv.write_record(csv_row(source, &row))?,
            Records::Json(out, pretty) => {
                crate::output_schema::write_json(&mut *out, &json_record(source, &row), *pretty)?;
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
    transcripts: usize,
    not_transcripts: usize,
    unreadable: usize,
    sessions: usize,
    unended: usize,
    entries: BTreeMap<&'static str, usize>,
    timed_commands: usize,
    problems: usize,
    /// Sessions by user, machine and host application.
    users: BTreeMap<String, usize>,
    machines: BTreeMap<String, usize>,
    hosts: BTreeMap<String, usize>,
}

/// A value on one line, shortened when it is long.
fn shown(value: &str) -> String {
    let line = value.lines().next().unwrap_or_default();
    let mut out: String = line.chars().take(MAX_SHOWN_CHARS).collect();
    if line.chars().count() > MAX_SHOWN_CHARS || value.lines().nth(1).is_some() {
        out.push('…');
    }
    out
}

impl Stats {
    fn count_transcript(&mut self, transcript: &Transcript<'_>, file_problems: &[String]) {
        self.transcripts += 1;
        self.sessions += transcript.sessions.len();
        self.unended += transcript.unended;
        for header in &transcript.sessions {
            let user = if header.username.is_empty() {
                &header.run_as
            } else {
                &header.username
            };
            for (map, value) in [
                (&mut self.users, user),
                (&mut self.machines, &header.machine),
                (&mut self.hosts, &header.host_application),
            ] {
                if !value.is_empty() {
                    *map.entry(shown(value)).or_default() += 1;
                }
            }
        }
        for record in &transcript.records {
            *self.entries.entry(record.entry.name()).or_default() += 1;
            if record.entry == Entry::Command && !record.time.is_empty() {
                self.timed_commands += 1;
            }
            if !record.problems.is_empty() || !file_problems.is_empty() {
                self.problems += 1;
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
    let mut list: Vec<(&String, &usize)> = map.iter().collect();
    list.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    for (value, n) in list.iter().take(MAX_PRINTED_VALUES) {
        let sessions = if **n == 1 { "session" } else { "sessions" };
        p(
            None,
            &format!("  {value} ({} {sessions})", fmt_num(**n)),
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

fn print_summary(stats: &Stats, no_color: bool) {
    p(JunteiColor::Green.rdg(no_color), "Results Summary:", true);
    p_label(
        no_color,
        "Transcripts parsed: ",
        &fmt_num(stats.transcripts),
    );
    if stats.not_transcripts > 0 {
        p_label(
            no_color,
            "Empty or not a PowerShell transcript: ",
            &fmt_num(stats.not_transcripts),
        );
    }
    if stats.unreadable > 0 {
        p_label(no_color, "Could not read: ", &fmt_num(stats.unreadable));
    }
    p_label(no_color, "Sessions: ", &fmt_num(stats.sessions));
    if stats.unended > 0 {
        p_label(
            no_color,
            "Sessions without a transcript end: ",
            &fmt_num(stats.unended),
        );
    }
    let total: usize = stats.entries.values().sum();
    p_label(
        no_color,
        "Records: ",
        &if total == 0 {
            "0".to_owned()
        } else {
            format!("{} ({})", fmt_num(total), counts(&stats.entries))
        },
    );
    if let Some(commands) = stats.entries.get("Command") {
        p_label(
            no_color,
            "Commands with a start time: ",
            &format!(
                "{} of {}",
                fmt_num(stats.timed_commands),
                fmt_num(*commands)
            ),
        );
    }
    if stats.problems > 0 {
        p_label(
            no_color,
            "Records with problems (see Problems): ",
            &fmt_num(stats.problems),
        );
    }
    print_list("Users:", &stats.users, no_color);
    print_list("Machines:", &stats.machines, no_color);
    print_list("Host applications:", &stats.hosts, no_color);
    p(None, "", true);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn complete(lines: &[&str]) -> bool {
        let mut scan = Completeness::new();
        for line in lines {
            scan.feed(line);
        }
        scan.complete()
    }

    #[test]
    fn names_are_powershells_own() {
        for name in [
            "PowerShell_transcript.WS01.Kq7Lm2Xa.20240305091244.txt",
            "powershell_transcript.SRV01.Zx9Pq4Rt.20240306220001.TXT",
            "PowerShell_transcript.20131002142734.txt",
        ] {
            assert!(is_transcript_name(name), "{name}");
        }
        for name in [
            "PowerShell_transcript.txt",
            "PowerShell_transcript..txt.bak",
            "ConsoleHost_history.txt",
            "transcript.txt",
        ] {
            assert!(!is_transcript_name(name), "{name}");
        }
    }

    #[test]
    fn prompts_and_their_parts() {
        let p = prompt(r"PS C:\Users\alice> whoami /all").unwrap();
        assert_eq!(
            p,
            Prompt {
                text: r"PS C:\Users\alice>",
                location: r"C:\Users\alice",
                remote: "",
                command: "whoami /all",
            }
        );
        let p = prompt("PS>$global:?").unwrap();
        assert_eq!((p.text, p.location, p.command), ("PS>", "", "$global:?"));
        let p = prompt(r"PS C:\Windows\Temp>> $error.Count").unwrap();
        assert_eq!(
            (p.text, p.command),
            (r"PS C:\Windows\Temp>>", "$error.Count")
        );
        let p = prompt(r"[SRV01]: PS C:\Users\alice\Documents> hostname").unwrap();
        assert_eq!(
            (p.remote, p.location, p.command),
            ("SRV01", r"C:\Users\alice\Documents", "hostname")
        );
        assert_eq!(prompt("PS /tmp> ").unwrap().command, "");
        assert_eq!(
            prompt(r"PS HKLM:\Software> dir").unwrap().location,
            r"HKLM:\Software"
        );
        for line in [
            "PSVersion: 5.1.19041.1682",
            "PSReadLine> x",
            "PS  > x",
            "[]: PS> x",
            "[SRV01] PS> x",
            "Process ID: 6456",
            "  PS C:\\> indented",
        ] {
            assert!(prompt(line).is_none(), "{line}");
        }
    }

    #[test]
    fn commands_continue_while_powershell_would_ask_for_more() {
        assert!(complete(&["whoami"]));
        assert!(complete(&["Get-ChildItem | Select-Object Name"]));
        assert!(!complete(&["foreach ($i in 1..2) {"]));
        assert!(complete(&["foreach ($i in 1..2) {", "\"item $i\"", "}"]));
        assert!(!complete(&["$s = @\"", "a } { line"]));
        assert!(complete(&["$s = @\"", "a } { line", "\"@"]));
        assert!(complete(&["$s = @'", "'@ | Out-File x"]));
        assert!(complete(&["Write-Output '{ not a block'"]));
        assert!(complete(&["Write-Output 'it''s'"]));
        assert!(complete(&["\"time: $(Get-Date -Format o) {\""]));
        assert!(!complete(&["\"time: $(Get-Date"]));
        assert!(complete(&["Get-Item x # {"]));
        assert!(!complete(&["Get-Item x <# {"]));
        assert!(complete(&["Get-Item x <# {", "#>"]));
        assert!(!complete(&["Get-Process `"]));
        assert!(complete(&["Get-Process `", "-Id 4"]));
        assert!(!complete(&["Get-Process |"]));
        assert!(!complete(&["Get-Process &&"]));
        assert!(!complete(&["Write-Output \"open"]));
        assert!(complete(&["Write-Output \"a `\" b\""]));
        // An argument with a # inside is not a comment.
        assert!(!complete(&["Get-Item a#b {"]));
        // Smart quotes are quotes to PowerShell.
        assert!(complete(&["Write-Output \u{201C}{\u{201D}"]));
    }

    #[test]
    fn times_are_14_digits_that_make_a_date() {
        assert_eq!(stamp("Start time: 20240305091244"), Some("20240305091244"));
        assert_eq!(
            stamp("Befehlsstartzeit: 20220824123114"),
            Some("20220824123114")
        );
        assert_eq!(
            stamp("開始時刻\u{FF1A}20240305091244"),
            Some("20240305091244")
        );
        assert_eq!(stamp("Start time: 2024030509124"), None);
        assert_eq!(stamp("Process ID: 20240305091244x"), None);
        assert_eq!(stamp(": 20240305091244"), None);
        assert_eq!(
            local_time("20240305091244").as_deref(),
            Some("2024-03-05 09:12:44")
        );
        assert_eq!(local_time("20240230101510"), None);
        assert_eq!(local_time("20240305246000"), None);
    }

    fn header(lines: &[&str]) -> (Header, Vec<String>) {
        let mut problems = Vec::new();
        let header = Header::read("Windows PowerShell transcript start", lines, &mut problems);
        (header, problems)
    }

    #[test]
    fn headers_are_read_by_position_whatever_the_language() {
        let (h, problems) = header(&[
            "Startzeit: 20220824122111",
            r"Benutzername: DE\User",
            r"RunAs-Benutzer: DE\User",
            "Konfigurationsname:",
            "Computer: MySystem (Microsoft Windows NT 10.0.19044.0)",
            r#"Hostanwendung: powershell.exe -Command "& {"#,
            "Machine: not a field here",
            "}\"",
            "Prozess-ID: 18716",
            "PSVersion: 5.1.19041.1682",
            "PSEdition: Desktop",
            "CLRVersion: 4.0.30319.42000",
        ]);
        assert!(problems.is_empty());
        assert_eq!(h.start, "2022-08-24 12:21:11");
        assert_eq!(h.username, r"DE\User");
        assert_eq!(h.run_as, r"DE\User");
        assert_eq!(h.configuration, "");
        assert_eq!(
            (h.machine.as_str(), h.os_version.as_str()),
            ("MySystem", "Microsoft Windows NT 10.0.19044.0")
        );
        assert_eq!(
            h.host_application,
            "powershell.exe -Command \"& {\nMachine: not a field here\n}\""
        );
        assert_eq!(h.process_id, "18716");
        assert_eq!(h.ps_version, "5.1.19041.1682");
        assert_eq!(h.ps_edition, "Desktop");
        assert_eq!(
            h.details,
            [
                (
                    "Title".to_owned(),
                    "Windows PowerShell transcript start".to_owned()
                ),
                ("CLRVersion".to_owned(), "4.0.30319.42000".to_owned()),
            ]
        );

        // Without a configuration name line.
        let (h, _) = header(&[
            "Start time: 20240305091244",
            r"Username: CORP\alice",
            r"RunAs User: CORP\alice",
            "Machine: WS01 (Microsoft Windows NT 10.0.19045.0)",
            "Host Application: powershell.exe",
            "Process ID: 6012",
            "PSVersion: 5.1.19041.4648",
        ]);
        assert_eq!((h.configuration.as_str(), h.machine.as_str()), ("", "WS01"));
        assert_eq!(
            (h.host_application.as_str(), h.process_id.as_str()),
            ("powershell.exe", "6012")
        );

        // PowerShell 2.0 to 4.0: the user and the machine only.
        let (h, _) = header(&[
            "Start time: 20131002142734",
            r"Username  : WS02\bob ",
            "Machine\t  : WS02 (Microsoft Windows NT 6.1.7601 Service Pack 1) ",
        ]);
        assert_eq!(h.username, r"WS02\bob");
        assert_eq!(
            (h.machine.as_str(), h.os_version.as_str()),
            ("WS02", "Microsoft Windows NT 6.1.7601 Service Pack 1")
        );
        assert_eq!(h.process_id, "");

        // A start time that is no date.
        let (h, problems) = header(&["Start time: 20240230000000"]);
        assert_eq!(h.start, "");
        assert_eq!(problems, ["Not a valid time: 20240230000000"]);
    }

    #[test]
    fn blocks_are_told_apart_by_their_shape() {
        let lines = [
            SEPARATOR,
            "Command start time: 20240305101503",
            SEPARATOR,
            SEPARATOR,
            "PowerShell transcript start",
            "Start time: 20240305101503",
            SEPARATOR,
            SEPARATOR,
            "Ende der Windows PowerShell-Aufzeichnung",
            "Endzeit: 20240305101503",
            SEPARATOR,
            SEPARATOR,
            "just output",
            SEPARATOR,
        ];
        assert_eq!(block(&lines, 0, false), Some(Block::CommandTime { end: 2 }));
        assert_eq!(
            block(&lines, 3, false),
            Some(Block::Start {
                body_end: 6,
                end: 6,
                cut: false
            })
        );
        assert_eq!(block(&lines, 7, true), Some(Block::End { end: 10 }));
        assert_eq!(block(&lines, 11, true), None);
        assert_eq!(block(&lines, 13, true), None);
        // A title and time at the end of the file end an open session.
        let cut = [
            SEPARATOR,
            "Windows PowerShell transcript end",
            "End time: 20240305101503",
        ];
        assert_eq!(block(&cut, 0, true), Some(Block::End { end: 2 }));
        assert_eq!(
            block(&cut, 0, false),
            Some(Block::Start {
                body_end: 3,
                end: 2,
                cut: true
            })
        );
    }

    #[test]
    fn repeated_headers_of_one_process_are_not_unended_sessions() {
        let head = |pid: &str| {
            format!(
                "{SEPARATOR}\nPowerShell transcript start\nStart time: 20240305101500\nUsername: H\\u\nRunAs User: H\\u\nConfiguration Name: \nMachine: H (Unix 6.1)\nHost Application: pwsh\nProcess ID: {pid}\nPSVersion: 7.4.6\n{SEPARATOR}\n"
            )
        };
        let end = format!(
            "{SEPARATOR}\nPowerShell transcript end\nEnd time: 20240305101501\n{SEPARATOR}\n"
        );
        let same = format!("{}{}{end}", head("7"), head("7"));
        let t = parse_text(&same);
        assert_eq!((t.sessions.len(), t.unended), (2, 0));
        let other = format!("{}{}{end}", head("7"), head("8"));
        assert_eq!(parse_text(&other).unended, 1);
        let killed = format!("{}PS /> whoami\nu\n", head("7"));
        let t = parse_text(&killed);
        assert_eq!(t.unended, 1);
        assert_eq!(t.records[1].command, ["whoami"]);
        assert_eq!(t.records[1].output, ["u"]);
    }

    #[test]
    fn commands_after_a_start_time_need_no_prompt() {
        let text = format!(
            "{SEPARATOR}\nCommand start time: 20240305101503\n{SEPARATOR}\nC:\\custom> dir\nPS C:\\> not a command here\n{SEPARATOR}\nCommand start time: 20240305101504\n{SEPARATOR}\n{SEPARATOR}\nCommand start time: 20240305101505\n{SEPARATOR}\n"
        );
        let t = parse_text(&text);
        let r = &t.records;
        assert_eq!(r.len(), 3);
        assert_eq!(r[0].command, [r"C:\custom> dir"]);
        assert_eq!(r[0].output, [r"PS C:\> not a command here"]);
        assert_eq!(r[0].problems, [NO_START]);
        assert_eq!(r[1].problems, [NO_START, NO_COMMAND]);
        assert_eq!((r[1].first, r[1].last), (6, 8));
        assert_eq!((r[2].first, r[2].last), (9, 11));
        assert_eq!(r[2].problems, [NO_START, NO_COMMAND]);
    }

    #[test]
    fn text_that_never_completes_keeps_only_its_first_line() {
        let t = parse_text("PS C:\\> Write-Output \"open\nopen\nPS C:\\> whoami\nu\n");
        assert_eq!(t.records[0].command, ["Write-Output \"open"]);
        assert_eq!(t.records[0].output, ["open"]);
        assert_eq!(t.records[1].command, ["whoami"]);
        // A bare prompt runs nothing, and what follows it is no command's output.
        let t = parse_text("PS C:\\> \nPS C:\\> whoami\nu\nPS C:\\>\nlater\n");
        assert_eq!(t.records.len(), 2);
        assert_eq!((t.records[0].first, t.records[0].last), (2, 3));
        assert_eq!(t.records[0].output, ["u"]);
        assert_eq!(t.records[1].entry, Entry::Output);
        assert_eq!(t.records[1].output, ["later"]);
    }

    #[test]
    fn encodings() {
        let text = "PS C:\\> whoami\r\n";
        let mut le = vec![0xFF, 0xFE];
        let mut be = vec![0xFE, 0xFF];
        let mut bare = Vec::new();
        for unit in text.encode_utf16() {
            le.extend(unit.to_le_bytes());
            be.extend(unit.to_be_bytes());
            bare.extend(unit.to_le_bytes());
        }
        assert_eq!(decode(&le), (text.to_owned(), vec![]));
        assert_eq!(decode(&be), (text.to_owned(), vec![]));
        assert_eq!(decode(&bare).0, text);
        assert_eq!(decode(b"\xEF\xBB\xBFPS> x").0, "PS> x");
        let (lossy, problems) = decode(b"PS> \xFF");
        assert_eq!(lossy, "PS> \u{FFFD}");
        assert_eq!(problems.len(), 1);
    }
}
