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

//! `parse-ese ntds` against the public databases of `test_files/ntds/` (its README names the
//! sources and the independent readings the values below were checked against), with truncated
//! and corrupted copies made here, and its `auto-parse` and `super-timeline` integration.

use base64::Engine;
use flate2::read::GzDecoder;
use serde_json::Value;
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

fn arg(path: &Path) -> &str {
    path.to_str().unwrap()
}

fn gunzip(path: &Path) -> Vec<u8> {
    let mut data = Vec::new();
    GzDecoder::new(std::fs::File::open(path).unwrap())
        .read_to_end(&mut data)
        .unwrap();
    data
}

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("test_files/ntds")
        .join(name)
}

/// The museum database and its logs, decompressed into `dir`.
fn museum(dir: &Path) -> PathBuf {
    std::fs::create_dir_all(dir).unwrap();
    for name in ["ntds.dit", "edb.log", "edb.chk"] {
        std::fs::write(
            dir.join(name),
            gunzip(&fixture(&format!("museum/{name}.gz"))),
        )
        .unwrap();
    }
    dir.join("ntds.dit")
}

/// GOAD's database (clean shutdown, no logs), decompressed into `dir`.
fn goad(dir: &Path) -> PathBuf {
    std::fs::create_dir_all(dir).unwrap();
    let path = dir.join("ntds.dit");
    std::fs::write(&path, gunzip(&fixture("goad/ntds.dit.gz"))).unwrap();
    path
}

fn jsonl(text: &str) -> Vec<Value> {
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn records(path: &Path, extra: &[&str]) -> Vec<Value> {
    let mut args = vec!["parse-ese", "ntds", "-f", arg(path), "-t", "jsonl"];
    args.extend(extra);
    let r = run(&args);
    assert_eq!(r.code, 0, "{}", r.stderr);
    jsonl(&r.stdout)
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or("")
}

fn strings(value: &Value, key: &str) -> Vec<String> {
    value[key]
        .as_array()
        .unwrap_or_else(|| panic!("{key} is not an array: {value}"))
        .iter()
        .map(|v| v.as_str().unwrap().to_owned())
        .collect()
}

fn find<'a>(rows: &'a [Value], key: &str, value: &str) -> &'a Value {
    rows.iter()
        .find(|r| text(r, key) == value)
        .unwrap_or_else(|| panic!("no record with {key} {value}"))
}

fn count(rows: &[Value], key: &str, value: &str) -> usize {
    rows.iter().filter(|r| text(r, key) == value).count()
}

const C137: &str = "S-1-5-21-2232410529-1445159330-2725690660";
const SEVENKINGDOMS: &str = "S-1-5-21-227512471-3105770690-3802255443";
const NORTH: &str = "S-1-5-21-459184689-3312531310-188885708";

#[test]
fn museum_accounts_groups_and_memberships() {
    let dir = tempfile::tempdir().unwrap();
    let db = museum(dir.path());
    let r = run(&["parse-ese", "ntds", "-f", arg(&db), "-t", "jsonl"]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    // the dirty database is read with its transaction logs replayed (on stderr: stdout holds
    // only the records)
    assert!(
        r.stderr.contains("recovered the dirty database in memory"),
        "{}",
        r.stderr
    );
    let rows = jsonl(&r.stdout);
    assert_eq!(rows.len(), 97);
    assert_eq!(count(&rows, "ObjectType", "User"), 18);
    assert_eq!(count(&rows, "ObjectType", "Computer"), 1);
    assert_eq!(count(&rows, "ObjectType", "Domain controller"), 1);
    assert_eq!(count(&rows, "ObjectType", "Group"), 46);
    assert_eq!(count(&rows, "ObjectType", "Foreign security principal"), 31);
    assert_eq!(rows.iter().filter(|r| r["Deleted"] == true).count(), 9);
    for row in &rows {
        assert_eq!(text(row, "SourceFile"), "ntds.dit");
        assert_eq!(text(row, "SourceDC"), "CITADEL-DC01");
        // the WellKnown Security Principals live in the configuration partition, not a domain
        if text(row, "DistinguishedName").ends_with(",CN=Configuration,DC=C137,DC=local") {
            assert_eq!(text(row, "ObjectType"), "Foreign security principal");
            assert!(row["Domain"].is_null());
        } else {
            assert_eq!(text(row, "Domain"), "C137.local");
        }
        assert_eq!(row["PartialReplica"], false);
        assert_eq!(row["Problems"], serde_json::json!([]));
        // every account's accountExpires is 0 or "never" (0x7FFFFFFFFFFFFFFF), and the times an
        // account never had are 0: none of them may become 1601 or 30828
        assert!(row["AccountExpiration"].is_null(), "{row}");
        for key in [
            "PasswordLastSet",
            "LastLogon",
            "LastLogonTimestamp",
            "BadPasswordTime",
        ] {
            let t = text(row, key);
            assert!(t.is_empty() || t.starts_with("2020-09-"), "{key} {t}");
        }
    }

    let admin = find(&rows, "SID", &format!("{C137}-500"));
    assert_eq!(text(admin, "AccountName"), "Administrator");
    assert_eq!(text(admin, "ObjectType"), "User");
    assert_eq!(admin["RID"], 500);
    assert_eq!(
        text(admin, "DistinguishedName"),
        "CN=Administrator,CN=Users,DC=C137,DC=local"
    );
    assert_eq!(
        text(admin, "ObjectGUID"),
        "c0257afc-0ef0-4fac-8062-7471f65ede91"
    );
    assert_eq!(admin["Enabled"], true);
    assert_eq!(admin["UserAccountControl"], 512);
    assert_eq!(
        strings(admin, "UserAccountControlFlags"),
        ["normal_account"]
    );
    assert_eq!(admin["AdminCount"], 1);
    assert_eq!(admin["PrimaryGroupID"], 513);
    assert_eq!(text(admin, "PrimaryGroup"), "C137\\Domain Users");
    assert_eq!(text(admin, "Created"), "2020-09-17T17:56:04Z");
    assert_eq!(
        text(admin, "PasswordLastSet"),
        "2020-09-17T16:43:58.852876500Z"
    );
    assert_eq!(text(admin, "LastLogon"), "2020-09-19T04:36:03.468668100Z");
    assert_eq!(
        text(admin, "LastLogonTimestamp"),
        "2020-09-17T18:05:43.272556900Z"
    );
    assert_eq!(
        text(admin, "BadPasswordTime"),
        "2020-09-19T03:21:46.565391500Z"
    );
    assert_eq!(
        strings(admin, "MemberOf"),
        [
            "BUILTIN\\Administrators",
            "C137\\Domain Admins",
            "C137\\Enterprise Admins",
            "C137\\Group Policy Creator Owners",
            "C137\\Schema Admins"
        ]
    );
    assert_eq!(
        strings(admin, "MemberOfSID"),
        [
            "S-1-5-32-544".to_owned(),
            format!("{C137}-512"),
            format!("{C137}-519"),
            format!("{C137}-520"),
            format!("{C137}-518"),
        ]
    );
    assert_eq!(
        strings(admin, "MemberOfAddedTime"),
        [
            "2020-09-17T17:56:04Z",
            "2020-09-17T17:57:13Z",
            "2020-09-17T17:57:13Z",
            "2020-09-17T17:57:13Z",
            "2020-09-17T17:57:13Z"
        ]
    );

    let guest = find(&rows, "SID", &format!("{C137}-501"));
    assert_eq!(guest["Enabled"], false);
    assert_eq!(
        strings(guest, "UserAccountControlFlags"),
        [
            "disabled",
            "password_not_required",
            "normal_account",
            "dont_expire_password"
        ]
    );
    // the user Rick Sanchez was made a domain admin the day before the attack
    let rick = find(&rows, "AccountName", "ricksanchez");
    assert_eq!(text(rick, "UserPrincipalName"), "ricksanchez@C137.local");
    assert_eq!(text(rick, "Description"), "Domain Admin");
    assert_eq!(
        strings(rick, "MemberOf"),
        ["BUILTIN\\Administrators", "C137\\Domain Admins"]
    );
    assert_eq!(
        strings(rick, "MemberOfAddedTime"),
        ["2020-09-18T05:14:00Z", "2020-09-18T05:13:19Z"]
    );
    let admins = find(&rows, "SID", &format!("{C137}-512"));
    assert_eq!(text(admins, "ObjectType"), "Group");
    assert_eq!(strings(admins, "GroupType"), ["global", "security"]);
    assert_eq!(
        strings(admins, "Members"),
        ["C137\\Administrator", "C137\\ricksanchez"]
    );
    assert!(admins["Enabled"].is_null());
    assert!(admins["UserAccountControl"].is_null());

    let dc = find(&rows, "AccountName", "CITADEL-DC01$");
    assert_eq!(text(dc, "ObjectType"), "Domain controller");
    assert_eq!(text(dc, "ObjectClass"), "computer");
    assert_eq!(
        strings(dc, "UserAccountControlFlags"),
        ["server_trust_account", "trusted_for_delegation"]
    );
    assert_eq!(strings(dc, "Delegation"), ["unconstrained"]);
    assert_eq!(text(dc, "HostName"), "CITADEL-DC01.C137.local");
    assert_eq!(
        text(dc, "OperatingSystem"),
        "Windows Server 2012 R2 Standard Evaluation"
    );
    assert_eq!(text(dc, "OperatingSystemVersion"), "6.3 (9600)");
    assert_eq!(strings(dc, "ServicePrincipalNames").len(), 38);
    let desktop = find(&rows, "AccountName", "DESKTOP-SDN1RPT$");
    assert_eq!(text(desktop, "ObjectType"), "Computer");
    assert_eq!(text(desktop, "PrimaryGroup"), "C137\\Domain Computers");
    assert_eq!(text(desktop, "OperatingSystemVersion"), "10.0 (19041)");

    // eight deleted birdman accounts and a deleted mortysmith, with when they were deleted
    let deleted: Vec<&Value> = rows.iter().filter(|r| r["Deleted"] == true).collect();
    assert_eq!(
        deleted
            .iter()
            .filter(|r| text(r, "AccountName") == "birdman")
            .count(),
        8
    );
    let morty = deleted
        .iter()
        .find(|r| text(r, "AccountName") == "mortysmith")
        .unwrap();
    assert_eq!(
        text(morty, "DistinguishedName"),
        "CN=Morty Smith\\0ADEL:4a3e6973-fa8b-47e0-aa3c-23653ac38c6d,CN=Deleted Objects,DC=C137,DC=local"
    );
    assert_eq!(text(morty, "DeletionTime"), "2020-09-18T01:05:16Z");
    assert_eq!(text(morty, "LastKnownParent"), "CN=Users,DC=C137,DC=local");
    assert_eq!(text(morty, "Created"), "2020-09-18T01:05:11Z");
    assert!(morty["PrimaryGroupID"].is_null());
    assert!(
        rows.iter()
            .filter(|r| r["Deleted"] == false)
            .all(|r| r["DeletionTime"].is_null())
    );

    // well-known foreign security principals are named as Windows names them
    let fsp = rows
        .iter()
        .find(|r| {
            text(r, "DistinguishedName")
                == "CN=S-1-5-4,CN=ForeignSecurityPrincipals,DC=C137,DC=local"
        })
        .unwrap();
    assert_eq!(text(fsp, "ObjectType"), "Foreign security principal");
    assert_eq!(text(fsp, "SID"), "S-1-5-4");
    assert_eq!(
        strings(fsp, "MemberOf"),
        ["BUILTIN\\Users"],
        "INTERACTIVE is a member of Users"
    );
    let users = find(&rows, "SID", "S-1-5-32-545");
    assert!(
        strings(users, "Members").contains(&"NT AUTHORITY\\INTERACTIVE".to_owned()),
        "{users}"
    );

    // without the logs the same records: the replayed log holds no principal changes
    let raw = records(&db, &["--no-log-replay"]);
    assert_eq!(raw, rows);
}

#[test]
fn goad_trusts_partial_replica_and_a_removed_membership() {
    let dir = tempfile::tempdir().unwrap();
    let db = goad(dir.path());
    let r = run(&["parse-ese", "ntds", "-f", arg(&db), "-K"]);
    assert_eq!(r.code, 0, "{}", r.all());
    for needle in [
        "Domain controllers: KINGSLANDING",
        "Domains: sevenkingdoms.local, north.sevenkingdoms.local (partial replica)",
        "Security principals: 183 (31 users, 1 computer, 2 domain controllers, 3 trust accounts, 102 groups, 44 foreign security principals)",
        "Deleted: 3",
        "From global catalog partial replicas: 72",
        "Group memberships: 48 in effect, 1 removed",
        "Problems: 0",
        "To save every record, add -o <FILE>",
    ] {
        assert!(r.stdout.contains(needle), "{needle}: {}", r.stdout);
    }
    let rows = records(&db, &[]);
    assert_eq!(rows.len(), 183);
    for row in &rows {
        assert_eq!(text(row, "SourceDC"), "KINGSLANDING");
    }

    // the domain trusts' accounts
    let trusts: Vec<&str> = rows
        .iter()
        .filter(|r| text(r, "ObjectType") == "Trust account")
        .map(|r| text(r, "AccountName"))
        .collect();
    assert_eq!(trusts, ["NORTH$", "SEVENKINGDOMS$", "ESSOS$"]);
    let essos = find(&rows, "AccountName", "ESSOS$");
    assert_eq!(essos["UserAccountControl"], 2080);
    assert_eq!(
        strings(essos, "UserAccountControlFlags"),
        ["password_not_required", "interdomain_trust_account"]
    );
    assert_eq!(
        text(essos, "PasswordLastSet"),
        "2025-12-18T19:51:10.828218700Z"
    );
    assert_eq!(essos["PartialReplica"], false);

    // the global catalog's copy of north.sevenkingdoms.local holds only the partial attribute
    // set: no pwdLastSet, but lastLogonTimestamp, SPNs and the account flags
    let jon = find(&rows, "AccountName", "jon.snow");
    assert_eq!(text(jon, "Domain"), "north.sevenkingdoms.local");
    assert_eq!(jon["PartialReplica"], true);
    assert_eq!(text(jon, "SID"), format!("{NORTH}-1118"));
    assert_eq!(text(jon, "PrimaryGroup"), "NORTH\\Domain Users");
    assert_eq!(
        strings(jon, "ServicePrincipalNames"),
        [
            "HTTP/thewall.north.sevenkingdoms.local",
            "CIFS/thewall.north.sevenkingdoms.local"
        ]
    );
    assert_eq!(strings(jon, "Delegation"), ["protocol_transition"]);
    assert!(jon["PasswordLastSet"].is_null());
    let brandon = find(&rows, "AccountName", "brandon.stark");
    assert!(
        strings(brandon, "UserAccountControlFlags").contains(&"dont_require_preauth".to_owned())
    );
    let winterfell = find(&rows, "AccountName", "WINTERFELL$");
    assert_eq!(text(winterfell, "ObjectType"), "Domain controller");
    assert_eq!(
        text(winterfell, "HostName"),
        "winterfell.north.sevenkingdoms.local"
    );
    assert_eq!(
        text(winterfell, "LastLogonTimestamp"),
        "2025-12-18T17:42:04.037564300Z"
    );

    // the IUSR foreign security principal was added to IIS_IUSRS and removed 69 minutes later;
    // linked value replication keeps the removed value with both times
    let iusr = find(&rows, "SID", "S-1-5-17");
    assert!(strings(iusr, "MemberOf").is_empty());
    assert_eq!(strings(iusr, "RemovedFrom"), ["BUILTIN\\IIS_IUSRS"]);
    assert_eq!(strings(iusr, "RemovedFromSID"), ["S-1-5-32-568"]);
    assert_eq!(
        strings(iusr, "RemovedFromAddedTime"),
        ["2025-12-18T17:18:51Z"]
    );
    assert_eq!(strings(iusr, "RemovedFromTime"), ["2025-12-18T18:27:50Z"]);
    let iis = rows
        .iter()
        .find(|r| {
            text(r, "AccountName") == "IIS_IUSRS" && text(r, "Domain") == "sevenkingdoms.local"
        })
        .unwrap();
    assert!(strings(iis, "Members").is_empty());

    let admins = find(&rows, "SID", &format!("{SEVENKINGDOMS}-512"));
    assert_eq!(
        strings(admins, "Members"),
        [
            "SEVENKINGDOMS\\Administrator",
            "SEVENKINGDOMS\\cersei.lannister"
        ]
    );
    let cersei = find(&rows, "AccountName", "cersei.lannister");
    assert!(strings(cersei, "MemberOf").contains(&"SEVENKINGDOMS\\Domain Admins".to_owned()));
    assert_eq!(cersei["AdminCount"], 1);

    // a deleted user keeps its account flags; the deletion is dated by isDeleted's metadata
    let robert = find(&rows, "AccountName", "robert.baratheon");
    assert_eq!(robert["Deleted"], true);
    assert_eq!(text(robert, "DeletionTime"), "2025-12-19T18:32:29Z");
    assert_eq!(
        text(robert, "LastKnownParent"),
        "OU=Crownlands,DC=sevenkingdoms,DC=local"
    );
    assert!(
        text(robert, "DistinguishedName")
            .contains("\\0ADEL:dbe3c0f1-88dc-4355-b2b0-78499dbd4522,CN=Deleted Objects,")
    );
    // neither fixture holds a real expiry date (see the unit tests for one)
    assert!(rows.iter().all(|r| r["AccountExpiration"].is_null()));
}

/// CSV cells as the JSON values they stand for: lists split at `|`.
fn csv_value(header: &str, cell: &str, json: &Value) -> Value {
    match json {
        Value::Array(_) => Value::Array(if cell.is_empty() {
            Vec::new()
        } else {
            cell.split('|').map(|s| Value::String(s.into())).collect()
        }),
        Value::Bool(_) => Value::Bool(cell == "true"),
        Value::Number(_) => serde_json::from_str(cell).unwrap(),
        Value::Null => {
            assert_eq!(cell, "", "{header}");
            Value::Null
        }
        _ => Value::String(cell.into()),
    }
}

#[test]
fn csv_json_and_jsonl_hold_the_same_values() {
    let dir = tempfile::tempdir().unwrap();
    let db = goad(&dir.path().join("db"));
    let out = |kind: &str| {
        let path = dir.path().join(format!("goad.{kind}"));
        let r = run(&[
            "parse-ese",
            "ntds",
            "-f",
            arg(&db),
            "-o",
            arg(&path),
            "-t",
            kind,
            "-K",
            "-q",
        ]);
        assert_eq!(r.code, 0, "{}", r.all());
        path
    };
    let lines = jsonl(&std::fs::read_to_string(out("jsonl")).unwrap());
    let pretty: Vec<Value> =
        serde_json::Deserializer::from_str(&std::fs::read_to_string(out("json")).unwrap())
            .into_iter::<Value>()
            .map(Result::unwrap)
            .collect();
    assert_eq!(pretty, lines);
    let mut reader = csv::Reader::from_path(out("csv")).unwrap();
    let header: Vec<String> = reader.headers().unwrap().iter().map(String::from).collect();
    let keys: Vec<String> = lines[0].as_object().unwrap().keys().cloned().collect();
    assert_eq!(header, keys);
    assert_eq!(header.len(), 47);
    let rows: Vec<BTreeMap<String, String>> = reader
        .records()
        .map(|r| {
            header
                .iter()
                .cloned()
                .zip(r.unwrap().iter().map(String::from))
                .collect()
        })
        .collect();
    assert_eq!(rows.len(), lines.len());
    for (row, json) in rows.iter().zip(&lines) {
        for key in &header {
            let expected = if key == "Problems" {
                // joined with "; " in CSV
                Value::Array(json[key].as_array().unwrap().to_vec())
            } else {
                json[key].clone()
            };
            assert_eq!(csv_value(key, &row[key], &expected), expected, "{key}");
        }
    }
}

/// Every value of the secret attributes in `db`, read here with the ESE reader directly.
fn secret_values(db: &Path) -> Vec<Vec<u8>> {
    // unicodePwd, dBCSPwd, ntPwdHistory, lmPwdHistory, supplementalCredentials, currentValue,
    // priorValue, trustAuthIncoming, trustAuthOutgoing, initialAuthIncoming, initialAuthOutgoing,
    // pekList
    const SECRETS: &[u32] = &[
        589_914, 589_879, 589_918, 589_984, 589_949, 589_851, 589_924, 589_953, 589_959, 590_363,
        590_364, 590_689,
    ];
    let data = std::fs::read(db).unwrap();
    let database = ese::Database::open(&data).unwrap();
    let table = database.table("datatable").unwrap();
    let columns: Vec<usize> = table
        .columns
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            c.name
                .get(4..)
                .and_then(|n| n.parse::<u32>().ok())
                .is_some_and(|id| c.name.starts_with("ATT") && SECRETS.contains(&id))
        })
        .map(|(i, _)| i)
        .collect();
    assert!(columns.len() >= 10, "{columns:?}");
    let mut values = Vec::new();
    for row in database.rows("datatable").unwrap() {
        for &i in &columns {
            match &row.values[i] {
                ese::Value::Binary(b) => values.push(b.clone()),
                ese::Value::MultiValue(items) => {
                    for item in items {
                        if let ese::Value::Binary(b) = item {
                            values.push(b.clone());
                        }
                    }
                }
                _ => {}
            }
        }
    }
    values
}

#[test]
fn secrets_never_reach_any_output() {
    let dir = tempfile::tempdir().unwrap();
    let db = goad(&dir.path().join("db"));
    let secrets = secret_values(&db);
    // password hashes, their history, Kerberos keys, trust passwords, LSA secrets and the PEK
    assert!(secrets.len() >= 60, "{}", secrets.len());
    let mut needles: Vec<String> = Vec::new();
    for value in &secrets {
        let lower: String = value.iter().map(|b| format!("{b:02x}")).collect();
        needles.push(lower[..lower.len().min(32)].to_owned());
        needles.push(lower[..lower.len().min(32)].to_uppercase());
        needles.push(base64::engine::general_purpose::STANDARD.encode(value));
        if value.len() >= 24 {
            needles.push(base64::engine::general_purpose::STANDARD.encode(&value[..24]));
        }
    }
    let names = [
        "unicodePwd",
        "dBCSPwd",
        "ntPwdHistory",
        "lmPwdHistory",
        "supplementalCredentials",
        "currentValue",
        "priorValue",
        "trustAuthIncoming",
        "trustAuthOutgoing",
        "pekList",
        "ATTk589914",
    ];
    for kind in ["csv", "json", "jsonl"] {
        let path = dir.path().join(format!("out.{kind}"));
        let r = run(&[
            "parse-ese",
            "ntds",
            "-f",
            arg(&db),
            "-o",
            arg(&path),
            "-t",
            kind,
            "-K",
        ]);
        assert_eq!(r.code, 0, "{}", r.all());
        let written = std::fs::read_to_string(&path).unwrap();
        for text in [&written, &r.stdout, &r.stderr] {
            for needle in &needles {
                assert!(!text.contains(needle.as_str()), "{kind}: a secret value");
            }
            for name in names {
                assert!(
                    !text
                        .to_ascii_lowercase()
                        .contains(&name.to_ascii_lowercase()),
                    "{kind}: {name}"
                );
            }
        }
    }
    // and the records written to stdout
    let r = run(&["parse-ese", "ntds", "-f", arg(&db), "-t", "jsonl"]);
    for needle in &needles {
        assert!(!r.stdout.contains(needle.as_str()));
    }
}

#[test]
fn ad_lds_databases_are_reported_and_not_read() {
    let dir = tempfile::tempdir().unwrap();
    let lds = dir.path().join("adamntds.dit");
    std::fs::write(&lds, gunzip(&fixture("adam/adamntds.dit.gz"))).unwrap();
    let out = dir.path().join("out.csv");
    let r = run(&["parse-ese", "ntds", "-f", arg(&lds), "-o", arg(&out), "-K"]);
    assert_eq!(r.code, 1, "{}", r.all());
    assert!(
        r.all().contains(
            "Not read: adamntds.dit: an AD LDS (ADAM) instance database, not a domain controller's"
        ),
        "{}",
        r.all()
    );
    assert!(r.all().contains("No Active Directory accounts were found"));
    assert!(r.stdout.contains("AD LDS instance databases (not read): 1"));
    assert!(!out.exists());
    // found by -d too, beside a domain controller's database whose records are written
    goad(&dir.path().join("Windows/NTDS"));
    let r = run(&[
        "parse-ese",
        "ntds",
        "-d",
        arg(dir.path()),
        "-o",
        arg(&out),
        "-t",
        "jsonl",
        "-K",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(r.all().contains("Not read: adamntds.dit: an AD LDS"));
    let rows = jsonl(&std::fs::read_to_string(&out).unwrap());
    assert_eq!(rows.len(), 183);
    assert_eq!(text(&rows[0], "SourceFile"), "Windows/NTDS/ntds.dit");
}

#[test]
fn damaged_databases_keep_what_is_readable_and_never_panic() {
    let dir = tempfile::tempdir().unwrap();
    let source = goad(&dir.path().join("db"));
    let data = std::fs::read(&source).unwrap();
    let page = 8192;
    let mut cases: Vec<(&str, Vec<u8>)> = vec![
        ("empty", Vec::new()),
        ("short", data[..100].to_vec()),
        ("header-only", data[..page].to_vec()),
        ("three-pages", data[..page * 3].to_vec()),
        ("half", data[..data.len() / 2].to_vec()),
        ("ninety", data[..data.len() * 9 / 10].to_vec()),
        ("ragged", data[..data.len() - page - 1638].to_vec()),
    ];
    let mut corrupt = data.clone();
    for p in (4..corrupt.len() / page).step_by(5) {
        let at = p * page + 100;
        for (i, b) in corrupt[at..at + 64].iter_mut().enumerate() {
            *b = (i * 37 + p) as u8;
        }
    }
    cases.push(("corrupt", corrupt));
    let mut wiped = data.clone();
    wiped[..page].fill(0);
    cases.push(("no-header", wiped));
    let mut counts = BTreeMap::new();
    for (name, bytes) in cases {
        let path = dir.path().join(format!("{name}.dit"));
        std::fs::write(&path, bytes).unwrap();
        let out = dir.path().join(format!("{name}.jsonl"));
        let r = run(&[
            "parse-ese",
            "ntds",
            "-f",
            arg(&path),
            "-o",
            arg(&out),
            "-t",
            "jsonl",
            "-K",
        ]);
        assert!(!r.all().contains("panicked"), "{name}: {}", r.all());
        assert!(matches!(r.code, 0 | 1), "{name}: {}", r.all());
        let rows = if out.exists() {
            jsonl(&std::fs::read_to_string(&out).unwrap())
        } else {
            Vec::new()
        };
        assert_eq!(r.code == 0, !rows.is_empty(), "{name}: {}", r.all());
        if rows.is_empty() {
            assert!(
                r.all().contains("No Active Directory accounts were found"),
                "{name}"
            );
        } else {
            // what could not be read is reported
            assert!(!r.stdout.contains("Problems: 0"), "{name}: {}", r.stdout);
        }
        counts.insert(name, rows.len());
    }
    for name in ["empty", "short", "header-only", "three-pages", "no-header"] {
        assert_eq!(counts[name], 0, "{name}");
    }
    // a cut database keeps the accounts in the pages it still has; scattered damage loses few
    assert!(counts["ninety"] > 50, "{counts:?}");
    assert!(counts["corrupt"] > 150, "{counts:?}");
}

#[test]
fn inputs_and_messages() {
    let dir = tempfile::tempdir().unwrap();
    let empty = dir.path().join("empty");
    std::fs::create_dir_all(&empty).unwrap();
    let r = run(&["parse-ese", "ntds", "-d", arg(&empty), "-K"]);
    assert_eq!(r.code, 1);
    assert!(
        r.all()
            .contains("No Active Directory databases (ntds.dit) were found in"),
        "{}",
        r.all()
    );
    let r = run(&[
        "parse-ese",
        "ntds",
        "-f",
        "test_files/ntds/missing.dit",
        "-K",
    ]);
    assert_eq!(r.code, 1);
    assert!(r.all().contains("The file does not exist"), "{}", r.all());
    let out = dir.path().join("out.csv");
    let r = run(&[
        "parse-ese",
        "ntds",
        "-f",
        "test_files/ntds/README.md",
        "-o",
        arg(&out),
        "-K",
    ]);
    assert_eq!(r.code, 1);
    assert!(
        r.all()
            .contains("Not read as an Active Directory database: README.md: not an ESE database"),
        "{}",
        r.all()
    );
    assert!(r.all().contains("No Active Directory accounts were found"));
    assert!(!out.exists());
    // an ESE database that is not Active Directory's
    let r = run(&[
        "parse-ese",
        "ntds",
        "-f",
        "test_files/srum/win10_rathbunvm_SRUDB.dat",
        "-K",
    ]);
    assert_eq!(r.code, 1);
    assert!(
        r.all().contains(
            "Not read as an Active Directory database: win10_rathbunvm_SRUDB.dat: no datatable"
        ),
        "{}",
        r.all()
    );

    let r = run(&["parse-ese", "ntds", "-h"]);
    assert_eq!(r.code, 0);
    for needle in [
        "juntei parse-ese ntds <INPUT> [OPTIONS]",
        "Password hashes and other secrets are never read.",
        "--directory <DIR>",
        "--file <FILE>",
        "--no-log-replay",
        "--output <FILE>",
        "--output-type <TYPE>",
        "--clobber",
    ] {
        assert!(r.stdout.contains(needle), "{needle}: {}", r.stdout);
    }
    let r = run(&["parse-ese", "-h"]);
    assert!(r.stdout.contains("ntds"), "{}", r.stdout);
}

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap().flatten() {
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

#[test]
fn auto_parse_writes_the_accounts_beside_the_gpo_tables_and_the_timeline() {
    let dir = tempfile::tempdir().unwrap();
    let evidence = dir.path().join("evidence");
    let ntds = dir.path().join("ntds");
    museum(&ntds);
    copy_tree(&ntds, &evidence.join("DC01/C/Windows/NTDS"));
    std::fs::create_dir_all(evidence.join("DC01/C/Windows/System32")).unwrap();
    std::fs::create_dir_all(evidence.join("HOST2/C/Windows/System32")).unwrap();
    let output = dir.path().join("parsed");
    let r = run(&[
        "auto-parse",
        "-d",
        arg(&evidence),
        "-o",
        arg(&output),
        "-K",
        "-q",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    let category = output.join("DC01/LateralMovement");
    assert!(category.join("GPO-GPOs.csv").is_file());
    let mut reader = csv::Reader::from_path(category.join("NTDS.csv")).unwrap();
    let header: Vec<String> = reader.headers().unwrap().iter().map(String::from).collect();
    assert_eq!(header[0], "Domain");
    let rows: Vec<csv::StringRecord> = reader.records().map(Result::unwrap).collect();
    assert_eq!(rows.len(), 97);
    let source = header.iter().position(|h| h == "SourceFile").unwrap();
    assert!(rows.iter().all(|r| &r[source] == "Windows/NTDS/ntds.dit"));
    assert!(!output.join("HOST2/LateralMovement/NTDS.csv").exists());

    let manifest: Value =
        serde_json::from_str(&std::fs::read_to_string(output.join("manifest.json")).unwrap())
            .unwrap();
    let tasks = manifest["Tasks"].as_array().unwrap();
    let task = tasks
        .iter()
        .find(|t| t["Artifact"] == "ntds" && t["Comp"] == "DC01")
        .unwrap();
    assert_eq!(task["Category"], "LateralMovement");
    assert_eq!(task["Status"], "succeeded", "{task}");
    assert_eq!(task["Command"][1], "parse-ese");
    assert_eq!(task["Command"][2], "ntds");
    let other = tasks
        .iter()
        .find(|t| t["Artifact"] == "ntds" && t["Comp"] == "HOST2")
        .unwrap();
    assert_eq!(other["Status"], "skipped", "{other}");

    // super-timeline: creation, password, both last logons, deletions and memberships
    let records = records(&ntds.join("ntds.dit"), &[]);
    let mut expected = 0;
    for r in &records {
        for key in [
            "Created",
            "PasswordLastSet",
            "LastLogon",
            "LastLogonTimestamp",
            "AccountExpiration",
            "DeletionTime",
        ] {
            expected += usize::from(!r[key].is_null());
        }
        expected += r["MemberOfAddedTime"].as_array().unwrap().len();
    }
    let out = dir.path().join("super.jsonl");
    let r = run(&[
        "super-timeline",
        "--no-compression",
        "-d",
        arg(&output),
        "--artifact",
        "ntds",
        "-o",
        arg(&out),
        "-t",
        "jsonl",
        "-C",
        "-K",
        "-q",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    let events = jsonl(&std::fs::read_to_string(&out).unwrap());
    assert_eq!(events.len(), expected);
    let of = |label: &str| {
        events
            .iter()
            .filter(|e| text(e, "TimestampType") == label)
            .collect::<Vec<_>>()
    };
    assert_eq!(of("User created (whenCreated)").len(), 18);
    assert_eq!(of("Password last set (pwdLastSet)").len(), 10);
    assert_eq!(
        of("Last logon on this domain controller (lastLogon)").len(),
        5
    );
    assert_eq!(
        of("Last logon, replicated (lastLogonTimestamp, up to 14 days behind)").len(),
        5
    );
    assert_eq!(of("User deleted (isDeleted replication metadata)").len(), 9);
    let rick = events
        .iter()
        .find(|e| {
            text(e, "TimestampType") == "Added to group C137\\Domain Admins (member value metadata)"
                && text(e, "User") == "ricksanchez"
        })
        .unwrap();
    assert_eq!(text(rick, "Timestamp"), "2020-09-18T05:13:19.000000000Z");
    assert_eq!(
        text(rick, "Path"),
        "CN=Rick Sanchez,CN=Users,DC=C137,DC=local"
    );
    assert_eq!(text(rick, "Artifact"), "ntds");
    // a group's own events have no user
    let group = events
        .iter()
        .find(|e| text(e, "TimestampType") == "Group created (whenCreated)")
        .unwrap();
    assert_eq!(text(group, "User"), "");
}

#[test]
fn super_timeline_dates_removed_memberships() {
    let dir = tempfile::tempdir().unwrap();
    let evidence = dir.path().join("evidence");
    goad(&evidence.join("DC01/C/Windows/NTDS"));
    std::fs::create_dir_all(evidence.join("DC01/C/Windows/System32")).unwrap();
    let output = dir.path().join("parsed");
    let r = run(&[
        "auto-parse",
        "-d",
        arg(&evidence),
        "-o",
        arg(&output),
        "-t",
        "jsonl",
        "-K",
        "-q",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    let out = dir.path().join("super.jsonl");
    let r = run(&[
        "super-timeline",
        "--no-compression",
        "-d",
        arg(&output),
        "--artifact",
        "ntds",
        "-o",
        arg(&out),
        "-t",
        "jsonl",
        "-C",
        "-K",
        "-q",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    let events = jsonl(&std::fs::read_to_string(&out).unwrap());
    let removed: Vec<(&str, &str)> = events
        .iter()
        .filter(|e| text(e, "TimestampType").contains("BUILTIN\\IIS_IUSRS"))
        .map(|e| (text(e, "TimestampType"), text(e, "Timestamp")))
        .collect();
    assert_eq!(
        removed,
        [
            (
                "First added to group BUILTIN\\IIS_IUSRS (member value metadata)",
                "2025-12-18T17:18:51.000000000Z"
            ),
            (
                "Removed from group BUILTIN\\IIS_IUSRS (member value metadata)",
                "2025-12-18T18:27:50.000000000Z"
            )
        ]
    );
}
