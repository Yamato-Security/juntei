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

//! GPO folders (the Group Policy template, GPT): `Policies\{GUID}\` under SYSVOL, a copy in a
//! computer's Group Policy cache, or local policy. Every file is listed with its size, times as
//! found and SHA-256, and the settings attackers use most are read:
//!
//! - `GPT.INI`: the version (user half in the high 16 bits, computer half in the low 16 bits).
//! - Group Policy Preferences XML (MS-GPPREF): every item with a `Properties` element; the
//!   type-specific fields (task commands and accounts, group members, service and file
//!   targets, registry values, shortcuts, drive maps). A `cpassword` is reported as present,
//!   never decrypted or copied.
//! - `scripts.ini` and `psscripts.ini`: startup, shutdown, logon and logoff scripts.
//! - `Registry.pol` (MS-GPREG): every value, with the special `**del.` actions.
//! - `GptTmpl.inf`: security template sections (group membership, user rights, registry values,
//!   services, file security, system access).
//! - `audit.csv` (advanced audit policy) and software installation `.aas` packages.
//!
//! Tags name what a setting is (an immediate task, a script, a local administrators change, a
//! cpassword, a user right); they say nothing about intent.

use super::model::{guid_key, is_guid};
use crate::persistence_hunter::file_checks::decode_text;
use crate::persistence_hunter::file_checks::text::parse_ini;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

/// Files above this size are listed but not read.
const MAX_PARSED_FILE: u64 = 32 * 1024 * 1024;
/// Files above this size get no SHA-256 (it would read them whole).
const MAX_HASHED_FILE: u64 = 256 * 1024 * 1024;
/// The most files listed per GPO folder.
const MAX_FILES: usize = 20_000;
const MAX_DEPTH: usize = 24;

/// A file of a GPO folder.
#[derive(Clone, Debug, Default)]
pub struct FileRow {
    pub folder: String,
    pub path: String,
    pub size: u64,
    pub created: Option<String>,
    pub modified: Option<String>,
    pub accessed: Option<String>,
    pub sha256: String,
    pub tags: Vec<String>,
    pub problem: String,
}

/// A setting read from a GPO folder.
#[derive(Clone, Debug, Default)]
pub struct SettingRow {
    pub half: String,
    pub area: String,
    pub file: String,
    pub item: String,
    pub action: String,
    pub target: String,
    pub value: String,
    pub command: String,
    pub arguments: String,
    pub run_as: String,
    /// A GPP item's `changed` time (UTC by MS-GPPREF), as RFC 3339.
    pub item_changed: String,
    pub targeting: String,
    pub tags: Vec<String>,
    pub details: String,
    pub problem: String,
}

/// What one GPO folder holds.
#[derive(Clone, Debug, Default)]
pub struct Folder {
    pub path: PathBuf,
    pub gpo_key: String,
    pub source: String,
    pub computer: String,
    pub version: Option<u32>,
    pub display_name: Option<String>,
    pub files: Vec<FileRow>,
    pub settings: Vec<SettingRow>,
    pub problems: Vec<String>,
    /// The client-side extensions the folder's content needs: (half, extension GUID).
    pub implied: std::collections::BTreeSet<(String, String)>,
}

/// The client-side extension that processes a file of a GPO folder (its lower-case path below
/// the folder), when the file holds settings.
pub fn implied_extension(lower: &str) -> Option<&'static str> {
    let name = lower.rsplit('\\').next().unwrap_or("");
    Some(match name {
        "registry.pol" => "35378EAC-683F-11D2-A89A-00C04FBBCFA2",
        "scripts.ini" | "psscripts.ini" => "42B5FAAE-6536-11D2-AE5A-0000F87571E3",
        "gpttmpl.inf" => "827D319E-6EAC-11D2-A4EA-00C04F79F83A",
        "audit.csv" => "F3CCC681-B74C-4060-9F26-CD84525DCA2A",
        n if n.ends_with(".aas") => "C6DC5466-785A-11D2-84D0-00C04FB169F7",
        _ if !lower.contains("\\preferences\\") => return None,
        "scheduledtasks.xml" => "AADCED64-746C-4633-A97C-D61349046527",
        "groups.xml" => "17D89FEC-5C44-4972-B12D-241CAEF74509",
        "services.xml" => "91FBB303-0CD5-4055-BF42-E512A681B325",
        "files.xml" => "7150F9BF-48AD-4DA4-A49C-29EF4A8369BA",
        "registry.xml" => "B087BE9D-ED37-454F-AF9C-04291E351182",
        "shortcuts.xml" => "C418DD9D-0D14-4EFB-8FBF-CFE535C8FAC7",
        "drives.xml" => "5794DAFD-BE60-433F-88A2-1A31939AC01F",
        "datasources.xml" => "728EE579-943C-4519-9EF7-AB56765798ED",
        "printers.xml" => "BC75B1ED-5833-4858-9BB8-CBF0B166DF9D",
        "environmentvariables.xml" => "0E28E245-9368-4853-AD84-6DA3BA35BB75",
        "inifiles.xml" => "74EE6C03-5363-4554-B161-627540339CAB",
        "folders.xml" => "6232C319-91AC-4931-9385-E70C2B099F0E",
        "networkshares.xml" => "6A4C88C6-C502-4F74-8F60-2CB23EDC24E2",
        "poweroptions.xml" => "E62688F0-25FD-4C90-BFF5-F508B9D2E31F",
        "folderoptions.xml" => "A3F3E39B-5D83-4940-B954-28315B82F0A8",
        "internetsettings.xml" => "E47248BA-94CC-49C4-BBB5-9EB7F05183D0",
        "devices.xml" => "1A6364EB-776B-4120-ADE1-B63A406A76B5",
        "networkoptions.xml" => "3A0DBA37-F8B2-4356-83DE-3E90BD5C261F",
        _ => return None,
    })
}

/// GPO folders under `root`: directories named `{GUID}` in a `Policies` directory (any case),
/// `root` itself when it is one. The Group Policy cache of a computer (System32\GroupPolicy\
/// DataStore) is not SYSVOL and is left to the host evidence. Symbolic links aren't followed.
pub fn find_gpo_folders(root: &Path) -> Vec<(PathBuf, String)> {
    let mut out = Vec::new();
    let name_of = |p: &Path| {
        p.file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default()
    };
    if is_guid(&name_of(root)) {
        return vec![(root.to_path_buf(), guid_key(&name_of(root)))];
    }
    let mut stack = vec![(root.to_path_buf(), 0usize)];
    while let Some((dir, depth)) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        let in_policies = name_of(&dir).eq_ignore_ascii_case("Policies");
        let mut children = Vec::new();
        for entry in entries.flatten() {
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if !kind.is_dir() {
                continue;
            }
            let path = entry.path();
            let name = name_of(&path);
            if in_policies && is_guid(&name) {
                out.push((path, guid_key(&name)));
            } else if depth < 12 && !is_gp_cache(&path) {
                children.push((path, depth + 1));
            }
        }
        stack.extend(children);
    }
    out.sort();
    out
}

/// `…\System32\GroupPolicy\DataStore`: a computer's cache, not SYSVOL.
fn is_gp_cache(path: &Path) -> bool {
    let parts: Vec<String> = path
        .components()
        .map(|c| c.as_os_str().to_string_lossy().to_ascii_lowercase())
        .collect();
    parts
        .windows(3)
        .any(|w| w[0] == "system32" && w[1] == "grouppolicy" && w[2] == "datastore")
}

/// The label of a SYSVOL copy: DFS Replication's private folders hold older or conflicting
/// copies.
pub fn sysvol_source(path: &Path) -> String {
    let lower = path
        .to_string_lossy()
        .to_ascii_lowercase()
        .replace('\\', "/");
    if lower.contains("/dfsrprivate/") {
        "SYSVOL (DfsrPrivate copy)".into()
    } else {
        "SYSVOL".into()
    }
}

fn time(t: std::io::Result<std::time::SystemTime>) -> Option<String> {
    let t = t.ok()?;
    let d: chrono::DateTime<chrono::Utc> = t.into();
    Some(d.to_rfc3339_opts(chrono::SecondsFormat::AutoSi, true))
}

fn read_file(path: &Path, limit: u64) -> Result<Vec<u8>, String> {
    crate::image_files::materialize(path).map_err(|e| e.to_string())?;
    let file = fs::File::open(path).map_err(|e| e.to_string())?;
    let mut data = Vec::new();
    file.take(limit + 1)
        .read_to_end(&mut data)
        .map_err(|e| e.to_string())?;
    if data.len() as u64 > limit {
        return Err(format!("larger than {limit} bytes; not read"));
    }
    Ok(data)
}

fn sha256(path: &Path) -> Result<String, String> {
    crate::image_files::materialize(path).map_err(|e| e.to_string())?;
    let mut file = fs::File::open(path).map_err(|e| e.to_string())?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 1 << 16];
    loop {
        let n = file.read(&mut buffer).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        hasher.update(&buffer[..n]);
    }
    Ok(crate::util::hex_lower(&hasher.finalize()))
}

/// Text in any of the encodings Group Policy writes: UTF-16 (with or without a byte order
/// mark), UTF-8, or the ANSI code page.
pub fn text(raw: &[u8]) -> Result<String, String> {
    if raw.starts_with(&[0xff, 0xfe])
        || raw.starts_with(&[0xfe, 0xff])
        || raw.starts_with(&[0xef, 0xbb, 0xbf])
    {
        return decode_text(raw, true);
    }
    let odd_zeros = raw.iter().skip(1).step_by(2).filter(|&&b| b == 0).count();
    if raw.len() >= 4 && raw.len().is_multiple_of(2) && odd_zeros * 2 > raw.len() / 2 {
        let units: Vec<u16> = raw
            .as_chunks::<2>()
            .0
            .iter()
            .map(|u| u16::from_le_bytes(*u))
            .collect();
        return Ok(String::from_utf16_lossy(&units));
    }
    decode_text(raw, true)
}

/// Read a GPO folder.
pub fn read_folder(dir: &Path, gpo_key: &str, source: &str, computer: &str) -> Folder {
    let mut folder = Folder {
        path: dir.to_path_buf(),
        gpo_key: gpo_key.to_owned(),
        source: source.to_owned(),
        computer: computer.to_owned(),
        ..Folder::default()
    };
    let mut files = Vec::new();
    let mut stack = vec![(dir.to_path_buf(), 0usize)];
    while let Some((d, depth)) = stack.pop() {
        let Ok(entries) = fs::read_dir(&d) else {
            folder
                .problems
                .push(format!("{}: can't list the folder", d.display()));
            continue;
        };
        for entry in entries.flatten() {
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() && depth < MAX_DEPTH {
                stack.push((entry.path(), depth + 1));
            } else if kind.is_file() {
                files.push(entry.path());
            }
        }
    }
    files.sort();
    if files.len() > MAX_FILES {
        folder.problems.push(format!(
            "{} files; the first {MAX_FILES} are listed",
            files.len()
        ));
        files.truncate(MAX_FILES);
    }
    for path in files {
        let relative = path
            .strip_prefix(dir)
            .unwrap_or(&path)
            .components()
            .map(|c| c.as_os_str().to_string_lossy().to_string())
            .collect::<Vec<_>>()
            .join("\\");
        let meta = fs::metadata(&path);
        let size = meta
            .as_ref()
            .map(|m| crate::image_files::len(&path, m.len()))
            .unwrap_or(0);
        let mut row = FileRow {
            folder: dir.display().to_string(),
            path: relative.clone(),
            size,
            created: meta.as_ref().ok().and_then(|m| time(m.created())),
            modified: meta.as_ref().ok().and_then(|m| time(m.modified())),
            accessed: meta.as_ref().ok().and_then(|m| time(m.accessed())),
            ..FileRow::default()
        };
        if size <= MAX_HASHED_FILE {
            match sha256(&path) {
                Ok(h) => row.sha256 = h,
                Err(e) => row.problem = e,
            }
        }
        let lower = relative.to_ascii_lowercase().replace('/', "\\");
        let extension = lower.rsplit('.').next().unwrap_or("");
        if matches!(
            extension,
            "exe"
                | "dll"
                | "ps1"
                | "psm1"
                | "bat"
                | "cmd"
                | "vbs"
                | "vbe"
                | "js"
                | "jse"
                | "wsf"
                | "hta"
                | "msi"
                | "lnk"
                | "scr"
        ) {
            row.tags.push("ExecutableOrScript".into());
        }
        let half = if lower.starts_with("machine\\") {
            "Computer"
        } else if lower.starts_with("user\\") {
            "User"
        } else {
            ""
        };
        let base = SettingRow {
            half: half.to_owned(),
            file: relative.clone(),
            ..SettingRow::default()
        };
        let name = lower.rsplit('\\').next().unwrap_or("");
        let parsed = name == "gpt.ini"
            || name == "registry.pol"
            || name == "scripts.ini"
            || name == "psscripts.ini"
            || name == "gpttmpl.inf"
            || name == "audit.csv"
            || extension == "aas"
            || (lower.contains("\\preferences\\") && extension == "xml");
        if parsed {
            match read_file(&path, MAX_PARSED_FILE) {
                Ok(data) => {
                    let before = folder.settings.len();
                    let result = if name == "gpt.ini" {
                        gpt_ini(&data, &base, &mut folder)
                    } else if name == "registry.pol" {
                        registry_pol(&data, &base, &mut folder.settings)
                    } else if name == "scripts.ini" || name == "psscripts.ini" {
                        scripts(&data, &base, name == "psscripts.ini", &mut folder.settings)
                    } else if name == "gpttmpl.inf" {
                        security_template(&data, &base, &mut folder.settings)
                    } else if name == "audit.csv" {
                        audit_csv(&data, &base, &mut folder.settings)
                    } else if extension == "aas" {
                        software_installation(&data, &base, name, &mut folder.settings);
                        Ok(())
                    } else {
                        preferences(&data, &base, &mut folder.settings)
                    };
                    if result.is_ok()
                        && !half.is_empty()
                        && folder.settings[before..]
                            .iter()
                            .any(|s| s.problem.is_empty() && s.area != "GPT.INI")
                        && let Some(cse) = implied_extension(&lower)
                    {
                        folder.implied.insert((half.to_owned(), cse.to_owned()));
                    }
                    if let Err(e) = result {
                        folder.settings.truncate(before);
                        let mut problem = base.clone();
                        problem.area = "Unreadable file".into();
                        problem.problem = e.clone();
                        folder.settings.push(problem);
                        row.problem = e;
                    }
                    if extension == "aas" {
                        row.tags.push("SoftwareInstallation".into());
                    }
                }
                Err(e) => row.problem = e,
            }
        }
        folder.files.push(row);
    }
    folder
}

fn gpt_ini(data: &[u8], base: &SettingRow, folder: &mut Folder) -> Result<(), String> {
    let text = text(data)?;
    let mut section = String::new();
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].to_ascii_lowercase();
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if section != "general" {
            continue;
        }
        match key.trim().to_ascii_lowercase().as_str() {
            "version" => folder.version = value.trim().parse::<u32>().ok(),
            "displayname" => folder.display_name = Some(value.trim().to_owned()),
            _ => {}
        }
    }
    let mut row = base.clone();
    row.area = "GPT.INI".into();
    row.item = "Version".into();
    match folder.version {
        Some(v) => {
            row.value = format!("{v} (user {}, computer {})", v >> 16, v & 0xffff);
        }
        None => row.problem = "no [General] Version".into(),
    }
    if let Some(name) = &folder.display_name {
        row.details = format!("displayName={name}");
    }
    folder.settings.push(row);
    Ok(())
}

fn utf16z(data: &[u8], at: &mut usize) -> Option<String> {
    let mut units = Vec::new();
    while *at + 1 < data.len() {
        let u = u16::from_le_bytes([data[*at], data[*at + 1]]);
        *at += 2;
        if u == 0 {
            return Some(String::from_utf16_lossy(&units));
        }
        units.push(u);
    }
    None
}

fn reg_type(code: u32) -> String {
    match code {
        0 => "REG_NONE".into(),
        1 => "REG_SZ".into(),
        2 => "REG_EXPAND_SZ".into(),
        3 => "REG_BINARY".into(),
        4 => "REG_DWORD".into(),
        5 => "REG_DWORD_BIG_ENDIAN".into(),
        7 => "REG_MULTI_SZ".into(),
        11 => "REG_QWORD".into(),
        other => format!("type {other}"),
    }
}

fn reg_data(code: u32, data: &[u8]) -> String {
    let utf16 = |d: &[u8]| {
        let units: Vec<u16> = d
            .as_chunks::<2>()
            .0
            .iter()
            .map(|u| u16::from_le_bytes(*u))
            .collect();
        String::from_utf16_lossy(&units)
    };
    match code {
        1 | 2 => utf16(data).trim_end_matches('\0').to_owned(),
        7 => utf16(data)
            .split('\0')
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" | "),
        4 if data.len() >= 4 => {
            u32::from_le_bytes([data[0], data[1], data[2], data[3]]).to_string()
        }
        5 if data.len() >= 4 => {
            u32::from_be_bytes([data[0], data[1], data[2], data[3]]).to_string()
        }
        11 if data.len() >= 8 => {
            u64::from_le_bytes(data[..8].try_into().unwrap_or([0; 8])).to_string()
        }
        _ => crate::util::hex_lower(data),
    }
}

/// Registry.pol: `PReg`, version 1, then `[key;value;type;size;data]` entries whose brackets
/// and separators are UTF-16LE characters.
pub fn registry_pol(
    data: &[u8],
    base: &SettingRow,
    out: &mut Vec<SettingRow>,
) -> Result<(), String> {
    if data.len() < 8 || &data[..4] != b"PReg" {
        return Err("not a Registry.pol file (no PReg signature)".into());
    }
    let version = u32::from_le_bytes([data[4], data[5], data[6], data[7]]);
    if version != 1 {
        return Err(format!("Registry.pol version {version}"));
    }
    let hive = if base.half == "User" { "HKCU" } else { "HKLM" };
    let unit = |at: usize| {
        data.get(at..at + 2)
            .map(|b| u16::from_le_bytes([b[0], b[1]]))
    };
    let mut at = 8;
    let mut count = 0;
    while at < data.len() {
        if unit(at) != Some(u16::from(b'[')) {
            return Err(format!(
                "entry {} doesn't start with '[' at byte {at}",
                count + 1
            ));
        }
        at += 2;
        let key = utf16z(data, &mut at).ok_or("a key name is cut short")?;
        let semicolon = |at: &mut usize| -> Result<(), String> {
            if unit(*at) != Some(u16::from(b';')) {
                return Err(format!("missing ';' at byte {at}"));
            }
            *at += 2;
            Ok(())
        };
        semicolon(&mut at)?;
        let value = utf16z(data, &mut at).ok_or("a value name is cut short")?;
        semicolon(&mut at)?;
        let kind = data
            .get(at..at + 4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
            .ok_or("a type is cut short")?;
        at += 4;
        semicolon(&mut at)?;
        let size = data
            .get(at..at + 4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
            .ok_or("a size is cut short")?;
        at += 4;
        semicolon(&mut at)?;
        let bytes = data.get(at..at + size).ok_or("data is cut short")?;
        at += size;
        if unit(at) != Some(u16::from(b']')) {
            return Err(format!("entry {} doesn't end with ']'", count + 1));
        }
        at += 2;
        count += 1;
        let mut row = base.clone();
        row.area = "Registry.pol".into();
        row.target = format!("{hive}\\{key}");
        let lower = value.to_ascii_lowercase();
        let decoded = reg_data(kind, bytes);
        let (action, item) = if lower.starts_with("**del.") {
            ("Delete value", value[6..].to_owned())
        } else if lower.starts_with("**delvals") {
            ("Delete all values", String::new())
        } else if lower == "**deletevalues" {
            ("Delete values", decoded.clone())
        } else if lower == "**deletekeys" {
            ("Delete subkeys", decoded.clone())
        } else if lower == "**securekey" {
            ("Secure key", String::new())
        } else if lower.starts_with("**soft.") {
            ("Set if missing", value[7..].to_owned())
        } else {
            ("Set", value.clone())
        };
        row.action = action.into();
        row.item = item;
        if action == "Set" || action == "Set if missing" || action == "Secure key" {
            row.value = decoded;
        }
        row.details = format!("type={}", reg_type(kind));
        tag_registry(&mut row, &key, &value);
        out.push(row);
    }
    Ok(())
}

/// Tags for registry settings that change what runs or what defends.
fn tag_registry(row: &mut SettingRow, key: &str, value: &str) {
    let k = key.to_ascii_lowercase().replace('/', "\\");
    let v = value.to_ascii_lowercase();
    let k = k
        .trim_start_matches("hkey_local_machine\\")
        .trim_start_matches("hkey_current_user\\");
    if k.ends_with("\\currentversion\\run")
        || k.ends_with("\\currentversion\\runonce")
        || k.ends_with("\\currentversion\\runservices")
        || (k.ends_with("\\currentversion\\winlogon") && matches!(v.as_str(), "shell" | "userinit"))
        || (k.contains("\\image file execution options\\") && v == "debugger")
    {
        row.tags.push("Autostart".into());
    }
    if k.contains("policies\\microsoft\\windows defender") {
        row.tags.push("DefenderPolicy".into());
    }
    if k.ends_with("software\\policies\\microsoft\\windows\\system") && v == "userpolicymode" {
        row.tags.push("Loopback".into());
    }
    if k.contains("windowsfirewall") || k.contains("\\firewallpolicy") {
        row.tags.push("FirewallPolicy".into());
    }
    if k.ends_with("\\lsa") || k.contains("\\wdigest") {
        row.tags.push("CredentialSetting".into());
    }
    if k.contains("\\terminal services") || k.ends_with("\\terminal server") {
        row.tags.push("RemoteDesktop".into());
    }
}

fn scripts(
    data: &[u8],
    base: &SettingRow,
    powershell: bool,
    out: &mut Vec<SettingRow>,
) -> Result<(), String> {
    let text = text(data)?;
    let (commands, damaged) = parse_ini(&text);
    for (section, command, parameters) in commands {
        let mut row = base.clone();
        let name = match section.as_str() {
            "startup" => "Startup",
            "shutdown" => "Shutdown",
            "logon" => "Logon",
            "logoff" => "Logoff",
            other => other,
        };
        row.area = if powershell {
            format!("PowerShell scripts ({name})")
        } else {
            format!("Scripts ({name})")
        };
        row.item = name.into();
        row.command = command;
        row.arguments = parameters;
        row.tags.push("Script".into());
        out.push(row);
    }
    if !damaged.is_empty() {
        let mut row = base.clone();
        row.area = if powershell {
            "PowerShell scripts"
        } else {
            "Scripts"
        }
        .into();
        row.problem = format!(
            "lines {} are not key=value",
            damaged
                .iter()
                .map(usize::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        );
        out.push(row);
    }
    Ok(())
}

/// GptTmpl.inf: every entry of every section, with the sections that matter tagged.
fn security_template(
    data: &[u8],
    base: &SettingRow,
    out: &mut Vec<SettingRow>,
) -> Result<(), String> {
    let text = text(data)?;
    let mut section = String::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with(';') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].to_owned();
            continue;
        }
        let lower_section = section.to_ascii_lowercase();
        if matches!(lower_section.as_str(), "unicode" | "version") {
            continue;
        }
        let (key, value) = match line.split_once('=') {
            Some((k, v)) => (k.trim().to_owned(), v.trim().to_owned()),
            None => (line.to_owned(), String::new()),
        };
        let mut row = base.clone();
        row.half = "Computer".into();
        row.area = format!("Security template [{section}]");
        row.item = key.trim_matches('"').to_owned();
        row.value = value.clone();
        match lower_section.as_str() {
            "group membership" => {
                let (group, relation) = key
                    .rsplit_once("__")
                    .map_or((key.as_str(), ""), |(g, r)| (g, r));
                row.target = group.trim_start_matches('*').to_owned();
                row.action = match relation.to_ascii_lowercase().as_str() {
                    "members" => "Members are",
                    "memberof" => "Is a member of",
                    _ => "",
                }
                .into();
                let g = row.target.to_ascii_lowercase();
                if g == "s-1-5-32-544" || g == "administrators" {
                    row.tags.push("LocalAdminChange".into());
                }
                row.tags.push("GroupMembership".into());
            }
            "privilege rights" => row.tags.push("UserRight".into()),
            "registry values" => {
                row.target = key.clone();
                if let Some((path, name)) = key.rsplit_once('\\') {
                    tag_registry(&mut row, path, name);
                }
            }
            "service general setting" => {
                let parts: Vec<&str> = line.splitn(3, ',').collect();
                row.item = parts[0].trim().trim_matches('"').to_owned();
                row.value = parts
                    .get(1)
                    .map(|s| s.trim().to_owned())
                    .unwrap_or_default();
                row.details = parts
                    .get(2)
                    .map(|s| s.trim().trim_matches('"').to_owned())
                    .unwrap_or_default();
                row.tags.push("Service".into());
            }
            "file security" | "registry keys" => {
                let parts: Vec<&str> = line.splitn(3, ',').collect();
                row.item = parts[0].trim().trim_matches('"').to_owned();
                row.value = parts
                    .get(1)
                    .map(|s| s.trim().to_owned())
                    .unwrap_or_default();
                row.details = parts
                    .get(2)
                    .map(|s| s.trim().trim_matches('"').to_owned())
                    .unwrap_or_default();
            }
            _ => {}
        }
        out.push(row);
    }
    Ok(())
}

fn audit_csv(data: &[u8], base: &SettingRow, out: &mut Vec<SettingRow>) -> Result<(), String> {
    let text = text(data)?;
    let mut reader = csv::ReaderBuilder::new()
        .flexible(true)
        .from_reader(text.as_bytes());
    let headers = reader.headers().map_err(|e| e.to_string())?.clone();
    let col = |name: &str| {
        headers
            .iter()
            .position(|h| h.trim().eq_ignore_ascii_case(name))
    };
    let (sub, inclusion) = (col("Subcategory"), col("Inclusion Setting"));
    for record in reader.records() {
        let record = record.map_err(|e| e.to_string())?;
        let mut row = base.clone();
        row.half = "Computer".into();
        row.area = "Advanced audit policy".into();
        row.item = sub.and_then(|i| record.get(i)).unwrap_or("").to_owned();
        row.value = inclusion
            .and_then(|i| record.get(i))
            .unwrap_or("")
            .to_owned();
        out.push(row);
    }
    Ok(())
}

/// A software installation package (.aas): the UNC paths and package names it holds.
fn software_installation(data: &[u8], base: &SettingRow, name: &str, out: &mut Vec<SettingRow>) {
    let units: Vec<u16> = data
        .as_chunks::<2>()
        .0
        .iter()
        .map(|u| u16::from_le_bytes(*u))
        .collect();
    let mut strings = Vec::new();
    let mut current = String::new();
    for u in units {
        match char::from_u32(u32::from(u)) {
            Some(c) if !c.is_control() => current.push(c),
            _ => {
                let lower = current.to_ascii_lowercase();
                if current.len() >= 5
                    && (lower.starts_with("\\\\") || lower.ends_with(".msi"))
                    && !strings.contains(&current)
                {
                    strings.push(current.clone());
                }
                current.clear();
            }
        }
    }
    let mut row = base.clone();
    row.area = "Software installation".into();
    row.item = name.into();
    row.value = strings.join(" | ");
    row.tags.push("SoftwareInstallation".into());
    out.push(row);
}

/// A small element tree of a Preferences file.
#[derive(Clone, Debug, Default)]
struct Element {
    name: String,
    attributes: Vec<(String, String)>,
    children: Vec<Element>,
    text: String,
}

impl Element {
    fn attr(&self, name: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    fn child(&self, name: &str) -> Option<&Element> {
        self.children
            .iter()
            .find(|c| c.name.eq_ignore_ascii_case(name))
    }

    /// The text of the first descendant named `name`.
    fn find_text(&self, name: &str) -> Option<String> {
        for c in &self.children {
            if c.name.eq_ignore_ascii_case(name) {
                return Some(c.text.trim().to_owned());
            }
            if let Some(t) = c.find_text(name) {
                return Some(t);
            }
        }
        None
    }

    fn has_cpassword(&self) -> bool {
        self.attributes
            .iter()
            .any(|(k, v)| k.eq_ignore_ascii_case("cpassword") && !v.is_empty())
            || self.children.iter().any(Element::has_cpassword)
    }
}

fn xml_tree(data: &[u8]) -> Result<Element, String> {
    use quick_xml::Reader;
    use quick_xml::events::{BytesStart, Event};
    let text = text(data)?;
    let mut reader = Reader::from_str(&text);
    let mut stack: Vec<Element> = vec![Element::default()];
    let mut elements = 0usize;
    let element = |e: &BytesStart| -> Result<Element, String> {
        let mut el = Element {
            name: e.local_name().as_ref().to_owned(),
            ..Element::default()
        };
        for a in e.attributes() {
            let a = a.map_err(|e| e.to_string())?;
            let value = quick_xml::escape::unescape(&a.value)
                .map_err(|e| e.to_string())?
                .into_owned();
            el.attributes
                .push((a.key.local_name().as_ref().to_owned(), value));
        }
        Ok(el)
    };
    loop {
        match reader.read_event().map_err(|e| e.to_string())? {
            Event::Start(e) => {
                elements += 1;
                if stack.len() > 64 || elements > 200_000 {
                    return Err("the XML is nested too deep or too large".into());
                }
                stack.push(element(&e)?);
            }
            Event::Empty(e) => {
                elements += 1;
                if elements > 200_000 {
                    return Err("the XML is too large".into());
                }
                let el = element(&e)?;
                stack.last_mut().ok_or("unbalanced XML")?.children.push(el);
            }
            Event::End(_) => {
                let el = stack.pop().ok_or("unbalanced XML")?;
                stack.last_mut().ok_or("unbalanced XML")?.children.push(el);
            }
            Event::Text(t) => {
                let raw = t.into_inner().into_owned();
                let decoded = quick_xml::escape::unescape(&raw).map_err(|e| e.to_string())?;
                if let Some(top) = stack.last_mut() {
                    top.text.push_str(&decoded);
                }
            }
            Event::CData(t) => {
                if let Some(top) = stack.last_mut() {
                    top.text.push_str(&t.into_inner());
                }
            }
            Event::GeneralRef(r) => {
                let name = r.as_ref().to_owned();
                let c = match name.as_str() {
                    "amp" => Some('&'),
                    "lt" => Some('<'),
                    "gt" => Some('>'),
                    "quot" => Some('"'),
                    "apos" => Some('\''),
                    _ => r.resolve_char_ref().map_err(|e| e.to_string())?,
                };
                if let (Some(c), Some(top)) = (c, stack.last_mut()) {
                    top.text.push(c);
                }
            }
            Event::DocType(_) => return Err("DTD declarations are not accepted".into()),
            Event::Eof => break,
            _ => {}
        }
    }
    if stack.len() != 1 {
        return Err("the XML ends inside an element".into());
    }
    let mut root = stack.pop().unwrap_or_default();
    root.children
        .pop()
        .filter(|_| root.children.is_empty())
        .ok_or_else(|| "no single root element".to_owned())
}

/// `2020-09-18 22:31:05` (UTC by MS-GPPREF) → RFC 3339.
fn gpp_time(value: &str) -> String {
    match chrono::NaiveDateTime::parse_from_str(value.trim(), "%Y-%m-%d %H:%M:%S") {
        Ok(t) => t
            .and_utc()
            .to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        Err(_) => String::new(),
    }
}

/// A Preferences file: one row per item (an element with a `Properties` child).
fn preferences(data: &[u8], base: &SettingRow, out: &mut Vec<SettingRow>) -> Result<(), String> {
    let root = xml_tree(data)?;
    let area = format!("Preferences: {}", root.name);
    let mut items = Vec::new();
    collect_items(&root, &mut items);
    for item in items {
        out.push(preference_row(item, base, &area));
    }
    Ok(())
}

fn collect_items<'a>(element: &'a Element, out: &mut Vec<&'a Element>) {
    for c in &element.children {
        if c.child("Properties").is_some() {
            out.push(c);
        } else if !c.name.eq_ignore_ascii_case("Filters") {
            collect_items(c, out);
        }
    }
}

fn preference_row(item: &Element, base: &SettingRow, area: &str) -> SettingRow {
    let props = item.child("Properties").cloned().unwrap_or_default();
    let p = |name: &str| props.attr(name).unwrap_or("").to_owned();
    let mut row = base.clone();
    row.area = area.to_owned();
    row.item = format!("{}: {}", item.name, item.attr("name").unwrap_or(""));
    row.action = match props
        .attr("action")
        .unwrap_or("U")
        .to_ascii_uppercase()
        .as_str()
    {
        "C" => "Create",
        "R" => "Replace",
        "U" => "Update",
        "D" => "Delete",
        other => {
            row.problem = format!("unknown action {other}");
            ""
        }
    }
    .into();
    row.item_changed = item.attr("changed").map(gpp_time).unwrap_or_default();
    if let Some(filters) = item.child("Filters") {
        row.targeting = filters
            .children
            .iter()
            .map(|f| {
                let what = f
                    .attr("name")
                    .or_else(|| f.attr("value"))
                    .or_else(|| f.attr("sid"))
                    .unwrap_or("");
                let not = if f.attr("not") == Some("1") {
                    "NOT "
                } else {
                    ""
                };
                let bool_op = f.attr("bool").unwrap_or("AND");
                format!("{bool_op} {not}{} {what}", f.name)
                    .trim()
                    .to_owned()
            })
            .collect::<Vec<_>>()
            .join("; ");
    }
    let lname = item.name.to_ascii_lowercase();
    match lname.as_str() {
        "immediatetask" | "immediatetaskv2" | "task" | "taskv2" => {
            row.tags.push(if lname.starts_with("immediate") {
                "ImmediateTask".into()
            } else {
                "ScheduledTask".into()
            });
            row.target = p("name");
            if let Some(task) = props.child("Task") {
                let exec = task.child("Actions").and_then(|a| a.child("Exec"));
                row.command = exec
                    .and_then(|e| e.find_text("Command"))
                    .unwrap_or_default();
                row.arguments = exec
                    .and_then(|e| e.find_text("Arguments"))
                    .unwrap_or_default();
                if let Some(dir) = exec.and_then(|e| e.find_text("WorkingDirectory")) {
                    row.details = format!("WorkingDirectory={dir}");
                }
                row.run_as = task
                    .find_text("UserId")
                    .or_else(|| task.find_text("GroupId"))
                    .unwrap_or_default();
                if let Some(level) = task.find_text("RunLevel") {
                    row.run_as = format!("{} ({level})", row.run_as).trim().to_owned();
                }
                if exec.is_none() && task.child("Actions").is_some() {
                    row.details = "the task has actions other than Exec".into();
                }
            } else {
                row.command = p("appName");
                row.arguments = p("args");
            }
            if row.run_as.is_empty() {
                row.run_as = p("runAs");
            }
        }
        "group" => {
            row.target = format!("{} {}", p("groupName"), p("groupSid"))
                .trim()
                .to_owned();
            let members: Vec<String> = props
                .child("Members")
                .map(|m| {
                    m.children
                        .iter()
                        .map(|c| {
                            format!(
                                "{} {} {}",
                                c.attr("action").unwrap_or(""),
                                c.attr("name").unwrap_or(""),
                                c.attr("sid").unwrap_or("")
                            )
                            .trim()
                            .to_owned()
                        })
                        .collect()
                })
                .unwrap_or_default();
            row.value = members.join(" | ");
            let mut flags = Vec::new();
            for f in ["deleteAllUsers", "deleteAllGroups", "removeAccounts"] {
                if p(f) == "1" {
                    flags.push(f);
                }
            }
            if !p("newName").is_empty() {
                row.details = format!("newName={}", p("newName"));
            }
            if !flags.is_empty() {
                row.details = format!("{} {}", row.details, flags.join(" "))
                    .trim()
                    .to_owned();
            }
            let group = format!("{} {}", p("groupName"), p("groupSid")).to_ascii_lowercase();
            if group.contains("s-1-5-32-544") || group.trim_start().starts_with("administrators") {
                row.tags.push("LocalAdminChange".into());
            }
            row.tags.push("LocalGroup".into());
        }
        "user" => {
            row.target = p("userName");
            row.value = [
                ("newName", p("newName")),
                ("fullName", p("fullName")),
                ("acctDisabled", p("acctDisabled")),
                ("neverExpires", p("neverExpires")),
            ]
            .iter()
            .filter(|(_, v)| !v.is_empty())
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join(" ");
            row.tags.push("LocalAccount".into());
        }
        "ntservice" => {
            row.target = p("serviceName");
            row.value = format!(
                "startupType={} serviceAction={}",
                p("startupType"),
                p("serviceAction")
            );
            row.run_as = p("accountName");
            if !p("program").is_empty() {
                row.command = p("program");
                row.arguments = p("args");
            }
            row.tags.push("Service".into());
        }
        "file" => {
            row.target = p("targetPath");
            row.value = p("fromPath");
            row.tags.push("FileCopy".into());
        }
        "folder" => row.target = p("path"),
        "registry" => {
            row.target = format!("{}\\{}", p("hive"), p("key"));
            row.value = p("value");
            row.details = format!("name={} type={}", p("name"), p("type"));
            row.item = format!("{}: {}", item.name, p("name"));
            tag_registry(
                &mut row,
                &format!("{}\\{}", p("hive"), p("key")),
                &p("name"),
            );
        }
        "shortcut" => {
            row.target = p("shortcutPath");
            row.command = p("targetPath");
            row.arguments = p("arguments");
            row.tags.push("Shortcut".into());
        }
        "drive" => {
            row.target = format!("{}:", p("letter"));
            row.value = p("path");
            row.run_as = p("userName");
            row.tags.push("DriveMap".into());
        }
        "datasource" => {
            row.target = p("dsn");
            row.value = p("driver");
            row.run_as = p("username");
        }
        "envvar" => {
            row.target = p("name");
            row.value = p("value");
        }
        "ini" => {
            row.target = format!("{} [{}] {}", p("path"), p("section"), p("property"));
            row.value = p("value");
        }
        "share" | "netshare" => {
            row.target = p("name");
            row.value = p("path");
        }
        "sharedprinter" | "portprinter" | "localprinter" => {
            row.target = p("path");
            row.run_as = p("username");
        }
        _ => {
            row.target = p("name");
        }
    }
    if item.has_cpassword() {
        row.tags.push("cpassword".into());
        let note = "cpassword present (not decrypted; MS14-025)";
        row.details = if row.details.is_empty() {
            note.into()
        } else {
            format!("{}; {note}", row.details)
        };
    }
    if item.attr("disabled") == Some("1") {
        row.details = format!("{} item disabled", row.details).trim().to_owned();
    }
    for (attr, label) in [
        ("userContext", "userContext"),
        ("removePolicy", "removePolicy"),
        ("bypassErrors", "bypassErrors"),
    ] {
        if item.attr(attr) == Some("1") {
            row.details = format!("{} {label}=1", row.details).trim().to_owned();
        }
    }
    row
}

#[cfg(test)]
mod tests {
    use super::*;

    fn utf16(s: &str) -> Vec<u8> {
        s.encode_utf16().flat_map(u16::to_le_bytes).collect()
    }

    /// One Registry.pol entry.
    pub(crate) fn preg_entry(key: &str, value: &str, kind: u32, data: &[u8]) -> Vec<u8> {
        let mut out = utf16("[");
        out.extend(utf16(key));
        out.extend([0, 0]);
        out.extend(utf16(";"));
        out.extend(utf16(value));
        out.extend([0, 0]);
        out.extend(utf16(";"));
        out.extend(kind.to_le_bytes());
        out.extend(utf16(";"));
        out.extend((data.len() as u32).to_le_bytes());
        out.extend(utf16(";"));
        out.extend(data);
        out.extend(utf16("]"));
        out
    }

    pub(crate) fn preg(entries: &[Vec<u8>]) -> Vec<u8> {
        let mut out = b"PReg".to_vec();
        out.extend(1u32.to_le_bytes());
        for e in entries {
            out.extend(e);
        }
        out
    }

    fn base(half: &str) -> SettingRow {
        SettingRow {
            half: half.into(),
            ..SettingRow::default()
        }
    }

    #[test]
    fn registry_pol_values_and_special_actions() {
        let mut sz = utf16("C:\\evil.exe");
        sz.extend([0, 0]);
        let data = preg(&[
            preg_entry(
                r"Software\Microsoft\Windows\CurrentVersion\Run",
                "Updater",
                1,
                &sz,
            ),
            preg_entry(
                r"Software\Policies\Microsoft\Windows Defender",
                "DisableAntiSpyware",
                4,
                &1u32.to_le_bytes(),
            ),
            preg_entry(
                r"Software\Policies\Microsoft\Windows\System",
                "UserPolicyMode",
                4,
                &2u32.to_le_bytes(),
            ),
            preg_entry(r"Software\X", "**del.Old", 1, &[0, 0]),
            preg_entry(r"Software\X", "**delvals.", 1, &[0, 0]),
            preg_entry(r"Software\X", "**soft.Maybe", 11, &7u64.to_le_bytes()),
        ]);
        let mut rows = Vec::new();
        registry_pol(&data, &base("Computer"), &mut rows).unwrap();
        assert_eq!(rows.len(), 6);
        assert_eq!(
            rows[0].target,
            r"HKLM\Software\Microsoft\Windows\CurrentVersion\Run"
        );
        assert_eq!(rows[0].item, "Updater");
        assert_eq!(rows[0].value, "C:\\evil.exe");
        assert_eq!(rows[0].tags, ["Autostart"]);
        assert_eq!(rows[1].value, "1");
        assert_eq!(rows[1].tags, ["DefenderPolicy"]);
        assert_eq!(rows[2].tags, ["Loopback"]);
        assert_eq!(
            (rows[3].action.as_str(), rows[3].item.as_str()),
            ("Delete value", "Old")
        );
        assert_eq!(rows[4].action, "Delete all values");
        assert_eq!(
            (
                rows[5].action.as_str(),
                rows[5].item.as_str(),
                rows[5].value.as_str()
            ),
            ("Set if missing", "Maybe", "7")
        );
        let mut user = Vec::new();
        registry_pol(&data, &base("User"), &mut user).unwrap();
        assert!(user[0].target.starts_with("HKCU\\"));
        assert!(registry_pol(b"PRe", &base(""), &mut Vec::new()).is_err());
        let mut cut = data.clone();
        cut.truncate(data.len() - 3);
        assert!(registry_pol(&cut, &base(""), &mut Vec::new()).is_err());
    }

    #[test]
    fn scripts_and_security_templates() {
        let mut ini = vec![0xff, 0xfe];
        ini.extend(utf16("\r\n[Startup]\r\n0CmdLine=\\\\corp\\netlogon\\run.bat\r\n0Parameters=/q\r\n[Logon]\r\n0CmdLine=logon.ps1\r\n0Parameters=\r\n"));
        let mut rows = Vec::new();
        scripts(&ini, &base("Computer"), false, &mut rows).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].area, "Scripts (Startup)");
        assert_eq!(rows[0].command, "\\\\corp\\netlogon\\run.bat");
        assert_eq!(rows[0].arguments, "/q");
        assert_eq!(rows[1].item, "Logon");
        let mut inf = vec![0xff, 0xfe];
        inf.extend(utf16("[Unicode]\r\nUnicode=yes\r\n[Group Membership]\r\n*S-1-5-32-544__Memberof =\r\n*S-1-5-32-544__Members = *S-1-5-21-1-2-3-1105,bob\r\n[Privilege Rights]\r\nSeDebugPrivilege = *S-1-5-32-544,*S-1-5-21-1-2-3-1105\r\n[Service General Setting]\r\n\"Spooler\",4,\"D:AR(A;;CCLCSWRPWPDTLOCRRC;;;SY)\"\r\n[Registry Values]\r\nMACHINE\\Software\\Microsoft\\Windows\\CurrentVersion\\Run\\x=1,\"c:\\x.exe\"\r\n"));
        let mut rows = Vec::new();
        security_template(&inf, &base("Computer"), &mut rows).unwrap();
        let members = rows.iter().find(|r| r.action == "Members are").unwrap();
        assert_eq!(members.target, "S-1-5-32-544");
        assert_eq!(members.value, "*S-1-5-21-1-2-3-1105,bob");
        assert!(members.tags.contains(&"LocalAdminChange".to_owned()));
        let right = rows.iter().find(|r| r.item == "SeDebugPrivilege").unwrap();
        assert_eq!(right.tags, ["UserRight"]);
        let service = rows.iter().find(|r| r.item == "Spooler").unwrap();
        assert_eq!(service.value, "4");
        assert!(service.details.starts_with("D:AR"));
        let reg = rows
            .iter()
            .find(|r| r.area.contains("Registry Values"))
            .unwrap();
        assert_eq!(reg.tags, ["Autostart"]);
        assert!(!rows.iter().any(|r| r.area.contains("Unicode")));
    }

    #[test]
    fn preferences_items_tasks_groups_and_cpassword() {
        let xml = r#"<?xml version="1.0" encoding="utf-8"?>
<ScheduledTasks clsid="{CC63F200-7309-4ba0-B154-A71CD118DBCC}">
  <ImmediateTaskV2 clsid="{9756B581-76EC-4169-9AFC-0CA8D43ADB5F}" name="Updater" image="0" changed="2020-09-18 22:31:05" uid="{1}" userContext="0" removePolicy="0">
    <Properties action="C" name="Updater" runAs="NT AUTHORITY\System" logonType="S4U">
      <Task version="1.3">
        <Principals><Principal id="Author"><UserId>NT AUTHORITY\System</UserId><RunLevel>HighestAvailable</RunLevel></Principal></Principals>
        <Actions Context="Author"><Exec><Command>cmd.exe</Command><Arguments>/c copy \\corp\share\a.exe %TEMP% &amp; %TEMP%\a.exe</Arguments></Exec></Actions>
      </Task>
    </Properties>
    <Filters><FilterComputer bool="AND" not="0" type="NETBIOS" name="PC1"/></Filters>
  </ImmediateTaskV2>
  <Task clsid="{2DEECB1C-261F-4e13-9B21-16FB83BC03BD}" name="Old" changed="bad">
    <Properties action="U" name="Old" appName="c:\old.exe" args="-x" runAs="CORP\svc" cpassword="AAAA"/>
  </Task>
</ScheduledTasks>"#;
        let mut rows = Vec::new();
        preferences(xml.as_bytes(), &base("Computer"), &mut rows).unwrap();
        assert_eq!(rows.len(), 2);
        let t = &rows[0];
        assert_eq!(t.area, "Preferences: ScheduledTasks");
        assert_eq!(t.item, "ImmediateTaskV2: Updater");
        assert_eq!(t.action, "Create");
        assert_eq!(t.command, "cmd.exe");
        assert_eq!(
            t.arguments,
            r"/c copy \\corp\share\a.exe %TEMP% & %TEMP%\a.exe"
        );
        assert_eq!(t.run_as, r"NT AUTHORITY\System (HighestAvailable)");
        assert_eq!(t.item_changed, "2020-09-18T22:31:05Z");
        assert_eq!(t.targeting, "AND FilterComputer PC1");
        assert_eq!(t.tags, ["ImmediateTask"]);
        let old = &rows[1];
        assert_eq!(
            (
                old.command.as_str(),
                old.arguments.as_str(),
                old.run_as.as_str()
            ),
            ("c:\\old.exe", "-x", "CORP\\svc")
        );
        assert!(old.tags.contains(&"cpassword".to_owned()));
        assert!(old.details.contains("not decrypted"));
        assert!(!old.details.contains("AAAA"));
        assert_eq!(old.item_changed, "");

        let groups = r#"<Groups clsid="{3125E937-EB16-4b4c-9934-544FC6D24D26}">
  <Group clsid="{6D4A79E4-529C-4481-ABD0-F5BD7EA93BA7}" name="Administrators (built-in)" changed="2021-01-02 03:04:05">
    <Properties action="U" groupSid="S-1-5-32-544" groupName="Administrators (built-in)" deleteAllUsers="1">
      <Members><Member name="CORP\bob" action="ADD" sid="S-1-5-21-1-2-3-1105"/><Member name="CORP\eve" action="REMOVE" sid=""/></Members>
    </Properties>
  </Group>
  <User clsid="{DF5F1855-51E5-4d24-8B1A-D9BDE98BA1D1}" name="helpdesk"><Properties action="C" userName="helpdesk" cpassword="QUJD" neverExpires="1"/></User>
</Groups>"#;
        let mut rows = Vec::new();
        preferences(groups.as_bytes(), &base("Computer"), &mut rows).unwrap();
        assert_eq!(
            rows[0].value,
            r"ADD CORP\bob S-1-5-21-1-2-3-1105 | REMOVE CORP\eve"
        );
        assert!(rows[0].tags.contains(&"LocalAdminChange".to_owned()));
        assert!(rows[0].details.contains("deleteAllUsers"));
        assert_eq!(rows[1].tags, ["LocalAccount", "cpassword"]);
        assert!(!format!("{:?}", rows[1]).contains("QUJD"));

        let others = r#"<root>
  <NTServices><NTService name="Spooler"><Properties serviceName="Spooler" startupType="DISABLED" serviceAction="STOP" accountName=""/></NTService></NTServices>
  <Files><File name="a.exe"><Properties action="C" fromPath="\\corp\s\a.exe" targetPath="C:\Windows\Temp\a.exe"/></File></Files>
  <RegistrySettings><Collection name="c"><Registry name="Run"><Properties action="U" hive="HKEY_LOCAL_MACHINE" key="SOFTWARE\Microsoft\Windows\CurrentVersion\Run" name="x" type="REG_SZ" value="C:\x.exe"/></Registry></Collection></RegistrySettings>
  <Shortcuts><Shortcut name="s"><Properties shortcutPath="%StartupDir%\s" targetPath="C:\x.exe" arguments="-a"/></Shortcut></Shortcuts>
  <Drives><Drive name="H:"><Properties action="U" letter="H" path="\\srv\home" userName="corp\u" cpassword=""/></Drive></Drives>
  <DataSources><DataSource name="d"><Properties dsn="d" driver="SQL Server" username="sa" cpassword="Zm9v"/></DataSource></DataSources>
</root>"#;
        let mut rows = Vec::new();
        preferences(others.as_bytes(), &base("Computer"), &mut rows).unwrap();
        let tags: Vec<_> = rows.iter().map(|r| r.tags.join(",")).collect();
        assert_eq!(
            tags,
            [
                "Service",
                "FileCopy",
                "Autostart",
                "Shortcut",
                "DriveMap",
                "cpassword"
            ]
        );
        assert_eq!(rows[1].target, r"C:\Windows\Temp\a.exe");
        assert_eq!(
            rows[2].target,
            r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\CurrentVersion\Run"
        );
        assert_eq!(rows[3].command, r"C:\x.exe");
        assert_eq!(rows[4].value, r"\\srv\home");
        assert!(preferences(b"<a><b></a>", &base(""), &mut Vec::new()).is_err());
        assert!(preferences(b"<!DOCTYPE x><a/>", &base(""), &mut Vec::new()).is_err());
    }

    #[test]
    fn folders_files_and_versions() {
        let root = tempfile::tempdir().unwrap();
        let gpo = root
            .path()
            .join("Windows/SYSVOL/domain/Policies/{11111111-1111-1111-1111-111111111111}");
        std::fs::create_dir_all(gpo.join("Machine/Scripts/Startup")).unwrap();
        std::fs::create_dir_all(gpo.join("User")).unwrap();
        std::fs::write(
            gpo.join("GPT.INI"),
            "[General]\r\nVersion=65539\r\ndisplayName=New GPO\r\n",
        )
        .unwrap();
        std::fs::write(gpo.join("Machine/Scripts/Startup/run.bat"), "@echo off\r\n").unwrap();
        std::fs::write(gpo.join("Machine/Registry.pol"), preg(&[])).unwrap();
        let cache = root.path().join("Windows/System32/GroupPolicy/DataStore/0/sysvol/corp.local/Policies/{22222222-2222-2222-2222-222222222222}");
        std::fs::create_dir_all(&cache).unwrap();
        let dfsr = root.path().join("Windows/SYSVOL_DFSR/domain/DfsrPrivate/PreExisting/Policies/{33333333-3333-3333-3333-333333333333}");
        std::fs::create_dir_all(&dfsr).unwrap();
        let found = find_gpo_folders(root.path());
        let keys: Vec<&str> = found.iter().map(|(_, k)| k.as_str()).collect();
        assert_eq!(
            keys,
            [
                "11111111-1111-1111-1111-111111111111",
                "33333333-3333-3333-3333-333333333333"
            ]
        );
        assert_eq!(sysvol_source(&found[1].0), "SYSVOL (DfsrPrivate copy)");
        assert_eq!(find_gpo_folders(&gpo).len(), 1);
        let folder = read_folder(&gpo, "11111111-1111-1111-1111-111111111111", "SYSVOL", "");
        assert_eq!(folder.version, Some(65539));
        assert_eq!(folder.display_name.as_deref(), Some("New GPO"));
        let paths: Vec<&str> = folder.files.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(
            paths,
            [
                "GPT.INI",
                "Machine\\Registry.pol",
                "Machine\\Scripts\\Startup\\run.bat"
            ]
        );
        assert_eq!(folder.files[2].tags, ["ExecutableOrScript"]);
        assert_eq!(folder.files[0].sha256.len(), 64);
        assert!(folder.files[0].modified.is_some());
        let version = folder
            .settings
            .iter()
            .find(|s| s.area == "GPT.INI")
            .unwrap();
        assert_eq!(version.value, "65539 (user 1, computer 3)");
    }

    #[test]
    fn encodings() {
        let mut bom16 = vec![0xff, 0xfe];
        bom16.extend(utf16("a=b"));
        assert_eq!(text(&bom16).unwrap(), "a=b");
        assert_eq!(text(&utf16("[General]")).unwrap(), "[General]");
        assert_eq!(text(b"\xef\xbb\xbfx").unwrap(), "x");
        assert_eq!(text(b"caf\xe9").unwrap(), "caf\u{e9}");
        assert_eq!(gpp_time("2020-09-18 22:31:05"), "2020-09-18T22:31:05Z");
        assert_eq!(gpp_time("x"), "");
    }
}
