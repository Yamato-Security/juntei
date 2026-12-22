# Microsoft Defender 防護記錄檔 { #microsoft-defender-protection-logs }

## 記錄檔記錄了什麼 { #what-the-logs-record }

Microsoft Defender 會在事件記錄之外，另外寫入自己的文字記錄檔以供疑難排解。在事件記錄已經輪替覆寫或遭到清除之後，這些記錄檔通常仍保有曾經執行了什麼、發現了什麼。`parse-file defender-logs` 會讀取：

- **防護記錄檔**（`MPLog-<date>-<time>.log`）：
  - Defender 為其掃描檔案的程式，包括每個程式的處理程序 ID 與掃描時花費最久的檔案（`EstimatedImpact`），以及處理程序掃描的計數（`ProcessCounts`）；
  - 偵測（`DetectionAdd`、`DetectionEvent`）、對偵測採取的處置（`DetectionClean`、`ThreatAction`），以及發現這些偵測的掃描（`ResourceScan`）；
  - Defender 回報的命令列（`Threat`、`Lowfi`），以及處理程序記憶體中的掃描與偵測（`EmsScan`、`EmsDetection`）；
  - 在雲端查詢的檔案及其 SHA-1 與 SHA-256（`SdnQuery`）、檔案系統篩選器封鎖或無法掃描的檔案（`BlockedFile`、`UnsuccessfulScan`）、Defender 停止快取其判定的檔案（`FilterCachingDisabled`），以及檔案的原始名稱（`OriginalFileName`）；
  - 行為監控遙測：處理程序及其 ID、映像路徑、SHA-256 與其符合的行為特徵碼（`BmTelemetry`）；
  - 路徑與處理程序排除項目（`Exclusion`、`ProcessExclusion`）、即時保護的設定與變更（`RtpPerf`、`RtpConfigChange`），以及服務記錄檔的標頭（`LogHeader`）。
- **偵測記錄檔**（`MPDetection-<date>-<time>.log`）：服務的啟動與停止，以及產品、引擎與特徵碼的版本（`ServiceStarted`、`ServiceStopped`、`Version`）。

這些記錄檔中的大多數行是 Defender 自己的疑難排解訊息。Juntei 會匯出上面所列的項目。

<span class="evidence-strength">最佳結論：</span>Defender 在記錄的時間記錄了該項目。`EstimatedImpact` 或 `BmTelemetry` 項目中的程式，在 Defender 為其掃描時正在執行。偵測是產品的判定；它並不能說明威脅曾經執行，而修復項目也不能說明威脅已被完全移除。

## 位置與收集 { #location-and-collection }

```text
C:\ProgramData\Microsoft\Windows Defender\Support\MPLog-<date>-<time>.log
C:\ProgramData\Microsoft\Windows Defender\Support\MPDetection-<date>-<time>.log
```

目錄輸入與 `auto-parse` 會依名稱找出這些記錄檔，不論位於哪個資料夾。`Support` 中 Defender 的其他檔案，例如 `MpCmdRun.log`，採用其他格式，不會被讀取。Defender 會隨著時間開始新的記錄檔，且只保留其中一部分，因此記錄檔能回溯多久並不一定。請收集整個 `Support` 資料夾。Kumade 預設會連同 Defender 資料夾的其餘部分一起收集它。

偵測歷程記錄與隔離資料是不同的跡證：請參閱 [Defender 偵測歷程記錄](defender-history.md) 與 [Defender 隔離資料](defender-quarantine.md)。

## 分析注意事項 { #analyst-cautions }

- **時間。** `TimeZone` 說明每個 `Time` 是如何寫入的：
  - `UTC`：該行寫入的時間以 `Z` 結尾，或帶有時區偏移，Juntei 會將其轉為 UTC。較新的記錄檔也會寫入不含 `Z` 的時間：若服務記錄檔的標頭（`Current time: … UTC`）與其第一個帶有時間的行相差不超過 60 秒，該記錄檔中的這些時間會被當作 UTC 讀取。
  - `Local`：資源掃描與威脅處置區塊寫入的是電腦的本機時間，且月份在前（`03-10-2022 14:49:22`）。此時 `Time` 不含時區偏移：`super-timeline` 只有在使用 `--assume-offset` 時才會使用它。
  - `Unknown`：其他未寫入時區的時間，例如偵測記錄檔中的時間，或標頭無法顯示其為 UTC 之記錄檔中的行。

  Juntei 絕不會從檔案本身的時間取得時間。
- **行為監控項目以其處理程序的建立時間標定日期**，取自 Defender 寫入的 FILETIME（`ProcessCreationTime`）。該區塊也會保留 Defender 寫入的本機時間（`Details` 中的 `CreationTime`）。
- **處理程序掃描的計數沒有自己的時間。** `ProcessCounts` 採用其前一個帶有時間之行的時間，也就是掃描的開始時間。
- **排除項目的行也會列出 Defender 自己的排除項目。** 每次即時保護啟動時，Defender 都會寫入其排除項目，包括為其自身程式與 Windows 錯誤報告內建的排除項目。排除項目行的時間是 Defender 寫入該行的時間，而不是新增該排除項目的時間。
- **路徑依 Defender 寫入的原樣保留**：磁碟機代號路徑、`\Device\HarddiskVolume<n>` 路徑或 `\\?\` 路徑，有時還附有封存檔成員（`->`）。

## 使用 Juntei 剖析 { #parse-with-juntei }

```text
Usage: juntei parse-file defender-logs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find MPLog-*.log and MPDetection-*.log
  -f, --file <FILE>      Parse one log

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file defender-logs -d evidence/ -o defender-logs.csv
juntei parse-file defender-logs -d evidence/ -t jsonl \
  | jq 'select(.EntryType == "DetectionAdd" or .EntryType == "Threat")'
juntei parse-file defender-logs -f MPLog-20220310-113238.log -o mplog.csv
```

CSV 是預設檔案格式。指定 `-t csv`、`-t json` 或 `-t jsonl` 而不指定 `-o` 時，記錄會寫至標準輸出。兩個選項都不指定時，只顯示摘要：計算出的記錄檔與項目數量、最常被指名的威脅，以及記錄到的排除項目。加入 `-C` 可覆寫現有輸出。即使使用 `-C`，輸出也絕不會寫入並覆蓋任何一個輸入檔案。

Juntei 會依檔案與行的順序，為每個項目寫入一筆記錄。損毀不會中斷執行。空的記錄檔，例如只有位元組順序標記的偵測記錄檔，會被回報並略過。被截斷的區塊，或不是有效 UTF-16 或 UTF-8 的文字，仍會保留其記錄，並由 `Problems` 說明問題所在。

## 輸出欄位 { #output-fields }

| 欄位 | 判讀 |
|---|---|
| `Time` | 項目的時間：UTC（RFC 3339，以 `Z` 結尾），或記錄檔未寫入時區時不含時區偏移的時間（`YYYY-MM-DD HH:MM:SS`）。精確度與寫入的相同。項目沒有時間時為空，例如在保護啟動之前寫入的即時保護記錄（`RTP Start:N/A`）。 |
| `TimeZone` | `UTC`、`Local` 或 `Unknown`。請參閱上方的注意事項。 |
| `Log` | `MPLog` 或 `MPDetection`。 |
| `EntryType` | `EstimatedImpact`、`ProcessCounts`、`DetectionAdd`、`DetectionEvent`、`DetectionClean`、`ThreatAction`、`ResourceScan`、`Threat`、`Lowfi`、`EmsScan`、`EmsDetection`、`SdnQuery`、`BlockedFile`、`UnsuccessfulScan`、`FilterCachingDisabled`、`OriginalFileName`、`BmTelemetry`、`Exclusion`、`ProcessExclusion`、`RtpPerf`、`RtpConfigChange`、`LogHeader`、`ServiceStarted`、`ServiceStopped` 或 `Version`。 |
| `ThreatName` | 威脅或特徵碼名稱，例如 `Trojan:BAT/Vigorf.A`。 |
| `Process` | 處理程序：Defender 為其掃描的程式、開啟遭封鎖檔案的處理程序、在記憶體中被掃描的處理程序，或行為監控項目的映像路徑。 |
| `ProcessID` | Defender 寫入的處理程序 ID。 |
| `Path` | 該項目所涉及的檔案：被偵測、掃描、封鎖、查詢或排除的檔案。 |
| `CommandLine` | `Threat` 或 `Lowfi` 項目的命令列。 當偵測目標以 `CmdLine:` 開頭時，此欄也會顯示命令列，直到選用的 `;internalCmdLine:` 標記之前。完整目標保留在 `Details` 中。 |
| `SHA1` | 檔案的 SHA-1：雲端查詢的檔案，或威脅處置所作用的檔案。 |
| `SHA256` | 檔案的 SHA-256：雲端查詢的檔案，或行為監控項目的映像。 |
| `Action` | 所採取的處置，例如 `MP_THREAT_ACTION_QUARANTINE` 或 `quarantine`。 |
| `Details` | 其他所有值，以 Defender 寫入的標籤、依寫入順序列出（CSV 中為 `Label: value; …`）。在 JSON 中為由這些值組成的物件；寫入不只一次的標籤，例如區塊的資源，其所有值會放在一個清單中。 |
| `SourceFile` | 所讀取的檔案，為相對於輸入目錄的路徑；使用 `-f` 時則為其檔名。 |
| `Line` | 項目開始的行。 |
| `Problems` | 被截斷的區塊、無效的文字或非 Unicode 路徑。請勿隱藏。 |

已有自己欄位的值不會在 `Details` 中重複出現。當一個項目將同一個標籤寫入不只一次時，第一個值放在欄位中，其他值則留在 `Details` 中。JSON 與 JSONL 保留相同的欄位：`Line` 為數字，`Problems` 為清單，空值為 `null`。

## 時間軸行為 { #timeline-behavior }

`auto-parse` 會將記錄儲存為 `SecurityProducts/DefenderLogs.csv`（或 `.json`／`.jsonl`），並加入合併的 `-j` 時間軸。使用 `-Z` 時，UTC 時間會以該時區偏移顯示；本機時間與未知時間則維持原樣。`super-timeline` 會從每筆記錄的 `Time` 產生一個事件，並以 Defender 記錄的內容加上標籤，例如 `Defender detection added`、`Defender scanned files for a process` 或 `Process created (Defender behavior monitoring)`。不含時區偏移的時間只有在使用 `--assume-offset` 時才會成為事件。

## 調查策略 { #investigation-strategy }

1. 列出偵測（`DetectionAdd`、`DetectionEvent`）、其威脅與路徑，以及對其採取的處置（`DetectionClean`、`ThreatAction`）。將它們與[偵測歷程記錄](defender-history.md)比對：記錄檔可能仍保有歷程記錄檔案已不存在的偵測。
2. 閱讀 `Threat` 與 `Lowfi` 的命令列：Defender 會回報可疑的命令列，例如傾印認證資訊或排程工作。低精確度回報（`Lowfi`）不會封鎖任何東西。
3. 列出 `EstimatedImpact` 與 `BmTelemetry` 項目中的程式：每個程式在當時都正在執行，並附有其處理程序 ID。尋找沒有其他痕跡的工具。
4. 將 `SdnQuery` 與 `BmTelemetry` 項目的 SHA-1 與 SHA-256 值當作指標，並在其他電腦的記錄檔中搜尋它們。
5. 檢查 `Exclusion` 與 `ProcessExclusion` 項目中是否有不屬於 Defender 自身的路徑：攻擊者新增的排除項目可讓其工具不被掃描。
6. 以 Defender 的事件記錄、Prefetch、Amcache 與 USN 日誌交叉驗證。

## 測試過的版本 { #tested-versions }

測試使用的是公開檔案，並從記錄檔本身的文字計算項目數量：

- 來自 DFIRArtifactMuseum 的 Windows 10 與 Windows Server 2022 在執行 APT Simulator 之後的防護記錄檔，以及 Belkasoft CTF 的記錄檔。對於這三份防護記錄檔，此剖析器讀取了 Intrinsec 的 `mplog_parser` 所讀取的每一列，以及該工具遺漏的項目（帶編號的 `DETECTION_ADD#1` 行、其他來源的偵測事件、更多的掃描失敗與 EMS 掃描）。
- 來自同一個 CTF 的一份偵測記錄檔，以及一份空的偵測記錄檔。
- 為剖析器的測試而寫成的一份防護記錄檔，採用 CrowdStrike、Intrinsec 與 artefacts.help 所記載的行格式，並包含公開記錄檔所缺少的項目。
- 被截斷的區塊、UTF-16 中落單的最後一個位元組，以及 `Support` 資料夾中的其他檔案。

## 延伸資訊 { #further-details }

- [Defender 偵測歷程記錄](defender-history.md)：每次偵測一個檔案
- [Defender 隔離資料](defender-quarantine.md)：被隔離的檔案
- [CrowdStrike：How to Use Microsoft Protection Logging for Forensic Investigations](https://www.crowdstrike.com/en-us/blog/how-to-use-microsoft-protection-logging-for-forensic-investigations/)
- [Intrinsec 的 mplog_parser](https://github.com/Intrinsec/mplog_parser)
- [ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser)
