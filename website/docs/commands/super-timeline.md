# Super Timeline

`super-timeline` turns parsed artifacts into events with a common schema. Output is **unsorted by
default**: it follows the discovered input-file order and each parser's projection order, independently
of worker completion order. Add `--sort` for chronological ordering and duplicate consolidation.
A Prefetch record can contain several execution times; an MFT record can contain eight or more
file timestamps. Each becomes a separately labeled event. This makes it easier to compare evidence
from different sources without losing what each timestamp actually means.

Start with the results of [`auto-parse`](auto-parse.md), rather than the original evidence directory:

```bash
juntei auto-parse -d evidence/ -o parsed/
juntei super-timeline -d parsed/ -o SuperTimeline.csv
```

Keep the parsed files, manifests and original evidence. The timeline is a projection for analysis;
it does not replace those records or create a native Plaso storage file.

## Usage

```bash
# Native CSV (default)
juntei super-timeline -d parsed/ -o SuperTimeline.csv

# Chronological CSV with duplicate consolidation
juntei super-timeline -d parsed/ -o SortedTimeline.csv --sort

# Native JSON Lines
juntei super-timeline -d parsed/ -o SuperTimeline.jsonl -t jsonl

# Combine native records and an existing Hayabusa JSONL timeline
juntei super-timeline -f NativeRecords.jsonl --hayabusa Hayabusa.jsonl \
  -o SuperTimeline.jsonl -t jsonl

# Timesketch import profile; also available with CSV
juntei super-timeline -d parsed/ -o Timesketch.jsonl -t jsonl --profile timesketch

# Default: compact rows, gzip output (SuperTimeline.csv.gz)
juntei super-timeline -d parsed/ -o SuperTimeline.csv.gz

# Full detail, plain CSV
juntei super-timeline -d parsed/ -o FullTimeline.csv --full --no-compression

# One row for a record's events at the same time, listing every meaning
juntei super-timeline -d parsed/ -o SuperTimeline.csv --merge-times

# One standalone CSV needs an artifact identifier and, if unavailable, a computer name
juntei super-timeline -f MFT.csv --input-artifact mft --computer HOST01 \
  -o Host01Timeline.csv

# Reduce the time range, memory used by sorting, or number of workers
juntei super-timeline -d parsed/ -o IncidentTimeline.jsonl -t jsonl \
  --timeline-start "2026-10-20T06:00:00Z" --timeline-end "2026-10-20T14:00:00Z" \
  --sort --memory-limit 64 -T 4 --temp-dir scratch/
```

`--hayabusa FILE` can be repeated or used on its own. It imports existing event/alert timestamps
and rule context without running Hayabusa. Informational events whose `Details` is a string are
supported. `--artifact mft,prefetch` restricts the projection to selected artifact identifiers.
Time limits are inclusive and require an explicit UTC offset or `Z`.

### Choosing an input

| Input | How it is identified |
|---|---|
| `-d DIR` | `manifest.json` lists successful primary tasks, artifact IDs, computers and exact output files. Secondary `auto-parse -j` tasks are excluded to prevent importing both copies. Rows from primary WMI tasks marked `partial` also count toward the untimed total. |
| `-f FILE` | Native JSON/JSONL uses embedded `Artifact` and `Comp` fields. Untagged exports need `--input-artifact`; standalone CSV always requires it. |
| `--computer NAME` | Fallback when the input record has no computer name; otherwise an unknown computer is explicitly `Unknown`. |
| `--hayabusa FILE` | JSONL with Hayabusa timestamps, rule metadata, computer and, when present, `EvtxFile`. |

Current manifests support relocation of the parsed directory: recorded absolute output paths are
resolved under the new directory. Inputs must remain inside it, including symbolic-link targets.
Legacy per-artifact Amcache, SRUM and Jump Lists directories are supported; category directories
need explicit `OutputFiles`.

Current manifests with output-relative paths and flattened multi-table exports are supported. The command recognizes every artifact scheduled by automatic parsing, including the newer browser, WebCache, Outlook and UAL tables.

When a manifest identifies a VHDX or E01 image, source references include the image and internal path, and the image name is retained in event context. The temporary staging workspace is not needed to read the parsed results.

A raw source is taken from the record or an unambiguous manifest command. With `-d`, raw-source
references are relative to the evidence directory, and `Details.ParsedFile` is relative to the parsed
directory. SRUM CSV tables are assigned to a database only when the host has one uniquely
identifiable collected SRUDB.dat. Otherwise `SourceFile` points to the parsed file and
`Details.RawSourceAvailable` is `false`.

A standalone input is referenced by its filename. Inputs with the same filename use distinct
`./Inputs/<ID>/<filename>` references. Absolute raw-source paths outside known evidence roots use
`./Sources/<ID>/<filename>` identifiers. These opaque references retain source distinctions without
exporting the analyst's absolute directory names; consult the native record using `ParsedFile` and
`InputRecord` for the original source. Paths recorded in the evidence, such as Windows executable
paths, remain unchanged.

Current Juntei inputs use abbreviated labels such as `Comp`, `Filename`, `Args` and `Attr`. MFT CSV also accepts the current `File`, `SN`, `ParentEntryNum`, `ParentSN`, `Type`, `USN`, `LogfileSN` and `HasADS` headers, keeping sequence-number generations and DOS/ADS distinctions intact. Older exported labels remain accepted, and `SourceField` retains the spelling in the actual input. Hayabusa input retains its own `Computer` field. Boot-sector and security-descriptor metadata without event timestamps remains in the original parsed results; it does not create timeline events.

## Common event fields

| Field | Meaning |
|---|---|
| `Timestamp` | UTC RFC 3339, written with nine fractional digits for consistent ordering. Padding does not add precision. |
| `Comp` | Computer associated with the input record. |
| `Artifact` | Stable artifact identifier such as `mft`, `prefetch`, `srum` or `hayabusa`. |
| `TimestampType` | Description of the timestamp's meaning, such as `MFT SI Data modified`. |
| `User` | Recorded account or SID when the adapter has one; may be empty. |
| `Path` | Affected file, registry key or other artifact-specific object. |
| `Message` | Short description for a timeline viewer. The native profile leaves it empty when it would only repeat `TimestampType: Path`; the Timesketch profile always fills it. |
| `SourceFile` | Evidence-relative raw-source reference, or a relative source identifier when its root is unknown; otherwise the parsed-file fallback described above. |
| `SourceField` | Exact parsed field or nested location used for the timestamp. |
| `RecordID` | Artifact-specific record identity. It is not necessarily an EVTX Record ID. |
| `Details` | Structured context including the original timestamp, precision, time basis, time role, parsed file, input record/location and available recovery/rule metadata. Values at their defaults are left out, as listed below. |

In CSV, `Details` is a quoted JSON cell. In JSONL it is an object. The Timesketch profile changes
`Timestamp`, `TimestampType` and `Message` to `datetime`, `timestamp_desc` and `message`, respectively,
while keeping the other provenance fields. Those are the
[three required Timesketch import fields](https://timesketch.org/guides/user/import-from-json-csv/).

`Details` deliberately contains selected context, rather than full binary data or every native
record field. Long strings, arrays and objects are bounded and marked `ProjectionOmitted`.
Look up `Details.ParsedFile`, `InputRecord` and, when present, `Location` to inspect the complete native record.
For CSV, the record number counts CSV records after the header, not physical lines inside quoted
cells. For JSONL it is the line number; for JSON it is the top-level document number plus a nested
location.

The combined `-j` output and `super-timeline -d` link identical records from the same path and
volume within one collection. The current record wins, then the most recent historical copy.
`AlsoInShadowCopies` lists other source IDs. `DuplicateOf` points back to the retained source in the
individual tables. Use `-f` on one such table to keep every row. `--include-collection-times`
preserves the separate container times of identical shortcuts and Jump Lists.

### Values left out of `Details` { #values-left-out-of-details }

To keep the timeline small, `Details` leaves out a value that is at its default or repeats another
column. An absent key means:

| Key | When absent |
|---|---|
| `Location` | Empty. |
| `RawSourceAvailable` | `true`. |
| `TimeBasis` | `Explicit UTC offset`: the original value had a UTC offset or `Z`. |
| `Image` | The image named at the start of `SourceFile`, before `!/`. |
| `OriginalTimestamp` | `Timestamp` with as many fractional digits as `TimePrecision` gives, ending in `Z`. |
| MFT `EntryNum`, `SN` | The entry and sequence numbers in `RecordID` (`MFT:<entry>:<sequence>`). |
| MFT `HasADS`, `uSecZeros`, `SI<FN`, `Copied` | `False`. |
| MFT `InUse` | `True`. |
| MFT `SI-Flags` | `None`. |

These MFT defaults apply to Juntei's MFT CSV, which always has those columns. Native MFT JSON records
have no such fields, so their events never list them.

`TimePrecision` gives the unit of the last recorded digit: `1s`, `100ms`, `10ms`, `1ms`, `100us`,
`10us`, `1us`, `100ns`, `10ns` or `1ns`, or `day` for a date. It describes the recorded value, not
the resolution of the clock that wrote it.

## What the times mean

A timestamp is evidence about a recorded object. It is not, by itself, proof of execution or an
attack. The adapters intentionally keep these distinctions:

| Artifacts | Timeline interpretation |
|---|---|
| MFT | Separate SI and FN modification, access, metadata-change and creation times; named FN attributes remain distinct. With `--sort`, repeated SI fields on filename rows are consolidated. ADS rows' shared base-file times are excluded in both modes. Recovered FILE-record slack names keep separate recovered-FN events. An 8.3 short name whose FN times all match its long name's in the same directory is written as `Details.ShortName` on the long name's events instead of as separate events. A short name with any different time keeps its own events, and so does each short name when the directory holds several of the entry's hard links with short names. |
| I30 | Stored FN/index metadata, with slack/recovery context when available. These are not timestamps of the directory-index write. |
| USN Journal | Journal record timestamp and update reasons. A record can describe several changes; it does not necessarily record their precise start time. |
| LogFile | Stored redo/undo timestamp snapshots and filename metadata. Redo and undo remain separate. LSNs and file offsets are identifiers, never converted to dates. |
| Prefetch | Recorded execution times. With `--sort`, these are consolidated with the matching Prefetch timeline export. Referenced volume-creation metadata is labeled separately. |
| Browser SQLite databases | Recorded visits, recovered page last-visit metadata, download start/end, cookie creation/access/expiry and form-history first/last use or deletion tombstones. A download end does not by itself prove success or execution; a cookie expiry is a configured deadline. Recovery status, confidence and origin remain in context. |
| Internet Explorer / legacy Edge WebCache | Stored entry access, creation/modification, expiry and synchronization, download starts, cookie metadata and container access/scavenging. Cache bookkeeping is not automatically evidence of a user opening a page. |
| Outlook PST, OST, MSG and OFT | Message submission/delivery; folder, item and attachment creation/modification; calendar start/end/reminders; task start/due/completion/reminders; and explicitly typed time properties. Scheduled times do not prove a meeting occurred, a reminder fired or a program executed. A stored delivery time does not prove the message was read. |
| User Access Logging (UAL) | First/last access metadata, database insertion/creation, first/last seen and stored operating-system boot time. Role, account, source address and daily counters remain context. Daily dates/counts are not invented midnight logons; untimed identity and DNS rows remain in the original parsed results. |
| Group Policy analysis | GPO and WMI filter creation and change and the last change of each GPO, link and WMI filter attribute from replication metadata (with its version and domain controller). Preference edits and Group Policy processing are the Group Policy files' and registry state's events. A change time doesn't say who made the change; SYSVOL file times are left to the `$MFT`. |
| [Group Policy](../artifacts/group-policy.md#timeline) (`group-policy`, `registry-group-policy`) | The timeline distinguishes a preference edit in UTC, the containing key's last write and processing start and end times. The original refresh string has no reliable offset. It stays out of the timeline, as do untimed script registrations. |
| [Active Directory (NTDS)](../artifacts/ntds.md#timeline-behavior) | Object creation and deletion, password changes, account expiration, changes to group membership and the last logon, both on this domain controller and replicated. The replicated last logon can be up to 14 days behind. |
| [AD CS (CertLog)](../artifacts/certlog.md#timeline-behavior) | Request submission, resolution and revocation, plus the initial and last distinct CRL publication attempts. Certificate validity dates do not establish when a certificate was used. |
| [BITS](../artifacts/bits.md#timeline-behavior) | Job creation, last modification and transfer completion. The source file time stays in the details. |
| Amcache | Inventory key last writes, parent volume key context, recorded install dates and PE link metadata. Inventory presence or LinkDate alone does not prove execution. |
| ShimCache | Stored file modification, cache-update metadata and cache key last write. None is automatically an execution timestamp. |
| SRUM | Provider timestamp/bucket, connection start, explicit start/end interval fields and application-identifier metadata. Bytes, duration and other counters are not dates. |
| LNK | Target MAC timestamps, tracking-identifier creation and shell-item times. They describe stored target metadata, not necessarily when the shortcut was opened. |
| Jump Lists | Entry last-use metadata, tracking-identifier creation and embedded LNK target times. The default omits collection-side container file times. |
| Notepad tabs | Each tab's stored file time, labeled `Notepad tab stored file modification`, with the file's path: the file's last write time when Notepad read or saved it, which Notepad keeps while the tab has unsaved changes. It is not when the text was typed, and the tab files' own times come from the `$MFT`. |
| RDP bitmap cache | No events: cached tiles have no times. Their records stay in the parsed input. |
| Windows notifications | When each notification arrived and when it is set to expire; when an app's handler was created (the app registered for notifications) and last changed; when a push channel was opened and when it expires. An arrival shows that Windows received the notification, not that the user saw it; expirations are scheduled deadlines. |
| Windows Timeline | An activity's start and end, when the service and the recording device last changed it, when the cloud created it, its scheduled expiration and a pending upload's creation and expiration, each labeled with what it means. A synchronized activity can come from another device of the account, so it does not by itself show that anything ran on this computer; expirations are scheduled deadlines. |
| [Capability Access Manager](../artifacts/capability-access.md#timeline-behavior) | Each use's start and stop (`Capability use started (webcam)`, `Capability use stopped (webcam)`), with the program path or package family name as the path. Prompt, identity and setting rows stay in the parsed input. A use does not show what the program recorded. |
| [Diagnostic data](../artifacts/event-transcript.md#timeline-behavior) | Each event's time, labeled `Diagnostic data event (<event name>)`, with the logging binary as the path; the payload stays in the parsed input. The time is the telemetry client's clock, which can differ from the system clock. |
| .NET CLR usage logs | No events: the logs hold no times. Use the `$MFT` and USN Journal records of each log file. Their records stay in the parsed input. |
| PowerShell history | No events: history lines have no times, and `FileLastWriteTime` is the file's, not a command's. Their records stay in the parsed input. |
| Recycle Bin | When each item was moved to the bin, with the bin's user, the original path and whether the deleted content was collected. It is not when the bin was emptied, and not the item's own file times. |
| Remote access tool logs | Each event's time, labeled with the tool and the event (`AnyDesk session request`, `TeamViewer connection`), and a connection's end. A local time without an offset needs `--assume-offset`; Splashtop's `SPLog.txt` writes no year and ScreenConnect's `user.config` no time, so their records stay untimed. |
| Windows Search index | The created, modified and accessed times the indexer copied from each item, the time it indexed the item, an Internet Explorer history item's visit time and an activity's start and end; the gatherer's modification time only for an item the property store holds no modification time for. The same for the ESE and the SQLite index. An indexing time is when the indexer read the item, not when a user opened it. |
| [Thumbnail caches](../artifacts/thumbcache.md#timeline-behavior) | Only Windows Vista's index has times: the source file's last modification, once for each cache that holds the thumbnail. It is not when the thumbnail was made or shown. Caches of Windows 7 and later make no events. |
| Defender detection history | Initial detection, last status change and remediation times, on each resource's record. The tracking start time is an integer read as a FILETIME, used only with `--include-interpreted-times`. |
| Defender quarantine | Entry timestamp and stored resource creation/access/write times. Extraction times are not evidence of endpoint activity. |
| BAM, UserAssist, FeatureUsage | Recorded activity fields where present, with key last-write context kept distinct. A counter without a time does not create an event. |
| RecentDocs, MRU, Open/Save MRU, ShellBags, Office | Recorded use/trust/shell-item times and key context. A list's key time is not the individual last-use time of every item in the list. |
| SAM and LSA secrets | Recorded account logon/password/expiration or secret-set metadata and related key times. These do not replace authentication event logs. |
| [DPAPI](../artifacts/dpapi.md#timeline-behavior) | A Credential Manager credential's last write (only once opened: its time is encrypted), a vault credential's last write and the preferred master key's expiry, with the target or file as the path. No event holds a secret, even from an output made with `--reveal`. Master keys and CREDHIST entries hold no times of their own. |
| [WMI Repository](../artifacts/wmi-repository.md#timeline-behavior) | Not placed on the timeline. The repository header times record when the WMI service opened the repository, not when an object was created or changed. Rows count as untimed. |
| Services, TaskCache, registry persistence, BCD | Key/configuration metadata and explicitly recorded task times. Service-key writes alone do not prove service execution. |
| Networks and USB | Network profile/lease and device-install/arrival/removal fields, with registry key context. Native USB user MountPoints2 times retain the corresponding user-hive source. |
| System Info, installed programs, AppCompat, application history | Explicit install, shutdown, inventory/activity and key metadata fields. Native System Info profile/version arrays retain their nested times. |
| Audit policy, security settings, MuiCache, generic registry | Key last-write times when supplied; untimed values/counters remain available in native input. |
| Persistence Hunter | Supporting key last write and correlated change time. A finding is not itself a timestamped installation or a verdict of compromise. |
| Windows Firewall logs | Every line's time, labeled with what the firewall did (`Windows Firewall allowed inbound connection`, `Windows Firewall dropped inbound packet`) or, for an `INFO-EVENTS-LOST` line, `Windows Firewall could not log every event`, with the protocol, addresses and ports as the path. The times are local without an offset, so they need `--assume-offset`. An allowed connection does not show that the session worked. |
| IIS | The logged time of each request that matched a Sigma rule, with the rule title as the timestamp type. Use `--include-iis-requests` to add every row from `IIS-Requests` alongside the alerts. A match can be a probe or a failed attempt, so check the HTTP status. |
| Apache, Nginx and Tomcat access logs | The same for `WebAccessLogs-SigmaAlerts`: each match at its request time, converted to UTC from the logged offset. Use `--include-web-requests` to add every row from `WebAccessLogs-Requests`; lines that are not access log lines have no time and are left out. |
| Hayabusa | Event/alert timestamp with rule, level, channel, event ID and available detail context. Multiple rules and distinct correlation rows remain separate. |

The default export retains every timestamp projection, including repeated metadata; only an 8.3
short name's FN times that repeat its long name's are written once, as described above. It performs
no global sorting or duplicate consolidation. With `--sort`, duplicate projections are consolidated;
this can produce fewer rows than an unsorted export of the same inputs. Multiple equal timestamps
with different meanings or evidence sources are retained in both modes. Duplicate identity
includes the computer, source, artifact, record, time meaning and recovery state. Consolidated rows
record `DuplicateCount` and bounded alternative paths/source fields. Distinct sources are never
merged merely because their paths and timestamps look alike. When the raw source cannot be resolved,
input-record identity is retained to avoid collapsing different captures.

`--merge-times` writes one row for a record's events at the same time when nothing but their
meaning and source field differs. `TimestampType` and `SourceField` then list every merged value in
projection order, separated by ` | `, for example
`MFT SI Data modified | MFT SI Metadata changed | MFT SI Created`. A filter for one meaning must
look for it within the list. Events with a different path, source or `Details` stay in their own
rows.

### Precision, local times and assumptions

Known UTC fields and timestamps with explicit offsets are normalized to UTC. Original values and
their recorded precision are retained, including 100 ns FILETIMEs. A source parser or downstream
viewer may already have rounded a time; this command cannot restore lost precision.

Some shell-item/FAT fields have local-time semantics even when an upstream parser serializes them
with `Z`. The timeline preserves the parsed value and field origin; it cannot recover the missing
endpoint time zone or validate an upstream conversion. Verify the raw artifact and endpoint settings
before using such a time for precise cross-host correlation.

A naive timestamp with no artifact-defined time zone is counted as unresolved, rather than silently
treated as UTC. If the evidence justifies it, supply a signed fixed offset:

```bash
juntei super-timeline -f Amcache.jsonl --input-artifact amcache \
  --assume-offset "+09:00" -o Timeline.csv
```

Date-only values require that option too. Their midnight anchor is labeled as an assumption with
**day precision**; it is not an observed midnight event. Time-zone names and daylight-saving rules
are not accepted. Missing, zero, invalid and out-of-range values do not produce synthetic epoch
events. An explicitly recorded valid 1970 date is retained.

Four optional categories are excluded by default:

- `--include-collection-times`: LNK/Jump List source-file metadata on the collection/analysis
  filesystem. These events are labeled `collection_filesystem`, separate from endpoint activity.
- `--include-interpreted-times`: generic registry QWORD values rendered as FILETIME by the registry
  reader. They are labeled `interpreted_value` because many such values are actually counters.
- `--include-iis-requests`: all IIS requests, including those that generated alerts, labeled `IIS HTTP request`. A
  busy web server can log millions of them.
- `--include-web-requests`: all Apache, Nginx and Tomcat requests, including those that generated
  alerts, labeled `Apache HTTP request`, `Nginx HTTP request` or `Tomcat HTTP request`
  (`Web server HTTP request` when the server is not known).

## Output and skipped records { #output-and-skipped-records }

The command writes **only the timeline** selected with `-o`, in the format chosen with `-t`
(`csv` by default, or `jsonl`). It does not create untimed, diagnostic or summary companion files,
or per-record diagnostic spools. Existing companion files from earlier runs are left untouched.

Output is compact and gzip-compressed by default. For example, `-o SuperTimeline.csv` writes `SuperTimeline.csv.gz`. Use `--no-compression` with a filename without a `.gz` suffix for a plain file. Use `--full` to retain every original message, detail and separate MFT short-name row. The two switches work independently.

Compact output folds an MFT short name only when the pairing is unique in both directions and the FN timestamps match before date filtering. Ambiguous names retain separate rows.

A folded name uses the long-name row's parsed file, input record, location and source field. When a reference differs, read `ShortNameInputRecord`, `ShortNameLocation` or `ShortNameSourceField` in `Details` to locate the short name. Timesketch retains its required message in both modes.

The terminal summary reports the number of timeline events and untimed records. Nonzero invalid
timestamp and unresolved-time-zone counts are shown separately. With `--sort`, it also reports the
number of consolidated duplicates. It reports how many short-name times were kept on the long name
and, with `--merge-times`, how many events were merged into another event's row. Keep the original parsed results for records that do not produce
a timeline event and for the full artifact context.

Valid dates awaiting a justified time-zone assumption count as unresolved time zones, rather than
invalid timestamps. No timestamp is invented, and records without a usable mapped time are not
inserted into the timeline as synthetic epoch events.

Records with valid times outside the requested range are counted as filtered, not untimed.
A successful export means the selected parsed inputs were processed successfully; it does not
mean every artifact was collected, every field has a timestamp or every attack is detectable.

CSV exports can flatten nested metadata: System Info profiles, USB user mount points, shell items
and other structured context can be richer in native JSON/JSONL. Use native input when those
fields matter. The timeline cannot reconstruct data omitted by a CSV export. Unsupported artifact
IDs and malformed input files cause an error instead of a success containing partial results.

## Performance and output safety

Inputs are streamed and processed in parallel. By default, each worker writes a formatted event
fragment; fragments are concatenated in input-file order without sorting or re-reading their event
structures. CSV has one header even when multiple files are processed. Output order is deterministic
across worker counts; it does not imply chronology.

`Input files` shows the combined size of the selected parsed inputs and Hayabusa timelines.
`Results saved` shows the size of the saved timeline file. Both use the same human-readable
`KiB`/`MiB`/`GiB` units as `auto-parse`.

With `--sort`, buffers spill to a private temporary directory, then bounded merge passes produce
chronological output. Sorting uses full integer seconds and nanoseconds, including dates before 1970.
Equal-time ordering is deterministic across worker counts and sort budgets. A progress bar advances
for each event processed during intermediate and final merges, including repeated passes. It appears
on a terminal and is hidden when output is redirected.

`--memory-limit` applies only with `--sort`: it is the aggregate **sort-buffer budget**, not a
process RSS limit. Input records, JSON object/string overhead, CSV buffers and merge records require
additional memory. Worker count is reduced for small budgets. `--max-record-size` limits a parsed input record (default 16 MiB);
a pretty JSON array/report counts as one top-level input document. Larger documents may need a
higher limit or, preferably, JSONL. CSV parser read-ahead also contributes to this limit.

Temporary disk space must accommodate the formatted event fragments (default) or expanded sort
records and merge passes (`--sort`), in addition to final results. Both modes retain temporary output
staging and protection against publishing failed inputs. A record can yield many events, so the
timeline can be much larger than the input. Filter the time range/artifacts when appropriate and
select a temporary volume with adequate free space.

Ctrl+C cancels cooperatively, removes the private sort/staging directories and exits with code
`130`. On Linux and macOS this also applies to SIGTERM and SIGHUP. Cancellation is checked while
reading, normalizing, merging and writing the timeline, before publication begins. Uncatchable termination
or power loss can still leave temporary files.

Existing outputs require `-C`. The timeline must not overwrite inputs, manifests,
referenced local evidence or their protected evidence directories. Input errors or sort failures
leave the existing timeline untouched. The completed timeline is staged beside its destination
and replaces it atomically. Use a new output filename for each run when retaining an earlier
complete export matters.

## Newer multi-table parsers

Native JSON/JSONL carries each table name. For a standalone CSV, the browser, WebCache and Outlook adapters identify its table from the column schema, so renaming the CSV or using automatic parsing's source suffixes does not change timestamp interpretation. UAL keeps its explicit known timestamp fields; access counters and unrelated date-looking text are not guessed as dates.

Outlook property rows are projected only when their declared type is a time or multiple-time type. A string containing a date remains a string. Embedded messages keep their item IDs and parent references, and attachment extraction times are not substituted for stored attachment timestamps. Untimed file, recipient, contact or property rows remain in the native output, and the terminal summary counts them as untimed.

The same CSV and JSONL output schemas apply to these parsers; adding a new artifact does not add hundreds of CSV columns. Artifact-specific context stays in `Details`.

## Further details

- [Timesketch CSV/JSONL import](https://timesketch.org/guides/user/import-from-json-csv/)
- [Plaso timestamp expansion and legacy CSV](https://plaso.readthedocs.io/en/latest/sources/user/Output-format-l2tcsv.html)
- [Plaso output and formatting](https://plaso.readthedocs.io/en/latest/sources/user/Output-and-formatting.html)
- [Evidence and interpretation](../overview/evidence-model.md)
- [Output formats](../getting-started/output-formats.md)
