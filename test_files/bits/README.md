# BITS queue databases

The job queue of the Background Intelligent Transfer Service, `qmgr.db`, as Windows 10 and later
keep it in `ProgramData\Microsoft\Network\Downloader\`. `tests/bits_cli.rs` checks
`parse-ese bits` against what Windows reported for the same jobs.

| File | What it holds |
| --- | --- |
| `win11/qmgr.db` | A real queue, cleanly shut down: 16 jobs we made on a lab computer, with earlier versions of the jobs and old Microsoft Edge downloads in the database's free space. |
| `dirty/qmgr.db`, `dirty/edb.log`, `dirty/edb.chk` | A synthetic dirty queue made with Windows' own ESE: the database in Dirty Shutdown state with its transaction log and checkpoint. |
| `dirty/recovered/qmgr.db` | The same database after Windows' own soft recovery (`esentutl /r edb`). |
| `dirty/generator/` | `BitsDirtyGen.cs`, the program that made the dirty queue, and `ops.txt`, the changes it made. |

## Provenance and licence

We made these files ourselves on 26 December 2026, on a Windows 11 lab computer (build
26300.10251, version 26H2, ARM64; `qmgr.dll` 7.8.26100.10248, `bitsadmin.exe` 7.8.26100.9818,
`esent.dll` 10.0.26100.10068). The jobs are ours: the servers are documentation addresses
(`192.0.2.10`, `198.51.100.20`, `203.0.113.30`, `203.0.113.40`, a proxy at `203.0.113.5:8080`) or
the computer's own share (`\\localhost\C$`), and every path is under `C:\Temp\bits-claude\`. The
files are licensed under RPL-1.5, like the rest of the repository.

### The jobs in `win11/qmgr.db`

| Job | What it covers |
| --- | --- |
| `bits-claude-suspended` | A suspended download with a notification program and no parameters. |
| `bits-claude-transient` | A download from an unreachable server, high priority, custom retry delay and timeout, then suspended. |
| `bits-claude-notify-system` | A SYSTEM job with a notification command line (`cmd.exe /c echo bits-claude`), foreground priority, queued after three transient errors (`0x80072EE2`). |
| `bits-claude-system` | A suspended SYSTEM job. |
| `bits-claude-netsvc` | A NETWORK SERVICE job (not elevated). |
| `bits-claude-multi` | Three files through a proxy with a bypass list, a custom header (stored encrypted), low priority, byte ranges on one file. |
| `bits-claude-done` | Two files copied from the local share: transferred, with a completion time. |
| `bits-claude-error` | A download that failed for good (`0x80072EE2`). |
| `bits-claude-missing` | A missing source file (`0x80070002`, remote file) after three retries. |
| `bits-claude-localerr` | A destination folder that was removed (`0x80070003`, local file), then suspended. |
| `bits-claude-upload` | An upload job. |
| `bits-claude-reply` | An upload-reply job with its reply file. |
| `bits-claude-late` | A job made after the first copy (see the dirty queue). |
| `bits-claude-ユニコード` | A non-ASCII name, description, URL and local path. |
| `bits-claude-access` | Made with `bitsadmin`, then changed with PowerShell (non-ASCII description). |
| `bits-claude-powershell` | Made with `Start-BitsTransfer`. |

`bitsadmin` made most of the jobs as the computer's administrator account; a one-shot scheduled
task ran `bitsadmin` as SYSTEM and as NETWORK SERVICE for the other three. To copy the queue, the
BITS service was stopped for about a second while `qmgr.db`, `edb.chk` and `edb.log` were copied,
and started again. `Get-BitsTransfer -AllUsers` and `bitsadmin /info /verbose` were run right
after BITS started on the copied queue: their values are the reference the tests check. BITS
resumed `bits-claude-notify-system` as it started, so for that job the live state, modification
time and error differ from the stored ones; `bitsadmin` showed the stored error a moment later.

The free space of the database also holds the file records of eight Microsoft Edge updates the
computer downloaded before our jobs: URLs of the form
`http://msedge.b.tlu.dl.delivery.mp.microsoft.com/filestreamingservice/files/<GUID>?P1=<expiry>&P2=404&P3=2&P4=<signature>`
and paths under `C:\Users\reguser\AppData\Local\Temp\msedgeedge_BITS_9932_<number>\`. They are
kept: they are what carving finds in a real queue.

### Sanitizing

The machine part of the account SIDs is replaced by `1111111111-2222222222-33333333` (so the
account is `S-1-5-21-1111111111-2222222222-33333333-1000`), the volume GUID by
`11111111-2222-4333-8444-555555555555` and the volume serial number by `0x12345678`, wherever
they were stored (as text in UTF-16 and ASCII, and as binary SIDs), also in free space. The
checksums of the pages that changed were computed again: Windows' `esentutl /k` finds no bad
checksum and `esentutl /mh` reports a clean shutdown. The files hold neither the computer's name
nor its addresses. The only account name left is `reguser`, a generic name, in the Edge paths.

### The dirty queue

A real dirty copy was taken too, but its transaction log could not be sanitized: ESE compresses
log records, so pieces of the SID and the volume GUID remain that cannot be replaced. That copy was
checked on our machine only (the logs replayed by `parse-ese bits` gave the same 14 rows as
Windows' recovery of it) and is not included.

The dirty queue here was made instead by `generator/BitsDirtyGen.cs`, which attaches a cleanly
shut down `qmgr.db` to Windows' ESE (base name `edb`, 16 KiB pages, 128 KiB logs, circular
logging off), applies the changes listed in `ops.txt` in two sessions and kills its own process.
The starting database was an earlier copy of the same queue (10 jobs), sanitized the same way;
the rows it wrote are the `Jobs` and `Files` rows of `win11/qmgr.db`, by their `Id`. The changes:
six jobs updated to their later versions, six new jobs with their files, a committed removal of
`bits-claude-error` and its file, and a removal of `bits-claude-multi` and its three files left
open in the second session when the process was killed. The database header says Dirty Shutdown
with log generation 1 required. A correct recovery gives 15 jobs and 18 files: Windows' recovery
(`recovered/qmgr.db`) does, and so does `parse-ese bits` replaying the log in memory. With
`--no-log-replay`, the pages as they are hold 10 jobs and 13 files, and a long-value page that no
branch page reaches.

| `parse-ese bits` | Jobs (current, carved) | Files (current, carved) | Records |
| --- | --- | --- | ---: |
| `win11/qmgr.db` | 16, 15 | 19, 21 | 58 |
| `dirty/qmgr.db`, logs replayed (the default), and `recovered/qmgr.db` | 15, 14 | 18, 22 | 58 |
| `dirty/qmgr.db` with `--no-log-replay` | 10, 19 | 13, 21 | 57 |

The carved records of the dirty queue come from the bytes of the file given, so they differ
between the dirty file and the recovered one; the current rows are the same.

## Independent readings

- **Windows.** For the 16 jobs of `win11/qmgr.db`, 568 values compared equal with what
  `Get-BitsTransfer` and `bitsadmin` reported: name, description, type, state, priority, owner,
  owner integrity level and elevation, notification program, parameters and flags, the three job
  times (to the millisecond Windows shows), proxy usage, list and bypass list, custom headers
  present, ACL flags, error code and context, transient error count, retry delay, no-progress
  timeout, maximum download time, transfer policy, HTTP method, reply file, and each file's URL,
  local path, size and bytes transferred. No difference. The program that created each job, the
  temporary file names, the volume and the byte ranges are not shown by Windows' tools; they match
  how each job was made (the source files' times match their last write times).
- **An independent reading.** A Python script reading the rows with Fox-IT's `dissect.esedb`
  (skipping flag-deleted nodes, as ESE does) and decoding the records by searching for their
  markers, written without Juntei's code, gave the same 58 records with all 2,552 values for
  `win11/qmgr.db` and for `dirty/recovered/qmgr.db`, carved records included.
- **Mandiant's [BitsParser](https://github.com/fireeye/BitsParser)** (Apache-2.0, commit
  `0a2b51e`, run with `dissect.esedb` in place of the copy of impacket's ESE reader it carries,
  which cannot read 16 KiB pages) agreed on every job name, description, type, priority, state,
  owner SID, notification program and parameters and creation time it read, and on every file's
  path, URL, temporary name, sizes and volume. It differs where its layout is shorter than
  Windows 11's: it does not read the two upload jobs (their records start with a second class
  GUID) or their files (which start with a time), it calls carved upload jobs downloads, it reads
  no times for the three jobs that hold an error (it expects 25-byte error records; they are 21
  bytes), and its `ModifiedTime` is the second of the job's times, which for `bits-claude-done` is
  73 seconds after the modification time Windows reports. Its carving also found two records that
  are not jobs.
- **ANSSI's [bits_parser](https://github.com/ANSSI-FR/bits_parser)** (MIT) reads the `qmgr0.dat`
  and `qmgr1.dat` queues of Windows Vista to 8.1, which `parse-ese bits` does not read. On
  `win11/qmgr.db` it falls back to carving and writes one garbled record. Its description of the
  job and file records, which `qmgr.db` keeps in its `Blob` columns, was compared with the records
  here.

## SHA-256 of the uncompressed files

Each database, log and checkpoint is stored compressed with `gzip -9 -n`.

| File | Size | SHA-256 |
| --- | ---: | --- |
| `win11/qmgr.db` | 1310720 | `6ed5b965fc44a47f269e15904b4ce03767380a40baefba6b274ee4f4ffa7de15` |
| `dirty/qmgr.db` | 1048576 | `a4aa9f7df3396df5ceb11779d3b1162cdd126d8da4e7f9930c7e0f80f99e0343` |
| `dirty/edb.log` | 131072 | `7f58f85aefd63b842777b6b52503a0eac9c510afe046f50dd672e3b805ea08aa` |
| `dirty/edb.chk` | 8192 | `24d9f4c43a4ae0bd412dcb5f70131788c56e0d80f77933cbd46f65de3dc3125a` |
| `dirty/recovered/qmgr.db` | 1048576 | `3c9845c37b7bce311d4bdcebdedf9c0062ea18bd2952aa4be5d422d849216cf0` |
