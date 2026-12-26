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

//! The records of `parse-ese ntds`: one per security principal, with its direct group
//! memberships.

use super::db::{dstime, large_integer_time};
use super::principals::{
    Directory, Kind, Principal, Rbcd, UAC_DISABLED, UAC_TRUSTED_FOR_DELEGATION,
    UAC_TRUSTED_TO_AUTH_FOR_DELEGATION, group_type_names, uac_names,
};
use serde_json::{Map, Value as Json, json};
use std::collections::HashMap;

/// The columns, in order; the JSON objects have the same keys.
pub const HEADER: &[&str] = &[
    "Domain",
    "AccountName",
    "UserPrincipalName",
    "ObjectType",
    "ObjectClass",
    "SID",
    "RID",
    "DistinguishedName",
    "ObjectGUID",
    "Deleted",
    "Enabled",
    "UserAccountControlFlags",
    "UserAccountControl",
    "AdminCount",
    "PrimaryGroupID",
    "PrimaryGroup",
    "GroupType",
    "ServicePrincipalNames",
    "Delegation",
    "AllowedToDelegateTo",
    "AllowedToActOnBehalfOf",
    "Description",
    "HostName",
    "OperatingSystem",
    "OperatingSystemVersion",
    "Created",
    "Changed",
    "PasswordLastSet",
    "LastLogon",
    "LastLogonTimestamp",
    "BadPasswordTime",
    "AccountExpiration",
    "DeletionTime",
    "LastKnownParent",
    "MemberOf",
    "MemberOfSID",
    "MemberOfAddedTime",
    "RemovedFrom",
    "RemovedFromSID",
    "RemovedFromAddedTime",
    "RemovedFromTime",
    "Members",
    "MemberSID",
    "PartialReplica",
    "SourceDC",
    "SourceFile",
    "Problems",
];

/// One security principal.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Record {
    pub domain: String,
    pub account_name: String,
    pub upn: String,
    pub object_type: String,
    pub object_class: String,
    pub sid: String,
    pub rid: Option<u32>,
    pub dn: String,
    pub guid: String,
    pub deleted: bool,
    pub enabled: Option<bool>,
    pub uac_flags: Vec<String>,
    pub uac: Option<u32>,
    pub admin_count: Option<i64>,
    pub primary_group_id: Option<u32>,
    pub primary_group: String,
    pub group_type: Vec<String>,
    pub spns: Vec<String>,
    pub delegation: Vec<String>,
    pub delegate_to: Vec<String>,
    pub act_on_behalf: Vec<String>,
    pub description: String,
    pub host_name: String,
    pub operating_system: String,
    pub operating_system_version: String,
    pub created: String,
    pub changed: String,
    pub password_last_set: String,
    pub last_logon: String,
    pub last_logon_timestamp: String,
    pub bad_password_time: String,
    pub account_expiration: String,
    pub deletion_time: String,
    pub last_known_parent: String,
    pub member_of: Vec<String>,
    pub member_of_sid: Vec<String>,
    pub member_of_added: Vec<String>,
    pub removed_from: Vec<String>,
    pub removed_from_sid: Vec<String>,
    pub removed_from_added: Vec<String>,
    pub removed_from_time: Vec<String>,
    pub members: Vec<String>,
    pub member_sid: Vec<String>,
    pub partial_replica: bool,
    pub source_dc: String,
    pub source_file: String,
    pub problems: Vec<String>,
}

impl Record {
    /// The CSV cells: lists joined with `|` (no account or group name can hold one).
    pub fn cells(&self) -> Vec<String> {
        let list = |v: &[String]| v.join("|");
        let number = |n: Option<i64>| n.map(|n| n.to_string()).unwrap_or_default();
        let flag = |b: bool| b.to_string();
        vec![
            self.domain.clone(),
            self.account_name.clone(),
            self.upn.clone(),
            self.object_type.clone(),
            self.object_class.clone(),
            self.sid.clone(),
            number(self.rid.map(i64::from)),
            self.dn.clone(),
            self.guid.clone(),
            flag(self.deleted),
            self.enabled.map(flag).unwrap_or_default(),
            list(&self.uac_flags),
            number(self.uac.map(i64::from)),
            number(self.admin_count),
            number(self.primary_group_id.map(i64::from)),
            self.primary_group.clone(),
            list(&self.group_type),
            list(&self.spns),
            list(&self.delegation),
            list(&self.delegate_to),
            list(&self.act_on_behalf),
            self.description.clone(),
            self.host_name.clone(),
            self.operating_system.clone(),
            self.operating_system_version.clone(),
            self.created.clone(),
            self.changed.clone(),
            self.password_last_set.clone(),
            self.last_logon.clone(),
            self.last_logon_timestamp.clone(),
            self.bad_password_time.clone(),
            self.account_expiration.clone(),
            self.deletion_time.clone(),
            self.last_known_parent.clone(),
            list(&self.member_of),
            list(&self.member_of_sid),
            list(&self.member_of_added),
            list(&self.removed_from),
            list(&self.removed_from_sid),
            list(&self.removed_from_added),
            list(&self.removed_from_time),
            list(&self.members),
            list(&self.member_sid),
            flag(self.partial_replica),
            self.source_dc.clone(),
            self.source_file.clone(),
            self.problems.join("; "),
        ]
    }

    /// The JSON object: lists as arrays, numbers and flags as such, empty values as null.
    pub fn json(&self) -> Json {
        let text = |s: &str| {
            if s.is_empty() { Json::Null } else { json!(s) }
        };
        let mut map = Map::new();
        let mut put = |key: &str, value: Json| {
            map.insert(key.to_owned(), value);
        };
        put("Domain", text(&self.domain));
        put("AccountName", text(&self.account_name));
        put("UserPrincipalName", text(&self.upn));
        put("ObjectType", text(&self.object_type));
        put("ObjectClass", text(&self.object_class));
        put("SID", text(&self.sid));
        put("RID", json!(self.rid));
        put("DistinguishedName", text(&self.dn));
        put("ObjectGUID", text(&self.guid));
        put("Deleted", json!(self.deleted));
        put("Enabled", json!(self.enabled));
        put("UserAccountControlFlags", json!(self.uac_flags));
        put("UserAccountControl", json!(self.uac));
        put("AdminCount", json!(self.admin_count));
        put("PrimaryGroupID", json!(self.primary_group_id));
        put("PrimaryGroup", text(&self.primary_group));
        put("GroupType", json!(self.group_type));
        put("ServicePrincipalNames", json!(self.spns));
        put("Delegation", json!(self.delegation));
        put("AllowedToDelegateTo", json!(self.delegate_to));
        put("AllowedToActOnBehalfOf", json!(self.act_on_behalf));
        put("Description", text(&self.description));
        put("HostName", text(&self.host_name));
        put("OperatingSystem", text(&self.operating_system));
        put(
            "OperatingSystemVersion",
            text(&self.operating_system_version),
        );
        put("Created", text(&self.created));
        put("Changed", text(&self.changed));
        put("PasswordLastSet", text(&self.password_last_set));
        put("LastLogon", text(&self.last_logon));
        put("LastLogonTimestamp", text(&self.last_logon_timestamp));
        put("BadPasswordTime", text(&self.bad_password_time));
        put("AccountExpiration", text(&self.account_expiration));
        put("DeletionTime", text(&self.deletion_time));
        put("LastKnownParent", text(&self.last_known_parent));
        put("MemberOf", json!(self.member_of));
        put("MemberOfSID", json!(self.member_of_sid));
        put("MemberOfAddedTime", json!(self.member_of_added));
        put("RemovedFrom", json!(self.removed_from));
        put("RemovedFromSID", json!(self.removed_from_sid));
        put("RemovedFromAddedTime", json!(self.removed_from_added));
        put("RemovedFromTime", json!(self.removed_from_time));
        put("Members", json!(self.members));
        put("MemberSID", json!(self.member_sid));
        put("PartialReplica", json!(self.partial_replica));
        put("SourceDC", text(&self.source_dc));
        put("SourceFile", text(&self.source_file));
        put("Problems", json!(self.problems));
        Json::Object(map)
    }
}

/// A value of `member` as one of the principal's memberships.
struct Membership {
    name: String,
    sid: String,
    added: String,
    removed: Option<String>,
}

/// Memberships by group or member object: what [`records`] lists.
#[derive(Default)]
pub struct Memberships {
    of: HashMap<u32, Vec<Membership>>,
    members: HashMap<u32, Vec<(String, String)>>,
    /// Values of objects the database doesn't hold.
    pub dangling: usize,
    pub active: usize,
    pub removed: usize,
    pub deactivated: usize,
}

impl Memberships {
    /// Sort the values of `member` by member and by group. A value in effect is a membership;
    /// a removed one (still kept for linked value replication) or a deactivated one is a former
    /// membership. Its times are those of its replication metadata: when it was added, last
    /// added and removed.
    pub fn new(dir: &Directory) -> Self {
        let mut m = Memberships::default();
        for link in &dir.members {
            let (Some(&group), Some(&member)) =
                (dir.by_dnt.get(&link.link), dir.by_dnt.get(&link.backlink))
            else {
                m.dangling += 1;
                continue;
            };
            let meta = link.meta.as_ref().and_then(|r| r.as_ref().ok());
            let group_object = dir.object(group);
            let entry = if link.active() {
                m.active += 1;
                let member_object = dir.object(member);
                m.members.entry(group).or_default().push((
                    dir.name(member),
                    member_object.sid.clone().unwrap_or_default(),
                ));
                Membership {
                    name: dir.name(group),
                    sid: group_object.sid.clone().unwrap_or_default(),
                    added: meta.and_then(|m| dstime(m.changed)).unwrap_or_default(),
                    removed: None,
                }
            } else {
                if link.removed.is_some() {
                    m.removed += 1;
                } else {
                    m.deactivated += 1;
                }
                Membership {
                    name: dir.name(group),
                    sid: group_object.sid.clone().unwrap_or_default(),
                    added: meta.and_then(|m| dstime(m.created)).unwrap_or_default(),
                    removed: Some(link.removed.and_then(dstime).unwrap_or_default()),
                }
            };
            m.of.entry(member).or_default().push(entry);
        }
        let key = |name: &str, sid: &str| (name.to_lowercase(), sid.to_owned());
        for list in m.of.values_mut() {
            list.sort_by_key(|e| key(&e.name, &e.sid));
        }
        for list in m.members.values_mut() {
            list.sort_by_key(|(name, sid)| key(name, sid));
        }
        m
    }
}

/// Format one principal at a time so the export never retains a second copy of
/// every group, member list and account in a large domain.
pub(super) fn record(
    dir: &Directory,
    memberships: &Memberships,
    p: &Principal,
    source_file: &str,
) -> Record {
    let object = dir.object(p.object);
    let kind = p.kind.unwrap_or(Kind::User);
    let sid = object.sid.clone().unwrap_or_default();
    let domain = dir.domain_of(p.object);
    let mut problems = p.problems.clone();
    let uac = if kind.is_account() { p.uac } else { None };
    let mut delegation = Vec::new();
    if let Some(uac) = uac {
        if uac & UAC_TRUSTED_FOR_DELEGATION != 0 {
            delegation.push("unconstrained".to_owned());
        }
        if uac & UAC_TRUSTED_TO_AUTH_FOR_DELEGATION != 0 {
            delegation.push("protocol_transition".to_owned());
        }
    }
    if !p.delegate_to.is_empty() {
        delegation.push("constrained".to_owned());
    }
    let mut act_on_behalf = Vec::new();
    match &p.rbcd {
        Some(Rbcd::Allowed(sids)) => {
            delegation.push("resource_based".to_owned());
            act_on_behalf = sids
                .iter()
                .map(|s| match dir.sid_name(s) {
                    Some(name) => format!("{name} ({s})"),
                    None => s.clone(),
                })
                .collect();
        }
        Some(Rbcd::Unreadable(why)) => {
            delegation.push("resource_based".to_owned());
            problems.push(format!(
                "msDS-AllowedToActOnBehalfOfOtherIdentity could not be read: {why}"
            ));
        }
        None => {}
    }
    let rid = rid(&sid);
    let primary_group = p
        .primary_group
        .filter(|_| kind.is_account())
        .and_then(|id| {
            let (domain_sid, _) = sid.rsplit_once('-')?;
            dir.sid_name(&format!("{domain_sid}-{id}"))
        })
        .unwrap_or_default();
    let (mut member_of, mut member_of_sid, mut member_of_added) = (vec![], vec![], vec![]);
    let (mut removed_from, mut removed_from_sid) = (vec![], vec![]);
    let (mut removed_from_added, mut removed_from_time) = (vec![], vec![]);
    for m in memberships.of.get(&p.object).into_iter().flatten() {
        match &m.removed {
            None => {
                member_of.push(m.name.clone());
                member_of_sid.push(m.sid.clone());
                member_of_added.push(m.added.clone());
            }
            Some(at) => {
                removed_from.push(m.name.clone());
                removed_from_sid.push(m.sid.clone());
                removed_from_added.push(m.added.clone());
                removed_from_time.push(at.clone());
            }
        }
    }
    let (members, member_sid) = memberships
        .members
        .get(&p.object)
        .map(|list| list.iter().cloned().unzip())
        .unwrap_or_default();
    let account = |v: Option<i64>| {
        if kind.is_account() {
            v.and_then(large_integer_time).unwrap_or_default()
        } else {
            String::new()
        }
    };
    Record {
        domain: domain.map(|d| d.dns_name.clone()).unwrap_or_default(),
        account_name: p.sam.clone().unwrap_or_default(),
        upn: p.upn.clone().unwrap_or_default(),
        object_type: kind.label().to_owned(),
        object_class: p.class.clone(),
        sid,
        rid,
        dn: dir.dn(p.object),
        guid: p.guid.clone().unwrap_or_default(),
        deleted: object.deleted,
        enabled: uac.map(|u| u & UAC_DISABLED == 0),
        uac_flags: uac.map(uac_names).unwrap_or_default(),
        uac,
        admin_count: p.admin_count,
        primary_group_id: p.primary_group.filter(|_| kind.is_account()),
        primary_group,
        group_type: p.group_type.map(group_type_names).unwrap_or_default(),
        spns: p.spns.clone(),
        delegation,
        delegate_to: p.delegate_to.clone(),
        act_on_behalf,
        description: p.description.join("|"),
        host_name: p.dns_host_name.clone().unwrap_or_default(),
        operating_system: p.operating_system.clone().unwrap_or_default(),
        operating_system_version: p.operating_system_version.clone().unwrap_or_default(),
        created: p.created.and_then(dstime).unwrap_or_default(),
        changed: p.changed.and_then(dstime).unwrap_or_default(),
        password_last_set: account(p.pwd_last_set),
        last_logon: account(p.last_logon),
        last_logon_timestamp: account(p.last_logon_timestamp),
        bad_password_time: account(p.bad_password_time),
        account_expiration: account(p.account_expires),
        deletion_time: p.deleted_at.and_then(dstime).unwrap_or_default(),
        last_known_parent: p
            .last_known_parent
            .and_then(|d| dir.by_dnt.get(&d))
            .map(|&o| dir.dn(o))
            .unwrap_or_default(),
        member_of,
        member_of_sid,
        member_of_added,
        removed_from,
        removed_from_sid,
        removed_from_added,
        removed_from_time,
        members,
        member_sid,
        partial_replica: domain.is_some_and(|d| d.partial),
        source_dc: dir.dc.clone().unwrap_or_default(),
        source_file: source_file.to_owned(),
        problems,
    }
}

/// The relative identifier: the last subauthority of a SID with two or more.
pub fn rid(sid: &str) -> Option<u32> {
    let parts: Vec<&str> = sid.split('-').collect();
    // S, 1, authority, then at least two subauthorities
    if parts.len() < 5 || parts[0] != "S" {
        return None;
    }
    parts.last()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::super::db::{Link, LinkMeta};
    use super::super::principals::{Domain, Object};
    use super::*;

    #[test]
    fn headers_survive_the_json_normalizer() {
        for header in HEADER {
            assert_eq!(crate::output_schema::name(header), *header);
        }
        let record = Record::default();
        assert_eq!(record.cells().len(), HEADER.len());
        let json = record.json();
        let keys: Vec<&String> = json.as_object().unwrap().keys().collect();
        assert_eq!(keys, HEADER);
    }

    #[test]
    fn relative_identifiers() {
        assert_eq!(rid("S-1-5-21-1-2-3-1105"), Some(1105));
        assert_eq!(rid("S-1-5-32-544"), Some(544));
        assert_eq!(rid("S-1-5-17"), None);
        assert_eq!(rid(""), None);
    }

    const DOMAIN: &str = "S-1-5-21-1-2-3";

    /// example.test with a gMSA, a group, a user, a computer whose RBCD allows the gMSA, the
    /// domain's Domain Users group and the memberships between them.
    fn directory() -> Directory {
        let mut dir = Directory::default();
        let mut object = |rdn_type: &str, rdn: &str, parent: Option<u32>, sid: Option<String>| {
            let index = dir.objects.len() as u32;
            dir.objects.push(Object {
                dnt: 100 + index,
                parent,
                rdn: rdn.into(),
                rdn_type: rdn_type.into(),
                sid,
                domain: Some(0),
                ..Object::default()
            });
            dir.by_dnt.insert(100 + index, index);
            index
        };
        let root = object("DC", "test", None, None);
        let head = object("DC", "example", Some(root), None);
        let users = object("CN", "Users", Some(head), None);
        let gmsa = object("CN", "svc_web", Some(users), Some(format!("{DOMAIN}-1105")));
        let group = object(
            "CN",
            "Web, Admins",
            Some(users),
            Some(format!("{DOMAIN}-1106")),
        );
        let alice = object("CN", "Alice", Some(users), Some(format!("{DOMAIN}-1107")));
        let web = object("CN", "WEB01", Some(users), Some(format!("{DOMAIN}-1108")));
        let domain_users = object(
            "CN",
            "Domain Users",
            Some(users),
            Some(format!("{DOMAIN}-513")),
        );
        dir.objects[root as usize].domain = None;
        dir.domains.push(Domain {
            dns_name: "example.test".into(),
            netbios: Some("EXAMPLE".into()),
            partial: false,
        });
        let principals = [
            (gmsa, Kind::GroupManagedServiceAccount, "svc_web$"),
            (group, Kind::Group, "Web Admins"),
            (alice, Kind::User, "alice"),
            (web, Kind::Computer, "WEB01$"),
            (domain_users, Kind::Group, "Domain Users"),
        ];
        for (object, kind, sam) in principals {
            let index = dir.principals.len() as u32;
            dir.objects[object as usize].principal = Some(index);
            let sid = dir.objects[object as usize].sid.clone().unwrap();
            dir.by_sid.entry(sid).or_default().push(index);
            dir.principals.push(Principal {
                object,
                kind: Some(kind),
                class: "user".into(),
                sam: Some(sam.into()),
                created: Some(13_440_502_800),
                ..Principal::default()
            });
        }
        let p = &mut dir.principals[0];
        p.class = "msDS-GroupManagedServiceAccount".into();
        p.uac = Some(0x100_1000);
        p.primary_group = Some(515);
        p.spns = vec!["HTTP/web01.example.test".into()];
        p.delegate_to = vec!["cifs/fs01.example.test".into()];
        p.pwd_last_set = Some(134_405_928_000_000_000);
        p.last_logon = Some(0);
        p.account_expires = Some(134_432_352_000_000_000);
        let p = &mut dir.principals[1];
        p.group_type = Some(-2_147_483_646);
        // a group's LargeInteger times are not account times
        p.pwd_last_set = Some(134_405_928_000_000_000);
        let p = &mut dir.principals[2];
        p.uac = Some(0x1_0202);
        p.primary_group = Some(513);
        p.account_expires = Some(i64::MAX);
        p.bad_password_time = Some(0);
        p.description = vec!["first".into(), "second".into()];
        let p = &mut dir.principals[3];
        p.uac = Some(0x1000);
        p.rbcd = Some(Rbcd::Allowed(vec![
            format!("{DOMAIN}-1105"),
            "S-1-5-21-9-9-9-1234".into(),
            "S-1-5-11".into(),
        ]));
        let meta = |created: i64, version: u32, changed: i64| {
            Some(Ok(LinkMeta {
                created,
                version,
                changed,
                ..LinkMeta::default()
            }))
        };
        let (g, a, s, d) = (104, 105, 103, 107);
        dir.members = vec![
            // alice: added once
            Link {
                link: g,
                backlink: a,
                base: 1,
                meta: meta(13_440_592_800, 1, 13_440_592_800),
                ..Link::default()
            },
            // the gMSA: added, removed, added again, so in effect since the second add
            Link {
                link: g,
                backlink: s,
                base: 1,
                meta: meta(13_440_502_800, 3, 13_440_759_300),
                ..Link::default()
            },
            // alice was in Domain Users explicitly until it was removed
            Link {
                link: d,
                backlink: a,
                base: 1,
                removed: Some(13_440_684_600),
                meta: meta(13_440_502_800, 2, 13_440_684_600),
                ..Link::default()
            },
            // WEB01: deactivated (its value is kept, without a removal time), no metadata
            Link {
                link: g,
                backlink: 106,
                base: 1,
                deactivated: Some(1),
                ..Link::default()
            },
            // a value of an object the database doesn't hold
            Link {
                link: g,
                backlink: 999,
                base: 1,
                ..Link::default()
            },
        ];
        dir.dc = Some("DC01".into());
        dir
    }

    #[test]
    fn records_of_a_synthetic_directory() {
        let dir = directory();
        let memberships = Memberships::new(&dir);
        assert_eq!(
            (
                memberships.active,
                memberships.removed,
                memberships.deactivated,
                memberships.dangling
            ),
            (2, 1, 1, 1)
        );
        let records: Vec<_> = dir
            .principals
            .iter()
            .map(|p| record(&dir, &memberships, p, "Windows/NTDS/ntds.dit"))
            .collect();
        let [gmsa, group, alice, web, _] = records.as_slice() else {
            panic!("{records:?}");
        };

        assert_eq!(gmsa.object_type, "Group managed service account");
        assert_eq!(gmsa.object_class, "msDS-GroupManagedServiceAccount");
        assert_eq!(gmsa.domain, "example.test");
        assert_eq!(gmsa.dn, "CN=svc_web,CN=Users,DC=example,DC=test");
        assert_eq!(gmsa.rid, Some(1105));
        assert_eq!(gmsa.enabled, Some(true));
        assert_eq!(
            gmsa.uac_flags,
            [
                "workstation_trust_account",
                "trusted_to_auth_for_delegation"
            ]
        );
        assert_eq!(gmsa.delegation, ["protocol_transition", "constrained"]);
        assert_eq!(gmsa.delegate_to, ["cifs/fs01.example.test"]);
        // the primary group isn't in the directory: no name
        assert_eq!(gmsa.primary_group_id, Some(515));
        assert_eq!(gmsa.primary_group, "");
        assert_eq!(gmsa.password_last_set, "2026-12-01T10:00:00Z");
        assert_eq!(gmsa.last_logon, "");
        // a real expiry date is kept
        assert_eq!(gmsa.account_expiration, "2027-01-01T00:00:00Z");
        assert_eq!(gmsa.created, "2026-11-30T09:00:00Z");
        assert_eq!(gmsa.member_of, ["EXAMPLE\\Web Admins"]);
        assert_eq!(gmsa.member_of_sid, [format!("{DOMAIN}-1106")]);
        assert_eq!(gmsa.member_of_added, ["2026-12-03T08:15:00Z"]);
        assert_eq!(gmsa.source_dc, "DC01");
        assert_eq!(gmsa.source_file, "Windows/NTDS/ntds.dit");

        assert_eq!(group.object_type, "Group");
        assert_eq!(group.dn, "CN=Web\\, Admins,CN=Users,DC=example,DC=test");
        assert_eq!(group.group_type, ["global", "security"]);
        assert_eq!(group.enabled, None);
        assert_eq!(group.uac, None);
        assert_eq!(group.password_last_set, "");
        assert_eq!(group.members, ["EXAMPLE\\alice", "EXAMPLE\\svc_web$"]);
        assert_eq!(
            group.member_sid,
            [format!("{DOMAIN}-1107"), format!("{DOMAIN}-1105")]
        );

        assert_eq!(alice.enabled, Some(false));
        assert_eq!(alice.primary_group, "EXAMPLE\\Domain Users");
        // "never expires" and "never" stay empty
        assert_eq!(alice.account_expiration, "");
        assert_eq!(alice.bad_password_time, "");
        assert_eq!(alice.description, "first|second");
        assert_eq!(alice.member_of, ["EXAMPLE\\Web Admins"]);
        assert_eq!(alice.member_of_added, ["2026-12-01T10:00:00Z"]);
        assert_eq!(alice.removed_from, ["EXAMPLE\\Domain Users"]);
        assert_eq!(alice.removed_from_sid, [format!("{DOMAIN}-513")]);
        assert_eq!(alice.removed_from_added, ["2026-11-30T09:00:00Z"]);
        assert_eq!(alice.removed_from_time, ["2026-12-02T11:30:00Z"]);

        assert_eq!(web.delegation, ["resource_based"]);
        assert_eq!(
            web.act_on_behalf,
            [
                format!("EXAMPLE\\svc_web$ ({DOMAIN}-1105)"),
                "S-1-5-21-9-9-9-1234".into(),
                "NT AUTHORITY\\Authenticated Users (S-1-5-11)".into(),
            ]
        );
        assert_eq!(web.removed_from, ["EXAMPLE\\Web Admins"]);
        assert_eq!(web.removed_from_time, [""]);
        assert_eq!(web.removed_from_added, [""]);
        assert!(web.problems.is_empty());

        // CSV: lists joined with |, flags as true/false
        let cells = alice.cells();
        let at = |name: &str| HEADER.iter().position(|h| *h == name).unwrap();
        assert_eq!(cells[at("Enabled")], "false");
        assert_eq!(
            cells[at("UserAccountControlFlags")],
            "disabled|normal_account|dont_expire_password"
        );
        assert_eq!(cells[at("AccountExpiration")], "");
        let json = alice.json();
        assert_eq!(json["Enabled"], false);
        assert!(json["AccountExpiration"].is_null());
        assert_eq!(json["RemovedFromTime"][0], "2026-12-02T11:30:00Z");
    }

    #[test]
    fn unreadable_delegation_descriptors_are_problems() {
        let mut dir = directory();
        dir.principals[3].rbcd = Some(Rbcd::Unreadable("truncated DACL".into()));
        let memberships = Memberships::new(&dir);
        let records: Vec<_> = dir
            .principals
            .iter()
            .map(|p| record(&dir, &memberships, p, "ntds.dit"))
            .collect();
        assert_eq!(records[3].delegation, ["resource_based"]);
        assert!(records[3].act_on_behalf.is_empty());
        assert_eq!(
            records[3].problems,
            ["msDS-AllowedToActOnBehalfOfOtherIdentity could not be read: truncated DACL"]
        );
    }
}
