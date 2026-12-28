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

//! A common row for all three formats. The Properties column keeps CIM names
//! verbatim, including names which Juntei would normally abbreviate.

use super::inventory::{Inventory, Kind, Record};
use super::links::Links;
use super::{Input, Issues, Options, basename};
use crate::registry::{RecordWriter, filetime};
use crate::security_descriptor::{binary_sid, well_known_name};
use crate::util::{fmt_num, p, p_label};
use serde_json::{Map, Value};
use std::io;

pub(super) const COLUMNS: &[&str] = &[
    "RecordType",
    "State",
    "Comp",
    "CompSource",
    "User",
    "UserSource",
    "CreatorSID",
    "Namespace",
    "NamespaceSource",
    "NamespaceOwnerSID",
    "NamespaceDACL",
    "ChildNamespace",
    "Class",
    "SuperClass",
    "Name",
    "EventNamespace",
    "QueryLanguage",
    "Query",
    "EventAccess",
    "CommandLineTemplate",
    "ExecutablePath",
    "ScriptingEngine",
    "ScriptFileName",
    "ScriptText",
    "MaintainSecurityContext",
    "Filter",
    "FilterStatus",
    "FilterRecordID",
    "Consumer",
    "ConsumerStatus",
    "ConsumerRecordID",
    "ClassTimeUTC",
    "InstanceTime1UTC",
    "InstanceTime2UTC",
    "Properties",
    "SourceFile",
    "IndexFile",
    "MappingFile",
    "MappingGeneration",
    "IndexKey",
    "IndexPage",
    "RecordID",
    "LogicalPage",
    "Offset",
    "Size",
    "Problems",
];

type Row = Map<String, Value>;

fn csv_value(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(v) => v.to_owned(),
        other => other.to_string(),
    }
}

fn write(writer: &mut Option<RecordWriter>, mut row: Row) -> io::Result<()> {
    let Some(w) = writer else { return Ok(()) };
    if w.is_csv() {
        w.csv(
            &COLUMNS
                .iter()
                .map(|k| row.get(*k).map(csv_value).unwrap_or_default())
                .collect::<Vec<_>>(),
        )
    } else {
        // Include the same fields in the same order even for damaged records.
        let fields: Row = COLUMNS
            .iter()
            .map(|k| ((*k).to_owned(), row.remove(*k).unwrap_or_default()))
            .collect();
        w.json(&fields)
    }
}

#[derive(Default)]
pub(super) struct Stats {
    pub(super) incomplete: bool,
    classes: usize,
    instances: usize,
    namespaces: usize,
    filters: usize,
    consumers: usize,
    bindings: usize,
    unresolved: usize,
    problems: usize,
}

impl Stats {
    pub fn decoded(&self) -> usize {
        self.classes + self.instances
    }
    pub fn print(&self, no_color: bool) {
        p(None, "", true);
        p(None, "Results Summary:", true);
        for (label, n) in [
            ("Class definitions: ", self.classes),
            ("Instances: ", self.instances),
            ("Namespace entries: ", self.namespaces),
            ("Event filters: ", self.filters),
            ("Event consumers: ", self.consumers),
            ("Bindings: ", self.bindings),
            ("Bindings with unresolved endpoints: ", self.unresolved),
            ("Records with problems: ", self.problems),
        ] {
            p_label(no_color, label, &fmt_num(n));
        }
    }
    fn count(&mut self, kind: Kind) {
        if !matches!(kind, Kind::Class | Kind::Problem) {
            self.instances += 1;
        }
        match kind {
            Kind::Class => self.classes += 1,
            Kind::Namespace => self.namespaces += 1,
            Kind::Filter => self.filters += 1,
            Kind::Consumer => self.consumers += 1,
            Kind::Binding => self.bindings += 1,
            _ => (),
        }
    }
    fn problem(&mut self, row: &mut Row, reason: String) {
        self.problems += 1;
        if self.problems <= 10 {
            eprintln!(
                "WMI repository {} {}: {reason}",
                row["SourceFile"].as_str().unwrap_or_default(),
                row.get("RecordID")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
            );
        }
        row.insert("Problems".into(), reason.into());
    }
}

fn base(input: &Input, opts: &Options) -> Row {
    let mut row = Row::new();
    row.insert("SourceFile".into(), input.shown.clone().into());
    if let Some(index) = &input.index {
        row.insert("IndexFile".into(), basename(index).into());
    }
    if let Some(comp) = &opts.computer {
        row.insert("Comp".into(), comp.clone().into());
        row.insert(
            "CompSource".into(),
            opts.computer_source
                .as_deref()
                .unwrap_or("CommandLine")
                .into(),
        );
    }
    row
}

fn byte_array(value: &Value) -> Option<Vec<u8>> {
    value
        .as_array()?
        .iter()
        .map(|v| u8::try_from(v.as_u64()?).ok())
        .collect()
}

fn creator(value: &Value) -> Option<String> {
    if value.as_array()?.len() > 68 {
        return None;
    }
    binary_sid(&byte_array(value)?)
}

fn timestamp(row: &mut Row, label: &str, raw: u64, problems: &mut Vec<String>) {
    if let Some(time) = filetime(raw) {
        row.insert(label.into(), time.into());
    } else if raw != 0 {
        problems.push(format!("{label}: invalid FILETIME {raw}"));
    }
}

/// Namespace ACLs use WMI access masks. Retain their numeric values without
/// substituting filesystem permission names. The original descriptor stays in
/// Properties, including the SACL and any opaque ACEs.
fn namespace_security(value: &Value, row: &mut Row) -> Result<(), String> {
    use crate::security_descriptor::{self, ParsedAcl};
    let bytes = byte_array(value).ok_or("invalid security descriptor byte array")?;
    let descriptor = security_descriptor::parse(&bytes)?;
    if let Some(owner) = descriptor.owner {
        row.insert("NamespaceOwnerSID".into(), owner.into());
    }
    let dacl = match descriptor.dacl {
        ParsedAcl::Absent => "Absent".into(),
        ParsedAcl::Null => "Null".into(),
        ParsedAcl::Entries(entries) => Value::Array(
            entries
                .into_iter()
                .map(|ace| {
                    serde_json::json!({
                        "Type": ace.kind, "Flags": ace.flags, "Mask": ace.mask,
                        "SID": ace.sid, "Object": ace.object, "InheritedObject": ace.inherited_object
                    })
                })
                .collect(),
        ),
    };
    row.insert("NamespaceDACL".into(), dacl);
    Ok(())
}

fn instance_fields(record: &Record, row: &mut Row, problems: &mut Vec<String>) {
    let Some(instance) = &record.data else {
        return;
    };
    problems.extend(instance.issues.iter().cloned());
    if record.class.eq_ignore_ascii_case("__thisNAMESPACE")
        && let Some(value) = record.field("SECURITY_DESCRIPTOR")
        && let Err(e) = namespace_security(value, row)
    {
        problems.push(format!("SECURITY_DESCRIPTOR: {e}"));
    }
    timestamp(row, "InstanceTime1UTC", instance.times[0], problems);
    timestamp(row, "InstanceTime2UTC", instance.times[1], problems);
    for field in [
        "Name",
        "EventNamespace",
        "QueryLanguage",
        "Query",
        "EventAccess",
        "CommandLineTemplate",
        "ExecutablePath",
        "ScriptingEngine",
        "ScriptFileName",
        "ScriptText",
        "MaintainSecurityContext",
        "Filter",
        "Consumer",
    ] {
        if let Some(value) = record.field(field) {
            row.insert(field.into(), value.clone());
        }
    }
    if let Some(value) = record.field("CreatorSID") {
        if let Some(sid) = creator(value) {
            // This principal can be a group. Never substitute the acquiring user.
            row.insert("User".into(), well_known_name(&sid).unwrap_or(&sid).into());
            row.insert("UserSource".into(), "CreatorSID".into());
            row.insert("CreatorSID".into(), sid.into());
        } else {
            problems.push("invalid CreatorSID (see Properties)".into());
        }
    }
    row.insert(
        "Properties".into(),
        Value::Object(instance.properties.clone()),
    );
}

fn object_fields(
    record: &Record,
    inventory: &Inventory,
    row: &mut Row,
    problems: &mut Vec<String>,
) {
    let key = &record.key;
    row.insert("RecordType".into(), format!("{:?}", record.kind).into());
    row.insert("IndexKey".into(), key.path.clone().into());
    row.insert("IndexPage".into(), key.index_page.into());
    row.insert("RecordID".into(), key.record_id().into());
    row.insert("LogicalPage".into(), key.logical.into());
    row.insert("Size".into(), key.size.into());
    if let Some(offset) = key.offset {
        row.insert("Offset".into(), offset.into());
    }
    if !record.class.is_empty() {
        row.insert("Class".into(), record.class.clone().into());
    }
    if !record.parent.is_empty() {
        row.insert("SuperClass".into(), record.parent.clone().into());
    }
    if let Some(name) = inventory.names.get(key.ns()) {
        let source = if inventory.localized.contains(key.ns()) {
            "LocaleIndex"
        } else if name == "root" || name == "__SystemClass" {
            "RepositoryRoot"
        } else {
            "NamespaceInstance"
        };
        row.insert("NamespaceSource".into(), source.into());
        row.insert("Namespace".into(), name.clone().into());
        if record.kind == Kind::Namespace
            && let Some(child) = record.namespace_component()
        {
            row.insert("ChildNamespace".into(), format!(r"{name}\{child}").into());
        }
    }
    if record.kind == Kind::Class {
        let class = &inventory.classes[&(key.ns().into(), key.class().into())];
        timestamp(row, "ClassTimeUTC", class.written, problems);
        row.insert("Properties".into(), class.declared());
    }
    if let Some(error) = &record.error {
        problems.push(error.clone());
    }
    instance_fields(record, row, problems);
}

pub(super) fn export(
    input: &Input,
    opts: &Options,
    writer: &mut Option<RecordWriter>,
    stats: &mut Stats,
) -> io::Result<()> {
    let mut common = base(input, opts);
    let mut issues = Issues::default();
    let result = if input.ambiguous {
        Err("ambiguous case-insensitive repository filenames".into())
    } else {
        Inventory::open(input, &mut issues)
    };
    match result {
        Err(e) => issues.add(e),
        Ok((mut store, inventory)) => {
            common.insert("MappingFile".into(), store.mapping.clone().into());
            common.insert("MappingGeneration".into(), store.generation.into());
            let links = Links::new(&inventory.records);
            let state = if !issues.is_empty() {
                "IndexWithWarnings"
            } else {
                "Indexed"
            };
            for record in &inventory.records {
                let expanded;
                let record = if record.deferred {
                    expanded = inventory.expand(record, &mut store);
                    &expanded
                } else {
                    record
                };
                stats.count(record.kind);
                let mut row = common.clone();
                let mut problems = Vec::new();
                object_fields(record, &inventory, &mut row, &mut problems);
                if record.kind == Kind::Binding {
                    let mut resolved = true;
                    for (field, kind) in [("Filter", Kind::Filter), ("Consumer", Kind::Consumer)] {
                        let (status, id) = links.resolve(record, kind);
                        row.insert(format!("{field}Status"), status.into());
                        resolved &= id.is_some();
                        if let Some(id) = id {
                            row.insert(format!("{field}RecordID"), id.into());
                        }
                    }
                    if !resolved {
                        stats.unresolved += 1;
                    }
                }
                let state = if record.kind == Kind::Problem {
                    "Undecoded"
                } else if !problems.is_empty() {
                    "Partial"
                } else {
                    state
                };
                row.insert("State".into(), state.into());
                if !problems.is_empty() {
                    stats.incomplete = true;
                    stats.problem(&mut row, problems.join("; "));
                }
                write(writer, row)?;
            }
        }
    }
    stats.incomplete |= issues.incomplete;
    if issues.omitted != 0 {
        issues
            .messages
            .push(format!("{} further problems omitted", issues.omitted));
    }
    for issue in issues.messages {
        let mut row = common.clone();
        row.insert("RecordType".into(), "Problem".into());
        row.insert("State".into(), "Undecoded".into());
        stats.problem(&mut row, issue);
        write(writer, row)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_namespace_rights_and_validates_sid_lengths() {
        // A self-relative descriptor owned by SYSTEM, with an access-allowed
        // ACE granting the WMI Enable and Remote Enable rights to SYSTEM.
        let sid = [1u8, 1, 0, 0, 0, 0, 0, 5, 18, 0, 0, 0];
        let mut bytes = vec![
            1, 0, 4, 128, 20, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 32, 0, 0, 0,
        ];
        bytes.extend(sid);
        bytes.extend([2, 0, 28, 0, 1, 0, 0, 0, 0, 0, 20, 0, 33, 0, 0, 0]);
        bytes.extend(sid);
        let mut row = Row::new();
        namespace_security(&serde_json::json!(bytes), &mut row).unwrap();
        assert_eq!(row["NamespaceOwnerSID"], "S-1-5-18");
        assert_eq!(row["NamespaceDACL"][0]["Mask"], 33);
        assert_eq!(row["NamespaceDACL"][0]["SID"], "S-1-5-18");
        bytes.pop();
        assert!(namespace_security(&serde_json::json!(bytes), &mut Row::new()).is_err());
        let mut trailing = sid.to_vec();
        trailing.push(0);
        assert!(creator(&serde_json::json!(trailing)).is_none());
    }
}
