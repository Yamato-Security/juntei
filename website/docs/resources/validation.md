# Parser Validation

Juntei's maintained parser crates are tested against public evidence and independent
implementations. These comparisons help detect regressions and interpretation differences; they
do not make any parser infallible. Preserve the source evidence, review each record's problem or
damage fields, and validate consequential findings with another artifact or implementation.

The statements below preserve the validation information that was formerly kept in Juntei's main
README. Follow the linked parser repositories for current test fixtures and implementation details.

## Amcache

Juntei uses [ys-amcache-parser](https://github.com/Yamato-Security/ys-amcache-parser), an
Apache-2.0 fork of Security Ronin's
[amcache-forensic](https://github.com/SecurityRonin/amcache-forensic). Its
[output documentation](https://github.com/Yamato-Security/ys-amcache-parser/blob/main/docs/output.md)
defines every executable, device, finding, and summary field.

## BITS jobs

`parse-ese bits` reads `qmgr.db` with
[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser)'s ESE reader and decodes the
job and file records itself; Microsoft does not document them. No public queue was available, so
the tests use a real Windows 11 queue (build 26300) with 16 jobs made on a lab computer for the
purpose, sanitized. For those jobs, 568 values compared equal with what Windows reported right
after BITS loaded the copied queue (`Get-BitsTransfer -AllUsers` and `bitsadmin /info /verbose`):
names, descriptions, types, states, priorities, owners with their integrity levels, notification
command lines and flags, the three job times, proxies, ACL flags, errors, retry settings, transfer
policies, HTTP methods, reply files, and each file's URL, local path, size and bytes transferred.
An independent Python decoding, reading the rows with Fox-IT's `dissect.esedb`, gave the same 58
records with all 2,552 values, carved records included. Mandiant's
[BitsParser](https://github.com/fireeye/BitsParser) read the same names, descriptions, states,
priorities, owners, notification commands, creation times, paths, URLs and sizes where its layout
reaches; it does not read upload jobs or upload files, nor the times of a job that holds an error,
and its `ModifiedTime` is a different time stored in the job, not the modification time Windows
reports.

A dirty queue made with Windows' own ESE (committed changes, a removal and an open transaction) is
read with its log replayed as Windows' `esentutl /r` recovers it: the same 15 jobs and 18 files. A
real dirty copy, not published because its log could not be sanitized, gave the same rows as
Windows' recovery of it. ANSSI's [bits_parser](https://github.com/ANSSI-FR/bits_parser) reads the
`qmgr0.dat` and `qmgr1.dat` queues of Windows Vista to 8.1, which Juntei does not read yet: no
public sample of them was available to validate a reader to the same standard.

## AD CS certification authority database

`parse-ese certlog` reads the CA database with
[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser)'s ESE reader and decodes the
certificates with its own reader of their DER encoding. It was compared with an independent
reading: `dissect.database`'s ESE reader for the rows, with Python's `cryptography` package and
`pyasn1` for the certificates and the Microsoft extensions, and the documented rules for the names,
codes and identity notes. On the public database of a Windows Server 2019 CA from
dissect.database's tests, all 528 fields of its 11 requests matched. A synthetic database written
with Windows 11's own ESE in the same layout was left dirty with its transaction logs: Juntei's
replay in memory gave the same 16 records as its copy recovered by `esentutl /r`, and all 768 fields
matched the independent reading of that copy (dissect.database was taught the LZ4 compression of
Windows 11's ESE with `dissect.util`'s decoder). The serial numbers, hashes and validity the CA
stores matched the certificates in both databases.

## CryptnetUrlCache

`parse-file cryptnet-url-cache` reads the files itself, following the structures Microsoft
documents in `wincrypt.h`. No public collection has these files, so the tests use synthetic caches.
AbdulRhman Alfaifi's [CryptnetURLCacheParser](https://github.com/AbdulRhmanAlfaifi/CryptnetURLCacheParser)
reads the same URL, last sync time, Last-Modified time, content size, ETag and Content MD5 from
every entry it can read. The layout was also checked against real caches that are not public.

## DPAPI

`parse-dpapi` reads the files and does the cryptography itself, with RustCrypto's crates for the
hashes and ciphers and `num-bigint` for the RSA step of domain backup keys (the `rsa` crate was
avoided because of its open timing advisory, RUSTSEC-2023-0071). Every secret was compared with
Fortra's impacket 0.13.1: its `dpapi` module for master keys, CREDHIST, credentials, vaults and
Wi-Fi keys, and `secretsdump` for `DPAPI_SYSTEM` from the `SYSTEM` and `SECURITY` hives, with the
app-bound browser steps (AES-GCM and ChaCha20-Poly1305) done separately with pycryptodome. The
comparison only ran impacket; none of its code is in Juntei.

| Test files | Key material | Secrets compared | Different |
|---|---|---:|---:|
| Synthetic collection (`synthetic/C`) | Local password, two NT hashes, `DPAPI_SYSTEM` from the hives | 29, and both `DPAPI_SYSTEM` values | 0 |
| Synthetic domain accounts (`synthetic/C/Users`) | Domain backup key (`.pvk`) | 3 | 0 |
| Windows 11 26H2 account after a password change (`lab/after`) | The new password, with the CREDHIST chain | 15 | 0 |
| The same account before the change (`lab/before`) | The old password | 1 | 0 |

The synthetic secrets are every one in the collection except a Wi-Fi key stored in clear. They
include a Windows Vista style HMAC-SHA-1 and 3DES master key, keys opened only through CREDHIST,
both NT hash forms of domain accounts and the machine and SYSTEM user keys under the current and
the old `DPAPI_SYSTEM`. On the lab computer, a run with its own `SYSTEM` and `SECURITY` hives and
machine keys also opened a scheduled task credential Windows stored for the account, a Wi-Fi key
protected with the machine key and app-bound browser keys whose two DPAPI layers Windows wrote, as
SYSTEM and as the account, around contents made for the test (flags 1, 2 and 3 and a plain key):
impacket gave the same 24 secrets. Those files hold the computer's keys and are not published.
Juntei's tests also check that no secret reaches the CSV, JSON or JSONL output, the summary, the
log or the super timeline without `--reveal`, and that damaged and cut-short files are reported
without stopping the run. Details and checksums are in `test_files/dpapi/README.md`.

## Master File Table

The mft crate of [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) is a maintained fork of Omer
Ben-Amram's [mft](https://github.com/omerbenamram/mft) crate. Across eight `$MFT` files—the crate's
sample, the NIST hacking case, and six DFIR Artifact Museum files—1,048,733 CSV rows and columns
matched a reference parser in order. Comparisons covered default output, `--all-times`,
`--short-names`, and `--cutoff`; timestamp presentation was the intentional difference.

## NTFS transaction log ($LogFile)

The logfile crate of [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) is maintained from
[Sootmark ntfslog](https://github.com/Sootmark/ntfslog). Its validation covers six complete DFIR
Artifact Museum logs, public version 1.1 and 2.0 fixtures, decoded redo/undo metadata, and journal
writes compared against independently parsed NTFS data. See the parser repository for detailed
coverage and known differences.

Juntei adds CLI tests that compare every CSV field with JSON and JSONL on the public go-ntfs test
volume (2,129 records), verify separate redo/undo data and raw payload lengths, test damaged logs,
refuse evidence overwrites, and keep current MFT paths from following reused record numbers.
Regression cases distinguish affected MFT records from the open attribute they write through,
check flat directory-entry/data-attribute metadata, and prevent cross-volume MFT pairing.
Multi-volume `auto-parse` tests cover separate CSV files and a single JSONL file with provenance.

The command was also checked on six privately collected Windows logs: all 708,465 exported CSV
records matched JSONL field for field, and per-host `auto-parse` exports retained the same record
counts. The source evidence is not distributed with the repository. These checks verify output
consistency, not that every logged transaction represents a completed user action.

## PowerShell transcripts

`parse-file powershell-transcript` reads the files itself. plaso's Windows PowerShell 5.1
transcripts in English and German give the header values, commands and output plaso's tests
expect. Transcripts PowerShell 7.6.6 wrote (interactive with invocation headers, a `-Command` run,
a minimal header with an appended session, a killed session and policy transcription) are read
session by session.

## Unix shell and REPL histories

`parse-file shell-history` reads the files itself, following the code of each program that writes
and reads them: bash 5.3, zsh, fish, ksh93, CPython 3.14, libedit and Node.js 22 and 24. plaso's
bash, zsh and fish samples give the entries and times plaso's tests expect. bash, zsh, fish, ksh93,
Python, libedit and Node.js wrote histories for the tests, and each program read its file back
with the same commands and times as Juntei: `history -r` (bash, with `HISTTIMEFORMAT`), `fc -R`
(zsh), `history` (fish), `hist -l` (ksh93), `read_history_file` (Python's new REPL),
`read_history()` (libedit) and `setupHistory()` (Node.js 24). A separate Python reading of every
test file gives the same rows, CSV and JSON alike.

## Prefetch

[ys-prefetch-parser](https://github.com/Yamato-Security/ys-prefetch-parser) is a maintained fork of
ForensicRS's [frnsc-prefetch](https://github.com/ForensicRS/frnsc-prefetch). Its decoded output was
compared with [libscca](https://github.com/libyal/libscca), libyal's independent Prefetch
implementation.

## Program Compatibility Assistant logs

`parse-file pca` reads the files itself. On DFIRArtifactMuseum's Windows 11 22H2 files, all 231
rows of Andrew Rathbun's [PCAParser](https://github.com/AndrewRathbun/PCAParser) are equal field
for field, and plaso's test files give the values plaso's PCA parsers expect.

## .NET CLR usage logs

`parse-file clr-usage-logs` reads the logs itself. An independent reading written in Python for the
comparison, which shares no code with Juntei (Python's `csv` module for the values and regular
expressions for the runtime's three line formats), finds the same value in every column of all 31
logs of the test set, in the CSV, JSON and JSONL output alike, and reports problems for exactly the
logs Juntei reports problems for. The logs are 19 that `clr.dll` 4.8.10011.0 wrote on a Windows 11
version 26H2 (ARM64) lab VM for test programs and Windows PowerShell, run as a user, SYSTEM,
LocalService and NetworkService in the x64, x86 and ARM64 runtimes, and 12 synthetic logs: empty,
NUL-filled, cut, padded, UTF-16 and UTF-8 with a byte order mark, LF line breaks, bytes that are not
UTF-8, a 60,000-character line, malformed lines, mixed architectures and a packaged app's folder.
The VM runs also established when the runtime writes a log: at a normal shutdown only, at most once
in 24 hours, replacing the file, never over 32 KiB and, on that build, only with
`AllowPotentiallyInsecureAutoNgenBehaviors` set.

## USN Journal

The usn crate of [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) is a maintained
fork of [Sootmark usn](https://github.com/Sootmark/usn). On six real journals, Juntei's
time-aware parent paths matched an independent parser wherever that parser resolved a path. Juntei
also resolved 4,321 records that the comparison left unresolved. Its carver produced no false
records while tested against 880 MB of `$MFT` data.

## Directory indexes ($I30)

The `i30` module of [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser)'s mft crate reads INDX
records and their slack. On two `$I30` streams of a volume built with ntfs-3g (Juntei's
`test_files/i30/`) and on three public Windows-written `$I30` samples, its entries in use and in
slack matched those of Maxim Suhanov's [dfir_ntfs](https://github.com/msuhanov/dfir_ntfs), with the
same names and times. Where dfir_ntfs reports a parent reference past 32 bits (bytes written over
the parent), Juntei leaves the parent empty.

## Boot sector ($Boot)

The boot crate of [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) is Yamato
Security's own. On the five public `$Boot` files of the DFIR Artifact Museum (Windows 10, 11 and
Server 2012 R2), every field matched a reference parser. On volumes made with `mkntfs` with 512-,
1,024- and 4,096-byte sectors and 4 KiB to 64 KiB clusters, the sizes, the `$MFT` and `$MFTMirr`
clusters and the serial numbers matched The Sleuth Kit's `fsstat`. The Museum's Windows 11 `$Boot`
has the volume serial number that the same host's LNK file records, and the five files have the
same boot code.

## Security descriptors ($Secure:$SDS)

The secure crate of [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) is Yamato
Security's own. Across the Museum's five `$SDS` streams (7,808 descriptors, 60,781 ACEs), the
security IDs, hashes, offsets, owners, groups, control flags and ACE counts matched a reference
parser, and every ACE's type, flags, mask, SID and object types matched `dissect.ntfs`. Every
recorded hash is its descriptor's, every mirror copy matches its entry, and every descriptor has
SDDL, including the conditions of its 3,384 callback ACEs.

## SRUM

[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) is based on Sootmark's
[ese](https://github.com/Sootmark/ese) and [srum](https://github.com/Sootmark/srum) crates. Across
11 real databases, every column in the 45,255 emitted entries matched an independent decoding of
the values exposed by `dissect.esedb`.

## User Access Logging

`parse-ese ual` reads UAL databases with the same ESE reader. Across 16 real databases (308 rows,
145 of them client rows), every value matched an independent decoding of the values exposed by
`dissect.esedb`. In every client row, the first day with a count was the UTC day of `InsertDate`,
the last one the UTC day of `LastAccess`, and the counts added up to `TotalAccesses`.

## Active Directory accounts

`parse-ese ntds` reads `ntds.dit` with the same ESE reader and the same transaction log replay as
`gpo-analysis`. Every exported column of every principal (all but `SourceFile` and `Problems`) was
compared with an independent reading: Fox-IT's dissect.database 1.1 for the objects and their
attributes, and dissect's ESE reader for the rows of `link_table`, which impacket's ESE reader
(0.13.1) read the same, row by row. The comparison script decoded the group membership metadata,
the replication metadata of deletions, the LargeInteger times and the account and group flags
itself, from Microsoft's specifications.

| Database | Principals | Values compared | Different |
|---|---:|---:|---:|
| DFIR Artifact Museum domain controller, as it is (`--no-log-replay`) | 97 | 4,365 | 0 |
| The same, logs replayed (dissect reading the copy `ese-recover` wrote) | 97 | 4,365 | 0 |
| GOAD domain controller (dissect.database's tests) | 183 | 8,235 | 0 |
| dissect.database's `fve` sample | 93 | 4,185 | 0 |
| dissect.database's `large` sample | 41,346 | 1,860,570 | 0 |

The two ESE readers agreed on every row of `link_table` (84, 137, 90 and 29,063 rows). The GOAD
database has a removed group membership: its value's metadata dates the removal to the same
second as its `link_deltime`. None of the samples holds constrained or resource-based delegation, a
group managed service account, an account with an expiry date or a deactivated membership, so unit
tests cover them with synthetic values. The tests also check that no value of a secret attribute
(password hashes, supplemental credentials, trust and LSA secret values, the PEK) reaches any
output format. An AD LDS database is reported and not read, and cut-short and damaged copies keep
what is readable. Details and checksums are in `test_files/ntds/README.md`.

## Web browsers

[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) is a maintained fork of
Sootmark's browser, sqlite and plist crates, chosen after comparing it with another Rust library
and with Plaso, Velociraptor (SQLiteHunter) and Hindsight on the same databases. `parse-sqlite
browser` was compared with the `sqlite3` library reading a copy of each database with its `-wal`
file, on 38 public databases: Plaso's test files (Chrome 8 to 68, Firefox 2 to 118), profiles made
by Chromium 150 and Firefox 140, and ys-browser-parser's form history test databases. All 293
visits, 21 downloads, 692 cookies and 41 form entries matched. Deleted entries were recovered only
where entries had been deleted: the two pages and two visits deleted from the Firefox 140 history,
with their times, URLs and titles, and the deleted form entries of the test databases.

## Windows Timeline

`parse-sqlite activities-cache` reads `ActivitiesCache.db` with the SQLite reader of
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser), applying the `-wal`
file. It was compared on the DFIR Artifact Museum's three public databases (two of Windows 10 and
one of Windows 11, whose tables are all in the `-wal` file) and on synthetic ones:

- with Python's `sqlite3` library reading a copy of each database with its `-wal` file, and the
  fields decoded separately: all 2,637 values of the 84 activities matched, and all 285 values of
  the synthetic records;
- with `dissect.database`'s own SQLite and WAL reader: all 1,255 compared values matched;
- with Plaso's `windows_timeline` parser: its 33 application-in-use events have the same start
  times, applications and durations, and its 44 other events the same start times, display names
  and descriptions (read from copies without the settings activities, whose base64 payloads stop
  Plaso's query).

Every committed state of the museum databases' `-wal` files (57 and 146 commits) was also read
with `sqlite3`: no activity was deleted in them, and Juntei recovers none. The older row versions
the logs keep are earlier states of activities still in the table. In the synthetic database, the
deleted activity and the uploaded operation are the two rows Juntei recovers.

## Capability Access Manager

`parse-sqlite capability-access` reads `CapabilityAccessManager.db` and
`CapabilityConsentStorage.db` with the SQLite reader of
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser), applying the `-wal`
files. No public database under a license that allows committing it was found, so the meaning of
the rows was checked on a Windows 11 lab VM (build 26300): the location was used by PowerShell and
by a test program, as a user and as SYSTEM, while scripts logged the times. Each use got one row
when it stopped, with start and stop times within 0.05 seconds of the logged ones; the `FileID`
strings are `0000` followed by the SHA-1 of the program files (checked with `sha1sum`); the 14 settings
match the `Value` of the registry's `ConsentStore` keys (1 `Allow`, 2 `Deny`, 3 `Prompt`).

- Python's `sqlite3` library, reading a copy of each database with its `-wal` file, and the lookups,
  times, SHA-1 and setting names decoded separately: all 434 values of the 44 live records of the
  test databases matched, and so did every value of four copies of the VM's own databases taken
  during the test (up to 89 records each).
- Every committed state of each `-wal` file was read with `sqlite3`: the deleted rows Juntei
  recovers from `-wal` frames are in an earlier state and not in the last one, and the uncommitted
  row is in none.
- dissect.target's `cam` plugin test and its test database (used locally, not committed): the same
  Edge microphone use, Sound Recorder use and identity row, and all 38 values of its three live
  rows.

## Diagnostic data

`parse-sqlite event-transcript` reads `EventTranscript.db` with the same SQLite reader. It was
compared on Plaso's public database (Windows 10, 2,526 events), a Windows 11 lab VM's database
(22 events, with its `-wal` file) and synthetic ones:

- with Plaso's test: 2,526 events, and the first event's name, hash, time, keywords, logging
  binaries, producer, provider group, payload size, iKey and version;
- with Python's `sqlite3` library reading a copy of each database with its `-wal` file, and the
  times, lookups, tags and payloads decoded separately: all 50,860 values of the 2,543 live events
  of the test databases matched, and all 440 values of the VM's 22 events;
- every committed state of the synthetic database's `-wal` file was read with `sqlite3`: the
  deleted event Juntei recovers from a `-wal` frame is in an earlier state and not in the last one,
  and the uncommitted event is in none.

In Plaso's database every event's `timestamp` is its payload's `time`. On the lab VM, the event
times were 4 days and 10 hours behind the system clock, by the same amount for every event; an
`AppInteractivitySummary` payload's `AggregationStartTime` showed the system clock.

## Windows notifications

`parse-sqlite notifications` reads `wpndatabase.db` with the SQLite reader of
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser), applying the `-wal`
file. It was compared on Plaso's public Windows 10 database and on databases made for the tests:
two that replay what Windows 11 build 26300 stored on a lab VM for made-up toasts raised from
PowerShell under three app IDs (one with every change still in the `-wal` file, one after
condensing, removals and a checkpoint), and synthetic ones with every notification type, odd values
and damaged payloads.

- A Python script that shares no code with Juntei read a copy of each database with Python's
  `sqlite3` library, converted the times itself and read the payloads with ElementTree: all 1,566
  values of the 122 live records matched but one, an entity that a synthetic payload's document
  type declaration defines, which ElementTree expands and Juntei keeps as written. On four copies
  of the lab VM's own database, with other apps' real notifications (not published), 263 to 274
  records and up to 2,724 values each matched.
- Every committed state of each `-wal` file was read with `sqlite3`: each deleted notification
  Juntei recovers without a problem is a row of an earlier state, with the same ID, type, order,
  tag, arrival time and payload (2 of 2 and 33 of 34 in the two replays, 77 of 79 in a copy from
  the VM). The others are shapes that fit a row but hold no valid time, and say so in `Problems`.
- Plaso's test values for its database (the first handler and toast with their times) are equal.
- On the lab VM, each toast's arrival time fell between the times the script logged before and
  after raising it, the expiry was the one the script set (else three days later), the boot time
  matched the one WMI reported and a handler's creation time matched the app's first toast.

## Internet Explorer and legacy Edge (WebCache)

`parse-ese webcache` reads `WebCacheV01.dat` with
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser). It was compared with
`dissect.database`'s ESE reader on Plaso's two public WebCache databases: one of Internet
Explorer 11, and a dirty one of Windows 10 with legacy Edge's history, downloads and cookies. All
4,156 rows matched, value by value: 44 containers, 182 history entries, 6 downloads, 170 cookies
and 3,754 other entries. The comparison decoded the download records on its own. Records the
databases flag as deleted were left out of both.

## Windows Search index

`parse-ese windows-search` reads `Windows.edb` with
[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser)'s ESE reader. It was compared
with libyal's `esedbexport` and Stroz Friedberg's SIDR on three public indexes, all left dirty:
Plaso's Windows 7 index (`SystemIndex_0A`) and the DFIR Artifact Museum's Windows 10 and Windows 11
indexes (`SystemIndex_PropertyStore`, ESE format revisions 110 and 200). Every path, owner, type,
computer name, size and time compared equal: 6,691 values of the Windows 11 property store against
`esedbexport`, 6,332 of the Windows 10 one against SIDR, and the Windows 7 strings in their three
encodings against `esedbexport`. Part of the Windows 10 index is only in leaf pages that its
branch pages do not reach; both tools read them, and so does Juntei. One gatherer column differs
by design: ESE marks `Priority` NULL once an item is crawled, which both tools print from the
bytes left in the record.

`parse-sqlite windows-search` reads the SQLite index of Windows 11 22H2 and later with
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser)'s SQLite reader. On the
DFIR Artifact Museum's 22H2 pair it was compared with Python's `sqlite3` module, which needs the
gatherer's linguistic collation registered to open `Windows-gather.db`, and with an independent
decoding of every value by the variant type its metadata row names. All 572 items matched, with
all 20,646 property values and the 572 gatherer rows: 13,536 CSV values and 25,954 JSON values.
Fox-IT's dissect.target `search` plugin, which reads `Windows.db` alone, agreed on 3,736 paths,
sizes, types, summaries and times (within the 2 microseconds its floating-point conversion
loses). Its own SQLite reader skips the 227 values stored in interior b-tree cells, which SQLite
and Juntei read. A synthetic pair whose newest rows are only in its write-ahead logs was read as
SQLite reads it, without a change to any file.

## Outlook

`parse-file outlook` reads PST, OST, `.msg` and `.oft` files with
[ys-outlook-parser](https://github.com/Yamato-Security/ys-outlook-parser), whose PST and OST
reader is a fork of Microsoft's [outlook-pst-rs](https://github.com/microsoft/outlook-pst-rs) and
whose `.msg` reader is written from Microsoft's open specifications.

- **PST and OST**: 66 public PST and OST files (Apache Tika, artemis, the Aspose.Email examples,
  the DFIR Artifact Museum, Enron, the GroupDocs examples, java-libpst, libyal's test data,
  outlook-pst-rs and pst-extractor) were compared with libpff, property by property: every
  property of every store, folder, message, recipient and attachment, and every attachment's data.
  324,175 facts were the same and none differed without an explanation. The others are what only
  ys-outlook-parser reads (15,846 facts of messages, recipients and attachments libpff fails on,
  and of a store it cannot open; 8,223 of hidden items), recipient cells libpff gives as empty
  or zero though their rows say they are absent (49,077), folder entry ids and types computed as
  MAPI does (2,004), and objects and embedded messages libpff gives as their raw data (480). Two
  of the files neither reader reads at all.
- **`.msg` and `.oft`**: 214 public files, with 2,404 messages, recipients and attachments and
  41,002 properties, were compared with extract-msg: 110,114 facts were the same, and each of the
  791 that differ is explained: 601 are extract-msg's errors with times, 35 come from ANSI files it
  decodes in the wrong code page, and the others are what it leaves out or adds.
- **Damaged input**: more than 260,000 mutated `.msg` files and 160,000 mutated PSTs, and crafted
  files, were read without a crash, a hang or unbounded memory.

## LNK shortcuts

[ys-lnk-parser](https://github.com/Yamato-Security/ys-lnk-parser) is a maintained fork of
Sootmark's [shell](https://github.com/Sootmark/shell) crate. It was compared across 1,118 public
shortcuts. Of the 30 CSV columns shared with the reference parser, 16 individual values differed:
13 target paths involving damaged, truncated, placeholder, MTP, or Control Panel items; two
extra-data-block lists involving unknown or truncated blocks; and one MFT reference that the
reference parser read from different bytes. Juntei reports damaged structures instead of silently
normalizing them.

## Jump Lists

[ys-jump-lists-parser](https://github.com/Yamato-Security/ys-jump-lists-parser) uses Sootmark's
compound-file and Jump List work, with embedded links decoded by `ys-lnk-parser`. Across 77 public
Jump Lists, all 13,057 shared comparison cells—including timestamps to 100 ns—matched the
reference parser. Six files the reference refused (empty custom lists, a missing footer, or a file
that was not a Jump List) were either decoded or explicitly reported by Juntei.

## Notepad tabs

`parse-file notepad-tabs` reads the files itself. An independent Python reader written for the
comparison from ogmini's and AbdulRhman Alfaifi's descriptions of the format, which shares no code
with Juntei, gives the same value in all 1,449 fields of the 63 records of the lab, ogmini and
synthetic test files, and in four more snapshots of the lab session. The only differences are on
the damaged synthetic files, where Juntei keeps what can be read and the stricter reader does not:
a cut text, the readable part of a cut edit chunk, the records of state files without a tab file
and of a cut window copy and the tab placed by the only window copy with a whole tab list (which
fails its CRC32 check). A file time past the year 9999 is empty in Juntei, with a problem.

Alfaifi's [notepad_parser](https://github.com/AbdulRhmanAlfaifi/notepad_parser) 0.2.0, built from
source, reads 125 tab files: the lab files at eight points of the session, ogmini's files, the
synthetic files and notepad_parser's own samples, with the large ones left out of Juntei's tests.
All 1,541 compared values agree with Juntei's: the tab type, path, size, file time (to the second,
as notepad_parser shows it), SHA-256, encoding, line endings, the text with the edit chunks
applied, the number of chunks and, for tabs without a state file, the selection and settings.

The lab files are from Notepad 11.2609 on Windows 11, driven with keystrokes on a VM. Each file
tab's stored time equals the file's last write time, to the 100 nanoseconds, as set before Notepad
opened it or as Notepad's own save left it, and the replayed text of every tab matches what was
typed.

## Recycle Bin

`parse-file recycle-bin` is Juntei's own parser. On the public samples of
[rifiuti2](https://github.com/abelcheung/rifiuti2), every record rifiuti2 reads had the same
deletion time (to the second, as rifiuti2 shows it), size and path: 25 records in three folders of
Windows Vista and Windows 10 `$I` files. Juntei also reads what rifiuti2 rejects: a folder mixing
both `$I` versions, a `$I` header without a path, and truncated records, each with its damage
reported. The `$I` files of Plaso's test data give the times, sizes and paths Plaso's tests expect.

## RDP Bitmap Cache

`parse-file rdp-cache` is Juntei's own parser. On kofu, one of the six hosts of the CODE BLUE 2026
CTF collection, every one of the 1,911 tiles of its three `Cache????.bin` files is, pixel for
pixel, the image [bmc-tools](https://github.com/ANSSI-FR/bmc-tools) makes. So are the 1,980 tiles
of the public `Cache0000.bin` of ApoorvCTF 2025's "Phantom Connection" challenge, 105 of them
64 × 48 pixels. bmc-tools reads every tile as 64 pixels wide, so the narrower tiles at a screen's
right edge come out skewed; Juntei reads each tile at its own width.

No public `.bmc` cache with tiles was found: the samples above, like other Windows 10 and later
clients, have only an empty `bcache24.bmc`. `.bmc` reading was therefore tested with files built to
the format: uncompressed tiles of all four color depths, small tiles followed by the end of an
earlier tile, damaged slots, and 3,000 random RLE-compressed 16-bit tiles that use every order of
MS-RDPBCGR 3.1.9, with no order running past the end of a tile's first row. Juntei and bmc-tools
decode all 3,000 to the same pixels. When an order starts on the first row and runs past it, the two
differ: Juntei follows the specification and FreeRDP's decoder, which keep the first row's rules for
the whole order, while bmc-tools changes rules in the middle of it.

## Thumbnail caches

`parse-file thumbcache` is Juntei's own parser. An independent reading written in Python for the
comparison, which shares no code with Juntei, finds the same value in every field of 830 entries
and index entries (18,234 fields) of caches of every format version: the DFIR Artifact Museum's
Windows 10 and Windows 11 caches, [dissect.thumbcache](https://github.com/fox-it/dissect.thumbcache)'s
test caches of Windows Vista, 7, 8.1, 10 and 11, the Windows 7 caches of dfirlabs'
[Greendale specimens](https://github.com/dfirlabs/greendale-specimens), caches Windows 11 version
26H2 wrote on a lab VM before and after it made thumbnails of images made for the tests, and
synthetic caches of Windows Vista to 11. Every header and data checksum of the caches Windows wrote
matches, and no entries were carved from them. Juntei's tests include the museum's Windows 11
caches, the three test images' entries from the lab VM and the synthetic caches, with damaged files.

dissect.thumbcache, run as a separate program, reads the same 820 entries, with the same cache IDs,
identifiers, extensions and image SHA-256s; it doesn't read Windows 8 caches (format version 30).
It also reads the same index entries, except in Windows 8.1 indexes, where it reads every slot 4
bytes late: its cache IDs there hold flag bytes, and none of the 51 cache IDs it reads from its own
Windows 8.1 test index is the ID of an entry in the caches beside it. Juntei reads the slots from byte 120, where the
slot count and the file size put them and where their offsets point to entries with the same cache
IDs. No caches Windows 8 wrote were available; the synthetic ones follow libwtcdb's description.

The cache IDs are the ones Windows Search keeps. On the lab VM, the thumbnail IDs Windows returned
through its thumbnail API (`IThumbnailCache`) and the files' `System.ThumbnailCacheId` were the
`CacheID` values of their entries, and 13 items of the VM's `Windows.db` link to its caches. The
museum's Windows 11 and Windows 10 indexes link 7 and 8 items (the latter in its clean and dirty
copies alike), and the Greendale Windows 7 index 5, as described in
[Link a thumbnail to its file](../artifacts/thumbcache.md#link-a-thumbnail-to-its-file).

## ShimCache

[ys-shimcache-parser](https://github.com/Yamato-Security/ys-shimcache-parser) is a maintained fork
of Security Ronin's
[shimcache-forensic](https://github.com/SecurityRonin/shimcache-forensic), with registry-hive and
transaction-log support. On 20 public `SYSTEM` hives (24 control sets and 7,290 entries) plus 17
standalone AppCompatCache values, every entry matched the path, time, execution flag, flags, and
position emitted by the reference parser.

## Microsoft Defender quarantine

[ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser) is a
maintained fork of Sootmark's
[defender](https://github.com/Sootmark/defender) crate. A quarantine folder written in Defender's
format by the parser's test tooling is decoded consistently by the independent
`dissect.target` quarantine reader.

## Microsoft Defender protection logs

`parse-file defender-logs` reads the logs with the same parser's `read_mplog`. On
DFIRArtifactMuseum's three public protection logs, the parser reads every row Intrinsec's
[mplog_parser](https://github.com/Intrinsec/mplog_parser) reads, and the entries it misses. Juntei's
tests count the entries of each kind in the logs' own text and check that every value the parser
reads is in a column or in `Details`.

## Remote access tool logs

`parse-file remote-access` reads the tools' text logs itself. AnyDesk 9.8.3 on Windows 11 and
AnyDesk 8.1.0 on Ubuntu, from DLEAPP's lab data, gave every connection row, transfer row and trace
event DLEAPP expects, at the same lines and times; only two command lines differ, by the trailing
space Juntei removes. TeamViewer 15.50.5's connection lists, from
plaso's test files, gave plaso's values, and its log gave plaso's 1,013 entries; converted with the
offset of its `Start:` lines, the log's session matches the incoming connection's start and end.
The tests also check AnyDesk's connection list against its traces for the same requests. No
real Atera or ScreenConnect files that may be published were found: their tests use files written from the lines
Synacktiv, JPCERT/CC and Trend Micro published (Atera) and from .NET's settings format
(ScreenConnect).

## Scheduled task files

`parse-file scheduled-tasks` reads the XML itself, following Microsoft's Task Scheduler schema.
An independent reading written with Python's ElementTree for the comparison finds the same
registration details, settings, triggers (with the basis of every boundary), principal and
action values in all 204 task files of the DFIR Artifact Museum's Windows 10 and Windows Server
2022 machines, 5,976 fields in all, and the CSV output holds the same values as the JSONL. The
synthetic test files cover every trigger and action type, every setting, UTF-16 in both byte
orders, UTF-8, padding, unknown elements and damaged files; ElementTree refuses the damaged ones,
so the tests check what Juntei keeps from them.

Task Scheduler 1.0 `.job` files are read following section 2.4 of Microsoft's
[MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18),
with plaso's `winjob` parser as a second reference. An independent reading written with Python's
`struct` module from the specification alone, for the comparison, reads every field of the
fixed-length section, the last run time, the strings, the user and reserved data, every trigger
value (with the days, weeks and months of each trigger type) and the job signature. It takes the
`SCHED_*` names from Microsoft's list of Task Scheduler error and success constants, which has the
same 43 names as Juntei's table. On plaso's Windows 7 test file `wintask.job` and the 17 synthetic
files with `.job` content, it finds the same values in all 3,181 fields, and the CSV output holds
the same values as the JSONL (792 cells). `wintask.job` also gives the values plaso's tests expect:
the last run at 2013-08-24 12:42:00.112, a daily trigger from 2013-07-12 15:42 without an end date,
the program, parameters and author `Brian`. The synthetic files cover the product versions of
Windows Vista, 7, 8, 8.1 and 10, every field and trigger type, the status codes, the job signature,
unknown versions and values, offsets outside the file, strings longer than the file, trigger counts
larger than the file, 300 triggers and files cut short. On 3,000 copies of these files with random
bytes changed, inserted or cut off, the two readings agree on all 280,413 fields of the 2,952
copies that still hold a task, and Juntei reads every copy without stopping. Juntei reads the field
the specification calls the size of the trigger array as a count of triggers, as Windows writes it
and plaso reads it. No other public `.job` files under a compatible license were found (the DFIR
Artifact Museum has task XML only).

## Windows Firewall logs

`parse-file firewall` reads the logs itself, by each log's `#Fields` header. An independent reading
written in Python for the comparison, which shares no code with Juntei, finds the same value in
every field of all 530 records of the 16 test logs (11,660 fields), in the CSV, JSON and JSONL
output alike, and the same number of problems on each record. The logs are three that Windows 11
version 26H2 wrote on a lab VM (the current log with one `INFO-EVENTS-LOST` line, and two
`pfirewall.log.old` files from different rotations, one with NUL padding, every address replaced), plaso's public test log in the 17-field
layout and synthetic logs with the Windows Vista to Windows 10 layout, other field orders and time
formats, repeated and missing headers and damaged lines. plaso's log gives the 15 entries plaso's
tests expect, and all ten values they check for one of them: the time, both addresses and ports,
the size, the TCP flags and the sequence, acknowledgment and window numbers. Juntei's tests also
compare every record of the Windows 11 logs with the fields of its line.

## Web server access logs

`parse-file web-access-logs` reads the logs itself, following the documented formats of Apache
httpd's mod_log_config, Nginx's log module and Tomcat's AccessLogValve. The test logs are plaso's
Apache test log, an Nginx log from the DFIR Artifact Museum, logs that Apache httpd 2.4.71, Nginx
1.30.6 and Apache Tomcat 10.1.63 wrote for the tests (ten logs covering the common and combined
formats, Apache's `vhost_common`, Debian's `vhost_combined`, Nginx's `main` and formats with extra
fields) with the same 29 requests, among them attacks and the escapes each server writes, and
synthetic files with rare variants, damaged lines, rotated and gzip copies and files that are not
access logs.

An independent reading written in Python for the comparison matches each line with regular
expressions built from the documented formats and decodes the escapes with each server's rules,
taken from its source code. On the 23 access logs, 391 lines, it finds the same 11 lines that are
not access log lines and the same 18 values in each of the other 380 lines (6,840 values), and the
CSV output holds the same values as the JSONL (9,384 cells). plaso's Apache test log gives the 14
entries and the values plaso's tests expect; Juntei also keeps line 8, which plaso skips with a
warning, and decodes the `\"` that plaso keeps.

For the Sigma scan, the requests of every file were written into an IIS W3C log with the same
fields and scanned with `parse-file iis --sigma`. The 20 bundled detection rules that apply to both
gave the same 148 alerts on the same 362 requests. On 3,000 copies of the test files with random
bytes changed, inserted or cut off, Juntei read every file without stopping.

## Registry-derived artifacts

[ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser) is compared with
[yarp](https://github.com/msuhanov/yarp) for allocated keys, values, dirty-hive transaction replay,
free-cell recovery, cell slack, data beyond hive bins, and records removed or replaced by replay.
Artifact-specific comparisons include:

- services, values, and failure actions from Windows 7 and dirty Windows 11 `SYSTEM` hives;
- RecentDocs decoded with yarp and libfwsi across nine public `NTUSER.DAT` hives;
- scheduled tasks decoded independently with yarp across seven public `SOFTWARE` hives covering
  Windows 7–11, Server 2012 R2, and Server 2022; and
- SAM account structures compared with `dissect.target` across seven public `SAM` hives.

See [Acknowledgements](../acknowledgements.md) for the complete list of reference tools, format
research, specifications, and public evidence sources.

## WMI Repository { #wmi-repository }

Tested on Windows 7, Windows 10 22H2, Windows 11 and Windows Server 2016 and 2019.

Across the three public Windows 7 repositories, all 5,936 indexed instances matched the corrected python-cim reference, including namespace, class, 24,356 property values and both header times to the microsecond. Embedded objects were compared by offset.

[Mandiant FLARE, Windows 7](https://github.com/mandiant/flare-wmi/tree/b0a5a094ff9ca7d7a1c4fc711dc00c74dec4b6b1/python-cim/tests/repos/win7) · [Sootmark WMI, python-cim](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)

```bash
cargo test --locked --test wmi_repository_cli
```
