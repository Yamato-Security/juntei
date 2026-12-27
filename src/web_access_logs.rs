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

//! `parse-file web-access-logs`: the access logs of Apache httpd (including XAMPP), Nginx and
//! Apache Tomcat in the Common and Combined Log Formats, read into the request model of
//! `parse-file iis` and optionally scanned with the bundled webserver Sigma rules that are not
//! IIS-only.
//!
//! A line is `[vhost[:port]] host ident user [time] "request" status bytes`, optionally followed
//! by `"referer" "user-agent"` (combined) and further fields. Apache's `common`, `combined`,
//! `vhost_common` and Debian's `vhost_combined`, Nginx's predefined `combined` and Tomcat's
//! AccessLogValve `common` and `combined` patterns all have this shape. Each time carries the
//! server's UTC offset, which is kept and converted to UTC.
//!
//! The servers escape a quote, a backslash and bytes that are not printable ASCII in the logged
//! values: Apache and Tomcat write `\"` and `\\`, Nginx `\x22` and `\x5C`; Apache and Nginx write
//! other bytes as `\xhh`, Tomcat as `\u00hh`; Apache and Tomcat write some control characters as
//! `\n`, `\t` and so on. The value columns hold the decoded text: escaped bytes that form UTF-8
//! become characters, and control characters and bytes that are not UTF-8 are written as `\xhh`.
//! `Raw` keeps the line as logged.

use crate::cli::{AutoOutputType, CommonOptions};
use crate::iis::{scan::Scan, sigma, tables::Table, w3c};
use anyhow::{Context, Result, ensure};
use chrono::{DateTime, FixedOffset, NaiveDate, SecondsFormat, TimeZone, Utc};
use clap::{ArgGroup, Args};
use serde_json::{Map, Value, json};
use sigma_rust::Event;
use std::{
    borrow::Cow,
    fs::{self, File},
    io::{self, BufRead, BufReader, Read},
    net::IpAddr,
    path::{Path, PathBuf},
};
use walkdir::WalkDir;

#[derive(Args, Debug, Clone)]
#[command(group(ArgGroup::new("web-source").args(["directory", "file"])))]
pub struct Options {
    /// Directory to search recursively for access logs (recognized by their content)
    #[arg(help_heading = Some("Input"), short = 'd', long, value_name = "DIR", display_order = 100)]
    directory: Option<PathBuf>,

    /// File path to one access log (plain text or gzip)
    #[arg(help_heading = Some("Input"), short = 'f', long = "file", value_name = "FILE", display_order = 101)]
    file: Option<PathBuf>,

    /// Computer name for the Comp column
    #[arg(help_heading = Some("Input"), long, value_name = "NAME", display_order = 102)]
    computer: Option<String>,

    /// Evidence-relative host directory, supplied by auto-parse.
    #[arg(long, hide = true)]
    source_prefix: Option<PathBuf>,

    /// Directory to save WebAccessLogs-Requests and WebAccessLogs-SigmaAlerts in
    #[arg(
        help_heading = Some("Output"),
        short = 'o',
        long,
        value_name = "DIR",
        required_unless_present = "rule_notices",
        requires = "web-source",
        display_order = 300
    )]
    output: Option<PathBuf>,

    /// Output type: csv (default), json, jsonl
    #[arg(help_heading = Some("Output"), short = 't', long = "output-type", value_name = "TYPE", value_enum, default_value_t = AutoOutputType::Csv, hide_possible_values = true, hide_default_value = true, display_order = 301)]
    output_type: AutoOutputType,

    /// Replace existing result tables
    #[arg(help_heading = Some("Output"), short = 'C', long, display_order = 302)]
    clobber: bool,

    /// Scan the requests with the bundled webserver Sigma rules that are not IIS-only
    #[arg(help_heading = Some("Sigma"), long, display_order = 350)]
    sigma: bool,

    /// Also load webserver rules from a YAML file or directory (enables the scan)
    #[arg(help_heading = Some("Sigma"), long, value_name = "PATH", display_order = 351)]
    sigma_rules: Option<PathBuf>,

    /// Print source credits and license texts for the bundled rules
    #[arg(help_heading = Some("Sigma"), long, exclusive = true, display_order = 352)]
    rule_notices: bool,

    #[command(flatten)]
    pub common: CommonOptions,
}

const REQUEST: &[&str] = &[
    "Comp",
    "Timestamp",
    "TimeZoneOffset",
    "SourceFile",
    "SourceLine",
    "Server",
    "Site",
    "ClientIP",
    "Method",
    "URIStem",
    "URIQuery",
    "Status",
    "ServerPort",
    "BytesSent",
    "User",
    "Ident",
    "UserAgent",
    "Referer",
    "HTTPVersion",
    "RequestLine",
    "LogFormat",
    "ExtraFields",
    "Problems",
    "Raw",
];

const ALERT: &[&str] = &[
    "Comp",
    "Timestamp",
    "TimeZoneOffset",
    "SourceFile",
    "SourceLine",
    "Server",
    "Site",
    "ClientIP",
    "Method",
    "URIStem",
    "URIQuery",
    "Status",
    "RuleTitle",
    "RuleID",
    "Level",
    "RuleAuthor",
    "RuleSource",
];

/// The access log servers. A log's server comes from its file or folder name.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Server {
    Apache,
    Nginx,
    Tomcat,
}

impl Server {
    fn name(self) -> &'static str {
        match self {
            Server::Apache => "Apache",
            Server::Nginx => "Nginx",
            Server::Tomcat => "Tomcat",
        }
    }

    /// The name a Sigma logsource gives the server (see [`sigma::ACCESS_SERVERS`]).
    fn sigma(self) -> &'static str {
        match self {
            Server::Apache => "apache",
            Server::Nginx => "nginx",
            Server::Tomcat => "tomcat",
        }
    }
}

/// A file name that names its server: `nginx-access.log`, or Tomcat's AccessLogValve
/// `<prefix>_access_log[.<date>].txt`.
fn server_of_name(name: &str) -> Option<Server> {
    let name = name.to_ascii_lowercase();
    let name = name.strip_suffix(".gz").unwrap_or(&name);
    if name.contains("tomcat") || name.contains("_access_log") && name.ends_with(".txt") {
        Some(Server::Tomcat)
    } else if name.contains("nginx") {
        Some(Server::Nginx)
    } else if name.contains("apache") || name.contains("httpd") {
        Some(Server::Apache)
    } else {
        None
    }
}

/// An install or log folder: `nginx-1.27.3`, `Apache24`, `Apache2.4`, `xampp\apache`,
/// `apache-tomcat-10.1.34`, `Tomcat 10.1`, `wamp64`, `/var/log/httpd`.
fn server_of_folder(name: &str) -> Option<Server> {
    let name = name.to_ascii_lowercase();
    if name.starts_with("tomcat") || name.starts_with("apache-tomcat") {
        Some(Server::Tomcat)
    } else if name.starts_with("nginx") {
        Some(Server::Nginx)
    } else if (name.starts_with("apache") && name != "apache software foundation")
        || name.starts_with("httpd")
        || name.starts_with("wamp")
    {
        Some(Server::Apache)
    } else {
        None
    }
}

/// The server that wrote a log: its file name, or else the nearest of the four folders above
/// it that names a server (`Tomcat 10.1\logs`, `xampp\apache\logs`, `/var/log/nginx`).
fn server_of(path: &Path) -> Option<Server> {
    path.file_name()
        .and_then(|n| n.to_str())
        .and_then(server_of_name)
        .or_else(|| {
            path.ancestors()
                .skip(1)
                .take(4)
                .filter_map(|p| p.file_name()?.to_str())
                .find_map(server_of_folder)
        })
}

/// A name worth reading to see whether the file is an access log, plain or gzip: a `.log` file
/// and its rotated copies (`access.log.1`, `error.log.2026-12-26`), or a file with `access` in
/// its name that has no extension, a `.txt` extension or a rotation number or date
/// (`access_log`, `ssl_access_log-20261226`, `localhost_access_log.2026-12-26.txt`).
fn candidate_name(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    let name = name.strip_suffix(".gz").unwrap_or(&name);
    if name.ends_with(".log")
        || name.contains(".log.")
        || name.rsplit_once(".log-").is_some_and(|(_, suffix)| {
            suffix.starts_with(|c: char| c.is_ascii_digit())
                && suffix
                    .bytes()
                    .all(|b| b.is_ascii_digit() || matches!(b, b'-' | b'_'))
        })
    {
        return true;
    }
    name.contains("access")
        && name.rsplit_once('.').is_none_or(|(_, extension)| {
            extension == "txt"
                || extension
                    .bytes()
                    .all(|b| b.is_ascii_digit() || b == b'-' || b == b'_')
        })
}

/// Disk images: access logs by name in the server folders, so that a log whose first line does
/// not fit in the inspected head (or a compressed copy) is still copied.
pub(crate) fn is_log_path(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|name| candidate_name(name) && name.to_ascii_lowercase().contains("access"))
        && server_of(path).is_some()
}

/// Whether the start of a file is an access log: at least one of its first complete lines is an
/// access log line, and no fewer than half of them are. A gzip head is decompressed as far as it
/// goes. `whole`: the head is the whole file, so its last line is complete too.
pub(crate) fn is_log_head(name: &str, head: &[u8], whole: bool) -> bool {
    if !candidate_name(name) {
        return false;
    }
    let mut text;
    let mut data = head;
    let mut complete = whole;
    if head.starts_with(&[0x1f, 0x8b]) {
        text = Vec::new();
        let mut decoder = flate2::read::MultiGzDecoder::new(head).take(64 * 1024);
        // A head cut off inside the stream ends with an error after its readable start.
        let finished = decoder.read_to_end(&mut text).is_ok();
        data = &text;
        complete = whole && finished && data.len() < 64 * 1024;
    }
    let data = data.strip_prefix(b"\xef\xbb\xbf").unwrap_or(data);
    let mut lines: Vec<&[u8]> = data.split(|b| *b == b'\n').collect();
    if !complete && let Some(partial) = lines.pop() {
        // A long first request can occupy the entire probe (including a gzip prefix).
        // Require a client, ident, user, a valid timestamp and the opening request quote.
        // The parser checks the full line before accepting the file.
        if partial.len() >= 4096 && lines.iter().all(|l| l.trim_ascii().is_empty()) {
            let (line, _) = line_text(partial);
            return find_time(&line).is_some_and(|(start, end)| {
                line[..start].split_ascii_whitespace().count() >= 3
                    && parse_time(&line[start + 2..end - 1]).is_ok()
                    && line[end..].starts_with(" \"")
            });
        }
    }
    let mut total = 0;
    let mut parsed = 0;
    for line in lines
        .into_iter()
        .filter(|l| !l.is_empty() && l != b"\r")
        .take(16)
    {
        total += 1;
        let (text, _) = line_text(line);
        if parse_line(text.trim_end_matches('\r'), Prefix::default()).is_ok() {
            parsed += 1;
        }
    }
    parsed > 0 && parsed * 2 >= total
}

/// Directory input and `auto-parse`: a candidate name whose content is an access log.
pub(crate) fn is_directory_input(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    if !candidate_name(name) {
        return false;
    }
    const HEAD: u64 = 16 * 1024;
    let mut head = Vec::new();
    File::open(path)
        .and_then(|f| f.take(HEAD + 1).read_to_end(&mut head))
        .is_ok()
        && {
            let whole = head.len() as u64 <= HEAD;
            head.truncate(HEAD as usize);
            is_log_head(name, &head, whole)
        }
}

/// Lines are bytes. Valid UTF-8 is kept as it is; each byte that is not UTF-8 is written `\xhh`
/// (the second value tells whether that happened).
fn line_text(line: &[u8]) -> (Cow<'_, str>, bool) {
    match std::str::from_utf8(line) {
        Ok(s) => (Cow::Borrowed(s), false),
        Err(_) => {
            let mut out = String::with_capacity(line.len() + 16);
            for chunk in line.utf8_chunks() {
                out.push_str(chunk.valid());
                for b in chunk.invalid() {
                    out.push_str(&format!("\\x{b:02x}"));
                }
            }
            (Cow::Owned(out), true)
        }
    }
}

fn hex(bytes: &[u8]) -> Option<u32> {
    bytes
        .iter()
        .try_fold(0, |v, b| char::from(*b).to_digit(16).map(|n| v * 16 + n))
}

/// Decode the escapes the servers write (`\"`, `\\`, `\xhh`, Tomcat's `\u00hh`, `\n`, `\r`,
/// `\t`, `\b`, `\v`, `\f`). The bytes are then read as UTF-8. Control characters and bytes that
/// are not UTF-8 are written `\xhh`. An unknown escape is kept as it is.
fn unescape(s: &str) -> String {
    if !s.contains('\\') && !s.chars().any(char::is_control) {
        return s.to_owned();
    }
    let b = s.as_bytes();
    let mut bytes = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\'
            && let Some(&next) = b.get(i + 1)
        {
            let simple = match next {
                b'\\' => Some(b'\\'),
                b'"' => Some(b'"'),
                b'n' => Some(b'\n'),
                b'r' => Some(b'\r'),
                b't' => Some(b'\t'),
                b'b' => Some(0x08),
                b'v' => Some(0x0b),
                b'f' => Some(0x0c),
                _ => None,
            };
            if let Some(byte) = simple {
                bytes.push(byte);
                i += 2;
                continue;
            }
            if next == b'x'
                && let Some(v) = b.get(i + 2..i + 4).and_then(hex)
            {
                bytes.push(v as u8);
                i += 4;
                continue;
            }
            // Tomcat reads request bytes as ISO-8859-1, so `\u00hh` is one byte. Other
            // characters are UTF-16 code units, a surrogate pair for those beyond U+FFFF.
            if next == b'u'
                && let Some(v) = b.get(i + 2..i + 6).and_then(hex)
            {
                let low = (0xd800..0xdc00)
                    .contains(&v)
                    .then(|| b.get(i + 6..i + 8).filter(|e| *e == b"\\u"))
                    .flatten()
                    .and_then(|_| b.get(i + 8..i + 12).and_then(hex))
                    .filter(|low| (0xdc00..0xe000).contains(low));
                if let Ok(byte) = u8::try_from(v) {
                    bytes.push(byte);
                } else if let Some(low) = low {
                    let c = char::from_u32(0x10000 + ((v - 0xd800) << 10) + (low - 0xdc00))
                        .expect("a surrogate pair is a character");
                    bytes.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes());
                    i += 12;
                    continue;
                } else if let Some(c) = char::from_u32(v) {
                    bytes.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes());
                } else {
                    // A lone surrogate is kept as written.
                    bytes.extend_from_slice(&b[i..i + 6]);
                }
                i += 6;
                continue;
            }
        }
        bytes.push(b[i]);
        i += 1;
    }
    let mut out = String::with_capacity(bytes.len());
    for chunk in bytes.utf8_chunks() {
        for c in chunk.valid().chars() {
            if c.is_control() {
                for b in c.encode_utf8(&mut [0; 4]).bytes() {
                    out.push_str(&format!("\\x{b:02x}"));
                }
            } else {
                out.push(c);
            }
        }
        for b in chunk.invalid() {
            out.push_str(&format!("\\x{b:02x}"));
        }
    }
    out
}

/// The length of a Common Log Format time, `dd/Mon/yyyy:HH:MM:SS[.fraction] ±hhmm`, at the start
/// of `s`, by its shape only.
fn time_len(s: &[u8]) -> Option<usize> {
    let digit = |i: usize| s.get(i).is_some_and(u8::is_ascii_digit);
    let at = |i: usize, c: u8| s.get(i) == Some(&c);
    let shape = digit(0)
        && digit(1)
        && at(2, b'/')
        && (3..6).all(|i| s.get(i).is_some_and(u8::is_ascii_alphabetic))
        && at(6, b'/')
        && (7..11).all(digit)
        && at(11, b':')
        && digit(12)
        && digit(13)
        && at(14, b':')
        && digit(15)
        && digit(16)
        && at(17, b':')
        && digit(18)
        && digit(19);
    if !shape {
        return None;
    }
    let mut i = 20;
    if at(i, b'.') {
        let digits = s[i + 1..].iter().take_while(|b| b.is_ascii_digit()).count();
        if !(1..=9).contains(&digits) {
            return None;
        }
        i += 1 + digits;
    }
    (at(i, b' ') && matches!(s.get(i + 1), Some(b'+' | b'-')) && (i + 2..i + 6).all(digit))
        .then_some(i + 6)
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Time {
    utc: DateTime<Utc>,
    offset: FixedOffset,
}

fn number(s: &str) -> u32 {
    s.bytes().fold(0, |v, b| v * 10 + u32::from(b - b'0'))
}

/// A time whose shape [`time_len`] accepted.
fn parse_time(s: &str) -> Result<Time, String> {
    const MONTHS: [&str; 12] = [
        "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
    ];
    let invalid = || format!("Invalid time [{s}]");
    let month = MONTHS
        .iter()
        .position(|m| s[3..6].eq_ignore_ascii_case(m))
        .ok_or_else(invalid)?;
    let (seconds, offset) = s[18..].split_once(' ').ok_or_else(invalid)?;
    let (seconds, fraction) = seconds.split_once('.').unwrap_or((seconds, ""));
    let nanos = if fraction.is_empty() {
        0
    } else {
        number(fraction) * 10u32.pow(9 - fraction.len() as u32)
    };
    let date = NaiveDate::from_ymd_opt(number(&s[7..11]) as i32, month as u32 + 1, number(&s[..2]))
        .ok_or_else(invalid)?;
    let local = date
        .and_hms_nano_opt(
            number(&s[12..14]),
            number(&s[15..17]),
            number(seconds),
            nanos,
        )
        .ok_or_else(invalid)?;
    let (hours, minutes) = (number(&offset[1..3]), number(&offset[3..5]));
    if hours > 23 || minutes > 59 {
        return Err(invalid());
    }
    let seconds = (hours * 3600 + minutes * 60) as i32;
    let offset = if offset.starts_with('-') {
        FixedOffset::west_opt(seconds)
    } else {
        FixedOffset::east_opt(seconds)
    }
    .ok_or_else(invalid)?;
    let time = offset
        .from_local_datetime(&local)
        .single()
        .ok_or_else(invalid)?;
    Ok(Time {
        utc: time.with_timezone(&Utc),
        offset,
    })
}

/// `±hh:mm`.
fn offset_text(offset: FixedOffset) -> String {
    let seconds = offset.local_minus_utc();
    let sign = if seconds < 0 { '-' } else { '+' };
    let minutes = seconds.unsigned_abs() / 60;
    format!("{sign}{:02}:{:02}", minutes / 60, minutes % 60)
}

/// The text of a quoted value and the rest after its closing quote. `s` starts after the
/// opening quote. A backslash escapes the next character.
fn quoted(s: &str) -> Option<(&str, &str)> {
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'\\' => i += 2,
            b'"' => return Some((&s[..i], &s[i + 1..])),
            _ => i += 1,
        }
    }
    None
}

fn is_status(s: &str) -> bool {
    s == "-" || s.len() == 3 && s.bytes().all(|b| b.is_ascii_digit())
}

fn is_bytes(s: &str) -> bool {
    s == "-" || !s.is_empty() && s.len() <= 20 && s.bytes().all(|b| b.is_ascii_digit())
}

/// ` <status> <bytes>` at the start of `rest`, and what follows a space after them.
fn status_bytes(rest: &str) -> Option<(&str, &str, &str)> {
    let rest = rest.strip_prefix(' ')?;
    let (status, rest) = rest.split_once(' ')?;
    let (bytes, tail) = rest.split_once(' ').unwrap_or((rest, ""));
    (is_status(status) && is_bytes(bytes)).then_some((status, bytes, tail))
}

/// The fields after the response size: quoted values and words, one space apart.
fn tail_fields(mut tail: &str) -> Result<Vec<(&str, bool)>, String> {
    let mut fields = Vec::new();
    while !tail.is_empty() {
        let (field, rest) = if let Some(open) = tail.strip_prefix('"') {
            let (value, rest) = quoted(open).ok_or("A quoted field has no closing quote")?;
            ((value, true), rest)
        } else {
            let end = tail.find(' ').unwrap_or(tail.len());
            ((&tail[..end], false), &tail[end..])
        };
        fields.push(field);
        tail = match rest.strip_prefix(' ') {
            Some(rest) => rest,
            None if rest.is_empty() => rest,
            None => return Err("A quoted field is followed by more text".into()),
        };
    }
    Ok(fields)
}

/// How many fields come before the client: none, or the virtual host (`%v` or `%v:%p`).
/// The value for a file comes from its first lines ([`Prefix::vote`]); a line whose own
/// fields decide it uses its own.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
struct Prefix {
    vhost: bool,
}

fn is_ip(s: &str) -> bool {
    s.parse::<IpAddr>().is_ok()
}

/// `name:port`, as Debian's `vhost_combined` writes the virtual host.
fn is_host_port(s: &str) -> bool {
    s.rsplit_once(':').is_some_and(|(name, port)| {
        !name.is_empty() && !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit())
    })
}

impl Prefix {
    /// Whether the words before the time start with a virtual host, when they say so.
    /// Three words are `host ident user`. With more, a virtual host is followed by a client
    /// address, or written as `name:port`; a client address first means a user name with
    /// spaces. Otherwise the ident field, almost always `-`, tells which word is the client.
    fn decide(words: &[&str]) -> Option<bool> {
        if words.len() <= 3 {
            return Some(false);
        }
        if is_ip(words[1]) {
            Some(true)
        } else if is_ip(words[0]) {
            Some(false)
        } else if is_host_port(words[0]) || (words[2] == "-" && words[1] != "-") {
            Some(true)
        } else if words[1] == "-" && words[2] != "-" {
            Some(false)
        } else {
            None
        }
    }

    /// The prefix of a file from its first lines, by majority.
    fn vote<'a>(lines: impl Iterator<Item = &'a str>) -> Prefix {
        let (mut vhost, mut plain) = (0, 0);
        for line in lines {
            if let Some((start, _)) = find_time(line) {
                match Prefix::decide(&line[..start].split(' ').collect::<Vec<_>>()) {
                    Some(true) => vhost += 1,
                    Some(false) => plain += 1,
                    None => {}
                }
            }
        }
        Prefix {
            vhost: vhost > plain,
        }
    }
}

/// The start of ` [time]` and the end of `]`.
fn find_time(line: &str) -> Option<(usize, usize)> {
    line.match_indices(" [").find_map(|(i, _)| {
        let len = time_len(&line.as_bytes()[i + 2..])?;
        (line.as_bytes().get(i + 2 + len) == Some(&b']')).then_some((i, i + 3 + len))
    })
}

/// One access log line, its values still escaped as logged.
#[derive(Debug, PartialEq)]
struct Line<'a> {
    vhost: Option<&'a str>,
    host: &'a str,
    ident: &'a str,
    user: &'a str,
    time: Time,
    request: &'a str,
    status: &'a str,
    bytes: &'a str,
    referer: Option<&'a str>,
    agent: Option<&'a str>,
    extras: Vec<&'a str>,
    problems: Vec<String>,
}

/// Read a line (without its line break), or say why it is not an access log line.
fn parse_line(line: &str, file: Prefix) -> Result<Line<'_>, String> {
    let (start, end) = find_time(line).ok_or("No [day/month/year:time offset] field")?;
    let time = parse_time(&line[start + 2..end - 1])?;
    let words: Vec<&str> = line[..start].split(' ').collect();
    let vhost = Prefix::decide(&words).unwrap_or(file.vhost);
    let first = usize::from(vhost);
    if words.len() < first + 3 || words[first..first + 2].iter().any(|w| w.is_empty()) {
        return Err("Too few fields before the time".into());
    }
    // A user name can contain spaces. Keep it as logged.
    let user_start = words[..first + 2]
        .iter()
        .map(|w| w.len() + 1)
        .sum::<usize>();
    let user = &line[user_start..start];
    if user.is_empty() {
        return Err("No user field before the time".into());
    }
    let after = line[end..]
        .strip_prefix(" \"")
        .ok_or("No quoted request after the time")?;
    let mut problems = Vec::new();
    let strict = quoted(after).and_then(|(request, rest)| {
        let (status, bytes, tail) = status_bytes(rest)?;
        Some((request, status, bytes, tail))
    });
    // A request line logged without escaping (old servers, custom formats) can contain quotes:
    // the request ends at the first quote that the status and size follow.
    let (request, status, bytes, tail) = match strict {
        Some(fields) => fields,
        None => {
            let fields = after
                .match_indices('"')
                .find_map(|(i, _)| {
                    let (status, bytes, tail) = status_bytes(&after[i + 1..])?;
                    Some((&after[..i], status, bytes, tail))
                })
                .ok_or("No status and response size after the request")?;
            problems.push("The request line contains a quote that is not escaped".to_owned());
            fields
        }
    };
    let (mut referer, mut agent, mut extras) = (None, None, Vec::new());
    match tail_fields(tail) {
        Ok(fields) => {
            // Combined: the referer and user agent are the first two fields, both quoted.
            let combined = matches!(fields.as_slice(), [(_, true), (_, true), ..]);
            let mut fields = fields.into_iter().map(|(value, _)| value);
            if combined {
                referer = fields.next();
                agent = fields.next();
            }
            extras.extend(fields);
        }
        Err(problem) => {
            problems.push(format!(
                "{problem}; the fields after the response size are kept as one value"
            ));
            extras.push(tail);
        }
    }
    Ok(Line {
        vhost: vhost.then_some(words[0]),
        host: words[first],
        ident: words[first + 1],
        user,
        time,
        request,
        status,
        bytes,
        referer,
        agent,
        extras,
        problems,
    })
}

/// RFC 9110 token characters.
fn is_method(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b))
}

/// `METHOD target HTTP/x`, `METHOD target` (HTTP/0.9) or a line that is neither, such as `-`
/// for a connection that sent no request, or the bytes of a TLS handshake.
fn split_request(r: &str) -> Option<(&str, &str, Option<&str>)> {
    let (method, rest) = r.split_once(' ')?;
    if !is_method(method) {
        return None;
    }
    match rest.rsplit_once(' ') {
        Some((target, version)) if version.starts_with("HTTP/") => {
            Some((method, target, Some(version)))
        }
        _ => Some((method, rest, None)),
    }
}

/// The CLF "no value" dash.
fn value(s: &str) -> Option<String> {
    (s != "-").then(|| unescape(s))
}

/// A request in the row model of `parse-file iis`.
struct Request {
    site: Option<String>,
    port: Option<String>,
    client: Option<String>,
    ident: Option<String>,
    user: Option<String>,
    method: Option<String>,
    stem: Option<String>,
    query: Option<String>,
    version: Option<String>,
    request_line: Option<String>,
    status: Option<String>,
    bytes: Option<String>,
    referer: Option<String>,
    agent: Option<String>,
    extras: Vec<String>,
    format: &'static str,
}

impl Request {
    fn new(line: &Line<'_>) -> Self {
        let (site, port) = match line.vhost {
            Some(v) if is_host_port(v) && !is_ip(v) => {
                let (name, port) = v.rsplit_once(':').expect("host and port");
                (value(name), Some(port.to_owned()))
            }
            Some(v) => (value(v), None),
            None => (None, None),
        };
        let request_line = value(line.request);
        let mut method = None;
        let mut stem = None;
        let mut query = None;
        let mut version = None;
        if let Some((m, target, v)) = request_line.as_deref().and_then(split_request) {
            method = Some(m.to_owned());
            version = v.map(str::to_owned);
            // Tomcat writes `-` for a request target it refused.
            if target != "-" {
                let (s, q) = target.split_once('?').unwrap_or((target, ""));
                stem = Some(s.to_owned());
                query = (!q.is_empty()).then(|| q.to_owned());
            }
        }
        let combined = line.agent.is_some();
        Request {
            site,
            port,
            client: value(line.host),
            ident: value(line.ident),
            user: value(line.user),
            method,
            stem,
            query,
            version,
            request_line,
            status: value(line.status),
            bytes: value(line.bytes),
            referer: line.referer.and_then(value),
            agent: line.agent.and_then(value),
            extras: line.extras.iter().map(|e| unescape(e)).collect(),
            format: match (line.vhost.is_some(), combined) {
                (false, false) => "common",
                (false, true) => "combined",
                (true, false) => "vhost_common",
                (true, true) => "vhost_combined",
            },
        }
    }

    /// The fields the webserver rules read, named as in IIS W3C logs, with the views that the
    /// IIS scanner derives. A logged dash is a Sigma null; a field the format lacks is absent.
    fn event(&self, raw: &str, combined: bool) -> Event {
        let mut event = Event::new();
        let mut put = |key: &str, v: &Option<String>| match v {
            Some(s) => event.insert(key, s.as_str()),
            None => event.insert(key, None),
        };
        put("c-ip", &self.client);
        put("cs-username", &self.user);
        put("sc-bytes", &self.bytes);
        if combined {
            put("cs-referer", &self.referer);
            put("cs-user-agent", &self.agent);
        }
        if self.site.is_some() {
            put("s-sitename", &self.site);
        }
        w3c::add_header_aliases(&mut event);
        match self.status.as_deref().map(str::parse::<i64>) {
            Some(Ok(n)) => event.insert("sc-status", n),
            Some(Err(_)) => event.insert("sc-status", self.status.as_deref().unwrap_or_default()),
            None => event.insert("sc-status", None),
        }
        if let Some(Ok(port)) = self.port.as_deref().map(str::parse::<i64>) {
            event.insert("s-port", port);
        }
        event.insert("IISRawRequest", raw);
        if self.user.is_none() {
            event.insert("IISUsernameDash", true);
        }
        let Some(method) = &self.method else {
            return event;
        };
        event.insert("cs-method", method.as_str());
        if let Some(version) = &self.version {
            event.insert("cs-version", version.as_str());
        }
        let Some(stem) = &self.stem else {
            return event;
        };
        event.insert("cs-uri-stem", stem.as_str());
        match &self.query {
            Some(query) => {
                event.insert("cs-uri-query", query.as_str());
                w3c::add_uri_views(&mut event, format!("{stem}?{query}"));
            }
            None => {
                event.insert("cs-uri-query", None);
                w3c::add_uri_views(&mut event, stem.clone());
            }
        }
        w3c::add_path_views(&mut event, stem, false);
        event
    }

    fn insert(&self, row: &mut Map<String, Value>, keys: &[&str]) {
        for &key in keys {
            let v = match key {
                "Site" => &self.site,
                "ServerPort" => &self.port,
                "ClientIP" => &self.client,
                "Method" => &self.method,
                "URIStem" => &self.stem,
                "URIQuery" => &self.query,
                "Status" => &self.status,
                "BytesSent" => &self.bytes,
                "User" => &self.user,
                "Ident" => &self.ident,
                "UserAgent" => &self.agent,
                "Referer" => &self.referer,
                "HTTPVersion" => &self.version,
                "RequestLine" => &self.request_line,
                _ => unreachable!("request column {key}"),
            };
            row.insert(key.into(), json!(v));
        }
    }
}

/// Requests that a correlation groups by [`sigma::LOG_SCOPE`] belong together when they are on
/// the same computer, server and virtual host. Without a virtual host, the log folder stands
/// for the site, so rotated files in one folder stay together.
fn log_scope(
    computer: Option<&str>,
    server: Option<Server>,
    request: &Request,
    relative: &Path,
) -> Result<Option<String>> {
    let folder = request
        .site
        .is_none()
        .then(|| crate::iis::source_label(relative.parent().unwrap_or(Path::new(""))));
    Ok(Some(serde_json::to_string(&(
        computer.map(str::to_ascii_lowercase),
        server.map(Server::sigma),
        request.site.as_deref().map(str::to_ascii_lowercase),
        &request.port,
        folder,
    ))?))
}

fn open_log(path: &Path) -> io::Result<Box<dyn BufRead>> {
    let mut file = BufReader::new(File::open(path)?);
    Ok(if file.fill_buf()?.starts_with(&[0x1f, 0x8b]) {
        Box::new(BufReader::new(flate2::read::MultiGzDecoder::new(file)))
    } else {
        Box::new(file)
    })
}

#[derive(Default)]
struct Stats {
    files: usize,
    servers: [usize; 4],
    requests: usize,
    unparsed: usize,
    not_logs: usize,
    read_errors: usize,
}

/// The first lines of a file decide its virtual host prefix. Keep at most this many lines and
/// bytes before the rows are written.
const LOOKAHEAD_LINES: usize = 64;
const LOOKAHEAD_BYTES: usize = 4 * 1024 * 1024;

pub fn run(opts: &Options) -> Result<()> {
    if opts.rule_notices {
        print!("{}", crate::iis::RULE_NOTICES);
        return Ok(());
    }
    let output = opts.output.as_deref().context("Missing output directory")?;
    let mut files = Vec::new();
    let root = if let Some(path) = &opts.directory {
        ensure!(path.is_dir(), "{} is not a directory", path.display());
        for item in WalkDir::new(path).sort_by_file_name() {
            let item =
                item.with_context(|| format!("Discovering access logs under {}", path.display()))?;
            if item.file_type().is_file() && is_directory_input(item.path()) {
                files.push(item.into_path());
            }
        }
        path.as_path()
    } else {
        let file = opts.file.as_ref().expect("clap requires one input");
        ensure!(file.is_file(), "{} is not a file", file.display());
        files.push(file.clone());
        file.parent().unwrap_or(Path::new(""))
    };
    // auto-parse skips a task whose output says "No ... were found".
    ensure!(
        !files.is_empty(),
        "No Apache, Nginx or Tomcat access logs were found"
    );
    if let Some(prefix) = &opts.source_prefix {
        ensure!(
            prefix.components().all(|c| matches!(
                c,
                std::path::Component::Normal(_) | std::path::Component::CurDir
            )),
            "Source prefix must be evidence-relative"
        );
    }
    let scan = opts.sigma || opts.sigma_rules.is_some();
    let rules = if scan {
        sigma::load(
            opts.sigma_rules.as_deref(),
            sigma::Logs::Access,
            opts.source_prefix.is_some(),
        )?
    } else {
        sigma::RuleSet::default()
    };
    fs::create_dir_all(output)?;
    let ext = opts.output_type.as_str();
    let alert_path = output.join(format!("WebAccessLogs-SigmaAlerts.{ext}"));
    // Refuse an explicitly named evidence file masquerading as an output table, even with -C.
    if let Some(input) = &opts.file {
        let input = input.canonicalize()?;
        for dest in [
            &alert_path,
            &output.join(format!("WebAccessLogs-Requests.{ext}")),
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
    let auto = opts.source_prefix.is_some();
    let mut requests = Table::new(
        output,
        "WebAccessLogs-Requests",
        REQUEST,
        opts.output_type,
        auto,
        opts.clobber,
    )?
    .join_lists_in_csv(&["Problems"]);
    let mut alerts = scan
        .then(|| {
            Table::new(
                output,
                "WebAccessLogs-SigmaAlerts",
                ALERT,
                opts.output_type,
                auto,
                opts.clobber,
            )
        })
        .transpose()?;
    let mut sigma_scan = scan.then(|| Scan::new(&rules, output));
    let mut stats = Stats::default();
    let computer = opts.computer.as_deref();
    for file in &files {
        let relative = file.strip_prefix(root)?;
        let source_path = opts
            .source_prefix
            .as_deref()
            .unwrap_or(Path::new(""))
            .join(relative);
        let source = crate::iis::source_label(&source_path);
        // Resolve a standalone relative input for server identification only. Running
        // from nginx/logs with "-f access.log" must select the same rules as a full path.
        // During auto-parse a folder above the volume root may be a computer name.
        let server = if auto {
            server_of(relative)
        } else {
            server_of(&std::path::absolute(file)?)
        };
        let mut reader = match open_log(file) {
            Ok(reader) => reader,
            Err(e) => {
                eprintln!("Could not read {source}: {e}");
                stats.read_errors += 1;
                continue;
            }
        };
        // Read ahead to decide the file's prefix, then write every line in order.
        let mut ahead: Vec<(Vec<u8>, bool)> = Vec::new();
        let mut ahead_bytes = 0;
        let mut buf = Vec::new();
        let mut read_error = None;
        let mut eof = false;
        while ahead.len() < LOOKAHEAD_LINES && ahead_bytes < LOOKAHEAD_BYTES {
            match w3c::line(&mut reader, &mut buf) {
                Ok(Some(valid)) => {
                    ahead_bytes += buf.len();
                    ahead.push((std::mem::take(&mut buf), valid));
                }
                Ok(None) => {
                    eof = true;
                    break;
                }
                Err(e) => {
                    read_error = Some(e);
                    break;
                }
            }
        }
        let texts: Vec<_> = ahead
            .iter()
            .filter(|(_, valid)| *valid)
            .map(|(line, _)| line_text(strip_line(line)).0)
            .collect();
        let prefix = Prefix::vote(texts.iter().map(|t| t.as_ref()));
        if !texts.iter().any(|t| parse_line(t, prefix).is_ok()) {
            // Not an access log (directory input reads only files whose start is one).
            if read_error.is_none() {
                eprintln!("{source} is not an Apache, Nginx or Tomcat access log");
                stats.not_logs += 1;
                continue;
            }
        }
        drop(texts);
        stats.files += 1;
        if let Some(server) = server {
            stats.servers[server as usize] += 1;
        } else {
            stats.servers[3] += 1;
        }
        let mut number = 0;
        let mut emit = |line: &[u8], valid: bool| -> Result<()> {
            number += 1;
            let mut row = Map::new();
            row.insert("Comp".into(), json!(computer));
            let bytes = strip_line(line);
            if bytes.is_empty() && valid {
                return Ok(());
            }
            let (text, not_utf8) = line_text(bytes);
            let text = text.as_ref();
            let parsed = if valid {
                parse_line(text, prefix)
            } else {
                Err(format!(
                    "The line is longer than {} MiB and was not read",
                    w3c::MAX_LINE / 1024 / 1024
                ))
            };
            let mut problems = Vec::new();
            if not_utf8 {
                problems.push("The line holds bytes that are not UTF-8 (written \\xhh)".to_owned());
            }
            let source_fields = |row: &mut Map<String, Value>| {
                row.insert("SourceFile".into(), json!(source));
                row.insert("SourceLine".into(), json!(number));
                row.insert("Server".into(), json!(server.map(Server::name)));
            };
            let line = match parsed {
                Ok(line) => line,
                Err(problem) => {
                    stats.unparsed += 1;
                    problems.push(format!("Not an access log line: {problem}"));
                    row.insert("Timestamp".into(), Value::Null);
                    row.insert("TimeZoneOffset".into(), Value::Null);
                    source_fields(&mut row);
                    row.insert("Problems".into(), json!(problems));
                    row.insert("Raw".into(), json!(if valid { text } else { "" }));
                    return requests.row(&row);
                }
            };
            stats.requests += 1;
            problems.extend(line.problems.iter().cloned());
            let request = Request::new(&line);
            row.insert(
                "Timestamp".into(),
                json!(line.time.utc.to_rfc3339_opts(SecondsFormat::AutoSi, true)),
            );
            row.insert(
                "TimeZoneOffset".into(),
                json!(offset_text(line.time.offset)),
            );
            source_fields(&mut row);
            request.insert(
                &mut row,
                &[
                    "Site", "ClientIP", "Method", "URIStem", "URIQuery", "Status",
                ],
            );
            if let (Some(alerts), Some(sigma_scan)) = (&mut alerts, &mut sigma_scan) {
                let event = request.event(text, line.agent.is_some());
                let server_name = server.map(Server::sigma);
                sigma_scan.request(
                    &row,
                    &event,
                    Some(line.time.utc),
                    true,
                    |d| d.server.is_none() || d.server.as_deref() == server_name,
                    || log_scope(computer, server, &request, relative),
                    alerts,
                )?;
            }
            request.insert(
                &mut row,
                &[
                    "ServerPort",
                    "BytesSent",
                    "User",
                    "Ident",
                    "UserAgent",
                    "Referer",
                    "HTTPVersion",
                    "RequestLine",
                ],
            );
            row.insert("LogFormat".into(), json!(request.format));
            row.insert(
                "ExtraFields".into(),
                if request.extras.is_empty() {
                    Value::Null
                } else {
                    json!(request.extras)
                },
            );
            row.insert(
                "Problems".into(),
                if problems.is_empty() {
                    Value::Null
                } else {
                    json!(problems)
                },
            );
            row.insert("Raw".into(), json!(text));
            requests.row(&row)
        };
        let written: Result<()> = (|| {
            for (line, valid) in &ahead {
                emit(line, *valid)?;
            }
            if read_error.is_some() || eof {
                return Ok(());
            }
            loop {
                match w3c::line(&mut reader, &mut buf) {
                    Ok(Some(valid)) => emit(&buf, valid)?,
                    Ok(None) => return Ok(()),
                    Err(e) => {
                        read_error = Some(e);
                        return Ok(());
                    }
                }
            }
        })();
        written.with_context(|| format!("Writing results for {source}"))?;
        if let Some(e) = read_error {
            eprintln!("Could not finish reading {source}: {e}");
            stats.read_errors += 1;
        }
    }
    ensure!(
        stats.files > 0 || stats.read_errors == 0,
        "Could not read {} access log(s)",
        stats.read_errors
    );
    ensure!(
        stats.files > 0,
        "No Apache, Nginx or Tomcat access log lines were found"
    );
    let mut hits = 0;
    if let (Some(alerts), Some(sigma_scan)) = (&mut alerts, sigma_scan) {
        hits = sigma_scan.finish(alerts, "Evaluating Sigma correlations")?;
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
    let servers: Vec<String> = ["Apache", "Nginx", "Tomcat", "server not known"]
        .iter()
        .zip(stats.servers)
        .filter(|(_, n)| *n > 0)
        .map(|(name, n)| format!("{name}: {n}"))
        .collect();
    println!("Access logs: {} ({})", stats.files, servers.join(", "));
    println!("Requests: {}", stats.requests);
    println!("Lines that are not access log lines: {}", stats.unparsed);
    if stats.not_logs > 0 {
        println!("Files that are not access logs: {}", stats.not_logs);
    }
    if scan {
        println!("Sigma rules: {}\nRule matches: {hits}", rules.len());
    }
    println!("Results saved: {}", output.display());
    ensure!(
        stats.read_errors == 0,
        "Could not finish reading {} access log(s); the lines read were kept",
        stats.read_errors
    );
    Ok(())
}

/// A line without its line break and a byte order mark.
fn strip_line(line: &[u8]) -> &[u8] {
    let line = line.strip_prefix(b"\xef\xbb\xbf").unwrap_or(line);
    line.strip_suffix(b"\r").unwrap_or(line)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn time(s: &str) -> Result<String, String> {
        parse_time(s).map(|t| {
            format!(
                "{} {}",
                t.utc.to_rfc3339_opts(SecondsFormat::AutoSi, true),
                offset_text(t.offset)
            )
        })
    }

    #[test]
    fn times_keep_their_offset_and_convert_to_utc() {
        for (logged, expected) in [
            ("26/Dec/2026:14:06:52 +0900", "2026-12-26T05:06:52Z +09:00"),
            ("26/dec/2026:05:30:03 +0530", "2026-12-26T00:00:03Z +05:30"),
            ("31/Dec/2026:15:00:00 -0930", "2027-01-01T00:30:00Z -09:30"),
            ("01/Jan/2027:13:45:00 +1345", "2027-01-01T00:00:00Z +13:45"),
            (
                "26/Dec/2026:00:00:02.123456 +0000",
                "2026-12-26T00:00:02.123456Z +00:00",
            ),
            ("29/Feb/2028:23:59:59 -0000", "2028-02-29T23:59:59Z +00:00"),
        ] {
            assert_eq!(time(logged).as_deref(), Ok(expected), "{logged}");
        }
        for logged in [
            "26/Foo/2026:10:00:00 +0000",
            "31/Feb/2026:10:00:00 +0000",
            "29/Feb/2027:10:00:00 +0000",
            "26/Dec/2026:24:00:00 +0000",
            "26/Dec/2026:10:60:00 +0000",
            "26/Dec/2026:10:00:60 +0000",
            "26/Dec/2026:10:00:00 +2400",
            "26/Dec/2026:10:00:00 +0960",
        ] {
            assert!(time(logged).is_err(), "{logged}");
        }
    }

    #[test]
    fn the_time_field_is_found_by_its_shape() {
        let line = "a [b] c - - [26/Dec/2026:14:06:52 +0900] \"GET / HTTP/1.1\" 200 1";
        assert_eq!(find_time(line), Some((11, 40)));
        assert_eq!(
            find_time("x - - [26/Dec/2026:14:06:52] \"GET /\" 200 1"),
            None
        );
        assert_eq!(find_time("x - - [26/Dec/2026:14:06:52 +09:00]"), None);
        assert_eq!(find_time("x - - [26/Dec/2026:14:06:52. +0900]"), None);
        assert!(find_time("x - - [26/Dec/2026:14:06:52.123456789 +0900]").is_some());
        assert_eq!(
            find_time("x - - [26/Dec/2026:14:06:52.1234567890 +0900]"),
            None
        );
    }

    #[test]
    fn each_servers_escapes_are_decoded() {
        for (logged, expected) in [
            // Apache
            (
                r#"Mozilla/5.0 \"quoted\" \\ agent caf\xc3\xa9"#,
                r#"Mozilla/5.0 "quoted" \ agent café"#,
            ),
            (r"\x16\x03\x01\x02", r"\x16\x03\x01\x02"),
            (
                r"tab\there\nnew\rline\b\v",
                r"tab\x09here\x0anew\x0dline\x08\x0b",
            ),
            (r"agent \xff\xfe", r"agent \xff\xfe"),
            // Nginx
            (
                r"Mozilla/5.0 \x22quoted\x22 \x5C agent caf\xC3\xA9",
                r#"Mozilla/5.0 "quoted" \ agent café"#,
            ),
            (r"\x16\xFC", r"\x16\xfc"),
            // Tomcat
            (
                r#"Mozilla/5.0 \"quoted\" \\ agent caf\u00c3\u00a9"#,
                r#"Mozilla/5.0 "quoted" \ agent café"#,
            ),
            (r"\u20acuro\ud83d\ude00", "€uro😀"),
            (r"form\ffeed del\u007f", r"form\x0cfeed del\x7f"),
            (r"lone \ud800 end", r"lone \ud800 end"),
            (r"low \ude00 end", r"low \ude00 end"),
            // Not escapes
            (r"agent \q end", r"agent \q end"),
            (r"cut \x4", r"cut \x4"),
            (r"cut \u00", r"cut \u00"),
            (r"end \", r"end \"),
            ("plain café", "plain café"),
        ] {
            assert_eq!(unescape(logged), expected, "{logged}");
        }
    }

    fn line(s: &str) -> Line<'_> {
        parse_line(s, Prefix::default()).unwrap()
    }

    #[test]
    fn common_and_combined_lines_are_split() {
        let l = line(r#"192.0.2.1 - - [26/Dec/2026:14:06:52 +0900] "GET /a?b=c HTTP/1.1" 200 45"#);
        assert_eq!(
            (
                l.vhost, l.host, l.ident, l.user, l.request, l.status, l.bytes
            ),
            (
                None,
                "192.0.2.1",
                "-",
                "-",
                "GET /a?b=c HTTP/1.1",
                "200",
                "45"
            )
        );
        assert_eq!((l.referer, l.agent), (None, None));
        assert!(l.extras.is_empty() && l.problems.is_empty());

        let l = line(
            r#"2001:db8::7 - Jane Analyst [26/Dec/2026:14:06:52 +0900] "GET / HTTP/1.1" 304 - "http://host01/" "Mozilla/5.0 \"x\"" 2716 "-" rid-01"#,
        );
        assert_eq!(
            (l.host, l.user, l.bytes),
            ("2001:db8::7", "Jane Analyst", "-")
        );
        assert_eq!(l.referer, Some("http://host01/"));
        assert_eq!(l.agent, Some(r#"Mozilla/5.0 \"x\""#));
        assert_eq!(l.extras, ["2716", "-", "rid-01"]);

        // One quoted field after the size is an extra field, not a referer.
        let l = line(r#"192.0.2.1 - - [26/Dec/2026:14:06:52 +0900] "GET / HTTP/1.1" 200 45 "-""#);
        assert_eq!((l.referer, l.agent), (None, None));
        assert_eq!(l.extras, ["-"]);
    }

    #[test]
    fn virtual_hosts_are_told_from_clients() {
        let l = line(
            r#"host01:443 192.0.2.1 - - [26/Dec/2026:14:06:52 +0900] "GET / HTTP/1.1" 200 45 "-" "-""#,
        );
        assert_eq!((l.vhost, l.host), (Some("host01:443"), "192.0.2.1"));
        let l = line(
            r#"www.example.com host02.example.org - - [26/Dec/2026:14:06:52 +0900] "GET / HTTP/1.1" 200 45"#,
        );
        assert_eq!(
            (l.vhost, l.host, l.user),
            (Some("www.example.com"), "host02.example.org", "-")
        );
        let l = line(
            r#"host02.example.org - Jane Analyst [26/Dec/2026:14:06:52 +0900] "GET / HTTP/1.1" 200 45"#,
        );
        assert_eq!((l.vhost, l.user), (None, "Jane Analyst"));
        // Undecided by its own words: the file's prefix decides.
        let s = r#"www.example.com host03 ident analyst [26/Dec/2026:14:06:52 +0900] "GET / HTTP/1.1" 200 45"#;
        assert_eq!(line(s).user, "ident analyst");
        let l = parse_line(s, Prefix { vhost: true }).unwrap();
        assert_eq!(
            (l.vhost, l.host, l.ident, l.user),
            (Some("www.example.com"), "host03", "ident", "analyst")
        );
        let ahead = [
            r#"www.example.com 192.0.2.1 - - [26/Dec/2026:14:06:52 +0900] "GET / HTTP/1.1" 200 45"#,
            s,
        ];
        assert_eq!(Prefix::vote(ahead.into_iter()), Prefix { vhost: true });
        assert_eq!(Prefix::vote([s].into_iter()), Prefix { vhost: false });

        let request = Request::new(&parse_line(ahead[0], Prefix::default()).unwrap());
        assert_eq!(
            (request.site.as_deref(), request.port.as_deref()),
            (Some("www.example.com"), None)
        );
        let request = Request::new(&line(
            r#"host01:8443 192.0.2.1 - - [26/Dec/2026:14:06:52 +0900] "GET / HTTP/1.1" 200 45"#,
        ));
        assert_eq!(
            (request.site.as_deref(), request.port.as_deref()),
            (Some("host01"), Some("8443"))
        );
        assert_eq!(request.format, "vhost_common");
    }

    #[test]
    fn damaged_lines_are_refused_or_kept_with_a_problem() {
        for s in [
            "",
            "a line without a time",
            r#"192.0.2.1 - [26/Dec/2026:14:06:52 +0900] "GET / HTTP/1.1" 200 45"#,
            r#"192.0.2.1 - - [26/Dec/2026:14:06:52 +0900] GET / HTTP/1.1 200 45"#,
            r#"192.0.2.1 - - [26/Dec/2026:14:06:52 +0900] "GET / HTTP/1.1"#,
            r#"192.0.2.1 - - [26/Dec/2026:14:06:52 +0900] "GET / HTTP/1.1" 2000 45"#,
            r#"192.0.2.1 - - [26/Dec/2026:14:06:52 +0900] "GET / HTTP/1.1" 200 4x5"#,
            r#"192.0.2.1 - - [26/Dec/2026:14:06:52 +0900] "GET / HTTP/1.1" 200"#,
            r#"192.0.2.1 - - [26/Dec/2026:14:06:52 +0900]"#,
            r#"[26/Dec/2026:14:06:52 +0900] "GET / HTTP/1.1" 200 45"#,
        ] {
            assert!(parse_line(s, Prefix::default()).is_err(), "{s}");
        }
        // plaso's test line 13: quotes in the request target, not escaped.
        let l = line(
            r#"1.2.3.4 - - [25/Apr/2021:06:15:33 +0000] "GET /x?t=<script>alert("text")</script> HTTP/1.0" 404 1164"#,
        );
        assert_eq!(
            l.request,
            r#"GET /x?t=<script>alert("text")</script> HTTP/1.0"#
        );
        assert_eq!(l.problems.len(), 1);
        // plaso's test line 8: a user agent without its closing quote.
        let l = line(
            r#"46.118.127.106 - - [20/May/2015:12:05:17 +0000] "GET /c.py HTTP/1.1" 200 235 "-" "Mozilla/5.0 (compatible"#,
        );
        assert_eq!((l.referer, l.agent), (None, None));
        assert_eq!(l.extras, [r#""-" "Mozilla/5.0 (compatible"#]);
        assert_eq!(l.problems.len(), 1);
    }

    #[test]
    fn request_lines_are_split_like_iis_fields() {
        let request = |s: &str| {
            let l = format!(r#"192.0.2.1 - - [26/Dec/2026:14:06:52 +0900] "{s}" 200 45"#);
            let r = Request::new(&parse_line(&l, Prefix::default()).unwrap());
            (r.method, r.stem, r.query, r.version)
        };
        let some = |s: &str| Some(s.to_owned());
        assert_eq!(
            request("GET /a/b.php?x=1&y=2 HTTP/1.1"),
            (
                some("GET"),
                some("/a/b.php"),
                some("x=1&y=2"),
                some("HTTP/1.1")
            )
        );
        assert_eq!(request("GET /"), (some("GET"), some("/"), None, None));
        assert_eq!(request("GET /index.php? HTTP/1.1").2, None);
        assert_eq!(
            request("GET /a b HTTP/1.1"),
            (some("GET"), some("/a b"), None, some("HTTP/1.1"))
        );
        assert_eq!(
            request("GET - HTTP/1.1"),
            (some("GET"), None, None, some("HTTP/1.1"))
        );
        assert_eq!(request("-"), (None, None, None, None));
        assert_eq!(request(r"\x16\x03\x01\x02"), (None, None, None, None));
        assert_eq!(request("GET"), (None, None, None, None));
        assert_eq!(request("G(T / HTTP/1.1"), (None, None, None, None));
    }

    /// sigma-rust does not export its value type: compare its debug form.
    fn value(event: &Event, key: &str) -> Option<String> {
        event.get(key).map(|v| format!("{v:?}"))
    }

    fn string(s: &str) -> Option<String> {
        Some(format!("Value(String({s:?}))"))
    }

    fn typed(s: &str) -> Option<String> {
        Some(format!("Value({s})"))
    }

    #[test]
    fn sigma_events_use_the_iis_field_names() {
        let raw = r#"host01:443 192.0.2.1 - - [26/Dec/2026:14:06:52 +0900] "GET /a/%2e%2e/b.php?cmd=whoami HTTP/1.1" 200 - "-" "curl/8.11.1""#;
        let l = line(raw);
        let event = Request::new(&l).event(raw, true);
        assert_eq!(value(&event, "c-ip"), string("192.0.2.1"));
        assert_eq!(value(&event, "cs-method"), string("GET"));
        assert_eq!(value(&event, "cs-uri-stem"), string("/a/%2e%2e/b.php"));
        assert_eq!(value(&event, "cs-uri-query"), string("cmd=whoami"));
        assert_eq!(value(&event, "c-uri"), string("/a/%2e%2e/b.php?cmd=whoami"));
        assert_eq!(
            value(&event, "IISDecodedURI"),
            string("/a/../b.php?cmd=whoami")
        );
        assert_eq!(value(&event, "cs-version"), string("HTTP/1.1"));
        assert_eq!(value(&event, "cs-user-agent"), string("curl/8.11.1"));
        assert_eq!(value(&event, "s-sitename"), string("host01"));
        assert_eq!(value(&event, "IISRawRequest"), string(raw));
        assert_eq!(value(&event, "sc-status"), typed("Int(200)"));
        assert_eq!(value(&event, "s-port"), typed("Int(443)"));
        for null in ["cs-username", "cs-referer", "sc-bytes"] {
            assert_eq!(value(&event, null), typed("Null"), "{null}");
        }
        assert_eq!(value(&event, "IISUsernameDash"), typed("Boolean(true)"));
        assert!(value(&event, "IISCanonicalPath").is_some());

        // Common format: no referer or user agent field at all; no request: no request fields.
        let raw = r#"192.0.2.1 - analyst [26/Dec/2026:14:06:52 +0900] "-" 408 -"#;
        let event = Request::new(&line(raw)).event(raw, false);
        assert_eq!(value(&event, "cs-username"), string("analyst"));
        for absent in [
            "cs-referer",
            "cs-user-agent",
            "cs-method",
            "cs-uri-stem",
            "s-sitename",
            "s-port",
            "IISUsernameDash",
        ] {
            assert_eq!(value(&event, absent), None, "{absent}");
        }
    }

    #[test]
    fn files_are_chosen_by_name_and_content() {
        for name in [
            "access.log",
            "ACCESS.LOG.1",
            "access.log.2.gz",
            "access_log",
            "ssl_access_log-20261226",
            "access_log.1703548800",
            "localhost_access_log.2026-12-26.txt",
            "localhost_access_log.2026-12-26.txt.gz",
            "other.log",
            "error.log.2026-12-26",
        ] {
            assert!(candidate_name(name), "{name}");
        }
        for name in [
            "MSACCESS.EXE",
            "access.dll",
            "notes.txt",
            "NTUSER.DAT.LOG1",
            "log",
        ] {
            assert!(!candidate_name(name), "{name}");
        }
        for (path, server) in [
            ("C/xampp/apache/logs/access.log", Some(Server::Apache)),
            ("C/Apache24/logs/access.log", Some(Server::Apache)),
            (
                "C/Program Files/Apache Software Foundation/Apache2.4/logs/access.log",
                Some(Server::Apache),
            ),
            ("C/wamp64/logs/access.log", Some(Server::Apache)),
            ("C/nginx-1.30.6/logs/access.log", Some(Server::Nginx)),
            (
                "C/Program Files/Apache Software Foundation/Tomcat 10.1/logs/x.txt",
                Some(Server::Tomcat),
            ),
            ("C/xampp/tomcat/logs/x.txt", Some(Server::Tomcat)),
            ("C/apache-tomcat-10.1.63/logs/x.txt", Some(Server::Tomcat)),
            (
                "C/any/localhost_access_log.2026-12-26.txt",
                Some(Server::Tomcat),
            ),
            ("C/any/nginx_access.log", Some(Server::Nginx)),
            ("var/log/httpd/access_log", Some(Server::Apache)),
            ("C/sites/shop/web.log", None),
            // Only the four nearest folders.
            ("nginx/a/b/c/d/access.log", None),
        ] {
            assert_eq!(server_of(Path::new(path)), server, "{path}");
        }
        assert!(is_log_path(Path::new("C/nginx/logs/access.log.3.gz")));
        assert!(is_log_path(Path::new(
            "C/nginx/logs/access.log-20261226.gz"
        )));
        assert!(!is_log_path(Path::new("C/nginx/access.dll")));
        assert!(!is_log_path(Path::new("C/nginx/logs/error.log")));
        assert!(!is_log_path(Path::new("C/Users/a/access.log")));

        let log =
            b"192.0.2.1 - - [26/Dec/2026:14:06:52 +0900] \"GET / HTTP/1.1\" 200 45\n".repeat(3);
        assert!(is_log_head("access.log", &log, true));
        assert!(!is_log_head("notes.txt", &log, true));
        // The last line of a head that is not the whole file is not judged.
        assert!(!is_log_head("access.log", &log[..60], false));
        let long = format!(
            "192.0.2.5 - - [26/Dec/2026:14:06:52 +0900] \"GET /{}",
            "a".repeat(5000)
        );
        assert!(is_log_head("shop.log", &long.as_bytes()[..4096], false));
        assert!(!is_log_head("shop.log", &long.as_bytes()[..4096], true));
        assert!(is_log_head("access.log", &log[..log.len() - 1], true));
        let mut mixed = log.clone();
        mixed.extend(b"not a log line\n".repeat(4));
        assert!(!is_log_head("access.log", &mixed, true));
        assert!(!is_log_head(
            "error.log",
            b"[Sat Dec 26 10:00:00 2026] [core:error] x\n",
            true
        ));
        // A compressed head is decompressed as far as it goes.
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        std::io::Write::write_all(&mut gz, &log.repeat(200)).unwrap();
        let gz = gz.finish().unwrap();
        assert!(is_log_head("access.log.2.gz", &gz, true));
        assert!(is_log_head("access.log.2.gz", &gz[..gz.len() / 2], false));
        assert!(!is_log_head("access.log.2.gz", &gz[..10], false));
    }

    #[test]
    fn lines_that_are_not_utf8_are_escaped() {
        assert_eq!(line_text(b"caf\xc3\xa9"), (Cow::Borrowed("café"), false));
        assert_eq!(line_text(b"caf\xe9 \xff").0, r"caf\xe9 \xff");
        assert!(line_text(b"caf\xe9").1);
    }

    #[test]
    fn columns_are_named_as_in_iis_or_keep_their_names_in_json() {
        let iis: Vec<_> = crate::iis::tables::REQUEST
            .iter()
            .chain(crate::iis::tables::ALERT)
            .collect();
        for name in REQUEST.iter().chain(ALERT) {
            assert!(
                iis.contains(&name) || crate::output_schema::name(name) == *name,
                "{name}"
            );
        }
        // IIS's names for the same data.
        for name in [
            "URIStem",
            "URIQuery",
            "HTTPVersion",
            "ClientIP",
            "User",
            "UserAgent",
        ] {
            assert!(iis.contains(&&name) && REQUEST.contains(&name), "{name}");
        }
    }
}
