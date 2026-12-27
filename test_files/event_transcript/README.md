# Diagnostic data (EventTranscript.db) test databases

Kept gzipped; the tests decompress them.

| Folder | Source | What it holds |
| --- | --- | --- |
| `plaso/` | [plaso](https://github.com/log2timeline/plaso)'s `test_data/windows/EventTranscript.db` (last changed in commit 849b807e431d28d2efb6434b458b40db7d17724e, copied at commit 34d63daad1beee52006f93de75ff17934700e3af), Apache-2.0 (`plaso/LICENSE`, `plaso/NOTICE`) | Windows 10 build 19041 in VirtualBox, August 2021, `user_version` 11 (`producers.producer_id_text`). 2,526 events of the Windows and Microsoft Edge producers, 6 user SIDs, 5 tags, no free pages. The `-wal` file was not kept. |
| `vm/` | A lab VM, rebuilt by `make_fixtures.py` from `vm-rows.json` | Windows 11 build 26300, December 2026, `user_version` 12 (`producers.producer_id_name`). 6 of the 22 events the VM wrote, with identifiers replaced (see below). The first 3 are in the database file, the other 3 only in its `-wal` file. |
| `synthetic/windows11/` | `make_fixtures.py` | Invented events in the VM's table definitions: a system event whose friendly binary name ends in a NUL, two tags (and a duplicate tag row) with a Japanese tag name beside the English one, a category, Microsoft Edge's producer (1000) and provider group, a producer, provider group and tag ID that point nowhere, a value in `extra1`, a payload that is no JSON, one that is a JSON array, a timestamp 0 and one that is text, a payload over 1 MiB. Two events deleted before the last checkpoint (free space of the database file only); in the `-wal` file only, one event and one deleted again; one event copied after a cache spill and before its transaction was rolled back (uncommitted frames). |
| `synthetic/events-only/` | `make_fixtures.py` | `user_version` 11's events table alone: no producers, provider groups or tags, no `-wal` file. |
| `synthetic/reused-ids/` | `make_fixtures.py` | A deleted event and a live event have the same producer and group IDs with different names and GUIDs in the WAL. |
| `synthetic/not-transcript/` | `make_fixtures.py` | Another program's SQLite database named `EventTranscript.db`. |

`make_fixtures.py` writes `vm/` and `synthetic/` with Python's `sqlite3` module
(`python3 make_fixtures.py .`). SQLite picks new random salts for each `-wal` file, so a new run
gives other bytes with the same contents.

## The lab VM's events (`vm/`)

On the VM, optional diagnostic data and "Turn on the Diagnostic Data Viewer" were turned on with
`SystemSettingsAdminFlows.exe FeedbackOptinLevel 3` and `SetEventTranscript 1`, run by a scheduled
task, then off again with `SetEventTranscript 0` and `FeedbackOptinLevel 1`; the
registry values and services were checked against what they were before (turning the viewer off
deletes the database). The database had 22 events after about 20 minutes. Kept:

| Row | Event | Why it was kept |
| --- | --- | --- |
| 1 | `TelClientSynthetic.EventTranscriptEnabled_0` | The viewer was turned on: no user SID, the friendly binary name ends in a NUL |
| 2 | `TelClientSynthetic.ReentrancyMonitor_EventOverThreshold_0` | Same producer, the next instant |
| 3 | `Microsoft.Windows.Security.CodeIntegrity.Activity.WespSubject` | Code integrity checked `SystemSettingsAdminFlows.exe` (provider group 2, `is_core` 1) |
| 10 | `Microsoft.Windows.Shell.HardwareRequirements.MeetsRequirementResult` | A user's event from a service DLL |
| 11 | `Microsoft.NotepadApp.ProcessLaunchStart` | Notepad started on the desktop (by another test using the VM), two tags |
| 14 | `Win32kTraceLogging.AppInteractivitySummary` | Notepad's interactivity summary, with the app's own `AggregationStartTime` |

Left out: Microsoft Edge's events (with the browser's client ID), the display inventory events
(with the monitor's EDID), the pinned items of the taskbar and the events that only repeat the
kept ones.

Every event's `timestamp` is the FILETIME of the payload's `time`, in UTC. On the VM, though,
all 22 event times were 4 days, 10 hours and 9 minutes behind the system clock: the viewer was
turned on at about 09:19 UTC on December 27 and its first event says 23:10 UTC on December 22.
The VM had been paused and resumed several times, and Windows set the system clock forward after
each resume (System log, Kernel-General event 1); the telemetry client's clock did not follow.
The system clock itself was right (the Capability Access Manager times of the same day match
the scripts' logs), and the AppInteractivitySummary payload shows it: its
`AggregationStartTime` is 2026-12-27T09:12:13.7845383Z, 4 days, 10 hours and 9 minutes after its
event time minus the aggregation's 831 seconds.

### Identifiers replaced

| Where | Replaced with |
| --- | --- |
| The user SID (`sid`): the VM's machine SID part | `S-1-5-21-1000000001-1000000002-1000000003-1000` (the RID is kept) |
| The device ID (`ext.device.localId`, `s:` and a GUID) | `s:00000000-0000-4000-8000-00000000D001` |
| The user ID (`ext.user.localId`, `w:` and a GUID) | `w:00000000-0000-4000-8000-00000000A001` |
| The shell ID (`ext.utc.shellId`) | `1000000000000001` |
| The trace ID (`ext.utc.stId`, a GUID) | `00000000-0000-4000-8000-00000000C003` |
| Notepad's process GUID (`data.ProcessId`) and app session ID (`data.AppSessionId`) | `00000000-0000-4000-8000-00000000C001`, `00000000-0001-0007-0000-00000000C002` |
| The command line hash (`data.CommandLineHash`) | `1` |
| The experiment IDs (`ext.os.expId`) | `MD:1` |
| The client epoch (`ext.utc.epoch`) | `1000` |
| The device sample value (`ext.utc.dvcSample`, derived from the device) | `50.0` |
| The hardware maker and model (`ext.protocol.devMake`, `devModel`) | `Contoso Ltd.`, `Contoso Virtual Machine` |

Still there: the operating system build (`10.0.26300.10251.arm64fre.ge_release.240331-1435`), the
time zone (`+09:00`), the event sequence numbers, the boot ID (7), the versions of Notepad and
svchost.exe, the signature and file hashes of Microsoft's `SystemSettingsAdminFlows.exe`, the
monitor and window sizes, the iKey (Microsoft's, the same as in plaso's database), the
`provider_groups`, `producers` and `tag_descriptions` rows and the times. No host name, user
name, path or IP address was in the kept events.

SHA-256 of the uncompressed files:

```
6b3ffba99cbbad22aaeae243926b20a7ac771411ae17e45c7ec50d23366d5905  plaso/EventTranscript.db
63f6f25bf22c26b4a133144eb97d82625d38f8d2f5de3746b232007c6c0e1a66  vm/EventTranscript.db
ae887a630b338f331b238b1ce08e7362ea02fd2ffced17786e87623125cef5d6  vm/EventTranscript.db-wal
da8e88ee884da96ef23d6eb676fb1e5782f7387e15d543cd40eae9d026fccb82  synthetic/windows11/EventTranscript.db
d05852a865fd7c33d0f3704d49292e259a21b27c161e803e6c259b0e8b7ef835  synthetic/windows11/EventTranscript.db-wal
31e1cd372f646eddbdc3b51f741f79e2940e04dc65c440db30b9f178579eae80  synthetic/events-only/EventTranscript.db
ef20ecb1b8804a1fac81e219d99fd8f2ed78fe6e107f3d4bb62e181224a2b53c  synthetic/not-transcript/EventTranscript.db
c9db02d7479de4b37786ddca203a55e0202d007eee85f0df498183cd19f885f5  synthetic/reused-ids/EventTranscript.db
d80f47966f03934216abac66ecd345f96646365e897f94e2b09f1ebebaa33ed2  synthetic/reused-ids/EventTranscript.db-wal
```

## Independent readings

Every value `tests/event_transcript_cli.rs` checks was compared with these readings:

- plaso's own test (`tests/parsers/sqlite_plugins/windows_eventtranscript.py` at the commit
  above): 2,526 events, and the first event's name, hash, time
  (2021-08-17T11:27:06.2573347Z), keywords (0x800000000000), `is_core`, logging binaries,
  producer, provider group, payload size, iKey, version and empty SID.
- A Python script written separately from Juntei's code: Python's `sqlite3` module (which
  applies the committed `-wal` frames itself) reads every event and the lookup tables, and
  converts the FILETIMEs, the tag names (English first), the NULs and the payloads itself. All
  50,860 values of the 2,543 live events of these databases are equal, and so are the 440
  values of the VM's own 22 events. The same script reads every committed state of each `-wal`
  file: the deleted event Juntei reports from a `-wal` frame is in an earlier state and not in
  the last one, and the uncommitted event is in none. The two events deleted before the last
  checkpoint are the ones `make_fixtures.py` deleted.
- In plaso's database every event's `timestamp` equals its payload's `time` (2,526 of 2,526).
