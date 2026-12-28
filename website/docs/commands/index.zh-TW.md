# 命令清單 { #command-list }

個別的剖析器依其來源類型分組。執行 `juntei --help`、
`juntei <SOURCE> --help` 或 `juntei <SOURCE> <ARTIFACT> --help` 來瀏覽它們：

```bash
juntei parse-ntfs --help
juntei parse-registry amcache --help
juntei parse-file prefetch -d evidence/ -o prefetch.csv
```

對於包含多台電腦的 Windows 證據收集資料，請使用
[`juntei auto-parse -d <EVIDENCE> -o <OUTPUT>`](auto-parse.md)。它會呼叫相同的分組命令，
並依電腦與調查類別整理結果與記錄。

若要建立橫跨各個已剖析跡證的時間軸，請使用 [`juntei super-timeline -d <PARSED> -o SuperTimeline.csv`](super-timeline.md)。它會展開各時間戳記，並標示其代表的意義。輸出預設不排序；加上 `--sort` 即可依時間排序並合併重複項。`auto-parse -j` 仍會繼續保留原生記錄。

## [磁碟映像檔](mount.md) { #disk-images }

| 命令 | 輸入 | 詳細指南 |
|---|---|---|
| `mount` | VHDX / E01 / Ex01 磁碟映像檔 | [掛載磁碟映像](mount.md) |

## [ESE 命令](user-activity.md) { #ese-commands }

| 命令 | 輸入跡證 | 詳細指南 |
|---|---|---|
| `parse-ese bits` | ESE `qmgr.db`（Windows 10 及更新版本） | [BITS 工作](../artifacts/bits.md) |
| `parse-ese certlog` | `Windows\System32\CertLog` 中的 ESE `<CA name>.edb` | [AD CS 憑證授權單位資料庫](../artifacts/certlog.md) |
| `parse-ese ntds` | ESE `ntds.dit`（網域控制站的 Active Directory 資料庫） | [Active Directory 帳戶](../artifacts/ntds.md) |
| `parse-ese srum` | ESE `SRUDB.dat` | [SRUM](../artifacts/srum.md) |
| `parse-ese ual` | ESE `Current.mdb`、`{GUID}.mdb`、`SystemIdentity.mdb` | [使用者存取記錄 (UAL)](../artifacts/ual.md) |
| `parse-ese webcache` | ESE `WebCacheV01.dat` | [Internet Explorer 與舊版 Edge](../artifacts/webcache.md) |
| `parse-ese windows-search` | ESE `Windows.edb`（Windows 7 至 Windows 11 21H2） | [Windows Search 索引](../artifacts/windows-search.md) |

`parse-ese` 命令會在記憶體中重播 dirty 資料庫旁的交易記錄檔。`juntei ese-recover -f <FILE> -o <FILE>` 會寫出 dirty 資料庫的已復原副本，供其他工具使用。請參閱 [ESE 交易記錄重播](ese-recover.md)。

## [檔案命令](execution.md) { #file-commands }

| 命令 | 輸入跡證 | 詳細指南 |
|---|---|---|
| `parse-file clr-usage-logs` | `CLR_v4.0*\UsageLogs\<program>.log` | [.NET CLR 使用記錄檔](../artifacts/clr-usage-logs.md) |
| `parse-file cryptnet-url-cache` | `CryptnetUrlCache\MetaData` 與 `Content` | [CryptnetUrlCache](../artifacts/cryptnet-url-cache.md) |
| `parse-file defender-history` | `DetectionHistory\<nn>\<GUID>` | [Defender 偵測歷程記錄](../artifacts/defender-history.md) |
| `parse-file defender-logs` | `MPLog-*.log`、`MPDetection-*.log` | [Defender 防護記錄檔](../artifacts/defender-logs.md) |
| `parse-file defender-quarantine` | Defender 隔離資料樹狀結構或項目 | [Defender 隔離資料](../artifacts/defender-quarantine.md) |
| `parse-file firewall` | `pfirewall.log`、`pfirewall.log.old` 與其他路徑上的記錄檔 | [Windows 防火牆記錄檔](../artifacts/firewall.md) |
| `parse-file group-policy` | `Registry.pol`、`GPT.ini`、`GptTmpl.inf`、`scripts.ini`、`psscripts.ini`、XML | [群組原則檔案](../artifacts/group-policy.md#files) |
| `parse-file iis` | IIS W3C / HTTPERR | [IIS W3C 與 HTTPERR 記錄檔](execution.md#parse-file-iis) |
| `parse-file jump-lists` | `*.automaticDestinations-ms`、`*.customDestinations-ms` | [Jump Lists](../artifacts/jump-lists.md) |
| `parse-file lnk` | `*.lnk` | [LNK 捷徑](../artifacts/lnk.md) |
| `parse-file notepad-tabs` | 記事本的 `TabState` 與 `WindowState` 檔案 | [記事本索引標籤](../artifacts/notepad-tabs.md) |
| `parse-file outlook` | `*.pst`、`*.ost`、`*.msg`、`*.oft` | [Outlook](../artifacts/outlook.md) |
| `parse-file powershell-history` | `PSReadLine\*_history.txt` | [PowerShell 歷程記錄](../artifacts/powershell-history.md) |
| `parse-file powershell-transcript` | `PowerShell_transcript.*.txt` | [PowerShell 文字記錄](../artifacts/powershell-transcripts.md) |
| `parse-file pca` | `PcaAppLaunchDic.txt`、`PcaGeneralDb*.txt` | [程式相容性助理記錄檔](../artifacts/pca.md) |
| `parse-file prefetch` | `*.pf` | [Prefetch](../artifacts/prefetch.md) |
| `parse-file rdp-cache` | `Cache????.bin`、`bcache*.bmc` | [RDP 點陣圖快取](../artifacts/rdp-cache.md) |
| `parse-file recycle-bin` | `$Recycle.Bin\<SID>\$I*` | [資源回收筒](../artifacts/recycle-bin.md) |
| `parse-file remote-access` | `connection_trace.txt`、`file_transfer_trace.txt`、`*.trace`、`Connections_incoming.txt`、`Connections.txt`、`TeamViewer*_Logfile.log`、`SPLog.txt`、`FTCLog.txt`、RustDesk 記錄檔、Atera 的 `log.txt`、ScreenConnect 的 `user.config` | [遠端存取工具記錄檔](../artifacts/remote-access-logs.md) |
| `parse-file scheduled-tasks` | `Windows\System32\Tasks\...`、`Windows\Tasks\*.job`、匯出的工作 XML | [排程工作檔案](../artifacts/scheduled-tasks.md) |
| `parse-file shell-history` | `.bash_history`、`.sh_history`、`.zsh_history`、`.zhistory`、`fish_history`、`.python_history`、`.node_repl_history` | [Unix Shell 與 REPL 歷程記錄](../artifacts/shell-history.md) |
| `parse-file thumbcache` | `thumbcache_*.db`、`thumbcache_idx.db` | [縮圖快取](../artifacts/thumbcache.md) |
| `parse-file web-access-logs` | `access.log`、`access_log`、`localhost_access_log.*.txt`，以及輪替或 gzip 壓縮的副本 | [網頁存取記錄檔](../artifacts/web-access-logs.md) |
| `parse-file wmi-repository` | `OBJECTS.DATA`, `INDEX.BTR`, `MAPPING*.MAP` | [WMI 存放庫](../artifacts/wmi-repository.md) |

## [NTFS 命令](filesystem.md) { #ntfs-commands }

| 命令 | 輸入跡證 | 詳細指南 |
|---|---|---|
| `parse-ntfs boot` | `$Boot`，或 NTFS 磁碟區映像檔 | [開機磁區 ($Boot)](../artifacts/boot.md) |
| `parse-ntfs i30` | `$I30`（`$INDEX_ALLOCATION`），或磁碟映像檔 | [目錄索引 ($I30)](../artifacts/i30.md) |
| `parse-ntfs logfile` | NTFS `$LogFile` | [NTFS 交易記錄](../artifacts/logfile.md) |
| `parse-ntfs mft` | NTFS `$MFT` | [主檔案表](../artifacts/mft.md) |
| `parse-ntfs secure-sds` | `$Secure:$SDS`（`$Secure_$SDS`） | [安全性描述元 ($Secure:$SDS)](../artifacts/secure-sds.md) |
| `parse-ntfs usn-journal` | `$UsnJrnl:$J` | [USN 日誌](../artifacts/usn-journal.md) |

## [登錄命令](security-registry.md) { #registry-commands }

| 命令 | 輸入跡證 | 詳細指南 |
|---|---|---|
| `parse-registry amcache` | `Amcache.hve` | [Amcache](../artifacts/amcache.md) |
| `parse-registry networks` | `SOFTWARE`、`SYSTEM` | [網路](../artifacts/networks.md) |
| `parse-registry lsa-secrets` | `SECURITY` | [LSA 機密資訊](../artifacts/lsa-secrets.md) |
| `parse-registry bcd` | `BCD`（以及 `BCD-Template`） | [開機設定資料 (BCD)](../artifacts/bcd.md) |
| `parse-registry app-compat` | `SOFTWARE`、`NTUSER.DAT` | [應用程式相容性](../artifacts/appcompat.md) |
| `parse-registry auditpol` | `SECURITY` | [稽核原則](../artifacts/auditpol.md) |
| `parse-registry office` | `NTUSER.DAT` | [Microsoft Office](../artifacts/office.md) |
| `parse-registry feature-usage` | `NTUSER.DAT` | [FeatureUsage、RecentApps 與工作列釘選項目](../artifacts/featureusage.md) |
| `parse-registry group-policy` | `SOFTWARE`、`NTUSER.DAT` | [群組原則登錄狀態](../artifacts/group-policy.md#registry) |
| `parse-registry app-history` | `NTUSER.DAT` | [應用程式歷程](../artifacts/app-history.md) |
| `parse-registry mru` | `NTUSER.DAT` | [最近使用（MRU）清單](../artifacts/mru.md) |
| `parse-registry bam` | `SYSTEM`（搭配 `SAM`、`SOFTWARE` 以取得使用者名稱） | [BAM / DAM](../artifacts/bam.md) |
| `parse-registry muicache` | `UsrClass.dat` | [MuiCache](../artifacts/muicache.md) |
| `parse-registry installed-programs` | `SOFTWARE`、`NTUSER.DAT` | [已安裝程式](../artifacts/installed-programs.md) |
| `parse-registry open-save-mru` | `NTUSER.DAT` | [開啟與另存新檔對話方塊](../artifacts/opensavemru.md) |
| `parse-registry persistence` | `SOFTWARE`、`SYSTEM`、`NTUSER.DAT`、`UsrClass.dat` | [登錄自動啟動項目](../artifacts/persistence.md) |
| `parse-registry read` | 任何主要登錄區 | [登錄區](../artifacts/registry.md) |
| `parse-registry recent-docs` | `NTUSER.DAT` | [RecentDocs](../artifacts/recentdocs.md) |
| `parse-registry remote-access` | `NTUSER.DAT`（搭配 `SOFTWARE` 以取得使用者 SID） | [遠端存取（使用者端）](../artifacts/remote-access.md) |
| `parse-registry sam` | `SAM` | [SAM 本機帳戶](../artifacts/sam.md) |
| `parse-registry security-settings` | `SOFTWARE`、`SYSTEM`、`NTUSER.DAT` | [安全性設定](../artifacts/security-settings.md) |
| `parse-registry services` | `SYSTEM` | [Windows 服務](../artifacts/services.md) |
| `parse-registry shimcache` | `SYSTEM` 或匯出的 AppCompatCache 值 | [ShimCache](../artifacts/shimcache.md) |
| `parse-registry system-info` | 同一系統的 `SYSTEM`、`SOFTWARE`、`SAM`、`SECURITY` | [系統資訊](../artifacts/system-info.md) |
| `parse-registry taskcache` | `SOFTWARE` | [工作排程器快取](../artifacts/taskcache.md) |
| `parse-registry usb` | `SYSTEM`，搭配 `SOFTWARE` 與 `NTUSER.DAT` | [USB 裝置](../artifacts/usb.md) |
| `parse-registry user-assist` | `NTUSER.DAT` | [UserAssist](../artifacts/userassist.md) |
| `parse-registry shell-bags` | `UsrClass.dat`、`NTUSER.DAT` | [ShellBags](../artifacts/shellbags.md) |

## [SQLite 命令](sqlite.md) { #sqlite-commands }

| 命令 | 輸入跡證 | 詳細指南 |
|---|---|---|
| `parse-sqlite activities-cache` | `ActivitiesCache.db`（連同其 `-wal` 檔案） | [Windows 時間軸](../artifacts/activities-cache.md) |
| `parse-sqlite notifications` | `wpndatabase.db`（連同其 `-wal` 檔案） | [Windows 通知](../artifacts/notifications.md) |
| `parse-sqlite browser` | `History`、`Cookies`、`Web Data`、`places.sqlite`、`cookies.sqlite`、`formhistory.sqlite` | [網頁瀏覽器](../artifacts/browser.md) |
| `parse-sqlite capability-access` | `CapabilityAccessManager.db`、`CapabilityConsentStorage.db`（連同其 `-wal` 檔案） | [Capability Access Manager](../artifacts/capability-access.md) |
| `parse-sqlite event-transcript` | `EventTranscript.db`（連同其 `-wal` 檔案） | [診斷資料](../artifacts/event-transcript.md) |
| `parse-sqlite windows-search` | `Windows.db`、`Windows-gather.db`（Windows 11 22H2 及之後版本） | [Windows Search 索引](../artifacts/windows-search.md) |

## 來源類型與格式變更 { #source-types-and-format-changes }

分組描述的是 Juntei 目前支援的格式。`parse-registry amcache` 讀取的是 `Amcache.hve`；這並不表示
它支援 SQLite 格式的 Amcache 清查資料庫。各跡證剖析器 crate 保持獨立，因此可以個別新增對其他
儲存格式的支援。

先前扁平的剖析器名稱已被上方的「來源與跡證」路徑取代。既有的剖析器選項請放在跡證名稱之後。
`auto-parse` 與既有的登錄子命令則維持其名稱。

## [Persistence Hunter](persistence-hunter.md) { #persistence-hunter }

`juntei persistence-hunter` 會橫跨多種來源格式進行獵捕，因此它是頂層的分析命令。它以 131 項檢查、
允許／封鎖分類、承載資料中繼資料、涵蓋範圍與時間戳記關聯，補足 `parse-registry persistence`
所提供的完整設定清查。

## [群組原則分析](gpo-analysis.md) { #group-policy-analysis }

`juntei gpo-analysis -f <NTDS.DIT> -o <DIR>` 會從網域控制站的資料庫離線重建群組原則，並在有 SYSVOL 與已收集的電腦時一併使用：包括 GPO 及其變更、連結、權限與 WMI 篩選器、每個 GPO 套用的對象、其 SYSVOL 資料夾中的設定，以及每台電腦表示自己已套用的內容。

## [DPAPI](../artifacts/dpapi.md) { #dpapi }

`juntei parse-dpapi -d <DIR>` 會以單一命令一併讀取 DPAPI 主金鑰、CREDHIST、認證管理員檔案、保存庫、Wi-Fi 設定檔，以及 Chromium 瀏覽器 `Local State` 檔案中的金鑰，因為每個受保護的項目都需要它的主金鑰。沒有金鑰資料時，它會回報以明文儲存的內容，以及所收集的 `DPAPI_SYSTEM` 能開啟的內容；`--password`、`--ntlm-hash`、`--pvk`、`--master-key` 與 `--dpapi-system` 則能開啟其餘項目。只有指定 `--reveal` 時才會寫出機密資訊。

## [事件記錄擷取](carve-evtx.md) { #event-log-carving }

`juntei carve-evtx -f <FILE> -o <RESULTS>` 會從磁碟映像檔、未配置空間、分頁檔或記憶體映像檔中，還原記錄檔遭清除或刪除後仍殘留的事件記錄區塊，並為每個通道寫出一份 `.evtx` 記錄檔供 Hayabusa 使用。在 NTFS 磁碟映像檔上，它會排除使用中記錄檔的區塊，並從 `$MFT` 重建已刪除的記錄檔。

## [YARA 掃描](yara-scan.md) { #yara-scan }

`juntei yara-scan -d <EVIDENCE> -o <RESULTS>` 會以 YARA 規則掃描已收集的檔案，包括還原的隔離檔案與 `$MFT` 的常駐資料。預設會下載 YARA Forge Core 套件；`--ruleset extended` 或 `--ruleset full` 可選擇範圍更廣的套件，`--rules <FILE_OR_DIRECTORY>` 則以本機規則離線掃描。此掃描需明確啟用，且獨立於 `auto-parse`。

## 頂層用法 { #top-level-usage }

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

各來源頁面會重現命令用法並提供簡短的範例。跡證指南則說明證據、輸出欄位、限制與調查策略。
