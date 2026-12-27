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

//! `parse-sqlite capability-access` against the databases in `test_files/capability_access/`
//! (its README says what each holds and the independent readings every value below was checked
//! against).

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

/// Where Windows keeps the databases, below the volume.
const CAM_DIR: &str = "ProgramData/Microsoft/Windows/CapabilityAccessManager";
const USAGE: &str = "CapabilityAccessManager.db";
const CONSENT: &str = "CapabilityConsentStorage.db";
const USER: &str = "S-1-5-21-1000000001-1000000002-1000000003-1000";
const SECOND_USER: &str = "S-1-5-21-1000000001-1000000002-1000000003-1001";
const POWERSHELL: &str = r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe";
const PROBE: &str = r"C:\Temp\cam-claude\camprobe.exe";
const MEETING: &str = r"C:\Program Files\Contoso\Meeting\meeting.exe";

/// The gzipped files of `test_files/capability_access/<fixture>/`, decompressed into
/// `directory` under their own names.
fn unpack(fixture: &str, directory: &Path) -> PathBuf {
    std::fs::create_dir_all(directory).unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("test_files/capability_access")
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
const HASHES: [(&str, &str); 9] = [
    (
        "vm/CapabilityAccessManager.db",
        "79eb47e002c38fcbf2c4120a8ed92d2b17559d48025927c1df43af33b1342240",
    ),
    (
        "vm/CapabilityAccessManager.db-wal",
        "d4ee1e034e5901885837e7b5ab60de479d44b2ef128d5840b652ed9189c335ea",
    ),
    (
        "vm/CapabilityConsentStorage.db",
        "675478caa21a597f4076680a43e8d44eac82217efe4a6167d035aa1c694fd4ab",
    ),
    (
        "vm/CapabilityConsentStorage.db-wal",
        "0138d8f01798f0c821d810a51b9397efad4bec19980aa945dac57ea28ee6b644",
    ),
    (
        "synthetic/windows11/CapabilityAccessManager.db",
        "48dcd3278846b3ef248698cf8b4b5f90bf22cad9148b77c36bec57ef2cde0874",
    ),
    (
        "synthetic/windows11/CapabilityAccessManager.db-wal",
        "de2cd67a3bb3fbb677981952d7ea04ce6aba3d0ec585ae2266ce6d6c4b90913b",
    ),
    (
        "synthetic/windows11/CapabilityConsentStorage.db",
        "c9905d54895448555c6be486e0a739f01721e50dfb907e6a8ef4d7e468e7181a",
    ),
    (
        "synthetic/windows11-1537/CapabilityAccessManager.db",
        "5b7d12236a0f4a68a79ef5cb42aa3a4f5e5cd5dcb89cb151a9d9363bab2f5a66",
    ),
    (
        "synthetic/not-cam/CapabilityAccessManager.db",
        "b8397440d5382818d376c57dea7cc59a414320fd2c6d1472fc8808ea74857ebc",
    ),
];

/// Every fixture below `root`, each in its own folder; the hash of each file.
fn all_fixtures(root: &Path) -> Vec<(PathBuf, &'static str)> {
    for fixture in [
        "vm",
        "synthetic/windows11",
        "synthetic/windows11-1537",
        "synthetic/not-cam",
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

/// The records of one table with one status, in their order.
fn of<'a>(records: &'a [Value], table: &str, status: &str) -> Vec<&'a Value> {
    records
        .iter()
        .filter(|r| r["Table"] == table && r["Status"] == status)
        .collect()
}

#[test]
fn the_lab_vms_rows_are_read_from_the_wal_file() {
    let temp = tempfile::tempdir().unwrap();
    let dir = unpack("vm", &temp.path().join("C").join(CAM_DIR));
    let out = temp.path().join("records.jsonl");
    let r = run(&[
        "parse-sqlite",
        "capability-access",
        "-d",
        arg(temp.path()),
        "-o",
        arg(&out),
        "-t",
        "jsonl",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    for line in [
        "Capability Access Manager databases: 2\n",
        "Databases read: 2 (2 with a -wal file applied)\n",
        "Capability uses (usage history): 4\n",
        "Capabilities used: location 4\n",
        "Apps and programs: 2\n",
        "User SIDs: 1\n",
        "Usage times: 2026-12-27T09:12:55.619214800Z to 2026-12-27T09:16:00.093771300Z\n",
        "Global prompt rows: 1\n",
        "Consent settings: 14\n",
        "Deleted rows recovered: 2\n",
    ] {
        assert!(r.all().contains(line), "{line}\n{}", r.all());
    }
    let records = jsonl(&std::fs::read_to_string(&out).unwrap());
    assert_eq!(records.len(), 4 + 1 + 14 + 2);
    let uses = of(&records, "NonPackagedUsageHistory", "Live");
    // One row per use, written when the use stopped; FILETIMEs in UTC with all 7 digits
    let expected = [
        (
            1,
            "2026-12-27T09:12:55.619214800Z",
            "2026-12-27T09:13:00.637823600Z",
            5.0186088,
            POWERSHELL,
            "Windows PowerShell 5.1",
        ),
        (
            2,
            "2026-12-27T09:14:20.494807300Z",
            "2026-12-27T09:14:45.720186100Z",
            25.2253788,
            POWERSHELL,
            "Windows PowerShell 5.1",
        ),
        (
            3,
            "2026-12-27T09:15:42.149816200Z",
            "2026-12-27T09:15:50.075486200Z",
            7.92567,
            PROBE,
            "Juntei capability probe",
        ),
        (
            4,
            "2026-12-27T09:15:54.158104Z",
            "2026-12-27T09:16:00.093771300Z",
            5.9356673,
            PROBE,
            "Juntei capability probe",
        ),
    ];
    assert_eq!(uses.len(), expected.len());
    for (record, (id, start, stop, duration, path, app)) in uses.iter().zip(expected) {
        assert_eq!(record["SourceFile"], format!("C/{CAM_DIR}/{USAGE}"));
        assert_eq!(record["RecordType"], "Usage");
        assert_eq!(record["RowID"], id);
        assert_eq!(record["StartTime"], start);
        assert_eq!(record["StopTime"], stop);
        assert_eq!(record["DurationSeconds"], duration);
        assert_eq!(record["Capability"], "location");
        assert_eq!(record["AppType"], "NonPackaged");
        assert_eq!(record["BinaryPath"], path);
        assert_eq!(record["AppName"], app);
        assert_eq!(record["AccessBlocked"], 0);
        // 0 in a reference column is no reference
        assert!(record["FileID"].is_null() && record["ProgramID"].is_null());
        assert!(record["Problems"].is_null() && record["Confidence"].is_null());
    }
    // The use as SYSTEM has UserSid 0: no SID, and no user is guessed
    for record in &uses[..3] {
        assert_eq!(record["UserSID"], USER);
        assert!(record["User"].is_null());
    }
    assert!(uses[3]["UserSID"].is_null() && uses[3]["User"].is_null());
    // The request while the location was off: a prompt row without a prompt shown
    let prompt = of(&records, "NonPackagedGlobalPromptHistory", "Live");
    assert_eq!(prompt.len(), 1);
    assert_eq!(prompt[0]["RecordType"], "GlobalPrompt");
    assert!(prompt[0]["ShownTime"].is_null());
    assert_eq!(prompt[0]["BinaryName"], "powershell.exe");
    assert_eq!(
        prompt[0]["FileID"],
        "0000d908027157e7e52f13c784d1ac5905731fb42bab"
    );
    assert_eq!(
        prompt[0]["SHA1"],
        "d908027157e7e52f13c784d1ac5905731fb42bab"
    );
    assert_eq!(
        prompt[0]["ProgramID"],
        "000613f3d64372a89910e87831d5cfdea0d700000904"
    );
    // The privacy settings, named as the registry's ConsentStore keys show them
    let settings: Vec<(&str, &str, &str, &str, &str)> = records
        .iter()
        .filter(|r| r["RecordType"] == "Consent" && r["Status"] == "Live")
        .map(|r| {
            (
                r["Table"].as_str().unwrap(),
                r["Scope"].as_str().unwrap(),
                r["Capability"].as_str().unwrap(),
                r["PackageFamilyName"].as_str().unwrap_or(""),
                r["Setting"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        settings,
        [
            ("SystemGlobal", "System", "location", "", "Deny"),
            ("SystemGlobal", "System", "humanPresence", "", "Deny"),
            ("SystemGlobal", "System", "microphone", "", "Allow"),
            ("SystemGlobal", "System", "webcam", "", "Allow"),
            ("UserGlobal", "User", "webcam", "", "Allow"),
            ("UserGlobal", "User", "microphone", "", "Allow"),
            ("ClassicGlobal", "DesktopApps", "location", "", "Allow"),
            ("ClassicGlobal", "DesktopApps", "webcam", "", "Allow"),
            ("ClassicGlobal", "DesktopApps", "microphone", "", "Allow"),
            (
                "App",
                "App",
                "microphone",
                "Microsoft.WindowsCamera_8wekyb3d8bbwe",
                "Prompt"
            ),
            (
                "App",
                "App",
                "webcam",
                "Microsoft.WindowsCamera_8wekyb3d8bbwe",
                "Prompt"
            ),
            (
                "App",
                "App",
                "location",
                "Microsoft.WindowsCamera_8wekyb3d8bbwe",
                "Prompt"
            ),
            (
                "App",
                "App",
                "microphone",
                "Microsoft.WindowsSoundRecorder_8wekyb3d8bbwe",
                "Prompt"
            ),
            (
                "App",
                "App",
                "systemAIModels",
                "Microsoft.WindowsNotepad_8wekyb3d8bbwe",
                "Allow"
            ),
        ]
    );
    assert!(
        records
            .iter()
            .filter(|r| r["RecordType"] == "Consent")
            .all(|r| r["SourceFile"] == format!("C/{CAM_DIR}/{CONSENT}") && r["RowID"].is_null())
    );
    // The user's location setting, written, changed and deleted: both versions, from
    // superseded -wal frames
    let deleted = of(&records, "UserGlobal", "Deleted");
    assert_eq!(deleted.len(), 2);
    let mut values: Vec<&str> = deleted
        .iter()
        .map(|r| r["Setting"].as_str().unwrap())
        .collect();
    values.sort_unstable();
    assert_eq!(values, ["Allow", "Deny"]);
    for record in deleted {
        assert_eq!(record["Capability"], "location");
        assert_eq!(record["UserSID"], USER);
        assert_eq!(record["Confidence"], "Medium");
        let origin = record["RecoveredFrom"].as_str().unwrap();
        assert!(origin.contains("superseded WAL frame"), "{origin}");
    }
    // Without its -wal file the usage database holds no rows: it says so
    std::fs::remove_file(dir.join(format!("{USAGE}-wal"))).unwrap();
    let r = run(&[
        "parse-sqlite",
        "capability-access",
        "-f",
        arg(&dir.join(USAGE)),
        "-t",
        "jsonl",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(jsonl(&r.stdout).is_empty(), "{}", r.stdout);
    assert!(
        r.stderr.contains(
            "CapabilityAccessManager.db: no -wal file beside it: the database is in WAL mode"
        ),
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
            "capability-access",
            "-d",
            arg(temp.path()),
            "-o",
            arg(path),
            "-t",
            kind,
        ]);
        assert_eq!(r.code, 0, "{kind}: {}", r.all());
        assert!(
            r.all()
                .contains("Databases read: 5 (3 with a -wal file applied)"),
            "{kind}: {}",
            r.all()
        );
        assert!(
            r.all()
                .contains("Not Capability Access Manager databases: 1"),
            "{kind}: {}",
            r.all()
        );
    }
    let (header, rows) = csv_rows(&csv);
    let lines = jsonl(&std::fs::read_to_string(&jsonl_path).unwrap());
    let pretty: Vec<Value> =
        serde_json::Deserializer::from_str(&std::fs::read_to_string(&json).unwrap())
            .into_iter::<Value>()
            .map(Result::unwrap)
            .collect();
    assert_eq!(lines.len(), 50);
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
                other => other.to_string(),
            };
            assert_eq!(cell, &text, "{key} of {csv_row:?}");
        }
        // Numbers stay numbers
        for key in ["RowID", "AccessBlocked", "SettingValue", "DurationSeconds"] {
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
    // Records on stdout: nothing else there
    let r = run(&[
        "parse-sqlite",
        "capability-access",
        "-f",
        arg(&temp.path().join("vm").join(USAGE)),
        "-t",
        "jsonl",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    let records = jsonl(&r.stdout);
    assert_eq!(records.len(), 5);
    // A file given alone is shown by its name
    assert!(records.iter().all(|r| r["SourceFile"] == USAGE));
}

#[test]
fn reused_ids_do_not_assign_a_new_user_or_program_to_an_older_usage() {
    let temp = tempfile::tempdir().unwrap();
    let dir = unpack("synthetic/reused-ids", temp.path());
    let r = run(&[
        "parse-sqlite",
        "capability-access",
        "-d",
        arg(&dir),
        "-t",
        "jsonl",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    let rows = jsonl(&r.stdout);
    assert_eq!(rows.len(), 2);
    let live = of(&rows, "NonPackagedUsageHistory", "Live")[0];
    assert_eq!(live["BinaryPath"], r"C:\Test\Second.exe");
    assert_eq!(live["Capability"], "location");
    assert_eq!(live["AppName"], "Second");
    assert!(live["UserSID"].as_str().unwrap().ends_with("-1002"));
    assert!(live["Problems"].is_null());
    let deleted = of(&rows, "NonPackagedUsageHistory", "Deleted")[0];
    assert_eq!(deleted["ServiceName"], "StableService");
    assert_eq!(deleted["RowID"], 1);
    for key in ["Capability", "BinaryPath", "AppName", "UserSID"] {
        assert!(deleted[key].is_null(), "{key}: {deleted}");
    }
    let problems = deleted["Problems"].as_str().unwrap();
    for key in ["Capability 1", "BinaryFullPath 1", "AppName 1", "UserSid 1"] {
        assert!(problems.contains(key), "{problems}");
    }
}

#[test]
fn synthetic_databases_cover_packaged_apps_references_and_recovered_rows() {
    let temp = tempfile::tempdir().unwrap();
    let dir = unpack("synthetic/windows11", &temp.path().join("w11"));
    let out = temp.path().join("records.jsonl");
    let r = run(&[
        "parse-sqlite",
        "capability-access",
        "-d",
        arg(&dir),
        "-o",
        arg(&out),
        "-t",
        "jsonl",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    for line in [
        "CapabilityAccessManager.db: -wal file: 10 frames after its last commit (a transaction that never committed) were not applied",
        "CapabilityConsentStorage.db: no -wal file beside it",
        "Capability uses (usage history): 9\n",
        "Uses with AccessBlocked set: 1\n",
        "Global prompt rows: 2\n",
        "Identity rows: 1\n",
        "Consent settings: 10\n",
        "Deleted rows recovered: 3\n",
        "Uncommitted WAL rows: 1\n",
        "Records with problems: 2\n",
    ] {
        assert!(r.all().contains(line), "{line}\n{}", r.all());
    }
    let records = jsonl(&std::fs::read_to_string(&out).unwrap());
    // Packaged apps: the package family and the app name
    let packaged = of(&records, "PackagedUsageHistory", "Live");
    assert_eq!(packaged.len(), 2);
    assert_eq!(packaged[0]["AppType"], "Packaged");
    assert_eq!(
        packaged[0]["PackageFamilyName"],
        "Microsoft.WindowsCamera_8wekyb3d8bbwe"
    );
    assert_eq!(packaged[0]["AppName"], "Camera");
    assert_eq!(packaged[0]["Capability"], "webcam");
    assert_eq!(packaged[0]["DurationSeconds"], 120.0);
    assert_eq!(packaged[0]["Label"], 2);
    assert!(packaged[0]["BinaryPath"].is_null());
    assert_eq!(packaged[1]["Capability"], "microphone");
    assert_eq!(packaged[1]["StartTime"], "2026-11-20T08:33:00.123456700Z");
    assert_eq!(packaged[1]["StopTime"], "2026-11-20T08:33:00.623456700Z");
    assert_eq!(packaged[1]["DurationSeconds"], 0.5);
    let uses = of(&records, "NonPackagedUsageHistory", "Live");
    let ids: Vec<i64> = uses.iter().map(|r| r["RowID"].as_i64().unwrap()).collect();
    assert_eq!(ids, [1, 2, 3, 4, 7, 8, 10]);
    // Every reference resolved through its lookup table
    assert_eq!(uses[0]["BinaryPath"], MEETING);
    assert_eq!(uses[0]["AppName"], "Contoso Meeting");
    assert_eq!(
        uses[0]["FileID"],
        "0000abababababababababababababababababababab"
    );
    assert_eq!(uses[0]["SHA1"], "ab".repeat(20));
    assert_eq!(
        uses[0]["ProgramID"],
        "0000cdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcd0000ffff"
    );
    assert_eq!(uses[0]["Context"], 1);
    assert_eq!(uses[0]["DurationSeconds"], 2700.0);
    assert_eq!(
        uses[1]["AccessGUID"],
        "{0A1B2C3D-0000-1111-2222-333344445555}"
    );
    // A blocked use: only its stop time, no duration
    assert_eq!(uses[2]["AccessBlocked"], 1);
    assert!(uses[2]["StartTime"].is_null() && uses[2]["DurationSeconds"].is_null());
    assert_eq!(uses[2]["StopTime"], "2026-11-20T09:30:00.123456700Z");
    // A service's use as SYSTEM: the well-known SID is named, and the basis given
    assert_eq!(uses[3]["ServiceName"], "ContosoSensorSvc_1a2b3");
    assert_eq!(uses[3]["UserSID"], "S-1-5-18");
    assert_eq!(uses[3]["User"], "NT AUTHORITY\\SYSTEM");
    assert_eq!(uses[3]["UserSource"], "WellKnownSID");
    // A local account's SID is never resolved to a name the database does not hold
    assert_eq!(uses[4]["UserSID"], SECOND_USER);
    assert!(uses[4]["User"].is_null() && uses[4]["UserSource"].is_null());
    // References to no row and a stop before the start: kept, and named in Problems
    assert!(uses[5]["Capability"].is_null() && uses[5]["AppName"].is_null());
    assert_eq!(uses[5]["StartTime"], "2026-11-20T09:45:00.123456700Z");
    assert_eq!(uses[5]["StopTime"], "2026-11-20T09:44:00.123456700Z");
    assert!(uses[5]["DurationSeconds"].is_null());
    assert_eq!(
        uses[5]["Problems"],
        "Capability 9 is not in Capabilities; AppName 7 is not in AppNames; LastUsedTimeStop is before LastUsedTimeStart"
    );
    // A start time that is no FILETIME stays out of the time column
    assert!(uses[6]["StartTime"].is_null());
    assert_eq!(uses[6]["StopTime"], "2026-11-20T09:55:00.123456700Z");
    assert_eq!(
        uses[6]["Problems"],
        "LastUsedTimeStart: \"soon\" is not a FILETIME"
    );
    // Uses deleted before the last checkpoint (free space of the database file) and in the
    // -wal file
    let deleted = of(&records, "NonPackagedUsageHistory", "Deleted");
    let found: Vec<(Option<i64>, &str, &str, &str)> = deleted
        .iter()
        .map(|r| {
            (
                r["RowID"].as_i64(),
                r["StartTime"].as_str().unwrap(),
                r["Capability"].as_str().unwrap(),
                r["Confidence"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        found,
        [
            (
                Some(6),
                "2026-11-14T08:30:00.123456700Z",
                "microphone",
                "High"
            ),
            (Some(9), "2026-11-20T09:50:00.123456700Z", "webcam", "High"),
            (
                None,
                "2026-11-15T08:30:00.123456700Z",
                "microphone",
                "Medium"
            ),
        ]
    );
    assert_eq!(deleted[2]["LostColumns"], serde_json::json!(["ID"]));
    assert!(
        deleted[2]["RecoveredFrom"]
            .as_str()
            .unwrap()
            .contains("record header rebuilt")
    );
    assert!(deleted.iter().all(|r| r["UserSID"] == SECOND_USER));
    // An earlier version of a live row is no deleted row: row 10 is reported once
    assert_eq!(
        records
            .iter()
            .filter(|r| r["Table"] == "NonPackagedUsageHistory" && r["RowID"] == 10)
            .count(),
        1
    );
    // A transaction that never committed: marked, never Live
    let pending = of(&records, "PackagedUsageHistory", "Uncommitted");
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0]["RowID"], 3);
    assert_eq!(pending[0]["UserSID"], SECOND_USER);
    assert!(
        pending[0]["RecoveredFrom"]
            .as_str()
            .unwrap()
            .contains("uncommitted WAL frame")
    );
    // Prompt and identity rows
    let prompt = of(&records, "NonPackagedGlobalPromptHistory", "Live");
    assert_eq!(prompt[0]["ShownTime"], "2026-11-20T09:29:00.123456700Z");
    assert_eq!(prompt[0]["BinaryName"], "meeting.exe");
    let prompt = of(&records, "PackagedGlobalPromptHistory", "Live");
    assert_eq!(
        prompt[0]["PackageFamilyName"],
        "Microsoft.WindowsCamera_8wekyb3d8bbwe"
    );
    assert_eq!(prompt[0]["Capability"], "location");
    let identity = of(&records, "NonPackagedIdentityRelationship", "Live");
    assert_eq!(identity[0]["RecordType"], "Identity");
    assert_eq!(
        identity[0]["LastObservedTime"],
        "2026-11-20T08:39:00.123456700Z"
    );
    assert_eq!(identity[0]["BinaryPath"], MEETING);
    // Settings: only the tables whose values were checked get a name and a scope
    let settings: Vec<(&str, Value, Value, Value, Value)> = records
        .iter()
        .filter(|r| r["RecordType"] == "Consent")
        .map(|r| {
            (
                r["Table"].as_str().unwrap(),
                r["Scope"].clone(),
                r["Setting"].clone(),
                r["SettingValue"].clone(),
                r["ConsentID"].clone(),
            )
        })
        .collect();
    let id = Value::from("{11111111-2222-3333-4444-555555555555}");
    assert_eq!(
        settings,
        [
            (
                "SystemGlobal",
                "System".into(),
                "Allow".into(),
                1.into(),
                Value::Null
            ),
            (
                "SystemGlobal",
                "System".into(),
                "Allow".into(),
                1.into(),
                Value::Null
            ),
            (
                "UserGlobal",
                "User".into(),
                "Allow".into(),
                1.into(),
                Value::Null
            ),
            (
                "UserGlobal",
                "User".into(),
                "Deny".into(),
                2.into(),
                Value::Null
            ),
            (
                "ClassicGlobal",
                "DesktopApps".into(),
                "Deny".into(),
                2.into(),
                Value::Null
            ),
            ("App", "App".into(), "Allow".into(), 1.into(), Value::Null),
            // A value with no known meaning keeps its number only
            ("App", "App".into(), Value::Null, 0.into(), Value::Null),
            (
                "UserGlobalWithConsentID",
                Value::Null,
                Value::Null,
                1.into(),
                id.clone()
            ),
            ("AppWithConsentID", Value::Null, Value::Null, 2.into(), id),
            (
                "ShowGlobalPrompts",
                Value::Null,
                Value::Null,
                1.into(),
                Value::Null
            ),
        ]
    );
    let system = records
        .iter()
        .find(|r| r["Table"] == "UserGlobal" && r["UserSID"] == "S-1-5-18")
        .unwrap();
    assert_eq!(system["User"], "NT AUTHORITY\\SYSTEM");
}

#[test]
fn table_names_alone_do_not_prove_a_database_records_privacy_settings() {
    let temp = tempfile::tempdir().unwrap();
    let db = unpack("synthetic/windows11", temp.path()).join(CONSENT);
    let mut bytes = std::fs::read(&db).unwrap();
    // Rename the capability columns while retaining the App table and its Value column.
    for i in 0..=bytes.len() - 10 {
        if &bytes[i..i + 10] == b"Capability" {
            bytes[i..i + 10].copy_from_slice(b"Preference");
        }
    }
    std::fs::write(&db, bytes).unwrap();
    let r = run(&[
        "parse-sqlite",
        "capability-access",
        "-f",
        arg(&db),
        "-t",
        "jsonl",
    ]);
    assert_ne!(r.code, 0);
    assert!(r.stdout.is_empty());
    assert!(
        r.stderr
            .contains("Not read as a Capability Access Manager database"),
        "{}",
        r.all()
    );
}

#[test]
fn older_damaged_and_foreign_databases_are_reported_without_losing_the_rest() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("evidence");
    // The older table definitions: no Context, no BinaryName
    unpack("synthetic/windows11-1537", &root.join("old"));
    // Another program's database and a file that is not SQLite, under the same names
    unpack("synthetic/not-cam", &root.join("other"));
    std::fs::create_dir_all(root.join("junk")).unwrap();
    std::fs::write(root.join("junk").join(CONSENT), b"not a database at all").unwrap();
    // A database cut after its first page: the schema survives, the rows do not (last, as
    // only the first 10 messages are printed)
    let cut = unpack("synthetic/windows11-1537", &root.join("zz-cut"));
    let data = std::fs::read(cut.join(USAGE)).unwrap();
    std::fs::write(cut.join(USAGE), &data[..4096]).unwrap();
    let out = temp.path().join("records.jsonl");
    let r = run(&[
        "parse-sqlite",
        "capability-access",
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
        "Not Capability Access Manager databases: 2\n",
        "Not read as a Capability Access Manager database: other/CapabilityAccessManager.db: no usage history or consent tables",
        "Not read as a Capability Access Manager database: junk/CapabilityConsentStorage.db: 21 bytes, too short for a database header",
        "zz-cut/CapabilityAccessManager.db: the header counts 14 pages, the file holds 1 (truncated)",
    ] {
        assert!(r.all().contains(line), "{line}\n{}", r.all());
    }
    let records = jsonl(&std::fs::read_to_string(&out).unwrap());
    let old: Vec<_> = records
        .iter()
        .filter(|r| r["SourceFile"] == "old/CapabilityAccessManager.db")
        .collect();
    assert_eq!(old.len(), 3);
    // Columns the older schema does not have are empty, not an error
    assert!(
        old.iter().all(|r| r["Context"].is_null()
            && r["BinaryName"].is_null()
            && r["Problems"].is_null())
    );
    assert_eq!(old[0]["Label"], 2);
    assert_eq!(old[0]["StartTime"], "2026-11-20T08:30:00.123456700Z");
    assert_eq!(old[1]["AppName"], "Sound Recorder");
    assert_eq!(old[2]["RecordType"], "GlobalPrompt");
    // A database with nothing readable
    let r = run(&[
        "parse-sqlite",
        "capability-access",
        "-f",
        arg(&root.join("other").join(USAGE)),
    ]);
    assert_eq!(r.code, 1, "{}", r.all());
}

#[test]
fn damaged_wal_files_are_reported_and_their_valid_frames_still_apply() {
    let temp = tempfile::tempdir().unwrap();
    let dir = unpack("synthetic/windows11", temp.path());
    let wal = dir.join(format!("{USAGE}-wal"));
    let log = std::fs::read(&wal).unwrap();
    let frame = 24 + 4096;
    let db = dir.join(USAGE);
    let parse = || {
        run(&[
            "parse-sqlite",
            "capability-access",
            "-f",
            arg(&db),
            "-t",
            "jsonl",
        ])
    };
    // Frames from the third on with other salts (left from an earlier use of the log): the
    // first two still apply, the rows of the rest are marked
    let mut stale = log.clone();
    for byte in &mut stale[32 + 2 * frame + 8..32 + 2 * frame + 16] {
        *byte ^= 0xFF;
    }
    std::fs::write(&wal, &stale).unwrap();
    let r = parse();
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(
        r.stderr.contains(
            "-wal file: 13 of its 15 frames follow the first frame whose checksum or salts fail"
        ),
        "{}",
        r.stderr
    );
    let records = jsonl(&r.stdout);
    let live: Vec<i64> = of(&records, "NonPackagedUsageHistory", "Live")
        .iter()
        .map(|r| r["RowID"].as_i64().unwrap())
        .collect();
    assert_eq!(live, [1, 2, 3, 4, 7, 8]);
    let invalid: Vec<(&str, i64)> = records
        .iter()
        .filter(|r| r["Status"] == "InvalidWAL")
        .map(|r| (r["Table"].as_str().unwrap(), r["RowID"].as_i64().unwrap()))
        .collect();
    assert_eq!(
        invalid,
        [
            ("NonPackagedUsageHistory", 9),
            ("NonPackagedUsageHistory", 10),
            ("PackagedUsageHistory", 3),
        ]
    );
    // A -wal file whose header is damaged is ignored, as SQLite ignores it
    let mut damaged = log.clone();
    damaged[..4].copy_from_slice(b"JUNK");
    std::fs::write(&wal, &damaged).unwrap();
    let r = parse();
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(
        r.stderr.contains("WAL ignored: magic number"),
        "{}",
        r.stderr
    );
    let live = of(&jsonl(&r.stdout), "NonPackagedUsageHistory", "Live").len();
    assert_eq!(live, 4);
    // A -wal file cut in the middle of a frame: the frames before the cut still apply
    std::fs::write(&wal, &log[..32 + 2 * frame + 100]).unwrap();
    let r = parse();
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(
        r.stderr.contains("bytes after the last whole frame"),
        "{}",
        r.stderr
    );
    let live = of(&jsonl(&r.stdout), "NonPackagedUsageHistory", "Live").len();
    assert_eq!(live, 6);
    // Random bytes in place of the database's pages after the first: no panic, the damage is
    // reported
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
    let r = parse();
    assert!(r.code == 0 || r.code == 1, "{}", r.all());
    assert!(!r.all().contains("panicked"), "{}", r.all());
}

#[test]
fn input_and_output_errors() {
    let temp = tempfile::tempdir().unwrap();
    let dir = unpack("vm", temp.path());
    let db = dir.join(USAGE);
    let r = run(&[
        "parse-sqlite",
        "capability-access",
        "-f",
        arg(&temp.path().join("absent.db")),
    ]);
    assert_eq!(r.code, 1);
    assert!(r.all().contains("The file does not exist"), "{}", r.all());
    let r = run(&[
        "parse-sqlite",
        "capability-access",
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
    let r = run(&["parse-sqlite", "capability-access", "-d", arg(&empty)]);
    assert_eq!(r.code, 1);
    assert!(
        r.all().contains(
            "No Capability Access Manager databases (CapabilityAccessManager.db, CapabilityConsentStorage.db) were found in"
        ),
        "{}",
        r.all()
    );
    // Without -o the summary alone says how to save
    let r = run(&["parse-sqlite", "capability-access", "-f", arg(&db)]);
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
        "capability-access",
        "-f",
        arg(&db),
        "-o",
        arg(&out),
    ]);
    assert_eq!(r.code, 1, "{}", r.all());
    assert_eq!(std::fs::read_to_string(&out).unwrap(), "keep");
    let r = run(&["parse-sqlite", "capability-access", "-f", arg(&db), "-C"]);
    assert_eq!(r.code, 2, "{}", r.all());
    assert!(r.all().contains("--output"), "{}", r.all());
}

#[test]
fn clobber_refuses_the_databases_and_their_companions() {
    let temp = tempfile::tempdir().unwrap();
    let dir = unpack("vm", temp.path());
    for base in [USAGE, CONSENT] {
        for suffix in ["", "-wal", "-SHM", "-Journal"] {
            let path = dir.join(format!("{base}{suffix}"));
            if !path.exists() {
                std::fs::write(&path, b"preserve this companion").unwrap();
            }
            let before = sha256(&path);
            let alias = dir.join(format!("{base}{suffix}-report.csv"));
            std::fs::hard_link(&path, &alias).unwrap();
            let check = |out: &Path| {
                let r = run(&[
                    "parse-sqlite",
                    "capability-access",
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
                let link = dir.join(format!("{base}{suffix}-link.csv"));
                std::os::unix::fs::symlink(&path, &link).unwrap();
                check(&link);
            }
        }
    }
}

#[test]
fn help_names_the_command_and_its_options() {
    let r = run(&["parse-sqlite", "--help"]);
    assert!(r.all().contains("capability-access"), "{}", r.stdout);
    let r = run(&["parse-sqlite", "capability-access", "--help"]);
    assert_eq!(r.code, 0);
    for text in [
        "juntei parse-sqlite capability-access <INPUT> [OPTIONS]",
        "-d, --directory <DIR>",
        "-f, --file <FILE>",
        "-o, --output <FILE>",
        "-t, --output-type <TYPE>",
        "-C, --clobber",
        "CapabilityAccessManager.db",
        "CapabilityConsentStorage.db",
    ] {
        assert!(r.all().contains(text), "{text}\n{}", r.stdout);
    }
}

#[test]
fn auto_parse_saves_the_records_under_process_execution_and_the_timeline_gets_the_uses() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("evidence");
    let host = root.join("HOST1");
    unpack("vm", &host.join("C").join(CAM_DIR));
    std::fs::create_dir_all(host.join("C/Windows/System32")).unwrap();
    // A second host with the synthetic databases, a third without any: skipped there
    let second = root.join("HOST2");
    unpack("synthetic/windows11", &second.join("C").join(CAM_DIR));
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
        .filter(|task| task["Artifact"] == "capability-access" && task["Purpose"] == "artifact")
        .collect();
    assert_eq!(tasks.len(), 3, "{tasks:?}");
    for task in &tasks {
        assert_eq!(task["Category"], "ProcessExecution");
        let command: Vec<&str> = task["Command"]
            .as_array()
            .unwrap()
            .iter()
            .map(|arg| arg.as_str().unwrap())
            .collect();
        assert_eq!(command[1..4], ["parse-sqlite", "capability-access", "-d"]);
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
                    .ends_with(&format!("{host}/ProcessExecution/CapabilityAccess.csv")),
                "{}",
                task["Output"]
            );
        }
    }
    let csv = output.join("HOST1/ProcessExecution/CapabilityAccess.csv");
    let (_, rows) = csv_rows(&csv);
    assert_eq!(rows.len(), 21);
    // Provenance relative to the parser's input directory, never absolute
    assert_eq!(rows[0]["SourceFile"], format!("{CAM_DIR}/{USAGE}"));
    // -Z converts every time column
    assert_eq!(rows[0]["StartTime"], "2026-12-27T18:12:55.619214800+09:00");
    assert_eq!(rows[0]["StopTime"], "2026-12-27T18:13:00.637823600+09:00");
    assert!(
        !std::fs::read_to_string(&csv).unwrap().contains(arg(&root)),
        "an absolute path leaked"
    );
    let all = jsonl(&std::fs::read_to_string(&combined).unwrap());
    let records: Vec<_> = all
        .iter()
        .filter(|r| r["Artifact"] == "capability-access")
        .collect();
    assert_eq!(records.len(), 21 + 26);
    // super-timeline from the CSV output: a use's start and stop, nothing else
    let timeline = temp.path().join("timeline.jsonl");
    let r = run(&[
        "super-timeline",
        "--no-compression",
        "-d",
        arg(&output),
        "--artifact",
        "capability-access",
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
    assert_eq!(host1.len(), 8);
    let first = host1
        .iter()
        .find(|e| e["Timestamp"] == "2026-12-27T09:12:55.619214800Z")
        .expect("the first use's start");
    assert_eq!(first["TimestampType"], "Capability use started (location)");
    assert_eq!(first["SourceField"], "StartTime");
    assert_eq!(first["Path"], POWERSHELL);
    assert_eq!(first["User"], USER);
    assert_eq!(first["Details"]["TimeRole"], "recorded_activity");
    assert_eq!(first["Details"]["AppName"], "Windows PowerShell 5.1");
    let stop = host1
        .iter()
        .find(|e| e["Timestamp"] == "2026-12-27T09:16:00.093771300Z")
        .unwrap();
    assert_eq!(stop["TimestampType"], "Capability use stopped (location)");
    assert_eq!(stop["Path"], PROBE);
    // The synthetic host: 12 committed uses (3 of them deleted) with 22 times (the blocked
    // use has no start, one start is text); the uncommitted use gets no event
    let host2: Vec<_> = events.iter().filter(|e| e["Comp"] == "HOST2").collect();
    assert_eq!(host2.len(), 22, "{host2:#?}");
    assert!(
        host2
            .iter()
            .all(|e| e["Details"]["Status"] != "Uncommitted")
    );
    assert_eq!(
        host2
            .iter()
            .filter(|e| e["Details"]["Status"] == "Deleted")
            .count(),
        6
    );
    let blocked: Vec<_> = host2
        .iter()
        .filter(|e| e["Details"]["AccessBlocked"] == "1")
        .collect();
    assert_eq!(blocked.len(), 1);
    assert_eq!(
        blocked[0]["TimestampType"],
        "Capability use stopped (location)"
    );
    let system = host2
        .iter()
        .find(|e| e["Details"]["ServiceName"] == "ContosoSensorSvc_1a2b3")
        .unwrap();
    assert_eq!(system["User"], "NT AUTHORITY\\SYSTEM");
    let unknown = host2
        .iter()
        .find(|e| e["Timestamp"] == "2026-11-20T09:45:00.123456700Z")
        .unwrap();
    assert_eq!(
        unknown["TimestampType"],
        "Capability use started (unknown capability)"
    );
}
