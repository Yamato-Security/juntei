// Copyright (C) 2026 Shirofune Security Co., Ltd.
// SPDX-License-Identifier: RPL-1.5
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

//! AD CS CRLs are published per CA key, independently of certificate requests. Keep
//! their own table so that an empty CRL is visible and requests are never duplicated.

use super::{
    Database, EseRow, Json, Parsed, Records, Skip, Source, Stats, Table, certificate, flag_names,
    int, rows, single, text, ticks, time_field,
};
use certificate::{children, element, only};
use serde_json::json;
use sha2::{Digest, Sha256};

const TABLE: &str = "CRLs";
const MAX_SERIALS: usize = 65_536;

/// A surviving AD CS publication table identifies a CA even if the Requests
/// catalog entry was lost. Do not accept a generic table called CRLs alone.
pub(super) fn identifies_ca(db: &Database<'_>) -> bool {
    db.table(TABLE).is_some_and(|table| {
        ["RowId", "RawCRL", "Number", "CRLPublishFlags"]
            .iter()
            .all(|name| table.column_index(name).is_some())
    })
}

pub(super) const HEADER: &[&str] = &[
    "CRL-RowID",
    "CRL-Number",
    "CA-KeyID",
    "Kind",
    "MinBase",
    "PartitionIndex",
    "EntryCount",
    "ThisUpdateTime",
    "NextUpdateTime",
    "ThisPublishTime",
    "NextPublishTime",
    "EffectiveTime",
    "PropagationCompleteTime",
    "LastPublishTime",
    "PublishAttempts",
    "PublishFlags",
    "PublishFlagsValue",
    "PublishStatusCode",
    "PublishError",
    "IssuerDN",
    "SerialNumbers",
    "RemovedSerialNumbers",
    "SHA256",
    "SourceFile",
    "Problems",
];

// MS-CSRA 3.1.1.4.1. Keep unknown bits and the original numeric value.
const FLAGS: &[(i64, &str)] = &[
    (0x1, "Base"),
    (0x2, "Delta"),
    (0x4, "Complete"),
    (0x8, "Shadow"),
    (0x10, "CA store error"),
    (0x20, "Bad URL"),
    (0x40, "Manual"),
    (0x80, "Signature error"),
    (0x100, "LDAP error"),
    (0x200, "File error"),
    (0x400, "FTP error"),
    (0x800, "HTTP error"),
    (0x1000, "Postponed after base LDAP error"),
    (0x2000, "Postponed after base file error"),
];

#[derive(Default, Debug)]
struct Contents {
    issuer: Option<String>,
    count: usize,
    serials: Vec<String>,
    removed: Vec<String>,
}

/// A delta can remove a certificate from the list (reason 8). Do not call every
/// serial in a CRL a revocation. RFC 5280 sections 5.1 and 5.3.1.
fn removed(extensions: &[u8]) -> Result<bool, String> {
    for ext in children(extensions)? {
        let fields = children(ext.body)?;
        if ext.tag != 0x30 || fields.first().is_none_or(|oid| oid.tag != 6) {
            return Err("invalid CRL entry extension".into());
        }
        if fields[0].body == [0x55, 0x1d, 0x15] {
            // 2.5.29.21, cRLReason
            let value = fields
                .last()
                .filter(|v| v.tag == 4)
                .ok_or("missing CRL reason")?;
            let reason = only(value.body, 0x0a, "CRL reason")?;
            if reason.body.len() != 1 {
                return Err("invalid CRL reason".into());
            }
            return Ok(reason.body == [8]);
        }
    }
    Ok(false)
}

/// Decode just the issuer and serials. Process one entry at a time, so even a long
/// list has bounded output. Preserve complete entries before a damaged one.
fn decode(der: &[u8], contents: &mut Contents) -> Result<(), String> {
    let list = children(only(der, 0x30, "CertificateList")?.body)?;
    let [tbs, algorithm, signature] = list.as_slice() else {
        return Err("incomplete CertificateList".into());
    };
    if tbs.tag != 0x30 || algorithm.tag != 0x30 || signature.tag != 3 {
        return Err("invalid CertificateList fields".into());
    }
    let fields = children(tbs.body)?;
    let mut items = fields.iter().copied().peekable();
    items.next_if(|e| e.tag == 2); // optional version
    items
        .next_if(|e| e.tag == 0x30)
        .ok_or("missing CRL signature algorithm")?;
    let issuer = items
        .next_if(|e| e.tag == 0x30)
        .ok_or("missing CRL issuer")?;
    contents.issuer = Some(certificate::name(issuer.body)?);
    certificate::time(items.next().ok_or("missing thisUpdate")?)?;
    if let Some(next) = items.next_if(|e| matches!(e.tag, 0x17 | 0x18)) {
        certificate::time(next)?;
    }
    if let Some(entries) = items.next_if(|e| e.tag == 0x30) {
        let mut rest = entries.body;
        while !rest.is_empty() {
            let (entry, tail) = element(rest)?;
            rest = tail;
            let fields = children(entry.body)?;
            if entry.tag != 0x30 || !matches!(fields.len(), 2 | 3) {
                return Err("invalid CRL entry".into());
            }
            let serial = fields[0];
            if serial.tag != 2 || serial.body.is_empty() || serial.body.len() > 128 {
                return Err("invalid CRL entry serial number".into());
            }
            certificate::time(fields[1])?;
            let removal = match fields.get(2) {
                None => false,
                Some(ext) if ext.tag == 0x30 => removed(ext.body)?,
                _ => return Err("invalid CRL entry extensions".into()),
            };
            contents.count += 1;
            if contents.count <= MAX_SERIALS {
                let serial = certificate::serial_number(serial.body);
                if removal {
                    contents.removed.push(serial.clone());
                }
                contents.serials.push(serial);
            }
        }
    }
    items.next_if(|e| e.tag == 0xa0); // CRL extensions
    if items.next().is_some() {
        return Err("unexpected TBSCertList field".into());
    }
    Ok(())
}

fn fields(row: &EseRow, table: &Table, source: &str) -> Vec<(&'static str, Json)> {
    let mut problems = Vec::new();
    let number = |key| int(row, table, key).map(|n| n & 0xffff_ffff);
    let id = number("RowId");
    if id.is_none() {
        problems.push("missing CRL row ID".into());
    }
    let count = number("Count");
    let base = number("MinBase");
    let flags = number("CRLPublishFlags");
    let kind = match (base, flags.map(|v| v & 3)) {
        (Some(0), _) | (None, Some(1)) => Some("Base"),
        (Some(_), _) | (None, Some(2)) => Some("Delta"),
        _ => None,
    };
    if matches!(
        (kind, flags.map(|v| v & 3)),
        (Some("Base"), Some(2)) | (Some("Delta"), Some(1)) | (_, Some(3))
    ) {
        problems.push("inconsistent CRL type flags and MinBase".into());
    }
    let mut contents = Contents::default();
    let hash = if let Some(raw) = single(row, table, "RawCRL", &mut problems)
        .and_then(ese::Value::as_bytes)
        .filter(|b| !b.is_empty())
    {
        if let Err(e) = decode(raw, &mut contents) {
            problems.push(format!("RawCRL: {e}"));
        } else if count.is_some_and(|n| n != contents.count as i64) {
            problems.push(format!(
                "RawCRL contains {} entries, unlike Count",
                contents.count
            ));
        }
        if contents.count > MAX_SERIALS {
            problems.push(format!(
                "only the first {MAX_SERIALS} serial numbers are shown"
            ));
        }
        Some(crate::util::hex_lower(&Sha256::digest(raw)))
    } else {
        problems.push("RawCRL is missing or unreadable".into());
        None
    };
    let error = text(row, table, "$CRLPublishError", &mut problems);
    let mut time = |column: &str| time_field(column, ticks(row, table, column), &mut problems);
    // The physical Windows column is misspelled "PropgationComplete".
    let propagation = if table.column_index("PropgationComplete").is_some() {
        time("PropgationComplete")
    } else {
        time("PropagationComplete")
    };
    let last_publish = if table.column_index("CRLLastPublished").is_some() {
        time("CRLLastPublished")
    } else {
        time("CRLLastPublish")
    };
    let values = [
        json!(id),
        json!(number("Number")),
        json!(number("NameId")),
        json!(kind),
        json!(base),
        json!(number("PartitionIndex").or_else(|| number("CRLPartitionIndex"))),
        json!(count),
        time("ThisUpdate"),
        time("NextUpdate"),
        time("ThisPublish"),
        time("NextPublish"),
        time("Effective"),
        propagation,
        last_publish,
        json!(number("CRLPublishAttempts")),
        json!(flags.map(|f| flag_names(FLAGS, f)).unwrap_or_default()),
        json!(flags),
        json!(number("CRLPublishStatusCode").map(|v| format!("0x{v:08x}"))),
        json!(error),
        json!(contents.issuer),
        json!(contents.serials),
        json!(contents.removed),
        json!(hash),
        json!(source),
        json!(problems.join("; ")),
    ];
    debug_assert_eq!(values.len(), HEADER.len());
    HEADER.iter().copied().zip(values).collect()
}

pub(super) fn read(
    db: &Database<'_>,
    source: &Source,
    output: &mut Option<Records>,
    stats: &mut Stats,
    parsed: &mut Parsed,
) -> Result<(), Skip> {
    let Some((mut rows, table)) = rows(db, TABLE) else {
        parsed.problems.push(if db.table(TABLE).is_some() {
            "CRLs table could not be opened".into()
        } else {
            "the database has no CRLs table".into()
        });
        return Ok(());
    };
    for row in rows.by_ref() {
        stats.crls += 1;
        let fields = fields(&row, table, &source.shown);
        if fields
            .last()
            .is_some_and(|(_, v)| v.as_str().is_some_and(|s| !s.is_empty()))
        {
            stats.crl_problems += 1;
        }
        if let Some(output) = output {
            output.write(fields).map_err(Skip::Write)?;
        }
    }
    parsed
        .problems
        .extend(rows.problems().iter().map(|p| format!("CRLs: {p}")));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tlv(tag: u8, data: &[u8]) -> Vec<u8> {
        assert!(data.len() < 128);
        [&[tag, data.len() as u8][..], data].concat()
    }

    const TIME: &[u8] = b"\x17\x0d261225120000Z";

    fn list(entries: &[u8]) -> Vec<u8> {
        let contents = [
            &b"\x02\x01\x01\x30\x00\x30\x00"[..], // version, algorithm, issuer
            TIME,
            &tlv(0x30, entries),
        ]
        .concat();
        tlv(
            0x30,
            &[tlv(0x30, &contents), b"\x30\x00\x03\x01\x00".to_vec()].concat(),
        )
    }

    #[test]
    fn a_removed_serial_is_distinct_from_an_ordinary_entry() {
        let first = tlv(0x30, &[&b"\x02\x02\x00\x80"[..], TIME].concat());
        let extensions = b"\x30\x0c\x30\x0a\x06\x03\x55\x1d\x15\x04\x03\x0a\x01\x08";
        let second = tlv(0x30, &[&b"\x02\x01\x7f"[..], TIME, extensions].concat());
        let der = list(&[first, second].concat());
        let mut contents = Contents::default();
        decode(&der, &mut contents).unwrap();
        assert_eq!(contents.count, 2);
        assert_eq!(contents.serials, ["80", "7f"]);
        assert_eq!(contents.removed, ["7f"]);
        for n in 0..der.len() {
            assert!(decode(&der[..n], &mut Contents::default()).is_err());
        }
    }

    #[test]
    fn a_bad_entry_keeps_the_earlier_serial_but_reports_damage() {
        let first = tlv(0x30, &[&b"\x02\x01\x01"[..], TIME].concat());
        let der = list(&[first, vec![0x30, 0]].concat());
        let mut contents = Contents::default();
        assert!(decode(&der, &mut contents).is_err());
        assert_eq!(contents.serials, ["01"]);
        assert!(contents.removed.is_empty());
    }
}
