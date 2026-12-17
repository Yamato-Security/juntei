// Copyright (C) 2026 Shirofune Security Co., Ltd.
// SPDX-License-Identifier: RPL-1.5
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

//! `parse-sqlite windows-search`: the SQLite index of Windows 11 22H2 and later.
//!
//! Windows 11 22H2 split the ESE `Windows.edb` into SQLite databases beside each other:
//!
//! - `Windows.db` holds the property store as `SystemIndex_1_PropertyStore (WorkId, ColumnId,
//!   Value)`, a `WITHOUT ROWID` table with one row per stored value. `ColumnId` names a row of
//!   `SystemIndex_1_PropertyStore_Metadata`, whose `UniqueKey` is the ESE column name of the
//!   property (`4447-System_ItemPathDisplay`) and whose `VariantType` is its `VARTYPE`.
//! - `Windows-gather.db` holds the gatherer tables of the ESE index, `SystemIndex_Gthr` and
//!   `SystemIndex_GthrPth`. Their primary key uses the collation
//!   `UNICODE_en-US_LINGUISTIC_IGNORECASE`, which a page-level reader does not need.
//! - `Windows-usn.db`, beside them, is found and not read.
//!
//! Each database is read with its `-wal` file when one is beside it, as SQLite would read the
//! pair, without writing to either. Values are decoded by their variant type, FILETIMEs
//! little-endian, also in the gatherer (the ESE gatherer stores them big-endian); the 64-bit
//! integers the schema types the activity history's start and end with are FILETIMEs too, as the
//! ESE reader reads them.

use super::{
    ESE_SIGNATURE, Gather, Item, Parsed, Property, PropertyKind, Records, SQLITE_SIGNATURE, Schema,
    Scopes, Skip, Source, Stats, hex, is_time_property, open, property_name, stored_time,
    unset_placeholder, utf16_strings, write_item,
};
use browser_sqlite::{Database, Table, TableKind, Value};
use serde_json::{Value as Json, json};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

// VARTYPE values (MS-OAUT 2.2.7) that the index's metadata names.
const VT_EMPTY: i64 = 0;
const VT_NULL: i64 = 1;
const VT_I2: i64 = 2;
const VT_I4: i64 = 3;
const VT_R4: i64 = 4;
const VT_R8: i64 = 5;
const VT_CY: i64 = 6;
const VT_DATE: i64 = 7;
const VT_BSTR: i64 = 8;
const VT_ERROR: i64 = 10;
const VT_BOOL: i64 = 11;
const VT_VARIANT: i64 = 12;
const VT_DECIMAL: i64 = 14;
const VT_I1: i64 = 16;
const VT_UI1: i64 = 17;
const VT_UI2: i64 = 18;
const VT_UI4: i64 = 19;
const VT_I8: i64 = 20;
const VT_UI8: i64 = 21;
const VT_INT: i64 = 22;
const VT_UINT: i64 = 23;
const VT_LPSTR: i64 = 30;
const VT_LPWSTR: i64 = 31;
const VT_FILETIME: i64 = 64;
const VT_BLOB: i64 = 65;
const VT_STREAM: i64 = 66;
const VT_STORAGE: i64 = 67;
const VT_CLSID: i64 = 72;
const VT_VECTOR: i64 = 0x1000;
const VT_TYPEMASK: i64 = 0x0FFF;

const GATHER_TABLE: &str = "SystemIndex_Gthr";
const SCOPE_TABLE: &str = "SystemIndex_GthrPth";

// --- inputs -------------------------------------------------------------------------------------

/// Which database of the index a file is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Role {
    /// `Windows.db`: the property store.
    Store,
    /// `Windows-gather.db`: the gatherer tables.
    Gather,
    /// `Windows-usn.db`: found and counted, not read.
    Usn,
}

impl Role {
    const ALL: [Role; 3] = [Role::Store, Role::Gather, Role::Usn];

    /// The role of a database `-d` finds by its name (case ignored).
    pub(super) fn of_name(name: &str) -> Option<Role> {
        Role::ALL
            .into_iter()
            .find(|role| name.eq_ignore_ascii_case(&format!("Windows{}", role.suffix())))
    }

    /// What follows the index's name (`Windows`) in the file name.
    fn suffix(self) -> &'static str {
        match self {
            Role::Store => ".db",
            Role::Gather => "-gather.db",
            Role::Usn => "-usn.db",
        }
    }
}

/// The SQLite databases of one index: those of one folder found with `-d`, or a file given with
/// `-f` and the databases named like it beside it (`Windows.db` with `Windows-gather.db`, or a
/// renamed `Host-Windows.db` with `Host-Windows-gather.db`).
#[derive(Default)]
pub(super) struct Pair {
    store: Option<Source>,
    gather: Option<Source>,
    usn: Option<Source>,
}

impl Pair {
    pub(super) fn set(&mut self, role: Role, source: Source) {
        *self.slot(role) = Some(source);
    }

    fn slot(&mut self, role: Role) -> &mut Option<Source> {
        match role {
            Role::Store => &mut self.store,
            Role::Gather => &mut self.gather,
            Role::Usn => &mut self.usn,
        }
    }

    /// The index of a file given with `-f`: its role from the end of its name (a name that
    /// ends otherwise is a property store), the other databases from beside it.
    pub(super) fn given(path: &Path) -> Self {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        let lower = name.to_ascii_lowercase();
        // `Role::Store`'s suffix last: every name of the index ends with `.db`.
        let found = [Role::Gather, Role::Usn, Role::Store]
            .into_iter()
            .find(|role| lower.ends_with(role.suffix()) && lower.len() > role.suffix().len());
        let mut pair = Pair::default();
        pair.set(
            found.unwrap_or(Role::Store),
            Source::given(path.to_path_buf()),
        );
        if let Some(role) = found {
            let base = &name[..name.len() - role.suffix().len()];
            for other in Role::ALL.into_iter().filter(|other| *other != role) {
                if let Some(sibling) = beside(path, &format!("{base}{}", other.suffix())) {
                    pair.set(other, Source::given(sibling));
                }
            }
        }
        pair
    }

    /// The databases found, property store first.
    pub(super) fn files(&self) -> Vec<&Source> {
        [&self.store, &self.gather, &self.usn]
            .into_iter()
            .flatten()
            .collect()
    }

    /// Every file read: the databases and their write-ahead logs.
    pub(super) fn read_paths(&self) -> Vec<PathBuf> {
        self.files()
            .into_iter()
            .flat_map(|source| {
                std::iter::once(source.path.clone())
                    .chain(crate::browser::companion(&source.path, "-wal"))
            })
            .collect()
    }

    /// The folder of the databases as shown (`ProgramData/…/Windows`), empty for a file given
    /// with `-f`: what the index's messages are prefixed with, each naming its file.
    pub(super) fn folder(&self) -> String {
        self.files()
            .first()
            .and_then(|source| source.shown.rsplit_once('/'))
            .map(|(folder, _)| folder.to_string())
            .unwrap_or_default()
    }

    /// The databases for messages: `Windows.db, Windows-gather.db`.
    pub(super) fn shown_files(&self) -> String {
        self.files()
            .iter()
            .map(|source| source.shown.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// The file named `wanted` (case ignored) in the folder of `path`, under its name on disk. An
/// exact match wins over one that differs only in case. The folder is listed even when the exact
/// name opens, because a case-insensitive file system (Windows, macOS) opens `wanted` under any
/// spelling and the reported name would then not be the file's.
fn beside(path: &Path, wanted: &str) -> Option<PathBuf> {
    let directory = match path.parent() {
        Some(d) if !d.as_os_str().is_empty() => d,
        _ => Path::new("."),
    };
    let Ok(entries) = directory.read_dir() else {
        let exact = path.with_file_name(wanted);
        return exact.is_file().then_some(exact);
    };
    let mut other_case = None;
    for entry in entries.flatten() {
        let name = entry.file_name();
        let shown = name.to_string_lossy();
        if !shown.eq_ignore_ascii_case(wanted) || !entry.path().is_file() {
            continue;
        }
        if shown == wanted {
            return Some(path.with_file_name(name));
        }
        other_case.get_or_insert(name);
    }
    other_case.map(|name| path.with_file_name(name))
}

// --- reading ------------------------------------------------------------------------------------

/// A database file and its write-ahead log, kept mapped while the database borrows them.
struct Loaded {
    data: super::Mapped,
    wal: Option<super::Mapped>,
}

/// Map a database and its `-wal` file. A log that can't be read is reported and left out, as
/// SQLite leaves out a log it can't use; an empty one is no log.
fn load(source: &Source, problems: &mut Vec<String>) -> Result<Loaded, Skip> {
    let data = open(&source.path)?;
    let bytes = data.bytes();
    if !bytes.starts_with(SQLITE_SIGNATURE) {
        if bytes.len() >= 8 && bytes[4..8] == ESE_SIGNATURE {
            return Err(Skip::Ese);
        }
        return Err(Skip::NotIndex(
            "not an SQLite database (no SQLite signature)".into(),
        ));
    }
    let wal = match crate::browser::companion(&source.path, "-wal") {
        Some(path) => match open(&path) {
            Ok(wal) => Some(wal),
            Err(Skip::NotIndex(_)) => None,
            Err(Skip::Unreadable(why)) => {
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                problems.push(format!(
                    "{name}: could not be read, the database is read without it: {why}"
                ));
                None
            }
            Err(_) => None,
        },
        None => None,
    };
    Ok(Loaded { data, wal })
}

impl Loaded {
    fn database(&self) -> Result<Database<'_>, Skip> {
        let wal = self.wal.as_ref().map_or(&[][..], super::Mapped::bytes);
        Database::open_with_wal(self.data.bytes(), wal).map_err(|e| Skip::NotIndex(e.to_string()))
    }
}

/// The database's own problems and what its log left unapplied, named after the file.
fn database_problems(source: &Source, db: &Database<'_>, problems: &mut Vec<String>) {
    let name = source.shown.rsplit('/').next().unwrap_or(&source.shown);
    problems.extend(db.problems.iter().map(|p| format!("{name}: {p}")));
    let Some(wal) = &db.wal else {
        if (db.header.write_version == 2 || db.header.read_version == 2)
            && crate::browser::companion(&source.path, "-wal").is_none()
        {
            problems.push(format!(
                "{name}-wal: missing. This database uses WAL mode. Changes since the last checkpoint may be absent"
            ));
        }
        return;
    };
    if wal.valid_frames < wal.total_frames {
        problems.push(format!(
            "{name}-wal: ignored {} of {} frames from the first checksum or salt mismatch. These may be stale or damaged",
            wal.total_frames - wal.valid_frames, wal.total_frames
        ));
    }
    if wal.valid_frames > wal.committed_frames {
        problems.push(format!(
            "{name}-wal: {} frames after the last commit (a transaction that never committed) are not applied",
            wal.valid_frames - wal.committed_frames
        ));
    }
}

/// The property store table (`SystemIndex_1_PropertyStore`) and its metadata table. Of several
/// catalogs, the lowest-numbered with metadata is read and the others are reported.
fn store_tables<'d>(
    db: &'d Database<'_>,
    file: &str,
    problems: &mut Vec<String>,
) -> Option<(&'d Table, &'d Table)> {
    let mut stores: Vec<(u64, &Table, &Table)> = db
        .tables
        .iter()
        .filter_map(|table| {
            let lower = table.name.to_ascii_lowercase();
            let number = lower
                .strip_prefix("systemindex_")?
                .strip_suffix("_propertystore")?;
            if number.is_empty() || !number.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            let metadata = db.table(&format!("{}_Metadata", table.name))?;
            Some((number.parse().ok()?, table, metadata))
        })
        .collect();
    stores.sort_by_key(|(number, _, _)| *number);
    let mut stores = stores.into_iter();
    let (_, store, metadata) = stores.next()?;
    for (_, other, _) in stores {
        problems.push(format!(
            "{file}: {} is not read: only the first catalog's property store ({}) is",
            other.name, store.name
        ));
    }
    Some((store, metadata))
}

/// Reads one index and writes its items. The property store is streamed in key order, which
/// keeps each item's values together; the gatherer tables, which are small, are kept in memory to
/// join against, as for the ESE index.
pub(super) fn parse(
    pair: &Pair,
    records: &mut Option<Records>,
    stats: &mut Stats,
) -> Result<Parsed, Skip> {
    let mut parsed = Parsed {
        schema: Some(Schema::Sqlite),
        ..Parsed::default()
    };
    let mut problems = Vec::new();
    let file_name = |source: Option<&Source>| {
        source.map_or_else(String::new, |source| {
            source
                .shown
                .rsplit('/')
                .next()
                .unwrap_or(&source.shown)
                .to_string()
        })
    };

    // Map what is there. Without a property store, or when it can't be read, the gatherer
    // database alone still gives each crawled item's path and time.
    let mut store_source = pair.store.as_ref();
    let mut gather_source = pair.gather.as_ref();
    if store_source.is_none() && gather_source.is_none() {
        return Err(Skip::NotIndex(
            "only Windows-usn.db was found; the indexed items are in Windows.db and Windows-gather.db"
                .into(),
        ));
    }
    let store_file = match store_source.map(|source| load(source, &mut problems)) {
        Some(Ok(loaded)) => Some(loaded),
        Some(Err(skip)) if gather_source.is_some() => {
            problems.push(format!(
                "{}: {}; the gatherer database is read alone",
                file_name(store_source),
                skip_reason(&skip)
            ));
            store_source = None;
            None
        }
        Some(Err(skip)) => return Err(skip),
        None => None,
    };
    let gather_file = match gather_source.map(|source| load(source, &mut problems)) {
        Some(Ok(loaded)) => Some(loaded),
        Some(Err(skip)) if store_file.is_some() => {
            problems.push(format!(
                "{}: {}; items have no gatherer record",
                file_name(gather_source),
                skip_reason(&skip)
            ));
            gather_source = None;
            None
        }
        Some(Err(skip)) => return Err(skip),
        None => None,
    };
    let store_db = match store_file.as_ref().map(Loaded::database) {
        Some(Ok(db)) => Some(db),
        Some(Err(skip)) if gather_file.is_some() => {
            problems.push(format!(
                "{}: {}; the gatherer database is read alone",
                file_name(store_source),
                skip_reason(&skip)
            ));
            store_source = None;
            None
        }
        Some(Err(skip)) => return Err(skip),
        None => None,
    };
    let gather_db = match gather_file.as_ref().map(Loaded::database) {
        Some(Ok(db)) => Some(db),
        Some(Err(skip)) if store_db.is_some() => {
            problems.push(format!(
                "{}: {}; items have no gatherer record",
                file_name(gather_source),
                skip_reason(&skip)
            ));
            gather_source = None;
            None
        }
        Some(Err(skip)) => return Err(skip),
        None => None,
    };
    for (source, db) in [(store_source, &store_db), (gather_source, &gather_db)] {
        if let (Some(source), Some(db)) = (source, db) {
            database_problems(source, db, &mut problems);
            parsed.with_wal += usize::from(db.wal.as_ref().is_some_and(|w| w.committed_frames > 0));
        }
    }

    // Which database holds what: a file named as the property store may be the gatherer's.
    let tables = store_db
        .as_ref()
        .and_then(|db| store_tables(db, &file_name(store_source), &mut problems));
    let gather_from = match (&gather_db, &store_db) {
        (Some(db), _) => Some((db, gather_source)),
        (None, Some(db)) if tables.is_none() && db.table(GATHER_TABLE).is_some() => {
            Some((db, store_source))
        }
        _ => None,
    };
    if tables.is_none() && gather_from.is_none_or(|(db, _)| db.table(GATHER_TABLE).is_none()) {
        let mut why = "no Windows Search property store (SystemIndex_1_PropertyStore) or gatherer table (SystemIndex_Gthr)".to_string();
        if !problems.is_empty() {
            why.push_str(". ");
            why.push_str(&problems.join(". "));
        }
        return Err(Skip::NotIndex(why));
    }
    if tables.is_some() && gather_from.is_none() {
        problems.push(format!(
            "{}: no gatherer database (Windows-gather.db) beside it: items have no gatherer record",
            file_name(store_source)
        ));
    }
    if store_db.is_some() && tables.is_none() && gather_db.is_some() {
        problems.push(format!(
            "{}: no Windows Search property store (SystemIndex_1_PropertyStore): only the gatherer's records are read",
            file_name(store_source)
        ));
    }
    let (scopes, mut gathers) = match gather_from {
        Some((db, source)) => {
            let name = file_name(source);
            (
                read_scopes(db, &name, &mut problems),
                read_gathers(db, &name, &mut problems),
            )
        }
        None => (Scopes::default(), HashMap::new()),
    };
    // `SourceFile`: the property store, or the gatherer database when it is read alone.
    let Some(shown) = store_source
        .filter(|_| tables.is_some())
        .or(gather_source)
        .or(store_source)
    else {
        unreachable!("a database was read")
    };

    if let (Some((store, metadata)), Some(db)) = (tables, &store_db) {
        let file = file_name(store_source);
        let metadata = read_metadata(db, metadata, &file, &mut problems);
        read_store(
            db,
            &file,
            store,
            &metadata,
            &mut gathers,
            &scopes,
            shown,
            records,
            stats,
            &mut problems,
        )?;
    }
    // Items the gatherer knows that have no property-store values.
    let mut rest: Vec<_> = gathers.into_iter().collect();
    rest.sort_by_key(|(id, _)| *id);
    for (document_id, gather) in rest {
        let item = Item {
            document_id,
            in_property_store: false,
            problems: gather.problems.clone(),
            gather: Some(gather),
            properties: Vec::new(),
        };
        write_item(records, shown, &item, &scopes, stats)?;
    }
    parsed.problems = problems;
    Ok(parsed)
}

fn skip_reason(skip: &Skip) -> String {
    match skip {
        Skip::Sqlite => "an SQLite database".into(),
        Skip::Ese => "an ESE database, not SQLite".into(),
        Skip::NotIndex(why) | Skip::Unreadable(why) => why.clone(),
    }
}

/// The rows of a table, each a value per declared column: a rowid table's rows, or a `WITHOUT
/// ROWID` table's entries put back in declared order (the record holds the primary key first).
enum Walk<'d> {
    Rows(browser_sqlite::Rows<'d>),
    Entries(browser_sqlite::IndexEntries<'d>, Vec<usize>),
}

impl Walk<'_> {
    fn problems(&self) -> &[String] {
        match self {
            Walk::Rows(rows) => rows.problems(),
            Walk::Entries(entries, _) => entries.problems(),
        }
    }
}

impl Iterator for Walk<'_> {
    type Item = Vec<Value>;

    fn next(&mut self) -> Option<Vec<Value>> {
        match self {
            Walk::Rows(rows) => rows.next().map(|row| row.values),
            Walk::Entries(entries, order) => entries.next().map(|entry| {
                let mut values = entry.values;
                order
                    .iter()
                    .map(|at| {
                        values
                            .get_mut(*at)
                            .map_or(Value::Null, |value| std::mem::replace(value, Value::Null))
                    })
                    .collect()
            }),
        }
    }
}

fn walk<'d>(db: &'d Database<'_>, table: &Table) -> Result<Walk<'d>, String> {
    match table.kind {
        TableKind::WithoutRowid => db
            .index_entries(&table.name)
            .map(|entries| Walk::Entries(entries, record_order(table)))
            .map_err(|e| e.to_string()),
        _ => db
            .rows(&table.name)
            .map(Walk::Rows)
            .map_err(|e| e.to_string()),
    }
}

/// WITHOUT ROWID stores the primary key first, including an inline column key.
fn record_order(table: &Table) -> Vec<usize> {
    let mut order = vec![usize::MAX; table.columns.len()];
    let mut next = 0;
    for name in primary_key_names(table.sql.as_deref().unwrap_or_default()) {
        if let Some(index) = column(table, &name)
            && order[index] == usize::MAX
        {
            order[index] = next;
            next += 1;
        }
    }
    for offset in &mut order {
        if *offset == usize::MAX {
            *offset = next;
            next += 1;
        }
    }
    order
}

/// Read the key columns from the table definition. The page reader exposes column
/// names but has no rowid alias to identify the key of a WITHOUT ROWID table.
/// Only look for PRIMARY KEY at declaration depth, excluding comments, quoted
/// identifiers and literal text in DEFAULT or CHECK expressions.
fn primary_key_names(sql: &str) -> Vec<String> {
    static TOKEN: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(
            r#"--[^\n]*|(?s:/\*.*?\*/)|"(?:[^"]|"")*"|'(?:[^']|'')*'|`(?:[^`]|``)*`|\[[^\]]*\]|[\w$]+|[(),]"#,
        ).expect("SQLite declaration token pattern")
    });
    let mut tokens = TOKEN
        .find_iter(sql)
        .map(|m| m.as_str())
        .filter(|s| !s.starts_with("--") && !s.starts_with("/*"))
        .peekable();
    let mut depth = 0usize;
    let mut first = None;
    while let Some(token) = tokens.next() {
        match token {
            "(" => depth += 1,
            ")" if depth <= 1 => break,
            ")" => depth -= 1,
            "," if depth == 1 => first = None,
            _ if depth == 1 => {
                first.get_or_insert(token);
                if token.eq_ignore_ascii_case("PRIMARY")
                    && tokens.peek().is_some_and(|t| t.eq_ignore_ascii_case("KEY"))
                {
                    tokens.next();
                    if tokens.next() != Some("(") {
                        return first.map(unquote).into_iter().collect();
                    }
                    // Each table-key term starts with a column identifier,
                    // optionally followed by a collation and sort order.
                    let mut names = Vec::new();
                    let mut start = true;
                    for t in tokens {
                        match t {
                            ")" => break,
                            "," => start = true,
                            _ if start => {
                                names.push(unquote(t));
                                start = false;
                            }
                            _ => {}
                        }
                    }
                    return names;
                }
            }
            _ => {}
        }
    }
    Vec::new()
}

fn unquote(token: &str) -> String {
    match token.as_bytes().first() {
        Some(b'[') => token[1..token.len() - 1].to_string(),
        Some(b'"' | b'\'' | b'`') => {
            let quote = &token[..1];
            token[1..token.len() - 1].replace(&quote.repeat(2), quote)
        }
        _ => token.to_string(),
    }
}

/// The index of the column named `name` (case ignored).
fn column(table: &Table, name: &str) -> Option<usize> {
    table
        .columns
        .iter()
        .position(|column| column.name.eq_ignore_ascii_case(name))
}

fn read_scopes(db: &Database<'_>, file: &str, problems: &mut Vec<String>) -> Scopes {
    let mut scopes = Scopes::default();
    let Some(table) = db.table(SCOPE_TABLE) else {
        problems.push(format!(
            "{file}: no {SCOPE_TABLE} table: gatherer paths cannot be rebuilt"
        ));
        return scopes;
    };
    let mut rows = match walk(db, table) {
        Ok(rows) => rows,
        Err(e) => {
            problems.push(format!("{file}: {SCOPE_TABLE}: {e}"));
            return scopes;
        }
    };
    let (scope, parent, name) = (
        column(table, "Scope"),
        column(table, "Parent"),
        column(table, "Name"),
    );
    for values in &mut rows {
        let get = |at: Option<usize>| at.and_then(|at| values.get(at));
        let scope = get(scope).and_then(Value::as_integer);
        let parent = get(parent).and_then(Value::as_integer);
        let name = get(name).and_then(Value::as_text);
        if let (Some(scope), Some(parent), Some(name)) = (scope, parent, name) {
            scopes.0.insert(scope, (parent, name.to_string()));
        }
    }
    problems.extend(
        rows.problems()
            .iter()
            .map(|problem| format!("{file}: {SCOPE_TABLE}: {problem}")),
    );
    scopes
}

/// A gatherer column's value. The column types keep the names of the ESE types they replaced:
/// `LONG_INTEGER` is ESE's signed 32-bit `Long`, which the ESE index shows negative where SQLite
/// stores the same 32 bits as an unsigned number; it is read signed, as in the ESE index.
fn gather_value(column: &browser_sqlite::Column, value: &Value) -> Json {
    match value {
        Value::Integer(n)
            if column.declared_type.eq_ignore_ascii_case("LONG_INTEGER")
                && (0..=i64::from(u32::MAX)).contains(n) =>
        {
            json!(i64::from(*n as u32 as i32))
        }
        other => storage_json(other),
    }
}

fn read_gathers(db: &Database<'_>, file: &str, problems: &mut Vec<String>) -> HashMap<i64, Gather> {
    let mut gathers = HashMap::new();
    let Some(table) = db.table(GATHER_TABLE) else {
        problems.push(format!(
            "{file}: no {GATHER_TABLE} table: items have no gatherer record"
        ));
        return gathers;
    };
    let mut rows = match walk(db, table) {
        Ok(rows) => rows,
        Err(e) => {
            problems.push(format!("{file}: {GATHER_TABLE}: {e}"));
            return gathers;
        }
    };
    let document = column(table, "DocumentID");
    for values in &mut rows {
        let Some(document_id) = document
            .and_then(|at| values.get(at))
            .and_then(Value::as_integer)
        else {
            problems.push(format!(
                "{file}: {GATHER_TABLE}: a row without a DocumentID"
            ));
            continue;
        };
        let mut gather = Gather::default();
        for (column, value) in table.columns.iter().zip(&values) {
            if matches!(value, Value::Null) {
                continue;
            }
            let name = column.name.as_str();
            let json = match value {
                Value::Blob(bytes) if name.eq_ignore_ascii_case("LastModified") => {
                    match gather_time(bytes, &mut gather.problems) {
                        Some(ticks) => gather.modified(ticks),
                        None => {
                            gather.problems.push(format!(
                                "GatherLastModified: expected 8 bytes, got {}. Kept as hexadecimal",
                                bytes.len()
                            ));
                            json!(hex(bytes))
                        }
                    }
                }
                _ => gather_value(column, value),
            };
            match name.to_ascii_lowercase().as_str() {
                "scopeid" => gather.scope_id = json.as_i64(),
                "sdid" => gather.sdid = json.as_i64(),
                "filename" => gather.file_name = value.as_text().map(str::to_string),
                "transactionflags" => gather.transaction_flags = json.as_i64(),
                "crawlnumbercrawled" => gather.crawl_number = json.as_i64(),
                "priority" => gather.priority = json.as_i64(),
                "deletedcount" => gather.deleted_count = json.as_i64(),
                _ => {}
            }
            gather.columns.push((name.to_string(), json));
        }
        if gathers.insert(document_id, gather).is_some() {
            problems.push(format!(
                "{file}: {GATHER_TABLE} holds more than one row for DocumentID {document_id}; the last one is used"
            ));
        }
    }
    problems.extend(
        rows.problems()
            .iter()
            .map(|problem| format!("{file}: {GATHER_TABLE}: {problem}")),
    );
    gathers
}

/// The gatherer's `LastModified`: little-endian in the SQLite index (big-endian in the ESE
/// index), unless only big-endian gives a believable time. Like the ESE reader, any other value
/// of eight bytes is kept as the ticks it holds.
fn gather_time(bytes: &[u8], problems: &mut Vec<String>) -> Option<u64> {
    let eight: [u8; 8] = bytes.try_into().ok()?;
    let little = u64::from_le_bytes(eight);
    let big = u64::from_be_bytes(eight);
    if !super::plausible_filetime(little) && little != 0 && super::plausible_filetime(big) {
        problems.push(
            "GatherLastModified: the time is stored big-endian, not little-endian as in the rest of the SQLite index"
                .into(),
        );
        return Some(big);
    }
    Some(little)
}

/// A property's metadata row.
struct Meta {
    id: Option<u32>,
    name: String,
    variant: Option<i64>,
}

fn read_metadata(
    db: &Database<'_>,
    table: &Table,
    file: &str,
    problems: &mut Vec<String>,
) -> HashMap<i64, Meta> {
    let mut metadata = HashMap::new();
    let mut rows = match walk(db, table) {
        Ok(rows) => rows,
        Err(e) => {
            problems.push(format!("{file}: {}: {e}", table.name));
            return metadata;
        }
    };
    let at = |name: &str| column(table, name);
    let (id, key, name, property, variant) = (
        at("Id"),
        at("UniqueKey"),
        at("Name"),
        at("PropertyId"),
        at("VariantType"),
    );
    for values in &mut rows {
        let get = |at: Option<usize>| at.and_then(|at| values.get(at));
        let Some(column_id) = get(id).and_then(Value::as_integer) else {
            continue;
        };
        // `UniqueKey` is the ESE column name (`4447-System_ItemPathDisplay`); `Name` the
        // canonical name (`System.ItemPathDisplay`).
        let (prefix, unique) = match get(key).and_then(Value::as_text) {
            Some(key) => {
                let (prefix, name) = property_name(key);
                (prefix, Some(name.to_string()))
            }
            None => (None, None),
        };
        let name = unique
            .or_else(|| {
                get(name)
                    .and_then(Value::as_text)
                    .map(|n| n.replace('.', "_"))
            })
            .unwrap_or_else(|| format!("ColumnId_{column_id}"));
        let id = prefix.or_else(|| {
            get(property)
                .and_then(Value::as_integer)
                .and_then(|n| u32::try_from(n).ok())
        });
        let variant = get(variant).and_then(Value::as_integer);
        metadata.insert(column_id, Meta { id, name, variant });
    }
    problems.extend(
        rows.problems()
            .iter()
            .map(|problem| format!("{file}: {}: {problem}", table.name)),
    );
    metadata
}

/// Streams the property store: its rows are in key order, so an item's values are together.
#[allow(clippy::too_many_arguments)]
fn read_store(
    db: &Database<'_>,
    file: &str,
    store: &Table,
    metadata: &HashMap<i64, Meta>,
    gathers: &mut HashMap<i64, Gather>,
    scopes: &Scopes,
    shown: &Source,
    records: &mut Option<Records>,
    stats: &mut Stats,
    problems: &mut Vec<String>,
) -> Result<(), Skip> {
    let (Some(work), Some(column_at), Some(value_at)) = (
        column(store, "WorkId"),
        column(store, "ColumnId"),
        column(store, "Value"),
    ) else {
        problems.push(format!(
            "{file}: {} has no WorkId, ColumnId and Value columns: the property store is not read",
            store.name
        ));
        return Ok(());
    };
    let mut rows = match walk(db, store) {
        Ok(rows) => rows,
        Err(e) => {
            problems.push(format!("{file}: {}: {e}", store.name));
            return Ok(());
        }
    };
    let mut seen = HashSet::new();
    let mut current: Option<Item> = None;
    let mut flush = |item: Option<Item>,
                     gathers: &mut HashMap<i64, Gather>,
                     stats: &mut Stats|
     -> Result<(), Skip> {
        let Some(mut item) = item else {
            return Ok(());
        };
        if !seen.insert(item.document_id) {
            item.problems.push(format!(
                "{} holds the values of WorkId {} in more than one place",
                store.name, item.document_id
            ));
        }
        item.gather = gathers.remove(&item.document_id);
        if let Some(gather) = &item.gather {
            item.problems.extend(gather.problems.iter().cloned());
        }
        write_item(records, shown, &item, scopes, stats)
    };
    for values in &mut rows {
        let Some(work_id) = values.get(work).and_then(Value::as_integer) else {
            problems.push(format!("{file}: {}: a row without a WorkId", store.name));
            continue;
        };
        if current
            .as_ref()
            .is_none_or(|item| item.document_id != work_id)
        {
            flush(current.take(), gathers, stats)?;
            current = Some(Item {
                document_id: work_id,
                in_property_store: true,
                gather: None,
                properties: Vec::new(),
                problems: Vec::new(),
            });
        }
        let item = current.as_mut().expect("set above");
        let column_id = values.get(column_at).and_then(Value::as_integer);
        let value = values.get(value_at).unwrap_or(&Value::Null);
        if let Some(prop) = property(column_id, metadata, value, &mut item.problems) {
            item.properties.push(prop);
        }
    }
    flush(current.take(), gathers, stats)?;
    problems.extend(
        rows.problems()
            .iter()
            .map(|problem| format!("{file}: {}: {problem}", store.name)),
    );
    Ok(())
}

// --- values -------------------------------------------------------------------------------------

/// The `VARTYPE`'s name, as the JSON `Type` of a property: `VT_LPWSTR`, `VT_VECTOR|VT_LPWSTR`.
pub(super) fn variant_name(variant: i64) -> String {
    let base = match variant & VT_TYPEMASK {
        VT_EMPTY => "EMPTY",
        VT_NULL => "NULL",
        VT_I2 => "I2",
        VT_I4 => "I4",
        VT_R4 => "R4",
        VT_R8 => "R8",
        VT_CY => "CY",
        VT_DATE => "DATE",
        VT_BSTR => "BSTR",
        VT_ERROR => "ERROR",
        VT_BOOL => "BOOL",
        VT_VARIANT => "VARIANT",
        VT_DECIMAL => "DECIMAL",
        VT_I1 => "I1",
        VT_UI1 => "UI1",
        VT_UI2 => "UI2",
        VT_UI4 => "UI4",
        VT_I8 => "I8",
        VT_UI8 => "UI8",
        VT_INT => "INT",
        VT_UINT => "UINT",
        VT_LPSTR => "LPSTR",
        VT_LPWSTR => "LPWSTR",
        VT_FILETIME => "FILETIME",
        VT_BLOB => "BLOB",
        VT_STREAM => "STREAM",
        VT_STORAGE => "STORAGE",
        VT_CLSID => "CLSID",
        _ => return format!("VT_{variant}"),
    };
    if variant & !(VT_TYPEMASK | VT_VECTOR) != 0 {
        format!("VT_{variant}")
    } else if variant & VT_VECTOR != 0 {
        format!("VT_VECTOR|VT_{base}")
    } else {
        format!("VT_{base}")
    }
}

/// How a variant type's values are read.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Class {
    Time,
    Bool,
    /// An integer of this many bytes, signed or not.
    Integer(usize, bool),
    /// A floating-point number of this many bytes.
    Float(usize),
    Text,
    NarrowText,
    Guid,
    /// A vector of strings.
    Strings,
    /// Anything else: by how SQLite stores it.
    Stored,
}

impl Class {
    fn of(variant: i64, name: &str) -> Class {
        if variant & VT_VECTOR != 0 {
            return match variant & VT_TYPEMASK {
                VT_LPWSTR | VT_BSTR => Class::Strings,
                _ => Class::Stored,
            };
        }
        match variant {
            VT_FILETIME => Class::Time,
            // FILETIMEs typed as 64-bit integers (`System_ActivityHistory_StartTime`), read as
            // the ESE reader reads them; durations, sizes and counts stay integers.
            VT_I8 | VT_UI8 if is_time_property(name) => Class::Time,
            VT_BOOL => Class::Bool,
            VT_I1 => Class::Integer(1, true),
            VT_UI1 => Class::Integer(1, false),
            VT_I2 => Class::Integer(2, true),
            VT_UI2 => Class::Integer(2, false),
            VT_I4 | VT_INT | VT_ERROR => Class::Integer(4, true),
            VT_UI4 | VT_UINT => Class::Integer(4, false),
            VT_I8 => Class::Integer(8, true),
            VT_UI8 => Class::Integer(8, false),
            VT_R4 => Class::Float(4),
            VT_R8 | VT_DATE => Class::Float(8),
            VT_LPWSTR | VT_BSTR => Class::Text,
            VT_LPSTR => Class::NarrowText,
            VT_CLSID => Class::Guid,
            _ => Class::Stored,
        }
    }
}

/// One stored value as a property, decoded by its metadata row's variant type. `None` for SQL
/// NULL, which the ESE reader leaves out as well.
fn property(
    column_id: Option<i64>,
    metadata: &HashMap<i64, Meta>,
    value: &Value,
    problems: &mut Vec<String>,
) -> Option<Property> {
    if matches!(value, Value::Null) {
        return None;
    }
    let meta = column_id.and_then(|id| metadata.get(&id));
    let (id, name, kind) = match meta {
        Some(meta) => (
            meta.id,
            meta.name.clone(),
            meta.variant
                .map_or(PropertyKind::Unknown, PropertyKind::Variant),
        ),
        None => {
            let name = column_id.map_or_else(
                || "ColumnId_NULL".to_string(),
                |id| format!("ColumnId_{id}"),
            );
            problems.push(format!(
                "{name}: no metadata row names this property; kept as stored"
            ));
            (None, name, PropertyKind::Unknown)
        }
    };
    let (value, time) = match meta.and_then(|meta| meta.variant) {
        Some(variant) => decode(&name, variant, value, problems),
        None => (stored(&name, value), None),
    };
    Some(Property {
        id,
        name,
        kind,
        value,
        time,
    })
}

/// A value by its variant type, as JSON, with its time spelled out for a FILETIME. Bytes that
/// don't fit the type are kept as stored, with a problem.
fn decode(
    name: &str,
    variant: i64,
    value: &Value,
    problems: &mut Vec<String>,
) -> (Json, Option<String>) {
    if let Value::Blob(bytes) = value
        && unset_placeholder(name, bytes)
    {
        return (Json::Null, None);
    }
    let class = Class::of(variant, name);
    let decoded = match (class, value) {
        (Class::Time, Value::Blob(bytes)) => <[u8; 8]>::try_from(&bytes[..])
            .ok()
            .map(|eight| stored_time(name, eight, false, problems)),
        (Class::Time, Value::Integer(n)) => {
            Some(stored_time(name, n.to_le_bytes(), false, problems))
        }
        (Class::Bool, Value::Integer(n)) => Some((json!(*n != 0), None)),
        (Class::Bool, Value::Blob(bytes)) if bytes.len() == 2 => {
            Some((json!(bytes.iter().any(|b| *b != 0)), None))
        }
        // Accept signed and unsigned representations of the same bits. Reject
        // values that would lose high bits when narrowed to the declared width.
        (Class::Integer(width, signed), Value::Integer(n)) if fits_integer(*n, width) => {
            Some((integer(*n, width, signed), None))
        }
        (Class::Integer(width, signed), Value::Blob(bytes)) if bytes.len() == width => {
            let mut eight = [0u8; 8];
            eight[..width].copy_from_slice(bytes);
            let n = i64::from_le_bytes(eight);
            Some((integer(n, width, signed), None))
        }
        (Class::Float(_), Value::Real(f)) if f.is_finite() => Some((json!(*f), None)),
        (Class::Float(_), Value::Integer(n)) => Some((json!(*n as f64), None)),
        (Class::Float(8), Value::Blob(bytes)) if bytes.len() == 8 => {
            let f = f64::from_le_bytes(bytes[..].try_into().expect("8 bytes"));
            f.is_finite().then(|| (json!(f), None))
        }
        (Class::Float(4), Value::Blob(bytes)) if bytes.len() == 4 => {
            let f = f32::from_le_bytes(bytes[..].try_into().expect("4 bytes"));
            f.is_finite().then(|| (json!(f64::from(f)), None))
        }
        (Class::Text | Class::NarrowText, Value::Text(text)) => Some((json!(text), None)),
        // VT_LPSTR uses a Windows code page that the index does not specify.
        // Preserve ambiguous bytes rather than guessing the source's locale.
        (Class::NarrowText, Value::Blob(bytes)) if bytes.is_ascii() => {
            let text = std::str::from_utf8(bytes)
                .expect("ASCII")
                .trim_end_matches('\0');
            (!text.contains('\0')).then(|| (json!(text), None))
        }
        (Class::Text, Value::Blob(bytes)) => utf16_text(bytes).map(|text| (json!(text), None)),
        (Class::Guid, Value::Blob(bytes)) => <[u8; 16]>::try_from(&bytes[..])
            .ok()
            .map(|guid| (json!(crate::srum::guid(&guid)), None)),
        (Class::Guid, Value::Text(text)) => Some((json!(text), None)),
        (Class::Strings, Value::Blob(bytes)) => utf16_vector(bytes).map(|strings| (strings, None)),
        (Class::Stored | Class::Strings, other) => Some((stored(name, other), None)),
        _ => None,
    };
    decoded.unwrap_or_else(|| {
        problems.push(format!(
            "{name}: a {} value stored as {} could not be decoded; kept as stored",
            variant_name(variant),
            storage_name(value)
        ));
        (storage_json(value), None)
    })
}

fn fits_integer(n: i64, width: usize) -> bool {
    match width {
        1 => (i64::from(i8::MIN)..=i64::from(u8::MAX)).contains(&n),
        2 => (i64::from(i16::MIN)..=i64::from(u16::MAX)).contains(&n),
        4 => (i64::from(i32::MIN)..=i64::from(u32::MAX)).contains(&n),
        _ => true,
    }
}

/// An integer of a variant type `width` bytes wide: an unsigned one that SQLite or the bytes
/// give as negative is the same bits read unsigned.
fn integer(n: i64, width: usize, signed: bool) -> Json {
    match (signed, width) {
        (true, 1) => json!(n as i8),
        (true, 2) => json!(n as i16),
        (true, 4) => json!(n as i32),
        (true, _) => json!(n),
        (false, 1) => json!(n as u8),
        (false, 2) => json!(n as u16),
        (false, 4) => json!(n as u32),
        (false, _) => json!(n as u64),
    }
}

/// UTF-16LE text, without the terminating NULs.
fn utf16_text(bytes: &[u8]) -> Option<String> {
    if !bytes.len().is_multiple_of(2) {
        return None;
    }
    let units: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_le_bytes(*pair))
        .collect();
    let end = units
        .iter()
        .rposition(|unit| *unit != 0)
        .map_or(0, |i| i + 1);
    String::from_utf16(&units[..end]).ok()
}

/// A vector of strings: UTF-16LE strings separated by NULs, one string as itself.
fn utf16_vector(bytes: &[u8]) -> Option<Json> {
    let text = utf16_text(bytes)?;
    let mut strings: Vec<String> = text
        .split('\0')
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect();
    Some(match strings.len() {
        1 => json!(strings.remove(0)),
        _ => json!(strings),
    })
}

/// A value with no type to decode it by, as the ESE reader reads a binary column: known string
/// vectors and long plain text as text, other bytes in hexadecimal.
fn stored(name: &str, value: &Value) -> Json {
    match value {
        Value::Blob(bytes) => match utf16_strings(name, bytes) {
            Some(mut strings) if strings.len() == 1 => json!(strings.remove(0)),
            Some(strings) => json!(strings),
            None => json!(hex(bytes)),
        },
        other => storage_json(other),
    }
}

/// A value as SQLite stores it: bytes in hexadecimal.
fn storage_json(value: &Value) -> Json {
    match value {
        Value::Null => Json::Null,
        Value::Integer(n) => json!(n),
        Value::Real(f) if !f.is_finite() => json!(f.to_string()),
        Value::Real(f) => json!(*f),
        Value::Text(text) => json!(text),
        Value::Blob(bytes) => json!(hex(bytes)),
    }
}

fn storage_name(value: &Value) -> String {
    match value {
        Value::Null => "NULL".into(),
        Value::Integer(_) => "an integer".into(),
        Value::Real(_) => "a real".into(),
        Value::Text(_) => "text".into(),
        Value::Blob(bytes) => format!("{} bytes", bytes.len()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(sql: &str, names: &[&str]) -> Table {
        Table {
            name: "t".into(),
            root_page: 2,
            sql: Some(sql.into()),
            kind: TableKind::WithoutRowid,
            columns: names
                .iter()
                .map(|name| browser_sqlite::Column {
                    name: (*name).into(),
                    declared_type: String::new(),
                    affinity: browser_sqlite::Affinity::Blob,
                    rowid_alias: false,
                    default: Value::Null,
                    generated: None,
                })
                .collect(),
        }
    }

    #[test]
    fn index_file_names_and_roles() {
        assert_eq!(Role::of_name("Windows.db"), Some(Role::Store));
        assert_eq!(Role::of_name("windows-GATHER.db"), Some(Role::Gather));
        assert_eq!(Role::of_name("Windows-usn.db"), Some(Role::Usn));
        for name in [
            "Windows.edb",
            "Windows.db-wal",
            "Windows-gather.db-shm",
            "X-Windows.db",
        ] {
            assert_eq!(Role::of_name(name), None, "{name}");
        }
        let temp = tempfile::tempdir().unwrap();
        for name in ["Host-Windows.db", "host-windows-GATHER.db", "Windows.db"] {
            std::fs::write(temp.path().join(name), b"").unwrap();
        }
        let pair = Pair::given(&temp.path().join("Host-Windows.db"));
        assert_eq!(
            pair.shown_files(),
            "Host-Windows.db, host-windows-GATHER.db"
        );
        let pair = Pair::given(&temp.path().join("host-windows-GATHER.db"));
        assert_eq!(
            pair.shown_files(),
            "Host-Windows.db, host-windows-GATHER.db"
        );
        // `Windows.db` has no `Windows-gather.db` beside it here
        assert_eq!(
            Pair::given(&temp.path().join("Windows.db")).shown_files(),
            "Windows.db"
        );
    }

    #[test]
    fn without_rowid_records_hold_the_primary_key_first() {
        let gather = table(
            r#"CREATE TABLE SystemIndex_Gthr (ScopeID UNSIGNEDLONG_INTEGER NOT NULL, FileName LONGTEXT_TEXT(512) DEFAULT NULL, DocumentID UNSIGNEDLONG_INTEGER NOT NULL, PRIMARY KEY (ScopeID ASC, FileName COLLATE "UNICODE_en-US_LINGUISTIC_IGNORECASE" ASC)) WITHOUT ROWID"#,
            &["ScopeID", "FileName", "DocumentID"],
        );
        assert_eq!(
            primary_key_names(gather.sql.as_deref().unwrap()),
            ["ScopeID", "FileName"]
        );
        assert_eq!(record_order(&gather), [0, 1, 2]);
        // A key that is not the leading columns moves them to the front of the record
        let moved = table(
            "CREATE TABLE t (a, \"b c\" TEXT, d, PRIMARY KEY ([d], \"b c\" DESC)) WITHOUT ROWID",
            &["a", "b c", "d"],
        );
        assert_eq!(
            primary_key_names(moved.sql.as_deref().unwrap()),
            ["d", "b c"]
        );
        // record: d, "b c", a
        assert_eq!(record_order(&moved), [2, 1, 0]);
        let column_key = table(
            "CREATE TABLE t (a PRIMARY KEY, b) WITHOUT ROWID",
            &["a", "b"],
        );
        assert_eq!(record_order(&column_key), [0, 1]);
        let inline = table(
            "CREATE TABLE SystemIndex_Gthr (FileName TEXT, DocumentID INTEGER PRIMARY KEY, ScopeID INTEGER) WITHOUT ROWID",
            &["FileName", "DocumentID", "ScopeID"],
        );
        assert_eq!(record_order(&inline), [1, 0, 2]);
        let quoted = table(
            r#"CREATE TABLE t (a DEFAULT 'PRIMARY KEY (a)', b decimal(6,2), "c""d" TEXT CONSTRAINT pk PrImArY /* a */ KEY DESC) WITHOUT ROWID"#,
            &["a", "b", "c\"d"],
        );
        assert_eq!(record_order(&quoted), [1, 2, 0]);
    }

    #[test]
    fn values_are_decoded_by_their_variant_type() {
        let mut problems = Vec::new();
        macro_rules! d {
            ($name:expr, $vt:expr, $value:expr $(,)?) => {
                decode($name, $vt, &$value, &mut problems)
            };
        }
        // 2022-05-07T05:24:54.0923733Z little-endian (Windows.db, WorkId 1)
        let le = vec![0x55, 0x2F, 0x6B, 0xC8, 0xD2, 0x61, 0xD8, 0x01];
        let (ticks, time) = d!("System_DateModified", VT_FILETIME, Value::Blob(le.clone()));
        assert_eq!(ticks, json!(0x01D8_61D2_C86B_2F55u64));
        assert_eq!(time.as_deref(), Some("2022-05-07T05:24:54.092373300Z"));
        // The activity history's start is typed VT_UI8 and holds a FILETIME
        let (_, time) = d!(
            "System_ActivityHistory_StartTime",
            VT_UI8,
            Value::Blob(le.clone()),
        );
        assert_eq!(time.as_deref(), Some("2022-05-07T05:24:54.092373300Z"));
        // A size and a duration typed VT_UI8 are numbers
        let (size, time) = d!(
            "System_Size",
            VT_UI8,
            Value::Blob(vec![0xAE, 0, 0, 0, 0, 0, 0, 0]),
        );
        assert_eq!((size, time), (json!(174), None));
        let (duration, _) = d!(
            "System_ActivityHistory_ActiveDuration",
            VT_UI8,
            Value::Blob(1_000_000u64.to_le_bytes().to_vec()),
        );
        assert_eq!(duration, json!(1_000_000));
        assert_eq!(
            d!("System_IsFolder", VT_BOOL, Value::Integer(1)).0,
            json!(true)
        );
        assert_eq!(
            d!("System_IsFolder", VT_BOOL, Value::Integer(0)).0,
            json!(false)
        );
        assert_eq!(
            d!("System_FileAttributes", VT_UI4, Value::Integer(8209)).0,
            json!(8209)
        );
        assert_eq!(
            d!("System_FileAttributes", VT_UI4, Value::Integer(-1)).0,
            json!(u32::MAX)
        );
        assert_eq!(
            d!(
                "System_Search_LastIndexedTotalTime",
                VT_R8,
                Value::Real(0.0625)
            )
            .0,
            json!(0.0625)
        );
        assert_eq!(
            d!(
                "System_ItemName",
                VT_LPWSTR,
                Value::Text("Start Menu".into())
            )
            .0,
            json!("Start Menu")
        );
        assert_eq!(
            d!(
                "System_VolumeId",
                VT_CLSID,
                Value::Blob(vec![
                    0x69, 0x24, 0xD6, 0x7C, 0xD0, 0x58, 0x43, 0x37, 0x8E, 0x3E, 0x95, 0x4A, 0x5C,
                    0xC5, 0x7C, 0x23
                ])
            )
            .0,
            json!("{7CD62469-58D0-3743-8E3E-954A5CC57C23}")
        );
        // A string vector in a VT_BLOB, as `System_Kind` is stored
        assert_eq!(
            d!(
                "System_Kind",
                VT_BLOB,
                Value::Blob(
                    "link\0program"
                        .encode_utf16()
                        .flat_map(u16::to_le_bytes)
                        .collect()
                )
            )
            .0,
            json!(["link", "program"])
        );
        assert_eq!(
            d!(
                "InvertedOnlyMD5",
                VT_BLOB,
                Value::Blob(vec![0x14, 0x34, 0x98])
            )
            .0,
            json!("143498")
        );
        assert_eq!(
            d!(
                "System_Keywords",
                VT_VECTOR | VT_LPWSTR,
                Value::Blob("a\0b\0".encode_utf16().flat_map(u16::to_le_bytes).collect())
            )
            .0,
            json!(["a", "b"])
        );
        assert!(problems.is_empty(), "{problems:?}");
        // What doesn't fit its type is kept as stored, with a problem
        let (value, time) = d!(
            "System_DateCreated",
            VT_FILETIME,
            Value::Blob(vec![1, 2, 3]),
        );
        assert_eq!((value, time), (json!("010203"), None));
        let (value, _) = d!("System_VolumeId", VT_CLSID, Value::Blob(vec![0xAB; 15]));
        assert_eq!(value, json!("AB".repeat(15)));
        let (value, _) = d!("System_IsFolder", VT_BOOL, Value::Text("yes".into()));
        assert_eq!(value, json!("yes"));
        assert_eq!(problems.len(), 3, "{problems:?}");
        assert!(
            problems[0].contains(
                "System_DateCreated: a VT_FILETIME value stored as 3 bytes could not be decoded"
            ),
            "{problems:?}"
        );
        assert!(
            problems[2].contains("a VT_BOOL value stored as text"),
            "{problems:?}"
        );
        // Big-endian times are read when only that order is believable
        problems.clear();
        let mut be = le.clone();
        be.reverse();
        let (_, time) = d!("System_DateModified", VT_FILETIME, Value::Blob(be));
        assert_eq!(time.as_deref(), Some("2022-05-07T05:24:54.092373300Z"));
        assert_eq!(problems.len(), 1);
    }

    #[test]
    fn narrow_text_and_nonrepresentable_property_values() {
        let mut problems = Vec::new();
        let mut read = |vt, value| decode("Test", vt, &value, &mut problems).0;
        assert_eq!(
            read(VT_LPSTR, Value::Blob(b"report.txt\0".to_vec())),
            "report.txt"
        );
        assert_eq!(read(VT_UI1, Value::Integer(-1)), 255);
        assert_eq!(read(VT_I1, Value::Integer(255)), -1);
        assert_eq!(read(VT_UI2, Value::Integer(65535)), 65535);
        assert!(problems.is_empty());
        for (vt, value, expected) in [
            (VT_UI1, Value::Integer(256), json!(256)),
            (VT_I2, Value::Integer(-32769), json!(-32769)),
            (VT_UI4, Value::Integer(1 << 32), json!(1_u64 << 32)),
            (VT_LPSTR, Value::Blob(vec![0x82, 0xA0]), json!("82A0")),
            (
                VT_R4,
                Value::Blob(f32::INFINITY.to_le_bytes().to_vec()),
                json!("0000807F"),
            ),
            (
                VT_R8,
                Value::Blob(f64::NAN.to_le_bytes().to_vec()),
                json!(hex(&f64::NAN.to_le_bytes())),
            ),
            (VT_R8, Value::Real(f64::NEG_INFINITY), json!("-inf")),
        ] {
            problems.clear();
            assert_eq!(decode("Test", vt, &value, &mut problems).0, expected);
            assert_eq!(problems.len(), 1);
        }
    }

    #[test]
    fn variant_names_and_signed_gatherer_flags() {
        assert_eq!(variant_name(VT_LPWSTR), "VT_LPWSTR");
        assert_eq!(variant_name(VT_VECTOR | VT_LPWSTR), "VT_VECTOR|VT_LPWSTR");
        assert_eq!(variant_name(999), "VT_999");
        assert_eq!(variant_name(0x2000 | VT_I4), "VT_8195");
        let long = browser_sqlite::Column {
            name: "TransactionFlags".into(),
            declared_type: "LONG_INTEGER".into(),
            affinity: browser_sqlite::Affinity::Integer,
            rowid_alias: false,
            default: Value::Null,
            generated: None,
        };
        // As the ESE index shows the same flags (a signed 32-bit Long)
        assert_eq!(
            gather_value(&long, &Value::Integer(2_151_680_358)),
            json!(-2_143_286_938)
        );
        assert_eq!(gather_value(&long, &Value::Integer(5)), json!(5));
        let unsigned = browser_sqlite::Column {
            declared_type: "UNSIGNEDLONG_INTEGER".into(),
            ..long
        };
        assert_eq!(
            gather_value(&unsigned, &Value::Integer(2_151_680_358)),
            json!(2_151_680_358u32)
        );
        let mut problems = Vec::new();
        // Little-endian as written; one tick stays one tick, as in the ESE gatherer
        assert_eq!(
            gather_time(
                &[0x3B, 0xA1, 0x18, 0x79, 0x80, 0xAB, 0xD9, 0x01],
                &mut problems
            ),
            Some(0x01D9_AB80_7918_A13B)
        );
        assert_eq!(
            gather_time(&[1, 0, 0, 0, 0, 0, 0, 0], &mut problems),
            Some(1)
        );
        assert!(problems.is_empty());
        assert_eq!(
            gather_time(
                &[0x01, 0xD9, 0xAB, 0x80, 0x79, 0x18, 0xA1, 0x3B],
                &mut problems
            ),
            Some(0x01D9_AB80_7918_A13B)
        );
        assert_eq!(problems.len(), 1);
        assert_eq!(gather_time(&[1, 2, 3], &mut problems), None);
    }
}
