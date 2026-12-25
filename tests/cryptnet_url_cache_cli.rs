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

//! `parse-file cryptnet-url-cache` and its `auto-parse` and `super-timeline` integration, on the
//! synthetic caches of `test_files/cryptnet_url_cache/` (written by `make_synthetic.py`, whose
//! values these tests check).

use md5::Md5;
use serde_json::Value;
use sha1::Sha1;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::process::Command;

const SYNTHETIC: &str = "test_files/cryptnet_url_cache/synthetic";
const USER: &str = "C/Users/alice/AppData/LocalLow/Microsoft/CryptnetUrlCache";
const SYSTEM: &str =
    "C/Windows/System32/config/systemprofile/AppData/LocalLow/Microsoft/CryptnetUrlCache";
/// The certutil download's entry: the MD5 of its URL in UTF-16LE.
const AGENT: &str = "42144B09D3FB4C625C8B9515846C4CD0";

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

fn cache(args: &[&str]) -> Run {
    let mut all = vec!["parse-file", "cryptnet-url-cache"];
    all.extend(args);
    all.extend(["-K", "-q"]);
    run(&all)
}

/// The records of `-t jsonl` on stdout.
fn rows(args: &[&str]) -> Vec<Value> {
    let mut all = args.to_vec();
    all.extend(["-t", "jsonl"]);
    let r = cache(&all);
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

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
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

fn by_url<'a>(rows: &'a [Value], url: &str) -> &'a Value {
    rows.iter()
        .find(|row| text(row, "URL") == url)
        .unwrap_or_else(|| panic!("no record for {url}"))
}

#[test]
fn every_header_field_and_the_content_are_decoded() {
    let rows = rows(&["-d", SYNTHETIC]);
    assert_eq!(rows.len(), 15);

    let content = std::fs::read(fixture(&format!("{USER}/Content/{AGENT}"))).unwrap();
    let agent = by_url(&rows, "http://198.51.100.23/tools/agent.exe");
    let expected = serde_json::json!({
        "LastSyncTime": "2024-03-05T09:14:22.123456700Z",
        "URL": "http://198.51.100.23/tools/agent.exe",
        "Host": "198.51.100.23",
        "Profile": "alice",
        "Package": null,
        "ObjectType": "None",
        "ContentKind": "PE",
        "ContentSize": 512,
        "MD5": hex(&Md5::digest(&content)),
        "SHA1": hex(&Sha1::digest(&content)),
        "SHA256": hex(&Sha256::digest(&content)),
        "ETag": "\"5f2a-61c3b0e4d2a40\"",
        "LastModified": "2024-03-04T22:01:13Z",
        "MaxAge": null,
        "ResponseType": "HTTP",
        "ResponseFlags": null,
        "ThisUpdate": null,
        "NextUpdate": null,
        "PublishTime": null,
        "PreFetchStatus": null,
        "ExpireTime": null,
        "FlushExemptSeconds": "Default",
        "ProxyID": "5A3C19E2",
        "NameMatchesURL": true,
        "SourceFile": format!("{USER}/MetaData/{AGENT}"),
        "ContentFile": format!("{USER}/Content/{AGENT}"),
        "Problems": [],
    });
    assert_eq!(agent, &expected);

    // A CRL in SYSTEM's cache: the pre-fetch structure, a validated HTTP response.
    let crl = by_url(&rows, "http://crl.example.com/ExampleRootCA.crl");
    for (field, value) in [
        ("Profile", "SYSTEM"),
        ("ObjectType", "CRL"),
        ("ContentKind", "ASN.1"),
        ("ResponseFlags", "Validated"),
        ("ThisUpdate", "2024-02-28T09:03:31Z"),
        ("NextUpdate", "2024-03-20T09:03:31Z"),
        ("ExpireTime", "2024-03-20T09:03:31Z"),
        ("PreFetchStatus", "OCSP offline"),
        ("ETag", "\"3e1f-60f2a9b7c4d10\""),
    ] {
        assert_eq!(text(crl, field), value, "{field}");
    }
    assert_eq!(crl["MaxAge"], 1800);
    assert!(text(crl, "SourceFile").starts_with(SYSTEM));

    // An OCSP response's name is `<hash>_<MD5 of the URL>`; the AppContainer's cache has its
    // package.
    let ocsp: Vec<&Value> = rows
        .iter()
        .filter(|row| text(row, "ObjectType") == "OCSP")
        .collect();
    assert_eq!(ocsp.len(), 3);
    for row in &ocsp {
        assert_eq!(row["NameMatchesURL"], true, "{row}");
        assert!(text(row, "SourceFile").contains('_'));
        assert_eq!(text(row, "ResponseType"), "None");
    }
    let app = ocsp.iter().find(|row| !row["Package"].is_null()).unwrap();
    assert_eq!(text(app, "Package"), "Microsoft.WindowsStore_8wekyb3d8bbwe");
    assert_eq!(text(app, "Profile"), "alice");
    let pending = ocsp
        .iter()
        .find(|row| text(row, "Profile") == "NetworkService")
        .unwrap();
    assert_eq!(text(pending, "PreFetchStatus"), "Pending");
    assert_eq!(pending["MaxAge"], 86400);
    assert!(
        ocsp.iter()
            .any(|row| text(row, "PreFetchStatus") == "Error 50")
    );

    // Windows Update's trust lists: flushing turned off, a placeholder without content.
    let disallowed = rows
        .iter()
        .find(|row| text(row, "ObjectType") == "DisallowedCertCab")
        .unwrap();
    assert_eq!(text(disallowed, "FlushExemptSeconds"), "Disabled");
    assert_eq!(text(disallowed, "ContentKind"), "Empty");
    assert_eq!(text(disallowed, "PublishTime"), "2024-03-05T18:51:36Z");
    assert_eq!(text(disallowed, "ResponseType"), "None");
    let pins = rows
        .iter()
        .find(|row| text(row, "ObjectType") == "PinRulesCab")
        .unwrap();
    assert_eq!(text(pins, "ContentKind"), "CAB");
    assert_eq!(text(pins, "ProxyID"), "47D10B6E");
}

#[test]
fn missing_and_damaged_files_are_reported_in_problems() {
    let rows = rows(&["-d", SYNTHETIC]);
    let problems = |needle: &str| -> Vec<&Value> {
        rows.iter()
            .filter(|row| {
                row["Problems"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|p| p.as_str().unwrap().contains(needle))
            })
            .collect()
    };
    // The quarantined download keeps its MetaData.
    let zip = problems("No Content file has this name");
    assert!(zip.iter().any(
        |row| text(row, "URL") == "http://198.51.100.23/tools/archive.zip"
            && row["ContentSize"] == 48213
            && row["ContentKind"].is_null()
    ));
    let orphan = problems("No MetaData file has this name");
    assert_eq!(orphan.len(), 1);
    assert!(orphan[0]["LastSyncTime"].is_null());
    assert!(orphan[0]["SourceFile"].is_null());
    assert_eq!(text(orphan[0], "ContentKind"), "Text");
    assert_eq!(orphan[0]["ContentSize"], 61);
    assert_eq!(text(orphan[0], "Profile"), "alice");

    assert_eq!(
        problems("Shorter than the 116-byte header (60 bytes)").len(),
        1
    );
    let past = problems("The URL (4096 bytes) runs past the end of the file");
    assert_eq!(past.len(), 1);
    assert!(past[0]["URL"].is_null());
    assert_eq!(text(past[0], "LastSyncTime"), "2024-03-06T10:00:01Z");
    let layout = problems("Not the known header layout (sizes 112, 48, 16, 32");
    assert_eq!(layout.len(), 1);
    assert_eq!(text(layout[0], "URL"), "http://198.51.100.40/layout.bin");
    assert!(layout[0]["ObjectType"].is_null());
    assert!(layout[0]["ResponseType"].is_null());
    let renamed = problems("The file's name is not the MD5 of its URL");
    assert_eq!(renamed.len(), 1);
    assert_eq!(renamed[0]["NameMatchesURL"], false);
    assert!(
        renamed[0]["Problems"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p == "The Content file has 512 bytes; the MetaData file says 600")
    );
    // A damaged cache's profile is unknown.
    assert!(renamed[0]["Profile"].is_null());
}

#[test]
fn csv_and_json_hold_the_same_values() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("cache.csv");
    let r = cache(&["-d", SYNTHETIC, "-o", out.to_str().unwrap()]);
    assert_eq!(r.code, 0, "{}", r.all());
    let (header, csv) = csv_rows(&out);
    let json = rows(&["-d", SYNTHETIC]);
    assert_eq!(csv.len(), json.len());
    assert_eq!(header[0], "LastSyncTime");
    for (row, record) in csv.iter().zip(&json) {
        let keys: Vec<&String> = record.as_object().unwrap().keys().collect();
        assert_eq!(header.iter().collect::<Vec<_>>(), keys);
        for (key, value) in record.as_object().unwrap() {
            let expected = match value {
                Value::Null => String::new(),
                Value::String(s) => s.clone(),
                Value::Array(items) => items
                    .iter()
                    .map(|i| i.as_str().unwrap())
                    .collect::<Vec<_>>()
                    .join("; "),
                other => other.to_string(),
            };
            assert_eq!(row[key], expected, "{key}");
        }
    }
    let pretty = dir.path().join("cache.json");
    let r = cache(&[
        "-d",
        SYNTHETIC,
        "-o",
        pretty.to_str().unwrap(),
        "-t",
        "json",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    let text = std::fs::read_to_string(&pretty).unwrap();
    assert!(text.starts_with("{\n  \"LastSyncTime\""));
}

#[test]
fn the_summary_lists_downloads_that_are_not_certificate_data() {
    let r = run(&[
        "parse-file",
        "cryptnet-url-cache",
        "-d",
        &format!("{SYNTHETIC}/C"),
        "-K",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    for needle in [
        "Caches with entries: 4 (NetworkService: 1, SYSTEM: 1, alice: 1, alice (AppContainer): 1)",
        "Entries: 11",
        "Object types: CRL: 1, DisallowedCertCab: 1, None: 4, OCSP: 3, PinRulesCab: 1",
        "Content: ASN.1: 5, CAB: 1, Empty: 1, PE: 1, Text: 2",
        "MetaData files without a Content file: 1",
        "Content files without a MetaData file: 1",
        "Downloads that are not certificate data:",
        "2024-03-05T09:16:40.500Z  https://files.example.org/stage/run.ps1  (Text, 52 B)  [alice]",
        "2024-03-05T09:14:22.123456700Z  http://198.51.100.23/tools/agent.exe  (PE, 512 B)  [alice]",
        "Entries whose Content file is missing (deleted or quarantined?):",
        "2024-03-05T09:15:03Z  http://198.51.100.23/tools/archive.zip  (47.1 KiB)  [alice]",
        "To save every record, add -o <FILE>",
    ] {
        assert!(r.stdout.contains(needle), "{needle}\n{}", r.stdout);
    }
    // Certificate data, and Windows Update's trust list CAB, are not listed.
    let list = r
        .stdout
        .split("Downloads that are not certificate data:")
        .nth(1)
        .unwrap()
        .split("Entries whose Content file")
        .next()
        .unwrap();
    for absent in ["ExampleRootCA", "pinrulesstl", "ExampleCodeSigningCA2023"] {
        assert!(!list.contains(absent), "{absent}\n{list}");
    }
}

#[test]
fn the_summary_orders_subseconds_and_distinguishes_unknown_from_empty() {
    let tmp = tempfile::tempdir().unwrap();
    let cache = tmp.path().join("CryptnetUrlCache");
    let meta = cache.join("MetaData");
    let content = cache.join("Content");
    std::fs::create_dir_all(&meta).unwrap();
    std::fs::create_dir(&content).unwrap();
    let mut bytes = std::fs::read(fixture(&format!("{USER}/MetaData/{AGENT}"))).unwrap();
    let original = u64::from_le_bytes(bytes[16..24].try_into().unwrap());
    let whole = original / 10_000_000 * 10_000_000;
    for (name, ticks) in [("earlier", whole), ("later", whole + 1)] {
        bytes[16..24].copy_from_slice(&ticks.to_le_bytes());
        std::fs::write(meta.join(name), &bytes).unwrap();
        std::fs::write(meta.join(format!("{name}-missing")), &bytes).unwrap();
        std::fs::copy(
            fixture(&format!("{USER}/Content/{AGENT}")),
            content.join(name),
        )
        .unwrap();
    }
    std::fs::write(meta.join("truncated"), [0]).unwrap();
    let report = self::cache(&["-d", cache.to_str().unwrap()]);
    assert_eq!(report.code, 0, "{}", report.all());
    let (downloads, missing) = report
        .stdout
        .split_once("Entries whose Content file")
        .unwrap();
    for section in [downloads, missing] {
        let early = section.find("09:14:22Z").unwrap();
        let late = section.find("09:14:22.000000100Z").unwrap();
        assert!(late < early, "{section}");
    }
    assert!(missing.contains("(unknown size)"), "{missing}");
    assert!(!missing.contains("(0 B)"), "{missing}");
}

#[test]
fn one_metadata_file_is_read_with_its_content() {
    let path = format!("{SYNTHETIC}/{USER}/MetaData/{AGENT}");
    let rows = rows(&["-f", &path]);
    assert_eq!(rows.len(), 1);
    assert_eq!(text(&rows[0], "ContentKind"), "PE");
    assert_eq!(text(&rows[0], "Profile"), "alice");
    assert_eq!(text(&rows[0], "SourceFile"), format!("MetaData/{AGENT}"));
    assert_eq!(text(&rows[0], "ContentFile"), format!("Content/{AGENT}"));

    // Outside a cache folder, there is no Content file to read.
    let dir = tempfile::tempdir().unwrap();
    let copy = dir.path().join(AGENT);
    std::fs::copy(fixture(&format!("{USER}/MetaData/{AGENT}")), &copy).unwrap();
    let rows = self::rows(&["-f", copy.to_str().unwrap()]);
    assert_eq!(rows.len(), 1);
    assert_eq!(
        text(&rows[0], "URL"),
        "http://198.51.100.23/tools/agent.exe"
    );
    assert_eq!(rows[0]["Problems"][0], "No Content file has this name");
}

#[test]
fn a_cache_folder_under_another_name_and_its_subfolders_are_read() {
    let dir = tempfile::tempdir().unwrap();
    let renamed = dir.path().join("collected-cache");
    std::fs::create_dir_all(&renamed).unwrap();
    copy_tree(&fixture(USER), &renamed);
    let rows = rows(&["-d", renamed.to_str().unwrap()]);
    assert_eq!(rows.len(), 6);
    assert!(
        rows.iter()
            .all(|row| row["SourceFile"].is_null()
                || text(row, "SourceFile").starts_with("MetaData/"))
    );
    let meta = renamed.join("MetaData");
    let rows = self::rows(&["-d", meta.to_str().unwrap()]);
    assert_eq!(rows.len(), 6);
}

#[test]
fn relative_paths_find_both_sides_without_the_analysts_account() {
    let tmp = tempfile::tempdir().unwrap();
    let cache = tmp.path().join("Users/analyst/Desktop/copy");
    std::fs::create_dir_all(&cache).unwrap();
    copy_tree(&fixture(USER), &cache);
    let meta = cache.join("MetaData");
    let from_cache = format!("MetaData/{AGENT}");
    for (dir, arg, path, expected) in [
        (&cache, "-d", "MetaData", 6),
        (&cache, "-d", "Content", 6),
        (&cache, "-f", from_cache.as_str(), 1),
        (&meta, "-f", AGENT, 1),
        (&meta, "-d", ".", 6),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_juntei"))
            .current_dir(dir)
            .args([
                "parse-file",
                "cryptnet-url-cache",
                arg,
                path,
                "-K",
                "-q",
                "-t",
                "jsonl",
            ])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{path}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let parsed: Vec<Value> = String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .map(|s| serde_json::from_str(s).unwrap())
            .collect();
        assert_eq!(parsed.len(), expected);
        let agent = by_url(&parsed, "http://198.51.100.23/tools/agent.exe");
        assert_eq!(agent["ContentKind"], "PE");
        assert_eq!(agent["SourceFile"], from_cache);
        assert_eq!(agent["ContentFile"], format!("Content/{AGENT}"));
        assert!(agent["Profile"].is_null());
    }
    let loose = cache.join(AGENT);
    std::fs::copy(meta.join(AGENT), &loose).unwrap();
    let one = rows(&["-f", loose.to_str().unwrap()]);
    assert!(one[0]["Profile"].is_null());
    assert_eq!(one[0]["SourceFile"], AGENT);
}

fn single_pair() -> tempfile::TempDir {
    let tmp = tempfile::tempdir().unwrap();
    for side in ["Content", "MetaData"] {
        let dir = tmp.path().join(side);
        std::fs::create_dir(&dir).unwrap();
        std::fs::copy(fixture(&format!("{USER}/{side}/{AGENT}")), dir.join(AGENT)).unwrap();
    }
    tmp
}

#[test]
fn unrelated_content_in_the_evidence_root_is_not_a_cache() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    std::fs::create_dir(root.join("Content")).unwrap();
    std::fs::write(root.join("Content/unrelated.txt"), "outside the cache").unwrap();
    let nested = root.join("Content").join(USER);
    std::fs::create_dir_all(&nested).unwrap();
    copy_tree(&fixture(USER), &nested);
    for dir in [root.to_path_buf(), root.join("Content")] {
        let parsed = rows(&["-d", dir.to_str().unwrap()]);
        assert_eq!(parsed.len(), 6);
        assert!(parsed.iter().all(|row| row["Profile"] == "alice"));
        assert!(
            parsed
                .iter()
                .all(|row| !row.to_string().contains(root.to_str().unwrap()))
        );
    }
}

#[test]
fn a_renamed_cache_can_be_recognized_by_its_header() {
    let tmp = single_pair();
    for side in ["MetaData", "Content"] {
        let original = tmp.path().join(side).join(AGENT);
        std::fs::rename(&original, original.with_file_name("copy")).unwrap();
    }
    let entries = rows(&["-d", tmp.path().to_str().unwrap()]);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["ContentKind"], "PE");
    assert_eq!(entries[0]["NameMatchesURL"], false);
}

#[test]
fn a_single_case_changed_content_copy_still_matches() {
    let tmp = single_pair();
    let dir = tmp.path();
    let exact = dir.join("Content").join(AGENT);
    std::fs::rename(&exact, dir.join("renaming")).unwrap();
    std::fs::rename(
        dir.join("renaming"),
        exact.with_file_name(AGENT.to_ascii_lowercase()),
    )
    .unwrap();
    let parsed = rows(&["-d", dir.to_str().unwrap()]);
    assert_eq!(parsed.len(), 1);
    assert_eq!(parsed[0]["ContentKind"], "PE");
    assert!(parsed[0]["Problems"].as_array().unwrap().is_empty());
}

#[test]
fn case_variants_are_preserved_and_protected_from_clobber() {
    let tmp = single_pair();
    let dir = tmp.path();
    let exact = dir.join("Content").join(AGENT);
    let other = exact.with_file_name(AGENT.to_ascii_lowercase());
    if other.exists() {
        return; // Case-insensitive filesystem.
    }
    std::fs::write(&other, "Different content").unwrap();
    let before = hashes(dir);
    for (option, input) in [
        ("-d", dir.to_path_buf()),
        ("-f", dir.join("MetaData").join(AGENT)),
    ] {
        for path in [&exact, &other] {
            let r = cache(&[
                option,
                input.to_str().unwrap(),
                "-C",
                "-o",
                path.to_str().unwrap(),
            ]);
            assert_eq!(r.code, 1, "{}", r.all());
            assert_eq!(hashes(dir), before);
        }
        let entries = rows(&[option, input.to_str().unwrap()]);
        assert_eq!(entries.len(), if option == "-d" { 2 } else { 1 });
        let agent = by_url(&entries, "http://198.51.100.23/tools/agent.exe");
        assert_eq!(agent["ContentFile"], format!("Content/{AGENT}"));
        assert_eq!(agent["ContentKind"], "PE");
        assert!(
            entries
                .iter()
                .all(|row| row["Problems"].to_string().contains("ambiguous"))
        );
    }
    // Two metadata files must never claim the same payload.
    std::fs::copy(
        dir.join("MetaData").join(AGENT),
        dir.join("MetaData").join(AGENT.to_ascii_lowercase()),
    )
    .unwrap();
    let entries = rows(&["-d", dir.to_str().unwrap()]);
    assert_eq!(entries.len(), 2);
    for row in entries {
        assert_eq!(
            text(&row, "SourceFile").split('/').next_back(),
            text(&row, "ContentFile").split('/').next_back()
        );
    }
    std::fs::remove_file(&exact).unwrap();
    let entries = rows(&["-d", dir.to_str().unwrap()]);
    assert_eq!(
        entries
            .iter()
            .filter(|row| !row["ContentFile"].is_null())
            .count(),
        1
    );
    // Selecting a single metadata file must not steal the other file's payload.
    let upper = dir.join("MetaData").join(AGENT);
    let lower = upper.with_file_name(AGENT.to_ascii_lowercase());
    for (path, paired) in [(&upper, false), (&lower, true)] {
        let one = rows(&["-f", path.to_str().unwrap()]);
        assert_eq!(one.len(), 1);
        assert_eq!(one[0]["ContentFile"].is_string(), paired);
        assert!(one[0]["Problems"].to_string().contains("ambiguous"));
    }
    let before = hashes(dir);
    let result = cache(&[
        "-f",
        upper.to_str().unwrap(),
        "-C",
        "-o",
        lower.to_str().unwrap(),
    ]);
    assert_eq!(result.code, 1, "{}", result.all());
    assert_eq!(hashes(dir), before);
}

#[test]
fn single_entry_export_cannot_clobber_a_different_cache_entry() {
    let tmp = single_pair();
    let input = tmp.path().join("MetaData").join(AGENT);
    for side in ["MetaData", "Content"] {
        let sibling = tmp
            .path()
            .join(side)
            .join("0123456789ABCDEF0123456789ABCDEF");
        std::fs::write(&sibling, b"other cache entry").unwrap();
        let alias = tmp.path().join(format!("{side}-export.csv"));
        std::fs::hard_link(&sibling, &alias).unwrap();
        for output in [&sibling, &alias] {
            let result = cache(&[
                "-f",
                input.to_str().unwrap(),
                "-C",
                "-o",
                output.to_str().unwrap(),
            ]);
            assert_eq!(result.code, 1, "{}", result.all());
            assert_eq!(std::fs::read(&sibling).unwrap(), b"other cache entry");
        }
    }
    let export = tmp.path().join("export.csv");
    std::fs::write(&export, b"old export").unwrap();
    let result = cache(&[
        "-f",
        input.to_str().unwrap(),
        "-C",
        "-o",
        export.to_str().unwrap(),
    ]);
    assert_eq!(result.code, 0, "{}", result.all());
    assert_eq!(csv_rows(&export).1.len(), 1);
}

#[cfg(unix)]
#[test]
fn single_entry_does_not_follow_a_linked_metadata_directory() {
    let tmp = single_pair();
    let outside = tmp.path().join("outside");
    let metadata = tmp.path().join("MetaData");
    std::fs::rename(&metadata, &outside).unwrap();
    std::os::unix::fs::symlink(&outside, &metadata).unwrap();
    let result = cache(&["-f", metadata.join(AGENT).to_str().unwrap(), "-t", "jsonl"]);
    assert_eq!(result.code, 1, "{}", result.all());
    assert!(result.stdout.is_empty());
    assert!(result.stderr.contains("symbolic link"));
}

#[test]
fn content_survives_unreadable_metadata_without_becoming_an_orphan() {
    let tmp = single_pair();
    let path = tmp.path().join("MetaData").join(AGENT);
    std::fs::File::create(&path)
        .unwrap()
        .set_len(1024 * 1024 + 1)
        .unwrap();
    for (arg, input) in [("-d", tmp.path()), ("-f", path.as_path())] {
        let entries = rows(&[arg, input.to_str().unwrap()]);
        assert_eq!(entries.len(), 1);
        let row = &entries[0];
        assert_eq!(row["SourceFile"], format!("MetaData/{AGENT}"));
        assert_eq!(row["ContentKind"], "PE");
        assert_eq!(row["ContentSize"], 512);
        assert!(row["NameMatchesURL"].is_null());
        assert!(row["Problems"].to_string().contains("too large"));
        assert!(!row["Problems"].to_string().contains("No MetaData"));
    }
}

#[cfg(unix)]
#[test]
fn cache_links_do_not_hash_an_external_file() {
    let tmp = single_pair();
    let link = tmp.path().join("Content").join(AGENT);
    std::fs::remove_file(&link).unwrap();
    std::os::unix::fs::symlink(fixture(&format!("{USER}/Content/{AGENT}")), &link).unwrap();
    let data = rows(&["-d", tmp.path().to_str().unwrap()]);
    assert!(data[0]["SHA256"].is_null());
    assert_eq!(data[0]["ContentFile"], format!("Content/{AGENT}"));
    assert!(data[0]["Problems"].to_string().contains("symbolic link"));
    assert!(!data[0]["Problems"].to_string().contains("No Content"));
}

#[test]
fn a_content_file_is_never_interpreted_as_metadata() {
    let r = cache(&[
        "-f",
        fixture(&format!("{USER}/Content/{AGENT}"))
            .to_str()
            .unwrap(),
        "-t",
        "jsonl",
    ]);
    assert_eq!(r.code, 1);
    assert!(r.stdout.is_empty());
    assert!(r.stderr.contains("MetaData"));
}

#[test]
fn other_inputs_and_outputs_are_refused() {
    let r = cache(&["-d", "test_files/pca"]);
    assert_eq!(r.code, 1);
    assert!(
        r.all().contains("No CryptnetUrlCache folders"),
        "{}",
        r.all()
    );
    let r = cache(&["-f", "test_files/does-not-exist"]);
    assert_eq!(r.code, 1);
    assert!(r.all().contains("The file does not exist"), "{}", r.all());

    // An input file is never the output, even with -C.
    let dir = tempfile::tempdir().unwrap();
    let evidence = dir.path().join("cache");
    std::fs::create_dir_all(&evidence).unwrap();
    copy_tree(&fixture(USER), &evidence);
    let target = evidence.join("Content").join(AGENT);
    let before = std::fs::read(&target).unwrap();
    let r = cache(&[
        "-d",
        evidence.to_str().unwrap(),
        "-o",
        target.to_str().unwrap(),
        "-C",
    ]);
    assert_eq!(r.code, 1, "{}", r.all());
    assert_eq!(std::fs::read(&target).unwrap(), before);
}

#[test]
fn help_names_the_command_and_its_options() {
    let r = run(&["parse-file", "cryptnet-url-cache", "-h"]);
    assert_eq!(r.code, 0, "{}", r.all());
    for needle in [
        "juntei parse-file cryptnet-url-cache <INPUT> [OPTIONS]",
        "certutil -urlcache",
        "--directory <DIR>",
        "--file <FILE>",
        "--output <FILE>",
        "--output-type <TYPE>",
        "--clobber",
    ] {
        assert!(r.stdout.contains(needle), "{needle}: {}", r.stdout);
    }
    let r = run(&["parse-file", "-h"]);
    assert!(r.stdout.contains("cryptnet-url-cache"), "{}", r.stdout);
}

#[test]
fn auto_parse_saves_the_cache_under_network_activity_and_the_timelines() {
    let dir = tempfile::tempdir().unwrap();
    let evidence = dir.path().join("evidence");
    std::fs::create_dir_all(evidence.join("HOST1/C/Windows/System32")).unwrap();
    std::fs::create_dir_all(evidence.join("HOST2/C/Windows/System32")).unwrap();
    copy_tree(&fixture("C"), &evidence.join("HOST1/C"));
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

    let (header, rows) = csv_rows(&output.join("HOST1/NetworkActivity/CryptnetUrlCache.csv"));
    assert_eq!(header[0], "LastSyncTime");
    assert_eq!(rows.len(), 11);
    assert!(
        rows.iter()
            .any(|row| row["URL"] == "http://198.51.100.23/tools/agent.exe"
                && row["SourceFile"].starts_with("Users/alice/"))
    );
    assert!(
        !output
            .join("HOST2/NetworkActivity/CryptnetUrlCache.csv")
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
            task["Artifact"] == "cryptnet-url-cache"
                && task["Purpose"] == "artifact"
                && task["Comp"] == "HOST1"
        })
        .unwrap();
    assert_eq!(task["Category"], "NetworkActivity");
    assert_eq!(task["Status"], "succeeded", "{task}");
    assert_eq!(task["Command"][1], "parse-file");
    assert_eq!(task["Command"][2], "cryptnet-url-cache");

    let combined: Vec<Value> = std::fs::read_to_string(&timeline)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .filter(|record: &Value| record["Artifact"] == "cryptnet-url-cache")
        .collect();
    assert_eq!(combined.len(), 11);

    // super-timeline: one event per entry with a last sync time (not the Content file alone).
    let out = dir.path().join("super.jsonl");
    let r = run(&[
        "super-timeline",
        "--no-compression",
        "-d",
        output.to_str().unwrap(),
        "--artifact",
        "cryptnet-url-cache",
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
    assert_eq!(events.len(), 10);
    for event in &events {
        assert_eq!(event["Artifact"], "cryptnet-url-cache");
        assert_eq!(
            event["TimestampType"],
            "CryptnetUrlCache download or revalidation"
        );
    }
    let agent = events
        .iter()
        .find(|e| e["Path"] == "http://198.51.100.23/tools/agent.exe")
        .unwrap();
    assert_eq!(text(agent, "Timestamp"), "2024-03-05T09:14:22.123456700Z");
    assert_eq!(text(agent, "User"), "alice");
}
