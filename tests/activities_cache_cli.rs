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

//! `parse-sqlite activities-cache` against the public Windows Timeline databases and the synthetic
//! ones in `test_files/activities_cache/` (its README names the sources and the independent
//! readings every value below was checked against).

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

/// Where Windows keeps a user's Timeline database, below the volume.
fn account_dir(user: &str) -> String {
    format!("Users/{user}/AppData/Local/ConnectedDevicesPlatform/L.{user}")
}

/// The gzipped files of `test_files/activities_cache/<fixture>/`, decompressed into `directory`
/// under their own names; the database's path.
fn unpack(fixture: &str, directory: &Path) -> PathBuf {
    std::fs::create_dir_all(directory).unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("test_files/activities_cache")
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
    directory.join("ActivitiesCache.db")
}

fn sha256(path: &Path) -> String {
    let digest = Sha256::digest(std::fs::read(path).unwrap());
    digest.iter().map(|b| format!("{b:02x}")).collect()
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

fn record<'a>(rows: &'a [BTreeMap<String, String>], id: &str) -> &'a BTreeMap<String, String> {
    rows.iter()
        .find(|r| r["ID"] == id && r["RecordType"] == "Activity")
        .unwrap_or_else(|| panic!("no activity {id}"))
}

fn arg(path: &Path) -> &str {
    path.to_str().unwrap()
}

/// The three museum databases, each in the folders Windows keeps it in, as three computers.
fn museum(root: &Path) -> [PathBuf; 3] {
    [
        ("Win10-APTSimulatorVM", "HOST1", "apt"),
        ("Win10-RathbunVM", "HOST2", "rathbun"),
        ("Win11-RathbunVM", "HOST3", "rathbun"),
    ]
    .map(|(fixture, host, user)| {
        unpack(
            &format!("museum/{fixture}"),
            &root.join(host).join("C").join(account_dir(user)),
        )
    })
}

/// SHA-256 of the uncompressed museum databases and their -wal files (the README lists them).
const MUSEUM_HASHES: [(&str, &str); 6] = [
    (
        "HOST1",
        "8599f6b7a7677bd0c31b2c9828da3543728dec16afe09f5da772ffcc0dffea06",
    ),
    (
        "HOST1-wal",
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
    ),
    (
        "HOST2",
        "095adb27b7e55691396f2ec894e9d7de2f7a6593600f7eb7b6f1f0ff2d434891",
    ),
    (
        "HOST2-wal",
        "8eea3663c5b886dfd7adb8b3df0c2b4078b2b474588d26537399f674d3ca3e9a",
    ),
    (
        "HOST3",
        "b82d1534443cd79c7b4898e2601384d510b4e89716063530855d71a363219471",
    ),
    (
        "HOST3-wal",
        "4a724f9870e4f20cc2e28603dfe16cc78fc05428948606b711e3cc1b0550db0e",
    ),
];

fn museum_hashes(databases: &[PathBuf; 3]) -> Vec<String> {
    databases
        .iter()
        .flat_map(|db| {
            [
                sha256(db),
                sha256(&db.with_file_name("ActivitiesCache.db-wal")),
            ]
        })
        .collect()
}

#[test]
fn museum_databases_with_their_wal_files_match_the_sqlite_reading() {
    let temp = tempfile::tempdir().unwrap();
    museum(temp.path());
    let out = temp.path().join("timeline.csv");
    let r = run(&[
        "parse-sqlite",
        "activities-cache",
        "-d",
        arg(temp.path()),
        "-o",
        arg(&out),
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    for line in [
        "Windows Timeline databases: 3",
        "Databases read: 3 (2 with a -wal file applied)",
        "Accounts: L.apt (user apt), L.rathbun (user rathbun)",
        "Activities: 84",
        "Pending operations (ActivityOperation): 0",
        "Activity types: AppInUse 33, CopyPaste 16, Open 28, Settings 7",
        "Local only (IsLocalOnly = 1): 28",
        "Device IDs (PlatformDeviceId): 3",
        "Start times: 2022-03-05T13:09:32Z to 2022-03-10T21:43:47Z",
    ] {
        assert!(r.all().contains(line), "{line}\n{}", r.all());
    }
    // No deleted rows: every older row version in the -wal files is of a row still live
    assert!(!r.all().contains("Deleted rows recovered"), "{}", r.all());
    assert!(!r.all().contains("problems"), "{}", r.all());
    let (header, rows) = csv_rows(&out);
    assert_eq!(header[0], "SourceFile");
    assert_eq!(header.last().unwrap(), "Problems");
    assert!(header.contains(&"PackageID-Hash".to_string()));
    assert_eq!(rows.len(), 84);
    for (host, count) in [("HOST1", 40), ("HOST2", 14), ("HOST3", 30)] {
        assert_eq!(
            rows.iter()
                .filter(|r| r["SourceFile"].starts_with(&format!("{host}/C/Users/")))
                .count(),
            count,
            "{host}"
        );
    }
    assert!(rows.iter().all(|r| r["Status"] == "Live"
        && r["RecordType"] == "Activity"
        && r["UserSource"] == "ProfilePath"
        && r["Problems"].is_empty()));
    // Windows 10: PowerShell in use for 203 seconds (in the -wal file only)
    let in_use = record(&rows, "{D2E5B1A6-BD71-5233-281A-79B6A9FA6CB1}");
    for (key, value) in [
        (
            "SourceFile",
            "HOST2/C/Users/rathbun/AppData/Local/ConnectedDevicesPlatform/L.rathbun/ActivitiesCache.db",
        ),
        ("User", "rathbun"),
        ("AccountFolder", "L.rathbun"),
        ("StartTime", "2022-03-05T13:19:59Z"),
        ("EndTime", "2022-03-05T13:23:32Z"),
        ("ActiveDurationSeconds", "203"),
        ("ActivityType", "6"),
        ("ActivityTypeName", "AppInUse"),
        (
            "App",
            r"{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\WindowsPowerShell\v1.0\powershell.exe",
        ),
        ("AppPlatform", "packageId"),
        (
            "AppPath",
            r"%windir%\system32\WindowsPowerShell\v1.0\powershell.exe",
        ),
        ("PayloadType", "UserEngaged"),
        ("UserTimezone", "America/New_York"),
        ("ActivityStatus", "1"),
        ("ActivityStatusName", "Active"),
        ("IsLocalOnly", "0"),
        (
            "PlatformDeviceID",
            "CBFJrcfPMM5QAiODBW0b98ISTwUBhJOv3hvmOcwI0QY=",
        ),
        ("LastModifiedTime", "2022-03-05T13:22:54Z"),
        ("LastModifiedOnClient", "2022-03-05T13:23:32Z"),
        ("ExpirationTime", "2022-04-04T13:23:32Z"),
        ("CreatedInCloud", ""),
        ("ETag", "22"),
        ("Priority", "3"),
    ] {
        assert_eq!(in_use[key], value, "{key}");
    }
    assert_eq!(
        in_use["PackageIDs"],
        r"windows_win32: {1ac14e77-02e7-4e5d-b744-2eb1ae5198b7}\windowspowershell\v1.0\powershell.exe | windows_win32: {d65231b0-b2f1-4857-a4ce-a8e7c6ea7d27}\windowspowershell\v1.0\powershell.exe | packageid: {1ac14e77-02e7-4e5d-b744-2eb1ae5198b7}\windowspowershell\v1.0\powershell.exe | host"
    );
    assert!(in_use["Payload"].contains("\"activeDurationSeconds\":203"));
    // A file opened in Notepad: its path and content URI
    let opened = record(&rows, "{FA0995AA-2D89-5145-2345-1A30DF9A032F}");
    assert_eq!(opened["ActivityTypeName"], "Open");
    assert_eq!(opened["StartTime"], "2022-03-05T13:23:01Z");
    assert_eq!(opened["EndTime"], "");
    assert_eq!(opened["AppDisplayName"], "Notepad");
    assert_eq!(opened["DisplayText"], "win10.txt");
    assert_eq!(opened["Description"], r"C:\temp\win10.txt");
    assert_eq!(
        opened["ContentURI"],
        "file:///C:/temp/win10.txt?VolumeId={A78E0A99-2928-4625-90CF-E0B88E88439B}&ObjectId={9813F156-9C85-11EC-879C-EC63D7728336}"
    );
    assert_eq!(
        opened["AppActivityID"],
        r"ECB32AF3-1440-4086-94E3-5311F97F89C4\C:\temp\win10.txt"
    );
    // A copy, with the activity it was made in
    let copy = record(&rows, "{423A97B3-2BE0-E1BC-E192-80D2FC1ED15A}");
    assert_eq!(copy["ActivityTypeName"], "CopyPaste");
    assert_eq!(copy["Group"], "Copy");
    assert_eq!(copy["StartTime"], copy["EndTime"]);
    assert_eq!(
        copy["ParentActivityID"],
        "{BD17DB27-AF8A-2C2B-9799-8848A4DBBF2A}"
    );
    assert!(rows.iter().any(|r| r["ID"] == copy["ParentActivityID"]));
    // Windows 11 keeps everything in the -wal file: a UWP Notepad opening
    let windows11 = record(&rows, "{75BDE0A9-ACA0-3C4F-0C4F-10344363597E}");
    assert_eq!(
        windows11["App"],
        "Microsoft.WindowsNotepad_8wekyb3d8bbwe!App"
    );
    assert_eq!(windows11["AppPath"], "");
    assert_eq!(windows11["Description"], r"C:\temp.txt");
    // An in-use activity without a duration in its payload keeps none
    let no_duration = record(&rows, "{3AD5B8BD-CCD3-378D-C5C8-F61287AE1339}");
    assert_eq!(no_duration["ActiveDurationSeconds"], "");
    assert_eq!(no_duration["PayloadType"], "UserEngaged");
    // Settings activities: base64 payloads stay as stored, nothing decoded from them
    let settings: Vec<_> = rows
        .iter()
        .filter(|r| r["ActivityTypeName"] == "Settings")
        .collect();
    assert_eq!(settings.len(), 7);
    assert!(settings.iter().all(|r| r["Payload"].starts_with("Q0IB")
        && r["DisplayText"].is_empty()
        && r["AppPlatform"] == "data_boundary"
        && r["Tag"].starts_with("windows.data.")));
    // The most activities in use: Explorer, 2,476 seconds
    let explorer = record(&rows, "{679C5C63-BE98-DF76-65EC-357B4413ED4E}");
    assert_eq!(explorer["ActiveDurationSeconds"], "2476");
    assert_eq!(explorer["App"], "Microsoft.Windows.Explorer");
    assert_eq!(explorer["EndTime"], "2022-03-10T21:40:23Z");
}

#[test]
fn csv_json_and_jsonl_hold_the_same_records_and_leave_the_sources_unchanged() {
    let temp = tempfile::tempdir().unwrap();
    let databases = museum(temp.path());
    let before = museum_hashes(&databases);
    assert_eq!(
        before,
        MUSEUM_HASHES
            .iter()
            .map(|(_, h)| h.to_string())
            .collect::<Vec<_>>()
    );
    let csv = temp.path().join("records.csv");
    let json = temp.path().join("records.json");
    let jsonl_path = temp.path().join("records.jsonl");
    for (path, kind) in [(&csv, "csv"), (&json, "json"), (&jsonl_path, "jsonl")] {
        let r = run(&[
            "parse-sqlite",
            "activities-cache",
            "-d",
            arg(temp.path()),
            "-o",
            arg(path),
            "-t",
            kind,
        ]);
        assert_eq!(r.code, 0, "{kind}: {}", r.all());
        assert!(r.all().contains("Activities: 84"), "{kind}: {}", r.all());
    }
    let (header, rows) = csv_rows(&csv);
    let lines = jsonl(&std::fs::read_to_string(&jsonl_path).unwrap());
    let pretty: Vec<Value> =
        serde_json::Deserializer::from_str(&std::fs::read_to_string(&json).unwrap())
            .into_iter::<Value>()
            .map(Result::unwrap)
            .collect();
    assert_eq!(lines.len(), rows.len());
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
                ("PackageIDs", Value::Array(packages)) => packages
                    .iter()
                    .map(|p| {
                        let platform = p["Platform"].as_str().unwrap();
                        match p["PackageName"].as_str().unwrap() {
                            "" => platform.to_string(),
                            name => format!("{platform}: {name}"),
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" | "),
                (_, other) => other.to_string(),
            };
            assert_eq!(cell, &text, "{key} of {}", csv_row["ID"]);
        }
        // Typed values: numbers stay numbers
        assert!(object["ActivityType"].is_i64());
        assert!(object["ETag"].is_i64());
        if let Some(packages) = object["PackageIDs"].as_array() {
            assert!(packages.iter().all(|p| p["ExpirationTime"].is_string()));
        }
    }
    assert_eq!(museum_hashes(&databases), before);
    // JSON on stdout holds nothing but the records
    let r = run(&[
        "parse-sqlite",
        "activities-cache",
        "-f",
        arg(&databases[0]),
        "-t",
        "jsonl",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    let records = jsonl(&r.stdout);
    assert_eq!(records.len(), 40);
    // A file given alone is shown by its name; its user still comes from where it is
    assert!(
        records
            .iter()
            .all(|r| r["SourceFile"] == "ActivitiesCache.db"
                && r["User"] == "apt"
                && r["AccountFolder"] == "L.apt")
    );
}

#[test]
fn missing_and_damaged_wal_files_are_reported_and_the_file_is_still_read() {
    let temp = tempfile::tempdir().unwrap();
    // Windows 11 keeps every table in the -wal file: without it the database reads empty
    let windows11 = unpack("museum/Win11-RathbunVM", &temp.path().join("w11"));
    std::fs::remove_file(windows11.with_file_name("ActivitiesCache.db-wal")).unwrap();
    let r = run(&["parse-sqlite", "activities-cache", "-f", arg(&windows11)]);
    assert_eq!(r.code, 1, "{}", r.all());
    assert!(
        r.all().contains(
            "Not read as a Windows Timeline database: ActivitiesCache.db: no Activity or ActivityOperation table (the database reads empty; its -wal file, which may hold every table, is missing)"
        ),
        "{}",
        r.all()
    );
    assert!(
        r.all().contains("(its -shm file is present)"),
        "{}",
        r.all()
    );
    // Windows 10: the file alone holds one of the 14 activities
    let windows10 = unpack("museum/Win10-RathbunVM", &temp.path().join("w10"));
    let wal = windows10.with_file_name("ActivitiesCache.db-wal");
    let log = std::fs::read(&wal).unwrap();
    std::fs::remove_file(&wal).unwrap();
    let out = temp.path().join("nowal.csv");
    let r = run(&[
        "parse-sqlite",
        "activities-cache",
        "-f",
        arg(&windows10),
        "-o",
        arg(&out),
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(
        r.all().contains(
            "ActivitiesCache.db: no -wal file beside it: the database is in WAL mode, so changes not yet copied into the file are missing unless its -wal file is collected too"
        ),
        "{}",
        r.all()
    );
    assert_eq!(csv_rows(&out).1.len(), 1);
    // A -wal file whose header is damaged is ignored, as SQLite ignores it
    let mut damaged = log.clone();
    damaged[..4].copy_from_slice(b"JUNK");
    std::fs::write(&wal, &damaged).unwrap();
    let r = run(&[
        "parse-sqlite",
        "activities-cache",
        "-f",
        arg(&windows10),
        "-o",
        arg(&out),
        "-C",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(
        r.all()
            .contains("ActivitiesCache.db: WAL ignored: magic number"),
        "{}",
        r.all()
    );
    assert!(r.all().contains("Databases read: 1\n"), "{}", r.all());
    assert_eq!(csv_rows(&out).1.len(), 1);
    // A -wal file cut in the middle of a frame: the frames before the cut still apply
    std::fs::write(&wal, &log[..log.len() - 100]).unwrap();
    let r = run(&[
        "parse-sqlite",
        "activities-cache",
        "-f",
        arg(&windows10),
        "-o",
        arg(&out),
        "-C",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(
        r.all().contains("bytes after the last whole frame"),
        "{}",
        r.all()
    );
    assert!(!csv_rows(&out).1.is_empty());
    // A -wal file whose frames were overwritten after the 50th: the committed frames before
    // still apply, the rest are reported
    let mut overwritten = log.clone();
    let frame = 24 + 4096;
    for byte in &mut overwritten[32 + 50 * frame..] {
        *byte ^= 0x5A;
    }
    std::fs::write(&wal, &overwritten).unwrap();
    let r = run(&[
        "parse-sqlite",
        "activities-cache",
        "-f",
        arg(&windows10),
        "-o",
        arg(&out),
        "-C",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(
        r.all()
            .contains("-wal file: 144 of its 194 frames follow the first frame whose checksum"),
        "{}",
        r.all()
    );
}

#[test]
fn synthetic_windows_10_database_decodes_operations_clipboard_and_deleted_rows() {
    let temp = tempfile::tempdir().unwrap();
    let db = unpack(
        "synthetic/windows10",
        &temp.path().join("C").join(account_dir("alice")),
    );
    let out = temp.path().join("records.jsonl");
    let r = run(&[
        "parse-sqlite",
        "activities-cache",
        "-d",
        arg(temp.path()),
        "-o",
        arg(&out),
        "-t",
        "jsonl",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    for line in [
        "Databases read: 1 (1 with a -wal file applied)",
        "Activities: 5",
        "Pending operations (ActivityOperation): 2",
        "Deleted rows recovered (activities / operations): 1 / 1",
        "Activity types: AppInUse 2, Clipboard 1, CopyPaste 1, Open 4, type 99 1",
        "Created in the cloud (CreatedInCloud set): 1",
        "Device IDs (PlatformDeviceId): 2",
        "Records with problems: 1",
    ] {
        assert!(r.all().contains(line), "{line}\n{}", r.all());
    }
    let records = jsonl(&std::fs::read_to_string(&out).unwrap());
    assert_eq!(records.len(), 9);
    let find = |kind: &str, status: &str, id: &str| {
        records
            .iter()
            .find(|r| r["RecordType"] == kind && r["Status"] == status && r["ID"] == id)
            .unwrap_or_else(|| panic!("no {status} {kind} {id}"))
    };
    let word = find("Activity", "Live", "{11111111-2222-3333-4444-555555555555}");
    assert_eq!(word["User"], "alice");
    assert_eq!(word["UserSource"], "ProfilePath");
    assert_eq!(word["StartTime"], "2026-01-01T10:00:00Z");
    assert_eq!(word["ExpirationTime"], "2026-01-31T10:00:00Z");
    assert_eq!(
        word["AppPath"],
        r"%ProgramFiles(x86)%\Microsoft Office\root\Office16\WINWORD.EXE"
    );
    assert_eq!(word["Description"], r"C:\Users\alice\Documents\report.docx");
    assert!(
        word["ContentURI"]
            .as_str()
            .unwrap()
            .starts_with("file:///C:/Users/alice/Documents/report.docx?")
    );
    assert_eq!(word["PackageIDs"].as_array().unwrap().len(), 3);
    let in_use = find("Activity", "Live", "{22222222-3333-4444-5555-666666666666}");
    assert_eq!(in_use["ActiveDurationSeconds"], 42);
    assert_eq!(in_use["EndTime"], "2026-01-01T10:02:05Z");
    assert_eq!(in_use["UserTimezone"], "Asia/Tokyo");
    assert_eq!(
        in_use["ParentActivityID"],
        "{11111111-2222-3333-4444-555555555555}"
    );
    // A column without interpretation keeps its name and value
    assert_eq!(in_use["OtherColumns"]["DdsDeviceId"], "ZGRzLWRldmljZQ==");
    // Clipboard text synchronized from another device of the account
    let clip = find("Activity", "Live", "{33333333-4444-5555-6666-777777777777}");
    assert_eq!(clip["ActivityTypeName"], "Clipboard");
    assert_eq!(clip["ClipboardText"], "synthetic clipboard text \u{3042}");
    assert_eq!(clip["CreatedInCloud"], "2026-01-01T10:01:01Z");
    assert_eq!(clip["PlatformDeviceID"], "c3ludGhldGljLWRldmljZS0y");
    assert_eq!(clip["OriginalLastModifiedOnClient"], "2026-01-01T10:00:59Z");
    assert_eq!(clip["IsLocalOnly"], 0);
    let copy = find("Activity", "Live", "{44444444-5555-6666-7777-888888888888}");
    assert_eq!(copy["Group"], "Copy");
    assert_eq!(copy["IsLocalOnly"], 1);
    // An unknown type keeps its number; a broken payload and an impossible time are reported
    // and nothing is invented
    let odd = find("Activity", "Live", "{55555555-6666-7777-8888-999999999999}");
    assert_eq!(odd["ActivityType"], 99);
    assert_eq!(odd["ActivityTypeName"], Value::Null);
    assert_eq!(odd["ActivityStatusName"], "Deleted");
    assert_eq!(odd["ExpirationTime"], Value::Null);
    assert_eq!(odd["Payload"], "{broken");
    assert_eq!(odd["OtherColumns"]["FutureColumn"], "kept as stored");
    assert_eq!(odd["AppPath"], r"C:\Tools\tool.exe");
    let problems = odd["Problems"].as_str().unwrap();
    assert!(problems.contains("Payload: not valid JSON"), "{problems}");
    assert!(
        problems.contains("ExpirationTime: -5 is not a time in Unix seconds"),
        "{problems}"
    );
    // Pending operations: an upload of the Word activity and a deletion of the deleted one
    let upload = find(
        "ActivityOperation",
        "Live",
        "{11111111-2222-3333-4444-555555555555}",
    );
    assert_eq!(upload["OperationType"], 1);
    assert_eq!(upload["OperationTypeName"], "Active");
    assert_eq!(upload["OperationOrder"], 1);
    assert_eq!(upload["CreatedTime"], "2026-01-01T10:00:01Z");
    assert_eq!(upload["OperationExpirationTime"], "2026-01-02T10:00:00Z");
    assert_eq!(upload["OtherColumns"]["CorrelationVector"], "c3ludGg.1");
    // A time whose meaning is not established stays a number among the other columns
    assert_eq!(upload["OtherColumns"]["ThrottleReleaseTime"], 1_767_261_900);
    let deletion = find(
        "ActivityOperation",
        "Live",
        "{66666666-7777-8888-9999-AAAAAAAAAAAA}",
    );
    assert_eq!(deletion["OperationTypeName"], "Deleted");
    assert_eq!(deletion["ETag"], 7);
    // The deleted activity, from the database file's copy of the page the -wal file replaced,
    // with its recovered package rows
    let gone = find(
        "Activity",
        "Deleted",
        "{66666666-7777-8888-9999-AAAAAAAAAAAA}",
    );
    assert_eq!(gone["DisplayText"], "secret.txt");
    assert_eq!(gone["Description"], r"C:\Users\alice\Desktop\secret.txt");
    assert_eq!(gone["StartTime"], "2026-01-01T10:01:30Z");
    assert_eq!(gone["Confidence"], "Low");
    assert!(
        gone["RecoveredFrom"]
            .as_str()
            .unwrap()
            .contains("replaced by the WAL"),
        "{}",
        gone["RecoveredFrom"]
    );
    assert_eq!(gone["LostColumns"], Value::Null);
    let packages = gone["PackageIDs"].as_array().unwrap();
    assert!(
        packages
            .iter()
            .any(|p| p["PackageName"] == r"{1ac14e77-02e7-4e5d-b744-2eb1ae5198b7}\notepad.exe")
    );
    // The uploaded (deleted) operation, from a superseded frame of the -wal file
    let uploaded = find(
        "ActivityOperation",
        "Deleted",
        "{22222222-3333-4444-5555-666666666666}",
    );
    assert_eq!(uploaded["OperationTypeName"], "Updated");
    assert_eq!(uploaded["ETag"], 8);
    assert_eq!(uploaded["OperationOrder"], 3);
    assert!(
        uploaded["RecoveredFrom"]
            .as_str()
            .unwrap()
            .contains("superseded WAL frame"),
        "{}",
        uploaded["RecoveredFrom"]
    );
    // Without its -wal file: the deleted activity is live again and nothing is pending
    std::fs::remove_file(db.with_file_name("ActivitiesCache.db-wal")).unwrap();
    let r = run(&[
        "parse-sqlite",
        "activities-cache",
        "-f",
        arg(&db),
        "-t",
        "jsonl",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    let records = jsonl(&r.stdout);
    assert_eq!(records.len(), 6);
    assert!(
        records
            .iter()
            .all(|r| r["Status"] == "Live" && r["RecordType"] == "Activity")
    );
    assert!(r.stderr.contains("no -wal file beside it"), "{}", r.stderr);
}

#[test]
fn older_damaged_and_foreign_databases_are_reported_without_losing_the_rest() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("evidence");
    // Windows 10 1803: fewer columns, an Attachments column in ActivityOperation
    unpack("synthetic/windows10-1803", &root.join(account_dir("old")));
    // An Activity table without StartTime and no other table
    unpack("synthetic/activity-only", &root.join(account_dir("only")));
    // Another program's SQLite database and a file that is not SQLite, under the same name
    unpack("synthetic/not-timeline", &root.join(account_dir("other")));
    let junk = root.join(account_dir("junk"));
    std::fs::create_dir_all(&junk).unwrap();
    std::fs::write(junk.join("ActivitiesCache.db"), b"not a database at all").unwrap();
    // A database cut after its first page: the schema survives, the rows do not
    let cut = root.join(account_dir("cut"));
    let full = unpack("synthetic/windows10", &cut);
    std::fs::remove_file(cut.join("ActivitiesCache.db-wal")).unwrap();
    let data = std::fs::read(&full).unwrap();
    std::fs::write(&full, &data[..4096]).unwrap();
    // An account folder of an Entra ID account, outside a profile folder
    let entra = root.join("collected/ConnectedDevicesPlatform/AAD.0f1e2d3c");
    unpack("synthetic/windows10-1803", &entra);
    let out = temp.path().join("records.jsonl");
    let r = run(&[
        "parse-sqlite",
        "activities-cache",
        "-d",
        arg(&root),
        "-o",
        arg(&out),
        "-t",
        "jsonl",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    for line in [
        "Databases read: 4",
        "Not Windows Timeline databases: 2",
        "Users/only/AppData/Local/ConnectedDevicesPlatform/L.only/ActivitiesCache.db: Activity has no StartTime column",
        "Users/only/AppData/Local/ConnectedDevicesPlatform/L.only/ActivitiesCache.db: no ActivityOperation table",
        "Users/only/AppData/Local/ConnectedDevicesPlatform/L.only/ActivitiesCache.db: no Activity_PackageId table: PackageIDs are empty",
        "Not read as a Windows Timeline database: Users/other/AppData/Local/ConnectedDevicesPlatform/L.other/ActivitiesCache.db: no Activity or ActivityOperation table",
        "Not read as a Windows Timeline database: Users/junk/AppData/Local/ConnectedDevicesPlatform/L.junk/ActivitiesCache.db: 21 bytes, too short for a database header",
        "Users/cut/AppData/Local/ConnectedDevicesPlatform/L.cut/ActivitiesCache.db: the header counts",
    ] {
        assert!(r.all().contains(line), "{line}\n{}", r.all());
    }
    let records = jsonl(&std::fs::read_to_string(&out).unwrap());
    let old: Vec<_> = records.iter().filter(|r| r["User"] == "old").collect();
    assert_eq!(old.len(), 2);
    let operation = old
        .iter()
        .find(|r| r["RecordType"] == "ActivityOperation")
        .unwrap();
    assert_eq!(operation["OtherColumns"]["Attachments"], "[]");
    assert_eq!(
        operation["App"],
        "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"
    );
    assert_eq!(operation["CreatedTime"], "2025-12-31T10:00:01Z");
    // Columns the older schema does not have are empty, not an error
    assert!(old.iter().all(|r| r["UserActionState"].is_null()
        && r["LocalExpirationTime"].is_null()
        && r["Problems"].is_null()));
    let only: Vec<_> = records.iter().filter(|r| r["User"] == "only").collect();
    assert_eq!(only.len(), 1);
    assert_eq!(only[0]["StartTime"], Value::Null);
    assert_eq!(only[0]["LastModifiedTime"], "2026-01-01T10:03:20Z");
    assert_eq!(only[0]["ActiveDurationSeconds"], 7);
    // The Entra ID account: its folder is named, no user is guessed
    let entra_records: Vec<_> = records
        .iter()
        .filter(|r| r["AccountFolder"] == "AAD.0f1e2d3c")
        .collect();
    assert_eq!(entra_records.len(), 2);
    assert!(
        entra_records
            .iter()
            .all(|r| r["User"].is_null() && r["UserSource"].is_null())
    );
    // A file given alone in a folder with an L.<name> account name: the user is the account's
    let local = temp.path().join("loose/L.bob");
    let db = unpack("synthetic/windows10-1803", &local);
    let r = run(&[
        "parse-sqlite",
        "activities-cache",
        "-f",
        arg(&db),
        "-t",
        "jsonl",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    // L.bob is not inside ConnectedDevicesPlatform here: not an account folder, no user
    assert!(
        jsonl(&r.stdout)
            .iter()
            .all(|r| r["User"].is_null() && r["AccountFolder"].is_null())
    );
    let local = temp.path().join("flat/ConnectedDevicesPlatform/L.bob");
    let db = unpack("synthetic/windows10-1803", &local);
    let r = run(&[
        "parse-sqlite",
        "activities-cache",
        "-f",
        arg(&db),
        "-t",
        "jsonl",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(jsonl(&r.stdout).iter().all(|r| r["User"] == "bob"
        && r["UserSource"] == "AccountFolder"
        && r["AccountFolder"] == "L.bob"));
    // Only a foreign database: nothing is read
    let r = run(&[
        "parse-sqlite",
        "activities-cache",
        "-f",
        arg(&root.join(account_dir("other")).join("ActivitiesCache.db")),
    ]);
    assert_eq!(r.code, 1, "{}", r.all());
}

#[test]
fn input_and_output_errors() {
    let temp = tempfile::tempdir().unwrap();
    let db = unpack("museum/Win10-APTSimulatorVM", temp.path());
    let r = run(&[
        "parse-sqlite",
        "activities-cache",
        "-f",
        arg(&temp.path().join("absent.db")),
    ]);
    assert_eq!(r.code, 1);
    assert!(r.all().contains("The file does not exist"), "{}", r.all());
    let r = run(&[
        "parse-sqlite",
        "activities-cache",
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
    let r = run(&["parse-sqlite", "activities-cache", "-d", arg(&empty)]);
    assert_eq!(r.code, 1);
    assert!(
        r.all()
            .contains("No Windows Timeline databases (ActivitiesCache.db) were found in"),
        "{}",
        r.all()
    );
    // Without -o the summary alone says how to save
    let r = run(&["parse-sqlite", "activities-cache", "-f", arg(&db)]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(
        r.all().contains("To save every record, add -o <FILE>"),
        "{}",
        r.all()
    );
    // No overwrite without -C, never over an input or its -wal file
    let out = temp.path().join("records.csv");
    std::fs::write(&out, "keep").unwrap();
    let r = run(&[
        "parse-sqlite",
        "activities-cache",
        "-f",
        arg(&db),
        "-o",
        arg(&out),
    ]);
    assert_eq!(r.code, 1, "{}", r.all());
    assert_eq!(std::fs::read_to_string(&out).unwrap(), "keep");
    for target in [db.clone(), db.with_file_name("ActivitiesCache.db-wal")] {
        let r = run(&[
            "parse-sqlite",
            "activities-cache",
            "-f",
            arg(&db),
            "-o",
            arg(&target),
            "-C",
        ]);
        assert_eq!(r.code, 1, "{}", r.all());
    }
    assert_eq!(sha256(&db), MUSEUM_HASHES[0].1);
    assert_eq!(
        sha256(&db.with_file_name("ActivitiesCache.db-wal")),
        MUSEUM_HASHES[1].1
    );
    let r = run(&["parse-sqlite", "activities-cache", "-f", arg(&db), "-C"]);
    assert_eq!(r.code, 2, "{}", r.all());
    assert!(r.all().contains("--output"), "{}", r.all());
}

#[test]
fn help_names_the_command_and_its_options() {
    let r = run(&["parse-sqlite", "--help"]);
    assert!(r.all().contains("activities-cache"), "{}", r.stdout);
    let r = run(&["parse-sqlite", "activities-cache", "--help"]);
    assert_eq!(r.code, 0);
    for text in [
        "juntei parse-sqlite activities-cache <INPUT> [OPTIONS]",
        "-d, --directory <DIR>",
        "-f, --file <FILE>",
        "-o, --output <FILE>",
        "-t, --output-type <TYPE>",
        "-C, --clobber",
        "ActivitiesCache.db",
    ] {
        assert!(r.all().contains(text), "{text}\n{}", r.stdout);
    }
}

#[test]
fn auto_parse_saves_the_timeline_under_process_execution_and_the_timelines() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("evidence");
    let host = root.join("HOST1");
    unpack(
        "museum/Win10-RathbunVM",
        &host.join("C").join(account_dir("rathbun")),
    );
    std::fs::create_dir_all(host.join("C/Windows/System32")).unwrap();
    // A second host without a Timeline database: the task is skipped there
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
        .filter(|task| task["Artifact"] == "activities-cache" && task["Purpose"] == "artifact")
        .collect();
    assert_eq!(tasks.len(), 2, "{tasks:?}");
    for task in &tasks {
        assert_eq!(task["Category"], "ProcessExecution");
        let command: Vec<&str> = task["Command"]
            .as_array()
            .unwrap()
            .iter()
            .map(|arg| arg.as_str().unwrap())
            .collect();
        assert_eq!(command[1..4], ["parse-sqlite", "activities-cache", "-d"]);
        let host = task["Comp"].as_str().unwrap();
        assert_eq!(Path::new(command[4]), Path::new(".").join(host).join("C"));
        if host == "HOST2" {
            assert_eq!(task["Status"], "skipped", "{task}");
        } else {
            assert_eq!(task["Status"], "succeeded", "{task}");
            assert!(
                task["Output"]
                    .as_str()
                    .unwrap()
                    .replace('\\', "/")
                    .ends_with("HOST1/ProcessExecution/ActivitiesCache.csv"),
                "{}",
                task["Output"]
            );
        }
    }
    let csv = output.join("HOST1/ProcessExecution/ActivitiesCache.csv");
    let (_, rows) = csv_rows(&csv);
    assert_eq!(rows.len(), 14);
    let in_use = record(&rows, "{D2E5B1A6-BD71-5233-281A-79B6A9FA6CB1}");
    // Provenance relative to the parser's input directory (the host's volume), never absolute
    assert_eq!(
        in_use["SourceFile"],
        "Users/rathbun/AppData/Local/ConnectedDevicesPlatform/L.rathbun/ActivitiesCache.db"
    );
    // -Z converts every time column, the ones not named ...Time too
    assert_eq!(in_use["StartTime"], "2022-03-05T22:19:59+09:00");
    assert_eq!(in_use["LastModifiedOnClient"], "2022-03-05T22:23:32+09:00");
    assert!(
        !std::fs::read_to_string(&csv).unwrap().contains(arg(&root)),
        "an absolute path leaked"
    );
    // The combined timeline carries the records with the host and artifact
    let all = jsonl(&std::fs::read_to_string(&combined).unwrap());
    let records: Vec<_> = all
        .iter()
        .filter(|r| r["Artifact"] == "activities-cache")
        .collect();
    assert_eq!(records.len(), 14);
    assert!(records.iter().all(|r| r["Comp"] == "HOST1"));
    assert!(records.iter().any(|r| r["PackageIDs"].is_array()));
    // super-timeline from the CSV output: one event per stored time
    let timeline = temp.path().join("timeline.jsonl");
    let r = run(&[
        "super-timeline",
        "--no-compression",
        "-d",
        arg(&output),
        "--artifact",
        "activities-cache",
        "-o",
        arg(&timeline),
        "-t",
        "jsonl",
        "-K",
        "-q",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    let events = jsonl(&std::fs::read_to_string(&timeline).unwrap());
    let mut types: BTreeMap<&str, usize> = BTreeMap::new();
    for event in &events {
        assert_eq!(event["Artifact"], "activities-cache");
        assert_eq!(event["Comp"], "HOST1");
        assert_eq!(event["User"], "rathbun");
        *types
            .entry(event["TimestampType"].as_str().unwrap())
            .or_default() += 1;
    }
    // 14 activities: 5 opened, 4 in use, 4 copies, 1 settings; ends only where set
    let expected = [
        ("Windows Timeline activity start (Open)", 5),
        ("Windows Timeline activity start (AppInUse)", 4),
        ("Windows Timeline activity end (AppInUse)", 4),
        ("Windows Timeline activity start (CopyPaste)", 4),
        ("Windows Timeline activity end (CopyPaste)", 4),
        ("Windows Timeline activity start (Settings)", 1),
        ("Windows Timeline activity last modified", 14),
        (
            "Windows Timeline activity last modified on the client device",
            14,
        ),
        (
            "Windows Timeline activity expiration (scheduled removal)",
            14,
        ),
    ];
    for (label, count) in expected {
        assert_eq!(
            types.get(label).copied().unwrap_or(0),
            count,
            "{label}\n{types:?}"
        );
    }
    assert_eq!(events.len(), 5 + 4 * 4 + 1 + 14 * 3, "{types:?}");
    let start = events
        .iter()
        .find(|e| {
            e["SourceField"] == "StartTime"
                && e["Details"]["ID"] == "{D2E5B1A6-BD71-5233-281A-79B6A9FA6CB1}"
        })
        .expect("the PowerShell activity's start");
    assert_eq!(start["Timestamp"], "2022-03-05T13:19:59.000000000Z");
    assert_eq!(start["Details"]["TimeRole"], "recorded_activity");
    assert_eq!(start["Details"]["ActiveDurationSeconds"], "203");
    assert_eq!(
        start["Path"],
        r"%windir%\system32\WindowsPowerShell\v1.0\powershell.exe"
    );
    let expiry = events
        .iter()
        .find(|e| {
            e["SourceField"] == "ExpirationTime"
                && e["Details"]["ID"] == "{D2E5B1A6-BD71-5233-281A-79B6A9FA6CB1}"
        })
        .unwrap();
    assert_eq!(expiry["Details"]["TimeRole"], "configuration_metadata");
    // The opened file's event names the file
    let opened = events
        .iter()
        .find(|e| {
            e["SourceField"] == "StartTime"
                && e["Details"]["ID"] == "{FA0995AA-2D89-5145-2345-1A30DF9A032F}"
        })
        .unwrap();
    assert!(
        opened["Path"]
            .as_str()
            .unwrap()
            .starts_with("file:///C:/temp/win10.txt"),
        "{}",
        opened["Path"]
    );
}

#[test]
fn speculative_wal_rows_are_leads_only_and_never_supply_package_evidence() {
    let temp = tempfile::tempdir().unwrap();
    let db = unpack("synthetic/rollback", &temp.path().join("source"));
    let wal = db.with_file_name("ActivitiesCache.db-wal");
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
                "activities-cache",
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
                let rows = jsonl(&std::fs::read_to_string(&input).unwrap());
                assert_eq!(rows.len(), 4);
                assert_eq!(rows.iter().filter(|r| r["Status"] == state).count(), 2);
                assert_eq!(rows.iter().filter(|r| r["Status"] == "Live").count(), 2);
                assert_eq!(
                    rows.iter().find(|r| r["ETag"] == 1).unwrap()["ClipboardText"],
                    "あいうえお"
                );
                assert!(rows.iter().all(|r| r["PackageIDs"].is_null()));
                assert!(
                    rows.iter()
                        .any(|r| r["DisplayText"] == "never-committed.txt" && r["Status"] == state)
                );
                assert!(
                    rows.iter()
                        .any(|r| r["RecordType"] == "ActivityOperation" && r["Status"] == state)
                );
            }
            let timeline = temp.path().join(format!("events-{state}-{format}.jsonl"));
            let r = run(&[
                "super-timeline",
                "--no-compression",
                "-f",
                arg(&input),
                "--input-artifact",
                "activities-cache",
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
            let events = jsonl(&std::fs::read_to_string(&timeline).unwrap());
            assert!(!events.is_empty());
            assert!(events.iter().all(|e| e["Details"]["Status"] == "Live"));
        }
        assert_eq!(sha256(&db), db_hash);
        assert_eq!(sha256(&wal), wal_hash);
    }
}

#[test]
fn pending_operations_and_deleted_rows_get_their_own_timeline_events() {
    let temp = tempfile::tempdir().unwrap();
    let db = unpack(
        "synthetic/windows10",
        &temp.path().join("C").join(account_dir("alice")),
    );
    let out = temp.path().join("records.jsonl");
    let r = run(&[
        "parse-sqlite",
        "activities-cache",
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
        "activities-cache",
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
    let events = jsonl(&std::fs::read_to_string(&timeline).unwrap());
    let labels: Vec<&str> = events
        .iter()
        .map(|e| e["TimestampType"].as_str().unwrap())
        .collect();
    for label in [
        "Windows Timeline pending operation: activity start (Open)",
        "Windows Timeline pending operation created",
        "Windows Timeline pending operation expiration (scheduled removal)",
        "Windows Timeline activity created in the cloud",
        "Windows Timeline activity originally last modified on the client device",
        "Windows Timeline activity start (type 99)",
    ] {
        assert!(labels.contains(&label), "{label}\n{labels:?}");
    }
    // The impossible expiration and the unset end times make no events
    let odd: Vec<_> = events
        .iter()
        .filter(|e| e["Details"]["ID"] == "{55555555-6666-7777-8888-999999999999}")
        .collect();
    assert!(
        odd.iter()
            .all(|e| e["SourceField"] != "ExpirationTime" && e["SourceField"] != "EndTime")
    );
    // The recovered activity's events say so
    let deleted: Vec<_> = events
        .iter()
        .filter(|e| e["Details"]["Status"] == "Deleted")
        .collect();
    assert!(!deleted.is_empty());
    assert!(
        deleted
            .iter()
            .all(|e| e["Details"]["RecoveredFrom"].is_string())
    );
}

#[test]
fn clobber_refuses_database_companions_and_their_aliases() {
    let temp = tempfile::tempdir().unwrap();
    let db = unpack("synthetic/windows10", temp.path());
    for base in ["ActivitiesCache.db"] {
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
                    "activities-cache",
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
