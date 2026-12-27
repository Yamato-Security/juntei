# 診斷資料（EventTranscript.db） { #diagnostic-data-eventtranscriptdb }

## 資料庫記錄的內容 { #what-the-database-records }

Windows 透過「Connected User Experiences and Telemetry」服務（`DiagTrack`）將診斷資料傳送給 Microsoft。
在「設定」>「隱私權與安全性」>「診斷與意見反應」的「檢視診斷資料」底下啟用 **開啟診斷資料檢視器** 後，
該服務還會將每個事件的副本保存在 SQLite 資料庫 `EventTranscript.db` 中，供「診斷資料檢視器」應用程式顯示。
此設定預設為關閉，因此大多數電腦上都沒有這個資料庫。

每個事件都有名稱（例如 `Win32kTraceLogging.AppInteractivitySummary` 或
`Microsoft.NotepadApp.ProcessLaunchStart`）、時間、該事件所涉及之使用者的 SID（系統事件則為空）、記錄該事件
的二進位檔、產生者（Windows、Microsoft Edge 等），以及 JSON 酬載：`data` 保存事件本身的欄位，`ext` 則保存
其來源的裝置、作業系統、應用程式與使用者。隱私權標籤將事件分類：Browsing History、Product and Service
Usage、Product and Service Performance、Software Setup and Inventory、Device Connectivity and Configuration
等。調查中可運用的事件包括：

- `Win32kTraceLogging.AppInteractivitySummary`：位於前景的應用程式，依應用程式 ID 與版本列出其
  `AggregationStartTime`、取得焦點的時間長度，以及鍵盤、滑鼠與其他輸入的秒數；
- Microsoft Edge 的 `…HistoryJournal…` 事件（標籤為 Browsing History）：瀏覽過的網頁，附有
  `navigationUrl`、網頁標題、索引標籤與參照網址；
- 應用程式啟動（`Microsoft.NotepadApp.ProcessLaunchStart` 等）、軟體安裝與更新事件，以及裝置與其驅動程式。

<span class="evidence-strength">最佳結論：</span>遙測用戶端依其自身的時鐘，在事件時間記錄了這個事件與這份
酬載。事件能說明什麼，取決於其產生者與酬載：許多事件是定期的摘要或狀態報告，而不是操作。

## 位置與收集 { #location-and-collection }

```text
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db-wal
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db-shm
```

此資料庫只在檢視器開啟期間存在：關閉檢視器會刪除資料庫。服務以 SQLite 的預寫式記錄（WAL）模式持續開啟它，
因此在 SQLite 將最新的事件複製到資料庫檔案之前，這些事件只存在於 `EventTranscript.db-wal` 中。請務必收集
`-wal` 檔案；`-shm` 檔案只是記錄檔的索引，並不需要。請從磁碟區陰影複製中複製這些檔案，或使用能讀取鎖定
檔案的收集器。目錄輸入與 `auto-parse` 會讀取任何深度中的每一個 `EventTranscript.db`，連同其旁的檔案；
單一資料庫請使用 `-f`。

相關設定位於登錄檔中：`HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Diagnostics\DiagTrack\EventTranscriptKey`
（檢視器開啟期間 `EnableEventTranscript` 為 1），診斷資料層級則位於
`HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\DataCollection`（選用診斷資料時 `AllowTelemetry`
為 3）。Juntei 不讀取這些設定。

## 分析注意事項 { #analyst-cautions }

- `Time` 是事件的 `timestamp` 資料行，為以 UTC 表示的 FILETIME。在測試過的每一個資料庫中，它都與酬載的
  `time` 是同一時刻。不過，它是遙測用戶端的時鐘，可能與系統時鐘不同：在一台曾暫停後再繼續執行的實驗室 VM
  上，每個事件時間都比系統時鐘落後 4 天又 10 小時，原因是 Windows 在每次繼續執行後將系統時鐘往前調整，
  而遙測用戶端的時鐘並未跟著調整。在依賴這些時間之前，請先將幾個事件與其他來源比對。
  `AppInteractivitySummary` 事件有助於比對：其時間是彙總期間的結束，因此其 `AggregationStartTime` 加上
  `AggregationDurationMS` 應接近事件時間；而在實驗室 VM 的資料庫中，其 `AggregationStartTime` 來自系統時鐘。
- 根據預設，資料庫最多保存 1 GB 或 30 天的事件（以先達到者為準），較舊的事件會被移除（依據 Microsoft 的
  診斷資料檢視器文件；檢視器應用程式可以變更這些上限）。`TelClientSynthetic.EventTranscriptEnabled_0`
  記錄了檢視器開啟的時間：在實驗室 VM 上，它是第一個事件。
- 系統事件的 `UserSID` 為空。知名 SID 會在 `User` 中顯示名稱；本機或網域帳戶的 SID 不會解析為名稱，因為
  資料庫中並未保存名稱。酬載中的 `ext.user.localId` 與 `ext.device.localId` 是遙測用的使用者與裝置識別碼，
  而不是名稱。
- `LoggingBinary` 是記錄該事件的程式或 DLL（`svchost.exe` 中的服務為 `svchost_?<dll>?`，封裝應用程式為
  套件完整名稱，Windows 不知道時為 `?unknown?`）。它不一定是事件所描述的程式：請閱讀酬載。
- 標籤取自資料庫本身的資料表（`event_tags` 與 `tag_descriptions`），若資料庫中有英文名稱，則使用英文。
- 酬載會以其原本的 JSON 物件保留。不是 JSON 物件或長度超過 1 MiB 的酬載會以文字保留（截斷至 1 MiB），
  並在 `Problems` 中指名。
- `-wal` 檔案會保留頁面的舊版本。殘留在其中或可用空間中的已刪除事件，會以 `Status` 為 `Deleted` 復原，
  並附上信賴度與找到它的位置。仍在資料表中之事件的副本不會寫出；依資料表結構擷取出、但沒有時間的記錄會被
  省略，並計入該資料庫的問題中。

## 使用 Juntei 剖析 { #parse-with-juntei }

```text
Usage: juntei parse-sqlite event-transcript <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for EventTranscript.db
  -f, --file <FILE>      File path to EventTranscript.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite event-transcript -d EventTranscript -o event-transcript.csv
juntei parse-sqlite event-transcript -f EventTranscript.db -t jsonl \
  | jq 'select(.EventName | test("HistoryJournal")) | {Time, url: .Payload.data.navigationUrl}'
```

CSV 是預設檔案格式。指定 `-t csv`、`-t json` 或 `-t jsonl` 而不指定 `-o` 時，記錄會寫至標準輸出。兩個選項
都不指定時，只顯示摘要。加入 `-C` 可覆寫現有輸出。即使使用 `-C`，輸出也絕不會寫入並覆蓋資料庫或其 `-wal`
或 `-shm` 檔案。

Juntei 不依賴 SQLite 讀取資料庫，也不會變更它，並如同 SQLite 一樣套用其 `-wal` 檔案中已認可的訊框。它為
`events_persisted` 的每一個資料列各寫入一筆記錄，並從對應的資料表取得其產生者、提供者群組、標籤與類別，接著
寫入復原的已刪除事件。資料行是依名稱找出的，因此 `user_version` 11（`producer_id_text`）與 12
（`producer_id_name`）的產生者名稱都能讀取，而沒有查閱資料表的資料庫則會保留其 ID。每個資料庫最多讀取
5,000,000 個事件。

摘要會統計資料庫數（以及其中套用了 `-wal` 檔案的數量）、事件數、事件名稱數、各產生者的事件數、使用者 SID
數、事件時間的範圍、沒有時間的事件數、復原的已刪除事件數、來自未認可或無效記錄訊框的資料列數，以及問題數。
`-wal` 檔案遺失、無法讀取或已損毀的資料庫會被回報，並盡可能讀取。名為 `EventTranscript.db` 但並非此資料庫
的檔案會被回報並略過；其他資料庫仍會照常讀取。

## 輸出欄位 { #output-fields }

| 欄位 | 判讀 |
|---|---|
| `SourceFile` | 所讀取的資料庫，為相對於輸入目錄的路徑；使用 `-f` 時則為其檔名。 |
| `Status` | `Live` 表示現存的資料列，`Deleted` 表示復原的已刪除資料列。`Uncommitted` 來自未提交的交易，`InvalidWAL` 來自無效的日誌訊框。後兩者會保留在匯出結果中，但不計入刪除筆數，也不列入 `super-timeline`。 |
| `Time` | 事件的時間（UTC），取自 `timestamp`，依遙測用戶端的時鐘。 |
| `EventName`、`EventNameHash` | `full_event_name`（提供者名稱與事件名稱）及其雜湊，標籤資料表使用此雜湊。 |
| `Producer`、`ProducerID` | 取自 `producers` 的產生者名稱（Windows、Microsoft Edge 等）及其 ID。 |
| `ProviderGroupGUID`、`ProviderGroupID` | 取自 `provider_groups` 的提供者群組 GUID 及其 ID。 |
| `LoggingBinary`、`FriendlyLoggingBinary` | 記錄該事件的二進位檔及其易記名稱，已去除部分資料列結尾的 NUL 字元。 |
| `UserSID`、`User`、`UserSource` | 依原樣儲存的事件所涉及之 SID。`User` 只為知名 SID 顯示名稱（`UserSource` 為 `WellKnownSID`）；其他 SID 則為空。 |
| `Tags` | 事件的隱私權標籤，取自 `event_tags` 與 `tag_descriptions`（在 CSV 中以 `, ` 分隔）。沒有描述的標籤保留其編號。 |
| `Categories` | 事件的類別，取自 `event_categories` 與 `categories`（若資料庫中有）。 |
| `EventKeywords`、`IsCore`、`CompressedPayloadSize` | 依原樣儲存：事件的關鍵字位元、是否為核心事件，以及傳送時酬載的壓縮後大小。 |
| `Payload` | JSON 酬載：在 CSV 中為精簡的 JSON 文字，在 JSON 與 JSONL 中為物件本身。不是 JSON 物件或過長時為文字（請參閱 `Problems`）。 |
| `RowID` | 事件的資料列 ID。 |
| `OtherColumns` | 該資料列中未判讀且有值的資料行（`extra1` 至 `extra3`）。 |
| `Confidence`、`RecoveredFrom`、`LostColumns` | 對復原的資料列而言：其與資料表比對的確定程度、其記錄的所在位置（頁面、位移、可用空間或較舊的 `-wal` 訊框），以及值已遺失的資料行。 |
| `Problems` | 不是時間的時間、不在其資料表中的 ID、不是 JSON 物件或遭截斷的酬載，以及損毀。請勿隱藏。 |

時間為 0 時欄位為空；不是 1980 年之後之 FILETIME 的時間，會從其欄位中省略，並在 `Problems` 中指名。JSON 與
JSONL 以相同順序保留相同的欄位，但值帶有型別：數字維持為數字，缺少的值為 `null`。`Tags`、`Categories` 與
`LostColumns` 是清單，`Payload` 與 `OtherColumns` 是物件。`auto-parse -Z` 會轉換 `Time`，酬載則維持原樣。

## 時間軸行為 { #timeline-behavior }

`auto-parse` 會將記錄儲存為 `SystemInformation/EventTranscript.csv`（或 `.json`／`.jsonl`），並加入合併的
`-j` 時間軸。`super-timeline` 會為每一個有時間的事件各產生一個時間軸事件：

| 欄位 | 事件 |
|---|---|
| `Time` | `Diagnostic data event (<event name>)` |

其類型為 `recorded_activity`。事件的路徑是記錄的二進位檔，其使用者是知名 SID 的名稱，若無則為 SID。酬載只
保留在剖析輸出中。沒有時間的事件會保留在剖析輸出中，並計為無時間的記錄。

## 調查策略 { #investigation-strategy }

1. 先檢查時鐘：將第一個與最後一個事件的時間與收集時間比對，並將 `AppInteractivitySummary` 事件的
   `AggregationStartTime` 與其事件時間比對。
2. 將 `Tags` 篩選為 Browsing History，並從 `Payload.data.navigationUrl` 判讀 Edge 瀏覽過的網頁。
3. 從 `AppInteractivitySummary` 事件判讀位於前景的應用程式、持續多久、有多少輸入，並從應用程式啟動事件找出
   啟動過的程式。
4. 查看 `Tags` 為 Software Setup and Inventory 的事件，找出安裝、更新或移除的軟體。
5. 以 [網頁瀏覽器](browser.md)、[Windows 時間軸](activities-cache.md)、[SRUM](srum.md)、
   [Prefetch](prefetch.md) 與事件記錄佐證。

## 測試過的版本 { #tested-versions }

- Plaso 的公開資料庫：Windows 10 組建 19041，`user_version` 11，2,526 個 Windows 與 Microsoft Edge 的事件；
  其值與 Plaso 的測試一致。
- 實驗室 VM 的資料庫：Windows 11 組建 26300，`user_version` 12，連同其 `-wal` 檔案。其中六個事件已收錄於
  測試中，識別碼已替換。
- 合成資料庫：兩種語言的標籤、類別、指向不存在項目的產生者與提供者群組、不是 JSON 或過長的酬載、缺少的時間、
  已刪除與未認可的事件、沒有查閱資料表的事件資料表，以及損毀、遺失與其他種類的檔案。

結果已與 Python `sqlite3` 模組的獨立讀取結果比較。請參閱[剖析器驗證](../resources/validation.md#diagnostic-data)。

## 延伸資訊 { #further-details }

- [Microsoft — 診斷資料檢視器概觀](https://learn.microsoft.com/en-us/windows/privacy/diagnostic-data-viewer-overview)
- [SQLite — 預寫式記錄](https://www.sqlite.org/wal.html)
- [Plaso — EventTranscript 剖析器](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_eventtranscript.py)
