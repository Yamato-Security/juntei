# 群組原則分析 { #group-policy-analysis }

控制了網域的攻擊者，經常利用群組原則一次觸及每一台電腦：GPO 中的立即工作、啟動指令碼或新的本機系統
管理員，會在下一次原則重新整理時，於該 GPO 所套用的每一台電腦上執行。`juntei gpo-analysis` 會從網域
控制站的 `ntds.dit` 離線重建群組原則，並在取得 SYSVOL 與已收集的電腦時一併使用，以回答下列問題：

- 有哪些 GPO、哪些已變更，以及每項設定是在何時、於哪一台網域控制站上變更的；
- 它們做了什麼（排程工作、指令碼、本機群組、服務、登錄值、使用者權限）；
- 它們連結到哪裡，以及誰可以編輯它們；
- 它們套用到誰，以及每台已收集的電腦表示自己套用了什麼；
- 哪些內容存在於某個來源，卻不在另一個來源中（只存在於 SYSVOL 的 GPO、指向不存在之 GPO 的連結、
  只存在於 dirty 資料庫交易記錄檔中的 GPO）。

[群組原則指南](../artifacts/group-policy-ad.md)說明了證據、每一個資料表，以及每個值可信任到什麼程度。

## 用法 { #usage }

```text
Version: 1.3.1 (IIS Armageddon Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei gpo-analysis -f <NTDS.DIT> -o <DIR> [OPTIONS]

Input:
  -d, --directory <DIR>  Evidence directory: its ntds.dit databases, SYSVOL and collected computers are used
  -f, --file <FILE>      File path to one ntds.dit (the transaction logs beside it are searched as well)
      --sysvol <DIR>     SYSVOL: a Policies folder, the SYSVOL folder or a collection holding it
      --hosts <DIR>      Collected computers whose registry and Group Policy cache confirm what applied
      --no-log-replay    Read ntds.dit without replaying logs. Still search the logs for GPO GUIDs

Output:
  -o, --output <DIR>        Directory to save the tables in
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl
  -C, --clobber             Overwrite files when saving
      --affected-limit <N>  Save at most this many Affected rows per GPO (the counts in GPOs stay complete)
      --no-affected         Leave out the Affected table (the counts in GPOs stay complete)

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

## 範例 { #examples }

```bash
# A domain controller's database alone
juntei gpo-analysis -f DC01/C/Windows/NTDS/ntds.dit -o gpo

# With SYSVOL and the collected computers
juntei gpo-analysis -f DC01/C/Windows/NTDS/ntds.dit --sysvol DC01/C/Windows/SYSVOL --hosts collection/ -o gpo

# A collection: the databases, SYSVOL and the computers are found in it
juntei gpo-analysis -d collection/ -o gpo -t jsonl

# A large domain: keep every count, save at most 1,000 Affected rows per GPO
juntei gpo-analysis -f ntds.dit -o gpo --affected-limit 1000
```

## 輸入 { #inputs }

- `-f` 讀取一個 `ntds.dit` 檔案，並尋找對應的交易記錄和檢查點。
- `-d` 讀取目錄下的每一個 `ntds.dit`（有多個資料庫時，每個資料庫各占輸出的一個子資料夾）、SYSVOL 的
  GPO 資料夾（`Policies\{GUID}`，包括位於 `SYSVOL_DFSR` 之下者），以及每一台已收集的電腦，尋找方式與
  `auto-parse` 相同。
- `--sysvol` 在 SYSVOL 位於其他位置時指定它：`Policies` 資料夾、`SYSVOL` 資料夾，或包含它的收集資料。
  DFS 複寫私人資料夾（`DfsrPrivate`）中的副本也會被讀取，並加上相應的標示。
- `--hosts` 指定電腦的收集資料。Juntei 會讀取每台電腦的 `SOFTWARE` 登錄區、其使用者的 `NTUSER.DAT`、
  其群組原則快取與本機原則（`System32\GroupPolicy`），並重播登錄區的交易記錄檔。

即使 `ntds.dit` 和 SYSVOL 位於不同磁碟機，`auto-parse` 也會使用 `Netlogon\Parameters\SysVol` 中登錄的 SYSVOL 路徑。請選取包含該網域控制站各磁碟區的資料夾。`gpo-analysis -d` 會將其他複本列在 `Files` 和 `Settings` 中，並在 `Problems` 中說明排除比對的原因。若要指定比對的組合，請搭配使用 `-f` 和 `--sysvol`。

原則檔案與電腦的群組原則狀態，是以 `parse-file group-policy` 與 `parse-registry group-policy` 的
剖析器讀取；請參閱[群組原則檔案與登錄狀態指南](../artifacts/group-policy.md)。

不會解密任何內容：絕不讀取密碼雜湊與資料庫的加密金鑰，群組原則喜好設定的 `cpassword` 只會回報為存在，
而不包含其值。輸入只會被讀取，且輸出目錄必須位於輸入之外。

## 輸出資料表 { #output-tables }

每次執行都會寫出相同的 13 個資料表 `GPO-<Table>.csv`（或 `.json`、`.jsonl`），即使某個資料表為空也
一樣（只有 Affected 資料表可以依要求省略）：

| 資料表 | 每一列代表 |
|---|---|
| `GPOs` | 一個 GPO：狀態、版本、延伸、WMI 篩選器、擁有者、每個重要屬性最後一次變更的時間、連結、套用對象的計數、與 SYSVOL 及主機的比較、標籤 |
| `Links` | 網域、OU 或站台上的一個 `gPLink` 項目：連結順序、是否啟用、是否強制、封鎖繼承、用戶端是否套用，以及該容器的連結最後一次變更的時間 |
| `Permissions` | GPO 之 DACL 中的一個項目，以及其擁有者：套用群組原則、讀取、可編輯 GPO 的權限，以及非預設的編輯者 |
| `WMIFilters` | 一個 WMI 篩選器：名稱、作者、查詢、時間、使用它的 GPO |
| `Affected` | GPO 的一個半部與其套用到的使用者或電腦（或被拒絕項目排除的對象），附上連結、授予權限的群組鏈、WMI 篩選器估計結果與主機的確認 |
| `Changes` | 取自複寫中繼資料的 GPO 屬性、連結容器屬性（`gPLink`、`gPOptions`）或 WMI 篩選器屬性：最後一次變更的時間、其版本與原始網域控制站 |
| `Settings` | SYSVOL 的 GPO 資料夾、電腦的群組原則快取或本機原則的一筆 `parse-file group-policy` 記錄，附上 GPO 的名稱與標籤 |
| `Files` | 上述資料夾中的一個檔案，附上其大小、找到時的時間與 SHA-256 |
| `AppliedOnHosts` | 已收集的電腦針對電腦本身或某位使用者，列為已套用或已拒絕的一個 GPO |
| `Orphans` | 在某個來源中找到、卻不在另一個來源中的一個 GPO GUID |
| `TransactionLogs` | 資料庫旁交易記錄檔組中的一個檔案 |
| `TransactionLogHits` | 在交易記錄檔中找到的一個 GPO GUID |
| `Problems` | 遇到的一個問題：資料庫狀態、遺失的記錄檔、損毀的記錄、無法讀取的檔案 |

## 調查流程 { #investigation-workflow }

1. 請先閱讀 `GPO-Problems`。處於 dirty shutdown 狀態的資料庫可能缺少其最新的變更：請參閱
   [dirty 資料庫](#a-dirty-database)。
2. 在 `GPOs` 中，依 `Created`、`Changed` 與 `*Changed` 欄位排序，找出新建立與近期變更的 GPO。請閱讀
   `Tags`：`VersionMismatch`、`UnexpectedEditor`、`UnregisteredExtension`、
   `VersionZeroWithSettings`、`InTransactionLog` 與 `NoSysvolFolder` 都值得檢視。
3. 在 `Changes` 中，追蹤重要的屬性（容器的 `gPLink`、`versionNumber`、
   `nTSecurityDescriptor`、`gPCMachineExtensionNames`），以及做出每項變更的網域控制站。
4. 在 `Permissions` 中，尋找 `UnexpectedEditor` 資料列：可以編輯 GPO，卻不是預設編輯者的帳戶。
5. 在 `Settings` 中，以 `ImmediateTask`、`ScheduledTask`、`Script`、
   `LocalAdminChange`、`cpassword`、`UserRight`、`Autostart` 與 `DefenderPolicy` 標籤篩選，並將
   `Changed` 與 `Changes` 中的時間進行比較。
6. 在 `Orphans` 與 `TransactionLogHits` 中，尋找只有 SYSVOL、某台電腦或交易記錄檔才知道的 GPO。
7. 在 `Affected` 中查看 GPO 套用到誰，然後以 `HostEvidence` 與 `AppliedOnHosts`，以及各電腦的群組原則
   事件記錄（以 [Hayabusa](https://github.com/Yamato-Security/hayabusa) 分析）加以確認。
8. 建立[超級時間軸](super-timeline.md)，將 GPO 的建立、連結變更與喜好設定變更放到其他證據之中對照。

## 判讀限制 { #interpretation-limits }

- 群組成員資格、帳戶狀態與連結反映的是資料庫副本當時的狀態，而非 GPO 被套用當時的狀態。
- 複寫中繼資料只提供每個屬性的最後一次變更，以及其版本（變更過幾次）。
- 電腦所屬的站台不會記錄在網域分割區中：站台連結會被列出但不會解析，因此連結到站台的 GPO 沒有
  `Affected` 資料列。
- 不會解析迴路處理。迴路設定會在 `Settings` 中標記為 `Loopback`。
- 只有針對 `Win32_OperatingSystem` 與 `Win32_ComputerSystem` 的簡單查詢，才會根據電腦物件估計
  WMI 篩選器；結果會註明這一點，使用者則一律為 `Unknown`。估計為 `Fail` 的資料列仍會保留。
- 安全性篩選的模型涵蓋帳戶、其群組（巢狀群組、主要群組）、Everyone、Authenticated Users，以及網域
  控制站的 ENTERPRISE DOMAIN CONTROLLERS 與網域的 BUILTIN 群組。登入工作階段的 SID（INTERACTIVE、
  NETWORK、This Organization）不在模型範圍內。
- 用戶端通常只會處理 GPO 在 AD 中的延伸清單所列出的用戶端延伸；SYSVOL 中含有未列出之延伸設定的 GPO，
  可能從未執行過。這要由主機證據與群組原則事件記錄來判定。
- 身為通用類別目錄的網域控制站，也會保存樹系中其他網域的唯讀副本，而這些副本只含部分屬性集中的屬性。
  其 GPO、容器與連結會被列出並設定 `PartialReplica`，但不會與 SYSVOL 或電腦比較，其使用者與電腦也不會
  解析。請以每個網域本身某一台網域控制站的資料庫來分析該網域。
- 每個網域都有自己的 Default Domain Policy 與 Default Domain Controllers Policy，而且其 GUID 在每個網域
  中都相同，因此 GPO 資料夾與電腦的項目會依網域與 GUID 比對。`SYSVOL\domain\Policies` 會被視為網域
  控制站本身所屬的網域；`SYSVOL\<domain>\Policies` 與快取的 `sysvol\<domain>\Policies` 則在路徑中指明
  網域。電腦的項目會從 GPO 的 `DSPath`、其 SYSVOL 路徑或其連結取得網域，若都沒有，則取自電腦本身的 DN。
  資料庫未完整保存之網域的項目，會在 `AppliedOnHosts` 中列為 `Other domain (not analyzed)`；這些項目不會
  被計數，也不算是孤立項目。

## Dirty 資料庫 { #a-dirty-database }

最新的群組原則變更可能只存在於記錄中。Juntei 先檢查網域控制站登錄（`NTDS\Parameters`）指定的資料夾，再檢查 `ntds.dit` 所在的資料夾（通常是 `Windows\NTDS`）。若無相符的登錄設定，也會檢查 `Windows\Logs`。Juntei 尋找相符的記錄，在記憶體中重播，保留原始證據。若無法安全重播或指定 `--no-log-replay`，Juntei 會讀取原始頁面，並繼續在記錄中搜尋 GPO 的 GUID。僅憑 GUID 無法證明交易已認可。

若要取得一致的副本，請在 Windows 電腦上對整個資料夾的副本進行復原。絕對不要對原始證據執行此操作：

```bat
:: a copy of the NTDS folder: ntds.dit, every edb*.log and edb.chk
esentutl /mh C:\Case\NTDS\ntds.dit
esentutl /r edb /l C:\Case\NTDS /s C:\Case\NTDS /d C:\Case\NTDS
esentutl /mh C:\Case\NTDS\ntds.dit
```

第二次標頭傾印必須顯示 `State: Clean Shutdown`。接著對復原後的副本執行 `gpo-analysis`。若未收集
記錄檔，只存在於記錄檔中的變更就無法以此方法取回。

## 在 auto-parse 與 super-timeline 中 { #in-auto-parse-and-super-timeline }

[`auto-parse`](auto-parse.md) 會對每一台存有 `ntds.dit` 的已收集電腦執行 `gpo-analysis`，並將
`--hosts` 設為整個證據，讓每一台已收集的電腦都能確認套用了什麼。資料表以 `GPO-<Table>.csv` 的名稱
位於 `LateralMovement`（JSON 位於 `LateralMovement/GPO/`），並附有 `GPO-logs.txt`。
[`super-timeline`](super-timeline.md) 會為 GPO 與 WMI 篩選器的建立與變更，以及每個屬性的最後一次變更
加上標籤。喜好設定的編輯與每台電腦的群組原則處理，則來自 `auto-parse` 也會為每台電腦解析的原則檔案與
登錄狀態。
