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

//! Read an Active Directory database (`ntds.dit`) into a [`Directory`] with the reader that
//! `gpo-analysis` and `parse-ese ntds` share ([`crate::ntds::db`]). Nothing is decrypted:
//! password hashes and the PEK are never read.
//!
//! `link_table` holds linked attributes (`member`, `serverReference`) and `sd_table` the security
//! descriptors that `nTSecurityDescriptor` refers to by number.

use super::model::*;
use crate::ntds::db::{
    self, CrossRef, Datatable, bytes, dn_to_dns, domain_contexts, int, retired_signatures, text,
};
pub use crate::ntds::db::{DbHeader, header, replication_metadata};
use ese::{Database, Row};
use std::collections::{HashMap, HashSet};

/// The attributes read for each object, with the ATTRTYP of the base schema as a fallback when
/// the schema doesn't name them.
const ATTRIBUTES: &[(&str, u32)] = &[
    ("objectGUID", 589_826),
    ("objectSid", 589_970),
    ("lastKnownParent", 590_605),
    ("whenCreated", 131_074),
    ("whenChanged", 131_075),
    ("replPropertyMetaData", 589_827),
    ("nTSecurityDescriptor", 131_353),
    ("displayName", 131_085),
    ("flags", 589_862),
    ("versionNumber", 589_965),
    ("gPCFileSysPath", 590_718),
    ("gPCMachineExtensionNames", 591_172),
    ("gPCUserExtensionNames", 591_173),
    ("gPCWQLFilter", 591_518),
    ("gPLink", 590_715),
    ("gPOptions", 590_716),
    ("sAMAccountName", 590_045),
    ("userAccountControl", 589_832),
    ("primaryGroupID", 589_922),
    ("operatingSystem", 590_187),
    ("operatingSystemVersion", 590_188),
    ("dNSHostName", 590_443),
    ("msWMI-ID", 591_451),
    ("msWMI-Name", 591_463),
    ("msWMI-Parm1", 591_506),
    ("msWMI-Parm2", 591_507),
    ("msWMI-Author", 591_447),
    ("msWMI-ChangeDate", 591_448),
    ("msWMI-CreationDate", 591_450),
    ("invocationId", 131_187),
    ("retiredReplDSASignatures", 590_497),
    ("nCName", 131_088),
    ("dnsRoot", 589_852),
    ("nETBIOSName", 589_911),
    ("systemFlags", 590_199),
    ("fSMORoleOwner", 590_193),
    ("rightsGuid", 590_164),
];

/// Linked attributes read from `link_table`, by name, with the base schema's link IDs.
const MEMBER_LINK: (&str, u32) = ("member", 2);
const SERVER_REFERENCE_LINK: (&str, u32) = ("serverReference", 94);

/// Per-object data kept until the tree is known.
struct Pending {
    pdnt: u32,
    ncdnt: Option<u32>,
    instance_type: Option<i64>,
}

/// Read the caller's database view, including any pages recovered in memory.
pub fn read(db: Database<'_>) -> Result<Directory, String> {
    // the caller reports the dirty state with the header's times
    let mut problems: Vec<String> = db
        .problems
        .iter()
        .filter(|p| !p.starts_with("dirty shutdown"))
        .cloned()
        .collect();
    let table = Datatable::open(&db, ATTRIBUTES, &mut problems)?;
    let schema = &table.schema;
    let mut dir = Directory {
        guid_names: schema.guid_names.clone(),
        ..Directory::default()
    };
    let attr = |name: &str| table.column(name);
    let meta_of = |row: &Row, problems: &mut Vec<String>, dn: &str| -> Vec<Meta> {
        match bytes(row, attr("replPropertyMetaData")) {
            Some(b) => replication_metadata(&b, &schema.names).unwrap_or_else(|e| {
                problems.push(format!("{dn}: {e}"));
                Vec::new()
            }),
            None => Vec::new(),
        }
    };

    let mut pending = Vec::new();
    let mut sd_ids: Vec<(usize, Vec<u8>)> = Vec::new();
    let mut cross_refs = Vec::new();
    let mut nc_heads: HashMap<u32, (Option<String>, Option<u32>)> = HashMap::new();
    let mut dsa_rows = Vec::new();
    let mut lkp: Vec<(usize, u32)> = Vec::new();
    let mut rows = table.rows()?;
    for row in &mut rows {
        let Some(base) = table.base(&row) else {
            continue;
        };
        let (dnt, phantom) = (base.dnt, base.phantom);
        let has = |c: &str| base.has(c);
        let kind = if phantom {
            Kind::Other
        } else if has("groupPolicyContainer") {
            Kind::Gpo
        } else if has("msWMI-Som") {
            Kind::WmiFilter
        } else if has("domainDNS") {
            Kind::Domain
        } else if has("organizationalUnit") {
            Kind::OrganizationalUnit
        } else if has("site") {
            Kind::Site
        } else if has("msDS-GroupManagedServiceAccount")
            || has("msDS-ManagedServiceAccount")
            || has("msDS-DelegatedManagedServiceAccount")
        {
            Kind::ServiceAccount
        } else if has("computer") {
            Kind::Computer
        } else if has("user") {
            Kind::User
        } else if has("group") {
            Kind::Group
        } else if has("foreignSecurityPrincipal") {
            Kind::ForeignPrincipal
        } else if has("nTDSDSA") {
            Kind::Dsa
        } else if has("container") || has("builtinDomain") || has("lostAndFound") {
            Kind::Container
        } else {
            Kind::Other
        };
        let index = dir.objects.len();
        let instance_type = base.instance_type;
        if instance_type.is_some_and(|t| t & 1 != 0) && !phantom {
            nc_heads.insert(
                dnt,
                (
                    bytes(&row, attr("objectSid")).and_then(|b| ntds_sid(&b)),
                    int(&row, attr("fSMORoleOwner")).map(|d| d as u32),
                ),
            );
        }
        let rdn = base.rdn.clone();
        let shown = || format!("{rdn} (DNT {dnt})");
        match kind {
            Kind::Gpo => {
                let sd = bytes(&row, attr("nTSecurityDescriptor"));
                if let Some(sd) = sd {
                    sd_ids.push((dir.gpos.len(), sd));
                }
                if let Some(parent) = int(&row, attr("lastKnownParent")) {
                    lkp.push((dir.gpos.len(), parent as u32));
                }
                dir.gpos.push(Gpo {
                    object: index as u32,
                    guid: rdn.split('\n').next().unwrap_or(&rdn).to_owned(),
                    display_name: text(&row, attr("displayName")),
                    flags: int(&row, attr("flags")).map(|f| f as u32),
                    version: int(&row, attr("versionNumber")).map(|v| v as u32),
                    file_sys_path: text(&row, attr("gPCFileSysPath")),
                    machine_extensions: text(&row, attr("gPCMachineExtensionNames")),
                    user_extensions: text(&row, attr("gPCUserExtensionNames")),
                    wql_filter: text(&row, attr("gPCWQLFilter")),
                    security: None,
                    created: int(&row, attr("whenCreated")),
                    changed: int(&row, attr("whenChanged")),
                    object_guid: bytes(&row, attr("objectGUID")).and_then(|b| guid_text(&b)),
                    meta: meta_of(&row, &mut problems, &shown()),
                    last_known_parent: None,
                });
            }
            Kind::WmiFilter => dir.wmi_filters.push(WmiFilter {
                object: index as u32,
                id: text(&row, attr("msWMI-ID")),
                name: text(&row, attr("msWMI-Name")),
                description: text(&row, attr("msWMI-Parm1")),
                author: text(&row, attr("msWMI-Author")),
                queries: text(&row, attr("msWMI-Parm2")),
                created: text(&row, attr("msWMI-CreationDate")),
                changed: text(&row, attr("msWMI-ChangeDate")),
                meta: meta_of(&row, &mut problems, &shown()),
            }),
            Kind::User
            | Kind::Computer
            | Kind::ServiceAccount
            | Kind::Group
            | Kind::ForeignPrincipal => {
                let sid = bytes(&row, attr("objectSid")).and_then(|b| ntds_sid(&b));
                if let Some(sid) = &sid {
                    dir.by_sid
                        .entry(sid.clone())
                        .or_default()
                        .push(index as u32);
                }
                dir.principals.insert(
                    index as u32,
                    Principal {
                        sid,
                        sam: text(&row, attr("sAMAccountName")),
                        uac: int(&row, attr("userAccountControl")).map(|v| v as u32),
                        primary_group: int(&row, attr("primaryGroupID")).map(|v| v as u32),
                        operating_system: text(&row, attr("operatingSystem")),
                        operating_system_version: text(&row, attr("operatingSystemVersion")),
                        dns_host_name: text(&row, attr("dNSHostName")),
                        member_of: Vec::new(),
                    },
                );
            }
            Kind::Dsa => {
                let mut invocations = Vec::new();
                if let Some(id) = bytes(&row, attr("invocationId")).and_then(|b| guid_text(&b)) {
                    invocations.push((id, None));
                }
                if let Some(b) = bytes(&row, attr("retiredReplDSASignatures")) {
                    invocations.extend(retired_signatures(&b));
                }
                // the DSA's first invocation ID is its objectGUID, retired or not
                if let Some(g) = bytes(&row, attr("objectGUID")).and_then(|b| guid_text(&b))
                    && !invocations.iter().any(|(i, _)| *i == g)
                {
                    invocations.push((g, None));
                }
                dsa_rows.push((
                    index,
                    invocations,
                    int(&row, attr("lastKnownParent")).map(|d| d as u32),
                ));
            }
            _ => {}
        }
        if has("crossRef")
            && let Some(nc) = int(&row, attr("nCName"))
        {
            cross_refs.push(CrossRef {
                nc: nc as u32,
                dns_root: text(&row, attr("dnsRoot")),
                netbios: text(&row, attr("nETBIOSName")),
                system_flags: int(&row, attr("systemFlags")).unwrap_or(0),
            });
        }
        if has("controlAccessRight")
            && let Some(guid) = text(&row, attr("rightsGuid"))
        {
            dir.guid_names.insert(
                guid.trim_matches(['{', '}']).to_ascii_lowercase(),
                text(&row, attr("displayName")).unwrap_or_else(|| rdn.clone()),
            );
        }
        let gp_link = text(&row, attr("gPLink"));
        let gp_options = int(&row, attr("gPOptions"));
        if gp_link.is_some() || gp_options.is_some() {
            let link_ids: HashSet<u32> = ["gPLink", "gPOptions"]
                .iter()
                .filter_map(|n| schema.attributes.get(*n).copied())
                .chain([590_715, 590_716])
                .collect();
            let meta = meta_of(&row, &mut problems, &shown())
                .into_iter()
                .filter(|m| link_ids.contains(&m.attid))
                .collect();
            dir.soms.push(Som {
                object: index as u32,
                gp_link,
                gp_options: gp_options.map(|o| o as u32),
                meta,
            });
        }
        dir.by_dnt.insert(dnt, index as u32);
        dir.objects.push(Object {
            dnt,
            parent: None,
            rdn,
            rdn_type: base.rdn_type,
            kind,
            class: base.classes.first().cloned().unwrap_or_default(),
            deleted: base.deleted,
            phantom,
            domain: None,
        });
        pending.push(Pending {
            pdnt: base.pdnt,
            ncdnt: base.ncdnt,
            instance_type,
        });
    }
    problems.extend(rows.problems().iter().map(|p| format!("datatable: {p}")));
    drop(rows);

    // The tree.
    for (i, p) in pending.iter().enumerate() {
        if p.pdnt != 0 && p.pdnt != dir.objects[i].dnt {
            dir.objects[i].parent = dir.by_dnt.get(&p.pdnt).copied();
        }
    }

    // Domain naming contexts. The domain controller's own domain is writable (instanceType 4); a
    // global catalog also holds read-only partial copies of the forest's other domains.
    let mut domain_of_nc: HashMap<u32, u32> = HashMap::new();
    let contexts = domain_contexts(&cross_refs, |dnt| {
        let object = *dir.by_dnt.get(&dnt)?;
        (!dir.objects[object as usize].phantom).then(|| pending[object as usize].instance_type)
    });
    for (cr, partial) in contexts {
        let object = dir.by_dnt[&cr.nc];
        let (sid, fsmo) = nc_heads.get(&cr.nc).cloned().unwrap_or((None, None));
        domain_of_nc.insert(cr.nc, dir.domains.len() as u32);
        dir.domains.push(Domain {
            object,
            dns_name: cr
                .dns_root
                .clone()
                .unwrap_or_else(|| dn_to_dns(&dir.dn(object))),
            netbios: cr.netbios.clone(),
            sid,
            pdc_computer: fsmo.and_then(|d| dir.by_dnt.get(&d).copied()),
            partial,
        });
    }
    if dir.domains.iter().all(|d| d.partial) {
        problems.push(
            "No writable domain naming context was found (no crossRef flagged as a domain): GPOs are listed, but scope can't be resolved".into(),
        );
    }
    for (i, p) in pending.iter().enumerate() {
        let object = &mut dir.objects[i];
        if object.kind == Kind::Domain && !domain_of_nc.contains_key(&object.dnt) {
            object.kind = Kind::Container;
        }
        object.domain = p.ncdnt.and_then(|nc| domain_of_nc.get(&nc).copied());
        if domain_of_nc.contains_key(&object.dnt) {
            object.domain = domain_of_nc.get(&object.dnt).copied();
        }
    }

    // Security descriptors: nTSecurityDescriptor holds the sd_id of sd_table (8 bytes).
    let mut wanted: HashMap<i64, Vec<usize>> = HashMap::new();
    for (gpo, raw) in &sd_ids {
        if raw.len() == 8 {
            let id = i64::from_le_bytes(raw[..8].try_into().unwrap_or([0; 8]));
            wanted.entry(id).or_default().push(*gpo);
        } else {
            dir.gpos[*gpo].security = Some(Err(format!(
                "nTSecurityDescriptor is {} bytes, not an 8-byte sd_id",
                raw.len()
            )));
        }
    }
    if !wanted.is_empty() {
        match db.table("sd_table") {
            Some(sd_table) => {
                let (id_col, value_col) = (
                    sd_table.column_index("sd_id"),
                    sd_table.column_index("sd_value"),
                );
                if let Ok(mut rows) = db.rows("sd_table") {
                    for row in &mut rows {
                        let Some(id) = int(&row, id_col) else {
                            continue;
                        };
                        if let Some(gpos) = wanted.remove(&id) {
                            let parsed = bytes(&row, value_col)
                                .map_or_else(|| Err("empty sd_value".to_owned()), |b| security(&b));
                            for gpo in gpos {
                                dir.gpos[gpo].security = Some(parsed.clone());
                            }
                        }
                    }
                    problems.extend(rows.problems().iter().map(|p| format!("sd_table: {p}")));
                }
            }
            None => problems.push("no sd_table: GPO permissions can't be read".into()),
        }
        for (id, gpos) in wanted {
            for gpo in gpos {
                dir.gpos[gpo].security =
                    Some(Err(format!("security descriptor {id} is not in sd_table")));
            }
        }
    }
    for (gpo, parent) in lkp {
        if let Some(&p) = dir.by_dnt.get(&parent) {
            dir.gpos[gpo].last_known_parent = Some(dir.dn(p));
        }
    }

    // Linked attributes. A removed value (linked value replication keeps it, marked with its
    // deletion time) and a deactivated one are not memberships.
    let member_base = schema.link_base(MEMBER_LINK.0, MEMBER_LINK.1);
    let server_base = schema.link_base(SERVER_REFERENCE_LINK.0, SERVER_REFERENCE_LINK.1);
    let mut server_reference: HashMap<u32, u32> = HashMap::new();
    match db::read_links(&db, &[member_base, server_base], &mut problems) {
        Some(links) => {
            for link in links {
                if !link.active() {
                    if link.base == member_base {
                        dir.deactivated_links += 1;
                    }
                    continue;
                }
                let (Some(&l), Some(&b)) =
                    (dir.by_dnt.get(&link.link), dir.by_dnt.get(&link.backlink))
                else {
                    continue;
                };
                if link.base == member_base {
                    if let Some(p) = dir.principals.get_mut(&b) {
                        p.member_of.push(l);
                    }
                } else {
                    server_reference.insert(l, b);
                }
            }
        }
        None => problems.push("no link_table: group memberships can't be read".into()),
    }

    // Domain controllers: NTDS Settings → its server (the parent, or the last known parent of a
    // deleted one) → the server's computer.
    for (index, invocations, last_parent) in dsa_rows {
        let object = &dir.objects[index];
        let server = if object.deleted {
            last_parent.and_then(|d| dir.by_dnt.get(&d).copied())
        } else {
            object.parent
        };
        let name = server
            .map(|s| dir.objects[s as usize].rdn.clone())
            .unwrap_or_else(|| "unknown domain controller".into());
        dir.dsas.push(Dsa {
            name,
            invocations,
            deleted: object.deleted,
        });
    }
    for d in 0..dir.domains.len() {
        // fSMORoleOwner names the PDC emulator's NTDS Settings
        let pdc = dir.domains[d].pdc_computer.and_then(|dsa| {
            let server = dir.objects[dsa as usize].parent?;
            server_reference.get(&server).copied()
        });
        dir.domains[d].pdc_computer = pdc;
    }

    dir.problems = problems;
    Ok(dir)
}

fn security(bytes: &[u8]) -> Result<Security, String> {
    use crate::security_descriptor::{ParsedAcl, parse};
    let parsed = parse(bytes)?;
    Ok(Security {
        owner: parsed.owner,
        dacl: match parsed.dacl {
            ParsedAcl::Absent | ParsedAcl::Null => Dacl::Unrestricted,
            ParsedAcl::Entries(entries) => Dacl::Entries(
                entries
                    .into_iter()
                    .map(|a| Ace {
                        kind: a.kind,
                        flags: a.flags,
                        mask: a.mask,
                        sid: a.sid,
                        object: a.object,
                        inherited_object: a.inherited_object,
                    })
                    .collect(),
            ),
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// For comparing with an independent reader: `JUNTEI_NTDS=<ntds.dit>
    /// JUNTEI_NTDS_DUMP=<out.json> cargo test dump_for_oracle -- --ignored`.
    #[test]
    #[ignore = "writes a dump of a database named by JUNTEI_NTDS"]
    fn dump_for_oracle() {
        let (Ok(input), Ok(output)) = (
            std::env::var("JUNTEI_NTDS"),
            std::env::var("JUNTEI_NTDS_DUMP"),
        ) else {
            return;
        };
        let data = std::fs::read(input).unwrap();
        let dir = read(Database::open(&data).unwrap()).unwrap();
        let principals: Vec<serde_json::Value> = dir
            .principals
            .iter()
            .map(|(i, p)| {
                serde_json::json!({
                    "dn": dir.dn(*i),
                    "kind": format!("{:?}", dir.object(*i).kind),
                    "deleted": dir.object(*i).deleted,
                    "sid": p.sid, "sam": p.sam, "uac": p.uac, "pgid": p.primary_group,
                    "os": p.operating_system, "osv": p.operating_system_version,
                    "member_of": p.member_of.iter().map(|g| dir.dn(*g)).collect::<Vec<_>>(),
                })
            })
            .collect();
        let dump = serde_json::json!({
            "objects": dir.objects.len(),
            "phantoms": dir.objects.iter().filter(|o| o.phantom).count(),
            "deleted": dir.objects.iter().enumerate().filter(|(_, o)| o.deleted).map(|(i, _)| dir.dn(i as u32)).collect::<Vec<_>>(),
            "principals": principals,
            "domains": dir.domains.iter().map(|d| serde_json::json!({"dn": dir.dn(d.object), "dns": d.dns_name, "netbios": d.netbios, "sid": d.sid})).collect::<Vec<_>>(),
            "dsas": dir.dsas.iter().map(|d| serde_json::json!({"name": d.name, "invocations": d.invocations})).collect::<Vec<_>>(),
            "deactivated_links": dir.deactivated_links,
            "problems": dir.problems,
        });
        std::fs::write(output, serde_json::to_string_pretty(&dump).unwrap()).unwrap();
    }
}
