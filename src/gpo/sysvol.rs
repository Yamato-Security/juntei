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
//! found and SHA-256. The policy files are read by `parse-file group-policy`'s parser
//! ([`crate::group_policy`]), whose rows become the Settings table; here they are only tagged
//! and compared with AD: the GPT.INI version, and the client-side extensions the content needs.
//!
//! Tags name what a setting is (an immediate task, a script, a local administrators change, a
//! cpassword, a user right); they say nothing about intent.

use super::model::{guid_key, is_guid, sysvol_path_domain};
use crate::group_policy::{FILE_HEADER, Report, is_policy_file, read_file};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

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

/// What one GPO folder holds.
#[derive(Clone, Debug, Default)]
pub struct Folder {
    pub path: PathBuf,
    pub gpo_key: String,
    /// This copy could not be matched to the location named by Netlogon.
    pub outside_registered_sysvol: bool,
    /// The domain the folder's path names (lower case), empty when it doesn't: see
    /// [`sysvol_path_domain`].
    pub domain: String,
    pub source: String,
    pub computer: String,
    pub version: Option<u32>,
    pub display_name: Option<String>,
    pub files: Vec<FileRow>,
    /// The rows of `parse-file group-policy` for the folder's policy files, each with the tags
    /// of [`tags`].
    pub settings: Vec<(Value, Vec<String>)>,
    pub problems: Vec<String>,
    /// The client-side extensions the folder's content needs: (half, extension GUID).
    pub implied: BTreeSet<(String, String)>,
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

fn time(t: std::time::SystemTime) -> String {
    let d: chrono::DateTime<chrono::Utc> = t.into();
    d.to_rfc3339_opts(chrono::SecondsFormat::AutoSi, true)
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

/// Read a GPO folder: list its files, and read its policy files with `parse-file
/// group-policy`'s parser.
pub fn read_folder(
    dir: &Path,
    gpo_key: &str,
    source: &str,
    computer: &str,
    times: &crate::image_metadata::SourceTimes,
) -> Folder {
    let mut folder = Folder {
        path: dir.to_path_buf(),
        gpo_key: gpo_key.to_owned(),
        domain: sysvol_path_domain(&dir.to_string_lossy()),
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
        let [created, modified, accessed] = meta
            .as_ref()
            .map_err(|e| e.to_string())
            .and_then(|m| times.for_file(&path, m))
            .unwrap_or_else(|error| {
                folder.problems.push(format!("{relative}: {error}"));
                [None; 3]
            });
        let mut row = FileRow {
            folder: dir.display().to_string(),
            path: relative.clone(),
            size,
            created: created.map(time),
            modified: modified.map(time),
            accessed: accessed.map(time),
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
        if extension == "aas" {
            row.tags.push("SoftwareInstallation".into());
        }
        if (extension == "aas" || lower.ends_with("\\audit.csv"))
            && !half.is_empty()
            && let Some(cse) = implied_extension(&lower)
        {
            folder.implied.insert((half.to_owned(), cse.to_owned()));
        }
        if is_policy_file(&path) {
            let _ = crate::image_files::materialize(&path);
            let mut report = Report::collect(FILE_HEADER);
            let result = read_file(&path, &mut report);
            let rows = report.into_rows();
            let has_settings = rows.iter().any(is_setting);
            if has_settings
                && !half.is_empty()
                && let Some(cse) = implied_extension(&lower)
            {
                folder.implied.insert((half.to_owned(), cse.to_owned()));
            }
            for r in rows.iter().filter(|r| r["RecordType"] == "PolicyMetadata") {
                if let Some(v) = r["Version"].as_u64() {
                    folder.version = u32::try_from(v).ok();
                }
                if r["Name"]
                    .as_str()
                    .is_some_and(|n| n.eq_ignore_ascii_case("displayName"))
                {
                    folder.display_name = r["ValueData"].as_str().map(str::to_owned);
                }
            }
            if let Err(e) = result {
                row.problem = e.to_string();
                folder.problems.push(format!("{}: {e}", path.display()));
            }
            folder.settings.extend(rows.into_iter().map(|r| {
                let t = tags(&r);
                (r, t)
            }));
        }
        folder.files.push(row);
    }
    folder
}

/// The half a policy row is about: `Machine` or `User` scope.
/// Whether a row of `parse-file group-policy` is a setting: not a file's version or comment,
/// nor the `[Unicode]` and `[Version]` header every security template has, even an empty one.
pub fn is_setting(row: &Value) -> bool {
    match row["RecordType"].as_str() {
        Some("PolicyMetadata" | "PolicyComment") => false,
        Some("SecurityTemplate") => !row["Section"].as_str().is_some_and(|s| {
            s.eq_ignore_ascii_case("Unicode") || s.eq_ignore_ascii_case("Version")
        }),
        _ => true,
    }
}

pub fn half_of(row: &Value) -> &'static str {
    match row["Scope"].as_str() {
        Some("Machine") => "Computer",
        Some("User") => "User",
        _ => "",
    }
}

/// Tags for registry settings that change what runs or what defends.
fn tag_registry(tags: &mut Vec<String>, key: &str, value: &str) {
    let k = key.to_ascii_lowercase().replace('/', "\\");
    let v = value.to_ascii_lowercase();
    let k = k
        .trim_start_matches("machine\\")
        .trim_start_matches("hkey_local_machine\\")
        .trim_start_matches("hkey_current_user\\");
    if k.ends_with("\\currentversion\\run")
        || k.ends_with("\\currentversion\\runonce")
        || k.ends_with("\\currentversion\\runservices")
        || (k.ends_with("\\currentversion\\winlogon") && matches!(v.as_str(), "shell" | "userinit"))
        || (k.contains("\\image file execution options\\") && v == "debugger")
    {
        tags.push("Autostart".into());
    }
    if k.contains("policies\\microsoft\\windows defender") {
        tags.push("DefenderPolicy".into());
    }
    if k.ends_with("software\\policies\\microsoft\\windows\\system") && v == "userpolicymode" {
        tags.push("Loopback".into());
    }
    if k.contains("windowsfirewall") || k.contains("\\firewallpolicy") {
        tags.push("FirewallPolicy".into());
    }
    if k.ends_with("\\lsa") || k.contains("\\wdigest") {
        tags.push("CredentialSetting".into());
    }
    if k.contains("\\terminal services") || k.ends_with("\\terminal server") {
        tags.push("RemoteDesktop".into());
    }
}

/// An attribute anywhere in a preference item's `Raw` tree.
fn attribute<'a>(node: &'a Value, name: &str) -> Option<&'a str> {
    if let Some(attrs) = node["Attributes"].as_object()
        && let Some((_, v)) = attrs.iter().find(|(k, _)| k.eq_ignore_ascii_case(name))
    {
        return v.as_str();
    }
    node["Children"]
        .as_array()?
        .iter()
        .find_map(|c| attribute(c, name))
}

/// What a `parse-file group-policy` row is, as tags.
pub fn tags(row: &Value) -> Vec<String> {
    let mut tags = Vec::new();
    let text = |k: &str| row[k].as_str().unwrap_or("");
    match text("RecordType") {
        "Preference" => {
            let raw = &row["Raw"];
            match text("Section").to_ascii_lowercase().as_str() {
                "immediatetask" | "immediatetaskv2" => tags.push("ImmediateTask".into()),
                "task" | "taskv2" => tags.push("ScheduledTask".into()),
                "group" => {
                    let group = format!(
                        "{} {}",
                        attribute(raw, "groupSid").unwrap_or(""),
                        attribute(raw, "groupName").unwrap_or("")
                    )
                    .to_ascii_lowercase();
                    if group.contains("s-1-5-32-544")
                        || group.trim_start().starts_with("administrators")
                    {
                        tags.push("LocalAdminChange".into());
                    }
                    tags.push("LocalGroup".into());
                }
                "user" => tags.push("LocalAccount".into()),
                "ntservice" => tags.push("Service".into()),
                "file" => tags.push("FileCopy".into()),
                "shortcut" => tags.push("Shortcut".into()),
                "drive" => tags.push("DriveMap".into()),
                "registry" => tag_registry(&mut tags, text("KeyPath"), text("ValueName")),
                _ => {}
            }
            if attribute(raw, "cpassword") == Some("[redacted]") {
                tags.push("cpassword".into());
            }
        }
        "Script" => tags.push("Script".into()),
        "RegistryPolicy" => tag_registry(&mut tags, text("KeyPath"), text("ValueName")),
        "SecurityTemplate" => match text("Section").to_ascii_lowercase().as_str() {
            "group membership" => {
                let name = text("Name").trim_start_matches('*').to_ascii_lowercase();
                if name.starts_with("s-1-5-32-544") || name.starts_with("administrators") {
                    tags.push("LocalAdminChange".into());
                }
                tags.push("GroupMembership".into());
            }
            "privilege rights" => tags.push("UserRight".into()),
            "registry values" => tag_registry(&mut tags, text("KeyPath"), text("ValueName")),
            "service general setting" => tags.push("Service".into()),
            _ => {}
        },
        _ => {}
    }
    tags
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn gpo_times_come_from_the_image_even_for_on_demand_files() {
        use crate::image_metadata::{Snapshot, SourceTimes};
        let dir = tempfile::tempdir().unwrap();
        let gpo = dir.path().join("policy");
        fs::create_dir(&gpo).unwrap();
        let script = gpo.join("startup.cmd");
        fs::write(&script, "echo hello").unwrap();
        let mut snapshot = Snapshot::default();
        let epoch = 116_444_736_000_000_000;
        snapshot
            .insert(&script, [epoch, epoch + 10_000_000, 0])
            .unwrap();
        let metadata = dir.path().join("snapshot.json");
        fs::write(&metadata, serde_json::to_vec(&snapshot).unwrap()).unwrap();
        let times = SourceTimes::load(Some(&metadata)).unwrap();
        let folder = read_folder(&gpo, "gpo", "SYSVOL", "", &times);
        let row = &folder.files[0];
        assert_eq!(row.created.as_deref(), Some("1970-01-01T00:00:00Z"));
        assert_eq!(row.modified.as_deref(), Some("1970-01-01T00:00:01Z"));
        assert_eq!(row.accessed, None);
        fs::write(gpo.join("unrecorded.cmd"), "echo missing").unwrap();
        let folder = read_folder(&gpo, "gpo", "SYSVOL", "", &times);
        assert!(folder.problems.iter().any(|p| p.contains("unrecorded.cmd")));
        assert_eq!(folder.files[1].created, None);
    }

    fn utf16(s: &str) -> Vec<u8> {
        let mut out = vec![0xff, 0xfe];
        out.extend(s.encode_utf16().flat_map(u16::to_le_bytes));
        out
    }

    #[test]
    fn rows_of_the_policy_file_parser_are_tagged() {
        let task = json!({"RecordType":"Preference","Section":"ImmediateTaskV2","Raw":{"Tag":"ImmediateTaskV2","Children":[{"Tag":"Properties","Attributes":{"runAs":"S"}}]}});
        assert_eq!(tags(&task), ["ImmediateTask"]);
        let group = json!({"RecordType":"Preference","Section":"Group","Raw":{"Children":[{"Tag":"Properties","Attributes":{"groupSid":"S-1-5-32-544","groupName":"Administrators (built-in)"}}]}});
        assert_eq!(tags(&group), ["LocalAdminChange", "LocalGroup"]);
        let user = json!({"RecordType":"Preference","Section":"User","Raw":{"Children":[{"Tag":"Properties","Attributes":{"cpassword":"[redacted]"}}]}});
        assert_eq!(tags(&user), ["LocalAccount", "cpassword"]);
        let drive = json!({"RecordType":"Preference","Section":"Drive","Raw":{"Children":[{"Tag":"Properties","Attributes":{"cpassword":""}}]}});
        assert_eq!(tags(&drive), ["DriveMap"]);
        let run = json!({"RecordType":"RegistryPolicy","KeyPath":"Software\\Microsoft\\Windows\\CurrentVersion\\Run","ValueName":"x"});
        assert_eq!(tags(&run), ["Autostart"]);
        let loopback = json!({"RecordType":"RegistryPolicy","KeyPath":"Software\\Policies\\Microsoft\\Windows\\System","ValueName":"UserPolicyMode"});
        assert_eq!(tags(&loopback), ["Loopback"]);
        let members = json!({"RecordType":"SecurityTemplate","Section":"Group Membership","Name":"*S-1-5-32-544__Members"});
        assert_eq!(tags(&members), ["LocalAdminChange", "GroupMembership"]);
        let right = json!({"RecordType":"SecurityTemplate","Section":"Privilege Rights","Name":"SeDebugPrivilege"});
        assert_eq!(tags(&right), ["UserRight"]);
        assert_eq!(tags(&json!({"RecordType":"Script"})), ["Script"]);
        assert!(tags(&json!({"RecordType":"PolicyMetadata"})).is_empty());
    }

    #[test]
    fn folders_files_versions_and_needed_extensions() {
        let root = tempfile::tempdir().unwrap();
        let gpo = root
            .path()
            .join("Windows/SYSVOL/domain/Policies/{11111111-1111-1111-1111-111111111111}");
        std::fs::create_dir_all(gpo.join("Machine/Scripts/Startup")).unwrap();
        std::fs::create_dir_all(gpo.join("Machine/Preferences/Groups")).unwrap();
        std::fs::create_dir_all(gpo.join("User")).unwrap();
        std::fs::write(
            gpo.join("GPT.INI"),
            "[General]\r\nVersion=65539\r\ndisplayName=New GPO\r\n",
        )
        .unwrap();
        std::fs::write(gpo.join("Machine/Scripts/Startup/run.bat"), "@echo off\r\n").unwrap();
        std::fs::write(
            gpo.join("Machine/Scripts/scripts.ini"),
            utf16("[Startup]\r\n0CmdLine=run.bat\r\n0Parameters=/q\r\n"),
        )
        .unwrap();
        std::fs::write(
            gpo.join("Machine/Preferences/Groups/Groups.xml"),
            r#"<Groups clsid="{3125E937-EB16-4b4c-9934-544FC6D24D26}"><Group clsid="{6D4A79E4-529C-4481-ABD0-F5BD7EA93BA7}" name="Administrators (built-in)" uid="{1}"><Properties action="U" groupSid="S-1-5-32-544" groupName="Administrators (built-in)"><Members><Member name="CORP\bob" action="ADD" sid=""/></Members></Properties></Group></Groups>"#,
        )
        .unwrap();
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
        let folder = read_folder(
            &gpo,
            "11111111-1111-1111-1111-111111111111",
            "SYSVOL",
            "",
            &crate::image_metadata::SourceTimes::load(None).unwrap(),
        );
        assert!(folder.problems.is_empty(), "{:?}", folder.problems);
        assert_eq!(folder.version, Some(65539));
        assert_eq!(folder.display_name.as_deref(), Some("New GPO"));
        let paths: Vec<&str> = folder.files.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(
            paths,
            [
                "GPT.INI",
                "Machine\\Preferences\\Groups\\Groups.xml",
                "Machine\\Scripts\\Startup\\run.bat",
                "Machine\\Scripts\\scripts.ini"
            ]
        );
        assert_eq!(folder.files[2].tags, ["ExecutableOrScript"]);
        assert_eq!(folder.files[0].sha256.len(), 64);
        let script = folder
            .settings
            .iter()
            .find(|(r, _)| r["RecordType"] == "Script")
            .unwrap();
        assert_eq!(script.0["Command"], "run.bat");
        assert_eq!(script.1, ["Script"]);
        assert_eq!(half_of(&script.0), "Computer");
        let group = folder
            .settings
            .iter()
            .find(|(r, _)| r["RecordType"] == "Preference")
            .unwrap();
        assert_eq!(group.1, ["LocalAdminChange", "LocalGroup"]);
        let implied: Vec<&str> = folder.implied.iter().map(|(_, g)| g.as_str()).collect();
        assert_eq!(
            implied,
            [
                "17D89FEC-5C44-4972-B12D-241CAEF74509",
                "42B5FAAE-6536-11D2-AE5A-0000F87571E3"
            ]
        );
    }

    /// The Default Domain Controllers Policy as a domain controller stores it: an upper-case
    /// `MACHINE` folder and a UTF-16 security template.
    #[test]
    fn default_gpo_layout_with_upper_case_machine() {
        let root = tempfile::tempdir().unwrap();
        let gpo = root.path().join(
            "Windows/SYSVOL/sysvol/Corp.local/Policies/{6AC1786C-016F-11D2-945F-00C04fB984F9}",
        );
        let secedit = gpo.join("MACHINE/Microsoft/Windows NT/SecEdit");
        std::fs::create_dir_all(&secedit).unwrap();
        std::fs::create_dir_all(gpo.join("USER")).unwrap();
        std::fs::write(gpo.join("GPT.INI"), "[General]\r\nVersion=1\r\n").unwrap();
        std::fs::write(
            secedit.join("GptTmpl.inf"),
            utf16("[Unicode]\r\nUnicode=yes\r\n[Version]\r\nsignature=\"$CHICAGO$\"\r\nRevision=1\r\n[Privilege Rights]\r\nSeEnableDelegationPrivilege = *S-1-5-32-544\r\n"),
        )
        .unwrap();
        let found = find_gpo_folders(root.path());
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].1, "6AC1786C-016F-11D2-945F-00C04FB984F9");
        let folder = read_folder(
            &found[0].0,
            &found[0].1,
            "SYSVOL",
            "",
            &crate::image_metadata::SourceTimes::load(None).unwrap(),
        );
        assert!(folder.problems.is_empty(), "{:?}", folder.problems);
        assert_eq!(folder.domain, "corp.local");
        assert_eq!(folder.version, Some(1));
        assert_eq!(
            folder.implied.iter().collect::<Vec<_>>(),
            [&(
                "Computer".to_owned(),
                "827D319E-6EAC-11D2-A4EA-00C04F79F83A".to_owned()
            )]
        );
        let right = folder
            .settings
            .iter()
            .find(|(r, _)| r["Section"] == "Privilege Rights")
            .unwrap();
        assert_eq!(half_of(&right.0), "Computer");
        assert!(is_setting(&right.0));

        // a template left with only its header holds no setting
        std::fs::write(
            secedit.join("GptTmpl.inf"),
            utf16("[Unicode]\r\nUnicode=yes\r\n[Version]\r\nsignature=\"$CHICAGO$\"\r\nRevision=1\r\n"),
        )
        .unwrap();
        let folder = read_folder(
            &found[0].0,
            &found[0].1,
            "SYSVOL",
            "",
            &crate::image_metadata::SourceTimes::load(None).unwrap(),
        );
        assert!(folder.implied.is_empty());
        assert!(!folder.settings.iter().any(|(r, _)| is_setting(r)));
    }
}
