# BITS Jobs

## What the queue records

The Background Intelligent Transfer Service (BITS) downloads and uploads files for programs in the
background: Windows Update, Microsoft Edge, Defender and many other programs use it, and so do
`bitsadmin` and PowerShell's `Start-BitsTransfer`. Each transfer is a **job** with one or more
**files**. BITS keeps its queue in an ESE database, `qmgr.db`: one row per job in the `Jobs`
table and one per file in the `Files` table, each a GUID and a binary record.

A job holds its name, description, type (download, upload or upload-reply), state, priority, the
SID of its owner, the program that created it, an optional notification command line that BITS
runs as the owner when the job finishes or fails, proxy settings, errors, retry settings and
three times: when the job was created, last modified and finished transferring. A file holds its
URL, local path, temporary file name, sizes, byte ranges and the time of the file at its source.

Attackers use BITS to download tools and to run a program again later: the notification command
line runs whenever the job completes or fails, and a job can wait for days (MITRE ATT&CK
[T1197](https://attack.mitre.org/techniques/T1197/)).

<span class="evidence-strength">Best conclusion:</span> a program running as the owner queued the
transfer of the file at the creation time, and at the last save BITS had the state, sizes and
error shown. A notification command line in a current job will run when the job ends. The queue
does not record whether the notification program has run.

## Location and collection

```text
C:\ProgramData\Microsoft\Network\Downloader\qmgr.db
C:\ProgramData\Microsoft\Network\Downloader\edb.log, edb00001.log, ..., edb.chk, edbres*.jrs
```

Collect the whole `Downloader` folder. BITS keeps the database open, so a copy from a running
computer is usually dirty: its newest changes are only in the transaction logs (`edb*.log`) and
the checkpoint (`edb.chk`) beside it. `parse-ese bits` replays them in memory, as every
`parse-ese` command does; see [ESE Log Replay](../commands/ese-recover.md). Directory input and
`auto-parse` find every `qmgr.db`, and disk-image staging copies the logs with it.

Windows Vista to 8.1 (and Server 2008 to 2012 R2) kept the queue in `qmgr0.dat` and `qmgr1.dat`,
another format. `parse-ese bits` does not read them yet: a directory search lists them as not
read and goes on.

## Analyst cautions

- **Finished jobs leave the queue.** A job is removed when the program that made it completes or
  cancels it, so the current jobs are the ones still waiting, failing, suspended or transferred
  but not yet acknowledged. Older versions of jobs and the records of removed jobs can stay in the
  database file: Juntei carves them and writes them as `Carved` records.
- **The state is as of the last save.** BITS writes a job when its state changes, not on every
  change of a property: a new description can be missing until a later save. A job in transient
  error was saved as `Queued` in the tests, so the transient error state may never appear.
- **Most jobs are legitimate.** Windows Update, Edge and other updaters use BITS every day. Look
  for notification command lines, jobs created by `bitsadmin.exe` or `powershell.exe`, URLs to
  IP addresses or unfamiliar hosts, and local paths in user, `Temp` or `ProgramData` folders.
- **The owner is a SID.** Juntei names well-known accounts (SYSTEM, LOCAL SERVICE, NETWORK SERVICE)
  in `User`. Look other SIDs up in the SAM, the `ProfileList` key or Active Directory. The
  notification command line runs as the owner.
- **The creator is the first program.** `CreatorProgram` is the program that created the job; a
  program that changed it later is not recorded.
- **A carved record is a version, not the job.** A carved job shows the fields and times of that
  version, and lists the GUIDs of its files at the time. Juntei never joins it to files by GUID:
  match `FileID` values by hand, and compare with the current job of the same `JobID`.
- **Free space holds other programs' records.** Carved file records without a job, such as old
  Edge updates, are common. They say a file was transferred, not when.
- **Custom headers are encrypted.** BITS protects a job's custom HTTP headers with DPAPI;
  `CustomHeaders` only says whether the job has them.
- **The source time is the server's.** `SourceFileTime` is the time the server gave for a
  downloaded file, or the local file's last write time for an upload. It is not activity on this
  computer.
- **Times are UTC.** All times are FILETIMEs in UTC.
- **Tested on Windows 11.** The record layout is not documented. It was worked out and checked on
  Windows 11 (build 26300). A field laid out differently on another version stops the reading of
  that record, which keeps what was read and says where it stopped in `Problems`.

## Parse with Juntei

```text
Usage: juntei parse-ese bits <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find qmgr.db files
  -f, --file <FILE>      Parse one qmgr.db
      --no-log-replay    Read a dirty qmgr.db as it is

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-ese bits -d evidence/ -o bits.csv
juntei parse-ese bits -f qmgr.db -t jsonl | jq 'select(.NotifyCommandLine != null)'
juntei parse-ese bits -f qmgr.db -t jsonl | jq 'select(.Record == "Current") | {JobName, State, RemoteName, LocalName}'
```

`-o` saves the records, as CSV unless another format is chosen. Without an output file, `-t json`
or `-t jsonl` sends the records to stdout. Otherwise only a summary is shown: the current and carved
jobs and files, the current jobs by state and owner, and the first 20 distinct notification command
lines. Add `-C` to overwrite an existing output. The output is never written over the databases,
their transaction logs or a legacy queue that a directory search found, and an existing output is
kept when no record can be read.

Juntei writes one record per file of each job, with the job's fields repeated, and one record for
a job without files. The current jobs come first, in table order, with their files in the order
the job lists them; then the carved jobs in the order they appear in the database file, the current
files no job lists, and the carved files in the order they appear in the database file.
Each distinct carved record is written once, and copies of a current record are left out. Damage
does not stop the run: a record that cannot be read to its end keeps what was read, and `Problems`
says where reading stopped.

## Output fields

| Field | Interpretation |
|---|---|
| `CreationTime` | When the job was created (UTC, RFC 3339). |
| `ModificationTime` | When the job was last changed (UTC). |
| `TransferCompletionTime` | When all the job's files had transferred (UTC). Empty until then. |
| `JobName` | The job's display name, as the program set it. |
| `Description` | The job's description. |
| `JobID` | The job's GUID, as `bitsadmin` shows it. |
| `JobType` | `Download`, `Upload` or `UploadReply`. |
| `State` | `Queued`, `Connecting`, `Transferring`, `Suspended`, `Error`, `TransientError`, `Transferred`, `Acknowledged` or `Cancelled`. |
| `Priority` | `Foreground`, `High`, `Normal` or `Low`. |
| `OwnerSID` | The SID of the job's owner. |
| `User` | The owner's name, for a well-known SID. |
| `OwnerIntegrity` | The integrity level BITS recorded for the owner's token: `Low`, `Medium`, `High`, `System` and others, or the RID in hex. |
| `OwnerElevated` | Whether the owner's token was elevated. |
| `CreatorProgram` | The program that created the job. |
| `NotifyCommandLine` | The command BITS runs when the job completes or fails. BITS often stores the program again at the start of the parameters: then this is the parameters alone, otherwise the program followed by the parameters. |
| `NotifyProgram`, `NotifyParameters` | The notification program and its parameters, as stored. |
| `NotifyFlags` | When the job notifies: `JobTransferred`, `JobError`, `Disable`, `JobModification`, `FileTransferred`, `FileRangesTransferred`, or `None`. |
| `FileCount` | How many files the job lists. |
| `FileIndex` | The file's position in the job's list, from 1. |
| `FileID` | The file's GUID. For a carved file, only when the database row around it is still there. |
| `RemoteName` | The URL or UNC path of the remote file (the destination of an upload). |
| `LocalName` | The local file. |
| `TempName` | The temporary file BITS downloads into (`BIT*.tmp`) before renaming it. |
| `BytesTotal` | The file's size. Empty while BITS does not know it. |
| `BytesTransferred` | How many bytes have transferred. |
| `Ranges` | The byte ranges to download, as `offset:length` (`eof` to the end). Empty for the whole file. |
| `SourceFileTime` | The remote file's last write time for a download, the local file's for an upload (UTC). |
| `VolumePath` | The volume of the local file, as a volume GUID path. |
| `ReplyFile` | The reply file of an upload-reply job. |
| `HttpMethod` | `GET`, or `BITS_POST` for uploads. |
| `ProxyUsage` | `Preconfig` (the system's settings), `NoProxy`, `Override` or `AutoDetect`. |
| `ProxyList`, `ProxyBypassList` | The proxies and the hosts that bypass them, for `Override`. |
| `CustomHeaders` | Whether the job has custom HTTP headers (stored encrypted, not shown). |
| `ACL-Flags` | Which parts of the files' security descriptors BITS copies: `Owner`, `Group`, `Dacl`, `Sacl`, or `None`. |
| `ErrorCode` | The job's last error, an HRESULT such as `0x80072EE2` (timed out). |
| `ErrorContext` | Where the error happened: `LocalFile`, `RemoteFile`, `GeneralTransport`, `RemoteApplication` and others. |
| `TransientErrorCount` | How many transient errors the job has had. |
| `RetryDelay` | Seconds BITS waits before retrying after a transient error. |
| `NoProgressTimeout` | Seconds without progress before a transient error becomes an error. |
| `MaxDownloadTime` | Seconds the job may spend transferring. |
| `TransferPolicy` | The network costs the job may transfer on, as `BITS_COST_STATE` flags in hex (`0x800000FF`: always). |
| `Record` | `Current` for a row of the `Jobs` or `Files` table, `Carved` for a record found in the file's bytes. |
| `Page` | The database page of the row or carved record. |
| `Offset` | Where a carved record starts in the file. |
| `SourceFile` | The database, relative to the input directory. |
| `Problems` | A record that could not be read to its end, a row whose GUID differs from its record's, a file no job lists or a job file without a row. Do not suppress. |

JSON and JSONL keep the same fields: sizes, counts, seconds, `Page` and `Offset` are numbers,
`OwnerElevated` and `CustomHeaders` are Booleans, `Ranges` is a list and empty values are `null`.

## Timeline behavior

`auto-parse` saves the records as `NetworkActivity/BitsJobs.csv` (or `.json`/`.jsonl`) and adds
them to the combined `-j` timeline. `super-timeline` makes up to three events per record, at the
job's `CreationTime` (`BITS job created`), `ModificationTime` (`BITS job last modified`) and
`TransferCompletionTime` (`BITS job transfer completed`), with the URL as the path and the owner
as the user. `SourceFileTime` stays in the details. A carved record keeps its offset in the event
ID, so its events never merge with the current job's.

## Investigation strategy

1. Read the summary's notification command lines, current and carved, and find the programs they
   run.
2. Filter jobs created by `bitsadmin.exe`, `powershell.exe` or other programs that are not
   updaters, and URLs to IP addresses or unusual hosts.
3. Check where the files went (`LocalName`, `TempName`) in the `$MFT`, the USN Journal and
   Defender's history, and hash what is still there.
4. Compare the carved records with the current jobs: a removed job or an earlier URL or command
   line can be there.
5. Correlate the times with the `Microsoft-Windows-Bits-Client/Operational` event log (events 3,
   59 and 60: job created, transfer started and stopped) and with process creation events for
   `bitsadmin.exe`.

## Tested versions

The tests use a real queue of Windows 11 (build 26300) with 16 jobs made for the purpose: SYSTEM
and NETWORK SERVICE jobs, uploads and upload-replies, a notification command line, several files
through a proxy, transferred, failed and suspended jobs and non-ASCII names, with earlier versions
of the jobs and old Edge downloads in free space. 568 values compared equal with what
`Get-BitsTransfer` and `bitsadmin` reported for the same jobs, and an independent reading gave the
same records. A synthetic dirty queue made with Windows' own ESE is read as Windows' recovery
reads it. Mandiant's BitsParser reads the same values where its layout reaches. Windows 10 queues
were not tested. See [Parser Validation](../resources/validation.md#bits-jobs).

## Further Details

- [CryptnetUrlCache](cryptnet-url-cache.md): what CryptoAPI and `certutil` downloaded
- [Persistence Hunter](../commands/persistence-hunter.md): carves BITS notification command lines
- [Microsoft: Background Intelligent Transfer Service](https://learn.microsoft.com/en-us/windows/win32/bits/background-intelligent-transfer-service-portal)
- [Microsoft: BG_JOB_STATE](https://learn.microsoft.com/en-us/windows/win32/api/bits/ne-bits-bg_job_state)
- [Microsoft: IBackgroundCopyJob2::SetNotifyCmdLine](https://learn.microsoft.com/en-us/windows/win32/api/bits1_5/nf-bits1_5-ibackgroundcopyjob2-setnotifycmdline)
- [Microsoft: bitsadmin](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/bitsadmin)
- [MITRE ATT&CK: BITS Jobs (T1197)](https://attack.mitre.org/techniques/T1197/)
- [BitsParser](https://github.com/fireeye/BitsParser)
