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

//! Discover only policy inputs. Never open a script, follow a command, or fetch a UNC target.
use super::{Report, guid, ini, invalid, pol, preferences};
use serde_json::{Value, json};
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

pub(crate) const HEADER: &[&str] = &[
    "RecordType",
    "PolicySource",
    "GPO-GUID",
    "Domain",
    "Scope",
    "User",
    "UserSID",
    "Section",
    "Order",
    "Name",
    "Action",
    "KeyPath",
    "ValueName",
    "ValueType",
    "ValueData",
    "Command",
    "Parameters",
    "Version",
    "UserVersion",
    "MachineVersion",
    "ItemUID",
    "Disabled",
    "Changed",
    "Raw",
    "Problems",
    "SourcePath",
];

const MAX_BYTES: u64 = 32 * 1024 * 1024;
const NAMES: &[&str] = &[
    "gpt.ini",
    "gpttmpl.inf",
    "scripts.ini",
    "psscripts.ini",
    "registry.pol",
    "gpo.cmt",
    "comment.cmtx",
];

pub(super) fn candidate(name: &str) -> bool {
    NAMES.iter().any(|n| name.eq_ignore_ascii_case(n))
        || name
            .get(name.len().saturating_sub(4)..)
            .is_some_and(|s| s.eq_ignore_ascii_case(".xml"))
}

fn parents(path: &Path) -> Vec<String> {
    path.parent()
        .into_iter()
        .flat_map(Path::iter)
        .map(|s| s.to_string_lossy().into_owned())
        .collect()
}

fn history(parts: &[String]) -> bool {
    parts
        .windows(3)
        .any(|p| p == ["microsoft", "group policy", "history"])
}

/// Keep the staging and discovery predicates identical. In particular, unrelated
/// XML in an application's preferences directory must not trigger this parser.
pub(crate) fn is_policy_file(path: &Path) -> bool {
    let Some(name) = path
        .file_name()
        .and_then(|n| n.to_str())
        .filter(|n| candidate(n))
    else {
        return false;
    };
    let lower = name.to_ascii_lowercase();
    let parts: Vec<_> = parents(path)
        .into_iter()
        .map(|s| s.to_ascii_lowercase())
        .collect();
    // The component store keeps compressed copies of Windows' own files, such as a
    // registry.pol template. They are not policy and do not parse.
    if parts.iter().any(|s| s == "winsxs") {
        return false;
    }
    if !matches!(lower.as_str(), "scripts.ini" | "psscripts.ini") && !lower.ends_with(".xml") {
        return true;
    }
    let policy = parts.iter().any(|s| {
        matches!(
            s.as_str(),
            "grouppolicy" | "grouppolicyusers" | "sysvol" | "sysvol_dfsr"
        ) || guid(s).is_some()
    });
    if lower.ends_with(".xml") {
        return history(&parts)
            || parts.iter().enumerate().any(|(i, s)| {
                s == "preferences"
                    && (policy || i > 0 && matches!(parts[i - 1].as_str(), "machine" | "user"))
            });
    }
    policy || history(&parts) || parts.last().is_some_and(|s| s == "scripts")
}

pub(super) struct Source<'a> {
    report: &'a mut Report,
    base: Value,
}

impl Source<'_> {
    /// Only a Policies or history path (or a standalone GPO folder) identifies
    /// the policy. Do not promote arbitrary GUIDs from item names and user data.
    fn metadata(path: &Path) -> Value {
        let original = parents(path);
        let parts: Vec<_> = original.iter().map(|s| s.to_ascii_lowercase()).collect();
        let contains = |word: &str| parts.iter().any(|s| s == word);
        let user = parts
            .windows(3)
            .rposition(|p| {
                matches!(p[0].as_str(), "users" | "documents and settings") && p[2] == "appdata"
            })
            .map(|i| &original[i + 1]);
        let sid = original.iter().rev().find(|s| {
            s.get(..4).is_some_and(|p| p.eq_ignore_ascii_case("s-1-"))
                && s[4..].bytes().all(|c| c == b'-' || c.is_ascii_digit())
        });
        let origin = if parts.windows(2).any(|p| p == ["grouppolicy", "datastore"]) {
            "DataStore"
        } else if history(&parts) {
            "PreferenceHistory"
        } else if contains("sysvol") || contains("sysvol_dfsr") {
            "SYSVOL"
        } else if contains("grouppolicyusers") {
            "LocalUserPolicy"
        } else if contains("grouppolicy") {
            "LocalPolicy"
        } else {
            "Standalone"
        };
        let policy = parts
            .windows(2)
            .rev()
            .find_map(|p| {
                matches!(p[0].as_str(), "policies" | "history")
                    .then(|| guid(&p[1]))
                    .flatten()
            })
            .or_else(|| {
                parts.iter().enumerate().rev().find_map(|(i, s)| {
                    (i + 1 == parts.len() || matches!(parts[i + 1].as_str(), "user" | "machine"))
                        .then(|| guid(s))
                        .flatten()
                })
            });
        // A home directory called "user" (including the analyst's own) is not a scope.
        let root = parts.iter().rposition(|s| {
            matches!(
                s.as_str(),
                "policies"
                    | "history"
                    | "grouppolicy"
                    | "grouppolicyusers"
                    | "sysvol"
                    | "sysvol_dfsr"
            ) || guid(s).is_some()
        });
        let file_name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_ascii_lowercase();
        let scope = parts
            .iter()
            .enumerate()
            .skip(root.unwrap_or(0))
            .rev()
            .find_map(|(i, s)| {
                // A partial export can start at User/Preferences or Machine/Scripts.
                // Without a policy root require a scope-specific subpath or file.
                if root.is_none() {
                    match parts.get(i + 1).map(String::as_str) {
                        Some("preferences" | "scripts" | "microsoft") => {}
                        None if matches!(file_name.as_str(), "registry.pol" | "comment.cmtx") => {}
                        _ => return None,
                    }
                }
                match s.as_str() {
                    "machine" => Some("Machine"),
                    "user" | "grouppolicyusers" => Some("User"),
                    _ => None,
                }
            })
            .or_else(|| {
                if history(&parts) {
                    if user.is_some() || sid.is_some() {
                        Some("User")
                    } else if contains("programdata") {
                        Some("Machine")
                    } else {
                        None
                    }
                } else {
                    None
                }
            });
        let domain = parts
            .windows(3)
            .rposition(|p| p[0] == "sysvol" && p[2] == "policies" && p[1] != "domain")
            .map(|i| &original[i + 1]);
        json!({
            "PolicySource": origin,
            "GPO-GUID": policy,
            "Domain": domain,
            "Scope": scope,
            "User": user,
            "UserSID": sid,
            "SourcePath": path.to_string_lossy()
        })
    }

    pub fn emit(&mut self, kind: &str, mut row: Value) -> io::Result<()> {
        row["RecordType"] = json!(kind);
        row.as_object_mut()
            .unwrap()
            .extend(self.base.as_object().unwrap().clone());
        self.report.emit(row)
    }
}

/// Group Policy text is commonly UTF-16LE with a BOM, but INI files and comments
/// also occur in plain UTF-8 or BOM-less UTF-16. Don't silently replace bad bytes.
fn text(bytes: &[u8]) -> io::Result<String> {
    let (enc, skip) = encoding_rs::Encoding::for_bom(bytes).unwrap_or_else(|| {
        let prefix = &bytes[..bytes.len().min(128)];
        let nul = |offset| {
            prefix
                .iter()
                .skip(offset)
                .step_by(2)
                .filter(|&&b| b == 0)
                .count()
        };
        if nul(1) > prefix.len() / 8 {
            (encoding_rs::UTF_16LE, 0)
        } else if nul(0) > prefix.len() / 8 {
            (encoding_rs::UTF_16BE, 0)
        } else {
            (encoding_rs::UTF_8, 0)
        }
    });
    let value = enc
        .decode_without_bom_handling_and_without_replacement(&bytes[skip..])
        .ok_or_else(|| invalid("Invalid UTF-8 or UTF-16 policy text"))?;
    let value = value.trim_end_matches('\0');
    if value.contains('\0') {
        return Err(invalid("Unexpected embedded NUL in policy text"));
    }
    Ok(value.to_owned())
}

pub(crate) fn read(path: &Path, report: &mut Report) -> io::Result<()> {
    let name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
    if !candidate(&name) {
        return Err(invalid(
            "Expected Registry.pol, GPT.ini, GptTmpl.inf, scripts.ini, psscripts.ini, GPO.cmt, comment.cmtx or preference XML",
        ));
    }
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|f| f.take(MAX_BYTES + 1).read_to_end(&mut bytes))
        .map_err(invalid)?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(invalid(
            "Policy file exceeds the 32 MiB per-file safety limit",
        ));
    }
    if bytes.is_empty() {
        return Err(invalid("Empty policy file"));
    }
    let mut source = Source {
        report,
        base: Source::metadata(path),
    };
    if name == "registry.pol" {
        return pol::read(&bytes, &mut source);
    }
    let value = text(&bytes)?;
    match name.as_str() {
        "gpo.cmt" => source.emit("PolicyComment", json!({"ValueData":value})),
        "comment.cmtx" => preferences::read(&value, true, &mut source),
        _ if name.ends_with(".xml") => preferences::read(&value, false, &mut source),
        _ => ini::read(&name, &value, &mut source),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn component_store_copies_are_not_policy_files() {
        assert!(is_policy_file(Path::new(
            "C/Windows/System32/GroupPolicy/Machine/Registry.pol"
        )));
        assert!(is_policy_file(Path::new(
            "C/Windows/SYSVOL/domain/Policies/{31B2F340-016D-11D2-945F-00C04FB984F9}/GPT.INI"
        )));
        for path in [
            "C/Windows/WinSxS/amd64_example_31bf3856ad364e35_10.0.17763.1_none_0123456789abcdef/registry.pol",
            "C/Windows/winsxs/x86_example_31bf3856ad364e35_10.0.17763.1_none_0123456789abcdef/GPT.INI",
        ] {
            assert!(!is_policy_file(Path::new(path)), "{path}");
        }
    }
}
