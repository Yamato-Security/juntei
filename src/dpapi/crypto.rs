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

//! The cryptography of DPAPI and of the keys it protects: Microsoft's PBKDF2 variant, the
//! password-derived user keys, master key and blob decryption, the LSA's AES decryption of
//! `DPAPI_SYSTEM`, RSA PKCS#1 v1.5 for the domain backup key and the AEAD ciphers of Chromium's
//! app-bound keys. Every function returns `None` instead of failing on bad input, and nothing here
//! prints or keeps a key.

use aes::cipher::{Block, BlockCipherDecrypt, KeyInit};
use aes::{Aes128, Aes192, Aes256};
use des::TdesEde3;
use hmac::{Hmac, Mac};
use md4::Md4;
use num_bigint::BigUint;
use sha1::{Digest, Sha1};
use sha2::{Sha256, Sha384, Sha512};

/// CryptoAPI algorithm identifiers (`ALG_ID`) DPAPI writes.
pub const CALG_3DES: u32 = 0x6603;
pub const CALG_AES_128: u32 = 0x660e;
pub const CALG_AES_192: u32 = 0x660f;
pub const CALG_AES_256: u32 = 0x6610;
pub const CALG_SHA1: u32 = 0x8004;
pub const CALG_HMAC: u32 = 0x8009;
pub const CALG_SHA_256: u32 = 0x800c;
pub const CALG_SHA_384: u32 = 0x800d;
pub const CALG_SHA_512: u32 = 0x800e;

/// The name of an algorithm identifier, or its value in hexadecimal.
pub fn alg_name(id: u32) -> String {
    match id {
        CALG_3DES => "3DES".into(),
        CALG_AES_128 => "AES-128".into(),
        CALG_AES_192 => "AES-192".into(),
        CALG_AES_256 => "AES-256".into(),
        CALG_SHA1 => "SHA-1".into(),
        CALG_HMAC => "HMAC (SHA-1)".into(),
        CALG_SHA_256 => "SHA-256".into(),
        CALG_SHA_384 => "SHA-384".into(),
        CALG_SHA_512 => "SHA-512".into(),
        other => format!("0x{other:04x}"),
    }
}

/// The hash functions DPAPI uses for PBKDF2, HMAC and session keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HashAlg {
    Sha1,
    Sha256,
    Sha384,
    Sha512,
}

impl HashAlg {
    /// `CALG_HMAC` stands for HMAC over SHA-1.
    pub fn from_alg_id(id: u32) -> Option<Self> {
        match id {
            CALG_SHA1 | CALG_HMAC => Some(Self::Sha1),
            CALG_SHA_256 => Some(Self::Sha256),
            CALG_SHA_384 => Some(Self::Sha384),
            CALG_SHA_512 => Some(Self::Sha512),
            _ => None,
        }
    }

    pub fn output_len(self) -> usize {
        match self {
            Self::Sha1 => 20,
            Self::Sha256 => 32,
            Self::Sha384 => 48,
            Self::Sha512 => 64,
        }
    }

    pub fn block_len(self) -> usize {
        match self {
            Self::Sha1 | Self::Sha256 => 64,
            Self::Sha384 | Self::Sha512 => 128,
        }
    }

    pub fn hash(self, parts: &[&[u8]]) -> Vec<u8> {
        fn run<D: Digest>(parts: &[&[u8]]) -> Vec<u8> {
            let mut d = D::new();
            for part in parts {
                d.update(part);
            }
            d.finalize().to_vec()
        }
        match self {
            Self::Sha1 => run::<Sha1>(parts),
            Self::Sha256 => run::<Sha256>(parts),
            Self::Sha384 => run::<Sha384>(parts),
            Self::Sha512 => run::<Sha512>(parts),
        }
    }

    pub fn hmac(self, key: &[u8], parts: &[&[u8]]) -> Vec<u8> {
        match self {
            Self::Sha1 => hmac_of::<Hmac<Sha1>>(key, parts),
            Self::Sha256 => hmac_of::<Hmac<Sha256>>(key, parts),
            Self::Sha384 => hmac_of::<Hmac<Sha384>>(key, parts),
            Self::Sha512 => hmac_of::<Hmac<Sha512>>(key, parts),
        }
    }
}

fn hmac_of<M: Mac + KeyInit>(key: &[u8], parts: &[&[u8]]) -> Vec<u8> {
    // HMAC takes a key of any length
    let Ok(mut mac) = <M as KeyInit>::new_from_slice(key) else {
        return Vec::new();
    };
    for part in parts {
        mac.update(part);
    }
    mac.finalize().into_bytes().to_vec()
}

/// The block ciphers of master keys and blobs, all used in CBC mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CipherAlg {
    TripleDes,
    Aes128,
    Aes192,
    Aes256,
}

impl CipherAlg {
    pub fn from_alg_id(id: u32) -> Option<Self> {
        match id {
            CALG_3DES => Some(Self::TripleDes),
            CALG_AES_128 => Some(Self::Aes128),
            CALG_AES_192 => Some(Self::Aes192),
            CALG_AES_256 => Some(Self::Aes256),
            _ => None,
        }
    }

    pub fn key_len(self) -> usize {
        match self {
            Self::TripleDes | Self::Aes192 => 24,
            Self::Aes128 => 16,
            Self::Aes256 => 32,
        }
    }

    pub fn block_len(self) -> usize {
        match self {
            Self::TripleDes => 8,
            _ => 16,
        }
    }

    /// CBC decryption of whole blocks; `None` for a key, IV or length that doesn't fit.
    pub fn cbc_decrypt(self, key: &[u8], iv: &[u8], data: &[u8]) -> Option<Vec<u8>> {
        match self {
            Self::TripleDes => cbc_decrypt::<TdesEde3>(key, iv, data),
            Self::Aes128 => cbc_decrypt::<Aes128>(key, iv, data),
            Self::Aes192 => cbc_decrypt::<Aes192>(key, iv, data),
            Self::Aes256 => cbc_decrypt::<Aes256>(key, iv, data),
        }
    }
}

fn cbc_decrypt<C: BlockCipherDecrypt + KeyInit>(
    key: &[u8],
    iv: &[u8],
    data: &[u8],
) -> Option<Vec<u8>> {
    let cipher = C::new_from_slice(key).ok()?;
    let size = C::block_size();
    if iv.len() != size || !data.len().is_multiple_of(size) {
        return None;
    }
    let mut out = Vec::with_capacity(data.len());
    let mut previous = iv;
    for chunk in data.chunks_exact(size) {
        let mut block = Block::<C>::try_from(chunk).ok()?;
        cipher.decrypt_block(&mut block);
        out.extend(block.iter().zip(previous).map(|(a, b)| a ^ b));
        previous = chunk;
    }
    Some(out)
}

/// `data` without its PKCS#7 padding, when the padding is valid for blocks of `block` bytes.
pub fn unpad(mut data: Vec<u8>, block: usize) -> Option<Vec<u8>> {
    let n = usize::from(*data.last()?);
    if n == 0
        || n > block
        || n > data.len()
        || !data[data.len() - n..].iter().all(|&b| usize::from(b) == n)
    {
        return None;
    }
    data.truncate(data.len() - n);
    Some(data)
}

/// PBKDF2 as DPAPI computes it for master keys and CREDHIST entries: each round's HMAC is
/// taken over the running XOR of the earlier rounds rather than over the previous round's output
/// (impacket and dpapick do the same).
pub fn pbkdf2_dpapi(
    hash: HashAlg,
    password: &[u8],
    salt: &[u8],
    rounds: u32,
    len: usize,
) -> Vec<u8> {
    fn run<M: Mac + KeyInit + Clone>(
        password: &[u8],
        salt: &[u8],
        rounds: u32,
        len: usize,
    ) -> Vec<u8> {
        let Ok(keyed) = <M as KeyInit>::new_from_slice(password) else {
            return Vec::new();
        };
        let mut out = Vec::with_capacity(len);
        let mut block = 1u32;
        while out.len() < len {
            let mut mac = keyed.clone();
            mac.update(salt);
            mac.update(&block.to_be_bytes());
            let mut derived = mac.finalize().into_bytes().to_vec();
            for _ in 1..rounds {
                let mut mac = keyed.clone();
                mac.update(&derived);
                let actual = mac.finalize().into_bytes();
                for (d, a) in derived.iter_mut().zip(actual.iter()) {
                    *d ^= a;
                }
            }
            out.extend_from_slice(&derived);
            block = block.wrapping_add(1);
        }
        out.truncate(len);
        out
    }
    match hash {
        HashAlg::Sha1 => run::<Hmac<Sha1>>(password, salt, rounds, len),
        HashAlg::Sha256 => run::<Hmac<Sha256>>(password, salt, rounds, len),
        HashAlg::Sha384 => run::<Hmac<Sha384>>(password, salt, rounds, len),
        HashAlg::Sha512 => run::<Hmac<Sha512>>(password, salt, rounds, len),
    }
}

/// Standard PBKDF2 over HMAC-SHA-256 (RFC 8018), one output block.
fn pbkdf2_sha256(password: &[u8], salt: &[u8], rounds: u32) -> [u8; 32] {
    let mut out = [0u8; 32];
    let Ok(keyed) = <Hmac<Sha256> as KeyInit>::new_from_slice(password) else {
        return out;
    };
    let mut mac = keyed.clone();
    mac.update(salt);
    mac.update(&1u32.to_be_bytes());
    let mut u = mac.finalize().into_bytes();
    out.copy_from_slice(&u);
    for _ in 1..rounds {
        let mut mac = keyed.clone();
        mac.update(&u);
        u = mac.finalize().into_bytes();
        for (o, b) in out.iter_mut().zip(u.iter()) {
            *o ^= b;
        }
    }
    out
}

/// UTF-16LE bytes of `text`.
pub fn utf16le(text: &str) -> Vec<u8> {
    text.encode_utf16().flat_map(u16::to_le_bytes).collect()
}

pub fn sha1(data: &[u8]) -> [u8; 20] {
    Sha1::digest(data).into()
}

/// The NT hash of a password: MD4 of its UTF-16LE bytes.
pub fn nt_hash(password: &str) -> [u8; 16] {
    Md4::digest(utf16le(password)).into()
}

/// The key that opens a user's master keys, from a hash of the password (SHA-1 of the password
/// for local accounts, the NT hash for domain accounts): HMAC-SHA-1 keyed with the hash over the
/// user's SID and a NUL, in UTF-16LE.
pub fn user_key(password_hash: &[u8], sid: &str) -> Vec<u8> {
    HashAlg::Sha1.hmac(password_hash, &[&utf16le(&format!("{sid}\0"))])
}

/// The key of newer Windows versions for domain accounts (Windows 10 1607 and later, and members
/// of Protected Users): the NT hash through PBKDF2-HMAC-SHA-256 (10,000 rounds, then one more,
/// salted with the SID), then HMAC-SHA-1 over the SID as in [`user_key`].
pub fn protected_user_key(nt: &[u8], sid: &str) -> Vec<u8> {
    let salt = utf16le(sid);
    let first = pbkdf2_sha256(nt, &salt, 10_000);
    let second = pbkdf2_sha256(&first, &salt, 1);
    user_key(&second[..16], sid)
}

/// The fields of a master key section ([MS-DPAPI] `MASTERKEY`).
pub struct KeySection<'a> {
    pub salt: &'a [u8],
    pub rounds: u32,
    pub hash_alg: u32,
    pub cipher_alg: u32,
    pub data: &'a [u8],
}

/// The 64-byte master key a section holds, when `prekey` opens it: the section's own HMAC must
/// match. `None` for a wrong key or a section that can't be decrypted.
pub fn decrypt_key_section(section: &KeySection, prekey: &[u8]) -> Option<Vec<u8>> {
    let hash = HashAlg::from_alg_id(section.hash_alg)?;
    let cipher = CipherAlg::from_alg_id(section.cipher_alg)?;
    let (k, b) = (cipher.key_len(), cipher.block_len());
    let derived = pbkdf2_dpapi(hash, prekey, section.salt, section.rounds, k + b);
    let clear = cipher.cbc_decrypt(&derived[..k], &derived[k..k + b], section.data)?;
    let h = hash.output_len();
    if clear.len() < 16 + h + 64 {
        return None;
    }
    let key = &clear[clear.len() - 64..];
    let hmac_key = hash.hmac(prekey, &[&clear[..16]]);
    let expected = hash.hmac(&hmac_key, &[key]);
    (expected == clear[16..16 + h]).then(|| key.to_vec())
}

/// The two hashes of an older password a CREDHIST entry holds (SHA-1 of the password and the NT
/// hash), when `prekey` opens it. The bytes after them must be zero, as Windows writes them.
pub fn decrypt_credhist(
    section: &KeySection,
    sha_len: usize,
    prekey: &[u8],
) -> Option<([u8; 20], [u8; 16])> {
    let hash = HashAlg::from_alg_id(section.hash_alg)?;
    let cipher = CipherAlg::from_alg_id(section.cipher_alg)?;
    let (k, b) = (cipher.key_len(), cipher.block_len());
    let derived = pbkdf2_dpapi(hash, prekey, section.salt, section.rounds, k + b);
    let clear = cipher.cbc_decrypt(&derived[..k], &derived[k..k + b], section.data)?;
    if sha_len != 20 || clear.len() < 36 || clear[36..].iter().any(|&b| b != 0) {
        return None;
    }
    Some((clear[..20].try_into().ok()?, clear[20..36].try_into().ok()?))
}

/// CryptDeriveKey: a session key expanded with the ipad and opad constants when the cipher needs
/// more bytes than the hash gives.
fn derive_key(hash: HashAlg, cipher: CipherAlg, session: &[u8]) -> Vec<u8> {
    let mut h = session.to_vec();
    if h.len() > hash.block_len() {
        h = hash.hmac(&h, &[]);
    }
    if h.len() >= cipher.key_len() {
        return h;
    }
    h.resize(hash.block_len(), 0);
    let ipad: Vec<u8> = h.iter().map(|b| b ^ 0x36).collect();
    let opad: Vec<u8> = h.iter().map(|b| b ^ 0x5c).collect();
    [hash.hash(&[&ipad]), hash.hash(&[&opad])].concat()
}

/// The fields of a DPAPI blob needed to open it.
pub struct BlobParts<'a> {
    pub cipher_alg: u32,
    pub hash_alg: u32,
    pub salt: &'a [u8],
    pub hmac_salt: &'a [u8],
    pub data: &'a [u8],
    pub sign: &'a [u8],
    /// The bytes the signature covers: from the master key version to the signature's length.
    pub signed: &'a [u8],
}

/// Why a blob didn't open with its master key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlobError {
    /// The algorithms are not ones DPAPI uses.
    Unsupported,
    /// The signature doesn't match: the blob is damaged, or the key given is wrong.
    Signature,
    /// The signature matches but the data doesn't decrypt.
    Data,
}

/// The data of a DPAPI blob, opened with its master key (64 bytes, or the key's SHA-1 digest).
/// No optional entropy: the artifacts read here don't use one.
pub fn decrypt_blob(blob: &BlobParts, master_key: &[u8]) -> Result<Vec<u8>, BlobError> {
    let hash = HashAlg::from_alg_id(blob.hash_alg).ok_or(BlobError::Unsupported)?;
    let cipher = CipherAlg::from_alg_id(blob.cipher_alg).ok_or(BlobError::Unsupported)?;
    let key_hash = if master_key.len() == 20 {
        master_key.to_vec()
    } else {
        sha1(master_key).to_vec()
    };
    // The signature, as Windows 7 and later compute it (HMAC over the second salt and the signed
    // bytes), or as Windows XP did (the inner HMAC step left unfinished).
    let modern = hash.hmac(&key_hash, &[blob.hmac_salt, blob.signed]);
    let signed = modern == blob.sign || {
        let mut padded = key_hash.clone();
        padded.resize(hash.block_len().max(padded.len()), 0);
        let ipad: Vec<u8> = padded
            .iter()
            .take(hash.block_len())
            .map(|b| b ^ 0x36)
            .collect();
        let opad: Vec<u8> = padded
            .iter()
            .take(hash.block_len())
            .map(|b| b ^ 0x5c)
            .collect();
        let inner = hash.hash(&[&ipad, blob.hmac_salt]);
        hash.hash(&[&opad, &inner, blob.signed]) == blob.sign
    };
    if !signed {
        return Err(BlobError::Signature);
    }
    let session = hash.hmac(&key_hash, &[blob.salt]);
    let key = derive_key(hash, cipher, &session);
    let iv = vec![0u8; cipher.block_len()];
    let clear = cipher
        .cbc_decrypt(
            key.get(..cipher.key_len()).ok_or(BlobError::Data)?,
            &iv,
            blob.data,
        )
        .ok_or(BlobError::Data)?;
    unpad(clear, cipher.block_len()).ok_or(BlobError::Data)
}

/// LSA secrets (Windows Vista and later): SHA-256 over the key and 1,000 copies of the first 32
/// bytes of the data, then AES-256 over the rest, each 16-byte block on its own.
pub fn lsa_decrypt(key: &[u8], data: &[u8]) -> Option<Vec<u8>> {
    let salt = data.get(..32)?;
    let mut sha = Sha256::new();
    sha.update(key);
    for _ in 0..1000 {
        sha.update(salt);
    }
    let aes_key = sha.finalize();
    let cipher = Aes256::new_from_slice(&aes_key).ok()?;
    let mut out = Vec::with_capacity(data.len() - 32);
    for chunk in data[32..].chunks(16) {
        let mut buf = [0u8; 16];
        buf[..chunk.len()].copy_from_slice(chunk);
        let mut block = Block::<Aes256>::from(buf);
        cipher.decrypt_block(&mut block);
        out.extend_from_slice(&block);
    }
    Some(out)
}

/// An RSA private key: the modulus and private exponent.
pub struct RsaKey {
    pub n: BigUint,
    pub d: BigUint,
    /// The modulus's length in bytes.
    pub len: usize,
}

/// RSA decryption with PKCS#1 v1.5 padding (block type 2) of a big-endian ciphertext. Timing
/// doesn't matter here: the key and the data are evidence on the analyst's own computer.
pub fn rsa_decrypt(key: &RsaKey, ciphertext: &[u8]) -> Option<Vec<u8>> {
    if ciphertext.len() != key.len || key.len < 11 {
        return None;
    }
    let c = BigUint::from_bytes_be(ciphertext);
    if c >= key.n {
        return None;
    }
    let m = c.modpow(&key.d, &key.n).to_bytes_be();
    if m.len() > key.len {
        return None;
    }
    let mut em = vec![0u8; key.len - m.len()];
    em.extend_from_slice(&m);
    if em[0] != 0 || em[1] != 2 {
        return None;
    }
    let end = em[2..].iter().position(|&b| b == 0)? + 2;
    // at least eight bytes of random padding
    (end >= 10).then(|| em[end + 1..].to_vec())
}

/// AES-256-GCM decryption with a 16-byte tag after the ciphertext; `None` when the tag fails.
pub fn aes256_gcm_decrypt(key: &[u8], iv: &[u8], data_and_tag: &[u8]) -> Option<Vec<u8>> {
    use aes_gcm::aead::AeadInOut;
    use aes_gcm::{Aes256Gcm, Nonce, Tag};
    let cipher = Aes256Gcm::new_from_slice(key).ok()?;
    let split = data_and_tag.len().checked_sub(16)?;
    let mut buffer = data_and_tag[..split].to_vec();
    let nonce = Nonce::try_from(iv).ok()?;
    let tag = Tag::try_from(&data_and_tag[split..]).ok()?;
    cipher
        .decrypt_inout_detached(&nonce, &[], buffer.as_mut_slice().into(), &tag)
        .ok()?;
    Some(buffer)
}

/// ChaCha20-Poly1305 decryption with a 16-byte tag after the ciphertext.
pub fn chacha20_poly1305_decrypt(key: &[u8], iv: &[u8], data_and_tag: &[u8]) -> Option<Vec<u8>> {
    use chacha20poly1305::aead::AeadInOut;
    use chacha20poly1305::{ChaCha20Poly1305, Nonce, Tag};
    let cipher = ChaCha20Poly1305::new_from_slice(key).ok()?;
    let split = data_and_tag.len().checked_sub(16)?;
    let mut buffer = data_and_tag[..split].to_vec();
    let nonce = Nonce::try_from(iv).ok()?;
    let tag = Tag::try_from(&data_and_tag[split..]).ok()?;
    cipher
        .decrypt_inout_detached(&nonce, &[], buffer.as_mut_slice().into(), &tag)
        .ok()?;
    Some(buffer)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(s: &str) -> Vec<u8> {
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
            .collect()
    }

    #[test]
    fn hashes_match_published_vectors() {
        // RFC 1320
        assert_eq!(
            Md4::digest(b"abc").to_vec(),
            hex("a448017aaf21d8525fc10ae87aa6729d")
        );
        // the NT hash of "password"
        assert_eq!(
            nt_hash("password").to_vec(),
            hex("8846f7eaee8fb117ad06bdd830b7586c")
        );
        // RFC 4231 test case 2
        assert_eq!(
            HashAlg::Sha512.hmac(b"Jefe", &[b"what do ya want ", b"for nothing?"]),
            hex(
                "164b7a7bfcf819e2e395fbe73b56e0a387bd64222e831fd610270cd7ea2505549758bf75c05a994a6d034f65f8f0e6fdcaeab1a34d4a6b4b636e070a38bce737"
            )
        );
    }

    #[test]
    fn pbkdf2_variants() {
        // RFC 7914 section 11: PBKDF2-HMAC-SHA256, P = "passwd", S = "salt", c = 1
        assert_eq!(
            pbkdf2_sha256(b"passwd", b"salt", 1).to_vec(),
            hex("55ac046e56e3089fec1691c22544b605f94185216dde0465e68b9d57c20dacbc")
        );
        // With one or two rounds the DPAPI variant equals the standard one; with three it
        // doesn't.
        let standard = |rounds: u32| {
            let mut u = HashAlg::Sha1.hmac(b"password", &[b"salt", &1u32.to_be_bytes()]);
            let mut t = u.clone();
            for _ in 1..rounds {
                u = HashAlg::Sha1.hmac(b"password", &[&u]);
                t.iter_mut().zip(&u).for_each(|(a, b)| *a ^= b);
            }
            t
        };
        // RFC 6070 test vector 2 (c = 2)
        assert_eq!(
            pbkdf2_dpapi(HashAlg::Sha1, b"password", b"salt", 2, 20),
            hex("ea6c014dc72d6f8ccd1ed92ace1d41f0d8de8957")
        );
        assert_eq!(
            pbkdf2_dpapi(HashAlg::Sha1, b"password", b"salt", 2, 20),
            standard(2)
        );
        assert_ne!(
            pbkdf2_dpapi(HashAlg::Sha1, b"password", b"salt", 3, 20),
            standard(3)
        );
    }

    #[test]
    fn padding_and_cbc() {
        assert_eq!(unpad(vec![1, 2, 3, 1], 8), Some(vec![1, 2, 3]));
        assert_eq!(unpad(vec![1, 2, 2, 2], 8), Some(vec![1, 2]));
        assert_eq!(unpad(vec![1, 2, 3, 0], 8), None);
        assert_eq!(unpad(vec![1, 2, 3, 9], 8), None);
        assert_eq!(unpad(Vec::new(), 8), None);
        // NIST SP 800-38A F.2.6, CBC-AES256 decryption, first block
        let key = hex("603deb1015ca71be2b73aef0857d77811f352c073b6108d72d9810a30914dff4");
        let iv = hex("000102030405060708090a0b0c0d0e0f");
        let ct = hex("f58c4c04d6e5f1ba779eabfb5f7bfbd6");
        assert_eq!(
            CipherAlg::Aes256.cbc_decrypt(&key, &iv, &ct),
            Some(hex("6bc1bee22e409f96e93d7e117393172a"))
        );
        assert_eq!(CipherAlg::Aes256.cbc_decrypt(&key, &iv, &ct[..15]), None);
        assert_eq!(CipherAlg::Aes256.cbc_decrypt(&key[..5], &iv, &ct), None);
    }

    #[test]
    fn rsa_round_trip() {
        // the Mersenne primes 2^127 - 1 and 2^107 - 1, with e = 65537 and d = e^-1 mod phi
        let n = BigUint::parse_bytes(
            b"3ffffffffffffffffffffffffff7ffff800000000000000000000000001",
            16,
        )
        .unwrap();
        let d = BigUint::parse_bytes(
            b"231e1ce1e31e1ce1e31e1ce1e315555a1e2ce1d31e2ce1d31e2ce1d31e5",
            16,
        )
        .unwrap();
        let e = BigUint::from(65537u32);
        let len = 30;
        let key = RsaKey {
            n: n.clone(),
            d,
            len,
        };
        let mut em = vec![0u8, 2];
        em.extend([0x55u8; 10]);
        em.push(0);
        em.extend(b"0123456789abcdefg");
        assert_eq!(em.len(), len);
        let c = BigUint::from_bytes_be(&em).modpow(&e, &n).to_bytes_be();
        let mut c_full = vec![0u8; len - c.len()];
        c_full.extend(c);
        assert_eq!(rsa_decrypt(&key, &c_full).unwrap(), b"0123456789abcdefg");
        assert_eq!(rsa_decrypt(&key, &c_full[1..]), None);
    }
}
