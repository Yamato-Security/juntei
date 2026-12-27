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

//! `parse-file thumbcache` and its `auto-parse` and `super-timeline` integration, on the caches of
//! `test_files/thumbcache/`: synthetic caches of every format version (written by
//! `make_synthetic.py`, whose `expected.json` these tests check), caches Windows 11 wrote on a lab
//! VM for thumbnails of images made for these tests, and the DFIR Artifact Museum's Windows 11
//! caches, which link to its Windows Search database in `test_files/windows_search/museum/`.

use flate2::read::GzDecoder;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::process::Command;

const SYNTHETIC: &str = "test_files/thumbcache/synthetic";
const WIN10: &str = "win10/Users/analyst/AppData/Local/Microsoft/Windows/Explorer";
const EXPLORER: &str = "AppData/Local/Microsoft/Windows/Explorer";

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

fn thumbcache(args: &[&str]) -> Run {
    let mut all = vec!["parse-file", "thumbcache"];
    all.extend(args);
    all.extend(["-K", "-q"]);
    run(&all)
}

/// The records of `-t jsonl` on stdout.
fn rows(args: &[&str]) -> Vec<Value> {
    let mut all = args.to_vec();
    all.extend(["-t", "jsonl"]);
    let r = thumbcache(&all);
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
        .join("test_files/thumbcache")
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

/// The `.gz` files of a fixture folder, decompressed into `to`.
fn gunzip_folder(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if let Some(name) = name.strip_suffix(".gz") {
            let mut input = GzDecoder::new(std::fs::File::open(entry.path()).unwrap());
            let mut output = std::fs::File::create(to.join(name)).unwrap();
            std::io::copy(&mut input, &mut output).unwrap();
        }
    }
}

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap().flatten() {
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target).unwrap();
        }
    }
}

#[test]
fn every_version_gives_the_values_the_generator_wrote() {
    let expected: Vec<Value> =
        serde_json::from_str(&std::fs::read_to_string(fixture("synthetic/expected.json")).unwrap())
            .unwrap();
    let got = rows(&["-d", SYNTHETIC]);
    let by_place: HashMap<(String, u64), &Value> = got
        .iter()
        .filter(|r| !r["Cache"].is_null())
        .map(|r| {
            (
                (
                    text(r, "SourceFile").to_owned(),
                    r["Offset"].as_u64().unwrap(),
                ),
                r,
            )
        })
        .collect();
    assert_eq!(expected.len(), 46);
    for want in &expected {
        let key = (
            text(want, "SourceFile").to_owned(),
            want["Offset"].as_u64().unwrap(),
        );
        let row = by_place
            .get(&key)
            .unwrap_or_else(|| panic!("no row for {key:?}"));
        for (field, value) in want.as_object().unwrap() {
            if field == "Problems" {
                assert_eq!(
                    row["Problems"].as_array().unwrap().len() as u64,
                    value.as_u64().unwrap(),
                    "{key:?}"
                );
            } else {
                assert_eq!(&row[field], value, "{key:?} {field}");
            }
        }
        let user = if text(want, "SourceFile").starts_with("win10/") {
            Value::from("analyst")
        } else {
            Value::Null
        };
        assert_eq!(row["User"], user, "{key:?}");
    }
    // The synthetic folders' entries are all in expected.json; the damaged folder has its own test.
    let synthetic = got
        .iter()
        .filter(|r| !r["Cache"].is_null() && !text(r, "SourceFile").starts_with("damaged/"))
        .count();
    assert_eq!(synthetic, expected.len());

    // Index slots without an entry: one whose caches were never written, and one that points to
    // an offset of thumbcache_48.db where its entry is not.
    let slots: Vec<&Value> = got
        .iter()
        .filter(|r| r["Cache"].is_null() && text(r, "SourceFile").starts_with("win10/"))
        .collect();
    assert_eq!(slots.len(), 2, "{slots:?}");
    let alone = slots
        .iter()
        .find(|r| r["CacheID"] == "00000000DEADBEEF")
        .unwrap();
    assert_eq!(alone["IndexCaches"], serde_json::json!([]));
    assert_eq!(alone["IndexFlags"], "0x0000000080000000");
    assert_eq!(alone["Problems"], serde_json::json!([]));
    assert_eq!(
        text(alone, "SourceFile"),
        format!("{WIN10}/thumbcache_idx.db")
    );
    assert_eq!(alone["User"], "analyst");
    let moved = slots
        .iter()
        .find(|r| r["CacheID"] == "6CE706B325B326C1")
        .unwrap();
    assert_eq!(moved["IndexCaches"], serde_json::json!(["48", "sr"]));
    assert_eq!(
        moved["Problems"],
        serde_json::json!(["thumbcache_48.db has no entry with this cache ID at offset 8"])
    );
    // A slot whose cache file is missing (exif) is no problem: its other entry is linked.
    assert!(!slots.iter().any(|r| r["CacheID"] == "0C06A2253E13F4A9"));
    // Only Windows Vista keeps times.
    assert!(
        got.iter()
            .filter(|r| !r["FileModified"].is_null())
            .all(|r| r["FormatVersion"] == 20)
    );
}

#[test]
fn damaged_files_are_reported_and_never_stop_the_run() {
    let damaged = |name: &str| format!("{SYNTHETIC}/damaged/{name}");

    let got = rows(&["-f", &damaged("checksums/thumbcache_32.db")]);
    let checks: Vec<(&str, &str)> = got
        .iter()
        .map(|r| (text(r, "HeaderChecksum"), text(r, "DataChecksum")))
        .collect();
    assert_eq!(
        checks,
        [
            ("valid", "valid"),
            ("invalid", "valid"),
            ("valid", "invalid")
        ]
    );
    assert!(got.iter().all(|r| r["ImageType"] == "BMP"));

    // Cut off while copying: the last entry says so; its image data is still within the file.
    let got = rows(&["-f", &damaged("truncated/thumbcache_256.db")]);
    assert_eq!(got.len(), 2);
    assert_eq!(got[0]["Problems"], serde_json::json!([]));
    assert_eq!(
        got[1]["Problems"],
        serde_json::json!([
            "the entry claims 4121 bytes; the file ends 1121 bytes after its start"
        ])
    );
    assert_eq!(got[1]["ImageType"], "JPEG");
    assert_eq!(got[1]["DataChecksum"], "valid");

    // Bytes that are not an entry: the next entry is found by searching, and marked as carved.
    let r = thumbcache(&["-f", &damaged("garbage/thumbcache_96.db"), "-t", "jsonl"]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(
        r.stderr
            .contains("no entry at offset 27814; the rest of the file was searched for entries"),
        "{}",
        r.stderr
    );
    let got: Vec<Value> = r
        .stdout
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(got.len(), 2);
    assert_eq!(got[0]["Carved"], false);
    assert_eq!(got[1]["Carved"], true);
    assert_eq!(got[1]["CacheID"], "7777777777777777");
    assert_eq!(
        (&got[1]["Width"], &got[1]["Height"]),
        (&96.into(), &54.into())
    );
    assert_eq!(got[1]["EntryIndex"], 1);

    let got = rows(&["-f", &damaged("sizes/thumbcache_16.db")]);
    assert_eq!(
        got[0]["Problems"],
        serde_json::json!(["the identifier (4000 bytes) runs past the end of the entry"])
    );
    assert_eq!(
        got[1]["Problems"],
        serde_json::json!(["the image data (4294967280 bytes) runs past the end of the entry"])
    );
    assert!(got.iter().all(|r| r["SHA256"].is_null()));
    // The walk went on after the entry with the long identifier.
    assert_eq!(got[1]["CacheID"], "9999999999999999");

    let got = rows(&["-f", &damaged("first-offset/thumbcache_48.db")]);
    assert_eq!(got.len(), 1);
    assert_eq!(got[0]["Carved"], true);
    assert_eq!(got[0]["HeaderChecksum"], "valid");

    let got = rows(&["-f", &damaged("small-entry/thumbcache_96.db")]);
    assert_eq!(got.len(), 2);
    assert_eq!(
        got[0]["Problems"],
        serde_json::json!(["the entry claims 20 bytes, less than its 56-byte header"])
    );
    assert_eq!(got[1]["ImageType"], "PNG");
    assert_eq!(got[1]["Carved"], true);

    for (name, message) in [
        ("short/thumbcache_32.db", "the file header is cut short"),
        (
            "prerelease/thumbcache_32.db",
            "format version 26 (a Windows 8 pre-release) is not supported",
        ),
        (
            "not-a-cache/thumbcache_notes.db",
            "does not start with a thumbnail cache signature",
        ),
        ("empty/thumbcache_96.db", "the file is empty"),
    ] {
        let r = thumbcache(&["-f", &damaged(name)]);
        assert_eq!(r.code, 1, "{name}: {}", r.all());
        assert!(r.all().contains(message), "{name}: {}", r.all());
    }

    // An index with fewer slots than its header counts: the slots it has are read.
    let r = thumbcache(&["-f", &damaged("index/thumbcache_32.db"), "-t", "jsonl"]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(
        r.stderr
            .contains("the header counts 6 slots; the file has room for 4"),
        "{}",
        r.stderr
    );
    assert!(
        r.stderr
            .contains("the header counts 3 used slots; the index holds 1"),
        "{}",
        r.stderr
    );
    let row: Value = serde_json::from_str(r.stdout.lines().next().unwrap()).unwrap();
    assert_eq!(row["InIndex"], true);

    // The whole folder: files that are not caches are counted, the others read.
    let r = thumbcache(&["-d", &damaged("")]);
    assert_eq!(r.code, 0, "{}", r.all());
    for needle in [
        "Cache files parsed: 7 (could not parse: 2)",
        "Other files with thumbnail cache names (not thumbnail caches): 2",
        "Cache entries: 13 (with image data: 10, carved: 3)",
        "Entries with a checksum mismatch: 2",
        "With problems: 4",
    ] {
        assert!(r.stdout.contains(needle), "{needle}: {}", r.stdout);
    }
}

#[test]
fn windows_11_lab_caches_give_each_image_and_save_it() {
    let dir = tempfile::tempdir().unwrap();
    let explorer = dir.path().join("Users/analyst").join(EXPLORER);
    gunzip_folder(&fixture("windows11"), &explorer);
    let before = hashes(dir.path());
    let images = dir.path().join("images");
    let r = thumbcache(&[
        "-d",
        dir.path().join("Users").to_str().unwrap(),
        "-x",
        images.to_str().unwrap(),
        "-t",
        "jsonl",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    let got: Vec<Value> = r
        .stdout
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(got.len(), 27);
    for row in &got {
        assert_eq!(row["User"], "analyst");
        assert_eq!(row["HeaderChecksum"], "valid");
        assert_eq!(row["DataChecksum"], "valid");
        assert_eq!(row["InIndex"], true);
        assert_eq!(row["WrittenBy"], "Windows 10 or 11");
        assert_eq!(row["Identifier"], text(row, "CacheID").to_lowercase());
        assert_eq!(row["Width"], row["StoredWidth"]);
        assert_eq!(row["Height"], row["StoredHeight"]);
        assert_eq!(
            row["IndexCaches"],
            serde_json::json!(["16", "32", "48", "96", "256", "768", "1280", "1920", "2560"])
        );
        assert!(text(row, "SourceFile").starts_with("analyst/AppData/"));
        // The saved image is the cached data.
        let image = Path::new(text(row, "ImageFile"));
        let saved = std::fs::read(image).unwrap();
        assert_eq!(hex(&Sha256::digest(&saved)), text(row, "SHA256"));
        assert_eq!(saved.len() as u64, row["DataSize"].as_u64().unwrap());
    }
    // One image made for the tests in every size: a red circle (800 × 800 PNG), orange text
    // (900 × 600 GIF) and a wide teal banner (2400 × 600 PNG with transparency).
    let find = |id: &str, cache: &str| {
        got.iter()
            .find(|r| r["CacheID"] == id && r["Cache"] == cache)
            .unwrap()
    };
    let size = |r: &Value| {
        (
            text(r, "ImageType").to_owned(),
            r["Width"].as_u64().unwrap(),
            r["Height"].as_u64().unwrap(),
        )
    };
    assert_eq!(size(find("A096407DB2E5BE98", "16")), ("BMP".into(), 16, 16));
    assert_eq!(
        size(find("A096407DB2E5BE98", "256")),
        ("JPEG".into(), 256, 256)
    );
    assert_eq!(
        size(find("A096407DB2E5BE98", "2560")),
        ("JPEG".into(), 800, 800)
    );
    assert_eq!(
        size(find("A6A1C8EA0D4E20BF", "768")),
        ("JPEG".into(), 768, 512)
    );
    assert_eq!(size(find("3CD57199718B4B03", "96")), ("BMP".into(), 96, 24));
    assert_eq!(
        size(find("3CD57199718B4B03", "2560")),
        ("PNG".into(), 2400, 600)
    );
    assert_eq!(
        find("3CD57199718B4B03", "2560")["IndexFlags"],
        "0x0000000000160258"
    );
    // Images are named like parse-file rdp-cache's tiles: a folder per cache file.
    let first = find("A096407DB2E5BE98", "1280");
    assert_eq!(
        Path::new(text(first, "ImageFile")),
        images.join("analyst/thumbcache_1280.db/thumbcache_1280.db_0001.jpg")
    );
    assert_eq!(hashes(dir.path()).len(), before.len() + 27);
    for (path, hash) in &before {
        assert_eq!(&hashes(dir.path())[path], hash);
    }

    // A second run does not overwrite the images without -C.
    let r = thumbcache(&[
        "-d",
        dir.path().join("Users").to_str().unwrap(),
        "-x",
        images.to_str().unwrap(),
    ]);
    assert_eq!(r.code, 1, "{}", r.all());
    assert!(
        r.all().contains("already exists; add -C to overwrite it"),
        "{}",
        r.all()
    );
    let r = thumbcache(&[
        "-d",
        dir.path().join("Users").to_str().unwrap(),
        "-x",
        images.to_str().unwrap(),
        "-C",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    assert!(r.stdout.contains("Images saved: "), "{}", r.stdout);
}

#[test]
fn museum_caches_link_to_the_windows_search_index_by_cache_id() {
    let dir = tempfile::tempdir().unwrap();
    let caches = dir.path().join("Explorer");
    gunzip_folder(&fixture("museum/Win11"), &caches);
    let got = rows(&["-d", caches.to_str().unwrap()]);
    assert_eq!(got.len(), 43);
    assert_eq!(got.iter().filter(|r| !r["SHA256"].is_null()).count(), 21);
    assert!(got.iter().all(|r| r["InIndex"] == true));
    assert!(
        got.iter()
            .all(|r| r["HeaderChecksum"] == "valid" && r["DataChecksum"] == "valid")
    );
    assert!(got.iter().all(|r| r["Problems"] == serde_json::json!([])));

    // Windows 8 and later keep System.ThumbnailCacheId in the ESE database as 8 little-endian
    // bytes. parse-ese windows-search reads them as a number, as parse-sqlite windows-search
    // does, so the cache ID is that number in hexadecimal.
    let edb = dir.path().join("Windows.edb");
    let mut input = GzDecoder::new(
        std::fs::File::open(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("test_files/windows_search/museum/Win11-Windows.edb.gz"),
        )
        .unwrap(),
    );
    std::io::copy(&mut input, &mut std::fs::File::create(&edb).unwrap()).unwrap();
    let items = dir.path().join("items.jsonl");
    let r = run(&[
        "parse-ese",
        "windows-search",
        "-f",
        edb.to_str().unwrap(),
        "-t",
        "jsonl",
        "-o",
        items.to_str().unwrap(),
        "-K",
        "-q",
    ]);
    assert_eq!(r.code, 0, "{}", r.all());
    let ids: HashMap<String, &Value> = got
        .iter()
        .map(|r| (text(r, "CacheID").to_owned(), r))
        .collect();
    let mut linked = BTreeMap::new();
    for line in std::fs::read_to_string(&items).unwrap().lines() {
        let item: Value = serde_json::from_str(line).unwrap();
        for property in item["Properties"].as_array().into_iter().flatten() {
            if property["Name"] != "System_ThumbnailCacheId" {
                continue;
            }
            let number = property["Value"].as_u64().expect("a number");
            if let Some(entry) = ids.get(&format!("{number:016X}")) {
                linked.insert(text(&item, "ItemPath").to_owned(), *entry);
            }
        }
    }
    assert_eq!(linked.len(), 7, "{:?}", linked.keys());
    let folder = linked[r"C:\Users\AndrewRathbun\Desktop\Targets"];
    assert_eq!(folder["CacheID"], "2C88821B84A09482");
    assert_eq!(folder["Cache"], "48");
    assert_eq!(folder["ImageType"], "BMP");
    let text_file = linked[r"C:\Users\AndrewRathbun\Desktop\New Text Document.txt"];
    assert_eq!(text_file["DataSize"], 0);
}

#[test]
fn csv_and_json_hold_the_same_values() {
    let dir = tempfile::tempdir().unwrap();
    let csv = dir.path().join("out.csv");
    let json = dir.path().join("out.json");
    for (path, kind) in [(&csv, "csv"), (&json, "json")] {
        let r = thumbcache(&["-d", SYNTHETIC, "-o", path.to_str().unwrap(), "-t", kind]);
        assert_eq!(r.code, 0, "{}", r.all());
    }
    let jsonl = rows(&["-d", SYNTHETIC]);
    let text = std::fs::read_to_string(&json).unwrap();
    let pretty: Vec<Value> = serde_json::Deserializer::from_str(&text)
        .into_iter::<Value>()
        .map(Result::unwrap)
        .collect();
    assert_eq!(pretty, jsonl);
    let (header, csv_rows) = csv_rows(&csv);
    assert_eq!(csv_rows.len(), jsonl.len());
    let names: Vec<&String> = jsonl[0].as_object().unwrap().keys().collect();
    assert_eq!(header.iter().collect::<Vec<_>>(), names);
    for (row, record) in csv_rows.iter().zip(&jsonl) {
        for (field, value) in record.as_object().unwrap() {
            let cell = match value {
                Value::Null => String::new(),
                Value::String(s) => s.clone(),
                Value::Array(items) => items
                    .iter()
                    .map(|v| v.as_str().unwrap().to_owned())
                    .collect::<Vec<_>>()
                    .join("; "),
                other => other.to_string(),
            };
            assert_eq!(row[field], cell, "{field}");
        }
    }
}

#[test]
fn a_cache_file_is_read_with_the_index_beside_it() {
    // -f on a cache file: its rows, with the index columns from thumbcache_idx.db beside it.
    let got = rows(&["-f", &format!("{SYNTHETIC}/win7/thumbcache_256.db")]);
    assert_eq!(got.len(), 3);
    assert!(got.iter().all(|r| r["SourceFile"] == "thumbcache_256.db"));
    // The last entry is a stale copy of the second: the index points to the second.
    let in_index: Vec<&Value> = got.iter().map(|r| &r["InIndex"]).collect();
    assert_eq!(
        in_index,
        [&Value::Bool(true), &Value::Bool(true), &Value::Bool(false)]
    );
    assert_eq!(got[1]["CacheID"], got[2]["CacheID"]);
    // -f on the index: one row per used slot.
    let got = rows(&["-f", &format!("{SYNTHETIC}/win7/thumbcache_idx.db")]);
    assert_eq!(got.len(), 3);
    assert!(
        got.iter()
            .all(|r| r["Cache"].is_null() && r["Problems"] == serde_json::json!([]))
    );
    assert_eq!(got[0]["SourceFile"], "thumbcache_idx.db");
    // Windows Vista's index: the source files' modification times.
    let got = rows(&["-f", &format!("{SYNTHETIC}/vista/thumbcache_idx.db")]);
    let mut times: Vec<&str> = got.iter().map(|r| text(r, "FileModified")).collect();
    times.sort_unstable();
    assert_eq!(times, ["", "2024-11-30T23:59:58Z", "2025-03-04T05:06:07Z"]);
    // Without an index, InIndex stays empty.
    let dir = tempfile::tempdir().unwrap();
    let alone = dir.path().join("thumbcache_96.db");
    std::fs::copy(fixture("synthetic/win7/thumbcache_96.db"), &alone).unwrap();
    let got = rows(&["-f", alone.to_str().unwrap()]);
    assert!(
        got.iter()
            .all(|r| r["InIndex"].is_null() && r["IndexCaches"] == serde_json::json!([]))
    );
}

#[test]
fn source_paths_are_relative_and_inputs_are_never_overwritten() {
    let dir = tempfile::tempdir().unwrap();
    copy_tree(&fixture("synthetic/vista"), &dir.path().join("vista"));
    let got = rows(&["-d", dir.path().to_str().unwrap()]);
    let root = dir.path().to_string_lossy().into_owned();
    for row in &got {
        assert!(!row.to_string().contains(&root), "{row}");
        assert!(text(row, "SourceFile").starts_with("vista/thumbcache_"));
    }

    let r = thumbcache(&["-d", "test_files/pca"]);
    assert_eq!(r.code, 1);
    assert!(
        r.all()
            .contains("No thumbnail caches (thumbcache_*.db) were found in"),
        "{}",
        r.all()
    );
    let r = thumbcache(&["-f", "test_files/does-not-exist"]);
    assert_eq!(r.code, 1);
    assert!(r.all().contains("The file does not exist"), "{}", r.all());

    // An input file is never the output, even with -C.
    let target = dir.path().join("vista/thumbcache_96.db");
    let before = std::fs::read(&target).unwrap();
    let r = thumbcache(&[
        "-d",
        dir.path().to_str().unwrap(),
        "-o",
        target.to_str().unwrap(),
        "-C",
    ]);
    assert_eq!(r.code, 1, "{}", r.all());
    assert_eq!(std::fs::read(&target).unwrap(), before);

    // Caches without entries: the message auto-parse reads as no artifact.
    let r = thumbcache(&["-f", &format!("{SYNTHETIC}/vista/thumbcache_sr.db")]);
    assert_eq!(r.code, 1);
    assert!(
        r.all().contains("No thumbnail cache entries were found in"),
        "{}",
        r.all()
    );
}

#[test]
fn extraction_and_table_cannot_replace_each_other() {
    let dir = tempfile::tempdir().unwrap();
    let image = dir
        .path()
        .join("thumbcache_96.db/thumbcache_96.db_0000.bmp");
    let input = format!("{SYNTHETIC}/vista/thumbcache_96.db");
    let args = [
        "-f",
        &input,
        "-x",
        dir.path().to_str().unwrap(),
        "-o",
        image.to_str().unwrap(),
        "-C",
    ];
    let r = thumbcache(&args);
    assert_eq!(r.code, 1, "{}", r.all());
    assert!(!image.exists());
    std::fs::create_dir_all(image.parent().unwrap()).unwrap();
    std::fs::write(&image, b"previous").unwrap();
    let r = thumbcache(&args);
    assert_eq!(r.code, 1, "{}", r.all());
    assert_eq!(std::fs::read(&image).unwrap(), b"previous");
}

#[cfg(unix)]
#[test]
fn extraction_does_not_follow_redirected_cache_folders_or_image_links() {
    use std::os::unix::fs::symlink;
    let dir = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let folder = dir.path().join("thumbcache_96.db");
    let input = format!("{SYNTHETIC}/vista/thumbcache_96.db");
    let args = ["-f", &input, "-x", dir.path().to_str().unwrap(), "-C"];
    symlink(outside.path(), &folder).unwrap();
    let r = thumbcache(&args);
    assert_eq!(r.code, 1, "{}", r.all());
    assert_eq!(std::fs::read_dir(outside.path()).unwrap().count(), 0);
    std::fs::remove_file(&folder).unwrap();
    std::fs::create_dir(&folder).unwrap();
    let target = outside.path().join("unrelated");
    let image = folder.join("thumbcache_96.db_0000.bmp");
    symlink(&target, &image).unwrap();
    let r = thumbcache(&args);
    assert_eq!(r.code, 1, "{}", r.all());
    assert!(!target.exists());
    std::fs::remove_file(&image).unwrap();
    std::fs::write(&target, b"original").unwrap();
    std::fs::hard_link(&target, &image).unwrap();
    let r = thumbcache(&args);
    assert_eq!(r.code, 0, "{}", r.all());
    assert_eq!(std::fs::read(&target).unwrap(), b"original");
    assert!(std::fs::read(&image).unwrap().starts_with(b"BM"));
}

#[test]
fn a_stale_duplicate_does_not_inherit_the_indexed_vista_modification_time() {
    let dir = tempfile::tempdir().unwrap();
    let cache = dir.path().join("thumbcache_96.db");
    let source = fixture("synthetic/vista");
    std::fs::copy(
        source.join("thumbcache_idx.db"),
        dir.path().join("thumbcache_idx.db"),
    )
    .unwrap();
    let mut bytes = std::fs::read(source.join("thumbcache_96.db")).unwrap();
    let size = u32::from_le_bytes(bytes[28..32].try_into().unwrap()) as usize;
    bytes.extend_from_within(24..24 + size);
    std::fs::write(&cache, bytes).unwrap();
    let got = rows(&["-f", cache.to_str().unwrap()]);
    let duplicate = got.last().unwrap();
    assert_eq!(got[0]["CacheID"], duplicate["CacheID"]);
    assert_eq!(got[0]["InIndex"], true);
    assert_eq!(duplicate["InIndex"], false);
    assert!(got[0]["FileModified"].is_string());
    assert!(duplicate["FileModified"].is_null());
}

#[test]
fn help_names_the_command_and_its_options() {
    let r = run(&["parse-file", "thumbcache", "-h"]);
    assert_eq!(r.code, 0, "{}", r.all());
    for needle in [
        "juntei parse-file thumbcache <INPUT> [OPTIONS]",
        "System.ThumbnailCacheId",
        "--directory <DIR>",
        "--file <FILE>",
        "--output <FILE>",
        "--output-type <TYPE>",
        "--extract <DIR>",
        "--clobber",
    ] {
        assert!(r.stdout.contains(needle), "{needle}: {}", r.stdout);
    }
    assert!(!r.stdout.contains("extract-shown-as"), "{}", r.stdout);
    let r = run(&["parse-file", "-h"]);
    assert!(r.stdout.contains("thumbcache"), "{}", r.stdout);
}

#[test]
fn auto_parse_saves_the_entries_under_file_existence_and_vista_times_in_the_timelines() {
    let dir = tempfile::tempdir().unwrap();
    let evidence = dir.path().join("evidence");
    std::fs::create_dir_all(evidence.join("HOST1/C/Windows/System32")).unwrap();
    std::fs::create_dir_all(evidence.join("HOST2/C/Windows/System32")).unwrap();
    copy_tree(
        &fixture("synthetic/vista"),
        &evidence.join("HOST1/C/Users/analyst").join(EXPLORER),
    );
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

    let (header, rows) = csv_rows(&output.join("HOST1/FileExistence/Thumbcache.csv"));
    assert_eq!(header[0], "SourceFile");
    assert_eq!(rows.len(), 7);
    assert!(
        rows.iter().all(|row| row["User"] == "analyst"
            && row["SourceFile"].starts_with("Users/analyst/AppData/"))
    );
    assert!(!output.join("HOST2/FileExistence/Thumbcache.csv").exists());

    let manifest: Value =
        serde_json::from_str(&std::fs::read_to_string(output.join("manifest.json")).unwrap())
            .unwrap();
    let tasks: Vec<&Value> = manifest["Tasks"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|task| task["Artifact"] == "thumbcache" && task["Purpose"] == "artifact")
        .collect();
    assert_eq!(tasks.len(), 2);
    for task in tasks {
        assert_eq!(task["Category"], "FileExistence");
        assert_eq!(task["Command"][1], "parse-file");
        assert_eq!(task["Command"][2], "thumbcache");
        let status = if task["Comp"] == "HOST1" {
            "succeeded"
        } else {
            "skipped"
        };
        assert_eq!(task["Status"], status, "{task}");
    }

    let combined = std::fs::read_to_string(&timeline)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .filter(|record| record["Artifact"] == "thumbcache")
        .count();
    assert_eq!(combined, 7);

    // super-timeline: an event for each entry whose index slot keeps a time (Windows Vista).
    let out = dir.path().join("super.jsonl");
    let r = run(&[
        "super-timeline",
        "--no-compression",
        "-d",
        output.to_str().unwrap(),
        "--artifact",
        "thumbcache",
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
    let timed = rows
        .iter()
        .filter(|row| !row["FileModified"].is_empty())
        .count();
    assert_eq!(timed, 5);
    assert_eq!(events.len(), timed);
    for event in &events {
        assert_eq!(event["Artifact"], "thumbcache");
        assert_eq!(event["User"], "analyst");
        assert_eq!(
            event["TimestampType"],
            "Thumbnail source file last modified (Windows Vista thumbnail index)"
        );
    }
    assert!(
        events
            .iter()
            .any(|e| text(e, "Timestamp") == "2025-03-04T05:06:07.000000000Z")
    );
}
