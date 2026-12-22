# Program Compatibility Assistant Logs

## What the logs record

The Program Compatibility Assistant (PCA) service (`PcaSvc`) watches programs for compatibility
problems. Since Windows 11 22H2 it also keeps three text files. `parse-file pca` reads:

- **`PcaAppLaunchDic.txt`**: one line per program, with the full path and the last time the
  program was launched (`LastLaunch`). A program run again updates its line. Sygnia's tests found
  launches from the desktop and other programs' windows (Explorer, a browser's downloads page,
  7-Zip), also through RDP, but not launches from the command line, by a scheduled task or with
  PsExec.
- **`PcaGeneralDb0.txt` and `PcaGeneralDb1.txt`**: one line per compatibility event, with its
  time, a record type, the program's path, the file's description, vendor and version, its program
  ID, and a message. Sygnia identified four record types:
  - `0`, an installer that failed or was ended during installation (`InstallerFailed`);
  - `1`, a driver Windows blocked (`DriverBlocked`), with a reason such as `BlockReasonHvci`;
  - `2`, a program that exited with a non-zero exit code (`AbnormalExit`), with the code;
  - `3`, a call to a PCA resolver (`PcaResolve`), with its name and result.

<span class="evidence-strength">Best conclusion:</span> the program at the recorded path was
launched at the recorded time (`LastLaunch`), or ran and exited with the recorded code
(`AbnormalExit`). A launch time is only the last launch the launch dictionary recorded. Missing
entries do not show that a program never ran.

## Location and collection

```text
C:\Windows\appcompat\pca\PcaAppLaunchDic.txt
C:\Windows\appcompat\pca\PcaGeneralDb0.txt
C:\Windows\appcompat\pca\PcaGeneralDb1.txt
```

Directory input and `auto-parse` find the files by their names, in any folder. Windows writes to
one general database until it reaches about 2 MB, then clears the other and continues there, so
between 2 and 4 MB of events are kept. Collect the whole `pca` folder. Kumade collects it by
default.

The Program Compatibility Assistant's registry data (`Compatibility Assistant\Store`) is a
separate artifact: see [Application Compatibility](appcompat.md).

## Analyst cautions

- **Times are UTC.** Sygnia found the launch dictionary's times to be UTC. The general databases
  use the same clock: on the public test VM, MusicBee's last launch is at 16:07:48.304 and the PCA
  resolve record it caused at 16:07:48.536.
- **Only some launches are recorded.** A program started from the command line, a script, a
  service, a scheduled task or remotely leaves no launch line. On the public test VM, FreeFileSync
  has abnormal exits after its last recorded launch: it ran again in a way the launch dictionary
  did not record.
- **A launch line can lose its time.** Windows writes the launch dictionary in the ANSI code page
  (CP-1252) and cuts a line at the first character outside it, such as a Cyrillic or Japanese
  letter. The partial path is kept without `Time`, and `Problems` says why. Sygnia also found that
  Windows then stops adding new programs to the file.
- **The general databases change paths.** Their paths are in lower case, the drive letter is
  removed, folders are often replaced by variables such as `%programfiles%` and `%USERPROFILE%`,
  and the user name is replaced (`%USERNAME%`, or `x` characters after `\users\`). Match them with
  the launch dictionary and other artifacts by their ends.
- **`ProgramID` is the Amcache program ID.** Search Amcache's `InventoryApplication` and
  `InventoryApplicationFile` for it.

## Parse with Juntei

```text
Usage: juntei parse-file pca <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find PcaAppLaunchDic.txt and PcaGeneralDb<n>.txt
  -f, --file <FILE>      Parse one file

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file pca -d evidence/ -o pca.csv
juntei parse-file pca -d evidence/ -t jsonl | jq 'select(.EventType == "LastLaunch")'
juntei parse-file pca -f PcaGeneralDb0.txt -o pca-db0.csv
```

CSV is the default file format. With `-t csv`, `-t json` or `-t jsonl` and no `-o`, records go to
stdout. Without either option, only a summary is displayed: the files and records counted, the
latest launches and the programs with the most abnormal exits. Add `-C` to overwrite an existing
output. The output is never written over one of the input files, even with `-C`.

Juntei writes one record per line, in file order. Damage does not stop the run. An empty file, or
a file with the name but no line in its format, is reported and skipped. A line cut short or with
a date that does not exist keeps its record, and `Problems` says what was wrong.

## Output fields

| Field | Interpretation |
|---|---|
| `Time` | The time written, as UTC (RFC 3339, ending in `Z`), to the millisecond. Empty when the line has no valid time. |
| `TimeZone` | `UTC` when there is a `Time`. |
| `Log` | `PcaAppLaunchDic`, `PcaGeneralDb0` or `PcaGeneralDb1`. |
| `EventType` | `LastLaunch`, `InstallerFailed`, `DriverBlocked`, `AbnormalExit`, `PcaResolve`, or `Other` for another record type. |
| `RecordType` | The general database's record type as written (`0` to `4`). Other tools call it the run status. |
| `Path` | The program's path as written. |
| `PathUser` | The profile folder under `Users` at the volume root. Blank for masked names, network shares and unrelated nested folders. A path alone cannot identify who launched the program. |
| `Description` | The file's description, from the general database. |
| `Vendor` | The file's vendor (company), from the general database. |
| `Version` | The file's version, from the general database. |
| `ProgramID` | The Amcache program ID, from the general database. |
| `ExitCode` | An abnormal exit's exit code, from the message (`0xc0000005`). |
| `Message` | The general database's message as written. |
| `SourceFile` | The file read, relative to the input directory, or its name with `-f`. |
| `Line` | The line's number in the file. |
| `Problems` | A cut or damaged line, invalid text, or a non-Unicode path. Do not suppress. |

JSON and JSONL keep the same fields: `Line` is a number, `Problems` a list, and empty values are
`null`.

## Timeline behavior

`auto-parse` saves the records as `ProcessExecution/PCA.csv` (or `.json`/`.jsonl`) and adds them
to the combined `-j` timeline. With `-Z`, the times are shown in that offset. `super-timeline`
makes one event from each record's `Time`: `PCA last launch`, `PCA abnormal process exit`,
`PCA installer failed`, `PCA driver blocked` or `PCA resolve called`.

## Investigation strategy

1. List the `LastLaunch` records in user-writable folders (`Downloads`, `AppData`, `Temp`) and on
   removable or network drives, and their times.
2. Look for programs that no longer exist on disk: the launch line remains after the file is
   deleted.
3. Read the `AbnormalExit` records for tools that crashed or were stopped, and `DriverBlocked`
   records for vulnerable drivers an attacker tried to load.
4. Join `ProgramID` with Amcache for the file's hashes, and compare the times with Prefetch, BAM
   and event logs.

## Tested versions

The tests use public files with results that other tools read independently:

- Windows 11 Pro 22H2 files from DFIRArtifactMuseum, from the VM of Andrew Rathbun's write-up,
  checked against his PCAParser: all 231 rows, every field equal.
- plaso's test files, checked against plaso's PCA parsers.
- Files written for the tests from Sygnia's research: a CP-1252 path, a line cut at a character
  outside CP-1252, CRLF line ends, one general database record of each type, lines cut short,
  dates that do not exist and an empty file.

## Further Details

- [Application Compatibility](appcompat.md): the Program Compatibility Assistant's registry data
- [Amcache](amcache.md): the program IDs, with hashes
- [Sygnia: Diving into the new Windows 11 PCA artifact](https://www.sygnia.co/blog/new-windows-11-pca-artifact/)
- [AboutDFIR: New Windows 11 Pro (22H2) Evidence of Execution Artifact](https://aboutdfir.com/new-windows-11-pro-22h2-evidence-of-execution-artifact/)
- [PCAParser](https://github.com/AndrewRathbun/PCAParser)
- [plaso PCA parsers](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/winpca.py)
