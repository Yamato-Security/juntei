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

//! `parse-ese ntds`: the accounts, computers and groups of a domain controller's database.
//!
//! One record per security principal (user, computer, group, managed service account, trust
//! account, foreign security principal), deleted ones still in the database included, with the
//! attributes of [`principals::ATTRIBUTES`] and the principal's direct group memberships from
//! `link_table`. A dirty database is read with its transaction logs replayed in memory
//! ([`crate::ese_replay`]). Secrets are never read: see [`db::SECRET_ATTRIBUTES`].

pub mod db;
pub mod principals;
pub mod records;

use crate::cli::{NtdsOptions, NtdsOutputType};
use crate::color::JunteiColor;
use crate::ese_replay;
use crate::progress;
use crate::util::{self, error_msg, fmt_num, p, p_label};
use indicatif::ProgressBar;
use principals::{Kind, NotRead};
use records::{Memberships, Record};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

/// The largest database read.
const MAX_FILE_SIZE: u64 = 64 * 1024 * 1024 * 1024;
const MAX_PRINTED_ERRORS: usize = 10;
const ESE_SIGNATURE: [u8; 4] = [0xEF, 0xCD, 0xAB, 0x89];

/// A domain controller's database.
pub fn is_database_name(name: &str) -> bool {
    name.eq_ignore_ascii_case("ntds.dit")
}

/// An AD LDS (ADAM) instance's database, which `-d` finds to say it isn't read.
fn is_lds_name(name: &str) -> bool {
    name.eq_ignore_ascii_case("adamntds.dit")
}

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

/// Why a database gave no records.
enum Skip {
    /// An AD LDS instance's database.
    AdLds,
    /// Not an Active Directory database (why).
    NotNtds(String),
    Unreadable(String),
    /// The output could not be written: reading on cannot save anything.
    Output(String),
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
    crate::image_files::materialize(path).map_err(|e| Skip::Unreadable(e.to_string()))?;
    let file = File::open(path).map_err(|e| Skip::Unreadable(e.to_string()))?;
    let size = file
        .metadata()
        .map_err(|e| Skip::Unreadable(e.to_string()))?
        .len();
    if size == 0 {
        return Err(Skip::NotNtds("the file is empty".into()));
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
        Err(_) => read_bounded(file, MAX_FILE_SIZE).map(Mapped::Read),
    }
}

fn read_bounded(reader: impl Read, limit: u64) -> Result<Vec<u8>, Skip> {
    let mut bytes = Vec::new();
    reader
        .take(limit.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|e| Skip::Unreadable(e.to_string()))?;
    if bytes.len() as u64 > limit {
        return Err(Skip::Unreadable(
            "the file grew beyond the size limit while being read".into(),
        ));
    }
    Ok(bytes)
}

/// What reading one database gave, besides its records.
#[derive(Default)]
struct Parsed {
    dirty: bool,
    replay: Option<ese_replay::Replay>,
    logs_named_by: Option<String>,
    dc: Option<String>,
    domains: Vec<String>,
    memberships: (usize, usize, usize),
    problems: Vec<String>,
}

#[derive(Default)]
struct Stats {
    databases: usize,
    dirty: usize,
    replays: ese_replay::Counts,
    ad_lds: usize,
    not_ntds: usize,
    unreadable: usize,
    records: usize,
    deleted: usize,
    partial: usize,
    kinds: BTreeMap<Kind, usize>,
    active_links: usize,
    removed_links: usize,
    deactivated_links: usize,
    domain_controllers: Vec<String>,
    domains: Vec<String>,
    problems: usize,
}

impl Stats {
    fn count(&mut self, record: &Record, kind: Kind) {
        self.records += 1;
        *self.kinds.entry(kind).or_default() += 1;
        if record.deleted {
            self.deleted += 1;
        }
        if record.partial_replica {
            self.partial += 1;
        }
    }
}

/// The CSV or JSON writer.
enum Writer {
    Csv(Box<csv::Writer<Box<dyn Write>>>),
    /// Pretty JSON objects when `true`, else one object per line.
    Json(Box<dyn Write>, bool),
}

impl Writer {
    fn new(out: Box<dyn Write>, output_type: NtdsOutputType) -> io::Result<Self> {
        Ok(match output_type {
            NtdsOutputType::Csv => {
                let mut csv = csv::Writer::from_writer(out);
                csv.write_record(crate::output_schema::labels(
                    records::HEADER.iter().copied(),
                )?)?;
                Writer::Csv(Box::new(csv))
            }
            NtdsOutputType::Json => Writer::Json(out, true),
            NtdsOutputType::Jsonl => Writer::Json(out, false),
        })
    }

    fn write(&mut self, record: &Record) -> io::Result<()> {
        match self {
            Writer::Csv(csv) => csv.write_record(record.cells()).map_err(io::Error::other),
            Writer::Json(out, pretty) => {
                crate::output_schema::write_json(&mut *out, &record.json(), *pretty)?;
                out.write_all(b"\n")
            }
        }
    }

    fn finish(self) -> io::Result<()> {
        match self {
            Writer::Csv(mut csv) => csv.flush(),
            Writer::Json(mut out, _) => out.flush(),
        }
    }
}

/// Read one database and write its records, starting the output with the first one.
fn parse(
    source: &Source,
    replay: bool,
    output: &mut Option<Writer>,
    start: &mut dyn FnMut() -> Result<Option<Writer>, String>,
    started: &mut bool,
    stats: &mut Stats,
) -> Result<Parsed, Skip> {
    let mapped = open(&source.path)?;
    let data = mapped.bytes();
    if data.len() < 8 || data[4..8] != ESE_SIGNATURE {
        return Err(Skip::NotNtds(
            "not an ESE database (no ESE signature at offset 4)".into(),
        ));
    }
    let opened =
        ese_replay::open(data, &source.path, replay).map_err(|e| Skip::NotNtds(e.to_string()))?;
    let db = opened.db;
    let mut parsed = Parsed {
        dirty: db.dirty(),
        replay: Some(opened.replay),
        logs_named_by: opened.logs_named_by,
        ..Parsed::default()
    };
    let dir = match principals::read(&db) {
        Ok(dir) => dir,
        Err(NotRead::AdLds) => return Err(Skip::AdLds),
        Err(NotRead::Other(why)) => return Err(Skip::NotNtds(why)),
    };
    let memberships = Memberships::new(&dir);
    parsed.memberships = (
        memberships.active,
        memberships.removed,
        memberships.deactivated,
    );
    if memberships.dangling > 0 {
        parsed.problems.push(format!(
            "{} group membership values refer to objects that are not in the database",
            fmt_num(memberships.dangling)
        ));
    }
    parsed.dc = dir.dc.clone();
    parsed.domains = dir
        .domains
        .iter()
        .map(|d| {
            if d.partial {
                format!("{} (partial replica)", d.dns_name)
            } else {
                d.dns_name.clone()
            }
        })
        .collect();
    parsed.problems.extend(dir.problems.iter().cloned());
    for (principal, record) in
        dir.principals
            .iter()
            .zip(records::records(&dir, &memberships, &source.shown))
    {
        if !*started {
            *started = true;
            *output = start().map_err(Skip::Output)?;
        }
        stats.count(&record, principal.kind.unwrap_or(Kind::User));
        if let Some(out) = output.as_mut() {
            out.write(&record)
                .map_err(|e| Skip::Output(format!("Could not write the records: {e}")))?;
        }
    }
    Ok(parsed)
}

/// Run the command; returns the exit status.
pub fn run(opts: &NtdsOptions) -> i32 {
    let no_color = opts.common.no_color;
    let data_on_stdout = opts.data_on_stdout();
    let report_error = |bar: Option<&ProgressBar>, msg: &str| {
        if data_on_stdout {
            eprintln!("{msg}");
        } else {
            progress::suspended(bar, || error_msg(no_color, msg));
        }
    };
    let note = |bar: Option<&ProgressBar>, msg: &str| {
        if data_on_stdout {
            eprintln!("{msg}");
        } else {
            progress::suspended(bar, || p(None, msg, true));
        }
    };

    // --- inputs ---------------------------------------------------------------------------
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
            let found: Vec<Source> =
                util::find_files(d, |name| is_database_name(name) || is_lds_name(name))
                    .into_iter()
                    .map(|path| Source::under(d, path))
                    .collect();
            if found.is_empty() {
                report_error(
                    None,
                    &format!(
                        "No Active Directory databases (ntds.dit) were found in {}",
                        d.display()
                    ),
                );
                return 1;
            }
            found
        }
        (None, None) => unreachable!("clap requires -f or -d"),
    };
    let reads = || {
        sources
            .iter()
            .flat_map(|s| std::iter::once(s.path.clone()).chain(ese_replay::log_files(&s.path)))
            .collect()
    };
    let mut start_output = || {
        crate::registry::sink(opts.output.as_ref(), opts.clobber, data_on_stdout, reads)?
            .map(|sink| Writer::new(sink, opts.output_type()))
            .transpose()
            .map_err(|e| format!("Could not write the records: {e}"))
    };
    if !data_on_stdout {
        let total: u64 = sources
            .iter()
            .map(|s| s.path.metadata().map_or(0, |m| m.len()))
            .sum();
        p_label(
            no_color,
            "Active Directory databases: ",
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
    let mut output = None;
    let mut started = false;
    let mut printed = 0usize;
    let report = |bar: Option<&ProgressBar>, printed: &mut usize, message: &str| {
        *printed += 1;
        if *printed <= MAX_PRINTED_ERRORS {
            report_error(bar, message);
        }
    };
    for source in &sources {
        let shown = &source.shown;
        if let Some(b) = &bar {
            b.set_message(progress::message(&source.path));
        }
        let outcome = parse(
            source,
            !opts.no_log_replay,
            &mut output,
            &mut start_output,
            &mut started,
            &mut stats,
        );
        match outcome {
            Ok(parsed) => {
                stats.databases += 1;
                if let Some(replay) = &parsed.replay {
                    if let Some(text) = replay.note(shown) {
                        note(bar.as_ref(), &text);
                    }
                    replay.emit(shown);
                    stats.replays.add(replay);
                }
                if let Some(named_by) = &parsed.logs_named_by {
                    note(
                        bar.as_ref(),
                        &format!("{shown}: transaction log folder named by {named_by}"),
                    );
                }
                if parsed.dirty {
                    stats.dirty += 1;
                }
                let (active, removed, deactivated) = parsed.memberships;
                stats.active_links += active;
                stats.removed_links += removed;
                stats.deactivated_links += deactivated;
                if let Some(dc) = parsed.dc {
                    stats.domain_controllers.push(dc);
                }
                for d in parsed.domains {
                    if !stats.domains.contains(&d) {
                        stats.domains.push(d);
                    }
                }
                stats.problems += parsed.problems.len();
                for problem in &parsed.problems {
                    report(bar.as_ref(), &mut printed, &format!("{shown}: {problem}"));
                }
            }
            Err(Skip::AdLds) => {
                stats.ad_lds += 1;
                report(
                    bar.as_ref(),
                    &mut printed,
                    &format!(
                        "Not read: {shown}: an AD LDS (ADAM) instance database, not a domain controller's; parse-ese ntds reads Active Directory Domain Services databases only"
                    ),
                );
            }
            Err(Skip::NotNtds(why)) => {
                stats.not_ntds += 1;
                report(
                    bar.as_ref(),
                    &mut printed,
                    &format!("Not read as an Active Directory database: {shown}: {why}"),
                );
            }
            Err(Skip::Unreadable(why)) => {
                stats.unreadable += 1;
                report(
                    bar.as_ref(),
                    &mut printed,
                    &format!("Could not read {shown}: {why}"),
                );
            }
            Err(Skip::Output(why)) => {
                if let Some(b) = &bar {
                    b.abandon();
                }
                report_error(None, &why);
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
                "{} more messages were not printed",
                fmt_num(printed - MAX_PRINTED_ERRORS)
            ),
        );
    }
    if let Some(b) = &bar {
        b.finish_with_message(progress::finished_message(no_color));
    }
    if let Some(output) = output
        && let Err(e) = output.finish()
    {
        report_error(None, &format!("Could not write the records: {e}"));
        return 1;
    }
    if stats.records == 0 {
        report_error(None, "No Active Directory accounts were found");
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

fn print_summary(stats: &Stats, no_color: bool) {
    p(None, "", true);
    p_label(no_color, "Databases read: ", &fmt_num(stats.databases));
    if stats.dirty > 0 {
        p_label(no_color, "Not cleanly shut down: ", &fmt_num(stats.dirty));
    }
    stats.replays.print(no_color);
    if stats.ad_lds > 0 {
        p_label(
            no_color,
            "AD LDS instance databases (not read): ",
            &fmt_num(stats.ad_lds),
        );
    }
    if stats.not_ntds > 0 {
        p_label(
            no_color,
            "Not Active Directory databases: ",
            &fmt_num(stats.not_ntds),
        );
    }
    if stats.unreadable > 0 {
        p_label(no_color, "Unreadable: ", &fmt_num(stats.unreadable));
    }
    if !stats.domain_controllers.is_empty() {
        p_label(
            no_color,
            "Domain controllers: ",
            &stats.domain_controllers.join(", "),
        );
    }
    if !stats.domains.is_empty() {
        p_label(no_color, "Domains: ", &stats.domains.join(", "));
    }
    let kinds = stats
        .kinds
        .iter()
        .map(|(kind, n)| kind.count(*n))
        .collect::<Vec<_>>()
        .join(", ");
    let mut principals = fmt_num(stats.records);
    if !kinds.is_empty() {
        principals = format!("{principals} ({kinds})");
    }
    p_label(no_color, "Security principals: ", &principals);
    p_label(no_color, "Deleted: ", &fmt_num(stats.deleted));
    if stats.partial > 0 {
        p_label(
            no_color,
            "From global catalog partial replicas: ",
            &fmt_num(stats.partial),
        );
    }
    let mut links = format!("{} in effect", fmt_num(stats.active_links));
    if stats.removed_links > 0 {
        links = format!("{links}, {} removed", fmt_num(stats.removed_links));
    }
    if stats.deactivated_links > 0 {
        links = format!("{links}, {} deactivated", fmt_num(stats.deactivated_links));
    }
    p_label(no_color, "Group memberships: ", &links);
    p_label(no_color, "Problems: ", &fmt_num(stats.problems));
}
