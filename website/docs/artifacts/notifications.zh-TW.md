# Windows 通知（wpndatabase.db） { #windows-notifications-wpndatabasedb }

## 資料庫記錄的內容 { #what-the-database-records }

應用程式透過 Windows 推播通知平台發出快顯通知、更新其「開始」動態磚與徽章，以及接收原始推播通知。每位使用者的 Windows 推播通知使用者服務（`WpnUserService_<id>`）會將這些內容保存在使用者設定檔中的 SQLite 資料庫 `wpndatabase.db`：

- `Notification`：Windows 保存的每一則通知各占一列，包含其類型（`toast`、`tile`、`badge` 或 `raw`；`toastCondensed` 表示已精簡為預留位置的快顯通知）、應用程式提供的 XML 酬載（快顯通知所顯示的標題與文字、其啟動引數、圖片與按鈕）、應用程式的標籤與群組，以及送達與到期的時間；
- `NotificationHandler`：每一個在平台上註冊的應用程式各占一列，包含其應用程式 ID（AppUserModelID、套件系列名稱加上其應用程式，或桌面程式的路徑）、類型，以及該列建立與最後變更的時間；
- `HandlerSettings` 與 `HandlerAssets`：各應用程式的通知設定與資產；
- `NotificationData`：應用程式繫結到快顯通知中的值，例如進度列的值與標題；
- `WNSPushChannel`：應用程式透過 Windows 推播通知服務開啟的雲端推播通道，連同其 URI 與時間；
- `TimedNotification`（Windows 11）與 `TransientTable`：計時器與傳遞細節，通常是空的；
- `Metadata`：Windows 為每個應用程式保留的各類型通知數量。

通知會留在資料表中，直到到期，或被使用者、應用程式或應用程式的數量上限移除為止。在實驗室 VM 上，除非應用程式設定了其他時間，否則快顯通知會在送達三天後到期；關閉或移除快顯通知會刪除其資料列；而每個應用程式的快顯通知超過 20 則（`toast:maxCount`）時，Windows 會將最舊的快顯通知替換為 `toastCondensed` 資料列，這些資料列保留 ID、標籤、群組與時間，但沒有酬載。以標籤與群組相同的快顯通知取代既有的快顯通知時，舊的資料列會被刪除，並寫入一個帶有新 ID 的新資料列。排程的快顯通知要到 Windows 傳遞它時才會寫入。未封裝之桌面應用程式的動態磚與徽章不會被儲存。

<span class="evidence-strength">最佳結論：</span>Windows 在送達時間從該應用程式收到了這則通知，內容是應用程式所提供的文字與動作。通知的存在並不能證明使用者看過、讀過或對它採取了動作，而且文字是應用程式所寫的內容。

## 位置與收集 { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db-wal
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db-shm
```

資料庫採用 SQLite 的預寫式記錄（WAL）模式，使用者登入期間服務會持續開啟它。在 SQLite 將最新的變更複製到資料庫檔案之前，這些變更只存在於 `wpndatabase.db-wal` 中；預設情況下，這會在記錄檔累積約 1,000 個頁面時發生。在實驗室 VM 上，一次測試工作階段的所有快顯通知都仍只在 `-wal` 檔案中。請務必一併收集資料庫旁的 `-wal` 檔案；`-shm` 檔案只是記錄檔的索引。開啟中檔案的檔案系統時間可能落後於其內容，因此請勿以這些時間判斷通知的時間。目錄輸入與 `auto-parse` 會讀取任何深度中的每一個 `wpndatabase.db`，連同其旁的檔案；單一資料庫請使用 `-f`。

早期組建的 Windows 10 將通知保存在同一資料夾中的另一個檔案 `appdb.dat`。Juntei 不讀取該檔案。

## 分析注意事項 { #analyst-cautions }

- `ArrivalTime` 是 Windows 儲存該通知的時間：在實驗室 VM 上，它落在應用程式呼叫之前與之後所記錄的時間之間。對排程的快顯通知而言，它是傳遞的時間。
- `ExpiryTime` 是排定的期限：應用程式的 `ExpirationTime`，若未設定則（在實驗室 VM 上）為送達後三天。若收集時這個時間已過，表示 Windows 尚未移除該資料列。
- `BootTime` 是該通知送達時所處的那次開機（`BootId`，是一個 FILETIME，在實驗室 VM 上與 WMI 回報的開機時間一致）。應用程式要求在下次重新啟動時將通知從通知中心移除時，會設定 `ExpiresOnReboot`。
- 處理常式的 `HandlerCreatedTime` 是應用程式第一次在平台上註冊的時間（在實驗室 VM 上，即新應用程式 ID 的第一則快顯通知），`HandlerModifiedTime` 則是其資料列最後一次變更的時間。它們以 UTC 文字寫入。處理常式比其通知存在得更久，因此在通知消失許久之後，仍能顯示某個應用程式曾經發送過通知。
- 標題、內文與圖片是應用程式放入酬載中的內容。應用程式 ID 由發出通知的程式選擇：任何程式都能以 PowerShell 的 ID 或虛構的 ID 發出快顯通知，實驗室的測試資料正是如此。
- `DisplayTimestamp` 是應用程式選擇顯示的時間，並非通知送達的時間。沒有時區的值會依原樣保留。
- `toastCondensed` 資料列沒有文字。被它取代的完整快顯通知，可能以已刪除資料列的形式殘留下來。
- 被使用者或應用程式移除的通知不在資料表中。殘留在可用空間或 `-wal` 檔案較舊頁面中的已刪除資料列，會以 `Status` 為 `Deleted` 的資料列復原，並附上信賴度與找到它的位置。其信賴度通常為 `Low`；符合資料列形狀但沒有有效時間的資料，會在 `Problems` 中註明。仍然現存之資料列（ID 與類型相同）的較早版本不會寫出。
- `HandlerSettings` 的機碼未經 Microsoft 記載，會依原樣保留。在實驗室 VM 上，一個新的桌面應用程式的 `s:toast` 與 `s:banner` 皆設為 1。
- 推播通道 URI 帶有應用程式雲端服務的存取權杖。請將其視為敏感資料。
- `DataVersion` 依原樣保留。在實驗室 VM 上，發出一則帶有繫結資料的快顯通知後，Windows 改寫了每一列的這個值。

## 使用 Juntei 剖析 { #parse-with-juntei }

```text
Usage: juntei parse-sqlite notifications <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows notification databases
                         (wpndatabase.db)
  -f, --file <FILE>      File path to one wpndatabase.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite notifications -d Users -o notifications.csv
juntei parse-sqlite notifications -f wpndatabase.db -t jsonl \
  | jq 'select(.RecordType == "Notification") | {ArrivalTime, AppID, Title, Body, Launch}'
```

CSV 是預設檔案格式。指定 `-t csv`、`-t json` 或 `-t jsonl` 而不指定 `-o` 時，記錄會寫至標準輸出。兩個選項都不指定時，只顯示摘要。加入 `-C` 可覆寫現有輸出。即使使用 `-C`，輸出也絕不會寫入並覆蓋資料庫或其 `-wal` 或 `-shm` 檔案。

Juntei 不依賴 SQLite 讀取資料庫，也不會變更它，並如同 SQLite 一樣套用其 `-wal` 檔案中已認可的訊框。它會寫出一個帶有 `RecordType` 資料行的檔案：

- `Notification`：每一個 `Notification` 資料列一筆記錄，附上其處理常式的應用程式 ID、類型與時間，以及其 `NotificationData` 值；
- `Handler`：每一個 `NotificationHandler` 資料列一筆記錄，沒有通知的應用程式也包括在內，附上其現存通知的數量，以及其設定與資產；
- `PushChannel` 與 `TimedNotification`：這兩個資料表的每一個資料列一筆記錄，附上處理常式的應用程式 ID；

接著寫入復原的已刪除資料列。處理常式與通道數量不多，將它們與通知放在同一個檔案中，能讓每個應用程式的脈絡都集中在一張表裡；若要分開，請依 `RecordType` 篩選。資料表及其資料行是依名稱找出的，因此 Windows 10 與 Windows 11 的結構描述都能讀取；它不判讀的資料行，其值會保留在 `OtherColumns` 中。

讀取酬載 XML 時不含其文件類型宣告，並限制其大小、深度與元素數量。標題是第一個含有文字之繫結中的第一段文字，內文則是該繫結中其餘的文字；放在出處（attribution）位置的文字會另外保存。動態磚會在每種大小的繫結中重複其文字，因此只讀取第一個繫結；所有繫結的範本都會列出。格式不正確的酬載會保留損毀處之前已讀取的內容，並在 `Problems` 中註明。原始通知承載的是應用程式自己的資料，會依原樣保留，不會當作 XML 讀取。

摘要會統計資料庫數（以及其中套用了 `-wal` 檔案的數量）、使用者數、結構描述版本、各類型的通知數、有通知的應用程式數、處理常式數、推播通道數、復原的已刪除資料列數、送達時間的範圍、沒有任何時間的記錄數，以及問題數。`-wal` 檔案遺失、無法讀取或已損毀的資料庫會被回報，並盡可能讀取。名為 `wpndatabase.db` 但並非通知資料庫的檔案會被回報並略過；其他資料庫仍會照常讀取。

## 輸出欄位 { #output-fields }

| 欄位 | 判讀 |
|---|---|
| `SourceFile` | 所讀取的資料庫，為相對於輸入目錄的路徑；使用 `-f` 時則為其檔名。 |
| `User`、`UserSource` | 使用者：資料庫路徑中的設定檔資料夾（`ProfilePath`）。資料庫不在設定檔資料夾中時為空。 |
| `RecordType` | `Notification`、`Handler`、`PushChannel` 或 `TimedNotification`。 |
| `Status` | `Live` 表示現存的資料列，`Deleted` 表示復原的已刪除資料列。`Uncommitted` 來自未提交的交易，`InvalidWAL` 來自無效的日誌訊框。後兩者會保留在匯出結果中，但不計入刪除筆數，也不列入 `super-timeline`。 |
| `ArrivalTime`、`ExpiryTime` | 通知送達的時間與到期的時間（UTC）。 |
| `NotificationType` | 依原樣儲存的 `toast`、`tile`、`badge`、`raw` 或 `toastCondensed`。 |
| `AppID`、`HandlerType` | 處理常式的應用程式 ID 與類型：`app:desktop`（桌面程式或其註冊的應用程式 ID）、`app:immersive`（封裝應用程式）或 `app:system`（Windows 元件）。 |
| `Title`、`Body`、`Attribution` | 酬載的文字：第一行；以換行連接的其他各行；放在出處位置的文字。 |
| `Launch`、`ActivationType`、`Scenario` | 根元素的 `launch` 引數（按一下快顯通知時開啟或傳給應用程式的內容）、`activationType` 與 `scenario`（例如 `reminder`、`alarm` 或 `incomingCall`）。 |
| `Template` | 各繫結的範本，以 `, ` 連接：大多數快顯通知為 `ToastGeneric`，動態磚則為其各種大小，例如 `TileSmall, TileMedium, TileWide`。 |
| `ImageSources` | 每一張圖片的 `src`，在 CSV 中以 ` \| ` 連接。 |
| `Actions` | 每個按鈕或功能表項目的 `Content`、`Args`（其 `arguments`）與 `ActivationType`；在 CSV 中以 ` \| ` 連接各個 `content (arguments)`。 |
| `BadgeValue` | 徽章的 `value`：數字或字符名稱。 |
| `DisplayTimestamp` | 酬載中的 `displayTimestamp`，以 UTC 表示；沒有時區時則依原樣保留。 |
| `Tag`、`Group` | 應用程式為該通知指定的標籤與群組，依原樣儲存。標籤與群組相同的新通知會取代舊通知。 |
| `NotificationData` | 繫結到酬載 `{placeholders}` 中的值，依機碼列出。 |
| `ExpiresOnReboot` | 通知是否會在下次開機時移除。 |
| `BootTime` | `BootId`：通知送達時所處那次開機的開始時間（UTC）。 |
| `HandlerCreatedTime`、`HandlerModifiedTime` | 處理常式資料列建立與最後變更的時間（UTC）。在通知與通道記錄上，它們描述的是該記錄的處理常式。 |
| `NotificationCount` | 在處理常式記錄上：該處理常式的現存通知數。 |
| `HandlerSettings`、`HandlerAssets` | 在處理常式記錄上：該處理常式的 `HandlerSettings` 與 `HandlerAssets` 資料列，依機碼列出。 |
| `WNSID`、`ParentID` | 處理常式的 `WNSId`（在範例中，桌面程式為 `NonImmersivePackage`；Windows 元件為 `System` 或套件名稱；封裝應用程式則為空）與 `ParentId`。 |
| `ChannelID`、`ChannelURI` | 推播通道的 ID 與 URI。 |
| `ChannelCreatedTime`、`ChannelExpiryTime` | 推播通道開啟的時間與到期的時間（UTC）。 |
| `URL` | 定時通知的 `Url`。 |
| `NotificationID`、`Order` | 通知的 `Id`（Windows 將其精簡時仍會保留）與 `Order`，即該資料列的索引鍵（每個新資料列都會有新的值）。 |
| `HandlerID` | 處理常式的 `RecordId`。 |
| `ActivityID` | 通知的 `ActivityId` GUID；全為零時為空。 |
| `PayloadType`、`DataVersion` | 依原樣儲存。 |
| `TransientTable` | 通知的 `TransientTable` 資料列，以物件表示。 |
| `Payload` | 依原樣儲存的酬載：XML 文字、已解碼的帶位元組順序標記 UTF-16 文字，或其他位元組的十六進位數字。 |
| `OtherColumns` | 該資料列中未判讀的資料行及其值（例如處理常式的 `WNFEventName` 與 `ContainerSid`、推播通道的 `DeviceVersion`，以及定時通知的 `TimerEventId` 與 `WnfStateName`）。 |
| `Confidence`、`RecoveredFrom`、`LostColumns` | 對復原的資料列而言：其與資料表比對的確定程度、其記錄的所在位置（頁面、位移、可用空間或較舊的 `-wal` 訊框），以及值已遺失的資料行。 |
| `Problems` | 無法解碼的值、不是時間的時間、酬載損毀、找不到的處理常式，以及其他損毀。請勿隱藏。 |

`ArrivalTime`、`ExpiryTime`、`BootTime` 與推播通道的時間以 FILETIME 儲存，並以 UTC 連同其 100 奈秒的精確度寫入。處理常式的時間以 SQLite 用 UTC 寫入的文字（`YYYY-MM-DD HH:MM:SS`）儲存。零表示未設定，會產生空白欄位。不是時間的值會從其欄位中省略，並在 `Problems` 中指名。

JSON 與 JSONL 以相同順序保留相同的欄位，但值帶有型別：數字維持為數字，`ExpiresOnReboot` 為 `true` 或 `false`，缺少的值為 `null`。`ImageSources`、`Actions`、`TransientTable` 與 `LostColumns` 是清單，`NotificationData`、`HandlerSettings`、`HandlerAssets` 與 `OtherColumns` 則是物件，其機碼依原樣保留。

## 時間軸行為 { #timeline-behavior }

`auto-parse` 會將記錄儲存為 `Communication/Notifications.csv`（或 `.json`／`.jsonl`），並加入合併的 `-j` 時間軸。`super-timeline` 會為每一個有設定的時間產生一個事件：

| 記錄 | 欄位 | 事件 |
|---|---|---|
| `Notification` | `ArrivalTime` | `Windows notification arrived (<type>)` |
| `Notification` | `ExpiryTime` | `Windows notification expiration (<type>, scheduled removal)` |
| `Handler` | `HandlerCreatedTime` | `Windows notification handler created (app registered for notifications)` |
| `Handler` | `HandlerModifiedTime` | `Windows notification handler last modified`（僅在與建立時間不同時） |
| `PushChannel` | `ChannelCreatedTime` | `Windows push notification channel created` |
| `PushChannel` | `ChannelExpiryTime` | `Windows push notification channel expiration (scheduled)` |

`<type>` 是通知類型。送達為 `recorded_activity`；處理常式的建立與最後變更，以及通道的建立為 `activity_metadata`；到期時間為 `configuration_metadata`，它們是排定的時間，並未描述任何已發生的事。事件的路徑是應用程式 ID。處理常式的時間只會在其本身的記錄上出現一次，而不會出現在每一則通知上。`BootTime` 與 `DisplayTimestamp` 不會產生事件。沒有任何時間的記錄會保留在剖析輸出中，並計為無時間的記錄。

## 調查策略 { #investigation-strategy }

1. 列出 `Handler` 記錄：哪些應用程式註冊了通知，又是從何時開始。意料之外的桌面程式，或看起來像是捏造的應用程式 ID，都值得進一步檢查。
2. 依 `ArrivalTime` 閱讀 `Notification` 記錄：聊天與郵件的預覽、資安產品的警示、瀏覽器通知、提醒，以及快顯通知會開啟的啟動引數。
3. 查看 `Status` 為 `Deleted` 的資料列，找出之後被移除的通知；並查看 `toastCondensed` 資料列，找出發送大量快顯通知的應用程式。
4. 將 `ExpiryTime` 與收集時間比較：資料表只保存尚未到期或尚未被移除的通知，而且每個應用程式只保存最新的幾則。
5. 以應用程式本身的資料、[SRUM](srum.md) 的推播通知資料表、事件記錄，以及 `AppID` 所指程式的 [Prefetch](prefetch.md) 佐證。

## 測試過的版本 { #tested-versions }

測試使用 Plaso 的公開 Windows 10 資料庫（結構描述版本 7），以及為測試製作的資料庫。其中兩個重現了 Windows 11 組建 26300（結構描述版本 8）在實驗室 VM 上，為以三個應用程式 ID 從 PowerShell 發出的虛構快顯通知所儲存的資料列：一個的變更仍在 `-wal` 檔案中，另一個則經過精簡、移除與檢查點之後。合成資料庫包含每一種通知類型、特殊值與損毀的酬載、一筆已復原（rollback）的交易、一個最精簡的資料表，以及另一個程式的資料庫；測試也會損毀頁面、截斷檔案並破壞記錄檔。其結果已與以 Python 的 `sqlite3` 模組與 ElementTree 進行的獨立讀取、每個 `-wal` 檔案的每一個已認可狀態，以及 Plaso 的測試值比對，並在實驗室 VM 上與發出快顯通知的時間及開機時間比對。

## 延伸資訊 { #further-details }

- [Microsoft — 動態磚、快顯通知與徽章結構描述](https://learn.microsoft.com/en-us/uwp/schemas/tiles/tiles-xml-schema-portal)
- [Microsoft — 快顯通知結構描述](https://learn.microsoft.com/en-us/uwp/schemas/tiles/toastschema/schema-root)
- [Microsoft — 應用程式通知內容結構描述](https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/app-notifications-schema)
- [Microsoft — 快顯通知進度列與資料繫結](https://learn.microsoft.com/en-us/windows/apps/design/shell/tiles-and-notifications/toast-progress-bar)
- [Microsoft — ToastNotification.ExpirationTime](https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotification.expirationtime)
- [Microsoft — Windows 推播通知服務（WNS）概觀](https://learn.microsoft.com/en-us/windows/apps/design/shell/tiles-and-notifications/windows-push-notification-services--wns--overview)
- [SQLite — 預寫式記錄](https://www.sqlite.org/wal.html)
- [Plaso — Windows 推播通知剖析器](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_push_notification.py)
- [Velociraptor — SQLiteHunter 的通知服務定義](https://github.com/Velocidex/SQLiteHunter/blob/master/definitions/Windows_Notification_Service.yaml)
- [Velociraptor — Windows.Forensics.NotificationsDatabase](https://github.com/Velocidex/velociraptor-docs/blob/master/content/exchange/artifacts/Windows.Forensics.NotificationsDatabase.yaml)
