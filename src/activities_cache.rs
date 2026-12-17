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

//! `parse-sqlite activities-cache`: the Windows Timeline database, `ActivitiesCache.db`, kept per
//! account under `Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\`.
//!
//! The database is read without SQLite by the same page-level reader as `parse-sqlite browser`,
//! with the committed frames of its `-wal` file, which on a running system often hold most of the
//! data. One record is written per row of `Activity` (the activities the database holds) and of
//! `ActivityOperation` (changes queued for upload to the Microsoft account's cloud), with the
//! package names of `Activity_PackageId` joined to them. Deleted `Activity` and
//! `ActivityOperation` rows still in free space, on the freelist or in older page versions of the
//! log are recovered and marked; earlier versions of rows that are still live are left out.
//!
//! The tables are found by name and their columns by name, so a schema with fewer columns (older
//! Windows 10 builds) or more columns (newer ones) is read; columns that are not interpreted are
//! kept in `OtherColumns`. The times are Unix seconds; zero means not set. An activity can be
//! synchronized from another device of the same account: its presence alone does not show that
//! anything ran on the computer the database came from.

use crate::cli::{ActivitiesCacheOptions, ActivitiesCacheOutputType};
use crate::color::JunteiColor;
use crate::progress;
use crate::srum::Ordered;
use crate::util::{self, error_msg, fmt_num, p, p_label};
use browser_sqlite::{Database, Evidence, PageState, RecoveredRecord, Table, Value};
use chrono::{DateTime, SecondsFormat};
use indicatif::ProgressBar;
use serde_json::{Map, Value as Json, json};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

/// The file name `-d` looks for (case ignored).
const DATABASE_NAME: &str = "ActivitiesCache.db";
/// A database or log larger than this is not read: both are read into memory, and a real
/// `ActivitiesCache.db` is rarely more than a few hundred megabytes.
const MAX_FILE_SIZE: u64 = 4 * 1024 * 1024 * 1024;
/// Messages printed for the whole run; the rest are only counted.
const MAX_PRINTED_MESSAGES: usize = 10;
/// Seconds of 9999-12-31T23:59:59Z, the last time RFC 3339 can write.
const MAX_UNIX_SECONDS: i64 = 253_402_300_799;
/// The folders between a user's profile folder and the account folder holding the database.
const PROFILE_LAYOUT: [&str; 3] = ["AppData", "Local", "ConnectedDevicesPlatform"];

/// Whether a file name is the one `-d` looks for.
pub fn is_database_name(name: &str) -> bool {
    name.eq_ignore_ascii_case(DATABASE_NAME)
}

/// The columns of a record, in order. JSON has the same keys, with `PackageIDs`, `OtherColumns`
/// and `LostColumns` as arrays and objects.
const CSV_HEADER: &[&str] = &[
    "SourceFile",
    "User",
    "UserSource",
    "AccountFolder",
    "RecordType",
    "Status",
    "StartTime",
    "EndTime",
    "ActiveDurationSeconds",
    "ActivityType",
    "ActivityTypeName",
    "App",
    "AppPlatform",
    "AppPath",
    "AppDisplayName",
    "DisplayText",
    "Description",
    "ContentURI",
    "PayloadType",
    "UserTimezone",
    "ClipboardText",
    "Group",
    "Tag",
    "ActivityStatus",
    "ActivityStatusName",
    "OperationType",
    "OperationTypeName",
    "OperationOrder",
    "IsLocalOnly",
    "CreatedInCloud",
    "PlatformDeviceID",
    "LastModifiedTime",
    "LastModifiedOnClient",
    "OriginalLastModifiedOnClient",
    "ExpirationTime",
    "LocalExpirationTime",
    "CreatedTime",
    "OperationExpirationTime",
    "ID",
    "ParentActivityID",
    "AppActivityID",
    "GroupAppActivityID",
    "MatchID",
    "EnterpriseID",
    "PackageIDHash",
    "Priority",
    "ETag",
    "UserActionState",
    "IsRead",
    "AppID",
    "PackageIDs",
    "Payload",
    "ClipboardPayload",
    "OriginalPayload",
    "OtherColumns",
    "Confidence",
    "RecoveredFrom",
    "LostColumns",
    "Problems",
];

/// The database columns the record interprets; any other column with a value goes to
/// `OtherColumns`.
const INTERPRETED_COLUMNS: &[&str] = &[
    "Id",
    "AppId",
    "PackageIdHash",
    "AppActivityId",
    "ActivityType",
    "ActivityStatus",
    "ParentActivityId",
    "Tag",
    "Group",
    "MatchId",
    "LastModifiedTime",
    "ExpirationTime",
    "Payload",
    "Priority",
    "IsLocalOnly",
    "PlatformDeviceId",
    "CreatedInCloud",
    "StartTime",
    "EndTime",
    "LastModifiedOnClient",
    "GroupAppActivityId",
    "ClipboardPayload",
    "EnterpriseId",
    "OriginalPayload",
    "UserActionState",
    "IsRead",
    "OriginalLastModifiedOnClient",
    "LocalExpirationTime",
    "ETag",
    "OperationOrder",
    "OperationType",
    "CreatedTime",
    "OperationExpirationTime",
];

/// The columns every Windows 10 and 11 schema has; a table without one of them is reported.
const CORE_COLUMNS: &[&str] = &[
    "Id",
    "AppId",
    "ActivityType",
    "LastModifiedTime",
    "Payload",
    "StartTime",
];

/// The `ActivityType` values whose meaning is known: the rest keep their number only.
pub(crate) fn activity_type_name(value: i64) -> Option<&'static str> {
    match value {
        // An application, file or web page opened
        5 => Some("Open"),
        // An application in use (in focus), with its active duration in the payload
        6 => Some("AppInUse"),
        // Clipboard text, synchronized with the cloud clipboard
        10 => Some("Clipboard"),
        // Windows settings data (night light, pen, Quick Settings), with a binary payload
        11 => Some("Settings"),
        // A copy or paste (`Group` says which)
        16 => Some("CopyPaste"),
        _ => None,
    }
}

/// `ActivityStatus`, and `OperationType`, which the database's own `SmartLookup` view reports as
/// the activity status of a pending operation.
fn status_name(value: i64) -> Option<&'static str> {
    match value {
        1 => Some("Active"),
        2 => Some("Updated"),
        3 => Some("Deleted"),
        4 => Some("Ignored"),
        _ => None,
    }
}

// --- inputs -------------------------------------------------------------------------------------

/// One database to read, and what its path says about it.
struct Source {
    path: PathBuf,
    /// `SourceFile`: the path below the input directory with `/` between its names, or the name
    /// of a file given with `-f`. Never an absolute path.
    shown: String,
    user: Option<String>,
    /// What `user` was read from: `ProfilePath` or `AccountFolder`.
    user_source: Option<&'static str>,
    /// The folder the database is in, when that folder is in `ConnectedDevicesPlatform`.
    account: Option<String>,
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

    /// The user and account folder from the path below the input directory, else from where the
    /// database is (its absolute path), read only from the folders Windows keeps it in, so that
    /// none of the analyst's own folders is taken for a user.
    fn new(path: PathBuf, shown: String, relative: &[String]) -> Self {
        let absolute = crate::powershell_history::parts(
            &std::path::absolute(&path).unwrap_or_else(|_| path.clone()),
        );
        let account = account_folder(relative).or_else(|| account_folder(&absolute));
        let profile = profile_user(relative)
            .or_else(|| {
                crate::browser::path_user(&relative.iter().collect::<PathBuf>())
                    .filter(|user| !user.is_empty())
            })
            .or_else(|| profile_user(&absolute));
        let (user, user_source) = match profile {
            Some(user) => (Some(user), Some("ProfilePath")),
            None => match account.as_deref().and_then(local_account) {
                Some(user) => (Some(user.to_string()), Some("AccountFolder")),
                None => (None, None),
            },
        };
        Self {
            path,
            shown,
            user,
            user_source,
            account,
        }
    }
}

/// The profile folder above `AppData\Local\ConnectedDevicesPlatform\<account>\<file>`.
fn profile_user(parts: &[String]) -> Option<String> {
    let folders = parts.split_last()?.1;
    let at = folders.len().checked_sub(PROFILE_LAYOUT.len() + 2)?;
    folders[at + 1..at + 1 + PROFILE_LAYOUT.len()]
        .iter()
        .zip(PROFILE_LAYOUT)
        .all(|(folder, expected)| folder.eq_ignore_ascii_case(expected))
        .then(|| folders[at].clone())
}

/// The folder holding the database when it is in `ConnectedDevicesPlatform`: `L.<name>` for a
/// local account, `AAD.<id>` for a Microsoft Entra ID (Azure AD) account, an identifier for a
/// Microsoft account.
fn account_folder(parts: &[String]) -> Option<String> {
    let folders = parts.split_last()?.1;
    match folders {
        [.., platform, account] if platform.eq_ignore_ascii_case("ConnectedDevicesPlatform") => {
            Some(account.clone())
        }
        _ => None,
    }
}

/// The account name of a local account's folder (`L.<name>`).
fn local_account(folder: &str) -> Option<&str> {
    folder
        .strip_prefix("L.")
        .or_else(|| folder.strip_prefix("l."))
        .filter(|name| !name.is_empty())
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
    /// Not an SQLite database, or one without the Timeline tables.
    NotTimeline(String),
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
    by_name: HashMap<String, usize>,
}

static NULL: Value = Value::Null;

impl Columns {
    fn new(table: &Table) -> Self {
        let names: Vec<String> = table.columns.iter().map(|c| c.name.clone()).collect();
        let by_name = names
            .iter()
            .enumerate()
            .map(|(index, name)| (name.to_ascii_lowercase(), index))
            .collect();
        Self { names, by_name }
    }

    fn has(&self, name: &str) -> bool {
        self.by_name.contains_key(&name.to_ascii_lowercase())
    }

    /// The value of column `name`, NULL when the table has no such column.
    fn get<'v>(&self, values: &'v [Value], name: &str) -> &'v Value {
        self.by_name
            .get(&name.to_ascii_lowercase())
            .and_then(|&index| values.get(index))
            .unwrap_or(&NULL)
    }
}

/// One `Activity_PackageId` row.
#[derive(Clone, PartialEq)]
struct Package {
    platform: String,
    name: String,
    expiration: Json,
}

/// The package rows of each activity, by its `Id` bytes.
type Packages = HashMap<Vec<u8>, Vec<Package>>;

/// The two tables whose rows are records.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Activity,
    Operation,
}

impl Kind {
    fn table(self) -> &'static str {
        match self {
            Kind::Activity => "Activity",
            Kind::Operation => "ActivityOperation",
        }
    }
}

/// A transaction may never have committed. A frame with an invalid checksum or
/// old salts is weaker evidence still. Neither establishes a deletion.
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
    not_timeline: usize,
    unreadable: usize,
    activities: usize,
    operations: usize,
    deleted_activities: usize,
    deleted_operations: usize,
    uncommitted: usize,
    invalid_wal: usize,
    types: BTreeMap<String, usize>,
    local_only: usize,
    created_in_cloud: usize,
    devices: BTreeSet<String>,
    first: Option<String>,
    last: Option<String>,
    accounts: BTreeSet<String>,
    untimed: usize,
    with_problems: usize,
    problems: usize,
}

/// The time columns of a record: a record with none of them set has no time.
const TIME_COLUMNS: &[&str] = &[
    "StartTime",
    "EndTime",
    "LastModifiedTime",
    "LastModifiedOnClient",
    "OriginalLastModifiedOnClient",
    "ExpirationTime",
    "LocalExpirationTime",
    "CreatedInCloud",
    "CreatedTime",
    "OperationExpirationTime",
];

impl Stats {
    fn record(&mut self, record: &Record) {
        let get = |name: &str| {
            record
                .columns
                .iter()
                .find(|(column, _)| column == name)
                .map_or(&Json::Null, |(_, value)| value)
        };
        match (record.kind, record.state) {
            (Kind::Activity, RowState::Live) => self.activities += 1,
            (Kind::Operation, RowState::Live) => self.operations += 1,
            (Kind::Activity, RowState::Deleted) => self.deleted_activities += 1,
            (Kind::Operation, RowState::Deleted) => self.deleted_operations += 1,
            (_, RowState::Uncommitted) => self.uncommitted += 1,
            (_, RowState::InvalidWal) => self.invalid_wal += 1,
        }
        if !get("Problems").is_null() {
            self.with_problems += 1;
        }
        // Do not extend the activity time range or other counts with speculative rows.
        if record.state.uncertain() {
            return;
        }
        let kind = match (get("ActivityTypeName"), get("ActivityType")) {
            (Json::String(name), _) => name.clone(),
            (_, Json::Null) => "(none)".to_string(),
            (_, number) => format!("type {}", cell(number)),
        };
        *self.types.entry(kind).or_default() += 1;
        if get("IsLocalOnly").as_i64() == Some(1) {
            self.local_only += 1;
        }
        if !get("CreatedInCloud").is_null() {
            self.created_in_cloud += 1;
        }
        if let Json::String(device) = get("PlatformDeviceID") {
            self.devices.insert(device.clone());
        }
        if let Json::String(start) = get("StartTime") {
            // RFC 3339 UTC with whole seconds: text order is time order
            if self
                .first
                .as_deref()
                .is_none_or(|first| start.as_str() < first)
            {
                self.first = Some(start.clone());
            }
            if self
                .last
                .as_deref()
                .is_none_or(|last| start.as_str() > last)
            {
                self.last = Some(start.clone());
            }
        }
        if TIME_COLUMNS.iter().all(|name| get(name).is_null()) {
            self.untimed += 1;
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
    let db = Database::open_with_wal(&data, &wal).map_err(|e| Skip::NotTimeline(e.to_string()))?;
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
    let activity = db.table(Kind::Activity.table());
    let operation = db.table(Kind::Operation.table());
    if activity.is_none() && operation.is_none() {
        let mut why = "no Activity or ActivityOperation table".to_string();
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
        return Err(Skip::NotTimeline(why));
    }
    for (kind, table) in [(Kind::Activity, activity), (Kind::Operation, operation)] {
        match table {
            None => parsed.problems.push(format!("no {} table", kind.table())),
            Some(table) => {
                let columns = Columns::new(table);
                let missing: Vec<&str> = CORE_COLUMNS
                    .iter()
                    .copied()
                    .filter(|name| !columns.has(name))
                    .collect();
                if !missing.is_empty() {
                    parsed.problems.push(format!(
                        "{} has no {} column{}",
                        kind.table(),
                        missing.join(", "),
                        if missing.len() > 1 { "s" } else { "" }
                    ));
                }
            }
        }
    }
    let recovered = db.recover();
    parsed.problems.extend(
        recovered
            .problems
            .iter()
            .map(|problem| format!("recovery: {problem}")),
    );
    let mut packages = read_packages(&db, &mut parsed.problems);
    let write = |records: &mut Option<Records>, stats: &mut Stats, record: Record| {
        stats.record(&record);
        match records {
            Some(records) => records.write(&record).map_err(Skip::Output),
            None => Ok(()),
        }
    };

    // --- live rows ---
    let mut live_activities: HashSet<Vec<u8>> = HashSet::new();
    let mut live_operations: HashSet<OperationKey> = HashSet::new();
    for (kind, table) in [(Kind::Activity, activity), (Kind::Operation, operation)] {
        let Some(table) = table else {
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
            match kind {
                Kind::Activity => {
                    if let Some(id) = blob(columns.get(&row.values, "Id")) {
                        live_activities.insert(id.to_vec());
                    }
                }
                Kind::Operation => {
                    if let Some(key) = operation_key(&columns, &row.values) {
                        live_operations.insert(key);
                    }
                }
            }
            let record = build(source, kind, &columns, &row.values, &packages, None);
            write(records, stats, record)?;
        }
        parsed.problems.extend(
            rows.problems()
                .iter()
                .map(|problem| format!("{}: {problem}", table.name)),
        );
    }

    // --- recovered rows ---
    // The package rows of deleted activities, recovered too
    if let Some(table) = db.table("Activity_PackageId") {
        let columns = Columns::new(table);
        for record in recovered
            .records
            .iter()
            .chain(&recovered.older_versions)
            .filter(|record| record.table.as_deref() == Some(table.name.as_str()))
            .filter(|record| !RowState::recovered(record).uncertain())
        {
            let values = recovered_values(record);
            let Some(id) = blob(columns.get(&values, "ActivityId")) else {
                continue;
            };
            if live_activities.contains(id) {
                continue;
            }
            let package = package(&columns, &values);
            let list = packages.entry(id.to_vec()).or_default();
            if !list.contains(&package) {
                list.push(package);
            }
        }
    }
    for (kind, table) in [(Kind::Activity, activity), (Kind::Operation, operation)] {
        let Some(table) = table else {
            continue;
        };
        let columns = Columns::new(table);
        let found: Vec<(&RecoveredRecord, Vec<Value>)> = recovered
            .records
            .iter()
            .chain(&recovered.older_versions)
            .filter(|record| record.table.as_deref() == Some(table.name.as_str()))
            .map(|record| (record, recovered_values(record)))
            .collect();
        for (record, values) in
            recovered_rows(kind, &columns, found, &live_activities, &live_operations)
        {
            let lost = columns
                .names
                .iter()
                .zip(&record.values)
                .filter(|(_, value)| value.is_none())
                .map(|(name, _)| name.clone())
                .collect();
            let recovery = Recovery { record, lost };
            let record = build(source, kind, &columns, &values, &packages, Some(&recovery));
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

/// What identifies a queued operation: the activity, its version and the operation. The
/// `OperationOrder` alone does not, since SQLite reuses it once the queue is empty.
type OperationKey = (Vec<u8>, i64, i64);

fn operation_key(columns: &Columns, values: &[Value]) -> Option<OperationKey> {
    Some((
        blob(columns.get(values, "Id"))?.to_vec(),
        columns.get(values, "ETag").as_integer()?,
        columns.get(values, "OperationType").as_integer()?,
    ))
}

/// Skip earlier versions of live rows. Deduplicate separately in each recovery
/// state so an invalid or uncommitted frame cannot displace a deleted row with
/// the same key. Records whose key was lost are kept individually.
fn recovered_rows<'r>(
    kind: Kind,
    columns: &Columns,
    found: Vec<(&'r RecoveredRecord, Vec<Value>)>,
    live_activities: &HashSet<Vec<u8>>,
    live_operations: &HashSet<OperationKey>,
) -> Vec<(&'r RecoveredRecord, Vec<Value>)> {
    let rank = |record: &RecoveredRecord, values: &[Value]| {
        let evidence = match record.evidence {
            Evidence::CellPointer => 3,
            Evidence::Cell => 2,
            Evidence::Record => 1,
            Evidence::Shape => 0,
        };
        (
            columns.get(values, "ETag").as_integer(),
            record.confidence,
            evidence,
            Reverse(record.values.iter().filter(|v| v.is_none()).count()),
        )
    };
    let mut kept: Vec<(&RecoveredRecord, Vec<Value>)> = Vec::new();
    let mut at: HashMap<(RowState, Vec<u8>), usize> = HashMap::new();
    for (record, values) in found {
        let key = match kind {
            Kind::Activity => blob(columns.get(&values, "Id")).map(<[u8]>::to_vec),
            Kind::Operation => operation_key(columns, &values).map(|(id, etag, operation)| {
                let mut key = id;
                key.extend(etag.to_le_bytes());
                key.extend(operation.to_le_bytes());
                key
            }),
        };
        let Some(key) = key else {
            kept.push((record, values));
            continue;
        };
        let live = match kind {
            Kind::Activity => live_activities.contains(&key),
            Kind::Operation => {
                operation_key(columns, &values).is_some_and(|key| live_operations.contains(&key))
            }
        };
        if live {
            continue;
        }
        let key = (RowState::recovered(record), key);
        match at.get(&key) {
            Some(&index) => {
                if rank(record, &values) > rank(kept[index].0, &kept[index].1) {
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

/// The live `Activity_PackageId` rows by activity.
fn read_packages(db: &Database<'_>, problems: &mut Vec<String>) -> Packages {
    let mut packages = Packages::new();
    let Some(table) = db.table("Activity_PackageId") else {
        problems.push("no Activity_PackageId table: PackageIDs are empty".into());
        return packages;
    };
    let columns = Columns::new(table);
    let mut rows = match db.rows(&table.name) {
        Ok(rows) => rows,
        Err(e) => {
            problems.push(format!("{}: {e}", table.name));
            return packages;
        }
    };
    for row in &mut rows {
        let Some(id) = blob(columns.get(&row.values, "ActivityId")) else {
            problems.push(format!(
                "{}: row {} has no ActivityId",
                table.name, row.rowid
            ));
            continue;
        };
        let package = package(&columns, &row.values);
        packages.entry(id.to_vec()).or_default().push(package);
    }
    problems.extend(
        rows.problems()
            .iter()
            .map(|problem| format!("{}: {problem}", table.name)),
    );
    packages
}

fn package(columns: &Columns, values: &[Value]) -> Package {
    let text = |name: &str| match columns.get(values, name) {
        Value::Text(text) => text.clone(),
        Value::Null => String::new(),
        other => cell(&typed(other)),
    };
    let mut ignored = Vec::new();
    Package {
        platform: text("Platform"),
        name: text("PackageName"),
        expiration: unix_time(
            "ExpirationTime",
            columns.get(values, "ExpirationTime"),
            &mut ignored,
        ),
    }
}

// --- values -------------------------------------------------------------------------------------

/// A BLOB's bytes.
fn blob(value: &Value) -> Option<&[u8]> {
    match value {
        Value::Blob(bytes) => Some(bytes),
        _ => None,
    }
}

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

fn integer(value: &Value) -> Json {
    typed(value)
}

/// A time stored as Unix seconds, as RFC 3339 UTC; nothing for NULL or zero (not set). A value
/// that is no such time stays out of the time column and is named in `problems`.
fn unix_time(name: &str, value: &Value, problems: &mut Vec<String>) -> Json {
    let seconds = match value {
        Value::Null | Value::Integer(0) => return Json::Null,
        Value::Integer(seconds) => Some(*seconds),
        Value::Real(f) if f.fract() == 0.0 && f.abs() <= MAX_UNIX_SECONDS as f64 => Some(*f as i64),
        _ => None,
    };
    match seconds
        .filter(|s| (1..=MAX_UNIX_SECONDS).contains(s))
        .and_then(|s| DateTime::from_timestamp(s, 0))
    {
        Some(time) => json!(time.to_rfc3339_opts(SecondsFormat::AutoSi, true)),
        None => {
            problems.push(format!(
                "{name}: {} is not a time in Unix seconds",
                match value {
                    Value::Text(text) => format!("\"{text}\""),
                    other => cell(&typed(other)),
                }
            ));
            Json::Null
        }
    }
}

/// A GUID stored as its 16 bytes (the first three fields little-endian), in the usual form;
/// nothing for NULL or, where `zero_is_none`, the all-zero GUID (no parent).
fn guid(name: &str, value: &Value, zero_is_none: bool, problems: &mut Vec<String>) -> Json {
    match value {
        Value::Blob(bytes) if bytes.len() == 16 => {
            if zero_is_none && bytes.iter().all(|b| *b == 0) {
                return Json::Null;
            }
            let bytes: &[u8; 16] = bytes[..].try_into().expect("16 bytes");
            json!(crate::srum::guid(bytes))
        }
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

/// A payload column as text: a BLOB of UTF-8 text (as Windows writes them) or text; another BLOB
/// stays hexadecimal, named in `problems`.
fn payload_text(name: &str, value: &Value, problems: &mut Vec<String>) -> Option<String> {
    match value {
        Value::Null => None,
        Value::Text(text) => Some(text.clone()),
        Value::Blob(bytes) => match std::str::from_utf8(bytes) {
            Ok(text) => Some(text.to_string()),
            Err(_) => {
                problems.push(format!("{name}: not UTF-8 text; kept as hexadecimal"));
                Some(hex(bytes))
            }
        },
        other => Some(cell(&typed(other))),
    }
}

/// The JSON a payload holds, when it holds JSON (settings payloads are base64 text instead).
fn payload_json(name: &str, text: &str, problems: &mut Vec<String>) -> Option<Json> {
    let trimmed = text.trim_start();
    if !trimmed.starts_with(['{', '[']) {
        return None;
    }
    match serde_json::from_str::<Json>(text) {
        Ok(json) => Some(json),
        Err(e) => {
            problems.push(format!("{name}: not valid JSON ({e})"));
            None
        }
    }
}

/// A field of a JSON payload: text as text, numbers as numbers, nothing when absent or empty.
fn field(json: Option<&Json>, key: &str) -> Json {
    match json.and_then(|json| json.get(key)) {
        None | Some(Json::Null) => Json::Null,
        Some(Json::String(text)) if text.is_empty() => Json::Null,
        Some(Json::String(text)) => json!(text),
        Some(Json::Number(n)) => Json::Number(n.clone()),
        Some(other) => json!(other.to_string()),
    }
}

/// The application of an activity: from its `AppId` list, the first entry with an application,
/// by platform: the package identity, then the executable, Win32 and UWP names.
const APP_PLATFORMS: [&str; 5] = [
    "packageId",
    "x_exe_path",
    "windows_win32",
    "windows_universal",
    "alternateId",
];

/// `AppId`'s entries: (platform, application).
fn app_entries(raw: &str, problems: &mut Vec<String>) -> Vec<(String, String)> {
    match serde_json::from_str::<Json>(raw) {
        Ok(Json::Array(entries)) => entries
            .iter()
            .map(|entry| {
                let text = |key: &str| {
                    entry
                        .get(key)
                        .and_then(Json::as_str)
                        .unwrap_or_default()
                        .to_string()
                };
                (text("platform"), text("application"))
            })
            .collect(),
        _ => {
            problems.push("AppId: not a JSON list of applications".into());
            Vec::new()
        }
    }
}

fn primary_app(entries: &[(String, String)]) -> Option<&(String, String)> {
    APP_PLATFORMS
        .iter()
        .find_map(|platform| {
            entries
                .iter()
                .find(|(p, app)| p.eq_ignore_ascii_case(platform) && !app.is_empty())
        })
        .or_else(|| entries.iter().find(|(_, app)| !app.is_empty()))
}

/// The text of a `ClipboardPayload`: its entries' base64 content in a text format, decoded.
fn clipboard_text(raw: &str, problems: &mut Vec<String>) -> Option<String> {
    let entries = match serde_json::from_str::<Json>(raw) {
        Ok(Json::Array(entries)) => entries,
        _ => {
            problems.push("ClipboardPayload: not a JSON list".into());
            return None;
        }
    };
    let mut texts = Vec::new();
    for entry in &entries {
        let format = entry
            .get("formatName")
            .and_then(Json::as_str)
            .unwrap_or_default();
        let Some(content) = entry.get("content").and_then(Json::as_str) else {
            continue;
        };
        if !format.to_ascii_lowercase().contains("text") {
            continue;
        }
        match base64_decode(content) {
            Some(bytes) => {
                let unicode = [
                    "UnicodeText",
                    "CF_UNICODETEXT",
                    "Unicode Text",
                    "text/unicode",
                ]
                .iter()
                .any(|name| format.eq_ignore_ascii_case(name));
                if let Some(text) = decoded_text(&bytes, unicode, problems) {
                    texts.push(text);
                }
            }
            None => problems.push(format!(
                "ClipboardPayload: the {format} content is not base64"
            )),
        }
    }
    (!texts.is_empty()).then(|| texts.join("\n"))
}

/// Honor the clipboard format and BOM before guessing the encoding. Some
/// Japanese UTF-16LE strings also decode as printable ASCII (`あいうえお`).
fn decoded_text(bytes: &[u8], unicode: bool, problems: &mut Vec<String>) -> Option<String> {
    let utf16 = unicode || bytes.starts_with(&[0xff, 0xfe]);
    if !utf16 && let Ok(text) = std::str::from_utf8(bytes) {
        let text = text.trim_end_matches('\0');
        if !text.contains('\0') {
            return Some(text.trim_start_matches('\u{feff}').to_string());
        }
    }
    let bytes = bytes.strip_prefix(&[0xff, 0xfe]).unwrap_or(bytes);
    let (pairs, extra) = bytes.as_chunks::<2>();
    if extra.is_empty() {
        let units = pairs.iter().copied().map(u16::from_le_bytes);
        if let Ok(text) = char::decode_utf16(units).collect::<Result<String, _>>() {
            return Some(text.trim_end_matches('\0').to_string());
        }
    }
    problems.push("ClipboardPayload: invalid text encoding. See the original payload".into());
    None
}

/// Standard Base64, with optional canonical padding and ASCII whitespace.
fn base64_decode(text: &str) -> Option<Vec<u8>> {
    use base64::{
        Engine as _,
        engine::general_purpose::{STANDARD, STANDARD_NO_PAD},
    };
    let bytes: Vec<u8> = text.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if bytes.ends_with(b"=") {
        STANDARD.decode(&bytes).ok()
    } else {
        STANDARD_NO_PAD.decode(&bytes).ok()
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

    /// The CSV row: package rows as `platform: name` joined with ` | `, other columns as JSON.
    fn cells(&self) -> Vec<String> {
        self.columns
            .iter()
            .map(|(name, value)| match (name.as_str(), value) {
                ("PackageIDs", Json::Array(packages)) => packages
                    .iter()
                    .map(|package| {
                        let platform = package["Platform"].as_str().unwrap_or_default();
                        match package["PackageName"].as_str().unwrap_or_default() {
                            "" => platform.to_string(),
                            name => format!("{platform}: {name}"),
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" | "),
                ("OtherColumns", Json::Object(_)) => value.to_string(),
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
    packages: &Packages,
    recovery: Option<&Recovery<'_>>,
) -> Record {
    let mut problems: Vec<String> = Vec::new();
    let get = |name: &str| columns.get(values, name);
    let operation = kind == Kind::Operation;
    let state = recovery.map_or(RowState::Live, |r| RowState::recovered(r.record));
    let mut record = Record {
        kind,
        state,
        columns: Vec::with_capacity(CSV_HEADER.len()),
    };

    // Payloads first: several columns come from them
    let payload = payload_text("Payload", get("Payload"), &mut problems);
    let payload_json = payload
        .as_deref()
        .and_then(|text| payload_json("Payload", text, &mut problems));
    let clipboard = payload_text("ClipboardPayload", get("ClipboardPayload"), &mut problems);
    let clipboard_text = clipboard
        .as_deref()
        .filter(|text| !text.trim().is_empty())
        .and_then(|text| clipboard_text(text, &mut problems));
    let original = payload_text("OriginalPayload", get("OriginalPayload"), &mut problems);
    let app_id = payload_text("AppId", get("AppId"), &mut problems);
    let apps = app_id
        .as_deref()
        .filter(|text| !text.is_empty())
        .map(|text| app_entries(text, &mut problems))
        .unwrap_or_default();
    let app = primary_app(&apps);
    let activity_type = get("ActivityType").as_integer();

    record.push("SourceFile", json!(source.shown));
    record.push(
        "User",
        source.user.as_deref().map_or(Json::Null, |u| json!(u)),
    );
    record.push(
        "UserSource",
        source.user_source.map_or(Json::Null, |s| json!(s)),
    );
    record.push(
        "AccountFolder",
        source.account.as_deref().map_or(Json::Null, |a| json!(a)),
    );
    record.push("RecordType", json!(kind.table()));
    record.push("Status", json!(state.label()));
    record.push(
        "StartTime",
        unix_time("StartTime", get("StartTime"), &mut problems),
    );
    record.push(
        "EndTime",
        unix_time("EndTime", get("EndTime"), &mut problems),
    );
    record.push(
        "ActiveDurationSeconds",
        field(payload_json.as_ref(), "activeDurationSeconds"),
    );
    record.push("ActivityType", integer(get("ActivityType")));
    record.push(
        "ActivityTypeName",
        activity_type
            .and_then(activity_type_name)
            .map_or(Json::Null, |name| json!(name)),
    );
    record.push("App", app.map_or(Json::Null, |(_, app)| json!(app)));
    record.push(
        "AppPlatform",
        app.map_or(Json::Null, |(platform, _)| json!(platform)),
    );
    record.push(
        "AppPath",
        app.and_then(|(_, app)| registry::ntuser::user_assist_path(app))
            .map_or(Json::Null, |path| json!(path)),
    );
    record.push(
        "AppDisplayName",
        field(payload_json.as_ref(), "appDisplayName"),
    );
    record.push("DisplayText", field(payload_json.as_ref(), "displayText"));
    record.push("Description", field(payload_json.as_ref(), "description"));
    record.push("ContentURI", field(payload_json.as_ref(), "contentUri"));
    record.push("PayloadType", field(payload_json.as_ref(), "type"));
    record.push("UserTimezone", field(payload_json.as_ref(), "userTimezone"));
    record.push(
        "ClipboardText",
        clipboard_text.map_or(Json::Null, |text| json!(text)),
    );
    record.push("Group", text(get("Group")));
    record.push("Tag", text(get("Tag")));
    record.push("ActivityStatus", integer(get("ActivityStatus")));
    record.push(
        "ActivityStatusName",
        get("ActivityStatus")
            .as_integer()
            .and_then(status_name)
            .map_or(Json::Null, |name| json!(name)),
    );
    record.push("OperationType", integer(get("OperationType")));
    record.push(
        "OperationTypeName",
        get("OperationType")
            .as_integer()
            .and_then(status_name)
            .map_or(Json::Null, |name| json!(name)),
    );
    record.push(
        "OperationOrder",
        if operation {
            // The INTEGER PRIMARY KEY: a recovered record whose cell start was overwritten has
            // no rowid, not 0
            match recovery {
                Some(r) => r.record.rowid.map_or(Json::Null, |id| json!(id)),
                None => integer(get("OperationOrder")),
            }
        } else {
            Json::Null
        },
    );
    record.push("IsLocalOnly", integer(get("IsLocalOnly")));
    record.push(
        "CreatedInCloud",
        unix_time("CreatedInCloud", get("CreatedInCloud"), &mut problems),
    );
    record.push("PlatformDeviceID", text(get("PlatformDeviceId")));
    for name in [
        "LastModifiedTime",
        "LastModifiedOnClient",
        "OriginalLastModifiedOnClient",
        "ExpirationTime",
        "LocalExpirationTime",
        "CreatedTime",
        "OperationExpirationTime",
    ] {
        let value = unix_time(name, get(name), &mut problems);
        record.push(name, value);
    }
    record.push("ID", guid("Id", get("Id"), false, &mut problems));
    record.push(
        "ParentActivityID",
        guid(
            "ParentActivityId",
            get("ParentActivityId"),
            true,
            &mut problems,
        ),
    );
    record.push("AppActivityID", text(get("AppActivityId")));
    record.push("GroupAppActivityID", text(get("GroupAppActivityId")));
    record.push("MatchID", text(get("MatchId")));
    record.push("EnterpriseID", text(get("EnterpriseId")));
    record.push("PackageIDHash", text(get("PackageIdHash")));
    record.push("Priority", integer(get("Priority")));
    record.push("ETag", integer(get("ETag")));
    record.push("UserActionState", integer(get("UserActionState")));
    record.push("IsRead", integer(get("IsRead")));
    record.push("AppID", app_id.map_or(Json::Null, |text| json!(text)));
    // The package table reflects a different database state for these frames.
    let package_list = if state.uncertain() {
        None
    } else {
        blob(get("Id")).and_then(|id| packages.get(id))
    };
    record.push(
        "PackageIDs",
        match package_list {
            Some(list) if !list.is_empty() => Json::Array(
                list.iter()
                    .map(|package| {
                        json!({
                            "Platform": package.platform,
                            "PackageName": package.name,
                            "ExpirationTime": package.expiration,
                        })
                    })
                    .collect(),
            ),
            _ => Json::Null,
        },
    );
    record.push("Payload", payload.map_or(Json::Null, |text| json!(text)));
    record.push(
        "ClipboardPayload",
        clipboard.map_or(Json::Null, |text| json!(text)),
    );
    record.push(
        "OriginalPayload",
        original.map_or(Json::Null, |text| json!(text)),
    );
    let mut other = Map::new();
    for (name, value) in columns.names.iter().zip(values) {
        if INTERPRETED_COLUMNS
            .iter()
            .any(|known| known.eq_ignore_ascii_case(name))
            || matches!(value, Value::Null)
            || matches!(value, Value::Text(text) if text.is_empty())
        {
            continue;
        }
        other.insert(name.clone(), typed(value));
    }
    record.push(
        "OtherColumns",
        if other.is_empty() {
            Json::Null
        } else {
            Json::Object(other)
        },
    );
    match recovery {
        Some(recovery) => {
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
            record.push(
                "Confidence",
                json!(crate::browser::confidence(provenance.confidence)),
            );
            record.push(
                "RecoveredFrom",
                json!(crate::browser::recovered_from(&provenance)),
            );
            record.push(
                "LostColumns",
                if recovery.lost.is_empty() {
                    Json::Null
                } else {
                    json!(recovery.lost)
                },
            );
        }
        None => {
            record.push("Confidence", Json::Null);
            record.push("RecoveredFrom", Json::Null);
            record.push("LostColumns", Json::Null);
        }
    }
    record.push(
        "Problems",
        if problems.is_empty() {
            Json::Null
        } else {
            json!(problems.join("; "))
        },
    );
    debug_assert_eq!(record.columns.len(), CSV_HEADER.len());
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
    fn new(out: Box<dyn Write>, output_type: ActivitiesCacheOutputType) -> io::Result<Self> {
        Ok(match output_type {
            ActivitiesCacheOutputType::Csv => {
                let mut csv = csv::Writer::from_writer(out);
                csv.write_record(crate::output_schema::headers(CSV_HEADER.iter().copied())?)?;
                Records::Csv(Box::new(csv))
            }
            ActivitiesCacheOutputType::Json => Records::Json(out, true),
            ActivitiesCacheOutputType::Jsonl => Records::Json(out, false),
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
pub fn run(opts: &ActivitiesCacheOptions) -> i32 {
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
                        "No Windows Timeline databases (ActivitiesCache.db) were found in {}",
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
            "Windows Timeline databases: ",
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
                let mut account = source
                    .account
                    .clone()
                    .unwrap_or_else(|| "(no account folder)".into());
                if let Some(user) = &source.user {
                    account.push_str(&format!(" (user {user})"));
                }
                stats.accounts.insert(account);
                stats.problems += parsed.problems.len();
                for problem in &parsed.problems {
                    report(
                        bar.as_ref(),
                        &mut printed,
                        &format!("{}: {problem}", source.shown),
                    );
                }
            }
            Err(Skip::NotTimeline(why)) => {
                stats.not_timeline += 1;
                report(
                    bar.as_ref(),
                    &mut printed,
                    &format!(
                        "Not read as a Windows Timeline database: {}: {why}",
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
        let total = stats.activities
            + stats.operations
            + stats.deleted_activities
            + stats.deleted_operations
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
    if stats.not_timeline > 0 {
        p_label(
            no_color,
            "Not Windows Timeline databases: ",
            &fmt_num(stats.not_timeline),
        );
    }
    if stats.unreadable > 0 {
        p_label(no_color, "Could not read: ", &fmt_num(stats.unreadable));
    }
    if !stats.accounts.is_empty() {
        p_label(
            no_color,
            "Accounts: ",
            &stats
                .accounts
                .iter()
                .cloned()
                .collect::<Vec<_>>()
                .join(", "),
        );
    }
    p_label(no_color, "Activities: ", &fmt_num(stats.activities));
    p_label(
        no_color,
        "Pending operations (ActivityOperation): ",
        &fmt_num(stats.operations),
    );
    if stats.deleted_activities + stats.deleted_operations > 0 {
        p_label(
            no_color,
            "Deleted rows recovered (activities / operations): ",
            &format!(
                "{} / {}",
                fmt_num(stats.deleted_activities),
                fmt_num(stats.deleted_operations)
            ),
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
    if !stats.types.is_empty() {
        p_label(
            no_color,
            "Activity types: ",
            &stats
                .types
                .iter()
                .map(|(kind, n)| format!("{kind} {}", fmt_num(*n)))
                .collect::<Vec<_>>()
                .join(", "),
        );
    }
    if stats.local_only > 0 {
        p_label(
            no_color,
            "Local only (IsLocalOnly = 1): ",
            &fmt_num(stats.local_only),
        );
    }
    if stats.created_in_cloud > 0 {
        p_label(
            no_color,
            "Created in the cloud (CreatedInCloud set): ",
            &fmt_num(stats.created_in_cloud),
        );
    }
    if !stats.devices.is_empty() {
        p_label(
            no_color,
            "Device IDs (PlatformDeviceId): ",
            &fmt_num(stats.devices.len()),
        );
    }
    if let (Some(first), Some(last)) = (&stats.first, &stats.last) {
        p_label(no_color, "Start times: ", &format!("{first} to {last}"));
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
    fn user_and_account_come_from_the_folders_windows_keeps_the_database_in() {
        let layout =
            parts("C/Users/zach/AppData/Local/ConnectedDevicesPlatform/L.zach/ActivitiesCache.db");
        assert_eq!(profile_user(&layout).as_deref(), Some("zach"));
        assert_eq!(account_folder(&layout).as_deref(), Some("L.zach"));
        let case =
            parts("users/Ann/appdata/local/connecteddevicesplatform/AAD.1234/ActivitiesCache.db");
        assert_eq!(profile_user(&case).as_deref(), Some("Ann"));
        assert_eq!(account_folder(&case).as_deref(), Some("AAD.1234"));
        // Another layout names no profile
        for path in [
            "museum/Win10/ActivitiesCache.db",
            "AppData/Local/ConnectedDevicesPlatform/L.x/ActivitiesCache.db",
            "ActivitiesCache.db",
        ] {
            assert_eq!(profile_user(&parts(path)), None, "{path}");
        }
        assert_eq!(
            account_folder(&parts("museum/Win10/ActivitiesCache.db")),
            None
        );
        assert_eq!(local_account("L.zach"), Some("zach"));
        assert_eq!(local_account("L."), None);
        assert_eq!(local_account("AAD.1234"), None);
        assert_eq!(local_account("e6f0b1c2d3a4b5c6"), None);
    }

    #[test]
    fn times_are_unix_seconds_and_zero_is_unset() {
        let mut problems = Vec::new();
        assert_eq!(
            unix_time("StartTime", &Value::Integer(1_646_930_066), &mut problems),
            json!("2022-03-10T16:34:26Z")
        );
        assert_eq!(
            unix_time("EndTime", &Value::Integer(0), &mut problems),
            Json::Null
        );
        assert_eq!(
            unix_time("EndTime", &Value::Null, &mut problems),
            Json::Null
        );
        assert!(problems.is_empty());
        // Milliseconds, negative and text values are no times: nothing is invented
        assert_eq!(
            unix_time(
                "CreatedTime",
                &Value::Integer(1_646_930_066_000_000),
                &mut problems
            ),
            Json::Null
        );
        assert_eq!(
            unix_time("CreatedTime", &Value::Integer(-5), &mut problems),
            Json::Null
        );
        assert_eq!(
            unix_time("CreatedTime", &Value::Text("2022".into()), &mut problems),
            Json::Null
        );
        assert_eq!(problems.len(), 3);
        assert!(problems[1].contains("-5 is not a time"), "{problems:?}");
    }

    #[test]
    fn guids_are_read_as_windows_stores_them() {
        let mut problems = Vec::new();
        let bytes: Vec<u8> = (0u8..16).collect();
        assert_eq!(
            guid("Id", &Value::Blob(bytes), false, &mut problems),
            json!("{03020100-0504-0706-0809-0A0B0C0D0E0F}")
        );
        assert_eq!(
            guid(
                "ParentActivityId",
                &Value::Blob(vec![0; 16]),
                true,
                &mut problems
            ),
            Json::Null
        );
        assert_eq!(
            guid("Id", &Value::Blob(vec![0xAB; 3]), false, &mut problems),
            json!("ABABAB")
        );
        assert_eq!(problems.len(), 1);
    }

    #[test]
    fn base64_and_clipboard_text() {
        assert_eq!(base64_decode("aGVsbG8=").as_deref(), Some(&b"hello"[..]));
        assert_eq!(base64_decode("aGVsbG8").as_deref(), Some(&b"hello"[..]));
        assert_eq!(base64_decode("").as_deref(), Some(&b""[..]));
        assert_eq!(base64_decode("a$=="), None);
        assert_eq!(base64_decode("aG=Vs"), None);
        for malformed in ["A", "QQ=", "QQ===", "AAAA=", "AB==", "=="] {
            assert_eq!(base64_decode(malformed), None, "{malformed}");
        }
        assert_eq!(base64_decode(" Q Q =\n="), Some(vec![b'A']));
        let mut problems = Vec::new();
        assert_eq!(
            clipboard_text(
                r#"[{"content":"aGVsbG8gd29ybGQ=","formatName":"Text"}]"#,
                &mut problems
            )
            .as_deref(),
            Some("hello world")
        );
        // UTF-16LE text
        assert_eq!(
            clipboard_text(
                r#"[{"content":"aABpAA==","formatName":"Text"}]"#,
                &mut problems
            )
            .as_deref(),
            Some("hi")
        );
        // All these UTF-16LE code units are also valid ASCII.
        assert_eq!(
            clipboard_text(
                r#"[{"content":"QjBEMEYwSDBKMA==","formatName":"UnicodeText"}]"#,
                &mut problems
            )
            .as_deref(),
            Some("あいうえお")
        );
        assert_eq!(
            decoded_text(&[0xff, 0xfe, 0x42, 0x30, 0, 0], false, &mut problems).as_deref(),
            Some("あ")
        );
        assert!(problems.is_empty());
        assert_eq!(decoded_text(b"A", true, &mut problems), None);
        assert_eq!(problems.len(), 1);
        problems.clear();
        // Other formats are left in the raw payload
        assert_eq!(
            clipboard_text(
                r#"[{"content":"AAEC","formatName":"Bitmap"}]"#,
                &mut problems
            ),
            None
        );
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(clipboard_text("not json", &mut problems), None);
        assert_eq!(problems.len(), 1);
    }

    #[test]
    fn the_application_is_chosen_by_platform() {
        let mut problems = Vec::new();
        let entries = app_entries(
            r#"[{"application":"Microsoft.Default.Input","platform":"data_boundary"},{"application":"","platform":"packageId"},{"application":"","platform":"alternateId"}]"#,
            &mut problems,
        );
        assert_eq!(
            primary_app(&entries),
            Some(&(
                "data_boundary".to_string(),
                "Microsoft.Default.Input".to_string()
            ))
        );
        let entries = app_entries(
            r#"[{"application":"{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\\WindowsPowerShell\\v1.0\\powershell.exe","platform":"windows_win32"},{"application":"{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\\WindowsPowerShell\\v1.0\\powershell.exe","platform":"packageId"}]"#,
            &mut problems,
        );
        let (platform, app) = primary_app(&entries).unwrap();
        assert_eq!(platform, "packageId");
        assert_eq!(
            registry::ntuser::user_assist_path(app).as_deref(),
            Some(r"%windir%\system32\WindowsPowerShell\v1.0\powershell.exe")
        );
        assert!(problems.is_empty());
        assert!(app_entries("{}", &mut problems).is_empty());
        assert_eq!(problems.len(), 1);
    }

    #[test]
    fn known_types_and_statuses_are_named_and_others_keep_their_number() {
        assert_eq!(activity_type_name(5), Some("Open"));
        assert_eq!(activity_type_name(6), Some("AppInUse"));
        assert_eq!(activity_type_name(10), Some("Clipboard"));
        assert_eq!(activity_type_name(16), Some("CopyPaste"));
        assert_eq!(activity_type_name(2), None);
        assert_eq!(status_name(3), Some("Deleted"));
        assert_eq!(status_name(9), None);
    }

    #[test]
    fn the_header_has_the_record_columns_and_no_collisions() {
        let labels = crate::output_schema::headers(CSV_HEADER.iter().copied()).unwrap();
        assert_eq!(labels.len(), CSV_HEADER.len());
        assert!(labels.contains(&"PackageID-Hash".to_string()), "{labels:?}");
        assert!(labels.contains(&"ContentURI".to_string()));
        assert!(labels.contains(&"ETag".to_string()));
    }
}
