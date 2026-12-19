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

//! Group Policy files and registry state are independent evidence streams. Share their
//! output contract, value decoding and identifiers without inferring a policy was applied.
mod files;
mod ini;
mod pol;
mod preferences;

use crate::cli::{GroupPolicyOptions, RegistryGroupPolicyOptions};
use crate::color::JunteiColor;
use crate::progress;
use crate::registry::{self as hives, RecordWriter, group_policy as state};
use crate::util::{self, fmt_num, p, p_label};
use registry::Data;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::io;

pub(crate) use files::is_policy_file;
// gpo-analysis reads the same files into its Settings table.
pub(crate) use files::{HEADER as FILE_HEADER, read as read_file};

/// An extension CLSID, a preference item ID and a policy ID can all have the same
/// syntax. Only call this on identifiers whose role the surrounding structure identifies.
pub(crate) fn guid(text: &str) -> Option<String> {
    let s = text
        .strip_prefix('{')
        .and_then(|s| s.strip_suffix('}'))
        .unwrap_or(text);
    (s.len() == 36
        && s.bytes().enumerate().all(|(i, c)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                c == b'-'
            } else {
                c.is_ascii_hexdigit()
            }
        }))
    .then(|| s.to_ascii_uppercase())
}

/// Preserve unsupported or malformed data as hex so a damaged DWORD cannot become zero.
pub(crate) fn decode(kind: u32, bytes: &[u8]) -> (Value, Option<String>) {
    match registry::decode(kind, bytes) {
        Data::Text {
            value,
            lossy: false,
        } => (json!(value), None),
        Data::MultiText {
            values,
            lossy: false,
        } => (json!(values), None),
        Data::Number(n) => (json!(n), None),
        other => (
            json!(util::hex_lower(bytes)),
            match other {
                Data::Malformed(reason) => Some(reason),
                Data::Text { .. } | Data::MultiText { .. } => {
                    Some("Invalid UTF-16 stored as hex".to_owned())
                }
                _ => None,
            },
        ),
    }
}

pub(crate) struct Report {
    writer: Option<RecordWriter>,
    headers: &'static [&'static str],
    counts: BTreeMap<String, usize>,
    /// Rows kept in memory instead of written (see [`Report::collect`]).
    rows: Option<Vec<Value>>,
}

impl Report {
    /// A report that keeps its rows, for callers that combine them with other evidence
    /// (`gpo-analysis`).
    pub(crate) fn collect(headers: &'static [&'static str]) -> Self {
        Report {
            writer: None,
            headers,
            counts: BTreeMap::new(),
            rows: Some(Vec::new()),
        }
    }

    /// The rows a [`Report::collect`] report kept.
    pub(crate) fn into_rows(self) -> Vec<Value> {
        self.rows.unwrap_or_default()
    }

    /// Fixed columns for CSV and the same ordered keys for JSON. Keep arrays and
    /// compound values typed in JSON and use compact JSON in the matching CSV cell.
    pub(crate) fn emit(&mut self, mut row: Value) -> io::Result<()> {
        *self
            .counts
            .entry(row["RecordType"].as_str().unwrap_or("Other").to_owned())
            .or_default() += 1;
        if let Some(rows) = &mut self.rows {
            rows.push(row);
            return Ok(());
        }
        let Some(writer) = &mut self.writer else {
            return Ok(());
        };
        let fields = row.as_object_mut().expect("policy records are objects");
        debug_assert!(
            fields
                .keys()
                .all(|key| self.headers.contains(&key.as_str()))
        );
        if writer.is_csv() {
            writer.csv(
                &self
                    .headers
                    .iter()
                    .map(|&key| match fields.remove(key) {
                        None | Some(Value::Null) => String::new(),
                        Some(Value::String(s)) => s,
                        Some(v) => v.to_string(),
                    })
                    .collect::<Vec<_>>(),
            )
        } else {
            let ordered = self
                .headers
                .iter()
                .map(|&key| (key.to_owned(), fields.remove(key).unwrap_or_default()))
                .collect::<serde_json::Map<_, _>>();
            writer.json(&ordered)
        }
    }
}

pub fn run(opts: &GroupPolicyOptions, registry: Option<&RegistryGroupPolicyOptions>) -> i32 {
    match process(opts, registry) {
        Ok(()) => 0,
        Err(e) => {
            if opts.data_on_stdout() {
                eprintln!("{e}");
            } else {
                util::error_msg(opts.common.no_color, &e);
            }
            1
        }
    }
}

fn process(
    opts: &GroupPolicyOptions,
    registry: Option<&RegistryGroupPolicyOptions>,
) -> Result<(), String> {
    let no_color = opts.common.no_color;
    let stdout = opts.data_on_stdout();
    let given: Vec<_> = registry
        .into_iter()
        .flat_map(|r| r.log1.iter().chain(&r.log2))
        .cloned()
        .collect();
    let replay = registry.is_some_and(|r| !r.no_logs);
    let logs = hives::choose_logs(!replay, &given)?;
    let mut context = state::Context::new(replay);
    let (what, headers) = if registry.is_some() {
        ("SOFTWARE or NTUSER.DAT hives", state::HEADER)
    } else {
        ("Group Policy files", files::HEADER)
    };
    let inputs = hives::input_files(
        opts.filepath.as_ref(),
        opts.directory.as_ref(),
        what,
        |dir| {
            if registry.is_some() {
                hives::find_hives(dir)
                    .into_iter()
                    .filter(|p| {
                        matches!(
                            hives::hive_type_of_file(p).as_deref(),
                            Some("SOFTWARE" | "NTUSER.DAT")
                        )
                    })
                    .collect()
            } else {
                util::find_files(dir, files::candidate)
                    .into_iter()
                    .filter(|p| is_policy_file(p))
                    .collect()
            }
        },
    )?;
    let writer = hives::sink(opts.output.as_ref(), opts.clobber, stdout, || {
        if registry.is_some() {
            hives::files_read(&inputs, &given)
        } else {
            inputs.clone()
        }
    })?
    .map(|w| RecordWriter::new(w, opts.output_type(), headers))
    .transpose()
    .map_err(|e| e.to_string())?;
    let mut report = Report {
        writer,
        headers,
        counts: BTreeMap::new(),
        rows: None,
    };
    let bar = (!stdout).then(|| {
        p_label(no_color, "Input files: ", &fmt_num(inputs.len()));
        let size = inputs
            .iter()
            .map(|p| p.metadata().map_or(0, |m| m.len()))
            .sum();
        p_label(no_color, "Total file size: ", &util::size_display(size));
        p(None, "", true);
        p(
            JunteiColor::Orange.rdg(no_color),
            "Parsing in progress. Please wait.",
            true,
        );
        p(None, "", true);
        progress::progress_bar(inputs.len(), no_color)
    });
    let mut failed = 0;
    for path in &inputs {
        if let Some(b) = &bar {
            b.set_message(progress::message(path));
        }
        let result = if registry.is_some() {
            context.read(path, logs, &mut report)
        } else {
            files::read(path, &mut report)
        };
        if let Err(e) = result {
            if e.kind() != io::ErrorKind::InvalidData {
                return Err(format!("Could not write the records: {e}"));
            }
            failed += 1;
            if failed <= 20 {
                progress::suspended(bar.as_ref(), || {
                    eprintln!("Could not fully parse {}: {e}", path.display())
                });
            }
        }
        if let Some(b) = &bar {
            b.inc(1);
        }
    }
    if let Some(w) = report.writer {
        w.finish()
            .map_err(|e| format!("Could not write the records: {e}"))?;
    }
    if let Some(b) = bar {
        b.finish_with_message(progress::finished_message(no_color));
        p(None, "", true);
        p(JunteiColor::Green.rdg(no_color), "Results Summary:", true);
        p_label(
            no_color,
            "Records: ",
            &fmt_num(report.counts.values().sum()),
        );
        for (kind, n) in report.counts {
            p_label(no_color, &format!("  {kind}: "), &fmt_num(n));
        }
        if let Some(out) = &opts.output {
            p_label(
                no_color,
                "Results saved: ",
                &format!("{} ({})", out.display(), util::file_size_display(out)),
            );
        }
    }
    if failed != 0 {
        return Err(format!(
            "{failed} of {} inputs were incomplete. Review the diagnostics and any recovered records.",
            inputs.len()
        ));
    }
    Ok(())
}

pub(crate) fn invalid(reason: impl ToString) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, reason.to_string())
}
