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

//! `parse-file defender-logs` and its `auto-parse` and `super-timeline` integration, checked
//! against what the public logs' lines say (`test_files/defender_logs/`, where the README lists
//! the numbers counted in the text and those Intrinsec's `mplog_parser` reads).

use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::process::Command;

const FIXTURES: &str = "test_files/defender_logs";
const APT: &str = "museum/apt-simulator-vm/Support/MPLog-20220310-113238.log";
const BELKASOFT: &str = "museum/belkasoft-ctf/MPLog-20200801-144809.log";
const SERVER: &str = "museum/server2022-apt-simulator-vm/MPLog-20231017-224350.log";
const WRITTEN: &str = "written/MPLog-20231219-093000.log";
/// Where Defender keeps its logs, below a volume's root.
const SUPPORT: &str = "ProgramData/Microsoft/Windows Defender/Support";
/// The file APT Simulator's detections were for.
const BAT: &str = r"C:\Users\TestUser\Downloads\APTSimulator_pw_apt\APTSimulator\test-sets\command-and-control\wmi-backdoor-c2.bat";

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

fn logs(args: &[&str]) -> Run {
    let mut all = vec!["parse-file", "defender-logs"];
    all.extend(args);
    all.extend(["-K", "-q"]);
    run(&all)
}

/// The records of `-t jsonl` on stdout.
fn rows(args: &[&str]) -> Vec<Value> {
    let mut all = args.to_vec();
    all.extend(["-t", "jsonl"]);
    let r = logs(&all);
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

fn fixture(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(FIXTURES)
        .join(path)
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

/// Each entry type's records of one log.
fn kinds(rows: &[Value], source: &str) -> BTreeMap<String, usize> {
    let mut kinds = BTreeMap::new();
    for row in rows.iter().filter(|row| text(row, "SourceFile") == source) {
        *kinds.entry(text(row, "EntryType").to_owned()).or_default() += 1;
    }
    kinds
}

#[test]
fn every_entry_is_a_record_counted_as_in_the_log_text() {
    let before = hashes(&fixture(""));
    let all = rows(&["-d", FIXTURES]);
    assert_eq!(hashes(&fixture("")), before);
    for row in &all {
        let source = text(row, "SourceFile");
        assert!(
            source.starts_with("museum/") || source.starts_with("written/"),
            "{source}"
        );
        assert!(!source.contains('\\') && !Path::new(source).is_absolute());
        let log = if source.contains("/MPDetection-") {
            "MPDetection"
        } else {
            "MPLog"
        };
        assert_eq!(row["Log"], log);
    }
    // The numbers counted in the text of each log (test_files/defender_logs/README.md).
    let apt = kinds(&all, APT);
    for (kind, n) in [
        ("DetectionEvent", 20),
        ("DetectionAdd", 22),
        ("UnsuccessfulScan", 15),
        ("BlockedFile", 10),
        ("EmsScan", 2),
        ("BmTelemetry", 27),
        ("ResourceScan", 44),
        ("ThreatAction", 12),
        ("Lowfi", 3),
        ("Threat", 2),
    ] {
        assert_eq!(apt.get(kind), Some(&n), "{kind}: {apt:?}");
    }
    let belkasoft = kinds(&all, BELKASOFT);
    for (kind, n) in [
        ("EstimatedImpact", 138),
        ("OriginalFileName", 301),
        ("BmTelemetry", 4),
        ("RtpPerf", 46),
        ("UnsuccessfulScan", 132),
        ("EmsScan", 44),
    ] {
        assert_eq!(belkasoft.get(kind), Some(&n), "{kind}: {belkasoft:?}");
    }
    let server = kinds(&all, SERVER);
    for (kind, n) in [
        ("DetectionEvent", 5),
        ("DetectionAdd", 6),
        ("BmTelemetry", 8),
        ("ResourceScan", 9),
        ("ThreatAction", 1),
    ] {
        assert_eq!(server.get(kind), Some(&n), "{kind}: {server:?}");
    }
    // The detection log's service lines; the empty detection log gives none.
    let detection = kinds(&all, "museum/belkasoft-ctf/MPDetection-20210213-115635.log");
    assert_eq!(detection.values().sum::<usize>(), 18);
    assert!(
        all.iter()
            .all(|row| !text(row, "SourceFile").contains("MPDetection-20220310"))
    );
}

#[test]
fn nothing_the_parser_reads_is_lost() {
    // Every value of every entry is in a column or in Details, under its own label.
    let all = rows(&["-d", FIXTURES]);
    let columns = [
        "ThreatName",
        "Process",
        "ProcessID",
        "Path",
        "CommandLine",
        "SHA1",
        "SHA256",
        "Action",
    ];
    let mut checked = 0;
    let mut commands = 0;
    for source in [APT, BELKASOFT, SERVER, WRITTEN] {
        let log = defender::read_mplog(&std::fs::read(fixture(source)).unwrap());
        assert!(log.problems.is_empty(), "{source}: {:?}", log.problems);
        let records: Vec<&Value> = all
            .iter()
            .filter(|row| text(row, "SourceFile") == source)
            .collect();
        assert_eq!(records.len(), log.entries.len(), "{source}");
        for (entry, record) in log.entries.iter().zip(records) {
            assert_eq!(record["Line"], entry.line, "{source}");
            assert_eq!(record["EntryType"], entry.kind.name());
            let mut values: Vec<&str> = entry.fields.iter().map(|(_, v)| v.as_str()).collect();
            // Target is retained exactly, and also supplies a derived
            // CommandLine for the three detection record types.
            if let Some(target) = entry.get("Target")
                && let Some(command) = target.strip_prefix("CmdLine:")
            {
                let expected = command.split(";internalCmdLine:").next().unwrap();
                assert_eq!(record["CommandLine"], expected);
                assert_eq!(record["Details"]["Target"], target);
                values.push(expected);
                commands += 1;
            }
            values.sort_unstable();
            let mut exported: Vec<&str> = columns
                .iter()
                .filter_map(|column| record[column].as_str())
                .collect();
            for value in record["Details"].as_object().unwrap().values() {
                match value {
                    Value::Array(items) => {
                        exported.extend(items.iter().map(|v| v.as_str().unwrap()))
                    }
                    other => exported.push(other.as_str().unwrap()),
                }
            }
            exported.sort_unstable();
            assert_eq!(exported, values, "{source} line {}", entry.line);
            checked += 1;
        }
    }
    assert_eq!(commands, 6);
    assert_eq!(checked, 194 + 902 + 97 + 23);
}

fn find<'a>(all: &'a [Value], source: &str, line: u64) -> &'a Value {
    all.iter()
        .find(|row| text(row, "SourceFile") == source && row["Line"] == line)
        .unwrap_or_else(|| panic!("{source} line {line}"))
}

#[test]
fn detections_and_commands_have_the_values_their_lines_write() {
    let all = rows(&["-f", &fixture(APT).to_string_lossy()]);
    let name = "MPLog-20220310-113238.log";
    // 2022-03-10T19:49:22.668Z DETECTION_ADD#1 Trojan:BAT/Vigorf.A file:C:\…\wmi-backdoor-c2.bat
    let added = find(&all, name, 856);
    assert_eq!(added["EntryType"], "DetectionAdd");
    assert_eq!(added["Time"], "2022-03-10T19:49:22.668Z");
    assert_eq!(added["TimeZone"], "UTC");
    assert_eq!(added["ThreatName"], "Trojan:BAT/Vigorf.A");
    assert_eq!(added["Path"], BAT);
    // … DETECTION_CLEANEVENT MPSOURCE_REALTIME MP_THREAT_ACTION_QUARANTINE 0x0 Trojan:BAT/Vigorf.A …
    let cleaned = find(&all, name, 1370);
    assert_eq!(cleaned["EntryType"], "DetectionClean");
    assert_eq!(cleaned["Action"], "MP_THREAT_ACTION_QUARANTINE");
    assert_eq!(cleaned["Details"]["Source"], "MPSOURCE_REALTIME");
    assert_eq!(cleaned["Details"]["Hr"], "0x0");
    // command line reported as threat: C:\Users\Public\procdump64.exe(… -ma lsass.exe …)
    let threat = find(&all, name, 2025);
    assert_eq!(threat["EntryType"], "Threat");
    assert_eq!(
        threat["CommandLine"],
        r"C:\Users\Public\procdump64.exe(C:\Users\Public\procdump64.exe -accepteula -ma lsass.exe C:\TMP\somethingwindows.dmp)"
    );
    let lowfi = find(&all, name, 3056);
    assert_eq!(
        lowfi["CommandLine"],
        r"C:\Windows\System32\at.exe(at 13:00 C:\TMP\mim.exe sekurlsa::LogonPasswords > C:\TMP\o.txt)"
    );
    // Issuing SDN query for \Device\HarddiskVolume3\TMP\nc.ps1 (…) (sha1=…, sha2=…)
    let sdn = find(&all, name, 1876);
    assert_eq!(sdn["EntryType"], "SdnQuery");
    assert_eq!(sdn["Path"], r"\Device\HarddiskVolume3\TMP\nc.ps1");
    assert_eq!(sdn["SHA1"], "753e0f490067dd0c080a6017918f8cbc3973a991");
    assert_eq!(
        sdn["SHA256"],
        "b3648d0b7c3648713653e46a274b6c9cebe0b3982b5966d79d384a742df4a9b4"
    );
    // A behavior monitoring block is dated by its process's creation (a FILETIME,
    // 132914036645296064), and keeps the local creation time Defender wrote beside it.
    let telemetry = find(&all, name, 186);
    assert_eq!(telemetry["EntryType"], "BmTelemetry");
    assert_eq!(telemetry["Time"], "2022-03-10T16:34:24.5296064Z");
    assert_eq!(telemetry["Process"], r"C:\Windows\System32\cmd.exe");
    assert_eq!(telemetry["ProcessID"], "6384");
    assert_eq!(
        telemetry["SHA256"],
        "B99D61D874728EDC0918CA0EB10EAB93D381E7367E377406E65963366C874450"
    );
    assert_eq!(
        telemetry["Details"]["TelemetryName"],
        "Behavior:Win32/ConsoleDrop.B"
    );
    assert_eq!(telemetry["Details"]["CreationTime"], "03-10-2022 11:34:24");
    // A resource scan block writes local time (UTC−5 here: the scan's detection event is at
    // 19:49:22.667Z), without an offset.
    let scan = find(&all, name, 834);
    assert_eq!(scan["EntryType"], "ResourceScan");
    assert_eq!(scan["Time"], "2022-03-10 14:49:22");
    assert_eq!(scan["TimeZone"], "Local");
    assert_eq!(scan["ThreatName"], "Trojan:BAT/Vigorf.A");
    assert_eq!(scan["Path"], BAT);
    // The block names the file twice: the resource to scan and the one found.
    assert_eq!(scan["Details"]["Resource Path"], BAT);
    assert_eq!(
        scan["Details"]["Resource Schema"],
        serde_json::json!(["file", "file"])
    );
    // A threat action block: what was done, to which file, with its SHA-1.
    let action = find(&all, name, 1376);
    assert_eq!(action["EntryType"], "ThreatAction");
    assert_eq!(action["TimeZone"], "Local");
    assert_eq!(action["Action"], "quarantine");
    assert_eq!(action["SHA1"], "04EB5E6E14A9586363A8F76AB344EBC4AA9A0EBD");
    assert_eq!(action["Details"]["File owner"], r"DESKTOP-TMKU40H\TestUser");
}

#[test]
fn the_written_log_gives_the_entries_the_museum_logs_lack() {
    let all = rows(&["-f", &fixture(WRITTEN).to_string_lossy()]);
    let name = "MPLog-20231219-093000.log";
    let caching = find(&all, name, 58);
    assert_eq!(caching["EntryType"], "FilterCachingDisabled");
    assert_eq!(
        caching["Path"],
        r"\Device\HarddiskVolume3\Users\alice\Documents\PsExec.exe"
    );
    let ems = find(&all, name, 64);
    assert_eq!(ems["EntryType"], "EmsDetection");
    assert_eq!(ems["ThreatName"], "HackTool:Win64/Example.A!!Example.A64");
    assert_eq!(ems["ProcessID"], "6108");
    // `11:40:00.000+02:00` is written with an offset: made UTC.
    let exclusion = find(&all, name, 65);
    assert_eq!(exclusion["EntryType"], "Exclusion");
    assert_eq!(exclusion["Time"], "2023-12-19T09:40:00.000Z");
    assert_eq!(exclusion["Path"], r"C:\Tools\");
    assert_eq!(
        exclusion["Details"]["DevicePath"],
        r"\Device\HarddiskVolume3\Tools\"
    );
}

#[test]
fn csv_and_json_hold_the_same_values() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("logs.csv");
    let r = logs(&["-d", FIXTURES, "-o", out.to_str().unwrap()]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(
        r.stdout
            .contains("Logs parsed: 5 (MPDetection: 1, MPLog: 4)"),
        "{}",
        r.stdout
    );
    assert!(
        r.all().contains("MPDetection-20220310-113238.log: empty"),
        "{}",
        r.all()
    );
    let (header, csv) = csv_rows(&out);
    assert_eq!(
        header,
        [
            "Time",
            "TimeZone",
            "Log",
            "EntryType",
            "ThreatName",
            "Process",
            "ProcessID",
            "Path",
            "CommandLine",
            "SHA1",
            "SHA256",
            "Action",
            "Details",
            "SourceFile",
            "Line",
            "Problems",
        ]
    );
    let json = rows(&["-d", FIXTURES]);
    assert_eq!(csv.len(), json.len());
    for (row, record) in csv.iter().zip(&json) {
        for column in &header {
            match column.as_str() {
                "Details" => {
                    // `Label: value` in the order written; repeated labels in JSON arrays.
                    let details = record["Details"].as_object().unwrap();
                    for (label, value) in details {
                        let values: Vec<&str> = match value {
                            Value::Array(items) => {
                                items.iter().map(|v| v.as_str().unwrap()).collect()
                            }
                            other => vec![other.as_str().unwrap()],
                        };
                        for value in values {
                            assert!(
                                row["Details"].contains(&format!("{label}: {value}")),
                                "{label}: {value} not in {}",
                                row["Details"]
                            );
                        }
                    }
                }
                "Line" => assert_eq!(row["Line"], record["Line"].to_string()),
                "Problems" => assert_eq!(row["Problems"], ""),
                _ => assert_eq!(row[column], text(record, column), "{column}"),
            }
        }
    }
}

#[test]
fn damaged_and_unrelated_inputs_are_reported() {
    let dir = tempfile::tempdir().unwrap();
    let support = dir.path().join("Support");
    std::fs::create_dir(&support).unwrap();
    // A block cut short by the end of the file, in UTF-16 with an odd last byte.
    let mut cut: Vec<u8> = vec![0xFF, 0xFE];
    for unit in "BEGIN BM telemetry\r\nGUID:{1}\r\nProcessID:4\r\n".encode_utf16() {
        cut.extend(unit.to_le_bytes());
    }
    cut.push(b'x');
    std::fs::write(support.join("MPLog-20240101-000000.log"), &cut).unwrap();
    std::fs::write(
        support.join("MPDetection-20240101-000000.log"),
        [0xFF, 0xFE],
    )
    .unwrap();
    std::fs::write(support.join("MpCmdRun.log"), "not read").unwrap();
    let all = rows(&["-d", dir.path().to_str().unwrap()]);
    assert_eq!(all.len(), 1);
    let problems: Vec<&str> = all[0]["Problems"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p.as_str().unwrap())
        .collect();
    assert_eq!(problems.len(), 2, "{problems:?}");
    assert!(problems[0].starts_with("line 1: BmTelemetry without its end"));
    assert!(problems[1].contains("odd byte"));
    assert_eq!(all[0]["ProcessID"], "4");

    // A file that isn't one of the two logs is refused by name.
    let r = logs(&["-f", support.join("MpCmdRun.log").to_str().unwrap()]);
    assert_eq!(r.code, 1);
    assert!(r.all().contains("Not a Defender log"), "{}", r.all());
    // A folder without them.
    std::fs::remove_file(support.join("MPLog-20240101-000000.log")).unwrap();
    std::fs::remove_file(support.join("MPDetection-20240101-000000.log")).unwrap();
    let r = logs(&["-d", dir.path().to_str().unwrap()]);
    assert_eq!(r.code, 1);
    assert!(r.all().contains("No Defender logs"), "{}", r.all());
}

#[test]
fn help_names_the_command_and_its_options() {
    let r = run(&["parse-file", "defender-logs", "-h"]);
    assert_eq!(r.code, 0, "{}", r.all());
    for needle in [
        "juntei parse-file defender-logs <INPUT> [OPTIONS]",
        "MPLog-*.log",
        "--directory <DIR>",
        "--file <FILE>",
        "--output <FILE>",
        "--output-type <TYPE>",
        "--clobber",
    ] {
        assert!(r.stdout.contains(needle), "{needle}: {}", r.stdout);
    }
}

/// HOST1 with the APT Simulator VM's logs where Defender keeps them, and HOST2 with only an empty detection log.
fn evidence(root: &Path) -> PathBuf {
    let evidence = root.join("evidence");
    for host in ["HOST1", "HOST2"] {
        std::fs::create_dir_all(evidence.join(host).join("C/Windows/System32")).unwrap();
    }
    let empty = evidence.join("HOST2/C").join(SUPPORT);
    std::fs::create_dir_all(&empty).unwrap();
    std::fs::write(empty.join("MPDetection-20220101-120000.log"), [0xff, 0xfe]).unwrap();
    let support = evidence.join("HOST1/C").join(SUPPORT);
    std::fs::create_dir_all(&support).unwrap();
    for name in [
        "MPLog-20220310-113238.log",
        "MPDetection-20220310-113238.log",
    ] {
        std::fs::copy(
            fixture("museum/apt-simulator-vm/Support").join(name),
            support.join(name),
        )
        .unwrap();
    }
    evidence
}

#[test]
fn auto_parse_saves_the_logs_under_security_products_and_the_timelines() {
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
        "-05:00",
        "-K",
        "-q",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert_eq!(hashes(&evidence), before);

    let (header, rows) = csv_rows(&output.join("HOST1/SecurityProducts/DefenderLogs.csv"));
    assert_eq!(header[0], "Time");
    assert_eq!(rows.len(), 194);
    for row in &rows {
        assert!(
            row["SourceFile"].starts_with(SUPPORT),
            "{}",
            row["SourceFile"]
        );
    }
    // UTC times in the output timezone; local times are left as written, and agree with them.
    let added = rows
        .iter()
        .find(|row| row["EntryType"] == "DetectionAdd" && row["Line"] == "856")
        .unwrap();
    assert_eq!(added["Time"], "2022-03-10T14:49:22.668-05:00");
    let scan = rows
        .iter()
        .find(|row| row["EntryType"] == "ResourceScan" && row["Line"] == "834")
        .unwrap();
    assert_eq!(
        (scan["Time"].as_str(), scan["TimeZone"].as_str()),
        ("2022-03-10 14:49:22", "Local")
    );
    assert!(
        !output
            .join("HOST2/SecurityProducts/DefenderLogs.csv")
            .exists()
    );

    let manifest: Value =
        serde_json::from_str(&std::fs::read_to_string(output.join("manifest.json")).unwrap())
            .unwrap();
    let artifact: Vec<&Value> = manifest["Tasks"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|task| task["Artifact"] == "defender-logs" && task["Purpose"] == "artifact")
        .collect();
    assert_eq!(artifact.len(), 2);
    for task in &artifact {
        assert_eq!(task["Category"], "SecurityProducts");
        let command: Vec<&str> = task["Command"]
            .as_array()
            .unwrap()
            .iter()
            .map(|arg| arg.as_str().unwrap())
            .collect();
        assert_eq!(command[1..4], ["parse-file", "defender-logs", "-d"]);
        if task["Comp"] == "HOST2" {
            assert_eq!(task["Status"], "skipped");
        } else {
            assert_eq!(task["Status"], "succeeded", "{task}");
        }
    }

    // The combined timeline has every record, with its computer.
    let combined: Vec<Value> = std::fs::read_to_string(&timeline)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .filter(|record: &Value| record["Artifact"] == "defender-logs")
        .collect();
    assert_eq!(combined.len(), 194);
    assert!(combined.iter().all(|record| record["Comp"] == "HOST1"));

    // No output names where the evidence or the output is.
    for path in hashes(&output).into_keys() {
        let content = String::from_utf8_lossy(&std::fs::read(&path).unwrap()).into_owned();
        let root = dir.path().to_string_lossy().into_owned();
        assert!(!content.contains(&root), "{} names {root}", path.display());
    }

    // super-timeline: each timed entry is an event. The blocks' local times need an offset.
    let mut events = Vec::new();
    for extra in [None, Some(["--assume-offset", "-05:00"])] {
        let out = dir.path().join("super.jsonl");
        let mut args = vec![
            "super-timeline",
            "--no-compression",
            "-d",
            output.to_str().unwrap(),
            "--artifact",
            "defender-logs",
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
            assert_eq!(event["Artifact"], "defender-logs");
            *types
                .entry(text(event, "TimestampType").to_owned())
                .or_default() += 1;
        }
        types
    };
    let (plain, assumed) = (types(&events[0]), types(&events[1]));
    assert_eq!(plain["Defender detection added"], 22);
    assert_eq!(plain["Process created (Defender behavior monitoring)"], 27);
    assert!(
        !plain.contains_key("Defender resource scan start"),
        "{plain:?}"
    );
    assert_eq!(assumed["Defender resource scan start"], 44);
    assert_eq!(assumed["Defender threat actions start"], 12);
    let timed = rows.iter().filter(|row| !row["Time"].is_empty()).count();
    assert_eq!(events[1].len(), timed);
    // The scan's local start, with the offset assumed, is its detection's UTC second.
    let scan = events[1]
        .iter()
        .find(|e| e["TimestampType"] == "Defender resource scan start")
        .unwrap();
    assert_eq!(text(scan, "Timestamp"), "2022-03-10T19:49:22.000000000Z");
}

#[test]
fn filenames_and_empty_logs_do_not_count_as_parsed() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let path = root.join("MPLog-20250101-000000.log");
    std::fs::write(
        &path,
        "Windows Defender Log, (c) 2006\r\n[Mon Jan 01 2024 00:00:00] Starting",
    )
    .unwrap();
    std::fs::write(root.join("MPDetection-20250101-000000.log"), [0xff, 0xfe]).unwrap();
    let r = logs(&["-d", root.to_str().unwrap()]);
    assert_eq!(r.code, 1, "{}", r.all());
    assert!(r.all().contains("Logs parsed: 0"), "{}", r.all());
    assert!(
        r.all()
            .contains("No supported Defender log entries were found"),
        "{}",
        r.all()
    );
    let saved = root.join("report.csv");
    std::fs::write(&saved, b"existing report").unwrap();
    let failed = logs(&[
        "-f",
        path.to_str().unwrap(),
        "-C",
        "-o",
        saved.to_str().unwrap(),
    ]);
    assert_eq!(failed.code, 1);
    assert_eq!(std::fs::read(&saved).unwrap(), b"existing report");
    let sample = root.join("MPLog-20250102-000000.log");
    std::fs::write(sample, concat!(
        "2025-01-02T03:04:05Z DETECTIONEVENT MPSOURCE_SYSTEM Test CmdLine:example.exe a;b;internalCmdLine:extra;\n",
        "2025-01-02T03:04:06Z DETECTION_ADD#1 Test internalCmdLine:extra;\n",
        "2025-01-02T03:04:07Z DETECTION_ADD#1 Test file:C:\\example.exe;\n"
    )).unwrap();
    let rows = rows(&["-d", root.to_str().unwrap()]);
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0]["CommandLine"], "example.exe a;b");
    assert_eq!(
        rows[0]["Details"]["Target"],
        "CmdLine:example.exe a;b;internalCmdLine:extra"
    );
    assert!(rows[1]["CommandLine"].is_null() && rows[2]["CommandLine"].is_null());
    assert_eq!(rows[1]["Details"]["Target"], "internalCmdLine:extra");
    let out = logs(&["-d", root.to_str().unwrap()]);
    assert_eq!(out.code, 0, "{}", out.all());
    assert!(
        out.all().contains("Logs parsed: 1 (MPLog: 1)"),
        "{}",
        out.all()
    );
}
