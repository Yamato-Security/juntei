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

//! The security principals of a domain controller's database: users, computers, groups, managed
//! service accounts, trust accounts and foreign security principals, deleted ones included, with
//! their group memberships from `link_table`.
//!
//! Only the attributes of [`ATTRIBUTES`] are mapped. The secret attributes (password hashes and
//! their history, Kerberos keys, trust passwords, LSA secrets, the PEK, LAPS and BitLocker
//! passwords) are never among them, and [`super::db`] clears their values from every row.

use super::db::{
    self, CrossRef, Datatable, Link, bytes, domain_contexts, int, replication_metadata, text, texts,
};
use ese::{Database, Row};
use std::collections::{HashMap, HashSet};

/// The attributes read, with the base schema's ATTRTYP as a fallback when the schema doesn't
/// name them.
pub const ATTRIBUTES: &[(&str, u32)] = &[
    ("objectGUID", 589_826),
    ("objectSid", 589_970),
    ("lastKnownParent", 590_605),
    ("whenCreated", 131_074),
    ("whenChanged", 131_075),
    ("replPropertyMetaData", 589_827),
    ("sAMAccountName", 590_045),
    ("userPrincipalName", 590_480),
    ("description", 13),
    ("userAccountControl", 589_832),
    ("primaryGroupID", 589_922),
    ("adminCount", 589_974),
    ("groupType", 590_574),
    ("servicePrincipalName", 590_595),
    ("msDS-AllowedToDelegateTo", 591_611),
    ("msDS-AllowedToActOnBehalfOfOtherIdentity", 592_006),
    ("operatingSystem", 590_187),
    ("operatingSystemVersion", 590_188),
    ("dNSHostName", 590_443),
    ("pwdLastSet", 589_920),
    ("lastLogon", 589_876),
    ("lastLogonTimestamp", 591_520),
    ("badPasswordTime", 589_873),
    ("accountExpires", 589_983),
    ("nCName", 131_088),
    ("dnsRoot", 589_852),
    ("nETBIOSName", 589_911),
    ("systemFlags", 590_199),
];

/// `member`, with the base schema's link ID.
const MEMBER_LINK: (&str, u32) = ("member", 2);
/// isDeleted, whose replication metadata entry dates the deletion.
const IS_DELETED: (&str, u32) = ("isDeleted", 131_120);

/// `userAccountControl` bits ([MS-ADTS] 2.2.16), named as `parse-registry sam` names the SAM's.
pub const UAC_FLAGS: &[(u32, &str)] = &[
    (0x0000_0001, "script"),
    (0x0000_0002, "disabled"),
    (0x0000_0008, "home_directory_required"),
    (0x0000_0010, "locked_out"),
    (0x0000_0020, "password_not_required"),
    (0x0000_0040, "password_cant_change"),
    (0x0000_0080, "encrypted_text_password_allowed"),
    (0x0000_0100, "temporary_duplicate_account"),
    (0x0000_0200, "normal_account"),
    (0x0000_0800, "interdomain_trust_account"),
    (0x0000_1000, "workstation_trust_account"),
    (0x0000_2000, "server_trust_account"),
    (0x0001_0000, "dont_expire_password"),
    (0x0002_0000, "mns_logon_account"),
    (0x0004_0000, "smartcard_required"),
    (0x0008_0000, "trusted_for_delegation"),
    (0x0010_0000, "not_delegated"),
    (0x0020_0000, "use_des_key_only"),
    (0x0040_0000, "dont_require_preauth"),
    (0x0080_0000, "password_expired"),
    (0x0100_0000, "trusted_to_auth_for_delegation"),
    (0x0200_0000, "no_auth_data_required"),
    (0x0400_0000, "partial_secrets_account"),
    (0x0800_0000, "use_aes_keys"),
];

pub const UAC_DISABLED: u32 = 0x2;
pub const UAC_INTERDOMAIN_TRUST: u32 = 0x800;
pub const UAC_SERVER_TRUST: u32 = 0x2000;
pub const UAC_TRUSTED_FOR_DELEGATION: u32 = 0x8_0000;
pub const UAC_TRUSTED_TO_AUTH_FOR_DELEGATION: u32 = 0x100_0000;
pub const UAC_PARTIAL_SECRETS: u32 = 0x400_0000;

/// The names of the `userAccountControl` bits set in `uac`; a bit without a name as hex.
pub fn uac_names(uac: u32) -> Vec<String> {
    let mut names = Vec::new();
    let mut rest = uac;
    for (bit, name) in UAC_FLAGS {
        if uac & bit != 0 {
            names.push((*name).to_owned());
            rest &= !bit;
        }
    }
    for i in 0..32 {
        if rest & (1 << i) != 0 {
            names.push(format!("0x{:08X}", 1u32 << i));
        }
    }
    names
}

/// The parts of a `groupType` value: its scope, whether it is a security group, and the
/// builtin and application flags.
pub fn group_type_names(value: i64) -> Vec<String> {
    let v = value as u32;
    let mut names = Vec::new();
    for (bit, name) in [
        (0x1, "builtin"),
        (0x2, "global"),
        (0x4, "domain_local"),
        (0x8, "universal"),
        (0x10, "app_basic"),
        (0x20, "app_query"),
    ] {
        if v & bit != 0 {
            names.push(name.to_owned());
        }
    }
    names.push(if v & 0x8000_0000 != 0 {
        "security".to_owned()
    } else {
        "distribution".to_owned()
    });
    names
}

/// What a principal is, from its classes and, for accounts, `userAccountControl`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    User,
    Computer,
    DomainController,
    ReadOnlyDomainController,
    ManagedServiceAccount,
    GroupManagedServiceAccount,
    DelegatedManagedServiceAccount,
    TrustAccount,
    Group,
    ForeignSecurityPrincipal,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::User => "User",
            Kind::Computer => "Computer",
            Kind::DomainController => "Domain controller",
            Kind::ReadOnlyDomainController => "Read-only domain controller",
            Kind::ManagedServiceAccount => "Managed service account",
            Kind::GroupManagedServiceAccount => "Group managed service account",
            Kind::DelegatedManagedServiceAccount => "Delegated managed service account",
            Kind::TrustAccount => "Trust account",
            Kind::Group => "Group",
            Kind::ForeignSecurityPrincipal => "Foreign security principal",
        }
    }

    /// The label in a count: `3 trust accounts`.
    pub fn count(self, n: usize) -> String {
        let label = self.label().to_lowercase();
        if n == 1 {
            format!("1 {label}")
        } else {
            format!("{} {label}s", crate::util::fmt_num(n))
        }
    }

    /// The kind of an object of these classes, `None` for one that isn't a security principal.
    /// The managed service accounts derive from `computer`, so they are told apart first.
    pub fn of(classes: &[String], uac: Option<u32>) -> Option<Kind> {
        let has = |c: &str| classes.iter().any(|x| x == c);
        let uac = uac.unwrap_or(0);
        Some(if has("msDS-DelegatedManagedServiceAccount") {
            Kind::DelegatedManagedServiceAccount
        } else if has("msDS-GroupManagedServiceAccount") {
            Kind::GroupManagedServiceAccount
        } else if has("msDS-ManagedServiceAccount") {
            Kind::ManagedServiceAccount
        } else if has("computer") {
            if uac & UAC_SERVER_TRUST != 0 {
                Kind::DomainController
            } else if uac & UAC_PARTIAL_SECRETS != 0 {
                Kind::ReadOnlyDomainController
            } else {
                Kind::Computer
            }
        } else if has("user") {
            if uac & UAC_INTERDOMAIN_TRUST != 0 {
                Kind::TrustAccount
            } else {
                Kind::User
            }
        } else if has("group") {
            Kind::Group
        } else if has("foreignSecurityPrincipal") {
            Kind::ForeignSecurityPrincipal
        } else {
            return None;
        })
    }

    /// An account that logs on (has `userAccountControl`, a password and logon times).
    pub fn is_account(self) -> bool {
        !matches!(self, Kind::Group | Kind::ForeignSecurityPrincipal)
    }
}

/// An object of the tree: every row, phantoms included, for names and memberships.
#[derive(Clone, Debug, Default)]
pub struct Object {
    pub dnt: u32,
    pub parent: Option<u32>,
    pub rdn: String,
    pub rdn_type: String,
    pub phantom: bool,
    pub deleted: bool,
    pub sid: Option<String>,
    /// Index into [`Directory::domains`] of the domain naming context holding the object.
    pub domain: Option<u32>,
    /// Index into [`Directory::principals`].
    pub principal: Option<u32>,
}

/// `msDS-AllowedToActOnBehalfOfOtherIdentity`, as far as it could be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Rbcd {
    /// Direct control-access grants in DACL order. Group membership is not evaluated.
    Allowed(Vec<String>),
    /// Set, but its security descriptor couldn't be read (why).
    Unreadable(String),
}

/// A security principal's attributes. Times are as stored: DSTIME seconds (`created`, `changed`,
/// `deleted_at`) or FILETIME ticks (the LargeInteger times).
#[derive(Clone, Debug, Default)]
pub struct Principal {
    /// Index into [`Directory::objects`].
    pub object: u32,
    pub kind: Option<Kind>,
    /// The structural class (`user`, `computer`, `group`, …).
    pub class: String,
    pub guid: Option<String>,
    pub sam: Option<String>,
    pub upn: Option<String>,
    pub description: Vec<String>,
    pub uac: Option<u32>,
    pub primary_group: Option<u32>,
    pub admin_count: Option<i64>,
    pub group_type: Option<i64>,
    pub spns: Vec<String>,
    pub delegate_to: Vec<String>,
    pub rbcd: Option<Rbcd>,
    pub operating_system: Option<String>,
    pub operating_system_version: Option<String>,
    pub dns_host_name: Option<String>,
    pub created: Option<i64>,
    pub changed: Option<i64>,
    pub pwd_last_set: Option<i64>,
    pub last_logon: Option<i64>,
    pub last_logon_timestamp: Option<i64>,
    pub bad_password_time: Option<i64>,
    pub account_expires: Option<i64>,
    /// When isDeleted was set (its replication metadata), for a deleted object.
    pub deleted_at: Option<i64>,
    /// The DNT of the container a deleted object was in.
    pub last_known_parent: Option<u32>,
    pub problems: Vec<String>,
}

/// A domain naming context of the database.
#[derive(Clone, Debug, Default)]
pub struct Domain {
    pub dns_name: String,
    pub netbios: Option<String>,
    /// A global catalog's read-only partial copy of another domain: only the attributes of the
    /// partial attribute set are there.
    pub partial: bool,
}

/// What a database holds, for the records.
#[derive(Default)]
pub struct Directory {
    pub objects: Vec<Object>,
    pub by_dnt: HashMap<u32, u32>,
    pub principals: Vec<Principal>,
    /// Principals by SID (several when a deleted and a live object share one).
    pub by_sid: HashMap<String, Vec<u32>>,
    pub domains: Vec<Domain>,
    /// The values of `member`, removed and deactivated ones included.
    pub members: Vec<Link>,
    /// The domain controller whose database this is: the server above its NTDS Settings.
    pub dc: Option<String>,
    pub phantoms: usize,
    pub problems: Vec<String>,
}

/// Why a database gave no principals.
#[derive(Debug, PartialEq, Eq)]
pub enum NotRead {
    /// An AD LDS (ADAM) instance's database: its schema has no sAMAccountName.
    AdLds,
    /// Not an Active Directory database (why).
    Other(String),
}

impl Directory {
    pub fn object(&self, index: u32) -> &Object {
        &self.objects[index as usize]
    }

    pub fn dn(&self, index: u32) -> String {
        db::dn(index, |i| {
            let o = self.objects.get(i as usize)?;
            Some((o.rdn_type.as_str(), o.rdn.as_str(), o.parent))
        })
    }

    pub fn domain_of(&self, object: u32) -> Option<&Domain> {
        self.object(object)
            .domain
            .and_then(|d| self.domains.get(d as usize))
    }

    /// The live principal holding `sid`, else a deleted one.
    pub fn by_sid(&self, sid: &str) -> Option<&Principal> {
        let found = self.by_sid.get(sid)?;
        found
            .iter()
            .map(|&p| &self.principals[p as usize])
            .find(|p| !self.object(p.object).deleted)
            .or_else(|| found.first().map(|&p| &self.principals[p as usize]))
    }

    /// An object's name as a member or group: `DOMAIN\account` for a domain account, `BUILTIN\…`
    /// for a builtin group, for a foreign security principal the name of the principal with its
    /// SID when the database holds one (a global catalog's copy of another domain) or its
    /// well-known name, else its RDN.
    pub fn name(&self, object: u32) -> String {
        let o = self.object(object);
        let sid = o.sid.as_deref().unwrap_or("");
        if let Some(p) = o.principal.map(|p| &self.principals[p as usize]) {
            if p.kind == Some(Kind::ForeignSecurityPrincipal) {
                if let Some(real) = self.by_sid.get(sid).into_iter().flatten().find(|&&i| {
                    self.principals[i as usize].kind != Some(Kind::ForeignSecurityPrincipal)
                }) {
                    return self.name(self.principals[*real as usize].object);
                }
            } else if let Some(sam) = &p.sam {
                if sid.starts_with("S-1-5-32-") {
                    return format!("BUILTIN\\{sam}");
                }
                if sid.starts_with("S-1-5-21-")
                    && let Some(netbios) = self.domain_of(object).and_then(|d| d.netbios.as_ref())
                {
                    return format!("{netbios}\\{sam}");
                }
                return sam.clone();
            }
        }
        if let Some(name) = well_known_name(sid) {
            return name.to_owned();
        }
        o.rdn.split('\n').next().unwrap_or(&o.rdn).to_owned()
    }

    /// The name of the principal holding `sid`, else its well-known name.
    pub fn sid_name(&self, sid: &str) -> Option<String> {
        if let Some(p) = self.by_sid(sid) {
            return Some(self.name(p.object));
        }
        well_known_name(sid).map(str::to_owned)
    }
}

/// The names of well-known SIDs, among them those every domain keeps as foreign security
/// principals ([MS-DTYP] 2.4.2.4), as Windows shows them.
pub fn well_known_name(sid: &str) -> Option<&'static str> {
    if let Some(name) = crate::security_descriptor::well_known_name(sid) {
        return Some(name);
    }
    Some(match sid {
        "S-1-2-1" => "CONSOLE LOGON",
        "S-1-5-1" => "NT AUTHORITY\\DIALUP",
        "S-1-5-2" => "NT AUTHORITY\\NETWORK",
        "S-1-5-3" => "NT AUTHORITY\\BATCH",
        "S-1-5-4" => "NT AUTHORITY\\INTERACTIVE",
        "S-1-5-6" => "NT AUTHORITY\\SERVICE",
        "S-1-5-8" => "NT AUTHORITY\\PROXY",
        "S-1-5-9" => "NT AUTHORITY\\ENTERPRISE DOMAIN CONTROLLERS",
        "S-1-5-10" => "NT AUTHORITY\\SELF",
        "S-1-5-12" => "NT AUTHORITY\\RESTRICTED",
        "S-1-5-13" => "NT AUTHORITY\\TERMINAL SERVER USER",
        "S-1-5-14" => "NT AUTHORITY\\REMOTE INTERACTIVE LOGON",
        "S-1-5-15" => "NT AUTHORITY\\This Organization",
        "S-1-5-17" => "NT AUTHORITY\\IUSR",
        "S-1-5-1000" => "NT AUTHORITY\\Other Organization",
        "S-1-5-64-10" => "NT AUTHORITY\\NTLM Authentication",
        "S-1-5-64-14" => "NT AUTHORITY\\SChannel Authentication",
        "S-1-5-64-21" => "NT AUTHORITY\\Digest Authentication",
        "S-1-18-1" => "Authentication authority asserted identity",
        "S-1-18-2" => "Service asserted identity",
        "S-1-18-3" => "Fresh public key identity",
        "S-1-18-4" => "Key trust identity",
        "S-1-18-5" => "Key property MFA",
        "S-1-18-6" => "Key property attestation",
        _ => return None,
    })
}

/// Read the principals of an opened database (its logs replayed or not).
///
/// # Errors
/// When it isn't an Active Directory Domain Services database.
pub fn read(db: &Database<'_>) -> Result<Directory, NotRead> {
    // the caller reports the dirty state with the header's times
    let mut problems: Vec<String> = db
        .problems
        .iter()
        .filter(|p| !p.starts_with("dirty shutdown"))
        .cloned()
        .collect();
    let table = Datatable::open(db, ATTRIBUTES, &mut problems).map_err(NotRead::Other)?;
    let schema = &table.schema;
    if !schema.attributes.is_empty() && !schema.attributes.contains_key("sAMAccountName") {
        return Err(NotRead::AdLds);
    }
    let attr = |name: &str| table.column(name);
    let is_deleted = schema
        .attributes
        .get(IS_DELETED.0)
        .copied()
        .unwrap_or(IS_DELETED.1);
    let mut dir = Directory::default();
    let mut ncdnts = Vec::new();
    let mut pdnts = Vec::new();
    let mut instance_types = Vec::new();
    let mut cross_refs = Vec::new();
    let mut rows = table.rows().map_err(NotRead::Other)?;
    for row in &mut rows {
        let Some(base) = table.base(&row) else {
            continue;
        };
        let index = dir.objects.len() as u32;
        let raw_sid = bytes(&row, attr("objectSid"));
        let sid = raw_sid.as_deref().and_then(db::ntds_sid);
        let mut object = Object {
            dnt: base.dnt,
            parent: None,
            rdn: base.rdn.clone(),
            rdn_type: base.rdn_type.clone(),
            phantom: base.phantom,
            deleted: base.deleted,
            sid: sid.clone(),
            domain: None,
            principal: None,
        };
        if base.phantom {
            dir.phantoms += 1;
        } else {
            if base.has("crossRef")
                && let Some(nc) = int(&row, attr("nCName"))
            {
                cross_refs.push(CrossRef {
                    nc: nc as u32,
                    dns_root: text(&row, attr("dnsRoot")),
                    netbios: text(&row, attr("nETBIOSName")),
                    system_flags: int(&row, attr("systemFlags")).unwrap_or(0),
                });
            }
            let uac = int(&row, attr("userAccountControl")).map(|v| v as u32);
            if let Some(kind) = Kind::of(&base.classes, uac) {
                let mut principal = principal(&row, &table, index, kind, uac, is_deleted, &base);
                if raw_sid.is_some() && sid.is_none() {
                    principal
                        .problems
                        .push("objectSid is not a valid SID".to_owned());
                }
                if let Some(sid) = &sid {
                    dir.by_sid
                        .entry(sid.clone())
                        .or_default()
                        .push(dir.principals.len() as u32);
                }
                object.principal = Some(dir.principals.len() as u32);
                dir.principals.push(principal);
            }
        }
        dir.by_dnt.insert(base.dnt, index);
        dir.objects.push(object);
        ncdnts.push(base.ncdnt);
        pdnts.push(base.pdnt);
        instance_types.push(base.instance_type);
    }
    problems.extend(rows.problems().iter().map(|p| format!("datatable: {p}")));
    drop(rows);

    // The tree.
    for (i, &pdnt) in pdnts.iter().enumerate() {
        if pdnt != 0 && pdnt != dir.objects[i].dnt {
            dir.objects[i].parent = dir.by_dnt.get(&pdnt).copied();
        }
    }

    // Read linked attributes once. The local DSA's full replica links distinguish an
    // RODC's own domain from the other domains of a global catalog.
    let member = schema.link_base(MEMBER_LINK.0, MEMBER_LINK.1);
    let links = db::directory_links(db, schema, &[member], &mut problems);
    let contexts = domain_contexts(&cross_refs, &links.full_replicas, |dnt| {
        let object = *dir.by_dnt.get(&dnt)?;
        (!dir.objects[object as usize].phantom).then(|| instance_types[object as usize])
    });
    let mut domain_of_nc: HashMap<u32, u32> = HashMap::new();
    for (cr, partial) in contexts {
        let object = dir.by_dnt[&cr.nc];
        domain_of_nc.insert(cr.nc, dir.domains.len() as u32);
        dir.domains.push(Domain {
            dns_name: cr
                .dns_root
                .clone()
                .unwrap_or_else(|| db::dn_to_dns(&dir.dn(object))),
            netbios: cr.netbios.clone(),
            partial,
        });
    }
    for (i, nc) in ncdnts.iter().enumerate() {
        let dnt = dir.objects[i].dnt;
        dir.objects[i].domain = domain_of_nc
            .get(&dnt)
            .or_else(|| nc.and_then(|nc| domain_of_nc.get(&nc)))
            .copied();
    }
    if dir.domains.iter().all(|d| d.partial) {
        problems.push(
            "No full domain naming context was identified: the local domain could not be confirmed"
                .into(),
        );
    }

    // Resource-based constrained delegation kept in sd_table.
    resolve_rbcd(db, &mut dir, &mut problems);

    // Group memberships.
    dir.members = links.values;

    // The domain controller: its NTDS Settings' server.
    dir.dc = links
        .own_dsa
        .and_then(|dsa| dir.by_dnt.get(&dsa))
        .and_then(|&dsa| dir.object(dsa).parent)
        .map(|server| dir.object(server).rdn.clone());
    dir.problems = problems;
    Ok(dir)
}

fn principal(
    row: &Row,
    table: &Datatable,
    object: u32,
    kind: Kind,
    uac: Option<u32>,
    is_deleted: u32,
    base: &db::Base,
) -> Principal {
    let attr = |name: &str| table.column(name);
    let mut problems = Vec::new();
    let deleted_at = if base.deleted {
        match bytes(row, attr("replPropertyMetaData")) {
            Some(b) => match replication_metadata(&b, &table.schema.names) {
                Ok(meta) => meta.iter().find(|m| m.attid == is_deleted).map(|m| m.time),
                Err(e) => {
                    problems.push(format!("replPropertyMetaData: {e}"));
                    None
                }
            },
            None => None,
        }
    } else {
        None
    };
    let rbcd = bytes(row, attr("msDS-AllowedToActOnBehalfOfOtherIdentity")).map(|raw| {
        if raw.len() == 8 {
            // an sd_id of sd_table, resolved after the pass
            Rbcd::Unreadable(format!(
                "sd_id {}",
                i64::from_le_bytes(raw[..8].try_into().unwrap_or([0; 8]))
            ))
        } else {
            rbcd_from(&raw)
        }
    });
    Principal {
        object,
        kind: Some(kind),
        class: base.classes.first().cloned().unwrap_or_default(),
        guid: bytes(row, attr("objectGUID")).and_then(|b| db::guid_text(&b)),
        sam: text(row, attr("sAMAccountName")),
        upn: text(row, attr("userPrincipalName")),
        description: texts(row, attr("description")),
        uac,
        primary_group: int(row, attr("primaryGroupID")).map(|v| v as u32),
        admin_count: int(row, attr("adminCount")),
        group_type: int(row, attr("groupType")),
        spns: texts(row, attr("servicePrincipalName")),
        delegate_to: texts(row, attr("msDS-AllowedToDelegateTo")),
        rbcd,
        operating_system: text(row, attr("operatingSystem")),
        operating_system_version: text(row, attr("operatingSystemVersion")),
        dns_host_name: text(row, attr("dNSHostName")),
        created: int(row, attr("whenCreated")),
        changed: int(row, attr("whenChanged")),
        pwd_last_set: int(row, attr("pwdLastSet")),
        last_logon: int(row, attr("lastLogon")),
        last_logon_timestamp: int(row, attr("lastLogonTimestamp")),
        bad_password_time: int(row, attr("badPasswordTime")),
        account_expires: int(row, attr("accountExpires")),
        deleted_at,
        last_known_parent: int(row, attr("lastKnownParent")).map(|d| d as u32),
        problems,
    }
}

/// Direct candidates from the RBCD DACL. The KDC checks DS control access, not just
/// the presence of an allow ACE (MS-SFU 3.2.5.2.3 and Samba source4/kdc/pac-glue.c).
/// No access token is available here to resolve group grants or group denials.
pub fn rbcd_from(sd: &[u8]) -> Rbcd {
    use crate::security_descriptor::{ParsedAcl, parse};
    const INHERIT_ONLY: u8 = 0x08;
    const CONTROL_ACCESS: u32 = 0x100;
    const GENERIC_ALL: u32 = 0x1000_0000;
    match parse(sd) {
        Ok(parsed) => match parsed.dacl {
            ParsedAcl::Entries(entries) => {
                let mut allowed = Vec::new();
                let mut decided = HashSet::new();
                for ace in entries {
                    // A GUID-scoped ACE does not grant the general control-access right.
                    if !matches!(ace.kind, 0 | 1 | 5 | 6)
                        || ace.flags & INHERIT_ONLY != 0
                        || ace.object.is_some()
                        || ace.mask.unwrap_or(0) & (CONTROL_ACCESS | GENERIC_ALL) == 0
                    {
                        continue;
                    }
                    let Some(sid) = ace.sid else { continue };
                    let deny = matches!(ace.kind, 1 | 6);
                    // Access checks stop at the first decision for the requested right.
                    if deny && sid == "S-1-1-0" {
                        break;
                    }
                    if decided.insert(sid.clone()) && !deny {
                        allowed.push(sid);
                    }
                }
                Rbcd::Allowed(allowed)
            }
            ParsedAcl::Absent | ParsedAcl::Null => {
                Rbcd::Unreadable("the security descriptor has no DACL".into())
            }
        },
        Err(e) => Rbcd::Unreadable(e),
    }
}

/// An 8-byte `msDS-AllowedToActOnBehalfOfOtherIdentity` is a reference to `sd_table`, as
/// `nTSecurityDescriptor` is.
fn resolve_rbcd(db: &Database, dir: &mut Directory, problems: &mut Vec<String>) {
    let mut wanted: HashMap<i64, Vec<usize>> = HashMap::new();
    for (i, p) in dir.principals.iter().enumerate() {
        if let Some(Rbcd::Unreadable(why)) = &p.rbcd
            && let Some(id) = why.strip_prefix("sd_id ").and_then(|n| n.parse().ok())
        {
            wanted.entry(id).or_default().push(i);
        }
    }
    if wanted.is_empty() {
        return;
    }
    if let Some(sd_table) = db.table("sd_table") {
        let (id_col, value_col) = (
            sd_table.column_index("sd_id"),
            sd_table.column_index("sd_value"),
        );
        if let Ok(mut rows) = db.rows("sd_table") {
            for row in &mut rows {
                let Some(id) = int(&row, id_col) else {
                    continue;
                };
                if let Some(principals) = wanted.remove(&id) {
                    let rbcd = bytes(&row, value_col).map_or_else(
                        || Rbcd::Unreadable("empty sd_value".into()),
                        |b| rbcd_from(&b),
                    );
                    for p in principals {
                        dir.principals[p].rbcd = Some(rbcd.clone());
                    }
                }
            }
            problems.extend(rows.problems().iter().map(|p| format!("sd_table: {p}")));
        }
    }
    for (id, principals) in wanted {
        for p in principals {
            dir.principals[p].rbcd = Some(Rbcd::Unreadable(format!(
                "security descriptor {id} is not in sd_table"
            )));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn account_flags_are_named_and_unknown_bits_kept() {
        assert_eq!(
            uac_names(0x1_0200),
            ["normal_account", "dont_expire_password"]
        );
        assert_eq!(
            uac_names(0x0004_0000 | 0x0000_0200 | 0x0000_0004 | 0x1000_0000),
            [
                "normal_account",
                "smartcard_required",
                "0x00000004",
                "0x10000000"
            ]
        );
        assert_eq!(
            uac_names(0x40_0000 | 0x200),
            ["normal_account", "dont_require_preauth"]
        );
        assert!(uac_names(0).is_empty());
    }

    #[test]
    fn group_scopes_and_kinds() {
        assert_eq!(group_type_names(-2_147_483_646), ["global", "security"]);
        assert_eq!(
            group_type_names(-2_147_483_643),
            ["builtin", "domain_local", "security"]
        );
        assert_eq!(group_type_names(8), ["universal", "distribution"]);
    }

    fn classes(names: &[&str]) -> Vec<String> {
        names.iter().map(|n| (*n).to_owned()).collect()
    }

    #[test]
    fn kinds_from_classes_and_account_flags() {
        // the managed service accounts derive from computer and user
        let msa = |c: &str| classes(&[c, "computer", "user", "organizationalPerson", "top"]);
        assert_eq!(
            Kind::of(&msa("msDS-GroupManagedServiceAccount"), Some(0x1000)),
            Some(Kind::GroupManagedServiceAccount)
        );
        assert_eq!(
            Kind::of(&msa("msDS-ManagedServiceAccount"), Some(0x1000)),
            Some(Kind::ManagedServiceAccount)
        );
        assert_eq!(
            Kind::of(&msa("msDS-DelegatedManagedServiceAccount"), Some(0x1000)),
            Some(Kind::DelegatedManagedServiceAccount)
        );
        let computer = classes(&["computer", "user", "top"]);
        assert_eq!(Kind::of(&computer, Some(0x1000)), Some(Kind::Computer));
        assert_eq!(
            Kind::of(&computer, Some(0x8_2000)),
            Some(Kind::DomainController)
        );
        assert_eq!(
            Kind::of(&computer, Some(0x400_1000)),
            Some(Kind::ReadOnlyDomainController)
        );
        let user = classes(&["user", "organizationalPerson", "person", "top"]);
        assert_eq!(Kind::of(&user, Some(0x200)), Some(Kind::User));
        assert_eq!(Kind::of(&user, Some(0x820)), Some(Kind::TrustAccount));
        assert_eq!(Kind::of(&user, None), Some(Kind::User));
        assert_eq!(
            Kind::of(&classes(&["group", "top"]), None),
            Some(Kind::Group)
        );
        assert_eq!(
            Kind::of(&classes(&["foreignSecurityPrincipal", "top"]), None),
            Some(Kind::ForeignSecurityPrincipal)
        );
        assert_eq!(Kind::of(&classes(&["contact", "top"]), None), None);
        assert_eq!(Kind::of(&classes(&["trustedDomain", "top"]), None), None);
        assert!(!Kind::Group.is_account());
        assert!(Kind::GroupManagedServiceAccount.is_account());
        assert_eq!(Kind::TrustAccount.count(3), "3 trust accounts");
        assert_eq!(Kind::Computer.count(1), "1 computer");
    }

    #[test]
    fn well_known_principals_are_named() {
        assert_eq!(well_known_name("S-1-5-17"), Some("NT AUTHORITY\\IUSR"));
        assert_eq!(
            well_known_name("S-1-5-11"),
            Some("NT AUTHORITY\\Authenticated Users")
        );
        assert_eq!(
            well_known_name("S-1-18-1"),
            Some("Authentication authority asserted identity")
        );
        assert_eq!(well_known_name("S-1-5-21-1-2-3-500"), None);
    }

    /// A self-relative security descriptor whose DACL allows `allowed` and denies Everyone.
    pub(super) fn descriptor(allowed: &[&[u32]]) -> Vec<u8> {
        let sid = |subs: &[u32]| {
            let mut b = vec![1, subs.len() as u8, 0, 0, 0, 0, 0, 5];
            for s in subs {
                b.extend(s.to_le_bytes());
            }
            b
        };
        let mut aces = Vec::new();
        let mut ace = |kind: u8, sid: Vec<u8>| {
            aces.push(kind);
            aces.push(0);
            aces.extend(((8 + sid.len()) as u16).to_le_bytes());
            aces.extend(0x000f_01ffu32.to_le_bytes());
            aces.extend(sid);
        };
        for subs in allowed {
            ace(0, sid(subs));
        }
        ace(1, vec![1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0]);
        let count = allowed.len() + 1;
        let mut dacl = vec![2, 0];
        dacl.extend(((8 + aces.len()) as u16).to_le_bytes());
        dacl.extend((count as u16).to_le_bytes());
        dacl.extend([0, 0]);
        dacl.extend(aces);
        let owner = sid(&[32, 544]);
        let mut sd = vec![1, 0];
        sd.extend(0x8004u16.to_le_bytes());
        sd.extend(((20 + dacl.len()) as u32).to_le_bytes());
        sd.extend(0u32.to_le_bytes());
        sd.extend(0u32.to_le_bytes());
        sd.extend(20u32.to_le_bytes());
        sd.extend(dacl);
        sd.extend(owner);
        sd
    }

    #[test]
    fn resource_based_delegation_lists_the_allowed_principals() {
        let sd = descriptor(&[&[21, 1, 2, 3, 1105], &[21, 9, 9, 9, 1234]]);
        assert_eq!(
            rbcd_from(&sd),
            Rbcd::Allowed(vec![
                "S-1-5-21-1-2-3-1105".into(),
                "S-1-5-21-9-9-9-1234".into()
            ])
        );
        assert!(matches!(rbcd_from(&sd[..30]), Rbcd::Unreadable(_)));
        assert!(matches!(rbcd_from(&[]), Rbcd::Unreadable(_)));
        // no DACL
        let mut none = sd.clone();
        none[2..4].copy_from_slice(&0x8000u16.to_le_bytes());
        none[16..20].copy_from_slice(&0u32.to_le_bytes());
        assert_eq!(
            rbcd_from(&none),
            Rbcd::Unreadable("the security descriptor has no DACL".into())
        );
    }

    #[test]
    fn resource_based_delegation_needs_applicable_control_access() {
        // DACL starts at byte 20. Each ACE below has a SID with one subauthority.
        let mut sd = descriptor(&[&[11], &[12], &[13], &[14], &[14], &[15], &[15]]);
        let ace = |i: usize| 28 + 20 * i;
        sd[ace(0) + 4..ace(0) + 8].copy_from_slice(&0x10u32.to_le_bytes()); // read property
        sd[ace(1) + 1] = 0x08; // inherit only
        sd[ace(2) + 4..ace(2) + 8].copy_from_slice(&0x100u32.to_le_bytes()); // control access
        sd[ace(3)] = 1; // deny 14 before its allow
        assert_eq!(
            rbcd_from(&sd),
            Rbcd::Allowed(vec!["S-1-5-13".into(), "S-1-5-15".into()])
        );
        // An Everyone denial before the remaining allow entries also applies.
        sd[ace(2)] = 1;
        sd[ace(2) + 15] = 1;
        sd[ace(2) + 16..ace(2) + 20].fill(0);
        assert_eq!(rbcd_from(&sd), Rbcd::Allowed(vec![]));
    }

    #[test]
    fn secret_attributes_are_never_requested() {
        let secret_ids: Vec<u32> = db::SECRET_ATTRIBUTES
            .iter()
            .filter_map(|(_, id)| *id)
            .collect();
        for (name, id) in ATTRIBUTES {
            assert!(!db::is_secret(name), "{name}");
            assert!(!secret_ids.contains(id), "{name}");
        }
        assert!(!db::is_secret(MEMBER_LINK.0));
    }
}
