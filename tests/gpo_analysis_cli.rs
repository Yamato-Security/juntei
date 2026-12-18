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

//! `gpo-analysis` against the public ntds.dit of `test_files/ntds/` (its README names the source
//! and the independent readings the values below were checked against), with synthetic SYSVOL
//! folders and transaction logs.

use flate2::read::GzDecoder;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;

struct Run {
    code: i32,
    out: String,
}

fn run(args: &[&str]) -> Run {
    let out = Command::new(env!("CARGO_BIN_EXE_juntei"))
        .args(args)
        .output()
        .expect("juntei runs");
    Run {
        code: out.status.code().unwrap_or(-1),
        out: format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    }
}

fn arg(path: &Path) -> &str {
    path.to_str().unwrap()
}

/// The museum database and its logs, decompressed into `dir`.
fn unpack(dir: &Path) -> PathBuf {
    std::fs::create_dir_all(dir).unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("test_files/ntds/museum");
    for name in ["ntds.dit", "edb.log", "edb.chk"] {
        let mut data = Vec::new();
        GzDecoder::new(std::fs::File::open(source.join(format!("{name}.gz"))).unwrap())
            .read_to_end(&mut data)
            .unwrap();
        std::fs::write(dir.join(name), data).unwrap();
    }
    dir.join("ntds.dit")
}

fn sha256(path: &Path) -> String {
    let digest = Sha256::digest(std::fs::read(path).unwrap());
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

fn jsonl(path: &Path) -> Vec<Value> {
    std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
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

fn gpo<'a>(rows: &'a [Value], name: &str) -> &'a Value {
    rows.iter()
        .find(|r| r["DisplayName"] == name)
        .unwrap_or_else(|| panic!("no GPO {name}"))
}

fn utf16(text: &str) -> Vec<u8> {
    let mut out = vec![0xff, 0xfe];
    out.extend(text.encode_utf16().flat_map(u16::to_le_bytes));
    out
}

const DDP: &str = "{31B2F340-016D-11D2-945F-00C04FB984F9}";
const RDP: &str = "{D4FC302A-E668-4E39-B591-8727A952E04C}";
const ORPHAN: &str = "{0BADC0DE-0000-4000-8000-000000000001}";

/// SYSVOL as a domain controller keeps it: the Default Domain Policy as AD has it, `RDP
/// Available` with a newer GPT.INI and settings AD doesn't list, and a folder AD doesn't know.
fn sysvol(root: &Path) -> PathBuf {
    let policies = root.join("Windows/SYSVOL/domain/Policies");
    let ddp = policies.join(DDP);
    std::fs::create_dir_all(ddp.join("MACHINE")).unwrap();
    std::fs::write(ddp.join("GPT.INI"), "[General]\r\nVersion=3\r\n").unwrap();
    let rdp = policies.join(RDP);
    std::fs::create_dir_all(rdp.join("Machine/Scripts/Startup")).unwrap();
    std::fs::create_dir_all(rdp.join("Machine/Preferences/ScheduledTasks")).unwrap();
    std::fs::write(
        rdp.join("GPT.INI"),
        "[General]\r\nVersion=2\r\ndisplayName=New Group Policy Object\r\n",
    )
    .unwrap();
    std::fs::write(
        rdp.join("Machine/Scripts/scripts.ini"),
        utf16("\r\n[Startup]\r\n0CmdLine=update.bat\r\n0Parameters=\r\n"),
    )
    .unwrap();
    std::fs::write(
        rdp.join("Machine/Scripts/Startup/update.bat"),
        "@echo off\r\n",
    )
    .unwrap();
    std::fs::write(
        rdp.join("Machine/Preferences/ScheduledTasks/ScheduledTasks.xml"),
        r#"<?xml version="1.0" encoding="utf-8"?>
<ScheduledTasks clsid="{CC63F200-7309-4ba0-B154-A71CD118DBCC}"><ImmediateTaskV2 clsid="{9756B581-76EC-4169-9AFC-0CA8D43ADB5F}" name="sync" changed="2020-09-18 22:40:00" uid="{1}"><Properties action="C" name="sync" runAs="NT AUTHORITY\System"><Task version="1.3"><Principals><Principal id="Author"><UserId>NT AUTHORITY\System</UserId></Principal></Principals><Actions Context="Author"><Exec><Command>powershell.exe</Command><Arguments>-enc AAAA</Arguments></Exec></Actions></Task></Properties></ImmediateTaskV2></ScheduledTasks>"#,
    )
    .unwrap();
    let orphan = policies.join(ORPHAN);
    std::fs::create_dir_all(&orphan).unwrap();
    std::fs::write(orphan.join("GPT.INI"), "[General]\r\nVersion=65536\r\n").unwrap();
    policies
}

#[test]
fn the_museum_database_alone() {
    let temp = tempfile::tempdir().unwrap();
    let ntds = unpack(&temp.path().join("NTDS"));
    let before: Vec<String> = ["ntds.dit", "edb.log", "edb.chk"]
        .iter()
        .map(|n| sha256(&temp.path().join("NTDS").join(n)))
        .collect();
    let out = temp.path().join("out");
    let r = run(&[
        "gpo-analysis",
        "-f",
        arg(&ntds),
        "-o",
        arg(&out),
        "-t",
        "jsonl",
        "-K",
    ]);
    assert_eq!(r.code, 0, "{}", r.out);
    assert!(
        r.out
            .contains("Recovered with transaction logs (in memory): 1"),
        "{}",
        r.out
    );
    assert!(!r.out.contains("Dirty database:"), "{}", r.out);
    assert!(r.out.contains("GPOs: 3 (0 deleted)"), "{}", r.out);
    let after: Vec<String> = ["ntds.dit", "edb.log", "edb.chk"]
        .iter()
        .map(|n| sha256(&temp.path().join("NTDS").join(n)))
        .collect();
    assert_eq!(before, after, "the inputs must not change");
    assert_eq!(
        before[0],
        "f52d58444ad2968cdf1781ed737a16637e40923732f37327bb2d7e7cc2736886"
    );

    let gpos = jsonl(&out.join("GPO-GPOs.jsonl"));
    assert_eq!(gpos.len(), 3);
    let ddp = gpo(&gpos, "Default Domain Policy");
    assert_eq!(ddp["GUID"], DDP);
    assert_eq!(ddp["VersionNumber"], 3);
    assert_eq!(ddp["UserVersion"], 0);
    assert_eq!(ddp["ComputerVersion"], 3);
    assert_eq!(ddp["Created"], "2020-09-17T17:56:03Z");
    assert_eq!(ddp["VersionChanged"], "2020-09-17T18:05:45Z");
    assert_eq!(ddp["OwnerName"], "C137\\Domain Admins");
    assert_eq!(ddp["AffectedComputers"], 2);
    assert_eq!(ddp["InScopeUsers"], 9);
    assert_eq!(ddp["HalfEmpty"], 9, "no user settings: version 0");
    assert_eq!(ddp["Links"], 1);
    let rdp = gpo(&gpos, "RDP Available");
    assert_eq!(rdp["Created"], "2020-09-18T22:31:05Z");
    assert_eq!(rdp["Links"], 0);
    let tags: Vec<&str> = rdp["Tags"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t.as_str().unwrap())
        .collect();
    assert_eq!(tags, ["Unlinked", "InTransactionLog"]);
    assert_eq!(rdp["TransactionLogHits"], 9);
    assert!(gpos.iter().all(|g| g["SysvolFolder"].is_null()));

    let affected = jsonl(&out.join("GPO-Affected.jsonl"));
    assert_eq!(affected.len(), 3);
    let dc: Vec<&Value> = affected
        .iter()
        .filter(|r| r["AccountName"] == "CITADEL-DC01$")
        .collect();
    assert_eq!(dc.len(), 2);
    assert_eq!(dc[0]["GPO"], "Default Domain Controllers Policy");
    assert_eq!(dc[0]["Precedence"], 1);
    assert_eq!(dc[1]["Precedence"], 2);
    assert_eq!(dc[0]["DomainController"], true);
    assert_eq!(dc[0]["AllowedBy"], "Authenticated Users (S-1-5-11)");
    let desktop = affected
        .iter()
        .find(|r| r["AccountName"] == "DESKTOP-SDN1RPT$")
        .unwrap();
    assert_eq!(
        desktop["ObjectDN"],
        "CN=DESKTOP-SDN1RPT,CN=Computers,DC=C137,DC=local"
    );
    assert_eq!(desktop["Inheritance"], "Linked to the object's container");
    assert_eq!(desktop["WMI-FilterResult"], "No WMI filter");
    assert_eq!(desktop["HostEvidence"], "No host evidence");

    let links = jsonl(&out.join("GPO-Links.jsonl"));
    assert_eq!(links.len(), 2);
    assert!(
        links
            .iter()
            .all(|l| l["Applies"] == "Yes" && l["LinkOrder"] == 1)
    );
    assert_eq!(links[0]["LinksChangedOn"], "CITADEL-DC01");

    let permissions = jsonl(&out.join("GPO-Permissions.jsonl"));
    assert_eq!(permissions.len(), 31);
    assert!(permissions.iter().all(|p| p["UnexpectedEditor"] == false));
    assert_eq!(
        permissions
            .iter()
            .filter(|p| p["ObjectTypeName"] == "Apply Group Policy")
            .count(),
        3
    );

    let changes = jsonl(&out.join("GPO-Changes.jsonl"));
    assert_eq!(changes.len(), 48);
    let version = changes
        .iter()
        .find(|c| c["GPO-GUID"] == RDP && c["Attribute"] == "versionNumber")
        .unwrap();
    assert_eq!(version["Version"], 2);
    assert_eq!(version["Changed"], "2020-09-18T22:32:40Z");
    assert_eq!(version["OriginatingDC"], "CITADEL-DC01");
    assert_eq!(version["InvocationState"], "retired");
    assert_eq!(version["InvocationRetiredTime"], "2020-09-19T01:22:40Z");

    let problems = jsonl(&out.join("GPO-Problems.jsonl"));
    let text: Vec<&str> = problems
        .iter()
        .map(|p| p["Problem"].as_str().unwrap())
        .collect();
    assert!(
        text.iter()
            .any(|t| t.contains("recovered the dirty database in memory") && t.contains("edb.log")),
        "{text:?}"
    );
    assert!(
        text.iter()
            .any(|t| t.contains("generations from 3") && t.contains("all present")),
        "{text:?}"
    );
    let logs = jsonl(&out.join("GPO-TransactionLogs.jsonl"));
    assert_eq!(logs.len(), 2);
    let hits = jsonl(&out.join("GPO-TransactionLogHits.jsonl"));
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0]["GPO-GUID"], RDP);
    assert_eq!(hits[0]["UTF16-Hits"], 9);
    assert!(jsonl(&out.join("GPO-WMIFilters.jsonl")).is_empty());
    assert!(jsonl(&out.join("GPO-Orphans.jsonl")).is_empty());
    assert_eq!(std::fs::read_dir(&out).unwrap().count(), 13);
}

#[test]
fn sysvol_logs_and_cross_source_findings() {
    let temp = tempfile::tempdir().unwrap();
    let collection = temp.path().join("CITADEL-DC01");
    unpack(&collection.join("Windows/NTDS"));
    // a later log that names a GPO only SYSVOL has
    let mut log = vec![0u8; 8];
    log[4..8].copy_from_slice(&4u32.to_le_bytes());
    log.extend(ORPHAN.encode_utf16().flat_map(u16::to_le_bytes));
    std::fs::write(collection.join("Windows/NTDS/edb00004.log"), &log).unwrap();
    sysvol(&collection);
    let out = temp.path().join("out");
    // -d finds the database and SYSVOL in the collection
    let r = run(&[
        "gpo-analysis",
        "-d",
        arg(&collection),
        "-o",
        arg(&out),
        "-K",
        "-q",
    ]);
    assert_eq!(r.code, 0, "{}", r.out);
    assert!(
        r.out
            .contains("SYSVOL GPO folders: 3 (1 AD/SYSVOL version mismatches)"),
        "{}",
        r.out
    );
    let (header, gpos) = csv_rows(&out.join("GPO-GPOs.csv"));
    assert_eq!(header[0], "GUID");
    let rdp = gpos.iter().find(|g| g["GUID"] == RDP).unwrap();
    assert_eq!(rdp["SysvolVersion"], "2");
    assert!(
        rdp["VersionMismatch"]
            .starts_with("Yes (AD user 0, computer 1; GPT.INI user 0, computer 2)")
    );
    assert!(
        rdp["UnregisteredExtensions"].contains("{42B5FAAE-6536-11D2-AE5A-0000F87571E3} Scripts")
    );
    assert!(rdp["UnregisteredExtensions"].contains("Preferences: Scheduled Tasks"));
    assert_eq!(
        rdp["Tags"],
        "VersionMismatch | Unlinked | InTransactionLog | UnregisteredExtension"
    );
    let ddp = gpos.iter().find(|g| g["GUID"] == DDP).unwrap();
    assert_eq!(ddp["VersionMismatch"], "No");
    let ddcp = gpos
        .iter()
        .find(|g| g["DisplayName"] == "Default Domain Controllers Policy")
        .unwrap();
    assert!(ddcp["Tags"].contains("NoSysvolFolder"));

    // the rows of parse-file group-policy, with the GPO's name and tags
    let (header, settings) = csv_rows(&out.join("GPO-Settings.csv"));
    assert_eq!(header[..3], ["Host", "GPO", "RecordType"]);
    assert_eq!(header.last().unwrap(), "Tags");
    let task = settings
        .iter()
        .find(|s| s["RecordType"] == "Preference" && s["Section"] == "ImmediateTaskV2")
        .unwrap();
    assert_eq!(task["GPO"], "RDP Available");
    assert_eq!(task["GPO-GUID"], RDP);
    assert_eq!(task["PolicySource"], "SYSVOL");
    assert_eq!(task["Command"], "powershell.exe");
    assert_eq!(task["Parameters"], "-enc AAAA");
    assert_eq!(task["Changed"], "2020-09-18T22:40:00Z");
    assert_eq!(task["Tags"], "ImmediateTask");
    let script = settings
        .iter()
        .find(|s| s["RecordType"] == "Script")
        .unwrap();
    assert_eq!(script["Command"], "update.bat");
    assert_eq!(script["Section"], "Startup");
    let (_, files) = csv_rows(&out.join("GPO-Files.csv"));
    let bat = files
        .iter()
        .find(|f| f["Path"] == "Machine\\Scripts\\Startup\\update.bat")
        .unwrap();
    assert_eq!(bat["Tags"], "ExecutableOrScript");
    assert_eq!(bat["SHA256"].len(), 64);

    let (_, orphans) = csv_rows(&out.join("GPO-Orphans.csv"));
    let findings: Vec<(&str, &str)> = orphans
        .iter()
        .map(|o| (o["Finding"].as_str(), o["GPO-GUID"].as_str()))
        .collect();
    assert!(
        findings.contains(&("SYSVOL folder without a GPO in ntds.dit", ORPHAN)),
        "{findings:?}"
    );
    assert!(
        findings.contains(&(
            "GPO without a SYSVOL folder",
            "{6AC1786C-016F-11D2-945F-00C04FB984F9}"
        )),
        "{findings:?}"
    );
    let orphan = orphans.iter().find(|o| o["GPO-GUID"] == ORPHAN).unwrap();
    assert_eq!(orphan["InNTDS"], "No");
    assert_eq!(orphan["TransactionLogHits"], "1");
    let (_, hits) = csv_rows(&out.join("GPO-TransactionLogHits.csv"));
    let hit = hits.iter().find(|h| h["GPO-GUID"] == ORPHAN).unwrap();
    assert_eq!(hit["File"], "edb00004.log");
    assert!(hit["Meaning"].starts_with("Not in ntds.dit"));
    let (_, affected) = csv_rows(&out.join("GPO-Affected.csv"));
    let desktop = affected
        .iter()
        .find(|r| r["AccountName"] == "DESKTOP-SDN1RPT$")
        .unwrap();
    assert_eq!(desktop["HostEvidence"], "No host evidence");
}

#[test]
fn options_and_refusals() {
    let temp = tempfile::tempdir().unwrap();
    let ntds = unpack(&temp.path().join("NTDS"));
    let out = temp.path().join("out");
    let r = run(&[
        "gpo-analysis",
        "-f",
        arg(&ntds),
        "-o",
        arg(&out),
        "-t",
        "json",
        "-K",
        "--no-affected",
    ]);
    assert_eq!(r.code, 0, "{}", r.out);
    assert!(!out.join("GPO-Affected.json").exists());
    let text = std::fs::read_to_string(out.join("GPO-GPOs.json")).unwrap();
    let gpos: Vec<Value> = serde_json::Deserializer::from_str(&text)
        .into_iter::<Value>()
        .map(Result::unwrap)
        .collect();
    assert_eq!(gpos.len(), 3);
    assert_eq!(
        gpo(&gpos, "Default Domain Policy")["AffectedComputers"],
        2,
        "counts stay complete"
    );
    // an existing output needs -C
    let r = run(&["gpo-analysis", "-f", arg(&ntds), "-o", arg(&out), "-K"]);
    assert_eq!(r.code, 1);
    assert!(r.out.contains("already exists"), "{}", r.out);
    let r = run(&[
        "gpo-analysis",
        "-f",
        arg(&ntds),
        "-o",
        arg(&out),
        "-K",
        "-C",
        "--affected-limit",
        "1",
    ]);
    assert_eq!(r.code, 0, "{}", r.out);
    let (_, affected) = csv_rows(&out.join("GPO-Affected.csv"));
    assert_eq!(affected.len(), 2, "one row per GPO");
    // output inside an evidence directory that is searched is refused
    let inside = temp.path().join("NTDS/out");
    let r = run(&[
        "gpo-analysis",
        "-d",
        arg(&temp.path().join("NTDS")),
        "-o",
        arg(&inside),
        "-K",
    ]);
    assert_eq!(r.code, 1);
    assert!(r.out.contains("must be outside the evidence"), "{}", r.out);
    // a directory without a database: the message auto-parse reads as "skipped"
    let empty = temp.path().join("empty");
    std::fs::create_dir_all(&empty).unwrap();
    let r = run(&["gpo-analysis", "-d", arg(&empty), "-K"]);
    assert_eq!(r.code, 1);
    assert!(
        r.out
            .contains("No Active Directory databases (ntds.dit) were found"),
        "{}",
        r.out
    );
    // not a database
    let bogus = temp.path().join("bogus/ntds.dit");
    std::fs::create_dir_all(bogus.parent().unwrap()).unwrap();
    std::fs::write(&bogus, vec![0u8; 8192]).unwrap();
    let r = run(&["gpo-analysis", "-f", arg(&bogus), "-K"]);
    assert_eq!(r.code, 1);
    assert!(r.out.contains("Could not analyze"), "{}", r.out);
}

/// auto-parse finds the domain controller's database and SYSVOL, puts the tables under
/// LateralMovement, converts their times with -Z, and super-timeline labels their events.
#[test]
fn auto_parse_and_super_timeline() {
    let temp = tempfile::tempdir().unwrap();
    let evidence = temp.path().join("evidence");
    let windows = evidence.join("CITADEL-DC01/C/Windows");
    std::fs::create_dir_all(windows.join("System32")).unwrap();
    unpack(&windows.join("NTDS"));
    sysvol(&evidence.join("CITADEL-DC01/C"));
    let out = temp.path().join("parsed");
    let r = run(&[
        "auto-parse",
        "-d",
        arg(&evidence),
        "-o",
        arg(&out),
        "-K",
        "-q",
        "-Z",
        "+09:00",
    ]);
    assert_eq!(r.code, 0, "{}", r.out);
    let category = out.join("CITADEL-DC01/LateralMovement");
    let (_, gpos) = csv_rows(&category.join("GPO-GPOs.csv"));
    assert_eq!(gpos.len(), 3);
    let rdp = gpos.iter().find(|g| g["GUID"] == RDP).unwrap();
    assert_eq!(rdp["Created"], "2020-09-19T07:31:05+09:00");
    assert!(rdp["VersionMismatch"].starts_with("Yes"));
    for table in [
        "Affected",
        "Changes",
        "Settings",
        "Orphans",
        "TransactionLogHits",
        "Problems",
    ] {
        assert!(
            category.join(format!("GPO-{table}.csv")).is_file(),
            "{table}"
        );
    }
    let manifest: Value =
        serde_json::from_str(&std::fs::read_to_string(out.join("manifest.json")).unwrap()).unwrap();
    let task = manifest["Tasks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["Artifact"] == "gpo-analysis")
        .unwrap();
    assert_eq!(task["Status"], "succeeded");
    assert_eq!(task["Category"], "LateralMovement");
    assert_eq!(task["EseLogReplay"][0]["Replay"], "applied");
    assert_eq!(task["OutputFiles"].as_array().unwrap().len(), 13);

    let timeline = temp.path().join("timeline.csv");
    let r = run(&[
        "super-timeline",
        "-d",
        arg(&out),
        "-o",
        arg(&timeline),
        "-K",
        "-q",
    ]);
    assert_eq!(r.code, 0, "{}", r.out);
    let mut text = String::new();
    GzDecoder::new(std::fs::File::open(temp.path().join("timeline.csv.gz")).unwrap())
        .read_to_string(&mut text)
        .unwrap();
    assert!(text.contains("GPO created"), "{text}");
    assert!(text.contains("GPO versionNumber last changed (replication metadata)"));

    // JSON output keeps the tables in their own folder, each listed for super-timeline
    let json_out = temp.path().join("parsed-json");
    let r = run(&[
        "auto-parse",
        "-d",
        arg(&evidence),
        "-o",
        arg(&json_out),
        "-t",
        "jsonl",
        "-K",
        "-q",
    ]);
    assert_eq!(r.code, 0, "{}", r.out);
    let gpos = jsonl(&json_out.join("CITADEL-DC01/LateralMovement/GPO/GPO-GPOs.jsonl"));
    assert_eq!(gpos.len(), 3);
    assert_eq!(gpos[0]["Artifact"], "gpo-analysis");
}

#[test]
fn each_controller_uses_only_its_own_sysvol() {
    let temp = tempfile::tempdir().unwrap();
    let evidence = temp.path().join("collection");
    let out = temp.path().join("reports");
    // Same domain and default GUIDs, but two different replicas of SYSVOL.
    for (dc, version) in [("DC1", 3), ("DC2", 42)] {
        let root = evidence.join(dc).join("C");
        unpack(&root.join("Windows/NTDS"));
        let policies = root.join("Windows/SYSVOL/domain/Policies");
        std::fs::create_dir_all(policies.join(DDP)).unwrap();
        std::fs::write(
            policies.join(DDP).join("GPT.INI"),
            format!("[General]\r\nVersion={version}\r\n"),
        )
        .unwrap();
        if dc == "DC2" {
            std::fs::create_dir_all(policies.join(ORPHAN)).unwrap();
            std::fs::write(
                policies.join(ORPHAN).join("GPT.INI"),
                "[General]\r\nVersion=1\r\n",
            )
            .unwrap();
        }
    }
    let r = run(&["gpo-analysis", "-d", arg(&evidence), "-o", arg(&out), "-K"]);
    assert_eq!(r.code, 0, "{}", r.out);
    for (dc, version) in [("DC1", "3"), ("DC2", "42")] {
        let report = out.join(format!("{dc}_C_Windows_NTDS_ntds"));
        let (_, gpos) = csv_rows(&report.join("GPO-GPOs.csv"));
        assert_eq!(
            gpos.iter().find(|g| g["GUID"] == DDP).unwrap()["SysvolVersion"],
            version
        );
        let (_, orphans) = csv_rows(&report.join("GPO-Orphans.csv"));
        assert_eq!(orphans.iter().any(|g| g["GPO-GUID"] == ORPHAN), dc == "DC2");
        let (_, files) = csv_rows(&report.join("GPO-Files.csv"));
        assert_eq!(files.len(), if dc == "DC1" { 1 } else { 2 });
        assert!(
            files
                .iter()
                .all(|g| Path::new(&g["Folder"]).starts_with(evidence.join(dc)))
        );
    }
    assert!(r.out.contains("SYSVOL GPO folders: 3 "), "{}", r.out);
}

#[test]
fn sysvol_on_a_sibling_drive_cannot_cross_to_another_controller() {
    let temp = tempfile::tempdir().unwrap();
    let evidence = temp.path().join("collection");
    let out = temp.path().join("reports");
    unpack(&evidence.join("DC01/C/Windows/NTDS"));
    for host in ["DC01", "DC02"] {
        std::fs::create_dir_all(evidence.join(host).join("C/Windows/System32")).unwrap();
    }
    // Only DC01 has a database. DC02 has SYSVOL on its own, separate D: volume.
    sysvol(&evidence.join("DC02/D"));
    // Another incomplete collection lacks even a Windows directory.
    sysvol(&evidence.join("DC03/D"));
    let r = run(&["gpo-analysis", "-d", arg(&evidence), "-o", arg(&out), "-K"]);
    assert_eq!(r.code, 0, "{}", r.out);
    assert!(r.out.contains("SYSVOL GPO folders: 0 "), "{}", r.out);
    assert!(r.out.contains("Skipping SYSVOL folder"), "{}", r.out);
    assert!(
        csv_rows(&out.join("GPO-GPOs.csv"))
            .1
            .iter()
            .all(|g| g["SysvolFolder"].is_empty())
    );
}

#[test]
fn a_foreign_sysvol_is_not_assigned_to_the_local_domain() {
    let temp = tempfile::tempdir().unwrap();
    let ntds = unpack(&temp.path().join("NTDS"));
    let policies = temp.path().join("SYSVOL/foreign.example/Policies");
    std::fs::create_dir_all(policies.join(DDP)).unwrap();
    std::fs::write(
        policies.join(DDP).join("GPT.INI"),
        "[General]\r\nVersion=99\r\n",
    )
    .unwrap();
    let out = temp.path().join("reports");
    let r = run(&[
        "gpo-analysis",
        "-f",
        arg(&ntds),
        "--sysvol",
        arg(&policies),
        "-o",
        arg(&out),
        "-K",
    ]);
    assert_eq!(r.code, 0, "{}", r.out);
    let (_, gpos) = csv_rows(&out.join("GPO-GPOs.csv"));
    assert!(
        gpos.iter()
            .all(|g| g["SysvolVersion"].is_empty() && !g["Tags"].contains("NoSysvolFolder"))
    );
    assert!(csv_rows(&out.join("GPO-Orphans.csv")).1.is_empty());
    assert!(csv_rows(&out.join("GPO-Files.csv")).1[0]["GPO"].is_empty());
}

#[test]
fn clobber_replaces_a_table_without_modifying_its_other_hard_links() {
    let temp = tempfile::tempdir().unwrap();
    let ntds = unpack(&temp.path().join("NTDS"));
    let out = temp.path().join("out");
    std::fs::create_dir(&out).unwrap();
    let unrelated = temp.path().join("original.csv");
    std::fs::write(&unrelated, b"original").unwrap();
    std::fs::hard_link(&unrelated, out.join("GPO-GPOs.csv")).unwrap();
    let r = run(&[
        "gpo-analysis",
        "-f",
        arg(&ntds),
        "-o",
        arg(&out),
        "-C",
        "-K",
    ]);
    assert_eq!(r.code, 0, "{}", r.out);
    assert_eq!(std::fs::read(&unrelated).unwrap().len(), 8);
    assert_eq!(csv_rows(&out.join("GPO-GPOs.csv")).1.len(), 3);
}

#[test]
fn split_ntds_logs_replay_only_for_their_database_and_raw_mode_still_searches() {
    let temp = tempfile::tempdir().unwrap();
    let windows = temp.path().join("DC/Windows");
    let ntds = unpack(&windows.join("NTDS"));
    let logs = windows.join("Logs");
    std::fs::create_dir(&logs).unwrap();
    let log = logs.join("edb.log");
    std::fs::rename(windows.join("NTDS/edb.log"), &log).unwrap();
    let hashes = (sha256(&ntds), sha256(&log));
    for raw in [false, true] {
        let out = temp.path().join(if raw { "raw" } else { "replayed" });
        let mut args = vec!["gpo-analysis", "-f", arg(&ntds), "-o", arg(&out), "-K"];
        if raw {
            args.push("--no-log-replay");
        }
        let r = run(&args);
        assert_eq!(r.code, 0, "{}", r.out);
        assert_eq!(r.out.contains("Dirty database:"), raw, "{}", r.out);
        assert_eq!(
            r.out.contains("recovered the dirty database in memory"),
            !raw,
            "{}",
            r.out
        );
        let (_, records) = csv_rows(&out.join("GPO-TransactionLogs.csv"));
        assert!(records.iter().any(|r| r["File"] == "edb.log"));
        assert_eq!(csv_rows(&out.join("GPO-GPOs.csv")).1.len(), 3);
    }
    // A different stream with the same name is neither recovery nor GUID evidence.
    std::fs::write(logs.join("edb00008.log"), [0; 4096]).unwrap();
    let out = temp.path().join("unrelated");
    let r = run(&["gpo-analysis", "-f", arg(&ntds), "-o", arg(&out), "-K"]);
    assert_eq!(r.code, 0, "{}", r.out);
    assert!(
        !csv_rows(&out.join("GPO-TransactionLogs.csv"))
            .1
            .iter()
            .any(|r| r["File"] == "edb00008.log")
    );
    assert_eq!(hashes, (sha256(&ntds), sha256(&log)));
}
