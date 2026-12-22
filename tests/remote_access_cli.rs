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

//! `parse-file remote-access` and its `auto-parse` and `super-timeline` integration, checked
//! against what other tools read from the same public files (`test_files/remote_access/`):
//! DLEAPP's expected results for its AnyDesk lab files, plaso's for its TeamViewer files and
//! Synacktiv's article for the museum's excerpts, and against the other logs of the same sessions.

use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::process::Command;

const FIXTURES: &str = "test_files/remote_access";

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
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(args)
        .output()
        .expect("juntei runs");
    Run {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).to_string(),
        stderr: String::from_utf8_lossy(&out.stderr).to_string(),
    }
}

fn remote(args: &[&str]) -> Run {
    let mut all = vec!["parse-file", "remote-access"];
    all.extend(args);
    all.extend(["-K", "-q"]);
    run(&all)
}

/// The records of `-t jsonl` on stdout.
fn records(args: &[&str]) -> Vec<Value> {
    let mut all = args.to_vec();
    all.extend(["-t", "jsonl"]);
    let r = remote(&all);
    assert_eq!(r.code, 0, "{}", r.all());
    r.stdout
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

fn csv_rows(path: &Path) -> (Vec<String>, Vec<HashMap<String, String>>) {
    let mut reader = csv::Reader::from_path(path).unwrap();
    let header: Vec<String> = reader.headers().unwrap().iter().map(String::from).collect();
    let rows = reader
        .records()
        .map(|r| {
            header
                .iter()
                .cloned()
                .zip(r.unwrap().iter().map(String::from))
                .collect()
        })
        .collect();
    (header, rows)
}

fn text<'a>(row: &'a Value, field: &str) -> &'a str {
    row[field].as_str().unwrap_or_default()
}

/// Every file under `dir` with its SHA-256.
fn hashes(dir: &Path) -> BTreeMap<PathBuf, String> {
    let mut out = BTreeMap::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                pending.push(path);
            } else {
                let digest = Sha256::digest(std::fs::read(&path).unwrap());
                out.insert(path, digest.iter().map(|b| format!("{b:02x}")).collect());
            }
        }
    }
    out
}

fn fixture(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(FIXTURES)
        .join(path)
}

/// The record of `line` in the file whose `SourceFile` ends with `file`.
fn at<'a>(rows: &'a [Value], file: &str, line: u64) -> &'a Value {
    rows.iter()
        .find(|r| text(r, "SourceFile").ends_with(file) && r["Line"] == line)
        .unwrap_or_else(|| panic!("no record of {file} line {line}"))
}

#[test]
fn every_log_is_read_with_relative_sources_and_profile_users() {
    let rows = records(&["-d", FIXTURES]);
    let mut logs: BTreeMap<(String, String), usize> = BTreeMap::new();
    for row in &rows {
        *logs
            .entry((text(row, "Tool").into(), text(row, "Log").into()))
            .or_default() += 1;
        let source = text(row, "SourceFile");
        assert!(
            !source.starts_with('/') && !source.contains('\\'),
            "{source}"
        );
        assert!(!text(row, "Message").is_empty());
        assert_ne!(text(row, "EventType"), "Line", "{row}");
    }
    let count = |tool: &str, log: &str| logs.get(&(tool.into(), log.into())).copied().unwrap_or(0);
    assert_eq!(count("AnyDesk", "connection_trace"), 2 + 2 + 5);
    assert_eq!(count("AnyDesk", "file_transfer_trace"), 6 + 6);
    assert_eq!(count("TeamViewer", "Connections_incoming"), 1);
    assert_eq!(count("TeamViewer", "Connections"), 1);
    assert_eq!(count("Splashtop", "FTCLog"), 1);
    assert_eq!(count("RustDesk", "log"), 3);
    assert_eq!(count("Atera", "package log"), 10);
    assert_eq!(count("ScreenConnect", "user.config"), 3);
    assert_eq!(count("AnyDesk", "trace"), 83);
    assert_eq!(count("TeamViewer", "Logfile"), 9);
    assert_eq!(count("Splashtop", "SPLog"), 4);
    // The profile a log is in.
    let request = at(&rows, "labuser/AppData/Roaming/AnyDesk/ad.trace", 182);
    assert_eq!(request["ProfileUser"], "labuser");
    assert!(at(&rows, "ProgramData/AnyDesk/ad_svc.trace", 137)["ProfileUser"].is_null());
}

#[test]
fn anydesk_reads_as_dleapp_expects() {
    let rows = records(&["-d", &format!("{FIXTURES}/dleapp")]);
    let windows = "windows_c/ProgramData/AnyDesk/";
    // connection_trace.txt in UTF-16LE without a byte order mark, in UTC on Windows.
    let accepted = at(&rows, &format!("{windows}connection_trace.txt"), 1);
    assert_eq!(
        (
            text(accepted, "Time"),
            text(accepted, "TimeWritten"),
            text(accepted, "TimeZone"),
            text(accepted, "Direction"),
            text(accepted, "Authentication"),
            text(accepted, "RemoteID"),
        ),
        (
            "2026-10-31T03:25:00Z",
            "2026-10-31, 03:25",
            "UTC",
            "Incoming",
            "User",
            "1000000002"
        )
    );
    let rejected = at(&rows, &format!("{windows}connection_trace.txt"), 2);
    assert_eq!(text(rejected, "Authentication"), "REJECTED");
    // The same lists on Linux are written in local time: no offset is invented.
    let linux = at(&rows, "linux_root/etc/anydesk/connection_trace.txt", 4);
    assert_eq!(
        (
            text(linux, "Time"),
            text(linux, "TimeZone"),
            text(linux, "Direction"),
            text(linux, "Authentication")
        ),
        ("2026-10-30 23:25:00", "Local", "Outgoing", "User")
    );
    // The transfers, from the side of the computer that wrote the list.
    let transfers: Vec<(&str, &str, &str)> = rows
        .iter()
        .filter(|r| text(r, "SourceFile").starts_with(windows) && r["Log"] == "file_transfer_trace")
        .map(|r| (text(r, "Time"), text(r, "File"), text(r, "FileAction")))
        .collect();
    assert_eq!(
        transfers,
        [
            (
                "2026-10-31T03:28:00Z",
                "kd_upload_to_windows.txt",
                "download start"
            ),
            (
                "2026-10-31T03:28:00Z",
                "kd_upload_to_windows.txt",
                "download finish"
            ),
            (
                "2026-10-31T03:29:00Z",
                "kd_upload_to_windows.txt",
                "download start"
            ),
            (
                "2026-10-31T03:29:00Z",
                "kd_upload_to_windows.txt",
                "download finish"
            ),
            (
                "2026-10-31T03:29:00Z",
                "kd_download_to_ubuntu.txt",
                "upload start"
            ),
            (
                "2026-10-31T03:29:00Z",
                "kd_download_to_ubuntu.txt",
                "upload finish"
            ),
        ]
    );
    assert_eq!(
        text(
            at(&rows, &format!("{windows}file_transfer_trace.txt"), 2),
            "Detail"
        ),
        "File Manager; ~16.29 KiB out of 16.29 KiB"
    );
    // Trace events DLEAPP reports, with their lines and UTC times.
    for (file, line, event, field, value, time) in [
        (
            "ad_svc.trace",
            137,
            "LocalID",
            "LocalID",
            "1000000001",
            "2026-10-31T03:10:02.270Z",
        ),
        (
            "ad_svc.trace",
            189,
            "ConnectionAccepted",
            "RemoteID",
            "1000000002",
            "2026-10-31T03:13:10.333Z",
        ),
        (
            "ad_svc.trace",
            191,
            "RemoteID",
            "RemoteID",
            "1000000002",
            "2026-10-31T03:13:10.486Z",
        ),
        (
            "ad_svc.trace",
            192,
            "RemoteAddress",
            "RemoteAddress",
            "203.0.113.10:55968",
            "2026-10-31T03:13:10.486Z",
        ),
        (
            "ad_svc.trace",
            227,
            "RemoteAddress",
            "RemoteAddress",
            "10.211.55.7:57024",
            "2026-10-31T03:13:10.510Z",
        ),
        (
            "ad_svc.trace",
            410,
            "AuthenticationFailed",
            "Authentication",
            "Passphrase not accepted",
            "2026-10-31T03:18:48.935Z",
        ),
        (
            "ad_svc.trace",
            574,
            "Authentication",
            "Authentication",
            "Authenticated by local user",
            "2026-10-31T03:25:09.456Z",
        ),
        (
            "ad_svc.trace",
            702,
            "SessionEnd",
            "Detail",
            "closed locally: desk_rt_rejected",
            "2026-10-31T03:31:20.512Z",
        ),
    ] {
        let row = at(&rows, &format!("{windows}{file}"), line);
        assert_eq!(
            (text(row, "EventType"), text(row, field), text(row, "Time")),
            (event, value, time),
            "{file}:{line}"
        );
    }
    // The address line carries the other side's ID written before it, and this computer's ID.
    let address = at(&rows, &format!("{windows}ad_svc.trace"), 192);
    assert_eq!(
        (text(address, "RemoteID"), text(address, "LocalID")),
        ("1000000002", "1000000001")
    );
    let request = at(&rows, "labuser/AppData/Roaming/AnyDesk/ad.trace", 182);
    assert_eq!(
        (
            text(request, "EventType"),
            text(request, "Direction"),
            text(request, "RemoteID")
        ),
        ("SessionRequest", "Incoming", "1000000002")
    );
    // The command line AnyDesk was given, as `--set-password` shows an unattended password set.
    assert!(rows.iter().any(|r| r["EventType"] == "CommandLine"
        && text(r, "Detail").contains("--set-password _full_access")));
    // Across the logs of one session: the accepted request is authenticated in the trace in the
    // same minute; the rejected one is closed as rejected.
    let authenticated = at(&rows, &format!("{windows}ad_svc.trace"), 574);
    assert!(text(authenticated, "Time").starts_with(&text(accepted, "Time")[..16]));
    let closed = at(&rows, &format!("{windows}ad_svc.trace"), 702);
    assert!(text(closed, "Time").starts_with(&text(rejected, "Time")[..16]));
}

#[test]
fn teamviewer_reads_as_plaso_expects() {
    let rows = records(&["-d", &format!("{FIXTURES}/plaso")]);
    let incoming = at(&rows, "connections_incoming.txt", 2);
    for (field, value) in [
        ("EventType", "Connection"),
        ("Direction", "Incoming"),
        ("RemoteID", "1660360496"),
        ("RemoteName", "TestUserRedacted"),
        ("Time", "2024-02-16T14:16:32Z"),
        ("EndTime", "2024-02-16T14:18:36Z"),
        ("LocalUser", "IEUser"),
        ("ConnectionType", "RemoteControl"),
        ("ConnectionID", "{b3a4df33-d027-44d5-b50f-4e61115494d4}"),
        ("TimeZone", "UTC"),
    ] {
        assert_eq!(text(incoming, field), value, "{field}");
    }
    let outgoing = at(&rows, "Connections.txt", 2);
    for (field, value) in [
        ("Direction", "Outgoing"),
        ("RemoteID", "1660360496"),
        ("Time", "2024-02-20T13:10:33Z"),
        ("EndTime", "2024-02-20T13:11:52Z"),
        ("LocalUser", "IEUser"),
        ("ConnectionType", "RemoteControl"),
        ("ConnectionID", "{b35110b2-7dc5-4bb9-8d54-ca80953f65f8}"),
    ] {
        assert_eq!(text(outgoing, field), value, "{field}");
    }
    assert!(outgoing["RemoteName"].is_null());
    // The log writes local time; its Start lines write UTC-8. The same session, at UTC, is the
    // incoming connection's start and end.
    let log = "TeamViewer15_Logfile.log";
    let request = at(&rows, log, 557);
    assert_eq!(
        (
            text(request, "EventType"),
            text(request, "Direction"),
            text(request, "Time")
        ),
        ("SessionRequest", "Incoming", "2024-02-16T14:16:32.444Z")
    );
    assert_eq!(
        (text(request, "TimeWritten"), text(request, "TimeZone")),
        ("2024/02/16 06:16:32.444", "-08:00")
    );
    assert!(text(request, "Time").starts_with(text(incoming, "Time").trim_end_matches('Z')));
    let remote = at(&rows, log, 648);
    assert_eq!(
        (
            text(remote, "EventType"),
            text(remote, "RemoteID"),
            text(remote, "RemoteName"),
            text(remote, "LocalID")
        ),
        (
            "Participant",
            "1660360496",
            "TestAccountRedacted",
            "1660388656"
        )
    );
    // This computer's own participant is not the other side.
    let own = at(&rows, log, 637);
    assert!(own["RemoteID"].is_null());
    assert_eq!(text(own, "LocalID"), "1660388656");
    let removed = at(&rows, log, 963);
    assert_eq!(text(removed, "RemoteID"), text(incoming, "RemoteID"));
    assert!(text(removed, "Time").starts_with(text(incoming, "EndTime").trim_end_matches('Z')));
    // Every log entry with --all-lines: plaso's 1,013, a message's following lines joined to it.
    let all = records(&[
        "-f",
        &format!("{FIXTURES}/plaso/TeamViewer/{log}"),
        "--all-lines",
    ]);
    assert_eq!(all.len(), 1013);
    let start = at(&all, log, 18);
    assert!(
        text(start, "Message")
            .contains("\nStart:              2024/02/16 06:05:19.548 (UTC-8:00)\n")
    );
    assert_eq!(text(at(&all, log, 1), "Time"), "2024-02-16T14:05:19.349Z");
}

#[test]
fn museum_excerpts_read_as_synacktiv_describes_them() {
    let rows = records(&["-d", &format!("{FIXTURES}/museum")]);
    let connections: Vec<(&str, &str, &str)> = rows
        .iter()
        .filter(|r| r["Log"] == "connection_trace")
        .map(|r| {
            (
                text(r, "Time"),
                text(r, "Authentication"),
                text(r, "RemoteID"),
            )
        })
        .collect();
    assert_eq!(
        connections,
        [
            ("2022-08-23T10:23:00Z", "Passwd", "547911884"),
            ("2022-09-28T12:39:00Z", "User", "442226597")
        ]
    );
    let address = at(&rows, "AnyDesk/ad_svc.trace", 7);
    assert_eq!(
        (
            text(address, "RemoteAddress"),
            text(address, "RemoteID"),
            text(address, "LocalID")
        ),
        ("12.xx.xx.21:41314", "547911884", "609579424")
    );
    let external = at(&rows, "AnyDesk/ad_svc.trace", 1);
    assert_eq!(
        (text(external, "EventType"), text(external, "LocalAddress")),
        ("LocalAddress", "34.xx.xx.123:46798")
    );
    let prepared = at(&rows, "AnyDesk/ad.trace", 8);
    assert_eq!(
        (text(prepared, "File"), text(prepared, "FileAction")),
        (r"C:\Users\lab\Downloads", "prepare")
    );
    // Splashtop: the log writes no year, so no Time; the transfer list writes local time.
    let client = at(&rows, "Splashtop/SPLog.txt", 1);
    assert_eq!(
        (
            text(client, "EventType"),
            text(client, "RemoteName"),
            text(client, "TimeWritten"),
            text(client, "TimeZone")
        ),
        (
            "Authentication",
            "mechant_host",
            "Sep  1 11:40:53",
            "Local (no year)"
        )
    );
    assert!(client["Time"].is_null());
    let ip = rows
        .iter()
        .find(|r| r["Log"] == "SPLog" && r["Detail"] == "public IP")
        .unwrap();
    assert_eq!(text(ip, "RemoteAddress"), "123.231.123.231");
    let upload = rows
        .iter()
        .find(|r| r["Log"] == "SPLog" && r["EventType"] == "FileTransfer")
        .unwrap();
    assert_eq!(
        (
            text(upload, "File"),
            text(upload, "FileAction"),
            text(upload, "Detail")
        ),
        (
            r"C:\Users\lab\Desktop\mechant.7z",
            "upload",
            "1885074 bytes"
        )
    );
    let ftc = at(&rows, "Splashtop/FTCLog.txt", 1);
    assert_eq!(
        (
            text(ftc, "Time"),
            text(ftc, "TimeZone"),
            text(ftc, "RemoteName"),
            text(ftc, "RemoteAddress"),
            text(ftc, "FileAction")
        ),
        (
            "2022-09-01 11:42:14",
            "Local",
            "john doe",
            "123.231.123.231",
            "upload completed"
        )
    );
}

#[test]
fn rustdesk_times_take_the_offset_on_each_line() {
    let rows = records(&["-d", &format!("{FIXTURES}/synthetic/RustDesk")]);
    let kinds: Vec<&str> = rows.iter().map(|r| text(r, "EventType")).collect();
    assert_eq!(kinds, ["RemoteAddress", "Authentication", "SessionEnd"]);
    assert_eq!(
        (
            text(&rows[0], "Time"),
            text(&rows[0], "TimeZone"),
            text(&rows[0], "RemoteAddress"),
            text(&rows[0], "ConnectionID")
        ),
        (
            "2026-10-31T03:05:31.551870Z",
            "+09:00",
            "192.0.2.44:50218",
            "#7"
        )
    );
    assert_eq!(rows[0]["ProfileUser"], Value::Null);
    assert_eq!(text(&rows[2], "Detail"), "Closed manually by the peer");
    // With --all-lines the last line too.
    assert_eq!(
        records(&["-d", &format!("{FIXTURES}/synthetic/RustDesk"), "-a"]).len(),
        4
    );
}

#[test]
fn atera_and_screenconnect_read_as_written() {
    let rows = records(&["-d", &format!("{FIXTURES}/synthetic")]);
    let atera: Vec<(&str, &str, &str, &str)> = rows
        .iter()
        .filter(|r| r["Tool"] == "Atera" && r["EventType"] != "CommandOutput")
        .map(|r| {
            (
                text(r, "Time"),
                text(r, "TimeWritten"),
                text(r, "EventType"),
                if r["EventType"] == "Command" {
                    text(r, "Detail")
                } else {
                    text(r, "File")
                },
            )
        })
        .collect();
    // The agent writes the computer's local time in its regional format: day first on one
    // computer (the 31st shows it), year first on the other.
    assert_eq!(
        atera,
        [
            (
                "2022-08-31 17:02:11",
                "31/08/2022 17:02:11",
                "WorkingDirectory",
                r"C:\Windows\system32"
            ),
            (
                "2022-09-01 11:27:21",
                "01/09/2022 11:27:21",
                "WorkingDirectory",
                r"C:\Windows\system32"
            ),
            (
                "2022-09-01 11:27:48",
                "01/09/2022 11:27:48",
                "Command",
                "whoami"
            ),
            (
                "2022-09-01 11:27:56",
                "01/09/2022 11:27:56",
                "Command",
                r"cd C:\Users\lab"
            ),
            (
                "2022-09-01 11:28:01",
                "01/09/2022 11:28:01",
                "Command",
                "dir"
            ),
            (
                "2022-12-27 16:21:28",
                "2022/12/27 16:21:28",
                "WorkingDirectory",
                r"C:\Windows\system32"
            ),
            (
                "2022-12-27 16:21:30",
                "2022/12/27 16:21:30",
                "Command",
                "whoami"
            ),
        ]
    );
    let output: Vec<&str> = rows
        .iter()
        .filter(|r| r["EventType"] == "CommandOutput")
        .map(|r| text(r, "Detail"))
        .collect();
    assert_eq!(output, ["w", "hoami", r"nt authority\system"]);
    assert!(
        rows.iter()
            .filter(|r| r["Tool"] == "Atera")
            .all(|r| r["TimeZone"] == "Local")
    );
    // ScreenConnect's settings: the relay and its address, and the folder files were sent from.
    let relay = rows
        .iter()
        .find(|r| r["Tool"] == "ScreenConnect" && r["EventType"] == "RemoteAddress")
        .unwrap();
    assert_eq!(
        (
            text(relay, "RemoteName"),
            text(relay, "RemoteAddress"),
            relay["Line"].as_u64()
        ),
        (
            "instance-abc123-relay.screenconnect.com",
            "192.0.2.15",
            Some(5)
        )
    );
    assert!(relay["Time"].is_null() && relay["TimeZone"].is_null());
    let folder = rows
        .iter()
        .find(|r| r["Tool"] == "ScreenConnect" && !r["File"].is_null())
        .unwrap();
    assert_eq!(text(folder, "File"), r"C:\Users\lab\Documents\Finance");
    // The readBytesLength lines and the other settings with --all-lines.
    let all = records(&["-d", &format!("{FIXTURES}/synthetic"), "-a"]);
    assert_eq!(
        all.iter()
            .filter(|r| text(r, "Message").contains("readBytesLength"))
            .count(),
        3
    );
}

#[test]
fn csv_json_and_jsonl_hold_the_same_records_and_leave_the_sources_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let before = hashes(&fixture(""));
    let mut outputs = HashMap::new();
    for output_type in ["csv", "json", "jsonl"] {
        let out = dir.path().join(format!("remote.{output_type}"));
        let r = remote(&[
            "-d",
            FIXTURES,
            "-o",
            out.to_str().unwrap(),
            "-t",
            output_type,
        ]);
        assert_eq!(r.code, 0, "{}", r.all());
        outputs.insert(output_type, out);
    }
    assert_eq!(hashes(&fixture("")), before);
    let read_json = |path: &Path| -> Vec<Value> {
        serde_json::Deserializer::from_str(&std::fs::read_to_string(path).unwrap())
            .into_iter()
            .map(Result::unwrap)
            .collect()
    };
    let json = read_json(&outputs["json"]);
    assert_eq!(json, read_json(&outputs["jsonl"]));
    let (header, csv) = csv_rows(&outputs["csv"]);
    assert_eq!(header[0], "Time");
    assert_eq!(csv.len(), json.len());
    for (row, record) in csv.iter().zip(&json) {
        assert_eq!(header.len(), record.as_object().unwrap().len());
        for column in &header {
            let expected = match &record[column] {
                Value::Array(items) => items
                    .iter()
                    .map(|item| item.as_str().unwrap())
                    .collect::<Vec<_>>()
                    .join("; "),
                Value::Null => String::new(),
                Value::String(text) => text.clone(),
                other => other.to_string(),
            };
            assert_eq!(row[column], expected, "{column}");
        }
    }
}

fn put(dir: &Path, path: &str, bytes: &[u8]) -> PathBuf {
    let path = dir.join(path);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, bytes).unwrap();
    path
}

#[test]
fn damage_and_other_files_with_the_same_names_are_reported_without_losing_the_rest() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    put(root, "C/ProgramData/AnyDesk/connection_trace.txt", b"");
    put(
        root,
        "C/Users/a/AppData/Roaming/TeamViewer/Connections.txt",
        b"nothing like a connection\n",
    );
    // A list in UTF-16LE cut in the middle of a character.
    let line = "Incoming    2026-10-31, 03:25    User    1000000002    1000000002\r\n";
    let mut utf16: Vec<u8> = line.encode_utf16().flat_map(u16::to_le_bytes).collect();
    utf16.push(b'X');
    put(
        root,
        "C/Users/b/AppData/Roaming/AnyDesk/connection_trace.txt",
        &utf16,
    );
    // A TeamViewer log with bytes that are not UTF-8 and a date that does not exist.
    put(
        root,
        "C/Program Files/TeamViewer/TeamViewer15_Logfile.log",
        b"2024/02/30 06:16:32.444  2216       2492 S0   UDPv4: punch received a=192.0.2.9:5938: (*)\n\
2024/02/16 06:16:33.000  2216       2492 S0   Trying connection to 123456789, mode = 1 \xff\n",
    );
    let r = remote(&["-d", root.to_str().unwrap(), "-t", "jsonl"]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(
        r.stderr
            .contains("Not read: C/ProgramData/AnyDesk/connection_trace.txt: empty"),
        "{}",
        r.stderr
    );
    assert!(
        r.stderr
            .contains("Connections.txt: no line is in the format of TeamViewer Connections"),
        "{}",
        r.stderr
    );
    let rows: Vec<Value> = r
        .stdout
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(rows.len(), 3);
    let cut = rows.iter().find(|r| r["Tool"] == "AnyDesk").unwrap();
    assert_eq!(text(cut, "RemoteID"), "1000000002");
    assert!(
        cut["Problems"][0]
            .as_str()
            .unwrap()
            .contains("middle of a UTF-16 character")
    );
    let bad_date = rows
        .iter()
        .find(|r| r["EventType"] == "RemoteAddress")
        .unwrap();
    assert!(bad_date["Time"].is_null());
    assert_eq!(text(bad_date, "RemoteAddress"), "192.0.2.9:5938");
    let problems: Vec<&str> = bad_date["Problems"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p.as_str().unwrap())
        .collect();
    assert!(
        problems
            .iter()
            .any(|p| p.contains("Not a valid date and time: 2024/02/30")),
        "{problems:?}"
    );
    assert!(
        problems.iter().any(|p| p.contains("not valid UTF-8")),
        "{problems:?}"
    );
    let request = rows
        .iter()
        .find(|r| r["EventType"] == "SessionRequest")
        .unwrap();
    assert_eq!(text(request, "RemoteID"), "123456789");
    // Only unreadable inputs: exit status 1.
    let only_empty = tempfile::tempdir().unwrap();
    put(only_empty.path(), "connection_trace.txt", b"");
    let r = remote(&["-d", only_empty.path().to_str().unwrap()]);
    assert_eq!(r.code, 1, "{}", r.all());
}

#[test]
fn input_and_output_errors() {
    let dir = tempfile::tempdir().unwrap();
    let notes = put(
        dir.path(),
        "notes.txt",
        b"Incoming 2022-08-23, 10:23 Passwd 1 1\n",
    );
    let r = remote(&["-f", notes.to_str().unwrap()]);
    assert_eq!(r.code, 1);
    assert!(
        r.all()
            .contains("Not a remote access log this command reads"),
        "{}",
        r.all()
    );
    let empty = tempfile::tempdir().unwrap();
    let r = remote(&["-d", empty.path().to_str().unwrap()]);
    assert_eq!(r.code, 1);
    assert!(
        r.all().contains(
            "No AnyDesk, TeamViewer, Splashtop, RustDesk, Atera or ScreenConnect logs were found"
        ),
        "{}",
        r.all()
    );
    let r = remote(&["-d", "no-such-directory"]);
    assert_eq!(r.code, 1);
    assert!(r.all().contains("The directory does not exist"));
    // The output is never one of the inputs, also with --clobber.
    let input = put(
        dir.path(),
        "AnyDesk/connection_trace.txt",
        &std::fs::read(fixture("museum/AnyDesk/connection_trace.txt")).unwrap(),
    );
    let before = std::fs::read(&input).unwrap();
    let r = remote(&[
        "-f",
        input.to_str().unwrap(),
        "-o",
        input.to_str().unwrap(),
        "-C",
    ]);
    assert_eq!(r.code, 1, "{}", r.all());
    assert_eq!(std::fs::read(&input).unwrap(), before);
    // An existing output needs --clobber.
    let out = dir.path().join("out.csv");
    std::fs::write(&out, "keep").unwrap();
    let r = remote(&["-f", input.to_str().unwrap(), "-o", out.to_str().unwrap()]);
    assert_eq!(r.code, 1, "{}", r.all());
    assert_eq!(std::fs::read_to_string(&out).unwrap(), "keep");
    // A summary on the terminal without -o or -t.
    let r = remote(&["-f", input.to_str().unwrap()]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(
        r.stdout.contains("Logs parsed: 1 (AnyDesk: 1)"),
        "{}",
        r.stdout
    );
    assert!(r.stdout.contains("AnyDesk 547911884 (1)"), "{}", r.stdout);
}

#[test]
fn help_names_the_command_and_its_options() {
    let r = run(&["parse-file", "remote-access", "-h"]);
    assert_eq!(r.code, 0, "{}", r.all());
    for needle in [
        "juntei parse-file remote-access <INPUT> [OPTIONS]",
        "--directory <DIR>",
        "--file <FILE>",
        "--all-lines",
        "--output <FILE>",
        "--output-type <TYPE>",
        "--clobber",
        "TeamViewer*_Logfile.log",
    ] {
        assert!(r.stdout.contains(needle), "{needle}: {}", r.stdout);
    }
}

/// HOST1 with the logs where the tools write them, and HOST2 without any.
fn evidence(root: &Path) -> PathBuf {
    let evidence = root.join("evidence");
    for host in ["HOST1", "HOST2"] {
        std::fs::create_dir_all(evidence.join(host).join("C/Windows/System32")).unwrap();
    }
    let c = evidence.join("HOST1/C");
    for (from, to) in [
        (
            "dleapp/windows_c/ProgramData/AnyDesk",
            "ProgramData/AnyDesk",
        ),
        (
            "dleapp/windows_c/Users/labuser/AppData/Roaming/AnyDesk",
            "Users/labuser/AppData/Roaming/AnyDesk",
        ),
        ("plaso/TeamViewer", "Program Files/TeamViewer"),
        (
            "museum/Splashtop",
            "Program Files (x86)/Splashtop/Splashtop Remote/Server/log",
        ),
        (
            "synthetic/RustDesk/log/server",
            "Windows/ServiceProfiles/LocalService/AppData/Roaming/RustDesk/log/server",
        ),
        ("synthetic/atera-year-first", "Program Files"),
        ("synthetic/ProgramData", "ProgramData"),
    ] {
        let from = fixture(from);
        for path in hashes(&from).into_keys() {
            let target = c.join(to).join(path.strip_prefix(&from).unwrap());
            std::fs::create_dir_all(target.parent().unwrap()).unwrap();
            std::fs::copy(&path, target).unwrap();
        }
    }
    evidence
}

#[test]
fn auto_parse_saves_the_logs_under_lateral_movement_and_the_timelines() {
    let dir = tempfile::tempdir().unwrap();
    let evidence = evidence(dir.path());
    let before = hashes(&evidence);
    let output = dir.path().join("parsed");
    let timeline = dir.path().join("timeline.jsonl");
    let r = run(&[
        "auto-parse",
        "-d",
        evidence.to_str().unwrap(),
        "-o",
        output.to_str().unwrap(),
        "-j",
        timeline.to_str().unwrap(),
        "-Z",
        "+09:00",
        "-K",
        "-q",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert_eq!(hashes(&evidence), before);

    let (header, rows) = csv_rows(&output.join("HOST1/LateralMovement/RemoteAccessLogs.csv"));
    assert_eq!(header[0], "Time");
    assert!(
        !output
            .join("HOST2/LateralMovement/RemoteAccessLogs.csv")
            .exists()
    );
    // UTC times in the output timezone, converted once; times as written and local times stay.
    let accepted = rows
        .iter()
        .find(|row| {
            row["SourceFile"] == "ProgramData/AnyDesk/connection_trace.txt" && row["Line"] == "1"
        })
        .unwrap();
    assert_eq!(accepted["Time"], "2026-10-31T12:25:00+09:00");
    assert_eq!(accepted["TimeWritten"], "2026-10-31, 03:25");
    let incoming = rows
        .iter()
        .find(|row| row["Log"] == "Connections_incoming")
        .unwrap();
    assert_eq!(incoming["EndTime"], "2024-02-16T23:18:36+09:00");
    let ftc = rows.iter().find(|row| row["Log"] == "FTCLog").unwrap();
    assert_eq!(ftc["Time"], "2022-09-01 11:42:14");
    let rustdesk = rows.iter().find(|row| row["Tool"] == "RustDesk").unwrap();
    assert_eq!(rustdesk["ProfileUser"], "LocalService");
    assert_eq!(rustdesk["Time"], "2026-10-31T12:05:31.551870+09:00");

    let manifest: Value =
        serde_json::from_str(&std::fs::read_to_string(output.join("manifest.json")).unwrap())
            .unwrap();
    let artifact: Vec<&Value> = manifest["Tasks"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|task| task["Artifact"] == "remote-access-logs" && task["Purpose"] == "artifact")
        .collect();
    assert_eq!(artifact.len(), 2);
    for task in &artifact {
        assert_eq!(task["Category"], "LateralMovement");
        let command: Vec<&str> = task["Command"]
            .as_array()
            .unwrap()
            .iter()
            .map(|arg| arg.as_str().unwrap())
            .collect();
        assert_eq!(command[1..4], ["parse-file", "remote-access", "-d"]);
        let expected = if task["Comp"] == "HOST2" {
            "skipped"
        } else {
            "succeeded"
        };
        assert_eq!(task["Status"], expected, "{task}");
    }
    let log =
        std::fs::read_to_string(output.join("HOST1/LateralMovement/RemoteAccessLogs-logs.txt"))
            .unwrap();
    assert!(log.contains("Logs parsed: 12"), "{log}");

    let combined: Vec<Value> = std::fs::read_to_string(&timeline)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .filter(|record: &Value| record["Artifact"] == "remote-access-logs")
        .collect();
    assert_eq!(combined.len(), rows.len());
    assert!(combined.iter().all(|record| record["Comp"] == "HOST1"));

    // super-timeline: one event per timed record, a connection's end too. Local times need an
    // offset; Splashtop's year-less times stay untimed.
    let mut events = Vec::new();
    for extra in [None, Some(["--assume-offset", "+09:00"])] {
        let out = dir.path().join("super.jsonl");
        let mut args = vec![
            "super-timeline",
            "--no-compression",
            "-d",
            output.to_str().unwrap(),
            "--artifact",
            "remote-access-logs",
            "-o",
            out.to_str().unwrap(),
            "-t",
            "jsonl",
            "-C",
            "-K",
            "-q",
        ];
        if let Some(extra) = extra {
            args.extend(extra);
        }
        let r = run(&args);
        assert_eq!(r.code, 0, "{}", r.all());
        let list: Vec<Value> = std::fs::read_to_string(&out)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        events.push(list);
    }
    let types = |list: &[Value]| -> BTreeMap<String, usize> {
        let mut types = BTreeMap::new();
        for event in list {
            *types
                .entry(text(event, "TimestampType").to_owned())
                .or_default() += 1;
        }
        types
    };
    let (plain, assumed) = (types(&events[0]), types(&events[1]));
    // The incoming and the outgoing connection.
    assert_eq!(plain["TeamViewer connection"], 2);
    assert_eq!(plain["TeamViewer connection end"], 2);
    assert_eq!(plain["RustDesk remote address"], 1);
    assert!(!plain.contains_key("Splashtop file transfer"), "{plain:?}");
    assert_eq!(assumed["Splashtop file transfer"], 1);
    let session = events[0]
        .iter()
        .find(|e| e["TimestampType"] == "TeamViewer session request")
        .unwrap();
    assert_eq!(text(session, "Timestamp"), "2024-02-16T14:16:32.444000000Z");
    // Every record with a Time is an event with an offset assumed, and a connection's end too.
    // Splashtop's year-less lines and ScreenConnect's settings have no time.
    let timed = rows.iter().filter(|row| !row["Time"].is_empty()).count();
    let ends = rows.iter().filter(|row| !row["EndTime"].is_empty()).count();
    assert_eq!(events[1].len(), timed + ends);
    assert!(
        rows.iter()
            .any(|row| row["Tool"] == "ScreenConnect" && row["Time"].is_empty())
    );
    assert_eq!(assumed["Atera command"], 1);
    assert!(!plain.contains_key("Atera command"), "{plain:?}");
}
