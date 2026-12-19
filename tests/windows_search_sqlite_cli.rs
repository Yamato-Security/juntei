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

//! `parse-sqlite windows-search` against the Windows 11 22H2 pair and the synthetic pair with
//! write-ahead logs in `test_files/windows_search/` (its README names the sources and the
//! independent readings every value below was checked against).

use flate2::read::GzDecoder;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;

struct Run {
    code: i32,
    stdout: String,
    stderr: String,
}

impl Run {
    /// Messages go to stdout, unless the records do.
    fn all(&self) -> String {
        plain(&format!("{}{}", self.stdout, self.stderr))
    }
}

/// The text without its terminal colors.
fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' && chars.peek() == Some(&'[') {
            for c in chars.by_ref() {
                if c.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn run(args: &[&str]) -> Run {
    let out = Command::new(env!("CARGO_BIN_EXE_juntei"))
        .args(args)
        .output()
        .expect("juntei runs");
    Run {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).to_string(),
        stderr: String::from_utf8_lossy(&out.stderr).to_string(),
    }
}

const SEARCH_DIR: &str = "C/ProgramData/Microsoft/Search/Data/Applications/Windows";
const SOURCE_FILE: &str = "ProgramData/Microsoft/Search/Data/Applications/Windows/Windows.db";

/// `test_files/windows_search/<name>.gz`, decompressed to `directory`/`target`.
fn unpack(name: &str, directory: &Path, target: &str) -> PathBuf {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("test_files/windows_search")
        .join(format!("{name}.gz"));
    let mut data = Vec::new();
    GzDecoder::new(std::fs::File::open(source).unwrap())
        .read_to_end(&mut data)
        .unwrap();
    let path = directory.join(target);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, data).unwrap();
    path
}

/// The 22H2 pair under its usual names in `directory`.
fn museum(directory: &Path) -> [PathBuf; 2] {
    [
        unpack("museum/Win11-22H2-Windows.db", directory, "Windows.db"),
        unpack(
            "museum/Win11-22H2-Windows-gather.db",
            directory,
            "Windows-gather.db",
        ),
    ]
}

/// The synthetic pair, with or without its write-ahead logs.
fn synthetic(directory: &Path, logs: bool) -> Vec<PathBuf> {
    let mut names = vec!["Windows.db", "Windows-gather.db"];
    if logs {
        names.extend(["Windows.db-wal", "Windows-gather.db-wal"]);
    }
    names
        .into_iter()
        .map(|name| unpack(&format!("synthetic/{name}"), directory, name))
        .collect()
}

fn sha256(path: &Path) -> String {
    let digest = Sha256::digest(std::fs::read(path).unwrap());
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

/// Every file under `directory` with its SHA-256, to show nothing was added or changed.
fn snapshot(directory: &Path) -> BTreeMap<PathBuf, String> {
    let mut files = BTreeMap::new();
    let mut stack = vec![directory.to_path_buf()];
    while let Some(d) = stack.pop() {
        for entry in std::fs::read_dir(d).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else {
                files.insert(path.clone(), sha256(&path));
            }
        }
    }
    files
}

fn csv_rows(path: &Path) -> (Vec<String>, Vec<BTreeMap<String, String>>) {
    let mut reader = csv::Reader::from_path(path).unwrap();
    let header: Vec<String> = reader.headers().unwrap().iter().map(String::from).collect();
    let rows = reader
        .records()
        .map(|r| {
            let r = r.unwrap();
            header
                .iter()
                .cloned()
                .zip(r.iter().map(String::from))
                .collect()
        })
        .collect();
    (header, rows)
}

fn jsonl(text: &str) -> Vec<Value> {
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn row<'a>(rows: &'a [BTreeMap<String, String>], id: &str) -> &'a BTreeMap<String, String> {
    rows.iter()
        .find(|r| r["DocumentID"] == id)
        .unwrap_or_else(|| panic!("no item {id}"))
}

fn arg(path: &Path) -> &str {
    path.to_str().unwrap()
}

/// The CSV columns of `parse-ese windows-search`, which the SQLite index fills too.
const ESE_HEADER: &str = "DocumentID,InTables,ItemPath,ItemURL,GatherPath,Name,ItemType,ItemTypeText,Kind,MimeType,Store,IsFolder,IsDeleted,DeletedCount,Size,FileAttributes,FileOwner,DateCreated,DateModified,DateAccessed,ItemDate,GatherTime,GatherLastModified,Title,Author,AutoSummary,CompName,TargetURL,DateVisited,ActivityApp,ActivityText,ActivityContentURI,ActivityStartTime,ActivityEndTime,User,UserSource,ScopeID,SDID,CrawlNumber,GatherFlags,Priority,PropertyCount,OtherProperties,SourceFile,Problems";

#[test]
fn windows_11_22h2_pair_matches_sqlite3_and_leaves_the_sources_unchanged() {
    let temp = tempfile::tempdir().unwrap();
    let search = temp.path().join(SEARCH_DIR);
    let sources = museum(&search);
    let before = snapshot(temp.path());
    assert_eq!(
        sha256(&sources[0]),
        "97eb1c6176cc039eea42148f5a436fbfd02e0b3124f96a72c6ad760c23219f5d"
    );
    assert_eq!(
        sha256(&sources[1]),
        "7805ba163294f81118d818f8e63f7e7705ee7c23e6a18c05716bed03d6e5653a"
    );
    let out = temp.path().join("out/items.csv");
    let jsonl_path = temp.path().join("out/items.jsonl");
    let json_path = temp.path().join("out/items.json");
    for (path, kind) in [(&out, "csv"), (&jsonl_path, "jsonl"), (&json_path, "json")] {
        let r = run(&[
            "parse-sqlite",
            "windows-search",
            "-d",
            arg(&temp.path().join("C")),
            "-o",
            arg(path),
            "-t",
            kind,
        ]);
        assert_eq!(r.code, 0, "{kind}: {}", r.all());
        for line in [
            "Windows Search databases: 2",
            "Databases read: 1 (1 Windows 11 22H2 and later (SQLite))",
            "Indexed items: 572",
            "In both tables / gatherer only / property store only: 568 / 4 / 0",
            "Folders: 234",
            "Stores: file 567, winrt 1",
            "Items without a stored time: 4",
        ] {
            assert!(r.all().contains(line), "{kind}: {line}\n{}", r.all());
        }
        // The museum ships WAL-mode databases without the logs. They might
        // be checkpointed, so warn about the gap without rejecting any rows.
        assert!(r.all().contains("Windows.db-wal: missing"), "{}", r.all());
        assert!(
            r.all().contains("Windows-gather.db-wal: missing"),
            "{}",
            r.all()
        );
        assert!(r.all().contains("Database problems: 2"), "{}", r.all());
    }
    let header = std::fs::read_to_string(&out).unwrap();
    assert_eq!(header.lines().next().unwrap(), ESE_HEADER);
    let (_, rows) = csv_rows(&out);
    assert_eq!(rows.len(), 572);
    // Python's sqlite3 reads 20,646 values in SystemIndex_1_PropertyStore, 227 of them in
    // interior cells of its WITHOUT ROWID b-tree
    let values: usize = rows
        .iter()
        .map(|r| r["PropertyCount"].parse::<usize>().unwrap())
        .sum();
    assert_eq!(values, 20_646);
    assert!(rows.iter().all(|r| r["SourceFile"] == SOURCE_FILE));
    assert!(rows.iter().all(|r| r["Problems"].is_empty()));
    assert_eq!(rows.iter().filter(|r| r["User"] == "digit").count(), 393);
    assert_eq!(rows.iter().filter(|r| !r["User"].is_empty()).count(), 515);
    // As sqlite3 and an independent decoding of each value read it
    let item = row(&rows, "105");
    for (key, value) in [
        ("InTables", "Gthr+PropertyStore"),
        (
            "ItemPath",
            r"C:\ProgramData\Microsoft\Windows\Start Menu\Programs\Windows Accessories\Remote Desktop Connection.lnk",
        ),
        (
            "ItemURL",
            "file:C:/ProgramData/Microsoft/Windows/Start Menu/Programs/Accessories/Remote Desktop Connection.lnk",
        ),
        (
            "GatherPath",
            "file:C:/[5c0e7bb7-61cc-42b1-988a-1c02365284af]/ProgramData/Microsoft/Windows/Start Menu/Programs/Accessories/Remote Desktop Connection.lnk",
        ),
        ("Name", "Remote Desktop Connection.lnk"),
        ("ItemType", ".lnk"),
        ("ItemTypeText", "Shortcut"),
        ("Kind", "link|program"),
        ("Store", "file"),
        ("IsFolder", "false"),
        ("Size", "1215"),
        ("FileAttributes", "32"),
        ("FileOwner", r"NT AUTHORITY\SYSTEM"),
        ("DateCreated", "2022-05-07T05:20:15.187848100Z"),
        ("DateModified", "2022-05-07T05:20:15.187848100Z"),
        ("DateAccessed", "2023-05-09T15:03:01.165257Z"),
        ("ItemDate", "2022-05-07T05:20:15.187848100Z"),
        ("GatherTime", "2023-05-09T15:05:01.648190800Z"),
        // little-endian in Windows-gather.db
        ("GatherLastModified", "2023-05-09T18:02:36.608045300Z"),
        (
            "AutoSummary",
            "Use your computer to connect to a computer that is located elsewhere and run programs or access files.",
        ),
        ("CompName", "DESKTOP-ES1MAT7"),
        ("ScopeID", "38"),
        ("SDID", "26"),
        ("CrawlNumber", "1"),
        // TransactionFlags 2416017765 as stored, the signed 32-bit LONG the ESE index shows
        ("GatherFlags", "-1878949531"),
        ("Priority", ""),
        ("PropertyCount", "45"),
    ] {
        assert_eq!(item[key], value, "{key}");
    }
    // The folder of item 1 carries the same flags as item 1 of the Windows 11 ESE index
    let folder = row(&rows, "1");
    assert_eq!(folder["IsFolder"], "true");
    assert_eq!(folder["DateCreated"], "2022-05-07T05:24:50.576460800Z");
    assert_eq!(folder["GatherFlags"], "-2143286922");
    // Known to the gatherer only: a path and a name, no property
    let only = row(&rows, "263");
    assert_eq!(only["InTables"], "Gthr");
    assert_eq!(
        only["GatherPath"],
        "file:C:/[5c0e7bb7-61cc-42b1-988a-1c02365284af]/Users/digit/Links/Desktop.lnk"
    );
    assert_eq!(only["Name"], "Desktop.lnk");
    assert_eq!(
        (only["User"].as_str(), only["UserSource"].as_str()),
        ("digit", "GatherPath")
    );
    assert_eq!(only["PropertyCount"], "0");
    // JSON: the same records, every value typed by its metadata row
    let lines = jsonl(&std::fs::read_to_string(&jsonl_path).unwrap());
    let pretty: Vec<Value> =
        serde_json::Deserializer::from_str(&std::fs::read_to_string(&json_path).unwrap())
            .into_iter::<Value>()
            .map(Result::unwrap)
            .collect();
    assert_eq!(pretty, lines);
    let root = lines.iter().find(|r| r["DocumentID"] == 3).unwrap();
    assert_eq!(root["Gather"]["LastModified"], 1);
    assert!(root["GatherLastModified"].is_null());
    assert!(row(&rows, "3")["GatherLastModified"].is_empty());
    assert_eq!(lines.len(), rows.len());
    for (csv_row, record) in rows.iter().zip(&lines) {
        let object = record.as_object().unwrap();
        assert_eq!(object.len(), csv_row.len() + 1);
        assert!(object.contains_key("Properties") && object.contains_key("Gather"));
        for (key, cell) in csv_row {
            if key == "OtherProperties" {
                continue;
            }
            let text = match &object[key] {
                Value::Null => String::new(),
                Value::String(s) => s.clone(),
                Value::Array(items) => items
                    .iter()
                    .map(|i| i.as_str().map_or_else(|| i.to_string(), str::to_string))
                    .collect::<Vec<_>>()
                    .join("|"),
                other => other.to_string(),
            };
            assert_eq!(cell, &text, "{key} of item {}", csv_row["DocumentID"]);
        }
    }
    let record = lines.iter().find(|r| r["DocumentID"] == 105).unwrap();
    let property = |name: &str| {
        record["Properties"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["Name"] == name)
            .unwrap_or_else(|| panic!("{name}"))
            .clone()
    };
    let gather_time = property("System_Search_GatherTime");
    assert_eq!(gather_time["ID"], 4630);
    assert_eq!(gather_time["Type"], "VT_FILETIME");
    assert_eq!(gather_time["Time"], "2023-05-09T15:05:01.648190800Z");
    assert_eq!(gather_time["Ticks"], 133_281_183_016_481_908u64);
    assert_eq!(property("System_Size")["Type"], "VT_UI8");
    assert_eq!(property("System_Size")["Value"], 1215);
    assert_eq!(
        property("System_ThumbnailCacheId")["Value"],
        17_001_929_637_911_486_062u64
    );
    assert_eq!(
        property("System_VolumeId")["Value"],
        "{7CD62469-58D0-3743-8E3E-954A5CC57C23}"
    );
    assert_eq!(property("System_VolumeId")["Type"], "VT_CLSID");
    assert_eq!(
        property("System_Kind")["Value"],
        serde_json::json!(["link", "program"])
    );
    assert_eq!(property("System_IsFolder")["Value"], false);
    assert_eq!(
        property("System_Search_LastIndexedTotalTime")["Value"],
        0.03125
    );
    assert_eq!(
        property("InvertedOnlyMD5")["Value"],
        "9930EFD45CA6FBBB5C1C347A70E5EE4B"
    );
    assert_eq!(
        record["Gather"]["Filename"],
        "Remote Desktop Connection.lnk"
    );
    assert_eq!(
        record["Gather"]["LastModified"],
        "2023-05-09T18:02:36.608045300Z"
    );
    assert_eq!(record["Gather"]["TransactionFlags"], -1_878_949_531);
    // Nothing was written beside the databases (no -shm, no -journal), nothing changed
    std::fs::remove_dir_all(temp.path().join("out")).unwrap();
    assert_eq!(snapshot(temp.path()), before);
}

#[test]
fn a_file_given_finds_the_other_database_of_its_index_by_name() {
    let temp = tempfile::tempdir().unwrap();
    // The fixture names, as an analyst may keep renamed copies
    let store = unpack(
        "museum/Win11-22H2-Windows.db",
        temp.path(),
        "Win11-22H2-Windows.db",
    );
    let gather = unpack(
        "museum/Win11-22H2-Windows-gather.db",
        temp.path(),
        "Win11-22H2-Windows-gather.db",
    );
    for given in [&store, &gather] {
        let r = run(&[
            "parse-sqlite",
            "windows-search",
            "-f",
            arg(given),
            "-t",
            "jsonl",
        ]);
        assert_eq!(r.code, 0, "{}", r.stderr);
        let records = jsonl(&r.stdout);
        assert_eq!(records.len(), 572);
        // SourceFile names the property store, whichever file was given
        assert!(
            records
                .iter()
                .all(|r| r["SourceFile"] == "Win11-22H2-Windows.db")
        );
        assert_eq!(
            records
                .iter()
                .filter(|r| r["InTables"] == "Gthr+PropertyStore")
                .count(),
            568
        );
    }
    // The property store alone: its items, without gatherer records
    std::fs::remove_file(&gather).unwrap();
    let out = temp.path().join("alone.csv");
    let r = run(&[
        "parse-sqlite",
        "windows-search",
        "-f",
        arg(&store),
        "-o",
        arg(&out),
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(
        r.all().contains(
            "Win11-22H2-Windows.db: no gatherer database (Windows-gather.db) beside it: items have no gatherer record"
        ),
        "{}",
        r.all()
    );
    let (_, rows) = csv_rows(&out);
    assert_eq!(rows.len(), 568);
    assert!(rows.iter().all(|r| r["InTables"] == "PropertyStore"));
    assert!(rows.iter().all(|r| r["GatherPath"].is_empty()));
}

#[test]
fn write_ahead_logs_are_read_without_writing_and_undecodable_values_are_reported() {
    let temp = tempfile::tempdir().unwrap();
    let logged = temp.path().join("logged");
    synthetic(&logged, true);
    let before = snapshot(&logged);
    let out = temp.path().join("items.csv");
    let r = run(&[
        "parse-sqlite",
        "windows-search",
        "-d",
        arg(&logged),
        "-o",
        arg(&out),
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    for line in [
        "Read with their write-ahead log (-wal): 2",
        "Indexed items: 4",
        "In both tables / gatherer only / property store only: 3 / 1 / 0",
        "Marked deleted: 1",
        "Items with problems: 1",
    ] {
        assert!(r.all().contains(line), "{line}\n{}", r.all());
    }
    let (_, rows) = csv_rows(&out);
    let ids: Vec<&str> = rows.iter().map(|r| r["DocumentID"].as_str()).collect();
    assert_eq!(ids, ["1", "2", "4", "3"]);
    // Committed to the database file
    let folder = row(&rows, "1");
    assert_eq!(folder["ItemPath"], r"C:\Users\alice\Documents");
    assert_eq!(folder["DateModified"], "2024-03-01T09:00:00.123456700Z");
    assert_eq!(
        folder["GatherLastModified"],
        "2024-03-01T09:00:00.123456800Z"
    );
    assert_eq!(folder["GatherFlags"], "-2143286938");
    assert_eq!(
        folder["OtherProperties"],
        "System_VolumeId={7CD62469-58D0-3743-8E3E-954A5CC57C23}"
    );
    // Committed only to the logs: an activity whose times the schema types as 64-bit integers
    let activity = row(&rows, "2");
    for (key, value) in [
        ("InTables", "Gthr+PropertyStore"),
        ("ItemType", "ActivityHistoryItem"),
        ("Store", "activityhistory"),
        ("ActivityApp", "Notepad"),
        ("ActivityText", "notes.txt"),
        (
            "ActivityContentURI",
            "file:///C:/Users/alice/Documents/notes.txt",
        ),
        ("ActivityStartTime", "2024-03-02T10:00:00Z"),
        ("ActivityEndTime", "2024-03-02T10:30:00Z"),
        (
            "OtherProperties",
            "System_ActivityHistory_ActiveDuration=18000000000",
        ),
        ("GatherFlags", "16777568"),
    ] {
        assert_eq!(activity[key], value, "{key}");
    }
    // Values that don't fit their types: kept, and said
    let report = row(&rows, "4");
    assert_eq!(report["DateModified"], "2024-03-03T11:00:00Z");
    assert_eq!(report["DateAccessed"], "");
    assert_eq!(report["Size"], "1234");
    assert_eq!(report["Priority"], "40");
    assert_eq!(report["OtherProperties"], "ColumnId_9999=DEADBEEF");
    assert_eq!(
        report["Problems"],
        "System_DateModified: the time is stored in the other byte order than the schema's; \
         System_DateAccessed: a VT_FILETIME value stored as 3 bytes could not be decoded; kept as stored; \
         ColumnId_9999: no metadata row names this property; kept as stored"
    );
    let removed = row(&rows, "3");
    assert_eq!(removed["InTables"], "Gthr");
    assert_eq!(removed["DeletedCount"], "1");
    assert_eq!(
        removed["GatherPath"],
        "file:C:/Users/alice/Documents/deleted.txt"
    );
    assert_eq!(
        (removed["User"].as_str(), removed["UserSource"].as_str()),
        ("alice", "GatherPath")
    );
    // The logs are read, never checkpointed or deleted; no -shm is made
    assert_eq!(snapshot(&logged), before);
    // The same databases without their logs hold the first item only
    let bare = temp.path().join("bare");
    synthetic(&bare, false);
    let r = run(&["parse-sqlite", "windows-search", "-d", arg(&bare)]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(r.all().contains("Indexed items: 1"), "{}", r.all());
    assert!(!r.all().contains("write-ahead log"), "{}", r.all());
    // The JSON of the logged item 4: the undecodable bytes stay in hexadecimal
    let r = run(&[
        "parse-sqlite",
        "windows-search",
        "-f",
        arg(&logged.join("Windows.db")),
        "-t",
        "jsonl",
    ]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let records = jsonl(&r.stdout);
    let record = records.iter().find(|r| r["DocumentID"] == 4).unwrap();
    let accessed = record["Properties"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["Name"] == "System_DateAccessed")
        .unwrap();
    assert_eq!(accessed["Value"], "010203");
    assert!(accessed.get("Time").is_none());
    let unknown = record["Properties"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["Name"] == "ColumnId_9999")
        .unwrap();
    assert_eq!(unknown["Type"], "Unknown");
    assert_eq!(unknown["ID"], Value::Null);
}

#[test]
fn bad_wal_checksums_report_each_affected_database_and_keep_readable_items() {
    let temp = tempfile::tempdir().unwrap();
    for (corrupt_store, corrupt_gather, expected) in [
        (false, false, 4),
        (true, false, 4),
        (false, true, 3),
        (true, true, 1),
    ] {
        synthetic(temp.path(), true);
        for (corrupt, name) in [
            (corrupt_store, "Windows.db-wal"),
            (corrupt_gather, "Windows-gather.db-wal"),
        ] {
            if corrupt {
                let path = temp.path().join(name);
                let mut wal = std::fs::read(&path).unwrap();
                wal[100] ^= 1; // Inside the first frame, length and header intact.
                std::fs::write(path, wal).unwrap();
            }
        }
        let before = snapshot(temp.path());
        let r = run(&[
            "parse-sqlite",
            "windows-search",
            "-d",
            arg(temp.path()),
            "-t",
            "jsonl",
        ]);
        assert_eq!(r.code, 0, "{}", r.stderr);
        let items = jsonl(&r.stdout);
        assert_eq!(items.len(), expected);
        assert_eq!(items[0]["PropertyCount"], 12);
        assert_eq!(
            r.stderr.contains("Windows.db-wal: ignored 1 of 1"),
            corrupt_store,
            "{}",
            r.stderr
        );
        assert_eq!(
            r.stderr.contains("Windows-gather.db-wal: ignored 2 of 2"),
            corrupt_gather,
            "{}",
            r.stderr
        );
        assert_eq!(snapshot(temp.path()), before);
    }
}

#[test]
fn each_command_names_the_other_for_the_other_format() {
    let temp = tempfile::tempdir().unwrap();
    let edb = unpack("plaso/Windows.edb", &temp.path().join("old"), "Windows.edb");
    let r = run(&["parse-sqlite", "windows-search", "-f", arg(&edb)]);
    assert_eq!(r.code, 1, "{}", r.all());
    assert!(
        r.all().contains(
            "Not read: Windows.edb: the ESE index of Windows 7 to Windows 11 21H2, which parse-ese windows-search reads"
        ),
        "{}",
        r.all()
    );
    assert!(
        r.all()
            .contains("ESE indexes left for parse-ese windows-search: 1"),
        "{}",
        r.all()
    );
    // -d finds both formats and reads its own
    museum(&temp.path().join("new"));
    let r = run(&["parse-sqlite", "windows-search", "-d", arg(temp.path())]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(
        r.all().contains("Windows Search databases: 3"),
        "{}",
        r.all()
    );
    assert!(r.all().contains("Indexed items: 572"), "{}", r.all());
    assert!(
        r.all().contains("Not read: old/Windows.edb: the ESE index"),
        "{}",
        r.all()
    );
    let r = run(&["parse-ese", "windows-search", "-d", arg(temp.path())]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(r.all().contains("Indexed items: 339"), "{}", r.all());
    assert!(
        r.all().contains(
            "Not read: new/Windows.db, new/Windows-gather.db: the SQLite index of Windows 11 22H2 and later, which parse-sqlite windows-search reads"
        ),
        "{}",
        r.all()
    );
    // What is no index at all
    let text = temp.path().join("text/Windows.db");
    std::fs::create_dir_all(text.parent().unwrap()).unwrap();
    std::fs::write(&text, b"not a database at all\n").unwrap();
    let r = run(&["parse-sqlite", "windows-search", "-f", arg(&text)]);
    assert_eq!(r.code, 1, "{}", r.all());
    assert!(
        r.all().contains(
            "Not read as a Windows Search index: Windows.db: not an SQLite database (no SQLite signature)"
        ),
        "{}",
        r.all()
    );
    // Another program's SQLite database under the index's name
    let mut data = Vec::new();
    GzDecoder::new(
        std::fs::File::open(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("test_files/browser/chromium150/History.gz"),
        )
        .unwrap(),
    )
    .read_to_end(&mut data)
    .unwrap();
    let other = temp.path().join("other/Windows.db");
    std::fs::create_dir_all(other.parent().unwrap()).unwrap();
    std::fs::write(&other, data).unwrap();
    let r = run(&["parse-sqlite", "windows-search", "-f", arg(&other)]);
    assert_eq!(r.code, 1, "{}", r.all());
    assert!(
        r.all()
            .contains("no Windows Search property store (SystemIndex_1_PropertyStore)"),
        "{}",
        r.all()
    );
    let empty = temp.path().join("nothing");
    std::fs::create_dir_all(&empty).unwrap();
    let r = run(&["parse-sqlite", "windows-search", "-d", arg(&empty)]);
    assert_eq!(r.code, 1, "{}", r.all());
    assert!(
        r.all().contains(
            "No Windows Search databases (Windows.db, Windows-gather.db, Windows.edb) were found in"
        ),
        "{}",
        r.all()
    );
}

#[test]
fn help_names_the_command_and_its_options() {
    let r = run(&["parse-sqlite", "--help"]);
    assert!(r.all().contains("windows-search"), "{}", r.stdout);
    let r = run(&["parse-sqlite", "windows-search", "--help"]);
    assert_eq!(r.code, 0);
    for text in [
        "juntei parse-sqlite windows-search <INPUT> [OPTIONS]",
        "-d, --directory <DIR>",
        "-f, --file <FILE>",
        "-o, --output <FILE>",
        "-t, --output-type <TYPE>",
        "-C, --clobber",
        "Windows-gather.db",
    ] {
        assert!(r.all().contains(text), "{text}\n{}", r.stdout);
    }
    let r = run(&["parse-ese", "windows-search", "--help"]);
    assert!(!r.all().contains("include-sqlite"), "{}", r.stdout);
}

#[test]
fn auto_parse_writes_both_formats_to_one_table_and_the_timeline() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("evidence");
    // HOST1: Windows 11 22H2 and later
    museum(&root.join("HOST1").join(SEARCH_DIR));
    // HOST2: an upgraded system with the old ESE index left beside the SQLite one
    let search2 = root.join("HOST2").join(SEARCH_DIR);
    unpack("plaso/Windows.edb", &search2, "Windows.edb");
    synthetic(&search2, true);
    for host in ["HOST1", "HOST2"] {
        std::fs::create_dir_all(root.join(host).join("C/Windows/System32")).unwrap();
    }
    let before = snapshot(&root);
    let output = temp.path().join("out");
    let combined = temp.path().join("all.jsonl");
    let r = run(&[
        "auto-parse",
        "-d",
        arg(&root),
        "-o",
        arg(&output),
        "-t",
        "csv",
        "-j",
        arg(&combined),
        "-T",
        "2",
        "-q",
    ]);
    assert!(r.code == 0 || r.code == 1, "{}", r.all());
    let manifest: Value =
        serde_json::from_str(&std::fs::read_to_string(output.join("manifest.json")).unwrap())
            .unwrap();
    let tasks: Vec<&Value> = manifest["Tasks"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|task| task["Artifact"] == "windows-search" && task["Purpose"] == "artifact")
        .collect();
    assert_eq!(tasks.len(), 2, "{tasks:?}");
    for task in &tasks {
        assert_eq!(task["Category"], "FileExistence");
        assert_eq!(task["Status"], "succeeded", "{task}");
        let command: Vec<&str> = task["Command"]
            .as_array()
            .unwrap()
            .iter()
            .map(|arg| arg.as_str().unwrap())
            .collect();
        assert_eq!(command[1..3], ["parse-ese", "windows-search"]);
        assert!(command.contains(&"--include-sqlite"), "{command:?}");
    }
    let (header, rows) = csv_rows(&output.join("HOST1/FileExistence/WindowsSearch.csv"));
    assert_eq!(header.join(","), ESE_HEADER);
    assert_eq!(rows.len(), 572);
    assert!(rows.iter().all(|r| r["SourceFile"] == SOURCE_FILE));
    assert_eq!(
        row(&rows, "105")["GatherTime"],
        "2023-05-09T15:05:01.648190800Z"
    );
    // One table, both formats
    let (_, rows) = csv_rows(&output.join("HOST2/FileExistence/WindowsSearch.csv"));
    let mut sources: BTreeMap<&str, usize> = BTreeMap::new();
    for r in &rows {
        *sources.entry(r["SourceFile"].as_str()).or_default() += 1;
    }
    assert_eq!(
        sources,
        BTreeMap::from([
            (SOURCE_FILE, 4),
            (
                "ProgramData/Microsoft/Search/Data/Applications/Windows/Windows.edb",
                339
            ),
        ])
    );
    let all = jsonl(&std::fs::read_to_string(&combined).unwrap());
    let items: Vec<_> = all
        .iter()
        .filter(|r| r["Artifact"] == "windows-search")
        .collect();
    assert_eq!(items.len(), 572 + 339 + 4);
    assert!(items.iter().all(|r| r["Properties"].is_array()));
    assert_eq!(snapshot(&root), before);

    // super-timeline from the native output: the same adapter for both formats
    let timeline = temp.path().join("timeline.jsonl");
    let r = run(&[
        "super-timeline",
        "--no-compression",
        "-d",
        arg(&output),
        "--artifact",
        "windows-search",
        "-o",
        arg(&timeline),
        "-t",
        "jsonl",
        "-K",
        "-q",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    let events = jsonl(&std::fs::read_to_string(&timeline).unwrap());
    let mut types: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    for event in &events {
        assert_eq!(event["Artifact"], "windows-search");
        assert!(!event["Timestamp"].as_str().unwrap().starts_with("1601-"));
        if event["SourceFile"] == SOURCE_FILE {
            *types
                .entry((
                    event["Comp"].as_str().unwrap(),
                    event["TimestampType"].as_str().unwrap(),
                ))
                .or_default() += 1;
        }
    }
    let expected = [
        (("HOST1", "Item indexed by Windows Search"), 568),
        (
            (
                "HOST1",
                "Indexed item last modified (file system time recorded by Windows Search)",
            ),
            567,
        ),
        (
            (
                "HOST1",
                "Indexed item created (file system time recorded by Windows Search)",
            ),
            567,
        ),
        (
            (
                "HOST1",
                "Indexed item last accessed (file system time recorded by Windows Search)",
            ),
            567,
        ),
        // The WinRT root's one-tick placeholder is not a file modification.
        (("HOST1", "Indexed item last modified (gatherer record)"), 0),
        (("HOST2", "Item indexed by Windows Search"), 3),
        (
            ("HOST2", "Indexed activity history start (Windows Search)"),
            1,
        ),
        (
            ("HOST2", "Indexed activity history end (Windows Search)"),
            1,
        ),
        (("HOST2", "Indexed item last modified (gatherer record)"), 2),
    ];
    for (key, count) in expected {
        assert_eq!(
            types.get(&key).copied().unwrap_or(0),
            count,
            "{key:?}\n{types:?}"
        );
    }
    let activity = events
        .iter()
        .find(|e| e["TimestampType"] == "Indexed activity history start (Windows Search)")
        .unwrap();
    assert_eq!(activity["Timestamp"], "2024-03-02T10:00:00.000000000Z");
    assert_eq!(activity["Details"]["ActivityApp"], "Notepad");
}

#[test]
fn clobber_refuses_database_companions_and_their_aliases() {
    let temp = tempfile::tempdir().unwrap();
    synthetic(temp.path(), true);
    let db = temp.path().join("Windows.db");
    for base in ["Windows.db", "Windows-gather.db"] {
        for suffix in ["", "-wal", "-SHM", "-Journal"] {
            let path = temp.path().join(format!("{base}{suffix}"));
            if !path.exists() {
                std::fs::write(&path, b"preserve this companion").unwrap();
            }
            let before = sha256(&path);
            let alias = temp.path().join(format!("{base}{suffix}-report.csv"));
            std::fs::hard_link(&path, &alias).unwrap();
            let check = |out: &Path| {
                let r = run(&[
                    "parse-sqlite",
                    "windows-search",
                    "-f",
                    arg(&db),
                    "-C",
                    "-o",
                    arg(out),
                ]);
                assert_eq!(r.code, 1, "{}", r.all());
                assert!(r.all().contains("also an input file"), "{}", r.all());
                assert_eq!(sha256(&path), before);
            };
            check(&path);
            check(&alias);
            #[cfg(unix)]
            {
                let link = temp.path().join(format!("{base}{suffix}-link.csv"));
                std::os::unix::fs::symlink(&path, &link).unwrap();
                check(&link);
            }
        }
    }
}
