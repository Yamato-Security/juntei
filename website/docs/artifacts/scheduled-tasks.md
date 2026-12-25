# Scheduled Task Files

## What the files record

Task Scheduler 2.0 (Windows Vista and later) keeps every registered task as an XML file under
`C:\Windows\System32\Tasks`. The file has the task's name and no extension, in folders like the
task's own: `\Microsoft\Windows\Defrag\ScheduledDefrag` is
`Tasks\Microsoft\Windows\Defrag\ScheduledDefrag`. The files are UTF-16LE with a byte order mark.
`schtasks /query /xml` and the Task Scheduler console export the same XML.

Each file follows Microsoft's Task Scheduler schema:

- **`RegistrationInfo`**: the task's URI (its name), author, description, registration date,
  source, version, documentation and security descriptor.
- **`Triggers`**: when the task starts: at a time, on a daily, weekly or monthly schedule, at
  startup, at logon, on idle, on an event log event, when it is registered, on a session change
  (connect, disconnect, lock or unlock) and, in built-in tasks of Windows 8 and later, on a WNF
  state change. Each trigger has optional start and end boundaries (when it becomes active and when
  it expires), repetition, delays and a time limit.
- **`Principals`**: the account the task runs as (a user or a group), its logon type and run
  level.
- **`Settings`**: whether the task is enabled and hidden, its time limit, idle, network, power and
  restart settings and more.
- **`Actions`**: what it runs: programs with arguments and a working directory, COM handlers (a
  class ID and data) and, on old systems, e-mails and message boxes.

<span class="evidence-strength">Best conclusion:</span> a task with this definition was
registered on the computer: these actions run as this account when these triggers fire. The file
does not show whether or when the task ran.

## Location and collection

```text
C:\Windows\System32\Tasks\<folder>\<task name>
```

Collect the whole `Tasks` tree together with the `SOFTWARE` hive (its `TaskCache` key holds the
registry side of every task and its last run times) and the
`Microsoft-Windows-TaskScheduler/Operational` event log. Directory input and `auto-parse` read
every file below each `Windows\System32\Tasks` folder. When the `-d` folder is itself named `Tasks`
(a copied `Tasks` folder), every file in it is read and the task names start from it. `-f` reads
one task file or an exported XML file from anywhere; outside a `Tasks` folder the task is named by
its URI.

Task Scheduler 1.0 `.job` files in `C:\Windows\Tasks` are not read yet.

## Analyst cautions

- **The registration date is whatever the registering program wrote.** `RegistrationInfo/Date`
  comes from the XML, not from the file system. The console and `schtasks /create` normally write
  the time of registration, but an installer or an attacker's tool can leave it out or write any
  value, and built-in tasks often carry old dates (2005 to 2010) from when Microsoft wrote them.
- **Most times have no offset.** The registration date and the trigger boundaries are written as
  XML dates. Without an offset they are the computer's local time; `Z` means UTC, and some have an
  offset such as `-08:00`. Juntei keeps every value as written and says which basis it has in
  `RegistrationTimeZone` and in each boundary's `StartBoundaryTimeZone` or `EndBoundaryTimeZone`
  (`Local`, `UTC` or the offset).
- **A trigger is a schedule, not an execution.** A start boundary is when a trigger becomes
  active, and it can be long before or after the task was registered. It does not show that the
  task ran. The last run time and result are in [TaskCache](taskcache.md); the Task Scheduler
  log records each run (events 100, 102, 200 and 201).
- **The file and the registry can disagree.** Task Scheduler keeps a copy of each task in
  `TaskCache`. After tampering, an incomplete registration or damage, a task can be in one and
  not the other, or have other actions in each. Compare both: the action rows of this command
  and of `parse-registry taskcache` share `TaskName` and the zero-based `ActionIndex`.
- **`Hidden` here is the task's setting.** `Settings/Hidden` hides a task in the console unless
  "Show Hidden Tasks" is chosen. Many built-in tasks use it. TaskCache's `Hidden` is a different
  thing: a task whose registry entries were changed to hide it.
- **Names, authors and descriptions are free text.** Built-in tasks use resource strings such as
  `$(@%SystemRoot%\system32\defragsvc.dll,-801)`. Anyone who registers a task can write any
  author, so a task can claim to be Microsoft's and sit in the `\Microsoft\` folder.
- **A URI that is not the file's path** means the file was renamed or copied in under another
  name. `PathMatchesURI` is `false` and the summary lists such tasks. Some built-in tasks have a
  URI without the leading backslash, which is not counted as a difference.
- **The account is the principal's.** The actions run as the principal their `Context` names,
  or the only principal when there is no `Context`. `User` is that principal's user, or its group
  when it has none (`UserSource` says which). Juntei names well-known SIDs such as `S-1-5-18`
  (`NT AUTHORITY\SYSTEM`) and `S-1-5-4` (`INTERACTIVE`); other SIDs stay as written. `LogonType`
  `Password` means a password was stored when the task was registered, and `RunLevel`
  `HighestAvailable` runs the task with the account's highest rights (elevated, for an
  administrator).
- **A COM handler action runs a DLL.** Look up its class ID in the `SOFTWARE` hive
  (`Classes\CLSID\{…}\InprocServer32`) to find which.
- **E-mail and message actions are old.** Windows 8 and later no longer support them; one in a
  task registered recently is unusual.
- **Damage keeps what was read.** A file cut short or with broken XML gives a record with the
  values read before the damage, and `Problems` says where it stopped. Elements and attributes
  the schema does not have are kept as written in `UnknownXML`. Files that are not task XML (an
  empty file, another kind of XML) are named in the output as not read and counted in the
  summary.

## Parse with Juntei

```text
Usage: juntei parse-file scheduled-tasks <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Windows\System32\Tasks folders (or read a copied Tasks folder)
  -f, --file <FILE>      Parse one task file or exported task XML

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file scheduled-tasks -d evidence/ -o scheduled-tasks.csv
juntei parse-file scheduled-tasks -d evidence/ -t jsonl | jq 'select(.Hidden == true)'
juntei parse-file scheduled-tasks -f exported-task.xml -t json
```

CSV is the default file format. With `-t csv`, `-t json` or `-t jsonl` and no `-o`, records go to
stdout. Without either option, only a summary is displayed: the tasks (with how many are disabled
and hidden), the actions and triggers by type, the accounts the tasks run as, tasks whose URI is
not their path and what each task outside `\Microsoft\` runs. Add `-C` to overwrite an existing
output. The output is never written over one of the input files, even with `-C`.

Juntei writes **one record per action**, task by task in path order. A task with three actions
gives three records, and a task without actions still gives one. Each record holds the whole task,
so a filter on a command, an account or a setting finds the task without a join, and the rows
line up with TaskCache's. The triggers are in `Triggers` as sentences, such as
`Every 2 weeks on Monday and Friday from 2024-03-04T22:30:00-05:00` or
`At logon of any user, delay 30 seconds`, and in full in `TriggerDetails`.

The reading is bounded: files over 8 MiB are not read, and a file is read up to 65,536 elements,
128 levels deep, 256 each of triggers, actions and principals and 256 unknown elements of up to 16,384
characters each. A document type declaration is not used and entities are never expanded.

## Output fields

| Field | Interpretation |
|---|---|
| `RegistrationDate` | `RegistrationInfo/Date` as written. Empty when the task has none. Not a file system time and not proof of when the task was created. |
| `RegistrationTimeZone` | The date's basis: `Local` (no offset; the computer's local time), `UTC` or the offset (`+09:00`). Empty when the value is not a date. |
| `TaskName` | The task's path below the `Tasks` folder (`\Microsoft\Windows\Defrag\ScheduledDefrag`). Outside a `Tasks` folder, its URI (the file name when it has none). |
| `Enabled`, `Hidden` | The task's `Settings/Enabled` and `Settings/Hidden`, with the schema's defaults (enabled, not hidden) when the file does not say. Empty when the value is not true or false. |
| `ActionIndex` | The action's place in the task, from 0. Empty for a task without actions. |
| `ActionCount` | How many actions the task has. |
| `ActionType` | `Exec`, `ComHandler`, `SendEmail` or `ShowMessage` (any other name appears only in a damaged or invented file, and `Problems` reports it). |
| `Command`, `Args`, `WorkingDirectory` | A program action's command, arguments and working directory, as written: environment variables are not expanded. |
| `COM-ClassID` | A COM handler's class ID. |
| `ActionData` | A COM handler's data (its XML as written when it holds elements), an e-mail's `From -> To: Subject` or a message's `Title: Body`. |
| `User` | The account the actions run as, with well-known SIDs named. |
| `UserSource` | `Principal UserId` or `Principal GroupId`. |
| `LogonType`, `RunLevel` | The principal's logon type (`InteractiveToken`, `Password`, `S4U`, …) and run level (`LeastPrivilege` or `HighestAvailable`). |
| `Triggers` | Every trigger in words, in file order. Boundaries without an offset are marked `(local time)`. |
| `Author`, `Description`, `URI` | The registration details as written. |
| `PathMatchesURI` | Whether the URI is the task's path (ignoring a leading backslash and case). Empty with `-f` outside a `Tasks` folder or when there is no URI. |
| `TaskSource`, `TaskVersion`, `Documentation` | `RegistrationInfo/Source`, `Version` and `Documentation`. |
| `SecurityDescriptor` | `RegistrationInfo/SecurityDescriptor`, an SDDL string as written. |
| `Context` | The principal ID the actions' `Context` names. |
| `UserID`, `GroupID` | That principal's `UserId` and `GroupId` as written. |
| `Settings` | Every setting as written (`"true"`, `"PT72H"`), nested settings (`IdleSettings`, `NetworkSettings`, `RestartOnFailure`, `MaintenanceSettings`) as objects. |
| `TriggerDetails` | One object per trigger: `Type`, `ID` and every value as written, `StartBoundaryTimeZone` and `EndBoundaryTimeZone`, schedules, repetition and an event trigger's `Subscription` and `ValueQueries`. A `UserID` comes with its `User` name. |
| `PrincipalDetails` | One object per principal, with every value and the `User` or `Group` name. |
| `ActionDetails` | Every value of the record's action (an e-mail's `HeaderFields` and `Attachments` included). |
| `TaskData` | The task's own `Data` element. |
| `UnknownXML` | Elements and attributes the schema does not have, or in another namespace, as written, with where they are (`Task/Settings: <Shiny>true</Shiny>`). |
| `Format`, `FormatVersion` | `XML` and the `version` attribute of `<Task>`: the schema version the task was saved for. |
| `SourceFile` | The task file, relative to the input directory (its name with `-f`). |
| `Problems` | XML errors and where the reading stopped, values that are not dates or Booleans, missing commands or class IDs, a `Context` that names no principal, more than one principal and text that is not valid UTF-16 or UTF-8. Do not suppress. |

In CSV, lists of text are joined with `; ` and the details are compact JSON. JSON and JSONL keep
the same fields: `Enabled`, `Hidden` and `PathMatchesURI` are Booleans, `ActionIndex` and
`ActionCount` are numbers, `Triggers`, `UnknownXML` and `Problems` are lists, the details are
objects and lists and empty values are `null`.

## Timeline behavior

`auto-parse` saves the records as `Persistence/ScheduledTasks.csv` (or `.json`/`.jsonl`) and adds
them to the combined `-j` timeline. `super-timeline` makes one event per action at its task's
`RegistrationDate`, `Scheduled task registration date (as written in the task)`, with the task
name as the path, the account as the user and the command or class ID in the details. A date
without an offset is local time and needs `--assume-offset`. A task without a registration date
stays in the parsed output only. Trigger boundaries never become events: they are schedules, not
things that happened.

## Investigation strategy

1. Read the summary's list of the commands that tasks outside `\Microsoft\` run, then look for
   tasks inside `\Microsoft\` whose command is not a Windows program.
2. Filter for hidden tasks, `LogonType` `Password` or `S4U`, `RunLevel` `HighestAvailable`, and
   commands in user-writable folders (`AppData`, `ProgramData`, `Users\Public`, `Temp`) or that
   run script hosts (`powershell -enc`, `cmd /c`, `mshta`, `rundll32`, `regsvr32`, `wscript`).
3. Check short repetition intervals and logon, startup and event triggers, which keep a program
   running.
4. Compare with `parse-registry taskcache` by `TaskName` and `ActionIndex`, and check its last run
   time and result.
5. Correlate the task name with Security events 4698 to 4702 and Task Scheduler events 106
   (registered), 140 (updated), 141 (deleted) and 200 and 201 (action started and completed), and
   with Prefetch and process creation events for the command.

## Tested versions

Windows 10 and Windows Server 2022 task files from the DFIR Artifact Museum (all 204, of which 15
are in Juntei's tests) and synthetic files covering every trigger and action type, every setting,
UTF-16 in both byte orders, UTF-8, padding, unknown elements and damaged files. An independent
reading with Python's ElementTree finds the same values in all 204 public files.

## Further Details

- [Task Scheduler Cache](taskcache.md): the registry side of each task, with last run times
- [Persistence Hunter](../commands/persistence-hunter.md): scores task actions with other
  persistence
- [Microsoft: Task Scheduler schema](https://learn.microsoft.com/en-us/windows/win32/taskschd/task-scheduler-schema)
- [Microsoft: schtasks](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/schtasks)
- [MITRE ATT&CK T1053.005 Scheduled Task](https://attack.mitre.org/techniques/T1053/005/)
- [DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum)
