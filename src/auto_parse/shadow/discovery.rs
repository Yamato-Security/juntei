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

//! Resolve the names inside a Kumade export. Never follow a path from a
//! collection plan or take a drive name alone as proof of a common collection.

use super::{Kind, Source};
use crate::auto_parse::{
    Host, client_info, fallback_computer, safe_component, system_computer_name,
};
use chrono::{DateTime, NaiveDateTime, SecondsFormat, Utc};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader};
use std::path::{Path, PathBuf};

#[derive(Default)]
pub(in crate::auto_parse) struct Candidates(BTreeSet<PathBuf>);

impl Candidates {
    /// Called by the existing depth-limited Windows discovery walk. Include
    /// exports with only an MFT, user files or logs and no Windows directory.
    pub(in crate::auto_parse) fn observe(&mut self, path: &Path, directory: bool) {
        let Some(parent) = path.parent() else { return };
        let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
            return;
        };
        if directory {
            if named(name).is_some() || name.eq_ignore_ascii_case("Kumade") {
                self.0.insert(parent.to_owned());
            } else if nested(name).is_some() {
                self.0.insert(parent.to_owned());
                if let Some(root) = parent.parent() {
                    self.0.insert(root.to_owned());
                }
            }
        } else if name.eq_ignore_ascii_case("Plan.json")
            || name.eq_ignore_ascii_case("Manifest.jsonl")
            || name.eq_ignore_ascii_case("Manifest.json")
        {
            // A Kumade metadata directory is already discovered by name.
            if !parent
                .file_name()
                .is_some_and(|n| n.eq_ignore_ascii_case("Kumade"))
            {
                self.0.insert(parent.to_owned());
            }
        }
    }

    pub(in crate::auto_parse) fn discover(
        self,
        input: &Path,
        depth: usize,
        windows: &mut Vec<PathBuf>,
    ) -> io::Result<Vec<Host>> {
        let mut hosts = Vec::new();
        for parent in self.0 {
            let Ok(rel) = parent.strip_prefix(input) else {
                continue;
            };
            let budget = depth.saturating_sub(rel.components().count());
            if budget == 0 || hosts.iter().any(|h: &Host| parent.starts_with(&h.root)) {
                continue;
            }
            let mut group = collection(&parent, budget, windows, parent == input)?;
            if !group.is_empty() {
                windows.retain(|dir| !group.iter().any(|host| dir.starts_with(&host.root)));
                hosts.append(&mut group);
            }
        }
        // A single selected historical source is still historical. Never
        // inspect its siblings (or the parent plan) outside the input.
        if let Some(name) = input.file_name().and_then(|s| s.to_str())
            && let Some((volume, snap)) = named(name).or_else(|| {
                let drive = input.parent()?.file_name()?.to_str()?;
                if drive.len() == 1 && drive.as_bytes()[0].is_ascii_alphabetic() {
                    Some((drive.to_ascii_uppercase(), nested(name)?))
                } else {
                    None
                }
            })
        {
            let computer = system_computer_name(windows)
                .unwrap_or_else(|| collection_name(input.parent().unwrap_or(input)));
            let mut src = Source::new(input, input, name, &volume);
            src.snapshot(&snap, true)?;
            hosts.push(host(
                input,
                std::mem::take(windows),
                &computer,
                "snapshot directory",
                src,
            ));
        }
        Ok(hosts)
    }
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "PascalCase")]
struct Plan {
    // Skip Files, Coverage and other potentially large arrays while streaming.
    sources: Vec<Planned>,
}

#[derive(Default, Deserialize, Clone)]
#[serde(default, rename_all = "PascalCase")]
struct Planned {
    #[serde(alias = "SourceId", alias = "SourceID")]
    id: String,
    computer: String,
    root: String,
    snapshot: Option<Snapshot>,
}

#[derive(Default, Deserialize, Clone)]
#[serde(default, rename_all = "PascalCase")]
struct Snapshot {
    #[serde(alias = "SnapshotID")]
    snapshot_id: String,
    #[serde(alias = "CreatedUTC")]
    created_utc: String,
    original_root: String,
    original_volume: String,
    owned_by_collector: Option<bool>,
}

fn invalid(reason: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, reason.into())
}

fn stamp(time: &str) -> Option<String> {
    let time = [
        "%Y%m%dT%H%M%SZ",
        "%Y%m%d_%H%M%S",
        "%Y%m%d%H%M%S",
        "%Y-%m-%d_%H%M%S",
        "%Y-%m-%d_%H-%M-%S",
        "%Y-%m-%dT%H-%M-%SZ",
    ]
    .iter()
    .find_map(|f| NaiveDateTime::parse_from_str(time, f).ok())?;
    Some(time.and_utc().to_rfc3339_opts(SecondsFormat::Secs, true))
}

fn guid(id: &str) -> bool {
    id.len() == 36
        && id.bytes().enumerate().all(|(i, b)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                b == b'-'
            } else {
                b.is_ascii_hexdigit()
            }
        })
        && id.bytes().any(|b| b != b'0' && b != b'-')
}

fn named(name: &str) -> Option<(String, Snapshot)> {
    if name.len() < 1 + 5 + 14 + 1 + 36 {
        return None;
    }
    let ascii = name.to_ascii_uppercase();
    let (volume, rest) = ascii.rsplit_once("-VSS-")?;
    let (time, id) = rest.split_once('-')?;
    if volume.is_empty() || !guid(id) {
        return None;
    }
    Some((
        volume.to_string(),
        Snapshot {
            snapshot_id: id.to_ascii_lowercase(),
            created_utc: stamp(time)?,
            ..Snapshot::default()
        },
    ))
}

fn nested(name: &str) -> Option<Snapshot> {
    if !name.get(..3)?.eq_ignore_ascii_case("VSS") {
        return None;
    }
    let text = name.to_ascii_uppercase();
    let (n, time) = text.strip_prefix("VSS")?.split_once('_')?;
    if n.is_empty() || !n.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(Snapshot {
        created_utc: stamp(time)?,
        ..Snapshot::default()
    })
}

impl Source {
    fn snapshot(&mut self, s: &Snapshot, historical: bool) -> io::Result<()> {
        self.kind = if historical {
            Kind::Historical
        } else {
            Kind::CollectorSnapshot
        };
        if !s.snapshot_id.is_empty() {
            let id = s.snapshot_id.trim_matches(['{', '}']);
            if !guid(id) {
                return Err(invalid(format!("Invalid snapshot ID for {}", self.id)));
            }
            let id = id.to_ascii_lowercase();
            if self.snapshot_id.as_ref().is_some_and(|old| old != &id) {
                return Err(invalid(format!(
                    "Snapshot ID in the plan disagrees with {}",
                    self.id
                )));
            }
            self.snapshot_id = Some(id);
        }
        if !s.created_utc.is_empty() {
            let time = DateTime::parse_from_rfc3339(&s.created_utc)
                .map_err(|_| invalid(format!("Invalid snapshot creation time for {}", self.id)))?
                .with_timezone(&Utc);
            if let Some(prev) = &self.created
                && DateTime::parse_from_rfc3339(prev)
                    .is_ok_and(|t| t.timestamp() != time.timestamp())
            {
                return Err(invalid(format!(
                    "Snapshot time in the plan disagrees with {}",
                    self.id
                )));
            }
            self.created = Some(time.to_rfc3339_opts(SecondsFormat::AutoSi, true));
        }
        Ok(())
    }
}

fn children(root: &Path, directory: bool) -> io::Result<BTreeMap<String, PathBuf>> {
    let mut paths = BTreeMap::new();
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        if !(if directory { ty.is_dir() } else { ty.is_file() }) {
            continue;
        }
        let Some(name) = entry.file_name().to_str().map(str::to_ascii_uppercase) else {
            continue;
        };
        if paths.insert(name.clone(), entry.path()).is_some() {
            // Do not silently lose the baseline or scan one alias as live.
            if named(&name).is_some()
                || nested(&name).is_some()
                || (directory && name.len() == 1 && name.as_bytes()[0].is_ascii_alphabetic())
                || matches!(
                    name.as_str(),
                    "PLAN.JSON" | "MANIFEST.JSONL" | "MANIFEST.JSON" | "KUMADE"
                )
            {
                return Err(invalid("Ambiguous Kumade metadata or source directory"));
            }
            paths.insert(name, PathBuf::new());
        }
    }
    paths.retain(|_, p| !p.as_os_str().is_empty());
    Ok(paths)
}

/// Plan.json is authoritative. A restored export may have just Manifest.jsonl,
/// which still identifies the source and computer. Its CreatedUtc is a *file*
/// timestamp and must never be used as the creation time of a shadow copy.
fn metadata(
    parent: &Path,
    dirs: &BTreeMap<String, PathBuf>,
    has_names: bool,
) -> io::Result<BTreeMap<String, Planned>> {
    let mut out = BTreeMap::new();
    for root in dirs
        .get("KUMADE")
        .map(PathBuf::as_path)
        .into_iter()
        .chain([parent])
    {
        let paths = children(root, false)?;
        for name in ["PLAN.JSON", "MANIFEST.JSON"] {
            let Some(path) = paths.get(name) else {
                continue;
            };
            crate::image_files::materialize(path)?;
            let result = serde_json::from_reader::<_, Plan>(BufReader::new(File::open(path)?));
            let plan = match result {
                Ok(p) => p,
                Err(_) if root == parent && !has_names => continue,
                Err(e) => return Err(invalid(format!("Cannot read Kumade {name}: {e}"))),
            };
            for item in plan.sources {
                let key = item.id.to_ascii_uppercase();
                if dirs.contains_key(&key) && out.insert(key, item).is_some() {
                    return Err(invalid("Duplicate Kumade source ID"));
                }
            }
            if !out.is_empty() {
                return Ok(out);
            }
        }
        if let Some(path) = paths.get("MANIFEST.JSONL") {
            crate::image_files::materialize(path)?;
            let mut input = BufReader::new(File::open(path)?);
            let mut line = String::new();
            loop {
                use std::io::Read;
                const MAX: u64 = 4 << 20;
                crate::interrupt::check()?;
                line.clear();
                let n = input.by_ref().take(MAX + 1).read_line(&mut line)?;
                if n == 0 {
                    break;
                }
                if n as u64 > MAX {
                    return Err(invalid("Kumade manifest record exceeds 4 MiB"));
                }
                if line.trim().is_empty() {
                    continue;
                }
                let item: Planned = match serde_json::from_str(&line) {
                    Ok(row) => row,
                    Err(_) if root == parent && !has_names && out.is_empty() => break,
                    Err(e) => return Err(invalid(format!("Cannot read Kumade manifest: {e}"))),
                };
                let key = item.id.to_ascii_uppercase();
                if dirs.contains_key(&key) {
                    if let Some(prev) = out.get(&key)
                        && !prev.computer.eq_ignore_ascii_case(&item.computer)
                    {
                        return Err(invalid(
                            "Conflicting Kumade computer names for a single source",
                        ));
                    }
                    out.entry(key).or_insert(item);
                }
            }
            if !out.is_empty() {
                return Ok(out);
            }
        }
    }
    Ok(out)
}

fn host(
    root: &Path,
    windows: Vec<PathBuf>,
    computer: &str,
    origin: &'static str,
    source: Source,
) -> Host {
    Host {
        computer: computer.into(),
        hostname: computer.into(),
        source: origin,
        fqdn: None,
        root: root.into(),
        folder: safe_component(computer),
        windows,
        shadow: Some(source),
    }
}

/// A restored collection may retain only Kumade's HOST_yyyy-mm-dd_HH-MM-SS
/// directory name. Never strip an arbitrary host suffix that only looks numeric.
fn collection_name(root: &Path) -> String {
    let name = fallback_computer(root);
    if let Some((prefix, time)) = name.rsplit_once('_')
        && let Some((host, date)) = prefix.rsplit_once('_')
        && !host.is_empty()
        && date.len() == 10
        && time.len() == 8
        && stamp(&format!("{date}_{time}")).is_some()
    {
        return host.into();
    }
    name
}

fn drive_key(s: &str) -> String {
    s.trim_end_matches(['/', '\\', ':'])
        .trim_start_matches(r"\\?\")
        .to_ascii_uppercase()
}

fn original(s: &Snapshot, plan: &BTreeMap<String, Planned>) -> Option<String> {
    for path in [&s.original_root, &s.original_volume] {
        let key = drive_key(path);
        if key.is_empty() {
            continue;
        }
        if let Some((id, _)) = plan.iter().find(|(_, v)| {
            v.snapshot
                .as_ref()
                .is_none_or(|s| s.owned_by_collector == Some(true))
                && (drive_key(&v.root) == key
                    || v.snapshot.as_ref().is_some_and(|s| {
                        drive_key(&s.original_root) == key || drive_key(&s.original_volume) == key
                    }))
        }) {
            return Some(id.clone());
        }
        if key.len() == 1 && key.as_bytes()[0].is_ascii_alphabetic() {
            return Some(key);
        }
    }
    None
}

fn collection(
    parent: &Path,
    depth: usize,
    windows: &[PathBuf],
    direct: bool,
) -> io::Result<Vec<Host>> {
    let mut dirs = children(parent, true)?;
    if dirs.is_empty() {
        return Ok(Vec::new());
    }
    let drive = parent.file_name().and_then(|s| s.to_str()).unwrap_or("");
    let selected_drive = direct
        && drive.len() == 1
        && drive.as_bytes()[0].is_ascii_alphabetic()
        && dirs.keys().any(|key| nested(key).is_some());
    if selected_drive {
        // The analyst selected C itself. Never walk upwards for a plan or
        // inspect other drives outside that selection.
        dirs = BTreeMap::from([(drive.to_ascii_uppercase(), parent.to_owned())]);
    }
    let names = dirs.keys().any(|name| named(name).is_some());
    let plan = metadata(parent, &dirs, names)?;
    let mut sources = Vec::new();
    let mut volumes = BTreeSet::new();
    for (id, dir) in &dirs {
        let actual = dir.file_name().unwrap().to_string_lossy();
        let planned = plan.get(id).and_then(|p| p.snapshot.as_ref());
        if let Some((volume, snap)) = named(id) {
            let mut src = Source::new(parent, dir, &actual, &volume);
            src.snapshot(&snap, true)?;
            if let Some(s) = planned {
                if s.owned_by_collector == Some(true)
                    || original(s, &plan).is_some_and(|v| v != volume)
                {
                    return Err(invalid(format!(
                        "Kumade volume or ownership disagrees with {id}"
                    )));
                }
                src.snapshot(s, true)?;
            }
            volumes.insert(volume);
            sources.push(src);
        } else if let Some(s) = planned {
            let original_id = original(s, &plan);
            let historical = s.owned_by_collector.map_or_else(
                || original_id.as_ref().is_some_and(|name| name != id),
                |owned| !owned,
            );
            let volume = if historical {
                original_id.unwrap_or_else(|| id.clone())
            } else {
                id.clone()
            };
            let mut src = Source::new(parent, dir, &actual, &volume);
            src.snapshot(s, historical)?;
            volumes.insert(volume);
            sources.push(src);
        }
        if (depth >= 2 || selected_drive) && id.len() == 1 && id.as_bytes()[0].is_ascii_alphabetic()
        {
            for (child, root) in children(dir, true)? {
                if let Some(snap) = nested(&child) {
                    let mut src = Source::new(parent, &root, &format!("{id}-{child}"), id);
                    src.snapshot(&snap, true)?;
                    volumes.insert(id.clone());
                    sources.push(src);
                }
            }
        }
    }
    if sources.is_empty() {
        return Ok(Vec::new());
    }
    // A collector-owned VSS snapshot is the current source. Older copies
    // must never be relabelled "live" just because no current files arrived.
    for (id, dir) in &dirs {
        let other_drive = id.len() == 1
            && id.as_bytes()[0].is_ascii_alphabetic()
            && windows.iter().any(|w| w.parent() == Some(dir));
        if (volumes.contains(id) || plan.contains_key(id) || other_drive)
            && !sources.iter().any(|s| s.root == *dir)
        {
            // A legacy drive may be only a container for historical
            // directories. Inventing a live source invents a baseline.
            let children: Vec<_> = sources
                .iter()
                .filter(|s| s.root.parent() == Some(dir.as_path()))
                .map(|s| &s.root)
                .collect();
            if !children.is_empty()
                && fs::read_dir(dir)?.all(|e| e.is_ok_and(|e| children.contains(&&e.path())))
            {
                continue;
            }
            sources.push(Source::new(
                parent,
                dir,
                &dir.file_name().unwrap().to_string_lossy(),
                id,
            ));
        }
    }
    let mut snapshot_ids = BTreeSet::new();
    for src in &mut sources {
        if let Some(path) = dirs.get(&src.volume)
            && let Some(name) = path.file_name().and_then(|s| s.to_str())
        {
            src.volume = name.into();
        }
        if let Some(id) = &src.snapshot_id
            && !snapshot_ids.insert(id.clone())
        {
            return Err(invalid(
                "A shadow-copy ID occurs more than once in this collection",
            ));
        }
    }
    sources.sort_by(|a, b| a.order().cmp(&b.order()));
    let mut computers = BTreeSet::new();
    for src in &sources {
        if let Some(row) = plan.get(&src.id.to_ascii_uppercase())
            && !row.computer.is_empty()
        {
            computers.insert(row.computer.to_ascii_uppercase());
        }
    }
    if computers.len() > 1 {
        return Err(invalid("Conflicting computer names in Kumade sources"));
    }
    let (computer, origin) = if let Some(name) = computers.into_iter().next() {
        if name.len() > 128 || name.contains(['/', '\\']) || name.chars().any(char::is_control) {
            return Err(invalid("Invalid Kumade computer name"));
        }
        (name, "Kumade")
    } else if let Some((name, _)) = client_info(parent) {
        (name, "client_info.json")
    } else if let Some(name) = sources
        .iter()
        .filter(|s| s.kind != Kind::Historical)
        .find_map(|s| {
            system_computer_name(
                &windows
                    .iter()
                    .filter(|p| p.parent() == Some(&s.root))
                    .cloned()
                    .collect::<Vec<_>>(),
            )
        })
    {
        (name, "SYSTEM hive")
    } else {
        (collection_name(parent), "directory name")
    };
    let mut seen = BTreeSet::new();
    let mut roots = Vec::new();
    for src in &sources {
        if !seen.insert(src.id.to_ascii_uppercase()) {
            return Err(invalid("Ambiguous Kumade source name"));
        }
        let dirs = windows
            .iter()
            .filter(|p| {
                p.starts_with(&src.root)
                    && !sources.iter().any(|other| {
                        other.root.starts_with(&src.root)
                            && other.root != src.root
                            && p.starts_with(&other.root)
                    })
            })
            .cloned()
            .collect();
        let mut source = src.clone();
        source.exclude = sources
            .iter()
            .filter(|s| s.root != src.root && s.root.starts_with(&src.root))
            .map(|s| s.root.clone())
            .collect();
        roots.push(host(&src.root, dirs, &computer, origin, source));
    }
    Ok(roots)
}
