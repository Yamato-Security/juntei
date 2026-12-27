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

//! `parse-ese certlog` against the CA databases in `test_files/certlog/`: the public one of
//! dissect.database's tests, and a synthetic one left dirty with its transaction logs. The README
//! there names the sources and the independent reading every value below was checked against.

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
    /// Messages go to stdout, unless the records do.
    fn all(&self) -> String {
        plain(&format!("{}{}", self.stdout, self.stderr))
    }
}

/// The text without its terminal colors.
fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' && chars.peek() == Some(&'[') {
            for c in chars.by_ref() {
                if c.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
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

/// `test_files/certlog/<name>.gz`, decompressed to `directory`/`target`.
fn unpack(name: &str, directory: &Path, target: &str) -> PathBuf {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("test_files/certlog")
        .join(format!("{name}.gz"));
    let mut data = Vec::new();
    GzDecoder::new(std::fs::File::open(source).unwrap())
        .read_to_end(&mut data)
        .unwrap();
    let path = directory.join(target);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, data).unwrap();
    path
}

/// The public database, from dissect.database's tests.
fn public(directory: &Path, target: &str) -> PathBuf {
    unpack("dissect/CertLog.edb", directory, target)
}

/// The names of the synthetic database's log stream.
const LOGS: [&str; 12] = [
    "edb.chk",
    "edb.log",
    "edb00001.log",
    "edb00002.log",
    "edb00003.log",
    "edb00004.log",
    "edb00005.log",
    "edb00006.log",
    "edb00007.log",
    "edb00008.log",
    "edb00009.log",
    "edb0000A.log",
];

/// The dirty synthetic database with its transaction logs and checkpoint, in `directory`.
fn synthetic(directory: &Path) -> PathBuf {
    for name in LOGS {
        unpack(&format!("synthetic/{name}"), directory, name);
    }
    unpack("synthetic/EXAMPLE-CA.edb", directory, "EXAMPLE-CA.edb")
}

fn sha256(path: &Path) -> String {
    let digest = Sha256::digest(std::fs::read(path).unwrap());
    digest.iter().map(|b| format!("{b:02x}")).collect()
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

fn jsonl(text: &str) -> Vec<Value> {
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn records(args: &[&str]) -> Vec<Value> {
    let mut all = vec!["parse-ese", "certlog"];
    all.extend(args);
    all.extend(["-t", "jsonl"]);
    let r = run(&all);
    assert_eq!(r.code, 0, "{}", r.all());
    jsonl(&r.stdout)
}

fn request(records: &[Value], id: i64) -> &Value {
    records
        .iter()
        .find(|r| r["RequestID"] == id)
        .unwrap_or_else(|| panic!("no request {id}"))
}

fn strings(value: &Value) -> Vec<&str> {
    value
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect()
}

#[test]
fn public_database_requests_match_dissect_and_the_decoded_certificates() {
    let temp = tempfile::tempdir().unwrap();
    let db = public(temp.path(), "SEVENKINGDOMS-CA.edb");
    let r = run(&["parse-ese", "certlog", "-f", arg(&db)]);
    assert_eq!(r.code, 0, "{}", r.all());
    for text in [
        "Database files: 1",
        "Certificate requests: 11",
        "Certificate revocation lists: 2",
        "Dispositions: CA certificate 1, Issued 7, Denied 3",
        "Certificates decoded: 8",
        "Requests with identity notes: 8",
        "Client authentication for another identity: 3",
    ] {
        assert!(r.all().contains(text), "{text}\n{}", r.all());
    }
    assert!(!r.all().contains("problems"), "{}", r.all());
    let all = records(&["-f", arg(&db)]);
    assert_eq!(all.len(), 11);
    let ids: Vec<i64> = all
        .iter()
        .map(|r| r["RequestID"].as_i64().unwrap())
        .collect();
    assert_eq!(ids, (1..=11).collect::<Vec<_>>());
    assert!(
        all.iter()
            .all(|r| r["SourceFile"] == "SEVENKINGDOMS-CA.edb")
    );
    assert!(all.iter().all(|r| r["Problems"] == ""));

    // The CA's own certificate.
    let ca = request(&all, 1);
    assert_eq!(ca["Disposition"], "CA certificate");
    assert_eq!(ca["DispositionValue"], 15);
    assert_eq!(ca["SubmittedTime"], "2025-09-30T09:00:46.855Z");
    assert_eq!(ca["SerialNumber"], "1169f0517d9b598e4ba7af46e4674066");
    assert_eq!(ca["NotBefore"], "2025-09-30T08:50:46Z");
    assert_eq!(ca["NotAfter"], "2030-09-30T09:00:45Z");
    assert_eq!(
        ca["CertificateHash"],
        "061ec97dcef82d0e2d100b590e790a803d4573ae"
    );
    assert_eq!(
        ca["SubjectDN"],
        "CN=SEVENKINGDOMS-CA, DC=sevenkingdoms, DC=local"
    );
    assert_eq!(ca["IssuerDN"], ca["SubjectDN"]);
    assert_eq!(
        strings(&ca["ClientAuthentication"]),
        ["No EKU (any purpose)"]
    );
    assert_eq!(ca["IdentityNotes"], serde_json::json!([]));
    assert_eq!(
        strings(&ca["Extensions"])[1],
        "2.5.29.19 Basic Constraints (Imported certificate, critical)"
    );

    // A child domain's domain controller: its DNS name and directory GUID, and a publishing
    // error in the request flags.
    let dc = request(&all, 3);
    assert_eq!(dc["Requester"], "NORTH\\WINTERFELL$");
    assert_eq!(dc["Template"], "DomainController");
    assert_eq!(dc["UPN"], "WINTERFELL$@north.sevenkingdoms.local");
    assert_eq!(
        strings(&dc["SanDNS"]),
        ["winterfell.north.sevenkingdoms.local"]
    );
    assert_eq!(
        strings(&dc["SanOther"]),
        ["GUID={828c482c-5402-4086-9738-d660ed0976cc}"]
    );
    assert_eq!(dc["RequestMachine"], "winterfell.north.sevenkingdoms.local");
    assert_eq!(dc["RequestType"], "PKCS10, Full Response");
    assert_eq!(dc["RequestTypeValue"], 0x40100);
    assert_eq!(
        strings(&dc["RequestFlags"]),
        ["Force UTF-8", "Publish error"]
    );
    assert_eq!(dc["RequestFlagsValue"], 0x8000_0004_u32);
    assert_eq!(dc["SerialNumber"], "65000000036e155d38362569df000000000003");
    assert_eq!(dc["IdentityNotes"], serde_json::json!([]));

    // ESC1: a user asked for the administrator's UPN and got it.
    for (id, requester, upn) in [
        (
            4,
            "SEVENKINGDOMS\\cersei.lannister",
            "administrator@sevenkingdoms.local",
        ),
        (
            10,
            "SEVENKINGDOMS\\jaime.lannister",
            "administrator@sevenkingdoms.local",
        ),
        (
            11,
            "SEVENKINGDOMS\\tyron.lannister",
            "cersei.lannister@sevenkingdoms.local",
        ),
    ] {
        let r = request(&all, id);
        assert_eq!(r["Requester"], requester);
        assert_eq!(r["Template"], "ESC1");
        assert_eq!(
            r["TemplateOID"],
            "1.3.6.1.4.1.311.21.8.13867898.6539817.8538020.4610985.11842637.142.72148663.68840058"
        );
        assert_eq!(strings(&r["SanUPN"]), [upn]);
        assert_eq!(r["UPN"], Value::Null);
        assert_eq!(r["RequestedSAN"], format!("upn={upn}"));
        assert_eq!(
            strings(&r["IdentityNotes"]),
            [
                "Allows client authentication for an identity other than the requester: Client Authentication".to_string(),
                format!("SAN UPN {upn} does not match the requester {requester}"),
                format!("The SAN request attribute asked for upn={upn} (in the issued certificate)"),
            ]
        );
    }
    assert_eq!(
        request(&all, 4)["CertificateHash"],
        "0860ccce5c3492780bfde05cee40d59b5449d760"
    );

    // Denied: the names come from the request's rows in CertificateExtensions.
    for (id, template, status) in [
        (5, "Smartcard User", "CERTSRV_E_UNSUPPORTED_CERT_TYPE"),
        (7, "Basic EFS", "CERTSRV_E_UNSUPPORTED_CERT_TYPE"),
        (
            8,
            "Workstation Authentication",
            "CERTSRV_E_UNSUPPORTED_CERT_TYPE",
        ),
    ] {
        let r = request(&all, id);
        assert_eq!(r["Disposition"], "Denied");
        assert_eq!(r["Template"], template);
        assert_eq!(r["StatusCode"], "0x80094800");
        assert_eq!(r["Status"], status);
        assert_eq!(r["ExtensionSource"], "CertificateExtensions");
        assert_eq!(r["SerialNumber"], Value::Null);
        assert_eq!(r["ClientAuthentication"], serde_json::json!([]));
        assert_eq!(strings(&r["IdentityNotes"]).len(), 2, "{r}");
        assert!(
            strings(&r["IdentityNotes"])[1].ends_with("(no certificate was issued)"),
            "{r}"
        );
    }
    // The CA built the subject from Active Directory and left the SAN request attribute out.
    for id in [6, 9] {
        let r = request(&all, id);
        assert_eq!(
            strings(&r["SanUPN"]),
            ["cersei.lannister@sevenkingdoms.local"]
        );
        assert_eq!(
            strings(&r["IdentityNotes"]),
            [
                "The SAN request attribute asked for upn=administrator@sevenkingdoms.local (not in the issued certificate)"
            ]
        );
    }
}

#[test]
fn dirty_database_is_read_with_its_logs_as_esentutl_recovers_it() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().join("CertLog");
    let db = synthetic(&dir);
    let recovered = unpack(
        "synthetic/recovered/EXAMPLE-CA.edb",
        temp.path(),
        "recovered/EXAMPLE-CA.edb",
    );
    let before: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| sha256(&e.unwrap().path()))
        .collect();
    let r = run(&["parse-ese", "certlog", "-f", arg(&db)]);
    assert_eq!(r.code, 0, "{}", r.all());
    for text in [
        "recovered the dirty database in memory with its transaction logs",
        "Recovered with transaction logs (in memory): 1",
        "Certificate requests: 16",
        "Dispositions: CA certificate 1, Issued 12, Revoked 1, Failed 1, Denied 1",
        "Requests with identity notes: 8",
        "Client authentication for another identity: 6",
    ] {
        assert!(r.all().contains(text), "{text}\n{}", r.all());
    }
    let replayed = records(&["-f", arg(&db)]);
    let clean = records(&["-f", arg(&recovered)]);
    assert_eq!(replayed.len(), 16);
    // Juntei's replay in memory gives what esentutl /r wrote to the recovered copy.
    assert_eq!(replayed, clean);
    let after: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| sha256(&e.unwrap().path()))
        .collect();
    assert_eq!(before, after, "the inputs were changed");
    let ids: Vec<i64> = replayed
        .iter()
        .map(|r| r["RequestID"].as_i64().unwrap())
        .collect();
    // ESE skipped an autoincrement value after the restart.
    assert_eq!(ids, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 15, 16, 17]);
    assert!(replayed.iter().all(|r| r["Problems"] == ""));

    // Revoked in the logs only, with a fractional second.
    let esc1 = request(&replayed, 5);
    assert_eq!(esc1["Disposition"], "Revoked");
    assert_eq!(esc1["RevokedTime"], "2026-12-01T10:00:00.500Z");
    assert_eq!(esc1["RevocationEffectiveTime"], "2026-12-01T10:00:00.500Z");
    assert_eq!(esc1["RevocationReason"], "Key compromise");
    assert_eq!(esc1["RevocationReasonValue"], 1);
    assert_eq!(esc1["Template"], "VulnLogon");
    assert_eq!(
        strings(&esc1["SanSID"]),
        ["S-1-5-21-1111111111-2222222222-3333333333-500"]
    );
    assert_eq!(
        strings(&esc1["IdentityNotes"]),
        [
            "Allows client authentication for an identity other than the requester: Client Authentication",
            "SAN UPN administrator@example.test does not match the requester EXAMPLE\\analyst",
            "SID S-1-5-21-1111111111-2222222222-3333333333-500 is in the SID extension of the certificate that EXAMPLE\\administrator requested (request 4)",
            "The SAN request attribute asked for upn=administrator@example.test (in the issued certificate)",
            "The SAN request attribute asked for url=tag:microsoft.com,2022-09-14:sid:S-1-5-21-1111111111-2222222222-3333333333-500 (in the issued certificate)",
        ]
    );
    // Issued from the pending queue after the restart: its certificate and extension rows were
    // written after later requests' rows.
    let pending = request(&replayed, 8);
    assert_eq!(pending["Disposition"], "Issued");
    assert_eq!(pending["SubmittedTime"], "2026-11-04T11:34:24.600Z");
    assert_eq!(pending["ResolvedTime"], "2026-12-01T10:05:00.500Z");
    assert_eq!(
        pending["DispositionMessage"],
        "Resubmitted by EXAMPLE\\administrator"
    );
    assert_eq!(pending["SerialNumber"], "3ab28edd013e4990e4c468ef723873f6");
    assert_eq!(
        strings(&pending["ClientAuthentication"]),
        ["No EKU (any purpose)"]
    );
    let extensions = strings(&pending["Extensions"]);
    assert_eq!(extensions.len(), 7, "{extensions:?}");
    assert_eq!(
        extensions[0],
        "2.5.29.17 Subject Alternative Name (Request, disabled)"
    );
    assert_eq!(
        extensions[1],
        "2.5.29.17 Subject Alternative Name (Administrator)"
    );
    // Other kinds of identity.
    assert_eq!(
        strings(&request(&replayed, 7)["IdentityNotes"])[1],
        "SAN DNS name host01.example.test does not match the requesting computer EXAMPLE\\HOST02$"
    );
    assert_eq!(
        strings(&request(&replayed, 11)["IdentityNotes"]),
        ["Submitted by EXAMPLE\\operator on behalf of EXAMPLE\\analyst"]
    );
    assert_eq!(
        strings(&request(&replayed, 12)["IdentityNotes"])[2],
        "SAN URL SID S-1-5-21-1111111111-2222222222-3333333333-500 differs from the SID extension S-1-5-21-1111111111-2222222222-3333333333-1105"
    );
    assert_eq!(
        strings(&request(&replayed, 13)["ClientAuthentication"]),
        ["Any Purpose"]
    );
    assert_eq!(
        strings(&request(&replayed, 16)["IdentityNotes"]),
        [
            "The SAN request attribute asked for upn=administrator@example.test (not in the issued certificate)"
        ]
    );
    assert_eq!(
        strings(&request(&replayed, 17)["IdentityNotes"])[1],
        "SID S-1-5-21-4444444444-5555555555-6666666666-500 is a domain's built-in Administrator account (RID 500)"
    );
    assert_eq!(
        strings(&request(&replayed, 3)["SanEmail"]),
        ["analyst@example.test"]
    );
    assert_eq!(
        strings(&request(&replayed, 6)["SanOther"]),
        ["IP=192.0.2.10"]
    );
    assert_eq!(request(&replayed, 9)["Status"], "CERTSRV_E_NO_CERT_TYPE");
    assert_eq!(request(&replayed, 9)["Disposition"], "Failed");

    // Without the logs: what the file alone holds, and a message that says so.
    let r = run(&[
        "parse-ese",
        "certlog",
        "-f",
        arg(&db),
        "--no-log-replay",
        "-t",
        "jsonl",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(r.stderr.contains("dirty shutdown"), "{}", r.stderr);
    let file_only = jsonl(&r.stdout);
    assert_eq!(file_only.len(), 15);
    assert!(file_only.iter().all(|r| r["RequestID"] != 17));
    let missing = request(&file_only, 16);
    assert_eq!(missing["SerialNumber"], Value::Null);
    assert_eq!(
        missing["Problems"],
        "the request was issued, but the Certificates table holds no certificate for it"
    );
}

#[test]
fn csv_json_and_jsonl_hold_the_same_records_found_by_folder_and_by_content() {
    let temp = tempfile::tempdir().unwrap();
    synthetic(&temp.path().join("C/Windows/System32/CertLog"));
    // A database DBDirectory moved out of CertLog, found by its tables.
    public(temp.path(), "D/CA/SEVENKINGDOMS-CA.edb");
    // Other ESE databases and files are left alone.
    let srum =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("test_files/srum/win10_rathbunvm_SRUDB.dat");
    std::fs::copy(&srum, temp.path().join("D/CA/Other.edb")).unwrap();
    std::fs::write(temp.path().join("D/CA/notes.edb"), "not a database").unwrap();
    std::fs::write(
        temp.path().join("C/Windows/System32/CertLog/tmp.edb"),
        "temporary",
    )
    .unwrap();
    let csv = temp.path().join("requests.csv");
    let json = temp.path().join("requests.json");
    let jsonl_path = temp.path().join("requests.jsonl");
    for (path, kind) in [(&csv, "csv"), (&json, "json"), (&jsonl_path, "jsonl")] {
        let r = run(&[
            "parse-ese",
            "certlog",
            "-d",
            arg(temp.path()),
            "-o",
            arg(path),
            "-t",
            kind,
        ]);
        assert_eq!(r.code, 0, "{kind}: {}", r.all());
        for text in [
            "Database files: 2",
            "Databases read: 2",
            "Other ESE databases skipped: 2",
            "Certificate requests: 27",
            "Results saved: ",
        ] {
            assert!(r.all().contains(text), "{kind}: {text}\n{}", r.all());
        }
    }
    let (header, rows) = csv_rows(&csv);
    assert_eq!(rows.len(), 27);
    let lines = jsonl(&std::fs::read_to_string(&jsonl_path).unwrap());
    let pretty: Vec<Value> =
        serde_json::Deserializer::from_str(&std::fs::read_to_string(&json).unwrap())
            .into_iter::<Value>()
            .map(Result::unwrap)
            .collect();
    assert_eq!(pretty, lines);
    assert_eq!(lines.len(), rows.len());
    for (csv_row, record) in rows.iter().zip(&lines) {
        let object = record.as_object().unwrap();
        let keys: Vec<&str> = object.keys().map(String::as_str).collect();
        assert_eq!(keys, header.iter().map(String::as_str).collect::<Vec<_>>());
        for (key, cell) in csv_row {
            let text = match &object[key] {
                Value::Null => String::new(),
                Value::String(s) => s.clone(),
                Value::Array(items) => items
                    .iter()
                    .map(|i| i.as_str().unwrap().to_string())
                    .collect::<Vec<_>>()
                    .join("|"),
                other => other.to_string(),
            };
            assert_eq!(cell, &text, "{key} of request {}", csv_row["RequestID"]);
        }
    }
    let sources: Vec<&str> = rows.iter().map(|r| r["SourceFile"].as_str()).collect();
    assert_eq!(
        sources
            .iter()
            .filter(|s| **s == "C/Windows/System32/CertLog/EXAMPLE-CA.edb")
            .count(),
        16
    );
    assert_eq!(
        sources
            .iter()
            .filter(|s| **s == "D/CA/SEVENKINGDOMS-CA.edb")
            .count(),
        11
    );
    // Numbers stay numbers in JSON.
    assert!(lines.iter().all(|r| r["RequestID"].is_i64()));
    assert!(lines.iter().all(|r| r["IdentityNotes"].is_array()));
    // JSON on stdout holds nothing but the records.
    let r = run(&["parse-ese", "certlog", "-d", arg(temp.path()), "-t", "json"]);
    assert_eq!(r.code, 0);
    let streamed: Vec<Value> = serde_json::Deserializer::from_str(&r.stdout)
        .into_iter::<Value>()
        .map(Result::unwrap)
        .collect();
    assert_eq!(streamed, lines);
}

#[test]
fn damaged_databases_are_reported_without_losing_the_rest() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().join("CertLog");
    let db = public(&dir, "intact.edb");
    let data = std::fs::read(&db).unwrap();
    // Cut short: the pages beyond 300 KiB are gone.
    std::fs::write(dir.join("truncated.edb"), &data[..300 * 1024]).unwrap();
    // A page of the Requests table overwritten: the certificates of its requests stay.
    let mut corrupt = data.clone();
    let page = 49 * 4096;
    corrupt[page + 40..page + 4096].fill(0xaa);
    std::fs::write(dir.join("corrupt.edb"), &corrupt).unwrap();
    std::fs::write(dir.join("text.edb"), "not a database").unwrap();
    std::fs::write(dir.join("empty.edb"), "").unwrap();
    // The header and catalog of a database without the CA tables.
    let srum =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("test_files/srum/win10_rathbunvm_SRUDB.dat");
    std::fs::copy(&srum, dir.join("srum.edb")).unwrap();
    let r = run(&[
        "parse-ese",
        "certlog",
        "-d",
        arg(temp.path()),
        "-t",
        "jsonl",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    let out = r.all();
    for text in [
        "CertLog/corrupt.edb: Requests: page 48: XOR checksum mismatch",
        "CertLog/truncated.edb: ",
        "is outside the database's 73 pages",
        "Not read as an AD CS CA database: CertLog/empty.edb: the file is empty",
        "Not read as an AD CS CA database: CertLog/srum.edb: no Requests table with a RequestID column",
        "Not read as an AD CS CA database: CertLog/text.edb: not an ESE database",
        "more messages were not printed",
    ] {
        assert!(out.contains(text), "{text}\n{out}");
    }
    assert!(!out.contains("panicked"), "{out}");
    let all = jsonl(&r.stdout);
    let by_file = |name: &str| -> Vec<&Value> {
        all.iter()
            .filter(|r| r["SourceFile"] == format!("CertLog/{name}"))
            .collect()
    };
    assert_eq!(by_file("intact.edb").len(), 11);
    let truncated = by_file("truncated.edb");
    assert!(
        !truncated.is_empty() && truncated.len() < 11,
        "{}",
        truncated.len()
    );
    let corrupt = by_file("corrupt.edb");
    assert_eq!(corrupt.len(), 11);
    assert!(
        corrupt
            .iter()
            .all(|r| r["Problems"] == "the Requests table has no row for this certificate"),
        "{corrupt:?}"
    );
    // The certificates still say whom they name.
    assert_eq!(
        strings(&corrupt[3]["SanUPN"]),
        ["administrator@sevenkingdoms.local"]
    );
    // The summary says what was read.
    let r = run(&["parse-ese", "certlog", "-d", arg(temp.path())]);
    for text in [
        "Databases read: 3",
        "Not CA databases: 3",
        "Certificates without a request row: 11",
    ] {
        assert!(r.all().contains(text), "{text}\n{}", r.all());
    }
    // A file with nothing readable: exit 1.
    let r = run(&["parse-ese", "certlog", "-f", arg(&dir.join("text.edb"))]);
    assert_eq!(r.code, 1, "{}", r.all());
}

#[test]
fn base_and_delta_crls_are_distinct_even_with_the_same_number_and_no_entries() {
    let temp = tempfile::tempdir().unwrap();
    let db = public(temp.path(), "CertLog.edb");
    let out = temp.path().join("requests");
    let crl = temp.path().join("published");
    let mut reference = Vec::new();
    for format in ["json", "jsonl", "csv"] {
        let r = run(&[
            "parse-ese",
            "certlog",
            "-f",
            arg(&db),
            "-t",
            format,
            "-o",
            arg(&out),
            "--crl-output",
            arg(&crl),
            "-C",
        ]);
        assert_eq!(r.code, 0, "{}", r.all());
        let text = std::fs::read_to_string(&crl).unwrap();
        match format {
            "json" => {
                reference = serde_json::Deserializer::from_str(&text)
                    .into_iter::<Value>()
                    .map(Result::unwrap)
                    .collect()
            }
            "jsonl" => assert_eq!(jsonl(&text), reference),
            _ => {
                let (header, rows) = csv_rows(&crl);
                assert_eq!(header.len(), 25);
                assert_eq!(rows.len(), 2);
                assert_eq!(rows[1]["Kind"], "Delta");
                assert_eq!(rows[1]["SHA256"], reference[1]["SHA256"]);
                assert_eq!(csv_rows(&out).1.len(), 11);
            }
        }
    }
    assert_eq!(reference.len(), 2);
    for (i, kind) in ["Base", "Delta"].iter().enumerate() {
        let row = &reference[i];
        assert_eq!(row["CRL-RowID"], i + 1);
        assert_eq!(row["CRL-Number"], 1);
        assert_eq!(row["Kind"], *kind);
        assert_eq!(row["MinBase"], i);
        assert_eq!(row["PublishFlags"], serde_json::json!([kind, "Complete"]));
        assert_eq!(row["PublishStatusCode"], "0x00000000");
        assert_eq!(row["EntryCount"], 0);
        assert_eq!(row["SerialNumbers"], serde_json::json!([]));
        assert_eq!(
            row["PropagationCompleteTime"],
            "2025-09-30T21:00:46.949905100Z"
        );
        assert_eq!(row["SourceFile"], "CertLog.edb");
        assert_eq!(
            row["IssuerDN"],
            "CN=SEVENKINGDOMS-CA, DC=sevenkingdoms, DC=local"
        );
        assert_eq!(row["Problems"], "");
    }
    assert_eq!(
        reference[0]["SHA256"],
        "fcb0d5f6b34113ae2b47634e417161b124afc34236defe839ccbd9592c95d102"
    );
    assert_eq!(
        reference[1]["SHA256"],
        "40269e8da7de70b29c7a65a918a64c5665a07adbe980ac5b9b527678c46f4845"
    );
}

#[test]
fn partial_catalogs_keep_the_surviving_table_and_report_the_missing_one() {
    let temp = tempfile::tempdir().unwrap();
    let db = public(temp.path(), "moved.edb");
    let intact = std::fs::read(&db).unwrap();
    let out = temp.path().join("requests.jsonl");
    let lists = temp.path().join("lists.jsonl");
    let parse = || {
        run(&[
            "parse-ese",
            "certlog",
            "-d",
            arg(temp.path()),
            "-t",
            "jsonl",
            "-o",
            arg(&out),
            "--crl-output",
            arg(&lists),
            "-C",
        ])
    };
    let hide = |names: &[&[u8]]| {
        let mut data = intact.clone();
        // Damage only the catalog names in a new copy of the public fixture.
        for name in names {
            for (idx, _) in intact
                .windows(name.len())
                .enumerate()
                .filter(|(_, v)| v == name)
            {
                data[idx] = b'X';
            }
        }
        std::fs::write(&db, data).unwrap();
    };
    hide(&[b"CRLs"]);
    let r = parse();
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(r.all().contains("no CRLs table"), "{}", r.all());
    assert_eq!(jsonl(&std::fs::read_to_string(&out).unwrap()).len(), 11);
    assert_eq!(std::fs::metadata(&lists).unwrap().len(), 0);
    hide(&[b"Requests", b"Certificates"]);
    let r = parse();
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(r.all().contains("no Requests table"), "{}", r.all());
    assert_eq!(std::fs::metadata(&out).unwrap().len(), 0);
    assert_eq!(jsonl(&std::fs::read_to_string(&lists).unwrap()).len(), 2);
}

#[test]
fn crl_export_must_not_overwrite_evidence_or_the_other_output() {
    let temp = tempfile::tempdir().unwrap();
    let folder = temp.path().join("evidence");
    let db = synthetic(&folder);
    let out = temp.path().join("requests.csv");
    let other_db = folder.join("unrelated.edb");
    let hive = folder.join("Windows/System32/config/SYSTEM");
    std::fs::create_dir_all(hive.parent().unwrap()).unwrap();
    std::fs::write(&hive, "unreadable hive").unwrap();
    std::fs::write(&other_db, "another database").unwrap();
    std::fs::write(&out, "prior results").unwrap();
    for protected in [
        &db,
        &folder.join("edb.log"),
        &folder.join("edb.chk"),
        &hive,
        &other_db,
        &out,
    ] {
        let before = sha256(protected);
        let r = run(&[
            "parse-ese",
            "certlog",
            "-d",
            arg(&folder),
            "-o",
            arg(&out),
            "--crl-output",
            arg(protected),
            "-C",
        ]);
        assert_eq!(r.code, 1, "{}", r.all());
        assert_eq!(sha256(protected), before);
        assert_eq!(std::fs::read_to_string(&out).unwrap(), "prior results");
    }
    let r = run(&[
        "parse-ese",
        "certlog",
        "-f",
        arg(&db),
        "--crl-output",
        arg(&out),
    ]);
    assert_eq!(r.code, 2, "{}", r.all());
    let r = run(&[
        "parse-ese",
        "certlog",
        "-f",
        arg(&other_db),
        "-o",
        arg(&out),
        "--crl-output",
        arg(&temp.path().join("new.csv")),
        "-C",
    ]);
    assert_eq!(r.code, 1, "{}", r.all());
    assert_eq!(std::fs::read_to_string(&out).unwrap(), "prior results");
    assert!(!temp.path().join("new.csv").exists());
}

#[test]
fn auto_parse_can_find_a_moved_ca_on_a_sibling_drive_in_an_incomplete_collection() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("evidence");
    let system = root.join("TESTCA/C");
    std::fs::create_dir_all(system.join("Windows/System32")).unwrap();
    let db = public(&root, "TESTCA/D/PKI/Backup.EDB");
    let before = sha256(&db);
    let output = temp.path().join("out");
    let child = run(&["parse-ese", "certlog", "-d", arg(&system)]);
    assert_eq!(child.code, 1, "{}", child.all());
    let run_auto = |path| {
        run(&[
            "auto-parse",
            "-d",
            arg(path),
            "-o",
            arg(&output),
            "-t",
            "jsonl",
            "-C",
            "-T",
            "2",
            "-q",
        ])
    };
    let r = run_auto(&root);
    assert!(r.all().contains("Total filesize: 1.0 MiB"), "{}", r.all());
    let path = output.join("TESTCA/Accounts/CertLog.jsonl");
    let text = std::fs::read_to_string(&path).unwrap();
    let records = jsonl(&text);
    assert_eq!(records.len(), 11);
    assert_eq!(records[0]["SourceFile"], "D/PKI/Backup.EDB");
    let lists = path.with_file_name("CertLog-CRLs.jsonl");
    assert_eq!(jsonl(&std::fs::read_to_string(&lists).unwrap()).len(), 2);
    std::fs::rename(&db, db.with_extension("bak")).unwrap();
    let r = run_auto(&root);
    assert!(r.code == 0 || r.code == 1, "{}", r.all());
    assert!(!path.exists() && !lists.exists(), "{}", r.all());
    assert_eq!(sha256(&db.with_extension("bak")), before);
}

#[test]
fn input_and_output_errors() {
    let temp = tempfile::tempdir().unwrap();
    let db = public(temp.path(), "CA.edb");
    let r = run(&[
        "parse-ese",
        "certlog",
        "-f",
        arg(&temp.path().join("absent.edb")),
    ]);
    assert_eq!(r.code, 1);
    assert!(r.all().contains("The file does not exist"), "{}", r.all());
    let r = run(&[
        "parse-ese",
        "certlog",
        "-d",
        arg(&temp.path().join("absent")),
    ]);
    assert_eq!(r.code, 1);
    assert!(
        r.all().contains("The directory does not exist"),
        "{}",
        r.all()
    );
    let empty = temp.path().join("nothing");
    std::fs::create_dir_all(empty.join("CertLog")).unwrap();
    std::fs::write(empty.join("CertLog/edb.log"), "log").unwrap();
    let r = run(&["parse-ese", "certlog", "-d", arg(&empty)]);
    assert_eq!(r.code, 1);
    let line = r
        .all()
        .lines()
        .find(|line| line.starts_with("No "))
        .unwrap_or_default()
        .to_string();
    // auto-parse skips the task on this message
    assert!(
        line.starts_with("No AD CS CA databases") && line.contains(" were found"),
        "{}",
        r.all()
    );
    let r = run(&["parse-ese", "certlog", "-f", arg(&db)]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(
        r.all().contains("To save every record, add -o <FILE>"),
        "{}",
        r.all()
    );
    let out = temp.path().join("requests.csv");
    std::fs::write(&out, "keep").unwrap();
    let r = run(&["parse-ese", "certlog", "-f", arg(&db), "-o", arg(&out)]);
    assert_eq!(r.code, 1, "{}", r.all());
    assert_eq!(std::fs::read_to_string(&out).unwrap(), "keep");
    let r = run(&[
        "parse-ese",
        "certlog",
        "-f",
        arg(&db),
        "-o",
        arg(&out),
        "-C",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    // Never over an input.
    let before = sha256(&db);
    let r = run(&["parse-ese", "certlog", "-f", arg(&db), "-o", arg(&db), "-C"]);
    assert_eq!(r.code, 1, "{}", r.all());
    assert_eq!(sha256(&db), before);
    let r = run(&["parse-ese", "certlog", "-f", arg(&db), "-C"]);
    assert_eq!(r.code, 2, "{}", r.all());
    assert!(r.all().contains("--output"), "{}", r.all());
}

#[test]
fn help_names_the_command_and_its_options() {
    let r = run(&["parse-ese", "--help"]);
    assert!(r.all().contains("certlog"), "{}", r.stdout);
    let r = run(&["parse-ese", "certlog", "--help"]);
    assert_eq!(r.code, 0);
    for text in [
        "juntei parse-ese certlog <INPUT> [OPTIONS]",
        "Windows\\System32\\CertLog",
        "-d, --directory <DIR>",
        "-f, --file <FILE>",
        "--no-log-replay",
        "-o, --output <FILE>",
        "--crl-output <FILE>",
        "-t, --output-type <TYPE>",
        "-C, --clobber",
    ] {
        assert!(r.all().contains(text), "{text}\n{}", r.stdout);
    }
}

#[test]
fn auto_parse_saves_the_requests_under_accounts_and_the_timelines() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("evidence");
    let host = root.join("HOST1");
    synthetic(&host.join("C/Windows/System32/CertLog"));
    std::fs::write(
        host.join("C/Windows/System32/CertLog/certsrv.log"),
        "setup log, not a database",
    )
    .unwrap();
    // A second host without a CA: the task is skipped there.
    std::fs::create_dir_all(root.join("HOST2/C/Windows/System32")).unwrap();
    let output = temp.path().join("out");
    let combined = temp.path().join("all.jsonl");
    let r = run(&[
        "auto-parse",
        "-d",
        arg(&root),
        "-o",
        arg(&output),
        "-t",
        "csv",
        "-j",
        arg(&combined),
        "-Z",
        "+09:00",
        "-T",
        "2",
        "-q",
    ]);
    assert!(r.code == 0 || r.code == 1, "{}", r.all());
    let manifest: Value =
        serde_json::from_str(&std::fs::read_to_string(output.join("manifest.json")).unwrap())
            .unwrap();
    let tasks: Vec<&Value> = manifest["Tasks"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|task| task["Artifact"] == "certlog" && task["Purpose"] == "artifact")
        .collect();
    assert_eq!(tasks.len(), 2, "{tasks:?}");
    for task in &tasks {
        assert_eq!(task["Category"], "Accounts");
        let command: Vec<&str> = task["Command"]
            .as_array()
            .unwrap()
            .iter()
            .map(|arg| arg.as_str().unwrap())
            .collect();
        assert_eq!(command[1..4], ["parse-ese", "certlog", "-d"]);
        let comp = task["Comp"].as_str().unwrap();
        if comp == "HOST2" {
            assert_eq!(task["Status"], "skipped", "{task}");
        } else {
            assert_eq!(task["Status"], "succeeded", "{task}");
            assert!(
                task["Output"]
                    .as_str()
                    .unwrap()
                    .replace('\\', "/")
                    .ends_with("HOST1/Accounts/CertLog.csv"),
                "{}",
                task["Output"]
            );
        }
    }
    let saved = output.join("HOST1/Accounts/CertLog.csv");
    let (_, rows) = csv_rows(&saved);
    assert_eq!(rows.len(), 16);
    let esc1 = rows.iter().find(|r| r["RequestID"] == "5").unwrap();
    assert_eq!(
        esc1["SourceFile"],
        "Windows/System32/CertLog/EXAMPLE-CA.edb"
    );
    // Every time is shown in the chosen offset.
    assert_eq!(esc1["SubmittedTime"], "2026-11-03T22:53:56.967+09:00");
    assert_eq!(esc1["RevokedTime"], "2026-12-01T19:00:00.500+09:00");
    assert_eq!(esc1["NotBefore"], "2026-11-03T22:43:56+09:00");
    assert_eq!(esc1["SanUPN"], "administrator@example.test");
    assert!(
        !std::fs::read_to_string(&saved)
            .unwrap()
            .contains(arg(&root)),
        "an absolute path leaked"
    );
    let all = jsonl(&std::fs::read_to_string(&combined).unwrap());
    let requests: Vec<_> = all
        .iter()
        .filter(|r| r["Artifact"] == "certlog" && r.get("RequestID").is_some())
        .collect();
    assert_eq!(requests.len(), 16);
    assert!(requests.iter().all(|r| r["Comp"] == "HOST1"));
    let crls: Vec<_> = all
        .iter()
        .filter(|r| r["Artifact"] == "certlog" && r.get("CRL-RowID").is_some())
        .collect();
    assert_eq!(crls.len(), 1);
    assert_eq!(crls[0]["Comp"], "HOST1");
    assert_eq!(crls[0]["Kind"], "Base");
    assert_eq!(crls[0]["ThisPublishTime"], "2026-11-02T18:00:00.123+09:00");
    let (_, crl_rows) = csv_rows(&output.join("HOST1/Accounts/CertLog-CRLs.csv"));
    assert_eq!(crl_rows.len(), 1);
    assert_eq!(crl_rows[0]["ThisPublishTime"], crls[0]["ThisPublishTime"]);
    assert_eq!(crl_rows[0]["Problems"], "");

    let timeline = temp.path().join("timeline.jsonl");
    let r = run(&[
        "super-timeline",
        "--no-compression",
        "-d",
        arg(&output),
        "--artifact",
        "certlog",
        "-o",
        arg(&timeline),
        "-t",
        "jsonl",
        "-K",
        "-q",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    let events = jsonl(&std::fs::read_to_string(&timeline).unwrap());
    let mut types: BTreeMap<&str, usize> = BTreeMap::new();
    for event in &events {
        assert_eq!(event["Artifact"], "certlog");
        assert_eq!(event["Comp"], "HOST1");
        *types
            .entry(event["TimestampType"].as_str().unwrap())
            .or_default() += 1;
    }
    let expected = BTreeMap::from([
        ("AD CS CRL publication attempt", 1),
        ("AD CS certificate request submitted", 16),
        ("AD CS certificate issued", 13),
        ("AD CS certificate request resolved", 1),
        ("AD CS certificate request failed", 1),
        ("AD CS certificate request denied", 1),
        ("AD CS certificate revoked", 1),
    ]);
    assert_eq!(types, expected);
    let revoked = events
        .iter()
        .find(|e| e["TimestampType"] == "AD CS certificate revoked")
        .unwrap();
    assert_eq!(revoked["Timestamp"], "2026-12-01T10:00:00.500000000Z");
    assert_eq!(revoked["User"], "EXAMPLE\\analyst");
    assert_eq!(revoked["Path"], "administrator@example.test");
    assert_eq!(revoked["Details"]["RevocationReason"], "Key compromise");
    assert_eq!(
        revoked["SourceFile"],
        "Windows/System32/CertLog/EXAMPLE-CA.edb"
    );
}
