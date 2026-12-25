# 程式相容性助理記錄檔 { #program-compatibility-assistant-logs }

## 記錄檔記錄了什麼 { #what-the-logs-record }

程式相容性助理（Program Compatibility Assistant，PCA）服務（`PcaSvc`）會監看程式是否發生相容性問題。
從 Windows 11 22H2 起，它也會保存三個文字檔案。`parse-file pca` 會讀取：

- **`PcaAppLaunchDic.txt`**：每個程式一行，記錄完整路徑與該程式最後一次啟動的時間（`LastLaunch`）。
  程式再次執行時，會更新它的那一行。Sygnia 的測試發現，從桌面及其他程式的視窗（檔案總管、瀏覽器的
  下載頁面、7-Zip）啟動的程式都有記錄，透過 RDP 啟動時也一樣；但從命令列、由排程工作或以 PsExec
  啟動的則沒有記錄。
- **`PcaGeneralDb0.txt` 與 `PcaGeneralDb1.txt`**：每個相容性事件一行，記錄其時間、記錄類型、程式的
  路徑、檔案的描述、廠商與版本、其程式 ID，以及一則訊息。Sygnia 識別出四種記錄類型：
  - `0`，安裝失敗或在安裝期間被結束的安裝程式（`InstallerFailed`）；
  - `1`，遭 Windows 封鎖的驅動程式（`DriverBlocked`），並附有原因，例如 `BlockReasonHvci`；
  - `2`，以非零結束代碼結束的程式（`AbnormalExit`），並附有該代碼；
  - `3`，對 PCA 解析程式（resolver）的呼叫（`PcaResolve`），並附有其名稱與結果。

<span class="evidence-strength">最佳結論：</span>位於所記錄路徑的程式曾在所記錄的時間啟動
（`LastLaunch`），或曾經執行並以所記錄的代碼結束（`AbnormalExit`）。啟動時間只是啟動字典所記錄的
最後一次啟動。缺少項目並不代表程式從未執行。

## 位置與收集 { #location-and-collection }

```text
C:\Windows\appcompat\pca\PcaAppLaunchDic.txt
C:\Windows\appcompat\pca\PcaGeneralDb0.txt
C:\Windows\appcompat\pca\PcaGeneralDb1.txt
```

目錄輸入與 `auto-parse` 會依檔名找出這些檔案，不論它們位於哪個資料夾。Windows 會持續寫入其中一個
一般資料庫，直到其大小達到約 2 MB，接著清除另一個資料庫並改在那裡繼續寫入，因此會保留 2 至 4 MB
的事件。請收集整個 `pca` 資料夾。Kumade 預設會收集此資料夾。

程式相容性助理的登錄資料（`Compatibility Assistant\Store`）是另一個獨立的跡證：請參閱
[應用程式相容性](appcompat.md)。

## 分析注意事項 { #analyst-cautions }

- **時間為 UTC。** Sygnia 發現啟動字典的時間為 UTC。一般資料庫使用相同的時鐘：在公開的測試 VM 上，
  MusicBee 的最後一次啟動為 16:07:48.304，而它所引發的 PCA 解析記錄則為 16:07:48.536。
- **只有部分啟動會被記錄。** 從命令列、指令碼、服務、排程工作或從遠端啟動的程式，不會留下啟動行。在
  公開的測試 VM 上，FreeFileSync 在其最後一次記錄的啟動之後仍有異常結束：它曾以啟動字典未記錄的方式
  再次執行。
- **啟動行可能失去其時間。** Windows 以 ANSI 字碼頁（CP-1252）寫入啟動字典，並在遇到第一個不在該字碼頁
  中的字元時截斷該行，例如西里爾字母或日文字元。不完整的路徑會被保留，但沒有 `Time`，並由 `Problems`
  說明原因。Sygnia 也發現，Windows 在此之後就不再將新程式加入該檔案。
- **一般資料庫會改寫路徑。** 其路徑為小寫，磁碟機代號被移除，資料夾常被替換為 `%programfiles%` 與
  `%USERPROFILE%` 等變數，使用者名稱也會被替換（`%USERNAME%`，或 `\users\` 之後的 `x` 字元）。請依
  路徑的結尾部分，將它們與啟動字典及其他跡證比對。
- **`ProgramID` 是 Amcache 的程式 ID。** 請在 Amcache 的 `InventoryApplication` 與
  `InventoryApplicationFile` 中搜尋它。

## 使用 Juntei 剖析 { #parse-with-juntei }

```text
Usage: juntei parse-file pca <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find PcaAppLaunchDic.txt and PcaGeneralDb<n>.txt
  -f, --file <FILE>      Parse one file

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file pca -d evidence/ -o pca.csv
juntei parse-file pca -d evidence/ -t jsonl | jq 'select(.EventType == "LastLaunch")'
juntei parse-file pca -f PcaGeneralDb0.txt -o pca-db0.csv
```

CSV 是預設檔案格式。指定 `-t csv`、`-t json` 或 `-t jsonl` 而不指定 `-o` 時，記錄會寫至標準輸出。兩個選項
都不指定時，只顯示摘要：計算出的檔案與記錄數量、最近的啟動，以及異常結束次數最多的程式。加入 `-C` 可覆寫
現有輸出。即使使用 `-C`，輸出也絕不會寫入並覆蓋任何一個輸入檔案。

Juntei 會依檔案中的順序，為每一行寫入一筆記錄。損毀不會中斷執行。空的檔案，或檔名相符但沒有任何一行符合
其格式的檔案，會被回報並略過。被截短的行或日期不存在的行仍會保留其記錄，並由 `Problems` 說明問題所在。

## 輸出欄位 { #output-fields }

| 欄位 | 判讀 |
|---|---|
| `Time` | 寫入的時間，以 UTC 表示（RFC 3339，以 `Z` 結尾），精確到毫秒。該行沒有有效時間時為空。 |
| `TimeZone` | 有 `Time` 時為 `UTC`。 |
| `Log` | `PcaAppLaunchDic`、`PcaGeneralDb0` 或 `PcaGeneralDb1`。 |
| `EventType` | `LastLaunch`、`InstallerFailed`、`DriverBlocked`、`AbnormalExit`、`PcaResolve`，其他記錄類型則為 `Other`。 |
| `RecordType` | 依寫入原樣的一般資料庫記錄類型（`0` 至 `4`）。其他工具稱之為執行狀態（run status）。 |
| `Path` | 依寫入原樣的程式路徑。 |
| `PathUser` | 磁碟區根目錄下 `Users` 內的設定檔資料夾名稱。名稱被遮蔽、網路共用或其他層級的同名資料夾會留空。僅憑路徑無法確定是誰啟動了程式。 |
| `Description` | 檔案的描述，來自一般資料庫。 |
| `Vendor` | 檔案的廠商（公司），來自一般資料庫。 |
| `Version` | 檔案的版本，來自一般資料庫。 |
| `ProgramID` | Amcache 的程式 ID，來自一般資料庫。 |
| `ExitCode` | 異常結束的結束代碼，取自訊息（`0xc0000005`）。 |
| `Message` | 依寫入原樣的一般資料庫訊息。 |
| `SourceFile` | 讀取的檔案，為相對於輸入目錄的路徑；使用 `-f` 時則為其檔名。 |
| `Line` | 該行在檔案中的行號。 |
| `Problems` | 被截斷或損毀的行、無效的文字，或非 Unicode 路徑。請勿隱藏。 |

JSON 與 JSONL 保留相同的欄位：`Line` 為數字，`Problems` 為清單，空值為 `null`。

## 時間軸行為 { #timeline-behavior }

`auto-parse` 會將記錄儲存為 `ProcessExecution/PCA.csv`（或 `.json`／`.jsonl`），並加入合併的 `-j`
時間軸。使用 `-Z` 時，時間會以該時區偏移顯示。`super-timeline` 會從每筆記錄的 `Time` 產生一個事件：
`PCA last launch`、`PCA abnormal process exit`、`PCA installer failed`、`PCA driver blocked` 或
`PCA resolve called`。

## 調查策略 { #investigation-strategy }

1. 列出位於使用者可寫入資料夾（`Downloads`、`AppData`、`Temp`）以及卸除式磁碟機或網路磁碟機上的
   `LastLaunch` 記錄及其時間。
2. 尋找磁碟上已不存在的程式：檔案被刪除後，啟動行仍會保留。
3. 閱讀 `AbnormalExit` 記錄，找出當機或被停止的工具；閱讀 `DriverBlocked` 記錄，找出攻擊者嘗試載入的
   易受攻擊驅動程式。
4. 以 `ProgramID` 與 Amcache 結合以取得檔案的雜湊，並將時間與 Prefetch、BAM 及事件記錄比較。

## 測試過的版本 { #tested-versions }

測試使用的是公開檔案，其結果已由其他工具獨立讀取：

- 來自 DFIRArtifactMuseum 的 Windows 11 Pro 22H2 檔案，取自 Andrew Rathbun 撰文時所用的 VM，已與他的
  PCAParser 比對：全部 231 列，每個欄位都相同。
- plaso 的測試檔案，已與 plaso 的 PCA 剖析器比對。
- 依 Sygnia 的研究為測試而撰寫的檔案：一個 CP-1252 路徑、在 CP-1252 以外的字元處被截斷的一行、CRLF
  行尾、每種類型各一筆一般資料庫記錄、被截短的行、不存在的日期，以及一個空白檔案。

## 延伸資訊 { #further-details }

- [應用程式相容性](appcompat.md)：程式相容性助理的登錄資料
- [Amcache](amcache.md)：程式 ID 及其雜湊
- [Sygnia: Diving into the new Windows 11 PCA artifact](https://www.sygnia.co/blog/new-windows-11-pca-artifact/)
- [AboutDFIR: New Windows 11 Pro (22H2) Evidence of Execution Artifact](https://aboutdfir.com/new-windows-11-pro-22h2-evidence-of-execution-artifact/)
- [PCAParser](https://github.com/AndrewRathbun/PCAParser)
- [plaso 的 PCA 剖析器](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/winpca.py)
