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

//! Reading an Active Directory database (`ntds.dit`) with the ESE reader of ys-srum-parser: what
//! `gpo-analysis` and `parse-ese ntds` share. Nothing is decrypted: the PEK and the password hashes
//! are never read.
//!
//! `datatable` holds one row per object (and per phantom: a reference to an object the database
//! doesn't hold). Its attribute columns are named `ATT<syntax letter><ATTRTYP>`; the ATTRTYP of
//! each attribute is read from the schema in the same table (attributeSchema rows:
//! lDAPDisplayName, attributeID and msDS-IntId), so only the schema's own attributes have to be
//! known in advance. `link_table` holds linked attributes (`member`, `serverReference`, …) with
//! their per-value replication metadata, and `sd_table` the security descriptors that
//! `nTSecurityDescriptor` refers to by number.
//!
//! Secrets: [`SECRET_ATTRIBUTES`] never get a column here, and the ESE reader's copy of their
//! values (it decodes whole records) is cleared from each row before the row is handed on. Their
//! values are encrypted with the PEK, which is never read.
//!
//! Times: GeneralizedTime attributes (whenCreated, whenChanged), the DSTIMEs of replication
//! metadata and the deletion times of `link_table` are seconds since 1601-01-01 UTC; LargeInteger
//! times (pwdLastSet, lastLogon, …) are FILETIMEs. All were checked against public samples.

use ese::{Database, Row, Table, Value};
use std::collections::{HashMap, HashSet};
use std::fmt::Write;

/// The schema attributes needed to read the schema itself: lDAPDisplayName, attributeID,
/// msDS-IntId, governsID, linkID and schemaIDGUID. These ATTRTYPs are those of the base schema
/// in every Active Directory (MS-ADTS); every other attribute is mapped from the schema.
const LDAP_DISPLAY_NAME: u32 = 131_532;
const ATTRIBUTE_ID: u32 = 131_102;
const MS_DS_INT_ID: u32 = 591_540;
const GOVERNS_ID: u32 = 131_094;
const LINK_ID: u32 = 131_122;
const SCHEMA_ID_GUID: u32 = 589_972;

/// What every object needs, read for every caller: its name, classes, deletion state and
/// instance type.
const BASE_ATTRIBUTES: &[(&str, u32)] = &[
    ("name", 589_825),
    ("objectClass", 0),
    ("isDeleted", 131_120),
    ("instanceType", 131_073),
];

/// Attributes that hold secrets or the keys to them, by lDAPDisplayName, with the base schema's
/// ATTRTYP where the attribute has one (LAPS is a schema extension, numbered per forest). They
/// are never mapped to a column, and their values are cleared from every row the reader returns.
pub const SECRET_ATTRIBUTES: &[(&str, Option<u32>)] = &[
    ("unicodePwd", Some(589_914)),
    ("dBCSPwd", Some(589_879)),
    ("ntPwdHistory", Some(589_918)),
    ("lmPwdHistory", Some(589_984)),
    ("supplementalCredentials", Some(589_949)),
    ("currentValue", Some(589_851)),
    ("priorValue", Some(589_924)),
    ("trustAuthIncoming", Some(589_953)),
    ("trustAuthOutgoing", Some(589_959)),
    ("initialAuthIncoming", Some(590_363)),
    ("initialAuthOutgoing", Some(590_364)),
    ("pekList", Some(590_689)),
    ("msDS-ExecuteScriptPassword", Some(591_607)),
    ("msDS-ManagedPassword", Some(592_020)),
    ("msFVE-RecoveryPassword", Some(591_788)),
    ("msFVE-KeyPackage", Some(591_823)),
    ("msTPM-OwnerInformation", Some(591_790)),
    ("msTPM-OwnerInformationTemp", Some(591_932)),
    ("msPKIDPAPIMasterKeys", Some(591_717)),
    ("msPKIAccountCredentials", Some(591_718)),
    ("userPassword", Some(35)),
    ("unixUserPassword", Some(591_734)),
    ("ms-Mcs-AdmPwd", None),
    ("msLAPS-Password", None),
    ("msLAPS-EncryptedPassword", None),
    ("msLAPS-EncryptedPasswordHistory", None),
    ("msLAPS-EncryptedDSRMPassword", None),
    ("msLAPS-EncryptedDSRMPasswordHistory", None),
];

/// Whether an lDAPDisplayName is one of [`SECRET_ATTRIBUTES`] (in any case, as LDAP compares
/// attribute names).
pub fn is_secret(name: &str) -> bool {
    SECRET_ATTRIBUTES
        .iter()
        .any(|(secret, _)| secret.eq_ignore_ascii_case(name))
}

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
        required_generations: None,
    })
}

// --- values -----------------------------------------------------------------------------------

/// A column's value in a row, `None` when NULL or when the column is unknown.
pub fn value(row: &Row, index: Option<usize>) -> Option<&Value> {
    let v = row.values.get(index?)?;
    (!v.is_null()).then_some(v)
}

/// The first value of a multi-value (ESE stores some single-valued attributes as one).
pub fn first(v: &Value) -> &Value {
    match v {
        Value::MultiValue(values) => values.first().unwrap_or(&Value::Null),
        other => other,
    }
}

pub fn text(row: &Row, index: Option<usize>) -> Option<String> {
    first(value(row, index)?).as_text().map(str::to_owned)
}

pub fn int(row: &Row, index: Option<usize>) -> Option<i64> {
    first(value(row, index)?).as_i64()
}

pub fn bytes(row: &Row, index: Option<usize>) -> Option<Vec<u8>> {
    first(value(row, index)?).as_bytes().map(<[u8]>::to_vec)
}

pub fn ints(row: &Row, index: Option<usize>) -> Vec<i64> {
    match value(row, index) {
        Some(Value::MultiValue(values)) => values.iter().filter_map(Value::as_i64).collect(),
        Some(v) => v.as_i64().into_iter().collect(),
        None => Vec::new(),
    }
}

/// Every text value of a multi-valued attribute, in stored order.
pub fn texts(row: &Row, index: Option<usize>) -> Vec<String> {
    match value(row, index) {
        Some(Value::MultiValue(values)) => values
            .iter()
            .filter_map(Value::as_text)
            .map(str::to_owned)
            .collect(),
        Some(v) => v.as_text().map(str::to_owned).into_iter().collect(),
        None => Vec::new(),
    }
}

/// The number at the end of an attribute column's name (`ATTm589825` → 589825).
pub fn column_attid(name: &str) -> Option<u32> {
    let rest = name.strip_prefix("ATT")?;
    let mut chars = rest.chars();
    chars.next().filter(char::is_ascii_lowercase)?;
    chars.as_str().parse().ok()
}

// --- schema and columns -------------------------------------------------------------------------

/// What the schema says.
#[derive(Default)]
pub struct Schema {
    /// ATTRTYP by lDAPDisplayName.
    pub attributes: HashMap<String, u32>,
    pub names: HashMap<u32, String>,
    /// linkID by lDAPDisplayName.
    pub links: HashMap<String, u32>,
    /// Class names by governsID.
    pub classes: HashMap<u32, String>,
    /// Names of schema objects by schemaIDGUID (lower case).
    pub guid_names: HashMap<String, String>,
}

impl Schema {
    /// An objectClass value's name.
    pub fn class_name(&self, id: i64) -> String {
        self.classes
            .get(&(id as u32))
            .cloned()
            .unwrap_or_else(|| format!("class {id}"))
    }

    /// The link base (`linkID / 2`, the number `link_table` keeps) of a linked attribute, with
    /// the base schema's link ID as a fallback.
    pub fn link_base(&self, name: &str, fallback: u32) -> u32 {
        self.links.get(name).copied().unwrap_or(fallback) / 2
    }
}

fn read_schema(db: &Database, table: &Table, problems: &mut Vec<String>) -> Schema {
    let by_attid = attids(table);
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
    // The schema's own numbers are not known yet: clear the secrets the base schema numbers.
    let secrets = secret_columns(&by_attid, &Schema::default());
    let Ok(rows) = db.rows(&table.name) else {
        return schema;
    };
    let mut rows = DataRows {
        rows,
        secrets: &secrets,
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

/// The attribute columns of a table by ATTRTYP.
fn attids(table: &Table) -> HashMap<u32, usize> {
    table
        .columns
        .iter()
        .enumerate()
        .filter_map(|(i, c)| Some((column_attid(&c.name)?, i)))
        .collect()
}

/// The columns of the secret attributes: those the schema numbers, and those of the base schema.
fn secret_columns(by_attid: &HashMap<u32, usize>, schema: &Schema) -> Vec<usize> {
    let mut ids: HashSet<u32> = SECRET_ATTRIBUTES.iter().filter_map(|(_, id)| *id).collect();
    for (name, attid) in &schema.attributes {
        if is_secret(name) {
            ids.insert(*attid);
        }
    }
    let mut columns: Vec<usize> = ids
        .iter()
        .filter_map(|id| by_attid.get(id).copied())
        .collect();
    columns.sort_unstable();
    columns
}

/// The rows of `datatable` with the secret attributes' values cleared.
pub struct DataRows<'r> {
    rows: ese::Rows<'r>,
    secrets: &'r [usize],
}

impl DataRows<'_> {
    pub fn problems(&self) -> &[String] {
        self.rows.problems()
    }
}

impl Iterator for DataRows<'_> {
    type Item = Row;

    fn next(&mut self) -> Option<Row> {
        let mut row = self.rows.next()?;
        for &i in self.secrets {
            if let Some(v) = row.values.get_mut(i) {
                *v = Value::Null;
            }
        }
        Some(row)
    }
}

/// `datatable`, its schema and the columns of the attributes a caller asked for.
pub struct Datatable<'d, 'a> {
    db: &'d Database<'a>,
    table: &'d Table,
    pub schema: Schema,
    pub dnt: usize,
    pub pdnt: usize,
    pub obj: Option<usize>,
    pub rdn_type: Option<usize>,
    pub ncdnt: Option<usize>,
    attributes: HashMap<&'static str, usize>,
    secrets: Vec<usize>,
}

/// What every object row says about the object's place: read by [`Datatable::base`].
#[derive(Clone, Debug, Default)]
pub struct Base {
    pub dnt: u32,
    pub pdnt: u32,
    /// A reference to an object the database doesn't hold (OBJ_col false).
    pub phantom: bool,
    pub rdn: String,
    /// `CN`, `OU`, `DC`, …
    pub rdn_type: String,
    /// objectClass, by name, as stored (the structural class first).
    pub classes: Vec<String>,
    pub deleted: bool,
    pub instance_type: Option<i64>,
    pub ncdnt: Option<u32>,
}

impl Base {
    pub fn has(&self, class: &str) -> bool {
        self.classes.iter().any(|c| c == class)
    }
}

impl<'d, 'a> Datatable<'d, 'a> {
    /// Read the schema and map the columns of `wanted` (lDAPDisplayName and the base schema's
    /// ATTRTYP, used when the schema doesn't name the attribute) and of the base attributes.
    ///
    /// # Errors
    /// When the database has no `datatable` or no DNT and PDNT columns: not an Active Directory
    /// database.
    pub fn open(
        db: &'d Database<'a>,
        wanted: &[(&'static str, u32)],
        problems: &mut Vec<String>,
    ) -> Result<Self, String> {
        let table = db
            .table("datatable")
            .ok_or("no datatable: not an Active Directory database")?;
        let schema = read_schema(db, table, problems);
        let by_attid = attids(table);
        let mut attributes = HashMap::new();
        let mut fallbacks = Vec::new();
        for (name, fallback) in BASE_ATTRIBUTES.iter().chain(wanted) {
            if is_secret(name) || attributes.contains_key(name) {
                continue;
            }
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
        let secrets = secret_columns(&by_attid, &schema);
        attributes.retain(|_, i| !secrets.contains(i));
        if !fallbacks.is_empty() {
            problems.push(format!(
                "The schema doesn't name {}; the base schema's attribute numbers were used",
                fallbacks.join(", ")
            ));
        }
        let index = |name: &str| table.column_index(name);
        Ok(Self {
            db,
            table,
            dnt: index("DNT_col")
                .ok_or("datatable has no DNT_col: not an Active Directory database")?,
            pdnt: index("PDNT_col").ok_or("datatable has no PDNT_col")?,
            obj: index("OBJ_col"),
            rdn_type: index("RDNtyp_col"),
            ncdnt: index("NCDNT_col"),
            schema,
            attributes,
            secrets,
        })
    }

    /// The column of an attribute asked for, if the table has one.
    pub fn column(&self, name: &str) -> Option<usize> {
        self.attributes.get(name).copied()
    }

    /// The table's rows, in key order, with the secrets cleared.
    ///
    /// # Errors
    /// When the table can't be read.
    pub fn rows(&self) -> Result<DataRows<'_>, String> {
        Ok(DataRows {
            rows: self.db.rows(&self.table.name).map_err(|e| e.to_string())?,
            secrets: &self.secrets,
        })
    }

    /// The object's DNT, parent, name, classes and state; `None` for a row without a DNT.
    pub fn base(&self, row: &Row) -> Option<Base> {
        let dnt = int(row, Some(self.dnt))? as u32;
        let pdnt = int(row, Some(self.pdnt)).unwrap_or(0) as u32;
        let phantom = self
            .obj
            .and_then(|i| row.values.get(i))
            .is_some_and(|v| match v {
                Value::Bool(b) => !b,
                v => v.as_i64() == Some(0),
            });
        let rdn = text(row, self.column("name")).unwrap_or_default();
        let rdn_type = int(row, self.rdn_type)
            .filter(|&t| t != 0 || pdnt != 0)
            .and_then(|t| self.schema.names.get(&(t as u32)).cloned())
            .map(|n| n.to_ascii_uppercase())
            .unwrap_or_default();
        let classes = ints(row, self.column("objectClass"))
            .into_iter()
            .map(|id| self.schema.class_name(id))
            .collect();
        let deleted =
            int(row, self.column("isDeleted")).unwrap_or(0) != 0 || rdn.contains("\nDEL:");
        Some(Base {
            dnt,
            pdnt,
            phantom,
            rdn,
            rdn_type,
            classes,
            deleted,
            instance_type: int(row, self.column("instanceType")),
            ncdnt: int(row, self.ncdnt).map(|d| d as u32),
        })
    }
}

// --- replication metadata -------------------------------------------------------------------------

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

/// replPropertyMetaData: a version, a count, then 48-byte entries (ATTRTYP, version, DSTIME,
/// originating invocation ID, originating USN, local USN). The layout was checked on every
/// object of the public samples.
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
    if data.len() < 16 || count > (data.len() - 16) / 48 {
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
pub fn retired_signatures(data: &[u8]) -> Vec<(String, Option<i64>)> {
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

// --- naming contexts and names ------------------------------------------------------------------

/// A `crossRef` of the configuration's Partitions container.
#[derive(Clone, Debug, Default)]
pub struct CrossRef {
    /// The DNT of the naming context's head.
    pub nc: u32,
    pub dns_root: Option<String>,
    pub netbios: Option<String>,
    pub system_flags: i64,
}

/// The domain naming contexts a database holds: each crossRef flagged as a domain
/// (FLAG_CR_NTDS_DOMAIN) whose nCName is an NC head here, with `true` for a global catalog's
/// read-only partial copy. `head` gives the instanceType of a DNT's object, `None` for a phantom
/// or an object that isn't there. Other domainDNS heads (DomainDnsZones, ForestDnsZones) are not
/// domains.
pub fn domain_contexts<'a>(
    cross_refs: &'a [CrossRef],
    full_replicas: &HashSet<u32>,
    head: impl Fn(u32) -> Option<Option<i64>>,
) -> Vec<(&'a CrossRef, bool)> {
    cross_refs
        .iter()
        .filter(|c| c.system_flags & 2 != 0)
        .filter_map(|c| {
            let read_only = domain_replica(head(c.nc)?)?;
            Some((c, read_only && !full_replicas.contains(&c.nc)))
        })
        .collect()
}

/// How the database holds a domain naming context, from its head's instanceType
/// ([MS-ADTS] 6.1.1.2.1.1.2.1): `Some(false)` writable (the domain controller's own domain),
/// `Some(true)` read-only (full on an RODC or partial on a GC), `None` not an NC head.
pub fn domain_replica(instance_type: Option<i64>) -> Option<bool> {
    const NC_HEAD: i64 = 1;
    const WRITE: i64 = 4;
    let t = instance_type?;
    (t & NC_HEAD != 0).then_some(t & WRITE == 0)
}

/// `DC=c137,DC=local` → `c137.local`.
pub fn dn_to_dns(dn: &str) -> String {
    dn.split(',')
        .filter_map(|p| p.split_once('='))
        .filter(|(t, _)| t.trim().eq_ignore_ascii_case("DC"))
        .map(|(_, v)| v.trim().to_owned())
        .collect::<Vec<_>>()
        .join(".")
}

/// The distinguished name of object `start`, escaped as LDAP writes it (RFC 4514; `\0A` for the
/// newline of a deleted object's name). `node` gives an object's RDN type, RDN and parent; the
/// walk stops at the top of the tree, at an object without an RDN type, and after 512 levels.
pub fn dn<'n>(start: u32, node: impl Fn(u32) -> Option<(&'n str, &'n str, Option<u32>)>) -> String {
    let mut parts = Vec::new();
    let mut at = Some(start);
    while let Some(i) = at {
        let Some((rdn_type, rdn, parent)) = node(i) else {
            break;
        };
        if rdn_type.is_empty() || parts.len() >= 512 {
            break;
        }
        parts.push(format!("{rdn_type}={}", escape_rdn(rdn)));
        at = parent;
    }
    parts.join(",")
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

/// DSTIME (seconds since 1601-01-01 UTC). Reject unset times and years outside RFC 3339.
pub fn dstime(seconds: i64) -> Option<String> {
    if !(1..=265_046_774_399).contains(&seconds) {
        return None;
    }
    let unix = seconds.checked_sub(11_644_473_600)?;
    chrono::DateTime::from_timestamp(unix, 0)
        .map(|t| t.to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
}

/// A LargeInteger time (FILETIME, 100 ns since 1601-01-01 UTC) as RFC 3339 UTC. 0 (never), the
/// largest value (0x7FFFFFFFFFFFFFFF, never expires), negative values and anything past 9999 are
/// none.
pub fn large_integer_time(value: i64) -> Option<String> {
    u64::try_from(value)
        .ok()
        .and_then(crate::registry::filetime)
}

// --- link_table -----------------------------------------------------------------------------------

/// A linked value of `link_table`: `link` holds the forward link (a group's `member`) to
/// `backlink` (the member).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Link {
    pub link: u32,
    pub backlink: u32,
    /// `linkID / 2` of the attribute.
    pub base: u32,
    /// `link_deltime`: the value was removed (made absent), at this DSTIME. Linked value
    /// replication keeps a removed value until the tombstone lifetime has passed.
    pub removed: Option<i64>,
    /// `link_deactivetime`: the value is deactivated (set, but not in effect).
    pub deactivated: Option<i64>,
    /// The value's replication metadata (`link_metadata`), when it has any: values written
    /// before linked value replication was turned on have none.
    pub meta: Option<Result<LinkMeta, String>>,
}

impl Link {
    /// Whether the value is in effect: neither removed nor deactivated.
    pub fn active(&self) -> bool {
        self.removed.is_none() && self.deactivated.is_none()
    }
}

/// A linked value's replication metadata ([MS-DRSR] VALUE_META_DATA_EXT_V1, as `link_metadata`
/// stores it: timeCreated, then dwVersion padded to 8 bytes, timeChanged, the originating
/// invocation ID and USN).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LinkMeta {
    /// When the value was first added (DSTIME).
    pub created: i64,
    /// Odd while the value is present, even once removed: every add and removal counts one.
    pub version: u32,
    /// The last add or removal (DSTIME).
    pub changed: i64,
    pub invocation: String,
    pub originating_usn: i64,
}

/// Decode `link_metadata`: 48 bytes; longer values (later versions of the structure) keep the
/// same first 48.
pub fn link_metadata(data: &[u8]) -> Result<LinkMeta, String> {
    if data.len() < 48 {
        return Err(format!("link metadata of {} bytes", data.len()));
    }
    let i64_at = |at: usize| i64::from_le_bytes(data[at..at + 8].try_into().unwrap_or([0; 8]));
    Ok(LinkMeta {
        created: i64_at(0),
        version: u32::from_le_bytes([data[8], data[9], data[10], data[11]]),
        changed: i64_at(16),
        invocation: guid_text(&data[24..40]).unwrap_or_default(),
        originating_usn: i64_at(40),
    })
}

#[derive(Default)]
pub struct DirectoryLinks {
    pub values: Vec<Link>,
    pub own_dsa: Option<u32>,
    pub full_replicas: HashSet<u32>,
}

impl DirectoryLinks {
    fn push(&mut self, link: Link, full_base: u32) {
        if link.base != full_base {
            self.values.push(link);
        } else if Some(link.link) == self.own_dsa && link.active() {
            // MS-ADTS, nTDSDSA object: msDS-hasFullReplicaNCs names the full read-only
            // replicas of this DC. A neighbor's links tell us nothing about this copy.
            self.full_replicas.insert(link.backlink);
        }
    }
}

/// Read the requested linked attributes and the local DSA's replica list in one pass.
pub fn directory_links(
    db: &Database,
    schema: &Schema,
    bases: &[u32],
    problems: &mut Vec<String>,
) -> DirectoryLinks {
    let mut out = DirectoryLinks {
        own_dsa: own_dsa(db),
        ..Default::default()
    };
    let full_base = schema.link_base("msDS-hasFullReplicaNCs", 2104);
    let Some(table) = db.table("link_table") else {
        problems.push("no link_table: group memberships can't be read".into());
        return out;
    };
    let c = |n: &str| table.column_index(n);
    let (link, backlink, base, deleted, deactivated, metadata) = (
        c("link_DNT"),
        c("backlink_DNT"),
        c("link_base"),
        c("link_deltime"),
        c("link_deactivetime"),
        c("link_metadata"),
    );
    if link.is_none() || backlink.is_none() || base.is_none() {
        problems.push("link_table: missing link_DNT, backlink_DNT or link_base column".into());
        return out;
    }
    let mut rows = match db.rows(&table.name) {
        Ok(rows) => rows,
        Err(e) => {
            problems.push(format!("link_table: {e}"));
            return out;
        }
    };
    for row in &mut rows {
        let (Some(l), Some(b), Some(k)) = (int(&row, link), int(&row, backlink), int(&row, base))
        else {
            continue;
        };
        let k = k as u32;
        if k != full_base && !bases.contains(&k) {
            continue;
        }
        out.push(
            Link {
                link: l as u32,
                backlink: b as u32,
                base: k,
                removed: value(&row, deleted).map(|v| first(v).as_i64().unwrap_or(0)),
                deactivated: value(&row, deactivated).map(|v| first(v).as_i64().unwrap_or(0)),
                meta: bytes(&row, metadata).map(|m| link_metadata(&m)),
            },
            full_base,
        );
    }
    problems.extend(rows.problems().iter().map(|p| format!("link_table: {p}")));
    out
}

/// The DNT of the database's own DSA object (its domain controller's NTDS Settings), from
/// `hiddentable`.
pub fn own_dsa(db: &Database) -> Option<u32> {
    let table = db.table("hiddentable")?;
    let dsa = table.column_index("dsa_col");
    let mut rows = db.rows(&table.name).ok()?;
    rows.find_map(|row| int(&row, dsa))
        .and_then(|d| u32::try_from(d).ok())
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
        let refs = [
            CrossRef {
                nc: 10,
                system_flags: 3,
                ..CrossRef::default()
            },
            CrossRef {
                nc: 11,
                system_flags: 3,
                ..CrossRef::default()
            },
            // an application partition (DomainDnsZones): not flagged as a domain
            CrossRef {
                nc: 12,
                system_flags: 5,
                ..CrossRef::default()
            },
            // a domain whose head is a phantom here
            CrossRef {
                nc: 13,
                system_flags: 3,
                ..CrossRef::default()
            },
        ];
        let found = domain_contexts(&refs, &HashSet::new(), |dnt| match dnt {
            10 => Some(Some(5)),
            11 => Some(Some(1)),
            12 => Some(Some(5)),
            _ => None,
        });
        let found: Vec<(u32, bool)> = found.iter().map(|(c, p)| (c.nc, *p)).collect();
        assert_eq!(found, [(10, false), (11, true)]);

        // A read-only DC may also be a global catalog. Only its local active
        // msDS-hasFullReplicaNCs link changes the classification.
        let mut links = DirectoryLinks {
            own_dsa: Some(50),
            ..Default::default()
        };
        for (link, backlink, removed, deactivated) in [
            (50, 10, None, None),
            (51, 11, None, None),
            (50, 11, Some(1), None),
            (50, 11, None, Some(1)),
        ] {
            links.push(
                Link {
                    link,
                    backlink,
                    base: 1052,
                    removed,
                    deactivated,
                    ..Default::default()
                },
                1052,
            );
        }
        assert!(links.values.is_empty());
        let found = domain_contexts(&refs, &links.full_replicas, |dnt| {
            (dnt != 13).then_some(Some(1))
        });
        assert_eq!(
            found.iter().map(|(c, p)| (c.nc, *p)).collect::<Vec<_>>(),
            [(10, false), (11, true)]
        );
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
        let data = unhex(hex);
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

    fn unhex(hex: &str) -> Vec<u8> {
        (0..hex.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect()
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

    #[test]
    fn column_names_and_dns_names() {
        assert_eq!(column_attid("ATTm589825"), Some(589_825));
        assert_eq!(column_attid("ATTc0"), Some(0));
        assert_eq!(column_attid("DNT_col"), None);
        assert_eq!(column_attid("ATT589825"), None);
        assert_eq!(dn_to_dns("DC=C137,DC=local"), "C137.local");
    }

    #[test]
    fn link_metadata_of_added_and_removed_values() {
        // GOAD's member value of IIS_IUSRS for S-1-5-17: added 2025-12-18T17:18:51Z, removed
        // 2025-12-18T18:27:50Z (its link_deltime is the same second)
        let removed = unhex(
            "7bc8541f030000000200000000000000a6d8541f030000005f1de542ac0fc04f9406ed08b87a76ec0b51000000000000",
        );
        let meta = link_metadata(&removed).unwrap();
        assert_eq!(dstime(meta.created).unwrap(), "2025-12-18T17:18:51Z");
        assert_eq!(meta.version, 2);
        assert_eq!(meta.changed, 13_410_556_070);
        assert_eq!(dstime(meta.changed).unwrap(), "2025-12-18T18:27:50Z");
        assert_eq!(meta.invocation, "42e51d5f-0fac-4fc0-9406-ed08b87a76ec");
        assert_eq!(meta.originating_usn, 0x510b);
        // the museum's first member value: added once, still present
        let present = unhex(
            "793474150300000001000000000000007934741503000000f41b2d9efcb40c41af70a3eaad80a6730a30000000000000",
        );
        let meta = link_metadata(&present).unwrap();
        assert_eq!(meta.version, 1);
        assert_eq!(meta.created, meta.changed);
        assert!(link_metadata(&present[..47]).is_err());
        assert!(link_metadata(&[]).is_err());
        let link = Link {
            removed: Some(13_410_556_070),
            ..Link::default()
        };
        assert!(!link.active());
        assert!(Link::default().active());
    }

    #[test]
    fn directory_times_must_fit_the_exported_date_format() {
        assert_eq!(
            dstime(265_046_774_399).as_deref(),
            Some("9999-12-31T23:59:59Z")
        );
        assert_eq!(dstime(265_046_774_400), None);
    }

    #[test]
    fn large_integer_times_without_never() {
        assert_eq!(large_integer_time(0), None);
        assert_eq!(large_integer_time(i64::MAX), None);
        assert_eq!(large_integer_time(-1), None);
        assert_eq!(
            large_integer_time(134_105_559_090_000_000).as_deref(),
            Some("2025-12-18T18:25:09Z")
        );
    }

    #[test]
    fn distinguished_names_are_escaped_and_bounded() {
        let nodes = [
            ("DC", "local", None),
            ("DC", "c137", Some(0)),
            ("CN", "Smith, Rick", Some(1)),
            ("CN", "rick\nDEL:1234", Some(1)),
        ];
        let node = |i: u32| nodes.get(i as usize).map(|(t, r, p)| (*t, *r, *p));
        assert_eq!(dn(2, node), "CN=Smith\\, Rick,DC=c137,DC=local");
        assert_eq!(dn(3, node), "CN=rick\\0ADEL:1234,DC=c137,DC=local");
        assert_eq!(escape_rdn("Bird Man\nDEL:4b95"), "Bird Man\\0ADEL:4b95");
        assert_eq!(escape_rdn(" a,b+c#"), "\\ a\\,b\\+c#");
        assert_eq!(escape_rdn("#x "), "\\#x\\ ");
        // a loop stops after 512 levels
        let looped = |_: u32| Some(("CN", "x", Some(0)));
        assert_eq!(dn(0, looped).matches("CN=x").count(), 512);
    }

    #[test]
    fn secrets_are_known_by_name_in_any_case() {
        for name in [
            "unicodePwd",
            "SUPPLEMENTALCREDENTIALS",
            "ntPwdHistory",
            "msLAPS-Password",
        ] {
            assert!(is_secret(name), "{name}");
        }
        assert!(!is_secret("pwdLastSet"));
        assert!(!is_secret("userAccountControl"));
        // the base schema numbers of the secrets never map to a requested column
        let schema = Schema {
            attributes: HashMap::from([("ms-Mcs-AdmPwd".to_owned(), 600_000)]),
            ..Schema::default()
        };
        let by_attid = HashMap::from([(589_914, 7), (600_000, 9), (589_920, 3)]);
        assert_eq!(secret_columns(&by_attid, &schema), [7, 9]);
    }
}
