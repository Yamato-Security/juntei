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

use anyhow::Result;
use chrono::{DateTime, NaiveDateTime, SecondsFormat, Utc};
use regex::Regex;
use serde_json::{Map, Value};
use sigma_rust::Event;
use std::{
    collections::HashSet,
    io::{self, BufRead},
    sync::LazyLock,
};

pub(crate) const MAX_LINE: usize = 1024 * 1024;

#[derive(Default)]
pub(super) struct Stats {
    pub files: usize,
    pub requests: usize,
    pub http_errors: usize,
    pub rejected: usize,
    /// FTP, SMTP and NNTP indicators seen in paths, headers or individual records.
    pub non_web: usize,
}

/// Normalize a W3C declaration before using it for discovery or row parsing.
pub(super) fn columns(fields: &str) -> Vec<String> {
    let header: Vec<_> = fields.split_ascii_whitespace().map(field_name).collect();
    let keys: HashSet<_> = header.iter().map(String::as_str).collect();
    // HTTP.sys declares a combined URI. The client IP is optional in the
    // reduced HTTP API 1.0 layout. Never guess from a filename or row width.
    let supported = if keys.contains("s-reason") {
        !keys.contains("cs-uri-stem")
            && !keys.contains("cs-uri-query")
            && ["date", "time", "cs-method", "cs-uri", "sc-status"]
                .iter()
                .all(|key| keys.contains(key))
    } else {
        keys.contains("cs-uri-stem")
    };
    if supported && keys.len() == header.len() {
        header
    } else {
        Vec::new()
    }
}

fn non_web_protocol(name: &str) -> bool {
    ["FTP", "FTPS", "SMTP", "ESMTP", "SMTPS", "NNTP", "NNTPS"]
        .iter()
        .any(|p| name.eq_ignore_ascii_case(p))
}

fn registered_http_method(method: &str) -> bool {
    // https://www.iana.org/assignments/http-methods/
    const HTTP_METHODS: &[&str] = &[
        "ACL",
        "BASELINE-CONTROL",
        "BIND",
        "CHECKIN",
        "CHECKOUT",
        "CONNECT",
        "COPY",
        "DELETE",
        "GET",
        "HEAD",
        "LABEL",
        "LINK",
        "LOCK",
        "MERGE",
        "MKACTIVITY",
        "MKCALENDAR",
        "MKCOL",
        "MKREDIRECTREF",
        "MKWORKSPACE",
        "MOVE",
        "OPTIONS",
        "ORDERPATCH",
        "PATCH",
        "POST",
        "PRI",
        "PROPFIND",
        "PROPPATCH",
        "PUT",
        "QUERY",
        "REBIND",
        "REPORT",
        "SEARCH",
        "TRACE",
        "UNBIND",
        "UNCHECKOUT",
        "UNLINK",
        "UNLOCK",
        "UPDATE",
        "UPDATEREDIRECTREF",
        "VERSION-CONTROL",
    ];
    HTTP_METHODS.contains(&method)
}

fn is_non_web_request(record: &Record<'_>, web_folder: bool, ftp_columns: bool) -> bool {
    if let Some(service) = super::site_service(record.get("s-sitename")) {
        return service != super::Service::Web;
    }
    let version = record.get("cs-version");
    let protocol = version.split('/').next().unwrap_or_default();
    if non_web_protocol(protocol) {
        return true;
    }
    // HTTP.sys can log a missing or unrecognized verb before a site sees it.
    if web_folder || record.is_http_error() || protocol.eq_ignore_ascii_case("HTTP") {
        return false;
    }
    let method = record.get("cs-method");
    if ftp_columns {
        // IIS web sites can use x-session and x-fullpath as custom fields. Where the
        // service and protocol are absent, retain registered HTTP methods (case-sensitive).
        // Other verbs under the paired FTP columns still include vendor FTP extensions.
        return !registered_http_method(method);
    }
    // IIS 6 FTP puts the connection ID before each method, as in `[2]sent` for a download and
    // `[2]created` for an upload. HTTP methods never start with a bracket.
    if method
        .strip_prefix('[')
        .and_then(|s| s.split_once(']'))
        .is_some_and(|(id, _)| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
    {
        return true;
    }
    // HTTP allows extension methods, so a method missing from these lists stays a web request.
    const FTP_COMMANDS: &[&str] = &[
        "ABOR", "ACCT", "ALLO", "APPE", "AUTH", "CCC", "CDUP", "CLNT", "CWD", "DELE", "EPRT",
        "EPSV", "FEAT", "HELP", "HOST", "LANG", "LIST", "MDTM", "MFMT", "MKD", "MLSD", "MLST",
        "MODE", "NLST", "NOOP", "OPTS", "PASS", "PASV", "PBSZ", "PORT", "PROT", "PWD", "QUIT",
        "REIN", "REST", "RETR", "RMD", "RNFR", "RNTO", "SITE", "SIZE", "SMNT", "STAT", "STOR",
        "STOU", "STRU", "SYST", "TYPE", "USER", "XCUP", "XCWD", "XMKD", "XPWD", "XRMD",
    ];
    const IIS_FTP_EVENTS: &[&str] = &[
        "ControlChannelOpened",
        "ControlChannelClosed",
        "DataChannelOpened",
        "DataChannelClosed",
    ];
    // Recognizable commands also occur in relocated logs without service or protocol fields.
    const SMTP_COMMANDS: &[&str] = &[
        "ATRN", "BDAT", "DATA", "EHLO", "ETRN", "EXPN", "HELO", "MAIL", "RCPT", "RSET", "STARTTLS",
        "TURN", "VRFY", "XEXCH50",
    ];
    // HEAD and POST also belong to HTTP, so neither identifies NNTP by itself.
    const NNTP_COMMANDS: &[&str] = &[
        "ARTICLE",
        "AUTHINFO",
        "BODY",
        "CAPABILITIES",
        "CHECK",
        "DATE",
        "GROUP",
        "HDR",
        "IHAVE",
        "LAST",
        "LISTGROUP",
        "NEWGROUPS",
        "NEWNEWS",
        "NEXT",
        "OVER",
        "TAKETHIS",
        "XHDR",
        "XOVER",
    ];
    FTP_COMMANDS
        .iter()
        .chain(IIS_FTP_EVENTS)
        .chain(SMTP_COMMANDS)
        .chain(NNTP_COMMANDS)
        .any(|cmd| method.eq_ignore_ascii_case(cmd))
}

fn hex(bytes: &[u8]) -> Option<u32> {
    bytes
        .iter()
        .try_fold(0, |v, b| char::from(*b).to_digit(16).map(|n| v * 16 + n))
}

fn decoded_path(path: &str) -> String {
    let mut current = path.replace('+', " ").into_bytes();
    for _ in 0..4 {
        if !current.contains(&b'%') {
            break;
        }
        let mut next = Vec::with_capacity(current.len());
        let mut i = 0;
        while i < current.len() {
            if current[i] == b'%' {
                if current
                    .get(i + 1)
                    .is_some_and(|c| c.eq_ignore_ascii_case(&b'u'))
                    && let Some(c) = current
                        .get(i + 2..i + 6)
                        .and_then(hex)
                        .and_then(char::from_u32)
                {
                    next.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes());
                    i += 6;
                    continue;
                }
                if let Some(b) = current.get(i + 1..i + 3).and_then(hex) {
                    next.push(b as u8);
                    i += 3;
                    continue;
                }
            }
            next.push(current[i]);
            i += 1;
        }
        if next == current {
            break;
        }
        current = next;
    }
    String::from_utf8_lossy(&current).into_owned()
}

/// The page a request names, spelled the way ASP.NET URL authorization reads it. Path
/// equivalence (CVE-2026-105519) reaches a protected page through another spelling, so a
/// correlation can group a refused request and a later 200 by this field. Adapted from
/// `ConvertTo-NormalPath` in IIS2heal's Find-IISCompromise.ps1 (MIT, Axon Consulting
/// Services), applied to the decoded path so that encoded separators are covered too.
/// 8.3 short names cannot be mapped without the file system and are left as they are.
fn canonical_path(decoded: &str) -> String {
    // Cookieless tokens such as (S(...)), (F(...)) or (X(A)): one letter, then a group.
    static COOKIELESS: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\([a-z]\([^()]*\)\)/?").expect("valid regex"));
    let lower = decoded
        .to_lowercase()
        .replace('\\', "/")
        .replace("::$data", "");
    let path = COOKIELESS.replace_all(&lower, "");
    let mut out = String::with_capacity(path.len() + 1);
    for segment in path.split('/') {
        // Path parameters after ';', then trailing dots and spaces (IIS logs spaces as '+').
        let segment = segment.split(';').next().unwrap_or_default();
        let trimmed = segment.trim_end_matches(['.', ' ', '+']);
        let segment = if trimmed.is_empty() { segment } else { trimmed };
        if !segment.is_empty() {
            out.push('/');
            out.push_str(segment);
        }
    }
    if out.is_empty() || path.ends_with('/') {
        out.push('/');
    }
    out
}

fn field_name(s: &str) -> String {
    let name = s.to_ascii_lowercase();
    match name.as_str() {
        "cs(user-agent)" => "cs-user-agent".into(),
        "cs(referer)" | "cs(referrer)" | "cs-referrer" => "cs-referer".into(),
        _ => name,
    }
}

/// Rules can use the spellings printed by IIS as well as Sigma's hyphenated names.
/// Preserve the distinction between a missing column and an explicit logged dash.
pub(crate) fn add_header_aliases(event: &mut Event) {
    for (key, alias) in [
        ("cs-user-agent", "cs(User-Agent)"),
        ("cs-referer", "cs(Referer)"),
    ] {
        if let Some(value) = event.get(key).cloned() {
            event.insert(alias, value);
        }
    }
}

pub(super) struct Record<'a> {
    pub fields: Map<String, Value>,
    pub raw: &'a str,
    pub line: usize,
    ansi_c1: bool,
}
impl Record<'_> {
    pub fn get(&self, s: &str) -> &str {
        self.fields.get(s).and_then(Value::as_str).unwrap_or("")
    }
    pub fn is_http_error(&self) -> bool {
        self.fields.contains_key("s-reason")
    }

    fn log_type(&self) -> &'static str {
        if self.is_http_error() {
            "HTTPERR"
        } else {
            "IIS"
        }
    }

    // Split once on the literal delimiter. Never decode before splitting and
    // keep the original cs-uri (including a trailing '?') for Sigma.
    fn error_uri(&self) -> (Option<&str>, Option<&str>) {
        match self.fields.get("cs-uri").and_then(Value::as_str) {
            Some(uri) => match uri.split_once('?') {
                Some((path, query)) => (Some(path), Some(query)),
                None => (Some(uri), None),
            },
            None => (None, None),
        }
    }

    pub fn add_log_fields(&self, row: &mut Map<String, Value>) {
        row.insert("LogType".into(), self.log_type().into());
        if self.is_http_error() {
            let (stem, query) = self.error_uri();
            row.insert("URIStem".into(), stem.into());
            row.insert("URIQuery".into(), query.into());
            for (out, key) in [
                ("ErrorReason", "s-reason"),
                ("QueueName", "s-queuename"),
                ("SiteID", "s-siteid"),
                ("StreamID", "streamid"),
                ("ClientPort", "c-port"),
                ("HTTPVersion", "cs-version"),
                // HTTP.sys may already have decoded a question mark in the path.
                // Preserve the whole logged value alongside the best-effort split.
                ("LoggedURI", "cs-uri"),
            ] {
                row.insert(
                    out.into(),
                    self.fields.get(key).cloned().unwrap_or_default(),
                );
            }
        }
    }

    pub fn datetime(&self) -> Option<DateTime<Utc>> {
        NaiveDateTime::parse_from_str(
            &format!("{} {}", self.get("date"), self.get("time")),
            "%Y-%m-%d %H:%M:%S%.f",
        )
        .ok()
        .map(|v| v.and_utc())
    }
    pub fn timestamp(&self) -> Option<String> {
        self.datetime()
            .map(|v| v.to_rfc3339_opts(SecondsFormat::AutoSi, true))
    }
    pub fn event(&self) -> Event {
        let mut event = Event::new();
        for (key, v) in &self.fields {
            if v.is_null() {
                // A W3C dash is an explicit null (e.g. ReGeorg's two header checks).
                // A column absent from #Fields stays absent from the Sigma event.
                event.insert(key, None);
            } else if let Some(s) = v.as_str() {
                if matches!(
                    key.as_str(),
                    "sc-status"
                        | "sc-substatus"
                        | "sc-win32-status"
                        | "s-port"
                        | "c-port"
                        | "time-taken"
                ) && let Ok(n) = s.parse::<i64>()
                {
                    event.insert(key, n);
                } else {
                    event.insert(key, s);
                }
            }
        }
        add_header_aliases(&mut event);
        event.insert("IISLogType", self.log_type());
        event.insert("IISRawRequest", self.raw);
        let stem = if self.is_http_error() {
            let (Some(stem), query) = self.error_uri() else {
                // Timeouts and malformed requests can have no URI at all.
                return event;
            };
            event.insert("cs-uri-stem", stem);
            if let Some(query) = query {
                event.insert("cs-uri-query", query);
            }
            add_uri_views(&mut event, self.get("cs-uri").to_owned());
            stem
        } else {
            let stem = self.get("cs-uri-stem");
            let query = self.get("cs-uri-query");
            let uri = if query.is_empty() {
                stem.into()
            } else {
                format!("{stem}?{query}")
            };
            add_uri_views(&mut event, uri);
            stem
        };
        // A dash in a declared cs-username column is distinct from an absent
        // column. Neither tells us about authentication inside the application.
        if self.fields.get("cs-username") == Some(&Value::Null) {
            event.insert("IISUsernameDash", true);
        }
        add_path_views(&mut event, stem, self.ansi_c1);
        event
    }
}

/// The joined URI views that the shared webserver rules read: `c-uri` (the stem and query joined
/// with `?`) and `IISDecodedURI`. Attack payloads are usually in the query, percent-encoded,
/// sometimes twice.
pub(crate) fn add_uri_views(event: &mut Event, uri: String) {
    event.insert("IISDecodedURI", decoded_path(&uri));
    event.insert("c-uri", uri);
}

/// The path views that the shared webserver rules read: `IISDecodedPath`, `IISCanonicalPath`,
/// and the alternative readings of a path converted between Windows-1252 and UTF-8.
pub(crate) fn add_path_views(event: &mut Event, stem: &str, ansi_c1: bool) {
    let decoded = decoded_path(stem);
    event.insert("IISCanonicalPath", canonical_path(&decoded));
    event.insert("IISDecodedPath", decoded);
    // In legacy IIS text the byte 0x85 may represent either a typographic
    // ellipsis in Windows ANSI or a C1 next-line marker. Offer the latter
    // interpretation to the structural signature; keep the logged text intact.
    if ansi_c1 && stem.contains('…') {
        event.insert(
            "IISAnsiControlPath",
            decoded_path(&stem.replace('…', "\u{0085}")),
        );
    }
    // Some IIS collectors transcode UTF-8 bytes as Windows-1252 and then save UTF-8.
    // Make a second view only when the inverse conversion succeeds losslessly.
    if !stem.is_ascii() {
        let (bytes, _, had_errors) = encoding_rs::WINDOWS_1252.encode(stem);
        if !had_errors
            && let Ok(recovered) = std::str::from_utf8(&bytes)
            && recovered != stem
        {
            event.insert("IISRecoveredPath", decoded_path(recovered));
        }
    }
}

// A corrupt file without newlines must not cause an unbounded allocation. Returns whether the
// line fits in MAX_LINE, or None at the end of the input.
pub(crate) fn line<R: BufRead>(reader: &mut R, buf: &mut Vec<u8>) -> io::Result<Option<bool>> {
    buf.clear();
    let mut oversized = false;
    loop {
        let bytes = reader.fill_buf()?;
        if bytes.is_empty() {
            return Ok((oversized || !buf.is_empty()).then_some(!oversized));
        }
        let end = bytes.iter().position(|c| *c == b'\n');
        let n = end.unwrap_or(bytes.len());
        if buf.len() + n > MAX_LINE {
            oversized = true;
        }
        if !oversized {
            buf.extend_from_slice(&bytes[..n]);
        }
        reader.consume(n + usize::from(end.is_some()));
        if end.is_some() {
            return Ok(Some(!oversized));
        }
    }
}

#[derive(Debug)]
pub(super) struct ReadFailure(io::Error);
impl std::fmt::Display for ReadFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
impl std::error::Error for ReadFailure {}

pub(super) fn parse<R: BufRead>(
    mut reader: R,
    encoding: &'static encoding_rs::Encoding,
    web_folder: bool,
    stats: &mut Stats,
    mut consume: impl FnMut(Record<'_>) -> Result<()>,
) -> Result<bool> {
    let mut header: Vec<String> = vec![];
    let mut buf = vec![];
    let mut num = 0;
    let mut web_header = false;
    let mut non_web_software = false;
    let mut ftp_columns = false;
    let mut saw_record = false;
    let initial_records = stats.requests + stats.http_errors;
    while let Some(valid) = line(&mut reader, &mut buf).map_err(ReadFailure)? {
        num += 1;
        if !valid {
            stats.rejected += 1;
            if buf
                .strip_prefix(b"\xef\xbb\xbf")
                .unwrap_or(&buf)
                .starts_with(b"#")
            {
                header.clear();
            }
            continue;
        }
        let bytes = buf.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&buf);
        let (raw, ansi_c1) = match std::str::from_utf8(bytes) {
            Ok(s) => (std::borrow::Cow::Borrowed(s), false),
            Err(_) => (
                encoding.decode_without_bom_handling(bytes).0,
                encoding == encoding_rs::WINDOWS_1252 || encoding == encoding_rs::WINDOWS_1257,
            ),
        };
        let raw = raw.trim_end_matches('\r');
        if let Some(software) = raw.strip_prefix("#Software:") {
            non_web_software = software
                .split(|c: char| !c.is_ascii_alphanumeric())
                .any(|word| {
                    non_web_protocol(word)
                        || super::site_service(word) == Some(super::Service::Other)
                });
            header.clear();
            continue;
        }
        if let Some(fields) = raw.strip_prefix("#Fields:") {
            header = columns(fields);
            ftp_columns =
                header.iter().any(|s| s == "x-session") && header.iter().any(|s| s == "x-fullpath");
            if non_web_software {
                header.clear();
            }
            if non_web_software || ftp_columns && !web_folder {
                stats.non_web += 1;
            }
            web_header |= !header.is_empty() && (web_folder || !ftp_columns);
            continue;
        }
        if raw.is_empty() || raw.starts_with('#') {
            continue;
        }
        if header.is_empty() {
            if web_header && !non_web_software {
                stats.rejected += 1;
            }
            continue;
        }
        let mut parts = raw.split_ascii_whitespace();
        let mut fields = Map::new();
        for key in &header {
            let Some(value) = parts.next() else { break };
            fields.insert(
                key.clone(),
                if value == "-" {
                    Value::Null
                } else {
                    Value::String(value.into())
                },
            );
        }
        if fields.len() != header.len() || parts.next().is_some() {
            stats.rejected += 1;
            continue;
        }
        let record = Record {
            fields,
            raw,
            line: num,
            ansi_c1,
        };
        saw_record = true;
        if is_non_web_request(&record, web_folder, ftp_columns) {
            stats.non_web += 1;
            continue;
        }
        if record.is_http_error() {
            stats.http_errors += 1;
        } else {
            stats.requests += 1;
        }
        consume(record)?;
    }
    Ok(stats.requests + stats.http_errors > initial_records || web_header && !saw_record)
}
