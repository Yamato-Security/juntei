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

//! `parse-ntfs i30`: directory indexes (`$I30`), read by the `i30` module of ys-ntfs-parser's mft
//! crate, with Hayabusa's input options, progress bar and results summary. One record per index
//! entry: the file's name in the directory, its MFT reference, its parent, the four times and two
//! sizes its `$FILE_NAME` keeps, and whether it was found in the slack of an INDX record, where
//! entries of files deleted or renamed out of the directory are left (and copies of entries moved
//! when the index was rebalanced, marked as such). A file holding INDX records (an exported `$I30`,
//! a disk image, unallocated space) is read in chunks.

use crate::cli::RegistryOutputType;
use crate::cli::{I30InputKind, I30Options, I30OutputType};
use crate::color::JunteiColor;
use crate::lnk::filetime;
use crate::progress;
use crate::registry::{RecordWriter, sink};
use crate::util::{self, error_msg, fmt_num, p, p_label};
use indicatif::ProgressBar;
use mft::attribute::FileAttributeFlags;
use mft::attribute::x30::FileNamespace;
use mft::i30::{IndexEntry, IndexRecord, index_records};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use ys_ntfs_parser::mft;

/// Parse errors printed; the rest are only counted.
const MAX_PRINTED_ERRORS: usize = 20;
/// Names and problems listed in the summary.
const MAX_PRINTED: usize = 20;
/// How much of a file is read at a time; records starting in a chunk are read from it.
const CHUNK: u64 = 64 << 20;
/// What is read past a chunk, for a record that starts in it and ends in the next (INDX records
/// are at most 64 KiB).
const LOOKAHEAD: u64 = 64 << 10;

/// Private image metadata produced by the parent process. The staged bytes live outside
/// the evidence tree. Only the NTFS directory and stream name appear in exported records.
#[derive(Serialize, serde::Deserialize)]
pub(crate) struct NativeIndex {
    pub directory: PathBuf,
    pub file: PathBuf,
    pub size: u64,
    pub bitmap: Option<(u32, Vec<u8>)>,
}

impl NativeIndex {
    fn allocated(&self, offset: u64) -> Option<bool> {
        let (size, bits) = self.bitmap.as_ref()?;
        let block = offset.checked_div(u64::from(*size))?;
        let byte = bits.get(usize::try_from(block / 8).ok()?)?;
        let allocated = byte & (1 << (block % 8)) != 0;
        // A carved INDX signature inside a live block is not its allocated block header.
        (!allocated || offset.is_multiple_of(u64::from(*size))).then_some(allocated)
    }
}

fn native_files(
    root: &Path,
    manifest: &Path,
) -> io::Result<BTreeMap<PathBuf, (NativeIndex, String)>> {
    let canonical = root.canonicalize()?;
    let indexes: Vec<NativeIndex> =
        serde_json::from_reader(io::BufReader::new(File::open(manifest)?))?;
    let mut files = BTreeMap::new();
    for index in indexes {
        if let Ok(relative) = index.directory.strip_prefix(&canonical) {
            // The root's own index is `<root>:$INDEX_ALLOCATION:$I30`, not `<root>/:...`.
            let dir = if relative.as_os_str().is_empty() {
                root.to_path_buf()
            } else {
                root.join(relative)
            };
            let source = format!("{}:$INDEX_ALLOCATION:$I30", dir.display());
            files.insert(index.file.clone(), (index, source));
        }
    }
    Ok(files)
}

/// Run the command; returns the exit status.
pub fn run(opts: &I30Options) -> i32 {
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
    let native = match (&opts.directory, &opts.image_indexes) {
        (Some(root), Some(manifest)) => match native_files(root, manifest) {
            Ok(files) => files,
            Err(e) => {
                report_error(None, &format!("Could not read image index sources: {e}"));
                return 1;
            }
        },
        _ => BTreeMap::new(),
    };
    let files = match (&opts.filepath, &opts.directory) {
        (Some(f), _) if f.is_file() => vec![f.clone()],
        (Some(f), _) => {
            report_error(None, &format!("The file does not exist: {}", f.display()));
            return 1;
        }
        (None, Some(d)) if !d.is_dir() => {
            report_error(
                None,
                &format!("The directory does not exist: {}", d.display()),
            );
            return 1;
        }
        (None, Some(d)) => {
            let mut found = find_i30_files(d);
            let mut streams: Vec<_> = native.iter().collect();
            streams.sort_by(|(_, a), (_, b)| a.1.cmp(&b.1));
            found.extend(streams.into_iter().map(|(path, _)| path.clone()));
            if found.is_empty() {
                report_error(
                    None,
                    &format!("No $I30 files were found in {}", d.display()),
                );
                return 1;
            }
            found
        }
        (None, None) => unreachable!("clap requires -f or -d"),
    };
    let sink = match sink(opts.output.as_ref(), opts.clobber, data_on_stdout, || {
        files.clone()
    }) {
        Ok(sink) => sink,
        Err(msg) => {
            report_error(None, &msg);
            return 1;
        }
    };
    let output_type = match opts.output_type() {
        I30OutputType::Csv => RegistryOutputType::Csv,
        I30OutputType::Json => RegistryOutputType::Json,
        I30OutputType::Jsonl => RegistryOutputType::Jsonl,
    };
    let mut writer = match sink.map(|w| RecordWriter::new(w, output_type, &CSV_HEADER)) {
        Some(Ok(w)) => Some(w),
        Some(Err(e)) => {
            report_error(None, &format!("Could not write the entries: {e}"));
            return 1;
        }
        None => None,
    };
    let total: u64 = files
        .iter()
        .map(|p| p.metadata().map_or(0, |m| m.len()))
        .sum();
    if !data_on_stdout {
        p_label(no_color, "$I30 files: ", &fmt_num(files.len()));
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
        progress::progress_bar(files.len(), no_color)
    });

    // --- parse and write -------------------------------------------------------------------
    let mut stats = Stats::default();
    for path in &files {
        let displayed = path.to_string_lossy();
        let stream = native.get(path);
        let source = stream.map_or(displayed.as_ref(), |(_, source)| source.as_str());
        if let Some(b) = &bar {
            b.set_message(match stream {
                Some((index, _)) => format!(
                    "{:?} ({})",
                    source.replace('\\', "/"),
                    util::size_display(index.size)
                ),
                None => progress::message(path),
            });
        }
        match read_file(
            path,
            source,
            stream.map(|(i, _)| i),
            opts,
            &mut stats,
            writer.as_mut(),
        ) {
            Ok(0) => {
                stats.failed += 1;
                if stats.failed <= MAX_PRINTED_ERRORS {
                    report_error(
                        bar.as_ref(),
                        &format!("Could not parse {source}: no INDX records"),
                    );
                }
            }
            Ok(_) => stats.files += 1,
            Err(Failure::Read(e)) => {
                stats.failed += 1;
                if stats.failed <= MAX_PRINTED_ERRORS {
                    report_error(bar.as_ref(), &format!("Could not read {source}: {e}"));
                }
            }
            Err(Failure::Write(e)) => {
                report_error(
                    bar.as_ref(),
                    &format!("Could not write the entries of {source}: {e}"),
                );
                return 1;
            }
        }
        if let Some(b) = &bar {
            b.inc(1);
        }
    }
    if stats.failed > MAX_PRINTED_ERRORS {
        report_error(
            bar.as_ref(),
            &format!(
                "{} more files could not be parsed",
                fmt_num(stats.failed - MAX_PRINTED_ERRORS)
            ),
        );
    }
    if let Some(w) = writer
        && let Err(e) = w.finish()
    {
        report_error(None, &format!("Could not write the entries: {e}"));
        return 1;
    }
    if let Some(b) = &bar {
        b.finish_with_message(progress::finished_message(no_color));
    }

    // --- summary ---------------------------------------------------------------------------
    if !data_on_stdout {
        stats.print(no_color);
        if let Some(out) = &opts.output {
            p_label(
                no_color,
                "Results saved: ",
                &format!(
                    "{} ({} entries, {})",
                    out.display(),
                    fmt_num(stats.written),
                    util::file_size_display(out)
                ),
            );
        } else {
            p(
                None,
                "To save every entry, add -o <FILE> (-t csv, json or jsonl).",
                true,
            );
        }
    }
    i32::from(stats.files == 0)
}

/// Whether a file is a `$I30` file: named so (`$I30`, `Users_$I30`, …), or starting with an
/// INDX record.
pub(crate) fn is_i30_file(path: &Path) -> bool {
    let named = path
        .file_name()
        .is_some_and(|n| is_i30_name(&n.to_string_lossy()));
    named || {
        let mut head = [0u8; 4];
        File::open(path)
            .and_then(|mut f| f.read_exact(&mut head))
            .is_ok()
            && is_i30_head(&head)
    }
}

/// Names selected for discovery also include collector-specific filenames containing `$I30`.
pub(crate) fn is_i30_name(name: &str) -> bool {
    let upper = name.to_ascii_uppercase();
    upper.contains("$I30") || exported_index_name(&upper)
}

/// Conventional single-directory export names. A raw image may also start with INDX
/// or contain "$I30" somewhere in its filename, so discovery alone is insufficient.
fn exported_index_name(upper: &str) -> bool {
    upper == "$I30"
        || ["_$I30", "_I30", ".I30", ":$I30", ":$I30:$INDEX_ALLOCATION"]
            .iter()
            .any(|suffix| upper.ends_with(suffix))
}

enum IndexSource<'a> {
    Directory(Option<&'a NativeIndex>),
    Raw,
}

impl<'a> IndexSource<'a> {
    fn resolve(path: &Path, kind: I30InputKind, native: Option<&'a NativeIndex>) -> Self {
        if let Some(index) = native {
            return Self::Directory(Some(index));
        }
        let is_index = match kind {
            I30InputKind::Index => true,
            I30InputKind::Raw => false,
            I30InputKind::Auto => path.file_name().is_some_and(|name| {
                exported_index_name(&name.to_string_lossy().to_ascii_uppercase())
            }),
        };
        if is_index {
            Self::Directory(None)
        } else {
            Self::Raw
        }
    }
}

/// Whether a file's first bytes are an INDX record's.
pub(crate) fn is_i30_head(head: &[u8]) -> bool {
    head.len() >= 4 && &head[..4] == mft::i30::INDX_SIGNATURE
}

/// The `$I30` files under `dir`, recursively, in path order.
fn find_i30_files(dir: &Path) -> Vec<PathBuf> {
    util::find_files(dir, |_| true)
        .into_iter()
        .filter(|p| is_i30_file(p))
        .collect()
}

/// Why a file was not read through.
enum Failure {
    Read(io::Error),
    Write(io::Error),
}

/// Read the INDX records of the file at `path`, writing their entries; how many records it has.
fn read_file(
    path: &Path,
    source: &str,
    native: Option<&NativeIndex>,
    opts: &I30Options,
    stats: &mut Stats,
    mut writer: Option<&mut RecordWriter>,
) -> Result<usize, Failure> {
    let mut file = File::open(path).map_err(Failure::Read)?;
    let len = file.metadata().map_err(Failure::Read)?.len();
    let mut found = 0;
    let input = IndexSource::resolve(path, opts.input_kind, native);
    each_classified_chunk(&mut file, len, CHUNK, input, |base, records| {
        for record in &records {
            let allocation = native.and_then(|i| i.allocated(base + record.offset));
            found += 1;
            stats.record(source, base, record);
            for entry in record.entries.iter().chain(&record.slack) {
                // the summary counts every entry; --slack-only and --no-copies choose those written
                if native.is_some() && allocation.is_none() && !entry.from_slack {
                    stats.unverified += 1;
                } else {
                    stats.entry(source, entry);
                }
                if (opts.slack_only && !entry.from_slack)
                    || (opts.no_copies && entry.copy_of_entry_in_use)
                {
                    continue;
                }
                stats.written += 1;
                let r = Record::new(source, base, record, entry, allocation);
                match writer.as_deref_mut() {
                    Some(w) if w.is_csv() => w.csv(&r.csv()).map_err(Failure::Write)?,
                    Some(w) => w.json(&r).map_err(Failure::Write)?,
                    None => {}
                }
            }
        }
        Ok(())
    })?;
    Ok(found)
}

/// Read `file` (of `len` bytes) `chunk` bytes at a time, handing `each` a chunk's offset and the
/// INDX records that start in it (read with the bytes after it, for those that end in the next).
fn each_chunk(
    file: &mut (impl Read + Seek),
    len: u64,
    chunk: u64,
    mut each: impl FnMut(u64, Vec<IndexRecord>) -> Result<(), Failure>,
) -> Result<(), Failure> {
    let mut base = 0;
    while base < len {
        let want = (chunk + LOOKAHEAD).min(len - base);
        let mut data = vec![0u8; usize::try_from(want).unwrap_or(0)];
        file.seek(SeekFrom::Start(base)).map_err(Failure::Read)?;
        file.read_exact(&mut data).map_err(Failure::Read)?;
        let records = index_records(&data)
            .into_iter()
            .filter(|r| r.offset < chunk)
            .collect();
        each(base, records)?;
        base += chunk;
    }
    Ok(())
}

type FileReference = (u64, u16);
type NameIdentity = (FileReference, u8, [u64; 4], Box<str>);
type LiveEntry = (NameIdentity, Option<FileReference>);

fn name_identity(entry: &IndexEntry, parent: FileReference) -> NameIdentity {
    (
        parent,
        entry.namespace as u8,
        [
            entry.created,
            entry.modified,
            entry.mft_modified,
            entry.accessed,
        ],
        entry.name.as_str().into(),
    )
}

/// Only the identifying fields of live entries survive the first pass. The sorted list
/// supports both exact matches and slack entries whose file reference was overwritten.
fn collect_live_entries(
    live: &mut Vec<LiveEntry>,
    records: &[IndexRecord],
    base: u64,
    bitmap: Option<&NativeIndex>,
) {
    for record in records {
        if bitmap.is_some_and(|index| index.allocated(base + record.offset) != Some(true)) {
            continue;
        }
        for entry in &record.entries {
            if let Some(parent) = entry.parent {
                live.push((
                    name_identity(entry, (parent.entry, parent.sequence)),
                    entry.file_reference.map(|r| (r.entry, r.sequence)),
                ));
            }
        }
    }
}

fn each_classified_chunk(
    file: &mut (impl Read + Seek),
    len: u64,
    chunk: u64,
    source: IndexSource<'_>,
    mut each: impl FnMut(u64, Vec<IndexRecord>) -> Result<(), Failure>,
) -> Result<(), Failure> {
    // Unknown and raw inputs can span many directories or volumes. Keep their carving
    // single-pass and avoid building a file-wide table of unrelated live entries.
    let IndexSource::Directory(native) = source else {
        return each_chunk(file, len, chunk, each);
    };
    let bitmap = native.filter(|index| index.bitmap.is_some());
    let mut live = Vec::new();
    if len > chunk {
        // A slack copy can occur before or after its live entry, in any chunk of this stream.
        each_chunk(file, len, chunk, |base, records| {
            collect_live_entries(&mut live, &records, base, bitmap);
            Ok(())
        })?;
        live.sort_unstable();
    }
    each_chunk(file, len, chunk, |base, mut records| {
        if len <= chunk {
            // The carver already compared the entire stream. Only a bitmap that changes
            // which records count as live can change that result.
            if bitmap.is_none_or(|index| {
                records
                    .iter()
                    .all(|r| index.allocated(r.offset) == Some(true))
            }) {
                return each(base, records);
            }
            collect_live_entries(&mut live, &records, base, bitmap);
            live.sort_unstable();
        }
        for record in &mut records {
            let freed =
                bitmap.is_some_and(|index| index.allocated(base + record.offset) == Some(false));
            classify_slack(record, freed, &live);
        }
        each(base, records)
    })
}

fn classify_slack(record: &mut IndexRecord, freed: bool, live: &[LiveEntry]) {
    let mut parents = record
        .entries
        .iter()
        .chain(&record.slack)
        .filter_map(|e| e.parent);
    let parent = parents.next().filter(|first| parents.all(|p| p == *first));
    for entry in record.entries.iter_mut().chain(&mut record.slack) {
        if freed {
            entry.from_slack = true;
        }
        if !entry.from_slack {
            continue;
        }
        entry.copy_of_entry_in_use = entry.parent.or(parent).is_some_and(|p| {
            let name = name_identity(entry, (p.entry, p.sequence));
            match entry.file_reference {
                Some(r) => live
                    .binary_search(&(name, Some((r.entry, r.sequence))))
                    .is_ok(),
                None => live.binary_search_by(|(key, _)| key.cmp(&name)).is_ok(),
            }
        });
    }
}

// --- records ----------------------------------------------------------------------------------

/// A namespace's name: `posix`, `win32`, `dos`, `win32_and_dos`.
fn namespace(n: FileNamespace) -> &'static str {
    match n {
        FileNamespace::POSIX => "posix",
        FileNamespace::Win32 => "win32",
        FileNamespace::DOS => "dos",
        FileNamespace::Win32AndDos => "win32_and_dos",
    }
}

/// File attribute flags' names (`archive`, `hidden`, `is_directory`, …), joined with `|`.
fn attributes(flags: &FileAttributeFlags) -> String {
    let mut names = flags
        .iter_names()
        .map(|(name, _)| name.trim_start_matches("FILE_ATTRIBUTE_").to_lowercase())
        .collect::<Vec<_>>();
    let unknown = flags.bits() & !FileAttributeFlags::all().bits();
    if unknown != 0 {
        names.push(format!("0x{unknown:08x}"));
    }
    names.join("|")
}

/// A FILETIME in UTC (to the 100 ns), or `None`.
fn time(ft: u64) -> Option<String> {
    Some(filetime(ft)).filter(|t| !t.is_empty())
}

/// An index entry's record, its fields in this order.
#[derive(Serialize)]
struct Record<'a> {
    #[serde(rename = "SourcePath")]
    source_path: &'a str,
    #[serde(rename = "RecordOffset")]
    record_offset: u64,
    #[serde(rename = "RecordVCN")]
    record_vcn: u64,
    #[serde(rename = "RecordLSN")]
    record_lsn: u64,
    #[serde(rename = "EntryOffset")]
    entry_offset: u64,
    #[serde(rename = "FromSlack")]
    from_slack: bool,
    #[serde(rename = "CopyOfEntryInUse")]
    copy_of_entry_in_use: bool,
    #[serde(rename = "Filename")]
    file_name: &'a str,
    #[serde(rename = "Namespace")]
    namespace: &'static str,
    #[serde(rename = "FileEntry")]
    file_entry: Option<u64>,
    #[serde(rename = "FileSequence")]
    file_sequence: Option<u16>,
    #[serde(rename = "ParentEntry")]
    parent_entry: Option<u64>,
    #[serde(rename = "ParentSequence")]
    parent_sequence: Option<u16>,
    #[serde(rename = "Created")]
    created: Option<String>,
    #[serde(rename = "Modified")]
    modified: Option<String>,
    #[serde(rename = "MFT-Modified")]
    mft_modified: Option<String>,
    #[serde(rename = "Accessed")]
    accessed: Option<String>,
    #[serde(rename = "AllocatedSize")]
    allocated_size: u64,
    #[serde(rename = "RealSize")]
    real_size: u64,
    #[serde(rename = "FileAttributes")]
    file_attributes: String,
    #[serde(rename = "ReparseValue")]
    reparse_value: u32,
    #[serde(rename = "Problems")]
    problems: &'a [String],
    #[serde(rename = "IndexBlockAllocated")]
    block_allocated: Option<bool>,
}

const CSV_HEADER: [&str; 23] = [
    "SourcePath",
    "RecordOffset",
    "RecordVCN",
    "RecordLSN",
    "EntryOffset",
    "FromSlack",
    "CopyOfEntryInUse",
    "FileName",
    "Namespace",
    "FileEntry",
    "FileSequence",
    "ParentEntry",
    "ParentSequence",
    "CreatedUTC",
    "ModifiedUTC",
    "MFT-ModifiedUTC",
    "AccessedUTC",
    "AllocatedSize",
    "RealSize",
    "FileAttributes",
    "ReparseValue",
    "Problems",
    "IndexBlockAllocated",
];

impl<'a> Record<'a> {
    fn new(
        source: &'a str,
        base: u64,
        record: &'a IndexRecord,
        e: &'a IndexEntry,
        block_allocated: Option<bool>,
    ) -> Self {
        Record {
            source_path: source,
            record_offset: base + record.offset,
            record_vcn: record.vcn,
            record_lsn: record.lsn,
            block_allocated,
            entry_offset: base + e.offset,
            from_slack: e.from_slack,
            copy_of_entry_in_use: e.copy_of_entry_in_use,
            file_name: &e.name,
            namespace: namespace(e.namespace),
            file_entry: e.file_reference.map(|f| f.entry),
            file_sequence: e.file_reference.map(|f| f.sequence),
            parent_entry: e.parent.map(|p| p.entry),
            parent_sequence: e.parent.map(|p| p.sequence),
            created: time(e.created),
            modified: time(e.modified),
            mft_modified: time(e.mft_modified),
            accessed: time(e.accessed),
            allocated_size: e.allocated_size,
            real_size: e.real_size,
            file_attributes: attributes(&e.file_flags),
            reparse_value: e.reparse_value,
            problems: &record.problems,
        }
    }

    fn csv(&self) -> Vec<String> {
        let text = |v: &Option<String>| v.clone().unwrap_or_default();
        let num = |v: Option<u64>| v.map(|n| n.to_string()).unwrap_or_default();
        let flag = |b: bool| if b { "True" } else { "False" }.to_string();
        vec![
            self.source_path.to_string(),
            self.record_offset.to_string(),
            self.record_vcn.to_string(),
            self.record_lsn.to_string(),
            self.entry_offset.to_string(),
            flag(self.from_slack),
            flag(self.copy_of_entry_in_use),
            self.file_name.to_string(),
            self.namespace.to_string(),
            num(self.file_entry),
            num(self.file_sequence.map(u64::from)),
            num(self.parent_entry),
            num(self.parent_sequence.map(u64::from)),
            text(&self.created),
            text(&self.modified),
            text(&self.mft_modified),
            text(&self.accessed),
            self.allocated_size.to_string(),
            self.real_size.to_string(),
            self.file_attributes.clone(),
            self.reparse_value.to_string(),
            self.problems.join("; "),
            self.block_allocated.map(flag).unwrap_or_default(),
        ]
    }
}

// --- summary ----------------------------------------------------------------------------------

/// Counts for the results summary.
#[derive(Default)]
struct Stats {
    files: usize,
    failed: usize,
    records: usize,
    written_in_part: usize,
    in_use: usize,
    unverified: usize,
    slack: usize,
    copies: usize,
    headerless: usize,
    without_parent: usize,
    written: usize,
    /// The names in slack that are not exact copies of entries in use: possible deleted or
    /// renamed files.
    gone: BTreeSet<(String, String)>,
    problems: Vec<String>,
    problem_count: usize,
}

impl Stats {
    fn record(&mut self, source: &str, base: u64, record: &IndexRecord) {
        self.records += 1;
        self.written_in_part += usize::from(!record.valid_fixup);
        for problem in &record.problems {
            self.problem_count += 1;
            if self.problems.len() < MAX_PRINTED {
                self.problems.push(format!(
                    "{source}: the record at 0x{:x}: {problem}",
                    base + record.offset
                ));
            }
        }
    }

    fn entry(&mut self, source: &str, e: &IndexEntry) {
        if !e.from_slack {
            self.in_use += 1;
            return;
        }
        self.slack += 1;
        self.copies += usize::from(e.copy_of_entry_in_use);
        self.headerless += usize::from(e.file_reference.is_none());
        self.without_parent += usize::from(e.parent.is_none());
        if !e.copy_of_entry_in_use {
            self.gone.insert((source.to_string(), e.name.clone()));
        }
    }

    fn print(&self, no_color: bool) {
        p(JunteiColor::Green.rdg(no_color), "Results Summary:", true);
        p_label(no_color, "$I30 files parsed: ", &fmt_num(self.files));
        if self.failed > 0 {
            p_label(no_color, "Could not parse: ", &fmt_num(self.failed));
        }
        let mut records = fmt_num(self.records);
        if self.written_in_part > 0 {
            records.push_str(&format!(
                " (written in part: {})",
                fmt_num(self.written_in_part)
            ));
        }
        p_label(no_color, "INDX records: ", &records);
        p_label(no_color, "Entries in use: ", &fmt_num(self.in_use));
        if self.unverified > 0 {
            p_label(
                no_color,
                "Entries with unverified block allocation: ",
                &fmt_num(self.unverified),
            );
        }
        p_label(
            no_color,
            "Entries in slack: ",
            &format!(
                "{} (copies of entries in use: {}, without their header: {}, without their parent: {})",
                fmt_num(self.slack),
                fmt_num(self.copies),
                fmt_num(self.headerless),
                fmt_num(self.without_parent)
            ),
        );
        p_label(
            no_color,
            "Non-copy names in slack (possible deleted or renamed files): ",
            &fmt_num(self.gone.len()),
        );
        // the file each name is in, when there are several
        let several = self.files + self.failed > 1;
        for (source, name) in self.gone.iter().take(MAX_PRINTED) {
            let line = if several {
                format!("  {source}: {name}")
            } else {
                format!("  {name}")
            };
            p(None, &line, true);
        }
        if self.gone.len() > MAX_PRINTED {
            p(
                None,
                &format!("  … {} more", fmt_num(self.gone.len() - MAX_PRINTED)),
                true,
            );
        }
        if self.problem_count > 0 {
            p_label(
                no_color,
                "Problems in records: ",
                &fmt_num(self.problem_count),
            );
            for problem in &self.problems {
                p(None, &format!("  {problem}"), true);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_of_namespaces_and_attributes() {
        assert_eq!(namespace(FileNamespace::Win32AndDos), "win32_and_dos");
        let flags = FileAttributeFlags::from_bits_retain(0x1080_0022);
        assert_eq!(attributes(&flags), "hidden|archive|is_directory|0x00800000");
        assert_eq!(time(0), None);
    }

    #[test]
    fn records_across_chunks() {
        // the sample's 7 records, 512 bytes in: those at 0x1200, 0x3200 and 0x5200 cross the ends
        // of 8 KiB chunks
        let sample = std::fs::read("test_files/i30/Logs_I30").unwrap();
        let mut data = vec![0u8; 512];
        data.extend_from_slice(&sample);
        let whole: Vec<(u64, usize, usize)> = index_records(&data)
            .iter()
            .map(|r| (r.offset, r.entries.len(), r.slack.len()))
            .collect();
        assert_eq!(whole.len(), 7);
        let mut chunked = Vec::new();
        let mut cursor = io::Cursor::new(&data);
        let read = each_chunk(&mut cursor, data.len() as u64, 8192, |base, records| {
            chunked.extend(
                records
                    .iter()
                    .map(|r| (base + r.offset, r.entries.len(), r.slack.len())),
            );
            Ok(())
        });
        assert!(read.is_ok());
        assert_eq!(chunked, whole);
    }

    fn classified(data: &[u8], chunk: u64, index: Option<&NativeIndex>) -> Vec<IndexRecord> {
        let mut records = Vec::new();
        let result = each_classified_chunk(
            &mut io::Cursor::new(data),
            data.len() as u64,
            chunk,
            IndexSource::Directory(index),
            |_, batch| {
                records.extend(batch);
                Ok(())
            },
        );
        assert!(result.is_ok());
        records
    }

    #[test]
    fn without_a_bitmap_the_carving_classification_is_kept() {
        let sample = std::fs::read("test_files/i30/Photos_I30").unwrap();
        let records = index_records(&sample);
        let flags = |records: &[IndexRecord]| -> Vec<(bool, bool)> {
            records
                .iter()
                .flat_map(|r| r.entries.iter().chain(&r.slack))
                .map(|e| (e.from_slack, e.copy_of_entry_in_use))
                .collect()
        };
        let carved = flags(&records);
        // the sample has a slack copy of an entry in use, which must survive
        assert!(carved.contains(&(true, true)));
        let index = NativeIndex {
            directory: PathBuf::new(),
            file: PathBuf::new(),
            size: sample.len() as u64,
            bitmap: None,
        };
        assert_eq!(flags(&classified(&sample, CHUNK, Some(&index))), carved);
    }

    #[test]
    fn a_native_index_is_named_after_its_directory() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("host1");
        let alice = |base: &Path| base.join("Users").join("alice");
        std::fs::create_dir_all(alice(&root)).unwrap();
        let canonical = root.canonicalize().unwrap();
        let index = |directory: PathBuf, file: &str| NativeIndex {
            directory,
            file: dir.path().join(file),
            size: 4096,
            bitmap: None,
        };
        let manifest = dir.path().join("ImageIndexes.json");
        let indexes = [
            index(canonical.clone(), "root"),
            index(alice(&canonical), "alice"),
            // another volume's directory is not under this root
            index(dir.path().canonicalize().unwrap(), "outside"),
        ];
        std::fs::write(&manifest, serde_json::to_vec(&indexes).unwrap()).unwrap();
        let files = native_files(&root, &manifest).unwrap();
        let source = |file: &str| files[&dir.path().join(file)].1.clone();
        assert_eq!(files.len(), 2);
        assert_eq!(
            source("root"),
            format!("{}:$INDEX_ALLOCATION:$I30", root.display())
        );
        assert_eq!(
            source("alice"),
            format!("{}:$INDEX_ALLOCATION:$I30", alice(&root).display())
        );
    }

    #[test]
    fn slack_copies_are_compared_only_to_allocated_index_blocks() {
        let sample = std::fs::read("test_files/i30/Photos_I30").unwrap();
        let data = [sample.as_slice(), sample.as_slice()].concat();
        let mut source = NativeIndex {
            directory: PathBuf::new(),
            file: PathBuf::new(),
            size: 8192,
            bitmap: Some((4096, vec![2])),
        };
        let records = classified(&data, CHUNK, Some(&source));
        assert!(
            records[0]
                .entries
                .iter()
                .all(|e| e.from_slack && e.copy_of_entry_in_use)
        );
        assert!(records[1].entries.iter().all(|e| !e.from_slack));
        source.bitmap = Some((4096, vec![0]));
        let records = classified(&data, CHUNK, Some(&source));
        assert!(
            records
                .iter()
                .flat_map(|r| r.entries.iter().chain(&r.slack))
                .all(|e| e.from_slack && !e.copy_of_entry_in_use)
        );
    }

    #[test]
    fn freed_entries_match_live_entries_in_earlier_or_later_chunks() {
        let sample = std::fs::read("test_files/i30/Photos_I30").unwrap();
        let data = sample.repeat(2);
        for (live, freed) in [(0, 1), (1, 0)] {
            let index = NativeIndex {
                directory: PathBuf::new(),
                file: PathBuf::new(),
                size: data.len() as u64,
                bitmap: Some((4096, vec![1 << live])),
            };
            let records = classified(&data, 4096, Some(&index));
            assert_eq!(records[freed].entries.len(), 4);
            assert!(
                records[freed]
                    .entries
                    .iter()
                    .all(|e| e.from_slack && e.copy_of_entry_in_use)
            );
            assert!(records[live].entries.iter().all(|e| !e.from_slack));
        }
    }

    #[test]
    fn a_freed_block_in_lookahead_cannot_hide_a_genuine_slack_entry() {
        let sample = std::fs::read("test_files/i30/Photos_I30").unwrap();
        let name = "東京タワー.jpg";
        let utf16: Vec<_> = name.encode_utf16().flat_map(u16::to_le_bytes).collect();
        let mut data = sample.repeat(2);
        // Rename the live entry in block 0. Its slack still holds the original name,
        // and the only remaining exact match in an entry array is in the freed block.
        let offset = sample
            .windows(utf16.len())
            .position(|s| s == utf16)
            .unwrap();
        data[offset..offset + 2].copy_from_slice(&('北' as u16).to_le_bytes());
        let index = NativeIndex {
            directory: PathBuf::new(),
            file: PathBuf::new(),
            size: data.len() as u64,
            bitmap: Some((4096, vec![1])),
        };
        for chunk in [4096, 8192] {
            let records = classified(&data, chunk, Some(&index));
            let entry = records[0].slack.iter().find(|e| e.name == name).unwrap();
            assert!(entry.from_slack && !entry.copy_of_entry_in_use);
        }
        // Without a bitmap both entry arrays count as live under raw carving semantics.
        for chunk in [4096, 8192] {
            let records = classified(&data, chunk, None);
            assert!(
                records[0]
                    .slack
                    .iter()
                    .any(|e| e.name == name && e.copy_of_entry_in_use)
            );
        }
    }

    #[test]
    fn raw_inputs_are_read_once_and_classified_by_the_carver() {
        /// Counts the bytes read through it.
        struct Counting<R> {
            inner: R,
            read: u64,
        }
        impl<R: Read> Read for Counting<R> {
            fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
                let n = self.inner.read(buf)?;
                self.read += n as u64;
                Ok(n)
            }
        }
        impl<R: Seek> Seek for Counting<R> {
            fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
                self.inner.seek(pos)
            }
        }
        let flags = |records: &[IndexRecord]| -> Vec<(String, bool, bool)> {
            records
                .iter()
                .flat_map(|r| r.entries.iter().chain(&r.slack))
                .map(|e| (e.name.clone(), e.from_slack, e.copy_of_entry_in_use))
                .collect()
        };
        let sample = std::fs::read("test_files/i30/Photos_I30").unwrap();
        let data = sample.repeat(4);
        let len = data.len() as u64;
        // a file larger than a chunk, without a native index: as the carver gives it, read once
        let mut carved = Vec::new();
        let mut file = Counting {
            inner: io::Cursor::new(&data),
            read: 0,
        };
        let result = each_chunk(&mut file, len, 4096, |_, batch| {
            carved.extend(batch);
            Ok(())
        });
        assert!(result.is_ok());
        let once = file.read;
        let mut classified = Vec::new();
        let mut file = Counting {
            inner: io::Cursor::new(&data),
            read: 0,
        };
        let result = each_classified_chunk(&mut file, len, 4096, IndexSource::Raw, |_, batch| {
            classified.extend(batch);
            Ok(())
        });
        assert!(result.is_ok());
        assert_eq!(file.read, once);
        assert_eq!(flags(&classified), flags(&carved));
    }

    #[test]
    fn auto_mode_uses_only_the_export_basename() {
        for path in [
            "$i30",
            "Users_$I30",
            "Photos_I30",
            "dir.i30",
            "dir:$I30:$INDEX_ALLOCATION",
        ] {
            assert!(is_i30_name(path));
            assert!(matches!(
                IndexSource::resolve(Path::new(path), I30InputKind::Auto, None),
                IndexSource::Directory(None)
            ));
        }
        for path in ["full_$I30.raw", "$I30/disk.img", "exported.bin"] {
            assert!(matches!(
                IndexSource::resolve(Path::new(path), I30InputKind::Auto, None),
                IndexSource::Raw
            ));
        }
    }

    #[test]
    fn i30_files() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("$I30"), b"anything").unwrap();
        std::fs::write(dir.path().join("Users_$i30"), b"anything").unwrap();
        std::fs::write(dir.path().join("exported.bin"), b"INDX....").unwrap();
        std::fs::write(dir.path().join("notes.txt"), b"not an index").unwrap();
        let mut found: Vec<String> = find_i30_files(dir.path())
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().to_string())
            .collect();
        found.sort();
        assert_eq!(found, ["$I30", "Users_$i30", "exported.bin"]);
    }
}
