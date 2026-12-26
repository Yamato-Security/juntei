# Windows 防火牆記錄檔 { #windows-firewall-logs }

## 記錄檔記錄了什麼 { #what-the-log-records }

開啟記錄功能時，Windows 防火牆會寫入一份文字記錄檔：每個它允許的連線或丟棄的封包各一行。每一行記載通訊協定、來源與目的地的位址和連接埠、方向、封包大小，以及 TCP 或 ICMP 的詳細資料。較新的 Windows 11 版本還會加上擁有該通訊端之處理程序的 ID。這份記錄檔獨立於 Security 與 Sysmon 事件記錄檔，因此在這些事件記錄檔遭關閉、清除或從未收集的電腦上，它仍可能顯示網路活動。

記錄檔以 W3C 樣式的標頭開頭，`#Fields` 行列出其後每一行的欄位：

```text
#Version: 1.5
#Software: Microsoft Windows Firewall
#Time Format: Local
#Fields: date time action protocol src-ip dst-ip src-port dst-port size tcpflags tcpsyn tcpack tcpwin icmptype icmpcode info path pid

2026-12-26 22:59:39 ALLOW TCP 192.0.2.8 192.0.2.10 50438 5985 0 - 0 0 0 - - - RECEIVE 4
2026-12-26 22:59:47 INFO-EVENTS-LOST - - - - - - - - - - - - 495 -
```

Windows Vista 到 Windows 10 寫入的是相同但不含 `pid` 的欄位清單。Juntei 依每一行上方的 `#Fields` 行讀取該行，因此兩種配置都能讀取，也能讀取欄位順序不同的清單，以及 Windows 不會寫入的欄位。

- **`ALLOW`**：防火牆允許了一個連線。Windows 只在建立連線時記錄一次，而不是每個封包都記錄。`SEND` 為傳出，`RECEIVE` 為傳入。
- **`DROP`**：防火牆丟棄了一個封包，例如被規則封鎖的傳入連線嘗試。
- **`INFO-EVENTS-LOST`**：Windows 未能寫入每一行。`Info` 是遺失的行數。

<span class="evidence-strength">最佳結論：</span>電腦的防火牆在記錄的時間允許了這些位址與連接埠之間的連線，或丟棄了一個封包。記錄檔無法說明該連線之後是否成功、背後是哪個使用者，或傳送了什麼內容。

## 位置與收集 { #location-and-collection }

```text
C:\Windows\System32\LogFiles\Firewall\pfirewall.log
C:\Windows\System32\LogFiles\Firewall\pfirewall.log.old
```

記錄功能預設為關閉。它依設定檔（網域、私人與公用）分別設定，而且允許的連線與丟棄的封包也要分開設定；只有防火牆已開啟的設定檔才會寫入記錄行。系統管理員或群組原則可以指定其他路徑與檔名，每個設定檔也可以有自己的記錄檔。記錄檔達到上限大小（預設 4,096 KB，最大 32,767 KB）時，Windows 會將它重新命名為 `pfirewall.log.old`，取代先前的 `.old` 檔案，並開始新的記錄檔。在流量大的電腦上，兩個檔案可能在幾小時內就寫滿。

這些設定位於 `SYSTEM` 登錄區的 `ControlSet00n\Services\SharedAccess\Parameters\FirewallPolicy\<profile>\Logging` 下（`LogFilePath`、`LogFileSize`、`LogDroppedPackets` 與 `LogSuccessfulConnections`；設定檔為 `DomainProfile`、代表私人設定檔的 `StandardProfile` 與 `PublicProfile`），群組原則則將它們寫入 `SOFTWARE\Policies\Microsoft\WindowsFirewall\<profile>\Logging` 下。請檢查這些設定，以判斷缺少記錄檔或缺少允許的連線，是否代表當時未開啟記錄功能。在執行中的電腦上，可以用 `Get-NetFirewallProfile` 查看這些設定。

請收集 `Firewall` 資料夾，以及設定中指定之路徑上的任何記錄檔。目錄輸入與 `auto-parse` 會讀取每個 `pfirewall.log` 與 `pfirewall.log.old`，以及任何以防火牆標頭（`#Software: Microsoft Windows Firewall`）開頭的其他 `.log` 或 `.old` 檔案，例如位於原則所設定路徑上的 `domainfw.log`。

## 分析注意事項 { #analyst-cautions }

- **時間為本機時間。** Windows 寫入的是電腦的本機時間，不含時區偏移，標頭也註明 `#Time Format: Local`。`TimeZone` 為 `Local`；標頭註明為 UTC 時為 `UTC`；標頭未註明或記錄檔沒有標頭時為 `Unknown`。Juntei 會保留時間的原樣。請用 `parse-registry system-info` 找出電腦的時區，並以 `--assume-offset` 將其時區偏移提供給 `super-timeline`。若記錄檔跨越日光節約時間的開始或結束，單一時區偏移會讓記錄檔的一部分時間出錯。
- **只會記錄已設定的項目。** 未開啟丟棄封包的記錄時，就沒有 `DROP` 行；未開啟允許連線的記錄時，就沒有 `ALLOW` 行。防火牆已關閉的設定檔不會記錄任何內容。在 Windows 11 上的測試中，連往沒有任何程式在接聽之連接埠的連線嘗試完全沒有留下記錄行，而連往有程式接聽、但被規則封鎖之連接埠的嘗試則記錄為 `DROP`。連接埠掃描留下的記錄行，可能遠少於它送出的封包。
- **`ALLOW` 行並不代表工作階段成功。** 防火牆只是允許建立連線。服務仍可能拒絕該連線，而記錄檔中沒有工作階段的長度或傳送的位元組數。`Size` 是被丟棄封包的大小；允許的連線，Windows 一律寫入 0。
- **方向是以這部電腦為準。** `SEND` 的來源是電腦本身；`RECEIVE` 的目的地是電腦本身。擁有多個位址的電腦可能以其中每個位址出現。
- **處理程序 ID 指的是處理程序，而不是程式或使用者。** 只有含 `pid` 欄位的記錄檔才有 `ProcessID`。處理程序 ID 會被重複使用，因此請與同一時間的處理程序建立事件（Security 4688 或 Sysmon 1）比對。處理程序 ID 4 是 System 處理程序：核心的 SMB 伺服器、HTTP.sys（處理 WinRM 與 IIS 的要求）以及 ICMP 都會以它記錄。
- **記錄行可能順序錯亂，也可能遺失。** Windows 會分批寫入記錄檔。`INFO-EVENTS-LOST` 行帶有的是 Windows 寫入該行的時間，可能晚於其後的記錄行，而遺失的記錄行已無法找回。
- **記錄檔可能遭到變更。** 它是文字檔：任何具有系統管理員權限的人都可以關閉記錄功能、變更或刪除它。記錄中斷並不足以證明遭到竄改，但請檢查這些設定，以及 `$MFT` 與 USN Journal 中這些檔案的記錄。

## 使用 Juntei 剖析 { #parse-with-juntei }

```text
Usage: juntei parse-file firewall <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Windows Firewall logs
  -f, --file <FILE>      Parse one log

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file firewall -d evidence/ -o firewall.csv
juntei parse-file firewall -d evidence/ -t jsonl | jq 'select(.Action == "DROP")'
juntei parse-file firewall -f Windows/System32/LogFiles/Firewall/pfirewall.log
```

CSV 是預設檔案格式。指定 `-t csv`、`-t json` 或 `-t jsonl` 而不指定 `-o` 時，記錄會寫至標準輸出。兩個選項都不指定時，只顯示摘要：記錄檔及其標頭版本、依動作與方向計算的記錄數、原樣的第一個與最後一個時間、Windows 未能記錄的行、被丟棄封包的來源，以及依通訊協定與本機連接埠分組的已允許傳入連線。加入 `-C` 可覆寫現有輸出。即使使用 `-C`，輸出也絕不會寫入並覆蓋任何一個輸入檔案。

Juntei 會為每一行寫入一筆記錄，依路徑順序逐一處理各記錄檔，並一次讀取一行。使用 `-f` 時，只要檔案以防火牆的標頭開頭，任何檔名都會讀取。缺少標頭的記錄檔（例如檔案開頭被截掉），只有在使用 Windows 的檔名（`pfirewall.log` 與 `pfirewall.log.old`）時才會讀取，並依 Windows 的欄位順序讀取，同時由 `Problems` 註明。損毀不會中斷執行：被截斷的行、最後一個欄位之後還有值的行、某個值不符合其欄位內容的行、含有 NUL 位元組的行，或長度超過 8,192 位元組的行，仍會保留可讀取的部分，並由 `Problems` 說明問題所在。

## 輸出欄位 { #output-fields }

| 欄位 | 判讀 |
|---|---|
| `Time` | 該行原樣的 `date` 與 `time`（`YYYY-MM-DD HH:MM:SS`）；若標頭註明記錄檔使用 UTC，則加上 `Z`。該行沒有有效的日期或時間時為空。 |
| `TimeZone` | 依記錄檔的 `#Time Format` 行而定的 `Local`、`UTC` 或 `Unknown`。請參閱上方的注意事項。 |
| `Action` | `ALLOW`、`DROP` 或 `INFO-EVENTS-LOST`。其他動作則保留原樣。 |
| `Protocol` | `TCP`、`UDP`、`ICMP`（也包括 ICMPv6）或通訊協定編號，例如代表 IGMP 的 `2`。 |
| `SourceIP`、`SourcePort` | 連線或封包的來源。 |
| `DestinationIP`、`DestinationPort` | 連線或封包的目的地。 |
| `Direction` | `path` 欄位：`SEND`（傳出）、`RECEIVE`（傳入）、`FORWARD` 或 `UNKNOWN`。 |
| `ProcessID` | 擁有該通訊端的處理程序（`pid`，僅較新的 Windows 11 版本才有）。 |
| `Size` | 封包大小，以位元組為單位。允許的連線為 0。 |
| `TcpFlags` | 被丟棄之 TCP 封包的旗標：`A`（ACK）、`F`（FIN）、`P`（PSH）、`R`（RST）、`S`（SYN）與 `U`（URG）。 |
| `TcpSyn`、`TcpAck` | TCP 序號與確認號碼。 |
| `TcpWin` | TCP 視窗大小。 |
| `IcmpType`、`IcmpCode` | ICMP 封包的類型與代碼。 |
| `Info` | 對於 `INFO-EVENTS-LOST`，為遺失的行數。 |
| `Details` | Windows 不會寫入的欄位，以及最後一個欄位之後的值（`Extra1`、`Extra2` 等），以 `name: value` 配對表示。 |
| `SourceFile` | 記錄檔，為相對於輸入目錄的路徑。 |
| `Line` | 在記錄檔中的行號。 |
| `LinePart` | 當 NUL 位元組將一行分成多段時，此欄位表示段落的順序（從 1 開始）。未分段時為空白。 |
| `Problems` | 被截斷或損毀的行、不符合其欄位內容的值、沒有標頭的記錄檔，或沒有時間格式的標頭。請勿隱藏。 |

記錄檔中的每個 `-` 都是空值。JSON 與 JSONL 保留相同的欄位：`Line` 為數字，`Details` 為物件，`Problems` 為清單，空值為 `null`。記錄檔不會記載電腦或使用者的名稱：電腦就是其磁碟中存放該記錄檔的那一部。

## 時間軸行為 { #timeline-behavior }

`auto-parse` 會將記錄儲存為 `NetworkActivity/FirewallLogs.csv`（或 `.json`／`.jsonl`），並加入合併的 `-j` 時間軸。使用 `-Z` 時，UTC 時間會以該時區偏移顯示；本機時間與未知的時間則維持原樣。`super-timeline` 會從每一行的 `Time` 產生一個事件：`Windows Firewall allowed outbound connection`、`Windows Firewall allowed inbound connection`、`Windows Firewall dropped inbound packet`、`Windows Firewall dropped outbound packet` 或 `Windows Firewall could not log every event`，並以 `TCP 192.0.2.8:50438 -> 192.0.2.10:5985` 這樣的值作為路徑（IPv6 位址會加上方括號）。本機時間只有在使用 `--assume-offset` 時才會成為事件。

每一行都會納入。Windows 最多只保留兩個檔案，每個最大 32 MB，各約數十萬行；而被封鎖的掃描與非預期的連線，正是調查人員要在時間軸中尋找的內容。

## 調查策略 { #investigation-strategy }

1. 閱讀摘要：被丟棄封包的來源，以及依本機連接埠分組的已允許傳入連線，一眼就能看出掃描與對外開放的服務。
2. 尋找從非預期位址連往遠端存取連接埠（RDP 3389、SMB 445、WinRM 5985 與 5986、SSH 22）的傳入連線，以及連往陌生位址的傳出連線，尤其是來自與可疑處理程序相符之處理程序 ID 的連線。
3. 在斷定某個連線未曾發生之前，先檢查記錄設定與 `INFO-EVENTS-LOST` 行。
4. 以電腦的時區偏移換算時間，再與登入事件（登入類型 3 或 10 的 Security 4624）、處理程序建立事件、[SRUM](srum.md) 的網路使用量，以及遠端電腦的記錄比較。若當時已開啟篩選平台連線稽核，Security 事件 5156（允許）與 5157（封鎖）會連同程式路徑記錄相同的判定。

## 測試過的版本 { #tested-versions }

測試使用 Windows 11 版本 26H2（組建 26300）在實驗室 VM 上寫入的記錄檔，其中包含透過 IPv4 與 IPv6 被允許與被丟棄的 TCP、UDP 與 ICMP 流量、一次輪替為 `pfirewall.log.old`、Windows 在標頭之後寫入的 NUL 填補，以及一行真實的 `INFO-EVENTS-LOST`。位址已替換為文件用位址。plaso 的公開測試記錄檔與合成記錄檔涵蓋 Windows Vista 到 Windows 10 的 17 欄位配置；合成記錄檔還涵蓋其他路徑上的記錄檔、重複的標頭、其他欄位順序與時間格式、缺少的標頭，以及損毀的行。Juntei 產生 plaso 自身測試所預期的值，另外撰寫的 Python 讀取程式也在每一行的每個欄位得到相同的值。請參閱[剖析器驗證](../resources/validation.md#windows-firewall-logs)。

## 延伸資訊 { #further-details }

- [安全性設定](security-settings.md)：防火牆設定檔是否已開啟
- [系統資訊](system-info.md)：電腦的時區，用於 `--assume-offset`
- [SRUM](srum.md)：各應用程式的網路使用量
- [Microsoft：設定 Windows 防火牆記錄](https://learn.microsoft.com/en-us/windows/security/threat-protection/windows-firewall/configure-the-windows-firewall-log)
- [Microsoft：Set-NetFirewallProfile](https://learn.microsoft.com/en-us/powershell/module/netsecurity/set-netfirewallprofile)
- [plaso 的 Windows 防火牆剖析器](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/winfirewall.py)
