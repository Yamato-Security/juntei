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

//! Offline Group Policy processing state. A link, a policy-list entry, cached
//! settings and an extension's last run have different evidentiary meanings.
use super::{Hosts, Logs, Profiles, filetime, open, profile_of_path};
use crate::group_policy::{Report, decode, guid, invalid};
use registry::{Key, Status};
use serde_json::{Value, json};
use std::io;
use std::path::Path;

pub(crate) const HEADER: &[&str] = &[
    "Host",
    "HiveType",
    "RecordType",
    "Scope",
    "User",
    "UserSID",
    "GPO-GUID",
    "DisplayName",
    "Domain",
    "DCName",
    "DSPath",
    "FileSysPath",
    "Link",
    "Enabled",
    "NoOverride",
    "Disabled",
    "AccessDenied",
    "WQLFilterPass",
    "Version",
    "ContainerVersion",
    "FileSystemVersion",
    "ExtensionGUID",
    "Status",
    "StartTime",
    "EndTime",
    "RefreshDateTimeRaw",
    "KeyLastWritten",
    "KeyPath",
    "Raw",
    "TransactionLogStatus",
    "LogsApplied",
    "Problems",
    "SourcePath",
];

const MACHINE: &str = r"Microsoft\Windows\CurrentVersion\Group Policy";
const USER: &str = r"Software\Microsoft\Windows\CurrentVersion\Group Policy";

/// Windows registry value names are case-insensitive. Keep the recorded spelling
/// in Raw, including the different spellings of DSPath used by different branches.
struct Values(Value);

impl Values {
    fn get(&self, name: &str) -> &Value {
        self.0
            .as_object()
            .and_then(|m| m.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)))
            .map_or(&Value::Null, |(_, v)| v)
    }
    fn text(&self, name: &str) -> Option<&str> {
        self.get(name).as_str().filter(|s| !s.is_empty())
    }
    fn time(&self, hi: &str, lo: &str) -> Option<String> {
        let word = |k| self.get(k).as_u64().filter(|&n| n <= u32::MAX as u64);
        filetime((word(hi)? << 32) | word(lo)?)
    }

    fn policy(&self) -> Option<String> {
        self.text("GPOName")
            .and_then(guid)
            .or_else(|| self.text("GPOID").and_then(guid))
            .or_else(|| {
                self.text("DSPath").and_then(|s| {
                    let lower = s.to_ascii_lowercase();
                    let parent = lower.split_once(",cn=policies,")?.0;
                    let rdn = parent.rsplit([',', '/']).next()?;
                    guid(rdn.strip_prefix("cn=")?)
                })
            })
            .or_else(|| {
                let mut parts = self.text("FileSysPath")?.split(['\\', '/']);
                parts.find(|s| s.eq_ignore_ascii_case("policies"))?;
                guid(parts.next()?)
            })
    }

    fn domain(&self) -> Option<String> {
        if let Some(d) = self
            .text("DomainName")
            .or_else(|| self.text("MachineDomain"))
        {
            return Some(d.to_owned());
        }
        let parts: Vec<_> = self
            .text("DSPath")
            .unwrap_or_default()
            .split(',')
            .filter_map(|s| {
                let (name, value) = s.trim().split_once('=')?;
                (name.eq_ignore_ascii_case("DC") && !value.is_empty()).then_some(value)
            })
            .collect();
        if !parts.is_empty() {
            return Some(parts.join("."));
        }
        // In a SYSVOL path the component after SYSVOL names the policy domain.
        // The UNC server can be a DFS alias and the linked OU can be in a different domain.
        let path: Vec<_> = self.text("FileSysPath")?.split(['\\', '/']).collect();
        path.windows(3)
            .find(|p| {
                p[0].eq_ignore_ascii_case("sysvol")
                    && !p[1].is_empty()
                    && !p[1].eq_ignore_ascii_case("domain")
                    && p[2].eq_ignore_ascii_case("policies")
            })
            .map(|p| p[1].to_owned())
    }
}

fn values(key: &Key<'_>, problems: &mut Vec<String>) -> (Values, bool) {
    let (values, errors) = key.values();
    problems.extend(errors);
    let mut data = serde_json::Map::new();
    let mut replayed = key.status() == Status::Replayed;
    for v in values {
        let name = v.name();
        replayed |= v.status() == Status::Replayed;
        let decoded = if matches!(name.to_ascii_lowercase().as_str(), "password" | "cpassword") {
            json!("[redacted]")
        } else if v.size() > 16 * 1024 * 1024 {
            problems.push(format!("{name} exceeds 16 MiB"));
            Value::Null
        } else {
            match v.data() {
                Ok(bytes) => {
                    let (value, problem) = decode(v.data_type(), &bytes);
                    if let Some(why) = problem {
                        problems.push(format!("{name} - {why}"));
                    }
                    value
                }
                Err(e) => {
                    problems.push(format!("{name} - {e}"));
                    Value::Null
                }
            }
        };
        if data.insert(name.clone(), decoded).is_some() {
            problems.push(format!("Duplicate value name {name}"));
        }
    }
    (Values(Value::Object(data)), replayed)
}

fn kind(parts: &[&str]) -> &'static str {
    match parts {
        ["state", _, "gplink-list", ..] => "PolicyLink",
        ["state", _, "gpo-list", ..] => "PolicyList",
        ["state", _, "extension-list", ..] => "ExtensionState",
        ["state", _, "scripts", ..] | ["scripts", ..] => "ScriptState",
        ["state", ..] => "ProcessingState",
        ["datastore", ..] => "DataStore",
        ["history", ..] => "History",
        ["shadow", ..] => "Shadow",
        ["status", ..] => "Status",
        _ if parts.contains(&"groupmembership") => "GroupMembership",
        _ => "PolicyState",
    }
}

/// A CSE's GUID in History or Extension-List never identifies the GPO itself.
fn extension(parts: &[&str]) -> Option<String> {
    if let ["history" | "shadow", id, ..] = parts {
        return guid(id);
    }
    parts.windows(2).find_map(|p| match p[0] {
        "extension-list" | "gpextensions" => guid(p[1]),
        _ => None,
    })
}

fn scope_sid(parts: &[&str]) -> Option<String> {
    parts
        .iter()
        .find(|s| s.starts_with("s-1-") && s[4..].bytes().all(|b| b == b'-' || b.is_ascii_digit()))
        .map(|s| s.to_ascii_uppercase())
}

pub(crate) struct Context {
    hosts: Hosts,
    profiles: Profiles,
}

impl Context {
    pub(crate) fn new(replay: bool) -> Self {
        Self {
            hosts: Hosts::new(replay),
            profiles: Profiles::new(replay),
        }
    }

    pub(crate) fn read(
        &mut self,
        path: &Path,
        logs: Logs<'_>,
        report: &mut Report,
    ) -> io::Result<()> {
        let opened = open(path, logs).map_err(invalid)?;
        let root = match opened.hive_type.as_str() {
            "NTUSER.DAT" => USER,
            "SOFTWARE" => MACHINE,
            _ => return Err(invalid("Expected a SOFTWARE or NTUSER.DAT hive")),
        };
        let Some(start) = opened.hive.key(root) else {
            return Ok(());
        };
        let host = self.hosts.of(path, &opened);
        let profile = if root == USER {
            profile_of_path(path)
        } else {
            None
        };
        let sid = profile
            .as_deref()
            .and_then(|name| self.profiles.sid(path, name));
        // Only walk this subtree. The library tracks visited cells and reports damaged keys.
        for entry in opened.hive.walk_from(start, root.to_owned()) {
            let mut problems = entry.problems;
            let (data, replayed) = values(&entry.key, &mut problems);
            if problems.is_empty() && data.0.as_object().is_some_and(|m| m.is_empty()) {
                continue;
            }
            let relative = entry.path[root.len()..]
                .trim_start_matches('\\')
                .to_ascii_lowercase();
            let parts: Vec<_> = relative.split('\\').collect();
            let user_sid = scope_sid(&parts).or_else(|| sid.clone());
            let scope = if root == USER || user_sid.is_some() || parts.contains(&"user") {
                "User"
            } else {
                "Machine"
            };
            let record_type = kind(&parts);
            let mut row = json!({
                "Host": host,
                "HiveType": opened.hive_type,
                "User": profile,
                "UserSID": user_sid,
                "RecordType": record_type,
                "Scope": scope,
                "GPO-GUID": data.policy(),
                "DisplayName": data.text("DisplayName"),
                "Domain": data.domain(),
                "DCName": data.text("DCName"),
                "DSPath": data.text("DSPath"),
                "FileSysPath": data.text("FileSysPath"),
                "Link": data.text("Link").or_else(|| data.text("SOM")),
                "ExtensionGUID": extension(&parts),
                "RefreshDateTimeRaw": data.text("RefreshDateTime"),
                "KeyPath": entry.path,
                "KeyLastWritten": filetime(entry.key.last_written()),
                "TransactionLogStatus": opened.log_status(replayed),
                "LogsApplied": opened.recovery.logs_applied,
                "Problems": problems,
                "SourcePath": opened.source
            });
            for key in [
                "Enabled",
                "NoOverride",
                "AccessDenied",
                "WQLFilterPass",
                "Version",
                "Status",
            ] {
                row[key] = data.get(key).clone();
            }
            // MS-GPOL, GPO List. Each entry already has one scope.
            // Its version compares the directory and file-system copies of that scope.
            if matches!(
                record_type,
                "PolicyList" | "History" | "DataStore" | "Shadow"
            ) && let Some(version) = data
                .get("Version")
                .as_u64()
                .filter(|v| *v <= u32::MAX as u64)
            {
                row["ContainerVersion"] = json!(version & 0xffff);
                row["FileSystemVersion"] = json!(version >> 16);
            }
            row["Disabled"] = data.get("GPO-Disabled").clone();
            row["StartTime"] = json!(data.time("StartTimeHi", "StartTimeLo"));
            row["EndTime"] = json!(data.time("EndTimeHi", "EndTimeLo"));
            row["Raw"] = data.0;
            report.emit(row)?;
        }
        Ok(())
    }
}
