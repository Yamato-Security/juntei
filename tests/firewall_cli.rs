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

//! `parse-file firewall` and its `auto-parse` and `super-timeline` integration, on the logs of
//! `test_files/firewall/`: plaso's test log, logs Windows 11 wrote on a lab VM (sanitized) and the
//! synthetic logs `make_synthetic.py` writes.

use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::process::Command;

const ROOT: &str = "test_files/firewall";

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

fn firewall(args: &[&str]) -> Run {
    let mut all = vec!["parse-file", "firewall"];
    all.extend(args);
    all.extend(["-K", "-q"]);
    run(&all)
}

/// The records of `-t jsonl` on stdout.
fn rows(args: &[&str]) -> Vec<Value> {
    let mut all = args.to_vec();
    all.extend(["-t", "jsonl"]);
    let r = firewall(&all);
    assert_eq!(r.code, 0, "{}", r.all());
    r.stdout
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

fn file_rows(path: &str) -> Vec<Value> {
    rows(&["-f", &format!("{ROOT}/{path}")])
}

fn text<'a>(row: &'a Value, field: &str) -> &'a str {
    row[field].as_str().unwrap_or_default()
}

fn problems(row: &Value) -> Vec<&str> {
    row["Problems"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p.as_str().unwrap())
        .collect()
}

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
                out.insert(
                    path.clone(),
                    digest.iter().map(|b| format!("{b:02x}")).collect(),
                );
            }
        }
    }
    out
}

/// The data lines of a log as Windows wrote them: lines that are not header lines, without NUL
/// padding.
fn data_lines(path: &str) -> Vec<Vec<String>> {
    let data = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(ROOT).join(path)).unwrap();
    String::from_utf8(data.into_iter().filter(|b| *b != 0).collect())
        .unwrap()
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| line.split(' ').map(str::to_owned).collect())
        .collect()
}

#[test]
fn plasos_test_log_gives_the_values_plaso_expects() {
    let rows = file_rows("plaso/windows_firewall.log");
    // tests/parsers/text_plugins/winfirewall.py: 15 entries, no warnings, and these values of
    // entry 7.
    assert_eq!(rows.len(), 15);
    let row = &rows[7];
    for (field, value) in [
        ("Time", "2005-04-11 08:06:26"),
        ("TimeZone", "Local"),
        ("SourceIP", "123.45.78.90"),
        ("SourcePort", "80"),
        ("DestinationIP", "123.156.78.90"),
        ("DestinationPort", "1774"),
        ("Size", "576"),
        ("TcpFlags", "A"),
        ("TcpSyn", "123456789"),
        ("TcpAck", "987654321"),
        ("TcpWin", "12345"),
    ] {
        assert_eq!(text(row, field), value, "{field}");
    }
    assert!(rows.iter().all(|row| problems(row).is_empty()));
    // A 17-field log has no process ID.
    assert!(rows.iter().all(|row| row["ProcessID"].is_null()));
    let lost = &rows[14];
    assert_eq!(text(lost, "Action"), "INFO-EVENTS-LOST");
    assert_eq!(text(lost, "Info"), "59");
    assert_eq!(lost["Line"], 19);
}

#[test]
fn windows_11_logs_give_every_line_with_its_process_id() {
    for (path, count) in [
        ("windows11/pfirewall.log", 139),
        ("windows11/pfirewall.log.old", 168),
        ("windows11-padded/pfirewall.log.old", 158),
    ] {
        let rows = file_rows(path);
        let lines = data_lines(path);
        assert_eq!(rows.len(), count, "{path}");
        assert_eq!(lines.len(), count, "{path}");
        for (row, line) in rows.iter().zip(&lines) {
            // Every value as written, `-` empty, in the order of the 18 fields.
            let value = |i: usize| match line.get(i).map(String::as_str) {
                None | Some("-") => "",
                Some(v) => v,
            };
            assert_eq!(text(row, "Time"), format!("{} {}", value(0), value(1)));
            assert_eq!(text(row, "TimeZone"), "Local");
            for (i, field) in [
                (2, "Action"),
                (3, "Protocol"),
                (4, "SourceIP"),
                (5, "DestinationIP"),
                (6, "SourcePort"),
                (7, "DestinationPort"),
                (8, "Size"),
                (9, "TcpFlags"),
                (10, "TcpSyn"),
                (11, "TcpAck"),
                (12, "TcpWin"),
                (13, "IcmpType"),
                (14, "IcmpCode"),
                (15, "Info"),
                (16, "Direction"),
                (17, "ProcessID"),
            ] {
                assert_eq!(text(row, field), value(i), "{path} {row}");
            }
            assert!(problems(row).is_empty(), "{row}");
            assert_eq!(row["Details"], serde_json::json!({}));
        }
    }
    // Windows writes its lost-events line with the 17 fields of the older list.
    let rows = file_rows("windows11/pfirewall.log");
    let lost: Vec<&Value> = rows
        .iter()
        .filter(|r| text(r, "Action") == "INFO-EVENTS-LOST")
        .collect();
    assert_eq!(lost.len(), 1);
    assert_eq!(text(lost[0], "Info"), "495");
    assert!(lost[0]["ProcessID"].is_null());
    // The first log Windows started has NUL bytes before its first record.
    let padded = file_rows("windows11-padded/pfirewall.log.old");
    assert_eq!(padded[0]["Line"], 6);
    assert_eq!(text(&padded[0], "Time"), "2026-12-26 22:54:58");
    let r = firewall(&["-f", &format!("{ROOT}/windows11/pfirewall.log")]);
    assert!(
        r.stdout
            .contains("Lines Windows could not log (INFO-EVENTS-LOST): 495"),
        "{}",
        r.stdout
    );
    assert!(r.stdout.contains("super-timeline needs --assume-offset"));
}

#[test]
fn field_lists_layouts_and_time_formats() {
    // Windows Vista to Windows 10: 17 fields.
    let rows = file_rows("synthetic/vista-to-10/pfirewall.log");
    assert_eq!(rows.len(), 13);
    assert!(rows.iter().all(|r| problems(r).is_empty()));
    assert_eq!(text(&rows[7], "Protocol"), "2");
    assert_eq!(text(&rows[9], "Direction"), "FORWARD");
    assert_eq!(text(&rows[6], "IcmpType"), "135");
    assert_eq!(text(&rows[10], "SourceIP"), "2001:db8::8:2");

    // A header written again with pid: the lines after it are read with the new list.
    let rows = file_rows("synthetic/header-repeated.log");
    let pids: Vec<&str> = rows.iter().map(|r| text(r, "ProcessID")).collect();
    assert_eq!(pids, ["", "", "7720", "", "3236"]);
    assert!(rows.iter().all(|r| problems(r).is_empty()));

    // Another order, and a field Windows doesn't write, kept in Details.
    let rows = file_rows("synthetic/custom-fields.log");
    assert_eq!(text(&rows[0], "Time"), "2026-01-02 10:00:00");
    assert_eq!(text(&rows[0], "DestinationIP"), "198.51.100.20");
    assert_eq!(rows[0]["Details"]["rule-id"], "{0E2A}-out");
    assert_eq!(rows[1]["Details"], serde_json::json!({}));

    // A byte order mark, LF, lower-case directives, tabs and UTC.
    let rows = file_rows("synthetic/odd-header.log");
    assert_eq!(rows.len(), 2);
    assert_eq!(text(&rows[0], "Time"), "2026-12-01T03:04:05Z");
    assert_eq!(text(&rows[0], "TimeZone"), "UTC");
    assert_eq!(rows[1]["Line"], 8);
    assert_eq!(text(&rows[1], "ProcessID"), "1096");

    let rows = file_rows("synthetic/time-formats.log");
    let zones: Vec<(&str, &str)> = rows
        .iter()
        .map(|r| (text(r, "Time"), text(r, "TimeZone")))
        .collect();
    assert_eq!(
        zones,
        [
            ("2026-12-02 01:00:00", "Unknown"),
            ("2026-12-02 01:00:01", "Unknown"),
            ("2026-12-02T01:00:02Z", "UTC"),
            ("2026-12-02 01:00:03", "Local"),
        ]
    );
    assert_eq!(problems(&rows[1]).len(), 1);

    // Without its header, a log under Windows' name is read in Windows' order, and says so.
    let rows = file_rows("synthetic/headerless/pfirewall.log");
    assert_eq!(rows.len(), 2);
    assert_eq!(text(&rows[1], "ProcessID"), "6100");
    assert_eq!(text(&rows[1], "TimeZone"), "Unknown");
    assert!(problems(&rows[0])[0].starts_with("No #Fields line"));
}

#[test]
fn damaged_lines_keep_their_values_and_say_what_is_wrong() {
    let rows = file_rows("synthetic/malformed.log");
    assert_eq!(rows.len(), 16);
    let by_line = |line: u64| -> Vec<&Value> {
        rows.iter()
            .filter(|r| r["Line"].as_u64() == Some(line))
            .collect()
    };
    assert_eq!(problems(by_line(6)[0]), ["Not a date: 2026-02-30"]);
    assert!(by_line(6)[0]["Time"].is_null());
    assert_eq!(text(by_line(6)[0], "Action"), "DROP");
    assert_eq!(problems(by_line(7)[0]), ["Not a time of day: 24:00:00"]);
    assert_eq!(problems(by_line(8)[0]), ["Not a time of day: 23:59:60"]);
    assert_eq!(
        problems(by_line(10)[0]),
        ["5 of 18 fields: the line is cut short"]
    );
    let extra = by_line(11)[0];
    assert_eq!(extra["Details"]["Extra1"], "surplus");
    assert_eq!(extra["Details"]["Extra2"], "more");
    let bad = by_line(12)[0];
    assert_eq!(text(bad, "SourceIP"), "203.0.113.999");
    assert_eq!(text(bad, "IcmpCode"), "256");
    assert_eq!(problems(bad).len(), 12, "{bad}");
    assert_eq!(problems(by_line(13)[0]), ["No date"]);
    assert_eq!(problems(by_line(14)[0]).len(), 2);
    assert!(
        problems(by_line(15)[0])
            .iter()
            .any(|p| p.contains("not ASCII"))
    );
    // NUL bytes in the middle of a line: two records.
    let split = by_line(16);
    assert_eq!(split.len(), 2);
    assert_eq!(text(split[1], "Action"), "DROP");
    assert!(problems(split[0])[0].starts_with("NUL bytes split line 16"));
    assert!(
        problems(by_line(17)[0])
            .iter()
            .any(|p| p.contains("longer than 8,192 bytes"))
    );
    assert_eq!(by_line(19)[0]["Details"]["action (2)"], "DROP");
    assert!(by_line(21)[0]["Time"].is_null());
    assert_eq!(
        problems(by_line(23)[0]),
        ["7 of 18 fields: the line is cut short"]
    );
}

#[test]
fn csv_json_and_jsonl_hold_the_same_values() {
    let dir = tempfile::tempdir().unwrap();
    let mut outputs = HashMap::new();
    for kind in ["csv", "json", "jsonl"] {
        let out = dir.path().join(format!("out.{kind}"));
        let r = firewall(&["-d", ROOT, "-o", out.to_str().unwrap(), "-t", kind]);
        assert_eq!(r.code, 0, "{}", r.all());
        outputs.insert(kind, std::fs::read_to_string(&out).unwrap());
    }
    let mut reader = csv::Reader::from_reader(outputs["csv"].as_bytes());
    let header: Vec<String> = reader.headers().unwrap().iter().map(String::from).collect();
    let csv_rows: Vec<Vec<String>> = reader
        .records()
        .map(|r| r.unwrap().iter().map(String::from).collect())
        .collect();
    let jsonl: Vec<Value> = outputs["jsonl"]
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let json: Vec<Value> = serde_json::Deserializer::from_str(&outputs["json"])
        .into_iter::<Value>()
        .map(Result::unwrap)
        .collect();
    assert_eq!(json, jsonl);
    assert_eq!(csv_rows.len(), jsonl.len());
    assert_eq!(csv_rows.len(), 530);
    for (row, record) in csv_rows.iter().zip(&jsonl) {
        let keys: Vec<&String> = record.as_object().unwrap().keys().collect();
        assert_eq!(keys, header.iter().collect::<Vec<_>>());
        for (name, cell) in header.iter().zip(row) {
            let value = &record[name];
            let expected = match name.as_str() {
                "Details" => value
                    .as_object()
                    .unwrap()
                    .iter()
                    .map(|(k, v)| format!("{k}: {}", v.as_str().unwrap()))
                    .collect::<Vec<_>>()
                    .join("; "),
                "Problems" => problems(record).join("; "),
                "Line" | "LinePart" if !value.is_null() => value.to_string(),
                _ => value.as_str().unwrap_or_default().to_owned(),
            };
            assert_eq!(cell, &expected, "{name}: {record}");
        }
    }
}

#[test]
fn a_directory_finds_logs_by_name_and_by_header() {
    let r = firewall(&["-d", ROOT, "-t", "jsonl"]);
    assert_eq!(r.code, 0, "{}", r.all());
    let mut files: BTreeMap<String, usize> = BTreeMap::new();
    for line in r.stdout.lines() {
        let row: Value = serde_json::from_str(line).unwrap();
        *files
            .entry(text(&row, "SourceFile").to_owned())
            .or_default() += 1;
    }
    let expected: BTreeMap<String, usize> = [
        ("plaso/windows_firewall.log", 15),
        ("synthetic/custom-fields.log", 3),
        ("synthetic/custom-path/domainfw.log", 3),
        ("synthetic/custom-path/domainfw.log.old", 2),
        ("synthetic/header-repeated.log", 5),
        ("synthetic/headerless/pfirewall.log", 2),
        ("synthetic/malformed.log", 16),
        ("synthetic/odd-header.log", 2),
        ("synthetic/time-formats.log", 4),
        ("synthetic/vista-to-10/pfirewall.log", 13),
        ("windows11-padded/pfirewall.log.old", 158),
        ("windows11/pfirewall.log", 139),
        ("windows11/pfirewall.log.old", 168),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_owned(), v))
    .collect();
    assert_eq!(files, expected);
    // The empty log is named like Windows' and reported; the IIS log is not taken.
    assert!(
        r.stderr
            .contains("Not read: synthetic/empty/pfirewall.log: empty"),
        "{}",
        r.stderr
    );
    assert!(!r.all().contains("u_ex261204"));

    let r = firewall(&["-d", ROOT]);
    for needle in [
        "Windows Firewall logs: 15",
        "Logs parsed: 14 (#Version 1.5: 12, 2.0: 1, no #Version line: 1)",
        "Logs with only a header: 1",
        "Empty or not read: 1",
        "Records: 530 (",
        "Sources of dropped packets:",
        "Allowed inbound connections by protocol and local port:",
        "TCP 5985",
    ] {
        assert!(r.stdout.contains(needle), "{needle}: {}", r.stdout);
    }
}

#[test]
fn logs_without_records_and_other_inputs() {
    // Only a header: no records, no output file, and auto-parse's "No … were found".
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("out.csv");
    let r = firewall(&[
        "-f",
        &format!("{ROOT}/synthetic/header-only.log"),
        "-o",
        out.to_str().unwrap(),
    ]);
    assert_eq!(r.code, 1, "{}", r.all());
    assert!(
        r.all()
            .contains("No Windows Firewall log records were found")
    );
    assert!(!out.exists());

    let r = firewall(&[
        "-f",
        &format!("{ROOT}/synthetic/not-firewall/u_ex261204.log"),
    ]);
    assert_eq!(r.code, 1);
    assert!(r.all().contains("Not read: u_ex261204.log"), "{}", r.all());

    let r = firewall(&["-d", "test_files/pca"]);
    assert_eq!(r.code, 1);
    assert!(
        r.all().contains("No Windows Firewall logs") && r.all().contains("were found"),
        "{}",
        r.all()
    );
    let r = firewall(&["-f", "test_files/does-not-exist"]);
    assert_eq!(r.code, 1);
    assert!(r.all().contains("The file does not exist"), "{}", r.all());

    // An input file is never the output, even with -C.
    let evidence = dir.path().join("Firewall");
    std::fs::create_dir_all(&evidence).unwrap();
    let log = evidence.join("pfirewall.log");
    std::fs::copy(format!("{ROOT}/windows11/pfirewall.log"), &log).unwrap();
    let before = std::fs::read(&log).unwrap();
    let r = firewall(&[
        "-d",
        evidence.to_str().unwrap(),
        "-o",
        log.to_str().unwrap(),
        "-C",
    ]);
    assert_eq!(r.code, 1, "{}", r.all());
    assert_eq!(std::fs::read(&log).unwrap(), before);
}

#[test]
fn help_names_the_command_and_its_options() {
    let r = run(&["parse-file", "firewall", "-h"]);
    assert_eq!(r.code, 0, "{}", r.all());
    for needle in [
        "juntei parse-file firewall <INPUT> [OPTIONS]",
        "pfirewall.log",
        "--directory <DIR>",
        "--file <FILE>",
        "--output <FILE>",
        "--output-type <TYPE>",
        "--clobber",
    ] {
        assert!(r.stdout.contains(needle), "{needle}: {}", r.stdout);
    }
    let r = run(&["parse-file", "-h"]);
    assert!(r.stdout.contains("firewall"), "{}", r.stdout);
}

#[test]
fn damaged_or_rotated_logs_keep_complete_records_and_reset_the_header() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("pfirewall.log.old");
    let path = log.to_str().unwrap();
    let classic = "2026-12-25 11:00:00 DROP TCP 192.0.2.3 192.0.2.4 51110 8080 60 S 123 0 64240 - - - RECEIVE 4";
    // The start of the first line is gone. The next complete record is still readable.
    std::fs::write(&log, format!("0 64240 - - - RECEIVE 4\r\n{classic}\r\n")).unwrap();
    let parsed = rows(&["-f", path]);
    let last = parsed.last().unwrap();
    assert_eq!(last["Line"], 2);
    assert_eq!(last["DestinationPort"], "8080");
    assert_eq!(last["TimeZone"], "Unknown");
    assert!(!problems(last).is_empty());

    let header = "#Version: 1.5\r\n#Software: Microsoft Windows Firewall\r\n";
    std::fs::write(
        &log,
        format!(
            "{header}#Time Format: UTC\r\n#Fields: date time action Extra1\r\n\
             2026-12-25 11:00:00 ALLOW first second\r\n\
             {header}#Fields: date time action\r\n2026-12-25 11:01:00 DROP\r\n\
             {header}#Time Format: Local\r\n{classic}\r\n"
        ),
    )
    .unwrap();
    let parsed = rows(&["-f", path]);
    assert_eq!(parsed[0]["TimeZone"], "UTC");
    assert_eq!(parsed[0]["Details"]["Extra1"], "first");
    assert_eq!(parsed[0]["Details"]["Extra1 (2)"], "second");
    assert_eq!(parsed[1]["TimeZone"], "Unknown");
    assert_eq!(parsed[1]["Time"], "2026-12-25 11:01:00");
    assert_eq!(parsed[2]["TimeZone"], "Local");
    assert_eq!(parsed[2]["ProcessID"], "4");
    assert!(!problems(&parsed[2]).is_empty());
}

#[test]
fn sorted_timeline_preserves_distinct_drops_on_a_nul_split_line() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("pfirewall.log");
    let header = "#Software: Microsoft Windows Firewall\r\n#Time Format: UTC\r\n#Fields: date time action protocol src-ip dst-ip src-port dst-port path\r\n";
    let prefix = "2026-12-25 11:00:00 DROP TCP 192.0.2.3 192.0.2.4 51110";
    let padding = "\0".repeat(70_000);
    let data = format!(
        "{header}{padding}{prefix} 8080 FORWARD{padding}{prefix} 8081 FORWARD\r\n\
         {prefix} 8082 UNKNOWN\r\n"
    );
    std::fs::write(&log, data.as_bytes()).unwrap();
    for kind in ["csv", "json", "jsonl"] {
        let parsed = dir.path().join(format!("parsed.{kind}"));
        let parsed = parsed.to_str().unwrap();
        let result = firewall(&["-f", log.to_str().unwrap(), "-o", parsed, "-t", kind]);
        assert_eq!(result.code, 0, "{}", result.all());
        let out = dir.path().join("timeline.jsonl");
        let result = run(&[
            "super-timeline",
            "-f",
            parsed,
            "--input-artifact",
            "firewall",
            "--computer",
            "HOST1",
            "--sort",
            "--full",
            "--no-compression",
            "-o",
            out.to_str().unwrap(),
            "-t",
            "jsonl",
            "-q",
            "-K",
            "-C",
        ]);
        assert_eq!(result.code, 0, "{}", result.all());
        let mut events: Vec<Value> = std::fs::read_to_string(&out)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        events.sort_by_key(|row| text(row, "Path").to_owned());
        assert_eq!(events.len(), 3, "{kind}: {events:?}");
        for (i, event) in events.iter().enumerate() {
            assert!(text(event, "Path").ends_with(&format!(":{}", 8080 + i)));
            assert_eq!(event["Details"]["TimeRole"], "network_block");
        }
        assert_ne!(events[0]["RecordID"], events[1]["RecordID"]);
        assert_eq!(events[2]["RecordID"], "Line:5:pfirewall.log");
    }
    assert_eq!(std::fs::read(log).unwrap(), data.as_bytes());
}

#[test]
fn auto_parse_saves_the_logs_under_network_activity_and_the_timelines() {
    let dir = tempfile::tempdir().unwrap();
    let evidence = dir.path().join("evidence");
    let firewall_dir = evidence.join("HOST1/C/Windows/System32/LogFiles/Firewall");
    std::fs::create_dir_all(&firewall_dir).unwrap();
    std::fs::create_dir_all(evidence.join("HOST2/C/Windows/System32")).unwrap();
    for name in ["pfirewall.log", "pfirewall.log.old"] {
        std::fs::copy(format!("{ROOT}/windows11/{name}"), firewall_dir.join(name)).unwrap();
    }
    // A log a policy moved and renamed, found by its header.
    let custom = evidence.join("HOST1/C/FirewallLogs");
    std::fs::create_dir_all(&custom).unwrap();
    std::fs::copy(
        format!("{ROOT}/synthetic/custom-path/domainfw.log"),
        custom.join("domainfw.log"),
    )
    .unwrap();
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
        "-K",
        "-q",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert_eq!(hashes(&evidence), before);

    let mut reader =
        csv::Reader::from_path(output.join("HOST1/NetworkActivity/FirewallLogs.csv")).unwrap();
    let header: Vec<String> = reader.headers().unwrap().iter().map(String::from).collect();
    assert_eq!(header[0], "Time");
    let rows: Vec<HashMap<String, String>> = reader
        .records()
        .map(|r| {
            header
                .iter()
                .cloned()
                .zip(r.unwrap().iter().map(String::from))
                .collect()
        })
        .collect();
    assert_eq!(rows.len(), 139 + 168 + 3);
    // Paths below the volume, like the other parsers'.
    assert!(
        rows.iter()
            .any(|row| row["SourceFile"] == "FirewallLogs/domainfw.log")
    );
    assert!(
        rows.iter()
            .any(|row| row["SourceFile"] == "Windows/System32/LogFiles/Firewall/pfirewall.log.old")
    );
    assert!(
        !output
            .join("HOST2/NetworkActivity/FirewallLogs.csv")
            .exists()
    );

    let manifest: Value =
        serde_json::from_str(&std::fs::read_to_string(output.join("manifest.json")).unwrap())
            .unwrap();
    let task = manifest["Tasks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|task| {
            task["Artifact"] == "firewall"
                && task["Purpose"] == "artifact"
                && task["Comp"] == "HOST1"
        })
        .unwrap();
    assert_eq!(task["Category"], "NetworkActivity");
    assert_eq!(task["Status"], "succeeded", "{task}");
    assert_eq!(task["Command"][1], "parse-file");
    assert_eq!(task["Command"][2], "firewall");

    let combined = std::fs::read_to_string(&timeline)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .filter(|record| record["Artifact"] == "firewall")
        .count();
    assert_eq!(combined, 310);

    // super-timeline: the local times need an offset; with one, every line is an event.
    let out = dir.path().join("super.jsonl");
    let timeline_args = |offset: Option<&str>| {
        let mut args = vec![
            "super-timeline".to_owned(),
            "--no-compression".into(),
            "-d".into(),
            output.to_str().unwrap().into(),
            "--artifact".into(),
            "firewall".into(),
            "-o".into(),
            out.to_str().unwrap().into(),
            "-t".into(),
            "jsonl".into(),
            "-C".into(),
            "-K".into(),
            "-q".into(),
        ];
        if let Some(offset) = offset {
            args.extend(["--assume-offset".into(), offset.into()]);
        }
        args
    };
    let events = |args: Vec<String>| -> Vec<Value> {
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let r = run(&args);
        assert_eq!(r.code, 0, "{}", r.all());
        std::fs::read_to_string(&out)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    };
    assert!(events(timeline_args(None)).is_empty());
    let events = events(timeline_args(Some("+09:00")));
    assert_eq!(events.len(), 310);
    let first = events
        .iter()
        .find(|e| e["RecordID"] == "Line:6:Windows/System32/LogFiles/Firewall/pfirewall.log.old")
        .unwrap();
    assert_eq!(
        text(&first["Details"], "TimeBasis"),
        "Assumed offset +09:00"
    );
    assert_eq!(text(&first["Details"], "TimeZone"), "Local");
    assert_eq!(text(&first["Details"], "ProcessID"), "12788");
    assert_eq!(
        text(first, "TimestampType"),
        "Windows Firewall allowed outbound connection"
    );
    assert!(
        text(first, "Timestamp").starts_with("2026-12-26T13:58:22"),
        "{first}"
    );
    assert_eq!(
        text(first, "Path"),
        "UDP 192.0.2.10:54286 -> 192.0.2.8:9999"
    );
    let labels: std::collections::BTreeSet<&str> =
        events.iter().map(|e| text(e, "TimestampType")).collect();
    for label in [
        "Windows Firewall allowed inbound connection",
        "Windows Firewall dropped inbound packet",
        "Windows Firewall could not log every event",
    ] {
        assert!(labels.contains(label), "{label}: {labels:?}");
    }
    let v6 = events
        .iter()
        .find(|e| text(e, "Path").starts_with("TCP [2001:db8::"))
        .unwrap();
    assert!(text(v6, "Path").contains("]:"), "{v6}");
}
