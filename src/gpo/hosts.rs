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

//! What each collected computer says it applied, from the rows of `parse-registry
//! group-policy` ([`crate::registry::group_policy`]): the Group Policy state its SOFTWARE hive
//! keeps (`State\<Machine or SID>\GPO-List\<n>`, with the access and WMI filter results of the
//! last processing), the per-extension lists (`History`, `Shadow`, `DataStore`, and each user's
//! `History` in NTUSER.DAT), and the folders of its Group Policy cache and local policy, read
//! like SYSVOL. This module only matches them with AD's view: which computer object a host is,
//! which GPO an entry is, and whether the entry confirms, denies or misses what AD implies.
//!
//! A list entry's `Version` holds, in its low 16 bits, the container version of the half that
//! was processed (MS-GPOL 3.2.1.4); on the public Windows Server 2012 R2 sample the high 16 bits
//! are 0xFFFF.

use super::model::{guid_key, is_guid};
use crate::group_policy::Report;
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// One GPO in a computer's applied lists.
#[derive(Clone, Debug, Default)]
pub struct Applied {
    /// `Machine`, or the user's SID.
    pub scope: String,
    /// The GPO's domain as the entry records it (lower case), empty when it doesn't.
    pub domain: String,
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
    /// The version of the half that was processed: the GPO container version, in the low 16
    /// bits for both modes (MS-GPOL 3.2.1.4).
    pub fn half_version(&self) -> Option<u32> {
        Some(self.version? & 0xffff)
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

    /// The computer's own domain, from its DN at the last processing.
    pub fn domain(&self) -> String {
        self.machine_dn()
            .and_then(super::model::dn_domain)
            .unwrap_or_default()
    }

    /// The domain of an entry's GPO: as the entry records it, else the computer's own.
    pub fn entry_domain(&self, entry: &Applied) -> String {
        if entry.domain.is_empty() {
            self.domain()
        } else {
            entry.domain.clone()
        }
    }
}

/// Whether two domains (lower-case DNS names, empty when unknown) can be the same.
fn same_domain(a: &str, b: &str) -> bool {
    a.is_empty() || b.is_empty() || a == b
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
    fn judge(
        &self,
        matches: &[(&Host, &str)],
        domain: &str,
        key: &str,
        ad: Option<u32>,
    ) -> Confirmation {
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
            let this = |a: &&&Applied| a.key == key && same_domain(&host.entry_domain(a), domain);
            let state = entries.iter().find(|a| a.list == "State" && this(a));
            let other = entries
                .iter()
                .find(|a| !matches!(a.list.as_str(), "State" | "DataStore") && this(a));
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
        domain: &str,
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
        self.judge(&matches, domain, key, ad)
    }

    /// For a user (by SID) and a GPO's user half, on every computer the user's state is on.
    pub fn confirm_user(
        &self,
        sid: &str,
        domain: &str,
        key: &str,
        ad: Option<u32>,
    ) -> Confirmation {
        if sid.is_empty() {
            return self.judge(&[], domain, key, ad);
        }
        let matches: Vec<(&Host, &str)> = self
            .hosts
            .iter()
            .filter(|h| h.applied.iter().any(|a| a.scope.eq_ignore_ascii_case(sid)))
            .map(|h| (h, sid))
            .collect();
        self.judge(&matches, domain, key, ad)
    }

    /// Every GPO a host lists, by its domain (lower case, empty when unknown) and GUID, with
    /// the hosts that list it.
    pub fn listed_keys(&self) -> HashMap<(String, String), Vec<String>> {
        let mut out: HashMap<(String, String), Vec<String>> = HashMap::new();
        for host in &self.hosts {
            for a in host.applied.iter().filter(|a| !a.key.is_empty()) {
                let hosts = out
                    .entry((host.entry_domain(a), a.key.clone()))
                    .or_default();
                if !hosts.contains(&host.computer) {
                    hosts.push(host.computer.clone());
                }
            }
        }
        out
    }
}

/// The GPO entries, scopes and processing times in the rows of `parse-registry group-policy`
/// ([`crate::registry::group_policy`]) for one computer's hives.
pub fn add_registry_rows(host: &mut Host, rows: &[Value]) {
    let text = |r: &Value, k: &str| r[k].as_str().unwrap_or("").to_owned();
    let raw = |r: &Value, k: &str| -> Value {
        r["Raw"]
            .as_object()
            .and_then(|m| m.iter().find(|(name, _)| name.eq_ignore_ascii_case(k)))
            .map_or(Value::Null, |(_, v)| v.clone())
    };
    let flag = |v: &Value| v.as_u64().map(|n| n != 0);
    for r in rows {
        if host.computer.is_empty()
            && let Some(name) = r["Host"].as_str()
        {
            host.computer = name.to_owned();
        }
        let scope = if r["Scope"] == "User" {
            r["UserSID"]
                .as_str()
                .map(str::to_owned)
                .or_else(|| r["User"].as_str().map(|u| format!("profile {u}")))
                .unwrap_or_else(|| "User".into())
        } else {
            "Machine".into()
        };
        let scope_entry = |host: &mut Host| -> usize {
            match host.scopes.iter().position(|s| s.scope == scope) {
                Some(i) => i,
                None => {
                    host.scopes.push(Scope {
                        scope: scope.clone(),
                        ..Scope::default()
                    });
                    host.scopes.len() - 1
                }
            }
        };
        let kind = text(r, "RecordType");
        match kind.as_str() {
            "ProcessingState" => {
                if let Some(dn) = raw(r, "Distinguished-Name").as_str() {
                    let i = scope_entry(host);
                    host.scopes[i].dn = Some(dn.to_owned());
                    host.scopes[i].site = raw(r, "Site-Name").as_str().map(str::to_owned);
                }
            }
            "ExtensionState" if r["ExtensionGUID"] == "00000000-0000-0000-0000-000000000000" => {
                let i = scope_entry(host);
                host.scopes[i].processing_start = r["StartTime"].as_str().map(str::to_owned);
                host.scopes[i].processing_end = r["EndTime"].as_str().map(str::to_owned);
            }
            "PolicyList" | "History" | "Shadow" | "DataStore" => {
                let named = ["GPOID", "GPOName", "szName"]
                    .iter()
                    .find_map(|k| raw(r, k).as_str().map(str::to_owned));
                let key = text(r, "GPO-GUID");
                let Some(gpo) = named.or_else(|| (!key.is_empty()).then(|| format!("{{{key}}}")))
                else {
                    continue;
                };
                let key = if key.is_empty() && is_guid(&gpo) {
                    guid_key(&gpo)
                } else {
                    key
                };
                let list = match kind.as_str() {
                    "PolicyList" => "State",
                    "History" if r["HiveType"] == "NTUSER.DAT" => "User History",
                    other => other,
                };
                let extension = r["ExtensionGUID"]
                    .as_str()
                    .map(describe_extension)
                    .unwrap_or_default();
                // the GPO's DN, else the domain its SYSVOL path names (a DNS name), else the
                // domain of the container that linked it
                let domain = super::model::dn_domain(&text(r, "DSPath"))
                    .or_else(|| {
                        r["Domain"]
                            .as_str()
                            .filter(|d| d.contains('.'))
                            .map(str::to_ascii_lowercase)
                    })
                    .or_else(|| super::model::dn_domain(&text(r, "Link")))
                    .unwrap_or_default();
                host.applied.push(Applied {
                    scope: scope.clone(),
                    domain,
                    list: list.to_owned(),
                    extension,
                    entry: text(r, "KeyPath")
                        .rsplit('\\')
                        .next()
                        .unwrap_or_default()
                        .to_owned(),
                    gpo,
                    key,
                    display_name: text(r, "DisplayName"),
                    version: r["Version"].as_u64().and_then(|v| u32::try_from(v).ok()),
                    link: text(r, "Link"),
                    link_type: raw(r, "GPOLink")
                        .as_u64()
                        .and_then(|v| u32::try_from(v).ok()),
                    file_sys_path: text(r, "FileSysPath"),
                    extensions: raw(r, "Extensions").as_str().unwrap_or("").to_owned(),
                    options: raw(r, "Options")
                        .as_u64()
                        .and_then(|v| u32::try_from(v).ok()),
                    access_denied: flag(&r["AccessDenied"]),
                    wmi_filter_pass: flag(&r["WQLFilterPass"]),
                    gpo_disabled: flag(&r["Disabled"]),
                    wmi_filter_id: raw(r, "WQL-Id").as_str().unwrap_or("").to_owned(),
                    key_last_write: r["KeyLastWritten"].as_str().map(str::to_owned),
                    source_file: text(r, "SourcePath"),
                });
            }
            _ => {}
        }
    }
}

fn describe_extension(guid: &str) -> String {
    match super::model::extension_name(guid) {
        Some(n) => format!("{{{}}} {n}", guid_key(guid)),
        None => format!("{{{}}}", guid_key(guid)),
    }
}

/// Directories below `root` (at most `depth` levels) whose name passes `wanted`; symbolic
/// links aren't followed.
fn directories(root: &Path, depth: usize, wanted: &dyn Fn(&Path) -> bool) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![(root.to_path_buf(), 0usize)];
    while let Some((dir, level)) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            if !entry.file_type().is_ok_and(|t| t.is_dir()) {
                continue;
            }
            let path = entry.path();
            if wanted(&path) {
                out.push(path);
            } else if level < depth {
                stack.push((path, level + 1));
            }
        }
    }
    out.sort();
    out
}

fn named(path: &Path, name: &str) -> bool {
    path.file_name()
        .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(name))
}

/// GPO folders of the Group Policy cache and of local policy: (folder, GPO key, source).
fn policy_folders(root: &Path, computer: &str) -> Vec<(PathBuf, String, String)> {
    let mut out = Vec::new();
    let in_system32 = |p: &Path| p.parent().is_some_and(|d| named(d, "System32"));
    for dir in directories(root, 10, &|p| {
        (named(p, "GroupPolicy") || named(p, "GroupPolicyUsers")) && in_system32(p)
    }) {
        if named(&dir, "GroupPolicyUsers") {
            for user in directories(&dir, 0, &|_| true) {
                let sid = user
                    .file_name()
                    .map(|n| n.to_string_lossy().to_ascii_uppercase())
                    .unwrap_or_default();
                out.push((
                    user,
                    String::new(),
                    format!("Local policy for {sid} on {computer}"),
                ));
            }
            continue;
        }
        let local = ["gpt.ini", "Machine", "User"].iter().any(|n| {
            std::fs::read_dir(&dir)
                .into_iter()
                .flatten()
                .flatten()
                .any(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(n))
        });
        if local {
            out.push((
                dir.clone(),
                String::new(),
                format!("Local policy on {computer}"),
            ));
        }
        for store in directories(&dir, 0, &|p| named(p, "DataStore")) {
            for policies in directories(&store, 6, &|p| named(p, "Policies")) {
                for gpo in directories(&policies, 0, &|p| {
                    p.file_name().is_some_and(|n| is_guid(&n.to_string_lossy()))
                }) {
                    let key = guid_key(&gpo.file_name().unwrap_or_default().to_string_lossy());
                    out.push((gpo, key, format!("GP cache on {computer}")));
                }
            }
        }
    }
    out
}

/// Read one collected computer: its `SOFTWARE` and `NTUSER.DAT` hives with `parse-registry
/// group-policy`'s reader, and its Group Policy cache and local policy folders.
pub fn read_host(root: &Path, shown: &str) -> Host {
    use crate::registry::group_policy::{Context, HEADER};
    let mut host = Host::default();
    let hives: Vec<PathBuf> = crate::registry::find_hives(root)
        .into_iter()
        .filter(|p| {
            !p.components().any(|c| {
                c.as_os_str()
                    .to_string_lossy()
                    .eq_ignore_ascii_case("RegBack")
            })
        })
        .filter(|p| {
            matches!(
                crate::registry::hive_type_of_file(p).as_deref(),
                Some("SOFTWARE" | "NTUSER.DAT")
            )
        })
        .collect();
    let mut context = Context::new(true);
    for hive in &hives {
        for file in std::iter::once(hive.clone()).chain(
            ["LOG", "LOG1", "LOG2"]
                .iter()
                .map(|ext| hive.with_extension(ext)),
        ) {
            let _ = crate::image_files::materialize(&file);
        }
        let mut report = Report::collect(HEADER);
        if let Err(e) = context.read(hive, crate::registry::Logs::NextToIt, &mut report) {
            host.problems.push(format!("{}: {e}", hive.display()));
        }
        add_registry_rows(&mut host, &report.into_rows());
    }
    if host.computer.is_empty() {
        host.computer = root
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| shown.to_owned());
    }
    host.folders = policy_folders(root, &host.computer);
    host
}

#[cfg(test)]
mod tests {
    use super::super::model::dn_domain;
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
        let user = applied("S-1-5-21-1-2-3-1101", "State", "G1", 0xffff_0002);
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
        let c = idx.confirm_computer(dn, "PC1", "corp.local", "G1", Some(3));
        assert_eq!(c.evidence, "Confirmed applied");
        assert_eq!(c.host_version, Some(3));
        assert_eq!(c.version_status, "Same as AD");
        let c = idx.confirm_computer(dn, "PC1", "corp.local", "G1", Some(5));
        assert_eq!(c.version_status, "Older than AD (host 3, AD 5)");
        assert_eq!(
            idx.confirm_computer(dn, "", "corp.local", "G2", Some(1))
                .evidence,
            "Denied on host (security filtering)"
        );
        assert_eq!(
            idx.confirm_computer(dn, "", "corp.local", "G3", Some(1))
                .evidence,
            "Denied on host (WMI filter)"
        );
        assert_eq!(
            idx.confirm_computer(dn, "", "corp.local", "G4", Some(2))
                .evidence,
            "Applied earlier (extension history only)"
        );
        assert_eq!(
            idx.confirm_computer(dn, "", "corp.local", "G9", Some(1))
                .evidence,
            "Not in the host's applied list"
        );
        // another computer: no evidence; a DN match beats a name match
        assert_eq!(
            idx.confirm_computer("CN=PC2,DC=corp,DC=local", "PC2", "corp.local", "G1", None)
                .evidence,
            "No host evidence"
        );
        assert_eq!(
            idx.confirm_computer(
                "CN=PC1,OU=Other,DC=corp,DC=local",
                "PC1",
                "corp.local",
                "G1",
                None
            )
            .evidence,
            "No host evidence"
        );
        let u = idx.confirm_user("S-1-5-21-1-2-3-1101", "corp.local", "G1", Some(2));
        assert_eq!(u.evidence, "Confirmed applied");
        assert_eq!(u.host_version, Some(2));
        assert_eq!(u.hosts, "PC1: Confirmed applied");
        assert_eq!(
            idx.confirm_user("S-1-5-21-1-2-3-9999", "corp.local", "G1", None)
                .evidence,
            "No host evidence"
        );
        assert_eq!(
            idx.listed_keys()[&("corp.local".to_owned(), "G1".to_owned())],
            ["PC1"]
        );
    }

    /// Every domain's default GPOs have the same GUIDs: a computer's entry for its own domain's
    /// Default Domain Policy doesn't confirm another domain's.
    #[test]
    fn entries_are_matched_by_domain_and_guid() {
        const DDP: &str = "31B2F340-016D-11D2-945F-00C04FB984F9";
        let mut own = applied("Machine", "State", DDP, 0xffff_0003);
        own.domain = dn_domain("LDAP://CN=Machine,cn={31B2F340-016D-11D2-945F-00C04FB984F9},cn=policies,cn=system,DC=child,DC=corp,DC=local").unwrap();
        let unnamed = applied("Machine", "History", "G7", 0xffff_0001);
        let host = Host {
            computer: "PC9".into(),
            scopes: vec![Scope {
                scope: "Machine".into(),
                dn: Some("CN=PC9,OU=Desktops,DC=child,DC=corp,DC=local".into()),
                ..Scope::default()
            }],
            applied: vec![own, unnamed],
            ..Host::default()
        };
        assert_eq!(host.domain(), "child.corp.local");
        // an entry without a domain is the computer's own domain's
        assert_eq!(host.entry_domain(&host.applied[1]), "child.corp.local");
        let idx = HostIndex { hosts: vec![host] };
        let dn = "CN=PC9,OU=Desktops,DC=child,DC=corp,DC=local";
        assert_eq!(
            idx.confirm_computer(dn, "PC9", "child.corp.local", DDP, Some(3))
                .evidence,
            "Confirmed applied"
        );
        assert_eq!(
            idx.confirm_computer(dn, "PC9", "corp.local", DDP, Some(3))
                .evidence,
            "Not in the host's applied list"
        );
        let listed = idx.listed_keys();
        assert_eq!(listed.len(), 2);
        assert!(listed.contains_key(&("child.corp.local".to_owned(), DDP.to_owned())));
        assert!(!listed.contains_key(&("corp.local".to_owned(), DDP.to_owned())));
    }

    /// A collected computer with the Group Policy state of the public Windows Server 2012 R2
    /// SOFTWARE hive (the domain controller of the ntds.dit sample): the same keys and values,
    /// written into a synthetic hive, plus a user's history, the cache and local policy.
    const GROUP_POLICY: &str = r"Microsoft\Windows\CurrentVersion\Group Policy";
    const USER_GROUP_POLICY: &str = r"Software\Microsoft\Windows\CurrentVersion\Group Policy";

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
        user.number(&uh, "Version", 0xffff_0002);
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
            index
                .confirm_computer(dn, "", "c137.local", key, Some(3))
                .evidence,
            "Confirmed applied"
        );
        assert_eq!(
            index
                .confirm_computer(
                    dn,
                    "",
                    "c137.local",
                    "D4FC302A-E668-4E39-B591-8727A952E04C",
                    Some(1)
                )
                .evidence,
            "Denied on host (WMI filter)"
        );
        assert_eq!(
            index
                .confirm_user(
                    sid,
                    "c137.local",
                    "AAAAAAAA-0000-0000-0000-000000000001",
                    Some(2)
                )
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
            applied("S-1-5-21-1", "State", "G", 0xffff_0004).half_version(),
            Some(4)
        );
        assert_eq!(
            version_status(Some(4), Some(3)),
            "Newer than AD (host 4, AD 3)"
        );
        assert_eq!(version_status(None, Some(3)), "");
    }
}
