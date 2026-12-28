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

//! Compare independently parsed trees, never unrelated exports of the same
//! computer. The scratch index is scoped to one collection and one volume.
use super::super::{
    AutoOutputType, AutoParseOptions, DataFile, Host, Task, TaskResult, TaskStatus, WORK_DIR_PREFIX,
};
use super::{
    FIELDS, findings,
    rows::{self, Parsed},
};
use anyhow::{Context, Result, ensure};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;

pub(in crate::auto_parse) struct Comparison<'a> {
    pub evidence: &'a Path,
    pub output: &'a Path,
    pub timeline_work: Option<&'a Path>,
    pub options: &'a AutoParseOptions,
}

#[derive(Default)]
pub(in crate::auto_parse) struct Totals {
    pub older: usize,
    pub gaps: usize,
}

impl Comparison<'_> {
    pub(in crate::auto_parse) fn run(
        &self,
        hosts: &[Host],
        tasks: &[Task],
        results: &mut Vec<TaskResult>,
        data: &mut Vec<DataFile>,
    ) -> Result<Totals> {
        let mut totals = Totals::default();
        let mut groups = BTreeMap::<_, Vec<_>>::new();
        for h in hosts {
            if let Some(s) = &h.shadow {
                groups
                    .entry((&s.collection, &s.volume))
                    .or_default()
                    .push((h, s));
            }
        }
        for mut group in groups.into_values() {
            group.sort_by(|a, b| a.1.order().cmp(&b.1.order()));
            let (hosts, sources): (Vec<_>, Vec<_>) = group.into_iter().unzip();
            let prefixes: Vec<_> = sources
                .iter()
                .map(|s| {
                    s.root
                        .strip_prefix(self.evidence)
                        .map(|p| p.to_string_lossy().replace('\\', "/"))
                })
                .collect::<Result<_, _>>()?;
            let scratch = tempfile::Builder::new()
                .prefix(WORK_DIR_PREFIX)
                .tempdir_in(self.output)?;
            let db = redb::Database::builder()
                .set_cache_size(32 << 20)
                .create(scratch.path().join("hashes"))?;
            let mut tables = BTreeMap::<_, Vec<_>>::new();
            for (task, result) in tasks.iter().zip(results.iter()) {
                if !result.status.has_output() {
                    continue;
                }
                let Some(s) = &task.shadow else {
                    continue;
                };
                let Some(idx) = sources
                    .iter()
                    .position(|candidate| s.root == candidate.root)
                else {
                    continue;
                };
                let files = if result.output_files.is_empty() {
                    task.data_files()
                } else {
                    result.output_files.iter().map(PathBuf::from).collect()
                };
                let input = result
                    .command
                    .windows(2)
                    .find(|args| args[0] == "-f")
                    .map(|args| args[1].replace('\\', "/"));
                for path in files {
                    // File tasks can be numbered differently in each tree. In
                    // particular, the second MFT today may have been the first.
                    let table = if let Some(file) = &input {
                        rows::relative(file, &prefixes[idx]).to_owned()
                    } else {
                        path.file_name()
                            .context("missing table name")?
                            .to_string_lossy()
                            .into_owned()
                    };
                    tables
                        .entry((task.artifact, task.timeline_only))
                        .or_default()
                        .push(Parsed {
                            source: u32::try_from(idx)?,
                            path,
                            format: task.output_type,
                            table,
                            artifact: task.artifact,
                        });
                }
            }
            for files in tables.values_mut() {
                files.sort_by_key(|f| f.source);
            }
            let start = Instant::now();
            let registry = tables
                .get(&("registry", false))
                .map_or(&[][..], Vec::as_slice);
            let reports = findings::compare(
                &db,
                &hosts,
                &sources,
                &prefixes,
                registry,
                scratch.path(),
                self.options.timezone,
            )?;
            let rows = reports
                .iter()
                .map(|(&source, r)| Parsed {
                    source,
                    path: r.path.clone(),
                    format: AutoOutputType::Jsonl,
                    table: findings::ARTIFACT.to_string(),
                    artifact: findings::ARTIFACT,
                })
                .collect::<Vec<_>>();
            if !rows.is_empty() {
                rows::annotate(&db, &rows, &sources, &prefixes)?;
                let elapsed = start.elapsed().as_millis();
                for report in reports.values() {
                    results.push(self.save(report, data, elapsed)?);
                    totals.older += report.count - report.gaps;
                    totals.gaps += report.gaps;
                }
            }
            for files in tables.values() {
                rows::annotate(&db, files, &sources, &prefixes)?;
            }
        }
        Ok(totals)
    }

    fn save(
        &self,
        r: &findings::Report<'_>,
        data: &mut Vec<DataFile>,
        elapsed: u128,
    ) -> Result<TaskResult> {
        let dir = Path::new(&r.host.folder).join("SystemInformation");
        let format = self.options.output_type;
        let path = self
            .output
            .join(&dir)
            .join(format!("ShadowCopyFindings.{}", format.as_str()));
        let log = path.with_file_name("ShadowCopyFindings-logs.txt");
        let write = |dest: &Path, fmt| -> Result<()> {
            let tmp = tempfile::NamedTempFile::new_in(dest.parent().unwrap())?;
            let mut writer = BufWriter::new(tmp.as_file());
            let mut input = BufReader::new(File::open(&r.path)?);
            if fmt == AutoOutputType::Jsonl {
                std::io::copy(&mut input, &mut writer)?;
            } else {
                let rows = serde_json::Deserializer::from_reader(input).into_iter::<Value>();
                if fmt == AutoOutputType::Csv {
                    let mut w = csv::Writer::from_writer(&mut writer);
                    let headers: Vec<_> = findings::COLUMNS
                        .into_iter()
                        .chain(FIELDS)
                        .chain(["AlsoInShadowCopies", "DuplicateOf"])
                        .collect();
                    w.write_record(&headers)?;
                    for row in rows {
                        crate::interrupt::check()?;
                        let row = row?;
                        w.write_record(headers.iter().map(|k| rows::cell(&row[*k])))?;
                    }
                    w.flush()?;
                } else {
                    for row in rows {
                        crate::interrupt::check()?;
                        serde_json::to_writer_pretty(&mut writer, &row?)?;
                        writer.write_all(b"\n")?;
                    }
                }
            }
            writer.flush()?;
            drop(writer);
            tmp.persist(dest)?;
            Ok(())
        };
        for file in [&path, &log] {
            ensure!(
                file.symlink_metadata().is_err()
                    || (self.options.clobber && file.symlink_metadata()?.is_file()),
                "unsafe or existing shadow-copy output {}",
                file.display()
            );
        }
        write(&path, format)?;
        if format.is_json() {
            data.push(DataFile {
                linked: true,
                path: path.clone(),
                output_type: format,
                artifact: findings::ARTIFACT,
            });
        } else if let Some(work) = self.timeline_work {
            let json = work.join(&dir).join("ShadowCopyFindings.jsonl");
            write(&json, AutoOutputType::Jsonl)?;
            data.push(DataFile {
                linked: true,
                path: json,
                output_type: AutoOutputType::Jsonl,
                artifact: findings::ARTIFACT,
            });
        }
        let mut tmp = tempfile::NamedTempFile::new_in(log.parent().unwrap())?;
        writeln!(
            tmp,
            "Older records or versions: {}\nComparison gaps: {}\nDifferences can reflect retention, collection scope or normal changes. They do not prove deletion or log clearing.",
            r.count - r.gaps,
            r.gaps
        )?;
        tmp.persist(&log)?;
        Ok(TaskResult {
            shadow: r.host.shadow.clone(),
            computer: r.host.computer.clone(),
            artifact: findings::ARTIFACT.to_string(),
            category: "SystemInformation",
            output_type: format.as_str(),
            purpose: "artifact",
            status: TaskStatus::Succeeded,
            duration_ms: elapsed,
            exit_code: Some(0),
            command: vec!["juntei".into(), "auto-parse".into()],
            output: Some(path.to_string_lossy().into_owned()),
            output_files: Vec::new(),
            log: log.to_string_lossy().into_owned(),
            error: None,
            image_errors: Vec::new(),
            ese_log_replay: Vec::new(),
        })
    }
}
