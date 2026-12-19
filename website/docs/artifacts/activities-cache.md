# Windows Timeline (ActivitiesCache.db)

## What the database records

Windows 10 version 1803 added Timeline, the activity history Task View showed under the open
windows. The Connected Devices Platform user service (`CDPUserSvc`) records "activities" in an
SQLite database, `ActivitiesCache.db`, one per account that signs in to the computer:

- an application, file or web page opened (`ActivityType` 5, `Open`), with the document's path and
  content URI when the application reports them;
- an application in use, in the foreground (`ActivityType` 6, `AppInUse`), with its start, its
  end and the seconds the user was active in it;
- a copy or a paste (`ActivityType` 16, `CopyPaste`), and with the cloud clipboard, the copied text
  itself (`ActivityType` 10, `Clipboard`);
- Windows settings it keeps there (`ActivityType` 11, `Settings`), such as night light, pen and
  Quick Settings, in a binary payload.

The `Activity` table holds the activities. `ActivityOperation` holds changes queued for upload to
the account's cloud: one row per queued insert, update or deletion. `Activity_PackageId` lists the
application names each activity can be found by.

With "Send my activity history to Microsoft" turned on, activities were uploaded and the
activities of the account's other devices came down to this database. Microsoft stopped uploading
new activities for Microsoft accounts in July 2021; work and school accounts kept synchronizing.
Windows 11 has no Timeline view, and its January 2024 update (KB5034204) removed the option to send
activity history from Windows 11 22H2 and 23H2. Windows 11 still writes the database, with fewer
and shorter-lived records.

<span class="evidence-strength">Best conclusion:</span> the account's activity history recorded
the activity, with the recorded application, document and times. An activity synchronized from
another device of the same account is in the database too: its presence alone does not show that
anything ran on the computer the database came from.

## Location and collection

```text
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db-wal
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db-shm
```

The account folder names the account: `L.<name>` for a local account, `AAD.<identifier>` for a
work or school (Microsoft Entra ID) account and an identifier for a Microsoft account. A profile
can hold several.

The database is in SQLite's write-ahead log (WAL) mode, and the service keeps it open while the
user is signed in. Its newest changes are only in `ActivitiesCache.db-wal` until SQLite copies
them into the database file, and on Windows 11 the file itself can be a single empty page with
every table in the `-wal` file. Always collect the `-wal` file beside the database; the `-shm`
file is only an index of the log and is not needed to read it. Directory input and `auto-parse`
read every `ActivitiesCache.db` at any depth with the files beside it; use `-f` for one database.

## Analyst cautions

- A synchronized activity can come from another device of the account. `PlatformDeviceID`
  identifies the device that recorded an activity: on a computer that never synchronized, every
  activity carries the same value. A set `CreatedInCloud` time means the record went through the
  account's cloud. `IsLocalOnly` 1 marks an activity kept on this device and never uploaded.
- `StartTime` of an `Open` activity is when the application reported the activity, usually when
  the file or page was opened. `EndTime` of an `AppInUse` activity closes a period in the
  foreground that can include short pauses (the payload's `MergedGap`, 600 seconds in the
  samples). `ActiveDurationSeconds` counts the seconds the user was active in it and can be
  shorter than `EndTime` minus `StartTime`.
- `LastModifiedTime` and `LastModifiedOnClient` are when the record was last changed by the service
  and on the device that recorded it. An in-use activity is updated while it lasts, so these
  are near its end, not its start.
- `ExpirationTime` is when Windows deletes the record. It is usually in the future of the other
  times: 30 days after the activity for opened files and applications in use, 7 days for copies
  and pastes, years for settings in the samples. Expired records are deleted, so opened files and
  applications in use cover about the last 30 days.
- The shell records every program started and in use. The files and pages opened appear only for
  applications that report them, such as Notepad, Office and legacy Edge.
- `Clipboard` activities hold copied text, which can be a password or other sensitive data.
- `App` is the application identifier as recorded. A path that starts with a known folder GUID
  (`{1AC14E77-…}\notepad.exe`) is resolved in `AppPath` to the folder's default
  (`%windir%\system32\notepad.exe`); the real folder can differ.
- `ActivityStatus` 3 and a pending `OperationType` 3 (`Deleted`) record a deletion that was not
  completed yet.
- The `-wal` file keeps older versions of pages. Deleted `Activity` and `ActivityOperation` rows
  that survive there or in free space are recovered with `Status` `Deleted`, a confidence and where
  they were found. Earlier versions of activities that are still in the table (an in-use period
  before it grew) are not written. Recovery confidence is usually `Low`, because the GUID columns
  hold bytes, which SQLite does not expect in a column declared `GUID`.

## Parse with Juntei

```text
Usage: juntei parse-sqlite activities-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows Timeline databases
                         (ActivitiesCache.db)
  -f, --file <FILE>      File path to one ActivitiesCache.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite activities-cache -d Users -o timeline-activities.csv
juntei parse-sqlite activities-cache -f ActivitiesCache.db -t jsonl \
  | jq 'select(.ActivityTypeName == "Open") | {StartTime, App, DisplayText, Description}'
```

CSV is the default file format. With `-t csv`, `-t json` or `-t jsonl` and no `-o`, records go to
stdout. Without either option, only a summary is displayed. Add `-C` to overwrite an existing
output. The output is never written over the database or its `-wal` or `-shm` file, even with
`-C`.

Juntei reads the database without SQLite and without changing it, applying the committed frames of
its `-wal` file as SQLite would. It writes one record per `Activity` row and per `ActivityOperation`
row, with the `Activity_PackageId` rows of the same activity, then the recovered deleted rows. The
tables and their columns are found by name, so the older Windows 10 schemas, with fewer columns,
and newer ones, with more, are read; columns it does not interpret keep their values in
`OtherColumns`.

The summary counts the databases (and how many had a `-wal` file applied), the accounts, the
activities, the pending operations and the deleted rows recovered, the activities by type, the
local-only activities, the ones created in the cloud, the device identifiers, the range of start
times, the records without any time and the problems. A database whose `-wal` file is missing,
unreadable or damaged is reported and read as far as possible. A file named `ActivitiesCache.db`
that is not a Timeline database is reported and skipped; the other databases are still read.

## Output fields

| Field | Interpretation |
|---|---|
| `SourceFile` | The database read, relative to the input directory, or its name with `-f`. |
| `User`, `UserSource` | The user: the profile folder in the database's path (`ProfilePath`), or else the name in an `L.<name>` account folder (`AccountFolder`). |
| `AccountFolder` | The folder in `ConnectedDevicesPlatform` that holds the database: `L.<name>`, `AAD.<identifier>` or a Microsoft account identifier. |
| `RecordType` | `Activity` or `ActivityOperation` (a change queued for upload). |
| `Status` | `Live` identifies current rows and `Deleted` identifies recovered deleted rows. `Uncommitted` marks rows from a transaction without a commit. `InvalidWAL` marks rows from an invalid log frame. Both remain in the export and are excluded from deletion counts and `super-timeline`. |
| `StartTime`, `EndTime` | When the activity started and ended (UTC). `EndTime` is empty when not set. |
| `ActiveDurationSeconds` | The payload's `activeDurationSeconds`: the seconds the user was active in an application in use. |
| `ActivityType`, `ActivityTypeName` | The type number, and its name where known: 5 `Open`, 6 `AppInUse`, 10 `Clipboard`, 11 `Settings`, 16 `CopyPaste`. Other numbers have no name. |
| `App`, `AppPlatform` | The application from `AppId`: the first non-empty entry by platform (`packageId`, `x_exe_path`, `windows_win32`, `windows_universal`, `alternateId`, then any other), and that platform. |
| `AppPath` | `App` with a leading known folder GUID resolved to the folder's default path; a full path as is; empty for an application name such as `Microsoft.Windows.Explorer`. |
| `AppDisplayName`, `DisplayText`, `Description`, `ContentURI` | The payload's `appDisplayName`, `displayText`, `description` (often the document's path) and `contentUri` (the file or page, with the volume and object identifiers for a file). |
| `PayloadType`, `UserTimezone` | The payload's `type` (`UserEngaged` for an application in use) and `userTimezone`, the time zone setting when it was recorded. |
| `ClipboardText` | The text of `ClipboardPayload`, decoded from base64. |
| `Group`, `Tag` | `Group` (`Copy` or `Paste` for a copy or paste) and `Tag`, as stored. |
| `ActivityStatus`, `ActivityStatusName` | 1 `Active`, 2 `Updated`, 3 `Deleted`, 4 `Ignored`. |
| `OperationType`, `OperationTypeName` | For a pending operation, with the same names: what the upload does. |
| `OperationOrder` | A pending operation's place in the upload queue. SQLite reuses the numbers once the queue is empty. |
| `IsLocalOnly` | 1 for an activity kept on this device only. |
| `CreatedInCloud` | When the cloud service created the record (UTC); empty for one that never went through it. |
| `PlatformDeviceID` | The identifier of the device that recorded the activity. |
| `LastModifiedTime` | When the service last changed the record (UTC). |
| `LastModifiedOnClient`, `OriginalLastModifiedOnClient` | When the record was last changed on the device that recorded it, and the earlier such time kept with it (UTC). |
| `ExpirationTime`, `LocalExpirationTime` | When Windows deletes the record, everywhere and on this device only (UTC). |
| `CreatedTime`, `OperationExpirationTime` | When a pending operation was queued, and when it expires (UTC). |
| `ID` | The activity's identifier, a GUID read as Windows stores it (the first three groups little-endian). Tools that print the bytes in file order show those groups reversed. |
| `ParentActivityID` | The activity this one belongs to, such as the in-use period of a copy; empty when none. |
| `AppActivityID`, `GroupAppActivityID`, `MatchID`, `EnterpriseID` | Identifiers the application or the service gave the activity, as stored. |
| `PackageID-Hash` | `PackageIdHash`, a hash of the application identity. |
| `Priority`, `ETag`, `UserActionState`, `IsRead` | As stored. `ETag` grows with every change in the database: gaps show rows changed or deleted since. |
| `AppID` | The `AppId` JSON as stored. |
| `PackageIDs` | The activity's `Activity_PackageId` rows, `platform: name` joined with ` \| ` in CSV. |
| `Payload`, `ClipboardPayload`, `OriginalPayload` | The payloads as stored (JSON, or the base64 text of a settings activity). |
| `OtherColumns` | Columns of the row that are not interpreted, with their values (for example `DdsDeviceId`, `CorrelationVector`, `ThrottleReleaseTime`). |
| `Confidence`, `RecoveredFrom`, `LostColumns` | For a recovered row: how sure the match with its table is, where its record was found (page, offset, free space or an older `-wal` frame), and the columns whose values were lost. |
| `Problems` | Values that did not decode, times that are not times, and damage. Do not suppress. |

Times are written as stored: Unix seconds, in UTC. Zero means not set and gives an empty field. A
value that is not a time (negative, or too large to be seconds) is left out of its field and named
in `Problems`.

JSON and JSONL have the same fields in the same order with typed values: numbers stay numbers and
missing values are `null`. `PackageIDs` is a list of objects with `Platform`, `PackageName` and
`ExpirationTime`, `OtherColumns` an object, and `LostColumns` a list.

## Timeline behavior

`auto-parse` saves the records as `ProcessExecution/ActivitiesCache.csv` (or `.json`/`.jsonl`)
and adds them to the combined `-j` timeline. `super-timeline` makes one event per time that is set:

| Field | Event |
|---|---|
| `StartTime` | `Windows Timeline activity start (<type>)` |
| `EndTime` | `Windows Timeline activity end (<type>)` |
| `LastModifiedTime` | `Windows Timeline activity last modified` |
| `LastModifiedOnClient` | `Windows Timeline activity last modified on the client device` |
| `OriginalLastModifiedOnClient` | `Windows Timeline activity originally last modified on the client device` |
| `CreatedInCloud` | `Windows Timeline activity created in the cloud` |
| `ExpirationTime`, `LocalExpirationTime` | `Windows Timeline activity expiration (scheduled removal)`, `… local expiration (scheduled removal)` |
| `CreatedTime` | `Windows Timeline pending operation created` |
| `OperationExpirationTime` | `Windows Timeline pending operation expiration (scheduled removal)` |

`<type>` is the type name or `type <number>`. A pending operation's activity times are labeled
`Windows Timeline pending operation: activity start (<type>)` and so on. The start and end are
`recorded_activity`; the modification and cloud times `activity_metadata`; the expirations
`configuration_metadata`, scheduled times that do not describe anything that happened. The event's
path is the content URI, else the application. A record without any time stays in the parsed
output and is counted as untimed.

## Investigation strategy

1. Check `AccountFolder` and `PlatformDeviceID` first: count the device identifiers, and set aside
   activities of other devices and those with `CreatedInCloud` before reading the rest as activity
   on this computer.
2. Filter `ActivityTypeName` `Open` and read `Description` and `ContentURI` for the files opened,
   with the application in `App` or `AppPath`.
3. Use `AppInUse` periods, `ActiveDurationSeconds` and their `EndTime` to see how long a program
   was used, then match `ParentActivityID` from `CopyPaste` activities to the period they belong
   to.
4. Look at `Status` `Deleted` rows and at `ActivityStatusName` `Deleted`: activities removed from
   Timeline or by the service.
5. Corroborate with [Prefetch](prefetch.md), [UserAssist](userassist.md), [Jump Lists](jump-lists.md),
   [LNK](lnk.md) and the `$MFT`. The content URI's volume and object identifiers can be compared
   with the object identifiers that LNK files record.

## Tested versions

The tests use public databases of DFIR Artifact Museum, with results read independently by
Python's `sqlite3` module, dissect.database and Plaso:

- Windows 10 (schema version 29) with everything in the database file, and Windows 10 (schema
  version 28) with most activities in the `-wal` file.
- Windows 11 (schema version 29), whose database file is an empty page and whose tables are all in
  the `-wal` file.
- Synthetic databases: the Windows 10 1803 schema, pending operations, clipboard text, deleted
  activities and operations, unknown columns and types, and damaged, missing and foreign files.

## Further Details

- [Microsoft — Windows activity history and your privacy](https://support.microsoft.com/en-us/windows/windows-activity-history-and-your-privacy-2b279964-44ec-8c2f-e0c2-6779b07d2cbd)
- [Microsoft — KNOWNFOLDERID](https://learn.microsoft.com/en-us/windows/win32/shell/knownfolderid)
- [SQLite — Write-Ahead Logging](https://www.sqlite.org/wal.html)
- [Plaso — Windows Timeline parser](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_timeline.py)
- [Velociraptor — SQLiteHunter ActivitiesCache definition](https://github.com/Velocidex/SQLiteHunter/blob/master/definitions/Windows_ActivitiesCache.yaml)
- [artifacts-kb — ActivitiesCache database](https://artifacts-kb.readthedocs.io/en/latest/sources/windows/ActivitiesCacheDatabase.html)
- [Salt4n6 — Windows 10 Timeline forensic artefacts](https://salt4n6.com/2018/05/03/windows-10-timeline-forensic-artefacts/)
- [kacos2000 — WindowsTimeline](https://github.com/kacos2000/WindowsTimeline)
