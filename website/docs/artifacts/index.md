# Artifact Guide

[**295 individual artifacts in 72 families**](../overview/supported-evidence.md#individual-artifacts)

Windows preserves overlapping traces in the file system, registry, compatibility databases,
user-interface history, resource accounting, and security products. Juntei parses these sources,
but the investigator must still interpret what each source means.

## Choose an artifact by question

| Investigation question | Start here | Corroborate with |
|---|---|---|
| Which policy could have delivered a startup script to this computer? | [Group Policy registry state](group-policy.md#registry) | [Group Policy files](group-policy.md#files), [Prefetch](prefetch.md) |
| Which PowerShell command lines were saved? | [PowerShell History](powershell-history.md) | PowerShell event logs, process telemetry, Prefetch |
| What did a PowerShell session run, and what did it show? | [PowerShell Transcripts](powershell-transcripts.md) | [PowerShell History](powershell-history.md), PowerShell event logs, process telemetry |
| What was typed in Git Bash, a WSL distribution or the Python and Node.js prompts? | [Unix Shell and REPL History](shell-history.md) | [PowerShell History](powershell-history.md), process creation events, [Prefetch](prefetch.md), `$MFT` and USN Journal |
| Did this executable run? | [Prefetch](prefetch.md) | [ShimCache](shimcache.md), [SRUM](srum.md), event logs |
| When did a user last launch a program on Windows 11, and did it crash? | [Program Compatibility Assistant Logs](pca.md) | [Amcache](amcache.md), [Prefetch](prefetch.md), [BAM](bam.md) |
| Which .NET Framework programs ran as each account, and which libraries did they load? | [.NET CLR Usage Logs](clr-usage-logs.md) | [Prefetch](prefetch.md), [Amcache](amcache.md), process creation events, `$MFT` and USN Journal |
| Was this file ever present? | [Amcache](amcache.md), [$MFT](mft.md) | [USN Journal](usn-journal.md), [$I30](i30.md), [Windows Search Index](windows-search.md), ShimCache |
| Which files, e-mails and pages were on this computer, and what did a document say? | [Windows Search Index](windows-search.md) | [$MFT](mft.md), [USN Journal](usn-journal.md), [Outlook](outlook.md), [Web Browsers](browser.md) |
| What did the pictures, videos and documents a user browsed look like, even after they were deleted? | [Thumbnail Cache](thumbcache.md) | [Windows Search Index](windows-search.md), [Recycle Bin](recycle-bin.md), [$MFT](mft.md), [USN Journal](usn-journal.md) |
| When was a file created, renamed, or deleted? | [USN Journal](usn-journal.md) | [$MFT](mft.md), [$I30](i30.md), Defender quarantine |
| What did a user delete to the Recycle Bin, and when? | [Recycle Bin](recycle-bin.md) | [USN Journal](usn-journal.md), [$MFT](mft.md), [LNK](lnk.md), [Jump Lists](jump-lists.md) |
| What name or timestamp existed before a metadata change? | [$LogFile](logfile.md) | [$MFT](mft.md), [USN Journal](usn-journal.md), [$I30](i30.md) |
| Who owns a file, and who may change it? | [$Secure:$SDS](secure-sds.md) with [$MFT](mft.md) | [SAM](sam.md), Security event logs |
| Which volume was a shortcut's or Prefetch file's target on? | [$Boot](boot.md) | [LNK](lnk.md), [Prefetch](prefetch.md), [USB devices](usb.md) |
| What did a user open? | [Jump Lists](jump-lists.md), [LNK](lnk.md), [RecentDocs](recentdocs.md) | [Windows Timeline](activities-cache.md), SRUM, Prefetch |
| What was typed in Notepad and never saved, and which files were open in it? | [Notepad Tabs](notepad-tabs.md) | [Jump Lists](jump-lists.md), [LNK](lnk.md), [RecentDocs](recentdocs.md), `$MFT` and USN Journal |
| Which programs and files did a user open, and how long were the programs in use? | [Windows Timeline](activities-cache.md) | [Prefetch](prefetch.md), [UserAssist](userassist.md), [Jump Lists](jump-lists.md), [LNK](lnk.md) |
| Which programs used the camera, microphone or location, and when? | [Capability Access Manager](capability-access.md) | [Prefetch](prefetch.md), [Amcache](amcache.md), [BAM](bam.md), process creation events |
| What did Windows' diagnostic data record about the apps, devices and pages used? | [Diagnostic Data](event-transcript.md) | [Web Browsers](browser.md), [Windows Timeline](activities-cache.md), [SRUM](srum.md), event logs |
| Did a program transfer a large amount of data? | [SRUM](srum.md) | Firewall, proxy, DNS, packet or EDR telemetry |
| Which websites did a user visit, and what did they download? | [Web Browsers](browser.md), [Internet Explorer and Legacy Edge](webcache.md) | Proxy and DNS logs, `$MFT` and USN Journal, Defender, SRUM |
| Which connections did the firewall allow or block, from which addresses and to which ports? | [Windows Firewall Logs](firewall.md) | Security 5156 and 5157 events, [SRUM](srum.md), [Networks](networks.md), proxy, DNS and remote computers' logs |
| What did `certutil` or Windows download by URL, and is the file still in the cache? | [CryptnetUrlCache](cryptnet-url-cache.md) | [Prefetch](prefetch.md), process creation events, proxy and DNS logs, `$MFT` and USN Journal |
| What did a program queue for download or upload with BITS, and what runs when the job ends? | [BITS Jobs](bits.md) | BITS-Client event log, process creation events, [Prefetch](prefetch.md), `$MFT` and USN Journal, proxy logs |
| Who did a user exchange e-mail with, and what was attached? | [Outlook](outlook.md) | Mail server and gateway logs, `$MFT` and USN Journal, Defender, LNK and Jump Lists |
| Which apps showed notifications, and what did the messages, alerts and reminders say? | [Windows Notifications](notifications.md) | The apps' own data, [SRUM](srum.md), [Outlook](outlook.md), [Web Browsers](browser.md) |
| Which web requests reached IIS or were rejected by HTTP.sys? | [IIS W3C and HTTPERR logs](../commands/execution.md#parse-file-iis) | Web application logs and process creation events |
| Which requests reached an Apache, Nginx or Tomcat server, and did any look like an attack? | [Web Access Logs](web-access-logs.md) | Web application logs, files in the web root (`$MFT` and USN Journal), process creation events |
| Which clients and accounts used this server, and on which days? | [User Access Logging (UAL)](ual.md) | Security event logs, SMB and RDP logs, firewall logs |
| Who connected with AnyDesk, TeamViewer, Splashtop, RustDesk, Atera or ScreenConnect, from where, and what did they transfer or run? | [Remote Access Tool Logs](remote-access-logs.md) | Service creation and logon events, [Prefetch](prefetch.md), [Amcache](amcache.md), firewall and proxy logs |
| What did a user see on the computers they reached with Remote Desktop? | [RDP Bitmap Cache](rdp-cache.md) | [Remote Access (User Side)](remote-access.md), [Jump Lists](jump-lists.md), the remote computers' logon events and [UAL](ual.md) |
| Which domain accounts were created, deleted or added to privileged groups, and which may delegate? | [Active Directory Accounts](ntds.md) | Domain controllers' Security event logs (4720, 4726, 4728, 4732, 4756), [Group Policy in Active Directory](group-policy-ad.md) |
| Did a GPO push tasks, scripts or administrators to many computers, and to which? | [Group Policy in Active Directory](group-policy-ad.md) | The computers' Group Policy event logs, [Task Scheduler Cache](taskcache.md), [Services](services.md), [SAM](sam.md) |
| Was persistence configured? | [Services](services.md), [TaskCache](taskcache.md), [Registry](registry.md) | Event logs, Prefetch, `$MFT` |
| Which scheduled tasks are registered, what do they run, as which account and when do they start? When did a `.job` task last run? | [Scheduled Task Files](scheduled-tasks.md) | [TaskCache](taskcache.md), Task Scheduler and Security event logs, [Prefetch](prefetch.md) |
| Which event would trigger a stored command or script, and what would it run? | [WMI Repository](wmi-repository.md) | WMI-Activity, Sysmon 19–21, Security 4688 |
| What did Defender detect, and what did it do about it? | [Defender Detection History](defender-history.md) | [Defender Quarantine](defender-quarantine.md), event logs |
| Which programs did Defender scan, and which command lines and files did it report? | [Defender Protection Logs](defender-logs.md) | [Defender Detection History](defender-history.md), [Prefetch](prefetch.md), event logs |
| What did Defender remove? | [Defender Quarantine](defender-quarantine.md) | Event logs, `$MFT`, USN Journal |
| Were local accounts added or changed? | [SAM](sam.md) | Security event logs and registry transaction history |
| Which credentials did a user save for which servers and sites, and which Wi-Fi networks did the computer know? | [DPAPI Credentials and Keys](dpapi.md) | Logon events (4624 and 4648 with explicit credentials), [Remote Access (User Side)](remote-access.md), [Networks](networks.md), [LSA Secrets](lsa-secrets.md) |
| Who got a certificate from the CA, and for which identity? Can it log on as someone else? | [AD CS Certification Authority Database](certlog.md) | Domain controllers' Security logs (event 4768 with certificate fields), CA audit events, [UAL](ual.md) |

## Read warnings before fields

Every artifact page follows the same sequence:

1. **What it is** and what questions it can answer.
2. **Where to find it** and how collection affects it.
3. **What it proves—and does not prove.**
4. **How to parse it** with Juntei.
5. **How to read every output field.**
6. **How to correlate it** with independent evidence.
7. **Further Details** for low-level research.

!!! danger "Do not treat unusual records as proof of maliciousness"
    Juntei parses evidence for an analyst to interpret. Persistence Hunter checks remain available, but a configured startup entry can also be legitimate administration. Correlate observations with context and independent evidence before deciding they are malicious.
