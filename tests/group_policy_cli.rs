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

//! End-to-end tests use synthetic policy files. No commands, templates or preferences are applied.
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn run(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_juntei"))
        .current_dir(dir)
        .args(["parse-file", "group-policy", "-q", "-K"])
        .args(args)
        .output()
        .unwrap()
}

fn json_rows(dir: &Path, args: &[&str]) -> Vec<Value> {
    let r = run(dir, args);
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    serde_json::Deserializer::from_slice(&r.stdout)
        .into_iter()
        .map(Result::unwrap)
        .collect()
}

fn write(dir: &Path, path: &str, bytes: impl AsRef<[u8]>) {
    let file = dir.join(path);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, bytes).unwrap();
}

fn wide(s: &str) -> Vec<u8> {
    s.encode_utf16().flat_map(u16::to_le_bytes).collect()
}

fn pol_entry(name: &str, kind: u32, data: &[u8]) -> Vec<u8> {
    let mut bytes = wide(&format!("[Software\\Policy;Test\0;{name}\0;"));
    bytes.extend(kind.to_le_bytes());
    bytes.extend(wide(";"));
    bytes.extend((data.len() as u32).to_le_bytes());
    bytes.extend(wide(";"));
    bytes.extend(data);
    bytes.extend(wide("]"));
    bytes
}

#[test]
fn policy_bytes_are_length_delimited_and_keep_types_directives_and_raw_evidence() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path();
    let mut pol = b"PReg\x01\0\0\0".to_vec();
    for (name, kind, data) in [
        ("", 1, wide("確認\0")),
        ("Number", 4, u32::MAX.to_le_bytes().to_vec()),
        ("Binary", 3, vec![b']', 0, b';', 0, b'[']),
        ("Several", 7, wide("one\0two\0\0")),
        ("Large", 11, u64::MAX.to_le_bytes().to_vec()),
        ("**Del.Example", 1, wide("\0")),
        ("**DeleteValues", 1, wide("a;b\0")),
        ("Broken", 4, vec![1, 2, 3]),
        ("**SecureKey", 4, 1u32.to_le_bytes().to_vec()),
        ("Unknown", 99, vec![0xff, 0xee]),
    ] {
        pol.extend(pol_entry(name, kind, &data));
    }
    let path = "Windows/System32/GroupPolicy/Machine/Registry.POL";
    write(dir, path, &pol);
    let rows = json_rows(dir, &["-f", path, "-t", "jsonl"]);
    assert_eq!(rows.len(), 10);
    assert_eq!(rows[0]["PolicySource"], "LocalPolicy");
    assert_eq!(rows[0]["KeyPath"], r"Software\Policy;Test");
    assert_eq!(rows[0]["ValueName"], "");
    assert_eq!(rows[0]["ValueData"], "確認");
    assert_eq!(rows[1]["ValueData"], u32::MAX);
    assert_eq!(rows[2]["ValueData"], "5d003b005b");
    assert_eq!(rows[3]["ValueData"], serde_json::json!(["one", "two"]));
    assert_eq!(rows[4]["ValueData"], u64::MAX);
    assert_eq!(rows[5]["Action"], "DeleteValue");
    assert_eq!(rows[6]["Action"], "DeleteValues");
    assert_eq!(rows[7]["ValueData"], "010203");
    assert!(!rows[7]["Problems"].as_array().unwrap().is_empty());
    assert_eq!(rows[8]["Action"], "SecureKey");
    assert_eq!(rows[9]["ValueData"], "ffee");
    assert_eq!(rows[9]["Raw"]["TypeCode"], 99);
    let r = run(dir, &["-d", ".", "-t", "csv"]);
    assert!(r.status.success());
    let mut csv = csv::Reader::from_reader(&r.stdout[..]);
    let fields = csv.headers().unwrap().clone();
    assert!(fields.iter().eq(rows[0].as_object().unwrap().keys()));
    let i = fields.iter().position(|k| k == "ValueData").unwrap();
    assert_eq!(
        &csv.records().nth(3).unwrap().unwrap()[i],
        r#"["one","two"]"#
    );
    assert!(!run(dir, &["-f", path, "-o", path, "-C"]).status.success());
    assert_eq!(fs::read(dir.join(path)).unwrap(), pol);
}

#[test]
fn caches_keep_gpo_identity_script_pairs_and_template_settings() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path();
    const BASE: &str = "Windows/System32/GroupPolicy/DataStore/0/sysvol/example.test/Policies/{11111111-2222-3333-4444-5555555555aa}";
    write(
        dir,
        &format!("{BASE}/GPT.INI"),
        "[General]\r\nVersion=65539\r\ndisplayName=Example\r\n",
    );
    write(
        dir,
        &format!("{BASE}/Machine/Microsoft/Windows NT/SecEdit/GptTmpl.inf"),
        wide(
            "\u{feff}[System Access]\nMinimumPasswordLength = 14\n[Privilege Rights]\nSeServiceLogonRight=*S-1-5-11\n[Registry Values]\nMACHINE\\Software\\Policy\\Flag=4,1\n[File Security]\n\"C:\\Users\",0,\"D:AI\"\n",
        ),
    );
    write(
        dir,
        &format!("{BASE}/User/Scripts/psscripts.ini"),
        wide(
            "[Logon]\n1Parameters=--key=a;b\n1CmdLine=hello.ps1\n0CmdLine=初期化.ps1\n0Parameters=\n0CmdLine=second.ps1\n0Parameters=two\n[Logoff]\n0CmdLine=cleanup.ps1\n",
        ),
    );
    write(
        dir,
        "Windows/System32/GroupPolicyUsers/S-1-5-21-100/User/Scripts/scripts.ini",
        "[Logon]\n0CmdLine=start.cmd\n",
    );
    write(
        dir,
        "Windows/SYSVOL/domain/Policies/{11111111-2222-3333-4444-5555555555aa}/gpo.cmt",
        wide("Example policy"),
    );
    write(dir, "Documents/scripts.ini", "unrelated");
    write(dir, "Documents/Drives.xml", "unrelated");
    let rows = json_rows(dir, &["-d", ".", "-t", "json"]);
    assert_eq!(rows.len(), 12);
    let cached: Vec<_> = rows
        .iter()
        .filter(|v| v["PolicySource"] == "DataStore")
        .collect();
    assert_eq!(cached.len(), 10);
    assert!(
        cached
            .iter()
            .all(|v| v["GPO-GUID"] == "11111111-2222-3333-4444-5555555555AA"
                && v["Domain"] == "example.test")
    );
    let version = rows.iter().find(|r| r["Name"] == "Version").unwrap();
    assert_eq!(version["UserVersion"], 1);
    assert_eq!(version["MachineVersion"], 3);
    assert!(version["Scope"].is_null());
    assert!(rows.iter().any(|r| r["ValueName"] == "Flag"
        && r["ValueType"] == "REG_DWORD"
        && r["ValueData"] == "1"));
    assert!(
        rows.iter()
            .any(|r| r["Name"] == "MinimumPasswordLength" && r["ValueData"] == "14")
    );
    let scripts: Vec<_> = cached
        .iter()
        .filter(|v| v["RecordType"] == "Script")
        .collect();
    assert_eq!(scripts.len(), 4);
    assert_eq!(scripts[0]["Command"], "初期化.ps1");
    assert_eq!(scripts[1]["Parameters"], "two");
    assert_eq!(scripts[2]["Parameters"], "--key=a;b");
    assert!(scripts[3]["Parameters"].is_null());
    assert!(
        rows.iter()
            .any(|r| r["PolicySource"] == "LocalUserPolicy" && r["UserSID"] == "S-1-5-21-100")
    );
    assert!(
        rows.iter()
            .any(|r| r["PolicySource"] == "SYSVOL" && r["ValueData"] == "Example policy")
    );
}

#[test]
fn preference_xml_keeps_targeting_and_task_details_but_masks_passwords() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path();
    let base = "Users/Alice/AppData/Local/Microsoft/Group Policy/History/{11111111-2222-3333-4444-555555555555}/User/Preferences";
    write(
        dir,
        &format!("{base}/Drives/Drives.xml"),
        r#"<Drives>
      <Drive name="Projects &amp; Teams" changed="2026-05-01 12:13:14" uid="{22222222-3333-4444-5555-666666666666}" disabled="1">
        <Properties action="U" path="\\files\Projects" cpassword="private1"/>
        <Filters><FilterGroup name="staff" /></Filters></Drive></Drives>"#,
    );
    write(
        dir,
        &format!("{base}/Registry/Registry.xml"),
        r#"<RegistrySettings>
      <Collection><Registry name="Flag"><Properties action="R" hive="HKEY_CURRENT_USER" key="Software\Test" name="ABC" type="REG_DWORD" value="1"/></Registry></Collection>
      </RegistrySettings>"#,
    );
    write(
        dir,
        &format!("{base}/ScheduledTasks/ScheduledTasks.xml"),
        wide(
            r#"<ScheduledTasks>
      <TaskV2 name="Task"><Properties><Task><Actions><Exec><Command>Example.exe</Command>
      <Arguments>a &amp; b</Arguments></Exec></Actions><Password>private2</Password></Task></Properties></TaskV2></ScheduledTasks>"#,
        ),
    );
    let rows = json_rows(dir, &["-d", ".", "-t", "jsonl"]);
    assert_eq!(rows.len(), 3);
    let rendered = serde_json::to_string(&rows).unwrap();
    assert!(!rendered.contains("private"));
    assert!(rendered.contains("[redacted]") && rendered.contains("FilterGroup"));
    assert_eq!(rows[0]["Name"], "Projects & Teams");
    assert_eq!(rows[0]["Changed"], "2026-05-01T12:13:14Z");
    assert_eq!(rows[0]["User"], "Alice");
    assert_eq!(rows[0]["PolicySource"], "PreferenceHistory");
    assert_eq!(rows[0]["Action"], "Update");
    assert_eq!(rows[0]["GPO-GUID"], "11111111-2222-3333-4444-555555555555");
    assert_eq!(rows[1]["KeyPath"], r"HKEY_CURRENT_USER\Software\Test");
    assert_eq!(rows[1]["Action"], "Replace");
    assert_eq!(rows[2]["Command"], "Example.exe");
    assert_eq!(rows[2]["Parameters"], "a & b");
}

#[test]
fn standalone_metadata_does_not_treat_parent_folders_as_policy_scope() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path();
    write(dir, "user/GPT.ini", "[General]\nVersion=1\n");
    write(dir, "Machine/GPT.ini", "[General]\nVersion=2\n");
    write(
        dir,
        "User/Preferences/Drives/Drives.xml",
        r#"<Drives><Drive name="Test"><Properties action="D"/></Drive></Drives>"#,
    );
    let rows = json_rows(dir, &["-d", ".", "-t", "jsonl"]);
    assert_eq!(rows.len(), 3);
    for r in &rows {
        if r["RecordType"] == "PolicyMetadata" {
            assert!(r["Scope"].is_null());
        } else {
            assert_eq!(r["Scope"], "User");
        }
    }
}

#[test]
fn sorted_timeline_keeps_same_name_preferences_with_the_same_edit_time() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path();
    write(
        dir,
        "Drives.xml",
        r#"<Drives>
        <Drive name="Projects" changed="2026-05-01 12:13:14" uid="{11111111-2222-3333-4444-555555555555}"><Properties path="\\one\share"/></Drive>
        <Drive name="Projects" changed="2026-05-01 12:13:14" uid="{22222222-3333-4444-5555-666666666666}"><Properties path="\\two\share"/></Drive>
        <Drive name="Projects" changed="2026-05-01 12:13:14"><Properties path="\\three\share"/></Drive>
        <Drive name="Projects" changed="2026-05-01 12:13:14"><Properties path="\\four\share"/></Drive>
    </Drives>"#,
    );
    assert!(
        run(dir, &["-f", "Drives.xml", "-o", "items.csv"])
            .status
            .success()
    );
    let r = Command::new(env!("CARGO_BIN_EXE_juntei"))
        .current_dir(dir)
        .args([
            "super-timeline",
            "-f",
            "items.csv",
            "--input-artifact",
            "group-policy",
            "--computer",
            "PC",
            "--sort",
            "--no-compression",
            "-t",
            "jsonl",
            "-o",
            "events.jsonl",
            "-K",
        ])
        .output()
        .unwrap();
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    let events = fs::read_to_string(dir.join("events.jsonl")).unwrap();
    let rows: Vec<Value> = events
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
    assert_eq!(rows.len(), 4);
    for target in [
        r"\\one\share",
        r"\\two\share",
        r"\\three\share",
        r"\\four\share",
    ] {
        assert!(rows.iter().any(|r| r["Path"] == target));
    }
}

#[test]
fn damaged_inputs_are_reported_without_dropping_intact_siblings() {
    let d = tempfile::tempdir().unwrap();
    let dir = d.path();
    let mut pol = b"PReg\x01\0\0\0".to_vec();
    pol.extend(pol_entry("ok", 4, &1u32.to_le_bytes()));
    let mut bad = pol_entry("bad", 3, &[]);
    let size = bad.len() - 8;
    bad[size..size + 4].copy_from_slice(&u32::MAX.to_le_bytes());
    pol.extend(bad);
    write(dir, "Registry.pol", pol);
    write(
        dir,
        "Machine/Preferences/Groups.xml",
        r#"<!DOCTYPE Root [<!ENTITY injected "not data">]><Root>&injected;</Root>"#,
    );
    write(dir, "gpt.ini", "[General]\nVersion=1");
    let r = run(dir, &["-d", ".", "-t", "jsonl"]);
    let stderr = String::from_utf8_lossy(&r.stderr);
    assert!(!r.status.success());
    assert!(
        stderr.contains("DTD") && stderr.contains("Truncated"),
        "{stderr}"
    );
    let rows: Vec<Value> = serde_json::Deserializer::from_slice(&r.stdout)
        .into_iter()
        .map(Result::unwrap)
        .collect();
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().any(|v| v["Version"] == 1));
    assert!(rows.iter().any(|v| v["ValueName"] == "ok"));
    for invalid in [
        "<R><Child>",
        "<a/><b/>",
        "<a>&unknown;</a>",
        "<a attr='x' attr='y'/>",
    ] {
        write(dir, "Broken.xml", invalid);
        assert!(
            !run(dir, &["-f", "Broken.xml", "-t", "jsonl"])
                .status
                .success()
        );
    }
}
