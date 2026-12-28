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

//! Size reductions that keep every timestamp and what it means. `Details` leaves out values
//! that are defaults or repeat another column, an 8.3 short name whose FN times repeat its long
//! name's is recorded on the long name's events, and `--merge-times` puts one record's events at
//! the same time in one row.

use super::adapters::FileNameId;
use super::model::{ArtifactCounts, Event, SortRow, TimeWindow, fingerprint};
use serde_json::{Map, Value};
use std::io;

/// The message a timeline viewer would show anyway: the meaning and the path.
pub fn message_for(title: &str, path: &str) -> String {
    if path.is_empty() {
        title.to_string()
    } else {
        format!("{title}: {}", path.chars().take(1024).collect::<String>())
    }
}

/// Whether `Message` only repeats `TimestampType` and `Path` (or `TimestampType` alone).
pub fn derived_message(event: &Event) -> bool {
    event.message == message_for(&event.timestamp_type, &event.path)
}

/// Whether the native profile leaves `Message` empty: it is exactly `TimestampType: Path`. A
/// message that is only the label stays, so an empty cell always means `TimestampType: Path`.
pub fn omitted_message(event: &Event) -> bool {
    !event.path.is_empty() && derived_message(event)
}

/// Record IDs of unresolved sources end with the input record; MFT grouping ignores it.
fn without_unresolved_record(record_id: &str) -> &str {
    record_id
        .rsplit_once(";UnresolvedSourceRecord=")
        .map_or(record_id, |(id, _)| id)
}

/// The recorded number of fractional digits as the unit of the last digit.
fn precision_code(text: &str) -> Option<&'static str> {
    let digits = if text == "second" {
        0
    } else {
        let (count, rest) = text.split_once(' ')?;
        if !rest.starts_with("fractional decimal digits") {
            return None;
        }
        count.parse::<usize>().ok()?
    };
    [
        "1s", "100ms", "10ms", "1ms", "100us", "10us", "1us", "100ns", "10ns", "1ns",
    ]
    .get(digits)
    .copied()
}

/// Whether `original` is `timestamp` written with fewer fractional digits, so the timestamp and
/// `TimePrecision` restore it exactly.
fn restates(original: &str, timestamp: &str) -> bool {
    let Some(body) = original.strip_suffix('Z') else {
        return false;
    };
    let (seconds, fraction) = match body.split_once('.') {
        Some((_, "")) => return false,
        Some((seconds, fraction)) => (seconds, fraction),
        None => (body, ""),
    };
    let shape = seconds.len() == 19
        && seconds.bytes().enumerate().all(|(i, b)| match i {
            4 | 7 => b == b'-',
            10 => b == b'T',
            13 | 16 => b == b':',
            _ => b.is_ascii_digit(),
        });
    shape
        && fraction.len() <= 9
        && fraction.bytes().all(|b| b.is_ascii_digit())
        && timestamp == format!("{seconds}.{fraction:0<9}Z")
}

fn is_bool(value: Option<&Value>, expected: bool) -> bool {
    match value {
        Some(Value::Bool(b)) => *b == expected,
        Some(Value::String(s)) => s.eq_ignore_ascii_case(if expected { "true" } else { "false" }),
        _ => false,
    }
}

fn number_text(value: Option<&Value>) -> Option<String> {
    match value? {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

/// Leave out `Details` values that are defaults or repeat another column. The documentation
/// lists every default, so an absent key still has a defined meaning.
pub fn trim(event: &mut Event) {
    let details = &mut event.details;
    if details.get("Location").and_then(Value::as_str) == Some("") {
        details.shift_remove("Location");
    }
    if is_bool(details.get("RawSourceAvailable"), true) {
        details.shift_remove("RawSourceAvailable");
    }
    if details.get("TimeBasis").and_then(Value::as_str) == Some("Explicit UTC offset") {
        details.shift_remove("TimeBasis");
    }
    if details
        .get("Image")
        .and_then(Value::as_str)
        .is_some_and(|image| {
            !image.contains("!/")
                && event
                    .source_file
                    .strip_prefix(image)
                    .is_some_and(|rest| rest.starts_with("!/"))
        })
    {
        details.shift_remove("Image");
    }
    if details
        .get("OriginalTimestamp")
        .and_then(Value::as_str)
        .is_some_and(|original| restates(original, &event.timestamp))
    {
        details.shift_remove("OriginalTimestamp");
    }
    if let Some(code) = details
        .get("TimePrecision")
        .and_then(Value::as_str)
        .and_then(precision_code)
    {
        details.insert("TimePrecision".into(), Value::from(code));
    }
    if event.artifact == "mft" {
        mft_defaults(&event.record_id, details);
    }
}

/// MFT flags are listed only when set, and the entry and sequence numbers only when the record
/// ID does not already hold them.
fn mft_defaults(record_id: &str, details: &mut Map<String, Value>) {
    if let (Some(entry), Some(sequence)) = (
        number_text(details.get("EntryNum")),
        number_text(details.get("SN")),
    ) {
        let id = format!("MFT:{entry}:{sequence}");
        if record_id == id || record_id.starts_with(&format!("{id}:")) {
            details.shift_remove("EntryNum");
            details.shift_remove("SN");
        }
    }
    for key in ["HasADS", "uSecZeros", "SI<FN", "Copied"] {
        if is_bool(details.get(key), false) {
            details.shift_remove(key);
        }
    }
    if is_bool(details.get("InUse"), true) {
        details.shift_remove("InUse");
    }
    if details.get("SI-Flags").and_then(Value::as_str) == Some("None") {
        details.shift_remove("SI-Flags");
    }
}

/// `MFT:<entry>:<sequence>`, shared by every event of one MFT entry. Records without both
/// numbers are not grouped.
fn mft_entry(record_id: &str) -> Option<String> {
    let mut parts = without_unresolved_record(record_id).splitn(4, ':');
    (parts.next()? == "MFT").then_some(())?;
    let entry = parts.next().filter(|p| !p.is_empty())?;
    let sequence = parts.next().filter(|p| !p.is_empty())?;
    Some(format!("MFT:{entry}:{sequence}"))
}

/// Whether two events of different filename attributes say the same thing apart from the name.
fn same_but_name(a: &Event, b: &Event) -> bool {
    const NAME_FIELDS: [&str; 4] = ["Type", "NameType", "InputRecord", "Location"];
    let parent = |path: &str| path.rsplit_once('\\').map(|(parent, _)| parent.to_string());
    // Native records number their attributes (`Attributes[3].Data.Created`); compare the field.
    let field = |source: &str| source.rsplit('.').next().unwrap_or_default().to_string();
    a.timestamp == b.timestamp
        && a.timestamp_type == b.timestamp_type
        && a.computer == b.computer
        && a.user == b.user
        && a.source_file == b.source_file
        && field(&a.source_field) == field(&b.source_field)
        && parent(&a.path) == parent(&b.path)
        && a.details.len()
            - NAME_FIELDS
                .iter()
                .filter(|k| a.details.contains_key(**k))
                .count()
            == b.details.len()
                - NAME_FIELDS
                    .iter()
                    .filter(|k| b.details.contains_key(**k))
                    .count()
        && a.details
            .iter()
            .filter(|(k, _)| !NAME_FIELDS.contains(&k.as_str()))
            .all(|(k, v)| b.details.get(k) == Some(v))
}

/// Removes an 8.3 short name's FN events when the long name in the same directory has the same
/// times, and records the short name on the long name's events instead.
fn short_names(events: &mut Vec<SortRow>, window: TimeWindow) -> u64 {
    struct Attribute {
        id: String,
        name: FileNameId,
        events: Vec<usize>,
    }
    let mut attributes: Vec<Attribute> = Vec::new();
    for (index, row) in events.iter().enumerate() {
        if !row.event.timestamp_type.starts_with("MFT FN ") {
            continue;
        }
        let Some(name) = FileNameId::parse(without_unresolved_record(&row.event.record_id)) else {
            continue;
        };
        match attributes.iter_mut().find(|a| a.id == row.event.record_id) {
            Some(attribute) => attribute.events.push(index),
            None => attributes.push(Attribute {
                id: row.event.record_id.clone(),
                name,
                events: vec![index],
            }),
        }
    }
    // Match the original attributes in both directions. Two hard links can have the same
    // parent and all four FN times. Input order cannot establish which one owns a DOS name.
    let mut candidates = vec![None; attributes.len()];
    let mut match_count = vec![0; attributes.len()];
    for (s, short) in attributes
        .iter()
        .enumerate()
        .filter(|(_, a)| a.name.is_dos())
    {
        // Repeated timestamp meanings indicate multiple observations of the same attribute ID.
        // Keep their individual records rather than folding them onto the first observation.
        if short.events.len() > 4
            || short.events.iter().enumerate().any(|(i, current)| {
                short.events[..i].iter().any(|previous| {
                    events[*previous].event.timestamp_type == events[*current].event.timestamp_type
                })
            })
        {
            continue;
        }
        // Unique matching alone can still pair a short name with another hard link's long name
        // whose times happen to match. Fold only when the directory holds exactly one long and
        // one short name of this entry, as for a file without other hard links there.
        let in_directory = |long: bool| {
            attributes
                .iter()
                .filter(|a| {
                    a.name.parent == short.name.parent
                        && if long {
                            a.name.is_long()
                        } else {
                            a.name.is_dos()
                        }
                })
                .count()
        };
        if in_directory(true) != 1 || in_directory(false) != 1 {
            continue;
        }
        for (l, long) in attributes
            .iter()
            .enumerate()
            .filter(|(_, a)| a.name.is_long())
        {
            if long.name.parent == short.name.parent
                && long.events.len() == short.events.len()
                && short.events.iter().all(|s| {
                    long.events
                        .iter()
                        .any(|l| same_but_name(&events[*s].event, &events[*l].event))
                })
            {
                candidates[s] = Some(l);
                match_count[s] += 1;
                match_count[l] += 1;
            }
        }
    }

    let mut remove = vec![false; events.len()];
    let mut removed = 0;
    for (s, candidate) in candidates.into_iter().enumerate() {
        let Some(l) = candidate else { continue };
        if match_count[s] != 1 || match_count[l] != 1 {
            continue;
        }
        let short = &attributes[s];
        let long = &attributes[l];
        for &short_index in &short.events {
            let short_row = &events[short_index];
            let long_index = *long
                .events
                .iter()
                .find(|&&i| events[i].event.timestamp_type == short_row.event.timestamp_type)
                .unwrap(); // The bijection was checked above.
            let long_row = &events[long_index];
            let mut refs = Map::new();
            refs.insert("ShortName".into(), Value::from(short.name.name.clone()));
            for (key, alias_key) in [
                ("InputRecord", "ShortNameInputRecord"),
                ("Location", "ShortNameLocation"),
            ] {
                if short_row.event.details.get(key) != long_row.event.details.get(key) {
                    refs.insert(
                        alias_key.into(),
                        short_row
                            .event
                            .details
                            .get(key)
                            .cloned()
                            .unwrap_or_else(|| Value::from("")),
                    );
                }
            }
            if short_row.event.source_field != long_row.event.source_field {
                refs.insert(
                    "ShortNameSourceField".into(),
                    Value::from(short_row.event.source_field.clone()),
                );
            }
            // Sorted consolidation must not discard the reference to another folded observation.
            let identity =
                fingerprint(&[&long_row.identity, &short_row.identity, &short_row.origin]);
            removed += u64::from(window.contains(short_row.time));
            remove[short_index] = true;
            events[long_index].event.details.extend(refs);
            events[long_index].identity = identity;
        }
    }
    let mut flags = remove.into_iter();
    events.retain(|_| !flags.next().unwrap());
    removed
}

/// Puts one record's events at the same time in one row when nothing but the meaning and the
/// source field differs. `TimestampType` and `SourceField` list every merged value.
fn merge_times(events: Vec<SortRow>) -> (Vec<SortRow>, u64) {
    let mut rows: Vec<(SortRow, bool)> = Vec::with_capacity(events.len());
    let mut merged = 0;
    for row in events {
        let derived = derived_message(&row.event);
        let target = rows.iter_mut().find(|(first, first_derived)| {
            let (a, b) = (&first.event, &row.event);
            first.time == row.time
                && a.timestamp == b.timestamp
                && a.computer == b.computer
                && a.artifact == b.artifact
                && a.user == b.user
                && a.path == b.path
                && a.source_file == b.source_file
                && a.record_id == b.record_id
                && a.details == b.details
                && (if *first_derived {
                    derived
                } else {
                    !derived && a.message == b.message
                })
                && !a
                    .timestamp_type
                    .split(" | ")
                    .any(|label| label == b.timestamp_type)
        });
        match target {
            Some((first, _)) => {
                first.event.timestamp_type = format!(
                    "{} | {}",
                    first.event.timestamp_type, row.event.timestamp_type
                );
                first.event.source_field =
                    format!("{} | {}", first.event.source_field, row.event.source_field);
                first.identity = fingerprint(&[&first.identity, &row.identity]);
                merged += 1;
            }
            None => rows.push((row, derived)),
        }
    }
    let rows = rows
        .into_iter()
        .map(|(mut row, derived)| {
            if derived {
                row.event.message = message_for(&row.event.timestamp_type, &row.event.path);
            }
            row
        })
        .collect();
    (rows, merged)
}

/// Applies the reductions to one input file's events in projection order. MFT events wait until
/// their entry ends, because an entry's filename attributes can arrive as separate CSV rows.
pub struct Compactor {
    merge: bool,
    window: TimeWindow,
    entry: Option<String>,
    pending: Vec<SortRow>,
    /// Short-name duplicates and merged events per artifact.
    pub counts: ArtifactCounts,
}

impl Compactor {
    pub fn new(merge: bool, window: TimeWindow) -> Self {
        Self {
            merge,
            window,
            entry: None,
            pending: Vec::new(),
            counts: ArtifactCounts::new(),
        }
    }

    /// One input record's events.
    pub fn record(
        &mut self,
        mut events: Vec<SortRow>,
        out: &mut dyn FnMut(SortRow) -> io::Result<()>,
    ) -> io::Result<()> {
        if events.is_empty() {
            return Ok(());
        }
        for row in &mut events {
            trim(&mut row.event);
        }
        let entry = (events[0].event.artifact == "mft")
            .then(|| mft_entry(&events[0].event.record_id))
            .flatten();
        if entry.is_some()
            && entry == self.entry
            && self
                .pending
                .first()
                .is_none_or(|e| e.event.shadow == events[0].event.shadow)
        {
            self.pending.extend(events);
            return Ok(());
        }
        self.flush(out)?;
        if entry.is_some() {
            self.entry = entry;
            self.pending = events;
            Ok(())
        } else {
            self.deliver(events, out)
        }
    }

    /// Writes the waiting MFT entry; call after each input's last record.
    pub fn flush(&mut self, out: &mut dyn FnMut(SortRow) -> io::Result<()>) -> io::Result<()> {
        self.entry = None;
        let mut events = std::mem::take(&mut self.pending);
        if events.is_empty() {
            return Ok(());
        }
        let removed = short_names(&mut events, self.window);
        if removed > 0 {
            self.counts
                .entry("mft".into())
                .or_default()
                .short_name_duplicates += removed;
        }
        self.deliver(events, out)
    }

    fn deliver(
        &mut self,
        mut events: Vec<SortRow>,
        out: &mut dyn FnMut(SortRow) -> io::Result<()>,
    ) -> io::Result<()> {
        // MFT FN events outside --timeline-start/--timeline-end arrive only so that short names
        // can be compared; none of them is written, whichever path the record took.
        events.retain(|row| self.window.contains(row.time));
        let events = if self.merge && !events.is_empty() {
            let artifact = events[0].event.artifact.clone();
            let (events, merged) = merge_times(events);
            if merged > 0 {
                self.counts.entry(artifact).or_default().merged_events += merged;
            }
            events
        } else {
            events
        };
        for row in events {
            out(row)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::super_timeline::model::Point;
    use serde_json::json;

    const TIME: &str = "2026-10-20T08:46:38.200166800Z";

    fn row(label: &str, id: &str, path: &str, details: Value) -> SortRow {
        SortRow {
            time: Point {
                seconds: 1,
                nanos: 0,
            },
            identity: format!("{id}{label}"),
            origin: String::new(),
            event: Event {
                shadow: None,
                timestamp: TIME.into(),
                computer: "HOST".into(),
                artifact: "mft".into(),
                timestamp_type: label.into(),
                user: String::new(),
                path: path.into(),
                message: message_for(label, path),
                source_file: "./image.vhdx!/C/$MFT".into(),
                source_field: label.rsplit(' ').next().unwrap().into(),
                record_id: id.into(),
                details: details.as_object().unwrap().clone(),
            },
        }
    }

    fn run(compactor: &mut Compactor, records: Vec<Vec<SortRow>>) -> Vec<SortRow> {
        let mut out = Vec::new();
        for record in records {
            compactor
                .record(record, &mut |row| {
                    out.push(row);
                    Ok(())
                })
                .unwrap();
        }
        compactor
            .flush(&mut |row| {
                out.push(row);
                Ok(())
            })
            .unwrap();
        out
    }

    #[test]
    fn details_leave_out_defaults_and_repeated_values_only() {
        let mut event = row(
            "MFT SI Created",
            "MFT:42:3",
            r".\x.exe",
            json!({"InUse":"True","EntryNum":"42","SN":"3","HasADS":"False","uSecZeros":"True",
                "SI<FN":false,"Copied":"False","SI-Flags":"None","Image":"./image.vhdx",
                "OriginalTimestamp":"2026-10-20T08:46:38.2001668Z",
                "TimePrecision":"7 fractional decimal digits","TimeBasis":"Explicit UTC offset",
                "ParsedFile":"./HOST/MFT.csv","InputRecord":7,"Location":"","RawSourceAvailable":true}),
        )
        .event;
        trim(&mut event);
        assert_eq!(
            Value::Object(event.details),
            json!({"uSecZeros":"True","TimePrecision":"100ns","ParsedFile":"./HOST/MFT.csv","InputRecord":7})
        );

        // Values that carry information stay, in their original order.
        let mut event = row(
            "MFT SI Created",
            "MFT:42:3",
            r".\x.exe",
            json!({"InUse":"False","EntryNum":"41","SN":"3","Image":"./other.vhdx",
                "OriginalTimestamp":"2026-10-20T17:46:38.2001668+09:00",
                "TimePrecision":"day","TimeBasis":"UTC defined by artifact/field",
                "Location":"[3]","RawSourceAvailable":false}),
        )
        .event;
        let before = event.details.clone();
        trim(&mut event);
        assert_eq!(event.details, before);
    }

    #[test]
    fn an_original_timestamp_is_dropped_only_when_the_timestamp_restores_it() {
        assert!(restates(
            "2026-10-20T08:46:38Z",
            "2026-10-20T08:46:38.000000000Z"
        ));
        assert!(restates("2026-10-20T08:46:38.2001668Z", TIME));
        assert!(restates("2026-10-20T08:46:38.200166800Z", TIME));
        for kept in [
            "2026-10-20T17:46:38.2001668+09:00",
            "2026-10-20T08:46:38.2001668+00:00",
            "2026-10-20 08:46:38.2001668Z",
            "2026-10-20T08:46:38.2001668z",
            "2026-10-20T08:46:38.Z",
            "2026-10-20T08:46:38.2001669Z",
            "133000000000000000",
        ] {
            assert!(!restates(kept, TIME), "{kept}");
        }
        assert_eq!(precision_code("second"), Some("1s"));
        assert_eq!(precision_code("3 fractional decimal digits"), Some("1ms"));
        assert_eq!(
            precision_code("7 fractional decimal digits (FILETIME)"),
            Some("100ns")
        );
        assert_eq!(precision_code("day"), None);
    }

    fn fn_events(name: &str, namespace: &str, created: &str) -> Vec<SortRow> {
        ["MFT FN Data modified", "MFT FN Created"]
            .into_iter()
            .map(|label| {
                let mut r = row(
                    label,
                    &format!("MFT:42:3:FN:{name}:{namespace}:5:5"),
                    &format!(r".\Windows\{name}"),
                    json!({"Type":namespace,"ParsedFile":"./HOST/MFT.csv","InputRecord":1}),
                );
                if label.ends_with("Created") {
                    r.event.timestamp = created.into();
                }
                r
            })
            .collect()
    }

    #[test]
    fn short_name_times_that_repeat_the_long_name_are_kept_once() {
        let mut compactor = Compactor::new(false, Default::default());
        let out = run(
            &mut compactor,
            vec![
                fn_events("PROGRA~1", "Dos", TIME),
                fn_events("Program Files", "Windows", TIME),
            ],
        );
        assert_eq!(out.len(), 2);
        assert!(
            out.iter()
                .all(|r| r.event.path == r".\Windows\Program Files"
                    && r.event.details["ShortName"] == "PROGRA~1")
        );
        assert_eq!(compactor.counts["mft"].short_name_duplicates, 2);

        // A short name with its own times stays, and so does one in another directory.
        let mut compactor = Compactor::new(false, Default::default());
        let out = run(
            &mut compactor,
            vec![
                fn_events("Program Files", "Windows", TIME),
                fn_events("PROGRA~1", "Dos", "2026-10-21T00:00:00.000000000Z"),
            ],
        );
        assert_eq!(out.len(), 4);
        assert!(
            out.iter()
                .all(|r| r.event.details.get("ShortName").is_none())
        );
        let mut other = fn_events("PROGRA~1", "Dos", TIME);
        for r in &mut other {
            r.event.record_id = "MFT:42:3:FN:PROGRA~1:Dos:6:1".into();
        }
        let out = run(
            &mut Compactor::new(false, Default::default()),
            vec![fn_events("Program Files", "Windows", TIME), other],
        );
        assert_eq!(out.len(), 4);

        // Different entries are never compared.
        let mut next = fn_events("PROGRA~1", "Dos", TIME);
        for r in &mut next {
            r.event.record_id = "MFT:43:3:FN:PROGRA~1:Dos:5:5".into();
        }
        let out = run(
            &mut Compactor::new(false, Default::default()),
            vec![fn_events("Program Files", "Windows", TIME), next],
        );
        assert_eq!(out.len(), 4);
    }

    #[test]
    fn short_names_are_paired_only_when_the_directory_has_one_long_and_one_short_name() {
        // Two hard links in one directory, each with a short name: which short name belongs to
        // which long name is not recorded, so nothing is folded.
        let mut compactor = Compactor::new(false, Default::default());
        let out = run(
            &mut compactor,
            vec![
                fn_events("LongA", "Windows", TIME),
                fn_events("LongB", "Windows", TIME),
                fn_events("LONGA~1", "Dos", TIME),
                fn_events("LONGB~1", "Dos", TIME),
            ],
        );
        assert_eq!(out.len(), 8);
        assert!(
            out.iter()
                .all(|r| r.event.details.get("ShortName").is_none())
        );
        assert!(compactor.counts.is_empty());
    }

    #[test]
    fn records_without_entry_numbers_are_not_held_and_unresolved_ids_still_pair() {
        let mut compactor = Compactor::new(false, Default::default());
        let mut out = Vec::new();
        let mut loose = fn_events("x.txt", "Windows", TIME);
        for r in &mut loose {
            r.event.record_id = "MFT::".into();
        }
        compactor
            .record(loose, &mut |row| {
                out.push(row);
                Ok(())
            })
            .unwrap();
        assert_eq!(
            out.len(),
            2,
            "delivered without waiting for the entry to end"
        );

        // Unresolved sources append the input record to the record ID.
        let records = [("Program Files", "Windows", 1), ("PROGRA~1", "Dos", 2)]
            .into_iter()
            .map(|(name, namespace, record)| {
                let mut events = fn_events(name, namespace, TIME);
                for r in &mut events {
                    r.event.record_id = format!(
                        "MFT:42:3:FN:{name}:{namespace}:5:5;UnresolvedSourceRecord={record}:"
                    );
                }
                events
            })
            .collect();
        let out = run(&mut Compactor::new(false, Default::default()), records);
        assert_eq!(out.len(), 2);
        assert!(
            out.iter()
                .all(|r| r.event.details["ShortName"] == "PROGRA~1")
        );
    }

    #[test]
    fn events_outside_the_time_window_are_never_written() {
        let window = TimeWindow {
            start: Some(Point {
                seconds: 2,
                nanos: 0,
            }),
            end: None,
        };
        // A record without entry numbers is not held, and still loses its out-of-window events.
        let mut loose = fn_events("x.txt", "Windows", TIME);
        for r in &mut loose {
            r.event.record_id = "MFT::".into();
        }
        let out = run(&mut Compactor::new(false, window), vec![loose]);
        assert!(out.is_empty());
        let out = run(
            &mut Compactor::new(false, window),
            vec![fn_events("Program Files", "Windows", TIME)],
        );
        assert!(out.is_empty());
    }

    #[test]
    fn only_a_message_that_repeats_type_and_path_is_omitted() {
        let mut event = row("MFT SI Created", "MFT:42:3", r".\x.exe", json!({})).event;
        assert!(omitted_message(&event));
        event.path.clear();
        event.message = event.timestamp_type.clone();
        assert!(derived_message(&event));
        assert!(!omitted_message(&event));
        event.message = "Rule title".into();
        assert!(!derived_message(&event));
    }

    #[test]
    fn an_image_path_containing_the_separator_is_kept() {
        let mut event = row(
            "MFT SI Created",
            "MFT:42:3",
            r".\x.exe",
            json!({"Image":"./case!/disk.E01"}),
        )
        .event;
        event.source_file = "./case!/disk.E01!/C/$MFT".into();
        trim(&mut event);
        assert_eq!(event.details["Image"], "./case!/disk.E01");
        event.details.insert("Image".into(), json!("./disk.E01"));
        event.source_file = "./disk.E01!C/$MFT".into();
        trim(&mut event);
        assert_eq!(event.details["Image"], "./disk.E01");
    }

    #[test]
    fn filename_ids_are_read_from_both_ends() {
        let id = FileNameId::parse("MFT:42:3:FN:a:b.txt:Posix:5:7").unwrap();
        assert_eq!(id.name, "a:b.txt");
        assert_eq!(id.namespace, "Posix");
        assert_eq!(id.parent, ("5".to_string(), "7".to_string()));
        assert!(FileNameId::parse("MFT:42:3").is_none());
        assert!(FileNameId::parse("MFT:42:3:Slack:10:0").is_none());
        assert!(
            FileNameId::parse("MFT:42:3:FN:PROGRA~1:DOS:5:5")
                .unwrap()
                .is_dos()
        );
        assert!(
            FileNameId::parse("MFT:42:3:FN:x:Win32:5:5")
                .unwrap()
                .is_long()
        );
        assert!(
            !FileNameId::parse("MFT:42:3:FN:x:DosWindows:5:5")
                .unwrap()
                .is_long()
        );
    }

    #[test]
    fn merged_rows_list_every_meaning_and_keep_different_details_apart() {
        let si = |label: &str| row(label, "MFT:42:3", r".\x.exe", json!({"InputRecord":1}));
        let mut late = si("MFT SI Accessed");
        late.event.timestamp = "2026-10-21T00:00:00.000000000Z".into();
        late.time.seconds = 2;
        let mut other = si("MFT SI Created");
        other.event.details.insert(
            "OriginalTimestamp".into(),
            json!("2026-10-20T17:46:38.2001668+09:00"),
        );
        let mut compactor = Compactor::new(true, Default::default());
        let out = run(
            &mut compactor,
            vec![vec![
                si("MFT SI Data modified"),
                late,
                si("MFT SI Metadata changed"),
                other,
            ]],
        );
        assert_eq!(out.len(), 3);
        assert_eq!(
            out[0].event.timestamp_type,
            "MFT SI Data modified | MFT SI Metadata changed"
        );
        assert_eq!(out[0].event.source_field, "modified | changed");
        assert_eq!(
            out[0].event.message,
            r"MFT SI Data modified | MFT SI Metadata changed: .\x.exe"
        );
        assert_eq!(out[1].event.timestamp_type, "MFT SI Accessed");
        assert_eq!(out[2].event.timestamp_type, "MFT SI Created");
        assert_eq!(compactor.counts["mft"].merged_events, 1);
    }
}
