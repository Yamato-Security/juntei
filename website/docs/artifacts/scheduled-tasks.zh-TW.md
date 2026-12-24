# 排程工作檔案 { #scheduled-task-files }

## 檔案記錄的內容 { #what-the-files-record }

工作排程器 2.0（Windows Vista 及更新版本）會將每個已註冊的工作，以 XML 檔案的形式保存在 `C:\Windows\System32\Tasks` 下。檔案以工作名稱命名，沒有副檔名，所在的資料夾結構與工作本身的路徑相同：`\Microsoft\Windows\Defrag\ScheduledDefrag` 就是 `Tasks\Microsoft\Windows\Defrag\ScheduledDefrag`。這些檔案是帶有位元組順序標記的 UTF-16LE。`schtasks /query /xml` 與工作排程器主控台匯出的也是相同的 XML。

每個檔案都遵循 Microsoft 的工作排程器結構描述：

- **`RegistrationInfo`**：工作的 URI（即其名稱）、作者、描述、註冊日期、來源、版本、文件與安全性描述元。
- **`Triggers`**：工作何時啟動：在指定時間、依每日、每週或每月的排程、開機時、登入時、閒置時、發生事件記錄事件時、工作註冊時、工作階段變更時（連線、中斷連線、鎖定或解除鎖定），以及在 Windows 8 及更新版本的內建工作中，於 WNF 狀態變更時。每個觸發程序都可以設定開始與結束邊界（觸發程序開始生效的時間與到期的時間）、重複、延遲與時間限制。
- **`Principals`**：執行工作的帳戶（使用者或群組），及其登入類型與執行層級。
- **`Settings`**：工作是否啟用、是否隱藏、時間限制，以及閒置、網路、電源與重新啟動等設定。
- **`Actions`**：執行的內容：附有參數與工作目錄的程式、COM 處理常式（類別 ID 與資料），以及舊系統上的電子郵件與訊息方塊。

<span class="evidence-strength">最佳結論：</span>電腦上曾註冊具有此定義的工作：當這些觸發程序觸發時，這些動作會以這個帳戶執行。檔案無法說明工作是否執行過，或在何時執行。

## 位置與收集 { #location-and-collection }

```text
C:\Windows\System32\Tasks\<folder>\<task name>
```

請收集整個 `Tasks` 樹狀結構，連同 `SOFTWARE` 登錄區（其 `TaskCache` 機碼保存每個工作在登錄中的部分及其上次執行時間）與 `Microsoft-Windows-TaskScheduler/Operational` 事件記錄。目錄輸入與 `auto-parse` 會讀取每個 `Windows\System32\Tasks` 資料夾下的所有檔案。當 `-d` 指定的資料夾本身名為 `Tasks`（複製出來的 `Tasks` 資料夾）時，會讀取其中的每個檔案，工作名稱則從該資料夾起算。`-f` 可讀取任何位置的單一工作檔案或匯出的 XML 檔案；在 `Tasks` 資料夾之外，工作會以其 URI 命名。

目前尚不讀取 `C:\Windows\Tasks` 中工作排程器 1.0 的 `.job` 檔案。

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

## 使用 Juntei 剖析 { #parse-with-juntei }

```text
Usage: juntei parse-file scheduled-tasks <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Windows\System32\Tasks folders (or read a copied Tasks folder)
  -f, --file <FILE>      Parse one task file or exported task XML

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file scheduled-tasks -d evidence/ -o scheduled-tasks.csv
juntei parse-file scheduled-tasks -d evidence/ -t jsonl | jq 'select(.Hidden == true)'
juntei parse-file scheduled-tasks -f exported-task.xml -t json
```

CSV 是預設檔案格式。指定 `-t csv`、`-t json` 或 `-t jsonl` 而不指定 `-o` 時，記錄會寫至標準輸出。兩個選項都不指定時，只顯示摘要：工作（以及其中停用與隱藏的數量）、依類型區分的動作與觸發程序、執行工作的帳戶、URI 與路徑不符的工作，以及 `\Microsoft\` 以外的每個工作執行什麼。加入 `-C` 可覆寫現有輸出。即使使用 `-C`，輸出也絕不會寫入並覆蓋任何一個輸入檔案。

Juntei 會**為每個動作寫入一筆記錄**，依路徑順序逐一處理每個工作。有三個動作的工作會產生三筆記錄，沒有動作的工作仍會產生一筆。每筆記錄都包含整個工作，因此依命令、帳戶或設定篩選時，不需聯結就能找到工作，而且資料列能與 TaskCache 的資料列對應。觸發程序以句子的形式放在 `Triggers` 中，例如 `Every 2 weeks on Monday and Friday from 2024-03-04T22:30:00-05:00` 或 `At logon of any user, delay 30 seconds`，完整內容則在 `TriggerDetails` 中。

讀取有上限：超過 8 MiB 的檔案不會讀取，而每個檔案最多讀取 65,536 個元素、128 層深度、觸發程序、動作與主體各 256 個，以及 256 個未知元素，每個最多 16,384 個字元。不使用文件類型宣告，也絕不展開實體。

## 輸出欄位 { #output-fields }

| 欄位 | 判讀 |
|---|---|
| `RegistrationDate` | `RegistrationInfo/Date` 的原樣。工作沒有此值時為空。不是檔案系統時間，也無法證明工作建立的時間。 |
| `RegistrationTimeZone` | 日期的基準：`Local`（沒有偏移；電腦的本機時間）、`UTC` 或偏移值（`+09:00`）。值不是日期時為空。 |
| `TaskName` | 工作在 `Tasks` 資料夾下的路徑（`\Microsoft\Windows\Defrag\ScheduledDefrag`）。在 `Tasks` 資料夾之外則為其 URI（沒有 URI 時為檔名）。 |
| `Enabled`、`Hidden` | 工作的 `Settings/Enabled` 與 `Settings/Hidden`；檔案未指定時採用結構描述的預設值（啟用、不隱藏）。值不是 true 或 false 時為空。 |
| `ActionIndex` | 動作在工作中的位置，從 0 起算。沒有動作的工作為空。 |
| `ActionCount` | 工作有幾個動作。 |
| `ActionType` | `Exec`、`ComHandler`、`SendEmail` 或 `ShowMessage`（其他名稱只會出現在損毀或捏造的檔案中，並由 `Problems` 回報）。 |
| `Command`、`Args`、`WorkingDirectory` | 程式動作的命令、參數與工作目錄，保持原樣：不展開環境變數。 |
| `COM-ClassID` | COM 處理常式的類別 ID。 |
| `ActionData` | COM 處理常式的資料（含有元素時為原樣的 XML）、電子郵件的 `From -> To: Subject`，或訊息的 `Title: Body`。 |
| `User` | 執行動作的帳戶，已知 SID 會加上名稱。 |
| `UserSource` | `Principal UserId` 或 `Principal GroupId`。 |
| `LogonType`、`RunLevel` | 主體的登入類型（`InteractiveToken`、`Password`、`S4U`、…）與執行層級（`LeastPrivilege` 或 `HighestAvailable`）。 |
| `Triggers` | 以文字描述的每個觸發程序，依檔案中的順序排列。沒有偏移的邊界會標示 `(local time)`。 |
| `Author`、`Description`、`URI` | 原樣的註冊資訊。 |
| `PathMatchesURI` | URI 是否就是工作的路徑（忽略開頭的反斜線與大小寫）。在 `Tasks` 資料夾之外使用 `-f`，或沒有 URI 時為空。 |
| `TaskSource`、`TaskVersion`、`Documentation` | `RegistrationInfo/Source`、`Version` 與 `Documentation`。 |
| `SecurityDescriptor` | `RegistrationInfo/SecurityDescriptor`，原樣的 SDDL 字串。 |
| `Context` | 動作的 `Context` 所指定的主體 ID。 |
| `UserID`、`GroupID` | 該主體原樣的 `UserId` 與 `GroupId`。 |
| `Settings` | 每項設定的原樣（`"true"`、`"PT72H"`），巢狀設定（`IdleSettings`、`NetworkSettings`、`RestartOnFailure`、`MaintenanceSettings`）則為物件。 |
| `TriggerDetails` | 每個觸發程序一個物件：`Type`、`ID` 與每個原樣的值、`StartBoundaryTimeZone` 與 `EndBoundaryTimeZone`、排程、重複，以及事件觸發程序的 `Subscription` 與 `ValueQueries`。`UserID` 會附上其 `User` 名稱。 |
| `PrincipalDetails` | 每個主體一個物件，包含每個值以及 `User` 或 `Group` 名稱。 |
| `ActionDetails` | 該記錄之動作的每個值（包括電子郵件的 `HeaderFields` 與 `Attachments`）。 |
| `TaskData` | 工作本身的 `Data` 元素。 |
| `UnknownXML` | 結構描述中沒有的元素與屬性，或位於其他命名空間者，保持原樣並註明位置（`Task/Settings: <Shiny>true</Shiny>`）。 |
| `Format`、`FormatVersion` | `XML` 以及 `<Task>` 的 `version` 屬性：工作儲存時所依據的結構描述版本。 |
| `SourceFile` | 工作檔案，為相對於輸入目錄的路徑；使用 `-f` 時則為其檔名。 |
| `Problems` | XML 錯誤與讀取停止的位置、不是日期或布林值的值、缺少的命令或類別 ID、未指向任何主體的 `Context`、多於一個的主體，以及不是有效 UTF-16 或 UTF-8 的文字。請勿隱藏。 |

在 CSV 中，文字清單以 `; ` 連接，詳細資料則為精簡的 JSON。JSON 與 JSONL 保留相同的欄位：`Enabled`、`Hidden` 與 `PathMatchesURI` 為布林值，`ActionIndex` 與 `ActionCount` 為數字，`Triggers`、`UnknownXML` 與 `Problems` 為清單，詳細資料為物件與清單，空值為 `null`。

## 時間軸行為 { #timeline-behavior }

`auto-parse` 會將記錄儲存為 `Persistence/ScheduledTasks.csv`（或 `.json`／`.jsonl`），並加入合併的 `-j` 時間軸。`super-timeline` 會為每個動作，在其工作的 `RegistrationDate` 產生一個 `Scheduled task registration date (as written in the task)` 事件，以工作名稱作為路徑、帳戶作為使用者，並將命令或類別 ID 放入詳細資料。沒有偏移的日期是本機時間，需要 `--assume-offset`。沒有註冊日期的工作只會留在剖析結果中。觸發程序的邊界絕不會成為事件：它們是排程，而不是已發生的事。

## 調查策略 { #investigation-strategy }

1. 閱讀摘要中 `\Microsoft\` 以外的工作所執行命令的清單，再找出 `\Microsoft\` 內命令不是 Windows 程式的工作。
2. 篩選隱藏的工作、`LogonType` 為 `Password` 或 `S4U` 的工作、`RunLevel` 為 `HighestAvailable` 的工作，以及命令位於使用者可寫入的資料夾（`AppData`、`ProgramData`、`Users\Public`、`Temp`）或會執行指令碼主機（`powershell -enc`、`cmd /c`、`mshta`、`rundll32`、`regsvr32`、`wscript`）的工作。
3. 檢查較短的重複間隔，以及會讓程式持續執行的登入、開機與事件觸發程序。
4. 依 `TaskName` 與 `ActionIndex` 與 `parse-registry taskcache` 的結果比較，並檢查其上次執行時間與結果。
5. 將工作名稱與 Security 事件 4698 至 4702、工作排程器事件 106（已註冊）、140（已更新）、141（已刪除）以及 200 與 201（動作已啟動與已完成）交叉比對，並將命令與 Prefetch 及處理程序建立事件交叉比對。

## 測試過的版本 { #tested-versions }

測試使用 DFIR Artifact Museum 中 Windows 10 與 Windows Server 2022 的工作檔案（全部 204 個，其中 15 個收錄於 Juntei 的測試中），以及涵蓋每種觸發程序與動作類型、每項設定、兩種位元組順序的 UTF-16、UTF-8、填補、未知元素與損毀檔案的合成檔案。以 Python 的 ElementTree 進行的獨立讀取，在全部 204 個公開檔案中都得到相同的值。

## 延伸資訊 { #further-details }

- [工作排程器快取](taskcache.md)：每個工作在登錄中的部分，以及上次執行時間
- [Persistence Hunter](../commands/persistence-hunter.md)：將工作動作與其他持續存取機制一併評分
- [Microsoft：工作排程器結構描述](https://learn.microsoft.com/en-us/windows/win32/taskschd/task-scheduler-schema)
- [Microsoft：schtasks](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/schtasks)
- [MITRE ATT&CK T1053.005 Scheduled Task](https://attack.mitre.org/techniques/T1053/005/)
- [DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum)
