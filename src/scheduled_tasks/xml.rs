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

//! Task Scheduler 2.0 task definitions: the XML files the Task Scheduler keeps in
//! `Windows\System32\Tasks` (UTF-16LE with a byte order mark) and the exports `schtasks /query
//! /xml` and the Task Scheduler console write. Every element of Microsoft's Task Scheduler schema
//! is read into a [`Task`]: the registration information, the principals, every setting, the
//! triggers of every type (and the undocumented `WnfStateChangeTrigger` of built-in tasks) and
//! the actions. Values stay as written. Elements and attributes the schema does not have, or
//! that are in another namespace, are kept as written in [`Task::unknown`].
//!
//! The file is read in two steps: a bounded element tree ([`parse`]), which keeps what was read
//! before an XML error or the end of a file cut short, then the schema's meaning ([`Reader`]).

use super::{Action, Principal, Task, Trigger, account_name, non_blank};
use crate::output_schema;
use quick_xml::events::{BytesStart, Event};
use quick_xml::name::ResolveResult;
use quick_xml::{NsReader, XmlVersion};
use serde_json::{Map, Value as Json, json};

/// The Task Scheduler's namespace. Unqualified task exports are also supported.
const NAMESPACE: &str = "http://schemas.microsoft.com/windows/2004/02/mit/task";
/// Deeper elements are not read: a task is six levels deep.
const MAX_DEPTH: usize = 128;
/// Elements read from one file; the rest is not read.
const MAX_ELEMENTS: usize = 65_536;
/// Triggers, actions and principals read from one task (the schema allows 48 triggers, 32
/// actions and one principal).
const MAX_ITEMS: usize = 256;
/// Unknown elements and attributes kept from one task.
const MAX_UNKNOWN: usize = 256;
const MAX_REFERENCE_WARNINGS: usize = 20;
/// Characters kept of each unknown element's XML.
const MAX_RAW_CHARS: usize = 16 * 1024;

const DAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];
pub(super) const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

// --- text -------------------------------------------------------------------------------------

fn utf16(data: &[u8], big_endian: bool, problems: &mut Vec<String>) -> String {
    let (pairs, rest) = data.as_chunks::<2>();
    if !rest.is_empty() {
        problems.push("The file has an odd number of bytes; the last byte was ignored".into());
    }
    let units = pairs.iter().map(|pair| {
        if big_endian {
            u16::from_be_bytes(*pair)
        } else {
            u16::from_le_bytes(*pair)
        }
    });
    let mut bad = false;
    let text = char::decode_utf16(units)
        .map(|c| {
            c.unwrap_or_else(|_| {
                bad = true;
                char::REPLACEMENT_CHARACTER
            })
        })
        .collect();
    if bad {
        problems.push("The text is not valid UTF-16; U+FFFD replaces the invalid parts".into());
    }
    text
}

fn utf8(data: &[u8], problems: &mut Vec<String>) -> String {
    match std::str::from_utf8(data) {
        Ok(text) => text.to_owned(),
        Err(_) => {
            problems.push("The text is not valid UTF-8; U+FFFD replaces the invalid bytes".into());
            String::from_utf8_lossy(data).into_owned()
        }
    }
}

/// The text of a task file: UTF-16 (little or big endian, by its byte order mark or its first
/// character) or UTF-8. NUL characters after the XML, as in a file copied with padding, are
/// removed and reported.
fn decode(data: &[u8], problems: &mut Vec<String>) -> String {
    // A BOM-less export can have XML whitespace before the first '<'. Test
    // aligned UTF-16 units so ordinary leading whitespace stays valid UTF-8.
    let first = data.as_chunks::<2>().0.iter().find(|pair| {
        !matches!(
            pair,
            [b' ' | b'\t' | b'\r' | b'\n', 0] | [0, b' ' | b'\t' | b'\r' | b'\n']
        )
    });
    let text = if let Some(rest) = data.strip_prefix(&[0xFF, 0xFE]) {
        utf16(rest, false, problems)
    } else if let Some(rest) = data.strip_prefix(&[0xFE, 0xFF]) {
        utf16(rest, true, problems)
    } else if let Some(rest) = data.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        utf8(rest, problems)
    } else if first == Some(b"<\0") {
        utf16(data, false, problems)
    } else if first == Some(b"\0<") {
        utf16(data, true, problems)
    } else {
        utf8(data, problems)
    };
    let kept = text.trim_end_matches('\0').len();
    if kept < text.len() && kept > 0 {
        problems.push(format!(
            "{} NUL characters follow the XML",
            text[kept..].chars().count()
        ));
    }
    text[..kept].to_owned()
}

// --- the element tree ---------------------------------------------------------------------------

#[derive(Debug)]
struct Attribute {
    /// The name as written, with its prefix.
    qname: String,
    local: String,
    /// In a namespace: a prefixed attribute (an unprefixed attribute has none).
    foreign: bool,
    /// `xmlns` or `xmlns:<prefix>`.
    declaration: bool,
    value: String,
}

#[derive(Debug)]
enum Node {
    Element(Element),
    Text(String),
}

#[derive(Debug, Default)]
struct Element {
    /// The local name.
    name: String,
    /// The name as written, with its prefix.
    qname: String,
    /// Outside the task's namespace.
    foreign: bool,
    /// True only for an empty element or when its closing tag was read.
    complete: bool,
    attributes: Vec<Attribute>,
    children: Vec<Node>,
    /// The element in the text, from its start tag to the end of its end tag (the end of the
    /// text when the file ends inside it), and its content.
    start: usize,
    end: usize,
    inner_start: usize,
    inner_end: usize,
}

impl Element {
    fn elements(&self) -> impl Iterator<Item = &Element> {
        self.children.iter().filter_map(|node| match node {
            Node::Element(e) => Some(e),
            Node::Text(_) => None,
        })
    }

    /// The element's own text (character data, CDATA sections and references).
    fn text(&self) -> String {
        self.children
            .iter()
            .filter_map(|node| match node {
                Node::Text(t) => Some(t.as_str()),
                Node::Element(_) => None,
            })
            .collect()
    }

    /// An unprefixed attribute's value.
    fn attr(&self, name: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|a| !a.foreign && !a.declaration && a.local == name)
            .map(|a| a.value.as_str())
    }
}

/// Whether an element is in the Task Scheduler's namespace (or none), in another, or has an
/// unbound prefix.
enum Ns {
    Task,
    Unqualified,
    Other(String),
    Unbound(String),
}

impl Ns {
    fn of(result: ResolveResult<'_>) -> Self {
        match result {
            ResolveResult::Unbound => Ns::Unqualified,
            ResolveResult::Bound(ns) if ns.as_ref() == NAMESPACE => Ns::Task,
            ResolveResult::Bound(ns) => Ns::Other(ns.as_ref().to_owned()),
            ResolveResult::Unknown(prefix) => Ns::Unbound(prefix),
        }
    }
}

/// A name or value from the file as a problem shows it: at most `max` characters.
pub(super) fn short(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_owned()
    } else {
        format!("{}…", text.chars().take(max).collect::<String>())
    }
}

/// The root element, and what stopped or troubled the reading.
struct Document {
    root: Option<Element>,
    problems: Vec<String>,
}

fn line(text: &str, offset: u64) -> usize {
    let end = usize::try_from(offset)
        .unwrap_or(usize::MAX)
        .min(text.len());
    text.as_bytes()[..end]
        .iter()
        .filter(|&&b| b == b'\n')
        .count()
        + 1
}

fn attach(stack: &mut [Element], root: &mut Option<Element>, element: Element) {
    match stack.last_mut() {
        Some(parent) => parent.children.push(Node::Element(element)),
        None => {
            if root.is_none() {
                *root = Some(element);
            }
        }
    }
}

fn element(
    reader: &NsReader<&[u8]>,
    start: &BytesStart<'_>,
    ns: Ns,
    problems: &mut Vec<String>,
) -> Element {
    let qname = start.name().0.to_owned();
    let shown = short(&qname, 64);
    let foreign = match ns {
        Ns::Task => false,
        Ns::Unqualified | Ns::Other(_) => true,
        Ns::Unbound(prefix) => {
            problems.push(format!(
                "The prefix {:?} of <{shown}> is not bound to a namespace",
                short(&prefix, 64)
            ));
            true
        }
    };
    let mut attributes = Vec::new();
    for attribute in start.attributes() {
        let attribute = match attribute {
            Ok(a) => a,
            Err(e) => {
                problems.push(format!("An attribute of <{shown}> could not be read: {e}"));
                continue;
            }
        };
        let (resolved, local) = reader.resolver().resolve_attribute(attribute.key);
        let value = attribute
            .normalized_value(XmlVersion::Implicit1_0)
            .map(|v| v.into_owned())
            .unwrap_or_else(|e| {
                problems.push(format!(
                    "The attribute {} of <{shown}> has a reference that could not be \
                     resolved ({e}); it is kept as written",
                    short(attribute.key.0, 64)
                ));
                attribute.value.clone().into_owned()
            });
        attributes.push(Attribute {
            qname: attribute.key.0.to_owned(),
            local: local.as_ref().to_owned(),
            foreign: !matches!(resolved, ResolveResult::Unbound),
            declaration: attribute.key.as_namespace_binding().is_some(),
            value,
        });
    }
    Element {
        name: start.local_name().as_ref().to_owned(),
        qname,
        foreign,
        attributes,
        ..Default::default()
    }
}

/// Read the element tree, keeping everything read before an error, a limit or the end of the
/// text. Document type declarations are not used: an entity they define stays as written.
fn parse(text: &str) -> Document {
    let mut reader = NsReader::from_str(text);
    reader.config_mut().check_end_names = true;
    let mut stack: Vec<Element> = Vec::new();
    let mut root: Option<Element> = None;
    let mut problems = Vec::new();
    let mut elements = 0usize;
    let mut unresolved = 0usize;
    let mut stray = false;
    let mut stopped = false;
    // The namespace of a <Task> root in another namespace than the Task Scheduler's (a damaged
    // or edited file): its elements are read as the Task Scheduler's.
    let mut task_ns: Option<String> = None;
    let mut unqualified_task = false;
    let push_text = |stack: &mut [Element], stray: &mut bool, text: String| match stack.last_mut() {
        Some(parent) => match parent.children.last_mut() {
            Some(Node::Text(previous)) => previous.push_str(&text),
            _ => parent.children.push(Node::Text(text)),
        },
        None => *stray |= !text.trim().is_empty(),
    };
    loop {
        let before = reader.buffer_position() as usize;
        let (ns, event) = match reader.read_resolved_event() {
            Ok((ns, event)) => (Ns::of(ns), event),
            Err(e) => {
                problems.push(format!(
                    "The XML is not well-formed at line {}: {}; the rest of the file was not read",
                    line(text, reader.error_position()),
                    crate::util::xml_error(&e)
                ));
                stopped = true;
                break;
            }
        };
        match &event {
            Event::Start(start) | Event::Empty(start) => {
                let at = || line(text, before as u64);
                // Allow namespace-free exports, but respect xmlns="" inside a qualified task.
                if elements == 0 {
                    unqualified_task = matches!(ns, Ns::Unqualified);
                }
                let ns = match ns {
                    Ns::Unqualified if unqualified_task => Ns::Task,
                    Ns::Other(uri) if task_ns.as_deref() == Some(uri.as_str()) => Ns::Task,
                    Ns::Other(uri)
                        if root.is_none()
                            && stack.is_empty()
                            && start.local_name().as_ref() == "Task" =>
                    {
                        problems.push(format!(
                            "The root element's namespace is {:?}, not the Task Scheduler's; its \
                             elements are read as the Task Scheduler's",
                            short(&uri, 128)
                        ));
                        task_ns = Some(uri);
                        Ns::Task
                    }
                    other => other,
                };
                if root.is_some() && stack.is_empty() {
                    problems.push(format!(
                        "A second root element starts at line {}; it and the rest of the file \
                         were not read",
                        at()
                    ));
                    stopped = true;
                    break;
                }
                elements += 1;
                if elements > MAX_ELEMENTS {
                    problems.push(format!(
                        "More than {MAX_ELEMENTS} elements; the rest of the file (from line \
                         {}) was not read",
                        at()
                    ));
                    stopped = true;
                    break;
                }
                if stack.len() >= MAX_DEPTH {
                    problems.push(format!(
                        "Elements nest deeper than {MAX_DEPTH} levels at line {}; the rest of \
                         the file was not read",
                        at()
                    ));
                    stopped = true;
                    break;
                }
                let mut e = element(&reader, start, ns, &mut problems);
                e.start = before;
                let after = reader.buffer_position() as usize;
                e.inner_start = after;
                if matches!(event, Event::Empty(_)) {
                    e.complete = true;
                    e.inner_end = after;
                    e.end = after;
                    attach(&mut stack, &mut root, e);
                } else {
                    stack.push(e);
                }
            }
            Event::End(_) => {
                if let Some(mut e) = stack.pop() {
                    e.complete = true;
                    e.inner_end = before;
                    e.end = reader.buffer_position() as usize;
                    attach(&mut stack, &mut root, e);
                }
            }
            Event::Text(t) => push_text(
                &mut stack,
                &mut stray,
                t.xml_content(XmlVersion::Implicit1_0).into_owned(),
            ),
            Event::CData(c) => push_text(
                &mut stack,
                &mut stray,
                c.xml_content(XmlVersion::Implicit1_0).into_owned(),
            ),
            Event::GeneralRef(r) => {
                let name: &str = r.as_ref();
                let resolved = match r.resolve_char_ref() {
                    Ok(Some(c)) => Some(c.to_string()),
                    Ok(None) => match name {
                        "amp" => Some("&".into()),
                        "lt" => Some("<".into()),
                        "gt" => Some(">".into()),
                        "quot" => Some("\"".into()),
                        "apos" => Some("'".into()),
                        _ => None,
                    },
                    Err(_) => None,
                };
                let resolved = resolved.unwrap_or_else(|| {
                    // Counting lines from byte zero for every bad reference is
                    // quadratic. Keep the full text, with bounded diagnostics.
                    unresolved += 1;
                    if unresolved <= MAX_REFERENCE_WARNINGS {
                        problems.push(format!(
                            "The reference &{}; at line {} could not be resolved; it is kept as \
                             written",
                            short(name, 64),
                            line(text, before as u64)
                        ));
                    }
                    format!("&{name};")
                });
                push_text(&mut stack, &mut stray, resolved);
            }
            Event::DocType(_) => problems.push(
                "The file has a document type declaration; it was not used, and entities it \
                 defines are kept as written"
                    .into(),
            ),
            Event::Eof => break,
            Event::Decl(_) | Event::PI(_) | Event::Comment(_) => {}
        }
    }
    if !stack.is_empty() {
        if !stopped {
            let open: Vec<&str> = stack.iter().map(|e| e.qname.as_str()).collect();
            problems.push(format!(
                "The XML ends inside {} (cut short?); what was read is kept",
                short(&open.join("/"), 256)
            ));
        }
        while let Some(mut e) = stack.pop() {
            e.inner_end = text.len();
            e.end = text.len();
            attach(&mut stack, &mut root, e);
        }
    }
    if unresolved > MAX_REFERENCE_WARNINGS {
        problems.push(format!(
            "{} more unresolved references were kept as written",
            unresolved - MAX_REFERENCE_WARNINGS
        ));
    }
    if stray {
        problems.push("The file has text outside the root element".into());
    }
    Document { root, problems }
}

// --- values ---------------------------------------------------------------------------------

/// The output name of a schema element: Juntei's spelling, which its JSON normalizer keeps
/// (`UserId` is `UserID`, `Arguments` is `Args`).
fn key(element: &str) -> String {
    output_schema::name(element)
}

/// An `xs:boolean` as Task Scheduler reads it.
pub(super) fn boolean(value: &str) -> Option<bool> {
    match value.trim() {
        "true" | "1" => Some(true),
        "false" | "0" => Some(false),
        _ => None,
    }
}

/// The time zone basis of an `xs:dateTime` as written: `UTC` for `Z`, the offset (`+09:00`), or
/// `Local` without either (the computer's local time). `None` when it is not a date and time.
pub(super) fn time_zone(value: &str) -> Option<String> {
    let value = value.trim();
    let (datetime, zone) = if let Some(datetime) = value.strip_suffix('Z') {
        (datetime, "UTC".to_owned())
    } else if value.len() > 6
        && value.is_char_boundary(value.len() - 6)
        && matches!(value.as_bytes()[value.len() - 6], b'+' | b'-')
        && value[..value.len() - 6].contains('T')
    {
        let (datetime, offset) = value.split_at(value.len() - 6);
        let bytes = offset.as_bytes();
        let digits = |range: std::ops::Range<usize>| {
            offset
                .get(range)
                .filter(|d| d.bytes().all(|b| b.is_ascii_digit()))
                .and_then(|d| d.parse::<u32>().ok())
        };
        let (hours, minutes) = (digits(1..3)?, digits(4..6)?);
        if bytes[3] != b':' || hours > 14 || minutes > 59 || (hours == 14 && minutes > 0) {
            return None;
        }
        (datetime, offset.to_owned())
    } else {
        (value, "Local".to_owned())
    };
    chrono::NaiveDateTime::parse_from_str(datetime, "%Y-%m-%dT%H:%M:%S%.f")
        .ok()
        .map(|_| zone)
}

/// An `xs:duration` in words (`PT5M` is `5 minutes`), or as written when it is not one.
pub(super) fn duration(value: &str) -> String {
    let raw = value.trim();
    let (sign, rest) = raw.strip_prefix('-').map_or(("", raw), |r| ("-", r));
    let Some(rest) = rest.strip_prefix('P') else {
        return value.to_owned();
    };
    let (date, time) = match rest.split_once('T') {
        Some((_, "")) => return value.to_owned(),
        Some((date, time)) => (date, time),
        None => (rest, ""),
    };
    let mut words = Vec::new();
    for (part, units) in [
        (
            date,
            &[('Y', "year"), ('M', "month"), ('W', "week"), ('D', "day")][..],
        ),
        (time, &[('H', "hour"), ('M', "minute"), ('S', "second")][..]),
    ] {
        let mut number = String::new();
        let mut next = 0;
        for c in part.chars() {
            if c.is_ascii_digit() || (c == '.' && units[0].0 == 'H') {
                number.push(c);
                continue;
            }
            let Some(at) = units.iter().position(|(unit, _)| *unit == c) else {
                return value.to_owned();
            };
            if at < next || number.is_empty() {
                return value.to_owned();
            }
            next = at + 1;
            let plural = if number == "1" { "" } else { "s" };
            words.push(format!("{number} {}{plural}", units[at].1));
            number.clear();
        }
        if !number.is_empty() {
            return value.to_owned();
        }
    }
    if words.is_empty() {
        return value.to_owned();
    }
    format!("{sign}{}", words.join(" "))
}

/// A list in words: `a`, `a and b`, `a, b and c`.
fn words(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// Runs of white space as one space.
fn squeeze(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

// --- reading the schema -----------------------------------------------------------------------

/// What the reading of one task keeps besides the task: elements and attributes it does not
/// know, and problems.
struct Reader<'t> {
    text: &'t str,
    unknown: Vec<String>,
    unknown_omitted: usize,
    problems: Vec<String>,
}

impl Reader<'_> {
    fn keep(&mut self, entry: String) {
        if self.unknown.len() < MAX_UNKNOWN {
            self.unknown.push(entry);
        } else {
            self.unknown_omitted += 1;
        }
    }

    /// An element the schema does not have here, as written.
    fn unknown_element(&mut self, path: &str, e: &Element) {
        if self.unknown.len() >= MAX_UNKNOWN {
            self.unknown_omitted += 1;
            return;
        }
        let raw = self.text.get(e.start..e.end).unwrap_or_default();
        let shown = if raw.chars().count() > MAX_RAW_CHARS {
            let cut: String = raw.chars().take(MAX_RAW_CHARS).collect();
            format!(
                "{cut}… ({} more characters)",
                raw.chars().count() - MAX_RAW_CHARS
            )
        } else {
            raw.to_owned()
        };
        self.keep(format!("{path}: {shown}"));
    }

    /// The attributes of `e` other than namespace declarations and those named in `known`.
    fn unknown_attributes(&mut self, path: &str, e: &Element, known: &[&str]) {
        for a in &e.attributes {
            if a.declaration || (!a.foreign && known.contains(&a.local.as_str())) {
                continue;
            }
            self.keep(format!(
                "{path}/@{}: {}",
                short(&a.qname, 64),
                short(&a.value, MAX_RAW_CHARS)
            ));
        }
    }

    /// Text in an element that holds only elements.
    fn stray_text(&mut self, path: &str, e: &Element) {
        let text = e.text();
        if !text.trim().is_empty() {
            self.keep(format!("{path}: text {:?}", short(&text, MAX_RAW_CHARS)));
        }
    }

    /// The task-namespace children of a container; the others are unknown.
    fn children<'e>(&mut self, path: &str, e: &'e Element, known: &[&str]) -> Vec<&'e Element> {
        self.unknown_attributes(path, e, known);
        self.stray_text(path, e);
        let mut out = Vec::new();
        for child in e.elements() {
            if child.foreign {
                self.unknown_element(path, child);
            } else {
                out.push(child);
            }
        }
        out
    }

    /// Whether `child` is the first of its name: a repeat is reported and kept as unknown.
    fn first(&mut self, seen: &mut Vec<String>, path: &str, child: &Element) -> bool {
        if seen.contains(&child.name) {
            self.problems.push(format!(
                "{path}/{} is repeated; the first is used and the others are kept in UnknownXML",
                child.name
            ));
            self.unknown_element(path, child);
            false
        } else {
            seen.push(child.name.clone());
            true
        }
    }

    /// A simple value: the element's text. Elements in it are unknown.
    fn value(&mut self, path: &str, e: &Element) -> String {
        self.unknown_attributes(path, e, &[]);
        for child in e.elements() {
            self.unknown_element(path, child);
        }
        e.text()
    }

    /// An element of any content (`Data`): its text, or its XML as written when it holds
    /// elements.
    fn any(&mut self, path: &str, e: &Element) -> String {
        self.unknown_attributes(path, e, &[]);
        if e.elements().next().is_some() {
            self.text
                .get(e.inner_start..e.inner_end)
                .unwrap_or_default()
                .to_owned()
        } else {
            e.text()
        }
    }

    /// A container of simple values, as an object keyed by their output names.
    fn object(&mut self, path: &str, e: &Element, known: &[&str]) -> Json {
        let mut map = Map::new();
        let mut seen = Vec::new();
        for child in self.children(path, e, &[]) {
            if !known.contains(&child.name.as_str()) {
                self.unknown_element(path, child);
                continue;
            }
            if self.first(&mut seen, path, child) {
                let value = self.value(&format!("{path}/{}", child.name), child);
                map.insert(key(&child.name), json!(value));
            }
        }
        Json::Object(map)
    }

    /// The names of the empty elements in `e` that `names` lists (days of the week, months).
    fn names(&mut self, path: &str, e: &Element, names: &[&str]) -> Json {
        let mut out = Vec::new();
        for child in self.children(path, e, &[]) {
            if names.contains(&child.name.as_str()) && !out.contains(&child.name) {
                let inner = format!("{path}/{}", child.name);
                self.unknown_attributes(&inner, child, &[]);
                self.stray_text(&inner, child);
                for grandchild in child.elements() {
                    self.unknown_element(&inner, grandchild);
                }
                out.push(child.name.clone());
            } else {
                self.unknown_element(path, child);
            }
        }
        json!(out)
    }

    /// The texts of the `item` elements in `e` (`Day`, `Week`, `Privilege`, `File`).
    fn texts(&mut self, path: &str, e: &Element, item: &str) -> Json {
        let mut out = Vec::new();
        for child in self.children(path, e, &[]) {
            if child.name == item {
                out.push(self.value(&format!("{path}/{item}"), child));
            } else {
                self.unknown_element(path, child);
            }
        }
        json!(out)
    }

    // --- the task ----------------------------------------------------------------------------

    fn task(&mut self, root: &Element, task: &mut Task) {
        task.format_version = root.attr("version").map(str::to_owned);
        // If the file ends before Settings is complete, missing flags may have been cut off.
        let mut defaults_known = root.complete;
        let mut seen = Vec::new();
        let mut actions = false;
        for child in self.children("Task", root, &["version"]) {
            let known = matches!(
                child.name.as_str(),
                "RegistrationInfo" | "Triggers" | "Settings" | "Data" | "Principals" | "Actions"
            );
            if !known {
                self.unknown_element("Task", child);
                continue;
            }
            if !self.first(&mut seen, "Task", child) {
                continue;
            }
            match child.name.as_str() {
                "RegistrationInfo" => self.registration(child, task),
                "Triggers" => self.triggers(child, task),
                "Settings" => {
                    defaults_known |= child.complete;
                    self.settings(child, task);
                }
                "Data" => task.data = Some(self.any("Task/Data", child)),
                "Principals" => self.principals(child, task),
                _ => {
                    actions = true;
                    self.actions(child, task);
                }
            }
        }
        if !actions {
            self.problems
                .push("The task has no Actions element, which the schema requires".into());
        }
        let setting = |name: &str| task.settings.get(name).and_then(Json::as_str);
        for (name, default, target) in [
            ("Enabled", true, &mut task.enabled),
            ("Hidden", false, &mut task.hidden),
        ] {
            *target = match setting(name) {
                None => defaults_known.then_some(default),
                Some(value) => boolean(value).or_else(|| {
                    self.problems
                        .push(format!("Settings/{name} is not true or false: {value:?}"));
                    None
                }),
            };
        }
    }

    fn registration(&mut self, e: &Element, task: &mut Task) {
        let path = "Task/RegistrationInfo";
        let mut seen = Vec::new();
        for child in self.children(path, e, &[]) {
            let target = match child.name.as_str() {
                "URI" => &mut task.uri,
                "SecurityDescriptor" => &mut task.security_descriptor,
                "Source" => &mut task.source,
                "Date" => &mut task.registration_date,
                "Author" => &mut task.author,
                "Version" => &mut task.version,
                "Description" => &mut task.description,
                "Documentation" => &mut task.documentation,
                _ => {
                    self.unknown_element(path, child);
                    continue;
                }
            };
            if self.first(&mut seen, path, child) {
                *target = Some(self.value(&format!("{path}/{}", child.name), child));
            }
        }
        if let Some(date) = &task.registration_date {
            task.registration_time_zone = time_zone(date);
            if task.registration_time_zone.is_none() {
                self.problems.push(format!(
                    "RegistrationInfo/Date is not a date and time: {date:?}"
                ));
            }
        }
    }

    fn triggers(&mut self, e: &Element, task: &mut Task) {
        let path = "Task/Triggers";
        let mut omitted = 0;
        let mut counts: Vec<(String, usize)> = Vec::new();
        for child in self.children(path, e, &[]) {
            if task.triggers.len() == MAX_ITEMS {
                omitted += 1;
                self.unknown_element(path, child);
                continue;
            }
            let n = match counts.iter_mut().find(|(name, _)| *name == child.name) {
                Some((_, n)) => {
                    *n += 1;
                    *n
                }
                None => {
                    counts.push((child.name.clone(), 1));
                    1
                }
            };
            let number = task.triggers.len() + 1;
            let at = format!("{path}/{}[{n}]", short(&child.name, 64));
            let trigger = self.trigger(&at, child, number);
            task.triggers.push(trigger);
        }
        if omitted > 0 {
            self.problems.push(format!(
                "{omitted} triggers after the first {MAX_ITEMS} were not decoded"
            ));
        }
    }

    fn trigger(&mut self, path: &str, e: &Element, number: usize) -> Trigger {
        let kind = e.name.as_str();
        let mut details = Map::new();
        details.insert("Type".into(), json!(kind));
        if let Some(id) = e.attr("id") {
            details.insert("ID".into(), json!(id));
        }
        let specific: &[&str] = match kind {
            "BootTrigger" | "RegistrationTrigger" => &["Delay"],
            "TimeTrigger" | "CalendarTrigger" => &["RandomDelay"],
            "EventTrigger" => &[
                "Subscription",
                "Delay",
                "PeriodOfOccurrence",
                "NumberOfOccurrences",
                "MatchingElement",
            ],
            "LogonTrigger" => &["UserId", "Delay"],
            "SessionStateChangeTrigger" => &["UserId", "Delay", "StateChange"],
            // Built-in tasks of Windows 8 and later; not in the published schema.
            "WnfStateChangeTrigger" => &["Delay", "StateName", "Data", "DataOffset"],
            _ => &[],
        };
        let mut seen = Vec::new();
        for child in self.children(path, e, &["id"]) {
            let name = child.name.as_str();
            let inner = format!("{path}/{name}");
            let schedule = name.starts_with("ScheduleBy")
                && matches!(
                    name,
                    "ScheduleByDay"
                        | "ScheduleByWeek"
                        | "ScheduleByMonth"
                        | "ScheduleByMonthDayOfWeek"
                );
            let known = matches!(
                name,
                "Enabled" | "StartBoundary" | "EndBoundary" | "ExecutionTimeLimit" | "Repetition"
            ) || specific.contains(&name)
                || (kind == "EventTrigger" && name == "ValueQueries")
                || (kind == "CalendarTrigger" && schedule);
            if !known {
                self.unknown_element(path, child);
                continue;
            }
            if !self.first(&mut seen, path, child) {
                continue;
            }
            if schedule && details.keys().any(|k| k.starts_with("ScheduleBy")) {
                self.problems.push(format!(
                    "{path} has more than one schedule; the first is used and the others are \
                     kept in UnknownXML"
                ));
                self.unknown_element(path, child);
                continue;
            }
            let value = match name {
                "Repetition" => self.object(
                    &inner,
                    child,
                    &["Interval", "Duration", "StopAtDurationEnd"],
                ),
                "ValueQueries" => {
                    let mut values = Vec::new();
                    for value in self.children(&inner, child, &[]) {
                        if value.name == "Value" {
                            let at = format!("{inner}/Value");
                            self.unknown_attributes(&at, value, &["name"]);
                            let text = self.value_text(&at, value);
                            values.push(json!({"Name": value.attr("name"), "Value": text}));
                        } else {
                            self.unknown_element(&inner, value);
                        }
                    }
                    json!(values)
                }
                "ScheduleByDay" => self.object(&inner, child, &["DaysInterval"]),
                "ScheduleByWeek" | "ScheduleByMonth" | "ScheduleByMonthDayOfWeek" => {
                    self.schedule(&inner, child)
                }
                _ => json!(self.value(&inner, child)),
            };
            if matches!(name, "StartBoundary" | "EndBoundary") {
                let written = value.as_str().unwrap_or_default();
                let zone = time_zone(written);
                if zone.is_none() {
                    self.problems.push(format!(
                        "Trigger {number} {name} is not a date and time: {written:?}"
                    ));
                }
                details.insert(key(name), value.clone());
                details.insert(format!("{name}TimeZone"), json!(zone));
                continue;
            }
            details.insert(key(name), value.clone());
            if name == "UserId"
                && let Some(user) = value.as_str()
            {
                details.insert(
                    "User".into(),
                    json!(account_name(user).unwrap_or(user).to_owned()),
                );
            }
        }
        if specific.is_empty() && !matches!(kind, "IdleTrigger") {
            self.problems.push(format!(
                "Trigger {number} is not a trigger type the schema has: {}",
                short(kind, 64)
            ));
        }
        if kind == "CalendarTrigger" && !details.keys().any(|k| k.starts_with("ScheduleBy")) {
            self.problems.push(format!(
                "Trigger {number} (CalendarTrigger) has no schedule"
            ));
        }
        if let Some(enabled) = details.get("Enabled").and_then(Json::as_str)
            && boolean(enabled).is_none()
        {
            self.problems.push(format!(
                "Trigger {number} Enabled is not true or false: {enabled:?}"
            ));
        }
        Trigger {
            summary: summary(&details),
            details,
        }
    }

    /// A `Value` element's text: its attributes are checked by the caller.
    fn value_text(&mut self, path: &str, e: &Element) -> String {
        for child in e.elements() {
            self.unknown_element(path, child);
        }
        e.text()
    }

    /// `ScheduleByWeek`, `ScheduleByMonth` and `ScheduleByMonthDayOfWeek`.
    fn schedule(&mut self, path: &str, e: &Element) -> Json {
        let mut map = Map::new();
        let mut seen = Vec::new();
        let known: &[&str] = match e.name.as_str() {
            "ScheduleByWeek" => &["WeeksInterval", "DaysOfWeek"],
            "ScheduleByMonth" => &["DaysOfMonth", "Months"],
            _ => &["Weeks", "DaysOfWeek", "Months"],
        };
        for child in self.children(path, e, &[]) {
            let name = child.name.as_str();
            if !known.contains(&name) {
                self.unknown_element(path, child);
                continue;
            }
            if !self.first(&mut seen, path, child) {
                continue;
            }
            let inner = format!("{path}/{name}");
            let value = match name {
                "WeeksInterval" => json!(self.value(&inner, child)),
                "DaysOfWeek" => self.names(&inner, child, &DAYS),
                "Months" => self.names(&inner, child, &MONTHS),
                "DaysOfMonth" => self.texts(&inner, child, "Day"),
                _ => self.texts(&inner, child, "Week"),
            };
            map.insert(key(name), value);
        }
        Json::Object(map)
    }

    fn settings(&mut self, e: &Element, task: &mut Task) {
        // Compatibility isn't in the published schema, but Windows 7 writes it in some of
        // its own tasks (Windows Parental Controls and HotStart).
        const SIMPLE: [&str; 19] = [
            "AllowStartOnDemand",
            "Compatibility",
            "MultipleInstancesPolicy",
            "DisallowStartIfOnBatteries",
            "StopIfGoingOnBatteries",
            "AllowHardTerminate",
            "StartWhenAvailable",
            "NetworkProfileName",
            "RunOnlyIfNetworkAvailable",
            "WakeToRun",
            "Enabled",
            "Hidden",
            "DeleteExpiredTaskAfter",
            "ExecutionTimeLimit",
            "Priority",
            "RunOnlyIfIdle",
            "UseUnifiedSchedulingEngine",
            "DisallowStartOnRemoteAppSession",
            // Windows 8 and later (ITaskSettings3).
            "Volatile",
        ];
        let path = "Task/Settings";
        let mut seen = Vec::new();
        for child in self.children(path, e, &[]) {
            let name = child.name.as_str();
            let inner = format!("{path}/{name}");
            let fields: Option<&[&str]> = match name {
                "IdleSettings" => {
                    Some(&["Duration", "WaitTimeout", "StopOnIdleEnd", "RestartOnIdle"])
                }
                "NetworkSettings" => Some(&["Name", "Id"]),
                "RestartOnFailure" => Some(&["Interval", "Count"]),
                // Windows 8 and later (ITaskSettings3).
                "MaintenanceSettings" => Some(&["Period", "Deadline", "Exclusive"]),
                _ => None,
            };
            if fields.is_none() && !SIMPLE.contains(&name) {
                self.unknown_element(path, child);
                continue;
            }
            if !self.first(&mut seen, path, child) {
                continue;
            }
            let value = match fields {
                Some(fields) => self.object(&inner, child, fields),
                None => json!(self.value(&inner, child)),
            };
            task.settings.insert(key(name), value);
        }
    }

    fn principals(&mut self, e: &Element, task: &mut Task) {
        let path = "Task/Principals";
        let mut omitted = 0;
        for child in self.children(path, e, &[]) {
            if child.name != "Principal" {
                self.unknown_element(path, child);
            } else if task.principals.len() == MAX_ITEMS {
                omitted += 1;
                self.unknown_element(path, child);
            } else {
                let n = task.principals.len() + 1;
                let principal = self.principal(&format!("{path}/Principal[{n}]"), child);
                task.principals.push(principal);
            }
        }
        if task.principals.len() > 1 {
            self.problems.push(format!(
                "The task has {} principals; the schema allows one",
                task.principals.len() + omitted
            ));
        }
    }

    fn principal(&mut self, path: &str, e: &Element) -> Principal {
        let mut p = Principal::default();
        if let Some(id) = e.attr("id") {
            p.id = Some(id.to_owned());
            p.details.insert("ID".into(), json!(id));
        }
        let mut seen = Vec::new();
        for child in self.children(path, e, &["id"]) {
            let name = child.name.as_str();
            let inner = format!("{path}/{name}");
            let known = matches!(
                name,
                "UserId"
                    | "LogonType"
                    | "GroupId"
                    | "DisplayName"
                    | "RunLevel"
                    | "ProcessTokenSidType"
                    | "RequiredPrivileges"
            );
            if !known {
                self.unknown_element(path, child);
                continue;
            }
            if !self.first(&mut seen, path, child) {
                continue;
            }
            if name == "RequiredPrivileges" {
                let privileges = self.texts(&inner, child, "Privilege");
                p.details.insert(key(name), privileges);
                continue;
            }
            let value = self.value(&inner, child);
            p.details.insert(key(name), json!(value));
            match name {
                "UserId" => {
                    p.details
                        .insert("User".into(), json!(account_name(&value).unwrap_or(&value)));
                    p.user_id = Some(value);
                }
                "GroupId" => {
                    p.details.insert(
                        "Group".into(),
                        json!(account_name(&value).unwrap_or(&value)),
                    );
                    p.group_id = Some(value);
                }
                "LogonType" => p.logon_type = Some(value),
                "RunLevel" => p.run_level = Some(value),
                _ => {}
            }
        }
        p
    }

    fn actions(&mut self, e: &Element, task: &mut Task) {
        let path = "Task/Actions";
        task.context = e.attr("Context").map(str::to_owned);
        let mut omitted = 0;
        let mut counts: Vec<(String, usize)> = Vec::new();
        for child in self.children(path, e, &["Context"]) {
            if task.actions.len() == MAX_ITEMS {
                omitted += 1;
                self.unknown_element(path, child);
                continue;
            }
            let n = match counts.iter_mut().find(|(name, _)| *name == child.name) {
                Some((_, n)) => {
                    *n += 1;
                    *n
                }
                None => {
                    counts.push((child.name.clone(), 1));
                    1
                }
            };
            let number = task.actions.len() + 1;
            let at = format!("{path}/{}[{n}]", short(&child.name, 64));
            let action = self.action(&at, child, number);
            task.actions.push(action);
        }
        if omitted > 0 {
            self.problems.push(format!(
                "{omitted} actions after the first {MAX_ITEMS} were not decoded"
            ));
        }
        if task.actions.is_empty() {
            self.problems
                .push("The Actions element has no actions".into());
        }
    }

    fn action(&mut self, path: &str, e: &Element, number: usize) -> Action {
        let kind = e.name.as_str();
        let mut a = Action {
            kind: kind.to_owned(),
            ..Default::default()
        };
        a.details.insert("Type".into(), json!(kind));
        if let Some(id) = e.attr("id") {
            a.details.insert("ID".into(), json!(id));
        }
        let simple: &[&str] = match kind {
            "Exec" => &["Command", "Arguments", "WorkingDirectory"],
            "ComHandler" => &["ClassId"],
            "SendEmail" => &[
                "Server", "Subject", "To", "Cc", "Bcc", "ReplyTo", "From", "Body",
            ],
            "ShowMessage" => &["Title", "Body"],
            _ => &[],
        };
        let mut seen = Vec::new();
        for child in self.children(path, e, &["id"]) {
            let name = child.name.as_str();
            let inner = format!("{path}/{name}");
            let complex = matches!(
                (kind, name),
                ("ComHandler", "Data") | ("SendEmail", "HeaderFields" | "Attachments")
            );
            if !complex && !simple.contains(&name) {
                self.unknown_element(path, child);
                continue;
            }
            if !self.first(&mut seen, path, child) {
                continue;
            }
            let value = match name {
                "Data" => json!(self.any(&inner, child)),
                "Attachments" => self.texts(&inner, child, "File"),
                "HeaderFields" => {
                    let mut fields = Vec::new();
                    for field in self.children(&inner, child, &[]) {
                        if field.name == "HeaderField" {
                            fields.push(self.object(
                                &format!("{inner}/HeaderField"),
                                field,
                                &["Name", "Value"],
                            ));
                        } else {
                            self.unknown_element(&inner, field);
                        }
                    }
                    json!(fields)
                }
                _ => json!(self.value(&inner, child)),
            };
            let text = value.as_str().map(str::to_owned);
            match name {
                "Command" => a.command = text,
                "Arguments" => a.args = text,
                "WorkingDirectory" => a.working_directory = text,
                "ClassId" => a.class_id = text,
                "Data" => a.data = text,
                _ => {}
            }
            a.details.insert(key(name), value);
        }
        let field = |name: &str| {
            a.details
                .get(name)
                .and_then(Json::as_str)
                .unwrap_or_default()
                .to_owned()
        };
        match kind {
            "Exec" if non_blank(a.command.as_deref()).is_none() => self
                .problems
                .push(format!("Action {number} (Exec) has no Command")),
            "ComHandler" if non_blank(a.class_id.as_deref()).is_none() => self
                .problems
                .push(format!("Action {number} (ComHandler) has no ClassId")),
            "SendEmail" => {
                a.data = Some(format!(
                    "{} -> {}: {}",
                    field("From"),
                    field("To"),
                    field("Subject")
                ));
            }
            "ShowMessage" => a.data = Some(format!("{}: {}", field("Title"), field("Body"))),
            "Exec" | "ComHandler" => {}
            other => self.problems.push(format!(
                "Action {number} is not an action type the schema has: {}",
                short(other, 64)
            )),
        }
        a
    }
}

// --- trigger summaries --------------------------------------------------------------------------

fn text<'a>(details: &'a Map<String, Json>, name: &str) -> Option<&'a str> {
    details.get(name).and_then(Json::as_str)
}

/// A boundary as written, with its basis when it is local time.
fn boundary(details: &Map<String, Json>, name: &str) -> Option<String> {
    let value = text(details, name)?;
    Some(
        match details
            .get(&format!("{name}TimeZone"))
            .and_then(Json::as_str)
        {
            Some("Local") => format!("{value} (local time)"),
            Some(_) => value.to_owned(),
            None => format!("{value} (not a date and time)"),
        },
    )
}

fn list(value: Option<&Json>) -> Vec<String> {
    value
        .and_then(Json::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Json::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

/// The event query of an `EventTrigger`: each `Select`'s channel and XPath expression, or the
/// subscription as written when it is not a query list.
fn subscription(query: &str) -> String {
    let mut reader = NsReader::from_str(query);
    let mut parts: Vec<String> = Vec::new();
    let mut current: Option<(bool, String, String)> = None;
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) if matches!(e.local_name().as_ref(), "Select" | "Suppress") => {
                let path = e
                    .attributes()
                    .flatten()
                    .find(|a| a.key.local_name().as_ref() == "Path")
                    .and_then(|a| a.normalized_value(XmlVersion::Implicit1_0).ok())
                    .map(|v| v.into_owned())
                    .unwrap_or_default();
                current = Some((e.local_name().as_ref() == "Suppress", path, String::new()));
            }
            Ok(Event::Text(t)) => {
                if let Some((_, _, xpath)) = current.as_mut() {
                    xpath.push_str(&t.xml_content(XmlVersion::Implicit1_0));
                }
            }
            Ok(Event::CData(t)) => {
                if let Some((_, _, xpath)) = current.as_mut() {
                    xpath.push_str(&t.xml_content(XmlVersion::Implicit1_0));
                }
            }
            Ok(Event::GeneralRef(r)) => {
                if let Some((_, _, xpath)) = current.as_mut() {
                    let name: &str = r.as_ref();
                    match (r.resolve_char_ref(), name) {
                        (Ok(Some(c)), _) => xpath.push(c),
                        (_, "amp") => xpath.push('&'),
                        (_, "lt") => xpath.push('<'),
                        (_, "gt") => xpath.push('>'),
                        (_, "quot") => xpath.push('"'),
                        (_, "apos") => xpath.push('\''),
                        _ => xpath.push_str(&format!("&{name};")),
                    }
                }
            }
            Ok(Event::End(e)) if matches!(e.local_name().as_ref(), "Select" | "Suppress") => {
                if let Some((suppress, path, xpath)) = current.take() {
                    let xpath = squeeze(&xpath);
                    let item = if path.is_empty() {
                        xpath
                    } else {
                        format!("{path}: {xpath}")
                    };
                    parts.push(if suppress {
                        format!("except {item}")
                    } else {
                        item
                    });
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => return squeeze(query),
            Ok(_) => {}
        }
    }
    if parts.is_empty() {
        squeeze(query)
    } else {
        parts.join(" or ").replace(" or except ", " except ")
    }
}

/// When a calendar trigger runs, in words.
fn calendar(details: &Map<String, Json>) -> String {
    let every = |interval: Option<&str>, one: &str, unit: &str| match interval.map(str::trim) {
        None | Some("1") => one.to_owned(),
        Some(n) => format!("Every {n} {unit}"),
    };
    if let Some(day) = details.get("ScheduleByDay").and_then(Json::as_object) {
        return every(text(day, "DaysInterval"), "Daily", "days");
    }
    if let Some(week) = details.get("ScheduleByWeek").and_then(Json::as_object) {
        let mut out = every(text(week, "WeeksInterval"), "Weekly", "weeks");
        let days = list(week.get("DaysOfWeek"));
        if !days.is_empty() {
            out.push_str(&format!(" on {}", words(&days)));
        }
        return out;
    }
    let months = |schedule: &Map<String, Json>| {
        let months = list(schedule.get("Months"));
        if months.is_empty() {
            String::new()
        } else {
            format!(" in {}", words(&months))
        }
    };
    if let Some(month) = details.get("ScheduleByMonth").and_then(Json::as_object) {
        let days: Vec<String> = list(month.get("DaysOfMonth"))
            .into_iter()
            .map(|d| {
                if d.trim() == "Last" {
                    "the last day".into()
                } else {
                    d
                }
            })
            .collect();
        let on = match days.len() {
            0 => String::new(),
            1 if days[0] == "the last day" => " on the last day".into(),
            1 => format!(" on day {}", days[0]),
            _ => format!(" on days {}", words(&days)),
        };
        return format!("Monthly{on}{}", months(month));
    }
    if let Some(month) = details
        .get("ScheduleByMonthDayOfWeek")
        .and_then(Json::as_object)
    {
        let weeks: Vec<String> = list(month.get("Weeks"))
            .into_iter()
            .map(|w| {
                match w.trim() {
                    "1" => "first",
                    "2" => "second",
                    "3" => "third",
                    "4" => "fourth",
                    "Last" => "last",
                    _ => return format!("week {w}"),
                }
                .to_owned()
            })
            .collect();
        let days = words(&list(month.get("DaysOfWeek")));
        let on = match (weeks.is_empty(), days.is_empty()) {
            (_, true) => String::new(),
            (true, false) => format!(" on {days}"),
            (false, false) => format!(" on the {} {days}", words(&weeks)),
        };
        return format!("Monthly{on}{}", months(month));
    }
    "Calendar (no schedule)".into()
}

/// A trigger in words, from its details: what starts it, then its boundaries (as written, with
/// `(local time)` when they have no offset), repetition, delays, time limit and whether it is
/// disabled.
pub(super) fn summary(details: &Map<String, Json>) -> String {
    let kind = text(details, "Type").unwrap_or_default();
    let user = || {
        text(details, "User")
            .map(str::to_owned)
            .unwrap_or_else(|| "any user".into())
    };
    let start = boundary(details, "StartBoundary");
    let mut out = match kind {
        "BootTrigger" => "At startup".to_owned(),
        "LogonTrigger" => format!("At logon of {}", user()),
        "IdleTrigger" => "On idle".to_owned(),
        "RegistrationTrigger" => "At registration".to_owned(),
        "TimeTrigger" => match &start {
            Some(start) => format!("Once at {start}"),
            None => "Once (no start time)".to_owned(),
        },
        "CalendarTrigger" => match &start {
            Some(start) => format!("{} from {start}", calendar(details)),
            None => format!("{} (no start time)", calendar(details)),
        },
        "EventTrigger" => format!(
            "On event {}",
            subscription(text(details, "Subscription").unwrap_or_default())
        ),
        "SessionStateChangeTrigger" => {
            let state = match text(details, "StateChange").map(str::trim) {
                Some("ConsoleConnect") => "console connect".to_owned(),
                Some("ConsoleDisconnect") => "console disconnect".to_owned(),
                Some("RemoteConnect") => "remote connect".to_owned(),
                Some("RemoteDisconnect") => "remote disconnect".to_owned(),
                Some("SessionLock") => "session lock".to_owned(),
                Some("SessionUnlock") => "session unlock".to_owned(),
                Some(other) => other.to_owned(),
                None => "session state change".to_owned(),
            };
            format!("On {state} of {}", user())
        }
        "WnfStateChangeTrigger" => {
            let mut out = format!(
                "On WNF state change {}",
                text(details, "StateName").unwrap_or("(no state name)")
            );
            if let Some(data) = text(details, "Data") {
                out.push_str(&format!(" with data {data}"));
                if let Some(offset) = text(details, "DataOffset") {
                    out.push_str(&format!(" at offset {offset}"));
                }
            }
            out
        }
        other => other.to_owned(),
    };
    if !matches!(kind, "TimeTrigger" | "CalendarTrigger")
        && let Some(start) = &start
    {
        out.push_str(&format!(", from {start}"));
    }
    if let Some(end) = boundary(details, "EndBoundary") {
        out.push_str(&format!(", until {end}"));
    }
    if let Some(repetition) = details.get("Repetition").and_then(Json::as_object) {
        match text(repetition, "Interval") {
            Some(interval) => {
                out.push_str(&format!(", repeat every {}", duration(interval)));
                match text(repetition, "Duration") {
                    Some(length) => out.push_str(&format!(" for {}", duration(length))),
                    None => out.push_str(" indefinitely"),
                }
            }
            None => out.push_str(", repetition without an interval"),
        }
        if text(repetition, "StopAtDurationEnd").and_then(boolean) == Some(true) {
            out.push_str(", stop at the end of the repetition");
        }
    }
    if let Some(count) = text(details, "NumberOfOccurrences") {
        out.push_str(&format!(", after {count} events"));
        if let Some(period) = text(details, "PeriodOfOccurrence") {
            out.push_str(&format!(" within {}", duration(period)));
        }
    }
    if let Some(delay) = text(details, "Delay") {
        out.push_str(&format!(", delay {}", duration(delay)));
    }
    if let Some(delay) = text(details, "RandomDelay") {
        out.push_str(&format!(", random delay up to {}", duration(delay)));
    }
    if let Some(limit) = text(details, "ExecutionTimeLimit") {
        out.push_str(&match limit.trim() {
            "PT0S" => ", no time limit".to_owned(),
            _ => format!(", time limit {}", duration(limit)),
        });
    }
    match text(details, "Enabled").map(boolean) {
        Some(Some(false)) => out.push_str(", disabled"),
        Some(None) => out.push_str(&format!(
            ", Enabled {:?}",
            text(details, "Enabled").unwrap_or_default()
        )),
        _ => {}
    }
    out
}

// --- reading a file -----------------------------------------------------------------------------

/// Read a task file. `Err` when it is not a task: empty, not XML, or another root element.
pub(super) fn read(data: &[u8]) -> Result<Task, String> {
    let mut problems = Vec::new();
    let text = decode(data, &mut problems);
    if text.trim().is_empty() {
        return Err(if data.is_empty() {
            "empty".into()
        } else if data.iter().all(|&b| b == 0) {
            "only NUL bytes".into()
        } else {
            "no XML".into()
        });
    }
    let document = parse(&text);
    let Some(root) = document.root else {
        return Err(match document.problems.first() {
            Some(problem) => format!("no XML element ({problem})"),
            None => "no XML element".into(),
        });
    };
    if root.foreign || root.name != "Task" {
        return Err(format!(
            "the root element is <{}>, not <Task>",
            short(&root.qname, 64)
        ));
    }
    problems.extend(document.problems);
    let mut reader = Reader {
        text: &text,
        unknown: Vec::new(),
        unknown_omitted: 0,
        problems,
    };
    let mut task = Task {
        format: "XML",
        ..Default::default()
    };
    reader.task(&root, &mut task);
    if reader.unknown_omitted > 0 {
        reader.problems.push(format!(
            "{} more unknown elements and attributes were not kept",
            reader.unknown_omitted
        ));
    }
    task.unknown = reader.unknown;
    task.problems = reader.problems;
    Ok(task)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn utf16le(text: &str) -> Vec<u8> {
        let mut out = vec![0xFF, 0xFE];
        out.extend(text.encode_utf16().flat_map(u16::to_le_bytes));
        out
    }

    const FULL: &str = r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.4" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo>
    <Date>2024-03-05T09:14:22.1234567</Date>
    <Author>HOST01\analyst</Author>
    <URI>\Updater</URI>
  </RegistrationInfo>
  <Triggers>
    <CalendarTrigger id="weekly">
      <StartBoundary>2024-03-05T09:00:00+09:00</StartBoundary>
      <ScheduleByWeek><WeeksInterval>2</WeeksInterval><DaysOfWeek><Monday /><Friday /></DaysOfWeek></ScheduleByWeek>
    </CalendarTrigger>
    <LogonTrigger><Enabled>false</Enabled><UserId>S-1-5-18</UserId><Delay>PT30S</Delay></LogonTrigger>
  </Triggers>
  <Principals>
    <Principal id="Author"><UserId>S-1-5-18</UserId><RunLevel>HighestAvailable</RunLevel></Principal>
  </Principals>
  <Settings><Enabled>false</Enabled><IdleSettings><StopOnIdleEnd>true</StopOnIdleEnd></IdleSettings><Fancy>1</Fancy></Settings>
  <Actions Context="Author">
    <Exec><Command>C:\Tools\a &amp; b.exe</Command><Arguments>-x</Arguments></Exec>
    <ComHandler><ClassId>{00000000-0000-0000-0000-000000000001}</ClassId><Data><![CDATA[run]]></Data></ComHandler>
  </Actions>
</Task>"#;

    #[test]
    fn every_section_is_read_from_utf16() {
        let task = read(&utf16le(FULL)).unwrap();
        assert!(task.problems.is_empty(), "{:?}", task.problems);
        assert_eq!(task.format_version.as_deref(), Some("1.4"));
        assert_eq!(
            task.registration_date.as_deref(),
            Some("2024-03-05T09:14:22.1234567")
        );
        assert_eq!(task.registration_time_zone.as_deref(), Some("Local"));
        assert_eq!(task.enabled, Some(false));
        assert_eq!(task.hidden, Some(false));
        assert_eq!(task.triggers.len(), 2);
        assert_eq!(
            task.triggers[0].summary,
            "Every 2 weeks on Monday and Friday from 2024-03-05T09:00:00+09:00"
        );
        assert_eq!(task.triggers[0].details["StartBoundaryTimeZone"], "+09:00");
        assert_eq!(
            task.triggers[1].summary,
            "At logon of NT AUTHORITY\\SYSTEM, delay 30 seconds, disabled"
        );
        assert_eq!(task.actions.len(), 2);
        assert_eq!(
            task.actions[0].command.as_deref(),
            Some(r"C:\Tools\a & b.exe")
        );
        assert_eq!(task.actions[0].details["Args"], "-x");
        assert_eq!(task.actions[1].data.as_deref(), Some("run"));
        assert_eq!(task.principals[0].details["User"], "NT AUTHORITY\\SYSTEM");
        assert_eq!(task.unknown, ["Task/Settings: <Fancy>1</Fancy>"]);
    }

    #[test]
    fn a_file_cut_short_keeps_what_was_read() {
        let cut = &FULL[..FULL.find("<Arguments>").unwrap() + 13];
        let task = read(cut.as_bytes()).unwrap();
        assert_eq!(task.actions.len(), 1);
        assert_eq!(
            task.actions[0].command.as_deref(),
            Some(r"C:\Tools\a & b.exe")
        );
        assert_eq!(task.actions[0].args.as_deref(), Some("-x"));
        assert!(
            task.problems
                .iter()
                .any(|p| p.starts_with("The XML ends inside Task/Actions/Exec/Arguments")),
            "{:?}",
            task.problems
        );
        // A mismatched end tag stops the reading where it is.
        let bad = FULL.replace("</Author>", "</Writer>");
        let task = read(bad.as_bytes()).unwrap();
        assert!(task.problems[0].starts_with("The XML is not well-formed at line 5"));
        assert!(
            task.problems[0].contains("expected `</Author>`, but `</Writer>` was found"),
            "{}",
            task.problems[0]
        );
        assert!(task.actions.is_empty());
        assert_eq!(task.author.as_deref(), Some("HOST01\\analyst"));
    }

    #[test]
    fn files_that_are_not_tasks_are_refused() {
        assert_eq!(read(b"").unwrap_err(), "empty");
        assert_eq!(read(&[0; 16]).unwrap_err(), "only NUL bytes");
        assert!(read(b"<QueryList/>").unwrap_err().contains("<QueryList>"));
        assert!(read(b"MZ\x90\x00binary").unwrap_err().starts_with("no XML"));
        // A <Task> root in another namespace (a damaged xmlns) is read, with a problem.
        let damaged = r#"<Task xmlns="htt?://schemas"><Actions><Exec><Command>a</Command></Exec></Actions></Task>"#;
        let task = read(damaged.as_bytes()).unwrap();
        assert_eq!(task.actions[0].command.as_deref(), Some("a"));
        assert!(task.problems[0].starts_with("The root element's namespace is"));
    }

    #[test]
    fn namespace_resets_cannot_supply_settings_or_actions() {
        let xml = r#"<Task xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
            <Settings><Hidden xmlns="">true</Hidden><Hidden>false</Hidden></Settings>
            <Actions><Exec xmlns=""><Command>other</Command></Exec>
                <Exec><Command>actual</Command></Exec></Actions></Task>"#;
        let task = read(xml.as_bytes()).unwrap();
        assert_eq!(task.hidden, Some(false));
        assert_eq!(task.actions.len(), 1);
        assert_eq!(task.actions[0].command.as_deref(), Some("actual"));
        assert_eq!(task.unknown.len(), 2);
        assert!(task.unknown[0].contains(r#"<Hidden xmlns="">true</Hidden>"#));
        assert!(task.unknown[1].contains("<Command>other</Command>"));
        assert!(task.problems.is_empty(), "{:?}", task.problems);
    }

    #[test]
    fn incomplete_settings_do_not_imply_defaults() {
        let task = read(b"<Task><RegistrationInfo><Author>partial").unwrap();
        assert_eq!((task.enabled, task.hidden), (None, None));
        let task = read(b"<Task><Settings><Enabled>false</Enabled>").unwrap();
        assert_eq!((task.enabled, task.hidden), (Some(false), None));
        assert!(!task.problems.iter().any(|p| p.contains("Settings/Hidden")));
        // Both complete settings and a complete task with no settings establish defaults.
        for xml in ["<Task><Settings/><Actions>", "<Task><Actions/></Task>"] {
            let task = read(xml.as_bytes()).unwrap();
            assert_eq!((task.enabled, task.hidden), (Some(true), Some(false)));
        }
    }

    #[test]
    fn bomless_utf16_with_leading_whitespace_and_compatibility_setting() {
        let xml = "\r\n  <Task><Settings><Compatibility>TaskSchedulerV2</Compatibility></Settings><Actions><Exec><Command>日本語</Command></Exec></Actions></Task>";
        for bytes in [
            xml.encode_utf16()
                .flat_map(u16::to_le_bytes)
                .collect::<Vec<_>>(),
            xml.encode_utf16().flat_map(u16::to_be_bytes).collect(),
        ] {
            let task = read(&bytes).unwrap();
            assert_eq!(task.actions[0].command.as_deref(), Some("日本語"));
            // Windows 7 writes Compatibility in some of its own tasks, even alongside
            // Task/@version, so it isn't reported as XML the schema doesn't have.
            assert_eq!(task.settings["Compatibility"], "TaskSchedulerV2");
            assert!(task.unknown.is_empty());
        }
    }

    #[test]
    fn repeated_unresolved_references_keep_the_text_and_bound_the_warnings() {
        let body = "&unknown;".repeat(100);
        let xml =
            format!("<Task>\n<Actions><Exec><Command>{body}</Command></Exec></Actions></Task>");
        let task = read(xml.as_bytes()).unwrap();
        assert_eq!(task.actions[0].command.as_ref(), Some(&body));
        assert!(task.problems[0].contains("line 2"));
        assert!(task.problems.len() < 100);
        assert!(task.problems.last().unwrap().contains("more unresolved"));
    }

    #[test]
    fn entities_and_doctypes_are_not_expanded() {
        let xml = r#"<!DOCTYPE Task [<!ENTITY x SYSTEM "file:///etc/passwd">]><Task><Actions><Exec><Command>&x;</Command></Exec></Actions></Task>"#;
        let task = read(xml.as_bytes()).unwrap();
        assert_eq!(task.actions[0].command.as_deref(), Some("&x;"));
        assert_eq!(task.problems.len(), 2, "{:?}", task.problems);
    }

    #[test]
    fn time_zones_and_durations() {
        assert_eq!(time_zone("2024-03-05T09:00:00").as_deref(), Some("Local"));
        assert_eq!(
            time_zone("2024-03-05T09:00:00.000Z").as_deref(),
            Some("UTC")
        );
        assert_eq!(
            time_zone("2013-12-31T16:00:00-08:00").as_deref(),
            Some("-08:00")
        );
        assert_eq!(time_zone("2024-03-05"), None);
        assert_eq!(time_zone("2024-03-05T09:00:00+15:00"), None);
        assert_eq!(time_zone("soon"), None);
        assert_eq!(duration("PT5M"), "5 minutes");
        assert_eq!(duration("P1DT1H30M"), "1 day 1 hour 30 minutes");
        assert_eq!(duration("PT0.5S"), "0.5 seconds");
        assert_eq!(duration("PT"), "PT");
        assert_eq!(duration("P1H"), "P1H");
        assert_eq!(duration("1 hour"), "1 hour");
    }

    #[test]
    fn subscriptions_show_their_queries() {
        let query = "<QueryList><Query Id=\"0\" Path=\"System\"><Select Path=\"System\">*[System[EventID=1]]</Select><Suppress Path=\"System\">*[System[Level=4]]</Suppress></Query></QueryList>";
        assert_eq!(
            subscription(query),
            "System: *[System[EventID=1]] except System: *[System[Level=4]]"
        );
        assert_eq!(subscription("not  a\nquery"), "not a query");
    }
}
