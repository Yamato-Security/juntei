# BITS 工作 { #bits-jobs }

## 佇列記錄了什麼 { #what-the-queue-records }

Background Intelligent Transfer Service（BITS）會代替程式在背景下載與上傳檔案：Windows Update、Microsoft Edge、Defender 和許多其他程式都會使用它，`bitsadmin` 與 PowerShell 的 `Start-BitsTransfer` 也是如此。每個傳輸都是一個**工作**，包含一個或多個**檔案**。BITS 將其佇列保存在 ESE 資料庫 `qmgr.db` 中：每個工作在 `Jobs` 資料表中佔一列，每個檔案在 `Files` 資料表中佔一列，每一列都由一個 GUID 與一筆二進位記錄組成。

工作包含其名稱、描述、類型（下載、上傳或上傳回覆）、狀態、優先順序、擁有者的 SID、建立該工作的程式、一個選用的通知命令列（工作完成或失敗時，BITS 會以擁有者身分執行它）、Proxy 設定、錯誤、重試設定，以及三個時間：工作建立、最後修改與傳輸完成的時間。檔案包含其 URL、本機路徑、暫存檔名稱、大小、位元組範圍，以及檔案在來源端的時間。

攻擊者會利用 BITS 下載工具，或在之後再次執行程式：通知命令列會在工作完成或失敗時執行，而工作可以等待好幾天（MITRE ATT&CK [T1197](https://attack.mitre.org/techniques/T1197/)）。

<span class="evidence-strength">最佳結論：</span>某個以擁有者身分執行的程式在建立時間將該檔案的傳輸排入佇列，而在 BITS 最後一次儲存時，工作的狀態、大小與錯誤即為輸出所示。目前工作中的通知命令列會在工作結束時執行。佇列不會記錄通知程式是否已經執行過。

## 位置與收集 { #location-and-collection }

```text
C:\ProgramData\Microsoft\Network\Downloader\qmgr.db
C:\ProgramData\Microsoft\Network\Downloader\edb.log, edb00001.log, ..., edb.chk, edbres*.jrs
```

請收集整個 `Downloader` 資料夾。BITS 會持續開啟資料庫，因此從執行中電腦複製的副本通常處於 dirty 狀態：其最新的變更只存在於旁邊的交易記錄檔（`edb*.log`）與檢查點（`edb.chk`）中。`parse-ese bits` 會在記憶體中重播它們，與所有 `parse-ese` 命令相同；請參閱 [ESE 交易記錄重播](../commands/ese-recover.md)。目錄輸入與 `auto-parse` 會找出每個 `qmgr.db`，而磁碟映像的暫存作業也會一併複製其記錄檔。

Windows Vista 至 8.1（以及 Server 2008 至 2012 R2）將佇列保存在另一種格式的 `qmgr0.dat` 與 `qmgr1.dat` 中。`parse-ese bits` 目前尚不讀取這些檔案：搜尋目錄時，會將它們列為未讀取的檔案，然後繼續處理。

## 分析注意事項 { #analyst-cautions }

- **已完成的工作會離開佇列。** 建立工作的程式在完成或取消工作時，工作就會被移除，因此目前的工作是仍在等待、失敗中、已暫停，或已傳輸但尚未確認的工作。工作的較早版本與已移除工作的記錄可能仍留在資料庫檔案中：Juntei 會將它們擷取（carving）出來，並寫成 `Carved` 記錄。
- **狀態以最後一次儲存時為準。** BITS 在工作的狀態改變時寫入工作，而不是在每次屬性變更時寫入：新的描述可能要等到之後的儲存才會出現。在測試中，處於暫時性錯誤的工作儲存為 `Queued`，因此暫時性錯誤狀態可能永遠不會出現。
- **大多數工作都是正常的。** Windows Update、Edge 與其他更新程式每天都會使用 BITS。請留意通知命令列、由 `bitsadmin.exe` 或 `powershell.exe` 建立的工作、連往 IP 位址或陌生主機的 URL，以及位於使用者資料夾、`Temp` 或 `ProgramData` 資料夾中的本機路徑。
- **擁有者以 SID 記錄。** Juntei 會在 `User` 中列出知名帳戶（SYSTEM、LOCAL SERVICE、NETWORK SERVICE）的名稱。其他 SID 請在 SAM、`ProfileList` 機碼或 Active Directory 中查詢。通知命令列會以擁有者身分執行。
- **建立者是最初的程式。** `CreatorProgram` 是建立工作的程式；之後變更工作的程式不會被記錄。
- **擷取的記錄是一個版本，而不是工作本身。** 擷取的工作會顯示該版本的欄位與時間，並列出當時其檔案的 GUID。Juntei 絕不會以 GUID 將它與檔案結合：請手動比對 `FileID` 值，並與相同 `JobID` 的目前工作比較。
- **可用空間中也有其他程式的記錄。** 沒有對應工作的擷取檔案記錄（例如舊的 Edge 更新）相當常見。它們只能說明某個檔案曾被傳輸，無法說明是何時傳輸。
- **自訂標頭經過加密。** BITS 會以 DPAPI 保護工作的自訂 HTTP 標頭；`CustomHeaders` 只會說明工作是否有自訂標頭。
- **來源時間是伺服器的時間。** `SourceFileTime` 是伺服器為下載的檔案提供的時間；若為上傳，則是本機檔案的最後寫入時間。它並不代表這部電腦上的活動。
- **時間為 UTC。** 所有時間都是 UTC 的 FILETIME。
- **在 Windows 11 上測試。** 記錄的配置並未公開記載，是在 Windows 11（組建 26300）上分析並驗證的。若其他版本的某個欄位配置不同，該筆記錄的讀取會在此停止，但會保留已讀取的內容，並在 `Problems` 中說明停止的位置。

## 使用 Juntei 剖析 { #parse-with-juntei }

```text
Usage: juntei parse-ese bits <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find qmgr.db files
  -f, --file <FILE>      Parse one qmgr.db
      --no-log-replay    Read a dirty qmgr.db as it is

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-ese bits -d evidence/ -o bits.csv
juntei parse-ese bits -f qmgr.db -t jsonl | jq 'select(.NotifyCommandLine != null)'
juntei parse-ese bits -f qmgr.db -t jsonl | jq 'select(.Record == "Current") | {JobName, State, RemoteName, LocalName}'
```

使用 `-o` 儲存預設的 CSV 檔案。未指定輸出檔案時，使用 `-t json` 或 `-t jsonl` 將記錄寫到標準輸出。其他情況下，終端機會顯示目前及雕復的工作與檔案、依狀態及擁有者統計的目前工作數，以及前 20 個不重複的通知命令。使用 `-C` 可覆寫現有報告。Juntei 會保護輸入資料庫、相關交易記錄及搜尋目錄時找到的舊版佇列。若讀不到任何記錄，會保留原有報告。

Juntei 會為每個工作的每個檔案寫入一筆記錄，並在每筆記錄中重複該工作的欄位；沒有檔案的工作則寫入一筆記錄。先寫入目前的工作，依資料表順序排列，其檔案則依工作列出的順序排列；接著依在資料庫檔案中出現的順序寫入擷取的工作，然後是沒有任何工作列出的目前檔案，最後依在資料庫檔案中出現的順序寫入擷取的檔案。內容相同的擷取記錄只會寫入一次，與目前記錄相同的副本則會略過。損毀不會中斷執行：無法讀到結尾的記錄仍會保留已讀取的部分，並由 `Problems` 說明讀取停止的位置。

## 輸出欄位 { #output-fields }

| 欄位 | 判讀 |
|---|---|
| `CreationTime` | 工作建立的時間（UTC，RFC 3339）。 |
| `ModificationTime` | 工作最後一次變更的時間（UTC）。 |
| `TransferCompletionTime` | 工作的所有檔案都傳輸完成的時間（UTC）。在此之前為空。 |
| `JobName` | 程式所設定的工作顯示名稱。 |
| `Description` | 工作的描述。 |
| `JobID` | 工作的 GUID，格式與 `bitsadmin` 顯示的相同。 |
| `JobType` | `Download`、`Upload` 或 `UploadReply`。 |
| `State` | `Queued`、`Connecting`、`Transferring`、`Suspended`、`Error`、`TransientError`、`Transferred`、`Acknowledged` 或 `Cancelled`。 |
| `Priority` | `Foreground`、`High`、`Normal` 或 `Low`。 |
| `OwnerSID` | 工作擁有者的 SID。 |
| `User` | 知名 SID 的擁有者名稱。 |
| `OwnerIntegrity` | BITS 為擁有者權杖記錄的完整性層級：`Low`、`Medium`、`High`、`System` 等，或以十六進位表示的 RID。 |
| `OwnerElevated` | 擁有者的權杖是否已提升權限。 |
| `CreatorProgram` | 建立該工作的程式。 |
| `NotifyCommandLine` | 工作完成或失敗時 BITS 執行的命令。BITS 經常在參數開頭再次儲存程式：此時本欄只有參數，否則為程式後接參數。 |
| `NotifyProgram`、`NotifyParameters` | 依儲存原樣的通知程式及其參數。 |
| `NotifyFlags` | 工作何時發出通知：`JobTransferred`、`JobError`、`Disable`、`JobModification`、`FileTransferred`、`FileRangesTransferred` 或 `None`。 |
| `FileCount` | 工作列出的檔案數量。 |
| `FileIndex` | 檔案在工作清單中的位置，從 1 開始。 |
| `FileID` | 檔案的 GUID。擷取的檔案只有在其周圍的資料庫資料列仍存在時才會有此值。 |
| `RemoteName` | 遠端檔案的 URL 或 UNC 路徑（上傳時為目的地）。 |
| `LocalName` | 本機檔案。 |
| `TempName` | BITS 下載時寫入、完成後再重新命名的暫存檔（`BIT*.tmp`）。 |
| `BytesTotal` | 檔案的大小。BITS 尚不知道大小時為空。 |
| `BytesTransferred` | 已傳輸的位元組數。 |
| `Ranges` | 要下載的位元組範圍，格式為 `offset:length`（`eof` 表示到結尾）。下載整個檔案時為空。 |
| `SourceFileTime` | 下載時為遠端檔案的最後寫入時間，上傳時為本機檔案的最後寫入時間（UTC）。 |
| `VolumePath` | 本機檔案所在的磁碟區，以磁碟區 GUID 路徑表示。 |
| `ReplyFile` | 上傳回覆工作的回覆檔案。 |
| `HttpMethod` | `GET`，上傳時為 `BITS_POST`。 |
| `ProxyUsage` | `Preconfig`（系統的設定）、`NoProxy`、`Override` 或 `AutoDetect`。 |
| `ProxyList`、`ProxyBypassList` | `Override` 時使用的 Proxy，以及略過 Proxy 的主機。 |
| `CustomHeaders` | 工作是否有自訂 HTTP 標頭（以加密方式儲存，不會顯示內容）。 |
| `ACL-Flags` | BITS 會複製檔案安全性描述元的哪些部分：`Owner`、`Group`、`Dacl`、`Sacl` 或 `None`。 |
| `ErrorCode` | 工作的最後一個錯誤，為 HRESULT，例如 `0x80072EE2`（逾時）。 |
| `ErrorContext` | 錯誤發生的位置：`LocalFile`、`RemoteFile`、`GeneralTransport`、`RemoteApplication` 等。 |
| `TransientErrorCount` | 工作發生暫時性錯誤的次數。 |
| `RetryDelay` | 發生暫時性錯誤後，BITS 在重試前等待的秒數。 |
| `NoProgressTimeout` | 持續沒有進度多少秒後，暫時性錯誤會變成錯誤。 |
| `MaxDownloadTime` | 工作可花在傳輸上的秒數。 |
| `TransferPolicy` | 工作可在哪些網路費用狀態下傳輸，以十六進位的 `BITS_COST_STATE` 旗標表示（`0x800000FF`：一律傳輸）。 |
| `Record` | `Jobs` 或 `Files` 資料表中的資料列為 `Current`，從檔案位元組中找到的記錄為 `Carved`。 |
| `Page` | 資料列或擷取記錄所在的資料庫頁面。 |
| `Offset` | 擷取記錄在檔案中的起始位置。 |
| `SourceFile` | 資料庫，為相對於輸入目錄的路徑。 |
| `Problems` | 無法讀到結尾的記錄、GUID 與其記錄中 GUID 不同的資料列、沒有任何工作列出的檔案，或缺少資料列的工作檔案。請勿隱藏。 |

JSON 與 JSONL 保留相同的欄位：大小、數量、秒數、`Page` 與 `Offset` 為數字，`OwnerElevated` 與 `CustomHeaders` 為布林值，`Ranges` 為清單，空值為 `null`。

## 時間軸行為 { #timeline-behavior }

`auto-parse` 會將記錄儲存為 `NetworkActivity/BitsJobs.csv`（或 `.json`／`.jsonl`），並加入合併的 `-j` 時間軸。`super-timeline` 會為每筆記錄產生最多三個事件，分別位於工作的 `CreationTime`（`BITS job created`）、`ModificationTime`（`BITS job last modified`）與 `TransferCompletionTime`（`BITS job transfer completed`），以 URL 作為路徑，並以擁有者作為使用者。`SourceFileTime` 則保留在詳細資料中。擷取的記錄會在事件 ID 中保留其位移，因此其事件絕不會與目前工作的事件合併。

## 調查策略 { #investigation-strategy }

1. 閱讀摘要中目前與擷取的通知命令列，並找出它們執行的程式。
2. 篩選由 `bitsadmin.exe`、`powershell.exe` 或其他非更新程式建立的工作，以及連往 IP 位址或不尋常主機的 URL。
3. 在 `$MFT`、USN Journal 與 Defender 的歷程記錄中確認檔案的去向（`LocalName`、`TempName`），並計算仍存在之檔案的雜湊。
4. 比較擷取的記錄與目前的工作：其中可能有已移除的工作，或較早的 URL 或命令列。
5. 將時間與 `Microsoft-Windows-Bits-Client/Operational` 事件記錄（事件 3、59 與 60：工作建立、傳輸開始與停止）以及 `bitsadmin.exe` 的處理程序建立事件相互比對。

## 測試過的版本 { #tested-versions }

測試使用一個真實的 Windows 11（組建 26300）佇列，其中含有為此目的建立的 16 個工作：SYSTEM 與 NETWORK SERVICE 的工作、上傳與上傳回覆、一個通知命令列、透過 Proxy 傳輸的多個檔案、已傳輸、失敗與已暫停的工作，以及非 ASCII 名稱；可用空間中還有這些工作的較早版本與舊的 Edge 下載。共有 568 個值與 `Get-BitsTransfer` 和 `bitsadmin` 對相同工作的回報相符，另一套獨立的讀取也得到相同的記錄。以 Windows 本身的 ESE 建立的合成 dirty 佇列，讀取結果與 Windows 復原後的讀取結果相同。Mandiant 的 BitsParser 在其配置所能涵蓋的範圍內讀取到相同的值。尚未測試 Windows 10 的佇列。請參閱 [剖析器驗證](../resources/validation.md#bits-jobs)。

## 延伸資訊 { #further-details }

- [CryptnetUrlCache](cryptnet-url-cache.md)：CryptoAPI 與 `certutil` 下載的內容
- [Persistence Hunter](../commands/persistence-hunter.md)：擷取 BITS 通知命令列
- [Microsoft: Background Intelligent Transfer Service](https://learn.microsoft.com/en-us/windows/win32/bits/background-intelligent-transfer-service-portal)
- [Microsoft: BG_JOB_STATE](https://learn.microsoft.com/en-us/windows/win32/api/bits/ne-bits-bg_job_state)
- [Microsoft: IBackgroundCopyJob2::SetNotifyCmdLine](https://learn.microsoft.com/en-us/windows/win32/api/bits1_5/nf-bits1_5-ibackgroundcopyjob2-setnotifycmdline)
- [Microsoft: bitsadmin](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/bitsadmin)
- [MITRE ATT&CK: BITS Jobs (T1197)](https://attack.mitre.org/techniques/T1197/)
- [BitsParser](https://github.com/fireeye/BitsParser)
