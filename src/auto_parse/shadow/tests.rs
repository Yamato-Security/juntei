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

use super::{Kind, Source, rows};
use crate::auto_parse::{assign_output_folders, discover_hosts};
use crate::cli::AutoOutputType;
use serde_json::{Value, json};
use std::fs;
use std::path::Path;

const GUID: &str = "11111111-2222-3333-4444-555555555555";
const COPY: &str = "C-VSS-20261208T235959Z-11111111-2222-3333-4444-555555555555";

fn plan(root: &Path, sources: Value) {
    fs::create_dir_all(root.join("Kumade")).unwrap();
    fs::write(
        root.join("Kumade/Plan.json"),
        json!({"Sources":sources}).to_string(),
    )
    .unwrap();
}

#[test]
fn source_ids_and_volumes_are_scoped_to_a_collection_and_never_follow_plan_paths() {
    let temp = tempfile::tempdir().unwrap();
    let input = temp.path().join("exports");
    for run in ["first", "second"] {
        let export = input.join(run);
        for id in ["Volume-1", "Historical-2", "D"] {
            fs::create_dir_all(export.join(id)).unwrap();
        }
        plan(
            &export,
            json!([
               {"Id":"Volume-1", "Computer":"DESKTOP","Root":"C:\\"},
               {"Id":"D", "Computer":"DESKTOP","Root":"D:\\"},
               {"Id":"Historical-2","Computer":"desktop",
                "Snapshot":{"OriginalRoot":"\\\\?\\C:\\","OwnedByCollector":false,
                  "SnapshotId":GUID,"CreatedUtc":"2026-12-09T08:59:59.2+09:00"}},
               {"Id":"../outside","Computer":"OUTSIDE","Root":"../outside"}
            ]),
        );
    }
    fs::create_dir_all(temp.path().join("outside/Windows/System32")).unwrap();
    let mut hosts = discover_hosts(&input, 10).unwrap();
    assign_output_folders(&mut hosts);
    assert_eq!(hosts.len(), 6);
    for (run, group) in hosts.chunks(3).enumerate() {
        let computer = if run == 0 { "DESKTOP" } else { "DESKTOP_2" };
        assert!(group.iter().all(|h| h.computer == computer));
        let historical = group[2].shadow.as_ref().unwrap();
        assert_eq!(historical.kind, Kind::Historical);
        assert_eq!(historical.volume, "Volume-1");
        assert_eq!(historical.snapshot_id.as_deref(), Some(GUID));
        assert_eq!(
            historical.created.as_deref(),
            Some("2026-12-08T23:59:59.200Z")
        );
        assert_eq!(group[2].folder, format!("{computer}__Historical-2"));
    }
}

#[test]
fn conflicting_metadata_never_labels_evidence_as_a_different_snapshot() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("PC_2026-12-11_11-12-13");
    let root = path.as_path();
    let folder = root.join(COPY);
    fs::create_dir_all(&folder).unwrap();
    for bad in [
        json!({"SnapshotId":"33333333-2222-3333-4444-555555555555"}),
        json!({"CreatedUtc":"2026-12-07T23:59:59Z"}),
        json!({"OwnedByCollector":true}),
        json!({"OriginalRoot":"D:\\"}),
    ] {
        plan(root, json!([{"Id": COPY,"Snapshot":bad}]));
        assert!(discover_hosts(root, 10).is_err());
    }
    // A directly selected tree has no permission to read the parent plan.
    let mut selected = discover_hosts(&folder, 10).unwrap();
    assert_eq!(selected.len(), 1);
    assign_output_folders(&mut selected);
    assert_eq!(selected[0].folder, format!("PC__{COPY}"));
    assert_eq!(selected[0].shadow.as_ref().unwrap().kind, Kind::Historical);
}

#[test]
fn historical_only_nested_tree_has_no_live_baseline_even_when_selected_directly() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("HOST");
    let drive = root.join("C");
    let folder = drive.join("VSS1_2026-11-01_01-00-00");
    fs::create_dir_all(folder.join("Windows/System32")).unwrap();
    for path in [&root, &drive, &folder] {
        let hosts = discover_hosts(path, 10).unwrap();
        assert_eq!(hosts.len(), 1);
        let s = hosts[0].shadow.as_ref().unwrap();
        assert_eq!(s.kind, Kind::Historical);
        assert_eq!(s.volume, "C");
        assert_eq!(s.root, folder);
        assert!(s.snapshot_id.is_none());
    }
    fs::create_dir_all(drive.join("Windows/System32")).unwrap();
    let hosts = discover_hosts(&drive, 10).unwrap();
    assert_eq!(hosts.len(), 2);
    assert_eq!(hosts[0].shadow.as_ref().unwrap().exclude, [folder]);
}

#[test]
fn ordinary_exports_and_unrelated_metadata_keep_the_original_schema() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("HOST");
    fs::create_dir_all(root.join("C/Windows/System32")).unwrap();
    fs::create_dir_all(root.join("C/VSSbackup")).unwrap();
    fs::write(root.join("manifest.json"), "not a Kumade manifest").unwrap();
    plan(&root, json!([{"Id":"C", "Computer":"PC", "Root":"C:\\"}]));
    let hosts = discover_hosts(&root, 10).unwrap();
    assert_eq!(hosts.len(), 1);
    assert!(hosts[0].shadow.is_none());
}

#[test]
fn same_source_multiplicity_paths_and_payload_text_survive_pairing() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let db = redb::Database::create(root.join("comparison")).unwrap();
    let mut sources = Vec::new();
    let mut files = Vec::new();
    let prefixes = ["C", "newer", "older"].map(String::from);
    for (i, id) in prefixes.iter().enumerate() {
        let mut source = Source::new(root, &root.join(id), id, "C");
        if i > 0 {
            source.kind = Kind::Historical;
        }
        sources.push(source);
        let path = root.join(format!("{id}.jsonl"));
        let mut rows = String::new();
        let mut put = |file: &str, text: &str| {
            rows.push_str(
                &json!({"SourceFile":format!("./{id}/{file}"), "ValueData":text}).to_string(),
            );
            rows.push('\n');
        };
        for _ in 0..[2, 3, 1][i] {
            put("common", "same");
        }
        put("different-data", &format!("./{id}/literal"));
        put(&format!("{id}/different-file"), "same");
        fs::write(&path, rows).unwrap();
        files.push(rows::Parsed {
            source: i as u32,
            path,
            format: AutoOutputType::Jsonl,
            table: "sample".into(),
            artifact: "registry",
        });
    }
    rows::annotate(&db, &files, &sources.iter().collect::<Vec<_>>(), &prefixes).unwrap();
    let mut rows = Vec::new();
    for file in &files {
        file.visit(false, |r| {
            rows.push(r.clone());
            Ok(())
        })
        .unwrap();
    }
    assert_eq!(rows.len(), 12);
    assert_eq!(rows[0]["AlsoInShadowCopies"], json!(["newer", "older"]));
    assert_eq!(rows[1]["AlsoInShadowCopies"], json!(["newer"]));
    assert_eq!(rows.iter().filter(|r| super::duplicate(r)).count(), 3);
    assert!(rows[6]["DuplicateOf"].is_null());
    assert_eq!(rows[9]["DuplicateOf"], "C");
}

#[test]
fn normalize_secondary_evidence_and_extraction_paths_but_not_observed_values() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let db = redb::Database::create(root.join("comparison")).unwrap();
    let live = Source::new(root, &root.join("C"), "C", "C");
    let mut copy = Source::new(root, &root.join(COPY), COPY, "C");
    copy.kind = Kind::Historical;
    let prefixes = ["export/C".to_string(), format!("export/{COPY}")];
    for artifact in [
        "logfile",
        "recycle-bin",
        "defender-quarantine",
        "rdp-cache",
        "usb",
        "system-info",
        "scheduled-tasks",
    ] {
        let mut files = Vec::new();
        for (i, prefix) in prefixes.iter().enumerate() {
            let computer = if i == 0 { "PC" } else { "PC__copy" };
            let path = root
                .join(computer)
                .join("category")
                .join(format!("{artifact}.jsonl"));
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            let source = format!("./{prefix}/input");
            let out = format!("./{computer}/category/out");
            let data = match artifact {
                "logfile" => {
                    json!({"MFT-Source":source, "SourceFile":format!("./{prefix}/$LogFile")})
                }
                "recycle-bin" => json!({"RecycledFile":source}),
                "defender-quarantine" => json!({
                    "QuarantineFolder":source, "EntryFile":source, "ContentFile":source,
                    "ResourceRecordFile":source, "ExtractedFile":out,
                    "Content":{"File":source, "ExtractedFile":out, "SHA256":"same"}
                }),
                "rdp-cache" => json!({"TileImage":out,"Collage":out}),
                // Rows from SYSTEM or NTUSER.DAT also name the other hives they read.
                "usb" => json!({
                    "SourcePath":source, "SoftwarePath":format!("./{prefix}/SOFTWARE"),
                    "User":[{"User":"bob","SourcePath":format!("./{prefix}/Users/bob/NTUSER.DAT")}],
                    "SourceKeys":[
                        r"SYSTEM ControlSet001\Enum\USBSTOR\Disk",
                        format!(r"NTUSER.DAT (./{prefix}/Users/bob/NTUSER.DAT) Software\MountPoints2"),
                        format!(
                            r"NTUSER.DAT (.\{}\Users\bob\NTUSER.DAT) Software\MountPoints2",
                            prefix.replace('/', r"\")
                        ),
                    ],
                }),
                "system-info" => json!({
                    "SourcePath":source, "SoftwarePath":format!("./{prefix}/SOFTWARE"),
                    "SamPath":format!("./{prefix}/SAM"), "SecurityPath":format!("./{prefix}/SECURITY"),
                }),
                _ => json!({"Source":source}), // A task author's text is not a parser path.
            };
            fs::write(&path, data.to_string()).unwrap();
            files.push(rows::Parsed {
                source: i as u32,
                path,
                format: AutoOutputType::Jsonl,
                table: artifact.to_owned(),
                artifact,
            });
        }
        rows::annotate(&db, &files, &[&live, &copy], &prefixes).unwrap();
        let raw = fs::read_to_string(&files[1].path).unwrap();
        let linked: Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(
            super::duplicate(&linked),
            artifact != "scheduled-tasks",
            "{artifact}"
        );
        if artifact == "usb" {
            // Only the comparison ignores the folder. The table keeps its own paths.
            assert_eq!(
                linked["User"][0]["SourcePath"],
                format!("./export/{COPY}/Users/bob/NTUSER.DAT")
            );
            assert!(linked["SourceKeys"][1].as_str().unwrap().contains(COPY));
        }
        if artifact == "defender-quarantine" {
            assert_eq!(linked["Content"]["File"], format!("./export/{COPY}/input"));
            assert_eq!(
                linked["Content"]["ExtractedFile"],
                "./PC__copy/category/out"
            );
        }
    }
}
