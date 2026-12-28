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

//! Portable read-only VHDX/E01 input. Stage NTFS files in a private workspace because
//! the artifact parsers accept paths, then reuse the ordinary parsing pipeline.
//! No kernel mount, external command, or administrator permission is required.

use super::{ImageProblem, Images, run_evidence, shown};
use crate::cli::AutoParseOptions;
use crate::disk_image::{self, Kind};
use crate::util::{self, error_msg, fmt_num, p, p_label};
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use vhdx_mount::image::{Entry, Image, ROOT_RECORD, ReparsePoint, Stat, Stream};

fn kinds(opts: &AutoParseOptions) -> Vec<Kind> {
    let mut selected = Vec::new();
    if opts.vhdx {
        selected.push(Kind::Vhdx);
    }
    if opts.e01 {
        selected.push(Kind::E01);
    }
    selected
}
fn kinds_name(kinds: &[Kind]) -> String {
    kinds
        .iter()
        .map(|k| k.name())
        .collect::<Vec<_>>()
        .join(" or ")
}
fn selected_name(name: &str, kinds: &[Kind]) -> bool {
    kinds.iter().any(|kind| kind.matches_name(name))
}

fn discover(given: &Path, kinds: &[Kind]) -> io::Result<(Vec<PathBuf>, PathBuf)> {
    if given.is_file() {
        if !selected_name(
            &given.file_name().unwrap_or_default().to_string_lossy(),
            kinds,
        ) {
            return Err(io::Error::other(format!(
                "The input must be a {} image; provide the first segment of a split E01",
                kinds_name(kinds)
            )));
        }
        return Ok((
            vec![given.to_path_buf()],
            given
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or(Path::new("."))
                .to_path_buf(),
        ));
    }
    let mut pending = vec![given.to_path_buf()];
    let mut images = Vec::new();
    let mut seen = HashSet::new();
    while let Some(directory) = pending.pop() {
        crate::interrupt::check()?;
        let entries = match fs::read_dir(&directory) {
            Ok(entries) => entries,
            Err(error) if directory == given => return Err(error),
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            let path = entry.path();
            if kind.is_dir() {
                pending.push(path);
            } else if (kind.is_file() || (kind.is_symlink() && path.is_file()))
                && selected_name(&entry.file_name().to_string_lossy(), kinds)
                && let Ok(canonical) = path.canonicalize()
                && seen.insert(canonical)
            {
                images.push(path);
            }
        }
    }
    images.sort();
    Ok((images, given.to_path_buf()))
}

/// The JSONL destination must never replace an input, including through hard links.
fn protect_images(opts: &AutoParseOptions, images: &[PathBuf]) -> io::Result<()> {
    let output_root = super::absolute_candidate(&opts.output)?;
    for image in images {
        let image = image.canonicalize()?;
        if image != output_root && image.starts_with(&output_root) {
            return Err(io::Error::other(
                "The output directory contains an input image or segment",
            ));
        }
    }
    for output in std::iter::once(&opts.output).chain(opts.json_timeline.iter()) {
        match fs::metadata(output) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e),
            Ok(_) => {}
        }
        for image in images {
            if same_file::is_same_file(output, image)? {
                return Err(io::Error::other(
                    "An output overlaps an input image or segment and cannot be overwritten",
                ));
            }
        }
    }
    Ok(())
}

pub(super) fn run(opts: &AutoParseOptions) -> i32 {
    if let Err(error) = crate::interrupt::install() {
        error_msg(
            opts.common.no_color,
            &format!("Could not install Ctrl+C handler: {error}"),
        );
        return 1;
    }
    let code = run_inner(opts);
    if crate::interrupt::requested() {
        error_msg(opts.common.no_color, "Cancelled.");
        130
    } else {
        code
    }
}

/// Resolve only REG_BINARY drive-letter values from a clean or recovered hive.
/// Ignore device paths and volume names. Preserve conflicting values for the
/// resolver so a corrupt duplicate cannot turn into a unique assignment.
#[derive(Default)]
struct ImageSettings {
    devices: Vec<(char, Vec<u8>)>,
    ca: crate::ese_replay::certsvc::Directories,
}

fn image_settings(image: &Image) -> Result<ImageSettings, String> {
    let Some(raw) = image.windows_system_hive().map_err(|e| e.to_string())? else {
        return Ok(ImageSettings::default());
    };
    drive_records(raw)
}

fn drive_records(raw: vhdx_mount::drives::SystemHive) -> Result<ImageSettings, String> {
    let logs = raw
        .logs
        .into_iter()
        .map(|(name, data)| registry::LogFile { name, data })
        .collect::<Vec<_>>();
    let (hive, recovery) = registry::Hive::open(raw.primary, &logs).map_err(|e| e.to_string())?;
    if recovery.dirty && !recovery.recovered {
        return Err("SYSTEM is dirty and could not be recovered".into());
    }
    let ca = crate::ese_replay::certsvc::directories(&hive).unwrap_or_default();
    let Some(key) = hive.key("MountedDevices") else {
        return Ok(ImageSettings {
            devices: vec![],
            ca,
        });
    };
    let (values, problems) = key.values();
    if !problems.is_empty() || values.len() != key.value_count() as usize {
        return Err("SYSTEM\\MountedDevices has unreadable entries".into());
    }
    let mut devices = Vec::new();
    for v in values {
        let name = v.name();
        let [prefix @ .., letter, b':'] = name.as_bytes() else {
            continue;
        };
        if !prefix.eq_ignore_ascii_case(br"\DosDevices\") || !letter.is_ascii_alphabetic() {
            continue;
        }
        let data = if v.value_type() == registry::ValueType::Binary && matches!(v.size(), 12 | 24) {
            v.data().unwrap_or_default()
        } else {
            Vec::new()
        };
        devices.push((char::from(*letter), data));
    }
    Ok(ImageSettings { devices, ca })
}

fn run_inner(opts: &AutoParseOptions) -> i32 {
    let no_color = opts.common.no_color;
    let kinds = kinds(opts);
    let label = kinds_name(&kinds);
    let (paths, root) = match discover(&opts.directory, &kinds) {
        Ok(found) => found,
        Err(e) => {
            if crate::interrupt::requested() {
                return 130;
            }
            error_msg(
                no_color,
                &format!("Could not search {}: {e}", shown(&opts.directory)),
            );
            return 1;
        }
    };
    if paths.is_empty() {
        error_msg(
            no_color,
            &format!(
                "No {} disk images ({}) were found in {}",
                label,
                kinds
                    .iter()
                    .map(|k| match k {
                        Kind::Vhdx => "*.vhdx",
                        Kind::E01 => "*.E01, *.Ex01",
                    })
                    .collect::<Vec<_>>()
                    .join(", "),
                shown(&opts.directory)
            ),
        );
        return 1;
    }
    if paths.len() != 1 && !opts.map_drive.is_empty() {
        error_msg(
            no_color,
            "--map-drive applies to one image at a time. Select one image with -d.",
        );
        return 1;
    }
    if let Err(error) = super::validate_image_staging(opts) {
        error_msg(no_color, &error.to_string());
        return 1;
    }
    let sources = match paths
        .iter()
        .map(|path| disk_image::source_files(path))
        .collect::<io::Result<Vec<_>>>()
    {
        Ok(groups) => groups.into_iter().flatten().collect::<Vec<_>>(),
        Err(error) => {
            error_msg(no_color, &error.to_string());
            return 1;
        }
    };
    if let Err(e) = protect_images(opts, &sources) {
        error_msg(no_color, &e.to_string());
        return 1;
    }
    if let Err(e) = util::check_output(&opts.output, true, opts.clobber) {
        error_msg(no_color, &e);
        return 1;
    }
    // Prefer the output filesystem to a small RAM-backed system temp volume.
    // Keep the metadata snapshot there even if an explicitly selected staging
    // filesystem fills, so readable inputs can still reach the parsers.
    let output = match super::absolute_candidate(&opts.output) {
        Ok(path) => path,
        Err(error) => {
            error_msg(
                no_color,
                &format!("Could not resolve output directory: {error}"),
            );
            return 1;
        }
    };
    let parent = output.parent().unwrap_or(Path::new("."));
    if let Err(error) = fs::create_dir_all(parent) {
        error_msg(
            no_color,
            &format!("Could not prepare output parent: {error}"),
        );
        return 1;
    }
    let control = match tempfile::Builder::new()
        .prefix(".juntei-image-control-")
        .tempdir_in(parent)
    {
        Ok(control) => control,
        Err(error) => {
            error_msg(
                no_color,
                &format!("Could not create image control workspace: {error}"),
            );
            return 1;
        }
    };
    let staging_parent = opts.temp_dir.as_deref().unwrap_or(parent);
    let base = match tempfile::Builder::new()
        .prefix("juntei-images-")
        .tempdir_in(staging_parent)
    {
        Ok(base) => base,
        Err(e) => {
            error_msg(
                no_color,
                &format!("Could not create a temporary workspace: {e}"),
            );
            return 1;
        }
    };
    // Files are verified in this workspace before their shared placeholders are filled.
    let workspace = match base.path().canonicalize() {
        Ok(path) => path,
        Err(e) => {
            error_msg(
                no_color,
                &format!("Could not create a temporary workspace: {e}"),
            );
            return 1;
        }
    };
    // Keep synthetic streams outside the staged evidence tree. A real file can have
    // the same name, and unrelated parsers must never discover these private copies.
    let scratch = match tempfile::Builder::new()
        .prefix("juntei-streams-")
        .tempdir_in(staging_parent)
    {
        Ok(dir) => dir,
        Err(e) => {
            error_msg(no_color, &format!("Could not prepare index staging: {e}"));
            return 1;
        }
    };
    let mut inputs = Images {
        directory_name: root
            .canonicalize()
            .ok()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
            .unwrap_or_else(|| ".".into()),
        mounts: Vec::new(),
        drives: Vec::new(),
        problems: Vec::new(),
        metadata: crate::image_metadata::Snapshot::default(),
        placeholders: HashMap::new(),
        indexes: Vec::new(),
        sources: crate::image_files::Sources {
            workspace,
            volumes: Vec::new(),
        },
    };
    p_label(
        no_color,
        &format!("{label} images: "),
        &fmt_num(paths.len()),
    );
    let mut used = HashSet::new();
    let mut storage_full = false;
    for path in paths {
        if crate::interrupt::requested() {
            return 130;
        }
        let source = Path::new(".")
            .join(path.strip_prefix(&root).unwrap_or(&path))
            .display()
            .to_string();
        #[cfg(windows)]
        let source = source.replace('\\', "/");
        if storage_full {
            problem(
                &mut inputs,
                &source,
                "",
                "Not staged because the staging filesystem ran out of space".into(),
            );
            continue;
        }
        let folder = util::unique_name(&root, &path, &mut used);
        let point = base.path().join(folder);
        match disk_image::kind(&path) {
            Ok(kind) if kinds.contains(&kind) => {}
            Ok(kind) => {
                problem(
                    &mut inputs,
                    &source,
                    "",
                    format!("Expected {label}, found {}", kind.name()),
                );
                continue;
            }
            Err(error) => {
                problem(&mut inputs, &source, "", error.to_string());
                continue;
            }
        }
        let opened = match disk_image::open(&path) {
            Ok(opened) if kinds.contains(&opened.kind) => opened,
            Ok(opened) => {
                problem(
                    &mut inputs,
                    &source,
                    "",
                    format!("Expected {label}, found {}", opened.kind.name()),
                );
                continue;
            }
            Err(e) => {
                problem(&mut inputs, &source, "", e.to_string());
                continue;
            }
        };
        let initial_warnings = opened.status.warnings();
        for warning in &initial_warnings {
            problem(&mut inputs, &source, "", warning.clone());
        }
        let image_path = match path.canonicalize() {
            Ok(image_path) => image_path,
            Err(e) => {
                problem(&mut inputs, &source, "", e.to_string());
                continue;
            }
        };
        let image = Arc::new(opened.image);
        for e in &image.problems {
            problem(&mut inputs, &source, "", e.clone());
        }
        p(
            None,
            &format!(
                "  {}: reading natively ({} NTFS volume{})",
                source.escape_debug(),
                fmt_num(image.volumes.len()),
                if image.volumes.len() == 1 { "" } else { "s" }
            ),
            true,
        );
        if opened.segments > 1 {
            p(
                None,
                &format!(
                    "    {} segments: {}",
                    opened.kind.name(),
                    fmt_num(opened.segments)
                ),
                true,
            );
        }
        if let Err(e) = fs::create_dir(&point) {
            problem(&mut inputs, &source, "", e.to_string());
            storage_full = e.kind() == io::ErrorKind::StorageFull;
            continue;
        }
        let settings = image_settings(&image).unwrap_or_else(|why| {
            p(
                None,
                &format!(
                    "  {}: automatic drive mapping unavailable ({}). Use --map-drive for known assignments.",
                    source.escape_debug(), why.escape_debug()
                ),
                true,
            );
            ImageSettings::default()
        });
        let letters = match image.drive_letters(
            settings
                .devices
                .iter()
                .map(|(letter, bytes)| (*letter, bytes.as_slice())),
            &opts.map_drive,
        ) {
            Ok(letters) => letters,
            Err(error) => {
                error_msg(
                    no_color,
                    &format!("Invalid --map-drive assignment: {error}"),
                );
                return 1;
            }
        };
        // Name staging folders after verified letters so existing NTDS and
        // persistence resolvers can distinguish identical paths on other disks.
        for (index, drive) in letters.into_iter().enumerate() {
            let volume = format!("Volume-{}", index + 1);
            let offset_bytes = image.volumes[index].start;
            // Show every volume, even a single one, so --map-drive can name it by its offset.
            let assignment = drive.map_or_else(
                || "unassigned".to_owned(),
                |d| format!("{}: ({})", d.letter(), d.source()),
            );
            p(
                None,
                &format!("    {volume} at byte {offset_bytes}: {assignment}"),
                true,
            );
            let ca_folder = settings.ca.image_folder(drive.as_ref().map(|d| d.letter()));
            let volume_root = if let Some(drive) = drive {
                inputs.drives.push(super::ImageDriveMapping {
                    image: source.clone(),
                    volume,
                    offset_bytes,
                    drive_letter: drive.letter(),
                    source: drive.source(),
                });
                point.join(drive.letter().to_string())
            } else if image.volumes.len() == 1 {
                point.clone()
            } else {
                point.join(format!("Volume{}", index + 1))
            };
            if let Err(e) = stage_volume(
                &image,
                index,
                &image_path,
                &volume_root,
                scratch.path(),
                opts.image_layout,
                &source,
                &point,
                ca_folder.as_deref(),
                &mut inputs,
            ) {
                if e.kind() == io::ErrorKind::Interrupted {
                    return 130;
                }
                if e.kind() == io::ErrorKind::StorageFull {
                    storage_full = true;
                    break;
                }
                problem(&mut inputs, &source, "", e.to_string());
            }
        }
        // Reader findings append as chunks are read. Keep distinct findings
        // with identical text, without re-reporting the opening snapshot.
        for warning in opened
            .status
            .warnings()
            .into_iter()
            .skip(initial_warnings.len())
        {
            problem(&mut inputs, &source, "", warning);
        }
        // Discovery canonicalizes its root. macOS resolves /var to /private/var
        // and Windows adds a verbatim prefix; provenance must use that same
        // spelling rather than the temporary directory's original alias.
        match point.canonicalize() {
            Ok(point) => inputs.mounts.push((point, source)),
            Err(error) => problem(&mut inputs, &source, "", error.to_string()),
        }
    }
    for entry in &inputs.problems {
        let location = if entry.path.is_empty() {
            entry.image.clone()
        } else {
            format!("{}!/{}", entry.image, entry.path)
        };
        error_msg(
            no_color,
            &format!(
                "Could not read {}: {}",
                location.escape_debug(),
                entry.error.escape_debug()
            ),
        );
    }
    if inputs.mounts.is_empty() {
        return 1;
    }
    let incomplete = !inputs.problems.is_empty();
    let mut inner = opts.clone();
    inner.directory = base.path().to_path_buf();
    inner.vhdx = false;
    inner.e01 = false;
    if crate::interrupt::requested() {
        return 130;
    }
    let metadata_path = control.path().join("SourceMetadata.json");
    if let Err(error) = super::write_pretty_json(&metadata_path, &inputs.metadata) {
        error_msg(
            no_color,
            &format!("Could not preserve original image metadata: {error}"),
        );
        return 1;
    }
    inner.image_source_metadata = Some(metadata_path);
    if !inputs.indexes.is_empty() {
        let path = control.path().join("ImageIndexes.json");
        if let Err(error) = super::write_pretty_json(&path, &inputs.indexes) {
            error_msg(
                no_color,
                &format!("Could not record image index sources: {error}"),
            );
            return 1;
        }
        inner.image_indexes = Some(path);
    }
    let sources_path = control.path().join("ImageFiles.json");
    if let Err(error) = super::write_pretty_json(&sources_path, &inputs.sources) {
        error_msg(
            no_color,
            &format!("Could not record the image file sources: {error}"),
        );
        return 1;
    }
    inner.image_files = Some(sources_path);
    let code = run_evidence(&inner, Some(&inputs)).max(i32::from(incomplete));
    if crate::interrupt::requested() {
        return 130;
    }
    if incomplete {
        error_msg(
            no_color,
            &format!(
                "Incomplete {} input: {} read problem(s). Readable results were retained.",
                label,
                inputs.problems.len()
            ),
        );
    }
    // TempDir owns only this run's private copies, never the source evidence.
    if let Err(e) = base.close() {
        error_msg(
            no_color,
            &format!("Could not remove the temporary workspace: {e}"),
        );
        return 1;
    }
    code
}

fn problem(inputs: &mut Images, image: &str, path: &str, error: String) {
    inputs.problems.push(ImageProblem {
        image: image.into(),
        path: path.into(),
        error,
    });
}

/// Refuse names that escape the private tree or alias a Windows device/path.
/// Use the same rules on every OS rather than silently rename evidence.
fn safe_name(name: &str) -> bool {
    if name.is_empty()
        || name == "."
        || name == ".."
        || name.ends_with(['.', ' '])
        || name.chars().any(|c| {
            c.is_control() || matches!(c, '/' | '\\' | ':' | '<' | '>' | '"' | '|' | '?' | '*')
        })
    {
        return false;
    }
    let stem = name
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end()
        .to_uppercase();
    if matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CLOCK$" | "CONIN$" | "CONOUT$"
    ) {
        return false;
    }
    if let Some(number) = stem
        .strip_prefix("COM")
        .or_else(|| stem.strip_prefix("LPT"))
        && matches!(
            number,
            "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
        )
    {
        return false;
    }
    true
}

/// Files the parsers choose by name.
fn named_input(name: &str) -> bool {
    super::NAMED_INPUTS.iter().any(|(_, matches)| matches(name))
        || crate::i30::is_i30_name(name)
        || crate::mft::is_mft_name(name)
        || crate::usn_journal::is_journal_name(name)
        || crate::logfile::is_logfile_name(name)
        // Host discovery and persistence-hunter read a collection's client information.
        || name.eq_ignore_ascii_case("client_info.json")
}

/// The longest prefix [`content_input`] inspects.
const HEAD_BYTES: u64 = 4096;
const _: () = assert!(crate::firewall::HEAD_BYTES as u64 == HEAD_BYTES);

/// Files the parsers recognize by content wherever they are: registry hives, `$I30` files,
/// `$Boot` copies, `$SDS` streams and Windows Firewall logs at a configured path.
fn content_input(name: &str, head: &[u8]) -> bool {
    crate::registry::is_hive_head(name, head)
        || crate::i30::is_i30_head(head)
        || crate::boot::is_boot_head(head)
        || crate::secure_sds::is_sds_head(head)
        || crate::firewall::is_staged_head(name, head)
}

/// Files read together with a selected file beside them: registry transaction logs, and
/// SQLite write-ahead logs and journals. The log stream files of an ESE database
/// ([`crate::ese_replay::is_log_name`]) are copied beside a copied ESE database.
const COMPANION_SUFFIXES: [&str; 6] = [".log", ".log1", ".log2", "-wal", "-journal", "-shm"];

/// Whether a file is read together with a copied file beside it (`copied`: lower-case names).
fn is_companion(name: &str, copied: &HashSet<String>) -> bool {
    let lower = name.to_lowercase();
    COMPANION_SUFFIXES.iter().any(|suffix| {
        lower
            .strip_suffix(suffix)
            .is_some_and(|base| copied.contains(base))
    })
}

/// Whether a file not selected by itself is copied for a copied file beside it (`copied`:
/// lower-case names): a companion ([`is_companion`]), or a file of an ESE log stream beside an
/// ESE database, so that a dirty database is read with its transaction logs and checkpoint.
fn copied_with(name: &str, copied: &HashSet<String>) -> bool {
    is_companion(name, copied)
        || (copied.contains("objects.data") && crate::wmi_repository::repository_file(name))
        || (crate::ese_replay::is_log_name(name)
            && copied.iter().any(|copied| {
                crate::ese_replay::is_database_name(copied) || crate::certlog::is_edb_name(copied)
            }))
}

/// A Defender quarantine folder holds `Entries`, `ResourceData` and `Resources`. The parser
/// recognizes it by its entries' content, so copy all three wherever an `Entries` folder is.
const QUARANTINE_FOLDERS: [&str; 3] = ["Entries", "ResourceData", "Resources"];

/// How to stage an image entry. Never create links in the workspace.
enum Plan {
    Directory,
    Copy,
    /// An empty file with the original's timestamps.
    Placeholder(Stat),
}

fn plan(
    image: &Arc<Image>,
    volume: usize,
    entry: &Entry,
    copy_all: bool,
    parent: &Path,
) -> io::Result<Option<Plan>> {
    let vol = &image.volumes[volume];
    let stat = vol.stat(entry.record)?;
    if stat.directory != entry.directory {
        return Err(io::Error::other(
            "NTFS directory entry and record disagree on file type",
        ));
    }
    // Inspect the tag before selecting by name. A local WOF stream, or another provider's
    // data that is all on the volume (a downloaded OneDrive file or a OneDrive folder), is
    // read as it is. No provider is called and no link target is followed.
    let local = if stat.reparse_point {
        match vol.reparse_point(entry.record)? {
            Some(ReparsePoint::LocalData(_)) => true,
            Some(ReparsePoint::Wof(_)) if !stat.directory => true,
            // An execution alias has no file bytes.
            Some(ReparsePoint::AppExecLink(_)) if !stat.directory => return Ok(None),
            // Junctions, symbolic links and mount points stand for another path.
            _ if stat.directory => return Ok(None),
            // A link or an online-only file has no local data.
            _ => false,
        }
    } else {
        true
    };
    if stat.directory {
        return Ok(Some(Plan::Directory));
    }
    let selected = copy_all
        || named_input(&entry.name)
        || crate::group_policy::is_policy_file(&parent.join(&entry.name))
        || crate::iis::is_log_path(&parent.join(&entry.name))
        // Apache, Nginx and Tomcat access logs by name in the servers' folders. Others are
        // recognized by their first lines below.
        || crate::web_access_logs::is_log_path(&parent.join(&entry.name))
        // `*_history.txt` is PowerShell's only in a PSReadLine folder.
        || crate::powershell_history::is_history_path(&parent.join(&entry.name))
        // PowerShell transcripts, by name, in any folder.
        || crate::powershell_transcript::is_transcript_path(&parent.join(&entry.name))
        // Unix shell and REPL histories, by name, in a profile or WSL home folder.
        || crate::shell_history::is_history_path(&parent.join(&entry.name))
        // Remote access logs and configuration, by name and folder.
        || crate::remote_access::is_log_path(&parent.join(&entry.name))
        // The Program Compatibility Assistant's logs, by name.
        || crate::pca::is_log_path(&parent.join(&entry.name))
        // The .NET Framework's usage logs: every .log file in a CLR_*\UsageLogs folder.
        || crate::clr_usage_logs::is_log_path(&parent.join(&entry.name))
        // CryptoAPI's URL cache: every MetaData and Content file of a CryptnetUrlCache folder.
        || crate::cryptnet_url_cache::is_cache_path(&parent.join(&entry.name))
        // An AD CS CA database and its transaction logs and checkpoint, in a CertLog folder.
        || crate::certlog::is_staged_path(&parent.join(&entry.name))
        // Task Scheduler task definitions: every file below Windows\System32\Tasks, and the
        // .job files in Windows\Tasks.
        || crate::scheduled_tasks::is_task_path(&parent.join(&entry.name))
        // Defender's detection history files are small, and recognized by their content.
        || crate::defender_history::is_history_path(&parent.join(&entry.name))
        // Defender's protection and detection logs, by name.
        || crate::defender_logs::is_log_path(&parent.join(&entry.name))
        // DPAPI master keys, CREDHIST, Credential Manager and vault files, Wi-Fi profiles and
        // Chromium Local State files, by name and folder. SYSTEM and SECURITY (for
        // DPAPI_SYSTEM) are hives, copied by their header below.
        || crate::dpapi::is_staged_path(&parent.join(&entry.name))
        // Windows Firewall logs by Windows' names; logs at another path by their header.
        || crate::firewall::is_log_path(&parent.join(&entry.name))
        // Windows 11 Notepad's tab and window files, by name, in TabState and WindowState.
        || crate::notepad_tabs::is_state_path(&parent.join(&entry.name));
    if !local {
        // Keep the name and times. Report the file only when a parser would have read it.
        return if selected {
            Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "NTFS reparse point without local file data. No link target was followed.",
            ))
        } else {
            Ok(Some(Plan::Placeholder(stat)))
        };
    }
    if selected {
        return Ok(Some(Plan::Copy));
    }
    if stat.size > 0 {
        let mut head = Vec::new();
        let mut reader = image.file_reader(volume, entry.record)?;
        reader.by_ref().take(HEAD_BYTES).read_to_end(&mut head)?;
        if content_input(&entry.name, &head)
            || crate::ese_replay::is_ntds_log_head(&entry.name, &head)
            || (crate::iis::is_w3c_head(&entry.name, &head)
                && !crate::iis::in_non_web_folder(&parent.join(&entry.name)))
            || crate::web_access_logs::is_log_head(&entry.name, &head, stat.size <= HEAD_BYTES)
            || crate::certlog::image_catalog(&entry.name, head, reader)?
        {
            return Ok(Some(Plan::Copy));
        }
    }
    Ok(Some(Plan::Placeholder(stat)))
}

/// Stage one NTFS volume. Copy the files the parsers can read, and make every other file an
/// empty placeholder with the original's timestamps: host discovery, paths and existence checks
/// still see the whole filesystem, without the disk space of programs, documents and caches.
/// persistence-hunter reads a placeholder's content from the image when it needs it. Native
/// index streams are kept in a separate private directory and passed only to the I30 parser.
#[allow(clippy::too_many_arguments)]
fn stage_volume(
    image: &Arc<Image>,
    volume: usize,
    image_path: &Path,
    root: &Path,
    scratch: &Path,
    layout: crate::cli::ImageLayout,
    source: &str,
    point: &Path,
    ca_folder: Option<&Path>,
    inputs: &mut Images,
) -> io::Result<()> {
    if let Err(error) = fs::create_dir_all(root) {
        problem(inputs, source, "", error.to_string());
        if error.kind() == io::ErrorKind::StorageFull {
            return Err(error);
        }
        return Ok(());
    }
    let canonical_root = match root.canonicalize() {
        Ok(path) => path,
        Err(error) => {
            problem(inputs, source, "", error.to_string());
            return Ok(());
        }
    };
    inputs
        .sources
        .volumes
        .push(crate::image_files::VolumeSource {
            root: canonical_root.clone(),
            image: image_path.to_path_buf(),
            source: source.to_string(),
            path_prefix: root
                .strip_prefix(point)
                .unwrap_or(Path::new(""))
                .to_path_buf(),
            volume,
        });
    // A directory record, its staged directory, and whether to copy every file under it.
    let mut pending = vec![(ROOT_RECORD, root.to_path_buf(), false)];
    let mut visited = HashSet::new();
    let mut native_indexes = layout == crate::cli::ImageLayout::Disk;
    // Each record's first staged path, and whether that path holds its content.
    let mut files: HashMap<u64, (PathBuf, bool)> = HashMap::new();
    while let Some((record, directory, copy_all)) = pending.pop() {
        crate::interrupt::check()?;
        let display = directory
            .strip_prefix(point)
            .unwrap_or(&directory)
            .to_string_lossy()
            .replace('\\', "/");
        if !visited.insert(record) {
            problem(
                inputs,
                source,
                &display,
                "Directory record repeats; traversal stopped".into(),
            );
            continue;
        }
        // A directory that can't be listed still has its index staged: a damaged index is what
        // `parse-ntfs i30` reads its INDX records for.
        let entries = match image.volumes[volume].list(record) {
            Ok(entries) => entries,
            Err(e) => {
                problem(inputs, source, &display, e.to_string());
                Arc::default()
            }
        };
        if record == ROOT_RECORD && layout == crate::cli::ImageLayout::Auto {
            // A Windows folder below C/, uploads/ or a host folder belongs to a logical
            // collection. Its NTFS indexes describe the collector's output filesystem.
            native_indexes = entries
                .iter()
                .any(|e| e.directory && e.name.eq_ignore_ascii_case("Windows"))
                && !entries.iter().any(|e| {
                    ["Run.json", "Seal.json", "client_info.json", "uploads"]
                        .iter()
                        .any(|n| e.name.eq_ignore_ascii_case(n))
                });
        }
        let mut names = HashSet::new();
        // Decide every file first. A companion depends on the files beside it.
        let mut accepted = Vec::with_capacity(entries.len());
        let registered_ca = ca_folder.is_some_and(|folder| {
            directory.strip_prefix(root).is_ok_and(|relative| {
                relative
                    .as_os_str()
                    .eq_ignore_ascii_case(folder.as_os_str())
            })
        });
        for entry in entries.iter() {
            crate::interrupt::check()?;
            let relative = format!("{display}/{}", entry.name)
                .trim_start_matches('/')
                .to_string();
            if !safe_name(&entry.name) || !names.insert(entry.name.to_lowercase()) {
                problem(
                    inputs,
                    source,
                    &relative,
                    "Unsafe or ambiguous filename; it was not copied".into(),
                );
                continue;
            }
            let ca_db =
                registered_ca && !entry.directory && crate::certlog::is_edb_name(&entry.name);
            match plan(image, volume, entry, copy_all || ca_db, &directory) {
                Ok(Some(selection)) => accepted.push((entry, relative, selection)),
                Ok(None) => continue,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => return Err(e),
                Err(e) => problem(inputs, source, &relative, e.to_string()),
            }
        }
        let copied: HashSet<String> = accepted
            .iter()
            .filter(|(_, _, plan)| matches!(plan, Plan::Copy))
            .map(|(entry, _, _)| entry.name.to_lowercase())
            .collect();
        for (entry, _, plan) in &mut accepted {
            if matches!(plan, Plan::Placeholder(_)) && copied_with(&entry.name, &copied) {
                *plan = Plan::Copy;
            }
        }
        let quarantine = accepted.iter().any(|(e, _, plan)| {
            matches!(plan, Plan::Directory) && e.name.eq_ignore_ascii_case("Entries")
        });
        let policy_dir = directory
            .strip_prefix(root)
            .is_ok_and(inventoried_by_gpo_analysis);
        for (entry, relative, plan) in accepted {
            crate::interrupt::check()?;
            let output = directory.join(&entry.name);
            // Preserve NTFS file identity so hive deduplication behaves as it does when the
            // image is exposed through FUSE.
            let first = files.get(&entry.record).cloned();
            let result = match (&plan, &first) {
                (Plan::Directory, _) => {
                    match fs::create_dir(&output) {
                        Ok(()) => {
                            let all = copy_all
                                || (quarantine
                                    && QUARANTINE_FOLDERS
                                        .iter()
                                        .any(|name| entry.name.eq_ignore_ascii_case(name)));
                            pending.push((entry.record, output, all));
                        }
                        Err(e) => {
                            problem(inputs, source, &relative, e.to_string());
                            if e.kind() == io::ErrorKind::StorageFull {
                                return Err(e);
                            }
                        }
                    }
                    continue;
                }
                (Plan::Copy, Some((first, true))) | (Plan::Placeholder(_), Some((first, _))) => {
                    fs::hard_link(first, &output).map(|()| None)
                }
                (Plan::Copy, Some((first, false))) => {
                    // A different name may have been staged as a placeholder first. Fill that
                    // inode before linking the selected name; replacing it detaches older names.
                    stage_linked_file(image, volume, entry.record, first, &output, scratch)
                }
                (Plan::Copy, None) => stage_file(image, volume, entry.record, &output, scratch),
                (Plan::Placeholder(stat), None) => placeholder(&output, stat),
            };
            match result {
                Ok(time_error) => {
                    if let Some(error) = time_error {
                        problem(inputs, source, &relative, error);
                    }
                    let has_content =
                        matches!(plan, Plan::Copy) || first.as_ref().is_some_and(|(_, c)| *c);
                    if let Plan::Placeholder(stat) = &plan
                        && !has_content
                        && stat.size > 0
                        && let Ok(within) = output.strip_prefix(root)
                    {
                        inputs
                            .placeholders
                            .insert(canonical_root.join(within), stat.size);
                    }
                    // The parsers that report a source file's own times read them from here,
                    // never from the staged copy.
                    if policy_dir
                        || (entry
                            .name
                            .get(..3)
                            .is_some_and(|s| s.eq_ignore_ascii_case("edb"))
                            && crate::ese_replay::is_log_name(&entry.name))
                        || has_content
                            && (crate::lnk::is_lnk_name(&entry.name)
                                || crate::jump_lists::is_jump_list_name(&entry.name)
                                || crate::powershell_history::is_history_path(&output))
                    {
                        let result = image.volumes[volume].stat(entry.record).and_then(|stat| {
                            inputs
                                .metadata
                                .insert(&output, [stat.created.0, stat.modified.0, stat.accessed.0])
                        });
                        if let Err(error) = result {
                            problem(
                                inputs,
                                source,
                                &relative,
                                format!("Original image metadata is unavailable: {error}"),
                            );
                        }
                    }
                    if first.is_none() || (has_content && !first.as_ref().is_some_and(|f| f.1)) {
                        files.insert(entry.record, (output, has_content));
                    }
                }
                Err(e) => {
                    if e.kind() == io::ErrorKind::Interrupted {
                        return Err(e);
                    }
                    problem(inputs, source, &relative, e.to_string());
                    if e.kind() == io::ErrorKind::StorageFull {
                        return Err(e);
                    }
                }
            }
        }
        if native_indexes {
            crate::interrupt::check()?;
            let index = Stream::IndexAllocation(I30.into());
            let relative = format!("{display}:{index}");
            if let Err(e) = stage_index(
                image, volume, record, &directory, scratch, inputs, source, &relative,
            ) {
                problem(inputs, source, &relative, e.to_string());
                if matches!(
                    e.kind(),
                    io::ErrorKind::StorageFull | io::ErrorKind::Interrupted
                ) {
                    return Err(e);
                }
            }
        }
    }
    Ok(())
}

const I30: &str = "$I30";

#[allow(clippy::too_many_arguments)]
fn stage_index(
    image: &Arc<Image>,
    volume: usize,
    record: u64,
    directory: &Path,
    scratch: &Path,
    inputs: &mut Images,
    source: &str,
    relative: &str,
) -> io::Result<()> {
    let stream = Stream::IndexAllocation(I30.into());
    let Some(temp) = crate::image_files::copy_stream(image, volume, record, &stream, scratch)?
    else {
        return Ok(());
    };
    let size = temp.as_file().metadata()?.len();
    let bitmap = match image.volumes[volume].index_allocation_bitmap(record, I30, size) {
        Ok(map) => Some(map),
        Err(error) => {
            problem(inputs, source, relative, error.to_string());
            None
        }
    };
    let directory = directory.canonicalize()?;
    let file = temp.path().canonicalize()?;
    temp.keep().map_err(|e| e.error)?;
    inputs.indexes.push(crate::i30::NativeIndex {
        directory,
        file,
        size,
        bitmap,
    });
    Ok(())
}

fn stage_file(
    image: &Arc<Image>,
    volume: usize,
    record: u64,
    output: &Path,
    scratch: &Path,
) -> io::Result<Option<String>> {
    let stat = image.volumes[volume].stat(record)?;
    let (temporary, time_error) =
        crate::image_files::copy_record(image, volume, record, &stat, scratch)?;
    temporary.persist_noclobber(output).map_err(|e| e.error)?;
    Ok(time_error)
}

fn stage_linked_file(
    image: &Arc<Image>,
    volume: usize,
    record: u64,
    first: &Path,
    output: &Path,
    scratch: &Path,
) -> io::Result<Option<String>> {
    let stat = image.volumes[volume].stat(record)?;
    let (mut temporary, time_error) =
        crate::image_files::copy_record(image, volume, record, &stat, scratch)?;
    let mut file = fs::OpenOptions::new().write(true).open(first)?;
    let filled_time_error = crate::image_files::fill_placeholder(&mut temporary, &mut file, &stat)?;
    fs::hard_link(first, output)?;
    Ok(time_error.or(filled_time_error))
}

/// An empty file standing in for one that was not copied, with its timestamps.
fn placeholder(output: &Path, stat: &Stat) -> io::Result<Option<String>> {
    let file = File::create_new(output)?;
    Ok(crate::image_files::set_times(&file, stat)
        .err()
        .map(|error| format!("Its filesystem timestamps could not be preserved: {error}")))
}

/// GPO analysis inventories every file, such as a startup script, of SYSVOL, of a
/// host's cached `Policies` tree and of its local policy (`System32\GroupPolicy` and
/// `System32\GroupPolicyUsers`), even before copying them. Record their own times.
fn inventoried_by_gpo_analysis(relative: &Path) -> bool {
    let names: Vec<_> = relative.components().map(|c| c.as_os_str()).collect();
    names
        .iter()
        .any(|name| name.eq_ignore_ascii_case("Policies"))
        || names.windows(2).any(|pair| {
            pair[0].eq_ignore_ascii_case("System32")
                && (pair[1].eq_ignore_ascii_case("GroupPolicy")
                    || pair[1].eq_ignore_ascii_case("GroupPolicyUsers"))
        })
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    #[test]
    fn mounted_devices_accepts_only_binary_dos_drive_ids() {
        use crate::persistence_hunter::checks::registry_tests::{Builder, Node};
        let mut tree = Node::default();
        let key = "MountedDevices";
        tree.put(key, r"\dosdevices\c:", 3, vec![1; 12]);
        tree.put(key, r"\DosDevices\D:", 3, vec![2; 24]);
        tree.put(key, r"\DosDevices\E:", 1, vec![3; 12]);
        tree.put(key, r"\DosDevices\F:", 3, vec![4; 8]);
        tree.put(key, r"\??\Volume{test}", 3, vec![5; 12]);
        tree.put(key, r"\DosDevices\AB:", 3, vec![6; 12]);
        let mut records = drive_records(vhdx_mount::drives::SystemHive {
            primary: Builder::new().hive(&tree, "SYSTEM"),
            logs: vec![],
        })
        .unwrap()
        .devices;
        records.sort_by_key(|(letter, _)| letter.to_ascii_uppercase());
        // Keep invalid records as empty entries so duplicate letters are still ambiguous.
        assert_eq!(
            records,
            [
                ('c', vec![1; 12]),
                ('D', vec![2; 24]),
                ('E', vec![]),
                ('F', vec![])
            ]
        );
    }

    #[test]
    fn portable_names_do_not_escape_or_alias_devices() {
        for name in [
            "",
            ".",
            "..",
            "../outside",
            "a/b",
            "a\\b",
            "C:foo",
            "CON",
            "nul.txt",
            "COM1.log",
            "LPT²",
            "x.",
            "x ",
            "a:stream",
            "a?",
            "a\0",
        ] {
            assert!(!safe_name(name), "{name:?}");
        }
        for name in [
            "SYSTEM",
            "$MFT",
            "日本語.pf",
            "x%3Ay",
            "CONTEXT.txt",
            "COM10",
        ] {
            assert!(safe_name(name), "{name:?}");
        }
    }

    #[test]
    fn parser_inputs_are_chosen_by_name_content_and_neighbor() {
        for name in [
            "SYSTEM",
            "Amcache.hve",
            "CMD.EXE-6D6290C5.pf",
            "SRUDB.dat",
            "Current.mdb",
            "History",
            "WebCacheV01.dat",
            "ActivitiesCache.db",
            "CapabilityAccessManager.db",
            "CapabilityConsentStorage.db",
            "EventTranscript.db",
            "wpndatabase.db",
            "Notes.lnk",
            "5f7b5f1e01b83767.automaticDestinations-ms",
            "mail.pst",
            "$MFT",
            "$J",
            "$LogFile",
            "$Boot",
            "$Secure_$SDS",
            "Users_$I30",
            "client_info.json",
            // gpo-analysis and ntds copy the database; its logs and SYSVOL are read on demand
            "ntds.dit",
            "NTDS.DIT",
            // Windows Search: the ESE index, and the SQLite databases of Windows 11 22H2 and later
            "Windows.edb",
            "Windows.db",
            "Windows-gather.db",
            "Windows-usn.db",
        ] {
            assert!(named_input(name), "{name}");
        }
        for name in [
            "notepad.exe",
            "SYSTEM.LOG1",
            "report.docx",
            "pagefile.sys",
            "System.evtx",
        ] {
            assert!(!named_input(name), "{name}");
        }

        let mut hive = vec![0u8; 4096];
        hive[..4].copy_from_slice(b"regf");
        assert!(content_input("NTUSER.DAT", &hive));
        assert!(content_input("renamed-export.bin", &hive));
        // A transaction log starts like its hive; it is copied beside the hive instead.
        assert!(!content_input("NTUSER.DAT.LOG1", &hive));
        let mut indx = vec![0u8; 4096];
        indx[..4].copy_from_slice(b"INDX");
        assert!(content_input("Users_index", &indx));
        let mut boot = vec![0u8; 512];
        boot[3..11].copy_from_slice(b"NTFS    ");
        boot[510..].copy_from_slice(&[0x55, 0xaa]);
        assert!(content_input("volume.img", &boot));
        assert!(!content_input("volume.img", &boot[..511]));
        for head in [&[][..], b"MZ\x90\x00", &[0u8; 4096]] {
            assert!(!content_input("file.bin", head));
        }
        // A Windows Firewall log at a configured path, and its rotated copy.
        let firewall =
            b"#Version: 1.5\r\n#Software: Microsoft Windows Firewall\r\n#Time Format: Local\r\n";
        assert!(content_input("domainfw.log", firewall));
        assert!(content_input("domainfw.log.old", firewall));
        assert!(!content_input("firewall.bin", firewall));

        let copied: HashSet<String> = [
            "ntuser.dat",
            "history",
            "windows.db",
            "windows-gather.db",
            "windows-usn.db",
        ]
        .map(String::from)
        .into();
        for name in [
            "NTUSER.DAT.LOG1",
            "ntuser.dat.LOG2",
            "NTUSER.DAT.LOG",
            "History-wal",
            "History-journal",
            "Windows.db-wal",
            "Windows.db-shm",
            "Windows-gather.db-wal",
            "Windows-gather.db-shm",
            "Windows-usn.db-wal",
            "Windows-usn.db-shm",
        ] {
            assert!(is_companion(name, &copied), "{name}");
        }
        for name in ["other.LOG1", "setupapi.log", "History", "Historywal"] {
            assert!(!is_companion(name, &copied), "{name}");
        }
    }

    #[test]
    fn ese_log_streams_are_copied_beside_ese_databases() {
        for database in [
            "srudb.dat",
            "webcachev01.dat",
            "windows.edb",
            "current.mdb",
            "systemidentity.mdb",
            "ntds.dit",
            "qmgr.db",
        ] {
            let copied = HashSet::from([database.to_string()]);
            for name in [
                "SRU.log",
                "SRU00059.log",
                "SRU.chk",
                "SRUres00001.jrs",
                "V01.log",
                "V010000A.log",
                "V01.chk",
                "MSS00012.log",
                "edb.jtx",
                "edb0000A.JTX",
                "edb.jcp",
                "Svc.chk",
                "edb.log",
            ] {
                assert!(copied_with(name, &copied), "{name} beside {database}");
            }
            for name in ["setupapi.dev.log", "WindowsUpdate.log", "SRUDB.jfm"] {
                assert!(!copied_with(name, &copied), "{name} beside {database}");
            }
        }
        // Not beside a database the parsers read.
        let copied = HashSet::from(["ntuser.dat".to_string()]);
        for name in ["SRU.log", "edb.chk", "V01.log"] {
            assert!(!copied_with(name, &copied), "{name}");
        }
        assert!(!copied_with("SRU.log", &HashSet::new()));
    }

    #[test]
    fn activities_cache_companions_require_their_database() {
        let copied = HashSet::from(["activitiescache.db".to_string()]);
        for suffix in ["wal", "shm", "journal"] {
            let name = format!("ActivitiesCache.db-{suffix}");
            assert!(is_companion(&name, &copied));
            assert!(!is_companion(&name, &HashSet::new()));
        }
    }

    #[test]
    fn capability_access_and_event_transcript_companions_require_their_database() {
        let copied = HashSet::from([
            "capabilityaccessmanager.db".to_string(),
            "capabilityconsentstorage.db".to_string(),
            "eventtranscript.db".to_string(),
        ]);
        for name in [
            "CapabilityAccessManager.db-wal",
            "CapabilityAccessManager.db-shm",
            "CapabilityConsentStorage.db-wal",
            "CapabilityConsentStorage.db-shm",
            "EventTranscript.db-wal",
            "EventTranscript.db-shm",
        ] {
            assert!(is_companion(name, &copied), "{name}");
            assert!(!is_companion(name, &HashSet::new()), "{name}");
        }
    }

    #[test]
    fn notification_database_companions_require_their_database() {
        let copied = HashSet::from(["wpndatabase.db".to_string()]);
        for suffix in ["wal", "shm"] {
            let name = format!("wpndatabase.db-{suffix}");
            assert!(is_companion(&name, &copied));
            assert!(!is_companion(&name, &HashSet::new()));
        }
        // The service's other files in the folder are not read
        for name in ["WPNPRMRY.tmp", "appdb.dat"] {
            assert!(!named_input(name), "{name}");
            assert!(!is_companion(name, &copied), "{name}");
        }
    }

    #[test]
    fn group_policy_stages_local_domain_and_preference_files_but_not_unrelated_xml() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let root = tempfile::tempdir().unwrap();
        let image_path = root.path().join("sample.vhdx");
        let gz = File::open(repo.join("test_files/vhdx/sample.vhdx.gz")).unwrap();
        io::copy(
            &mut flate2::read::GzDecoder::new(gz),
            &mut File::create(&image_path).unwrap(),
        )
        .unwrap();
        let image = Arc::new(Image::open(&image_path).unwrap());
        let mut record = ROOT_RECORD;
        let mut entry = None;
        for name in ["C", "Users", "sample", "Data", "small.txt"] {
            let next = image.volumes[0].lookup(record, name).unwrap().unwrap();
            record = next.record;
            entry = Some(next);
        }
        let mut entry = entry.unwrap();
        for (name, parent) in [
            ("Registry.pol", "C/Windows/System32/GroupPolicy/Machine"),
            (
                "scripts.ini",
                "C/Windows/SYSVOL/domain/Policies/{GUID}/Machine/Scripts",
            ),
            (
                "Drives.xml",
                "C/Users/sample/AppData/Local/Microsoft/Group Policy/History",
            ),
            (
                "GptTmpl.inf",
                "C/Windows/System32/GroupPolicy/DataStore/0/sysvol/example.test/Policies",
            ),
        ] {
            entry.name = name.into();
            assert!(
                matches!(
                    plan(&image, 0, &entry, false, Path::new(parent)),
                    Ok(Some(Plan::Copy))
                ),
                "{name}"
            );
        }
        entry.name = "Drives.xml".into();
        assert!(matches!(
            plan(
                &image,
                0,
                &entry,
                false,
                Path::new("C/Users/sample/Documents")
            ),
            Ok(Some(Plan::Placeholder(_)))
        ));
    }

    #[test]
    fn cryptnet_url_cache_files_are_staged_by_folder() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let root = tempfile::tempdir().unwrap();
        let image_path = root.path().join("sample.vhdx");
        let gz = File::open(repo.join("test_files/vhdx/sample.vhdx.gz")).unwrap();
        io::copy(
            &mut flate2::read::GzDecoder::new(gz),
            &mut File::create(&image_path).unwrap(),
        )
        .unwrap();
        let image = Arc::new(Image::open(&image_path).unwrap());
        let mut record = ROOT_RECORD;
        let mut entry = None;
        for name in ["C", "Users", "sample", "Data", "small.txt"] {
            let next = image.volumes[0].lookup(record, name).unwrap().unwrap();
            record = next.record;
            entry = Some(next);
        }
        let mut entry = entry.unwrap();
        entry.name = "42144B09D3FB4C625C8B9515846C4CD0".into();
        for folder in [
            "C/Users/sample/AppData/LocalLow/Microsoft/CryptnetUrlCache/MetaData",
            "C/Users/sample/AppData/LocalLow/Microsoft/CryptnetUrlCache/Content",
            "C/Windows/System32/config/systemprofile/AppData/LocalLow/Microsoft/CryptnetUrlCache/MetaData",
        ] {
            assert!(
                matches!(
                    plan(&image, 0, &entry, false, Path::new(folder)),
                    Ok(Some(Plan::Copy))
                ),
                "{folder}"
            );
        }
        // The same name elsewhere is not a cache file.
        assert!(matches!(
            plan(
                &image,
                0,
                &entry,
                false,
                Path::new("C/Users/sample/AppData/LocalLow/Microsoft/MetaData")
            ),
            Ok(Some(Plan::Placeholder(_)))
        ));
    }

    #[test]
    fn notepad_tab_and_window_files_are_staged_by_folder() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let root = tempfile::tempdir().unwrap();
        let image_path = root.path().join("sample.vhdx");
        let gz = File::open(repo.join("test_files/vhdx/sample.vhdx.gz")).unwrap();
        io::copy(
            &mut flate2::read::GzDecoder::new(gz),
            &mut File::create(&image_path).unwrap(),
        )
        .unwrap();
        let image = Arc::new(Image::open(&image_path).unwrap());
        let mut record = ROOT_RECORD;
        let mut entry = None;
        for name in ["C", "Users", "sample", "Data", "small.txt"] {
            let next = image.volumes[0].lookup(record, name).unwrap().unwrap();
            record = next.record;
            entry = Some(next);
        }
        let mut entry = entry.unwrap();
        let local = "C/Users/sample/AppData/Local/Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState";
        for (folder, name) in [
            ("TabState", "8f26d31e-5348-4473-a2ee-abaae49a1e9c.bin"),
            ("TabState", "8f26d31e-5348-4473-a2ee-abaae49a1e9c.1.bin"),
            ("WindowState", "51a0c5de-5d34-46c0-82c7-4dc615c0dfec.0.bin"),
        ] {
            entry.name = name.into();
            let folder = format!("{local}/{folder}");
            assert!(
                matches!(
                    plan(&image, 0, &entry, false, Path::new(&folder)),
                    Ok(Some(Plan::Copy))
                ),
                "{folder}/{name}"
            );
        }
        // The same name elsewhere, and another name in TabState, are not Notepad's.
        entry.name = "8f26d31e-5348-4473-a2ee-abaae49a1e9c.bin".into();
        assert!(matches!(
            plan(&image, 0, &entry, false, Path::new(local)),
            Ok(Some(Plan::Placeholder(_)))
        ));
        entry.name = "notes.bin".into();
        assert!(matches!(
            plan(
                &image,
                0,
                &entry,
                false,
                Path::new(&format!("{local}/TabState"))
            ),
            Ok(Some(Plan::Placeholder(_)))
        ));
    }

    #[test]
    fn thumbnail_caches_are_staged_by_name() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let root = tempfile::tempdir().unwrap();
        let image_path = root.path().join("sample.vhdx");
        let gz = File::open(repo.join("test_files/vhdx/sample.vhdx.gz")).unwrap();
        io::copy(
            &mut flate2::read::GzDecoder::new(gz),
            &mut File::create(&image_path).unwrap(),
        )
        .unwrap();
        let image = Arc::new(Image::open(&image_path).unwrap());
        let mut record = ROOT_RECORD;
        let mut entry = None;
        for name in ["C", "Users", "sample", "Data", "small.txt"] {
            let next = image.volumes[0].lookup(record, name).unwrap().unwrap();
            record = next.record;
            entry = Some(next);
        }
        let mut entry = entry.unwrap();
        let folder = Path::new("C/Users/sample/AppData/Local/Microsoft/Windows/Explorer");
        for name in ["thumbcache_256.db", "thumbcache_idx.db", "thumbcache_sr.db"] {
            entry.name = name.into();
            assert!(
                matches!(plan(&image, 0, &entry, false, folder), Ok(Some(Plan::Copy))),
                "{name}"
            );
        }
        // Explorer's icon cache beside them is not read.
        entry.name = "iconcache_32.db".into();
        assert!(matches!(
            plan(&image, 0, &entry, false, folder),
            Ok(Some(Plan::Placeholder(_)))
        ));
    }

    #[test]
    fn certlog_databases_and_logs_are_staged_by_folder() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let root = tempfile::tempdir().unwrap();
        let image_path = root.path().join("sample.vhdx");
        let gz = File::open(repo.join("test_files/vhdx/sample.vhdx.gz")).unwrap();
        io::copy(
            &mut flate2::read::GzDecoder::new(gz),
            &mut File::create(&image_path).unwrap(),
        )
        .unwrap();
        let image = Arc::new(Image::open(&image_path).unwrap());
        let mut record = ROOT_RECORD;
        let mut entry = None;
        for name in ["C", "Users", "sample", "Data", "small.txt"] {
            let next = image.volumes[0].lookup(record, name).unwrap().unwrap();
            record = next.record;
            entry = Some(next);
        }
        let mut entry = entry.unwrap();
        for name in [
            "EXAMPLE-CA.edb",
            "edb.chk",
            "edb.log",
            "edb0000A.log",
            "edbres00001.jrs",
        ] {
            entry.name = name.into();
            assert!(
                matches!(
                    plan(
                        &image,
                        0,
                        &entry,
                        false,
                        Path::new("C/Windows/System32/CertLog")
                    ),
                    Ok(Some(Plan::Copy))
                ),
                "{name}"
            );
        }
        // The same names elsewhere, and other files of the folder, are not the CA's.
        for (folder, name) in [
            ("C/Windows/System32", "EXAMPLE-CA.edb"),
            ("C/Windows/System32/CertLog", "certsrv.log"),
            ("C/Windows/System32/CertLog", "tmp.edb"),
        ] {
            entry.name = name.into();
            assert!(
                matches!(
                    plan(&image, 0, &entry, false, Path::new(folder)),
                    Ok(Some(Plan::Placeholder(_)))
                ),
                "{folder}/{name}"
            );
        }
    }

    #[test]
    fn shell_histories_are_staged_in_profile_and_home_folders() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let root = tempfile::tempdir().unwrap();
        let image_path = root.path().join("sample.vhdx");
        let gz = File::open(repo.join("test_files/vhdx/sample.vhdx.gz")).unwrap();
        io::copy(
            &mut flate2::read::GzDecoder::new(gz),
            &mut File::create(&image_path).unwrap(),
        )
        .unwrap();
        let image = Arc::new(Image::open(&image_path).unwrap());
        let mut record = ROOT_RECORD;
        let mut entry = None;
        for name in ["C", "Users", "sample", "Data", "small.txt"] {
            let next = image.volumes[0].lookup(record, name).unwrap().unwrap();
            record = next.record;
            entry = Some(next);
        }
        let mut entry = entry.unwrap();
        for (name, folder) in [
            (".bash_history", "C/Users/sample"),
            (".python_history", "C/Users/sample"),
            ("fish_history", "C/Users/sample/.local/share/fish"),
            (
                ".zsh_history",
                "C/Users/sample/AppData/Local/Packages/CanonicalGroupLimited.Ubuntu_79rhkp1fndgsc/LocalState/rootfs/home/analyst",
            ),
            (".sh_history", "C/Users/sample/AppData/Local/lxss/root"),
        ] {
            entry.name = name.into();
            assert!(
                matches!(
                    plan(&image, 0, &entry, false, Path::new(folder)),
                    Ok(Some(Plan::Copy))
                ),
                "{folder}/{name}"
            );
        }
        // The same name elsewhere is not a history file.
        entry.name = ".bash_history".into();
        assert!(matches!(
            plan(
                &image,
                0,
                &entry,
                false,
                Path::new("C/Users/sample/Documents")
            ),
            Ok(Some(Plan::Placeholder(_)))
        ));
    }

    #[test]
    fn scheduled_task_files_are_staged_by_folder() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let root = tempfile::tempdir().unwrap();
        let image_path = root.path().join("sample.vhdx");
        let gz = File::open(repo.join("test_files/vhdx/sample.vhdx.gz")).unwrap();
        io::copy(
            &mut flate2::read::GzDecoder::new(gz),
            &mut File::create(&image_path).unwrap(),
        )
        .unwrap();
        let image = Arc::new(Image::open(&image_path).unwrap());
        let mut record = ROOT_RECORD;
        let mut entry = None;
        for name in ["C", "Users", "sample", "Data", "small.txt"] {
            let next = image.volumes[0].lookup(record, name).unwrap().unwrap();
            record = next.record;
            entry = Some(next);
        }
        let mut entry = entry.unwrap();
        for (folder, name) in [
            ("C/Windows/System32/Tasks", "GameOver"),
            (
                "C/Windows/System32/Tasks/Microsoft/Windows/Defrag",
                "ScheduledDefrag",
            ),
            // Task Scheduler 1.0's .job files.
            ("C/Windows/Tasks", "At1.job"),
            ("C/WINDOWS/Tasks", "GoogleUpdateTaskMachineUA.JOB"),
        ] {
            entry.name = name.into();
            assert!(
                matches!(
                    plan(&image, 0, &entry, false, Path::new(folder)),
                    Ok(Some(Plan::Copy))
                ),
                "{folder}/{name}"
            );
        }
        // The other files of Task Scheduler 1.0's folder and other folders named Tasks are not
        // this artifact.
        for (folder, name) in [
            ("C/Windows/Tasks", "SA.DAT"),
            ("C/Windows/Tasks", "desktop.ini"),
            ("C/Users/sample/Tasks", "GameOver"),
            ("C/Users/sample/Tasks", "At1.job"),
        ] {
            entry.name = name.into();
            assert!(
                matches!(
                    plan(&image, 0, &entry, false, Path::new(folder)),
                    Ok(Some(Plan::Placeholder(_)))
                ),
                "{folder}/{name}"
            );
        }
    }

    #[test]
    fn firewall_logs_are_staged_by_name() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let root = tempfile::tempdir().unwrap();
        let image_path = root.path().join("sample.vhdx");
        let gz = File::open(repo.join("test_files/vhdx/sample.vhdx.gz")).unwrap();
        io::copy(
            &mut flate2::read::GzDecoder::new(gz),
            &mut File::create(&image_path).unwrap(),
        )
        .unwrap();
        let image = Arc::new(Image::open(&image_path).unwrap());
        let mut record = ROOT_RECORD;
        let mut entry = None;
        for name in ["C", "Users", "sample", "Data", "small.txt"] {
            let next = image.volumes[0].lookup(record, name).unwrap().unwrap();
            record = next.record;
            entry = Some(next);
        }
        let mut entry = entry.unwrap();
        let folder = Path::new("C/Windows/System32/LogFiles/Firewall");
        for name in ["pfirewall.log", "pfirewall.log.old", "PFIREWALL.LOG"] {
            entry.name = name.into();
            assert!(
                matches!(plan(&image, 0, &entry, false, folder), Ok(Some(Plan::Copy))),
                "{name}"
            );
        }
        // Another name is copied only when its first bytes are the firewall's header, and this
        // file's are not.
        entry.name = "domainfw.log".into();
        assert!(matches!(
            plan(&image, 0, &entry, false, folder),
            Ok(Some(Plan::Placeholder(_)))
        ));
    }

    #[test]
    fn dpapi_files_are_staged_by_name_and_folder() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let root = tempfile::tempdir().unwrap();
        let image_path = root.path().join("sample.vhdx");
        let gz = File::open(repo.join("test_files/vhdx/sample.vhdx.gz")).unwrap();
        io::copy(
            &mut flate2::read::GzDecoder::new(gz),
            &mut File::create(&image_path).unwrap(),
        )
        .unwrap();
        let image = Arc::new(Image::open(&image_path).unwrap());
        let mut record = ROOT_RECORD;
        let mut entry = None;
        for name in ["C", "Users", "sample", "Data", "small.txt"] {
            let next = image.volumes[0].lookup(record, name).unwrap().unwrap();
            record = next.record;
            entry = Some(next);
        }
        let mut entry = entry.unwrap();
        let sid = "S-1-5-21-1000000001-2000000002-3000000003-1001";
        let roaming = format!("C/Users/sample/AppData/Roaming/Microsoft/Protect/{sid}");
        let vault =
            "C/Users/sample/AppData/Local/Microsoft/Vault/4BF4C442-9B8A-41A0-B380-DD4A704DDB28";
        let wifi = "C/ProgramData/Microsoft/Wlansvc/Profiles/Interfaces/{6B1F2E3D-0000-4000-8000-000000000001}";
        let copied = [
            (roaming.as_str(), "0102614f-aff1-414c-a34b-2b4bcf30225e"),
            (roaming.as_str(), "Preferred"),
            (
                "C/Users/sample/AppData/Roaming/Microsoft/Protect",
                "CREDHIST",
            ),
            (
                "C/Windows/System32/Microsoft/Protect/S-1-5-18/User",
                "Preferred",
            ),
            (
                "C/Users/sample/AppData/Local/Microsoft/Credentials",
                "1A231EFDC87349CF3B68D1EBF82FE2F6",
            ),
            (vault, "Policy.vpol"),
            (vault, "33682F3336F75C82FDE96F7531943338CF7D2E35.vcrd"),
            (vault, "3CCD5499-87A8-4B10-A215-608888DD3B55.vsch"),
            (wifi, "{0A000000-0000-4000-8000-000000000001}.xml"),
            (
                "C/Users/sample/AppData/Local/Google/Chrome/User Data",
                "Local State",
            ),
        ];
        for (folder, name) in copied {
            entry.name = name.into();
            assert!(
                matches!(
                    plan(&image, 0, &entry, false, Path::new(folder)),
                    Ok(Some(Plan::Copy))
                ),
                "{folder}/{name}"
            );
        }
        // The same names elsewhere, and other files in these folders, are not.
        let skipped = [
            ("C/Users/sample/Documents", "Preferred"),
            (
                "C/Users/sample/Documents/Credentials",
                "1A231EFDC87349CF3B68D1EBF82FE2F6",
            ),
            (roaming.as_str(), "notes.txt"),
            ("C/Users/sample/Documents", "Policy.vpol"),
        ];
        for (folder, name) in skipped {
            entry.name = name.into();
            assert!(
                matches!(
                    plan(&image, 0, &entry, false, Path::new(folder)),
                    Ok(Some(Plan::Placeholder(_)))
                ),
                "{folder}/{name}"
            );
        }
    }

    #[test]
    fn web_access_logs_are_staged_by_name_in_server_folders() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let root = tempfile::tempdir().unwrap();
        let image_path = root.path().join("sample.vhdx");
        let gz = File::open(repo.join("test_files/vhdx/sample.vhdx.gz")).unwrap();
        io::copy(
            &mut flate2::read::GzDecoder::new(gz),
            &mut File::create(&image_path).unwrap(),
        )
        .unwrap();
        let image = Arc::new(Image::open(&image_path).unwrap());
        let mut record = ROOT_RECORD;
        let mut entry = None;
        for name in ["C", "Users", "sample", "Data", "small.txt"] {
            let next = image.volumes[0].lookup(record, name).unwrap().unwrap();
            record = next.record;
            entry = Some(next);
        }
        let mut entry = entry.unwrap();
        for (folder, name) in [
            ("C/xampp/apache/logs", "access.log"),
            ("C/Apache24/logs", "ssl_access.log.1"),
            ("C/nginx-1.30.6/logs", "access.log.2.gz"),
            (
                "C/Program Files/Apache Software Foundation/Tomcat 10.1/logs",
                "localhost_access_log.2026-12-26.txt",
            ),
            (
                "C/Users/sample/Documents",
                "tomcat_access_log.2026-12-26.txt",
            ),
        ] {
            entry.name = name.into();
            assert!(
                matches!(
                    plan(&image, 0, &entry, false, Path::new(folder)),
                    Ok(Some(Plan::Copy))
                ),
                "{folder}/{name}"
            );
        }
        // A server's other logs, and access logs outside a server folder, are read only when
        // their first lines are access log lines (this file's are not).
        for (folder, name) in [
            ("C/xampp/apache/logs", "error.log"),
            ("C/Users/sample/Documents", "access.log"),
            ("C/Windows/Logs", "access.log"),
        ] {
            entry.name = name.into();
            assert!(
                matches!(
                    plan(&image, 0, &entry, false, Path::new(folder)),
                    Ok(Some(Plan::Placeholder(_)))
                ),
                "{folder}/{name}"
            );
        }
    }

    #[test]
    fn pca_logs_are_staged_by_name() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let root = tempfile::tempdir().unwrap();
        let image_path = root.path().join("sample.vhdx");
        let gz = File::open(repo.join("test_files/vhdx/sample.vhdx.gz")).unwrap();
        io::copy(
            &mut flate2::read::GzDecoder::new(gz),
            &mut File::create(&image_path).unwrap(),
        )
        .unwrap();
        let image = Arc::new(Image::open(&image_path).unwrap());
        let mut record = ROOT_RECORD;
        let mut entry = None;
        for name in ["C", "Users", "sample", "Data", "small.txt"] {
            let next = image.volumes[0].lookup(record, name).unwrap().unwrap();
            record = next.record;
            entry = Some(next);
        }
        let mut entry = entry.unwrap();
        let folder = Path::new("C/Windows/appcompat/pca");
        for name in [
            "PcaAppLaunchDic.txt",
            "PcaGeneralDb0.txt",
            "PcaGeneralDb1.txt",
        ] {
            entry.name = name.into();
            assert!(
                matches!(plan(&image, 0, &entry, false, folder), Ok(Some(Plan::Copy))),
                "{name}"
            );
        }
        entry.name = "PcaGeneralDic.txt".into();
        assert!(matches!(
            plan(&image, 0, &entry, false, folder),
            Ok(Some(Plan::Placeholder(_)))
        ));
    }

    #[test]
    fn wmi_stages_only_repository_companions_beside_objects_data() {
        assert!(named_input("ObJeCtS.DaTa"));
        let with = HashSet::from(["objects.data".to_owned()]);
        for name in ["Index.btr", "MAPPING1.MAP", "mapping2.map", "MaPpInG3.Map"] {
            assert!(!named_input(name));
            assert!(copied_with(name, &with));
            assert!(!copied_with(name, &HashSet::new()));
        }
        for name in ["index.btr.bak", "mapping4.map", "other.map", "secret.txt"] {
            assert!(!copied_with(name, &with));
        }
    }

    #[test]
    fn clr_usage_logs_are_staged_by_folder() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let root = tempfile::tempdir().unwrap();
        let image_path = root.path().join("sample.vhdx");
        let gz = File::open(repo.join("test_files/vhdx/sample.vhdx.gz")).unwrap();
        io::copy(
            &mut flate2::read::GzDecoder::new(gz),
            &mut File::create(&image_path).unwrap(),
        )
        .unwrap();
        let image = Arc::new(Image::open(&image_path).unwrap());
        let mut record = ROOT_RECORD;
        let mut entry = None;
        for name in ["C", "Users", "sample", "Data", "small.txt"] {
            let next = image.volumes[0].lookup(record, name).unwrap().unwrap();
            record = next.record;
            entry = Some(next);
        }
        let mut entry = entry.unwrap();
        for (folder, name) in [
            (
                "C/Users/sample/AppData/Local/Microsoft/CLR_v4.0/UsageLogs",
                "tool.exe.log",
            ),
            (
                "C/Users/sample/AppData/Local/Microsoft/CLR_v4.0_32/UsageLogs",
                "powershell.exe.log",
            ),
            (
                "C/Windows/ServiceProfiles/LocalService/AppData/Local/Microsoft/CLR_v4.0_ARM64/UsageLogs",
                "TOOL.EXE.LOG",
            ),
        ] {
            entry.name = name.into();
            assert!(
                matches!(
                    plan(&image, 0, &entry, false, Path::new(folder)),
                    Ok(Some(Plan::Copy))
                ),
                "{folder}/{name}"
            );
        }
        // The NGen service's own log, beside UsageLogs, is not a usage log.
        entry.name = "ngen.log".into();
        assert!(matches!(
            plan(
                &image,
                0,
                &entry,
                false,
                Path::new("C/Users/sample/AppData/Local/Microsoft/CLR_v4.0")
            ),
            Ok(Some(Plan::Placeholder(_)))
        ));
    }

    #[test]
    fn powershell_transcripts_are_staged_by_name() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let root = tempfile::tempdir().unwrap();
        let image_path = root.path().join("sample.vhdx");
        let gz = File::open(repo.join("test_files/vhdx/sample.vhdx.gz")).unwrap();
        io::copy(
            &mut flate2::read::GzDecoder::new(gz),
            &mut File::create(&image_path).unwrap(),
        )
        .unwrap();
        let image = Arc::new(Image::open(&image_path).unwrap());
        let mut record = ROOT_RECORD;
        let mut entry = None;
        for name in ["C", "Users", "sample", "Data", "small.txt"] {
            let next = image.volumes[0].lookup(record, name).unwrap().unwrap();
            record = next.record;
            entry = Some(next);
        }
        let mut entry = entry.unwrap();
        // The user's Documents folder by date, and a policy's output folder.
        for (folder, name) in [
            (
                "C/Users/sample/Documents/20240305",
                "PowerShell_transcript.WS01.Kq7Lm2Xa.20240305091244.txt",
            ),
            (
                "C/Transcripts/20240306",
                "powershell_transcript.SRV01.Zx9Pq4Rt.20240306220001.TXT",
            ),
            (
                "C/Users/sample/Documents",
                "PowerShell_transcript.20131002142734.txt",
            ),
        ] {
            entry.name = name.into();
            assert!(
                matches!(
                    plan(&image, 0, &entry, false, Path::new(folder)),
                    Ok(Some(Plan::Copy))
                ),
                "{name}"
            );
        }
        for name in ["PowerShell_transcript.txt", "PowerShell_transcript.log"] {
            entry.name = name.into();
            assert!(
                matches!(
                    plan(
                        &image,
                        0,
                        &entry,
                        false,
                        Path::new("C/Users/sample/Documents")
                    ),
                    Ok(Some(Plan::Placeholder(_)))
                ),
                "{name}"
            );
        }
    }

    #[test]
    fn powershell_history_is_staged_only_from_psreadline_folders() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let root = tempfile::tempdir().unwrap();
        let image_path = root.path().join("sample.vhdx");
        let gz = File::open(repo.join("test_files/vhdx/sample.vhdx.gz")).unwrap();
        io::copy(
            &mut flate2::read::GzDecoder::new(gz),
            &mut File::create(&image_path).unwrap(),
        )
        .unwrap();
        let image = Arc::new(Image::open(&image_path).unwrap());
        let mut record = ROOT_RECORD;
        let mut entry = None;
        for name in ["C", "Users", "sample", "Data", "small.txt"] {
            let next = image.volumes[0].lookup(record, name).unwrap().unwrap();
            record = next.record;
            entry = Some(next);
        }
        let mut entry = entry.unwrap();
        let history = "C/Users/sample/AppData/Roaming/Microsoft/Windows/PowerShell/PSReadLine";
        for name in [
            "ConsoleHost_history.txt",
            "Visual Studio Code Host_history.txt",
        ] {
            entry.name = name.into();
            assert!(!named_input(name), "{name}");
            assert!(matches!(
                plan(&image, 0, &entry, false, Path::new(history)),
                Ok(Some(Plan::Copy))
            ));
            // The same name elsewhere is some other program's file.
            assert!(matches!(
                plan(
                    &image,
                    0,
                    &entry,
                    false,
                    Path::new("C/Users/sample/Documents")
                ),
                Ok(Some(Plan::Placeholder(_)))
            ));
        }
        entry.name = "notes.txt".into();
        assert!(matches!(
            plan(&image, 0, &entry, false, Path::new(history)),
            Ok(Some(Plan::Placeholder(_)))
        ));
    }

    #[test]
    fn remote_access_logs_are_staged_by_name_and_folder() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let root = tempfile::tempdir().unwrap();
        let image_path = root.path().join("sample.vhdx");
        let gz = File::open(repo.join("test_files/vhdx/sample.vhdx.gz")).unwrap();
        io::copy(
            &mut flate2::read::GzDecoder::new(gz),
            &mut File::create(&image_path).unwrap(),
        )
        .unwrap();
        let image = Arc::new(Image::open(&image_path).unwrap());
        let mut record = ROOT_RECORD;
        let mut entry = None;
        for name in ["C", "Users", "sample", "Data", "small.txt"] {
            let next = image.volumes[0].lookup(record, name).unwrap().unwrap();
            record = next.record;
            entry = Some(next);
        }
        let mut entry = entry.unwrap();
        for (folder, name) in [
            ("C/ProgramData/AnyDesk", "connection_trace.txt"),
            ("C/ProgramData/AnyDesk", "ad_svc.trace"),
            ("C/Program Files/TeamViewer", "Connections_incoming.txt"),
            ("C/Program Files/TeamViewer", "TeamViewer15_Logfile.log"),
            (
                "C/Users/sample/AppData/Roaming/TeamViewer",
                "Connections.txt",
            ),
            (
                "C/Program Files (x86)/Splashtop/Splashtop Remote/Server/log",
                "SPLog.txt",
            ),
            (
                "C/Windows/ServiceProfiles/LocalService/AppData/Roaming/RustDesk/log/server",
                "RustDesk_rCURRENT.log",
            ),
            (
                "C/Program Files/ATERA Networks/AteraAgent/Packages/AgentPackageRunCommandInteractive",
                "log.txt",
            ),
            (
                "C/ProgramData/ScreenConnect Client (0123456789abcdef)",
                "user.config",
            ),
        ] {
            entry.name = name.into();
            assert!(
                matches!(
                    plan(&image, 0, &entry, false, Path::new(folder)),
                    Ok(Some(Plan::Copy))
                ),
                "{folder}/{name}"
            );
        }
        // Common names outside the tools' folders are other programs' files.
        for name in [
            "Connections.txt",
            "RustDesk_rCURRENT.log",
            "user.config",
            "log.txt",
            "admin.trace",
        ] {
            entry.name = name.into();
            assert!(
                matches!(
                    plan(
                        &image,
                        0,
                        &entry,
                        false,
                        Path::new("C/Users/sample/Documents")
                    ),
                    Ok(Some(Plan::Placeholder(_)))
                ),
                "{name}"
            );
        }
    }

    #[test]
    fn defender_history_is_staged_only_from_detection_history_folders() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let root = tempfile::tempdir().unwrap();
        let image_path = root.path().join("sample.vhdx");
        let gz = File::open(repo.join("test_files/vhdx/sample.vhdx.gz")).unwrap();
        io::copy(
            &mut flate2::read::GzDecoder::new(gz),
            &mut File::create(&image_path).unwrap(),
        )
        .unwrap();
        let image = Arc::new(Image::open(&image_path).unwrap());
        let mut record = ROOT_RECORD;
        let mut entry = None;
        for name in ["C", "Users", "sample", "Data", "small.txt"] {
            let next = image.volumes[0].lookup(record, name).unwrap().unwrap();
            record = next.record;
            entry = Some(next);
        }
        let mut entry = entry.unwrap();
        entry.name = "6AFE33A0-19BA-4FFF-892F-B700539D7D63".into();
        assert!(!named_input(&entry.name));
        let history =
            "C/ProgramData/Microsoft/Windows Defender/Scans/History/Service/DetectionHistory/02";
        assert!(matches!(
            plan(&image, 0, &entry, false, Path::new(history)),
            Ok(Some(Plan::Copy))
        ));
        // The same name elsewhere is not read: the parser reads DetectionHistory folders only.
        assert!(matches!(
            plan(
                &image,
                0,
                &entry,
                false,
                Path::new("C/ProgramData/Microsoft/Windows Defender/Scans/History/Service")
            ),
            Ok(Some(Plan::Placeholder(_)))
        ));
    }

    #[test]
    fn defender_logs_are_staged_by_name() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let root = tempfile::tempdir().unwrap();
        let image_path = root.path().join("sample.vhdx");
        let gz = File::open(repo.join("test_files/vhdx/sample.vhdx.gz")).unwrap();
        io::copy(
            &mut flate2::read::GzDecoder::new(gz),
            &mut File::create(&image_path).unwrap(),
        )
        .unwrap();
        let image = Arc::new(Image::open(&image_path).unwrap());
        let mut record = ROOT_RECORD;
        let mut entry = None;
        for name in ["C", "Users", "sample", "Data", "small.txt"] {
            let next = image.volumes[0].lookup(record, name).unwrap().unwrap();
            record = next.record;
            entry = Some(next);
        }
        let mut entry = entry.unwrap();
        let support = Path::new("C/ProgramData/Microsoft/Windows Defender/Support");
        for name in [
            "MPLog-20220310-113238.log",
            "MPDetection-20220310-113238.log",
        ] {
            entry.name = name.into();
            assert!(
                matches!(
                    plan(&image, 0, &entry, false, support),
                    Ok(Some(Plan::Copy))
                ),
                "{name}"
            );
        }
        // Defender's other logs are in other formats.
        entry.name = "MpCmdRun.log".into();
        assert!(matches!(
            plan(&image, 0, &entry, false, support),
            Ok(Some(Plan::Placeholder(_)))
        ));
    }

    #[test]
    fn wof_content_is_sniffed_and_an_app_alias_is_never_staged() {
        let dir = tempfile::tempdir().unwrap();
        let mut disk = Vec::new();
        let gz = File::open(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("test_files/vhdx/sample.vhdx.gz"),
        )
        .unwrap();
        flate2::read::GzDecoder::new(gz)
            .read_to_end(&mut disk)
            .unwrap();
        // Records 79 (small.txt) and 80 (empty.bin) in the bundled VHDX payload.
        let file_at = 4_323_840;
        let alias_at = file_at + 1024;
        let data_at = 344;
        let alias_rp = 344 + 24;

        // A sparse 4 KiB file, a resident WofCompressedData stream compressed
        // by wimlib (LZX, "regf" and 4092 zeros), and its WOF file-provider tag.
        let file = &mut disk[file_at..file_at + 1024];
        assert_eq!(&file[..4], b"FILE");
        assert_eq!(file[data_at], 0x80);
        let fixup = [file[510], file[511]];
        let a = &mut file[data_at..data_at + 256];
        a.fill(0);
        a[..16].copy_from_slice(&[128, 0, 0, 0, 80, 0, 0, 0, 1, 0, 0, 0, 0, 128, 2, 0]);
        a[24] = 1 - 1;
        a[32] = 72;
        for i in [40, 48, 56] {
            a[i..i + 8].copy_from_slice(&4096u64.to_le_bytes());
        }
        a[72..75].copy_from_slice(&[1, 1, 0]);
        a[80..104].copy_from_slice(&[
            128, 0, 0, 0, 120, 0, 0, 0, 0, 17, 24, 0, 0, 0, 4, 0, 56, 0, 0, 0, 64, 0, 0, 0,
        ]);
        let name: Vec<_> = "WofCompressedData"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        a[104..104 + name.len()].copy_from_slice(&name);
        a[144..200].copy_from_slice(&[
            0, 33, 0, 0, 0, 0, 0, 0, 50, 0, 49, 0, 251, 12, 187, 186, 190, 79, 0, 152, 0, 0, 0, 0,
            0, 0, 16, 1, 115, 134, 190, 239, 0, 249, 0, 0, 0, 0, 0, 0, 2, 0, 31, 2, 255, 255, 160,
            241, 179, 111, 85, 149, 85, 85, 0, 0,
        ]);
        a[200..224].copy_from_slice(&[
            192, 0, 0, 0, 48, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 0, 24, 0, 0, 0, 24, 0, 0, 0,
        ]);
        a[224..248].copy_from_slice(&[
            23, 0, 0, 128, 16, 0, 0, 0, 1, 0, 0, 0, 2, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0,
        ]);
        a[248..252].fill(255);
        file[24..28].copy_from_slice(&((data_at + 256) as u32).to_le_bytes());
        file.copy_within(510..512, 50);
        file[510..512].copy_from_slice(&fixup);
        let alias = &mut disk[alias_at..alias_at + 1024];
        assert_eq!(&alias[..4], b"FILE");
        assert_eq!(alias[alias_rp], 255);
        let raw = [27, 0, 0, 128, 4, 0, 0, 0, 3, 0, 0, 0];
        let attr = &mut alias[alias_rp..alias_rp + 48];
        attr.fill(0);
        attr[..24].copy_from_slice(&[
            192, 0, 0, 0, 40, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4, 0, 12, 0, 0, 0, 24, 0, 0, 0,
        ]);
        attr[24..36].copy_from_slice(&raw);
        attr[40..44].fill(255);
        alias[24..28].copy_from_slice(&((alias_rp + 48) as u32).to_le_bytes());

        let path = dir.path().join("case.vhdx");
        fs::write(&path, disk).unwrap();
        let image = Arc::new(Image::open(&path).unwrap());
        let mut parent = ROOT_RECORD;
        for part in ["C", "Users", "sample", "Data"] {
            parent = image.volumes[0]
                .lookup(parent, part)
                .unwrap()
                .unwrap()
                .record;
        }
        let entry = image.volumes[0]
            .lookup(parent, "small.txt")
            .unwrap()
            .unwrap();
        // A neutral filename only qualifies when its logical header is read.
        assert!(matches!(
            plan(&image, 0, &entry, false, dir.path()),
            Ok(Some(Plan::Copy))
        ));
        let output = dir.path().join("out");
        stage_file(&image, 0, entry.record, &output, dir.path()).unwrap();
        let mut expected = vec![0; 4096];
        expected[..4].copy_from_slice(b"regf");
        assert_eq!(fs::read(output).unwrap(), expected);
        let mut alias = image.volumes[0]
            .lookup(parent, "empty.bin")
            .unwrap()
            .unwrap();
        alias.name = "SYSTEM".into();
        assert!(plan(&image, 0, &alias, true, dir.path()).unwrap().is_none());
    }

    /// Append a resident `$REPARSE_POINT` attribute to MFT record `record` of the bundled VHDX,
    /// whose records 64-86 are stored in order from record 79 at byte 4,323,840.
    pub(crate) fn add_reparse_point(disk: &mut [u8], record: usize, point: &[u8]) {
        let at = 4_323_840 + record * 1024 - 79 * 1024;
        let rec = &mut disk[at..at + 1024];
        assert_eq!(&rec[..4], b"FILE");
        assert_eq!(
            u32::from_le_bytes(rec[44..48].try_into().unwrap()),
            record as u32
        );
        let usa = usize::from(u16::from_le_bytes([rec[4], rec[5]]));
        for i in 1..3 {
            rec.copy_within(usa + 2 * i..usa + 2 * i + 2, i * 512 - 2);
        }
        let mut end = usize::from(u16::from_le_bytes([rec[20], rec[21]]));
        while rec[end..end + 4] != [0xff; 4] {
            end += u32::from_le_bytes(rec[end + 4..end + 8].try_into().unwrap()) as usize;
        }
        let id = u16::from_le_bytes([rec[40], rec[41]]);
        let length = (24 + point.len()).next_multiple_of(8);
        let mut attr = vec![0; length];
        attr[..4].copy_from_slice(&0xc0u32.to_le_bytes());
        attr[4..8].copy_from_slice(&(length as u32).to_le_bytes());
        attr[14..16].copy_from_slice(&id.to_le_bytes());
        attr[16..20].copy_from_slice(&(point.len() as u32).to_le_bytes());
        attr[20] = 24;
        attr[24..24 + point.len()].copy_from_slice(point);
        attr.extend([0xff, 0xff, 0xff, 0xff, 0, 0, 0, 0]);
        rec[end..end + attr.len()].copy_from_slice(&attr);
        rec[24..28].copy_from_slice(&((end + attr.len()) as u32).to_le_bytes());
        rec[40..42].copy_from_slice(&(id + 1).to_le_bytes());
        let usn = [rec[usa], rec[usa + 1]];
        for i in 1..3 {
            rec.copy_within(i * 512 - 2..i * 512, usa + 2 * i);
            rec[i * 512 - 2..i * 512].copy_from_slice(&usn);
        }
    }

    #[test]
    fn onedrive_folders_and_downloaded_files_are_staged_but_links_are_not_followed() {
        let dir = tempfile::tempdir().unwrap();
        let mut disk = Vec::new();
        let gz = File::open(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("test_files/vhdx/sample.vhdx.gz"),
        )
        .unwrap();
        flate2::read::GzDecoder::new(gz)
            .read_to_end(&mut disk)
            .unwrap();
        let path = dir.path().join("case.vhdx");
        fs::write(&path, &disk).unwrap();
        let original = {
            let image = Arc::new(Image::open(&path).unwrap());
            let output = dir.path().join("original");
            stage_file(&image, 0, 79, &output, dir.path()).unwrap();
            fs::read(output).unwrap()
        };
        // OneDrive tags its folders and files with IO_REPARSE_TAG_CLOUD_* (here CLOUD_6).
        let cloud = [0x1a, 0x60, 0, 0x90, 8, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8];
        add_reparse_point(&mut disk, 78, &cloud); // C/Users/sample/Data
        add_reparse_point(&mut disk, 79, &cloud); // Data/small.txt
        add_reparse_point(&mut disk, 85, &[3, 0, 0, 0xa0, 0, 0, 0, 0]); // Data/compressed
        let link = [0x0c, 0, 0, 0xa0, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        add_reparse_point(&mut disk, 82, &link); // Data/fragmented.bin
        fs::write(&path, &disk).unwrap();

        let image = Arc::new(Image::open(&path).unwrap());
        let vol = &image.volumes[0];
        let mut parent = ROOT_RECORD;
        for part in ["C", "Users", "sample"] {
            parent = vol.lookup(parent, part).unwrap().unwrap().record;
        }
        let folder = vol.lookup(parent, "Data").unwrap().unwrap();
        assert_eq!(folder.record, 78);
        assert!(vol.stat(78).unwrap().reparse_point);
        assert!(matches!(
            plan(&image, 0, &folder, false, dir.path()),
            Ok(Some(Plan::Directory))
        ));
        let entry = |name: &str| vol.lookup(78, name).unwrap().unwrap();
        // A downloaded file keeps its bytes on the volume.
        assert!(matches!(
            plan(&image, 0, &entry("small.txt"), true, dir.path()),
            Ok(Some(Plan::Copy))
        ));
        let output = dir.path().join("small.txt");
        stage_file(&image, 0, 79, &output, dir.path()).unwrap();
        assert_eq!(fs::read(output).unwrap(), original);
        // A junction is never walked.
        assert!(
            plan(&image, 0, &entry("compressed"), true, dir.path())
                .unwrap()
                .is_none()
        );
        // A link keeps its name and times, and is reported only when it would be read.
        assert!(matches!(
            plan(&image, 0, &entry("fragmented.bin"), false, dir.path()),
            Ok(Some(Plan::Placeholder(_)))
        ));
        assert_eq!(
            plan(&image, 0, &entry("fragmented.bin"), true, dir.path())
                .err()
                .map(|e| e.kind()),
            Some(io::ErrorKind::Unsupported)
        );
    }

    #[test]
    fn staging_copies_parser_inputs_and_reads_placeholders_from_the_image() {
        use sha2::{Digest, Sha256};
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let dir = tempfile::tempdir().unwrap();
        let image_path = dir.path().join("sample.vhdx");
        let gz = File::open(repo.join("test_files/vhdx/sample.vhdx.gz")).unwrap();
        io::copy(
            &mut flate2::read::GzDecoder::new(gz),
            &mut File::create(&image_path).unwrap(),
        )
        .unwrap();
        let image_path = image_path.canonicalize().unwrap();
        let image = Arc::new(Image::open(&image_path).unwrap());
        let base = dir.path().join("work");
        fs::create_dir(&base).unwrap();
        let point = base.join("host1");
        let mut inputs = Images {
            directory_name: ".".into(),
            mounts: Vec::new(),
            drives: Vec::new(),
            problems: Vec::new(),
            metadata: crate::image_metadata::Snapshot::default(),
            placeholders: HashMap::new(),
            indexes: Vec::new(),
            sources: crate::image_files::Sources {
                workspace: base.canonicalize().unwrap(),
                volumes: Vec::new(),
            },
        };
        stage_volume(
            &image,
            0,
            &image_path,
            &point,
            dir.path(),
            crate::cli::ImageLayout::Disk,
            "./sample.vhdx",
            &point,
            None,
            &mut inputs,
        )
        .unwrap();
        let problems: Vec<_> = inputs.problems.iter().map(|p| &p.error).collect();
        assert!(problems.is_empty(), "{problems:?}");
        let c = point.join("C");
        let len = |path: &Path| fs::metadata(path).unwrap().len();
        let original = |path: &Path| {
            inputs
                .placeholders
                .get(&path.canonicalize().unwrap())
                .copied()
        };

        // Parser inputs are copied whole, wherever they are.
        for (staged, source) in [
            (
                "Windows/Prefetch/CMD.EXE-6D6290C5.pf",
                "test_files/prefetch/CMD.EXE-6D6290C5.pf",
            ),
            (
                "Windows/System32/LogFiles/Sum/Current.mdb",
                "test_files/ual/server2019/Current.mdb",
            ),
        ] {
            assert_eq!(
                fs::read(c.join(staged)).unwrap(),
                fs::read(repo.join(source)).unwrap()
            );
        }
        assert!(len(&point.join("$MFT")) > 0);
        assert!(len(&point.join("$LogFile")) > 0);

        for directory in [point.clone(), c.join("Users/sample/Data")] {
            let index = inputs
                .indexes
                .iter()
                .find(|i| i.directory == directory.canonicalize().unwrap())
                .unwrap();
            assert!(crate::i30::is_i30_head(&fs::read(&index.file).unwrap()));
            assert!(index.bitmap.is_some());
            assert!(!directory.join("$I30").exists());
        }

        // A selected name can appear after another name of the same record was left empty.
        // Promoting it must populate the earlier name without changing its file identity.
        let small = c.join("Users/sample/Data/small.txt");
        let selected = c.join("Users/sample/Data/selected.lnk");
        assert_eq!(len(&small), 0);
        let mut small_record = ROOT_RECORD;
        for name in ["C", "Users", "sample", "Data", "small.txt"] {
            small_record = image.volumes[0]
                .lookup(small_record, name)
                .unwrap()
                .unwrap()
                .record;
        }
        stage_linked_file(&image, 0, small_record, &small, &selected, &base).unwrap();
        assert_eq!(fs::read(&small).unwrap(), b"resident content\n");
        assert_eq!(fs::read(&selected).unwrap(), b"resident content\n");
        assert!(same_file::is_same_file(&small, &selected).unwrap());

        // Other files are empty placeholders that keep their size and modification time.
        let evtx = c
            .join("Windows/System32/winevt/Logs/Microsoft-Windows-TaskScheduler%4Operational.evtx");
        let fragmented = c.join("Users/sample/Data/fragmented.bin");
        let compressed = c.join("Users/sample/Data/compressed/text.log");
        let source_evtx = repo.join("test_files/persistence/task-creation.evtx");
        assert_eq!(len(&evtx), 0);
        assert_eq!(original(&evtx), Some(len(&source_evtx)));
        assert_eq!(len(&fragmented), 0);
        assert_eq!(original(&fragmented), Some(8 * (16 * 1024 + 123)));
        let volume = &image.volumes[0];
        let mut record = ROOT_RECORD;
        for name in ["C", "Users", "sample", "Data", "fragmented.bin"] {
            record = volume.lookup(record, name).unwrap().unwrap().record;
        }
        let modified = crate::image_metadata::system_time(volume.stat(record).unwrap().modified.0);
        assert_eq!(fs::metadata(&fragmented).unwrap().modified().ok(), modified);
        // An empty file needs no size.
        let empty = c.join("Users/sample/Data/empty.bin");
        assert_eq!((len(&empty), original(&empty)), (0, None));

        // persistence-hunter reads placeholders from the image.
        let sources = dir.path().join("ImageFiles.json");
        super::super::write_pretty_json(&sources, &inputs.sources).unwrap();
        crate::image_files::install(&sources).unwrap();
        assert_eq!(
            crate::image_files::len(&fragmented, 0),
            8 * (16 * 1024 + 123)
        );

        let sha256 = |path: &Path| crate::util::hex_lower(&Sha256::digest(fs::read(path).unwrap()));
        // Hydration must not detach other names of the same NTFS file. Consumers deduplicate
        // hives and payloads by identity, not just by their bytes.
        let alias = c.join("Users/sample/Data/fragmented-alias.bin");
        fs::hard_link(&fragmented, &alias).unwrap();
        crate::image_files::materialize(&fragmented).unwrap();
        assert_eq!(
            sha256(&fragmented),
            "dad53fd22d62e1acbf48ababc172c8eb3ffb45486b261fb960a2990199a8e459"
        );
        assert_eq!(sha256(&alias), sha256(&fragmented));
        assert!(same_file::is_same_file(&alias, &fragmented).unwrap());
        assert_eq!(fs::metadata(&fragmented).unwrap().modified().ok(), modified);
        crate::image_files::materialize(&compressed).unwrap();
        assert_eq!(
            sha256(&compressed),
            "cc3c52b090233f44ecfc2dbd90adc6c787e071872ca488fa96eae24af8162f98"
        );
        crate::image_files::materialize(&evtx).unwrap();
        assert_eq!(fs::read(&evtx).unwrap(), fs::read(&source_evtx).unwrap());
        // Files with content, and files outside the staged volumes, are left alone.
        let prefetch = c.join("Windows/Prefetch/CMD.EXE-6D6290C5.pf");
        let before = fs::metadata(&prefetch).unwrap().modified().unwrap();
        crate::image_files::materialize(&prefetch).unwrap();
        assert_eq!(fs::metadata(&prefetch).unwrap().modified().unwrap(), before);
        let outside = dir.path().join("outside.txt");
        File::create(&outside).unwrap();
        crate::image_files::materialize(&outside).unwrap();
        assert_eq!(len(&outside), 0);
        crate::image_files::materialize(&empty).unwrap();
        assert_eq!(len(&empty), 0);
        // A second hunter must wait for a writer even after its first nonzero bytes exist.
        // Each opens its own handle, as the CSV and JSON-timeline child processes do.
        let mut writing = fs::OpenOptions::new().write(true).open(&small).unwrap();
        writing.lock().unwrap();
        writing.set_len(0).unwrap();
        io::Write::write_all(&mut writing, b"resident ").unwrap();
        std::thread::scope(|scope| {
            let (started, begin) = std::sync::mpsc::channel();
            let (finished, done) = std::sync::mpsc::channel();
            let small = &small;
            let reader = scope.spawn(move || {
                started.send(()).unwrap();
                crate::image_files::materialize(small).unwrap();
                finished.send(fs::read(small).unwrap()).unwrap();
            });
            begin.recv().unwrap();
            assert!(
                done.recv_timeout(std::time::Duration::from_millis(50))
                    .is_err()
            );
            io::Write::write_all(&mut writing, b"content\n").unwrap();
            writing.unlock().unwrap();
            assert_eq!(
                done.recv_timeout(std::time::Duration::from_secs(10))
                    .unwrap(),
                b"resident content\n"
            );
            reader.join().unwrap();
        });
        // No temporary copy is left in the workspace.
        let leftovers: Vec<_> = fs::read_dir(&base)
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .filter(|name| name != "host1")
            .collect();
        assert!(leftovers.is_empty(), "{leftovers:?}");
    }

    #[test]
    fn a_real_file_and_a_native_stream_can_share_a_name() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let dir = tempfile::tempdir().unwrap();
        let mut image = Vec::new();
        flate2::read::GzDecoder::new(
            File::open(repo.join("test_files/vhdx/sample.vhdx.gz")).unwrap(),
        )
        .read_to_end(&mut image)
        .unwrap();
        // Rename `$MFT` in the root directory, which has an index allocation, to `$I30`: in its
        // records' `$FILE_NAME` (name length 4, Win32 and DOS namespace) and the root's index.
        let utf16 =
            |name: &str| -> Vec<u8> { name.encode_utf16().flat_map(u16::to_le_bytes).collect() };
        let (from, to) = (
            [&[4u8, 3][..], &utf16("$MFT")].concat(),
            [&[4u8, 3][..], &utf16("$I30")].concat(),
        );
        let mut renamed = 0;
        for at in 0..image.len() - from.len() {
            if image[at..at + from.len()] == from[..] {
                image[at..at + to.len()].copy_from_slice(&to);
                renamed += 1;
            }
        }
        assert!(renamed >= 2, "{renamed}");
        let image_path = dir.path().join("sample.vhdx");
        fs::write(&image_path, image).unwrap();
        let image_path = image_path.canonicalize().unwrap();
        let image = Arc::new(Image::open(&image_path).unwrap());
        let base = dir.path().join("work");
        fs::create_dir(&base).unwrap();
        let point = base.join("host1");
        let mut inputs = Images {
            directory_name: ".".into(),
            mounts: Vec::new(),
            drives: Vec::new(),
            problems: Vec::new(),
            metadata: crate::image_metadata::Snapshot::default(),
            placeholders: HashMap::new(),
            indexes: Vec::new(),
            sources: crate::image_files::Sources {
                workspace: base.canonicalize().unwrap(),
                volumes: Vec::new(),
            },
        };
        stage_volume(
            &image,
            0,
            &image_path,
            &point,
            dir.path(),
            crate::cli::ImageLayout::Disk,
            "./sample.vhdx",
            &point,
            None,
            &mut inputs,
        )
        .unwrap();
        // The real file keeps its bytes; the native stream has its own private location.
        let staged = fs::read(point.join("$I30")).unwrap();
        assert!(staged.starts_with(b"FILE"));
        assert!(inputs.problems.is_empty());
        let native = inputs
            .indexes
            .iter()
            .find(|i| i.directory == point.canonicalize().unwrap())
            .unwrap();
        assert!(crate::i30::is_i30_head(&fs::read(&native.file).unwrap()));
    }

    #[test]
    fn a_directory_that_cannot_be_listed_still_has_its_index_staged() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        let dir = tempfile::tempdir().unwrap();
        let mut bytes = Vec::new();
        flate2::read::GzDecoder::new(
            File::open(repo.join("test_files/vhdx/sample.vhdx.gz")).unwrap(),
        )
        .read_to_end(&mut bytes)
        .unwrap();
        let image_path = dir.path().join("sample.vhdx");
        fs::write(&image_path, &bytes).unwrap();
        let index = Stream::IndexAllocation(I30.into());
        let (record, block) = {
            let image = Arc::new(Image::open(&image_path).unwrap());
            let mut record = ROOT_RECORD;
            for name in ["C", "Users", "sample", "Data"] {
                record = image.volumes[0]
                    .lookup(record, name)
                    .unwrap()
                    .unwrap()
                    .record;
            }
            let mut stream = Vec::new();
            image
                .stream_reader(0, record, &index)
                .unwrap()
                .unwrap()
                .read_to_end(&mut stream)
                .unwrap();
            (record, stream[..4096].to_vec())
        };
        // Damage the directory's first INDX record: an update sequence count of zero.
        let at: Vec<_> = (0..bytes.len() - block.len())
            .filter(|&at| bytes[at..at + block.len()] == block[..])
            .collect();
        assert_eq!(at.len(), 1);
        bytes[at[0] + 6..at[0] + 8].copy_from_slice(&[0, 0]);
        fs::write(&image_path, &bytes).unwrap();
        let image_path = image_path.canonicalize().unwrap();
        let image = Arc::new(Image::open(&image_path).unwrap());
        assert!(image.volumes[0].list(record).is_err());
        let mut damaged = Vec::new();
        image
            .stream_reader(0, record, &index)
            .unwrap()
            .unwrap()
            .read_to_end(&mut damaged)
            .unwrap();
        let base = dir.path().join("work");
        fs::create_dir(&base).unwrap();
        let point = base.join("host1");
        let mut inputs = Images {
            directory_name: ".".into(),
            mounts: Vec::new(),
            drives: Vec::new(),
            problems: Vec::new(),
            metadata: crate::image_metadata::Snapshot::default(),
            placeholders: HashMap::new(),
            indexes: Vec::new(),
            sources: crate::image_files::Sources {
                workspace: base.canonicalize().unwrap(),
                volumes: Vec::new(),
            },
        };
        stage_volume(
            &image,
            0,
            &image_path,
            &point,
            dir.path(),
            crate::cli::ImageLayout::Disk,
            "./sample.vhdx",
            &point,
            None,
            &mut inputs,
        )
        .unwrap();
        // The listing is reported; the index, damaged as on disk, is staged all the same.
        let problems: Vec<_> = inputs.problems.iter().map(|p| p.path.as_str()).collect();
        assert_eq!(problems, ["C/Users/sample/Data"]);
        let directory = point.join("C/Users/sample/Data").canonicalize().unwrap();
        let native = inputs
            .indexes
            .iter()
            .find(|i| i.directory == directory)
            .unwrap();
        assert_eq!(fs::read(&native.file).unwrap(), damaged);
    }

    #[test]
    fn local_policy_files_keep_their_image_times() {
        for path in [
            "C/Windows/SYSVOL/domain/Policies/{GUID}/Machine/Scripts",
            "Windows/System32/GroupPolicy/Machine",
            "C/WINDOWS/system32/grouppolicy",
            "C/Windows/System32/GroupPolicyUsers/S-1-5-21-1/User",
        ] {
            assert!(inventoried_by_gpo_analysis(Path::new(path)), "{path}");
        }
        assert!(!inventoried_by_gpo_analysis(Path::new(
            "C/Windows/GroupPolicy"
        )));
        assert!(!inventoried_by_gpo_analysis(Path::new(
            "C/Windows/System32/config"
        )));
    }
}
