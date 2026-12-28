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

//! Small independent CIM 2.2 encoder. One record per logical page and a non-identity
//! page map make it possible to corrupt any link without distributing real scripts
//! or machine identifiers. The consumer contains inert text only.

use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const PAGE: usize = 8192;
const FT: u64 = 132_223_104_001_234_567; // 2020-01-01 00:00:00.1234567 UTC
const NS: &str = r"root\Lab";
const SCRIPT: &str = "Fixture only, \"sample\"\r\nテスト";
const SID: &[u8] = &[1, 1, 0, 0, 0, 0, 0, 5, 18, 0, 0, 0];
// Self-relative descriptor with a present, null DACL.
const NULL_DACL: &[u8] = &[1, 0, 4, 128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
const CLASSES: [&str; 5] = [
    "__NAMESPACE",
    "__EventFilter",
    "__EventConsumer",
    "ActiveScriptEventConsumer",
    "__FilterToConsumerBinding",
];
/// An ordinary class: its instances are neither namespaces nor subscription records.
const SETTING: &str = "Lab_Setting";

fn sha(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|n| format!("{n:02X}"))
        .collect()
}

fn wide(s: &str) -> Vec<u8> {
    s.encode_utf16().flat_map(u16::to_le_bytes).collect()
}
fn id(s: &str) -> String {
    sha(&wide(&s.to_uppercase()))
}
fn word(buf: &mut Vec<u8>, n: u32) {
    buf.extend(n.to_le_bytes());
}
fn short(buf: &mut Vec<u8>, n: usize) {
    buf.extend((n as u16).to_le_bytes());
}
fn put(buf: &mut [u8], at: usize, n: u32) {
    buf[at..at + 4].copy_from_slice(&n.to_le_bytes());
}

fn string(data: &mut Vec<u8>, s: &str) -> u32 {
    let start = data.len() as u32;
    if s.is_ascii() {
        data.push(0);
        data.extend(s.as_bytes());
        data.push(0);
    } else {
        data.push(1);
        data.extend(wide(s));
        data.extend([0, 0]);
    }
    start
}

// The base consumer supplies Name, so its subclass has its first property in slot 1.
fn definition(class: &str, parent: &str, inherited: usize, names: &[&str]) -> Vec<u8> {
    let mut data = Vec::new();
    let name = string(&mut data, class);
    let mut result = Vec::new();
    word(&mut result, parent.encode_utf16().count() as u32);
    result.extend(wide(parent));
    result.extend(FT.to_le_bytes());
    let length = result.len();
    word(&mut result, 0);
    result.push(0);
    word(&mut result, name);
    let slots = inherited + names.len();
    let defaults = slots.div_ceil(4) + slots * 4;
    word(&mut result, defaults as u32);
    for n in [4, 4, names.len() as u32] {
        word(&mut result, n);
    }
    for (position, &field) in names.iter().enumerate() {
        let slot = inherited + position;
        word(&mut result, string(&mut data, field));
        word(&mut result, data.len() as u32);
        let ty = match field {
            "CreatorSID" | "SECURITY_DESCRIPTOR" => 0x2011,
            "Filter" | "Consumer" => 102,
            _ => 8,
        };
        word(&mut data, ty);
        short(&mut data, slot);
        word(&mut data, (slot * 4) as u32);
        word(&mut data, 0);
        word(&mut data, 4);
    }
    result.extend(vec![0xff; defaults]);
    word(&mut result, data.len() as u32);
    result.extend(data);
    let size = result.len() - length;
    put(&mut result, length, size as u32);
    result.extend([0; 12]);
    result
}

fn instance(class: &str, values: &[&str], timed: bool) -> Vec<u8> {
    let mut data = Vec::new();
    let name = string(&mut data, class);
    let mut buf = wide(&id(class));
    for n in [FT, FT + 10_000_000] {
        buf.extend(if timed { n } else { 0 }.to_le_bytes());
    }
    word(&mut buf, 0);
    word(&mut buf, name);
    buf.push(0);
    buf.extend(vec![0; values.len().div_ceil(4)]);
    for &value in values {
        if matches!(value, "(sid)" | "(descriptor)") {
            let bytes = if value == "(sid)" { SID } else { NULL_DACL };
            word(&mut buf, data.len() as u32);
            word(&mut data, bytes.len() as u32);
            data.extend(bytes);
        } else {
            word(&mut buf, string(&mut data, value));
        }
    }
    word(&mut buf, 4);
    buf.push(1);
    word(&mut buf, 0x8000_0000 | data.len() as u32);
    buf.extend(data);
    let size = buf.len() - 144;
    put(&mut buf, 144, size as u32);
    buf
}

fn mapping(pages: &[u32], root: u32, generation: u32) -> Vec<u8> {
    let mut buf = Vec::new();
    for n in [
        0xabcd,
        generation,
        3,
        2,
        pages.len() as u32,
        pages.len() as u32,
    ] {
        word(&mut buf, n);
    }
    for (p, physical) in pages.iter().enumerate() {
        for n in [*physical, 0, 0, if p == 0 { root } else { 0 }, 3, 2] {
            word(&mut buf, n);
        }
    }
    word(&mut buf, 0);
    word(&mut buf, 0xdcba);
    buf
}

fn node(keys: &[String]) -> Vec<u8> {
    let mut buf = Vec::new();
    for n in [0xaccc, 1, 0, 0, keys.len() as u32] {
        word(&mut buf, n);
    }
    buf.extend(vec![0; 4 * keys.len()]);
    buf.extend(vec![0xff; 4 * (keys.len() + 1)]);
    let mut parts = Vec::new();
    let mut offsets = Vec::new();
    let mut strings = Vec::new();
    for key in keys {
        short(&mut buf, parts.len() / 2);
        short(&mut parts, key.split('/').count());
        for piece in key.split('/') {
            short(&mut parts, offsets.len() / 2);
            short(&mut offsets, strings.len());
            strings.extend(piece.as_bytes());
            strings.push(0);
        }
    }
    short(&mut buf, parts.len() / 2);
    buf.extend(parts);
    short(&mut buf, offsets.len() / 2);
    buf.extend(offsets);
    short(&mut buf, strings.len());
    buf.extend(strings);
    assert!(buf.len() < PAGE);
    buf.resize(PAGE, 0);
    buf
}

fn fixture(path: &Path, consumer: &str) {
    repository(path, consumer, "Lab", false, &[])
}

/// `settings`: name and value of each ordinary instance to add after the standard objects.
fn repository(
    path: &Path,
    consumer: &str,
    child: &str,
    duplicate_filter: bool,
    settings: &[[&str; 2]],
) {
    fs::create_dir_all(path).unwrap();
    let [namespace, filter, base, script, binding] = CLASSES;
    let mut objects = vec![
        (
            "__SystemClass",
            namespace,
            definition(namespace, "", 0, &["Name"]),
        ),
        (
            "__SystemClass",
            filter,
            definition(
                filter,
                "",
                0,
                &[
                    "Name",
                    "QueryLanguage",
                    "Query",
                    "EventNamespace",
                    "CreatorSID",
                ],
            ),
        ),
        ("__SystemClass", base, definition(base, "", 0, &["Name"])),
        (
            NS,
            script,
            definition(
                script,
                base,
                1,
                &["ScriptText", "ScriptingEngine", "Username", "ModifiedTime"],
            ),
        ),
        (
            "__SystemClass",
            binding,
            definition(binding, "", 0, &["Filter", "Consumer"]),
        ),
        ("root", namespace, instance(namespace, &[child], false)),
        (
            NS,
            filter,
            instance(
                filter,
                &[
                    "Heartbeat",
                    "WQL",
                    "SELECT * FROM Example",
                    r"root\Other",
                    "(sid)",
                ],
                true,
            ),
        ),
        (
            NS,
            script,
            instance(
                script,
                &[
                    "Viewer",
                    SCRIPT,
                    "Demo",
                    "as stored",
                    "2020-02-04T03:02:01Z",
                ],
                true,
            ),
        ),
        (
            NS,
            binding,
            instance(
                binding,
                &[r#"__EventFilter.Name="Heartbeat""#, consumer],
                true,
            ),
        ),
    ];
    if duplicate_filter {
        objects.push(objects[6].clone());
    }
    let mut classes: Vec<_> = (0..CLASSES.len()).collect();
    if !settings.is_empty() {
        classes.push(objects.len());
        objects.push((NS, SETTING, definition(SETTING, "", 0, &["Name", "Value"])));
        for pair in settings {
            objects.push((NS, SETTING, instance(SETTING, pair, true)));
        }
    }
    write_repository(path, objects, &classes);
}

fn write_repository(path: &Path, objects: Vec<(&str, &str, Vec<u8>)>, classes: &[usize]) {
    let mut keys = Vec::new();
    let mut pages = Vec::new();
    for (i, (ns, class, raw)) in objects.into_iter().enumerate() {
        let mut page = vec![0; PAGE];
        let logical = pages.len();
        let record = 100 + i;
        // The consumer starts at the end of a page and spans two *logical*
        // pages, reversed in the physical file.
        let offset = if i == 7 { PAGE - 50 } else { 64 };
        put(&mut page, 0, record as u32);
        put(&mut page, 4, offset as u32);
        put(&mut page, 8, raw.len() as u32);
        let n = raw.len().min(PAGE - offset);
        page[offset..offset + n].copy_from_slice(&raw[..n]);
        pages.push(page);
        if n < raw.len() {
            let mut continuation = vec![0; PAGE];
            continuation[..raw.len() - n].copy_from_slice(&raw[n..]);
            pages.push(continuation);
        }
        let suffix = if classes.contains(&i) {
            format!("CD_{}", id(class))
        } else {
            format!("CI_{}/IL_{}", id(class), id(&i.to_string()))
        };
        keys.push(format!(
            "NS_{}/{suffix}.{logical}.{record}.{}",
            id(ns),
            raw.len()
        ));
    }
    keys.sort();
    let map: Vec<_> = (0..pages.len() as u32).rev().collect();
    fs::write(
        path.join("ObJeCtS.DaTa"),
        pages.into_iter().rev().flatten().collect::<Vec<_>>(),
    )
    .unwrap();
    fs::write(path.join("index.btr"), node(&keys)).unwrap();
    for (file, generation) in [("MAPPING1.MAP", 12), ("Mapping3.map", 9)] {
        let mut bytes = mapping(&map, 0, generation);
        bytes.extend(mapping(&[u32::MAX, 0], 1, generation));
        fs::write(path.join(file), bytes).unwrap();
    }
}

const CONSUMER: &str = r#"ActiveScriptEventConsumer.Name="Viewer""#;
fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_juntei"))
        .args(args)
        .args(["-K", "-q"])
        .output()
        .unwrap()
}
fn good(output: Output) -> String {
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

fn parse(path: &Path, format: &str) -> Output {
    run(&[
        "parse-file",
        "wmi-repository",
        if path.is_file() { "-f" } else { "-d" },
        path.to_str().unwrap(),
        "-t",
        format,
        "--computer",
        "LAB",
    ])
}
fn rows(data: &str) -> Vec<Value> {
    serde_json::Deserializer::from_str(data)
        .into_iter::<Value>()
        .collect::<Result<_, _>>()
        .unwrap()
}
fn files(dir: &Path) -> BTreeMap<PathBuf, String> {
    walkdir::WalkDir::new(dir)
        .into_iter()
        .map(Result::unwrap)
        .filter(|e| e.file_type().is_file())
        .map(|e| (e.path().to_owned(), sha(&fs::read(e.path()).unwrap())))
        .collect()
}
fn kind<'a>(data: &'a [Value], name: &str) -> &'a Value {
    data.iter().find(|r| r["RecordType"] == name).unwrap()
}

#[test]
fn resolves_inherited_keys_preserves_exact_values_and_agrees_across_formats() {
    let t = tempfile::tempdir().unwrap();
    let folder = t.path().join("wbem/Repository");
    fixture(&folder, CONSUMER);
    let before = files(t.path());
    let lines = good(parse(t.path(), "jsonl"));
    assert!(!lines.contains(&*t.path().to_string_lossy()));
    let data = rows(&lines);
    assert_eq!(data.len(), 9);
    assert_eq!(data, rows(&good(parse(t.path(), "json"))));
    assert!(data.iter().all(|r| r["State"] == "Indexed"
        && r["Comp"] == "LAB"
        && r["CompSource"] == "CommandLine"
        && r["MappingGeneration"] == 12
        && r["IndexPage"] == 1
        && r["SourceFile"] == "wbem/Repository/ObJeCtS.DaTa"
        && r["MappingFile"] == "MAPPING1.MAP"));
    let ns = kind(&data, "Namespace");
    assert_eq!(ns["ChildNamespace"], NS);
    assert!(ns["InstanceTime1UTC"].is_null());
    let filter = kind(&data, "Filter");
    assert_eq!(filter["Namespace"], NS);
    assert_eq!(filter["EventNamespace"], r"root\Other");
    assert_eq!(filter["QueryLanguage"], "WQL");
    assert_eq!(filter["Query"], "SELECT * FROM Example");
    assert_eq!(filter["CreatorSID"], "S-1-5-18");
    assert_eq!(filter["UserSource"], "CreatorSID");
    assert_eq!(filter["InstanceTime1UTC"], "2020-01-01T00:00:00.123456700Z");
    assert_eq!(filter["InstanceTime2UTC"], "2020-01-01T00:00:01.123456700Z");
    assert_eq!(filter["RecordID"], "6.106");
    let consumer = kind(&data, "Consumer");
    assert_eq!(consumer["SuperClass"], "__EventConsumer");
    assert_eq!(consumer["Name"], "Viewer");
    assert_eq!(consumer["ScriptText"], SCRIPT);
    assert_eq!(consumer["Offset"], PAGE * 3 - 50);
    assert_eq!(consumer["Properties"]["Username"], "as stored");
    assert!(consumer["User"].is_null());
    let binding = kind(&data, "Binding");
    assert_eq!(binding["ConsumerRecordID"], consumer["RecordID"]);
    assert_eq!(binding["FilterRecordID"], filter["RecordID"]);
    assert_eq!(binding["FilterStatus"], "Resolved");
    assert_eq!(binding["ConsumerStatus"], "Resolved");
    let csv = good(parse(t.path(), "csv"));
    let mut reader = csv::Reader::from_reader(csv.as_bytes());
    let header = reader.headers().unwrap().clone();
    let records = reader.records().map(Result::unwrap).collect::<Vec<_>>();
    assert_eq!(data.len(), records.len());
    for (record, expected) in records.iter().zip(data) {
        assert_eq!(header.len(), expected.as_object().unwrap().len());
        for (name, value) in header.iter().zip(record) {
            let v = expected.get(name).unwrap();
            match v {
                Value::Null => assert_eq!(value, ""),
                Value::String(s) => assert_eq!(s, value),
                _ => assert_eq!(v, &serde_json::from_str::<Value>(value).unwrap()),
            }
        }
    }
    let single = rows(&good(parse(&folder.join("ObJeCtS.DaTa"), "jsonl")));
    assert_eq!(single[0]["SourceFile"], "ObJeCtS.DaTa");
    assert_eq!(files(t.path()), before);
}

#[test]
fn ordinary_instances_are_decoded_in_index_order_when_their_rows_are_written() {
    let t = tempfile::tempdir().unwrap();
    let settings = [["Retention", "30 days"], ["Owner", "Fixture team"]];
    repository(t.path(), CONSUMER, "Lab", false, &settings);
    let data = rows(&good(parse(t.path(), "jsonl")));
    assert_eq!(data.len(), 12);
    assert_eq!(data, rows(&good(parse(t.path(), "json"))));
    let ordinary: Vec<_> = data
        .iter()
        .filter(|r| r["RecordType"] == "Instance")
        .collect();
    assert_eq!(ordinary.len(), 2);
    for (row, [name, value]) in ordinary.iter().zip(settings) {
        assert_eq!(row["Class"], SETTING);
        assert_eq!(row["Namespace"], NS);
        assert_eq!(row["State"], "Indexed");
        assert_eq!(row["Name"], name);
        assert_eq!(row["Properties"]["Value"], value);
        assert!(row["Offset"].is_u64());
    }
    // Classes first, then every instance in object page order, as before deferral.
    let pages: Vec<_> = data
        .iter()
        .skip_while(|r| r["RecordType"] == "Class")
        .map(|r| r["LogicalPage"].as_u64().unwrap())
        .collect();
    assert_eq!(pages.len(), 6);
    assert!(pages.is_sorted());
    assert_eq!(kind(&data, "Binding")["ConsumerStatus"], "Resolved");

    // A damaged ordinary instance keeps its locator, class and reason.
    let offset = ordinary[1]["Offset"].as_u64().unwrap() as usize;
    let record = ordinary[1]["RecordID"].clone();
    let f = t.path().join("ObJeCtS.DaTa");
    let mut bytes = fs::read(&f).unwrap();
    put(&mut bytes, offset + 144, 1);
    fs::write(&f, bytes).unwrap();
    let data = rows(&good(parse(t.path(), "jsonl")));
    let damaged = data.iter().find(|r| r["RecordID"] == record).unwrap();
    assert_eq!(damaged["RecordType"], "Problem");
    assert_eq!(damaged["State"], "Undecoded");
    assert_eq!(damaged["Class"], SETTING);
    assert_eq!(damaged["Offset"], offset);
    assert!(
        damaged["Problems"]
            .as_str()
            .unwrap()
            .contains("inconsistent instance length")
    );
    assert_eq!(kind(&data, "Instance")["Name"], "Retention");
}

#[test]
fn isolated_repositories_keep_broken_references_and_unsupported_inputs_visible() {
    let t = tempfile::tempdir().unwrap();
    let other = t.path().join("other");
    fixture(&t.path().join("complete"), CONSUMER);
    let reference = r#"ActiveScriptEventConsumer.Name="Absent""#;
    fixture(&other, reference);
    for folder in ["missing", "legacy"] {
        fs::create_dir(t.path().join(folder)).unwrap();
        fs::write(
            t.path().join(folder).join("OBJECTS.DATA"),
            b"ActiveScriptEventConsumer",
        )
        .unwrap();
    }
    fs::write(t.path().join("legacy/INDEX.BTR"), [0; 32]).unwrap();
    fs::write(
        t.path().join("legacy/MAPPING1.MAP"),
        [0xcd, 0xab, 0, 0, 1, 0, 0, 0],
    )
    .unwrap();
    let before = files(t.path());
    let result = parse(t.path(), "jsonl");
    let errors = String::from_utf8_lossy(&result.stderr);
    assert!(
        errors.contains("missing INDEX.BTR") && errors.contains("unsupported mapping"),
        "{errors}"
    );
    let data = rows(&good(result));
    assert_eq!(
        data.iter()
            .filter(|x| x["RecordType"] == "Consumer")
            .count(),
        2
    );
    let binding = data.iter().find(|r| r["Consumer"] == reference).unwrap();
    assert!(binding["ConsumerRecordID"].is_null());
    assert_eq!(binding["ConsumerStatus"], "Unresolved");
    assert_eq!(binding["FilterStatus"], "Resolved");
    assert!(data.iter().filter(|r| r["RecordType"] == "Problem").count() >= 2);
    assert!(!parse(&t.path().join("missing"), "jsonl").status.success());
    assert_eq!(files(t.path()), before);
}

/// Duplicate the complete pair at the same generation, as in real repositories.
fn tie_mappings(root: &Path) {
    fs::copy(root.join("MAPPING1.MAP"), root.join("Mapping3.map")).unwrap();
}

fn remap_object(root: &Path, page: usize, physical: u32) {
    let path = root.join("MAPPING1.MAP");
    let mut map = fs::read(&path).unwrap();
    put(&mut map, 24 + 24 * page, physical);
    fs::write(path, map).unwrap();
}

#[test]
fn a_tied_mapping_must_also_reach_the_objects() {
    let t = tempfile::tempdir().unwrap();
    let root = t.path();
    fixture(root, CONSUMER);
    tie_mappings(root);
    // Identical copies don't turn a clean inventory into a warning.
    let clean = rows(&good(parse(root, "jsonl")));
    assert_eq!(clean.len(), 9);
    assert_eq!(kind(&clean, "Binding")["State"], "Indexed");

    // The first mapping's index still works. Its binding is now on a page beyond EOF, or
    // inside the file on the wrong object's page. Also try a missing or misdirected continuation.
    for (page, physical) in [(9, 16), (9, 2), (8, u32::MAX), (8, 0)] {
        fs::copy(root.join("Mapping3.map"), root.join("MAPPING1.MAP")).unwrap();
        remap_object(root, page, physical);
        let before = files(root);
        let data = rows(&good(parse(root, "jsonl")));
        let binding = kind(&data, "Binding");
        assert_eq!(binding["FilterStatus"], "Resolved");
        assert_eq!(binding["ConsumerStatus"], "Resolved");
        assert_eq!(kind(&data, "Consumer")["ScriptText"], SCRIPT);
        assert_eq!(binding["State"], "IndexWithWarnings");
        assert!(data.iter().all(|r| r["MappingFile"] == "Mapping3.map"));
        assert!(data.iter().any(|r| {
            r["Problems"]
                .as_str()
                .is_some_and(|s| s.contains("MAPPING1.MAP"))
        }));
        assert_eq!(files(root), before);
    }
}

#[test]
fn tied_indexes_can_be_valid_but_omit_subscriptions() {
    let t = tempfile::tempdir().unwrap();
    let root = t.path();
    fixture(root, CONSUMER);
    tie_mappings(root);
    // Give the first map a well-formed root containing all but the binding.
    let mut keys: Vec<_> = rows(&good(parse(root, "jsonl")))
        .into_iter()
        .filter(|r| r["RecordType"] != "Binding")
        .map(|r| r["IndexKey"].as_str().unwrap().to_owned())
        .collect();
    keys.sort();
    let index = root.join("index.btr");
    let mut pages = fs::read(&index).unwrap();
    pages.extend(node(&keys));
    fs::write(index, pages).unwrap();
    let mut map = mapping(&(0..10).rev().collect::<Vec<_>>(), 0, 12);
    map.extend(mapping(&[u32::MAX, 1], 1, 12));
    fs::write(root.join("MAPPING1.MAP"), map).unwrap();
    let data = rows(&good(parse(root, "jsonl")));
    assert_eq!(kind(&data, "Binding")["MappingFile"], "Mapping3.map");
}

#[test]
fn tied_maps_check_deferred_instances_and_never_splice_partial_copies() {
    let t = tempfile::tempdir().unwrap();
    let root = t.path();
    repository(root, CONSUMER, "Lab", false, &[["Owner", "example"]]);
    tie_mappings(root);
    remap_object(root, 11, u32::MAX);
    let recovered = rows(&good(parse(root, "jsonl")));
    let ordinary = kind(&recovered, "Instance");
    assert_eq!(ordinary["Properties"]["Value"], "example");
    assert_eq!(ordinary["MappingFile"], "Mapping3.map");

    // Leave one bad instance in the second copy, two in the first. Do not
    // import the first copy's ordinary instance into the second inventory.
    let original = fs::read(root.join("Mapping3.map")).unwrap();
    tie_mappings(root);
    fs::write(root.join("MAPPING1.MAP"), original).unwrap();
    remap_object(root, 6, u32::MAX);
    remap_object(root, 9, u32::MAX);
    let partial = rows(&good(parse(root, "jsonl")));
    assert!(partial.iter().all(|r| r["MappingFile"] == "Mapping3.map"));
    assert_eq!(kind(&partial, "Binding")["FilterStatus"], "Resolved");
    assert!(!partial.iter().any(|r| r["RecordType"] == "Instance"));
    assert!(
        partial
            .iter()
            .any(|r| r["RecordType"] == "Problem" && r["LogicalPage"] == 11)
    );
}

#[test]
fn auto_parse_distinguishes_a_recovered_tie_from_an_older_snapshot() {
    let t = tempfile::tempdir().unwrap();
    let evidence = t.path().join("evidence");
    let repo = evidence.join("HOST1/C/Windows/System32/wbem/Repository");
    for (name, expected, rc) in [
        ("tie", "succeeded", 0),
        ("sid", "succeeded", 0),
        ("both-damaged", "partial", 1),
        ("older", "partial", 1),
        ("failed", "failed", 1),
    ] {
        fixture(&repo, CONSUMER);
        if matches!(name, "sid" | "both-damaged") {
            disagree_on_page(&repo, 6, SID, 0);
            if name == "both-damaged" {
                tie_mappings(&repo);
            }
        } else if name == "tie" {
            tie_mappings(&repo);
            remap_object(&repo, 9, 2);
        } else {
            for logical in 0..10 {
                remap_object(&repo, logical, u32::MAX);
            }
            if name == "failed" {
                tie_mappings(&repo);
            }
        }
        let parsed = t.path().join(name);
        let result = run(&[
            "auto-parse",
            "-d",
            evidence.to_str().unwrap(),
            "-o",
            parsed.to_str().unwrap(),
            "-t",
            "jsonl",
            "-T",
            "2",
        ]);
        assert_eq!(result.status.code(), Some(rc), "{name}");
        let manifest: Value =
            serde_json::from_slice(&fs::read(parsed.join("manifest.json")).unwrap()).unwrap();
        let task = manifest["Tasks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["Artifact"] == "wmi-repository")
            .unwrap();
        assert_eq!(task["Status"], expected);
        if expected == "failed" {
            assert!(task["Output"].is_null());
            continue;
        }
        let items = rows(
            &fs::read_to_string(parsed.join("HOST1/Persistence/WMIRepository.jsonl")).unwrap(),
        );
        let binding = kind(&items, "Binding");
        if name == "both-damaged" {
            assert_eq!(kind(&items, "Filter")["State"], "Partial");
        } else {
            assert_eq!(binding["State"], "IndexWithWarnings");
            assert_eq!(kind(&items, "Filter")["CreatorSID"], "S-1-5-18");
        }
        assert_eq!(binding["ConsumerStatus"], "Resolved");
        assert_eq!(binding["Artifact"], "wmi-repository");
    }
}

#[test]
fn older_mapping_is_used_only_when_the_newer_one_has_no_readable_objects() {
    let t = tempfile::tempdir().unwrap();
    let root = t.path();
    fixture(root, CONSUMER);
    remap_object(root, 9, u32::MAX);
    let partial = rows(&good(parse(root, "jsonl")));
    assert!(partial.iter().all(|r| r["MappingGeneration"] == 12));
    assert!(!partial.iter().any(|r| r["RecordType"] == "Binding"));
    for logical in 0..9 {
        remap_object(root, logical, u32::MAX);
    }
    let restored = rows(&good(parse(root, "jsonl")));
    assert!(restored.iter().all(|r| r["MappingGeneration"] == 9));
    assert_eq!(kind(&restored, "Binding")["ConsumerStatus"], "Resolved");
    assert!(restored.iter().any(|r| {
        r["Problems"]
            .as_str()
            .is_some_and(|s| s.contains("MAPPING1.MAP"))
    }));
}

#[test]
fn an_unreadable_mapping_may_be_the_newest_so_the_inventory_is_partial() {
    let t = tempfile::tempdir().unwrap();
    let repo = t.path().join("repo");
    let report = |name: &str| {
        let out = t.path().join(format!("{name}.jsonl"));
        let result = run(&[
            "parse-file",
            "wmi-repository",
            "-d",
            repo.to_str().unwrap(),
            "-o",
            out.to_str().unwrap(),
            "-t",
            "jsonl",
            "--report-partial",
        ]);
        (
            result.status.code(),
            rows(&fs::read_to_string(out).unwrap()),
        )
    };
    fixture(&repo, CONSUMER);
    assert_eq!(report("intact").0, Some(0));
    let newest = repo.join("MAPPING1.MAP");
    let intact = fs::read(&newest).unwrap();
    let mut signature = intact.clone();
    put(&mut signature, 0, 0);
    // Generation 12 is lost to an empty copy, a cut-off copy and a damaged signature.
    for (name, damaged) in [
        ("empty", Vec::new()),
        ("truncated", intact[..100].to_vec()),
        ("signature", signature),
    ] {
        fs::write(&newest, damaged).unwrap();
        let (code, data) = report(name);
        assert_eq!(code, Some(3), "{name}");
        let binding = kind(&data, "Binding");
        assert_eq!(binding["MappingFile"], "Mapping3.map");
        assert_eq!(binding["MappingGeneration"], 9);
        assert_eq!(binding["ConsumerStatus"], "Resolved");
        assert!(data.iter().any(|r| {
            r["Problems"]
                .as_str()
                .is_some_and(|s| s.starts_with("MAPPING1.MAP: invalid or unsupported mapping"))
        }));
    }
}

#[test]
fn auto_parse_marks_unrecovered_damage_partial_but_keeps_outputs() {
    let t = tempfile::tempdir().unwrap();
    let evidence = t.path().join("evidence");
    let repo = evidence.join("HOST1/C/Windows/System32/wbem/Repository");
    fixture(&repo, CONSUMER);
    remap_object(&repo, 9, 2);
    let before = files(&evidence);
    let parsed = t.path().join("parsed");
    let combined = t.path().join("all.jsonl");
    let run_result = run(&[
        "auto-parse",
        "-d",
        evidence.to_str().unwrap(),
        "-o",
        parsed.to_str().unwrap(),
        "-j",
        combined.to_str().unwrap(),
        "--timezone",
        "+09:00",
        "-T",
        "2",
    ]);
    let message = String::from_utf8_lossy(&run_result.stdout);
    assert_eq!(run_result.status.code(), Some(1), "{message}");
    assert!(
        message.contains("Partial: ") && message.contains("WMIRepository-logs.txt"),
        "{message}"
    );
    let manifest: Value =
        serde_json::from_slice(&fs::read(parsed.join("manifest.json")).unwrap()).unwrap();
    let tasks: Vec<_> = manifest["Tasks"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|t| t["Artifact"] == "wmi-repository")
        .collect();
    assert_eq!(tasks.len(), 2);
    for task in tasks {
        assert_eq!(task["Status"], "partial");
        assert!(task["Output"].is_string());
        assert!(
            task["Error"]
                .as_str()
                .is_some_and(|e| e.contains("incomplete"))
        );
    }
    let mut csv = csv::Reader::from_path(parsed.join("manifest.csv")).unwrap();
    let records: Vec<BTreeMap<String, String>> = csv.deserialize().map(Result::unwrap).collect();
    assert_eq!(
        records
            .iter()
            .filter(|r| r["Artifact"] == "wmi-repository" && r["Status"] == "partial")
            .count(),
        2
    );
    let items: Vec<_> = rows(&fs::read_to_string(&combined).unwrap())
        .into_iter()
        .filter(|r| r["Artifact"] == "wmi-repository")
        .collect();
    assert_eq!(items.len(), 9);
    assert_eq!(kind(&items, "Consumer")["Comp"], "HOST1");
    assert!(
        kind(&items, "Consumer")["InstanceTime1UTC"]
            .as_str()
            .unwrap()
            .contains("T09:00:00.")
    );
    assert_eq!(kind(&items, "Problem")["RecordID"], "9.108");
    let timeline = t.path().join("events.jsonl");
    let summary = good(run(&[
        "super-timeline",
        "-d",
        parsed.to_str().unwrap(),
        "--artifact",
        "wmi-repository",
        "-o",
        timeline.to_str().unwrap(),
        "-t",
        "jsonl",
        "--no-compression",
    ]));
    assert!(summary.contains("Untimed records: 9"), "{summary}");
    assert_eq!(files(&evidence), before);
}

#[test]
fn corrupt_map_falls_back_as_a_pair_and_an_invalid_record_keeps_its_locator() {
    let t = tempfile::tempdir().unwrap();
    fixture(t.path(), CONSUMER);
    let f = t.path().join("MAPPING1.MAP");
    let mut map = fs::read(&f).unwrap();
    put(&mut map, 20, u32::MAX);
    fs::write(f, map).unwrap();
    let f = t.path().join("ObJeCtS.DaTa");
    let mut bytes = fs::read(&f).unwrap();
    // Logical 6 maps to physical 3. The first property offset is inside this filter.
    put(&mut bytes, PAGE * 3 + 64 + 153 + 2, u32::MAX);
    fs::write(f, bytes).unwrap();
    let before = files(t.path());
    let data = rows(&good(parse(t.path(), "jsonl")));
    let filter = kind(&data, "Filter");
    assert_eq!(filter["RecordID"], "6.106");
    assert_eq!(filter["State"], "Partial");
    assert_eq!(filter["MappingGeneration"], 9);
    assert_eq!(filter["Query"], "SELECT * FROM Example");
    assert!(filter["Problems"].as_str().unwrap().contains("Name:"));
    assert_eq!(kind(&data, "Consumer")["State"], "IndexWithWarnings");
    assert_eq!(kind(&data, "Binding")["FilterStatus"], "Unresolved");
    assert_eq!(kind(&data, "Binding")["ConsumerStatus"], "Resolved");
    assert_eq!(files(t.path()), before);
}

#[test]
fn refuses_to_overwrite_evidence_even_through_hard_links() {
    let t = tempfile::tempdir().unwrap();
    fixture(t.path(), CONSUMER);
    for input in ["ObJeCtS.DaTa", "index.btr", "Mapping3.map", "MAPPING1.MAP"] {
        let path = t.path().join(input);
        let alias = path.with_extension(format!("{input}.csv"));
        fs::hard_link(path, &alias).unwrap();
        let before = files(t.path());
        let r = run(&[
            "parse-file",
            "wmi-repository",
            "-d",
            t.path().to_str().unwrap(),
            "-o",
            alias.to_str().unwrap(),
            "-C",
        ]);
        assert!(!r.status.success());
        assert_eq!(files(t.path()), before);
    }
}

#[test]
fn auto_parse_manifest_combined_export_and_untimed_header_times() {
    let t = tempfile::tempdir().unwrap();
    let evidence = t.path().join("evidence");
    let repo = evidence.join("HOST1/C/Windows/System32/wbem/Repository");
    fixture(&repo, CONSUMER);
    let before = files(&evidence);
    let parsed = t.path().join("parsed");
    let combined = t.path().join("all.jsonl");
    good(run(&[
        "auto-parse",
        "-d",
        evidence.to_str().unwrap(),
        "-o",
        parsed.to_str().unwrap(),
        "-j",
        combined.to_str().unwrap(),
        "--timezone",
        "+09:00",
        "-T",
        "2",
    ]));
    let output = parsed.join("HOST1/Persistence");
    assert!(output.join("WMIRepository.csv").is_file());
    assert!(output.join("WMIRepository-logs.txt").is_file());
    let manifest: Value =
        serde_json::from_slice(&fs::read(parsed.join("manifest.json")).unwrap()).unwrap();
    let task = manifest["Tasks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["Artifact"] == "wmi-repository" && v["Purpose"] == "artifact")
        .unwrap();
    assert_eq!(task["Category"], "Persistence");
    assert_eq!(task["Status"], "succeeded");
    let items = rows(&fs::read_to_string(combined).unwrap())
        .into_iter()
        .filter(|v| v["Artifact"] == "wmi-repository")
        .collect::<Vec<_>>();
    assert_eq!(items.len(), 9);
    let c = kind(&items, "Consumer");
    assert_eq!(c["Comp"], "HOST1");
    assert_eq!(c["CompSource"], "directory name");
    assert_eq!(
        c["SourceFile"],
        "Windows/System32/wbem/Repository/ObJeCtS.DaTa"
    );
    assert_eq!(c["Properties"]["Username"], "as stored");
    assert_eq!(c["Properties"]["ModifiedTime"], "2020-02-04T03:02:01Z");
    assert!(
        c["InstanceTime1UTC"]
            .as_str()
            .unwrap()
            .contains("T09:00:00.")
    );
    let super_out = t.path().join("super.jsonl");
    let msg = good(run(&[
        "super-timeline",
        "--no-compression",
        "-d",
        parsed.to_str().unwrap(),
        "--artifact",
        "wmi-repository",
        "-o",
        super_out.to_str().unwrap(),
        "-t",
        "jsonl",
        "-C",
    ]));
    // Header times are not creation times: every row stays in the parsed input only.
    assert!(
        msg.contains("Timeline events: 0") && msg.contains("Untimed records: 9"),
        "{msg}"
    );
    assert!(rows(&fs::read_to_string(super_out).unwrap_or_default()).is_empty());
    assert_eq!(files(&evidence), before);
}

#[test]
fn wrong_map_generations_and_truncated_records_do_not_mix_sources() {
    let t = tempfile::tempdir().unwrap();
    let d = t.path();
    fixture(d, CONSUMER);
    let f = d.join("MAPPING1.MAP");
    let mut map = fs::read(&f).unwrap();
    let index_map = 24 + 10 * 24 + 8;
    put(&mut map, index_map + 4, 13);
    fs::write(f, map).unwrap();
    let f = d.join("ObJeCtS.DaTa");
    let mut bytes = fs::read(&f).unwrap();
    // A mismatching class hash instead of the consumer's first character.
    bytes[PAGE * 3 - 50] = b'?';
    fs::write(&f, bytes).unwrap();
    let data = rows(&good(parse(d, "jsonl")));
    let problem = data.iter().find(|r| r["RecordID"] == "7.107").unwrap();
    assert_eq!(problem["State"], "Undecoded");
    assert_eq!(problem["Offset"], PAGE * 3 - 50);
    assert!(problem["Problems"].as_str().unwrap().contains("class hash"));
    let binding = kind(&data, "Binding");
    assert_eq!(binding["ConsumerStatus"], "Unresolved");
    assert_eq!(binding["Consumer"], CONSUMER);
    assert_eq!(binding["FilterStatus"], "Resolved");
    assert_eq!(binding["MappingFile"], "Mapping3.map");
    assert!(data.iter().any(|r| {
        r["Problems"]
            .as_str()
            .is_some_and(|s| s.contains("generations disagree"))
    }));
    fs::rename(f, d.join("unavailable.bin")).unwrap();
    let result = parse(d, "jsonl");
    assert!(!result.status.success());
    let data = rows(std::str::from_utf8(&result.stdout).unwrap());
    assert_eq!(data[0]["SourceFile"], "index.btr");
    assert_eq!(data[0]["Problems"], "missing OBJECTS.DATA");
}

#[test]
fn traversal_cycles_and_page_directory_damage_do_not_hide_readable_siblings() {
    let t = tempfile::tempdir().unwrap();
    fixture(t.path(), CONSUMER);
    let f = t.path().join("index.btr");
    let mut index = fs::read(&f).unwrap();
    put(&mut index, 20 + 4 * 9, 1); // first child points back to the root
    fs::write(f, index).unwrap();
    let f = t.path().join("ObJeCtS.DaTa");
    let mut bytes = fs::read(&f).unwrap();
    // Logical page 6 has a false second directory entry overlapping the filter.
    put(&mut bytes, PAGE * 3 + 16, 222);
    put(&mut bytes, PAGE * 3 + 20, 70);
    put(&mut bytes, PAGE * 3 + 24, 10);
    fs::write(f, bytes).unwrap();
    let data = rows(&good(parse(t.path(), "jsonl")));
    assert_eq!(kind(&data, "Binding")["FilterStatus"], "Unresolved");
    assert_eq!(kind(&data, "Binding")["ConsumerStatus"], "Resolved");
    assert_eq!(kind(&data, "Consumer")["ScriptText"], SCRIPT);
    for reason in ["cyclic index page", "overlapping objects"] {
        assert!(
            data.iter()
                .any(|r| r["Problems"].as_str().is_some_and(|s| s.contains(reason)))
        );
    }
}

#[test]
fn bad_class_lengths_and_unmapped_continuation_pages_are_visible() {
    let t = tempfile::tempdir().unwrap();
    fixture(t.path(), CONSUMER);
    let f = t.path().join("ObJeCtS.DaTa");
    let mut bytes = fs::read(&f).unwrap();
    // The filter's class now points into its methods, which is not class data.
    put(&mut bytes, PAGE * 8 + 64 + 12, u32::MAX);
    fs::write(f, bytes).unwrap();
    let f = t.path().join("MAPPING1.MAP");
    let mut map = fs::read(&f).unwrap();
    // The consumer's second logical page must never be read from unallocated space.
    put(&mut map, 24 + 8 * 24, u32::MAX);
    fs::write(f, map).unwrap();
    let data = rows(&good(parse(t.path(), "jsonl")));
    assert_eq!(kind(&data, "Binding")["ConsumerStatus"], "Unresolved");
    assert_eq!(kind(&data, "Binding")["FilterStatus"], "Unresolved");
    for reason in ["truncated structure", "no class definition", "unmapped"] {
        assert!(
            data.iter()
                .any(|r| r["Problems"].as_str().is_some_and(|s| s.contains(reason))),
            "{reason}"
        );
    }
    assert_eq!(kind(&data, "Namespace")["ChildNamespace"], NS);
}

#[test]
fn all_truncated_input_structures_fail_without_panicking() {
    let t = tempfile::tempdir().unwrap();
    fixture(t.path(), CONSUMER);
    fs::rename(t.path().join("Mapping3.map"), t.path().join("unused")).unwrap();
    for (name, len) in [
        ("index.btr", PAGE - 1),
        ("ObJeCtS.DaTa", 0),
        ("MAPPING1.MAP", 90),
    ] {
        let path = t.path().join(name);
        let original = fs::read(&path).unwrap();
        fs::write(&path, &original[..len]).unwrap();
        let result = parse(t.path(), "jsonl");
        assert_eq!(result.status.code(), Some(1));
        let records = rows(std::str::from_utf8(&result.stdout).unwrap());
        assert!(!records.is_empty() && records.iter().all(|r| r["RecordType"] == "Problem"));
        fs::write(&path, original).unwrap();
    }
}

#[test]
fn ambiguous_filter_and_remote_consumer_are_never_guessed() {
    let dir = tempfile::tempdir().unwrap();
    let remote = r#"\\server\root\Lab:ActiveScriptEventConsumer.Name="Viewer""#;
    repository(dir.path(), remote, "Lab", true, &[]);
    let data = rows(&good(parse(dir.path(), "jsonl")));
    let binding = kind(&data, "Binding");
    assert_eq!(binding["FilterStatus"], "Ambiguous");
    assert_eq!(binding["ConsumerStatus"], "UnsupportedReference");
    assert_eq!(binding["Consumer"], remote);
    assert!(binding["FilterRecordID"].is_null());
    assert!(binding["ConsumerRecordID"].is_null());
}

#[test]
fn a_broken_namespace_name_is_retained_but_cannot_supply_a_path() {
    let dir = tempfile::tempdir().unwrap();
    repository(dir.path(), CONSUMER, r"Bad\Name", false, &[]);
    let data = rows(&good(parse(dir.path(), "jsonl")));
    let namespace = kind(&data, "Namespace");
    assert_eq!(namespace["Name"], r"Bad\Name");
    assert!(namespace["ChildNamespace"].is_null());
    assert!(kind(&data, "Consumer")["Namespace"].is_null());
    assert_eq!(kind(&data, "Consumer")["State"], "IndexWithWarnings");
}

// Duplicate a page and flip one bit in only the first map's copy. Both
// maps have the same generation, index, record locators and object sizes.
fn disagree_on_page(repo: &Path, logical: usize, needle: &[u8], bit: usize) {
    let file = repo.join("ObJeCtS.DaTa");
    let mut bytes = fs::read(&file).unwrap();
    let pages = bytes.len() / PAGE;
    let start = (pages - 1 - logical) * PAGE; // reversed physical order
    let mut copy = bytes[start..start + PAGE].to_vec();
    let pos = copy
        .windows(needle.len())
        .position(|v| v == needle)
        .unwrap();
    copy[pos + bit / 8] ^= 1 << (bit % 8);
    bytes.extend(copy);
    fs::write(file, bytes).unwrap();
    let mut map = fs::read(repo.join("MAPPING1.MAP")).unwrap();
    put(&mut map, 16, (pages + 1) as u32);
    fs::write(repo.join("MAPPING1.MAP"), map).unwrap();
    tie_mappings(repo);
    remap_object(repo, logical, pages as u32);
}

fn check_both_orders(repo: &Path, check: impl Fn(&[Value])) {
    let a = repo.join("MAPPING1.MAP");
    let b = repo.join("Mapping3.map");
    for expected in ["Mapping3.map", "MAPPING1.MAP"] {
        if expected == "MAPPING1.MAP" {
            let first = fs::read(&a).unwrap();
            fs::copy(&b, &a).unwrap();
            fs::write(&b, first).unwrap();
        }
        let items = rows(&good(parse(repo, "jsonl")));
        assert!(
            items
                .iter()
                .all(|r| r["MappingFile"] == expected && r["MappingGeneration"] == 12)
        );
        let warning = kind(&items, "Problem")["Problems"].as_str().unwrap();
        assert!(warning.contains("MAPPING1.MAP") && warning.contains("Mapping3.map"));
        assert!(
            items
                .iter()
                .filter(|r| r["RecordType"] != "Problem")
                .all(|r| r["State"] == "IndexWithWarnings")
        );
        check(&items);
    }
}

#[test]
fn tied_maps_prefer_the_copy_with_a_valid_creator_sid() {
    let t = tempfile::tempdir().unwrap();
    fixture(t.path(), CONSUMER);
    disagree_on_page(t.path(), 6, SID, 0);
    check_both_orders(t.path(), |items| {
        assert_eq!(kind(items, "Filter")["CreatorSID"], "S-1-5-18");
    });
}

#[test]
fn tied_maps_validate_class_subscription_and_deferred_instance_times() {
    for page in [0, 6, 11] {
        let t = tempfile::tempdir().unwrap();
        repository(t.path(), CONSUMER, "Lab", false, &[["Key", "Value"]]);
        disagree_on_page(t.path(), page, &FT.to_le_bytes(), 63);
        check_both_orders(t.path(), |items| {
            let row = items.iter().find(|v| v["LogicalPage"] == page).unwrap();
            let field = if page == 0 {
                "ClassTimeUTC"
            } else {
                "InstanceTime1UTC"
            };
            assert_eq!(row[field], "2020-01-01T00:00:00.123456700Z");
        });
    }
}

#[test]
fn tied_maps_validate_namespace_permissions_in_deferred_instances() {
    let t = tempfile::tempdir().unwrap();
    let class = "__thisNAMESPACE";
    write_repository(
        t.path(),
        vec![
            (
                "root",
                class,
                definition(class, "", 0, &["SECURITY_DESCRIPTOR"]),
            ),
            ("root", class, instance(class, &["(descriptor)"], true)),
        ],
        &[0],
    );
    disagree_on_page(t.path(), 1, NULL_DACL, 0);
    check_both_orders(t.path(), |items| {
        assert_eq!(kind(items, "Instance")["NamespaceDACL"], "Null");
    });
}

#[test]
fn tied_maps_prefer_resolved_bindings_without_inventing_missing_endpoints() {
    for (consumer, expected) in [
        (CONSUMER, "Resolved"),
        (r#"ActiveScriptEventConsumer.Name="Absent""#, "Unresolved"),
    ] {
        let t = tempfile::tempdir().unwrap();
        fixture(t.path(), consumer);
        disagree_on_page(t.path(), 6, b"Heartbeat", 0);
        check_both_orders(t.path(), |items| {
            let binding = kind(items, "Binding");
            assert_eq!(binding["FilterStatus"], "Resolved");
            assert_eq!(binding["FilterRecordID"], kind(items, "Filter")["RecordID"]);
            assert_eq!(binding["ConsumerStatus"], expected);
            assert_eq!(
                binding["ConsumerRecordID"].is_null(),
                expected == "Unresolved"
            );
            assert!(
                kind(items, "Problem")["Problems"]
                    .as_str()
                    .unwrap()
                    .contains("resolved endpoints")
            );
        });
    }
}

#[test]
fn a_resolved_binding_cannot_outweigh_a_corrupt_creator_sid() {
    let t = tempfile::tempdir().unwrap();
    fixture(t.path(), CONSUMER);
    disagree_on_page(t.path(), 6, SID, 0);
    // The other filter page has a valid SID and a different name. Its
    // unresolved reference must stay visible, not be joined across copies.
    let path = t.path().join("ObJeCtS.DaTa");
    let mut bytes = fs::read(&path).unwrap();
    let page = &mut bytes[3 * PAGE..4 * PAGE];
    let pos = page.windows(9).position(|v| v == b"Heartbeat").unwrap();
    page[pos] ^= 1;
    fs::write(path, bytes).unwrap();
    check_both_orders(t.path(), |items| {
        assert_eq!(kind(items, "Filter")["CreatorSID"], "S-1-5-18");
        let binding = kind(items, "Binding");
        assert_eq!(binding["FilterStatus"], "Unresolved");
        assert!(binding["FilterRecordID"].is_null());
    });
}

#[test]
fn tied_maps_with_equal_scores_report_the_disagreement() {
    let t = tempfile::tempdir().unwrap();
    fixture(t.path(), CONSUMER);
    // A different, still valid query cannot be distinguished by reference resolution.
    disagree_on_page(t.path(), 6, b"Example", 0);
    let items = rows(&good(parse(t.path(), "jsonl")));
    assert_eq!(kind(&items, "Binding")["MappingFile"], "MAPPING1.MAP");
    assert!(
        kind(&items, "Problem")["Problems"]
            .as_str()
            .unwrap()
            .contains("scored equally")
    );
}
