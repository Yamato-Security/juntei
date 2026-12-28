# DPAPI 認證資訊與金鑰 { #dpapi-credentials-and-keys }

## DPAPI 保護的內容 { #what-dpapi-protects }

資料保護 API（DPAPI）是 Windows 與許多程式在磁碟上保存機密資訊的方式：認證管理員與保存庫中儲存的密碼、Wi-Fi 金鑰、排程工作的密碼，以及 Chromium 瀏覽器用來加密已儲存密碼與 Cookie 的金鑰。每項機密資訊都是以主金鑰加密的 DPAPI「blob」，而每把主金鑰又以只有其擁有者才有的東西加密儲存：使用者的密碼；若是電腦本身的機密資訊，則是 `DPAPI_SYSTEM` LSA 機密資訊。

`juntei parse-dpapi` 會一併讀取這些檔案，因為少了 blob 所指定的主金鑰，blob 本身幾乎沒有意義：

- **沒有任何金鑰時**，它會回報以明文儲存的內容：每把主金鑰的版本、演算法、迭代次數與區段，以及是否為慣用金鑰（及其到期時間）；每個 CREDHIST 項目的演算法；每個保存庫認證資訊的結構描述、易記名稱與最後寫入時間；每個 Wi-Fi 設定檔的網路名稱與安全性；每個瀏覽器的金鑰類型；以及每個受保護的項目需要哪一把主金鑰、該主金鑰屬於誰。
- **有密碼、NT 雜湊、網域備份金鑰、主金鑰或 `DPAPI_SYSTEM` 時**，它會開啟主金鑰，沿著 CREDHIST 鏈找到在舊密碼下建立的金鑰，並讀取受保護的項目：每個認證資訊的目標、使用者名稱、類型、保存範圍與最後寫入時間，以及每個保存庫認證資訊的目標與使用者名稱。
- **機密資訊本身**（密碼、Wi-Fi 金鑰、瀏覽器金鑰、主金鑰）只有在指定 `--reveal` 時才會寫出。否則輸出只會顯示每項機密資訊的長度。請參閱[機密資訊與 `--reveal`](#reveal)。

<span class="evidence-strength">最佳結論：</span>此帳戶曾為此目標、以此使用者名稱儲存一筆認證資訊，最後寫入時間為此時間；或者，電腦曾為此 Wi-Fi 網路儲存一把金鑰。已儲存的認證資訊表示有人在該使用者設定檔中儲存了它，但不代表它曾被使用，也無法說明何時被使用。

## 各檔案及其證明的內容 { #files-and-what-each-proves }

| 記錄 | 檔案 | 證明的內容 |
|---|---|---|
| `MasterKey` | `Protect\<SID>\<GUID>` | 帳戶曾有 DPAPI 金鑰，以及哪一把金鑰在何時之前為慣用金鑰。金鑰的演算法可看出產生它的 Windows 世代（Windows 7 起為 SHA-512 與 AES-256；之前為 SHA-1 HMAC 與 3DES）。有 `DomainKey` 區段表示是網域帳戶；`Preferred` 的到期時間減去 90 天，大約就是目前金鑰的建立時間。 |
| `MasterKey` | `Preferred` | 哪一把主金鑰是目前的金鑰，以及 Windows 何時會建立新的金鑰。其到期時間會列在該金鑰的資料列上。指定 `-f` 時，會從同一個資料夾讀取它指定的金鑰。 |
| `CredHist` | `Protect\CREDHIST` | 帳戶的密碼曾經變更：每個先前的密碼對應一個項目。開啟後，每個項目會提供該舊密碼的雜湊，可用來開啟仍以該密碼加密的主金鑰。 |
| `Credential` | `Microsoft\Credentials\<32 hex digits>` | 認證管理員的項目：已儲存的遠端桌面、網路共用與其他 Windows 認證資訊（`cmdkey`、「記住我的認證」）；在 SYSTEM 的設定檔中，則是設定為以其他帳戶執行之排程工作的密碼。沒有金鑰時，只能讀取其主金鑰與描述。 |
| `VaultPolicy` | `Vault\<GUID>\Policy.vpol` | 保存庫（`Web Credentials` 或 `Windows Credentials`），以及能開啟其兩把金鑰的主金鑰。 |
| `VaultCredential` | `Vault\<GUID>\<GUID>.vcrd` | 保存庫項目：Internet Explorer 與舊版 Edge 的網頁密碼，以及應用程式以 Windows `PasswordVault` 儲存的密碼。其結構描述、易記名稱與最後寫入時間以明文儲存；目標、使用者名稱與機密資訊則需要保存庫的金鑰。 |
| `WifiProfile` | `Wlansvc\Profiles\Interfaces\<interface>\<profile>.xml` | 電腦認得這個無線網路：其名稱、驗證與加密方式。其金鑰以 SYSTEM 的機器金鑰保護。 |
| `BrowserKey` | `User Data\Local State` | Chromium 瀏覽器（Chrome、Edge、Brave、Opera、Vivaldi 等）曾為此使用者建立設定檔，以及它用來加密已儲存密碼與 Cookie 的金鑰（`encrypted_key`，以及自 Chrome 127 起的應用程式繫結金鑰 `app_bound_encrypted_key`）。 |

`parse-dpapi` 只讀取瀏覽器的金鑰。它不會解密 `Login Data` 或 `Cookies`；[網頁瀏覽器](browser.md)頁面會讀取其中未加密的欄位。

## 位置與收集 { #location-and-collection }

```text
%APPDATA%\Microsoft\Protect\<SID>\<GUID>, Preferred       each user's master keys
%APPDATA%\Microsoft\Protect\CREDHIST                       each user's password history
%APPDATA%\Microsoft\Credentials\                           roaming credentials (Enterprise)
%LOCALAPPDATA%\Microsoft\Credentials\                      local credentials (Local machine)
%LOCALAPPDATA%\Microsoft\Vault\<GUID>\, %APPDATA%\Microsoft\Vault\<GUID>\
%LOCALAPPDATA%\<vendor>\<browser>\User Data\Local State   (Opera: %APPDATA%\Opera Software\Opera Stable\Local State)
C:\Windows\System32\Microsoft\Protect\S-1-5-18\            machine keys
C:\Windows\System32\Microsoft\Protect\S-1-5-18\User\       SYSTEM's user keys
C:\Windows\System32\config\systemprofile\AppData\...       SYSTEM's credentials and vaults
C:\Windows\ServiceProfiles\LocalService\..., NetworkService\...
C:\ProgramData\Microsoft\Vault\
C:\ProgramData\Microsoft\Wlansvc\Profiles\Interfaces\<interface GUID>\<profile GUID>.xml
C:\Windows\System32\config\SYSTEM, SECURITY                DPAPI_SYSTEM (with their logs)
```

請將使用者的整個 `Protect` 資料夾連同認證資訊與保存庫一起收集：沒有主金鑰就無法開啟 blob，而在舊密碼下建立的主金鑰需要 `CREDHIST`。`Protect` 資料夾是隱藏的，而機器金鑰只有 SYSTEM 能讀取。目錄輸入會依 Windows 保存這些檔案的位置尋找它們，不限深度，因此收集資料或已掛載映像檔的資料夾可以原樣指定。`DPAPI_SYSTEM` 會從同一個資料夾中的 `SYSTEM` 與 `SECURITY` 登錄區讀取；若各只找到一個 `SYSTEM` 與一個 `SECURITY` 登錄區，則從這兩者讀取，並重播它們的交易記錄。`-f` 可讀取任何名稱的單一檔案，依其名稱或內容辨識；`--master-keys <DIR>` 則可加入在其他地方收集的主金鑰資料夾。

## 金鑰資料 { #key-material }

各種金鑰資料能開啟的內容：

| 金鑰資料 | 可開啟 |
|---|---|
| `--password [USER=]PASSWORD` | 該使用者的主金鑰。本機帳戶以密碼的 SHA-1 保護主金鑰；網域帳戶則以 NT 雜湊保護，自 Windows 10 版本 1607 起改用由 NT 雜湊衍生的 PBKDF2 金鑰。Juntei 會嘗試這三種形式。 |
| `--ntlm-hash [USER=]HASH` | 網域帳戶的主金鑰，兩種 NT 雜湊形式都會嘗試。它無法開啟本機帳戶的金鑰，本機帳戶需要密碼本身。 |
| `--pvk FILE` | 每個網域使用者的主金鑰，不論其密碼為何，透過主金鑰的 `DomainKey` 區段開啟。此檔案是網域的 DPAPI 備份金鑰，格式為未加密的 `.pvk` 檔案（RSA 私密金鑰），也就是常見工具匯出它時所用的格式。 |
| `--dpapi-system HEX` | SYSTEM 的機器金鑰與使用者金鑰，以及 LOCAL SERVICE 與 NETWORK SERVICE 的金鑰：Wi-Fi 金鑰、SYSTEM 的認證資訊（排程工作的密碼），以及應用程式繫結瀏覽器金鑰的 SYSTEM 層。它只會用來嘗試下列主金鑰：SYSTEM 的 `Protect` 資料夾（`Windows\System32\Microsoft\Protect\S-1-5-18` 及其 `User` 資料夾）與 LOCAL SERVICE、NETWORK SERVICE 設定檔中，位於收集資料任何 `Users` 資料夾之外的主金鑰，以及以 `-f` 指定、SID 不明或屬於服務的主金鑰。請依序指定機器金鑰與使用者金鑰（兩者合計 40 位元組，以十六進位表示；`0x`、`:` 與空格會被忽略，含版本的 44 位元組機密資訊也可以使用）。未指定此選項時，會從 `-d` 找到的 `SYSTEM` 與 `SECURITY` 登錄區讀取目前值與舊值。 |
| `--master-key GUID:HEX` | 以該主金鑰保護的項目。以 64 位元組的金鑰或其 20 位元組的 SHA-1 指定，例如取自記憶體映像。每個項目都會以金鑰核對其簽章，因此錯誤的金鑰會得到 `Wrong password or key`。主金鑰本身的資料列會顯示 `GivenKey`，且不會重複寫出該金鑰。 |
| `CREDHIST`（以 `-d` 找到） | 以目前的密碼或雜湊開啟後，其最新的項目會提供前一個密碼的雜湊，這些雜湊再開啟下一個項目，依此類推。之後，仍以其中任一密碼加密的主金鑰也能開啟（`KeySource` 為 `CredHist`）。 |

以 `USER=` 將密碼或雜湊指定給特定使用者，其中 `USER` 是設定檔資料夾名稱，例如 `--password analyst=...`，或是 SID，例如 `--ntlm-hash S-1-5-21-...-1105=...`。沒有 `USER=` 的值會對每個使用者嘗試。Windows 使用者名稱不能包含 `=`，因此第一個 `=` 就是使用者部分的結尾；若密碼包含 `=`，請以 `*=PASSWORD` 指定，即可對每個使用者嘗試。每個選項都可以重複指定。位於 `Protect\<SID>` 資料夾之外的主金鑰，只會以針對 SID 指定的值嘗試，因為 SID 是金鑰的一部分。

Windows 每 90 天會建立新的主金鑰，並保留舊的主金鑰，因此舊的 blob 仍然可以開啟。使用者變更密碼時，Windows 會以新密碼重新加密現有的主金鑰，並將舊密碼加入 CREDHIST。變更之前的主金鑰檔案（例如磁碟區陰影複製或較早的收集資料中的檔案）仍以舊密碼加密，可以透過 CREDHIST 開啟。系統管理員重設密碼時，舊密碼不會加入 CREDHIST，因為 Windows 並不知道它：以舊密碼加密的金鑰，只能用舊密碼本身或網域備份金鑰開啟。

## 機密資訊與 `--reveal` { #reveal }

使用 `-o` 時，請在證據目錄樹之外選擇存取受限的資料夾。Juntei 不接受符號連結作為報告的輸出檔。指定 `-C` 時，只有在新檔案寫入成功後才會取代原有報告。在 Linux 和 macOS 上，預設只有擁有者可存取檔案。在 Windows 上，請檢查目的資料夾的權限。如果重新導向標準輸出，檔案的建立方式由殼層控制。

未指定 `--reveal` 時，輸出的欄位相同，但 `Secret` 與 `SecretFormat` 為空白，`SecretLength` 則提供機密資訊的位元組長度。不會寫出任何雜湊或其他從機密資訊衍生的值。指定 `--reveal` 時，Juntei 會在標準錯誤輸出印出一行警告，說明輸出含有已解密的密碼與金鑰，而 `Secret` 會包含：

- 認證資訊或保存庫認證資訊的機密資訊：若為不含控制字元的有效文字，則以文字表示，否則以十六進位表示（`Hex`）。網域密碼（`CredentialType` 為 `Domain password` 與 `Domain visible password`）與保存庫認證資訊會以 UTF-16LE 讀取（`SecretFormat` 為 `UTF-16LE`）。其他認證資訊則包含儲存它的程式所寫入的任何內容：Windows 本身的工具寫入 UTF-16LE，其他程式（例如 Git 的認證協助程式）則常寫入 UTF-8。若為有效的 UTF-8 文字，Juntei 會以 UTF-8 顯示，否則以 UTF-16LE 顯示。有些位元組以兩種方式都能讀成文字（UTF-16LE 文字 `東山` 就是 UTF-8 文字 `qgq\`），此時 `Problems` 會說明該機密資訊也能讀成 UTF-16LE 文字；
- Wi-Fi 金鑰，依設定檔中的寫法表示（密碼片語以文字表示，原始金鑰以十六進位表示）；
- 以十六進位表示：主金鑰（64 位元組）、前後相連的保存庫原則兩把金鑰、瀏覽器金鑰（32 位元組），以及 CREDHIST 項目中舊密碼的 SHA-1 與其後的 NT 雜湊（36 位元組）。

在命令列上指定的密碼、雜湊與金鑰，絕不會寫入輸出、記錄檔、`Problems` 或錯誤訊息中。選項的值格式錯誤時，訊息只會指出選項，而不會顯示值。不過，它們仍可能留在 shell 的歷程記錄與分析電腦的處理程序記錄中。已揭露機密資訊的輸出，請以與其來源證據同等審慎的態度保管。`auto-parse` 絕不會揭露機密資訊，也不接受密碼。

## 合法與合乎倫理的使用 { #legal-and-ethical-use }

即使證據就在您手中，解密認證資訊仍可能需要法律上的授權，例如搜索票、擁有者的同意或您組織的政策。請只使用您獲得授權使用的密碼、雜湊與金鑰，只開啟調查所需的內容，並將您揭露的內容當作證據處理。除非已獲得明確授權，否則請勿使用復原的認證資訊登入任何系統或服務。

## 分析注意事項 { #analyst-cautions }

- **時間只來自檔案的內容。** 主金鑰與 CREDHIST 項目不含時間，而認證管理員檔案的最後寫入時間位於加密的部分內，因此只有在檔案被開啟後才會顯示。保存庫認證資訊的最後寫入時間則以明文儲存。絕不會使用檔案系統時間。
- **認證資訊不等於登入。** 已儲存的認證資訊證明該設定檔儲存了它。在斷定它曾被使用之前，請檢查兩端的登入事件、RDP 與 SMB 記錄。
- **`Wrong password or key` 涵蓋數種原因：** 錯誤的密碼、其他帳戶的密碼、為本機帳戶指定了 NT 雜湊、在舊密碼下建立的金鑰卻缺少其 CREDHIST，或來自其他電腦的主金鑰。`Master key missing` 表示項目指定的主金鑰沒有找到：請收集擁有者的 `Protect` 資料夾，或以 `--master-keys` 指定。
- **使用者**取自同一個使用者設定檔中的設定檔資料夾與 `Protect\<SID>` 資料夾（`UserSource`）。若已找到項目的主金鑰，而設定檔沒有指出使用者或指出的是其他使用者，該項目會採用該金鑰的擁有者（`Master key`）：例如由 SYSTEM 的金鑰開啟的 Wi-Fi 金鑰，或位於含有兩個 SID 金鑰之設定檔資料夾中的項目。CREDHIST 項目會指出其所屬的 SID。
- **應用程式繫結的瀏覽器金鑰。** Chrome 127 及更新版本會以三層加密此金鑰：先是 Chrome 提升權限服務的一個步驟（以旗標標示），接著是使用者的 DPAPI 金鑰，最後是 SYSTEM 的使用者金鑰。Juntei 會以相反的順序開啟這些層。旗標 `1`（AES-256-GCM）與 `2`（ChaCha20-Poly1305）可以開啟；旗標 `3` 會以 Windows CNG 金鑰儲存區中的金鑰加密此金鑰，而 Juntei 不會讀取該儲存區，因此會回報為 `Not supported`，並在 `Flags` 中記錄該旗標。沒有旗標步驟而儲存的金鑰（32 位元組）會直接讀取。
- **損毀**會被回報，而不會中止執行：被截斷或損毀的檔案會保留能讀取的部分，並由 `Problems` 說明問題所在。損毀的 CREDHIST 項目會讓鏈在該項目中斷，因此無法取得更早的密碼。PBKDF2 迭代次數超過 100,000 次的主金鑰與 CREDHIST 項目不會嘗試（Windows 10 與 11 寫入的是 8,000 次），而且一次執行累計達到 100,000,000 次 PBKDF2 迭代（約一分鐘）後就會停止嘗試金鑰，以免被刻意植入的檔案拖住執行：這兩種情況都會回報為 `Not tried`。若執行達到此上限，請以 `USER=` 將每個密碼或雜湊只指定給其所屬的使用者，或減少要剖析的檔案。

## 使用 Juntei 剖析 { #parse-with-juntei }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-dpapi <-d <DIR>|-f <FILE>> [OPTIONS]

Input:
  -d, --directory <DIR>    Directory to search recursively for master keys, CREDHIST, credentials, vaults, Wi-Fi profiles, Chromium Local State files and SYSTEM and SECURITY hives
  -f, --file <FILE>        File path to one master key, Preferred, CREDHIST, credential, vault (.vpol, .vcrd), Wi-Fi profile (.xml) or Local State file
      --master-keys <DIR>  Directory to search for master keys as well (repeatable)

Keys:
      --password <[USER=]PASSWORD>  A user's password: [USER=]PASSWORD, USER a profile folder name or SID; without USER= it is tried for every user, and *=PASSWORD tries a password containing = for every user (repeatable)
      --ntlm-hash <[USER=]HASH>     A user's NT hash: [USER=]HASH, 32 hexadecimal digits (repeatable)
      --pvk <FILE>                  Domain backup key: an unencrypted .pvk file, for domain users' master keys (repeatable)
      --master-key <GUID:HEX>       A decrypted master key: GUID:HEX, the 64-byte key or its 20-byte SHA-1 (repeatable)
      --dpapi-system <HEX>          DPAPI_SYSTEM: the machine key then the user key in hexadecimal (repeatable). Read from SYSTEM and SECURITY hives that -d finds

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving
      --reveal              Write decrypted passwords and keys to the Secret column (otherwise only their length)

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
# What is there, without keys (and what the collected hives' DPAPI_SYSTEM opens)
juntei parse-dpapi -d evidence/HOST1 -o dpapi.csv
# A user's password, with the secrets
juntei parse-dpapi -d evidence/HOST1 --password 'analyst=<password>' --reveal -o dpapi-revealed.csv
# Every domain user, with the domain backup key
juntei parse-dpapi -d evidence/ --pvk backupkey.pvk -t jsonl
# One credential file, with its owner's Protect folder collected elsewhere
juntei parse-dpapi -f Credentials/<FILE> --master-keys Protect/ --ntlm-hash '<SID>=<hash>'
```

未指定 `-o` 或 `-t` 時，只會顯示摘要：找到的檔案、主金鑰、登錄區提供了幾個 `DPAPI_SYSTEM` 值，以及各類型的記錄數與其中已解密的數量。指定 `-t csv`、`-t json` 或 `-t jsonl` 而不指定 `-o` 時，記錄會寫至標準輸出。加入 `-C` 可覆寫現有輸出。找不到任何檔案時，Juntei 會印出 `No DPAPI files (...) were found in <DIR>`。大於 16 MiB 的檔案（`Local State` 為 64 MiB）會被回報，且不會讀取。

## 輸出欄位 { #output-fields }

| 欄位 | 判讀 |
|---|---|
| `RecordType` | `MasterKey`、`CredHist`、`Credential`、`VaultPolicy`、`VaultCredential`、`WifiProfile` 或 `BrowserKey`。 |
| `Decrypted` | 受保護的部分已開啟（或 Wi-Fi 金鑰為明文）時為 `Yes`，否則為 `No`。 |
| `KeySource` | 開啟它的來源：`Password`、`NTLMHash`、`CredHist`（取自 CREDHIST 的舊密碼）、`DomainBackupKey`、`DPAPISystem`、`GivenKey` 或 `Unprotected`（明文的 Wi-Fi 金鑰）。應用程式繫結的瀏覽器金鑰會列出每一層的來源。 |
| `Reason` | 未能開啟的原因：`No key given`、`Wrong password or key`、`Master key missing`、`Master key damaged`、`Vault policy missing`、`Damaged`、`Not supported`、`Not tried` 或 `No secret stored`。 |
| `MasterKeyGUID` | 主金鑰的 GUID，或項目所需的主金鑰（應用程式繫結金鑰有兩個：先是 SYSTEM 的，再是使用者的）。 |
| `User`、`UserSID`、`UserSource` | 擁有者，以及判斷依據：`Profile folder`、`Protect folder`、`System profile`、`Master key` 或 `CREDHIST entry`。 |
| `LastWritten` | 認證資訊（開啟後）或保存庫認證資訊的最後寫入時間，UTC。 |
| `PreferredExpiryTime`、`Preferred` | 主金鑰：`Preferred` 檔案為它設定的到期時間（UTC），以及該檔案是否指定它。 |
| `Version`、`Flags` | 主金鑰或 CREDHIST 項目的版本，以及主金鑰的旗標；認證資訊的旗標；應用程式繫結金鑰的旗標。 |
| `HashAlgorithm`、`CipherAlgorithm`、`Rounds` | 主金鑰或 CREDHIST 項目的保護方式，例如 `SHA-512`、`AES-256` 與 `8000`。 |
| `Sections` | 主金鑰檔案的區段：`MasterKey`、`BackupKey`、`CredHist` 與 `DomainKey`。 |
| `CredHistGUID`、`DomainKeyGUID` | 主金鑰或項目所連結的 CREDHIST 項目，以及網域備份金鑰的 GUID。 |
| `Description` | blob 的描述，例如 `Local Credential Data`、`Enterprise Credential Data` 或 `Google Chrome`。 |
| `Name` | 保存庫的名稱、保存庫認證資訊的易記名稱或 Wi-Fi 設定檔的名稱。 |
| `Target`、`TargetAlias`、`Identity` | 認證資訊的用途（例如 `Domain:target=TERMSRV/rdp.example.test` 或 `LegacyGeneric:target=...`）、其別名，以及與其一起儲存的使用者名稱。保存庫認證資訊則為資源與使用者名稱。 |
| `CredentialType`、`Persist` | `Generic`、`Domain password`、`Domain certificate`、`Domain visible password` 等；`Session`、`Local machine` 或 `Enterprise`（隨設定檔漫遊）。 |
| `Comment`、`CredentialAttributes` | 認證資訊的註解與其屬性的名稱。屬性值可能含有機密資訊，因此不會寫出。 |
| `Schema` | 保存庫認證資訊的結構描述名稱，取自其 `.vsch` 檔案或 Windows 的已知結構描述，否則為其 GUID。 |
| `SSID`、`Authentication`、`Encryption`、`KeyType` | Wi-Fi 網路的名稱與安全性，以及金鑰的類型（`passPhrase` 或 `networkKey`）；瀏覽器金鑰則為 `encrypted_key` 或 `app_bound_encrypted_key`。 |
| `Browser`、`ProfilePath` | 瀏覽器（取自 `Local State` 的路徑）及其 `User Data` 資料夾。 |
| `Secret`、`SecretLength`、`SecretFormat` | 請參閱[機密資訊與 `--reveal`](#reveal)。 |
| `SourceFile` | 檔案，為相對於輸入目錄的路徑。 |
| `Problems` | 被截斷或損毀的檔案、簽章與主金鑰不符的 blob、未知的配置，以及類似的註記。請勿隱藏。 |

JSON 與 JSONL 保留相同的欄位：數字維持為數字，`Problems` 為清單，空值為 `null`。

## 自動剖析 { #automatic-parsing }

`auto-parse` 會對每台收集到的電腦執行 `parse-dpapi -d`，並將記錄儲存為 `Accounts/DPAPI.csv`（或 `.json`／`.jsonl`），並附有 `DPAPI-logs.txt`。它不提供任何密碼，也絕不揭露機密資訊：記錄包含上述的中繼資料，以及電腦本身的 `DPAPI_SYSTEM` 能開啟的內容（Wi-Fi 設定檔、SYSTEM 的認證資訊與機器金鑰），機密資訊只記錄長度。其餘內容請自行以金鑰資料執行 `parse-dpapi`。從 VHDX 與 E01 映像檔剖析時，會暫存 DPAPI 檔案、保存庫結構描述，以及 `SYSTEM` 與 `SECURITY` 登錄區。

## 時間軸行為 { #timeline-behavior }

`super-timeline` 會產生三種事件，詳細資料中包含使用者、主金鑰、金鑰來源，以及認證資訊的目標、使用者名稱、類型與註解。即使來源是以 `--reveal` 產生的輸出，任何事件也不會包含機密資訊。

| 事件 | 來源 | 路徑 |
|---|---|---|
| `Credential Manager credential last written` | 已開啟之認證資訊的 `LastWritten` | 目標，沒有時為檔案 |
| `Vault credential last written` | `LastWritten` | 目標，沒有時為檔案 |
| `DPAPI preferred master key expires` | `PreferredExpiryTime` | 主金鑰的 GUID |

到期時間是期限，而不是已發生的事情，但它能推算出目前金鑰的日期：Windows 在建立金鑰時，將到期時間設為 90 天後，因此它顯示 DPAPI 在到期時間約 90 天前正在該設定檔中使用。

## 調查策略 { #investigation-strategy }

1. 先在不指定金鑰的情況下執行 `parse-dpapi`，或閱讀 `Accounts/DPAPI.csv`：它會顯示哪些設定檔含有認證資訊與保存庫、電腦認得哪些 Wi-Fi 網路，以及電腦本身的金鑰能開啟什麼，而不會觸及任何機密資訊。
2. 閱讀已開啟的 SYSTEM 認證資訊：目標為 `Domain:batch=TaskScheduler:Task:{GUID}` 的項目，是以密碼儲存的排程工作，使用者名稱則顯示它們以哪個帳戶執行。請與[排程工作檔案](scheduled-tasks.md)及 [TaskCache](taskcache.md) 比較。
3. 在獲得授權且有金鑰資料時，開啟使用者的認證資訊。`TERMSRV/<host>` 目標是已儲存的遠端桌面登入，`Domain:target=<host>` 則是網路共用與其他 Windows 登入：請與[遠端存取（使用者端）](remote-access.md)、[RDP 點陣圖快取](rdp-cache.md)以及遠端電腦的登入事件比較。
4. 利用 `LastWritten` 與慣用金鑰的到期時間，在時間軸上定位儲存認證資訊的時間；並利用 CREDHIST 項目計算密碼變更的次數。

## 測試過的版本 { #tested-versions }

測試使用 Juntei 自己的產生器寫出的合成收集資料（`test_files/dpapi/`）：一個用過三組密碼的本機帳戶、一把 Vista 樣式的 HMAC-SHA-1 與 3DES 主金鑰、一條 CREDHIST 鏈、八個認證管理員檔案、一個含網頁認證資訊與應用程式認證資訊的保存庫、帶有應用程式繫結旗標 1、2、3 的 Chrome、Edge、Brave 與 Chromium 金鑰、兩個附網域備份金鑰的網域帳戶、含 `DPAPI_SYSTEM` 的 SYSTEM 與 SECURITY 登錄區、機器金鑰與 SYSTEM 使用者金鑰、一個排程工作認證資訊、Wi-Fi 設定檔，以及 16 個損毀的檔案。Windows 11 版本 26H2（組建 26300）為一個暫時建立的本機帳戶寫入的檔案，涵蓋了真實的密碼變更：變更前後的主金鑰、CREDHIST、六個認證資訊、含兩個認證資訊的保存庫，以及 Edge 159 與 Brave 1.101（Chromium 159）的金鑰。Impacket 的 `dpapi` 模組與 `secretsdump` 開啟這些機密資訊的結果完全相同；請參閱[剖析器驗證](../resources/validation.md#dpapi)。實驗室電腦上的 Edge 與 Brave 並未寫入應用程式繫結金鑰，因此旗標步驟是以為測試製作的內容來測試：一是在合成檔案中，二是在實驗室電腦上由 Windows 寫入的兩層 DPAPI 之內。沒有取得任何由 Chrome 本身寫入的金鑰。

## 延伸資訊 { #further-details }

- [LSA 機密資訊](lsa-secrets.md)：電腦是否持有 `DPAPI_SYSTEM`，以及其設定時間
- [SAM 本機帳戶](sam.md)與 [Active Directory 帳戶](ntds.md)：SID 背後的帳戶
- [網頁瀏覽器](browser.md)：瀏覽器的歷程記錄、下載與 Cookie
- [網路](networks.md)：電腦連線到 Wi-Fi 網路的時間
- [Microsoft：CryptProtectData](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata)
- [Microsoft：如何針對資料保護 API 進行疑難排解](https://learn.microsoft.com/en-us/troubleshoot/windows-server/certificates-and-public-key-infrastructure-pki/troubleshoot-dpapi)
- [Microsoft：CREDENTIALW 結構](https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw)
- [impacket 的 DPAPI 模組](https://github.com/fortra/impacket/blob/master/impacket/dpapi.py)
