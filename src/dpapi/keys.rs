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

//! Key material: the passwords, NT hashes, domain backup keys, master keys and `DPAPI_SYSTEM`
//! values given or found, which master keys and CREDHIST entries they open, and which key opens
//! a blob. Nothing here prints a key or says which part of an option was wrong in a way that
//! repeats its value.

use super::crypto::{
    BlobError, RsaKey, decrypt_blob, decrypt_credhist, decrypt_key_section, nt_hash,
    protected_user_key, rsa_decrypt, sha1, user_key, utf16le,
};
use super::formats::{
    CredHistFile, MasterKeyFile, domain_master_key, is_guid, parse_blob, parse_pvk,
};
use super::lsa::{DpapiSystem, decode_hex};
use crate::cli::DpapiOptions;
use std::collections::HashMap;
use std::path::PathBuf;

/// The most PBKDF2 rounds tried for one master key or CREDHIST entry. Windows writes a few
/// thousand; a damaged or crafted count could otherwise keep Juntei busy for hours.
pub const MAX_ROUNDS: u32 = 1_000_000;

/// The largest PVK file read.
const MAX_PVK: u64 = 1024 * 1024;

/// What opened a master key, and through it a blob.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeySource {
    Password,
    NtlmHash,
    /// An older password's hash recovered from CREDHIST with a password or hash given.
    CredHist,
    DomainBackupKey,
    DpapiSystem,
    GivenKey,
}

impl KeySource {
    pub fn label(self) -> &'static str {
        match self {
            KeySource::Password => "Password",
            KeySource::NtlmHash => "NTLMHash",
            KeySource::CredHist => "CredHist",
            KeySource::DomainBackupKey => "DomainBackupKey",
            KeySource::DpapiSystem => "DPAPISystem",
            KeySource::GivenKey => "GivenKey",
        }
    }
}

/// Why a master key or blob was not opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    NoKey,
    WrongKey,
    MasterKeyMissing,
    MasterKeyDamaged,
    PolicyMissing,
    Damaged,
    NotSupported,
    NoSecret,
}

impl Reason {
    pub fn label(self) -> &'static str {
        match self {
            Reason::NoKey => "No key given",
            Reason::WrongKey => "Wrong password or key",
            Reason::MasterKeyMissing => "Master key missing",
            Reason::MasterKeyDamaged => "Master key damaged",
            Reason::PolicyMissing => "Vault policy missing",
            Reason::Damaged => "Damaged",
            Reason::NotSupported => "Not supported",
            Reason::NoSecret => "No secret stored",
        }
    }
}

/// Whom a password or hash is for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Who {
    Everyone,
    Sid(String),
    User(String),
}

impl Who {
    fn applies(&self, sid: &str, user: Option<&str>) -> bool {
        match self {
            Who::Everyone => true,
            Who::Sid(s) => s.eq_ignore_ascii_case(sid),
            Who::User(u) => user.is_some_and(|name| name.eq_ignore_ascii_case(u)),
        }
    }
}

/// `USER=VALUE`, `SID=VALUE` or `*=VALUE`, else `VALUE` for everyone. Windows user names can't
/// hold `=`, so the first one ends the user.
fn split_who(text: &str) -> (Who, &str) {
    match text.split_once('=') {
        Some(("*", value)) => (Who::Everyone, value),
        Some((who, value)) if !who.is_empty() => {
            if crate::registry::valid_sid(who) {
                (Who::Sid(who.to_ascii_uppercase()), value)
            } else {
                (Who::User(who.to_owned()), value)
            }
        }
        _ => (Who::Everyone, text),
    }
}

/// Hexadecimal digits without an optional `0x` and the separators tools print between halves.
fn hex_digits(text: &str) -> Option<Vec<u8>> {
    let joined: String = text
        .split([':', ',', '/', ' ', ';'])
        .map(|part| {
            part.strip_prefix("0x")
                .or_else(|| part.strip_prefix("0X"))
                .unwrap_or(part)
        })
        .collect();
    decode_hex(&joined)
}

/// The key material the options give.
#[derive(Default)]
pub struct Material {
    pub passwords: Vec<(Who, String)>,
    pub hashes: Vec<(Who, [u8; 16])>,
    pub pvks: Vec<RsaKey>,
    pub given: Vec<(String, Vec<u8>)>,
    pub systems: Vec<DpapiSystem>,
}

impl Material {
    /// From the options; the error names the option, never the value.
    pub fn from_options(opts: &DpapiOptions) -> Result<Self, String> {
        let mut m = Material::default();
        for p in &opts.password {
            let (who, value) = split_who(&p.0);
            m.passwords.push((who, value.to_owned()));
        }
        for h in &opts.ntlm_hash {
            let (who, value) = split_who(&h.0);
            let hash = hex_digits(value.trim())
                .and_then(|b| <[u8; 16]>::try_from(b).ok())
                .ok_or("--ntlm-hash takes [USER=]HASH, the NT hash in 32 hexadecimal digits")?;
            m.hashes.push((who, hash));
        }
        for path in &opts.pvk {
            let len = path
                .metadata()
                .map_err(|e| format!("--pvk {}: {e}", path.display()))?
                .len();
            if len > MAX_PVK {
                return Err(format!(
                    "--pvk {}: too large for a PVK file",
                    path.display()
                ));
            }
            let data = std::fs::read(path).map_err(|e| format!("--pvk {}: {e}", path.display()))?;
            m.pvks
                .push(parse_pvk(&data).map_err(|e| format!("--pvk {}: {e}", path.display()))?);
        }
        for k in &opts.master_key {
            let parsed = k.0.split_once(':').and_then(|(g, hex)| {
                let g = g.trim().trim_start_matches('{').trim_end_matches('}');
                let key = hex_digits(hex.trim())?;
                (is_guid(g) && (key.len() == 64 || key.len() == 20))
                    .then(|| (g.to_ascii_lowercase(), key))
            });
            m.given.push(parsed.ok_or(
                "--master-key takes GUID:HEX, HEX the 64-byte master key or its 20-byte SHA-1",
            )?);
        }
        for s in &opts.dpapi_system {
            let system = hex_digits(s.0.trim())
                .as_deref()
                .and_then(DpapiSystem::from_bytes)
                .ok_or(
                    "--dpapi-system takes the machine key and the user key: 40 bytes in hexadecimal",
                )?;
            if !m.systems.contains(&system) {
                m.systems.push(system);
            }
        }
        Ok(m)
    }
}

/// A key that may open a master key section or CREDHIST entry.
#[derive(Clone)]
struct Prekey {
    key: Vec<u8>,
    source: KeySource,
}

/// The hashes of an older password a CREDHIST entry gave.
#[derive(Clone, PartialEq, Eq)]
struct Recovered {
    sid: String,
    sha: [u8; 20],
    nt: [u8; 16],
}

/// Whether `sid` is SYSTEM, LOCAL SERVICE or NETWORK SERVICE, whose master keys `DPAPI_SYSTEM`
/// opens.
pub fn is_service_sid(sid: &str) -> bool {
    matches!(sid, "S-1-5-18" | "S-1-5-19" | "S-1-5-20")
}

/// A master key file found, and what became of it.
pub struct MasterKeyRecord {
    /// The GUID from the file name, else from the header.
    pub guid: String,
    pub path: PathBuf,
    pub sid: Option<String>,
    pub user: Option<String>,
    pub file: Result<MasterKeyFile, String>,
    pub key: Option<Vec<u8>>,
    pub source: Option<KeySource>,
    /// How many candidate keys were tried on it.
    tried: usize,
    pvk_tried: bool,
    pub tried_any: bool,
    pub too_many_rounds: bool,
}

impl MasterKeyRecord {
    pub fn new(
        guid: String,
        path: PathBuf,
        sid: Option<String>,
        user: Option<String>,
        file: Result<MasterKeyFile, String>,
    ) -> Self {
        MasterKeyRecord {
            guid,
            path,
            sid,
            user,
            file,
            key: None,
            source: None,
            tried: 0,
            pvk_tried: false,
            tried_any: false,
            too_many_rounds: false,
        }
    }

    /// Why it was not opened.
    pub fn reason(&self) -> Reason {
        match &self.file {
            Err(_) => Reason::Damaged,
            Ok(f) if f.master_key.is_none() && f.domain_key.is_none() => Reason::Damaged,
            _ if self.too_many_rounds => Reason::NotSupported,
            _ if self.tried_any => Reason::WrongKey,
            _ => Reason::NoKey,
        }
    }
}

/// One CREDHIST entry opened: the older password's hashes and what opened them.
pub struct OpenedEntry {
    pub sha: [u8; 20],
    pub nt: [u8; 16],
    pub source: KeySource,
}

/// A CREDHIST file found, and its entries opened.
pub struct CredHistRecord {
    pub path: PathBuf,
    pub user: Option<String>,
    pub file: Result<CredHistFile, String>,
    pub opened: Vec<Option<OpenedEntry>>,
    tried: Vec<usize>,
    pub tried_any: Vec<bool>,
}

impl CredHistRecord {
    pub fn new(path: PathBuf, user: Option<String>, file: Result<CredHistFile, String>) -> Self {
        let n = file.as_ref().map_or(0, |f| f.entries.len());
        CredHistRecord {
            path,
            user,
            file,
            opened: (0..n).map(|_| None).collect(),
            tried: vec![0; n],
            tried_any: vec![false; n],
        }
    }
}

/// The keys a blob's master key GUID leads to.
pub struct KnownKey<'a> {
    pub key: &'a [u8],
    pub source: KeySource,
    pub sid: Option<&'a str>,
    pub user: Option<&'a str>,
}

/// A blob opened, or why not.
pub struct BlobResult {
    pub guid: String,
    pub description: String,
    pub outcome: Result<(Vec<u8>, KeySource), Reason>,
    /// The owner of the master key it needs, when that key was found.
    pub sid: Option<String>,
    pub user: Option<String>,
    pub problems: Vec<String>,
}

/// All key material, master keys and CREDHIST files.
#[derive(Default)]
pub struct Ring {
    pub material: Material,
    pub master_keys: Vec<MasterKeyRecord>,
    pub credhists: Vec<CredHistRecord>,
    recovered: Vec<Recovered>,
    base_cache: HashMap<(Option<String>, Option<String>), Vec<Prekey>>,
    recovered_cache: Vec<Vec<Prekey>>,
}

impl Ring {
    pub fn new(material: Material) -> Self {
        Ring {
            material,
            ..Ring::default()
        }
    }

    /// The keys from the passwords, hashes and `DPAPI_SYSTEM` values for an owner, and from the
    /// older passwords CREDHIST gave: the latter last, in the order found, so that a count of
    /// keys tried stays valid as the list grows.
    fn candidates(&mut self, sid: Option<&str>, user: Option<&str>) -> Vec<Prekey> {
        let cache_key = (sid.map(str::to_owned), user.map(str::to_ascii_lowercase));
        if !self.base_cache.contains_key(&cache_key) {
            let base = self.base(sid, user);
            self.base_cache.insert(cache_key.clone(), base);
        }
        let mut out = self.base_cache[&cache_key].clone();
        if let Some(sid) = sid {
            for (r, keys) in self.recovered.iter().zip(&self.recovered_cache) {
                if r.sid.eq_ignore_ascii_case(sid) {
                    out.extend(keys.iter().cloned());
                }
            }
        }
        out
    }

    fn base(&self, sid: Option<&str>, user: Option<&str>) -> Vec<Prekey> {
        let mut out = Vec::new();
        // Without the owner's SID (a file outside a Protect\<SID> folder), only passwords and
        // hashes given for a SID can be tried, with that SID.
        let sids: Vec<String> = match sid {
            Some(s) => vec![s.to_owned()],
            None => self
                .material
                .passwords
                .iter()
                .map(|(w, _)| w)
                .chain(self.material.hashes.iter().map(|(w, _)| w))
                .filter_map(|w| match w {
                    Who::Sid(s) => Some(s.clone()),
                    _ => None,
                })
                .collect(),
        };
        for s in &sids {
            let applies = |who: &Who| match sid {
                Some(_) => who.applies(s, user),
                None => *who == Who::Sid(s.clone()),
            };
            for (who, password) in &self.material.passwords {
                if !applies(who) {
                    continue;
                }
                let sha = sha1(&utf16le(password));
                let nt = nt_hash(password);
                for key in [
                    user_key(&sha, s),
                    user_key(&nt, s),
                    protected_user_key(&nt, s),
                ] {
                    out.push(Prekey {
                        key,
                        source: KeySource::Password,
                    });
                }
            }
            for (who, nt) in &self.material.hashes {
                if !applies(who) {
                    continue;
                }
                for key in [user_key(nt, s), protected_user_key(nt, s)] {
                    out.push(Prekey {
                        key,
                        source: KeySource::NtlmHash,
                    });
                }
            }
        }
        if sid.is_none_or(is_service_sid) {
            for system in &self.material.systems {
                for key in [system.machine, system.user] {
                    out.push(Prekey {
                        key: key.to_vec(),
                        source: KeySource::DpapiSystem,
                    });
                }
            }
        }
        out
    }

    /// Open every master key and CREDHIST entry the material allows, following CREDHIST until
    /// no older password turns up.
    pub fn solve(&mut self) {
        loop {
            for i in 0..self.master_keys.len() {
                self.try_master_key(i);
            }
            let mut grew = false;
            for c in 0..self.credhists.len() {
                grew |= self.try_credhist(c);
            }
            if !grew {
                break;
            }
        }
    }

    fn try_master_key(&mut self, i: usize) {
        let rec = &self.master_keys[i];
        if rec.key.is_some() {
            return;
        }
        let Ok(file) = &rec.file else {
            return;
        };
        if !rec.pvk_tried {
            let mut found = None;
            if let Some(domain) = &file.domain_key {
                let mut secret = domain.secret.clone();
                secret.reverse();
                found =
                    self.material.pvks.iter().find_map(|pvk| {
                        rsa_decrypt(pvk, &secret).and_then(|c| domain_master_key(&c))
                    });
            }
            let tried = file.domain_key.is_some() && !self.material.pvks.is_empty();
            let rec = &mut self.master_keys[i];
            rec.pvk_tried = true;
            rec.tried_any |= tried;
            if let Some(key) = found {
                rec.key = Some(key);
                rec.source = Some(KeySource::DomainBackupKey);
                return;
            }
        }
        let rec = &self.master_keys[i];
        let Ok(file) = &rec.file else {
            return;
        };
        let Some(section) = file.master_key.clone() else {
            return;
        };
        if section.rounds > MAX_ROUNDS {
            self.master_keys[i].too_many_rounds = true;
            return;
        }
        let (sid, user, tried) = (rec.sid.clone(), rec.user.clone(), rec.tried);
        let candidates = self.candidates(sid.as_deref(), user.as_deref());
        let rec = &mut self.master_keys[i];
        for c in candidates.iter().skip(tried) {
            rec.tried_any = true;
            if let Some(key) = decrypt_key_section(&section.view(), &c.key) {
                rec.key = Some(key);
                rec.source = Some(c.source);
                break;
            }
        }
        rec.tried = candidates.len();
    }

    /// Whether an entry of CREDHIST file `c` gave a new older password.
    fn try_credhist(&mut self, c: usize) -> bool {
        let mut grew = false;
        let Ok(file) = &self.credhists[c].file else {
            return false;
        };
        let entries = file.entries.clone();
        let user = self.credhists[c].user.clone();
        for (e, entry) in entries.iter().enumerate() {
            if self.credhists[c].opened[e].is_some() {
                continue;
            }
            let Some(sid) = &entry.sid else {
                continue;
            };
            if entry.section.rounds > MAX_ROUNDS {
                continue;
            }
            let candidates = self.candidates(Some(sid), user.as_deref());
            let tried = self.credhists[c].tried[e];
            for cand in candidates.iter().skip(tried) {
                self.credhists[c].tried_any[e] = true;
                if let Some((sha, nt)) =
                    decrypt_credhist(&entry.section.view(), entry.sha_len, &cand.key)
                {
                    let source = match cand.source {
                        KeySource::Password | KeySource::NtlmHash => cand.source,
                        _ => KeySource::CredHist,
                    };
                    self.credhists[c].opened[e] = Some(OpenedEntry { sha, nt, source });
                    let found = Recovered {
                        sid: sid.clone(),
                        sha,
                        nt,
                    };
                    if !self.recovered.contains(&found) {
                        let keys = [
                            user_key(&sha, sid),
                            user_key(&nt, sid),
                            protected_user_key(&nt, sid),
                        ]
                        .into_iter()
                        .map(|key| Prekey {
                            key,
                            source: KeySource::CredHist,
                        })
                        .collect();
                        self.recovered.push(found);
                        self.recovered_cache.push(keys);
                        grew = true;
                    }
                    break;
                }
            }
            self.credhists[c].tried[e] = candidates.len();
        }
        grew
    }

    /// The keys known for master key `guid`: opened from files, then given.
    pub fn keys_for(&self, guid: &str) -> Vec<KnownKey<'_>> {
        let mut out: Vec<KnownKey> = self
            .master_keys
            .iter()
            .filter(|r| r.guid.eq_ignore_ascii_case(guid))
            .filter_map(|r| {
                Some(KnownKey {
                    key: r.key.as_deref()?,
                    source: r.source?,
                    sid: r.sid.as_deref(),
                    user: r.user.as_deref(),
                })
            })
            .collect();
        out.extend(
            self.material
                .given
                .iter()
                .filter(|(g, _)| g.eq_ignore_ascii_case(guid))
                .map(|(_, key)| KnownKey {
                    key,
                    source: KeySource::GivenKey,
                    sid: None,
                    user: None,
                }),
        );
        out
    }

    /// The master key files with GUID `guid`.
    pub fn records_for(&self, guid: &str) -> impl Iterator<Item = &MasterKeyRecord> {
        let guid = guid.to_ascii_lowercase();
        self.master_keys.iter().filter(move |r| r.guid == guid)
    }

    /// Open the DPAPI blob at the start of `data`.
    pub fn open_blob(&self, data: &[u8]) -> BlobResult {
        let blob = match parse_blob(data) {
            Ok(b) => b,
            Err(e) => {
                return BlobResult {
                    guid: String::new(),
                    description: String::new(),
                    outcome: Err(Reason::Damaged),
                    sid: None,
                    user: None,
                    problems: vec![e],
                };
            }
        };
        let guid = blob.master_key_guid.clone();
        let records: Vec<&MasterKeyRecord> = self.records_for(&guid).collect();
        let owner = records.iter().find(|r| r.sid.is_some()).or(records.first());
        let mut result = BlobResult {
            guid: guid.clone(),
            description: blob.description.trim_end().to_owned(),
            outcome: Err(Reason::NoKey),
            sid: owner.and_then(|r| r.sid.clone()),
            user: owner.and_then(|r| r.user.clone()),
            problems: Vec::new(),
        };
        let keys = self.keys_for(&guid);
        if !keys.is_empty() {
            let mut last = BlobError::Signature;
            for k in &keys {
                match decrypt_blob(&blob.parts(), k.key) {
                    Ok(clear) => {
                        if result.sid.is_none() {
                            result.sid = k.sid.map(str::to_owned);
                            result.user = k.user.map(str::to_owned);
                        }
                        result.outcome = Ok((clear, k.source));
                        return result;
                    }
                    Err(e) => last = e,
                }
            }
            let given_only = keys.iter().all(|k| k.source == KeySource::GivenKey);
            result.outcome = Err(match last {
                BlobError::Unsupported => {
                    result.problems.push(format!(
                        "algorithms {} and {} are not ones DPAPI uses",
                        super::crypto::alg_name(blob.cipher_alg),
                        super::crypto::alg_name(blob.hash_alg)
                    ));
                    Reason::NotSupported
                }
                BlobError::Signature if given_only => Reason::WrongKey,
                BlobError::Signature => {
                    result
                        .problems
                        .push("the blob's signature does not match its master key".into());
                    Reason::Damaged
                }
                BlobError::Data => {
                    result
                        .problems
                        .push("the blob's data does not decrypt".into());
                    Reason::Damaged
                }
            });
            return result;
        }
        result.outcome = Err(if records.is_empty() {
            Reason::MasterKeyMissing
        } else if records.iter().all(|r| r.reason() == Reason::Damaged) {
            Reason::MasterKeyDamaged
        } else if records.iter().any(|r| r.too_many_rounds) {
            Reason::NotSupported
        } else if records.iter().any(|r| r.tried_any) {
            Reason::WrongKey
        } else {
            Reason::NoKey
        });
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_binding() {
        assert_eq!(split_who("secret"), (Who::Everyone, "secret"));
        assert_eq!(split_who("*=a=b"), (Who::Everyone, "a=b"));
        assert_eq!(split_who("=abc"), (Who::Everyone, "=abc"));
        assert_eq!(
            split_who("analyst=pw=1"),
            (Who::User("analyst".into()), "pw=1")
        );
        assert_eq!(
            split_who("s-1-5-21-1-2-3-1001=pw"),
            (Who::Sid("S-1-5-21-1-2-3-1001".into()), "pw")
        );
        assert!(Who::User("Analyst".into()).applies("S-1-5-18", Some("analyst")));
        assert!(!Who::User("analyst".into()).applies("S-1-5-18", None));
        assert!(Who::Sid("S-1-5-21-1-2-3-1001".into()).applies("S-1-5-21-1-2-3-1001", None));
    }

    #[test]
    fn hex_forms() {
        assert_eq!(hex_digits("0xabcd"), Some(vec![0xab, 0xcd]));
        assert_eq!(hex_digits("0xab:0xcd"), Some(vec![0xab, 0xcd]));
        assert_eq!(hex_digits("ab cd"), Some(vec![0xab, 0xcd]));
        assert_eq!(hex_digits("abc"), None);
    }
}
