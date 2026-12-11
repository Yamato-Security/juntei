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
    /// IIS W3C access log (any filename)
    #[arg(short = 'f', long)]
    file: Option<PathBuf>,
    /// Recursively search for IIS site and central W3C log files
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
    Ftp,
}

/// The nearest IIS log folder: `W3SVC<id>` for a web site, and `FTPSVC<id>` (`MSFTPSVC<id>` in
/// IIS 6) for an FTP site. Without an ID, it holds the server's central log.
fn log_folder(path: &Path) -> Option<(&str, Service)> {
    path.ancestors()
        .skip(1)
        .filter_map(|p| p.file_name()?.to_str())
        .find_map(|s| {
            let lower = s.to_ascii_lowercase();
            let (service, id) = if let Some(id) = lower.strip_prefix("w3svc") {
                (Service::Web, id)
            } else {
                let ftp = lower.strip_prefix("ms").unwrap_or(&lower);
                (Service::Ftp, ftp.strip_prefix("ftpsvc")?)
            };
            id.bytes()
                .all(|b| b.is_ascii_digit())
                .then_some((s, service))
        })
}
fn site(path: &Path) -> Option<&str> {
    log_folder(path)
        .filter(|(_, service)| *service == Service::Web)
        .map(|(name, _)| name)
}
fn in_ftp_folder(path: &Path) -> bool {
    log_folder(path).is_some_and(|(_, service)| service == Service::Ftp)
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
            name.get(..4)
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

/// Match relocated W3C logs with a custom filename using the same bounded prefix as image staging.
/// The parser itself checks the prefix, so both accept the same field headers.
pub(crate) fn is_w3c_head(name: &str, head: &[u8]) -> bool {
    has_log_suffix(name)
        && w3c::parse(
            head,
            encoding_rs::WINDOWS_1252,
            &mut w3c::Stats::default(),
            |_| Ok(()),
        )
        .unwrap_or(false)
}

pub(crate) fn is_directory_input(path: &Path) -> bool {
    use std::io::Read;
    let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
    if !has_log_suffix(name) {
        return false;
    }
    match log_folder(path) {
        Some((_, Service::Web)) => return true,
        Some((_, Service::Ftp)) => return false,
        // FTP logs share the u_ex names, so outside a site folder only the header tells.
        None => {}
    }
    let mut head = Vec::new();
    File::open(path)
        .and_then(|f| f.take(4096).read_to_end(&mut head))
        .is_ok()
        && is_w3c_head(name, &head)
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
        files.push(file.clone());
        file.parent().unwrap_or(Path::new(""))
    };
    ensure!(!files.is_empty(), "No IIS W3C log files were found");
    let scan = opts.scan.sigma || opts.scan.sigma_rules.is_some();
    let rules = if scan {
        sigma::load(opts.scan.sigma_rules.as_deref())?
    } else {
        Vec::new()
    };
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
    for file in files {
        let relative = file.strip_prefix(root)?;
        let source = opts
            .source_prefix
            .as_deref()
            .unwrap_or(Path::new(""))
            .join(relative)
            .to_string_lossy()
            .replace(std::path::MAIN_SEPARATOR, "/");
        // Directory discovery never selects these, so only an explicit -f file gets here.
        if in_ftp_folder(&file) {
            stats.ftp += 1;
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
        let parsed = w3c::parse(BufReader::new(input), encoding, &mut stats, |r| {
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
            if row["Site"].is_null() {
                row.insert("Site".into(), json!(site(&file)));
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
                for d in &rules {
                    if d.rule.is_match(&event) {
                        let mut hit = row.clone();
                        for (key, v) in [
                            ("RuleTitle", json!(d.rule.title)),
                            ("RuleID", json!(d.rule.id)),
                            ("Level", json!(d.level)),
                            ("RuleAuthor", json!(d.rule.author)),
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
        read_errors == 0 || stats.files > 0 || stats.requests > 0,
        "Could not read {read_errors} IIS log(s)"
    );
    ensure!(
        stats.files > 0 || stats.requests > 0,
        "{}",
        if stats.ftp > 0 {
            // auto-parse reports "No ... were found" as a skipped task.
            "No IIS web logs were found; FTP logs are not supported"
        } else {
            "No supported IIS W3C logs were found (expected a #Fields header with cs-uri-stem)"
        }
    );
    requests.finish(opts.clobber)?;
    if let Some(alerts) = alerts {
        alerts.finish(opts.clobber)?;
    } else if opts.clobber && alert_path.try_exists()? {
        fs::remove_file(alert_path)?;
    }
    println!(
        "IIS W3C logs: {}\nRequests: {}\nMalformed rows skipped: {}",
        stats.files, stats.requests, stats.rejected
    );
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
