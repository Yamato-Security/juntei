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

//! Explicit timestamp maps for browser, WebCache, Outlook, UAL, Windows Timeline, notification
//! database, Capability Access Manager and diagnostic data (EventTranscript.db) exports.
//! Scheduled, expiry, inventory and housekeeping clocks never imply an observed action.
use super::*;

/// JSON retains Table; flat CSV identifies it through its parser's columns, regardless of the
/// analyst's filename or SourceN suffix. All signatures name columns, not date-looking values.
fn table(b: &Builder<'_, '_>, signatures: &[(&str, &[&str])]) -> String {
    let explicit = text(b.value, &["Table"]);
    if !explicit.is_empty() {
        return explicit;
    }
    signatures
        .iter()
        .find(|(_, fields)| fields.iter().all(|key| field(b.value, key).is_some()))
        .map_or_else(String::new, |(name, _)| (*name).into())
}

fn structured(value: &Value) -> Value {
    if let Value::String(text) = value
        && (text.trim_start().starts_with('[') || text.trim_start().starts_with('{'))
        && let Ok(decoded) = serde_json::from_str(text)
    {
        return decoded;
    }
    value.clone()
}

fn context(b: &mut Builder<'_, '_>, table: &str, keys: &[&str]) {
    b.extra.insert("Table".into(), json!(table));
    for key in keys {
        if let Some((actual, value)) = field(b.value, key).filter(|(_, value)| !value.is_null()) {
            let value = if matches!(*key, "DailyAccesses" | "GoogleAnalytics" | "RedirectChain") {
                structured(value)
            } else {
                value.clone()
            };
            b.extra.insert(actual.into(), compact(&value, 0));
        }
    }
}

fn identity(b: &mut Builder<'_, '_>, kind: &str, keys: &[&str]) {
    let parts = keys
        .iter()
        .filter_map(|key| {
            let v = text(b.value, &[*key]);
            (!v.is_empty()).then(|| format!("{key}={v}"))
        })
        .collect::<Vec<_>>();
    b.id = format!(
        "{}:{kind}:{}",
        b.artifact,
        if parts.is_empty() {
            b.id.clone()
        } else {
            fingerprint(&parts.iter().map(String::as_str).collect::<Vec<_>>())
        }
    );
}

fn times(b: &mut Builder<'_, '_>, fields: &[(&str, &str, &str)]) {
    for (field, label, role) in fields {
        b.named(&[*field], label, role, true);
    }
}

pub(super) fn browser(b: &mut Builder<'_, '_>) {
    let table = table(
        b,
        &[
            ("History", &["VisitTime", "LastVisitTime"]),
            ("Downloads", &["DownloadID", "StartTime"]),
            ("Cookies", &["Host", "Created", "LastAccessed"]),
            ("FormHistory", &["FirstUsed", "RemovedTime"]),
        ],
    );
    context(
        b,
        &table,
        &[
            "Browser",
            "Profile",
            "URL",
            "Title",
            "RecordType",
            "Transition",
            "VisitCount",
            "TypedCount",
            "VisitDuration",
            "PageSource",
            "TargetPath",
            "CurrentPath",
            "RedirectChain",
            "Referrer",
            "MimeType",
            "ReceivedBytes",
            "TotalBytes",
            "State",
            "DangerType",
            "InterruptReason",
            "Opened",
            "FileDeletedByUser",
            "Host",
            "Name",
            "Secure",
            "HttpOnly",
            "Persistent",
            "GoogleAnalytics",
            "FieldName",
            "Count",
            "GUID",
        ],
    );
    match table.as_str() {
        "History" => {
            b.path = text(b.value, &["URL"]);
            identity(
                b,
                &format!("History:{}", text(b.value, &["RecordType"])),
                &["VisitID", "URL"],
            );
            times(
                b,
                &[
                    ("VisitTime", "Browser recorded visit", "browser_visit"),
                    (
                        "LastVisitTime",
                        "Browser page last-visit metadata",
                        "browser_page_metadata",
                    ),
                ],
            );
        }
        "Downloads" => {
            b.path = text(b.value, &["TargetPath", "CurrentPath", "URL"]);
            identity(b, "Downloads", &["DownloadID", "TargetPath", "URL"]);
            times(
                b,
                &[
                    ("StartTime", "Browser download start", "download_activity"),
                    (
                        "EndTime",
                        "Browser download end metadata",
                        "download_activity",
                    ),
                ],
            );
        }
        "Cookies" => {
            b.path = format!(
                "{}{}; {}",
                text(b.value, &["Host"]),
                text(b.value, &["Path"]),
                text(b.value, &["Name"])
            );
            identity(b, "Cookies", &["RowID", "Host", "Name", "Path"]);
            times(
                b,
                &[
                    ("Created", "Browser cookie creation", "cookie_metadata"),
                    (
                        "LastAccessed",
                        "Browser cookie last-access metadata",
                        "cookie_metadata",
                    ),
                    (
                        "Expires",
                        "Browser cookie configured expiry",
                        "configuration_metadata",
                    ),
                ],
            );
        }
        "FormHistory" => {
            b.path = text(b.value, &["FieldName", "GUID"]);
            context(b, &table, &["Value"]);
            identity(b, "FormHistory", &["RowID", "GUID", "FieldName", "Value"]);
            times(
                b,
                &[
                    (
                        "FirstUsed",
                        "Browser form recorded first use",
                        "form_activity",
                    ),
                    (
                        "LastUsed",
                        "Browser form recorded last use",
                        "form_activity",
                    ),
                    (
                        "RemovedTime",
                        "Browser form deletion tombstone",
                        "deletion_metadata",
                    ),
                ],
            );
        }
        _ => {}
    }
}

pub(super) fn webcache(b: &mut Builder<'_, '_>) {
    let table = table(
        b,
        &[
            ("Downloads", &["DownloadID"]),
            ("Cookies", &["CookieTable"]),
            ("Containers", &["LastScavengeTime"]),
            ("Entries", &["ResponseHeaders"]),
            ("History", &["AccessedTime", "Title"]),
        ],
    );
    context(
        b,
        &table,
        &[
            "Package",
            "Container",
            "ContainerID",
            "URL",
            "Title",
            "Account",
            "Filename",
            "FilePath",
            "TargetPath",
            "CurrentPath",
            "Referrer",
            "Publisher",
            "AccessCount",
            "SyncCount",
            "EntryType",
            "Flags",
            "RedirectURL",
            "Host",
            "Name",
            "Directory",
            "CookieTable",
            "TotalBytes",
        ],
    );
    b.path = text(
        b.value,
        &["TargetPath", "FilePath", "URL", "Host", "Directory", "Name"],
    );
    identity(
        b,
        &table,
        &[
            "EntryID",
            "DownloadID",
            "ContainerID",
            "URL",
            "Host",
            "Name",
            "Path",
        ],
    );
    match table.as_str() {
        "History" | "Entries" => times(
            b,
            &[
                (
                    "AccessedTime",
                    "WebCache stored access time",
                    "webcache_metadata",
                ),
                (
                    "ModifiedTime",
                    "WebCache stored modification time",
                    "webcache_metadata",
                ),
                (
                    "CreationTime",
                    "WebCache entry creation",
                    "webcache_metadata",
                ),
                (
                    "ExpiryTime",
                    "WebCache configured expiry",
                    "configuration_metadata",
                ),
                (
                    "SyncTime",
                    "WebCache stored sync time",
                    "cache_housekeeping",
                ),
            ],
        ),
        "Downloads" => times(
            b,
            &[
                ("StartTime", "WebCache download start", "download_activity"),
                (
                    "AccessedTime",
                    "WebCache download entry access metadata",
                    "webcache_metadata",
                ),
            ],
        ),
        "Cookies" => times(
            b,
            &[
                (
                    "LastModified",
                    "WebCache cookie modification",
                    "cookie_metadata",
                ),
                (
                    "Expires",
                    "WebCache cookie configured expiry",
                    "configuration_metadata",
                ),
            ],
        ),
        "Containers" => times(
            b,
            &[
                (
                    "LastAccessTime",
                    "WebCache container last access",
                    "cache_housekeeping",
                ),
                (
                    "LastScavengeTime",
                    "WebCache container scavenging",
                    "cache_housekeeping",
                ),
            ],
        ),
        _ => {}
    }
}

pub(super) fn outlook(b: &mut Builder<'_, '_>) {
    let table = table(
        b,
        &[
            ("Properties", &["PropertyTag", "Type", "Value"]),
            ("Folders", &["FolderID"]),
            ("Attachments", &["Method", "Index", "DataSize"]),
            ("Recipients", &["RecipientType"]),
            ("Contacts", &["GivenName"]),
            ("Calendar", &["GlobalObjectID"]),
            ("Tasks", &["PercentComplete"]),
            ("Items", &["MessageClass"]),
            ("Files", &["FileType"]),
        ],
    );
    context(
        b,
        &table,
        &[
            "FolderPath",
            "ItemID",
            "FolderID",
            "ParentID",
            "Index",
            "Scope",
            "Hidden",
            "EmbeddedIn",
            "ItemType",
            "MessageClass",
            "Subject",
            "SenderName",
            "SenderAddress",
            "SenderSMTP-Address",
            "To",
            "Cc",
            "Bcc",
            "InternetMessageID",
            "InReplyTo",
            "Read",
            "Flags",
            "Filename",
            "Pathname",
            "SHA256",
            "MimeType",
            "EmbeddedSubject",
            "Method",
            "PropertyTag",
            "PropertyName",
            "Type",
            "DisplayName",
            "Organizer",
            "Recurring",
            "AllDay",
            "BusyStatus",
            "Complete",
            "Owner",
            "Status",
        ],
    );
    b.path = text(
        b.value,
        &[
            "Pathname",
            "Filename",
            "Subject",
            "DisplayName",
            "FolderPath",
            "Name",
        ],
    );
    let item = matches!(table.as_str(), "Items" | "Contacts" | "Calendar" | "Tasks");
    identity(
        b,
        if item { "Item" } else { &table },
        &[
            "ItemID",
            "FolderID",
            "Index",
            "Scope",
            "PropertyTag",
            "EmbeddedIn",
        ],
    );
    if matches!(table.as_str(), "Folders" | "Attachments") || item {
        let object = match table.as_str() {
            "Folders" => "folder",
            "Attachments" => "attachment",
            _ => "item",
        };
        b.named(
            &["CreationTime"],
            &format!("Outlook {object} creation"),
            "outlook_object_metadata",
            true,
        );
        b.named(
            &["LastModifiedTime"],
            &format!("Outlook {object} last modification"),
            "outlook_object_metadata",
            true,
        );
    }
    match table.as_str() {
        "Items" => times(
            b,
            &[
                (
                    "SubmitTime",
                    "Outlook message submission",
                    "message_submission",
                ),
                (
                    "DeliveryTime",
                    "Outlook message delivery",
                    "message_delivery",
                ),
            ],
        ),
        "Calendar" => times(
            b,
            &[
                (
                    "StartTime",
                    "Outlook calendar scheduled start",
                    "scheduled_time",
                ),
                (
                    "EndTime",
                    "Outlook calendar scheduled end",
                    "scheduled_time",
                ),
                (
                    "ReminderTime",
                    "Outlook calendar scheduled reminder",
                    "scheduled_time",
                ),
            ],
        ),
        "Tasks" => times(
            b,
            &[
                (
                    "StartTime",
                    "Outlook task configured start",
                    "scheduled_time",
                ),
                ("DueTime", "Outlook task due date", "scheduled_time"),
                (
                    "CompletedTime",
                    "Outlook task recorded completion",
                    "task_metadata",
                ),
                (
                    "ReminderTime",
                    "Outlook task scheduled reminder",
                    "scheduled_time",
                ),
            ],
        ),
        "Properties" => {
            let ty = text(b.value, &["Type"]);
            if matches!(ty.as_str(), "PtypTime" | "PtypFloatingTime") {
                b.named(
                    &["Value"],
                    "Outlook typed time property",
                    "outlook_property_metadata",
                    true,
                );
            } else if matches!(ty.as_str(), "PtypMultipleTime" | "PtypMultipleFloatingTime") {
                let raw = get(b.value, &["Value"])
                    .map(structured)
                    .unwrap_or(Value::Null);
                if let Some(values) = raw.as_array() {
                    for (index, value) in values.iter().enumerate() {
                        b.emit(
                            value,
                            &format!("Value[{index}]"),
                            "Outlook typed time property",
                            "outlook_property_metadata",
                            &b.path.clone(),
                            &format!("{}:{index}", b.id),
                            true,
                        );
                    }
                }
            }
        }
        _ => {}
    }
}

pub(super) fn ual(b: &mut Builder<'_, '_>) {
    let mut table = text(b.value, &["Table"]);
    if table.is_empty() {
        let stem = b
            .ctx
            .parsed_file
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("");
        if let Some(name) = stem.strip_prefix("UAL-") {
            table = name
                .rsplit_once("-Source")
                .filter(|(_, suffix)| {
                    !suffix.is_empty() && suffix.bytes().all(|c| c.is_ascii_digit())
                })
                .map_or(name, |(name, _)| name)
                .into();
        }
    }
    table = match table.as_str() {
        "Clients" => "CLIENTS",
        "RoleAccess" => "ROLE_ACCESS",
        "DNS" => "DNS",
        "VirtualMachines" => "VIRTUALMACHINES",
        "SystemIdentity" => "SYSTEM_IDENTITY",
        "ChainedDatabases" => "CHAINED_DATABASES",
        "Roles" => "ROLE_IDS",
        other => other,
    }
    .into();
    context(
        b,
        &table,
        &[
            "RoleGuid",
            "RoleName",
            "TenantId",
            "Address",
            "ClientName",
            "AuthenticatedUserName",
            "TotalAccesses",
            "DailyAccesses",
            "HostName",
            "VMName",
            "VMID",
            "VmGuid",
            "BiosGuid",
            "OSVersion",
            "OSProductType",
        ],
    );
    b.user = text(b.value, &["AuthenticatedUserName", "User", "UserName"]);
    b.path = text(b.value, &["Address", "ClientName", "HostName", "VMName"]);
    identity(
        b,
        &table,
        &[
            "RoleGuid",
            "TenantId",
            "Address",
            "AuthenticatedUserName",
            "ClientName",
            "VMID",
            "VmGuid",
            "BiosGuid",
        ],
    );
    times(
        b,
        &[
            (
                "LastSeenActive",
                "UAL virtual machine last-seen metadata",
                "virtual_machine_metadata",
            ),
            (
                "FirstAccess",
                "UAL recorded first access",
                "ual_access_metadata",
            ),
            (
                "LastAccess",
                "UAL recorded last access",
                "ual_access_metadata",
            ),
            (
                "InsertDate",
                "UAL database record insertion",
                "database_metadata",
            ),
            (
                "CreationTime",
                "UAL record creation metadata",
                "database_metadata",
            ),
            (
                "FirstSeen",
                "UAL first-seen metadata",
                "ual_access_metadata",
            ),
            ("LastSeen", "UAL last-seen metadata", "ual_access_metadata"),
            (
                "OSLastBootUpTime",
                "UAL stored operating-system boot time",
                "system_metadata",
            ),
        ],
    );
    // DailyAccesses contains dates and counts, not precise access instants. Preserve it in
    // Details instead of inventing midnight logons or treating access counts as FILETIMEs.
}

/// The Program Compatibility Assistant's logs: a program's last launch from the launch
/// dictionary, and each compatibility event of the general databases at the time written (UTC).
/// An abnormal exit shows the program ran; a launch time is only the last of its launches.
pub(super) fn pca(b: &mut Builder<'_, '_>) {
    for key in [
        "Log",
        "EventType",
        "RecordType",
        "PathUser",
        "Description",
        "Vendor",
        "Version",
        "ProgramID",
        "ExitCode",
        "Message",
        "Line",
        "Problems",
    ] {
        if let Some((actual, value)) = field(b.value, key).filter(|(_, value)| {
            !value.is_null()
                && value.as_str() != Some("")
                && value.as_array().is_none_or(|items| !items.is_empty())
        }) {
            b.extra.insert(actual.into(), compact(value, 0));
        }
    }
    let event = text(b.value, &["EventType"]);
    b.user = text(b.value, &["PathUser"]);
    b.path = text(b.value, &["Path"]);
    b.id = format!("Line:{}:{event}:{}", text(b.value, &["Line"]), b.source);
    let (label, role) = match event.as_str() {
        "LastLaunch" => ("PCA last launch", "execution"),
        "AbnormalExit" => ("PCA abnormal process exit", "execution"),
        "InstallerFailed" => ("PCA installer failed", "compatibility"),
        "DriverBlocked" => ("PCA driver blocked", "compatibility"),
        "PcaResolve" => ("PCA resolve called", "compatibility"),
        _ => ("PCA compatibility event", "compatibility"),
    };
    b.named(&["Time"], label, role, true);
}

/// DPAPI (`parse-dpapi`): a Credential Manager or vault credential at its last write (UTC, set
/// when the credential was saved or changed), and a Preferred file at its master key's expiry
/// (UTC, about 90 days after Windows made the key). Master keys, CREDHIST, Wi-Fi profiles and
/// browser keys have no time of their own. The event ID and Details are built here from named
/// fields only, so no event ever holds the Secret column, even from output written with
/// `--reveal`.
pub(super) fn dpapi(b: &mut Builder<'_, '_>) {
    let kind = text(b.value, &["RecordType"]);
    b.id = format!("DPAPI:{kind}:{}", b.source);
    b.extra.clear();
    for key in [
        "Decrypted",
        "KeySource",
        "Reason",
        "MasterKeyGUID",
        "UserSID",
        "Target",
        "TargetAlias",
        "Identity",
        "CredentialType",
        "Persist",
        "Comment",
        "Schema",
        "Name",
        "Description",
        "Problems",
    ] {
        if let Some((actual, value)) = field(b.value, key).filter(|(_, value)| {
            !value.is_null()
                && value.as_str() != Some("")
                && value.as_array().is_none_or(|items| !items.is_empty())
        }) {
            b.extra.insert(actual.into(), compact(value, 0));
        }
    }
    // Without the key, a credential's target is still encrypted: the file stands for it.
    let target = Some(text(b.value, &["Target"]))
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| text(b.value, &["SourceFile"]));
    match kind.as_str() {
        "Credential" => {
            b.path = target;
            b.named(
                &["LastWritten"],
                "Credential Manager credential last written",
                "credential_write",
                true,
            );
        }
        "VaultCredential" => {
            b.path = target;
            b.named(
                &["LastWritten"],
                "Vault credential last written",
                "credential_write",
                true,
            );
        }
        "MasterKey" => {
            b.path = text(b.value, &["MasterKeyGUID"]);
            b.named(
                &["PreferredExpiryTime"],
                "DPAPI preferred master key expires",
                "master_key_expiry",
                true,
            );
        }
        _ => {}
    }
}

/// CryptoAPI's URL cache (`parse-file cryptnet-url-cache`): each entry at its last sync time,
/// when Windows last downloaded or revalidated the URL (UTC). The other times describe the
/// server's file (Last-Modified) or the CRL or OCSP response (this and next update), not activity
/// on this computer, so they stay in Details. A Content file without a MetaData file has no time.
pub(super) fn cryptnet_url_cache(b: &mut Builder<'_, '_>) {
    for key in [
        "Host",
        "Package",
        "ObjectType",
        "ContentKind",
        "ContentSize",
        "MD5",
        "SHA1",
        "SHA256",
        "ETag",
        "LastModified",
        "MaxAge",
        "ResponseType",
        "ResponseFlags",
        "ThisUpdate",
        "NextUpdate",
        "PublishTime",
        "PreFetchStatus",
        "ExpireTime",
        "FlushExemptSeconds",
        "ProxyID",
        "NameMatchesURL",
        "ContentFile",
        "Problems",
    ] {
        if let Some((actual, value)) = field(b.value, key).filter(|(_, value)| {
            !value.is_null()
                && value.as_str() != Some("")
                && value.as_array().is_none_or(|items| !items.is_empty())
        }) {
            b.extra.insert(actual.into(), compact(value, 0));
        }
    }
    b.user = text(b.value, &["Profile"]);
    b.path = text(b.value, &["URL"]);
    b.id = format!("CryptnetUrlCache:{}", b.source);
    b.named(
        &["LastSyncTime"],
        "CryptnetUrlCache download or revalidation",
        "download_activity",
        true,
    );
}

/// Thumbnail caches (`parse-file thumbcache`): only Windows Vista's index keeps a time, the last
/// modification of the thumbnail's source file as the index recorded it. The entries of later
/// versions have no time and stay in the parsed input only.
pub(super) fn thumbcache(b: &mut Builder<'_, '_>) {
    for key in [
        "Cache",
        "CacheID",
        "Identifier",
        "Extension",
        "ImageType",
        "Width",
        "Height",
        "DataSize",
        "SHA256",
        "ImageFile",
        "IndexCaches",
        "WrittenBy",
        "Problems",
    ] {
        if let Some((actual, value)) = field(b.value, key).filter(|(_, value)| {
            !value.is_null()
                && value.as_str() != Some("")
                && value.as_array().is_none_or(|items| !items.is_empty())
        }) {
            b.extra.insert(actual.into(), compact(value, 0));
        }
    }
    b.path = String::new();
    b.id = format!(
        "Thumbcache:{}:{}",
        text(b.value, &["SourceFile"]),
        text(b.value, &["Offset"])
    );
    b.named(
        &["FileModified"],
        "Thumbnail source file last modified (Windows Vista thumbnail index)",
        "file_metadata",
        true,
    );
}

/// BITS jobs (`parse-ese bits`): each file of a job at the job's creation, last modification
/// and transfer completion, the times BITS stored for the job (UTC). The time of the file at its
/// source describes the server's copy, not activity on this computer, so it stays in Details. A
/// record carved from the database keeps its offset in the event ID, so that it never folds into
/// the current job it may repeat.
pub(super) fn bits(b: &mut Builder<'_, '_>) {
    for key in [
        "JobName",
        "Description",
        "JobID",
        "JobType",
        "State",
        "Priority",
        "OwnerSID",
        "OwnerIntegrity",
        "OwnerElevated",
        "CreatorProgram",
        "NotifyCommandLine",
        "NotifyFlags",
        "FileCount",
        "FileIndex",
        "FileID",
        "LocalName",
        "TempName",
        "BytesTotal",
        "BytesTransferred",
        "SourceFileTime",
        "ReplyFile",
        "HttpMethod",
        "ProxyUsage",
        "ProxyList",
        "ProxyBypassList",
        "CustomHeaders",
        "ErrorCode",
        "ErrorContext",
        "TransientErrorCount",
        "Record",
        "Page",
        "Offset",
        "Problems",
    ] {
        if let Some((actual, value)) = field(b.value, key).filter(|(_, value)| {
            !value.is_null()
                && value.as_str() != Some("")
                && value.as_array().is_none_or(|items| !items.is_empty())
        }) {
            b.extra.insert(actual.into(), compact(value, 0));
        }
    }
    b.user = text(b.value, &["User", "OwnerSID"]);
    b.path = text(b.value, &["RemoteName", "LocalName", "JobName"]);
    b.id = format!(
        "BITS:{}:Job:{}:File:{}:{}:{}",
        text(b.value, &["Record"]),
        text(b.value, &["JobID"]),
        text(b.value, &["FileIndex", "FileID"]),
        text(b.value, &["Offset"]),
        b.source
    );
    b.named(
        &["CreationTime"],
        "BITS job created",
        "recorded_activity",
        true,
    );
    b.named(
        &["ModificationTime"],
        "BITS job last modified",
        "activity_metadata",
        true,
    );
    let role = match text(b.value, &["JobType"]).as_str() {
        "Download" => "download_activity",
        "Upload" | "UploadReply" => "upload_activity",
        _ => "transfer_activity",
    };
    b.named(
        &["TransferCompletionTime"],
        "BITS job transfer completed",
        role,
        true,
    );
}

/// AD CS certificate requests (`parse-ese certlog`): the CA's own times for a request, in UTC:
/// when it received the request, when it issued, denied or failed it, and when an administrator
/// revoked the certificate. The time a revocation takes effect, which the administrator chooses
/// and can set in the past, and the certificate's validity stay in the details.
pub(super) fn certlog(b: &mut Builder<'_, '_>) {
    if field(b.value, "CRL-RowID").is_some() {
        // The scheduled next publication, the validity interval and the estimated
        // propagation time do not show that an action took place.
        b.id = format!("CertLog:CRL:{}:{}", b.source, text(b.value, &["CRL-RowID"]));
        b.path = text(b.value, &["IssuerDN"]);
        for key in [
            "CRL-RowID",
            "CRL-Number",
            "CA-KeyID",
            "Kind",
            "MinBase",
            "PartitionIndex",
            "EntryCount",
            "PublishAttempts",
            "PublishFlags",
            "PublishStatusCode",
            "PublishError",
            "SHA256",
            "Problems",
        ] {
            if let Some((actual, value)) =
                field(b.value, key).filter(|(_, v)| !v.is_null() && v.as_str() != Some(""))
            {
                b.extra.insert(actual.into(), compact(value, 0));
            }
        }
        b.named(
            &["ThisPublishTime"],
            "AD CS CRL publication attempt",
            "crl_publication",
            true,
        );
        if text(b.value, &["LastPublishTime"]) != text(b.value, &["ThisPublishTime"]) {
            b.named(
                &["LastPublishTime"],
                "AD CS CRL last publication attempt",
                "crl_last_publication",
                true,
            );
        }
        return;
    }
    for key in [
        "RequestID",
        "Disposition",
        "Caller",
        "Template",
        "SubjectDN",
        "SanUPN",
        "SanDNS",
        "SanSID",
        "ExtensionSID",
        "ClientAuthentication",
        "IdentityNotes",
        "SerialNumber",
        "NotBefore",
        "NotAfter",
        "CertificateHash",
        "RevocationEffectiveTime",
        "RevocationReason",
        "StatusCode",
        "Problems",
    ] {
        if let Some((actual, value)) = field(b.value, key).filter(|(_, value)| {
            !value.is_null()
                && value.as_str() != Some("")
                && value.as_array().is_none_or(|items| !items.is_empty())
        }) {
            b.extra.insert(actual.into(), compact(value, 0));
        }
    }
    // The first name of a list: an array in JSON, `|` between the names in CSV.
    let first = |key: &str| match field(b.value, key) {
        Some((_, Value::Array(items))) => items.first().map(string).unwrap_or_default(),
        Some((_, value)) => string(value).split('|').next().unwrap_or("").to_string(),
        None => String::new(),
    };
    b.user = text(b.value, &["Requester"]);
    b.path = [
        first("SanUPN"),
        first("SanDNS"),
        text(b.value, &["SubjectDN"]),
    ]
    .into_iter()
    .find(|name| !name.is_empty())
    .unwrap_or_default();
    b.id = format!("CertLog:{}:{}", b.source, text(b.value, &["RequestID"]));
    b.named(
        &["SubmittedTime"],
        "AD CS certificate request submitted",
        "request_submitted",
        true,
    );
    let (label, role) = match text(b.value, &["DispositionValue"]).as_str() {
        "20" | "21" => ("AD CS certificate issued", "certificate_issued"),
        "30" => ("AD CS certificate request failed", "request_failed"),
        "31" => ("AD CS certificate request denied", "request_denied"),
        _ => ("AD CS certificate request resolved", "request_resolved"),
    };
    b.named(&["ResolvedTime"], label, role, true);
    b.named(
        &["RevokedTime"],
        "AD CS certificate revoked",
        "certificate_revoked",
        true,
    );
}

/// WMI stores FILETIMEs in its class and instance headers. Their precise lifecycle
/// meanings are undocumented. Keep their positions distinct and never turn them
/// into registration, execution, or trigger times.
pub(super) fn wmi_repository(b: &mut Builder<'_, '_>) {
    let kind = text(b.value, &["RecordType"]);
    context(
        b,
        &kind,
        &[
            "State",
            "Class",
            "SuperClass",
            "Namespace",
            "ChildNamespace",
            "Name",
            "CreatorSID",
            "EventNamespace",
            "QueryLanguage",
            "Query",
            "CommandLineTemplate",
            "ExecutablePath",
            "ScriptingEngine",
            "ScriptFileName",
            "Filter",
            "FilterStatus",
            "FilterRecordID",
            "Consumer",
            "ConsumerStatus",
            "ConsumerRecordID",
            "MappingFile",
            "MappingGeneration",
            "RecordID",
            "IndexPage",
            "Offset",
            "Size",
            "Problems",
        ],
    );
    b.id = format!("WMI:{}:{}", b.source, text(b.value, &["RecordID"]));
    if kind == "Class" {
        b.named(
            &["ClassTimeUTC"],
            "WMI class definition header time",
            "configuration_metadata",
            true,
        );
    } else if matches!(
        kind.as_str(),
        "Namespace" | "Instance" | "Filter" | "Consumer" | "Binding"
    ) {
        times(
            b,
            &[
                (
                    "InstanceTime1UTC",
                    "WMI instance header time 1",
                    "configuration_metadata",
                ),
                (
                    "InstanceTime2UTC",
                    "WMI instance header time 2",
                    "configuration_metadata",
                ),
            ],
        );
    }
}

/// Scheduled tasks (`parse-file scheduled-tasks`): each action at its task's registration date,
/// which the task's author or the program that registered it wrote and which can be missing or
/// set to any value, and a `.job` file's task at its most recent run, which the Task Scheduler
/// service recorded (the file keeps only that run). A date without an offset is the computer's
/// local time and needs `--assume-offset`; a `.job` file's last run time is always local time.
/// Trigger boundaries are schedules, not events, and never become events; a task with neither
/// time stays in the parsed input only.
pub(super) fn scheduled_tasks(b: &mut Builder<'_, '_>) {
    for key in [
        "RegistrationTimeZone",
        "LastRunTimeZone",
        "Enabled",
        "Hidden",
        "ActionIndex",
        "ActionCount",
        "ActionType",
        "Command",
        "Args",
        "WorkingDirectory",
        "COM-ClassID",
        "ActionData",
        "UserSource",
        "LogonType",
        "RunLevel",
        "Triggers",
        "ExitCode",
        "Status",
        "Author",
        "Description",
        "URI",
        "PathMatchesURI",
        "TaskSource",
        "Format",
        "Problems",
    ] {
        if let Some((actual, value)) = field(b.value, key).filter(|(_, value)| {
            !value.is_null()
                && value.as_str() != Some("")
                && value.as_array().is_none_or(|items| !items.is_empty())
                && value.as_object().is_none_or(|items| !items.is_empty())
        }) {
            b.extra.insert(actual.into(), compact(value, 0));
        }
    }
    b.user = text(b.value, &["User"]);
    b.path = text(b.value, &["TaskName"]);
    b.id = format!(
        "ScheduledTask:{}:Action:{}:{}",
        b.path,
        text(b.value, &["ActionIndex"]),
        b.source
    );
    b.named(
        &["RegistrationDate"],
        "Scheduled task registration date (as written in the task)",
        "configuration_metadata",
        false,
    );
    b.named(
        &["LastRunTime"],
        "Scheduled task last recorded run (.job file)",
        "execution",
        false,
    );
}

/// Windows Firewall logs (`parse-file firewall`): every line at the time Windows wrote it. The
/// header says the times are the computer's local time, written without an offset, so they need
/// `--assume-offset` (a log whose header says UTC is read as UTC). Every line is an event, allowed
/// connections included: they show which process connected where, or which address connected to
/// this computer, and Windows caps each log at its maximum size (4 MB by default, 32 MB at most)
/// and keeps one older copy. A line without a valid time stays in the parsed input only.
pub(super) fn firewall(b: &mut Builder<'_, '_>) {
    for key in [
        "Action",
        "Protocol",
        "SourceIP",
        "SourcePort",
        "DestinationIP",
        "DestinationPort",
        "Direction",
        "ProcessID",
        "Size",
        "TcpFlags",
        "TcpSyn",
        "TcpAck",
        "TcpWin",
        "IcmpType",
        "IcmpCode",
        "Info",
        "Details",
        "TimeZone",
        "Line",
        "LinePart",
        "Problems",
    ] {
        if let Some((actual, value)) = field(b.value, key).filter(|(_, value)| {
            !value.is_null()
                && value.as_str() != Some("")
                && value.as_array().is_none_or(|items| !items.is_empty())
                && value.as_object().is_none_or(|items| !items.is_empty())
        }) {
            b.extra.insert(actual.into(), compact(value, 0));
        }
    }
    let action = text(b.value, &["Action"]);
    let direction = text(b.value, &["Direction"]);
    // `TCP 192.0.2.8:49182 -> 192.0.2.10:5985`, an IPv6 address in brackets before its port.
    let endpoint = |address: &str, port: &str| match (address, port) {
        ("", "") => String::new(),
        (address, "") => address.to_owned(),
        (address, port) if address.contains(':') => format!("[{address}]:{port}"),
        (address, port) => format!("{address}:{port}"),
    };
    let source = endpoint(
        &text(b.value, &["SourceIP"]),
        &text(b.value, &["SourcePort"]),
    );
    let destination = endpoint(
        &text(b.value, &["DestinationIP"]),
        &text(b.value, &["DestinationPort"]),
    );
    b.path = match (source.is_empty(), destination.is_empty()) {
        (true, true) => String::new(),
        _ => format!("{} {source} -> {destination}", text(b.value, &["Protocol"]))
            .trim()
            .to_owned(),
    };
    // NUL-separated records can have the same timestamp and action. Keep their source
    // coordinates distinct so sorting never consolidates separate packets.
    let line = text(b.value, &["Line"]);
    let part = text(b.value, &["LinePart"]);
    b.id = if part.is_empty() {
        format!("Line:{line}:{}", b.source)
    } else {
        format!("Line:{line}:Part:{part}:{}", b.source)
    };
    let (label, role) = match (
        action.to_ascii_uppercase().as_str(),
        direction.to_ascii_uppercase().as_str(),
    ) {
        ("ALLOW", "SEND") => (
            "Windows Firewall allowed outbound connection".to_owned(),
            "network_connection",
        ),
        ("ALLOW", "RECEIVE") => (
            "Windows Firewall allowed inbound connection".to_owned(),
            "network_connection",
        ),
        ("DROP", "SEND") => (
            "Windows Firewall dropped outbound packet".to_owned(),
            "network_block",
        ),
        ("DROP", "RECEIVE") => (
            "Windows Firewall dropped inbound packet".to_owned(),
            "network_block",
        ),
        ("DROP", "FORWARD") => (
            "Windows Firewall dropped forwarded packet".to_owned(),
            "network_block",
        ),
        ("DROP", _) => (
            "Windows Firewall dropped packet".to_owned(),
            "network_block",
        ),
        ("INFO-EVENTS-LOST", _) => (
            "Windows Firewall could not log every event".to_owned(),
            "observation",
        ),
        (other, _) => (
            format!("Windows Firewall {action} {direction}")
                .trim()
                .to_owned(),
            if matches!(other, "ALLOW" | "OPEN" | "OPEN-INBOUND" | "CLOSE") {
                "network_connection"
            } else {
                "observation"
            },
        ),
    };
    b.named(&["Time"], &label, role, false);
}

/// Windows 11 Notepad's tabs (`parse-file notepad-tabs`): a file tab at the file's last write
/// time as Notepad last read or saved it (UTC), which it keeps only while the tab has unsaved
/// changes. It is the file's time, not when the tab was opened or edited. Untitled tabs, file
/// tabs without unsaved changes and window records have no time and stay in the parsed input.
pub(super) fn notepad_tabs(b: &mut Builder<'_, '_>) {
    for key in [
        "TabType",
        "TabStatus",
        "SavedFileSize",
        "FileSHA256",
        "Encoding",
        "LineEndings",
        "Text",
        "UnsavedChunks",
        "DeletedText",
        "WindowID",
        "TabPosition",
        "IsActiveTab",
        "StateFile",
        "Problems",
    ] {
        if let Some((actual, value)) = field(b.value, key).filter(|(_, value)| {
            !value.is_null()
                && value.as_str() != Some("")
                && value.as_array().is_none_or(|items| !items.is_empty())
        }) {
            b.extra.insert(actual.into(), compact(value, 0));
        }
    }
    b.user = text(b.value, &["User"]);
    b.path = text(b.value, &["FilePath"]);
    b.id = format!("NotepadTab:{}:{}", text(b.value, &["TabID"]), b.source);
    if text(b.value, &["RecordType"]) == "Tab" {
        b.named(
            &["FileModified"],
            "Notepad tab stored file modification",
            "target_metadata",
            true,
        );
    }
}

/// PowerShell transcripts (`parse-file powershell-transcript`): each session's start and end, and
/// each command at the start time PowerShell wrote for it. The times are the computer's local
/// time without an offset, so they need `--assume-offset`. A command without a start time (no
/// invocation header) stays in the parsed input only.
pub(super) fn powershell_transcript(b: &mut Builder<'_, '_>) {
    for key in [
        "EntryType",
        "Session",
        "SessionStart",
        "Prompt",
        "Location",
        "RemoteComputer",
        "Command",
        "Output",
        "RunAsUser",
        "ConfigurationName",
        "Machine",
        "OperatingSystem",
        "HostApplication",
        "ProcessID",
        "PowerShellVersion",
        "PowerShellEdition",
        "Details",
        "TimeZone",
        "FirstLine",
        "LastLine",
        "Problems",
    ] {
        if let Some((actual, value)) = field(b.value, key).filter(|(_, value)| {
            !value.is_null()
                && value.as_str() != Some("")
                && value.as_array().is_none_or(|items| !items.is_empty())
                && value.as_object().is_none_or(|items| !items.is_empty())
        }) {
            b.extra.insert(actual.into(), compact(value, 0));
        }
    }
    let kind = text(b.value, &["EntryType"]);
    b.user = text(b.value, &["User", "RunAsUser"]);
    b.id = format!("Line:{}:{kind}:{}", text(b.value, &["FirstLine"]), b.source);
    let (label, role) = match kind.as_str() {
        "TranscriptStart" => {
            b.path = text(b.value, &["HostApplication"]);
            ("PowerShell transcript start", "session_start")
        }
        "TranscriptEnd" => ("PowerShell transcript end", "session_end"),
        "Command" | "InvocationHeader" => {
            b.path = text(b.value, &["Command"]);
            if kind == "InvocationHeader" || b.path.trim().is_empty() {
                (
                    "PowerShell invocation header (command missing)",
                    "observation",
                )
            } else {
                ("PowerShell command (transcript)", "execution")
            }
        }
        _ => ("PowerShell transcript output", "output"),
    };
    b.named(&["Time"], label, role, false);
}

/// Unix shell and REPL histories (`parse-file shell-history`): each command at the time the shell
/// wrote for it (bash's time stamp lines, zsh's EXTENDED_HISTORY start time, fish's `when`), in
/// UTC, and a fish command run more than once also at its first run (`added_when`). A bash time
/// stamp line without a command is an observation. A command without a time stays in the parsed
/// input only.
pub(super) fn shell_history(b: &mut Builder<'_, '_>) {
    for key in [
        "Shell",
        "EntryNumber",
        "LineNumber",
        "Offset",
        "DurationSeconds",
        "FirstRunTime",
        "UserSource",
        "Profile",
        "Distribution",
        "Paths",
        "Problems",
    ] {
        if let Some((actual, value)) = field(b.value, key).filter(|(_, value)| {
            !value.is_null()
                && value.as_str() != Some("")
                && value.as_array().is_none_or(|items| !items.is_empty())
        }) {
            b.extra.insert(actual.into(), compact(value, 0));
        }
    }
    b.user = text(b.value, &["User"]);
    b.path = text(b.value, &["Command"]);
    b.id = format!("ShellHistory:{}:{}", text(b.value, &["Offset"]), b.source);
    if b.path.is_empty() {
        b.named(
            &["Time"],
            "Shell history time stamp without a command",
            "observation",
            true,
        );
        return;
    }
    let shell = match text(b.value, &["Shell"]).as_str() {
        "" => "Shell".to_owned(),
        shell => shell.to_owned(),
    };
    b.named(
        &["Time"],
        &format!("{shell} command (history)"),
        "execution",
        true,
    );
    b.named(
        &["FirstRunTime"],
        &format!("{shell} command first run (history)"),
        "execution",
        true,
    );
}

/// Remote access tool logs (`parse-file remote-access`): each event at the time the tool wrote
/// for it. A time written in UTC or with an offset is an RFC 3339 instant in the parsed output; a
/// local time without an offset needs `--assume-offset`, and a time without a year (Splashtop's
/// `SPLog.txt`) stays untimed in the parsed output. A connection's end is a second event.
pub(super) fn remote_access_logs(b: &mut Builder<'_, '_>) {
    for key in [
        "Tool",
        "EventType",
        "Direction",
        "RemoteID",
        "RemoteName",
        "RemoteAddress",
        "LocalID",
        "LocalAddress",
        "LocalUser",
        "ProfileUser",
        "Authentication",
        "ConnectionType",
        "ConnectionID",
        "FileAction",
        "Detail",
        "TimeWritten",
        "TimeZone",
        "Log",
        "Line",
        "Problems",
    ] {
        if let Some((actual, value)) = field(b.value, key).filter(|(_, value)| {
            !value.is_null()
                && value.as_str() != Some("")
                && value.as_array().is_none_or(|items| !items.is_empty())
        }) {
            b.extra.insert(actual.into(), compact(value, 0));
        }
    }
    let tool = text(b.value, &["Tool"]);
    let event = text(b.value, &["EventType"]);
    b.user = text(b.value, &["LocalUser", "ProfileUser"]);
    b.path = text(
        b.value,
        &[
            "File",
            "RemoteAddress",
            "RemoteID",
            "RemoteName",
            "LocalAddress",
            "LocalID",
        ],
    );
    b.id = format!("Line:{}:{event}:{}", text(b.value, &["Line"]), b.source);
    // `SessionRequest` reads as "session request", `RemoteID` as "remote ID".
    let mut words: Vec<String> = Vec::new();
    let mut lower_before = false;
    for c in event.chars() {
        if c.is_uppercase() && lower_before || words.is_empty() {
            words.push(String::new());
        }
        words.last_mut().unwrap().push(c);
        lower_before = c.is_lowercase();
    }
    let words = words
        .iter()
        .map(|w| {
            if w.len() > 1 && w.chars().all(char::is_uppercase) {
                w.clone()
            } else {
                w.to_lowercase()
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    b.named(
        &["Time"],
        &format!("{tool} {words}"),
        "remote_access",
        false,
    );
    if event == "Connection" {
        b.named(
            &["EndTime"],
            &format!("{tool} connection end"),
            "remote_access",
            false,
        );
    }
}

/// Defender's protection and detection logs: each entry at the time Defender wrote it. A behavior
/// monitoring entry is dated by its process's creation, a resource scan or threat action block by
/// its start (local time), the service log header by its current time. A scan, a detection and a
/// remediation attempt stay separate events; none of them says the program ran or was removed.
pub(super) fn defender_logs(b: &mut Builder<'_, '_>) {
    for key in [
        "Log",
        "EntryType",
        "ThreatName",
        "Process",
        "ProcessID",
        "CommandLine",
        "SHA1",
        "SHA256",
        "Action",
        "Details",
        "TimeZone",
        "Line",
        "Problems",
    ] {
        if let Some((actual, value)) = field(b.value, key).filter(|(_, value)| {
            !value.is_null()
                && value.as_str() != Some("")
                && value.as_array().is_none_or(|items| !items.is_empty())
                && value.as_object().is_none_or(|items| !items.is_empty())
        }) {
            b.extra.insert(actual.into(), compact(value, 0));
        }
    }
    let kind = text(b.value, &["EntryType"]);
    b.path = text(b.value, &["Path", "Process", "CommandLine"]);
    b.id = format!("Line:{}:{kind}:{}", text(b.value, &["Line"]), b.source);
    let (label, role) = match kind.as_str() {
        "EstimatedImpact" => ("Defender scanned files for a process", "security_scan"),
        "ProcessCounts" => ("Defender process scan count", "security_scan"),
        "EmsScan" => ("Defender process memory scan", "security_scan"),
        "ResourceScan" => ("Defender resource scan start", "security_scan"),
        "SdnQuery" => ("Defender cloud lookup", "security_scan"),
        "OriginalFileName" => ("Defender original file name", "security_scan"),
        "FilterCachingDisabled" => ("Defender verdict caching disabled", "security_scan"),
        "BlockedFile" => ("Defender blocked file", "security_scan"),
        "UnsuccessfulScan" => ("Defender file not scanned", "security_scan"),
        "BmTelemetry" => (
            "Process created (Defender behavior monitoring)",
            "security_scan",
        ),
        "DetectionAdd" => ("Defender detection added", "security_detection"),
        "DetectionEvent" => ("Defender detection event", "security_detection"),
        "EmsDetection" => ("Defender process memory detection", "security_detection"),
        "Lowfi" => ("Defender low-fidelity detection", "security_detection"),
        "Threat" => ("Defender threat command line", "security_detection"),
        "DetectionClean" => ("Defender remediation", "security_remediation"),
        "ThreatAction" => ("Defender threat actions start", "security_remediation"),
        "Exclusion" => ("Defender path exclusion", "security_configuration"),
        "ProcessExclusion" => ("Defender process exclusion", "security_configuration"),
        "RtpConfigChange" => (
            "Defender real-time protection configuration change",
            "security_configuration",
        ),
        "RtpPerf" => (
            "Defender real-time protection start",
            "security_configuration",
        ),
        "LogHeader" => ("Defender service log header", "security_product"),
        "ServiceStarted" => ("Defender service started", "security_product"),
        "ServiceStopped" => ("Defender service stopped", "security_product"),
        "Version" => ("Defender versions", "security_product"),
        _ => ("Defender log entry", "security_product"),
    };
    b.named(&["Time"], label, role, false);
}

/// Recycle Bin: when an item was moved to the bin, from its `$I` file. The bin's user (or SID)
/// is the account it was deleted from; the recycled content's presence and the size remain
/// context.
pub(super) fn recycle_bin(b: &mut Builder<'_, '_>) {
    for key in [
        "Format",
        "FormatVersion",
        "FileSize",
        "SID",
        "RecycledFile",
        "RecycledFileFound",
        "Problems",
    ] {
        if let Some((actual, value)) = field(b.value, key).filter(|(_, value)| {
            !value.is_null()
                && value.as_str() != Some("")
                && value.as_array().is_none_or(|items| !items.is_empty())
        }) {
            b.extra.insert(actual.into(), compact(value, 0));
        }
    }
    b.path = text(b.value, &["OriginalPath"]);
    b.id = "IndexFile=$I".into();
    b.named(
        &["DeletedTime"],
        "Recycle Bin deletion (moved to the bin)",
        "deletion",
        true,
    );
}

/// Windows Search index items. The times are what the index stored: the item's file system
/// times as they were when it was indexed, and when the gatherer processed it. An indexed item
/// says nothing about a user opening it, and the index can be stale or filtered.
pub(super) fn windows_search(b: &mut Builder<'_, '_>) {
    context(
        b,
        "Items",
        &[
            "InTables",
            "ItemType",
            "ItemTypeText",
            "Kind",
            "Store",
            "MIMEType",
            "IsFolder",
            "IsDeleted",
            "Size",
            "FileOwner",
            "Title",
            "ItemURL",
            "GatherPath",
            "TargetURL",
            "ActivityApp",
            "ActivityText",
            "ComputerName",
            "Problems",
        ],
    );
    b.path = text(b.value, &["ItemPath", "GatherPath", "ItemURL", "Name"]);
    identity(b, "Item", &["DocumentID", "SourceFile"]);
    times(
        b,
        &[
            (
                "DateModified",
                "Indexed item last modified (file system time recorded by Windows Search)",
                "file_metadata",
            ),
            (
                "DateCreated",
                "Indexed item created (file system time recorded by Windows Search)",
                "file_metadata",
            ),
            (
                "DateAccessed",
                "Indexed item last accessed (file system time recorded by Windows Search)",
                "file_metadata",
            ),
            (
                "GatherTime",
                "Item indexed by Windows Search",
                "search_index_metadata",
            ),
            (
                "DateVisited",
                "Indexed browser history visit (Windows Search)",
                "recorded_activity",
            ),
            (
                "ActivityStartTime",
                "Indexed activity history start (Windows Search)",
                "recorded_activity",
            ),
            (
                "ActivityEndTime",
                "Indexed activity history end (Windows Search)",
                "recorded_activity",
            ),
        ],
    );
    // An item the gatherer crawled without a property-store row keeps only its gatherer time.
    if text(b.value, &["DateModified"]).is_empty() {
        b.named(
            &["GatherLastModified"],
            "Indexed item last modified (gatherer record)",
            "search_index_metadata",
            true,
        );
    }
}

/// Windows Timeline (`ActivitiesCache.db`): an activity's own start and end, the times the
/// service recorded a change to it, when the cloud created it, a pending upload's creation, and
/// the scheduled removals. Synchronized activities can come from another device of the account,
/// so none of these alone shows that something ran on the computer that kept the database.
pub(super) fn activities_cache(b: &mut Builder<'_, '_>) {
    // Preserve speculative WAL rows in the native export only. Earlier exports
    // called these "Deleted" but still recorded the frame state in RecoveredFrom.
    let status = text(b.value, &["Status"]);
    let origin = text(b.value, &["RecoveredFrom"]);
    if matches!(status.as_str(), "Uncommitted" | "InvalidWAL")
        || origin.contains("uncommitted WAL frame")
        || origin.contains("invalid WAL frame")
    {
        return;
    }
    let table = match text(b.value, &["RecordType"]).as_str() {
        "" => "Activity".to_string(),
        table => table.to_string(),
    };
    context(
        b,
        &table,
        &[
            "AccountFolder",
            "ActivityType",
            "ActivityTypeName",
            "App",
            "AppPlatform",
            "AppPath",
            "AppDisplayName",
            "DisplayText",
            "Description",
            "ContentURI",
            "ActiveDurationSeconds",
            "PayloadType",
            "UserTimezone",
            "ClipboardText",
            "Group",
            "Tag",
            "ActivityStatus",
            "ActivityStatusName",
            "OperationType",
            "OperationTypeName",
            "OperationOrder",
            "IsLocalOnly",
            "PlatformDeviceID",
            "ParentActivityID",
            "AppActivityID",
            "ETag",
            "Problems",
        ],
    );
    b.path = text(b.value, &["ContentURI", "AppPath", "App", "DisplayText"]);
    let operation = table == "ActivityOperation";
    if operation {
        identity(
            b,
            &table,
            &["ID", "OperationOrder", "OperationType", "ETag"],
        );
    } else {
        identity(b, &table, &["ID"]);
    }
    let kind = match (
        text(b.value, &["ActivityTypeName"]),
        text(b.value, &["ActivityType"]),
    ) {
        (name, _) if !name.is_empty() => name,
        (_, number) if !number.is_empty() => format!("type {number}"),
        _ => "type unknown".to_string(),
    };
    let prefix = if operation {
        "Windows Timeline pending operation: activity"
    } else {
        "Windows Timeline activity"
    };
    let start = format!("{prefix} start ({kind})");
    let end = format!("{prefix} end ({kind})");
    let modified = format!("{prefix} last modified");
    let client = format!("{prefix} last modified on the client device");
    let original = format!("{prefix} originally last modified on the client device");
    let cloud = format!("{prefix} created in the cloud");
    let expiry = format!("{prefix} expiration (scheduled removal)");
    let local_expiry = format!("{prefix} local expiration (scheduled removal)");
    times(
        b,
        &[
            ("StartTime", &start, "recorded_activity"),
            ("EndTime", &end, "recorded_activity"),
            ("LastModifiedTime", &modified, "activity_metadata"),
            ("LastModifiedOnClient", &client, "activity_metadata"),
            (
                "OriginalLastModifiedOnClient",
                &original,
                "activity_metadata",
            ),
            ("CreatedInCloud", &cloud, "activity_metadata"),
            ("ExpirationTime", &expiry, "configuration_metadata"),
            (
                "LocalExpirationTime",
                &local_expiry,
                "configuration_metadata",
            ),
            (
                "CreatedTime",
                "Windows Timeline pending operation created",
                "activity_metadata",
            ),
            (
                "OperationExpirationTime",
                "Windows Timeline pending operation expiration (scheduled removal)",
                "configuration_metadata",
            ),
        ],
    );
}

/// Capability Access Manager (`CapabilityAccessManager.db`): when an app or program started and
/// stopped using a capability (camera, microphone, location and others). Windows writes the row
/// when the use stops. Prompt, identity and privacy setting rows have no time an investigation
/// can read as an action, and stay in the parsed records only.
pub(super) fn capability_access(b: &mut Builder<'_, '_>) {
    // Rows of transactions that never committed stay in the parsed records only.
    if matches!(
        text(b.value, &["Status"]).as_str(),
        "Uncommitted" | "InvalidWAL"
    ) || text(b.value, &["RecordType"]) != "Usage"
    {
        return;
    }
    let table = text(b.value, &["Table"]);
    context(
        b,
        &table,
        &[
            "Capability",
            "AppType",
            "PackageFamilyName",
            "BinaryPath",
            "AppName",
            "ServiceName",
            "UserSID",
            "User",
            "UserSource",
            "AccessBlocked",
            "DurationSeconds",
            "FileID",
            "SHA1",
            "ProgramID",
            "AccessGUID",
            "Label",
            "Context",
            "RowID",
            "Problems",
        ],
    );
    b.path = text(b.value, &["BinaryPath", "PackageFamilyName"]);
    b.user = text(b.value, &["User", "UserSID"]);
    identity(
        b,
        &table,
        &[
            "RowID",
            "Status",
            "StartTime",
            "StopTime",
            "Capability",
            "BinaryPath",
            "PackageFamilyName",
            "UserSID",
        ],
    );
    let capability = match text(b.value, &["Capability"]) {
        capability if capability.is_empty() => "unknown capability".to_string(),
        capability => capability,
    };
    let started = format!("Capability use started ({capability})");
    let stopped = format!("Capability use stopped ({capability})");
    times(
        b,
        &[
            ("StartTime", &started, "recorded_activity"),
            ("StopTime", &stopped, "recorded_activity"),
        ],
    );
}

/// Diagnostic data (`EventTranscript.db`): the time each diagnostic data event was recorded, by
/// the telemetry client's clock. The payload stays in the parsed records only: it can be large.
pub(super) fn event_transcript(b: &mut Builder<'_, '_>) {
    // Rows of transactions that never committed stay in the parsed records only.
    if matches!(
        text(b.value, &["Status"]).as_str(),
        "Uncommitted" | "InvalidWAL"
    ) {
        return;
    }
    context(
        b,
        "events_persisted",
        &[
            "EventName",
            "Producer",
            "ProviderGroupGUID",
            "LoggingBinary",
            "FriendlyLoggingBinary",
            "UserSID",
            "User",
            "UserSource",
            "Tags",
            "Categories",
            "RowID",
            "Problems",
        ],
    );
    b.path = text(b.value, &["LoggingBinary"]);
    b.user = text(b.value, &["User", "UserSID"]);
    identity(
        b,
        "events_persisted",
        &["RowID", "Status", "Time", "EventName", "UserSID"],
    );
    let name = match text(b.value, &["EventName"]) {
        name if name.is_empty() => "unknown event".to_string(),
        name => name,
    };
    let label = format!("Diagnostic data event ({name})");
    times(b, &[("Time", &label, "recorded_activity")]);
}

/// Windows notifications (`wpndatabase.db`): when Windows received a notification and when it is
/// set to expire, when an application's handler was created (it registered with the notification
/// platform) and last changed, and when a cloud push channel was opened and expires. A
/// notification's arrival does not show that the user saw it or acted on it.
pub(super) fn notifications(b: &mut Builder<'_, '_>) {
    // Preserve speculative WAL rows in the native export only.
    let status = text(b.value, &["Status"]);
    let origin = text(b.value, &["RecoveredFrom"]);
    if matches!(status.as_str(), "Uncommitted" | "InvalidWAL")
        || origin.contains("uncommitted WAL frame")
        || origin.contains("invalid WAL frame")
    {
        return;
    }
    let record = match text(b.value, &["RecordType"]).as_str() {
        "" => "Notification".to_string(),
        record => record.to_string(),
    };
    context(
        b,
        &record,
        &[
            "AppID",
            "HandlerType",
            "NotificationType",
            "Title",
            "Body",
            "Attribution",
            "Launch",
            "Scenario",
            "ImageSources",
            "Tag",
            "Group",
            "DisplayTimestamp",
            "NotificationID",
            "HandlerID",
            "NotificationCount",
            "ChannelID",
            "ChannelURI",
            "URL",
            "Problems",
        ],
    );
    b.path = text(b.value, &["AppID", "ChannelURI", "URL"]);
    match record.as_str() {
        "Handler" => {
            identity(b, &record, &["AppID", "HandlerID"]);
            b.named(
                &["HandlerCreatedTime"],
                "Windows notification handler created (app registered for notifications)",
                "activity_metadata",
                true,
            );
            // A handler never changed has its creation time here too
            if text(b.value, &["HandlerModifiedTime"]) != text(b.value, &["HandlerCreatedTime"]) {
                b.named(
                    &["HandlerModifiedTime"],
                    "Windows notification handler last modified",
                    "activity_metadata",
                    true,
                );
            }
        }
        "PushChannel" => {
            identity(b, &record, &["ChannelID"]);
            times(
                b,
                &[
                    (
                        "ChannelCreatedTime",
                        "Windows push notification channel created",
                        "activity_metadata",
                    ),
                    (
                        "ChannelExpiryTime",
                        "Windows push notification channel expiration (scheduled)",
                        "configuration_metadata",
                    ),
                ],
            );
        }
        // A timed notification's row records no time.
        "TimedNotification" => identity(b, &record, &["HandlerID", "URL"]),
        _ => {
            identity(b, &record, &["NotificationID", "AppID"]);
            let kind = match text(b.value, &["NotificationType"]) {
                kind if kind.is_empty() => "type unknown".to_string(),
                kind => kind,
            };
            let arrived = format!("Windows notification arrived ({kind})");
            let expiry = format!("Windows notification expiration ({kind}, scheduled removal)");
            times(
                b,
                &[
                    ("ArrivalTime", &arrived, "recorded_activity"),
                    ("ExpiryTime", &expiry, "configuration_metadata"),
                ],
            );
        }
    }
}
