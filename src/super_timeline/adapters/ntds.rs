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

//! `ntds` records: the times a domain controller's database recorded for each security
//! principal. Creation, the password's last change, both last-logon times (one this DC's own,
//! one replicated and up to 14 days behind), a real expiry date, the deletion, and when the
//! principal was added to and removed from groups (the replication metadata of each `member`
//! value). whenChanged is left out: any attribute change, replicated or local, moves it.
use super::*;

/// The values of a list column: an array in JSON, `|`-separated text in CSV.
fn list(value: &Value, key: &str) -> Vec<String> {
    match get(value, &[key]) {
        Some(Value::Array(items)) => items.iter().map(string).collect(),
        Some(Value::String(s)) if !s.is_empty() => s.split('|').map(str::to_owned).collect(),
        _ => Vec::new(),
    }
}

pub(super) fn ntds(b: &mut Builder<'_, '_>) {
    let kind = text(b.value, &["ObjectType"]);
    let name = text(b.value, &["AccountName"]);
    let sid = text(b.value, &["SID"]);
    for key in [
        "ObjectType",
        "Domain",
        "SID",
        "Deleted",
        "Enabled",
        "UserAccountControlFlags",
        "Delegation",
        "AdminCount",
        "PartialReplica",
        "SourceDC",
    ] {
        if let Some((actual, value)) = field(b.value, key).filter(|(_, v)| !v.is_null()) {
            b.extra.insert(actual.into(), compact(value, 0));
        }
    }
    // A group or a foreign security principal is not the user of its events.
    b.user = if matches!(kind.as_str(), "Group" | "Foreign security principal") {
        String::new()
    } else {
        name.clone()
    };
    b.path = text(b.value, &["DistinguishedName"]);
    let guid = text(b.value, &["ObjectGUID"]);
    b.id = if guid.is_empty() {
        format!("NTDS:{sid}")
    } else {
        format!("NTDS:{guid}")
    };
    let what = if kind.is_empty() {
        "Directory object".to_owned()
    } else {
        kind.clone()
    };
    b.named(
        &["Created"],
        &format!("{what} created (whenCreated)"),
        "directory_object_creation",
        true,
    );
    b.named(
        &["PasswordLastSet"],
        "Password last set (pwdLastSet)",
        "account_metadata",
        true,
    );
    b.named(
        &["LastLogon"],
        "Last logon on this domain controller (lastLogon)",
        "account_metadata",
        true,
    );
    b.named(
        &["LastLogonTimestamp"],
        "Last logon, replicated (lastLogonTimestamp, up to 14 days behind)",
        "account_metadata",
        true,
    );
    b.named(
        &["AccountExpiration"],
        "Account expires (accountExpires)",
        "configuration_metadata",
        true,
    );
    b.named(
        &["DeletionTime"],
        &format!("{what} deleted (isDeleted replication metadata)"),
        "directory_object_deletion",
        true,
    );
    let (path, id) = (b.path.clone(), b.id.clone());
    let groups = list(b.value, "MemberOf");
    for (i, at) in list(b.value, "MemberOfAddedTime").iter().enumerate() {
        let group = groups.get(i).map_or("", String::as_str);
        b.emit(
            &json!(at),
            &format!("MemberOfAddedTime[{i}]"),
            &format!("Added to group {group} (member value metadata)"),
            "group_membership_change",
            &path,
            &format!("{id}:MemberOf:{group}"),
            true,
        );
    }
    let former = list(b.value, "RemovedFrom");
    for (key, label) in [
        ("RemovedFromAddedTime", "First added to group"),
        ("RemovedFromTime", "Removed from group"),
    ] {
        for (i, at) in list(b.value, key).iter().enumerate() {
            let group = former.get(i).map_or("", String::as_str);
            b.emit(
                &json!(at),
                &format!("{key}[{i}]"),
                &format!("{label} {group} (member value metadata)"),
                "group_membership_change",
                &path,
                &format!("{id}:RemovedFrom:{group}"),
                true,
            );
        }
    }
}
