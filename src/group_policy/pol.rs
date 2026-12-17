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

//! MS-GPREG. PReg embeds binary values between wide delimiters. The value's
//! declared byte count, never a delimiter search, determines where it ends.
use super::{decode, files::Source, invalid};
use registry::ValueType;
use serde_json::json;
use std::io;

struct Cursor<'a>(&'a [u8]);

impl<'a> Cursor<'a> {
    fn take(&mut self, n: usize) -> io::Result<&'a [u8]> {
        let (v, rest) = self
            .0
            .split_at_checked(n)
            .ok_or_else(|| invalid("Truncated Registry.pol entry"))?;
        self.0 = rest;
        Ok(v)
    }

    fn delimiter(&mut self, c: u8) -> io::Result<()> {
        if self.take(2)? != [c, 0] {
            return Err(invalid(format!(
                "Missing '{}' delimiter in Registry.pol",
                char::from(c)
            )));
        }
        Ok(())
    }

    fn dword(&mut self) -> io::Result<u32> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }

    fn string(&mut self) -> io::Result<String> {
        let end = self
            .0
            .as_chunks::<2>()
            .0
            .iter()
            .position(|w| *w == [0, 0])
            .ok_or_else(|| invalid("Unterminated Registry.pol string"))?;
        let bytes = self.take(end * 2 + 2)?;
        encoding_rs::UTF_16LE
            .decode_without_bom_handling_and_without_replacement(&bytes[..end * 2])
            .map(|v| v.into_owned())
            .ok_or_else(|| invalid("Invalid UTF-16LE in Registry.pol"))
    }
}

fn action(name: &str) -> &'static str {
    match name.to_ascii_lowercase().as_str() {
        "**deletevalues" => "DeleteValues",
        "**delvals" | "**delvals." => "DeleteAllValues",
        "**deletekeys" => "DeleteKeys",
        "**securekey" | "**securekey=1" | "**securekey=0" => "SecureKey",
        s if s.starts_with("**del.") => "DeleteValue",
        s if s.starts_with("**") => "Directive",
        _ => "SetValue",
    }
}

pub(super) fn read(bytes: &[u8], source: &mut Source<'_>) -> io::Result<()> {
    let mut cur = Cursor(bytes);
    if cur.take(4)? != b"PReg" || cur.dword()? != 1 {
        return Err(invalid("Expected a PReg version 1 header"));
    }
    let mut order = 0;
    while !cur.0.is_empty() {
        let offset = bytes.len() - cur.0.len();
        cur.delimiter(b'[')?;
        let key = cur.string()?;
        cur.delimiter(b';')?;
        let name = cur.string()?;
        cur.delimiter(b';')?;
        let kind = cur.dword()?;
        cur.delimiter(b';')?;
        let size = cur.dword()? as usize;
        cur.delimiter(b';')?;
        let data = cur.take(size)?;
        cur.delimiter(b']')?;
        let (value, problem) = decode(kind, data);
        let instruction = if name.is_empty() && kind == 0 && size == 0 {
            "CreateKey"
        } else {
            action(&name)
        };
        source.emit(
            "RegistryPolicy",
            json!({
                "KeyPath": key,
                "ValueName": name,
                "ValueType": ValueType::from_code(kind).name(),
                "ValueData": value,
                "Action": instruction,
                "Order": order,
                "Raw": {"Offset": offset, "Size": size, "TypeCode": kind},
                "Problems": problem.into_iter().collect::<Vec<_>>()
            }),
        )?;
        order += 1;
    }
    Ok(())
}
