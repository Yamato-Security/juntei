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

//! Who each GPO applies to, as the Group Policy client would decide it (MS-GPOL 3.2.5.1):
//!
//! - Scope: the client reads `gPLink` from the object's parents whose RDN is `OU=` or `DC=`
//!   (CN containers such as CN=Users are skipped), nearest first, then the site. Block
//!   inheritance (`gPOptions` 1) on one of them keeps only enforced links of those above it.
//!   Disabled links (option 1) never apply; enforced links (option 2) always do. In a `gPLink`
//!   value the last entry has link order 1, the highest precedence.
//! - GPO status: `flags` 1 disables the user half, 2 the computer half; a half whose version
//!   is 0 (in AD and, when known, in GPT.INI) has no settings.
//! - Security filtering: Read and Apply Group Policy must both be granted to the account's
//!   token, evaluated over the DACL in order as Windows does (the first entry that decides a
//!   right wins). The token holds the account, its groups (nested, the primary group),
//!   Everyone, Authenticated Users and, for domain controllers, ENTERPRISE DOMAIN CONTROLLERS.
//!   The domain's BUILTIN groups count only for domain controllers.
//!
//! Sites, loopback processing and WMI filters on the user side are not decidable offline.

use super::hosts::{Confirmation, HostIndex};
use super::model::*;
use super::wql::{ComputerFacts, Estimate, Filter};
use std::collections::{HashMap, HashSet, VecDeque};
use std::io;

/// Access mask bits of directory objects.
const RIGHT_READ_PROPERTY: u32 = 0x10;
const RIGHT_CONTROL_ACCESS: u32 = 0x100;
const GENERIC_ALL: u32 = 0x1000_0000;
const GENERIC_READ: u32 = 0x8000_0000;

/// Which policy half.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Half {
    Computer,
    User,
}

impl Half {
    pub fn label(self) -> &'static str {
        match self {
            Half::Computer => "Computer",
            Half::User => "User",
        }
    }
}

/// How a SID came into a token.
#[derive(Clone, Debug)]
enum Origin {
    Account,
    Implicit(&'static str),
    Primary(String),
    Member(String),
}

/// An account's token, as the database lets us build it.
pub struct Token {
    sids: HashMap<String, Origin>,
    account: String,
}

impl Token {
    pub fn contains(&self, sid: &str) -> bool {
        self.sids.contains_key(sid)
    }

    /// How `sid` is in the token: `account -> GroupA -> GroupB`.
    pub fn chain(&self, dir: &Directory, sid: &str) -> String {
        let name = |s: &str| dir.sid_name(s).unwrap_or_else(|| s.to_owned());
        let mut steps = Vec::new();
        let mut at = sid.to_owned();
        for _ in 0..64 {
            match self.sids.get(&at) {
                Some(Origin::Account) => {
                    steps.push(self.account.clone());
                    break;
                }
                Some(Origin::Implicit(why)) => {
                    steps.push(format!("{} ({why})", name(&at)));
                    break;
                }
                Some(Origin::Primary(from)) => {
                    steps.push(format!("{} (primary group)", name(&at)));
                    at = from.clone();
                }
                Some(Origin::Member(from)) => {
                    steps.push(name(&at));
                    at = from.clone();
                }
                None => break,
            }
        }
        steps.reverse();
        steps.join(" -> ")
    }
}

/// Whether a computer is a domain controller.
pub fn is_domain_controller(principal: &Principal) -> bool {
    principal
        .uac
        .is_some_and(|u| u & (UAC_SERVER_TRUST | UAC_PARTIAL_SECRETS) != 0)
        || matches!(principal.primary_group, Some(516 | 521))
}

/// The token of `object`. `dc`: the object is a domain controller.
pub fn token(dir: &Directory, object: u32) -> Token {
    let principal = dir.principals.get(&object);
    let obj = dir.object(object);
    let dc = obj.kind == Kind::Computer && principal.is_some_and(is_domain_controller);
    let account = principal
        .and_then(|p| p.sam.clone())
        .unwrap_or_else(|| obj.rdn.clone());
    let mut sids: HashMap<String, Origin> = HashMap::new();
    let mut queue: VecDeque<(String, Vec<u32>)> = VecDeque::new();
    let self_sid = principal.and_then(|p| p.sid.clone());
    let self_key = self_sid
        .clone()
        .unwrap_or_else(|| format!("object:{object}"));
    sids.insert(self_key.clone(), Origin::Account);
    queue.push_back((self_key.clone(), vec![object]));
    let mut implicit = vec![
        ("S-1-1-0", "every account"),
        ("S-1-5-11", "every authenticated account"),
    ];
    if dc {
        implicit.push(("S-1-5-9", "domain controllers"));
    }
    for (sid, why) in implicit {
        sids.insert(sid.to_owned(), Origin::Implicit(why));
        queue.push_back((sid.to_owned(), dir.live_by_sid(sid).collect()));
    }
    // The primary group: the domain's SID and primaryGroupID.
    if let (Some(sid), Some(rid)) = (&self_sid, principal.and_then(|p| p.primary_group))
        && let Some((domain, _)) = split_rid(sid)
    {
        let group = format!("{domain}-{rid}");
        if !sids.contains_key(&group) {
            sids.insert(group.clone(), Origin::Primary(self_key.clone()));
            queue.push_back((group.clone(), dir.live_by_sid(&group).collect()));
        }
    }
    let mut visited: HashSet<u32> = HashSet::new();
    while let Some((from, holders)) = queue.pop_front() {
        for holder in holders {
            if !visited.insert(holder) {
                continue;
            }
            let Some(p) = dir.principals.get(&holder) else {
                continue;
            };
            for &group in &p.member_of {
                let g = dir.object(group);
                if g.deleted || g.phantom {
                    continue;
                }
                let Some(gsid) = dir.principals.get(&group).and_then(|p| p.sid.clone()) else {
                    continue;
                };
                if gsid.starts_with("S-1-5-32-") && !dc {
                    continue;
                }
                if !sids.contains_key(&gsid) {
                    sids.insert(gsid.clone(), Origin::Member(from.clone()));
                    let holders = dir.live_by_sid(&gsid).collect();
                    queue.push_back((gsid, holders));
                } else {
                    queue.push_back((gsid.clone(), vec![group]));
                }
            }
        }
    }
    Token { sids, account }
}

/// The rights an ACE gives (or denies) for Group Policy: read and Apply Group Policy.
fn coverage(ace: &Ace) -> (bool, bool) {
    let Some(mask) = ace.mask else {
        return (false, false);
    };
    let typed = ace.object.is_some();
    let read =
        mask & (GENERIC_ALL | GENERIC_READ) != 0 || (mask & RIGHT_READ_PROPERTY != 0 && !typed);
    let apply = mask & GENERIC_ALL != 0
        || (mask & RIGHT_CONTROL_ACCESS != 0
            && ace
                .object
                .as_deref()
                .is_none_or(|o| o.eq_ignore_ascii_case(APPLY_GROUP_POLICY)));
    (read, apply)
}

/// The outcome of security filtering.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Filtering {
    /// Both rights granted; the SIDs whose entries granted Apply Group Policy and Read.
    Allowed { apply_by: String, read_by: String },
    /// An entry denied a right before any granted it.
    Denied { by: String, right: &'static str },
    /// Not granted (no entry decides it).
    NotGranted { missing: &'static str },
    /// The descriptor couldn't be read.
    Unreadable(String),
}

/// A right's decision: granted (`Ok`) or denied (`Err`) by the entry for this SID.
type Decision = Option<Result<String, String>>;

/// Evaluate the DACL for the token, the way Windows does: entries in order, each right decided
/// by the first entry that matches the token and covers it. Returns the decisions on Read and
/// on Apply Group Policy; `None` when the DACL doesn't restrict anything.
fn decide(security: &Security, token: &Token) -> Option<(Decision, Decision)> {
    let aces = match &security.dacl {
        Dacl::Unrestricted => return None,
        Dacl::Entries(aces) => aces,
    };
    let (mut read, mut apply): (Decision, Decision) = (None, None);
    for ace in aces {
        if !ace.applies_to_object() || !(ace.is_allow() || ace.is_deny()) {
            continue;
        }
        let Some(sid) = ace.sid.as_deref() else {
            continue;
        };
        let matches = match sid {
            // CREATOR OWNER is only a template for inheritance
            "S-1-3-0" => false,
            "S-1-3-4" => security.owner.as_deref().is_some_and(|o| token.contains(o)),
            sid => token.contains(sid),
        };
        if !matches {
            continue;
        }
        let (r, a) = coverage(ace);
        let decided = |slot: &mut Option<Result<String, String>>, covers: bool| {
            if covers && slot.is_none() {
                *slot = Some(if ace.is_allow() {
                    Ok(sid.to_owned())
                } else {
                    Err(sid.to_owned())
                });
            }
        };
        decided(&mut read, r);
        decided(&mut apply, a);
        if read.is_some() && apply.is_some() {
            break;
        }
    }
    Some((read, apply))
}

/// Whether the token is granted Read.
fn can_read(security: &Security, token: &Token) -> bool {
    match decide(security, token) {
        None => true,
        Some((read, _)) => matches!(read, Some(Ok(_))),
    }
}

/// Security filtering for the token.
pub fn filter(security: &Security, token: &Token) -> Filtering {
    let Some((read, apply)) = decide(security, token) else {
        return Filtering::Allowed {
            apply_by: "no DACL".into(),
            read_by: "no DACL".into(),
        };
    };
    match (apply, read) {
        (Some(Err(by)), _) => Filtering::Denied {
            by,
            right: "Apply Group Policy",
        },
        (_, Some(Err(by))) => Filtering::Denied { by, right: "Read" },
        (Some(Ok(apply_by)), Some(Ok(read_by))) => Filtering::Allowed { apply_by, read_by },
        (None, _) => Filtering::NotGranted {
            missing: "Apply Group Policy",
        },
        (_, None) => Filtering::NotGranted { missing: "Read" },
    }
}

/// One row of the Affected table.
#[derive(Clone, Debug, Default)]
pub struct AffectedRow {
    pub gpo_guid: String,
    pub gpo_name: String,
    pub half: &'static str,
    pub object_dn: String,
    pub object_class: String,
    pub sam: String,
    pub sid: String,
    pub enabled: Option<bool>,
    pub domain_controller: Option<bool>,
    pub status: String,
    pub precedence: Option<usize>,
    pub link: String,
    pub link_order: Option<usize>,
    pub link_enforced: bool,
    pub inheritance: String,
    pub all_links: String,
    pub allowed_by: String,
    pub allowed_chain: String,
    pub denied_by: String,
    pub wmi_filter: String,
    pub wmi_result: String,
    pub wmi_basis: String,
    pub host: Confirmation,
    pub ad_version: Option<u32>,
    pub notes: String,
}

/// Counts per GPO, written to the GPOs table whatever the Affected table holds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GpoCounts {
    pub in_scope_users: u64,
    pub in_scope_computers: u64,
    pub applies_users: u64,
    pub applies_computers: u64,
    pub denied: u64,
    pub not_granted: u64,
    pub half_disabled: u64,
    pub half_empty: u64,
    pub wmi_pass: u64,
    pub wmi_fail: u64,
    pub wmi_unknown: u64,
    pub host_confirmed: u64,
    pub host_not_listed: u64,
    pub host_denied: u64,
    pub host_version_differs: u64,
    pub rows_left_out: u64,
}

/// A GPO prepared for resolution.
struct Prepared<'a> {
    gpo: &'a Gpo,
    wmi: Option<(String, Option<Filter>)>,
    /// Whether a computer token of the domain (Domain Computers, Authenticated Users) can read
    /// it: MS16-072 makes the computer read user policy.
    computers_can_read: Option<bool>,
}

/// A link that brings a GPO into an object's scope.
#[derive(Clone)]
struct Candidate {
    gpo: usize,
    som: u32,
    depth: usize,
    link_order: usize,
    enforced: bool,
    /// A SOM below the link that blocks inheritance (only possible for an enforced link).
    passes_block: Option<u32>,
    /// The other SOMs that link the same GPO.
    others: Vec<u32>,
}

/// What the resolver needs besides the directory.
pub struct Context<'a> {
    pub dir: &'a Directory,
    /// GPT.INI version per GPO key, when SYSVOL was read.
    /// GPT.INI version per GPO (by its object index), when SYSVOL was read.
    pub sysvol_versions: &'a HashMap<u32, u32>,
    pub hosts: &'a HostIndex,
    /// The most Affected rows per GPO; `None` for all, `Some(0)` for none.
    pub limit: Option<u64>,
    /// Notes for a GPO's half (by GPO key and `Computer` or `User`): what SYSVOL and AD
    /// disagree on.
    pub half_notes: &'a HashMap<(u32, &'static str), String>,
}

/// The live GPOs by domain and GUID. Every domain has its own Default Domain Policy and Default
/// Domain Controllers Policy with the same GUIDs, so a GUID alone doesn't name a GPO.
#[derive(Default)]
pub struct GpoIndex {
    by_domain: HashMap<(String, String), usize>,
    by_guid: HashMap<String, Vec<usize>>,
}

impl GpoIndex {
    /// The GPO of `guid` in `domain` (lower-case DNS name), or of unknown domain; with an empty
    /// domain, the only GPO of that GUID.
    pub fn find(&self, domain: &str, guid: &str) -> Option<usize> {
        if domain.is_empty() {
            return match self.by_guid.get(guid).map(Vec::as_slice) {
                Some([only]) => Some(*only),
                _ => None,
            };
        }
        self.by_domain
            .get(&(domain.to_owned(), guid.to_owned()))
            .or_else(|| self.by_domain.get(&(String::new(), guid.to_owned())))
            .copied()
    }

    /// The GPO a gPLink entry names: in its DN's domain, else in the linking container's.
    pub fn of_link(&self, entry: &LinkEntry, container_domain: &str) -> Option<usize> {
        let domain = dn_domain(&entry.dn).unwrap_or_else(|| container_domain.to_owned());
        self.find(&domain, &entry.guid)
    }
}

pub fn gpo_index(dir: &Directory) -> GpoIndex {
    let mut index = GpoIndex::default();
    for (i, gpo) in dir.gpos.iter().enumerate() {
        if !dir.object(gpo.object).deleted {
            index
                .by_domain
                .entry((dir.gpo_domain(gpo), gpo.key()))
                .or_insert(i);
            index.by_guid.entry(gpo.key()).or_default().push(i);
        }
    }
    index
}

/// The parsed links of every SOM object.
pub fn som_links(dir: &Directory) -> HashMap<u32, (Vec<LinkEntry>, bool)> {
    dir.soms
        .iter()
        .map(|s| {
            (
                s.object,
                (
                    s.gp_link.as_deref().map(parse_gp_link).unwrap_or_default(),
                    s.blocks_inheritance(),
                ),
            )
        })
        .collect()
}

/// The WMI filter a GPO uses: `[domain;{GUID};flags]` → the msWMI-Som of that GUID.
pub fn wmi_filter_of<'a>(dir: &'a Directory, gpo: &Gpo) -> Option<(String, Option<&'a WmiFilter>)> {
    let value = gpo.wql_filter.as_deref()?.trim();
    if value.is_empty() {
        return None;
    }
    let inner = value.trim_start_matches('[').trim_end_matches(']');
    let id = inner.split(';').nth(1).unwrap_or(inner).trim();
    let key = guid_key(id);
    let found = dir
        .wmi_filters
        .iter()
        .filter(|w| !dir.object(w.object).deleted)
        .find(|w| w.key(dir) == key);
    Some((format!("{{{key}}}"), found))
}

/// Facts about a computer for the WMI filter estimate.
pub fn computer_facts(dir: &Directory, object: u32) -> ComputerFacts {
    let o = dir.object(object);
    let p = dir.principals.get(&object);
    let domain = o.domain.and_then(|d| dir.domains.get(d as usize));
    let dc = p.is_some_and(is_domain_controller);
    ComputerFacts {
        name: p
            .and_then(|p| p.sam.as_deref())
            .map(|s| s.trim_end_matches('$').to_owned())
            .or_else(|| Some(o.rdn.clone())),
        domain: p
            .and_then(|p| p.dns_host_name.as_deref())
            .and_then(|h| h.split_once('.').map(|(_, d)| d.to_owned()))
            .or_else(|| domain.map(|d| d.dns_name.clone())),
        operating_system: p.and_then(|p| p.operating_system.clone()),
        operating_system_version: p.and_then(|p| p.operating_system_version.clone()),
        domain_controller: dc,
        pdc: if dc {
            domain.and_then(|d| d.pdc_computer).map(|pdc| pdc == object)
        } else {
            None
        },
    }
}

/// A token of an unknown computer of the domain: what MS16-072 needs to read user policy.
fn generic_computer_token(domain_sid: Option<&str>) -> Token {
    let mut sids = HashMap::new();
    sids.insert("S-1-1-0".to_owned(), Origin::Implicit("every account"));
    sids.insert(
        "S-1-5-11".to_owned(),
        Origin::Implicit("every authenticated account"),
    );
    if let Some(d) = domain_sid {
        sids.insert(format!("{d}-515"), Origin::Implicit("Domain Computers"));
    }
    Token {
        sids,
        account: "a domain computer".into(),
    }
}

/// The SOMs above an object, nearest first: its parents named `OU=` or `DC=` up to the head of
/// its domain.
pub fn soms_above(dir: &Directory, object: u32, domain_head: u32) -> Vec<u32> {
    let mut out = Vec::new();
    let mut at = dir.object(object).parent;
    let mut guard = 0;
    while let Some(i) = at {
        let o = dir.object(i);
        if o.rdn_type == "OU" || o.rdn_type == "DC" {
            out.push(i);
        }
        if i == domain_head {
            return out;
        }
        at = o.parent;
        guard += 1;
        if guard > 512 {
            break;
        }
    }
    // not under its domain's head
    Vec::new()
}

/// Resolve every user and computer; `sink` receives the Affected rows.
pub fn resolve(
    ctx: &Context<'_>,
    mut sink: impl FnMut(&AffectedRow) -> io::Result<()>,
) -> io::Result<Vec<GpoCounts>> {
    let dir = ctx.dir;
    let index = gpo_index(dir);
    let links = som_links(dir);
    let prepared: Vec<Prepared> = dir
        .gpos
        .iter()
        .map(|gpo| {
            let wmi = wmi_filter_of(dir, gpo).map(|(key, found)| {
                (
                    found.and_then(|w| w.name.clone()).unwrap_or(key),
                    found.map(|w| Filter::new(w.queries.as_deref())),
                )
            });
            let domain_sid = dir
                .object(gpo.object)
                .domain
                .and_then(|d| dir.domains.get(d as usize))
                .and_then(|d| d.sid.as_deref());
            let computers_can_read = match &gpo.security {
                Some(Ok(security)) => Some(can_read(security, &generic_computer_token(domain_sid))),
                _ => None,
            };
            Prepared {
                gpo,
                wmi,
                computers_can_read,
            }
        })
        .collect();
    let mut counts = vec![GpoCounts::default(); dir.gpos.len()];
    let mut written = vec![0u64; dir.gpos.len()];
    for (object_index, object) in dir.objects.iter().enumerate() {
        let object_index = object_index as u32;
        let half = match object.kind {
            Kind::User => Half::User,
            Kind::Computer => Half::Computer,
            _ => continue,
        };
        if object.deleted || object.phantom {
            continue;
        }
        // A global catalog's copy of another domain holds only some attributes of its
        // accounts: their scope isn't resolved.
        let Some(domain) = object
            .domain
            .and_then(|d| dir.domains.get(d as usize))
            .filter(|d| !d.partial)
        else {
            continue;
        };
        let soms = soms_above(dir, object_index, domain.object);
        let candidates: Vec<Candidate> = candidates(&soms, &links, &index, &domain.key())
            .into_iter()
            .filter(|c| !dir.is_partial(dir.gpos[c.gpo].object))
            .collect();
        if candidates.is_empty() {
            continue;
        }
        let principal = dir.principals.get(&object_index);
        let tok = token(dir, object_index);
        let dc = half == Half::Computer && principal.is_some_and(is_domain_controller);
        let facts = (half == Half::Computer).then(|| computer_facts(dir, object_index));
        let dn = dir.dn(object_index);
        let mut precedence = 0;
        for cand in &candidates {
            let p = &prepared[cand.gpo];
            let gpo = p.gpo;
            let c = &mut counts[cand.gpo];
            match half {
                Half::User => c.in_scope_users += 1,
                Half::Computer => c.in_scope_computers += 1,
            }
            let (disabled, ad_version) = match half {
                Half::User => (gpo.user_disabled(), gpo.user_version()),
                Half::Computer => (gpo.computer_disabled(), gpo.computer_version()),
            };
            if disabled {
                c.half_disabled += 1;
                continue;
            }
            let sysvol = ctx.sysvol_versions.get(&gpo.object).map(|v| match half {
                Half::User => v >> 16,
                Half::Computer => v & 0xffff,
            });
            if ad_version.unwrap_or(0) == 0 && sysvol.unwrap_or(0) == 0 {
                c.half_empty += 1;
                continue;
            }
            let filtering = match &gpo.security {
                Some(Ok(security)) => filter(security, &tok),
                Some(Err(e)) => Filtering::Unreadable(e.clone()),
                None => Filtering::Unreadable("the GPO has no security descriptor".into()),
            };
            let mut row = AffectedRow {
                gpo_guid: gpo.guid.clone(),
                gpo_name: gpo.display_name.clone().unwrap_or_default(),
                half: half.label(),
                object_dn: dn.clone(),
                object_class: object.class.clone(),
                sam: principal.and_then(|p| p.sam.clone()).unwrap_or_default(),
                sid: principal.and_then(|p| p.sid.clone()).unwrap_or_default(),
                enabled: principal.and_then(|p| p.uac).map(|u| u & UAC_DISABLED == 0),
                domain_controller: (half == Half::Computer).then_some(dc),
                link: dir.dn(cand.som),
                link_order: Some(cand.link_order),
                link_enforced: cand.enforced,
                inheritance: inheritance(dir, cand),
                all_links: std::iter::once(dir.dn(cand.som))
                    .chain(cand.others.iter().map(|&o| dir.dn(o)))
                    .collect::<Vec<_>>()
                    .join(" | "),
                ad_version,
                ..AffectedRow::default()
            };
            let mut notes = Vec::new();
            match &filtering {
                Filtering::Allowed { apply_by, read_by } => {
                    precedence += 1;
                    row.status = "Applies".into();
                    row.precedence = Some(precedence);
                    let name = |s: &str| {
                        dir.sid_name(s)
                            .map_or_else(|| s.to_owned(), |n| format!("{n} ({s})"))
                    };
                    row.allowed_by = name(apply_by);
                    row.allowed_chain = if apply_by == "no DACL" {
                        "the GPO has no DACL".into()
                    } else {
                        tok.chain(dir, apply_by)
                    };
                    if read_by != apply_by {
                        notes.push(format!("Read granted to {}", name(read_by)));
                    }
                    match half {
                        Half::User => c.applies_users += 1,
                        Half::Computer => c.applies_computers += 1,
                    }
                }
                Filtering::Denied { by, right } => {
                    row.status = format!("Denied ({right})");
                    row.denied_by = format!(
                        "{} via {}",
                        dir.sid_name(by)
                            .map_or_else(|| by.clone(), |n| format!("{n} ({by})")),
                        tok.chain(dir, by)
                    );
                    c.denied += 1;
                }
                Filtering::NotGranted { .. } => {
                    c.not_granted += 1;
                    continue;
                }
                Filtering::Unreadable(e) => {
                    row.status = "Unknown (security descriptor unreadable)".into();
                    notes.push(e.clone());
                }
            }
            if half == Half::User && p.computers_can_read == Some(false) {
                notes.push("Domain computers can't read this GPO: since MS16-072 its user settings may not apply".into());
            }
            if dc && half == Half::Computer {
                notes.push("Domain controller".into());
            }
            if let Some(note) = ctx.half_notes.get(&(gpo.object, half.label())) {
                notes.push(note.clone());
            }
            match &p.wmi {
                None => row.wmi_result = "No WMI filter".into(),
                Some((name, filter)) => {
                    row.wmi_filter = name.clone();
                    let estimate = match (half, filter, &facts) {
                        (Half::User, _, _) => {
                            Estimate::Unknown("depends on the computer the user logs on to".into())
                        }
                        (_, None, _) => Estimate::Unknown(
                            "the WMI filter that gPCWQLFilter names isn't in the database".into(),
                        ),
                        (_, Some(filter), Some(facts)) => {
                            let (estimate, basis) = filter.estimate(facts);
                            row.wmi_basis = basis;
                            estimate
                        }
                        (_, Some(_), None) => Estimate::Unknown("no computer facts".into()),
                    };
                    if row.status == "Applies" {
                        match estimate {
                            Estimate::Pass => c.wmi_pass += 1,
                            Estimate::Fail => c.wmi_fail += 1,
                            Estimate::Unknown(_) => c.wmi_unknown += 1,
                        }
                    }
                    row.wmi_result = estimate.label();
                }
            }
            row.host = match half {
                Half::Computer => ctx.hosts.confirm_computer(
                    &dn,
                    row.sam.trim_end_matches('$'),
                    &dir.gpo_domain(gpo),
                    &gpo.key(),
                    ad_version,
                ),
                Half::User => {
                    ctx.hosts
                        .confirm_user(&row.sid, &dir.gpo_domain(gpo), &gpo.key(), ad_version)
                }
            };
            if row.status == "Applies" {
                match row.host.evidence.as_str() {
                    "Confirmed applied" => c.host_confirmed += 1,
                    "Not in the host's applied list" => c.host_not_listed += 1,
                    e if e.starts_with("Denied on host") => c.host_denied += 1,
                    _ => {}
                }
                if row.host.version_status.starts_with("Older")
                    || row.host.version_status.starts_with("Newer")
                {
                    c.host_version_differs += 1;
                }
            }
            row.notes = notes.join("; ");
            let w = &mut written[cand.gpo];
            if ctx.limit.is_some_and(|l| *w >= l) {
                c.rows_left_out += 1;
                continue;
            }
            *w += 1;
            sink(&row)?;
        }
    }
    Ok(counts)
}

/// The GPO links in scope of an object whose SOMs are `soms` (nearest first), in precedence
/// order (highest first): enforced links from the domain down, then the others from the
/// nearest SOM up; within a SOM by link order. A GPO linked several times keeps its highest
/// link and lists the others.
fn candidates(
    soms: &[u32],
    links: &HashMap<u32, (Vec<LinkEntry>, bool)>,
    index: &GpoIndex,
    domain: &str,
) -> Vec<Candidate> {
    let mut enforced = Vec::new();
    let mut normal = Vec::new();
    let mut enforced_only = false;
    let mut block_below: Option<u32> = None;
    for (depth, &som) in soms.iter().enumerate() {
        let Some((entries, blocks)) = links.get(&som) else {
            continue;
        };
        let count = entries.len();
        for entry in entries {
            if entry.disabled() || entry.options.is_none() {
                continue;
            }
            let Some(gpo) = index.of_link(entry, domain) else {
                continue;
            };
            let candidate = Candidate {
                gpo,
                som,
                depth,
                link_order: count + 1 - entry.position,
                enforced: entry.enforced(),
                passes_block: if entry.enforced() { block_below } else { None },
                others: Vec::new(),
            };
            if entry.enforced() {
                enforced.push(candidate);
            } else if !enforced_only {
                normal.push(candidate);
            }
        }
        if *blocks {
            enforced_only = true;
            block_below.get_or_insert(som);
        }
    }
    enforced.sort_by(|a, b| b.depth.cmp(&a.depth).then(a.link_order.cmp(&b.link_order)));
    normal.sort_by(|a, b| a.depth.cmp(&b.depth).then(a.link_order.cmp(&b.link_order)));
    let mut out: Vec<Candidate> = Vec::new();
    let mut seen: HashMap<usize, usize> = HashMap::new();
    for c in enforced.into_iter().chain(normal) {
        if let Some(&at) = seen.get(&c.gpo) {
            if out[at].som != c.som && !out[at].others.contains(&c.som) {
                out[at].others.push(c.som);
            }
            continue;
        }
        seen.insert(c.gpo, out.len());
        out.push(c);
    }
    out
}

fn inheritance(dir: &Directory, c: &Candidate) -> String {
    let mut text = if c.depth == 0 {
        "Linked to the object's container".to_owned()
    } else {
        format!("Inherited from {}", dir.dn(c.som))
    };
    if c.enforced {
        text.push_str("; enforced");
        if let Some(block) = c.passes_block {
            text.push_str(&format!(
                ", so block inheritance at {} doesn't stop it",
                dir.dn(block)
            ));
        }
    }
    text
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A hand-built domain for the resolver.
    pub(crate) struct Builder {
        pub dir: Directory,
    }

    pub(crate) const DOMAIN_SID: &str = "S-1-5-21-1-2-3";

    impl Builder {
        pub(crate) fn new() -> Self {
            let mut dir = Directory::default();
            dir.objects.push(Object {
                dnt: 1,
                parent: None,
                rdn: "local".into(),
                rdn_type: "DC".into(),
                kind: Kind::Other,
                class: String::new(),
                deleted: false,
                phantom: true,
                domain: None,
            });
            dir.objects.push(Object {
                dnt: 2,
                parent: Some(0),
                rdn: "corp".into(),
                rdn_type: "DC".into(),
                kind: Kind::Domain,
                class: "domainDNS".into(),
                deleted: false,
                phantom: false,
                domain: Some(0),
            });
            dir.domains.push(Domain {
                object: 1,
                dns_name: "corp.local".into(),
                netbios: Some("CORP".into()),
                sid: Some(DOMAIN_SID.into()),
                pdc_computer: None,
                partial: false,
            });
            let mut b = Builder { dir };
            // the groups every domain has
            for (name, rid) in [
                ("Domain Admins", 512),
                ("Domain Users", 513),
                ("Domain Computers", 515),
                ("Domain Controllers", 516),
                ("Enterprise Admins", 519),
                ("Group Policy Creator Owners", 520),
            ] {
                b.principal(1, name, Kind::Group, &format!("{DOMAIN_SID}-{rid}"), None);
            }
            b
        }

        pub(crate) fn object(&mut self, parent: u32, rdn_type: &str, rdn: &str, kind: Kind) -> u32 {
            let i = self.dir.objects.len() as u32;
            self.dir.objects.push(Object {
                dnt: 100 + i,
                parent: Some(parent),
                rdn: rdn.into(),
                rdn_type: rdn_type.into(),
                kind,
                class: match kind {
                    Kind::User => "user",
                    Kind::Computer => "computer",
                    Kind::Group => "group",
                    Kind::OrganizationalUnit => "organizationalUnit",
                    Kind::Gpo => "groupPolicyContainer",
                    _ => "container",
                }
                .into(),
                deleted: false,
                phantom: false,
                domain: self.dir.objects[parent as usize].domain,
            });
            self.dir.by_dnt.insert(100 + i, i);
            i
        }

        /// Another domain of the forest below `parent` (a `DC=` object): its head object and
        /// its index in [`Directory::domains`]. A global catalog holds it as a partial replica.
        pub(crate) fn domain(
            &mut self,
            parent: u32,
            rdn: &str,
            dns_name: &str,
            sid: &str,
            partial: bool,
        ) -> u32 {
            let head = self.object(parent, "DC", rdn, Kind::Domain);
            self.dir.objects[head as usize].class = "domainDNS".into();
            self.dir.objects[head as usize].domain = Some(self.dir.domains.len() as u32);
            self.dir.domains.push(Domain {
                object: head,
                dns_name: dns_name.into(),
                sid: Some(sid.into()),
                partial,
                ..Domain::default()
            });
            head
        }

        pub(crate) fn ou(&mut self, parent: u32, name: &str) -> u32 {
            self.object(parent, "OU", name, Kind::OrganizationalUnit)
        }

        pub(crate) fn principal(
            &mut self,
            parent: u32,
            name: &str,
            kind: Kind,
            sid: &str,
            primary: Option<u32>,
        ) -> u32 {
            let i = self.object(parent, "CN", name, kind);
            self.dir.principals.insert(
                i,
                Principal {
                    sid: Some(sid.into()),
                    sam: Some(if kind == Kind::Computer {
                        format!("{name}$")
                    } else {
                        name.into()
                    }),
                    uac: match kind {
                        Kind::Computer => Some(0x1000),
                        Kind::User => Some(0x200),
                        _ => None,
                    },
                    primary_group: primary,
                    ..Principal::default()
                },
            );
            self.dir.by_sid.entry(sid.into()).or_default().push(i);
            i
        }

        pub(crate) fn user(&mut self, parent: u32, name: &str, rid: u32) -> u32 {
            self.principal(
                parent,
                name,
                Kind::User,
                &format!("{DOMAIN_SID}-{rid}"),
                Some(513),
            )
        }

        pub(crate) fn computer(&mut self, parent: u32, name: &str, rid: u32) -> u32 {
            self.principal(
                parent,
                name,
                Kind::Computer,
                &format!("{DOMAIN_SID}-{rid}"),
                Some(515),
            )
        }

        pub(crate) fn group(&mut self, parent: u32, name: &str, rid: u32) -> u32 {
            self.principal(
                parent,
                name,
                Kind::Group,
                &format!("{DOMAIN_SID}-{rid}"),
                None,
            )
        }

        pub(crate) fn member(&mut self, group: u32, member: u32) {
            self.dir
                .principals
                .get_mut(&member)
                .unwrap()
                .member_of
                .push(group);
        }

        pub(crate) fn sid_of(&self, object: u32) -> String {
            self.dir.principals[&object].sid.clone().unwrap()
        }

        /// A GPO with the default permissions (Authenticated Users: Read and Apply).
        pub(crate) fn gpo(&mut self, guid: &str, name: &str, version: u32) -> usize {
            self.gpo_in(1, guid, name, version)
        }

        /// A GPO in the domain whose head is `head`.
        pub(crate) fn gpo_in(&mut self, head: u32, guid: &str, name: &str, version: u32) -> usize {
            let system = self.object(head, "CN", "System", Kind::Container);
            let policies = self.object(system, "CN", "Policies", Kind::Container);
            let object = self.object(policies, "CN", &format!("{{{guid}}}"), Kind::Gpo);
            self.dir.gpos.push(Gpo {
                object,
                guid: format!("{{{guid}}}"),
                display_name: Some(name.into()),
                flags: Some(0),
                version: Some(version),
                security: Some(Ok(Security {
                    owner: Some(format!("{DOMAIN_SID}-512")),
                    dacl: Dacl::Entries(vec![
                        allow(&format!("{DOMAIN_SID}-512"), 0x000f_00ff, None),
                        allow("S-1-5-11", 0x0002_0094, None),
                        allow("S-1-5-11", 0x100, Some(APPLY_GROUP_POLICY)),
                    ]),
                })),
                ..Gpo::default()
            });
            self.dir.gpos.len() - 1
        }

        pub(crate) fn link(&mut self, som: u32, gplink: &str, options: Option<u32>) {
            self.dir.soms.push(Som {
                object: som,
                gp_link: Some(gplink.into()),
                gp_options: options,
                meta: Vec::new(),
            });
        }

        pub(crate) fn aces(&mut self, gpo: usize) -> &mut Vec<Ace> {
            match &mut self.dir.gpos[gpo].security {
                Some(Ok(Security {
                    dacl: Dacl::Entries(aces),
                    ..
                })) => aces,
                _ => unreachable!(),
            }
        }
    }

    pub(crate) fn allow(sid: &str, mask: u32, object: Option<&str>) -> Ace {
        Ace {
            kind: if object.is_some() { 5 } else { 0 },
            flags: 0,
            mask: Some(mask),
            sid: Some(sid.into()),
            object: object.map(str::to_owned),
            inherited_object: None,
        }
    }

    pub(crate) fn deny(sid: &str, mask: u32, object: Option<&str>) -> Ace {
        Ace {
            kind: if object.is_some() { 6 } else { 1 },
            ..allow(sid, mask, object)
        }
    }

    pub(crate) fn entry(guid: &str, options: u32) -> String {
        format!("[LDAP://cn={{{guid}}},cn=policies,cn=system,DC=corp,DC=local;{options}]")
    }

    pub(crate) const G1: &str = "11111111-1111-1111-1111-111111111111";
    pub(crate) const G2: &str = "22222222-2222-2222-2222-222222222222";
    pub(crate) const G3: &str = "33333333-3333-3333-3333-333333333333";

    pub(crate) fn run(b: &Builder) -> (Vec<AffectedRow>, Vec<GpoCounts>) {
        run_with(b, &HashMap::new(), None)
    }

    pub(crate) fn run_with(
        b: &Builder,
        sysvol: &HashMap<u32, u32>,
        limit: Option<u64>,
    ) -> (Vec<AffectedRow>, Vec<GpoCounts>) {
        let hosts = HostIndex::default();
        let notes = HashMap::new();
        let ctx = Context {
            dir: &b.dir,
            sysvol_versions: sysvol,
            hosts: &hosts,
            limit,
            half_notes: &notes,
        };
        let mut rows = Vec::new();
        let counts = resolve(&ctx, |r| {
            rows.push(r.clone());
            Ok(())
        })
        .unwrap();
        (rows, counts)
    }

    fn rows_for<'a>(rows: &'a [AffectedRow], name: &str) -> Vec<&'a AffectedRow> {
        rows.iter()
            .filter(|r| r.sam.trim_end_matches('$') == name)
            .collect()
    }

    #[test]
    fn nested_ous_block_inheritance_and_enforced_links() {
        let mut b = Builder::new();
        let sales = b.ou(1, "Sales");
        let laptops = b.ou(sales, "Laptops");
        let blocked = b.ou(sales, "Blocked");
        b.computer(laptops, "PC1", 1001);
        b.computer(blocked, "PC2", 1002);
        b.computer(1, "PC3", 1003);
        let domain_gpo = b.gpo(G1, "Domain policy", 1);
        let enforced = b.gpo(G2, "Enforced at domain", 1);
        let sales_gpo = b.gpo(G3, "Sales policy", 1);
        let _ = (domain_gpo, enforced, sales_gpo);
        b.link(1, &format!("{}{}", entry(G1, 0), entry(G2, 2)), None);
        b.link(sales, &entry(G3, 0), None);
        b.link(blocked, "", Some(1));
        let (rows, counts) = run(&b);
        let pc1 = rows_for(&rows, "PC1");
        let names: Vec<&str> = pc1.iter().map(|r| r.gpo_name.as_str()).collect();
        // enforced first, then nearest SOM first
        assert_eq!(
            names,
            ["Enforced at domain", "Sales policy", "Domain policy"]
        );
        assert_eq!(
            pc1.iter()
                .map(|r| r.precedence.unwrap())
                .collect::<Vec<_>>(),
            [1, 2, 3]
        );
        assert!(pc1[1].inheritance.starts_with("Inherited from OU=Sales"));
        assert_eq!(pc1[0].link, "DC=corp,DC=local");
        // the last gPLink entry is link order 1
        assert_eq!(pc1[0].link_order, Some(1));
        assert_eq!(pc1[2].link_order, Some(2));
        // PC2's OU blocks inheritance: only the enforced link reaches it
        let pc2 = rows_for(&rows, "PC2");
        assert_eq!(pc2.len(), 1);
        assert_eq!(pc2[0].gpo_name, "Enforced at domain");
        assert!(
            pc2[0]
                .inheritance
                .contains("block inheritance at OU=Blocked,OU=Sales,DC=corp,DC=local")
        );
        // PC3 in the domain root (CN containers would be skipped the same way)
        let pc3 = rows_for(&rows, "PC3");
        assert_eq!(pc3.len(), 2);
        assert_eq!(
            pc3[0].inheritance,
            "Linked to the object's container; enforced"
        );
        assert_eq!(counts[0].applies_computers, 2);
        assert_eq!(counts[1].applies_computers, 3);
        assert_eq!(counts[2].applies_computers, 1);
        assert!(
            pc1.iter()
                .all(|r| r.allowed_by.starts_with("Authenticated Users"))
        );
        assert_eq!(
            pc1[0].allowed_chain,
            "Authenticated Users (every authenticated account)"
        );
        assert_eq!(pc1[0].wmi_result, "No WMI filter");
        assert_eq!(pc1[0].host.evidence, "No host evidence");
    }

    #[test]
    fn cn_containers_are_not_soms_and_disabled_links_never_apply() {
        let mut b = Builder::new();
        let computers = b.object(1, "CN", "Computers", Kind::Container);
        b.computer(computers, "PC1", 1001);
        b.gpo(G1, "On CN=Computers", 1);
        b.gpo(G2, "Disabled link", 1);
        b.gpo(G3, "Disabled and enforced", 1);
        b.link(computers, &entry(G1, 0), None);
        b.link(1, &format!("{}{}", entry(G2, 1), entry(G3, 3)), None);
        let (rows, counts) = run(&b);
        assert!(rows.is_empty());
        assert_eq!(counts.iter().map(|c| c.in_scope_computers).sum::<u64>(), 0);
    }

    #[test]
    fn disabled_and_empty_halves() {
        let mut b = Builder::new();
        b.user(1, "alice", 1101);
        b.computer(1, "PC1", 1001);
        let both = b.gpo(G1, "Both halves", (2 << 16) | 3);
        let computer_off = b.gpo(G2, "Computer half disabled", (2 << 16) | 3);
        b.dir.gpos[computer_off].flags = Some(2);
        let empty_user = b.gpo(G3, "No user settings", 4);
        let _ = both;
        b.link(
            1,
            &format!("{}{}{}", entry(G1, 0), entry(G2, 0), entry(G3, 0)),
            None,
        );
        let (rows, counts) = run(&b);
        let alice: Vec<_> = rows_for(&rows, "alice")
            .iter()
            .map(|r| r.gpo_name.clone())
            .collect();
        // the last gPLink entry has the highest precedence
        assert_eq!(alice, ["Computer half disabled", "Both halves"]);
        let pc: Vec<_> = rows_for(&rows, "PC1")
            .iter()
            .map(|r| r.gpo_name.clone())
            .collect();
        assert_eq!(pc, ["No user settings", "Both halves"]);
        assert_eq!(counts[1].half_disabled, 1);
        assert_eq!(counts[empty_user].half_empty, 1);
        assert!(
            rows.iter()
                .all(|r| r.half == if r.sam == "alice" { "User" } else { "Computer" })
        );
        // a user version in GPT.INI makes the half not empty
        let sysvol = HashMap::from([(b.dir.gpos[empty_user].object, (1 << 16) | 4)]);
        let (rows, _) = run_with(&b, &sysvol, None);
        assert!(
            rows_for(&rows, "alice")
                .iter()
                .any(|r| r.gpo_name == "No user settings")
        );
    }

    #[test]
    fn security_filtering_with_nested_and_primary_groups_and_denies() {
        let mut b = Builder::new();
        let alice = b.user(1, "alice", 1101);
        let bob = b.user(1, "bob", 1102);
        let carol = b.user(1, "carol", 1103);
        let pc = b.computer(1, "PC1", 1001);
        let outer = b.group(1, "Outer", 2001);
        let inner = b.group(1, "Inner", 2002);
        let blocked = b.group(1, "Blocked", 2003);
        b.member(outer, inner);
        b.member(inner, alice);
        b.member(blocked, bob);
        b.member(inner, bob);
        let gpo = b.gpo(G1, "Filtered", (1 << 16) | 1);
        let (outer_sid, blocked_sid) = (b.sid_of(outer), b.sid_of(blocked));
        let aces = b.aces(gpo);
        aces.retain(|a| a.sid.as_deref() != Some("S-1-5-11"));
        aces.push(allow("S-1-5-11", 0x0002_0094, None));
        aces.insert(0, deny(&blocked_sid, 0x100, Some(APPLY_GROUP_POLICY)));
        aces.push(allow(&outer_sid, 0x100, Some(APPLY_GROUP_POLICY)));
        aces.push(allow(
            &format!("{DOMAIN_SID}-515"),
            0x100,
            Some(APPLY_GROUP_POLICY),
        ));
        b.link(1, &entry(G1, 0), None);
        let (rows, counts) = run(&b);
        let a = rows_for(&rows, "alice");
        assert_eq!(a[0].status, "Applies");
        assert_eq!(a[0].allowed_chain, "alice -> CORP\\Inner -> CORP\\Outer");
        assert!(a[0].notes.contains("Read granted to Authenticated Users"));
        let bo = rows_for(&rows, "bob");
        assert_eq!(bo[0].status, "Denied (Apply Group Policy)");
        assert!(bo[0].denied_by.contains("Blocked"));
        assert!(bo[0].denied_by.ends_with("bob -> CORP\\Blocked"));
        assert!(rows_for(&rows, "carol").is_empty());
        let p = rows_for(&rows, "PC1");
        assert_eq!(
            p[0].allowed_chain,
            "PC1$ -> CORP\\Domain Computers (primary group)"
        );
        assert_eq!(counts[0].denied, 1);
        assert_eq!(counts[0].not_granted, 1);
        let _ = (carol, pc);
    }

    #[test]
    fn ace_order_inherit_only_and_owner_rights() {
        let mut b = Builder::new();
        b.user(1, "alice", 1101);
        let gpo = b.gpo(G1, "Order", 1 << 16);
        let aces = b.aces(gpo);
        aces.clear();
        // an allow before a deny wins (non-canonical order is evaluated as stored)
        aces.push(allow("S-1-5-11", 0x0002_0094, None));
        aces.push(allow("S-1-5-11", 0x100, Some(APPLY_GROUP_POLICY)));
        aces.push(deny("S-1-1-0", 0x100, Some(APPLY_GROUP_POLICY)));
        b.link(1, &entry(G1, 0), None);
        let (rows, _) = run(&b);
        assert_eq!(rows[0].status, "Applies");
        // inherit-only entries don't apply to the GPO itself
        let aces = b.aces(gpo);
        aces.clear();
        let mut io = allow("S-1-5-11", 0x10000000, None);
        io.flags = ACE_INHERIT_ONLY;
        aces.push(io);
        let (rows, counts) = run(&b);
        assert!(rows.is_empty());
        assert_eq!(counts[0].not_granted, 1);
        // GENERIC_ALL grants both rights; CREATOR OWNER matches nobody
        let aces = b.aces(gpo);
        aces.clear();
        aces.push(allow("S-1-3-0", 0x10000000, None));
        let (rows, _) = run(&b);
        assert!(rows.is_empty());
        let aces = b.aces(gpo);
        aces.push(allow("S-1-1-0", 0x10000000, None));
        let (rows, _) = run(&b);
        assert_eq!(rows[0].allowed_by, "Everyone (S-1-1-0)");
        // a deny of Read stops it too
        let aces = b.aces(gpo);
        aces.insert(0, deny("S-1-5-11", 0x10, None));
        let (rows, _) = run(&b);
        assert_eq!(rows[0].status, "Denied (Read)");
        // an unrestricted DACL lets everyone apply it
        b.dir.gpos[gpo].security = Some(Ok(Security {
            owner: None,
            dacl: Dacl::Unrestricted,
        }));
        let (rows, _) = run(&b);
        assert_eq!(rows[0].allowed_chain, "the GPO has no DACL");
    }

    #[test]
    fn domain_controllers_get_enterprise_dcs_and_builtin_groups() {
        let mut b = Builder::new();
        let dcs = b.ou(1, "Domain Controllers");
        let dc = b.principal(
            dcs,
            "DC1",
            Kind::Computer,
            &format!("{DOMAIN_SID}-1000"),
            Some(516),
        );
        b.dir.principals.get_mut(&dc).unwrap().uac = Some(0x82000);
        let pc = b.computer(1, "PC1", 1001);
        let admins = b.principal(1, "Administrators", Kind::Group, "S-1-5-32-544", None);
        b.member(admins, dc);
        b.member(admins, pc);
        let gpo = b.gpo(G1, "DC only", 1);
        let aces = b.aces(gpo);
        aces.clear();
        aces.push(allow("S-1-5-9", 0x0002_0094, None));
        aces.push(allow("S-1-5-32-544", 0x100, Some(APPLY_GROUP_POLICY)));
        b.link(1, &entry(G1, 0), None);
        let (rows, _) = run(&b);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].sam, "DC1$");
        assert_eq!(rows[0].domain_controller, Some(true));
        assert_eq!(rows[0].allowed_chain, "DC1$ -> BUILTIN\\Administrators");
        assert!(rows[0].notes.contains("Domain controller"));
    }

    #[test]
    fn deleted_objects_orphaned_links_and_deleted_gpos_never_apply() {
        let mut b = Builder::new();
        let gone = b.user(1, "gone", 1101);
        b.dir.objects[gone as usize].deleted = true;
        b.user(1, "alice", 1102);
        let deleted_gpo = b.gpo(G1, "Deleted GPO", 1 << 16);
        let object = b.dir.gpos[deleted_gpo].object;
        b.dir.objects[object as usize].deleted = true;
        b.link(1, &format!("{}{}", entry(G1, 0), entry(G2, 0)), None);
        let (rows, counts) = run(&b);
        assert!(rows.is_empty());
        assert_eq!(counts[0].in_scope_users, 0);
    }

    #[test]
    fn a_gpo_linked_twice_appears_once_at_its_highest_link() {
        let mut b = Builder::new();
        let ou = b.ou(1, "Staff");
        b.user(ou, "alice", 1101);
        b.gpo(G1, "Twice", 1 << 16);
        b.link(1, &entry(G1, 0), None);
        b.link(ou, &entry(G1, 0), None);
        let (rows, counts) = run(&b);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].link, "OU=Staff,DC=corp,DC=local");
        assert_eq!(
            rows[0].all_links,
            "OU=Staff,DC=corp,DC=local | DC=corp,DC=local"
        );
        assert_eq!(counts[0].in_scope_users, 1);
    }

    #[test]
    fn wmi_filters_are_estimated_for_computers_only() {
        let mut b = Builder::new();
        let pc = b.computer(1, "PC1", 1001);
        {
            let p = b.dir.principals.get_mut(&pc).unwrap();
            p.operating_system = Some("Windows 10 Pro".into());
            p.operating_system_version = Some("10.0 (19045)".into());
        }
        let old = b.computer(1, "PC2", 1002);
        {
            let p = b.dir.principals.get_mut(&old).unwrap();
            p.operating_system = Some("Windows 7 Professional".into());
            p.operating_system_version = Some("6.1 (7601)".into());
        }
        b.computer(1, "PC3", 1003);
        b.user(1, "alice", 1101);
        let gpo = b.gpo(G1, "Windows 10 only", (1 << 16) | 1);
        let som = b.object(
            1,
            "CN",
            "{AAAAAAAA-0000-0000-0000-000000000001}",
            Kind::WmiFilter,
        );
        b.dir.wmi_filters.push(WmiFilter {
            object: som,
            id: Some("{AAAAAAAA-0000-0000-0000-000000000001}".into()),
            name: Some("Win10".into()),
            queries: Some({
                let q = "SELECT * FROM Win32_OperatingSystem WHERE Version LIKE '10.%'";
                format!("1;3;10;{};WQL;root\\CIMv2;{q};", q.len())
            }),
            ..WmiFilter::default()
        });
        b.dir.gpos[gpo].wql_filter =
            Some("[corp.local;{aaaaaaaa-0000-0000-0000-000000000001};0]".into());
        b.link(1, &entry(G1, 0), None);
        let (rows, counts) = run(&b);
        let get = |n: &str| rows_for(&rows, n)[0].wmi_result.clone();
        assert_eq!(get("PC1"), "Pass (estimated from AD)");
        assert_eq!(get("PC2"), "Fail (estimated from AD)");
        assert!(get("PC3").starts_with("Unknown:"));
        assert_eq!(
            get("alice"),
            "Unknown: depends on the computer the user logs on to"
        );
        assert!(
            rows_for(&rows, "PC1")[0]
                .wmi_basis
                .contains("Version=10.0.19045")
        );
        // a Fail estimate keeps its row
        assert_eq!(rows.len(), 4);
        assert_eq!(
            (
                counts[0].wmi_pass,
                counts[0].wmi_fail,
                counts[0].wmi_unknown
            ),
            (1, 1, 2)
        );
        // a filter missing from the database
        b.dir.gpos[gpo].wql_filter =
            Some("[corp.local;{BBBBBBBB-0000-0000-0000-000000000001};0]".into());
        let (rows, _) = run(&b);
        assert!(
            rows_for(&rows, "PC1")[0]
                .wmi_result
                .contains("isn't in the database")
        );
    }

    #[test]
    fn ms16_072_note_when_computers_cant_read() {
        let mut b = Builder::new();
        let alice = b.user(1, "alice", 1101);
        let gpo = b.gpo(G1, "Users only", 1 << 16);
        let sid = b.sid_of(alice);
        let aces = b.aces(gpo);
        aces.clear();
        aces.push(allow(&sid, 0x0002_0094, None));
        aces.push(allow(&sid, 0x100, Some(APPLY_GROUP_POLICY)));
        b.link(1, &entry(G1, 0), None);
        let (rows, _) = run(&b);
        assert!(rows[0].notes.contains("MS16-072"));
    }

    #[test]
    fn duplicate_entries_in_one_gplink_count_once() {
        let mut b = Builder::new();
        b.user(1, "alice", 1101);
        b.gpo(G1, "Linked twice here", 1 << 16);
        let lower = entry(&G1.to_ascii_lowercase(), 0);
        b.link(1, &format!("{}{}", entry(G1, 0), lower), None);
        let (rows, counts) = run(&b);
        assert_eq!(rows.len(), 1);
        // the last entry has link order 1
        assert_eq!(rows[0].link_order, Some(1));
        assert_eq!(rows[0].all_links, "DC=corp,DC=local");
        assert_eq!(counts[0].in_scope_users, 1);
        assert_eq!(counts[0].applies_users, 1);
    }

    pub(crate) const DDP: &str = "31B2F340-016D-11D2-945F-00C04FB984F9";
    pub(crate) const CHILD_SID: &str = "S-1-5-21-9-9-9";

    /// A global catalog's partial copy of a child domain whose Default Domain Policy has the
    /// same GUID as this domain's.
    #[test]
    fn partial_replicas_and_default_gpo_guids() {
        let mut b = Builder::new();
        let child = b.domain(1, "child", "child.corp.local", CHILD_SID, true);
        // the child's copy first, as a global catalog often stores it
        let child_ddp = b.gpo_in(child, DDP, "Default Domain Policy (child)", (1 << 16) | 7);
        let child_g1 = b.gpo_in(child, G1, "Child policy", (1 << 16) | 1);
        let own_ddp = b.gpo(DDP, "Default Domain Policy (corp)", (1 << 16) | 3);
        let branch = b.ou(1, "Branch");
        b.user(1, "alice", 1101);
        b.computer(branch, "PC1", 1001);
        b.principal(
            child,
            "carol",
            Kind::User,
            &format!("{CHILD_SID}-1105"),
            Some(513),
        );
        b.link(1, &entry(DDP, 0), None);
        b.link(
            child,
            &format!("[LDAP://cn={{{DDP}}},cn=policies,cn=system,DC=child,DC=corp,DC=local;0]"),
            None,
        );
        // a link from this domain to the child's GPO: its settings aren't in this database
        b.link(
            branch,
            &format!("[LDAP://cn={{{G1}}},cn=policies,cn=system,DC=child,DC=corp,DC=local;0]"),
            None,
        );
        assert!(b.dir.is_partial(b.dir.gpos[child_ddp].object));
        assert_eq!(
            b.dir.domain_key(b.dir.gpos[child_ddp].object),
            "child.corp.local"
        );
        let index = gpo_index(&b.dir);
        assert_eq!(index.find("corp.local", DDP), Some(own_ddp));
        assert_eq!(index.find("child.corp.local", DDP), Some(child_ddp));
        assert_eq!(index.find("", DDP), None, "two domains have this GUID");
        assert_eq!(index.find("", G1), Some(child_g1));

        let (rows, counts) = run(&b);
        assert!(
            rows.iter()
                .all(|r| r.gpo_name == "Default Domain Policy (corp)")
        );
        assert_eq!(rows_for(&rows, "alice").len(), 1);
        assert_eq!(rows_for(&rows, "PC1").len(), 1);
        assert!(rows_for(&rows, "carol").is_empty());
        assert_eq!(counts[own_ddp].applies_users, 1);
        assert_eq!(counts[own_ddp].applies_computers, 1);
        assert_eq!(counts[child_ddp], GpoCounts::default());
        assert_eq!(counts[child_g1], GpoCounts::default());
    }

    #[test]
    fn the_row_limit_keeps_counting() {
        let mut b = Builder::new();
        for i in 0..5 {
            b.user(1, &format!("u{i}"), 1100 + i);
        }
        b.gpo(G1, "Everyone", 1 << 16);
        b.link(1, &entry(G1, 0), None);
        let (rows, counts) = run_with(&b, &HashMap::new(), Some(2));
        assert_eq!(rows.len(), 2);
        assert_eq!(counts[0].applies_users, 5);
        assert_eq!(counts[0].rows_left_out, 3);
        let (rows, counts) = run_with(&b, &HashMap::new(), Some(0));
        assert!(rows.is_empty());
        assert_eq!(counts[0].applies_users, 5);
    }
}
