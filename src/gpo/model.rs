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

//! The directory as `gpo-analysis` needs it: every object's place in the tree, the principals
//! with their group memberships, the Group Policy objects, the containers that link them and the
//! WMI filters. [`super::ntds`] fills it from a database; the tests build it by hand, so the
//! scope and filtering logic is checked on domains the public sample doesn't have.

use std::collections::HashMap;
use std::fmt::Write;

/// The Apply Group Policy extended right (`Apply-Group-Policy` in CN=Extended-Rights).
pub const APPLY_GROUP_POLICY: &str = "edacfd8f-ffb3-11d1-b41d-00a0c968f939";

/// `userAccountControl` bits.
pub const UAC_DISABLED: u32 = 0x2;
pub const UAC_SERVER_TRUST: u32 = 0x2000;
pub const UAC_PARTIAL_SECRETS: u32 = 0x0400_0000;

/// What an object is, for Group Policy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The head of a domain naming context (`domainDNS`).
    Domain,
    OrganizationalUnit,
    /// Any other container (`container`, `builtinDomain`, `lostAndFound`, …).
    Container,
    Site,
    Gpo,
    WmiFilter,
    User,
    Computer,
    /// Managed and group managed service accounts: computer-like, but they process no policy.
    ServiceAccount,
    Group,
    ForeignPrincipal,
    /// `nTDSDSA`: a domain controller's NTDS Settings.
    Dsa,
    Other,
}

/// An object (or a phantom: a reference to an object the database doesn't hold).
#[derive(Clone, Debug)]
pub struct Object {
    pub dnt: u32,
    /// Index of the parent object; `None` at the top of the tree.
    pub parent: Option<u32>,
    pub rdn: String,
    /// `CN`, `OU`, `DC`, …
    pub rdn_type: String,
    pub kind: Kind,
    /// The structural class's lDAPDisplayName (`user`, `organizationalUnit`, …).
    pub class: String,
    pub deleted: bool,
    pub phantom: bool,
    /// Index of the domain (into [`Directory::domains`]) whose naming context holds the object.
    pub domain: Option<u32>,
}

/// A user, computer, group or foreign security principal.
#[derive(Clone, Debug, Default)]
pub struct Principal {
    pub sid: Option<String>,
    pub sam: Option<String>,
    pub uac: Option<u32>,
    pub primary_group: Option<u32>,
    pub operating_system: Option<String>,
    pub operating_system_version: Option<String>,
    pub dns_host_name: Option<String>,
    /// The groups whose `member` holds this object (active links only).
    pub member_of: Vec<u32>,
}

/// A domain naming context of the database: the domain controller's own (writable), or a
/// global catalog's read-only partial copy of another domain.
#[derive(Clone, Debug, Default)]
pub struct Domain {
    pub object: u32,
    pub dns_name: String,
    pub netbios: Option<String>,
    pub sid: Option<String>,
    /// The computer object of the PDC emulator, when the FSMO owner resolves to one.
    pub pdc_computer: Option<u32>,
    /// A global catalog's partial replica: only the attributes of the partial attribute set
    /// are there, so its GPOs can't be compared with SYSVOL and its accounts aren't complete.
    pub partial: bool,
}

impl Domain {
    /// The DNS name in lower case: the key GPOs, SYSVOL folders and host entries share.
    pub fn key(&self) -> String {
        self.dns_name.to_ascii_lowercase()
    }
}

/// One entry of an object's replication metadata: when an attribute last changed, and where.
#[derive(Clone, Debug)]
pub struct Meta {
    pub attid: u32,
    pub attribute: String,
    pub version: u32,
    /// Seconds since 1601-01-01 UTC (DSTIME).
    pub time: i64,
    pub invocation: String,
    pub originating_usn: i64,
    pub local_usn: i64,
}

/// An access control entry of a GPO's DACL.
#[derive(Clone, Debug)]
pub struct Ace {
    /// The ACE type (0 allow, 1 deny, 5 object allow, 6 object deny, …).
    pub kind: u8,
    pub flags: u8,
    /// `None` for an entry this reader can't interpret; it grants and denies nothing.
    pub mask: Option<u32>,
    pub sid: Option<String>,
    pub object: Option<String>,
    pub inherited_object: Option<String>,
}

pub const ACE_INHERIT_ONLY: u8 = 0x08;
pub const ACE_INHERITED: u8 = 0x10;

impl Ace {
    pub fn is_allow(&self) -> bool {
        matches!(self.kind, 0 | 5)
    }

    pub fn is_deny(&self) -> bool {
        matches!(self.kind, 1 | 6)
    }

    /// Whether the entry applies to the object it is on (not only to objects that inherit it).
    pub fn applies_to_object(&self) -> bool {
        self.flags & ACE_INHERIT_ONLY == 0
    }
}

/// A GPO's DACL state.
#[derive(Clone, Debug)]
pub enum Dacl {
    /// No DACL, or a NULL one: everyone has every right.
    Unrestricted,
    Entries(Vec<Ace>),
}

/// A GPO's security descriptor, as far as it could be read.
#[derive(Clone, Debug)]
pub struct Security {
    pub owner: Option<String>,
    pub dacl: Dacl,
}

/// A `groupPolicyContainer`.
#[derive(Clone, Debug, Default)]
pub struct Gpo {
    pub object: u32,
    /// The GPO's name, its GUID in braces as the database holds it.
    pub guid: String,
    pub display_name: Option<String>,
    pub flags: Option<u32>,
    pub version: Option<u32>,
    pub file_sys_path: Option<String>,
    pub machine_extensions: Option<String>,
    pub user_extensions: Option<String>,
    pub wql_filter: Option<String>,
    pub security: Option<Result<Security, String>>,
    /// whenCreated and whenChanged, seconds since 1601.
    pub created: Option<i64>,
    pub changed: Option<i64>,
    pub object_guid: Option<String>,
    pub meta: Vec<Meta>,
    pub last_known_parent: Option<String>,
}

impl Gpo {
    /// The GUID without braces, in upper case: the key for matching links and SYSVOL folders.
    pub fn key(&self) -> String {
        guid_key(&self.guid)
    }

    pub fn user_disabled(&self) -> bool {
        self.flags.is_some_and(|f| f & 1 != 0)
    }

    pub fn computer_disabled(&self) -> bool {
        self.flags.is_some_and(|f| f & 2 != 0)
    }

    pub fn user_version(&self) -> Option<u32> {
        self.version.map(|v| v >> 16)
    }

    pub fn computer_version(&self) -> Option<u32> {
        self.version.map(|v| v & 0xffff)
    }
}

/// An object holding `gPLink` or `gPOptions`: a domain, an OU, a site, or anything else that
/// has them.
#[derive(Clone, Debug, Default)]
pub struct Som {
    pub object: u32,
    pub gp_link: Option<String>,
    pub gp_options: Option<u32>,
    pub meta: Vec<Meta>,
}

impl Som {
    pub fn blocks_inheritance(&self) -> bool {
        self.gp_options.is_some_and(|o| o & 1 != 0)
    }
}

/// An `msWMI-Som` (WMI filter).
#[derive(Clone, Debug, Default)]
pub struct WmiFilter {
    pub object: u32,
    pub id: Option<String>,
    pub name: Option<String>,
    pub description: Option<String>,
    pub author: Option<String>,
    pub queries: Option<String>,
    pub created: Option<String>,
    pub changed: Option<String>,
    pub meta: Vec<Meta>,
}

impl WmiFilter {
    /// The GUID that `gPCWQLFilter` refers to: msWMI-ID, else the object's name.
    pub fn key(&self, directory: &Directory) -> String {
        guid_key(
            self.id
                .as_deref()
                .unwrap_or(&directory.objects[self.object as usize].rdn),
        )
    }
}

/// A domain controller's NTDS Settings: the invocation IDs replication metadata names.
#[derive(Clone, Debug)]
pub struct Dsa {
    pub name: String,
    /// The current invocation ID, then retired ones with the time they were retired.
    pub invocations: Vec<(String, Option<i64>)>,
    pub deleted: bool,
}

/// One entry of a `gPLink` value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkEntry {
    /// 1-based position in the value, as stored.
    pub position: usize,
    pub dn: String,
    /// The GUID of the first RDN, upper case, without braces (empty when there is none).
    pub guid: String,
    pub options: Option<u32>,
    /// What could not be read.
    pub problem: Option<String>,
}

impl LinkEntry {
    pub fn disabled(&self) -> bool {
        self.options.is_some_and(|o| o & 1 != 0)
    }

    pub fn enforced(&self) -> bool {
        self.options.is_some_and(|o| o & 2 != 0)
    }
}

/// The directory read from one database.
#[derive(Default)]
pub struct Directory {
    pub objects: Vec<Object>,
    pub by_dnt: HashMap<u32, u32>,
    pub principals: HashMap<u32, Principal>,
    /// Objects by SID (several when a SID is reused or both a live and a deleted object hold it).
    pub by_sid: HashMap<String, Vec<u32>>,
    pub domains: Vec<Domain>,
    pub gpos: Vec<Gpo>,
    pub soms: Vec<Som>,
    pub wmi_filters: Vec<WmiFilter>,
    pub dsas: Vec<Dsa>,
    /// Names of schema objects and extended rights by schemaIDGUID / rightsGuid (lower case).
    pub guid_names: HashMap<String, String>,
    pub deactivated_links: u64,
    pub problems: Vec<String>,
}

impl Directory {
    /// The distinguished name, escaped as LDAP writes it (RFC 4514; `\0A` for the newline of a
    /// deleted object's name).
    pub fn dn(&self, index: u32) -> String {
        let mut parts = Vec::new();
        let mut at = Some(index);
        let mut guard = 0;
        while let Some(i) = at {
            let Some(object) = self.objects.get(i as usize) else {
                break;
            };
            if object.rdn_type.is_empty() {
                break;
            }
            parts.push(format!("{}={}", object.rdn_type, escape_rdn(&object.rdn)));
            at = object.parent;
            guard += 1;
            if guard > 512 {
                break;
            }
        }
        parts.join(",")
    }

    pub fn object(&self, index: u32) -> &Object {
        &self.objects[index as usize]
    }

    /// The live principal objects holding `sid`.
    pub fn live_by_sid(&self, sid: &str) -> impl Iterator<Item = u32> + '_ {
        self.by_sid
            .get(sid)
            .into_iter()
            .flatten()
            .copied()
            .filter(|&i| !self.objects[i as usize].deleted)
    }

    /// The domain holding an object, if any.
    pub fn domain_of(&self, object: u32) -> Option<&Domain> {
        self.object(object)
            .domain
            .and_then(|d| self.domains.get(d as usize))
    }

    /// The lower-case DNS name of the domain holding an object, empty when none does.
    pub fn domain_key(&self, object: u32) -> String {
        self.domain_of(object).map(Domain::key).unwrap_or_default()
    }

    /// A GPO's domain (lower case): its naming context's, else the one its gPCFileSysPath names,
    /// else the domain controller's own.
    pub fn gpo_domain(&self, gpo: &Gpo) -> String {
        let nc = self.domain_key(gpo.object);
        if !nc.is_empty() {
            return nc;
        }
        let path = gpo
            .file_sys_path
            .as_deref()
            .map(sysvol_path_domain)
            .unwrap_or_default();
        if !path.is_empty() {
            return path;
        }
        self.own_domain().map(Domain::key).unwrap_or_default()
    }

    /// Whether an object is in a global catalog's partial copy of another domain.
    pub fn is_partial(&self, object: u32) -> bool {
        self.domain_of(object).is_some_and(|d| d.partial)
    }

    /// Whether the database holds this domain (lower-case DNS name) completely: the domain
    /// controller's own domain.
    pub fn fully_present(&self, domain: &str) -> bool {
        self.domains.iter().any(|d| !d.partial && d.key() == domain)
    }

    /// The domain controller's own domain, when the database holds exactly one completely.
    pub fn own_domain(&self) -> Option<&Domain> {
        let mut own = self.domains.iter().filter(|d| !d.partial);
        let first = own.next()?;
        own.next().is_none().then_some(first)
    }

    /// A trustee's name: the account name of the principal holding the SID, a well-known name,
    /// or nothing.
    pub fn sid_name(&self, sid: &str) -> Option<String> {
        if let Some(name) = well_known_sid_name(sid) {
            return Some(name.to_owned());
        }
        let index = self.live_by_sid(sid).next()?;
        let principal = self.principals.get(&index)?;
        let object = self.object(index);
        let name = principal.sam.clone().unwrap_or_else(|| object.rdn.clone());
        let domain = object
            .domain
            .and_then(|d| self.domains.get(d as usize))
            .and_then(|d| d.netbios.clone());
        Some(match domain {
            Some(domain) if sid.starts_with("S-1-5-21-") => format!("{domain}\\{name}"),
            _ if sid.starts_with("S-1-5-32-") => format!("BUILTIN\\{name}"),
            _ => name,
        })
    }

    /// The class of the principal holding `sid`, when one does.
    pub fn sid_class(&self, sid: &str) -> Option<String> {
        if well_known_sid_name(sid).is_some() {
            return Some("well-known".into());
        }
        let index = self.live_by_sid(sid).next()?;
        Some(self.object(index).class.clone())
    }

    /// The invocation ID's domain controller and whether the ID is still in use.
    pub fn originating(&self, invocation: &str) -> (Option<String>, Option<String>) {
        for dsa in &self.dsas {
            for (id, retired) in &dsa.invocations {
                if id.eq_ignore_ascii_case(invocation) {
                    let status = match retired {
                        Some(t) => {
                            format!("retired {}", dstime(*t).unwrap_or_else(|| t.to_string()))
                        }
                        None => "current".into(),
                    };
                    let name = if dsa.deleted {
                        format!("{} (deleted)", dsa.name)
                    } else {
                        dsa.name.clone()
                    };
                    return (Some(name), Some(status));
                }
            }
        }
        (None, None)
    }
}

/// Names of the well-known SIDs that appear in GPO permissions and tokens.
pub fn well_known_sid_name(sid: &str) -> Option<&'static str> {
    Some(match sid {
        "S-1-1-0" => "Everyone",
        "S-1-3-0" => "CREATOR OWNER",
        "S-1-3-1" => "CREATOR GROUP",
        "S-1-3-4" => "OWNER RIGHTS",
        "S-1-5-2" => "NETWORK",
        "S-1-5-4" => "INTERACTIVE",
        "S-1-5-7" => "ANONYMOUS LOGON",
        "S-1-5-9" => "ENTERPRISE DOMAIN CONTROLLERS",
        "S-1-5-10" => "SELF",
        "S-1-5-11" => "Authenticated Users",
        "S-1-5-15" => "This Organization",
        "S-1-5-18" => "SYSTEM",
        "S-1-5-19" => "LOCAL SERVICE",
        "S-1-5-20" => "NETWORK SERVICE",
        _ => return None,
    })
}

/// The DNS domain a DN (or an `LDAP://` path) names with its `DC=` components, in lower case.
pub fn dn_domain(dn: &str) -> Option<String> {
    let dn = dn.trim();
    let dn = dn
        .get(..7)
        .filter(|p| p.eq_ignore_ascii_case("LDAP://"))
        .map_or(dn, |_| &dn[7..]);
    let parts: Vec<String> = dn
        .split(',')
        .filter_map(|p| p.split_once('='))
        .filter(|(t, v)| t.trim().eq_ignore_ascii_case("DC") && !v.trim().is_empty())
        .map(|(_, v)| v.trim().to_ascii_lowercase())
        .collect();
    (!parts.is_empty()).then(|| parts.join("."))
}

/// The domain a GPO folder path names, in lower case: `<dns-domain>` in
/// `SYSVOL\<dns-domain>\Policies`, the layout of a domain controller's SYSVOL share, of a UNC
/// gPCFileSysPath and of the client's Group Policy cache. Empty for `SYSVOL\domain\Policies`
/// and other layouts, which don't name it.
pub fn sysvol_path_domain(path: &str) -> String {
    let parts: Vec<&str> = path.split(['\\', '/']).collect();
    parts
        .windows(3)
        .rev()
        .find(|p| {
            p[0].eq_ignore_ascii_case("sysvol")
                && !p[1].is_empty()
                && !p[1].eq_ignore_ascii_case("domain")
                && p[2].eq_ignore_ascii_case("policies")
        })
        .map(|p| p[1].to_ascii_lowercase())
        .unwrap_or_default()
}

/// A GUID in upper case without braces.
pub fn guid_key(text: &str) -> String {
    text.trim()
        .trim_start_matches('{')
        .trim_end_matches('}')
        .to_ascii_uppercase()
}

/// Whether `text` is a GUID (with or without braces).
pub fn is_guid(text: &str) -> bool {
    let key = guid_key(text);
    let parts: Vec<&str> = key.split('-').collect();
    parts.len() == 5
        && parts
            .iter()
            .zip([8, 4, 4, 4, 12])
            .all(|(p, n)| p.len() == n && p.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// A GUID's 16 bytes as stored (the first three fields little-endian), as text.
pub fn guid_text(bytes: &[u8]) -> Option<String> {
    let b: &[u8; 16] = bytes.try_into().ok()?;
    Some(format!(
        "{:08x}-{:04x}-{:04x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        u32::from_le_bytes([b[0], b[1], b[2], b[3]]),
        u16::from_le_bytes([b[4], b[5]]),
        u16::from_le_bytes([b[6], b[7]]),
        b[8],
        b[9],
        b[10],
        b[11],
        b[12],
        b[13],
        b[14],
        b[15]
    ))
}

/// A SID as ntds.dit stores it: the last subauthority (the RID) is big-endian, so that the
/// index sorts accounts by RID.
pub fn ntds_sid(bytes: &[u8]) -> Option<String> {
    let count = usize::from(*bytes.get(1)?);
    if bytes.first() != Some(&1) || count > 15 || bytes.len() != 8 + count * 4 {
        return None;
    }
    let authority = bytes[2..8]
        .iter()
        .fold(0u64, |a, &b| (a << 8) | u64::from(b));
    let mut text = format!("S-1-{authority}");
    for i in 0..count {
        let at = 8 + i * 4;
        let raw = [bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]];
        let value = if i + 1 == count {
            u32::from_be_bytes(raw)
        } else {
            u32::from_le_bytes(raw)
        };
        let _ = write!(text, "-{value}");
    }
    Some(text)
}

/// The domain part of a SID (`S-1-5-21-a-b-c`) and its RID.
pub fn split_rid(sid: &str) -> Option<(&str, u32)> {
    let (domain, rid) = sid.rsplit_once('-')?;
    Some((domain, rid.parse().ok()?))
}

/// DSTIME (seconds since 1601-01-01 UTC) as RFC 3339 UTC. Zero and negative times are none.
pub fn dstime(seconds: i64) -> Option<String> {
    if seconds <= 0 {
        return None;
    }
    let unix = seconds.checked_sub(11_644_473_600)?;
    chrono::DateTime::from_timestamp(unix, 0)
        .map(|t| t.to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
}

/// Escape an RDN value as LDAP writes it.
pub fn escape_rdn(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let count = value.chars().count();
    for (i, c) in value.chars().enumerate() {
        match c {
            ',' | '+' | '"' | '\\' | '<' | '>' | ';' | '=' => {
                out.push('\\');
                out.push(c);
            }
            '#' if i == 0 => out.push_str("\\#"),
            ' ' if i == 0 || i + 1 == count => out.push_str("\\ "),
            c if (c as u32) < 0x20 || c == '\u{7f}' => {
                let _ = write!(out, "\\{:02X}", c as u32);
            }
            c => out.push(c),
        }
    }
    out
}

/// The entries of a `gPLink` value, in stored order: `[LDAP://<GPO DN>;<options>]…`.
pub fn parse_gp_link(value: &str) -> Vec<LinkEntry> {
    let mut entries = Vec::new();
    let mut rest = value;
    while let Some(start) = rest.find('[') {
        let after = &rest[start + 1..];
        let (inner, next) = match after.find(']') {
            Some(end) => (&after[..end], &after[end + 1..]),
            None => (after, ""),
        };
        let unterminated = !after.contains(']');
        let position = entries.len() + 1;
        let (path, options) = match inner.rsplit_once(';') {
            Some((path, options)) => (path, options.trim().parse::<u32>().ok()),
            None => (inner, None),
        };
        let dn = path
            .trim()
            .get(..7)
            .filter(|p| p.eq_ignore_ascii_case("LDAP://"))
            .map_or(path.trim(), |_| &path.trim()[7..])
            .to_owned();
        let guid = dn
            .split(',')
            .next()
            .and_then(|rdn| rdn.split_once('='))
            .map(|(_, v)| v.trim())
            .filter(|v| is_guid(v))
            .map(guid_key)
            .unwrap_or_default();
        let mut problems = Vec::new();
        if unterminated {
            problems.push("no closing bracket");
        }
        if options.is_none() {
            problems.push("no link options");
        }
        if guid.is_empty() {
            problems.push("the DN does not name a GPO by GUID");
        }
        entries.push(LinkEntry {
            position,
            dn,
            guid,
            options,
            problem: (!problems.is_empty()).then(|| problems.join("; ")),
        });
        rest = next;
    }
    entries
}

/// The `[{CSE}{tool}…]…` pairs of gPCMachineExtensionNames / gPCUserExtensionNames: the
/// client-side extension GUIDs (the first GUID of each bracket).
pub fn extension_guids(value: &str) -> Vec<String> {
    let mut out = Vec::new();
    for group in value.split('[').skip(1) {
        let group = group.split(']').next().unwrap_or("");
        if let Some(first) = group.split('}').next() {
            let guid = first.trim_start_matches('{');
            if is_guid(guid) {
                out.push(guid_key(guid));
            }
        }
    }
    out
}

/// Names of the client-side extensions (and snap-in GUIDs) Windows ships.
pub fn extension_name(guid: &str) -> Option<&'static str> {
    Some(match guid_key(guid).as_str() {
        "35378EAC-683F-11D2-A89A-00C04FBBCFA2" => "Registry",
        "827D319E-6EAC-11D2-A4EA-00C04F79F83A" => "Security",
        "B1BE8D72-6EAC-11D2-A4EA-00C04F79F83A" => "EFS recovery",
        "42B5FAAE-6536-11D2-AE5A-0000F87571E3" => "Scripts",
        "C6DC5466-785A-11D2-84D0-00C04FB169F7" => "Software Installation",
        "25537BA6-77A8-11D2-9B6C-0000F8080861" => "Folder Redirection",
        "3610EDA5-77EF-11D2-8DC5-00C04FA31A66" => "Disk Quota",
        "E437BC1C-AA7D-11D2-A382-00C04F991E27" => "IP Security",
        "0ACDD40C-75AC-47AB-BAA0-BF6DE7E7FE63" => "Wireless",
        "B587E2B1-4D59-4E7E-AED9-22B9DF11D053" => "802.3 wired",
        "F3CCC681-B74C-4060-9F26-CD84525DCA2A" => "Audit policy configuration",
        "4CFB60C1-FAA6-47F1-89AA-0B18730C9FD3" => "Internet Explorer zone mapping",
        "A2E30F80-D7DE-11D2-BBDE-00C04F86AE3B" => "Internet Explorer branding",
        "CF7639F3-ABA2-41DB-97F2-81E2C5DBFC5D" => "Internet Explorer machine accelerators",
        "FC715823-C5FB-11D1-9EEF-00A0C90347FF" => "Internet Explorer maintenance extension",
        "D02B1F72-3407-48AE-BA88-E8213C6761F1" => "Administrative templates (tool)",
        "D02B1F73-3407-48AE-BA88-E8213C6761F1" => "Administrative templates (user tool)",
        "0F6B957D-509E-11D1-A7CC-0000F87571E3" => "Administrative templates (user tool)",
        "0F6B957E-509E-11D1-A7CC-0000F87571E3" => "Administrative templates (machine tool)",
        "53D6AB1B-2488-11D1-A28C-00C04FB94F17" => "EFS policy (tool)",
        "803E14A0-B4FB-11D0-A0D0-00A0C90F574B" => "Computer restricted groups (tool)",
        "40B6664F-4972-11D1-A7CA-0000F87571E3" => "Scripts (startup and shutdown tool)",
        "40B66650-4972-11D1-A7CA-0000F87571E3" => "Scripts (logon and logoff tool)",
        "942A8E4F-A261-11D1-A760-00C04FB9603F" => "Software installation (computer tool)",
        "BACF5C8A-A3C7-11D1-A760-00C04FB9603F" => "Software installation (user tool)",
        "AADCED64-746C-4633-A97C-D61349046527" => "Preferences: Scheduled Tasks",
        "CAB54552-DEEA-4691-817E-ED4A4D1AFC72" => "Preferences: Scheduled Tasks (tool)",
        "17D89FEC-5C44-4972-B12D-241CAEF74509" => "Preferences: Local Users and Groups",
        "79F92669-4224-476C-9C5C-6EFB4D87DF4A" => "Preferences: Local Users and Groups (tool)",
        "91FBB303-0CD5-4055-BF42-E512A681B325" => "Preferences: Services",
        "CC5746A9-9B74-4BE5-AE2E-64379C86E0E4" => "Preferences: Services (tool)",
        "7150F9BF-48AD-4DA4-A49C-29EF4A8369BA" => "Preferences: Files",
        "3BAE7E51-E3F4-41D0-853D-9BB9FD47605F" => "Preferences: Files (tool)",
        "B087BE9D-ED37-454F-AF9C-04291E351182" => "Preferences: Registry",
        "BEE07A6A-EC9F-4659-B8C9-0B1937907C83" => "Preferences: Registry (tool)",
        "C418DD9D-0D14-4EFB-8FBF-CFE535C8FAC7" => "Preferences: Shortcuts",
        "CEFFA6E2-E3BD-421B-852C-6F6A79A59BC1" => "Preferences: Shortcuts (tool)",
        "5794DAFD-BE60-433F-88A2-1A31939AC01F" => "Preferences: Drive Maps",
        "2EA1A81B-48E5-45E9-8BB7-A6E3AC170006" => "Preferences: Drive Maps (tool)",
        "728EE579-943C-4519-9EF7-AB56765798ED" => "Preferences: Data Sources",
        "1612B55C-243C-48DD-A449-FFC097B19776" => "Preferences: Data Sources (tool)",
        "BC75B1ED-5833-4858-9BB8-CBF0B166DF9D" => "Preferences: Printers",
        "A8C42CEA-CDB8-4388-97F4-5831F933DA84" => "Preferences: Printers (tool)",
        "0E28E245-9368-4853-AD84-6DA3BA35BB75" => "Preferences: Environment",
        "35141B6B-498A-4CC7-AD59-CEF93D89B2CE" => "Preferences: Environment (tool)",
        "6A4C88C6-C502-4F74-8F60-2CB23EDC24E2" => "Preferences: Network Shares",
        "6232C319-91AC-4931-9385-E70C2B099F0E" => "Preferences: Folders",
        "74EE6C03-5363-4554-B161-627540339CAB" => "Preferences: Ini Files",
        "E62688F0-25FD-4C90-BFF5-F508B9D2E31F" => "Preferences: Power Options",
        "A3F3E39B-5D83-4940-B954-28315B82F0A8" => "Preferences: Folder Options",
        "E47248BA-94CC-49C4-BBB5-9EB7F05183D0" => "Preferences: Internet Settings",
        "1A6364EB-776B-4120-ADE1-B63A406A76B5" => "Preferences: Devices",
        "3A0DBA37-F8B2-4356-83DE-3E90BD5C261F" => "Preferences: Network Options",
        "5C935941-A954-4F7C-B507-885941ECE5C4" => "Preferences: Internet Settings",
        "C631DF4C-088F-4156-B058-4375F0853CD8" => "Offline Files",
        "D76B9641-3288-4F75-942D-087DE603E3EA" => "Local Administrator Password Solution (legacy)",
        "8A28E2C5-8D06-49A4-A08C-632DAA493E17" => "Deployed printer connections",
        "F312195E-3D9D-447A-A3F5-08DFFA24735E" => "Device Guard virtualization-based security",
        "FB2CA36D-0B40-4307-821B-A13B252DE56C" => "Enterprise QoS",
        "16BE69FA-4209-4250-88CB-716CF41954E0" => "Central Access Policy Configuration",
        "F9C77450-3A41-477E-9310-9ACD617BD9E3" => "Preferences: Applications",
        "E5094040-C46C-4115-B030-04FB2E545B00" => "Preferences: Regional Options",
        "E4F48E54-F38D-4884-BFB9-D4D2E5729C18" => "Preferences: Start Menu Settings",
        "4B7C3B0F-E993-4E06-A241-3FBE06943684" => "Per-process Mitigation Options",
        "7B849A69-220F-451E-B3FE-2CB811AF94AE" => "Internet Explorer user accelerators",
        "426031C0-0B47-4852-B0CA-AC3D37BFCB39" => "QoS Packet Scheduler",
        "CDEAFC3D-948D-49DD-AB12-E578BA4AF7AA" => "TCP/IP",
        "8472C2C4-6B70-4301-A20D-A6CEA5F82B7E" => "Start Layout",
        "9F02E2F5-5A41-4D1A-B473-4617E84BC957" => "Windows Protected Print",
        "4D968B55-CAC2-4FF5-983F-0A54603781A3" => "Work Folders",
        "4BCD6CDE-777B-48B6-9804-43568E23545D" => "Remote Desktop USB redirection",
        "4D2F9B6F-1E52-4711-A382-6A8B1A003DE6" => "TS Gateway / RemoteApp",
        "2A8FDC61-2347-4C87-92F6-B05EB91A201A" => "Mitigation options",
        "7909AD9E-09EE-4247-BAB9-7029D5F0A278" => "MDM policy",
        "CFF649BD-601D-4361-AD3D-0FC365DB4DB7" => "Delivery optimization",
        "7933F41E-56F8-41D6-A31C-4148A711EE93" => "Windows Search",
        _ => return None,
    })
}

/// The extension pairs of an extension-names value, as `GUID (name)` joined by ` | `.
pub fn extensions_text(value: &str) -> String {
    extension_guids(value)
        .iter()
        .map(|g| match extension_name(g) {
            Some(name) => format!("{{{g}}} {name}"),
            None => format!("{{{g}}}"),
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gp_links_keep_their_order_options_and_problems() {
        let entries = parse_gp_link(
            "[LDAP://cn={31B2F340-016D-11D2-945F-00C04FB984F9},cn=policies,cn=system,DC=c137,DC=local;0][LDAP://CN={6ac1786c-016f-11d2-945f-00c04fb984f9},CN=Policies,CN=System,DC=c137,DC=local;3]",
        );
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].position, 1);
        assert_eq!(entries[0].guid, "31B2F340-016D-11D2-945F-00C04FB984F9");
        assert_eq!(entries[0].options, Some(0));
        assert!(!entries[0].disabled() && !entries[0].enforced());
        assert_eq!(entries[1].guid, "6AC1786C-016F-11D2-945F-00C04FB984F9");
        assert!(entries[1].disabled() && entries[1].enforced());
        assert!(entries.iter().all(|e| e.problem.is_none()));
        let broken = parse_gp_link(
            "[LDAP://cn=notaguid,cn=x;zz][LDAP://cn={31B2F340-016D-11D2-945F-00C04FB984F9},cn=x;2",
        );
        assert_eq!(broken.len(), 2);
        assert!(broken[0].problem.as_deref().unwrap().contains("GUID"));
        assert!(broken[0].problem.as_deref().unwrap().contains("options"));
        assert!(broken[1].problem.as_deref().unwrap().contains("closing"));
        assert!(broken[1].enforced());
        assert!(parse_gp_link("").is_empty());
        assert!(parse_gp_link(" ").is_empty());
    }

    #[test]
    fn domains_named_by_dns_and_sysvol_paths() {
        assert_eq!(
            dn_domain("cn={31B2F340-016D-11D2-945F-00C04FB984F9},cn=policies,cn=system,DC=Child,DC=corp,DC=local").as_deref(),
            Some("child.corp.local")
        );
        assert_eq!(
            dn_domain("LDAP://CN=Machine,cn={6AC1786C-016F-11D2-945F-00C04fB984F9},cn=policies,cn=system,DC=corp,DC=local").as_deref(),
            Some("corp.local")
        );
        assert_eq!(dn_domain("CN=Policies,CN=System"), None);
        // a domain controller's share, a UNC gPCFileSysPath and the client's cache name it
        assert_eq!(
            sysvol_path_domain(
                r"C:\Windows\SYSVOL\sysvol\Child.corp.local\Policies\{31B2F340-016D-11D2-945F-00C04FB984F9}"
            ),
            "child.corp.local"
        );
        assert_eq!(
            sysvol_path_domain(
                r"\\corp.local\SysVol\corp.local\Policies\{31B2F340-016D-11D2-945F-00C04FB984F9}"
            ),
            "corp.local"
        );
        assert_eq!(
            sysvol_path_domain(
                "/evidence/PC9/Windows/System32/GroupPolicy/DataStore/0/sysvol/child.corp.local/Policies/{31B2F340-016D-11D2-945F-00C04FB984F9}"
            ),
            "child.corp.local"
        );
        // SYSVOL\domain is the domain controller's own domain, which the path doesn't name
        assert_eq!(
            sysvol_path_domain(
                r"C:\Windows\SYSVOL\domain\Policies\{31B2F340-016D-11D2-945F-00C04FB984F9}"
            ),
            ""
        );
        assert_eq!(
            sysvol_path_domain("/copy/Policies/{31B2F340-016D-11D2-945F-00C04FB984F9}"),
            ""
        );
    }

    #[test]
    fn own_domain_and_partial_replicas() {
        let mut dir = Directory::default();
        dir.domains.push(Domain {
            dns_name: "Child.corp.local".into(),
            partial: true,
            ..Domain::default()
        });
        assert!(dir.own_domain().is_none());
        dir.domains.push(Domain {
            dns_name: "corp.local".into(),
            ..Domain::default()
        });
        assert_eq!(
            dir.own_domain().map(Domain::key).as_deref(),
            Some("corp.local")
        );
        assert!(dir.fully_present("corp.local"));
        assert!(!dir.fully_present("child.corp.local"));
        assert!(!dir.fully_present("other.example"));
    }

    /// The default GPOs' extension lists, as Windows writes them: the first GUID of each pair
    /// is the client-side extension.
    #[test]
    fn real_extension_lists() {
        let ddcp = "[{827D319E-6EAC-11D2-A4EA-00C04F79F83A}{803E14A0-B4FB-11D0-A0D0-00A0C90F574B}]";
        assert_eq!(
            extension_guids(ddcp),
            ["827D319E-6EAC-11D2-A4EA-00C04F79F83A"]
        );
        let ddp = "[{35378EAC-683F-11D2-A89A-00C04FBBCFA2}{53D6AB1B-2488-11D1-A28C-00C04FB94F17}][{827D319E-6EAC-11D2-A4EA-00C04F79F83A}{803E14A0-B4FB-11D0-A0D0-00A0C90F574B}][{B1BE8D72-6EAC-11D2-A4EA-00C04F79F83A}{53D6AB1B-2488-11D1-A28C-00C04FB94F17}]";
        assert_eq!(
            extension_guids(ddp),
            [
                "35378EAC-683F-11D2-A89A-00C04FBBCFA2",
                "827D319E-6EAC-11D2-A4EA-00C04F79F83A",
                "B1BE8D72-6EAC-11D2-A4EA-00C04F79F83A"
            ]
        );
        // lower case and a missing tool GUID
        assert_eq!(
            extension_guids("[{827d319e-6eac-11d2-a4ea-00c04f79f83a}]"),
            ["827D319E-6EAC-11D2-A4EA-00C04F79F83A"]
        );
    }

    #[test]
    fn ntds_sids_have_a_big_endian_rid() {
        // CN=Domain Admins of the public sample
        let bytes = [
            1, 5, 0, 0, 0, 0, 0, 5, 21, 0, 0, 0, 161, 225, 15, 133, 162, 97, 35, 86, 36, 189, 118,
            162, 0, 0, 2, 0,
        ];
        assert_eq!(
            ntds_sid(&bytes).unwrap(),
            "S-1-5-21-2232410529-1445159330-2725690660-512"
        );
        // BUILTIN\Administrators and a single-subauthority well-known SID
        assert_eq!(
            ntds_sid(&[1, 2, 0, 0, 0, 0, 0, 5, 32, 0, 0, 0, 0, 0, 2, 32]).unwrap(),
            "S-1-5-32-544"
        );
        assert_eq!(
            ntds_sid(&[1, 1, 0, 0, 0, 0, 0, 5, 0, 0, 0, 11]).unwrap(),
            "S-1-5-11"
        );
        assert!(ntds_sid(&[1, 2, 0, 0]).is_none());
        assert!(ntds_sid(&[2, 1, 0, 0, 0, 0, 0, 5, 0, 0, 0, 11]).is_none());
    }

    #[test]
    fn times_guids_and_names() {
        assert_eq!(dstime(13_244_838_963).unwrap(), "2020-09-17T17:56:03Z");
        assert!(dstime(0).is_none());
        assert_eq!(
            guid_text(&[
                0xa0, 0x50, 0x76, 0xf6, 0x43, 0x7e, 0xa5, 0x4e, 0xbd, 0xbc, 0xfb, 0xdb, 0x9a, 0x3b,
                0x92, 0x73
            ])
            .unwrap(),
            "f67650a0-7e43-4ea5-bdbc-fbdb9a3b9273"
        );
        assert!(is_guid("{31B2F340-016D-11D2-945F-00C04FB984F9}"));
        assert!(!is_guid("{31B2F340-016D-11D2-945F-00C04FB984F}"));
        assert_eq!(escape_rdn("Bird Man\nDEL:4b95"), "Bird Man\\0ADEL:4b95");
        assert_eq!(escape_rdn(" a,b+c#"), "\\ a\\,b\\+c#");
        assert_eq!(escape_rdn("#x "), "\\#x\\ ");
        assert_eq!(
            extensions_text(
                "[{35378EAC-683F-11D2-A89A-00C04FBBCFA2}{53D6AB1B-2488-11D1-A28C-00C04FB94F17}][{827d319e-6eac-11d2-a4ea-00c04f79f83a}{803E14A0-B4FB-11D0-A0D0-00A0C90F574B}]"
            ),
            "{35378EAC-683F-11D2-A89A-00C04FBBCFA2} Registry | {827D319E-6EAC-11D2-A4EA-00C04F79F83A} Security"
        );
        assert_eq!(
            split_rid("S-1-5-21-1-2-3-512"),
            Some(("S-1-5-21-1-2-3", 512))
        );
    }
}
