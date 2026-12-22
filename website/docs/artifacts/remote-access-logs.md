# Remote Access Tool Logs

## What the logs record

Remote access tools write their own logs on the computer they run on. Attackers install these tools
for interactive access and file transfers because the tools are signed and often allowed. Their
logs record the other side's ID, name and address, how a connection was approved, when it started
and ended, which files were sent and which commands were run. `parse-file remote-access` reads:

- **AnyDesk:**
  - `connection_trace.txt`: one line per connection request, with its direction, how it ended
    (`User` for a request the local user accepted, `Passwd` for a password, `Token` for a saved
    login and `REJECTED`) and the other side's AnyDesk ID;
  - `file_transfer_trace.txt`: the start and finish of each file transfer, with the file name;
  - the trace logs (`ad.trace`, `ad_svc.trace` and the logs of custom builds): session requests,
    the other side's ID, address, operating system and version, authentication results, the end of
    each session, the folders files were sent from and the command lines AnyDesk was started with.
- **TeamViewer:**
  - `Connections_incoming.txt`: each incoming connection that ended, with the other side's ID and
    name, the start and end, the local user and the connection type;
  - `Connections.txt`: each outgoing connection, with the same fields except the name;
  - `TeamViewer<version>_Logfile.log`: incoming and outgoing session requests, the participants
    of each session, the other side's address, file transfers and the end of each session.
- **Splashtop Streamer:**
  - `SPLog.txt`: connecting clients with their names and addresses, sessions, file transfers and
    disconnections;
  - `FTCLog.txt`: one line per file transfer, with the file, its size, the direction, the result
    and the other side's name and address.
- **RustDesk:** the logs in its `log` folder: the address each connection came from, how it was
  authenticated and why it closed.
- **Atera:** the `log.txt` of each agent package. The console's terminal
  (`AgentPackageRunCommandInteractive`) writes each command the technician ran, the folder it ran
  in and its output.
- **ScreenConnect:** the client's `user.config`: the relay hosts the client connected to, with
  the address each resolved to (`HostToAddressMap`), and the folder files were last sent from
  (`SendFilesDirectory`). It holds no times.

<span class="evidence-strength">Best conclusion:</span> the tool recorded a connection with the
listed ID or address at the recorded time, and the transfers it logged. A connection record does
not show who sat at the other side or what they did during the session. Corroborate with logons,
process creation and file system evidence.

## Location and collection

```text
C:\ProgramData\AnyDesk\connection_trace.txt
C:\ProgramData\AnyDesk\file_transfer_trace.txt
C:\ProgramData\AnyDesk\ad_svc.trace
C:\Users\<user>\AppData\Roaming\AnyDesk\ad.trace
C:\Users\<user>\AppData\Roaming\AnyDesk\connection_trace.txt
C:\Program Files\TeamViewer\Connections_incoming.txt
C:\Program Files\TeamViewer\TeamViewer15_Logfile.log
C:\Users\<user>\AppData\Roaming\TeamViewer\Connections.txt
C:\Program Files (x86)\Splashtop\Splashtop Remote\Server\log\SPLog.txt
C:\Program Files (x86)\Splashtop\Splashtop Remote\Server\log\FTCLog.txt
C:\Windows\ServiceProfiles\LocalService\AppData\Roaming\RustDesk\log\server\
C:\Users\<user>\AppData\Roaming\RustDesk\log\
C:\Program Files\ATERA Networks\AteraAgent\Packages\AgentPackageRunCommandInteractive\log.txt
C:\ProgramData\ScreenConnect Client (<id>)\user.config
C:\Windows\SysWOW64\config\systemprofile\AppData\Local\ScreenConnect Client (<id>)\user.config
```

An installed AnyDesk writes its service files in `ProgramData`; a portable copy writes in the
user's `AppData`. Custom AnyDesk builds use `ad_<name>` subfolders. TeamViewer writes
`TeamViewer<version>_Logfile.log` beside the program, and also in the user's `AppData` when it
runs without installing. Directory input and `auto-parse` find these logs by their names:
`Connections.txt` only in a `TeamViewer` folder and RustDesk's logs only in a `RustDesk` folder,
as other programs use the same names. Atera's `log.txt` is read only in an `AgentPackage<name>`
folder and `user.config` only in a `ScreenConnect Client` folder. Use `-f` for a single file; its
name and folders still decide how it is read.

The tools rotate their logs (`ad.trace.old`, `TeamViewer15_Logfile_OLD.log`) and keep only the
recent ones. Collect the whole folders, with the rotated copies. Kumade collects AnyDesk,
TeamViewer, Splashtop and RustDesk logs by default. Its optional `--remote-logs` group adds
Atera's package logs, and `--remote-profiles` adds ScreenConnect's `user.config`, also from user
and system profiles.

ScreenConnect's client writes its connections, commands and file transfers to the Application
event log, not to files; read them with Hayabusa. A self-hosted ScreenConnect server keeps its
sessions in `App_Data\Session.db`, which this command does not read yet.

## Analyst cautions

- **Clocks differ between tools and logs.** `TimeZone` says how each `Time` was made:
  - `UTC`: the tool writes UTC. AnyDesk's trace logs do so, and on Windows AnyDesk's two lists do
    too. TeamViewer's two connection lists also write UTC.
  - An offset such as `+09:00`: the log writes it. RustDesk writes it on every line. TeamViewer
    writes the computer's offset in the `Start:` lines of its log: each line takes the offset of
    the `Start:` line before it, or of the first one for lines above them all. A clock change
    during a run (daylight saving time) moves the times by an hour until the next `Start:` line.
  - `Local`: the computer's local time, with no offset written (Splashtop's `FTCLog.txt`,
    Atera's logs, AnyDesk's lists on Linux and macOS, a TeamViewer log without a `Start:` line).
    `Time` then has no offset either: `super-timeline` uses it only with `--assume-offset`.
  - `Local (no year)`: Splashtop's `SPLog.txt` writes the month and day without the year, so
    `Time` is empty. `TimeWritten` keeps the time as written.

  Juntei never takes a time from the file's own times.
- **Atera writes dates in the computer's regional format**, such as `2022/12/27` on a Japanese
  computer and `01/09/2022` on a French one. Juntei reads the order of day and month from the
  whole file: a day after the 12th shows it. When no date shows it, `Time` is empty and
  `Problems` says why; read `TimeWritten` with the computer's regional settings.
- **AnyDesk's lists are to the minute and leave out failed attempts.** On Windows, password
  attempts that were not accepted have no line of their own. Read the trace logs for the attempts
  (`AuthenticationFailed`) and the second each session started and ended.
- **Whose address is it?** AnyDesk's `Logged in from` line (`RemoteAddress` with `relay` in
  `Detail`) gives the address the other side connected from through AnyDesk's relay. When both
  computers share a public address, it is the same on both sides. `External address`
  (`LocalAddress`) is this computer's own public address. `[address] Incoming connection` is the
  other side's address on a direct connection, often a private one.
- **Direction is from the side that wrote the log.** In `file_transfer_trace.txt`, a file sent to
  this computer is `download`, and a file sent from it is `upload`. TeamViewer's `Send file`
  sends from this computer; `Write file` writes a received file here.
- **The other side's ID is not a person.** It identifies an installation. An attacker can install
  the tool on any computer, and some versions let a user set an alias.
- **TeamViewer participants include this computer.** A `Participant` whose ID is the one TeamViewer
  logged in with has it in `LocalID`, not in `RemoteID`.
- **Splashtop's connections from `127.0.0.1`** are its own processes and are left out of the
  events. Every line is still there with `--all-lines`.
- **Not every message is an event.** Juntei reports the messages listed under `EventType`. The
  tools change their messages between versions: add `--all-lines` to keep every line, and search
  `Message`.

## Parse with Juntei

```text
Usage: juntei parse-file remote-access <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find AnyDesk, TeamViewer, Splashtop and RustDesk logs
  -f, --file <FILE>      Parse one log
  -a, --all-lines        Keep every log line, not only the events

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file remote-access -d evidence/ -o remote-access-logs.csv
juntei parse-file remote-access -d evidence/ -t jsonl \
  | jq 'select(.EventType == "Connection" or .EventType == "FileTransfer")'
juntei parse-file remote-access -f TeamViewer15_Logfile.log --all-lines -o teamviewer.csv
```

CSV is the default file format. With `-t csv`, `-t json` or `-t jsonl` and no `-o`, records go to
stdout. Without either option, only a summary is displayed: the logs and events counted, and the
remote IDs, remote addresses and files seen most often. Add `-C` to overwrite an existing output.
The output is never written over one of the input files, even with `-C`.

Juntei writes one record per event, in file and line order. With `--all-lines`, every other line
is a record too, with `Line` as its `EventType`. A line without a time of its own, such as the
block TeamViewer writes after each `Start:` line or the rest of a message that spans lines, is
added to the `Message` of the line before it.

Damage does not stop the run. A file with no line in its log's format, such as an empty log, is
reported and skipped. A line whose date does not exist keeps its record without `Time`, and
`Problems` says why. A file that is not valid UTF-8 or UTF-16 is read with its invalid bytes
replaced, and `Problems` says so.

## Output fields

| Field | Interpretation |
|---|---|
| `Time` | The event's time: UTC (RFC 3339, ending in `Z`) when the tool writes UTC or an offset, a local time without an offset when it writes neither, or empty when there is no full date (Splashtop's `SPLog.txt`), no time at all (ScreenConnect's `user.config`) or no way to tell the day from the month (Atera). The precision is the one written. |
| `EndTime` | The connection's end, for TeamViewer's connection lists (UTC). |
| `TimeWritten` | The date and time exactly as the log writes it. |
| `TimeZone` | How `Time` was made: `UTC`, a written offset such as `+09:00`, `Local` or `Local (no year)`. An invalid offset leaves `Time` empty. See `Problems`. |
| `Tool` | `AnyDesk`, `TeamViewer`, `Splashtop`, `RustDesk`, `Atera` or `ScreenConnect`. |
| `EventType` | `Connection`, `ConnectionRequest`, `ConnectionAccepted`, `SessionRequest`, `SessionStart`, `SessionEnd`, `Participant`, `ParticipantRemoved`, `RemoteID`, `RemoteAddress`, `RemoteInfo`, `LocalID`, `LocalAddress`, `Authentication`, `AuthenticationFailed`, `FileTransfer`, `CommandLine`, `Command`, `CommandOutput`, `WorkingDirectory`, `Setting`, or `Line` with `--all-lines`. |
| `Direction` | `Incoming` or `Outgoing`, from the side that wrote the log, when the log says. |
| `RemoteID` | The remote AnyDesk or TeamViewer ID. For an AnyDesk `RemoteAddress`, Juntei uses the preceding ID only once, within the same process, thread and fiber (when logged). |
| `RemoteName` | The other side's name, as it gave it: a computer name, a TeamViewer account name or a Splashtop display name. For ScreenConnect, the relay host. |
| `RemoteAddress` | The other side's address and port, as written. |
| `LocalID` | This computer's AnyDesk or TeamViewer ID, from the lines before in the same log. |
| `LocalAddress` | This computer's public address, as AnyDesk saw it (`External address`). |
| `LocalUser` | The Windows user TeamViewer recorded for a connection. |
| `ProfileUser` | The profile the log is in: the folder above `AppData`, such as `LocalService` for RustDesk's service. Empty for logs outside a profile. |
| `Authentication` | How a connection was approved, as written: AnyDesk's `User`, `Passwd`, `Token` or `REJECTED`, `Authenticated by local user`, `Passphrase not accepted`, Splashtop's `ok`. |
| `ConnectionType` | TeamViewer's connection type, such as `RemoteControl` or `FileTransfer`. |
| `ConnectionID` | TeamViewer's connection GUID, Splashtop's session ID, or RustDesk's connection number (`#7`). |
| `File` | The file or folder of a transfer, Atera's working folder, or ScreenConnect's `SendFilesDirectory`, as written. |
| `FileAction` | What happened to it, such as `download start`, `upload finish`, `prepare`, `send`, `write` or `upload completed`. |
| `Detail` | The rest of the event: the relay, a fingerprint, the operating system or version, why a session closed, the transfer method and size, the command line, an Atera command or its output, a ScreenConnect setting. |
| `Message` | The original entry with continuation lines. For multiple ScreenConnect relays, `Setting` keeps the full XML entry and each `RemoteAddress` keeps its own mapping. |
| `Log` | Which of the tool's logs: `connection_trace`, `file_transfer_trace`, `trace`, `Connections_incoming`, `Connections`, `Logfile`, `SPLog`, `FTCLog`, `log`, `package log` or `user.config`. |
| `SourceFile` | The file read, relative to the input directory, or its name with `-f`. |
| `Line` | The line's number in the file; for `user.config`, the line the setting starts on. |
| `Problems` | A date that does not exist, invalid text, or a non-Unicode path. Do not suppress. |

JSON and JSONL keep the same fields: `Line` is a number, `Problems` a list, and empty values are
`null`.

## Timeline behavior

`auto-parse` saves the records as `LateralMovement/RemoteAccessLogs.csv` (or `.json`/`.jsonl`)
and adds them to the combined `-j` timeline. With `-Z`, UTC times are shown in that offset;
`TimeWritten` and local times are left as they are. `super-timeline` makes one event from each
record's `Time`, labeled with the tool and the event, such as `AnyDesk session request`, and a
second one from a connection's `EndTime`. A local time without an offset becomes an event only
with `--assume-offset`, and a record without a full date is counted as untimed.

## Investigation strategy

1. List the `Connection` records: the other side's IDs, how each request was approved
   (`Authentication`) and when. A `Passwd` or `Token` connection needed no one at the keyboard.
2. Look up those IDs in the trace logs and TeamViewer's log for the addresses they connected from
   (`RemoteAddress`) and the session's exact start and end.
3. List `FileTransfer` records for the tools brought in or the data taken out, and pivot the file
   names into `$MFT`, the USN Journal and Defender.
4. Check `CommandLine` records for `--install`, `--set-password` or `--start-with-win`: an
   unattended installation. Read Atera's `Command` and `CommandOutput` records for what was run
   and what it returned.
5. Take ScreenConnect's relay hosts and addresses as indicators: the same instance on other
   computers points to the same operator.
6. Corroborate with service creation and logon events, Prefetch and Amcache for the tool's first
   run, and with firewall or proxy logs for the addresses.

## Tested versions

The tests use public files with results that other tools read independently:

- AnyDesk 9.8.3 on Windows 11 and AnyDesk 8.1.0 on Ubuntu, from DLEAPP's lab data, checked
  against DLEAPP's expected results.
- TeamViewer 15.50.5 on Windows 10, from plaso's test files, checked against plaso's TeamViewer
  parsers. The log's session, at UTC, is the incoming connection's start and end.
- Excerpts of AnyDesk 7.0 and Splashtop 3.52 logs from DFIRArtifactMuseum, from Synacktiv's lab.
- A RustDesk log written for the tests in RustDesk's format.
- Atera command logs written for the tests from the lines Synacktiv (a French computer) and
  JPCERT/CC and Trend Micro (a Japanese computer) published, read day first and year first.
- A ScreenConnect `user.config` written for the tests; no public one was found to compare with.
- Empty files, files with other content, text that is not valid UTF-8 or UTF-16, and dates that
  do not exist.

The newer Splashtop log layout and TeamViewer 10 were checked with lines from public write-ups.
ScreenConnect's server database (`Session.db`) is not read yet: no public sample shows how it
stores its times.

## Further Details

- [Remote Access (User Side)](remote-access.md): the connections a user made from this computer
- [Synacktiv: Legitimate RATs: a comprehensive forensic analysis of the usual suspects](https://www.synacktiv.com/en/publications/legitimate-rats-a-comprehensive-forensic-analysis-of-the-usual-suspects)
- [AnyDesk: What are trace files?](https://support.anydesk.com/docs/what-are-trace-files)
- [TeamViewer: Find your log files](https://www.teamviewer.com/en/global/support/knowledge-base/teamviewer-classic/contact-support/find-your-log-files/)
- [DLEAPP AnyDesk artifacts](https://github.com/abrignoni/DLEAPP/blob/main/scripts/artifacts/anyDesk.py)
- [plaso TeamViewer parsers](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/teamviewer.py)
- [RustDesk](https://github.com/rustdesk/rustdesk)
- [JPCERT/CC and Trend Micro: Analysis on legit tools abused in human operated ransomware (JSAC 2023)](https://jsac.jpcert.or.jp/archive/2023/pdf/JSAC2023_1_1_yamashige-nakatani-tanaka_en.pdf)
