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

//! `parse-sqlite capability-access`: the Capability Access Manager's databases in
//! `ProgramData\Microsoft\Windows\CapabilityAccessManager\`, which Windows 11 writes instead of
//! the usage times of the registry's `ConsentStore` keys.
//!
//! `CapabilityAccessManager.db` keeps one row per use of a capability (the camera, the
//! microphone, the location and others) by a packaged app (`PackagedUsageHistory`) or a desktop
//! program (`NonPackagedUsageHistory`), with its start and stop as FILETIMEs (UTC). Windows writes
//! the row when the use stops: a use still going on when the database was copied is not in it.
//! Every other column is the ID of a row of a lookup table (`Capabilities`, `BinaryFullPaths`,
//! `Users` and so on); 0 is none. The database also keeps the desktop programs a prompt was
//! considered for (`NonPackagedGlobalPromptHistory`, `PackagedGlobalPromptHistory`) and the file
//! and program IDs seen for a path (`NonPackagedIdentityRelationship`).
//!
//! `CapabilityConsentStorage.db`, beside it, keeps the privacy settings: the device-wide switch
//! (`SystemGlobal`), each user's switch (`UserGlobal`), each user's switch for desktop programs
//! (`ClassicGlobal`) and each user's setting per packaged app (`App`), 1 Allow, 2 Deny and
//! 3 Prompt, as the registry's `ConsentStore` keys show them.
//!
//! Both are read without SQLite by the page-level reader of `parse-sqlite browser`, with the
//! committed frames of the `-wal` file, which on a running system often holds every recent row.
//! Tables and columns are found by name, so older schemas (without `Context` or `BinaryNames`)
//! are read. Deleted rows still in free space, on the freelist or in older page versions of the
//! log are recovered and marked.

use crate::cli::{CapabilityAccessOptions, CapabilityAccessOutputType};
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

/// The file names `-d` looks for (case ignored).
const USAGE_DATABASE: &str = "CapabilityAccessManager.db";
const CONSENT_DATABASE: &str = "CapabilityConsentStorage.db";
/// A database or log larger than this is not read: both are read into memory, and a real one
/// is a few megabytes.
const MAX_FILE_SIZE: u64 = 1024 * 1024 * 1024;
/// Messages printed for the whole run; the rest are only counted.
const MAX_PRINTED_MESSAGES: usize = 10;

/// Whether a file name is one `-d` looks for.
pub fn is_database_name(name: &str) -> bool {
    name.eq_ignore_ascii_case(USAGE_DATABASE) || name.eq_ignore_ascii_case(CONSENT_DATABASE)
}

/// The columns of a record, in order. JSON has the same keys, with `OtherColumns` and
/// `LostColumns` as an object and a list.
const CSV_HEADER: &[&str] = &[
    "SourceFile",
    "RecordType",
    "Table",
    "Status",
    "StartTime",
    "StopTime",
    "DurationSeconds",
    "ShownTime",
    "LastObservedTime",
    "Capability",
    "AppType",
    "PackageFamilyName",
    "BinaryPath",
    "BinaryName",
    "AppName",
    "ServiceName",
    "UserSID",
    "User",
    "UserSource",
    "AccessBlocked",
    "Scope",
    "Setting",
    "SettingValue",
    "ConsentID",
    "FileID",
    "SHA1",
    "ProgramID",
    "AccessGUID",
    "Label",
    "Context",
    "RowID",
    "OtherColumns",
    "Confidence",
    "RecoveredFrom",
    "LostColumns",
    "Problems",
];

/// A column holding the ID of a lookup table's row, and that table.
const REFERENCES: &[(&str, &str)] = &[
    ("Capability", "Capabilities"),
    ("PackageFamilyName", "PackageFamilyNames"),
    ("BinaryFullPath", "BinaryFullPaths"),
    ("UserSid", "Users"),
    ("FileID", "FileIDs"),
    ("ProgramID", "ProgramIDs"),
    ("AccessGUID", "AccessGUIDs"),
    ("AppName", "AppNames"),
    ("ServiceName", "ServiceNames"),
    ("BinaryName", "BinaryNames"),
];

/// What a table's rows are.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Usage,
    Prompt,
    Identity,
    Consent,
}

impl Kind {
    fn label(self) -> &'static str {
        match self {
            Kind::Usage => "Usage",
            Kind::Prompt => "GlobalPrompt",
            Kind::Identity => "Identity",
            Kind::Consent => "Consent",
        }
    }
}

/// A table whose rows are records: its kind, whether its apps are packaged, and for the consent
/// tables the scope of the setting and whether the meaning of its values was verified.
struct Spec {
    table: &'static str,
    kind: Kind,
    packaged: Option<bool>,
    scope: Option<&'static str>,
    named_values: bool,
}

impl Spec {
    /// Some table names, especially App, occur in unrelated databases.
    /// Require identifying columns, allowing for older or incomplete schemas.
    fn matches(&self, columns: &Columns) -> bool {
        match self.kind {
            Kind::Usage => {
                columns.has("Capability")
                    && (columns.has("LastUsedTimeStart") || columns.has("LastUsedTimeStop"))
            }
            Kind::Prompt => {
                columns.has("Capability")
                    && (columns.has("UserSid")
                        || columns.has("ShownTime")
                        || columns.has("PackageFamilyName"))
            }
            Kind::Identity => {
                columns.has("BinaryFullPath")
                    && (columns.has("FileID")
                        || columns.has("ProgramID")
                        || columns.has("LastObservedTime"))
            }
            Kind::Consent => columns.has("Capability") && columns.has("Value"),
        }
    }
}

const SPECS: &[Spec] = &[
    Spec {
        table: "NonPackagedUsageHistory",
        kind: Kind::Usage,
        packaged: Some(false),
        scope: None,
        named_values: false,
    },
    Spec {
        table: "PackagedUsageHistory",
        kind: Kind::Usage,
        packaged: Some(true),
        scope: None,
        named_values: false,
    },
    Spec {
        table: "NonPackagedGlobalPromptHistory",
        kind: Kind::Prompt,
        packaged: Some(false),
        scope: None,
        named_values: false,
    },
    Spec {
        table: "PackagedGlobalPromptHistory",
        kind: Kind::Prompt,
        packaged: Some(true),
        scope: None,
        named_values: false,
    },
    Spec {
        table: "NonPackagedIdentityRelationship",
        kind: Kind::Identity,
        packaged: Some(false),
        scope: None,
        named_values: false,
    },
    // The privacy settings: 1 Allow, 2 Deny, 3 Prompt, as the registry's ConsentStore keys show
    // the same settings (HKLM for SystemGlobal, the user's key for the others, its NonPackaged
    // subkey for ClassicGlobal and a subkey per package for App).
    Spec {
        table: "SystemGlobal",
        kind: Kind::Consent,
        packaged: None,
        scope: Some("System"),
        named_values: true,
    },
    Spec {
        table: "UserGlobal",
        kind: Kind::Consent,
        packaged: None,
        scope: Some("User"),
        named_values: true,
    },
    Spec {
        table: "ClassicGlobal",
        kind: Kind::Consent,
        packaged: Some(false),
        scope: Some("DesktopApps"),
        named_values: true,
    },
    Spec {
        table: "App",
        kind: Kind::Consent,
        packaged: Some(true),
        scope: Some("App"),
        named_values: true,
    },
    // Tables seen empty: their values are kept as numbers, with no scope.
    Spec {
        table: "UserGlobalWithConsentID",
        kind: Kind::Consent,
        packaged: None,
        scope: None,
        named_values: false,
    },
    Spec {
        table: "ClassicGlobalWithConsentID",
        kind: Kind::Consent,
        packaged: Some(false),
        scope: None,
        named_values: false,
    },
    Spec {
        table: "AppWithConsentID",
        kind: Kind::Consent,
        packaged: Some(true),
        scope: None,
        named_values: false,
    },
    Spec {
        table: "ShowGlobalPrompts",
        kind: Kind::Consent,
        packaged: None,
        scope: None,
        named_values: false,
    },
];

/// The database columns a record interprets; any other column with a value goes to
/// `OtherColumns`.
const INTERPRETED_COLUMNS: &[&str] = &[
    "ID",
    "LastUsedTimeStart",
    "LastUsedTimeStop",
    "AccessBlocked",
    "Capability",
    "FileID",
    "ProgramID",
    "BinaryFullPath",
    "UserSid",
    "AppName",
    "ServiceName",
    "AccessGUID",
    "Label",
    "Context",
    "PackageFamilyName",
    "LastObservedTime",
    "ShownTime",
    "BinaryName",
    "User",
    "PackageFamily",
    "ConsentID",
    "Value",
];

/// A consent setting's name, for the tables whose values were checked against the registry.
fn setting_name(value: i64) -> Option<&'static str> {
    match value {
        1 => Some("Allow"),
        2 => Some("Deny"),
        3 => Some("Prompt"),
        _ => None,
    }
}

/// The SHA-1 a file ID holds: Windows writes `0000` and the file's SHA-1 in hexadecimal, as in
/// Amcache.
fn file_sha1(file_id: &str) -> Option<String> {
    let digest = file_id.strip_prefix("0000")?;
    (digest.len() == 40 && digest.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| digest.to_ascii_lowercase())
}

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
    /// Not an SQLite database, or one without the Capability Access Manager's tables.
    NotCam(String),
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

/// The lookup tables: each row's text by its ID.
#[derive(Default)]
struct Lookups {
    tables: HashMap<&'static str, HashMap<i64, String>>,
    reused: HashSet<(&'static str, i64)>,
}

impl Lookups {
    fn read(db: &Database<'_>, problems: &mut Vec<String>) -> Self {
        let mut lookups = Self::default();
        for (_, name) in REFERENCES {
            let Some(table) = db.table(name) else {
                continue;
            };
            let columns = Columns::new(table);
            let mut map = HashMap::new();
            let mut rows = match db.rows(&table.name) {
                Ok(rows) => rows,
                Err(e) => {
                    problems.push(format!("{}: {e}", table.name));
                    continue;
                }
            };
            for row in &mut rows {
                let Some(id) = columns.get(&row.values, "ID").as_integer() else {
                    continue;
                };
                match columns.get(&row.values, "StringValue") {
                    Value::Text(text) => {
                        map.insert(id, text.clone());
                    }
                    Value::Null => {}
                    other => {
                        map.insert(id, sq::cell(&sq::typed(other)));
                    }
                }
            }
            problems.extend(
                rows.problems()
                    .iter()
                    .map(|problem| format!("{}: {problem}", table.name)),
            );
            lookups.tables.insert(name, map);
        }
        lookups
    }

    /// The text a reference column stands for: nothing for 0 or NULL (none). A column holding
    /// text holds the value itself (the consent tables).
    fn resolve(
        &self,
        column: &str,
        value: &Value,
        state: RowState,
        problems: &mut Vec<String>,
    ) -> Option<String> {
        match value {
            Value::Null | Value::Integer(0) => None,
            Value::Text(text) if text.is_empty() => None,
            Value::Text(text) => Some(text.clone()),
            Value::Integer(id) => {
                let lookup = REFERENCES
                    .iter()
                    .find(|(name, _)| name.eq_ignore_ascii_case(column))
                    .map_or("lookup", |(_, lookup)| *lookup);
                if state != RowState::Live && self.reused.contains(&(lookup, *id)) {
                    problems.push(format!("{column} {id} has conflicting values in {lookup}"));
                    return None;
                }
                match self.tables.get(lookup) {
                    Some(map) => {
                        let text = map.get(id).cloned();
                        if text.is_none() {
                            problems.push(format!("{column} {id} is not in {lookup}"));
                        }
                        text
                    }
                    None => {
                        problems.push(format!("{column} {id}: the database has no {lookup} table"));
                        None
                    }
                }
            }
            other => {
                let stored = sq::cell(&sq::typed(other));
                problems.push(format!("{column}: {stored} is not an ID; kept as stored"));
                Some(stored)
            }
        }
    }
}

/// Counts for the summary.
#[derive(Default)]
struct Stats {
    databases: usize,
    with_wal: usize,
    not_cam: usize,
    unreadable: usize,
    by_kind: BTreeMap<&'static str, usize>,
    deleted: usize,
    uncommitted: usize,
    invalid_wal: usize,
    capabilities: BTreeMap<String, usize>,
    apps: BTreeSet<String>,
    users: BTreeSet<String>,
    blocked: usize,
    first: Option<String>,
    last: Option<String>,
    untimed_usage: usize,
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
            RowState::Live => *self.by_kind.entry(record.kind.label()).or_default() += 1,
            RowState::Deleted => self.deleted += 1,
            RowState::Uncommitted => self.uncommitted += 1,
            RowState::InvalidWal => self.invalid_wal += 1,
        }
        if !get("Problems").is_null() {
            self.with_problems += 1;
        }
        // Do not extend the ranges or other counts with speculative rows.
        if record.state.uncertain() || record.kind != Kind::Usage {
            return;
        }
        let capability = match get("Capability") {
            Json::String(name) => name.clone(),
            _ => "(none)".to_string(),
        };
        *self.capabilities.entry(capability).or_default() += 1;
        for key in ["PackageFamilyName", "BinaryPath"] {
            if let Json::String(app) = get(key) {
                self.apps.insert(app.to_ascii_lowercase());
            }
        }
        if let Json::String(sid) = get("UserSID") {
            self.users.insert(sid.to_ascii_uppercase());
        }
        if get("AccessBlocked").as_i64() == Some(1) {
            self.blocked += 1;
        }
        let mut timed = false;
        for key in ["StartTime", "StopTime"] {
            if let Json::String(time) = get(key) {
                timed = true;
                // RFC 3339 UTC: text order is time order within one fraction width, so compare
                // the times themselves.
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
        }
        if !timed {
            self.untimed_usage += 1;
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
    let opened = files.open().map_err(Skip::NotCam)?;
    let db = &opened.db;
    let mut parsed = Parsed {
        problems: opened.problems.clone(),
        wal_applied: opened.wal_applied,
    };
    let present: Vec<&Spec> = SPECS
        .iter()
        .filter(|spec| {
            let Some(table) = db.table(spec.table) else {
                return false;
            };
            if spec.matches(&Columns::new(table)) {
                return true;
            }
            parsed
                .problems
                .push(format!("{} has no matching Windows columns", spec.table));
            false
        })
        .collect();
    if present.is_empty() {
        let mut why = "no usage history or consent tables".to_string();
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
        return Err(Skip::NotCam(why));
    }
    let usage_database = present.iter().any(|spec| spec.kind != Kind::Consent);
    if usage_database {
        for name in ["NonPackagedUsageHistory", "PackagedUsageHistory"] {
            if db.table(name).is_none() {
                parsed.problems.push(format!("no {name} table"));
            }
        }
    }
    let mut lookups = Lookups::read(db, &mut parsed.problems);
    let recovered = db.recover();
    parsed.problems.extend(
        recovered
            .problems
            .iter()
            .map(|problem| format!("recovery: {problem}")),
    );
    let owners = sq::page_owners(db);
    let recovered: Vec<RecoveredRecord> = recovered
        .records
        .iter()
        .chain(&recovered.older_versions)
        .map(|record| sq::assign_by_page(record, &owners))
        .collect();
    for record in &recovered {
        if let Some(name) = record.table.as_deref()
            && let Some((&lookup, current)) = lookups
                .tables
                .iter()
                .find(|(table, _)| table.eq_ignore_ascii_case(name))
            && let Some(id) =
                sq::conflicting_lookup_id(db, &owners, record, "ID", &["StringValue"], current)
        {
            lookups.reused.insert((lookup, id));
        }
    }
    let write = |records: &mut Option<Records>, stats: &mut Stats, record: Record| {
        stats.record(&record);
        match records {
            Some(records) => records.write(&record).map_err(Skip::Output),
            None => Ok(()),
        }
    };

    let mut fragments = 0usize;
    for spec in present {
        let Some(table) = db.table(spec.table) else {
            continue;
        };
        let columns = Columns::new(table);
        // --- live rows ---
        let mut live = Live::default();
        match db.rows(&table.name) {
            Ok(mut rows) => {
                for row in &mut rows {
                    live.copies.insert(sq::fingerprint(&row.values));
                    if let Some(key) = row_key(spec, &columns, Some(row.rowid), &row.values) {
                        live.keys.insert(key);
                    }
                    let record = build(
                        source,
                        spec,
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
        let found = recovered
            .iter()
            .filter(|record| record.table.as_deref() == Some(table.name.as_str()));
        for (found, values) in recovered_rows(spec, &columns, found, &live) {
            let lost = sq::lost_columns(&columns, found);
            let record = build(
                source,
                spec,
                &columns,
                &values,
                found.rowid,
                &lookups,
                Some((found, &lost)),
            );
            // A record whose header was rebuilt from the table's shape, with a value the
            // table cannot hold (a reference to no string, a time that is no time): bytes
            // of other records read at the wrong place, not a row.
            if found.evidence == Evidence::Shape && record.has_problems() {
                fragments += 1;
                continue;
            }
            write(records, stats, record)?;
        }
    }
    if fragments > 0 {
        parsed.problems.push(format!(
            "recovery: left out {fragments} carved {} with values the table cannot hold \
             (record header rebuilt)",
            if fragments == 1 { "record" } else { "records" },
        ));
    }
    Ok(parsed)
}

/// What the live rows of a table are known by.
#[derive(Default)]
struct Live {
    /// Their values
    copies: HashSet<[u8; 32]>,
    /// Their keys (`row_key`)
    keys: HashSet<String>,
}

/// The columns that hold a time or a setting, which a row can change while it stays the same
/// row.
const CHANGING_COLUMNS: &[&str] = &[
    "LastUsedTimeStart",
    "LastUsedTimeStop",
    "ShownTime",
    "LastObservedTime",
    "Value",
];

/// What makes a row the same row when its times or setting change: a history row's ID with the
/// rest of its values (a deleted row's ID can be given to a new row), a setting's capability,
/// user, package and consent ID (the table's primary key, compared without case as the table
/// does). Nothing for a recovered history row whose ID was lost.
fn row_key(spec: &Spec, columns: &Columns, rowid: Option<i64>, values: &[Value]) -> Option<String> {
    let consent = spec.kind == Kind::Consent;
    let id = if consent { None } else { Some(rowid?) };
    let rest: Vec<Json> = columns
        .names
        .iter()
        .zip(values)
        .filter(|(name, _)| {
            !name.eq_ignore_ascii_case("ID")
                && !CHANGING_COLUMNS
                    .iter()
                    .any(|changing| name.eq_ignore_ascii_case(changing))
        })
        .map(|(_, value)| match value {
            Value::Text(text) => json!(text.to_lowercase()),
            value => sq::typed(value),
        })
        .collect();
    Some(json!([id, rest]).to_string())
}

/// The recovered rows to report, each once per recovery state with the most complete copy
/// kept: not a copy of a live row, and not an earlier version of one (the same row with
/// other times or another setting: an earlier value, not a deleted row). A row whose ID a live
/// row now has, with other values, is kept: SQLite gives the largest ID to a new row after the
/// rows above it are deleted.
fn recovered_rows<'r>(
    spec: &Spec,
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
        if live.copies.contains(&print)
            || row_key(spec, columns, record.rowid, &values)
                .is_some_and(|key| live.keys.contains(&key))
        {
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
    kind: Kind,
    state: RowState,
    columns: Vec<(String, Json)>,
}

impl Record {
    fn push(&mut self, name: &str, value: Json) {
        self.columns.push((name.to_string(), value));
    }

    fn has_problems(&self) -> bool {
        self.columns
            .iter()
            .any(|(name, value)| name == "Problems" && !value.is_null())
    }

    fn cells(&self) -> Vec<String> {
        self.columns
            .iter()
            .map(|(_, value)| sq::cell(value))
            .collect()
    }
}

fn some(text: Option<String>) -> Json {
    text.map_or(Json::Null, Json::String)
}

/// The record of one row (live, or recovered when `recovered` is given).
fn build(
    source: &Source,
    spec: &Spec,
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
        kind: spec.kind,
        state,
        columns: Vec::with_capacity(CSV_HEADER.len()),
    };
    let resolve = |name: &str, problems: &mut Vec<String>| {
        if columns.has(name) {
            lookups.resolve(name, get(name), state, problems)
        } else {
            None
        }
    };
    let capability = resolve("Capability", &mut problems);
    let package = if columns.has("PackageFamily") {
        sq::text(get("PackageFamily"))
            .as_str()
            .map(str::to_string)
            .or_else(|| match get("PackageFamily") {
                Value::Null => None,
                other => Some(sq::cell(&sq::typed(other))),
            })
    } else {
        resolve("PackageFamilyName", &mut problems)
    };
    let binary_path = resolve("BinaryFullPath", &mut problems);
    let binary_name = resolve("BinaryName", &mut problems);
    let app_name = resolve("AppName", &mut problems);
    let service = resolve("ServiceName", &mut problems);
    let sid = if columns.has("User") {
        match get("User") {
            Value::Text(text) if !text.is_empty() => Some(text.clone()),
            Value::Null | Value::Text(_) => None,
            other => Some(sq::cell(&sq::typed(other))),
        }
    } else {
        resolve("UserSid", &mut problems)
    };
    let file_id = resolve("FileID", &mut problems);
    let program_id = resolve("ProgramID", &mut problems);
    let access_guid = resolve("AccessGUID", &mut problems);

    let start = sq::filetime("LastUsedTimeStart", get("LastUsedTimeStart"), &mut problems);
    let stop = sq::filetime("LastUsedTimeStop", get("LastUsedTimeStop"), &mut problems);
    let duration = match (
        get("LastUsedTimeStart").as_integer(),
        get("LastUsedTimeStop").as_integer(),
    ) {
        (Some(from), Some(to)) if !start.is_null() && !stop.is_null() => {
            if to >= from {
                // Subtract FILETIME ticks before converting to seconds.
                json!((to - from) as f64 / 10_000_000.0)
            } else {
                problems.push("LastUsedTimeStop is before LastUsedTimeStart".into());
                Json::Null
            }
        }
        _ => Json::Null,
    };
    let user = sid
        .as_deref()
        .and_then(crate::security_descriptor::well_known_name);

    record.push("SourceFile", json!(source.shown));
    record.push("RecordType", json!(spec.kind.label()));
    record.push("Table", json!(spec.table));
    record.push("Status", json!(state.label()));
    record.push("StartTime", start);
    record.push("StopTime", stop);
    record.push("DurationSeconds", duration);
    record.push(
        "ShownTime",
        sq::filetime("ShownTime", get("ShownTime"), &mut problems),
    );
    record.push(
        "LastObservedTime",
        sq::filetime("LastObservedTime", get("LastObservedTime"), &mut problems),
    );
    record.push("Capability", some(capability));
    record.push(
        "AppType",
        match spec.packaged {
            Some(true) => json!("Packaged"),
            Some(false) => json!("NonPackaged"),
            None => Json::Null,
        },
    );
    record.push("PackageFamilyName", some(package));
    record.push("BinaryPath", some(binary_path));
    record.push("BinaryName", some(binary_name));
    record.push("AppName", some(app_name));
    record.push("ServiceName", some(service));
    record.push("UserSID", some(sid));
    record.push("User", user.map_or(Json::Null, |name| json!(name)));
    record.push(
        "UserSource",
        user.map_or(Json::Null, |_| json!("WellKnownSID")),
    );
    if let Some(blocked) = get("AccessBlocked").as_integer()
        && !matches!(blocked, 0 | 1)
    {
        problems.push(format!("AccessBlocked: {blocked} is not 0 or 1"));
    }
    record.push(
        "AccessBlocked",
        if columns.has("AccessBlocked") {
            sq::typed(get("AccessBlocked"))
        } else {
            Json::Null
        },
    );
    record.push("Scope", spec.scope.map_or(Json::Null, |scope| json!(scope)));
    let setting = (spec.kind == Kind::Consent).then(|| get("Value"));
    record.push(
        "Setting",
        setting
            .filter(|_| spec.named_values)
            .and_then(Value::as_integer)
            .and_then(setting_name)
            .map_or(Json::Null, |name| json!(name)),
    );
    record.push("SettingValue", setting.map_or(Json::Null, sq::typed));
    record.push("ConsentID", sq::text(get("ConsentID")));
    let sha1 = file_id.as_deref().and_then(file_sha1);
    record.push("FileID", some(file_id));
    record.push("SHA1", some(sha1));
    record.push("ProgramID", some(program_id));
    record.push("AccessGUID", some(access_guid));
    record.push("Label", sq::typed(get("Label")));
    record.push("Context", sq::typed(get("Context")));
    record.push(
        "RowID",
        if spec.kind == Kind::Consent {
            Json::Null
        } else {
            rowid.map_or(Json::Null, |id| json!(id))
        },
    );
    record.push(
        "OtherColumns",
        sq::other_columns(columns, values, INTERPRETED_COLUMNS),
    );
    for (name, value) in sq::recovery_columns(spec.table, recovered) {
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
    fn new(out: Box<dyn Write>, output_type: CapabilityAccessOutputType) -> io::Result<Self> {
        Ok(match output_type {
            CapabilityAccessOutputType::Csv => {
                let mut csv = csv::Writer::from_writer(out);
                csv.write_record(crate::output_schema::headers(CSV_HEADER.iter().copied())?)?;
                Records::Csv(Box::new(csv))
            }
            CapabilityAccessOutputType::Json => Records::Json(out, true),
            CapabilityAccessOutputType::Jsonl => Records::Json(out, false),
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
pub fn run(opts: &CapabilityAccessOptions) -> i32 {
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
                        "No Capability Access Manager databases (CapabilityAccessManager.db, \
                         CapabilityConsentStorage.db) were found in {}",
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
            "Capability Access Manager databases: ",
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
            Err(Skip::NotCam(why)) => {
                stats.not_cam += 1;
                report(
                    bar.as_ref(),
                    &mut printed,
                    &format!(
                        "Not read as a Capability Access Manager database: {}: {why}",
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
        let total = stats.by_kind.values().sum::<usize>()
            + stats.deleted
            + stats.uncommitted
            + stats.invalid_wal;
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
    if stats.not_cam > 0 {
        p_label(
            no_color,
            "Not Capability Access Manager databases: ",
            &fmt_num(stats.not_cam),
        );
    }
    if stats.unreadable > 0 {
        p_label(no_color, "Could not read: ", &fmt_num(stats.unreadable));
    }
    let count = |kind: Kind| stats.by_kind.get(kind.label()).copied().unwrap_or(0);
    p_label(
        no_color,
        "Capability uses (usage history): ",
        &fmt_num(count(Kind::Usage)),
    );
    if !stats.capabilities.is_empty() {
        p_label(
            no_color,
            "Capabilities used: ",
            &stats
                .capabilities
                .iter()
                .map(|(name, n)| format!("{name} {}", fmt_num(*n)))
                .collect::<Vec<_>>()
                .join(", "),
        );
    }
    if !stats.apps.is_empty() {
        p_label(no_color, "Apps and programs: ", &fmt_num(stats.apps.len()));
    }
    if !stats.users.is_empty() {
        p_label(no_color, "User SIDs: ", &fmt_num(stats.users.len()));
    }
    if stats.blocked > 0 {
        p_label(
            no_color,
            "Uses with AccessBlocked set: ",
            &fmt_num(stats.blocked),
        );
    }
    if let (Some(first), Some(last)) = (&stats.first, &stats.last) {
        p_label(no_color, "Usage times: ", &format!("{first} to {last}"));
    }
    if stats.untimed_usage > 0 {
        p_label(
            no_color,
            "Uses without a time: ",
            &fmt_num(stats.untimed_usage),
        );
    }
    for (kind, label) in [
        (Kind::Prompt, "Global prompt rows: "),
        (Kind::Identity, "Identity rows: "),
        (Kind::Consent, "Consent settings: "),
    ] {
        if count(kind) > 0 {
            p_label(no_color, label, &fmt_num(count(kind)));
        }
    }
    if stats.deleted > 0 {
        p_label(
            no_color,
            "Deleted rows recovered: ",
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
    fn both_databases_are_found_by_name() {
        assert!(is_database_name("CapabilityAccessManager.db"));
        assert!(is_database_name("capabilityaccessmanager.DB"));
        assert!(is_database_name("CapabilityConsentStorage.db"));
        assert!(!is_database_name("CapabilityAccessManager.db-wal"));
        assert!(!is_database_name("EventTranscript.db"));
    }

    #[test]
    fn file_ids_hold_the_sha1() {
        assert_eq!(
            file_sha1("0000D908027157E7E52F13C784D1AC5905731FB42BAB").as_deref(),
            Some("d908027157e7e52f13c784d1ac5905731fb42bab")
        );
        for other in [
            "000613f3d64372a89910e87831d5cfdea0d700000904",
            "0000abc",
            "0000zz08027157e7e52f13c784d1ac5905731fb42bab",
            "",
        ] {
            assert_eq!(file_sha1(other), None, "{other}");
        }
    }

    #[test]
    fn only_checked_settings_are_named() {
        assert_eq!(setting_name(1), Some("Allow"));
        assert_eq!(setting_name(2), Some("Deny"));
        assert_eq!(setting_name(3), Some("Prompt"));
        assert_eq!(setting_name(0), None);
        assert_eq!(setting_name(4), None);
    }

    #[test]
    fn references_resolve_through_their_lookup_table() {
        let mut lookups = Lookups::default();
        lookups.tables.insert(
            "Capabilities",
            HashMap::from([(1, "microphone".to_string())]),
        );
        let mut problems = Vec::new();
        assert_eq!(
            lookups.resolve(
                "Capability",
                &Value::Integer(1),
                RowState::Live,
                &mut problems
            ),
            Some("microphone".into())
        );
        assert_eq!(
            lookups.resolve(
                "Capability",
                &Value::Integer(0),
                RowState::Live,
                &mut problems
            ),
            None
        );
        assert_eq!(
            lookups.resolve(
                "Capability",
                &Value::Text("webcam".into()),
                RowState::Live,
                &mut problems
            ),
            Some("webcam".into())
        );
        assert!(problems.is_empty());
        assert_eq!(
            lookups.resolve(
                "Capability",
                &Value::Integer(9),
                RowState::Live,
                &mut problems
            ),
            None
        );
        assert_eq!(
            lookups.resolve("UserSid", &Value::Integer(2), RowState::Live, &mut problems),
            None
        );
        assert_eq!(
            lookups.resolve(
                "Capability",
                &Value::Real(1.5),
                RowState::Live,
                &mut problems
            ),
            Some("1.5".into())
        );
        assert_eq!(problems.len(), 3, "{problems:?}");
        assert!(problems[0].contains("Capability 9 is not in Capabilities"));
        assert!(problems[1].contains("no Users table"));
    }

    #[test]
    fn the_header_has_the_record_columns_and_no_collisions() {
        let labels = crate::output_schema::headers(CSV_HEADER.iter().copied()).unwrap();
        assert_eq!(labels, CSV_HEADER);
    }
}
