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

use crate::cli::AutoOutputType;
use anyhow::Result;
use serde_json::{Map, Value};
use std::{
    io::{BufWriter, Write},
    path::PathBuf,
};
use tempfile::NamedTempFile;

pub(crate) const REQUEST: &[&str] = &[
    "Comp",
    "Timestamp",
    "SourceFile",
    "SourceLine",
    "Site",
    "ClientIP",
    "ServerIP",
    "Method",
    "URIStem",
    "URIQuery",
    "Status",
    "ServerComputer",
    "HostHeader",
    "ServerPort",
    "BytesSent",
    "BytesReceived",
    "Substatus",
    "Win32Status",
    "User",
    "UserAgent",
    "Referer",
    "TimeTaken",
    "Fields",
    "LogType",
    "ErrorReason",
    "QueueName",
    "SiteID",
    "StreamID",
    "ClientPort",
    "HTTPVersion",
    "LoggedURI",
];
pub(crate) const ALERT: &[&str] = &[
    "Comp",
    "Timestamp",
    "SourceFile",
    "SourceLine",
    "Site",
    "ClientIP",
    "ServerIP",
    "Method",
    "URIStem",
    "URIQuery",
    "Status",
    "RuleTitle",
    "RuleID",
    "Level",
    "RuleAuthor",
    "RuleSource",
    "LogType",
    "ErrorReason",
    "QueueName",
    "SiteID",
    "StreamID",
    "ClientPort",
    "HTTPVersion",
    "LoggedURI",
];

enum Writer {
    Csv(Box<csv::Writer<std::fs::File>>),
    Json(BufWriter<std::fs::File>),
}
/// One result table of a web server log scan (`parse-file iis` and `parse-file web-access-logs`),
/// written to a temporary file beside the results and published when the scan is complete.
pub(crate) struct Table {
    writer: Writer,
    temp: NamedTempFile,
    dest: PathBuf,
    headers: &'static [&'static str],
    /// Columns whose lists CSV writes as one text joined with "; " (JSON keeps the list).
    joined: &'static [&'static str],
    json_array: bool,
    rows: usize,
}
impl Table {
    /// `name` without the extension. `auto_parse`: the auto-parse annotator and SIEM exporter
    /// consume a stream of individual objects, so JSON is written one object per line there.
    pub fn new(
        root: &std::path::Path,
        name: &str,
        headers: &'static [&'static str],
        format: AutoOutputType,
        auto_parse: bool,
        clobber: bool,
    ) -> Result<Self> {
        // Standalone JSON forms a single document for general readers.
        let json_array = format == AutoOutputType::Json && !auto_parse;
        let dest = root.join(format!("{name}.{}", format.as_str()));
        match std::fs::symlink_metadata(&dest) {
            Ok(meta) => {
                anyhow::ensure!(clobber, "Output already exists: {}", dest.display());
                anyhow::ensure!(
                    meta.is_file(),
                    "Output is not a regular file: {}",
                    dest.display()
                );
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }
        let temp = NamedTempFile::new_in(root)?;
        let writer = if format == AutoOutputType::Csv {
            let mut w = csv::Writer::from_writer(temp.reopen()?);
            w.write_record(headers)?;
            Writer::Csv(Box::new(w))
        } else {
            let mut w = BufWriter::new(temp.reopen()?);
            if json_array {
                w.write_all(b"[")?;
            }
            Writer::Json(w)
        };
        Ok(Self {
            writer,
            temp,
            dest,
            headers,
            joined: &[],
            json_array,
            rows: 0,
        })
    }

    pub fn join_lists_in_csv(mut self, columns: &'static [&'static str]) -> Self {
        self.joined = columns;
        self
    }
    pub fn row(&mut self, row: &Map<String, Value>) -> Result<()> {
        match &mut self.writer {
            Writer::Csv(w) => w.write_record(self.headers.iter().map(|k| {
                match row.get(*k) {
                    None | Some(Value::Null) => String::new(),
                    Some(Value::String(s)) => s.clone(),
                    Some(Value::Array(items)) if self.joined.contains(k) => items
                        .iter()
                        .map(|v| v.as_str().map_or_else(|| v.to_string(), str::to_owned))
                        .collect::<Vec<_>>()
                        .join("; "),
                    Some(v) => v.to_string(),
                }
            }))?,
            Writer::Json(w) => {
                if self.rows > 0 && self.json_array {
                    w.write_all(b",\n")?;
                }
                serde_json::to_writer(&mut *w, row)?;
                if !self.json_array {
                    w.write_all(b"\n")?;
                }
            }
        }
        self.rows += 1;
        Ok(())
    }
    pub fn finish_writing(&mut self) -> Result<()> {
        match &mut self.writer {
            Writer::Csv(w) => w.flush()?,
            Writer::Json(w) => {
                if self.json_array {
                    w.write_all(b"]\n")?;
                }
                w.flush()?;
            }
        }
        Ok(())
    }

    pub fn publish(self, clobber: bool) -> Result<()> {
        drop(self.writer);
        if clobber {
            self.temp.persist(self.dest)?;
        } else {
            self.temp.persist_noclobber(self.dest)?;
        }
        Ok(())
    }
}
