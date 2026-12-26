# AD CS 憑證授權單位資料庫 { #ad-cs-certification-authority-database }

## 資料庫記錄的內容 { #what-the-database-records }

Active Directory 憑證服務（AD CS）的憑證授權單位（CA）會將收到的每一筆憑證要求，保存在以 CA 名稱命名的 ESE 資料庫中。其中四個資料表說明了誰要求了哪張憑證，以及要求最後的結果：

- `Requests`：每筆要求一個資料列，包括憑證的對象帳戶（`$RequesterName`）、提交要求的帳戶（`$CallerName`）、CA 收到與處理要求的時間、處置結果（已核發、擱置、遭拒、失敗或已撤銷）、狀態代碼與訊息，以及撤銷時間與原因。
- `Certificates`：核發的憑證，以及 CA 為其欄位保存的副本（序號、有效期間、主體、範本、金鑰長度、SHA-1 雜湊）。
- `RequestAttributes`：隨要求送出的名稱與值配對，例如範本、提出要求的電腦，以及 `SAN` 屬性。
- `CertificateExtensions`：憑證的延伸（若要求未獲核發，則為要求的延伸），以及每個延伸是由誰加入的（要求、原則模組或系統管理員）。

Juntei 會為每筆要求寫入一筆記錄，並聯結其他三個資料表。它會解碼核發的憑證，取出序號、有效期間、主體與簽發者、主體別名（UPN、DNS 名稱、電子郵件地址、URL 等）、增強金鑰使用方法與應用程式原則、範本，以及 SID 延伸（`szOID_NTDS_CA_SECURITY_EXT`，1.3.6.1.4.1.311.25.2）。當要求或其憑證指定了要求者以外的身分時，Juntei 會加上註記，並註明該憑證是否可用於用戶端驗證。ESC1 之類的憑證範本濫用就會在這裡顯現：使用者以網域系統管理員的名義要求憑證，之後就能用這張憑證以該系統管理員的身分登入。

<span class="evidence-strength">最佳結論：</span>CA 在所記錄的時間收到來自要求帳戶的要求，並依記錄將其核發、拒絕或判定為失敗；核發的憑證指定了所記錄的身分，並允許所記錄的用途。

## 位置與收集 { #location-and-collection }

```text
C:\Windows\System32\CertLog\<CA name>.edb
C:\Windows\System32\CertLog\edb.chk, edb*.log, edbres*.jrs   (transaction logs)
```

`HKLM\SYSTEM\CurrentControlSet\Services\CertSvc\Configuration` 下的登錄值 `DBDirectory` 與 `DBLogDirectory` 可以將資料庫及其記錄檔移到其他資料夾。憑證服務在執行期間會持續開啟資料庫：請使用鑑識收集工具或從磁碟區陰影複製收集整個 `CertLog` 資料夾，或使用以 `certutil -backupDB` 建立的備份，其中包含資料庫及其記錄檔。

!!! warning "Dirty 資料庫"
    從執行中的 CA 複製的資料庫通常處於 dirty 狀態：最新的要求與變更可能仍只存在於交易記錄檔中。Juntei 會在記憶體中重播資料庫旁的記錄檔，不會變更任何檔案，並會加以說明。`--no-log-replay` 則會依收集時的狀態讀取資料庫。請參閱 [ESE 交易記錄重播](../commands/ese-recover.md)。

使用 `-d` 時，Juntei 會讀取名為 `CertLog` 的資料夾中的每個 `.edb` 檔案，以及資料庫目錄（catalog）中含有 CA 之 `Requests` 資料表的其他每個 `.edb` 檔案（移動過的資料庫或備份）。`auto-parse` 與磁碟映像的暫存處理只會在 `CertLog` 資料夾中尋找，而且記錄檔必須位於資料庫旁。

## 分析注意事項 { #analyst-cautions }

- **註記是線索，而非定論。** 網頁伺服器憑證會指定主機名稱，註冊代理人會代替其他使用者要求憑證，而重新命名的帳戶也會保留原有的憑證。下結論之前，請先查看範本、呼叫者與要求屬性。
- **要求者與呼叫者。** `Requester` 是憑證的對象帳戶；`Caller` 是提交要求的帳戶。當註冊代理人代表其他使用者註冊時，兩者就會不同（ESC3 就是濫用這一點）。
- **`UPN` 是 CA 的記錄，而非憑證的內容。** 在測試過的資料庫中，當範本依 Active Directory 的資訊建立主體時，`$UPN` 保存要求者在 Active Directory 中的 UPN；當由註冊者自行提供主體時則為空白。Microsoft 的 MS-CSRA 將其描述為主體別名中的 UPN。Juntei 會將與其相同的 SAN UPN 視為要求者自己的 UPN，因此在註冊前於 Active Directory 中變更了 UPN 的帳戶（ESC9 與 ESC10）不會得到註記。
- **SID 只在同一個資料庫內比對。** 只有透過同一個資料庫中某帳戶自己的憑證，SID 才能對應到該帳戶。若沒有這類憑證，只能辨識出網域內建的 Administrator 帳戶（RID 500）。
- **遭拒或失敗的要求會顯示當初要求了什麼。** 其名稱與用途來自 `CertificateExtensions` 中的資料列，而不是來自憑證（`ExtensionSource` 為 `CertificateExtensions`）。
- **CA 的時鐘。** `SubmittedTime`、`ResolvedTime` 與 `RevokedTime` 是 CA 的 UTC 時間。為了容許時鐘誤差，`NotBefore` 通常比提交時間早 10 分鐘。`RevocationEffectiveTime` 由撤銷憑證的系統管理員選定，可以設在過去的時間。
- **已撤銷不代表無法使用。** 已撤銷的憑證會持續有效，直到網域控制站看到列出它的 CRL 為止。
- **編號有缺口不能證明有刪除。** 系統管理員可以刪除資料列（`certutil -deleterow`），但 CA 重新啟動後，ESE 也可能跳過某個 `RequestID`：以 Windows 本身的 ESE 寫入的 Juntei 合成測試資料庫，就有這樣的缺口。

## 使用 Juntei 剖析 { #parse-with-juntei }

```text
Usage: juntei parse-ese certlog <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find CA databases (.edb in CertLog folders, or with the CA tables)
  -f, --file <FILE>      Parse one CA database, whatever its name
      --no-log-replay    Read a dirty database as it is

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-ese certlog -d CertLog -o certlog.csv
juntei parse-ese certlog -f EXAMPLE-CA.edb -t jsonl | jq 'select(.IdentityNotes | length > 0)'
juntei parse-ese certlog -f EXAMPLE-CA.edb -t jsonl \
  | jq 'select(.ClientAuthentication | length > 0) | {RequestID, Requester, SanUPN, Template}'
```

CSV 是預設檔案格式。指定 `-t json` 或 `-t jsonl` 而不指定 `-o` 時，記錄會寫至標準輸出。其他情況下若不指定 `-o`，只會顯示摘要：依處置結果區分的要求數、已解碼的憑證數、帶有身分註記的要求數，以及憑證可用於其他身分之用戶端驗證的要求數。加入 `-C` 可覆寫現有輸出。即使使用 `-C`，輸出也絕不會寫入並覆蓋任何一個輸入檔案。

記錄會依路徑順序逐一處理每個資料庫，並依 `RequestID` 排列。沒有對應要求資料列的憑證資料列會自成一筆記錄，並在 `Problems` 中加上說明。損毀不會中止執行：無法讀取的頁面、缺少的資料表或無法解碼的憑證，都會保留能讀取的部分，並由 `Problems` 或訊息說明問題所在。不會讀取 `CRLs` 資料表。

## 輸出欄位 { #output-fields }

| 欄位 | 判讀 |
|---|---|
| `SubmittedTime` | CA 收到要求的時間（`SubmittedWhen`，UTC）。 |
| `ResolvedTime` | CA 核發、拒絕要求或將其判定為失敗的時間（`ResolvedWhen`，UTC）；從擱置佇列核發的要求則為核發的時間。 |
| `RevokedTime` | 記錄撤銷的時間（`RevokedWhen`，UTC）。 |
| `RevocationEffectiveTime` | 撤銷開始生效的時間（`RevokedEffectiveWhen`，UTC），由系統管理員設定。 |
| `RequestID` | 要求在資料庫中的編號。 |
| `Disposition`、`DispositionValue` | 要求的處置結果，以及所儲存的數值（請參閱[處置結果](#dispositions)）。 |
| `Requester` | 要求的對象帳戶（`DOMAIN\user`；電腦帳戶以 `$` 結尾）。 |
| `Caller` | 提交要求的帳戶。 |
| `RequestMachine` | `rmd` 屬性中提出要求之電腦的 DNS 名稱，或 `ccm` 中的電腦名稱。 |
| `Template` | 範本名稱：`CertificateTemplate` 屬性、憑證的範本名稱延伸，或 CA 的 `$CertificateTemplate`（當其為名稱時）。 |
| `TemplateOID` | 範本的物件識別碼，適用於第 2 版及更新版本的範本。 |
| `SubjectDN` | CA 所記錄的憑證主體，或憑證中的主體。 |
| `RequestSubjectDN` | 要求中所要求的主體。 |
| `UPN` | CA 的 `$UPN`（請參閱上方的注意事項）。 |
| `SanUPN`、`SanDNS`、`SanEmail`、`SanURL` | 這幾種類型的主體別名。 |
| `SanSID` | 強式對應格式 `tag:microsoft.com,2022-09-14:sid:<SID>` 的 SAN URL 中的 SID。 |
| `SanOther` | 其他主體別名：`GUID={…}`（電腦的目錄物件 GUID）、`IP=`、`DirName=`、`RID=`，其他名稱則為 `<OID>=#<hex>`。 |
| `ExtensionSID` | SID 延伸中的 SID，Windows 用它來進行強式憑證對應。 |
| `ExtensionSource` | 名稱、用途與 SID 的讀取來源：`Certificate`，或沒有憑證之要求的 `CertificateExtensions`。 |
| `RequestedSAN` | 要求者送出的原樣 `SAN` 要求屬性（`upn=…&dns=…`）。只有在設定了 `EDITF_ATTRIBUTESUBJECTALTNAME2` 時，CA 才會使用它（ESC6）。 |
| `EnhancedKeyUsage`、`ApplicationPolicies` | 這兩個延伸中的用途名稱（沒有名稱的物件識別碼保持原樣）。 |
| `ClientAuthentication` | 讓憑證能驗證用戶端的用途：`Client Authentication`、`Smart Card Logon`、`PKINIT Client Authentication` 或 `Any Purpose`；兩個延伸都沒有的憑證則為 `No EKU (any purpose)`。未解碼任何憑證時為空白。 |
| `IdentityNotes` | 要求或其憑證指定了其他身分之處（請參閱[身分註記](#identity-notes)）。 |
| `SerialNumber` | 憑證的序號，以小寫十六進位表示。 |
| `NotBefore`、`NotAfter` | 憑證的有效期間（UTC，精確到秒）。 |
| `CertificateHash` | 憑證的 SHA-1 雜湊（指紋）。 |
| `KeyAlgorithm`、`KeyLength` | 公開金鑰的演算法與位元長度。 |
| `IssuerDN` | 憑證的簽發者。 |
| `RequestType`、`RequestTypeValue` | 要求的格式與送達方式（`PKCS10, Full Response`），以及所儲存的數值。 |
| `RequestFlags`、`RequestFlagsValue` | 要求旗標的名稱（`Force UTF-8`、`Enroll on behalf of`、`Renewal`、`Publish error` 等），以及所儲存的數值。 |
| `StatusCode`、`Status` | 以 HRESULT 表示的結果及其名稱（`CERTSRV_E_TEMPLATE_DENIED`）。 |
| `DispositionMessage` | CA 的訊息，例如附有原因的 `Denied by Policy Module`，或 `Resubmitted by DOMAIN\admin`。 |
| `RevocationReason`、`RevocationReasonValue` | 憑證遭撤銷的原因（`Key compromise`、`Superseded`、`Certificate hold` 等），以及所儲存的數值。憑證未遭撤銷時為空白。 |
| `RequestAttributes` | 每個要求屬性，格式為 `name=value`。 |
| `Extensions` | 該要求在 `CertificateExtensions` 中的每個資料列：物件識別碼、名稱、由誰加入，以及是否為重要（critical）或已停用。 |
| `SourceFile` | 資料庫，為相對於輸入目錄的路徑。 |
| `Problems` | 無法讀取的內容，以及 CA 中與憑證不符的資料行。請勿隱藏。 |

JSON 與 JSONL 以相同順序保留相同的欄位：數字維持為數字，清單為陣列，空值為 `null`。在 CSV 中，清單項目以 `|` 分隔。

## 處置結果 { #dispositions }

| 值 | `Disposition` | 意義 |
|---:|---|---|
| 8 | `Active` | 處理中 |
| 9 | `Pending` | 等待憑證管理員核發或拒絕 |
| 12 | `Foreign certificate` | 從其他 CA 匯入的憑證 |
| 15 | `CA certificate` | CA 自己的憑證 |
| 16 | `CA certificate chain` | CA 憑證鏈中的憑證 |
| 17 | `KRA certificate` | 金鑰修復代理程式的憑證 |
| 20 | `Issued` | 已核發 |
| 21 | `Revoked` | 核發後遭撤銷 |
| 30 | `Failed` | CA 無法處理，例如要求未指定範本 |
| 31 | `Denied` | 遭原則模組或憑證管理員拒絕 |

## 身分註記 { #identity-notes }

每個註記都會說明發現了什麼，依下列順序排列：

| 註記 | 條件 |
|---|---|
| `Allows client authentication for an identity other than the requester: …` | 存在其下方六個註記（到 RID 500 的註記為止）之一，且憑證允許用戶端驗證（會列出這些用途）。 |
| `SAN UPN … does not match the requester …` | UPN 的使用者部分不是要求帳戶的名稱，而且該 UPN 也不是 CA 的 `$UPN`。 |
| `SAN DNS name … does not match the requesting computer …` | 電腦為不屬於自己的主機名稱要求了憑證（自身名稱的上層網域不會加上註記）。 |
| `SAN DNS name … is in a client authentication certificate requested by a user account` | 使用者要求了指定某台主機的用戶端驗證憑證。 |
| `SID … is in the SID extension of the certificate that … requested (request …)` | SID 延伸或 SAN URL 中的 SID 屬於另一個帳戶，這是依據資料庫中該帳戶自己的憑證判斷的。 |
| `SID … differs from SID … in the SID extension of the requester's certificate of request …` | 要求者自己的憑證帶有另一個 SID。 |
| `SID … is a domain's built-in Administrator account (RID 500)` | SID 以 `-500` 結尾、要求者不是名為 `Administrator` 的帳戶，且資料庫中沒有任何憑證能說明它屬於誰。 |
| `SAN URL SID … differs from the SID extension …` | 憑證指定了兩個不同的 SID。 |
| `The SAN request attribute asked for … (…)` | `SAN` 屬性要求了不屬於要求者的 UPN、DNS 名稱或 SID URL，並註明核發的憑證是否包含它。 |
| `Submitted by … on behalf of …` | 呼叫者不是要求者。 |

## 時間軸行為 { #timeline-behavior }

`auto-parse` 會將記錄儲存為 `Accounts/CertLog.csv`（或 `.json`／`.jsonl`），並加入合併的 `-j` 時間軸；`-Z` 會轉換每個時間欄位，包括 `NotBefore` 與 `NotAfter`。`super-timeline` 會為每筆要求產生最多三個事件，以要求者作為使用者，並以第一個 SAN UPN 作為路徑；沒有時改用第一個 SAN DNS 名稱，再沒有則使用主體：

| 欄位 | 事件 |
|---|---|
| `SubmittedTime` | `AD CS certificate request submitted` |
| `ResolvedTime` | `AD CS certificate issued`、`AD CS certificate request denied`、`AD CS certificate request failed`，其他處置結果則為 `AD CS certificate request resolved` |
| `RevokedTime` | `AD CS certificate revoked` |

有效期間、撤銷生效時間與身分註記會留在詳細資料中。

## 調查策略 { #investigation-strategy }

1. 先看摘要中可用於其他身分之用戶端驗證的憑證數量，並閱讀這些記錄的 `IdentityNotes`、`Template` 與 `RequestAttributes`。
2. 對於可疑的憑證，在網域控制站的 Security 事件記錄中搜尋使用它進行的 Kerberos 驗證（含憑證欄位的事件 4768）與 Schannel 登入，並在其他證據中尋找其序號與指紋。
3. 檢查哪些範本曾搭配 `SAN` 屬性或由註冊者提供的主體使用，以及是哪些帳戶要求了它們；再與 Active Directory 中這些範本的設定比較。
4. 比較 `Caller` 與 `Requester` 以找出註冊代理人的活動，並查看 `DispositionMessage` 以找出由憑證管理員重新提交的要求。
5. 檢查可疑的憑證是否已遭撤銷（`RevokedTime`），以及之後是否已發布列出它們的 CRL。

## 測試過的版本 { #tested-versions }

測試使用 fox-it/dissect.database 測試中的 Windows Server 2019 CA 公開資料庫（含三筆 ESC1 要求），以及以 Windows 11 本身的 ESE 依相同配置寫入、並連同其交易記錄檔保留在 dirty 狀態的合成資料庫。每筆要求的每個欄位都與 dissect.database 及 Python 的 `cryptography` 套件的讀取結果比較過；請參閱[剖析器驗證](../resources/validation.md#ad-cs-certification-authority-database)。

## 延伸資訊 { #further-details }

- [Microsoft: MS-CSRA, Certificate Services Remote Administration Protocol](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/)
- [Microsoft: KB5014754，Windows 網域控制站上以憑證為基礎的驗證變更](https://support.microsoft.com/en-us/topic/kb5014754-certificate-based-authentication-changes-on-windows-domain-controllers-ad2c23b0-15d8-4340-a468-4d4f3b188f16)
- [Microsoft: certutil](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/certutil)
- [SpecterOps: Certified Pre-Owned](https://specterops.io/wp-content/uploads/sites/3/2022/06/Certified_Pre-Owned.pdf)
- [fox-it/dissect.database](https://github.com/fox-it/dissect.database)
- [Velociraptor: Windows.ADCS.CertificateAuthority.EDB](https://docs.velociraptor.app/exchange/artifacts/pages/windows.adcs.certificateauthority.edb/)
- [使用者存取記錄 (UAL)](ual.md)：CA 角色的用戶端，以天為單位
