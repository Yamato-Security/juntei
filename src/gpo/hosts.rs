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

//! What each collected computer says it applied: the Group Policy state its SOFTWARE hive keeps
//! (`Microsoft\Windows\CurrentVersion\Group Policy\State\<Machine or SID>\GPO-List\<n>`, with
//! the access and WMI filter results of the last processing), the per-extension lists
//! (`History\{CSE}\<n>` and `Shadow\{CSE}\<n>`, and each user's `History` in NTUSER.DAT), and
//! the files of the Group Policy cache (`System32\GroupPolicy\DataStore`) and of local policy.
//!
//! The value names were checked on a public Windows Server 2012 R2 SOFTWARE hive (the domain
//! controller of the public ntds.dit sample). A GPO-List entry's `Version` holds the half that
//! was applied: the computer version in the low 16 bits of a machine entry (the high 16 bits
//! are 0xFFFF), the user version in the high 16 bits of a user entry.

use super::model::{guid_key, is_guid};
use crate::persistence_hunter::context::{Context, HiveInput};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

const GROUP_POLICY: &str = r"Microsoft\Windows\CurrentVersion\Group Policy";
const USER_GROUP_POLICY: &str = r"Software\Microsoft\Windows\CurrentVersion\Group Policy";

/// One GPO in a computer's applied lists.
#[derive(Clone, Debug, Default)]
pub struct Applied {
    /// `Machine`, or the user's SID.
    pub scope: String,
    /// `State`, `History`, `Shadow`, `DataStore` or `User History`.
    pub list: String,
    /// The client-side extension of a History or Shadow list.
    pub extension: String,
    pub entry: String,
    /// The GPO as the list names it: `{GUID}`, or `Local Group Policy`.
    pub gpo: String,
    /// The GUID key, empty for local policy.
    pub key: String,
    pub display_name: String,
    pub version: Option<u32>,
    pub link: String,
    pub link_type: Option<u32>,
    pub file_sys_path: String,
    pub extensions: String,
    /// The link's options when the GPO was processed (1 disabled, 2 enforced).
    pub options: Option<u32>,
    pub access_denied: Option<bool>,
    pub wmi_filter_pass: Option<bool>,
    pub gpo_disabled: Option<bool>,
    pub wmi_filter_id: String,
    pub key_last_write: Option<String>,
    pub source_file: String,
}

impl Applied {
    /// The applied half's version: low 16 bits of a machine entry, high of a user entry.
    pub fn half_version(&self) -> Option<u32> {
        let v = self.version?;
        Some(if self.scope == "Machine" {
            v & 0xffff
        } else {
            v >> 16
        })
    }

    /// The result of the last processing, from a State entry.
    pub fn status(&self) -> &'static str {
        if self.access_denied == Some(true) {
            "Denied (security filtering)"
        } else if self.wmi_filter_pass == Some(false) {
            "Denied (WMI filter)"
        } else if self.gpo_disabled == Some(true) {
            "Disabled"
        } else if self.list == "State" {
            "Applied"
        } else if self.list == "DataStore" {
            "Cached"
        } else {
            "Processed by the extension"
        }
    }
}

/// The policy processing state of one scope (the computer, or one user).
#[derive(Clone, Debug, Default)]
pub struct Scope {
    pub scope: String,
    pub dn: Option<String>,
    pub site: Option<String>,
    pub processing_start: Option<String>,
    pub processing_end: Option<String>,
}

/// A collected computer.
#[derive(Clone, Debug, Default)]
pub struct Host {
    pub computer: String,
    pub scopes: Vec<Scope>,
    pub applied: Vec<Applied>,
    pub problems: Vec<String>,
    /// GPO folders of the Group Policy cache and of local policy: (folder, GPO key, source).
    pub folders: Vec<(PathBuf, String, String)>,
}

impl Host {
    fn machine_dn(&self) -> Option<&str> {
        self.scopes
            .iter()
            .find(|s| s.scope == "Machine")
            .and_then(|s| s.dn.as_deref())
    }
}

/// Whether a computer's evidence confirms that a GPO applied.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Confirmation {
    pub evidence: String,
    pub hosts: String,
    pub host_version: Option<u32>,
    pub version_status: String,
}

/// Every collected computer's evidence.
#[derive(Default)]
pub struct HostIndex {
    pub hosts: Vec<Host>,
}

fn version_status(host: Option<u32>, ad: Option<u32>) -> String {
    match (host, ad) {
        (Some(h), Some(a)) if h == a => "Same as AD".into(),
        (Some(h), Some(a)) if h < a => format!("Older than AD (host {h}, AD {a})"),
        (Some(h), Some(a)) => format!("Newer than AD (host {h}, AD {a})"),
        _ => String::new(),
    }
}

impl HostIndex {
    fn judge(&self, matches: &[(&Host, &str)], key: &str, ad: Option<u32>) -> Confirmation {
        if matches.is_empty() {
            return Confirmation {
                evidence: "No host evidence".into(),
                ..Confirmation::default()
            };
        }
        let mut results: Vec<(String, &'static str, Option<u32>)> = Vec::new();
        for (host, scope) in matches {
            let entries: Vec<&Applied> = host
                .applied
                .iter()
                .filter(|a| a.scope.eq_ignore_ascii_case(scope))
                .collect();
            if entries.is_empty() {
                continue;
            }
            let state = entries.iter().find(|a| a.list == "State" && a.key == key);
            let other = entries
                .iter()
                .find(|a| !matches!(a.list.as_str(), "State" | "DataStore") && a.key == key);
            let (status, version) = match (state, other) {
                (Some(s), _) => (
                    match s.status() {
                        "Applied" => "Confirmed applied",
                        "Denied (security filtering)" => "Denied on host (security filtering)",
                        "Denied (WMI filter)" => "Denied on host (WMI filter)",
                        _ => "Disabled on host",
                    },
                    s.half_version(),
                ),
                (None, Some(o)) => ("Applied earlier (extension history only)", o.half_version()),
                (None, None) => ("Not in the host's applied list", None),
            };
            results.push((host.computer.clone(), status, version));
        }
        if results.is_empty() {
            return Confirmation {
                evidence: "No host evidence".into(),
                ..Confirmation::default()
            };
        }
        // the most telling result decides; every host is named
        let order = [
            "Confirmed applied",
            "Denied on host (WMI filter)",
            "Denied on host (security filtering)",
            "Disabled on host",
            "Applied earlier (extension history only)",
            "Not in the host's applied list",
        ];
        let best = order
            .iter()
            .find(|o| results.iter().any(|r| r.1 == **o))
            .copied()
            .unwrap_or("Not in the host's applied list");
        let version = results.iter().find(|r| r.1 == best).and_then(|r| r.2);
        Confirmation {
            evidence: best.into(),
            hosts: results
                .iter()
                .map(|(h, s, _)| format!("{h}: {s}"))
                .collect::<Vec<_>>()
                .join(" | "),
            host_version: version,
            version_status: version_status(version, ad),
        }
    }

    /// For a computer object (by DN, else by name) and a GPO's computer half.
    pub fn confirm_computer(
        &self,
        dn: &str,
        name: &str,
        key: &str,
        ad: Option<u32>,
    ) -> Confirmation {
        let mut matches: Vec<(&Host, &str)> = self
            .hosts
            .iter()
            .filter(|h| h.machine_dn().is_some_and(|d| d.eq_ignore_ascii_case(dn)))
            .map(|h| (h, "Machine"))
            .collect();
        if matches.is_empty() && !name.is_empty() {
            matches = self
                .hosts
                .iter()
                .filter(|h| h.machine_dn().is_none() && h.computer.eq_ignore_ascii_case(name))
                .map(|h| (h, "Machine"))
                .collect();
        }
        self.judge(&matches, key, ad)
    }

    /// For a user (by SID) and a GPO's user half, on every computer the user's state is on.
    pub fn confirm_user(&self, sid: &str, key: &str, ad: Option<u32>) -> Confirmation {
        if sid.is_empty() {
            return self.judge(&[], key, ad);
        }
        let matches: Vec<(&Host, &str)> = self
            .hosts
            .iter()
            .filter(|h| h.applied.iter().any(|a| a.scope.eq_ignore_ascii_case(sid)))
            .map(|h| (h, sid))
            .collect();
        self.judge(&matches, key, ad)
    }

    /// Every GPO key a host lists, with the hosts that list it.
    pub fn listed_keys(&self) -> HashMap<String, Vec<String>> {
        let mut out: HashMap<String, Vec<String>> = HashMap::new();
        for host in &self.hosts {
            for a in host.applied.iter().filter(|a| !a.key.is_empty()) {
                let hosts = out.entry(a.key.clone()).or_default();
                if !hosts.contains(&host.computer) {
                    hosts.push(host.computer.clone());
                }
            }
        }
        out
    }
}

fn string(key: &registry::Key<'_>, name: &str) -> Option<String> {
    let value = key.value(name)?;
    let data = value.data().ok()?;
    match value.data_type() {
        1 | 2 => {
            let units: Vec<u16> = data
                .as_chunks::<2>()
                .0
                .iter()
                .map(|u| u16::from_le_bytes(*u))
                .take_while(|&u| u != 0)
                .collect();
            Some(String::from_utf16_lossy(&units))
        }
        _ => None,
    }
}

fn dword(key: &registry::Key<'_>, name: &str) -> Option<u32> {
    let value = key.value(name)?;
    let data = value.data().ok()?;
    match value.data_type() {
        4 if data.len() >= 4 => Some(u32::from_le_bytes([data[0], data[1], data[2], data[3]])),
        11 if data.len() >= 4 => Some(u32::from_le_bytes([data[0], data[1], data[2], data[3]])),
        _ => None,
    }
}

fn filetime_of(hi: Option<u32>, lo: Option<u32>) -> Option<String> {
    let ft = (u64::from(hi?) << 32) | u64::from(lo?);
    (ft != 0).then(|| crate::registry::filetime(ft)).flatten()
}

fn last_write(key: &registry::Key<'_>) -> Option<String> {
    crate::registry::filetime(key.last_written())
}

/// A GPO-List, History or Shadow entry.
fn entry(key: &registry::Key<'_>, base: &Applied) -> Applied {
    let gpo = string(key, "GPOID")
        .or_else(|| string(key, "GPOName"))
        .or_else(|| string(key, "szName"))
        .unwrap_or_default();
    let key_text = if is_guid(&gpo) {
        guid_key(&gpo)
    } else {
        String::new()
    };
    let flag = |name: &str| dword(key, name).map(|v| v != 0);
    Applied {
        entry: key.name(),
        key: key_text,
        gpo,
        display_name: string(key, "DisplayName").unwrap_or_default(),
        version: dword(key, "Version"),
        link: string(key, "SOM")
            .or_else(|| string(key, "Link"))
            .unwrap_or_default(),
        link_type: dword(key, "GPOLink"),
        file_sys_path: string(key, "FileSysPath").unwrap_or_default(),
        extensions: string(key, "Extensions").unwrap_or_default(),
        options: dword(key, "Options"),
        access_denied: flag("AccessDenied"),
        wmi_filter_pass: flag("WQLFilterPass"),
        gpo_disabled: flag("GPO-Disabled"),
        wmi_filter_id: string(key, "WQL-Id").unwrap_or_default(),
        key_last_write: last_write(key),
        ..base.clone()
    }
}

fn subkeys<'h>(key: &registry::Key<'h>) -> Vec<registry::Key<'h>> {
    key.subkeys().0
}

/// The GPO lists of a SOFTWARE hive.
pub fn read_software(hive: &registry::Hive, source: &str, host: &mut Host) {
    let base = |scope: &str, list: &str, extension: &str| Applied {
        scope: scope.to_owned(),
        list: list.to_owned(),
        extension: extension.to_owned(),
        source_file: source.to_owned(),
        ..Applied::default()
    };
    let Some(gp) = hive.key(GROUP_POLICY) else {
        return;
    };
    if let Some(state) = gp.subkey("State") {
        for scope_key in subkeys(&state) {
            let scope = scope_key.name();
            if scope != "Machine" && !scope.starts_with("S-1-") {
                continue;
            }
            let timing = scope_key
                .subkey("Extension-List")
                .and_then(|e| e.subkey("{00000000-0000-0000-0000-000000000000}"));
            host.scopes.push(Scope {
                scope: scope.clone(),
                dn: string(&scope_key, "Distinguished-Name"),
                site: string(&scope_key, "Site-Name"),
                processing_start: timing
                    .as_ref()
                    .and_then(|t| filetime_of(dword(t, "StartTimeHi"), dword(t, "StartTimeLo"))),
                processing_end: timing
                    .as_ref()
                    .and_then(|t| filetime_of(dword(t, "EndTimeHi"), dword(t, "EndTimeLo"))),
            });
            if let Some(list) = scope_key.subkey("GPO-List") {
                for item in subkeys(&list) {
                    host.applied.push(entry(&item, &base(&scope, "State", "")));
                }
            }
        }
    }
    // The registry side of the Group Policy cache, when Windows keeps one: an entry per cached
    // GPO under the scope.
    if let Some(store) = gp.subkey("DataStore") {
        for scope_key in subkeys(&store) {
            let scope = scope_key.name();
            if scope != "Machine" && !scope.starts_with("S-1-") {
                continue;
            }
            for item in subkeys(&scope_key) {
                let applied = entry(&item, &base(&scope, "DataStore", ""));
                if !applied.gpo.is_empty() {
                    host.applied.push(applied);
                }
            }
        }
    }
    for list in ["History", "Shadow"] {
        let Some(root) = gp.subkey(list) else {
            continue;
        };
        for cse in subkeys(&root) {
            let name = cse.name();
            if !is_guid(&name) {
                continue;
            }
            let extension = describe_extension(&name);
            for item in subkeys(&cse) {
                host.applied
                    .push(entry(&item, &base("Machine", list, &extension)));
            }
        }
    }
}

/// The per-extension history of a user hive.
pub fn read_user(hive: &registry::Hive, sid: &str, source: &str, host: &mut Host) {
    let Some(root) = hive.key(&format!(r"{USER_GROUP_POLICY}\History")) else {
        return;
    };
    for cse in subkeys(&root) {
        let name = cse.name();
        if !is_guid(&name) {
            continue;
        }
        let base = Applied {
            scope: sid.to_owned(),
            list: "User History".into(),
            extension: describe_extension(&name),
            source_file: source.to_owned(),
            ..Applied::default()
        };
        for item in subkeys(&cse) {
            host.applied.push(entry(&item, &base));
        }
    }
}

fn describe_extension(guid: &str) -> String {
    match super::model::extension_name(guid) {
        Some(n) => format!("{{{}}} {n}", guid_key(guid)),
        None => format!("{{{}}}", guid_key(guid)),
    }
}

/// Profile folder name (lower case) → SID, from the SOFTWARE hive's profile list.
fn profiles(hive: &registry::Hive) -> HashMap<String, String> {
    let mut out = HashMap::new();
    if let Some(list) = hive.key(r"Microsoft\Windows NT\CurrentVersion\ProfileList") {
        for p in subkeys(&list) {
            if let Some(path) = string(&p, "ProfileImagePath") {
                let folder = path
                    .rsplit(['\\', '/'])
                    .next()
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                out.insert(folder, p.name());
            }
        }
    }
    out
}

/// GPO folders of the Group Policy cache and of local policy, from the collected files.
fn policy_folders(ctx: &Context, computer: &str) -> Vec<(PathBuf, String, String)> {
    let mut folders: HashMap<PathBuf, (String, String)> = HashMap::new();
    for file in &ctx.files {
        let lower = file.logical.to_ascii_lowercase();
        let parts: Vec<&str> = lower.split('/').collect();
        let Some(at) = parts.windows(3).position(|w| {
            w[0] == "windows" && w[1] == "system32" && w[2].starts_with("grouppolicy")
        }) else {
            continue;
        };
        let rest = &parts[at + 2..];
        // levels of the physical path above the file that the folder is
        let up = |levels: usize| -> Option<PathBuf> {
            let mut p = file.physical.clone();
            for _ in 0..levels {
                p = p.parent()?.to_path_buf();
            }
            Some(p)
        };
        if rest[0] == "grouppolicy"
            && rest.get(1) == Some(&"datastore")
            && let Some(pos) = rest.iter().position(|p| *p == "policies")
            && let Some(guid) = rest.get(pos + 1).filter(|g| is_guid(g))
        {
            if let Some(dir) = up(rest.len() - pos - 2) {
                folders.insert(dir, (guid_key(guid), format!("GP cache on {computer}")));
            }
        } else if rest[0] == "grouppolicy" && rest.len() >= 2 && rest[1] != "datastore" {
            if let Some(dir) = up(rest.len() - 1) {
                folders.insert(dir, (String::new(), format!("Local policy on {computer}")));
            }
        } else if rest[0] == "grouppolicyusers"
            && rest.len() >= 3
            && let Some(dir) = up(rest.len() - 2)
        {
            folders.insert(
                dir,
                (
                    String::new(),
                    format!(
                        "Local policy for {} on {computer}",
                        rest[1].to_ascii_uppercase()
                    ),
                ),
            );
        }
    }
    let mut out: Vec<_> = folders.into_iter().map(|(d, (k, s))| (d, k, s)).collect();
    out.sort();
    out
}

/// Read one collected computer (a mounted volume or a collection of it).
pub fn read_host(root: &Path, shown: &str) -> Host {
    let mut host = Host::default();
    let ctx = match Context::open(root, false) {
        Ok(ctx) => ctx,
        Err(e) => {
            host.problems.push(format!("{shown}: {e}"));
            return host;
        }
    };
    host.computer = ctx.computer.clone();
    host.problems.extend(
        ctx.issues
            .iter()
            .filter(|i| i.contains("hive") || i.contains("transaction log"))
            .cloned(),
    );
    let mut sids = HashMap::new();
    if let Some(software) = ctx.machine_hive("SOFTWARE") {
        let source = software.path.display().to_string();
        read_software(&software.opened.hive, &source, &mut host);
        sids = profiles(&software.opened.hive);
    }
    for h in ctx
        .hives
        .iter()
        .filter(|h: &&HiveInput| h.kind == "NTUSER.DAT")
    {
        let sid = sids
            .get(&h.user.to_ascii_lowercase())
            .cloned()
            .unwrap_or_else(|| format!("profile {}", h.user));
        read_user(
            &h.opened.hive,
            &sid,
            &h.path.display().to_string(),
            &mut host,
        );
    }
    host.folders = policy_folders(&ctx, &ctx.computer);
    host
}

#[cfg(test)]
mod tests {
    use super::*;

    fn applied(scope: &str, list: &str, key: &str, version: u32) -> Applied {
        Applied {
            scope: scope.into(),
            list: list.into(),
            key: key.into(),
            gpo: format!("{{{key}}}"),
            version: Some(version),
            ..Applied::default()
        }
    }

    fn index() -> HostIndex {
        let mut a = applied("Machine", "State", "G1", 0xffff_0003);
        a.access_denied = Some(false);
        a.wmi_filter_pass = Some(true);
        let mut denied = applied("Machine", "State", "G2", 0xffff_0001);
        denied.access_denied = Some(true);
        let mut wmi = applied("Machine", "State", "G3", 0xffff_0001);
        wmi.wmi_filter_pass = Some(false);
        let history = applied("Machine", "History", "G4", 0xffff_0002);
        let user = applied("S-1-5-21-1-2-3-1101", "State", "G1", 0x0002_ffff);
        HostIndex {
            hosts: vec![Host {
                computer: "PC1".into(),
                scopes: vec![Scope {
                    scope: "Machine".into(),
                    dn: Some("CN=PC1,OU=Sales,DC=corp,DC=local".into()),
                    ..Scope::default()
                }],
                applied: vec![a, denied, wmi, history, user],
                ..Host::default()
            }],
        }
    }

    #[test]
    fn host_lists_confirm_deny_or_miss() {
        let idx = index();
        let dn = "cn=pc1,ou=sales,dc=corp,dc=local";
        let c = idx.confirm_computer(dn, "PC1", "G1", Some(3));
        assert_eq!(c.evidence, "Confirmed applied");
        assert_eq!(c.host_version, Some(3));
        assert_eq!(c.version_status, "Same as AD");
        let c = idx.confirm_computer(dn, "PC1", "G1", Some(5));
        assert_eq!(c.version_status, "Older than AD (host 3, AD 5)");
        assert_eq!(
            idx.confirm_computer(dn, "", "G2", Some(1)).evidence,
            "Denied on host (security filtering)"
        );
        assert_eq!(
            idx.confirm_computer(dn, "", "G3", Some(1)).evidence,
            "Denied on host (WMI filter)"
        );
        assert_eq!(
            idx.confirm_computer(dn, "", "G4", Some(2)).evidence,
            "Applied earlier (extension history only)"
        );
        assert_eq!(
            idx.confirm_computer(dn, "", "G9", Some(1)).evidence,
            "Not in the host's applied list"
        );
        // another computer: no evidence; a DN match beats a name match
        assert_eq!(
            idx.confirm_computer("CN=PC2,DC=corp,DC=local", "PC2", "G1", None)
                .evidence,
            "No host evidence"
        );
        assert_eq!(
            idx.confirm_computer("CN=PC1,OU=Other,DC=corp,DC=local", "PC1", "G1", None)
                .evidence,
            "No host evidence"
        );
        let u = idx.confirm_user("S-1-5-21-1-2-3-1101", "G1", Some(2));
        assert_eq!(u.evidence, "Confirmed applied");
        assert_eq!(u.host_version, Some(2));
        assert_eq!(u.hosts, "PC1: Confirmed applied");
        assert_eq!(
            idx.confirm_user("S-1-5-21-1-2-3-9999", "G1", None).evidence,
            "No host evidence"
        );
        assert_eq!(idx.listed_keys()["G1"], ["PC1"]);
    }

    /// A collected computer with the Group Policy state of the public Windows Server 2012 R2
    /// SOFTWARE hive (the domain controller of the ntds.dit sample): the same keys and values,
    /// written into a synthetic hive, plus a user's history, the cache and local policy.
    #[test]
    fn a_collected_computer_lists_what_it_applied() {
        use crate::persistence_hunter::checks::registry_tests::{Builder, Node};
        let root = tempfile::tempdir().unwrap();
        let config = root.path().join("Windows/System32/config");
        std::fs::create_dir_all(&config).unwrap();
        let mut sw = Node::default();
        let gp = GROUP_POLICY;
        let m = format!(r"{gp}\State\Machine");
        sw.text(
            &m,
            "Distinguished-Name",
            "CN=CITADEL-DC01,OU=Domain Controllers,DC=C137,DC=local",
        );
        sw.text(&m, "Site-Name", "Default-First-Site-Name");
        let ext = format!(r"{m}\Extension-List\{{00000000-0000-0000-0000-000000000000}}");
        sw.number(&ext, "StartTimeLo", 65_024_695);
        sw.number(&ext, "StartTimeHi", 30_838_334);
        sw.number(&ext, "EndTimeLo", 66_095_719);
        sw.number(&ext, "EndTimeHi", 30_838_334);
        let entry = |sw: &mut Node, path: &str, id: &str, name: &str, version: u32, som: &str| {
            sw.number(path, "Version", version);
            sw.number(path, "WQLFilterPass", 1);
            sw.number(path, "AccessDenied", 0);
            sw.number(path, "GPO-Disabled", 0);
            sw.number(path, "Options", 0);
            sw.text(path, "GPOID", id);
            sw.text(path, "SOM", som);
            sw.text(path, "DisplayName", name);
            sw.text(path, "WQL-Id", "");
        };
        entry(
            &mut sw,
            &format!(r"{m}\GPO-List\0"),
            "Local Group Policy",
            "Local Group Policy",
            0,
            "Local",
        );
        entry(
            &mut sw,
            &format!(r"{m}\GPO-List\1"),
            "{6AC1786C-016F-11D2-945F-00C04fB984F9}",
            "Default Domain Controllers Policy",
            4_294_901_761,
            "LDAP://OU=Domain Controllers,DC=C137,DC=local",
        );
        entry(
            &mut sw,
            &format!(r"{m}\GPO-List\2"),
            "{31B2F340-016D-11D2-945F-00C04FB984F9}",
            "Default Domain Policy",
            4_294_901_763,
            "LDAP://DC=C137,DC=local",
        );
        let denied = format!(r"{m}\GPO-List\3");
        entry(
            &mut sw,
            &denied,
            "{D4FC302A-E668-4E39-B591-8727A952E04C}",
            "RDP Available",
            4_294_901_761,
            "LDAP://DC=C137,DC=local",
        );
        sw.number(&denied, "WQLFilterPass", 0);
        let h = format!(r"{gp}\History\{{35378EAC-683F-11D2-A89A-00C04FBBCFA2}}\0");
        sw.number(&h, "Version", 4_294_901_763);
        sw.number(&h, "GPOLink", 3);
        sw.text(&h, "GPOName", "{31B2F340-016D-11D2-945F-00C04FB984F9}");
        sw.text(&h, "DisplayName", "Default Domain Policy");
        sw.text(&h, "Link", "LDAP://DC=C137,DC=local");
        sw.text(&h, "FileSysPath", r"\\C137.local\sysvol\C137.local\Policies\{31B2F340-016D-11D2-945F-00C04FB984F9}\Machine");
        let store = format!(r"{gp}\DataStore\Machine\0");
        sw.text(&store, "szName", "{31B2F340-016D-11D2-945F-00C04FB984F9}");
        sw.text(&store, "DisplayName", "Default Domain Policy");
        let sid = "S-1-5-21-2232410529-1445159330-2725690660-500";
        sw.text(
            &format!(r"{gp}\State\{sid}"),
            "Distinguished-Name",
            "CN=Administrator,CN=Users,DC=C137,DC=local",
        );
        sw.text(
            &format!(r"Microsoft\Windows NT\CurrentVersion\ProfileList\{sid}"),
            "ProfileImagePath",
            r"C:\Users\Administrator",
        );
        std::fs::write(
            config.join("SOFTWARE"),
            Builder::new().hive(&sw, "SOFTWARE"),
        )
        .unwrap();
        let mut user = Node::default();
        let uh = format!(r"{USER_GROUP_POLICY}\History\{{35378EAC-683F-11D2-A89A-00C04FBBCFA2}}\0");
        user.text(&uh, "GPOName", "{AAAAAAAA-0000-0000-0000-000000000001}");
        user.number(&uh, "Version", 0x0002_ffff);
        let profile = root.path().join("Users/Administrator");
        std::fs::create_dir_all(&profile).unwrap();
        std::fs::write(
            profile.join("NTUSER.DAT"),
            Builder::new().hive(&user, "NTUSER.DAT"),
        )
        .unwrap();
        let cache = root.path().join("Windows/System32/GroupPolicy/DataStore/0/sysvol/C137.local/Policies/{31B2F340-016D-11D2-945F-00C04FB984F9}");
        std::fs::create_dir_all(&cache).unwrap();
        std::fs::write(cache.join("GPT.INI"), "[General]\r\nVersion=3\r\n").unwrap();
        let local = root.path().join("Windows/System32/GroupPolicy/Machine");
        std::fs::create_dir_all(&local).unwrap();
        std::fs::write(local.join("Registry.pol"), b"PReg\x01\x00\x00\x00").unwrap();

        let host = read_host(root.path(), "host");
        assert!(host.problems.is_empty(), "{:?}", host.problems);
        let machine = host.scopes.iter().find(|s| s.scope == "Machine").unwrap();
        assert_eq!(machine.site.as_deref(), Some("Default-First-Site-Name"));
        assert_eq!(
            machine.processing_start.as_deref(),
            Some("2020-09-19T04:33:25.814955900Z")
        );
        assert_eq!(
            machine.processing_end.as_deref(),
            Some("2020-09-19T04:33:25.922058300Z")
        );
        let state: Vec<(&str, &str, Option<u32>)> = host
            .applied
            .iter()
            .filter(|a| a.list == "State" && a.scope == "Machine")
            .map(|a| (a.display_name.as_str(), a.status(), a.half_version()))
            .collect();
        assert_eq!(
            state,
            [
                ("Local Group Policy", "Applied", Some(0)),
                ("Default Domain Controllers Policy", "Applied", Some(1)),
                ("Default Domain Policy", "Applied", Some(3)),
                ("RDP Available", "Denied (WMI filter)", Some(1)),
            ]
        );
        let cached = host.applied.iter().find(|a| a.list == "DataStore").unwrap();
        assert_eq!(cached.key, "31B2F340-016D-11D2-945F-00C04FB984F9");
        let history = host.applied.iter().find(|a| a.list == "History").unwrap();
        assert_eq!(
            history.extension,
            "{35378EAC-683F-11D2-A89A-00C04FBBCFA2} Registry"
        );
        assert_eq!(history.link_type, Some(3));
        assert!(history.key_last_write.is_some());
        let user = host
            .applied
            .iter()
            .find(|a| a.list == "User History")
            .unwrap();
        assert_eq!(user.scope, sid);
        assert_eq!(user.half_version(), Some(2));
        let sources: Vec<&str> = host.folders.iter().map(|(_, _, s)| s.as_str()).collect();
        assert_eq!(sources.len(), 2);
        assert!(sources.iter().any(|s| s.starts_with("GP cache on")));
        assert!(sources.iter().any(|s| s.starts_with("Local policy on")));
        let index = HostIndex { hosts: vec![host] };
        let dn = "CN=CITADEL-DC01,OU=Domain Controllers,DC=C137,DC=local";
        let key = "31B2F340-016D-11D2-945F-00C04FB984F9";
        assert_eq!(
            index.confirm_computer(dn, "", key, Some(3)).evidence,
            "Confirmed applied"
        );
        assert_eq!(
            index
                .confirm_computer(dn, "", "D4FC302A-E668-4E39-B591-8727A952E04C", Some(1))
                .evidence,
            "Denied on host (WMI filter)"
        );
        assert_eq!(
            index
                .confirm_user(sid, "AAAAAAAA-0000-0000-0000-000000000001", Some(2))
                .evidence,
            "Applied earlier (extension history only)"
        );
    }

    #[test]
    fn half_versions() {
        assert_eq!(
            applied("Machine", "State", "G", 0xffff_0003).half_version(),
            Some(3)
        );
        assert_eq!(
            applied("S-1-5-21-1", "State", "G", 0x0004_ffff).half_version(),
            Some(4)
        );
        assert_eq!(
            version_status(Some(4), Some(3)),
            "Newer than AD (host 4, AD 3)"
        );
        assert_eq!(version_status(None, Some(3)), "");
    }
}
