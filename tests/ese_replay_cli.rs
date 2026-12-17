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

//! Dirty ESE databases read with their transaction logs replayed in memory, and `ese-recover`,
//! against the dirty SRUM-like set in `test_files/srum/replay/` and the database Windows recovered
//! from it (its README says how they were made).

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

fn arg(path: &Path) -> &str {
    path.to_str().unwrap()
}

const LOGS: [&str; 13] = [
    "SRU.chk",
    "SRU.log",
    "SRU00001.log",
    "SRU00002.log",
    "SRU00003.log",
    "SRU00004.log",
    "SRU00005.log",
    "SRU00006.log",
    "SRU00007.log",
    "SRU00008.log",
    "SRU00009.log",
    "SRU0000A.log",
    "SRU0000B.log",
];

fn gunzip(name: &str) -> Vec<u8> {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("test_files/srum/replay")
        .join(format!("{name}.gz"));
    let mut data = Vec::new();
    GzDecoder::new(std::fs::File::open(source).unwrap())
        .read_to_end(&mut data)
        .unwrap();
    data
}

/// The dirty set (database, logs, checkpoint) in `directory`; the database's path.
fn dirty_set(directory: &Path) -> PathBuf {
    std::fs::create_dir_all(directory).unwrap();
    for name in std::iter::once("SRUDB.dat").chain(LOGS) {
        std::fs::write(directory.join(name), gunzip(name)).unwrap();
    }
    directory.join("SRUDB.dat")
}

/// The database Windows recovered, in `directory`; its path.
fn recovered(directory: &Path) -> PathBuf {
    std::fs::create_dir_all(directory).unwrap();
    let path = directory.join("SRUDB.dat");
    std::fs::write(&path, gunzip("recovered/SRUDB.dat")).unwrap();
    path
}

/// The SHA-256 of every file in `directory`, by name.
fn hashes(directory: &Path) -> BTreeMap<String, String> {
    std::fs::read_dir(directory)
        .unwrap()
        .map(|entry| {
            let entry = entry.unwrap();
            let digest = Sha256::digest(std::fs::read(entry.path()).unwrap());
            let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
            (entry.file_name().to_string_lossy().into_owned(), hex)
        })
        .collect()
}

/// `parse-ese srum` of `database` as JSON Lines on stdout, one value per entry, without the
/// database path (`Source`), sorted. `extra`: more options.
fn entries(database: &Path, extra: &[&str]) -> (Vec<String>, Run) {
    let mut args = vec![
        "parse-ese",
        "srum",
        "-f",
        arg(database),
        "-t",
        "jsonl",
        "-K",
    ];
    args.extend(extra);
    let r = run(&args);
    assert_eq!(r.code, 0, "{}", r.all());
    let mut lines: Vec<String> = r
        .stdout
        .lines()
        .map(|line| {
            let mut value: Value = serde_json::from_str(line).unwrap();
            if let Some(map) = value.as_object_mut() {
                map.retain(|key, _| !key.contains("Source"));
            }
            value.to_string()
        })
        .collect();
    lines.sort();
    (lines, r)
}

#[test]
fn a_dirty_srum_database_is_read_with_its_logs_replayed() {
    let temp = tempfile::tempdir().unwrap();
    let dirty = dirty_set(&temp.path().join("dirty"));
    let before = hashes(&temp.path().join("dirty"));
    let expected = entries(&recovered(&temp.path().join("recovered")), &[]).0;
    assert_eq!(expected.len(), 330);

    // The default: the logs beside it are replayed, and it reads as Windows recovered it.
    let (replayed, r) = entries(&dirty, &[]);
    assert_eq!(replayed, expected);
    let messages = r.stderr;
    assert!(
        messages.contains("recovered the dirty database in memory with its transaction logs")
            && messages.contains("SRU.chk and 12 log files")
            && messages.contains("generations 0x7 to 0xC"),
        "{messages}"
    );
    assert!(!messages.contains("dirty shutdown"), "{messages}");

    // --no-log-replay reads the pages as they are: rows later pruned, rows only in the logs
    // missing.
    let (plain, r) = entries(&dirty, &["--no-log-replay"]);
    assert_eq!(plain.len(), 345);
    assert_ne!(plain, expected);
    assert!(r.stderr.contains("dirty shutdown"), "{}", r.stderr);
    assert!(
        !r.stderr.contains("recovered the dirty database"),
        "{}",
        r.stderr
    );

    // The summary says what was replayed.
    let out = temp.path().join("csv");
    let r = run(&[
        "parse-ese",
        "srum",
        "-f",
        arg(&dirty),
        "-o",
        arg(&out),
        "-K",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(
        r.stdout
            .contains("Recovered with transaction logs (in memory): 1"),
        "{}",
        r.stdout
    );
    assert!(!r.stdout.contains("Left dirty"), "{}", r.stdout);
    assert!(r.stdout.contains("Problems: 0"), "{}", r.stdout);

    // The database and its logs are only read.
    assert_eq!(hashes(&temp.path().join("dirty")), before);
}

#[test]
fn a_refused_replay_falls_back_to_the_pages_with_the_reason() {
    let temp = tempfile::tempdir().unwrap();
    let dirty = dirty_set(&temp.path().join("gap"));
    std::fs::remove_file(temp.path().join("gap/SRU00009.log")).unwrap();
    let plain = entries(&dirty, &["--no-log-replay"]).0;
    let (read, r) = entries(&dirty, &[]);
    assert_eq!(read, plain);
    assert!(
        r.stderr.contains("did not replay the transaction logs")
            && r.stderr
                .contains("generation 0x9 is missing between 0x8 and 0xA")
            && r.stderr.contains("read as it is"),
        "{}",
        r.stderr
    );

    // Without logs beside it, the database reads as it is, as before.
    let alone = temp.path().join("alone");
    std::fs::create_dir_all(&alone).unwrap();
    std::fs::copy(&dirty, alone.join("SRUDB.dat")).unwrap();
    let (read, r) = entries(&alone.join("SRUDB.dat"), &[]);
    assert_eq!(read, plain);
    assert!(r.stderr.contains("dirty shutdown"), "{}", r.stderr);
}

#[test]
fn ese_recover_writes_a_clean_copy_and_never_overwrites_an_input() {
    let temp = tempfile::tempdir().unwrap();
    let dirty = dirty_set(&temp.path().join("dirty"));
    let before = hashes(&temp.path().join("dirty"));
    let expected = entries(&recovered(&temp.path().join("recovered")), &[]).0;

    let copy = temp.path().join("new").join("copy.dat");
    let r = run(&[
        "ese-recover",
        "-f",
        arg(&dirty),
        "-o",
        arg(&copy),
        "-K",
        "-q",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(
        r.stdout.contains("Generations: 0x7 to 0xC") && r.stdout.contains("Recovered copy saved: "),
        "{}",
        r.stdout
    );
    // The copy is shut down cleanly, and reads as Windows' recovery without any logs.
    let (read, r) = entries(&copy, &["--no-log-replay"]);
    assert_eq!(read, expected);
    assert!(!r.stderr.contains("dirty"), "{}", r.stderr);

    // An existing output needs -C; an input is never an output, even with -C.
    let r = run(&[
        "ese-recover",
        "-f",
        arg(&dirty),
        "-o",
        arg(&copy),
        "-K",
        "-q",
    ]);
    assert_eq!(r.code, 1, "{}", r.all());
    assert!(r.all().contains("already exists"), "{}", r.all());
    for input in ["SRUDB.dat", "SRU.log", "SRU.chk"] {
        let path = temp.path().join("dirty").join(input);
        let r = run(&[
            "ese-recover",
            "-f",
            arg(&dirty),
            "-o",
            arg(&path),
            "-C",
            "-K",
            "-q",
        ]);
        assert_eq!(r.code, 1, "{}", r.all());
        assert!(r.all().contains("also an input file"), "{}", r.all());
    }

    // The logs found elsewhere with -l; none beside it is an error, not a copy.
    let alone = temp.path().join("alone");
    std::fs::create_dir_all(&alone).unwrap();
    std::fs::copy(&dirty, alone.join("SRUDB.dat")).unwrap();
    let none = temp.path().join("none.dat");
    let r = run(&[
        "ese-recover",
        "-f",
        arg(&alone.join("SRUDB.dat")),
        "-o",
        arg(&none),
        "-K",
        "-q",
    ]);
    assert_eq!(r.code, 1, "{}", r.all());
    assert!(
        r.all().contains("no transaction logs of its own"),
        "{}",
        r.all()
    );
    assert!(!none.exists());
    let elsewhere = temp.path().join("elsewhere.dat");
    let r = run(&[
        "ese-recover",
        "-f",
        arg(&alone.join("SRUDB.dat")),
        "-l",
        arg(&temp.path().join("dirty")),
        "-o",
        arg(&elsewhere),
        "-K",
        "-q",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert_eq!(
        std::fs::read(&elsewhere).unwrap(),
        std::fs::read(&copy).unwrap()
    );

    // A missing generation: refused, nothing written.
    std::fs::remove_file(alone.join("SRUDB.dat")).unwrap();
    let gap = dirty_set(&temp.path().join("gap"));
    std::fs::remove_file(temp.path().join("gap/SRU00009.log")).unwrap();
    let refused = temp.path().join("refused.dat");
    let r = run(&[
        "ese-recover",
        "-f",
        arg(&gap),
        "-o",
        arg(&refused),
        "-K",
        "-q",
    ]);
    assert_eq!(r.code, 1, "{}", r.all());
    assert!(r.all().contains("generation 0x9 is missing"), "{}", r.all());
    assert!(!refused.exists());

    assert_eq!(hashes(&temp.path().join("dirty")), before);
}

#[test]
fn auto_parse_replays_srum_logs_and_records_it_in_the_manifest() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("evidence");
    let sru = root.join("HOST1/C/Windows/System32/sru");
    dirty_set(&sru);
    let before = hashes(&sru);
    let output = temp.path().join("out");
    let r = run(&[
        "auto-parse",
        "-d",
        arg(&root),
        "-o",
        arg(&output),
        "-t",
        "csv",
        "-T",
        "2",
        "-q",
    ]);
    assert!(r.code == 0 || r.code == 1, "{}", r.all());
    let manifest: Value =
        serde_json::from_str(&std::fs::read_to_string(output.join("manifest.json")).unwrap())
            .unwrap();
    let task = manifest["Tasks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|task| task["Artifact"] == "srum" && task["Purpose"] == "artifact")
        .expect("a srum task");
    assert_eq!(task["Status"], "succeeded", "{task}");
    let replays = task["EseLogReplay"].as_array().expect("EseLogReplay");
    assert_eq!(replays.len(), 1, "{task}");
    let replay = &replays[0];
    assert_eq!(replay["Replay"], "applied", "{replay}");
    assert_eq!(
        replay["Generations"],
        serde_json::json!([7, 12]),
        "{replay}"
    );
    assert_eq!(replay["Logs"].as_array().unwrap().len(), 13, "{replay}");
    let database = replay["Database"].as_str().unwrap().replace('\\', "/");
    assert!(
        database.ends_with("HOST1/C/Windows/System32/sru/SRUDB.dat")
            && !Path::new(&database).is_absolute(),
        "{database}"
    );
    // The structured line is not left in the parser's log; its note is.
    let log = std::fs::read_to_string(output.join(task["Log"].as_str().unwrap())).unwrap();
    assert!(!log.contains("JUNTEI_ESE_LOG_REPLAY"), "{log}");
    assert!(
        log.contains("recovered the dirty database in memory"),
        "{log}"
    );
    // Tasks without a dirty database have no EseLogReplay.
    assert!(
        manifest["Tasks"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|task| task["Artifact"] != "srum")
            .all(|task| task.get("EseLogReplay").is_none())
    );
    assert_eq!(hashes(&sru), before);
}

#[test]
fn alternate_log_directory_does_not_unprotect_the_original_logs() {
    let temp = tempfile::tempdir().unwrap();
    let original = temp.path().join("original");
    let logs = temp.path().join("separate");
    let db = dirty_set(&original);
    dirty_set(&logs);
    let before = hashes(&original);
    let other = hashes(&logs);
    for path in [
        original.join("SRU.log"),
        original.join("SRU.chk"),
        logs.join("SRU0000A.log"),
    ] {
        let r = run(&[
            "ese-recover",
            "-f",
            arg(&db),
            "-l",
            arg(&logs),
            "-o",
            arg(&path),
            "-C",
            "-K",
            "-q",
        ]);
        assert_eq!(r.code, 1, "{}", r.all());
        assert!(r.all().contains("also an input file"), "{}", r.all());
    }
    assert_eq!(hashes(&original), before);
    assert_eq!(hashes(&logs), other);
}

#[test]
fn a_clean_state_bit_does_not_make_damaged_data_a_recovered_database() {
    let temp = tempfile::tempdir().unwrap();
    let db = recovered(temp.path());
    let out = temp.path().join("copy.dat");
    let clean = std::fs::read(&db).unwrap();
    let mut corrupt = clean.clone();
    corrupt[0] ^= 1;
    let page = u32::from_le_bytes(clean[236..240].try_into().unwrap()) as usize;
    assert!(page >= 2048);
    for bytes in [&corrupt[..], &clean[..page * 2], &clean[..clean.len() - 1]] {
        std::fs::write(&db, bytes).unwrap();
        let r = run(&["ese-recover", "-f", arg(&db), "-o", arg(&out), "-K", "-q"]);
        assert_eq!(r.code, 1, "{}", r.all());
        assert!(!out.exists());
        assert_eq!(std::fs::read(&db).unwrap(), bytes);
    }
}

#[test]
fn clobber_replaces_only_the_named_result_and_leaves_hard_links_alone() {
    let temp = tempfile::tempdir().unwrap();
    let db = recovered(&temp.path().join("source"));
    let out = temp.path().join("copy.dat");
    let alias = temp.path().join("previous-copy.dat");
    std::fs::write(&out, b"existing data").unwrap();
    std::fs::hard_link(&out, &alias).unwrap();
    let r = run(&[
        "ese-recover",
        "-f",
        arg(&db),
        "-o",
        arg(&out),
        "-C",
        "-K",
        "-q",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert_eq!(std::fs::read(&out).unwrap(), std::fs::read(&db).unwrap());
    assert_eq!(std::fs::read(&alias).unwrap(), b"existing data");
}

#[test]
fn auto_parse_can_disable_replay_for_tables_and_the_combined_timeline() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("evidence");
    dirty_set(&root.join("HOST1/C/Windows/System32/sru"));
    let output = temp.path().join("out");
    let r = run(&[
        "auto-parse",
        "-d",
        arg(&root),
        "-o",
        arg(&output),
        "-T",
        "2",
        "-q",
        "-K",
        "--no-log-replay",
        "-j",
        arg(&temp.path().join("events.jsonl")),
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    let manifest: Value =
        serde_json::from_slice(&std::fs::read(output.join("manifest.json")).unwrap()).unwrap();
    let srum = manifest["Tasks"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|task| task["Artifact"] == "srum")
        .collect::<Vec<_>>();
    assert_eq!(srum.len(), 2);
    for task in srum {
        assert_eq!(task["Status"], "succeeded", "{task}");
        assert_eq!(task["EseLogReplay"][0]["Replay"], "disabled", "{task}");
    }
}

#[test]
fn ntds_split_log_directory_is_matched_by_signature_and_protected() {
    let temp = tempfile::tempdir().unwrap();
    let win = temp.path().join("Windows");
    let folder = win.join("ntds");
    let logs = win.join("LOGS");
    let local = dirty_set(&folder);
    let db = folder.join("NTDS.DIT");
    std::fs::rename(local, &db).unwrap();
    std::fs::create_dir(&logs).unwrap();
    // The stream signature, not the extension of the database, determines the match.
    for entry in std::fs::read_dir(&folder).unwrap().flatten() {
        if entry.path().extension().is_some_and(|ext| ext == "log") {
            let name = entry.file_name().to_string_lossy().replace("SRU", "edb");
            std::fs::rename(entry.path(), logs.join(name)).unwrap();
        }
    }
    std::fs::rename(folder.join("SRU.chk"), folder.join("edb.chk")).unwrap();
    let before = hashes(&logs);
    let refused = run(&[
        "ese-recover",
        "-f",
        arg(&db),
        "-o",
        arg(&logs.join("edb.log")),
        "-C",
        "-K",
    ]);
    assert_eq!(refused.code, 1, "{}", refused.all());
    assert_eq!(before, hashes(&logs));
    let result = temp.path().join("recovered.dat");
    let r = run(&["ese-recover", "-f", arg(&db), "-o", arg(&result), "-K"]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(r.all().contains("LOGS"), "{}", r.all());
    assert_eq!(entries(&result, &[]).0.len(), 330);
    // An explicit log directory always overrides automatic discovery.
    let r = run(&[
        "ese-recover",
        "-f",
        arg(&db),
        "-l",
        arg(&folder),
        "-o",
        arg(&temp.path().join("ignored.dat")),
        "-K",
    ]);
    assert_eq!(r.code, 1, "{}", r.all());
    assert_eq!(before, hashes(&logs));
}

#[test]
fn alternate_jtx_and_jcp_extensions_preserve_generations_and_evidence() {
    let temp = tempfile::tempdir().unwrap();
    let folder = temp.path().join("search");
    let dirty = dirty_set(&folder);
    for entry in std::fs::read_dir(&folder).unwrap().flatten() {
        let path = entry.path();
        let ext = match path.extension().and_then(|s| s.to_str()) {
            Some("log") => "JTX",
            Some("chk") => "jcp",
            _ => continue,
        };
        std::fs::rename(&path, path.with_extension(ext)).unwrap();
    }
    let before = hashes(&folder);
    let (rows, r) = entries(&dirty, &[]);
    assert_eq!(
        rows,
        entries(&recovered(&temp.path().join("reference")), &[]).0
    );
    assert!(
        r.stderr.contains("SRU.jcp and 12 log files"),
        "{}",
        r.stderr
    );
    for name in ["SRU.JTX", "SRU00009.JTX", "SRU.jcp"] {
        let r = run(&[
            "ese-recover",
            "-f",
            arg(&dirty),
            "-o",
            arg(&folder.join(name)),
            "-C",
            "-K",
        ]);
        assert_eq!(r.code, 1, "{}", r.all());
        assert!(r.all().contains("input file"), "{}", r.all());
    }
    assert_eq!(before, hashes(&folder));
    std::fs::rename(folder.join("SRU00009.JTX"), folder.join("SRU00011.JTX")).unwrap();
    let output = temp.path().join("refused.dat");
    let r = run(&["ese-recover", "-f", arg(&dirty), "-o", arg(&output), "-K"]);
    assert_eq!(r.code, 1, "{}", r.all());
    assert!(!output.exists());
    assert!(r.all().contains("generation"), "{}", r.all());
}
