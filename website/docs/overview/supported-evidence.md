# Supported Evidence

[**269 individual artifacts in 62 families**](#individual-artifacts)

| Evidence source | Juntei command | Most useful for | Important limitation |
|---|---|---|---|
| Amcache | `parse-registry amcache` | File inventory, paths, SHA-1, PE metadata, devices | Presence is not execution; publisher is not signature validation |
| NTFS `$MFT` | `parse-ntfs mft` | Files, deleted records, paths, timestamps, ADS | Reused records and timestomping can mislead |
| NTFS `$LogFile` | `parse-ntfs logfile` | Redo/undo metadata, old names and timestamps, writes to the USN Journal | Short circular retention; metadata times are not transaction times; no replay |
| Prefetch | `parse-file prefetch` | Program execution, run count, recent run times, loaded files | Only a limited run-time history is retained |
| Program Compatibility Assistant logs (Windows 11) | `parse-file pca` | Each program's last launch, abnormal exits with exit codes, blocked drivers and failed installers, with Amcache program IDs | Only some launches are recorded (not from the command line or scheduled tasks); a launch time is only the last one |
| USN Journal `$J` | `parse-ntfs usn-journal` | Creates, deletes, renames, writes, historical paths | Circular journal; records changes, not file contents |
| Directory indexes `$I30` | `parse-ntfs i30` | Files in a directory; names, times, and sizes of possible deleted or renamed files left in index slack | Slack is partial and says nothing about when an entry was removed |
| NTFS boot sector `$Boot` | `parse-ntfs boot` | The volume serial number LNK, Jump Lists and Prefetch record; geometry and `$MFT` location; boot code hash to compare across hosts | Serial numbers can be changed or repeated; a differing boot code is a lead, not proof of a bootkit |
| NTFS security descriptors `$Secure:$SDS` | `parse-ntfs secure-sds` | Owners and ACLs of files, by the `$MFT`'s `SID`; NULL DACLs and permissive ACLs | Owners can be changed; ACLs say who may access, not who did |
| SRUM | `parse-ese srum` | Per-app/user network and resource use | Usually aggregated; not packet or destination-level proof |
| User Access Logging (UAL) | `parse-ese ual` | Which client addresses and accounts used a Windows Server's roles (file shares, Active Directory, DHCP, IIS), and on which days | Requests are counted per day, not logged one by one; the address can be a NAT or proxy; a dirty `Current.mdb` misses its newest changes |
| Internet Explorer and legacy Edge (WebCache) | `parse-ese webcache` | Pages visited and local files opened in File Explorer, files downloaded and from where, cookies, cached files with their HTTP headers | A history entry is a URL with its last visit, not each visit; deleted entries are not recovered; a dirty database misses its newest changes |
| [IIS W3C and HTTPERR logs](../commands/execution.md#parse-file-iis) | `parse-file iis` | Web requests, status codes, HTTP.sys errors and optional Sigma matches | HTTP.sys can reject a request before it reaches IIS. A match alone does not prove the attack succeeded. |
| [Apache, Nginx and Tomcat access logs](../artifacts/web-access-logs.md) | `parse-file web-access-logs` | Web requests with their UTC times and logged offsets, status codes, users, user agents and optional Sigma matches | No request bodies; the client can be a proxy; a match alone does not prove the attack succeeded |
| Windows Search index | `parse-ese windows-search` (`Windows.edb`), `parse-sqlite windows-search` (`Windows.db`, Windows 11 22H2 and later) | Every file, folder, e-mail and web page the indexer read, with its path, size, owner, file times, the time it was indexed, title, author, a text extract and the computer name; items deleted since the last crawl | The times are copies the indexer took; the index shows that the indexer read an item, not that a user opened it; a dirty `Windows.edb` misses the changes in its transaction logs, and an SQLite database collected without its `-wal` file misses its newest changes |
| Web browsers (Chromium- and Firefox-based) | `parse-sqlite browser` | Pages visited and how, files downloaded and from where, cookies, values typed in web forms; deleted visits, downloads and form entries recovered | A visit can be a redirect, a frame or a page another program opened; Chromium cookie values are encrypted; deleted entries are gone once the browser zeroes or checkpoints them |
| Windows Timeline (`ActivitiesCache.db`) | `parse-sqlite activities-cache` | Applications and files a user opened, how long applications were in use, copies and pastes and synchronized clipboard text, per account; pending uploads and deleted activities recovered | An activity can be synchronized from another device of the account; only applications that report activities name the files they open; records expire after about 30 days (7 for copies and pastes) |
| Outlook (PST, OST, MSG, OFT) | `parse-file outlook` | E-mail with its senders, recipients, times and attachments; contacts, calendar items and tasks; folders, hidden settings items and every property as stored | A sender's address can be forged; items no longer in any folder are not recovered; offline address books, autocomplete and other Outlook files are not read yet |
| LNK shortcuts | `parse-file lnk` | Opened targets, arguments, volumes, shares, source machine | A shortcut can be created without the target running |
| Jump Lists | `parse-file jump-lists` | Application-opened items, pinning, usage and embedded LNK data | Application-specific behavior and retention |
| PowerShell PSReadLine history | `parse-file powershell-history` | Saved command lines, user, host and source line numbers | No per-command timestamps; file modification time is metadata only |
| PowerShell transcripts | `parse-file powershell-transcript` | Commands with their output; each session's user, computer, host application and process; with invocation headers, each command's start time | Local times without an offset; without invocation headers, commands have no time; a script run with `-Command` records no commands |
| Unix shell and REPL histories (Git Bash, WSL, Python, Node.js) | `parse-file shell-history` | Commands typed in bash, zsh, fish, ksh93 and the Python and Node.js prompts, with the user, the WSL distribution and, where the shell wrote one, the time | Most entries have no time (bash writes time stamps only with `HISTTIMEFORMAT`); most shells save their history when they exit, and it can be turned off or edited; WSL 2 disks are not read |
| RDP bitmap cache (`Cache????.bin`, `bcache*.bmc`) | `parse-file rdp-cache` | Tiles of the remote screens a user saw with the Remote Desktop client, saved as images and as a collage of each cache file | No times or computer names; a cache mixes many sessions; tiles are pieces of screens, not whole screens |
| Recycle Bin (`$I` files) | `parse-file recycle-bin` | Items users deleted to the bin: original path, size, deletion time, user, and whether the deleted content is still there | Shift+Delete and most programs bypass the bin; emptying it deletes `$I` files |
| Remote access tool logs (AnyDesk, TeamViewer, Splashtop, RustDesk, Atera, ScreenConnect) | `parse-file remote-access` | Connections with the other side's ID, name and address, how each was approved, session starts and ends, file transfers, AnyDesk command lines, commands run through Atera with their output, ScreenConnect relays | A connection record does not show who was at the other side or what they did; clocks differ between tools and logs |
| ShimCache | `parse-registry shimcache` | Historical executable paths and compatibility checks | Cache may not be flushed until shutdown; entry alone is not execution |
| Defender detection history | `parse-file defender-history` | Every detection, also those never quarantined: threat, status, user, process, resources, hashes | A detection is a product verdict, not proof that a threat ran or was removed |
| Defender protection logs (`MPLog`, `MPDetection`) | `parse-file defender-logs` | Programs Defender scanned files for, detections and remediation, reported command lines, cloud lookups with hashes, blocked files, behavior monitoring, exclusions, service starts and versions | Retention varies; some blocks write local time without an offset; a detection is a product verdict |
| Defender quarantine | `parse-file defender-quarantine` | Detection, original path, hashes, download origin, recovered bytes | Detection name is a product verdict; extraction is hazardous |
| Registry hives | `parse-registry read` | Configuration, persistence, deleted/replayed values | Key time is not a value time; live hives need transaction logs |
| Services | `parse-registry services` | Service/driver persistence and failure actions | Configuration does not prove the service started |
| RecentDocs | `parse-registry recent-docs` | Recently opened files and folders per user | Only the most recent item in each list gets a defensible open time |
| Microsoft Office | `parse-registry office` | Documents and folders each Office application opened, with times; documents whose macros the user enabled; macro settings and trusted locations | Enabling macros is not proof a macro ran; trust-record paths are stored as Office writes them |
| Open and Save As dialogs | `parse-registry open-save-mru` | Files opened or saved through the common dialogs, by extension, and the programs and folders that used them | Only the most recent entry of each list is dated; opened and saved are not told apart |
| TaskCache | `parse-registry taskcache` | Scheduled-task actions, metadata, hidden tasks | Correlate with task XML and event logs for runtime proof |
| Scheduled task files | `parse-file scheduled-tasks` | Each task's actions, account, triggers in words with their time zone basis, settings and registration details; a `.job` file's last run time, exit code and status | The registration date is written by whoever registered the task and can be missing or false; triggers are schedules, not runs; a `.job` file keeps only its last run, in local time, and no account |
| Boot configuration (BCD) | `parse-registry bcd` | Boot entries; recovery turned off, failures ignored, test signing, integrity checks off, safe mode, with when each was set | The store is often not collected (EFI system partition, `\Boot`); settings are inherited |
| Registry autostarts | `parse-registry persistence` | Run keys, Winlogon, IFEO, AppInit/AppCert DLLs, LSA packages, COM hijacks and other autostart locations | Configuration, not proof of execution; most entries are Windows defaults |
| Application compatibility | `parse-registry app-compat` | Compatibility layers, programs the Program Compatibility Assistant saw run, CIT program and module use, custom shim databases | Program Compatibility Assistant entries carry no run time; CIT data is mostly from Windows 7 and 8 |
| FeatureUsage, RecentApps, pins | `parse-registry feature-usage` | How often a user switched to, launched or clicked each application; recent apps and their files; taskbar pins and Start menu programs | Counts have no times; window switches, not starts |
| ShellBags | `parse-registry shell-bags` | Folders a user opened in Explorer and dialogs, including removable, network, portable-device, ZIP and deleted ones, as full paths | Only the most recent item in each key gets a defensible open time; item times are the folder's, not the visit's |
| BAM and DAM | `parse-registry bam` | The last time each user ran each program, including from removable and network devices | One time per program and user, recent activity only; device paths, not drive letters |
| USB devices | `parse-registry usb` | USB storage and other devices, serial numbers, install/arrival/removal times, drive letters, volume names and serials, users who mounted them | Only the last arrival and removal are kept; drive letters are reused |
| MuiCache | `parse-registry muicache` | Cached program paths, descriptions and companies associated with a user's shell profile | No time per program; the profile is not necessarily the process account, and metadata can be forged |
| UserAssist | `parse-registry user-assist` | Programs and shortcuts a user started from Explorer, with run counts, focus time and last run | Only Explorer starts are counted; new profiles are seeded with default items |
| CryptnetUrlCache | `parse-file cryptnet-url-cache` | URLs CryptoAPI and `certutil -urlcache` downloaded, with last sync times, HTTP response details and the content's hashes | Only the last sync of each URL is kept; most entries are Windows' own certificate checks |
| Windows Firewall logs | `parse-file firewall` | Connections the firewall allowed and packets it dropped, with protocol, addresses, ports, direction and, on recent Windows 11, the process ID | Off by default and only what was configured is logged; local times without an offset; one rotated file is kept |
| Networks | `parse-registry networks` | Networks joined with first/last connection times, gateway MACs, interfaces and DHCP leases, shares, port proxies, routes | Profile times are local, converted with the current time zone; names like "Network 2" repeat |
| Security settings | `parse-registry security-settings` | Defender (and its exclusions), UAC, WDigest/LSA protection, RDP, firewall, SMBv1, PowerShell logging and AMSI, event log and evidence settings, flagged where they weaken the default | A weakened setting isn't proof of compromise; missing values (Windows' defaults) aren't reported |
| Application history | `parse-registry app-history` | Sysinternals tools a user ran, archive and folder history (WinRAR, 7-Zip, WinZip), OneDrive accounts, Adobe recent files, TeamViewer and CCleaner values | Most list entries have no time; only the most recent entry of each list is dated |
| MRU lists | `parse-registry mru` | Run dialog commands, typed Explorer paths, Explorer searches, typed Internet Explorer addresses (with their times), Paint and WordPad files | Only each list's most recent entry is dated, typed addresses aside; typed is not executed |
| Remote access (user side) | `parse-registry remote-access` | Computers a user reached with Remote Desktop, PuTTY and WinSCP, accepted SSH host keys, mapped drives and shares | A saved or typed target isn't a successful connection; list keys have one time for all their items |
| Installed programs | `parse-registry installed-programs` | Installed programs (machine-wide and per user), Windows Installer products, App Paths, WSL distributions and packaged apps | The install date is the installer's; cleanly uninstalled programs leave no entry |
| SAM | `parse-registry sam` | Local accounts, flags, RIDs, logon/password metadata | Local accounts only; last-logon values are not a complete logon history |
| LSA secrets | `parse-registry lsa-secrets` | Which secrets LSA holds (autologon, service accounts, machine account) and when they were set; cached domain logons in use | Names and times only, nothing decrypted; `DefaultPassword` can exist without autologon |
| Audit policy | `parse-registry auditpol` | Which security events the system was set to log, and so which events would not have been recorded anyway | The policy when the hive was last written; changes are logged by event 4719 |
| [Active Directory accounts](../artifacts/ntds.md) (`ntds.dit`) | `parse-ese ntds` | Users, computers, groups, managed service and trust accounts, deleted ones included: account flags, SPNs and delegation; created, password, logon and deletion times; group memberships with the times they were added and removed | `lastLogon` and `badPasswordTime` are one domain controller's; `lastLogonTimestamp` lags by up to 14 days; a global catalog's copy of another domain lacks many account attributes; tombstones keep few attributes |
| [Group Policy in Active Directory](../artifacts/group-policy-ad.md) (`ntds.dit`) | `gpo-analysis` | GPOs, links, permissions and scope on a domain controller | A link does not prove a computer applied the policy. Compare the endpoint's registry and cached policy files. |
| Group Policy files | `parse-file group-policy` | Local policies, cached templates, registry settings, security templates, preferences and script registrations | Windows can retain a link even when the local cache is incomplete. A registered script alone does not prove execution. |
| Group Policy registry state | `parse-registry group-policy` | Machine and user links, policy lists, history, domain controllers and processing times | A trace in the registry and no matching file can be consistent with a partial collection or a cache refresh. Look for process creation events on that host before reporting execution. |
| System information | `parse-registry system-info` | Computer and domain names, Windows version and install date, time zone, last shutdown, last user, profiles, SIDs | The configuration when collected; `InstallDate` moves with feature upgrades, and Windows 11 calls itself Windows 10 |

## 269 individual artifacts in 62 families { #individual-artifacts }

Each entry below is a distinct file type, registry artifact or database record set. BAM and DAM count separately. The ESE and SQLite versions of Windows Search share one family. Copies, rotated logs, recovery files, disk images and detection rules do not add to the count.

<div class="artifact-inventory" markdown>

| Command | Count | Artifacts |
|---|---:|---|
--8<-- "artifact-inventory.md"

</div>

## Collection types

| Evidence source | Juntei command | Most useful for | Important limitation |
|---|---|---|---|
| VHDX disk images | `mount`, `auto-parse --vhdx` | NTFS → CSV / JSON / JSONL | `auto-parse`: Linux/macOS/Windows, temporary files; `mount`: Linux/FUSE. Of the named NTFS streams, `auto-parse` extracts only the directory indexes (`$I30`); alternate data streams such as `Zone.Identifier` are not extracted |
| E01 / Ex01 disk images | `mount`, `auto-parse --e01` | NTFS → CSV / JSON / JSONL | `auto-parse`: Linux/macOS/Windows, temporary files; `mount`: Linux/FUSE. Of the named NTFS streams, `auto-parse` extracts only the directory indexes (`$I30`); alternate data streams such as `Zone.Identifier` are not extracted |

Juntei accepts a single artifact with `-f` or searches a collection recursively with `-d`.
Directory mode is designed for common triage layouts where each host contains paths such as
`C/Windows/System32/config/SYSTEM` or `C/Users/alice/NTUSER.DAT`.

See [Collecting Evidence](../getting-started/collection.md) before analyzing copied registry or ESE
databases: related transaction logs can be essential to reconstructing the state Windows saw.
