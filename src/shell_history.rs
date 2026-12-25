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

//! `parse-file shell-history`: the command histories of Unix shells and of the Python and Node.js
//! prompts, in Windows profiles (Git Bash, Python and Node.js on Windows) and in the file systems
//! of WSL distributions. One row per history entry, in file order. Each format is read the way
//! the program that writes it reads it back:
//!
//! - bash (`.bash_history`; `.sh_history` from bash in POSIX mode): one command per line. With
//!   `HISTTIMEFORMAT` set, bash writes `#<seconds>` before each command and keeps the lines of a
//!   multi-line command (`lithist`). A line is a time stamp when it is `#` and a digit
//!   (`HIST_TIMESTAMP_START` in bash 5.3's `lib/readline/histfile.c`).
//! - zsh (`.zsh_history`, `.zhistory`): one command per line, a line that ends with `\` going on
//!   with the next. `EXTENDED_HISTORY` lines are `: <start>:<elapsed>;<command>`. zsh writes the
//!   bytes 0x83 to 0xA2 (and NUL) as 0x83 and the byte XOR 0x20 (`readhistfile` in `Src/hist.c`,
//!   `unmetafy` in `Src/utils.c`).
//! - fish (`.local/share/fish/fish_history`): `- cmd: <command>` and its `when:`, `added_when:`
//!   and `paths:` lines; `\\` and `\n` are the only escapes (`src/history/yaml_backend.rs`).
//! - Python (`.python_history`): GNU readline's one line per command. The REPL of Python 3.13 and
//!   later ends each line of a multi-line command but the last with CR
//!   (`Lib/_pyrepl/readline.py`). libedit (macOS) writes `_HiStOrY_V2_` and then each command
//!   with `strvis` escapes (`history_load` in libedit's `history.c`, `unvis.c`).
//! - Node.js (`.node_repl_history`): newest first, one command per line. Node.js 24 and later
//!   keep a multi-line command on one line, its lines in reverse order with CR between them
//!   (`lib/internal/repl/history.js`).
//! - ksh93 (`.sh_history` that starts with 0x81): commands that each end with NUL, padded to an
//!   even offset, with command-number and cancel marks between them (`hist_eof` in
//!   `src/cmd/ksh93/edit/history.c`).
//!
//! Times come only from the file: bash's time stamp lines, zsh's start and elapsed times and
//! fish's `when` and `added_when`. An entry without a time keeps its place and has no time.

use crate::cli::{ShellHistoryOptions, ShellHistoryOutputType};
use crate::color::JunteiColor;
use crate::powershell_history::parts;
use crate::progress;
use crate::util::{self, error_msg, fmt_num, p, p_label};
use chrono::{DateTime, Datelike, SecondsFormat};
use indicatif::ProgressBar;
use serde_json::{Map, Value as Json, json};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

/// Messages about files (unreadable, or without entries) are printed up to this many; the rest
/// are only counted.
const MAX_PRINTED_ERRORS: usize = 20;
/// Values listed per summary list.
const MAX_PRINTED_VALUES: usize = 10;
/// A larger file is read up to this size.
const MAX_FILE_SIZE: u64 = 256 * 1024 * 1024;
/// A longer command is cut to this many bytes.
const MAX_ENTRY_BYTES: usize = 1024 * 1024;
/// Characters of a value quoted in a problem.
const MAX_SHOWN_CHARS: usize = 60;
/// 2004-01-01T00:00:00Z. bash 3.0 (July 2004) was the first to write time stamps.
const BASH_STAMPS_SINCE: i64 = 1_072_915_200;
/// The first line of libedit's history file.
const LIBEDIT_COOKIE: &[u8] = b"_HiStOrY_V2_";
/// ksh93's first byte and cancel mark (`HIST_UNDO`), and its command-number mark (`HIST_CMDNO`).
const KSH_UNDO: u8 = 0x81;
const KSH_CMDNO: u8 = 0x82;
/// `HIST_MARKSZ`: the size of a command-number mark.
const KSH_MARK_SIZE: usize = 6;
/// zsh's `Meta` byte.
const ZSH_META: u8 = 0x83;

// --- finding the files --------------------------------------------------------------------------

/// What a file's name says it holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Bash,
    /// ksh93's binary file, or text from bash in POSIX mode.
    ShHistory,
    Zsh,
    Fish,
    Python,
    Node,
}

/// The names the programs give their history files.
const NAMES: &[(&str, Kind)] = &[
    (".bash_history", Kind::Bash),
    (".sh_history", Kind::ShHistory),
    (".zsh_history", Kind::Zsh),
    (".zhistory", Kind::Zsh),
    (".python_history", Kind::Python),
    (".node_repl_history", Kind::Node),
    ("fish_history", Kind::Fish),
];

fn kind_of_name(name: &str) -> Option<Kind> {
    NAMES
        .iter()
        .find(|(known, _)| known.eq_ignore_ascii_case(name))
        .map(|(_, kind)| *kind)
}

/// The names `-d` looks for. Where a file is decides whether it is read ([`is_history_path`]).
fn is_history_name(name: &str) -> bool {
    kind_of_name(name).is_some()
}

/// What another name given with `-f` says, such as `bash_history` or `zsh_extended_history.txt`.
fn kind_by_keyword(name: &str) -> Option<Kind> {
    let name = name.to_ascii_lowercase();
    if name.contains("zsh") || name.contains("zhistory") {
        Some(Kind::Zsh)
    } else if name.contains("fish") {
        Some(Kind::Fish)
    } else if name.contains("python") {
        Some(Kind::Python)
    } else if name.contains("node_repl") {
        Some(Kind::Node)
    } else if name.contains("bash") {
        Some(Kind::Bash)
    } else if name.contains("sh_history") {
        Some(Kind::ShHistory)
    } else {
        None
    }
}

/// Whose history a file is, from the folders above it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Owner {
    user: String,
    /// `ProfilePath` (a Windows profile folder) or `HomePath` (a home folder in a WSL file system).
    user_source: &'static str,
    /// The Windows profile the file is in: the user's own, or the one a WSL distribution is
    /// installed in.
    profile: String,
    distribution: String,
}

/// The owner the folders above a history file name, when the file is where its program keeps
/// it: in a Windows profile (`Users\<user>`, `ServiceProfiles\<account>` or
/// `config\systemprofile`), or in a home folder of a WSL file system (`rootfs\home\<user>`,
/// `rootfs\root`, and the legacy `lxss\home\<user>` and `lxss\root`). fish keeps its history in
/// `.local\share\fish` below the home folder. Only these folders are read, never others above
/// them, which may be the analyst's own.
fn owner_of(names: &[String]) -> Option<Owner> {
    let lower: Vec<String> = names.iter().map(|n| n.to_ascii_lowercase()).collect();
    let (file, folders) = lower.split_last()?;
    let home = match kind_of_name(file)? {
        Kind::Fish => {
            let at = folders.len().checked_sub(4)?;
            folders[at + 1..]
                .iter()
                .map(String::as_str)
                .eq([".local", "share", "fish"])
                .then_some(at)?
        }
        _ => folders.len().checked_sub(1)?,
    };
    let is = |at: Option<usize>, name: &str| {
        at.and_then(|i| lower.get(i))
            .is_some_and(|folder| folder == name)
    };
    let wsl_root = |at: Option<usize>| is(at, "rootfs") || is(at, "lxss");
    if is(home.checked_sub(1), "home") && wsl_root(home.checked_sub(2)) {
        return Some(wsl_owner(names, &lower, names[home].clone(), home - 2));
    }
    if is(Some(home), "root") && wsl_root(home.checked_sub(1)) {
        return Some(wsl_owner(names, &lower, "root".into(), home - 1));
    }
    let user = windows_profile(names, &lower, home)?;
    Some(Owner {
        profile: user.clone(),
        user,
        user_source: "ProfilePath",
        distribution: String::new(),
    })
}

/// The account of the Windows profile folder at `at`: `Users\<user>`,
/// `ServiceProfiles\<account>` or `config\systemprofile` (SYSTEM, the SysWOW64 copy marked).
fn windows_profile(names: &[String], lower: &[String], at: usize) -> Option<String> {
    match lower.get(at.checked_sub(1)?)?.as_str() {
        "users" | "serviceprofiles" => Some(names[at].clone()),
        "config" if lower[at] == "systemprofile" => Some(
            if at >= 2 && lower[at - 2] == "syswow64" {
                "SYSTEM (SysWOW64)"
            } else {
                "SYSTEM"
            }
            .into(),
        ),
        _ => None,
    }
}

/// The owner of a home folder in a WSL file system whose root folder (`rootfs` or `lxss`) is at
/// `root`. The distribution is the package of `Packages\<package>\LocalState\rootfs`, the folder
/// of `wsl\<distribution>\rootfs` (WSL's own folder, or a collector's), or `lxss` for the legacy
/// install in `AppData\Local\lxss`. The profile is the one whose `AppData\Local` holds it.
fn wsl_owner(names: &[String], lower: &[String], user: String, root: usize) -> Owner {
    let at = |i: usize| lower.get(i).map(String::as_str);
    let back = |n: usize| root.checked_sub(n);
    let lxss = if lower[root] == "lxss" {
        Some(root)
    } else {
        back(1).filter(|&i| at(i) == Some("lxss"))
    };
    let (distribution, local) = if let Some(lxss) = lxss {
        ("lxss".to_owned(), lxss.checked_sub(1))
    } else if back(1).and_then(at) == Some("localstate") && back(3).and_then(at) == Some("packages")
    {
        (names[root - 2].clone(), back(4))
    } else if back(2).and_then(at) == Some("wsl") {
        (names[root - 1].clone(), back(3))
    } else {
        (String::new(), None)
    };
    let profile = local
        .filter(|&l| at(l) == Some("local") && l.checked_sub(1).and_then(at) == Some("appdata"))
        .and_then(|l| l.checked_sub(2))
        .and_then(|p| windows_profile(names, lower, p))
        .unwrap_or_default();
    Owner {
        user,
        user_source: "HomePath",
        profile,
        distribution,
    }
}

/// The files `-d`, `auto-parse` and disk-image staging select: a history file name in a folder
/// its program keeps it in ([`owner_of`]).
pub(crate) fn is_history_path(path: &Path) -> bool {
    owner_of(&parts(path)).is_some()
}

/// One history file to read.
struct Source {
    path: PathBuf,
    /// `SourceFile`: the path below the input directory with `/` between its names, or the name
    /// of a file given with `-f`. Never an absolute path.
    shown: String,
    /// What the name says; `None` when the content decides.
    kind: Option<Kind>,
    /// Whose it is, read from its absolute path so that it is the same whichever folder the
    /// input names.
    owner: Owner,
}

impl Source {
    fn new(path: PathBuf, shown: String) -> Self {
        let absolute = std::path::absolute(&path).unwrap_or_else(|_| path.clone());
        let names = parts(&absolute);
        let name = names.last().map(String::as_str).unwrap_or_default();
        Self {
            kind: kind_of_name(name).or_else(|| kind_by_keyword(name)),
            owner: owner_of(&names).unwrap_or_default(),
            path,
            shown,
        }
    }
}

/// The history files under `dir`, recursively, in path order. Their folders are looked for in
/// the absolute path, so that `-d` given a profile or home folder finds its files too.
fn find_histories(dir: &Path) -> Vec<Source> {
    util::find_files(dir, is_history_name)
        .into_iter()
        .filter(|path| is_history_path(&std::path::absolute(path).unwrap_or(path.clone())))
        .map(|path| {
            let shown = parts(path.strip_prefix(dir).unwrap_or(&path)).join("/");
            Source::new(path, shown)
        })
        .collect()
}

// --- reading ------------------------------------------------------------------------------------

/// How a file is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Format {
    Bash,
    Zsh,
    Fish,
    Python,
    Node,
    Ksh,
}

/// The format of a file, and the shell `Shell` names (empty when nothing says).
fn format_of(
    kind: Option<Kind>,
    data: &[u8],
    problems: &mut Vec<String>,
) -> (Format, &'static str) {
    match kind {
        Some(Kind::Bash) => (Format::Bash, "bash"),
        Some(Kind::ShHistory) if data.first() == Some(&KSH_UNDO) => (Format::Ksh, "ksh"),
        Some(Kind::ShHistory) => (Format::Bash, "sh"),
        Some(Kind::Zsh) => (Format::Zsh, "zsh"),
        Some(Kind::Fish) => (Format::Fish, "fish"),
        Some(Kind::Python) => (Format::Python, "python"),
        Some(Kind::Node) => (Format::Node, "node"),
        None => {
            let first = data.split(|&b| b == b'\n').next().unwrap_or_default();
            let (format, shell, what) = if data.first() == Some(&KSH_UNDO) {
                (
                    Format::Ksh,
                    "ksh",
                    "ksh93's format (its first byte is 0x81)",
                )
            } else if first.starts_with(b"- cmd") {
                (
                    Format::Fish,
                    "fish",
                    "fish's format (its first line is - cmd)",
                )
            } else if first.starts_with(LIBEDIT_COOKIE) {
                (
                    Format::Python,
                    "",
                    "libedit's format (its first line is _HiStOrY_V2_)",
                )
            } else if zsh_extended(first).is_some() {
                (Format::Zsh, "zsh", "zsh's EXTENDED_HISTORY format")
            } else if is_stamp(first) {
                (
                    Format::Bash,
                    "bash",
                    "bash's format (it starts with a time stamp line)",
                )
            } else {
                problems.push(
                    "the file's name is not a history file name and its first line has no \
                     format mark: it is read one command per line, as bash reads it"
                        .into(),
                );
                return (Format::Bash, "");
            };
            problems.push(format!(
                "the file's name is not a history file name: it is read in {what}"
            ));
            (format, shell)
        }
    }
}

/// One row: a history entry, or a line the program does not list (a time stamp line without a
/// command, a line fish ignores, a command ksh cancelled).
#[derive(Debug, Default)]
struct Entry {
    time: Option<i64>,
    duration: Option<i64>,
    first_run: Option<i64>,
    command: String,
    /// Whether the program lists it as a history entry, which [`number`] counts.
    counted: bool,
    /// The entry's place counted from the oldest (1), as the program reads them.
    number: Option<u64>,
    /// The entry's first line (from 1); `None` in ksh93's binary file.
    line: Option<usize>,
    /// The byte offset of its first byte.
    offset: usize,
    paths: Vec<String>,
    problems: Vec<String>,
}

/// Count the entries from the oldest: in file order, or from the end of a file written newest
/// first (Node.js).
fn number(entries: &mut [Entry], newest_first: bool) {
    let total = entries.iter().filter(|e| e.counted).count() as u64;
    let mut n = 0;
    for entry in entries.iter_mut().filter(|e| e.counted) {
        n += 1;
        entry.number = Some(if newest_first { total + 1 - n } else { n });
    }
}

/// The history entries of a file's bytes.
fn parse(format: Format, data: &[u8], problems: &mut Vec<String>) -> Vec<Entry> {
    let mut entries = match format {
        Format::Bash => parse_bash(data),
        Format::Zsh => parse_zsh(data),
        Format::Fish => parse_fish(data),
        Format::Python => parse_python(data, problems),
        Format::Node => parse_node(data),
        Format::Ksh => parse_ksh(data, problems),
    };
    number(&mut entries, format == Format::Node);
    entries
}

/// A line of a file: its bytes without the line feed, where it starts, its number (from 1) and
/// whether a line feed ends it.
#[derive(Clone, Copy)]
struct Line<'a> {
    bytes: &'a [u8],
    start: usize,
    number: usize,
    ended: bool,
}

impl Line<'_> {
    // Preserve offsets in the original file. Python's new REPL and Node use CR
    // inside commands, so only normalize it for formats where CRLF ends a line.
    fn strip_cr(mut self) -> Self {
        if self.ended {
            self.bytes = self.bytes.strip_suffix(b"\r").unwrap_or(self.bytes);
        }
        self
    }
}

fn lines(data: &[u8]) -> impl Iterator<Item = Line<'_>> {
    let mut start = 0;
    let mut number = 0;
    std::iter::from_fn(move || {
        if start >= data.len() {
            return None;
        }
        number += 1;
        let line = match memchr::memchr(b'\n', &data[start..]) {
            Some(i) => Line {
                bytes: &data[start..start + i],
                start,
                number,
                ended: true,
            },
            None => Line {
                bytes: &data[start..],
                start,
                number,
                ended: false,
            },
        };
        start += line.bytes.len() + 1;
        Some(line)
    })
}

/// The bytes of a command as they are put together, cut at [`MAX_ENTRY_BYTES`].
#[derive(Default)]
struct Bytes {
    data: Vec<u8>,
    dropped: usize,
}

impl Bytes {
    fn of(bytes: &[u8]) -> Self {
        let mut out = Self::default();
        out.push(bytes);
        out
    }

    fn push(&mut self, more: &[u8]) {
        let room = MAX_ENTRY_BYTES.saturating_sub(self.data.len());
        let take = room.min(more.len());
        self.data.extend_from_slice(&more[..take]);
        self.dropped += more.len() - take;
    }

    fn push_byte(&mut self, byte: u8) {
        if self.data.len() < MAX_ENTRY_BYTES {
            self.data.push(byte);
        } else {
            self.dropped += 1;
        }
    }

    fn text(self, problems: &mut Vec<String>) -> String {
        text_of(self.data, self.dropped, "command", problems)
    }
}

/// How many bytes of `bytes` end on a character boundary: a cut must not leave part of a UTF-8
/// character behind to be reported as damage.
fn whole_utf8(bytes: &[u8]) -> usize {
    for back in 1..=bytes.len().min(3) {
        let byte = bytes[bytes.len() - back];
        if byte & 0xC0 == 0x80 {
            continue;
        }
        let needed = match byte {
            0xF0.. => 4,
            0xE0.. => 3,
            0xC0.. => 2,
            _ => 1,
        };
        return if needed > back {
            bytes.len() - back
        } else {
            bytes.len()
        };
    }
    bytes.len()
}

/// A command's bytes as UTF-8 text, with what is wrong with them: invalid bytes, NULs, and the
/// bytes left out of a command that is too long.
fn text_of(mut raw: Vec<u8>, mut dropped: usize, what: &str, problems: &mut Vec<String>) -> String {
    if dropped > 0 {
        let whole = whole_utf8(&raw);
        dropped += raw.len() - whole;
        raw.truncate(whole);
    }
    let mut text = String::with_capacity(raw.len());
    let mut invalid = 0;
    for chunk in raw.utf8_chunks() {
        text.push_str(chunk.valid());
        if !chunk.invalid().is_empty() {
            text.push(char::REPLACEMENT_CHARACTER);
            invalid += 1;
        }
    }
    if invalid > 0 {
        problems.push(format!(
            "{invalid} invalid UTF-8 byte sequence(s) shown as U+FFFD"
        ));
    }
    let nuls = text.bytes().filter(|b| *b == 0).count();
    if nuls > 0 {
        problems.push(format!("{nuls} NUL character(s)"));
    }
    if dropped > 0 {
        problems.push(format!(
            "the {what} is longer than {MAX_ENTRY_BYTES} bytes: its last {dropped} bytes are not shown"
        ));
    }
    text
}

/// Bytes quoted in a problem, shortened when they are long.
fn quoted(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    let mut out: String = text.chars().take(MAX_SHOWN_CHARS).collect();
    if text.chars().count() > MAX_SHOWN_CHARS {
        out.push('…');
    }
    format!("{out:?}")
}

/// Seconds since 1970 in UTC as RFC 3339, when chrono can show them.
fn utc(seconds: i64) -> Option<String> {
    DateTime::from_timestamp(seconds, 0)
        .filter(|t| (1..=9999).contains(&t.year()))
        .map(|t| t.to_rfc3339_opts(SecondsFormat::Secs, true))
}

/// A time a file gives, when it can be shown.
fn checked_time(seconds: i64, what: &str, problems: &mut Vec<String>) -> Option<i64> {
    if utc(seconds).is_some() {
        Some(seconds)
    } else {
        problems.push(format!(
            "{what} {seconds} is outside the dates that can be shown: no time is shown"
        ));
        None
    }
}

const UNTERMINATED: &str = "the file ends without a line feed (it may have been cut short)";

// --- bash ---------------------------------------------------------------------------------------

/// A bash time stamp line: `#` and a digit (`HIST_TIMESTAMP_START`).
fn is_stamp(line: &[u8]) -> bool {
    line.len() >= 2 && line[0] == b'#' && line[1].is_ascii_digit()
}

/// The time of a time stamp line. bash reads the digits after `#` with `strtol`, and shows no
/// time for 0 or a number too large. A line with more than digits, or a time before bash wrote
/// time stamps, is more likely a line of a command than a time stamp: it has no time here.
fn bash_time(line: &[u8], problems: &mut Vec<String>) -> Option<i64> {
    let digits = &line[1..];
    if !digits.iter().all(u8::is_ascii_digit) {
        problems.push(format!(
            "bash reads the line {} as a time stamp, but it has more than digits after #: \
             no time is shown",
            quoted(line)
        ));
        return None;
    }
    match std::str::from_utf8(digits)
        .ok()
        .and_then(|s| s.parse::<i64>().ok())
    {
        None => {
            problems.push(format!(
                "the time stamp line {} is too large a number: bash shows no time for it",
                quoted(line)
            ));
            None
        }
        Some(0) => {
            problems.push("the time stamp is 0: bash shows no time for it".into());
            None
        }
        Some(seconds) if seconds < BASH_STAMPS_SINCE => {
            problems.push(format!(
                "the time stamp line {} is before 2004, when bash began writing time stamps: \
                 it may be a line of a command, and no time is shown",
                quoted(line)
            ));
            None
        }
        Some(seconds) => checked_time(seconds, "the time stamp", problems),
    }
}

/// A time stamp line waiting for its command.
struct Stamp {
    time: Option<i64>,
    line: usize,
    offset: usize,
    problems: Vec<String>,
}

impl Stamp {
    /// A time stamp line without a command after it: a row with the time and no command.
    fn alone(mut self) -> Entry {
        self.problems
            .push("a time stamp line without a command after it".into());
        Entry {
            time: self.time,
            line: Some(self.line),
            offset: self.offset,
            problems: self.problems,
            ..Entry::default()
        }
    }
}

/// A command being put together from its lines.
struct Pending {
    time: Option<i64>,
    line: usize,
    offset: usize,
    bytes: Bytes,
    /// Problems before those of the bytes (the time stamp's), and after them (the lines').
    problems: Vec<String>,
    tail: Vec<String>,
}

impl Pending {
    fn new(line: &Line<'_>, bytes: &[u8]) -> Self {
        Self {
            time: None,
            line: line.number,
            offset: line.start,
            bytes: Bytes::of(bytes),
            problems: Vec::new(),
            tail: Vec::new(),
        }
    }

    fn finish(self) -> Entry {
        let mut problems = self.problems;
        let command = self.bytes.text(&mut problems);
        problems.extend(self.tail);
        Entry {
            time: self.time,
            command,
            counted: true,
            line: Some(self.line),
            offset: self.offset,
            problems,
            ..Entry::default()
        }
    }
}

/// bash's history file. Before the first time stamp line each line is a command, as bash reads
/// a file without time stamps. After a time stamp line, the lines up to the next one are one
/// command, as bash 5.3 reads a file that starts with a time stamp when `HISTTIMEFORMAT` is set:
/// bash writes a time stamp before every command when it writes any, so the lines between two
/// are the lines of one command. Blank lines are skipped except inside such a command.
fn parse_bash(data: &[u8]) -> Vec<Entry> {
    let unread = || format!("{UNTERMINATED}: bash does not read this last line");
    let mut entries = Vec::new();
    let mut stamp: Option<Stamp> = None;
    let mut open: Option<Pending> = None;
    for line in lines(data) {
        let mut bytes = line.bytes;
        // bash takes a CR off before the line feed.
        if line.ended && bytes.last() == Some(&b'\r') {
            bytes = &bytes[..bytes.len() - 1];
        }
        if is_stamp(bytes) {
            if let Some(entry) = open.take() {
                entries.push(entry.finish());
            }
            if let Some(stamp) = stamp.take() {
                entries.push(stamp.alone());
            }
            let mut problems = Vec::new();
            let time = bash_time(bytes, &mut problems);
            if !line.ended {
                problems.push(unread());
            }
            stamp = Some(Stamp {
                time,
                line: line.number,
                offset: line.start,
                problems,
            });
            continue;
        }
        if bytes.is_empty() {
            if let Some(open) = open.as_mut() {
                open.bytes.push(b"\n");
            }
            continue;
        }
        let target = if let Some(stamp) = stamp.take() {
            if let Some(entry) = open.take() {
                entries.push(entry.finish());
            }
            let mut pending = Pending::new(&line, bytes);
            pending.time = stamp.time;
            pending.problems = stamp.problems;
            open.insert(pending)
        } else if let Some(open) = open.as_mut() {
            open.bytes.push(b"\n");
            open.bytes.push(bytes);
            open
        } else {
            let mut pending = Pending::new(&line, bytes);
            if !line.ended {
                pending.tail.push(unread());
            }
            entries.push(pending.finish());
            continue;
        };
        if !line.ended {
            target.tail.push(unread());
        }
    }
    if let Some(entry) = open {
        entries.push(entry.finish());
    }
    if let Some(stamp) = stamp {
        entries.push(stamp.alone());
    }
    entries
}

// --- zsh ----------------------------------------------------------------------------------------

/// The fields of an `EXTENDED_HISTORY` line, `: <start>:<elapsed>;<command>`: the start and
/// elapsed fields and where the command starts, as `readhistfile` finds them.
fn zsh_extended(line: &[u8]) -> Option<(&[u8], &[u8], usize)> {
    let rest = line.strip_prefix(b":")?;
    let colon = memchr::memchr(b':', rest)?;
    let semicolon = colon + 1 + memchr::memchr(b';', &rest[colon + 1..])?;
    Some((&rest[..colon], &rest[colon + 1..semicolon], semicolon + 2))
}

/// zsh's `zstrtol(field, NULL, 0)`: blanks, a sign, then a number whose base its start gives
/// (`0x` hexadecimal, `0b` binary, `0` octal), up to the first other character. Also whether the
/// field is a plain decimal number, as zsh writes it.
fn zsh_number(field: &[u8]) -> (i64, bool) {
    let mut s = field;
    while let [b' ' | b'\t', rest @ ..] = s {
        s = rest;
    }
    let plain = !s.is_empty()
        && s.iter().all(u8::is_ascii_digit)
        && (s.len() == 1 || s[0] != b'0')
        && s.len() <= 18;
    let negative = s.first() == Some(&b'-');
    if negative || s.first() == Some(&b'+') {
        s = &s[1..];
    }
    let base: u64 = match s {
        [b'0', b'x' | b'X', rest @ ..] => {
            s = rest;
            16
        }
        [b'0', b'b' | b'B', rest @ ..] => {
            s = rest;
            2
        }
        [b'0', rest @ ..] => {
            s = rest;
            8
        }
        _ => 10,
    };
    let mut value: u64 = 0;
    for &c in s {
        let digit = match c {
            b'0'..=b'9' => c - b'0',
            b'a'..=b'z' => c - b'a' + 10,
            b'A'..=b'Z' => c - b'A' + 10,
            _ => break,
        };
        if u64::from(digit) >= base {
            break;
        }
        // zsh stops adding digits to a number that overflows.
        match value
            .checked_mul(base)
            .and_then(|v| v.checked_add(u64::from(digit)))
        {
            Some(next) => value = next,
            None => return (i64::MAX, false),
        }
    }
    let value = i64::try_from(value).unwrap_or(i64::MAX);
    (if negative { -value } else { value }, plain)
}

/// zsh's `unmetafy`: 0x83 and the next byte is that byte XOR 0x20. A 0x83 at the end stays.
fn unmetafy(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == ZSH_META && i + 1 < bytes.len() {
            out.push(bytes[i + 1] ^ 0x20);
            i += 2;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    out
}

/// zsh's history file, read as `readhistline` and `readhistfile` read it.
fn parse_zsh(data: &[u8]) -> Vec<Entry> {
    let mut entries = Vec::new();
    let mut all = lines(data).map(Line::strip_cr);
    while let Some(first) = all.next() {
        let mut bytes = Bytes::of(first.bytes);
        let mut problems = Vec::new();
        let mut ended = first.ended;
        // A line that ends with a backslash goes on with the next: the backslash becomes the
        // line break.
        // A backslash outside the retained prefix still joins physical lines.
        let mut continues = first.bytes.ends_with(b"\\");
        while ended && continues {
            if bytes.dropped == 0 {
                bytes.data.pop();
                bytes.data.push(b'\n');
            }
            if let Some(next) = all.next() {
                continues = next.bytes.ends_with(b"\\");
                bytes.push(next.bytes);
                ended = next.ended;
            } else {
                problems.push(
                    "the file ends after a line that ends with a backslash: zsh waits for the \
                     next line and drops this command"
                        .into(),
                );
                break;
            }
        }
        if ended {
            // zsh writes a space after a command that ends with a backslash (and spaces): one
            // space is taken off.
            let d = &bytes.data;
            let spaces = d.iter().rev().take_while(|&&b| b == b' ').count();
            if bytes.dropped == 0
                && spaces > 0
                && d.len() > spaces
                && d[d.len() - spaces - 1] == b'\\'
            {
                bytes.data.pop();
            }
        }
        if bytes.data.is_empty() && bytes.dropped == 0 {
            continue;
        }
        let raw = &bytes.data;
        let mut entry = Entry {
            counted: true,
            line: Some(first.number),
            offset: first.start,
            ..Entry::default()
        };
        let body: &[u8] = if raw.first() == Some(&b':') {
            if let Some((start, elapsed, at)) = zsh_extended(raw) {
                let (start_value, start_plain) = zsh_number(start);
                let (elapsed_value, elapsed_plain) = zsh_number(elapsed);
                for (plain, field, name) in [
                    (start_plain, start, "start time"),
                    (elapsed_plain, elapsed, "elapsed time"),
                ] {
                    if !plain {
                        problems.push(format!(
                            "the {name} {} is not a plain decimal number: it is read as zsh reads it",
                            quoted(field)
                        ));
                    }
                }
                if start_value == 0 {
                    problems.push(
                        "the start time is 0 (zsh uses the time it reads the file instead): \
                         no time is shown"
                            .into(),
                    );
                } else {
                    entry.time = checked_time(start_value, "the start time", &mut problems);
                    if entry.time.is_some() {
                        // The second field is the elapsed time, or a finish time in old files.
                        let finish = if elapsed_value < start_value {
                            start_value.saturating_add(elapsed_value)
                        } else {
                            elapsed_value
                        };
                        entry.duration = Some(finish.saturating_sub(start_value));
                    }
                }
                &raw[at.min(raw.len())..]
            } else {
                problems.push(
                    "the line starts with : but is not an EXTENDED_HISTORY line \
                     (: <start>:<elapsed>;<command>): zsh reads an empty command from it, \
                     and the whole line is shown"
                        .into(),
                );
                raw
            }
        } else if raw.starts_with(b"\\:") {
            &raw[1..]
        } else {
            raw
        };
        if raw.contains(&0) {
            problems.push(
                "a NUL byte: zsh stops reading the file here (\"corrupt history file\")".into(),
            );
        }
        entry.command = text_of(unmetafy(body), bytes.dropped, "command", &mut problems);
        if !ended {
            problems.push(UNTERMINATED.into());
        }
        entry.problems = problems;
        entries.push(entry);
    }
    entries
}

// --- fish ---------------------------------------------------------------------------------------

/// fish's escapes: `\\` and `\n`. fish cuts a value at any other backslash; here it stays as it
/// is written, and is reported.
fn fish_unescape(value: &[u8], what: &str, problems: &mut Vec<String>) -> Bytes {
    let mut out = Bytes {
        data: Vec::with_capacity(value.len().min(MAX_ENTRY_BYTES)),
        ..Bytes::default()
    };
    let mut i = 0;
    let mut bad = None;
    while i < value.len() {
        match (value[i], value.get(i + 1)) {
            (b'\\', Some(b'\\')) => {
                out.push_byte(b'\\');
                i += 2;
            }
            (b'\\', Some(b'n')) => {
                out.push_byte(b'\n');
                i += 2;
            }
            (b'\\', next) => {
                bad.get_or_insert(i);
                out.push_byte(b'\\');
                if let Some(&next) = next {
                    out.push_byte(next);
                }
                i += 2;
            }
            (c, _) => {
                out.push_byte(c);
                i += 1;
            }
        }
    }
    if let Some(at) = bad {
        problems.push(format!(
            "the {what} has a backslash that is not \\\\ or \\n (at byte {at}): fish cuts it \
             there, and it is shown as written"
        ));
    }
    out
}

/// `key: value` on a fish line: the key before the first colon, and the value after it without
/// the white space it starts with.
fn fish_pair(line: &[u8]) -> Option<(&[u8], &[u8])> {
    let colon = memchr::memchr(b':', line)?;
    let value = &line[colon + 1..];
    let blanks = value.iter().take_while(|b| b.is_ascii_whitespace()).count();
    Some((&line[..colon], &value[blanks..]))
}

/// A fish time value (seconds since 1970).
fn fish_time(value: &[u8], key: &str, problems: &mut Vec<String>) -> Option<i64> {
    match std::str::from_utf8(value)
        .ok()
        .and_then(|s| s.parse::<i64>().ok())
    {
        Some(0) => {
            problems.push(format!("{key} is 0: no time is shown"));
            None
        }
        Some(seconds) => checked_time(seconds, key, problems),
        None => {
            problems.push(format!(
                "{key} {} is not a number: no time is shown",
                quoted(value)
            ));
            None
        }
    }
}

/// fish's history file, read as `offset_of_next_item_fish_2_0` and `decode_item_fish_2_0` read
/// it. A line fish ignores (not part of an item, and not YAML's `%`, `---` or `...`) is a row of
/// its own, so that nothing in the file is left out.
fn parse_fish(data: &[u8]) -> Vec<Entry> {
    let mut all = lines(data).map(Line::strip_cr).peekable();
    let unread = || format!("{UNTERMINATED}: fish does not read this last line");
    let mut entries = Vec::new();
    while let Some(line) = all.next() {
        let bytes = line.bytes;
        if bytes.is_empty()
            || bytes.starts_with(b"%")
            || bytes.starts_with(b"---")
            || bytes.starts_with(b"...")
        {
            continue;
        }
        let mut problems = Vec::new();
        let item = if bytes.starts_with(b"- cmd") {
            fish_pair(bytes)
        } else {
            None
        };
        let Some((_, value)) = item else {
            let why = if bytes[0] == 0 {
                "a line that starts with NUL: fish ignores it as a corrupted entry"
            } else if bytes.starts_with(b"- cmd") {
                "a - cmd line without a colon: fish cannot read it, and its history command \
                 and history search list no entry from before it"
            } else {
                "a line that is not part of a fish history entry: fish ignores it"
            };
            let command = Bytes::of(bytes).text(&mut problems);
            problems.insert(0, why.into());
            if !line.ended {
                problems.push(unread());
            }
            entries.push(Entry {
                command,
                line: Some(line.number),
                offset: line.start,
                problems,
                ..Entry::default()
            });
            continue;
        };
        let command = fish_unescape(value, "command", &mut problems);
        let mut entry = Entry {
            counted: true,
            line: Some(line.number),
            offset: line.start,
            ..Entry::default()
        };
        let mut unterminated = !line.ended;
        let mut indent = None;
        let mut when = false;
        while let Some(&next) = all.peek() {
            let spaces = next.bytes.iter().take_while(|&&b| b == b' ').count();
            let indent = *indent.get_or_insert(spaces);
            if spaces == 0 || spaces != indent {
                break;
            }
            let Some((key, value)) = fish_pair(&next.bytes[spaces..]) else {
                break;
            };
            all.next();
            unterminated |= !next.ended;
            match key {
                b"when" => {
                    when = true;
                    entry.time = fish_time(value, "when", &mut problems);
                }
                b"added_when" => entry.first_run = fish_time(value, "added_when", &mut problems),
                b"paths" => {
                    while let Some(&path) = all.peek() {
                        let spaces = path.bytes.iter().take_while(|&&b| b == b' ').count();
                        let Some(value) = path.bytes[spaces..].strip_prefix(b"- ") else {
                            break;
                        };
                        if spaces <= indent {
                            break;
                        }
                        all.next();
                        unterminated |= !path.ended;
                        let value = fish_unescape(value, "path", &mut problems);
                        entry
                            .paths
                            .push(text_of(value.data, value.dropped, "path", &mut problems));
                    }
                }
                _ => problems.push(format!("the key {} is not one fish reads", quoted(key))),
            }
        }
        if !when {
            problems.push("no when line: no time is shown".into());
        }
        let mut text_problems = Vec::new();
        entry.command = command.text(&mut text_problems);
        problems.splice(0..0, text_problems);
        if unterminated {
            problems.push(unread());
        }
        entry.problems = problems;
        entries.push(entry);
    }
    entries
}

// --- Python -------------------------------------------------------------------------------------

/// libedit's `strunvis`: the escapes `strvis` writes (`\040`, `\M-x`, `\^X`, `\\` …). Gives the
/// bytes and, at a sequence libedit cannot read, where it starts: libedit stops there.
fn unvis(src: &[u8]) -> (Bytes, Option<usize>) {
    #[derive(Clone, Copy)]
    enum State {
        Ground,
        Start,
        Meta,
        Meta1,
        Ctrl,
        Octal2,
        Octal3,
        Hex,
        Hex2,
    }
    let xdigit = |c: u8| (c as char).to_digit(16).map(|d| d as u8);
    let mut out = Bytes {
        data: Vec::with_capacity(src.len().min(MAX_ENTRY_BYTES)),
        ..Bytes::default()
    };
    let mut state = State::Ground;
    let mut acc: u8 = 0;
    let mut escape = 0;
    let mut i = 0;
    while i < src.len() {
        let c = src[i];
        match state {
            State::Ground => {
                if c == b'\\' {
                    escape = i;
                    acc = 0;
                    state = State::Start;
                } else {
                    out.push_byte(c);
                }
            }
            State::Start => {
                state = State::Ground;
                match c {
                    b'0'..=b'7' => {
                        acc = c - b'0';
                        state = State::Octal2;
                    }
                    b'M' => {
                        acc = 0x80;
                        state = State::Meta;
                    }
                    b'^' => state = State::Ctrl,
                    b'x' => state = State::Hex,
                    b'n' => out.push_byte(b'\n'),
                    b'r' => out.push_byte(b'\r'),
                    b'b' => out.push_byte(0x08),
                    b'a' => out.push_byte(0x07),
                    b'v' => out.push_byte(0x0b),
                    b't' => out.push_byte(b'\t'),
                    b'f' => out.push_byte(0x0c),
                    b's' => out.push_byte(b' '),
                    b'E' => out.push_byte(0x1b),
                    // A hidden line break or marker.
                    b'\n' | b'$' => {}
                    0x21..=0x7e => out.push_byte(c),
                    _ => return (out, Some(escape)),
                }
            }
            State::Meta => match c {
                b'-' => state = State::Meta1,
                b'^' => state = State::Ctrl,
                _ => return (out, Some(escape)),
            },
            State::Meta1 => {
                out.push_byte(acc | c);
                state = State::Ground;
            }
            State::Ctrl => {
                out.push_byte(if c == b'?' {
                    acc | 0x7f
                } else {
                    acc | (c & 0x1f)
                });
                state = State::Ground;
            }
            State::Octal2 => {
                state = State::Ground;
                if (b'0'..=b'7').contains(&c) {
                    acc = (acc << 3) + (c - b'0');
                    state = State::Octal3;
                } else {
                    out.push_byte(acc);
                    continue;
                }
            }
            State::Octal3 => {
                state = State::Ground;
                if (b'0'..=b'7').contains(&c) {
                    // More than 8 bits.
                    if acc & 0o40 != 0 {
                        return (out, Some(escape));
                    }
                    out.push_byte((acc << 3) + (c - b'0'));
                } else {
                    out.push_byte(acc);
                    continue;
                }
            }
            State::Hex => match xdigit(c) {
                Some(d) => {
                    acc = d;
                    state = State::Hex2;
                }
                None => return (out, Some(escape)),
            },
            State::Hex2 => {
                state = State::Ground;
                if let Some(d) = xdigit(c) {
                    out.push_byte((acc << 4) | d);
                } else {
                    out.push_byte(acc);
                    continue;
                }
            }
        }
        i += 1;
    }
    match state {
        State::Ground => (out, None),
        State::Octal2 | State::Octal3 | State::Hex2 => {
            out.push_byte(acc);
            (out, None)
        }
        _ => (out, Some(escape)),
    }
}

/// `.python_history`: libedit's file when it starts with `_HiStOrY_V2_`, else one command per
/// line, a line that ends with CR going on with the next (the REPL of Python 3.13 and later).
fn parse_python(data: &[u8], file_problems: &mut Vec<String>) -> Vec<Entry> {
    let mut all = lines(data).peekable();
    if all
        .peek()
        .is_some_and(|first| first.bytes.starts_with(LIBEDIT_COOKIE))
    {
        all.next();
        return all
            .map(Line::strip_cr)
            .filter(|line| !line.bytes.is_empty())
            .map(|line| {
                let mut problems = Vec::new();
                let (mut bytes, bad) = unvis(line.bytes);
                if let Some(at) = bad {
                    problems.push(format!(
                        "libedit cannot read the escape at byte {at} and stops there: the rest \
                         is shown as written"
                    ));
                    bytes.push(&line.bytes[at..]);
                }
                let mut text_problems = Vec::new();
                let command = bytes.text(&mut text_problems);
                problems.extend(text_problems);
                if !line.ended {
                    problems.push(UNTERMINATED.into());
                }
                Entry {
                    command,
                    counted: true,
                    line: Some(line.number),
                    offset: line.start,
                    problems,
                    ..Entry::default()
                }
            })
            .collect();
    }
    // A file where every line ends with CR has Windows line breaks, not multi-line commands:
    // the last line of a multi-line command never ends with CR.
    let crlf = {
        let mut ended = lines(data)
            .filter(|line| line.ended && !line.bytes.is_empty())
            .peekable();
        ended.peek().is_some() && ended.all(|line| line.bytes.ends_with(b"\r"))
    };
    if crlf {
        file_problems.push(
            "every line ends with CR LF: each line is read as one command (the REPL of \
             Python 3.13 and later would join them)"
                .into(),
        );
    }
    let mut entries = Vec::new();
    let mut open: Option<Pending> = None;
    for line in lines(data) {
        let mut bytes = line.bytes;
        if crlf && line.ended && bytes.ends_with(b"\r") {
            bytes = &bytes[..bytes.len() - 1];
        }
        let continues = line.ended && bytes.ends_with(b"\r");
        let pending = match open.as_mut() {
            Some(pending) => {
                pending.bytes.push(b"\n");
                pending.bytes.push(bytes);
                pending
            }
            None if bytes.is_empty() => continue,
            None => open.insert(Pending::new(&line, bytes)),
        };
        if !line.ended {
            pending.tail.push(UNTERMINATED.into());
        }
        if !continues {
            let mut done = open.take().expect("an entry is open");
            // The REPL takes every CR out of a multi-line command.
            done.bytes.data.retain(|&b| b != b'\r');
            entries.push(done.finish());
        }
    }
    if let Some(mut done) = open {
        done.bytes.data.retain(|&b| b != b'\r');
        done.tail.push(
            "the file ends inside a multi-line command (its last line ends with CR): the REPL \
             drops it"
                .into(),
        );
        entries.push(done.finish());
    }
    entries
}

// --- Node.js ------------------------------------------------------------------------------------

/// `.node_repl_history`: newest first, one command per line. Node.js 24 and later write a
/// multi-line command on one line with its lines in reverse order, CR between them.
fn parse_node(data: &[u8]) -> Vec<Entry> {
    let mut entries = Vec::new();
    for line in lines(data) {
        let mut bytes = line.bytes;
        // Node.js 22 and earlier write CR LF on Windows.
        if bytes.ends_with(b"\r") {
            bytes = &bytes[..bytes.len() - 1];
        }
        if bytes.is_empty() {
            continue;
        }
        let mut raw = Vec::with_capacity(bytes.len());
        for (n, part) in bytes.rsplit(|&b| b == b'\r').enumerate() {
            if n > 0 {
                raw.push(b'\n');
            }
            raw.extend_from_slice(part);
        }
        let mut problems = Vec::new();
        let command = Bytes::of(&raw).text(&mut problems);
        entries.push(Entry {
            command,
            counted: true,
            line: Some(line.number),
            offset: line.start,
            problems,
            ..Entry::default()
        });
    }
    entries
}

// --- ksh93 --------------------------------------------------------------------------------------

/// ksh93's binary history file, read as `hist_eof` reads it: after the two-byte header (0x81 and
/// the version), each command ends with NUL and NULs pad it to an even offset. At the start of a
/// command, 0x82 0x00 begins a six-byte command-number mark and 0x81 0x00 cancels the command
/// before it; a lone 0x81 or 0x82 there is skipped.
fn parse_ksh(data: &[u8], file_problems: &mut Vec<String>) -> Vec<Entry> {
    match data.get(1) {
        None => file_problems.push("the file ends inside ksh's two-byte header".into()),
        Some(0 | 1) => {}
        Some(version) => file_problems.push(format!(
            "ksh history version {version} is not one ksh93 writes (0 or 1): the file is read \
             as version 1"
        )),
    }
    let mut entries: Vec<Entry> = Vec::new();
    // The commands not cancelled, newest last.
    let mut live: Vec<usize> = Vec::new();
    let mut at = 2.min(data.len());
    loop {
        while data.get(at) == Some(&0) {
            at += 1;
        }
        let Some(&first) = data.get(at) else {
            break;
        };
        match (first, data.get(at + 1)) {
            (KSH_CMDNO, Some(0)) => {
                at += KSH_MARK_SIZE;
                continue;
            }
            (KSH_UNDO, Some(0)) => {
                match live.pop() {
                    Some(i) => {
                        let entry = &mut entries[i];
                        entry.counted = false;
                        entry.problems.push(
                            "ksh cancelled this command (a cancel mark follows it), so ksh \
                             does not list it; after r or hist -s the next entry is the command \
                             that ran"
                                .into(),
                        );
                    }
                    None => file_problems.push(format!(
                        "a cancel mark at offset {at} has no command before it"
                    )),
                }
                at += 2;
                continue;
            }
            (KSH_UNDO | KSH_CMDNO, _) => {
                at += 1;
                continue;
            }
            _ => {}
        }
        let end = memchr::memchr(0, &data[at..]).map(|n| at + n);
        let mut bytes = &data[at..end.unwrap_or(data.len())];
        // ksh writes each command with its line feed.
        if bytes.ends_with(b"\n") {
            bytes = &bytes[..bytes.len() - 1];
        }
        let mut problems = Vec::new();
        let command = Bytes::of(bytes).text(&mut problems);
        if end.is_none() {
            problems.push(
                "the command has no NUL after it (the file may have been cut short): ksh \
                 cancels such a command when it next opens the file, and does not list it"
                    .into(),
            );
        } else {
            live.push(entries.len());
        }
        entries.push(Entry {
            command,
            counted: end.is_some(),
            offset: at,
            problems,
            ..Entry::default()
        });
        match end {
            Some(end) => at = end + 1,
            None => break,
        }
    }
    entries
}

// --- run ----------------------------------------------------------------------------------------

/// Read a file, up to [`MAX_FILE_SIZE`].
fn read_source(path: &Path, problems: &mut Vec<String>) -> io::Result<Vec<u8>> {
    let metadata = path.symlink_metadata()?;
    if metadata.is_symlink() || !metadata.is_file() {
        return Err(io::Error::other(
            "expected a regular file, symbolic links are not followed",
        ));
    }
    let mut data = Vec::new();
    File::open(path)?
        .take(MAX_FILE_SIZE + 1)
        .read_to_end(&mut data)?;
    if data.len() as u64 > MAX_FILE_SIZE {
        data.truncate(MAX_FILE_SIZE as usize);
        problems.push(format!(
            "the file is larger than {} MiB: only its first {} MiB are read",
            MAX_FILE_SIZE >> 20,
            MAX_FILE_SIZE >> 20
        ));
    }
    Ok(data)
}

/// Run the command; returns the exit status.
pub fn run(opts: &ShellHistoryOptions) -> i32 {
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
            let name = parts(f).last().cloned().unwrap_or_default();
            vec![Source::new(f.clone(), name)]
        }
        (None, Some(d)) => {
            if !d.is_dir() {
                report_error(
                    None,
                    &format!("The directory does not exist: {}", d.display()),
                );
                return 1;
            }
            let found = find_histories(d);
            if found.is_empty() {
                report_error(
                    None,
                    &format!(
                        "No shell history files (.bash_history, .zsh_history, fish_history, \
                         .python_history and the like in a user's profile or home folder) were \
                         found in {}",
                        d.display()
                    ),
                );
                return 1;
            }
            found
        }
        (None, None) => unreachable!("clap requires -f or -d"),
    };
    let reads = || sources.iter().map(|source| source.path.clone()).collect();
    let start_output = || {
        crate::registry::sink(opts.output.as_ref(), opts.clobber, data_on_stdout, reads)?
            .map(|sink| Records::new(sink, opts.output_type()))
            .transpose()
            .map_err(|e| format!("Could not write the records: {e}"))
    };
    if !data_on_stdout {
        let total: u64 = sources
            .iter()
            .map(|source| {
                source
                    .path
                    .symlink_metadata()
                    .map_or(0, |m| if m.is_file() { m.len() } else { 0 })
            })
            .sum();
        p_label(
            no_color,
            "History files: ",
            &format!("{} ({})", fmt_num(sources.len()), util::size_display(total)),
        );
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
    let mut records = None;
    let mut started = false;
    let mut printed = 0usize;
    let fail = |bar: Option<&ProgressBar>, msg: &str| {
        if let Some(b) = bar {
            b.abandon();
        }
        report_error(None, msg);
    };
    for source in &sources {
        if let Some(b) = &bar {
            b.set_message(progress::message(&source.path));
        }
        let mut problems = Vec::new();
        if source.path.to_str().is_none() {
            problems.push(
                "The source path contains non-Unicode bytes; its displayed spelling uses U+FFFD"
                    .into(),
            );
        }
        let data = match read_source(&source.path, &mut problems) {
            Ok(data) => data,
            Err(e) => {
                stats.unreadable += 1;
                printed += 1;
                if printed <= MAX_PRINTED_ERRORS {
                    report_error(
                        bar.as_ref(),
                        &format!("Could not read {}: {e}", source.shown),
                    );
                }
                if let Some(b) = &bar {
                    b.inc(1);
                }
                continue;
            }
        };
        if data.is_empty() {
            problems.push("the file is empty".into());
        }
        let (format, shell) = format_of(source.kind, &data, &mut problems);
        let entries = parse(format, &data, &mut problems);
        drop(data);
        stats.count_file(shell, entries.is_empty());
        // A file that gives rows carries its problems in them; say why one gave none.
        if entries.is_empty() {
            for problem in &problems {
                printed += 1;
                if printed <= MAX_PRINTED_ERRORS {
                    report_error(bar.as_ref(), &format!("{}: {problem}", source.shown));
                }
            }
        }
        for entry in &entries {
            if !started {
                started = true;
                records = match start_output() {
                    Ok(writer) => writer,
                    Err(msg) => {
                        fail(bar.as_ref(), &msg);
                        return 1;
                    }
                };
            }
            let row = Row {
                source,
                shell,
                entry,
                file_problems: &problems,
            };
            stats.count_row(&row);
            if let Some(records) = records.as_mut()
                && let Err(e) = records.write(&row)
            {
                fail(bar.as_ref(), &format!("Could not write the records: {e}"));
                return 1;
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
                "{} more messages about files are not shown",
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
    if stats.rows == 0 {
        report_error(None, "No shell history entries were found");
    }

    // --- summary ---------------------------------------------------------------------------
    if !data_on_stdout {
        print_summary(&stats, no_color);
        if stats.rows > 0 {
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
    i32::from(stats.rows == 0)
}

// --- output ---------------------------------------------------------------------------------

const CSV_HEADER: &[&str] = &[
    "Time",
    "DurationSeconds",
    "FirstRunTime",
    "Shell",
    "Command",
    "EntryNumber",
    "LineNumber",
    "Offset",
    "User",
    "UserSource",
    "Profile",
    "Distribution",
    "Paths",
    "SourceFile",
    "Problems",
];

/// A row to write: an entry and the file it is from.
struct Row<'a> {
    source: &'a Source,
    shell: &'static str,
    entry: &'a Entry,
    /// Problems of the whole file, after the entry's own.
    file_problems: &'a [String],
}

impl Row<'_> {
    fn problems(&self) -> Vec<&str> {
        self.entry
            .problems
            .iter()
            .chain(self.file_problems)
            .map(String::as_str)
            .collect()
    }
}

/// The values of a row, in [`CSV_HEADER`] order; `None` for an empty value. Numbers keep their
/// type in JSON.
fn values(row: &Row<'_>) -> Vec<Json> {
    let s = |value: &str| {
        if value.is_empty() {
            Json::Null
        } else {
            json!(value)
        }
    };
    let time = |seconds: Option<i64>| seconds.and_then(utc).map_or(Json::Null, |t| json!(t));
    let number = |n: Option<u64>| n.map_or(Json::Null, |n| json!(n));
    let e = row.entry;
    let owner = &row.source.owner;
    vec![
        time(e.time),
        e.duration.map_or(Json::Null, |d| json!(d)),
        time(e.first_run),
        s(row.shell),
        s(&e.command),
        number(e.number),
        number(e.line.map(|n| n as u64)),
        json!(e.offset),
        s(&owner.user),
        s(owner.user_source),
        s(&owner.profile),
        s(&owner.distribution),
        json!(e.paths),
        s(&row.source.shown),
        json!(row.problems()),
    ]
}

fn csv_row(row: &Row<'_>) -> Vec<String> {
    values(row)
        .into_iter()
        .map(|value| match value {
            Json::Null => String::new(),
            Json::String(s) => s,
            Json::Array(items) => items
                .iter()
                .filter_map(Json::as_str)
                .collect::<Vec<_>>()
                .join("; "),
            other => other.to_string(),
        })
        .collect()
}

fn json_record(row: &Row<'_>) -> Json {
    let mut record = Map::new();
    for (key, value) in CSV_HEADER.iter().zip(values(row)) {
        record.insert((*key).into(), value);
    }
    Json::Object(record)
}

/// Where the records go.
enum Records {
    Csv(Box<csv::Writer<Box<dyn Write>>>),
    /// Pretty JSON objects when `true`, else one object per line.
    Json(Box<dyn Write>, bool),
}

impl Records {
    fn new(out: Box<dyn Write>, output_type: ShellHistoryOutputType) -> io::Result<Self> {
        Ok(match output_type {
            ShellHistoryOutputType::Csv => {
                let mut csv = csv::Writer::from_writer(out);
                csv.write_record(crate::output_schema::labels(CSV_HEADER.iter().copied())?)?;
                Records::Csv(Box::new(csv))
            }
            ShellHistoryOutputType::Json => Records::Json(out, true),
            ShellHistoryOutputType::Jsonl => Records::Json(out, false),
        })
    }

    fn write(&mut self, row: &Row<'_>) -> io::Result<()> {
        match self {
            Records::Csv(csv) => csv.write_record(csv_row(row))?,
            Records::Json(out, pretty) => {
                crate::output_schema::write_json(&mut *out, &json_record(row), *pretty)?;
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
    /// Files read, by the shell `Shell` names.
    files: BTreeMap<&'static str, usize>,
    empty: usize,
    unreadable: usize,
    rows: usize,
    /// Rows by shell.
    shells: BTreeMap<&'static str, usize>,
    timed: usize,
    first: Option<i64>,
    last: Option<i64>,
    problems: usize,
    /// Rows by user (and WSL distribution).
    users: BTreeMap<String, usize>,
}

fn shell_label(shell: &'static str) -> &'static str {
    if shell.is_empty() { "(unknown)" } else { shell }
}

impl Stats {
    fn count_file(&mut self, shell: &'static str, empty: bool) {
        *self.files.entry(shell_label(shell)).or_default() += 1;
        if empty {
            self.empty += 1;
        }
    }

    fn count_row(&mut self, row: &Row<'_>) {
        self.rows += 1;
        *self.shells.entry(shell_label(row.shell)).or_default() += 1;
        if let Some(time) = row.entry.time {
            self.timed += 1;
            self.first = Some(self.first.map_or(time, |t| t.min(time)));
            self.last = Some(self.last.map_or(time, |t| t.max(time)));
        }
        if !row.entry.problems.is_empty() || !row.file_problems.is_empty() {
            self.problems += 1;
        }
        let owner = &row.source.owner;
        let user = match (owner.user.is_empty(), owner.distribution.is_empty()) {
            (true, _) => "(unknown)".to_owned(),
            (false, true) => owner.user.clone(),
            (false, false) => format!("{} (WSL: {})", owner.user, owner.distribution),
        };
        *self.users.entry(user).or_default() += 1;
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
    let files: usize = stats.files.values().sum();
    p_label(
        no_color,
        "History files read: ",
        &if files == 0 {
            "0".to_owned()
        } else {
            format!("{} ({})", fmt_num(files), counts(&stats.files))
        },
    );
    if stats.empty > 0 {
        p_label(no_color, "Files without entries: ", &fmt_num(stats.empty));
    }
    if stats.unreadable > 0 {
        p_label(no_color, "Could not read: ", &fmt_num(stats.unreadable));
    }
    p_label(
        no_color,
        "Entries: ",
        &if stats.rows == 0 {
            "0".to_owned()
        } else {
            format!("{} ({})", fmt_num(stats.rows), counts(&stats.shells))
        },
    );
    p_label(
        no_color,
        "Entries with a time: ",
        &format!("{} of {}", fmt_num(stats.timed), fmt_num(stats.rows)),
    );
    if let (Some(first), Some(last)) = (stats.first.and_then(utc), stats.last.and_then(utc)) {
        p_label(
            no_color,
            "Earliest and latest times: ",
            &format!("{first} – {last}"),
        );
    }
    if stats.problems > 0 {
        p_label(
            no_color,
            "Entries with problems (see Problems): ",
            &fmt_num(stats.problems),
        );
    }
    if !stats.users.is_empty() {
        p(None, "", true);
        p(JunteiColor::Orange.rdg(no_color), "Users:", true);
        let mut list: Vec<(&String, &usize)> = stats.users.iter().collect();
        list.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        for (user, n) in list.iter().take(MAX_PRINTED_VALUES) {
            let entries = if **n == 1 { "entry" } else { "entries" };
            p(
                None,
                &format!("  {user} ({} {entries})", fmt_num(**n)),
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
    p(None, "", true);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(path: &str) -> Vec<String> {
        path.split('/').map(str::to_owned).collect()
    }

    fn owner(path: &str) -> Option<(String, &'static str, String, String)> {
        owner_of(&names(path)).map(|o| (o.user, o.user_source, o.profile, o.distribution))
    }

    fn own(
        user: &str,
        source: &'static str,
        profile: &str,
        distribution: &str,
    ) -> Option<(String, &'static str, String, String)> {
        Some((user.into(), source, profile.into(), distribution.into()))
    }

    #[test]
    fn owners_come_from_the_folders_the_programs_use() {
        assert_eq!(
            owner("C/Users/analyst/.bash_history"),
            own("analyst", "ProfilePath", "analyst", "")
        );
        assert_eq!(
            owner("C/Users/analyst/.local/share/fish/fish_history"),
            own("analyst", "ProfilePath", "analyst", "")
        );
        assert_eq!(
            owner("C/Windows/System32/config/systemprofile/.python_history"),
            own("SYSTEM", "ProfilePath", "SYSTEM", "")
        );
        assert_eq!(
            owner("C/Windows/SysWOW64/config/systemprofile/.bash_history"),
            own("SYSTEM (SysWOW64)", "ProfilePath", "SYSTEM (SysWOW64)", "")
        );
        assert_eq!(
            owner("C/Windows/ServiceProfiles/NetworkService/.node_repl_history"),
            own("NetworkService", "ProfilePath", "NetworkService", "")
        );
        assert_eq!(
            owner(
                "C/Users/alice/AppData/Local/Packages/CanonicalGroupLimited.Ubuntu_79rhkp1fndgsc/LocalState/rootfs/home/analyst/.zsh_history"
            ),
            own(
                "analyst",
                "HomePath",
                "alice",
                "CanonicalGroupLimited.Ubuntu_79rhkp1fndgsc"
            )
        );
        assert_eq!(
            owner("C/Users/alice/AppData/Local/wsl/Debian/rootfs/root/.bash_history"),
            own("root", "HomePath", "alice", "Debian")
        );
        assert_eq!(
            owner("HOST/WSL/kali-linux/rootfs/home/analyst/.local/share/fish/fish_history"),
            own("analyst", "HomePath", "", "kali-linux")
        );
        assert_eq!(
            owner("C/Users/alice/AppData/Local/lxss/home/analyst/.bash_history"),
            own("analyst", "HomePath", "alice", "lxss")
        );
        assert_eq!(
            owner("C/Users/alice/AppData/Local/lxss/root/.sh_history"),
            own("root", "HomePath", "alice", "lxss")
        );
        assert_eq!(
            owner("C/Users/alice/AppData/Local/lxss/rootfs/home/analyst/.zhistory"),
            own("analyst", "HomePath", "alice", "lxss")
        );
        assert_eq!(
            owner("c/users/Alice/.BASH_HISTORY"),
            own("Alice", "ProfilePath", "Alice", "")
        );
        // Other places and names are not read.
        for path in [
            "C/Users/analyst/Documents/.bash_history",
            "C/Users/analyst/fish_history",
            "C/Users/analyst/.config/fish/fish_history",
            "home/analyst/.bash_history",
            "C/Users/analyst/AppData/Local/lxss/home-backup/analyst/.bash_history",
            "C/Users/analyst/AppData/Local/lxss/root.old/.bash_history",
            "C/Users/analyst/.bash_history.bak",
            ".bash_history",
        ] {
            assert_eq!(owner(path), None, "{path}");
        }
    }

    fn parsed(format: Format, data: &[u8]) -> (Vec<Entry>, Vec<String>) {
        let mut problems = Vec::new();
        let entries = parse(format, data, &mut problems);
        (entries, problems)
    }

    fn commands(entries: &[Entry]) -> Vec<&str> {
        entries.iter().map(|e| e.command.as_str()).collect()
    }

    #[test]
    fn bash_lines_time_stamps_and_multi_line_commands() {
        let (entries, _) = parsed(
            Format::Bash,
            b"ls\n\n# a comment\n#1798088607\ncd /tmp\n#1798088610\ncat <<'EOF'\n#!/bin/sh\n\nEOF\n\n",
        );
        assert_eq!(
            commands(&entries),
            [
                "ls",
                "# a comment",
                "cd /tmp",
                "cat <<'EOF'\n#!/bin/sh\n\nEOF\n"
            ]
        );
        assert_eq!(
            entries.iter().map(|e| e.time).collect::<Vec<_>>(),
            [None, None, Some(1_798_088_607), Some(1_798_088_610)]
        );
        assert_eq!(
            entries.iter().map(|e| e.line).collect::<Vec<_>>(),
            [Some(1), Some(3), Some(5), Some(7)]
        );
        assert_eq!(entries[2].offset, 28);
        assert_eq!(
            entries.iter().map(|e| e.number).collect::<Vec<_>>(),
            [Some(1), Some(2), Some(3), Some(4)]
        );
        assert!(entries.iter().all(|e| e.problems.is_empty()));
    }

    #[test]
    fn bash_odd_time_stamps_are_reported() {
        let (entries, _) = parsed(
            Format::Bash,
            b"#1798088607\r\n#12abc\nfirst\n#0\nsecond\n#99999999999999999999\nthird\n#5\nfourth\n#1798088700",
        );
        // A time stamp after a time stamp is a row of its own, and so is one at the end.
        assert_eq!(
            commands(&entries),
            ["", "first", "second", "third", "fourth", ""]
        );
        assert_eq!(entries[0].time, Some(1_798_088_607));
        assert_eq!(entries[0].number, None);
        assert_eq!(
            entries[0].problems,
            ["a time stamp line without a command after it"]
        );
        assert!(entries[1].problems[0].contains("more than digits after #"));
        assert_eq!(entries[1].time, None);
        assert!(entries[2].problems[0].contains("is 0"));
        assert!(entries[3].problems[0].contains("too large"));
        assert!(entries[4].problems[0].contains("before 2004"));
        assert_eq!(entries[5].time, Some(1_798_088_700));
        assert_eq!(
            entries[5].problems,
            [
                "the file ends without a line feed (it may have been cut short): bash does not read this last line",
                "a time stamp line without a command after it"
            ]
        );
        assert_eq!(
            entries.iter().map(|e| e.number).collect::<Vec<_>>(),
            [None, Some(1), Some(2), Some(3), Some(4), None]
        );
    }

    #[test]
    fn bash_damage_is_reported_in_the_entry() {
        let mut data = b"echo \xff\nlast".to_vec();
        data.extend(std::iter::repeat_n(b'x', MAX_ENTRY_BYTES));
        let (entries, _) = parsed(Format::Bash, &data);
        assert_eq!(entries[0].command, "echo \u{fffd}");
        assert_eq!(
            entries[0].problems,
            ["1 invalid UTF-8 byte sequence(s) shown as U+FFFD"]
        );
        assert_eq!(entries[1].command.len(), MAX_ENTRY_BYTES);
        assert_eq!(
            entries[1].problems,
            [
                format!("the command is longer than {MAX_ENTRY_BYTES} bytes: its last 4 bytes are not shown"),
                "the file ends without a line feed (it may have been cut short): bash does not read this last line".into()
            ]
        );
    }

    #[test]
    fn zsh_extended_history_metafied_bytes_and_continued_lines() {
        let data = b": 1798088844:2;sleep 2\n\
            : 1798088850:0;echo \xe6\x83\xb7\xa5\n\
            : 1798088860:0;: starts with a colon\n\
            : 1798088870:0;for i in 1 2; do\\\n  echo $i\\\ndone\n\
            : 1798088880:0;echo done \\\\ \n\
            \\: plain with a colon\n\
            plain\n";
        let (entries, _) = parsed(Format::Zsh, data);
        assert_eq!(
            commands(&entries),
            [
                "sleep 2",
                "echo 日",
                ": starts with a colon",
                "for i in 1 2; do\n  echo $i\ndone",
                "echo done \\\\",
                ": plain with a colon",
                "plain"
            ]
        );
        assert_eq!(entries[0].time, Some(1_798_088_844));
        assert_eq!(entries[0].duration, Some(2));
        assert_eq!(entries[5].time, None);
        assert_eq!(
            entries.iter().map(|e| e.line).collect::<Vec<_>>(),
            [
                Some(1),
                Some(2),
                Some(3),
                Some(4),
                Some(7),
                Some(8),
                Some(9)
            ]
        );
        assert!(entries.iter().all(|e| e.problems.is_empty()), "{entries:?}");
    }

    #[test]
    fn zsh_odd_lines_are_reported() {
        let (entries, _) = parsed(
            Format::Zsh,
            b": not extended\n: 0:0;zero\n: 017:0;octal\n: 1798088844:1798088850;old finish\nnul\0here\nlast\\\n",
        );
        assert_eq!(entries[0].command, ": not extended");
        assert!(entries[0].problems[0].contains("not an EXTENDED_HISTORY line"));
        assert_eq!(entries[1].time, None);
        assert!(entries[1].problems[0].contains("start time is 0"));
        assert!(entries[2].problems[0].contains("not a plain decimal number"));
        // zsh reads 017 as octal.
        assert_eq!(entries[2].time, Some(15));
        assert_eq!(entries[3].duration, Some(6));
        assert!(entries[4].problems[0].contains("NUL byte"));
        assert_eq!(entries[5].command, "last\n");
        assert!(entries[5].problems[0].contains("ends after a line that ends with a backslash"));
    }

    #[test]
    fn other_history_decoders_honor_the_same_byte_limit() {
        let long = "x".repeat(MAX_ENTRY_BYTES - 1) + "あ!";
        for (format, data) in [
            (Format::Fish, format!("- cmd: {long}\n  when: 1798089000\n")),
            (Format::Python, format!("_HiStOrY_V2_\n{long}\n")),
        ] {
            let (entries, _) = parsed(format, data.as_bytes());
            assert_eq!(entries.len(), 1);
            assert_eq!(entries[0].command.len(), MAX_ENTRY_BYTES - 1);
            assert!(
                entries[0]
                    .problems
                    .iter()
                    .any(|p| p.contains("last 4 bytes"))
            );
        }
    }

    #[test]
    fn truncating_a_zsh_continuation_does_not_invent_another_command() {
        let data = "x".repeat(MAX_ENTRY_BYTES + 1) + "\\\nend\nnext\n";
        let (entries, _) = parsed(Format::Zsh, data.as_bytes());
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].command.len(), MAX_ENTRY_BYTES);
        assert!(entries[0].problems[0].contains("last 5 bytes"));
        assert_eq!(entries[1].command, "next");
        assert_eq!(entries[1].line, Some(3));
    }

    #[test]
    fn windows_line_endings_keep_the_command_and_timestamp() {
        let (entries, _) = parsed(
            Format::Fish,
            b"- cmd: history\r\n  when: 1798089000\r\n  paths:\r\n    - one.txt\r\n",
        );
        assert_eq!(commands(&entries), ["history"]);
        assert_eq!(entries[0].time, Some(1_798_089_000));
        assert_eq!(entries[0].paths, ["one.txt"]);
        assert!(entries[0].problems.is_empty());
        let (entries, _) = parsed(Format::Zsh, b": 1798089000:2;one\\\r\ntwo\r\nthree\r\n");
        assert_eq!(commands(&entries), ["one\ntwo", "three"]);
        assert_eq!(entries[1].offset, b": 1798089000:2;one\\\r\ntwo\r\n".len());
        let (entries, _) = parsed(Format::Python, b"_HiStOrY_V2_\r\nprint(1)\r\n");
        assert_eq!(commands(&entries), ["print(1)"]);
    }

    #[test]
    fn time_outside_the_four_digit_year_range_is_reported() {
        let (entries, _) = parsed(Format::Bash, b"#253402300799\nok\n#253402300800\ninvalid\n");
        assert_eq!(
            entries[0].time.and_then(utc).as_deref(),
            Some("9999-12-31T23:59:59Z")
        );
        assert_eq!(entries[1].time, None);
        assert!(entries[1].problems[0].contains("outside"));
    }

    #[test]
    fn fish_items_escapes_and_stray_lines() {
        let data = b"- cmd: echo 'back\\\\slash'\n  when: 1798089000\n\
            - cmd: for i in 1 2\\necho $i\\nend\n  when: 1798089010\n  added_when: 1798088000\n  paths:\n    - notes.txt\n    - cases\n\
            stray line\n\
            ---\n\
            - cmd: bad \\t escape\n  when: soon\n\
            - cmd: last\n  when: 1798089020";
        let (entries, _) = parsed(Format::Fish, data);
        assert_eq!(
            commands(&entries),
            [
                "echo 'back\\slash'",
                "for i in 1 2\necho $i\nend",
                "stray line",
                "bad \\t escape",
                "last"
            ]
        );
        assert_eq!(entries[1].time, Some(1_798_089_010));
        assert_eq!(entries[1].first_run, Some(1_798_088_000));
        assert_eq!(entries[1].paths, ["notes.txt", "cases"]);
        assert_eq!(entries[2].number, None);
        assert!(entries[2].problems[0].contains("not part of a fish history entry"));
        assert!(entries[3].problems[0].contains("backslash that is not"));
        assert!(entries[3].problems[1].contains("not a number"));
        assert_eq!(entries[4].time, Some(1_798_089_020));
        assert!(entries[4].problems[0].contains("fish does not read this last line"));
        assert_eq!(
            entries.iter().map(|e| e.number).collect::<Vec<_>>(),
            [Some(1), Some(2), None, Some(3), Some(4)]
        );
    }

    #[test]
    fn libedit_escapes() {
        fn decoded(input: &[u8]) -> (Vec<u8>, Option<usize>) {
            let (bytes, bad) = unvis(input);
            assert_eq!(bytes.dropped, 0);
            (bytes.data, bad)
        }
        assert_eq!(
            decoded(
                br"a\040b\011c\012\134\M-f\M^W\^?\^A\x41\s\q\
"
            ),
            (b"a b\tc\n\\\xe6\x97\x7f\x01A q".to_vec(), None)
        );
        assert_eq!(decoded(br"ab\400"), (b"ab".to_vec(), Some(2)));
        assert_eq!(decoded(br"ab\Mx"), (b"ab".to_vec(), Some(2)));
        assert_eq!(decoded(br"ab\"), (b"ab".to_vec(), Some(2)));
        assert_eq!(decoded(br"\1x\12"), (b"\x01x\x0a".to_vec(), None));
        let (entries, _) = parsed(
            Format::Python,
            b"_HiStOrY_V2_\nimport\\040os\n\nbad\\400x\n",
        );
        assert_eq!(commands(&entries), ["import os", "bad\\400x"]);
        assert!(entries[1].problems[0].contains("cannot read the escape at byte 3"));
    }

    #[test]
    fn python_multi_line_commands_and_windows_line_breaks() {
        let (entries, problems) = parsed(
            Format::Python,
            b"print(1)\ndef f(x):\r\n    return x\r\n    \n\nf(2)\n",
        );
        assert_eq!(
            commands(&entries),
            ["print(1)", "def f(x):\n    return x\n    ", "f(2)"]
        );
        assert_eq!(entries[2].line, Some(6));
        assert!(problems.is_empty());
        let (entries, problems) = parsed(Format::Python, b"a\r\nb\r\n");
        assert_eq!(commands(&entries), ["a", "b"]);
        assert!(problems[0].contains("CR LF"));
        let (entries, _) = parsed(Format::Python, b"a\ndef f():\r\n");
        assert_eq!(commands(&entries), ["a", "def f():"]);
        assert!(entries[1].problems[0].contains("ends inside a multi-line command"));
    }

    #[test]
    fn node_is_newest_first() {
        let (entries, _) = parsed(
            Format::Node,
            b".exit\n}\r  return x * 2\rfunction double(x) {\n1 + 1\r\n",
        );
        assert_eq!(
            commands(&entries),
            [".exit", "function double(x) {\n  return x * 2\n}", "1 + 1"]
        );
        assert_eq!(
            entries.iter().map(|e| e.number).collect::<Vec<_>>(),
            [Some(3), Some(2), Some(1)]
        );
    }

    #[test]
    fn ksh93_commands_marks_and_cancels() {
        let mut data = vec![0x81, 0x01];
        data.extend(b"cd /tmp\n\0");
        data.extend(b"r print\n\0\0");
        data.extend([0x81, 0x00]);
        data.extend([0x82, 0x00, 0x00, 0x00, 0x07, 0x00]);
        data.extend(b"print hello\n\0");
        data.extend(b"cut");
        let (entries, problems) = parsed(Format::Ksh, &data);
        assert!(problems.is_empty());
        assert_eq!(
            commands(&entries),
            ["cd /tmp", "r print", "print hello", "cut"]
        );
        assert_eq!(
            entries.iter().map(|e| e.number).collect::<Vec<_>>(),
            [Some(1), None, Some(2), None]
        );
        assert_eq!(
            entries.iter().map(|e| e.offset).collect::<Vec<_>>(),
            [2, 11, 29, 42]
        );
        assert!(entries[1].problems[0].contains("ksh cancelled this command"));
        assert!(entries[3].problems[0].contains("no NUL after it"));
        let (_, problems) = parsed(Format::Ksh, &[0x81, 0x07, 0x81, 0x00]);
        assert!(problems[0].contains("version 7"));
        assert!(problems[1].contains("no command before it"));
    }

    #[test]
    fn formats_of_other_names_come_from_the_content() {
        let mut problems = Vec::new();
        assert_eq!(
            format_of(None, b"- cmd: ls\n", &mut problems),
            (Format::Fish, "fish")
        );
        assert_eq!(
            format_of(None, b": 1:0;ls\n", &mut problems),
            (Format::Zsh, "zsh")
        );
        assert_eq!(
            format_of(None, b"#1798088607\nls\n", &mut problems),
            (Format::Bash, "bash")
        );
        assert_eq!(
            format_of(None, b"_HiStOrY_V2_\n", &mut problems),
            (Format::Python, "")
        );
        assert_eq!(
            format_of(None, b"\x81\x01", &mut problems),
            (Format::Ksh, "ksh")
        );
        assert_eq!(format_of(None, b"ls\n", &mut problems), (Format::Bash, ""));
        assert_eq!(problems.len(), 6);
        assert_eq!(
            format_of(Some(Kind::ShHistory), b"ls\n", &mut problems),
            (Format::Bash, "sh")
        );
        assert_eq!(kind_by_keyword("zsh_extended_history.txt"), Some(Kind::Zsh));
        assert_eq!(kind_by_keyword("bash_history"), Some(Kind::Bash));
        assert_eq!(kind_by_keyword("notes.txt"), None);
    }

    #[test]
    fn column_names_are_kept_by_the_output_schema() {
        let labels = crate::output_schema::labels(CSV_HEADER.iter().copied()).unwrap();
        assert_eq!(labels, CSV_HEADER);
        for label in CSV_HEADER {
            assert_eq!(crate::output_schema::name(label), *label);
        }
    }
}
