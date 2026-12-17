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

//! INI and security templates. Preserve duplicates, section boundaries and
//! parameters containing '='. One script slot is local to its section.
use super::{files::Source, invalid};
use serde_json::json;
use std::collections::BTreeMap;
use std::io;

#[derive(Default)]
struct Script<'a> {
    command: Option<&'a str>,
    parameters: Option<&'a str>,
}

fn script_field(name: &str) -> Option<(u32, bool)> {
    let n = name.bytes().take_while(u8::is_ascii_digit).count();
    let (index, field) = name.split_at(n);
    let number = index.parse().ok()?;
    if field.eq_ignore_ascii_case("cmdline") {
        Some((number, true))
    } else if field.eq_ignore_ascii_case("parameters") {
        Some((number, false))
    } else {
        None
    }
}

fn flush_scripts(
    source: &mut Source<'_>,
    section: &str,
    scripts: &mut BTreeMap<u32, Vec<Script<'_>>>,
) -> io::Result<()> {
    for (index, slots) in std::mem::take(scripts) {
        for slot in slots {
            let problem = slot
                .command
                .is_none_or(str::is_empty)
                .then_some("Missing script command");
            source.emit(
                "Script",
                json!({
                    "Section": section,
                    "Order": index,
                    "Command": slot.command,
                    "Parameters": slot.parameters,
                    "Problems": problem.into_iter().collect::<Vec<_>>()
                }),
            )?;
        }
    }
    Ok(())
}

pub(super) fn read(name: &str, contents: &str, source: &mut Source<'_>) -> io::Result<()> {
    let kind = match name {
        "gpt.ini" => "PolicyMetadata",
        "gpttmpl.inf" => "SecurityTemplate",
        _ => "ScriptSetting",
    };
    let mut section = "";
    let mut scripts = BTreeMap::<u32, Vec<Script<'_>>>::new();
    let mut malformed = 0;
    let mut sections = 0;
    for (index, line) in contents.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with([';', '#']) {
            continue;
        }
        if line.starts_with('[') {
            flush_scripts(source, section, &mut scripts)?;
            section = line
                .strip_prefix('[')
                .and_then(|s| s.split_once(']'))
                .map(|(s, _)| s.trim())
                .unwrap_or("");
            if section.is_empty() {
                malformed += 1;
            } else {
                sections += 1;
            }
            continue;
        }
        // Service General Setting, Registry Keys and File Security can be
        // comma-separated, with commas and '=' inside quoted paths or SDDL.
        if kind == "SecurityTemplate"
            && matches!(
                section.to_ascii_lowercase().as_str(),
                "service general setting" | "registry keys" | "file security"
            )
            && line.starts_with('"')
        {
            source.emit(
                kind,
                json!({"Section":section, "Order":index+1,"ValueData":line}),
            )?;
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            malformed += 1;
            continue;
        };
        let (key, value) = (key.trim(), value.trim());
        if section.is_empty() || key.is_empty() {
            malformed += 1;
            continue;
        }
        if kind == "ScriptSetting"
            && let Some((order, command)) = script_field(key)
        {
            let slots = scripts.entry(order).or_default();
            if slots.last().is_none_or(|s| {
                if command {
                    s.command.is_some()
                } else {
                    s.parameters.is_some()
                }
            }) {
                slots.push(Script::default());
            }
            let slot = slots.last_mut().unwrap();
            if command {
                slot.command = Some(value);
            } else {
                slot.parameters = Some(value);
            }
            continue;
        }
        let mut row = json!({"Section":section,"Order":index+1,"Name":key,"ValueData":value});
        if kind == "PolicyMetadata"
            && section.eq_ignore_ascii_case("General")
            && key.eq_ignore_ascii_case("Version")
        {
            if let Ok(version) = value.parse::<u32>() {
                row["Version"] = json!(version);
                // MS-GPOL, GPO File System Version Update. This is the whole
                // template's version, unlike the scope-specific registry list.
                row["UserVersion"] = json!(version >> 16);
                row["MachineVersion"] = json!(version & 0xffff);
            } else {
                row["Problems"] = json!(["Invalid policy version"]);
                malformed += 1;
            }
        }
        if kind == "SecurityTemplate"
            && section.eq_ignore_ascii_case("Registry Values")
            && let Some((path, name)) = key.rsplit_once('\\')
        {
            row["KeyPath"] = json!(path);
            row["ValueName"] = json!(name);
            if let Some((code, data)) = value.split_once(',')
                && let Ok(code) = code.trim().parse::<u32>()
            {
                row["ValueType"] = json!(registry::ValueType::from_code(code).name());
                row["ValueData"] = json!(data);
                row["Raw"] = json!({"Assignment":value});
            }
        }
        source.emit(kind, row)?;
    }
    flush_scripts(source, section, &mut scripts)?;
    if malformed != 0 || sections == 0 {
        return Err(invalid(format!(
            "Invalid policy INI ({sections} sections, {malformed} malformed lines)"
        )));
    }
    Ok(())
}
