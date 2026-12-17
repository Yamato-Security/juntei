# Active Directory 中的群組原則 { #group-policy-in-active-directory }

## 群組原則的儲存方式 { #how-group-policy-is-stored }

群組原則物件（GPO）由兩個部分組成：

- **群組原則容器**（GPC）：Active Directory 網域分割區中、位於 `CN=Policies,CN=System,<domain>` 之下
  的 `groupPolicyContainer` 物件。它保存 GPO 的名稱（即其 GUID）、顯示名稱、狀態（`flags`：1 停用使用者
  設定，2 停用電腦設定）、版本（`versionNumber`：使用者版本位於高 16 位元，電腦版本位於低 16 位元）、
  兩個半部（電腦設定與使用者設定）各自所需的用戶端延伸（`gPCMachineExtensionNames`、
  `gPCUserExtensionNames`）、其 WMI 篩選器（`gPCWQLFilter`）以及其權限；
- **群組原則範本**（GPT）：SYSVOL 中的資料夾 `Policies\{GUID}\`，會複寫到每一台網域控制站。它保存
  `GPT.INI`（相同的版本）與各項設定：`Registry.pol`、指令碼、安全性範本 `GptTmpl.inf`、群組原則喜好
  設定的 XML 檔案，以及軟體安裝套件。

GPO 在被連結之前不會產生任何作用。網域、OU 或站台的 `gPLink` 屬性以 `[LDAP://<GPO DN>;<options>]`
項目列出其 GPO：選項 1 停用連結，選項 2 強制連結。最後一個項目的連結順序為 1，優先順序最高。容器上的
`gPOptions` 為 1 時會封鎖繼承：其上層容器的連結不再套用，但強制的連結除外。電腦或使用者位於其網域，以及
其上每一層 OU 之連結的範圍內；群組原則用戶端不會讀取 `CN=Users` 與 `CN=Computers` 等 `CN=` 容器上的
連結。

位於範圍內的 GPO，只有在其權限同時授予帳戶**讀取**與**套用群組原則**擴充權限（安全性篩選），而且在設有
WMI 篩選器時，篩選器的每一個查詢都能在該電腦上傳回結果，才會套用到該帳戶。預設情況下，Authenticated
Users 擁有這兩項權限，而 Domain Admins、Enterprise Admins 與 SYSTEM 可以編輯該 GPO。

<span class="evidence-strength">最佳結論：</span>資料庫說明了截至副本當時，存在哪些 GPO、它們如何連結、
誰可以套用與編輯它們，以及每個屬性最後一次變更的時間。它依上述規則顯示哪些帳戶位於範圍內；至於 GPO
是否確實在某台電腦上執行，則要由該電腦本身的證據來證明。

## 電腦記錄的內容 { #what-the-computers-record }

每台電腦會將其最後一次群組原則處理的結果，記錄在其 `SOFTWARE` 登錄區的
`Microsoft\Windows\CurrentVersion\Group Policy` 之下：

| 機碼 | 保存的內容 |
|---|---|
| `State\Machine` 與 `State\<user SID>` | 帳戶在最後一次處理時的 DN 與站台，以及該次處理的開始與結束（`Extension-List\{00000000-…}`） |
| `State\…\GPO-List\<n>` | 每一個已處理的 GPO：其 GUID、顯示名稱、版本、連結，以及它是否因安全性篩選（`AccessDenied`）或因其 WMI 篩選器（`WQLFilterPass`）而遭拒 |
| `History\{CSE}\<n>` 與 `Shadow\{CSE}\<n>` | 每個用戶端延伸套用到電腦的 GPO |
| `NTUSER.DAT`：`Software\Microsoft\Windows\CurrentVersion\Group Policy\History\{CSE}\<n>` | 使用者的相同資訊 |

群組原則快取（`C:\Windows\System32\GroupPolicy\DataStore\<n>\sysvol\<domain>\Policies\{GUID}\`）
保存電腦已套用之 GPO 資料夾的副本，而 `C:\Windows\System32\GroupPolicy\` 保存本機原則。Juntei 會以讀取
SYSVOL 的方式讀取它們。[群組原則檔案與登錄狀態指南](group-policy.md)說明了這些機碼與檔案；
`gpo-analysis` 以相同的剖析器讀取它們。對應的事件記錄是
`Microsoft-Windows-GroupPolicy/Operational` 記錄：事件 5312 與
5313 列出已套用的 GPO，以及被篩選掉的 GPO 與其原因，例如 `Denied (WMI Filter)` 或
`Denied (Security)`。請使用 [Hayabusa](https://github.com/Yamato-Security/hayabusa) 分析該記錄；
`gpo-analysis` 不會讀取事件記錄。

## 位置與收集 { #location-and-collection }

```text
C:\Windows\NTDS\ntds.dit, edb.log, edbNNNNN.log, edb.chk
C:\Windows\Logs\edb*.log
C:\Windows\SYSVOL\domain\Policies\{GUID}\
C:\Windows\SYSVOL_DFSR\domain\Policies\{GUID}\
C:\Windows\System32\config\SOFTWARE
C:\Users\<user>\NTUSER.DAT
C:\Windows\System32\GroupPolicy\
```

資料庫的資料夾可能不同（其路徑記錄在網域控制站的 `SYSTEM` 登錄區中，位於
`Services\NTDS\Parameters`）。請收集整個資料夾：網域控制站執行期間資料庫處於開啟狀態，而其最新的變更在
寫入資料庫之前只存在於交易記錄檔中。請從同一台網域控制站收集 SYSVOL，並從其他電腦收集其 `SOFTWARE` 與
`NTUSER.DAT` 登錄區（連同其交易記錄檔）以及其 `System32\GroupPolicy` 資料夾。記錄檔未經重播的副本，請參閱
[dirty 資料庫](../commands/gpo-analysis.md#a-dirty-database)。

同一個機碼也記錄了交易記錄檔的資料夾（`Database log files path`）和檢查點的資料夾（`DSA Working Directory`），它們可能位於其他磁碟區。請一併收集。若收集資料中有 `SYSTEM` 登錄區，Juntei 會從中找到記錄檔。

## 判讀資料表 { #reading-the-tables }

### GPOs { #gpos }

- `Domain` 是 GPO 所屬的網域。`PartialReplica` 標示通用類別目錄所保存的另一個網域之 GPO 唯讀副本：它會
  被列出，但其計數以及 SYSVOL 與主機欄位都保持空白（請參閱 [gpo-analysis](../commands/gpo-analysis.md)
  的判讀限制）。
- `Status`、`Flags`、`VersionNumber`、`UserVersion` 與 `ComputerVersion` 為 AD 所保存的值。版本為 0
  的半部對用戶端而言沒有任何設定（`HalfEmpty` 計算因此被排除的帳戶數）。
- `MachineExtensions` 與 `UserExtensions` 列出各半部所需的用戶端延伸。用戶端通常只會執行這些延伸。
- `Created` 與 `Changed` 是 `whenCreated` 與 `whenChanged`。`VersionChanged`、`FlagsChanged`、
  `PermissionsChanged`、`MachineExtensionsChanged`、`UserExtensionsChanged`、
  `WMI-FilterLinkChanged`、`FileSysPathChanged` 與 `NameChanged` 是取自複寫中繼資料的各屬性最後一次
  變更；`LastChangeDC` 是做出其中最新一次變更的網域控制站。
- `Links` 計算已啟用的連結數，`LinkedTo` 列出每一個連結。`InScopeUsers` 與 `InScopeComputers` 計算
  連結範圍內的帳戶數；`AffectedUsers` 與 `AffectedComputers` 計算 GPO 所套用的帳戶數。
  `DeniedBySecurityFiltering`、`NotGranted`、`HalfDisabled` 與 `HalfEmpty` 計算其餘的帳戶；
  `WMI-FilterPass`、`WMI-FilterFail` 與 `WMI-FilterUnknown` 則計算 WMI 篩選器的估計結果。
- 有 SYSVOL 時：`SysvolFolder`、`SysvolVersion`（及其兩個半部）與 `VersionMismatch`；與 AD 不同的
  `GPT.INI` 版本，可能表示 SYSVOL 曾在未使用群組原則工具的情況下被編輯。`UnregisteredExtensions` 列出
  SYSVOL 內容需要、但 AD 並未列出的延伸。
- 有已收集的電腦時：`CacheVersions`（每台電腦快取中的版本）、`HostsApplied`、`HostsDenied`、
  `HostsNotListed` 與 `HostVersions`；`HostVersionDiffers` 計算套用了與 AD 不同版本的電腦數，有助於
  推定變更的日期。
- `Tags`：`VersionMismatch`、`NoSysvolFolder`、`Unlinked`、`UnexpectedEditor`、`Deleted`、
  `HostVersionDiffers`、`InTransactionLog`、`UnregisteredExtension`、`VersionZeroWithSettings`、
  `PartialReplica`。

### Links { #links }

每個 `gPLink` 項目一列，依儲存的順序排列（`Position`）。`LinkOrder` 是 GPMC 顯示的順序（1 = 優先順序
最高，即最後一個項目）。另有 `LinkEnabled`、`Enforced`、`BlockInheritance`（容器的 `gPOptions`）與
`Applies`，後者表示用戶端是否會使用該連結：已刪除容器上的連結、`CN=` 容器上的連結、已停用的連結，以及
指向不存在或已刪除之 GPO 的連結都不會套用，而站台連結無法離線判定。`DuplicateLink` 標示在同一個
`gPLink` 中再次列出的 GPO（只有其第一個項目有效）。`PartialReplica` 標示通用類別目錄所保存的另一個
網域副本中容器上的連結，或指向這類網域之 GPO 的連結，這些連結不會被分析；指向資料庫未保存之網域的 GPO
的連結，其目標為 `GPO of another domain`。`LinksChanged`、`LinksChangedOn` 與
`LinksVersion` 是容器 `gPLink` 的最後一次變更；`BlockInheritanceChanged` 則是其 `gPOptions` 的最後
一次變更。

### Permissions { #permissions }

每個 DACL 項目依序各占一列，擁有者另占一列。`ApplyGroupPolicy` 與 `Read` 表示該項目是否授予安全性篩選
所需的權限；`CanEdit` 與 `EditRights` 表示它是否讓受託者能夠變更 GPO（寫入、建立、刪除、變更權限或
擁有者）。`UnexpectedEditor` 標示 Domain Admins、Enterprise Admins、SYSTEM 與 CREATOR OWNER 以外的
編輯者，或是上述對象、Administrators 群組、Group Policy Creator Owners 及其成員以外的擁有者。標示為
`Inherit only` 的項目不會套用到 GPO 本身。編輯 GPO 的設定還需要其 SYSVOL 資料夾的寫入權限，而資料庫
不會記錄這一點。

### Affected { #affected }

每個 GPO 半部與帳戶的組合各占一列：電腦設定對應電腦，使用者設定對應使用者。`Status` 為 `Applies`，或在
拒絕項目排除該帳戶時為 `Denied (Apply Group Policy)` 或 `Denied (Read)`（單純未獲授予權限的帳戶只會
被計數）。`Precedence` 為套用到該帳戶之 GPO 的排名（衝突時 1 勝出）。`Link`、`LinkOrder`、
`LinkEnforced`、`Inheritance` 與 `AllLinks` 說明 GPO 如何觸及該帳戶；`AllowedBy` 與 `AllowedChain`
說明是哪個受託者授予了套用群組原則權限，以及經由哪些群組，例如
`alice -> CORP\Helpdesk -> CORP\IT`。`WMI-FilterResult` 為 `Pass (estimated from AD)`、
`Fail (estimated from AD)`、`Unknown: <reason>` 或 `No WMI filter`，`WMI-FilterBasis` 則列出比較的值。
`HostEvidence` 為 `Confirmed applied`、`Denied on host (security filtering)`、
`Denied on host (WMI filter)`、`Disabled on host`、`Applied earlier (extension history only)`、
`Not in the host's applied list` 或 `No host evidence`，並附上 `HostVersion`，以及與 `AD-Version`
比較的 `HostVersionStatus`。

### Changes { #changes }

GPO、連結容器（僅 `gPLink`、`gPOptions`）或 WMI 篩選器的每個屬性各占一列。`Version` 計算該屬性的變更
次數（1：設定後從未變更）。`Changed` 與 `OriginatingDC` 說明最後一次變更是在何時、於何處做出的。若網域
控制站之後被指派了新的叫用識別碼（invocation ID；在還原備份或將虛擬機器回復到先前的快照之後），
`InvocationState` 為 `retired`，並附上 `InvocationRetiredTime`。

### Settings 與 Files { #settings-and-files }

`Settings` 保存每個 GPO 資料夾的 `parse-file group-policy` 記錄，欄位相同（請參閱
[群組原則檔案](group-policy.md#files)），前面加上 `Host`（快取或本機原則所屬的電腦）與 `GPO`（GPO 在
AD 中的名稱），後面接著 `Tags`。`RecordType` 說明讀取了什麼：`Preference`（項目位於 `Section`，工作則
附上 `Command` 與 `Parameters`）、`Script`、`RegistryPolicy`、`SecurityTemplate`、`PolicyMetadata`
等等。`Changed` 是喜好設定項目最後一次變更的時間，依 MS-GPPREF 為 UTC。`Tags` 說明設定的類型
（`ImmediateTask`、`ScheduledTask`、`Script`、`LocalAdminChange`、`LocalAccount`、`LocalGroup`、
`cpassword`、`UserRight`、`GroupMembership`、`Service`、`FileCopy`、`Autostart`、`DefenderPolicy`、
`FirewallPolicy`、`CredentialSetting`、`RemoteDesktop`、`Loopback`、`Shortcut`、`DriveMap`）；它們不
代表任何意圖。`Files` 列出這些資料夾中的每一個檔案，附上 `Source`（`SYSVOL`、
`SYSVOL (DfsrPrivate copy)`、`GP cache on <computer>` 或 `Local policy on <computer>`）、其 SHA-256、
所收集副本的時間，以及 `ExecutableOrScript` 與 `SoftwareInstallation` 標籤；若要取得檔案本身的 NTFS
時間，請使用該磁碟區的 `$MFT`。

### AppliedOnHosts、Orphans 與交易記錄檔 { #appliedonhosts-orphans-and-the-transaction-logs }

`AppliedOnHosts` 依據 `parse-registry group-policy` 的記錄，為電腦清單中的每個 GPO 各建立一列
（`List`：`State`、`History`、`Shadow`、`DataStore`、`User History`），附上 GPO 的 `Domain`、已套用的版本與
AD 版本的比較、連結、電腦的站台、機碼的最後寫入時間，以及最後一次處理的時間。`InAD` 為 `Yes`、`Deleted`、
`No`，或在 GPO 屬於資料庫未完整保存的網域時為 `Other domain (not analyzed)`。`Orphans` 連同 GPO 的
`Domain` 列出 `SYSVOL folder without a GPO in ntds.dit`、
`SYSVOL folder of a deleted GPO`、`GPO without a SYSVOL folder`、
`Link to a GPO that isn't in ntds.dit`、`Link to a deleted GPO`、
`Applied on a host but not in ntds.dit` 與 `In a host's Group Policy cache but not in ntds.dit`。對惡意
GPO 而言，這樣的一列可能是唯一的證據。`TransactionLogHits` 以 UTF-16 與 ASCII 計算每個 GPO GUID 在每個
交易記錄檔中出現的次數；對於 `ntds.dit` 中沒有的 GUID，該 GPO 的物件可能只存在於未重播的記錄檔中。

## 分析注意事項 { #analyst-cautions }

- 資料表反映的是資料庫副本。已移除的群組成員資格、先前的連結與先前的值都已不存在；複寫中繼資料只保留
  每個屬性的最後一次變更。
- 網域控制站的時鐘與複寫延遲會影響每一個目錄時間。`OriginatingDC` 指出變更是在哪一台網域控制站上做出的，
  而不是做出變更的帳戶；Security 事件記錄（稽核目錄服務變更時的事件 5136）則可以說明這一點。
- `Affected` 是以離線方式估計範圍。站台、迴路處理、項目層級目標設定與大多數 WMI 篩選器都無法判定，而
  關機或離線的電腦不會套用任何內容。
- GPP 的 `cpassword` 值是以 Microsoft 公開的金鑰加密的（MS14-025）：無論日期為何，都應將任何
  `cpassword` 資料列視為已外洩的認證。
- 已刪除的 GPO 在被清除之前，會以少數屬性保留在 `CN=Deleted Objects` 中；其 SYSVOL 資料夾通常會隨之
  刪除。
