# Diagnostic Data (EventTranscript.db)

## What the database records

Windows sends diagnostic data to Microsoft through the Connected User Experiences and Telemetry
service (`DiagTrack`). With **Turn on the Diagnostic Data Viewer** (Settings > Privacy & security >
Diagnostics & feedback, under View diagnostic data), the service also keeps a copy of every event
in an SQLite database, `EventTranscript.db`, for the Diagnostic Data Viewer app to show. The
setting is off by default, so most computers do not have the database.

Each event has a name (such as `Win32kTraceLogging.AppInteractivitySummary` or
`Microsoft.NotepadApp.ProcessLaunchStart`), a time, the SID of the user it concerns (empty for the
system), the binary that logged it, the producer (Windows, Microsoft Edge and others) and a JSON
payload: `data` holds the event's own fields, `ext` the device, operating system, app and user it
came from. Privacy tags sort the events: Browsing History, Product and Service Usage, Product and
Service Performance, Software Setup and Inventory, Device Connectivity and Configuration and
others. Events an investigation can use include:

- `Win32kTraceLogging.AppInteractivitySummary`: an app in the foreground, with its
  `AggregationStartTime`, how long it was in focus and the seconds of keyboard, mouse and other
  input, by app ID and version;
- Microsoft Edge's `…HistoryJournal…` events (tagged Browsing History): the pages navigated to,
  with `navigationUrl`, the page title, the tab and the referrer;
- app launches (`Microsoft.NotepadApp.ProcessLaunchStart` and others), software installation and
  update events, devices and their drivers.

<span class="evidence-strength">Best conclusion:</span> the telemetry client recorded this event,
with this payload, at the event time by its own clock. What an event shows depends on its
producer and payload: many events are periodic summaries or state reports, not actions.

## Location and collection

```text
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db-wal
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db-shm
```

The database exists only while the viewer is on: turning it off deletes the database. The service
keeps it open in SQLite's write-ahead log (WAL) mode, so its newest events are only in
`EventTranscript.db-wal` until SQLite copies them into the database file. Always collect the
`-wal` file; the `-shm` file is only an index of the log and is not needed. Copy the files from a
volume shadow copy or with a collector that reads locked files. Directory input and `auto-parse`
read every `EventTranscript.db` at any depth with the files beside it; use `-f` for one database.

The settings are in the registry: `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Diagnostics\DiagTrack\EventTranscriptKey`
(`EnableEventTranscript` 1 while the viewer is on) and the diagnostic data level in
`HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\DataCollection` (`AllowTelemetry` 3 for
optional diagnostic data). Juntei does not read them.

## Analyst cautions

- `Time` is the event's `timestamp` column, a FILETIME in UTC. It is the same instant as the
  payload's `time` in every database tested. It is the telemetry client's clock, though, which
  can differ from the system clock: on a lab VM that had been paused and resumed, every event time
  was 4 days and 10 hours behind the system clock, because Windows set the system clock forward
  after each resume and the telemetry client's clock did not follow. Compare a few events with
  other sources before relying on the times. An `AppInteractivitySummary` event helps: its time is
  the end of its aggregation, so its `AggregationStartTime` plus `AggregationDurationMS` should be
  near the event time, and its `AggregationStartTime` came from the system clock in the lab VM's
  database.
- By default the database keeps up to 1 GB or 30 days of events, whichever comes first, and
  older events are removed (Microsoft's Diagnostic Data Viewer documentation; the viewer app can
  change the limits). `TelClientSynthetic.EventTranscriptEnabled_0` records when the viewer was
  turned on: it was the first event on the lab VM.
- `UserSID` is empty for system events. Well-known SIDs are named in `User`; a local or domain
  account's SID is not resolved to a name, because the database does not hold one. The payload's
  `ext.user.localId` and `ext.device.localId` are identifiers of the user and device for
  telemetry, not names.
- `LoggingBinary` is the program or DLL that logged the event (`svchost_?<dll>?` for a service in
  `svchost.exe`, a package full name for a packaged app, `?unknown?` when Windows did not know).
  It is not always the program the event is about: read the payload.
- Tags come from the database's own tables (`event_tags` and `tag_descriptions`), in English where
  the database has an English name.
- A payload is kept as the JSON object it is. A payload that is not a JSON object, or is longer
  than 1 MiB, is kept as text (cut at 1 MiB) and named in `Problems`.
- The `-wal` file keeps older versions of pages. Deleted events that survive there or in free
  space are recovered with `Status` `Deleted`, a confidence and where they were found. Copies of
  events still in the table are not written; carved records without a time (rebuilt from the
  table's shape) are left out and counted in the database's problems.

## Parse with Juntei

```text
Usage: juntei parse-sqlite event-transcript <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for EventTranscript.db
  -f, --file <FILE>      File path to EventTranscript.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite event-transcript -d EventTranscript -o event-transcript.csv
juntei parse-sqlite event-transcript -f EventTranscript.db -t jsonl \
  | jq 'select(.EventName | test("HistoryJournal")) | {Time, url: .Payload.data.navigationUrl}'
```

CSV is the default file format. With `-t csv`, `-t json` or `-t jsonl` and no `-o`, records go to
stdout. Without either option, only a summary is displayed. Add `-C` to overwrite an existing
output. The output is never written over the database or its `-wal` or `-shm` file, even with
`-C`.

Juntei reads the database without SQLite and without changing it, applying the committed frames of
its `-wal` file as SQLite would. It writes one record per row of `events_persisted`, with its
producer, provider group, tags and categories from their tables, then the recovered deleted
events. Columns are found by name, so the producer names of `user_version` 11
(`producer_id_text`) and 12 (`producer_id_name`) are both read, and a database without the lookup
tables keeps its IDs. Up to 5,000,000 events are read from one database.

The summary counts the databases (and how many had a `-wal` file applied), the events, the event
names, the events per producer, the user SIDs, the range of event times, the events without a
time, the deleted events recovered, the rows of uncommitted or invalid log frames and the
problems. A database whose `-wal` file is missing, unreadable or damaged is reported and read as
far as possible. A file named `EventTranscript.db` that is not this database is reported and
skipped; the other databases are still read.

## Output fields

| Field | Interpretation |
|---|---|
| `SourceFile` | The database read, relative to the input directory, or its name with `-f`. |
| `Status` | `Live` identifies current rows and `Deleted` identifies recovered deleted rows. `Uncommitted` marks rows from a transaction without a commit. `InvalidWAL` marks rows from an invalid log frame. Both remain in the export and are excluded from deletion counts and `super-timeline`. |
| `Time` | The event's time (UTC), from `timestamp`, by the telemetry client's clock. |
| `EventName`, `EventNameHash` | `full_event_name` (the provider's name and the event's) and its hash, which the tag tables use. |
| `Producer`, `ProducerID` | The producer's name from `producers` (Windows, Microsoft Edge and others) and its ID. |
| `ProviderGroupGUID`, `ProviderGroupID` | The provider group's GUID from `provider_groups`, and its ID. |
| `LoggingBinary`, `FriendlyLoggingBinary` | The binary that logged the event and its friendly name, without the NUL characters some rows end with. |
| `UserSID`, `User`, `UserSource` | The SID the event concerns, as stored. `User` names well-known SIDs only (`UserSource` `WellKnownSID`); empty for any other SID. |
| `Tags` | The event's privacy tags, from `event_tags` and `tag_descriptions` (`, ` between them in CSV). A tag without a description keeps its number. |
| `Categories` | The event's categories, from `event_categories` and `categories`, when the database has any. |
| `EventKeywords`, `IsCore`, `CompressedPayloadSize` | As stored: the event's keyword bits, whether it is a core event and the payload's compressed size when sent. |
| `Payload` | The JSON payload: compact JSON text in CSV, the object itself in JSON and JSONL. Text when it is not a JSON object or is too long (see `Problems`). |
| `RowID` | The event's row ID. |
| `OtherColumns` | Columns of the row that are not interpreted and have a value (`extra1` to `extra3`). |
| `Confidence`, `RecoveredFrom`, `LostColumns` | For a recovered row: how sure the match with its table is, where its record was found (page, offset, free space or an older `-wal` frame), and the columns whose values were lost. |
| `Problems` | Times that are not times, IDs that are not in their table, payloads that are not JSON objects or were cut, and damage. Do not suppress. |

A time of 0 gives an empty field; a time that is not a FILETIME after 1980 is left out of its field
and named in `Problems`. JSON and JSONL have the same fields in the same order with typed values:
numbers stay numbers and missing values are `null`. `Tags`, `Categories` and `LostColumns` are
lists, `Payload` and `OtherColumns` objects. `auto-parse -Z` converts `Time` and leaves the payload
as stored.

## Timeline behavior

`auto-parse` saves the records as `SystemInformation/EventTranscript.csv` (or `.json`/`.jsonl`)
and adds them to the combined `-j` timeline. `super-timeline` makes one event per event with a
time:

| Field | Event |
|---|---|
| `Time` | `Diagnostic data event (<event name>)` |

It is `recorded_activity`. The event's path is the logging binary and its user the well-known
name, else the SID. The payload stays in the parsed output only. An event without a time stays in
the parsed output and is counted as untimed.

## Investigation strategy

1. Check the clock first: compare the first and last event times with the collection time, and an
   `AppInteractivitySummary` event's `AggregationStartTime` with its event time.
2. Filter `Tags` for Browsing History and read `Payload.data.navigationUrl` for the pages Edge
   navigated to.
3. Read `AppInteractivitySummary` events for the apps in the foreground, how long and with how
   much input, and app launch events for programs started.
4. Look at `Tags` Software Setup and Inventory for software installed, updated or removed.
5. Corroborate with [Web Browsers](browser.md), [Windows Timeline](activities-cache.md),
   [SRUM](srum.md), [Prefetch](prefetch.md) and event logs.

## Tested versions

- Plaso's public database: Windows 10 build 19041, `user_version` 11, 2,526 events of Windows and
  Microsoft Edge; the values match plaso's test.
- A lab VM's database: Windows 11 build 26300, `user_version` 12, with its `-wal` file. Six of its
  events are kept in the tests, with identifiers replaced.
- Synthetic databases: tags in two languages, categories, producers and provider groups that
  point nowhere, payloads that are not JSON or too long, missing times, deleted and uncommitted
  events, the events table without its lookup tables, and damaged, missing and foreign files.

The results were compared with an independent reading by Python's `sqlite3` module. See
[Validation](../resources/validation.md#diagnostic-data).

## Further Details

- [Microsoft — Diagnostic Data Viewer overview](https://learn.microsoft.com/en-us/windows/privacy/diagnostic-data-viewer-overview)
- [SQLite — Write-Ahead Logging](https://www.sqlite.org/wal.html)
- [Plaso — EventTranscript parser](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_eventtranscript.py)
