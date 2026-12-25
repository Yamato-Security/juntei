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

//! `parse-file pca` and its `auto-parse` and `super-timeline` integration, checked against what
//! other tools read from the same public files (`test_files/pca/`): Andrew Rathbun's PCAParser
//! for DFIRArtifactMuseum's logs, plaso's PCA parsers for plaso's.

use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::process::Command;

const FIXTURES: &str = "test_files/pca";
const SYNTHETIC: &str = "synthetic/C/Windows/appcompat/pca";
/// Where Windows keeps the logs, below a volume's root.
const PCA_DIR: &str = "Windows/appcompat/pca";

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

fn pca(args: &[&str]) -> Run {
    let mut all = vec!["parse-file", "pca"];
    all.extend(args);
    all.extend(["-K", "-q"]);
    run(&all)
}

/// The records of `-t jsonl` on stdout.
fn rows(args: &[&str]) -> Vec<Value> {
    let mut all = args.to_vec();
    all.extend(["-t", "jsonl"]);
    let r = pca(&all);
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

/// `Time` as the log writes it: `2022-12-28 16:06:24.212`.
fn written(row: &Value) -> String {
    text(row, "Time")
        .trim_end_matches('Z')
        .replacen('T', " ", 1)
}

#[test]
fn museum_logs_give_pcaparsers_rows_field_for_field() {
    let before = hashes(&fixture(""));
    let all = rows(&["-d", &fixture("museum").to_string_lossy()]);
    assert_eq!(hashes(&fixture("")), before);
    let mut compared = 0;
    for (log, columns) in [
        (
            "PcaAppLaunchDic",
            &[("ExecutablePath", "Path"), ("Runtime", "Time")][..],
        ),
        (
            "PcaGeneralDb0",
            &[
                ("Runtime", "Time"),
                ("RunStatus", "RecordType"),
                ("ExecutablePath", "Path"),
                ("FileDescription", "Description"),
                ("SoftwareVendor", "Vendor"),
                ("FileVersion", "Version"),
                ("ProgramId", "ProgramID"),
                ("ExitcodeValue", "Message"),
            ][..],
        ),
        (
            "PcaGeneralDb1",
            &[
                ("Runtime", "Time"),
                ("RunStatus", "RecordType"),
                ("ExecutablePath", "Path"),
                ("FileDescription", "Description"),
                ("SoftwareVendor", "Vendor"),
                ("FileVersion", "Version"),
                ("ProgramId", "ProgramID"),
                ("ExitcodeValue", "Message"),
            ][..],
        ),
    ] {
        let (_, expected) = csv_rows(&fixture(&format!("museum/pcaparser/{log}.csv")));
        let records: Vec<&Value> = all.iter().filter(|row| row["Log"] == log).collect();
        assert_eq!(records.len(), expected.len(), "{log}");
        for (want, got) in expected.iter().zip(records) {
            assert_eq!(got["SourceFile"], format!("{log}.txt"));
            assert_eq!(got["TimeZone"], "UTC");
            assert!(got["Problems"].as_array().unwrap().is_empty(), "{got}");
            for (theirs, ours) in columns {
                let value = if *ours == "Time" {
                    written(got)
                } else {
                    text(got, ours).to_owned()
                };
                assert_eq!(value, want[*theirs], "{log} {ours}");
            }
            compared += 1;
        }
    }
    assert_eq!(compared, 55 + 51 + 125);
}

#[test]
fn the_databases_share_the_launch_dictionarys_clock() {
    // MusicBee's launch and the PCA resolve record its launch caused, 232 ms apart.
    let all = rows(&["-d", &fixture("museum").to_string_lossy()]);
    let launch = all
        .iter()
        .find(|row| row["Path"] == r"K:\MusicBee\MusicBee.exe")
        .unwrap();
    assert_eq!(launch["EventType"], "LastLaunch");
    assert_eq!(launch["Time"], "2022-12-28T16:07:48.304Z");
    let resolve = all
        .iter()
        .find(|row| row["Path"] == r"\musicbee\musicbee.exe")
        .unwrap();
    assert_eq!(resolve["EventType"], "PcaResolve");
    assert_eq!(resolve["RecordType"], "3");
    assert_eq!(resolve["Time"], "2022-12-28T16:07:48.536Z");
    assert_eq!(
        resolve["Message"],
        "PCA resolve is called, resolver name: DetectorShim_KernelDriver, result: 0"
    );
    // Abnormal exits name their exit codes.
    let exits = all
        .iter()
        .filter(|row| row["EventType"] == "AbnormalExit")
        .count();
    assert_eq!(exits, 172);
    assert!(
        all.iter()
            .filter(|row| row["EventType"] == "AbnormalExit")
            .all(|row| {
                text(row, "Message")
                    == format!("Abnormal process exit with code {}", text(row, "ExitCode"))
            })
    );
}

#[test]
fn plaso_files_give_plasos_values() {
    // tests/parsers/winpca.py: 3 general database entries and 4 launch dictionary entries.
    let db = rows(&["-f", &fixture("plaso/PcaGeneralDb0.txt").to_string_lossy()]);
    assert_eq!(db.len(), 3);
    let first = &db[0];
    assert_eq!(first["Description"], "microsoft teams updater");
    assert_eq!(
        first["Path"],
        r"%programfiles%\windowsapps\microsoftteams_22287.702.1670.9453_x64__8wekyb3d8bbwe\msteamsupdate.exe"
    );
    assert_eq!(first["Message"], "Abnormal process exit with code 0x4c7");
    assert_eq!(first["ExitCode"], "0x4c7");
    assert_eq!(first["Time"], "2022-11-14T23:37:11.789Z");
    assert_eq!(
        first["ProgramID"],
        "0006132687b1e64961e910ee21d4352afe0800000904"
    );
    assert_eq!(first["RecordType"], "2");
    assert_eq!(first["Vendor"], "microsoft corporation");
    assert_eq!(first["Version"], "22287.702.1670.9453");

    let launches = rows(&[
        "-f",
        &fixture("plaso/PcaAppLaunchDic.txt").to_string_lossy(),
    ]);
    assert_eq!(launches.len(), 4);
    assert_eq!(
        launches[0]["Path"],
        r"C:\Program Files\WindowsApps\MicrosoftTeams_22287.702.1670.9453_x64__8wekyb3d8bbwe\msteams.exe"
    );
    assert_eq!(launches[0]["Time"], "2022-11-15T00:02:08.476Z");
}

#[test]
fn ansi_text_cut_lines_and_every_record_type_are_read() {
    let r = pca(&["-d", &fixture(SYNTHETIC).to_string_lossy(), "-t", "jsonl"]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(
        r.stderr.contains("PcaGeneralDb1.txt: empty"),
        "{}",
        r.stderr
    );
    let all: Vec<Value> = r
        .stdout
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(all.len(), 10);
    // CP-1252: 0xE9 is é. The path's user is the folder below Users.
    assert_eq!(all[0]["Path"], r"C:\Users\alice\Downloads\café-setup.exe");
    assert_eq!(all[0]["PathUser"], "alice");
    assert_eq!(all[0]["Time"], "2024-03-05T09:12:44.120Z");
    // A line Windows cut at a character outside CP-1252 keeps its partial path.
    assert_eq!(all[1]["Path"], r"C:\Users\alice\Downloads\report-");
    assert!(all[1]["Time"].is_null());
    assert!(
        all[1]["Problems"][0]
            .as_str()
            .unwrap()
            .starts_with("No time")
    );
    assert_eq!(all[3]["Problems"][0], "Not a time: 2024-02-30 10:00:00.000");
    // UTF-16LE with CRLF: one record per type.
    let events: Vec<&str> = all[4..].iter().map(|row| text(row, "EventType")).collect();
    assert_eq!(
        events,
        [
            "InstallerFailed",
            "DriverBlocked",
            "AbnormalExit",
            "PcaResolve",
            "Other",
            "AbnormalExit"
        ]
    );
    assert_eq!(all[5]["Message"], "BlockReasonHvci");
    assert_eq!(all[6]["ExitCode"], "0xc0000005");
    // The database replaced the user name: no user is named.
    assert!(all[6]["PathUser"].is_null());
    assert_eq!(all[8]["RecordType"], "4");
    assert_eq!(
        all[9]["Problems"][0],
        "3 of 8 fields: the line is cut short"
    );
    assert_eq!(all[9]["Line"], 6);
}

#[test]
fn csv_and_json_hold_the_same_values() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("pca.csv");
    let r = pca(&["-d", FIXTURES, "-o", out.to_str().unwrap()]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(
        r.stdout
            .contains("Logs parsed: 7 (PcaAppLaunchDic: 3, PcaGeneralDb: 4)"),
        "{}",
        r.stdout
    );
    let (header, csv) = csv_rows(&out);
    assert_eq!(
        header,
        [
            "Time",
            "TimeZone",
            "Log",
            "EventType",
            "RecordType",
            "Path",
            "PathUser",
            "Description",
            "Vendor",
            "Version",
            "ProgramID",
            "ExitCode",
            "Message",
            "SourceFile",
            "Line",
            "Problems",
        ]
    );
    let json = rows(&["-d", FIXTURES]);
    assert_eq!(csv.len(), json.len());
    assert_eq!(csv.len(), 231 + 7 + 10);
    for (row, record) in csv.iter().zip(&json) {
        for column in &header {
            match column.as_str() {
                "Line" => assert_eq!(row["Line"], record["Line"].to_string()),
                "Problems" => {
                    let problems: Vec<&str> = record["Problems"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|p| p.as_str().unwrap())
                        .collect();
                    assert_eq!(row["Problems"], problems.join("; "));
                }
                _ => assert_eq!(row[column], text(record, column), "{column}"),
            }
        }
        assert!(!row["SourceFile"].contains('\\') && !Path::new(&row["SourceFile"]).is_absolute());
    }
}

#[test]
fn other_files_are_refused() {
    let dir = tempfile::tempdir().unwrap();
    let other = dir.path().join("PcaGeneralDic.txt");
    std::fs::write(&other, "not read").unwrap();
    let r = pca(&["-f", other.to_str().unwrap()]);
    assert_eq!(r.code, 1);
    assert!(r.all().contains("Not a PCA log"), "{}", r.all());
    let r = pca(&["-d", dir.path().to_str().unwrap()]);
    assert_eq!(r.code, 1);
    assert!(r.all().contains("No PCA logs"), "{}", r.all());
    // A file with the name but none of the format.
    let wrong = dir.path().join("PcaAppLaunchDic.txt");
    std::fs::write(&wrong, "just text\r\n").unwrap();
    let r = pca(&["-f", wrong.to_str().unwrap()]);
    assert_eq!(r.code, 1);
    assert!(r.all().contains("no line is in the format"), "{}", r.all());
}

#[test]
fn help_names_the_command_and_its_options() {
    let r = run(&["parse-file", "pca", "-h"]);
    assert_eq!(r.code, 0, "{}", r.all());
    for needle in [
        "juntei parse-file pca <INPUT> [OPTIONS]",
        "PcaAppLaunchDic.txt",
        "--directory <DIR>",
        "--file <FILE>",
        "--output <FILE>",
        "--output-type <TYPE>",
        "--clobber",
    ] {
        assert!(r.stdout.contains(needle), "{needle}: {}", r.stdout);
    }
}

#[test]
fn auto_parse_saves_the_logs_under_process_execution_and_the_timelines() {
    let dir = tempfile::tempdir().unwrap();
    let evidence = dir.path().join("evidence");
    for host in ["HOST1", "HOST2"] {
        std::fs::create_dir_all(evidence.join(host).join("C/Windows/System32")).unwrap();
    }
    let empty = evidence.join("HOST2/C").join(PCA_DIR);
    std::fs::create_dir_all(&empty).unwrap();
    std::fs::write(empty.join("PcaGeneralDb1.txt"), []).unwrap();
    let target = evidence.join("HOST1/C").join(PCA_DIR);
    std::fs::create_dir_all(&target).unwrap();
    for name in [
        "PcaAppLaunchDic.txt",
        "PcaGeneralDb0.txt",
        "PcaGeneralDb1.txt",
    ] {
        std::fs::copy(fixture("museum").join(name), target.join(name)).unwrap();
    }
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

    let (header, rows) = csv_rows(&output.join("HOST1/ProcessExecution/PCA.csv"));
    assert_eq!(header[0], "Time");
    assert_eq!(rows.len(), 231);
    for row in &rows {
        assert!(
            row["SourceFile"].starts_with(PCA_DIR),
            "{}",
            row["SourceFile"]
        );
    }
    // UTC times in the output timezone.
    let launch = rows
        .iter()
        .find(|row| row["Path"] == r"K:\MusicBee\MusicBee.exe")
        .unwrap();
    assert_eq!(launch["Time"], "2022-12-29T01:07:48.304+09:00");
    assert!(!output.join("HOST2/ProcessExecution/PCA.csv").exists());

    let manifest: Value =
        serde_json::from_str(&std::fs::read_to_string(output.join("manifest.json")).unwrap())
            .unwrap();
    let artifact: Vec<&Value> = manifest["Tasks"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|task| task["Artifact"] == "pca" && task["Purpose"] == "artifact")
        .collect();
    assert_eq!(artifact.len(), 2);
    for task in &artifact {
        assert_eq!(task["Category"], "ProcessExecution");
        let command: Vec<&str> = task["Command"]
            .as_array()
            .unwrap()
            .iter()
            .map(|arg| arg.as_str().unwrap())
            .collect();
        assert_eq!(command[1..4], ["parse-file", "pca", "-d"]);
        if task["Comp"] == "HOST2" {
            assert_eq!(task["Status"], "skipped");
        } else {
            assert_eq!(task["Status"], "succeeded", "{task}");
        }
    }

    let combined: Vec<Value> = std::fs::read_to_string(&timeline)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .filter(|record: &Value| record["Artifact"] == "pca")
        .collect();
    assert_eq!(combined.len(), 231);
    assert!(combined.iter().all(|record| record["Comp"] == "HOST1"));

    for path in hashes(&output).into_keys() {
        let content = String::from_utf8_lossy(&std::fs::read(&path).unwrap()).into_owned();
        let root = dir.path().to_string_lossy().into_owned();
        assert!(!content.contains(&root), "{} names {root}", path.display());
    }

    // super-timeline: one event per record, at its UTC time.
    let out = dir.path().join("super.jsonl");
    let r = run(&[
        "super-timeline",
        "--no-compression",
        "-d",
        output.to_str().unwrap(),
        "--artifact",
        "pca",
        "-o",
        out.to_str().unwrap(),
        "-t",
        "jsonl",
        "-C",
        "-K",
        "-q",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    let events: Vec<Value> = std::fs::read_to_string(&out)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let mut types: BTreeMap<String, usize> = BTreeMap::new();
    for event in &events {
        assert_eq!(event["Artifact"], "pca");
        *types
            .entry(text(event, "TimestampType").to_owned())
            .or_default() += 1;
    }
    assert_eq!(types["PCA last launch"], 55);
    assert_eq!(types["PCA abnormal process exit"], 172);
    assert_eq!(types["PCA resolve called"], 4);
    let resolve = events
        .iter()
        .find(|e| {
            e["TimestampType"] == "PCA resolve called" && e["Path"] == r"\musicbee\musicbee.exe"
        })
        .unwrap();
    assert_eq!(text(resolve, "Timestamp"), "2022-12-28T16:07:48.536000000Z");
}

#[test]
fn damaged_only_logs_retain_paths_without_inventing_execution_times() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("PcaAppLaunchDic.txt");
    let parsed = |path: &Path| rows(&["-f", path.to_str().unwrap()]);
    // No second, healthy entry should be needed to retain a partial path.
    std::fs::write(&file, r"C:\Users\Alice\Downloads\report-").unwrap();
    let row = &parsed(&file)[0];
    assert!(row["Time"].is_null());
    assert_eq!(row["PathUser"], "Alice");
    assert_eq!(row["Path"], r"C:\Users\Alice\Downloads\report-");
    std::fs::write(
        &file,
        concat!(
            "C:\\Users\\x\\test.exe|2025-02-29 12:00:00.100\n",
            "D:\\data\\users\\support\\test.exe|2024-01-01 00:00:00.\n",
            "C:\\a.exe|2024-01-01 00:00:0\n",
            "C:\\b.exe|2024-01-01 00:00:60\n",
            "|2024-01-01 00:00:00.000\n",
            "C:\\path|extra|2024-01-01 00:00:00.000\n",
        ),
    )
    .unwrap();
    let rows = parsed(&file);
    assert_eq!(rows.len(), 6);
    assert_eq!(rows[0]["PathUser"], "x");
    assert!(rows[1]["PathUser"].is_null());
    for row in rows {
        assert!(row["Time"].is_null() && row["TimeZone"].is_null(), "{row}");
        assert!(!row["Problems"].as_array().unwrap().is_empty());
    }
    let db = dir.path().join("PcaGeneralDb0.txt");
    std::fs::write(&db,concat!(
        "2025-02-29 00:00:00.000|2|\\users\\XXXX\\test.exe|||||Abnormal process exit with code 0x2\n",
        "2024-02-29 00:00:00.000\n"
    )).unwrap();
    let rows = parsed(&db);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["ExitCode"], "0x2");
    assert!(rows[0]["PathUser"].is_null());
    assert!(rows.iter().all(|r| r["Time"].is_null()));
}

#[test]
fn latest_launch_orders_different_precisions_and_empty_logs_leave_prior_output_alone() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("PcaAppLaunchDic.txt");
    let saved = dir.path().join("report.csv");
    std::fs::write(&saved, b"existing report").unwrap();
    std::fs::write(&file, []).unwrap();
    let r = pca(&[
        "-f",
        file.to_str().unwrap(),
        "-o",
        saved.to_str().unwrap(),
        "-C",
    ]);
    assert_eq!(r.code, 1);
    assert_eq!(std::fs::read(&saved).unwrap(), b"existing report");
    std::fs::write(
        &file,
        concat!(
            "C:\\late.exe|2024-01-01 11:11:11.900\n",
            "C:\\late.exe|2024-01-01 11:11:11\n",
            "C:\\early.exe|2024-01-01 11:11:11\n",
        ),
    )
    .unwrap();
    let r = pca(&["-f", file.to_str().unwrap()]);
    assert_eq!(r.code, 0, "{}", r.all());
    let late = r.stdout.find("2024-01-01T11:11:11.900Z").unwrap();
    let early = r.stdout.find("2024-01-01T11:11:11Z").unwrap();
    assert!(late < early, "{}", r.stdout);
}

#[test]
fn launch_dictionary_retains_native_windows_paths_and_fractional_precision() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("PcaAppLaunchDic.txt");
    let paths = [
        (r"\??\C:\Users\A\run.exe", Some("A")),
        (r"\Device\HarddiskVolume4\Users\B\run.exe", None),
        (r"\\server\Users\C\run.exe", None),
        (r"\\?\D:\Users\D\run.exe", Some("D")),
    ];
    for (path, user) in paths {
        std::fs::write(&file, format!("{path}|2024-02-29 10:59:00.0012000\n")).unwrap();
        let row = &rows(&["-f", file.to_str().unwrap()])[0];
        assert_eq!(row["Time"], "2024-02-29T10:59:00.0012000Z");
        assert_eq!(row["Path"], path);
        assert_eq!(row["PathUser"].as_str(), user);
    }
}
