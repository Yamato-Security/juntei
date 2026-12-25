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

//! Task Scheduler 1.0 tasks: the binary `.job` files in `Windows\Tasks`, as Microsoft's
//! [MS-TSCH] section 2.4 (.JOB File Format) describes them. A file holds a fixed-length section
//! (versions, the job's UUID, the offsets of its strings and triggers, the settings, the last run's
//! exit code, status and time), then a variable-length section (the running instance count, the
//! application name, parameters, working directory, author and comment, user data, reserved data
//! and the triggers) and an optional job signature. Every field is read into a [`Task`]: the
//! program and its arguments as an `Exec` action, the comment as its description, the triggers
//! in words and in full, and the rest as settings and job details. A `.job` file keeps no run-as
//! account.
//!
//! Every offset, string length and count is checked against the file. A damaged file keeps what
//! could be read, and its problems are listed: a string that runs past the end of the file keeps
//! its readable part, and the triggers are found by the trigger offset when the data before them
//! cannot be read.

use super::{Action, Task, Trigger, xml};
use serde_json::{Map, Value as Json, json};

/// The fixed-length section (FIXDLEN_DATA).
const FIXED_SIZE: usize = 68;
/// Where the strings start: after the fixed-length section and the running instance count.
const STRINGS_AT: usize = FIXED_SIZE + 2;
const TRIGGER_SIZE: usize = 48;
/// Triggers decoded from one file; the others are counted.
const MAX_TRIGGERS: usize = 256;
/// The job signature: its header (two versions) and 64 bytes.
const SIGNATURE_SIZE: usize = 68;
/// Bytes kept, in hexadecimal, of data after the triggers that is not a signature.
const MAX_TRAILING: usize = 4096;

/// Product versions that Windows Vista and later write (MS-TSCH appendix note 11).
const PRODUCTS: &[(u16, &str)] = &[
    (0x0600, "Windows Vista"),
    (0x0601, "Windows 7"),
    (0x0602, "Windows 8"),
    (0x0603, "Windows 8.1"),
    (0x0A00, "Windows 10"),
];

/// The task flags (MS-TSCH section 2.3.7).
const TASK_FLAGS: &[(u32, &str)] = &[
    (0x0000_0001, "TASK_FLAG_INTERACTIVE"),
    (0x0000_0002, "TASK_FLAG_DELETE_WHEN_DONE"),
    (0x0000_0004, "TASK_FLAG_DISABLED"),
    (0x0000_0010, "TASK_FLAG_START_ONLY_IF_IDLE"),
    (0x0000_0020, "TASK_FLAG_KILL_ON_IDLE_END"),
    (0x0000_0040, "TASK_FLAG_DONT_START_IF_ON_BATTERIES"),
    (0x0000_0080, "TASK_FLAG_KILL_IF_GOING_ON_BATTERIES"),
    (0x0000_0100, "TASK_FLAG_RUN_ONLY_IF_DOCKED"),
    (0x0000_0200, "TASK_FLAG_HIDDEN"),
    (0x0000_0400, "TASK_FLAG_RUN_IF_CONNECTED_TO_INTERNET"),
    (0x0000_0800, "TASK_FLAG_RESTART_ON_IDLE_RESUME"),
    (0x0000_1000, "TASK_FLAG_SYSTEM_REQUIRED"),
    (0x0000_2000, "TASK_FLAG_RUN_ONLY_IF_LOGGED_ON"),
    (0x0100_0000, "TASK_APPLICATION_NAME"),
];
const TASK_FLAG_DISABLED: u32 = 0x4;
const TASK_FLAG_HIDDEN: u32 = 0x200;

/// The priority classes, of which the priority holds one (MS-TSCH section 2.4.1).
const PRIORITIES: &[(u32, &str)] = &[
    (0x20, "NORMAL_PRIORITY_CLASS"),
    (0x40, "IDLE_PRIORITY_CLASS"),
    (0x80, "HIGH_PRIORITY_CLASS"),
    (0x100, "REALTIME_PRIORITY_CLASS"),
];

/// The trigger flags (MS-TSCH section 2.4.2.11).
const TRIGGER_FLAGS: &[(u32, &str)] = &[
    (0x1, "TASK_TRIGGER_FLAG_HAS_END_DATE"),
    (0x2, "TASK_TRIGGER_FLAG_KILL_AT_DURATION_END"),
    (0x4, "TASK_TRIGGER_FLAG_DISABLED"),
];
const HAS_END_DATE: u32 = 0x1;
const KILL_AT_DURATION_END: u32 = 0x2;
const TRIGGER_DISABLED: u32 = 0x4;

/// The trigger types, by value (MS-TSCH section 2.4.2.11.1).
const TRIGGER_TYPES: [&str; 8] = [
    "ONCE",
    "DAILY",
    "WEEKLY",
    "MONTHLYDATE",
    "MONTHLYDOW",
    "EVENT_ON_IDLE",
    "EVENT_AT_SYSTEMSTART",
    "EVENT_AT_LOGON",
];
/// A MONTHLYDOW trigger's weeks, from 1 (MS-TSCH section 2.4.2.11.8).
const WEEKS: [&str; 5] = [
    "FIRST_WEEK",
    "SECOND_WEEK",
    "THIRD_WEEK",
    "FOURTH_WEEK",
    "LAST_WEEK",
];
/// The days of the week, by bit from the lowest (MS-TSCH section 2.4.2.11.3).
const DAYS_OF_WEEK: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];

/// The Task Scheduler's HRESULTs (`SCHED_S_*` and `SCHED_E_*`, from winerror.h), which the
/// status, the exit code and the start error can hold.
const SCHED_CODES: &[(u32, &str)] = &[
    (0x0004_1300, "SCHED_S_TASK_READY"),
    (0x0004_1301, "SCHED_S_TASK_RUNNING"),
    (0x0004_1302, "SCHED_S_TASK_DISABLED"),
    (0x0004_1303, "SCHED_S_TASK_HAS_NOT_RUN"),
    (0x0004_1304, "SCHED_S_TASK_NO_MORE_RUNS"),
    (0x0004_1305, "SCHED_S_TASK_NOT_SCHEDULED"),
    (0x0004_1306, "SCHED_S_TASK_TERMINATED"),
    (0x0004_1307, "SCHED_S_TASK_NO_VALID_TRIGGERS"),
    (0x0004_1308, "SCHED_S_EVENT_TRIGGER"),
    (0x8004_1309, "SCHED_E_TRIGGER_NOT_FOUND"),
    (0x8004_130A, "SCHED_E_TASK_NOT_READY"),
    (0x8004_130B, "SCHED_E_TASK_NOT_RUNNING"),
    (0x8004_130C, "SCHED_E_SERVICE_NOT_INSTALLED"),
    (0x8004_130D, "SCHED_E_CANNOT_OPEN_TASK"),
    (0x8004_130E, "SCHED_E_INVALID_TASK"),
    (0x8004_130F, "SCHED_E_ACCOUNT_INFORMATION_NOT_SET"),
    (0x8004_1310, "SCHED_E_ACCOUNT_NAME_NOT_FOUND"),
    (0x8004_1311, "SCHED_E_ACCOUNT_DBASE_CORRUPT"),
    (0x8004_1312, "SCHED_E_NO_SECURITY_SERVICES"),
    (0x8004_1313, "SCHED_E_UNKNOWN_OBJECT_VERSION"),
    (0x8004_1314, "SCHED_E_UNSUPPORTED_ACCOUNT_OPTION"),
    (0x8004_1315, "SCHED_E_SERVICE_NOT_RUNNING"),
    (0x8004_1316, "SCHED_E_UNEXPECTEDNODE"),
    (0x8004_1317, "SCHED_E_NAMESPACE"),
    (0x8004_1318, "SCHED_E_INVALIDVALUE"),
    (0x8004_1319, "SCHED_E_MISSINGNODE"),
    (0x8004_131A, "SCHED_E_MALFORMEDXML"),
    (0x0004_131B, "SCHED_S_SOME_TRIGGERS_FAILED"),
    (0x0004_131C, "SCHED_S_BATCH_LOGON_PROBLEM"),
    (0x8004_131D, "SCHED_E_TOO_MANY_NODES"),
    (0x8004_131E, "SCHED_E_PAST_END_BOUNDARY"),
    (0x8004_131F, "SCHED_E_ALREADY_RUNNING"),
    (0x8004_1320, "SCHED_E_USER_NOT_LOGGED_ON"),
    (0x8004_1321, "SCHED_E_INVALID_TASK_HASH"),
    (0x8004_1322, "SCHED_E_SERVICE_NOT_AVAILABLE"),
    (0x8004_1323, "SCHED_E_SERVICE_TOO_BUSY"),
    (0x8004_1324, "SCHED_E_TASK_ATTEMPTED"),
    (0x0004_1325, "SCHED_S_TASK_QUEUED"),
    (0x8004_1326, "SCHED_E_TASK_DISABLED"),
    (0x8004_1327, "SCHED_E_TASK_NOT_V1_COMPAT"),
    (0x8004_1328, "SCHED_E_START_ON_DEMAND"),
    (0x8004_1329, "SCHED_E_TASK_NOT_UBPM_COMPAT"),
    (0x8004_1330, "SCHED_E_DEPRECATED_FEATURE_USED"),
];

// --- values -------------------------------------------------------------------------------------

fn le16(data: &[u8], at: usize) -> Option<u16> {
    let bytes = data.get(at..at.checked_add(2)?)?;
    Some(u16::from_le_bytes([bytes[0], bytes[1]]))
}

fn le32(data: &[u8], at: usize) -> Option<u32> {
    let bytes = data.get(at..at.checked_add(4)?)?;
    Some(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

/// An HRESULT as the output shows it: its `SCHED_*` name and value (`SCHED_S_TASK_READY
/// (0x00041300)`), or the value alone.
pub(super) fn hresult(value: u32) -> String {
    match SCHED_CODES.iter().find(|(code, _)| *code == value) {
        Some((_, name)) => format!("{name} (0x{value:08x})"),
        None => format!("0x{value:08x}"),
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02X}")).collect()
}

/// The flags of `value` as JSON fields: the value, the names and the bits without a name.
fn flag_fields(map: &mut Map<String, Json>, value: u32, table: &'static [(u32, &'static str)]) {
    let mut names = Vec::new();
    let mut rest = value;
    for &(bit, name) in table {
        if value & bit != 0 {
            names.push(name);
            rest &= !bit;
        }
    }
    map.insert("Flags".into(), json!(format!("0x{value:08x}")));
    map.insert("FlagNames".into(), json!(names));
    if rest != 0 {
        map.insert("UndefinedFlags".into(), json!(format!("0x{rest:08x}")));
    }
}

/// The names of the set bits of a mask, from the lowest bit.
fn names(mask: u32, names: &[&str]) -> Vec<String> {
    names
        .iter()
        .enumerate()
        .filter(|(bit, _)| mask & (1 << bit) != 0)
        .map(|(_, name)| (*name).to_owned())
        .collect()
}

/// A date the format holds as year, month and day; `None` when it is not one. Years are in the
/// range the specification gives (1601 to 30827).
fn date(year: u16, month: u16, day: u16) -> Option<chrono::NaiveDate> {
    if !(1601..=30827).contains(&year) {
        return None;
    }
    chrono::NaiveDate::from_ymd_opt(year.into(), month.into(), day.into())
}

fn ymd(year: u16, month: u16, day: u16) -> String {
    format!("{year:04}-{month:02}-{day:02}")
}

/// Minutes as an `xs:duration` (`P1DT2H30M`), so that triggers are described in the same words
/// as those of task XML.
fn minutes(value: u32) -> String {
    if value == 0 {
        return "PT0M".into();
    }
    let (days, hours, minutes) = (value / 1440, value % 1440 / 60, value % 60);
    let mut out = "P".to_owned();
    if days > 0 {
        out.push_str(&format!("{days}D"));
    }
    if hours > 0 || minutes > 0 {
        out.push('T');
        if hours > 0 {
            out.push_str(&format!("{hours}H"));
        }
        if minutes > 0 {
            out.push_str(&format!("{minutes}M"));
        }
    }
    out
}

// --- reading ------------------------------------------------------------------------------------

struct Reader<'d> {
    data: &'d [u8],
    /// An intact trigger table bounds the variable-length fields.
    fields_end: usize,
    problems: Vec<String>,
}

impl<'d> Reader<'d> {
    /// A specially formatted Unicode string at `at`, named `name` in problems: its text (`None`
    /// when absent, as a count of 0 says) and the offset after it (`None` when it runs past the
    /// end of the file, when the text read up to the end is kept). The text ends at the first
    /// NUL character.
    fn string(&mut self, at: usize, name: &str) -> (Option<String>, Option<usize>) {
        let fields = &self.data[..self.fields_end];
        let Some(count) = le16(fields, at) else {
            self.problems
                .push(format!("The file ends before the length of the {name}"));
            return (None, None);
        };
        if count == 0 {
            return (None, Some(at + 2));
        }
        let start = at + 2;
        let end = start + usize::from(count) * 2;
        let available = &fields[start..end.min(fields.len())];
        let units: Vec<u16> = available
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u16::from_le_bytes(*pair))
            .collect();
        let nul = units.iter().position(|&unit| unit == 0);
        let mut bad = false;
        let text: String = char::decode_utf16(units[..nul.unwrap_or(units.len())].iter().copied())
            .map(|c| {
                c.unwrap_or_else(|_| {
                    bad = true;
                    char::REPLACEMENT_CHARACTER
                })
            })
            .collect();
        if bad {
            self.problems.push(format!(
                "The {name} is not valid UTF-16; U+FFFD replaces the invalid parts"
            ));
        }
        if end > fields.len() {
            let boundary = if end > self.data.len() {
                "the end of the file"
            } else {
                "the start of the triggers"
            };
            self.problems.push(format!(
                "The {name} is {count} characters long, which runs past {boundary}; \
                 its first {} characters were kept",
                text.chars().count()
            ));
            return (Some(text), None);
        }
        match nul {
            None => self
                .problems
                .push(format!("The {name} does not end with a NUL character")),
            Some(at) if units[at..].iter().any(|&unit| unit != 0) => self.problems.push(format!(
                "The {name} has characters after its NUL character, which were not kept"
            )),
            Some(_) => {}
        }
        (Some(text), Some(end))
    }

    /// A size-prefixed block of bytes at `at` (user data or reserved data): its size, its bytes
    /// (those before the end of the file) and the offset after it (`None` when it runs past the
    /// end).
    fn block(&mut self, at: usize, name: &str) -> Option<(u16, &'d [u8], Option<usize>)> {
        let fields = &self.data[..self.fields_end];
        let Some(size) = le16(fields, at) else {
            self.problems
                .push(format!("The file ends before the {name} size"));
            return None;
        };
        let start = at + 2;
        let end = start + usize::from(size);
        let bytes = &fields[start..end.min(fields.len())];
        if end > fields.len() {
            let boundary = if end > self.data.len() {
                "the end of the file"
            } else {
                "the start of the triggers"
            };
            self.problems.push(format!(
                "The {name} size ({size} bytes) runs past {boundary}; {} bytes were kept",
                bytes.len()
            ));
            return Some((size, bytes, None));
        }
        Some((size, bytes, Some(end)))
    }

    /// One 48-byte trigger, the `number`th.
    fn trigger(&mut self, number: usize, t: &[u8]) -> Trigger {
        let w = |at: usize| u16::from_le_bytes([t[at], t[at + 1]]);
        let d = |at: usize| u32::from_le_bytes([t[at], t[at + 1], t[at + 2], t[at + 3]]);
        let (size, reserved1) = (w(0), w(2));
        let begin = (w(4), w(6), w(8));
        let end = (w(10), w(12), w(14));
        let (hour, minute) = (w(16), w(18));
        let (duration, interval, flags, kind) = (d(20), d(24), d(28), d(32));
        let specific = [w(36), w(38), w(40)];
        let (padding, reserved2, reserved3) = (w(42), w(44), w(46));

        let mut details = Map::new();
        let type_name = usize::try_from(kind)
            .ok()
            .and_then(|k| TRIGGER_TYPES.get(k))
            .copied();
        details.insert(
            "Type".into(),
            json!(type_name.map_or_else(|| format!("0x{kind:08x}"), str::to_owned)),
        );
        let begin_valid = date(begin.0, begin.1, begin.2).is_some();
        let time_valid = hour <= 23 && minute <= 59;
        let has_end = flags & HAS_END_DATE != 0;
        let end_valid = date(end.0, end.1, end.2).is_some();
        details.insert("BeginDate".into(), json!(ymd(begin.0, begin.1, begin.2)));
        details.insert("StartTime".into(), json!(format!("{hour:02}:{minute:02}")));
        details.insert(
            "EndDate".into(),
            if has_end || end != (0, 0, 0) {
                json!(ymd(end.0, end.1, end.2))
            } else {
                Json::Null
            },
        );
        details.insert("DurationMinutes".into(), json!(duration));
        details.insert("IntervalMinutes".into(), json!(interval));
        flag_fields(&mut details, flags, TRIGGER_FLAGS);
        if !begin_valid {
            self.problems.push(format!(
                "Trigger {number} begin date is not a date: {}",
                ymd(begin.0, begin.1, begin.2)
            ));
        }
        if !time_valid {
            self.problems.push(format!(
                "Trigger {number} start time is not a time of day: {hour:02}:{minute:02}"
            ));
        }
        if has_end && !end_valid {
            self.problems.push(format!(
                "Trigger {number} end date is not a date: {}",
                ymd(end.0, end.1, end.2)
            ));
        }

        // The trigger in the shape of a task XML trigger, for the same words.
        let mut shaped = Map::new();
        let local = |valid: bool| if valid { json!("Local") } else { Json::Null };
        shaped.insert(
            "StartBoundary".into(),
            json!(format!(
                "{}T{hour:02}:{minute:02}:00",
                ymd(begin.0, begin.1, begin.2)
            )),
        );
        shaped.insert(
            "StartBoundaryTimeZone".into(),
            local(begin_valid && time_valid),
        );
        if has_end {
            shaped.insert("EndBoundary".into(), json!(ymd(end.0, end.1, end.2)));
            shaped.insert("EndBoundaryTimeZone".into(), local(end_valid));
        }
        if interval > 0 || duration > 0 || flags & KILL_AT_DURATION_END != 0 {
            let mut repetition = Map::new();
            if interval > 0 {
                repetition.insert("Interval".into(), json!(minutes(interval)));
            }
            if interval > 0 || duration > 0 {
                repetition.insert("Duration".into(), json!(minutes(duration)));
            }
            if flags & KILL_AT_DURATION_END != 0 {
                repetition.insert("StopAtDurationEnd".into(), json!("true"));
            }
            shaped.insert("Repetition".into(), Json::Object(repetition));
        }
        if flags & TRIGGER_DISABLED != 0 {
            shaped.insert("Enabled".into(), json!("false"));
        }
        let months = names(specific[2].into(), &xml::MONTHS);
        let xml_type = match kind {
            0 => "TimeTrigger".to_owned(),
            1 => {
                details.insert("DaysInterval".into(), json!(specific[0]));
                shaped.insert(
                    "ScheduleByDay".into(),
                    json!({"DaysInterval": specific[0].to_string()}),
                );
                "CalendarTrigger".to_owned()
            }
            2 => {
                let days = names(specific[1].into(), &DAYS_OF_WEEK);
                details.insert("WeeksInterval".into(), json!(specific[0]));
                details.insert("DaysOfWeek".into(), json!(days));
                shaped.insert(
                    "ScheduleByWeek".into(),
                    json!({"WeeksInterval": specific[0].to_string(), "DaysOfWeek": days}),
                );
                "CalendarTrigger".to_owned()
            }
            3 => {
                // Bit 0 is day 1; the highest bit is unused.
                let mask = u32::from(specific[0]) | (u32::from(specific[1]) << 16);
                let days: Vec<u32> = (0..31)
                    .filter(|bit| mask & (1 << bit) != 0)
                    .map(|bit| bit + 1)
                    .collect();
                details.insert("DaysOfMonth".into(), json!(days));
                details.insert("Months".into(), json!(months));
                shaped.insert(
                    "ScheduleByMonth".into(),
                    json!({
                        "DaysOfMonth": days.iter().map(u32::to_string).collect::<Vec<_>>(),
                        "Months": months,
                    }),
                );
                "CalendarTrigger".to_owned()
            }
            4 => {
                let days = names(specific[1].into(), &DAYS_OF_WEEK);
                let week = usize::from(specific[0])
                    .checked_sub(1)
                    .and_then(|i| WEEKS.get(i))
                    .copied();
                if week.is_none() {
                    self.problems.push(format!(
                        "Trigger {number} WhichWeek is not a week the specification has: {}",
                        specific[0]
                    ));
                }
                details.insert(
                    "WhichWeek".into(),
                    week.map_or_else(|| json!(specific[0]), |w| json!(w)),
                );
                details.insert("DaysOfWeek".into(), json!(days));
                details.insert("Months".into(), json!(months));
                let weeks = match specific[0] {
                    5 => "Last".to_owned(),
                    n => n.to_string(),
                };
                shaped.insert(
                    "ScheduleByMonthDayOfWeek".into(),
                    json!({"Weeks": [weeks], "DaysOfWeek": days, "Months": months}),
                );
                "CalendarTrigger".to_owned()
            }
            5 => "IdleTrigger".to_owned(),
            6 => "BootTrigger".to_owned(),
            7 => "LogonTrigger".to_owned(),
            other => {
                self.problems.push(format!(
                    "Trigger {number} is not a trigger type the specification has: {other}"
                ));
                format!("Trigger type {other} (unknown)")
            }
        };
        shaped.insert("Type".into(), json!(xml_type));
        details.insert("TriggerSpecific".into(), json!(specific));
        details.insert("TriggerSize".into(), json!(size));
        if size != TRIGGER_SIZE as u16 {
            self.problems.push(format!(
                "Trigger {number} gives its size as {size} bytes, not {TRIGGER_SIZE}"
            ));
        }
        for (name, value) in [
            ("Reserved1", reserved1),
            ("Padding", padding),
            ("Reserved2", reserved2),
            ("Reserved3", reserved3),
        ] {
            if value != 0 {
                details.insert(name.into(), json!(value));
            }
        }
        Trigger {
            summary: xml::summary(&shaped),
            details,
        }
    }
}

/// Walk five UTF-16 string lengths and two byte counts without decoding them.
/// Their end provides an independent check on both offsets in the header.
fn after_fields(data: &[u8], mut at: usize) -> Option<usize> {
    for width in [2, 2, 2, 2, 2, 1, 1] {
        at += 2 + usize::from(le16(data, at)?) * width;
    }
    (at <= data.len()).then_some(at)
}

/// Break a tie between two possible field layouts without discarding a
/// damaged string when it is the only one available. The application name
/// must contain text followed by one terminating UTF-16 NUL.
fn complete_application(data: &[u8], at: usize) -> bool {
    let Some(count) = le16(data, at) else {
        return false;
    };
    let start = at + 2;
    let Some(bytes) = data.get(start..start + usize::from(count) * 2) else {
        return false;
    };
    bytes
        .strip_suffix(&[0, 0])
        .is_some_and(|text| !text.is_empty() && !text.as_chunks::<2>().0.contains(&[0, 0]))
}

const SIGNATURE_HEADER: &[u8] = &[1, 0, 1, 0];

/// A signature spans one whole trigger slot and part of a second. A final slot
/// starting with two version words (1, 1) cannot be a 48-byte trigger. Keep a
/// cut-off signature as trailing bytes, without claiming it is complete.
fn before_signature(data: &[u8], count: usize) -> usize {
    let Some(last) = (data.len() / TRIGGER_SIZE).checked_sub(1) else {
        return count;
    };
    let tail = &data[last * TRIGGER_SIZE..];
    if tail.len() <= SIGNATURE_SIZE && tail.starts_with(SIGNATURE_HEADER) {
        count.min(last)
    } else {
        count
    }
}

/// Independently recognizable trigger array. A zero count needs a plausible end of
/// the task, since zero words are also common inside the variable fields.
fn has_trigger_table(data: &[u8], at: usize) -> bool {
    let Some(count) = le16(data, at) else {
        return false;
    };
    let array = &data[at + 2..];
    let count = before_signature(array, usize::from(count));
    if count == 0 {
        return array.is_empty()
            || (array.len() >= SIGNATURE_SIZE && array.starts_with(SIGNATURE_HEADER));
    }
    count <= array.len() / TRIGGER_SIZE && le16(array, 0) == Some(TRIGGER_SIZE as u16)
}

fn known_product(data: &[u8]) -> bool {
    le16(data, 0).is_some_and(|v| PRODUCTS.iter().any(|(p, _)| *p == v))
}

/// Recognize renamed or truncated files by both version words, or unknown
/// versions by an independently consistent variable section.
pub(super) fn looks_like_job(data: &[u8]) -> bool {
    // A renamed file must include at least the UUID and both header offsets.
    let (Some(app), Some(triggers)) = (le16(data, 20), le16(data, 22)) else {
        return false;
    };
    if le16(data, 2) == Some(1) && known_product(data) {
        return data.len() >= FIXED_SIZE || usize::from(app) == STRINGS_AT;
    }
    let (app, triggers) = (usize::from(app), usize::from(triggers));
    app >= STRINGS_AT && after_fields(data, app) == Some(triggers) && triggers + 2 <= data.len()
}

/// Reject empty or unrecognizable files while keeping damaged task definitions.
pub(super) fn read(data: &[u8]) -> Result<Task, String> {
    if data.is_empty() {
        return Err("empty".into());
    }
    if data.iter().all(|&b| b == 0) {
        return Err("only NUL bytes".into());
    }
    if data.len() < 4 {
        let unit = if data.len() == 1 { "byte" } else { "bytes" };
        return Err(format!("too short for a .job file ({} {unit})", data.len()));
    }
    // A filename alone is not proof of a task. Preserve a damaged version
    // word if the other one or the layout is recognizable.
    if !known_product(data) && le16(data, 2) != Some(1) && !looks_like_job(data) {
        return Err("unrecognized .job header and variable-length data".into());
    }
    let mut r = Reader {
        data,
        fields_end: data.len(),
        problems: Vec::new(),
    };
    let mut task = Task {
        format: "JOB",
        ..Default::default()
    };
    let mut job = Map::new();
    let mut settings = Map::new();

    // --- the fixed-length section ---------------------------------------------------------------
    if data.len() < FIXED_SIZE {
        r.problems.push(format!(
            "The file ends inside the fixed-length section ({} of {FIXED_SIZE} bytes); the fields \
             after it are missing",
            data.len()
        ));
    }
    if let Some(product) = le16(data, 0) {
        let name = PRODUCTS
            .iter()
            .find(|(p, _)| *p == product)
            .map(|(_, n)| *n);
        job.insert("ProductVersion".into(), json!(format!("0x{product:04x}")));
        job.insert("ProductName".into(), json!(name));
        if name.is_none() {
            r.problems.push(format!(
                "Unknown product version 0x{product:04x} (not one that Windows Vista or later \
                 writes)"
            ));
        }
    }
    if let Some(version) = le16(data, 2) {
        task.format_version = Some(version.to_string());
        job.insert("FileVersion".into(), json!(version));
        if version != 1 {
            r.problems.push(format!(
                "Unknown file format version {version} (the specification has 1); the file was \
                 read as version 1"
            ));
        }
    }
    if let Some(uuid) = data.get(4..20).and_then(|b| <&[u8; 16]>::try_from(b).ok()) {
        job.insert("UUID".into(), json!(crate::srum::guid(uuid)));
    }
    let app_offset = le16(data, 20);
    let trigger_offset = le16(data, 22);
    for (name, value) in [
        ("ApplicationNameOffset", app_offset),
        ("TriggerOffset", trigger_offset),
    ] {
        if let Some(value) = value {
            job.insert(name.into(), json!(value));
        }
    }
    for (name, at) in [
        ("ErrorRetryCount", 24),
        ("ErrorRetryIntervalMinutes", 26),
        ("IdleDeadlineMinutes", 28),
        ("IdleWaitMinutes", 30),
    ] {
        if let Some(value) = le16(data, at) {
            settings.insert(name.into(), json!(value));
        }
    }
    if let Some(priority) = le32(data, 32) {
        let name = PRIORITIES
            .iter()
            .find(|(p, _)| *p == priority)
            .map(|(_, n)| *n);
        settings.insert(
            "Priority".into(),
            json!(name.map_or_else(
                || format!("0x{priority:08x}"),
                |n| format!("{n} (0x{priority:08x})")
            )),
        );
        if name.is_none() {
            r.problems.push(format!(
                "The priority 0x{priority:08x} is not one of the priority classes"
            ));
        }
    }
    if let Some(value) = le32(data, 36) {
        settings.insert("MaximumRunTimeMilliseconds".into(), json!(value));
    }
    task.exit_code = le32(data, 40).map(hresult);
    task.status = le32(data, 44).map(hresult);
    if let Some(value) = le32(data, 48) {
        flag_fields(&mut settings, value, TASK_FLAGS);
        task.enabled = Some(value & TASK_FLAG_DISABLED == 0);
        task.hidden = Some(value & TASK_FLAG_HIDDEN != 0);
    }
    if data.len() >= FIXED_SIZE {
        last_run(&mut r, &mut task, &mut job);
    }
    task.settings = settings;

    // --- the variable-length section ------------------------------------------------------------
    if data.len() >= FIXED_SIZE {
        variable(&mut r, &mut task, &mut job, app_offset, trigger_offset);
    }
    task.job = job;
    task.problems = r.problems;
    Ok(task)
}

/// The most recent run time, a SYSTEMTIME in the computer's local time (all zero when the task
/// has not run).
fn last_run(r: &mut Reader<'_>, task: &mut Task, job: &mut Map<String, Json>) {
    let v: Vec<u16> = (0..8).filter_map(|i| le16(r.data, 52 + i * 2)).collect();
    let [year, month, weekday, day, hour, minute, second, ms] = v[..] else {
        return;
    };
    if v.iter().all(|&x| x == 0) {
        return;
    }
    job.insert(
        "LastRunSystemTime".into(),
        json!({
            "Year": year, "Month": month, "Weekday": weekday, "Day": day,
            "Hour": hour, "Minute": minute, "Second": second, "Milliseconds": ms,
        }),
    );
    let text = format!(
        "{}T{hour:02}:{minute:02}:{second:02}.{ms:03}",
        ymd(year, month, day)
    );
    // The clock the service reads gives four-digit years; a later year (which a SYSTEMTIME can
    // hold) is damage and is not a time to place on a timeline.
    let day_valid = date(year, month, day);
    if day_valid.is_none() || hour > 23 || minute > 59 || second > 59 || ms > 999 {
        r.problems
            .push(format!("The last run time is not a date and time: {text}"));
        return;
    }
    if year > 9999 {
        r.problems.push(format!(
            "The last run time's year is after 9999: {text}; it is kept in LastRunSystemTime"
        ));
        return;
    }
    if let Some(date) = day_valid {
        use chrono::Datelike;
        let actual = date.weekday().num_days_from_sunday();
        if u32::from(weekday) != actual {
            r.problems.push(format!(
                "The last run time's weekday ({weekday}) is not its date's ({actual}, from Sunday \
                 as 0)"
            ));
        }
    }
    task.last_run_time = Some(text);
    task.last_run_time_zone = Some("Local".into());
}

/// The running instance count, the strings, the user and reserved data, the triggers and what
/// follows them.
fn variable(
    r: &mut Reader<'_>,
    task: &mut Task,
    job: &mut Map<String, Json>,
    app_offset: Option<u16>,
    trigger_offset: Option<u16>,
) {
    match le16(r.data, FIXED_SIZE) {
        Some(count) => {
            job.insert("RunningInstanceCount".into(), json!(count));
        }
        None => {
            r.problems
                .push("The file ends before the variable-length section".into());
            return;
        }
    }
    // The strings start where the application name offset says; it is 70 in files Windows
    // writes. An offset outside the file or inside the fixed-length section is not used.
    let len = r.data.len();
    let declared = trigger_offset
        .map(usize::from)
        .filter(|&offset| offset >= STRINGS_AT && offset + 2 <= len);
    let declared_table = declared.filter(|&at| has_trigger_table(r.data, at));
    // An intact table rules out a string offset inside or beyond that table.
    // When both offsets are corrupt, the standard fields can still lead to a
    // verifiable table. Don't displace a consistent nonstandard layout.
    let conflicts = |at: usize| {
        if declared_table.is_some_and(|offset| at >= offset) {
            return true;
        }
        let Some(end) = after_fields(r.data, STRINGS_AT) else {
            return false;
        };
        let shifted = after_fields(r.data, at);
        if declared == Some(end) {
            return shifted != declared
                || (complete_application(r.data, STRINGS_AT) && !complete_application(r.data, at));
        }
        // An apparent zero count in padding is not independent confirmation.
        le16(r.data, end).is_some_and(|n| n > 0)
            && has_trigger_table(r.data, end)
            && !shifted.is_some_and(|pos| has_trigger_table(r.data, pos))
    };
    let strings_at = match app_offset.map(usize::from) {
        Some(STRINGS_AT) => STRINGS_AT,
        Some(at) if at > STRINGS_AT && at + 2 <= len && conflicts(at) => {
            r.problems.push(format!(
                "The application name offset {at} conflicts with the variable-length fields; the strings were read from {STRINGS_AT}"
            ));
            STRINGS_AT
        }
        Some(at) if at > STRINGS_AT && at + 2 <= len => {
            r.problems.push(format!(
                "The application name offset is {at}, not {STRINGS_AT}; the strings were read \
                 from {at}"
            ));
            at
        }
        Some(at) => {
            r.problems.push(format!(
                "The application name offset {at} is not in the variable-length section; the \
                 strings were read from {STRINGS_AT}"
            ));
            STRINGS_AT
        }
        None => STRINGS_AT,
    };
    // A corrupt length can point into the triggers. Use the header as a
    // boundary only when it actually names a trigger table. Prefer the
    // sequential layout if it independently locates a complete table.
    let follows = after_fields(r.data, strings_at);
    let sequential = follows.filter(|&at| {
        has_trigger_table(r.data, at)
            && !(le16(r.data, at) == Some(0)
                && declared_table.is_some_and(|d| d < at && le16(r.data, d) != Some(0)))
    });
    if let Some(end) = sequential.or(declared_table) {
        r.fields_end = end;
    }
    let mut at = Some(strings_at);
    let mut texts: [Option<String>; 5] = Default::default();
    for (i, name) in [
        "application name",
        "parameters",
        "working directory",
        "author",
        "comment",
    ]
    .into_iter()
    .enumerate()
    {
        let Some(here) = at else { break };
        let (text, next) = r.string(here, name);
        texts[i] = text;
        at = next;
    }
    let [app, params, workdir, author, comment] = texts;
    if app.is_none() && at.is_some() {
        r.problems
            .push("The application name is absent; the format requires one".into());
    }
    let mut action = Action {
        kind: "Exec".into(),
        ..Default::default()
    };
    action.details.insert("Type".into(), json!("Exec"));
    for (key, value) in [
        ("Command", &app),
        ("Args", &params),
        ("WorkingDirectory", &workdir),
    ] {
        if let Some(value) = value {
            action.details.insert(key.into(), json!(value));
        }
    }
    action.command = app;
    action.args = params;
    action.working_directory = workdir;
    task.actions.push(action);
    task.author = author;
    task.description = comment;

    // User data (the task's own data) and reserved data (TASKRESERVED1: the start error).
    if let Some(here) = at {
        at = r.block(here, "user data").and_then(|(size, bytes, next)| {
            job.insert("UserDataSize".into(), json!(size));
            if !bytes.is_empty() {
                task.data = Some(hex(bytes));
            }
            next
        });
    }
    if let Some(here) = at {
        at = r
            .block(here, "reserved data")
            .and_then(|(size, bytes, next)| {
                job.insert("ReservedDataSize".into(), json!(size));
                match (size, next) {
                    (0, _) => {}
                    (8, Some(_)) => {
                        let start_error = le32(bytes, 0).unwrap_or_default();
                        let task_flags = le32(bytes, 4).unwrap_or_default();
                        job.insert("StartError".into(), json!(hresult(start_error)));
                        job.insert("TaskFlags".into(), json!(format!("0x{task_flags:08x}")));
                    }
                    _ => {
                        if next.is_some() {
                            r.problems.push(format!(
                                "The reserved data size is {size}, not 0 or 8; its bytes are kept \
                             in ReservedData"
                            ));
                        }
                        job.insert("ReservedData".into(), json!(hex(bytes)));
                    }
                }
                next
            });
    }

    // A header offset cannot point back into a decoded field. If both sections
    // are damaged, do not present the application's length as a trigger count.
    // A complete trigger table at the header offset is kept, though: then the
    // damaged value is the application name offset or a length before it.
    let after_reserved = at;
    let triggers_at = match (declared, after_reserved) {
        (Some(offset), Some(follows)) if offset == follows => Some(offset),
        (Some(offset), Some(follows))
            if sequential.is_some() || (offset < follows && declared_table.is_none()) =>
        {
            r.problems.push(format!(
                "The trigger offset {offset} conflicts with the variable-length fields; the triggers were read after the reserved data, at {follows}"
            ));
            Some(follows)
        }
        (Some(offset), Some(follows)) => {
            r.problems.push(format!(
                "The trigger offset is {offset}, but the reserved data ends at {follows}; the \
                 triggers were read from {offset}"
            ));
            Some(offset)
        }
        (Some(offset), None) if offset <= strings_at && declared_table.is_none() => {
            r.problems.push(format!(
                "The trigger offset {offset} is at or before the application name and the data before the triggers could not be read"
            ));
            None
        }
        (Some(offset), None) => {
            r.problems.push(format!(
                "The triggers were read from the trigger offset ({offset}), as the data before \
                 them could not be read"
            ));
            Some(offset)
        }
        (None, Some(follows)) => {
            if let Some(offset) = trigger_offset {
                r.problems.push(format!(
                    "The trigger offset {offset} is outside the file or the fixed-length \
                     section; the triggers were read after the reserved data, at {follows}"
                ));
            }
            Some(follows)
        }
        (None, None) => {
            r.problems.push(format!(
                "The triggers were not read: the trigger offset ({}) is outside the file and \
                 the data before them could not be read",
                trigger_offset.map_or_else(|| "missing".to_owned(), |o| o.to_string())
            ));
            None
        }
    };
    let Some(triggers_at) = triggers_at else {
        return;
    };
    triggers(r, task, job, triggers_at);
}

/// The trigger count and triggers at `at`, and a job signature or other data after them.
fn triggers(r: &mut Reader<'_>, task: &mut Task, job: &mut Map<String, Json>, at: usize) {
    let Some(count) = le16(r.data, at) else {
        r.problems
            .push("The file ends before the trigger count".into());
        return;
    };
    job.insert("TriggerCount".into(), json!(count));
    let start = at + 2;
    let declared = usize::from(count);
    let count = before_signature(&r.data[start..], declared);
    if count < declared {
        r.problems.push(format!(
            "The trigger count is {declared}, but a job signature header follows trigger slot {count}"
        ));
    }
    let room = r.data.len().saturating_sub(start) / TRIGGER_SIZE;
    let present = count.min(room);
    if count > room {
        let partial = r.data.len().saturating_sub(start) % TRIGGER_SIZE;
        let partial = if partial > 0 {
            format!(" and {partial} bytes of the next")
        } else {
            String::new()
        };
        r.problems.push(format!(
            "The trigger count is {count}, but the file ends after {room} triggers{partial}"
        ));
    }
    if present > MAX_TRIGGERS {
        r.problems.push(format!(
            "{} triggers after the first {MAX_TRIGGERS} were not decoded",
            present - MAX_TRIGGERS
        ));
    }
    let data = r.data;
    for i in 0..present.min(MAX_TRIGGERS) {
        let offset = start + i * TRIGGER_SIZE;
        let trigger = r.trigger(i + 1, &data[offset..offset + TRIGGER_SIZE]);
        task.triggers.push(trigger);
    }
    if count > room {
        return;
    }
    let tail = &data[start + count * TRIGGER_SIZE..];
    if tail.is_empty() {
        return;
    }
    let rest = if tail.len() >= SIGNATURE_SIZE && tail.starts_with(SIGNATURE_HEADER) {
        job.insert(
            "Signature".into(),
            json!({
                "SignatureVersion": 1,
                "MinClientVersion": 1,
                "Signature": hex(&tail[4..SIGNATURE_SIZE]),
            }),
        );
        let rest = &tail[SIGNATURE_SIZE..];
        if !rest.is_empty() {
            r.problems
                .push(format!("{} bytes follow the job signature", rest.len()));
        }
        rest
    } else {
        r.problems.push(format!(
            "{} bytes after the triggers are not a job signature (a 4-byte header with versions \
             1 and 1, then 64 bytes)",
            tail.len()
        ));
        tail
    };
    if !rest.is_empty() {
        job.insert("TrailingDataSize".into(), json!(rest.len()));
        job.insert(
            "TrailingData".into(),
            json!(hex(&rest[..rest.len().min(MAX_TRAILING)])),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A specially formatted Unicode string.
    fn ustr(text: &str) -> Vec<u8> {
        let units: Vec<u16> = text.encode_utf16().chain([0]).collect();
        let mut out = (units.len() as u16).to_le_bytes().to_vec();
        out.extend(units.iter().flat_map(|u| u.to_le_bytes()));
        out
    }

    /// A .job file with one DAILY trigger and the given strings.
    fn job(strings: &[u8]) -> Vec<u8> {
        let mut out = vec![0u8; FIXED_SIZE];
        out[..4].copy_from_slice(&[0x01, 0x06, 0x01, 0x00]);
        out[20..22].copy_from_slice(&70u16.to_le_bytes());
        out[32..36].copy_from_slice(&0x20u32.to_le_bytes());
        out[44..48].copy_from_slice(&0x0004_1300u32.to_le_bytes());
        out.extend([0, 0]);
        out.extend(strings);
        out.extend([0, 0, 0, 0]);
        let at = out.len() as u16;
        out[22..24].copy_from_slice(&at.to_le_bytes());
        out.extend(1u16.to_le_bytes());
        let mut trigger = [0u8; TRIGGER_SIZE];
        for (at, value) in [(0, 48u16), (4, 2024), (6, 3), (8, 5), (16, 9), (36, 1)] {
            trigger[at..at + 2].copy_from_slice(&value.to_le_bytes());
        }
        trigger[32] = 1;
        out.extend(trigger);
        out
    }

    #[test]
    fn hresults_are_named() {
        assert_eq!(hresult(0x0004_1300), "SCHED_S_TASK_READY (0x00041300)");
        assert_eq!(hresult(0x8004_131F), "SCHED_E_ALREADY_RUNNING (0x8004131f)");
        assert_eq!(hresult(0), "0x00000000");
        assert_eq!(hresult(0xC000_013A), "0xc000013a");
    }

    #[test]
    fn minutes_are_durations() {
        assert_eq!(minutes(0), "PT0M");
        assert_eq!(minutes(5), "PT5M");
        assert_eq!(minutes(60), "PT1H");
        assert_eq!(minutes(1440), "P1D");
        assert_eq!(minutes(1530), "P1DT1H30M");
        assert_eq!(xml::duration(&minutes(1530)), "1 day 1 hour 30 minutes");
    }

    #[test]
    fn a_minimal_job_is_read() {
        let mut strings = ustr(r"C:\Tools\a.exe");
        strings.extend(ustr("-x"));
        strings.extend([0, 0, 0, 0, 0, 0]);
        let task = read(&job(&strings)).unwrap();
        assert!(task.problems.is_empty(), "{:?}", task.problems);
        assert_eq!(task.actions[0].command.as_deref(), Some(r"C:\Tools\a.exe"));
        assert_eq!(task.actions[0].args.as_deref(), Some("-x"));
        assert_eq!(
            task.triggers[0].summary,
            "Daily from 2024-03-05T09:00:00 (local time)"
        );
        assert_eq!(
            task.status.as_deref(),
            Some("SCHED_S_TASK_READY (0x00041300)")
        );
        assert!(task.last_run_time.is_none());
        assert_eq!(task.enabled, Some(true));
    }

    #[test]
    fn damaged_offsets_do_not_turn_strings_into_triggers_or_triggers_into_commands() {
        let mut strings = ustr(r"C:\Tools\scheduled.exe");
        strings.extend([0; 8]);
        let clean = job(&strings);
        let trigger_offset = le16(&clean, 22).unwrap();
        for (field, offset) in [
            (22, 70u16),
            (22, 88u16),
            (22, trigger_offset + 2),
            (20, trigger_offset),
            (20, 78u16),
        ] {
            let mut data = clean.clone();
            data[field..field + 2].copy_from_slice(&offset.to_le_bytes());
            let task = read(&data).unwrap();
            assert!(!task.problems.is_empty());
            assert_eq!(
                task.actions[0].command.as_deref(),
                Some(r"C:\Tools\scheduled.exe")
            );
            assert_eq!(task.triggers.len(), 1, "field {field}, offset {offset}");
            assert_eq!(task.triggers[0].details["Type"], "DAILY");
        }
    }

    #[test]
    fn a_complete_trigger_table_survives_a_damaged_application_name_offset() {
        let mut strings = ustr(r"C:\Tools\scheduled.exe");
        strings.extend([0; 8]);
        let clean = job(&strings);
        let trigger_offset = le16(&clean, 22).unwrap();
        // The application name offset points into the triggers, and the name's length is
        // damaged too. Recover the readable prefix at 70, never a command from the date.
        for (app_offset, length) in [(trigger_offset + 10, 0x2000u16), (trigger_offset + 6, 1)] {
            let mut data = clean.clone();
            data[20..22].copy_from_slice(&app_offset.to_le_bytes());
            data[70..72].copy_from_slice(&length.to_le_bytes());
            let task = read(&data).unwrap();
            assert!(!task.problems.is_empty());
            assert_eq!(
                task.actions[0].command.as_deref(),
                Some(if length == 1 {
                    "C"
                } else {
                    r"C:\Tools\scheduled.exe"
                })
            );
            assert_eq!(
                task.triggers.len(),
                1,
                "{app_offset} {length}: {:?}",
                task.problems
            );
            assert_eq!(task.triggers[0].details["Type"], "DAILY");
        }
    }

    #[test]
    fn a_string_terminator_is_not_an_alternate_application_offset() {
        let mut strings = ustr("task.exe");
        let terminator = (STRINGS_AT + strings.len() - 2) as u16;
        strings.extend(ustr("arguments"));
        strings.extend([0; 6]);
        let mut data = job(&strings);
        data[20..22].copy_from_slice(&terminator.to_le_bytes());
        // Both layouts reach the trigger table. The second has no application name.
        assert_eq!(
            after_fields(&data, STRINGS_AT),
            after_fields(&data, usize::from(terminator))
        );
        let task = read(&data).unwrap();
        assert_eq!(task.actions[0].command.as_deref(), Some("task.exe"));
        assert_eq!(task.actions[0].args.as_deref(), Some("arguments"));
        assert_eq!(task.triggers.len(), 1);
        assert!(!task.problems.is_empty());
    }

    #[test]
    fn intact_fields_recover_both_damaged_offsets() {
        let mut strings = ustr("task.exe");
        strings.extend([0; 8]);
        let mut data = job(&strings);
        let at = le16(&data, 22).unwrap();
        data[20..22].copy_from_slice(&(at + 6).to_le_bytes());
        data[22..24].copy_from_slice(&(at + 2).to_le_bytes());
        let task = read(&data).unwrap();
        assert_eq!(task.actions[0].command.as_deref(), Some("task.exe"));
        assert_eq!(task.triggers.len(), 1);
        assert_eq!(task.triggers[0].details["Type"], "DAILY");
        assert!(!task.problems.is_empty());
    }

    #[test]
    fn damaged_trigger_count_does_not_decode_a_signature_as_a_trigger() {
        let mut strings = ustr("task.exe");
        strings.extend([0; 8]);
        let clean = job(&strings);
        let at = usize::from(le16(&clean, 22).unwrap());
        for present in [0, 1] {
            for count in [2u16, u16::MAX] {
                let mut data = clean[..at + 2 + present * TRIGGER_SIZE].to_vec();
                data[at..at + 2].copy_from_slice(&count.to_le_bytes());
                data.extend([1, 0, 1, 0]);
                data.extend([0x5a; 64]);
                let task = read(&data).unwrap();
                assert_eq!(task.job["TriggerCount"], count);
                assert_eq!(task.triggers.len(), present);
                assert_eq!(task.job["Signature"]["SignatureVersion"], 1);
                assert!(task.problems.iter().any(|p| p.contains("trigger count")));
                assert!(!task.job.contains_key("TrailingData"));
            }
        }
    }

    #[test]
    fn a_short_signature_is_not_a_complete_trigger_or_a_valid_signature() {
        let mut strings = ustr("task.exe");
        strings.extend([0; 8]);
        let mut data = job(&strings);
        let at = usize::from(le16(&data, 22).unwrap());
        data[at..at + 2].copy_from_slice(&2u16.to_le_bytes());
        data.extend([1, 0, 1, 0]);
        data.extend([0x5a; 44]);
        let task = read(&data).unwrap();
        assert_eq!(task.triggers.len(), 1);
        assert!(!task.job.contains_key("Signature"));
        assert_eq!(task.job["TrailingDataSize"], 48);
    }

    #[test]
    fn a_zero_count_in_padding_does_not_displace_a_shifted_application() {
        // Four zero words of padding mean a walk from 70 considers the actual command to
        // be the fifth string. Its two byte counts then land on the last two zero bytes.
        let mut strings = vec![0; 8];
        for text in [
            r"C:\Tools\scheduled.exe",
            "check",
            r"D:\",
            "Jane",
            "Inspect",
        ] {
            strings.extend(ustr(text));
        }
        let mut data = job(&strings);
        data[20..22].copy_from_slice(&78u16.to_le_bytes());
        let at = usize::from(le16(&data, 22).unwrap());
        data[at..at + 2].copy_from_slice(&u16::MAX.to_le_bytes());
        data.extend([0; 3]);
        assert_eq!(after_fields(&data, STRINGS_AT), Some(data.len() - 2));
        let task = read(&data).unwrap();
        assert_eq!(
            task.actions[0].command.as_deref(),
            Some(r"C:\Tools\scheduled.exe")
        );
        assert_eq!(task.triggers.len(), 1);
        assert!(!task.problems.is_empty());
    }

    #[test]
    fn trailing_zeroes_do_not_displace_a_confirmed_table() {
        let mut strings = ustr("task.exe");
        strings.extend([0; 8]);
        let mut data = job(&strings);
        let at = usize::from(le16(&data, 22).unwrap());
        // A damaged reserved-data length leads to the last two zero bytes of the trigger.
        data[at - 2..at].copy_from_slice(&48u16.to_le_bytes());
        let task = read(&data).unwrap();
        assert_eq!(task.triggers.len(), 1);
        assert_eq!(task.triggers[0].details["Type"], "DAILY");
        assert!(!task.problems.is_empty());
    }

    #[test]
    fn damaged_application_length_does_not_consume_trigger_bytes() {
        let mut data = job(&"app.exe"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect::<Vec<_>>());
        // A malformed variable section with a length but no terminator or other fields.
        data.splice(70..70, 200u16.to_le_bytes());
        let at = (data.len() - 2 - TRIGGER_SIZE) as u16;
        data[22..24].copy_from_slice(&at.to_le_bytes());
        data[at as usize - 4..at as usize].copy_from_slice(&[b'x', 0, b'y', 0]);
        let task = read(&data).unwrap();
        assert_eq!(task.actions[0].command.as_deref(), Some("app.exexy"));
        assert_eq!(task.triggers.len(), 1);
        assert!(!task.problems.is_empty());
    }

    #[test]
    fn truncated_job_does_not_gain_triggers() {
        let mut fields = ustr("app.exe");
        fields.extend([0; 8]);
        let mut data = job(&fields);
        for end in 0..data.len() {
            if let Ok(task) = read(&data[..end]) {
                assert!(task.triggers.is_empty(), "cut at {end}");
                assert!(!task.problems.is_empty(), "cut at {end}");
            }
        }
        data[22..24].copy_from_slice(&70u16.to_le_bytes());
        data[70..72].copy_from_slice(&u16::MAX.to_le_bytes());
        let task = read(&data).unwrap();
        assert!(task.triggers.is_empty());
        assert!(!task.problems.is_empty());
    }

    #[test]
    fn strings_that_run_past_the_end_keep_their_readable_part() {
        // A comment of 1000 characters in a file that holds 4 of them, and a trigger offset
        // past the end: the comment's 4 characters are kept and the triggers are not read.
        let app = ustr(r"C:\Tools\a.exe");
        let mut strings = app.clone();
        strings.extend([0; 8]);
        let mut data = job(&strings);
        // After the application name and the absent parameters, working directory and author.
        data.truncate(STRINGS_AT + app.len() + 6);
        data.extend(1000u16.to_le_bytes());
        data.extend("abcd".encode_utf16().flat_map(u16::to_le_bytes));
        data[22..24].copy_from_slice(&u16::MAX.to_le_bytes());
        let task = read(&data).unwrap();
        assert_eq!(task.description.as_deref(), Some("abcd"));
        assert!(task.triggers.is_empty());
        assert!(task.problems[0].starts_with("The comment is 1000 characters long"));
        assert!(task.problems[1].starts_with("The triggers were not read"));
    }

    #[test]
    fn last_run_times_are_checked() {
        let mut strings = ustr(r"C:\Tools\a.exe");
        strings.extend([0; 8]);
        let mut data = job(&strings);
        let mut set = |values: [u16; 8]| {
            for (i, value) in values.iter().enumerate() {
                data[52 + i * 2..54 + i * 2].copy_from_slice(&value.to_le_bytes());
            }
            read(&data).unwrap()
        };
        let task = set([2024, 2, 4, 29, 23, 59, 59, 999]);
        assert_eq!(
            task.last_run_time.as_deref(),
            Some("2024-02-29T23:59:59.999")
        );
        assert!(task.problems.is_empty(), "{:?}", task.problems);
        // A year a SYSTEMTIME can hold but a clock does not give, and a day that is not a date.
        for values in [[17640, 3, 2, 5, 9, 0, 0, 0], [2023, 2, 3, 29, 0, 0, 0, 0]] {
            let task = set(values);
            assert!(task.last_run_time.is_none());
            assert_eq!(task.job["LastRunSystemTime"]["Year"], values[0]);
            assert_eq!(task.problems.len(), 1, "{:?}", task.problems);
        }
    }

    #[test]
    fn nothing_to_read_is_refused() {
        assert_eq!(read(b"").unwrap_err(), "empty");
        assert_eq!(read(&[0; 100]).unwrap_err(), "only NUL bytes");
        assert!(read(&[1, 6]).unwrap_err().starts_with("too short"));
    }
}
