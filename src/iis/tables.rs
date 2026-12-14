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

const REQUEST: &[&str] = &[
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
const ALERT: &[&str] = &[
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
pub(super) struct Table {
    writer: Writer,
    temp: NamedTempFile,
    dest: PathBuf,
    headers: &'static [&'static str],
    json_array: bool,
    rows: usize,
}
impl Table {
    pub fn new(root: &std::path::Path, opts: &super::Options, alert: bool) -> Result<Self> {
        let format = opts.output_type;
        // The auto-parse annotator and SIEM exporter consume a stream of individual
        // objects. Standalone JSON instead forms a single document for general readers.
        let json_array = format == AutoOutputType::Json && opts.source_prefix.is_none();
        let (name, headers) = if alert {
            ("IIS-SigmaAlerts", ALERT)
        } else {
            ("IIS-Requests", REQUEST)
        };
        let dest = root.join(format!("{name}.{}", format.as_str()));
        match std::fs::symlink_metadata(&dest) {
            Ok(meta) => {
                anyhow::ensure!(opts.clobber, "Output already exists: {}", dest.display());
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
            json_array,
            rows: 0,
        })
    }
    pub fn row(&mut self, row: &Map<String, Value>) -> Result<()> {
        match &mut self.writer {
            Writer::Csv(w) => w.write_record(self.headers.iter().map(|k| match row.get(*k) {
                None | Some(Value::Null) => String::new(),
                Some(Value::String(s)) => s.clone(),
                Some(v) => v.to_string(),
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
