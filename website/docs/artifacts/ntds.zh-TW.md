# Active Directory 帳戶 { #active-directory-accounts }

## 資料庫記錄了什麼 { #what-the-database-records }

網域控制站將其 Active Directory 副本保存在 ESE 資料庫 `ntds.dit` 中。網域中的每個物件都是其 `datatable` 中的一筆資料列：使用者、電腦、群組、受管理的服務帳戶、信任帳戶，以及外部安全性主體；外部安全性主體代表其他網域的帳戶與已知的身分識別。通用類別目錄還保存樹系中其他網域的唯讀部分副本。群組成員資格是 `link_table` 中的資料列，每個群組的 `member` 屬性的每個值各占一列。

`parse-ese ntds` 會列出資料庫中的每個安全性主體（包括已刪除者），並附上：

- 其身分：帳戶名稱、UPN、SID、RID、辨別名稱與物件 GUID
- 其帳戶狀態：以名稱表示的 `userAccountControl` 旗標、`adminCount`、主要群組、群組範圍與種類、SPN 與委派
- 其描述、主機名稱與作業系統
- 其時間：建立、變更、密碼設定、兩種上次登入、上次密碼錯誤、到期與刪除
- 其直接群組成員資格（名稱與 SID，以及每項成員資格加入的時間），以及之後已移除的成員資格與移除時間

它可以回答下列問題：哪些帳戶是在入侵前後建立或刪除的、哪些帳戶可以委派、哪些帳戶被 `adminCount` 標示為受保護、哪些帳戶在何時登入了這台網域控制站，以及誰在何時被加入了特殊權限群組。

絕不讀取密碼雜湊、密碼歷程記錄、Kerberos 金鑰、信任密碼與其他機密。請參閱[機密](#secrets)。

## 位置與收集 { #location-and-collection }

```text
C:\Windows\NTDS\ntds.dit, edb.log, edbNNNNN.log, edb.chk
C:\Windows\Logs\edb*.log
C:\Windows\System32\config\SYSTEM
```

資料庫的資料夾可能不同：網域控制站的 `SYSTEM` 登錄區會在 `Services\NTDS\Parameters` 中記載它，以及其交易記錄檔與檢查點的資料夾，而這些資料夾可能位於其他磁碟區。請連同記錄檔收集整個資料夾。網域控制站執行期間資料庫一直處於開啟狀態，因此從磁碟區陰影複製取得的副本通常是 dirty 的：其最新的變更只存在於記錄檔中。Juntei 會依 [ESE 交易記錄重播](../commands/ese-recover.md) 所述，在記憶體中重播這些記錄檔。從媒體安裝（`ntdsutil ifm`）所建立的副本本身已是一致的狀態。

資料庫保存了網域的每一個密碼雜湊，並以保存在 `SYSTEM` 登錄區中的金鑰加密。Juntei 絕不讀取它們，但檔案中仍含有它們：請將它視為證據中最敏感的部分來保管與分享。

每台網域控制站都有自己的副本。複寫完成後，會複寫的屬性在各網域控制站之間會一致；不會複寫的屬性，例如 `lastLogon` 與 `badPasswordTime`，則各不相同，因此當登入很重要時，請收集每一台網域控制站。

AD LDS（ADAM）執行個體將其目錄保存在 `adamntds.dit` 中。其結構描述沒有帳戶屬性，因此 `parse-ese ntds` 不會列出其物件，而是回報它未被讀取。

## 分析注意事項 { #analyst-cautions }

- **各個時間的意義不同。** `Created`、`PasswordLastSet`、`LastLogonTimestamp`、`AccountExpiration` 與 `DeletionTime` 會複寫：每台網域控制站都有相同的值。`LastLogon` 與 `BadPasswordTime` 只屬於這台網域控制站，而 `Changed` 是這台網域控制站最後一次寫入該物件的時間，即使是複寫而來的變更也一樣。
- **`LastLogonTimestamp` 會落後。** 只有當儲存的值比 `msDS-LogonTimeSyncInterval`（預設為 14 天，再減去最多 5 天的隨機值）還舊時，Windows 才會更新它，因此它可能比最近一次登入落後多達 14 天。它是用來找出閒置帳戶的，而不是用來判定登入時間的。
- **空白的時間可能代表 0。** 對於從未發生的登入或密碼錯誤，以及永不到期的 `accountExpires`，Windows 會寫入 0；永不到期也可以用 0x7FFFFFFFFFFFFFFF 表示。Juntei 會將這些值留空，而不是寫成 1601 年或 30828 年。`PasswordLastSet` 為 0 表示從未設定密碼，或必須在下次登入時變更密碼。
- **已刪除的物件會失去屬性。** 沒有 AD 資源回收筒時，已刪除的物件會成為墓碑（tombstone），只保留部分屬性（其中包括其 SID、帳戶名稱與最後的父容器），並失去其群組成員資格。有資源回收筒時，已刪除的物件會在已刪除物件存留期（預設為 180 天）內保留其屬性，之後才成為墓碑。墓碑會在墓碑存留期（預設為 180 天）過後被移除。兩者的 `Deleted` 都是 `true`。
- **部分副本只有部分屬性。** 通用類別目錄所保存的另一個網域的副本，只含部分屬性集中的屬性。預設情況下，這會缺少 `PasswordLastSet`、`LastLogon`、`BadPasswordTime`、`AdminCount` 與作業系統，而且只有萬用群組保留其成員。`PartialReplica` 會標示這些安全性主體；其餘資訊請讀取該網域本身的網域控制站。
- **成員資格的時間需要連結值複寫。** 在樹系開始使用連結值複寫（Windows Server 2003 樹系功能等級）之前加入的成員資格沒有時間。已移除的成員資格會留在資料庫中，直到墓碑存留期過去為止。
- **`adminCount` 不會自動清除。** 帳戶曾屬於受保護的群組時，它會被設為 1，而帳戶離開該群組後，Windows 並不會清除它。它是一條線索，而不代表目前的成員資格。
- **委派設定只是一項組態。** 它說明 Kerberos 允許該帳戶做什麼，而不代表委派曾被使用。請查看網域控制站的 Security 事件記錄（事件 4769 與 4624）確認是否實際使用。
- **群組成員資格只限直接成員資格。** 不會展開透過巢狀群組取得的成員資格與主要群組：請沿著 `MemberOf` 找到各群組的記錄，並查看 `PrimaryGroup`。

## 使用 Juntei 剖析 { #parse-with-juntei }

```text
Usage: juntei parse-ese ntds <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find ntds.dit
  -f, --file <FILE>      Parse one ntds.dit
      --no-log-replay    Read the database without replaying its transaction logs

Output:
  -o, --output <FILE>       Save every security principal
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-ese ntds -f NTDS/ntds.dit -o accounts.csv
juntei parse-ese ntds -d evidence/ -o accounts.jsonl -t jsonl
juntei parse-ese ntds -f NTDS/ntds.dit -t jsonl | jq 'select(.Delegation | index("unconstrained"))'
```

CSV 是預設檔案格式。指定 `-t json` 或 `-t jsonl` 而不指定 `-o` 時，記錄會寫至標準輸出。兩個選項都不指定時，只顯示摘要：

```text
Databases read: 1
Domain controllers: KINGSLANDING
Domains: sevenkingdoms.local, north.sevenkingdoms.local (partial replica)
Security principals: 183 (31 users, 1 computer, 2 domain controllers, 3 trust accounts, 102 groups, 44 foreign security principals)
Deleted: 3
From global catalog partial replicas: 72
Group memberships: 48 in effect, 1 removed
Problems: 0
```

摘要也會說明是否重播了記錄檔，並列出 AD LDS 資料庫、不是 Active Directory 資料庫的檔案，以及遇到的問題。加入 `-C` 可覆寫現有輸出。即使使用 `-C`，輸出也絕不會寫入並覆蓋任何一個輸入檔案。

Juntei 會為每個安全性主體寫入一筆記錄，逐一處理各資料庫，並依資料庫中的順序排列。種類取自物件的類別，帳戶則另外依據 `userAccountControl`：具有 `server_trust_account` 的電腦是網域控制站，具有 `partial_secrets_account` 的電腦是唯讀網域控制站，而具有 `interdomain_trust_account` 的使用者是信任帳戶。其他類別的物件，例如連絡人與 `trustedDomain` 物件，不是安全性主體，因此不會列出。

無法完整讀取的資料庫，仍會保留已讀取的部分：被截斷或損毀的檔案會提供可讀取頁面上的安全性主體；若不是 Active Directory 資料庫，則會顯示說明原因的訊息。Juntei 絕不會因損毀而停止。

## 輸出欄位 { #output-fields }

清單在 CSV 中以 `|` 連接，在 JSON 與 JSONL 中則為陣列。時間為 RFC 3339 格式的 UTC。

| 欄位 | 判讀 |
|---|---|
| `Domain` | 安全性主體所屬網域的 DNS 名稱。組態分割區中的已知安全性主體則為空。 |
| `AccountName` | `sAMAccountName`。電腦、受管理的服務與信任帳戶以 `$` 結尾。外部安全性主體則為空。 |
| `UserPrincipalName` | `userPrincipalName`（有設定時）。 |
| `ObjectType` | `User`、`Computer`、`Domain controller`、`Read-only domain controller`、`Managed service account`、`Group managed service account`、`Delegated managed service account`、`Trust account`、`Group` 或 `Foreign security principal`。 |
| `ObjectClass` | 物件最具體的類別，例如 `user`、`inetOrgPerson`、`computer` 或 `msDS-GroupManagedServiceAccount`。 |
| `SID` | `objectSid`。 |
| `RID` | SID 的相對識別碼，適用於具有兩個以上子授權單位的 SID。 |
| `DistinguishedName` | 從資料庫的樹狀結構組成的物件 DN，逗號與其他特殊字元會經過逸出。已刪除物件的 DN 位於 `CN=Deleted Objects` 之下，名稱中含有 `\0ADEL:<GUID>`。 |
| `ObjectGUID` | `objectGUID`。 |
| `Deleted` | 已刪除的物件（`isDeleted`）為 `true`，墓碑與資源回收筒中的物件皆是。 |
| `Enabled` | `userAccountControl` 含有 `disabled` 時為 `false`。群組與外部安全性主體則為空。 |
| `UserAccountControlFlags` | 以名稱表示的 `userAccountControl` 旗標：`script`、`disabled`、`home_directory_required`、`locked_out`、`password_not_required`、`password_cant_change`、`encrypted_text_password_allowed`、`temporary_duplicate_account`、`normal_account`、`interdomain_trust_account`、`workstation_trust_account`、`server_trust_account`、`dont_expire_password`、`mns_logon_account`、`smartcard_required`、`trusted_for_delegation`、`not_delegated`、`use_des_key_only`、`dont_require_preauth`、`password_expired`、`trusted_to_auth_for_delegation`、`no_auth_data_required`、`partial_secrets_account` 與 `use_aes_keys`。其他位元以十六進位表示。`locked_out` 與 `password_expired` 是 Windows 在被查詢時才計算的，不會在儲存的值中保持最新。 |
| `UserAccountControl` | 儲存的值，以數字表示。 |
| `AdminCount` | `adminCount`：帳戶目前或曾經屬於受保護的群組時為 1。 |
| `PrimaryGroupID` | `primaryGroupID`：帳戶主要群組的 RID（513 為 Domain Users、515 為 Domain Computers、516 為 Domain Controllers）。 |
| `PrimaryGroup` | 主要群組的名稱（資料庫中有該群組時）。 |
| `GroupType` | 群組的範圍與種類：`builtin`、`global`、`domain_local` 或 `universal`（以及 `app_basic` 或 `app_query`），後接 `security` 或 `distribution`。 |
| `ServicePrincipalNames` | `servicePrincipalName`。對於具有 SPN 的使用者帳戶，任何網域使用者都可以要求其服務票證。 |
| `Delegation` | `unconstrained`（`trusted_for_delegation`）、`protocol_transition`（`trusted_to_auth_for_delegation`）、`constrained`（已設定 `msDS-AllowedToDelegateTo`）與 `resource_based`（已設定 `msDS-AllowedToActOnBehalfOfOtherIdentity`）。 |
| `AllowedToDelegateTo` | 限制委派的服務，取自 `msDS-AllowedToDelegateTo`。 |
| `AllowedToActOnBehalfOf` | `msDS-AllowedToActOnBehalfOfOtherIdentity` 中直接列出的資源型委派候選主體，以 `name (SID)` 或 SID 顯示。Juntei 會檢查控制存取權及直接適用的拒絕項目。群組成員資格和條件式權限可能影響實際存取權。 |
| `Description` | `description`。 |
| `HostName` | 電腦的 `dNSHostName`。 |
| `OperatingSystem`、`OperatingSystemVersion` | 電腦的 `operatingSystem` 與 `operatingSystemVersion`，為該電腦最後一次寫入的值。 |
| `Created` | `whenCreated`：物件在建立它的網域控制站上被建立的時間（整秒）。 |
| `Changed` | `whenChanged`：這台網域控制站最後一次寫入該物件的時間（整秒）。 |
| `PasswordLastSet` | `pwdLastSet`。為 0 時留空：從未設定，或必須在下次登入時變更。 |
| `LastLogon` | `lastLogon`：這台網域控制站處理的上次登入。不會複寫。 |
| `LastLogonTimestamp` | `lastLogonTimestamp`：會複寫的上次登入，最多落後 14 天。 |
| `BadPasswordTime` | `badPasswordTime`：上次對這台網域控制站嘗試錯誤密碼的時間。不會複寫。 |
| `AccountExpiration` | `accountExpires`（為日期時）。為 0 或「永不到期」（0x7FFFFFFFFFFFFFFF）時留空。 |
| `DeletionTime` | 物件被刪除的時間：其 `isDeleted` 屬性的複寫中繼資料中的時間，來自執行刪除的網域控制站（整秒）。 |
| `LastKnownParent` | 已刪除物件在刪除前所在的容器。 |
| `MemberOf`、`MemberOfSID` | 安全性主體目前直接所屬的群組，以名稱與 SID 表示。網域安全性主體的名稱為 `DOMAIN\name`，內建群組為 `BUILTIN\name`，已知的身分識別則依 Windows 的顯示方式。 |
| `MemberOfAddedTime` | `MemberOf` 中每個群組的成員資格最後一次加入的時間（`member` 值的複寫中繼資料）。在連結值複寫之前加入的成員資格則為空。 |
| `RemovedFrom`、`RemovedFromSID` | 安全性主體已被移除、但資料庫仍保留其已移除值的群組。已停用的值（`link_deactivetime`）也會列在這裡，但沒有任何公開樣本含有這種值。 |
| `RemovedFromAddedTime` | `RemovedFrom` 中每個群組的成員資格第一次加入的時間。 |
| `RemovedFromTime` | `RemovedFrom` 中每個群組的成員資格被移除的時間。已停用的值則為空。 |
| `Members`、`MemberSID` | 群組目前的直接成員，以名稱與 SID 表示。來自其他網域的成員或已知的身分識別，會儲存為外部安全性主體：資料庫中有相同 SID 的帳戶時（在通用類別目錄的部分副本中），Juntei 會以該帳戶命名；否則使用其已知名稱，若都沒有則使用其 SID。 |
| `PartialReplica` | 來自通用類別目錄所保存的另一個網域之唯讀部分副本的安全性主體為 `true`。 |
| `SourceDC` | 這個資料庫所屬的網域控制站。 |
| `SourceFile` | 資料庫，為相對於輸入目錄的路徑。 |
| `Problems` | 無法讀取的值，例如損毀的委派安全性描述元或複寫中繼資料。請勿隱藏。 |

JSON 與 JSONL 保留相同的欄位：`RID`、`UserAccountControl`、`AdminCount` 與 `PrimaryGroupID` 為數字，`Deleted`、`Enabled` 與 `PartialReplica` 為布林值，清單為陣列，空值為 `null`。

## 機密 { #secrets }

Juntei 會在解碼任何值之前，從它讀取的每個資料表中排除下列屬性的欄位，並清空每一筆資料列中的這些值：`unicodePwd`、`dBCSPwd`、`ntPwdHistory`、`lmPwdHistory`、`supplementalCredentials`、`currentValue`、`priorValue`、`trustAuthIncoming`、`trustAuthOutgoing`、`initialAuthIncoming`、`initialAuthOutgoing`、`pekList`、`msDS-ExecuteScriptPassword`、`msDS-ManagedPassword`、`msFVE-RecoveryPassword`、`msFVE-KeyPackage`、`msTPM-OwnerInformation`、`msTPM-OwnerInformationTemp`、`msPKIDPAPIMasterKeys`、`msPKIAccountCredentials`、`userPassword`、`unixUserPassword`，以及 LAPS 密碼（`ms-Mcs-AdmPwd`、`msLAPS-Password`、`msLAPS-EncryptedPassword`、`msLAPS-EncryptedPasswordHistory`、`msLAPS-EncryptedDSRMPassword` 與 `msLAPS-EncryptedDSRMPasswordHistory`）。測試會確認這些屬性的任何值都不會出現在 CSV、JSON 或 JSONL 輸出或摘要中。

## 自動剖析 { #automatic-parsing }

`auto-parse` 會對每一台存有 `ntds.dit` 的已收集電腦執行 `parse-ese ntds`，並將記錄儲存為 `LateralMovement/NTDS.csv`（或 `.json`／`.jsonl`），與 [`gpo-analysis`](../commands/gpo-analysis.md) 的 `GPO-<Table>` 資料表放在一起。當電腦的 `SYSTEM` 登錄區指出資料庫位於收集資料中的另一個磁碟區時，會讀取該資料庫。VHDX 與 E01 映像檔會暫存資料庫及其記錄檔。

## 時間軸行為 { #timeline-behavior }

`super-timeline` 會為每個安全性主體產生下列事件，以其帳戶名稱作為使用者（帳戶時）、其 DN 作為路徑，並將其種類、網域、SID、旗標與委派放入詳細資料：

| 事件 | 來源 |
|---|---|
| `<kind> created (whenCreated)` | `Created` |
| `Password last set (pwdLastSet)` | `PasswordLastSet` |
| `Last logon on this domain controller (lastLogon)` | `LastLogon` |
| `Last logon, replicated (lastLogonTimestamp, up to 14 days behind)` | `LastLogonTimestamp` |
| `Account expires (accountExpires)` | `AccountExpiration`，僅限其為日期時 |
| `<kind> deleted (isDeleted replication metadata)` | `DeletionTime` |
| `Added to group <group> (member value metadata)` | `MemberOfAddedTime` |
| `First added to group <group> (member value metadata)` | `RemovedFromAddedTime` |
| `Removed from group <group> (member value metadata)` | `RemovedFromTime` |

`Changed` 與 `BadPasswordTime` 會保留在記錄中，但不會產生事件。到期日是設定的期限，而不是已發生的事件。

## 調查策略 { #investigation-strategy }

1. 依 `Created` 與 `DeletionTime` 排序，檢視事件前後的時段：找出入侵者建立又移除的帳戶，以及非預期的電腦帳戶（預設情況下，任何網域使用者都可以加入十個）。
2. 閱讀特殊權限群組（Domain Admins、Enterprise Admins、Administrators、Backup Operators、DnsAdmins 等）的成員資格時間，`MemberOfAddedTime` 與 `RemovedFrom` 各欄都要看：短暫的成員資格只會留下已移除的值。
3. 檢查委派：網域控制站以外的 `unconstrained`、`protocol_transition`，以及電腦上的 `AllowedToActOnBehalfOf`；入侵者可以設定後者來接管一台電腦。
4. 檢查具有 `ServicePrincipalNames` 的使用者帳戶（Kerberoasting 的目標）、`dont_require_preauth`（AS-REP Roasting）、`password_not_required` 與 `dont_expire_password`。
5. 比較各網域控制站資料庫中的 `LastLogon`，並以它們的 Security 事件記錄（4624、4768 與 4769）確認登入。
6. 將帳戶變更與網域控制站上的事件 4720、4726、4728、4732、4756 與 4738 交叉比對，並與 [Active Directory 中的群組原則](group-policy-ad.md) 比對同一時間所做的原則變更。

## 測試過的版本 { #tested-versions }

測試中使用兩個公開資料庫：DFIR Artifact Museum 的 Windows Server 2012 R2 網域控制站（dirty 狀態，附有其交易記錄檔），以及 dissect.database 測試中的 GOAD 實驗室網域控制站（Windows Server 2019，一台保存子網域部分副本的通用類別目錄，含三個信任、已刪除的物件與一項已移除的群組成員資格）。在這兩個資料庫，以及 dissect.database 的 `large` 與 `fve` 樣本（另外 41,439 個安全性主體）中，每個安全性主體的每個欄位都與使用 dissect.database 進行的獨立讀取結果一致，並以 impacket 的 ESE 讀取器交叉核對 `link_table` 的資料列。AD LDS 資料庫與損毀的副本也經過測試。請參閱[剖析器驗證](../resources/validation.md#active-directory-accounts)。

沒有任何公開資料庫含有限制委派或以資源為基礎的限制委派、群組受管理的服務帳戶，或設有到期日的帳戶。單元測試以合成的值涵蓋這些情況。

## 延伸資訊 { #further-details }

- [Active Directory 中的群組原則](group-policy-ad.md)：同一個資料庫中的 GPO
- [ESE 交易記錄重播](../commands/ese-recover.md)：如何找出並重播交易記錄檔
- [SAM 本機帳戶](sam.md)：成員伺服器與工作站的本機帳戶
- [Microsoft: User-Account-Control attribute](https://learn.microsoft.com/en-us/windows/win32/adschema/a-useraccountcontrol)
- [Microsoft: \[MS-ADTS\] Active Directory Technical Specification](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-adts/d2435927-0999-4c62-8c6d-13ba31a52e1a)
- [Microsoft: \[MS-DRSR\] VALUE_META_DATA_EXT_V1](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-drsr/5c5dbe7f-a9d6-4f8b-ac41-5cfb5b0bb2a5)
- [Microsoft: Active Directory Recycle Bin](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/get-started/adac/active-directory-recycle-bin)
- [dissect.database](https://github.com/fox-it/dissect.database)
