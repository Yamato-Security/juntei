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

use super::adapters::{Policy, project};
use super::model::{Context, Point};
use serde_json::{Value, json};
use std::path::PathBuf;

fn ctx(artifact: &str) -> Context {
    Context {
        parsed_file: PathBuf::from("parsed.jsonl"),
        artifact: artifact.into(),
        computer: "HOST".into(),
        raw_source: Some("/evidence/source".into()),
        image: None,
        input_index: 0,
        record: 1,
        location: String::new(),
    }
}
fn policy() -> Policy {
    Policy {
        assumed: None,
        window: Default::default(),
        fold_short_names: false,
        combine_sources: false,
        collection: false,
        interpreted: false,
        iis_requests: false,
        web_requests: false,
        diagnostics: true,
        references: Default::default(),
    }
}
const DATE: &str = "2026-10-20T08:46:38.200166800Z";

#[test]
fn mft_si_is_shared_by_entry_but_fn_names_remain_distinct() {
    let row = json!({"EntryNum":"10","SequenceNumber":"3","ParentEntryNumber":"5","ParentPath":"Windows",
        "FileName":"first.exe","NameType":"Win32","InUse":"True","Created (SI)":DATE,"Created (FN)":DATE});
    let a = project(&row, &ctx("mft"), &policy());
    let mut other = row.clone();
    other["FileName"] = json!("second.exe");
    let b = project(&other, &ctx("mft"), &policy());
    assert_eq!(a.events.len(), 2);
    let si = |p: &super::adapters::Projection| {
        p.events
            .iter()
            .find(|e| e.event.timestamp_type.contains("SI"))
            .unwrap()
            .identity
            .clone()
    };
    let filename = |p: &super::adapters::Projection| {
        p.events
            .iter()
            .find(|e| e.event.timestamp_type.contains("FN"))
            .unwrap()
            .identity
            .clone()
    };
    assert_eq!(si(&a), si(&b));
    assert_ne!(filename(&a), filename(&b));
    other["IsADS"] = json!("True");
    assert!(project(&other, &ctx("mft"), &policy()).events.is_empty());
    other["IsADS"] = json!("False");
    other["NameType"] = json!("DOS");
    let dos = project(&other, &ctx("mft"), &policy());
    assert_eq!(dos.events.len(), 1);
    assert!(dos.events[0].event.timestamp_type.contains("FN"));
}

#[test]
fn native_mft_attributes_keep_si_and_fn_even_when_times_match() {
    let v = json!({"FullPath":"Windows\\x.exe","Header":{"RecordNumber":10,"Sequence":3},"Attributes":[
        {"Header":{"TypeCode":"StandardInformation"},"Data":{"Modified":DATE,"Created":DATE}},
        {"Header":{"TypeCode":"FileName"},"Data":{"Created":DATE,"Name":"x.exe","Namespace":"Win32","Parent":{"Entry":5}}}
    ]});
    let p = project(&v, &ctx("mft"), &policy());
    assert_eq!(p.events.len(), 3);
    assert!(p.events.iter().all(|e| e.time.nanos == 200166800));
    assert_eq!(
        p.events
            .iter()
            .map(|e| &e.identity)
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        3
    );
}

#[test]
fn native_mft_short_name_times_are_kept_on_the_long_name() {
    let v = json!({"FullPath":"Program Files","Header":{"RecordNumber":10,"Sequence":3},"Attributes":[
        {"Header":{"TypeCode":"StandardInformation"},"Data":{"Created":DATE}},
        {"Header":{"TypeCode":"FileName"},"Data":{"Created":DATE,"Name":"PROGRA~1","Namespace":"DOS","Parent":{"Entry":5,"Sequence":5}}},
        {"Header":{"TypeCode":"FileName"},"Data":{"Created":DATE,"Name":"Program Files","Namespace":"Win32","Parent":{"Entry":5,"Sequence":5}}}
    ]});
    let p = project(&v, &ctx("mft"), &policy());
    assert_eq!(p.events.len(), 3);
    let mut out = Vec::new();
    let mut compactor = super::compact::Compactor::new(false, Default::default());
    compactor
        .record(p.events, &mut |row| {
            out.push(row);
            Ok(())
        })
        .unwrap();
    compactor
        .flush(&mut |row| {
            out.push(row);
            Ok(())
        })
        .unwrap();
    assert_eq!(out.len(), 2);
    assert!(out[1].event.record_id.contains(":FN:Program Files:Win32:"));
    assert_eq!(out[1].event.details["ShortName"], "PROGRA~1");
    assert_eq!(out[1].event.source_field, "Attributes[2].Data.Created");
    assert_eq!(
        out[1].event.details["ShortNameSourceField"],
        "Attributes[1].Data.Created"
    );
}

#[test]
fn older_mft_csv_flag_spellings_reach_details() {
    let row = json!({"EntryNumber":"10","SequenceNumber":"3","FileName":"x.exe","NameType":"Win32",
        "HasAds":"True","SiFlags":"Archive","Created0x10":DATE});
    let p = project(&row, &ctx("mft"), &policy());
    assert_eq!(p.events.len(), 1);
    let details = &p.events[0].event.details;
    assert_eq!(details["HasADS"], "True");
    assert_eq!(details["SI-Flags"], "Archive");
}

#[test]
fn prefetch_native_csv_and_timeline_share_execution_identity() {
    let native =
        json!({"SourceFile":"/evidence/x.pf","ExecutablePath":"C:\\x.exe","LastRunTimes":[DATE]});
    let flat = json!({"SourceFile":"/evidence/x.pf","ExecutablePath":"C:\\x.exe","LastRun":DATE});
    let timeline =
        json!({"SourceFile":"/evidence/x.pf","ExecutablePath":"C:\\x.exe","RunTime":DATE});
    let a = project(&native, &ctx("prefetch"), &policy());
    let b = project(&flat, &ctx("prefetch"), &policy());
    let c = project(&timeline, &ctx("prefetch-timeline"), &policy());
    assert_eq!(a.events[0].identity, b.events[0].identity);
    assert_eq!(a.events[0].identity, c.events[0].identity);
    assert_eq!(c.events[0].event.artifact, "prefetch");
}

#[test]
fn prefetch_csv_volume_lists_use_the_actual_export_separator() {
    let row = json!({"LastRun":DATE,"VolumeCreated":format!("{DATE}, {DATE}"),"VolumeDevicePaths":"vol1, vol2"});
    let p = project(&row, &ctx("prefetch"), &policy());
    assert_eq!(p.events.len(), 3);
    assert_eq!(p.counts.invalid_timestamps, 0);
    assert!(p.events.iter().any(|e| e.event.path == "vol2"));
}

#[test]
fn registry_values_do_not_become_key_write_events_and_qword_times_are_opt_in() {
    let value = json!({"RecordType":"value","KeyPath":"A\\B","ValueName":"Counter","ValueFiletimeUTC":DATE,"KeyLastWritten":DATE});
    let p = project(&value, &ctx("registry"), &policy());
    assert!(p.events.is_empty());
    assert_eq!(p.counts.interpreted_times_omitted, 1);
    let mut settings = policy();
    settings.interpreted = true;
    let p = project(&value, &ctx("registry"), &settings);
    assert_eq!(p.events.len(), 1);
    assert_eq!(p.events[0].event.details["TimeRole"], "interpreted_value");
    let key = json!({"RecordType":"key","KeyPath":"A\\B","KeyLastWritten":DATE});
    assert_eq!(project(&key, &ctx("registry"), &policy()).events.len(), 1);
}

#[test]
fn iis_requests_are_opt_in_but_sigma_matches_are_not() {
    let request =
        json!({"Timestamp":DATE,"SourceFile":"W3SVC1/u_ex261020.log","SourceLine":5,"URIStem":"/"});
    let p = project(&request, &ctx("iis"), &policy());
    assert!(p.events.is_empty());
    assert_eq!(p.counts.iis_requests_omitted, 1);
    assert_eq!(p.counts.untimed_records, 0);
    let mut settings = policy();
    settings.iis_requests = true;
    let p = project(&request, &ctx("iis"), &settings);
    assert_eq!(p.events.len(), 1);
    assert_eq!(p.events[0].event.details["TimeRole"], "web_request");
    let mut alert = request.clone();
    alert["RuleTitle"] = json!("Webshell Request");
    alert["RuleID"] = json!("00000000-0000-0000-0000-000000000001");
    let p = project(&alert, &ctx("iis"), &policy());
    assert_eq!(p.events.len(), 1);
    assert_eq!(p.events[0].event.details["TimeRole"], "web_detection");
    assert_eq!(p.counts.iis_requests_omitted, 0);
}

#[test]
fn web_access_requests_are_opt_in_but_sigma_matches_are_not() {
    let request = json!({"Timestamp":DATE,"TimeZoneOffset":"+09:00","SourceFile":"C/nginx/logs/access.log","SourceLine":7,"Server":"Nginx","URIStem":"/shell.php","User":"analyst","ClientIP":"192.0.2.8","Method":"GET","URIQuery":"id=9"});
    let p = project(&request, &ctx("web-access-logs"), &policy());
    assert!(p.events.is_empty());
    assert_eq!(p.counts.web_requests_omitted, 1);
    assert_eq!(p.counts.iis_requests_omitted, 0);
    let mut settings = policy();
    settings.iis_requests = true;
    assert!(
        project(&request, &ctx("web-access-logs"), &settings)
            .events
            .is_empty()
    );
    settings.web_requests = true;
    let p = project(&request, &ctx("web-access-logs"), &settings);
    assert_eq!(p.events.len(), 1);
    let event = &p.events[0].event;
    assert_eq!(event.details["TimeRole"], "web_request");
    assert_eq!(event.timestamp_type, "Nginx HTTP request");
    assert_eq!(event.details["Method"], "GET");
    assert_eq!(event.details["TimeZoneOffset"], "+09:00");
    assert_eq!(event.details["URIQuery"], "id=9");
    assert_eq!(event.timestamp, DATE);
    assert_eq!(event.path, "/shell.php");
    assert_eq!(event.user, "analyst");
    let mut alert = request.clone();
    alert["RuleTitle"] = json!("Windows Webshell Strings");
    alert["RuleID"] = json!("00000000-0000-0000-0000-000000000002");
    let p = project(&alert, &ctx("web-access-logs"), &policy());
    assert_eq!(p.events[0].event.details["ClientIP"], "192.0.2.8");
    assert_eq!(p.events[0].event.details["Server"], "Nginx");
    assert_eq!(p.events.len(), 1);
    assert_eq!(p.events[0].event.details["TimeRole"], "web_detection");
    assert_eq!(p.events[0].event.timestamp_type, "Windows Webshell Strings");
    assert_eq!(p.counts.web_requests_omitted, 0);
    // A line that is not an access log line has no time.
    let unparsed = json!({"Timestamp":null,"SourceFile":"C/nginx/logs/access.log","SourceLine":8,"Problems":["Not an access log line"]});
    let p = project(&unparsed, &ctx("web-access-logs"), &policy());
    assert!(p.events.is_empty());
    assert_eq!(p.counts.web_requests_omitted, 0);
    assert_eq!(p.counts.untimed_records, 1);
}

#[test]
fn registry_key_rows_consolidate_without_collapsing_distinct_accounts_or_recovery() {
    let row = json!({"SourcePath":"/evidence/SYSTEM","ServiceName":"Example","ControlSet":1,"KeyLastWritten":DATE,"FailureActionType":"restart"});
    let mut other = row.clone();
    other["FailureActionType"] = json!("run_command");
    assert_eq!(
        project(&row, &ctx("services"), &policy()).events[0].identity,
        project(&other, &ctx("services"), &policy()).events[0].identity
    );
    let a = json!({"SourcePath":"/evidence/SAM","RID":500,"Username":"A","KeyLastWritten":DATE});
    let b = json!({"SourcePath":"/evidence/SAM","RID":501,"Username":"B","KeyLastWritten":DATE});
    assert_ne!(
        project(&a, &ctx("sam"), &policy()).events[0].identity,
        project(&b, &ctx("sam"), &policy()).events[0].identity
    );
    let active = json!({"RecordType":"key","KeyPath":"K","KeyLastWritten":DATE,"AllocationStatus":"allocated"});
    let mut deleted = active.clone();
    deleted["AllocationStatus"] = json!("deleted_complete");
    assert_ne!(
        project(&active, &ctx("registry"), &policy()).events[0].identity,
        project(&deleted, &ctx("registry"), &policy()).events[0].identity
    );
}

#[test]
fn amcache_times_are_inventory_and_pe_metadata_not_execution() {
    let v = json!({"RecordType":"file","Source":"/evidence/Amcache.hve","SourceKeyPath":"Inventory\\X","Name":"x.exe","KeyLastWrittenUTC":DATE,"LinkDate":"10/20/2026 12:09:16"});
    let p = project(&v, &ctx("amcache"), &policy());
    assert_eq!(p.events.len(), 2);
    assert!(
        p.events
            .iter()
            .all(|e| e.event.details["TimeRole"] != "execution")
    );
    assert!(
        p.events
            .iter()
            .any(|e| e.event.timestamp == "2026-10-20T12:09:16.000000000Z")
    );
    let summary = json!({"RecordType":"summary","Source":"/evidence/Amcache.hve"});
    assert!(
        project(&summary, &ctx("amcache"), &policy())
            .events
            .is_empty()
    );
}

#[test]
fn srum_buckets_preserve_counters_and_intervals_without_inventing_a_duration_timestamp() {
    let v = json!({"Provider":"NetworkUsages","ID":9,"Timestamp":DATE,"EXE-Info":"\\device\\x.exe","BytesSent":123544,"ConnectedTime":123456});
    let p = project(&v, &ctx("srum"), &policy());
    assert_eq!(p.events.len(), 1);
    assert_eq!(p.events[0].event.details["TimeRole"], "usage_bucket");
    assert_eq!(p.events[0].event.details["BytesSent"], 123544);
    assert!(p.events[0].event.timestamp_type.contains("NetworkUsages"));
}

#[test]
fn dpapi_events_are_credential_writes_and_key_expiry_without_secrets() {
    let secret = "Hunter2-Revealed";
    let rows = [
        (
            json!({"RecordType":"Credential","Decrypted":"Yes","KeySource":"Password",
                "MasterKeyGUID":"6b1e0cce-34ed-42e2-8b0f-477cf8150c6f","User":"sample",
                "Target":"Domain:target=fileserver.example.test","Identity":"EXAMPLE\\sample",
                "LastWritten":DATE,"Secret":secret,"SecretLength":16,"SecretFormat":"UTF-8",
                "SourceFile":"C/Users/sample/AppData/Roaming/Microsoft/Credentials/AA"}),
            Some((
                "Credential Manager credential last written",
                "credential_write",
            )),
        ),
        (
            json!({"RecordType":"VaultCredential","Decrypted":"Yes","Target":"https://portal.example.test/",
                "LastWritten":DATE,"Secret":secret,"SourceFile":"C/v.vcrd"}),
            Some(("Vault credential last written", "credential_write")),
        ),
        (
            json!({"RecordType":"MasterKey","Decrypted":"Yes","Preferred":"Yes",
                "MasterKeyGUID":"6b1e0cce-34ed-42e2-8b0f-477cf8150c6f","PreferredExpiryTime":DATE,
                "Secret":secret,"SourceFile":"C/Protect/S-1-5-21-1-2-3-1001/6b1e0cce"}),
            Some(("DPAPI preferred master key expires", "master_key_expiry")),
        ),
        (
            json!({"RecordType":"CredHist","Decrypted":"Yes","Secret":secret,"LastWritten":DATE,
                "SourceFile":"C/Protect/CREDHIST"}),
            None,
        ),
        (
            json!({"RecordType":"WifiProfile","Decrypted":"Yes","SSID":"Lab-WiFi","Secret":secret,
                "SourceFile":"C/w.xml"}),
            None,
        ),
    ];
    for (value, expected) in rows {
        let p = project(&value, &ctx("dpapi"), &policy());
        let text =
            serde_json::to_string(&p.events.iter().map(|e| &e.event).collect::<Vec<_>>()).unwrap();
        assert!(!text.contains(secret), "{text}");
        assert!(!text.contains("Secret"), "{text}");
        match expected {
            Some((label, role)) => {
                assert_eq!(p.events.len(), 1, "{value}");
                let event = &p.events[0].event;
                assert_eq!(event.timestamp_type, label);
                assert_eq!(event.details["TimeRole"], role);
                assert!(event.record_id.starts_with("DPAPI:"), "{}", event.record_id);
            }
            None => assert!(p.events.is_empty(), "{value}"),
        }
    }
}

#[test]
fn bits_transfer_roles_distinguish_uploads_from_downloads() {
    for (job_type, role) in [
        ("Download", "download_activity"),
        ("Upload", "upload_activity"),
        ("UploadReply", "upload_activity"),
        ("", "transfer_activity"),
    ] {
        let value = json!({"JobType":job_type,"JobName":"job","TransferCompletionTime":DATE});
        let p = project(&value, &ctx("bits"), &policy());
        assert_eq!(p.events.len(), 1);
        assert_eq!(p.events[0].event.details["TimeRole"], role);
    }
}

#[test]
fn shortcut_target_times_and_collection_times_have_different_roles() {
    let v = json!({"SourceFile":"/evidence/x.lnk","SourceModified":DATE,"TargetPath":"C:\\target","Header":{"TargetCreated":DATE,"TargetAccessed":DATE}});
    let p = project(&v, &ctx("lnk"), &policy());
    assert_eq!(p.events.len(), 2);
    assert!(
        p.events
            .iter()
            .all(|e| e.event.details["TimeRole"] == "target_metadata")
    );
    let mut settings = policy();
    settings.collection = true;
    let p = project(&v, &ctx("lnk"), &settings);
    assert_eq!(p.events.len(), 3);
    assert!(
        p.events
            .iter()
            .any(|e| e.event.details["TimeRole"] == "collection_filesystem")
    );
}

#[test]
fn jump_list_native_entries_and_custom_links_are_projected() {
    let v = json!({"Type":"automatic","SourceFile":"/evidence/list","Entries":[{"EntryNumber":10,"Path":"C:\\target","LastUsed":DATE,"Created":DATE,"Link":{"Header":{"TargetCreated":DATE}}}]});
    let p = project(&v, &ctx("jump-lists"), &policy());
    assert_eq!(p.events.len(), 3);
    assert!(
        p.events
            .iter()
            .any(|e| e.event.source_field == "Entries[0].Link.Header.TargetCreated")
    );
    let custom = json!({"SourceFile":"/evidence/custom","Type":"custom","Categories":[{"Links":[{"TargetPath":"C:\\target","Header":{"TargetModified":DATE}}]}]});
    assert_eq!(
        project(&custom, &ctx("jump-lists"), &policy()).events.len(),
        1
    );
}

#[test]
fn logfile_lsn_alone_has_no_wall_clock_and_redo_undo_are_preserved() {
    let v = json!({"LSN":100,"SourceFile":"/evidence/$LogFile","RedoTimes":{"Created":{"UTC":DATE}},"UndoTimes":{"Created":{"UTC":DATE}}});
    let p = project(&v, &ctx("logfile"), &policy());
    assert_eq!(p.events.len(), 2);
    assert_ne!(p.events[0].identity, p.events[1].identity);
    let row = json!({"LSN":134369688384234399u64,"SourceFile":"/evidence/$LogFile"});
    let p = project(&row, &ctx("logfile"), &policy());
    assert!(p.events.is_empty());
    assert_eq!(p.counts.untimed_records, 1);
}

#[test]
fn i30_csv_and_native_time_names_are_both_supported() {
    let csv = json!({"RecordOffset":4096,"EntryOffset":4200,"FileName":"x","CreatedUTC":DATE,"MFT-ModifiedUTC":DATE,"FromSlack":true});
    let native = json!({"RecordOffset":4096,"EntryOffset":4200,"FileName":"x","Created":DATE,"MFT-Modified":DATE,"FromSlack":true});
    assert_eq!(project(&csv, &ctx("i30"), &policy()).events.len(), 2);
    assert_eq!(project(&native, &ctx("i30"), &policy()).events.len(), 2);
}

#[test]
fn all_registry_adapter_families_accept_the_exported_key_time_names() {
    for artifact in [
        "app-history",
        "appcompat",
        "auditpol",
        "bam",
        "bcd",
        "featureusage",
        "installed-programs",
        "lsa-secrets",
        "mru",
        "muicache",
        "networks",
        "office",
        "opensavemru",
        "persistence",
        "recentdocs",
        "remote-access",
        "sam",
        "security-settings",
        "services",
        "shellbags",
        "system-info",
        "taskcache",
        "usb",
        "userassist",
    ] {
        let v = json!({"SourcePath":"/evidence/SYSTEM","KeyPath":"A\\B","KeyLastWritten":DATE});
        let p = project(&v, &ctx(artifact), &policy());
        assert_eq!(p.events.len(), 1, "{artifact}");
        assert_eq!(p.counts.invalid_timestamps, 0);
    }
}

#[test]
fn hayabusa_info_details_strings_are_valid_and_correlation_rows_stay_distinct() {
    let v = json!({"Timestamp":DATE,"Computer":"HOST","RuleID":"rule","RuleTitle":"Information","EventID":3,"Level":"info","EvtxFile":"/evidence/events.evtx","Details":"text"});
    let p = project(&v, &ctx("hayabusa"), &policy());
    assert_eq!(p.events.len(), 1);
    assert_eq!(p.events[0].event.source_file, "/evidence/events.evtx");
    assert_eq!(p.events[0].event.details["RawSourceAvailable"], true);
    let mut next = ctx("hayabusa");
    next.record = 2;
    assert_ne!(
        p.events[0].identity,
        project(&v, &next, &policy()).events[0].identity
    );
}

#[test]
fn invalid_missing_filtered_and_unknown_times_are_reported_separately() {
    let v = json!({"LastRun":"not a timestamp","PreviousRun1":null,"PreviousRun2":"0","PreviousRun3":"1970-01-01T00:00:00Z"});
    let p = project(&v, &ctx("prefetch"), &policy());
    assert_eq!(p.events.len(), 1);
    assert_eq!(p.counts.invalid_timestamps, 1);
    assert_eq!(p.counts.untimed_records, 0);
    let mut settings = policy();
    settings.window.start = Some(Point {
        seconds: 1,
        nanos: 0,
    });
    let p = project(&v, &ctx("prefetch"), &settings);
    assert!(p.events.is_empty());
    assert_eq!(p.counts.filtered_events, 1);
    assert_eq!(p.counts.untimed_records, 0);
    let p = project(&Value::Null, &ctx("unknown"), &policy());
    assert_eq!(p.counts.unsupported_records, 1);
}

#[test]
fn native_usb_user_time_uses_the_user_hive_source() {
    let v = json!({"SourcePath":"/evidence/SYSTEM", "Path":"USB\\disk", "Users":[{"Username":"analyst","SourcePath":"/evidence/NTUSER.DAT","MountPoints2LastWritten":DATE}]});
    let p = project(&v, &ctx("usb"), &policy());
    assert_eq!(p.events.len(), 1);
    assert_eq!(p.events[0].event.source_file, "/evidence/NTUSER.DAT");
    assert_eq!(p.events[0].event.user, "analyst");
}
#[test]
fn different_control_sets_keep_distinct_service_key_times() {
    let a = json!({"ServiceName":"Example","ControlSet":1,"KeyLastWritten":DATE});
    let mut b = a.clone();
    b["ControlSet"] = json!(2);
    assert_ne!(
        project(&a, &ctx("services"), &policy()).events[0].identity,
        project(&b, &ctx("services"), &policy()).events[0].identity
    );
}
#[test]
fn native_mft_recovered_slack_is_separate_from_live_fn() {
    let v = json!({"Header":{"RecordNumber":10,"Sequence":1,"Flags":"ALLOCATED"},"Attributes":[],"SlackFileNames":[{"Offset":512,"Name":"old.exe","Created":134054235982001668u64}]});
    let p = project(&v, &ctx("mft"), &policy());
    assert_eq!(p.events.len(), 1);
    assert_eq!(
        p.events[0].event.details["TimeRole"],
        "recovered_file_metadata"
    );
    assert_eq!(p.events[0].event.source_field, "SlackFileNames[0].Created");
    assert_eq!(p.events[0].event.details["Header"]["Flags"], "ALLOCATED");
    assert_eq!(p.events[0].event.details["FromSlack"], true);
    assert_eq!(
        p.events[0].event.details["OriginalTimestamp"],
        "134054235982001668"
    );
}

#[test]
fn abbreviated_fields_keep_current_spelling_and_accept_legacy_inputs() {
    use super::model::field;
    for (legacy, current) in [
        ("FileName", "Filename"),
        ("Arguments", "Args"),
        ("Computer", "Comp"),
        ("BytesRecvd", "BytesReceived"),
        ("ComputerNameLastWrittenUTC", "CompNameLastWritten"),
    ] {
        let mut value = json!({});
        value[legacy] = json!("old");
        assert_eq!(field(&value, legacy).unwrap(), (legacy, &json!("old")));
        value[current] = json!("new");
        let (actual, data) = field(&value, legacy).unwrap();
        // A current UTC-less time is the fallback only when the explicit UTC field is absent.
        if current == "CompNameLastWritten" {
            value.as_object_mut().unwrap().remove(legacy);
            assert_eq!(field(&value, legacy).unwrap(), (current, &json!("new")));
        } else {
            assert_eq!((actual, data), (current, &json!("new")));
        }
    }
    let old = json!({"FullPath":"Windows\\x.exe","Header":{"RecordNumber":10,"Sequence":3},"Attributes":[
        {"Header":{"TypeCode":"StandardInformation"},"Data":{"Created":DATE}}
    ]});
    let mut new = old.clone();
    crate::output_schema::rename_fields(&mut new).unwrap();
    let a = project(&old, &ctx("mft"), &policy());
    let b = project(&new, &ctx("mft"), &policy());
    assert_eq!(a.events.len(), 1);
    assert_eq!(b.events.len(), 1);
    assert_eq!(a.events[0].identity, b.events[0].identity);
    assert_eq!(a.events[0].event.source_field, "Attributes[0].Data.Created");
    assert_eq!(b.events[0].event.source_field, "Attr[0].Data.Created");
    let exported = serde_json::to_value(&b.events[0].event).unwrap();
    assert_eq!(exported["Comp"], "HOST");
    assert!(exported.get("Computer").is_none());
}

#[test]
fn wmi_repository_header_times_are_not_timeline_events() {
    // Windows writes the time the WMI service opened the repository in the session that last
    // wrote the object. A subscription created weeks later would appear before it existed.
    for row in [
        json!({"RecordType":"Class","Class":"Lab_Setting","RecordID":"10.110",
            "ClassTimeUTC":"2026-01-01T00:00:00.1234567Z","SourceFile":"Repository/OBJECTS.DATA"}),
        json!({"RecordType":"Filter","Name":"Heartbeat","RecordID":"6.106",
            "InstanceTime1UTC":"2026-01-01T00:00:00.1234568Z",
            "InstanceTime2UTC":"2026-01-01T00:00:00.1234567Z","SourceFile":"Repository/OBJECTS.DATA"}),
    ] {
        let result = project(&row, &ctx("wmi-repository"), &policy());
        assert!(result.events.is_empty());
        assert_eq!(result.counts.untimed_records, 1);
        assert_eq!(result.counts.unsupported_records, 0);
    }
}

#[test]
fn ntfs_metadata_without_timestamps_is_untimed_and_supported() {
    for artifact in ["boot", "secure-sds"] {
        let result = project(
            &json!({"SourcePath":"capture/$Boot","SecurityID":256}),
            &ctx(artifact),
            &policy(),
        );
        assert!(result.events.is_empty());
        assert_eq!(result.counts.untimed_records, 1);
        assert_eq!(result.counts.unsupported_records, 0);
        assert!(
            result
                .diagnostics
                .iter()
                .any(|d| d.reason.contains("No usable mapped event timestamp"))
        );
    }
}

#[test]
fn current_mft_short_headers_keep_names_generations_dos_and_ads_semantics() {
    let a = json!({"EntryNum":123,"SN":2,"ParentEntryNum":5,"ParentSN":1,
        "ParentPath":"Windows\\Temp","File":"agent.exe","Type":"Win32","IsADS":false,
        "Created (SI)":DATE,"Created (FN)":DATE});
    let p = project(&a, &ctx("mft"), &policy());
    assert_eq!(p.events.len(), 2);
    assert!(
        p.events
            .iter()
            .all(|e| e.event.path == r"Windows\Temp\agent.exe")
    );
    let mut next = a.clone();
    next["SN"] = json!(3);
    let q = project(&next, &ctx("mft"), &policy());
    assert_ne!(p.events[0].identity, q.events[0].identity);
    next["Type"] = json!("DOS");
    assert_eq!(project(&next, &ctx("mft"), &policy()).events.len(), 1);
    next["HasADS"] = json!(true);
    next.as_object_mut().unwrap().remove("IsADS");
    assert_eq!(project(&next, &ctx("mft"), &policy()).events.len(), 1);
    next["IsADS"] = json!(true);
    assert!(project(&next, &ctx("mft"), &policy()).events.is_empty());
}

#[test]
fn browser_visits_downloads_and_form_tombstones_keep_distinct_time_meanings() {
    for (row, expected) in [
        (
            json!({"Table":"History","RecordType":"Visit","URL":"https://example.test/","VisitID":1,"VisitTime":DATE}),
            1,
        ),
        (
            json!({"Table":"Downloads","DownloadID":1,"URL":"https://example.test/a.exe","TargetPath":"C:\\a.exe","StartTime":DATE,"EndTime":DATE}),
            2,
        ),
        (
            json!({"Table":"FormHistory","RowID":1,"FirstUsed":DATE,"LastUsed":DATE,"RemovedTime":DATE,"Status":"Deleted"}),
            3,
        ),
        (
            json!({"Table":"Cookies","Host":"example.test","Name":"x","Created":DATE,"LastAccessed":DATE,"Expires":DATE}),
            3,
        ),
    ] {
        let p = project(&row, &ctx("browser"), &policy());
        assert_eq!(p.counts.unsupported_records, 0);
        assert_eq!(p.events.len(), expected);
    }
}

#[test]
fn webcache_metadata_is_not_automatically_a_page_visit() {
    let r = json!({"Table":"Entries","EntryID":12,"URL":"https://example.test/",
        "AccessedTime":DATE,"ModifiedTime":DATE,"CreationTime":DATE,"ExpiryTime":DATE,"SyncTime":DATE});
    let p = project(&r, &ctx("webcache"), &policy());
    assert_eq!(p.events.len(), 5);
    assert!(
        p.events
            .iter()
            .all(|e| e.event.details["TimeRole"] != "browser_visit")
    );
}

#[test]
fn outlook_messages_and_calendars_preserve_submission_delivery_and_scheduled_time() {
    let r = json!({"Table":"Items","ItemID":"12","FolderPath":"Inbox","Subject":"Example",
        "SubmitTime":DATE,"DeliveryTime":DATE,"CreationTime":DATE,"LastModifiedTime":DATE});
    let p = project(&r, &ctx("outlook"), &policy());
    assert_eq!(p.events.len(), 4);
    assert!(
        p.events
            .iter()
            .all(|e| e.event.details["Subject"] == "Example")
    );
    let cal = json!({"Table":"Calendar","ItemID":"12","Subject":"Scheduled meeting",
        "StartTime":DATE,"EndTime":DATE,"ReminderTime":DATE});
    let p = project(&cal, &ctx("outlook"), &policy());
    assert_eq!(p.events.len(), 3);
    assert!(
        p.events
            .iter()
            .all(|e| e.event.details["TimeRole"] == "scheduled_time")
    );
}

#[test]
fn outlook_only_typed_time_properties_are_projected() {
    let mut r = json!({"Table":"Properties","ItemID":"12","PropertyTag":"0x30070040","Type":"PtypTime","Value":DATE});
    assert_eq!(project(&r, &ctx("outlook"), &policy()).events.len(), 1);
    r["Type"] = json!("PtypString");
    let p = project(&r, &ctx("outlook"), &policy());
    assert!(p.events.is_empty());
    assert_eq!(p.counts.unsupported_records, 0);
}

#[test]
fn ual_accesses_and_database_metadata_do_not_turn_daily_counters_into_timestamps() {
    let r = json!({"Table":"CLIENTS","AuthenticatedUserName":"DOMAIN\\alice","RoleGuid":"role",
        "Address":"192.0.2.1","InsertDate":DATE,"LastAccess":DATE,"TotalAccesses":7,
        "DailyAccesses":[{"Date":"2026-10-20","Accesses":7}]});
    let p = project(&r, &ctx("ual"), &policy());
    assert_eq!(p.events.len(), 2);
    assert!(p.events.iter().all(|e| e.event.user == "DOMAIN\\alice"));
    assert!(
        p.events
            .iter()
            .all(|e| e.event.details["TotalAccesses"] == 7)
    );
    let r = json!({"Table":"DNS","Address":"192.0.2.1","HostName":"example.test"});
    let p = project(&r, &ctx("ual"), &policy());
    assert!(p.events.is_empty());
    assert_eq!(p.counts.unsupported_records, 0);
}

#[test]
fn outlook_multi_time_csv_cells_are_decoded_only_for_time_types() {
    let r = json!({"Table":"Properties","ItemID":"12","PropertyTag":"0x80001040",
        "Type":"PtypMultipleTime","Value":format!("[\"{DATE}\",\"2026-10-21T00:00:00Z\"]")});
    let p = project(&r, &ctx("outlook"), &policy());
    assert_eq!(p.events.len(), 2);
    assert_eq!(p.events[1].event.source_field, "Value[1]");
}

#[test]
fn recovered_browser_and_current_records_are_not_consolidated() {
    let a = json!({"Table":"History","RecordType":"Visit","VisitID":1,"URL":"https://example.test/","VisitTime":DATE,"Status":"Live"});
    let mut b = a.clone();
    b["Status"] = json!("Deleted");
    b["RecoveredFrom"] = json!("WAL");
    let p = project(&a, &ctx("browser"), &policy());
    let q = project(&b, &ctx("browser"), &policy());
    assert_ne!(p.events[0].identity, q.events[0].identity);
    assert_eq!(q.events[0].event.details["Status"], "Deleted");
}

#[test]
fn image_inputs_keep_container_and_internal_path_after_the_workspace_is_gone() {
    let mut c = ctx("prefetch");
    c.image = Some(super::model::ImageSource {
        image: "./disk.E01".into(),
        staged_root: "disk".into(),
    });
    let r = json!({"SourceFile":"./disk/Volume2/C/Windows/Prefetch/APP.pf","ExecutableName":"APP.EXE","LastRunTimes":[DATE]});
    let p = project(&r, &c, &policy());
    assert_eq!(
        p.events[0].event.source_file,
        "./disk.E01!/Volume2/C/Windows/Prefetch/APP.pf"
    );
    assert_eq!(p.events[0].event.details["Image"], "./disk.E01");
}

#[test]
fn recovered_mft_csv_rows_and_ual_normalized_columns_keep_their_meanings() {
    let r = json!({"EntryNum":123,"SN":2,"File":"old.exe","ParentPath":"Windows",
        "Type":"Win32","FromSlack":true,"Created (SI)":DATE,"Created (FN)":DATE});
    let p = project(&r, &ctx("mft"), &policy());
    assert_eq!(p.events.len(), 1);
    assert_eq!(
        p.events[0].event.details["TimeRole"],
        "recovered_file_metadata"
    );
    let r = json!({"Table":"SYSTEM_IDENTITY","OS-LastBootUpTime":DATE});
    let p = project(&r, &ctx("ual"), &policy());
    assert_eq!(p.events.len(), 1);
    assert_eq!(p.events[0].event.source_field, "OS-LastBootUpTime");
    let r =
        json!({"Table":"VIRTUALMACHINES","VmGUID":"vm","BIOS-GUID":"bios","LastSeenActive":DATE});
    let p = project(&r, &ctx("ual"), &policy());
    assert_eq!(p.events.len(), 1);
}

#[test]
fn mft_parent_generations_and_current_indicator_names_remain_available() {
    let a = json!({"EntryNum":123,"SN":2,"ParentEntryNum":5,"ParentSN":1,
        "File":"agent.exe","Type":"Win32","Created (FN)":DATE,"HasADS":true,"uSecZeros":true,"SI<FN":true,"Copied":true});
    let mut b = a.clone();
    b["ParentSN"] = json!(2);
    let p = project(&a, &ctx("mft"), &policy());
    let q = project(&b, &ctx("mft"), &policy());
    assert_eq!(p.events.len(), 1);
    assert_ne!(p.events[0].identity, q.events[0].identity);
    for key in ["HasADS", "uSecZeros", "SI<FN", "Copied"] {
        assert_eq!(p.events[0].event.details[key], true);
    }
}

#[test]
fn identity_does_not_depend_on_where_the_case_is_stored() {
    // The same record from the same evidence-relative source, in two case locations, must get
    // the same consolidation identity (and so the same order among same-time events).
    let row = json!({"EntryNum":"10","SequenceNumber":"3","ParentEntryNumber":"5","ParentPath":"Windows",
        "FileName":"first.exe","NameType":"Win32","InUse":"True","Created (SI)":DATE});
    let located = |root: &str| {
        let mut context = ctx("mft");
        context.raw_source = Some(format!("{root}/HOST/C/$MFT"));
        let mut policy = policy();
        policy.references = super::paths::References::new(&[], None, &[root.into()]);
        project(&row, &context, &policy).events[0].identity.clone()
    };
    assert_eq!(
        located("/cases/one/Evidence"),
        located("/mnt/copy/Evidence")
    );
    assert_ne!(located("/cases/one/Evidence"), {
        let mut context = ctx("mft");
        context.raw_source = Some("/cases/one/Evidence/OTHER/C/$MFT".into());
        let mut policy = policy();
        policy.references =
            super::paths::References::new(&[], None, &["/cases/one/Evidence".into()]);
        project(&row, &context, &policy).events[0].identity.clone()
    });
}
#[test]
fn group_policy_times_keep_link_processing_and_preference_edits_separate() {
    let v = json!({"SourcePath":"PC/SOFTWARE","RecordType":"PolicyLink","GPO-GUID":"ABCD",
        "KeyPath":"Group Policy\\State\\Machine\\GPLink-List\\2","KeyLastWritten":DATE,
        "RefreshDateTimeRaw":"2026-10-20 17:46:38:200","Raw":{"Changed":DATE}});
    let p = project(&v, &ctx("registry-group-policy"), &policy());
    assert_eq!(p.events.len(), 1);
    let e = &p.events[0].event;
    assert_eq!(e.details["GPO-GUID"], "ABCD");
    assert_eq!(e.details["TimeRole"], "registry_key_last_write");
    let run = json!({"StartTime":DATE,"EndTime":DATE,"KeyLastWritten":DATE});
    let p = project(&run, &ctx("registry-group-policy"), &policy());
    assert_eq!(p.events.len(), 3);
    let pref = json!({"Changed":DATE,"ItemUID":"example","SourcePath":"Drives.xml"});
    let p = project(&pref, &ctx("group-policy"), &policy());
    assert_eq!(p.events.len(), 1);
    assert_eq!(p.events[0].event.details["TimeRole"], "preference_edit");
    assert_eq!(p.events[0].event.details["ItemUID"], "example");
    let first = json!({"SourcePath":"Drives.xml","Changed":DATE,"Name":"same","ItemUID":"a"});
    let second = json!({"ItemUID":"b","Name":"same","Changed":DATE,"SourcePath":"Drives.xml"});
    assert_ne!(
        project(&first, &ctx("group-policy"), &policy()).events[0].identity,
        project(&second, &ctx("group-policy"), &policy()).events[0].identity
    );
    let script = json!({"Command":"login.cmd","RecordType":"Script","SourcePath":"scripts.ini"});
    let p = project(&script, &ctx("group-policy"), &policy());
    assert!(p.events.is_empty());
    assert_eq!(p.counts.untimed_records, 1);
}

#[test]
fn gpo_analysis_tables_project_only_recorded_times() {
    let mut context = ctx("gpo-analysis");
    context.parsed_file = PathBuf::from("LateralMovement/GPO-Changes-Source2.csv");
    let change = json!({"ObjectType":"GPO","ObjectDN":"CN={D4FC302A-E668-4E39-B591-8727A952E04C},CN=Policies,CN=System,DC=C137,DC=local",
        "GPO-GUID":"{D4FC302A-E668-4E39-B591-8727A952E04C}","Name":"RDP Available","Attribute":"versionNumber","Version":2,
        "Changed":"2020-09-18T22:32:40Z","OriginatingDC":"CITADEL-DC01"});
    let p = project(&change, &context, &policy());
    assert_eq!(p.events.len(), 1);
    let event = &p.events[0].event;
    assert_eq!(
        event.timestamp_type,
        "GPO versionNumber last changed (replication metadata)"
    );
    assert_eq!(event.details["Table"], "Changes");
    assert_eq!(event.details["OriginatingDC"], "CITADEL-DC01");
    assert!(event.path.starts_with("CN={D4FC302A"));
    context.parsed_file = PathBuf::from("GPO/GPO-GPOs.jsonl");
    let gpo = json!({"GUID":"{D4FC302A-E668-4E39-B591-8727A952E04C}","DisplayName":"RDP Available",
        "Created":"2020-09-18T22:31:05Z","Changed":"2020-09-18T22:32:40Z","DN":"CN=x"});
    let p = project(&gpo, &context, &policy());
    let types: Vec<&str> = p
        .events
        .iter()
        .map(|e| e.event.timestamp_type.as_str())
        .collect();
    assert_eq!(types, ["GPO created", "GPO changed (whenChanged)"]);
    // the files' and the computers' rows are the other Group Policy artifacts' events
    context.parsed_file = PathBuf::from("GPO-AppliedOnHosts.csv");
    let applied = json!({"Host":"PC1","Scope":"Machine","List":"State","Entry":"0","KeyLastWrite":DATE,
        "ProcessingStartTime":"2020-09-19T04:48:26.143325800Z"});
    assert!(project(&applied, &context, &policy()).events.is_empty());
    // tables without recorded times give no events
    context.parsed_file = PathBuf::from("GPO-Files.csv");
    let file = json!({"Path":"Machine\\Registry.pol","Modified":DATE});
    let p = project(&file, &context, &policy());
    assert!(p.events.is_empty());
    assert_eq!(p.counts.untimed_records, 1);
}
