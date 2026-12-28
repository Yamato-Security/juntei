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

//! No VSS service or original endpoint is needed. Use two historical
//! exports, the existing synthetic hive writer and the public EVTX fixtures.
use super::{REG_SZ, WIN10, csv_rows, json, json_documents, reg_key, regf, repo, run_at, utf16z};
use serde_json::Value;
use std::fs;
use std::path::Path;

const FIRST: &str = "C-VSS-20261009T000000Z-11111111-2222-3333-4444-555555555555";
const SECOND: &str = "C-VSS-20261008T000000Z-99999999-2222-3333-4444-555555555555";
const HIVE: &str = "Users/Alice/NTUSER.DAT";
const LOGS: &str = "Windows/System32/winevt/Logs";
const STAMP: u64 = 133_000_000_000_000_000;

fn put(root: &Path, name: &str, bytes: &[u8]) {
    let p = root.join(name);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, bytes).unwrap();
}

fn inventory(old: bool) -> Vec<u8> {
    let mut values = vec![
        ("Unchanged", REG_SZ, utf16z("common")),
        ("Changed", REG_SZ, utf16z(if old { "old" } else { "new" })),
    ];
    if old {
        values.push(("Missing", REG_SZ, utf16z("gone")));
    }
    let mut keys = vec![
        reg_key("Settings", values, vec![]).written(STAMP),
        reg_key("SameValue", vec![("Value", REG_SZ, utf16z("same"))], vec![]).written(if old {
            STAMP
        } else {
            STAMP + 10_000_000
        }),
        reg_key(
            "FormerlyEmpty",
            if old {
                Vec::new()
            } else {
                vec![("NowSet", REG_SZ, utf16z("x"))]
            },
            vec![],
        )
        .written(STAMP),
    ];
    if old {
        keys.push(reg_key("OldEmpty", vec![], vec![]).written(STAMP));
    }
    regf(&reg_key("ROOT", vec![], keys).written(STAMP))
}

fn read(path: &Path) -> Vec<Value> {
    json_documents(&fs::read_to_string(path).unwrap())
}

fn ok(case: &Path, args: &[&str]) {
    let r = run_at(case, args);
    assert_eq!(r.code, 0, "{args:?}\n{}\n{}", r.stdout, r.stderr);
}

#[test]
fn exported_trees_keep_inventory_and_both_timelines_link_only_identical_records() {
    let temp = tempfile::tempdir().unwrap();
    let case = temp.path();
    let root = case.join("evidence/KumadeExport");
    let mut sources = vec![];
    let events = fs::read(repo("test_files/carve_evtx/evtx/new-user-security.evtx")).unwrap();
    // A real but empty log. A truncated one is never equivalent to an empty log.
    let empty = fs::read(repo(
        "test_files/carve_evtx/evtx/Microsoft-Windows-WorkFolders%4WHC.evtx",
    ))
    .unwrap();
    for (id, time) in [
        ("C", "2026-10-11T00:00:00Z"),
        (FIRST, "2026-10-09T09:00:00.1234567+09:00"),
        (SECOND, "2026-10-08T00:00:00Z"),
    ] {
        let old = id != "C";
        let guid = if old {
            &id[id.len() - 36..]
        } else {
            "cccccccc-bbbb-aaaa-dddd-eeeeeeeeeeee"
        };
        sources.push(json!({"Id":id,"Root":"ignored","Computer":"DESKTOP","Snapshot":{
            "OriginalRoot":"C:\\","SnapshotId":format!("{{{guid}}}"),"CreatedUtc":time,"OwnedByCollector":!old}}));
        let volume = root.join(id);
        put(&volume, HIVE, &inventory(old));
        if old {
            put(&volume, "Users/Bob/NTUSER.DAT", &inventory(true));
        }
        let logs = volume.join(LOGS);
        put(&logs, "Security.evtx", if old { &events } else { &empty });
        put(&logs, "Same.evtx", &events);
        put(
            &logs,
            "Truncated.evtx",
            if old { &events } else { &events[..4096] },
        );
        if old {
            put(&logs, "NotCollected.evtx", &events);
        }
    }
    put(
        &root,
        "Kumade/Plan.json",
        json!({"Sources":sources}).to_string().as_bytes(),
    );
    ok(
        case,
        &[
            "auto-parse",
            "-d",
            "evidence",
            "-o",
            "parsed",
            "-t",
            "csv",
            "-j",
            "all.jsonl",
            "-Z",
            "+09:00",
            "-T",
            "2",
            "-Kq",
        ],
    );
    let out = case.join("parsed");
    let manifest = &read(&out.join("manifest.json"))[0];
    assert_eq!(manifest["Hosts"].as_array().unwrap().len(), 3);
    assert_eq!(manifest["Hosts"][0]["SourceKind"], "CollectorSnapshot");
    assert_eq!(
        manifest["Hosts"][1]["ShadowCopyCreatedUTC"],
        "2026-10-09T00:00:00.123456700Z"
    );
    assert!(
        manifest["Hosts"]
            .as_array()
            .unwrap()
            .iter()
            .all(|h| h["Comp"] == "DESKTOP" && h["SourceVolume"] == "C")
    );
    let (_, tasks) = csv_rows(&out.join("manifest.csv"));
    assert!(
        tasks
            .iter()
            .any(|t| t["KumadeSourceID"] == FIRST && t["Artifact"] == "registry")
    );
    let (_, live) = csv_rows(&out.join("DESKTOP/Registry/Registry-Dump.csv"));
    let common = live.iter().find(|r| r["ValueName"] == "Unchanged").unwrap();
    assert_eq!(common["SourceKind"], "CollectorSnapshot");
    assert_eq!(
        common["AlsoInShadowCopies"],
        json!([FIRST, SECOND]).to_string()
    );
    let folder = out.join(format!("DESKTOP__{FIRST}"));
    let (_, historical) = csv_rows(&folder.join("Registry/Registry-Dump.csv"));
    assert!(
        historical
            .iter()
            .any(|r| r["ValueName"] == "Unchanged" && r["DuplicateOf"] == "C")
    );
    let combined = read(&case.join("all.jsonl"));
    assert!(combined.iter().all(|row| row["DuplicateOf"].is_null()));
    let selected = |name: &str| {
        combined
            .iter()
            .filter(|row| {
                row["Artifact"] == "registry"
                    && row["ValueName"] == name
                    && row["SourcePath"].as_str().unwrap().contains("Alice")
            })
            .count()
    };
    assert_eq!(selected("Unchanged"), 1);
    assert_eq!(selected("Changed"), 2);
    let findings: Vec<_> = combined
        .iter()
        .filter(|r| r["Artifact"] == "shadow-copy-findings")
        .collect();
    let count = |name: &str| findings.iter().filter(|r| r["Finding"] == name).count();
    assert_eq!(count("RegistryKeyOnlyInShadowCopy"), 1);
    assert_eq!(count("RegistryValueOnlyInShadowCopy"), 1);
    assert_eq!(count("RegistryValueChanged"), 1);
    assert_eq!(count("EventOnlyInShadowCopy"), 4);
    assert_eq!(count("ComparisonUnavailable"), 3);
    assert!(
        findings
            .iter()
            .all(|r| r["KumadeSourceID"] == FIRST && r["AlsoInShadowCopies"] == json!([SECOND]))
    );
    assert!(findings.iter().any(|r| r["KeyPath"] == "OldEmpty"));
    assert!(
        findings
            .iter()
            .any(|r| r["EventID"] == 4728 && r["Timestamp"].as_str().unwrap().ends_with("+09:00"))
    );
    ok(
        case,
        &[
            "super-timeline",
            "-d",
            "parsed",
            "-t",
            "jsonl",
            "-o",
            "timeline.jsonl",
            "--sort",
            "--no-compression",
            "-Kq",
        ],
    );
    let events = read(&case.join("timeline.jsonl"));
    assert!(
        events
            .iter()
            .all(|e| e["SourceVolume"] == "C" && e["KumadeSourceID"] != SECOND)
    );
    assert_eq!(
        events
            .iter()
            .filter(|e| e["Artifact"] == "shadow-copy-findings")
            .count(),
        7
    );
    assert!(events.iter().any(|e| {
        e["Details"]["EventID"] == "4728"
            && e["Timestamp"]
                .as_str()
                .unwrap()
                .starts_with("2013-10-23T16:22:39.")
    }));
    assert!(
        events.iter().any(
            |e| e["KumadeSourceID"] == "C" && e["AlsoInShadowCopies"] == json!([FIRST, SECOND])
        )
    );
    assert_eq!(
        fs::read(root.join("C").join(HIVE)).unwrap(),
        inventory(false)
    );
    assert!(
        !fs::read_dir(&out)
            .unwrap()
            .flatten()
            .any(|p| p.file_name().to_string_lossy().starts_with(".juntei-work-"))
    );
}

#[test]
fn same_event_id_and_timestamp_do_not_hide_a_changed_record_or_bad_chunk() {
    let temp = tempfile::tempdir().unwrap();
    let case = temp.path();
    let root = case.join("input/PC");
    let original = fs::read(repo("test_files/carve_evtx/evtx/new-user-security.evtx")).unwrap();
    for log in ["Security.evtx", "Damaged.evtx"] {
        put(&root.join(FIRST), log, &original);
    }
    // Change one account name in record 4 without altering either its
    // identifier or its time. The first copy has invalid chunk checksums.
    let mut changed = original;
    let chunk = &mut changed[4096..];
    let end = u32::from_le_bytes(chunk[48..52].try_into().unwrap()) as usize;
    let account = utf16z("WIN-QALA5Q3KJ43$");
    let needle = &account[..account.len() - 2];
    let at = chunk[..end]
        .windows(needle.len())
        .rposition(|s| s == needle)
        .unwrap();
    chunk[at] = b'X';
    put(&root.join("C"), "Damaged.evtx", &changed);
    let chunk = &mut changed[4096..];
    let mut data = flate2::Crc::new();
    data.update(&chunk[512..end]);
    chunk[52..56].copy_from_slice(&data.sum().to_le_bytes());
    let mut header = flate2::Crc::new();
    header.update(&chunk[..120]);
    header.update(&chunk[128..512]);
    chunk[124..128].copy_from_slice(&header.sum().to_le_bytes());
    put(&root.join("C"), "Security.evtx", &changed);
    ok(
        case,
        &[
            "auto-parse",
            "-d",
            "input",
            "-o",
            "out",
            "-t",
            "jsonl",
            "-j",
            "events.jsonl",
            "-Kq",
            "-T",
            "2",
        ],
    );
    let rows = read(&case.join("events.jsonl"));
    assert_eq!(rows.len(), 2, "{rows:#?}");
    assert!(rows.iter().any(|r| r["Finding"] == "EventOnlyInShadowCopy"
        && r["RecordID"] == 4
        && r["SourceFile"].as_str().unwrap().ends_with("Security.evtx")));
    assert!(rows.iter().any(|r| r["Finding"] == "ComparisonUnavailable"
        && r["SourceFile"].as_str().unwrap().ends_with("Damaged.evtx")));
}

#[test]
fn manifest_only_and_grouped_json_preserve_amcache_and_mft_sources() {
    let temp = tempfile::tempdir().unwrap();
    let case = temp.path();
    let root = case.join("input");
    let mut manifest = String::new();
    for id in ["C", FIRST] {
        let volume = root.join(id);
        put(
            &volume,
            "Windows/AppCompat/Programs/Amcache.hve",
            &fs::read(repo(WIN10)).unwrap(),
        );
        put(
            &volume,
            "$MFT",
            &fs::read(repo("test_files/mft/MFT")).unwrap(),
        );
        let filename = "Users/Alice/Desktop/item.lnk";
        put(
            &volume,
            filename,
            &fs::read(repo("test_files/lnk/removable_drive.lnk")).unwrap(),
        );
        let link = fs::File::options()
            .write(true)
            .open(volume.join(filename))
            .unwrap();
        // The bytes inside the shortcut are identical. The timestamp on the
        // exported container genuinely differs between extractions.
        let secs = if id == "C" {
            1_700_000_000
        } else {
            1_600_000_000
        };
        link.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(secs))
            .unwrap();
        manifest.push_str(
            &json!({"Computer":"PC","SourceId":id,"CreatedUtc":"2001-01-01T00:00:00Z"}).to_string(),
        );
        manifest.push('\n');
    }
    put(&root, "Manifest.jsonl", manifest.as_bytes());
    ok(
        case,
        &[
            "auto-parse",
            "-d",
            "input",
            "-o",
            "out",
            "-t",
            "json",
            "-j",
            "all.jsonl",
            "-T",
            "2",
            "-Kq",
        ],
    );
    let hosts = &read(&case.join("out/manifest.json"))[0]["Hosts"];
    assert_eq!(hosts[0]["Comp"], "PC");
    assert_eq!(hosts[1]["ShadowCopyCreatedUTC"], "2026-10-09T00:00:00Z");
    let all = read(&case.join("all.jsonl"));
    for kind in ["amcache", "mft", "lnk"] {
        let rows: Vec<_> = all.iter().filter(|r| r["Artifact"] == kind).collect();
        assert!(!rows.is_empty(), "{kind}");
        assert!(
            rows.iter()
                .all(|r| r["KumadeSourceID"] == "C" && r["AlsoInShadowCopies"] == json!([FIRST])),
            "{kind}"
        );
    }
    ok(
        case,
        &[
            "super-timeline",
            "-d",
            "out",
            "-o",
            "events.csv",
            "-t",
            "csv",
            "--no-compression",
            "--profile",
            "timesketch",
            "-Kq",
        ],
    );
    let (header, rows) = csv_rows(&case.join("events.csv"));
    assert_eq!(header[0], "datetime");
    let copies = json!([FIRST]).to_string();
    for artifact in ["amcache", "mft", "lnk"] {
        assert!(
            rows.iter()
                .any(|r| r["Artifact"] == artifact && r["AlsoInShadowCopies"] == copies)
        );
        assert!(
            !rows
                .iter()
                .any(|r| r["Artifact"] == artifact && r["SourceKind"] == "Historical")
        );
    }
    ok(
        case,
        &[
            "super-timeline",
            "-d",
            "out",
            "-o",
            "container.jsonl",
            "-t",
            "jsonl",
            "--include-collection-times",
            "--no-compression",
            "-Kq",
        ],
    );
    let events = read(&case.join("container.jsonl"));
    let linked: Vec<_> = events
        .iter()
        .filter(|e| e["Artifact"] == "lnk" && e["SourceKind"] == "Historical")
        .collect();
    assert!(
        linked
            .iter()
            .all(|e| e["SourceField"].as_str().unwrap().starts_with("Source"))
    );
    assert!(linked.iter().any(|e| {
        e["SourceField"] == "SourceModified"
            && e["Timestamp"]
                .as_str()
                .unwrap()
                .starts_with("2020-09-13T12:26:40")
    }));
    let standalone = format!("out/PC__{FIRST}/FileAndFolderOpening/LNK.json");
    ok(
        case,
        &[
            "super-timeline",
            "-f",
            &standalone,
            "-o",
            "single.csv",
            "-t",
            "csv",
            "--no-compression",
            "-Kq",
        ],
    );
    let (_, only_old) = csv_rows(&case.join("single.csv"));
    assert!(!only_old.is_empty());
    assert!(
        only_old
            .iter()
            .all(|e| e["KumadeSourceID"] == FIRST && e["DuplicateOf"] == "C")
    );
}

#[test]
fn nested_layout_isolates_recursive_parsers_and_never_creates_input_files() {
    let temp = tempfile::tempdir().unwrap();
    let case = temp.path();
    let root = case.join("input/PC/C");
    let old = root.join("VSS1_2026-11-01_01-00-00");
    put(&root, HIVE, &inventory(false));
    put(&old, HIVE, &inventory(true));
    for dir in [&root, &old] {
        fs::create_dir_all(dir.join("Windows/System32")).unwrap();
    }
    for _ in 0..2 {
        ok(
            case,
            &[
                "auto-parse",
                "-d",
                "input",
                "-o",
                "parsed",
                "-j",
                "all.jsonl",
                "-t",
                "jsonl",
                "-C",
                "-Kq",
                "-T",
                "2",
            ],
        );
        let live = read(&case.join("parsed/PC/Registry/Registry-Dump.jsonl"));
        assert!(live.iter().any(|r| r["ValueData"] == "new"));
        assert!(!live.iter().any(|r| r["ValueData"] == "old"));
        let all = read(&case.join("all.jsonl"));
        assert!(all.iter().any(
            |r| r["ValueData"] == "old" && r["ShadowCopyCreatedUTC"] == "2026-11-01T01:00:00Z"
        ));
        assert_eq!(
            all.iter().filter(|r| r["ValueName"] == "Unchanged").count(),
            1
        );
    }
    let parent = root.parent().unwrap();
    ok(
        parent,
        &["auto-parse", "-d", "C", "-o", "direct", "-Kq", "-T", "2"],
    );
    let (_, comparison) = csv_rows(
        &parent
            .join("direct/PC__C-VSS1_2026-11-01_01-00-00/SystemInformation/ShadowCopyFindings.csv"),
    );
    assert!(
        comparison
            .iter()
            .any(|row| row["Finding"] == "RegistryValueChanged")
    );
    ok(
        parent,
        &[
            "super-timeline",
            "-d",
            "direct",
            "-o",
            "events.csv",
            "-t",
            "csv",
            "--no-compression",
            "-Kq",
        ],
    );
    let guarded = run_at(
        parent,
        &[
            "super-timeline",
            "-d",
            "direct",
            "-o",
            "C/inside.csv",
            "-t",
            "csv",
            "--no-compression",
            "-Kq",
        ],
    );
    assert_ne!(guarded.code, 0);
    assert!(!root.join("inside.csv").exists());
    assert_eq!(fs::read_dir(&root).unwrap().count(), 3);
    assert_eq!(fs::read(old.join(HIVE)).unwrap(), inventory(true));
}
