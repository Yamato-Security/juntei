# Capability Access Manager (CapabilityAccessManager.db)

## What the databases record

Windows' privacy settings decide which apps may use the camera, the microphone, the location and
other sensitive capabilities. The Capability Access Manager service (`camsvc`) enforces them and,
in recent Windows 11 versions, records every use in an SQLite database:

- **`CapabilityAccessManager.db`** keeps one row per use of a capability: by a packaged app
  (`PackagedUsageHistory`, with its package family name) or by a desktop program
  (`NonPackagedUsageHistory`, with its path, its file description and the SHA-1 of the file), with
  the user's SID and the start and stop times. It also keeps the programs that asked for a
  capability while it was off for everyone (`NonPackagedGlobalPromptHistory`,
  `PackagedGlobalPromptHistory`) and the file and program IDs seen for each program path
  (`NonPackagedIdentityRelationship`). Every other value is in a lookup table (`Capabilities`,
  `BinaryFullPaths`, `Users`, `AppNames` and others), and the rows hold the IDs.
- **`CapabilityConsentStorage.db`** keeps the privacy settings: the switch for the whole computer
  (`SystemGlobal`), each user's switch (`UserGlobal`), each user's switch for desktop apps
  (`ClassicGlobal`) and each user's setting for each packaged app (`App`).

On a lab VM (Windows 11 build 26300), Windows wrote a usage row only when the use stopped, one row
per use: a program that used the location twice got two rows. A use still going on when the
database was copied is not in it.

<span class="evidence-strength">Best conclusion:</span> the program at this path, or the packaged
app, used the capability between the start and stop times, under the user's SID. The row does not
say what the program did with the camera, microphone or location, or who was at the keyboard.

### The registry's ConsentStore keys

The same settings are in the registry, under
`Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\<capability>`: in
`HKLM` for the whole computer, and in each user's `NTUSER.DAT` for the user's switch, with a
`NonPackaged` subkey for desktop apps and a subkey per package family. Their `Value` is `Allow`,
`Deny` or `Prompt`, the 1, 2 and 3 of the database. Before the database, Windows kept only the
last use of each app there, as FILETIMEs in `LastUsedTimeStart` and `LastUsedTimeStop` values of a
subkey per package family or per desktop program path (`#` in place of `\`).

`parse-sqlite capability-access` does not read the `ConsentStore` keys. Read them with
[`parse-registry read`](registry.md):

```bash
juntei parse-registry read -f NTUSER.DAT --key-regex 'CapabilityAccessManager\\ConsentStore' \
  --qword-as-filetime -o consentstore.csv
```

## Location and collection

```text
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db-wal
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db-shm
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db-wal
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db-shm
```

One pair of databases holds every user of the computer. They are in SQLite's write-ahead log (WAL)
mode and the service keeps them open. On the lab VM, every row of the test was only in
`CapabilityAccessManager.db-wal`: without it the database file had empty tables. Always collect
the `-wal` files; the `-shm` files are only an index of the log and are not needed. The service
holds the files open, so copy them from a volume shadow copy or with a collector that reads locked
files. Directory input and `auto-parse` read both databases at any depth with the files beside
them; use `-f` for one database.

## Analyst cautions

- The times are FILETIMEs in UTC. `StartTime` is when the use started and `StopTime` when it
  stopped; `DurationSeconds` is the difference. A stop before the start is kept and named in
  `Problems`.
- A row is written when the use stops. A program still recording when the computer was collected
  has no row for that use, and a program that ended abruptly may have none either.
- `AccessBlocked` 1 marks a use the settings blocked: such a row has only a stop time in the
  tests, and no duration.
- A use as SYSTEM, such as a service's, has `UserSid` 0 in the lab VM's database, so its record
  has no user SID; a service's name is in `ServiceName` when Windows wrote one. Well-known SIDs
  are named in `User`; a local or domain account's SID is not resolved to a name, because the
  database does not hold one.
- `AppName` is the program's file description, as Windows read it from the file; it can be
  changed in a renamed or forged file. `SHA1` (from `FileID`) identifies the file that ran.
- A global prompt row means the program asked while the capability was off for everyone. On the
  lab VM, a request while the location was off for the whole computer wrote a row with no
  `ShownTime`: no prompt was shown.
- Denying desktop apps did not stop a program from asking: on the lab VM the request wrote only
  the program's strings to the lookup tables, with no usage or prompt row.
- `Label`, `Context`, `AccessGUID` and `ProgramID` are kept as stored. Their meaning is not
  documented; they were 0 for the lab VM's uses. `ProgramID` has the form of Amcache's program
  IDs.
- The tables whose names end in `WithConsentID`, and the `ShowGlobalPrompts` table, were empty on
  the lab VM: their values are kept as numbers, without a scope or a setting name.
- The `-wal` file keeps older versions of pages. Deleted rows that survive there or in free space
  are recovered with `Status` `Deleted`, a confidence and where they were found. Earlier versions
  of rows still in the tables, such as a setting before it changed, are not written. Carved
  records whose values the table cannot hold (rebuilt from the table's shape) are left out and
  counted in the database's problems.

## Parse with Juntei

```text
Usage: juntei parse-sqlite capability-access <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for CapabilityAccessManager.db and
                         CapabilityConsentStorage.db
  -f, --file <FILE>      File path to one of the databases (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite capability-access -d CapabilityAccessManager -o capability-access.csv
juntei parse-sqlite capability-access -f CapabilityAccessManager.db -t jsonl \
  | jq 'select(.RecordType == "Usage") | {StartTime, StopTime, Capability, BinaryPath, PackageFamilyName, UserSID}'
```

CSV is the default file format. With `-t csv`, `-t json` or `-t jsonl` and no `-o`, records go to
stdout. Without either option, only a summary is displayed. Add `-C` to overwrite an existing
output. The output is never written over the databases or their `-wal` or `-shm` files, even with
`-C`.

Juntei reads the databases without SQLite and without changing them, applying the committed frames
of each `-wal` file as SQLite would. It writes one record per usage, prompt and identity row and
per setting, with every ID replaced by its lookup table's value, then the recovered deleted rows.
Tables and columns are found by name, so the older schema (without the `Context` and
`BinaryName` columns and the `PackagedGlobalPromptHistory` and `BinaryNames` tables) is read too;
columns it does not interpret keep their values in `OtherColumns`.

The summary counts the databases (and how many had a `-wal` file applied), the uses, the uses per
capability, the apps and programs, the user SIDs, the blocked uses, the range of usage times, the
prompt and identity rows, the settings, the deleted rows recovered, the rows of uncommitted or
invalid log frames and the problems. A database whose `-wal` file is missing, unreadable or
damaged is reported and read as far as possible. A file with one of these names that is not such a
database is reported and skipped; the others are still read.

## Output fields

| Field | Interpretation |
|---|---|
| `SourceFile` | The database read, relative to the input directory, or its name with `-f`. |
| `RecordType` | `Usage` (a use of a capability), `GlobalPrompt` (a request while the capability was off for everyone), `Identity` (a program path's file and program IDs) or `Consent` (a privacy setting). |
| `Table` | The table the row is in. |
| `Status` | `Live` identifies current rows and `Deleted` identifies recovered deleted rows. `Uncommitted` marks rows from a transaction without a commit. `InvalidWAL` marks rows from an invalid log frame. Both remain in the export and are excluded from deletion counts and `super-timeline`. |
| `StartTime`, `StopTime` | When the use started and stopped (UTC), from `LastUsedTimeStart` and `LastUsedTimeStop`. Empty when 0. |
| `DurationSeconds` | `StopTime` minus `StartTime`, in seconds, when both are set and the stop is not before the start. |
| `ShownTime` | A prompt row's `ShownTime` (UTC): when the prompt was shown. Empty when 0 (no prompt was shown). |
| `LastObservedTime` | An identity row's `LastObservedTime` (UTC). |
| `Capability` | The capability, as Windows names it: `webcam`, `microphone`, `location`, `humanPresence`, `systemAIModels` and others. |
| `AppType` | `Packaged` (a packaged app) or `NonPackaged` (a desktop program). |
| `PackageFamilyName` | A packaged app's package family name. |
| `BinaryPath`, `BinaryName` | A desktop program's full path; the program's file name in a prompt row. |
| `AppName` | The app's name: a desktop program's file description, a packaged app's display name. |
| `ServiceName` | The service that used the capability, when Windows wrote one. |
| `UserSID`, `User`, `UserSource` | The user's SID as stored. `User` names well-known SIDs only (`UserSource` `WellKnownSID`); empty for any other SID. |
| `AccessBlocked` | 1 when the settings blocked the use, 0 when not. |
| `Scope`, `Setting`, `SettingValue` | A setting's scope (`System`, `User`, `DesktopApps` for all desktop apps of the user, `App` for one packaged app), its name (`Allow`, `Deny`, `Prompt`) and its number. Other numbers have no name. |
| `ConsentID` | The consent ID of a row of the `WithConsentID` tables. |
| `FileID`, `SHA1` | The program file's ID (`0000` followed by the file's SHA-1) and that SHA-1. |
| `ProgramID`, `AccessGUID`, `Label`, `Context` | As stored; empty when 0 for the ID columns. |
| `RowID` | The row's ID in its table. The settings tables have no row ID. |
| `OtherColumns` | Columns of the row that are not interpreted, with their values. |
| `Confidence`, `RecoveredFrom`, `LostColumns` | For a recovered row: how sure the match with its table is, where its record was found (page, offset, free space or an older `-wal` frame), and the columns whose values were lost. |
| `Problems` | IDs not in their lookup table, times that are not times, a stop before the start and damage. Do not suppress. |

A time that is not a FILETIME after 1980 is left out of its field and named in `Problems`. JSON and
JSONL have the same fields in the same order with typed values: numbers stay numbers and missing
values are `null`. `OtherColumns` is an object and `LostColumns` a list.

## Timeline behavior

`auto-parse` saves the records as `ProcessExecution/CapabilityAccess.csv` (or `.json`/`.jsonl`)
and adds them to the combined `-j` timeline. `super-timeline` makes one event per time of a use:

| Field | Event |
|---|---|
| `StartTime` | `Capability use started (<capability>)` |
| `StopTime` | `Capability use stopped (<capability>)` |

Both are `recorded_activity`. The event's path is the program path, else the package family name,
and its user the well-known name, else the SID. Prompt, identity and setting records stay in the
parsed output only.

## Investigation strategy

1. Filter `RecordType` `Usage` and sort by `StartTime`: which programs used the camera, microphone
   or location during the incident, for how long and under which SID.
2. Look for desktop programs in unusual folders (`Users\<name>\AppData`, `ProgramData`, `Temp`) and
   remote access tools using the microphone or camera. Check `SHA1` against Amcache and known
   files.
3. Read the `Consent` records for the settings at collection time, and the `GlobalPrompt` records
   for programs that asked while access was off.
4. Look at `Status` `Deleted` rows: older uses Windows removed from the tables.
5. Corroborate with [Prefetch](prefetch.md), [BAM](bam.md), [Amcache](amcache.md),
   [SRUM](srum.md) and process creation events.

## Tested versions

- A lab VM's databases from Windows 11 build 26300 (schema versions 1538 and 257): location uses by
  PowerShell and a test program as a user and as SYSTEM, a request while the location was off,
  and 14 settings checked against the registry's `ConsentStore` keys. The rows are rebuilt in the
  VM's table definitions, all in the `-wal` files as on the VM.
- Synthetic databases: every table, packaged apps, references that point nowhere, a blocked use,
  a service's use, deleted and uncommitted rows, the older schema (1537), and damaged, missing and
  foreign files.
- dissect.target's test database (Edge and Sound Recorder uses), used locally: the values match its
  test.

The results were compared with an independent reading by Python's `sqlite3` module. See
[Validation](../resources/validation.md#capability-access-manager).

## Further Details

- [Microsoft — Policy CSP: Privacy (the app access settings by capability)](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy)
- [SQLite — Write-Ahead Logging](https://www.sqlite.org/wal.html)
- [dissect.target — Capability Access Manager plugin](https://github.com/fox-it/dissect.target/blob/main/dissect/target/plugins/os/windows/cam.py)
