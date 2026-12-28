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

//! Field validation shared by mapping selection and export. Only one record's
//! metadata is held at a time, including when probing a deferred instance.

use super::inventory::Record;
use super::schema::Definition;
use crate::registry::filetime;
use crate::security_descriptor::{self, Parsed, binary_sid};
use serde_json::Value;

fn byte_array(value: &Value) -> Option<Vec<u8>> {
    value
        .as_array()?
        .iter()
        .map(|v| u8::try_from(v.as_u64()?).ok())
        .collect()
}

pub(super) fn creator(value: &Value) -> Option<String> {
    if value.as_array()?.len() > 68 {
        return None;
    }
    binary_sid(&byte_array(value)?)
}

pub(super) fn descriptor(value: &Value) -> Result<Parsed, String> {
    let bytes = byte_array(value).ok_or("invalid security descriptor byte array")?;
    security_descriptor::parse(&bytes)
}

#[derive(Default)]
pub(super) struct Metadata {
    pub class_time: Option<String>,
    pub instance_times: [Option<String>; 2],
    pub creator_sid: Option<String>,
    pub namespace_security: Option<Parsed>,
    pub problems: Vec<String>,
}

impl Metadata {
    fn time(&mut self, label: &str, raw: u64) -> Option<String> {
        let time = filetime(raw);
        if raw != 0 && time.is_none() {
            self.problems
                .push(format!("{label}: invalid FILETIME {raw}"));
        }
        time
    }

    pub fn read(record: &Record, definition: Option<&Definition>) -> Self {
        let mut fields = Self::default();
        if let Some(error) = &record.error {
            fields.problems.push(error.clone());
        }
        if let Some(class) = definition {
            fields.class_time = fields.time("ClassTimeUTC", class.written);
        }
        let Some(instance) = &record.data else {
            return fields;
        };
        fields.problems.extend(instance.issues.iter().cloned());
        if record.class.eq_ignore_ascii_case("__thisNAMESPACE")
            && let Some(value) = record.field("SECURITY_DESCRIPTOR")
        {
            match descriptor(value) {
                Ok(acl) => fields.namespace_security = Some(acl),
                Err(e) => fields.problems.push(format!("SECURITY_DESCRIPTOR: {e}")),
            }
        }
        fields.instance_times = [
            fields.time("InstanceTime1UTC", instance.times[0]),
            fields.time("InstanceTime2UTC", instance.times[1]),
        ];
        if let Some(value) = record.field("CreatorSID") {
            fields.creator_sid = creator(value);
            if fields.creator_sid.is_none() {
                fields
                    .problems
                    .push("invalid CreatorSID (see Properties)".into());
            }
        }
        fields
    }
}
