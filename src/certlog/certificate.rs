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

//! The parts of a certificate, and of the extensions `parse-ese certlog` reports, read with a
//! small DER reader of its own. It accepts what Windows' CryptoAPI writes and reads, which is not
//! always strict DER (an unsorted SET, a serial number over 20 bytes), and keeps a name it
//! can't read as hexadecimal instead of losing the whole extension: a subject alternative name
//! with bytes that aren't ASCII is a reason to look closer, not to stop reading. Everything is
//! bounded by the input: lengths are checked against the bytes left, and no element holds more
//! than [`MAX_CHILDREN`] elements.

use chrono::{DateTime, NaiveDate, SecondsFormat, Utc};

/// The most elements one constructed element may hold.
const MAX_CHILDREN: usize = 4096;
/// The longest object identifier read, in bytes.
const MAX_OID_BYTES: usize = 128;

/// `szOID_NT_PRINCIPAL_NAME`: a user principal name in a subject alternative name.
pub(super) const OID_UPN: &str = "1.3.6.1.4.1.311.20.2.3";
/// `szOID_NTDS_OBJECTSID`: the SID in the `szOID_NTDS_CA_SECURITY_EXT` extension.
const OID_SID_NAME: &str = "1.3.6.1.4.1.311.25.2.1";
/// `szOID_NTDS_REPLICATION`: the directory object GUID of a domain controller's certificate.
const OID_OBJECT_GUID: &str = "1.3.6.1.4.1.311.25.1";
/// The URL form of a SID in a subject alternative name (strong certificate mapping).
pub(super) const SID_URL_PREFIX: &str = "tag:microsoft.com,2022-09-14:sid:";

/// One DER element: its identifier octet and its contents.
#[derive(Clone, Copy, Debug)]
pub(super) struct Element<'a> {
    pub tag: u8,
    pub body: &'a [u8],
}

/// The element at the start of `data`, and the bytes after it.
pub(super) fn element(data: &[u8]) -> Result<(Element<'_>, &[u8]), String> {
    let (&tag, rest) = data
        .split_first()
        .ok_or_else(|| "an element is missing".to_string())?;
    if tag & 0x1f == 0x1f {
        return Err(format!("tag 0x{tag:02x} has a tag number above 30"));
    }
    let (&first, rest) = rest
        .split_first()
        .ok_or_else(|| "an element has no length".to_string())?;
    let (length, rest) = if first < 0x80 {
        (usize::from(first), rest)
    } else {
        let count = usize::from(first & 0x7f);
        if count == 0 {
            return Err("an element has an indefinite length".into());
        }
        if count > 4 || rest.len() < count {
            return Err(format!("an element has a {count}-byte length"));
        }
        let length = rest[..count]
            .iter()
            .fold(0usize, |length, byte| (length << 8) | usize::from(*byte));
        (length, &rest[count..])
    };
    if length > rest.len() {
        return Err(format!(
            "an element of {length} bytes has only {} bytes left",
            rest.len()
        ));
    }
    Ok((
        Element {
            tag,
            body: &rest[..length],
        },
        &rest[length..],
    ))
}

/// The one element `data` holds, of type `tag`.
pub(super) fn only<'a>(data: &'a [u8], tag: u8, what: &str) -> Result<Element<'a>, String> {
    let (found, rest) = element(data)?;
    if found.tag != tag {
        return Err(format!(
            "{what} has tag 0x{:02x}, not 0x{tag:02x}",
            found.tag
        ));
    }
    if !rest.is_empty() {
        return Err(format!("{what} is followed by {} more bytes", rest.len()));
    }
    Ok(found)
}

/// The elements a constructed element's contents hold, in order.
pub(super) fn children(body: &[u8]) -> Result<Vec<Element<'_>>, String> {
    let mut found = Vec::new();
    let mut rest = body;
    while !rest.is_empty() {
        if found.len() == MAX_CHILDREN {
            return Err(format!(
                "an element holds more than {MAX_CHILDREN} elements"
            ));
        }
        let (next, after) = element(rest)?;
        found.push(next);
        rest = after;
    }
    Ok(found)
}

/// An object identifier's dotted text, from the contents of its element.
pub(super) fn oid(body: &[u8]) -> Result<String, String> {
    if body.is_empty() || body.len() > MAX_OID_BYTES {
        return Err(format!("an object identifier of {} bytes", body.len()));
    }
    let mut arcs = Vec::new();
    let mut value: u64 = 0;
    for byte in body {
        value = value
            .checked_mul(128)
            .map(|v| v | u64::from(byte & 0x7f))
            .ok_or_else(|| "an object identifier arc is too large".to_string())?;
        if byte & 0x80 == 0 {
            arcs.push(value);
            value = 0;
        }
    }
    if body.last().is_some_and(|byte| byte & 0x80 != 0) {
        return Err("an object identifier ends inside an arc".into());
    }
    let first = arcs[0];
    let (x, y) = match first {
        0..40 => (0, first),
        40..80 => (1, first - 40),
        _ => (2, first - 80),
    };
    let mut text = format!("{x}.{y}");
    for arc in &arcs[1..] {
        text.push('.');
        text.push_str(&arc.to_string());
    }
    Ok(text)
}

fn oid_element(element: Element<'_>, what: &str) -> Result<String, String> {
    if element.tag != 0x06 {
        return Err(format!(
            "{what} has tag 0x{:02x}, not an object identifier",
            element.tag
        ));
    }
    oid(element.body)
}

/// The text of a string element, or `None` for another type. Bytes that don't decode become
/// U+FFFD.
pub(super) fn string(element: Element<'_>) -> Option<String> {
    let body = element.body;
    Some(match element.tag {
        // UTF8String, NumericString, PrintableString, IA5String, VisibleString
        0x0c | 0x12 | 0x13 | 0x16 | 0x1a => String::from_utf8_lossy(body).into_owned(),
        // TeletexString: read as Latin-1, as CryptoAPI does
        0x14 => body.iter().map(|&b| char::from(b)).collect(),
        // BMPString: UTF-16BE
        0x1e => {
            let units: Vec<u16> = body
                .chunks(2)
                .map(|pair| u16::from_be_bytes([pair[0], *pair.get(1).unwrap_or(&0)]))
                .collect();
            String::from_utf16_lossy(&units)
        }
        // UniversalString: UTF-32BE
        0x1c => body
            .chunks(4)
            .map(|quad| {
                let mut bytes = [0u8; 4];
                bytes[..quad.len()].copy_from_slice(quad);
                char::from_u32(u32::from_be_bytes(bytes)).unwrap_or('\u{fffd}')
            })
            .collect(),
        _ => return None,
    })
}

/// The short names CryptoAPI writes for the attributes of a name (`CertNameToStr`).
const NAME_ATTRIBUTES: &[(&str, &str)] = &[
    ("2.5.4.3", "CN"),
    ("2.5.4.4", "SN"),
    ("2.5.4.5", "SERIALNUMBER"),
    ("2.5.4.6", "C"),
    ("2.5.4.7", "L"),
    ("2.5.4.8", "S"),
    ("2.5.4.9", "STREET"),
    ("2.5.4.10", "O"),
    ("2.5.4.11", "OU"),
    ("2.5.4.12", "T"),
    ("2.5.4.42", "G"),
    ("2.5.4.43", "I"),
    ("1.2.840.113549.1.9.1", "E"),
    ("0.9.2342.19200300.100.1.25", "DC"),
];

/// An element's encoding as lowercase hexadecimal: its tag, its length in the definite form and
/// its body.
fn encoding(element: &Element<'_>) -> String {
    let length = element.body.len();
    let mut head = vec![element.tag];
    if length < 0x80 {
        head.push(length as u8);
    } else {
        let bytes = length.to_be_bytes();
        let used = &bytes[bytes.iter().take_while(|b| **b == 0).count()..];
        head.push(0x80 | used.len() as u8);
        head.extend_from_slice(used);
    }
    format!(
        "{}{}",
        crate::util::hex_lower(&head),
        crate::util::hex_lower(element.body)
    )
}

/// A name as AD CS writes it in its `$DistinguishedName` columns: the most specific part first,
/// `, ` between the parts and ` + ` inside a multi-valued part, a value with a special character
/// in double quotes. An attribute without a short name keeps its object identifier; a value that
/// isn't a string is `#` and the hexadecimal of its element.
pub(super) fn name(body: &[u8]) -> Result<String, String> {
    let mut parts = Vec::new();
    for rdn in children(body)? {
        if rdn.tag != 0x31 {
            return Err(format!("a name part has tag 0x{:02x}, not a SET", rdn.tag));
        }
        let mut values = Vec::new();
        for pair in children(rdn.body)? {
            let fields = children(pair.body)?;
            let [kind, value] = fields[..] else {
                return Err("a name attribute is not a type and a value".into());
            };
            let kind = oid_element(kind, "a name attribute's type")?;
            let short = NAME_ATTRIBUTES
                .iter()
                .find(|(oid, _)| *oid == kind)
                .map_or(kind.as_str(), |(_, short)| short);
            // A value that is not a string is written as `#` and its encoding (RFC 4514).
            let text = string(value)
                .map_or_else(|| format!("#{}", encoding(&value)), |text| quoted(&text));
            values.push(format!("{short}={text}"));
        }
        parts.push(values.join(" + "));
    }
    parts.reverse();
    Ok(parts.join(", "))
}

fn quoted(value: &str) -> String {
    let special = value.is_empty()
        || value.starts_with(' ')
        || value.ends_with(' ')
        || value.contains([',', '+', '=', '"', '<', '>', '#', ';', '\n', '\r']);
    if special {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

/// An X.509 time (UTCTime or GeneralizedTime) as RFC 3339 UTC.
pub(super) fn time(element: Element<'_>) -> Result<String, String> {
    let text =
        std::str::from_utf8(element.body).map_err(|_| "a time that isn't ASCII".to_string())?;
    let (digits, century) = match element.tag {
        0x17 => (text, true),
        0x18 => (text, false),
        tag => return Err(format!("a time has tag 0x{tag:02x}")),
    };
    let bad = || format!("an unreadable time {text:?}");
    let digits = digits.strip_suffix('Z').ok_or_else(bad)?;
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    if !whole.bytes().all(|b| b.is_ascii_digit()) || !fraction.bytes().all(|b| b.is_ascii_digit()) {
        return Err(bad());
    }
    let number = |range: std::ops::Range<usize>| -> Result<u32, String> {
        whole
            .get(range)
            .and_then(|s| s.parse().ok())
            .ok_or_else(bad)
    };
    let (year, at) = if century {
        let short = number(0..2)?;
        (
            if short < 50 {
                2000 + short
            } else {
                1900 + short
            },
            2,
        )
    } else {
        (number(0..4)?, 4)
    };
    let expected = at + 10;
    if whole.len() != expected && whole.len() != expected - 2 {
        return Err(bad());
    }
    let second = if whole.len() == expected {
        number(at + 8..at + 10)?
    } else {
        0
    };
    let nanos = if fraction.is_empty() {
        0
    } else {
        let mut digits: String = fraction.chars().take(9).collect();
        while digits.len() < 9 {
            digits.push('0');
        }
        digits.parse().map_err(|_| bad())?
    };
    let year = i32::try_from(year).map_err(|_| bad())?;
    let at_time = NaiveDate::from_ymd_opt(year, number(at..at + 2)?, number(at + 2..at + 4)?)
        .and_then(|date| {
            date.and_hms_nano_opt(
                number(at + 4..at + 6).ok()?,
                number(at + 6..at + 8).ok()?,
                second,
                nanos,
            )
        })
        .ok_or_else(bad)?;
    Ok(DateTime::<Utc>::from_naive_utc_and_offset(at_time, Utc)
        .to_rfc3339_opts(SecondsFormat::AutoSi, true))
}

/// What `parse-ese certlog` reports from an issued certificate.
#[derive(Debug, Default)]
pub(super) struct Certificate {
    /// Lowercase hexadecimal, without the leading zero bytes of the integer, an even number of
    /// digits.
    pub serial: String,
    pub issuer: String,
    pub subject: String,
    pub not_before: String,
    pub not_after: String,
    /// The object identifier of the public key's algorithm.
    pub key_algorithm: String,
    pub extensions: Vec<Extension>,
}

/// An extension: its object identifier and its value's bytes.
#[derive(Debug, Clone)]
pub(super) struct Extension {
    pub oid: String,
    pub value: Vec<u8>,
}

/// The same serial format for certificates and CRL entries.
pub(super) fn serial_number(mut bytes: &[u8]) -> String {
    while bytes.len() > 1 && bytes[0] == 0 {
        bytes = &bytes[1..];
    }
    crate::util::hex_lower(bytes)
}

/// Read a certificate.
pub(super) fn certificate(der: &[u8]) -> Result<Certificate, String> {
    let (outer, _) = element(der)?;
    if outer.tag != 0x30 {
        return Err(format!("tag 0x{:02x}, not a certificate", outer.tag));
    }
    let parts = children(outer.body)?;
    let tbs = parts
        .first()
        .filter(|tbs| tbs.tag == 0x30)
        .ok_or_else(|| "no to-be-signed part".to_string())?;
    let fields = children(tbs.body)?;
    let mut fields = fields.iter().copied().peekable();
    if fields.peek().is_some_and(|field| field.tag == 0xa0) {
        fields.next();
    }
    let mut next = |what: &str, tag: u8| -> Result<Element<'_>, String> {
        let field = fields
            .next()
            .ok_or_else(|| format!("the certificate has no {what}"))?;
        if field.tag != tag {
            return Err(format!(
                "the certificate's {what} has tag 0x{:02x}",
                field.tag
            ));
        }
        Ok(field)
    };
    let serial = next("serial number", 0x02)?;
    next("signature algorithm", 0x30)?;
    let issuer = next("issuer", 0x30)?;
    let validity = next("validity", 0x30)?;
    let subject = next("subject", 0x30)?;
    let key = next("public key", 0x30)?;
    let mut extensions = Vec::new();
    for field in fields {
        if field.tag != 0xa3 {
            // The issuer's and subject's unique identifiers.
            continue;
        }
        let list = only(field.body, 0x30, "the extensions")?;
        for extension in children(list.body)? {
            let parts = children(extension.body)?;
            let oid = oid_element(
                *parts.first().ok_or("an empty extension")?,
                "an extension's identifier",
            )?;
            let value = parts
                .last()
                .filter(|part| part.tag == 0x04)
                .ok_or_else(|| format!("extension {oid} has no value"))?;
            extensions.push(Extension {
                oid,
                value: value.body.to_vec(),
            });
        }
    }
    let times = children(validity.body)?;
    let [not_before, not_after] = times[..] else {
        return Err("the validity is not two times".into());
    };
    let algorithm = children(key.body)?
        .first()
        .filter(|algorithm| algorithm.tag == 0x30)
        .map(|algorithm| children(algorithm.body))
        .transpose()?
        .and_then(|fields| fields.first().copied())
        .map(|field| oid_element(field, "the public key's algorithm"))
        .transpose()?
        .unwrap_or_default();
    Ok(Certificate {
        serial: serial_number(serial.body),
        issuer: name(issuer.body)?,
        subject: name(subject.body)?,
        not_before: time(not_before)?,
        not_after: time(not_after)?,
        key_algorithm: algorithm,
        extensions,
    })
}

/// The names of a `GeneralNames` value (a subject alternative name, or the SID extension).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(super) struct Names {
    pub upn: Vec<String>,
    pub dns: Vec<String>,
    pub email: Vec<String>,
    pub url: Vec<String>,
    /// The SIDs of the `szOID_NTDS_CA_SECURITY_EXT` form (an other name holding the SID).
    pub sid: Vec<String>,
    /// The other kinds of name, as `kind=value`.
    pub other: Vec<String>,
}

impl Names {
    /// The SIDs of the URLs of the strong mapping form (`tag:microsoft.com,2022-09-14:sid:<SID>`).
    pub fn url_sids(&self) -> Vec<String> {
        self.url.iter().filter_map(|url| url_sid(url)).collect()
    }
}

/// The SID of a URL of the strong mapping form.
pub(super) fn url_sid(url: &str) -> Option<String> {
    let rest = url.get(..SID_URL_PREFIX.len())?;
    rest.eq_ignore_ascii_case(SID_URL_PREFIX)
        .then(|| url[SID_URL_PREFIX.len()..].to_string())
        .filter(|sid| !sid.is_empty())
}

/// Read a `GeneralNames` value.
pub(super) fn general_names(value: &[u8]) -> Result<Names, String> {
    let list = only(value, 0x30, "the names")?;
    let mut names = Names::default();
    let lossy = |body: &[u8]| String::from_utf8_lossy(body).into_owned();
    for item in children(list.body)? {
        match item.tag {
            0xa0 => {
                let parts = children(item.body)?;
                let kind = oid_element(
                    *parts.first().ok_or("an empty other name")?,
                    "an other name's type",
                )?;
                // [0] EXPLICIT: the value's own element inside.
                let inner = parts
                    .get(1)
                    .filter(|part| part.tag == 0xa0)
                    .map(|part| element(part.body).map(|(inner, _)| inner))
                    .transpose()?;
                match (kind.as_str(), inner) {
                    (OID_UPN, Some(inner)) if string(inner).is_some() => {
                        names.upn.extend(string(inner));
                    }
                    (OID_SID_NAME, Some(inner)) if inner.tag == 0x04 || string(inner).is_some() => {
                        names.sid.push(lossy(inner.body));
                    }
                    (OID_OBJECT_GUID, Some(inner))
                        if inner.tag == 0x04 && inner.body.len() == 16 =>
                    {
                        names.other.push(format!("GUID={}", guid(inner.body)));
                    }
                    (_, Some(inner)) => names.other.push(format!(
                        "{kind}={}",
                        string(inner).unwrap_or_else(|| format!(
                            "#{:02x}{}",
                            inner.tag,
                            crate::util::hex_lower(inner.body)
                        ))
                    )),
                    (_, None) => names.other.push(format!("{kind}=")),
                }
            }
            0x81 => names.email.push(lossy(item.body)),
            0x82 => names.dns.push(lossy(item.body)),
            0x86 => names.url.push(lossy(item.body)),
            0xa4 => {
                let (inner, _) = element(item.body)?;
                names.other.push(format!("DirName={}", name(inner.body)?));
            }
            0x87 => names.other.push(format!("IP={}", ip(item.body))),
            0x88 => names.other.push(format!("RID={}", oid(item.body)?)),
            tag => names.other.push(format!(
                "[{}]=#{}",
                tag & 0x1f,
                crate::util::hex_lower(item.body)
            )),
        }
    }
    Ok(names)
}

/// A GUID in the registry form, from its 16 bytes as Windows stores them (the first three fields
/// little-endian).
fn guid(bytes: &[u8]) -> String {
    format!(
        "{{{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{}}}",
        bytes[3],
        bytes[2],
        bytes[1],
        bytes[0],
        bytes[5],
        bytes[4],
        bytes[7],
        bytes[6],
        bytes[8],
        bytes[9],
        crate::util::hex_lower(&bytes[10..16])
    )
}

fn ip(bytes: &[u8]) -> String {
    match bytes.len() {
        4 => std::net::Ipv4Addr::new(bytes[0], bytes[1], bytes[2], bytes[3]).to_string(),
        16 => {
            let mut octets = [0u8; 16];
            octets.copy_from_slice(bytes);
            std::net::Ipv6Addr::from(octets).to_string()
        }
        _ => format!("#{}", crate::util::hex_lower(bytes)),
    }
}

/// The object identifiers of an enhanced key usage value (a SEQUENCE OF OBJECT IDENTIFIER).
pub(super) fn key_usages(value: &[u8]) -> Result<Vec<String>, String> {
    let list = only(value, 0x30, "the key usages")?;
    children(list.body)?
        .into_iter()
        .map(|item| oid_element(item, "a key usage"))
        .collect()
}

/// The policy identifiers of an application policies value (a SEQUENCE OF PolicyInformation,
/// each a SEQUENCE starting with the policy's object identifier).
pub(super) fn policies(value: &[u8]) -> Result<Vec<String>, String> {
    let list = only(value, 0x30, "the policies")?;
    children(list.body)?
        .into_iter()
        .map(|item| {
            let fields = children(item.body)?;
            oid_element(
                *fields.first().ok_or("an empty policy")?,
                "a policy identifier",
            )
        })
        .collect()
}

/// The template object identifier of a `szOID_CERTIFICATE_TEMPLATE` value (the template's object
/// identifier, then its major and minor version).
pub(super) fn template_oid(value: &[u8]) -> Result<String, String> {
    let fields = only(value, 0x30, "the template")?;
    let fields = children(fields.body)?;
    oid_element(
        *fields.first().ok_or("an empty template")?,
        "the template's identifier",
    )
}

/// The template name of a `szOID_ENROLL_CERTTYPE_EXTENSION` value (a version 1 template's name,
/// a BMPString).
pub(super) fn template_name(value: &[u8]) -> Result<String, String> {
    let (found, _) = element(value)?;
    string(found).ok_or_else(|| format!("a template name has tag 0x{:02x}", found.tag))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tlv(tag: u8, body: &[u8]) -> Vec<u8> {
        let mut out = vec![tag];
        if body.len() < 0x80 {
            out.push(body.len() as u8);
        } else {
            out.push(0x82);
            out.extend_from_slice(&(body.len() as u16).to_be_bytes());
        }
        out.extend_from_slice(body);
        out
    }

    fn oid_der(text: &str) -> Vec<u8> {
        let parts: Vec<u64> = text.split('.').map(|a| a.parse().unwrap()).collect();
        let mut arcs = vec![parts[0] * 40 + parts[1]];
        arcs.extend(&parts[2..]);
        let mut body = Vec::new();
        for arc in &arcs {
            let mut chunk = vec![(arc & 0x7f) as u8];
            let mut rest = arc >> 7;
            while rest > 0 {
                chunk.push(0x80 | (rest & 0x7f) as u8);
                rest >>= 7;
            }
            chunk.reverse();
            body.extend(chunk);
        }
        tlv(0x06, &body)
    }

    #[test]
    fn long_template_oids_are_read() {
        // Longer than the 39 bytes some readers accept.
        let text =
            "1.3.6.1.4.1.311.21.8.13867898.6539817.8538020.4610985.11842637.142.72148663.68840058";
        let der = oid_der(text);
        assert!(der.len() > 39);
        assert_eq!(oid(&der[2..]).unwrap(), text);
        assert_eq!(oid(&oid_der("2.999.3")[2..]).unwrap(), "2.999.3");
    }

    #[test]
    fn bad_oids_are_refused() {
        assert!(oid(&[]).is_err());
        assert!(oid(&[0x2b, 0x86]).is_err());
        assert!(oid(&[0xff; 20]).is_err());
    }

    #[test]
    fn lengths_beyond_the_data_are_refused() {
        assert!(element(&[0x30, 0x05, 0x01]).is_err());
        assert!(element(&[0x30, 0x84, 0xff, 0xff, 0xff, 0xff]).is_err());
        assert!(element(&[0x30, 0x80, 0x00, 0x00]).is_err());
        assert!(element(&[0x1f, 0x01, 0x00]).is_err());
        assert!(element(&[]).is_err());
    }

    #[test]
    fn names_are_written_as_ad_cs_writes_them() {
        let attribute = |oid: &str, tag: u8, value: &[u8]| {
            tlv(0x31, &tlv(0x30, &[oid_der(oid), tlv(tag, value)].concat()))
        };
        let name_der = tlv(
            0x30,
            &[
                attribute("0.9.2342.19200300.100.1.25", 0x16, b"test"),
                attribute("0.9.2342.19200300.100.1.25", 0x16, b"example"),
                attribute("2.5.4.11", 0x0c, b"Staff, Tokyo"),
                attribute("2.5.4.3", 0x1e, &[0, b'a', 0, b'n']),
                attribute("2.5.4.99", 0x02, &[1]),
            ]
            .concat(),
        );
        assert_eq!(
            name(&name_der[2..]).unwrap(),
            "2.5.4.99=#020101, CN=an, OU=\"Staff, Tokyo\", DC=example, DC=test"
        );
    }

    #[test]
    fn times_are_utc() {
        let utc = |text: &[u8]| {
            time(Element {
                tag: 0x17,
                body: text,
            })
        };
        let general = |text: &[u8]| {
            time(Element {
                tag: 0x18,
                body: text,
            })
        };
        assert_eq!(utc(b"261102085000Z").unwrap(), "2026-11-02T08:50:00Z");
        assert_eq!(utc(b"491231235959Z").unwrap(), "2049-12-31T23:59:59Z");
        assert_eq!(utc(b"500101000000Z").unwrap(), "1950-01-01T00:00:00Z");
        assert_eq!(
            general(b"20501231235959.5Z").unwrap(),
            "2050-12-31T23:59:59.500Z"
        );
        assert!(utc(b"261302085000Z").is_err());
        assert!(utc(b"2611020850+0900").is_err());
        assert!(general(b"2050").is_err());
    }

    #[test]
    fn subject_alternative_names_keep_every_kind() {
        let other =
            |oid: &str, inner: Vec<u8>| tlv(0xa0, &[oid_der(oid), tlv(0xa0, &inner)].concat());
        let value = tlv(
            0x30,
            &[
                other(OID_UPN, tlv(0x0c, b"administrator@example.test")),
                other(
                    OID_OBJECT_GUID,
                    tlv(
                        0x04,
                        &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16],
                    ),
                ),
                tlv(0x82, b"host01.example.test"),
                tlv(0x82, &[b'h', 0xff]),
                tlv(0x81, b"analyst@example.test"),
                tlv(0x86, b"tag:microsoft.com,2022-09-14:sid:S-1-5-21-1-2-3-500"),
                tlv(0x87, &[192, 0, 2, 7]),
            ]
            .concat(),
        );
        let names = general_names(&value).unwrap();
        assert_eq!(names.upn, ["administrator@example.test"]);
        assert_eq!(names.dns, ["host01.example.test", "h\u{fffd}"]);
        assert_eq!(names.email, ["analyst@example.test"]);
        assert_eq!(names.url_sids(), ["S-1-5-21-1-2-3-500"]);
        assert_eq!(
            names.other,
            [
                "GUID={04030201-0605-0807-090a-0b0c0d0e0f10}",
                "IP=192.0.2.7"
            ]
        );
        let sid = tlv(
            0x30,
            &other(OID_SID_NAME, tlv(0x04, b"S-1-5-21-1-2-3-1105")),
        );
        assert_eq!(general_names(&sid).unwrap().sid, ["S-1-5-21-1-2-3-1105"]);
        assert!(general_names(&value[..value.len() - 1]).is_err());
    }

    #[test]
    fn deep_or_wide_input_is_bounded() {
        let mut many = Vec::new();
        for _ in 0..=MAX_CHILDREN {
            many.extend_from_slice(&[0x05, 0x00]);
        }
        assert!(children(&many).is_err());
        assert!(certificate(&[0x30, 0x00]).is_err());
        assert!(certificate(b"not a certificate").is_err());
    }
}
