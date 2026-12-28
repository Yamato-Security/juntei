| [`gpo-analysis`](../artifacts/group-policy-ad.md) | 3 | `groupPolicyContainer`, `gPLink`, `msWMI-Som` |
| [`parse-dpapi`](../artifacts/dpapi.md) | 8 | `Protect\<SID>\<GUID>`, `Preferred`, `CREDHIST`, `Credentials`, `Policy.vpol`, `*.vcrd`, `Wlansvc\Profiles`, `Local State` |
| [`parse-ese bits`](../artifacts/bits.md) | 1 | `qmgr.db` |
| [`parse-ese certlog`](../artifacts/certlog.md) | 2 | `Requests + Certificates + RequestAttributes + CertificateExtensions`, `CRLs` |
| [`parse-ese ntds`](../artifacts/ntds.md) | 1 | `datatable principals + link_table memberships` |
| [`parse-ese srum`](../artifacts/srum.md) | 14 | `AppResourceUseInfo`, `AppTimelineProvider`, `EnergyEstimation`, `EnergyUsage`, `NetworkBytes`, `NetworkConnections`, `NetworkUsages`, `ProcessorTime`, `PushNotifications`, `SizeInBytes`, `SruDbIdMapTable`, `TaggedEnergy`, `TotalUsed`, `vfuprov` |
| [`parse-ese ual`](../artifacts/ual.md) | 7 | `CLIENTS`, `ROLE_ACCESS`, `DNS`, `VIRTUALMACHINES`, `SYSTEM_IDENTITY`, `CHAINED_DATABASES`, `ROLE_IDS` |
| [`parse-ese webcache`](../artifacts/webcache.md) | 5 | `WebCache History`, `WebCache Downloads`, `WebCache Cookies`, `WebCache Entries`, `WebCache Containers` |
| [`parse-ese windows-search`](../artifacts/windows-search.md)<br>[`parse-sqlite windows-search`](../artifacts/windows-search.md) | 2 | `SystemIndex_PropertyStore`, `SystemIndex_Gthr + SystemIndex_GthrPth` |
| [`parse-file clr-usage-logs`](../artifacts/clr-usage-logs.md) | 1 | `CLR_v4.0*\UsageLogs\*.log` |
| [`parse-file cryptnet-url-cache`](../artifacts/cryptnet-url-cache.md) | 2 | `CryptnetUrlCache\MetaData`, `CryptnetUrlCache\Content` |
| [`parse-file defender-history`](../artifacts/defender-history.md) | 1 | `DetectionHistory` |
| [`parse-file defender-logs`](../artifacts/defender-logs.md) | 2 | `MPLog-*.log`, `MPDetection-*.log` |
| [`parse-file defender-quarantine`](../artifacts/defender-quarantine.md) | 3 | `Quarantine\Entries`, `Quarantine\Resources`, `Quarantine\ResourceData` |
| [`parse-file firewall`](../artifacts/firewall.md) | 1 | `pfirewall.log` |
| [`parse-file group-policy`](../artifacts/group-policy.md#files) | 8 | `GPT.ini`, `Registry.pol`, `GptTmpl.inf`, `scripts.ini`, `psscripts.ini`, `GPO.cmt`, `comment.cmtx`, `Preferences\*.xml` |
| [`parse-file iis`](../commands/execution.md#parse-file-iis) | 2 | `IIS W3C`, `HTTPERR` |
| [`parse-file jump-lists`](../artifacts/jump-lists.md) | 2 | `*.automaticDestinations-ms`, `*.customDestinations-ms` |
| [`parse-file lnk`](../artifacts/lnk.md) | 1 | `*.lnk` |
| [`parse-file notepad-tabs`](../artifacts/notepad-tabs.md) | 2 | `TabState`, `WindowState` |
| [`parse-file outlook`](../artifacts/outlook.md) | 4 | `PST`, `OST`, `MSG`, `OFT` |
| [`parse-file pca`](../artifacts/pca.md) | 2 | `PcaAppLaunchDic.txt`, `PcaGeneralDb*.txt` |
| [`parse-file powershell-history`](../artifacts/powershell-history.md) | 1 | `PSReadLine\*_history.txt` |
| [`parse-file powershell-transcript`](../artifacts/powershell-transcripts.md) | 1 | `PowerShell_transcript.*.txt` |
| [`parse-file prefetch`](../artifacts/prefetch.md) | 1 | `*.pf` |
| [`parse-file rdp-cache`](../artifacts/rdp-cache.md) | 1 | `Cache????.bin / bcache*.bmc` |
| [`parse-file recycle-bin`](../artifacts/recycle-bin.md) | 1 | `$Recycle.Bin\$I*` |
| [`parse-file remote-access`](../artifacts/remote-access-logs.md) | 11 | `AnyDesk connection_trace.txt`, `AnyDesk file_transfer_trace.txt`, `AnyDesk *.trace`, `TeamViewer Connections_incoming.txt`, `TeamViewer Connections.txt`, `TeamViewer*_Logfile.log`, `Splashtop SPLog.txt`, `Splashtop FTCLog.txt`, `RustDesk`, `Atera log.txt`, `ScreenConnect user.config` |
| [`parse-file scheduled-tasks`](../artifacts/scheduled-tasks.md) | 2 | `Task Scheduler 2.0 XML`, `Task Scheduler 1.0 (*.job)` |
| [`parse-file shell-history`](../artifacts/shell-history.md) | 6 | `.bash_history`, `.sh_history`, `.zsh_history / .zhistory`, `fish_history`, `.python_history`, `.node_repl_history` |
| [`parse-file thumbcache`](../artifacts/thumbcache.md) | 2 | `thumbcache_*.db`, `thumbcache_idx.db` |
| [`parse-file web-access-logs`](../artifacts/web-access-logs.md) | 3 | `Apache httpd access log`, `Nginx access log`, `Tomcat AccessLogValve log` |
| [`parse-file wmi-repository`](../artifacts/wmi-repository.md) | 1 | `OBJECTS.DATA + INDEX.BTR + MAPPING*.MAP` |
| [`parse-ntfs boot`](../artifacts/boot.md) | 1 | `$Boot` |
| [`parse-ntfs i30`](../artifacts/i30.md) | 1 | `$I30` |
| [`parse-ntfs logfile`](../artifacts/logfile.md) | 1 | `$LogFile` |
| [`parse-ntfs mft`](../artifacts/mft.md) | 1 | `$MFT` |
| [`parse-ntfs secure-sds`](../artifacts/secure-sds.md) | 1 | `$Secure:$SDS` |
| [`parse-ntfs usn-journal`](../artifacts/usn-journal.md) | 1 | `$UsnJrnl:$J` |
| [`parse-registry amcache`](../artifacts/amcache.md) | 2 | `InventoryApplicationFile / Root\File`, `InventoryDevicePnp` |
| [`parse-registry app-compat`](../artifacts/appcompat.md) | 7 | `AppCompatFlags\Layers`, `Compatibility Assistant\Store`, `Compatibility Assistant\Persisted`, `CIT\Module`, `CIT\System`, `InstalledSDB`, `Custom SDB` |
| [`parse-registry app-history`](../artifacts/app-history.md) | 19 | `Sysinternals\<tool>\EulaAccepted`, `WinRAR\ArcHistory`, `WinRAR\DialogEditHistory\ArcName`, `WinRAR\DialogEditHistory\ExtrPath`, `7-Zip\Compression\ArcHistory`, `7-Zip\Extraction\PathHistory`, `7-Zip\FM\FolderHistory`, `7-Zip\FM\CopyHistory`, `7-Zip\FM\PanelPath*`, `WinZip\filemenu`, `WinZip\extract`, `WinZip\mru\archives`, `OneDrive\Accounts`, `OneDrive\Accounts\*\ScopeIdToMountPointPathCache`, `OneDrive\Accounts\*\Tenants`, `Acrobat / Reader\cRecentFiles`, `Acrobat / Reader\cRecentFolders`, `TeamViewer`, `CCleaner` |
| [`parse-registry auditpol`](../artifacts/auditpol.md) | 1 | `PolAdtEv` |
| [`parse-registry bam`](../artifacts/bam.md) | 2 | `BAM`, `DAM` |
| [`parse-registry bcd`](../artifacts/bcd.md) | 1 | `BCD` |
| [`parse-registry feature-usage`](../artifacts/featureusage.md) | 4 | `FeatureUsage`, `RecentApps`, `Taskband`, `ProgramsCache` |
| [`parse-registry group-policy`](../artifacts/group-policy.md#registry) | 10 | `GPLink-List`, `GPO-List`, `Extension-List`, `Scripts`, `ProcessingState`, `DataStore`, `History`, `Shadow`, `Status`, `GroupMembership` |
| [`parse-registry installed-programs`](../artifacts/installed-programs.md) | 5 | `Uninstall`, `Installer\Products`, `App Paths`, `AppxAllUserStore`, `Lxss` |
| [`parse-registry lsa-secrets`](../artifacts/lsa-secrets.md) | 2 | `Policy\Secrets`, `SECURITY\Cache` |
| [`parse-registry mru`](../artifacts/mru.md) | 6 | `RunMRU`, `TypedPaths`, `WordWheelQuery`, `TypedURLs`, `Paint\Recent File List`, `Wordpad\Recent File List` |
| [`parse-registry muicache`](../artifacts/muicache.md) | 1 | `MuiCache` |
| [`parse-registry networks`](../artifacts/networks.md) | 7 | `NetworkList\Profiles`, `NetworkList\Signatures`, `NetworkCards`, `Tcpip\Parameters\Interfaces`, `LanmanServer\Shares`, `PortProxy`, `PersistentRoutes` |
| [`parse-registry office`](../artifacts/office.md) | 5 | `File MRU`, `Place MRU`, `TrustRecords`, `Trusted Locations`, `Office Security` |
| [`parse-registry open-save-mru`](../artifacts/opensavemru.md) | 5 | `OpenSavePidlMRU`, `LastVisitedPidlMRU`, `LastVisitedPidlMRULegacy`, `CIDSizeMRU`, `FirstFolder` |
| [`parse-registry persistence`](../artifacts/persistence.md) | 31 | `Run`, `RunOnce`, `RunOnceEx`, `Policies\Explorer\Run`, `StartupApproved\StartupFolder`, `Winlogon`, `Windows\Load + Run`, `AppInit_DLLs`, `AppCertDlls`, `Image File Execution Options`, `SilentProcessExit`, `BootExecute`, `KnownDLLs`, `PendingFileRenameOperations`, `.NET Profiler`, `UserInitMprLogonScript`, `LSA Authentication Packages`, `LSA Security Packages`, `LSA Notification Packages`, `SecurityProviders`, `Print Monitors`, `Print Processors`, `Print Providers`, `Netsh Helpers`, `W32Time\TimeProviders`, `Active Setup`, `Command Processor\AutoRun`, `SCRNSAVE.EXE`, `AppX Debugger`, `COM CLSID`, `shell\open\command` |
| [`parse-registry read`](../artifacts/registry.md) | 1 | `REGF (NK/VK)` |
| [`parse-registry recent-docs`](../artifacts/recentdocs.md) | 1 | `RecentDocs` |
| [`parse-registry remote-access`](../artifacts/remote-access.md) | 11 | `Terminal Server Client\Default`, `Terminal Server Client\Servers`, `Terminal Server Client\LocalDevices`, `PuTTY\Sessions`, `PuTTY\Jumplist`, `PuTTY\SshHostKeys`, `WinSCP\Sessions`, `WinSCP\SshHostKeys`, `Network\<drive>`, `Map Network Drive MRU`, `MountPoints2 (UNC)` |
| [`parse-registry sam`](../artifacts/sam.md) | 1 | `SAM\Domains\Account\Users` |
| [`parse-registry security-settings`](../artifacts/security-settings.md) | 18 | `Defender`, `Defender\Exclusions`, `UAC`, `Terminal Services`, `Windows Firewall`, `PowerShell ExecutionPolicy`, `ScriptBlockLogging`, `ModuleLogging`, `Transcription`, `AMSI\Providers`, `SystemRestore`, `WINEVT\Channels`, `WDigest`, `LSA`, `LanmanServer\Parameters`, `Control\FileSystem`, `Services\EventLog`, `Windows Script\Settings` |
| [`parse-registry services`](../artifacts/services.md) | 1 | `Services` |
| [`parse-registry shell-bags`](../artifacts/shellbags.md) | 1 | `BagMRU` |
| [`parse-registry shimcache`](../artifacts/shimcache.md) | 1 | `AppCompatCache` |
| [`parse-registry system-info`](../artifacts/system-info.md) | 13 | `ComputerName`, `Tcpip\Parameters`, `TimeZoneInformation`, `ShutdownTime`, `Session Manager\Environment`, `Nls\CodePage`, `Setup\Source OS`, `Windows NT\CurrentVersion`, `ProfileList`, `LogonUI`, `Policy\PolAcDm*`, `Policy\PolPrDm*`, `Policy\PolDn*` |
| [`parse-registry taskcache`](../artifacts/taskcache.md) | 1 | `TaskCache` |
| [`parse-registry usb`](../artifacts/usb.md) | 7 | `Enum\USBSTOR`, `Enum\USB`, `Enum\SWD\WPDBUSENUM`, `MountedDevices`, `Windows Portable Devices\Devices`, `EMDMgmt`, `MountPoints2 (USB)` |
| [`parse-registry user-assist`](../artifacts/userassist.md) | 1 | `UserAssist` |
| [`parse-sqlite activities-cache`](../artifacts/activities-cache.md) | 3 | `Activity`, `ActivityOperation`, `Activity_PackageId` |
| [`parse-sqlite browser`](../artifacts/browser.md) | 8 | `Chromium History (visits)`, `Chromium History (downloads)`, `Chromium Cookies`, `Chromium Web Data (autofill)`, `Firefox places.sqlite (moz_historyvisits)`, `Firefox places.sqlite (moz_annos)`, `Firefox cookies.sqlite`, `Firefox formhistory.sqlite` |
| [`parse-sqlite capability-access`](../artifacts/capability-access.md) | 4 | `NonPackagedUsageHistory + PackagedUsageHistory`, `NonPackagedGlobalPromptHistory + PackagedGlobalPromptHistory`, `NonPackagedIdentityRelationship`, `CapabilityConsentStorage.db` |
| [`parse-sqlite event-transcript`](../artifacts/event-transcript.md) | 1 | `events_persisted` |
| [`parse-sqlite notifications`](../artifacts/notifications.md) | 4 | `Notification`, `NotificationHandler`, `WNSPushChannel`, `TimedNotification` |
