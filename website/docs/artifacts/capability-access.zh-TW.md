# Capability Access Manager（CapabilityAccessManager.db） { #capability-access-manager-capabilityaccessmanagerdb }

## 資料庫記錄的內容 { #what-the-databases-record }

Windows 的隱私權設定決定哪些應用程式可以使用相機、麥克風、位置與其他敏感功能。Capability Access Manager
服務（`camsvc`）負責執行這些設定，並在較新的 Windows 11 版本中，將每一次使用記錄在 SQLite 資料庫中：

- **`CapabilityAccessManager.db`** 為每一次功能使用各保存一個資料列：可能是封裝應用程式的使用
  （`PackagedUsageHistory`，附有其套件系列名稱），也可能是傳統型程式的使用（`NonPackagedUsageHistory`，
  附有其路徑、檔案描述與檔案的 SHA-1），並附上使用者的 SID 以及開始與結束時間。它也保存在功能對所有人
  關閉時仍提出要求的程式（`NonPackagedGlobalPromptHistory`、`PackagedGlobalPromptHistory`），以及每個程式
  路徑曾出現過的檔案 ID 與程式 ID（`NonPackagedIdentityRelationship`）。其他所有的值都位於查閱資料表中
  （`Capabilities`、`BinaryFullPaths`、`Users`、`AppNames` 等），資料列中保存的只是其 ID。
- **`CapabilityConsentStorage.db`** 保存隱私權設定：整部電腦的開關（`SystemGlobal`）、每位使用者的開關
  （`UserGlobal`）、每位使用者針對傳統型應用程式的開關（`ClassicGlobal`），以及每位使用者針對每個封裝
  應用程式的設定（`App`）。

在實驗室 VM（Windows 11 組建 26300）上，Windows 只在使用結束時才寫入使用資料列，且每次使用一個資料列：
使用了兩次位置的程式會有兩個資料列。複製資料庫時仍在進行中的使用，不會出現在資料庫中。

<span class="evidence-strength">最佳結論：</span>位於此路徑的程式或該封裝應用程式，曾在開始與結束時間之間，
以該使用者的 SID 使用了該功能。資料列並未說明程式用相機、麥克風或位置做了什麼，也未說明當時是誰在操作電腦。

### 登錄檔的 ConsentStore 機碼 { #the-registrys-consentstore-keys }

相同的設定也存在於登錄檔中，位於
`Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\<capability>` 之下：整部電腦的
設定在 `HKLM` 中；使用者的開關在每位使用者的 `NTUSER.DAT` 中，其下另有傳統型應用程式的 `NonPackaged`
子機碼，以及每個套件系列各一個子機碼。其 `Value` 為 `Allow`、`Deny` 或 `Prompt`，也就是資料庫中的 1、2
與 3。在有這個資料庫之前，Windows 只在這裡保存每個應用程式的最後一次使用：以 FILETIME 保存在每個套件系列
或每個傳統型程式路徑（以 `#` 取代 `\`）之子機碼的 `LastUsedTimeStart` 與 `LastUsedTimeStop` 值中。

`parse-sqlite capability-access` 不讀取 `ConsentStore` 機碼。請以 [`parse-registry read`](registry.md) 讀取：

```bash
juntei parse-registry read -f NTUSER.DAT --key-regex 'CapabilityAccessManager\\ConsentStore' \
  --qword-as-filetime -o consentstore.csv
```

## 位置與收集 { #location-and-collection }

```text
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db-wal
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db-shm
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db-wal
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db-shm
```

一組資料庫涵蓋該電腦的所有使用者。這兩個資料庫採用 SQLite 的預寫式記錄（WAL）模式，且服務會持續開啟它們。
在實驗室 VM 上，測試的每一個資料列都只存在於 `CapabilityAccessManager.db-wal` 中：少了它，資料庫檔案中的
資料表都是空的。請務必收集 `-wal` 檔案；`-shm` 檔案只是記錄檔的索引，並不需要。由於服務會持續開啟這些
檔案，請從磁碟區陰影複製中複製，或使用能讀取鎖定檔案的收集器。目錄輸入與 `auto-parse` 會讀取任何深度中的
這兩個資料庫，連同其旁的檔案；單一資料庫請使用 `-f`。

## 分析注意事項 { #analyst-cautions }

- 時間是以 UTC 表示的 FILETIME。`StartTime` 是使用開始的時間，`StopTime` 是使用結束的時間；
  `DurationSeconds` 是兩者的差。結束早於開始的情況會被保留，並在 `Problems` 中指名。
- 資料列在使用結束時才寫入。收集電腦時仍在錄製的程式，該次使用沒有資料列；異常結束的程式也可能沒有。
- `AccessBlocked` 為 1 表示該次使用遭設定封鎖：在測試中，這類資料列只有結束時間，沒有持續時間。
- 以 SYSTEM 身分進行的使用（例如服務的使用），在實驗室 VM 的資料庫中 `UserSid` 為 0，因此其記錄沒有使用者
  SID；若 Windows 有寫入服務名稱，該名稱會位於 `ServiceName`。知名 SID 會在 `User` 中顯示名稱；本機或網域
  帳戶的 SID 不會解析為名稱，因為資料庫中並未保存名稱。
- `AppName` 是 Windows 從檔案讀取的程式檔案描述；在重新命名或偽造的檔案中，它可能已被竄改。`SHA1`
  （取自 `FileID`）可識別實際執行的檔案。
- 全域提示資料列表示該程式在功能對所有人關閉時提出了要求。在實驗室 VM 上，於整部電腦的位置關閉時提出的
  要求，寫入了一個沒有 `ShownTime` 的資料列：也就是並未顯示提示。
- 拒絕傳統型應用程式並不會阻止程式提出要求：在實驗室 VM 上，該要求只將程式的字串寫入查閱資料表，沒有產生
  使用或提示資料列。
- `Label`、`Context`、`AccessGUID` 與 `ProgramID` 依原樣保留。其意義沒有公開文件說明；在實驗室 VM 的使用中，
  它們都是 0。`ProgramID` 的格式與 Amcache 的程式 ID 相同。
- 名稱以 `WithConsentID` 與 `ShowGlobalPrompts` 結尾的資料表在實驗室 VM 上是空的：其值以數字保留，不附範圍
  或設定名稱。
- `-wal` 檔案會保留頁面的舊版本。殘留在其中或可用空間中的已刪除資料列，會以 `Status` 為 `Deleted` 復原，
  並附上信賴度與找到它的位置。仍在資料表中之資料列的較早版本（例如設定變更之前的狀態）不會寫出。依資料表
  結構擷取出的記錄中，若其值無法存入該資料表，則會被省略，並計入該資料庫的問題中。

## 使用 Juntei 剖析 { #parse-with-juntei }

```text
Usage: juntei parse-sqlite capability-access <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for CapabilityAccessManager.db and
                         CapabilityConsentStorage.db
  -f, --file <FILE>      File path to one of the databases (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite capability-access -d CapabilityAccessManager -o capability-access.csv
juntei parse-sqlite capability-access -f CapabilityAccessManager.db -t jsonl \
  | jq 'select(.RecordType == "Usage") | {StartTime, StopTime, Capability, BinaryPath, PackageFamilyName, UserSID}'
```

CSV 是預設檔案格式。指定 `-t csv`、`-t json` 或 `-t jsonl` 而不指定 `-o` 時，記錄會寫至標準輸出。兩個選項
都不指定時，只顯示摘要。加入 `-C` 可覆寫現有輸出。即使使用 `-C`，輸出也絕不會寫入並覆蓋資料庫或其 `-wal`
或 `-shm` 檔案。

Juntei 不依賴 SQLite 讀取資料庫，也不會變更它們，並如同 SQLite 一樣套用每個 `-wal` 檔案中已認可的訊框。
它為每一個使用、提示與身分識別資料列，以及每一項設定各寫入一筆記錄，並將每個 ID 替換為其查閱資料表中的值，
接著寫入復原的已刪除資料列。資料表與資料行是依名稱找出的，因此較舊的結構描述（沒有 `Context` 與
`BinaryName` 資料行，也沒有 `PackagedGlobalPromptHistory` 與 `BinaryNames` 資料表）也能讀取；它不判讀的
資料行，其值會保留在 `OtherColumns` 中。

摘要會統計資料庫數（以及其中套用了 `-wal` 檔案的數量）、使用次數、各功能的使用次數、應用程式與程式數、
使用者 SID 數、遭封鎖的使用次數、使用時間的範圍、提示與身分識別資料列數、設定數、復原的已刪除資料列數、
來自未認可或無效記錄訊框的資料列數，以及問題數。`-wal` 檔案遺失、無法讀取或已損毀的資料庫會被回報，並盡可能
讀取。檔名與這些資料庫相同、但並非這類資料庫的檔案會被回報並略過；其他檔案仍會照常讀取。

## 輸出欄位 { #output-fields }

| 欄位 | 判讀 |
|---|---|
| `SourceFile` | 所讀取的資料庫，為相對於輸入目錄的路徑；使用 `-f` 時則為其檔名。 |
| `RecordType` | `Usage`（一次功能使用）、`GlobalPrompt`（在功能對所有人關閉時提出的要求）、`Identity`（程式路徑的檔案 ID 與程式 ID）或 `Consent`（一項隱私權設定）。 |
| `Table` | 該資料列所在的資料表。 |
| `Status` | `Live` 表示現存的資料列，`Deleted` 表示復原的已刪除資料列。`Uncommitted` 來自未提交的交易，`InvalidWAL` 來自無效的日誌訊框。後兩者會保留在匯出結果中，但不計入刪除筆數，也不列入 `super-timeline`。 |
| `StartTime`、`StopTime` | 使用開始與結束的時間（UTC），取自 `LastUsedTimeStart` 與 `LastUsedTimeStop`。值為 0 時為空。 |
| `DurationSeconds` | 兩者皆有設定且結束不早於開始時，`StopTime` 減去 `StartTime` 的秒數。 |
| `ShownTime` | 提示資料列的 `ShownTime`（UTC）：顯示提示的時間。值為 0 時為空（未顯示提示）。 |
| `LastObservedTime` | 身分識別資料列的 `LastObservedTime`（UTC）。 |
| `Capability` | Windows 所用的功能名稱：`webcam`、`microphone`、`location`、`humanPresence`、`systemAIModels` 等。 |
| `AppType` | `Packaged`（封裝應用程式）或 `NonPackaged`（傳統型程式）。 |
| `PackageFamilyName` | 封裝應用程式的套件系列名稱。 |
| `BinaryPath`、`BinaryName` | 傳統型程式的完整路徑；提示資料列中程式的檔名。 |
| `AppName` | 應用程式的名稱：傳統型程式的檔案描述，或封裝應用程式的顯示名稱。 |
| `ServiceName` | 使用該功能的服務（若 Windows 有寫入）。 |
| `UserSID`、`User`、`UserSource` | 依原樣儲存的使用者 SID。`User` 只為知名 SID 顯示名稱（`UserSource` 為 `WellKnownSID`）；其他 SID 則為空。 |
| `AccessBlocked` | 設定封鎖了該次使用時為 1，否則為 0。 |
| `Scope`、`Setting`、`SettingValue` | 設定的範圍（`System`、`User`、代表該使用者所有傳統型應用程式的 `DesktopApps`、代表單一封裝應用程式的 `App`）、其名稱（`Allow`、`Deny`、`Prompt`）及其數值。其他數值沒有名稱。 |
| `ConsentID` | `WithConsentID` 資料表中資料列的同意 ID。 |
| `FileID`、`SHA1` | 程式檔案的 ID（`0000` 後接檔案的 SHA-1）以及該 SHA-1。 |
| `ProgramID`、`AccessGUID`、`Label`、`Context` | 依原樣儲存；ID 資料行的值為 0 時為空。 |
| `RowID` | 該資料列在其資料表中的 ID。設定資料表沒有資料列 ID。 |
| `OtherColumns` | 該資料列中未判讀的資料行及其值。 |
| `Confidence`、`RecoveredFrom`、`LostColumns` | 對復原的資料列而言：其與資料表比對的確定程度、其記錄的所在位置（頁面、位移、可用空間或較舊的 `-wal` 訊框），以及值已遺失的資料行。 |
| `Problems` | 不在查閱資料表中的 ID、不是時間的時間、結束早於開始，以及損毀。請勿隱藏。 |

不是 1980 年之後之 FILETIME 的時間，會從其欄位中省略，並在 `Problems` 中指名。JSON 與 JSONL 以相同順序保留
相同的欄位，但值帶有型別：數字維持為數字，缺少的值為 `null`。`OtherColumns` 是物件，`LostColumns` 則是清單。

## 時間軸行為 { #timeline-behavior }

`auto-parse` 會將記錄儲存為 `ProcessExecution/CapabilityAccess.csv`（或 `.json`／`.jsonl`），並加入合併的
`-j` 時間軸。`super-timeline` 會為一次使用的每個時間各產生一個事件：

| 欄位 | 事件 |
|---|---|
| `StartTime` | `Capability use started (<capability>)` |
| `StopTime` | `Capability use stopped (<capability>)` |

兩者皆為 `recorded_activity`。事件的路徑是程式路徑，若無則為套件系列名稱；其使用者是知名 SID 的名稱，若無則
為 SID。提示、身分識別與設定記錄只保留在剖析輸出中。

## 調查策略 { #investigation-strategy }

1. 將 `RecordType` 篩選為 `Usage` 並依 `StartTime` 排序：找出資安事故期間哪些程式使用了相機、麥克風或
   位置、使用了多久，以及以哪個 SID 使用。
2. 找出位於不尋常資料夾（`Users\<name>\AppData`、`ProgramData`、`Temp`）中的傳統型程式，以及使用麥克風或
   相機的遠端存取工具。將 `SHA1` 與 Amcache 及已知檔案比對。
3. 從 `Consent` 記錄判讀收集當時的設定，並從 `GlobalPrompt` 記錄找出在存取關閉時提出要求的程式。
4. 查看 `Status` 為 `Deleted` 的資料列：這些是 Windows 從資料表中移除的較舊使用記錄。
5. 以 [Prefetch](prefetch.md)、[BAM](bam.md)、[Amcache](amcache.md)、[SRUM](srum.md) 與處理程序建立事件
   佐證。

## 測試過的版本 { #tested-versions }

- 來自 Windows 11 組建 26300 的實驗室 VM 資料庫（結構描述版本 1538 與 257）：PowerShell 與一個測試程式分別以
  使用者與 SYSTEM 身分使用位置、一次在位置關閉時提出的要求，以及與登錄檔 `ConsentStore` 機碼核對過的 14 項
  設定。這些資料列以 VM 的資料表定義重建，並如同在 VM 上一樣，全部位於 `-wal` 檔案中。
- 合成資料庫：每一個資料表、封裝應用程式、指向不存在項目的參照、一次遭封鎖的使用、一次服務的使用、已刪除與
  未認可的資料列、較舊的結構描述（1537），以及損毀、遺失與其他種類的檔案。
- dissect.target 的測試資料庫（Edge 與錄音機的使用），僅在本機使用：其值與該測試一致。

結果已與 Python `sqlite3` 模組的獨立讀取結果比較。請參閱[剖析器驗證](../resources/validation.md#capability-access-manager)。

## 延伸資訊 { #further-details }

- [Microsoft — Policy CSP：Privacy（依功能區分的應用程式存取設定）](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy)
- [SQLite — 預寫式記錄](https://www.sqlite.org/wal.html)
- [dissect.target — Capability Access Manager 外掛程式](https://github.com/fox-it/dissect.target/blob/main/dissect/target/plugins/os/windows/cam.py)
