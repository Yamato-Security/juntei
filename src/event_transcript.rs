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

//! `parse-sqlite event-transcript`: the diagnostic data events of
//! `ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db`, which the Connected User
//! Experiences and Telemetry service (DiagTrack) keeps while "Turn on Diagnostic Data Viewer" is
//! on (it needs optional diagnostic data).
//!
//! One row of `events_persisted` per event: its time (a FILETIME, the same instant as the
//! payload's `time`), its full name, the SID of the user it concerns (empty for the system), the
//! binary that logged it, the provider group and producer it belongs to, and its payload: the
//! JSON the service would send, with the event's own fields in `data` and the device, operating
//! system and app in `ext`. `event_tags` and `tag_descriptions` give each event name its privacy
//! tags (Browsing History, Product and Service Usage and others).
//!
//! The database is read without SQLite by the page-level reader of `parse-sqlite browser`, with
//! the committed frames of its `-wal` file. Deleted events still in free space, on the freelist or
//! in older page versions of the log are recovered and marked. A payload is kept up to 1 MiB, and
//! a database up to 5,000,000 events.

use crate::cli::{EventTranscriptOptions, EventTranscriptOutputType};
use crate::color::JunteiColor;
use crate::progress;
use crate::sqlite_evidence::{self as sq, Columns, Files, RowState};
use crate::srum::Ordered;
use crate::util::{self, error_msg, fmt_num, p, p_label};
use browser_sqlite::{Database, Evidence, RecoveredRecord, Value};
use indicatif::ProgressBar;
use serde_json::{Value as Json, json};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// The file name `-d` looks for (case ignored).
const DATABASE: &str = "EventTranscript.db";
/// A database or log larger than this is not read: both are read into memory.
const MAX_FILE_SIZE: u64 = 4 * 1024 * 1024 * 1024;
/// Messages printed for the whole run; the rest are only counted.
const MAX_PRINTED_MESSAGES: usize = 10;
/// The longest payload kept; a longer one is cut there and kept as text.
const MAX_PAYLOAD_BYTES: usize = 1024 * 1024;
/// The most events read from one database (live and recovered).
const MAX_EVENTS: usize = 5_000_000;
/// The most `event_tags` and `event_categories` rows read from one database.
const MAX_TAG_ROWS: usize = 10_000_000;
/// The most tags or categories named for one event.
const MAX_TAGS_PER_EVENT: usize = 64;
/// The table of events.
const EVENTS: &str = "events_persisted";

/// Whether a file name is the one `-d` looks for.
pub fn is_database_name(name: &str) -> bool {
    name.eq_ignore_ascii_case(DATABASE)
}

/// The columns of a record, in order. JSON has the same keys, with `Tags`, `Categories` and
/// `LostColumns` as lists, and `Payload` and `OtherColumns` as objects.
const CSV_HEADER: &[&str] = &[
    "SourceFile",
    "Status",
    "Time",
    "EventName",
    "EventNameHash",
    "Producer",
    "ProducerID",
    "ProviderGroupGUID",
    "ProviderGroupID",
    "LoggingBinary",
    "FriendlyLoggingBinary",
    "UserSID",
    "User",
    "UserSource",
    "Tags",
    "Categories",
    "EventKeywords",
    "IsCore",
    "CompressedPayloadSize",
    "Payload",
    "RowID",
    "OtherColumns",
    "Confidence",
    "RecoveredFrom",
    "LostColumns",
    "Problems",
];

/// The columns of `events_persisted` a record interprets; any other with a value goes to
/// `OtherColumns` (`extra1` to `extra3`, empty in every database seen).
const INTERPRETED_COLUMNS: &[&str] = &[
    "sid",
    "timestamp",
    "payload",
    "full_event_name",
    "full_event_name_hash",
    "event_keywords",
    "is_core",
    "provider_group_id",
    "logging_binary_name",
    "friendly_logging_binary_name",
    "compressed_payload_size",
    "producer_id",
];

// --- inputs -------------------------------------------------------------------------------------

/// One database to read.
struct Source {
    path: PathBuf,
    /// `SourceFile`: the path below the input directory with `/` between its names, or the name
    /// of a file given with `-f`. Never an absolute path.
    shown: String,
}

impl Source {
    fn under(root: &Path, path: PathBuf) -> Self {
        let relative = crate::powershell_history::parts(path.strip_prefix(root).unwrap_or(&path));
        Self {
            shown: relative.join("/"),
            path,
        }
    }

    fn given(path: PathBuf) -> Self {
        let parts = crate::powershell_history::parts(&path);
        Self {
            shown: parts.last().cloned().unwrap_or_default(),
            path,
        }
    }
}

// --- reading ------------------------------------------------------------------------------------

/// Why a file produced no records.
enum Skip {
    /// Not an SQLite database, or one without `events_persisted`.
    NotTranscript(String),
    Unreadable(String),
    /// The output could not be written: nothing more can be saved.
    Output(io::Error),
}

/// What one database held.
#[derive(Default)]
struct Parsed {
    problems: Vec<String>,
    wal_applied: bool,
}

/// The tables an event's IDs point to.
#[derive(Default)]
struct Lookups {
    /// `producers`: the producer's name by its ID
    producers: HashMap<i64, String>,
    /// `provider_groups`: the group's GUID by its ID
    groups: HashMap<i64, String>,
    /// Which IDs would assign a current name or GUID to an unrelated older event.
    reused_producers: HashSet<i64>,
    reused_groups: HashSet<i64>,
    /// Tag names by event name hash
    tags: HashMap<i64, Vec<String>>,
    /// Category names by event name hash
    categories: HashMap<i64, Vec<String>>,
    /// Whether the tables are there (no table: the column stays empty without a problem)
    has_producers: bool,
    has_groups: bool,
}

/// A text value as stored, NULL and empty as nothing.
fn stored_text(value: &Value) -> Option<String> {
    match value {
        Value::Null => None,
        Value::Text(text) if text.is_empty() => None,
        Value::Text(text) => Some(text.clone()),
        other => Some(sq::cell(&sq::typed(other))),
    }
}

impl Lookups {
    fn read(db: &Database<'_>, problems: &mut Vec<String>) -> Self {
        let mut lookups = Self::default();
        // Each table's rows; a damaged table keeps the rows read before the damage.
        let mut each = |name: &str, f: &mut dyn FnMut(&Columns, &[Value]) -> bool| {
            let Some(table) = db.table(name) else {
                return false;
            };
            let columns = Columns::new(table);
            match db.rows(&table.name) {
                Ok(mut rows) => {
                    for row in &mut rows {
                        if !f(&columns, &row.values) {
                            problems.push(format!(
                                "{}: only the first {} rows were read",
                                table.name,
                                fmt_num(MAX_TAG_ROWS)
                            ));
                            break;
                        }
                    }
                    problems.extend(
                        rows.problems()
                            .iter()
                            .map(|problem| format!("{}: {problem}", table.name)),
                    );
                }
                Err(e) => problems.push(format!("{}: {e}", table.name)),
            }
            true
        };
        // The producer's name is producer_id_text (user_version 11) or producer_id_name (12)
        // The SQLite reader has already substituted the rowid for an integer
        // primary key. Substituting it for an ordinary NULL invents a link.
        lookups.has_producers = each("producers", &mut |columns, values| {
            let name = ["producer_id_text", "producer_id_name"]
                .iter()
                .find_map(|name| stored_text(columns.get(values, name)));
            if let (Some(id), Some(name)) = (columns.get(values, "producer_id").as_integer(), name)
            {
                lookups.producers.insert(id, name);
            }
            true
        });
        lookups.has_groups = each("provider_groups", &mut |columns, values| {
            if let (Some(id), Some(guid)) = (
                columns.get(values, "group_id").as_integer(),
                stored_text(columns.get(values, "group_guid")),
            ) {
                lookups.groups.insert(id, guid);
            }
            true
        });
        // Tag names: the en-US description when there is one, else the first
        let mut tag_names: HashMap<i64, (bool, String)> = HashMap::new();
        each("tag_descriptions", &mut |columns, values| {
            if let (Value::Integer(id), Some(name)) = (
                columns.get(values, "tag_id"),
                stored_text(columns.get(values, "tag_name")),
            ) {
                let english = matches!(columns.get(values, "locale_name"),
                    Value::Text(locale) if locale.eq_ignore_ascii_case("en-US"));
                match tag_names.get(id) {
                    Some((true, _)) => {}
                    Some((false, _)) if !english => {}
                    _ => {
                        tag_names.insert(*id, (english, name));
                    }
                }
            }
            true
        });
        let mut category_names: HashMap<i64, String> = HashMap::new();
        each("categories", &mut |columns, values| {
            if let (Some(id), Some(name)) = (
                columns.get(values, "category_id").as_integer(),
                stored_text(columns.get(values, "category_id_text")),
            ) {
                category_names.insert(id, name);
            }
            true
        });
        for (table, column, names, map) in [
            (
                "event_tags",
                "tag_id",
                &tag_names
                    .into_iter()
                    .map(|(id, (_, name))| (id, name))
                    .collect::<HashMap<_, _>>(),
                &mut lookups.tags,
            ),
            (
                "event_categories",
                "category_id",
                &category_names,
                &mut lookups.categories,
            ),
        ] {
            let mut read = 0usize;
            let mut seen: HashSet<(i64, i64)> = HashSet::new();
            each(table, &mut |columns, values| {
                read += 1;
                if read > MAX_TAG_ROWS {
                    return false;
                }
                if let (Value::Integer(hash), Value::Integer(id)) = (
                    columns.get(values, "full_event_name_hash"),
                    columns.get(values, column),
                ) && seen.insert((*hash, *id))
                {
                    let list = map.entry(*hash).or_default();
                    if list.len() < MAX_TAGS_PER_EVENT {
                        // An ID without a description keeps its number
                        list.push(names.get(id).cloned().unwrap_or_else(|| id.to_string()));
                    }
                }
                true
            });
        }
        lookups
    }
}

/// Counts for the summary.
#[derive(Default)]
struct Stats {
    databases: usize,
    with_wal: usize,
    not_transcript: usize,
    unreadable: usize,
    live: usize,
    deleted: usize,
    uncommitted: usize,
    invalid_wal: usize,
    names: BTreeSet<String>,
    producers: BTreeMap<String, usize>,
    users: BTreeSet<String>,
    first: Option<String>,
    last: Option<String>,
    untimed: usize,
    with_problems: usize,
    problems: usize,
}

impl Stats {
    fn record(&mut self, record: &Record) {
        let get = |name: &str| {
            record
                .columns
                .iter()
                .find(|(column, _)| column == name)
                .map_or(&Json::Null, |(_, value)| value)
        };
        match record.state {
            RowState::Live => self.live += 1,
            RowState::Deleted => self.deleted += 1,
            RowState::Uncommitted => self.uncommitted += 1,
            RowState::InvalidWal => self.invalid_wal += 1,
        }
        if !get("Problems").is_null() {
            self.with_problems += 1;
        }
        // Do not extend the ranges or other counts with speculative rows.
        if record.state.uncertain() {
            return;
        }
        if let Json::String(name) = get("EventName") {
            self.names.insert(name.clone());
        }
        let producer = match (get("Producer"), get("ProducerID")) {
            (Json::String(name), _) => name.clone(),
            (_, Json::Number(id)) => format!("(ID {id})"),
            _ => "(none)".to_string(),
        };
        *self.producers.entry(producer).or_default() += 1;
        if let Json::String(sid) = get("UserSID") {
            self.users.insert(sid.to_ascii_uppercase());
        }
        match get("Time") {
            Json::String(time) => {
                if self
                    .first
                    .as_deref()
                    .is_none_or(|first| earlier(time, first))
                {
                    self.first = Some(time.clone());
                }
                if self.last.as_deref().is_none_or(|last| earlier(last, time)) {
                    self.last = Some(time.clone());
                }
            }
            _ => self.untimed += 1,
        }
    }
}

/// Whether RFC 3339 time `a` is before `b`.
fn earlier(a: &str, b: &str) -> bool {
    match (
        chrono::DateTime::parse_from_rfc3339(a),
        chrono::DateTime::parse_from_rfc3339(b),
    ) {
        (Ok(a), Ok(b)) => a < b,
        _ => a < b,
    }
}

/// Reads one database and writes its records.
fn parse(
    source: &Source,
    records: &mut Option<Records>,
    stats: &mut Stats,
) -> Result<Parsed, Skip> {
    let files =
        Files::read(&source.path, MAX_FILE_SIZE).map_err(|e| Skip::Unreadable(e.to_string()))?;
    let opened = files.open().map_err(Skip::NotTranscript)?;
    let db = &opened.db;
    let mut parsed = Parsed {
        problems: opened.problems.clone(),
        wal_applied: opened.wal_applied,
    };
    let Some(table) = db.table(EVENTS) else {
        let mut why = format!("no {EVENTS} table");
        if db.tables.is_empty() {
            why.push_str(" (the database reads empty");
            if !files.has_wal() {
                why.push_str("; its -wal file, which may hold every table, is missing");
            }
            why.push(')');
        }
        let notes = parsed.problems.join("; ");
        if !notes.is_empty() {
            why.push_str("; ");
            why.push_str(&notes);
        }
        return Err(Skip::NotTranscript(why));
    };
    let columns = Columns::new(table);
    if !(columns.has("full_event_name") || columns.has("full_event_name_hash"))
        || !(columns.has("timestamp") || columns.has("payload"))
    {
        return Err(Skip::NotTranscript(format!(
            "{EVENTS} columns do not match Windows diagnostic data"
        )));
    }
    for name in ["timestamp", "full_event_name", "payload"] {
        if !columns.has(name) {
            parsed
                .problems
                .push(format!("{EVENTS} has no {name} column"));
        }
    }
    let mut lookups = Lookups::read(db, &mut parsed.problems);
    let write = |records: &mut Option<Records>, stats: &mut Stats, record: Record| {
        stats.record(&record);
        match records {
            Some(records) => records.write(&record).map_err(Skip::Output),
            None => Ok(()),
        }
    };
    let mut count = 0usize;
    let mut capped = false;

    // --- live rows ---
    let mut live = Live::default();
    match db.rows(&table.name) {
        Ok(mut rows) => {
            for row in &mut rows {
                count += 1;
                if count > MAX_EVENTS {
                    capped = true;
                    break;
                }
                live.copies.insert(sq::fingerprint(&row.values));
                if let Some(time) = columns
                    .get(&row.values, "timestamp")
                    .as_integer()
                    .filter(|t| *t > 0)
                {
                    live.ids.insert((row.rowid, time));
                    if let Some(hash) = columns
                        .get(&row.values, "full_event_name_hash")
                        .as_integer()
                    {
                        live.names.insert((time, hash));
                    }
                }
                let record = build(
                    source,
                    &columns,
                    &row.values,
                    Some(row.rowid),
                    &lookups,
                    None,
                );
                write(records, stats, record)?;
            }
            parsed.problems.extend(
                rows.problems()
                    .iter()
                    .map(|problem| format!("{}: {problem}", table.name)),
            );
        }
        Err(e) => parsed.problems.push(format!("{}: {e}", table.name)),
    }

    // --- recovered rows ---
    let recovered = db.recover();
    parsed.problems.extend(
        recovered
            .problems
            .iter()
            .map(|problem| format!("recovery: {problem}")),
    );
    let owners = sq::page_owners(db);
    let mut found = Vec::new();
    for row in recovered.records.iter().chain(&recovered.older_versions) {
        let record = sq::assign_by_page(row, &owners);
        let Some(name) = record.table.as_deref() else {
            continue;
        };
        if name == table.name {
            found.push(record);
        } else if name.eq_ignore_ascii_case("producers")
            && let Some(id) = sq::conflicting_lookup_id(
                db,
                &owners,
                &record,
                "producer_id",
                &["producer_id_text", "producer_id_name"],
                &lookups.producers,
            )
        {
            lookups.reused_producers.insert(id);
        } else if name.eq_ignore_ascii_case("provider_groups")
            && let Some(id) = sq::conflicting_lookup_id(
                db,
                &owners,
                &record,
                "group_id",
                &["group_guid"],
                &lookups.groups,
            )
        {
            lookups.reused_groups.insert(id);
        }
    }
    let mut fragments = 0usize;
    for (found, values) in recovered_rows(&columns, found.iter(), &live) {
        if capped {
            break;
        }
        count += 1;
        if count > MAX_EVENTS {
            capped = true;
            break;
        }
        let lost = sq::lost_columns(&columns, found);
        let record = build(
            source,
            &columns,
            &values,
            found.rowid,
            &lookups,
            Some((found, &lost)),
        );
        // A record whose header was rebuilt from the table's shape, with no time or a time that
        // is no time: bytes of other records read at the wrong place, not an event.
        if found.evidence == Evidence::Shape && record.get("Time").is_null() {
            fragments += 1;
            continue;
        }
        write(records, stats, record)?;
    }
    if fragments > 0 {
        parsed.problems.push(format!(
            "recovery: left out {fragments} carved {} without a time (record header rebuilt)",
            if fragments == 1 { "record" } else { "records" },
        ));
    }
    if capped {
        parsed.problems.push(format!(
            "only the first {} events were read",
            fmt_num(MAX_EVENTS)
        ));
    }
    Ok(parsed)
}

/// What the live events are known by.
#[derive(Default)]
struct Live {
    /// Their values
    copies: HashSet<[u8; 32]>,
    /// Their rowid and time
    ids: HashSet<(i64, i64)>,
    /// Their time and event name hash, for a recovered copy whose rowid was lost
    names: HashSet<(i64, i64)>,
}

/// The recovered rows to report: not a copy of a live event (an older page version of an event
/// that is still there, whole or in part: the same rowid and time, or the same time and name
/// when the rowid was lost), each once per recovery state, the most complete copy kept. Events
/// are written once and not changed.
fn recovered_rows<'r>(
    columns: &Columns,
    found: impl Iterator<Item = &'r RecoveredRecord>,
    live: &Live,
) -> Vec<(&'r RecoveredRecord, Vec<Value>)> {
    let rank = |record: &RecoveredRecord| {
        let evidence = match record.evidence {
            Evidence::CellPointer => 3,
            Evidence::Cell => 2,
            Evidence::Record => 1,
            Evidence::Shape => 0,
        };
        (
            record.confidence,
            evidence,
            Reverse(record.values.iter().filter(|v| v.is_none()).count()),
        )
    };
    let mut kept: Vec<(&RecoveredRecord, Vec<Value>)> = Vec::new();
    let mut at: HashMap<(RowState, [u8; 32]), usize> = HashMap::new();
    for record in found {
        let values = sq::recovered_values(record);
        let print = sq::fingerprint(&values);
        // Missing timestamps and hashes cannot establish that two events
        // are copies. In that case only suppress exact matches.
        let copy = columns
            .get(&values, "timestamp")
            .as_integer()
            .is_some_and(|time| match record.rowid {
                Some(rowid) => live.ids.contains(&(rowid, time)),
                None => columns
                    .get(&values, "full_event_name_hash")
                    .as_integer()
                    .is_some_and(|hash| live.names.contains(&(time, hash))),
            });
        if copy || live.copies.contains(&print) {
            continue;
        }
        let key = (RowState::recovered(record), print);
        match at.get(&key) {
            Some(&index) => {
                if rank(record) > rank(kept[index].0) {
                    kept[index] = (record, values);
                }
            }
            None => {
                at.insert(key, kept.len());
                kept.push((record, values));
            }
        }
    }
    kept
}

// --- records ------------------------------------------------------------------------------------

/// One record: its columns in `CSV_HEADER` order.
struct Record {
    state: RowState,
    columns: Vec<(String, Json)>,
}

impl Record {
    fn push(&mut self, name: &str, value: Json) {
        self.columns.push((name.to_string(), value));
    }

    fn get(&self, name: &str) -> &Json {
        self.columns
            .iter()
            .find(|(column, _)| column == name)
            .map_or(&Json::Null, |(_, value)| value)
    }

    fn cells(&self) -> Vec<String> {
        self.columns
            .iter()
            .map(|(_, value)| sq::cell(value))
            .collect()
    }
}

/// A logging binary's name without the NUL characters some rows end with.
fn binary_name(value: &Value) -> Json {
    match stored_text(value) {
        Some(text) => {
            let trimmed = text.trim_end_matches('\0');
            if trimmed.is_empty() {
                Json::Null
            } else {
                json!(trimmed)
            }
        }
        None => Json::Null,
    }
}

/// The payload: a JSON object as stored, or its text when it is no JSON or too long.
fn payload(value: &Value, problems: &mut Vec<String>) -> Json {
    let text = match value {
        Value::Null => return Json::Null,
        Value::Text(text) if text.is_empty() => return Json::Null,
        Value::Text(text) => text.as_str(),
        Value::Blob(bytes) => match std::str::from_utf8(bytes) {
            Ok(text) => text,
            Err(_) => {
                let shown = &bytes[..bytes.len().min(MAX_PAYLOAD_BYTES / 2)];
                if shown.len() == bytes.len() {
                    problems.push(format!(
                        "payload: {} bytes that are not UTF-8 text, kept in hexadecimal",
                        bytes.len()
                    ));
                } else {
                    problems.push(format!(
                        "payload: {} bytes that are not UTF-8 text; only the first {} bytes kept in hexadecimal",
                        fmt_num(bytes.len()), fmt_num(shown.len())
                    ));
                }
                return json!(sq::hex(shown));
            }
        },
        other => return sq::typed(other),
    };
    if text.len() > MAX_PAYLOAD_BYTES {
        let mut end = MAX_PAYLOAD_BYTES;
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        problems.push(format!(
            "payload: {} bytes; only the first {} kept, as text",
            fmt_num(text.len()),
            fmt_num(end)
        ));
        return json!(text[..end]);
    }
    match serde_json::from_str::<Json>(text.strip_prefix('\u{feff}').unwrap_or(text)) {
        Ok(parsed @ Json::Object(_)) => parsed,
        Ok(_) => {
            problems.push("payload: JSON that is not an object, kept as text".into());
            json!(text)
        }
        Err(e) => {
            problems.push(format!("payload: not JSON ({e}), kept as text"));
            json!(text)
        }
    }
}

/// The record of one row (live, or recovered when `recovered` is given).
fn build(
    source: &Source,
    columns: &Columns,
    values: &[Value],
    rowid: Option<i64>,
    lookups: &Lookups,
    recovered: Option<(&RecoveredRecord, &[String])>,
) -> Record {
    let mut problems: Vec<String> = Vec::new();
    let get = |name: &str| columns.get(values, name);
    let state = recovered.map_or(RowState::Live, |(record, _)| RowState::recovered(record));
    let mut record = Record {
        state,
        columns: Vec::with_capacity(CSV_HEADER.len()),
    };
    let hash = get("full_event_name_hash").as_integer();
    let producer_id = get("producer_id").as_integer();
    let producer = producer_id.and_then(|id| {
        if state != RowState::Live && lookups.reused_producers.contains(&id) {
            problems.push(format!(
                "producer_id {id} has conflicting names in producers"
            ));
            return None;
        }
        let name = lookups.producers.get(&id).cloned();
        if name.is_none() && lookups.has_producers {
            problems.push(format!("producer_id {id} is not in producers"));
        }
        name
    });
    let group_id = get("provider_group_id").as_integer();
    let group = group_id.and_then(|id| {
        if state != RowState::Live && lookups.reused_groups.contains(&id) {
            problems.push(format!(
                "provider_group_id {id} has conflicting GUIDs in provider_groups"
            ));
            return None;
        }
        let guid = lookups.groups.get(&id).cloned();
        if guid.is_none() && lookups.has_groups {
            problems.push(format!("provider_group_id {id} is not in provider_groups"));
        }
        guid
    });
    let names = |map: &HashMap<i64, Vec<String>>| {
        hash.and_then(|hash| map.get(&hash))
            .map_or(Json::Null, |list| json!(list))
    };
    let sid = stored_text(get("sid"));
    let user = sid
        .as_deref()
        .and_then(crate::security_descriptor::well_known_name);

    record.push("SourceFile", json!(source.shown));
    record.push("Status", json!(state.label()));
    record.push(
        "Time",
        sq::filetime("timestamp", get("timestamp"), &mut problems),
    );
    record.push("EventName", sq::text(get("full_event_name")));
    record.push("EventNameHash", sq::typed(get("full_event_name_hash")));
    record.push("Producer", producer.map_or(Json::Null, |name| json!(name)));
    record.push("ProducerID", sq::typed(get("producer_id")));
    record.push(
        "ProviderGroupGUID",
        group.map_or(Json::Null, |guid| json!(guid)),
    );
    record.push("ProviderGroupID", sq::typed(get("provider_group_id")));
    record.push("LoggingBinary", binary_name(get("logging_binary_name")));
    record.push(
        "FriendlyLoggingBinary",
        binary_name(get("friendly_logging_binary_name")),
    );
    record.push("UserSID", sid.map_or(Json::Null, |sid| json!(sid)));
    record.push("User", user.map_or(Json::Null, |name| json!(name)));
    record.push(
        "UserSource",
        user.map_or(Json::Null, |_| json!("WellKnownSID")),
    );
    record.push("Tags", names(&lookups.tags));
    record.push("Categories", names(&lookups.categories));
    record.push("EventKeywords", sq::typed(get("event_keywords")));
    record.push("IsCore", sq::typed(get("is_core")));
    record.push(
        "CompressedPayloadSize",
        sq::typed(get("compressed_payload_size")),
    );
    record.push("Payload", payload(get("payload"), &mut problems));
    record.push("RowID", rowid.map_or(Json::Null, |id| json!(id)));
    record.push(
        "OtherColumns",
        sq::other_columns(columns, values, INTERPRETED_COLUMNS),
    );
    for (name, value) in sq::recovery_columns(EVENTS, recovered) {
        record.push(name, value);
    }
    record.push(
        "Problems",
        if problems.is_empty() {
            Json::Null
        } else {
            json!(problems.join("; "))
        },
    );
    debug_assert_eq!(
        record
            .columns
            .iter()
            .map(|(name, _)| name.as_str())
            .collect::<Vec<_>>(),
        CSV_HEADER
    );
    record
}

// --- writers ------------------------------------------------------------------------------------

/// Where the records go, written one at a time.
enum Records {
    Csv(Box<csv::Writer<Box<dyn Write>>>),
    /// Pretty JSON objects when `true`, else one object per line.
    Json(Box<dyn Write>, bool),
}

impl Records {
    /// A CSV gets its header now, so that it has one also without records.
    fn new(out: Box<dyn Write>, output_type: EventTranscriptOutputType) -> io::Result<Self> {
        Ok(match output_type {
            EventTranscriptOutputType::Csv => {
                let mut csv = csv::Writer::from_writer(out);
                csv.write_record(crate::output_schema::headers(CSV_HEADER.iter().copied())?)?;
                Records::Csv(Box::new(csv))
            }
            EventTranscriptOutputType::Json => Records::Json(out, true),
            EventTranscriptOutputType::Jsonl => Records::Json(out, false),
        })
    }

    fn write(&mut self, record: &Record) -> io::Result<()> {
        match self {
            Records::Csv(csv) => csv.write_record(record.cells()).map_err(io::Error::other),
            Records::Json(out, pretty) => {
                crate::output_schema::write_json(&mut *out, &Ordered(&record.columns), *pretty)?;
                out.write_all(b"\n")
            }
        }
    }

    fn finish(self) -> io::Result<()> {
        match self {
            Records::Csv(mut csv) => csv.flush(),
            Records::Json(mut out, _) => out.flush(),
        }
    }
}

// --- command ------------------------------------------------------------------------------------

/// Run the command; returns the exit status.
pub fn run(opts: &EventTranscriptOptions) -> i32 {
    let no_color = opts.common.no_color;
    let data_on_stdout = opts.data_on_stdout();
    let report_error = |bar: Option<&ProgressBar>, msg: &str| {
        if data_on_stdout {
            eprintln!("{msg}");
        } else {
            progress::suspended(bar, || error_msg(no_color, msg));
        }
    };

    // --- inputs ---------------------------------------------------------------------------
    let sources = match (&opts.filepath, &opts.directory) {
        (Some(f), _) => {
            if !f.is_file() {
                report_error(None, &format!("The file does not exist: {}", f.display()));
                return 1;
            }
            vec![Source::given(f.clone())]
        }
        (None, Some(d)) => {
            if !d.is_dir() {
                report_error(
                    None,
                    &format!("The directory does not exist: {}", d.display()),
                );
                return 1;
            }
            let found: Vec<Source> = util::find_files(d, is_database_name)
                .into_iter()
                .map(|path| Source::under(d, path))
                .collect();
            if found.is_empty() {
                report_error(
                    None,
                    &format!(
                        "No diagnostic data databases (EventTranscript.db) were found in {}",
                        d.display()
                    ),
                );
                return 1;
            }
            found
        }
        (None, None) => unreachable!("clap requires -f or -d"),
    };
    let sink =
        match crate::registry::sink(opts.output.as_ref(), opts.clobber, data_on_stdout, || {
            sources
                .iter()
                .flat_map(|source| crate::browser::sqlite_inputs(&source.path))
                .collect()
        }) {
            Ok(sink) => sink,
            Err(msg) => {
                report_error(None, &msg);
                return 1;
            }
        };
    let mut records = match sink
        .map(|sink| Records::new(sink, opts.output_type()))
        .transpose()
    {
        Ok(records) => records,
        Err(e) => {
            report_error(None, &format!("Could not write the records: {e}"));
            return 1;
        }
    };
    if !data_on_stdout {
        let total: u64 = sources
            .iter()
            .flat_map(|source| {
                std::iter::once(source.path.clone())
                    .chain(crate::browser::companion(&source.path, "-wal"))
            })
            .map(|path| path.metadata().map_or(0, |m| m.len()))
            .sum();
        p_label(
            no_color,
            "Diagnostic data databases: ",
            &fmt_num(sources.len()),
        );
        p_label(no_color, "Total file size: ", &util::size_display(total));
        p(None, "", true);
    }
    let bar = (!data_on_stdout).then(|| {
        p(
            JunteiColor::Orange.rdg(no_color),
            "Parsing in progress. Please wait.",
            true,
        );
        p(None, "", true);
        progress::progress_bar(sources.len(), no_color)
    });

    // --- read and write ---------------------------------------------------------------------
    let mut stats = Stats::default();
    let mut printed = 0usize;
    let report = |bar: Option<&ProgressBar>, printed: &mut usize, message: &str| {
        *printed += 1;
        if *printed <= MAX_PRINTED_MESSAGES {
            report_error(bar, message);
        }
    };
    for source in &sources {
        if let Some(b) = &bar {
            b.set_message(progress::message(&source.path));
        }
        match parse(source, &mut records, &mut stats) {
            Ok(parsed) => {
                stats.databases += 1;
                stats.with_wal += usize::from(parsed.wal_applied);
                stats.problems += parsed.problems.len();
                for problem in &parsed.problems {
                    report(
                        bar.as_ref(),
                        &mut printed,
                        &format!("{}: {problem}", source.shown),
                    );
                }
            }
            Err(Skip::NotTranscript(why)) => {
                stats.not_transcript += 1;
                report(
                    bar.as_ref(),
                    &mut printed,
                    &format!(
                        "Not read as a diagnostic data database: {}: {why}",
                        source.shown
                    ),
                );
            }
            Err(Skip::Unreadable(why)) => {
                stats.unreadable += 1;
                report(
                    bar.as_ref(),
                    &mut printed,
                    &format!("Could not read {}: {why}", source.shown),
                );
            }
            Err(Skip::Output(e)) => {
                // The output is gone (a full disk, a closed pipe): reading on cannot save anything
                if let Some(b) = &bar {
                    b.abandon();
                }
                report_error(None, &format!("Could not write the records: {e}"));
                return 1;
            }
        }
        if let Some(b) = &bar {
            b.inc(1);
        }
    }
    if printed > MAX_PRINTED_MESSAGES {
        report_error(
            bar.as_ref(),
            &format!(
                "{} more messages were not printed",
                fmt_num(printed - MAX_PRINTED_MESSAGES)
            ),
        );
    }
    if let Some(b) = &bar {
        b.finish_with_message(progress::finished_message(no_color));
    }
    if let Some(records) = records
        && let Err(e) = records.finish()
    {
        report_error(None, &format!("Could not write the records: {e}"));
        return 1;
    }

    // --- summary ---------------------------------------------------------------------------
    if !data_on_stdout {
        print_summary(&stats, no_color);
        let total = stats.live + stats.deleted + stats.uncommitted + stats.invalid_wal;
        if total > 0 {
            if let Some(out) = &opts.output {
                p_label(
                    no_color,
                    "Results saved: ",
                    &format!("{} ({})", out.display(), util::file_size_display(out)),
                );
            } else {
                p(
                    None,
                    "To save every record, add -o <FILE> (-t csv, json or jsonl).",
                    true,
                );
            }
        }
    }
    i32::from(stats.databases == 0)
}

fn print_summary(stats: &Stats, no_color: bool) {
    p(None, "", true);
    let mut read = fmt_num(stats.databases);
    if stats.with_wal > 0 {
        read = format!(
            "{read} ({} with a -wal file applied)",
            fmt_num(stats.with_wal)
        );
    }
    p_label(no_color, "Databases read: ", &read);
    if stats.not_transcript > 0 {
        p_label(
            no_color,
            "Not diagnostic data databases: ",
            &fmt_num(stats.not_transcript),
        );
    }
    if stats.unreadable > 0 {
        p_label(no_color, "Could not read: ", &fmt_num(stats.unreadable));
    }
    p_label(no_color, "Events: ", &fmt_num(stats.live));
    if !stats.names.is_empty() {
        p_label(no_color, "Event names: ", &fmt_num(stats.names.len()));
    }
    if !stats.producers.is_empty() {
        p_label(
            no_color,
            "Producers: ",
            &stats
                .producers
                .iter()
                .map(|(name, n)| format!("{name} {}", fmt_num(*n)))
                .collect::<Vec<_>>()
                .join(", "),
        );
    }
    if !stats.users.is_empty() {
        p_label(no_color, "User SIDs: ", &fmt_num(stats.users.len()));
    }
    if let (Some(first), Some(last)) = (&stats.first, &stats.last) {
        p_label(no_color, "Event times: ", &format!("{first} to {last}"));
    }
    if stats.untimed > 0 {
        p_label(no_color, "Events without a time: ", &fmt_num(stats.untimed));
    }
    if stats.deleted > 0 {
        p_label(
            no_color,
            "Deleted events recovered: ",
            &fmt_num(stats.deleted),
        );
    }
    if stats.uncommitted > 0 {
        p_label(
            no_color,
            "Uncommitted WAL rows: ",
            &fmt_num(stats.uncommitted),
        );
    }
    if stats.invalid_wal > 0 {
        p_label(
            no_color,
            "Rows from invalid WAL frames: ",
            &fmt_num(stats.invalid_wal),
        );
    }
    if stats.with_problems > 0 {
        p_label(
            no_color,
            "Records with problems: ",
            &fmt_num(stats.with_problems),
        );
    }
    if stats.problems > 0 {
        p_label(no_color, "Database problems: ", &fmt_num(stats.problems));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_database_is_found_by_name() {
        assert!(is_database_name("EventTranscript.db"));
        assert!(is_database_name("eventtranscript.DB"));
        assert!(!is_database_name("EventTranscript.db-wal"));
        assert!(!is_database_name("CapabilityAccessManager.db"));
    }

    #[test]
    fn payloads_are_objects_or_text_with_a_problem() {
        let mut problems = Vec::new();
        let object = payload(
            &Value::Text(r#"{"ver":"4.0","data":{"A":1}}"#.into()),
            &mut problems,
        );
        assert_eq!(object["data"]["A"], 1);
        assert!(problems.is_empty());
        assert_eq!(payload(&Value::Null, &mut problems), Json::Null);
        assert_eq!(
            payload(&Value::Text("{not json".into()), &mut problems),
            json!("{not json")
        );
        assert_eq!(
            payload(&Value::Text("[1]".into()), &mut problems),
            json!("[1]")
        );
        assert_eq!(
            payload(&Value::Blob(vec![0xFF, 0x00]), &mut problems),
            json!("FF00")
        );
        assert_eq!(problems.len(), 3, "{problems:?}");
        // Too long: cut at a character boundary
        let long = format!("{{\"a\":\"{}\"}}", "é".repeat(MAX_PAYLOAD_BYTES));
        let mut problems = Vec::new();
        let cut = payload(&Value::Text(long), &mut problems);
        let cut = cut.as_str().unwrap();
        assert!(cut.len() <= MAX_PAYLOAD_BYTES && cut.len() > MAX_PAYLOAD_BYTES - 4);
        assert!(problems[0].contains("only the first"), "{problems:?}");
        // Nesting deeper than the JSON reader allows: text, no panic
        let deep = format!("{}{}", "[".repeat(10_000), "]".repeat(10_000));
        let mut problems = Vec::new();
        assert!(payload(&Value::Text(deep), &mut problems).is_string());
        assert_eq!(problems.len(), 1);
    }

    #[test]
    fn recovery_keeps_binary_payloads_distinct_from_identical_looking_hex_text() {
        use sq::fingerprint;
        assert_ne!(
            fingerprint(&[Value::Blob(vec![0xab])]),
            fingerprint(&[Value::Text("AB".into())])
        );
        assert_ne!(
            fingerprint(&[Value::Text("ab".into()), Value::Text("c".into())]),
            fingerprint(&[Value::Text("a".into()), Value::Text("bc".into())])
        );
    }

    #[test]
    fn utf8_bom_does_not_hide_a_json_object() {
        let mut problems = Vec::new();
        let data = "\u{feff}{\"message\":\"通知\"}";
        assert_eq!(
            payload(&Value::Blob(data.as_bytes().to_vec()), &mut problems),
            json!({"message":"通知"})
        );
        assert!(problems.is_empty());
    }

    #[test]
    fn binary_payloads_report_every_truncation() {
        let mut problems = Vec::new();
        let data = Value::Blob(vec![0xff; MAX_PAYLOAD_BYTES / 2 + 1]);
        let shown = payload(&data, &mut problems);
        assert_eq!(shown.as_str().unwrap().len(), MAX_PAYLOAD_BYTES);
        assert!(
            problems.iter().any(|p| p.contains("only the first")),
            "{problems:?}"
        );
    }

    #[test]
    fn logging_binaries_lose_their_trailing_nuls() {
        assert_eq!(
            binary_name(&Value::Text(
                "Microsoft Windows Diagnostics Tracking\0".into()
            )),
            json!("Microsoft Windows Diagnostics Tracking")
        );
        assert_eq!(binary_name(&Value::Text("\0".into())), Json::Null);
        assert_eq!(binary_name(&Value::Null), Json::Null);
    }

    #[test]
    fn the_header_has_the_record_columns_and_no_collisions() {
        let labels = crate::output_schema::headers(CSV_HEADER.iter().copied()).unwrap();
        assert_eq!(labels, CSV_HEADER);
    }
}
