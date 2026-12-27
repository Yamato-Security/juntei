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

//! Public output labels. Evidence values, flags and source-provided dictionary keys are unchanged.
use serde::Serialize;
use serde_json::Value;
use std::collections::HashSet;
use std::io::{self, Write};

/// Requested public field names. Evidence values and raw source dictionary keys are unchanged.
pub fn field_name(input: &str) -> &str {
    match input {
        "ADS" => "HasADS",
        "Application" => "App",
        "ApplicationCompany" => "AppCompany",
        "ApplicationCompanyRaw" => "AppCompanyRaw",
        "ApplicationPath" => "AppPath",
        "Arguments" => "Args",
        "Attributes" => "Attr",
        "AttributeType" => "AttrType",
        "BytesRecvd" => "BytesReceived",
        "Computer" => "Comp",
        "ComputerName" => "CompName",
        "ComputerNameLastWrittenUTC" => "CompNameLastWrittenUTC",
        "ComputerNameLastWritten" => "CompNameLastWritten",
        "Directories" => "Dir",
        "FileName" => "Filename",
        "MicrosecondZeros" | "ZeroU-Secs" => "uSecZeros",
        "SI-BeforeFN" => "SI<FN",
        "UserName" => "User",
        "Username" => "User",
        "UserNameSource" => "UserSource",
        "Users" => "User",
        _ => input,
    }
}

/// Select a current public field, accepting a previous label in saved output.
pub fn field<'a>(value: &'a Value, previous: &str) -> Option<&'a Value> {
    value
        .get(field_name(previous))
        .or_else(|| value.get(previous))
}

/// Rename an existing CSV schema without altering readable labels such as `Created (SI)`.
pub fn labels<'a>(labels: impl IntoIterator<Item = &'a str>) -> io::Result<Vec<&'a str>> {
    let mut seen = HashSet::new();
    labels
        .into_iter()
        .map(|old| {
            let label = field_name(old);
            if !seen.insert(label) {
                return Err(io::Error::other(format!(
                    "Output field collision: {old:?} becomes {label:?}"
                )));
            }
            Ok(label)
        })
        .collect()
}

pub fn name(input: &str) -> String {
    match input {
        "SI<FN" => return "SI<FN".into(),
        "uSecZeros" | "ZeroU-Secs" => return "uSecZeros".into(),
        "_value_state" => return "ValueState".into(),
        "_raw" => return "Raw".into(),
        _ => (),
    }
    let mut words = Vec::new();
    for chunk in input.split(['_', '-', ' ']).filter(|s| !s.is_empty()) {
        if acronym(chunk) {
            words.push(chunk);
            continue;
        }
        let chars: Vec<_> = chunk.char_indices().collect();
        let mut start = 0;
        for i in 1..chars.len() {
            let before = chars[i - 1].1;
            let current = chars[i].1;
            let next = chars.get(i + 1).map(|c| c.1);
            if current.is_uppercase()
                && (before.is_lowercase()
                    || before.is_ascii_digit()
                    || (before.is_uppercase() && next.is_some_and(char::is_lowercase)))
            {
                words.push(&chunk[start..chars[i].0]);
                start = chars[i].0;
            }
        }
        words.push(&chunk[start..]);
    }
    let mut out = String::with_capacity(input.len() + 4);
    let mut previous_acronym = false;
    for word in words {
        if previous_acronym && !out.is_empty() {
            out.push('-');
        }
        let lower = word.to_ascii_lowercase();
        let is_acronym = acronym(word)
            || (word.chars().filter(|c| c.is_alphabetic()).count() > 1
                && word.chars().all(|c| !c.is_alphabetic() || c.is_uppercase()));
        match lower.as_str() {
            "ipv4" => out.push_str("IPv4"),
            "ipv6" => out.push_str("IPv6"),
            "netbios" => out.push_str("NetBIOS"),
            _ if is_acronym => out.push_str(&word.to_uppercase()),
            _ => {
                let mut chars = word.chars();
                if let Some(first) = chars.next() {
                    out.extend(first.to_uppercase());
                    out.extend(chars);
                }
            }
        }
        previous_acronym = is_acronym;
    }
    field_name(&out).to_owned()
}

fn acronym(word: &str) -> bool {
    matches!(
        word.to_ascii_lowercase().as_str(),
        "ace"
            | "acl"
            | "ads"
            | "amsi"
            | "appx"
            | "ascii"
            | "av"
            | "bam"
            | "com"
            | "cpu"
            | "crc"
            | "csv"
            | "dacl"
            | "dam"
            | "dcom"
            | "dll"
            | "dns"
            | "dpapi"
            | "dps"
            | "dword"
            | "edr"
            | "efs"
            | "eula"
            | "exe"
            | "fn"
            | "fqdn"
            | "gb"
            | "gpo"
            | "guid"
            | "hid"
            | "hwid"
            | "id"
            | "ids"
            | "inf"
            | "ip"
            | "ipv4"
            | "ipv6"
            | "json"
            | "jsonl"
            | "kb"
            | "lcn"
            | "lolbin"
            | "lsn"
            | "luid"
            | "mac"
            | "mb"
            | "md5"
            | "mft"
            | "mru"
            | "mui"
            | "netbios"
            | "ntfs"
            | "os"
            | "pe"
            | "pid"
            | "pnp"
            | "qword"
            | "rdp"
            | "rdpdr"
            | "rid"
            | "rpc"
            | "sacl"
            | "sddl"
            | "sha1"
            | "sha256"
            | "si"
            | "sid"
            | "smb"
            | "srum"
            | "tid"
            | "uac"
            | "unc"
            | "uri"
            | "url"
            | "usb"
            | "usn"
            | "utc"
            | "vcn"
            | "vfu"
            | "wmi"
            | "wow64"
            | "xml"
    )
}

/// Check before writing: never merge two source columns that normalize to the same label.
pub fn headers<'a>(labels: impl IntoIterator<Item = &'a str>) -> io::Result<Vec<String>> {
    let mut seen = HashSet::new();
    labels
        .into_iter()
        .map(|original| {
            let label = name(original);
            if !seen.insert(label.clone()) {
                return Err(io::Error::other(format!(
                    "Output field collision: {original:?} becomes {label:?}"
                )));
            }
            Ok(label)
        })
        .collect()
}

/// Fields whose keys come from the evidence: registry-value and Zone.Identifier names, database
/// columns kept as stored (`OtherColumns`), and the key and value tables of the notification
/// database. Their keys keep their original spelling.
fn source_keys(label: &str) -> bool {
    matches!(
        label,
        "Details"
            | "DataRaw"
            | "ZoneIdentifier"
            | "OtherColumns"
            | "NotificationData"
            | "HandlerSettings"
            | "HandlerAssets"
            | "TransientTable"
            // A JSON payload kept as stored (parse-sqlite event-transcript)
            | "Payload"
    )
}

/// Rename record fields without interpreting or changing any of their values. Dictionaries
/// containing registry-value/Zone.Identifier names, database columns kept as stored
/// (`OtherColumns`) and JSON payloads kept as stored (`Payload`) retain their original keys and
/// spelling.
pub fn normalize(value: &mut Value) -> io::Result<()> {
    match value {
        Value::Array(values) => values.iter_mut().try_for_each(normalize),
        Value::Object(fields) => {
            let mut renamed = serde_json::Map::with_capacity(fields.len());
            for (key, mut child) in std::mem::take(fields) {
                let label = name(&key);
                if !source_keys(&label) {
                    normalize(&mut child)?;
                }
                if renamed.insert(label.clone(), child).is_some() {
                    return Err(io::Error::other(format!(
                        "Output field collision at {key:?}: {label:?}"
                    )));
                }
            }
            *fields = renamed;
            Ok(())
        }
        _ => Ok(()),
    }
}

/// Apply only the requested aliases to formatted JSON, preserving source-provided dictionaries.
pub fn rename_fields(value: &mut Value) -> io::Result<()> {
    match value {
        Value::Array(values) => values.iter_mut().try_for_each(rename_fields),
        Value::Object(fields) => {
            let mut renamed = serde_json::Map::with_capacity(fields.len());
            for (key, mut child) in std::mem::take(fields) {
                let label = field_name(&key).to_owned();
                if !source_keys(&label) {
                    rename_fields(&mut child)?;
                }
                if renamed.insert(label.clone(), child).is_some() {
                    return Err(io::Error::other(format!(
                        "Output field collision at {key:?}: {label:?}"
                    )));
                }
            }
            *fields = renamed;
            Ok(())
        }
        _ => Ok(()),
    }
}

pub fn to_value(value: &impl Serialize) -> io::Result<Value> {
    let mut value = serde_json::to_value(value)?;
    normalize(&mut value)?;
    Ok(value)
}

pub fn write_json(mut out: impl Write, value: &impl Serialize, pretty: bool) -> io::Result<()> {
    let value = to_value(value)?;
    if pretty {
        serde_json::to_writer_pretty(&mut out, &value)?;
    } else {
        serde_json::to_writer(&mut out, &value)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn acronym_boundaries_and_pascal_case() {
        for (before, after) in [
            ("IP_Address", "IP-Address"),
            ("MFTEntry", "MFT-Entry"),
            ("USNJournal", "USN-Journal"),
            ("ProcessId", "ProcessID"),
            ("timestamp_utc", "TimestampUTC"),
            ("is_pe_file", "IsPE-File"),
            (
                "source_volume_key_last_written_utc",
                "SourceVolumeKeyLastWrittenUTC",
            ),
            ("sha256", "SHA256"),
            ("SHA1OfContent", "SHA1-OfContent"),
            ("Created0x10", "Created0x10"),
            ("SI<FN", "SI<FN"),
        ] {
            assert_eq!(name(before), after, "{before}");
            assert_eq!(name(after), after);
        }
    }
    #[test]
    fn preserve_values_and_evidence_dictionaries() {
        let mut v = json!({"process_id":42,"details":{"raw_name":"x","ProcessId":"y"},
            "zone_identifier":{"HostUrl":"https://example.test"},
            "registry_values":[{"name":"some_name","raw_data_hex":"00"}],
            "unknown_flags":["SOME_FLAG"],"data_raw":{"some_key":"00"},
            "OtherColumns":{"DdsDeviceId":"x"},"Payload":{"iKey":"o:1","ext":{"utc":{"seq":1}}}});
        normalize(&mut v).unwrap();
        assert_eq!(v["ProcessID"], 42);
        assert_eq!(v["Details"]["raw_name"], "x");
        assert_eq!(v["Details"]["ProcessId"], "y");
        assert_eq!(v["ZoneIdentifier"]["HostUrl"], "https://example.test");
        assert_eq!(v["RegistryValues"][0]["Name"], "some_name");
        assert_eq!(v["UnknownFlags"][0], "SOME_FLAG");
        assert_eq!(v["DataRaw"]["some_key"], "00");
        // Database columns kept as stored keep their names
        assert_eq!(v["OtherColumns"]["DdsDeviceId"], "x");
        // So do JSON payloads
        assert_eq!(v["Payload"]["iKey"], "o:1");
        assert_eq!(v["Payload"]["ext"]["utc"]["seq"], 1);
        let mut v = json!({"NotificationData":{"progressValue":"1"},
            "HandlerSettings":{"s:toast":1},"TransientTable":[{"RecurrenceId":"x"}]});
        normalize(&mut v).unwrap();
        assert_eq!(v["NotificationData"]["progressValue"], "1");
        assert_eq!(v["HandlerSettings"]["s:toast"], 1);
        assert_eq!(v["TransientTable"][0]["RecurrenceId"], "x");
    }
    #[test]
    fn collisions_fail_instead_of_discarding_data() {
        assert!(headers(["UserId", "UserID"]).is_err());
        assert!(normalize(&mut json!({"user_id":1,"UserID":2})).is_err());
    }
    #[test]
    fn requested_abbreviations_are_exact_and_idempotent() {
        for (before, after) in [
            ("ADS", "HasADS"),
            ("Application", "App"),
            ("ApplicationCompany", "AppCompany"),
            ("ApplicationCompanyRaw", "AppCompanyRaw"),
            ("ApplicationPath", "AppPath"),
            ("Arguments", "Args"),
            ("Attributes", "Attr"),
            ("AttributeType", "AttrType"),
            ("BytesRecvd", "BytesReceived"),
            ("Computer", "Comp"),
            ("ComputerName", "CompName"),
            ("ComputerNameLastWrittenUTC", "CompNameLastWrittenUTC"),
            ("Directories", "Dir"),
            ("FileName", "Filename"),
            ("MicrosecondZeros", "uSecZeros"),
            ("ZeroU-Secs", "uSecZeros"),
            ("uSecZeros", "uSecZeros"),
            ("SI-BeforeFN", "SI<FN"),
            ("UserName", "User"),
            ("Username", "User"),
            ("UserNameSource", "UserSource"),
            ("Users", "User"),
        ] {
            assert_eq!(field_name(before), after);
            assert_eq!(name(before), after);
            assert_eq!(name(after), after);
        }
        assert_eq!(
            labels(["Created (SI)", "FileName", "SI-BeforeFN"]).unwrap(),
            ["Created (SI)", "Filename", "SI<FN"]
        );
    }
    #[test]
    fn aliases_do_not_change_evidence_values_or_merge_distinct_fields() {
        let mut value = json!({"FileName":"FileName", "Users":[{"Username":"Users"}],
            "Arguments":"-Application FileName", "DataRaw":{"UserName":"original"},
            "Details":{"FileName":"original"}, "ZoneIdentifier":{"Computer":"original"}});
        rename_fields(&mut value).unwrap();
        assert_eq!(value["Filename"], "FileName");
        assert_eq!(value["User"][0]["User"], "Users");
        assert_eq!(value["Args"], "-Application FileName");
        assert_eq!(value["DataRaw"]["UserName"], "original");
        assert_eq!(value["Details"]["FileName"], "original");
        assert_eq!(value["ZoneIdentifier"]["Computer"], "original");
        assert!(labels(["UserName", "Username"]).is_err());
        assert!(rename_fields(&mut json!({"UserName":"a", "Users":["b"]})).is_err());
    }
}
