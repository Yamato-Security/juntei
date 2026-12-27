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

//! What `parse-sqlite capability-access` and `parse-sqlite event-transcript` share: reading a
//! database and its `-wal` file into memory without changing them, opening them with the
//! page-level reader of `parse-sqlite browser`, and the problems a missing or damaged log causes.
//! Rows recovered from free space and older page versions are marked as in `activities-cache`.

use crate::util::{self, fmt_num};
use browser_sqlite::{Database, PageState, RecoveredRecord, Table, Value};
use serde_json::{Value as Json, json};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

/// A file's bytes, refused past `max` (also when it grows while being read).
pub(crate) fn read_bounded(path: &Path, max: u64) -> io::Result<Vec<u8>> {
    let file = File::open(path)?;
    let mut bytes = Vec::new();
    file.take(max + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > max {
        return Err(io::Error::other(format!(
            "larger than the limit of {}",
            util::size_display(max)
        )));
    }
    Ok(bytes)
}

/// A database file and its `-wal` file, read into memory.
pub(crate) struct Files {
    data: Vec<u8>,
    wal: Vec<u8>,
    wal_path: Option<PathBuf>,
    shm_present: bool,
    /// Problems met while reading the files.
    pub(crate) problems: Vec<String>,
}

/// A database opened with its log, and what the log did.
pub(crate) struct Opened<'a> {
    pub(crate) db: Database<'a>,
    /// Problems of the files, the database and its log.
    pub(crate) problems: Vec<String>,
    /// Whether committed frames of the `-wal` file were applied.
    pub(crate) wal_applied: bool,
}

impl Files {
    /// Read `path` and the `-wal` file beside it (case ignored). A `-wal` file that can't be read
    /// is named in `problems` and the database is read without it.
    pub(crate) fn read(path: &Path, max: u64) -> io::Result<Self> {
        let data = read_bounded(path, max)?;
        let mut problems = Vec::new();
        let wal_path = crate::browser::companion(path, "-wal");
        let wal = match &wal_path {
            Some(wal_path) => read_bounded(wal_path, max).unwrap_or_else(|e| {
                problems.push(format!(
                    "could not read its -wal file (read without it): {e}"
                ));
                Vec::new()
            }),
            None => Vec::new(),
        };
        Ok(Self {
            data,
            wal,
            wal_path,
            shm_present: crate::browser::companion(path, "-shm").is_some(),
            problems,
        })
    }

    /// Whether a `-wal` file is beside the database.
    pub(crate) fn has_wal(&self) -> bool {
        self.wal_path.is_some()
    }

    /// Open the database with the committed frames of its log. The error is why the file is not
    /// an SQLite database.
    pub(crate) fn open(&self) -> Result<Opened<'_>, String> {
        let db = Database::open_with_wal(&self.data, &self.wal).map_err(|e| e.to_string())?;
        let mut problems = self.problems.clone();
        // A database in WAL mode keeps its newest changes in the -wal file until they are copied
        // into the file; without it they are missing.
        if self.wal_path.is_none() && (db.header.write_version == 2 || db.header.read_version == 2)
        {
            problems.push(format!(
                "no -wal file beside it: the database is in WAL mode, so changes not yet copied \
                 into the file are missing unless its -wal file is collected too{}",
                if self.shm_present {
                    " (its -shm file is present)"
                } else {
                    ""
                }
            ));
        }
        problems.extend(db.problems.iter().cloned());
        let mut wal_applied = false;
        if let Some(summary) = &db.wal {
            wal_applied = summary.committed_frames > 0;
            if summary.valid_frames < summary.total_frames {
                problems.push(format!(
                    "-wal file: {} of its {} frames follow the first frame whose checksum or \
                     salts fail (left from an earlier use of the log, or damaged) and were not \
                     applied",
                    fmt_num(summary.total_frames - summary.valid_frames),
                    fmt_num(summary.total_frames)
                ));
            }
            if summary.committed_frames < summary.valid_frames {
                problems.push(format!(
                    "-wal file: {} frames after its last commit (a transaction that never \
                     committed) were not applied",
                    fmt_num(summary.valid_frames - summary.committed_frames)
                ));
            }
        }
        Ok(Opened {
            db,
            problems,
            wal_applied,
        })
    }
}

/// A table's columns by name (case ignored, as SQL compares names).
pub(crate) struct Columns {
    pub(crate) names: Vec<String>,
    by_name: HashMap<String, usize>,
}

static NULL: Value = Value::Null;

impl Columns {
    pub(crate) fn new(table: &Table) -> Self {
        let names: Vec<String> = table.columns.iter().map(|c| c.name.clone()).collect();
        let by_name = names
            .iter()
            .enumerate()
            .map(|(index, name)| (name.to_ascii_lowercase(), index))
            .collect();
        Self { names, by_name }
    }

    pub(crate) fn has(&self, name: &str) -> bool {
        self.by_name.contains_key(&name.to_ascii_lowercase())
    }

    /// The value of column `name`, NULL when the table has no such column.
    pub(crate) fn get<'v>(&self, values: &'v [Value], name: &str) -> &'v Value {
        self.by_name
            .get(&name.to_ascii_lowercase())
            .and_then(|&index| values.get(index))
            .unwrap_or(&NULL)
    }
}

/// Where a row was read. A transaction may never have committed; a frame with an invalid
/// checksum or old salts is weaker evidence still. Neither establishes a deletion.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum RowState {
    Live,
    Deleted,
    Uncommitted,
    InvalidWal,
}

impl RowState {
    pub(crate) fn recovered(record: &RecoveredRecord) -> Self {
        match record.page_state {
            PageState::Uncommitted { .. } => Self::Uncommitted,
            PageState::Invalid { .. } => Self::InvalidWal,
            _ => Self::Deleted,
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Live => "Live",
            Self::Deleted => "Deleted",
            Self::Uncommitted => "Uncommitted",
            Self::InvalidWal => "InvalidWAL",
        }
    }

    /// Rows of frames that never committed or fail their checksum: kept in the artifact output,
    /// left out of the timeline and the summary's ranges.
    pub(crate) fn uncertain(self) -> bool {
        matches!(self, Self::Uncommitted | Self::InvalidWal)
    }
}

/// The table each page of the database belongs to, as far as the live rows show it: the root
/// page of every table and the pages its rows are on.
pub(crate) fn page_owners(db: &Database<'_>) -> HashMap<u32, String> {
    let mut owners = HashMap::new();
    for table in &db.tables {
        owners.insert(table.root_page, table.name.clone());
        if let Ok(mut rows) = db.rows(&table.name) {
            for row in &mut rows {
                owners.insert(row.page, table.name.clone());
            }
        }
    }
    owners
}

/// A recovered record matched with the table whose page it was found on, when it fits that
/// table as well as the one recovery chose: tables with the same columns (a text and an
/// integer, say) fit each other's records equally, and the page tells them apart. A record on a
/// free page keeps recovery's choice.
pub(crate) fn assign_by_page(
    record: &RecoveredRecord,
    owners: &HashMap<u32, String>,
) -> RecoveredRecord {
    let mut record = record.clone();
    let free = matches!(record.area, browser_sqlite::Area::FreePage)
        || matches!(
            record.page_state,
            PageState::FreelistTrunk | PageState::FreelistLeaf
        );
    let Some(owner) = owners.get(&record.page).filter(|_| !free) else {
        return record;
    };
    if record.table.as_deref() == Some(owner.as_str()) {
        return record;
    }
    if let Some(at) = record.also_fits.iter().position(|name| name == owner) {
        let chosen = record.also_fits.remove(at);
        if let Some(previous) = record.table.replace(chosen) {
            record.also_fits.push(previous);
            record.also_fits.sort();
        }
    }
    record
}

/// Check whether a lookup number has conflicting text in another database state.
/// A previous value does not say *which* event used it. Only use identifiable
/// cells on the lookup table's own pages, never a guessed row on a free page.
pub(crate) fn conflicting_lookup_id(
    db: &Database<'_>,
    owners: &HashMap<u32, String>,
    record: &RecoveredRecord,
    key: &str,
    names: &[&str],
    current: &HashMap<i64, String>,
) -> Option<i64> {
    let name = record.table.as_deref()?;
    if !matches!(
        record.evidence,
        browser_sqlite::Evidence::CellPointer | browser_sqlite::Evidence::Cell
    ) || owners.get(&record.page)?.as_str() != name
        || matches!(record.area, browser_sqlite::Area::FreePage)
    {
        return None;
    }
    let table = db.table(name)?;
    let get = |column: &str| {
        let index = table
            .columns
            .iter()
            .position(|c| c.name.eq_ignore_ascii_case(column))?;
        record.values.get(index)?.as_ref()
    };
    let id = get(key)?.as_integer()?;
    let live = current.get(&id)?;
    let old = names
        .iter()
        .find_map(|column| get(column)?.as_text().filter(|s| !s.is_empty()))?;
    (!live.eq_ignore_ascii_case(old)).then_some(id)
}

/// A recovered record's values, NULL where they were lost.
pub(crate) fn recovered_values(record: &RecoveredRecord) -> Vec<Value> {
    record
        .values
        .iter()
        .map(|value| value.clone().unwrap_or(Value::Null))
        .collect()
}

/// The columns of a recovered record whose values were lost.
pub(crate) fn lost_columns(columns: &Columns, record: &RecoveredRecord) -> Vec<String> {
    columns
        .names
        .iter()
        .zip(&record.values)
        .filter(|(_, value)| value.is_none())
        .map(|(name, _)| name.clone())
        .collect()
}

/// `Confidence`, `RecoveredFrom` and `LostColumns` of a recovered record, in that order; three
/// nulls for a live row.
pub(crate) fn recovery_columns(
    table: &str,
    recovered: Option<(&RecoveredRecord, &[String])>,
) -> [(&'static str, Json); 3] {
    match recovered {
        Some((record, lost)) => {
            let provenance = browser::Provenance {
                table: table.to_string(),
                rowid: record.rowid,
                page: record.page,
                offset: record.offset,
                page_state: record.page_state,
                area: record.area,
                evidence: record.evidence,
                confidence: record.confidence,
                also_fits: record.also_fits.clone(),
                lost: lost.to_vec(),
                truncated: record.truncated,
            };
            [
                (
                    "Confidence",
                    json!(crate::browser::confidence(provenance.confidence)),
                ),
                (
                    "RecoveredFrom",
                    json!(crate::browser::recovered_from(&provenance)),
                ),
                (
                    "LostColumns",
                    if lost.is_empty() {
                        Json::Null
                    } else {
                        json!(lost)
                    },
                ),
            ]
        }
        None => [
            ("Confidence", Json::Null),
            ("RecoveredFrom", Json::Null),
            ("LostColumns", Json::Null),
        ],
    }
}

/// Keep a fixed-size identity for each row while comparing live and recovered
/// values. Encoding the SQLite types and lengths distinguishes BLOBs from
/// their hexadecimal display text without retaining every event payload.
pub(crate) fn fingerprint(values: &[Value]) -> [u8; 32] {
    let mut hash = Sha256::new();
    for value in values {
        match value {
            Value::Null => hash.update(b"N"),
            Value::Integer(n) => {
                hash.update(b"I");
                hash.update(n.to_le_bytes());
            }
            Value::Real(n) => {
                hash.update(b"R");
                hash.update(n.to_le_bytes());
            }
            Value::Text(s) => {
                hash.update(b"T");
                hash.update((s.len() as u64).to_le_bytes());
                hash.update(s.as_bytes());
            }
            Value::Blob(bytes) => {
                hash.update(b"B");
                hash.update((bytes.len() as u64).to_le_bytes());
                hash.update(bytes);
            }
        }
    }
    hash.finalize().into()
}

/// A value as stored, typed: integers and reals as numbers, text as text, a BLOB as hexadecimal
/// digits.
pub(crate) fn typed(value: &Value) -> Json {
    match value {
        Value::Null => Json::Null,
        Value::Integer(n) => json!(n),
        Value::Real(f) => {
            serde_json::Number::from_f64(*f).map_or_else(|| json!(f.to_string()), Json::Number)
        }
        Value::Text(text) => json!(text),
        Value::Blob(bytes) => json!(hex(bytes)),
    }
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    let mut result = util::hex_lower(bytes);
    result.make_ascii_uppercase();
    result
}

/// Text, nothing for NULL or an empty string; anything else typed.
pub(crate) fn text(value: &Value) -> Json {
    match value {
        Value::Text(text) if text.is_empty() => Json::Null,
        other => typed(other),
    }
}

/// A JSON value as one CSV cell: lists joined with `, `, objects as compact JSON.
pub(crate) fn cell(value: &Json) -> String {
    match value {
        Json::Null => String::new(),
        Json::String(text) => text.clone(),
        Json::Array(items) => items.iter().map(cell).collect::<Vec<_>>().join(", "),
        other => other.to_string(),
    }
}

/// 1980-01-01T00:00:00Z as a FILETIME.
const FILETIME_1980: i64 = 119_600_064_000_000_000;

/// A time stored as a FILETIME (100-nanosecond intervals since 1601, UTC), as RFC 3339 UTC;
/// nothing for NULL or zero (not set). A value that is no such time (before 1980, past 9999, not
/// an integer) stays out of the time column and is named in `problems`.
pub(crate) fn filetime(name: &str, value: &Value, problems: &mut Vec<String>) -> Json {
    match value {
        Value::Null | Value::Integer(0) => Json::Null,
        // Before 1980 is no time these databases hold: a misread or damaged value.
        Value::Integer(ticks) if *ticks < FILETIME_1980 => {
            problems.push(format!("{name}: {ticks} is not a FILETIME after 1980"));
            Json::Null
        }
        Value::Integer(ticks) => {
            let time = u64::try_from(*ticks)
                .ok()
                .map(crate::lnk::filetime)
                .filter(|time| !time.is_empty());
            match time {
                Some(time) => json!(time),
                None => {
                    problems.push(format!("{name}: {ticks} is not a FILETIME"));
                    Json::Null
                }
            }
        }
        other => {
            problems.push(format!(
                "{name}: {} is not a FILETIME",
                match other {
                    Value::Text(text) => format!("\"{text}\""),
                    other => cell(&typed(other)),
                }
            ));
            Json::Null
        }
    }
}

/// The values of the columns that are not `interpreted` and hold something, typed, by their
/// names as stored; nothing when there are none.
pub(crate) fn other_columns(columns: &Columns, values: &[Value], interpreted: &[&str]) -> Json {
    let mut other = serde_json::Map::new();
    for (name, value) in columns.names.iter().zip(values) {
        if interpreted
            .iter()
            .any(|known| known.eq_ignore_ascii_case(name))
            || matches!(value, Value::Null)
            || matches!(value, Value::Text(text) if text.is_empty())
        {
            continue;
        }
        other.insert(name.clone(), typed(value));
    }
    if other.is_empty() {
        Json::Null
    } else {
        Json::Object(other)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filetimes_are_utc_and_zero_is_unset() {
        let mut problems = Vec::new();
        assert_eq!(
            filetime(
                "Start",
                &Value::Integer(134_428_363_756_192_148),
                &mut problems
            ),
            json!("2026-12-27T09:12:55.619214800Z")
        );
        assert_eq!(
            filetime("Stop", &Value::Integer(0), &mut problems),
            Json::Null
        );
        assert_eq!(filetime("Stop", &Value::Null, &mut problems), Json::Null);
        assert!(problems.is_empty());
        // Negative, past 9999 and text values are no times: nothing is invented
        for value in [
            Value::Integer(-1),
            Value::Integer(i64::MAX),
            Value::Text("2026".into()),
            Value::Real(1.5),
        ] {
            assert_eq!(filetime("Start", &value, &mut problems), Json::Null);
        }
        assert_eq!(problems.len(), 4, "{problems:?}");
        assert!(
            problems[0].contains("-1 is not a FILETIME after 1980"),
            "{problems:?}"
        );
        assert_eq!(
            filetime("Start", &Value::Integer(2056), &mut problems),
            Json::Null
        );
    }

    #[test]
    fn values_keep_their_type() {
        assert_eq!(typed(&Value::Integer(7)), json!(7));
        assert_eq!(typed(&Value::Blob(vec![0xAB, 1])), json!("AB01"));
        assert_eq!(text(&Value::Text(String::new())), Json::Null);
        assert_eq!(cell(&json!(["a", 1])), "a, 1");
    }
}
