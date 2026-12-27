// Copyright (C) 2026 Shirofune Security Co., Ltd.
// SPDX-License-Identifier: RPL-1.5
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

//! Where a domain controller keeps the files of its directory database. `NTDS\Parameters` in
//! the `SYSTEM` hive names the folders of `ntds.dit`, of its transaction logs and of its
//! checkpoint, and the logs need not be beside the database: Microsoft recommends a volume of
//! their own. The folders are found in a collection by the volume the database is on (its path
//! in the registry ends the path it was collected at), by volume folders named after drive
//! letters (`C`, `D`), or else among the other volume folders of the same collection; the
//! replay then keeps only a folder whose log stream carries the database's signature.

use registry::system::{ControlSets, control_set_name};
use registry::{Data, decode};
use std::collections::HashMap;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

const PARAMETERS: &str = r"Services\NTDS\Parameters";
const DATABASE: &str = "DSA Database file";
const LOGS: &str = "Database log files path";
const WORKING: &str = "DSA Working Directory";

/// How many folders above the database's are searched for the system's `SYSTEM` hive.
const MAX_UP: usize = 32;
/// A folder with more subfolders than this isn't a collection's set of volume folders.
const MAX_VOLUMES: usize = 64;

/// The folders `NTDS\Parameters` names, found in the collection.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Folders {
    /// The folders `Database log files path` may be: the replay keeps the one whose log stream
    /// is the database's.
    pub logs: Vec<PathBuf>,
    /// The folders `DSA Working Directory`, which holds the checkpoint, may be.
    pub working: Vec<PathBuf>,
    /// `Database log files path` as the registry gives it.
    pub logs_value: String,
    /// The `SYSTEM` hive the values were read from.
    pub hive: PathBuf,
    /// The Windows volume whose SYSTEM hive registered this database.
    pub(crate) system: PathBuf,
    /// The collected SYSVOL directory named by Netlogon for this controller.
    pub(crate) sysvol: Sysvol,
}

/// An absent setting permits discovery by proximity. A named but missing
/// folder cannot be replaced by a leftover SYSVOL on another volume.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) enum Sysvol {
    #[default]
    Unspecified,
    Unresolved,
    Found(PathBuf),
}

impl Folders {
    /// How the log folder was found, for the console and the report.
    pub fn named_by(&self) -> String {
        format!(
            "\"{LOGS}\" {} (NTDS\\Parameters in {})",
            self.logs_value,
            super::report_path(&self.hive)
        )
    }
}

/// Distinguish an absent registration from a registry pointing at another
/// database. Only the first permits pairing a SYSVOL folder by proximity.
#[derive(Clone)]
pub(crate) enum Registration {
    OtherDatabase,
    Matched(Box<Folders>),
}

pub fn folders(database: &Path) -> Option<Folders> {
    match registration(database)? {
        Registration::Matched(folders) => Some(*folders),
        Registration::OtherDatabase => None,
    }
}

/// Share the same recovered SYSTEM hive lookup between GPO analysis and ESE replay.
pub(crate) fn registration(database: &Path) -> Option<Registration> {
    if !super::is_ntds_database(database) {
        return None;
    }
    static CACHE: OnceLock<Mutex<HashMap<PathBuf, Option<Registration>>>> = OnceLock::new();
    let database = canonical(database);
    let cache = CACHE.get_or_init(Mutex::default);
    if let Some(found) = cache.lock().ok()?.get(&database) {
        return found.clone();
    }
    let found = find(&database);
    if let Ok(mut cache) = cache.lock() {
        cache.insert(database, found.clone());
    }
    found
}

/// `path` made absolute with links resolved, without the `\\?\` prefix Windows gives it, so
/// that the folders read well in messages.
pub(super) fn canonical(path: &Path) -> PathBuf {
    let full = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    #[cfg(windows)]
    {
        let text = full.to_string_lossy();
        if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
            return PathBuf::from(format!(r"\\{rest}"));
        }
        if let Some(rest) = text.strip_prefix(r"\\?\")
            && rest.as_bytes().get(1) == Some(&b':')
        {
            return PathBuf::from(rest);
        }
    }
    full
}

fn find(database: &Path) -> Option<Registration> {
    let (hive, system) = system_hive(database)?;
    let opened = recovered(&hive)?;
    let values = parameters_in(&opened)?;
    let logs_value = values.logs.unwrap_or_default();
    let Some(layout) = database_layout(database, values.database.as_deref()?, &hive, &system)
    else {
        return Some(Registration::OtherDatabase);
    };
    let logs = layout.map(&logs_value);
    let working = values
        .working
        .as_deref()
        .map(|w| layout.map(w))
        .unwrap_or_default();
    Some(Registration::Matched(Box::new(Folders {
        logs,
        working,
        logs_value,
        sysvol: sysvol_folder(&layout, &opened),
        hive,
        system,
    })))
}

fn database_layout(
    database: &Path,
    configured: &str,
    hive: &Path,
    system: &Path,
) -> Option<Layout> {
    // Trust the hive only for the ntds.dit it names: collected at that path, under a volume
    // folder of the same collection as the hive's.
    if configured.starts_with('%') {
        let layout = Layout::system(hive, system);
        let parts = layout.system_parts(configured)?;
        return (strip_suffix(database, &parts)? == system).then_some(layout);
    }
    let (letter, parts) = split_drive(configured)?;
    let volume = strip_suffix(database, &parts)?;
    if letter_of(&volume).is_some_and(|actual| actual != letter)
        || (volume != system
            && (!is_volume(&volume)
                || !is_volume(system)
                || volume.parent() != system.parent()
                || letter_of(system) == Some(letter)))
    {
        return None;
    }
    // A matching filename in a numbered folder cannot supersede an identified drive.
    if letter_of(&volume).is_none()
        && volume_parent(&volume).is_some_and(|parent| {
            subfolders(parent)
                .iter()
                .any(|v| letter_of(v) == Some(letter))
        })
    {
        return None;
    }
    Some(Layout::new((volume, letter), hive, system))
}

/// A host discovered from C/Windows can have its directory database on D:.
/// Look up only the file the registry names, without widening a scan to the parent
/// of this host. This also avoids assigning a database from another collection.
pub(crate) fn external_database(system: &Path) -> Option<PathBuf> {
    if !subfolders(volume_parent(system)?)
        .iter()
        .any(|v| v != system && is_volume(v))
    {
        return None;
    }
    let hive = hive_in(system)?;
    let (letter, mut parts) = split_drive(&parameters(&hive)?.database?)?;
    let filename = parts.pop()?;
    if !filename.eq_ignore_ascii_case("ntds.dit") || letter_of(system) == Some(letter) {
        return None;
    }
    let layout = Layout::system(&hive, system);
    let mut candidates = layout
        .drive_paths(letter, &parts)
        .into_iter()
        .filter_map(|dir| child(&dir, &filename))
        .filter(|p| p.symlink_metadata().is_ok_and(|m| m.is_file()));
    let candidate = candidates.next()?;
    if candidates.next().is_some()
        || candidate.starts_with(system)
        || system_hive(&candidate)?.0 != hive
    {
        return None;
    }
    Some(candidate)
}

/// The values of `NTDS\Parameters`, in the control set Windows used last.
#[derive(Debug, Default, PartialEq, Eq)]
struct Parameters {
    database: Option<String>,
    logs: Option<String>,
    working: Option<String>,
}

fn parameters(hive: &Path) -> Option<Parameters> {
    parameters_in(&recovered(hive)?)
}

/// The hive with its transaction logs replayed.
pub(super) fn recovered(hive: &Path) -> Option<registry::Hive> {
    let mut logs = crate::registry::logs_next_to(hive);
    logs.retain(|p| p.symlink_metadata().is_ok_and(|m| m.is_file()));
    logs.sort_by_key(|p| p.to_string_lossy().to_ascii_uppercase());
    let opened = crate::registry::open(hive, crate::registry::Logs::Given(&logs)).ok()?;
    // A dirty hive without successful log replay can point to a stale database.
    if opened.recovery.dirty && !opened.recovery.recovered {
        return None;
    }
    Some(opened.hive)
}

/// The SYSVOL folder that the domain controller's registry names
/// (`Services\Netlogon\Parameters\SysVol`, such as `D:\SYSVOL\sysvol`), when the collection
/// holds it on another volume than `system`. This is the `SYSVOL` folder itself, which holds
/// both `domain\Policies` and `sysvol\<domain>\Policies`.
pub(crate) fn registered_sysvol(system: &Path) -> Option<PathBuf> {
    let hive = hive_in(system)?;
    match sysvol_folder(&Layout::system(&hive, system), &recovered(&hive)?) {
        Sysvol::Found(folder) if !folder.starts_with(system) => Some(folder),
        _ => None,
    }
}

fn sysvol_folder(layout: &Layout, hive: &registry::Hive) -> Sysvol {
    let Some(value) = sysvol_in(hive) else {
        return Sysvol::Unspecified;
    };
    let value = value.trim_end_matches(['\\', '/']);
    // `SysVol` names SYSVOL\sysvol. Collections may keep only SYSVOL\domain beside it.
    if let Some((parent, last)) = value.rsplit_once(['\\', '/'])
        && last.eq_ignore_ascii_case("sysvol")
        && let Some((_, name)) = parent.rsplit_once(['\\', '/'])
    {
        let parents = layout.map(parent);
        if name.eq_ignore_ascii_case("sysvol") {
            return match parents.as_slice() {
                [dir] => Sysvol::Found(dir.clone()),
                _ => Sysvol::Unresolved,
            };
        }
        // A custom root can also contain the domain and sysvol subfolders.
        if let [dir] = parents.as_slice()
            && resolve(dir, &["domain", "Policies"]).is_some()
        {
            return Sysvol::Found(dir.clone());
        }
    }
    match layout.map(value).as_slice() {
        [folder] => Sysvol::Found(folder.clone()),
        _ => Sysvol::Unresolved,
    }
}

fn sysvol_in(hive: &registry::Hive) -> Option<String> {
    let set = ControlSets::read(hive).current?;
    let key = hive.key(&format!(
        r"{}\Services\Netlogon\Parameters",
        control_set_name(set)
    ))?;
    let value = key.value("SysVol")?;
    match decode(value.data_type(), &value.data().ok()?) {
        Data::Text {
            value,
            lossy: false,
        } => Some(value.trim().to_owned()).filter(|v| !v.is_empty()),
        _ => None,
    }
}

fn parameters_in(hive: &registry::Hive) -> Option<Parameters> {
    // A stale control set can name an entirely different database or drive.
    let set = ControlSets::read(hive).current?;
    let key = hive.key(&format!(r"{}\{PARAMETERS}", control_set_name(set)))?;
    let text = |name: &str| {
        let value = key.value(name)?;
        match decode(value.data_type(), &value.data().ok()?) {
            Data::Text {
                value,
                lossy: false,
            } => Some(value.trim().to_owned()).filter(|v| !v.is_empty()),
            _ => None,
        }
    };
    Some(Parameters {
        database: text(DATABASE),
        logs: text(LOGS),
        working: text(WORKING),
    })
}

/// Protect the registry inputs even if the hive is dirty, unreadable or names a different
/// database. The user can explicitly choose logs without making the source hive writable.
pub(super) fn registry_inputs(database: &Path) -> Vec<PathBuf> {
    if !super::is_ntds_database(database) {
        return Vec::new();
    }
    let Some((hive, _)) = system_hive(&canonical(database)) else {
        return Vec::new();
    };
    let mut inputs = crate::registry::logs_next_to(&hive);
    inputs.push(hive);
    inputs
}

/// The parser subprocess runs at the root selected with auto-parse -d.
/// A scan of DC/C alone must not look inside DC/D or a parent collection.
fn in_collection(path: &Path) -> bool {
    std::env::var_os(super::REPORT_ENV).is_none()
        || std::env::current_dir().is_ok_and(|root| path.starts_with(canonical(&root)))
}

pub(super) fn volume_parent(volume: &Path) -> Option<&Path> {
    volume
        .parent()
        .filter(|p| is_volume(volume) && in_collection(p))
}

/// Never interpret adjacent computer directories as additional disks. Only inspect
/// siblings of a recognizable volume, and stop at its collection boundary.
pub(super) fn system_hive(database: &Path) -> Option<(PathBuf, PathBuf)> {
    system_hive_within(database, None)
}

pub(super) fn system_hive_within(
    database: &Path,
    boundary: Option<&Path>,
) -> Option<(PathBuf, PathBuf)> {
    let inside = |p: &Path| boundary.is_none_or(|root| p.starts_with(root)) && in_collection(p);
    for dir in database.parent()?.ancestors().take(MAX_UP + 1) {
        if !inside(dir) {
            break;
        }
        if let Some(hive) = hive_in(dir) {
            return Some((hive, dir.to_path_buf()));
        }
        if let Some(parent) = volume_parent(dir).filter(|p| inside(p)) {
            let mut found = subfolders(parent)
                .into_iter()
                .filter(|v| is_volume(v))
                .filter_map(|volume| Some((hive_in(&volume)?, volume)));
            if let Some(first) = found.next() {
                return found.next().is_none().then_some(first);
            }
        }
    }
    None
}

pub(super) fn hive_in(volume: &Path) -> Option<PathBuf> {
    let config = resolve(volume, &["Windows", "System32", "config"])?;
    let hive = child(&config, "SYSTEM")?;
    hive.symlink_metadata()
        .is_ok_and(|m| m.is_file())
        .then_some(hive)
}

/// The subfolders of `dir`, not links; none when there are more than a set of volume folders.
pub(super) fn subfolders(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for entry in entries.flatten() {
        if entry.file_type().is_ok_and(|t| t.is_dir()) {
            if found.len() == MAX_VOLUMES {
                return Vec::new();
            }
            found.push(entry.path());
        }
    }
    found.sort();
    found
}

/// The entry of `dir` named `name` in any case: the only one, never a link.
pub(super) fn child(dir: &Path, name: &str) -> Option<PathBuf> {
    let mut matches = std::fs::read_dir(dir).ok()?.flatten().filter(|entry| {
        entry.file_name().eq_ignore_ascii_case(name)
            && entry.file_type().is_ok_and(|t| !t.is_symlink())
    });
    let found = matches.next()?.path();
    matches.next().is_none().then_some(found)
}

/// The folder at `parts` under `dir` (names in any case), never through a link.
fn resolve(dir: &Path, parts: &[impl AsRef<str>]) -> Option<PathBuf> {
    let mut at = dir.to_path_buf();
    for part in parts {
        at = child(&at, part.as_ref())?;
    }
    at.symlink_metadata()
        .is_ok_and(|m| m.is_dir())
        .then_some(at)
}

/// `X:\a\b` as its drive letter (upper case) and folder names. `None` for network, device and
/// relative paths, and for paths that climb with `..`.
pub(super) fn split_drive(value: &str) -> Option<(u8, Vec<String>)> {
    let value = value.strip_prefix(r"\\?\").unwrap_or(value);
    let [drive, b':', ..] = value.as_bytes() else {
        return None;
    };
    if !drive.is_ascii_alphabetic() {
        return None;
    }
    Some((drive.to_ascii_uppercase(), path_parts(&value[2..])?))
}

fn path_parts(rest: &str) -> Option<Vec<String>> {
    if !(rest.is_empty() || rest.starts_with(['\\', '/'])) {
        return None;
    }
    let parts: Vec<String> = rest
        .split(['\\', '/'])
        .filter(|p| !p.is_empty() && *p != ".")
        .map(str::to_owned)
        .collect();
    if parts.iter().any(|p| p == ".." || p.contains(':')) {
        return None;
    }
    Some(parts)
}

/// The drive letter a volume folder is named after: `C`, `C:` or `C%3A` as collections name
/// it, or `%5C%5C.%5CC%3A` (`\\.\C:`) for a volume Velociraptor read as raw NTFS.
fn letter_of(volume: &Path) -> Option<u8> {
    const DEVICE: &str = "%5C%5C.%5C";
    let name = volume.file_name().and_then(OsStr::to_str)?;
    let name = name
        .get(..DEVICE.len())
        .filter(|prefix| prefix.eq_ignore_ascii_case(DEVICE))
        .map(|_| &name[DEVICE.len()..])
        .or_else(|| name.strip_prefix(r"\\.\"))
        .unwrap_or(name);
    let name = name
        .strip_suffix(':')
        .or_else(|| name.strip_suffix("%3A"))
        .or_else(|| name.strip_suffix("%3a"))
        .unwrap_or(name);
    match name.as_bytes() {
        [c] if c.is_ascii_alphabetic() => Some(c.to_ascii_uppercase()),
        _ => None,
    }
}

pub(crate) fn is_volume(path: &Path) -> bool {
    if letter_of(path).is_some() {
        return true;
    }
    let Some(name) = path.file_name().and_then(OsStr::to_str) else {
        return false;
    };
    name.get(..6)
        .is_some_and(|s| s.eq_ignore_ascii_case("volume"))
        && {
            let n = name[6..].strip_prefix('-').unwrap_or(&name[6..]);
            !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit())
        }
}

/// The volume folders of a collection, and the drive letters known for them.
pub(super) struct Layout {
    /// The folder holding the volume folders.
    root: Option<PathBuf>,
    /// Volume folders and their drive letters.
    known: Vec<(PathBuf, u8)>,
    /// The system volume, and the name of its Windows folder.
    system: PathBuf,
    windows: String,
}

impl Layout {
    /// `database`: the volume folder ntds.dit was collected in, and its drive letter.
    fn new(database: (PathBuf, u8), hive: &Path, system: &Path) -> Self {
        let mut layout = Self::system(hive, system);
        layout.known.push(database);
        layout
    }

    pub(super) fn system(hive: &Path, system: &Path) -> Self {
        let root = volume_parent(system).map(Path::to_path_buf);
        let mut known = Vec::new();
        if let Some(letter) = letter_of(system) {
            known.push((system.to_path_buf(), letter));
        }
        let windows = hive
            .strip_prefix(system)
            .ok()
            .and_then(|rest| rest.components().next())
            .map_or_else(
                || "Windows".to_owned(),
                |c| c.as_os_str().to_string_lossy().into_owned(),
            );
        Layout {
            root,
            known,
            system: system.to_path_buf(),
            windows,
        }
    }

    /// Do not even enumerate siblings on a drive-scoped scan. A flat export
    /// without a letter can take the registered database's drive letter only
    /// when the caller confirms the entire path under this Windows volume.
    pub(super) fn single_volume(hive: &Path, system: &Path, registered: &str) -> Self {
        let mut layout = Self::system(hive, system);
        layout.root = None;
        if layout.known.is_empty()
            && let Some((letter, _)) = split_drive(registered)
        {
            layout.known.push((system.to_path_buf(), letter));
        }
        layout
    }

    /// Resolve only variables with an unambiguous meaning on the captured system.
    /// Never expand environment variables from the analyst's own computer.
    fn system_parts(&self, value: &str) -> Option<Vec<String>> {
        Self::expand_system(value, &self.windows)
    }

    pub(super) fn expand_system(value: &str, windows: &str) -> Option<Vec<String>> {
        for (variable, under_windows) in [
            ("%SystemRoot%", true),
            ("%windir%", true),
            ("%SystemDrive%", false),
        ] {
            if let Some(start) = value.get(..variable.len())
                && start.eq_ignore_ascii_case(variable)
            {
                let rest = &value[variable.len()..];
                if rest.contains('%') {
                    return None;
                }
                let mut parts = path_parts(rest)?;
                if under_windows {
                    parts.insert(0, windows.to_owned());
                }
                return Some(parts);
            }
        }
        None
    }

    /// The folders the Windows path `value` may be in the collection: on a volume whose letter
    /// is known, else in the volume folders named after its letter, else in any volume folder.
    pub(super) fn map(&self, value: &str) -> Vec<PathBuf> {
        let value = value.trim();
        if value.starts_with('%') {
            return self
                .system_parts(value)
                .and_then(|parts| resolve(&self.system, &parts))
                .into_iter()
                .collect();
        }
        let Some((letter, parts)) = split_drive(value) else {
            return Vec::new();
        };
        self.drive_paths(letter, &parts)
    }

    fn drive_paths(&self, letter: u8, parts: &[String]) -> Vec<PathBuf> {
        let on = |volumes: &mut dyn Iterator<Item = &Path>| -> Vec<PathBuf> {
            let mut found: Vec<PathBuf> = volumes
                .filter_map(|volume| resolve(volume, parts))
                .collect();
            found.sort();
            found.dedup();
            found
        };
        let known: Vec<&Path> = self
            .known
            .iter()
            .filter(|(_, l)| *l == letter)
            .map(|(volume, _)| volume.as_path())
            .collect();
        if !known.is_empty() {
            return on(&mut known.into_iter());
        }
        let volumes = self.root.as_deref().map(subfolders).unwrap_or_default();
        let named: Vec<&PathBuf> = volumes
            .iter()
            .filter(|v| letter_of(v) == Some(letter))
            .collect();
        if !named.is_empty() {
            return on(&mut named.into_iter().map(PathBuf::as_path));
        }
        // Volume folders without a drive letter (`Volume-2`), never one known to be another.
        let other: Vec<&Path> = volumes
            .iter()
            .filter(|v| {
                is_volume(v)
                    && letter_of(v).is_none()
                    && !self.known.iter().any(|(volume, _)| volume == *v)
            })
            .map(PathBuf::as_path)
            .collect();
        on(&mut other.into_iter())
    }
}

/// `path` without its last components when they are `parts` (names in any case).
fn strip_suffix(path: &Path, parts: &[String]) -> Option<PathBuf> {
    let components: Vec<_> = path.components().collect();
    let start = components.len().checked_sub(parts.len())?;
    if start == 0 {
        return None;
    }
    let same = components[start..]
        .iter()
        .zip(parts)
        .all(|(c, p)| c.as_os_str().eq_ignore_ascii_case(p));
    same.then(|| components[..start].iter().collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn drive_paths() {
        assert_eq!(
            split_drive(r"E:\NTDSLogs\"),
            Some((b'E', vec!["NTDSLogs".to_owned()]))
        );
        assert_eq!(
            split_drive(r"\\?\c:\Windows\.\NTDS"),
            Some((b'C', vec!["Windows".to_owned(), "NTDS".to_owned()]))
        );
        assert_eq!(split_drive("D:"), Some((b'D', vec![])));
        for bad in [
            r"\\server\share\logs",
            r"NTDS\logs",
            r"C:NTDS",
            r"C:\Windows\..\NTDS",
            "",
        ] {
            assert_eq!(split_drive(bad), None, "{bad}");
        }
    }

    #[test]
    fn suffixes_match_in_any_case() {
        let path = Path::new("/case/KOFU/Volume-2/Windows/NTDS/ntds.dit");
        let parts: Vec<String> = ["windows", "ntds", "NTDS.DIT"].map(str::to_owned).into();
        assert_eq!(
            strip_suffix(path, &parts),
            Some(PathBuf::from("/case/KOFU/Volume-2"))
        );
        let other: Vec<String> = ["NTDS", "ntds.dit"].map(str::to_owned).into();
        assert_eq!(strip_suffix(Path::new("/x/Windows/ntds.dit"), &other), None);
    }

    fn mkdirs(root: &Path, dirs: &[&str]) {
        for dir in dirs {
            fs::create_dir_all(root.join(dir)).unwrap();
        }
    }

    fn layout(root: &Path, volume: &str, letter: u8, system: &str) -> Layout {
        let system = root.join(system);
        Layout::new(
            (root.join(volume), letter),
            &system.join("Windows/System32/config/SYSTEM"),
            &system,
        )
    }

    #[test]
    fn the_database_volume_maps_its_letter() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        mkdirs(
            root,
            &[
                "Volume-2/Windows/NTDS",
                "Volume-2/Windows/Logs",
                "Volume-3/Windows/Logs",
            ],
        );
        let l = layout(root, "Volume-2", b'C', "Volume-2");
        assert_eq!(
            l.map(r"C:\WINDOWS\logs"),
            vec![root.join("Volume-2/Windows/Logs")]
        );
        assert_eq!(
            l.map(r"%SystemRoot%\Logs"),
            vec![root.join("Volume-2/Windows/Logs")]
        );
        assert!(l.map(r"C:\Missing").is_empty());
        // Another drive in an image collection: any volume folder but the known one.
        mkdirs(root, &["Volume-3/NTDSLogs", "Volume-2/NTDSLogs"]);
        assert_eq!(l.map(r"E:\NTDSLogs"), vec![root.join("Volume-3/NTDSLogs")]);
    }

    #[test]
    fn live_collections_name_volumes_by_letter() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        mkdirs(
            root,
            &[
                "C/Windows/System32/config",
                "D/NTDS",
                "E/NTDSLogs",
                "F/NTDSLogs",
            ],
        );
        let l = layout(root, "D", b'D', "C");
        assert_eq!(l.map(r"e:\NTDSLogs"), vec![root.join("E/NTDSLogs")]);
        assert_eq!(l.map(r"D:\NTDS"), vec![root.join("D/NTDS")]);
        assert!(l.map(r"G:\NTDSLogs").is_empty(), "no volume G");
        assert!(l.map(r"\\server\logs").is_empty());
        assert!(l.map(r"%SystemRoot%x").is_empty());
    }

    use crate::persistence_hunter::checks::registry_tests::{Builder, Node};
    use flate2::read::GzDecoder;
    use std::io::Read;

    /// A SYSTEM hive whose current control set (2) names these folders; control set 1 names
    /// others, which must not be used.
    fn system_hive_bytes(database: &str, logs: &str, working: &str) -> Vec<u8> {
        let mut tree = Node::default();
        tree.number("Select", "Current", 2);
        let old = r"ControlSet001\Services\NTDS\Parameters";
        tree.text(old, DATABASE, r"Z:\Old\ntds.dit");
        tree.text(old, LOGS, r"Z:\Old");
        let set = r"ControlSet002\Services\NTDS\Parameters";
        tree.text(set, DATABASE, database);
        tree.text(set, LOGS, logs);
        tree.text(set, WORKING, working);
        Builder::new().hive(&tree, "SYSTEM")
    }

    fn museum(name: &str) -> Vec<u8> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("test_files/ntds/museum")
            .join(format!("{name}.gz"));
        let mut data = Vec::new();
        GzDecoder::new(fs::File::open(path).unwrap())
            .read_to_end(&mut data)
            .unwrap();
        data
    }

    fn put(root: &Path, path: &str, data: &[u8]) -> PathBuf {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, data).unwrap();
        path
    }

    /// A collection of the museum's domain controller: its hive on `system`, `ntds.dit` and the
    /// checkpoint at `database`, the log at `log`, with the registry values given.
    fn collection(
        root: &Path,
        system: &str,
        database: &str,
        log: &str,
        values: (&str, &str, &str),
    ) -> PathBuf {
        put(
            root,
            &format!("{system}/Windows/System32/config/SYSTEM"),
            &system_hive_bytes(values.0, values.1, values.2),
        );
        let ntds = put(root, &format!("{database}/ntds.dit"), &museum("ntds.dit"));
        put(root, &format!("{database}/edb.chk"), &museum("edb.chk"));
        put(root, &format!("{log}/edb.log"), &museum("edb.log"));
        ntds
    }

    fn replayed(database: &Path) -> super::super::Opened<'static> {
        let data: &'static [u8] = Box::leak(fs::read(database).unwrap().into_boxed_slice());
        super::super::open(data, database, true).unwrap()
    }

    #[test]
    fn the_current_control_set_is_read() {
        let hive = registry::Hive::from_bytes(system_hive_bytes(
            r"D:\NTDS\ntds.dit",
            r"E:\NTDSLogs",
            r"D:\NTDS",
        ))
        .unwrap();
        assert_eq!(
            parameters_in(&hive),
            Some(Parameters {
                database: Some(r"D:\NTDS\ntds.dit".into()),
                logs: Some(r"E:\NTDSLogs".into()),
                working: Some(r"D:\NTDS".into()),
            })
        );
    }

    #[test]
    fn a_database_under_a_system_variable_uses_the_registered_external_logs() {
        let dir = tempfile::tempdir().unwrap();
        let root = canonical(dir.path());
        let system = root.join("Volume-1");
        let db = collection(
            &root,
            "Volume-1",
            "Volume-1/Windows/NTDS",
            "E/Logs",
            (r"%SystemRoot%\NTDS\ntds.dit", r"E:\Logs", r"%windir%\NTDS"),
        );
        let hive = hive_in(&system).unwrap();
        for configured in [
            r"%SystemRoot%\NTDS\ntds.dit",
            r"%WINDIR%\NTDS\ntds.dit",
            r"%systemdrive%\Windows\NTDS\ntds.dit",
        ] {
            let layout = database_layout(&db, configured, &hive, &system).unwrap();
            assert_eq!(layout.map(r"E:\Logs"), [root.join("E/Logs")]);
            let copy = root.join("D/Windows/NTDS/ntds.dit");
            assert!(database_layout(&copy, configured, &hive, &system).is_none());
        }
        for invalid in [
            r"%SystemRoot%NTDS\ntds.dit",
            r"%SystemDrive%\..\Windows\NTDS\ntds.dit",
            r"%USERPROFILE%\Windows\NTDS\ntds.dit",
            r"%windir%\%UNKNOWN%\ntds.dit",
        ] {
            assert!(database_layout(&db, invalid, &hive, &system).is_none());
        }
        let opened = replayed(&db);
        assert!(matches!(
            opened.replay,
            super::super::Replay::Applied { .. }
        ));
        assert!(opened.logs_named_by.is_some());
    }

    #[test]
    fn logs_on_another_drive_of_a_live_collection_are_replayed() {
        let dir = tempfile::tempdir().unwrap();
        let root = canonical(dir.path()).join("DC01_2026");
        let ntds = collection(
            &root,
            "C",
            "D/NTDS",
            "E/NTDSLogs",
            (r"D:\NTDS\ntds.dit", r"E:\NTDSLogs", r"D:\NTDS"),
        );
        let found = folders(&ntds).unwrap();
        assert_eq!(found.logs, vec![root.join("E/NTDSLogs")]);
        assert_eq!(found.working, vec![root.join("D/NTDS")]);
        let opened = replayed(&ntds);
        let super::super::Replay::Applied { logs, .. } = &opened.replay else {
            panic!("{:?}", opened.replay);
        };
        let log = root
            .join("E")
            .join("NTDSLogs")
            .join("edb.log")
            .display()
            .to_string();
        assert_eq!(logs, &vec![log, "edb.chk".to_owned()]);
        assert!(
            opened
                .logs_named_by
                .as_deref()
                .is_some_and(|n| n.contains(r"E:\NTDSLogs") && n.contains("SYSTEM"))
        );
        // The log stream files of every named folder are inputs, never outputs.
        let inputs = super::super::log_files(&ntds);
        assert!(inputs.contains(&root.join("E/NTDSLogs/edb.log")));
    }

    #[test]
    fn logs_on_another_volume_of_an_image_collection_are_replayed() {
        let dir = tempfile::tempdir().unwrap();
        let root = canonical(dir.path()).join("DC01_2026");
        let ntds = collection(
            &root,
            "Volume-2",
            "Volume-2/Windows/NTDS",
            "Volume-3/NTDSLogs",
            (
                r"C:\Windows\NTDS\ntds.dit",
                r"E:\NTDSLogs",
                r"%SystemRoot%\NTDS",
            ),
        );
        let opened = replayed(&ntds);
        let super::super::Replay::Applied { logs, .. } = &opened.replay else {
            panic!("{:?}", opened.replay);
        };
        assert_eq!(
            logs,
            &vec![
                root.join("Volume-3")
                    .join("NTDSLogs")
                    .join("edb.log")
                    .display()
                    .to_string(),
                "edb.chk".to_owned(),
            ]
        );
        // The same stream in two volume folders: neither is chosen.
        put(&root, "Volume-4/NTDSLogs/edb.log", &museum("edb.log"));
        let ntds = root.join("Volume-2/Windows/NTDS/ntds.dit");
        let copy = canonical(dir.path()).join("copy");
        fs::create_dir_all(&copy).unwrap();
        let moved = copy.join("DC01");
        fs::rename(&root, &moved).unwrap();
        let ntds = moved.join(ntds.strip_prefix(&root).unwrap());
        let opened = replayed(&ntds);
        assert!(
            matches!(&opened.replay, super::super::Replay::Refused { reason, .. } if reason.contains("multiple")),
            "{:?}",
            opened.replay
        );
        assert_eq!(opened.logs_named_by, None);
    }

    #[test]
    fn a_database_away_from_the_path_the_registry_names_is_not_trusted() {
        let dir = tempfile::tempdir().unwrap();
        let root = canonical(dir.path()).join("DC01_2026");
        let ntds = collection(
            &root,
            "C",
            "C/exports",
            "E/NTDSLogs",
            (
                r"C:\Windows\NTDS\ntds.dit",
                r"E:\NTDSLogs",
                r"C:\Windows\NTDS",
            ),
        );
        assert_eq!(folders(&ntds), None);
        let opened = replayed(&ntds);
        assert!(
            !matches!(opened.replay, super::super::Replay::Applied { .. }),
            "{:?}",
            opened.replay
        );
        assert_eq!(opened.logs_named_by, None);
    }

    #[test]
    fn registered_database_discovery_is_limited_to_the_matching_volume() {
        let temp = tempfile::tempdir().unwrap();
        let root = canonical(temp.path());
        let system = root.join("Volume-1");
        let db = collection(
            &root,
            "Volume-1",
            "Volume-2/Directory",
            "Volume-3/Logs",
            (r"D:\directory\ntds.dit", r"E:\logs", r"D:\directory"),
        );
        put(&root, "AnotherDC/Directory/ntds.dit", b"unrelated");
        assert_eq!(external_database(&system), Some(db));
        put(&root, "Volume-4/Directory/ntds.dit", b"ambiguous");
        assert_eq!(external_database(&system), None);
    }

    #[test]
    fn image_staging_recognizes_ntds_logs_by_name_and_header() {
        use super::super::is_ntds_log_head;
        let log = museum("edb.log");
        let checkpoint = museum("edb.chk");
        let head = |data: &[u8]| data[..4096.min(data.len())].to_vec();
        assert!(is_ntds_log_head("edb.log", &head(&log)));
        assert!(is_ntds_log_head("EDB00003.LOG", &head(&log)));
        assert!(is_ntds_log_head("edb.chk", &head(&checkpoint)));
        assert!(!is_ntds_log_head("edb.chk", &head(&log)));
        assert!(!is_ntds_log_head("edb.log", b"2026-12-17 setup log"));
        assert!(!is_ntds_log_head("SRU.log", &head(&log)));
        assert!(!is_ntds_log_head("edbtmp.log", &head(&log)));
    }

    #[test]
    fn the_hive_is_found_above_the_database() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("HOST_2026");
        mkdirs(&root, &["C/Windows/System32/config", "D/NTDS"]);
        fs::write(root.join("C/Windows/System32/config/SYSTEM"), b"regf").unwrap();
        fs::write(root.join("D/NTDS/ntds.dit"), b"").unwrap();
        assert_eq!(
            system_hive(&root.join("D/NTDS/ntds.dit")),
            Some((
                root.join("C/Windows/System32/config/SYSTEM"),
                root.join("C")
            ))
        );
        mkdirs(&root, &["C/Windows/NTDS"]);
        assert_eq!(
            system_hive(&root.join("C/Windows/NTDS/ntds.dit")),
            Some((
                root.join("C/Windows/System32/config/SYSTEM"),
                root.join("C")
            ))
        );
        // Two systems at the same level: neither.
        mkdirs(&root, &["X/Windows/System32/config"]);
        fs::write(root.join("X/Windows/System32/config/SYSTEM"), b"regf").unwrap();
        assert_eq!(system_hive(&root.join("D/NTDS/ntds.dit")), None);
    }

    #[test]
    fn a_missing_current_set_must_not_select_an_old_ntds_location() {
        for current in [None, Some(2)] {
            let mut tree = Node::default();
            if let Some(current) = current {
                tree.number("Select", "Current", current);
            }
            let obsolete = r"ControlSet001\Services\NTDS\Parameters";
            tree.text(obsolete, DATABASE, r"C:\NTDS\ntds.dit");
            tree.text(obsolete, LOGS, r"E:\OldLogs");
            let hive = registry::Hive::from_bytes(Builder::new().hive(&tree, "SYSTEM")).unwrap();
            assert_eq!(parameters_in(&hive), None);
        }
    }

    #[test]
    fn the_registered_database_must_match_the_collected_drive_letter() {
        let dir = tempfile::tempdir().unwrap();
        let root = canonical(dir.path());
        let db = collection(
            &root,
            "C",
            "F/NTDS",
            "E/Logs",
            (r"D:\NTDS\ntds.dit", r"E:\Logs", r"D:\NTDS"),
        );
        assert_eq!(folders(&db), None);
    }

    #[test]
    fn an_unidentified_volume_cannot_borrow_a_known_drives_log_folder() {
        let dir = tempfile::tempdir().unwrap();
        let root = canonical(dir.path());
        let db = collection(
            &root,
            "C",
            "Volume-3/NTDS",
            "E/Logs",
            (r"D:\NTDS\ntds.dit", r"E:\Logs", r"D:\NTDS"),
        );
        mkdirs(&root, &["D/NTDS"]);
        assert_eq!(folders(&db), None);
        let registered = root.join("D/NTDS/ntds.dit");
        fs::copy(&db, &registered).unwrap();
        assert!(folders(&registered).is_some());
        assert_eq!(external_database(&root.join("C")), Some(registered));
    }

    #[test]
    fn an_unrecovered_system_hive_cannot_redirect_database_selection() {
        let dir = tempfile::tempdir().unwrap();
        let root = canonical(dir.path());
        let db = collection(
            &root,
            "C",
            "D/NTDS",
            "E/Logs",
            (r"D:\NTDS\ntds.dit", r"E:\Logs", r"D:\NTDS"),
        );
        let hive = root.join("C/Windows/System32/config/SYSTEM");
        let mut data = fs::read(&hive).unwrap();
        data[4..8].copy_from_slice(&2u32.to_le_bytes());
        let checksum = data[..508]
            .as_chunks::<4>()
            .0
            .iter()
            .fold(0u32, |sum, bytes| sum ^ u32::from_le_bytes(*bytes));
        data[508..512].copy_from_slice(&checksum.to_le_bytes());
        fs::write(&hive, data).unwrap();
        assert_eq!(folders(&db), None);
        assert_eq!(external_database(&root.join("C")), None);
    }

    #[test]
    fn a_sibling_computer_is_not_a_volume() {
        let dir = tempfile::tempdir().unwrap();
        let root = canonical(dir.path());
        let db = collection(
            &root,
            "DC01",
            "DC02/Windows/NTDS",
            "DC03/Logs",
            (r"D:\Windows\NTDS\ntds.dit", r"E:\Logs", r"D:\Windows\NTDS"),
        );
        assert_eq!(folders(&db), None);
        let layout = layout(&root, "D", b'D', "C");
        assert!(layout.map(r"E:\Logs").is_empty());
    }

    #[test]
    fn local_stream_uses_the_registered_working_directory_for_its_checkpoint() {
        let dir = tempfile::tempdir().unwrap();
        let root = canonical(dir.path());
        let db = collection(
            &root,
            "C",
            "D/NTDS",
            "D/NTDS",
            (r"D:\NTDS\ntds.dit", r"D:\NTDS", r"E:\Working"),
        );
        let working = root.join("E/Working");
        fs::create_dir_all(&working).unwrap();
        let checkpoint = working.join("edb.chk");
        fs::rename(root.join("D/NTDS/edb.chk"), &checkpoint).unwrap();
        let opened = replayed(&db);
        let super::super::Replay::Applied { logs, .. } = &opened.replay else {
            panic!("{:?}", opened.replay);
        };
        assert!(
            logs.iter().any(|name| Path::new(name) == checkpoint),
            "{logs:?}"
        );
        let bytes = fs::read(&db).unwrap();
        let explicit = super::super::open_with_logs_in(&bytes, &db, db.parent(), true).unwrap();
        assert!(
            !matches!(explicit.replay, super::super::Replay::Applied { ref logs, .. } if logs.iter().any(|name| Path::new(name) == checkpoint))
        );
    }

    #[test]
    fn no_fallback_to_a_stale_windows_log_after_ambiguous_registered_streams() {
        let dir = tempfile::tempdir().unwrap();
        let root = canonical(dir.path());
        let db = collection(
            &root,
            "Volume-2",
            "Volume-2/Windows/NTDS",
            "Volume-3/Logs",
            (r"C:\Windows\NTDS\ntds.dit", r"E:\Logs", r"C:\Windows\NTDS"),
        );
        put(&root, "Volume-4/Logs/edb.log", &museum("edb.log"));
        put(&root, "Volume-2/Windows/Logs/edb.log", &museum("edb.log"));
        assert!(
            matches!(replayed(&db).replay, super::super::Replay::Refused { ref reason, .. } if reason.contains("multiple"))
        );
    }

    #[test]
    fn ese_recover_protects_the_discovery_hive_and_its_logs_even_with_clobber() {
        use crate::cli::EseRecoverOptions;
        let dir = tempfile::tempdir().unwrap();
        let root = canonical(dir.path());
        let db = collection(
            &root,
            "C",
            "D/NTDS",
            "E/Logs",
            (r"D:\NTDS\ntds.dit", r"E:\Logs", r"D:\NTDS"),
        );
        let config = root.join("C/Windows/System32/config");
        for name in ["system.LOG1", "SYSTEM.log2", "SYSTEM.LOG", "SYSTEM"] {
            let output = config.join(name);
            if !output.is_file() {
                fs::write(&output, b"original").unwrap();
            }
            let original = fs::read(&output).unwrap();
            let code = crate::ese_recover::run(&EseRecoverOptions {
                filepath: db.clone(),
                output: output.clone(),
                clobber: true,
                ..Default::default()
            });
            assert_eq!(code, 1, "{name} was overwritten");
            assert_eq!(fs::read(&output).unwrap(), original);
        }
    }

    #[test]
    fn velociraptor_volume_folders_are_volumes() {
        for (system, database, logs) in [
            (
                "uploads/auto/C%3A",
                "uploads/auto/D%3A/NTDS",
                "uploads/auto/E%3A/Logs",
            ),
            (
                "uploads/ntfs/%5C%5C.%5CC%3A",
                "uploads/ntfs/%5c%5c.%5cD%3A/NTDS",
                "uploads/ntfs/%5C%5C.%5CE%3A/Logs",
            ),
        ] {
            let dir = tempfile::tempdir().unwrap();
            let root = canonical(dir.path());
            let db = collection(
                &root,
                system,
                database,
                logs,
                (r"D:\NTDS\ntds.dit", r"E:\Logs", r"D:\NTDS"),
            );
            let found = folders(&db).unwrap_or_else(|| panic!("{system}"));
            assert_eq!(found.logs, vec![root.join(logs)]);
            let opened = replayed(&db);
            assert!(
                matches!(opened.replay, super::super::Replay::Applied { .. }),
                "{system}: {:?}",
                opened.replay
            );
        }
        // A decoded folder name. On Windows `\\.\F:` is a device path, not a folder.
        #[cfg(unix)]
        assert_eq!(letter_of(Path::new(r"\\.\F:")), Some(b'F'));
        assert_eq!(letter_of(Path::new("%5C%5C.%5CVolume2")), None);
    }

    #[test]
    fn the_registered_sysvol_folder_on_another_volume_is_found() {
        let dir = tempfile::tempdir().unwrap();
        let root = canonical(dir.path()).join("DC01");
        let config = root.join("C/Windows/System32/config");
        for (sysvol, expected) in [
            (r"D:\SYSVOL\sysvol", Some(root.join("D/SYSVOL"))),
            (r"D:\SYSVOL", Some(root.join("D/SYSVOL"))),
            (r"C:\Windows\SYSVOL\sysvol", None),
            (r"%SystemRoot%\SYSVOL\sysvol", None),
            (r"E:\SYSVOL\sysvol", None),
        ] {
            let mut tree = Node::default();
            tree.number("Select", "Current", 1);
            tree.text(
                r"ControlSet001\Services\NTDS\Parameters",
                DATABASE,
                r"D:\NTDS\ntds.dit",
            );
            tree.text(
                r"ControlSet001\Services\Netlogon\Parameters",
                "SysVol",
                sysvol,
            );
            put(&config, "SYSTEM", &Builder::new().hive(&tree, "SYSTEM"));
            // Collections may skip the SYSVOL\sysvol junction and keep only SYSVOL\domain.
            fs::create_dir_all(root.join("D/SYSVOL/domain/Policies")).unwrap();
            fs::create_dir_all(root.join("C/Windows/SYSVOL/domain/Policies")).unwrap();
            assert_eq!(registered_sysvol(&root.join("C")), expected, "{sysvol}");
        }
    }
}
