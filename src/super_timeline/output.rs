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

use super::model::{Event, SortRow};
use crate::cli::{TimelineOutputType, TimelineProfile};
use flate2::write::GzEncoder;
use serde_json::Value;
use std::fs::File;
use std::io::{self, BufWriter, Write};

pub const HEADERS: [&str; 11] = [
    "Timestamp",
    "Comp",
    "Artifact",
    "TimestampType",
    "User",
    "Path",
    "Message",
    "SourceFile",
    "SourceField",
    "RecordID",
    "Details",
];

/// Final output can be compressed; intermediate fragments stay plain.
pub enum Sink {
    Plain(BufWriter<File>),
    Gzip(Box<GzEncoder<BufWriter<File>>>),
}

impl Sink {
    pub fn plain(file: File) -> Self {
        Self::Plain(BufWriter::new(file))
    }

    pub fn for_output(file: File, gzip: bool) -> Self {
        if gzip {
            Self::Gzip(Box::new(GzEncoder::new(
                BufWriter::new(file),
                flate2::Compression::default(),
            )))
        } else {
            Self::plain(file)
        }
    }

    /// Completes the gzip stream; dropping an unfinished encoder would hide write errors.
    pub fn finish(self) -> io::Result<()> {
        match self {
            Self::Plain(mut out) => out.flush(),
            Self::Gzip(encoder) => (*encoder).finish()?.flush(),
        }
    }
}

impl Write for Sink {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self {
            Self::Plain(out) => out.write(buf),
            Self::Gzip(out) => out.write(buf),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self {
            Self::Plain(out) => out.flush(),
            Self::Gzip(out) => out.flush(),
        }
    }
}

pub struct Writer {
    show_shadow: bool,
    csv: Option<csv::Writer<Sink>>,
    jsonl: Option<Sink>,
    profile: TimelineProfile,
}

impl Writer {
    pub fn new(
        sink: Sink,
        format: TimelineOutputType,
        profile: TimelineProfile,
        show_shadow: bool,
    ) -> io::Result<Self> {
        Self::with_header(sink, format, profile, show_shadow, true)
    }

    /// Per-input fragments concatenate without repeating the CSV header.
    pub fn fragment(
        file: File,
        format: TimelineOutputType,
        profile: TimelineProfile,
        show_shadow: bool,
    ) -> io::Result<Self> {
        Self::with_header(Sink::plain(file), format, profile, show_shadow, false)
    }

    fn with_header(
        sink: Sink,
        format: TimelineOutputType,
        profile: TimelineProfile,
        show_shadow: bool,
        include_header: bool,
    ) -> io::Result<Self> {
        let mut writer = Self {
            csv: None,
            show_shadow,
            jsonl: None,
            profile,
        };
        if format == TimelineOutputType::Csv {
            let mut csv = csv::Writer::from_writer(sink);
            let mut header = HEADERS;
            if profile == TimelineProfile::Timesketch {
                header[0] = "datetime";
                header[3] = "timestamp_desc";
                header[6] = "message";
            }
            if include_header {
                let extra = crate::auto_parse::shadow::FIELDS
                    .into_iter()
                    .chain(["AlsoInShadowCopies", "DuplicateOf"]);
                csv.write_record(header.into_iter().chain(extra.take(if show_shadow {
                    7
                } else {
                    0
                })))?;
            }
            writer.csv = Some(csv);
        } else {
            writer.jsonl = Some(sink);
        }
        Ok(writer)
    }

    pub fn event(&mut self, event: &Event) -> io::Result<()> {
        if let Some(csv) = &mut self.csv {
            let details = serde_json::to_string(&event.details)?;
            let base: [&str; 11] = [
                event.timestamp.as_str(),
                &event.computer,
                &event.artifact,
                &event.timestamp_type,
                &event.user,
                &event.path,
                &event.message,
                &event.source_file,
                &event.source_field,
                &event.record_id,
                &details,
            ];
            if self.show_shadow {
                if let Some(s) = &event.shadow {
                    let copies = serde_json::to_string(&s.also_in_shadow_copies)?;
                    csv.write_record(base.into_iter().chain([
                        s.source_volume.as_str(),
                        &s.source_id,
                        &s.source_kind,
                        s.copy_id.as_deref().unwrap_or(""),
                        s.created.as_deref().unwrap_or(""),
                        &copies,
                        s.duplicate_of.as_deref().unwrap_or(""),
                    ]))?;
                } else {
                    csv.write_record(base.into_iter().chain([""; 7]))?;
                }
            } else {
                csv.write_record(base)?;
            }
        } else if let Some(out) = &mut self.jsonl {
            if self.profile == TimelineProfile::Timesketch {
                let mut value = serde_json::to_value(event)?;
                let object = value.as_object_mut().unwrap();
                for (old, new) in [
                    ("Timestamp", "datetime"),
                    ("TimestampType", "timestamp_desc"),
                    ("Message", "message"),
                ] {
                    let value = object.remove(old).unwrap();
                    object.insert(new.into(), value);
                }
                serde_json::to_writer(&mut *out, &value)?;
            } else {
                serde_json::to_writer(&mut *out, event)?;
            }
            out.write_all(b"\n")?;
        }
        Ok(())
    }

    /// The sink after the header and events, for appending already formatted fragments.
    pub fn into_sink(self) -> io::Result<Sink> {
        if let Some(csv) = self.csv {
            csv.into_inner().map_err(|error| error.into_error())
        } else {
            Ok(self.jsonl.unwrap())
        }
    }

    pub fn finish(self) -> io::Result<()> {
        self.into_sink()?.finish()
    }
}

/// Keep bounded alternative context when SI/ADS or Prefetch projections describe one event.
pub fn duplicate(first: &mut SortRow, other: &SortRow) {
    let count = first
        .event
        .details
        .get("DuplicateCount")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    first
        .event
        .details
        .insert("DuplicateCount".into(), Value::from(count + 1));
    for (key, candidate) in [
        ("AlternativePaths", &other.event.path),
        ("EquivalentSourceFields", &other.event.source_field),
    ] {
        let original = if key == "AlternativePaths" {
            &first.event.path
        } else {
            &first.event.source_field
        };
        if candidate == original || candidate.is_empty() {
            continue;
        }
        let array = first
            .event
            .details
            .entry(key)
            .or_insert_with(|| Value::Array(Vec::new()))
            .as_array_mut()
            .unwrap();
        let candidate = Value::String(candidate.clone());
        if !array.contains(&candidate) {
            if array.len() < 128 {
                array.push(candidate);
            } else {
                first.event.details.insert(
                    "AdditionalDuplicateContextInNativeRecords".into(),
                    Value::Bool(true),
                );
            }
        }
    }
}
