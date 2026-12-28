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

//! `DPAPI_SYSTEM` from a SYSTEM and SECURITY hive pair: the boot key from the class names of
//! four `Lsa` keys in SYSTEM, the LSA key from `Policy\PolEKList` in SECURITY, then the
//! `DPAPI_SYSTEM` secret's current and old values. Windows Vista and later (AES-encrypted LSA
//! secrets). Errors never hold key material.

use super::crypto::lsa_decrypt;
use crate::registry::{Logs, open};
use registry::system::{ControlSets, control_set_name};
use std::path::Path;

/// One `DPAPI_SYSTEM` value: the machine half opens the computer's master keys
/// (`Protect\S-1-5-18`), the user half those of the SYSTEM account (`Protect\S-1-5-18\User`).
#[derive(Clone, PartialEq, Eq)]
pub struct DpapiSystem {
    pub machine: [u8; 20],
    pub user: [u8; 20],
}

impl DpapiSystem {
    /// From 40 bytes (machine key, user key) or the secret's 44 (a version first).
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        let keys = match bytes.len() {
            40 => bytes,
            44 => &bytes[4..],
            _ => return None,
        };
        Some(DpapiSystem {
            machine: keys[..20].try_into().ok()?,
            user: keys[20..].try_into().ok()?,
        })
    }
}

/// The order of the boot key's bytes after the four class names are joined.
const BOOT_KEY_ORDER: [usize; 16] = [8, 5, 4, 2, 11, 9, 13, 3, 0, 6, 1, 12, 14, 10, 15, 7];

/// The boot key of a SYSTEM hive.
fn boot_key(system: &Path) -> Result<[u8; 16], String> {
    let opened = open(system, Logs::NextToIt)?;
    let hive = &opened.hive;
    let set = ControlSets::read(hive)
        .current_or_first()
        .ok_or("the SYSTEM hive has no control set")?;
    let lsa = format!(r"{}\Control\Lsa", control_set_name(set));
    let mut hex = String::new();
    for name in ["JD", "Skew1", "GBG", "Data"] {
        let class = hive
            .key(&format!(r"{lsa}\{name}"))
            .and_then(|k| k.class_name())
            .ok_or_else(|| format!(r"{lsa}\{name} or its class name is missing"))?;
        hex.push_str(class.trim_end_matches('\0'));
    }
    let scrambled = decode_hex(&hex)
        .filter(|b| b.len() == 16)
        .ok_or("the Lsa class names are not the boot key")?;
    let mut key = [0u8; 16];
    for (i, &from) in BOOT_KEY_ORDER.iter().enumerate() {
        key[i] = scrambled[from];
    }
    Ok(key)
}

/// The secret in an LSA_SECRET value (version, key ID, algorithm, flags, then the encrypted
/// LSA_SECRET_BLOB: length, 12 unknown bytes, secret).
fn open_lsa_secret(value: &[u8], key: &[u8]) -> Option<Vec<u8>> {
    let clear = lsa_decrypt(key, value.get(28..)?)?;
    let len = u32::from_le_bytes(clear.get(..4)?.try_into().ok()?) as usize;
    clear.get(16..16usize.checked_add(len)?).map(<[u8]>::to_vec)
}

/// The `DPAPI_SYSTEM` values (current, then old when present) of a hive pair.
pub fn dpapi_system(system: &Path, security: &Path) -> Result<Vec<DpapiSystem>, String> {
    let boot = boot_key(system)?;
    let opened = open(security, Logs::NextToIt)?;
    let hive = &opened.hive;
    let value = |path: &str| -> Option<Vec<u8>> { hive.key(path)?.value("")?.data().ok() };
    let pol = value(r"Policy\PolEKList").ok_or(
        r"Policy\PolEKList is missing (Windows XP and older keep LSA secrets differently)",
    )?;
    let lsa_key = open_lsa_secret(&pol, &boot)
        .and_then(|secret| secret.get(52..84).map(<[u8]>::to_vec))
        .ok_or(
            "the boot key does not open the LSA key: the hives may come from different computers",
        )?;
    let mut out = Vec::new();
    for which in ["CurrVal", "OldVal"] {
        let Some(data) = value(&format!(r"Policy\Secrets\DPAPI_SYSTEM\{which}")) else {
            continue;
        };
        if let Some(found) = open_lsa_secret(&data, &lsa_key)
            .as_deref()
            .and_then(DpapiSystem::from_bytes)
            && !out.contains(&found)
        {
            out.push(found);
        }
    }
    if out.is_empty() {
        return Err(r"Policy\Secrets\DPAPI_SYSTEM is missing or does not open".into());
    }
    Ok(out)
}

/// Bytes from hexadecimal digits (pairs, any case), or `None` for anything else.
pub fn decode_hex(text: &str) -> Option<Vec<u8>> {
    let text = text.as_bytes();
    if !text.len().is_multiple_of(2) {
        return None;
    }
    text.as_chunks::<2>()
        .0
        .iter()
        .map(|pair| {
            let digit = |c: u8| (c as char).to_digit(16);
            Some((digit(pair[0])? * 16 + digit(pair[1])?) as u8)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_and_dpapi_system_lengths() {
        assert_eq!(decode_hex("00ffA0"), Some(vec![0, 0xff, 0xa0]));
        assert_eq!(decode_hex("0"), None);
        assert_eq!(decode_hex("zz"), None);
        let mut bytes = vec![1, 0, 0, 0];
        bytes.extend(1..=40u8);
        let both = DpapiSystem::from_bytes(&bytes).unwrap();
        assert_eq!(both.machine[0], 1);
        assert_eq!(both.user[19], 40);
        assert!(DpapiSystem::from_bytes(&bytes[4..]).is_some());
        assert!(DpapiSystem::from_bytes(&bytes[5..]).is_none());
    }
}
