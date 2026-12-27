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

//! `parse-dpapi` and its `auto-parse` and `super-timeline` integration, on the synthetic
//! collection of `test_files/dpapi/synthetic/` (written by `make_synthetic.py`, whose keys and
//! secrets these tests check) and the Windows 11 files of `test_files/dpapi/lab/` (a temporary
//! local account made for them).

use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::process::Command;

const SYNTHETIC: &str = "test_files/dpapi/synthetic";
const LAB: &str = "test_files/dpapi/lab";
const SAMPLE_SID: &str = "S-1-5-21-1000000001-2000000002-3000000003-1001";
const SAMPLE_PASSWORD: &str = "sample=Sample-Pass-2026!";
const DOMAIN_NT: &str = "domainuser=f995e61738181a71563366a227307b97";
const LEGACY_NT: &str = "legacyuser=f409ed3888035651937c7c38ad9fba3f";
const DPAPI_SYSTEM: &str =
    "5426425a79c9e2b031b584acddb2438afd8b98552f05395799e38f42d0b33f2a16935cec4a2281af";
/// The sample user's current master key (SHA-512 and AES-256, in Preferred), its Windows Vista
/// style key (HMAC-SHA-1 and 3DES) and the key still encrypted with its oldest password.
const CURRENT: &str = "6b1e0cce-34ed-42e2-8b0f-477cf8150c6f";
const CURRENT_KEY: &str = "c7a8d305804c06e6e0b84832f4a5d16ca2c040a853b263d7b5c44fe4d51f76c6957a6c506d2b09ef1b48984ef1059963a465488632316f176460331774d36a85";
const VISTA: &str = "5eab4563-6111-4166-97c0-646438fe86f7";
const OLDEST: &str = "0102614f-aff1-414c-a34b-2b4bcf30225e";
const DOMAIN: &str = "7bc6a613-9e1c-4bad-983c-2a38b7aa48f6";
const LEGACY_DOMAIN: &str = "9204efab-c5ec-490a-a3b7-4065b5682876";
/// SYSTEM's keys: opened with DPAPI_SYSTEM's machine half (the current and the old value) and
/// its user half.
const MACHINE: &str = "38744a8e-134c-427f-9768-521ebcfdffad";
const OLD_MACHINE: &str = "44065613-11ab-4902-afdc-68033b8a6efd";
const SYSTEM_USER: &str = "2a101e90-1474-4316-bc3a-3cd4c15022ea";
const BROWSER_KEY: &str = "404142434445464748494a4b4c4d4e4f505152535455565758595a5b5c5d5e5f";
/// The second computer's "sample" profile: another SID, and a key from its Windows Vista password.
const SAMPLE_B_SID: &str = "S-1-5-21-1000000011-2000000012-3000000013-1001";
const SAMPLE_B_PASSWORD: &str = "Sample-B-Pass-2026!";
const CURRENT_B: &str = "0a95841c-dd3b-403c-9356-9e836d3e6097";
const VISTA_B: &str = "1246888a-fad1-4461-868b-3572c87c9ba1";
const DOMAIN_SID: &str = "S-1-5-21-3000000004-2000000005-1000000006-1105";
const LAB_SID: &str = "S-1-5-21-3356285856-4105970591-36318455-1002";
const LAB_PASSWORD: &str = "analyst=Juntei-Sample-2027!";
const LAB_OLD_PASSWORD: &str = "analyst=Juntei-Sample-2026!";

/// Every secret of the synthetic collection, as text.
const SECRETS: &[&str] = &[
    "Generic-Secret-1",
    "Domain-Secret-2",
    "Rdp-Secret-3",
    "Legacy-Secret-4",
    "Oldest-Secret-5",
    "Token-Secret-",
    "Vault-Secret-6",
    "Vault-Secret-7",
    "Lab-Passphrase-7",
    "Guest-Passphrase-8",
    "Task-Secret-9",
    "Domain-User-Secret",
    "Sample-Pass-",
];

const HEADER: &[&str] = &[
    "RecordType",
    "Decrypted",
    "KeySource",
    "Reason",
    "MasterKeyGUID",
    "User",
    "UserSID",
    "UserSource",
    "LastWritten",
    "PreferredExpiryTime",
    "Preferred",
    "Version",
    "Flags",
    "HashAlgorithm",
    "CipherAlgorithm",
    "Rounds",
    "Sections",
    "CredHistGUID",
    "DomainKeyGUID",
    "Description",
    "Name",
    "Target",
    "TargetAlias",
    "Identity",
    "CredentialType",
    "Persist",
    "Comment",
    "CredentialAttributes",
    "Schema",
    "SSID",
    "Authentication",
    "Encryption",
    "KeyType",
    "Browser",
    "ProfilePath",
    "Secret",
    "SecretLength",
    "SecretFormat",
    "SourceFile",
    "Problems",
];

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

fn dpapi(args: &[&str]) -> Run {
    let mut all = vec!["parse-dpapi"];
    all.extend(args);
    all.extend(["-K", "-q"]);
    run(&all)
}

#[test]
fn report_safety_argument_errors_do_not_echo_values() {
    for args in [
        &["--password", "placeholder", "PRIVATE_MARKER"][..],
        &["--password", "--PRIVATE_MARKER"],
        &["--password", "placeholder", "-t", "PRIVATE_MARKER"],
    ] {
        let r = dpapi(args);
        assert_eq!(r.code, 2);
        assert!(!r.all().contains("PRIVATE_MARKER"));
        assert!(r.stderr.contains("parse-dpapi --help"));
    }
    let help = run(&["parse-dpapi", "--help"]);
    assert_eq!(help.code, 0);
    assert!(help.stdout.contains("Usage:"));
}

// The only input used by the report tests is an inert, all-zero metadata record.
fn empty_preferred(dir: &Path) -> PathBuf {
    let path = dir.join("Preferred");
    std::fs::write(&path, [0; 24]).unwrap();
    path
}

#[test]
fn report_safety_staged_files_match_stdout_in_all_formats() {
    let temp = tempfile::tempdir().unwrap();
    let input = empty_preferred(temp.path());
    for format in ["csv", "json", "jsonl"] {
        let dest = temp.path().join("reports").join(format);
        let args = ["-f", input.to_str().unwrap(), "-t", format];
        let stdout = dpapi(&args);
        let saved = dpapi(&[&args[..], &["-o", dest.to_str().unwrap()]].concat());
        assert_eq!(stdout.code, 0, "{}", stdout.all());
        assert_eq!(saved.code, 0, "{}", saved.all());
        assert!(!stdout.stdout.is_empty());
        assert_eq!(std::fs::read(dest).unwrap(), stdout.stdout.as_bytes());
    }
}

#[test]
fn report_safety_clobber_protects_secondary_inputs_and_their_aliases() {
    let temp = tempfile::tempdir().unwrap();
    let input = empty_preferred(temp.path());
    let aux = temp.path().join("Protect/S-1-5-21-1-2-3-1000");
    std::fs::create_dir_all(&aux).unwrap();
    let secondary = empty_preferred(&aux);
    let alias = temp.path().join("alias.csv");
    std::fs::hard_link(&secondary, &alias).unwrap();
    for out in [&alias, &secondary, &input] {
        let r = dpapi(&[
            "-f",
            input.to_str().unwrap(),
            "--master-keys",
            aux.to_str().unwrap(),
            "-C",
            "-o",
            out.to_str().unwrap(),
        ]);
        assert_eq!(r.code, 1, "{}", r.all());
        assert!(r.all().contains("input file"), "{}", r.all());
        for path in [&input, &secondary, &alias] {
            assert_eq!(std::fs::read(path).unwrap(), [0; 24]);
        }
    }
}

#[test]
fn report_safety_exclusive_create_and_private_replacement() {
    let temp = tempfile::tempdir().unwrap();
    let input = empty_preferred(temp.path());
    let path = temp.path().join("report.csv");
    let previous = temp.path().join("previous.csv");
    let args = ["-f", input.to_str().unwrap(), "-o", path.to_str().unwrap()];
    let r = dpapi(&args);
    assert_eq!(r.code, 0, "{}", r.all());
    let expected = std::fs::read(&path).unwrap();
    assert!(!expected.is_empty());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(path.metadata().unwrap().permissions().mode() & 0o077, 0);
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
    }
    std::fs::write(&path, b"previous report").unwrap();
    std::fs::hard_link(&path, &previous).unwrap();
    assert_ne!(dpapi(&args).code, 0);
    assert_eq!(std::fs::read(&path).unwrap(), b"previous report");
    let r = dpapi(&[&args[..], &["-C"]].concat());
    assert_eq!(r.code, 0, "{}", r.all());
    assert_eq!(std::fs::read(&path).unwrap(), expected);
    assert_eq!(std::fs::read(previous).unwrap(), b"previous report");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(path.metadata().unwrap().permissions().mode() & 0o077, 0);
    }
}

#[cfg(unix)]
#[test]
fn report_safety_output_links_are_never_followed() {
    let temp = tempfile::tempdir().unwrap();
    let input = empty_preferred(temp.path());
    let target = temp.path().join("other");
    let link = temp.path().join("report.csv");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    for existing in [false, true] {
        if existing {
            std::fs::write(&target, b"untouched").unwrap();
        }
        let r = dpapi(&[
            "-f",
            input.to_str().unwrap(),
            "-o",
            link.to_str().unwrap(),
            "-C",
        ]);
        assert_eq!(r.code, 1, "{}", r.all());
        assert!(link.is_symlink());
        assert_eq!(target.exists(), existing);
        if existing {
            assert_eq!(std::fs::read(&target).unwrap(), b"untouched");
        }
    }
}

/// The records of `-t jsonl` on stdout, and stderr.
fn rows_and_stderr(args: &[&str]) -> (Vec<Value>, String) {
    let mut all = args.to_vec();
    all.extend(["-t", "jsonl"]);
    let r = dpapi(&all);
    assert_eq!(r.code, 0, "{}", r.all());
    let rows = r
        .stdout
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    (rows, r.stderr)
}

fn rows(args: &[&str]) -> Vec<Value> {
    rows_and_stderr(args).0
}

fn text<'a>(row: &'a Value, field: &str) -> &'a str {
    row[field].as_str().unwrap_or_default()
}

fn synthetic(path: &str) -> String {
    format!("{SYNTHETIC}/{path}")
}

fn counts(rows: &[Value]) -> BTreeMap<String, (usize, usize)> {
    let mut out: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for row in rows {
        let entry = out.entry(text(row, "RecordType").to_owned()).or_default();
        entry.0 += 1;
        if text(row, "Decrypted") == "Yes" {
            entry.1 += 1;
        }
    }
    out
}

fn expected(pairs: &[(&str, (usize, usize))]) -> BTreeMap<String, (usize, usize)> {
    pairs.iter().map(|(k, v)| ((*k).to_owned(), *v)).collect()
}

fn one(rows: &[Value], what: impl Fn(&Value) -> bool) -> &Value {
    let found: Vec<_> = rows.iter().filter(|row| what(row)).collect();
    assert_eq!(found.len(), 1, "{found:?}");
    found[0]
}

fn by_target<'a>(rows: &'a [Value], target: &str) -> &'a Value {
    one(rows, |row| text(row, "Target") == target)
}

fn master_key<'a>(rows: &'a [Value], guid: &str) -> &'a Value {
    one(rows, |row| {
        text(row, "RecordType") == "MasterKey" && text(row, "MasterKeyGUID") == guid
    })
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

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn utf16(text: &str) -> Vec<u8> {
    text.encode_utf16().flat_map(u16::to_le_bytes).collect()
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
                out.insert(
                    path.clone(),
                    hex(&Sha256::digest(std::fs::read(&path).unwrap())),
                );
            }
        }
    }
    out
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
fn without_keys_master_keys_show_their_metadata_and_dpapi_system_opens_the_machine_keys() {
    let (rows, stderr) = rows_and_stderr(&["-d", &synthetic("C")]);
    assert!(!stderr.contains("--reveal"), "{stderr}");
    assert_eq!(
        counts(&rows),
        expected(&[
            ("BrowserKey", (7, 0)),
            ("CredHist", (2, 0)),
            ("Credential", (10, 1)),
            ("MasterKey", (8, 3)),
            ("VaultCredential", (2, 0)),
            ("VaultPolicy", (1, 0)),
            ("WifiProfile", (3, 2)),
        ])
    );
    for row in &rows {
        assert!(row["Secret"].is_null(), "{row}");
        assert!(row["SecretFormat"].is_null(), "{row}");
        let keys: Vec<_> = row
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(keys, HEADER);
    }

    let current = master_key(&rows, CURRENT);
    assert_eq!(text(current, "Decrypted"), "No");
    assert_eq!(text(current, "Reason"), "No key given");
    assert_eq!(text(current, "User"), "sample");
    assert_eq!(text(current, "UserSID"), SAMPLE_SID);
    assert_eq!(
        text(current, "UserSource"),
        "Profile folder, Protect folder"
    );
    assert_eq!(text(current, "Preferred"), "Yes");
    assert_eq!(text(current, "PreferredExpiryTime"), "2026-03-12T08:00:00Z");
    assert_eq!(current["Version"], 2);
    assert_eq!(text(current, "Flags"), "0x00000005");
    assert_eq!(text(current, "HashAlgorithm"), "SHA-512");
    assert_eq!(text(current, "CipherAlgorithm"), "AES-256");
    assert_eq!(current["Rounds"], 4000);
    assert_eq!(text(current, "Sections"), "MasterKey, BackupKey, CredHist");
    let vista = master_key(&rows, VISTA);
    assert_eq!(text(vista, "HashAlgorithm"), "HMAC (SHA-1)");
    assert_eq!(text(vista, "CipherAlgorithm"), "3DES");
    assert_eq!(vista["Rounds"], 1000);
    assert_eq!(text(vista, "Preferred"), "No");
    let domain = master_key(&rows, DOMAIN);
    assert_eq!(
        text(domain, "Sections"),
        "MasterKey, BackupKey, CredHist, DomainKey"
    );
    assert_eq!(
        text(domain, "DomainKeyGUID"),
        "be5e3d19-ab53-4148-b378-52f3f68a6e1e"
    );

    // The SYSTEM and SECURITY hives' DPAPI_SYSTEM (current and old value) open SYSTEM's keys and
    // what they protect; lengths only.
    for guid in [MACHINE, OLD_MACHINE, SYSTEM_USER] {
        let key = master_key(&rows, guid);
        assert_eq!(text(key, "Decrypted"), "Yes", "{key}");
        assert_eq!(text(key, "KeySource"), "DPAPISystem");
        assert_eq!(text(key, "User"), "SYSTEM");
        assert_eq!(text(key, "UserSID"), "S-1-5-18");
        assert_eq!(key["SecretLength"], 64);
    }
    let task = one(&rows, |row| {
        text(row, "Target").starts_with("Domain:batch=TaskScheduler")
    });
    assert_eq!(text(task, "KeySource"), "DPAPISystem");
    assert_eq!(text(task, "Identity"), "HOST01\\sample");
    assert_eq!(text(task, "CredentialType"), "Domain password");
    assert_eq!(text(task, "Persist"), "Local machine");
    assert_eq!(task["SecretLength"], 26);
    let wifi = one(&rows, |row| text(row, "SSID") == "Lab-WiFi");
    assert_eq!(text(wifi, "KeySource"), "DPAPISystem");
    assert_eq!(text(wifi, "Authentication"), "WPA2PSK");
    assert_eq!(text(wifi, "Encryption"), "AES");
    assert_eq!(text(wifi, "KeyType"), "passPhrase");
    assert_eq!(text(wifi, "MasterKeyGUID"), MACHINE);
    assert_eq!(wifi["SecretLength"], 17);
    let guest = one(&rows, |row| text(row, "SSID") == "Guest-WiFi");
    assert_eq!(text(guest, "KeySource"), "Unprotected");
    let corp = one(&rows, |row| text(row, "SSID") == "Corp-WiFi");
    assert_eq!(text(corp, "Reason"), "No secret stored");
    assert_eq!(text(corp, "Authentication"), "WPA2");

    // Clear-text parts: vault credentials, the vault's name, the browser and profile path.
    let vault = one(&rows, |row| {
        text(row, "RecordType") == "VaultCredential"
            && text(row, "Schema") == "Windows Web Password Credential"
    });
    assert_eq!(text(vault, "LastWritten"), "2025-12-12T08:00:00.000010Z");
    assert_eq!(text(vault, "Reason"), "No key given");
    let unknown = one(&rows, |row| text(row, "Name") == "Sample App");
    assert_eq!(
        text(unknown, "Schema"),
        "5a1e0000-0000-4000-8000-0000000000aa"
    );
    let policy = one(&rows, |row| text(row, "RecordType") == "VaultPolicy");
    assert_eq!(text(policy, "Name"), "Web Credentials");
    let chrome = one(&rows, |row| {
        text(row, "Browser") == "Chrome" && text(row, "KeyType") == "encrypted_key"
    });
    assert_eq!(text(chrome, "Description"), "Google Chrome");
    assert_eq!(
        text(chrome, "ProfilePath"),
        "Users/sample/AppData/Local/Google/Chrome/User Data"
    );
    let app_bound = one(&rows, |row| {
        text(row, "Browser") == "Chrome" && text(row, "KeyType") == "app_bound_encrypted_key"
    });
    // SYSTEM's layer opens; the user's needs the user's key.
    assert_eq!(text(app_bound, "Reason"), "No key given");
    assert_eq!(
        text(app_bound, "MasterKeyGUID"),
        format!("{SYSTEM_USER}, {CURRENT}")
    );
}

#[test]
fn reveal_writes_every_secret_and_says_so_once_on_stderr() {
    let (rows, stderr) = rows_and_stderr(&[
        "-d",
        &synthetic("C"),
        "--password",
        SAMPLE_PASSWORD,
        "--ntlm-hash",
        DOMAIN_NT,
        "--ntlm-hash",
        LEGACY_NT,
        "--reveal",
    ]);
    assert_eq!(stderr.matches("--reveal").count(), 1, "{stderr}");
    assert!(stderr.contains("the output holds decrypted passwords and keys"));
    assert!(!stderr.contains("Sample-Pass"), "{stderr}");
    assert_eq!(
        counts(&rows),
        expected(&[
            ("BrowserKey", (7, 6)),
            ("CredHist", (2, 2)),
            ("Credential", (10, 9)),
            ("MasterKey", (8, 8)),
            ("VaultCredential", (2, 2)),
            ("VaultPolicy", (1, 1)),
            ("WifiProfile", (3, 2)),
        ])
    );
    for (target, secret, format, source, guid) in [
        (
            "LegacyGeneric:target=sample/generic",
            "Generic-Secret-1",
            "UTF-16LE",
            "Password",
            CURRENT,
        ),
        (
            "Domain:target=fileserver.example.test",
            "Domain-Secret-2",
            "UTF-16LE",
            "Password",
            CURRENT,
        ),
        (
            "Domain:target=TERMSRV/rdp.example.test",
            "Rdp-Secret-3",
            "UTF-16LE",
            "Password",
            CURRENT,
        ),
        (
            "LegacyGeneric:target=sample/binary",
            "00010203feff1020",
            "Hex",
            "Password",
            CURRENT,
        ),
        (
            "LegacyGeneric:target=sample/utf8",
            "Token-Secret-ü",
            "UTF-8",
            "Password",
            CURRENT,
        ),
        (
            "LegacyGeneric:target=sample/legacy",
            "Legacy-Secret-4",
            "UTF-16LE",
            "Password",
            VISTA,
        ),
        // Opened with the oldest password's hash, from the second CREDHIST entry, itself opened
        // with the first entry's hash.
        (
            "LegacyGeneric:target=sample/oldest",
            "Oldest-Secret-5",
            "UTF-16LE",
            "CredHist",
            OLDEST,
        ),
        (
            "LegacyGeneric:target=domain/generic",
            "Domain-User-Secret",
            "UTF-16LE",
            "NTLMHash",
            DOMAIN,
        ),
    ] {
        let row = by_target(&rows, target);
        assert_eq!(text(row, "Decrypted"), "Yes", "{row}");
        assert_eq!(text(row, "Secret"), secret, "{row}");
        assert_eq!(text(row, "SecretFormat"), format, "{row}");
        assert_eq!(text(row, "KeySource"), source, "{row}");
        assert_eq!(text(row, "MasterKeyGUID"), guid, "{row}");
    }
    let domain = by_target(&rows, "Domain:target=fileserver.example.test");
    assert_eq!(text(domain, "Identity"), "EXAMPLE\\sample");
    assert_eq!(text(domain, "LastWritten"), "2025-12-12T08:00:00.000002Z");
    assert_eq!(text(domain, "CredentialType"), "Domain password");
    assert_eq!(text(domain, "Persist"), "Enterprise");
    assert_eq!(
        domain["CredentialAttributes"],
        serde_json::json!(["Sample:Attribute:A", "Sample:Attribute:B"])
    );
    let rdp = by_target(&rows, "Domain:target=TERMSRV/rdp.example.test");
    assert_eq!(text(rdp, "TargetAlias"), "rdp");
    assert_eq!(text(rdp, "CredentialType"), "Domain visible password");
    let generic = by_target(&rows, "LegacyGeneric:target=sample/generic");
    assert_eq!(text(generic, "Comment"), "Made-up generic credential");
    assert_eq!(text(generic, "Description"), "Enterprise Credential Data");
    assert_eq!(generic["SecretLength"], 32);
    let missing = one(&rows, |row| {
        text(row, "MasterKeyGUID") == "0badc0de-0000-4000-8000-000000000001"
    });
    assert_eq!(text(missing, "Reason"), "Master key missing");

    // The CREDHIST chain: the newest entry opens with the current password and holds the previous
    // password's SHA-1 and NT hash; that one opens the older entry.
    let credhist: Vec<_> = rows
        .iter()
        .filter(|row| text(row, "RecordType") == "CredHist")
        .collect();
    let sha1_hex = |password: &str| hex(&<sha1::Sha1 as sha1::Digest>::digest(utf16(password)));
    let nt_hex = |password: &str| hex(&<md4::Md4 as md4::Digest>::digest(utf16(password)));
    let secrets: Vec<_> = credhist
        .iter()
        .map(|row| (text(row, "KeySource"), text(row, "Secret").to_owned()))
        .collect();
    for (password, source) in [
        ("Sample-Pass-2025!", "Password"),
        ("Sample-Pass-2024!", "CredHist"),
    ] {
        let expected = format!("{}{}", sha1_hex(password), nt_hex(password));
        assert!(
            secrets.contains(&(source, expected.clone())),
            "{secrets:?} {expected}"
        );
    }
    assert_eq!(text(master_key(&rows, OLDEST), "KeySource"), "CredHist");
    assert_eq!(text(master_key(&rows, CURRENT), "Secret"), CURRENT_KEY);
    assert_eq!(
        text(master_key(&rows, LEGACY_DOMAIN), "KeySource"),
        "NTLMHash"
    );

    // The vault: its keys, and each credential's resource, identity and secret.
    let policy = one(&rows, |row| text(row, "RecordType") == "VaultPolicy");
    assert_eq!(
        text(policy, "Secret"),
        "891203f6e9b055ab10e6b410d5d299a7f3a486be2d2331dae59544e024e4a7373ce313e520e81628f1a974bceaafc7e8"
    );
    let web = by_target(&rows, "https://portal.example.test/");
    assert_eq!(text(web, "Identity"), "sample@example.test");
    assert_eq!(text(web, "Secret"), "Vault-Secret-6");
    let app = by_target(&rows, "app://sample.example.test");
    assert_eq!(text(app, "Secret"), "Vault-Secret-7");

    // Wi-Fi keys and browser keys.
    let wifi = one(&rows, |row| text(row, "SSID") == "Lab-WiFi");
    assert_eq!(text(wifi, "Secret"), "Lab-Passphrase-7");
    let guest = one(&rows, |row| text(row, "SSID") == "Guest-WiFi");
    assert_eq!(text(guest, "Secret"), "Guest-Passphrase-8");
    for (browser, key_type, flags, source) in [
        ("Chrome", "encrypted_key", "", "Password"),
        (
            "Chrome",
            "app_bound_encrypted_key",
            "1",
            "DPAPISystem, Password",
        ),
        (
            "Brave",
            "app_bound_encrypted_key",
            "2",
            "DPAPISystem, Password",
        ),
        (
            "Edge",
            "app_bound_encrypted_key",
            "",
            "DPAPISystem, Password",
        ),
        ("Edge", "encrypted_key", "", "Password"),
    ] {
        let row = one(&rows, |row| {
            text(row, "Browser") == browser && text(row, "KeyType") == key_type
        });
        assert_eq!(text(row, "Secret"), BROWSER_KEY, "{row}");
        assert_eq!(text(row, "Flags"), flags, "{row}");
        assert_eq!(text(row, "KeySource"), source, "{row}");
    }
    let cng = one(&rows, |row| text(row, "Browser") == "Chromium");
    assert_eq!(text(cng, "Decrypted"), "No");
    assert_eq!(text(cng, "Reason"), "Not supported");
    assert_eq!(text(cng, "Flags"), "3");
    assert!(
        cng["Problems"][0]
            .as_str()
            .unwrap()
            .starts_with("flag 3: the key is encrypted with a key from the computer's CNG"),
        "{cng}"
    );
}

#[test]
fn without_reveal_no_secret_and_no_given_password_reach_the_output() {
    let dir = tempfile::tempdir().unwrap();
    for (kind, name) in [
        ("csv", "out.csv"),
        ("json", "out.json"),
        ("jsonl", "out.jsonl"),
    ] {
        let out = dir.path().join(name);
        let r = dpapi(&[
            "-d",
            &synthetic("C"),
            "--password",
            SAMPLE_PASSWORD,
            "--ntlm-hash",
            DOMAIN_NT,
            "-o",
            out.to_str().unwrap(),
            "-t",
            kind,
        ]);
        assert_eq!(r.code, 0, "{}", r.all());
        assert!(!r.all().contains("--reveal"), "{}", r.all());
        let written = std::fs::read_to_string(&out).unwrap();
        for secret in SECRETS {
            assert!(!written.contains(secret), "{kind}: {secret}");
            assert!(
                !written.contains(&hex(secret.as_bytes())),
                "{kind}: {secret}"
            );
            assert!(!written.contains(&hex(&utf16(secret))), "{kind}: {secret}");
            assert!(!r.all().contains(secret), "{secret}");
        }
        for key in [CURRENT_KEY, BROWSER_KEY, "f995e61738181a71563366a227307b97"] {
            assert!(!written.contains(key), "{kind}");
        }
        if kind == "csv" {
            let (header, rows) = csv_rows(&out);
            assert_eq!(header, HEADER);
            assert_eq!(rows.len(), 33);
            let generic = rows
                .iter()
                .find(|row| row["Target"] == "LegacyGeneric:target=sample/generic")
                .unwrap();
            assert_eq!(generic["Decrypted"], "Yes");
            assert_eq!(generic["Secret"], "");
            assert_eq!(generic["SecretFormat"], "");
            assert_eq!(generic["SecretLength"], "32");
        }
        if kind == "json" {
            let records: Vec<Value> = serde_json::Deserializer::from_str(&written)
                .into_iter::<Value>()
                .map(Result::unwrap)
                .collect();
            assert_eq!(records.len(), 33);
            assert!(written.starts_with("{\n  \"RecordType\""), "{written}");
        }
    }
}

#[test]
fn domain_keys_open_with_the_backup_key_or_either_nt_hash_form() {
    let pvk = synthetic("domain-backup-key.pvk");
    let rows = rows(&["-d", &synthetic("C/Users"), "--pvk", &pvk, "--reveal"]);
    for guid in [DOMAIN, LEGACY_DOMAIN] {
        let key = master_key(&rows, guid);
        assert_eq!(text(key, "Decrypted"), "Yes", "{key}");
        assert_eq!(text(key, "KeySource"), "DomainBackupKey");
    }
    assert_eq!(
        text(master_key(&rows, DOMAIN), "Secret"),
        "201128423b80c66c554e26c863e43b973f066d593abb0df18d6e79b07a1247ba9778ae279fd9071f03f1e274944fe3afe91884f2925d122e4a4e78017616289a"
    );
    let cred = by_target(&rows, "LegacyGeneric:target=domain/generic");
    assert_eq!(text(cred, "Secret"), "Domain-User-Secret");
    assert_eq!(text(cred, "KeySource"), "DomainBackupKey");
    // Local keys have no domain section.
    assert_eq!(text(master_key(&rows, CURRENT), "Reason"), "No key given");

    // A domain user's password opens the key through its NT hash (PBKDF2 form).
    let rows = self::rows(&[
        "-d",
        &synthetic("C/Users/domainuser"),
        "--password",
        "domainuser=Domain-Pass-2026!",
    ]);
    assert_eq!(text(master_key(&rows, DOMAIN), "KeySource"), "Password");
    // An NT hash bound to another user is not tried.
    let rows = self::rows(&[
        "-d",
        &synthetic("C/Users/domainuser"),
        "--ntlm-hash",
        LEGACY_NT,
    ]);
    assert_eq!(text(master_key(&rows, DOMAIN), "Reason"), "No key given");
    // The right hash for every user (no USER=).
    let rows = self::rows(&[
        "-d",
        &synthetic("C/Users/domainuser"),
        "--ntlm-hash",
        "F995E61738181A71563366A227307B97",
    ]);
    assert_eq!(text(master_key(&rows, DOMAIN), "KeySource"), "NTLMHash");
}

#[test]
fn given_master_keys_and_dpapi_system_open_what_they_protect() {
    let given = format!("{CURRENT}:{CURRENT_KEY}");
    let rows = rows(&["-d", &synthetic("C/Users/sample"), "--master-key", &given]);
    let key = master_key(&rows, CURRENT);
    assert_eq!(text(key, "KeySource"), "GivenKey");
    assert_eq!(text(key, "Decrypted"), "Yes");
    let generic = by_target(&rows, "LegacyGeneric:target=sample/generic");
    assert_eq!(text(generic, "KeySource"), "GivenKey");
    assert_eq!(text(generic, "Decrypted"), "Yes");
    assert_eq!(text(master_key(&rows, VISTA), "Reason"), "No key given");
    // A given key is not written back, even with --reveal; what it opens is.
    let revealed = self::rows(&[
        "-d",
        &synthetic("C/Users/sample"),
        "--master-key",
        &given,
        "--reveal",
    ]);
    let key = master_key(&revealed, CURRENT);
    assert_eq!(text(key, "Decrypted"), "Yes");
    assert!(key["Secret"].is_null(), "{key}");
    assert!(key["SecretLength"].is_null(), "{key}");
    assert!(
        !revealed
            .iter()
            .any(|row| row.to_string().contains(CURRENT_KEY))
    );
    let generic = by_target(&revealed, "LegacyGeneric:target=sample/generic");
    assert_eq!(text(generic, "Secret"), "Generic-Secret-1");
    // The key's SHA-1 works as well.
    let sha1 = hex(&<sha1::Sha1 as sha1::Digest>::digest(
        (0..CURRENT_KEY.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&CURRENT_KEY[i..i + 2], 16).unwrap())
            .collect::<Vec<u8>>(),
    ));
    let rows = self::rows(&[
        "-d",
        &synthetic("C/Users/sample"),
        "--master-key",
        &format!("{{{}}}:{sha1}", CURRENT.to_uppercase()),
    ]);
    assert_eq!(
        text(
            by_target(&rows, "LegacyGeneric:target=sample/generic"),
            "Decrypted"
        ),
        "Yes"
    );

    // DPAPI_SYSTEM on the command line, without the hives: the old value's key stays closed.
    let rows = self::rows(&[
        "-d",
        &synthetic("C/Windows/System32/Microsoft"),
        "--dpapi-system",
        &format!("0x{DPAPI_SYSTEM}"),
    ]);
    assert_eq!(text(master_key(&rows, MACHINE), "KeySource"), "DPAPISystem");
    assert_eq!(
        text(master_key(&rows, SYSTEM_USER), "KeySource"),
        "DPAPISystem"
    );
    assert_eq!(
        text(master_key(&rows, OLD_MACHINE), "Reason"),
        "Wrong password or key"
    );
}

#[test]
fn single_files_find_their_keys_in_master_key_folders() {
    let protect = synthetic("C/Users/sample/AppData/Roaming/Microsoft/Protect");
    let credential = synthetic(
        "C/Users/sample/AppData/Roaming/Microsoft/Credentials/1EDC0A12B4F6727504B08C27248696B1",
    );
    let rows = rows(&[
        "-f",
        &credential,
        "--master-keys",
        &protect,
        "--password",
        SAMPLE_PASSWORD,
        "--reveal",
    ]);
    assert_eq!(rows.len(), 1);
    assert_eq!(text(&rows[0], "User"), "sample");
    assert_eq!(text(&rows[0], "UserSID"), SAMPLE_SID);
    assert_eq!(
        text(&rows[0], "Target"),
        "Domain:target=fileserver.example.test"
    );
    assert_eq!(text(&rows[0], "Secret"), "Domain-Secret-2");
    // Without the folder, the master key is missing.
    let rows = self::rows(&["-f", &credential, "--password", SAMPLE_PASSWORD]);
    assert_eq!(text(&rows[0], "Reason"), "Master key missing");

    // A master key file on its own: the SID from its folder, Preferred beside it.
    let file = format!("{protect}/{SAMPLE_SID}/{CURRENT}");
    let rows = self::rows(&["-f", &file, "--password", "Sample-Pass-2026!"]);
    assert_eq!(rows.len(), 1);
    assert_eq!(text(&rows[0], "KeySource"), "Password");
    assert_eq!(text(&rows[0], "Preferred"), "Yes");

    // A Local State file: both keys, with SYSTEM's keys and DPAPI_SYSTEM given.
    let local_state = synthetic("C/Users/sample/AppData/Local/Google/Chrome/User Data/Local State");
    let system = synthetic("C/Windows/System32/Microsoft/Protect");
    let rows = self::rows(&[
        "-f",
        &local_state,
        "--master-keys",
        &protect,
        "--master-keys",
        &system,
        "--dpapi-system",
        DPAPI_SYSTEM,
        "--password",
        SAMPLE_PASSWORD,
        "--reveal",
    ]);
    assert_eq!(rows.len(), 2);
    for row in &rows {
        assert_eq!(text(row, "Secret"), BROWSER_KEY, "{row}");
    }

    // A Wi-Fi profile renamed, recognized by its content.
    let dir = tempfile::tempdir().unwrap();
    let renamed = dir.path().join("profile.txt");
    std::fs::copy(
        synthetic("C/ProgramData/Microsoft/Wlansvc/Profiles/Interfaces/{6B1F2E3D-0000-4000-8000-000000000001}/{0A000000-0000-4000-8000-000000000002}.xml"),
        &renamed,
    )
    .unwrap();
    let rows = self::rows(&["-f", renamed.to_str().unwrap()]);
    assert_eq!(text(&rows[0], "SSID"), "Guest-WiFi");
}

#[test]
fn damaged_files_are_reported_not_fatal() {
    let rows = rows(&[
        "-d",
        &synthetic("damaged"),
        "--password",
        "Sample-Pass-2026!",
    ]);
    assert_eq!(
        counts(&rows),
        expected(&[
            ("BrowserKey", (2, 0)),
            ("CredHist", (1, 0)),
            ("Credential", (3, 0)),
            ("MasterKey", (6, 1)),
            ("VaultCredential", (1, 0)),
            ("VaultPolicy", (1, 0)),
            ("WifiProfile", (2, 0)),
        ])
    );
    let problems = |row: &Value| -> String {
        row["Problems"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p.as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
            .join("; ")
    };
    let by_file = |end: &str| one(&rows, |row| text(row, "SourceFile").ends_with(end));
    for (end, reason, problem) in [
        (
            "D0000000000000000000000000000001",
            "Damaged",
            "the credential file is cut short",
        ),
        (
            "D0000000000000000000000000000002",
            "Damaged",
            "the blob's signature does not match its master key",
        ),
        (
            "Policy.vpol",
            "Damaged",
            "the vault policy is cut short or damaged",
        ),
        (
            "CUT0000000000000000000000000000000000000.vcrd",
            "Damaged",
            "the vault credential is cut short or damaged",
        ),
        (
            "Protect/CREDHIST",
            "Damaged",
            "runs past the start of the file",
        ),
        (
            "Google/Chrome/User Data/Local State",
            "Damaged",
            "not a Local State file",
        ),
        (
            "Edge/User Data/Local State",
            "Damaged",
            "does not start with DPAPI",
        ),
        (
            "{0D000000-0000-4000-8000-000000000001}.xml",
            "Damaged",
            "the XML is cut short inside <WLANProfile",
        ),
        (
            "{0D000000-0000-4000-8000-000000000002}.xml",
            "Damaged",
            "keyMaterial is not hexadecimal",
        ),
        (
            "1001/Preferred",
            "Master key missing",
            "the Preferred file names a master key that is not in its folder",
        ),
        (
            "1001/02b72b81-95b9-4076-9a4e-32eef3ab6641",
            "Not tried",
            "more than 100,000 PBKDF2 rounds",
        ),
        (
            "1001/5dab1a8f-5c0e-4685-99b3-3c80debab49e",
            "Damaged",
            "too short for a master key file",
        ),
        (
            "1001/a979fb20-8b07-4c0d-ad3b-1c0f4ddcd089",
            "Damaged",
            "the master key section is cut short",
        ),
    ] {
        let row = by_file(end);
        assert_eq!(text(row, "Reason"), reason, "{row}");
        assert!(problems(row).contains(problem), "{row}");
    }
    // A key section whose HMAC does not check out reads as a wrong password.
    assert_eq!(
        text(
            by_file("1001/0b873f8b-b1d8-4d51-9d15-e2c84d1d9b05"),
            "Reason"
        ),
        "Wrong password or key"
    );
    assert_eq!(
        text(by_file(&format!("1001/{CURRENT}")), "Decrypted"),
        "Yes"
    );
}

#[test]
fn bad_key_options_never_echo_their_values() {
    for (option, value, message) in [
        (
            "--ntlm-hash",
            "sample=Not-A-Hash-Value",
            "--ntlm-hash takes [USER=]HASH",
        ),
        (
            "--master-key",
            "6b1e0cce-34ed-42e2-8b0f-477cf8150c6f:Secret-Key-Text",
            "--master-key takes GUID:HEX",
        ),
        (
            "--master-key",
            "Secret-Key-Text",
            "--master-key takes GUID:HEX",
        ),
        (
            "--dpapi-system",
            "Secret-System-Text",
            "--dpapi-system takes the machine key",
        ),
    ] {
        let r = dpapi(&["-d", &synthetic("C"), option, value]);
        assert_eq!(r.code, 1, "{}", r.all());
        assert!(r.all().contains(message), "{}", r.all());
        assert!(!r.all().contains("Not-A-Hash"), "{}", r.all());
        assert!(!r.all().contains("Secret-"), "{}", r.all());
    }
    let r = dpapi(&["-d", &synthetic("C"), "--pvk", &synthetic("keys.json")]);
    assert_eq!(r.code, 1, "{}", r.all());
    assert!(r.all().contains("not a PVK file"), "{}", r.all());
    let r = dpapi(&["-d", "test_files/cryptnet_url_cache"]);
    assert_eq!(r.code, 1, "{}", r.all());
    assert!(r.all().contains("No DPAPI files"), "{}", r.all());
    assert!(r.all().contains("were found"), "{}", r.all());
    let r = run(&["parse-dpapi", "-h"]);
    assert_eq!(r.code, 0);
    assert!(
        r.stdout
            .contains("juntei parse-dpapi <-d <DIR>|-f <FILE>> [OPTIONS]"),
        "{}",
        r.stdout
    );
    for option in [
        "--password",
        "--ntlm-hash",
        "--pvk",
        "--master-key",
        "--dpapi-system",
        "--reveal",
        "--master-keys",
    ] {
        assert!(r.stdout.contains(option), "{option}");
    }
    let r = run(&["--help"]);
    assert!(r.stdout.contains("parse-dpapi"), "{}", r.stdout);
}

#[test]
fn windows_11_files_open_with_the_password_and_the_old_key_through_credhist() {
    let after = format!("{LAB}/after");
    let rows = rows(&["-d", &after, "--password", LAB_PASSWORD, "--reveal"]);
    assert_eq!(
        counts(&rows),
        expected(&[
            ("BrowserKey", (2, 2)),
            ("CredHist", (1, 1)),
            ("Credential", (6, 6)),
            ("MasterKey", (3, 3)),
            ("VaultCredential", (2, 2)),
            ("VaultPolicy", (1, 1)),
        ])
    );
    for row in &rows {
        assert_eq!(text(row, "User"), "analyst", "{row}");
        if text(row, "RecordType") != "CredHist" {
            assert_eq!(text(row, "UserSID"), LAB_SID, "{row}");
        }
    }
    for (target, secret) in [
        (
            "LegacyGeneric:target=juntei-sample/generic",
            "Generic-Secret-1",
        ),
        ("Domain:target=fileserver.example.test", "Domain-Secret-2"),
        ("Domain:target=TERMSRV/rdp.example.test", "Rdp-Secret-3"),
        (
            "LegacyGeneric:target=juntei-sample/local-machine",
            "Local-Secret-5",
        ),
        (
            "LegacyGeneric:target=juntei-sample/binary",
            "00010203feff1020",
        ),
        (
            "LegacyGeneric:target=juntei-sample/after-change",
            "After-Change-Secret-8",
        ),
        ("https://portal.example.test/", "Vault-Secret-4"),
        ("https://mail.example.test/", "Vault-Secret-6"),
    ] {
        assert_eq!(text(by_target(&rows, target), "Secret"), secret, "{target}");
    }
    let preferred = one(&rows, |row| text(row, "Preferred") == "Yes");
    assert_eq!(
        text(preferred, "MasterKeyGUID"),
        "9b8a7df3-3ce0-42f8-bd60-989579202463"
    );
    assert_eq!(
        text(preferred, "PreferredExpiryTime"),
        "2027-03-27T10:59:31.219Z"
    );
    assert_eq!(text(preferred, "HashAlgorithm"), "SHA-512");
    assert_eq!(preferred["Rounds"], 8000);
    let after_change = by_target(&rows, "LegacyGeneric:target=juntei-sample/after-change");
    assert_eq!(
        text(after_change, "MasterKeyGUID"),
        "9b8a7df3-3ce0-42f8-bd60-989579202463"
    );
    let credhist = one(&rows, |row| text(row, "RecordType") == "CredHist");
    let old = "Juntei-Sample-2026!";
    assert_eq!(
        text(credhist, "Secret"),
        format!(
            "{}{}",
            hex(&<sha1::Sha1 as sha1::Digest>::digest(utf16(old))),
            hex(&<md4::Md4 as md4::Digest>::digest(utf16(old)))
        )
    );
    for browser in ["Edge", "Brave"] {
        let row = one(&rows, |row| text(row, "Browser") == browser);
        assert_eq!(row["SecretLength"], 32);
    }
    // A local account's keys use the password's SHA-1: its NT hash does not open them.
    let nt = hex(&<md4::Md4 as md4::Digest>::digest(utf16(
        "Juntei-Sample-2027!",
    )));
    let rows = self::rows(&["-d", &after, "--ntlm-hash", &format!("analyst={nt}")]);
    assert_eq!(
        text(
            master_key(&rows, "9b8a7df3-3ce0-42f8-bd60-989579202463"),
            "Reason"
        ),
        "Wrong password or key"
    );

    // Before the password change: the old password opens the key, and CREDHIST is empty.
    let before = format!("{LAB}/before");
    let rows = self::rows(&["-d", &before, "--password", LAB_OLD_PASSWORD]);
    assert_eq!(
        text(
            master_key(&rows, "992d432a-b92a-4d07-a632-2dc261e86f7d"),
            "KeySource"
        ),
        "Password"
    );
    let empty = one(&rows, |row| text(row, "RecordType") == "CredHist");
    assert_eq!(text(empty, "Reason"), "No secret stored");

    // The old copy of the key with today's CREDHIST: the new password opens it through CREDHIST.
    let dir = tempfile::tempdir().unwrap();
    copy_tree(Path::new(&after), dir.path());
    let protect = format!("Users/analyst/AppData/Roaming/Microsoft/Protect/{LAB_SID}");
    std::fs::copy(
        format!("{before}/{protect}/992d432a-b92a-4d07-a632-2dc261e86f7d"),
        dir.path()
            .join(&protect)
            .join("992d432a-b92a-4d07-a632-2dc261e86f7d"),
    )
    .unwrap();
    let rows = self::rows(&[
        "-d",
        dir.path().to_str().unwrap(),
        "--password",
        LAB_PASSWORD,
        "--reveal",
    ]);
    let old_key = master_key(&rows, "992d432a-b92a-4d07-a632-2dc261e86f7d");
    assert_eq!(text(old_key, "KeySource"), "CredHist");
    assert_eq!(
        text(
            by_target(&rows, "Domain:target=TERMSRV/rdp.example.test"),
            "Secret"
        ),
        "Rdp-Secret-3"
    );
}

#[test]
fn auto_parse_reports_metadata_and_what_the_hives_open_and_the_timelines_get_times_only() {
    let dir = tempfile::tempdir().unwrap();
    let evidence = dir.path().join("evidence");
    std::fs::create_dir_all(evidence.join("HOST2/C/Windows/System32")).unwrap();
    copy_tree(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join(synthetic("C")),
        &evidence.join("HOST1/C"),
    );
    let before = hashes(&evidence);
    let output = dir.path().join("parsed");
    let r = run(&[
        "auto-parse",
        "-d",
        evidence.to_str().unwrap(),
        "-o",
        output.to_str().unwrap(),
        "-K",
        "-q",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert_eq!(hashes(&evidence), before);
    assert!(!r.all().contains("--reveal"));

    let (header, rows) = csv_rows(&output.join("HOST01/Accounts/DPAPI.csv"));
    assert_eq!(header, HEADER);
    assert_eq!(rows.len(), 33);
    let decrypted: Vec<_> = rows
        .iter()
        .filter(|row| row["Decrypted"] == "Yes")
        .collect();
    assert_eq!(decrypted.len(), 6);
    for row in &rows {
        assert_eq!(row["Secret"], "", "{row:?}");
        // Relative to the computer's volume folder (`HOST1/C`).
        let source = &row["SourceFile"];
        assert!(
            ["Users/", "Windows/", "ProgramData/"]
                .iter()
                .any(|top| source.starts_with(top)),
            "{source}"
        );
    }
    let written = std::fs::read_to_string(output.join("HOST01/Accounts/DPAPI.csv")).unwrap();
    for secret in SECRETS {
        assert!(!written.contains(secret), "{secret}");
    }
    assert!(!output.join("HOST2/Accounts/DPAPI.csv").exists());

    let manifest: Value =
        serde_json::from_str(&std::fs::read_to_string(output.join("manifest.json")).unwrap())
            .unwrap();
    let task = manifest["Tasks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|task| {
            task["Artifact"] == "dpapi" && task["Purpose"] == "artifact" && task["Comp"] == "HOST01"
        })
        .unwrap();
    assert_eq!(task["Category"], "Accounts");
    assert_eq!(task["Status"], "succeeded", "{task}");
    assert_eq!(task["Command"][1], "parse-dpapi");
    assert_eq!(task["Command"][2], "-d");
    let log = std::fs::read_to_string(output.join("HOST01/Accounts/DPAPI-logs.txt")).unwrap();
    assert!(
        log.contains("DPAPI_SYSTEM: 2 values from 1 SYSTEM and SECURITY hive pair"),
        "{log}"
    );
    for secret in SECRETS {
        assert!(!log.contains(secret), "{secret}");
    }
    // The other computer has no DPAPI files: skipped.
    let other = manifest["Tasks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|task| task["Artifact"] == "dpapi" && task["Comp"] == "HOST2")
        .unwrap();
    assert_eq!(other["Status"], "skipped", "{other}");

    // super-timeline: credential and vault last writes, Preferred expiry. Without keys only
    // SYSTEM's credential has a readable last write; the vault's is in clear text.
    let out = dir.path().join("super.jsonl");
    let r = run(&[
        "super-timeline",
        "--no-compression",
        "-d",
        output.to_str().unwrap(),
        "--artifact",
        "dpapi",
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
        assert_eq!(event["Artifact"], "dpapi");
        *types
            .entry(event["TimestampType"].as_str().unwrap().to_owned())
            .or_default() += 1;
    }
    assert_eq!(
        types,
        [
            ("Credential Manager credential last written".to_owned(), 1),
            ("DPAPI preferred master key expires".to_owned(), 4),
            ("Vault credential last written".to_owned(), 2),
        ]
        .into_iter()
        .collect()
    );
    let vault = events
        .iter()
        .find(|e| e["Details"]["Schema"] == "Windows Web Password Credential")
        .unwrap();
    assert_eq!(vault["Timestamp"], "2025-12-12T08:00:00.000010000Z");
    // The resource is encrypted: the file stands for it.
    assert!(
        vault["Path"].as_str().unwrap().ends_with(".vcrd"),
        "{vault}"
    );
    let task = events
        .iter()
        .find(|e| e["TimestampType"] == "Credential Manager credential last written")
        .unwrap();
    assert_eq!(
        task["Path"],
        "Domain:batch=TaskScheduler:Task:{00000000-1111-2222-3333-444444444444}"
    );
    assert_eq!(task["User"], "SYSTEM");
    let text = std::fs::read_to_string(&out).unwrap();
    assert!(!text.contains("\"Secret\""), "{text}");
    for secret in SECRETS {
        assert!(!text.contains(secret), "{secret}");
    }
}

#[test]
fn secrets_keep_their_encoding_and_a_windows_vista_credhist_entry_opens() {
    let rows = rows(&[
        "-d",
        &synthetic("B"),
        "--password",
        SAMPLE_B_PASSWORD,
        "--reveal",
    ]);
    assert_eq!(
        counts(&rows),
        expected(&[
            ("CredHist", (1, 1)),
            ("Credential", (4, 4)),
            ("MasterKey", (2, 2)),
            ("VaultCredential", (1, 1)),
            ("VaultPolicy", (1, 1)),
        ])
    );
    // The CREDHIST entry is SHA-1 and 3DES, its hashes padded to 8 bytes: the old password's
    // hashes in it open the master key still under that password.
    let entry = one(&rows, |row| text(row, "RecordType") == "CredHist");
    assert_eq!(text(entry, "HashAlgorithm"), "SHA-1");
    assert_eq!(text(entry, "CipherAlgorithm"), "3DES");
    assert_eq!(text(entry, "KeySource"), "Password");
    assert_eq!(entry["SecretLength"], 36);
    assert_eq!(entry["Problems"], serde_json::json!([]));
    assert_eq!(text(master_key(&rows, VISTA_B), "KeySource"), "CredHist");
    assert_eq!(text(master_key(&rows, CURRENT_B), "KeySource"), "Password");
    let vista = by_target(&rows, "LegacyGeneric:target=sample/vista");
    assert_eq!(text(vista, "KeySource"), "CredHist");
    assert_eq!(text(vista, "Secret"), "Vista-Secret-8");

    // Domain and vault passwords are UTF-16LE, even when the bytes are valid UTF-8 too.
    for (target, secret) in [
        ("Domain:target=nas.example.test", "あいうえお"),
        ("Domain:target=TERMSRV/rdp-b.example.test", "東山"),
        ("https://intranet.example.test/", "東山"),
    ] {
        let row = by_target(&rows, target);
        assert_eq!(text(row, "Secret"), secret, "{row}");
        assert_eq!(text(row, "SecretFormat"), "UTF-16LE", "{row}");
        assert_eq!(row["Problems"], serde_json::json!([]), "{row}");
    }
    // A generic credential can be either: UTF-8 is shown, and Problems says (without the
    // secret) that the bytes read as UTF-16LE text too.
    let token = by_target(&rows, "git:https://git.example.test");
    assert_eq!(text(token, "Secret"), "gho-Token-B-2026");
    assert_eq!(text(token, "SecretFormat"), "UTF-8");
    assert_eq!(
        token["Problems"],
        serde_json::json!(["the secret also reads as UTF-16LE text; it is shown as UTF-8"])
    );
    // Without --reveal, nothing hints at the content.
    let rows = self::rows(&["-d", &synthetic("B"), "--password", SAMPLE_B_PASSWORD]);
    let token = by_target(&rows, "git:https://git.example.test");
    assert!(token["Secret"].is_null());
    assert_eq!(token["Problems"], serde_json::json!([]));
}

#[test]
fn profiles_with_the_same_folder_name_keep_their_own_sids() {
    // Two computers, each with a profile folder named sample.
    let dir = tempfile::tempdir().unwrap();
    copy_tree(Path::new(&synthetic("C")), &dir.path().join("host-a"));
    copy_tree(Path::new(&synthetic("B")), &dir.path().join("host-b"));
    let root = dir.path().to_str().unwrap();
    let check = |rows: &[Value]| {
        let blobs: Vec<&Value> = rows
            .iter()
            .filter(|row| {
                ["Credential", "VaultPolicy", "VaultCredential"].contains(&text(row, "RecordType"))
                    && text(row, "SourceFile").contains("Users/sample/")
            })
            .collect();
        assert_eq!(blobs.len(), 11 + 6);
        for row in blobs {
            let sid = if text(row, "SourceFile").starts_with("host-a/") {
                SAMPLE_SID
            } else {
                SAMPLE_B_SID
            };
            assert_eq!(text(row, "User"), "sample", "{row}");
            assert_eq!(text(row, "UserSID"), sid, "{row}");
        }
    };
    check(&rows(&["-d", root]));
    let opened = rows(&[
        "-d",
        root,
        "--password",
        "Sample-Pass-2026!",
        "--password",
        SAMPLE_B_PASSWORD,
    ]);
    check(&opened);
    let token = by_target(&opened, "git:https://git.example.test");
    assert_eq!(text(token, "Decrypted"), "Yes");

    // One profile folder with master keys for two SIDs: each item takes its master key's owner.
    let dir = tempfile::tempdir().unwrap();
    let profile = dir.path().join("Users/sample/AppData");
    copy_tree(
        Path::new(&synthetic(
            "C/Users/sample/AppData/Roaming/Microsoft/Protect",
        )),
        &profile.join("Roaming/Microsoft/Protect"),
    );
    copy_tree(
        Path::new(&synthetic(
            "C/Users/domainuser/AppData/Roaming/Microsoft/Protect",
        )),
        &profile.join("Roaming/Microsoft/Protect"),
    );
    copy_tree(
        Path::new(&synthetic(
            "C/Users/sample/AppData/Roaming/Microsoft/Credentials",
        )),
        &profile.join("Local/Microsoft/Credentials"),
    );
    copy_tree(
        Path::new(&synthetic(
            "C/Users/domainuser/AppData/Local/Microsoft/Credentials",
        )),
        &profile.join("Local/Microsoft/Credentials"),
    );
    let rows = rows(&["-d", dir.path().to_str().unwrap()]);
    let credentials: Vec<&Value> = rows
        .iter()
        .filter(|row| text(row, "RecordType") == "Credential")
        .collect();
    assert_eq!(credentials.len(), 4);
    for row in credentials {
        let sid = if text(row, "MasterKeyGUID") == DOMAIN {
            DOMAIN_SID
        } else {
            SAMPLE_SID
        };
        assert_eq!(text(row, "UserSID"), sid, "{row}");
        assert_eq!(
            text(row, "UserSource"),
            "Profile folder, Master key",
            "{row}"
        );
    }
}

/// A CREDHIST file with one entry for SYSTEM (S-1-5-18), as a user could plant in a profile.
fn system_credhist() -> Vec<u8> {
    let sid = [1u8, 1, 0, 0, 0, 0, 0, 5, 18, 0, 0, 0];
    let mut entry = Vec::new();
    for value in [1u32, 0x800e, 4000, 12, 0x6610, 20, 20] {
        entry.extend(value.to_le_bytes());
    }
    entry.extend([0x11; 16]);
    entry.extend(sid);
    entry.extend([0x22; 48]);
    entry.extend(1u32.to_le_bytes());
    entry.extend([0x33; 16]);
    let len = u32::try_from(entry.len() + 4).unwrap();
    entry.extend(len.to_le_bytes());
    let mut file = 1u32.to_le_bytes().to_vec();
    file.extend([0x44; 16]);
    file.extend(0u32.to_le_bytes());
    file.extend(entry);
    file
}

#[test]
fn dpapi_system_is_tried_only_on_keys_in_system_folders() {
    let dir = tempfile::tempdir().unwrap();
    let c = dir.path().join("C");
    copy_tree(Path::new(&synthetic("C")), &c);
    let machine_key = c
        .join("Windows/System32/Microsoft/Protect/S-1-5-18")
        .join(MACHINE);
    // A user's copies of SYSTEM's machine key, in folders a user can make, and a CREDHIST file
    // for SYSTEM.
    let planted = [
        "Users/sample/AppData/Roaming/Microsoft/Protect/S-1-5-18",
        "Users/sample/Windows/System32/Microsoft/Protect/S-1-5-18",
    ];
    for folder in planted {
        std::fs::create_dir_all(c.join(folder)).unwrap();
        std::fs::copy(&machine_key, c.join(folder).join(MACHINE)).unwrap();
    }
    let protect = c.join("Users/planter/AppData/Roaming/Microsoft/Protect");
    std::fs::create_dir_all(&protect).unwrap();
    std::fs::write(protect.join("CREDHIST"), system_credhist()).unwrap();

    let rows = rows(&["-d", c.to_str().unwrap()]);
    let copies: Vec<&Value> = rows
        .iter()
        .filter(|row| {
            text(row, "MasterKeyGUID") == MACHINE && text(row, "SourceFile").starts_with("Users/")
        })
        .collect();
    assert_eq!(copies.len(), 2);
    for row in copies {
        assert_eq!(text(row, "Decrypted"), "No", "{row}");
        assert_eq!(text(row, "Reason"), "No key given", "{row}");
    }
    let entry = one(&rows, |row| {
        text(row, "RecordType") == "CredHist" && text(row, "SourceFile").contains("planter")
    });
    assert_eq!(text(entry, "UserSID"), "S-1-5-18");
    assert_eq!(text(entry, "Reason"), "No key given");
    // The machine key in its place still opens, and so do the items under it.
    let machine = one(&rows, |row| {
        text(row, "MasterKeyGUID") == MACHINE
            && text(row, "RecordType") == "MasterKey"
            && text(row, "SourceFile").starts_with("Windows/")
    });
    assert_eq!(text(machine, "KeySource"), "DPAPISystem");
    let wifi = one(&rows, |row| text(row, "SSID") == "Lab-WiFi");
    assert_eq!(text(wifi, "Decrypted"), "Yes");
}

#[test]
fn a_preferred_file_given_alone_reads_the_master_key_it_names() {
    let preferred = synthetic(&format!(
        "C/Users/sample/AppData/Roaming/Microsoft/Protect/{SAMPLE_SID}/Preferred"
    ));
    let rows = rows(&["-f", &preferred]);
    assert_eq!(rows.len(), 1);
    let key = master_key(&rows, CURRENT);
    assert_eq!(text(key, "Preferred"), "Yes");
    assert_eq!(text(key, "PreferredExpiryTime"), "2026-03-12T08:00:00Z");
    assert_eq!(text(key, "Reason"), "No key given");
    let rows = self::rows(&["-f", &preferred, "--password", SAMPLE_PASSWORD]);
    assert_eq!(rows.len(), 1);
    assert_eq!(text(&rows[0], "KeySource"), "Password");
}
