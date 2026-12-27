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

//! Collected Certificate Services database, log and checkpoint directories. Resolve only
//! captured drive letters and Windows variables. Never use the analyst's registry or drives.
use super::ntds::{self, Layout};
use registry::system::{ControlSets, control_set_name};
use registry::{Data, decode};
use std::path::{Path, PathBuf};

#[derive(Default)]
pub(crate) struct Directories {
    database: Option<String>,
    logs: Option<String>,
    system: Option<String>,
}

impl Directories {
    /// Relative directory to stage on this image volume. Never open a path from the hive
    /// directly. Unassigned volumes are disambiguated after staging, by the collected hive.
    pub(crate) fn image_folder(&self, drive: Option<char>) -> Option<PathBuf> {
        let database = self.database.as_ref()?;
        if database.starts_with('%') {
            return Layout::expand_system(database, "Windows")
                .map(|parts| parts.into_iter().collect());
        }
        let (letter, parts) = ntds::split_drive(database)?;
        if drive.is_some_and(|c| !c.eq_ignore_ascii_case(&char::from(letter))) {
            return None;
        }
        Some(parts.into_iter().collect())
    }
}

pub(crate) fn directories(hive: &registry::Hive) -> Option<Directories> {
    let set = control_set_name(ControlSets::read(hive).current?);
    let key = hive.key(&format!(r"{set}\Services\CertSvc\Configuration"))?;
    let text = |name| {
        let v = key.value(name)?;
        match decode(v.data_type(), &v.data().ok()?) {
            Data::Text {
                value,
                lossy: false,
            } if !value.trim().is_empty() && !value.trim().ends_with(':') => {
                Some(value.trim().to_owned())
            }
            _ => None,
        }
    };
    Some(Directories {
        database: text("DBDirectory"),
        logs: text("DBLogDirectory"),
        system: text("DBSystemDirectory"),
    })
}

/// Only sibling volumes of a single captured host are eligible. Respect a run scoped to C
/// itself, even when the hive points to a real D drive elsewhere on disk.
fn siblings(system: &Path, evidence: &Path) -> Vec<PathBuf> {
    let Some(parent) = ntds::volume_parent(system).filter(|p| p.starts_with(evidence)) else {
        return vec![];
    };
    let mut volumes = Vec::new();
    for dir in ntds::subfolders(parent) {
        if dir == system || !ntds::is_volume(&dir) {
            continue;
        }
        // A second installation makes attribution ambiguous.
        if ["Windows", "client_info.json", "uploads"]
            .iter()
            .any(|n| ntds::child(&dir, n).is_some())
        {
            return vec![];
        }
        volumes.push(dir);
    }
    volumes
}

/// Scanning D is only needed when auto-parse selected the Windows volume as its host root.
/// A registration authorizes that exact folder only. For a partial collection with no SYSTEM
/// hive, or one whose hive is dirty and could not be recovered, the caller must confirm the CA
/// catalog on each candidate in the other volumes.
pub(crate) fn extra_inputs(system: &Path, evidence: &Path) -> Vec<PathBuf> {
    let system = ntds::canonical(system);
    let evidence = ntds::canonical(evidence);
    let volumes = siblings(&system, &evidence);
    if volumes.is_empty() {
        return Vec::new();
    }
    let probe = || {
        volumes
            .iter()
            .flat_map(|v| crate::util::find_files(v, crate::certlog::is_edb_name))
            .collect()
    };
    let Some(hive) = ntds::hive_in(&system) else {
        return probe();
    };
    // A dirty hive without its logs can name a stale folder, so don't follow it. It must not
    // hide a database that the same collection without any hive would have found.
    let Some(recovered) = ntds::recovered(&hive) else {
        return probe();
    };
    let Some(database) = directories(&recovered).and_then(|d| d.database) else {
        return vec![];
    };
    let folders = Layout::system(&hive, &system).map(&database);
    let [dir] = folders.as_slice() else {
        return vec![];
    };
    if !volumes.iter().any(|v| dir.starts_with(v)) {
        return vec![];
    }
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| {
            entry.file_type().is_ok_and(|t| t.is_file())
                && crate::certlog::is_edb_name(&entry.file_name().to_string_lossy())
        })
        .map(|entry| entry.path())
        .collect()
}

pub(crate) struct Streams {
    pub(super) logs: Vec<PathBuf>,
    pub(super) working: Vec<PathBuf>,
    pub(super) hive: PathBuf,
}

impl Streams {
    pub(crate) fn inputs(&self) -> Vec<PathBuf> {
        self.logs
            .iter()
            .chain(&self.working)
            .flat_map(|dir| super::log_files_in(dir))
            .chain(crate::registry::logs_next_to(&self.hive))
            .chain([self.hive.clone()])
            .collect()
    }
}

/// The SYSTEM hive and its transaction logs are inputs even if recovery failed or
/// the configured directory pointed elsewhere. Protect them on a clobber run.
pub(crate) fn registry_inputs(database: &Path, boundary: &Path) -> Vec<PathBuf> {
    let boundary = ntds::canonical(boundary);
    let Some((hive, _)) = ntds::system_hive_within(&ntds::canonical(database), Some(&boundary))
    else {
        return vec![];
    };
    let mut files = crate::registry::logs_next_to(&hive);
    files.push(hive);
    files
}

/// Trust the registered stream only for the captured database directory it names. A backup
/// elsewhere in the collection must use its own adjacent logs.
pub(crate) fn streams(database: &Path, boundary: &Path) -> Option<Streams> {
    let canonical = ntds::canonical(database);
    let boundary = ntds::canonical(boundary);
    let (hive, system) = ntds::system_hive_within(&canonical, Some(&boundary))?;
    let dirs = directories(&ntds::recovered(&hive)?)?;
    let volumes = siblings(&system, &boundary);
    let belongs =
        |path: &Path| path.starts_with(&system) || volumes.iter().any(|v| path.starts_with(v));
    if !belongs(&canonical) {
        return None;
    }
    let registered = dirs.database.as_deref()?;
    let layout = if volumes.is_empty() {
        Layout::single_volume(&hive, &system, registered)
    } else {
        Layout::system(&hive, &system)
    };
    let dbs = layout.map(registered);
    if dbs.len() != 1 || canonical.parent()? != dbs[0] {
        return None;
    }
    let map = |value: Option<String>| {
        value
            .map(|v| layout.map(&v))
            .unwrap_or_default()
            .into_iter()
            .filter(|dir| belongs(dir))
            .collect()
    };
    Some(Streams {
        logs: map(dirs.logs),
        working: map(dirs.system),
        hive,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::persistence_hunter::checks::registry_tests::{Builder, Node};
    use flate2::read::GzDecoder;
    use std::{fs, io::Read};

    fn put(path: &Path, contents: &[u8]) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }

    fn system(root: &Path, directory: &str) -> PathBuf {
        let mut tree = Node::default();
        tree.number("Select", "Current", 2);
        tree.text(
            r"ControlSet001\Services\CertSvc\Configuration",
            "DBDirectory",
            r"D:\Stale",
        );
        let key = r"ControlSet002\Services\CertSvc\Configuration";
        tree.text(key, "DBDirectory", directory);
        tree.text(key, "DBLogDirectory", r"E:\Logs");
        tree.text(key, "DBSystemDirectory", r"%SystemRoot%\Checkpoint");
        let file = root.join("C/Windows/System32/config/SYSTEM");
        put(&file, &Builder::new().hive(&tree, "SYSTEM"));
        file
    }

    #[test]
    fn certlog_replays_only_the_registered_copy_with_its_own_logs_and_checkpoint() {
        let tmp = tempfile::tempdir().unwrap();
        let root = ntds::canonical(tmp.path());
        let hive = system(&root, r"d:\pki\Ca");
        let dirs = directories(&ntds::recovered(&hive).unwrap()).unwrap();
        assert_eq!(dirs.image_folder(Some('D')), Some(PathBuf::from("pki/Ca")));
        assert_eq!(dirs.image_folder(Some('C')), None);
        let db = root.join("D/PKI/CA/Example-CA.edb");
        let backup = root.join("D/PKI/Backup/Example-CA.edb");
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("test_files/certlog/synthetic");
        for item in fs::read_dir(&fixture).unwrap().flatten() {
            if item.path().extension().is_none_or(|ext| ext != "gz") {
                continue;
            }
            let mut bytes = Vec::new();
            GzDecoder::new(fs::File::open(item.path()).unwrap())
                .read_to_end(&mut bytes)
                .unwrap();
            let file = item.path().with_extension("");
            let name = file.file_name().unwrap();
            match file.extension().unwrap().to_str().unwrap() {
                "edb" => {
                    put(&db, &bytes);
                    put(&backup, &bytes);
                }
                "log" => put(&root.join("E/Logs").join(name), &bytes),
                "chk" => put(&root.join("C/Windows/Checkpoint").join(name), &bytes),
                _ => unreachable!(),
            }
        }
        assert_eq!(
            extra_inputs(&root.join("C"), &root),
            std::slice::from_ref(&db)
        );
        assert!(extra_inputs(&root.join("C"), &root.join("C")).is_empty());
        assert!(streams(&backup, &root).is_none());
        assert!(streams(&db, &root.join("D")).is_none());
        let streams = streams(&db, &root).unwrap();
        let protected = streams.inputs();
        for path in [
            &hive,
            &root.join("C/Windows/Checkpoint/edb.chk"),
            &root.join("E/Logs/edb.log"),
        ] {
            assert!(protected.contains(path), "{path:?}");
        }
        let data = fs::read(&db).unwrap();
        let open = |replay| super::super::open_certlog(&data, &db, replay, Some(&streams)).unwrap();
        assert!(matches!(open(false).replay, super::super::Replay::Disabled));
        let recovered = open(true);
        assert!(
            matches!(&recovered.replay, super::super::Replay::Applied { logs,.. } if logs.iter().any(|n| n.ends_with("edb.chk")))
        );
        assert_eq!(recovered.db.rows("Requests").unwrap().count(), 16);
        assert_eq!(fs::read(&db).unwrap(), data);
    }

    #[test]
    fn an_unrecoverable_hive_falls_back_to_probing_the_other_volumes() {
        let tmp = tempfile::tempdir().unwrap();
        let root = ntds::canonical(tmp.path());
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("test_files/certlog/synthetic/EXAMPLE-CA.edb.gz");
        let mut bytes = Vec::new();
        GzDecoder::new(fs::File::open(fixture).unwrap())
            .read_to_end(&mut bytes)
            .unwrap();
        let db = root.join("D/PKI/Moved/Example-CA.edb");
        put(&db, &bytes);
        // other_volumes returns canonical paths (with \\?\ on Windows).
        let db = db.canonicalize().unwrap();
        put(&root.join("D/Other/not-a-ca.edb"), b"");
        let c = root.join("C");
        let found = || crate::certlog::other_volumes(&c, &root);
        // A clean hive's registration is followed, and here it names another folder.
        let hive = system(&root, r"D:\Stale");
        assert!(found().is_empty());
        // Without its logs, a dirty hive is ignored as if it were missing.
        let mut data = fs::read(&hive).unwrap();
        data[4] = data[4].wrapping_add(1);
        fs::write(&hive, &data).unwrap();
        assert!(ntds::recovered(&hive).is_none());
        assert_eq!(found(), std::slice::from_ref(&db));
        fs::remove_file(&hive).unwrap();
        assert_eq!(found(), [db]);
    }

    #[test]
    fn an_unlettered_volume_can_replay_its_own_registered_stream_only() {
        let tmp = tempfile::tempdir().unwrap();
        let root = ntds::canonical(tmp.path());
        let volume = root.join("FlatCA");
        let db = volume.join("PKI/Active/Example.edb");
        let logs = volume.join("CA-Logs");
        let checkpoint = volume.join("Windows/Checkpoint");
        let hive = volume.join("Windows/System32/config/SYSTEM");
        let key = r"ControlSet001\Services\CertSvc\Configuration";
        let mut tree = Node::default();
        tree.number("Select", "Current", 1);
        tree.text(key, "DBDirectory", r"C:\PKI\Active");
        tree.text(key, "DBLogDirectory", r"c:\ca-logs");
        tree.text(key, "DBSystemDirectory", r"%SystemRoot%\Checkpoint");
        put(&hive, &Builder::new().hive(&tree, "SYSTEM"));
        put(&db, b"");
        put(&logs.join("edb.log"), b"");
        put(&checkpoint.join("edb.chk"), b"");
        let located = streams(&db, &volume).unwrap();
        assert_eq!(located.logs, [logs]);
        assert_eq!(located.working, [checkpoint]);
        let other = volume.join("Backup/Example.edb");
        put(&other, b"");
        assert!(streams(&other, &volume).is_none());
        // A known drive letter cannot be reinterpreted to make the path fit.
        fs::rename(&volume, root.join("D")).unwrap();
        assert!(streams(&root.join("D/PKI/Active/Example.edb"), &root.join("D")).is_none());
    }

    #[test]
    fn certlog_stays_in_one_collection_and_never_follows_a_registry_escape() {
        let tmp = tempfile::tempdir().unwrap();
        let root = ntds::canonical(tmp.path());
        let c = root.join("C");
        put(&root.join("D/CA/test.edb"), b"");
        for value in [
            r"\\remote\share\CA",
            r"D:\..\D\CA",
            r"D:CA",
            r"D:",
            r"%APPDATA%\CA",
            r"C:\CA",
        ] {
            system(&root, value);
            assert!(extra_inputs(&c, &root).is_empty(), "{value}");
        }
        system(&root, r"D:\CA");
        assert!(streams(&root.join("D/CA/test.edb"), &root).is_some());
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(root.join("D/CA"), root.join("D/link")).unwrap();
            system(&root, r"D:\link");
            assert!(extra_inputs(&c, &root).is_empty());
            system(&root, r"D:\CA");
        }
        fs::create_dir_all(root.join("D/Windows/System32")).unwrap();
        assert!(extra_inputs(&c, &root).is_empty());
        assert!(streams(&root.join("D/CA/test.edb"), &root).is_none());
    }
}
