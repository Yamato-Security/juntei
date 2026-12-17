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

//! Read an Active Directory database (`ntds.dit`) into a [`Directory`] with the ESE reader of
//! ys-srum-parser. Nothing is decrypted: password hashes and the PEK are never read.
//!
//! `datatable` holds one row per object (and per phantom). Its attribute columns are named
//! `ATT<syntax letter><ATTRTYP>`; the ATTRTYP of each attribute is read from the schema in the
//! same table (attributeSchema rows: lDAPDisplayName, attributeID and msDS-IntId), so only the
//! schema's own three attributes have to be known in advance. `link_table` holds linked
//! attributes (`member`, `serverReference`) and `sd_table` the security descriptors that
//! `nTSecurityDescriptor` refers to by number.
//!
//! Times: GeneralizedTime attributes (whenCreated, whenChanged) and the DSTIMEs of replication
//! metadata are seconds since 1601-01-01 UTC; both were checked against the public sample.

use super::model::*;
use ese::{Database, Row, Table, Value};
use std::collections::{HashMap, HashSet};

/// The schema attributes needed to read the schema itself: lDAPDisplayName, attributeID,
/// msDS-IntId, governsID, linkID and schemaIDGUID. These ATTRTYPs are those of the base schema
/// in every Active Directory (MS-ADTS); every other attribute is mapped from the schema.
const LDAP_DISPLAY_NAME: u32 = 131_532;
const ATTRIBUTE_ID: u32 = 131_102;
const MS_DS_INT_ID: u32 = 591_540;
const GOVERNS_ID: u32 = 131_094;
const LINK_ID: u32 = 131_122;
const SCHEMA_ID_GUID: u32 = 589_972;

/// The attributes read for each object, with the ATTRTYP of the base schema as a fallback when
/// the schema doesn't name them.
const ATTRIBUTES: &[(&str, u32)] = &[
    ("name", 589_825),
    ("objectClass", 0),
    ("objectGUID", 589_826),
    ("objectSid", 589_970),
    ("isDeleted", 131_120),
    ("lastKnownParent", 590_605),
    ("instanceType", 131_073),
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

/// The database header as ESE wrote it, read from the file's first page.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DbHeader {
    /// 2 dirty shutdown, 3 clean shutdown, …
    pub state: u32,
    pub consistent_time: Option<String>,
    pub attach_time: Option<String>,
    pub detach_time: Option<String>,
    /// The log generations of the consistent and attach positions.
    pub consistent_generation: Option<u32>,
    pub attach_generation: Option<u32>,
    pub required_generations: Option<(u32, u32)>,
}

impl DbHeader {
    pub fn dirty(&self) -> bool {
        self.state == 2
    }

    pub fn state_name(&self) -> String {
        match self.state {
            1 => "Just created".into(),
            2 => "Dirty shutdown".into(),
            3 => "Clean shutdown".into(),
            4 => "Being converted".into(),
            5 => "Force detach".into(),
            other => format!("Unknown ({other})"),
        }
    }
}

/// The header fields of an ESE database: the state at 0x34, the consistent (0x38, 0x40),
/// attach (0x48, 0x50) and detach (0x58) positions and times. A JET_LOGTIME is seconds,
/// minutes, hours, day, month, years since 1900, then a byte whose lowest bit says the time is
/// UTC; without it the time is the DC's local time and is shown without an offset.
pub fn header(data: &[u8]) -> Option<DbHeader> {
    let u32_at = |at: usize| {
        data.get(at..at + 4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    };
    if u32_at(4)? != 0x89ab_cdef {
        return None;
    }
    let time = |at: usize| -> Option<String> {
        let b = data.get(at..at + 8)?;
        let (second, minute, hour, day, month, year) = (b[0], b[1], b[2], b[3], b[4], b[5]);
        if month == 0 || month > 12 || day == 0 || day > 31 || hour > 23 || minute > 59 {
            return None;
        }
        let text = format!(
            "{:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}",
            1900 + u32::from(year)
        );
        Some(if b[6] & 1 != 0 {
            format!("{text}Z")
        } else {
            format!("{} (local time)", text.replace('T', " "))
        })
    };
    let generation = |at: usize| u32_at(at + 4).filter(|&g| g != 0);
    Some(DbHeader {
        state: u32_at(0x34)?,
        consistent_generation: generation(0x38),
        consistent_time: time(0x40),
        attach_time: time(0x48),
        attach_generation: generation(0x50),
        detach_time: time(0x58),
        required_generations: {
            let min = u32_at(296).unwrap_or_default();
            let max = u32_at(300).max(u32_at(416)).unwrap_or_default();
            (min != 0 && max >= min).then_some((min, max))
        },
    })
}

/// Column indexes of `datatable`.
struct Columns {
    dnt: usize,
    pdnt: usize,
    obj: Option<usize>,
    rdn_type: Option<usize>,
    ncdnt: Option<usize>,
    attributes: HashMap<&'static str, usize>,
}

impl Columns {
    fn get(&self, name: &str) -> Option<usize> {
        self.attributes.get(name).copied()
    }
}

/// What the schema says.
#[derive(Default)]
struct Schema {
    /// ATTRTYP by lDAPDisplayName.
    attributes: HashMap<String, u32>,
    names: HashMap<u32, String>,
    links: HashMap<String, u32>,
    classes: HashMap<u32, String>,
    guid_names: HashMap<String, String>,
}

fn value(row: &Row, index: Option<usize>) -> Option<&Value> {
    let v = row.values.get(index?)?;
    (!v.is_null()).then_some(v)
}

fn first(v: &Value) -> &Value {
    match v {
        Value::MultiValue(values) => values.first().unwrap_or(&Value::Null),
        other => other,
    }
}

fn text(row: &Row, index: Option<usize>) -> Option<String> {
    first(value(row, index)?).as_text().map(str::to_owned)
}

fn int(row: &Row, index: Option<usize>) -> Option<i64> {
    first(value(row, index)?).as_i64()
}

fn bytes(row: &Row, index: Option<usize>) -> Option<Vec<u8>> {
    first(value(row, index)?).as_bytes().map(<[u8]>::to_vec)
}

fn ints(row: &Row, index: Option<usize>) -> Vec<i64> {
    match value(row, index) {
        Some(Value::MultiValue(values)) => values.iter().filter_map(Value::as_i64).collect(),
        Some(v) => v.as_i64().into_iter().collect(),
        None => Vec::new(),
    }
}

/// The number at the end of an attribute column's name (`ATTm589825` → 589825).
fn column_attid(name: &str) -> Option<u32> {
    let rest = name.strip_prefix("ATT")?;
    let mut chars = rest.chars();
    chars.next().filter(char::is_ascii_lowercase)?;
    chars.as_str().parse().ok()
}

fn read_schema(db: &Database, table: &Table, problems: &mut Vec<String>) -> Schema {
    let by_attid: HashMap<u32, usize> = table
        .columns
        .iter()
        .enumerate()
        .filter_map(|(i, c)| Some((column_attid(&c.name)?, i)))
        .collect();
    let (ldn, attribute_id, int_id, governs, link, schema_guid) = (
        by_attid.get(&LDAP_DISPLAY_NAME).copied(),
        by_attid.get(&ATTRIBUTE_ID).copied(),
        by_attid.get(&MS_DS_INT_ID).copied(),
        by_attid.get(&GOVERNS_ID).copied(),
        by_attid.get(&LINK_ID).copied(),
        by_attid.get(&SCHEMA_ID_GUID).copied(),
    );
    let mut schema = Schema::default();
    if ldn.is_none() || attribute_id.is_none() {
        problems.push(
            "datatable has no lDAPDisplayName or attributeID column: the schema can't be read, so the base schema's attribute numbers are used".into(),
        );
        return schema;
    }
    let Ok(mut rows) = db.rows(&table.name) else {
        return schema;
    };
    for row in &mut rows {
        let Some(name) = text(&row, ldn) else {
            continue;
        };
        if let Some(id) = int(&row, attribute_id) {
            let attid = int(&row, int_id).unwrap_or(id) as u32;
            schema.names.insert(attid, name.clone());
            if let Some(link) = int(&row, link) {
                schema.links.insert(name.clone(), link as u32);
            }
            schema.attributes.insert(name.clone(), attid);
        }
        if let Some(id) = int(&row, governs) {
            schema.classes.insert(id as u32, name.clone());
        }
        if let Some(guid) = bytes(&row, schema_guid).and_then(|b| guid_text(&b)) {
            schema.guid_names.insert(guid, name);
        }
    }
    problems.extend(rows.problems().iter().map(|p| format!("datatable: {p}")));
    schema
}

fn columns(table: &Table, schema: &Schema, problems: &mut Vec<String>) -> Result<Columns, String> {
    let index = |name: &str| table.column_index(name);
    let by_attid: HashMap<u32, usize> = table
        .columns
        .iter()
        .enumerate()
        .filter_map(|(i, c)| Some((column_attid(&c.name)?, i)))
        .collect();
    let mut attributes = HashMap::new();
    let mut fallbacks = Vec::new();
    for (name, fallback) in ATTRIBUTES {
        let attid = match schema.attributes.get(*name) {
            Some(&a) => a,
            None => {
                if !schema.attributes.is_empty() {
                    fallbacks.push(*name);
                }
                *fallback
            }
        };
        if let Some(&i) = by_attid.get(&attid) {
            attributes.insert(*name, i);
        }
    }
    if !fallbacks.is_empty() {
        problems.push(format!(
            "The schema doesn't name {}; the base schema's attribute numbers were used",
            fallbacks.join(", ")
        ));
    }
    Ok(Columns {
        dnt: index("DNT_col")
            .ok_or("datatable has no DNT_col: not an Active Directory database")?,
        pdnt: index("PDNT_col").ok_or("datatable has no PDNT_col")?,
        obj: index("OBJ_col"),
        rdn_type: index("RDNtyp_col"),
        ncdnt: index("NCDNT_col"),
        attributes,
    })
}

/// replPropertyMetaData: a version, a count, then 48-byte entries (ATTRTYP, version, DSTIME,
/// originating invocation ID, originating USN, local USN). The layout was checked on every
/// object of the public sample.
pub fn replication_metadata(
    data: &[u8],
    names: &HashMap<u32, String>,
) -> Result<Vec<Meta>, String> {
    let u32_at = |at: usize| {
        data.get(at..at + 4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    };
    let i64_at = |at: usize| {
        data.get(at..at + 8)
            .map(|b| i64::from_le_bytes(b.try_into().unwrap_or([0; 8])))
    };
    let version = u32_at(0).ok_or("replication metadata is cut short")?;
    if version != 1 {
        return Err(format!("replication metadata of version {version}"));
    }
    let count = u32_at(8).ok_or("replication metadata is cut short")? as usize;
    if 16 + count.saturating_mul(48) > data.len() {
        return Err(format!(
            "replication metadata of {count} entries in {} bytes",
            data.len()
        ));
    }
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let at = 16 + i * 48;
        let attid = u32_at(at).unwrap_or(0);
        out.push(Meta {
            attid,
            attribute: names
                .get(&attid)
                .cloned()
                .unwrap_or_else(|| format!("ATTRTYP {attid}")),
            version: u32_at(at + 4).unwrap_or(0),
            time: i64_at(at + 8).unwrap_or(0),
            invocation: guid_text(&data[at + 16..at + 32]).unwrap_or_default(),
            originating_usn: i64_at(at + 32).unwrap_or(0),
            local_usn: i64_at(at + 40).unwrap_or(0),
        });
    }
    Ok(out)
}

/// retiredReplDSASignatures: a version, a count, then 32-byte entries (invocation ID, DSTIME
/// retired, USN).
fn retired_signatures(data: &[u8]) -> Vec<(String, Option<i64>)> {
    let count = data
        .get(8..12)
        .map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize);
    (0..count.min(1024))
        .filter_map(|i| {
            let at = 16 + i * 32;
            let id = guid_text(data.get(at..at + 16)?)?;
            let time = i64::from_le_bytes(data.get(at + 16..at + 24)?.try_into().ok()?);
            Some((id, Some(time)))
        })
        .collect()
}

/// Per-object data kept until the tree is known.
struct Pending {
    pdnt: u32,
    ncdnt: Option<u32>,
    instance_type: Option<i64>,
}

struct CrossRef {
    nc: u32,
    dns_root: Option<String>,
    netbios: Option<String>,
    system_flags: i64,
}

/// Read the database. `data` is the whole file (memory-mapped by the caller).
pub fn read(data: &[u8]) -> Result<Directory, String> {
    let db = Database::open(data).map_err(|e| e.to_string())?;
    // the caller reports the dirty state with the header's times
    let mut problems: Vec<String> = db
        .problems
        .iter()
        .filter(|p| !p.starts_with("dirty shutdown"))
        .cloned()
        .collect();
    let table = db
        .table("datatable")
        .ok_or("no datatable: not an Active Directory database")?;
    let schema = read_schema(&db, table, &mut problems);
    let cols = columns(table, &schema, &mut problems)?;
    let mut dir = Directory {
        guid_names: schema.guid_names.clone(),
        ..Directory::default()
    };
    let class_name = |id: i64| {
        schema
            .classes
            .get(&(id as u32))
            .cloned()
            .unwrap_or_else(|| format!("class {id}"))
    };
    let attr = |name: &str| cols.get(name);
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
    let mut rows = db.rows(&table.name).map_err(|e| e.to_string())?;
    for row in &mut rows {
        let Some(dnt) = int(&row, Some(cols.dnt)).map(|d| d as u32) else {
            continue;
        };
        let pdnt = int(&row, Some(cols.pdnt)).unwrap_or(0) as u32;
        let phantom = cols
            .obj
            .and_then(|i| row.values.get(i))
            .is_some_and(|v| match v {
                Value::Bool(b) => !b,
                v => v.as_i64() == Some(0),
            });
        let rdn = text(&row, attr("name")).unwrap_or_default();
        let rdn_type = int(&row, cols.rdn_type)
            .filter(|&t| t != 0 || pdnt != 0)
            .and_then(|t| schema.names.get(&(t as u32)).cloned())
            .map(|n| n.to_ascii_uppercase())
            .unwrap_or_default();
        let classes: Vec<String> = ints(&row, attr("objectClass"))
            .into_iter()
            .map(class_name)
            .collect();
        let has = |c: &str| classes.iter().any(|x| x == c);
        let deleted = int(&row, attr("isDeleted")).unwrap_or(0) != 0 || rdn.contains("\nDEL:");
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
        let instance_type = int(&row, attr("instanceType"));
        if instance_type.is_some_and(|t| t & 1 != 0) && !phantom {
            nc_heads.insert(
                dnt,
                (
                    bytes(&row, attr("objectSid")).and_then(|b| ntds_sid(&b)),
                    int(&row, attr("fSMORoleOwner")).map(|d| d as u32),
                ),
            );
        }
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
            rdn_type,
            kind,
            class: classes.first().cloned().unwrap_or_default(),
            deleted,
            phantom,
            domain: None,
        });
        pending.push(Pending {
            pdnt,
            ncdnt: int(&row, cols.ncdnt).map(|d| d as u32),
            instance_type,
        });
    }
    problems.extend(rows.problems().iter().map(|p| format!("datatable: {p}")));

    // The tree.
    for (i, p) in pending.iter().enumerate() {
        if p.pdnt != 0 && p.pdnt != dir.objects[i].dnt {
            dir.objects[i].parent = dir.by_dnt.get(&p.pdnt).copied();
        }
    }

    // Domain naming contexts: a crossRef flagged as a domain (FLAG_CR_NTDS_DOMAIN) whose
    // nCName is an NC head here. The domain controller's own domain is writable (instanceType
    // 4); a global catalog also holds read-only partial copies of the forest's other domains.
    // Other domainDNS heads (DomainDnsZones, ForestDnsZones) are containers.
    let mut domain_of_nc: HashMap<u32, u32> = HashMap::new();
    for cr in cross_refs.iter().filter(|c| c.system_flags & 2 != 0) {
        let Some(&object) = dir.by_dnt.get(&cr.nc) else {
            continue;
        };
        if dir.objects[object as usize].phantom {
            continue;
        }
        let Some(partial) = domain_replica(pending[object as usize].instance_type) else {
            continue;
        };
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

    // Security descriptors: nTSecurityDescriptor holds the sd_id of sd_table (8 bytes), or,
    // in databases from before Windows Server 2003, the descriptor itself.
    let mut wanted: HashMap<i64, Vec<usize>> = HashMap::new();
    for (gpo, raw) in &sd_ids {
        if raw.len() == 8 {
            let id = i64::from_le_bytes(raw[..8].try_into().unwrap_or([0; 8]));
            wanted.entry(id).or_default().push(*gpo);
        } else {
            dir.gpos[*gpo].security = Some(security(raw));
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

    // Linked attributes.
    let member_base = schema
        .links
        .get(MEMBER_LINK.0)
        .copied()
        .unwrap_or(MEMBER_LINK.1)
        / 2;
    let server_base = schema
        .links
        .get(SERVER_REFERENCE_LINK.0)
        .copied()
        .unwrap_or(SERVER_REFERENCE_LINK.1)
        / 2;
    let mut server_reference: HashMap<u32, u32> = HashMap::new();
    match db.table("link_table") {
        Some(links) => {
            let c = |n: &str| links.column_index(n);
            let (link, backlink, base, deactive) = (
                c("link_DNT"),
                c("backlink_DNT"),
                c("link_base"),
                c("link_deactivetime"),
            );
            if let Ok(mut rows) = db.rows("link_table") {
                for row in &mut rows {
                    let (Some(l), Some(b), Some(k)) =
                        (int(&row, link), int(&row, backlink), int(&row, base))
                    else {
                        continue;
                    };
                    let k = k as u32;
                    if k != member_base && k != server_base {
                        continue;
                    }
                    if value(&row, deactive).is_some() {
                        if k == member_base {
                            dir.deactivated_links += 1;
                        }
                        continue;
                    }
                    let (Some(&l), Some(&b)) =
                        (dir.by_dnt.get(&(l as u32)), dir.by_dnt.get(&(b as u32)))
                    else {
                        continue;
                    };
                    if k == member_base {
                        if let Some(p) = dir.principals.get_mut(&b) {
                            p.member_of.push(l);
                        }
                    } else {
                        server_reference.insert(l, b);
                    }
                }
                problems.extend(rows.problems().iter().map(|p| format!("link_table: {p}")));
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

/// `DC=c137,DC=local` → `c137.local`.
fn dn_to_dns(dn: &str) -> String {
    dn.split(',')
        .filter_map(|p| p.split_once('='))
        .filter(|(t, _)| t.trim().eq_ignore_ascii_case("DC"))
        .map(|(_, v)| v.trim().to_owned())
        .collect::<Vec<_>>()
        .join(".")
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

/// How the database holds a domain naming context, from its head's instanceType
/// ([MS-ADTS] 6.1.1.2.1.1.2.1): `Some(false)` writable (the domain controller's own domain),
/// `Some(true)` a global catalog's read-only partial replica, `None` not an NC head.
fn domain_replica(instance_type: Option<i64>) -> Option<bool> {
    const NC_HEAD: i64 = 1;
    const WRITE: i64 = 4;
    let t = instance_type?;
    (t & NC_HEAD != 0).then_some(t & WRITE == 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writable_domains_and_partial_replicas() {
        // the domain controller's own domain: NC head, writable (and the NC above it held)
        assert_eq!(domain_replica(Some(5)), Some(false));
        assert_eq!(domain_replica(Some(13)), Some(false));
        // a global catalog's copy of another domain: NC head, not writable
        assert_eq!(domain_replica(Some(1)), Some(true));
        assert_eq!(domain_replica(Some(9)), Some(true));
        // ordinary objects
        assert_eq!(domain_replica(Some(4)), None);
        assert_eq!(domain_replica(Some(0)), None);
        assert_eq!(domain_replica(None), None);
    }

    fn header_page(state: u32) -> Vec<u8> {
        let mut page = vec![0u8; 4096];
        page[4..8].copy_from_slice(&0x89ab_cdefu32.to_le_bytes());
        page[0x34..0x38].copy_from_slice(&state.to_le_bytes());
        page
    }

    #[test]
    fn dirty_and_clean_headers_and_their_times() {
        let mut dirty = header_page(2);
        // consistent 2020-09-18 23:10:50 UTC at generation 3, attach 2020-09-19 01:22:40 UTC
        dirty[0x38..0x40].copy_from_slice(&[0, 0, 0xf2, 2, 3, 0, 0, 0]);
        dirty[0x40..0x48].copy_from_slice(&[50, 10, 23, 18, 9, 120, 91, 0]);
        dirty[0x48..0x50].copy_from_slice(&[40, 22, 1, 19, 9, 120, 87, 6]);
        dirty[0x50..0x58].copy_from_slice(&[0x68, 2, 0xf4, 2, 4, 0, 0, 0]);
        let h = header(&dirty).unwrap();
        assert!(h.dirty());
        assert_eq!(h.state_name(), "Dirty shutdown");
        assert_eq!(h.consistent_time.as_deref(), Some("2020-09-18T23:10:50Z"));
        assert_eq!(h.attach_time.as_deref(), Some("2020-09-19T01:22:40Z"));
        assert_eq!(h.consistent_generation, Some(3));
        assert_eq!(h.attach_generation, Some(4));
        assert_eq!(h.detach_time, None);
        let mut clean = header_page(3);
        // a local time (no UTC flag)
        clean[0x58..0x60].copy_from_slice(&[1, 2, 3, 4, 5, 125, 0, 0]);
        let h = header(&clean).unwrap();
        assert!(!h.dirty());
        assert_eq!(h.state_name(), "Clean shutdown");
        assert_eq!(
            h.detach_time.as_deref(),
            Some("2025-05-04 03:02:01 (local time)")
        );
        assert!(header(&[0u8; 100]).is_none());
        assert!(header(&[]).is_none());
    }

    #[test]
    fn replication_metadata_entries() {
        // two entries of the public sample's Default Domain Policy
        let hex = "010000000000000002000000000000000000000001000000333474150300000\
                   0f41b2d9efcb40c41af70a3eaad80a673c516000000000000c5160000000000008d000900\
                   030000007936741503000000f41b2d9efcb40c41af70a3eaad80a673be31000000000000\
                   be31000000000000";
        let data: Vec<u8> = (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect();
        let names = HashMap::from([(589_965, "versionNumber".to_owned())]);
        let meta = replication_metadata(&data, &names).unwrap();
        assert_eq!(meta.len(), 2);
        assert_eq!(meta[0].attribute, "ATTRTYP 0");
        assert_eq!(meta[0].time, 13_244_838_963);
        assert_eq!(meta[0].invocation, "9e2d1bf4-b4fc-410c-af70-a3eaad80a673");
        assert_eq!(meta[1].attribute, "versionNumber");
        assert_eq!(meta[1].version, 3);
        assert_eq!(dstime(meta[1].time).unwrap(), "2020-09-17T18:05:45Z");
        assert_eq!(meta[1].originating_usn, 0x31be);
        assert!(replication_metadata(&data[..40], &names).is_err());
        assert!(replication_metadata(&[2, 0, 0, 0], &names).is_err());
    }

    #[test]
    fn retired_invocation_ids() {
        let mut data = vec![1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0];
        data.extend([
            0xf4, 0x1b, 0x2d, 0x9e, 0xfc, 0xb4, 0x0c, 0x41, 0xaf, 0x70, 0xa3, 0xea, 0xad, 0x80,
            0xa6, 0x73,
        ]);
        data.extend(13_244_941_492i64.to_le_bytes());
        data.extend(0x6004i64.to_le_bytes());
        let retired = retired_signatures(&data);
        assert_eq!(
            retired,
            [(
                "9e2d1bf4-b4fc-410c-af70-a3eaad80a673".to_owned(),
                Some(13_244_941_492)
            )]
        );
        assert!(retired_signatures(&data[..20]).is_empty());
    }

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
        let dir = read(&data).unwrap();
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

    #[test]
    fn column_names_and_dns_names() {
        assert_eq!(column_attid("ATTm589825"), Some(589_825));
        assert_eq!(column_attid("ATTc0"), Some(0));
        assert_eq!(column_attid("DNT_col"), None);
        assert_eq!(column_attid("ATT589825"), None);
        assert_eq!(dn_to_dns("DC=C137,DC=local"), "C137.local");
    }
}
