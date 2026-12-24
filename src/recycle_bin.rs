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

//! `parse-file recycle-bin`: the Recycle Bin's index files, one row per deleted item with when
//! it was deleted, where it was, its size, and whose bin it is in.
//!
//! `$Recycle.Bin\<SID>\$I…` files: format version 1 (Windows Vista to 8.1) holds a fixed
//! 260-character path, version 2 (Windows 10 and later) a path of any length. The item itself is
//! the `$R…` file or folder of the same name.
//!
//! The user is the bin folder's SID, named from `ProfileList` in the SOFTWARE hive of the volume's
//! Windows installation, or its own collected computer's only installation for other volumes.

use crate::cli::{RecycleBinOptions, RecycleBinOutputType};
use crate::color::JunteiColor;
use crate::progress;
use crate::util::{self, check_output, error_msg, fmt_num, p, p_label};
use indicatif::ProgressBar;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs::File;
use std::io::{self, BufWriter, Read, Write};
use std::path::{Path, PathBuf};

/// Parse errors printed; the rest are only counted.
const MAX_PRINTED_ERRORS: usize = 20;
/// Larger files are not index files: a `$I` file is at most 28 + 2 × 32,767 bytes.
const MAX_INDEX_SIZE: u64 = 64 * 1024 * 1024;
/// `$I`: format version, size and deletion time.
const I_HEADER: usize = 24;
/// `$I` version 1: the path's 260 UTF-16 characters after the header.
const V1_PATH_BYTES: usize = 520;
const V1_SIZE: usize = I_HEADER + V1_PATH_BYTES;
/// `$I` version 2: the path's length in characters (with its NUL), then the path.
const V2_PATH_OFFSET: usize = 28;
/// The longest Windows path, with its NUL.
const MAX_PATH_CHARS: usize = 32_768;
/// The Recycle Bin folder.
const BIN_FOLDER: &str = "$Recycle.Bin";

/// The index files `auto-parse` and disk-image staging select by name: `$I` followed by six
/// letters or digits and any extension (`$IKEGS1G`, `$IQ7LAXT.png`).
pub fn is_index_name(name: &str) -> bool {
    let b = name.as_bytes();
    b.len() >= 8
        && b[0] == b'$'
        && b[1].eq_ignore_ascii_case(&b'I')
        && b[2..8].iter().all(u8::is_ascii_alphanumeric)
        && (b.len() == 8 || b[8] == b'.')
}

/// The index files under `dir`, recursively, in path order, and the SOFTWARE hives of the
/// Windows installations there (`Windows\System32\config\SOFTWARE`), for user names.
fn find_inputs(dir: &Path) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let (software, files): (Vec<PathBuf>, Vec<PathBuf>) = util::find_files(dir, |n| {
        is_index_name(n) || n.eq_ignore_ascii_case("SOFTWARE")
    })
    .into_iter()
    .partition(|path| file_name(path).eq_ignore_ascii_case("SOFTWARE"));
    let software = software
        .into_iter()
        .filter(|path| {
            let names: Vec<String> = path
                .components()
                .rev()
                .skip(1)
                .take(3)
                .map(|c| c.as_os_str().to_string_lossy().to_ascii_lowercase())
                .collect();
            names == ["config", "system32", "windows"]
        })
        .collect();
    (files, software)
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Run the command; returns the exit status.
pub fn run(opts: &RecycleBinOptions) -> i32 {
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
    let mut installations = Vec::new();
    let files = match (&opts.filepath, &opts.directory) {
        (Some(f), _) => {
            if !f.is_file() {
                report_error(None, &format!("The file does not exist: {}", f.display()));
                return 1;
            }
            vec![f.clone()]
        }
        (None, Some(d)) => {
            if !d.is_dir() {
                report_error(
                    None,
                    &format!("The directory does not exist: {}", d.display()),
                );
                return 1;
            }
            let (found, software) = find_inputs(d);
            installations = software;
            if found.is_empty() {
                report_error(
                    None,
                    &format!(
                        "No Recycle Bin index files ($I files) were found in {}",
                        d.display()
                    ),
                );
                return 1;
            }
            found
        }
        (None, None) => unreachable!("clap requires -f or -d"),
    };
    let users = Users::find(&files, &installations);
    if let Some(out) = &opts.output {
        if let Err(msg) = check_output(out, false, opts.clobber) {
            report_error(None, &msg);
            return 1;
        }
        // The index files, and the SOFTWARE hives (with their logs) read for user names.
        let inputs = || {
            let mut inputs = crate::registry::files_read(&users.hives(), &[]);
            inputs.extend(files.iter().cloned());
            inputs
        };
        if let Err(msg) = crate::registry::check_not_read(out, inputs) {
            report_error(None, &msg);
            return 1;
        }
    }
    if !data_on_stdout {
        let total: u64 = files
            .iter()
            .filter_map(|p| p.symlink_metadata().ok())
            .filter(|m| m.is_file())
            .map(|m| m.len())
            .sum();
        p_label(no_color, "Recycle Bin index files: ", &fmt_num(files.len()));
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

    // --- parse -----------------------------------------------------------------------------
    let mut users = users;
    let mut parsed: Vec<Item> = Vec::new();
    let mut failed = 0usize;
    let mut listings = Listings::default();
    for path in &files {
        if let Some(b) = &bar {
            b.set_message(progress::message(path));
        }
        match parse_file(path) {
            Ok(mut item) => {
                (item.sid, item.user) = users.of(path);
                if let Some(name) = item.recycled_name.as_deref() {
                    match listings.find(path, name) {
                        Ok(found) => {
                            item.recycled = Some(sibling(path, found.as_deref().unwrap_or(name)));
                            item.recycled_found = Some(found.is_some());
                        }
                        Err(error) => {
                            item.recycled = Some(sibling(path, name));
                            item.problems.push(error);
                            // A failed listing cannot establish absence.
                            item.recycled_found = None;
                        }
                    }
                }
                parsed.push(item);
            }
            Err(e) => {
                failed += 1;
                if failed <= MAX_PRINTED_ERRORS {
                    report_error(
                        bar.as_ref(),
                        &format!("Could not parse {}: {e}", path.display()),
                    );
                }
            }
        }
        if let Some(b) = &bar {
            b.inc(1);
        }
    }
    if failed > MAX_PRINTED_ERRORS {
        report_error(
            bar.as_ref(),
            &format!(
                "{} more files could not be parsed",
                fmt_num(failed - MAX_PRINTED_ERRORS)
            ),
        );
    }
    if let Some(b) = &bar {
        b.finish_with_message(progress::finished_message(no_color));
    }
    if parsed.is_empty() {
        if !data_on_stdout {
            print_summary(&parsed, failed, no_color);
        }
        return 1;
    }

    // --- write -----------------------------------------------------------------------------
    if let Some(output) = &opts.output
        && let Err(message) = protect_recycled_content(output, &parsed, &files, &mut listings)
    {
        report_error(None, &message);
        return 1;
    }
    let sink: Option<Box<dyn Write>> = match (&opts.output, data_on_stdout) {
        (Some(path), _) => {
            if let Some(parent) = path.parent().filter(|d| !d.as_os_str().is_empty())
                && let Err(e) = std::fs::create_dir_all(parent)
            {
                report_error(None, &format!("Could not create {}: {e}", parent.display()));
                return 1;
            }
            let opened = if opts.clobber && path.exists() {
                File::create(path)
            } else {
                File::create_new(path)
            };
            match opened {
                Ok(f) => Some(Box::new(BufWriter::new(f))),
                Err(e) => {
                    report_error(None, &format!("Could not create {}: {e}", path.display()));
                    return 1;
                }
            }
        }
        (None, true) => Some(Box::new(BufWriter::new(io::stdout()))),
        (None, false) => None,
    };
    if let Some(sink) = sink
        && let Err(e) = write_records(sink, opts.output_type(), &parsed)
    {
        report_error(None, &format!("Could not write the records: {e}"));
        return 1;
    }

    // --- summary ---------------------------------------------------------------------------
    if !data_on_stdout {
        print_summary(&parsed, failed, no_color);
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
    i32::from(parsed.is_empty())
}

// --- index files ----------------------------------------------------------------------------

/// The index file format, as the `Format` column names it.
const FORMAT: &str = "$I";

/// One deleted item: a parsed `$I` file.
#[derive(Debug, Default)]
struct Item {
    source: String,
    version: u32,
    /// FILETIME, as recorded.
    deleted: u64,
    original_path: String,
    /// `None` where the size field can't be read (a 543-byte `$I` file).
    file_size: Option<u64>,
    sid: Option<String>,
    user: Option<String>,
    /// The name of the item in the bin (`$R…`), when it has one.
    recycled_name: Option<String>,
    /// Its path, beside the index file, and whether it is there.
    recycled: Option<String>,
    recycled_found: Option<bool>,
    problems: Vec<String>,
}

impl Item {
    fn deleted_time(&self) -> String {
        crate::lnk::filetime(self.deleted)
    }
}

fn parse_file(path: &Path) -> Result<Item, String> {
    let meta = path.symlink_metadata().map_err(|e| e.to_string())?;
    if !meta.is_file() {
        return Err("expected a regular file, symbolic links are not followed".into());
    }
    if meta.len() > MAX_INDEX_SIZE {
        return Err(format!(
            "too large for a Recycle Bin index file ({} bytes)",
            meta.len()
        ));
    }
    let mut data = Vec::with_capacity(meta.len() as usize);
    File::open(path)
        .and_then(|f| f.take(MAX_INDEX_SIZE + 1).read_to_end(&mut data))
        .map_err(|e| e.to_string())?;
    if data.len() as u64 > MAX_INDEX_SIZE {
        return Err("the index grew past the size limit while reading".into());
    }
    let name = file_name(path);
    if !is_i_file(&name, &data) {
        return Err(not_an_index(&data));
    }
    let mut item = parse_i(&data, &name)?;
    item.source = path.to_string_lossy().into_owned();
    if path.to_str().is_none() {
        item.problems.push(
            "The source path contains non-Unicode bytes; its displayed spelling uses U+FFFD".into(),
        );
    }
    Ok(item)
}

/// Recycled payloads are evidence too, including files inside a deleted folder and aliases
/// outside the bin. Check before opening the destination, even when `--clobber` is given.
fn protect_recycled_content(
    output: &Path,
    parsed: &[Item],
    indexes: &[PathBuf],
    listings: &mut Listings,
) -> Result<(), String> {
    let destination = crate::auto_parse::absolute_candidate(output).map_err(|error| {
        format!(
            "Could not resolve the output file {}: {error}",
            output.display()
        )
    })?;
    let existing = output.try_exists().map_err(|error| {
        format!(
            "Could not inspect the output file {}: {error}",
            output.display()
        )
    })?;
    let mut roots: BTreeSet<PathBuf> = parsed
        .iter()
        .filter(|item| item.recycled_found == Some(true))
        .filter_map(|item| item.recycled.as_ref().map(PathBuf::from))
        .collect();
    let mut seen = BTreeSet::new();
    for index in indexes {
        if !seen.insert(bin_directory(index).to_path_buf()) {
            continue;
        }
        // A new report under an absent $R name would appear to be a recovered
        // payload on the next scan. Nor should an export create an index.
        let parent = bin_directory(index);
        let bin = parent.canonicalize().map_err(|e| {
            format!(
                "Could not resolve the bin directory {}: {e}",
                parent.display()
            )
        })?;
        if !existing
            && let Ok(relative) = destination.strip_prefix(&bin)
            && let Some(first) = relative.iter().next()
        {
            let name = first.to_string_lossy();
            if is_payload_name(&name) || is_index_name(&name) {
                return Err(format!(
                    "The output path would create or overwrite Recycle Bin evidence: {}",
                    output.display()
                ));
            }
        }
        match listings.names(index) {
            Ok(names) => {
                // Even a single-file export can target a hard link to a
                // sibling index or orphaned payload outside this directory.
                roots.extend(
                    names
                        .values()
                        .flatten()
                        .filter(|path| {
                            let name = file_name(path);
                            is_payload_name(&name) || is_index_name(&name)
                        })
                        .cloned(),
                );
            }
            Err(error) => {
                if existing || destination.starts_with(&bin) {
                    return Err(format!("{error}; the output is not overwritten"));
                }
            }
        }
    }
    let mut files = Vec::new();
    let mut directories = Vec::new();
    for root in roots {
        if root.is_dir() {
            let canonical = root.canonicalize().map_err(|error| {
                format!(
                    "Could not inspect recycled evidence {}: {error}",
                    root.display()
                )
            })?;
            if destination.starts_with(&canonical) {
                return Err(format!(
                    "The output file is inside recycled evidence and cannot be written: {}",
                    output.display()
                ));
            }
            if existing && !root.is_symlink() {
                directories.push(root);
            }
        } else {
            files.push(root);
        }
    }
    // A fresh destination outside the payload directories cannot alias an existing file.
    if !existing {
        return Ok(());
    }
    while let Some(directory) = directories.pop() {
        let read_error = |error| {
            format!(
                "Could not inspect recycled evidence {}; the output is not overwritten: {error}",
                directory.display()
            )
        };
        for entry in std::fs::read_dir(&directory).map_err(read_error)? {
            let entry = entry.map_err(read_error)?;
            let kind = entry.file_type().map_err(read_error)?;
            if kind.is_dir() {
                directories.push(entry.path());
            } else {
                // Do not follow directory symlinks out of the collected tree.
                files.push(entry.path());
            }
        }
    }
    crate::registry::check_not_read(output, || files)
}

/// Whether a file is a `$I` file: by its name when it starts with `$I`, else by its content.
fn is_i_file(name: &str, data: &[u8]) -> bool {
    if name.get(..2).is_some_and(|p| p.eq_ignore_ascii_case("$I")) {
        return true;
    }
    match (u64_at(data, 0), data.len()) {
        (Some(1), n) => n == V1_SIZE || n == V1_SIZE - 1,
        (Some(2), n) if n >= V2_PATH_OFFSET => u32_at(data, I_HEADER)
            .is_some_and(|chars| (chars as usize).checked_mul(2) == Some(n - V2_PATH_OFFSET)),
        _ => false,
    }
}

fn not_an_index(data: &[u8]) -> String {
    match u64_at(data, 0) {
        Some(version) => format!(
            "not a Recycle Bin index file (it starts with 0x{version:016x} and is {} bytes long)",
            data.len()
        ),
        None => format!(
            "too short for a Recycle Bin index file ({} bytes)",
            data.len()
        ),
    }
}

fn parse_i(data: &[u8], name: &str) -> Result<Item, String> {
    if data.len() < I_HEADER {
        return Err(format!(
            "too short for a $I file ({} bytes, the header is {I_HEADER})",
            data.len()
        ));
    }
    let version = u64_at(data, 0).unwrap_or_default();
    let mut item = Item {
        recycled_name: recycled_i_name(name),
        ..Item::default()
    };
    let path = match version {
        1 => {
            item.version = 1;
            if data.len() == V1_SIZE - 1 {
                // Some Windows Vista systems write the size in 7 bytes: everything after it is a
                // byte early, and the size is not reliable (as rifiuti2 documents).
                item.deleted = u64_at(data, 15).unwrap_or_default();
                item.problems.push(
                    "543 bytes instead of 544: the size field is 7 bytes long and unreliable, so it is not reported".into(),
                );
                &data[I_HEADER - 1..]
            } else {
                item.file_size = u64_at(data, 8);
                item.deleted = u64_at(data, 16).unwrap_or_default();
                if data.len() > V1_SIZE {
                    item.problems.push(format!(
                        "{} bytes after the 260-character path",
                        data.len() - V1_SIZE
                    ));
                } else if data.len() < V1_SIZE {
                    item.problems.push(format!(
                        "truncated: {} of {V1_SIZE} bytes, so the path may be incomplete",
                        data.len()
                    ));
                }
                &data[I_HEADER..data.len().min(V1_SIZE)]
            }
        }
        2 => {
            item.version = 2;
            item.file_size = u64_at(data, 8);
            item.deleted = u64_at(data, 16).unwrap_or_default();
            let Some(chars) = u32_at(data, I_HEADER) else {
                return Err(format!(
                    "truncated: a version 2 $I file of {} bytes has no path length",
                    data.len()
                ));
            };
            let chars = chars as usize;
            let expected = V2_PATH_OFFSET.saturating_add(chars.saturating_mul(2));
            if chars == 0 || chars > MAX_PATH_CHARS {
                item.problems
                    .push(format!("the path length ({chars} characters) is not valid"));
            }
            if data.len() > expected {
                item.problems.push(format!(
                    "{} bytes after the {chars}-character path",
                    data.len() - expected
                ));
            } else if data.len() < expected {
                item.problems.push(format!(
                    "truncated: {} of {expected} bytes, so the path may be incomplete",
                    data.len()
                ));
            }
            &data[V2_PATH_OFFSET..data.len().min(expected)]
        }
        other => {
            return Err(format!(
                "not a Recycle Bin $I file (format version {other}; Windows writes 1 or 2)"
            ));
        }
    };
    let (text, problem) = utf16(path);
    item.original_path = text;
    item.problems.extend(problem);
    time_problem(&mut item);
    Ok(item)
}

/// `$R` and the rest of the name of a `$I` file.
fn recycled_i_name(name: &str) -> Option<String> {
    name.get(..2)
        .filter(|prefix| prefix.eq_ignore_ascii_case("$I"))
        .and_then(|_| name.get(2..))
        .map(|rest| format!("$R{rest}"))
}

fn time_problem(item: &mut Item) {
    if item.deleted != 0 && item.deleted_time().is_empty() {
        item.problems.push(format!(
            "the deletion time (FILETIME 0x{:016x}) is not a time",
            item.deleted
        ));
    }
}

/// UTF-16LE text up to its first NUL, with a problem when it isn't valid UTF-16 (unpaired
/// surrogates become U+FFFD).
fn utf16(bytes: &[u8]) -> (String, Option<String>) {
    let units: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| u16::from_le_bytes(*c))
        .take_while(|&u| u != 0)
        .collect();
    let mut invalid = 0usize;
    let text = char::decode_utf16(units)
        .map(|c| {
            c.unwrap_or_else(|_| {
                invalid += 1;
                char::REPLACEMENT_CHARACTER
            })
        })
        .collect();
    let problem = (invalid > 0).then(|| {
        format!(
            "the path is not valid UTF-16: {invalid} unpaired surrogates were replaced with U+FFFD"
        )
    });
    (text, problem)
}

fn u32_at(data: &[u8], at: usize) -> Option<u32> {
    data.get(at..at + 4)
        .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

fn u64_at(data: &[u8], at: usize) -> Option<u64> {
    data.get(at..at + 8).map(|b| {
        let mut bytes = [0u8; 8];
        bytes.copy_from_slice(b);
        u64::from_le_bytes(bytes)
    })
}

// --- the bins' users and items ----------------------------------------------------------------

/// A bin's SID and its user's name, from `ProfileList`.
struct Users {
    /// Per index file: the SID of its folder and the SOFTWARE hive of its volume.
    bins: HashMap<PathBuf, (Option<String>, Option<PathBuf>)>,
    profiles: HashMap<PathBuf, HashMap<String, String>>,
}

impl Users {
    fn find(files: &[PathBuf], installations: &[PathBuf]) -> Self {
        let mut bins = HashMap::new();
        let mut hives: BTreeSet<PathBuf> = installations.iter().cloned().collect();
        for path in files {
            let folder = path.parent();
            let sid = folder
                .and_then(Path::file_name)
                .map(|n| n.to_string_lossy().to_ascii_uppercase())
                .filter(|n| crate::registry::valid_sid(n));
            let software = volume_of(path).and_then(|volume| software_of(&volume));
            hives.extend(software.clone());
            bins.insert(path.clone(), (sid, software));
        }
        let mut scopes: HashMap<PathBuf, BTreeSet<PathBuf>> = HashMap::new();
        for hive in hives {
            if let Some(volume) = hive.ancestors().nth(4) {
                scopes.entry(volume_scope(volume)).or_default().insert(hive);
            }
        }
        for (path, (sid, software)) in &mut bins {
            if sid.is_none() || software.is_some() {
                continue;
            }
            if let Some(candidates) = volume_of(path)
                .and_then(|volume| scopes.get(&volume_scope(&volume)))
                .filter(|candidates| candidates.len() == 1)
            {
                *software = candidates.iter().next().cloned();
            }
        }
        Users {
            bins,
            profiles: HashMap::new(),
        }
    }

    /// The SOFTWARE hives read.
    fn hives(&self) -> Vec<PathBuf> {
        let hives: BTreeSet<PathBuf> = self
            .bins
            .values()
            .filter_map(|(sid, software)| sid.as_ref().and(software.clone()))
            .collect();
        hives.into_iter().collect()
    }

    fn of(&mut self, path: &Path) -> (Option<String>, Option<String>) {
        let Some((Some(sid), software)) = self.bins.get(path).cloned() else {
            return (None, None);
        };
        let user = software.and_then(|software| {
            self.profiles
                .entry(software)
                .or_insert_with_key(|software| profile_users(software))
                .get(&sid)
                .cloned()
        });
        (Some(sid), user)
    }
}

/// Bound cross-volume profile enrichment to one collected computer. Flat host roots stay
/// separate; C/D drive folders and native VolumeN folders share their containing host.
fn volume_scope(volume: &Path) -> PathBuf {
    let normalize = |path: &Path| path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    if let Some(root) = volume.ancestors().find(|root| {
        std::fs::symlink_metadata(root.join("client_info.json"))
            .is_ok_and(|metadata| metadata.file_type().is_file())
    }) {
        return normalize(root);
    }
    let name = file_name(volume).to_ascii_lowercase();
    let drive = name.strip_prefix("%5c%5c.%5c").unwrap_or(&name);
    let is_drive = drive
        .as_bytes()
        .first()
        .is_some_and(u8::is_ascii_alphabetic)
        && matches!(drive.get(1..), Some("" | ":" | "%3a"));
    let is_volume = name
        .strip_prefix("volume")
        .is_some_and(|number| !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()));
    if (is_drive || is_volume)
        && let Some(parent) = volume.parent()
    {
        // Velociraptor separates auto and NTFS uploads of the same computer.
        if matches!(
            file_name(parent).to_ascii_lowercase().as_str(),
            "auto" | "ntfs"
        ) && let Some(uploads) = parent.parent()
            && file_name(uploads).eq_ignore_ascii_case("uploads")
            && let Some(host) = uploads.parent()
        {
            return normalize(host);
        }
        return normalize(if parent.as_os_str().is_empty() {
            Path::new(".")
        } else {
            parent
        });
    }
    normalize(volume)
}

/// The volume a bin is on: the folder holding `$Recycle.Bin`.
fn volume_of(path: &Path) -> Option<PathBuf> {
    path.ancestors().skip(1).find_map(|dir| {
        let name = dir.file_name()?.to_string_lossy();
        name.eq_ignore_ascii_case(BIN_FOLDER).then(|| {
            dir.parent()
                .filter(|d| !d.as_os_str().is_empty())
                .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
        })
    })
}

/// `Windows\System32\config\SOFTWARE` under `volume`, each name in any case.
fn software_of(volume: &Path) -> Option<PathBuf> {
    let mut at = volume.to_path_buf();
    for name in ["Windows", "System32", "config", "SOFTWARE"] {
        at = std::fs::read_dir(&at)
            .ok()?
            .flatten()
            .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))?
            .path();
    }
    at.is_file().then_some(at)
}

/// SID (upper case) → user: the last folder of each profile's `ProfileImagePath`.
fn profile_users(software: &Path) -> HashMap<String, String> {
    crate::registry::open(software, crate::registry::Logs::NextToIt)
        .ok()
        .filter(|o| o.hive_type == "SOFTWARE")
        .map(|o| registry::software::profile_list(&o.hive))
        .unwrap_or_default()
        .into_iter()
        .filter_map(|(sid, path)| {
            let user = path
                .trim_end_matches(['\\', '/'])
                .rsplit(['\\', '/'])
                .next()?
                .to_owned();
            (!user.is_empty()).then(|| (sid.to_ascii_uppercase(), user))
        })
        .collect()
}

type DirectoryNames = HashMap<String, Vec<PathBuf>>;

fn bin_directory(index: &Path) -> &Path {
    index
        .parent()
        .filter(|dir| !dir.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
}

/// The names in each bin folder, read once, to find items in any case. Preserve case-folded
/// collisions in a copied collection instead of choosing one arbitrarily.
#[derive(Default)]
struct Listings(HashMap<PathBuf, Result<DirectoryNames, String>>);

impl Listings {
    /// The name of the entry beside `index` called `name` in any case.
    fn find(&mut self, index: &Path, name: &str) -> Result<Option<String>, String> {
        match self.names(index)?.get(&name.to_lowercase()) {
            None => Ok(None),
            Some(names) if names.len() == 1 => Ok(names.first().map(|path| file_name(path))),
            Some(_) => Err(format!(
                "Ambiguous recycled content name {name}: multiple case-insensitive matches"
            )),
        }
    }

    fn names(&mut self, index: &Path) -> Result<&DirectoryNames, String> {
        let dir = bin_directory(index).to_path_buf();
        self.0
            .entry(dir)
            .or_insert_with_key(|dir| {
                std::fs::read_dir(dir)
                    .and_then(|entries| {
                        let mut names = DirectoryNames::new();
                        for entry in entries {
                            let entry = entry?;
                            let name = entry.file_name().to_string_lossy().into_owned();
                            // Preserve the native path for overwrite protection. Display strings
                            // can lose bytes on Unix or unpaired UTF-16 surrogates on Windows.
                            names
                                .entry(name.to_lowercase())
                                .or_default()
                                .push(entry.path());
                        }
                        Ok(names)
                    })
                    .map_err(|error| {
                        format!("Could not list bin directory {}: {error}", dir.display())
                    })
            })
            .as_ref()
            .map_err(Clone::clone)
    }
}

/// `$R` payloads, including orphans.
fn is_payload_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    bytes.first() == Some(&b'$')
        && bytes.get(1).is_some_and(|b| b.eq_ignore_ascii_case(&b'R'))
        && is_index_name(&format!("$I{}", &name[2..]))
}

/// `name` beside the file at `path`, written as `path` is.
fn sibling(path: &Path, name: &str) -> String {
    path.parent()
        .filter(|d| !d.as_os_str().is_empty())
        .map_or_else(|| PathBuf::from(name), |d| d.join(name))
        .to_string_lossy()
        .into_owned()
}

// --- output ---------------------------------------------------------------------------------

const CSV_HEADER: &[&str] = &[
    "SourceFile",
    "DeletedTime",
    "OriginalPath",
    "FileSize",
    "User",
    "SID",
    "RecycledFile",
    "RecycledFileFound",
    "Format",
    "FormatVersion",
    "Problems",
];

fn text<T: ToString>(value: Option<T>) -> String {
    value.map(|v| v.to_string()).unwrap_or_default()
}

fn csv_row(item: &Item) -> Vec<String> {
    vec![
        item.source.clone(),
        item.deleted_time(),
        item.original_path.clone(),
        text(item.file_size),
        text(item.user.as_ref()),
        text(item.sid.as_ref()),
        text(item.recycled.as_ref()),
        text(item.recycled_found),
        FORMAT.to_owned(),
        item.version.to_string(),
        item.problems.join("; "),
    ]
}

fn json_record(item: &Item) -> Value {
    let deleted = item.deleted_time();
    json!({
        "SourceFile": item.source,
        "DeletedTime": (!deleted.is_empty()).then_some(deleted),
        "OriginalPath": item.original_path,
        "FileSize": item.file_size,
        "User": item.user,
        "SID": item.sid,
        "RecycledFile": item.recycled,
        "RecycledFileFound": item.recycled_found,
        "Format": FORMAT,
        "FormatVersion": item.version,
        "Problems": item.problems,
    })
}

fn write_records(
    mut w: Box<dyn Write>,
    output_type: RecycleBinOutputType,
    parsed: &[Item],
) -> io::Result<()> {
    if output_type == RecycleBinOutputType::Csv {
        let mut csv = csv::Writer::from_writer(w);
        csv.write_record(crate::output_schema::labels(CSV_HEADER.iter().copied())?)?;
        for item in parsed {
            csv.write_record(csv_row(item))?;
        }
        return csv.flush();
    }
    for item in parsed {
        let v = json_record(item);
        crate::output_schema::write_json(&mut w, &v, output_type == RecycleBinOutputType::Json)?;
        w.write_all(b"\n")?;
    }
    w.flush()
}

fn print_summary(items: &[Item], failed: usize, no_color: bool) {
    p(JunteiColor::Green.rdg(no_color), "Results Summary:", true);
    let mut files = fmt_num(items.len());
    if failed > 0 {
        files.push_str(&format!(" (could not parse: {})", fmt_num(failed)));
    }
    p_label(no_color, "Index files parsed: ", &files);
    p_label(no_color, "Deleted items: ", &fmt_num(items.len()));
    let times: Vec<u64> = items
        .iter()
        .filter(|i| !i.deleted_time().is_empty())
        .map(|i| i.deleted)
        .collect();
    if let (Some(first), Some(last)) = (times.iter().min(), times.iter().max()) {
        p_label(
            no_color,
            "Deletion times: ",
            &format!(
                "{} - {}",
                crate::lnk::filetime(*first),
                crate::lnk::filetime(*last)
            ),
        );
    }
    let mut bins: BTreeMap<String, usize> = BTreeMap::new();
    for item in items {
        let owner = item
            .user
            .clone()
            .or_else(|| item.sid.clone())
            .unwrap_or_else(|| "(no SID)".into());
        *bins.entry(owner).or_default() += 1;
    }
    let mut shown: Vec<String> = bins
        .iter()
        .take(5)
        .map(|(owner, n)| format!("{owner}: {}", fmt_num(*n)))
        .collect();
    if bins.len() > shown.len() {
        shown.push("…".into());
    }
    if !bins.is_empty() {
        p_label(no_color, "Items by user: ", &shown.join(", "));
    }
    let with_name = items.iter().filter(|i| i.recycled.is_some()).count();
    let found = items
        .iter()
        .filter(|i| i.recycled_found == Some(true))
        .count();
    p_label(
        no_color,
        "Deleted content collected ($R files): ",
        &format!("{} of {}", fmt_num(found), fmt_num(with_name)),
    );
    let damaged = items.iter().filter(|i| !i.problems.is_empty()).count();
    p_label(no_color, "With problems: ", &fmt_num(damaged));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn utf16z(text: &str) -> Vec<u8> {
        text.encode_utf16()
            .chain([0])
            .flat_map(u16::to_le_bytes)
            .collect()
    }

    fn i_v1(size: u64, time: u64, path: &str) -> Vec<u8> {
        let mut data = Vec::new();
        data.extend(1u64.to_le_bytes());
        data.extend(size.to_le_bytes());
        data.extend(time.to_le_bytes());
        let mut name = utf16z(path);
        name.resize(V1_PATH_BYTES, 0);
        data.extend(name);
        data
    }

    fn i_v2(size: u64, time: u64, path: &str) -> Vec<u8> {
        let name = utf16z(path);
        let mut data = Vec::new();
        data.extend(2u64.to_le_bytes());
        data.extend(size.to_le_bytes());
        data.extend(time.to_le_bytes());
        data.extend(((name.len() / 2) as u32).to_le_bytes());
        data.extend(name);
        data
    }

    /// 2015-04-04T17:19:52Z
    const TIME: u64 = 130_726_415_920_000_000;

    #[test]
    fn index_names_are_six_characters_after_dollar_i() {
        for name in ["$IKEGS1G", "$IQ7LAXT.png", "$iabc123.tar.gz"] {
            assert!(is_index_name(name), "{name}");
        }
        for name in [
            "$I30",
            "$I30:$INDEX_ALLOCATION",
            "Users_$I30",
            "$IABC12",
            "$IABC1234",
            "$RKEGS1G",
            "INFO2",
            "desktop.ini",
            "$IABC12é",
        ] {
            assert!(!is_index_name(name), "{name}");
        }
    }

    #[test]
    fn version_one_and_two_give_size_time_and_path() {
        let item = parse_i(&i_v1(6455, TIME, r"C:\Users\a\x.png"), "$IQ7LAXT.png").unwrap();
        assert_eq!(
            (item.version, item.file_size, item.deleted_time().as_str()),
            (1, Some(6455), "2015-04-04T17:19:52Z")
        );
        assert_eq!(item.original_path, r"C:\Users\a\x.png");
        assert_eq!(item.recycled_name.as_deref(), Some("$RQ7LAXT.png"));
        assert!(item.problems.is_empty());

        let long = format!(r"C:\{}", "d".repeat(400));
        let item = parse_i(&i_v2(12_884_901_888, TIME, &long), "$IHO61YT").unwrap();
        assert_eq!((item.version, item.file_size), (2, Some(12_884_901_888)));
        assert_eq!(item.original_path, long);
        assert!(item.problems.is_empty(), "{:?}", item.problems);
    }

    #[test]
    fn damaged_i_files_keep_what_can_be_read() {
        // 543 bytes: the size field is 7 bytes long (a Windows Vista quirk).
        let mut quirk = i_v1(0, 0, "");
        quirk.truncate(15);
        quirk.extend(TIME.to_le_bytes());
        let mut name = utf16z(r"C:\Temp\dd.exe");
        name.resize(V1_PATH_BYTES, 0);
        quirk.extend(name);
        assert_eq!(quirk.len(), 543);
        let item = parse_i(&quirk, "$IROMPZ0.exe").unwrap();
        assert_eq!(item.file_size, None);
        assert_eq!(item.deleted_time(), "2015-04-04T17:19:52Z");
        assert_eq!(item.original_path, r"C:\Temp\dd.exe");
        assert!(item.problems[0].starts_with("543 bytes"));

        let mut truncated = i_v2(1, TIME, r"C:\Temp\long name.txt");
        truncated.truncate(40);
        let item = parse_i(&truncated, "$IABCDEF.txt").unwrap();
        assert_eq!(item.original_path, r"C:\Tem");
        assert!(item.problems[0].starts_with("truncated"));

        let mut extra = i_v2(1, TIME, r"C:\a");
        extra.extend([0xAA; 3]);
        let item = parse_i(&extra, "$IABCDEF").unwrap();
        assert_eq!(item.original_path, r"C:\a");
        assert_eq!(item.problems, ["3 bytes after the 5-character path"]);

        let mut bad = i_v2(1, u64::MAX, "");
        bad.truncate(V2_PATH_OFFSET);
        bad.extend([0x00, 0xD8, b'a', 0, 0, 0]);
        bad[I_HEADER..V2_PATH_OFFSET].copy_from_slice(&3u32.to_le_bytes());
        let item = parse_i(&bad, "$IABCDEF").unwrap();
        assert_eq!(item.original_path, "\u{fffd}a");
        assert_eq!(item.deleted_time(), "");
        assert_eq!(item.problems.len(), 2, "{:?}", item.problems);

        assert!(parse_i(&[0u8; 10], "$IABCDEF").is_err());
        let mut three = i_v2(1, TIME, "x");
        three[0] = 3;
        assert!(
            parse_i(&three, "$IABCDEF")
                .unwrap_err()
                .contains("format version 3")
        );
    }

    #[test]
    fn i_files_are_detected_by_name_then_content() {
        let v2 = i_v2(1, TIME, r"C:\a");
        assert!(is_i_file("exported.bin", &v2));
        assert!(is_i_file("exported.bin", &i_v1(1, TIME, "x")));
        assert!(!is_i_file("notes.txt", b"hello world, not an index"));
        assert!(is_i_file("$IABCDEF", b""));
    }

    #[test]
    fn bins_give_volume_and_sid() {
        let path = Path::new("HOST/C/$Recycle.Bin/S-1-5-21-1-2-3-1001/$IABCDEF.txt");
        assert_eq!(volume_of(path), Some(PathBuf::from("HOST/C")));
        assert_eq!(
            volume_of(Path::new("$Recycle.Bin/S-1-5-21-1-2-3-500/$IABCDEF")),
            Some(PathBuf::from("."))
        );
        assert_eq!(volume_of(Path::new("exported/$IABCDEF")), None);
    }
}
