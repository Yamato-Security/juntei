# PowerShell Transcripts

## What the transcripts record

PowerShell writes a transcript when a user runs `Start-Transcript`, and for every session when
transcription is turned on by policy (the Group Policy setting **Turn on PowerShell
Transcription**, or `powershell.config.json` for PowerShell 7). A transcript is a text file with:

- a header for each session: the start time, the user and run-as user, the session configuration,
  the computer and its OS version, the host application with its whole command line, the process
  ID and the PowerShell version table;
- each command as the prompt followed by the command text, and its output as the console showed
  it, errors included;
- with invocation headers (`Start-Transcript -IncludeInvocationHeader`, or **Include invocation
  headers** in the policy), the time each command started;
- a footer with the end time when the transcript is stopped.

<span class="evidence-strength">Best conclusion:</span> the user in the header ran a PowerShell
session on the computer from the start time, and the recorded commands were run in it with the
output shown. With invocation headers, each command started at its recorded time.

## Locations and collection

```text
C:\Users\<user>\Documents\PowerShell_transcript.<computer>.<id>.<time>.txt
C:\Users\<user>\Documents\<yyyyMMdd>\PowerShell_transcript.<computer>.<id>.<time>.txt
<OutputDirectory>\<yyyyMMdd>\PowerShell_transcript.<computer>.<id>.<time>.txt
```

`Start-Transcript` without `-Path` writes to the user's Documents folder (`$HOME` on Linux and
macOS). Policy transcription writes to a folder for each day (`yyyyMMdd`) under the policy's
output directory. Without one, it writes to the user's Documents folder, directly or in a folder
for each day. The output directory is often a network share:
read it from `OutputDirectory` under
`HKLM\SOFTWARE\Policies\Microsoft\Windows\PowerShell\Transcription` (`PowerShellCore` for
PowerShell 7) and collect it too. Windows PowerShell 2.0 to 4.0 named the file
`PowerShell_transcript.<time>.txt`.

Directory input and `auto-parse` find files named `PowerShell_transcript.*.txt` in any folder,
without regard to case. A transcript saved with `-Path` can have any name: parse it with `-f`,
which reads any file that has a transcript header, footer or command start time. Kumade collects
transcripts with `--command-output`.

## Analyst cautions

- **Times are local and have no offset.** PowerShell writes the computer's local time to the
  second. Find the computer's time zone (`TimeZoneInformation` in the `SYSTEM` hive) before
  comparing with UTC artifacts.
- **Without invocation headers, commands have no time.** Only the session's start and end are
  timed, and the commands are in the order they ran.
- **Not every command is written.** A script run with `-Command`, `-File` or `-EncodedCommand`
  writes its output but not its commands. The script is in `HostApplication` for `-Command`, and
  base64 UTF-16LE text for `-EncodedCommand`. Commands typed in `Enter-PSSession` are written
  with the remote prompt (`[SRV01]: PS C:\>`); what `Invoke-Command` ran on the other computer is
  not.
- **A session can end without a footer.** Closing the window or ending the process leaves no end
  time, and the output of the last command may be incomplete.
- **Transcripts can be changed or removed.** They are plain text in a folder the user can write
  to, unless the output directory is protected. Windows PowerShell 2.0 (`powershell.exe -Version
  2`, where it is installed) ignores the policy. A missing transcript doesn't show that PowerShell
  didn't run.
- **Juntei recognizes PowerShell's default prompt** (`PS <location>>`). After a command start time,
  the next line is the command whatever the prompt. Without invocation headers, a custom prompt
  leaves its commands in the output, and output that starts with a default prompt (such as an
  example in `Get-Help` output) is read as a command.

## Parse with Juntei

```text
Usage: juntei parse-file powershell-transcript <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find PowerShell_transcript.*.txt
  -f, --file <FILE>      Parse one transcript, with any name

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file powershell-transcript -d evidence/ -o transcripts.csv
juntei parse-file powershell-transcript -d evidence/ -t jsonl | jq -r 'select(.EntryType == "Command") | .Command'
juntei parse-file powershell-transcript -f transcript-copy.txt -o transcript.csv
```

CSV is the default file format. With `-t csv`, `-t json` or `-t jsonl` and no `-o`, records go to
stdout. Without either option, only a summary is displayed: the files, sessions and records
counted, the sessions without an end, and the users, computers and host applications. Add `-C` to
overwrite an existing output. The output is never written over one of the input files, even with
`-C`.

Juntei writes one record for each session start, command, session end and block of text outside a
session, in file order:

- **Headers are read by position.** Windows PowerShell 5.1 writes the title and labels in the
  system language (German writes `Startzeit` and `Befehlsstartzeit`), so the values are taken by
  their place in the header. The shorter header of Windows PowerShell 2.0 to 4.0 and
  `-UseMinimalHeader` are also read.
- **A command is kept with its continuation lines.** When the command's text is incomplete (an
  open bracket, string, here-string or comment, or a line that ends with a backtick or a pipe), the
  next lines are part of it until it is complete. Text that never completes keeps only its first
  line. Lines starting with `>> ` after a command, which PowerShell writes for further commands
  before the output, are part of it.
- **The output before the first command belongs to the session start**: the line that names the
  transcript file, or the whole output of a script.
- **A file can have several headers.** Appending with `-Append` adds sessions to the same file,
  and a process can write its header again (PowerShell 7 did in the tests with policy
  transcription): each header starts a new session number.

Damage doesn't stop the run. An empty file, or a file with no transcript header, footer or command
start time, is reported and skipped. A file larger than 256 MiB is not read.

## Encoding

PowerShell writes UTF-8 (Windows PowerShell with a byte order mark) or keeps the encoding of the
file it appends to. Juntei reads UTF-8 with or without a byte order mark, UTF-16LE and UTF-16BE
with a byte order mark, and UTF-16LE without one. Invalid bytes become U+FFFD and `Problems` says
so. CRLF and LF line ends are removed.

## Output fields

| Field | Interpretation |
|---|---|
| `Time` | The time written: the session's start time, the command's start time (with invocation headers) or the end time, as `YYYY-MM-DD HH:MM:SS` in the computer's local time. Empty for a command without a start time and for text outside a session. |
| `TimeZone` | `Local` when there is a `Time`. The transcript doesn't say the offset. |
| `EntryType` | `TranscriptStart`, `Command`, `TranscriptEnd`, or `Output` for text outside any session. An `InvocationHeader` records a start time with no command text. |
| `Session` | The session's number in the file, from 1. Empty outside a session. |
| `SessionStart` | The session's start time. |
| `Prompt` | The prompt before the command as written: `PS C:\Users\alice>`, `PS>`, `PS C:\>>` (a nested prompt) or `[SRV01]: PS C:\>`. |
| `Location` | The current folder in the prompt. |
| `RemoteComputer` | The computer of a remote session, from the prompt. |
| `Command` | The command as written, with its continuation lines and `>> ` lines. |
| `Output` | The output that follows, until the next command, header or footer, without the blank lines before and after it. On `TranscriptStart`, the output before the first command. |
| `User` | The user in the header (`Username`). |
| `RunAsUser` | The run-as user in the header. |
| `ConfigurationName` | The session configuration, such as a JEA endpoint. Usually empty. |
| `Machine` | The computer name. |
| `OperatingSystem` | The OS version after the computer name, such as `Microsoft Windows NT 10.0.19045.0`. |
| `HostApplication` | The program and its command line, on as many lines as it has. |
| `ProcessID` | The session's process ID. |
| `PowerShellVersion` | `PSVersion` in the header. |
| `PowerShellEdition` | `Desktop` (Windows PowerShell) or `Core` (PowerShell 7). |
| `Details` | On `TranscriptStart`, the title and the other version values (`BuildVersion`, `CLRVersion`, `GitCommitId`, `OS`, `Platform` and others); on `TranscriptEnd`, the title. `Label: value` pairs separated by `; ` in CSV, an object in JSON. |
| `SourceFile` | The file read, relative to the input directory, or its name with `-f`. |
| `FirstLine`, `LastLine` | The record's first and last lines in the file. |
| `Problems` | A time that is not a date, a header cut short, text before the file's first header, a command start time without its command, invalid text or a non-Unicode path. Do not suppress. |

Every record of a session repeats its header's values, from `User` to `PowerShellEdition`. JSON
and JSONL keep the same fields: `Session`, `FirstLine` and `LastLine` are numbers, `Problems` is a
list, `Details` an object, and empty values are `null`.

## Timeline behavior

`auto-parse` saves the records as `ShellHistory/PowerShellTranscripts.csv` (or `.json`/`.jsonl`)
and adds them to the combined `-j` timeline. `-Z` doesn't change these times: they have no offset
to convert. `super-timeline` with `--assume-offset` makes an event of each `Time`:
`PowerShell transcript start`, `PowerShell command (transcript)` and `PowerShell transcript end`.
Commands without a start time make no event and are counted as untimed records.

When only the invocation header survives, `PowerShell invocation header (command missing)` preserves its time. This alone cannot establish which command ran or whether it ran successfully.

## Investigation strategy

1. Collect the transcripts from every profile's Documents folder, the policy's output directory
   and the folders that `$Transcript` or `-Path` named.
2. Read `HostApplication` for scripts run with `-Command` and decode `-EncodedCommand`.
3. Search the commands for downloads, encoded commands, changes to Defender and other security
   settings, credential access and remote sessions, and read the output for what succeeded and
   what failed.
4. Corroborate with the PowerShell event logs (script block logging, event 4104), the
   [PowerShell History](powershell-history.md), process creation events and Prefetch.

## Tested versions

The tests use public files and transcripts written for them:

- plaso's Windows PowerShell 5.1 transcripts in English and German, checked against plaso's own
  expected values: the header values, and the commands and output.
- Transcripts PowerShell 7.6.6 wrote on Linux: an interactive session with invocation headers, a
  `-Command` run, a minimal header followed by an appended session, a session ended by killing the
  process, and policy transcription.
- Files written for the tests in Windows PowerShell's layout: commands on several lines, remote and
  nested prompts, an appended session with a date that doesn't exist, a UTF-16LE policy transcript
  of a script run as SYSTEM, the header of Windows PowerShell 2.0 to 4.0, a file without its start
  and one cut short in its header.

## Further Details

- [PowerShell History](powershell-history.md): the PSReadLine history of typed commands
- [Microsoft — Start-Transcript](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.host/start-transcript)
- [Microsoft — about_Group_Policy_Settings: Turn on PowerShell Transcription](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_group_policy_settings)
- [Microsoft — about_PowerShell_Config: Transcription](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_powershell_config)
- [Microsoft — about_Logging_Windows: script block logging](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_logging_windows)
- [plaso PowerShell transcript parser](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/powershell_transcript.py)
