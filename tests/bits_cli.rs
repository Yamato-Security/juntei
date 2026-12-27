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

//! `parse-ese bits` and its `auto-parse` and `super-timeline` integration, on the queue databases
//! of `test_files/bits/` (its README tells how they were made and what Windows, BitsParser and an
//! independent reading reported for them; the values below are Windows' own).

use flate2::read::GzDecoder;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The sanitized SID of the account that made most of the jobs.
const USER_SID: &str = "S-1-5-21-1111111111-2222222222-33333333-1000";
const DOWNLOADER: &str = "C/ProgramData/Microsoft/Network/Downloader";

struct Run {
    code: i32,
    stdout: String,
    stderr: String,
}

impl Run {
    fn all(&self) -> String {
        format!("{}{}", self.stdout, self.stderr)
    }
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

fn bits(args: &[&str]) -> Run {
    let mut all = vec!["parse-ese", "bits"];
    all.extend(args);
    all.extend(["-K", "-q"]);
    run(&all)
}

/// `test_files/bits/<name>.gz`, decompressed to `directory`/`target`.
fn unpack(name: &str, directory: &Path, target: &str) -> PathBuf {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("test_files/bits")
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

/// The dirty database with its log and checkpoint in `directory`.
fn unpack_dirty(directory: &Path) -> PathBuf {
    for name in ["edb.log", "edb.chk"] {
        unpack(&format!("dirty/{name}"), directory, name);
    }
    unpack("dirty/qmgr.db", directory, "qmgr.db")
}

fn arg(path: &Path) -> &str {
    path.to_str().unwrap()
}

fn sha256(path: &Path) -> String {
    Sha256::digest(std::fs::read(path).unwrap())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn jsonl(text: &str) -> Vec<Value> {
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

/// The records of `-t jsonl` on stdout.
fn rows(path: &Path, extra: &[&str]) -> Vec<Value> {
    let mut args = vec!["-f", arg(path), "-t", "jsonl"];
    args.extend(extra);
    let r = bits(&args);
    assert_eq!(r.code, 0, "{}", r.all());
    jsonl(&r.stdout)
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

fn current(rows: &[Value]) -> Vec<&Value> {
    rows.iter().filter(|r| r["Record"] == "Current").collect()
}

/// The current row of a job's file (`index` from 1).
fn job<'a>(rows: &'a [Value], name: &str, index: u64) -> &'a Value {
    rows.iter()
        .find(|r| r["Record"] == "Current" && r["JobName"] == name && r["FileIndex"] == index)
        .unwrap_or_else(|| panic!("no current row for {name} file {index}"))
}

fn assert_fields(row: &Value, expected: &[(&str, Value)]) {
    for (key, value) in expected {
        assert_eq!(&row[*key], value, "{key} of {}", row["JobName"]);
    }
}

#[test]
fn windows_11_queue_matches_what_windows_reported() {
    let temp = tempfile::tempdir().unwrap();
    let db = unpack("win11/qmgr.db", temp.path(), "qmgr.db");
    let rows = rows(&db, &[]);
    assert_eq!(rows.len(), 58);
    let now = current(&rows);
    assert_eq!(now.len(), 19);
    let jobs: std::collections::BTreeSet<_> = now.iter().map(|r| r["JobID"].to_string()).collect();
    assert_eq!(jobs.len(), 16);
    assert!(rows.iter().all(|r| r["Problems"].is_null()));
    assert!(rows.iter().all(|r| r["SourceFile"] == "qmgr.db"));

    // A SYSTEM job with a notification command line, queued after transient errors.
    assert_fields(
        job(&rows, "bits-claude-notify-system", 1),
        &[
            ("JobID", "{095D942D-0B44-48C9-8ED6-23A659EAA417}".into()),
            ("CreationTime", "2026-12-26T13:56:27.059017200Z".into()),
            ("ModificationTime", "2026-12-26T14:14:40.255182800Z".into()),
            ("TransferCompletionTime", Value::Null),
            ("Description", "Job with a notification command line".into()),
            ("JobType", "Download".into()),
            ("State", "Queued".into()),
            ("Priority", "Foreground".into()),
            ("OwnerSID", "S-1-5-18".into()),
            ("User", "NT AUTHORITY\\SYSTEM".into()),
            ("OwnerIntegrity", "System".into()),
            ("OwnerElevated", true.into()),
            (
                "CreatorProgram",
                "C:\\Windows\\System32\\bitsadmin.exe".into(),
            ),
            (
                "NotifyCommandLine",
                "C:\\Windows\\System32\\cmd.exe /c echo bits-claude".into(),
            ),
            ("NotifyProgram", "C:\\Windows\\System32\\cmd.exe".into()),
            (
                "NotifyParameters",
                "C:\\Windows\\System32\\cmd.exe /c echo bits-claude".into(),
            ),
            ("NotifyFlags", "JobTransferred".into()),
            ("FileCount", 1.into()),
            ("FileID", "{9E76F431-589F-47DD-B36F-6286AB013F0F}".into()),
            ("RemoteName", "http://192.0.2.10/tools/agent.exe".into()),
            ("LocalName", "C:\\Temp\\bits-claude\\sys\\agent.exe".into()),
            ("TempName", "C:\\Temp\\bits-claude\\sys\\BITB983.tmp".into()),
            ("BytesTotal", Value::Null),
            ("BytesTransferred", 0.into()),
            (
                "VolumePath",
                "\\\\?\\Volume{11111111-2222-4333-8444-555555555555}\\".into(),
            ),
            ("HttpMethod", "GET".into()),
            ("ProxyUsage", "Preconfig".into()),
            ("CustomHeaders", false.into()),
            ("ACL-Flags", "None".into()),
            ("ErrorCode", "0x80072EE2".into()),
            ("ErrorContext", "RemoteFile".into()),
            ("TransientErrorCount", 3.into()),
            ("RetryDelay", 600.into()),
            ("NoProgressTimeout", 1_209_600.into()),
            ("MaxDownloadTime", 7_776_000.into()),
            ("TransferPolicy", "0x800000FF".into()),
            ("Record", "Current".into()),
        ],
    );
    // Three files through a proxy, with custom headers (stored encrypted) and byte ranges.
    for (index, name) in [(1, "one.txt"), (2, "two.txt"), (3, "three.bin")] {
        let row = job(&rows, "bits-claude-multi", index);
        assert_fields(
            row,
            &[
                ("FileCount", 3.into()),
                ("Priority", "Low".into()),
                ("OwnerSID", USER_SID.into()),
                ("User", Value::Null),
                ("OwnerIntegrity", "High".into()),
                (
                    "RemoteName",
                    format!("http://198.51.100.20/a/{name}").into(),
                ),
                ("ProxyUsage", "Override".into()),
                ("ProxyList", "203.0.113.5:8080".into()),
                ("ProxyBypassList", "<local>;*.example.org".into()),
                ("CustomHeaders", true.into()),
                ("NotifyFlags", "JobTransferred, JobError".into()),
                ("NotifyCommandLine", Value::Null),
                ("TransferPolicy", "0x80000021".into()),
            ],
        );
    }
    assert_eq!(
        job(&rows, "bits-claude-multi", 3)["Ranges"],
        serde_json::json!(["0:1024", "4096:eof"])
    );
    // Upload and upload-reply jobs: the local file's time and size, and the reply file.
    assert_fields(
        job(&rows, "bits-claude-upload", 1),
        &[
            ("JobType", "Upload".into()),
            ("HttpMethod", "BITS_POST".into()),
            ("LocalName", "C:\\Temp\\bits-claude\\up\\notes.txt".into()),
            ("BytesTotal", 26.into()),
            ("SourceFileTime", "2026-12-26T13:55:53.941491700Z".into()),
            ("ReplyFile", Value::Null),
        ],
    );
    assert_fields(
        job(&rows, "bits-claude-reply", 1),
        &[
            ("JobType", "UploadReply".into()),
            ("RemoteName", "http://203.0.113.30/upload/form.php".into()),
            ("ReplyFile", "C:\\Temp\\bits-claude\\up\\reply.xml".into()),
        ],
    );
    // A finished download: its completion time and the server files' times.
    for (index, size) in [(1, 65_536), (2, 21)] {
        assert_fields(
            job(&rows, "bits-claude-done", index),
            &[
                ("State", "Transferred".into()),
                (
                    "TransferCompletionTime",
                    "2026-12-26T13:56:23.802185400Z".into(),
                ),
                ("BytesTotal", size.into()),
                ("BytesTransferred", size.into()),
                ("SourceFileTime", "2026-12-26T13:55:53.941491700Z".into()),
                ("ACL-Flags", "Owner, Group".into()),
            ],
        );
    }
    assert_fields(
        job(&rows, "bits-claude-missing", 1),
        &[
            ("State", "Error".into()),
            ("ErrorCode", "0x80070002".into()),
            ("ErrorContext", "RemoteFile".into()),
            ("TransientErrorCount", 3.into()),
            ("RetryDelay", 5.into()),
            ("NoProgressTimeout", 5.into()),
            (
                "RemoteName",
                "\\\\localhost\\C$\\Temp\\bits-claude\\src\\missing.bin".into(),
            ),
        ],
    );
    assert_fields(
        job(&rows, "bits-claude-netsvc", 1),
        &[
            ("OwnerSID", "S-1-5-20".into()),
            ("User", "NT AUTHORITY\\NETWORK SERVICE".into()),
            ("OwnerIntegrity", "System".into()),
            ("OwnerElevated", false.into()),
        ],
    );
    assert_fields(
        job(&rows, "bits-claude-ユニコード", 1),
        &[
            ("Description", "Non-ASCII 説明".into()),
            ("RemoteName", "http://198.51.100.20/u/ファイル.txt".into()),
            (
                "LocalName",
                "C:\\Temp\\bits-claude\\dl\\ファイル.txt".into(),
            ),
        ],
    );
    // Made by bitsadmin and changed by PowerShell, and made by PowerShell.
    assert_fields(
        job(&rows, "bits-claude-access", 1),
        &[
            ("Description", "Changed by PowerShell: テスト ü".into()),
            (
                "CreatorProgram",
                "C:\\Windows\\System32\\bitsadmin.exe".into(),
            ),
        ],
    );
    assert_eq!(
        job(&rows, "bits-claude-powershell", 1)["CreatorProgram"],
        "C:\\Windows\\System32\\WindowsPowerShell\\v1.0\\powershell.exe"
    );

    // Earlier versions of the jobs, and Edge's old downloads, carved from the file. A carved job
    // lists its files' GUIDs; its files are never joined by GUID.
    let carved: Vec<&Value> = rows.iter().filter(|r| r["Record"] == "Carved").collect();
    assert_eq!(carved.len(), 39);
    assert!(
        carved
            .iter()
            .all(|r| r["Offset"].is_u64() && r["Page"].is_u64())
    );
    let carved_jobs: Vec<_> = carved.iter().filter(|r| !r["JobName"].is_null()).collect();
    assert_eq!(carved_jobs.len(), 18);
    assert!(
        carved_jobs
            .iter()
            .all(|r| r["LocalName"].is_null() && r["FileID"].is_string())
    );
    let missing: Vec<_> = carved_jobs
        .iter()
        .filter(|r| r["JobName"] == "bits-claude-missing")
        .map(|r| r["State"].as_str().unwrap())
        .collect();
    assert_eq!(missing, ["Queued", "Error", "Queued", "Queued"]);
    let edge: Vec<_> = carved
        .iter()
        .filter(|r| {
            r["RemoteName"].as_str().is_some_and(|url| {
                url.starts_with("http://msedge.b.tlu.dl.delivery.mp.microsoft.com/")
            })
        })
        .collect();
    assert_eq!(edge.len(), 21);
    assert!(edge.iter().all(|r| r["JobName"].is_null()));
}

#[test]
fn csv_json_and_jsonl_hold_the_same_records_and_leave_the_source_unchanged() {
    let temp = tempfile::tempdir().unwrap();
    let db = unpack("win11/qmgr.db", temp.path(), "qmgr.db");
    let before = sha256(&db);
    let lines = rows(&db, &[]);

    let csv = temp.path().join("jobs.csv");
    let r = bits(&["-f", arg(&db), "-o", arg(&csv)]);
    assert_eq!(r.code, 0, "{}", r.all());
    let (header, records) = csv_rows(&csv);
    assert_eq!(header.len(), 48);
    assert_eq!(
        header[..6],
        [
            "CreationTime",
            "ModificationTime",
            "TransferCompletionTime",
            "JobName",
            "Description",
            "JobID"
        ]
    );
    assert_eq!(records.len(), lines.len());
    for (record, line) in records.iter().zip(&lines) {
        for key in &header {
            let expected = match &line[key] {
                Value::Null => String::new(),
                Value::String(s) => s.clone(),
                Value::Array(items) => items
                    .iter()
                    .map(|item| item.as_str().unwrap().to_string())
                    .collect::<Vec<_>>()
                    .join("; "),
                other => other.to_string(),
            };
            assert_eq!(record[key], expected, "{key}");
        }
    }

    let json = temp.path().join("jobs.json");
    let r = bits(&["-f", arg(&db), "-o", arg(&json), "-t", "json"]);
    assert_eq!(r.code, 0, "{}", r.all());
    let text = std::fs::read_to_string(&json).unwrap();
    assert!(text.starts_with("{\n  \"CreationTime\""));
    let pretty: Vec<Value> = serde_json::Deserializer::from_str(&text)
        .into_iter::<Value>()
        .map(Result::unwrap)
        .collect();
    assert_eq!(pretty, lines);

    let saved = temp.path().join("jobs.jsonl");
    let r = bits(&["-f", arg(&db), "-o", arg(&saved), "-t", "jsonl"]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert_eq!(jsonl(&std::fs::read_to_string(&saved).unwrap()), lines);
    assert_eq!(sha256(&db), before);
}

#[test]
fn the_summary_counts_jobs_and_lists_notification_commands() {
    let temp = tempfile::tempdir().unwrap();
    let db = unpack("win11/qmgr.db", temp.path(), "qmgr.db");
    let r = run(&["parse-ese", "bits", "-f", arg(&db), "-K"]);
    assert_eq!(r.code, 0, "{}", r.all());
    for needle in [
        "BITS databases: 1",
        "Databases read: 1",
        "Jobs: 16 current, 15 carved",
        "Files: 19 current, 21 carved",
        "Records: 58",
        "Current job states: Suspended 12, Error 2, Queued 1, Transferred 1",
        &format!(
            "Current job owners: {USER_SID} 13, NT AUTHORITY\\SYSTEM 2, NT AUTHORITY\\NETWORK SERVICE 1"
        ),
        "Notification command lines",
        "{095D942D-0B44-48C9-8ED6-23A659EAA417} bits-claude-notify-system (Current): C:\\Windows\\System32\\cmd.exe /c echo bits-claude",
        "{D3F168E8-C454-4080-B84E-202689883802} bits-claude-suspended (Current): C:\\Windows\\System32\\cmd.exe",
        "To save every record, add -o <FILE>",
    ] {
        assert!(r.stdout.contains(needle), "{needle}\n{}", r.stdout);
    }
}

#[test]
fn dirty_queue_is_read_as_windows_recovered_it() {
    let temp = tempfile::tempdir().unwrap();
    let dirty = unpack_dirty(&temp.path().join("dirty"));
    let recovered = unpack("dirty/recovered/qmgr.db", temp.path(), "recovered/qmgr.db");
    let hashes: Vec<String> = ["qmgr.db", "edb.log", "edb.chk"]
        .iter()
        .map(|name| sha256(&temp.path().join("dirty").join(name)))
        .collect();

    let r = bits(&["-f", arg(&dirty), "-t", "jsonl"]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(
        r.stderr.contains(
            "recovered the dirty database in memory with its transaction logs (edb.chk, edb.log)"
        ) && r
            .stderr
            .contains("14 transactions committed, 1 left open and rolled back"),
        "{}",
        r.stderr
    );
    let replayed = jsonl(&r.stdout);
    let windows = rows(&recovered, &[]);
    // The rows, not where they sit: the pages differ between the two files.
    let strip = |rows: &[Value]| -> Vec<Value> {
        let mut out: Vec<Value> = current(rows)
            .into_iter()
            .map(|row| {
                let mut row = row.clone();
                let object = row.as_object_mut().unwrap();
                object.remove("Page");
                row
            })
            .collect();
        out.sort_by_key(|row| (row["JobID"].to_string(), row["FileIndex"].to_string()));
        out
    };
    assert_eq!(strip(&replayed), strip(&windows));
    let ids: std::collections::BTreeSet<_> = current(&replayed)
        .iter()
        .map(|row| row["JobID"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(ids.len(), 15);
    // The committed removal is gone; the removal left open was rolled back.
    assert!(!ids.contains("{F7882E99-46D4-4CCE-9056-9C8A0409EF9B}"));
    assert!(ids.contains("{9F423F78-5A9B-49A5-A7E0-6644496A2E73}"));
    assert_eq!(job(&replayed, "bits-claude-multi", 3)["FileCount"], 3);
    assert_eq!(current(&replayed).len(), 18);

    // The pages as they are: the jobs the logs added are missing, and the problems are told.
    let r = bits(&["-f", arg(&dirty), "--no-log-replay"]);
    assert_eq!(r.code, 0, "{}", r.all());
    let as_is = run(&[
        "parse-ese",
        "bits",
        "-f",
        arg(&dirty),
        "--no-log-replay",
        "-K",
    ]);
    for needle in [
        "transaction log replay disabled (--no-log-replay)",
        "Dirty shutdown (transaction logs not replayed): 1",
        "Jobs: 10 current",
        "Files: 13 current",
        "long value tree",
    ] {
        assert!(as_is.all().contains(needle), "{needle}\n{}", as_is.all());
    }
    let hashes_after: Vec<String> = ["qmgr.db", "edb.log", "edb.chk"]
        .iter()
        .map(|name| sha256(&temp.path().join("dirty").join(name)))
        .collect();
    assert_eq!(hashes, hashes_after);
}

#[test]
fn directory_search_finds_queues_and_names_the_files_it_does_not_read() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("C");
    let downloader = root.join("ProgramData/Microsoft/Network/Downloader");
    unpack("win11/qmgr.db", &downloader, "qmgr.db");
    std::fs::write(downloader.join("qmgr0.dat"), b"legacy queue").unwrap();
    let r = bits(&["-d", arg(&root), "-t", "jsonl"]);
    assert_eq!(r.code, 0, "{}", r.all());
    let rows = jsonl(&r.stdout);
    assert_eq!(rows.len(), 58);
    assert!(
        rows.iter()
            .all(|row| row["SourceFile"] == "ProgramData/Microsoft/Network/Downloader/qmgr.db")
    );
    assert!(
        r.stderr.contains(
            "Not read: ProgramData/Microsoft/Network/Downloader/qmgr0.dat: the BITS queue file of Windows Vista to Windows 8.1"
        ),
        "{}",
        r.stderr
    );

    // Even an unsupported queue remains evidence when the output is overwritten.
    let legacy = downloader.join("qmgr0.dat");
    let r = bits(&["-d", arg(&root), "-o", arg(&legacy), "-C"]);
    assert_eq!(r.code, 1, "{}", r.all());
    assert_eq!(std::fs::read(&legacy).unwrap(), b"legacy queue");
    // Only the legacy files: nothing is read.
    let old = temp.path().join("old");
    std::fs::create_dir_all(&old).unwrap();
    std::fs::write(old.join("qmgr1.dat"), b"legacy queue").unwrap();
    let r = bits(&["-d", arg(&old)]);
    assert_eq!(r.code, 1);
    assert!(r.all().contains("Not read: qmgr1.dat"), "{}", r.all());
    assert!(
        r.all().contains(&format!(
            "No BITS databases (qmgr.db) were found in {}",
            arg(&old)
        )),
        "{}",
        r.all()
    );
}

#[test]
fn malformed_and_other_files_are_reported_without_records() {
    let temp = tempfile::tempdir().unwrap();
    let empty = temp.path().join("empty/qmgr.db");
    std::fs::create_dir_all(empty.parent().unwrap()).unwrap();
    std::fs::write(&empty, b"").unwrap();
    let text = temp.path().join("text/qmgr.db");
    std::fs::create_dir_all(text.parent().unwrap()).unwrap();
    std::fs::write(&text, b"not a database at all").unwrap();
    let full = unpack("win11/qmgr.db", &temp.path().join("cut"), "full.db");
    let cut = temp.path().join("cut/qmgr.db");
    std::fs::write(&cut, &std::fs::read(&full).unwrap()[..3 * 16384]).unwrap();
    // An ESE database without BITS's tables.
    let other = unpack(
        "dirty/recovered/qmgr.db",
        &temp.path().join("other"),
        "x.db",
    );
    let mut bytes = std::fs::read(&other).unwrap();
    let at = bytes
        .windows(4)
        .position(|w| w == b"Jobs")
        .expect("the Jobs table name");
    bytes[at..at + 4].copy_from_slice(b"Jobz");
    let renamed = temp.path().join("other/qmgr.db");
    std::fs::write(&renamed, bytes).unwrap();

    for (path, message) in [
        (&empty, "the file is empty"),
        (&text, "not an ESE database"),
        (&cut, "qmgr.db"),
        (&renamed, "qmgr.db"),
    ] {
        let r = bits(&["-f", arg(path)]);
        assert_eq!(r.code, 1, "{}", r.all());
        assert!(r.all().contains(message), "{message}\n{}", r.all());
        assert!(!r.all().contains("panicked"), "{}", r.all());
    }
    let r = bits(&["-f", arg(&temp.path().join("missing.db"))]);
    assert_eq!(r.code, 1);
    assert!(r.all().contains("The file does not exist"), "{}", r.all());

    let report = temp.path().join("previous.csv");
    std::fs::write(&report, b"previous export").unwrap();
    let r = bits(&["-f", arg(&text), "-o", arg(&report), "-C"]);
    assert_eq!(r.code, 1);
    assert_eq!(std::fs::read(report).unwrap(), b"previous export");

    // Each file is reported and the search goes on; no records, so the exit status is 1.
    let r = bits(&["-d", arg(temp.path()), "-t", "jsonl"]);
    assert_eq!(r.code, 1, "{}", r.all());
    assert!(r.stdout.is_empty(), "{}", r.stdout);
    for name in ["cut", "empty", "other", "text"] {
        assert!(
            r.stderr
                .contains(&format!("Not read as a BITS database: {name}/qmgr.db")),
            "{name}\n{}",
            r.stderr
        );
    }
    let r = run(&["parse-ese", "bits", "-d", arg(temp.path()), "-K"]);
    assert!(r.all().contains("Not BITS databases: 4"), "{}", r.all());
}

#[test]
fn output_errors_and_help() {
    let temp = tempfile::tempdir().unwrap();
    let db = unpack("win11/qmgr.db", temp.path(), "qmgr.db");
    let out = temp.path().join("jobs.csv");
    std::fs::write(&out, b"keep").unwrap();
    let r = bits(&["-f", arg(&db), "-o", arg(&out)]);
    assert_eq!(r.code, 1);
    assert_eq!(std::fs::read(&out).unwrap(), b"keep");
    let r = bits(&["-f", arg(&db), "-o", arg(&out), "-C"]);
    assert_eq!(r.code, 0, "{}", r.all());
    // The input is never overwritten, nor its logs.
    let r = bits(&["-f", arg(&db), "-o", arg(&db), "-C"]);
    assert_eq!(r.code, 1);
    let dirty = unpack_dirty(&temp.path().join("dirty"));
    let log = dirty.with_file_name("edb.log");
    let r = bits(&["-f", arg(&dirty), "-o", arg(&log), "-C"]);
    assert_eq!(r.code, 1, "{}", r.all());

    let help = run(&["parse-ese", "bits", "--help"]);
    assert_eq!(help.code, 0);
    for needle in [
        "juntei parse-ese bits <INPUT> [OPTIONS]",
        "--no-log-replay",
        "--output-type",
        "qmgr.db",
    ] {
        assert!(help.stdout.contains(needle), "{needle}\n{}", help.stdout);
    }
}

#[test]
fn auto_parse_saves_the_jobs_under_network_activity_and_the_timeline() {
    let temp = tempfile::tempdir().unwrap();
    let evidence = temp.path().join("evidence");
    unpack_dirty(&evidence.join("HOST1").join(DOWNLOADER));
    std::fs::create_dir_all(evidence.join("HOST1/C/Windows/System32")).unwrap();
    std::fs::create_dir_all(evidence.join("HOST2/C/Windows/System32")).unwrap();
    let output = temp.path().join("out");
    let r = run(&[
        "auto-parse",
        "-d",
        arg(&evidence),
        "-o",
        arg(&output),
        "-t",
        "csv",
        "-T",
        "2",
        "-K",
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
        .filter(|task| task["Artifact"] == "bits" && task["Purpose"] == "artifact")
        .collect();
    assert_eq!(tasks.len(), 2, "{tasks:?}");
    for task in &tasks {
        assert_eq!(task["Category"], "NetworkActivity");
        assert_eq!(task["Command"][1], "parse-ese");
        assert_eq!(task["Command"][2], "bits");
        let status = if task["Comp"] == "HOST1" {
            "succeeded"
        } else {
            "skipped"
        };
        assert_eq!(task["Status"], status, "{task}");
    }
    let csv = output.join("HOST1/NetworkActivity/BitsJobs.csv");
    let (_, rows) = csv_rows(&csv);
    // The logs beside the database were replayed.
    let jobs: std::collections::BTreeSet<_> = rows
        .iter()
        .filter(|row| row["Record"] == "Current")
        .map(|row| row["JobID"].clone())
        .collect();
    assert_eq!(jobs.len(), 15);
    assert!(
        rows.iter()
            .all(|row| row["SourceFile"] == "ProgramData/Microsoft/Network/Downloader/qmgr.db")
    );
    assert!(!output.join("HOST2/NetworkActivity/BitsJobs.csv").exists());

    let timeline = temp.path().join("timeline.jsonl");
    let r = run(&[
        "super-timeline",
        "--no-compression",
        "-d",
        arg(&output),
        "--artifact",
        "bits",
        "-o",
        arg(&timeline),
        "-t",
        "jsonl",
        "-K",
        "-q",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    let events = jsonl(&std::fs::read_to_string(&timeline).unwrap());
    let bits: Vec<&Value> = events.iter().filter(|e| e["Artifact"] == "bits").collect();
    assert!(!bits.is_empty());
    let types: std::collections::BTreeSet<_> = bits
        .iter()
        .map(|e| e["TimestampType"].as_str().unwrap())
        .collect();
    for label in [
        "BITS job created",
        "BITS job last modified",
        "BITS job transfer completed",
    ] {
        assert!(
            types.iter().any(|t| t.contains(label)),
            "{label}: {types:?}"
        );
    }
    let notify = bits
        .iter()
        .find(|e| {
            e["Path"] == "http://192.0.2.10/tools/agent.exe"
                && e["TimestampType"]
                    .as_str()
                    .unwrap()
                    .contains("BITS job created")
        })
        .expect("the notification job's creation");
    assert_eq!(notify["Timestamp"], "2026-12-26T13:56:27.059017200Z");
    assert_eq!(notify["User"], "NT AUTHORITY\\SYSTEM");
    // Only the job's own times: never the server file's time.
    assert!(
        bits.iter().all(|e| e["SourceField"] != "SourceFileTime"),
        "{bits:?}"
    );
}
