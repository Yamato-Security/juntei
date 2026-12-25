<p align="center">
  <img src="./art/Juntei_Goddess%20of%20Digital%20Forensics_small.png" alt="Juntei, Goddess of Digital Forensics" width="65%">
</p>

<h1 align="center">Juntei</h1>

<p align="center">
  <strong>English</strong> | <a href="README-Japanese.md">日本語</a>
</p>

Juntei is a Windows forensics artifact parser by [Yamato Security](https://github.com/Yamato-Security),
a sibling of [Hayabusa](https://github.com/Yamato-Security/hayabusa) for the artifacts that are
not event logs.

Juntei is short for Juntei Kannon (准胝観音), or "Pure Avalokitesvara" in English, a bodhisattva
associated with great compassion. She brings that compassion to your investigations, using her
many arms to parse all the Windows DFIR artifacts you need.

## [The Juntei documentation →](https://yamato-security.github.io/juntei/)

**The Juntei documentation explains how to install and use Juntei, collect evidence, parse every
supported artifact, interpret each output field, and avoid common forensic-analysis mistakes.**

## Supported artifacts

Juntei currently supports 52 of the most popular Windows forensic artifacts and we continue to add more.

Use `juntei auto-parse -d <EVIDENCE> -o <OUTPUT>` to discover multiple collected Windows systems
and parse every supported artifact in parallel. It groups results by computer and artifact category,
with `<artifact>-logs.txt` files beside the results. Add a computer-labelled SIEM JSONL file with `-j <FILE>`
while keeping the CSV or JSON results.

For individual artifacts, choose `parse-ese`, `parse-file`, `parse-ntfs`, `parse-registry`, or
`parse-sqlite`.
For example: `juntei parse-file prefetch -d <EVIDENCE> -o prefetch.csv`.

ESE databases copied from a running system (`SRUDB.dat`, `WebCacheV01.dat`, `Windows.edb` and the
UAL `.mdb` files) are usually dirty: their newest changes are only in their transaction logs.
Juntei replays the logs beside a dirty database in memory, as `esentutl /r` would on a copy,
without changing any file. `juntei ese-recover -f <FILE> -o <FILE>` writes a recovered copy for
other tools.
[Read the ESE log replay guide](https://yamato-security.github.io/juntei/commands/ese-recover/)
for what is replayed, when replay is refused and how it compares with `esentutl /r`.

Use `juntei auto-parse --vhdx -d <IMAGE_OR_DIR> -o <OUTPUT>` to parse VHDX images
natively on **Linux, macOS and Windows**, without FUSE, an OS mount or administrator privileges.
The parsers use private temporary file copies on the output filesystem by default; allow enough
space for copies and results. Choose another staging disk with `--temp-dir <DIR>`. Ctrl+C stops
parsers and cleans up the private copies.
`juntei mount <IMAGE> <MOUNTPOINT>` remains available for exposing an image read-only to
other programs through Linux FUSE. Both use
[Yamato Security/ys-vhdx-parser](https://github.com/Yamato-Security/ys-vhdx-parser).

Add `--e01` to parse physical E01/Ex01 images with
[ys-e01-parser](https://github.com/Yamato-Security/ys-e01-parser). Give a split image by its first
segment and keep all companion segments beside it under their original names. Use `--vhdx --e01`
for mixed directories. E01 parsing uses the same native, read-only temporary-workspace pipeline.

Use [`juntei persistence-hunter`](https://yamato-security.github.io/juntei/commands/persistence-hunter/)
to hunt for persistence across registry hives, scheduled tasks, startup files, WMI, and BITS.
This native Rust port of [PyrsistenceSniper](https://github.com/hexastrike/PyrsistenceSniper)
provides 131 checks, configurable allow/block profiles, source evidence, and CSV, JSON, or JSONL
results. Candidates describe persistence configuration; they do not by themselves prove compromise
or execution. Per-check coverage identifies evidence that was missing or only partly readable.

Use [`juntei gpo-analysis`](https://yamato-security.github.io/juntei/commands/gpo-analysis/) to
reconstruct Group Policy offline from a domain controller's `ntds.dit`, with SYSVOL and collected
computers: which GPOs changed and when (attribute by attribute, from replication metadata), where
they are linked, who may edit them, who they apply to (block inheritance, enforced links, security
filtering and an estimate of WMI filters), the scheduled tasks, scripts and local administrator
changes in their SYSVOL folders, and what each computer says it applied. GPOs that only SYSVOL, a
computer or the transaction logs of a dirty database know are listed too.

Recover event logs that were cleared or deleted with `juntei carve-evtx -f <IMAGE> -o <RESULTS>`.
It searches an E01 or VHDX image, a raw disk, a pagefile or a memory image for event-log chunks,
rebuilds deleted logs from `$MFT`, leaves out what the live logs still hold, and writes one `.evtx`
per channel for Hayabusa.
[Read the event log carving guide](https://yamato-security.github.io/juntei/commands/carve-evtx/)
for where the chunks were found and how they are deduplicated.

Scan collected files with `juntei yara-scan -d <EVIDENCE> -o <RESULTS>`.
It downloads YARA Forge **Core** rules by default; select `--ruleset extended` or
`--ruleset full`, or supply `--rules <FILE_OR_DIRECTORY>` for an offline scan.
[Read the YARA scanning guide](https://yamato-security.github.io/juntei/commands/yara-scan/)
for coverage reporting, resource limits, and interpreting matches.

### Process Execution

| Artifact | Type |
| --- | --- |
| **BAM and DAM** (`SYSTEM`) — The last time each user ran each program, with users named from the SAM and ProfileList. | Registry |
| **Application compatibility** (`SOFTWARE`, `NTUSER.DAT`) — Compatibility layers, programs the Program Compatibility Assistant saw run, CIT program and module use, and custom shim databases. | Registry |
| **Prefetch** (`*.pf`) — Program run counts, recent execution times, and referenced files. | File |
| **Program Compatibility Assistant logs** (Windows 11 `PcaAppLaunchDic.txt`, `PcaGeneralDb*.txt`) — Each program's last launch, and abnormal exits with their exit codes, blocked drivers and failed installers, with Amcache program IDs. | File |
| **SRUM** (`SRUDB.dat`) — Application and user resource usage, including network bytes sent and received. | ESE |
| **UserAssist** (`NTUSER.DAT`) — Programs and shortcuts a user started from Explorer, with run counts, focus time, and last run times. | Registry |
| **FeatureUsage and pins** (`NTUSER.DAT`) — How often a user switched to, launched, or clicked each application; recent apps and their files; taskbar pins and the Start menu's programs. | Registry |
| **MuiCache** (`UsrClass.dat`) — Program paths, descriptions and companies cached in a user's shell profile. | Registry |
| **Windows Timeline** (`ActivitiesCache.db`) — Each account's activity history: applications and files opened, how long applications were in use, copies and pastes and synchronized clipboard text, with pending uploads and recovered deleted activities, read with the `-wal` file. A synchronized activity can come from another device. | SQLite |

### File System and File Existence

| Artifact | Type |
| --- | --- |
| **Master File Table** (`$MFT`) — File and directory records, paths, timestamps, alternate data streams, and deleted entries. | NTFS |
| **Transaction log** (`$LogFile`) — Redo and undo metadata that can preserve earlier filenames, timestamps, and directory entries. | NTFS |
| **USN journal** (`$UsnJrnl:$J`) — Records of file creation, modification, renaming, and deletion. | NTFS |
| **Directory indexes** (`$I30`) — Directory entries and possible deleted or renamed filenames left in index slack. | NTFS |
| **Security descriptors** (`$Secure:$SDS`) — Owners, DACLs and SACLs of files by the `$MFT`'s security ID, readable and as SDDL. | NTFS |
| **Boot sector** (`$Boot`) — Volume serial number (the one LNK and Prefetch files record), geometry, `$MFT` location, and a boot code hash to compare across hosts. | NTFS |
| **Amcache** (`Amcache.hve`) — Inventory of executable paths, hashes, publisher metadata, and devices; an entry alone does not prove execution. | Registry |
| **ShimCache / AppCompatCache** (`SYSTEM` hive) — Cached application paths, timestamps, and compatibility flags; an entry alone does not prove execution. | Registry |
| **Recycle Bin** (`$I` files) — The files and folders users deleted to the Recycle Bin: original path, size, deletion time and user, and whether the deleted content is still in the bin. | File |
| **Windows Search index** (`Windows.edb`, `Windows.db`, `Windows-gather.db`) — Every file, folder, e-mail and web page Windows Search indexed, with its path, size, owner, file times, the time it was indexed, title, author, an extract of its text and the computer name; items deleted since stay until the next crawl. Windows 7 to Windows 11 21H2 from `Windows.edb`, and Windows 11 22H2 and later from the SQLite databases with their write-ahead logs, in one table. | ESE, SQLite |

### File and Folder Opening

| Artifact | Type |
| --- | --- |
| **Shortcuts** (`*.lnk`) — Target paths, arguments, timestamps, volumes, network shares, and source-computer information. | File |
| **Microsoft Office** (`NTUSER.DAT` `Software\Microsoft\Office`) — Documents and folders each application opened with their times, documents whose macros the user enabled (Trusted Documents), and macro settings and trusted locations. | Registry |
| **Jump lists** (`*.automaticDestinations-ms`, `*.customDestinations-ms`) — Application-specific recent and pinned items, usage metadata, and embedded shortcuts. | File |
| **MRU lists** (`NTUSER.DAT` `RunMRU`, `TypedPaths`, `WordWheelQuery`, `TypedURLs`, …) — Commands typed into the Run dialog, paths typed into Explorer, Explorer searches, typed Internet Explorer addresses with their times, and Paint's and WordPad's recent files. | Registry |
| **Recent documents** (`NTUSER.DAT` `RecentDocs`) — Recently accessed files and folders in most-recently-used order. | Registry |
| **Open and Save As dialogs** (`NTUSER.DAT` `ComDlg32`) — Files opened or saved through the common dialogs, by extension, and the programs and folders that used them. | Registry |
| **ShellBags** (`UsrClass.dat`, `NTUSER.DAT` `BagMRU`) — Folders a user opened in Explorer, including removable drives, network shares, portable devices, ZIP archives and FTP sites, as full paths. | Registry |

### External Devices

| Artifact | Type |
| --- | --- |
| **USB devices** (`SYSTEM`, `SOFTWARE`, `NTUSER.DAT`) — USB storage, USB and portable devices with their serial numbers and install, arrival and removal times, their volumes' drive letters, names and serial numbers, and the users who had them mounted. | Registry |

### Registry

| Artifact | Type |
| --- | --- |
| **Registry hives** (`SYSTEM`, `SOFTWARE`, `NTUSER.DAT`, …) — Keys, values, configuration, transaction-log replay, and recoverable deleted records. | Registry |

### Startup and Persistence

| Artifact | Type |
| --- | --- |
| **Services** (`SYSTEM` hive) — Service and driver paths, startup settings, accounts, and failure actions. | Registry |
| **Scheduled tasks** (`SOFTWARE` `TaskCache`) — Cached task names, actions, execution metadata, and indicators of hidden tasks. | Registry |
| **Scheduled task files** (`Windows\System32\Tasks`, `Windows\Tasks\*.job`) — Each task's actions, the account it runs as, its triggers in words with their time zone basis, every setting, hidden and disabled tasks and the registration details; for Task Scheduler 1.0 `.job` files, the last run time, exit code and status. | File |
| **Registry autostarts** (`SOFTWARE`, `SYSTEM`, `NTUSER.DAT`, `UsrClass.dat`) — Run keys, Winlogon, Image File Execution Options, AppInit/AppCert DLLs, LSA packages, COM hijacks and other autostart locations, with their ATT&CK techniques. | Registry |
| **Boot configuration** (`BCD`) — Boot entries and their settings: recovery turned off, failures ignored, test signing, integrity checks off and safe mode. | Registry |

### Account Usage

| Artifact | Type |
| --- | --- |
| **Local accounts** (`SAM`) — Local usernames, RIDs, account flags, and recorded logon and password metadata. | Registry |
| **LSA secrets** (`SECURITY`) — Which secrets LSA holds (autologon, service account and machine account passwords) and when they were set, and cached domain logons in use; names and times only, nothing decrypted. | Registry |

### Applications

| Artifact | Type |
| --- | --- |
| **Installed programs** (`SOFTWARE`, `NTUSER.DAT`) — Programs installed machine-wide and per user, Windows Installer products, App Paths, WSL distributions, and packaged apps, with install dates and key times. | Registry |

### Lateral Movement

| Artifact | Type |
| --- | --- |
| **Remote access, user side** (`NTUSER.DAT`) — Computers a user reached with Remote Desktop, PuTTY and WinSCP, the accounts used, accepted SSH host keys with their fingerprints, mapped drives and shares. | Registry |
| **Remote access tool logs** (AnyDesk `connection_trace.txt`, `file_transfer_trace.txt` and `*.trace`; TeamViewer `Connections_incoming.txt`, `Connections.txt` and `TeamViewer*_Logfile.log`; Splashtop `SPLog.txt` and `FTCLog.txt`; RustDesk logs; Atera `Packages\AgentPackage*\log.txt`; ScreenConnect `user.config`) — Connections with the other side's ID, name and address, how each was approved, session requests and ends, file transfers, AnyDesk's command lines, commands run through Atera with their output and ScreenConnect's relays, each with its time as written and its basis in UTC. | File |
| **User Access Logging** (`Current.mdb`, `{GUID}.mdb`, `SystemIdentity.mdb`) — The client addresses and accounts that used a Windows Server's roles (file shares, Active Directory, DHCP, IIS and more), with daily request counts. | ESE |
| **Group Policy in Active Directory** (`ntds.dit`) — A domain controller's GPOs with the change time of each attribute, their links, permissions and WMI filters, and the users and computers they apply to, checked against SYSVOL and what each computer applied. | ESE |
| **RDP bitmap cache** (`Cache????.bin`, `bcache*.bmc`) — Tiles of the remote screens a user saw with the Remote Desktop client, saved as images for RdpCacheStitcher and as a collage of each cache file, including the compressed tiles of older clients. | File |

### System Information

| Artifact | Type |
| --- | --- |
| **System information** (`SYSTEM`, `SOFTWARE`, `SAM`, `SECURITY`) — Computer and domain names, Windows version and install date, time zone and the local times it kept, last shutdown, last user, profiles, and SIDs. | Registry |

### Applications

| Artifact | Type |
| --- | --- |
| **Application history** (`NTUSER.DAT`) — Sysinternals tools a user ran, WinRAR, 7-Zip and WinZip archive and folder history, OneDrive accounts, Adobe recent files, and TeamViewer and CCleaner values. | Registry |

### System Information

| Artifact | Type |
| --- | --- |
| **Audit policy** (`SECURITY` `PolAdtEv`) — Which security events the system was set to log, per subcategory, and so which missing events say nothing. | Registry |
| **Group Policy files** — Local policies, cached templates, registry settings, security templates, preferences and script registrations. | File |
| **Group Policy registry state** — Machine and user links, policy lists, history, domain controllers and processing times. | Registry |

### Shell History

| Artifact | Type |
| --- | --- |
| **PowerShell history** (`PSReadLine\*_history.txt`) — Saved command lines with user, host, source line numbers and file modification time. Commands have no execution timestamps. | File |
| **PowerShell transcripts** (`PowerShell_transcript.*.txt`) — Each session's user, computer, host application and process, its commands with their output, and with invocation headers each command's start time, in the computer's local time. | File |
| **Unix shell, Python and Node.js histories** (`.bash_history`, `.sh_history`, `.zsh_history`, `.zhistory`, `fish_history`, `.python_history`, `.node_repl_history`) — The commands typed in Git Bash, WSL and other Unix shells and in the Python and Node.js REPLs, in user profiles and WSL home folders, with the user, the WSL distribution and the times bash, zsh and fish wrote. | File |

### Browser Activity

| Artifact | Type |
| --- | --- |
| **Web browsers** (`History`, `Cookies`, `Web Data`, `places.sqlite`, `cookies.sqlite`, `formhistory.sqlite`) — The visits, downloads, cookies and form entries of Chrome, Edge, Brave, Opera, Vivaldi, Firefox and other Chromium- and Firefox-based browsers, read with their write-ahead logs, with deleted visits, pages, downloads and form entries recovered. | SQLite |
| **Internet Explorer and legacy Edge** (`WebCacheV01.dat`) — The history (with page titles, and the local files File Explorer opened), downloads, cookies and cached files of Internet Explorer 10 and 11, legacy Edge and other programs that use the Windows Internet functions, with each cached file's path and HTTP headers. | ESE |

### Communication

| Artifact | Type |
| --- | --- |
| **Outlook** (`*.pst`, `*.ost`, `*.msg`, `*.oft`) — The folders and items of PST and OST stores (OSTs of Outlook 2013 and later included) and saved messages and templates: e-mail with its senders, recipients, times and attachments (SHA-256, optional extraction), the items embedded in attachments, contacts, calendar items, tasks, the folders' hidden items and every property as stored. | File |

### Network Activity

| Artifact | Type |
| --- | --- |
| **CryptnetUrlCache** (`CryptnetUrlCache\MetaData`, `Content`) — URLs CryptoAPI and `certutil -urlcache` downloaded, with each one's last sync time, HTTP response details and the content's hashes and kind. | File |
| **IIS W3C and HTTPERR logs** — Site requests, HTTP.sys errors and optional Sigma alerts with source line numbers. | File |
| **Networks** (`SOFTWARE`, `SYSTEM`) — Networks joined with first and last connection times in UTC, gateway MAC addresses and DNS suffixes, interfaces and DHCP leases, shares, port proxies and persistent routes. | Registry |

### Security Products

| Artifact | Type |
| --- | --- |
| **Microsoft Defender detection history** (`Scans\History\Service\DetectionHistory`) — Every detection, including threats that were never quarantined: threat, status and result, user, process, resources, hashes, and detection and remediation times. | File |
| **Microsoft Defender protection logs** (`Support\MPLog-*.log`, `Support\MPDetection-*.log`) — Programs Defender scanned files for, detections and remediation, reported command lines, cloud lookups with hashes, blocked files, behavior monitoring, exclusions, and the service's starts and versions, with each time as written. | File |
| **Microsoft Defender quarantine** (`Quarantine\Entries`, `ResourceData`, `Resources`) — Threat records, original paths, hashes, download origins, and recoverable quarantined content. | File |
| **Security settings** (`SOFTWARE`, `SYSTEM`, `NTUSER.DAT`) — Defender and its exclusions, UAC, WDigest and LSA protection, RDP, the firewall, SMBv1, PowerShell logging and AMSI, and event log settings, flagged where they weaken the default. | Registry |

## Acknowledgements

Juntei builds on the work of the DFIR and open-source communities, including:

- Sootmark, Security Ronin, ForensicRS, Omer Ben-Amram and Microsoft, whose parsers Yamato Security's parsers are forked from or built on.
- [Sigma](https://github.com/SigmaHQ/sigma), the SigmaHQ community and the IIS detection authors credited in the [IIS rule sources](THIRD_PARTY_NOTICES/iis/README.md), for the IIS rules.
- [YARA Forge](https://github.com/YARAHQ/yara-forge), for the rule packages that [Boreal](https://github.com/vthib/boreal) evaluates in `yara-scan`.
- [PyrsistenceSniper](https://github.com/Hexastrike/PyrsistenceSniper) by Hexastrike, for the `persistence-hunter` checks.
- Joachim Metz's libyal projects, Maxim Suhanov's research and tools, Fox-IT's dissect, Plaso and Velociraptor, for format research and independent validation.
- Andrew Rathbun's [DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum) and other public collections, for test evidence.

The [full acknowledgements](https://yamato-security.github.io/juntei/acknowledgements/) list every reference project, specification and test data source.

## Contributing

Read the [contribution guide](CONTRIBUTING.md) before submitting changes.

## License

Juntei is released under the [Reciprocal Public License 1.5](LICENSE) (RPL-1.5).
The licenses of the crates and other third-party code and data that Juntei is built with are in
[`THIRD_PARTY_NOTICES`](THIRD_PARTY_NOTICES/), and the licenses of the test files are next to them
in [`test_files`](test_files/).
