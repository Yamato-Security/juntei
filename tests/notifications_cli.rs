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

//! `parse-sqlite notifications` against the notification databases in `test_files/notifications/`
//! (its README names the sources and the independent readings every value below was checked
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

/// Where Windows keeps a user's notification database, below the volume.
fn profile_dir(user: &str) -> String {
    format!("Users/{user}/AppData/Local/Microsoft/Windows/Notifications")
}

const SOURCE: &str = "Users/analyst/AppData/Local/Microsoft/Windows/Notifications/wpndatabase.db";

/// The gzipped files of `test_files/notifications/<fixture>/`, decompressed into `directory`
/// under their own names; the database's path.
fn unpack(fixture: &str, directory: &Path) -> PathBuf {
    std::fs::create_dir_all(directory).unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("test_files/notifications")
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
    directory.join("wpndatabase.db")
}

fn sha256(path: &Path) -> String {
    let digest = Sha256::digest(std::fs::read(path).unwrap());
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

/// SHA-256 of the uncompressed fixture files (the README lists them too).
const HASHES: &[(&str, &str)] = &[
    (
        "windows11-wal/wpndatabase.db",
        "b7c1672b22bc8b81930488a378ef64ff9a37aa2b1d5e909d0257676a53b49d73",
    ),
    (
        "windows11-wal/wpndatabase.db-wal",
        "3f502c95b9469b5c129b40f3c34de193b95c305d3878e919e4339eedc5fe9bfa",
    ),
    (
        "windows11-wal/wpndatabase.db-shm",
        "1a4e6122a3715b66c1dfe09b1b8b76bce6a0aab7b3dcdbb1dc7a08418d62d76c",
    ),
    (
        "plaso/wpndatabase.db",
        "9bcbc457db5a424da059ee48d6113256abd90365cd55c95588775e25e5627020",
    ),
];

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

fn records(path: &Path) -> Vec<Value> {
    jsonl(&std::fs::read_to_string(path).unwrap())
}

/// The live or deleted notification with this tag (and this title, when given).
fn notification<'a>(records: &'a [Value], status: &str, tag: &str) -> &'a Value {
    records
        .iter()
        .find(|r| r["RecordType"] == "Notification" && r["Status"] == status && r["Tag"] == tag)
        .unwrap_or_else(|| panic!("no {status} notification {tag}"))
}

fn handler<'a>(records: &'a [Value], app: &str) -> &'a Value {
    records
        .iter()
        .find(|r| r["RecordType"] == "Handler" && r["AppID"] == app)
        .unwrap_or_else(|| panic!("no handler {app}"))
}

fn count(records: &[Value], kind: &str, status: &str) -> usize {
    records
        .iter()
        .filter(|r| r["RecordType"] == kind && r["Status"] == status)
        .count()
}

fn arg(path: &Path) -> &str {
    path.to_str().unwrap()
}

const POWERSHELL: &str =
    r"{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\WindowsPowerShell\v1.0\powershell.exe";

#[test]
fn toasts_raised_on_windows_11_read_with_the_changes_still_in_the_wal() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("C");
    let db = unpack("windows11-wal", &root.join(profile_dir("analyst")));
    let out = temp.path().join("records.jsonl");
    let r = run(&[
        "parse-sqlite",
        "notifications",
        "-d",
        arg(&root),
        "-o",
        arg(&out),
        "-t",
        "jsonl",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    for line in [
        "Notification databases: 1",
        "Databases read: 1 (1 with a -wal file applied)",
        "Users: analyst",
        "Schema versions (user_version): 8 (1)",
        "Notifications: 8 (toast 8)",
        "Applications with notifications: 2",
        "Notification handlers (applications): 5",
        "Deleted rows recovered: Notification 2",
        "Arrival times: 2026-12-27T09:07:35.825590500Z to 2026-12-27T09:13:16.701836300Z",
    ] {
        assert!(r.all().contains(line), "{line}\n{}", r.all());
    }
    let records = records(&out);
    assert_eq!(records.len(), 15);
    assert!(records.iter().all(|r| r["SourceFile"] == SOURCE
        && r["User"] == "analyst"
        && r["UserSource"] == "ProfilePath"));
    // A toast with a protocol launch, two images and a tag and group
    let backup = notification(&records, "Live", "backup-42");
    for (key, value) in [
        ("NotificationType", json!("toast")),
        ("AppID", json!(POWERSHELL)),
        ("HandlerType", json!("app:desktop")),
        ("Group", json!("jobs")),
        ("Title", json!("Backup finished")),
        (
            "Body",
            json!("The nightly backup of the sample project completed without errors."),
        ),
        ("Launch", json!("sample://backup/report?id=42&view=summary")),
        ("ActivationType", json!("protocol")),
        ("Template", json!("ToastGeneric")),
        (
            "ImageSources",
            json!([
                "file:///C:/Temp/notifications-claude/blue.png",
                "file:///C:/Temp/notifications-claude/green.png"
            ]),
        ),
        ("ArrivalTime", json!("2026-12-27T09:07:35.825590500Z")),
        // Set by the app: two days, not the default three
        ("ExpiryTime", json!("2026-12-29T09:07:35.757918400Z")),
        ("BootTime", json!("2026-12-21T17:12:03.058446200Z")),
        ("HandlerCreatedTime", json!("2026-12-27T09:07:35Z")),
        ("HandlerModifiedTime", json!("2026-12-27T09:07:35Z")),
        ("ExpiresOnReboot", json!(false)),
        ("NotificationID", json!(12)),
        ("Order", json!(5)),
        ("HandlerID", json!(260)),
        ("ActivityID", Value::Null),
        ("PayloadType", json!("Xml")),
        ("DataVersion", json!(25)),
        ("Problems", Value::Null),
    ] {
        assert_eq!(backup[key], value, "{key}");
    }
    assert!(
        backup["Payload"]
            .as_str()
            .unwrap()
            .starts_with(r#"<toast launch="sample://backup/report?id=42&amp;view=summary""#)
    );
    // A reminder with an attribution, a display time and two system actions
    let meeting = notification(&records, "Live", "meeting-7");
    assert_eq!(meeting["AppID"], "Juntei.Sample.Chat");
    assert_eq!(meeting["Scenario"], "reminder");
    assert_eq!(meeting["Launch"], "action=openMeeting&meetingId=7");
    assert_eq!(meeting["ActivationType"], Value::Null);
    assert_eq!(meeting["Attribution"], "Sample calendar");
    assert_eq!(meeting["DisplayTimestamp"], "2026-12-27T09:30:00Z");
    assert_eq!(meeting["ExpiryTime"], "2026-12-27T10:07:36.554775600Z");
    assert_eq!(
        meeting["Actions"],
        json!([
            {"Content": "Snooze", "Args": "snooze", "ActivationType": "system"},
            {"Content": "Dismiss", "Args": "dismiss", "ActivationType": "system"}
        ])
    );
    // Japanese text, and a toast that expires on reboot
    let japanese = notification(&records, "Live", "jp-1");
    assert_eq!(japanese["Title"], "テスト通知");
    assert_eq!(japanese["Body"], "これは架空のメッセージです。");
    assert_eq!(japanese["Template"], "ToastText02");
    assert_eq!(japanese["ExpiresOnReboot"], true);
    // Data bound into a progress bar
    let download = notification(&records, "Live", "download-7");
    assert_eq!(
        download["NotificationData"],
        json!({"progressValue": "0.25", "progressTitle": "sample-archive.zip",
               "progressValueString": "1/4 parts", "progressStatus": "Downloading..."})
    );
    // Delivered from the schedule: its arrival is the delivery
    let scheduled = notification(&records, "Live", "sched-8");
    assert_eq!(scheduled["ArrivalTime"], "2026-12-27T09:11:40.792740900Z");
    // Replaced: the live toast with the tag has a new ID; the replaced one is recovered
    let replaced = notification(&records, "Live", "msg-128");
    assert_eq!(replaced["Body"], "Build 129 failed 2 of 312 tests.");
    assert_eq!(replaced["NotificationID"], 23);
    let earlier = notification(&records, "Deleted", "msg-128");
    assert_eq!(earlier["Body"], "Build 128 passed all 312 tests.");
    assert_eq!(earlier["NotificationID"], 14);
    assert_eq!(earlier["ArrivalTime"], "2026-12-27T09:07:37.282738400Z");
    assert_eq!(
        earlier["Actions"],
        json!([{"Content": "Send", "Args": "action=reply&threadId=128"}])
    );
    // Removed from the history (History.Remove): only the log's older pages keep it
    let removed = notification(&records, "Deleted", "mail-9001");
    assert_eq!(removed["AppID"], "Juntei.Sample.Mail");
    assert_eq!(removed["Title"], "New message");
    assert_eq!(removed["Launch"], "mail://message/9001");
    for deleted in [earlier, removed] {
        assert_eq!(deleted["Confidence"], "Low");
        assert!(
            deleted["RecoveredFrom"]
                .as_str()
                .unwrap()
                .contains("superseded WAL frame"),
            "{deleted}"
        );
    }
    // Every handler has a record, also without notifications
    let mail = handler(&records, "Juntei.Sample.Mail");
    assert_eq!(mail["NotificationCount"], 0);
    assert_eq!(mail["WNSID"], "NonImmersivePackage");
    assert_eq!(mail["HandlerCreatedTime"], "2026-12-27T09:07:38Z");
    let settings = mail["HandlerSettings"].as_object().unwrap();
    assert_eq!(settings.len(), 24);
    assert_eq!(settings["s:toast"], 1);
    assert_eq!(settings["c:storage:tile"], 0);
    assert_eq!(handler(&records, POWERSHELL)["NotificationCount"], 5);
    assert_eq!(
        handler(&records, "Juntei.Sample.Chat")["NotificationCount"],
        3
    );
    let power = handler(&records, "Windows.SystemToast.Power");
    assert_eq!(power["HandlerType"], "app:system");
    assert_eq!(power["HandlerModifiedTime"], "2026-12-26T22:15:03Z");
    let calculator = handler(&records, "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App");
    assert_eq!(calculator["WNSID"], Value::Null);
    // Notification columns are empty on handler records, handler columns on notifications
    assert!(mail["ArrivalTime"].is_null() && mail["Title"].is_null());
    assert!(backup["NotificationCount"].is_null() && backup["HandlerSettings"].is_null());

    // Without its -wal file the database file holds only the two older handlers
    std::fs::remove_file(db.with_file_name("wpndatabase.db-wal")).unwrap();
    let r = run(&[
        "parse-sqlite",
        "notifications",
        "-f",
        arg(&db),
        "-t",
        "jsonl",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(
        r.all().contains(
            "wpndatabase.db: no -wal file beside it: the database is in WAL mode, so changes not yet copied into the file are missing unless its -wal file is collected too (its -shm file is present)"
        ),
        "{}",
        r.all()
    );
    let alone = jsonl(&r.stdout);
    assert_eq!(alone.len(), 2);
    assert!(alone.iter().all(|r| r["RecordType"] == "Handler"));
    // A file given alone is shown by its name; its user still comes from where it is
    assert!(alone.iter().all(|r| r["SourceFile"] == "wpndatabase.db"
        && r["User"] == "analyst"
        && r["UserSource"] == "ProfilePath"));
}

#[test]
fn a_checkpointed_copy_keeps_condensed_toasts_and_recovers_the_removed_ones() {
    let temp = tempfile::tempdir().unwrap();
    let db = unpack(
        "windows11-checkpointed",
        &temp.path().join("C").join(profile_dir("analyst")),
    );
    let out = temp.path().join("records.jsonl");
    let r = run(&[
        "parse-sqlite",
        "notifications",
        "-f",
        arg(&db),
        "-o",
        arg(&out),
        "-t",
        "jsonl",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(
        r.all()
            .contains("Notifications: 8 (toast 3, toastCondensed 5)"),
        "{}",
        r.all()
    );
    let records = records(&out);
    assert_eq!(count(&records, "Notification", "Live"), 8);
    assert_eq!(count(&records, "Handler", "Live"), 5);
    // Past 20 toasts Windows condensed PowerShell's oldest ones: same ID, tag, group and times,
    // no payload and the column defaults
    let condensed = notification(&records, "Live", "backup-42");
    for (key, value) in [
        ("NotificationType", json!("toastCondensed")),
        ("NotificationID", json!(12)),
        ("Order", json!(30)),
        ("Group", json!("jobs")),
        ("ArrivalTime", json!("2026-12-27T09:07:35.825590500Z")),
        ("ExpiryTime", json!("2026-12-29T09:07:35.757918400Z")),
        ("Title", Value::Null),
        ("Payload", Value::Null),
        ("BootTime", Value::Null),
        ("ExpiresOnReboot", json!(false)),
        ("DataVersion", json!(0)),
        ("Problems", Value::Null),
    ] {
        assert_eq!(condensed[key], value, "{key}");
    }
    // Condensing dropped the progress values too
    assert!(notification(&records, "Live", "download-7")["NotificationData"].is_null());
    assert_eq!(
        notification(&records, "Live", "meeting-7")["Title"],
        "Meeting reminder"
    );
    // The filler toasts removed with their group: from free pages of the database file and from
    // older pages of the new log, as full toasts and as condensed ones
    let deleted: Vec<&Value> = records
        .iter()
        .filter(|r| r["Status"] == "Deleted" && r["Problems"].is_null())
        .collect();
    assert_eq!(deleted.len(), 33, "{deleted:?}");
    assert!(
        deleted
            .iter()
            .all(|r| r["Group"] == "flood" && r["AppID"] == POWERSHELL && r["Confidence"] == "Low")
    );
    let from = |text: &str| {
        deleted
            .iter()
            .filter(|r| r["RecoveredFrom"].as_str().unwrap().contains(text))
            .count()
    };
    assert!(from("freelist") >= 20, "{deleted:?}");
    assert_eq!(from("superseded WAL frame"), 5);
    let filler = deleted
        .iter()
        .find(|r| r["NotificationID"] == 70)
        .expect("the fifth filler toast of the new log");
    assert_eq!(filler["Title"], "Filler 5");
    assert_eq!(filler["Body"], "Made-up filler notification 5.");
    assert_eq!(filler["ArrivalTime"], "2026-12-27T09:14:47.338949800Z");
    assert!(
        deleted
            .iter()
            .any(|r| r["NotificationType"] == "toastCondensed" && r["Tag"] == "flood-1")
    );
    // One more shape fits a deleted row but holds no time: kept, marked and named
    let odd: Vec<&Value> = records
        .iter()
        .filter(|r| r["Status"] == "Deleted" && !r["Problems"].is_null())
        .collect();
    assert_eq!(odd.len(), 1);
    assert!(odd[0]["ArrivalTime"].is_null());
    assert!(
        odd[0]["Problems"]
            .as_str()
            .unwrap()
            .contains("is not a FILETIME")
    );
}

#[test]
fn csv_json_and_jsonl_hold_the_same_records_and_leave_the_sources_unchanged() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("C");
    let db = unpack("windows11-wal", &root.join(profile_dir("analyst")));
    unpack("synthetic/windows11", &root.join(profile_dir("sample")));
    let files = [
        db.clone(),
        db.with_file_name("wpndatabase.db-wal"),
        db.with_file_name("wpndatabase.db-shm"),
    ];
    for (file, (_, hash)) in files.iter().zip(HASHES) {
        assert_eq!(&sha256(file), hash);
    }
    let csv = temp.path().join("records.csv");
    let json_path = temp.path().join("records.json");
    let jsonl_path = temp.path().join("records.jsonl");
    for (path, kind) in [(&csv, "csv"), (&json_path, "json"), (&jsonl_path, "jsonl")] {
        let r = run(&[
            "parse-sqlite",
            "notifications",
            "-d",
            arg(&root),
            "-o",
            arg(path),
            "-t",
            kind,
        ]);
        assert_eq!(r.code, 0, "{kind}: {}", r.all());
        assert!(r.all().contains("Databases read: 2"), "{kind}: {}", r.all());
    }
    let (header, rows) = csv_rows(&csv);
    let lines = records(&jsonl_path);
    let pretty: Vec<Value> =
        serde_json::Deserializer::from_str(&std::fs::read_to_string(&json_path).unwrap())
            .into_iter::<Value>()
            .map(Result::unwrap)
            .collect();
    assert_eq!(lines.len(), rows.len());
    assert_eq!(lines.len(), 15 + 20);
    assert_eq!(pretty, lines);
    for (csv_row, record) in rows.iter().zip(&lines) {
        let object = record.as_object().unwrap();
        assert_eq!(
            object.keys().collect::<Vec<_>>(),
            header.iter().collect::<Vec<_>>()
        );
        for (key, cell) in csv_row {
            let value = &object[key];
            let text = match (key.as_str(), value) {
                (_, Value::Null) => String::new(),
                (_, Value::String(s)) => s.clone(),
                ("ImageSources", Value::Array(items)) => items
                    .iter()
                    .map(|i| i.as_str().unwrap())
                    .collect::<Vec<_>>()
                    .join(" | "),
                ("Actions", Value::Array(actions)) => actions
                    .iter()
                    .map(|a| match (a["Content"].as_str(), a["Args"].as_str()) {
                        (Some(content), Some(args)) => format!("{content} ({args})"),
                        (None, Some(args)) => args.to_string(),
                        (Some(content), None) => content.to_string(),
                        (None, None) => String::new(),
                    })
                    .collect::<Vec<_>>()
                    .join(" | "),
                ("LostColumns", Value::Array(items)) => items
                    .iter()
                    .map(|i| i.as_str().unwrap())
                    .collect::<Vec<_>>()
                    .join(", "),
                (_, other) => other.to_string(),
            };
            assert_eq!(cell, &text, "{key} of {record}");
        }
        // Typed values: numbers and Booleans stay what they are
        if object["RecordType"] == "Notification" && object["Status"] == "Live" {
            assert!(object["NotificationID"].is_i64());
            assert!(object["ExpiresOnReboot"].is_boolean());
        }
    }
    // The dictionaries keep the keys Windows and the apps wrote
    let csv_text = std::fs::read_to_string(&csv).unwrap();
    assert!(csv_text.contains(r#""{""s:tickle"":0,""c:tile"":0,"#));
    assert!(csv_text.contains("Snooze (snooze) | Dismiss (dismiss)"));
    for (file, (_, hash)) in files.iter().zip(HASHES) {
        assert_eq!(&sha256(file), hash);
    }
    // JSON on stdout holds nothing but the records
    let r = run(&[
        "parse-sqlite",
        "notifications",
        "-f",
        arg(&db),
        "-t",
        "json",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    let stdout: Vec<Value> = serde_json::Deserializer::from_str(&r.stdout)
        .into_iter::<Value>()
        .map(Result::unwrap)
        .collect();
    assert_eq!(stdout.len(), 15);
}

#[test]
fn every_notification_type_and_odd_values_in_a_synthetic_database() {
    let temp = tempfile::tempdir().unwrap();
    let db = unpack("synthetic/windows11", temp.path());
    let out = temp.path().join("records.jsonl");
    let r = run(&[
        "parse-sqlite",
        "notifications",
        "-f",
        arg(&db),
        "-o",
        arg(&out),
        "-t",
        "jsonl",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    for line in [
        "Notifications: 12 (badge 1, future 1, raw 1, tile 1, toast 8)",
        "Push channels (WNSPushChannel): 2",
        "Timed notifications: 1",
        "Deleted rows recovered: Notification 1",
        // The odd times, the unreadable handler times, the orphan channel and the timer
        "Records without a time: 4",
        "Users: (not in a profile folder)",
    ] {
        assert!(r.all().contains(line), "{line}\n{}", r.all());
    }
    // Rollback-journal mode: no -wal file is expected
    assert!(!r.all().contains("-wal"), "{}", r.all());
    let records = records(&out);
    assert!(
        records
            .iter()
            .all(|r| r["User"].is_null() && r["UserSource"].is_null())
    );
    let by_id = |id: i64| {
        records
            .iter()
            .find(|r| r["RecordType"] == "Notification" && r["NotificationID"] == id)
            .unwrap_or_else(|| panic!("no notification {id}"))
    };
    // A tile repeats its text per size: the first binding with text is read
    let tile = by_id(31);
    assert_eq!(tile["NotificationType"], "tile");
    assert_eq!(tile["Template"], "TileSmall, TileMedium, TileWide");
    assert_eq!(tile["Title"], "Sample weather");
    assert_eq!(tile["Body"], "Sunny, 21°C");
    assert_eq!(tile["ImageSources"], json!(["https://example.com/sun.png"]));
    assert_eq!(by_id(32)["BadgeValue"], "7");
    // A raw notification's data is the app's own: kept as stored, not read as XML
    let raw = by_id(33);
    assert_eq!(raw["Payload"], r#"sample raw data {"count": 2}"#);
    assert!(raw["Title"].is_null() && raw["Problems"].is_null());
    // Damaged payloads keep what could be read
    let cut = by_id(34);
    assert_eq!(cut["Title"], "Cut title");
    assert_eq!(cut["Body"], "Cut bo");
    assert_eq!(
        cut["Problems"],
        "Payload: the XML ends inside <toast/visual/binding/text> (cut short?); what was read is kept"
    );
    let latin1 = by_id(35);
    assert_eq!(
        latin1["Problems"],
        "Payload: not UTF-8 text; kept as hexadecimal"
    );
    assert!(
        latin1["Payload"]
            .as_str()
            .unwrap()
            .starts_with("3C746F617374")
    );
    assert_eq!(by_id(36)["Title"], "UTF-16 title");
    // A payload stored as text, with an offset display time and no arrival time
    let text = by_id(37);
    assert_eq!(text["Title"], "Stored as text");
    assert_eq!(text["DisplayTimestamp"], "2026-01-01T10:00:00Z");
    assert!(text["ArrivalTime"].is_null() && text["Problems"].is_null());
    let orphan = by_id(38);
    assert!(orphan["AppID"].is_null());
    assert_eq!(
        orphan["Problems"],
        "HandlerId 99 has no NotificationHandler row"
    );
    // Impossible times stay out of the time columns; zero is not set
    let odd = by_id(39);
    assert!(odd["ArrivalTime"].is_null() && odd["ExpiryTime"].is_null());
    assert!(odd["BootTime"].is_null());
    assert_eq!(odd["DisplayTimestamp"], "2026-01-01T10:00:00");
    assert_eq!(odd["ExpiresOnReboot"], true);
    assert_eq!(
        odd["Problems"],
        "ArrivalTime: -5 is not a FILETIME; DisplayTimestamp: no time zone; kept as written; BootId: 9223372036854775807 is not a FILETIME"
    );
    let future = by_id(40);
    assert_eq!(future["NotificationType"], "future");
    assert_eq!(
        future["ActivityID"],
        "{01234567-89AB-CDEF-0123-456789ABCDEF}"
    );
    assert_eq!(
        future["OtherColumns"],
        json!({"FutureColumn": "future value"})
    );
    // An entity a document type declaration defines is not expanded
    let entity = by_id(41);
    assert_eq!(entity["Title"], "&sample;");
    assert!(
        entity["Problems"]
            .as_str()
            .unwrap()
            .contains("a document type declaration was not used")
    );
    let data = by_id(42);
    assert_eq!(
        data["NotificationData"],
        json!({"progressValue": "0.5", "progressStatus": "Copying..."})
    );
    assert_eq!(data["DataVersion"], 42);
    assert_eq!(
        data["TransientTable"],
        json!([{"OfflineCacheCount": 1, "OfflineBundleId": "bundle-1",
                "ServerCacheRollover": "FALSE", "CrossDeviceMatchId": "match-1",
                "SuppressPopup": 0, "IsMirroringDisabled": 1,
                "RecurrenceId": "{AAAAAAAA-BBBB-CCCC-DDDD-EEEEEEEEEEEE}",
                "MessageId": "{12345678-1234-1234-1234-123456789ABC}", "Priority": 2,
                "CV": "cv.1"}])
    );
    // The deleted toast and its data, from free space
    let deleted = by_id(43);
    assert_eq!(deleted["Status"], "Deleted");
    assert_eq!(deleted["Title"], "Deleted title");
    assert_eq!(deleted["Launch"], "sample://deleted");
    assert_eq!(
        deleted["NotificationData"],
        json!({"deletedKey": "deleted value"})
    );
    assert!(
        deleted["RecoveredFrom"]
            .as_str()
            .unwrap()
            .contains("Unallocated space")
    );
    // Handlers: the other columns, assets and unreadable times
    let weather = handler(&records, "Sample.Weather_8wekyb3d8bbwe!App");
    assert_eq!(weather["NotificationCount"], 3);
    assert_eq!(
        weather["HandlerAssets"],
        json!({"SampleAssetKey": "sample asset value", "SampleIcon": "ms-appx:///icon.png"})
    );
    assert_eq!(
        weather["OtherColumns"],
        json!({"WNFEventName": 1_234_567_890_123_i64, "ContainerSid": "S-1-15-2-1-2-3-4-5-6-7"})
    );
    let system = handler(&records, "Windows.SystemToast.Sample");
    assert_eq!(system["ParentID"], "Sample.Weather_8wekyb3d8bbwe!App");
    assert_eq!(
        system["OtherColumns"],
        json!({"SystemDataPropertySet": "01020304"})
    );
    let broken = handler(&records, "Sample.Broken.Times");
    assert!(broken["HandlerCreatedTime"].is_null());
    assert!(
        broken["Problems"]
            .as_str()
            .unwrap()
            .starts_with(r#"CreatedTime: "yesterday" is not a date and time"#)
    );
    // Push channels and the timed notification
    let channel = records
        .iter()
        .find(|r| r["ChannelID"] == "1;1234567890")
        .unwrap();
    assert_eq!(channel["RecordType"], "PushChannel");
    assert_eq!(channel["AppID"], "Sample.Weather_8wekyb3d8bbwe!App");
    assert_eq!(
        channel["ChannelURI"],
        "https://wns.example.net/?token=c2FtcGxlLWNoYW5uZWw"
    );
    assert_eq!(channel["ChannelCreatedTime"], "2026-01-01T09:59:00Z");
    assert_eq!(channel["ChannelExpiryTime"], "2026-01-31T10:00:00Z");
    let orphan_channel = records
        .iter()
        .find(|r| r["ChannelID"] == "2;orphan")
        .unwrap();
    assert_eq!(
        orphan_channel["Problems"],
        "HandlerId 99 has no NotificationHandler row; CreatedTime: -5 is not a FILETIME"
    );
    let timed = records
        .iter()
        .find(|r| r["RecordType"] == "TimedNotification")
        .unwrap();
    assert_eq!(timed["URL"], "https://example.com/feeds/sample-tile.xml");
    assert_eq!(timed["AppID"], "Sample.Weather_8wekyb3d8bbwe!App");
    assert_eq!(
        timed["OtherColumns"]["TimerEventId"],
        "{11111111-2222-3333-4444-555555555555}"
    );
}

#[test]
fn the_public_windows_10_database_matches_plaso_and_reports_its_missing_wal() {
    let temp = tempfile::tempdir().unwrap();
    let db = unpack("plaso", temp.path());
    assert_eq!(sha256(&db), HASHES[3].1);
    let out = temp.path().join("records.jsonl");
    let r = run(&[
        "parse-sqlite",
        "notifications",
        "-f",
        arg(&db),
        "-o",
        arg(&out),
        "-t",
        "jsonl",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    for line in [
        "wpndatabase.db: no -wal file beside it: the database is in WAL mode",
        "Schema versions (user_version): 7 (1)",
        "Notifications: 6 (toast 6)",
        "Notification handlers (applications): 68",
    ] {
        assert!(r.all().contains(line), "{line}\n{}", r.all());
    }
    let records = records(&out);
    assert_eq!(records.len(), 74);
    assert!(records.iter().all(|r| r["Status"] == "Live"));
    // Plaso's test expects these values for the first handler and the first toast
    let family = handler(&records, "FamilySafety_Settings");
    assert_eq!(family["HandlerCreatedTime"], "2020-12-11T19:09:13Z");
    assert_eq!(family["HandlerModifiedTime"], "2020-12-11T19:09:13Z");
    assert_eq!(family["HandlerType"], "app:system");
    assert_eq!(family["WNSID"], "windows.familysafety_cw5n1h2txyewy");
    let first = records
        .iter()
        .find(|r| r["RecordType"] == "Notification" && r["NotificationID"] == 2)
        .unwrap();
    assert_eq!(first["ArrivalTime"], "2020-12-11T19:11:35.902579900Z");
    assert_eq!(first["ExpiryTime"], "2020-12-11T19:12:35.902579900Z");
    assert_eq!(first["BootTime"], "2020-12-11T19:08:54.163615700Z");
    assert_eq!(first["Title"], "Setting up a device");
    assert_eq!(first["Body"], "We're setting up 'PCI Device'.");
    assert_eq!(first["Launch"], "ms-settings:connecteddevices");
    assert_eq!(
        first["AppID"],
        "windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel"
    );
}

#[test]
fn damaged_missing_and_foreign_databases_are_reported_without_losing_the_rest() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("evidence");
    // Only a Notification table, without ArrivalTime
    unpack("synthetic/minimal", &root.join(profile_dir("minimal")));
    // Another program's SQLite database and a file that is not SQLite, under the same name
    unpack(
        "synthetic/not-notifications",
        &root.join(profile_dir("other")),
    );
    let junk = root.join(profile_dir("junk"));
    std::fs::create_dir_all(&junk).unwrap();
    std::fs::write(junk.join("wpndatabase.db"), b"not a database at all").unwrap();
    // The checkpointed copy without its -wal file, cut after its first page (the schema's other
    // pages are lost too) and after 30 of its 33 pages
    for (user, pages) in [("cut", 1), ("short", 30)] {
        let folder = root.join(profile_dir(user));
        let full = unpack("windows11-checkpointed", &folder);
        std::fs::remove_file(folder.join("wpndatabase.db-wal")).unwrap();
        let data = std::fs::read(&full).unwrap();
        std::fs::write(&full, &data[..pages * 4096]).unwrap();
    }
    // The same copy with its NotificationHandler page damaged (not in the -wal file)
    let torn = root.join(profile_dir("torn"));
    let torn_db = unpack("windows11-checkpointed", &torn);
    let mut data = std::fs::read(&torn_db).unwrap();
    for byte in &mut data[4096..2 * 4096] {
        *byte ^= 0xA5;
    }
    std::fs::write(&torn_db, &data).unwrap();
    let out = temp.path().join("records.jsonl");
    let r = run(&[
        "parse-sqlite",
        "notifications",
        "-d",
        arg(&root),
        "-o",
        arg(&out),
        "-t",
        "jsonl",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    let source = |user: &str| format!("{}/wpndatabase.db", profile_dir(user));
    for line in [
        "Databases read: 3".to_string(),
        "Not notification databases: 3".to_string(),
        format!("{}: no NotificationHandler table", source("minimal")),
        format!(
            "{}: Notification has no ArrivalTime column",
            source("minimal")
        ),
        format!(
            "Not read as a Windows notification database: {}: no Notification or NotificationHandler table",
            source("other")
        ),
        format!(
            "Not read as a Windows notification database: {}: 21 bytes, too short for a database header",
            source("junk")
        ),
        format!(
            "Not read as a Windows notification database: {}: no Notification or NotificationHandler table (the database reads empty; its -wal file, which may hold every table, is missing)",
            source("cut")
        ),
        "the header counts 33 pages, the file holds 1 (truncated)".to_string(),
        format!(
            "{}: the header counts 33 pages, the file holds 30 (truncated)",
            source("short")
        ),
        format!(
            "{}: NotificationHandler: page 2: type 0xa8 is not a Table b-tree page",
            source("torn")
        ),
    ] {
        assert!(r.all().contains(&line), "{line}\n{}", r.all());
    }
    let records = records(&out);
    let minimal: Vec<_> = records.iter().filter(|r| r["User"] == "minimal").collect();
    assert_eq!(minimal.len(), 1);
    assert_eq!(minimal[0]["Title"], "Minimal");
    assert_eq!(minimal[0]["HandlerID"], 5);
    // No handler table: no handler is looked for, and no time is invented
    assert!(minimal[0]["Problems"].is_null() && minimal[0]["ArrivalTime"].is_null());
    // The lost pages cost their rows, not the others
    for user in ["short", "torn"] {
        let live: Vec<_> = records
            .iter()
            .filter(|r| {
                r["User"] == user && r["RecordType"] == "Notification" && r["Status"] == "Live"
            })
            .collect();
        assert_eq!(live.len(), 8, "{user}");
    }
    let torn_toast = records
        .iter()
        .find(|r| r["User"] == "torn" && r["Tag"] == "meeting-7" && r["Status"] == "Live")
        .unwrap();
    assert!(torn_toast["AppID"].is_null());
    assert_eq!(
        torn_toast["Problems"],
        "HandlerId 261 has no NotificationHandler row"
    );
    // Only a foreign database: nothing is read
    let r = run(&[
        "parse-sqlite",
        "notifications",
        "-f",
        arg(&root.join(profile_dir("other")).join("wpndatabase.db")),
    ]);
    assert_eq!(r.code, 1, "{}", r.all());
}

#[test]
fn missing_and_damaged_wal_files_are_reported_and_the_file_is_still_read() {
    let temp = tempfile::tempdir().unwrap();
    let db = unpack("windows11-wal", temp.path());
    let wal = db.with_file_name("wpndatabase.db-wal");
    let log = std::fs::read(&wal).unwrap();
    let out = temp.path().join("out.jsonl");
    let read = |expect: &str| {
        let r = run(&[
            "parse-sqlite",
            "notifications",
            "-f",
            arg(&db),
            "-o",
            arg(&out),
            "-t",
            "jsonl",
            "-C",
        ]);
        assert_eq!(r.code, 0, "{}", r.all());
        assert!(r.all().contains(expect), "{expect}\n{}", r.all());
        records(&out)
    };
    // A -wal file whose header is damaged is ignored, as SQLite ignores it
    let mut damaged = log.clone();
    damaged[..4].copy_from_slice(b"JUNK");
    std::fs::write(&wal, &damaged).unwrap();
    let records = read("wpndatabase.db: WAL ignored: magic number");
    assert_eq!(count(&records, "Notification", "Live"), 0);
    assert_eq!(count(&records, "Handler", "Live"), 2);
    // A -wal file cut in the middle of a frame: the frames before the cut still apply
    std::fs::write(&wal, &log[..log.len() - 100]).unwrap();
    let records = read("bytes after the last whole frame");
    assert!(count(&records, "Notification", "Live") > 0);
    // Frames overwritten after the 50th: the committed frames before still apply
    let mut overwritten = log.clone();
    let frame = 24 + 4096;
    for byte in &mut overwritten[32 + 50 * frame..] {
        *byte ^= 0x5A;
    }
    std::fs::write(&wal, &overwritten).unwrap();
    read("-wal file: 86 of its 136 frames follow the first frame whose checksum");
}

#[test]
fn an_unrelated_table_named_notification_is_not_windows_evidence() {
    let temp = tempfile::tempdir().unwrap();
    let db = unpack("synthetic/minimal", temp.path());
    // Keep the SQLite layout intact while removing the Windows column names.
    let mut bytes = std::fs::read(&db).unwrap();
    for (old, new) in [
        ("HandlerId", "SessionId"),
        ("Order", "Count"),
        ("Payload", "Message"),
    ] {
        let start = bytes
            .windows(old.len())
            .position(|w| w == old.as_bytes())
            .unwrap();
        bytes[start..start + old.len()].copy_from_slice(new.as_bytes());
    }
    std::fs::write(&db, bytes).unwrap();
    let r = run(&[
        "parse-sqlite",
        "notifications",
        "-f",
        arg(&db),
        "-t",
        "jsonl",
        "-K",
        "-q",
    ]);
    assert_ne!(r.code, 0, "{}", r.all());
    assert!(r.stdout.is_empty(), "{}", r.all());
    assert!(
        r.all()
            .contains("Not read as a Windows notification database"),
        "{}",
        r.all()
    );
}

#[test]
fn handler_reuse_does_not_attribute_a_deleted_toast_to_the_new_app() {
    let temp = tempfile::tempdir().unwrap();
    let db = unpack("synthetic/reused-handler", temp.path());
    let r = run(&[
        "parse-sqlite",
        "notifications",
        "-f",
        arg(&db),
        "-t",
        "jsonl",
        "-K",
        "-q",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    let rows = jsonl(&r.stdout);
    let live = notification(&rows, "Live", "Second");
    assert_eq!(live["AppID"], "Sample.Second");
    assert!(live["Problems"].is_null());
    let deleted = notification(&rows, "Deleted", "First");
    assert_eq!(deleted["HandlerID"], live["HandlerID"]);
    assert_eq!(deleted["Title"], "First");
    assert!(deleted["AppID"].is_null(), "{deleted}");
    assert!(deleted["HandlerCreatedTime"].is_null());
    assert!(
        deleted["Problems"]
            .as_str()
            .unwrap()
            .contains("multiple apps")
    );
    assert_eq!(handler(&rows, "Sample.First")["Status"], "Deleted");
}

#[test]
fn handler_with_a_null_record_id_does_not_claim_the_rowid() {
    let temp = tempfile::tempdir().unwrap();
    let db = unpack("synthetic/windows11", temp.path());
    // Make RecordId an ordinary nullable column. Its stored NULL no longer
    // denotes the rowid, even if a notification references that number.
    let mut bytes = std::fs::read(&db).unwrap();
    let prefix = b"[RecordId] INTEGER PRIMARY KEY";
    // This file also contains an older copy of the schema in free space.
    while let Some(start) = bytes.windows(prefix.len()).position(|s| s == prefix) {
        bytes[start + b"[RecordId] INTEGER".len()..start + prefix.len()].fill(b' ');
    }
    std::fs::write(&db, bytes).unwrap();
    let r = run(&[
        "parse-sqlite",
        "notifications",
        "-f",
        arg(&db),
        "-t",
        "jsonl",
        "-K",
        "-q",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    let rows = jsonl(&r.stdout);
    let tile = rows.iter().find(|r| r["NotificationID"] == 31).unwrap();
    assert!(rows.iter().any(|r| r["RecordType"] == "Handler"
        && r["Status"] == "Live"
        && r["HandlerID"].is_null()));
    assert_eq!(tile["HandlerID"], 1);
    assert!(tile["AppID"].is_null(), "{tile}");
    assert!(
        tile["Problems"]
            .as_str()
            .unwrap()
            .contains("has no NotificationHandler row")
    );
}

#[test]
fn a_reused_handler_number_does_not_attribute_a_pending_toast_to_the_live_app() {
    let temp = tempfile::tempdir().unwrap();
    let db = unpack("synthetic/rollback", temp.path());
    // Page 2 has one handler with a one-byte payload length and rowid. Give the
    // committed handler the same ID as the different app in the uncommitted WAL.
    let mut bytes = std::fs::read(&db).unwrap();
    let page = &mut bytes[4096..8192];
    let cell = u16::from_be_bytes([page[8], page[9]]) as usize;
    assert_eq!(&page[cell..cell + 2], &[97, 1]);
    page[cell + 1] = 2;
    std::fs::write(&db, bytes).unwrap();
    let r = run(&[
        "parse-sqlite",
        "notifications",
        "-f",
        arg(&db),
        "-t",
        "jsonl",
        "-K",
        "-q",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    let rows = jsonl(&r.stdout);
    assert!(rows.iter().any(|r| r["Status"] == "Live"
        && r["HandlerID"] == 2
        && r["AppID"] == "Sample.Desktop.App"));
    let pending = notification(&rows, "Uncommitted", "pending");
    assert_eq!(pending["HandlerID"], 2);
    assert!(pending["AppID"].is_null(), "{pending}");
}

#[test]
fn speculative_wal_rows_are_marked_and_kept_out_of_the_timeline() {
    let temp = tempfile::tempdir().unwrap();
    let db = unpack("synthetic/rollback", &temp.path().join("source"));
    let wal = db.with_file_name("wpndatabase.db-wal");
    let db_hash = sha256(&db);
    for (state, summary) in [
        ("Uncommitted", "Uncommitted WAL rows: 2"),
        ("InvalidWAL", "Rows from invalid WAL frames: 2"),
    ] {
        if state == "InvalidWAL" {
            let mut log = std::fs::read(&wal).unwrap();
            log[40] ^= 1; // stale first-frame salt, record bytes untouched
            std::fs::write(&wal, log).unwrap();
        }
        let wal_hash = sha256(&wal);
        for format in ["csv", "jsonl"] {
            let input = temp.path().join(format!("{state}.{format}"));
            let r = run(&[
                "parse-sqlite",
                "notifications",
                "-f",
                arg(&db),
                "-o",
                arg(&input),
                "-t",
                format,
                "-K",
                "-q",
            ]);
            assert_eq!(r.code, 0, "{}", r.all());
            assert!(r.all().contains(summary), "{}", r.all());
            assert!(!r.all().contains("Deleted rows recovered"), "{}", r.all());
            if format == "jsonl" {
                let rows = records(&input);
                assert_eq!(rows.len(), 4);
                assert_eq!(rows.iter().filter(|r| r["Status"] == state).count(), 2);
                let pending = notification(&rows, state, "pending");
                assert_eq!(pending["Title"], "Never committed");
                // Its handler is speculative too: it is not joined
                assert!(pending["AppID"].is_null());
                assert!(rows.iter().any(|r| r["RecordType"] == "Handler"
                    && r["Status"] == state
                    && r["AppID"] == "Sample.Never.Committed"));
                assert_eq!(notification(&rows, "Live", "kept")["Title"], "Committed");
            }
            let timeline = temp.path().join(format!("events-{state}-{format}.jsonl"));
            let r = run(&[
                "super-timeline",
                "--no-compression",
                "-f",
                arg(&input),
                "--input-artifact",
                "notifications",
                "--computer",
                "HOST1",
                "-o",
                arg(&timeline),
                "-t",
                "jsonl",
                "-K",
                "-q",
            ]);
            assert_eq!(r.code, 0, "{}", r.all());
            let events = records(&timeline);
            assert!(!events.is_empty());
            assert!(events.iter().all(|e| e["Details"]["Status"] == "Live"));
        }
        assert_eq!(sha256(&db), db_hash);
        assert_eq!(sha256(&wal), wal_hash);
    }
}

#[test]
fn input_and_output_errors() {
    let temp = tempfile::tempdir().unwrap();
    let db = unpack("windows11-wal", temp.path());
    let r = run(&[
        "parse-sqlite",
        "notifications",
        "-f",
        arg(&temp.path().join("absent.db")),
    ]);
    assert_eq!(r.code, 1);
    assert!(r.all().contains("The file does not exist"), "{}", r.all());
    let r = run(&[
        "parse-sqlite",
        "notifications",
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
    // The service's other files are not databases it reads
    std::fs::write(empty.join("appdb.dat"), b"older format").unwrap();
    let r = run(&["parse-sqlite", "notifications", "-d", arg(&empty)]);
    assert_eq!(r.code, 1);
    assert!(
        r.all()
            .contains("No Windows notification databases (wpndatabase.db) were found in"),
        "{}",
        r.all()
    );
    // Without -o the summary alone says how to save
    let r = run(&["parse-sqlite", "notifications", "-f", arg(&db)]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(
        r.all().contains("To save every record, add -o <FILE>"),
        "{}",
        r.all()
    );
    // No overwrite without -C, never over an input or its companions
    let out = temp.path().join("records.csv");
    std::fs::write(&out, "keep").unwrap();
    let r = run(&[
        "parse-sqlite",
        "notifications",
        "-f",
        arg(&db),
        "-o",
        arg(&out),
    ]);
    assert_eq!(r.code, 1, "{}", r.all());
    assert_eq!(std::fs::read_to_string(&out).unwrap(), "keep");
    for suffix in ["", "-wal", "-shm"] {
        let target = db.with_file_name(format!("wpndatabase.db{suffix}"));
        let r = run(&[
            "parse-sqlite",
            "notifications",
            "-f",
            arg(&db),
            "-o",
            arg(&target),
            "-C",
        ]);
        assert_eq!(r.code, 1, "{}", r.all());
        assert!(r.all().contains("also an input file"), "{}", r.all());
    }
    for (suffix, (_, hash)) in ["", "-wal", "-shm"].iter().zip(HASHES) {
        assert_eq!(
            &sha256(&db.with_file_name(format!("wpndatabase.db{suffix}"))),
            hash
        );
    }
    let r = run(&["parse-sqlite", "notifications", "-f", arg(&db), "-C"]);
    assert_eq!(r.code, 2, "{}", r.all());
    assert!(r.all().contains("--output"), "{}", r.all());
}

#[test]
fn help_names_the_command_and_its_options() {
    let r = run(&["parse-sqlite", "--help"]);
    assert!(r.all().contains("notifications"), "{}", r.stdout);
    let r = run(&["parse-sqlite", "notifications", "--help"]);
    assert_eq!(r.code, 0);
    for text in [
        "juntei parse-sqlite notifications <INPUT> [OPTIONS]",
        "-d, --directory <DIR>",
        "-f, --file <FILE>",
        "-o, --output <FILE>",
        "-t, --output-type <TYPE>",
        "-C, --clobber",
        "wpndatabase.db",
    ] {
        assert!(r.all().contains(text), "{text}\n{}", r.stdout);
    }
}

#[test]
fn auto_parse_saves_the_notifications_under_communication_and_the_timeline() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("evidence");
    let host = root.join("HOST1");
    unpack(
        "windows11-wal",
        &host.join("C").join(profile_dir("analyst")),
    );
    std::fs::create_dir_all(host.join("C/Windows/System32")).unwrap();
    // A second host without a notification database: the task is skipped there
    std::fs::create_dir_all(root.join("HOST2/C/Windows/System32")).unwrap();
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
        .filter(|task| task["Artifact"] == "notifications" && task["Purpose"] == "artifact")
        .collect();
    assert_eq!(tasks.len(), 2, "{tasks:?}");
    for task in &tasks {
        assert_eq!(task["Category"], "Communication");
        let command: Vec<&str> = task["Command"]
            .as_array()
            .unwrap()
            .iter()
            .map(|arg| arg.as_str().unwrap())
            .collect();
        assert_eq!(command[1..4], ["parse-sqlite", "notifications", "-d"]);
        if task["Comp"] == "HOST2" {
            assert_eq!(task["Status"], "skipped", "{task}");
        } else {
            assert_eq!(task["Status"], "succeeded", "{task}");
            assert!(
                task["Output"]
                    .as_str()
                    .unwrap()
                    .replace('\\', "/")
                    .ends_with("HOST1/Communication/Notifications.csv"),
                "{}",
                task["Output"]
            );
        }
    }
    let csv = output.join("HOST1/Communication/Notifications.csv");
    let (_, rows) = csv_rows(&csv);
    assert_eq!(rows.len(), 15);
    let backup = rows.iter().find(|r| r["Tag"] == "backup-42").unwrap();
    assert_eq!(backup["SourceFile"], SOURCE);
    // -Z converts the time columns
    assert_eq!(backup["ArrivalTime"], "2026-12-27T18:07:35.825590500+09:00");
    assert_eq!(backup["BootTime"], "2026-12-22T02:12:03.058446200+09:00");
    assert_eq!(backup["HandlerCreatedTime"], "2026-12-27T18:07:35+09:00");
    assert!(
        !std::fs::read_to_string(&csv).unwrap().contains(arg(&root)),
        "an absolute path leaked"
    );
    // The combined timeline keeps the keys of the stored dictionaries
    let all = records(&combined);
    let combined_records: Vec<_> = all
        .iter()
        .filter(|r| r["Artifact"] == "notifications")
        .collect();
    assert_eq!(combined_records.len(), 15);
    assert!(combined_records.iter().all(|r| r["Comp"] == "HOST1"));
    let download = combined_records
        .iter()
        .find(|r| r["Tag"] == "download-7")
        .unwrap();
    assert_eq!(
        download["NotificationData"]["progressTitle"],
        "sample-archive.zip"
    );
    let mail = combined_records
        .iter()
        .find(|r| r["AppID"] == "Juntei.Sample.Mail" && r["RecordType"] == "Handler")
        .unwrap();
    assert_eq!(mail["HandlerSettings"]["s:lock:toast"], 0);
    // super-timeline from the CSV output: one event per stored time
    let timeline = temp.path().join("timeline.jsonl");
    let r = run(&[
        "super-timeline",
        "--no-compression",
        "-d",
        arg(&output),
        "--artifact",
        "notifications",
        "-o",
        arg(&timeline),
        "-t",
        "jsonl",
        "-K",
        "-q",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    let events = records(&timeline);
    let mut types: BTreeMap<&str, usize> = BTreeMap::new();
    for event in &events {
        assert_eq!(event["Artifact"], "notifications");
        assert_eq!(event["Comp"], "HOST1");
        assert_eq!(event["User"], "analyst");
        *types
            .entry(event["TimestampType"].as_str().unwrap())
            .or_default() += 1;
    }
    // 8 live and 2 deleted toasts; 5 handlers, one changed after it was created
    let expected = [
        ("Windows notification arrived (toast)", 10),
        (
            "Windows notification expiration (toast, scheduled removal)",
            10,
        ),
        (
            "Windows notification handler created (app registered for notifications)",
            5,
        ),
        ("Windows notification handler last modified", 1),
    ];
    for (label, n) in expected {
        assert_eq!(
            types.get(label).copied().unwrap_or(0),
            n,
            "{label}\n{types:?}"
        );
    }
    assert_eq!(events.len(), 26, "{types:?}");
    let arrival = events
        .iter()
        .find(|e| e["SourceField"] == "ArrivalTime" && e["Details"]["Tag"] == "backup-42")
        .expect("the backup toast's arrival");
    assert_eq!(arrival["Timestamp"], "2026-12-27T09:07:35.825590500Z");
    assert_eq!(arrival["Details"]["TimeRole"], "recorded_activity");
    assert_eq!(arrival["Details"]["Title"], "Backup finished");
    assert_eq!(arrival["Path"], POWERSHELL);
    let removed = events
        .iter()
        .find(|e| e["SourceField"] == "ArrivalTime" && e["Details"]["Tag"] == "mail-9001")
        .unwrap();
    assert_eq!(removed["Details"]["Status"], "Deleted");
    assert!(removed["Details"]["RecoveredFrom"].is_string());
    let expiry = events
        .iter()
        .find(|e| e["SourceField"] == "ExpiryTime" && e["Details"]["Tag"] == "backup-42")
        .unwrap();
    assert_eq!(expiry["Details"]["TimeRole"], "configuration_metadata");
}

#[test]
fn push_channels_and_handlers_get_their_own_timeline_events() {
    let temp = tempfile::tempdir().unwrap();
    let db = unpack(
        "synthetic/windows11",
        &temp.path().join("C").join(profile_dir("sample")),
    );
    let out = temp.path().join("records.jsonl");
    let r = run(&[
        "parse-sqlite",
        "notifications",
        "-f",
        arg(&db),
        "-o",
        arg(&out),
        "-t",
        "jsonl",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    let timeline = temp.path().join("timeline.jsonl");
    let r = run(&[
        "super-timeline",
        "--no-compression",
        "-f",
        arg(&out),
        "--input-artifact",
        "notifications",
        "--computer",
        "HOST1",
        "-o",
        arg(&timeline),
        "-t",
        "jsonl",
        "-K",
        "-q",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    let events = records(&timeline);
    let labels: Vec<&str> = events
        .iter()
        .map(|e| e["TimestampType"].as_str().unwrap())
        .collect();
    for label in [
        "Windows notification arrived (tile)",
        "Windows notification arrived (badge)",
        "Windows notification arrived (raw)",
        "Windows notification arrived (future)",
        "Windows push notification channel created",
        "Windows push notification channel expiration (scheduled)",
        "Windows notification handler last modified",
    ] {
        assert!(labels.contains(&label), "{label}\n{labels:?}");
    }
    // The impossible and unset times make no events
    let odd: Vec<_> = events
        .iter()
        .filter(|e| e["Details"]["Tag"] == "times")
        .collect();
    assert!(odd.is_empty(), "{odd:?}");
    let deleted: Vec<_> = events
        .iter()
        .filter(|e| e["Details"]["Status"] == "Deleted")
        .collect();
    assert_eq!(deleted.len(), 2);
    assert!(
        deleted
            .iter()
            .all(|e| e["Details"]["RecoveredFrom"].is_string())
    );
}
