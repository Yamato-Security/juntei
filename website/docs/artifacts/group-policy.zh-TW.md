# 群組原則 { #group-policy }

**哪個原則可能將啟動指令碼部署到這部電腦？**

本機快取不完整時，Windows 仍可能保留連結。指令碼已登錄並不能證明它曾執行。

## 收集位置 { #sources }

保留目錄結構，以便識別原則和範圍。保留登錄區旁的交易記錄，讓工具自動重播。網域控制站的 SYSVOL 也可能存有範本。

- `%SystemRoot%\System32\GroupPolicy` · `%SystemRoot%\System32\GroupPolicyUsers\<SID>`
- `%SystemRoot%\System32\GroupPolicy\DataStore\0\sysvol\<domain>\Policies\{GUID}`
- `%ProgramData%\Microsoft\Group Policy\History` · `%LOCALAPPDATA%\Microsoft\Group Policy\History`
- `%SystemRoot%\SYSVOL\domain\Policies\{GUID}`
- `SOFTWARE\Microsoft\Windows\CurrentVersion\Group Policy`
- `NTUSER.DAT\Software\Microsoft\Windows\CurrentVersion\Group Policy`

## 解析兩種來源 { #commands }

```shell
juntei parse-file group-policy -d evidence/ -o policies.csv
juntei parse-registry group-policy -d evidence/ -o policy-state.csv
juntei parse-file group-policy -f Registry.pol -t jsonl
juntei parse-registry group-policy -f SOFTWARE -t jsonl
```

[`auto-parse`](../commands/auto-parse.md) → `<host>/SystemInformation/`

- `GroupPolicy.csv` (`group-policy`) — 本機原則、快取範本、登錄設定、安全性範本、喜好設定及指令碼登錄資訊
- `Registry-GroupPolicy.csv` (`registry-group-policy`) — 電腦與使用者的原則連結、清單、歷程記錄、網域控制站及處理時間

## 判讀結果 { #interpretation }

`GPO-GUID` · `Domain` · `Host` · `Scope` · `User` · `UserSID` · `ItemUID` · `ExtensionGUID`

比對兩個來源的原則 GUID 與網域，再區分電腦與使用者記錄。喜好設定項目和延伸模組各有識別碼。空白表示來源缺少該資訊。

### 群組原則檔案 { #files }

- `scripts.ini` · `psscripts.ini` → `Section`, `Order`, `Command`, `Parameters`. 一起檢查命令及引數。順序欄可能是指令碼編號、原則項目索引或 INI 行號。Juntei 不會執行命令。
- `Registry.pol` · `GptTmpl.inf` · `Preferences\*.xml` → `Name`, `Action`, `KeyPath`, `ValueName`, `ValueType`, `ValueData`. 查看設定內容及動作。原則也可以刪除值。判斷適用對象前，請先查看原始項目及其目標篩選條件。
- `GPT.ini` → `Version`, `UserVersion`, `MachineVersion`. 範本版本的高 16 位元和低 16 位元分別記錄使用者和電腦部分的變更次數。
- `GPO.cmt` · `comment.cmtx` → `PolicyComment` (`ValueData`, `Raw`).

### 群組原則登錄狀態 { #registry }

- `GPLink-List` → `PolicyLink`. `GPO-List` → `PolicyList`. `History` · `DataStore` · `Shadow` · `ExtensionState`.
- `DisplayName` · `DSPath` · `FileSysPath` · `Link` · `Enabled` · `NoOverride` · `Disabled` · `AccessDenied` · `WQLFilterPass` · `Status` · `DCName`. 連結指出可能適用的原則。分別檢查清單、歷程記錄、停用旗標、存取檢查和 WMI 篩選結果。只有明確記錄名稱時才能識別網域控制站。
- `Version` → `ContainerVersion`, `FileSystemVersion`. 登錄清單會列出同一範圍的目錄與檔案系統版本。兩者不同時應查明原因。

### [`super-timeline`](../commands/super-timeline.md) { #timeline }

`Changed` · `KeyLastWritten` · `StartTime` · `EndTime` · `RefreshDateTimeRaw`

時間軸區分喜好設定編輯時間（UTC）、登錄機碼最後寫入時間和處理開始與結束時間。原始重新整理字串缺少可靠的時區偏移量，與沒有時間的指令碼登錄記錄一樣不納入時間軸。

`RecordType` · `PolicySource` · `SourcePath` · `HiveType` · `TransactionLogStatus` · `LogsApplied` · `Problems` · `Raw`

查看來源路徑、交易記錄狀態及解析問題。原始詳細資料保留其他設定。喜好設定 XML 中的密碼屬性已遮蔽，但引數和登錄值仍可能包含機密資料。

```text
SystemInformation/Registry-GroupPolicy.csv
PolicyLink   Machine   11111111-2222-3333-4444-555555555555   Enabled=1

SystemInformation/GroupPolicy.csv
Script       Machine   11111111-2222-3333-4444-555555555555   Startup   example.cmd
```

只有登錄痕跡而沒有對應檔案，可能是收集不完整或快取已更新。報告執行前，請先查核該主機的處理程序建立事件。

支援 UTF-8 和 UTF-16。超過 32 MiB 的檔案會回報錯誤，含 DTD 的 XML 會遭拒。登錄檢視只涵蓋現存機碼。調查已刪除項目請使用通用登錄區讀取命令。

```shell
juntei parse-registry read -f SOFTWARE --recover-deleted --key-regex 'Group Policy' -o keys.csv
```

## 深入瞭解 { #further-details }

- [Microsoft Learn · Group Policy processing](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/manage/group-policy/group-policy-processing)
- [MS-GPOL · GPO list](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/78591ad0-0aac-40fe-befd-5249191f9b66) · [GPT.ini](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/59bb540a-64f4-4c52-9c55-5ca2fd2c0270)
- [MS-GPREG · Registry.pol](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpreg/5c092c22-bf6b-4e7f-b180-b20743d368f5) · [MS-GPSB · GptTmpl.inf](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpsb/fa15485d-ae9f-456e-a08f-81f2e5725a7e)
- [MS-GPSCR · Scripts](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpscr/ff1fd13e-1e18-4160-9b50-0263e108e5e1) · [MS-GPPREF · XML](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gppref/55d49337-d652-4268-95b2-cfdf21e99ca4)
- [Microsoft Learn · Group Policy Preferences history](https://learn.microsoft.com/en-us/troubleshoot/windows-server/group-policy/remove-this-item-if-it-is-no-longer-applied-option)
