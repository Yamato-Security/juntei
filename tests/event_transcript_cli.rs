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

//! `parse-sqlite event-transcript` against the databases in `test_files/event_transcript/` (its
//! README says what each holds and the independent readings every value below was checked
//! against).

use flate2::read::GzDecoder;
use serde_json::{Value, json};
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

/// Where Windows keeps the database, below the volume.
const ET_DIR: &str = "ProgramData/Microsoft/Diagnosis/EventTranscript";
const DB: &str = "EventTranscript.db";
const USER: &str = "S-1-5-21-1000000001-1000000002-1000000003-1000";
const NOTEPAD: &str = "Microsoft.WindowsNotepad_11.2609.11.0_arm64__8wekyb3d8bbwe";

/// The gzipped files of `test_files/event_transcript/<fixture>/`, decompressed into
/// `directory` under their own names.
fn unpack(fixture: &str, directory: &Path) -> PathBuf {
    std::fs::create_dir_all(directory).unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("test_files/event_transcript")
        .join(fixture);
    for entry in std::fs::read_dir(&source).unwrap() {
        let path = entry.unwrap().path();
        let Some(name) = path
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(|n| n.strip_suffix(".gz"))
        else {
            continue;
        };
        let mut data = Vec::new();
        GzDecoder::new(std::fs::File::open(&path).unwrap())
            .read_to_end(&mut data)
            .unwrap();
        std::fs::write(directory.join(name), data).unwrap();
    }
    directory.to_path_buf()
}

fn sha256(path: &Path) -> String {
    let digest = Sha256::digest(std::fs::read(path).unwrap());
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

/// SHA-256 of the uncompressed files (the README lists them).
const HASHES: [(&str, &str); 7] = [
    (
        "plaso/EventTranscript.db",
        "6b3ffba99cbbad22aaeae243926b20a7ac771411ae17e45c7ec50d23366d5905",
    ),
    (
        "vm/EventTranscript.db",
        "63f6f25bf22c26b4a133144eb97d82625d38f8d2f5de3746b232007c6c0e1a66",
    ),
    (
        "vm/EventTranscript.db-wal",
        "ae887a630b338f331b238b1ce08e7362ea02fd2ffced17786e87623125cef5d6",
    ),
    (
        "synthetic/windows11/EventTranscript.db",
        "da8e88ee884da96ef23d6eb676fb1e5782f7387e15d543cd40eae9d026fccb82",
    ),
    (
        "synthetic/windows11/EventTranscript.db-wal",
        "d05852a865fd7c33d0f3704d49292e259a21b27c161e803e6c259b0e8b7ef835",
    ),
    (
        "synthetic/events-only/EventTranscript.db",
        "31e1cd372f646eddbdc3b51f741f79e2940e04dc65c440db30b9f178579eae80",
    ),
    (
        "synthetic/not-transcript/EventTranscript.db",
        "ef20ecb1b8804a1fac81e219d99fd8f2ed78fe6e107f3d4bb62e181224a2b53c",
    ),
];

/// Every fixture below `root`, each in its own folder; the hash of each file.
fn all_fixtures(root: &Path) -> Vec<(PathBuf, &'static str)> {
    for fixture in [
        "plaso",
        "vm",
        "synthetic/windows11",
        "synthetic/events-only",
        "synthetic/not-transcript",
    ] {
        unpack(fixture, &root.join(fixture));
    }
    HASHES
        .iter()
        .map(|(name, hash)| (root.join(name), *hash))
        .collect()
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

fn arg(path: &Path) -> &str {
    path.to_str().unwrap()
}

fn records_of(path: &Path) -> Run {
    run(&[
        "parse-sqlite",
        "event-transcript",
        "-f",
        arg(path),
        "-t",
        "jsonl",
    ])
}

#[test]
fn plasos_public_database_gives_the_values_plaso_expects() {
    let temp = tempfile::tempdir().unwrap();
    let dir = unpack("plaso", temp.path());
    let out = temp.path().join("records.jsonl");
    let r = run(&[
        "parse-sqlite",
        "event-transcript",
        "-d",
        arg(&dir),
        "-o",
        arg(&out),
        "-t",
        "jsonl",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    for line in [
        "Diagnostic data databases: 1\n",
        "Databases read: 1\n",
        "Events: 2,526\n",
        "Event names: 142\n",
        "Producers: Microsoft Edge 983, Windows 1,543\n",
        "User SIDs: 6\n",
        "Event times: 2021-08-17T11:27:06.257334700Z to 2021-08-19T22:58:01.874861700Z\n",
        // The file was collected without its -wal file: said once, not an error
        "EventTranscript.db: no -wal file beside it",
    ] {
        assert!(r.all().contains(line), "{line}\n{}", r.all());
    }
    assert!(!r.all().contains("Records with problems"), "{}", r.all());
    let records = jsonl(&std::fs::read_to_string(&out).unwrap());
    // plaso's test: 2,526 events, and these values of the first
    assert_eq!(records.len(), 2526);
    let first = &records[0];
    for (key, value) in [
        ("SourceFile", json!(DB)),
        ("Status", json!("Live")),
        ("Time", json!("2021-08-17T11:27:06.257334700Z")),
        (
            "EventName",
            json!("TelClientSyntheticScenario.AcceptingScenario_0"),
        ),
        ("EventNameHash", json!(2_681_079_708_u64)),
        ("Producer", json!("Windows")),
        ("ProducerID", json!(1)),
        (
            "ProviderGroupGUID",
            json!("4F50731A-89CF-4782-B3E0-DCE8C90476BA"),
        ),
        ("ProviderGroupID", json!(1)),
        ("LoggingBinary", json!("?unknown?")),
        ("FriendlyLoggingBinary", json!("?unknown?")),
        ("UserSID", Value::Null),
        ("Tags", json!(["Product and Service Performance"])),
        ("EventKeywords", json!(0x8000_0000_0000_u64)),
        ("IsCore", json!(0)),
        ("CompressedPayloadSize", json!(50)),
        ("RowID", json!(1)),
        ("Problems", Value::Null),
    ] {
        assert_eq!(first[key], value, "{key}");
    }
    // The payload is kept as the object it is
    let payload = &first["Payload"];
    assert_eq!(payload["ver"], "4.0");
    assert_eq!(payload["iKey"], "o:0a89d516ae714e01ae89c96d185e9ae3");
    assert_eq!(payload["name"], first["EventName"]);
    assert_eq!(payload["time"], "2021-08-17T11:27:06.2573347Z");
    assert_eq!(
        payload["data"]["ScenarioName"],
        "RDP Diagnostics Start Desktop OD V8"
    );
    // The last event
    let last = &records[2525];
    assert_eq!(last["RowID"], 2526);
    assert_eq!(last["Time"], "2021-08-19T22:58:01.874861700Z");
    assert_eq!(
        last["EventName"],
        "Win32kTraceLogging.AppInteractivitySummary"
    );
    // Every event's time is its payload's time
    for record in &records {
        let time = record["Time"].as_str().unwrap();
        let stored = record["Payload"]["time"].as_str().unwrap();
        assert_eq!(
            time.trim_end_matches('Z').trim_end_matches('0'),
            stored.trim_end_matches('Z').trim_end_matches('0'),
            "{record}"
        );
        assert!(record["Payload"].is_object(), "{record}");
    }
    // The NUL some friendly names end with is dropped
    assert!(records.iter().all(|r| {
        r["FriendlyLoggingBinary"]
            .as_str()
            .is_none_or(|name| !name.contains('\0'))
    }));
    let edge = records
        .iter()
        .filter(|r| r["FriendlyLoggingBinary"] == "Microsoft Edge")
        .count();
    assert_eq!(edge, 644);
    // Well-known SIDs are named, local accounts are not
    let system = records.iter().find(|r| r["UserSID"] == "S-1-5-18").unwrap();
    assert_eq!(system["User"], "NT AUTHORITY\\SYSTEM");
    assert_eq!(system["UserSource"], "WellKnownSID");
    let account = records
        .iter()
        .find(|r| {
            r["UserSID"]
                .as_str()
                .is_some_and(|s| s.starts_with("S-1-5-21-"))
        })
        .unwrap();
    assert!(account["User"].is_null() && account["UserSource"].is_null());
    // Tags in English, several per event
    let browsing = records
        .iter()
        .filter(|r| {
            r["Tags"]
                .as_array()
                .is_some_and(|tags| tags.contains(&json!("Browsing History")))
        })
        .count();
    assert_eq!(browsing, 539);
    assert_eq!(records.iter().filter(|r| r["Tags"].is_null()).count(), 9);
}

#[test]
fn the_lab_vms_events_are_read_with_their_wal_file() {
    let temp = tempfile::tempdir().unwrap();
    let dir = unpack("vm", &temp.path().join("C").join(ET_DIR));
    let out = temp.path().join("records.jsonl");
    let r = run(&[
        "parse-sqlite",
        "event-transcript",
        "-d",
        arg(temp.path()),
        "-o",
        arg(&out),
        "-t",
        "jsonl",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    for line in [
        "Databases read: 1 (1 with a -wal file applied)\n",
        "Events: 6\n",
        "Event names: 6\n",
        "Producers: Windows 6\n",
        "User SIDs: 1\n",
        "Event times: 2026-12-22T23:10:23.215085800Z to 2026-12-22T23:16:59.378633900Z\n",
    ] {
        assert!(r.all().contains(line), "{line}\n{}", r.all());
    }
    let records = jsonl(&std::fs::read_to_string(&out).unwrap());
    let found: Vec<(i64, &str, &str, &str, Value)> = records
        .iter()
        .map(|r| {
            (
                r["RowID"].as_i64().unwrap(),
                r["Time"].as_str().unwrap(),
                r["EventName"].as_str().unwrap(),
                r["LoggingBinary"].as_str().unwrap(),
                r["UserSID"].clone(),
            )
        })
        .collect();
    assert_eq!(
        found,
        [
            (
                1,
                "2026-12-22T23:10:23.330459100Z",
                "TelClientSynthetic.EventTranscriptEnabled_0",
                "svchost_?diagtrack.dll?",
                Value::Null
            ),
            (
                2,
                "2026-12-22T23:10:23.331238300Z",
                "TelClientSynthetic.ReentrancyMonitor_EventOverThreshold_0",
                "svchost_?diagtrack.dll?",
                Value::Null
            ),
            (
                3,
                "2026-12-22T23:10:23.215085800Z",
                "Microsoft.Windows.Security.CodeIntegrity.Activity.WespSubject",
                "CI.dll",
                json!(USER)
            ),
            (
                10,
                "2026-12-22T23:13:07.862681300Z",
                "Microsoft.Windows.Shell.HardwareRequirements.MeetsRequirementResult",
                "svchost_?tquery.dll?",
                json!(USER)
            ),
            (
                11,
                "2026-12-22T23:16:22.246016800Z",
                "Microsoft.NotepadApp.ProcessLaunchStart",
                NOTEPAD,
                json!(USER)
            ),
            (
                14,
                "2026-12-22T23:16:59.378633900Z",
                "Win32kTraceLogging.AppInteractivitySummary",
                NOTEPAD,
                json!(USER)
            ),
        ]
    );
    for record in &records {
        assert_eq!(record["SourceFile"], format!("C/{ET_DIR}/{DB}"));
        assert_eq!(record["Status"], "Live");
        assert!(record["Problems"].is_null(), "{record}");
    }
    // The friendly name without its NUL, the provider group of code integrity events
    assert_eq!(
        records[0]["FriendlyLoggingBinary"],
        "Microsoft Windows Diagnostics Tracking"
    );
    assert_eq!(
        records[2]["ProviderGroupGUID"],
        "C7DE053A-0C2E-4A44-91A2-5222EC2ECDF1"
    );
    assert_eq!(records[2]["IsCore"], 1);
    assert_eq!(
        records[4]["Tags"],
        json!([
            "Product and Service Performance",
            "Product and Service Usage"
        ])
    );
    // The telemetry client's clock was about 4 days and 10 hours behind the system clock: the
    // app's own times in the payload show it (see the README)
    assert_eq!(
        records[5]["Payload"]["data"]["AggregationStartTime"],
        "2026-12-27T09:12:13.7845383Z"
    );
    // The identifiers replaced in the fixture
    let text = std::fs::read_to_string(&out).unwrap();
    for replaced in [
        "s:00000000-0000-4000-8000-00000000D001",
        "w:00000000-0000-4000-8000-00000000A001",
        "Contoso Virtual Machine",
    ] {
        assert!(text.contains(replaced), "{replaced}");
    }
    // Without its -wal file only the events checkpointed into the database are there
    std::fs::remove_file(dir.join(format!("{DB}-wal"))).unwrap();
    let r = records_of(&dir.join(DB));
    assert_eq!(r.code, 0, "{}", r.all());
    let ids: Vec<i64> = jsonl(&r.stdout)
        .iter()
        .map(|r| r["RowID"].as_i64().unwrap())
        .collect();
    assert_eq!(ids, [1, 2, 3]);
    assert!(
        r.stderr
            .contains("EventTranscript.db: no -wal file beside it: the database is in WAL mode"),
        "{}",
        r.stderr
    );
}

#[test]
fn csv_json_and_jsonl_hold_the_same_records_and_leave_the_sources_unchanged() {
    let temp = tempfile::tempdir().unwrap();
    let files = all_fixtures(temp.path());
    for (path, hash) in &files {
        assert_eq!(&sha256(path), hash, "{}", path.display());
    }
    let csv = temp.path().join("records.csv");
    let json = temp.path().join("records.json");
    let jsonl_path = temp.path().join("records.jsonl");
    for (path, kind) in [(&csv, "csv"), (&json, "json"), (&jsonl_path, "jsonl")] {
        let r = run(&[
            "parse-sqlite",
            "event-transcript",
            "-d",
            arg(temp.path()),
            "-o",
            arg(path),
            "-t",
            kind,
        ]);
        assert_eq!(r.code, 0, "{kind}: {}", r.all());
        for line in [
            "Databases read: 4 (2 with a -wal file applied)\n",
            "Not diagnostic data databases: 1\n",
            "Events: 2,543\n",
        ] {
            assert!(r.all().contains(line), "{kind}: {line}\n{}", r.all());
        }
    }
    let (header, rows) = csv_rows(&csv);
    let lines = jsonl(&std::fs::read_to_string(&jsonl_path).unwrap());
    let pretty: Vec<Value> =
        serde_json::Deserializer::from_str(&std::fs::read_to_string(&json).unwrap())
            .into_iter::<Value>()
            .map(Result::unwrap)
            .collect();
    assert_eq!(lines.len(), 2543 + 3 + 1);
    assert_eq!(lines.len(), rows.len());
    assert_eq!(pretty, lines);
    for (csv_row, record) in rows.iter().zip(&lines) {
        let object = record.as_object().unwrap();
        assert_eq!(
            object.keys().collect::<Vec<_>>(),
            header.iter().collect::<Vec<_>>()
        );
        for (key, cell) in csv_row {
            let text = match &object[key] {
                Value::Null => String::new(),
                Value::String(s) => s.clone(),
                Value::Array(items) => items
                    .iter()
                    .map(|item| item.as_str().unwrap().to_string())
                    .collect::<Vec<_>>()
                    .join(", "),
                // The payload as compact JSON, the same object
                other @ Value::Object(_) => {
                    assert_eq!(&serde_json::from_str::<Value>(cell).unwrap(), other);
                    other.to_string()
                }
                other => other.to_string(),
            };
            assert_eq!(cell, &text, "{key} of {csv_row:?}");
        }
        // Numbers stay numbers
        for key in [
            "RowID",
            "EventNameHash",
            "EventKeywords",
            "IsCore",
            "CompressedPayloadSize",
        ] {
            assert!(
                object[key].is_null() || object[key].is_number(),
                "{key}: {}",
                object[key]
            );
        }
    }
    for (path, hash) in &files {
        assert_eq!(&sha256(path), hash, "{}", path.display());
    }
    // A file given alone is shown by its name
    let r = records_of(&temp.path().join("vm").join(DB));
    assert_eq!(r.code, 0, "{}", r.all());
    let records = jsonl(&r.stdout);
    assert_eq!(records.len(), 6);
    assert!(records.iter().all(|r| r["SourceFile"] == DB));
}

#[test]
fn reused_ids_do_not_assign_a_new_producer_or_group_to_an_old_event() {
    let temp = tempfile::tempdir().unwrap();
    let dir = unpack("synthetic/reused-ids", temp.path());
    let r = records_of(&dir.join("EventTranscript.db"));
    assert_eq!(r.code, 0, "{}", r.all());
    let rows = jsonl(&r.stdout);
    assert_eq!(rows.len(), 2);
    let live = rows.iter().find(|r| r["Status"] == "Live").unwrap();
    assert_eq!(live["Producer"], "Second");
    assert_eq!(
        live["ProviderGroupGUID"],
        "00000000-0000-4000-8000-000000000002"
    );
    assert!(live["Problems"].is_null());
    let old = rows.iter().find(|r| r["Status"] == "Deleted").unwrap();
    assert_eq!(old["EventName"], "First.Event");
    assert_eq!(old["ProducerID"], 1);
    assert_eq!(old["ProviderGroupID"], 1);
    assert!(
        old["Producer"].is_null() && old["ProviderGroupGUID"].is_null(),
        "{old}"
    );
    let problems = old["Problems"].as_str().unwrap();
    assert!(
        problems.contains("producer_id 1") && problems.contains("provider_group_id 1"),
        "{problems}"
    );
}

#[test]
fn synthetic_events_cover_lookups_unusual_values_and_recovered_rows() {
    let temp = tempfile::tempdir().unwrap();
    let dir = unpack("synthetic/windows11", temp.path());
    let out = temp.path().join("records.jsonl");
    let r = run(&[
        "parse-sqlite",
        "event-transcript",
        "-d",
        arg(&dir),
        "-o",
        arg(&out),
        "-t",
        "jsonl",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    for line in [
        "EventTranscript.db: -wal file: 12 frames after its last commit (a transaction that never committed) were not applied",
        "Events: 10\n",
        "Events without a time: 2\n",
        "Deleted events recovered: 3\n",
        "Uncommitted WAL rows: 1\n",
        "Records with problems: 5\n",
    ] {
        assert!(r.all().contains(line), "{line}\n{}", r.all());
    }
    let records = jsonl(&std::fs::read_to_string(&out).unwrap());
    let live: Vec<&Value> = records.iter().filter(|r| r["Status"] == "Live").collect();
    let ids: Vec<i64> = live.iter().map(|r| r["RowID"].as_i64().unwrap()).collect();
    assert_eq!(ids, [1, 2, 3, 4, 5, 6, 7, 8, 9, 12]);
    // A system event: no SID, no user; the friendly name without its NUL
    assert!(live[0]["UserSID"].is_null() && live[0]["User"].is_null());
    assert_eq!(
        live[0]["FriendlyLoggingBinary"],
        "Contoso Telemetry Service"
    );
    assert_eq!(live[0]["Time"], "2026-12-26T23:06:40Z");
    // Two tags, the duplicate tag row once, the English name over the Japanese one; a category
    assert_eq!(
        live[1]["Tags"],
        json!(["Product and Service Usage", "Browsing History"])
    );
    assert_eq!(live[0]["Tags"], json!(["Product and Service Performance"]));
    assert_eq!(live[1]["Categories"], json!(["Contoso Category"]));
    assert_eq!(live[1]["UserSID"], USER);
    // Microsoft Edge's producer and provider group
    assert_eq!(live[2]["Producer"], "Microsoft Edge");
    assert_eq!(live[2]["ProducerID"], 1000);
    assert_eq!(
        live[2]["ProviderGroupGUID"],
        "780DDDC8-18A1-5781-895A-A690464FA89C"
    );
    assert_eq!(live[2]["User"], "NT AUTHORITY\\SYSTEM");
    // IDs pointing nowhere keep their numbers; a tag without a description too; the extra
    // columns with a value
    assert!(live[3]["Producer"].is_null() && live[3]["ProviderGroupGUID"].is_null());
    assert_eq!(live[3]["ProducerID"], 77);
    assert_eq!(live[3]["Tags"], json!(["99"]));
    assert_eq!(live[3]["OtherColumns"], json!({"extra1": "x1"}));
    assert_eq!(
        live[3]["Problems"],
        "producer_id 77 is not in producers; provider_group_id 99 is not in provider_groups"
    );
    // Payloads that are no JSON object: kept as text
    assert_eq!(live[4]["Payload"], "{\"ver\":\"4.0\",\"name\":");
    assert!(
        live[4]["Problems"]
            .as_str()
            .unwrap()
            .starts_with("payload: not JSON"),
        "{}",
        live[4]["Problems"]
    );
    assert_eq!(live[5]["Payload"], "[1,2,3]");
    assert_eq!(
        live[5]["Problems"],
        "payload: JSON that is not an object, kept as text"
    );
    // No time (0), and a time that is text: the event stays, without a time
    assert!(live[6]["Time"].is_null() && live[6]["Problems"].is_null());
    assert!(live[7]["Time"].is_null());
    assert_eq!(
        live[7]["Problems"],
        "timestamp: \"yesterday\" is not a FILETIME"
    );
    // A payload over 1 MiB: its first MiB, as text
    assert_eq!(live[8]["Payload"].as_str().unwrap().len(), 1024 * 1024);
    assert_eq!(
        live[8]["Problems"],
        "payload: 1,048,622 bytes; only the first 1,048,576 kept, as text"
    );
    // Only in the -wal file
    assert_eq!(live[9]["EventName"], "Contoso.App.DocumentClosed");
    // Events deleted before the last checkpoint and in the -wal file
    let deleted: Vec<(i64, &str, &str)> = records
        .iter()
        .filter(|r| r["Status"] == "Deleted")
        .map(|r| {
            (
                r["RowID"].as_i64().unwrap(),
                r["EventName"].as_str().unwrap(),
                r["Time"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        deleted,
        [
            (13, "Contoso.Pruned.Event", "2026-12-26T23:07:45Z"),
            (10, "Contoso.Old.Event", "2026-12-16T23:06:40Z"),
            (11, "Contoso.Old.Event", "2026-12-15T23:06:40Z"),
        ]
    );
    for record in records.iter().filter(|r| r["Status"] == "Deleted") {
        assert_eq!(record["Confidence"], "High");
        assert_eq!(record["UserSID"], USER);
        assert!(record["RecoveredFrom"].is_string());
    }
    // An older copy of a live event is no deleted event
    assert_eq!(records.iter().filter(|r| r["RowID"] == 9).count(), 1);
    // A transaction that never committed: marked, never Live
    let pending: Vec<&Value> = records
        .iter()
        .filter(|r| r["Status"] == "Uncommitted")
        .collect();
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0]["RowID"], 14);
    assert_eq!(pending[0]["EventName"], "Contoso.Never.Committed");
    assert!(
        pending[0]["RecoveredFrom"]
            .as_str()
            .unwrap()
            .contains("uncommitted WAL frame")
    );
}

#[test]
fn a_null_producer_id_does_not_link_an_event_by_physical_row_number() {
    let temp = tempfile::tempdir().unwrap();
    let base = unpack("synthetic/windows11", temp.path()).join(DB);
    let db = temp.path().join("without-wal.db");
    // A rowid alias has a NULL placeholder in the record. Make this an
    // ordinary nullable column in each copy of the schema in the base file.
    let mut bytes = std::fs::read(&base).unwrap();
    let create = b"CREATE TABLE producers";
    let key = b"PRIMARY KEY";
    for start in 0..=bytes.len() - create.len() {
        if &bytes[start..start + create.len()] == create {
            let offset = start
                + bytes[start..]
                    .windows(key.len())
                    .position(|w| w == key)
                    .unwrap();
            bytes[offset..offset + key.len()].fill(b' ');
        }
    }
    std::fs::write(&db, bytes).unwrap();
    let r = records_of(&db);
    assert_eq!(r.code, 0, "{}", r.all());
    let records = jsonl(&r.stdout);
    let first = records
        .iter()
        .find(|r| r["RowID"] == 1 && r["Status"] == "Live")
        .unwrap();
    assert_eq!(first["ProducerID"], 1);
    assert!(first["Producer"].is_null());
    assert!(
        first["Problems"]
            .as_str()
            .unwrap()
            .contains("producer_id 1 is not in producers")
    );
}

#[test]
fn events_persisted_alone_does_not_identify_a_transcript() {
    let temp = tempfile::tempdir().unwrap();
    let db = unpack("synthetic/events-only", temp.path()).join(DB);
    let mut bytes = std::fs::read(&db).unwrap();
    // Keep the SQLite layout, but remove both event-name columns.
    for i in 0..=bytes.len() - 15 {
        if &bytes[i..i + 15] == b"full_event_name" {
            bytes[i..i + 15].copy_from_slice(b"application_tag");
        }
    }
    std::fs::write(&db, bytes).unwrap();
    let r = records_of(&db);
    assert_ne!(r.code, 0);
    assert!(r.stdout.is_empty());
    assert!(
        r.stderr.contains("Not read as a diagnostic data database"),
        "{}",
        r.all()
    );
}

#[test]
fn older_damaged_and_foreign_databases_are_reported_without_losing_the_rest() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("evidence");
    // user_version 11's events table alone: no lookup tables, so no names and no problems
    unpack("synthetic/events-only", &root.join("old"));
    // Another program's database and a file that is not SQLite, under the same name
    unpack("synthetic/not-transcript", &root.join("other"));
    std::fs::create_dir_all(root.join("junk")).unwrap();
    std::fs::write(root.join("junk").join(DB), b"not a database at all").unwrap();
    // The plaso database cut after 1,500 of its 2,839 pages (last, as only the first 10
    // messages are printed)
    let cut = unpack("plaso", &root.join("zz-cut"));
    let data = std::fs::read(cut.join(DB)).unwrap();
    std::fs::write(cut.join(DB), &data[..1500 * 4096]).unwrap();
    let out = temp.path().join("records.jsonl");
    let r = run(&[
        "parse-sqlite",
        "event-transcript",
        "-d",
        arg(&root),
        "-o",
        arg(&out),
        "-t",
        "jsonl",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    for line in [
        "Databases read: 2\n",
        "Not diagnostic data databases: 2\n",
        "Not read as a diagnostic data database: other/EventTranscript.db: no events_persisted table",
        "Not read as a diagnostic data database: junk/EventTranscript.db: 21 bytes, too short for a database header",
        "zz-cut/EventTranscript.db: the header counts 2839 pages, the file holds 1500 (truncated)",
    ] {
        assert!(r.all().contains(line), "{line}\n{}", r.all());
    }
    let records = jsonl(&std::fs::read_to_string(&out).unwrap());
    let old: Vec<_> = records
        .iter()
        .filter(|r| r["SourceFile"] == "old/EventTranscript.db")
        .collect();
    assert_eq!(old.len(), 1);
    assert_eq!(old[0]["EventName"], "Contoso.Lonely.Event");
    assert_eq!(old[0]["ProducerID"], 1);
    assert!(old[0]["Producer"].is_null() && old[0]["Tags"].is_null());
    assert!(old[0]["Problems"].is_null());
    // The events of the cut database's remaining pages are kept
    let cut: Vec<_> = records
        .iter()
        .filter(|r| r["SourceFile"] == "zz-cut/EventTranscript.db" && r["Status"] == "Live")
        .collect();
    assert_eq!(cut.len(), 842);
    // A database with nothing readable
    let r = records_of(&root.join("other").join(DB));
    assert_eq!(r.code, 1, "{}", r.all());
}

#[test]
fn damaged_wal_files_are_reported_and_their_valid_frames_still_apply() {
    let temp = tempfile::tempdir().unwrap();
    let dir = unpack("synthetic/windows11", temp.path());
    let wal = dir.join(format!("{DB}-wal"));
    let log = std::fs::read(&wal).unwrap();
    let frame = 24 + 4096;
    let db = dir.join(DB);
    let live = |records: &[Value]| -> Vec<i64> {
        records
            .iter()
            .filter(|r| r["Status"] == "Live")
            .map(|r| r["RowID"].as_i64().unwrap())
            .collect()
    };
    // Frames from the seventh on with other salts (left from an earlier use of the log): the
    // first transaction still applies, the rows of the rest are marked
    let mut stale = log.clone();
    for byte in &mut stale[32 + 6 * frame + 8..32 + 6 * frame + 16] {
        *byte ^= 0xFF;
    }
    std::fs::write(&wal, &stale).unwrap();
    let r = records_of(&db);
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(
        r.stderr.contains(
            "-wal file: 30 of its 36 frames follow the first frame whose checksum or salts fail"
        ),
        "{}",
        r.stderr
    );
    let records = jsonl(&r.stdout);
    assert_eq!(live(&records), [1, 2, 3, 4, 5, 6, 7, 8, 9, 12]);
    let invalid: Vec<i64> = records
        .iter()
        .filter(|r| r["Status"] == "InvalidWAL")
        .map(|r| r["RowID"].as_i64().unwrap())
        .collect();
    assert_eq!(invalid, [13, 14]);
    // A -wal file whose header is damaged is ignored, as SQLite ignores it
    let mut damaged = log.clone();
    damaged[..4].copy_from_slice(b"JUNK");
    std::fs::write(&wal, &damaged).unwrap();
    let r = records_of(&db);
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(
        r.stderr.contains("WAL ignored: magic number"),
        "{}",
        r.stderr
    );
    assert_eq!(live(&jsonl(&r.stdout)), [1, 2, 3, 4, 5, 6, 7, 8, 9]);
    // A -wal file cut in the middle of a frame: the frames before the cut still apply
    std::fs::write(&wal, &log[..32 + 6 * frame + 100]).unwrap();
    let r = records_of(&db);
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(
        r.stderr.contains("bytes after the last whole frame"),
        "{}",
        r.stderr
    );
    assert_eq!(live(&jsonl(&r.stdout)), [1, 2, 3, 4, 5, 6, 7, 8, 9, 12]);
    // Random bytes in place of the database's pages after the first: no panic
    std::fs::remove_file(&wal).unwrap();
    let mut data = std::fs::read(&db).unwrap();
    let mut seed = 0x2545_f491_u32;
    for byte in &mut data[4096..] {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        *byte = seed as u8;
    }
    std::fs::write(&db, &data).unwrap();
    let r = records_of(&db);
    assert!(r.code == 0 || r.code == 1, "{}", r.all());
    assert!(!r.all().contains("panicked"), "{}", r.all());
}

#[test]
fn input_and_output_errors() {
    let temp = tempfile::tempdir().unwrap();
    let dir = unpack("vm", temp.path());
    let db = dir.join(DB);
    let r = run(&[
        "parse-sqlite",
        "event-transcript",
        "-f",
        arg(&temp.path().join("absent.db")),
    ]);
    assert_eq!(r.code, 1);
    assert!(r.all().contains("The file does not exist"), "{}", r.all());
    let r = run(&[
        "parse-sqlite",
        "event-transcript",
        "-d",
        arg(&temp.path().join("absent")),
    ]);
    assert_eq!(r.code, 1);
    assert!(
        r.all().contains("The directory does not exist"),
        "{}",
        r.all()
    );
    let empty = temp.path().join("nothing");
    std::fs::create_dir_all(&empty).unwrap();
    let r = run(&["parse-sqlite", "event-transcript", "-d", arg(&empty)]);
    assert_eq!(r.code, 1);
    assert!(
        r.all()
            .contains("No diagnostic data databases (EventTranscript.db) were found in"),
        "{}",
        r.all()
    );
    // Without -o the summary alone says how to save
    let r = run(&["parse-sqlite", "event-transcript", "-f", arg(&db)]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(
        r.all().contains("To save every record, add -o <FILE>"),
        "{}",
        r.all()
    );
    // No overwrite without -C
    let out = temp.path().join("records.csv");
    std::fs::write(&out, "keep").unwrap();
    let r = run(&[
        "parse-sqlite",
        "event-transcript",
        "-f",
        arg(&db),
        "-o",
        arg(&out),
    ]);
    assert_eq!(r.code, 1, "{}", r.all());
    assert_eq!(std::fs::read_to_string(&out).unwrap(), "keep");
    let r = run(&["parse-sqlite", "event-transcript", "-f", arg(&db), "-C"]);
    assert_eq!(r.code, 2, "{}", r.all());
    assert!(r.all().contains("--output"), "{}", r.all());
}

#[test]
fn clobber_refuses_the_database_and_its_companions() {
    let temp = tempfile::tempdir().unwrap();
    let dir = unpack("vm", temp.path());
    for suffix in ["", "-wal", "-SHM", "-Journal"] {
        let path = dir.join(format!("{DB}{suffix}"));
        if !path.exists() {
            std::fs::write(&path, b"preserve this companion").unwrap();
        }
        let before = sha256(&path);
        let alias = dir.join(format!("{DB}{suffix}-report.csv"));
        std::fs::hard_link(&path, &alias).unwrap();
        let check = |out: &Path| {
            let r = run(&[
                "parse-sqlite",
                "event-transcript",
                "-d",
                arg(&dir),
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
            let link = dir.join(format!("{DB}{suffix}-link.csv"));
            std::os::unix::fs::symlink(&path, &link).unwrap();
            check(&link);
        }
    }
}

#[test]
fn help_names_the_command_and_its_options() {
    let r = run(&["parse-sqlite", "--help"]);
    assert!(r.all().contains("event-transcript"), "{}", r.stdout);
    let r = run(&["parse-sqlite", "event-transcript", "--help"]);
    assert_eq!(r.code, 0);
    for text in [
        "juntei parse-sqlite event-transcript <INPUT> [OPTIONS]",
        "-d, --directory <DIR>",
        "-f, --file <FILE>",
        "-o, --output <FILE>",
        "-t, --output-type <TYPE>",
        "-C, --clobber",
        "EventTranscript.db",
    ] {
        assert!(r.all().contains(text), "{text}\n{}", r.stdout);
    }
}

#[test]
fn auto_parse_saves_the_events_under_system_information_and_the_timeline_gets_them() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("evidence");
    let host = root.join("HOST1");
    unpack("vm", &host.join("C").join(ET_DIR));
    std::fs::create_dir_all(host.join("C/Windows/System32")).unwrap();
    // A second host with the synthetic database, a third without any: skipped there
    let second = root.join("HOST2");
    unpack("synthetic/windows11", &second.join("C").join(ET_DIR));
    std::fs::create_dir_all(second.join("C/Windows/System32")).unwrap();
    std::fs::create_dir_all(root.join("HOST3/C/Windows/System32")).unwrap();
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
        "-Z",
        "+09:00",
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
        .filter(|task| task["Artifact"] == "event-transcript" && task["Purpose"] == "artifact")
        .collect();
    assert_eq!(tasks.len(), 3, "{tasks:?}");
    for task in &tasks {
        assert_eq!(task["Category"], "SystemInformation");
        let command: Vec<&str> = task["Command"]
            .as_array()
            .unwrap()
            .iter()
            .map(|arg| arg.as_str().unwrap())
            .collect();
        assert_eq!(command[1..4], ["parse-sqlite", "event-transcript", "-d"]);
        let host = task["Comp"].as_str().unwrap();
        if host == "HOST3" {
            assert_eq!(task["Status"], "skipped", "{task}");
        } else {
            assert_eq!(task["Status"], "succeeded", "{task}");
            assert!(
                task["Output"]
                    .as_str()
                    .unwrap()
                    .replace('\\', "/")
                    .ends_with(&format!("{host}/SystemInformation/EventTranscript.csv")),
                "{}",
                task["Output"]
            );
        }
    }
    let csv = output.join("HOST1/SystemInformation/EventTranscript.csv");
    let (_, rows) = csv_rows(&csv);
    assert_eq!(rows.len(), 6);
    // Provenance relative to the parser's input directory, never absolute
    assert_eq!(rows[0]["SourceFile"], format!("{ET_DIR}/{DB}"));
    // -Z converts the event time; the payload stays as stored
    assert_eq!(rows[0]["Time"], "2026-12-23T08:10:23.330459100+09:00");
    let payload: Value = serde_json::from_str(&rows[0]["Payload"]).unwrap();
    assert_eq!(payload["time"], "2026-12-22T23:10:23.3304591Z");
    assert!(
        !std::fs::read_to_string(&csv).unwrap().contains(arg(&root)),
        "an absolute path leaked"
    );
    let all = jsonl(&std::fs::read_to_string(&combined).unwrap());
    let records: Vec<_> = all
        .iter()
        .filter(|r| r["Artifact"] == "event-transcript")
        .collect();
    assert_eq!(records.len(), 6 + 14);
    // The payload's own keys are kept in the combined output
    let first = records
        .iter()
        .find(|r| r["EventName"] == "TelClientSynthetic.EventTranscriptEnabled_0")
        .unwrap();
    assert_eq!(
        first["Payload"]["iKey"],
        "o:0a89d516ae714e01ae89c96d185e9ae3"
    );
    assert_eq!(first["Payload"]["time"], "2026-12-22T23:10:23.3304591Z");
    // super-timeline from the CSV output: one event per timed event
    let timeline = temp.path().join("timeline.jsonl");
    let r = run(&[
        "super-timeline",
        "--no-compression",
        "-d",
        arg(&output),
        "--artifact",
        "event-transcript",
        "-o",
        arg(&timeline),
        "-t",
        "jsonl",
        "-K",
        "-q",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    let events = jsonl(&std::fs::read_to_string(&timeline).unwrap());
    let host1: Vec<_> = events.iter().filter(|e| e["Comp"] == "HOST1").collect();
    assert_eq!(host1.len(), 6);
    let launch = host1
        .iter()
        .find(|e| e["Timestamp"] == "2026-12-22T23:16:22.246016800Z")
        .expect("Notepad's launch");
    assert_eq!(
        launch["TimestampType"],
        "Diagnostic data event (Microsoft.NotepadApp.ProcessLaunchStart)"
    );
    assert_eq!(launch["SourceField"], "Time");
    assert_eq!(launch["Path"], NOTEPAD);
    assert_eq!(launch["User"], USER);
    assert_eq!(launch["Details"]["TimeRole"], "recorded_activity");
    assert!(launch["Details"].get("Payload").is_none());
    // The synthetic host: 10 committed events with a time (two without), 3 deleted; the
    // uncommitted event gets no event
    let host2: Vec<_> = events.iter().filter(|e| e["Comp"] == "HOST2").collect();
    assert_eq!(host2.len(), 11, "{host2:#?}");
    assert!(
        host2
            .iter()
            .all(|e| e["TimestampType"] != "Diagnostic data event (Contoso.Never.Committed)")
    );
}
