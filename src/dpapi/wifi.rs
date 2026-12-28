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

//! Wi-Fi profiles (`ProgramData\Microsoft\Wlansvc\Profiles\Interfaces\{GUID}\*.xml`): the
//! network's name and security in clear text, and the key as a DPAPI blob in hexadecimal.

use quick_xml::events::Event;

/// What a WLAN profile says.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct WifiProfile {
    pub name: String,
    pub ssid: String,
    pub authentication: String,
    pub encryption: String,
    pub key_type: String,
    /// `Some(false)` when the key is stored in clear text (an exported profile).
    pub protected: Option<bool>,
    pub key_material: Option<String>,
    pub problems: Vec<String>,
}

/// The deepest element nesting read.
const MAX_DEPTH: usize = 64;

/// The text of a profile file: UTF-8 (a byte order mark allowed) or UTF-16 with one.
pub fn text_of(data: &[u8]) -> Option<String> {
    if let Some(rest) = data.strip_prefix(&[0xff, 0xfe]) {
        let units: Vec<u16> = rest
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes(*c))
            .collect();
        return String::from_utf16(&units).ok();
    }
    let data = data.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(data);
    std::str::from_utf8(data).ok().map(str::to_owned)
}

/// Whether `text` looks like a WLAN profile (for `-f` with another file name).
pub fn is_profile_text(text: &str) -> bool {
    text.trim_start().starts_with('<') && text.contains("<WLANProfile")
}

/// The profile in `text`; `Err` when it is not a WLAN profile.
pub fn parse(text: &str) -> Result<WifiProfile, String> {
    let mut reader = quick_xml::Reader::from_str(text);
    reader.config_mut().expand_empty_elements = true;
    let mut path: Vec<String> = Vec::new();
    let mut profile = WifiProfile::default();
    let mut ssid_hex = String::new();
    let mut root_seen = false;
    let mut value = String::new();
    loop {
        match reader.read_event() {
            Ok(Event::Start(tag)) => {
                let name = tag.local_name().as_ref().to_owned();
                if path.is_empty() {
                    if name != "WLANProfile" {
                        return Err("not a WLAN profile".into());
                    }
                    root_seen = true;
                }
                if path.len() >= MAX_DEPTH {
                    profile.problems.push("the XML nests too deeply".into());
                    break;
                }
                path.push(name);
                value.clear();
            }
            Ok(Event::Text(t)) => value.push_str(t.as_ref()),
            Ok(Event::CData(t)) => value.push_str(t.as_ref()),
            Ok(Event::GeneralRef(r)) => {
                let escaped = format!("&{};", r.as_ref());
                match quick_xml::escape::unescape(&escaped) {
                    Ok(resolved) => value.push_str(&resolved),
                    Err(_) => value.push_str(&escaped),
                }
            }
            Ok(Event::End(_)) => {
                let text = value.trim().to_owned();
                let names: Vec<&str> = path.iter().map(String::as_str).collect();
                match names.as_slice() {
                    ["WLANProfile", "name"] => profile.name = text,
                    [.., "SSIDConfig", "SSID", "name"] if profile.ssid.is_empty() => {
                        profile.ssid = text;
                    }
                    [.., "SSIDConfig", "SSID", "hex"] if ssid_hex.is_empty() => ssid_hex = text,
                    [.., "authEncryption", "authentication"] => profile.authentication = text,
                    [.., "authEncryption", "encryption"] => profile.encryption = text,
                    [.., "sharedKey", "keyType"] => profile.key_type = text,
                    [.., "sharedKey", "protected"] => {
                        profile.protected = Some(!text.eq_ignore_ascii_case("false"));
                    }
                    [.., "sharedKey", "keyMaterial"] => profile.key_material = Some(text),
                    _ => {}
                }
                value.clear();
                path.pop();
            }
            Ok(Event::Eof) => {
                if !path.is_empty() {
                    profile
                        .problems
                        .push(format!("the XML is cut short inside <{}>", path.join("/")));
                }
                break;
            }
            Err(e) => {
                if !root_seen {
                    return Err(format!(
                        "not a WLAN profile: {}",
                        crate::util::xml_error(&e)
                    ));
                }
                profile.problems.push(format!(
                    "the XML is damaged at byte {}: {}",
                    reader.error_position(),
                    crate::util::xml_error(&e)
                ));
                break;
            }
            _ => {}
        }
    }
    if !root_seen {
        return Err("not a WLAN profile".into());
    }
    if profile.ssid.is_empty() && !ssid_hex.is_empty() {
        profile.ssid = super::lsa::decode_hex(&ssid_hex)
            .and_then(|b| String::from_utf8(b).ok())
            .filter(|s| !s.chars().any(char::is_control))
            .unwrap_or(ssid_hex);
    }
    Ok(profile)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_profile() {
        let xml = r#"<?xml version="1.0"?>
<WLANProfile xmlns="http://www.microsoft.com/networking/WLAN/profile/v1">
  <name>Lab &amp; Test</name>
  <SSIDConfig><SSID><hex>4C61622054657374</hex><name>Lab Test</name></SSID></SSIDConfig>
  <MSM><security>
    <authEncryption><authentication>WPA2PSK</authentication><encryption>AES</encryption><useOneX>false</useOneX></authEncryption>
    <sharedKey><keyType>passPhrase</keyType><protected>true</protected><keyMaterial>01000000D08C9DDF</keyMaterial></sharedKey>
  </security></MSM>
</WLANProfile>"#;
        let p = parse(xml).unwrap();
        assert_eq!(p.name, "Lab & Test");
        assert_eq!(p.ssid, "Lab Test");
        assert_eq!(p.authentication, "WPA2PSK");
        assert_eq!(p.encryption, "AES");
        assert_eq!(p.key_type, "passPhrase");
        assert_eq!(p.protected, Some(true));
        assert_eq!(p.key_material.as_deref(), Some("01000000D08C9DDF"));
        assert!(parse("<other/>").is_err());
        assert!(parse("not xml").is_err());
        let cut = parse(&xml[..xml.find("<sharedKey>").unwrap()]).unwrap();
        assert_eq!(cut.ssid, "Lab Test");
        assert_eq!(cut.key_material, None);
        assert_eq!(
            cut.problems,
            ["the XML is cut short inside <WLANProfile/MSM/security>"]
        );
        let mid_tag = parse(&xml[..xml.find("<keyMaterial>").unwrap() + 5]).unwrap();
        assert_eq!(mid_tag.key_type, "passPhrase");
        assert_eq!(mid_tag.problems.len(), 1, "{:?}", mid_tag.problems);
    }
}
