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

//! Read one parser record at a time. Index and link rows separately so that
//! even the first live row can list its matches in later files.
use super::{FIELDS, Source};
use crate::cli::AutoOutputType;
use anyhow::{Context, Result, ensure};
use redb::{ReadableTable, Table, TableDefinition};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufReader, BufWriter, Write};
use std::path::PathBuf;

pub(super) type Hash = [u8; 32];
type Counts = (&'static Hash, u32);
const ROWS: TableDefinition<Counts, (u64, u64)> = TableDefinition::new("rows");
const ADDED: [&str; 7] = [
    FIELDS[0],
    FIELDS[1],
    FIELDS[2],
    FIELDS[3],
    FIELDS[4],
    "AlsoInShadowCopies",
    "DuplicateOf",
];

pub(super) struct Parsed {
    pub source: u32,
    pub path: PathBuf,
    pub format: AutoOutputType,
    pub table: String,
    pub artifact: &'static str,
}

pub(super) fn relative<'a>(path: &'a str, prefix: &str) -> &'a str {
    let clean = path.strip_prefix("./").unwrap_or(path);
    if prefix.is_empty() {
        return clean;
    }
    clean
        .strip_prefix(prefix)
        .and_then(|p| p.strip_prefix('/'))
        .unwrap_or(path)
}

// SourceCreated / Modified / Accessed on LNK and Jump Lists describe
// the container, not embedded records. Extraction can change all three.
// Compare their contents directly and retain those times per source.
fn link_hashes(source: &Source, artifact: &str) -> Result<HashMap<String, Hash>> {
    let mut files = HashMap::new();
    for entry in walkdir::WalkDir::new(&source.root)
        .into_iter()
        .filter_entry(|e| !source.exclude.iter().any(|p| p == e.path()))
    {
        crate::interrupt::check()?;
        // Treat unreadable or oversized containers conservatively. Their
        // rows still participate, but no collection times are ignored.
        let Ok(entry) = entry else { continue };
        let name = entry.file_name().to_string_lossy();
        let limit = match artifact {
            "lnk" if crate::lnk::is_lnk_name(&name) => crate::lnk::MAX_LNK_SIZE,
            "jump-lists" if crate::jump_lists::is_jump_list_name(&name) => {
                crate::jump_lists::MAX_JUMP_LIST_SIZE
            }
            _ => continue,
        };
        if entry.file_type().is_file()
            && entry.metadata().is_ok_and(|m| m.len() <= limit)
            && let Ok(hash) = super::file_hash(entry.path())
        {
            let path = entry
                .path()
                .strip_prefix(&source.root)?
                .to_string_lossy()
                .replace('\\', "/");
            ensure!(
                files.insert(path, hash).is_none(),
                "ambiguous shortcut source path"
            );
        }
    }
    Ok(files)
}

fn normalize_path(value: &mut Value, prefix: &str) {
    if let Value::String(text) = value {
        let path = text.replace('\\', "/");
        let rel = relative(&path, prefix);
        if rel != path {
            *text = rel.to_owned();
        }
    }
}

impl Parsed {
    /// Only normalize fields that Juntei itself fills with evidence or
    /// extraction paths. An observed file name, registry value, or task
    /// Source that contains the same prefix is part of the record.
    fn comparison_bytes(&self, field: &str, value: &Value, prefix: &str) -> Result<Vec<u8>> {
        let output_folder = || {
            self.path
                .parent()
                .and_then(|p| p.parent())
                .and_then(|p| p.file_name()?.to_str())
                .unwrap_or("")
        };
        let path_prefix = match (self.artifact, field) {
            (_, "SourceFile" | "SourcePath")
            | ("amcache" | "gpo-analysis", "Source")
            | ("usb" | "system-info", "SoftwarePath")
            | ("system-info", "SamPath" | "SecurityPath")
            | ("logfile", "MFT-Source")
            | ("recycle-bin", "RecycledFile")
            | ("cryptnet-url-cache", "ContentFile")
            | (
                "defender-quarantine",
                "QuarantineFolder" | "EntryFile" | "ResourceRecordFile" | "ContentFile",
            ) => prefix,
            ("defender-quarantine", "ExtractedFile") | ("rdp-cache", "TileImage" | "Collage") => {
                output_folder()
            }
            ("defender-quarantine", "Content") if value.is_object() => {
                let mut content = value.clone();
                if let Some(file) = content.get_mut("File") {
                    normalize_path(file, prefix);
                }
                if let Some(file) = content.get_mut("ExtractedFile") {
                    normalize_path(file, output_folder());
                }
                return Ok(serde_json::to_vec(&content)?);
            }
            // The users who mounted a device or volume, each with their hive.
            ("usb", "User") if value.is_array() => {
                let mut users = value.clone();
                for user in users.as_array_mut().into_iter().flatten() {
                    if let Some(hive) = user.get_mut("SourcePath") {
                        normalize_path(hive, prefix);
                    }
                }
                return Ok(serde_json::to_vec(&users)?);
            }
            // A user's key also names its hive: `NTUSER.DAT (./C/Users/…/NTUSER.DAT) Software\…`.
            // CSV joins the keys into one cell. Only the hashed copy changes.
            ("usb", "SourceKeys") => {
                let hive = if prefix.is_empty() {
                    "(./".to_owned()
                } else {
                    format!("(./{prefix}/")
                };
                let strip = |key: &Value| match key {
                    Value::String(text) => Value::from(text.replace('\\', "/").replace(&hive, "(")),
                    other => other.clone(),
                };
                let keys = match value {
                    Value::Array(keys) => keys.iter().map(strip).collect(),
                    other => strip(other),
                };
                return Ok(serde_json::to_vec(&keys)?);
            }
            _ => return Ok(serde_json::to_vec(value)?),
        };
        let mut path = value.clone();
        normalize_path(&mut path, path_prefix);
        Ok(serde_json::to_vec(&path)?)
    }
}

fn fingerprint(
    file: &Parsed,
    base: &Sha256,
    row: &Value,
    prefix: &str,
    links: &HashMap<String, Hash>,
) -> Result<Hash> {
    let mut hash = base.clone();
    let verified_container = !links.is_empty()
        && row["SourceFile"].as_str().is_some_and(|s| {
            if let Some(digest) = links.get(relative(&s.replace('\\', "/"), prefix)) {
                hash.update(digest);
                true
            } else {
                false
            }
        });
    hash.update([u8::from(verified_container)]);
    for (k, v) in row.as_object().context("expected a parser record")? {
        if verified_container
            && matches!(
                k.as_str(),
                "SourceCreated" | "SourceModified" | "SourceAccessed"
            )
        {
            continue;
        }
        hash.update((k.len() as u64).to_le_bytes());
        hash.update(k.as_bytes());
        let bytes = file.comparison_bytes(k, v, prefix)?;
        hash.update((bytes.len() as u64).to_le_bytes());
        hash.update(bytes);
    }
    Ok(hash.finalize().into())
}

/// The nth identical occurrence in one source is paired only with the nth in
/// another. Equal rows in the same file remain distinct observations.
fn link(
    table: &mut Table<'_, Counts, (u64, u64)>,
    key: &Hash,
    index: u32,
    ids: &[&str],
    row: &mut Value,
) -> Result<()> {
    let (total, seen) = table
        .get((key, index))?
        .context("record changed between passes")?
        .value();
    ensure!(seen < total, "record count changed between passes");
    table.insert((key, index), (total, seen + 1))?;
    let mut copies = Vec::new();
    for item in table.range((key, 0)..=(key, u32::MAX))? {
        let (k, v) = item?;
        let other = k.value().1;
        if v.value().0 <= seen || other == index {
            continue;
        }
        if other < index {
            row["DuplicateOf"] = ids[other as usize].into();
            break;
        }
        copies.push(Value::from(ids[other as usize]));
    }
    row["AlsoInShadowCopies"] = copies.into();
    Ok(())
}

pub(super) fn annotate(
    db: &redb::Database,
    files: &[Parsed],
    sources: &[&Source],
    prefixes: &[String],
) -> Result<()> {
    let ids: Vec<_> = sources.iter().map(|s| s.id.as_str()).collect();
    let compare = files.iter().any(|f| f.source != files[0].source);
    // A transaction per artifact, always rolled back. The file only holds
    // hashes and counters. Its pages can be reused for the next parser.
    let mut links = HashMap::new();
    if compare && matches!(files[0].artifact, "lnk" | "jump-lists") {
        for (idx, src) in sources.iter().enumerate() {
            links.insert(idx, link_hashes(src, files[0].artifact)?);
        }
    }
    let empty = HashMap::new();
    let tx = db.begin_write()?;
    let mut index = tx.open_table(ROWS)?;
    for write in [false, true] {
        if !write && !compare {
            continue;
        }
        for f in files {
            crate::interrupt::check()?;
            let i = f.source as usize;
            let labels = serde_json::to_value(sources[i])?;
            let mut base = Sha256::new();
            base.update((f.table.len() as u64).to_le_bytes());
            base.update(f.table.as_bytes());
            f.visit(write, |row| {
                ensure!(
                    !ADDED.iter().any(|k| row.get(k).is_some()),
                    "reserved shadow-copy column already present"
                );
                if compare {
                    let hash =
                        fingerprint(f, &base, row, &prefixes[i], links.get(&i).unwrap_or(&empty))?;
                    if !write {
                        let n = index.get((&hash, f.source))?.map_or(0, |v| v.value().0);
                        index.insert((&hash, f.source), (n + 1, 0))?;
                        return Ok(());
                    }
                    link(&mut index, &hash, f.source, &ids, row)?;
                }
                let fields = row.as_object_mut().context("expected a parser record")?;
                fields.extend(labels.as_object().unwrap().clone());
                fields
                    .entry("AlsoInShadowCopies")
                    .or_insert_with(|| Value::Array(Vec::new()));
                fields.entry("DuplicateOf").or_insert(Value::Null);
                Ok(())
            })
            .with_context(|| format!("reading {} for shadow-copy comparison", f.path.display()))?;
        }
    }
    Ok(())
}

pub(super) fn cell(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.to_owned(),
        _ => v.to_string(),
    }
}

impl Parsed {
    pub(super) fn visit(
        &self,
        write: bool,
        mut visit: impl FnMut(&mut Value) -> Result<()>,
    ) -> Result<()> {
        let path = &self.path;
        ensure!(
            fs::symlink_metadata(path)?.is_file(),
            "invalid parser output"
        );
        let mut tmp = write
            .then(|| tempfile::NamedTempFile::new_in(path.parent().unwrap()))
            .transpose()?;
        {
            let input = BufReader::new(File::open(path)?);
            let mut out = tmp.as_mut().map(BufWriter::new);
            if self.format == AutoOutputType::Csv {
                let mut csv = csv::Reader::from_reader(input);
                let headers = csv.headers()?.clone();
                ensure!(
                    headers
                        .iter()
                        .collect::<std::collections::HashSet<_>>()
                        .len()
                        == headers.len()
                        && !headers.iter().any(|k| ADDED.contains(&k)),
                    "ambiguous or reserved CSV column name"
                );
                let mut writer = out.as_mut().map(csv::Writer::from_writer);
                if let Some(w) = &mut writer
                    && !headers.is_empty()
                {
                    w.write_record(headers.iter().chain(ADDED))?;
                }
                for record in csv.records() {
                    crate::interrupt::check()?;
                    let mut record = record?;
                    let mut row = Value::Object(
                        headers
                            .iter()
                            .zip(&record)
                            .map(|(k, v)| (k.to_owned(), Value::from(v)))
                            .collect(),
                    );
                    visit(&mut row)?;
                    if let Some(w) = &mut writer {
                        for key in ADDED {
                            record.push_field(&cell(&row[key]));
                        }
                        w.write_record(&record)?;
                    }
                }
                if let Some(w) = &mut writer {
                    w.flush()?;
                }
            } else {
                for input in serde_json::Deserializer::from_reader(input).into_iter::<Value>() {
                    crate::interrupt::check()?;
                    let mut row = input?;
                    if self.artifact == "amcache" && self.format == AutoOutputType::Json {
                        amcache(&mut row, &mut visit, write)?;
                    } else {
                        visit(&mut row)?;
                    }
                    if let Some(w) = &mut out {
                        if self.format == AutoOutputType::Json {
                            serde_json::to_writer_pretty(&mut *w, &row)?;
                        } else {
                            serde_json::to_writer(&mut *w, &row)?;
                        }
                        w.write_all(b"\n")?;
                    }
                }
            }
            if let Some(w) = &mut out {
                w.flush()?;
            }
        }
        if let Some(tmp) = tmp {
            tmp.persist(path)?;
        }
        Ok(())
    }
}

/// Pretty Amcache reports group records under one source. Compare the same
/// individual records as native JSONL, preserving the grouped report on disk.
fn amcache(
    report: &mut Value,
    visit: &mut impl FnMut(&mut Value) -> Result<()>,
    write: bool,
) -> Result<()> {
    let mut common = Map::new();
    let groups = ["Summary", "Findings", "Files", "Devices"];
    for (k, v) in report.as_object().context("expected an Amcache report")? {
        if !groups.contains(&k.as_str()) {
            common.insert(k.clone(), v.clone());
        }
    }
    let mut labels = Map::new();
    for group in groups {
        let Some(container) = report.get_mut(group) else {
            continue;
        };
        let records = if group == "Summary" {
            std::slice::from_mut(container)
        } else {
            container
                .as_array_mut()
                .context("expected Amcache records")?
                .as_mut_slice()
        };
        for record in records {
            let mut envelope = Value::Object(common.clone());
            envelope["RecordType"] = group.into();
            envelope["Record"] = record.take();
            visit(&mut envelope)?;
            *record = envelope["Record"].take();
            if write {
                for k in FIELDS {
                    labels.insert(k.to_owned(), envelope[k].take());
                }
                for k in ["AlsoInShadowCopies", "DuplicateOf"] {
                    record[k] = envelope[k].take();
                }
            }
        }
    }
    report.as_object_mut().unwrap().extend(labels);
    Ok(())
}
