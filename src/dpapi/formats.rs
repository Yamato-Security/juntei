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

//! The file formats of DPAPI and of the artifacts it protects: master key files, `Preferred`,
//! `CREDHIST`, DPAPI blobs, Credential Manager files, vault policies, vault credentials and
//! schemas, and PVK private keys. Parsing only: every length is checked against the bytes there
//! are, and damage is reported instead of panicking.

use super::crypto::{KeySection, RsaKey};
use num_bigint::BigUint;

/// The provider GUID every DPAPI blob carries (`df9d8cd0-1501-11d1-8c7a-00c04fc297eb`).
const DPAPI_PROVIDER: [u8; 16] = [
    0xd0, 0x8c, 0x9d, 0xdf, 0x01, 0x15, 0xd1, 0x11, 0x8c, 0x7a, 0x00, 0xc0, 0x4f, 0xc2, 0x97, 0xeb,
];

/// Little-endian reads that fail instead of running past the end.
pub struct Reader<'a> {
    pub data: &'a [u8],
    pub pos: usize,
}

impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Reader { data, pos: 0 }
    }

    pub fn bytes(&mut self, n: usize) -> Option<&'a [u8]> {
        let end = self.pos.checked_add(n)?;
        let out = self.data.get(self.pos..end)?;
        self.pos = end;
        Some(out)
    }

    pub fn u8(&mut self) -> Option<u8> {
        Some(self.bytes(1)?[0])
    }

    pub fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.bytes(4)?.try_into().ok()?))
    }

    pub fn u64(&mut self) -> Option<u64> {
        Some(u64::from_le_bytes(self.bytes(8)?.try_into().ok()?))
    }

    /// Bytes after a 32-bit length.
    pub fn sized(&mut self) -> Option<&'a [u8]> {
        let n = self.u32()?;
        self.bytes(usize::try_from(n).ok()?)
    }

    pub fn rest(&self) -> &'a [u8] {
        self.data.get(self.pos..).unwrap_or_default()
    }
}

/// A GUID from its 16 bytes, lowercase as Windows names master key files.
pub fn guid(bytes: &[u8]) -> String {
    let Some(b) = bytes.get(..16) else {
        return String::new();
    };
    format!(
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
    )
}

/// Whether `text` has the shape of a GUID (`8-4-4-4-12` hexadecimal digits, any case).
pub fn is_guid(text: &str) -> bool {
    let b = text.as_bytes();
    b.len() == 36
        && b.iter().enumerate().all(|(i, c)| match i {
            8 | 13 | 18 | 23 => *c == b'-',
            _ => c.is_ascii_hexdigit(),
        })
}

/// UTF-16LE text without the NUL characters that end it.
pub fn utf16_text(bytes: &[u8]) -> String {
    let units: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| u16::from_le_bytes(*c))
        .collect();
    let end = units.iter().rposition(|&u| u != 0).map_or(0, |i| i + 1);
    String::from_utf16_lossy(&units[..end])
}

/// A binary SID in its text form (`S-1-5-21-…`), or `None` when the bytes are not one.
pub fn sid_text(bytes: &[u8]) -> Option<String> {
    let (&revision, rest) = bytes.split_first()?;
    let (&count, rest) = rest.split_first()?;
    let count = usize::from(count);
    if revision != 1 || count > 15 || rest.len() != 6 + 4 * count {
        return None;
    }
    let authority = rest[..6]
        .iter()
        .fold(0u64, |acc, &b| (acc << 8) | u64::from(b));
    let mut out = format!("S-1-{authority}");
    for sub in rest[6..].as_chunks::<4>().0 {
        out.push_str(&format!("-{}", u32::from_le_bytes(*sub)));
    }
    Some(out)
}

// --- master keys --------------------------------------------------------------------------------

/// A master key section: the key encrypted with a key derived from the owner's password (user
/// keys) or from `DPAPI_SYSTEM` (machine keys).
#[derive(Clone, Debug)]
pub struct KeySectionData {
    pub salt: Vec<u8>,
    pub rounds: u32,
    pub hash_alg: u32,
    pub cipher_alg: u32,
    pub data: Vec<u8>,
}

impl KeySectionData {
    pub fn view(&self) -> KeySection<'_> {
        KeySection {
            salt: &self.salt,
            rounds: self.rounds,
            hash_alg: self.hash_alg,
            cipher_alg: self.cipher_alg,
            data: &self.data,
        }
    }
}

/// The domain key section: the master key encrypted with the domain's RSA backup key.
#[derive(Clone, Debug)]
pub struct DomainKey {
    /// The GUID of the domain backup key that encrypts it.
    pub guid: String,
    pub secret: Vec<u8>,
}

/// A master key file (`Protect\<SID>\<GUID>`).
#[derive(Clone, Debug, Default)]
pub struct MasterKeyFile {
    pub version: u32,
    /// The GUID the header records.
    pub guid: String,
    pub flags: u32,
    pub master_key: Option<KeySectionData>,
    pub backup_key: bool,
    /// The GUID of the password (CREDHIST entry) the master key is encrypted with.
    pub credhist_guid: Option<String>,
    pub domain_key: Option<DomainKey>,
    pub problems: Vec<String>,
}

impl MasterKeyFile {
    /// The sections present, in file order.
    pub fn sections(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if self.master_key.is_some() {
            out.push("MasterKey");
        }
        if self.backup_key {
            out.push("BackupKey");
        }
        if self.credhist_guid.is_some() {
            out.push("CredHist");
        }
        if self.domain_key.is_some() {
            out.push("DomainKey");
        }
        out
    }
}

/// The master key file in `data`; `Err` when even the header can't be read.
pub fn parse_master_key_file(data: &[u8]) -> Result<MasterKeyFile, String> {
    let mut r = Reader::new(data);
    let header = (|| {
        let version = r.u32()?;
        r.bytes(8)?;
        let header_guid = utf16_text(r.bytes(72)?);
        r.bytes(8)?;
        let flags = r.u32()?;
        let lens = [r.u64()?, r.u64()?, r.u64()?, r.u64()?];
        Some((version, header_guid, flags, lens))
    })();
    let Some((version, header_guid, flags, lens)) = header else {
        return Err(format!(
            "too short for a master key file ({} bytes)",
            data.len()
        ));
    };
    if !is_guid(&header_guid) {
        return Err("not a master key file (no GUID in the header)".into());
    }
    let mut file = MasterKeyFile {
        version,
        guid: header_guid.to_ascii_lowercase(),
        flags,
        ..MasterKeyFile::default()
    };
    let mut sections = Vec::new();
    for (name, len) in ["master key", "backup key", "CREDHIST", "domain key"]
        .iter()
        .zip(lens)
    {
        let bytes = usize::try_from(len).ok().and_then(|n| r.bytes(n));
        if bytes.is_none() && len > 0 {
            file.problems.push(format!(
                "the {name} section is cut short ({len} bytes recorded, {} left)",
                r.rest().len()
            ));
            // later sections can't be placed either
            sections.push(&[][..]);
            r.pos = data.len();
            continue;
        }
        sections.push(bytes.unwrap_or_default());
    }
    if !sections[0].is_empty() {
        let mut s = Reader::new(sections[0]);
        let section = (|| {
            s.u32()?;
            Some(KeySectionData {
                salt: s.bytes(16)?.to_vec(),
                rounds: s.u32()?,
                hash_alg: s.u32()?,
                cipher_alg: s.u32()?,
                data: s.rest().to_vec(),
            })
        })();
        match section {
            Some(section) => file.master_key = Some(section),
            None => file
                .problems
                .push("the master key section is damaged".into()),
        }
    }
    file.backup_key = !sections[1].is_empty();
    if !sections[2].is_empty() {
        match sections[2].get(4..20) {
            Some(g) => file.credhist_guid = Some(guid(g)),
            None => file.problems.push("the CREDHIST section is damaged".into()),
        }
    }
    if !sections[3].is_empty() {
        let mut s = Reader::new(sections[3]);
        let domain = (|| {
            s.u32()?;
            let secret_len = usize::try_from(s.u32()?).ok()?;
            s.u32()?;
            let g = guid(s.bytes(16)?);
            Some(DomainKey {
                guid: g,
                secret: s.bytes(secret_len)?.to_vec(),
            })
        })();
        match domain {
            Some(d) => file.domain_key = Some(d),
            None => file
                .problems
                .push("the domain key section is damaged".into()),
        }
    }
    Ok(file)
}

/// The `Preferred` file: the GUID of the master key in use and when it expires (FILETIME).
pub fn parse_preferred(data: &[u8]) -> Result<(String, u64), String> {
    if data.len() != 24 {
        return Err(format!(
            "a Preferred file holds 24 bytes, this one {}",
            data.len()
        ));
    }
    let expiry = u64::from_le_bytes(data[16..24].try_into().unwrap_or_default());
    Ok((guid(&data[..16]), expiry))
}

// --- CREDHIST -----------------------------------------------------------------------------------

/// One CREDHIST entry: the hashes of an older password, encrypted with the next one's key.
#[derive(Clone, Debug)]
pub struct CredHistEntry {
    pub version: u32,
    pub sid: Option<String>,
    pub sha_len: usize,
    pub section: KeySectionData,
    /// The GUID of the password this entry is for.
    pub guid: String,
}

/// The CREDHIST file: its version, current GUID and entries (newest first), with problems.
#[derive(Clone, Debug, Default)]
pub struct CredHistFile {
    pub version: u32,
    pub current_guid: String,
    pub entries: Vec<CredHistEntry>,
    pub problems: Vec<String>,
}

/// The most entries a CREDHIST file is read for (Windows adds one per password change).
const MAX_CREDHIST_ENTRIES: usize = 4096;

pub fn parse_credhist(data: &[u8]) -> Result<CredHistFile, String> {
    if data.len() < 24 {
        return Err(format!(
            "too short for a CREDHIST file ({} bytes)",
            data.len()
        ));
    }
    let mut file = CredHistFile {
        version: u32::from_le_bytes(data[..4].try_into().unwrap_or_default()),
        current_guid: guid(&data[4..20]),
        ..CredHistFile::default()
    };
    // Entries are read backwards from the end: each is followed by its length (counting the
    // length itself), and a zero length ends the chain after the header.
    let mut end = data.len();
    loop {
        let Some(len_bytes) = end.checked_sub(4).and_then(|s| data.get(s..end)) else {
            file.problems
                .push("the entry chain runs past the start of the file".into());
            break;
        };
        let len = u32::from_le_bytes(len_bytes.try_into().unwrap_or_default()) as usize;
        if len == 0 {
            if end != 24 {
                file.problems.push(format!(
                    "{} bytes before the entries are not understood",
                    end - 4
                ));
            }
            break;
        }
        if file.entries.len() >= MAX_CREDHIST_ENTRIES {
            file.problems.push(format!(
                "only the last {MAX_CREDHIST_ENTRIES} entries are read"
            ));
            break;
        }
        let start = match end.checked_sub(len) {
            Some(s) if len >= 8 && s >= 20 => s,
            _ => {
                file.problems.push(format!(
                    "an entry length ({len}) runs past the start of the file"
                ));
                break;
            }
        };
        match parse_credhist_entry(&data[start..end - 4]) {
            Some(entry) => file.entries.push(entry),
            None => file
                .problems
                .push(format!("the entry at offset {start} is damaged")),
        }
        end = start;
    }
    Ok(file)
}

fn parse_credhist_entry(data: &[u8]) -> Option<CredHistEntry> {
    let mut r = Reader::new(data);
    let version = r.u32()?;
    let hash_alg = r.u32()?;
    let rounds = r.u32()?;
    let sid_len = usize::try_from(r.u32()?).ok()?;
    let cipher_alg = r.u32()?;
    let sha_len = usize::try_from(r.u32()?).ok()?;
    let nt_len = usize::try_from(r.u32()?).ok()?;
    let salt = r.bytes(16)?.to_vec();
    let sid = sid_text(r.bytes(sid_len)?);
    // The hashes are padded to the cipher's block (8 bytes for 3DES, 16 for AES): the entry's
    // length, which frames it, says how far, and a version and the GUID end it.
    let total = sha_len.checked_add(nt_len)?;
    let rest = r.rest();
    let encrypted_len = rest.len().checked_sub(4 + 16)?;
    if encrypted_len < total {
        return None;
    }
    let encrypted = r.bytes(encrypted_len)?.to_vec();
    r.u32()?;
    let guid = guid(r.bytes(16)?);
    Some(CredHistEntry {
        version,
        sid,
        sha_len,
        section: KeySectionData {
            salt,
            rounds,
            hash_alg,
            cipher_alg,
            data: encrypted,
        },
        guid,
    })
}

// --- blobs --------------------------------------------------------------------------------------

/// A DPAPI blob (`DPAPI_BLOB`), borrowing from the bytes it was read from.
pub struct Blob<'a> {
    pub master_key_guid: String,
    pub description: String,
    pub cipher_alg: u32,
    pub hash_alg: u32,
    pub salt: &'a [u8],
    pub hmac2: &'a [u8],
    pub data: &'a [u8],
    pub sign: &'a [u8],
    pub signed: &'a [u8],
}

impl Blob<'_> {
    pub fn parts(&self) -> super::crypto::BlobParts<'_> {
        super::crypto::BlobParts {
            cipher_alg: self.cipher_alg,
            hash_alg: self.hash_alg,
            salt: self.salt,
            hmac_salt: self.hmac2,
            data: self.data,
            sign: self.sign,
            signed: self.signed,
        }
    }
}

/// The DPAPI blob at the start of `data`.
pub fn parse_blob(data: &[u8]) -> Result<Blob<'_>, String> {
    let mut r = Reader::new(data);
    let head = (|| Some((r.u32()?, r.bytes(16)?)))();
    match head {
        Some((1, provider)) if provider == DPAPI_PROVIDER => {}
        Some(_) => return Err("not a DPAPI blob".into()),
        None => return Err("too short for a DPAPI blob".into()),
    }
    let blob = (|| {
        r.u32()?;
        let master_key_guid = guid(r.bytes(16)?);
        r.u32()?;
        let description = utf16_text(r.sized()?);
        let cipher_alg = r.u32()?;
        r.u32()?;
        let salt = r.sized()?;
        r.sized()?;
        let hash_alg = r.u32()?;
        r.u32()?;
        let hmac2 = r.sized()?;
        let data_part = r.sized()?;
        let signed_end = r.pos;
        let sign = r.sized()?;
        Some(Blob {
            master_key_guid,
            description,
            cipher_alg,
            hash_alg,
            salt,
            hmac2,
            data: data_part,
            sign,
            signed: &data[20..signed_end],
        })
    })();
    blob.ok_or_else(|| "the DPAPI blob is cut short or damaged".into())
}

// --- Credential Manager ------------------------------------------------------------------------

/// A Credential Manager file: the blob it holds.
pub fn credential_file_blob(data: &[u8]) -> Result<&[u8], String> {
    let mut r = Reader::new(data);
    let (Some(_version), Some(size), Some(_)) = (r.u32(), r.u32(), r.u32()) else {
        return Err("too short for a credential file".into());
    };
    let rest = r.rest();
    let size = size as usize;
    if size > rest.len() {
        return Err(format!(
            "the credential file is cut short ({size} bytes of blob recorded, {} present)",
            rest.len()
        ));
    }
    Ok(&rest[..size])
}

/// What an opened credential holds.
#[derive(Clone, Debug, Default)]
pub struct Credential {
    pub kind: u32,
    pub flags: u32,
    pub last_written: u64,
    pub persist: u32,
    pub target: String,
    pub target_alias: String,
    pub comment: String,
    pub user_name: String,
    pub secret: Vec<u8>,
    pub attributes: Vec<String>,
    pub problems: Vec<String>,
}

/// The most attributes read from one credential (Windows allows 64).
const MAX_ATTRIBUTES: u32 = 256;

/// The decrypted `CREDENTIAL` structure of a Credential Manager file.
pub fn parse_credential(data: &[u8]) -> Result<Credential, String> {
    let mut r = Reader::new(data);
    let head = (|| {
        r.u32()?;
        r.u32()?;
        r.u32()?;
        let kind = r.u32()?;
        let flags = r.u32()?;
        let last_written = r.u64()?;
        r.u32()?;
        let persist = r.u32()?;
        let attributes = r.u32()?;
        r.u64()?;
        Some((kind, flags, last_written, persist, attributes))
    })();
    let Some((kind, flags, last_written, persist, attribute_count)) = head else {
        return Err("the decrypted credential is too short".into());
    };
    let mut cred = Credential {
        kind,
        flags,
        last_written,
        persist,
        ..Credential::default()
    };
    let strings = (|| {
        let target = utf16_text(r.sized()?);
        let alias = utf16_text(r.sized()?);
        let comment = utf16_text(r.sized()?);
        r.sized()?;
        let user = utf16_text(r.sized()?);
        let secret = r.sized()?.to_vec();
        Some((target, alias, comment, user, secret))
    })();
    match strings {
        Some((target, alias, comment, user, secret)) => {
            cred.target = target;
            cred.target_alias = alias;
            cred.comment = comment;
            cred.user_name = user;
            cred.secret = secret;
        }
        None => {
            cred.problems
                .push("the decrypted credential is cut short".into());
            return Ok(cred);
        }
    }
    if attribute_count > MAX_ATTRIBUTES {
        cred.problems
            .push(format!("{attribute_count} attributes recorded; none read"));
        return Ok(cred);
    }
    for _ in 0..attribute_count {
        let attribute = (|| {
            r.u32()?;
            let keyword = utf16_text(r.sized()?);
            r.sized()?;
            Some(keyword)
        })();
        match attribute {
            Some(keyword) => cred.attributes.push(keyword),
            None => {
                cred.problems.push("the attributes are cut short".into());
                break;
            }
        }
    }
    Ok(cred)
}

/// The name of a credential type (`CRED_TYPE_*`).
pub fn credential_type(kind: u32) -> String {
    match kind {
        1 => "Generic".into(),
        2 => "Domain password".into(),
        3 => "Domain certificate".into(),
        4 => "Domain visible password".into(),
        5 => "Generic certificate".into(),
        6 => "Domain extended".into(),
        other => other.to_string(),
    }
}

/// The name of a credential persistence (`CRED_PERSIST_*`).
pub fn credential_persist(persist: u32) -> String {
    match persist {
        1 => "Session".into(),
        2 => "Local machine".into(),
        3 => "Enterprise".into(),
        other => other.to_string(),
    }
}

// --- vaults -------------------------------------------------------------------------------------

/// A vault policy (`Policy.vpol`): the vault's name and the blob that holds its keys.
pub struct VaultPolicy<'a> {
    pub name: String,
    pub blob: &'a [u8],
}

pub fn parse_vault_policy(data: &[u8]) -> Result<VaultPolicy<'_>, String> {
    let mut r = Reader::new(data);
    let policy = (|| {
        r.u32()?;
        r.bytes(16)?;
        let name = utf16_text(r.sized()?);
        r.bytes(12)?;
        r.u32()?;
        r.bytes(32)?;
        let blob = r.sized()?;
        Some(VaultPolicy { name, blob })
    })();
    policy.ok_or_else(|| "the vault policy is cut short or damaged".into())
}

/// The two AES keys of a decrypted vault policy: AES-128 for the lookup attributes, AES-256 for
/// the secrets.
pub fn parse_vault_keys(data: &[u8]) -> Option<(Vec<u8>, Vec<u8>)> {
    let mut r = Reader::new(data);
    let mut keys = Vec::new();
    for _ in 0..2 {
        let wrap = r.sized()?;
        let mut w = Reader::new(wrap);
        w.u32()?;
        w.u32()?;
        let blob = w.rest();
        let key = match blob.get(..4) {
            // BCRYPT_KEY_DATA_BLOB_HEADER: magic, version, key length, key
            Some(b"KDBM") => {
                let mut k = Reader::new(blob);
                k.bytes(8)?;
                k.sized()?.to_vec()
            }
            // Windows 7: a length, then the KSSM magic, two unknown values, the key's length in
            // bits and in bytes, then the key
            _ if blob.get(4..8) == Some(b"KSSM") => {
                let mut k = Reader::new(blob);
                k.bytes(20)?;
                k.sized()?.to_vec()
            }
            _ => return None,
        };
        keys.push(key);
    }
    let key2 = keys.pop()?;
    let key1 = keys.pop()?;
    (key1.len() == 16 && key2.len() == 32).then_some((key1, key2))
}

/// One attribute of a vault credential: its identifier, IV when encrypted with one, and data.
pub struct VaultAttribute<'a> {
    pub id: u32,
    pub iv: Option<&'a [u8]>,
    pub data: &'a [u8],
}

/// A vault credential (`*.vcrd`).
pub struct VaultCredential<'a> {
    pub schema: String,
    pub last_written: u64,
    pub friendly_name: String,
    pub attributes: Vec<VaultAttribute<'a>>,
    pub problems: Vec<String>,
}

/// The most attributes read from one vault credential.
const MAX_VAULT_ATTRIBUTES: usize = 256;

pub fn parse_vault_credential(data: &[u8]) -> Result<VaultCredential<'_>, String> {
    let mut r = Reader::new(data);
    let head = (|| {
        let schema = guid(r.bytes(16)?);
        r.u32()?;
        let last_written = r.u64()?;
        r.u32()?;
        r.u32()?;
        let friendly_name = utf16_text(r.sized()?);
        let map = r.sized()?;
        Some((schema, last_written, friendly_name, map))
    })();
    let Some((schema, last_written, friendly_name, map)) = head else {
        return Err("the vault credential is cut short or damaged".into());
    };
    let mut out = VaultCredential {
        schema,
        last_written,
        friendly_name,
        attributes: Vec::new(),
        problems: Vec::new(),
    };
    let entries: Vec<(u32, usize)> = map
        .as_chunks::<12>()
        .0
        .iter()
        .take(MAX_VAULT_ATTRIBUTES)
        .map(|e| {
            (
                u32::from_le_bytes([e[0], e[1], e[2], e[3]]),
                u32::from_le_bytes([e[4], e[5], e[6], e[7]]) as usize,
            )
        })
        .collect();
    if map.len() / 12 > MAX_VAULT_ATTRIBUTES {
        out.problems.push(format!(
            "only the first {MAX_VAULT_ATTRIBUTES} attributes are read"
        ));
    }
    for (i, &(id, offset)) in entries.iter().enumerate() {
        // An attribute runs to the next one, the last one to the end of the file.
        let end = entries.get(i + 1).map_or(data.len(), |next| next.1);
        let Some(bytes) = data.get(offset..end.max(offset).min(data.len())) else {
            out.problems
                .push(format!("attribute {id} points past the end of the file"));
            continue;
        };
        match parse_vault_attribute(id, bytes) {
            Some(Some(attribute)) => out.attributes.push(attribute),
            Some(None) => {}
            None => out.problems.push(format!("attribute {id} is damaged")),
        }
    }
    Ok(out)
}

/// `Some(None)` for an attribute without data.
fn parse_vault_attribute(id: u32, bytes: &[u8]) -> Option<Option<VaultAttribute<'_>>> {
    if bytes.len() <= 20 {
        return Some(None);
    }
    let mut r = Reader::new(bytes);
    r.bytes(16)?;
    if bytes.get(16..22) == Some(&[0; 6]) {
        r.bytes(6)?;
    }
    if id >= 100 {
        r.u32()?;
    }
    let size = r.u32()? as usize;
    let iv_present = r.u8()? != 0;
    if iv_present {
        let iv = r.sized()?;
        let data = r.bytes(size.checked_sub(iv.len() + 5)?)?;
        Some(Some(VaultAttribute {
            id,
            iv: Some(iv),
            data,
        }))
    } else {
        let data = r.bytes(size.checked_sub(1)?)?;
        Some(Some(VaultAttribute { id, iv: None, data }))
    }
}

/// The elements of a decrypted vault credential, by identifier (1 resource, 2 identity,
/// 3 authenticator for the standard schemas).
pub fn parse_vault_elements(data: &[u8]) -> Option<Vec<(u32, Vec<u8>)>> {
    let mut r = Reader::new(data);
    r.u32()?;
    let count = r.u32()?;
    r.u32()?;
    if count > 64 {
        return None;
    }
    let mut out = Vec::new();
    for _ in 0..count {
        let id = r.u32()?;
        out.push((id, r.sized()?.to_vec()));
    }
    Some(out)
}

/// The name a vault schema file (`<GUID>.vsch`) gives.
pub fn parse_vault_schema(data: &[u8]) -> Option<String> {
    let mut r = Reader::new(data);
    r.u32()?;
    r.bytes(16)?;
    r.u32()?;
    r.u32()?;
    Some(utf16_text(r.sized()?)).filter(|n| !n.is_empty())
}

/// Names of the vault schemas Windows ships, for vaults without their `.vsch` file.
pub fn known_schema(guid: &str) -> Option<&'static str> {
    Some(match guid.to_ascii_lowercase().as_str() {
        "3ccd5499-87a8-4b10-a215-608888dd3b55" => "Windows Web Password Credential",
        "154e23d0-c644-4e6f-8ce6-5069272f999f" => "Windows Credential Picker Protector",
        "e69d7838-91b5-4fc9-89d5-230d4d4cc2bc" => "Windows Domain Certificate Credential",
        "3e0e35be-1b77-43e7-b873-aed901b6275b" => "Windows Domain Password Credential",
        "3c886ff3-2669-4aa2-a8fb-3f6759a77548" => "Windows Extended Credential",
        _ => return None,
    })
}

// --- PVK ----------------------------------------------------------------------------------------

/// The RSA private key of an unencrypted PVK file (a `PRIVATEKEYBLOB` after the PVK header), as
/// domain backup keys are exported.
pub fn parse_pvk(data: &[u8]) -> Result<RsaKey, String> {
    let mut r = Reader::new(data);
    let header = (|| Some([r.u32()?, r.u32()?, r.u32()?, r.u32()?, r.u32()?, r.u32()?]))();
    let Some([magic, _version, _spec, encrypt_type, salt_len, pvk_len]) = header else {
        return Err("too short for a PVK file".into());
    };
    if magic != 0xb0b5_f11e {
        return Err("not a PVK file".into());
    }
    if encrypt_type != 0 {
        return Err("the PVK file is password protected, which is not supported".into());
    }
    let blob = r
        .bytes(salt_len as usize)
        .and_then(|_| r.bytes(pvk_len as usize))
        .ok_or("the PVK file is cut short")?;
    let mut b = Reader::new(blob);
    let key = (|| {
        let kind = b.u8()?;
        b.bytes(7)?;
        let magic = b.bytes(4)?;
        let bits = usize::try_from(b.u32()?).ok()?;
        b.u32()?;
        if kind != 7 || magic != b"RSA2" || bits == 0 || bits % 16 != 0 || bits > 16384 {
            return None;
        }
        let n = b.bytes(bits / 8)?;
        // the two primes, their exponents and the coefficient
        b.bytes(bits / 16 * 5)?;
        let d = b.bytes(bits / 8)?;
        Some(RsaKey {
            n: BigUint::from_bytes_le(n),
            d: BigUint::from_bytes_le(d),
            len: bits / 8,
        })
    })();
    key.ok_or_else(|| "the PVK file holds no RSA private key".into())
}

/// The master key in a decrypted domain key secret (`DPAPI_DOMAIN_RSA_MASTER_KEY`).
pub fn domain_master_key(data: &[u8]) -> Option<Vec<u8>> {
    let mut r = Reader::new(data);
    let len = r.u32()? as usize;
    r.u32()?;
    let key = r.bytes(len)?;
    (len == 64).then(|| key.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guids_and_sids() {
        let g = [
            0x2a, 0x43, 0x2d, 0x99, 0x2a, 0xb9, 0x07, 0x4d, 0xa6, 0x32, 0x2d, 0xc2, 0x61, 0x7e,
            0x7d, 0x6f,
        ];
        assert_eq!(guid(&g), "992d432a-b92a-4d07-a632-2dc2617e7d6f");
        assert!(is_guid("992d432a-b92a-4d07-a632-2dc2617e7d6f"));
        assert!(!is_guid("992d432a-b92a-4d07-a632-2dc2617e7d6"));
        let sid = [1, 2, 0, 0, 0, 0, 0, 5, 32, 0, 0, 0, 0x20, 2, 0, 0];
        assert_eq!(sid_text(&sid).as_deref(), Some("S-1-5-32-544"));
        assert_eq!(sid_text(&sid[..15]), None);
        assert_eq!(utf16_text(&[0x41, 0, 0x42, 0, 0, 0]), "AB");
    }

    /// A CREDHIST file with one entry whose encrypted hashes take `data_len` bytes.
    fn credhist_with(cipher_alg: u32, data_len: usize) -> Vec<u8> {
        let sid = [1u8, 1, 0, 0, 0, 0, 0, 5, 18, 0, 0, 0];
        let mut entry = Vec::new();
        for value in [1u32, 0x8004, 4000, 12, cipher_alg, 20, 20] {
            entry.extend(value.to_le_bytes());
        }
        entry.extend([0x11; 16]);
        entry.extend(sid);
        entry.extend(vec![0x22; data_len]);
        entry.extend(1u32.to_le_bytes());
        entry.extend([0x33; 16]);
        let len = u32::try_from(entry.len() + 4).unwrap();
        entry.extend(len.to_le_bytes());
        let mut file = 1u32.to_le_bytes().to_vec();
        file.extend([0x44; 16]);
        file.extend(0u32.to_le_bytes());
        file.extend(entry);
        file
    }

    #[test]
    fn credhist_entries_are_framed_by_their_length() {
        // The 40 bytes of hashes padded to 8 bytes (3DES, Windows Vista) and to 16 (AES).
        for (cipher_alg, data_len) in [(0x6603, 40), (0x6610, 48)] {
            let file = parse_credhist(&credhist_with(cipher_alg, data_len)).unwrap();
            assert!(file.problems.is_empty(), "{:?}", file.problems);
            assert_eq!(file.entries.len(), 1);
            let entry = &file.entries[0];
            assert_eq!(entry.section.data.len(), data_len);
            assert_eq!(entry.sid.as_deref(), Some("S-1-5-18"));
            assert_eq!(entry.guid, "33333333-3333-3333-3333-333333333333");
        }
        // Fewer bytes than the hashes take: damaged.
        let file = parse_credhist(&credhist_with(0x6603, 32)).unwrap();
        assert!(file.entries.is_empty());
        assert!(!file.problems.is_empty());
    }

    #[test]
    fn damaged_input_is_reported_not_panicked() {
        for len in 0..200 {
            let data = vec![0xffu8; len];
            let _ = parse_master_key_file(&data);
            let _ = parse_credhist(&data);
            let _ = parse_blob(&data);
            let _ = credential_file_blob(&data);
            let _ = parse_credential(&data);
            let _ = parse_vault_policy(&data);
            let _ = parse_vault_keys(&data);
            let _ = parse_vault_credential(&data);
            let _ = parse_vault_elements(&data);
            let _ = parse_vault_schema(&data);
            let _ = parse_pvk(&data);
            let _ = domain_master_key(&data);
            let zeros = vec![0u8; len];
            let _ = parse_master_key_file(&zeros);
            let _ = parse_credhist(&zeros);
            let _ = parse_vault_credential(&zeros);
        }
        assert!(parse_preferred(&[0; 23]).is_err());
    }
}
