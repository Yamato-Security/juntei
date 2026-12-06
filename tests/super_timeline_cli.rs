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

//! End-to-end timeline tests exercise file protection, chronology, profiles and provenance.
use serde_json::{Value, json};
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    invoke(args, true)
}
fn invoke(args: &[&str], sort: bool) -> Output {
    let mut plain = args.to_vec();
    plain.push("--no-compression");
    invoke_with_compression(&plain, sort)
}
fn invoke_with_compression(args: &[&str], sort: bool) -> Output {
    let mut args = args.to_vec();
    if sort {
        args.push("--sort");
    }
    Command::new(env!("CARGO_BIN_EXE_juntei"))
        .arg("super-timeline")
        .args(&args)
        .args(["-q", "-K"])
        .output()
        .unwrap()
}
fn ok(result: Output) {
    assert!(
        result.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}
fn bad(result: Output, expected: &str) {
    assert!(!result.status.success());
    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(combined.contains(expected), "{combined}");
}
fn write_jsonl(path: &Path, rows: &[Value]) {
    fs::write(
        path,
        rows.iter().map(|v| format!("{v}\n")).collect::<String>(),
    )
    .unwrap();
}
fn jsonl(path: &Path) -> Vec<Value> {
    fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}
fn csv(path: &Path) -> Vec<Value> {
    let mut reader = csv::Reader::from_path(path).unwrap();
    let headers = reader.headers().unwrap().clone();
    reader
        .records()
        .map(|record| {
            let record = record.unwrap();
            let fields: serde_json::Map<String, Value> = headers
                .iter()
                .zip(record.iter())
                .map(|(k, v)| {
                    (
                        k.into(),
                        if k == "Details" {
                            serde_json::from_str(v).unwrap()
                        } else {
                            json!(v)
                        },
                    )
                })
                .collect();
            Value::Object(fields)
        })
        .collect()
}
fn seed(dir: &Path) -> std::path::PathBuf {
    let input = dir.join("records.jsonl");
    write_jsonl(
        &input,
        &[
            json!({"Artifact":"prefetch","Comp":"HOST","SourceFile":"capture/first.pf","ExecutableName":"example.exe","LastRunTimes":["2026-10-20T08:46:38.200166800Z","1969-01-01T00:00:00Z"]}),
            json!({"Artifact":"prefetch-timeline","Computer":"HOST","SourceFile":"capture/first.pf","ExecutableName":"example.exe","RunTime":"2026-10-20T08:46:38.200166800Z"}),
            json!({"Artifact":"mft","Computer":"HOST","SourceFile":"capture/$MFT","EntryNum":10,"SequenceNumber":3,"FileName":"example.exe","NameType":"Win32","Created (SI)":"2026-10-20T08:46:38.200166800Z","Created (FN)":"2026-10-20T08:46:38.200166800Z"}),
            json!({"Artifact":"registry","Computer":"HOST","SourcePath":"capture/SYSTEM","RecordType":"key","KeyPath":"ControlSet001\\Services\\example","KeyLastWritten":"2026-10-20T09:00:00Z"}),
            json!({"Artifact":"registry","Computer":"HOST","SourcePath":"capture/SYSTEM","RecordType":"value","KeyPath":"ControlSet001\\Services\\example","ValueName":"ImagePath","KeyLastWritten":"2026-10-20T09:00:00Z"}),
            json!({"Artifact":"amcache","Computer":"HOST","Source":"capture/Amcache.hve","KeyName":"example","LinkDate":"invalid","KeyLastWritten":""}),
        ],
    );
    input
}

#[test]
fn only_the_timeline_is_exported_and_existing_companions_are_untouched() {
    let dir = tempfile::tempdir().unwrap();
    let input = seed(dir.path());
    for sort in [false, true] {
        for format in ["csv", "jsonl"] {
            for profile in ["native", "timesketch"] {
                let folder = dir.path().join(format!("{sort}-{format}-{profile}"));
                fs::create_dir(&folder).unwrap();
                let output = folder.join(format!("Timeline.{format}"));
                let legacy: Vec<_> = ["-Summary.json", "-Untimed.jsonl", "-Diagnostics.jsonl"]
                    .into_iter()
                    .map(|suffix| folder.join(format!("Timeline.{format}{suffix}")))
                    .collect();
                for file in &legacy {
                    fs::write(file, "legacy report: preserve this").unwrap();
                }
                let mut args = vec![
                    "-f",
                    input.to_str().unwrap(),
                    "-o",
                    output.to_str().unwrap(),
                    "-t",
                    format,
                    "--profile",
                    profile,
                ];
                // Existing reports from older versions must neither block a new timeline
                // nor be replaced when -C is used for a subsequent timeline export.
                for clobber in [false, true] {
                    if clobber {
                        args.push("-C");
                    }
                    let result = invoke(&args, sort);
                    let stdout = String::from_utf8_lossy(&result.stdout);
                    assert!(stdout.contains("Untimed records: 2"), "{stdout}");
                    assert!(stdout.contains("Invalid timestamps: 1"), "{stdout}");
                    ok(result);
                    assert!(output.is_file());
                    assert_eq!(fs::read_dir(&folder).unwrap().count(), 4);
                    for file in &legacy {
                        assert_eq!(
                            fs::read_to_string(file).unwrap(),
                            "legacy report: preserve this"
                        );
                    }
                }
                let rows = if format == "csv" {
                    csv(&output)
                } else {
                    jsonl(&output)
                };
                assert_eq!(rows.len(), if sort { 5 } else { 6 });
            }
        }
    }
}

#[test]
fn default_keeps_input_order_and_duplicates_in_every_output_profile() {
    let dir = tempfile::tempdir().unwrap();
    let input = seed(dir.path());
    for profile in ["native", "timesketch"] {
        let mut equivalent = Vec::new();
        for format in ["csv", "jsonl"] {
            let output = dir.path().join(format!("unsorted-{profile}.{format}"));
            let result = invoke(
                &[
                    "-f",
                    input.to_str().unwrap(),
                    "-o",
                    output.to_str().unwrap(),
                    "-t",
                    format,
                    "--profile",
                    profile,
                ],
                false,
            );
            assert!(!String::from_utf8_lossy(&result.stdout).contains("Sorting chunks:"));
            assert!(String::from_utf8_lossy(&result.stdout).contains("Untimed records: 2"));
            assert!(String::from_utf8_lossy(&result.stdout).contains("Invalid timestamps: 1"));
            ok(result);
            let rows = if format == "csv" {
                csv(&output)
            } else {
                jsonl(&output)
            };
            let key = if profile == "native" {
                "Timestamp"
            } else {
                "datetime"
            };
            assert_eq!(rows[0][key], "2026-10-20T08:46:38.200166800Z");
            assert_eq!(rows[1][key], "1969-01-01T00:00:00.000000000Z");
            assert!(
                rows.iter()
                    .all(|r| r["Details"].get("DuplicateCount").is_none())
            );
            for suffix in ["-Summary.json", "-Untimed.jsonl", "-Diagnostics.jsonl"] {
                assert!(
                    !output
                        .with_file_name(format!("unsorted-{profile}.{format}{suffix}"))
                        .exists()
                );
            }
            equivalent.push(rows);
        }
        assert_eq!(equivalent[0], equivalent[1]);
        let output = dir.path().join(format!("sorted-{profile}.jsonl"));
        let result = run(&[
            "-f",
            input.to_str().unwrap(),
            "-o",
            output.to_str().unwrap(),
            "-t",
            "jsonl",
            "--profile",
            profile,
        ]);
        assert!(String::from_utf8_lossy(&result.stdout).contains("Sorting chunks:"));
        ok(result);
        let sorted = jsonl(&output);
        let key = if profile == "native" {
            "Timestamp"
        } else {
            "datetime"
        };
        assert!(
            sorted
                .windows(2)
                .all(|pair| pair[0][key].as_str() <= pair[1][key].as_str())
        );
        assert_eq!(sorted.len() + 1, equivalent[0].len());
        assert!(sorted.iter().any(|r| r["Details"]["DuplicateCount"] == 1));
    }
}

#[test]
fn unsorted_parallel_fragments_keep_file_order_and_quoted_csv_data() {
    let dir = tempfile::tempdir().unwrap();
    let parsed = dir.path().join("parsed");
    manifest(&parsed, &[("a.csv", "prefetch"), ("b.csv", "prefetch")]);
    for (name, count, executable) in [("a.csv", 2000, "first.exe"), ("b.csv", 2, "last.exe")] {
        let mut writer = csv::Writer::from_path(parsed.join(name)).unwrap();
        writer
            .write_record(["SourceFile", "ExecutableName", "LastRun"])
            .unwrap();
        for _ in 0..count {
            writer
                .write_record([
                    "capture/a,\"quoted\"\nfile.pf",
                    executable,
                    "2026-10-20T08:00:00Z",
                ])
                .unwrap();
        }
        writer.flush().unwrap();
    }
    let mut equivalent = Vec::new();
    for format in ["csv", "jsonl"] {
        for threads in ["1", "4"] {
            let output = dir.path().join(format!("ordered-{threads}.{format}"));
            ok(invoke(
                &[
                    "-d",
                    parsed.to_str().unwrap(),
                    "-o",
                    output.to_str().unwrap(),
                    "-t",
                    format,
                    "-T",
                    threads,
                ],
                false,
            ));
            let rows = if format == "csv" {
                csv(&output)
            } else {
                jsonl(&output)
            };
            assert_eq!(rows.len(), 2002);
            assert!(
                rows[..2000]
                    .iter()
                    .all(|r| r["Details"]["ExecutableName"] == "first.exe")
            );
            assert!(
                rows[2000..]
                    .iter()
                    .all(|r| r["Details"]["ExecutableName"] == "last.exe")
            );
            assert!(
                rows.iter()
                    .all(|r| r["SourceFile"] == "capture/a,\"quoted\"\nfile.pf")
            );
            equivalent.push(rows);
        }
    }
    assert!(equivalent.windows(2).all(|pair| pair[0] == pair[1]));
}

#[test]
fn unsorted_input_failure_preserves_all_previous_outputs_and_cleans_fragments() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("malformed.jsonl");
    fs::write(&input, format!("{}\n{{broken\n", json!({"Artifact":"prefetch","SourceFile":"capture/a.pf","LastRun":"2026-10-20T08:00:00Z"}))).unwrap();
    let scratch = dir.path().join("scratch");
    fs::create_dir(&scratch).unwrap();
    for format in ["csv", "jsonl"] {
        let name = format!("timeline.{format}");
        let paths: Vec<_> = [
            name.clone(),
            format!("{name}-Summary.json"),
            format!("{name}-Untimed.jsonl"),
            format!("{name}-Diagnostics.jsonl"),
        ]
        .iter()
        .map(|name| dir.path().join(name))
        .collect();
        for path in &paths {
            fs::write(path, "previous complete result").unwrap();
        }
        assert!(
            !invoke(
                &[
                    "-f",
                    input.to_str().unwrap(),
                    "-o",
                    paths[0].to_str().unwrap(),
                    "-t",
                    format,
                    "--temp-dir",
                    scratch.to_str().unwrap(),
                    "-C"
                ],
                false
            )
            .status
            .success()
        );
        for path in &paths {
            assert_eq!(
                fs::read_to_string(path).unwrap(),
                "previous complete result"
            );
        }
        assert_eq!(fs::read_dir(&scratch).unwrap().count(), 0);
    }
}
#[test]
fn csv_jsonl_timesketch_and_threads_have_identical_events() {
    let dir = tempfile::tempdir().unwrap();
    let input = seed(dir.path());
    let mut native = Vec::new();
    for profile in ["native", "timesketch"] {
        let mut output_rows = Vec::new();
        for format in ["jsonl", "csv"] {
            let output = dir.path().join(format!("{profile}-{format}.{format}"));
            ok(run(&[
                "-f",
                input.to_str().unwrap(),
                "-o",
                output.to_str().unwrap(),
                "-t",
                format,
                "--profile",
                profile,
                "-T",
                if format == "csv" { "1" } else { "4" },
                "--memory-limit",
                "8",
            ]));
            output_rows.push(if format == "csv" {
                csv(&output)
            } else {
                jsonl(&output)
            });
        }
        assert_eq!(output_rows[0], output_rows[1]);
        if profile == "native" {
            native = output_rows.remove(0);
        } else {
            for row in &mut output_rows[0] {
                let map = row.as_object_mut().unwrap();
                for (old, new) in [
                    ("datetime", "Timestamp"),
                    ("timestamp_desc", "TimestampType"),
                    ("message", "Message"),
                ] {
                    let value = map.remove(old).unwrap();
                    map.insert(new.into(), value);
                }
            }
            // The native profile leaves out a message that only repeats TimestampType and Path;
            // Timesketch requires one.
            assert!(native.iter().any(|r| r["Message"] == ""));
            let restored: Vec<_> = native
                .iter()
                .cloned()
                .map(|mut row| {
                    if row["Message"] == "" {
                        let label = row["TimestampType"].as_str().unwrap().to_string();
                        let path = row["Path"].as_str().unwrap();
                        row["Message"] = if path.is_empty() {
                            label.into()
                        } else {
                            format!("{label}: {path}").into()
                        };
                    }
                    row
                })
                .collect();
            assert_eq!(restored, output_rows[0]);
        }
    }
    assert_eq!(native.len(), 5); // two executions, SI, FN and one key time
    assert_eq!(native[0]["Timestamp"], "1969-01-01T00:00:00.000000000Z");
    assert!(native.iter().any(|r| r["Details"]["DuplicateCount"] == 1));
}
#[test]
fn hayabusa_string_details_and_correlations_merge_without_losing_events() {
    let dir = tempfile::tempdir().unwrap();
    let input = seed(dir.path());
    let haya = dir.path().join("alerts.jsonl");
    write_jsonl(
        &haya,
        &[
            json!({"Timestamp":"2026-10-20 06:00:00.123 +00:00","Computer":"DC.domain.local","Details":"Informational native message","RuleID":"rule","RecordID":1,"EvtxFile":"capture/Security.evtx"}),
            json!({"Timestamp":"2026-10-20T06:00:00.123Z","Computer":"DC.domain.local","Details":{"Count":5},"RuleID":"correlation","EvtxFile":"capture/Security.evtx"}),
            json!({"Timestamp":"2026-10-20T06:00:00.123Z","Computer":"DC.domain.local","Details":{"Count":6},"RuleID":"correlation","EvtxFile":"capture/Security.evtx"}),
        ],
    );
    let output = dir.path().join("timeline.jsonl");
    ok(run(&[
        "-f",
        input.to_str().unwrap(),
        "--hayabusa",
        haya.to_str().unwrap(),
        "-o",
        output.to_str().unwrap(),
        "-t",
        "jsonl",
    ]));
    let rows = jsonl(&output);
    assert_eq!(rows.len(), 8);
    let haya: Vec<_> = rows
        .iter()
        .filter(|r| r["Artifact"] == "hayabusa")
        .collect();
    assert_eq!(haya.len(), 3);
    assert!(haya.iter().any(|r| r["Details"]["Details"].is_string()));
    assert!(
        haya.iter()
            .all(|r| r["SourceFile"] == "capture/Security.evtx")
    );
}
fn manifest(root: &Path, files: &[(&str, &str)]) {
    fs::create_dir_all(root).unwrap();
    let recorded = root.parent().unwrap().join("original").join("parsed");
    let tasks:Vec<_>=files.iter().map(|(name,artifact)|json!({"Computer":"HOST","Artifact":artifact,"Status":"succeeded","Purpose":"artifact","OutputType":"csv","OutputFiles":[recorded.join(name)]})).collect();
    fs::write(
        root.join("manifest.json"),
        serde_json::to_vec(
            &json!({"OutputDirectory":recorded,"Hosts":[{"Computer":"HOST"}],"Tasks":tasks}),
        )
        .unwrap(),
    )
    .unwrap();
}
#[test]
fn relocated_manifest_discovers_csv_by_artifact_and_reports_unresolved_sources() {
    let dir = tempfile::tempdir().unwrap();
    let parsed = dir.path().join("relocated");
    manifest(&parsed, &[("renamed.csv", "prefetch")]);
    fs::write(
        parsed.join("renamed.csv"),
        "ExecutableName,LastRun\nexample.exe,2026-10-20T08:00:00Z\n",
    )
    .unwrap();
    let output = dir.path().join("timeline.jsonl");
    ok(run(&[
        "-d",
        parsed.to_str().unwrap(),
        "-o",
        output.to_str().unwrap(),
        "-t",
        "jsonl",
    ]));
    let rows = jsonl(&output);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["Comp"], "HOST");
    assert_eq!(rows[0]["Details"]["RawSourceAvailable"], false);
    assert_eq!(rows[0]["SourceFile"], "./renamed.csv");
}
#[test]
fn manifest_traversal_is_rejected_before_reading() {
    let dir = tempfile::tempdir().unwrap();
    let parsed = dir.path().join("parsed");
    manifest(&parsed, &[("../outside.csv", "prefetch")]);
    fs::write(
        dir.path().join("outside.csv"),
        "LastRun\n2026-10-20T08:00:00Z\n",
    )
    .unwrap();
    let output = dir.path().join("timeline.csv");
    bad(
        run(&[
            "-d",
            parsed.to_str().unwrap(),
            "-o",
            output.to_str().unwrap(),
        ]),
        "Invalid relative path",
    );
    assert!(!output.exists());
}
#[cfg(unix)]
#[test]
fn symlinked_manifest_input_cannot_escape_the_parsed_directory() {
    let dir = tempfile::tempdir().unwrap();
    let parsed = dir.path().join("parsed");
    manifest(&parsed, &[("link.csv", "prefetch")]);
    let outside = dir.path().join("outside.csv");
    fs::write(&outside, "LastRun\n2026-10-20T08:00:00Z\n").unwrap();
    std::os::unix::fs::symlink(outside, parsed.join("link.csv")).unwrap();
    bad(
        run(&[
            "-d",
            parsed.to_str().unwrap(),
            "-o",
            dir.path().join("timeline.csv").to_str().unwrap(),
        ]),
        "symlink points outside",
    );
}
#[test]
fn malformed_input_never_replaces_existing_timeline_or_legacy_companions() {
    let dir = tempfile::tempdir().unwrap();
    let input = seed(dir.path());
    let output = dir.path().join("timeline.csv");
    for name in [
        "timeline.csv",
        "timeline.csv-Summary.json",
        "timeline.csv-Diagnostics.jsonl",
        "timeline.csv-Untimed.jsonl",
    ] {
        fs::write(dir.path().join(name), "old content").unwrap();
    }
    use std::io::Write;
    fs::OpenOptions::new()
        .append(true)
        .open(&input)
        .unwrap()
        .write_all(b"{broken JSON\n")
        .unwrap();
    bad(
        run(&[
            "-f",
            input.to_str().unwrap(),
            "-o",
            output.to_str().unwrap(),
            "-C",
        ]),
        "no timeline was replaced",
    );
    for name in [
        "timeline.csv",
        "timeline.csv-Summary.json",
        "timeline.csv-Diagnostics.jsonl",
        "timeline.csv-Untimed.jsonl",
    ] {
        assert_eq!(
            fs::read_to_string(dir.path().join(name)).unwrap(),
            "old content"
        );
    }
}
#[test]
fn input_hardlinks_and_referenced_raw_sources_cannot_be_clobbered() {
    let dir = tempfile::tempdir().unwrap();
    let input = seed(dir.path());
    let alias = dir.path().join("hardlink.jsonl");
    fs::hard_link(&input, &alias).unwrap();
    assert!(
        !run(&[
            "-f",
            input.to_str().unwrap(),
            "-o",
            alias.to_str().unwrap(),
            "-C"
        ])
        .status
        .success()
    );
    let raw = dir.path().join("raw.pf");
    fs::write(&raw, "evidence").unwrap();
    write_jsonl(
        &input,
        &[json!({"Artifact":"prefetch","SourceFile":raw,"LastRun":"2026-10-20T08:00:00Z"})],
    );
    assert!(
        !run(&[
            "-f",
            input.to_str().unwrap(),
            "-o",
            raw.to_str().unwrap(),
            "-C"
        ])
        .status
        .success()
    );
    assert_eq!(fs::read_to_string(&raw).unwrap(), "evidence");
}
#[test]
fn timezone_bounds_and_date_precision_are_explicit() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("input.jsonl");
    write_jsonl(
        &input,
        &[
            json!({"Artifact":"amcache","Computer":"HOST","Name":"program.exe","InstallDate":"2026-10-20"}),
            json!({"Artifact":"prefetch","LastRun":"2026-10-20T00:00:00Z"}),
        ],
    );
    let output = dir.path().join("timeline.jsonl");
    let result = run(&[
        "-f",
        input.to_str().unwrap(),
        "-o",
        output.to_str().unwrap(),
        "-t",
        "jsonl",
    ]);
    assert!(String::from_utf8_lossy(&result.stdout).contains("Unresolved time zones: 1"));
    ok(result);
    assert_eq!(jsonl(&output).len(), 1);
    ok(run(&[
        "-f",
        input.to_str().unwrap(),
        "-o",
        output.to_str().unwrap(),
        "-t",
        "jsonl",
        "-C",
        "--assume-offset",
        "+09:00",
        "--timeline-start",
        "2026-10-19T15:00:00Z",
        "--timeline-end",
        "2026-10-19T15:00:00Z",
    ]));
    let rows = jsonl(&output);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["Details"]["TimePrecision"], "day");
    assert_eq!(rows[0]["Timestamp"], "2026-10-19T15:00:00.000000000Z");
    bad(
        run(&[
            "-f",
            input.to_str().unwrap(),
            "-o",
            output.to_str().unwrap(),
            "-C",
            "--assume-offset",
            "JST",
        ]),
        "quoted signed offset",
    );
    bad(
        run(&[
            "-f",
            input.to_str().unwrap(),
            "-o",
            output.to_str().unwrap(),
            "-C",
            "--timeline-start",
            "2026-10-20 00:00:00",
        ]),
        "offset",
    );
}
#[test]
fn empty_and_untimed_records_do_not_create_epoch_events() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("input.jsonl");
    write_jsonl(
        &input,
        &[json!({"Artifact":"muicache","Name":"No time","KeyLastWrittenUTC":null})],
    );
    let output = dir.path().join("timeline.csv");
    let result = run(&[
        "-f",
        input.to_str().unwrap(),
        "-o",
        output.to_str().unwrap(),
    ]);
    assert!(String::from_utf8_lossy(&result.stdout).contains("Untimed records: 1"));
    ok(result);
    assert!(csv(&output).is_empty());
    fs::write(&input, "").unwrap();
    ok(run(&[
        "-f",
        input.to_str().unwrap(),
        "-o",
        output.to_str().unwrap(),
        "-C",
    ]));
    assert!(csv(&output).is_empty());
}
#[test]
fn oversized_lines_and_already_normalized_inputs_are_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("input.jsonl");
    let output = dir.path().join("timeline.csv");
    write_jsonl(
        &input,
        &[json!({"Artifact":"registry","Payload":"x".repeat(1024*1024+10)})],
    );
    bad(
        run(&[
            "-f",
            input.to_str().unwrap(),
            "-o",
            output.to_str().unwrap(),
            "--max-record-size",
            "1",
        ]),
        "max-record-size",
    );
    for row in [
        json!({"TimestampType":"x","Message":"x","SourceField":"x"}),
        json!({"timestamp_desc":"x","message":"x","SourceField":"x"}),
    ] {
        write_jsonl(&input, &[row]);
        bad(
            run(&[
                "-f",
                input.to_str().unwrap(),
                "-o",
                output.to_str().unwrap(),
            ]),
            "already a normalized",
        );
    }
    assert!(!output.exists());
}
#[test]
fn standalone_input_needs_an_artifact_and_filter_names_are_validated() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("table.csv");
    let output = dir.path().join("timeline.csv");
    fs::write(&input, "LastRun\n2026-10-20T00:00:00Z\n").unwrap();
    bad(
        run(&[
            "-f",
            input.to_str().unwrap(),
            "-o",
            output.to_str().unwrap(),
        ]),
        "needs --input-artifact",
    );
    bad(
        run(&[
            "-f",
            input.to_str().unwrap(),
            "-o",
            output.to_str().unwrap(),
            "--input-artifact",
            "not-an-artifact",
        ]),
        "Unknown --artifact",
    );
    ok(run(&[
        "-f",
        input.to_str().unwrap(),
        "-o",
        output.to_str().unwrap(),
        "--input-artifact",
        "prefetch",
        "--computer",
        "TEST",
    ]));
    assert_eq!(csv(&output)[0]["Comp"], "TEST");
}

#[test]
fn external_merge_is_deterministic_across_memory_and_worker_counts() {
    let dir = tempfile::tempdir().unwrap();
    let parsed = dir.path().join("parsed");
    let names: Vec<_> = (0..36).map(|i| format!("part-{i:02}.csv")).collect();
    let files: Vec<_> = names.iter().map(|n| (n.as_str(), "prefetch")).collect();
    manifest(&parsed, &files);
    for (i, name) in names.iter().enumerate() {
        let mut w = csv::Writer::from_path(parsed.join(name)).unwrap();
        w.write_record(["SourceFile", "ExecutableName", "LastRun"])
            .unwrap();
        for row in (0..400).rev() {
            w.write_record([
                format!("capture/{i}-{row}.pf"),
                format!("program-{row}.exe"),
                format!(
                    "2026-10-20T08:{:02}:{:02}.{:09}Z",
                    row % 60,
                    (row * 7) % 60,
                    row % 11
                ),
            ])
            .unwrap();
        }
        w.flush().unwrap();
    }
    let mut outputs = Vec::new();
    for (budget, threads) in [("8", "2"), ("64", "4")] {
        let output = dir.path().join(format!("timeline-{budget}.jsonl"));
        let result = run(&[
            "-d",
            parsed.to_str().unwrap(),
            "-o",
            output.to_str().unwrap(),
            "-t",
            "jsonl",
            "--memory-limit",
            budget,
            "-T",
            threads,
        ]);
        // More than 32 chunks requires an intermediate merge with either budget.
        assert!(String::from_utf8_lossy(&result.stdout).contains("Sorting chunks: 36"));
        ok(result);
        outputs.push(output);
    }
    assert_eq!(
        fs::read(&outputs[0]).unwrap(),
        fs::read(&outputs[1]).unwrap()
    );
    let rows = jsonl(&outputs[0]);
    assert_eq!(rows.len(), 36 * 400);
    assert!(
        rows.windows(2)
            .all(|pair| pair[0]["Timestamp"].as_str() <= pair[1]["Timestamp"].as_str())
    );
}
#[test]
fn real_public_prefetch_exports_feed_the_timeline_in_csv_json_and_jsonl() {
    let dir = tempfile::tempdir().unwrap();
    let raw = Path::new(env!("CARGO_MANIFEST_DIR")).join("test_files/prefetch/CMD.EXE-6D6290C5.pf");
    let mut counts = Vec::new();
    for format in ["csv", "json", "jsonl"] {
        let input = dir.path().join(format!("prefetch.{format}"));
        let result = Command::new(env!("CARGO_BIN_EXE_juntei"))
            .args([
                "parse-file",
                "prefetch",
                "-f",
                raw.to_str().unwrap(),
                "-t",
                format,
                "-o",
                input.to_str().unwrap(),
                "-q",
                "-K",
            ])
            .output()
            .unwrap();
        ok(result);
        let output = dir.path().join(format!("timeline-{format}.jsonl"));
        ok(run(&[
            "-f",
            input.to_str().unwrap(),
            "--input-artifact",
            "prefetch",
            "--computer",
            "PUBLIC-TEST",
            "-o",
            output.to_str().unwrap(),
            "-t",
            "jsonl",
        ]));
        let rows = jsonl(&output);
        assert!(!rows.is_empty());
        assert!(
            rows.iter()
                .all(|r| r["SourceFile"]
                    .as_str()
                    .is_some_and(|path| path.starts_with("./Sources/")
                        && path.ends_with("CMD.EXE-6D6290C5.pf")))
        );
        counts.push(
            rows.iter()
                .filter(|r| r["Details"]["TimeRole"] == "execution")
                .map(|r| r["Timestamp"].clone())
                .collect::<Vec<_>>(),
        );
    }
    assert!(!counts[0].is_empty());
    assert_eq!(counts[0], counts[1]);
    assert_eq!(counts[1], counts[2]);
}

/// Two MFT entries, each with a long name and an 8.3 short name in separate CSV rows.
fn mft_csv(dir: &Path) -> std::path::PathBuf {
    const T1: &str = "2026-10-20T08:46:38.2001668Z";
    const T2: &str = "2026-10-21T00:00:00.0000000Z";
    let path = dir.join("MFT.csv");
    let mut out = csv::Writer::from_path(&path).unwrap();
    out.write_record([
        "EntryNum",
        "SN",
        "InUse",
        "ParentEntryNum",
        "ParentSN",
        "ParentPath",
        "File",
        "HasADS",
        "IsADS",
        "SI<FN",
        "uSecZeros",
        "Copied",
        "SI-Flags",
        "Type",
        "DataModified (SI)",
        "DataModified (FN)",
        "Accessed (SI)",
        "Accessed (FN)",
        "MetadataChanged (SI)",
        "MetadataChanged (FN)",
        "Created (SI)",
        "Created (FN)",
        "SourceFile",
    ])
    .unwrap();
    for (entry, name, namespace, zeros, created_fn) in [
        ("42", "Program Files", "Windows", "False", T1),
        ("42", "PROGRA~1", "Dos", "False", T1),
        ("43", "Documents and Settings", "Windows", "True", T1),
        ("43", "DOCUME~1", "Dos", "True", T2),
    ] {
        out.write_record([
            entry,
            "3",
            "True",
            "5",
            "5",
            ".",
            name,
            "False",
            "False",
            "False",
            zeros,
            "False",
            "None",
            namespace,
            T1,
            T1,
            T1,
            T1,
            T1,
            T1,
            T1,
            created_fn,
            "capture/$MFT",
        ])
        .unwrap();
    }
    out.flush().unwrap();
    path
}

#[test]
fn compact_rows_keep_every_time_and_gzip_output_decompresses() {
    let dir = tempfile::tempdir().unwrap();
    let input = mft_csv(dir.path());
    let output = dir.path().join("Timeline.csv.gz");
    let args = [
        "-f",
        input.to_str().unwrap(),
        "--input-artifact",
        "mft",
        "--computer",
        "HOST",
        "-o",
        output.to_str().unwrap(),
    ];
    let result = invoke_with_compression(&args, false);
    ok(result.clone());
    assert!(
        String::from_utf8_lossy(&result.stdout)
            .contains("Short-name times kept on the long name: 4")
    );
    let plain = dir.path().join("Timeline.csv");
    std::io::copy(
        &mut flate2::read::GzDecoder::new(fs::File::open(&output).unwrap()),
        &mut fs::File::create(&plain).unwrap(),
    )
    .unwrap();
    let rows = csv(&plain);
    // Each long name: four SI and four FN times. PROGRA~1 repeats its long name's FN times,
    // so they are recorded once with the short name; DOCUME~1 was created later and stays.
    assert_eq!(rows.len(), 20);
    let short: Vec<_> = rows
        .iter()
        .filter(|r| r["Details"].get("ShortName").is_some())
        .collect();
    assert_eq!(short.len(), 4);
    assert!(short.iter().all(|r| r["Details"]["ShortName"] == "PROGRA~1"
        && r["Path"] == r".\Program Files"
        && r["TimestampType"].as_str().unwrap().starts_with("MFT FN ")));
    assert!(
        rows.iter()
            .all(|r| !r["Path"].as_str().unwrap().ends_with("PROGRA~1"))
    );
    assert_eq!(
        rows.iter().filter(|r| r["Path"] == r".\DOCUME~1").count(),
        4
    );
    for row in &rows {
        let details = row["Details"].as_object().unwrap();
        // The message, the defaults and values that repeat another column are left out.
        assert_eq!(row["Message"], "");
        for key in [
            "Location",
            "RawSourceAvailable",
            "TimeBasis",
            "OriginalTimestamp",
            "EntryNum",
            "SN",
            "InUse",
            "HasADS",
            "SI<FN",
            "Copied",
            "SI-Flags",
        ] {
            assert!(!details.contains_key(key), "{key} in {row}");
        }
        assert_eq!(details["TimePrecision"], "100ns");
        assert_eq!(
            details.contains_key("uSecZeros"),
            row["RecordID"].as_str().unwrap().starts_with("MFT:43:3")
        );
    }

    // One row per record and time, listing every meaning.
    let merged = dir.path().join("Merged.jsonl");
    let mut args = args.to_vec();
    args[7] = merged.to_str().unwrap();
    args.extend(["-t", "jsonl", "--merge-times"]);
    let result = run(&args);
    ok(result.clone());
    assert!(String::from_utf8_lossy(&result.stdout).contains("Same-time events merged: 14"));
    let rows = jsonl(&merged);
    assert_eq!(rows.len(), 6);
    assert!(rows.iter().any(|r| r["TimestampType"]
        == "MFT SI Data modified | MFT SI Accessed | MFT SI Metadata changed | MFT SI Created"
        && r["SourceField"]
            == "DataModified (SI) | Accessed (SI) | MetadataChanged (SI) | Created (SI)"
        && r["Message"] == ""));
    let docume: Vec<_> = rows
        .iter()
        .filter(|r| r["Path"] == r".\DOCUME~1")
        .map(|r| r["TimestampType"].as_str().unwrap())
        .collect();
    assert_eq!(
        docume,
        [
            "MFT FN Data modified | MFT FN Accessed | MFT FN Metadata changed",
            "MFT FN Created"
        ]
    );
}

#[test]
fn compact_aliases_are_unambiguous_and_independent_of_the_date_filter() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("MFT.csv");
    const T: &str = "2026-10-01T00:00:00Z";
    const AFTER: &str = "2026-10-03T00:00:00Z";
    const LATER: &str = "2026-10-04T00:00:00Z";
    let mut writer = csv::Writer::from_path(&input).unwrap();
    writer
        .write_record([
            "EntryNum",
            "SN",
            "File",
            "Type",
            "ParentEntryNum",
            "ParentSN",
            "ParentPath",
            "Created (FN)",
            "Accessed (FN)",
            "SourceFile",
        ])
        .unwrap();
    for (entry, name, ns, created) in [
        ("10", "Annual Report.txt", "Windows", T),
        ("10", "MEETIN~1.TXT", "Dos", T),
        ("10", "Meeting Notes.txt", "Windows", T),
        ("11", "Long filename.txt", "Windows", AFTER),
        ("11", "LONGFI~1.TXT", "Dos", LATER),
        ("12", "Project Notes.txt", "Windows", AFTER),
        ("12", "PROJEC~1.TXT", "Dos", AFTER),
        ("13", "Shared Folder", "Windows", T),
        ("13", "SHARED~1", "Dos", T),
        ("13", "SHARED~2", "Dos", T),
    ] {
        writer
            .write_record([
                entry,
                "3",
                name,
                ns,
                "5",
                "1",
                ".",
                created,
                T,
                "capture/$MFT",
            ])
            .unwrap();
    }
    writer.flush().unwrap();
    for sort in [false, true] {
        let export = |name: &str, filter| {
            let out = dir.path().join(name);
            let mut args = vec![
                "-f",
                input.to_str().unwrap(),
                "--input-artifact",
                "mft",
                "--computer",
                "HOST",
                "-t",
                "jsonl",
                "-o",
                out.to_str().unwrap(),
                "-C",
            ];
            if filter {
                args.extend(["--timeline-end", "2026-10-02T00:00:00Z"]);
            }
            ok(invoke(&args, sort));
            jsonl(&out)
        };
        let all = export("all.jsonl", false);
        let filtered = export("filtered.jsonl", true);
        let expected: Vec<_> = all
            .into_iter()
            .filter(|r| r["Timestamp"] == "2026-10-01T00:00:00.000000000Z")
            .collect();
        assert_eq!(filtered, expected);
        let aliases: Vec<_> = filtered
            .iter()
            .filter(|r| r["Details"].get("ShortName").is_some())
            .collect();
        assert_eq!(aliases.len(), 1);
        assert_eq!(aliases[0]["Details"]["ShortName"], "PROJEC~1.TXT");
        assert_eq!(
            aliases[0]["Details"]["ShortNameInputRecord"].as_u64(),
            Some(aliases[0]["Details"]["InputRecord"].as_u64().unwrap() + 1)
        );
        for name in ["MEETIN~1.TXT", "LONGFI~1.TXT", "SHARED~1", "SHARED~2"] {
            assert!(
                filtered
                    .iter()
                    .any(|r| r["Path"].as_str().unwrap().ends_with(name)),
                "{name}"
            );
        }
    }
}

#[test]
fn full_and_compression_modes_are_independent_and_protect_the_final_path() {
    use std::io::Read;
    let dir = tempfile::tempdir().unwrap();
    let input = mft_csv(dir.path());
    for format in ["csv", "jsonl"] {
        for sort in [false, true] {
            for full in [false, true] {
                let path = dir.path().join(format!("timeline-{sort}-{full}.{format}"));
                let gzip_path = path.with_added_extension("gz");
                let mut args = vec![
                    "-f",
                    input.to_str().unwrap(),
                    "--computer",
                    "HOST",
                    "--input-artifact",
                    "mft",
                    "-t",
                    format,
                    "-o",
                    path.to_str().unwrap(),
                ];
                if full {
                    args.push("--full");
                }
                let result = invoke_with_compression(&args, sort);
                assert!(
                    String::from_utf8_lossy(&result.stdout)
                        .contains(gzip_path.file_name().unwrap().to_str().unwrap())
                );
                ok(result);
                assert!(!path.exists());
                bad(invoke_with_compression(&args, sort), "Output exists");
                let mut decoded = Vec::new();
                flate2::read::GzDecoder::new(fs::File::open(&gzip_path).unwrap())
                    .read_to_end(&mut decoded)
                    .unwrap();
                args.push("--no-compression");
                ok(invoke_with_compression(&args, sort));
                assert_eq!(fs::read(&path).unwrap(), decoded);
                let rows = if format == "csv" {
                    csv(&path)
                } else {
                    jsonl(&path)
                };
                if full {
                    assert_eq!(rows.len(), 24);
                    assert!(rows.iter().all(|r| r["Message"] != ""
                        && r["Details"]["RawSourceAvailable"] == true
                        && r["Details"]["TimePrecision"] == "7 fractional decimal digits"));
                    assert!(rows.iter().any(|r| r["Path"] == r".\PROGRA~1"));
                } else {
                    assert_eq!(rows.len(), 20);
                    assert!(rows.iter().any(|r| r["Details"]["ShortName"] == "PROGRA~1"));
                }
            }
        }
    }
    let out = dir.path().join("invalid.csv.gz");
    let args = [
        "-f",
        input.to_str().unwrap(),
        "--input-artifact",
        "mft",
        "-o",
        out.to_str().unwrap(),
    ];
    bad(invoke(&args, false), "Remove the .gz suffix");
    assert!(!out.exists());
}
