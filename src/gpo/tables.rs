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

//! The output tables: one file per table, `GPO-<Table>.csv|json|jsonl`, with fixed columns. CSV
//! cells join lists with ` | `; JSON keeps them as arrays.

use crate::cli::GpoOutputType;
use serde_json::{Map, Value as Json};
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use tempfile::NamedTempFile;

pub const GPOS: &[&str] = &[
    "GUID",
    "DisplayName",
    "DN",
    "Domain",
    "PartialReplica",
    "Status",
    "Flags",
    "Deleted",
    "LastKnownParent",
    "VersionNumber",
    "UserVersion",
    "ComputerVersion",
    "FileSysPath",
    "MachineExtensions",
    "UserExtensions",
    "WMI-Filter",
    "WMI-FilterID",
    "WMI-FilterQueries",
    "Owner",
    "OwnerName",
    "Created",
    "Changed",
    "ObjectGUID",
    "VersionChanged",
    "FlagsChanged",
    "PermissionsChanged",
    "MachineExtensionsChanged",
    "UserExtensionsChanged",
    "WMI-FilterLinkChanged",
    "FileSysPathChanged",
    "NameChanged",
    "LastChangeDC",
    "Links",
    "LinkedTo",
    "InScopeUsers",
    "InScopeComputers",
    "AffectedUsers",
    "AffectedComputers",
    "DeniedBySecurityFiltering",
    "NotGranted",
    "HalfDisabled",
    "HalfEmpty",
    "WMI-FilterPass",
    "WMI-FilterFail",
    "WMI-FilterUnknown",
    "AffectedRowsLeftOut",
    "SysvolFolder",
    "SysvolVersion",
    "SysvolUserVersion",
    "SysvolComputerVersion",
    "VersionMismatch",
    "SysvolCopies",
    "UnregisteredExtensions",
    "CacheVersions",
    "HostsApplied",
    "HostsDenied",
    "HostsNotListed",
    "HostVersions",
    "HostVersionDiffers",
    "TransactionLogHits",
    "Tags",
    "Problems",
];

pub const LINKS: &[&str] = &[
    "ContainerDN",
    "ContainerType",
    "ContainerDeleted",
    "PartialReplica",
    "BlockInheritance",
    "ContainerOptions",
    "LinkOrder",
    "Position",
    "DuplicateLink",
    "GPO-GUID",
    "GPO",
    "GPO-Status",
    "LinkEnabled",
    "Enforced",
    "Options",
    "LinkDN",
    "Target",
    "Applies",
    "LinksChanged",
    "LinksChangedOn",
    "LinksVersion",
    "BlockInheritanceChanged",
    "Problems",
];

pub const PERMISSIONS: &[&str] = &[
    "GPO-GUID",
    "GPO",
    "Trustee",
    "TrusteeName",
    "TrusteeClass",
    "Type",
    "ACE-Flags",
    "Inherited",
    "AppliesToGPO",
    "AccessMask",
    "Rights",
    "ObjectType",
    "ObjectTypeName",
    "InheritedObjectType",
    "ApplyGroupPolicy",
    "Read",
    "CanEdit",
    "EditRights",
    "DefaultEditor",
    "UnexpectedEditor",
    "Notes",
];

pub const WMI_FILTERS: &[&str] = &[
    "ID",
    "Name",
    "Description",
    "Author",
    "DN",
    "Deleted",
    "Created",
    "Changed",
    "CreatedRaw",
    "ChangedRaw",
    "QueryCount",
    "Queries",
    "UsedBy",
    "Problems",
];

pub const AFFECTED: &[&str] = &[
    "GPO-GUID",
    "GPO",
    "Half",
    "ObjectDN",
    "ObjectClass",
    "AccountName",
    "SID",
    "Enabled",
    "DomainController",
    "Status",
    "Precedence",
    "Link",
    "LinkOrder",
    "LinkEnforced",
    "Inheritance",
    "AllLinks",
    "AllowedBy",
    "AllowedChain",
    "DeniedBy",
    "WMI-Filter",
    "WMI-FilterResult",
    "WMI-FilterBasis",
    "HostEvidence",
    "HostResults",
    "HostVersion",
    "AD-Version",
    "HostVersionStatus",
    "Notes",
];

pub const CHANGES: &[&str] = &[
    "ObjectType",
    "ObjectDN",
    "GPO-GUID",
    "Name",
    "Attribute",
    "Version",
    "Changed",
    "OriginatingDC",
    "InvocationID",
    "InvocationState",
    "InvocationRetiredTime",
    "OriginatingUSN",
    "LocalUSN",
    "ObjectDeleted",
];

/// The Settings table: the computer and the GPO's name, then the columns of `parse-file
/// group-policy` (whose parser reads the files), then the tags.
pub static SETTINGS: std::sync::LazyLock<Vec<&'static str>> = std::sync::LazyLock::new(|| {
    let mut columns = vec!["Host", "GPO"];
    columns.extend(crate::group_policy::FILE_HEADER);
    columns.push("Tags");
    columns
});

pub const FILES: &[&str] = &[
    "Source", "Host", "GPO-GUID", "GPO", "Folder", "Path", "Size", "Created", "Modified",
    "Accessed", "SHA256", "Tags", "Problems",
];

pub const APPLIED: &[&str] = &[
    "Host",
    "Scope",
    "ScopeName",
    "List",
    "Extension",
    "Entry",
    "GPO-GUID",
    "GPO",
    "Domain",
    "InAD",
    "Status",
    "Version",
    "AppliedVersion",
    "AD-Version",
    "VersionStatus",
    "Link",
    "LinkType",
    "LinkOptions",
    "Site",
    "FileSysPath",
    "Extensions",
    "WMI-FilterID",
    "KeyLastWrite",
    "ProcessingStartTime",
    "ProcessingEndTime",
    "SourceFile",
];

pub const ORPHANS: &[&str] = &[
    "Finding",
    "GPO-GUID",
    "Name",
    "Domain",
    "Source",
    "Location",
    "Detail",
    "InNTDS",
    "InSYSVOL",
    "LinkedFrom",
    "OnHosts",
    "TransactionLogHits",
];

pub const LOGS: &[&str] = &["File", "Role", "Generation", "Size", "Modified", "Path"];

pub const LOG_HITS: &[&str] = &[
    "GPO-GUID",
    "InNTDS",
    "ReferencedBy",
    "File",
    "Generation",
    "UTF16-Hits",
    "ASCII-Hits",
    "Meaning",
];

pub const PROBLEMS: &[&str] = &["Source", "Problem"];

/// Every table, in the order the files are written and listed.
pub fn all() -> [(&'static str, &'static [&'static str]); 13] {
    [
        ("GPOs", GPOS),
        ("Links", LINKS),
        ("Permissions", PERMISSIONS),
        ("WMIFilters", WMI_FILTERS),
        ("Affected", AFFECTED),
        ("Changes", CHANGES),
        ("Settings", SETTINGS.as_slice()),
        ("Files", FILES),
        ("AppliedOnHosts", APPLIED),
        ("Orphans", ORPHANS),
        ("TransactionLogs", LOGS),
        ("TransactionLogHits", LOG_HITS),
        ("Problems", PROBLEMS),
    ]
}

/// A row: values in the table's column order.
pub type Row = Vec<Json>;

/// Text, or null when empty.
pub fn s(value: impl Into<String>) -> Json {
    let v: String = value.into();
    if v.is_empty() {
        Json::Null
    } else {
        Json::String(v)
    }
}

pub fn opt<T: Into<Json>>(value: Option<T>) -> Json {
    value.map_or(Json::Null, Into::into)
}

/// A list: an array in JSON, ` | `-joined in CSV.
pub fn list(values: &[String]) -> Json {
    if values.is_empty() {
        Json::Null
    } else {
        Json::Array(values.iter().cloned().map(Json::String).collect())
    }
}

fn cell(value: &Json) -> String {
    match value {
        Json::Null => String::new(),
        Json::String(s) => s.clone(),
        Json::Array(a) => a.iter().map(cell).collect::<Vec<_>>().join(" | "),
        other => other.to_string(),
    }
}

/// One table's file, written row by row.
pub struct Writer {
    columns: &'static [&'static str],
    kind: GpoOutputType,
    csv: Option<csv::Writer<BufWriter<File>>>,
    json: Option<BufWriter<File>>,
    rows: u64,
    temp: NamedTempFile,
    dest: PathBuf,
    clobber: bool,
}

impl Writer {
    pub fn create(
        dir: &Path,
        table: &str,
        columns: &'static [&'static str],
        kind: GpoOutputType,
        clobber: bool,
    ) -> io::Result<Self> {
        let extension = match kind {
            GpoOutputType::Csv => "csv",
            GpoOutputType::Json => "json",
            GpoOutputType::Jsonl => "jsonl",
        };
        let dest = dir.join(format!("GPO-{table}.{extension}"));
        // Never truncate through a link, including a hard link to evidence. Publish
        // the new table only after its full contents have been flushed successfully.
        if let Ok(meta) = dest.symlink_metadata()
            && (!clobber || !meta.is_file())
        {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                format!("Cannot overwrite {}", dest.display()),
            ));
        }
        let temp = NamedTempFile::new_in(dir)?;
        let file = BufWriter::new(temp.reopen()?);
        let mut writer = Writer {
            dest,
            temp,
            clobber,
            columns,
            kind,
            csv: None,
            json: None,
            rows: 0,
        };
        if kind == GpoOutputType::Csv {
            let mut csv = csv::Writer::from_writer(file);
            csv.write_record(columns)?;
            writer.csv = Some(csv);
        } else {
            writer.json = Some(file);
        }
        Ok(writer)
    }

    pub fn write(&mut self, row: &Row) -> io::Result<()> {
        debug_assert_eq!(row.len(), self.columns.len());
        self.rows += 1;
        if let Some(csv) = &mut self.csv {
            csv.write_record(row.iter().map(cell))?;
            return Ok(());
        }
        let mut object = Map::new();
        for (column, value) in self.columns.iter().zip(row) {
            object.insert((*column).to_owned(), value.clone());
        }
        let out = self
            .json
            .as_mut()
            .ok_or_else(|| io::Error::other("closed"))?;
        if self.kind == GpoOutputType::Json {
            serde_json::to_writer_pretty(&mut *out, &Json::Object(object))?;
        } else {
            serde_json::to_writer(&mut *out, &Json::Object(object))?;
        }
        out.write_all(b"\n")
    }

    pub fn finish(mut self) -> io::Result<u64> {
        if let Some(mut csv) = self.csv.take() {
            csv.flush()?;
        }
        if let Some(mut json) = self.json.take() {
            json.flush()?;
        }
        if self.clobber {
            self.temp.persist(self.dest)?;
        } else {
            self.temp.persist_noclobber(self.dest)?;
        }
        Ok(self.rows)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn column_names_are_already_normalized_and_unique() {
        let mut wrong = Vec::new();
        for (table, columns) in all() {
            let normalized = crate::output_schema::headers(columns.iter().copied())
                .unwrap_or_else(|e| panic!("{table}: {e}"));
            for (n, c) in normalized.iter().zip(columns.iter()) {
                if n != c {
                    wrong.push(format!("{table}: {c} -> {n}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn csv_and_json_cells() {
        let dir = tempfile::tempdir().unwrap();
        for kind in [
            GpoOutputType::Csv,
            GpoOutputType::Json,
            GpoOutputType::Jsonl,
        ] {
            let mut w = Writer::create(dir.path(), "Problems", PROBLEMS, kind, false).unwrap();
            w.write(&vec![s("a"), list(&["x".into(), "y".into()])])
                .unwrap();
            w.write(&vec![s(""), Json::from(3)]).unwrap();
            let extension = format!("{kind:?}").to_ascii_lowercase();
            let path = dir.path().join(format!("GPO-Problems.{extension}"));
            assert_eq!(w.finish().unwrap(), 2);
            let text = std::fs::read_to_string(path).unwrap();
            match kind {
                GpoOutputType::Csv => assert_eq!(text, "Source,Problem\na,x | y\n,3\n"),
                GpoOutputType::Jsonl => assert_eq!(
                    text,
                    "{\"Source\":\"a\",\"Problem\":[\"x\",\"y\"]}\n{\"Source\":null,\"Problem\":3}\n"
                ),
                GpoOutputType::Json => assert!(text.starts_with("{\n  \"Source\": \"a\"")),
            }
        }
    }
}
