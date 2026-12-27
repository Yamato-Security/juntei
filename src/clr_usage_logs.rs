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

//! `parse-file clr-usage-logs`: the assembly usage logs the .NET Framework 4 runtime writes for
//! Auto NGen, `<program>.log` in `Microsoft\CLR_v4.0\UsageLogs` (x64), `CLR_v4.0_32` (x86) and
//! `CLR_v4.0_ARM64` below a profile's `AppData\Local`, or below `Packages\<package>\AC` for a
//! packaged app.
//!
//! The runtime names a log after the program's image file (`tool.exe.log`) and writes it once, when
//! the program's runtime shuts down normally, unless the log was written in the last 24 hours. It
//! replaces the whole file, so a log holds only the run that wrote it last. (The runtime tested,
//! `clr.dll` 4.8.10011.0, writes logs only when `AllowPotentiallyInsecureAutoNgenBehaviors` is 1
//! in `HKLM\SOFTWARE\Microsoft\.NETFramework`.) Its UTF-8 lines are:
//!
//! - `1,"<binder>","<scope>",<id>`: a binding context and the number later lines refer to it by
//!   (`1,"fusion","GAC",0` and `1,"WinRT","NotApp",1` in a desktop program);
//! - `3,"<display name>","<native image path>",<id>`: a GAC assembly loaded from its native image;
//! - `2,"<display name or .winmd path>",<id>`: an assembly loaded without a native image.
//!
//! One record per log, because a log is one record of one run: the file name gives the program and
//! the folders above it the user and the runtime. The lines become lists. The logs hold no times,
//! and none are taken from the file system.
//!
//! A log is read up to [`MAX_FILE`] bytes; the runtime writes at most 32 KiB. Lines that are not
//! the runtime's are reported in `Problems` with what could be read of them.

use crate::cli::{ClrUsageLogsOptions, ClrUsageLogsOutputType};
use crate::color::JunteiColor;
use crate::powershell_history::parts;
use crate::progress;
use crate::util::{self, error_msg, fmt_num, p, p_label};
use indicatif::ProgressBar;
use serde_json::{Map, Value as Json, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

/// Files that could not be read are printed up to this many; the rest are only counted.
const MAX_PRINTED_ERRORS: usize = 20;
/// Values listed per summary list.
const MAX_PRINTED_VALUES: usize = 10;
/// Distinct values a summary list counts; later new values are counted together.
const MAX_COUNTED_VALUES: usize = 100_000;
/// The bytes of a log that are read. The runtime keeps a log in a 32 KiB buffer and writes no log
/// at all when a run's lines don't fit in it.
const MAX_FILE: u64 = 1024 * 1024;
/// Problems with single lines listed per log; the rest are counted.
const MAX_LINE_PROBLEMS: usize = 20;
/// Characters of a line or value quoted in a problem.
const SHOWN_CHARS: usize = 64;

// --- discovery -------------------------------------------------------------------------------

/// A file name without its `.log` extension, when it has one and a name before it.
fn without_log(name: &str) -> Option<&str> {
    let cut = name.len().checked_sub(4).filter(|&cut| cut > 0)?;
    name.get(cut..)?
        .eq_ignore_ascii_case(".log")
        .then(|| &name[..cut])
}

/// A runtime's folder: `CLR_v4.0`, `CLR_v4.0_32`, `CLR_v4.0_ARM64` and any other `CLR_` name.
fn is_runtime_folder(name: &str) -> bool {
    name.get(..4)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("CLR_"))
}

/// A `.log` file in the `UsageLogs` folder of a runtime's folder, where the runtime writes its
/// usage logs. `ngen.log`, beside `UsageLogs`, is the NGen service's own log and is not selected.
pub(crate) fn is_log_path(path: &Path) -> bool {
    // Avoid splitting every path in a disk image. A flattened collection can preserve
    // the original Windows path (backslashes included) in a single Unix file name.
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("log"))
        && matches!(parts(path).as_slice(), [.., runtime, folder, file]
            if is_runtime_folder(runtime) && folder.eq_ignore_ascii_case("UsageLogs")
                && without_log(file).is_some())
}

/// Whose log a file is and which runtime wrote it, from the folders above it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Owner {
    user: String,
    /// The package folder of a packaged app's log (`Packages\<package>\AC`).
    package: String,
    /// The runtime's folder: `CLR_v4.0`, `CLR_v4.0_32`, `CLR_v4.0_ARM64`.
    runtime: String,
}

/// The owner of a log at `...\<profile>\AppData\Local\Microsoft\CLR_*\UsageLogs\<program>.log`,
/// or at `...\AppData\Local\Packages\<package>\AC\Microsoft\...` for a packaged app. The profile
/// is `Users\<user>`, `ServiceProfiles\<account>` or `config\systemprofile` (SYSTEM, the SysWOW64
/// copy marked). Only these folders count, never others above them, which may be the
/// examiner's own.
fn owner_of(names: &[String]) -> Owner {
    let n = names.len();
    let mut owner = Owner::default();
    if n >= 3 && names[n - 2].eq_ignore_ascii_case("UsageLogs") && is_runtime_folder(&names[n - 3])
    {
        owner.runtime = names[n - 3].clone();
    }
    let Some(microsoft) = n.checked_sub(4) else {
        return owner;
    };
    if owner.runtime.is_empty() || !names[microsoft].eq_ignore_ascii_case("Microsoft") {
        return owner;
    }
    let is = |at: Option<usize>, name: &str| {
        at.and_then(|i| names.get(i))
            .is_some_and(|folder| folder.eq_ignore_ascii_case(name))
    };
    let back = |k: usize| microsoft.checked_sub(k);
    let profile = if is(back(1), "Local") && is(back(2), "AppData") {
        back(3)
    } else if is(back(1), "AC")
        && is(back(3), "Packages")
        && is(back(4), "Local")
        && is(back(5), "AppData")
    {
        owner.package = names[microsoft - 2].clone();
        back(6)
    } else {
        None
    };
    let Some(at) = profile else {
        return owner;
    };
    if is(at.checked_sub(1), "Users") || is(at.checked_sub(1), "ServiceProfiles") {
        owner.user = names[at].clone();
    } else if is(Some(at), "systemprofile") && is(at.checked_sub(1), "config") {
        owner.user = if is(at.checked_sub(2), "SysWOW64") {
            "SYSTEM (SysWOW64)".into()
        } else {
            "SYSTEM".into()
        };
    }
    owner
}

/// The processor architecture of the runtime that writes to a folder.
fn architecture(runtime: &str) -> &'static str {
    let lower = runtime.to_ascii_lowercase();
    let Some(rest) = lower.strip_prefix("clr_v") else {
        return "";
    };
    let (version, suffix) = rest.split_once('_').unwrap_or((rest, ""));
    if version.is_empty() || !version.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        return "";
    }
    match suffix {
        "" => "x64",
        "32" => "x86",
        "arm64" => "ARM64",
        _ => "",
    }
}

/// The architecture a native image path names: `NativeImages_v4.0.30319_64` (x64), `_32` (x86)
/// or `_ARM64`.
fn image_architecture(path: &str) -> Option<&'static str> {
    let lower = path.to_ascii_lowercase();
    let start = lower.find("nativeimages_v")?;
    let folder = lower[start..].split(['\\', '/']).next()?;
    let suffix = folder.rsplit('_').next()?;
    match suffix {
        "64" => Some("x64"),
        "32" => Some("x86"),
        "arm64" => Some("ARM64"),
        _ => None,
    }
}

/// One log to read.
struct Source {
    path: PathBuf,
    /// `SourceFile`: the path below the input directory with `/` between its names, or the name
    /// of a file given with `-f`. Never an absolute path.
    shown: String,
    owner: Owner,
    /// The log's name without `.log`: the program's image file name.
    program: String,
}

impl Source {
    /// The owner is read from the absolute path, so that a log given with `-f` or found with
    /// `-d .` keeps its user.
    fn new(path: PathBuf, shown: String) -> Self {
        let layout = std::path::absolute(&path).unwrap_or_else(|_| path.clone());
        let names = parts(&layout);
        let name = names.last().map_or("", String::as_str);
        let program = without_log(name).unwrap_or(name).to_owned();
        Self {
            owner: owner_of(&names),
            path,
            shown,
            program,
        }
    }
}

/// The logs under `dir`, in path order. The folders are checked in the absolute path, so that
/// `-d .` inside a `UsageLogs` folder finds its logs too.
fn find_logs(dir: &Path) -> Vec<Source> {
    util::find_files(dir, |name| without_log(name).is_some())
        .into_iter()
        .filter(|path| is_log_path(&std::path::absolute(path).unwrap_or_else(|_| path.clone())))
        .map(|path| {
            let shown = parts(path.strip_prefix(dir).unwrap_or(&path)).join("/");
            Source::new(path, shown)
        })
        .collect()
}

// --- lines ---------------------------------------------------------------------------------

/// One assembly line (`2` or `3`).
#[derive(Clone, Debug, PartialEq, Eq)]
struct Assembly {
    line: usize,
    /// The display name, or the path of a Windows Runtime metadata file, as written.
    text: String,
    /// The native image path of a `3` line.
    native_image: Option<String>,
    context: i64,
}

impl Assembly {
    /// The simple name of a display name, or the file name of a path.
    fn name(&self) -> &str {
        if self.is_path() {
            self.text.rsplit(['\\', '/']).next().unwrap_or(&self.text)
        } else {
            self.text.split(',').next().unwrap_or(&self.text).trim()
        }
    }

    fn is_path(&self) -> bool {
        self.text.contains(['\\', '/'])
    }

    /// A `Version`, `Culture` or `PublicKeyToken` attribute of the display name.
    fn attribute(&self, key: &str) -> Option<&str> {
        if self.is_path() {
            return None;
        }
        self.text.split(',').skip(1).find_map(|part| {
            let (k, v) = part.split_once('=')?;
            k.trim().eq_ignore_ascii_case(key).then(|| v.trim())
        })
    }
}

/// A binding context declared by a `1` line.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Context {
    line: usize,
    id: i64,
    binder: String,
    scope: String,
}

/// A line the runtime writes.
#[derive(Debug, PartialEq, Eq)]
enum Line {
    Context(Context),
    Assembly(Assembly),
}

/// A value shortened for a problem message.
fn shown(value: &str) -> String {
    let mut text: String = value.chars().take(SHOWN_CHARS).collect();
    if text.len() < value.len() {
        text.push('…');
    }
    text
}

/// The quoted values of `"a","b"`; the runtime writes no quotes inside a value.
fn quoted(fields: &str) -> Option<Vec<&str>> {
    let inner = fields.strip_prefix('"')?.strip_suffix('"')?;
    Some(inner.split("\",\"").collect())
}

/// Read one line: `<type>,<quoted values>,<context>`.
fn parse_line(text: &str, line: usize) -> Result<Line, String> {
    let bad = || format!("Line {line} is not a usage log line: {}", shown(text));
    let (kind, rest) = text.split_once(',').ok_or_else(bad)?;
    let (fields, id) = rest.rsplit_once(',').ok_or_else(bad)?;
    let id: i64 = id
        .parse()
        .ok()
        .filter(|_| !id.starts_with('+'))
        .ok_or_else(bad)?;
    let values = quoted(fields).ok_or_else(bad)?;
    if values.iter().any(|v| v.contains('"')) {
        return Err(bad());
    }
    match (kind, values.as_slice()) {
        ("1", [binder, scope]) => Ok(Line::Context(Context {
            line,
            id,
            binder: (*binder).to_owned(),
            scope: (*scope).to_owned(),
        })),
        ("3", [name, image]) if !name.is_empty() => Ok(Line::Assembly(Assembly {
            line,
            text: (*name).to_owned(),
            native_image: Some((*image).to_owned()),
            context: id,
        })),
        ("2", [name]) if !name.is_empty() => Ok(Line::Assembly(Assembly {
            line,
            text: (*name).to_owned(),
            native_image: None,
            context: id,
        })),
        ("1" | "2" | "3", _) => Err(bad()),
        _ => Err(format!(
            "Line {line} has the unknown line type {}: {}",
            shown(kind),
            shown(text)
        )),
    }
}

// --- reading -------------------------------------------------------------------------------

/// What a log holds.
#[derive(Debug, Default)]
struct Log {
    contexts: Vec<Context>,
    assemblies: Vec<Assembly>,
    problems: Vec<String>,
}

impl Log {
    fn native_images(&self) -> impl Iterator<Item = &str> {
        self.assemblies
            .iter()
            .filter_map(|a| a.native_image.as_deref())
    }
}

/// The text of a file read as UTF-16, with invalid code units shown as U+FFFD.
fn utf16(bytes: &[u8], little: bool) -> (String, bool) {
    let units = bytes.as_chunks::<2>().0.iter().map(|&pair| {
        if little {
            u16::from_le_bytes(pair)
        } else {
            u16::from_be_bytes(pair)
        }
    });
    let mut invalid = bytes.len() % 2 == 1;
    let text = char::decode_utf16(units)
        .map(|c| {
            c.unwrap_or_else(|_| {
                invalid = true;
                char::REPLACEMENT_CHARACTER
            })
        })
        .collect();
    (text, invalid)
}

/// Whether text without a byte order mark is UTF-16LE: the runtime's first line starts with an
/// ASCII digit and a comma, which UTF-16LE writes as `d 00 , 00`.
fn looks_utf16le(bytes: &[u8]) -> bool {
    matches!(bytes, [d, 0, b',', 0, ..] if d.is_ascii_digit())
}

/// `1 line <one>` or `<n> lines <many>`.
fn lines_count(n: usize, one: &str, many: &str) -> String {
    if n == 1 {
        format!("1 line {one}")
    } else {
        format!("{} lines {many}", fmt_num(n))
    }
}

/// Read the lines of a log's bytes.
fn read_log(bytes: &[u8], owner: &Owner) -> Log {
    let mut log = Log::default();
    if bytes.is_empty() {
        log.problems.push("The file is empty".into());
        return log;
    }
    if bytes.iter().all(|b| *b == 0) {
        log.problems.push(format!(
            "The file holds only NUL bytes ({})",
            fmt_num(bytes.len())
        ));
        return log;
    }
    // The runtime writes UTF-8 without a byte order mark. A copy saved by another tool can be
    // UTF-16 or start with a mark.
    let (text, invalid_utf16) = if let Some(rest) = bytes.strip_prefix(b"\xFF\xFE") {
        log.problems.push(
            "The file is UTF-16LE text with a byte order mark (the runtime writes UTF-8): it was read as UTF-16LE"
                .into(),
        );
        let (text, invalid) = utf16(rest, true);
        (Some(text), invalid)
    } else if let Some(rest) = bytes.strip_prefix(b"\xFE\xFF") {
        log.problems.push(
            "The file is UTF-16BE text with a byte order mark (the runtime writes UTF-8): it was read as UTF-16BE"
                .into(),
        );
        let (text, invalid) = utf16(rest, false);
        (Some(text), invalid)
    } else if looks_utf16le(bytes) {
        log.problems.push(
            "The file is UTF-16LE text (the runtime writes UTF-8): it was read as UTF-16LE".into(),
        );
        let (text, invalid) = utf16(bytes, true);
        (Some(text), invalid)
    } else {
        (None, false)
    };
    if invalid_utf16 {
        log.problems
            .push("The UTF-16 text has invalid code units; they are shown as U+FFFD".into());
    }
    let mut bytes = text.as_ref().map_or(bytes, |t| t.as_bytes());
    if let Some(rest) = bytes.strip_prefix(b"\xEF\xBB\xBF") {
        log.problems.push(
            "The file starts with a UTF-8 byte order mark, which the runtime doesn't write".into(),
        );
        bytes = rest;
    }
    let padding = bytes.iter().rev().take_while(|b| **b == 0).count();
    if padding > 0 {
        log.problems.push(format!(
            "The file ends in {} NUL bytes, which were not read",
            fmt_num(padding)
        ));
        bytes = &bytes[..bytes.len() - padding];
    }

    let mut line_problems = Vec::new();
    let mut more = 0;
    let mut problem = |message| {
        if line_problems.len() < MAX_LINE_PROBLEMS {
            line_problems.push(message);
        } else {
            more += 1;
        }
    };
    let mut context_ids = BTreeSet::new();
    let mut not_utf8 = 0;
    let mut first_invalid = None;
    let mut lf_only = 0usize;
    let mut blank = 0usize;
    let mut lines = bytes.split(|b| *b == b'\n').peekable();
    let mut number = 0usize;
    while let Some(raw) = lines.next() {
        let last = lines.peek().is_none();
        if last && raw.is_empty() {
            break;
        }
        number += 1;
        if last {
            log.problems.push(format!(
                "The last line ({number}) has no line break: the file may be cut short"
            ));
        }
        let line = match raw.strip_suffix(b"\r") {
            Some(line) => line,
            None => {
                if !last {
                    lf_only += 1;
                }
                raw
            }
        };
        if line.is_empty() {
            blank += 1;
            continue;
        }
        let text = String::from_utf8_lossy(line);
        if std::str::from_utf8(line).is_err() {
            first_invalid.get_or_insert(number);
            not_utf8 += 1;
        }
        if line.contains(&0) {
            problem(format!("Line {number} contains NUL bytes"));
        }
        match parse_line(&text, number) {
            Ok(Line::Context(context)) => {
                context_ids.insert(context.id);
                log.contexts.push(context);
            }
            Ok(Line::Assembly(assembly)) => {
                if !context_ids.contains(&assembly.context) {
                    problem(format!(
                        "Line {number} refers to context {}, which no earlier line declares",
                        assembly.context
                    ));
                }
                log.assemblies.push(assembly);
            }
            Err(message) => problem(message),
        }
    }
    if lf_only > 0 {
        log.problems.push(format!(
            "{} without CR (the runtime writes CR LF)",
            lines_count(lf_only, "ends in LF", "end in LF")
        ));
    }
    if blank == 1 {
        log.problems.push("1 blank line was skipped".into());
    } else if blank > 1 {
        log.problems
            .push(format!("{} blank lines were skipped", fmt_num(blank)));
    }
    if let Some(first) = first_invalid {
        log.problems.push(format!(
            "{} not UTF-8 text (the first is line {first}); invalid bytes are shown as U+FFFD",
            lines_count(not_utf8, "is", "are")
        ));
    }
    log.problems.extend(line_problems);
    if more == 1 {
        log.problems.push("1 more line has a problem".into());
    } else if more > 1 {
        log.problems
            .push(format!("{} more lines have problems", fmt_num(more)));
    }
    let expected = architecture(&owner.runtime);
    if !expected.is_empty() {
        let mut others: Vec<&str> = log
            .native_images()
            .filter_map(image_architecture)
            .filter(|a| *a != expected)
            .collect();
        others.sort_unstable();
        others.dedup();
        if !others.is_empty() {
            log.problems.push(format!(
                "Native image paths name {} images, but {} is the {expected} runtime's folder",
                others.join(" and "),
                owner.runtime
            ));
        }
    }
    log
}

/// Read one file: at most [`MAX_FILE`] bytes. A read error keeps what was read before it.
fn read_source(source: &Source) -> (Log, Option<String>) {
    let mut bytes = Vec::new();
    let error = match File::open(&source.path) {
        Ok(file) => {
            let mut reader = file.take(MAX_FILE + 1);
            let mut chunk = [0u8; 64 * 1024];
            let mut error = None;
            loop {
                match reader.read(&mut chunk) {
                    Ok(0) => break,
                    Ok(n) => bytes.extend_from_slice(&chunk[..n]),
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                    Err(e) => {
                        error = Some(if bytes.is_empty() {
                            format!("Could not read the file: {e}")
                        } else {
                            format!(
                                "Could not read the file after {} bytes: {e}",
                                fmt_num(bytes.len())
                            )
                        });
                        break;
                    }
                }
            }
            error
        }
        Err(e) => Some(format!("Could not read the file: {e}")),
    };
    let cut = bytes.len() as u64 > MAX_FILE;
    if cut {
        bytes.truncate(MAX_FILE as usize);
    }
    let mut log = if error.is_some() && bytes.is_empty() {
        Log::default()
    } else {
        read_log(&bytes, &source.owner)
    };
    if cut {
        log.problems.insert(
            0,
            format!(
                "The file is larger than {} MiB: only the first {} MiB was read",
                MAX_FILE >> 20,
                MAX_FILE >> 20
            ),
        );
    }
    if let Some(error) = &error {
        log.problems.insert(0, error.clone());
    }
    if source.path.to_str().is_none() {
        log.problems.push(
            "The source path contains non-Unicode bytes; its displayed spelling uses U+FFFD".into(),
        );
    }
    (log, error)
}

/// Run the command; returns the exit status.
pub fn run(opts: &ClrUsageLogsOptions) -> i32 {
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
                        "No CLR usage logs (.log files in Microsoft\\CLR_v4.0, CLR_v4.0_32 or CLR_v4.0_ARM64\\UsageLogs) were found in {}",
                        d.display()
                    ),
                );
                return 1;
            }
            found
        }
        (None, None) => unreachable!("clap requires -f or -d"),
    };
    let output =
        match crate::registry::sink(opts.output.as_ref(), opts.clobber, data_on_stdout, || {
            sources.iter().map(|source| source.path.clone()).collect()
        }) {
            Ok(output) => output,
            Err(msg) => {
                report_error(None, &msg);
                return 1;
            }
        };
    let mut records = match output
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
        p_label(no_color, "CLR usage logs: ", &fmt_num(sources.len()));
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
        let (log, error) = read_source(source);
        stats.count(source, &log, error.is_some());
        if let Some(why) = error {
            printed += 1;
            if printed <= MAX_PRINTED_ERRORS {
                report_error(bar.as_ref(), &format!("{}: {why}", source.shown));
            }
        }
        if let Some(out) = records.as_mut()
            && let Err(e) = out.write(source, &log)
        {
            // The output is gone (a full disk, a closed pipe): reading on cannot save anything.
            if let Some(b) = &bar {
                b.abandon();
            }
            report_error(None, &format!("Could not write the records: {e}"));
            return 1;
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
    i32::from(stats.logs == 0)
}

// --- output ---------------------------------------------------------------------------------

const CSV_HEADER: [&str; 14] = [
    "ExecutableName",
    "User",
    "UserSource",
    "Package",
    "Architecture",
    "RuntimeFolder",
    "AssemblyCount",
    "NativeImageCount",
    "AssemblyNames",
    "Assemblies",
    "NativeImages",
    "Contexts",
    "SourceFile",
    "Problems",
];

/// `UserSource`: where the user comes from.
fn user_source(owner: &Owner) -> &'static str {
    if owner.user.is_empty() {
        ""
    } else {
        "ProfilePath"
    }
}

fn context_text(context: &Context) -> String {
    format!("{}: {}, {}", context.id, context.binder, context.scope)
}

fn csv_row(source: &Source, log: &Log) -> Vec<String> {
    let owner = &source.owner;
    vec![
        source.program.clone(),
        owner.user.clone(),
        user_source(owner).to_owned(),
        owner.package.clone(),
        architecture(&owner.runtime).to_owned(),
        owner.runtime.clone(),
        log.assemblies.len().to_string(),
        log.native_images().count().to_string(),
        log.assemblies
            .iter()
            .map(Assembly::name)
            .collect::<Vec<_>>()
            .join("; "),
        log.assemblies
            .iter()
            .map(|a| a.text.as_str())
            .collect::<Vec<_>>()
            .join("; "),
        log.native_images().collect::<Vec<_>>().join("; "),
        log.contexts
            .iter()
            .map(context_text)
            .collect::<Vec<_>>()
            .join("; "),
        source.shown.clone(),
        log.problems.join("; "),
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

fn json_record(source: &Source, log: &Log) -> Json {
    let owner = &source.owner;
    let mut record = Map::new();
    record.insert("ExecutableName".into(), json!(source.program));
    record.insert("User".into(), text(&owner.user));
    record.insert("UserSource".into(), text(user_source(owner)));
    record.insert("Package".into(), text(&owner.package));
    record.insert("Architecture".into(), text(architecture(&owner.runtime)));
    record.insert("RuntimeFolder".into(), text(&owner.runtime));
    record.insert("AssemblyCount".into(), json!(log.assemblies.len()));
    record.insert(
        "NativeImageCount".into(),
        json!(log.native_images().count()),
    );
    record.insert(
        "AssemblyNames".into(),
        json!(
            log.assemblies
                .iter()
                .map(Assembly::name)
                .collect::<Vec<_>>()
        ),
    );
    let assemblies: Vec<Json> = log
        .assemblies
        .iter()
        .map(|a| {
            json!({
                "Line": a.line,
                "Assembly": a.text,
                "Name": a.name(),
                "Version": a.attribute("Version"),
                "Culture": a.attribute("Culture"),
                "PublicKeyToken": a.attribute("PublicKeyToken"),
                "NativeImage": a.native_image,
                "Context": a.context,
            })
        })
        .collect();
    record.insert("Assemblies".into(), Json::Array(assemblies));
    record.insert(
        "NativeImages".into(),
        json!(log.native_images().collect::<Vec<_>>()),
    );
    let contexts: Vec<Json> = log
        .contexts
        .iter()
        .map(|c| json!({"Line": c.line, "ID": c.id, "Binder": c.binder, "Scope": c.scope}))
        .collect();
    record.insert("Contexts".into(), Json::Array(contexts));
    record.insert("SourceFile".into(), json!(source.shown));
    record.insert("Problems".into(), json!(log.problems));
    Json::Object(record)
}

/// Where the records go, one at a time.
enum Records {
    Csv(Box<csv::Writer<Box<dyn Write>>>),
    /// Pretty JSON objects when `true`, else one object per line.
    Json(Box<dyn Write>, bool),
}

impl Records {
    fn new(out: Box<dyn Write>, output_type: ClrUsageLogsOutputType) -> io::Result<Self> {
        Ok(match output_type {
            ClrUsageLogsOutputType::Csv => {
                let mut csv = csv::Writer::from_writer(out);
                csv.write_record(crate::output_schema::labels(CSV_HEADER)?)?;
                Records::Csv(Box::new(csv))
            }
            ClrUsageLogsOutputType::Json => Records::Json(out, true),
            ClrUsageLogsOutputType::Jsonl => Records::Json(out, false),
        })
    }

    fn write(&mut self, source: &Source, log: &Log) -> io::Result<()> {
        match self {
            Records::Csv(csv) => csv.write_record(csv_row(source, log))?,
            Records::Json(out, pretty) => {
                crate::output_schema::write_json(&mut *out, &json_record(source, log), *pretty)?;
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
    logs: usize,
    unreadable: usize,
    with_problems: usize,
    without_assemblies: usize,
    assemblies: usize,
    native_images: usize,
    users: Counter,
    runtimes: Counter,
    programs: Counter,
}

impl Stats {
    fn count(&mut self, source: &Source, log: &Log, unreadable: bool) {
        if unreadable {
            self.unreadable += 1;
            // Still emit the diagnostic row, but do not count a failed read as a
            // parsed log (or as evidence of a program with no assemblies).
            if log.contexts.is_empty() && log.assemblies.is_empty() {
                return;
            }
        }
        self.logs += 1;
        if !log.problems.is_empty() {
            self.with_problems += 1;
        }
        if log.assemblies.is_empty() {
            self.without_assemblies += 1;
        }
        self.assemblies += log.assemblies.len();
        self.native_images += log.native_images().count();
        let owner = &source.owner;
        self.users.add(if owner.user.is_empty() {
            "(unknown)"
        } else {
            &owner.user
        });
        self.runtimes.add(if owner.runtime.is_empty() {
            "(other folder)"
        } else {
            &owner.runtime
        });
        self.programs.add(&source.program);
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
    p_label(no_color, "Usage logs parsed: ", &fmt_num(stats.logs));
    if stats.unreadable > 0 {
        p_label(no_color, "Could not read: ", &fmt_num(stats.unreadable));
    }
    p_label(
        no_color,
        "Assembly lines: ",
        &format!(
            "{} ({} from native images)",
            fmt_num(stats.assemblies),
            fmt_num(stats.native_images)
        ),
    );
    if stats.without_assemblies > 0 {
        p_label(
            no_color,
            "Logs without assembly lines: ",
            &fmt_num(stats.without_assemblies),
        );
    }
    if !stats.runtimes.is_empty() {
        p_label(no_color, "Runtime folders: ", &stats.runtimes.inline());
    }
    if stats.with_problems > 0 {
        p_label(
            no_color,
            "Logs with problems (see Problems): ",
            &fmt_num(stats.with_problems),
        );
    }
    p(
        None,
        "The logs hold no times. A log's $MFT times show when its first run was logged and when a later run rewrote it.",
        true,
    );
    print_list("Users:", &stats.users, no_color);
    print_list("Programs:", &stats.programs, no_color);
    p(None, "", true);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(path: &str) -> Vec<String> {
        parts(Path::new(path))
    }

    fn owner(path: &str) -> Owner {
        owner_of(&names(path))
    }

    #[test]
    fn logs_are_selected_in_usage_log_folders_of_runtime_folders() {
        for path in [
            "C/Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/tool.exe.log",
            "C/Users/analyst/AppData/Local/Microsoft/CLR_v4.0_32/UsageLogs/tool.exe.log",
            "C/Users/analyst/AppData/Local/Microsoft/clr_v4.0_arm64/usagelogs/TOOL.EXE.LOG",
            "C/Windows/System32/config/systemprofile/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/a.log",
            "D/ulog/Microsoft/CLR_v4.0/UsageLogs/tool.exe.log",
        ] {
            assert!(is_log_path(Path::new(path)), "{path}");
        }
        for path in [
            "C/Users/analyst/AppData/Local/Microsoft/CLR_v4.0/ngen.log",
            "C/Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/.log",
            "C/Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/tool.exe.txt",
            "C/Users/analyst/AppData/Local/Microsoft/UsageLogs/tool.exe.log",
            "C/Users/analyst/AppData/Local/Microsoft/CLR_v4.0/Logs/tool.exe.log",
            "UsageLogs/tool.exe.log",
            "tool.exe.log",
        ] {
            assert!(!is_log_path(Path::new(path)), "{path}");
        }
    }

    #[test]
    fn the_user_comes_from_the_profile_folder() {
        let o = owner("C/Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/tool.exe.log");
        assert_eq!(
            (o.user.as_str(), o.package.as_str(), o.runtime.as_str()),
            ("analyst", "", "CLR_v4.0")
        );
        for (path, user) in [
            (
                "C/Windows/System32/config/systemprofile/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/a.exe.log",
                "SYSTEM",
            ),
            (
                "C/Windows/SysWOW64/config/systemprofile/AppData/Local/Microsoft/CLR_v4.0_32/UsageLogs/a.exe.log",
                "SYSTEM (SysWOW64)",
            ),
            (
                "C/Windows/ServiceProfiles/LocalService/AppData/Local/Microsoft/CLR_v4.0_ARM64/UsageLogs/a.exe.log",
                "LocalService",
            ),
            (
                "C/Windows/ServiceProfiles/NetworkService/AppData/Local/Microsoft/CLR_v4.0_32/UsageLogs/a.exe.log",
                "NetworkService",
            ),
            // Backslashes, as a path from a Windows collection is written.
            (
                r"E:\case\C\Users\analyst\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\a.exe.log",
                "analyst",
            ),
            // Evidence stored in the examiner's profile: only the folders right above count.
            (
                "home/examiner/Users/x/AppData/Local/Temp/C/Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/a.exe.log",
                "analyst",
            ),
        ] {
            assert_eq!(owner(path).user, user, "{path}");
        }
        let packaged = owner(
            "C/Users/analyst/AppData/Local/Packages/Example.Ledger_1a2b3c4d5e6f7/AC/Microsoft/CLR_v4.0/UsageLogs/Ledger.exe.log",
        );
        assert_eq!(packaged.user, "analyst");
        assert_eq!(packaged.package, "Example.Ledger_1a2b3c4d5e6f7");
        // A folder the runtime was pointed at, and a collector's flat folder: no user.
        for path in [
            "C/Temp/ulog/Microsoft/CLR_v4.0/UsageLogs/a.exe.log",
            "C/case/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/a.exe.log",
            "C/Users/analyst/AppData/Roaming/Microsoft/CLR_v4.0/UsageLogs/a.exe.log",
            "UsageLogs/a.exe.log",
            "a.exe.log",
        ] {
            assert_eq!(owner(path).user, "", "{path}");
        }
        assert_eq!(
            owner("C/Temp/ulog/Microsoft/CLR_v4.0/UsageLogs/a.exe.log").runtime,
            "CLR_v4.0"
        );
        assert_eq!(owner("x/UsageLogs/a.exe.log").runtime, "");
    }

    #[test]
    fn runtime_folders_name_the_architecture() {
        assert_eq!(architecture("CLR_v4.0"), "x64");
        assert_eq!(architecture("clr_v4.0_32"), "x86");
        assert_eq!(architecture("CLR_v4.0_ARM64"), "ARM64");
        assert_eq!(architecture("CLR_v2.0"), "x64");
        for other in ["CLR_v4.0_IA64", "CLR_", "CLR_vX", "CLR_Security_Config", ""] {
            assert_eq!(architecture(other), "", "{other}");
        }
        assert_eq!(
            image_architecture(
                r"C:\WINDOWS\assembly\NativeImages_v4.0.30319_64\System\x\System.ni.dll"
            ),
            Some("x64")
        );
        assert_eq!(
            image_architecture(
                r"C:\WINDOWS\assembly\NativeImages_v4.0.30319_32\System\x\System.ni.dll"
            ),
            Some("x86")
        );
        assert_eq!(
            image_architecture(r"C:\WINDOWS\assembly\NativeImages_v4.0.30319_ARM64\a\b.ni.dll"),
            Some("ARM64")
        );
        assert_eq!(image_architecture(r"C:\Other\b.ni.dll"), None);
    }

    #[test]
    fn lines_are_read_by_their_type() {
        assert_eq!(
            parse_line(r#"1,"fusion","GAC",0"#, 1),
            Ok(Line::Context(Context {
                line: 1,
                id: 0,
                binder: "fusion".into(),
                scope: "GAC".into()
            }))
        );
        let Ok(Line::Assembly(native)) = parse_line(
            r#"3,"System, Version=4.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089","C:\WINDOWS\assembly\NativeImages_v4.0.30319_64\System\d97\System.ni.dll",0"#,
            3,
        ) else {
            panic!("not an assembly line");
        };
        assert_eq!(native.name(), "System");
        assert_eq!(native.attribute("Version"), Some("4.0.0.0"));
        assert_eq!(native.attribute("Culture"), Some("neutral"));
        assert_eq!(native.attribute("PublicKeyToken"), Some("b77a5c561934e089"));
        assert_eq!(
            native.native_image.as_deref(),
            Some(r"C:\WINDOWS\assembly\NativeImages_v4.0.30319_64\System\d97\System.ni.dll")
        );
        let Ok(Line::Assembly(winmd)) = parse_line(
            r#"2,"C:\WINDOWS\system32\WinMetadata\Windows.Data.winmd",1"#,
            3,
        ) else {
            panic!("not an assembly line");
        };
        assert_eq!(winmd.name(), "Windows.Data.winmd");
        assert_eq!(winmd.attribute("Version"), None);
        assert_eq!((winmd.native_image, winmd.context), (None, 1));
        for bad in [
            "",
            "1",
            "1,fusion,GAC,0",
            r#"1,"fusion","GAC",x"#,
            r#"1,"fusion","GAC",+0"#,
            r#"1,"fusion",0"#,
            r#"2,"a","b",0"#,
            r#"2,"",0"#,
            r#"3,"a",0"#,
            r#"3,"a"b","c",0"#,
            r#"2,"a,0"#,
        ] {
            assert!(
                matches!(parse_line(bad, 7), Err(ref e) if e.starts_with("Line 7 is not")),
                "{bad}"
            );
        }
        assert_eq!(
            parse_line(r#"9,"x",0"#, 2),
            Err(r#"Line 2 has the unknown line type 9: 9,"x",0"#.into())
        );
    }

    fn log(bytes: &[u8]) -> Log {
        read_log(
            bytes,
            &Owner {
                runtime: "CLR_v4.0".into(),
                ..Owner::default()
            },
        )
    }

    const GOOD: &[u8] = b"1,\"fusion\",\"GAC\",0\r\n1,\"WinRT\",\"NotApp\",1\r\n3,\"System, Version=4.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089\",\"C:\\WINDOWS\\assembly\\NativeImages_v4.0.30319_64\\System\\d9\\System.ni.dll\",0\r\n2,\"C:\\WINDOWS\\system32\\WinMetadata\\Windows.Data.winmd\",1\r\n";

    #[test]
    fn a_good_log_has_no_problems() {
        let l = log(GOOD);
        assert_eq!(l.problems, Vec::<String>::new());
        assert_eq!(l.contexts.len(), 2);
        assert_eq!(l.assemblies.len(), 2);
        assert_eq!(l.native_images().count(), 1);
    }

    #[test]
    fn damaged_logs_keep_what_can_be_read() {
        assert_eq!(log(b"").problems, ["The file is empty"]);
        assert_eq!(
            log(&[0; 16]).problems,
            ["The file holds only NUL bytes (16)"]
        );
        // Cut in the middle of a line.
        let cut = log(&GOOD[..GOOD.len() - 20]);
        assert_eq!(cut.assemblies.len(), 1);
        assert_eq!(cut.problems.len(), 2, "{:?}", cut.problems);
        assert!(cut.problems[0].starts_with("The last line (4) has no line break"));
        assert!(cut.problems[1].starts_with("Line 4 is not a usage log line"));
        // UTF-16LE, with and without a byte order mark, and UTF-8 with one.
        let wide: Vec<u8> = std::str::from_utf8(GOOD)
            .unwrap()
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        for bytes in [[&b"\xFF\xFE"[..], &wide].concat(), wide.clone()] {
            let l = log(&bytes);
            assert_eq!(l.assemblies.len(), 2);
            assert_eq!(l.problems.len(), 1, "{:?}", l.problems);
            assert!(l.problems[0].starts_with("The file is UTF-16LE text"));
        }
        let big: Vec<u8> = std::str::from_utf8(GOOD)
            .unwrap()
            .encode_utf16()
            .flat_map(u16::to_be_bytes)
            .collect();
        let l = log(&[&b"\xFE\xFF"[..], &big].concat());
        assert_eq!((l.assemblies.len(), l.problems.len()), (2, 1));
        let l = log(&[&b"\xEF\xBB\xBF"[..], GOOD].concat());
        assert_eq!(l.assemblies.len(), 2);
        assert_eq!(
            l.problems,
            ["The file starts with a UTF-8 byte order mark, which the runtime doesn't write"]
        );
        // LF line breaks, NUL padding, a blank line and bytes that are not UTF-8.
        let lf = String::from_utf8(GOOD.to_vec())
            .unwrap()
            .replace("\r\n", "\n");
        let l = log(format!("{lf}\n").as_bytes());
        assert_eq!(l.assemblies.len(), 2);
        assert_eq!(
            l.problems,
            [
                "5 lines end in LF without CR (the runtime writes CR LF)",
                "1 blank line was skipped"
            ]
        );
        let l = log(&[GOOD, &[0; 100]].concat());
        assert_eq!(
            l.problems,
            ["The file ends in 100 NUL bytes, which were not read"]
        );
        let l = log(b"1,\"fusion\",\"GAC\",0\r\n2,\"Bad\xFFName, Version=1.0.0.0\",0\r\n");
        assert_eq!(l.assemblies[0].name(), "Bad\u{FFFD}Name");
        assert_eq!(
            l.problems,
            ["1 line is not UTF-8 text (the first is line 2); invalid bytes are shown as U+FFFD"]
        );
    }

    #[test]
    fn contexts_and_architectures_are_checked() {
        let l = log(b"2,\"A, Version=1.0.0.0\",0\r\n1,\"fusion\",\"GAC\",0\r\n2,\"B\",5\r\n");
        assert_eq!(
            l.problems,
            [
                "Line 1 refers to context 0, which no earlier line declares",
                "Line 3 refers to context 5, which no earlier line declares"
            ]
        );
        let l = log(b"1,\"fusion\",\"GAC\",0\r\n3,\"A\",\"C:\\WINDOWS\\assembly\\NativeImages_v4.0.30319_32\\A\\1\\A.ni.dll\",0\r\n");
        assert_eq!(
            l.problems,
            ["Native image paths name x86 images, but CLR_v4.0 is the x64 runtime's folder"]
        );
    }

    #[test]
    fn line_problems_are_bounded() {
        let mut bytes = b"1,\"fusion\",\"GAC\",0\r\n".to_vec();
        for _ in 0..30 {
            bytes.extend_from_slice(b"junk\r\n");
        }
        let l = log(&bytes);
        assert_eq!(l.problems.len(), MAX_LINE_PROBLEMS + 1);
        assert_eq!(l.problems.last().unwrap(), "10 more lines have problems");
    }

    #[test]
    fn json_keys_survive_the_normalizer() {
        let source = Source {
            path: PathBuf::from("a.exe.log"),
            shown: "a.exe.log".into(),
            owner: Owner::default(),
            program: "a.exe".into(),
        };
        let record = json_record(&source, &log(GOOD));
        let mut out = Vec::new();
        crate::output_schema::write_json(&mut out, &record, false).unwrap();
        let written: Json = serde_json::from_slice(&out).unwrap();
        assert_eq!(written, record);
        let keys: Vec<&str> = record
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        let mut header = CSV_HEADER.to_vec();
        header.sort_unstable();
        let mut sorted = keys.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, header);
    }
}
