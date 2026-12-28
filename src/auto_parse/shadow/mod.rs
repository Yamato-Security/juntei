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

//! Kumade exports each volume and its shadow copies as separate directory
//! trees. Keep the parsed inventories independent, but link repeated rows.

use super::{Host, InputInventory, dot_relative, safe_component};
use chrono::{DateTime, Utc};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use tempfile::TempDir;

mod discovery;
mod findings;
mod process;
mod rows;
#[cfg(test)]
mod tests;
pub(super) use discovery::Candidates;
pub(super) use process::Comparison;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize)]
pub(super) enum Kind {
    Live,
    CollectorSnapshot,
    Historical,
}

#[derive(Clone, Debug, Serialize)]
pub(super) struct Source {
    #[serde(rename = "SourceVolume")]
    volume: String,
    #[serde(rename = "KumadeSourceID")]
    pub(super) id: String,
    #[serde(rename = "SourceKind")]
    pub(super) kind: Kind,
    #[serde(rename = "ShadowCopyID")]
    snapshot_id: Option<String>,
    #[serde(rename = "ShadowCopyCreatedUTC")]
    created: Option<String>,
    #[serde(skip)]
    pub(super) collection: PathBuf,
    #[serde(skip)]
    root: PathBuf,
    #[serde(skip)]
    exclude: Vec<PathBuf>,
    #[serde(skip)]
    pub(super) view: Option<PathBuf>,
}

pub(crate) const FIELDS: [&str; 5] = [
    "SourceVolume",
    "KumadeSourceID",
    "SourceKind",
    "ShadowCopyID",
    "ShadowCopyCreatedUTC",
];

impl Source {
    fn new(collection: &Path, root: &Path, id: &str, volume: &str) -> Self {
        Self {
            volume: volume.to_owned(),
            id: id.to_owned(),
            kind: Kind::Live,
            snapshot_id: None,
            created: None,
            collection: collection.to_owned(),
            root: root.to_owned(),
            exclude: Vec::new(),
            view: None,
        }
    }

    pub(super) fn order(&self) -> (Kind, Reverse<Option<DateTime<Utc>>>, &str) {
        let time = self.created.as_deref().and_then(|s| s.parse().ok());
        (self.kind, Reverse(time), &self.id)
    }

    pub(super) fn relative(&self, evidence: &Path) -> PathBuf {
        dot_relative(evidence, &self.root)
    }

    pub(super) fn inventory(
        &self,
        evidence: &Path,
        placeholders: Option<&HashMap<PathBuf, u64>>,
    ) -> InputInventory {
        if let Some(view) = &self.view {
            let root = view.join(self.relative(evidence));
            let mut inv = InputInventory::scan(&root, None);
            // Command lines are always evidence-relative. Only their working
            // directory changes when a nested copy needs to be isolated.
            for path in inv
                .mfts
                .iter_mut()
                .chain(&mut inv.logfiles)
                .chain(&mut inv.journals)
            {
                *path = self
                    .root
                    .join(path.strip_prefix(&root).expect("file in isolated view"));
            }
            inv
        } else {
            // Do not silently pull an NTDS, SYSVOL or CA database from a
            // different point in time on another drive.
            InputInventory::scan(&self.root, placeholders)
        }
    }
}

pub(super) fn same_source(a: &serde_json::Value, b: &serde_json::Value) -> bool {
    a.get("KumadeSourceID") == b.get("KumadeSourceID")
}

pub(super) fn unique_folders(hosts: &mut [Host]) {
    let mut collections = HashMap::<PathBuf, String>::new();
    let mut used = HashSet::new();
    let mut unique = |base: &str| {
        let mut candidate = base.to_owned();
        let mut number = 2;
        while !used.insert(candidate.to_ascii_lowercase()) {
            candidate = format!("{base}_{number}");
            number += 1;
        }
        candidate
    };
    for host in hosts {
        let known = host
            .shadow
            .as_ref()
            .and_then(|s| collections.get(&s.collection));
        let first = known.is_none();
        if let Some(comp) = known {
            host.computer.clone_from(comp);
        } else {
            let folder = unique(&host.folder);
            if folder != host.folder {
                host.computer.clone_from(&folder);
            }
            host.folder = folder;
            if let Some(src) = &host.shadow {
                collections.insert(src.collection.clone(), host.computer.clone());
            }
        }
        // Reserve the unsuffixed host folder for the current inventory,
        // even if the only evidence supplied was an older snapshot.
        if let Some(src) = &host.shadow
            && (!first || src.kind == Kind::Historical)
        {
            let mut suffix = safe_component(&src.id);
            suffix.truncate(110);
            host.folder = unique(&format!("{}__{suffix}", safe_component(&host.computer)));
        }
    }
}

/// A legacy C/VSS1_… tree sits *inside* the live parser's recursive search.
/// Give its live tasks an isolated working directory with the same relative
/// paths. No hard links (they would change link counts on the evidence), no
/// symlinks and no writes beside the input. Normal sibling exports need none.
pub(super) fn isolate(
    hosts: &mut [Host],
    evidence: &Path,
    output: &Path,
) -> io::Result<Vec<TempDir>> {
    let mut views = Vec::new();
    for source in hosts
        .iter_mut()
        .filter_map(|h| h.shadow.as_mut())
        .filter(|s| !s.exclude.is_empty())
    {
        let temp = tempfile::Builder::new()
            .prefix(super::WORK_DIR_PREFIX)
            .tempdir_in(output)?;
        let base = std::path::absolute(temp.path())?;
        let entries = walkdir::WalkDir::new(&source.root)
            .into_iter()
            .filter_entry(|e| !source.exclude.iter().any(|p| p == e.path()));
        for entry in entries {
            crate::interrupt::check()?;
            let entry = entry?;
            let path = entry.path();
            let dest = base.join(path.strip_prefix(evidence).map_err(io::Error::other)?);
            if entry.file_type().is_dir() {
                fs::create_dir_all(dest)?;
            } else if entry.file_type().is_file() {
                crate::image_files::materialize(path)?;
                let mut src = File::open(path)?;
                let meta = src.metadata()?;
                let mut target = File::create_new(dest)?;
                io::copy(&mut src, &mut target)?;
                let mut times = fs::FileTimes::new();
                if let Ok(t) = meta.modified() {
                    times = times.set_modified(t);
                }
                if let Ok(t) = meta.accessed() {
                    times = times.set_accessed(t);
                }
                target.set_times(times)?;
            }
        }
        source.view = Some(base);
        views.push(temp);
    }
    Ok(views)
}

// A historical row is suppressed in a combined export only. Analysts
// reading an individual source still see its complete inventory.
pub(crate) fn duplicate(row: &serde_json::Value) -> bool {
    row["SourceKind"] == "Historical"
        && row["KumadeSourceID"].is_string()
        && row["DuplicateOf"].as_str().is_some_and(|s| !s.is_empty())
}

/// Hash the collected bytes, not a path or hash supplied in an untrusted
/// manifest. Read only regular files discovered inside the selected volume.
fn file_hash(path: &Path) -> io::Result<rows::Hash> {
    crate::image_files::materialize(path)?;
    let mut file = File::open(path)?;
    let mut digest = Sha256::new();
    let mut buffer = vec![0; 128 * 1024];
    loop {
        crate::interrupt::check()?;
        let n = file.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        digest.update(&buffer[..n]);
    }
    Ok(digest.finalize().into())
}
