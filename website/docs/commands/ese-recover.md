# ESE Log Replay

SRUM (`SRUDB.dat`), the WebCache of Internet Explorer and legacy Edge (`WebCacheV01.dat`), the
Windows Search index (`Windows.edb`) and User Access Logging (`Current.mdb` and the other `.mdb`
files) are Extensible Storage Engine (ESE) databases. ESE writes every change to its transaction
logs first and to the database file later. A database copied while Windows had it open is
therefore usually *dirty*: its header says Dirty Shutdown, and the newest changes of committed
transactions are still only in the logs.

Juntei tries to replay those logs in memory, following the same approach as Windows soft
recovery (`esentutl /r`). It leaves the original database and logs unchanged.

## Files of a log stream

The logs are beside the database and share a three-character base name:

| File | Content |
|---|---|
| `<base>.log` | The current log generation |
| `<base>XXXXX.log`, `<base>XXXXXXXX.log` | Finished generations, numbered in hexadecimal |
| `<base>.chk` | The checkpoint: where replay starts |
| `<base>res00001.jrs`, `<base>tmp.log` | Reserve logs, not needed for replay |

| Database | Folder | Base name |
|---|---|---|
| `SRUDB.dat` | `C:\Windows\System32\sru\` | `SRU` |
| `WebCacheV01.dat` | `%LOCALAPPDATA%\Microsoft\Windows\WebCache\` | `V01` |
| `Windows.edb` | `C:\ProgramData\Microsoft\Search\Data\Applications\Windows\` | `MSS`, `edb` (`*.jtx`, `*.jcp`) |
| `qmgr.db` | `C:\ProgramData\Microsoft\Network\Downloader\` | `edb` |
| `<CA name>.edb` | `C:\Windows\System32\CertLog\` | `edb` |
| `ntds.dit` | `C:\Windows\NTDS\`, `C:\Windows\Logs\` | `edb` |
| `Current.mdb`, `{GUID}.mdb`, `SystemIdentity.mdb` | `C:\Windows\System32\LogFiles\Sum\` | `Svc` |

Collect each database with its whole folder, so that its log files come with it. If the folder also holds the logs of another database, Juntei recognizes this database's log files by a signature inside them, whatever their names, and ignores the others.

To read a database file without its logs, use `auto-parse --no-log-replay`. The tables and the JSONL timeline then show only what the file itself holds. With `ese-recover`, `-l` sets the one folder to look in for logs. The recovered copy never replaces the original database or its logs, even with `-C`.

### Domain controller logs in another folder

A domain controller keeps its Active Directory database in `ntds.dit`, usually in `C:\Windows\NTDS` together with its log files. An administrator can move the log files and the checkpoint to another folder, often on another drive, such as `D:\NTDS\Logs`. Juntei then has to find them before it can replay them.

The domain controller's `SYSTEM` registry hive records where these files are, in three values under `Services\NTDS\Parameters`:

| Registry value | Location of |
|---|---|
| `DSA Database file` | `ntds.dit` |
| `Database log files path` | The log files (`edb.log`, `edb00001.log` and so on) |
| `DSA Working Directory` | The checkpoint (`edb.chk`) |

If the collection includes this hive and `ntds.dit` was collected from the place the hive names, Juntei looks for the logs and the checkpoint in the folders the hive names. These folders can be on another drive of the same collection. Juntei finds the drives by their folder names: a drive letter, such as `C` or `D`, or a number, such as `Volume2` or `Volume-2`. It uses a folder only if the log files in it belong to this database.

Without the hive, Juntei also looks in the `Windows\Logs` folder next to `Windows\NTDS`, where some domain controllers keep their logs.

## In the parsers

`parse-ese bits`, `parse-ese certlog`, `parse-ese ntds`, `parse-ese srum`, `parse-ese ual`,
`parse-ese webcache` and `parse-ese windows-search` attempt replay by default for dirty
databases. The console reports what was replayed or why the database was read as collected.

```text
SRUDB.dat: recovered the dirty database in memory with its transaction logs (SRU.chk and 12 log files): generations 0x7 to 0xC (2026-12-17 06:55:05.642 UTC to 2026-12-17 06:55:05.811 UTC), 3356 log records, 237 page changes redone (1415 already in the file), 61 transactions committed, 0 left open and rolled back.
```

The results summary counts the databases recovered this way
(`Recovered with transaction logs (in memory)`) and those still dirty. Under
[`auto-parse`](auto-parse.md), each task's record in `manifest.json` lists the dirty databases
in `EseLogReplay`: the files used, the generations, the record and transaction counts, or the
reason the replay was refused. With `--vhdx` or `--e01`, the log stream files beside a copied
database are copied with it.

`--no-log-replay` reads a dirty database as it is, as earlier versions of Juntei did. Use it to
see what the file alone holds, for example to compare it with the replayed result.

## When replay is refused

Juntei refuses rather than guesses. It then reads the database as it is, prints the reason,
reports it as a problem and counts the database as left dirty. It refuses when:

- a log generation is missing, is damaged or comes from another log stream (each generation must
  follow the one before it, with matching creation times and checksums);
- the database needs a log generation newer than the newest log found;
- a log record is of a type Juntei does not replay: database shrinking, page moves, scrubbing or
  the log format of Windows 7;
- a page is not as the logs expect;
- the replay would hold more than 1 GiB of changed pages, read more than 50 million log records
  or read more than 4 GiB of logs.

A dirty database without a log stream of its own beside it is read as it is and counted as left
dirty, as before.

## `ese-recover`

`juntei ese-recover` writes a recovered copy of a dirty database: its logs replayed and its header
marked Clean Shutdown, for tools that read only consistent databases. The database and the logs
are only read, and the copy is never one of them, even with `-C`.

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei ese-recover -f <FILE> -o <FILE> [OPTIONS]

Input:
  -f, --file <FILE>  The dirty ESE database (SRUDB.dat, WebCacheV01.dat, Windows.edb, Current.mdb, ntds.dit, ...)
  -l, --logs <DIR>   Override log discovery with this folder (.log/.chk or .jtx/.jcp)

Output:
  -o, --output <FILE>  The recovered copy to write (never one of the inputs, which are only read)
  -C, --clobber        Overwrite the output file

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei ese-recover -f SRUDB.dat -o SRUDB-recovered.dat
juntei ese-recover -f evidence/WebCacheV01.dat -l evidence/WebCache -o WebCacheV01-recovered.dat
```

The console lists the files replayed, the generations and their times, the counts and the SHA-256
of the database and of the copy. A database already shut down cleanly is copied
unchanged. When no logs of the database are found or the replay is refused, `ese-recover` exits
with status 1 and writes nothing.

## Comparison with `esentutl /r`

| | Juntei | `esentutl /r` |
|---|---|---|
| Evidence files | Only read: the replay is in memory, or written to a new file by `ese-recover` | Changes the database and the logs in place, so run it on a copy |
| Platform | Linux, macOS and Windows | Windows only |
| Database versions | Logs from Windows 8 and Windows Server 2012 on | Those its own ESE version supports: an older Windows can refuse a newer database |
| Missing or damaged logs | Refused with the reason; the database is read as it is | Stops with an error |
| Transactions left open | Rolled back | Rolled back |
| Windows 7 logs | Refused | Replayed by a Windows version that supports them |

## Validation

The replay is a port of the recovery code of Microsoft's Extensible Storage Engine (MIT license),
in [ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser). Every table, index and
long value it gives equals Windows' own recovery on 19 scenarios generated with the ESE of
Windows 11 (inserts, page splits, updates, deletes and merges, long values, secondary indexes,
escrow updates, transactions left open, 4, 8 and 32 KB pages and older database formats) and on
a dirty Windows 11 `SRUDB.dat` from a real system. Windows 7 logs are refused because no samples
were available to test them.
