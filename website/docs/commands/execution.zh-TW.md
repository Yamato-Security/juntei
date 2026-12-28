# 檔案命令 { #file-commands }

`parse-file` 處理特定跡證的檔案：Prefetch、捷徑、Jump Lists、.NET Framework 的使用記錄檔、CryptoAPI 的 URL 快取、Defender 偵測歷程記錄、記錄檔與隔離資料、Windows 防火牆記錄檔、Windows 11 記事本保存的索引標籤、PowerShell 歷程記錄與文字記錄、
Outlook 的 PST、OST、MSG 與 OFT 檔案、資源回收筒的索引檔案、工作排程器的工作檔案、AnyDesk、TeamViewer、Splashtop、RustDesk、Atera 與 ScreenConnect 的記錄檔、IIS、Apache、Nginx 與 Tomcat 的存取記錄檔、Unix shell 與 Python、Node.js 提示字元的歷程記錄，以及檔案總管的縮圖快取。自動 Jump Lists 使用複合檔案容器；自訂 Jump Lists 則使用不同的
二進位配置。兩者都屬於同一個跡證命令。

Windows 11 22H2+ · [程式相容性助理記錄檔](../artifacts/pca.md) · `PcaAppLaunchDic.txt` · `PcaGeneralDb*.txt`

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file <COMMAND> [OPTIONS]

Commands:
  clr-usage-logs         Parse the .NET Framework's assembly usage logs (CLR_v4.0\UsageLogs\<program>.log)
  cryptnet-url-cache     Parse CryptoAPI's URL cache (certutil -urlcache downloads, CRLs and OCSP responses)
  defender-history       Parse Defender detection history
  defender-logs          Parse Defender MPLog and MPDetection logs
  defender-quarantine    Parse Defender quarantine
  firewall               Parse Windows Firewall logs (pfirewall.log and pfirewall.log.old)
  group-policy           Read cached, local and SYSVOL Group Policy files
  help                   Print this message or the help of the given subcommand(s)
  iis                    Parse IIS W3C and HTTPERR logs and optionally evaluate Sigma rules
  jump-lists             Parse Jump Lists
  lnk                    Parse shortcuts
  notepad-tabs           Parse Windows 11 Notepad's saved tabs and windows (TabState and WindowState)
  outlook                Parse Outlook PST, OST, MSG and OFT files
  pca                    Parse Windows 11 Program Compatibility Assistant logs
  powershell-history     Parse PowerShell command history (PSReadLine)
  powershell-transcript  Parse PowerShell transcripts (Start-Transcript and transcription policy)
  prefetch               Parse Prefetch files
  rdp-cache              Parse RDP bitmap caches (Cache????.bin and bcache*.bmc) and save their screen tiles as images
  recycle-bin            Parse Recycle Bin index files ($I files)
  remote-access          Parse AnyDesk, TeamViewer, Splashtop, RustDesk, Atera and ScreenConnect logs
  scheduled-tasks        Parse scheduled task definitions (Windows\System32\Tasks XML, Windows\Tasks .job files and exports)
  shell-history          Parse Unix shell, Python and Node.js command histories (Git Bash and WSL)
  thumbcache             Parse Windows thumbnail caches (thumbcache_*.db) and save their images
  web-access-logs        Parse Apache, Nginx and Tomcat access logs and optionally evaluate Sigma rules
  wmi-repository         Inventory WMI repository classes, instances and permanent event subscriptions

Options:
  -h, --help  Print help
```

## `parse-file clr-usage-logs` { #parse-file-clr-usage-logs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file clr-usage-logs <INPUT> [OPTIONS]

Read the logs the .NET Framework 4 runtime writes for Auto NGen: UsageLogs\<program>.log in the
CLR_v4.0, CLR_v4.0_32 and CLR_v4.0_ARM64 folders of each profile's AppData\Local\Microsoft. One row
per log, with the program it is named after, the user from the profile path and the GAC assemblies
and native images the program loaded. The logs hold no times.

Input:
  -d, --directory <DIR>  Directory to search recursively for CLR usage logs (.log files in Microsoft\CLR_*\UsageLogs folders)
  -f, --file <FILE>      File path to one CLR usage log

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file clr-usage-logs -d evidence/ -o clr-usage-logs.csv
juntei parse-file clr-usage-logs -f Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/powershell.exe.log -t json
```

每個記錄檔輸出一筆記錄，包含記錄檔名稱所指的程式、從設定檔路徑取得的使用者、執行階段的架構，以及取自各行的
繫結內容、GAC 組件與原生映像。記錄檔中沒有時間，請改看檔案的 `$MFT` 時間。摘要會列出使用者與程式。請參閱
[.NET CLR 使用記錄檔](../artifacts/clr-usage-logs.md)。

## `parse-file cryptnet-url-cache` { #parse-file-cryptnet-url-cache }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file cryptnet-url-cache <INPUT> [OPTIONS]

Read the MetaData and Content files of each CryptnetUrlCache folder: the URL, last sync time and HTTP
response details of everything CryptoAPI and certutil -urlcache downloaded, with the content's hashes.

Input:
  -d, --directory <DIR>  Directory to search recursively for CryptnetUrlCache folders
  -f, --file <FILE>      File path to one MetaData file (its Content file is read from ..\Content)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file cryptnet-url-cache -d evidence/ -o cryptnet-url-cache.csv
juntei parse-file cryptnet-url-cache -f CryptnetUrlCache/MetaData/42144B09D3FB4C625C8B9515846C4CD0 -t jsonl
```

每個快取項目輸出一筆記錄，包含 URL、其最後同步時間（UTC）、伺服器的回應詳細資料，以及內容的種類與雜湊。
摘要會列出不是憑證資料的下載，例如以 `certutil -urlcache` 擷取的檔案。請參閱
[CryptnetUrlCache](../artifacts/cryptnet-url-cache.md)。

## `parse-file defender-history` { #parse-file-defender-history }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file defender-history <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for detection history files (Scans\History\Service\DetectionHistory\<nn>\<GUID>)
  -f, --file <FILE>      File path to one detection history file (DetectionHistory\<nn>\<GUID>)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file defender-history -d evidence/ -o defender-history.csv
juntei parse-file defender-history -f DetectionHistory/02/6AFE33A0-19BA-4FFF-892F-B700539D7D63 -t jsonl
```

每次偵測的每個資源各輸出一筆記錄，包括 Defender 從未隔離的威脅。請參閱
[Defender 偵測歷程記錄](../artifacts/defender-history.md)。

## `parse-file defender-logs` { #parse-file-defender-logs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file defender-logs <INPUT> [OPTIONS]

Read the protection logs (MPLog-*.log) and detection logs (MPDetection-*.log) in
ProgramData\Microsoft\Windows Defender\Support.

Input:
  -d, --directory <DIR>  Directory to search recursively for Defender logs (MPLog-*.log and MPDetection-*.log)
  -f, --file <FILE>      File path to one Defender log (MPLog-*.log or MPDetection-*.log)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file defender-logs -d evidence/ -o defender-logs.csv
juntei parse-file defender-logs -f MPLog-20220310-113238.log -t jsonl
```

Defender 的防護記錄檔與偵測記錄檔所寫入的每個項目各輸出一筆記錄：掃描的程式、偵測及其處置、命令列、附帶雜湊值的雲端查詢、遭封鎖的檔案、
行為監控、排除項目，以及服務的啟動與版本。請參閱
[Defender 防護記錄檔](../artifacts/defender-logs.md)。

## `parse-file defender-quarantine` { #parse-file-defender-quarantine }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file defender-quarantine <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Defender quarantine folders (a volume, a Quarantine folder, a collection of hosts)
  -f, --file <FILE>      File path to one quarantine entry (Quarantine\Entries\{GUID})

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
      --extract <DIR>       Write quarantined files (likely malware, never run) with a .quarantined extension
  -C, --clobber             Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file defender-quarantine -d evidence/ -o quarantine.csv
juntei parse-file defender-quarantine -d evidence/ -o quarantine.csv --extract isolated-output/
```

擷取時會保留二進位的安全性資料流，並另外建立可讀的 `.security_descriptor.txt` 報告，內含
擁有者、權限與 SDDL。請參閱 [Defender 隔離資料](../artifacts/defender-quarantine.md)。

## `parse-file firewall` { #parse-file-firewall }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file firewall <INPUT> [OPTIONS]

Read Windows Firewall's text logs: pfirewall.log and pfirewall.log.old in
Windows\System32\LogFiles\Firewall, or a log at another path. One row per allowed connection,
dropped packet or lost-events line, each read by the log's #Fields header. Times stay as written, in
the computer's local time.

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows Firewall logs (pfirewall.log, pfirewall.log.old and .log or .old files with the firewall's header)
  -f, --file <FILE>      File path to one Windows Firewall log

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file firewall -d evidence/ -o firewall.csv
juntei parse-file firewall -f Windows/System32/LogFiles/Firewall/pfirewall.log -t jsonl
```

記錄檔的每一行輸出一筆記錄：防火牆允許的每個連線、丟棄的每個封包，以及每個事件遺失行，皆依記錄檔本身的 `#Fields` 標頭讀取，時間則以電腦本機時間保留原樣。摘要會列出被丟棄封包的來源，以及依本機連接埠分組的已允許傳入連線。請參閱 [Windows 防火牆記錄檔](../artifacts/firewall.md)。

## `parse-file group-policy` { #parse-file-group-policy }

[群組原則檔案](../artifacts/group-policy.md#files) — 本機原則、快取範本、登錄設定、安全性範本、喜好設定及指令碼登錄資訊

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file group-policy <INPUT> [OPTIONS]

Read GPT.ini, Registry.pol, GptTmpl.inf, preference XML, policy comments and script registrations.

Input:
  -d, --directory <DIR>  Directory to search recursively for Group Policy evidence
  -f, --file <FILE>      Path to one input file

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. With -t and without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```shell
juntei parse-file group-policy -d evidence/ -o GroupPolicy.csv
juntei parse-file group-policy -f Registry.pol -t jsonl
```

## `parse-file iis` { #parse-file-iis }

依每筆要求當時的欄位標頭解析 IIS W3C 記錄。存取時間為 UTC，路徑與查詢保留原始編碼。可用來源檔案與行號核對證據。

請使用 `#Fields:` 標頭包含 `cs-uri-stem` 的 IIS `.log` 檔案。Juntei 會略過第一個支援的標頭之前的資料列。

Juntei 也能讀取 `Windows/System32/LogFiles/HTTPERR` 下的 HTTP.sys 錯誤記錄，前提是 `#Fields:` 標頭列出 `cs-uri` 和 `s-reason`。將 `LogType` 篩選為 `HTTPERR`，再檢查 `ErrorReason` 和 `QueueName`。HTTP.sys 可能在要求到達 IIS 之前就記錄錯誤。沒有狀態碼時，無法判定結果。單筆記錄的 Sigma 規則會檢查這些錯誤，IIS 關聯規則則會排除它們。

`LoggedURI` 會保留 HTTP.sys 記錄的完整 `cs-uri` 值。HTTP.sys 可能已解碼或截斷該值，因此以第一個 `?` 分隔出的 `URIStem` 和 `URIQuery` 僅供參考。

若 HTTPERR 記錄符合自訂關聯規則參照的基礎規則，每次掃描會顯示一次警告，列出遭抑制的警示數量。若要保留個別警示，請在 Sigma 的 `correlation` 區塊中加入 `generate: true`。HTTPERR 記錄仍會排除在關聯分析之外。

IIS2heal 規則會偵測可疑的使用者代理程式、攻擊酬載片段和可能的 Web Shell 路徑。其中一條關聯規則會檢查同一用戶端與網站在重新導向或拒絕存取後，不到 30 分鐘就收到 `200` 回應的情況。兩個路徑的寫法必須不同，且正規化後必須相同。第二筆要求的 `cs-username` 欄位必須記錄 `-`。若缺少該欄位，就不符合條件。

```sh
juntei parse-file iis -d evidence -o iis-results --sigma
juntei parse-file iis -f httperr1.log -o http-errors --sigma
juntei parse-file iis -f u_ex261210.log -o json-results -t jsonl --sigma-rules local-rules
juntei auto-parse -d evidence -o parsed --sigma
```

可選用 Sigma 掃描，內建規則含 NemesIIS 與 IIS2Bleed 要求指標。探測或失敗的嘗試也會觸發警示，請核對 HTTP 狀態與端點證據再判斷是否執行程式碼。`--sigma-rules` 也能載入 Sigma 關聯規則。內建的 IIS2Bleed 關聯規則會在同一用戶端先要求 8.3 短檔名、隨後收到範圍回應時發出警示。Juntei 會依伺服器和站台比對要求。若 IIS 未記錄這些欄位，請將每個站台輪替後的記錄檔集中在各自的目錄中。

[共用的 IIS 規則](https://github.com/Yamato-Security/iis-sigma-rules)會在解碼後的 URI 中尋找 SQL 隱碼攻擊、跨網站指令碼、作業系統命令注入、路徑周遊與伺服器端請求偽造的跡象。檢查攻擊內容的六條規則會略過一般的 `404` 回應。若內容符合規則，遇到 `404.5`、`404.11`、`404.18` 或 `404.19` 時仍會發出警示，因為 IIS 要求篩選可能已封鎖該次嘗試。匯出記錄時請保留 `sc-substatus`。標準 W3C 記錄不包含 POST 要求本文。

這些規則也會從 IIS 記錄中偵測 Exchange ProxyShell 特有的路由模式、對 Exchange 靜態資源的異常 POST 要求、SharePoint ToolShell 的跡象、使用萬用字元探測 8.3 短檔名的行為，以及對 F5 iControl Bash 端點的 POST 要求。若有 `cs-uri-query` 和 `cs(Referer)` 欄位，請一併保留。

其他規則會標記對敏感路徑的要求、強制瀏覽、上傳資料夾中的指令碼和掃描器的使用者代理程式。`304` 回應不包含檔案內容。對指令碼路徑成功執行 `PUT` 的優先順序高於 WebDAV 的 `MOVE` 或 `COPY`。請查看檔案操作記錄以確認目的地。密碼猜測規則會在同一用戶端於五分鐘內對同一網站的 IIS 登入失敗達 20 次時發出警示。

CVE-2026-105519 規則會合併 `cs-uri-stem` 與 `cs-uri-query`，檢查路徑與查詢字串交界處的目錄遍歷特徵。即使伺服器回傳錯誤，規則仍會標示這類嘗試。單憑 `200` 回應無法證實已成功繞過授權檢查。

Juntei 會略過 IIS 記錄中可識別為 FTP、SMTP 或 NNTP 的流量。流量大的伺服器可能記錄數百萬筆要求，因此 [`super-timeline`](super-timeline.md) 預設只加入 Sigma 警示；若要加入所有要求，請使用 `--include-iis-requests`。

Apache、Nginx 與 Tomcat 請使用 [`parse-file web-access-logs`](#parse-file-web-access-logs)，它會寫入相同的要求欄位，並執行非 IIS 專用的規則。

[IIS W3C](https://learn.microsoft.com/en-us/iis/configuration/system.applicationhost/sites/site/logfile/) · [Sigma / NemesIIS](https://github.com/Yamato-Security/juntei/blob/dev/THIRD_PARTY_NOTICES/iis/README.md)

## `parse-file jump-lists` { #parse-file-jump-lists }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file jump-lists <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for jump lists (*.automaticDestinations-ms, *.customDestinations-ms)
  -f, --file <FILE>      File path to one jump list
      --code-page <CP>   Code page of text in links that isn't Unicode: the system's ANSI code page (932 for Japanese) [default: 1252]

Output:
  -o, --output <PATH>       Save every entry: a directory of CSV tables, or a file (json, jsonl)
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, json and jsonl are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file jump-lists -d evidence/ -o jump-lists
juntei parse-file jump-lists -f sample.automaticDestinations-ms -t jsonl | jq .
```

請參閱 [Jump Lists](../artifacts/jump-lists.md)。

## `parse-file lnk` { #parse-file-lnk }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file lnk <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for shortcuts (*.lnk)
  -f, --file <FILE>      File path to one shortcut
      --code-page <CP>   Code page of text that isn't Unicode: the system's ANSI code page (932 for Japanese) [default: 1252]

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file lnk -d evidence/ -o lnk.csv
juntei parse-file lnk -f suspicious.lnk -t jsonl | jq .
```

請參閱 [LNK 捷徑](../artifacts/lnk.md)。

## `parse-file notepad-tabs` { #parse-file-notepad-tabs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file notepad-tabs <INPUT> [OPTIONS]

Read the files Windows 11 Notepad keeps its session in (LocalState\TabState and WindowState in its
package folder): each tab's file path, encoding, settings and text, with unsaved edits replayed, and
each window's tab order and position.

Input:
  -d, --directory <DIR>  Directory to search recursively for Notepad's TabState and WindowState folders
  -f, --file <FILE>      File path to one tab or WindowState file (the files of the same tab or window beside it are read too)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file notepad-tabs -d evidence/ -o notepad-tabs.csv
juntei parse-file notepad-tabs -f LocalState/TabState/a5fe7595-b7c3-4a7a-9c86-a14c41a5812d.bin -t jsonl
```

每個索引標籤一筆記錄，每份 WindowState 副本也一筆記錄。索引標籤會顯示其已儲存檔案的路徑、編碼與行尾符號、設定與文字，並重播記事本保存在文字之後的未儲存編輯。視窗會依序顯示其索引標籤、使用中的索引標籤，以及視窗的位置與大小。摘要會列出每個含有未儲存文字的索引標籤。請參閱 [記事本索引標籤](../artifacts/notepad-tabs.md)。

## `parse-file outlook` { #parse-file-outlook }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file outlook <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Outlook files (*.pst, *.ost, *.msg, *.oft)
  -f, --file <FILE>      File path to one PST, OST, MSG or OFT file (told apart by its contents, whatever its name)
      --code-page <CP>   Code page of text that isn't Unicode, for items that don't give theirs: the system's ANSI code page (932 for Japanese) [default: 1252]

Output:
  -o, --output <PATH>              Save every row: a directory of CSV tables, or a file (json, jsonl)
  -t, --output-type <TYPE>         Output type: csv (default), json, jsonl. Without -o, json and jsonl rows are written to stdout
      --properties                 Also write every property of the stores, folders, items, recipients and attachments (the Properties table)
      --extract-attachments <DIR>  Write each attachment's data once to DIR, named by its SHA-256 (attachments can be malware: never run them)
  -C, --clobber                    Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file outlook -d Users -o outlook-csv
juntei parse-file outlook -f mailbox.ost -t jsonl | jq 'select(.Table == "Items")'
juntei parse-file outlook -f invoice.msg -o msg-csv --properties --extract-attachments isolated-output/
```

這些資料表包括讀取的檔案、其資料夾、每一個項目（含資料夾的隱藏項目與內嵌於附件中的項目）、
收件者、附件、連絡人、行事曆項目與工作；使用 `--properties` 時，另含依原樣儲存的每一個屬性。
請參閱 [Outlook](../artifacts/outlook.md)。

## `parse-file pca` { #parse-file-pca }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file pca <INPUT> [OPTIONS]

Read PcaAppLaunchDic.txt (each program's last launch) and PcaGeneralDb0.txt and PcaGeneralDb1.txt
(abnormal exits and other compatibility events) in C:\Windows\appcompat\pca.

Input:
  -d, --directory <DIR>  Directory to search recursively for PcaAppLaunchDic.txt and PcaGeneralDb<n>.txt
  -f, --file <FILE>      File path to one PCA log (PcaAppLaunchDic.txt or PcaGeneralDb<n>.txt)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file pca -d evidence/ -o pca.csv
juntei parse-file pca -f PcaAppLaunchDic.txt -t jsonl
```

啟動字典（每個程式的最後一次啟動）與一般資料庫（異常結束、遭封鎖的驅動程式、失敗的安裝程式與解析程式呼叫）的
每一行各產生一筆記錄，並附有依原樣寫入的 UTC 時間。請參閱 [程式相容性助理記錄檔](../artifacts/pca.md)。

## `parse-file powershell-history` { #parse-file-powershell-history }

```text
Usage: juntei parse-file powershell-history <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find PSReadLine history files (PSReadLine\*_history.txt)
  -f, --file <FILE>      Parse one history file, including a renamed copy

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  csv (default), json, jsonl
  -C, --clobber             Overwrite files when saving

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file powershell-history -d evidence/ -o powershell-history.csv
juntei parse-file powershell-history -f copied-history.txt -t jsonl
```

不指定 `-o` 時，請指定 `-t` 將記錄寫至標準輸出；兩者都不指定則顯示摘要。`json` 寫入分別排版的獨立物件；`jsonl` 每行寫入一個物件。獨立命令沒有 `-Z` 選項。編碼及解讀請參閱 [PowerShell 歷程記錄](../artifacts/powershell-history.md)。

## `parse-file powershell-transcript` { #parse-file-powershell-transcript }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file powershell-transcript <INPUT> [OPTIONS]

Read the transcripts that Start-Transcript and transcription policy write
(PowerShell_transcript.<computer>.<id>.<time>.txt): each session's header, commands, output and end.

Input:
  -d, --directory <DIR>  Directory to search recursively for PowerShell_transcript.*.txt
  -f, --file <FILE>      File path to one PowerShell transcript (any name)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file powershell-transcript -d evidence/ -o transcripts.csv
juntei parse-file powershell-transcript -f transcript-copy.txt -t jsonl
```

每個工作階段開始、命令（連同其輸出）與工作階段結束各產生一筆記錄，並附有 PowerShell 以電腦本機時間寫入的時間。只有使用叫用標頭時，命令才會有時間。請參閱 [PowerShell 文字記錄](../artifacts/powershell-transcripts.md)。

## `parse-file prefetch` { #parse-file-prefetch }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file prefetch <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for prefetch files (*.pf)
  -f, --file <FILE>      File path to one prefetch file

Records:
  -T, --timeline  One record per execution (the last 8 run times of every file), sorted by time

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. With -t and without -o, records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file prefetch -d evidence/ -o prefetch.csv
juntei parse-file prefetch -d evidence/ -T -o prefetch-timeline.csv
```

請參閱 [Prefetch](../artifacts/prefetch.md)。

## `parse-file rdp-cache` { #parse-file-rdp-cache }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file rdp-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for RDP bitmap caches (Cache????.bin, bcache*.bmc)
  -f, --file <FILE>      File path to one RDP bitmap cache file

Output:
  -o, --output <FILE>       Save every tile's record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -x, --extract <DIR>       Save each cache file's tiles as BMP images (for RdpCacheStitcher) and a PNG collage, a folder per cache file
      --collage-only        With --extract, save only the collages
      --collage-width <N>   Tiles per row of the collages [default: 64]
  -C, --clobber             Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file rdp-cache -d evidence/ -o rdp-cache.csv --extract rdp-cache/
juntei parse-file rdp-cache -f Cache0000.bin --extract rdp-cache/ --collage-only
```

請參閱 [RDP 點陣圖快取](../artifacts/rdp-cache.md)。

## `parse-file recycle-bin` { #parse-file-recycle-bin }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file recycle-bin <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Recycle Bin index files ($I files)
  -f, --file <FILE>      File path to one $I file

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file recycle-bin -d evidence/ -o recycle-bin.csv
juntei parse-file recycle-bin -f '$IABC123.docx' -t jsonl | jq .
```

請參閱 [資源回收筒](../artifacts/recycle-bin.md)。

## `parse-file remote-access` { #parse-file-remote-access }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file remote-access <INPUT> [OPTIONS]

Read connection_trace.txt, file_transfer_trace.txt and *.trace (AnyDesk), Connections_incoming.txt,
Connections.txt and TeamViewer*_Logfile.log (TeamViewer), SPLog.txt and FTCLog.txt (Splashtop),
the logs in a RustDesk folder, Atera's package logs (Packages\AgentPackage*\log.txt) and a
ScreenConnect client's user.config.

Input:
  -d, --directory <DIR>  Directory to search recursively for AnyDesk, TeamViewer, Splashtop, RustDesk, Atera and ScreenConnect logs
  -f, --file <FILE>      File path to one log (connection_trace.txt, ad_svc.trace, Connections_incoming.txt, TeamViewer15_Logfile.log, SPLog.txt…)
  -a, --all-lines        Include every log line, not only connections, sessions, addresses and file transfers

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file remote-access -d evidence/ -o remote-access-logs.csv
juntei parse-file remote-access -f "C:/ProgramData/AnyDesk/connection_trace.txt" -t jsonl
```

每個連線、工作階段要求、遠端 ID 或位址、驗證、檔案傳輸、命令與工作階段結束各產生一筆記錄，每筆記錄都附有依原樣
寫入的該行與時間，以及其 UTC 時間的依據。請參閱 [遠端存取工具記錄檔](../artifacts/remote-access-logs.md)。

## `parse-file shell-history` { #parse-file-shell-history }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file shell-history <INPUT> [OPTIONS]

Read .bash_history, .sh_history (bash or ksh93), .zsh_history, .zhistory, fish_history (in
.local\share\fish), .python_history and .node_repl_history in user profiles and WSL home folders:
one row per command, with the time the shell wrote for it (bash time stamps, zsh EXTENDED_HISTORY,
fish).

Input:
  -d, --directory <DIR>  Directory to search recursively for history files in user profiles and WSL home folders
  -f, --file <FILE>      File path to one history file (another name is recognized by its content)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file shell-history -d evidence/ -o shell-history.csv
juntei parse-file shell-history -f copied/.zsh_history -t jsonl
```

每個歷程記錄項目依檔案中的順序各產生一筆記錄，附有使用者、WSL 發行版，以及 shell 為該項目寫入的時間（bash 時間戳記、
zsh 的 `EXTENDED_HISTORY` 與 fish），以 UTC 表示。大多數項目沒有時間。請參閱 [Unix Shell 與 REPL 歷程記錄](../artifacts/shell-history.md)。

## `parse-file scheduled-tasks` { #parse-file-scheduled-tasks }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file scheduled-tasks <INPUT> [OPTIONS]

Read the Task Scheduler's task definitions (the XML files in Windows\System32\Tasks), Task Scheduler 1.0's
.job files (Windows\Tasks) and exported task XML: one record per action, with the task's registration details,
principal, settings and triggers, and a .job file's last run time, exit code and status.

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows\System32\Tasks folders and Windows\Tasks\*.job files (or a copied Tasks folder)
  -f, --file <FILE>      File path to one task file, .job file or exported task XML

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file scheduled-tasks -d evidence/ -o scheduled-tasks.csv
juntei parse-file scheduled-tasks -f exported-task.xml -t jsonl
juntei parse-file scheduled-tasks -f At1.job -t json
```

每個工作的每個動作各產生一筆記錄（沒有動作的工作產生一筆），附有命令或 COM 處理常式、執行時使用的帳戶、以文字描述的觸發程序、所有設定與註冊資訊。工作排程器 1.0 的 `.job` 檔案（`Windows\Tasks\*.job`）會填入相同的欄位，並加上上次執行時間（本機時間）、結束代碼與狀態；這些檔案不記錄帳戶。時間保留寫入時的原樣，並註明其時區基準。摘要會列出 `\Microsoft\` 以外的工作所執行的命令。請參閱 [排程工作檔案](../artifacts/scheduled-tasks.md)。

## `parse-file thumbcache` { #parse-file-thumbcache }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file thumbcache <INPUT> [OPTIONS]

Read Explorer's thumbnail caches (thumbcache_16.db to thumbcache_2560.db, thumbcache_sr.db, thumbcache_wide.db,
thumbcache_exif.db, thumbcache_wide_alternate.db, thumbcache_custom_stream.db) and thumbcache_idx.db from
Windows Vista to Windows 11: one row per cached entry with its cache ID, image type, size, SHA-256 and checksum
results. Windows Search keeps the same cache ID for each indexed file (System.ThumbnailCacheId).

Input:
  -d, --directory <DIR>  Directory to search recursively for thumbnail caches (thumbcache_*.db)
  -f, --file <FILE>      File path to one thumbnail cache file or thumbcache_idx.db (a cache file is read with the thumbcache_idx.db beside it)

Output:
  -o, --output <FILE>       Save every entry's record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -x, --extract <DIR>       Save each cached image as Windows stored it (BMP, JPEG or PNG), a folder per cache file
  -C, --clobber             Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file thumbcache -d evidence/ -o thumbcache.csv --extract thumbnails/
juntei parse-file thumbcache -f Explorer/thumbcache_256.db -t jsonl
```

每張快取的縮圖各產生一筆記錄，附有其快取 ID、識別碼、影像類型與大小、SHA-256、Windows 的總和檢查碼是否相符，以及來自 `thumbcache_idx.db`、保存相同快取 ID 的快取。`--extract` 會依 Windows 儲存時的原樣儲存每張影像，每個快取檔案一個資料夾。快取 ID 即 Windows Search 的 `System.ThumbnailCacheId`，可將縮圖連結到其檔案的路徑。請參閱 [縮圖快取](../artifacts/thumbcache.md)。

## `parse-file web-access-logs` { #parse-file-web-access-logs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file web-access-logs <INPUT> -o <DIR> [OPTIONS]

Read the access logs of Apache httpd (including XAMPP), Nginx and Apache Tomcat in the Common and
Combined Log Formats, with or without a virtual host and extra fields, plain or gzip-compressed: one
request per line with its time in UTC and the logged UTC offset, in the request model of parse-file iis.

Input:
  -d, --directory <DIR>  Directory to search recursively for access logs (recognized by their content)
  -f, --file <FILE>      File path to one access log (plain text or gzip)
      --computer <NAME>  Computer name for the Comp column

Output:
  -o, --output <DIR>        Directory to save WebAccessLogs-Requests and WebAccessLogs-SigmaAlerts in
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl
  -C, --clobber             Replace existing result tables

Sigma:
      --sigma               Scan the requests with the bundled webserver Sigma rules that are not IIS-only
      --sigma-rules <PATH>  Also load webserver rules from a YAML file or directory (enables the scan)
      --rule-notices        Print source credits and license texts for the bundled rules

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file web-access-logs -d evidence/ -o web-logs --sigma
juntei parse-file web-access-logs -f access.log.2.gz -o web-logs -t jsonl
```

Common 與 Combined Log Format 的記錄檔中，每筆要求各產生一筆記錄，使用 `parse-file iis` 的要求欄位；不論有無虛擬主機與額外欄位、是純文字還是 gzip 壓縮皆可讀取。欄位包括 UTC 時間與記錄的時差、用戶端、拆分為方法、路徑與查詢的要求、狀態、大小、使用者、使用者代理程式與參照網頁（Referer）。跳脫字元會被解碼，`Raw` 保留記錄時的原始行。不是存取記錄行的行也會保留其資料列，並在 `Problems` 中說明原因。目錄輸入依內容辨識記錄檔。`--sigma` 會以 21 條非 IIS 專用的內建網頁伺服器規則掃描這些要求。請參閱 [網頁存取記錄檔](../artifacts/web-access-logs.md)。

## `parse-file wmi-repository` { #parse-file-wmi-repository }

[WMI 存放庫](../artifacts/wmi-repository.md) · 命名空間、類別、執行個體，以及事件篩選器與取用者之間的關聯

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file wmi-repository <INPUT> [OPTIONS]

Read offline WMI repository files together. Keep OBJECTS.DATA, INDEX.BTR and MAPPING1.MAP to
MAPPING3.MAP in the same directory. Each binding links to its filter and consumer by record ID
when both can be identified. A subscription record does not establish execution.

Input:
  -d, --directory <DIR>  Directory to search recursively for WMI repositories
  -f, --file <FILE>      One OBJECTS.DATA file beside its index and mapping files
      --computer <NAME>  Attribute these repositories to a known computer

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, write the records to stdout
  -C, --clobber             Overwrite the output file

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file wmi-repository -d evidence/ -o wmi.csv
juntei parse-file wmi-repository -f Repository/OBJECTS.DATA --computer LAB01 -o wmi.jsonl -t jsonl
```
