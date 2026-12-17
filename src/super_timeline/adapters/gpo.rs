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

//! `gpo-analysis` tables. Only times the directory or a computer recorded become events: GPO
//! and WMI filter creation and change, the last change of each attribute from replication
//! metadata (which DC, which version), Group Policy Preferences item changes (UTC by
//! MS-GPPREF) and a computer's applied-GPO keys and last processing. The file times of SYSVOL
//! copies are those of the collected copy and are left to the $MFT.
use super::*;

/// The table a record comes from: `GPO-<Table>[-Source<n>]` of its file name.
fn table(b: &Builder<'_, '_>) -> String {
    let explicit = text(b.value, &["Table"]);
    if !explicit.is_empty() {
        return explicit;
    }
    let stem = b
        .ctx
        .parsed_file
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("");
    let name = stem.strip_prefix("GPO-").unwrap_or("");
    name.rsplit_once("-Source")
        .filter(|(_, n)| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()))
        .map_or(name, |(t, _)| t)
        .to_owned()
}

fn keep(b: &mut Builder<'_, '_>, keys: &[&str]) {
    for key in keys {
        if let Some((actual, value)) = field(b.value, key).filter(|(_, v)| !v.is_null()) {
            b.extra.insert(actual.into(), compact(value, 0));
        }
    }
}

pub(super) fn gpo(b: &mut Builder<'_, '_>) {
    let table = table(b);
    b.extra.insert("Table".into(), json!(table));
    match table.as_str() {
        "GPOs" => {
            keep(
                b,
                &["DisplayName", "Status", "VersionNumber", "Links", "Tags"],
            );
            b.path = text(b.value, &["DN"]);
            b.id = format!("GPO:{}", text(b.value, &["GUID"]));
            b.named(
                &["Created"],
                "GPO created",
                "directory_object_creation",
                true,
            );
            b.named(
                &["Changed"],
                "GPO changed (whenChanged)",
                "directory_object_change",
                true,
            );
        }
        "Changes" => {
            keep(
                b,
                &[
                    "ObjectType",
                    "Name",
                    "GPO-GUID",
                    "Version",
                    "OriginatingDC",
                    "InvocationState",
                ],
            );
            let object = text(b.value, &["ObjectType"]);
            let attribute = text(b.value, &["Attribute"]);
            b.path = text(b.value, &["ObjectDN"]);
            b.id = format!("Change:{}:{attribute}", b.path);
            let label = format!("{object} {attribute} last changed (replication metadata)");
            b.named(&["Changed"], &label, "directory_attribute_change", true);
        }
        "WMIFilters" => {
            keep(b, &["Name", "Author", "Queries", "UsedBy"]);
            b.path = text(b.value, &["DN"]);
            b.id = format!("WMIFilter:{}", text(b.value, &["ID"]));
            b.named(
                &["Created"],
                "WMI filter created",
                "directory_object_creation",
                true,
            );
            b.named(
                &["Changed"],
                "WMI filter changed",
                "directory_object_change",
                true,
            );
        }
        "Settings" => {
            keep(
                b,
                &[
                    "Source", "Host", "GPO-GUID", "GPO", "Area", "Item", "Action", "Target",
                    "Command", "Args", "RunAs", "Tags",
                ],
            );
            b.path = text(b.value, &["Target", "File"]);
            b.id = format!(
                "Setting:{}:{}:{}:{}",
                text(b.value, &["Source"]),
                text(b.value, &["GPO-GUID"]),
                text(b.value, &["File"]),
                text(b.value, &["Item"])
            );
            b.named(
                &["ItemChanged"],
                "Group Policy Preferences item changed",
                "configuration_change",
                true,
            );
        }
        "AppliedOnHosts" => {
            keep(
                b,
                &[
                    "Host",
                    "Scope",
                    "ScopeName",
                    "List",
                    "Extension",
                    "GPO-GUID",
                    "GPO",
                    "Status",
                    "AppliedVersion",
                    "AD-Version",
                    "VersionStatus",
                    "Link",
                ],
            );
            b.computer = text(b.value, &["Host"]);
            b.user = text(b.value, &["Scope"]);
            b.path = text(b.value, &["GPO", "GPO-GUID"]);
            b.id = format!(
                "Applied:{}:{}:{}:{}:{}",
                text(b.value, &["Host"]),
                text(b.value, &["Scope"]),
                text(b.value, &["List"]),
                text(b.value, &["Extension"]),
                text(b.value, &["Entry"])
            );
            b.named(
                &["KeyLastWrite"],
                "Applied-GPO list entry key last written",
                "registry_key_last_write",
                true,
            );
            // the scope's processing times, once per scope (on its first State entry)
            if text(b.value, &["List"]) == "State" && text(b.value, &["Entry"]) == "0" {
                b.id = format!(
                    "Processing:{}:{}",
                    text(b.value, &["Host"]),
                    text(b.value, &["Scope"])
                );
                b.named(
                    &["ProcessingStartTime"],
                    "Group Policy processing started",
                    "policy_processing",
                    true,
                );
                b.named(
                    &["ProcessingEndTime"],
                    "Group Policy processing ended",
                    "policy_processing",
                    true,
                );
            }
        }
        // links duplicate the Changes rows of gPLink and gPOptions; the other tables hold no
        // recorded times
        _ => {}
    }
}
