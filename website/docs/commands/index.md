# Command List

Individual parsers are grouped by their source type. Run `juntei --help`,
`juntei <SOURCE> --help`, or `juntei <SOURCE> <ARTIFACT> --help` to explore them:

```bash
juntei parse-ntfs --help
juntei parse-registry amcache --help
juntei parse-file prefetch -d evidence/ -o prefetch.csv
```

For a multi-computer Windows evidence collection, use
[`juntei auto-parse -d <EVIDENCE> -o <OUTPUT>`](auto-parse.md). It invokes the same grouped commands
and organizes results and logs by computer and investigative category.

For a timeline across parsed artifacts, use
[`juntei super-timeline -d <PARSED> -o SuperTimeline.csv`](super-timeline.md).
It expands and labels timestamp meanings. Output is unsorted by default; add `--sort` for
chronological order and duplicate consolidation. `auto-parse -j` continues to retain native records.

## [Disk images](mount.md)

| Command | Input | Detailed guide |
|---|---|---|
| `mount` | VHDX / E01 / Ex01 disk image | [Mounting Disk Images](mount.md) |

## [ESE commands](user-activity.md)

| Command | Input artifact | Detailed guide |
|---|---|---|
| `parse-ese bits` | ESE `qmgr.db` (Windows 10 and later) | [BITS Jobs](../artifacts/bits.md) |
| `parse-ese certlog` | ESE `<CA name>.edb` in `Windows\System32\CertLog` | [AD CS Certification Authority Database](../artifacts/certlog.md) |
| `parse-ese ntds` | ESE `ntds.dit` (a domain controller's Active Directory database) | [Active Directory Accounts](../artifacts/ntds.md) |
| `parse-ese srum` | ESE `SRUDB.dat` | [SRUM](../artifacts/srum.md) |
| `parse-ese ual` | ESE `Current.mdb`, `{GUID}.mdb`, `SystemIdentity.mdb` | [User Access Logging (UAL)](../artifacts/ual.md) |
| `parse-ese webcache` | ESE `WebCacheV01.dat` | [Internet Explorer and Legacy Edge](../artifacts/webcache.md) |
| `parse-ese windows-search` | ESE `Windows.edb` (Windows 7 to Windows 11 21H2) | [Windows Search Index](../artifacts/windows-search.md) |

The `parse-ese` commands replay the transaction logs beside a dirty database in memory.
`juntei ese-recover -f <FILE> -o <FILE>` writes a recovered copy of a dirty database for other
tools. See [ESE Log Replay](ese-recover.md).

## [File commands](execution.md)

| Command | Input artifact | Detailed guide |
|---|---|---|
| `parse-file clr-usage-logs` | `CLR_v4.0*\UsageLogs\<program>.log` | [.NET CLR Usage Logs](../artifacts/clr-usage-logs.md) |
| `parse-file cryptnet-url-cache` | `CryptnetUrlCache\MetaData` and `Content` | [CryptnetUrlCache](../artifacts/cryptnet-url-cache.md) |
| `parse-file defender-history` | `DetectionHistory\<nn>\<GUID>` | [Defender Detection History](../artifacts/defender-history.md) |
| `parse-file defender-logs` | `MPLog-*.log`, `MPDetection-*.log` | [Defender Protection Logs](../artifacts/defender-logs.md) |
| `parse-file defender-quarantine` | Defender quarantine tree or entry | [Defender Quarantine](../artifacts/defender-quarantine.md) |
| `parse-file firewall` | `pfirewall.log`, `pfirewall.log.old` and logs at other paths | [Windows Firewall Logs](../artifacts/firewall.md) |
| `parse-file group-policy` | `Registry.pol`, `GPT.ini`, `GptTmpl.inf`, `scripts.ini`, `psscripts.ini`, XML | [Group Policy files](../artifacts/group-policy.md#files) |
| `parse-file iis` | IIS W3C / HTTPERR | [IIS W3C and HTTPERR logs](execution.md#parse-file-iis) |
| `parse-file jump-lists` | `*.automaticDestinations-ms`, `*.customDestinations-ms` | [Jump Lists](../artifacts/jump-lists.md) |
| `parse-file lnk` | `*.lnk` | [LNK Shortcuts](../artifacts/lnk.md) |
| `parse-file notepad-tabs` | Notepad's `TabState` and `WindowState` files | [Notepad Tabs](../artifacts/notepad-tabs.md) |
| `parse-file outlook` | `*.pst`, `*.ost`, `*.msg`, `*.oft` | [Outlook](../artifacts/outlook.md) |
| `parse-file powershell-history` | `PSReadLine\*_history.txt` | [PowerShell History](../artifacts/powershell-history.md) |
| `parse-file powershell-transcript` | `PowerShell_transcript.*.txt` | [PowerShell Transcripts](../artifacts/powershell-transcripts.md) |
| `parse-file pca` | `PcaAppLaunchDic.txt`, `PcaGeneralDb*.txt` | [Program Compatibility Assistant Logs](../artifacts/pca.md) |
| `parse-file prefetch` | `*.pf` | [Prefetch](../artifacts/prefetch.md) |
| `parse-file rdp-cache` | `Cache????.bin`, `bcache*.bmc` | [RDP Bitmap Cache](../artifacts/rdp-cache.md) |
| `parse-file recycle-bin` | `$Recycle.Bin\<SID>\$I*` | [Recycle Bin](../artifacts/recycle-bin.md) |
| `parse-file remote-access` | `connection_trace.txt`, `file_transfer_trace.txt`, `*.trace`, `Connections_incoming.txt`, `Connections.txt`, `TeamViewer*_Logfile.log`, `SPLog.txt`, `FTCLog.txt`, RustDesk logs, Atera's `log.txt`, ScreenConnect's `user.config` | [Remote Access Tool Logs](../artifacts/remote-access-logs.md) |
| `parse-file scheduled-tasks` | `Windows\System32\Tasks\...`, `Windows\Tasks\*.job`, exported task XML | [Scheduled Task Files](../artifacts/scheduled-tasks.md) |
| `parse-file shell-history` | `.bash_history`, `.sh_history`, `.zsh_history`, `.zhistory`, `fish_history`, `.python_history`, `.node_repl_history` | [Unix Shell and REPL History](../artifacts/shell-history.md) |
| `parse-file thumbcache` | `thumbcache_*.db`, `thumbcache_idx.db` | [Thumbnail Cache](../artifacts/thumbcache.md) |
| `parse-file web-access-logs` | `access.log`, `access_log`, `localhost_access_log.*.txt` and rotated or gzip copies | [Web Access Logs](../artifacts/web-access-logs.md) |
| `parse-file wmi-repository` | `OBJECTS.DATA`, `INDEX.BTR`, `MAPPING*.MAP` | [WMI Repository](../artifacts/wmi-repository.md) |

## [NTFS commands](filesystem.md)

| Command | Input artifact | Detailed guide |
|---|---|---|
| `parse-ntfs boot` | `$Boot`, or an NTFS volume image | [Boot Sector ($Boot)](../artifacts/boot.md) |
| `parse-ntfs i30` | `$I30` (`$INDEX_ALLOCATION`), or a disk image | [Directory Indexes ($I30)](../artifacts/i30.md) |
| `parse-ntfs logfile` | NTFS `$LogFile` | [NTFS Transaction Log](../artifacts/logfile.md) |
| `parse-ntfs mft` | NTFS `$MFT` | [Master File Table](../artifacts/mft.md) |
| `parse-ntfs secure-sds` | `$Secure:$SDS` (`$Secure_$SDS`) | [Security Descriptors ($Secure:$SDS)](../artifacts/secure-sds.md) |
| `parse-ntfs usn-journal` | `$UsnJrnl:$J` | [USN Journal](../artifacts/usn-journal.md) |

## [Registry commands](security-registry.md)

| Command | Input artifact | Detailed guide |
|---|---|---|
| `parse-registry amcache` | `Amcache.hve` | [Amcache](../artifacts/amcache.md) |
| `parse-registry networks` | `SOFTWARE`, `SYSTEM` | [Networks](../artifacts/networks.md) |
| `parse-registry lsa-secrets` | `SECURITY` | [LSA Secrets](../artifacts/lsa-secrets.md) |
| `parse-registry bcd` | `BCD` (and `BCD-Template`) | [Boot Configuration Data (BCD)](../artifacts/bcd.md) |
| `parse-registry app-compat` | `SOFTWARE`, `NTUSER.DAT` | [Application Compatibility](../artifacts/appcompat.md) |
| `parse-registry auditpol` | `SECURITY` | [Audit Policy](../artifacts/auditpol.md) |
| `parse-registry office` | `NTUSER.DAT` | [Microsoft Office](../artifacts/office.md) |
| `parse-registry feature-usage` | `NTUSER.DAT` | [FeatureUsage, RecentApps and Taskbar Pins](../artifacts/featureusage.md) |
| `parse-registry group-policy` | `SOFTWARE`, `NTUSER.DAT` | [Group Policy registry state](../artifacts/group-policy.md#registry) |
| `parse-registry app-history` | `NTUSER.DAT` | [Application History](../artifacts/app-history.md) |
| `parse-registry mru` | `NTUSER.DAT` | [Most-Recently-Used Lists](../artifacts/mru.md) |
| `parse-registry bam` | `SYSTEM` (with `SAM`, `SOFTWARE` for user names) | [BAM and DAM](../artifacts/bam.md) |
| `parse-registry muicache` | `UsrClass.dat` | [MuiCache](../artifacts/muicache.md) |
| `parse-registry installed-programs` | `SOFTWARE`, `NTUSER.DAT` | [Installed Programs](../artifacts/installed-programs.md) |
| `parse-registry open-save-mru` | `NTUSER.DAT` | [Open and Save As Dialogs](../artifacts/opensavemru.md) |
| `parse-registry persistence` | `SOFTWARE`, `SYSTEM`, `NTUSER.DAT`, `UsrClass.dat` | [Registry Autostarts](../artifacts/persistence.md) |
| `parse-registry read` | Any primary registry hive | [Registry Hives](../artifacts/registry.md) |
| `parse-registry recent-docs` | `NTUSER.DAT` | [RecentDocs](../artifacts/recentdocs.md) |
| `parse-registry remote-access` | `NTUSER.DAT` (with `SOFTWARE` for user SIDs) | [Remote Access (User Side)](../artifacts/remote-access.md) |
| `parse-registry sam` | `SAM` | [SAM Local Accounts](../artifacts/sam.md) |
| `parse-registry security-settings` | `SOFTWARE`, `SYSTEM`, `NTUSER.DAT` | [Security Settings](../artifacts/security-settings.md) |
| `parse-registry services` | `SYSTEM` | [Windows Services](../artifacts/services.md) |
| `parse-registry shimcache` | `SYSTEM` or an exported AppCompatCache value | [ShimCache](../artifacts/shimcache.md) |
| `parse-registry system-info` | `SYSTEM`, `SOFTWARE`, `SAM`, `SECURITY` of one system | [System Information](../artifacts/system-info.md) |
| `parse-registry taskcache` | `SOFTWARE` | [Task Scheduler Cache](../artifacts/taskcache.md) |
| `parse-registry usb` | `SYSTEM`, with `SOFTWARE` and `NTUSER.DAT` | [USB Devices](../artifacts/usb.md) |
| `parse-registry user-assist` | `NTUSER.DAT` | [UserAssist](../artifacts/userassist.md) |
| `parse-registry shell-bags` | `UsrClass.dat`, `NTUSER.DAT` | [ShellBags](../artifacts/shellbags.md) |

## [SQLite commands](sqlite.md)

| Command | Input artifact | Detailed guide |
|---|---|---|
| `parse-sqlite activities-cache` | `ActivitiesCache.db` (with its `-wal` file) | [Windows Timeline](../artifacts/activities-cache.md) |
| `parse-sqlite notifications` | `wpndatabase.db` (with its `-wal` file) | [Windows Notifications](../artifacts/notifications.md) |
| `parse-sqlite browser` | `History`, `Cookies`, `Web Data`, `places.sqlite`, `cookies.sqlite`, `formhistory.sqlite` | [Web Browsers](../artifacts/browser.md) |
| `parse-sqlite capability-access` | `CapabilityAccessManager.db`, `CapabilityConsentStorage.db` (with their `-wal` files) | [Capability Access Manager](../artifacts/capability-access.md) |
| `parse-sqlite event-transcript` | `EventTranscript.db` (with its `-wal` file) | [Diagnostic Data](../artifacts/event-transcript.md) |
| `parse-sqlite windows-search` | `Windows.db`, `Windows-gather.db` (Windows 11 22H2 and later) | [Windows Search Index](../artifacts/windows-search.md) |

## Source types and format changes

Groups describe the formats Juntei currently supports. `parse-registry amcache` reads
`Amcache.hve`; it does not imply support for SQLite Amcache inventory databases. Artifact parser
crates remain separate so support for another storage format can be added independently.

The former flat parser names have been replaced by the source-and-artifact paths above. Keep
existing parser options after the artifact name. `auto-parse` and existing registry subcommands
keep their names.

## [Persistence Hunter](persistence-hunter.md)

`juntei persistence-hunter` hunts across several source formats, so it is a top-level analysis
command. It complements the full configuration inventory from `parse-registry persistence` with
131 checks, allow/block classification, payload metadata, coverage, and timestamp correlation.

## [Group Policy Analysis](gpo-analysis.md)

`juntei gpo-analysis -f <NTDS.DIT> -o <DIR>` reconstructs Group Policy offline from a domain controller's database, with SYSVOL and collected computers when they are available: the GPOs and their changes, links, permissions and WMI filters, who each GPO applies to, the settings in its SYSVOL folder and what each computer says it applied.

## [DPAPI](../artifacts/dpapi.md)

`juntei parse-dpapi -d <DIR>` reads DPAPI master keys, CREDHIST, Credential Manager files, vaults, Wi-Fi profiles and the keys in Chromium browsers' `Local State` files together, as a single command, because each protected item needs its master key. Without key material it reports what is stored in clear and what the collected `DPAPI_SYSTEM` opens; `--password`, `--ntlm-hash`, `--pvk`, `--master-key` and `--dpapi-system` open the rest. Secrets are written only with `--reveal`.

## [Event Log Carving](carve-evtx.md)

`juntei carve-evtx -f <FILE> -o <RESULTS>` recovers event-log chunks that remain after a log was cleared or deleted, from a disk image, free space, a pagefile or a memory image, and writes one `.evtx` log per channel for Hayabusa. On NTFS disk images it leaves out the chunks of the live logs and rebuilds deleted logs from `$MFT`.

## [YARA Scan](yara-scan.md)

`juntei yara-scan -d <EVIDENCE> -o <RESULTS>` scans collected files, including recovered quarantine payloads and resident `$MFT` data, with YARA rules. It downloads the YARA Forge Core package by default; `--ruleset extended` or `--ruleset full` select a broader package, and `--rules <FILE_OR_DIRECTORY>` scans offline with local rules. The scan is opt-in and separate from `auto-parse`.

## Top-level usage

```text
Usage: juntei <COMMAND>

Commands:
  auto-parse          Discover and parse Windows evidence
  carve-evtx          Carve event-log chunks from disk images and memory
  ese-recover         Write a recovered copy of a dirty ESE database (its transaction logs replayed)
  gpo-analysis        Reconstruct Group Policy from ntds.dit, SYSVOL and collected computers
  help                Print this message or the help of the given subcommand(s)
  mount               Mount a VHDX or E01 disk image read-only (FUSE)
  parse-dpapi         Parse and decrypt DPAPI master keys, credentials, vaults, Wi-Fi profiles and browser keys
  parse-ese           Parse ESE databases
  parse-file          Parse file artifacts
  parse-ntfs          Parse NTFS artifacts
  parse-registry      Parse registry hives
  parse-sqlite        Parse SQLite databases
  persistence-hunter  Hunt offline Windows persistence
  super-timeline      Build a forensic timeline (optionally sorted)
  yara-scan           Scan collected files with local or YARA Forge rules

Options:
  -h, --help     Print help
  -V, --version  Print version
```

The source pages reproduce command usage and give short examples. The artifact guides explain
the evidence, output fields, limitations, and investigation strategy.
