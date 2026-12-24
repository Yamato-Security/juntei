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

//! `parse-file scheduled-tasks` and its `auto-parse` and `super-timeline` integration, on the
//! task files of `test_files/scheduled_tasks/`: public ones from Windows 10 and Windows Server
//! 2022 (`museum/`) and synthetic ones (`synthetic/`, written by `make_synthetic.py`, whose
//! values these tests check).

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::process::Command;

const SYNTHETIC: &str = "test_files/scheduled_tasks/synthetic";
const MUSEUM: &str = "test_files/scheduled_tasks/museum";
const TASKS: &str = "C/Windows/System32/Tasks";
const REGISTRATION: &str = "Scheduled task registration date (as written in the task)";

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

fn tasks(args: &[&str]) -> Run {
    let mut all = vec!["parse-file", "scheduled-tasks"];
    all.extend(args);
    all.extend(["-K", "-q"]);
    run(&all)
}

/// The records of `-t jsonl` on stdout.
fn rows(args: &[&str]) -> Vec<Value> {
    let mut all = args.to_vec();
    all.extend(["-t", "jsonl"]);
    let r = tasks(&all);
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
        .join(SYNTHETIC)
        .join(path)
}

/// The records of one task, in action order.
fn task<'a>(rows: &'a [Value], name: &str) -> Vec<&'a Value> {
    rows.iter()
        .filter(|row| text(row, "TaskName") == name)
        .collect()
}

fn problems(row: &Value) -> Vec<&str> {
    row["Problems"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p.as_str().unwrap())
        .collect()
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
                out.insert(
                    path.clone(),
                    digest.iter().map(|b| format!("{b:02x}")).collect(),
                );
            }
        }
    }
    out
}

fn copy_tree(from: &Path, to: &Path) {
    for entry in std::fs::read_dir(from).unwrap().flatten() {
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            std::fs::create_dir_all(&target).unwrap();
            copy_tree(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

#[test]
fn every_part_of_a_task_is_decoded() {
    let rows = rows(&["-d", SYNTHETIC]);
    let everything = task(&rows, r"\Everything");
    assert_eq!(everything.len(), 4);
    let exec = everything[0];
    for (field, value) in [
        ("RegistrationDate", "2024-03-05T09:14:22.1234567"),
        ("RegistrationTimeZone", "Local"),
        ("ActionType", "Exec"),
        ("Command", r#""C:\Program Files\Example Tool\tool.exe""#),
        (
            "Args",
            r#"--sync "C:\Users\analyst\Documents" > C:\ProgramData\Example\log.txt"#,
        ),
        ("WorkingDirectory", r"C:\ProgramData\Example"),
        ("User", r"HOST01\analyst"),
        ("UserSource", "Principal UserId"),
        ("LogonType", "Password"),
        ("RunLevel", "HighestAvailable"),
        ("Author", r"HOST01\analyst"),
        ("Description", "Every element of the schema, once."),
        ("URI", r"\Everything"),
        ("TaskSource", "Synthetic test"),
        ("TaskVersion", "2.1"),
        ("Documentation", "https://example.com/docs/everything"),
        (
            "SecurityDescriptor",
            "D:(A;;FA;;;BA)(A;;FA;;;SY)(A;;FR;;;AU)",
        ),
        ("Context", "Author"),
        ("UserID", r"HOST01\analyst"),
        ("TaskData", "task data & more"),
        ("Format", "XML"),
        ("FormatVersion", "1.6"),
        ("SourceFile", "C/Windows/System32/Tasks/Everything"),
    ] {
        assert_eq!(text(exec, field), value, "{field}");
    }
    assert_eq!(exec["Enabled"], true);
    assert_eq!(exec["Hidden"], true);
    assert_eq!(exec["ActionIndex"], 0);
    assert_eq!(exec["ActionCount"], 4);
    assert_eq!(exec["PathMatchesURI"], true);
    assert!(exec["GroupID"].is_null());
    assert!(problems(exec).is_empty(), "{:?}", problems(exec));
    assert_eq!(exec["UnknownXML"], json!([]));

    // The triggers in words, with each boundary as written and its basis.
    assert_eq!(
        exec["Triggers"],
        json!([
            "At startup, delay 2 minutes, time limit 1 hour",
            r"At logon of HOST01\analyst, delay 30 seconds, disabled",
            "On idle",
            "Once at 2024-03-06T03:00:00 (local time), until 2025-03-06T03:00:00Z, repeat every \
             5 minutes for 1 day, stop at the end of the repetition, random delay up to 10 minutes",
            "Every 3 days from 2024-03-05T09:00:00+09:00",
            "Every 2 weeks on Monday and Friday from 2024-03-04T22:30:00-05:00",
            "Monthly on days 1, 15 and the last day in January and July from \
             2024-01-01T00:00:00 (local time)",
            "Monthly on the first and last Tuesday in March and September from \
             2024-01-01T12:00:00Z",
            "On event Security: *[System[(EventID=4625)]] except Security: \
             *[EventData[Data[@Name='TargetUserName']='guest']], after 5 events within 10 \
             minutes, delay 1 minute",
            "At registration, delay 15 seconds",
            "On remote connect of any user",
            r"On session lock of NT AUTHORITY\SYSTEM",
            "On WNF state change 7508BCA3380C960C with data 01 at offset 0",
        ])
    );
    let details = exec["TriggerDetails"].as_array().unwrap();
    assert_eq!(details.len(), 13);
    assert_eq!(details[0]["ID"], "boot");
    assert_eq!(details[3]["StartBoundaryTimeZone"], "Local");
    assert_eq!(details[3]["EndBoundaryTimeZone"], "UTC");
    assert_eq!(details[3]["Repetition"]["StopAtDurationEnd"], "true");
    assert_eq!(details[5]["StartBoundaryTimeZone"], "-05:00");
    assert_eq!(
        details[6]["ScheduleByMonth"],
        json!({"DaysOfMonth": ["1", "15", "Last"], "Months": ["January", "July"]})
    );
    assert_eq!(
        details[8]["ValueQueries"][1],
        json!({"Name": "Source", "Value": "Event/EventData/Data[@Name='IpAddress']"})
    );
    assert_eq!(details[8]["MatchingElement"], "Event/System/Computer");
    assert_eq!(details[11]["UserID"], "S-1-5-18");
    assert_eq!(details[11]["User"], r"NT AUTHORITY\SYSTEM");
    assert_eq!(details[12]["StateName"], "7508BCA3380C960C");

    // Every setting, nested ones as objects.
    let settings = &exec["Settings"];
    assert_eq!(settings.as_object().unwrap().len(), 22);
    assert_eq!(
        settings["RestartOnFailure"],
        json!({"Interval": "PT5M", "Count": "3"})
    );
    assert_eq!(
        settings["NetworkSettings"]["ID"],
        "{6F5C6A2E-0000-4000-8000-000000000001}"
    );
    assert_eq!(settings["MaintenanceSettings"]["Deadline"], "P7D");
    assert_eq!(settings["ExecutionTimeLimit"], "PT0S");
    assert_eq!(settings["Volatile"], "false");

    assert_eq!(
        exec["PrincipalDetails"],
        json!([{
            "ID": "Author",
            "UserID": r"HOST01\analyst",
            "User": r"HOST01\analyst",
            "LogonType": "Password",
            "DisplayName": "Analyst",
            "RunLevel": "HighestAvailable",
            "ProcessTokenSID-Type": "Unrestricted",
            "RequiredPrivileges": ["SeBackupPrivilege", "SeDebugPrivilege"],
        }])
    );
    assert_eq!(exec["ActionDetails"]["ID"], "RunTool");

    // The other actions.
    let com = everything[1];
    assert_eq!(com["ActionIndex"], 1);
    assert_eq!(com["ActionType"], "ComHandler");
    assert_eq!(com["COM-ClassID"], "{0F87369F-A4E5-4CFC-BD3E-73E6154572DD}");
    assert_eq!(
        com["ActionData"],
        r#"<Settings mode="full"><Interval>5</Interval></Settings>"#
    );
    assert!(com["Command"].is_null());
    let mail = everything[2];
    assert_eq!(
        mail["ActionData"],
        "host01@example.com -> soc@example.com: Task finished"
    );
    assert_eq!(mail["ActionDetails"]["Body"], "First line\nsecond line");
    assert_eq!(
        mail["ActionDetails"]["HeaderFields"],
        json!([{"Name": "X-Priority", "Value": "1"}])
    );
    assert_eq!(
        mail["ActionDetails"]["Attachments"],
        json!([r"C:\ProgramData\Example\log.txt"])
    );
    assert_eq!(mail["ActionDetails"]["Bcc"], "audit@example.com");
    let message = everything[3];
    assert_eq!(message["ActionData"], "Notice: The sync is done.");
    assert_eq!(message["ActionDetails"]["Title"], "Notice");
}

#[test]
fn public_tasks_from_windows_10_and_server_2022_are_read() {
    let rows = rows(&["-d", MUSEUM]);
    assert_eq!(rows.len(), 15);
    assert!(rows.iter().all(|row| problems(row).is_empty()));
    assert!(rows.iter().all(|row| row["UnknownXML"] == json!([])));

    let game_over: Vec<&Value> = task(&rows, r"\GameOver");
    assert_eq!(game_over.len(), 2);
    let win10 = game_over
        .iter()
        .find(|row| text(row, "SourceFile").starts_with("Win10/"))
        .unwrap();
    assert_eq!(text(win10, "Command"), r"C:\TMP\mim.exe");
    assert_eq!(
        text(win10, "Args"),
        r"sekurlsa::LogonPasswords > C:\TMP\o.txt"
    );
    assert_eq!(text(win10, "User"), r"DESKTOP-TMKU40H\TestUser");
    assert_eq!(text(win10, "LogonType"), "InteractiveToken");
    assert_eq!(text(win10, "RegistrationDate"), "2022-03-10T15:59:03");
    assert_eq!(text(win10, "RegistrationTimeZone"), "Local");
    assert_eq!(
        win10["Triggers"],
        json!(["Once at 2022-03-10T15:59:00 (local time), repeat every 5 minutes indefinitely"])
    );
    let flash = task(&rows, r"\falshupdate22")[0];
    assert_eq!(text(flash, "Args"), r#"-WindowStyle Hidden -nop -c """#);
    assert_eq!(text(flash, "User"), r"WIN-FUDU2CKJOE8\Test");

    // A group as the principal (INTERACTIVE, from Juntei's SID names), a COM handler with data,
    // WNF, registration, logon and event triggers.
    let user_task = task(
        &rows,
        r"\Microsoft\Windows\CertificateServicesClient\UserTask",
    )[0];
    assert_eq!(text(user_task, "User"), "INTERACTIVE");
    assert_eq!(text(user_task, "UserSource"), "Principal GroupId");
    assert_eq!(text(user_task, "GroupID"), "S-1-5-4");
    assert_eq!(text(user_task, "ActionData"), "USER");
    assert_eq!(user_task["Triggers"].as_array().unwrap().len(), 4);
    assert_eq!(
        user_task["Triggers"][0],
        "On WNF state change F510BCA32A1E890D"
    );
    assert!(text(user_task, "Author").starts_with("$(@%SystemRoot%"));
    let assist = task(
        &rows,
        r"\Microsoft\Windows\RemoteAssistance\RemoteAssistanceTask",
    )[0];
    assert_eq!(text(assist, "WorkingDirectory"), "%windir%");
    assert_eq!(assist["Hidden"], true);
    assert_eq!(
        assist["Triggers"][0],
        "On event System: *[System[Provider[@Name='Microsoft-Windows-GroupPolicy'] and \
         EventID=1502]], delay 15 seconds"
    );
    let login = task(&rows, r"\Microsoft\Windows\PushToInstall\LoginCheck")[0];
    assert_eq!(login["Enabled"], false);
    assert_eq!(login["TriggerDetails"][0]["EndBoundaryTimeZone"], "-08:00");
    let color = task(
        &rows,
        r"\Microsoft\Windows\WindowsColorSystem\Calibration Loader",
    )[0];
    assert_eq!(color["Triggers"][1], "On console connect of any user");
    let xbox = task(&rows, r"\Microsoft\XblGameSave\XblGameSaveTask")[0];
    assert_eq!(xbox["Triggers"], json!(["On idle, disabled"]));
    let winsat = task(&rows, r"\Microsoft\Windows\Maintenance\WinSAT")[0];
    assert_eq!(text(winsat, "User"), r"BUILTIN\Administrators");
    assert_eq!(
        winsat["Settings"]["MaintenanceSettings"]["Exclusive"],
        "true"
    );
}

#[test]
fn damaged_and_unusual_files_keep_what_was_read() {
    let r = tasks(&["-d", SYNTHETIC, "-t", "jsonl"]);
    assert_eq!(r.code, 0, "{}", r.all());
    let rows: Vec<Value> = r
        .stdout
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    // Files that are not task definitions are named on stderr, not records.
    assert!(
        r.stderr
            .contains("Not read: C/Windows/System32/Tasks/Empty: empty"),
        "{}",
        r.stderr
    );
    assert!(
        r.stderr.contains(
            "Not read: C/Windows/System32/Tasks/NotATask: the root element is <QueryList>, not \
             <Task>"
        ),
        "{}",
        r.stderr
    );
    assert!(task(&rows, r"\NotATask").is_empty());
    assert_eq!(
        rows.iter()
            .filter(|row| row["ActionIndex"] == 0 || row["ActionIndex"].is_null())
            .count(),
        11
    );

    // Cut short inside an argument: the part read is kept.
    let truncated = task(&rows, r"\Truncated");
    assert_eq!(truncated.len(), 1);
    assert_eq!(text(truncated[0], "Command"), "powershell.exe");
    assert_eq!(text(truncated[0], "Args"), "-NoProfile ");
    assert_eq!(truncated[0]["Hidden"], true);
    assert_eq!(
        problems(truncated[0]),
        ["The XML ends inside Task/Actions/Exec/Arguments (cut short?); what was read is kept"]
    );
    // A mismatched end tag: what was read before it is kept, and the line is named.
    let malformed = task(&rows, r"\Malformed");
    assert_eq!(malformed.len(), 1);
    assert!(malformed[0]["ActionType"].is_null());
    assert_eq!(
        text(malformed[0], "RegistrationDate"),
        "2024-03-05T10:02:11+09:00"
    );
    assert!(problems(malformed[0])[0].starts_with("The XML is not well-formed at line 14:"));
    // Entities are never expanded.
    let entities = task(&rows, r"\Entities")[0];
    assert_eq!(text(entities, "Description"), "&secret;");
    assert_eq!(text(entities, "Args"), "&undefined;");
    assert_eq!(problems(entities).len(), 3);
    // Elements the schema does not have are kept as written; nothing is lost silently.
    let unknown = task(&rows, r"\Unknown");
    assert_eq!(unknown.len(), 4);
    assert_eq!(
        unknown[0]["UnknownXML"],
        json!([
            "Task/@x:origin: tool",
            "Task/RegistrationInfo: <x:Ticket>INC-1001</x:Ticket>",
            "Task/RegistrationInfo: <Author>Second author</Author>",
            "Task/Triggers/TimeTrigger[1]/@flavor: extra",
            "Task/Triggers/TimeTrigger[1]: <Colour>blue</Colour>",
            "Task/Triggers/FutureTrigger[1]: <Something>1</Something>",
            "Task/Settings: <Shiny>true</Shiny>",
            "Task: <Extension>kept as written</Extension>",
            "Task/Actions/Exec[1]: <x:Note>extra</x:Note>",
            r"Task/Actions/RunScript[1]: <Path>C:\script.vbs</Path>",
        ])
    );
    assert_eq!(text(unknown[0], "Author"), "First author");
    assert_eq!(text(unknown[0], "Args"), "/c echo AB");
    assert!(unknown[0]["Enabled"].is_null());
    assert!(unknown[0]["RegistrationTimeZone"].is_null());
    assert!(unknown[0]["User"].is_null());
    assert_eq!(text(unknown[3], "ActionType"), "RunScript");
    let listed = problems(unknown[0]);
    for needle in [
        "RegistrationInfo/Date is not a date and time: \"last tuesday\"",
        "Trigger 1 StartBoundary is not a date and time: \"2024-13-40T25:00:00\"",
        "Trigger 2 (CalendarTrigger) has no schedule",
        "Trigger 3 is not a trigger type the schema has: FutureTrigger",
        "Action 2 (Exec) has no Command",
        "Action 3 (ComHandler) has no ClassId",
        "Action 4 is not an action type the schema has: RunScript",
        "Settings/Enabled is not true or false: \"maybe\"",
        "The actions' Context \"Nobody\" names no principal",
    ] {
        assert!(listed.contains(&needle), "{needle}: {listed:?}");
    }
    // A task without actions is one record.
    let none = task(&rows, r"\NoActions");
    assert_eq!(none.len(), 1);
    assert!(none[0]["ActionIndex"].is_null());
    assert_eq!(none[0]["ActionCount"], 0);
    assert_eq!(text(none[0], "RegistrationTimeZone"), "UTC");
    assert!(problems(none[0]).contains(&"The Actions element has no actions"));
    // Two principals: the actions' Context chooses one.
    let contexts = task(&rows, r"\Folder\Contexts");
    assert_eq!(contexts.len(), 2);
    assert_eq!(
        text(contexts[1], "Command"),
        r"%windir%\system32\defrag.exe"
    );
    assert_eq!(text(contexts[1], "User"), r"NT AUTHORITY\SYSTEM");
    assert_eq!(
        contexts[1]["PrincipalDetails"][0]["Group"],
        r"BUILTIN\Users"
    );
    assert_eq!(
        problems(contexts[0]),
        ["The task has 2 principals; the schema allows one"]
    );
    // UTF-16 big endian, UTF-16 without a byte order mark and NUL padding, and UTF-8.
    let big = task(&rows, r"\BigEndian")[0];
    assert_eq!(text(big, "RegistrationTimeZone"), "+09:00");
    assert!(problems(big).is_empty());
    let padded = task(&rows, r"\Padded");
    assert_eq!(padded.len(), 2);
    assert_eq!(problems(padded[0])[0], "32 NUL characters follow the XML");
    let export = task(&rows, r"\Folder\Renamed Export")[0];
    assert_eq!(export["PathMatchesURI"], false);
    assert_eq!(text(export, "URI"), r"\Original Name");
    assert_eq!(
        text(export, "Description"),
        "Exported with schtasks /query /xml and saved as UTF-8 – “quoted”."
    );
    assert_eq!(export["Enabled"], false);
    assert_eq!(text(export, "User"), "INTERACTIVE");
    assert!(export["RegistrationDate"].is_null());
}

#[test]
fn csv_and_json_hold_the_same_values() {
    let dir = tempfile::tempdir().unwrap();
    for input in [SYNTHETIC, MUSEUM] {
        let out = dir.path().join("tasks.csv");
        let r = tasks(&["-d", input, "-o", out.to_str().unwrap(), "-C"]);
        assert_eq!(r.code, 0, "{}", r.all());
        let (header, csv) = csv_rows(&out);
        let json = rows(&["-d", input]);
        assert_eq!(csv.len(), json.len());
        assert_eq!(header[0], "RegistrationDate");
        for (row, record) in csv.iter().zip(&json) {
            let keys: Vec<&String> = record.as_object().unwrap().keys().collect();
            assert_eq!(header.iter().collect::<Vec<_>>(), keys);
            for (key, value) in record.as_object().unwrap() {
                let expected = match value {
                    Value::Null => String::new(),
                    Value::String(s) => s.clone(),
                    Value::Array(items) if items.iter().all(Value::is_string) => items
                        .iter()
                        .map(|i| i.as_str().unwrap())
                        .collect::<Vec<_>>()
                        .join("; "),
                    Value::Array(items) if items.is_empty() => String::new(),
                    Value::Object(map) if map.is_empty() => String::new(),
                    other => other.to_string(),
                };
                assert_eq!(row[key], expected, "{key}");
            }
        }
    }
    let pretty = dir.path().join("tasks.json");
    let r = tasks(&[
        "-d",
        SYNTHETIC,
        "-o",
        pretty.to_str().unwrap(),
        "-t",
        "json",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    let text = std::fs::read_to_string(&pretty).unwrap();
    assert!(text.starts_with("{\n  \"RegistrationDate\""));
}

#[test]
fn the_summary_counts_tasks_and_lists_what_tasks_outside_microsoft_run() {
    let r = tasks(&["-d", MUSEUM]);
    assert_eq!(r.code, 0, "{}", r.all());
    for needle in [
        "Task files: 15",
        "Tasks: 15 (disabled: 1, hidden: 1)",
        "Actions: Exec: 11, ComHandler: 4",
        "Run as: NT AUTHORITY\\SYSTEM: 7,",
        "Actions of tasks outside \\Microsoft\\: 5",
        r"\GameOver: C:\TMP\mim.exe sekurlsa::LogonPasswords > C:\TMP\o.txt  [DESKTOP-TMKU40H\TestUser]",
        r#"\falshupdate22: powershell.exe -WindowStyle Hidden -nop -c ""  [WIN-FUDU2CKJOE8\Test]"#,
        "To save every record, add -o <FILE>",
    ] {
        assert!(r.stdout.contains(needle), "{needle}\n{}", r.stdout);
    }
    assert!(!r.stdout.contains("defrag.exe"), "{}", r.stdout);
    let r = tasks(&["-d", SYNTHETIC]);
    for needle in [
        "Files that are not task definitions: 2",
        "Tasks with problems (see Problems): 7",
        "Tasks with elements the schema does not have (see UnknownXML): 1",
        "Tasks whose URI is not their file's path: 1",
        r"\Folder\Renamed Export  (URI \Original Name)",
        r"\Unknown: (no command) no command",
        "Actions: Exec: 12, ComHandler: 2, SendEmail: 1, ShowMessage: 1, other: 1",
    ] {
        assert!(r.stdout.contains(needle), "{needle}\n{}", r.stdout);
    }
}

#[test]
fn blank_xml_fields_do_not_hide_the_filename_group_or_missing_actions() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Export.xml");
    let xml = r#"<Task>
        <RegistrationInfo><URI/></RegistrationInfo>
        <Principals><Principal id="p"><UserId> </UserId><GroupId>Operators</GroupId></Principal></Principals>
        <Actions Context="p"><Exec><Command> </Command></Exec>
            <ComHandler><ClassId/></ComHandler></Actions></Task>"#;
    std::fs::write(&path, xml).unwrap();
    let records = rows(&["-f", path.to_str().unwrap()]);
    assert_eq!(records.len(), 2);
    let row = &records[0];
    assert_eq!(row["TaskName"], r"\Export.xml");
    assert_eq!(row["User"], "Operators");
    assert_eq!(row["UserSource"], "Principal GroupId");
    assert_eq!(row["Command"], " ");
    assert!(problems(row).contains(&"Action 1 (Exec) has no Command"));
    assert!(problems(row).contains(&"Action 2 (ComHandler) has no ClassId"));
    let folder = dir.path().join(TASKS);
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("Scheduled");
    std::fs::write(&path, xml).unwrap();
    let records = rows(&["-f", path.to_str().unwrap()]);
    assert_eq!(records[0]["TaskName"], r"\Scheduled");
    assert!(records[0]["PathMatchesURI"].is_null());
}

#[test]
fn one_file_is_read_with_f() {
    // An export outside the Tasks folder: the task is named by its URI.
    let rows = rows(&["-f", &format!("{SYNTHETIC}/exports/Updater.xml")]);
    assert_eq!(rows.len(), 1);
    assert_eq!(text(&rows[0], "TaskName"), r"\Updater");
    assert_eq!(text(&rows[0], "SourceFile"), "Updater.xml");
    assert!(rows[0]["PathMatchesURI"].is_null());
    assert_eq!(
        text(&rows[0], "Args"),
        "-NoProfile -WindowStyle Hidden -EncodedCommand \
         SQBFAFgAIAAoAE4AZQB3AC0ATwBiAGoAZQBjAHQAIABOAGUAdAAuAFcAZQBiAEMAbABpAGUAbgB0ACkA"
    );
    // A file in a Tasks folder: named by its path.
    let rows = self::rows(&["-f", &format!("{SYNTHETIC}/{TASKS}/Folder/Renamed Export")]);
    assert_eq!(text(&rows[0], "TaskName"), r"\Folder\Renamed Export");
    assert_eq!(text(&rows[0], "SourceFile"), "Renamed Export");
    // A file that is not a task: no records, exit status 1.
    let r = tasks(&["-f", &format!("{SYNTHETIC}/{TASKS}/NotATask")]);
    assert_eq!(r.code, 1, "{}", r.all());
    assert!(r.all().contains("Not read: NotATask:"), "{}", r.all());
    assert!(
        r.all().contains("No scheduled tasks were found"),
        "{}",
        r.all()
    );
}

#[test]
fn a_copied_tasks_folder_is_read_and_other_folders_are_not() {
    let dir = tempfile::tempdir().unwrap();
    let copy = dir.path().join("Tasks");
    std::fs::create_dir_all(&copy).unwrap();
    copy_tree(&fixture(TASKS), &copy);
    let rows = rows(&["-d", copy.to_str().unwrap()]);
    assert_eq!(task(&rows, r"\Folder\Contexts").len(), 2);
    assert_eq!(
        text(task(&rows, r"\Folder\Contexts")[0], "SourceFile"),
        "Folder/Contexts"
    );
    // A Tasks folder higher up the path, such as a case folder, does not make every
    // file below the input a task.
    let case = copy.join("case-1");
    std::fs::create_dir_all(&case).unwrap();
    copy_tree(&fixture(TASKS), &case);
    let r = tasks(&["-d", case.to_str().unwrap()]);
    assert_eq!(r.code, 1, "{}", r.all());

    let other = dir.path().join("exports");
    std::fs::create_dir_all(&other).unwrap();
    copy_tree(&fixture(TASKS), &other);
    let r = tasks(&["-d", other.to_str().unwrap()]);
    assert_eq!(r.code, 1, "{}", r.all());
    assert!(
        r.all()
            .contains("No scheduled task files (Windows\\System32\\Tasks) were found"),
        "{}",
        r.all()
    );
}

#[test]
fn other_inputs_and_outputs_are_refused() {
    let r = tasks(&["-f", "test_files/does-not-exist"]);
    assert_eq!(r.code, 1);
    assert!(r.all().contains("The file does not exist"), "{}", r.all());
    let r = tasks(&["-d", "test_files/does-not-exist"]);
    assert_eq!(r.code, 1);
    assert!(
        r.all().contains("The directory does not exist"),
        "{}",
        r.all()
    );

    // An input file is never the output, even with -C.
    let dir = tempfile::tempdir().unwrap();
    let evidence = dir.path().join("C/Windows/System32/Tasks");
    std::fs::create_dir_all(&evidence).unwrap();
    copy_tree(&fixture(TASKS), &evidence);
    let target = evidence.join("Updater");
    let before = std::fs::read(&target).unwrap();
    let r = tasks(&[
        "-d",
        dir.path().to_str().unwrap(),
        "-o",
        target.to_str().unwrap(),
        "-C",
    ]);
    assert_eq!(r.code, 1, "{}", r.all());
    assert_eq!(std::fs::read(&target).unwrap(), before);
}

#[cfg(unix)]
#[test]
fn linked_task_files_do_not_attribute_external_commands_to_a_host() {
    let dir = tempfile::tempdir().unwrap();
    let evidence = dir.path().join("C/Windows/System32/Tasks");
    std::fs::create_dir_all(&evidence).unwrap();
    let external = dir.path().join("outside.xml");
    std::fs::write(
        &external,
        "<Task><Actions><Exec><Command>outside</Command></Exec></Actions></Task>",
    )
    .unwrap();
    let link = evidence.join("Other");
    std::os::unix::fs::symlink(&external, &link).unwrap();
    for (flag, path) in [("-d", &evidence), ("-f", &link)] {
        let r = tasks(&[flag, path.to_str().unwrap(), "-t", "jsonl"]);
        assert_eq!(r.code, 1, "{}", r.all());
        assert!(r.stdout.is_empty(), "{}", r.all());
        assert!(r.stderr.contains("symbolic link"), "{}", r.all());
    }
}

#[test]
fn help_names_the_command_and_its_options() {
    let r = run(&["parse-file", "scheduled-tasks", "-h"]);
    assert_eq!(r.code, 0, "{}", r.all());
    for needle in [
        "juntei parse-file scheduled-tasks <INPUT> [OPTIONS]",
        r"Windows\System32\Tasks",
        "--directory <DIR>",
        "--file <FILE>",
        "--output <FILE>",
        "--output-type <TYPE>",
        "--clobber",
    ] {
        assert!(r.stdout.contains(needle), "{needle}: {}", r.stdout);
    }
    let r = run(&["parse-file", "-h"]);
    assert!(r.stdout.contains("scheduled-tasks"), "{}", r.stdout);
}

#[test]
fn auto_parse_saves_tasks_under_persistence_and_only_registration_dates_reach_the_timeline() {
    let dir = tempfile::tempdir().unwrap();
    let evidence = dir.path().join("evidence");
    std::fs::create_dir_all(evidence.join("HOST1/C")).unwrap();
    std::fs::create_dir_all(evidence.join("HOST2/C/Windows/System32")).unwrap();
    copy_tree(&fixture("C"), &evidence.join("HOST1/C"));
    // An export outside the Tasks folder is not part of the inventory.
    copy_tree(&fixture("exports"), &evidence.join("HOST1/C"));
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

    let (header, rows) = csv_rows(&output.join("HOST1/Persistence/ScheduledTasks.csv"));
    assert_eq!(header[0], "RegistrationDate");
    assert_eq!(rows.len(), 19);
    assert!(
        rows.iter()
            .all(|row| row["SourceFile"].starts_with("Windows/System32/Tasks/"))
    );
    let updater = rows
        .iter()
        .find(|row| row["TaskName"] == r"\Updater")
        .unwrap();
    assert_eq!(updater["Hidden"], "true");
    assert_eq!(updater["User"], r"HOST01\analyst");
    assert!(!output.join("HOST2/Persistence/ScheduledTasks.csv").exists());

    let manifest: Value =
        serde_json::from_str(&std::fs::read_to_string(output.join("manifest.json")).unwrap())
            .unwrap();
    let task = manifest["Tasks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|task| {
            task["Artifact"] == "scheduled-tasks"
                && task["Purpose"] == "artifact"
                && task["Comp"] == "HOST1"
        })
        .unwrap();
    assert_eq!(task["Category"], "Persistence");
    assert_eq!(task["Status"], "succeeded", "{task}");
    assert_eq!(task["Command"][1], "parse-file");
    assert_eq!(task["Command"][2], "scheduled-tasks");

    let combined: Vec<Value> = std::fs::read_to_string(&timeline)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .filter(|record: &Value| record["Artifact"] == "scheduled-tasks")
        .collect();
    assert_eq!(combined.len(), 19);

    // super-timeline: one event per action at its task's registration date, and nothing else.
    // Dates without an offset need --assume-offset; trigger boundaries never become events.
    let mut events = Vec::new();
    for extra in [None, Some(["--assume-offset", "+09:00"])] {
        let out = dir.path().join("super.jsonl");
        let mut args = vec![
            "super-timeline",
            "--no-compression",
            "-d",
            output.to_str().unwrap(),
            "--artifact",
            "scheduled-tasks",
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
    // Updater, BigEndian, Truncated and Malformed (+09:00), Folder\Contexts and Padded (two
    // actions each) and NoActions (UTC).
    assert_eq!(events[0].len(), 9, "{:?}", events[0]);
    // And Everything (four actions) and Entities, in local time.
    assert_eq!(events[1].len(), 14, "{:?}", events[1]);
    for event in &events[1] {
        assert_eq!(event["Artifact"], "scheduled-tasks");
        assert_eq!(event["TimestampType"], REGISTRATION);
        assert_eq!(event["Comp"], "HOST1");
    }
    let updater = events[1].iter().find(|e| e["Path"] == r"\Updater").unwrap();
    assert_eq!(text(updater, "Timestamp"), "2024-03-05T01:02:11.000000000Z");
    assert_eq!(text(updater, "User"), r"HOST01\analyst");
    let everything: Vec<&Value> = events[1]
        .iter()
        .filter(|e| e["Path"] == r"\Everything")
        .collect();
    assert_eq!(everything.len(), 4);
    assert!(
        everything
            .iter()
            .all(|e| text(e, "Timestamp") == "2024-03-05T00:14:22.123456700Z")
    );
    // No boundary of any trigger is an event time.
    let times: Vec<&str> = events[1].iter().map(|e| text(e, "Timestamp")).collect();
    for boundary in [
        "2024-03-05T01:05:00.000000000Z",
        "2025-03-06T03:00:00.000000000Z",
        "2024-03-05T00:00:00.000000000Z",
    ] {
        assert!(!times.contains(&boundary), "{boundary}");
    }
}
