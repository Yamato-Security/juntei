# Windows 時間軸（ActivitiesCache.db） { #windows-timeline-activitiescachedb }

## 資料庫記錄的內容 { #what-the-database-records }

Windows 10 1803 版新增了時間軸，也就是工作檢視在開啟的視窗下方所顯示的活動歷程記錄。Connected Devices Platform 使用者服務（`CDPUserSvc`）會將「活動」記錄在 SQLite 資料庫 `ActivitiesCache.db` 中，每個登入該電腦的帳戶各有一個：

- 開啟的應用程式、檔案或網頁（`ActivityType` 5，`Open`），若應用程式有回報，還會附上文件的路徑與內容 URI；
- 位於前景、正在使用中的應用程式（`ActivityType` 6，`AppInUse`），附有其開始、結束，以及使用者實際在其中操作的秒數；
- 複製或貼上（`ActivityType` 16，`CopyPaste`），若使用雲端剪貼簿，還會保存所複製的文字本身（`ActivityType` 10，`Clipboard`）；
- Windows 保存在其中的設定（`ActivityType` 11，`Settings`），例如夜間光線、手寫筆與快速設定，以二進位酬載保存。

`Activity` 資料表保存活動。`ActivityOperation` 保存排入佇列、等待上傳至帳戶雲端的變更：每一筆排入佇列的插入、更新或刪除各占一列。`Activity_PackageId` 列出可用來找到各活動的應用程式名稱。

開啟「將我的活動歷程記錄傳送給 Microsoft」時，活動會被上傳，而該帳戶其他裝置的活動也會下載到這個資料庫。Microsoft 於 2021 年 7 月停止上傳 Microsoft 帳戶的新活動；公司或學校帳戶則持續同步。Windows 11 沒有時間軸檢視，其 2024 年 1 月的更新（KB5034204）從 Windows 11 22H2 與 23H2 移除了傳送活動歷程記錄的選項。Windows 11 仍會寫入此資料庫，但記錄較少，保存時間也較短。

<span class="evidence-strength">最佳結論：</span>帳戶的活動歷程記錄曾記錄該活動，連同所記錄的應用程式、文件與時間。從同一帳戶的另一部裝置同步而來的活動也會出現在資料庫中：僅憑其存在，並不能證明在取得該資料庫的電腦上曾執行任何東西。

## 位置與收集 { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db-wal
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db-shm
```

帳戶資料夾的名稱代表帳戶：本機帳戶為 `L.<name>`，公司或學校（Microsoft Entra ID）帳戶為 `AAD.<identifier>`，Microsoft 帳戶則為一個識別碼。一個設定檔可能包含數個這類資料夾。

資料庫採用 SQLite 的預寫式記錄（WAL）模式，使用者登入期間服務會持續開啟它。在 SQLite 將最新的變更複製到資料庫檔案之前，這些變更只存在於 `ActivitiesCache.db-wal` 中；在 Windows 11 上，檔案本身可能只是一個空白頁面，所有資料表都位於 `-wal` 檔案中。請務必一併收集資料庫旁的 `-wal` 檔案；`-shm` 檔案只是記錄檔的索引，讀取時並不需要。目錄輸入與 `auto-parse` 會讀取任何深度中的每一個 `ActivitiesCache.db`，連同其旁的檔案；單一資料庫請使用 `-f`。

## 分析注意事項 { #analyst-cautions }

- 同步而來的活動可能來自該帳戶的另一部裝置。`PlatformDeviceID` 識別記錄該活動的裝置：在從未同步的電腦上，每個活動都帶有相同的值。`CreatedInCloud` 設有時間，表示該記錄曾經過帳戶的雲端。`IsLocalOnly` 為 1 表示該活動只保存在這部裝置上，從未上傳。
- `Open` 活動的 `StartTime` 是應用程式回報該活動的時間，通常是開啟檔案或網頁的時間。`AppInUse` 活動的 `EndTime` 結束一段位於前景的期間，此期間可能包含短暫的中斷（酬載中的 `MergedGap`，範例中為 600 秒）。`ActiveDurationSeconds` 計算使用者在此期間實際操作的秒數，可能短於 `EndTime` 減去 `StartTime`。
- `LastModifiedTime` 與 `LastModifiedOnClient` 分別是服務以及記錄該活動的裝置最後一次變更該記錄的時間。使用中的活動在持續期間會不斷更新，因此這些時間接近其結束，而非其開始。
- `ExpirationTime` 是 Windows 刪除該記錄的時間。它通常晚於其他時間：在範例中，開啟的檔案與使用中的應用程式為活動後 30 天，複製與貼上為 7 天，設定則為數年。過期的記錄會被刪除，因此開啟的檔案與使用中的應用程式大約只涵蓋最近 30 天。
- Windows 殼層會記錄每一個啟動並使用過的程式。開啟的檔案與網頁只會出現在會回報它們的應用程式上，例如記事本、Office 與舊版 Edge。
- `Clipboard` 活動保存所複製的文字，其中可能包含密碼或其他敏感資料。
- `App` 是所記錄的應用程式識別碼。以已知資料夾 GUID 開頭的路徑（`{1AC14E77-…}\notepad.exe`）會在 `AppPath` 中解析為該資料夾的預設路徑（`%windir%\system32\notepad.exe`）；實際的資料夾可能不同。
- `ActivityStatus` 為 3，以及待處理的 `OperationType` 為 3（`Deleted`），表示一項尚未完成的刪除。
- `-wal` 檔案會保留頁面的舊版本。殘留在其中或可用空間中的已刪除 `Activity` 與 `ActivityOperation` 資料列，會以 `Status` 為 `Deleted` 的資料列復原，並附上信賴度與找到它的位置。仍在資料表中之活動的較早版本（例如使用期間延長之前的狀態）不會寫出。復原的信賴度通常為 `Low`，因為 GUID 資料行保存的是位元組，而 SQLite 並不預期在宣告為 `GUID` 的資料行中出現位元組。

## 使用 Juntei 剖析 { #parse-with-juntei }

```text
Usage: juntei parse-sqlite activities-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows Timeline databases
                         (ActivitiesCache.db)
  -f, --file <FILE>      File path to one ActivitiesCache.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite activities-cache -d Users -o timeline-activities.csv
juntei parse-sqlite activities-cache -f ActivitiesCache.db -t jsonl \
  | jq 'select(.ActivityTypeName == "Open") | {StartTime, App, DisplayText, Description}'
```

CSV 是預設檔案格式。指定 `-t csv`、`-t json` 或 `-t jsonl` 而不指定 `-o` 時，記錄會寫至標準輸出。兩個選項都不指定時，只顯示摘要。加入 `-C` 可覆寫現有輸出。即使使用 `-C`，輸出也絕不會寫入並覆蓋資料庫或其 `-wal` 或 `-shm` 檔案。

Juntei 不依賴 SQLite 讀取資料庫，也不會變更它，並如同 SQLite 一樣套用其 `-wal` 檔案中已認可的訊框。它為每一個 `Activity` 資料列與每一個 `ActivityOperation` 資料列各寫入一筆記錄，並附上同一活動的 `Activity_PackageId` 資料列，接著寫入復原的已刪除資料列。資料表及其資料行是依名稱找出的，因此資料行較少的舊版 Windows 10 結構描述，以及資料行較多的新版結構描述都能讀取；它不判讀的資料行，其值會保留在 `OtherColumns` 中。

摘要會統計資料庫數（以及其中套用了 `-wal` 檔案的數量）、帳戶數、活動數、待處理作業數與復原的已刪除資料列數、各類型的活動數、僅限本機的活動數、在雲端建立的活動數、裝置識別碼數、開始時間的範圍、沒有任何時間的記錄數，以及問題數。`-wal` 檔案遺失、無法讀取或已損毀的資料庫會被回報，並盡可能讀取。名為 `ActivitiesCache.db` 但並非時間軸資料庫的檔案會被回報並略過；其他資料庫仍會照常讀取。

## 輸出欄位 { #output-fields }

| 欄位 | 判讀 |
|---|---|
| `SourceFile` | 所讀取的資料庫，為相對於輸入目錄的路徑；使用 `-f` 時則為其檔名。 |
| `User`、`UserSource` | 使用者：資料庫路徑中的設定檔資料夾（`ProfilePath`），否則為 `L.<name>` 帳戶資料夾中的名稱（`AccountFolder`）。 |
| `AccountFolder` | `ConnectedDevicesPlatform` 中存放該資料庫的資料夾：`L.<name>`、`AAD.<identifier>` 或 Microsoft 帳戶識別碼。 |
| `RecordType` | `Activity` 或 `ActivityOperation`（排入佇列等待上傳的變更）。 |
| `Status` | `Live` 表示現存的資料列，`Deleted` 表示復原的已刪除資料列。`Uncommitted` 來自未提交的交易，`InvalidWAL` 來自無效的日誌框架。後兩者會保留在匯出結果中，但不計入刪除筆數，也不列入 `super-timeline`。 |
| `StartTime`、`EndTime` | 活動開始與結束的時間（UTC）。未設定時 `EndTime` 為空。 |
| `ActiveDurationSeconds` | 酬載中的 `activeDurationSeconds`：使用者在使用中的應用程式內實際操作的秒數。 |
| `ActivityType`、`ActivityTypeName` | 類型編號，以及已知時其名稱：5 `Open`、6 `AppInUse`、10 `Clipboard`、11 `Settings`、16 `CopyPaste`。其他編號沒有名稱。 |
| `App`、`AppPlatform` | 取自 `AppId` 的應用程式：依平台順序（`packageId`、`x_exe_path`、`windows_win32`、`windows_universal`、`alternateId`，然後是其他任何平台）第一個非空的項目，以及該平台。 |
| `AppPath` | 將開頭的已知資料夾 GUID 解析為該資料夾預設路徑後的 `App`；完整路徑維持原樣；像 `Microsoft.Windows.Explorer` 這類應用程式名稱則為空。 |
| `AppDisplayName`、`DisplayText`、`Description`、`ContentURI` | 酬載中的 `appDisplayName`、`displayText`、`description`（通常是文件的路徑）與 `contentUri`（檔案或網頁；檔案會附上磁碟區與物件識別碼）。 |
| `PayloadType`、`UserTimezone` | 酬載中的 `type`（使用中的應用程式為 `UserEngaged`）與 `userTimezone`，即記錄當時的時區設定。 |
| `ClipboardText` | `ClipboardPayload` 的文字，已從 base64 解碼。 |
| `Group`、`Tag` | 依原樣儲存的 `Group`（複製或貼上為 `Copy` 或 `Paste`）與 `Tag`。 |
| `ActivityStatus`、`ActivityStatusName` | 1 `Active`、2 `Updated`、3 `Deleted`、4 `Ignored`。 |
| `OperationType`、`OperationTypeName` | 用於待處理的作業，名稱相同：表示上傳將執行的動作。 |
| `OperationOrder` | 待處理作業在上傳佇列中的位置。佇列清空後，SQLite 會重複使用這些編號。 |
| `IsLocalOnly` | 只保存在這部裝置上的活動為 1。 |
| `CreatedInCloud` | 雲端服務建立該記錄的時間（UTC）；從未經過雲端的記錄則為空。 |
| `PlatformDeviceID` | 記錄該活動之裝置的識別碼。 |
| `LastModifiedTime` | 服務最後一次變更該記錄的時間（UTC）。 |
| `LastModifiedOnClient`、`OriginalLastModifiedOnClient` | 在記錄該活動的裝置上，該記錄最後一次變更的時間，以及隨之保存的較早一次同類時間（UTC）。 |
| `ExpirationTime`、`LocalExpirationTime` | Windows 刪除該記錄的時間，分別適用於所有位置與僅限這部裝置（UTC）。 |
| `CreatedTime`、`OperationExpirationTime` | 待處理作業排入佇列的時間，以及其到期時間（UTC）。 |
| `ID` | 活動的識別碼，是依 Windows 儲存方式讀取的 GUID（前三組為 little-endian）。依檔案中的位元組順序列印的工具，會將這三組顯示為相反的順序。 |
| `ParentActivityID` | 此活動所屬的活動，例如複製所屬的使用期間；沒有時為空。 |
| `AppActivityID`、`GroupAppActivityID`、`MatchID`、`EnterpriseID` | 應用程式或服務賦予該活動的識別碼，依原樣儲存。 |
| `PackageID-Hash` | `PackageIdHash`，即應用程式身分識別的雜湊。 |
| `Priority`、`ETag`、`UserActionState`、`IsRead` | 依原樣儲存。`ETag` 會隨資料庫中的每一次變更而增加：其中的缺號表示之後有資料列遭變更或刪除。 |
| `AppID` | 依原樣儲存的 `AppId` JSON。 |
| `PackageIDs` | 該活動的 `Activity_PackageId` 資料列，在 CSV 中以 ` \| ` 連接各個 `platform: name`。 |
| `Payload`、`ClipboardPayload`、`OriginalPayload` | 依原樣儲存的酬載（JSON，或設定活動的 base64 文字）。 |
| `OtherColumns` | 該資料列中未判讀的資料行及其值（例如 `DdsDeviceId`、`CorrelationVector`、`ThrottleReleaseTime`）。 |
| `Confidence`、`RecoveredFrom`、`LostColumns` | 對復原的資料列而言：其與資料表比對的確定程度、其記錄的所在位置（頁面、位移、可用空間或較舊的 `-wal` 訊框），以及值已遺失的資料行。 |
| `Problems` | 無法解碼的值、不是時間的時間，以及損毀。請勿隱藏。 |

時間依原樣寫入：以 UTC 表示的 Unix 秒數。零表示未設定，會產生空白欄位。不是時間的值（負數，或大到不可能是秒數）會從其欄位中省略，並在 `Problems` 中指名。

JSON 與 JSONL 以相同順序保留相同的欄位，但值帶有型別：數字維持為數字，缺少的值為 `null`。`PackageIDs` 是包含 `Platform`、`PackageName` 與 `ExpirationTime` 的物件清單，`OtherColumns` 是物件，`LostColumns` 則是清單。

## 時間軸行為 { #timeline-behavior }

`auto-parse` 會將記錄儲存為 `ProcessExecution/ActivitiesCache.csv`（或 `.json`／`.jsonl`），並加入合併的 `-j` 時間軸。`super-timeline` 會為每一個有設定的時間產生一個事件：

| 欄位 | 事件 |
|---|---|
| `StartTime` | `Windows Timeline activity start (<type>)` |
| `EndTime` | `Windows Timeline activity end (<type>)` |
| `LastModifiedTime` | `Windows Timeline activity last modified` |
| `LastModifiedOnClient` | `Windows Timeline activity last modified on the client device` |
| `OriginalLastModifiedOnClient` | `Windows Timeline activity originally last modified on the client device` |
| `CreatedInCloud` | `Windows Timeline activity created in the cloud` |
| `ExpirationTime`, `LocalExpirationTime` | `Windows Timeline activity expiration (scheduled removal)`, `… local expiration (scheduled removal)` |
| `CreatedTime` | `Windows Timeline pending operation created` |
| `OperationExpirationTime` | `Windows Timeline pending operation expiration (scheduled removal)` |

`<type>` 是類型名稱或 `type <number>`。待處理作業的活動時間會標示為 `Windows Timeline pending operation: activity start (<type>)` 等。開始與結束為 `recorded_activity`；修改與雲端時間為 `activity_metadata`；到期時間為 `configuration_metadata`，它們是排定的時間，並未描述任何已發生的事。事件的路徑是內容 URI，若無則為應用程式。沒有任何時間的記錄會保留在剖析輸出中，並計為無時間的記錄。

## 調查策略 { #investigation-strategy }

1. 先檢查 `AccountFolder` 與 `PlatformDeviceID`：統計裝置識別碼的數量，並將其他裝置的活動以及帶有 `CreatedInCloud` 的活動放在一旁，再將其餘的活動解讀為這部電腦上的活動。
2. 將 `ActivityTypeName` 篩選為 `Open`，從 `Description` 與 `ContentURI` 判讀開啟的檔案，並從 `App` 或 `AppPath` 判讀所用的應用程式。
3. 利用 `AppInUse` 期間、`ActiveDurationSeconds` 及其 `EndTime` 了解程式使用了多久，再將 `CopyPaste` 活動的 `ParentActivityID` 對應到其所屬的期間。
4. 查看 `Status` 為 `Deleted` 的資料列，以及 `ActivityStatusName` 為 `Deleted` 的資料列：這些是從時間軸中或由服務移除的活動。
5. 以 [Prefetch](prefetch.md)、[UserAssist](userassist.md)、[Jump Lists](jump-lists.md)、[LNK](lnk.md) 與 `$MFT` 佐證。內容 URI 中的磁碟區與物件識別碼，可與 LNK 檔案所記錄的物件識別碼比對。

## 測試過的版本 { #tested-versions }

測試使用 DFIR Artifact Museum 的公開資料庫，其結果已由 Python 的 `sqlite3` 模組、dissect.database 與 Plaso 獨立讀取：

- Windows 10（結構描述版本 29），所有內容都在資料庫檔案中；以及 Windows 10（結構描述版本 28），大多數活動位於 `-wal` 檔案中。
- Windows 11（結構描述版本 29），其資料庫檔案是一個空白頁面，資料表全都位於 `-wal` 檔案中。
- 合成資料庫：Windows 10 1803 的結構描述、待處理作業、剪貼簿文字、已刪除的活動與作業、未知的資料行與類型，以及損毀、遺失與其他種類的檔案。

## 延伸資訊 { #further-details }

- [Microsoft — Windows 活動歷程記錄與您的隱私權](https://support.microsoft.com/en-us/windows/windows-activity-history-and-your-privacy-2b279964-44ec-8c2f-e0c2-6779b07d2cbd)
- [Microsoft — KNOWNFOLDERID](https://learn.microsoft.com/en-us/windows/win32/shell/knownfolderid)
- [SQLite — 預寫式記錄](https://www.sqlite.org/wal.html)
- [Plaso — Windows 時間軸剖析器](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_timeline.py)
- [Velociraptor — SQLiteHunter 的 ActivitiesCache 定義](https://github.com/Velocidex/SQLiteHunter/blob/master/definitions/Windows_ActivitiesCache.yaml)
- [artifacts-kb — ActivitiesCache 資料庫](https://artifacts-kb.readthedocs.io/en/latest/sources/windows/ActivitiesCacheDatabase.html)
- [Salt4n6 — Windows 10 時間軸鑑識跡證](https://salt4n6.com/2018/05/03/windows-10-timeline-forensic-artefacts/)
- [kacos2000 — WindowsTimeline](https://github.com/kacos2000/WindowsTimeline)
