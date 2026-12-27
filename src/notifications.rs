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

//! `parse-sqlite notifications`: the Windows notification database, `wpndatabase.db`, kept per
//! user under `Users\<user>\AppData\Local\Microsoft\Windows\Notifications\` (Windows 10 1607 and
//! later).
//!
//! The database is read without SQLite by the same page-level reader as `parse-sqlite browser`,
//! with the committed frames of its `-wal` file, which on a running system often hold every change
//! since the last checkpoint. One record is written per row of `Notification` (the toast, tile,
//! badge and raw notifications Windows keeps), joined with its `NotificationHandler` row (the
//! application) and its `NotificationData` values; one per row of `NotificationHandler` (every
//! application registered with the notification platform, which outlives its notifications); one
//! per row of `WNSPushChannel` (cloud push channels an application opened) and of
//! `TimedNotification`. Deleted rows still in free space, on the freelist or in older page
//! versions of the log are recovered and marked; earlier versions of rows that are still live are
//! left out.
//!
//! Tables and columns are found by name, so the Windows 10 and Windows 11 schemas are both read;
//! columns that are not interpreted keep their typed values in `OtherColumns`. A notification's
//! arrival and expiry times and its boot time are FILETIMEs (UTC); a handler's times are SQLite
//! `CURRENT_TIMESTAMP` text (UTC). The text, launch argument, images and actions of a toast or
//! tile come from its XML payload, which is also kept as stored. A notification in the database
//! shows that Windows received it, not that the user saw it or acted on it.

use crate::cli::{NotificationsOptions, NotificationsOutputType};
use crate::color::JunteiColor;
use crate::progress;
use crate::srum::Ordered;
use crate::util::{self, error_msg, fmt_num, p, p_label};
use browser_sqlite::{Database, Evidence, PageState, RecoveredRecord, Table, Value};
use chrono::{DateTime, NaiveDateTime, SecondsFormat};
use indicatif::ProgressBar;
use quick_xml::XmlVersion;
use quick_xml::events::{BytesStart, Event as Xml};
use serde_json::{Map, Value as Json, json};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

/// The file name `-d` looks for (case ignored).
const DATABASE_NAME: &str = "wpndatabase.db";
/// A database or log larger than this is not read: both are read into memory, and a real
/// `wpndatabase.db` is a few megabytes (Windows keeps at most a few dozen notifications per
/// application).
const MAX_FILE_SIZE: u64 = 1024 * 1024 * 1024;
/// Messages printed for the whole run; the rest are only counted.
const MAX_PRINTED_MESSAGES: usize = 10;
/// The folders between a user's profile folder and the database.
const PROFILE_LAYOUT: [&str; 5] = ["AppData", "Local", "Microsoft", "Windows", "Notifications"];
/// A payload larger than this is kept but its XML is not read (Windows limits a toast's payload
/// to a few kilobytes).
const MAX_XML_BYTES: usize = 1024 * 1024;
/// The deepest element nesting and the most elements read from one payload.
const MAX_XML_DEPTH: usize = 64;
const MAX_XML_ELEMENTS: usize = 10_000;
/// The most images, actions and texts kept from one payload.
const MAX_ITEMS: usize = 256;

/// Whether a file name is the one `-d` looks for.
pub fn is_database_name(name: &str) -> bool {
    name.eq_ignore_ascii_case(DATABASE_NAME)
}

/// The columns of a record, in order. JSON has the same keys, with `ImageSources`, `Actions` and
/// `LostColumns` as arrays and `NotificationData`, `HandlerSettings`, `HandlerAssets`,
/// `TransientTable` and `OtherColumns` as objects (`TransientTable` as an array of them).
const CSV_HEADER: &[&str] = &[
    "SourceFile",
    "User",
    "UserSource",
    "RecordType",
    "Status",
    "ArrivalTime",
    "ExpiryTime",
    "NotificationType",
    "AppID",
    "HandlerType",
    "Title",
    "Body",
    "Attribution",
    "Launch",
    "ActivationType",
    "Scenario",
    "Template",
    "ImageSources",
    "Actions",
    "BadgeValue",
    "DisplayTimestamp",
    "Tag",
    "Group",
    "NotificationData",
    "ExpiresOnReboot",
    "BootTime",
    "HandlerCreatedTime",
    "HandlerModifiedTime",
    "NotificationCount",
    "HandlerSettings",
    "HandlerAssets",
    "WNSID",
    "ParentID",
    "ChannelID",
    "ChannelURI",
    "ChannelCreatedTime",
    "ChannelExpiryTime",
    "URL",
    "NotificationID",
    "Order",
    "HandlerID",
    "ActivityID",
    "PayloadType",
    "DataVersion",
    "TransientTable",
    "Payload",
    "OtherColumns",
    "Confidence",
    "RecoveredFrom",
    "LostColumns",
    "Problems",
];

// --- inputs -------------------------------------------------------------------------------------

/// One database to read, and what its path says about it.
struct Source {
    path: PathBuf,
    /// `SourceFile`: the path below the input directory with `/` between its names, or the name
    /// of a file given with `-f`. Never an absolute path.
    shown: String,
    user: Option<String>,
    /// What `user` was read from.
    user_source: Option<&'static str>,
}

impl Source {
    fn under(root: &Path, path: PathBuf) -> Self {
        let relative = crate::powershell_history::parts(path.strip_prefix(root).unwrap_or(&path));
        let shown = relative.join("/");
        Self::new(path, shown, &relative)
    }

    fn given(path: PathBuf) -> Self {
        let parts = crate::powershell_history::parts(&path);
        let shown = parts.last().cloned().unwrap_or_default();
        Self::new(path, shown, &[])
    }

    /// The user from the path below the input directory, else from where the database is (its
    /// absolute path), read only from the folders Windows keeps it in, so that none of the
    /// analyst's own folders is taken for a user.
    fn new(path: PathBuf, shown: String, relative: &[String]) -> Self {
        let absolute = crate::powershell_history::parts(
            &std::path::absolute(&path).unwrap_or_else(|_| path.clone()),
        );
        let user = profile_user(relative)
            .or_else(|| {
                crate::browser::path_user(&relative.iter().collect::<PathBuf>())
                    .filter(|user| !user.is_empty())
            })
            .or_else(|| profile_user(&absolute));
        Self {
            path,
            shown,
            user_source: user.as_ref().map(|_| "ProfilePath"),
            user,
        }
    }
}

/// The profile folder above `AppData\Local\Microsoft\Windows\Notifications\<file>`.
fn profile_user(parts: &[String]) -> Option<String> {
    let folders = parts.split_last()?.1;
    let at = folders.len().checked_sub(PROFILE_LAYOUT.len() + 1)?;
    folders[at + 1..]
        .iter()
        .zip(PROFILE_LAYOUT)
        .all(|(folder, expected)| folder.eq_ignore_ascii_case(expected))
        .then(|| folders[at].clone())
}

/// The databases under `dir`, in path order.
fn find_databases(dir: &Path) -> Vec<Source> {
    util::find_files(dir, is_database_name)
        .into_iter()
        .map(|path| Source::under(dir, path))
        .collect()
}

// --- reading ------------------------------------------------------------------------------------

/// Why a file produced no records.
enum Skip {
    /// Not an SQLite database, or one without the notification tables.
    NotNotifications(String),
    Unreadable(String),
    /// The output could not be written: nothing more can be saved.
    Output(io::Error),
}

/// A file's bytes, refused past [`MAX_FILE_SIZE`] (also when it grows while being read).
fn read_bounded(path: &Path) -> io::Result<Vec<u8>> {
    let file = File::open(path)?;
    let mut bytes = Vec::new();
    file.take(MAX_FILE_SIZE + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_FILE_SIZE {
        return Err(io::Error::other(format!(
            "larger than the limit of {}",
            util::size_display(MAX_FILE_SIZE)
        )));
    }
    Ok(bytes)
}

/// A table's columns by name (case ignored, as SQL compares names).
struct Columns {
    names: Vec<String>,
    rowid_alias: Option<String>,
    /// Declared types, upper case.
    types: Vec<String>,
    by_name: HashMap<String, usize>,
}

static NULL: Value = Value::Null;

impl Columns {
    fn new(table: &Table) -> Self {
        let names: Vec<String> = table.columns.iter().map(|c| c.name.clone()).collect();
        let types = table
            .columns
            .iter()
            .map(|c| c.declared_type.to_ascii_uppercase())
            .collect();
        let by_name = names
            .iter()
            .enumerate()
            .map(|(index, name)| (name.to_ascii_lowercase(), index))
            .collect();
        Self {
            names,
            rowid_alias: table
                .columns
                .iter()
                .find(|c| c.rowid_alias)
                .map(|c| c.name.clone()),
            types,
            by_name,
        }
    }

    fn has(&self, name: &str) -> bool {
        self.by_name.contains_key(&name.to_ascii_lowercase())
    }

    /// Live rows already contain the primary key. For a recovered cell use its
    /// rowid only if the schema actually aliases that column to the rowid.
    fn key(&self, values: &[Value], name: &str, recovered: Option<&RecoveredRecord>) -> Json {
        if let Some(record) = recovered
            && self
                .rowid_alias
                .as_deref()
                .is_some_and(|alias| alias.eq_ignore_ascii_case(name))
        {
            return json!(record.rowid);
        }
        typed(self.get(values, name))
    }

    /// The value of column `name`, NULL when the table has no such column.
    fn get<'v>(&self, values: &'v [Value], name: &str) -> &'v Value {
        self.by_name
            .get(&name.to_ascii_lowercase())
            .and_then(|&index| values.get(index))
            .unwrap_or(&NULL)
    }

    /// The columns not in `interpreted` that hold a value, typed (a 16-byte value of a column
    /// declared `GUID` as a GUID).
    fn others(&self, values: &[Value], interpreted: &[&str]) -> Json {
        let mut other = Map::new();
        for ((name, kind), value) in self.names.iter().zip(&self.types).zip(values) {
            if interpreted
                .iter()
                .any(|known| known.eq_ignore_ascii_case(name))
            {
                continue;
            }
            match value {
                Value::Null => continue,
                Value::Text(text) if text.is_empty() => continue,
                Value::Blob(bytes) if bytes.is_empty() => continue,
                Value::Blob(bytes) if bytes.len() == 16 && kind == "GUID" => {
                    let bytes: &[u8; 16] = bytes[..].try_into().expect("16 bytes");
                    other.insert(name.clone(), json!(crate::srum::guid(bytes)));
                }
                _ => {
                    other.insert(name.clone(), typed(value));
                }
            }
        }
        if other.is_empty() {
            Json::Null
        } else {
            Json::Object(other)
        }
    }
}

/// The tables whose rows are records.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Kind {
    Notification,
    Handler,
    PushChannel,
    Timed,
}

impl Kind {
    const ALL: [Kind; 4] = [
        Kind::Notification,
        Kind::Handler,
        Kind::PushChannel,
        Kind::Timed,
    ];

    fn table(self) -> &'static str {
        match self {
            Kind::Notification => "Notification",
            Kind::Handler => "NotificationHandler",
            Kind::PushChannel => "WNSPushChannel",
            Kind::Timed => "TimedNotification",
        }
    }

    /// `RecordType`.
    fn label(self) -> &'static str {
        match self {
            Kind::Notification => "Notification",
            Kind::Handler => "Handler",
            Kind::PushChannel => "PushChannel",
            Kind::Timed => "TimedNotification",
        }
    }

    /// The database columns its records interpret; any other column with a value goes to
    /// `OtherColumns`.
    fn interpreted(self) -> &'static [&'static str] {
        match self {
            Kind::Notification => &[
                "Order",
                "Id",
                "HandlerId",
                "ActivityId",
                "Type",
                "Payload",
                "Tag",
                "Group",
                "ExpiryTime",
                "ArrivalTime",
                "DataVersion",
                "PayloadType",
                "BootId",
                "ExpiresOnReboot",
            ],
            Kind::Handler => &[
                "RecordId",
                "PrimaryId",
                "WNSId",
                "HandlerType",
                "CreatedTime",
                "ModifiedTime",
                "ParentId",
            ],
            Kind::PushChannel => &["ChannelId", "HandlerId", "Uri", "ExpiryTime", "CreatedTime"],
            Kind::Timed => &["HandlerId", "Url"],
        }
    }

    /// The record's own time columns (a notification's handler times are context): a record
    /// with none of them set has no time. A timed notification's row records none.
    fn times(self) -> &'static [&'static str] {
        match self {
            Kind::Notification => &["ArrivalTime", "ExpiryTime"],
            Kind::Handler => &["HandlerCreatedTime", "HandlerModifiedTime"],
            Kind::PushChannel => &["ChannelCreatedTime", "ChannelExpiryTime"],
            Kind::Timed => &[],
        }
    }

    /// The columns every known schema has; a table without one of them is reported.
    fn core(self) -> &'static [&'static str] {
        match self {
            Kind::Notification => &["Id", "HandlerId", "Type", "Payload", "ArrivalTime"],
            Kind::Handler => &["RecordId", "PrimaryId"],
            Kind::PushChannel => &["ChannelId", "HandlerId"],
            Kind::Timed => &["HandlerId"],
        }
    }
}

/// A transaction may never have committed. A frame with an invalid checksum or old salts is
/// weaker evidence still. Neither establishes a deletion.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum RowState {
    Live,
    Deleted,
    Uncommitted,
    InvalidWal,
}

impl RowState {
    fn recovered(record: &RecoveredRecord) -> Self {
        match record.page_state {
            PageState::Uncommitted { .. } => Self::Uncommitted,
            PageState::Invalid { .. } => Self::InvalidWal,
            _ => Self::Deleted,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Live => "Live",
            Self::Deleted => "Deleted",
            Self::Uncommitted => "Uncommitted",
            Self::InvalidWal => "InvalidWAL",
        }
    }

    fn uncertain(self) -> bool {
        matches!(self, Self::Uncommitted | Self::InvalidWal)
    }
}

/// Where a recovered row was found.
struct Recovery<'r> {
    record: &'r RecoveredRecord,
    lost: Vec<String>,
}

/// A handler as notification and channel records show it.
#[derive(Clone)]
struct Handler {
    app: Json,
    kind: Json,
    created: Json,
    modified: Json,
    /// From a recovered (deleted) row.
    deleted: bool,
    /// Different apps have owned this number in committed database states.
    ambiguous: bool,
}

/// What a database's other tables add to the records.
#[derive(Default)]
struct Joins {
    /// Whether the database has a `NotificationHandler` table at all.
    has_handlers: bool,
    handlers: HashMap<i64, Handler>,
    /// `HandlerSettings` and `HandlerAssets` by handler.
    settings: HashMap<i64, Map<String, Json>>,
    assets: HashMap<i64, Map<String, Json>>,
    /// `NotificationData` by notification `Id`, and the values recovered for notifications
    /// without live ones (deleted notifications).
    data: HashMap<i64, Map<String, Json>>,
    deleted_data: HashMap<i64, Map<String, Json>>,
    /// `TransientTable` rows by notification `Id`.
    transient: HashMap<i64, Vec<Json>>,
    /// Live notifications per handler.
    counts: HashMap<i64, usize>,
}

/// What one database held.
#[derive(Default)]
struct Parsed {
    problems: Vec<String>,
    wal_applied: bool,
}

/// Counts for the summary.
#[derive(Default)]
struct Stats {
    databases: usize,
    with_wal: usize,
    not_notifications: usize,
    unreadable: usize,
    live: BTreeMap<&'static str, usize>,
    deleted: BTreeMap<&'static str, usize>,
    uncommitted: usize,
    invalid_wal: usize,
    types: BTreeMap<String, usize>,
    apps: BTreeSet<String>,
    first: Option<String>,
    last: Option<String>,
    users: BTreeSet<String>,
    versions: BTreeMap<u32, usize>,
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
            RowState::Live => *self.live.entry(record.kind.label()).or_default() += 1,
            RowState::Deleted => *self.deleted.entry(record.kind.label()).or_default() += 1,
            RowState::Uncommitted => self.uncommitted += 1,
            RowState::InvalidWal => self.invalid_wal += 1,
        }
        if !get("Problems").is_null() {
            self.with_problems += 1;
        }
        // Do not extend the time range or other counts with speculative rows.
        if record.state.uncertain() {
            return;
        }
        if record.kind.times().iter().all(|name| get(name).is_null()) {
            self.untimed += 1;
        }
        if record.kind != Kind::Notification || record.state != RowState::Live {
            return;
        }
        let kind = match get("NotificationType") {
            Json::String(kind) => kind.clone(),
            Json::Null => "(none)".to_string(),
            other => cell(other),
        };
        *self.types.entry(kind).or_default() += 1;
        if let Json::String(app) = get("AppID") {
            self.apps.insert(app.clone());
        }
        if let Json::String(arrival) = get("ArrivalTime") {
            // FILETIMEs are always UTC, but the fraction is optional. Comparing
            // the trailing Z would put a whole second after its fractions.
            let time = arrival.trim_end_matches('Z');
            if self
                .first
                .as_deref()
                .is_none_or(|first| time < first.trim_end_matches('Z'))
            {
                self.first = Some(arrival.clone());
            }
            if self
                .last
                .as_deref()
                .is_none_or(|last| time > last.trim_end_matches('Z'))
            {
                self.last = Some(arrival.clone());
            }
        }
    }
}

/// Reads one database and writes its records.
fn parse(
    source: &Source,
    records: &mut Option<Records>,
    stats: &mut Stats,
) -> Result<Parsed, Skip> {
    let data = read_bounded(&source.path).map_err(|e| Skip::Unreadable(e.to_string()))?;
    let mut parsed = Parsed::default();
    let wal_path = crate::browser::companion(&source.path, "-wal");
    let wal = match &wal_path {
        Some(path) => match read_bounded(path) {
            Ok(wal) => wal,
            Err(e) => {
                parsed.problems.push(format!(
                    "could not read its -wal file (read without it): {e}"
                ));
                Vec::new()
            }
        },
        None => Vec::new(),
    };
    let db =
        Database::open_with_wal(&data, &wal).map_err(|e| Skip::NotNotifications(e.to_string()))?;
    // A database in WAL mode keeps its newest changes in the -wal file until they are copied
    // into the file; without it they are missing.
    if wal_path.is_none() && (db.header.write_version == 2 || db.header.read_version == 2) {
        let shm = crate::browser::companion(&source.path, "-shm").is_some();
        parsed.problems.push(format!(
            "no -wal file beside it: the database is in WAL mode, so changes not yet copied into \
             the file are missing unless its -wal file is collected too{}",
            if shm {
                " (its -shm file is present)"
            } else {
                ""
            }
        ));
    }
    parsed.problems.extend(db.problems.iter().cloned());
    if let Some(summary) = &db.wal {
        parsed.wal_applied = summary.committed_frames > 0;
        if summary.valid_frames < summary.total_frames {
            parsed.problems.push(format!(
                "-wal file: {} of its {} frames follow the first frame whose checksum or salts \
                 fail (left from an earlier use of the log, or damaged) and were not applied",
                fmt_num(summary.total_frames - summary.valid_frames),
                fmt_num(summary.total_frames)
            ));
        }
        if summary.committed_frames < summary.valid_frames {
            parsed.problems.push(format!(
                "-wal file: {} frames after its last commit (a transaction that never committed) \
                 were not applied",
                fmt_num(summary.valid_frames - summary.committed_frames)
            ));
        }
    }
    if db.table(Kind::Notification.table()).is_none() && db.table(Kind::Handler.table()).is_none() {
        let mut why = "no Notification or NotificationHandler table".to_string();
        if db.tables.is_empty() {
            why.push_str(" (the database reads empty");
            if wal_path.is_none() {
                why.push_str("; its -wal file, which may hold every table, is missing");
            }
            why.push(')');
        }
        let notes = parsed.problems.join("; ");
        if !notes.is_empty() {
            why.push_str("; ");
            why.push_str(&notes);
        }
        return Err(Skip::NotNotifications(why));
    }
    // Many applications have a Notification table. Recognize either Windows
    // table independently so a missing table or an older schema is still usable.
    let notifications = db.table(Kind::Notification.table()).is_some_and(|table| {
        let columns = Columns::new(table);
        columns.has("Id")
            && columns.has("HandlerId")
            && ["Type", "Payload", "ArrivalTime"]
                .iter()
                .any(|name| columns.has(name))
    });
    let handlers = db.table(Kind::Handler.table()).is_some_and(|table| {
        let columns = Columns::new(table);
        columns.has("RecordId") && columns.has("PrimaryId")
    });
    if !notifications && !handlers {
        return Err(Skip::NotNotifications(
            "the table columns do not match a Windows notification database".into(),
        ));
    }
    *stats.versions.entry(db.header.user_version).or_default() += 1;
    for kind in [Kind::Notification, Kind::Handler] {
        if db.table(kind.table()).is_none() {
            parsed.problems.push(format!("no {} table", kind.table()));
        }
    }
    for kind in Kind::ALL {
        let Some(table) = db.table(kind.table()) else {
            continue;
        };
        let columns = Columns::new(table);
        let missing: Vec<&str> = kind
            .core()
            .iter()
            .copied()
            .filter(|name| !columns.has(name))
            .collect();
        if !missing.is_empty() {
            parsed.problems.push(format!(
                "{} has no {} column{}",
                table.name,
                missing.join(", "),
                if missing.len() > 1 { "s" } else { "" }
            ));
        }
    }
    let recovered = db.recover();
    parsed.problems.extend(
        recovered
            .problems
            .iter()
            .map(|problem| format!("recovery: {problem}")),
    );
    let mut joins = Joins {
        has_handlers: db.table(Kind::Handler.table()).is_some(),
        handlers: read_handlers(&db),
        settings: read_pairs(
            &db,
            "HandlerSettings",
            ("HandlerId", "SettingKey", "Value"),
            &mut parsed.problems,
        ),
        assets: read_pairs(
            &db,
            "HandlerAssets",
            ("HandlerId", "AssetKey", "AssetValue"),
            &mut parsed.problems,
        ),
        data: read_pairs(
            &db,
            "NotificationData",
            ("NotificationId", "Key", "Value"),
            &mut parsed.problems,
        ),
        transient: read_transient(&db, &mut parsed.problems),
        deleted_data: HashMap::new(),
        counts: HashMap::new(),
    };
    let write = |records: &mut Option<Records>, stats: &mut Stats, record: Record| {
        stats.record(&record);
        match records {
            Some(records) => records.write(&record).map_err(Skip::Output),
            None => Ok(()),
        }
    };

    // --- live rows ---
    let mut live: HashSet<(Kind, String)> = HashSet::new();
    for kind in Kind::ALL {
        let Some(table) = db.table(kind.table()) else {
            continue;
        };
        let columns = Columns::new(table);
        let mut rows = match db.rows(&table.name) {
            Ok(rows) => rows,
            Err(e) => {
                parsed.problems.push(format!("{}: {e}", table.name));
                continue;
            }
        };
        for row in &mut rows {
            if let Some(key) = row_key(kind, &columns, &row.values, Some(row.rowid)) {
                live.insert((kind, key));
            }
            if kind == Kind::Notification
                && let Some(handler) = columns.get(&row.values, "HandlerId").as_integer()
            {
                *joins.counts.entry(handler).or_default() += 1;
            }
            let record = build(source, kind, &columns, &row.values, &joins, None);
            write(records, stats, record)?;
        }
        parsed.problems.extend(
            rows.problems()
                .iter()
                .map(|problem| format!("{}: {problem}", table.name)),
        );
    }

    // --- recovered rows ---
    let found = |table: &Table| -> Vec<(&RecoveredRecord, Vec<Value>)> {
        recovered
            .records
            .iter()
            .chain(&recovered.older_versions)
            .filter(|record| record.table.as_deref() == Some(table.name.as_str()))
            .map(|record| (record, recovered_values(record)))
            .collect()
    };
    // Deleted handlers, for the deleted notifications of an application that is gone
    if let Some(table) = db.table(Kind::Handler.table()) {
        let columns = Columns::new(table);
        for (record, values) in found(table) {
            let Some(id) = columns.key(&values, "RecordId", Some(record)).as_i64() else {
                continue;
            };
            if RowState::recovered(record).uncertain() {
                continue;
            }
            if let Some(known) = joins.handlers.get_mut(&id) {
                if let Some(app) = columns.get(&values, "PrimaryId").as_text()
                    && !app.is_empty()
                    && !known
                        .app
                        .as_str()
                        .is_some_and(|s| s.eq_ignore_ascii_case(app))
                {
                    known.ambiguous = true;
                }
                continue;
            }
            if row_key(Kind::Handler, &columns, &values, record.rowid)
                .is_some_and(|key| live.contains(&(Kind::Handler, key)))
            {
                continue;
            }
            let mut handler = handler(&columns, &values, &mut Vec::new());
            handler.deleted = true;
            joins.handlers.insert(id, handler);
        }
    }
    // The values of deleted notifications, recovered too (Windows deletes them with the toast)
    if let Some(table) = db.table("NotificationData") {
        let columns = Columns::new(table);
        for (record, values) in found(table) {
            let Some(id) = columns.get(&values, "NotificationId").as_integer() else {
                continue;
            };
            let Value::Text(key) = columns.get(&values, "Key") else {
                continue;
            };
            if RowState::recovered(record).uncertain() || joins.data.contains_key(&id) {
                continue;
            }
            joins
                .deleted_data
                .entry(id)
                .or_default()
                .entry(key.clone())
                .or_insert_with(|| typed(columns.get(&values, "Value")));
        }
    }
    for kind in Kind::ALL {
        let Some(table) = db.table(kind.table()) else {
            continue;
        };
        let columns = Columns::new(table);
        for (record, values) in recovered_rows(kind, &columns, found(table), &live) {
            let lost = columns
                .names
                .iter()
                .zip(&record.values)
                .filter(|(_, value)| value.is_none())
                .map(|(name, _)| name.clone())
                .collect();
            let recovery = Recovery { record, lost };
            let record = build(source, kind, &columns, &values, &joins, Some(&recovery));
            write(records, stats, record)?;
        }
    }
    Ok(parsed)
}

/// A recovered record's values, NULL where they were lost.
fn recovered_values(record: &RecoveredRecord) -> Vec<Value> {
    record
        .values
        .iter()
        .map(|value| value.clone().unwrap_or(Value::Null))
        .collect()
}

/// What identifies a row across versions: a notification's `Id` and type (its `Order` changes
/// when it is replaced, and when Windows condenses a toast past the app's limit it writes a
/// `toastCondensed` row with the same `Id` and no payload, so the toast it replaced is kept), a
/// handler's application, a channel's ID, a timer's event ID.
fn row_key(kind: Kind, columns: &Columns, values: &[Value], rowid: Option<i64>) -> Option<String> {
    match kind {
        Kind::Notification => columns.get(values, "Id").as_integer().map(|id| {
            let kind = columns.get(values, "Type").as_text().unwrap_or_default();
            format!("{id}:{}", kind.to_ascii_lowercase())
        }),
        Kind::Handler => match columns.get(values, "PrimaryId") {
            Value::Text(app) if !app.is_empty() => Some(app.to_lowercase()),
            _ => rowid.map(|id| format!("#{id}")),
        },
        Kind::PushChannel => columns
            .get(values, "ChannelId")
            .as_text()
            .map(str::to_string),
        Kind::Timed => match columns.get(values, "TimerEventId") {
            Value::Blob(bytes) if !bytes.is_empty() => Some(hex(bytes)),
            _ => None,
        },
    }
}

/// Skip earlier versions of live rows. Deduplicate separately in each recovery state so an
/// invalid or uncommitted frame cannot displace a deleted row with the same key. Records whose
/// key was lost are kept individually.
fn recovered_rows<'r>(
    kind: Kind,
    columns: &Columns,
    found: Vec<(&'r RecoveredRecord, Vec<Value>)>,
    live: &HashSet<(Kind, String)>,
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
    let mut at: HashMap<(RowState, String), usize> = HashMap::new();
    for (record, values) in found {
        let Some(key) = row_key(kind, columns, &values, record.rowid) else {
            kept.push((record, values));
            continue;
        };
        if live.contains(&(kind, key.clone())) {
            continue;
        }
        let key = (RowState::recovered(record), key);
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

/// A handler row's application, type and times.
fn handler(columns: &Columns, values: &[Value], problems: &mut Vec<String>) -> Handler {
    let get = |name: &str| columns.get(values, name);
    Handler {
        app: text(get("PrimaryId")),
        kind: text(get("HandlerType")),
        created: sqlite_time("CreatedTime", get("CreatedTime"), problems),
        modified: sqlite_time("ModifiedTime", get("ModifiedTime"), problems),
        deleted: false,
        ambiguous: false,
    }
}

/// The live handlers by `RecordId`. Damage and bad times are reported once, with the handler
/// rows.
fn read_handlers(db: &Database<'_>) -> HashMap<i64, Handler> {
    let mut handlers = HashMap::new();
    let Some(table) = db.table(Kind::Handler.table()) else {
        return handlers;
    };
    let columns = Columns::new(table);
    let Ok(mut rows) = db.rows(&table.name) else {
        return handlers;
    };
    for row in &mut rows {
        if let Some(id) = columns.get(&row.values, "RecordId").as_integer() {
            handlers.insert(id, handler(&columns, &row.values, &mut Vec::new()));
        }
    }
    handlers
}

/// A key and value table (`HandlerSettings`, `HandlerAssets`, `NotificationData`) as an object
/// per owner, keys as stored.
fn read_pairs(
    db: &Database<'_>,
    name: &str,
    (owner, key, value): (&str, &str, &str),
    problems: &mut Vec<String>,
) -> HashMap<i64, Map<String, Json>> {
    let mut pairs: HashMap<i64, Map<String, Json>> = HashMap::new();
    let Some(table) = db.table(name) else {
        return pairs;
    };
    let columns = Columns::new(table);
    let mut rows = match db.rows(&table.name) {
        Ok(rows) => rows,
        Err(e) => {
            problems.push(format!("{}: {e}", table.name));
            return pairs;
        }
    };
    let mut unowned = 0usize;
    for row in &mut rows {
        let (Some(id), Some(k)) = (
            columns.get(&row.values, owner).as_integer(),
            columns.get(&row.values, key).as_text(),
        ) else {
            unowned += 1;
            continue;
        };
        pairs
            .entry(id)
            .or_default()
            .insert(k.to_string(), typed(columns.get(&row.values, value)));
    }
    problems.extend(
        rows.problems()
            .iter()
            .map(|problem| format!("{}: {problem}", table.name)),
    );
    if unowned > 0 {
        problems.push(format!(
            "{}: {} rows without {owner} or {key} were left out",
            table.name,
            fmt_num(unowned)
        ));
    }
    pairs
}

/// `TransientTable` rows (cloud notifications' delivery details) by notification `Id`.
fn read_transient(db: &Database<'_>, problems: &mut Vec<String>) -> HashMap<i64, Vec<Json>> {
    let mut transient: HashMap<i64, Vec<Json>> = HashMap::new();
    let Some(table) = db.table("TransientTable") else {
        return transient;
    };
    let columns = Columns::new(table);
    let mut rows = match db.rows(&table.name) {
        Ok(rows) => rows,
        Err(e) => {
            problems.push(format!("{}: {e}", table.name));
            return transient;
        }
    };
    for row in &mut rows {
        let Some(id) = columns.get(&row.values, "NotificationId").as_integer() else {
            continue;
        };
        let list = transient.entry(id).or_default();
        if list.len() < MAX_ITEMS {
            list.push(columns.others(&row.values, &["NotificationId"]));
        }
    }
    problems.extend(
        rows.problems()
            .iter()
            .map(|problem| format!("{}: {problem}", table.name)),
    );
    transient
}

// --- values -------------------------------------------------------------------------------------

/// A value as stored, typed: integers and reals as numbers, text as text, a BLOB as hexadecimal
/// digits.
fn typed(value: &Value) -> Json {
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

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02X}")).collect()
}

/// Text, nothing for NULL or an empty string; anything else typed.
fn text(value: &Value) -> Json {
    match value {
        Value::Text(text) if text.is_empty() => Json::Null,
        other => typed(other),
    }
}

/// A FILETIME (100-nanosecond intervals since 1601, UTC) as RFC 3339 UTC; nothing for NULL or
/// zero (not set). A value that is no such time stays out of the time column and is named in
/// `problems`.
fn filetime(name: &str, value: &Value, problems: &mut Vec<String>) -> Json {
    let ticks = match value {
        Value::Null | Value::Integer(0) => return Json::Null,
        Value::Integer(ticks) => Some(*ticks),
        _ => None,
    };
    match ticks
        .and_then(|t| u64::try_from(t).ok())
        .map(crate::lnk::filetime)
        .filter(|time| !time.is_empty())
    {
        Some(time) => json!(time),
        None => {
            problems.push(format!(
                "{name}: {} is not a FILETIME",
                match value {
                    Value::Text(text) => format!("\"{text}\""),
                    other => cell(&typed(other)),
                }
            ));
            Json::Null
        }
    }
}

/// A time SQLite's `CURRENT_TIMESTAMP` wrote (`YYYY-MM-DD HH:MM:SS`, UTC) as RFC 3339 UTC;
/// nothing for NULL or empty text. Another value is named in `problems`.
fn sqlite_time(name: &str, value: &Value, problems: &mut Vec<String>) -> Json {
    let parsed = match value {
        Value::Null => return Json::Null,
        Value::Text(text) if text.trim().is_empty() => return Json::Null,
        Value::Text(text) => {
            let text = text.trim();
            let text = text.strip_suffix(['Z', 'z']).unwrap_or(text);
            ["%Y-%m-%d %H:%M:%S%.f", "%Y-%m-%dT%H:%M:%S%.f"]
                .iter()
                .find_map(|format| NaiveDateTime::parse_from_str(text, format).ok())
        }
        _ => None,
    };
    match parsed {
        Some(time) => json!(time.and_utc().to_rfc3339_opts(SecondsFormat::AutoSi, true)),
        None => {
            problems.push(format!(
                "{name}: {} is not a date and time in the form YYYY-MM-DD HH:MM:SS",
                match value {
                    Value::Text(text) =>
                        format!("\"{}\"", text.chars().take(64).collect::<String>()),
                    other => cell(&typed(other)),
                }
            ));
            Json::Null
        }
    }
}

/// A BOOLEAN column as `true` or `false`: Windows stores 0 or 1, and rows that keep the column's
/// default hold the text `FALSE`. Another value is kept typed and named in `problems`.
fn flag(name: &str, value: &Value, problems: &mut Vec<String>) -> Json {
    match value {
        Value::Null => Json::Null,
        Value::Integer(0) => json!(false),
        Value::Integer(1) => json!(true),
        Value::Text(text) if text.eq_ignore_ascii_case("false") => json!(false),
        Value::Text(text) if text.eq_ignore_ascii_case("true") => json!(true),
        other => {
            problems.push(format!("{name}: {} is not a Boolean", cell(&typed(other))));
            typed(other)
        }
    }
}

/// A GUID stored as its 16 bytes (the first three fields little-endian), in the usual form;
/// nothing for NULL or the all-zero GUID (none).
fn guid(name: &str, value: &Value, problems: &mut Vec<String>) -> Json {
    match value {
        Value::Blob(bytes) if bytes.len() == 16 => {
            if bytes.iter().all(|b| *b == 0) {
                return Json::Null;
            }
            let bytes: &[u8; 16] = bytes[..].try_into().expect("16 bytes");
            json!(crate::srum::guid(bytes))
        }
        Value::Blob(bytes) if bytes.is_empty() => Json::Null,
        Value::Blob(bytes) => {
            problems.push(format!(
                "{name}: {} bytes, not a 16-byte GUID; kept as hexadecimal",
                bytes.len()
            ));
            json!(hex(bytes))
        }
        other => text(other),
    }
}

/// A payload as text: UTF-8 (as Windows writes it), or UTF-16 with a byte order mark; other
/// bytes stay hexadecimal, named in `problems`. Nothing for NULL or an empty payload.
fn payload_text(value: &Value, problems: &mut Vec<String>) -> Option<String> {
    match value {
        Value::Null => None,
        Value::Text(text) if text.is_empty() => None,
        Value::Text(text) => Some(text.clone()),
        Value::Blob(bytes) if bytes.is_empty() => None,
        Value::Blob(bytes) => {
            if let [0xff, 0xfe, utf16 @ ..] | [0xfe, 0xff, utf16 @ ..] = bytes.as_slice() {
                let (pairs, extra) = utf16.as_chunks::<2>();
                let decode = if bytes[0] == 0xff {
                    u16::from_le_bytes
                } else {
                    u16::from_be_bytes
                };
                let units = pairs.iter().copied().map(decode);
                if extra.is_empty()
                    && let Ok(text) = char::decode_utf16(units).collect::<Result<String, _>>()
                {
                    return Some(text.trim_end_matches('\0').to_string());
                }
            } else if let Ok(text) = std::str::from_utf8(bytes) {
                let text = text.strip_prefix('\u{feff}').unwrap_or(text);
                return Some(text.trim_end_matches('\0').to_string());
            }
            problems.push("Payload: not UTF-8 text; kept as hexadecimal".into());
            Some(hex(bytes))
        }
        other => Some(cell(&typed(other))),
    }
}

/// A JSON value as one CSV cell: lists joined with `, `, objects as compact JSON.
fn cell(value: &Json) -> String {
    match value {
        Json::Null => String::new(),
        Json::String(text) => text.clone(),
        Json::Array(items) => items.iter().map(cell).collect::<Vec<_>>().join(", "),
        other => other.to_string(),
    }
}

// --- payload XML --------------------------------------------------------------------------------

/// What a toast, tile or badge payload says.
#[derive(Default, Debug, PartialEq)]
struct Content {
    /// The root element's name.
    root: Option<String>,
    title: Option<String>,
    body: Option<String>,
    attribution: Option<String>,
    launch: Option<String>,
    activation_type: Option<String>,
    scenario: Option<String>,
    display_timestamp: Option<String>,
    templates: Vec<String>,
    images: Vec<String>,
    /// `{Content, Args, ActivationType}` of each button and menu item.
    actions: Vec<Json>,
    badge: Option<String>,
}

/// The value of attribute `name` of an element (case ignored), references resolved; `None`
/// when absent or empty.
fn attribute(start: &BytesStart<'_>, name: &str, problems: &mut Vec<String>) -> Option<String> {
    for attribute in start.attributes().with_checks(false) {
        let Ok(attribute) = attribute else {
            continue;
        };
        if !attribute
            .key
            .local_name()
            .as_ref()
            .eq_ignore_ascii_case(name)
        {
            continue;
        }
        let value = attribute
            .normalized_value(XmlVersion::Implicit1_0)
            .map(|v| v.into_owned())
            .unwrap_or_else(|e| {
                problems.push(format!(
                    "Payload: the {name} attribute has a reference that could not be resolved \
                     ({e}); it is kept as written"
                ));
                attribute.value.clone().into_owned()
            });
        return (!value.is_empty()).then_some(value);
    }
    None
}

fn local_name(start: &BytesStart<'_>) -> String {
    start.local_name().as_ref().to_owned()
}

/// Reads the text and attributes of a notification payload. Everything read before a damaged
/// part is kept; no external entity or document type declaration is used.
fn content(xml: &str, problems: &mut Vec<String>) -> Content {
    let mut content = Content::default();
    if xml.len() > MAX_XML_BYTES {
        problems.push(format!(
            "Payload: {} is larger than the {} read as XML; it is kept as stored",
            util::size_display(xml.len() as u64),
            util::size_display(MAX_XML_BYTES as u64)
        ));
        return content;
    }
    let mut reader = quick_xml::Reader::from_str(xml);
    // Element names in each binding: one list of (text, attribution) per <binding>
    let mut bindings: Vec<Vec<(String, bool)>> = Vec::new();
    let mut stack: Vec<String> = Vec::new();
    let mut binding_depth: Option<usize> = None;
    // The text element being read: its depth, its text and whether it is an attribution
    let mut current: Option<(usize, String, bool)> = None;
    let mut elements = 0usize;
    let mut unresolved = false;
    loop {
        let before = reader.buffer_position();
        let event = match reader.read_event() {
            Ok(event) => event,
            Err(e) => {
                problems.push(format!(
                    "Payload: the XML is not well-formed at byte {} ({}); what follows was not \
                     read",
                    reader.error_position(),
                    util::xml_error(&e)
                ));
                break;
            }
        };
        match &event {
            Xml::Start(start) | Xml::Empty(start) => {
                elements += 1;
                if elements > MAX_XML_ELEMENTS || stack.len() >= MAX_XML_DEPTH {
                    problems.push(format!(
                        "Payload: more than {MAX_XML_ELEMENTS} elements or {MAX_XML_DEPTH} levels \
                         at byte {before}; what follows was not read"
                    ));
                    break;
                }
                let name = local_name(start);
                let is = |expected: &str| name.eq_ignore_ascii_case(expected);
                if stack.is_empty() {
                    if content.root.is_some() {
                        problems.push(format!(
                            "Payload: a second root element starts at byte {before}; it was not \
                             read"
                        ));
                        break;
                    }
                    if is("toast") {
                        content.launch = attribute(start, "launch", problems);
                        content.activation_type = attribute(start, "activationType", problems);
                        content.scenario = attribute(start, "scenario", problems);
                        content.display_timestamp = attribute(start, "displayTimestamp", problems);
                    } else if is("badge") {
                        content.badge = attribute(start, "value", problems);
                    }
                    content.root = Some(name.clone());
                } else if is("binding") && binding_depth.is_none() {
                    if let Some(template) = attribute(start, "template", problems)
                        && content.templates.len() < MAX_ITEMS
                        && !content.templates.contains(&template)
                    {
                        content.templates.push(template);
                    }
                    binding_depth = Some(stack.len());
                    bindings.push(Vec::new());
                } else if is("text") && binding_depth.is_some() && current.is_none() {
                    let attribution = attribute(start, "placement", problems)
                        .is_some_and(|p| p.eq_ignore_ascii_case("attribution"));
                    current = Some((stack.len(), String::new(), attribution));
                } else if is("image") {
                    if let Some(src) = attribute(start, "src", problems)
                        && content.images.len() < MAX_ITEMS
                        && !content.images.contains(&src)
                    {
                        content.images.push(src);
                    }
                } else if is("action") && content.actions.len() < MAX_ITEMS {
                    let mut action = Map::new();
                    for (key, attr) in [
                        ("Content", "content"),
                        ("Args", "arguments"),
                        ("ActivationType", "activationType"),
                    ] {
                        if let Some(value) = attribute(start, attr, problems) {
                            action.insert(key.into(), json!(value));
                        }
                    }
                    if !action.is_empty() {
                        content.actions.push(Json::Object(action));
                    }
                }
                if matches!(event, Xml::Start(_)) {
                    stack.push(name);
                } else {
                    // An empty element ends where it starts
                    finish_element(stack.len(), &mut current, &mut binding_depth, &mut bindings);
                }
            }
            Xml::End(_) => {
                stack.pop();
                finish_element(stack.len(), &mut current, &mut binding_depth, &mut bindings);
            }
            Xml::Text(t) => {
                if let Some((_, text, _)) = &mut current {
                    text.push_str(&t.xml_content(XmlVersion::Implicit1_0));
                }
            }
            Xml::CData(t) => {
                if let Some((_, text, _)) = &mut current {
                    text.push_str(&t.xml_content(XmlVersion::Implicit1_0));
                }
            }
            Xml::GeneralRef(r) => {
                if let Some((_, text, _)) = &mut current {
                    let name: &str = r.as_ref();
                    let resolved = match r.resolve_char_ref() {
                        Ok(Some(c)) => Some(c.to_string()),
                        Ok(None) => {
                            quick_xml::escape::resolve_predefined_entity(name).map(str::to_string)
                        }
                        Err(_) => None,
                    };
                    match resolved {
                        Some(resolved) => text.push_str(&resolved),
                        None => {
                            unresolved = true;
                            text.push_str(&format!("&{name};"));
                        }
                    }
                }
            }
            Xml::Eof => {
                if !stack.is_empty() {
                    problems.push(format!(
                        "Payload: the XML ends inside <{}> (cut short?); what was read is kept",
                        stack.join("/")
                    ));
                }
                break;
            }
            Xml::DocType(_) => problems.push(
                "Payload: a document type declaration was not used; entities it defines are \
                 kept as written"
                    .into(),
            ),
            Xml::Decl(_) | Xml::PI(_) | Xml::Comment(_) => {}
        }
    }
    // A text cut short by damage is kept
    if let Some((_, text, attribution)) = current.take()
        && let Some(binding) = bindings.last_mut()
    {
        binding.push((text, attribution));
    }
    if unresolved {
        problems.push(
            "Payload: a text has a reference that could not be resolved; it is kept as written"
                .into(),
        );
    }
    // The first binding with text: tiles repeat their text in a binding per size
    let texts = |binding: &Vec<(String, bool)>, attribution: bool| -> Vec<String> {
        binding
            .iter()
            .filter(|(_, a)| *a == attribution)
            .map(|(text, _)| text.trim().to_string())
            .filter(|text| !text.is_empty())
            .take(MAX_ITEMS)
            .collect()
    };
    if let Some(binding) = bindings.iter().find(|b| !texts(b, false).is_empty()) {
        let mut lines = texts(binding, false).into_iter();
        content.title = lines.next();
        let body: Vec<String> = lines.collect();
        content.body = (!body.is_empty()).then(|| body.join("\n"));
    }
    if let Some(binding) = bindings.iter().find(|b| !texts(b, true).is_empty()) {
        content.attribution = Some(texts(binding, true).join("\n"));
    }
    content
}

/// After an element ends at `depth`: a text element's text joins its binding, and a binding
/// closes.
fn finish_element(
    depth: usize,
    current: &mut Option<(usize, String, bool)>,
    binding_depth: &mut Option<usize>,
    bindings: &mut [Vec<(String, bool)>],
) {
    if current.as_ref().is_some_and(|(at, _, _)| *at == depth)
        && let Some((_, text, attribution)) = current.take()
        && let Some(binding) = bindings.last_mut()
        && binding.len() < MAX_ITEMS
    {
        binding.push((text, attribution));
    }
    if *binding_depth == Some(depth) {
        *binding_depth = None;
    }
}

/// A `displayTimestamp` (ISO 8601) in UTC when it has a zone or offset; as written when it has
/// none (the app's local time, or UTC: it does not say). Anything else is named in `problems`.
fn display_timestamp(written: &str, problems: &mut Vec<String>) -> Json {
    let text = written.trim();
    if let Ok(time) = DateTime::parse_from_rfc3339(text) {
        return json!(time.to_utc().to_rfc3339_opts(SecondsFormat::AutoSi, true));
    }
    if ["%Y-%m-%dT%H:%M:%S%.f", "%Y-%m-%dT%H:%M"]
        .iter()
        .any(|format| NaiveDateTime::parse_from_str(text, format).is_ok())
    {
        problems.push("DisplayTimestamp: no time zone; kept as written".into());
        return json!(text);
    }
    problems.push(format!(
        "DisplayTimestamp: \"{}\" is not an ISO 8601 date and time",
        text.chars().take(64).collect::<String>()
    ));
    Json::Null
}

// --- records ------------------------------------------------------------------------------------

/// One record: its columns in `CSV_HEADER` order.
struct Record {
    kind: Kind,
    state: RowState,
    columns: Vec<(String, Json)>,
}

impl Record {
    /// The CSV row: images and actions joined with ` | `, objects as compact JSON.
    fn cells(&self) -> Vec<String> {
        self.columns
            .iter()
            .map(|(name, value)| match (name.as_str(), value) {
                ("ImageSources", Json::Array(items)) => {
                    items.iter().map(cell).collect::<Vec<_>>().join(" | ")
                }
                ("Actions", Json::Array(actions)) => actions
                    .iter()
                    .map(|action| {
                        let content = action["Content"].as_str().unwrap_or_default();
                        match action["Args"].as_str() {
                            Some(args) if content.is_empty() => args.to_string(),
                            Some(args) => format!("{content} ({args})"),
                            None => content.to_string(),
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" | "),
                (_, Json::Object(_)) | ("TransientTable", Json::Array(_)) => value.to_string(),
                _ => cell(value),
            })
            .collect()
    }
}

/// The record of one row (live, or recovered when `recovery` is given).
fn build(
    source: &Source,
    kind: Kind,
    columns: &Columns,
    values: &[Value],
    joins: &Joins,
    recovery: Option<&Recovery<'_>>,
) -> Record {
    let mut problems: Vec<String> = Vec::new();
    let get = |name: &str| columns.get(values, name);
    let state = recovery.map_or(RowState::Live, |r| RowState::recovered(r.record));
    let mut fields: HashMap<&'static str, Json> = HashMap::new();
    let mut set = |name: &'static str, value: Json| {
        debug_assert!(CSV_HEADER.contains(&name), "{name}");
        if !value.is_null() {
            fields.insert(name, value);
        }
    };
    set("SourceFile", json!(source.shown));
    set(
        "User",
        source.user.as_deref().map_or(Json::Null, |u| json!(u)),
    );
    set(
        "UserSource",
        source.user_source.map_or(Json::Null, |s| json!(s)),
    );
    set("RecordType", json!(kind.label()));
    set("Status", json!(state.label()));
    let key = |name: &str| columns.key(values, name, recovery.map(|r| r.record));
    let handler_id = get("HandlerId").as_integer();
    let joined = |set: &mut dyn FnMut(&'static str, Json), problems: &mut Vec<String>| {
        set("HandlerID", typed(get("HandlerId")));
        // The same number can belong to a different app in the committed database.
        if state.uncertain() {
            return;
        }
        match handler_id.and_then(|id| joins.handlers.get(&id)) {
            Some(handler) if state == RowState::Deleted && handler.ambiguous => {
                problems.push("This handler number belonged to multiple apps".into());
            }
            Some(handler) => {
                set("AppID", handler.app.clone());
                set("HandlerType", handler.kind.clone());
                set("HandlerCreatedTime", handler.created.clone());
                set("HandlerModifiedTime", handler.modified.clone());
                if handler.deleted {
                    problems.push("its handler is from a deleted NotificationHandler row".into());
                }
            }
            None => {
                if let Some(id) = handler_id.filter(|_| joins.has_handlers) {
                    problems.push(format!("HandlerId {id} has no NotificationHandler row"));
                }
            }
        }
    };
    match kind {
        Kind::Notification => {
            let notification_type = get("Type").as_text().unwrap_or_default().to_string();
            set(
                "ArrivalTime",
                filetime("ArrivalTime", get("ArrivalTime"), &mut problems),
            );
            set(
                "ExpiryTime",
                filetime("ExpiryTime", get("ExpiryTime"), &mut problems),
            );
            set("NotificationType", text(get("Type")));
            joined(&mut set, &mut problems);
            let payload = payload_text(get("Payload"), &mut problems);
            // Raw notifications carry the app's own data, which is kept as stored only
            if let Some(xml) = payload
                .as_deref()
                .map(|p| p.trim_start_matches('\u{feff}'))
                .filter(|p| {
                    !notification_type.eq_ignore_ascii_case("raw")
                        && p.trim_start().starts_with('<')
                })
            {
                let content = content(xml, &mut problems);
                if let Some(root) = &content.root
                    && ["toast", "tile", "badge"]
                        .iter()
                        .any(|t| t.eq_ignore_ascii_case(&notification_type))
                    && !root.eq_ignore_ascii_case(&notification_type)
                {
                    problems.push(format!(
                        "Payload: the root element is <{root}>, not <{notification_type}>"
                    ));
                }
                let some = |value: Option<String>| value.map_or(Json::Null, |v| json!(v));
                let list = |items: Vec<Json>| {
                    if items.is_empty() {
                        Json::Null
                    } else {
                        Json::Array(items)
                    }
                };
                set("Title", some(content.title));
                set("Body", some(content.body));
                set("Attribution", some(content.attribution));
                set("Launch", some(content.launch));
                set("ActivationType", some(content.activation_type));
                set("Scenario", some(content.scenario));
                set(
                    "Template",
                    if content.templates.is_empty() {
                        Json::Null
                    } else {
                        json!(content.templates.join(", "))
                    },
                );
                set(
                    "ImageSources",
                    list(content.images.into_iter().map(Json::String).collect()),
                );
                set("Actions", list(content.actions));
                set("BadgeValue", some(content.badge));
                if let Some(written) = content.display_timestamp {
                    set(
                        "DisplayTimestamp",
                        display_timestamp(&written, &mut problems),
                    );
                }
            }
            set("Tag", text(get("Tag")));
            set("Group", text(get("Group")));
            let id = get("Id").as_integer();
            // The other tables reflect a different database state for these frames
            if !state.uncertain()
                && let Some(id) = id
            {
                let deleted = (state == RowState::Deleted)
                    .then(|| joins.deleted_data.get(&id))
                    .flatten();
                if let Some(data) = joins.data.get(&id).or(deleted) {
                    set("NotificationData", Json::Object(data.clone()));
                }
                if let Some(rows) = joins.transient.get(&id) {
                    set("TransientTable", Json::Array(rows.clone()));
                }
            }
            set(
                "ExpiresOnReboot",
                flag("ExpiresOnReboot", get("ExpiresOnReboot"), &mut problems),
            );
            set("BootTime", filetime("BootId", get("BootId"), &mut problems));
            set("NotificationID", typed(get("Id")));
            set("Order", key("Order"));
            set(
                "ActivityID",
                guid("ActivityId", get("ActivityId"), &mut problems),
            );
            set("PayloadType", text(get("PayloadType")));
            set("DataVersion", typed(get("DataVersion")));
            set("Payload", payload.map_or(Json::Null, |p| json!(p)));
        }
        Kind::Handler => {
            let handler = handler(columns, values, &mut problems);
            let handler_key = key("RecordId");
            let id = handler_key.as_i64();
            set("AppID", handler.app);
            set("HandlerType", handler.kind);
            set("HandlerCreatedTime", handler.created);
            set("HandlerModifiedTime", handler.modified);
            set("HandlerID", handler_key);
            if state == RowState::Live {
                set(
                    "NotificationCount",
                    json!(
                        id.and_then(|id| joins.counts.get(&id))
                            .copied()
                            .unwrap_or(0)
                    ),
                );
                if let Some(settings) = id.and_then(|id| joins.settings.get(&id)) {
                    set("HandlerSettings", Json::Object(settings.clone()));
                }
                if let Some(assets) = id.and_then(|id| joins.assets.get(&id)) {
                    set("HandlerAssets", Json::Object(assets.clone()));
                }
            }
            set("WNSID", text(get("WNSId")));
            set("ParentID", text(get("ParentId")));
        }
        Kind::PushChannel => {
            joined(&mut set, &mut problems);
            set("ChannelID", text(get("ChannelId")));
            set("ChannelURI", text(get("Uri")));
            set(
                "ChannelCreatedTime",
                filetime("CreatedTime", get("CreatedTime"), &mut problems),
            );
            set(
                "ChannelExpiryTime",
                filetime("ExpiryTime", get("ExpiryTime"), &mut problems),
            );
        }
        Kind::Timed => {
            joined(&mut set, &mut problems);
            set("URL", text(get("Url")));
        }
    }
    set("OtherColumns", columns.others(values, kind.interpreted()));
    if let Some(recovery) = recovery {
        let provenance = browser::Provenance {
            table: kind.table().to_string(),
            rowid: recovery.record.rowid,
            page: recovery.record.page,
            offset: recovery.record.offset,
            page_state: recovery.record.page_state,
            area: recovery.record.area,
            evidence: recovery.record.evidence,
            confidence: recovery.record.confidence,
            also_fits: recovery.record.also_fits.clone(),
            lost: recovery.lost.clone(),
            truncated: recovery.record.truncated,
        };
        set(
            "Confidence",
            json!(crate::browser::confidence(provenance.confidence)),
        );
        set(
            "RecoveredFrom",
            json!(crate::browser::recovered_from(&provenance)),
        );
        if !recovery.lost.is_empty() {
            set("LostColumns", json!(recovery.lost));
        }
    }
    if !problems.is_empty() {
        set("Problems", json!(problems.join("; ")));
    }
    let columns = CSV_HEADER
        .iter()
        .map(|name| {
            (
                (*name).to_string(),
                fields.remove(name).unwrap_or(Json::Null),
            )
        })
        .collect();
    Record {
        kind,
        state,
        columns,
    }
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
    fn new(out: Box<dyn Write>, output_type: NotificationsOutputType) -> io::Result<Self> {
        Ok(match output_type {
            NotificationsOutputType::Csv => {
                let mut csv = csv::Writer::from_writer(out);
                csv.write_record(crate::output_schema::headers(CSV_HEADER.iter().copied())?)?;
                Records::Csv(Box::new(csv))
            }
            NotificationsOutputType::Json => Records::Json(out, true),
            NotificationsOutputType::Jsonl => Records::Json(out, false),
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
pub fn run(opts: &NotificationsOptions) -> i32 {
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
            let found = find_databases(d);
            if found.is_empty() {
                report_error(
                    None,
                    &format!(
                        "No Windows notification databases (wpndatabase.db) were found in {}",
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
            "Notification databases: ",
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
                stats.users.insert(
                    source
                        .user
                        .clone()
                        .unwrap_or_else(|| "(not in a profile folder)".into()),
                );
                stats.problems += parsed.problems.len();
                for problem in &parsed.problems {
                    report(
                        bar.as_ref(),
                        &mut printed,
                        &format!("{}: {problem}", source.shown),
                    );
                }
            }
            Err(Skip::NotNotifications(why)) => {
                stats.not_notifications += 1;
                report(
                    bar.as_ref(),
                    &mut printed,
                    &format!(
                        "Not read as a Windows notification database: {}: {why}",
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
        let total = stats.live.values().sum::<usize>()
            + stats.deleted.values().sum::<usize>()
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
    if stats.not_notifications > 0 {
        p_label(
            no_color,
            "Not notification databases: ",
            &fmt_num(stats.not_notifications),
        );
    }
    if stats.unreadable > 0 {
        p_label(no_color, "Could not read: ", &fmt_num(stats.unreadable));
    }
    if !stats.users.is_empty() {
        p_label(
            no_color,
            "Users: ",
            &stats.users.iter().cloned().collect::<Vec<_>>().join(", "),
        );
    }
    if !stats.versions.is_empty() {
        p_label(
            no_color,
            "Schema versions (user_version): ",
            &stats
                .versions
                .iter()
                .map(|(version, n)| format!("{version} ({})", fmt_num(*n)))
                .collect::<Vec<_>>()
                .join(", "),
        );
    }
    let live = |kind: Kind| stats.live.get(kind.label()).copied().unwrap_or(0);
    let mut notifications = fmt_num(live(Kind::Notification));
    if !stats.types.is_empty() {
        notifications = format!(
            "{notifications} ({})",
            stats
                .types
                .iter()
                .map(|(kind, n)| format!("{kind} {}", fmt_num(*n)))
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
    p_label(no_color, "Notifications: ", &notifications);
    if !stats.apps.is_empty() {
        p_label(
            no_color,
            "Applications with notifications: ",
            &fmt_num(stats.apps.len()),
        );
    }
    p_label(
        no_color,
        "Notification handlers (applications): ",
        &fmt_num(live(Kind::Handler)),
    );
    if live(Kind::PushChannel) > 0 {
        p_label(
            no_color,
            "Push channels (WNSPushChannel): ",
            &fmt_num(live(Kind::PushChannel)),
        );
    }
    if live(Kind::Timed) > 0 {
        p_label(
            no_color,
            "Timed notifications: ",
            &fmt_num(live(Kind::Timed)),
        );
    }
    if !stats.deleted.is_empty() {
        p_label(
            no_color,
            "Deleted rows recovered: ",
            &stats
                .deleted
                .iter()
                .map(|(kind, n)| format!("{kind} {}", fmt_num(*n)))
                .collect::<Vec<_>>()
                .join(", "),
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
    if let (Some(first), Some(last)) = (&stats.first, &stats.last) {
        p_label(no_color, "Arrival times: ", &format!("{first} to {last}"));
    }
    if stats.untimed > 0 {
        p_label(
            no_color,
            "Records without a time: ",
            &fmt_num(stats.untimed),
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

    fn parts(path: &str) -> Vec<String> {
        path.split('/').map(str::to_string).collect()
    }

    #[test]
    fn the_user_comes_from_the_profile_folder_windows_keeps_the_database_in() {
        let layout =
            parts("C/Users/analyst/AppData/Local/Microsoft/Windows/Notifications/wpndatabase.db");
        assert_eq!(profile_user(&layout).as_deref(), Some("analyst"));
        let case = parts("users/Ann/appdata/local/microsoft/windows/notifications/WPNDATABASE.DB");
        assert_eq!(profile_user(&case).as_deref(), Some("Ann"));
        for path in [
            "evidence/wpndatabase.db",
            "AppData/Local/Microsoft/Windows/Notifications/wpndatabase.db",
            "Users/x/AppData/Local/Microsoft/Notifications/wpndatabase.db",
            "wpndatabase.db",
        ] {
            assert_eq!(profile_user(&parts(path)), None, "{path}");
        }
        assert!(is_database_name("WpnDatabase.db"));
        assert!(!is_database_name("wpndatabase.db-wal"));
        assert!(!is_database_name("appdb.dat"));
    }

    #[test]
    fn filetimes_and_sqlite_times_are_utc_and_zero_is_unset() {
        let mut problems = Vec::new();
        assert_eq!(
            filetime(
                "ArrivalTime",
                &Value::Integer(134_428_360_558_255_905),
                &mut problems
            ),
            json!("2026-12-27T09:07:35.825590500Z")
        );
        assert_eq!(
            filetime("ExpiryTime", &Value::Integer(0), &mut problems),
            Json::Null
        );
        assert_eq!(
            filetime("ExpiryTime", &Value::Null, &mut problems),
            Json::Null
        );
        assert_eq!(
            sqlite_time(
                "CreatedTime",
                &Value::Text("2026-12-27 09:07:35".into()),
                &mut problems
            ),
            json!("2026-12-27T09:07:35Z")
        );
        assert_eq!(
            sqlite_time(
                "CreatedTime",
                &Value::Text("2020-12-11T19:09:13.250".into()),
                &mut problems
            ),
            json!("2020-12-11T19:09:13.250Z")
        );
        assert!(problems.is_empty(), "{problems:?}");
        // Negative, past 9999 and text values are no times: nothing is invented
        for value in [
            Value::Integer(-5),
            Value::Integer(i64::MAX),
            Value::Text("2026".into()),
        ] {
            assert_eq!(filetime("ExpiryTime", &value, &mut problems), Json::Null);
        }
        for value in [
            Value::Integer(134_428_360_558_255_905),
            Value::Text("27/12/2026".into()),
        ] {
            assert_eq!(
                sqlite_time("ModifiedTime", &value, &mut problems),
                Json::Null
            );
        }
        assert_eq!(problems.len(), 5, "{problems:?}");
        assert!(problems[0].contains("-5 is not a FILETIME"), "{problems:?}");
    }

    #[test]
    fn display_timestamps_keep_their_zone_honest() {
        let mut problems = Vec::new();
        assert_eq!(
            display_timestamp("2026-12-27T18:30:00+09:00", &mut problems),
            json!("2026-12-27T09:30:00Z")
        );
        assert!(problems.is_empty());
        assert_eq!(
            display_timestamp("2026-12-27T09:30:00", &mut problems),
            json!("2026-12-27T09:30:00")
        );
        assert_eq!(display_timestamp("soon", &mut problems), Json::Null);
        assert_eq!(problems.len(), 2, "{problems:?}");
    }

    #[test]
    fn toast_text_launch_images_actions_and_scenario_come_from_the_payload() {
        let mut problems = Vec::new();
        let toast = content(
            r#"<toast scenario="reminder" launch="action=open&amp;id=7" activationType="protocol" displayTimestamp="2026-12-27T09:30:00Z"><visual><binding template="ToastGeneric"><text>Title &lt;1&gt;</text><text>Line one</text><text><![CDATA[Line & two]]></text><text placement="attribution">Via sample</text><image placement="appLogoOverride" src="file:///C:/a.png"/><image src="file:///C:/a.png"/><image src="https://example.com/b.png"/><group><subgroup><text>Line three</text></subgroup></group></binding></visual><actions><input id="r" type="text"/><action content="Reply" arguments="reply&amp;x=1" activationType="background"/><action activationType="system" arguments="dismiss" content=""/></actions></toast>"#,
            &mut problems,
        );
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(toast.root.as_deref(), Some("toast"));
        assert_eq!(toast.title.as_deref(), Some("Title <1>"));
        assert_eq!(
            toast.body.as_deref(),
            Some("Line one\nLine & two\nLine three")
        );
        assert_eq!(toast.attribution.as_deref(), Some("Via sample"));
        assert_eq!(toast.launch.as_deref(), Some("action=open&id=7"));
        assert_eq!(toast.activation_type.as_deref(), Some("protocol"));
        assert_eq!(toast.scenario.as_deref(), Some("reminder"));
        assert_eq!(toast.templates, ["ToastGeneric"]);
        assert_eq!(
            toast.images,
            ["file:///C:/a.png", "https://example.com/b.png"]
        );
        assert_eq!(
            toast.actions,
            [
                json!({"Content": "Reply", "Args": "reply&x=1", "ActivationType": "background"}),
                json!({"Args": "dismiss", "ActivationType": "system"}),
            ]
        );
        // A tile repeats its text in each size: the first binding with text is read
        let tile = content(
            "<tile><visual><binding template=\"TileSmall\"/><binding template=\"TileMedium\"><text hint-style=\"caption\">Weather</text><text>Sunny</text></binding><binding template=\"TileWide\"><text>Weather</text><text>Sunny all day</text></binding></visual></tile>",
            &mut problems,
        );
        assert_eq!(tile.templates, ["TileSmall", "TileMedium", "TileWide"]);
        assert_eq!(
            (tile.title.as_deref(), tile.body.as_deref()),
            (Some("Weather"), Some("Sunny"))
        );
        let badge = content("<badge value=\"7\"/>", &mut problems);
        assert_eq!(badge.badge.as_deref(), Some("7"));
        assert!(problems.is_empty(), "{problems:?}");
    }

    #[test]
    fn a_damaged_payload_keeps_what_was_read() {
        let mut problems = Vec::new();
        let cut = content(
            "<toast launch=\"x\"><visual><binding template=\"ToastGeneric\"><text>Kept title</text><text>Cut bo",
            &mut problems,
        );
        assert_eq!(cut.launch.as_deref(), Some("x"));
        assert_eq!(cut.title.as_deref(), Some("Kept title"));
        assert_eq!(cut.body.as_deref(), Some("Cut bo"));
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("ends inside"), "{problems:?}");
        problems.clear();
        let bad = content(
            "<toast><visual><binding><text>One</text></bnding></visual></toast>",
            &mut problems,
        );
        assert_eq!(bad.title.as_deref(), Some("One"));
        assert!(problems[0].contains("not well-formed"), "{problems:?}");
        problems.clear();
        let deep = format!("<toast>{}</toast>", "<a>".repeat(100));
        content(&deep, &mut problems);
        assert!(problems[0].contains("levels"), "{problems:?}");
        problems.clear();
        let entity = content(
            "<!DOCTYPE toast [<!ENTITY x \"boom\">]><toast><visual><binding><text>&x;</text></binding></visual></toast>",
            &mut problems,
        );
        assert_eq!(entity.title.as_deref(), Some("&x;"));
        assert_eq!(problems.len(), 2, "{problems:?}");
    }

    #[test]
    fn arrival_range_keeps_subsecond_precision_next_to_a_whole_second() {
        let mut stats = Stats::default();
        let first = "2024-01-01T00:00:00Z";
        let last = "2024-01-01T00:00:00.001000100Z";
        for time in [
            last,
            first,
            "2024-01-01T00:00:00.001Z",
            "2024-01-01T00:00:00.000000100Z",
        ] {
            stats.record(&Record {
                kind: Kind::Notification,
                state: RowState::Live,
                columns: vec![("ArrivalTime".to_string(), json!(time))],
            });
        }
        assert_eq!(stats.first.as_deref(), Some(first));
        assert_eq!(stats.last.as_deref(), Some(last));
    }

    #[test]
    fn text_payload_keeps_the_bom_without_losing_the_toast() {
        let source = Source {
            path: PathBuf::from("wpndatabase.db"),
            shown: "wpndatabase.db".into(),
            user: None,
            user_source: None,
        };
        let columns = Columns {
            names: vec!["Payload".into(), "Type".into()],
            rowid_alias: None,
            types: vec!["TEXT".into(), "TEXT".into()],
            by_name: HashMap::from([("payload".into(), 0), ("type".into(), 1)]),
        };
        let xml = "\u{feff}<toast><visual><binding><text>通知</text></binding></visual></toast>";
        let values = [Value::Text(xml.into()), Value::Text("toast".into())];
        let record = build(
            &source,
            Kind::Notification,
            &columns,
            &values,
            &Joins::default(),
            None,
        );
        let row: Map<_, _> = record.columns.into_iter().collect();
        assert_eq!(row["Payload"], xml);
        assert_eq!(row["Title"], "通知");
    }

    #[test]
    fn payloads_are_utf8_or_utf16_text_and_other_bytes_stay_hexadecimal() {
        let mut problems = Vec::new();
        assert_eq!(
            payload_text(&Value::Blob(b"<toast/>".to_vec()), &mut problems).as_deref(),
            Some("<toast/>")
        );
        let utf16: Vec<u8> = [0xff, 0xfe]
            .into_iter()
            .chain("<a/>".encode_utf16().flat_map(u16::to_le_bytes))
            .collect();
        assert_eq!(
            payload_text(&Value::Blob(utf16), &mut problems).as_deref(),
            Some("<a/>")
        );
        let utf16be: Vec<u8> = [0xfe, 0xff]
            .into_iter()
            .chain(
                "<text>通知</text>"
                    .encode_utf16()
                    .flat_map(u16::to_be_bytes),
            )
            .collect();
        assert_eq!(
            payload_text(&Value::Blob(utf16be), &mut problems).as_deref(),
            Some("<text>通知</text>")
        );
        assert!(problems.is_empty());
        assert_eq!(
            payload_text(&Value::Blob(vec![0x3c, 0xff, 0x00]), &mut problems).as_deref(),
            Some("3CFF00")
        );
        assert_eq!(problems.len(), 1);
        assert_eq!(payload_text(&Value::Blob(Vec::new()), &mut problems), None);
    }

    #[test]
    fn guids_are_read_as_windows_stores_them_and_zero_is_none() {
        let mut problems = Vec::new();
        let bytes: Vec<u8> = (0u8..16).collect();
        assert_eq!(
            guid("ActivityId", &Value::Blob(bytes), &mut problems),
            json!("{03020100-0504-0706-0809-0A0B0C0D0E0F}")
        );
        assert_eq!(
            guid("ActivityId", &Value::Blob(vec![0; 16]), &mut problems),
            Json::Null
        );
        assert_eq!(
            guid("ActivityId", &Value::Blob(vec![0xAB; 3]), &mut problems),
            json!("ABABAB")
        );
        assert_eq!(problems.len(), 1);
        // Windows writes 0 or 1; a condensed toast keeps the column's default, the text FALSE
        for (value, expected) in [
            (Value::Integer(0), json!(false)),
            (Value::Integer(1), json!(true)),
            (Value::Text("FALSE".into()), json!(false)),
            (Value::Null, Json::Null),
            (Value::Integer(7), json!(7)),
        ] {
            assert_eq!(flag("ExpiresOnReboot", &value, &mut problems), expected);
        }
        assert_eq!(problems.len(), 2, "{problems:?}");
    }

    #[test]
    fn the_header_has_the_record_columns_and_no_collisions() {
        let labels = crate::output_schema::headers(CSV_HEADER.iter().copied()).unwrap();
        assert_eq!(labels, CSV_HEADER);
        for kind in Kind::ALL {
            for name in kind.times() {
                assert!(CSV_HEADER.contains(name), "{name}");
            }
        }
    }
}
