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

//! Report an older observation only when the corresponding current file
//! could be compared. Absence alone cannot identify clearing or tampering.
use super::{
    Host, Kind, Source,
    rows::{self, Hash, Parsed},
};
use crate::time_display::OutputOffset;
use anyhow::{Result, ensure};
use chrono::{DateTime, SecondsFormat};
use evtx::{EvtxParser, ParserSettings};
use redb::{Database, ReadableTable, TableDefinition};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

pub(super) const ARTIFACT: &str = "shadow-copy-findings";
pub(super) const COLUMNS: [&str; 15] = [
    "Comp",
    "Artifact",
    "Finding",
    "SourceFile",
    "ComparedWith",
    "Timestamp",
    "TimeBasis",
    "KeyPath",
    "ValueName",
    "RecordID",
    "EventID",
    "Channel",
    "Provider",
    "RecordSHA256",
    "Note",
];

pub(super) struct Report<'a> {
    pub host: &'a Host,
    pub path: PathBuf,
    pub count: usize,
    pub gaps: usize,
}

struct ReportWriter<'a> {
    report: Report<'a>,
    writer: BufWriter<File>,
    compared_with: &'a str,
}

impl ReportWriter<'_> {
    fn add(&mut self, file: &str, finding: &str, mut row: Value) -> Result<()> {
        row["Comp"] = self.report.host.computer.as_str().into();
        row["Artifact"] = ARTIFACT.into();
        row["Finding"] = finding.into();
        row["SourceFile"] = file.into();
        row["ComparedWith"] = self.compared_with.into();
        serde_json::to_writer(&mut self.writer, &row)?;
        self.writer.write_all(b"\n")?;
        self.report.count += 1;
        Ok(())
    }

    fn gap(&mut self, file: &str, reason: &str) -> Result<()> {
        self.report.gaps += 1;
        self.add(file, "ComparisonUnavailable", json!({"Note":reason}))
    }
}

pub(super) fn compare<'a>(
    db: &Database,
    hosts: &[&'a Host],
    sources: &[&'a Source],
    prefixes: &[String],
    registry: &[Parsed],
    scratch: &Path,
    timezone: OutputOffset,
) -> Result<BTreeMap<u32, Report<'a>>> {
    let current = sources[0].kind != Kind::Historical;
    let mut reports = BTreeMap::new();
    for (i, src) in sources.iter().enumerate() {
        if src.kind == Kind::Historical {
            let path = scratch.join(format!("{i}.jsonl"));
            let writer = BufWriter::new(File::create_new(&path)?);
            let mut report = ReportWriter {
                report: Report {
                    host: hosts[i],
                    path,
                    count: 0,
                    gaps: 0,
                },
                writer,
                compared_with: if current { &sources[0].id } else { "" },
            };
            if !current {
                report.gap(
                    &format!("./{}", prefixes[i]),
                    "No current source for this volume.",
                )?;
            }
            reports.insert(i as u32, report);
        }
    }
    if current && !reports.is_empty() {
        compare_registry(db, registry, prefixes, &mut reports)?;
        compare_events(db, sources, prefixes, &mut reports, timezone)?;
    }
    // Consume the writers before the linking pass replaces these files.
    // Flushing alone leaves open handles that prevent replacement on Windows.
    reports
        .into_iter()
        .map(|(i, mut out)| {
            out.writer.flush()?;
            Ok((i, out.report))
        })
        .collect()
}

fn text<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().unwrap_or_default()
}

fn sha(value: &impl serde::Serialize) -> Result<Hash> {
    Ok(Sha256::digest(serde_json::to_vec(value)?).into())
}

/// Identify allocated registry objects by hive, key and value name. A key
/// last-write is shared by sibling values and does not prove that any one
/// of them was modified. Compare the value type and original bytes instead.
fn compare_registry(
    db: &Database,
    files: &[Parsed],
    prefixes: &[String],
    reports: &mut BTreeMap<u32, ReportWriter<'_>>,
) -> Result<()> {
    const LIVE: TableDefinition<&Hash, &Hash> = TableDefinition::new("registry");
    let tx = db.begin_write()?;
    let mut live = tx.open_table(LIVE)?;
    let mut hives = BTreeSet::new();
    let mut incomplete = BTreeSet::new();
    for file in files {
        let i = file.source;
        let mut gaps = BTreeSet::new();
        file.visit(false, |row| {
            if text(row, "AllocationStatus") != "allocated"
                || !matches!(text(row, "RecordType"), "key" | "value" | "default_value")
            {
                return Ok(());
            }
            let path = text(row, "SourcePath");
            let hive =
                rows::relative(&path.replace('\\', "/"), &prefixes[i as usize]).to_lowercase();
            let is_key = text(row, "RecordType") == "key";
            if i == 0 {
                hives.insert(hive.clone());
                // A key problem can mean a missing subkey or value. A value's
                // decoding warning (e.g. an eight-byte DWORD) does not hide
                // siblings. --raw-data retains its original bytes.
                let structural_error = is_key
                    && match &row["Problems"] {
                        Value::Array(a) => !a.is_empty(),
                        v => !rows::cell(v).is_empty(),
                    };
                if structural_error || text(row, "TransactionLogStatus") == "not_applied" {
                    incomplete.insert(hive.clone());
                }
            } else if !hives.contains(&hive) || incomplete.contains(&hive) {
                if gaps.insert(hive) {
                    reports.get_mut(&i).unwrap().gap(
                        path,
                        "No complete allocated inventory for the current hive.",
                    )?;
                }
                return Ok(());
            }
            let key_path = text(row, "KeyPath").to_lowercase();
            let parent = sha(&(&hive, "key", &key_path))?;
            let key = if is_key {
                parent
            } else {
                sha(&(
                    &hive,
                    "value",
                    &key_path,
                    text(row, "ValueName").to_lowercase(),
                ))?
            };
            let content = if is_key {
                [0; 32]
            } else {
                sha(&(text(row, "ValueType"), text(row, "ValueDataRaw")))?
            };
            if i == 0 {
                // The registry reader emits a key row only if there are no
                // values or the key has problems. A value also proves that its
                // containing key exists (including a formerly empty key).
                live.insert(&parent, &[0; 32])?;
                if !is_key && live.insert(&key, &content)?.is_some() {
                    incomplete.insert(hive);
                }
                return Ok(());
            }
            let finding = match live.get(&key)? {
                Some(previous) if previous.value() == &content => return Ok(()),
                Some(_) => "RegistryValueChanged",
                None if text(row, "RecordType") == "key" => "RegistryKeyOnlyInShadowCopy",
                None => "RegistryValueOnlyInShadowCopy",
            };
            let timestamp = row
                .get("KeyLastWrittenUTC")
                .unwrap_or(&row["KeyLastWritten"]);
            reports.get_mut(&i).unwrap().add(
                path,
                finding,
                json!({
                    "KeyPath":row["KeyPath"], "ValueName":row["ValueName"],
                    "Timestamp":timestamp, "TimeBasis":"KeyLastWritten",
                    "RecordSHA256":crate::util::hex_lower(&sha(&(&key,&content))?),
                }),
            )
        })?;
    }
    Ok(())
}

fn logs(source: &Source) -> Result<(BTreeMap<String, PathBuf>, bool)> {
    let mut complete = true;
    let mut files = BTreeMap::new();
    for entry in walkdir::WalkDir::new(&source.root)
        .into_iter()
        .filter_entry(|e| !source.exclude.iter().any(|p| p == e.path()))
    {
        crate::interrupt::check()?;
        let Ok(entry) = entry else {
            complete = false;
            continue;
        };
        let path = entry.path();
        if entry.file_type().is_file()
            && path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("evtx"))
        {
            let rel = path
                .strip_prefix(&source.root)?
                .to_string_lossy()
                .replace('\\', "/")
                .to_lowercase();
            ensure!(
                files.insert(rel, path.to_owned()).is_none(),
                "ambiguous EVTX path in {}",
                source.id
            );
        }
    }
    Ok((files, complete))
}

/// Return false for unreadable, truncated or partly decoded logs. In
/// particular, never turn an unreadable current log into an empty baseline.
fn visit_log(path: &Path, mut visit: impl FnMut(u64, &str, &Value) -> Result<()>) -> Result<bool> {
    if crate::image_files::materialize(path).is_err() {
        return Ok(false);
    }
    let Ok(mut parser) = EvtxParser::from_path(path) else {
        return Ok(false);
    };
    parser = parser.with_configuration(
        ParserSettings::new()
            .num_threads(1)
            .validate_checksums(true),
    );
    let header = parser.header();
    let data_size = path.metadata()?.len().saturating_sub(4096);
    let mut complete = header.header_block_size == 4096
        && header.validate_checksum()
        && data_size.is_multiple_of(65536)
        && data_size / 65536 >= u64::from(header.chunk_count);
    let expected_records = header.next_record_id > 1 && header.chunk_count != 0;
    let mut decoded = false;
    for record in parser.records_json_value() {
        crate::interrupt::check()?;
        let Ok(record) = record else {
            complete = false;
            continue;
        };
        let Some(t) = DateTime::from_timestamp(
            record.timestamp.as_second(),
            record.timestamp.subsec_nanosecond() as u32,
        ) else {
            complete = false;
            continue;
        };
        let stamp = t.to_rfc3339_opts(SecondsFormat::AutoSi, true);
        visit(record.event_record_id, &stamp, &record.data)?;
        decoded = true;
    }
    Ok(complete && (decoded || !expected_records))
}

fn compare_events(
    db: &Database,
    sources: &[&Source],
    prefixes: &[String],
    reports: &mut BTreeMap<u32, ReportWriter<'_>>,
    timezone: OutputOffset,
) -> Result<()> {
    const EVENTS: TableDefinition<&Hash, ()> = TableDefinition::new("events");
    let (current, live_complete) = logs(sources[0])?;
    let mut historical: BTreeMap<String, Vec<(u32, PathBuf)>> = BTreeMap::new();
    for (&i, report) in reports.iter_mut() {
        let (files, complete) = logs(sources[i as usize])?;
        if !live_complete || !complete {
            report.gap(
                &format!("./{}", prefixes[i as usize]),
                "Not all folders could be searched for EVTX files.",
            )?;
        }
        for (key, path) in files {
            historical.entry(key).or_default().push((i, path));
        }
    }
    for (key, mut copies) in historical {
        // EVTXs can be hundreds of MiB. Byte-identical logs have no
        // differences and need no per-event index. A read failure must go
        // through the comparison/gap path, never match a second failure.
        if let Some(primary) = current.get(&key) {
            let mut live_hash = None;
            copies.retain(|(_, old)| {
                if let (Ok(a), Ok(b)) = (primary.metadata(), old.metadata())
                    && a.len() != 0
                    && b.len() != 0
                    && a.len() != b.len()
                {
                    return true;
                }
                let current = live_hash.get_or_insert_with(|| super::file_hash(primary).ok());
                current.is_none() || super::file_hash(old).ok() != *current
            });
            crate::interrupt::check()?;
            if copies.is_empty() {
                continue;
            }
        }
        let tx = db.begin_write()?;
        let mut live = tx.open_table(EVENTS)?;
        let comparable = match current.get(&key) {
            None => false,
            Some(path) => visit_log(path, |id, time, event| {
                live.insert(&sha(&(id, time, event))?, ())?;
                Ok(())
            })?,
        };
        for (i, path) in copies {
            let report = reports.get_mut(&i).unwrap();
            let file = Path::new(".")
                .join(&prefixes[i as usize])
                .join(path.strip_prefix(&sources[i as usize].root)?)
                .to_string_lossy()
                .replace('\\', "/");
            if !comparable {
                report.gap(&file, "Current EVTX is missing, unreadable or incomplete.")?;
                continue;
            }
            let complete = visit_log(&path, |id, time, event| {
                let hash = sha(&(id, time, event))?;
                if live.get(&hash)?.is_some() {
                    return Ok(());
                }
                let system = &event["Event"]["System"];
                let event_id = &system["EventID"];
                let when = timezone.timestamp(time)?.unwrap_or_else(|| time.to_owned());
                report.add(&file, "EventOnlyInShadowCopy", json!({
                    "Timestamp":when, "TimeBasis":"EventTime", "RecordID":id,
                    "EventID":event_id.get("#text").unwrap_or(event_id), "Channel":system["Channel"],
                    "Provider":system["Provider"]["#attributes"]["Name"],
                    "RecordSHA256":crate::util::hex_lower(&hash),
                }))
            })?;
            if !complete {
                report.gap(&file, "Historical EVTX could not be decoded completely.")?;
            }
        }
    }
    Ok(())
}
