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
/// Bound the search for a console echo after a multiline diagnostic.
const MAX_DIAGNOSTIC_LINES: usize = 8;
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
        // PowerShell 2.0 to 4.0 wrote only a username and a machine (OS).
        // Their positions also work when the two labels are localized.
        if let [user, machine] = rest
            && !value(user).is_empty()
            && machine_value(value(machine)).is_some()
        {
            header.username = value(user).to_owned();
            header.set_machine(value(machine));
            return header;
        }
        // Rescue what we can from partial or nonstandard headers.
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
    /// The expression still needs input after a line break.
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

/// A comment or here-string can start here, at a token boundary.
fn token_start(line: &str, i: usize) -> bool {
    line[..i].chars().next_back().is_none_or(|c| {
        c.is_whitespace() || matches!(c, ';' | '|' | '&' | '(' | ')' | '{' | '}' | '[' | ',' | '=')
    })
}

/// A balanced condition or function declaration can still need a statement block.
/// Only consume it if we can see the opening brace on the following line.
fn expects_block(line: &str) -> bool {
    let line = line.trim();
    let word = line.split(['(', ' ', '\t']).next().unwrap_or_default();
    if !(2..=8).contains(&word.len()) {
        return false;
    }
    match word.to_ascii_lowercase().as_str() {
        "catch" => word == line || line.ends_with(']'),
        "if" | "elseif" | "foreach" | "for" | "switch" | "while" => {
            line.ends_with(')') || word == line
        }
        "function" | "filter" | "class" | "enum" => !line.contains('{'),
        "do" | "try" | "finally" | "else" => word == line,
        _ => false,
    }
}

/// A closing brace can end a block without ending its statement. Require
/// the corresponding keyword on both sides, so ordinary output (including
/// JSON and examples starting with a keyword) still goes to Output.
/// `following` is the line after `next`, where a clause's block can start.
fn follows_block(first: &str, previous: &str, next: &str, following: Option<&str>) -> bool {
    let previous = previous.trim();
    let next = next.trim_start();
    let start = first
        .trim_start()
        .split([' ', '\t', '(', '{'])
        .next()
        .unwrap_or_default();
    if next.starts_with('{') {
        // The while condition closes a do loop. Anything after it, including
        // JSON, belongs to the output. An initial do still needs its body.
        if start.eq_ignore_ascii_case("do") {
            return previous.eq_ignore_ascii_case("do");
        }
        // A condition or parameter list can span several lines. Its
        // closing line may be just ")" and carry no keyword of its own.
        if previous.ends_with(')')
            && [
                "if", "for", "foreach", "while", "switch", "function", "filter",
            ]
            .iter()
            .any(|word| start.eq_ignore_ascii_case(word))
        {
            return true;
        }
        return expects_block(previous.trim_start_matches('}'));
    }
    if !previous.ends_with('}') {
        return false;
    }
    let clause = next
        .split([' ', '\t', '(', '{', '['])
        .next()
        .unwrap_or_default();
    if clause.len() > 7 {
        return false;
    }
    let after = next[clause.len()..].trim_start();
    let after = if after.starts_with('#') { "" } else { after };
    // PowerShell accepts input only once a clause has its block, so a bare
    // `else` or `finally` without one is output, such as `if ($x) { 'else' }`.
    let block = after.contains('{') || following.is_some_and(|f| f.trim_start().starts_with('{'));
    match clause.to_ascii_lowercase().as_str() {
        "catch" => {
            start.eq_ignore_ascii_case("try")
                && (after.is_empty() || after.starts_with(['{', '[']))
                && block
        }
        "finally" => {
            start.eq_ignore_ascii_case("try")
                && (after.is_empty() || after.starts_with('{'))
                && block
        }
        "else" => {
            start.eq_ignore_ascii_case("if")
                && (after.is_empty() || after.starts_with('{'))
                && block
        }
        "elseif" => start.eq_ignore_ascii_case("if") && after.starts_with('(') && block,
        "while" | "until" => start.eq_ignore_ascii_case("do") && after.starts_with('('),
        _ => false,
    }
}

/// Whether a trailing `=` assigns to what precedes it, as in `$a =`,
/// `[string]$s =` or `$a = $b =`, rather than ending an argument like `token=`.
fn assignment_target(left: &str) -> bool {
    let statement = left.rsplit(';').next().unwrap_or_default();
    let mut target = statement
        .rsplit('=')
        .next()
        .unwrap_or_default()
        .trim_start();
    // Type constraints and attributes, such as [int[]] or [ValidateNotNull()].
    while target.starts_with('[') {
        let mut depth = 0;
        let Some(end) = target.char_indices().find_map(|(i, c)| {
            match c {
                '[' => depth += 1,
                ']' => depth -= 1,
                _ => {}
            }
            (depth == 0).then_some(i)
        }) else {
            return false;
        };
        target = target[end + 1..].trim_start();
    }
    target.starts_with('$')
}

/// A control statement or unary expression can supply the value of an assignment.
fn statement_body(text: &str) -> &str {
    let text = text.trim_start();
    if text.starts_with(['$', '['])
        && let Some((left, right)) = text.split_once('=')
        && assignment_target(left)
    {
        right.trim_start()
    } else {
        text
    }
}

/// A token such as * is an operator in an expression, but an argument to
/// Get-ChildItem. Inspect the right-hand side of an assignment or pipeline.
fn operand(text: &str) -> &str {
    statement_body(text.rsplit([';', '|']).next().unwrap_or_default())
}

fn unary_word(word: &str) -> bool {
    ["not", "bnot", "join", "split", "csplit", "isplit"]
        .iter()
        .any(|op| word.eq_ignore_ascii_case(op))
}

/// Unary operators can be chained, as in `!!` or `-not -not`. Don't
/// mistake a command argument for an operator requiring a continuation.
fn unary_position(rhs: &str) -> bool {
    match rhs.as_bytes().first() {
        None => true,
        Some(b'r' | b'R') => rhs.trim_end().eq_ignore_ascii_case("return"),
        Some(b'!' | b'-') => rhs.split_whitespace().all(|token| {
            token.bytes().all(|b| b == b'!') || token.strip_prefix('-').is_some_and(unary_word)
        }),
        _ => false,
    }
}

fn expression_start(rhs: &str) -> bool {
    rhs.starts_with(|c: char| {
        matches!(c, '$' | '(' | '[') || c.is_ascii_digit() || single_quote(c) || double_quote(c)
    })
}

fn word_operator(code: &str) -> bool {
    let Some((left, operator)) = code.rsplit_once('-') else {
        return false;
    };
    if operator.len() > 12 {
        return false;
    }
    let rhs = operand(left);
    if unary_position(rhs) {
        return unary_word(operator);
    }
    if !expression_start(rhs) {
        return false;
    }
    const BINARY: &[&str] = &[
        "and", "or", "xor", "band", "bor", "bxor", "shl", "shr", "as", "is", "isnot", "f", "join",
    ];
    const COMPARISONS: &[&str] = &[
        "eq",
        "ne",
        "gt",
        "ge",
        "lt",
        "le",
        "like",
        "notlike",
        "match",
        "notmatch",
        "contains",
        "notcontains",
        "in",
        "notin",
        "replace",
        "split",
    ];
    let word = operator.to_ascii_lowercase();
    // Check the whole word before removing a case prefix: -in and -contains
    // start with i and c even when no prefix is present.
    BINARY.contains(&word.as_str())
        || COMPARISONS.contains(&word.as_str())
        || word
            .strip_prefix(['c', 'i'])
            .is_some_and(|op| COMPARISONS.contains(&op))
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

    fn literal(&self) -> bool {
        matches!(
            self.modes.last(),
            Some(Mode::Single | Mode::Double | Mode::HereSingle | Mode::HereDouble | Mode::Comment)
        )
    }

    /// Return the code before trailing comments for clause lookahead.
    /// The record itself keeps the entire input line, including comments.
    fn feed<'s>(&mut self, line: &'s str) -> &'s str {
        let mut code_end = line.len();
        let continued = self.continues;
        self.continues = false;
        let mut chars = line.char_indices().peekable();
        if let Some(mode @ (Mode::HereSingle | Mode::HereDouble)) = self.modes.last() {
            let quote = if *mode == Mode::HereSingle {
                single_quote
            } else {
                double_quote
            };
            if !chars.next().is_some_and(|(_, c)| quote(c))
                || chars.next().map(|(_, c)| c) != Some('@')
            {
                return line;
            }
            self.modes.pop();
        }
        let mut last_code = [' ', ' '];
        let mut last_at = 0;
        while let Some((i, c)) = chars.next() {
            let next = chars.peek().map(|&(_, c)| c);
            let Some(mode) = self.modes.last_mut() else {
                return line;
            };
            match mode {
                Mode::Code { open, sub } => {
                    // A trailing comment cannot cancel the preceding pipe or operator.
                    if c == '#' && token_start(line, i) {
                        code_end = code_end.min(i);
                        break;
                    }
                    // Like #, <# starts a comment only at the start of a token:
                    // `Write-Output a<#b` is a complete command.
                    if c == '<' && next == Some('#') && token_start(line, i) {
                        code_end = code_end.min(i);
                        self.modes.push(Mode::Comment);
                        chars.next();
                        continue;
                    }
                    // After --% a double quote groups verbatim text but does
                    // not have to close. An unquoted pipe or && hands the
                    // rest of the line back to the PowerShell parser.
                    if c == '-'
                        && line[i..].starts_with("--%")
                        && line[i + 3..].chars().next().is_none_or(char::is_whitespace)
                        && line[..i]
                            .chars()
                            .next_back()
                            .is_none_or(char::is_whitespace)
                    {
                        let mut quoted = false;
                        while let Some(&(at, ch)) = chars.peek() {
                            if double_quote(ch) {
                                quoted = !quoted;
                            } else if !quoted && (ch == '|' || line[at..].starts_with("&&")) {
                                break;
                            }
                            chars.next();
                        }
                        if chars.peek().is_none() {
                            return line;
                        }
                        continue;
                    }
                    if !c.is_whitespace() {
                        code_end = line.len();
                        last_at = i;
                        last_code = [last_code[1], c];
                    }
                    match c {
                        '`' if next.is_none() => {
                            self.continues = true;
                            return line;
                        }
                        '`' => {
                            chars.next();
                        }
                        '@' if token_start(line, i)
                            && next.is_some_and(|n| single_quote(n) || double_quote(n)) =>
                        {
                            let n = next.expect("checked");
                            // Text after a here-string header is an error, not an open
                            // string: PowerShell runs nothing but asks for no more input.
                            if !line[i + 1 + n.len_utf8()..].trim().is_empty() {
                                return line;
                            }
                            self.modes.push(if single_quote(n) {
                                Mode::HereSingle
                            } else {
                                Mode::HereDouble
                            });
                            return line;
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
                            chars.next();
                        } else {
                            self.modes.pop();
                        }
                    }
                }
                Mode::Double => match c {
                    '`' => {
                        chars.next();
                    }
                    '$' if next == Some('(') => {
                        self.modes.push(Mode::Code {
                            open: vec!['('],
                            sub: true,
                        });
                        chars.next();
                    }
                    c if double_quote(c) => {
                        if next.is_some_and(double_quote) {
                            chars.next();
                        } else {
                            self.modes.pop();
                        }
                    }
                    _ => {}
                },
                Mode::Comment => {
                    if c == '#' && next == Some('>') {
                        self.modes.pop();
                        chars.next();
                    }
                }
                Mode::HereSingle | Mode::HereDouble => return line,
            }
        }
        // Do not interpret argument suffixes such as token= or C++ as expressions.
        let left = line[..last_at].trim();
        self.continues = matches!(self.modes.last(), Some(Mode::Code { .. }))
            && match last_code {
                [' ', ' '] => continued,
                [_, '|' | ','] | ['&', '&'] => true,
                [_, '='] => assignment_target(left),
                [_, '!'] => unary_position(operand(left)),
                [a, b @ ('+' | '-')] => {
                    let rhs = operand(left);
                    a != b && (unary_position(rhs) || expression_start(rhs))
                }
                [_, '*' | '/' | '%'] | ['.', '.'] | ['?', '?'] => expression_start(operand(left)),
                [_, c] if last_at >= 2 && c.is_ascii_alphabetic() => {
                    word_operator(&line[..=last_at])
                }
                _ => false,
            };
        &line[..code_end]
    }
}

// --- records -------------------------------------------------------------------------------

/// What a record is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Entry {
    TranscriptStart,
    InvocationHeader,
    Command,
    Output,
    TranscriptEnd,
}

impl Entry {
    fn name(self) -> &'static str {
        match self {
            Entry::TranscriptStart => "TranscriptStart",
            Entry::InvocationHeader => "InvocationHeader",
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
    fn new(entry: Entry, first: usize) -> Self {
        Self {
            entry,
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

/// Prefer explicit start/end markers. For a localized, truncated block
/// with no other clue, fall back to whether there is an open session.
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
    let title = title.trim().to_ascii_lowercase();
    let closing = lines.get(after) == Some(&SEPARATOR);
    if title.ends_with("transcript end") {
        return Some(Block::End {
            end: at + 2 + usize::from(closing),
        });
    }
    match lines.get(after) {
        // PowerShell 7's minimal header is in English. A short block with
        // another title and a closing separator is a localized footer.
        Some(&SEPARATOR) if !title.ends_with("transcript start") => Some(Block::End { end: after }),
        None if open && !title.ends_with("transcript start") => Some(Block::End { end: at + 2 }),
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
const CUT_FOOTER: &str = "The footer has no closing line of asterisks";
const CUT_HEADER: &str = "The header has no closing line of asterisks: the file is cut short";

fn split_lines(text: &str) -> Vec<&str> {
    text.split_terminator('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .collect()
}

/// Send completed records to the writer as we go. A short command can otherwise
/// cost hundreds of bytes of retained state for every few bytes in the file.
struct Parser<'a, F> {
    lines: Vec<&'a str>,
    emit: F,
    session: Option<Header>,
    sessions: usize,
    unended: usize,
    /// Whether any session has started, or a footer has been read.
    seen: bool,
    /// The open session writes command start times: a line is a command only after one.
    timed: bool,
    /// The record that the next lines of output belong to.
    current: Option<Record<'a>>,
}

impl<'a, F> Parser<'a, F>
where
    F: FnMut(Option<&Header>, Record<'a>) -> io::Result<()>,
{
    fn new(lines: Vec<&'a str>, emit: F) -> Self {
        Self {
            lines,
            emit,
            session: None,
            sessions: 0,
            unended: 0,
            seen: false,
            timed: false,
            current: None,
        }
    }

    fn close(&mut self) -> io::Result<()> {
        if let Some(record) = self.current.take() {
            (self.emit)(self.session.as_ref(), record)?;
        }
        Ok(())
    }

    fn end_session(&mut self) {
        if self.session.take().is_some() {
            self.unended += 1;
        }
    }

    fn output(&mut self, at: usize) {
        let line = self.lines[at];
        let blank = line.trim().is_empty();
        if self.current.is_none() {
            if blank {
                return;
            }
            let mut record = Record::new(Entry::Output, at + 1);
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
        let line = self.lines[at];
        let mut record = Record::new(Entry::Command, first + 1);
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
        if text.trim().is_empty() {
            record.entry = Entry::InvocationHeader;
            record.problems.push(NO_COMMAND.into());
            record.last = at + 1;
            self.current = Some(record);
            return at + 1;
        }
        record.command.push(text);
        let mut next = at + 1;
        let mut scan = Completeness::new();
        let first_line = scan.feed(text);
        if !scan.complete()
            || (first_line.len() > 1
                && (first_line.trim_end().ends_with('}')
                    || expects_block(statement_body(first_line))))
        {
            let statement = statement_body(first_line);
            // Without PSReadLine, diagnostics can span multiple lines before
            // the console echoes the incomplete first line. Never look past a
            // new prompt or transcript block, or consume a different echo.
            let retry = self.lines[next..]
                .iter()
                .take(MAX_DIAGNOSTIC_LINES + 1)
                .take_while(|line| **line != SEPARATOR && prompt(line).is_none())
                .position(|line| line.starts_with(">> "))
                .filter(|&n| n > 0 && self.lines[next + n].strip_prefix(">> ") == Some(text));
            let body = retry.map_or(next, |n| next + n + 1);
            let mut end = body;
            let mut previous = statement;
            while end < self.lines.len() && end - at <= MAX_COMMAND_LINES {
                let more = self.lines[end];
                let following = self.lines.get(end + 1).copied();
                if scan.complete() && !follows_block(statement, previous, more, following) {
                    break;
                }
                // Literal text may itself look like a prompt or a separator.
                if more == SEPARATOR {
                    // A real transcript block also bounds a damaged, unterminated string.
                    if !scan.literal() || block(&self.lines, end, self.session.is_some()).is_some()
                    {
                        break;
                    }
                } else if !scan.literal() && prompt(more).is_some() {
                    break;
                }
                previous = scan.feed(more);
                end += 1;
            }
            // An interrupted continuation must never swallow subsequent records.
            if end > body && scan.complete() {
                if let Some(n) = retry {
                    record.output.extend(&self.lines[next..next + n]);
                }
                record.command.extend(&self.lines[body..end]);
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

    fn run(&mut self) -> io::Result<()> {
        let mut i = 0;
        while i < self.lines.len() {
            let line = self.lines[i];
            let found = (line == SEPARATOR)
                .then(|| block(&self.lines, i, self.session.is_some()))
                .flatten();
            match found {
                Some(Block::CommandTime { end }) => {
                    self.close()?;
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
                        let mut record = Record::new(Entry::InvocationHeader, i + 1);
                        record.last = end + 1;
                        record.time = time;
                        record.problems = problems;
                        if !self.seen {
                            record.problems.push(NO_START.into());
                        }
                        record.problems.push(NO_COMMAND.into());
                        (self.emit)(self.session.as_ref(), record)?;
                        i = at;
                    }
                }
                Some(Block::Start { body_end, end, cut }) => {
                    self.close()?;
                    let mut record = Record::new(Entry::TranscriptStart, i + 1);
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
                    let repeated = self.session.as_ref().is_some_and(|before| {
                        !header.process_id.is_empty()
                            && before.process_id == header.process_id
                            && before.machine == header.machine
                    });
                    if repeated {
                        self.session = None;
                    }
                    self.end_session();
                    self.sessions += 1;
                    header.number = self.sessions;
                    record.time = header.start.clone();
                    self.session = Some(header);
                    self.seen = true;
                    self.timed = false;
                    self.current = Some(record);
                    i = end + 1;
                }
                Some(Block::End { end }) => {
                    self.close()?;
                    let mut record = Record::new(Entry::TranscriptEnd, i + 1);
                    record.last = end + 1;
                    record.title = self.lines[i + 1].trim();
                    record.time = timed(
                        stamp(self.lines[i + 2]).unwrap_or_default(),
                        &mut record.problems,
                    );
                    if self.session.is_none() {
                        record.problems.push(NO_START.into());
                    }
                    if end == i + 2 {
                        record.problems.push(CUT_FOOTER.into());
                    }
                    (self.emit)(self.session.as_ref(), record)?;
                    self.session = None;
                    self.seen = true;
                    self.timed = false;
                    i = end + 1;
                }
                None => {
                    match prompt(line) {
                        Some(found) if !self.timed && !found.command.trim().is_empty() => {
                            self.close()?;
                            i = self.command(i, i, String::new(), Vec::new());
                            continue;
                        }
                        // A bare prompt runs nothing, and ends the output before it.
                        Some(_) if !self.timed => self.close()?,
                        _ => self.output(i),
                    }
                    i += 1;
                }
            }
        }
        self.close()?;
        self.end_session();
        Ok(())
    }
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
            let lines = split_lines(&decoded.text);
            if !lines
                .iter()
                .enumerate()
                .any(|(i, line)| *line == SEPARATOR && block(&lines, i, false).is_some())
            {
                return Err(Skip::NotTranscript(if decoded.text.trim().is_empty() {
                    "empty".into()
                } else {
                    "no PowerShell transcript header, footer or command start time".into()
                }));
            }
            if stats.transcripts == 0 {
                records = start_output().map_err(Skip::Output)?;
            }
            let mut parser = Parser::new(lines, |header, record| {
                stats.count_record(header, &record, &decoded.file_problems);
                if let Some(records) = records.as_mut() {
                    records.write(source, header, &decoded.file_problems, &record)?;
                }
                Ok(())
            });
            parser
                .run()
                .map_err(|e| Skip::Output(format!("Could not write the records: {e}")))?;
            stats.unended += parser.unended;
            stats.transcripts += 1;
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
    fn new(header: Option<&'r Header>, file_problems: &[String], record: &'r Record<'a>) -> Self {
        let mut problems = file_problems.to_vec();
        problems.extend(record.problems.iter().cloned());
        Self {
            record,
            header,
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
        header: Option<&Header>,
        file_problems: &[String],
        record: &Record<'_>,
    ) -> io::Result<()> {
        let row = Row::new(header, file_problems, record);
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
    fn count_record(
        &mut self,
        header: Option<&Header>,
        record: &Record<'_>,
        file_problems: &[String],
    ) {
        if record.entry == Entry::TranscriptStart
            && let Some(header) = header
        {
            self.sessions += 1;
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
        *self.entries.entry(record.entry.name()).or_default() += 1;
        if record.entry == Entry::Command && !record.time.is_empty() {
            self.timed_commands += 1;
        }
        if !record.problems.is_empty() || !file_problems.is_empty() {
            self.problems += 1;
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

    struct Transcript<'a> {
        records: Vec<Record<'a>>,
        sessions: usize,
        unended: usize,
    }

    fn parse_text(text: &str) -> Transcript<'_> {
        let mut records = Vec::new();
        let mut parser = Parser::new(split_lines(text), |_, record| {
            records.push(record);
            Ok(())
        });
        parser.run().unwrap();
        let (sessions, unended) = (parser.sessions, parser.unended);
        Transcript {
            records,
            sessions,
            unended,
        }
    }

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
        assert!(complete(&["$listing = Get-ChildItem *"]));
        assert!(complete(&["$files | Select-Object *"]));
        assert!(complete(&["Write-Output -eq"]));
        assert!(complete(&["'hello' -like 'hell*'"]));
        assert!(!complete(&["'abc' -ccontains"]));
        assert!(!complete(&["1 -in"]));
        assert!(!complete(&["$list -contains"]));
        assert!(!complete(&["$A -INotContains"]));
        assert!(complete(&["$list -contains 'a'"]));
        assert!(!complete(&["$value / # divisor"]));
        assert!(complete(&["$value / # divisor", "   2"]));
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
        // PowerShell completes these, although they look like open literals.
        assert!(complete(&["icacls C:\\x --% /grant \"Everyone:(F)"]));
        assert!(complete(&["cmd /c --% echo \"x"]));
        assert!(complete(&["Write-Output --% \"x|y\""]));
        assert!(complete(&["Write-Output --% \"unterminated |"]));
        assert!(!complete(&["Write-Output --% \"x|y\" | # next"]));
        assert!(!complete(&["Write-Output --% value &&"]));
        assert!(!complete(&["Write-Output --% x | Write-Output \"open"]));
        assert!(!complete(&["Write-Output user@'first"]));
        assert!(!complete(&["Write-Output a--% \"x"]));
        assert!(complete(&["$x = @\" trailing"]));
        assert!(complete(&["Write-Output a<#b"]));
        // Typed and chained assignments still need their value.
        assert!(!complete(&["[string]$s ="]));
        assert!(!complete(&["[ValidateNotNull()][int[]]$n ="]));
        assert!(!complete(&["$a = $b ="]));
        assert!(complete(&["$a = Write-Output token="]));
        assert!(complete(&["[string]$s =", "'typed'"]));
    }

    #[test]
    fn interactive_multiline_commands_keep_their_output_separate() {
        // PowerShell 7 console with PSReadLine, and its fallback console which
        // reports an incomplete first line and echoes it at the >> prompt.
        for (first, diagnostic, rest, output) in [
            (
                "if ($true)",
                "Missing statement block.",
                "{\n\"Alpha\"\n}",
                "Alpha",
            ),
            ("$a =", "Missing value.", "  2 +\n  3", ""),
            (
                "Write-Output --% \"x|y\" | # pipe",
                "An empty pipe element is not allowed.",
                "  Select-Object -Last 1",
                "\"x|y\"",
            ),
            (
                "Write-Output user@'first",
                "Missing quote.",
                "second'",
                "user@first\nsecond",
            ),
            (
                "try {",
                "Missing closing brace.",
                "    'ok'\n}\ncatch {\n    'error'\n}",
                "ok",
            ),
            (
                "try",
                "Missing block.",
                "{\n'once'\n}\nfinally\n{\n'after'\n}",
                "once\nafter",
            ),
            (
                "do {",
                "Missing closing brace.",
                "    'finished'\n}\nwhile ($false)",
                "finished",
            ),
            ("$v = 4 *", "Missing value.", "   5", ""),
            ("$true -and", "Missing value.", "  $true", "True"),
            ("$x = 2 -eq", "Missing value.", "  2", ""),
            (
                "1,",
                "Missing expression.",
                " 2,\n 3 | Measure-Object",
                "Count: 3",
            ),
            (
                "Get-Item . | # items",
                "Empty pipe.",
                "  Select-Object Name",
                "temp",
            ),
            (
                "$sample = @\"",
                "Missing terminator.",
                "PS C:\\> example\n**********************\n\"@",
                "",
            ),
        ] {
            for retry in [false, true] {
                let echo = if retry {
                    format!("{diagnostic}\n>> {first}\n")
                } else {
                    String::new()
                };
                let input = format!("PS> {first}\n{echo}{rest}\n{output}\nPS> Get-Date\n");
                let t = parse_text(&input);
                assert_eq!(t.records.len(), 2, "{input}");
                let r = &t.records[0];
                assert_eq!(r.command.join("\n"), format!("{first}\n{rest}"));
                let expected = [if retry { diagnostic } else { "" }, output]
                    .into_iter()
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>();
                assert_eq!(r.output.join("\n").trim_end(), expected.join("\n"));
                assert_eq!(
                    (r.first, r.last),
                    (
                        1,
                        input.lines().count() - 1 - usize::from(output.is_empty())
                    )
                );
                assert_eq!(t.records[1].command, ["Get-Date"]);
            }
        }
        let t = parse_text("PS> $s = @'\nPS> not another command\n'@\nPS> whoami\nu");
        assert_eq!(t.records.len(), 2);
        assert_eq!(t.records[0].command.len(), 3);
        let t = parse_text("PS> $s=\"first\nPS C:\\> inside\nlast\"\nPS> Get-Date\n");
        assert_eq!(t.records.len(), 2);
        assert_eq!(
            t.records[0].command,
            ["$s=\"first", "PS C:\\> inside", "last\""]
        );
        let text = format!(
            "PS> $s=\"first\n{SEPARATOR}\nCommand start time: 20240305101503\n{SEPARATOR}\nPS> Get-Date\n"
        );
        let t = parse_text(&text);
        assert_eq!(t.records.len(), 2);
        assert_eq!(t.records[1].command, ["Get-Date"]);
        assert!(complete(&["Write-Output token="]));
        assert!(complete(&["Write-Output C++"]));
        assert!(complete(&["$i++"]));
        assert!(complete(&["Write-Output '$x = '"]));
        assert!(!complete(&["Get-Date | <# title #>"]));
        assert!(!complete(&["1, # comma", "", "# note"]));
        assert!(complete(&["1, # comma", "", "# note", "2"]));
    }

    #[test]
    fn control_flow_lookahead_is_scoped_to_the_command() {
        let data = "PS> & { 'printed text' }\ncatch {\nprinted text\n}\nPS> $items = Get-ChildItem *\nfile.txt\nPS> Do { 'ok' }\nUntil ($true)\nok\nPS> Get-Date\n";
        let parsed = parse_text(data);
        assert_eq!(parsed.records.len(), 4);
        assert_eq!(
            parsed.records[0].output.join("\n"),
            "catch {\nprinted text\n}"
        );
        assert_eq!(parsed.records[1].output, ["file.txt"]);
        assert_eq!(parsed.records[2].command, ["Do { 'ok' }", "Until ($true)"]);
        assert_eq!(parsed.records[2].output, ["ok"]);

        let json = parse_text("PS> do {\n    '{\"key\": 1}'\n}\nwhile ($false)\n{\"key\": 1}\n");
        assert_eq!(json.records[0].output, ["{\"key\": 1}"]);

        // A clause without its block is output: PowerShell ran the statement.
        for (first, output) in [
            ("if ($true) { 'else' }", "else"),
            ("try { 'finally' } finally { }", "finally"),
            ("try { throw } catch { 'catch [x]' }", "catch [x]"),
        ] {
            let data = format!("PS> {first}\n{output}\nPS> Get-Date\n");
            let parsed = parse_text(&data);
            assert_eq!(parsed.records.len(), 2, "{first}");
            assert_eq!(parsed.records[0].command, [first]);
            assert_eq!(parsed.records[0].output, [output]);
        }
        // With its block on the next line, the clause is part of pasted input.
        let parsed = parse_text("PS> if ($x) { 'a' }\nelse\n{ 'b' }\nb\nPS> Get-Date\n");
        assert_eq!(
            parsed.records[0].command,
            ["if ($x) { 'a' }", "else", "{ 'b' }"]
        );
        assert_eq!(parsed.records[0].output, ["b"]);
    }

    #[test]
    fn lines_powershell_completes_do_not_swallow_later_commands() {
        let data = "PS C:\\> icacls C:\\Shares --% /grant \"Everyone:(OI)(CI)F\nprocessed file: C:\\Shares\nPS C:\\> net user backup P@ssw0rd1 /add\nThe command completed successfully.\nPS C:\\> type run.cmd\necho \"starting\nPS C:\\> whoami\n";
        let parsed = parse_text(data);
        let commands: Vec<_> = parsed
            .records
            .iter()
            .map(|r| r.command.join("\n"))
            .collect();
        assert_eq!(
            commands,
            [
                "icacls C:\\Shares --% /grant \"Everyone:(OI)(CI)F",
                "net user backup P@ssw0rd1 /add",
                "type run.cmd",
                "whoami"
            ]
        );
        assert_eq!(parsed.records[2].output, ["echo \"starting"]);
    }

    #[test]
    fn multiline_headers_and_commented_clauses_keep_their_bodies() {
        // PowerShell 7 writes the entire input, with no continuation prompt
        // inside a PSReadLine command. Verify the line where output starts.
        for input in [
            "if ($true) # explanation\n{\n'yes'\n}",
            "if ($true) <# explanation #>\n{\n'yes'\n}",
            "try { 'ok' } <# recovery #>\nfinally {\n 'done'\n}",
            "if (\n    $true\n)\n{\n'yes'\n}",
            "foreach ($x in @(\n  1, 2\n))\n{\n    $x\n}",
            "switch (\n 'a'\n)\n{\n  a { 'yes' }\n}",
            "function Get-Sample(\n [int]$x\n)\n{\n    $x\n}",
            "$x = if ($true)\n{\n 42\n}",
            "try {\n 'ok'\n} # why\ncatch {\n 'error'\n}",
            "try { 'ok' }\nfinally # cleanup\n{\n 'done'\n}",
            "do {\n 'once'\n} # until the condition\nwhile ($false)",
        ] {
            let data = format!("PS> {input}\nresult\nPS> Get-Date\n");
            let parsed = parse_text(&data);
            assert_eq!(parsed.records.len(), 2, "{input}");
            let first = &parsed.records[0];
            assert_eq!(first.command.join("\n"), input);
            assert_eq!(first.output, ["result"]);
            assert_eq!(first.last, input.lines().count() + 1);
        }
        // A comment inside a string is data. A complete expression that
        // prints JSON must not treat the opening brace as a statement body.
        let text = "PS> Write-Output (\n 'x # y'\n)\n{\"x\":1}\nPS> Get-Date";
        let parsed = parse_text(text);
        assert_eq!(
            parsed.records[0].command,
            ["Write-Output (", " 'x # y'", ")"]
        );
        assert_eq!(parsed.records[0].output, ["{\"x\":1}"]);
    }

    #[test]
    fn fallback_console_retries_after_multiline_diagnostics() {
        let first = "foreach ($x in";
        let diagnostic =
            "Missing expression in foreach loop.\nThe correct form is: foreach ($a in $b) {...}";
        let body = "    1..2)\n{\n $x\n}";
        let data = format!("PS> {first}\n{diagnostic}\n>> {first}\n{body}\n1\n2\nPS> Get-Date");
        let parsed = parse_text(&data);
        assert_eq!(parsed.records.len(), 2);
        let entry = &parsed.records[0];
        assert_eq!(entry.command.join("\n"), format!("{first}\n{body}"));
        assert_eq!(entry.output.join("\n"), format!("{diagnostic}\n1\n2"));
        assert_eq!((entry.first, entry.last), (1, 10));
        let text = "PS> if ($true)\nincomplete\nPS> Get-Date\n>> if ($true)\n{ 'a' }";
        let parsed = parse_text(text);
        assert_eq!(parsed.records.len(), 2);
        assert_eq!(parsed.records[0].output, ["incomplete"]);
    }

    #[test]
    fn unary_operators_need_operands_only_in_expressions() {
        for prefix in [
            "!",
            "-not",
            "-BNOT",
            "-split",
            "-join",
            "$x = -not",
            "!!",
            "$n = -not -not",
            "$s = ! # invert",
        ] {
            let data = format!("PS> {prefix}\n  $value\nresult\nPS> Get-Date");
            let parsed = parse_text(&data);
            assert_eq!(parsed.records[0].command, [prefix, "  $value"]);
            assert_eq!(parsed.records[0].output, ["result"]);
        }
        for first in [
            "Write-Output !",
            "Write-Output -not",
            "$x = Write-Output -join",
            "$i++",
        ] {
            let data = format!("PS> {first}\nresult\nPS> Get-Date");
            let parsed = parse_text(&data);
            assert_eq!(parsed.records[0].command, [first]);
            assert_eq!(parsed.records[0].output, ["result"]);
        }
    }

    #[test]
    fn writer_errors_stop_the_parser_at_the_first_failed_record() {
        let lines = split_lines("PS> Get-Date\nPS> Get-Item\nPS> Get-Help\n");
        let mut calls = 0;
        let mut parser = Parser::new(lines, |_, _| {
            calls += 1;
            Err(io::Error::other("output unavailable"))
        });
        assert_eq!(parser.run().unwrap_err().to_string(), "output unavailable");
        assert_eq!(calls, 1);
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

        let (h, _) = header(&[
            "開始時刻：20131002142734",
            r"ユーザー名：WS02\bob",
            "コンピューター：WS02 (Microsoft Windows NT 6.1.7601)",
        ]);
        assert_eq!(h.username, r"WS02\bob");
        assert_eq!(h.machine, "WS02");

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
        // A truncated English footer is still a footer even if the start is missing.
        let cut = [
            SEPARATOR,
            "Windows PowerShell transcript end",
            "End time: 20240305101503",
        ];
        assert_eq!(block(&cut, 0, true), Some(Block::End { end: 2 }));
        assert_eq!(block(&cut, 0, false), Some(Block::End { end: 2 }));
        let start = [
            SEPARATOR,
            "PowerShell transcript start",
            "Start time: 20240305101503",
        ];
        assert_eq!(
            block(&start, 0, true),
            Some(Block::Start {
                body_end: 3,
                end: 2,
                cut: true
            })
        );
    }

    #[test]
    fn cut_blocks_keep_their_identity_and_line_numbers() {
        let head = format!("{SEPARATOR}\nPowerShell transcript start\nStart time: 20240305101503");
        let text = format!("{head}\n{SEPARATOR}\nPS>whoami\n{head}\n");
        let t = parse_text(&text);
        assert_eq!((t.sessions, t.unended), (2, 2));
        assert_eq!(t.records[2].entry, Entry::TranscriptStart);
        assert_eq!((t.records[2].first, t.records[2].last), (6, 8));
        assert_eq!(t.records[2].problems, [CUT_HEADER]);

        let end = format!("{SEPARATOR}\nPowerShell transcript end\nEnd time: 20240305101503\n");
        let t = parse_text(&end);
        assert_eq!(t.sessions, 0);
        assert_eq!(t.records[0].entry, Entry::TranscriptEnd);
        assert_eq!(t.records[0].problems, [NO_START, CUT_FOOTER]);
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
        assert_eq!((t.sessions, t.unended), (2, 0));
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
