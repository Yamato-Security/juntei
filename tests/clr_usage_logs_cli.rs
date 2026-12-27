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

//! `parse-file clr-usage-logs` and its `auto-parse` and `super-timeline` integration, on the logs
//! of `test_files/clr_usage_logs/`: logs the .NET Framework 4 runtime wrote on a Windows 11 lab
//! VM (sanitized) and the synthetic logs `make_synthetic.py` writes.

use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::process::Command;

const ROOT: &str = "test_files/clr_usage_logs";
const VM: &str = "test_files/clr_usage_logs/windows11/C";
const LOGS: &str = "Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs";
const SYNTHETIC: &str = "test_files/clr_usage_logs/synthetic/C/Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs";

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

fn clr(args: &[&str]) -> Run {
    let mut all = vec!["parse-file", "clr-usage-logs"];
    all.extend(args);
    all.extend(["-K", "-q"]);
    run(&all)
}

/// The records of `-t jsonl` on stdout.
fn rows(args: &[&str]) -> Vec<Value> {
    let mut all = args.to_vec();
    all.extend(["-t", "jsonl"]);
    let r = clr(&all);
    assert_eq!(r.code, 0, "{}", r.all());
    r.stdout
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

fn row(path: &str) -> Value {
    let mut found = rows(&["-f", path]);
    assert_eq!(found.len(), 1);
    found.remove(0)
}

fn text<'a>(row: &'a Value, field: &str) -> &'a str {
    row[field].as_str().unwrap_or_default()
}

fn list<'a>(row: &'a Value, field: &str) -> Vec<&'a str> {
    row[field]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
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

#[test]
fn every_vm_log_gives_one_row_with_its_user_and_runtime() {
    let found = rows(&["-d", VM]);
    let mut by_file: BTreeMap<String, (String, String, String, u64, u64)> = BTreeMap::new();
    for row in &found {
        assert!(row["Problems"].as_array().unwrap().is_empty(), "{row}");
        assert_eq!(
            text(row, "UserSource"),
            "ProfilePath",
            "every VM log is in a profile: {row}"
        );
        by_file.insert(
            text(row, "SourceFile").to_owned(),
            (
                text(row, "ExecutableName").to_owned(),
                text(row, "User").to_owned(),
                format!(
                    "{} {}",
                    text(row, "Architecture"),
                    text(row, "RuntimeFolder")
                ),
                row["AssemblyCount"].as_u64().unwrap(),
                row["NativeImageCount"].as_u64().unwrap(),
            ),
        );
    }
    let user = |name: &str| format!("{LOGS}/{name}");
    let expected: BTreeMap<String, (&str, &str, &str, u64, u64)> = [
        (user("ExitProbe.exe.log"), ("ExitProbe.exe", "analyst", "x64 CLR_v4.0", 3, 3)),
        (user("HelperProbe.exe.log"), ("HelperProbe.exe", "analyst", "x64 CLR_v4.0", 3, 3)),
        (user("MemoryProbe.exe.log"), ("MemoryProbe.exe", "analyst", "x64 CLR_v4.0", 3, 3)),
        (user("QuillSorter.exe.log"), ("QuillSorter.exe", "analyst", "x64 CLR_v4.0", 3, 3)),
        (user("QuillSorterW.exe.log"), ("QuillSorterW.exe", "analyst", "x64 CLR_v4.0", 3, 3)),
        (user("RenamedTool.exe.log"), ("RenamedTool.exe", "analyst", "x64 CLR_v4.0", 3, 3)),
        (user("RewriteDemo.exe.log"), ("RewriteDemo.exe", "analyst", "x64 CLR_v4.0", 12, 6)),
        (user("RunHidden.exe.log"), ("RunHidden.exe", "analyst", "x64 CLR_v4.0", 2, 2)),
        (user("ShareRunner.exe.log"), ("ShareRunner.exe", "analyst", "x64 CLR_v4.0", 3, 3)),
        (user("Sweep440.exe.log"), ("Sweep440.exe", "analyst", "x64 CLR_v4.0", 182, 69)),
        (user("TempRunner.exe.log"), ("TempRunner.exe", "analyst", "x64 CLR_v4.0", 3, 3)),
        (user("WinRtProbe.exe.log"), ("WinRtProbe.exe", "analyst", "x64 CLR_v4.0", 3, 0)),
        (
            "Users/analyst/AppData/Local/Microsoft/CLR_v4.0_32/UsageLogs/QuillSorter32.exe.log".into(),
            ("QuillSorter32.exe", "analyst", "x86 CLR_v4.0_32", 3, 3),
        ),
        (
            "Users/analyst/AppData/Local/Microsoft/CLR_v4.0_32/UsageLogs/powershell.exe.log".into(),
            ("powershell.exe", "analyst", "x86 CLR_v4.0_32", 14, 5),
        ),
        (
            "Windows/ServiceProfiles/LocalService/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/LocalSvcRunner.exe.log".into(),
            ("LocalSvcRunner.exe", "LocalService", "x64 CLR_v4.0", 3, 3),
        ),
        (
            "Windows/ServiceProfiles/LocalService/AppData/Local/Microsoft/CLR_v4.0_ARM64/UsageLogs/powershell.exe.log".into(),
            ("powershell.exe", "LocalService", "ARM64 CLR_v4.0_ARM64", 14, 12),
        ),
        (
            "Windows/ServiceProfiles/NetworkService/AppData/Local/Microsoft/CLR_v4.0_32/UsageLogs/NetSvcRunner32.exe.log".into(),
            ("NetSvcRunner32.exe", "NetworkService", "x86 CLR_v4.0_32", 3, 3),
        ),
        (
            "Windows/SysWOW64/config/systemprofile/AppData/Local/Microsoft/CLR_v4.0_32/UsageLogs/SysRunner32.exe.log".into(),
            ("SysRunner32.exe", "SYSTEM (SysWOW64)", "x86 CLR_v4.0_32", 3, 3),
        ),
        (
            "Windows/System32/config/systemprofile/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/SysRunner.exe.log".into(),
            ("SysRunner.exe", "SYSTEM", "x64 CLR_v4.0", 3, 3),
        ),
    ]
    .into_iter()
    .collect();
    let by_file: BTreeMap<String, (&str, &str, &str, u64, u64)> = by_file
        .iter()
        .map(|(k, (a, b, c, d, e))| (k.clone(), (a.as_str(), b.as_str(), c.as_str(), *d, *e)))
        .collect();
    assert_eq!(by_file, expected);
}

#[test]
fn lines_become_assemblies_native_images_and_contexts() {
    let r = row(&format!("{VM}/{LOGS}/QuillSorter.exe.log"));
    assert_eq!(
        list(&r, "AssemblyNames"),
        ["System", "System.Core", "System.Xml"]
    );
    assert_eq!(
        list(&r, "NativeImages"),
        [
            r"C:\WINDOWS\assembly\NativeImages_v4.0.30319_64\System\d973369fb896a5260fd1c55d1660e08d\System.ni.dll",
            r"C:\WINDOWS\assembly\NativeImages_v4.0.30319_64\System.Core\afaaed68267a163290455d148a5fdf28\System.Core.ni.dll",
            r"C:\WINDOWS\assembly\NativeImages_v4.0.30319_64\System.Xml\6e72ce0c54e49e4de9f5d31a5e86833d\System.Xml.ni.dll",
        ]
    );
    let first = &r["Assemblies"][0];
    assert_eq!(first["Line"], 3);
    assert_eq!(
        first["Assembly"],
        "System, Version=4.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089"
    );
    assert_eq!(first["Version"], "4.0.0.0");
    assert_eq!(first["Culture"], "neutral");
    assert_eq!(first["PublicKeyToken"], "b77a5c561934e089");
    assert_eq!(first["Context"], 0);
    assert_eq!(
        r["Contexts"],
        serde_json::json!([
            {"Line": 1, "ID": 0, "Binder": "fusion", "Scope": "GAC"},
            {"Line": 2, "ID": 1, "Binder": "WinRT", "Scope": "NotApp"},
        ])
    );
    // No time of any kind: the log holds none, and none is taken from the file system.
    let keys: Vec<&String> = r.as_object().unwrap().keys().collect();
    assert!(
        !keys
            .iter()
            .any(|k| k.contains("Time") || k.contains("Date")),
        "{keys:?}"
    );

    // Windows Runtime metadata files are written by path, in the WinRT context.
    let winrt = row(&format!("{VM}/{LOGS}/WinRtProbe.exe.log"));
    assert_eq!(
        list(&winrt, "AssemblyNames"),
        [
            "Windows.Data.winmd",
            "System.Runtime",
            "Windows.Foundation.winmd"
        ]
    );
    assert_eq!(winrt["Assemblies"][0]["Context"], 1);
    assert!(winrt["Assemblies"][0]["Version"].is_null());
    assert!(list(&winrt, "NativeImages").is_empty());

    // An assembly without a native image (a 2 line) next to native images (3 lines).
    let rewrite = row(&format!("{VM}/{LOGS}/RewriteDemo.exe.log"));
    let build = &rewrite["Assemblies"][3];
    assert_eq!(build["Name"], "Microsoft.Activities.Build");
    assert!(build["NativeImage"].is_null());
    assert_eq!(rewrite["NativeImageCount"], 6);
}

#[test]
fn damaged_and_unusual_logs_keep_what_can_be_read() {
    let found = rows(&["-d", SYNTHETIC]);
    let by_name: HashMap<&str, &Value> = found
        .iter()
        .map(|row| (text(row, "ExecutableName"), row))
        .collect();
    let problems = |name: &str| list(by_name[name], "Problems").join(" | ");
    let count = |name: &str| by_name[name]["AssemblyCount"].as_u64().unwrap();
    // ngen.log beside UsageLogs is not taken.
    assert_eq!(found.len(), 11, "{:?}", by_name.keys());
    assert!(!by_name.contains_key("ngen"));

    assert_eq!(problems("empty.exe"), "The file is empty");
    assert_eq!(count("empty.exe"), 0);
    assert_eq!(
        problems("nul-filled.exe"),
        "The file holds only NUL bytes (4,096)"
    );
    assert_eq!(count("truncated.exe"), 2);
    assert!(problems("truncated.exe").starts_with(
        "The last line (5) has no line break: the file may be cut short | Line 5 is not a usage log line: "
    ));
    assert_eq!(
        problems("nul-padded.exe"),
        "The file ends in 1,000 NUL bytes, which were not read"
    );
    assert_eq!(count("nul-padded.exe"), 3);
    assert_eq!(
        list(by_name["non-utf8.exe"], "AssemblyNames"),
        ["Ledger\u{FFFD}\u{FFFD}Tools", "System"]
    );
    assert_eq!(
        problems("non-utf8.exe"),
        "1 line is not UTF-8 text (the first is line 3); invalid bytes are shown as U+FFFD"
    );
    assert_eq!(count("utf16le-bom.exe"), 3);
    assert!(problems("utf16le-bom.exe").starts_with("The file is UTF-16LE text"));
    assert_eq!(count("utf8-bom.exe"), 3);
    assert_eq!(count("lf-only.exe"), 3);
    assert_eq!(
        problems("lf-only.exe"),
        "5 lines end in LF without CR (the runtime writes CR LF)"
    );
    let long = by_name["long-line.exe"];
    assert_eq!(count("long-line.exe"), 3);
    assert_eq!(list(long, "AssemblyNames")[1].len(), 6 + 60_000);
    assert_eq!(problems("long-line.exe"), "");
    assert_eq!(count("malformed.exe"), 3);
    assert_eq!(
        list(by_name["malformed.exe"], "Problems"),
        [
            "1 blank line was skipped",
            r#"Line 4 has the unknown line type 7: 7,"Unknown.Type",0"#,
            "Line 5 is not a usage log line: 2,Unquoted.Name,0",
            r#"Line 6 is not a usage log line: 2,"Ledger.Core, Version=1.0.0.0",zero"#,
            "Line 7 refers to context 5, which no earlier line declares",
            r#"Line 9 is not a usage log line: 2,"Two","Values",0"#,
            r#"Line 10 is not a usage log line: 3,"One.Value",0"#,
            "Line 11 is not a usage log line: not a usage log line",
        ]
    );
    assert_eq!(
        problems("mixed-architecture.exe"),
        "Native image paths name x86 images, but CLR_v4.0 is the x64 runtime's folder"
    );

    // A packaged app's log, below its package's AC folder.
    let packaged = rows(&[
        "-d",
        &format!("{ROOT}/synthetic/C/Users/analyst/AppData/Local/Packages"),
    ]);
    assert_eq!(packaged.len(), 1);
    assert_eq!(text(&packaged[0], "User"), "analyst");
    assert_eq!(
        text(&packaged[0], "Package"),
        "Example.Ledger_1a2b3c4d5e6f7"
    );

    // A log outside a CLR_* folder is read with -f, without a user or runtime.
    let loose = row(&format!("{ROOT}/synthetic/loose/UsageLogs/Loose.exe.log"));
    assert_eq!(text(&loose, "ExecutableName"), "Loose.exe");
    assert!(loose["User"].is_null() && loose["RuntimeFolder"].is_null());
    assert_eq!(loose["AssemblyCount"], 3);
    assert!(loose["Problems"].as_array().unwrap().is_empty());
}

#[test]
fn large_files_non_ascii_names_and_relative_folders() {
    let dir = tempfile::tempdir().unwrap();
    let logs = dir
        .path()
        .join("C/Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs");
    std::fs::create_dir_all(&logs).unwrap();
    let good = std::fs::read(format!("{VM}/{LOGS}/QuillSorter.exe.log")).unwrap();
    // A program with a non-ASCII name: the runtime names the log after it in UTF-16.
    std::fs::write(logs.join("Prüfstand-Ω.exe.log"), &good).unwrap();
    // More than 1 MiB: only the first 1 MiB is read.
    let mut big = good.clone();
    while big.len() <= 1024 * 1024 {
        big.extend_from_slice(&good[42..]);
    }
    std::fs::write(logs.join("Huge.exe.log"), &big).unwrap();
    let found = rows(&["-d", dir.path().to_str().unwrap()]);
    let by_name: HashMap<&str, &Value> = found
        .iter()
        .map(|row| (text(row, "ExecutableName"), row))
        .collect();
    assert_eq!(found.len(), 2);
    let named = by_name["Prüfstand-Ω.exe"];
    assert_eq!(named["AssemblyCount"], 3);
    assert_eq!(
        text(named, "SourceFile"),
        "C/Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/Prüfstand-Ω.exe.log"
    );
    let huge = by_name["Huge.exe"];
    let problems = list(huge, "Problems");
    assert_eq!(
        problems[0],
        "The file is larger than 1 MiB: only the first 1 MiB was read"
    );
    assert!(huge["AssemblyCount"].as_u64().unwrap() > 1000);

    // -d . inside UsageLogs, and -f with a relative path, keep the user.
    let out = Command::new(env!("CARGO_BIN_EXE_juntei"))
        .current_dir(&logs)
        .args([
            "parse-file",
            "clr-usage-logs",
            "-d",
            ".",
            "-t",
            "jsonl",
            "-K",
            "-q",
        ])
        .output()
        .unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    let here: Vec<Value> = stdout
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(here.len(), 2, "{stdout}");
    assert!(here.iter().all(|r| text(r, "User") == "analyst"));
    assert!(here.iter().any(|r| text(r, "SourceFile") == "Huge.exe.log"));
}

#[test]
fn csv_json_and_jsonl_hold_the_same_values() {
    let dir = tempfile::tempdir().unwrap();
    let mut outputs = HashMap::new();
    for kind in ["csv", "json", "jsonl"] {
        let out = dir.path().join(format!("out.{kind}"));
        let r = clr(&["-d", ROOT, "-o", out.to_str().unwrap(), "-t", kind]);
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
    assert_eq!(csv_rows.len(), 19 + 12);
    for (row, record) in csv_rows.iter().zip(&jsonl) {
        let keys: Vec<&String> = record.as_object().unwrap().keys().collect();
        assert_eq!(keys, header.iter().collect::<Vec<_>>());
        for (name, cell) in header.iter().zip(row) {
            let value = &record[name];
            let expected = match name.as_str() {
                "Assemblies" => value
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|a| a["Assembly"].as_str().unwrap().to_owned())
                    .collect::<Vec<_>>()
                    .join("; "),
                "Contexts" => value
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|c| format!("{}: {}, {}", c["ID"], text(c, "Binder"), text(c, "Scope")))
                    .collect::<Vec<_>>()
                    .join("; "),
                "AssemblyNames" | "NativeImages" | "Problems" => list(record, name).join("; "),
                "AssemblyCount" | "NativeImageCount" => value.to_string(),
                _ => value.as_str().unwrap_or_default().to_owned(),
            };
            assert_eq!(cell, &expected, "{name}: {record}");
        }
    }
}

#[test]
#[cfg(unix)]
fn flattened_windows_path_has_the_same_program_in_both_input_modes() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir
        .path()
        .join(r"C:\Users\ann\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\test.exe.log");
    std::fs::write(&log, b"1,\"fusion\",\"GAC\",0\r\n2,\"System\",0\r\n").unwrap();
    let single = row(log.to_str().unwrap());
    let found = rows(&["-d", dir.path().to_str().unwrap()]);
    assert_eq!(found.len(), 1);
    for r in [&single, &found[0]] {
        assert_eq!(r["ExecutableName"], "test.exe");
        assert_eq!(r["User"], "ann");
        assert_eq!(r["RuntimeFolder"], "CLR_v4.0");
    }
    assert_eq!(single["SourceFile"], "test.exe.log");
    assert_eq!(
        found[0]["SourceFile"],
        "C:/Users/ann/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/test.exe.log"
    );
}

#[test]
#[cfg(unix)]
fn unreadable_files_keep_diagnostics_but_do_not_count_as_parsed() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let logs = dir.path().join("Microsoft/CLR_v4.0/UsageLogs");
    std::fs::create_dir_all(&logs).unwrap();
    let denied = logs.join("denied.exe.log");
    std::fs::write(&denied, b"1,\"fusion\",\"GAC\",0\r\n").unwrap();
    std::fs::set_permissions(&denied, std::fs::Permissions::from_mode(0o000)).unwrap();
    if std::fs::File::open(&denied).is_ok() {
        return; // A privileged test runner may still read it.
    }
    let r = clr(&["-f", denied.to_str().unwrap(), "-t", "jsonl"]);
    assert_eq!(r.code, 1, "{}", r.all());
    let record: Value = serde_json::from_str(&r.stdout).unwrap();
    assert!(
        record["Problems"][0]
            .as_str()
            .unwrap()
            .contains("Could not read")
    );
    std::fs::write(logs.join("readable.exe.log"), b"1,\"fusion\",\"GAC\",0\r\n").unwrap();
    let r = clr(&["-d", dir.path().to_str().unwrap()]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(r.stdout.contains("Usage logs parsed: 1"), "{}", r.all());
    assert!(r.stdout.contains("Could not read: 1"), "{}", r.all());
}

#[test]
fn inputs_that_are_missing_or_not_usage_logs() {
    let r = clr(&["-d", "test_files/pca"]);
    assert_eq!(r.code, 1);
    assert!(
        r.all().contains("No CLR usage logs") && r.all().contains("were found"),
        "{}",
        r.all()
    );
    // Only the NGen service's ngen.log, and a .log in a UsageLogs folder outside CLR_*: nothing
    // found.
    let dir = tempfile::tempdir().unwrap();
    let runtime = dir.path().join("Microsoft/CLR_v4.0");
    std::fs::create_dir_all(&runtime).unwrap();
    std::fs::write(
        runtime.join("ngen.log"),
        b"Synthetic NGen service log line\r\n",
    )
    .unwrap();
    std::fs::create_dir_all(dir.path().join("Other/UsageLogs")).unwrap();
    std::fs::copy(
        format!("{VM}/{LOGS}/QuillSorter.exe.log"),
        dir.path().join("Other/UsageLogs/tool.exe.log"),
    )
    .unwrap();
    let r = clr(&["-d", dir.path().to_str().unwrap()]);
    assert_eq!(r.code, 1, "{}", r.all());
    assert!(r.all().contains("No CLR usage logs"), "{}", r.all());
    let r = clr(&["-f", "test_files/does-not-exist"]);
    assert_eq!(r.code, 1);
    assert!(r.all().contains("The file does not exist"), "{}", r.all());
    let r = clr(&["-d", "test_files/does-not-exist"]);
    assert_eq!(r.code, 1);
    assert!(
        r.all().contains("The directory does not exist"),
        "{}",
        r.all()
    );

    // An input file is never the output, even with -C.
    let logs = dir.path().join("Microsoft/CLR_v4.0/UsageLogs");
    std::fs::create_dir_all(&logs).unwrap();
    let log = logs.join("tool.exe.log");
    std::fs::copy(format!("{VM}/{LOGS}/QuillSorter.exe.log"), &log).unwrap();
    let before = std::fs::read(&log).unwrap();
    let r = clr(&[
        "-d",
        dir.path().to_str().unwrap(),
        "-o",
        log.to_str().unwrap(),
        "-C",
    ]);
    assert_eq!(r.code, 1, "{}", r.all());
    assert_eq!(std::fs::read(&log).unwrap(), before);

    // Saving and the summary.
    let out = dir.path().join("out.csv");
    let r = clr(&["-d", VM, "-o", out.to_str().unwrap()]);
    assert_eq!(r.code, 0, "{}", r.all());
    for needle in [
        "CLR usage logs: 19",
        "Usage logs parsed: 19",
        "Assembly lines: 266 (133 from native images)",
        "Runtime folders: CLR_v4.0: 14, CLR_v4.0_32: 4, CLR_v4.0_ARM64: 1",
        "The logs hold no times.",
        "SYSTEM (SysWOW64) (1)",
        "Results saved: ",
    ] {
        assert!(r.stdout.contains(needle), "{needle}: {}", r.stdout);
    }
    assert_eq!(
        std::fs::read_to_string(&out).unwrap().lines().count(),
        1 + 19
    );
    let r = clr(&["-d", VM, "-o", out.to_str().unwrap()]);
    assert_eq!(r.code, 1, "no overwrite without -C: {}", r.all());
}

#[test]
fn help_names_the_command_and_its_options() {
    let r = run(&["parse-file", "clr-usage-logs", "-h"]);
    assert_eq!(r.code, 0, "{}", r.all());
    for needle in [
        "juntei parse-file clr-usage-logs <INPUT> [OPTIONS]",
        "CLR_v4.0_32",
        "--directory <DIR>",
        "--file <FILE>",
        "--output <FILE>",
        "--output-type <TYPE>",
        "--clobber",
    ] {
        assert!(r.stdout.contains(needle), "{needle}: {}", r.stdout);
    }
    let r = run(&["parse-file", "-h"]);
    assert!(r.stdout.contains("clr-usage-logs"), "{}", r.stdout);
}

#[test]
fn auto_parse_saves_the_logs_under_process_execution() {
    let dir = tempfile::tempdir().unwrap();
    let evidence = dir.path().join("evidence");
    let host = evidence.join("HOST1/C");
    for path in [
        format!("{LOGS}/QuillSorter.exe.log"),
        format!("{LOGS}/WinRtProbe.exe.log"),
        "Windows/SysWOW64/config/systemprofile/AppData/Local/Microsoft/CLR_v4.0_32/UsageLogs/SysRunner32.exe.log".into(),
    ] {
        let to = host.join(&path);
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::copy(format!("{VM}/{path}"), to).unwrap();
    }
    // ngen.log beside UsageLogs is not a usage log.
    std::fs::write(
        host.join("Users/analyst/AppData/Local/Microsoft/CLR_v4.0/ngen.log"),
        b"Synthetic NGen service log line\r\n",
    )
    .unwrap();
    // auto-parse takes a folder with Windows\System32 for a Windows volume.
    std::fs::create_dir_all(host.join("Windows/System32")).unwrap();
    std::fs::create_dir_all(evidence.join("HOST2/C/Windows/System32")).unwrap();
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
        csv::Reader::from_path(output.join("HOST1/ProcessExecution/CLRUsageLogs.csv")).unwrap();
    let header: Vec<String> = reader.headers().unwrap().iter().map(String::from).collect();
    assert_eq!(header[0], "ExecutableName");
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
    let mut users: Vec<(&str, &str)> = rows
        .iter()
        .map(|row| (row["ExecutableName"].as_str(), row["User"].as_str()))
        .collect();
    users.sort_unstable();
    assert_eq!(
        users,
        [
            ("QuillSorter.exe", "analyst"),
            ("SysRunner32.exe", "SYSTEM (SysWOW64)"),
            ("WinRtProbe.exe", "analyst")
        ]
    );
    assert!(rows.iter().any(|row| row["SourceFile"]
        == "Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/QuillSorter.exe.log"));
    assert!(
        !output
            .join("HOST2/ProcessExecution/CLRUsageLogs.csv")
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
            task["Artifact"] == "clr-usage-logs"
                && task["Purpose"] == "artifact"
                && task["Comp"] == "HOST1"
        })
        .unwrap();
    assert_eq!(task["Category"], "ProcessExecution");
    assert_eq!(task["Status"], "succeeded", "{task}");
    assert_eq!(task["Command"][1], "parse-file");
    assert_eq!(task["Command"][2], "clr-usage-logs");

    let combined = std::fs::read_to_string(&timeline)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .filter(|record| record["Artifact"] == "clr-usage-logs")
        .count();
    assert_eq!(combined, 3);

    // super-timeline: the logs hold no times, so they add no events, only untimed records.
    let out = dir.path().join("super.csv");
    let r = run(&[
        "super-timeline",
        "--no-compression",
        "-d",
        output.to_str().unwrap(),
        "--artifact",
        "clr-usage-logs",
        "-o",
        out.to_str().unwrap(),
        "-C",
        "-K",
        "-q",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(r.stdout.contains("Timeline events: 0"), "{}", r.stdout);
    assert!(r.stdout.contains("Untimed records: "), "{}", r.stdout);
}
