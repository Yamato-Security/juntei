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

//! `parse-dpapi`: DPAPI master keys, CREDHIST, Credential Manager files, vaults, Wi-Fi profiles
//! and Chromium's browser keys. Each file's metadata is reported without any key; the passwords,
//! NT hashes, domain backup keys, master keys and `DPAPI_SYSTEM` values given (or read from the
//! SYSTEM and SECURITY hives found) open what they can. Secrets are written only with
//! `--reveal`; otherwise just their length.

mod browser;
mod crypto;
mod formats;
mod keys;
mod lsa;
mod wifi;

use crate::cli::{DpapiOptions, DpapiOutputType};
use crate::color::JunteiColor;
use crate::powershell_history::parts;
use crate::progress;
use crate::util::{self, error_msg, fmt_num, hex_lower, p, p_label};
use indicatif::ProgressBar;
use keys::{CredHistRecord, KeySource, MasterKeyRecord, Material, Reason, Ring};
use serde_json::{Map, Value as Json, json};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const MAX_PRINTED_ERRORS: usize = 20;
/// The largest master key, credential, vault or Wi-Fi file read (real ones are a few KiB).
const MAX_FILE: u64 = 16 * 1024 * 1024;
/// The largest `Local State` read.
const MAX_LOCAL_STATE: u64 = 64 * 1024 * 1024;

/// The kinds of file read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    MasterKey,
    Preferred,
    CredHist,
    Credential,
    VaultPolicy,
    VaultCredential,
    Wifi,
    LocalState,
}

fn lower_parts(path: &Path) -> Vec<String> {
    parts(path).iter().map(|p| p.to_ascii_lowercase()).collect()
}

/// The kind of file at `path`, from where Windows keeps it.
fn classify(path: &Path) -> Option<Kind> {
    let parts = lower_parts(path);
    let n = parts.len();
    let name = parts.last()?.as_str();
    let at = |back: usize| n.checked_sub(back + 1).map_or("", |i| parts[i].as_str());
    let (parent, grand, great) = (at(1), at(2), at(3));
    let sid = crate::registry::valid_sid;
    if (sid(parent) && grand == "protect") || (parent == "user" && sid(grand) && great == "protect")
    {
        if formats::is_guid(name) {
            return Some(Kind::MasterKey);
        }
        if name == "preferred" {
            return Some(Kind::Preferred);
        }
    }
    if name == "credhist" && parent == "protect" {
        return Some(Kind::CredHist);
    }
    if parent == "credentials"
        && grand == "microsoft"
        && name.len() == 32
        && name.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Some(Kind::Credential);
    }
    if grand == "vault" && formats::is_guid(parent) {
        if name == "policy.vpol" {
            return Some(Kind::VaultPolicy);
        }
        if name.ends_with(".vcrd") {
            return Some(Kind::VaultCredential);
        }
    }
    if name.ends_with(".xml")
        && parts
            .windows(3)
            .any(|w| w == ["wlansvc", "profiles", "interfaces"])
    {
        return Some(Kind::Wifi);
    }
    if name == "local state" {
        return Some(Kind::LocalState);
    }
    None
}

/// Whether `parse-dpapi -d` reads the file at `path` (for auto-parse's inventory).
pub(crate) fn is_dpapi_path(path: &Path) -> bool {
    classify(path).is_some()
}

/// Whether auto-parse stages the file at `path` from a disk image for `parse-dpapi`: the files
/// it reads, and the vault schemas that name vault credentials. The SYSTEM and SECURITY hives
/// are staged by their content.
pub(crate) fn is_staged_path(path: &Path) -> bool {
    is_dpapi_path(path) || {
        let parts = lower_parts(path);
        let n = parts.len();
        n >= 3
            && parts[n - 1].ends_with(".vsch")
            && formats::is_guid(&parts[n - 2])
            && parts[n - 3] == "vault"
    }
}

/// The kind of a file given with `-f`: by where it is, else by its name and content.
fn classify_file(path: &Path, data: &[u8]) -> Option<Kind> {
    if let Some(kind) = classify(path) {
        return Some(kind);
    }
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    match name.as_str() {
        "preferred" => return Some(Kind::Preferred),
        "credhist" => return Some(Kind::CredHist),
        _ if name.ends_with(".vpol") => return Some(Kind::VaultPolicy),
        _ if name.ends_with(".vcrd") => return Some(Kind::VaultCredential),
        _ => {}
    }
    if let Some(text) = wifi::text_of(data)
        && wifi::is_profile_text(&text)
    {
        return Some(Kind::Wifi);
    }
    if data.trim_ascii_start().starts_with(b"{") && data.windows(8).any(|w| w == b"os_crypt") {
        return Some(Kind::LocalState);
    }
    if formats::parse_master_key_file(data).is_ok() {
        return Some(Kind::MasterKey);
    }
    if formats::credential_file_blob(data).is_ok_and(|b| formats::parse_blob(b).is_ok()) {
        return Some(Kind::Credential);
    }
    None
}

// --- owners -------------------------------------------------------------------------------------

/// Whose a file is, and from what.
#[derive(Clone, Debug, Default)]
struct Owner {
    user: Option<String>,
    sid: Option<String>,
    user_basis: Option<&'static str>,
    sid_basis: Option<&'static str>,
    /// The profile folder holding the file (see [`profile_of`]).
    profile: Option<String>,
}

impl Owner {
    fn basis(&self) -> String {
        match (self.user_basis, self.sid_basis) {
            (Some(u), Some(s)) if u == s => u.to_owned(),
            (Some(u), Some(s)) => format!("{u}, {s}"),
            (Some(b), None) | (None, Some(b)) => b.to_owned(),
            (None, None) => String::new(),
        }
    }

    fn set_sid(&mut self, sid: Option<String>, basis: &'static str) {
        if let Some(sid) = sid
            && self.sid.is_none()
        {
            self.sid = Some(sid);
            self.sid_basis = Some(basis);
        }
    }

    fn set_user(&mut self, user: Option<String>, basis: &'static str) {
        if let Some(user) = user
            && self.user.is_none()
        {
            self.user = Some(user);
            self.user_basis = Some(basis);
        }
    }

    /// Take the owner of the master key a blob needs: its SID wins over one found from the
    /// profile folder, and its name too when the SIDs differ.
    fn set_master_key_owner(&mut self, sid: Option<&str>, user: Option<&str>) {
        if let Some(sid) = sid
            && let Some(old) = &self.sid
            && !old.eq_ignore_ascii_case(sid)
        {
            self.sid = Some(sid.to_owned());
            self.sid_basis = Some(MASTER_KEY);
            if let Some(user) = user {
                self.user = Some(user.to_owned());
                self.user_basis = Some(MASTER_KEY);
            }
            return;
        }
        self.set_sid(sid.map(str::to_owned), MASTER_KEY);
        self.set_user(user.map(str::to_owned), MASTER_KEY);
    }
}

/// The profile folder holding `path` (the path up to `Users\<name>`), lowercase: it pairs a
/// profile's files with its `Protect\<SID>` folder. The whole path is kept, so that two
/// computers' profiles with the same name stay apart.
fn profile_of(path: &Path) -> Option<String> {
    let lower = lower_parts(path);
    let i = lower.iter().rposition(|p| p == "users")?;
    (i + 2 < lower.len()).then(|| lower[..i + 2].join("/"))
}

/// Whether the master key at `path` is one `DPAPI_SYSTEM` protects: one given with `-f` (no
/// `root`) whose SID is unknown or a service's, or one in SYSTEM's `Protect` folder
/// (`Windows\System32\Microsoft\Protect\S-1-5-18` and its `User` folder) or a LOCAL SERVICE or
/// NETWORK SERVICE profile's, outside any profile folder of the collection under `root`. Users
/// can't write there, but can make such folders in their own profiles.
fn is_system_key(path: &Path, root: Option<&Path>, sid: Option<&str>) -> bool {
    let Some(root) = root else {
        return sid.is_none_or(keys::is_service_sid);
    };
    let relative = lower_parts(path.strip_prefix(root).unwrap_or(path));
    if relative.iter().any(|p| p == "users") {
        return false;
    }
    let lower = lower_parts(path);
    let n = lower.len();
    let ends_with = |folders: &[&str]| {
        n > folders.len() && lower[n - 1 - folders.len()..n - 1].iter().eq(folders)
    };
    let system = ["windows", "system32", "microsoft", "protect", "s-1-5-18"];
    let service = |name, sid| {
        let folders = [
            "windows",
            "serviceprofiles",
            name,
            "appdata",
            "roaming",
            "microsoft",
            "protect",
            sid,
        ];
        ends_with(&folders)
    };
    ends_with(&system)
        || ends_with(&[&system[..], &["user"]].concat())
        || service("localservice", "s-1-5-19")
        || service("networkservice", "s-1-5-20")
}

const SYSTEM_PROFILE: &str = "System profile";
const PROFILE_FOLDER: &str = "Profile folder";
const PROTECT_FOLDER: &str = "Protect folder";
const MASTER_KEY: &str = "Master key";
const CREDHIST_ENTRY: &str = "CREDHIST entry";

/// The account whose profile (or system folder) holds `path`.
fn owner_of(path: &Path) -> Owner {
    let orig = parts(path);
    let lower = lower_parts(path);
    let has = |seq: &[&str]| lower.windows(seq.len()).any(|w| w == seq);
    let mut owner = Owner::default();
    let well_known = [
        (
            &["windows", "system32", "config", "systemprofile"][..],
            "SYSTEM",
            "S-1-5-18",
        ),
        (
            &["windows", "serviceprofiles", "localservice"][..],
            "LOCAL SERVICE",
            "S-1-5-19",
        ),
        (
            &["windows", "serviceprofiles", "networkservice"][..],
            "NETWORK SERVICE",
            "S-1-5-20",
        ),
        (
            &["windows", "system32", "microsoft", "protect"][..],
            "SYSTEM",
            "S-1-5-18",
        ),
    ];
    for (seq, user, sid) in well_known {
        if has(seq) {
            owner.set_user(Some(user.to_owned()), SYSTEM_PROFILE);
            owner.set_sid(Some(sid.to_owned()), SYSTEM_PROFILE);
            return owner;
        }
    }
    if let Some(i) = lower.iter().rposition(|p| p == "users")
        && i + 2 < lower.len()
    {
        owner.set_user(Some(orig[i + 1].clone()), PROFILE_FOLDER);
        owner.profile = profile_of(path);
    }
    if let Some(i) = lower.iter().rposition(|p| p == "protect")
        && let Some(sid) = orig.get(i + 1).filter(|s| crate::registry::valid_sid(s))
        && i + 2 < lower.len()
    {
        owner.set_sid(Some(sid.to_ascii_uppercase()), PROTECT_FOLDER);
    }
    owner
}

// --- rows ---------------------------------------------------------------------------------------

const CSV_HEADER: [&str; 40] = [
    "RecordType",
    "Decrypted",
    "KeySource",
    "Reason",
    "MasterKeyGUID",
    "User",
    "UserSID",
    "UserSource",
    "LastWritten",
    "PreferredExpiryTime",
    "Preferred",
    "Version",
    "Flags",
    "HashAlgorithm",
    "CipherAlgorithm",
    "Rounds",
    "Sections",
    "CredHistGUID",
    "DomainKeyGUID",
    "Description",
    "Name",
    "Target",
    "TargetAlias",
    "Identity",
    "CredentialType",
    "Persist",
    "Comment",
    "CredentialAttributes",
    "Schema",
    "SSID",
    "Authentication",
    "Encryption",
    "KeyType",
    "Browser",
    "ProfilePath",
    "Secret",
    "SecretLength",
    "SecretFormat",
    "SourceFile",
    "Problems",
];

/// A decrypted secret: shown only with `--reveal`.
struct Secret {
    bytes: Vec<u8>,
    kind: SecretKind,
}

/// How a secret's bytes are shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SecretKind {
    /// Keys and hashes: always hexadecimal.
    Binary,
    /// UTF-16LE by definition (domain passwords, vault passwords), else hexadecimal.
    Utf16,
    /// UTF-8 by definition (Wi-Fi keys), else hexadecimal.
    Utf8,
    /// Either (generic credentials): UTF-8 when that is text, else UTF-16LE, else hexadecimal.
    Either,
}

/// The note added to `Problems`, with `--reveal`, when a secret shown as UTF-8 is text in
/// UTF-16LE as well.
const ALSO_UTF16: &str = "the secret also reads as UTF-16LE text; it is shown as UTF-8";

/// One record.
#[derive(Default)]
struct Row {
    record_type: &'static str,
    decrypted: bool,
    key_source: String,
    reason: String,
    master_key_guid: String,
    owner: Owner,
    last_written: String,
    preferred_expiry: String,
    preferred: String,
    version: Option<u32>,
    flags: String,
    hash_alg: String,
    cipher_alg: String,
    rounds: Option<u32>,
    sections: String,
    credhist_guid: String,
    domain_key_guid: String,
    description: String,
    name: String,
    target: String,
    target_alias: String,
    identity: String,
    credential_type: String,
    persist: String,
    comment: String,
    attributes: Vec<String>,
    schema: String,
    ssid: String,
    authentication: String,
    encryption: String,
    key_type: String,
    browser: String,
    profile_path: String,
    secret: Option<Secret>,
    source_file: String,
    problems: Vec<String>,
}

impl Row {
    fn new(record_type: &'static str, source_file: &str, owner: Owner) -> Self {
        Row {
            record_type,
            source_file: source_file.to_owned(),
            owner,
            ..Row::default()
        }
    }

    fn opened(&mut self, source: &str) {
        self.decrypted = true;
        self.key_source = source.to_owned();
        self.reason.clear();
    }

    fn failed(&mut self, reason: Reason) {
        self.decrypted = false;
        self.reason = reason.label().to_owned();
    }

    /// Take a blob's result: its master key, description and owner, and the reason it failed.
    fn blob(&mut self, result: &keys::BlobResult) {
        self.master_key_guid.clone_from(&result.guid);
        self.description.clone_from(&result.description);
        self.owner
            .set_master_key_owner(result.sid.as_deref(), result.user.as_deref());
        self.problems.extend(result.problems.iter().cloned());
        match &result.outcome {
            Ok((_, source)) => self.opened(source.label()),
            Err(reason) => self.failed(*reason),
        }
    }

    /// The secret's text and format when revealed (see [`shown_secret`]), and a note when the
    /// other reading is text too.
    fn shown_secret(&self) -> (String, &'static str, Option<&'static str>) {
        match &self.secret {
            Some(secret) if !secret.bytes.is_empty() => shown_secret(&secret.bytes, secret.kind),
            _ => (String::new(), "", None),
        }
    }

    fn values(&self, reveal: bool) -> Vec<(&'static str, Json)> {
        let text = |s: &str| {
            if s.is_empty() { Json::Null } else { json!(s) }
        };
        let (secret, format, note) = if reveal {
            self.shown_secret()
        } else {
            (String::new(), "", None)
        };
        let mut problems = self.problems.clone();
        problems.extend(note.map(str::to_owned));
        vec![
            ("RecordType", json!(self.record_type)),
            (
                "Decrypted",
                json!(if self.decrypted { "Yes" } else { "No" }),
            ),
            ("KeySource", text(&self.key_source)),
            ("Reason", text(&self.reason)),
            ("MasterKeyGUID", text(&self.master_key_guid)),
            ("User", text(self.owner.user.as_deref().unwrap_or_default())),
            (
                "UserSID",
                text(self.owner.sid.as_deref().unwrap_or_default()),
            ),
            ("UserSource", text(&self.owner.basis())),
            ("LastWritten", text(&self.last_written)),
            ("PreferredExpiryTime", text(&self.preferred_expiry)),
            ("Preferred", text(&self.preferred)),
            ("Version", json!(self.version)),
            ("Flags", text(&self.flags)),
            ("HashAlgorithm", text(&self.hash_alg)),
            ("CipherAlgorithm", text(&self.cipher_alg)),
            ("Rounds", json!(self.rounds)),
            ("Sections", text(&self.sections)),
            ("CredHistGUID", text(&self.credhist_guid)),
            ("DomainKeyGUID", text(&self.domain_key_guid)),
            ("Description", text(&self.description)),
            ("Name", text(&self.name)),
            ("Target", text(&self.target)),
            ("TargetAlias", text(&self.target_alias)),
            ("Identity", text(&self.identity)),
            ("CredentialType", text(&self.credential_type)),
            ("Persist", text(&self.persist)),
            ("Comment", text(&self.comment)),
            ("CredentialAttributes", json!(self.attributes)),
            ("Schema", text(&self.schema)),
            ("SSID", text(&self.ssid)),
            ("Authentication", text(&self.authentication)),
            ("Encryption", text(&self.encryption)),
            ("KeyType", text(&self.key_type)),
            ("Browser", text(&self.browser)),
            ("ProfilePath", text(&self.profile_path)),
            ("Secret", text(&secret)),
            (
                "SecretLength",
                json!(self.secret.as_ref().map(|s| s.bytes.len())),
            ),
            ("SecretFormat", text(format)),
            ("SourceFile", json!(self.source_file)),
            ("Problems", json!(problems)),
        ]
    }
}

/// How a Credential Manager secret is shown: domain passwords (`CRED_TYPE_DOMAIN_PASSWORD` and
/// `CRED_TYPE_DOMAIN_VISIBLE_PASSWORD`) are UTF-16LE by definition; other types hold what the
/// program that saved them wrote, UTF-16LE (`cmdkey`, the credential dialog) or UTF-8.
fn credential_secret_kind(kind: u32) -> SecretKind {
    match kind {
        2 | 4 => SecretKind::Utf16,
        _ => SecretKind::Either,
    }
}

/// Whether `s` is shown as text: not empty, and without control or replacement characters.
fn printable(s: &str) -> bool {
    !s.is_empty()
        && !s
            .chars()
            .any(|c| c.is_control() || matches!(c, '\u{fffd}' | '\u{fffe}' | '\u{ffff}'))
}

/// `bytes` as UTF-8 text, without the NULs that end it.
fn utf8_text(bytes: &[u8]) -> Option<String> {
    let trimmed = &bytes[..bytes.iter().rposition(|&b| b != 0).map_or(0, |i| i + 1)];
    std::str::from_utf8(trimmed)
        .ok()
        .filter(|s| printable(s))
        .map(str::to_owned)
}

/// `bytes` as UTF-16LE text, without the NULs that end it.
fn utf16_text(bytes: &[u8]) -> Option<String> {
    if !bytes.len().is_multiple_of(2) {
        return None;
    }
    let mut units: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| u16::from_le_bytes(*c))
        .collect();
    while units.last() == Some(&0) {
        units.pop();
    }
    String::from_utf16(&units).ok().filter(|s| printable(s))
}

/// A secret as shown with `--reveal`: its text or hexadecimal digits, its format, and a note
/// when a secret of either encoding reads as text both ways. An ASCII string of even length is
/// valid UTF-16LE, and a UTF-16LE string without any ASCII character can be valid UTF-8
/// (あいうえお is `B0D0F0H0J0`): the bytes can't tell which was written. UTF-8 is shown, as the
/// first case (tokens that programs such as Git credential helpers store) is the common one, and
/// the note says the other reading is possible.
fn shown_secret(bytes: &[u8], kind: SecretKind) -> (String, &'static str, Option<&'static str>) {
    let hex = || (hex_lower(bytes), "Hex", None);
    match kind {
        SecretKind::Binary => hex(),
        SecretKind::Utf16 => utf16_text(bytes).map_or_else(hex, |t| (t, "UTF-16LE", None)),
        SecretKind::Utf8 => utf8_text(bytes).map_or_else(hex, |t| (t, "UTF-8", None)),
        SecretKind::Either => match (utf8_text(bytes), utf16_text(bytes)) {
            (Some(t), Some(_)) => (t, "UTF-8", Some(ALSO_UTF16)),
            (Some(t), None) => (t, "UTF-8", None),
            (None, Some(t)) => (t, "UTF-16LE", None),
            (None, None) => hex(),
        },
    }
}

fn csv_cell(value: &Json) -> String {
    match value {
        Json::Null => String::new(),
        Json::String(s) => s.clone(),
        Json::Array(items) => items
            .iter()
            .map(|v| v.as_str().map_or_else(|| v.to_string(), str::to_owned))
            .collect::<Vec<_>>()
            .join(if matches!(items.first(), Some(Json::String(_))) {
                "; "
            } else {
                ", "
            }),
        other => other.to_string(),
    }
}

/// Where the records go.
enum Records {
    Csv(Box<csv::Writer<Box<dyn Write>>>),
    /// Pretty JSON objects when `true`, else one object per line.
    Json(Box<dyn Write>, bool),
}

impl Records {
    fn new(out: Box<dyn Write>, output_type: DpapiOutputType) -> io::Result<Self> {
        Ok(match output_type {
            DpapiOutputType::Csv => {
                let mut csv = csv::Writer::from_writer(out);
                csv.write_record(crate::output_schema::labels(CSV_HEADER)?)?;
                Records::Csv(Box::new(csv))
            }
            DpapiOutputType::Json => Records::Json(out, true),
            DpapiOutputType::Jsonl => Records::Json(out, false),
        })
    }

    fn write(&mut self, row: &Row, reveal: bool) -> io::Result<()> {
        let values = row.values(reveal);
        match self {
            Records::Csv(csv) => {
                let cells: Vec<String> = values
                    .iter()
                    .map(|(name, v)| match (*name, v) {
                        ("CredentialAttributes", Json::Array(items)) => items
                            .iter()
                            .filter_map(Json::as_str)
                            .collect::<Vec<_>>()
                            .join(", "),
                        _ => csv_cell(v),
                    })
                    .collect();
                csv.write_record(cells)?;
            }
            Records::Json(out, pretty) => {
                let map: Map<String, Json> =
                    values.into_iter().map(|(k, v)| (k.to_owned(), v)).collect();
                crate::output_schema::write_json(&mut *out, &Json::Object(map), *pretty)?;
                out.write_all(b"\n")?;
            }
        }
        Ok(())
    }

    fn finish(self) -> io::Result<()> {
        match self {
            Records::Csv(mut csv) => csv.flush(),
            Records::Json(mut out, _) => out.flush(),
        }
    }
}

// --- reading ------------------------------------------------------------------------------------

/// A file to report on.
struct Input {
    path: PathBuf,
    shown: String,
    kind: Kind,
}

/// A file's bytes, refusing files larger than `limit`.
fn read_limited(path: &Path, limit: u64) -> Result<Vec<u8>, String> {
    let len = path.metadata().map_err(|e| e.to_string())?.len();
    if len > limit {
        return Err(format!(
            "{} is larger than the {} read",
            util::size_display(len),
            util::size_display(limit)
        ));
    }
    std::fs::read(path).map_err(|e| e.to_string())
}

fn limit_of(kind: Kind) -> u64 {
    if kind == Kind::LocalState {
        MAX_LOCAL_STATE
    } else {
        MAX_FILE
    }
}

/// The master keys, `Preferred` files and CREDHIST files under `dir` (any GUID-named file when
/// `loose`, as `--master-keys` folders may hold copies outside a `Protect\<SID>` folder).
fn key_files(dir: &Path, loose: bool) -> Vec<(PathBuf, Kind)> {
    util::find_files(dir, |_| true)
        .into_iter()
        .filter_map(|path| {
            let kind = classify(&path).or_else(|| {
                let name = path.file_name()?.to_string_lossy().to_ascii_lowercase();
                (loose && formats::is_guid(&name)).then_some(Kind::MasterKey)
            })?;
            matches!(kind, Kind::MasterKey | Kind::Preferred | Kind::CredHist)
                .then_some((path, kind))
        })
        .collect()
}

/// The SYSTEM and SECURITY hive pairs under `dir`: a pair is in one folder, or the only hive of
/// each type when there is one.
fn hive_pairs(files: &[PathBuf]) -> Vec<(PathBuf, PathBuf)> {
    let of_type = |kind: &str| -> Vec<PathBuf> {
        files
            .iter()
            .filter(|p| {
                p.file_name()
                    .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(kind))
                    && crate::registry::is_hive_file(p)
                    && crate::registry::hive_type_of_file(p).as_deref() == Some(kind)
            })
            .cloned()
            .collect()
    };
    let systems = of_type("SYSTEM");
    let securities = of_type("SECURITY");
    let mut pairs: Vec<(PathBuf, PathBuf)> = systems
        .iter()
        .filter_map(|s| {
            let sec = securities.iter().find(|x| x.parent() == s.parent())?;
            Some((s.clone(), sec.clone()))
        })
        .collect();
    if pairs.is_empty() && systems.len() == 1 && securities.len() == 1 {
        pairs.push((systems[0].clone(), securities[0].clone()));
    }
    pairs
}

/// The file `name` in `dir`, in any case.
fn file_in(dir: &Path, name: &str) -> Option<PathBuf> {
    dir.read_dir().ok()?.flatten().find_map(|e| {
        (e.file_name().to_string_lossy().eq_ignore_ascii_case(name)
            && e.file_type().is_ok_and(|t| t.is_file()))
        .then(|| e.path())
    })
}

/// A vault's keys, or why they are not available.
enum VaultKeys {
    Open {
        key2: Vec<u8>,
        key1: Vec<u8>,
        result: keys::BlobResult,
    },
    Closed {
        reason: Reason,
        result: Option<keys::BlobResult>,
        problems: Vec<String>,
    },
}

struct Reader<'a> {
    ring: &'a Ring,
    vaults: RefCell<HashMap<PathBuf, std::rc::Rc<VaultKeys>>>,
    /// `Preferred` files by folder.
    preferred: HashMap<PathBuf, Result<(String, u64), String>>,
    /// The SID of each profile folder's master keys, `None` when it has keys for more than one
    /// SID, and the profile folder name of each SID, `None` when there is more than one.
    sid_of_profile: HashMap<String, Option<String>>,
    user_of_sid: HashMap<String, Option<String>>,
    /// The master key and CREDHIST records by path, and the master keys by folder and GUID.
    master_key_at: HashMap<PathBuf, usize>,
    credhist_at: HashMap<PathBuf, usize>,
    in_folder: HashSet<(PathBuf, String)>,
}

impl<'a> Reader<'a> {
    fn new(ring: &'a Ring, preferred: HashMap<PathBuf, Result<(String, u64), String>>) -> Self {
        let mut sid_of_profile: HashMap<String, Option<String>> = HashMap::new();
        let mut user_of_sid: HashMap<String, Option<String>> = HashMap::new();
        let mut master_key_at = HashMap::new();
        let mut in_folder = HashSet::new();
        for (i, rec) in ring.master_keys.iter().enumerate() {
            master_key_at.entry(rec.path.clone()).or_insert(i);
            if let Some(folder) = rec.path.parent() {
                in_folder.insert((folder.to_path_buf(), rec.guid.clone()));
            }
            let Some(sid) = rec.sid.as_ref().filter(|s| !keys::is_service_sid(s)) else {
                continue;
            };
            if let Some(profile) = profile_of(&rec.path) {
                sid_of_profile
                    .entry(profile)
                    .and_modify(|s| {
                        if s.as_ref() != Some(sid) {
                            *s = None;
                        }
                    })
                    .or_insert_with(|| Some(sid.clone()));
            }
            if let Some(user) = &rec.user {
                user_of_sid
                    .entry(sid.clone())
                    .and_modify(|u| {
                        if !u.as_ref().is_some_and(|u| u.eq_ignore_ascii_case(user)) {
                            *u = None;
                        }
                    })
                    .or_insert_with(|| Some(user.clone()));
            }
        }
        let mut credhist_at = HashMap::new();
        for (i, rec) in ring.credhists.iter().enumerate() {
            credhist_at.entry(rec.path.clone()).or_insert(i);
        }
        Reader {
            ring,
            vaults: RefCell::new(HashMap::new()),
            preferred,
            sid_of_profile,
            user_of_sid,
            master_key_at,
            credhist_at,
            in_folder,
        }
    }

    /// Fill in an owner's SID from its profile folder's master keys, and its name from its SID.
    fn complete(&self, owner: &mut Owner) {
        if owner.sid.is_none()
            && let Some(profile) = &owner.profile
        {
            owner.set_sid(
                self.sid_of_profile.get(profile).cloned().flatten(),
                PROTECT_FOLDER,
            );
        }
        if owner.user.is_none()
            && let Some(sid) = &owner.sid
        {
            owner.set_user(self.user_of_sid.get(sid).cloned().flatten(), PROFILE_FOLDER);
        }
    }

    fn vault_keys(&self, folder: &Path) -> std::rc::Rc<VaultKeys> {
        if let Some(keys) = self.vaults.borrow().get(folder) {
            return keys.clone();
        }
        let keys = std::rc::Rc::new(self.read_vault_keys(folder));
        self.vaults
            .borrow_mut()
            .insert(folder.to_path_buf(), keys.clone());
        keys
    }

    fn read_vault_keys(&self, folder: &Path) -> VaultKeys {
        let closed = |reason, problems: Vec<String>| VaultKeys::Closed {
            reason,
            result: None,
            problems,
        };
        let Some(path) = file_in(folder, "Policy.vpol") else {
            return closed(
                Reason::PolicyMissing,
                vec!["Policy.vpol is not in the vault's folder".into()],
            );
        };
        let data = match read_limited(&path, MAX_FILE) {
            Ok(d) => d,
            Err(e) => return closed(Reason::PolicyMissing, vec![format!("Policy.vpol: {e}")]),
        };
        let policy = match formats::parse_vault_policy(&data) {
            Ok(p) => p,
            Err(e) => return closed(Reason::Damaged, vec![format!("Policy.vpol: {e}")]),
        };
        let result = self.ring.open_blob(policy.blob);
        match &result.outcome {
            Ok((clear, _)) => match formats::parse_vault_keys(clear) {
                Some((key1, key2)) => VaultKeys::Open { key1, key2, result },
                None => VaultKeys::Closed {
                    reason: Reason::NotSupported,
                    result: Some(result),
                    problems: vec!["the vault keys are in a form Juntei does not read".into()],
                },
            },
            Err(reason) => VaultKeys::Closed {
                reason: *reason,
                result: Some(result),
                problems: Vec::new(),
            },
        }
    }

    /// The rows of one file.
    fn rows(&self, input: &Input) -> Result<Vec<Row>, String> {
        let mut owner = owner_of(&input.path);
        self.complete(&mut owner);
        match input.kind {
            Kind::MasterKey => Ok(self.master_key_rows(input, owner)),
            Kind::Preferred => Ok(self.preferred_rows(input, owner)),
            Kind::CredHist => Ok(self.credhist_rows(input, owner)),
            _ => {
                let data = read_limited(&input.path, limit_of(input.kind))?;
                Ok(match input.kind {
                    Kind::Credential => vec![self.credential_row(input, owner, &data)],
                    Kind::VaultPolicy => vec![self.vault_policy_row(input, owner, &data)],
                    Kind::VaultCredential => vec![self.vault_credential_row(input, owner, &data)],
                    Kind::Wifi => vec![self.wifi_row(input, owner, &data)],
                    _ => self.local_state_rows(input, owner, &data),
                })
            }
        }
    }

    fn master_key_rows(&self, input: &Input, owner: Owner) -> Vec<Row> {
        self.master_key_at
            .get(&input.path)
            .map(|&i| self.master_key_row(&self.ring.master_keys[i], &input.shown, owner))
            .into_iter()
            .collect()
    }

    fn master_key_row(&self, rec: &MasterKeyRecord, shown: &str, owner: Owner) -> Row {
        let mut row = Row::new("MasterKey", shown, owner);
        row.master_key_guid.clone_from(&rec.guid);
        match &rec.file {
            Ok(file) => {
                row.version = Some(file.version);
                row.flags = format!("0x{:08x}", file.flags);
                if let Some(mk) = &file.master_key {
                    row.hash_alg = crypto::alg_name(mk.hash_alg);
                    row.cipher_alg = crypto::alg_name(mk.cipher_alg);
                    row.rounds = Some(mk.rounds);
                }
                row.sections = file.sections().join(", ");
                row.credhist_guid = file.credhist_guid.clone().unwrap_or_default();
                row.domain_key_guid = file
                    .domain_key
                    .as_ref()
                    .map(|d| d.guid.clone())
                    .unwrap_or_default();
                if !file.guid.eq_ignore_ascii_case(&rec.guid) {
                    row.problems.push(format!(
                        "the file name and the GUID inside ({}) differ",
                        file.guid
                    ));
                }
                row.problems.extend(file.problems.iter().cloned());
            }
            Err(e) => row.problems.push(e.clone()),
        }
        if let Some(folder) = rec.path.parent()
            && let Some(preferred) = self.preferred.get(folder)
        {
            match preferred {
                Ok((guid, expiry)) => {
                    let is = guid.eq_ignore_ascii_case(&rec.guid);
                    row.preferred = if is { "Yes" } else { "No" }.into();
                    if is {
                        row.preferred_expiry = crate::lnk::filetime(*expiry);
                    }
                }
                Err(_) => row.preferred.clear(),
            }
        }
        let given = self.ring.keys_for(&rec.guid);
        if let (Some(key), Some(source)) = (&rec.key, rec.source) {
            row.opened(source.label());
            row.secret = Some(Secret {
                bytes: key.clone(),
                kind: SecretKind::Binary,
            });
        } else if given.iter().any(|k| k.source == KeySource::GivenKey) {
            // A key given with --master-key: the items it opens confirm it. It came from the
            // command line, so it is not written back, even with --reveal.
            row.opened(KeySource::GivenKey.label());
        } else {
            row.failed(rec.reason());
            if rec.too_many_rounds {
                row.problems.push(too_many_rounds());
            } else if rec.over_budget {
                row.problems.push(over_budget());
            }
            if rec.sid.is_none() && rec.reason() == Reason::NoKey {
                row.problems.push(
                    "the owner's SID is unknown (the file is not in a Protect\\<SID> folder): give the password as SID=PASSWORD"
                        .into(),
                );
            }
        }
        row
    }

    /// A `Preferred` file gets its own row only when its master key is not in the folder (or
    /// it can't be read): otherwise its master key's row says it is preferred.
    fn preferred_rows(&self, input: &Input, owner: Owner) -> Vec<Row> {
        let folder = input.path.parent().unwrap_or(Path::new(""));
        let mut row = Row::new("MasterKey", &input.shown, owner);
        match self.preferred.get(folder) {
            Some(Ok((guid, expiry))) => {
                let present = self
                    .in_folder
                    .contains(&(folder.to_path_buf(), guid.to_ascii_lowercase()));
                if present {
                    return Vec::new();
                }
                row.master_key_guid.clone_from(guid);
                row.preferred = "Yes".into();
                row.preferred_expiry = crate::lnk::filetime(*expiry);
                row.failed(Reason::MasterKeyMissing);
                row.problems
                    .push("the Preferred file names a master key that is not in its folder".into());
            }
            Some(Err(e)) => {
                row.failed(Reason::Damaged);
                row.problems.push(format!("Preferred: {e}"));
            }
            None => return Vec::new(),
        }
        vec![row]
    }

    fn credhist_rows(&self, input: &Input, owner: Owner) -> Vec<Row> {
        let Some(&i) = self.credhist_at.get(&input.path) else {
            return Vec::new();
        };
        credhist_rows(&self.ring.credhists[i], &input.shown, owner)
    }

    fn credential_row(&self, input: &Input, owner: Owner, data: &[u8]) -> Row {
        let mut row = Row::new("Credential", &input.shown, owner);
        let blob = match formats::credential_file_blob(data) {
            Ok(b) => b,
            Err(e) => {
                row.failed(Reason::Damaged);
                row.problems.push(e);
                return row;
            }
        };
        let result = self.ring.open_blob(blob);
        row.blob(&result);
        self.complete(&mut row.owner);
        if let Ok((clear, _)) = &result.outcome {
            match formats::parse_credential(clear) {
                Ok(cred) => {
                    let kind = cred.kind;
                    row.credential_type = formats::credential_type(cred.kind);
                    row.flags = format!("0x{:08x}", cred.flags);
                    row.persist = formats::credential_persist(cred.persist);
                    row.last_written = crate::lnk::filetime(cred.last_written);
                    row.target = cred.target;
                    row.target_alias = cred.target_alias;
                    row.comment = cred.comment;
                    row.identity = cred.user_name;
                    row.attributes = cred.attributes;
                    row.problems.extend(cred.problems);
                    row.secret = Some(Secret {
                        bytes: cred.secret,
                        kind: credential_secret_kind(kind),
                    });
                }
                Err(e) => {
                    row.failed(Reason::Damaged);
                    row.problems.push(e);
                }
            }
        }
        row
    }

    fn vault_policy_row(&self, input: &Input, owner: Owner, data: &[u8]) -> Row {
        let mut row = Row::new("VaultPolicy", &input.shown, owner);
        match formats::parse_vault_policy(data) {
            Ok(policy) => row.name = policy.name,
            Err(e) => {
                row.failed(Reason::Damaged);
                row.problems.push(e);
                return row;
            }
        }
        let folder = input.path.parent().unwrap_or(Path::new(""));
        match &*self.vault_keys(folder) {
            VaultKeys::Open { key1, key2, result } => {
                row.blob(result);
                row.secret = Some(Secret {
                    bytes: [key1.as_slice(), key2.as_slice()].concat(),
                    kind: SecretKind::Binary,
                });
            }
            VaultKeys::Closed {
                reason,
                result,
                problems,
            } => {
                if let Some(result) = result {
                    row.blob(result);
                }
                row.failed(*reason);
                row.problems.extend(problems.iter().cloned());
            }
        }
        self.complete(&mut row.owner);
        row
    }

    fn vault_credential_row(&self, input: &Input, owner: Owner, data: &[u8]) -> Row {
        let mut row = Row::new("VaultCredential", &input.shown, owner);
        let vcrd = match formats::parse_vault_credential(data) {
            Ok(v) => v,
            Err(e) => {
                row.failed(Reason::Damaged);
                row.problems.push(e);
                return row;
            }
        };
        let folder = input.path.parent().unwrap_or(Path::new(""));
        row.schema = file_in(folder, &format!("{}.vsch", vcrd.schema))
            .and_then(|p| read_limited(&p, MAX_FILE).ok())
            .and_then(|d| formats::parse_vault_schema(&d))
            .or_else(|| formats::known_schema(&vcrd.schema).map(str::to_owned))
            .unwrap_or_else(|| vcrd.schema.clone());
        row.name = vcrd.friendly_name.clone();
        row.last_written = crate::lnk::filetime(vcrd.last_written);
        row.problems.extend(vcrd.problems.iter().cloned());
        let keys = self.vault_keys(folder);
        let (key2, result) = match &*keys {
            VaultKeys::Open { key2, result, .. } => (key2, result),
            VaultKeys::Closed {
                reason,
                result,
                problems,
            } => {
                if let Some(result) = result {
                    row.blob(result);
                }
                row.description.clear();
                row.failed(*reason);
                row.problems.extend(problems.iter().cloned());
                self.complete(&mut row.owner);
                return row;
            }
        };
        row.blob(result);
        row.description.clear();
        self.complete(&mut row.owner);
        // The attributes with an IV hold the credential (AES-256 with the vault's second key);
        // those without one hold lookup hashes, which are not reported.
        let mut secret_found = false;
        for attribute in vcrd.attributes.iter().filter(|a| a.iv.is_some()) {
            let iv = attribute.iv.unwrap_or_default();
            let clear = crypto::CipherAlg::Aes256
                .cbc_decrypt(key2, iv, attribute.data)
                .and_then(|c| crypto::unpad(c, 16));
            let Some(clear) = clear else {
                row.failed(Reason::Damaged);
                row.problems
                    .push(format!("attribute {} does not decrypt", attribute.id));
                return row;
            };
            secret_found = true;
            match formats::parse_vault_elements(&clear) {
                Some(elements) => {
                    for (id, value) in elements {
                        match id {
                            1 => row.target = formats::utf16_text(&value),
                            2 => row.identity = formats::utf16_text(&value),
                            3 => {
                                row.secret = Some(Secret {
                                    bytes: value,
                                    kind: SecretKind::Utf16,
                                });
                            }
                            _ => {}
                        }
                    }
                }
                None => {
                    row.secret = Some(Secret {
                        bytes: clear,
                        kind: SecretKind::Either,
                    });
                }
            }
        }
        if !secret_found {
            row.failed(Reason::NoSecret);
        }
        row
    }

    fn wifi_row(&self, input: &Input, owner: Owner, data: &[u8]) -> Row {
        let mut row = Row::new("WifiProfile", &input.shown, owner);
        let profile = match wifi::text_of(data)
            .ok_or_else(|| "not UTF-8 or UTF-16 text".to_owned())
            .and_then(|t| wifi::parse(&t))
        {
            Ok(p) => p,
            Err(e) => {
                row.failed(Reason::Damaged);
                row.problems.push(e);
                return row;
            }
        };
        row.name = profile.name;
        row.ssid = profile.ssid;
        row.authentication = profile.authentication;
        row.encryption = profile.encryption;
        row.key_type = profile.key_type;
        row.problems.extend(profile.problems);
        match (profile.protected, profile.key_material) {
            (_, None) if row.problems.is_empty() => row.failed(Reason::NoSecret),
            (_, None) => row.failed(Reason::Damaged),
            (Some(false), Some(key)) => {
                row.opened("Unprotected");
                row.secret = Some(Secret {
                    bytes: key.into_bytes(),
                    kind: SecretKind::Utf8,
                });
            }
            (_, Some(hex)) => match lsa::decode_hex(&hex) {
                Some(blob) => {
                    let result = self.ring.open_blob(&blob);
                    row.blob(&result);
                    if let Ok((clear, _)) = result.outcome {
                        row.secret = Some(Secret {
                            bytes: clear,
                            kind: SecretKind::Utf8,
                        });
                    }
                }
                None => {
                    row.failed(Reason::Damaged);
                    row.problems.push("keyMaterial is not hexadecimal".into());
                }
            },
        }
        self.complete(&mut row.owner);
        row
    }

    fn local_state_rows(&self, input: &Input, owner: Owner, data: &[u8]) -> Vec<Row> {
        let all = parts(&input.path);
        let base = || {
            let mut row = Row::new("BrowserKey", &input.shown, owner.clone());
            row.browser = browser::browser_of(&all);
            row.profile_path = input
                .shown
                .rsplit_once('/')
                .map(|(dir, _)| dir.to_owned())
                .unwrap_or_default();
            row
        };
        let state = match browser::parse(data) {
            Ok(s) => s,
            Err(e) => {
                let mut row = base();
                row.failed(Reason::Damaged);
                row.problems.push(e);
                return vec![row];
            }
        };
        let mut rows = Vec::new();
        if let Some(blob) = &state.encrypted_key {
            let mut row = base();
            row.key_type = "encrypted_key".into();
            match blob {
                Ok(blob) => {
                    let result = self.ring.open_blob(blob);
                    row.blob(&result);
                    if let Ok((clear, _)) = result.outcome {
                        row.secret = Some(Secret {
                            bytes: clear,
                            kind: SecretKind::Binary,
                        });
                    }
                }
                Err(e) => {
                    row.failed(Reason::Damaged);
                    row.problems.push(format!("os_crypt.encrypted_key {e}"));
                }
            }
            self.complete(&mut row.owner);
            rows.push(row);
        }
        if let Some(blob) = &state.app_bound_key {
            let mut row = base();
            row.key_type = "app_bound_encrypted_key".into();
            match blob {
                Ok(blob) => self.app_bound(&mut row, blob),
                Err(e) => {
                    row.failed(Reason::Damaged);
                    row.problems
                        .push(format!("os_crypt.app_bound_encrypted_key {e}"));
                }
            }
            self.complete(&mut row.owner);
            rows.push(row);
        }
        rows
    }

    /// An app-bound key: SYSTEM's DPAPI layer, the user's, then the browser's own step.
    fn app_bound(&self, row: &mut Row, blob: &[u8]) {
        let outer = self.ring.open_blob(blob);
        row.master_key_guid.clone_from(&outer.guid);
        row.problems.extend(outer.problems.iter().cloned());
        let (inner_blob, outer_source) = match outer.outcome {
            Ok(opened) => opened,
            Err(reason) => {
                row.failed(reason);
                if reason == Reason::MasterKeyMissing || reason == Reason::NoKey {
                    row.problems.push(
                        "the first layer needs SYSTEM's master key (Protect\\S-1-5-18\\User) and DPAPI_SYSTEM"
                            .into(),
                    );
                }
                return;
            }
        };
        let inner = self.ring.open_blob(&inner_blob);
        row.blob(&inner);
        row.master_key_guid = format!("{}, {}", outer.guid, inner.guid);
        let (clear, inner_source) = match inner.outcome {
            Ok(opened) => opened,
            Err(_) => {
                row.key_source.clear();
                return;
            }
        };
        row.key_source = format!("{}, {}", outer_source.label(), inner_source.label());
        let Some(content) = browser::app_bound_content(&clear) else {
            row.failed(Reason::Damaged);
            row.problems
                .push("the decrypted app-bound key is not in the expected layout".into());
            return;
        };
        match browser::app_bound_key(content) {
            browser::AppBound::Key(key) => {
                if content.len() != 32 {
                    row.flags = content[0].to_string();
                }
                row.secret = Some(Secret {
                    bytes: key,
                    kind: SecretKind::Binary,
                });
            }
            browser::AppBound::Unsupported(flag, why) => {
                row.flags = flag.to_string();
                row.decrypted = false;
                row.failed(Reason::NotSupported);
                row.problems.push(format!("flag {flag}: {why}"));
            }
            browser::AppBound::Failed(flag) => {
                row.flags = flag.to_string();
                row.failed(Reason::NotSupported);
                row.problems.push(format!(
                    "flag {flag}: the browser-specific step did not check out (a browser version Juntei does not know)"
                ));
            }
        }
    }
}

fn credhist_rows(rec: &CredHistRecord, shown: &str, owner: Owner) -> Vec<Row> {
    let file = match &rec.file {
        Ok(f) => f,
        Err(e) => {
            let mut row = Row::new("CredHist", shown, owner);
            row.failed(Reason::Damaged);
            row.problems.push(e.clone());
            return vec![row];
        }
    };
    if file.entries.is_empty() {
        let mut row = Row::new("CredHist", shown, owner);
        row.version = Some(file.version);
        row.credhist_guid.clone_from(&file.current_guid);
        row.failed(if file.problems.is_empty() {
            Reason::NoSecret
        } else {
            Reason::Damaged
        });
        row.problems.extend(file.problems.iter().cloned());
        return vec![row];
    }
    file.entries
        .iter()
        .enumerate()
        .map(|(i, entry)| {
            let mut entry_owner = owner.clone();
            entry_owner.sid = None;
            entry_owner.sid_basis = None;
            entry_owner.set_sid(entry.sid.clone(), CREDHIST_ENTRY);
            let mut row = Row::new("CredHist", shown, entry_owner);
            row.version = Some(entry.version);
            row.hash_alg = crypto::alg_name(entry.section.hash_alg);
            row.cipher_alg = crypto::alg_name(entry.section.cipher_alg);
            row.rounds = Some(entry.section.rounds);
            row.credhist_guid.clone_from(&entry.guid);
            if i == 0 {
                row.problems.extend(file.problems.iter().cloned());
            }
            match &rec.opened[i] {
                Some(opened) => {
                    row.opened(opened.source.label());
                    row.secret = Some(Secret {
                        bytes: [&opened.sha[..], &opened.nt[..]].concat(),
                        kind: SecretKind::Binary,
                    });
                }
                None if entry.section.rounds > keys::MAX_ROUNDS => {
                    row.failed(Reason::NotTried);
                    row.problems.push(too_many_rounds());
                }
                None if rec.over_budget[i] => {
                    row.failed(Reason::NotTried);
                    row.problems.push(over_budget());
                }
                None if entry.sid.is_none() => {
                    row.failed(Reason::Damaged);
                    row.problems.push("the entry's SID can't be read".into());
                }
                None if rec.tried_any[i] => row.failed(Reason::WrongKey),
                None => row.failed(Reason::NoKey),
            }
            row
        })
        .collect()
}

/// Why a master key or CREDHIST entry with too many rounds was not tried.
fn too_many_rounds() -> String {
    format!(
        "not tried: more than {} PBKDF2 rounds",
        fmt_num(keys::MAX_ROUNDS as usize)
    )
}

/// Why keys were left untried once the run's PBKDF2 budget was spent.
fn over_budget() -> String {
    format!(
        "not tried: the run's limit of {} PBKDF2 rounds was reached; give the password or hash for this user only (USER=) or parse fewer files",
        fmt_num(usize::try_from(keys::PBKDF2_BUDGET).unwrap_or(usize::MAX))
    )
}

// --- run ----------------------------------------------------------------------------------------

/// Counts for the summary.
#[derive(Default)]
struct Stats {
    rows: BTreeMap<&'static str, (usize, usize)>,
    unreadable: usize,
}

pub fn run(opts: &DpapiOptions) -> i32 {
    let no_color = opts.common.no_color;
    let data_on_stdout = opts.data_on_stdout();
    let report_error = |bar: Option<&ProgressBar>, msg: &str| {
        if data_on_stdout {
            eprintln!("{msg}");
        } else {
            progress::suspended(bar, || error_msg(no_color, msg));
        }
    };

    // --- key material and inputs -------------------------------------------------------------
    let material = match Material::from_options(opts) {
        Ok(m) => m,
        Err(msg) => {
            report_error(None, &msg);
            return 1;
        }
    };
    for dir in &opts.master_keys {
        if !dir.is_dir() {
            report_error(
                None,
                &format!("The directory does not exist: {}", dir.display()),
            );
            return 1;
        }
    }
    let mut inputs: Vec<Input> = Vec::new();
    let mut walked: Vec<PathBuf> = Vec::new();
    match (&opts.filepath, &opts.directory) {
        (Some(f), _) => {
            if !f.is_file() {
                report_error(None, &format!("The file does not exist: {}", f.display()));
                return 1;
            }
            let head = read_limited(f, MAX_LOCAL_STATE).unwrap_or_default();
            let Some(kind) = classify_file(f, &head) else {
                report_error(
                    None,
                    &format!(
                        "Not a DPAPI master key, Preferred, CREDHIST, credential, vault, Wi-Fi profile or Local State file: {}",
                        f.display()
                    ),
                );
                return 1;
            };
            let shown = parts(f).last().cloned().unwrap_or_default();
            inputs.push(Input {
                path: f.clone(),
                shown,
                kind,
            });
            // A Preferred file given with -f: the master key it names, from the same folder.
            if kind == Kind::Preferred
                && let Ok((guid, _)) = formats::parse_preferred(&head)
                && let Some(key) = f.parent().and_then(|d| file_in(d, &guid))
            {
                inputs.push(Input {
                    shown: parts(&key).last().cloned().unwrap_or_default(),
                    path: key,
                    kind: Kind::MasterKey,
                });
            }
        }
        (None, Some(d)) => {
            if !d.is_dir() {
                report_error(
                    None,
                    &format!("The directory does not exist: {}", d.display()),
                );
                return 1;
            }
            walked = util::find_files(d, |_| true);
            for path in &walked {
                if let Some(kind) = classify(path) {
                    let shown = parts(path.strip_prefix(d).unwrap_or(path)).join("/");
                    inputs.push(Input {
                        path: path.clone(),
                        shown,
                        kind,
                    });
                }
            }
            if inputs.is_empty() {
                report_error(
                    None,
                    &format!(
                        "No DPAPI files (master keys, CREDHIST, credentials, vaults, Wi-Fi profiles or Local State files) were found in {}",
                        d.display()
                    ),
                );
                return 1;
            }
        }
        (None, None) => unreachable!("clap requires -f or -d"),
    }
    if opts.reveal {
        eprintln!(
            "--reveal: the output holds decrypted passwords and keys. Keep it as safe as the evidence."
        );
    }

    // --- DPAPI_SYSTEM from the hives -----------------------------------------------------------
    let mut material = material;
    let given_systems = material.systems.len();
    let mut hive_pairs_read = 0usize;
    for (system, security) in hive_pairs(&walked) {
        hive_pairs_read += 1;
        match lsa::dpapi_system(&system, &security) {
            Ok(found) => {
                for value in found {
                    if !material.systems.contains(&value) {
                        material.systems.push(value);
                    }
                }
            }
            Err(e) => report_error(
                None,
                &format!(
                    "Could not read DPAPI_SYSTEM from {} and {}: {e}",
                    system.display(),
                    security.display()
                ),
            ),
        }
    }
    let from_hives = material.systems.len() - given_systems;

    // --- master keys and CREDHIST --------------------------------------------------------------
    let mut ring = Ring::new(material);
    let mut seen: HashSet<PathBuf> = HashSet::new();
    let mut preferred: HashMap<PathBuf, Result<(String, u64), String>> = HashMap::new();
    // Each file with the folder it was found under (none for -f).
    let root = opts
        .directory
        .as_deref()
        .filter(|_| opts.filepath.is_none());
    let mut key_inputs: Vec<(PathBuf, Kind, Option<&Path>)> = inputs
        .iter()
        .filter(|i| matches!(i.kind, Kind::MasterKey | Kind::Preferred | Kind::CredHist))
        .map(|i| (i.path.clone(), i.kind, root))
        .collect();
    // A master key given with -f: its folder's Preferred file says whether it is preferred.
    if let (Some(f), Some(Kind::MasterKey)) = (&opts.filepath, inputs.first().map(|i| i.kind))
        && let Some(p) = f.parent().and_then(|d| file_in(d, "Preferred"))
    {
        key_inputs.push((p, Kind::Preferred, None));
    }
    for dir in &opts.master_keys {
        key_inputs.extend(
            key_files(dir, true)
                .into_iter()
                .map(|(path, kind)| (path, kind, Some(dir.as_path()))),
        );
    }
    for (path, kind, root) in key_inputs {
        if !seen.insert(path.clone()) {
            continue;
        }
        let owner = owner_of(&path);
        let data = read_limited(&path, MAX_FILE);
        match kind {
            Kind::MasterKey => {
                let file = data.and_then(|d| formats::parse_master_key_file(&d));
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_ascii_lowercase())
                    .unwrap_or_default();
                let guid = if formats::is_guid(&name) {
                    name
                } else {
                    file.as_ref().map(|f| f.guid.clone()).unwrap_or(name)
                };
                let system = is_system_key(&path, root, owner.sid.as_deref());
                ring.master_keys.push(MasterKeyRecord::new(
                    guid, path, owner.sid, owner.user, file, system,
                ));
            }
            Kind::Preferred => {
                let parsed = data.and_then(|d| formats::parse_preferred(&d));
                if let Some(dir) = path.parent() {
                    preferred.insert(dir.to_path_buf(), parsed);
                }
            }
            _ => {
                let file = data.and_then(|d| formats::parse_credhist(&d));
                ring.credhists
                    .push(CredHistRecord::new(path, owner.user, file));
            }
        }
    }
    if !data_on_stdout {
        let total: u64 = inputs
            .iter()
            .map(|i| i.path.metadata().map_or(0, |m| m.len()))
            .sum();
        p_label(no_color, "DPAPI files: ", &fmt_num(inputs.len()));
        p_label(no_color, "Total file size: ", &util::size_display(total));
        p_label(no_color, "Master keys: ", &fmt_num(ring.master_keys.len()));
        p_label(no_color, "DPAPI_SYSTEM: ", &{
            let pairs = if hive_pairs_read == 1 {
                "1 SYSTEM and SECURITY hive pair".to_owned()
            } else {
                format!(
                    "{} SYSTEM and SECURITY hive pairs",
                    fmt_num(hive_pairs_read)
                )
            };
            let values = |n: usize| {
                if n == 1 {
                    "1 value".to_owned()
                } else {
                    format!("{} values", fmt_num(n))
                }
            };
            match (from_hives, given_systems) {
                (0, 0) if hive_pairs_read == 0 => {
                    "none (no SYSTEM and SECURITY hives found, none given)".to_owned()
                }
                (0, 0) => format!("none read from {pairs}"),
                (0, g) => format!("{} given", values(g)),
                (h, 0) => format!("{} from {pairs}", values(h)),
                (h, g) => format!("{} given, {} from {pairs}", values(g), values(h)),
            }
        });
        p(None, "", true);
        p(
            JunteiColor::Orange.rdg(no_color),
            "Parsing in progress. Please wait.",
            true,
        );
        p(None, "", true);
    }
    ring.solve();

    let reader = Reader::new(&ring, preferred);

    // --- rows ------------------------------------------------------------------------------------
    let bar = (!data_on_stdout).then(|| progress::progress_bar(inputs.len(), no_color));
    let start_output = || {
        crate::registry::sink(opts.output.as_ref(), opts.clobber, data_on_stdout, || {
            inputs.iter().map(|i| i.path.clone()).collect()
        })?
        .map(|sink| Records::new(sink, opts.output_type()))
        .transpose()
        .map_err(|e| format!("Could not write the records: {e}"))
    };
    let mut records: Option<Records> = None;
    let mut started = false;
    let mut stats = Stats::default();
    let mut printed = 0usize;
    for input in &inputs {
        if let Some(b) = &bar {
            b.set_message(progress::message(&input.path));
        }
        match reader.rows(input) {
            Ok(rows) => {
                for row in rows {
                    if !started {
                        started = true;
                        match start_output() {
                            Ok(r) => records = r,
                            Err(msg) => {
                                if let Some(b) = &bar {
                                    b.abandon();
                                }
                                report_error(None, &msg);
                                return 1;
                            }
                        }
                    }
                    let entry = stats.rows.entry(row.record_type).or_default();
                    entry.0 += 1;
                    entry.1 += usize::from(row.decrypted);
                    if let Some(r) = records.as_mut()
                        && let Err(e) = r.write(&row, opts.reveal)
                    {
                        if let Some(b) = &bar {
                            b.abandon();
                        }
                        report_error(None, &format!("Could not write the records: {e}"));
                        return 1;
                    }
                }
            }
            Err(e) => {
                stats.unreadable += 1;
                printed += 1;
                if printed <= MAX_PRINTED_ERRORS {
                    report_error(
                        bar.as_ref(),
                        &format!("Could not read {}: {e}", input.shown),
                    );
                }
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
                "{} more files could not be read",
                fmt_num(printed - MAX_PRINTED_ERRORS)
            ),
        );
    }
    if let Some(b) = &bar {
        b.finish_with_message(progress::finished_message(no_color));
    }
    if let Some(records) = records
        && let Err(e) = records.finish()
    {
        report_error(None, &format!("Could not write the records: {e}"));
        return 1;
    }
    let total: usize = stats.rows.values().map(|(n, _)| n).sum();
    if total == 0 {
        report_error(None, "No DPAPI records were found");
    }

    // --- summary ---------------------------------------------------------------------------------
    if !data_on_stdout {
        p(JunteiColor::Green.rdg(no_color), "Results Summary:", true);
        for (kind, (n, opened)) in &stats.rows {
            p_label(
                no_color,
                &format!("{kind}: "),
                &format!("{} ({} decrypted)", fmt_num(*n), fmt_num(*opened)),
            );
        }
        if stats.unreadable > 0 {
            p_label(no_color, "Could not read: ", &fmt_num(stats.unreadable));
        }
        if total > 0 {
            if let Some(out) = &opts.output {
                p_label(
                    no_color,
                    "Results saved: ",
                    &format!("{} ({})", out.display(), util::file_size_display(out)),
                );
            } else {
                p(
                    None,
                    "To save every record, add -o <FILE> (-t csv, json or jsonl).",
                    true,
                );
            }
        }
    }
    i32::from(total == 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_by_place() {
        let k = |p: &str| classify(Path::new(p));
        let sid = "S-1-5-21-1-2-3-1001";
        assert_eq!(
            k(&format!(
                "Users/a/AppData/Roaming/Microsoft/Protect/{sid}/992d432a-b92a-4d07-a632-2dc2617e7d6f"
            )),
            Some(Kind::MasterKey)
        );
        assert_eq!(
            k(
                "Windows/System32/Microsoft/Protect/S-1-5-18/User/992d432a-b92a-4d07-a632-2dc2617e7d6f"
            ),
            Some(Kind::MasterKey)
        );
        assert_eq!(
            k(&format!(
                "Users/a/AppData/Roaming/Microsoft/Protect/{sid}/Preferred"
            )),
            Some(Kind::Preferred)
        );
        assert_eq!(
            k("Users/a/AppData/Roaming/Microsoft/Protect/CREDHIST"),
            Some(Kind::CredHist)
        );
        assert_eq!(
            k("Users/a/AppData/Local/Microsoft/Credentials/DFBE70A7E5CC19A398EBF1B96859CE5D"),
            Some(Kind::Credential)
        );
        assert_eq!(
            k("Users/a/AppData/Local/Microsoft/Credentials/desktop.ini"),
            None
        );
        assert_eq!(
            k("ProgramData/Microsoft/Vault/4BF4C442-9B8A-41A0-B380-DD4A704DDB28/Policy.vpol"),
            Some(Kind::VaultPolicy)
        );
        assert_eq!(
            k(
                "Users/a/AppData/Local/Microsoft/Vault/4BF4C442-9B8A-41A0-B380-DD4A704DDB28/0D3A.vcrd"
            ),
            Some(Kind::VaultCredential)
        );
        assert_eq!(
            k("ProgramData/Microsoft/Wlansvc/Profiles/Interfaces/{1}/{2}.xml"),
            Some(Kind::Wifi)
        );
        assert_eq!(
            k("Users/a/AppData/Local/Google/Chrome/User Data/Local State"),
            Some(Kind::LocalState)
        );
        assert_eq!(k("Users/a/Documents/Preferred"), None);
        assert!(is_staged_path(Path::new(
            "Users/a/AppData/Local/Microsoft/Vault/4BF4C442-9B8A-41A0-B380-DD4A704DDB28/3CCD5499-87A8-4B10-A215-608888DD3B55.vsch"
        )));
    }

    #[test]
    fn owners_by_place() {
        let o = owner_of(Path::new(
            "C/Users/analyst/AppData/Roaming/Microsoft/Protect/S-1-5-21-1-2-3-1001/Preferred",
        ));
        assert_eq!(o.user.as_deref(), Some("analyst"));
        assert_eq!(o.sid.as_deref(), Some("S-1-5-21-1-2-3-1001"));
        assert_eq!(o.basis(), "Profile folder, Protect folder");
        let o = owner_of(Path::new(
            "Windows/System32/config/systemprofile/AppData/Local/Microsoft/Credentials/AB",
        ));
        assert_eq!(o.user.as_deref(), Some("SYSTEM"));
        assert_eq!(o.sid.as_deref(), Some("S-1-5-18"));
        assert_eq!(o.basis(), "System profile");
        let o = owner_of(Path::new(
            "ProgramData/Microsoft/Wlansvc/Profiles/Interfaces/x/y.xml",
        ));
        assert!(o.user.is_none() && o.sid.is_none());
    }

    #[test]
    fn secret_display() {
        let utf16 =
            |text: &str| -> Vec<u8> { text.encode_utf16().flat_map(u16::to_le_bytes).collect() };
        let shown = |bytes: &[u8], kind| {
            let (text, format, note) = shown_secret(bytes, kind);
            (text, format, note.is_some())
        };
        let text = |t: &str, f: &'static str| (t.to_owned(), f, false);
        let pass = utf16("Pass-1");
        assert_eq!(shown(&pass, SecretKind::Either), text("Pass-1", "UTF-16LE"));
        let mut terminated = pass.clone();
        terminated.extend([0, 0]);
        assert_eq!(
            shown(&terminated, SecretKind::Utf16),
            text("Pass-1", "UTF-16LE")
        );
        assert_eq!(
            shown(b"key-phrase\0", SecretKind::Utf8),
            text("key-phrase", "UTF-8")
        );
        let binary = [0, 1, 2, 3, 0xfe, 0xff, 0x10, 0x20];
        for kind in [SecretKind::Either, SecretKind::Utf16, SecretKind::Utf8] {
            assert_eq!(shown(&binary, kind), text("00010203feff1020", "Hex"));
        }
        // Keys are always hexadecimal, even when they happen to be text.
        assert_eq!(shown(b"abcd", SecretKind::Binary), text("61626364", "Hex"));
        // Japanese, Korean and French passwords in UTF-16LE.
        for t in ["パスワード-2026", "비밀번호-2026", "Mot-de-passe-été"] {
            assert_eq!(shown(&utf16(t), SecretKind::Either), text(t, "UTF-16LE"));
            assert_eq!(shown(&utf16(t), SecretKind::Utf16), text(t, "UTF-16LE"));
        }
        // These UTF-16LE strings are valid UTF-8 too (`B0D0F0H0J0` and `qgq\`): a domain or
        // vault password is UTF-16LE by definition, so it is shown as such.
        for t in ["あいうえお", "東山"] {
            assert_eq!(shown(&utf16(t), SecretKind::Utf16), text(t, "UTF-16LE"));
            // A generic credential can be either: UTF-8 is shown, with a note.
            let (shown_text, format, note) = shown_secret(&utf16(t), SecretKind::Either);
            assert_eq!(format, "UTF-8");
            assert_ne!(shown_text, t);
            assert_eq!(note, Some(ALSO_UTF16));
            assert!(!ALSO_UTF16.contains(&shown_text));
        }
        // UTF-8 that is not UTF-16LE text (an odd length) gets no note.
        assert_eq!(
            shown("Token-Secret-ü".as_bytes(), SecretKind::Either),
            text("Token-Secret-ü", "UTF-8")
        );
        // An odd-length or non-UTF-16LE domain password is hexadecimal, not UTF-8.
        assert_eq!(shown(b"abc", SecretKind::Utf16), text("616263", "Hex"));
        // A lone surrogate is neither UTF-8 nor UTF-16LE.
        assert_eq!(
            shown(&[0x00, 0xd8], SecretKind::Either),
            text("00d8", "Hex")
        );
        let row = Row {
            secret: Some(Secret {
                bytes: utf16("東山"),
                kind: SecretKind::Either,
            }),
            ..Row::default()
        };
        let hidden = row.values(false);
        let get = |values: &[(&str, Json)], name: &str| {
            values.iter().find(|(n, _)| *n == name).unwrap().1.clone()
        };
        assert_eq!(get(&hidden, "Secret"), Json::Null);
        assert_eq!(get(&hidden, "SecretLength"), json!(4));
        assert_eq!(get(&hidden, "SecretFormat"), Json::Null);
        // The note is only for --reveal: without it nothing hints at the secret's content.
        assert_eq!(get(&hidden, "Problems"), json!([]));
        let revealed = row.values(true);
        assert_eq!(get(&revealed, "SecretFormat"), json!("UTF-8"));
        assert_eq!(get(&revealed, "Problems"), json!([ALSO_UTF16]));
    }

    #[test]
    fn system_keys_are_where_users_cant_write() {
        let sid = Some("S-1-5-18");
        let root = Path::new("case");
        let system = |path: &str| is_system_key(Path::new(path), Some(root), sid);
        assert!(system(
            "case/C/Windows/System32/Microsoft/Protect/S-1-5-18/guid"
        ));
        assert!(system(
            "case/C/Windows/System32/Microsoft/Protect/S-1-5-18/User/guid"
        ));
        assert!(system(
            "case/C/Windows/ServiceProfiles/LocalService/AppData/Roaming/Microsoft/Protect/S-1-5-19/guid"
        ));
        assert!(system(
            "case/C/Windows/ServiceProfiles/NetworkService/AppData/Roaming/Microsoft/Protect/S-1-5-20/guid"
        ));
        // Folders a user can make in their own profile.
        assert!(!system(
            "case/C/Users/x/AppData/Roaming/Microsoft/Protect/S-1-5-18/guid"
        ));
        assert!(!system(
            "case/C/Users/x/Windows/System32/Microsoft/Protect/S-1-5-18/guid"
        ));
        assert!(!system(
            "case/C/Windows/ServiceProfiles/LocalService/AppData/Roaming/Microsoft/Protect/S-1-5-20/guid"
        ));
        // A collection kept under a folder named Users (a macOS home folder).
        let mac = Path::new("/Users/analyst/case");
        assert!(is_system_key(
            Path::new("/Users/analyst/case/C/Windows/System32/Microsoft/Protect/S-1-5-18/guid"),
            Some(mac),
            sid
        ));
        // --master-keys given SYSTEM's Protect folder itself.
        let protect = Path::new("case/C/Windows/System32/Microsoft/Protect");
        assert!(is_system_key(
            &protect.join("S-1-5-18/guid"),
            Some(protect),
            sid
        ));
        // A file given with -f: when its SID is unknown or a service's.
        assert!(is_system_key(Path::new("guid"), None, None));
        assert!(is_system_key(Path::new("guid"), None, sid));
        assert!(!is_system_key(
            Path::new("guid"),
            None,
            Some("S-1-5-21-1-2-3-1001")
        ));
    }

    #[test]
    fn many_master_keys_are_found_by_path() {
        let sid = "S-1-5-21-1-2-3-1001";
        let mut ring = Ring::new(Material::default());
        for i in 0..30_000 {
            let guid = format!("{i:08x}-0000-4000-8000-000000000000");
            ring.master_keys.push(MasterKeyRecord::new(
                guid.clone(),
                PathBuf::from(format!("C/Users/x/Protect/{sid}/{guid}")),
                Some(sid.into()),
                Some("x".into()),
                Err("cut short".into()),
                false,
            ));
        }
        ring.solve();
        let reader = Reader::new(&ring, HashMap::new());
        let start = std::time::Instant::now();
        for rec in &ring.master_keys {
            let input = Input {
                path: rec.path.clone(),
                shown: String::new(),
                kind: Kind::MasterKey,
            };
            let rows = reader.master_key_rows(&input, Owner::default());
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].master_key_guid, rec.guid);
        }
        // Looking through every record for each file took seconds for 20,000 keys.
        let elapsed = start.elapsed();
        assert!(elapsed < std::time::Duration::from_secs(5), "{elapsed:?}");
    }

    #[test]
    fn header_survives_json_names() {
        for name in CSV_HEADER {
            assert_eq!(crate::output_schema::name(name), name, "{name}");
        }
    }
}
