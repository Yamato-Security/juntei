# Microsoft Defender Protection Logs

## What the logs record

Microsoft Defender writes its own text logs for troubleshooting, apart from the event logs. They
often still hold what ran and what was found after the event logs have rolled over or were
cleared. `parse-file defender-logs` reads:

- **Protection logs** (`MPLog-<date>-<time>.log`):
  - the programs Defender scanned files for, with each program's process ID and the file it spent
    the longest on (`EstimatedImpact`), and the counts of a process scan (`ProcessCounts`);
  - detections (`DetectionAdd`, `DetectionEvent`), what was done about them (`DetectionClean`,
    `ThreatAction`), and the scans that found them (`ResourceScan`);
  - command lines Defender reported (`Threat`, `Lowfi`), and scans and detections in process
    memory (`EmsScan`, `EmsDetection`);
  - files looked up in the cloud, with their SHA-1 and SHA-256 (`SdnQuery`), files the file system
    filter blocked or could not scan (`BlockedFile`, `UnsuccessfulScan`), files whose verdict
    Defender stopped caching (`FilterCachingDisabled`) and the original names of files
    (`OriginalFileName`);
  - behavior monitoring telemetry: a process with its ID, image path, SHA-256 and the behavior
    signature it matched (`BmTelemetry`);
  - path and process exclusions (`Exclusion`, `ProcessExclusion`), real-time protection settings
    and changes (`RtpPerf`, `RtpConfigChange`), and the service log headers (`LogHeader`).
- **Detection logs** (`MPDetection-<date>-<time>.log`): the service's starts and stops and the
  versions of the product, engine and signatures (`ServiceStarted`, `ServiceStopped`, `Version`).

Most lines in these logs are Defender's own troubleshooting messages. Juntei exports the entries
listed above.

<span class="evidence-strength">Best conclusion:</span> Defender recorded the entry at the
recorded time. A program in an `EstimatedImpact` or `BmTelemetry` entry was running when Defender
scanned for it. A detection is the product's verdict; it does not show that the threat ran, and a
remediation entry does not show that it was removed completely.

## Location and collection

```text
C:\ProgramData\Microsoft\Windows Defender\Support\MPLog-<date>-<time>.log
C:\ProgramData\Microsoft\Windows Defender\Support\MPDetection-<date>-<time>.log
```

Directory input and `auto-parse` find the logs by their names, in any folder. Defender's other
files in `Support`, such as `MpCmdRun.log`, are in other formats and are not read. Defender starts
new logs over time and keeps only some of them, so how far back they go varies. Collect the whole
`Support` folder. Kumade collects it by default with the rest of the Defender folder.

The detection history and the quarantine are separate artifacts: see
[Defender Detection History](defender-history.md) and [Defender Quarantine](defender-quarantine.md).

## Analyst cautions

- **Times.** `TimeZone` says how each `Time` was written:
  - `UTC`: the line writes a time ending in `Z`, or with an offset, which Juntei makes UTC. Newer
    logs also write times without the `Z`: they are read as UTC inside a service log whose header
    (`Current time: … UTC`) is within 60 seconds of its first timed line.
  - `Local`: the resource scan and threat action blocks write the computer's local time, month
    first (`03-10-2022 14:49:22`). `Time` then has no offset: `super-timeline` uses it only with
    `--assume-offset`.
  - `Unknown`: another time written without its zone, such as a detection log's or a line of a
    log whose header does not show it to be UTC.

  Juntei never takes a time from the file's own times.
- **A behavior monitoring entry is dated by its process's creation**, from the FILETIME Defender
  writes (`ProcessCreationTime`). The block also keeps the local time Defender wrote
  (`CreationTime` in `Details`).
- **A process scan's counts have no time of their own.** `ProcessCounts` takes the time of the
  timed line before it, the scan's start.
- **Exclusion lines list Defender's own exclusions too.** Each time real-time protection starts,
  Defender writes its exclusions, including the built-in ones for its own programs and for Windows
  Error Reporting. An exclusion line's time is when Defender wrote it, not when the exclusion was
  added.
- **Paths are written as Defender wrote them**: a drive letter path, a `\Device\HarddiskVolume<n>`
  path or a `\\?\` path, sometimes with an archive member (`->`).

## Parse with Juntei

```text
Usage: juntei parse-file defender-logs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find MPLog-*.log and MPDetection-*.log
  -f, --file <FILE>      Parse one log

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file defender-logs -d evidence/ -o defender-logs.csv
juntei parse-file defender-logs -d evidence/ -t jsonl \
  | jq 'select(.EntryType == "DetectionAdd" or .EntryType == "Threat")'
juntei parse-file defender-logs -f MPLog-20220310-113238.log -o mplog.csv
```

CSV is the default file format. With `-t csv`, `-t json` or `-t jsonl` and no `-o`, records go to
stdout. Without either option, only a summary is displayed: the logs and entries counted, the
threats named most often and the exclusions logged. Add `-C` to overwrite an existing output. The
output is never written over one of the input files, even with `-C`.

Juntei writes one record per entry, in file and line order. Damage does not stop the run. An empty
log, such as a detection log with only its byte order mark, is reported and skipped. A block cut
short, or text that is not valid UTF-16 or UTF-8, keeps its records, and `Problems` says what was
wrong.

## Output fields

| Field | Interpretation |
|---|---|
| `Time` | The entry's time: UTC (RFC 3339, ending in `Z`), or a time without an offset (`YYYY-MM-DD HH:MM:SS`) when the log does not write its zone. The precision is the one written. Empty when the entry has no time, such as a real-time protection log written before protection started (`RTP Start:N/A`). |
| `TimeZone` | `UTC`, `Local` or `Unknown`. See the cautions above. |
| `Log` | `MPLog` or `MPDetection`. |
| `EntryType` | `EstimatedImpact`, `ProcessCounts`, `DetectionAdd`, `DetectionEvent`, `DetectionClean`, `ThreatAction`, `ResourceScan`, `Threat`, `Lowfi`, `EmsScan`, `EmsDetection`, `SdnQuery`, `BlockedFile`, `UnsuccessfulScan`, `FilterCachingDisabled`, `OriginalFileName`, `BmTelemetry`, `Exclusion`, `ProcessExclusion`, `RtpPerf`, `RtpConfigChange`, `LogHeader`, `ServiceStarted`, `ServiceStopped` or `Version`. |
| `ThreatName` | The threat or signature name, such as `Trojan:BAT/Vigorf.A`. |
| `Process` | The process: the program Defender scanned for, the process that opened a blocked file, the process scanned in memory, or a behavior monitoring entry's image path. |
| `ProcessID` | The process ID Defender wrote. |
| `Path` | The file the entry is about: the file detected, scanned, blocked, looked up or excluded. |
| `CommandLine` | The command line of a `Threat` or `Lowfi` entry. For a detection with a `CmdLine:` target, this field also shows the command up to the optional `;internalCmdLine:` marker. The complete target remains in `Details`. |
| `SHA1` | A file's SHA-1: a cloud lookup's, or the file a threat action acted on. |
| `SHA256` | A file's SHA-256: a cloud lookup's, or a behavior monitoring entry's image. |
| `Action` | What was done, such as `MP_THREAT_ACTION_QUARANTINE` or `quarantine`. |
| `Details` | Every other value, under the label Defender wrote, in the order written (`Label: value; …` in CSV). In JSON, an object of those values; a label written more than once, such as a block's resources, has all its values in a list. |
| `SourceFile` | The file read, relative to the input directory, or its name with `-f`. |
| `Line` | The line the entry starts on. |
| `Problems` | A block cut short, invalid text, or a non-Unicode path. Do not suppress. |

A value that has a column of its own is not repeated in `Details`. When an entry writes a label
more than once, the first value is in the column and the others stay in `Details`. JSON and JSONL
keep the same fields: `Line` is a number, `Problems` a list, and empty values are `null`.

## Timeline behavior

`auto-parse` saves the records as `SecurityProducts/DefenderLogs.csv` (or `.json`/`.jsonl`) and
adds them to the combined `-j` timeline. With `-Z`, UTC times are shown in that offset; local and
unknown times are left as they are. `super-timeline` makes one event from each record's `Time`,
labeled with what Defender recorded, such as `Defender detection added`,
`Defender scanned files for a process` or `Process created (Defender behavior monitoring)`. A time
without an offset becomes an event only with `--assume-offset`.

## Investigation strategy

1. List the detections (`DetectionAdd`, `DetectionEvent`), their threats and paths, and what was
   done about them (`DetectionClean`, `ThreatAction`). Compare them with the
   [detection history](defender-history.md): the logs can keep detections whose history files are
   gone.
2. Read the `Threat` and `Lowfi` command lines: Defender reports suspicious command lines, such as
   dumping credentials or scheduling a task. A low-fidelity report (`Lowfi`) does not block
   anything.
3. List the programs in `EstimatedImpact` and `BmTelemetry` entries: each was running at that time,
   with its process ID. Look for tools that have no other trace.
4. Take the SHA-1 and SHA-256 values of `SdnQuery` and `BmTelemetry` entries as indicators, and
   search other computers' logs for them.
5. Check `Exclusion` and `ProcessExclusion` entries for paths that are not Defender's own: an
   exclusion an attacker added keeps their tools from being scanned.
6. Corroborate with Defender's event logs, Prefetch, Amcache and the USN Journal.

## Tested versions

The tests use public files and count the entries in the logs' own text:

- Protection logs of Windows 10 and Windows Server 2022 after APT Simulator runs, and the logs of
  Belkasoft's CTF, from DFIRArtifactMuseum. The parser reads every row Intrinsec's `mplog_parser`
  reads from the three protection logs, and the entries it misses (numbered `DETECTION_ADD#1`
  lines, detection events of other sources, more unsuccessful scans and EMS scans).
- A detection log from the same CTF, and an empty one.
- A protection log written for the parser's tests in the line shapes CrowdStrike, Intrinsec and
  artefacts.help document, with the entries the public logs lack.
- Blocks cut short, an odd last byte in UTF-16, and other files in the `Support` folder.

## Further Details

- [Defender Detection History](defender-history.md): one file for each detection
- [Defender Quarantine](defender-quarantine.md): the quarantined files
- [CrowdStrike: How to Use Microsoft Protection Logging for Forensic Investigations](https://www.crowdstrike.com/en-us/blog/how-to-use-microsoft-protection-logging-for-forensic-investigations/)
- [Intrinsec mplog_parser](https://github.com/Intrinsec/mplog_parser)
- [ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser)
