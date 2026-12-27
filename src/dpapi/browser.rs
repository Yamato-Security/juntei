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

//! Chromium's `Local State`: `os_crypt.encrypted_key` (the key of saved passwords and cookies,
//! protected with the user's DPAPI key) and `os_crypt.app_bound_encrypted_key` (Chrome 127 and
//! later: protected with SYSTEM's DPAPI key, then the user's, then a browser-specific step).

use serde_json::Value;

/// The keys of a `Local State` file, each a DPAPI blob without its prefix (or why not).
#[derive(Debug, Default)]
pub struct LocalState {
    pub encrypted_key: Option<Result<Vec<u8>, String>>,
    pub app_bound_key: Option<Result<Vec<u8>, String>>,
}

fn key_blob(value: &Value, prefix: &[u8]) -> Result<Vec<u8>, String> {
    use base64::Engine;
    let text = value.as_str().ok_or("not a string")?;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(text.trim())
        .map_err(|_| "not base64".to_owned())?;
    bytes
        .strip_prefix(prefix)
        .map(<[u8]>::to_vec)
        .ok_or_else(|| format!("does not start with {}", String::from_utf8_lossy(prefix)))
}

/// The DPAPI-protected keys in a `Local State` file; `Err` when it is not JSON.
pub fn parse(data: &[u8]) -> Result<LocalState, String> {
    let data = data.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(data);
    let json: Value =
        serde_json::from_slice(data).map_err(|e| format!("not a Local State file: {e}"))?;
    let os_crypt = &json["os_crypt"];
    Ok(LocalState {
        encrypted_key: os_crypt.get("encrypted_key").map(|v| key_blob(v, b"DPAPI")),
        app_bound_key: os_crypt
            .get("app_bound_encrypted_key")
            .map(|v| key_blob(v, b"APPB")),
    })
}

/// The key inside an opened app-bound blob: a length-prefixed header (the browser's folder,
/// checked by the elevation service), then the length-prefixed content.
pub fn app_bound_content(clear: &[u8]) -> Option<&[u8]> {
    let mut r = super::formats::Reader::new(clear);
    r.sized()?;
    r.sized()
}

/// What Chrome's elevation service added to the key, by the first byte of the content
/// (Chromium and the other browsers store the 32-byte key as it is).
pub enum AppBound {
    Key(Vec<u8>),
    /// A flag this version can't undo offline, and why.
    Unsupported(u8, &'static str),
    /// The flag's step was done but its check failed.
    Failed(u8),
}

/// Google Chrome's published keys for flags 1 (AES-256-GCM) and 2 (ChaCha20-Poly1305).
const FLAG1_KEY: [u8; 32] = [
    0xb3, 0x1c, 0x6e, 0x24, 0x1a, 0xc8, 0x46, 0x72, 0x8d, 0xa9, 0xc1, 0xfa, 0xc4, 0x93, 0x66, 0x51,
    0xcf, 0xfb, 0x94, 0x4d, 0x14, 0x3a, 0xb8, 0x16, 0x27, 0x6b, 0xcc, 0x6d, 0xa0, 0x28, 0x47, 0x87,
];
const FLAG2_KEY: [u8; 32] = [
    0xe9, 0x8f, 0x37, 0xd7, 0xf4, 0xe1, 0xfa, 0x43, 0x3d, 0x19, 0x30, 0x4d, 0xc2, 0x25, 0x80, 0x42,
    0x09, 0x0e, 0x2d, 0x1d, 0x7e, 0xea, 0x76, 0x70, 0xd4, 0x1f, 0x73, 0x8d, 0x08, 0x72, 0x96, 0x60,
];

pub fn app_bound_key(content: &[u8]) -> AppBound {
    if content.len() == 32 {
        return AppBound::Key(content.to_vec());
    }
    let Some((&flag, rest)) = content.split_first() else {
        return AppBound::Unsupported(0, "the content is empty");
    };
    match flag {
        1 | 2 if rest.len() == 12 + 32 + 16 => {
            let (iv, sealed) = rest.split_at(12);
            let key = if flag == 1 {
                super::crypto::aes256_gcm_decrypt(&FLAG1_KEY, iv, sealed)
            } else {
                super::crypto::chacha20_poly1305_decrypt(&FLAG2_KEY, iv, sealed)
            };
            match key {
                Some(key) => AppBound::Key(key),
                None => AppBound::Failed(flag),
            }
        }
        1 | 2 => AppBound::Unsupported(flag, "the content is not 61 bytes"),
        3 => AppBound::Unsupported(
            3,
            "the key is encrypted with a key held by the computer's CNG key storage provider, which Juntei can't read offline",
        ),
        _ => AppBound::Unsupported(flag, "an unknown flag"),
    }
}

/// The browser a `Local State` file belongs to, from the folders above it.
pub fn browser_of(parts: &[String]) -> String {
    let lower: Vec<String> = parts.iter().map(|p| p.to_ascii_lowercase()).collect();
    let n = lower.len();
    let above = |i: usize| lower.get(n.wrapping_sub(i)).map(String::as_str);
    let named = |i: usize| parts.get(n.wrapping_sub(i)).cloned().unwrap_or_default();
    match (above(4), above(3), above(2)) {
        (Some("google"), Some("chrome"), Some("user data")) => "Chrome".into(),
        (Some("google"), Some("chrome beta"), Some("user data")) => "Chrome Beta".into(),
        (Some("google"), Some("chrome dev"), Some("user data")) => "Chrome Dev".into(),
        (Some("google"), Some("chrome sxs"), Some("user data")) => "Chrome Canary".into(),
        (Some("microsoft"), Some("edge"), Some("user data")) => "Edge".into(),
        (Some("microsoft"), Some("edge beta"), Some("user data")) => "Edge Beta".into(),
        (Some("microsoft"), Some("edge dev"), Some("user data")) => "Edge Dev".into(),
        (Some("microsoft"), Some("edge sxs"), Some("user data")) => "Edge Canary".into(),
        (Some("bravesoftware"), Some("brave-browser"), Some("user data")) => "Brave".into(),
        (_, Some("vivaldi"), Some("user data")) => "Vivaldi".into(),
        (_, Some("chromium"), Some("user data")) => "Chromium".into(),
        (_, Some("opera software"), Some("opera stable")) => "Opera".into(),
        (_, Some("opera software"), Some("opera gx stable")) => "Opera GX".into(),
        // another Chromium browser, or an app built on Chromium (Electron)
        (_, Some(_), Some("user data")) => named(3),
        (_, _, Some(_)) => named(2),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parts(path: &str) -> Vec<String> {
        path.split('/').map(str::to_owned).collect()
    }

    #[test]
    fn browsers_by_path() {
        assert_eq!(
            browser_of(&parts(
                "Users/a/AppData/Local/Google/Chrome/User Data/Local State"
            )),
            "Chrome"
        );
        assert_eq!(
            browser_of(&parts(
                "Users/a/AppData/Local/Microsoft/Edge/User Data/Local State"
            )),
            "Edge"
        );
        assert_eq!(
            browser_of(&parts(
                "Users/a/AppData/Local/BraveSoftware/Brave-Browser/User Data/Local State"
            )),
            "Brave"
        );
        assert_eq!(
            browser_of(&parts(
                "Users/a/AppData/Roaming/Opera Software/Opera Stable/Local State"
            )),
            "Opera"
        );
        assert_eq!(
            browser_of(&parts("Users/a/AppData/Roaming/SomeApp/Local State")),
            "SomeApp"
        );
        assert_eq!(browser_of(&parts("Local State")), "");
    }

    #[test]
    fn local_state_keys() {
        let ls = br#"{"os_crypt":{"encrypted_key":"RFBBUEkBAgM=","app_bound_encrypted_key":"QVBQQgQF"}}"#;
        let parsed = parse(ls).unwrap();
        assert_eq!(parsed.encrypted_key.unwrap().unwrap(), vec![1, 2, 3]);
        assert_eq!(parsed.app_bound_key.unwrap().unwrap(), vec![4, 5]);
        let none = parse(br#"{"browser":{}}"#).unwrap();
        assert!(none.encrypted_key.is_none() && none.app_bound_key.is_none());
        assert!(parse(b"{").is_err());
        let bad = parse(br#"{"os_crypt":{"encrypted_key":"QUJD"}}"#).unwrap();
        assert!(bad.encrypted_key.unwrap().is_err());
    }

    #[test]
    fn app_bound_flags() {
        let mut clear = Vec::new();
        clear.extend(4u32.to_le_bytes());
        clear.extend(b"head");
        clear.extend(32u32.to_le_bytes());
        clear.extend([7u8; 32]);
        let content = app_bound_content(&clear).unwrap();
        assert!(matches!(app_bound_key(content), AppBound::Key(k) if k == [7u8; 32]));
        assert!(matches!(
            app_bound_key(&[3; 93]),
            AppBound::Unsupported(3, _)
        ));
        assert!(matches!(app_bound_key(&[1; 61]), AppBound::Failed(1)));
        assert!(matches!(
            app_bound_key(&[9; 5]),
            AppBound::Unsupported(9, _)
        ));
        assert!(app_bound_content(&[1, 0]).is_none());
    }
}
