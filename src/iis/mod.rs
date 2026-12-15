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

mod sigma;
mod tables;
mod w3c;

use crate::cli::{AutoOutputType, CommonOptions};
use anyhow::{Context, Result, ensure};
use clap::{ArgGroup, Args};
use serde_json::{Map, Value, json};
use std::{
    fs::{self, File},
    io::BufReader,
    path::{Path, PathBuf},
};
use tables::Table;
use walkdir::WalkDir;

#[derive(Args, Debug, Default, Clone)]
pub struct ScanOptions {
    /// Scan IIS requests with the bundled webserver Sigma rules
    #[arg(long, help_heading = "IIS Sigma")]
    pub sigma: bool,
    /// Also load webserver rules from a YAML file or directory (enables the scan)
    #[arg(long, value_name = "PATH", help_heading = "IIS Sigma")]
    pub sigma_rules: Option<PathBuf>,
}

#[derive(Args, Debug, Clone)]
#[command(group(ArgGroup::new("iis-source").args(["file","directory"])))]
pub struct Options {
    /// IIS W3C or HTTPERR log (.log) with a #Fields header
    #[arg(short = 'f', long)]
    file: Option<PathBuf>,
    /// Recursively search for IIS W3C and HTTPERR logs
    #[arg(short = 'd', long)]
    directory: Option<PathBuf>,
    /// Windows ANSI code page for non-UTF-8 records
    #[arg(long, default_value_t = 1252)]
    code_page: u16,
    /// Evidence-relative host directory, supplied by auto-parse.
    #[arg(long, hide = true)]
    source_prefix: Option<PathBuf>,
    /// Results directory
    #[arg(
        short = 'o',
        long,
        required_unless_present = "rule_notices",
        requires = "iis-source"
    )]
    output: Option<PathBuf>,
    /// Print source credits and license texts for the built-in IIS rules
    #[arg(long, exclusive = true)]
    rule_notices: bool,
    /// Output format
    #[arg(short = 't', long, value_enum, default_value = "csv")]
    output_type: AutoOutputType,
    /// Replace existing IIS result tables
    #[arg(short = 'C', long)]
    clobber: bool,
    /// Computer name when absent from the W3C record
    #[arg(long)]
    computer: Option<String>,
    #[command(flatten)]
    scan: ScanOptions,
    #[command(flatten)]
    pub common: CommonOptions,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Service {
    Web,
    /// FTP, SMTP and NNTP sites write the same W3C format.
    Other,
}

fn site_service(name: &str) -> Option<Service> {
    for (prefix, service) in [
        ("W3SVC", Service::Web),
        ("FTPSVC", Service::Other),
        ("MSFTPSVC", Service::Other),
        ("SMTPSVC", Service::Other),
        ("NNTPSVC", Service::Other),
    ] {
        if let Some((kind, id)) = name.split_at_checked(prefix.len())
            && kind.eq_ignore_ascii_case(prefix)
            && id.bytes().all(|b| b.is_ascii_digit())
        {
            return Some(service);
        }
    }
    None
}

/// The nearest IIS site folder. A service name without an ID denotes its central log.
fn log_folder(path: &Path) -> Option<(&str, Service)> {
    path.ancestors()
        .skip(1)
        .filter_map(|p| p.file_name()?.to_str())
        .find_map(|name| Some((name, site_service(name)?)))
}
fn site(path: &Path) -> Option<&str> {
    log_folder(path)
        .filter(|(_, service)| *service == Service::Web)
        .map(|(name, _)| name)
}
pub(crate) fn in_non_web_folder(path: &Path) -> bool {
    log_folder(path).is_some_and(|(_, service)| service == Service::Other)
}
pub(crate) fn is_log_path(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
        return false;
    };
    if !has_log_suffix(name) {
        return false;
    }
    match log_folder(path) {
        Some((_, service)) => service == Service::Web,
        None => {
            // Standard HTTPERR logs may have a long preamble. The parser still
            // requires a supported #Fields declaration before reading any rows.
            let stem = &name.as_bytes()[..name.len() - 4];
            stem.split_at_checked(7).is_some_and(|(kind, n)| {
                kind.eq_ignore_ascii_case(b"httperr")
                    && !n.is_empty()
                    && n.iter().all(u8::is_ascii_digit)
            }) || name
                .get(..4)
                .is_some_and(|s| s.eq_ignore_ascii_case("u_ex"))
                || name.get(..2).is_some_and(|s| s.eq_ignore_ascii_case("ex"))
                    && name.as_bytes().get(2).is_some_and(u8::is_ascii_digit)
        }
    }
}

fn has_log_suffix(name: &str) -> bool {
    name.as_bytes()
        .last_chunk::<4>()
        .is_some_and(|s| s.eq_ignore_ascii_case(b".log"))
}

/// Discovery checks the layout only. A prefix can end before the first web request in a mixed log.
pub(crate) fn is_w3c_head(name: &str, head: &[u8]) -> bool {
    has_log_suffix(name)
        && head.split(|b| *b == b'\n').any(|line| {
            let line = line.strip_prefix(b"\xef\xbb\xbf").unwrap_or(line);
            line.strip_prefix(b"#Fields:").is_some_and(|fields| {
                // Non-ASCII custom field names can use the system ANSI encoding.
                let fields = encoding_rs::WINDOWS_1252
                    .decode_without_bom_handling(fields)
                    .0;
                !w3c::columns(&fields).is_empty()
            })
        })
}

pub(crate) fn is_directory_input(path: &Path) -> bool {
    use std::io::Read;
    let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
    if !has_log_suffix(name) {
        return false;
    }
    if is_log_path(path) {
        return true;
    }
    if in_non_web_folder(path) {
        return false;
    }
    let mut head = Vec::new();
    File::open(path)
        .and_then(|f| f.take(4096).read_to_end(&mut head))
        .is_ok()
        && is_w3c_head(name, &head)
}

// Keep distinct directory names distinct even when they contain invalid UTF-8.
// The same label identifies both the exported evidence and its correlation scope.
fn source_label(path: &Path) -> String {
    const MARKER: &str = "escaped:";
    match path.to_str() {
        Some(s) if !s.starts_with(MARKER) => s.replace(std::path::MAIN_SEPARATOR, "/"),
        _ => format!(
            "{MARKER}{}",
            path.as_os_str().as_encoded_bytes().escape_ascii()
        ),
    }
}

pub fn run(opts: &Options) -> Result<()> {
    if opts.rule_notices {
        print!(
            "{}",
            concat!(
                include_str!("../../THIRD_PARTY_NOTICES/iis/README.md"),
                "\n",
                include_str!("../../THIRD_PARTY_NOTICES/iis/sigmahq.txt"),
                "\n",
                include_str!("../../THIRD_PARTY_NOTICES/iis/bluefox.txt"),
                "\n",
                include_str!("../../THIRD_PARTY_NOTICES/iis/uniqu3.txt"),
                "\n",
                include_str!("../../THIRD_PARTY_NOTICES/iis/offseq.txt"),
                "\n",
                include_str!("../../THIRD_PARTY_NOTICES/iis/iis2heal.txt"),
                "\n"
            )
        );
        return Ok(());
    }
    let output = opts
        .output
        .as_deref()
        .context("Missing IIS output directory")?;
    let mut files = Vec::new();
    let root = if let Some(path) = &opts.directory {
        for item in WalkDir::new(path).sort_by_file_name() {
            let item =
                item.with_context(|| format!("Discovering IIS logs under {}", path.display()))?;
            if item.file_type().is_file() && is_directory_input(item.path()) {
                files.push(item.into_path());
            }
        }
        path.as_path()
    } else {
        let file = opts.file.as_ref().expect("clap requires one input");
        ensure!(
            file.extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("log")),
            "Expected an IIS W3C or HTTPERR .log file with a #Fields header"
        );
        files.push(file.clone());
        file.parent().unwrap_or(Path::new(""))
    };
    ensure!(
        !files.is_empty(),
        "No IIS W3C or HTTPERR log files were found"
    );
    let scan = opts.scan.sigma || opts.scan.sigma_rules.is_some();
    let rules = if scan {
        sigma::load(opts.scan.sigma_rules.as_deref())?
    } else {
        sigma::RuleSet::default()
    };
    let detections = rules.detections();
    let label = match opts.code_page {
        932 => "shift_jis".to_string(),
        936 => "gbk".into(),
        949 => "euc-kr".into(),
        950 => "big5".into(),
        65001 => "utf-8".into(),
        n => format!("windows-{n}"),
    };
    let encoding = encoding_rs::Encoding::for_label(label.as_bytes())
        .with_context(|| format!("Unsupported IIS code page {}", opts.code_page))?;
    if let Some(prefix) = &opts.source_prefix {
        ensure!(
            prefix.components().all(|c| matches!(
                c,
                std::path::Component::Normal(_) | std::path::Component::CurDir
            )),
            "IIS source prefix must be evidence-relative"
        );
    }
    fs::create_dir_all(output)?;
    // Refuse an explicitly named evidence file masquerading as an output table, even with -C.
    let alert_path = output.join(format!("IIS-SigmaAlerts.{}", opts.output_type.as_str()));
    if let Some(input) = &opts.file {
        let input = input.canonicalize()?;
        for dest in [
            &alert_path,
            &output.join(format!("IIS-Requests.{}", opts.output_type.as_str())),
        ] {
            ensure!(
                dest.canonicalize().ok().as_ref() != Some(&input),
                "Output would replace the input evidence file"
            );
        }
    }
    if !scan && alert_path.try_exists()? {
        ensure!(
            opts.clobber,
            "Existing Sigma alerts in {}; choose a new output directory or use -C",
            alert_path.display()
        );
        ensure!(
            fs::symlink_metadata(&alert_path)?.is_file(),
            "Previous alert table is not a regular file"
        );
    }
    let mut requests = Table::new(output, opts, false)?;
    let mut alerts = scan.then(|| Table::new(output, opts, true)).transpose()?;
    let mut stats = w3c::Stats::default();
    let mut hits = 0;
    let mut read_errors = 0;
    // Matches of rules that correlations refer to, and the alert columns of their requests.
    // Correlations are evaluated once every log has been read.
    let mut kept: Vec<sigma_rust::TimestampedEvent> = Vec::new();
    let mut kept_rows: Vec<Map<String, Value>> = Vec::new();
    let mut excluded = sigma::HttpErrorExclusions::default();
    for file in files {
        let relative = file.strip_prefix(root)?;
        let source = source_label(
            &opts
                .source_prefix
                .as_deref()
                .unwrap_or(Path::new(""))
                .join(relative),
        );
        // Directory discovery never selects these, so only an explicit -f file gets here.
        if in_non_web_folder(&file) {
            stats.non_web += 1;
            continue;
        }
        let input = match File::open(&file) {
            Ok(f) => f,
            Err(e) => {
                eprintln!("Could not read {source}: {e}");
                read_errors += 1;
                continue;
            }
        };
        let web_site = site(&file);
        let reader = BufReader::new(input);
        let parsed = w3c::parse(reader, encoding, web_site.is_some(), &mut stats, |r| {
            let mut row = Map::new();
            for (out, key) in [
                ("Site", "s-sitename"),
                ("ClientIP", "c-ip"),
                ("ServerIP", "s-ip"),
                ("Method", "cs-method"),
                ("URIStem", "cs-uri-stem"),
                ("URIQuery", "cs-uri-query"),
                ("Status", "sc-status"),
            ] {
                row.insert(out.into(), r.fields.get(key).cloned().unwrap_or_default());
            }
            r.add_log_fields(&mut row);
            if !r.is_http_error() && row["Site"].is_null() {
                row.insert("Site".into(), json!(web_site));
            }
            let comp = r
                .fields
                .get("s-computername")
                .and_then(Value::as_str)
                .or(opts.computer.as_deref());
            row.insert("Comp".into(), json!(comp));
            row.insert("Timestamp".into(), json!(r.timestamp()));
            row.insert("SourceFile".into(), json!(source));
            row.insert("SourceLine".into(), json!(r.line));
            if let Some(alerts) = &mut alerts {
                let event = r.event();
                // Every base-rule hit for this physical source line shares one
                // identity, even if another line has identical content and time.
                let mut request = None;
                for &(rule, d) in &detections {
                    if !rule.is_match(&event) {
                        continue;
                    }
                    // HTTP.sys errors can describe connections that never reached a site.
                    // Do not turn them into stages of an IIS request correlation.
                    if r.is_http_error() {
                        excluded.record(d);
                    } else if d.referenced
                        && let Some(timestamp) = r.datetime()
                    {
                        let id = *request.get_or_insert_with(|| {
                            kept_rows.push(row.clone());
                            kept_rows.len() - 1
                        });
                        let mut event = sigma::correlation_event(d, &event);
                        if d.correlation_fields.iter().any(|f| f == sigma::LOG_SCOPE)
                            && let Some(scope) = sigma::log_scope(&r, comp, web_site, relative)?
                        {
                            event.insert(sigma::LOG_SCOPE, scope);
                        }
                        event.insert(sigma::REQUEST_ID, id as i64);
                        kept.push(sigma_rust::TimestampedEvent {
                            event,
                            timestamp,
                            rule,
                        });
                    }
                    if d.standalone {
                        let mut hit = row.clone();
                        for (key, v) in [
                            ("RuleTitle", json!(rule.title)),
                            ("RuleID", json!(rule.id)),
                            ("Level", json!(d.level)),
                            ("RuleAuthor", json!(rule.author)),
                            ("RuleSource", json!(d.source)),
                        ] {
                            hit.insert(key.into(), v);
                        }
                        alerts.row(&hit)?;
                        hits += 1;
                    }
                }
            }
            for (out, key) in [
                ("ServerComputer", "s-computername"),
                ("HostHeader", "cs-host"),
                ("ServerPort", "s-port"),
                ("BytesSent", "sc-bytes"),
                ("BytesReceived", "cs-bytes"),
                ("Substatus", "sc-substatus"),
                ("Win32Status", "sc-win32-status"),
                ("User", "cs-username"),
                ("UserAgent", "cs-user-agent"),
                ("Referer", "cs-referer"),
                ("TimeTaken", "time-taken"),
            ] {
                row.insert(out.into(), r.fields.get(key).cloned().unwrap_or_default());
            }
            row.insert("Fields".into(), Value::Object(r.fields));
            requests.row(&row)
        });
        match parsed {
            Ok(true) => stats.files += 1,
            Ok(false) => {}
            Err(e) if e.is::<w3c::ReadFailure>() => {
                eprintln!("Could not read {source}: {e:#}");
                read_errors += 1;
            }
            Err(e) => return Err(e).with_context(|| format!("Writing results for {source}")),
        }
    }
    ensure!(
        read_errors == 0 || stats.files > 0 || stats.requests > 0 || stats.http_errors > 0,
        "Could not read {read_errors} IIS log(s)"
    );
    ensure!(
        stats.files > 0 || stats.requests > 0 || stats.http_errors > 0,
        "{}",
        if stats.non_web > 0 {
            // auto-parse reports "No ... were found" as a skipped task.
            "No IIS web logs were found; FTP, SMTP and NNTP logs are not supported"
        } else {
            "No supported IIS W3C logs or HTTPERR logs were found (expected a #Fields header)"
        }
    );
    if let Some(alerts) = &mut alerts {
        if let Some(warning) = excluded.warning() {
            eprintln!("Warning: {warning}");
        }
        // One alert per request that took part in a correlation, in request order.
        for (i, c) in rules
            .fired(&kept, |i| {
                kept_rows[i]["URIStem"].as_str().unwrap_or_default()
            })
            .context("Evaluating IIS correlations")?
        {
            let rule = &rules.correlations[c].rule;
            let mut hit = kept_rows[i].clone();
            for (key, v) in [
                ("RuleTitle", json!(rule.title)),
                ("RuleID", json!(rule.id)),
                ("Level", json!(rule.level)),
                ("RuleAuthor", json!(rule.author)),
                ("RuleSource", json!(rules.correlations[c].source)),
            ] {
                hit.insert(key.into(), v);
            }
            alerts.row(&hit)?;
            hits += 1;
        }
    }
    // Finish both temporary tables before replacing any previous result.
    requests.finish_writing()?;
    if let Some(alerts) = &mut alerts {
        alerts.finish_writing()?;
    }
    requests.publish(opts.clobber)?;
    if let Some(alerts) = alerts {
        alerts.publish(opts.clobber)?;
    } else if opts.clobber && alert_path.try_exists()? {
        fs::remove_file(alert_path)?;
    }
    let label = if stats.http_errors > 0 {
        "IIS and HTTPERR logs"
    } else {
        "IIS W3C logs"
    };
    println!("{label}: {}\nRequests: {}", stats.files, stats.requests);
    if stats.http_errors > 0 {
        println!("HTTPERR records: {}", stats.http_errors);
    }
    println!("Malformed rows skipped: {}", stats.rejected);
    if scan {
        println!("Sigma rules: {}\nRule matches: {hits}", rules.len());
    }
    println!("Results saved: {}", output.display());
    ensure!(
        read_errors == 0,
        "Could not finish reading {read_errors} IIS log(s); readable requests were retained"
    );
    Ok(())
}
