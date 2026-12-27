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

//! `parse-ese certlog`: the database of an Active Directory Certificate Services certification
//! authority.
//!
//! An enterprise or standalone CA keeps every certificate request in an ESE database,
//! `%SystemRoot%\System32\CertLog\<CA name>.edb` unless its `DBDirectory` setting moved it, with
//! the transaction logs `edb*.log` and the checkpoint `edb.chk` beside it or at the paths in
//! `DBLogDirectory` and `DBSystemDirectory`. The `Requests` table
//! holds one row per request (who asked, when, what became of it), `Certificates` the issued
//! certificate and the CA's view of its subject, `RequestAttributes` the name-value pairs that
//! came with the request, and `CertificateExtensions` the extensions of the certificate (or of a
//! request that was not issued). One record is written per request, joined with the other three
//! tables by `RequestID`, and the issued certificate is decoded for its serial number, validity,
//! subject alternative names, key usages and the SID extension (`szOID_NTDS_CA_SECURITY_EXT`).
//!
//! The independent `CRLs` table holds the CA's publication history. A separate output preserves
//! empty base and delta lists, their serials and publication errors without duplicating requests.
//!
//! The four request tables are read as streams. `Requests` and `Certificates` are stored in
//! `RequestID` order and are merged; the other two are stored in insertion order, so the rows
//! written after later requests (an extension added by an administrator, the certificate of a
//! request issued from the pending queue) are found in a first pass and kept until their request
//! comes. A first pass over the requests and certificates also notes which SID each account's
//! own certificates carry, to compare the SIDs of the other certificates with.
//!
//! The times are the CA's: when it received the request, when it issued, denied or failed it,
//! and when an administrator revoked the certificate. They are FILETIMEs in UTC, stored in ESE
//! `DateTime` columns.

use crate::cli::{CertLogOptions, CertLogOutputType};
use crate::color::JunteiColor;
use crate::ese_replay;
use crate::progress;
use crate::util::{self, error_msg, fmt_num, p, p_label};
use certificate::{Certificate, Names};
use ese::{Database, Row as EseRow, Rows, Table, Value};
use indicatif::ProgressBar;
use serde_json::{Map, Value as Json, json};
use sha1::{Digest, Sha1};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

mod certificate;
mod crl;

/// The largest database read: CA databases of large enterprises reach tens of GiB.
const MAX_FILE_SIZE: u64 = 64 * 1024 * 1024 * 1024;
/// The most long value bytes one row may read. A request with its certificate is a few KiB; the
/// schema allows 64 KiB for a request.
const ROW_LONG_VALUE_LIMIT: usize = 16 * 1024 * 1024;
/// The largest certificate decoded (the schema allows 16 KiB).
const MAX_CERTIFICATE_BYTES: usize = 1024 * 1024;
/// The most attribute or extension rows joined to one request.
const MAX_ROWS_PER_REQUEST: usize = 1024;
/// The most rows of `RequestAttributes` or `CertificateExtensions` kept because they were
/// written after a later request's rows.
const MAX_LATE_ROWS: usize = 200_000;
/// The most accounts and SIDs remembered for comparing SIDs across requests.
const MAX_FACTS: usize = 1_000_000;
/// The most SIDs remembered for one account.
const MAX_SIDS_PER_ACCOUNT: usize = 16;
const MAX_PRINTED_ERRORS: usize = 10;
const ESE_SIGNATURE: [u8; 4] = [0xEF, 0xCD, 0xAB, 0x89];

const REQUESTS: &str = "Requests";
const CERTIFICATES: &str = "Certificates";
const ATTRIBUTES: &str = "RequestAttributes";
const EXTENSIONS: &str = "CertificateExtensions";

/// `szOID_SUBJECT_ALT_NAME2`.
const OID_SAN: &str = "2.5.29.17";
/// `szOID_ENHANCED_KEY_USAGE`.
const OID_EKU: &str = "2.5.29.37";
/// `szOID_APPLICATION_CERT_POLICIES`.
const OID_APPLICATION_POLICIES: &str = "1.3.6.1.4.1.311.21.10";
/// `szOID_NTDS_CA_SECURITY_EXT`: the SID of the account the certificate was issued for.
const OID_SID_EXTENSION: &str = "1.3.6.1.4.1.311.25.2";
/// `szOID_CERTIFICATE_TEMPLATE`: a version 2 or later template's object identifier.
const OID_TEMPLATE: &str = "1.3.6.1.4.1.311.21.7";
/// `szOID_ENROLL_CERTTYPE_EXTENSION`: a version 1 template's name.
const OID_TEMPLATE_NAME: &str = "1.3.6.1.4.1.311.20.2";

/// The purposes that let a certificate authenticate a client to Active Directory (Kerberos
/// PKINIT or Schannel).
const CLIENT_AUTHENTICATION: &[&str] = &[
    "1.3.6.1.5.5.7.3.2",
    "1.3.6.1.4.1.311.20.2.2",
    "1.3.6.1.5.2.3.4",
    "2.5.29.37.0",
];
/// What [`CLIENT_AUTHENTICATION`] holds for a certificate with neither an enhanced key usage
/// nor an application policies extension: it is valid for any purpose.
const NO_EKU: &str = "No EKU (any purpose)";

/// Key usage and application policy names, as Windows shows them.
const PURPOSES: &[(&str, &str)] = &[
    ("1.3.6.1.5.5.7.3.1", "Server Authentication"),
    ("1.3.6.1.5.5.7.3.2", "Client Authentication"),
    ("1.3.6.1.5.5.7.3.3", "Code Signing"),
    ("1.3.6.1.5.5.7.3.4", "Secure Email"),
    ("1.3.6.1.5.5.7.3.5", "IP Security End System"),
    ("1.3.6.1.5.5.7.3.6", "IP Security Tunnel Termination"),
    ("1.3.6.1.5.5.7.3.7", "IP Security User"),
    ("1.3.6.1.5.5.7.3.8", "Time Stamping"),
    ("1.3.6.1.5.5.7.3.9", "OCSP Signing"),
    ("1.3.6.1.5.2.3.4", "PKINIT Client Authentication"),
    ("1.3.6.1.5.2.3.5", "KDC Authentication"),
    ("1.3.6.1.4.1.311.10.3.1", "Microsoft Trust List Signing"),
    ("1.3.6.1.4.1.311.10.3.4", "Encrypting File System"),
    ("1.3.6.1.4.1.311.10.3.4.1", "File Recovery"),
    ("1.3.6.1.4.1.311.10.3.12", "Document Signing"),
    ("1.3.6.1.4.1.311.10.3.13", "Lifetime Signing"),
    ("1.3.6.1.4.1.311.20.2.1", "Certificate Request Agent"),
    ("1.3.6.1.4.1.311.20.2.2", "Smart Card Logon"),
    ("1.3.6.1.4.1.311.21.5", "Private Key Archival"),
    ("1.3.6.1.4.1.311.21.6", "Key Recovery Agent"),
    (
        "1.3.6.1.4.1.311.21.19",
        "Directory Service Email Replication",
    ),
    ("1.3.6.1.4.1.311.54.1.2", "Remote Desktop Authentication"),
    ("2.5.29.37.0", "Any Purpose"),
];

/// Extension names.
const EXTENSION_NAMES: &[(&str, &str)] = &[
    ("2.5.29.14", "Subject Key Identifier"),
    ("2.5.29.15", "Key Usage"),
    ("2.5.29.17", "Subject Alternative Name"),
    ("2.5.29.19", "Basic Constraints"),
    ("2.5.29.31", "CRL Distribution Points"),
    ("2.5.29.32", "Certificate Policies"),
    ("2.5.29.35", "Authority Key Identifier"),
    ("2.5.29.37", "Enhanced Key Usage"),
    ("1.3.6.1.5.5.7.1.1", "Authority Information Access"),
    ("1.3.6.1.5.5.7.48.1.5", "OCSP No Check"),
    ("1.2.840.113549.1.9.15", "S/MIME Capabilities"),
    ("1.3.6.1.4.1.311.20.2", "Certificate Template Name"),
    ("1.3.6.1.4.1.311.21.1", "CA Version"),
    ("1.3.6.1.4.1.311.21.2", "Previous CA Certificate Hash"),
    ("1.3.6.1.4.1.311.21.7", "Certificate Template Information"),
    ("1.3.6.1.4.1.311.21.10", "Application Policies"),
    ("1.3.6.1.4.1.311.25.2", "SID"),
];

/// Who added an extension (`EXTENSION_ORIGIN_*`, the third byte of `ExtensionFlags`).
const EXTENSION_ORIGINS: &[(i64, &str)] = &[
    (0x0001_0000, "Request"),
    (0x0002_0000, "Policy module"),
    (0x0003_0000, "Administrator"),
    (0x0004_0000, "Server"),
    (0x0005_0000, "Renewal certificate"),
    (0x0006_0000, "Imported certificate"),
    (0x0007_0000, "PKCS #7"),
    (0x0008_0000, "CMC"),
    (0x0009_0000, "CA certificate"),
];

/// `Disposition` values (`DB_DISP_*` in certsrv.h), named after MS-CSRA's request states.
const DISPOSITIONS: &[(i64, &str)] = &[
    (8, "Active"),
    (9, "Pending"),
    (12, "Foreign certificate"),
    (15, "CA certificate"),
    (16, "CA certificate chain"),
    (17, "KRA certificate"),
    (20, "Issued"),
    (21, "Revoked"),
    (30, "Failed"),
    (31, "Denied"),
];

/// `RevokedReason` values (MS-CSRA 3.1.1.1.1, with the names of RFC 5280 5.3.1).
const REVOCATION_REASONS: &[(i64, &str)] = &[
    (0, "Unspecified"),
    (1, "Key compromise"),
    (2, "CA compromise"),
    (3, "Affiliation changed"),
    (4, "Superseded"),
    (5, "Cessation of operation"),
    (6, "Certificate hold"),
    (8, "Remove from CRL"),
    (9, "Privilege withdrawn"),
    (10, "AA compromise"),
    (0xffff_ffff, "Release from hold"),
];

/// `RequestFlags` values (`CR_FLG_*`, MS-CSRA 3.1.1.1.2).
const REQUEST_FLAGS: &[(i64, &str)] = &[
    (0x1, "Force teletex"),
    (0x2, "Renewal"),
    (0x4, "Force UTF-8"),
    (0x8, "CA exchange certificate"),
    (0x10, "Enroll on behalf of"),
    (0x20, "Subject unmodified"),
    (0x40, "Valid encrypted key hash"),
    (0x80, "CA cross certificate"),
    (0x100, "Enforce UTF-8"),
    (0x200, "Defined CA certificate"),
    (0x400, "Challenge pending"),
    (0x800, "Challenge satisfied"),
    (0x1000, "Trust on use"),
    (0x2000, "Trust EK certificate"),
    (0x4000, "Trust EK key"),
    (0x8000, "V2 challenge"),
    (0x8000_0000, "Publish error"),
];

/// The request formats of `RequestType` (`CR_IN_*` in certcli.h, `CR_IN_FORMATMASK`).
const REQUEST_FORMATS: &[(i64, &str)] = &[
    (0x100, "PKCS10"),
    (0x200, "KEYGEN"),
    (0x300, "PKCS7"),
    (0x400, "CMC"),
    (0x500, "Challenge response"),
    (0x600, "SCT list"),
];

/// The other `RequestType` bits (`CR_IN_*`); the transport is a two-bit field.
const REQUEST_TYPE_FLAGS: &[(i64, &str)] = &[
    (0x40000, "Full Response"),
    (0x80000, "CRLs"),
    (0x100000, "Machine"),
    (0x200000, "ROBO"),
    (0x400000, "Client ID none"),
    (0x800000, "Connect only"),
    (0x1000000, "Return challenge"),
    (0x2000000, "SCEP POST"),
    (0x4000000, "Certificate transparency"),
];

/// `StatusCode` names (`CERTSRV_E_*` in winerror.h, and a few general ones).
const STATUS_CODES: &[(u32, &str)] = &[
    (0x0000_0000, "ERROR_SUCCESS"),
    (0x8007_0005, "E_ACCESSDENIED"),
    (0x8007_0057, "E_INVALIDARG"),
    (0x8009_4001, "CERTSRV_E_BAD_REQUESTSUBJECT"),
    (0x8009_4002, "CERTSRV_E_NO_REQUEST"),
    (0x8009_4003, "CERTSRV_E_BAD_REQUESTSTATUS"),
    (0x8009_4004, "CERTSRV_E_PROPERTY_EMPTY"),
    (0x8009_4005, "CERTSRV_E_INVALID_CA_CERTIFICATE"),
    (0x8009_4006, "CERTSRV_E_SERVER_SUSPENDED"),
    (0x8009_4007, "CERTSRV_E_ENCODING_LENGTH"),
    (0x8009_4008, "CERTSRV_E_ROLECONFLICT"),
    (0x8009_4009, "CERTSRV_E_RESTRICTEDOFFICER"),
    (0x8009_400a, "CERTSRV_E_KEY_ARCHIVAL_NOT_CONFIGURED"),
    (0x8009_400b, "CERTSRV_E_NO_VALID_KRA"),
    (0x8009_400c, "CERTSRV_E_BAD_REQUEST_KEY_ARCHIVAL"),
    (0x8009_400d, "CERTSRV_E_NO_CAADMIN_DEFINED"),
    (0x8009_400e, "CERTSRV_E_BAD_RENEWAL_CERT_ATTRIBUTE"),
    (0x8009_400f, "CERTSRV_E_NO_DB_SESSIONS"),
    (0x8009_4010, "CERTSRV_E_ALIGNMENT_FAULT"),
    (0x8009_4011, "CERTSRV_E_ENROLL_DENIED"),
    (0x8009_4012, "CERTSRV_E_TEMPLATE_DENIED"),
    (0x8009_4013, "CERTSRV_E_DOWNLEVEL_DC_SSL_OR_UPGRADE"),
    (0x8009_4014, "CERTSRV_E_ADMIN_DENIED_REQUEST"),
    (0x8009_4015, "CERTSRV_E_NO_POLICY_SERVER"),
    (0x8009_4016, "CERTSRV_E_WEAK_SIGNATURE_OR_KEY"),
    (0x8009_4017, "CERTSRV_E_KEY_ATTESTATION_NOT_SUPPORTED"),
    (0x8009_4018, "CERTSRV_E_ENCRYPTION_CERT_REQUIRED"),
    (0x8009_4800, "CERTSRV_E_UNSUPPORTED_CERT_TYPE"),
    (0x8009_4801, "CERTSRV_E_NO_CERT_TYPE"),
    (0x8009_4802, "CERTSRV_E_TEMPLATE_CONFLICT"),
    (0x8009_4803, "CERTSRV_E_SUBJECT_ALT_NAME_REQUIRED"),
    (0x8009_4804, "CERTSRV_E_ARCHIVED_KEY_REQUIRED"),
    (0x8009_4805, "CERTSRV_E_SMIME_REQUIRED"),
    (0x8009_4806, "CERTSRV_E_BAD_RENEWAL_SUBJECT"),
    (0x8009_4807, "CERTSRV_E_BAD_TEMPLATE_VERSION"),
    (0x8009_4808, "CERTSRV_E_TEMPLATE_POLICY_REQUIRED"),
    (0x8009_4809, "CERTSRV_E_SIGNATURE_POLICY_REQUIRED"),
    (0x8009_480a, "CERTSRV_E_SIGNATURE_COUNT"),
    (0x8009_480b, "CERTSRV_E_SIGNATURE_REJECTED"),
    (0x8009_480c, "CERTSRV_E_ISSUANCE_POLICY_REQUIRED"),
    (0x8009_480d, "CERTSRV_E_SUBJECT_UPN_REQUIRED"),
    (0x8009_480e, "CERTSRV_E_SUBJECT_DIRECTORY_GUID_REQUIRED"),
    (0x8009_480f, "CERTSRV_E_SUBJECT_DNS_REQUIRED"),
    (0x8009_4810, "CERTSRV_E_ARCHIVED_KEY_UNEXPECTED"),
    (0x8009_4811, "CERTSRV_E_KEY_LENGTH"),
    (0x8009_4812, "CERTSRV_E_SUBJECT_EMAIL_REQUIRED"),
    (0x8009_4813, "CERTSRV_E_UNKNOWN_CERT_TYPE"),
    (0x8009_4814, "CERTSRV_E_CERT_TYPE_OVERLAP"),
    (0x8009_4815, "CERTSRV_E_TOO_MANY_SIGNATURES"),
    (0x8009_4816, "CERTSRV_E_RENEWAL_BAD_PUBLIC_KEY"),
    (0x8009_4817, "CERTSRV_E_INVALID_EK"),
    (0x8009_4818, "CERTSRV_E_INVALID_IDBINDING"),
    (0x8009_4819, "CERTSRV_E_INVALID_ATTESTATION"),
    (0x8009_481a, "CERTSRV_E_KEY_ATTESTATION"),
    (0x8009_481b, "CERTSRV_E_CORRUPT_KEY_ATTESTATION"),
    (0x8009_481c, "CERTSRV_E_EXPIRED_CHALLENGE"),
    (0x8009_481d, "CERTSRV_E_INVALID_RESPONSE"),
    (0x8009_481e, "CERTSRV_E_INVALID_REQUESTID"),
    (0x8009_481f, "CERTSRV_E_REQUEST_PRECERTIFICATE_MISMATCH"),
    (0x8009_4820, "CERTSRV_E_PENDING_CLIENT_RESPONSE"),
    (0x8009_4821, "CERTSRV_E_SEC_EXT_DIRECTORY_SID_REQUIRED"),
];

/// Public key algorithm names.
const KEY_ALGORITHMS: &[(&str, &str)] = &[
    ("1.2.840.113549.1.1.1", "RSA"),
    ("1.2.840.10045.2.1", "ECC"),
    ("1.2.840.10040.4.1", "DSA"),
];

fn lookup<K: PartialEq + Copy>(table: &[(K, &'static str)], key: K) -> Option<&'static str> {
    table.iter().find(|(k, _)| *k == key).map(|(_, name)| *name)
}

/// A key usage or policy by name, or its object identifier when it has none here.
fn purpose_name(oid: &str) -> String {
    lookup(PURPOSES, oid).map_or_else(|| oid.to_string(), str::to_string)
}

fn disposition_name(value: i64) -> &'static str {
    lookup(DISPOSITIONS, value).unwrap_or("Unknown")
}

fn revocation_reason(value: i64) -> &'static str {
    lookup(REVOCATION_REASONS, value & 0xffff_ffff).unwrap_or("Unknown")
}

fn flag_names(table: &[(i64, &'static str)], value: i64) -> Vec<String> {
    let value = value & 0xffff_ffff;
    let mut names: Vec<String> = table
        .iter()
        .filter(|(bit, _)| value & bit != 0)
        .map(|(_, name)| (*name).to_string())
        .collect();
    let known = table.iter().fold(0, |all, (bit, _)| all | bit);
    if value & !known != 0 {
        names.push(format!("0x{:x}", value & !known));
    }
    names
}

/// `RequestType` as certutil shows it, such as `PKCS10, Full Response`.
fn request_type(value: i64) -> String {
    let value = value & 0xffff_ffff;
    let mut parts = Vec::new();
    match value & 0xff00 {
        0 => {}
        format => parts.push(
            lookup(REQUEST_FORMATS, format)
                .map_or_else(|| format!("Format 0x{format:x}"), str::to_string),
        ),
    }
    match value & 0x30000 {
        0x10000 => parts.push("SCEP".to_string()),
        0x20000 => parts.push("RPC".to_string()),
        0x30000 => parts.push("HTTP".to_string()),
        _ => {}
    }
    let rest = value & !0x3ffff;
    parts.extend(flag_names(REQUEST_TYPE_FLAGS, rest));
    parts.join(", ")
}

/// `ExtensionFlags` as `Origin, critical, disabled`.
fn extension_flags(flags: i64) -> String {
    let flags = flags & 0xffff_ffff;
    let origin = flags & 0x00ff_0000;
    let mut parts = vec![
        lookup(EXTENSION_ORIGINS, origin)
            .map_or_else(|| format!("Origin 0x{origin:x}"), str::to_string),
    ];
    if flags & 0x1 != 0 {
        parts.push("critical".into());
    }
    if flags & 0x2 != 0 {
        parts.push("disabled".into());
    }
    parts.join(", ")
}

/// Whether text is a dotted object identifier.
fn is_oid(text: &str) -> bool {
    text.split('.').count() > 1
        && text
            .split('.')
            .all(|arc| !arc.is_empty() && arc.bytes().all(|b| b.is_ascii_digit()))
}

// --- finding the databases ----------------------------------------------------------------------

/// Whether a file is in a folder named `CertLog`, where AD CS keeps its database and logs unless
/// `DBDirectory` names another folder.
fn in_certlog_folder(path: &Path) -> bool {
    path.parent()
        .and_then(Path::file_name)
        .is_some_and(|folder| folder.eq_ignore_ascii_case("CertLog"))
}

pub(crate) fn is_edb_name(name: &str) -> bool {
    name.len() > 4
        && name
            .get(name.len() - 4..)
            .is_some_and(|ext| ext.eq_ignore_ascii_case(".edb"))
        // ESE's temporary database.
        && !name.eq_ignore_ascii_case("tmp.edb")
}

/// A CA database by its path: an `.edb` file in a `CertLog` folder.
pub fn is_database_path(path: &Path) -> bool {
    in_certlog_folder(path)
        && path
            .file_name()
            .is_some_and(|name| is_edb_name(&name.to_string_lossy()))
}

/// The files of a `CertLog` folder `parse-ese certlog` reads: the databases and their log stream
/// (`edb.chk`, `edb*.log`, `edbres*.jrs`). Disk-image staging copies them.
pub fn is_staged_path(path: &Path) -> bool {
    is_database_path(path)
        || (in_certlog_folder(path)
            && path
                .file_name()
                .is_some_and(|name| ese_replay::is_log_name(&name.to_string_lossy())))
}

/// One database file to read.
struct Source {
    path: PathBuf,
    streams: Option<ese_replay::certsvc::Streams>,
    /// `SourceFile`: the path below the input directory with `/` between its names, or the name
    /// of a file given with `-f`. Never an absolute path.
    shown: String,
}

impl Source {
    fn under(root: &Path, path: PathBuf, boundary: &Path) -> Self {
        let shown =
            crate::powershell_history::parts(path.strip_prefix(root).unwrap_or(&path)).join("/");
        let streams = ese_replay::certsvc::streams(&path, boundary);
        Self {
            path,
            shown,
            streams,
        }
    }

    fn given(path: PathBuf) -> Self {
        let shown = crate::powershell_history::parts(&path)
            .last()
            .cloned()
            .unwrap_or_default();
        // -f declares no collection root. Looking for SYSTEM in ancestors here
        // could open the analyst's own registry on Windows.
        Self {
            path,
            shown,
            streams: None,
        }
    }

    fn inputs(&self, boundary: Option<&Path>) -> impl Iterator<Item = PathBuf> + '_ {
        let related = match (&self.streams, boundary) {
            (Some(streams), _) => streams.inputs(),
            (None, Some(root)) => ese_replay::certsvc::registry_inputs(&self.path, root),
            (None, None) => vec![],
        };
        std::iter::once(self.path.clone())
            .chain(ese_replay::log_files_in(&ese_replay::directory_of(
                &self.path,
            )))
            .chain(related)
    }
}

/// Both the size estimate and the parser must select the same external databases.
pub(crate) fn other_volumes(root: &Path, boundary: &Path) -> Vec<PathBuf> {
    let (Ok(root), Ok(boundary)) = (root.canonicalize(), boundary.canonicalize()) else {
        return vec![];
    };
    let Some(parent) = root.parent().filter(|p| p.starts_with(&boundary)) else {
        return vec![];
    };
    ese_replay::certsvc::extra_inputs(&root, &boundary)
        .into_iter()
        .filter(|file| file.symlink_metadata().is_ok_and(|m| m.is_file()))
        .filter_map(|file| file.canonicalize().ok())
        .filter(|file| {
            file.starts_with(parent) && !file.starts_with(&root) && holds_ca_tables(file)
        })
        .collect()
}

/// The databases under `dir`, in path order: every `.edb` file in a `CertLog` folder, and every
/// other `.edb` file whose catalog has the CA tables (a database `DBDirectory` moved, or a
/// backup). Keep the other files too, so a destination can never overwrite a probed database.
fn find_inputs(dir: &Path) -> (Vec<Source>, Vec<PathBuf>) {
    let mut found = Vec::new();
    let mut others = Vec::new();
    // Only auto-parse owns the other captured drives. A direct -d is bounded by its argument.
    let root = dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf());
    let boundary = std::env::var_os(ese_replay::REPORT_ENV)
        .and_then(|_| std::env::current_dir().ok()?.canonicalize().ok())
        .filter(|p| root.starts_with(p))
        .unwrap_or_else(|| root.clone());
    for path in util::find_files(dir, is_edb_name) {
        if !path.symlink_metadata().is_ok_and(|m| m.is_file()) {
            continue;
        }
        if in_certlog_folder(&path) || holds_ca_tables(&path) {
            found.push(Source::under(dir, path, &boundary));
        } else {
            others.push(path);
        }
    }
    if root != boundary
        && let Some(parent) = root.parent()
    {
        let extra = other_volumes(&root, &boundary);
        if !extra.is_empty()
            && let Some(volume) = root.file_name()
        {
            // Keep C/PKI/CA.edb distinct from D/PKI/CA.edb in mixed collections.
            for source in &mut found {
                source.shown = format!("{}/{}", volume.to_string_lossy(), source.shown);
            }
        }
        found.extend(
            extra
                .into_iter()
                .map(|p| Source::under(parent, p, &boundary)),
        );
        found.sort_by(|a, b| a.shown.cmp(&b.shown));
    }
    (found, others)
}

/// Whether the on-disk catalog identifies a CA request or publication table.
pub(crate) fn holds_ca_tables(path: &Path) -> bool {
    if !path.symlink_metadata().is_ok_and(|m| m.is_file()) {
        return false;
    }
    let Ok(mapped) = open(path) else {
        return false;
    };
    ca_catalog(mapped.bytes())
}

fn ca_catalog(data: &[u8]) -> bool {
    data.get(4..8) == Some(&ESE_SIGNATURE[..])
        && Database::open(data).is_ok_and(|db| is_ca_database(&db))
}

/// A CA backup or relocated database in an image without a usable SYSTEM hive. Probe
/// only ESE candidates, bounded independently of the database's full size. A registered
/// directory or CertLog folder is staged even if the catalog is damaged or farther in.
pub(crate) fn image_catalog(name: &str, mut head: Vec<u8>, tail: impl Read) -> io::Result<bool> {
    const MAX_PROBE: u64 = 4 * 1024 * 1024;
    if !is_edb_name(name) || head.get(4..8) != Some(&ESE_SIGNATURE[..]) {
        return Ok(false);
    }
    tail.take(MAX_PROBE.saturating_sub(head.len() as u64))
        .read_to_end(&mut head)?;
    Ok(ca_catalog(&head))
}

fn is_ca_database(db: &Database<'_>) -> bool {
    db.table(REQUESTS)
        .is_some_and(|table| table.column_index("RequestID").is_some())
        || crl::identifies_ca(db)
}

// --- reading ------------------------------------------------------------------------------------

/// Why a file produced no records.
enum Skip {
    /// Not an ESE database, or not a CA one.
    NotCa(String),
    Unreadable(String),
    Write(io::Error),
}

/// The file's bytes: mapped when the operating system allows it, read otherwise.
enum Mapped {
    Map(memmap2::Mmap),
    Read(Vec<u8>),
}

impl Mapped {
    fn bytes(&self) -> &[u8] {
        match self {
            Mapped::Map(map) => map,
            Mapped::Read(data) => data,
        }
    }
}

fn open(path: &Path) -> Result<Mapped, Skip> {
    let file = File::open(path).map_err(|e| Skip::Unreadable(e.to_string()))?;
    let size = file
        .metadata()
        .map_err(|e| Skip::Unreadable(e.to_string()))?
        .len();
    if size == 0 {
        return Err(Skip::NotCa("the file is empty".into()));
    }
    if size > MAX_FILE_SIZE {
        return Err(Skip::Unreadable(format!(
            "the file is {} and the limit is {}",
            util::size_display(size),
            util::size_display(MAX_FILE_SIZE)
        )));
    }
    let length = usize::try_from(size)
        .map_err(|_| Skip::Unreadable("the file is too large for this platform".into()))?;
    // SAFETY: this parser operates on immutable evidence copies. The backing file must not be
    // modified or truncated while mapped; a read-only mapping does not protect against another
    // process truncating it. Fix the mapping length to the size checked above.
    match unsafe { memmap2::MmapOptions::new().len(length).map(&file) } {
        Ok(map) => Ok(Mapped::Map(map)),
        // Read the same open handle and enforce the limit again: the path may have been
        // replaced or the file may have grown since metadata was read.
        Err(_) => read_bounded(file, MAX_FILE_SIZE).map(Mapped::Read),
    }
}

fn read_bounded(reader: impl Read, limit: u64) -> Result<Vec<u8>, Skip> {
    let mut bytes = Vec::new();
    reader
        .take(limit.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|e| Skip::Unreadable(e.to_string()))?;
    if bytes.len() as u64 > limit {
        return Err(Skip::Unreadable(
            "the file grew beyond the size limit while being read".into(),
        ));
    }
    Ok(bytes)
}

fn get<'r>(row: &'r EseRow, table: &Table, column: &str) -> Option<&'r Value> {
    row.get(table, column).filter(|value| !value.is_null())
}

fn int(row: &EseRow, table: &Table, column: &str) -> Option<i64> {
    get(row, table, column).and_then(Value::as_i64)
}

/// A value of a column AD CS writes once. A damaged or edited database can hold several values
/// in a tagged column: the first is read, with a problem.
fn single<'r>(
    row: &'r EseRow,
    table: &Table,
    column: &str,
    problems: &mut Vec<String>,
) -> Option<&'r Value> {
    match get(row, table, column)? {
        Value::MultiValue(values) => {
            problems.push(format!(
                "{} {column} holds {} values; the first is read",
                table.name,
                values.len()
            ));
            values.iter().find(|value| !value.is_null())
        }
        value => Some(value),
    }
}

fn text(row: &EseRow, table: &Table, column: &str, problems: &mut Vec<String>) -> Option<String> {
    single(row, table, column, problems)
        .and_then(Value::as_text)
        .filter(|text| !text.is_empty())
        .map(str::to_string)
}

fn bytes(row: &EseRow, table: &Table, column: &str, problems: &mut Vec<String>) -> Option<Vec<u8>> {
    single(row, table, column, problems)
        .and_then(Value::as_bytes)
        .filter(|bytes| !bytes.is_empty())
        .map(<[u8]>::to_vec)
}

/// A FILETIME the CA stored in a `DateTime` column. ESE's `DateTime` is an OLE date in the same
/// eight bytes, so its bits are taken as they are. Zero is no time.
fn ticks(row: &EseRow, table: &Table, column: &str) -> Option<u64> {
    match get(row, table, column)? {
        Value::DateTime(value) | Value::F64(value) => Some(value.to_bits()),
        Value::I64(value) | Value::Currency(value) => Some(*value as u64),
        Value::U64(value) => Some(*value),
        _ => None,
    }
    .filter(|ticks| *ticks != 0)
}

fn time_field(column: &str, ticks: Option<u64>, problems: &mut Vec<String>) -> Json {
    let Some(ticks) = ticks else {
        return Json::Null;
    };
    let text = crate::lnk::filetime(ticks);
    if text.is_empty() {
        problems.push(format!(
            "{column} holds 0x{ticks:016x}, which is not a time"
        ));
        Json::Null
    } else {
        json!(text)
    }
}

/// One `Requests` row.
#[derive(Debug, Default, Clone)]
struct RequestRow {
    id: i64,
    request_type: Option<i64>,
    flags: Option<i64>,
    status: Option<i64>,
    disposition: Option<i64>,
    submitted: Option<u64>,
    resolved: Option<u64>,
    revoked: Option<u64>,
    revoked_effective: Option<u64>,
    revoked_reason: Option<i64>,
    requester: Option<String>,
    caller: Option<String>,
    message: Option<String>,
    subject: Option<String>,
    attributes: Option<String>,
    problems: Vec<String>,
}

fn read_request(table: &Table, row: &EseRow) -> Option<RequestRow> {
    let id = int(row, table, "RequestID")?;
    let mut problems = Vec::new();
    let mut text = |column: &str| text(row, table, column, &mut problems);
    let requester = text("$RequesterName");
    let caller = text("$CallerName");
    let message = text("$DispositionMessage");
    let subject = text("$DistinguishedName");
    let attributes = text("$RequestAttributes");
    Some(RequestRow {
        id,
        request_type: int(row, table, "RequestType"),
        flags: int(row, table, "RequestFlags"),
        status: int(row, table, "StatusCode"),
        disposition: int(row, table, "Disposition"),
        submitted: ticks(row, table, "SubmittedWhen"),
        resolved: ticks(row, table, "ResolvedWhen"),
        revoked: ticks(row, table, "RevokedWhen"),
        revoked_effective: ticks(row, table, "RevokedEffectiveWhen"),
        revoked_reason: int(row, table, "RevokedReason"),
        requester,
        caller,
        message,
        subject,
        attributes,
        problems,
    })
}

/// One `Certificates` row.
#[derive(Debug, Default, Clone)]
struct CertificateRow {
    id: i64,
    not_before: Option<u64>,
    not_after: Option<u64>,
    key_length: Option<i64>,
    key_algorithm: Option<String>,
    hash: Option<String>,
    template: Option<String>,
    serial: Option<String>,
    upn: Option<String>,
    subject: Option<String>,
    raw: Option<Vec<u8>>,
    problems: Vec<String>,
}

fn read_certificate(table: &Table, row: &EseRow) -> Option<CertificateRow> {
    let id = int(row, table, "RequestID")?;
    let mut problems = Vec::new();
    let raw = bytes(row, table, "RawCertificate", &mut problems);
    let mut text = |column: &str| text(row, table, column, &mut problems);
    Some(CertificateRow {
        id,
        not_before: ticks(row, table, "NotBefore"),
        not_after: ticks(row, table, "NotAfter"),
        key_length: int(row, table, "PublicKeyLength"),
        key_algorithm: text("$PublicKeyAlgorithm"),
        // The SHA-1 hash with spaces between the bytes.
        hash: text("$CertificateHash2").or_else(|| text("$CertificateHash")),
        template: text("$CertificateTemplate"),
        serial: text("$SerialNumber"),
        upn: text("$UPN"),
        subject: text("$DistinguishedName"),
        raw,
        problems,
    })
}

/// One `RequestAttributes` row: the name and value.
type AttributeRow = (String, String);

fn read_attribute(table: &Table, row: &EseRow) -> Option<(i64, AttributeRow)> {
    let mut ignored = Vec::new();
    Some((
        int(row, table, "RequestID")?,
        (
            text(row, table, "$AttributeName", &mut ignored).unwrap_or_default(),
            text(row, table, "$AttributeValue", &mut ignored).unwrap_or_default(),
        ),
    ))
}

/// One `CertificateExtensions` row.
#[derive(Debug, Clone)]
struct ExtensionRow {
    flags: i64,
    oid: String,
    value: Option<Vec<u8>>,
}

fn read_extension(table: &Table, row: &EseRow) -> Option<(i64, ExtensionRow)> {
    let mut ignored = Vec::new();
    Some((
        int(row, table, "RequestID")?,
        ExtensionRow {
            flags: int(row, table, "ExtensionFlags").unwrap_or(0),
            oid: text(row, table, "$ExtensionName", &mut ignored).unwrap_or_default(),
            value: bytes(row, table, "ExtensionRawValue", &mut ignored),
        },
    ))
}

fn rows<'d>(db: &'d Database<'d>, name: &str) -> Option<(Rows<'d>, &'d Table)> {
    let table = db.table(name)?;
    let rows = db.rows(&table.name).ok()?;
    Some((rows.long_value_limit(ROW_LONG_VALUE_LIMIT), table))
}

/// The rows of `Requests` and `Certificates` merged by `RequestID`: a request with its
/// certificate row, a request without one, or a certificate row without a request.
struct Pairs<'d> {
    requests: Option<(Rows<'d>, &'d Table)>,
    certificates: Option<(Rows<'d>, &'d Table)>,
    request: Option<RequestRow>,
    certificate: Option<CertificateRow>,
    without_id: usize,
}

impl<'d> Pairs<'d> {
    fn new(db: &'d Database<'d>) -> Self {
        let mut pairs = Self {
            requests: rows(db, REQUESTS),
            certificates: rows(db, CERTIFICATES),
            request: None,
            certificate: None,
            without_id: 0,
        };
        pairs.request = pairs.next_request();
        pairs.certificate = pairs.next_certificate();
        pairs
    }

    fn next_request(&mut self) -> Option<RequestRow> {
        let (rows, table) = self.requests.as_mut()?;
        for row in rows.by_ref() {
            match read_request(table, &row) {
                Some(request) => return Some(request),
                None => self.without_id += 1,
            }
        }
        None
    }

    fn next_certificate(&mut self) -> Option<CertificateRow> {
        let (rows, table) = self.certificates.as_mut()?;
        for row in rows.by_ref() {
            match read_certificate(table, &row) {
                Some(certificate) => return Some(certificate),
                None => self.without_id += 1,
            }
        }
        None
    }

    /// What went wrong reading the two tables.
    fn problems(&self) -> Vec<String> {
        let mut problems = Vec::new();
        for (name, rows) in [
            (REQUESTS, &self.requests),
            (CERTIFICATES, &self.certificates),
        ] {
            if let Some((rows, _)) = rows {
                problems.extend(rows.problems().iter().map(|p| format!("{name}: {p}")));
            }
        }
        if self.without_id > 0 {
            problems.push(format!(
                "{} rows of Requests or Certificates have no RequestID and were left out",
                fmt_num(self.without_id)
            ));
        }
        problems
    }
}

impl Iterator for Pairs<'_> {
    type Item = (Option<RequestRow>, Option<CertificateRow>);

    fn next(&mut self) -> Option<Self::Item> {
        let request_id = self.request.as_ref().map(|r| r.id);
        let certificate_id = self.certificate.as_ref().map(|c| c.id);
        let (take_request, take_certificate) = match (request_id, certificate_id) {
            (Some(r), Some(c)) if c < r => (false, true),
            (Some(r), Some(c)) if c == r => (true, true),
            (Some(_), _) => (true, false),
            (None, Some(_)) => (false, true),
            (None, None) => return None,
        };
        let request = if take_request {
            let next = self.next_request();
            std::mem::replace(&mut self.request, next)
        } else {
            None
        };
        let certificate = if take_certificate {
            let next = self.next_certificate();
            std::mem::replace(&mut self.certificate, next)
        } else {
            None
        };
        Some((request, certificate))
    }
}

/// The rows of a table stored in insertion order (`RequestAttributes`, `CertificateExtensions`),
/// handed out by `RequestID` as the requests come. Rows written after a later request's rows were
/// found by a first pass and are kept aside until their request.
struct Grouped<'d, T> {
    name: &'static str,
    rows: Option<(Rows<'d>, &'d Table)>,
    reader: fn(&Table, &EseRow) -> Option<(i64, T)>,
    ordinal: usize,
    late_ordinals: HashSet<usize>,
    late: BTreeMap<i64, Vec<T>>,
    peeked: Option<(i64, T)>,
    without_id: usize,
    beyond_limit: usize,
    orphans: usize,
    orphan_ids: Vec<i64>,
}

impl<'d, T> Grouped<'d, T> {
    fn new(
        db: &'d Database<'d>,
        name: &'static str,
        reader: fn(&Table, &EseRow) -> Option<(i64, T)>,
    ) -> Self {
        let mut late_ordinals = HashSet::new();
        let mut late: BTreeMap<i64, Vec<T>> = BTreeMap::new();
        let mut beyond_limit = 0;
        if let Some((rows, table)) = rows(db, name) {
            let mut highest: Option<i64> = None;
            for (ordinal, row) in rows.enumerate() {
                let Some((id, value)) = reader(table, &row) else {
                    continue;
                };
                if highest.is_some_and(|highest| id < highest) {
                    if late_ordinals.len() < MAX_LATE_ROWS {
                        late_ordinals.insert(ordinal);
                        late.entry(id).or_default().push(value);
                    } else {
                        beyond_limit += 1;
                    }
                } else {
                    highest = Some(id);
                }
            }
        }
        Self {
            name,
            rows: rows(db, name),
            reader,
            ordinal: 0,
            late_ordinals,
            late,
            peeked: None,
            without_id: 0,
            beyond_limit,
            orphans: 0,
            orphan_ids: Vec::new(),
        }
    }

    /// The next row in storage order that was not kept aside.
    fn pull(&mut self) -> Option<(i64, T)> {
        let (rows, table) = self.rows.as_mut()?;
        for row in rows.by_ref() {
            let ordinal = self.ordinal;
            self.ordinal += 1;
            if self.late_ordinals.contains(&ordinal) {
                continue;
            }
            match (self.reader)(table, &row) {
                Some(found) => return Some(found),
                None => self.without_id += 1,
            }
        }
        None
    }

    fn orphan(&mut self, id: i64, count: usize) {
        self.orphans += count;
        if self.orphan_ids.len() < 5 && !self.orphan_ids.contains(&id) {
            self.orphan_ids.push(id);
        }
    }

    /// The rows of request `id`. Requests must be asked for in increasing order; the rows of
    /// requests skipped over belong to no request.
    fn take(&mut self, id: i64) -> Vec<T> {
        let mut found = Vec::new();
        loop {
            if self.peeked.is_none() {
                self.peeked = self.pull();
            }
            match self.peeked.take() {
                Some((row_id, value)) if row_id == id => found.push(value),
                Some((row_id, _)) if row_id < id => self.orphan(row_id, 1),
                Some(other) => {
                    self.peeked = Some(other);
                    break;
                }
                None => break,
            }
        }
        // Earlier late rows of skipped requests belong to no request either.
        let skipped: Vec<i64> = self.late.range(..id).map(|(id, _)| *id).collect();
        for skipped_id in skipped {
            let count = self.late.remove(&skipped_id).map_or(0, |rows| rows.len());
            self.orphan(skipped_id, count);
        }
        if let Some(late) = self.late.remove(&id) {
            found.extend(late);
        }
        found
    }

    /// Count what is left over, and say what went wrong.
    fn finish(mut self) -> Vec<String> {
        while let Some((id, _)) = self.peeked.take().or_else(|| self.pull()) {
            self.orphan(id, 1);
        }
        let late: Vec<(i64, usize)> = self
            .late
            .iter()
            .map(|(id, rows)| (*id, rows.len()))
            .collect();
        for (id, count) in late {
            self.orphan(id, count);
        }
        let mut problems: Vec<String> = self
            .rows
            .as_ref()
            .map(|(rows, _)| {
                rows.problems()
                    .iter()
                    .map(|p| format!("{}: {p}", self.name))
                    .collect()
            })
            .unwrap_or_default();
        if self.without_id > 0 {
            problems.push(format!(
                "{}: {} rows have no RequestID and were left out",
                self.name,
                fmt_num(self.without_id)
            ));
        }
        if self.beyond_limit > 0 {
            problems.push(format!(
                "{}: more than {} rows are out of RequestID order; {} more are counted as rows of no request",
                self.name,
                fmt_num(MAX_LATE_ROWS),
                fmt_num(self.beyond_limit)
            ));
        }
        if self.orphans > 0 {
            problems.push(format!(
                "{}: {} rows belong to no request in Requests or Certificates (RequestID {})",
                self.name,
                fmt_num(self.orphans),
                self.orphan_ids
                    .iter()
                    .map(i64::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        problems
    }
}

// --- identities ---------------------------------------------------------------------------------

/// The account part of `DOMAIN\account`.
fn account(requester: &str) -> &str {
    requester.rsplit('\\').next().unwrap_or(requester)
}

fn same(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// Whether a UPN names the requester: its part before `@` is the requesting account's name, or
/// it is the UPN AD CS recorded for the certificate (`Certificates.$UPN`, the account's UPN in
/// Active Directory when the CA built the subject from it).
fn upn_matches(upn: &str, account: &str, recorded: Option<&str>) -> bool {
    let user = upn.rsplit_once('@').map_or(upn, |(user, _)| user);
    same(user, account) || recorded.is_some_and(|recorded| same(recorded, upn))
}

/// Whether a DNS name is the requesting computer's: its first label is the computer account's
/// name without `$` (which is cut to 15 characters when the host name is longer).
fn dns_matches(dns: &str, host: &str) -> bool {
    let label = dns.split('.').next().unwrap_or(dns).to_lowercase();
    let host = host.to_lowercase();
    label == host || (host.chars().count() == 15 && label.starts_with(&host))
}

/// The DNS names that are not the requesting computer's, leaving out the parent domains of a
/// name that is (a domain controller's certificate also names its domain).
fn foreign_dns<'a>(names: &'a [String], host: &str) -> Vec<&'a String> {
    let own: Vec<String> = names
        .iter()
        .filter(|name| dns_matches(name, host))
        .map(|name| name.to_lowercase())
        .collect();
    names
        .iter()
        .filter(|name| !dns_matches(name, host))
        .filter(|name| {
            let suffix = format!(".{}", name.to_lowercase());
            !own.iter().any(|own| own.ends_with(&suffix))
        })
        .collect()
}

/// Whether a SID is a domain's built-in Administrator account (RID 500).
fn is_rid_500(sid: &str) -> bool {
    sid.to_uppercase().starts_with("S-1-5-21-") && sid.ends_with("-500")
}

/// An account's certificate that carried a SID.
#[derive(Debug, Clone)]
struct Owner {
    requester: String,
    request: i64,
    sid: String,
}

/// The SIDs in the SID extension of each account's own certificates: issued certificates whose
/// subject alternative names name the requester, and nobody else. A SID in another request is
/// compared with these.
#[derive(Default)]
struct Facts {
    /// SID (upper case) -> the first account whose own certificate carried it.
    by_sid: HashMap<String, Owner>,
    /// Requesting account (lower case) -> the SIDs of its own certificates.
    by_account: HashMap<String, Vec<Owner>>,
    full: bool,
    /// The account names (lower case, without the domain) of every request in the database.
    accounts: HashSet<String>,
    accounts_full: bool,
}

impl Facts {
    fn requester(&mut self, requester: &str) {
        let name = account(requester).to_lowercase();
        if self.accounts.contains(&name) {
            return;
        }
        if self.accounts.len() >= MAX_FACTS || name.len() > 1024 {
            self.accounts_full = true;
            return;
        }
        self.accounts.insert(name);
    }

    fn add(&mut self, requester: &str, request: i64, sid: &str) {
        if self.by_sid.len() >= MAX_FACTS || self.by_account.len() >= MAX_FACTS {
            self.full = true;
            return;
        }
        let owner = Owner {
            requester: requester.to_string(),
            request,
            sid: sid.to_string(),
        };
        self.by_sid
            .entry(sid.to_uppercase())
            .or_insert_with(|| owner.clone());
        let sids = self.by_account.entry(requester.to_lowercase()).or_default();
        if sids.len() < MAX_SIDS_PER_ACCOUNT && !sids.iter().any(|known| same(&known.sid, sid)) {
            sids.push(owner);
        }
    }

    /// A note when SID `sid` of a request by `requester` is not the requester's by these facts.
    fn note(&self, sid: &str, requester: &str) -> Option<String> {
        if let Some(owner) = self.by_sid.get(&sid.to_uppercase()) {
            return (!same(&owner.requester, requester)).then(|| {
                format!(
                    "SID {sid} is in the SID extension of the certificate that {} requested (request {})",
                    owner.requester, owner.request
                )
            });
        }
        if let Some(own) = self.by_account.get(&requester.to_lowercase())
            && let Some(first) = own.first()
        {
            return Some(format!(
                "SID {sid} differs from SID {} in the SID extension of the requester's certificate of request {}",
                first.sid, first.request
            ));
        }
        (is_rid_500(sid) && !same(account(requester), "administrator"))
            .then(|| format!("SID {sid} is a domain's built-in Administrator account (RID 500)"))
    }
}

/// The identity facts of an issued certificate, for [`Facts`]: its SAN and SID extension.
fn certificate_identity(der: &[u8]) -> Option<(Names, Option<String>)> {
    if der.len() > MAX_CERTIFICATE_BYTES {
        return None;
    }
    let decoded = certificate::certificate(der).ok()?;
    let mut names = Names::default();
    let mut sid = None;
    for extension in &decoded.extensions {
        match extension.oid.as_str() {
            OID_SAN => names = certificate::general_names(&extension.value).ok()?,
            OID_SID_EXTENSION => {
                sid = certificate::general_names(&extension.value)
                    .ok()?
                    .sid
                    .into_iter()
                    .next();
            }
            _ => {}
        }
    }
    Some((names, sid))
}

/// Whether a certificate names its requester and nobody else.
fn names_only_requester(names: &Names, requester: &str, recorded_upn: Option<&str>) -> bool {
    let account = account(requester);
    let host = account.strip_suffix('$');
    let upn_ok = names
        .upn
        .iter()
        .all(|upn| upn_matches(upn, account, recorded_upn));
    let dns_ok = match host {
        Some(host) => foreign_dns(&names.dns, host).is_empty(),
        None => names.dns.is_empty(),
    };
    let named = names
        .upn
        .iter()
        .any(|upn| upn_matches(upn, account, recorded_upn))
        || recorded_upn.is_some()
        || host.is_some_and(|host| names.dns.iter().any(|dns| dns_matches(dns, host)));
    upn_ok && dns_ok && named
}

/// The first pass: the SIDs of each account's own certificates.
fn read_facts(db: &Database<'_>) -> Facts {
    let mut facts = Facts::default();
    for (request, certificate) in Pairs::new(db) {
        if let Some(requester) = request.as_ref().and_then(|r| r.requester.as_deref())
            && !requester.is_empty()
        {
            facts.requester(requester);
        }
        let (Some(request), Some(certificate)) = (request, certificate) else {
            continue;
        };
        let (Some(requester), Some(der)) = (&request.requester, &certificate.raw) else {
            continue;
        };
        if !matches!(request.disposition, Some(20 | 21)) {
            continue;
        }
        let Some((names, Some(sid))) = certificate_identity(der) else {
            continue;
        };
        if names_only_requester(&names, requester, certificate.upn.as_deref()) {
            facts.add(requester, request.id, &sid);
        }
    }
    facts
}

/// The CA may have read a changed directory UPN when it built the SAN. Compare issued
/// requests in ID order within one database, independently of the SID extension (which
/// may be absent). Keep only the most recent observed UPN for each domain-qualified name.
#[derive(Default)]
struct UpnHistory {
    previous: HashMap<String, (i64, String)>,
    limited: bool,
}

impl UpnHistory {
    fn observe(&mut self, record: &mut Record, facts: &Facts) -> bool {
        if !matches!(record.disposition(), Some(20 | 21)) || record.certificate.is_none() {
            return false;
        }
        let (Some(requester), Some(upn)) = (
            record.requester(),
            record
                .certificate_row
                .as_ref()
                .and_then(|c| c.upn.as_deref()),
        ) else {
            return false;
        };
        if upn.is_empty() || requester.is_empty() || !record.names.upn.iter().any(|s| same(s, upn))
        {
            return false;
        }
        let key = requester.to_lowercase();
        let previous = self.previous.get(&key);
        let note = if record.client_authentication.is_empty() {
            None
        } else if let Some((id, other)) =
            previous.filter(|(id, other)| *id < record.id && !same(other, upn))
        {
            Some(format!(
                "SAN UPN {upn} matches the CA record for {requester}, but request {id} recorded {other}. Check userPrincipalName changes on the domain controller (Security 5136)."
            ))
        } else {
            // Many domains use e-mail style UPNs, so a UPN that differs from the account name
            // is normal. Only the shapes that a UPN change before enrollment (ESC9, ESC10)
            // produces are leads, never enough to label the certificate as another account's.
            let name = account(requester);
            let local = upn.rsplit_once('@').map_or(upn, |(user, _)| user);
            let matches = same(local, name)
                || same(upn, name)
                || name.strip_suffix('$').is_some_and(|n| same(n, local));
            let why = if matches {
                None
            } else if !upn.contains('@') {
                Some(
                    "has no domain part, so a domain controller can map it to the account with that name",
                )
            } else if local.ends_with('$') {
                Some("names a computer account")
            } else if same(local, "administrator") {
                Some("names the built-in Administrator account")
            } else if facts.accounts.contains(&local.to_lowercase()) {
                Some("names another account that requested certificates from this CA")
            } else {
                None
            };
            why.map(|why| format!(
                "SAN UPN {upn} matches the CA record but differs from the account name {requester} and {why}. Check for a UPN change before enrollment (Security 5136)."
            ))
        };
        if requester.len() > 1024
            || upn.len() > 1024
            || (previous.is_none() && self.previous.len() >= MAX_FACTS)
        {
            self.limited = true;
        } else {
            self.previous.insert(key, (record.id, upn.to_owned()));
        }
        if let Some(note) = note {
            record.notes.push(note);
            return true;
        }
        false
    }
}

// --- records ------------------------------------------------------------------------------------

/// Where the subject alternative names, key usages and SID of a record were read.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ExtensionSource {
    Certificate,
    Table,
}

/// One request, joined with its certificate, attributes and extensions.
#[derive(Default)]
struct Record {
    id: i64,
    request: Option<RequestRow>,
    certificate_row: Option<CertificateRow>,
    certificate: Option<Certificate>,
    /// SHA-1 of the certificate's bytes, lowercase hexadecimal.
    thumbprint: Option<String>,
    attributes: Vec<AttributeRow>,
    extensions: Vec<ExtensionRow>,
    source: Option<ExtensionSource>,
    names: Names,
    extension_sid: Option<String>,
    key_usages: Option<Vec<String>>,
    policies: Option<Vec<String>>,
    template_oid: Option<String>,
    template_name: Option<String>,
    client_authentication: Vec<String>,
    notes: Vec<String>,
    /// Whether a note says the certificate allows client authentication for another identity.
    client_authentication_for_other: bool,
    problems: Vec<String>,
}

impl Record {
    fn new(
        request: Option<RequestRow>,
        certificate_row: Option<CertificateRow>,
        mut attributes: Vec<AttributeRow>,
        mut extensions: Vec<ExtensionRow>,
        facts: &Facts,
    ) -> Self {
        let id = request
            .as_ref()
            .map(|r| r.id)
            .or(certificate_row.as_ref().map(|c| c.id))
            .unwrap_or_default();
        let mut problems = Vec::new();
        for (rows, name) in [
            (attributes.len(), ATTRIBUTES),
            (extensions.len(), EXTENSIONS),
        ] {
            if rows > MAX_ROWS_PER_REQUEST {
                problems.push(format!(
                    "{name} has {} rows for this request; the first {} are read",
                    fmt_num(rows),
                    fmt_num(MAX_ROWS_PER_REQUEST)
                ));
            }
        }
        attributes.truncate(MAX_ROWS_PER_REQUEST);
        extensions.truncate(MAX_ROWS_PER_REQUEST);
        if request.is_none() {
            problems.push("the Requests table has no row for this certificate".to_string());
        }
        problems.extend(request.iter().flat_map(|r| r.problems.iter().cloned()));
        problems.extend(
            certificate_row
                .iter()
                .flat_map(|c| c.problems.iter().cloned()),
        );
        let mut record = Self {
            id,
            request,
            certificate_row,
            attributes,
            extensions,
            problems,
            ..Self::default()
        };
        record.decode_certificate();
        record.read_extensions();
        record.check_columns();
        record.identity_notes(facts);
        record
    }

    fn disposition(&self) -> Option<i64> {
        self.request.as_ref().and_then(|r| r.disposition)
    }

    fn requester(&self) -> Option<&str> {
        self.request.as_ref().and_then(|r| r.requester.as_deref())
    }

    fn attribute(&self, name: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
            .filter(|value| !value.is_empty())
    }

    /// The request's attributes as `name=value`: the RequestAttributes rows, or for a request
    /// without any, the attribute text of its Requests row (`name:value` lines).
    fn attribute_list(&self) -> Vec<String> {
        if !self.attributes.is_empty() {
            return self
                .attributes
                .iter()
                .map(|(name, value)| format!("{name}={value}"))
                .collect();
        }
        self.request
            .as_ref()
            .and_then(|r| r.attributes.as_deref())
            .map(|text| {
                text.lines()
                    .filter_map(|line| line.split_once(':'))
                    .map(|(name, value)| format!("{name}={value}"))
                    .take(MAX_ROWS_PER_REQUEST)
                    .collect()
            })
            .unwrap_or_default()
    }

    fn decode_certificate(&mut self) {
        let Some(der) = self.certificate_row.as_ref().and_then(|c| c.raw.as_ref()) else {
            if matches!(self.disposition(), Some(20 | 21)) {
                self.problems.push(
                    "the request was issued, but the Certificates table holds no certificate for it"
                        .into(),
                );
            }
            return;
        };
        self.thumbprint = Some(util::hex_lower(&Sha1::digest(der)));
        if der.len() > MAX_CERTIFICATE_BYTES {
            self.problems.push(format!(
                "the certificate is {} bytes, more than the {} decoded",
                fmt_num(der.len()),
                fmt_num(MAX_CERTIFICATE_BYTES)
            ));
            return;
        }
        match certificate::certificate(der) {
            Ok(decoded) => self.certificate = Some(decoded),
            Err(why) => self
                .problems
                .push(format!("the certificate could not be decoded: {why}")),
        }
    }

    /// The subject alternative names, key usages, application policies, SID and template of the
    /// certificate, or of a request without one, from its rows in CertificateExtensions (the
    /// first enabled row of each extension, else the first one).
    fn read_extensions(&mut self) {
        let from_certificate: Vec<(String, Vec<u8>)>;
        let found: Vec<(String, Vec<u8>)> = if let Some(certificate) = &self.certificate {
            self.source = Some(ExtensionSource::Certificate);
            from_certificate = certificate
                .extensions
                .iter()
                .map(|e| (e.oid.clone(), e.value.clone()))
                .collect();
            from_certificate
        } else {
            let mut rows: Vec<&ExtensionRow> = self
                .extensions
                .iter()
                .filter(|row| row.value.is_some())
                .collect();
            // Enabled rows first, keeping their order.
            rows.sort_by_key(|row| row.flags & 0x2 != 0);
            rows.into_iter()
                .map(|row| (row.oid.clone(), row.value.clone().unwrap_or_default()))
                .collect()
        };
        let mut seen = HashSet::new();
        for (oid, value) in found {
            if !seen.insert(oid.clone()) {
                continue;
            }
            let label = lookup(EXTENSION_NAMES, oid.as_str()).unwrap_or(oid.as_str());
            let outcome = match oid.as_str() {
                OID_SAN => certificate::general_names(&value).map(|names| self.names = names),
                OID_SID_EXTENSION => certificate::general_names(&value).map(|names| {
                    self.extension_sid = names.sid.into_iter().next();
                }),
                OID_EKU => certificate::key_usages(&value).map(|oids| self.key_usages = Some(oids)),
                OID_APPLICATION_POLICIES => {
                    certificate::policies(&value).map(|oids| self.policies = Some(oids))
                }
                OID_TEMPLATE => {
                    certificate::template_oid(&value).map(|oid| self.template_oid = Some(oid))
                }
                OID_TEMPLATE_NAME => {
                    certificate::template_name(&value).map(|name| self.template_name = Some(name))
                }
                _ => continue,
            };
            if self.source.is_none() {
                self.source = Some(ExtensionSource::Table);
            }
            if let Err(why) = outcome {
                self.problems
                    .push(format!("the {label} extension could not be read: {why}"));
            }
        }
        if self.certificate.is_some() {
            if self.key_usages.is_none() && self.policies.is_none() {
                self.client_authentication = vec![NO_EKU.to_string()];
            } else {
                let mut purposes: Vec<String> = Vec::new();
                for oid in self.key_usages.iter().chain(self.policies.iter()).flatten() {
                    let name = purpose_name(oid);
                    if CLIENT_AUTHENTICATION.contains(&oid.as_str()) && !purposes.contains(&name) {
                        purposes.push(name);
                    }
                }
                self.client_authentication = purposes;
            }
        }
    }

    /// Compare the Certificates columns with the certificate they describe.
    fn check_columns(&mut self) {
        let (Some(row), Some(certificate)) = (&self.certificate_row, &self.certificate) else {
            return;
        };
        let mut problems = Vec::new();
        if let Some(serial) = &row.serial
            && normalized_serial(serial) != normalized_serial(&certificate.serial)
        {
            problems.push(format!(
                "SerialNumber in the Certificates table ({serial}) differs from the certificate's ({})",
                certificate.serial
            ));
        }
        if let (Some(hash), Some(thumbprint)) = (&row.hash, &self.thumbprint)
            && normalized_hash(hash) != *thumbprint
        {
            problems.push(format!(
                "CertificateHash in the Certificates table ({hash}) differs from the certificate's SHA-1 ({thumbprint})"
            ));
        }
        for (column, stored, decoded) in [
            ("NotBefore", row.not_before, &certificate.not_before),
            ("NotAfter", row.not_after, &certificate.not_after),
        ] {
            // The table keeps fractions of a second; the certificate whole seconds.
            if let Some(ticks) = stored {
                let whole = crate::lnk::filetime(ticks - ticks % 10_000_000);
                if whole != *decoded {
                    problems.push(format!(
                        "{column} in the Certificates table ({}) differs from the certificate's ({decoded})",
                        crate::lnk::filetime(ticks)
                    ));
                }
            }
        }
        self.problems.extend(problems);
    }

    fn identity_notes(&mut self, facts: &Facts) {
        let Some(requester) = self.requester().map(str::to_string) else {
            return;
        };
        let account = account(&requester).to_string();
        let host = account.strip_suffix('$').map(str::to_string);
        let recorded = self.certificate_row.as_ref().and_then(|c| c.upn.clone());
        let mut found = Vec::new();
        for upn in &self.names.upn {
            if !upn_matches(upn, &account, recorded.as_deref()) {
                found.push(format!(
                    "SAN UPN {upn} does not match the requester {requester}"
                ));
            }
        }
        match &host {
            Some(host) => {
                for dns in foreign_dns(&self.names.dns, host) {
                    found.push(format!(
                        "SAN DNS name {dns} does not match the requesting computer {requester}"
                    ));
                }
            }
            None if !self.client_authentication.is_empty() => {
                for dns in &self.names.dns {
                    found.push(format!(
                        "SAN DNS name {dns} is in a client authentication certificate requested by a user account"
                    ));
                }
            }
            None => {}
        }
        let mut sids: Vec<String> = Vec::new();
        for sid in self
            .extension_sid
            .iter()
            .cloned()
            .chain(self.names.url_sids())
        {
            if !sids.iter().any(|known| same(known, &sid)) {
                sids.push(sid);
            }
        }
        for sid in &sids {
            found.extend(facts.note(sid, &requester));
        }
        let other_identity = !found.is_empty();
        if let Some(extension) = &self.extension_sid {
            for url in self.names.url_sids() {
                if !same(&url, extension) {
                    found.push(format!(
                        "SAN URL SID {url} differs from the SID extension {extension}"
                    ));
                }
            }
        }
        if let Some(asked) = self.attribute("SAN") {
            let issued = self.certificate.as_ref().map(|_| &self.names);
            let unreadable = self.certificate.is_none() && self.thumbprint.is_some();
            for item in asked.split('&').filter(|item| !item.is_empty()) {
                let Some((kind, value)) = item.split_once('=') else {
                    continue;
                };
                let (differs, in_certificate) = match kind.to_lowercase().as_str() {
                    "upn" => (
                        !upn_matches(value, &account, recorded.as_deref()),
                        issued.is_some_and(|n| n.upn.iter().any(|v| same(v, value))),
                    ),
                    "dns" | "fqdn" => (
                        host.as_ref().is_none_or(|host| !dns_matches(value, host)),
                        issued.is_some_and(|n| n.dns.iter().any(|v| same(v, value))),
                    ),
                    "url" => match certificate::url_sid(value) {
                        Some(sid) => (
                            facts.note(&sid, &requester).is_some(),
                            issued.is_some_and(|n| n.url.iter().any(|v| same(v, value))),
                        ),
                        None => continue,
                    },
                    _ => continue,
                };
                if differs {
                    let state = if unreadable {
                        "the issued certificate could not be read"
                    } else if issued.is_none() {
                        "no certificate was issued"
                    } else if in_certificate {
                        "in the issued certificate"
                    } else {
                        "not in the issued certificate"
                    };
                    found.push(format!(
                        "The SAN request attribute asked for {item} ({state})"
                    ));
                }
            }
        }
        if other_identity && self.certificate.is_some() && !self.client_authentication.is_empty() {
            self.client_authentication_for_other = true;
            self.notes.push(format!(
                "Allows client authentication for an identity other than the requester: {}",
                self.client_authentication.join(", ")
            ));
        }
        self.notes.extend(found);
        if let Some(caller) = self.request.as_ref().and_then(|r| r.caller.as_deref())
            && !same(caller, &requester)
        {
            self.notes
                .push(format!("Submitted by {caller} on behalf of {requester}"));
        }
    }

    /// The record's fields, in [`CSV_HEADER`] order.
    fn fields(&self, source: &Source) -> Vec<(&'static str, Json)> {
        let request = self.request.as_ref();
        let row = self.certificate_row.as_ref();
        let certificate = self.certificate.as_ref();
        let mut problems = self.problems.clone();
        let mut time = |column, ticks| time_field(column, ticks, &mut problems);
        let submitted = time("SubmittedWhen", request.and_then(|r| r.submitted));
        let resolved = time("ResolvedWhen", request.and_then(|r| r.resolved));
        let revoked = time("RevokedWhen", request.and_then(|r| r.revoked));
        let effective = time(
            "RevokedEffectiveWhen",
            request.and_then(|r| r.revoked_effective),
        );
        // The validity of the certificate, or of a certificate the table says was issued
        // (it has a serial number) but whose bytes are missing.
        let (not_before, not_after) = match certificate {
            Some(c) => (json!(c.not_before), json!(c.not_after)),
            None if row.is_some_and(|r| r.serial.is_some()) => (
                time("NotBefore", row.and_then(|r| r.not_before)),
                time("NotAfter", row.and_then(|r| r.not_after)),
            ),
            None => (Json::Null, Json::Null),
        };
        let disposition = self.disposition();
        let revoked_state = request.is_some_and(|r| r.revoked.is_some()) || disposition == Some(21);
        let reason = request
            .and_then(|r| r.revoked_reason)
            .filter(|_| revoked_state);
        let template = self
            .attribute("CertificateTemplate")
            .map(str::to_string)
            .or_else(|| self.template_name.clone())
            .or_else(|| {
                row.and_then(|r| r.template.clone())
                    .filter(|template| !is_oid(template))
            });
        let template_oid = row
            .and_then(|r| r.template.clone())
            .filter(|template| is_oid(template))
            .or_else(|| self.template_oid.clone());
        let serial = certificate
            .map(|c| c.serial.clone())
            .or_else(|| row.and_then(|r| r.serial.as_deref()).map(normalized_serial));
        let hash = self
            .thumbprint
            .clone()
            .or_else(|| row.and_then(|r| r.hash.as_deref()).map(normalized_hash));
        let key_algorithm = row
            .and_then(|r| r.key_algorithm.clone())
            .or_else(|| certificate.map(|c| c.key_algorithm.clone()))
            .filter(|oid| !oid.is_empty())
            .map(|oid| lookup(KEY_ALGORITHMS, oid.as_str()).map_or(oid.clone(), str::to_string));
        let subject = row
            .and_then(|r| r.subject.clone())
            .or_else(|| certificate.map(|c| c.subject.clone()))
            .filter(|subject| !subject.is_empty());
        let source_name = match self.source {
            Some(ExtensionSource::Certificate) => Some("Certificate"),
            Some(ExtensionSource::Table) => Some(EXTENSIONS),
            None => None,
        };
        let names = |list: &[String]| json!(list);
        let purposes = |list: &Option<Vec<String>>| {
            json!(
                list.iter()
                    .flatten()
                    .map(|oid| purpose_name(oid))
                    .collect::<Vec<_>>()
            )
        };
        let unsigned = |value: Option<i64>| value.map_or(Json::Null, |v| json!(v & 0xffff_ffff));
        let opt = |value: Option<String>| value.map_or(Json::Null, |v| json!(v));
        problems.dedup();
        vec![
            ("SubmittedTime", submitted),
            ("ResolvedTime", resolved),
            ("RevokedTime", revoked),
            ("RevocationEffectiveTime", effective),
            ("RequestID", json!(self.id)),
            (
                "Disposition",
                disposition.map_or(Json::Null, |d| json!(disposition_name(d))),
            ),
            ("DispositionValue", unsigned(disposition)),
            ("Requester", opt(self.requester().map(str::to_string))),
            ("Caller", opt(request.and_then(|r| r.caller.clone()))),
            (
                "RequestMachine",
                opt(self
                    .attribute("rmd")
                    .or_else(|| self.attribute("ccm"))
                    .map(str::to_string)),
            ),
            ("Template", opt(template)),
            ("TemplateOID", opt(template_oid)),
            ("SubjectDN", opt(subject)),
            (
                "RequestSubjectDN",
                opt(request.and_then(|r| r.subject.clone())),
            ),
            ("UPN", opt(row.and_then(|r| r.upn.clone()))),
            ("SanUPN", names(&self.names.upn)),
            ("SanDNS", names(&self.names.dns)),
            ("SanEmail", names(&self.names.email)),
            ("SanURL", names(&self.names.url)),
            ("SanSID", names(&self.names.url_sids())),
            ("SanOther", names(&self.names.other)),
            ("ExtensionSID", opt(self.extension_sid.clone())),
            ("ExtensionSource", opt(source_name.map(str::to_string))),
            (
                "RequestedSAN",
                opt(self.attribute("SAN").map(str::to_string)),
            ),
            ("EnhancedKeyUsage", purposes(&self.key_usages)),
            ("ApplicationPolicies", purposes(&self.policies)),
            ("ClientAuthentication", json!(self.client_authentication)),
            ("IdentityNotes", json!(self.notes)),
            ("SerialNumber", opt(serial)),
            ("NotBefore", not_before),
            ("NotAfter", not_after),
            ("CertificateHash", opt(hash)),
            ("KeyAlgorithm", opt(key_algorithm)),
            (
                "KeyLength",
                row.and_then(|r| r.key_length)
                    .map_or(Json::Null, |v| json!(v)),
            ),
            (
                "IssuerDN",
                opt(certificate
                    .map(|c| c.issuer.clone())
                    .filter(|issuer| !issuer.is_empty())),
            ),
            (
                "RequestType",
                opt(request
                    .and_then(|r| r.request_type)
                    .map(request_type)
                    .filter(|text| !text.is_empty())),
            ),
            (
                "RequestTypeValue",
                unsigned(request.and_then(|r| r.request_type)),
            ),
            (
                "RequestFlags",
                json!(
                    request
                        .and_then(|r| r.flags)
                        .map(|flags| flag_names(REQUEST_FLAGS, flags))
                        .unwrap_or_default()
                ),
            ),
            ("RequestFlagsValue", unsigned(request.and_then(|r| r.flags))),
            (
                "StatusCode",
                opt(request
                    .and_then(|r| r.status)
                    .map(|code| format!("0x{:08x}", code & 0xffff_ffff))),
            ),
            (
                "Status",
                opt(request
                    .and_then(|r| r.status)
                    .and_then(|code| u32::try_from(code & 0xffff_ffff).ok())
                    .and_then(|code| lookup(STATUS_CODES, code))
                    .map(str::to_string)),
            ),
            (
                "DispositionMessage",
                opt(request.and_then(|r| r.message.clone())),
            ),
            (
                "RevocationReason",
                opt(reason.map(|r| revocation_reason(r).to_string())),
            ),
            ("RevocationReasonValue", unsigned(reason)),
            ("RequestAttributes", json!(self.attribute_list())),
            (
                "Extensions",
                json!(
                    self.extensions
                        .iter()
                        .map(|row| {
                            let name = lookup(EXTENSION_NAMES, row.oid.as_str())
                                .map(|name| format!(" {name}"))
                                .unwrap_or_default();
                            format!("{}{name} ({})", row.oid, extension_flags(row.flags))
                        })
                        .collect::<Vec<_>>()
                ),
            ),
            ("SourceFile", json!(source.shown)),
            ("Problems", json!(problems.join("; "))),
        ]
    }
}

/// A serial number as lowercase hexadecimal without spaces or leading zero bytes.
fn normalized_serial(serial: &str) -> String {
    let digits: String = serial
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_lowercase();
    let mut trimmed = digits.as_str();
    while trimmed.len() > 2 && trimmed.starts_with("00") {
        trimmed = &trimmed[2..];
    }
    trimmed.to_string()
}

/// A certificate hash as AD CS stores it (`06 1e c9 …`), as lowercase hexadecimal without spaces.
fn normalized_hash(hash: &str) -> String {
    hash.chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_lowercase()
}

const CSV_HEADER: &[&str] = &[
    "SubmittedTime",
    "ResolvedTime",
    "RevokedTime",
    "RevocationEffectiveTime",
    "RequestID",
    "Disposition",
    "DispositionValue",
    "Requester",
    "Caller",
    "RequestMachine",
    "Template",
    "TemplateOID",
    "SubjectDN",
    "RequestSubjectDN",
    "UPN",
    "SanUPN",
    "SanDNS",
    "SanEmail",
    "SanURL",
    "SanSID",
    "SanOther",
    "ExtensionSID",
    "ExtensionSource",
    "RequestedSAN",
    "EnhancedKeyUsage",
    "ApplicationPolicies",
    "ClientAuthentication",
    "IdentityNotes",
    "SerialNumber",
    "NotBefore",
    "NotAfter",
    "CertificateHash",
    "KeyAlgorithm",
    "KeyLength",
    "IssuerDN",
    "RequestType",
    "RequestTypeValue",
    "RequestFlags",
    "RequestFlagsValue",
    "StatusCode",
    "Status",
    "DispositionMessage",
    "RevocationReason",
    "RevocationReasonValue",
    "RequestAttributes",
    "Extensions",
    "SourceFile",
    "Problems",
];

/// A JSON value as one CSV cell: lists joined with `|`, text as is.
fn cell(value: &Json) -> String {
    match value {
        Json::Null => String::new(),
        Json::String(s) => s.clone(),
        Json::Array(items) => items.iter().map(cell).collect::<Vec<_>>().join("|"),
        other => other.to_string(),
    }
}

/// Where the records go, written one request at a time.
enum Records {
    Csv(Box<csv::Writer<Box<dyn Write>>>),
    /// Pretty JSON objects when `true`, else one object per line.
    Json(Box<dyn Write>, bool),
}

impl Records {
    /// A CSV gets its header now, so that it has one also without records.
    fn new(
        out: Box<dyn Write>,
        output_type: CertLogOutputType,
        header: &[&str],
    ) -> io::Result<Self> {
        Ok(match output_type {
            CertLogOutputType::Csv => {
                let mut csv = csv::Writer::from_writer(out);
                csv.write_record(crate::output_schema::labels(header.iter().copied())?)?;
                Records::Csv(Box::new(csv))
            }
            CertLogOutputType::Json => Records::Json(out, true),
            CertLogOutputType::Jsonl => Records::Json(out, false),
        })
    }

    fn write(&mut self, fields: Vec<(&'static str, Json)>) -> io::Result<()> {
        match self {
            Records::Csv(csv) => csv
                .write_record(fields.iter().map(|(_, value)| cell(value)))
                .map_err(io::Error::other),
            Records::Json(out, pretty) => {
                let map: Map<String, Json> = fields
                    .into_iter()
                    .map(|(key, value)| (key.to_string(), value))
                    .collect();
                crate::output_schema::write_json(&mut *out, &Json::Object(map), *pretty)?;
                out.write_all(b"\n")
            }
        }
    }

    fn finish(self) -> io::Result<()> {
        match self {
            Records::Csv(mut csv) => csv.flush(),
            Records::Json(mut out, _) => out.flush(),
        }
    }
}

/// Prepare both destinations before touching existing output. A bad database or a
/// write failure must not truncate an earlier export, even with -C.
struct Exports<'a> {
    requests: Option<Records>,
    crls: Option<Records>,
    files: Vec<(tempfile::NamedTempFile, &'a Path)>,
}

impl<'a> Exports<'a> {
    fn new(
        opts: &'a CertLogOptions,
        inputs: &[Source],
        other_edbs: &[PathBuf],
    ) -> Result<Self, String> {
        let request = opts.output.as_deref();
        let crl = opts.crl_output.as_deref();
        if let (Some(a), Some(b)) = (request, crl) {
            let target = |p| crate::auto_parse::absolute_candidate(p).map_err(|e| e.to_string());
            let (a, b) = (target(a)?, target(b)?);
            if a.starts_with(&b)
                || b.starts_with(&a)
                || a.as_os_str().eq_ignore_ascii_case(b.as_os_str())
                || same_file::is_same_file(&a, &b).unwrap_or(false)
            {
                return Err("Choose separate files for -o and --crl-output".into());
            }
        }
        for path in request.into_iter().chain(crl) {
            crate::registry::check_not_read(path, || {
                inputs
                    .iter()
                    .flat_map(|source| source.inputs(opts.directory.as_deref()))
                    .chain(other_edbs.iter().cloned())
                    .collect()
            })?;
            util::check_output(path, false, opts.clobber)?;
        }
        let mut files = Vec::new();
        let mut prepare =
            |path: Option<&'a Path>, stdout, header: &[&str]| -> io::Result<Option<Records>> {
                let sink: Box<dyn Write> = if let Some(path) = path {
                    let parent = path
                        .parent()
                        .filter(|p| !p.as_os_str().is_empty())
                        .unwrap_or(Path::new("."));
                    std::fs::create_dir_all(parent)?;
                    let temp = tempfile::NamedTempFile::new_in(parent)?;
                    let writer = io::BufWriter::new(temp.reopen()?);
                    files.push((temp, path));
                    Box::new(writer)
                } else if stdout {
                    Box::new(io::BufWriter::new(io::stdout()))
                } else {
                    return Ok(None);
                };
                Records::new(sink, opts.output_type(), header).map(Some)
            };
        let requests = prepare(request, opts.data_on_stdout(), CSV_HEADER)
            .map_err(|e| format!("Could not open the request output: {e}"))?;
        let crls = prepare(crl, false, crl::HEADER)
            .map_err(|e| format!("Could not open the CRL output: {e}"))?;
        Ok(Self {
            requests,
            crls,
            files,
        })
    }

    fn finish(self, clobber: bool) -> io::Result<()> {
        for records in self.requests.into_iter().chain(self.crls) {
            records.finish()?;
        }
        for (temp, path) in self.files {
            let saved = if clobber {
                temp.persist(path)
            } else {
                temp.persist_noclobber(path)
            };
            saved.map_err(|e| io::Error::other(format!("{}: {}", path.display(), e.error)))?;
        }
        Ok(())
    }
}

// --- parsing ------------------------------------------------------------------------------------

#[derive(Default)]
struct Parsed {
    dirty: bool,
    /// What became of the transaction logs.
    replay: Option<ese_replay::Replay>,
    problems: Vec<String>,
}

/// Counts for the summary.
#[derive(Default)]
struct Stats {
    databases: usize,
    not_ca: usize,
    other_databases: usize,
    unreadable: usize,
    dirty: usize,
    replays: ese_replay::Counts,
    records: usize,
    certificates: usize,
    without_request: usize,
    dispositions: BTreeMap<i64, usize>,
    with_notes: usize,
    client_authentication_for_other: usize,
    review_upn: usize,
    crls: usize,
    crl_problems: usize,
    with_problems: usize,
    problems: usize,
}

fn write_record(
    records: &mut Option<Records>,
    source: &Source,
    record: &Record,
    stats: &mut Stats,
) -> Result<(), Skip> {
    stats.records += 1;
    if record.certificate.is_some() {
        stats.certificates += 1;
    }
    if record.request.is_none() {
        stats.without_request += 1;
    }
    if let Some(disposition) = record.disposition() {
        *stats.dispositions.entry(disposition).or_default() += 1;
    }
    if !record.notes.is_empty() {
        stats.with_notes += 1;
    }
    if record.client_authentication_for_other {
        stats.client_authentication_for_other += 1;
    }
    let fields = record.fields(source);
    if fields
        .iter()
        .any(|(key, value)| *key == "Problems" && value.as_str().is_some_and(|p| !p.is_empty()))
    {
        stats.with_problems += 1;
    }
    if let Some(records) = records {
        records.write(fields).map_err(Skip::Write)?;
    }
    Ok(())
}

/// Read one database and write its requests.
fn parse(
    source: &Source,
    replay: bool,
    exports: &mut Exports<'_>,
    stats: &mut Stats,
) -> Result<Parsed, Skip> {
    let mapped = open(&source.path)?;
    let data = mapped.bytes();
    if data.len() < 8 || data[4..8] != ESE_SIGNATURE {
        return Err(Skip::NotCa(
            "not an ESE database (no ESE signature at offset 4)".into(),
        ));
    }
    // A dirty database is read with its transaction logs replayed in memory.
    let opened = ese_replay::open_certlog(data, &source.path, replay, source.streams.as_ref())
        .map_err(|e| Skip::NotCa(e.to_string()))?;
    let db = opened.db;
    if !is_ca_database(&db) {
        return Err(Skip::NotCa(
            "no Requests table with a RequestID column or recognizable AD CS CRLs table".into(),
        ));
    }
    let mut parsed = Parsed {
        dirty: db.dirty(),
        replay: Some(opened.replay),
        problems: db.problems.clone(),
    };
    for name in [REQUESTS, CERTIFICATES, ATTRIBUTES, EXTENSIONS] {
        if db.table(name).is_none() {
            parsed
                .problems
                .push(format!("the database has no {name} table"));
        }
    }
    crl::read(&db, source, &mut exports.crls, stats, &mut parsed)?;
    let facts = read_facts(&db);
    if facts.full {
        parsed.problems.push(format!(
            "more than {} accounts or SIDs: SIDs are compared with the first ones only",
            fmt_num(MAX_FACTS)
        ));
    }
    if facts.accounts_full {
        parsed.problems.push(format!(
            "more than {} requesting accounts: UPNs are compared with the first ones only",
            fmt_num(MAX_FACTS)
        ));
    }
    let mut attributes = Grouped::new(&db, ATTRIBUTES, read_attribute);
    let mut extensions = Grouped::new(&db, EXTENSIONS, read_extension);
    let mut upns = UpnHistory::default();
    let mut pairs = Pairs::new(&db);
    for (request, certificate) in pairs.by_ref() {
        let id = request
            .as_ref()
            .map(|r| r.id)
            .or(certificate.as_ref().map(|c| c.id))
            .unwrap_or_default();
        let mut record = Record::new(
            request,
            certificate,
            attributes.take(id),
            extensions.take(id),
            &facts,
        );
        if upns.observe(&mut record, &facts) {
            stats.review_upn += 1;
        }
        write_record(&mut exports.requests, source, &record, stats)?;
    }
    if upns.limited {
        parsed
            .problems
            .push("Some UPN history was omitted due to the account or name length limit".into());
    }
    parsed.problems.extend(pairs.problems());
    parsed.problems.extend(attributes.finish());
    parsed.problems.extend(extensions.finish());
    Ok(parsed)
}

// --- command ------------------------------------------------------------------------------------

/// Run the command; returns the exit status.
pub fn run(opts: &CertLogOptions) -> i32 {
    let no_color = opts.common.no_color;
    let data_on_stdout = opts.data_on_stdout();
    let report_error = |bar: Option<&ProgressBar>, msg: &str| {
        if data_on_stdout {
            eprintln!("{msg}");
        } else {
            progress::suspended(bar, || error_msg(no_color, msg));
        }
    };

    // --- inputs ---------------------------------------------------------------------------
    let mut stats = Stats::default();
    let (inputs, other_edbs) = match (&opts.filepath, &opts.directory) {
        (Some(f), _) => {
            if !f.is_file() {
                report_error(None, &format!("The file does not exist: {}", f.display()));
                return 1;
            }
            (vec![Source::given(f.clone())], vec![])
        }
        (None, Some(d)) => {
            if !d.is_dir() {
                report_error(
                    None,
                    &format!("The directory does not exist: {}", d.display()),
                );
                return 1;
            }
            let (found, others) = find_inputs(d);
            if found.is_empty() {
                report_error(
                    None,
                    &format!(
                        "No AD CS CA databases (<CA name>.edb in a CertLog folder or an .edb file with the CA tables) were found in {}",
                        d.display()
                    ),
                );
                return 1;
            }
            stats.other_databases = others.len();
            (found, others)
        }
        (None, None) => unreachable!("clap requires -f or -d"),
    };
    let mut exports = match Exports::new(opts, &inputs, &other_edbs) {
        Ok(exports) => exports,
        Err(msg) => {
            report_error(None, &msg);
            return 1;
        }
    };
    if !data_on_stdout {
        let total: u64 = inputs
            .iter()
            .map(|source| source.path.metadata().map_or(0, |m| m.len()))
            .sum();
        p_label(no_color, "Database files: ", &fmt_num(inputs.len()));
        p_label(no_color, "Total file size: ", &util::size_display(total));
        p(None, "", true);
    }
    let bar = (!data_on_stdout).then(|| {
        p(
            JunteiColor::Orange.rdg(no_color),
            "Parsing in progress. Please wait.",
            true,
        );
        p(None, "", true);
        progress::progress_bar(inputs.len(), no_color)
    });

    // --- read and write ---------------------------------------------------------------------
    let mut printed = 0usize;
    let report = |bar: Option<&ProgressBar>, printed: &mut usize, message: &str| {
        *printed += 1;
        if *printed <= MAX_PRINTED_ERRORS {
            report_error(bar, message);
        }
    };
    for source in &inputs {
        if let Some(b) = &bar {
            b.set_message(progress::message(&source.path));
        }
        match parse(source, !opts.no_log_replay, &mut exports, &mut stats) {
            Ok(parsed) => {
                stats.databases += 1;
                if let Some(replay) = &parsed.replay {
                    if let Some(note) = replay.note(&source.shown) {
                        if data_on_stdout {
                            eprintln!("{note}");
                        } else {
                            progress::suspended(bar.as_ref(), || p(None, &note, true));
                        }
                    }
                    replay.emit(&source.shown);
                    stats.replays.add(replay);
                }
                if parsed.dirty {
                    stats.dirty += 1;
                }
                stats.problems += parsed.problems.len();
                for problem in &parsed.problems {
                    report(
                        bar.as_ref(),
                        &mut printed,
                        &format!("{}: {problem}", source.shown),
                    );
                }
            }
            Err(Skip::NotCa(why)) => {
                stats.not_ca += 1;
                report(
                    bar.as_ref(),
                    &mut printed,
                    &format!("Not read as an AD CS CA database: {}: {why}", source.shown),
                );
            }
            Err(Skip::Write(e)) => {
                if let Some(b) = &bar {
                    b.abandon();
                }
                report_error(None, &format!("Could not write the records: {e}"));
                return 1;
            }
            Err(Skip::Unreadable(why)) => {
                stats.unreadable += 1;
                report(
                    bar.as_ref(),
                    &mut printed,
                    &format!("Could not read {}: {why}", source.shown),
                );
            }
        }
        if let Some(b) = &bar {
            b.inc(1);
        }
    }
    if printed > MAX_PRINTED_ERRORS {
        report_error(
            bar.as_ref(),
            &format!(
                "{} more messages were not printed",
                fmt_num(printed - MAX_PRINTED_ERRORS)
            ),
        );
    }
    if let Some(b) = &bar {
        b.finish_with_message(progress::finished_message(no_color));
    }
    let summary_only = opts.output.is_none() && !data_on_stdout;
    let any_records =
        stats.records > 0 || (stats.crls > 0 && (opts.crl_output.is_some() || summary_only));
    if any_records && let Err(e) = exports.finish(opts.clobber) {
        report_error(None, &format!("Could not write the records: {e}"));
        return 1;
    }

    // --- summary ---------------------------------------------------------------------------
    if !data_on_stdout {
        print_summary(&stats, no_color);
        if any_records {
            if let Some(out) = &opts.output {
                p_label(
                    no_color,
                    "Results saved: ",
                    &format!("{} ({})", out.display(), util::file_size_display(out)),
                );
                if let Some(crl) = &opts.crl_output {
                    p_label(
                        no_color,
                        "CRLs saved: ",
                        &format!("{} ({})", crl.display(), util::file_size_display(crl)),
                    );
                }
            } else {
                p(
                    None,
                    "To save every record, add -o <FILE> for requests and --crl-output <FILE> for CRLs (-t csv, json or jsonl).",
                    true,
                );
            }
        }
    }
    i32::from(!any_records)
}

fn print_summary(stats: &Stats, no_color: bool) {
    p(None, "", true);
    p_label(no_color, "Databases read: ", &fmt_num(stats.databases));
    if stats.not_ca > 0 {
        p_label(no_color, "Not CA databases: ", &fmt_num(stats.not_ca));
    }
    if stats.other_databases > 0 {
        p_label(
            no_color,
            "Other ESE databases skipped: ",
            &fmt_num(stats.other_databases),
        );
    }
    if stats.unreadable > 0 {
        p_label(no_color, "Could not read: ", &fmt_num(stats.unreadable));
    }
    stats.replays.print(no_color);
    if stats.dirty > 0 {
        p_label(
            no_color,
            "Dirty shutdown (transaction logs not replayed): ",
            &fmt_num(stats.dirty),
        );
    }
    p_label(no_color, "Certificate requests: ", &fmt_num(stats.records));
    p_label(
        no_color,
        "Certificate revocation lists: ",
        &fmt_num(stats.crls),
    );
    if stats.crl_problems > 0 {
        p_label(
            no_color,
            "CRLs with problems: ",
            &fmt_num(stats.crl_problems),
        );
    }
    if !stats.dispositions.is_empty() {
        p_label(
            no_color,
            "Dispositions: ",
            &stats
                .dispositions
                .iter()
                .map(|(value, n)| format!("{} {}", disposition_name(*value), fmt_num(*n)))
                .collect::<Vec<_>>()
                .join(", "),
        );
    }
    p_label(
        no_color,
        "Certificates decoded: ",
        &fmt_num(stats.certificates),
    );
    if stats.without_request > 0 {
        p_label(
            no_color,
            "Certificates without a request row: ",
            &fmt_num(stats.without_request),
        );
    }
    p_label(
        no_color,
        "Requests with identity notes: ",
        &fmt_num(stats.with_notes),
    );
    if stats.client_authentication_for_other > 0 {
        p_label(
            no_color,
            "Client authentication for another identity: ",
            &fmt_num(stats.client_authentication_for_other),
        );
    }
    if stats.review_upn > 0 {
        p_label(
            no_color,
            "Client authentication UPNs to review: ",
            &fmt_num(stats.review_upn),
        );
    }
    if stats.with_problems > 0 {
        p_label(
            no_color,
            "Requests with problems: ",
            &fmt_num(stats.with_problems),
        );
    }
    if stats.problems > 0 {
        p_label(no_color, "Database problems: ", &fmt_num(stats.problems));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_staging_identifies_the_ca_catalog_without_copying_unrelated_databases() {
        let mut data = Vec::new();
        flate2::read::GzDecoder::new(
            &include_bytes!("../test_files/certlog/dissect/CertLog.edb.gz")[..],
        )
        .read_to_end(&mut data)
        .unwrap();
        let (head, tail) = data.split_at(4096);
        let stage = |name| image_catalog(name, head.to_vec(), tail).unwrap();
        assert!(stage("Relocated.EDB"));
        assert!(!stage("tmp.edb"));
        assert!(!stage("other.db"));
        assert!(!image_catalog("Truncated.edb", head.to_vec(), io::empty()).unwrap());
        assert!(!image_catalog("Other.edb", vec![0; 4096], tail).unwrap());
        let dirs = Path::new(env!("CARGO_MANIFEST_DIR"));
        let unrelated = File::open(dirs.join("test_files/srum/win10_rathbunvm_SRUDB.dat")).unwrap();
        let mut input = io::BufReader::new(unrelated);
        let mut head = vec![0; 4096];
        input.read_exact(&mut head).unwrap();
        assert!(!image_catalog("Other.edb", head, input).unwrap());
    }

    /// DER of a GeneralNames value with one UPN.
    fn upn_san(upn: &str) -> Vec<u8> {
        let mut text = vec![0x0c, upn.len() as u8];
        text.extend(upn.as_bytes());
        let mut explicit = vec![0xa0, text.len() as u8];
        explicit.extend(text);
        let mut other = vec![
            0x06, 0x0a, 0x2b, 0x06, 0x01, 0x04, 0x01, 0x82, 0x37, 0x14, 0x02, 0x03,
        ];
        other.extend(explicit);
        let mut name = vec![0xa0, other.len() as u8];
        name.extend(other);
        let mut names = vec![0x30, name.len() as u8];
        names.extend(name);
        names
    }

    fn request(id: i64, requester: &str, disposition: i64) -> RequestRow {
        RequestRow {
            id,
            disposition: Some(disposition),
            requester: Some(requester.into()),
            caller: Some(requester.into()),
            ..RequestRow::default()
        }
    }

    #[test]
    fn single_database_ignores_registry_and_logs_outside_its_directory() {
        use crate::persistence_hunter::checks::registry_tests::{Builder, Node};
        use std::fs;
        let tmp = tempfile::tempdir().unwrap();
        let host = tmp.path();
        let mut tree = Node::default();
        tree.number("Select", "Current", 1);
        let key = r"ControlSet001\Services\CertSvc\Configuration";
        tree.text(key, "DBDirectory", r"D:\CA");
        tree.text(key, "DBLogDirectory", r"C:\Logs");
        let hive = host.join("C/Windows/System32/config/SYSTEM");
        let log = host.join("C/Logs/edb.log");
        let db = host.join("D/CA/Example.edb");
        let local = db.with_file_name("edb.chk");
        for p in [&hive, &log, &db, &local] {
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, []).unwrap();
        }
        fs::write(&hive, Builder::new().hive(&tree, "SYSTEM")).unwrap();
        // -d has an explicit evidence root and can discover the other volume.
        let captured = Source::under(host, db.clone(), host);
        assert!(captured.streams.is_some());
        assert!(
            captured
                .inputs(Some(host))
                .any(|p| p.ends_with("Logs/edb.log"))
        );
        // -f may be a standalone copy anywhere on the analyst's Windows drive.
        let single = Source::given(db.clone());
        assert!(single.streams.is_none());
        assert_eq!(single.inputs(None).collect::<Vec<_>>(), [db, local]);
    }

    fn source() -> Source {
        Source {
            path: PathBuf::from("CA.edb"),
            shown: "CA.edb".into(),
            streams: None,
        }
    }

    fn field<'a>(fields: &'a [(&'static str, Json)], key: &str) -> &'a Json {
        &fields.iter().find(|(k, _)| *k == key).unwrap().1
    }

    #[test]
    fn column_names_are_kept_by_the_json_normalizer() {
        for name in CSV_HEADER.iter().chain(crl::HEADER) {
            assert_eq!(crate::output_schema::name(name), *name);
            assert_eq!(crate::output_schema::field_name(name), *name);
        }
        let record = Record::new(
            Some(request(1, "EXAMPLE\\analyst", 31)),
            None,
            Vec::new(),
            Vec::new(),
            &Facts::default(),
        );
        let keys: Vec<&str> = record.fields(&source()).iter().map(|(k, _)| *k).collect();
        assert_eq!(keys, CSV_HEADER);
    }

    #[test]
    fn codes_are_named() {
        assert_eq!(request_type(0x100), "PKCS10");
        assert_eq!(request_type(0x40100), "PKCS10, Full Response");
        assert_eq!(request_type(0x20400), "CMC, RPC");
        assert_eq!(request_type(0x8000_0100), "PKCS10, 0x80000000");
        assert_eq!(
            flag_names(REQUEST_FLAGS, 0x8000_0004_u32 as i32 as i64),
            ["Force UTF-8", "Publish error"]
        );
        assert_eq!(flag_names(REQUEST_FLAGS, 0x10_0000), ["0x100000"]);
        assert_eq!(extension_flags(0x1_0002), "Request, disabled");
        assert_eq!(extension_flags(0x2_0001), "Policy module, critical");
        assert_eq!(extension_flags(0xa_0000), "Origin 0xa0000");
        assert_eq!(disposition_name(20), "Issued");
        assert_eq!(disposition_name(30), "Failed");
        assert_eq!(disposition_name(99), "Unknown");
        assert_eq!(revocation_reason(-1), "Release from hold");
        assert_eq!(revocation_reason(7), "Unknown");
        assert_eq!(normalized_serial("00 8a 01"), "8a01");
        assert_eq!(normalized_hash("06 1E c9"), "061ec9");
        assert!(is_oid("1.3.6.1.4.1.311.21.8.1.2"));
        assert!(!is_oid("User") && !is_oid("1.") && !is_oid("12"));
    }

    #[test]
    fn identities_are_compared_by_account() {
        assert!(upn_matches("Analyst@example.test", "analyst", None));
        assert!(upn_matches(
            "a.user@example.test",
            "auser",
            Some("A.User@example.test")
        ));
        assert!(!upn_matches("administrator@example.test", "analyst", None));
        assert!(dns_matches("HOST01.example.test", "host01"));
        assert!(dns_matches(
            "averyveryverylongname.example.test",
            "averyveryverylo"
        ));
        assert!(!dns_matches("host010.example.test", "host01"));
        let names = vec![
            "dc01.example.test".to_string(),
            "example.test".to_string(),
            "EXAMPLE".to_string(),
            "host02.example.test".to_string(),
        ];
        assert_eq!(
            foreign_dns(&names, "dc01"),
            [&names[2], &names[3]],
            "a parent domain of the computer's own name is not foreign"
        );
        assert_eq!(account("EXAMPLE\\analyst"), "analyst");
        assert_eq!(account("analyst"), "analyst");
        assert!(is_rid_500("S-1-5-21-1-2-3-500"));
        assert!(!is_rid_500("S-1-5-21-1-2-3-1500") && !is_rid_500("S-1-5-32-500"));
    }

    #[test]
    fn recorded_upn_changes_are_review_leads_even_without_a_sid_extension() {
        fn issued(id: i64, requester: &str, upn: &str) -> Record {
            let mut r = Record {
                id,
                request: Some(request(id, requester, 20)),
                certificate_row: Some(CertificateRow {
                    upn: Some(upn.into()),
                    ..Default::default()
                }),
                certificate: Some(Certificate::default()),
                client_authentication: vec!["Client Authentication".into()],
                ..Default::default()
            };
            r.names.upn.push(upn.into());
            r.identity_notes(&Facts::default());
            r
        }
        let mut facts = Facts::default();
        for requester in [
            r"EXAMPLE\Alice",
            r"OTHER\bob",
            r"OTHER\carol",
            r"OTHER\Node$",
        ] {
            facts.requester(requester);
        }
        let mut history = UpnHistory::default();
        let mut observe = |record: &mut Record| history.observe(record, &facts);
        assert!(!observe(&mut issued(
            1,
            r"EXAMPLE\Alice",
            "alice@example.test"
        )));
        assert!(!observe(&mut issued(
            2,
            r"example\ALICE",
            "ALICE@example.test"
        )));
        let mut changed = issued(3, r"EXAMPLE\alice", "administrator@example.test");
        assert!(observe(&mut changed));
        assert!(changed.notes[0].contains("request 2 recorded ALICE@example.test"));
        assert!(!changed.client_authentication_for_other);
        // E-mail style UPNs that differ from the account name are normal.
        let mut alias = issued(4, r"OTHER\alice", "alice.smith@other.test");
        assert!(!observe(&mut alias));
        assert!(alias.notes.is_empty());
        let mut bare = issued(5, r"OTHER\bob", "Administrator");
        assert!(observe(&mut bare));
        assert!(bare.notes[0].contains("has no domain part"));
        assert!(!bare.client_authentication_for_other);
        let mut denied = issued(6, r"OTHER\bob", "admin@example.test");
        denied.request.as_mut().unwrap().disposition = Some(31);
        assert!(!observe(&mut denied));
        let mut server = issued(7, r"OTHER\bob", "admin@example.test");
        server.client_authentication.clear();
        assert!(!observe(&mut server));
        assert!(!observe(&mut issued(8, r"OTHER\Node$", "node@other.test")));
        let mut supplied = issued(9, r"OTHER\bob", "evil@example.test");
        supplied.certificate_row.as_mut().unwrap().upn = Some("bob@other.test".into());
        assert!(
            !observe(&mut supplied),
            "the existing foreign SAN check covers this"
        );
        let mut computer = issued(10, r"OTHER\dave", "DC01$@other.test");
        assert!(observe(&mut computer));
        assert!(computer.notes[0].contains("names a computer account"));
        let mut builtin = issued(11, r"OTHER\erin", "Administrator@other.test");
        assert!(observe(&mut builtin));
        assert!(builtin.notes[0].contains("built-in Administrator"));
        let mut other = issued(12, r"OTHER\frank", "Carol@other.test");
        assert!(observe(&mut other));
        assert!(other.notes[0].contains("names another account"));
        assert!(!observe(&mut issued(
            13,
            r"OTHER\grace",
            "grace.hopper@other.test"
        )));
    }

    #[test]
    fn sids_are_compared_with_the_accounts_own_certificates() {
        let mut facts = Facts::default();
        facts.add("EXAMPLE\\administrator", 4, "S-1-5-21-1-2-3-500");
        facts.add("EXAMPLE\\analyst", 3, "S-1-5-21-1-2-3-1105");
        assert_eq!(facts.note("s-1-5-21-1-2-3-1105", "example\\ANALYST"), None);
        assert_eq!(
            facts
                .note("S-1-5-21-1-2-3-500", "EXAMPLE\\analyst")
                .unwrap(),
            "SID S-1-5-21-1-2-3-500 is in the SID extension of the certificate that EXAMPLE\\administrator requested (request 4)"
        );
        assert_eq!(
            facts
                .note("S-1-5-21-1-2-3-1106", "EXAMPLE\\analyst")
                .unwrap(),
            "SID S-1-5-21-1-2-3-1106 differs from SID S-1-5-21-1-2-3-1105 in the SID extension of the requester's certificate of request 3"
        );
        assert_eq!(
            facts
                .note("S-1-5-21-9-9-9-500", "EXAMPLE\\operator")
                .unwrap(),
            "SID S-1-5-21-9-9-9-500 is a domain's built-in Administrator account (RID 500)"
        );
        assert_eq!(
            facts.note("S-1-5-21-9-9-9-500", "OTHER\\Administrator"),
            None
        );
        assert_eq!(facts.note("S-1-5-21-9-9-9-1000", "EXAMPLE\\operator"), None);
    }

    #[test]
    fn a_denied_request_is_read_from_its_extension_rows() {
        let san = upn_san("administrator@example.test");
        let record = Record::new(
            Some(request(5, "EXAMPLE\\analyst", 31)),
            None,
            vec![
                ("CertificateTemplate".into(), "User".into()),
                ("SAN".into(), "upn=administrator@example.test".into()),
            ],
            vec![
                // A disabled row is read only when no enabled one says otherwise.
                ExtensionRow {
                    flags: 0x1_0002,
                    oid: OID_SAN.into(),
                    value: Some(upn_san("other@example.test")),
                },
                ExtensionRow {
                    flags: 0x2_0000,
                    oid: OID_SAN.into(),
                    value: Some(san),
                },
            ],
            &Facts::default(),
        );
        let fields = record.fields(&source());
        assert_eq!(
            field(&fields, "SanUPN"),
            &json!(["administrator@example.test"])
        );
        assert_eq!(
            field(&fields, "ExtensionSource"),
            &json!("CertificateExtensions")
        );
        assert_eq!(field(&fields, "ClientAuthentication"), &json!([]));
        assert_eq!(
            field(&fields, "IdentityNotes"),
            &json!([
                "SAN UPN administrator@example.test does not match the requester EXAMPLE\\analyst",
                "The SAN request attribute asked for upn=administrator@example.test (no certificate was issued)"
            ])
        );
        assert_eq!(
            field(&fields, "Extensions"),
            &json!([
                "2.5.29.17 Subject Alternative Name (Request, disabled)",
                "2.5.29.17 Subject Alternative Name (Policy module)"
            ])
        );
        assert_eq!(field(&fields, "Template"), &json!("User"));
        assert_eq!(field(&fields, "Problems"), &json!(""));
    }

    #[test]
    fn missing_or_broken_certificates_are_reported() {
        let issued = Record::new(
            Some(request(7, "EXAMPLE\\analyst", 20)),
            Some(CertificateRow {
                id: 7,
                serial: Some("1a2b".into()),
                not_before: Some(134_000_000_000_000_000),
                ..CertificateRow::default()
            }),
            Vec::new(),
            Vec::new(),
            &Facts::default(),
        );
        let fields = issued.fields(&source());
        assert_eq!(field(&fields, "SerialNumber"), &json!("1a2b"));
        assert_eq!(
            field(&fields, "NotBefore"),
            &json!(crate::lnk::filetime(134_000_000_000_000_000))
        );
        assert!(
            field(&fields, "Problems")
                .as_str()
                .unwrap()
                .contains("holds no certificate"),
            "{fields:?}"
        );
        let broken = Record::new(
            Some(request(8, "EXAMPLE\\analyst", 20)),
            Some(CertificateRow {
                id: 8,
                raw: Some(vec![0x30, 0x82, 0xff, 0xff, 0x01]),
                ..CertificateRow::default()
            }),
            vec![("SAN".into(), "upn=administrator@example.test".into())],
            Vec::new(),
            &Facts::default(),
        );
        let fields = broken.fields(&source());
        assert!(
            field(&fields, "Problems")
                .as_str()
                .unwrap()
                .starts_with("the certificate could not be decoded"),
            "{fields:?}"
        );
        assert_eq!(
            field(&fields, "CertificateHash"),
            &json!(util::hex_lower(&Sha1::digest([
                0x30, 0x82, 0xff, 0xff, 0x01
            ])))
        );
        assert_eq!(
            field(&fields, "IdentityNotes"),
            &json!([
                "The SAN request attribute asked for upn=administrator@example.test (the issued certificate could not be read)"
            ])
        );
        let orphan = Record::new(
            None,
            Some(CertificateRow {
                id: 9,
                ..CertificateRow::default()
            }),
            Vec::new(),
            Vec::new(),
            &Facts::default(),
        );
        let fields = orphan.fields(&source());
        assert_eq!(field(&fields, "RequestID"), &json!(9));
        assert_eq!(
            field(&fields, "Problems"),
            &json!("the Requests table has no row for this certificate")
        );
    }

    #[test]
    fn times_and_revocation_are_read_as_stored() {
        let mut row = request(5, "EXAMPLE\\analyst", 20);
        row.submitted = Some(134_000_000_001_234_567);
        // A revocation reason without a revocation is left out.
        row.revoked_reason = Some(1);
        // A value beyond the last FILETIME Juntei writes is reported, not invented.
        row.resolved = Some(u64::MAX);
        let fields = Record::new(
            Some(row.clone()),
            None,
            Vec::new(),
            Vec::new(),
            &Facts::default(),
        )
        .fields(&source());
        assert_eq!(
            field(&fields, "SubmittedTime"),
            &json!(crate::lnk::filetime(134_000_000_001_234_567))
        );
        assert_eq!(field(&fields, "ResolvedTime"), &Json::Null);
        assert!(
            field(&fields, "Problems")
                .as_str()
                .unwrap()
                .contains("ResolvedWhen holds 0xffffffffffffffff, which is not a time")
        );
        assert_eq!(field(&fields, "RevocationReason"), &Json::Null);
        row.disposition = Some(21);
        row.revoked_reason = Some(-1);
        let fields = Record::new(Some(row), None, Vec::new(), Vec::new(), &Facts::default())
            .fields(&source());
        assert_eq!(
            field(&fields, "RevocationReason"),
            &json!("Release from hold")
        );
        assert_eq!(
            field(&fields, "RevocationReasonValue"),
            &json!(0xffff_ffff_u32)
        );
    }

    #[test]
    fn request_attribute_text_is_read_without_attribute_rows() {
        let mut row = request(2, "EXAMPLE\\HOST01$", 20);
        row.attributes = Some("\nccm:host01.example.test\nrmd:host01.example.test\n".into());
        let record = Record::new(Some(row), None, Vec::new(), Vec::new(), &Facts::default());
        let fields = record.fields(&source());
        assert_eq!(
            field(&fields, "RequestAttributes"),
            &json!(["ccm=host01.example.test", "rmd=host01.example.test"])
        );
        // RequestMachine comes from the attribute rows only.
        assert_eq!(field(&fields, "RequestMachine"), &Json::Null);
    }

    #[test]
    fn database_paths_are_recognized_by_folder() {
        for path in [
            "C/Windows/System32/CertLog/EXAMPLE-CA.edb",
            "C/Windows/System32/certlog/Example CA.EDB",
        ] {
            assert!(is_database_path(Path::new(path)), "{path}");
            assert!(is_staged_path(Path::new(path)), "{path}");
        }
        for path in [
            "C/Windows/System32/CertLog/edb.log",
            "C/Windows/System32/CertLog/edb00001.log",
            "C/Windows/System32/CertLog/edb.chk",
            "C/Windows/System32/CertLog/edbres00001.jrs",
        ] {
            assert!(!is_database_path(Path::new(path)), "{path}");
            assert!(is_staged_path(Path::new(path)), "{path}");
        }
        for path in [
            "C/Windows/System32/CertLog/tmp.edb",
            "C/Windows/System32/CertLog/certsrv.log",
            "C/Windows/System32/CertLog/.edb",
            "C/ProgramData/Microsoft/Search/Data/Applications/Windows/Windows.edb",
            "C/Windows/SoftwareDistribution/DataStore/Logs/edb.log",
        ] {
            assert!(!is_staged_path(Path::new(path)), "{path}");
        }
    }
}
