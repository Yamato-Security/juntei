# 排程工作檔案 { #scheduled-task-files }

## 檔案記錄的內容 { #what-the-files-record }

工作排程器 2.0（Windows Vista 及更新版本）會將每個已註冊的工作，以 XML 檔案的形式保存在 `C:\Windows\System32\Tasks` 下。檔案以工作名稱命名，沒有副檔名，所在的資料夾結構與工作本身的路徑相同：`\Microsoft\Windows\Defrag\ScheduledDefrag` 就是 `Tasks\Microsoft\Windows\Defrag\ScheduledDefrag`。這些檔案是帶有位元組順序標記的 UTF-16LE。`schtasks /query /xml` 與工作排程器主控台匯出的也是相同的 XML。

每個檔案都遵循 Microsoft 的工作排程器結構描述：

- **`RegistrationInfo`**：工作的 URI（即其名稱）、作者、描述、註冊日期、來源、版本、文件與安全性描述元。
- **`Triggers`**：工作何時啟動：在指定時間、依每日、每週或每月的排程、開機時、登入時、閒置時、發生事件記錄事件時、工作註冊時、工作階段變更時（連線、中斷連線、鎖定或解除鎖定），以及在 Windows 8 及更新版本的內建工作中，於 WNF 狀態變更時。每個觸發程序都可以設定開始與結束邊界（觸發程序開始生效的時間與到期的時間）、重複、延遲與時間限制。
- **`Principals`**：執行工作的帳戶（使用者或群組），及其登入類型與執行層級。
- **`Settings`**：工作是否啟用、是否隱藏、時間限制，以及閒置、網路、電源與重新啟動等設定。
- **`Actions`**：執行的內容：附有參數與工作目錄的程式、COM 處理常式（類別 ID 與資料），以及舊系統上的電子郵件與訊息方塊。

對於透過較舊的工作排程器 1.0 介面註冊的每個工作，Windows Vista 及更新版本除了工作 XML 之外，也會在 `C:\Windows\Tasks` 中寫入一個二進位 `.job` 檔案。這類工作由 `at.exe` 或使用舊介面的程式註冊，例如舊的安裝程式或某些更新程式。檔案以工作名稱命名：`At1.job` 就是工作 `\At1`。此格式的規格在會寫入此檔案的產品版本中，列出了 Windows Vista、7、8、8.1 與 10。Microsoft [MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18) 的第 2.4 節說明了此格式：

- **固定長度區段**（68 位元組）：寫入檔案的 Windows 版本（產品版本）、檔案格式版本、工作的 UUID、字串與觸發程序的位移、重試與閒置設定、優先順序、最長執行時間，以及**最近一次執行**的結束代碼、狀態與時間。
- **可變長度區段**：正在執行的執行個體數、程式（應用程式名稱）、其參數與工作目錄、作者、註解、建立工作的程式所儲存的資料、保留資料（上次啟動錯誤）、觸發程序，以及選用的工作簽章。觸發程序會從開始日期與開始時間起，在單次、每日、每週、每月的指定日期或指定星期幾、閒置時、開機時或登入時啟動工作，並可選擇設定結束日期、持續時間與重複間隔。

<span class="evidence-strength">最佳結論：</span>電腦上曾註冊具有此定義的工作：當這些觸發程序觸發時，這些動作會以這個帳戶執行。工作 XML 無法說明工作是否執行過，或在何時執行。具有上次執行時間的 `.job` 檔案則顯示，工作排程器服務最後一次是在該本機時間啟動此工作，並得到該狀態與結束代碼；更早的執行不會保留。

## 位置與收集 { #location-and-collection }

```text
C:\Windows\System32\Tasks\<folder>\<task name>
C:\Windows\Tasks\<task name>.job
```

請收集整個 `System32\Tasks` 樹狀結構與 `Windows\Tasks` 中的 `.job` 檔案，連同 `SOFTWARE` 登錄區（其 `TaskCache` 機碼保存每個工作在登錄中的部分及其上次執行時間）與 `Microsoft-Windows-TaskScheduler/Operational` 事件記錄。目錄輸入與 `auto-parse` 會讀取每個 `Windows\System32\Tasks` 資料夾下的所有檔案，以及直接位於每個 `Windows\Tasks` 資料夾中的 `.job` 檔案。`Windows\Tasks` 中的 `SA.DAT`（服務的狀態檔）與 `desktop.ini` 不是工作檔案。當 `-d` 指定的資料夾本身名為 `Tasks`（複製出來的 `Tasks` 資料夾）時，會讀取其中的每個檔案，工作名稱則從該資料夾起算；直接位於其中的 `.job` 檔案會當作 `.job` 檔案讀取。`-f` 可讀取任何位置的單一工作檔案、`.job` 檔案或匯出的 XML 檔案；在 `Tasks` 資料夾之外，工作會以其 URI 命名，`.job` 檔案則以其檔名去掉 `.job` 後的名稱命名（`\At1`）。每個檔案都依其內容讀取：以 `.job` 名稱儲存的工作 XML 會當作 XML 讀取，以其他名稱儲存的 `.job` 檔案則當作 `.job` 檔案讀取。

## 分析注意事項 { #analyst-cautions }

- **註冊日期是註冊程式寫入的任何值。** `RegistrationInfo/Date` 來自 XML，而非檔案系統。主控台與 `schtasks /create` 通常會寫入註冊的時間，但安裝程式或攻擊者的工具可以省略它或寫入任意值，而內建工作也常帶有 Microsoft 撰寫它們時的舊日期（2005 至 2010 年）。
- **大多數時間沒有時區偏移。** 註冊日期與觸發程序的邊界是以 XML 日期寫入的。沒有偏移時，它們是電腦的本機時間；`Z` 表示 UTC，有些則帶有 `-08:00` 之類的偏移。Juntei 會保留每個值的原樣，並在 `RegistrationTimeZone` 以及每個邊界的 `StartBoundaryTimeZone` 或 `EndBoundaryTimeZone` 中註明其基準（`Local`、`UTC` 或偏移值）。
- **觸發程序是排程，而非執行。** 開始邊界是觸發程序開始生效的時間，可能遠早於或遠晚於工作註冊的時間。它無法證明工作曾經執行。上次執行時間與結果在 [TaskCache](taskcache.md) 中；工作排程器記錄會記下每次執行（事件 100、102、200 與 201）。
- **檔案與登錄可能不一致。** 工作排程器會在 `TaskCache` 中保存每個工作的副本。在遭竄改、註冊不完整或損毀之後，工作可能只存在於其中一方，或兩邊的動作不同。請比較兩者：此命令與 `parse-registry taskcache` 的動作資料列共用 `TaskName` 與從零起算的 `ActionIndex`。
- **此處的 `Hidden` 是工作的設定。** 設定了 `Settings/Hidden` 的工作，除非選擇「顯示隱藏的工作」，否則不會出現在主控台中。許多內建工作都使用此設定。TaskCache 的 `Hidden` 則是另一回事：指登錄項目遭到修改以隱藏該工作。
- **名稱、作者與描述都是自由文字。** 內建工作使用 `$(@%SystemRoot%\system32\defragsvc.dll,-801)` 之類的資源字串。任何註冊工作的人都可以寫入任意作者，因此工作可以自稱屬於 Microsoft，並放在 `\Microsoft\` 資料夾中。
- **URI 與檔案路徑不同**，表示檔案曾被重新命名，或以其他名稱複製進來。此時 `PathMatchesURI` 為 `false`，摘要也會列出這類工作。部分內建工作的 URI 沒有開頭的反斜線，這不算差異。
- **帳戶是主體的帳戶。** 動作會以其 `Context` 所指定的主體執行；沒有 `Context` 時，則以唯一的主體執行。`User` 是該主體的使用者，若沒有使用者則為其群組（由 `UserSource` 說明是哪一種）。Juntei 會為 `S-1-5-18`（`NT AUTHORITY\SYSTEM`）與 `S-1-5-4`（`INTERACTIVE`）等已知 SID 加上名稱；其他 SID 則保持原樣。`LogonType` 為 `Password` 表示註冊工作時儲存了密碼；`RunLevel` 為 `HighestAvailable` 則會以該帳戶的最高權限執行工作（對系統管理員而言即為提高權限執行）。
- **COM 處理常式動作會執行 DLL。** 請在 `SOFTWARE` 登錄區中查詢其類別 ID（`Classes\CLSID\{…}\InprocServer32`），以找出是哪一個 DLL。
- **電子郵件與訊息動作已過時。** Windows 8 及更新版本已不再支援；若出現在最近註冊的工作中，並不尋常。
- **損毀時仍會保留已讀取的內容。** 被截斷或 XML 損壞的檔案仍會產生一筆記錄，包含在損毀處之前讀取到的值，並由 `Problems` 說明讀取停在何處。結構描述中沒有的元素與屬性會原樣保留在 `UnknownXML` 中。不是工作 XML 的檔案（空檔案、其他類型的 XML）會在輸出中列為未讀取，並計入摘要。

關於 `.job` 檔案：

- **`.job` 檔案只保留最近一次執行。** 每次執行都會覆寫 `LastRunTime`、`ExitCode` 與 `Status`。更早的執行記錄於工作排程器事件記錄中。從未執行過的工作沒有上次執行時間，狀態為 `SCHED_S_TASK_HAS_NOT_RUN`。
- **上次執行時間是本機時間。** 它是不含時區的 SYSTEMTIME：服務寫入時電腦的本機時間。`LastRunTimeZone` 為 `Local`。換算前請先確認電腦在該日期的時區（`SYSTEM` 登錄區），並對 `super-timeline` 使用 `--assume-offset`。Juntei 會檢查儲存的星期幾是否與日期相符，不符時會回報。
- **結束代碼屬於上次執行。** 當上次執行已結束時（`SCHED_S_TASK_READY`），`ExitCode` 是程式的結束代碼；在執行期間或工作從未執行時，它不代表任何意義。使程式無法啟動的錯誤也會透過結束代碼傳遞。`Status` 是工作的狀態：就緒、執行中、已停用、尚未執行、已終止（執行遭到停止），或其他 `SCHED_S_*` 或 `SCHED_E_*` 值。`JobDetails.StartError` 保存上次啟動錯誤。有名稱的值會顯示名稱，例如 `SCHED_S_TASK_RUNNING (0x00041301)`。
- **`.job` 檔案沒有執行身分帳戶。** 帳戶由服務儲存，而不在檔案中，因此 `User` 為空。`Author` 是建立工作的程式所寫入的自由文字（通常是建立工作的使用者）。同名的工作 XML 中有帳戶。
- **同一個工作可能出現兩次。** 透過 1.0 介面註冊的工作同時有 `.job` 檔案與工作 XML。兩筆記錄的 `TaskName` 相同（`\At1`），可由 `Format` 區分。XML 有帳戶與註冊資訊，`.job` 檔案則有上次執行。若有 `.job` 檔案卻沒有對應的工作 XML，或反之，可能表示其中一方遭到刪除，或是從別處複製進來。
- **不驗證簽章。** Windows 可以用擁有者的 SID、UUID 與程式的雜湊為 `.job` 檔案簽章。簽章保留在 `JobDetails.Signature` 中，但沒有該電腦的金鑰就無法驗證。
- **未定義的旗標位元很常見。** Windows 寫入的檔案可能會設定規格中沒有命名的工作旗標位元；plaso 的 Windows 7 測試檔案就設定了 `0x20800000`。這些位元保留在 `Settings.UndefinedFlags` 中，本身並不代表遭到竄改。
- **會檢查位移與長度。** 每個位移、字串長度與觸發程序數量都會對照檔案檢查。損毀的檔案仍會保留可讀取的內容：超出檔案結尾的字串會保留可讀取的部分；觸發程序之前的資料無法讀取時，會依其位移找出觸發程序；最多解碼 256 個觸發程序。未知的產品或檔案版本、觸發程序類型與優先順序會在 `Problems` 中回報，檔案仍會繼續讀取。

## 使用 Juntei 剖析 { #parse-with-juntei }

```text
Usage: juntei parse-file scheduled-tasks <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Windows\System32\Tasks folders and Windows\Tasks\*.job files (or read a copied Tasks folder)
  -f, --file <FILE>      Parse one task file, .job file or exported task XML

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file scheduled-tasks -d evidence/ -o scheduled-tasks.csv
juntei parse-file scheduled-tasks -d evidence/ -t jsonl | jq 'select(.Hidden == true)'
juntei parse-file scheduled-tasks -f exported-task.xml -t json
juntei parse-file scheduled-tasks -f At1.job -t json
```

CSV 是預設檔案格式。指定 `-t csv`、`-t json` 或 `-t jsonl` 而不指定 `-o` 時，記錄會寫至標準輸出。兩個選項都不指定時，只顯示摘要：工作（以及其中停用與隱藏的數量）、格式（有 `.job` 檔案時，包含其中有上次執行時間的數量）、依類型區分的動作與觸發程序、執行工作的帳戶、URI 與路徑不符的工作，以及 `\Microsoft\` 以外的每個工作執行什麼（`.job` 檔案則附上其上次執行）。加入 `-C` 可覆寫現有輸出。即使使用 `-C`，輸出也絕不會寫入並覆蓋任何一個輸入檔案。

Juntei 會**為每個動作寫入一筆記錄**，依路徑順序逐一處理每個工作。有三個動作的工作會產生三筆記錄，沒有動作的工作仍會產生一筆。每筆記錄都包含整個工作，因此依命令、帳戶或設定篩選時，不需聯結就能找到工作，而且資料列能與 TaskCache 的資料列對應。觸發程序以句子的形式放在 `Triggers` 中，例如 `Every 2 weeks on Monday and Friday from 2024-03-04T22:30:00-05:00` 或 `At logon of any user, delay 30 seconds`，完整內容則在 `TriggerDetails` 中。`.job` 檔案只有一個程式，因此只產生一筆記錄：其應用程式名稱為 `Command`、參數為 `Args`、註解為 `Description`，觸發程序則以與工作 XML 觸發程序相同的文字描述（`Every 3 days from 2024-03-05T09:00:00 (local time)`）。

讀取有上限：超過 8 MiB 的檔案不會讀取，而每個檔案最多讀取 65,536 個元素、128 層深度、觸發程序、動作與主體各 256 個，以及 256 個未知元素，每個最多 16,384 個字元。不使用文件類型宣告，也絕不展開實體。`.job` 檔案最多讀取 256 個觸發程序，以及其後 4,096 位元組的資料。

## 輸出欄位 { #output-fields }

| 欄位 | 判讀 |
|---|---|
| `RegistrationDate` | `RegistrationInfo/Date` 的原樣。工作沒有此值時為空。不是檔案系統時間，也無法證明工作建立的時間。 |
| `RegistrationTimeZone` | 日期的基準：`Local`（沒有偏移；電腦的本機時間）、`UTC` 或偏移值（`+09:00`）。值不是日期時為空。 |
| `LastRunTime` | `.job` 檔案最近一次執行的原樣時間（`2024-03-05T09:14:22.123`），為電腦的本機時間。工作尚未執行、工作 XML，或值不是日期時間時為空（原始值在 `JobDetails.LastRunSystemTime` 中）。 |
| `LastRunTimeZone` | 有上次執行時間時為 `Local`。 |
| `TaskName` | 工作在 `Tasks` 資料夾下的路徑（`\Microsoft\Windows\Defrag\ScheduledDefrag`），或 `.job` 檔案去掉 `.job` 後的名稱（`\At1`）。在 `Tasks` 資料夾之外則為工作 XML 的 URI（沒有 URI 時為檔名）。 |
| `Enabled`、`Hidden` | 工作的 `Settings/Enabled` 與 `Settings/Hidden`；檔案未指定時採用結構描述的預設值（啟用、不隱藏）；`.job` 檔案則取自其 `TASK_FLAG_DISABLED` 與 `TASK_FLAG_HIDDEN` 旗標。值不是 true 或 false 時為空。 |
| `ActionIndex` | 動作在工作中的位置，從 0 起算。沒有動作的工作為空。 |
| `ActionCount` | 工作有幾個動作。 |
| `ActionType` | `Exec`、`ComHandler`、`SendEmail` 或 `ShowMessage`（其他名稱只會出現在損毀或捏造的檔案中，並由 `Problems` 回報）。 |
| `Command`、`Args`、`WorkingDirectory` | 程式動作的命令、參數與工作目錄（`.job` 檔案的應用程式名稱、參數與工作目錄），保持原樣：不展開環境變數。 |
| `COM-ClassID` | COM 處理常式的類別 ID。 |
| `ActionData` | COM 處理常式的資料（含有元素時為原樣的 XML）、電子郵件的 `From -> To: Subject`，或訊息的 `Title: Body`。 |
| `User` | 執行動作的帳戶，已知 SID 會加上名稱。`.job` 檔案不記錄帳戶，因此為空。 |
| `UserSource` | `Principal UserId` 或 `Principal GroupId`。 |
| `LogonType`、`RunLevel` | 主體的登入類型（`InteractiveToken`、`Password`、`S4U`、…）與執行層級（`LeastPrivilege` 或 `HighestAvailable`）。 |
| `Triggers` | 以文字描述的每個觸發程序，依檔案中的順序排列。沒有偏移的邊界會標示 `(local time)`，`.job` 檔案的所有日期也是如此。 |
| `ExitCode` | `.job` 檔案中上次執行的結束代碼，以十六進位表示；若為 `SCHED_*` 值則附上名稱。 |
| `Status` | `.job` 檔案的狀態：`SCHED_S_TASK_READY (0x00041300)`、`SCHED_S_TASK_RUNNING`、`SCHED_S_TASK_HAS_NOT_RUN`、`SCHED_S_TASK_DISABLED`、`SCHED_S_TASK_TERMINATED` 或其他值。 |
| `Author`、`Description`、`URI` | 原樣的註冊資訊（`.job` 檔案的作者與註解；它沒有 URI）。 |
| `PathMatchesURI` | URI 是否就是工作的路徑（忽略開頭的反斜線與大小寫）。在 `Tasks` 資料夾之外使用 `-f`，或沒有 URI 時為空。 |
| `TaskSource`、`TaskVersion`、`Documentation` | `RegistrationInfo/Source`、`Version` 與 `Documentation`。 |
| `SecurityDescriptor` | `RegistrationInfo/SecurityDescriptor`，原樣的 SDDL 字串。 |
| `Context` | 動作的 `Context` 所指定的主體 ID。 |
| `UserID`、`GroupID` | 該主體原樣的 `UserId` 與 `GroupId`。 |
| `Settings` | 每項設定的原樣（`"true"`、`"PT72H"`），巢狀設定（`IdleSettings`、`NetworkSettings`、`RestartOnFailure`、`MaintenanceSettings`）則為物件。`.job` 檔案則為：`ErrorRetryCount`、`ErrorRetryIntervalMinutes`、`IdleDeadlineMinutes`、`IdleWaitMinutes`、`Priority`（優先順序類別）、`MaximumRunTimeMilliseconds`，以及附有 `FlagNames` 與 `UndefinedFlags` 的 `Flags`。 |
| `TriggerDetails` | 每個觸發程序一個物件：`Type`、`ID` 與每個原樣的值、`StartBoundaryTimeZone` 與 `EndBoundaryTimeZone`、排程、重複，以及事件觸發程序的 `Subscription` 與 `ValueQueries`。`UserID` 會附上其 `User` 名稱。`.job` 檔案則為：`Type`（`ONCE`、`DAILY`、`WEEKLY`、`MONTHLYDATE`、`MONTHLYDOW`、`EVENT_ON_IDLE`、`EVENT_AT_SYSTEMSTART`、`EVENT_AT_LOGON`）、`BeginDate`、`StartTime`、`EndDate`、`DurationMinutes`、`IntervalMinutes`、附有 `FlagNames` 的 `Flags`、依類型而定的 `DaysInterval`、`WeeksInterval`、`DaysOfWeek`、`DaysOfMonth`、`WhichWeek` 與 `Months`、原始的 `TriggerSpecific` 值，以及 `TriggerSize`。 |
| `PrincipalDetails` | 每個主體一個物件，包含每個值以及 `User` 或 `Group` 名稱。 |
| `ActionDetails` | 該記錄之動作的每個值（包括電子郵件的 `HeaderFields` 與 `Attachments`）。 |
| `TaskData` | 工作本身的 `Data` 元素，或以十六進位表示的 `.job` 檔案使用者資料。 |
| `JobDetails` | `.job` 檔案的其餘內容：`ProductVersion` 與 `ProductName`（寫入檔案的 Windows 版本）、`FileVersion`、`UUID`、`ApplicationNameOffset`、`TriggerOffset`、`LastRunSystemTime`（原始欄位）、`RunningInstanceCount`、`UserDataSize`、附有 `StartError` 與 `TaskFlags` 的 `ReservedDataSize`、`TriggerCount`、`Signature`，以及觸發程序之後的資料。工作 XML 為空。 |
| `UnknownXML` | 結構描述中沒有的元素與屬性，或位於其他命名空間者，保持原樣並註明位置（`Task/Settings: <Shiny>true</Shiny>`）。 |
| `Format`、`FormatVersion` | `XML` 以及 `<Task>` 的 `version` 屬性（工作儲存時所依據的結構描述版本），或 `JOB` 以及 `.job` 檔案的格式版本（`1`）。 |
| `SourceFile` | 工作檔案，為相對於輸入目錄的路徑；使用 `-f` 時則為其檔名。 |
| `Problems` | XML 錯誤與讀取停止的位置、不是日期或布林值的值、缺少的命令或類別 ID、未指向任何主體的 `Context`、多於一個的主體，以及不是有效 UTF-16 或 UTF-8 的文字。`.job` 檔案則為：不符合檔案大小的位移、長度與數量，未知的版本、優先順序與觸發程序類型，無效的日期與時間，以及觸發程序之後不是簽章的資料。請勿隱藏。 |

在 CSV 中，文字清單以 `; ` 連接，詳細資料則為精簡的 JSON。JSON 與 JSONL 保留相同的欄位：`Enabled`、`Hidden` 與 `PathMatchesURI` 為布林值，`ActionIndex` 與 `ActionCount` 為數字，`Triggers`、`UnknownXML` 與 `Problems` 為清單，詳細資料（包括 `JobDetails`）為物件與清單，空值為 `null`。

## 時間軸行為 { #timeline-behavior }

`auto-parse` 會將記錄儲存為 `Persistence/ScheduledTasks.csv`（或 `.json`／`.jsonl`），並加入合併的 `-j` 時間軸。`super-timeline` 會為每個動作，在其工作的 `RegistrationDate` 產生一個 `Scheduled task registration date (as written in the task)` 事件，以工作名稱作為路徑、帳戶作為使用者，並將命令或類別 ID 放入詳細資料。沒有偏移的日期是本機時間，需要 `--assume-offset`。`.job` 檔案的工作會在其 `LastRunTime` 成為一個 `Scheduled task last recorded run (.job file)` 事件，並將命令、結束代碼與狀態放入詳細資料：這是工作排程器服務記錄的執行，而且只有最近一次。它一律是本機時間，因此需要 `--assume-offset`。兩種時間都沒有的工作只會留在剖析結果中。觸發程序的邊界與日期絕不會成為事件：它們是排程，而不是已發生的事。

## 調查策略 { #investigation-strategy }

1. 閱讀摘要中 `\Microsoft\` 以外的工作所執行命令的清單，再找出 `\Microsoft\` 內命令不是 Windows 程式的工作。
2. 篩選隱藏的工作、`LogonType` 為 `Password` 或 `S4U` 的工作、`RunLevel` 為 `HighestAvailable` 的工作，以及命令位於使用者可寫入的資料夾（`AppData`、`ProgramData`、`Users\Public`、`Temp`）或會執行指令碼主機（`powershell -enc`、`cmd /c`、`mshta`、`rundll32`、`regsvr32`、`wscript`）的工作。
3. 檢查較短的重複間隔，以及會讓程式持續執行的登入、開機與事件觸發程序。
4. 依 `TaskName` 與 `ActionIndex` 與 `parse-registry taskcache` 的結果比較，並檢查其上次執行時間與結果。
5. 將工作名稱與 Security 事件 4698 至 4702、工作排程器事件 106（已註冊）、140（已更新）、141（已刪除）以及 200 與 201（動作已啟動與已完成）交叉比對，並將命令與 Prefetch 及處理程序建立事件交叉比對。
6. `.job` 檔案代表透過舊介面註冊的工作（`at` 工作或舊的安裝程式）；請與相同 `TaskName` 的工作 XML 比較。

## 測試過的版本 { #tested-versions }

測試使用 DFIR Artifact Museum 中 Windows 10 與 Windows Server 2022 的工作檔案（全部 204 個，其中 15 個收錄於 Juntei 的測試中），以及涵蓋每種觸發程序與動作類型、每項設定、兩種位元組順序的 UTF-16、UTF-8、填補、未知元素與損毀檔案的合成檔案。以 Python 的 ElementTree 進行的獨立讀取，在全部 204 個公開檔案中都得到相同的值。

`.job` 檔案：測試使用 plaso 測試資料中的 Windows 7 檔案（`wintask.job`），以及依規格以 Windows Vista、7、8、8.1 與 10 的產品版本撰寫的合成檔案，涵蓋每個欄位、每種觸發程序類型、狀態代碼、工作簽章與損毀檔案。以 Python 的 `struct` 模組進行的獨立讀取，在所有檔案中都得到相同的值，而 `wintask.job` 也得到 plaso 測試所預期的值。找不到其他以相容授權公開的 `.job` 檔案，因此尚未測試由 Windows Vista、8、8.1 與 10 寫入的檔案。

## 延伸資訊 { #further-details }

- [工作排程器快取](taskcache.md)：每個工作在登錄中的部分，以及上次執行時間
- [Persistence Hunter](../commands/persistence-hunter.md)：將工作動作與其他持續存取機制一併評分
- [Microsoft：工作排程器結構描述](https://learn.microsoft.com/en-us/windows/win32/taskschd/task-scheduler-schema)
- [Microsoft：MS-TSCH 第 2.4 節，.JOB 檔案格式](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18)
- [Microsoft：工作排程器錯誤與成功常數](https://learn.microsoft.com/en-us/windows/win32/taskschd/task-scheduler-error-and-success-constants)
- [plaso：Windows 工作排程器 .job 檔案剖析器](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/winjob.py)
- [Microsoft：schtasks](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/schtasks)
- [MITRE ATT&CK T1053.005 Scheduled Task](https://attack.mitre.org/techniques/T1053/005/)
- [DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum)
