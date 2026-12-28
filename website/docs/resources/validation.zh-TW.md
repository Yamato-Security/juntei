# 剖析器驗證 { #parser-validation }

Juntei 所維護的剖析器 crate 均以公開證據與獨立實作進行測試。這些比較有助於
偵測迴歸問題與判讀上的差異；但並不會使任何剖析器變得萬無一失。請保留來源證據、檢查每筆記錄的問題或
損毀欄位，並以其他跡證或實作驗證具有重大影響的發現。

以下說明保留了先前記載於 Juntei 主要 README 中的驗證資訊。目前的測試資料與實作細節，
請參閱所連結的剖析器儲存庫。

## Amcache { #amcache }

Juntei 使用 [ys-amcache-parser](https://github.com/Yamato-Security/ys-amcache-parser)，這是
Security Ronin 的
[amcache-forensic](https://github.com/SecurityRonin/amcache-forensic) 之 Apache-2.0 分支。其
[輸出文件](https://github.com/Yamato-Security/ys-amcache-parser/blob/main/docs/output.md)
定義了每一個執行檔、裝置、發現與摘要欄位。

## BITS 工作 { #bits-jobs }

`parse-ese bits` 以 [ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) 的 ESE 讀取器讀取 `qmgr.db`，並自行解碼工作與檔案記錄；Microsoft 並未公開這些記錄的格式。由於沒有公開的佇列可用，測試使用一個真實的 Windows 11（組建 26300）佇列，其中含有在實驗室電腦上為此目的建立的 16 個工作，並已移除敏感資訊。對這些工作而言，有 568 個值與 BITS 載入複製的佇列後 Windows 立即回報的內容（`Get-BitsTransfer -AllUsers` 與 `bitsadmin /info /verbose`）相符：名稱、描述、類型、狀態、優先順序、擁有者及其完整性層級、通知命令列與旗標、工作的三個時間、Proxy、ACL 旗標、錯誤、重試設定、傳輸原則、HTTP 方法、回覆檔案，以及每個檔案的 URL、本機路徑、大小與已傳輸的位元組數。另一套以 Fox-IT 的 `dissect.esedb` 讀取資料列的獨立 Python 解碼，也得到相同的 58 筆記錄與全部 2,552 個值，包括擷取（carving）出的記錄。Mandiant 的 [BitsParser](https://github.com/fireeye/BitsParser) 在其配置所能涵蓋的範圍內，讀取到相同的名稱、描述、狀態、優先順序、擁有者、通知命令、建立時間、路徑、URL 與大小；但它不讀取上傳工作或上傳檔案，也不讀取帶有錯誤之工作的時間，而它的 `ModifiedTime` 則是工作中儲存的另一個時間，並非 Windows 回報的修改時間。

以 Windows 本身的 ESE 建立的 dirty 佇列（含已認可的變更、一筆移除與一個未結束的交易），會依 Windows 的 `esentutl /r` 復原的方式重播其記錄檔後讀取，得到相同的 15 個工作與 18 個檔案。一份真實的 dirty 副本因其記錄檔無法移除敏感資訊而未公開，其讀取結果也與 Windows 復原後的資料列相同。ANSSI 的 [bits_parser](https://github.com/ANSSI-FR/bits_parser) 可讀取 Windows Vista 至 8.1 的 `qmgr0.dat` 與 `qmgr1.dat` 佇列，但 Juntei 尚未支援讀取：目前沒有公開的樣本，可用來以相同標準驗證讀取器。

## AD CS 憑證授權單位資料庫 { #ad-cs-certification-authority-database }

`parse-ese certlog` 以 [ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) 的 ESE
讀取器讀取 CA 資料庫，並以自有的 DER 編碼讀取器解碼憑證。比較的對象是一份獨立的讀取結果：資料列以
`dissect.database` 的 ESE 讀取器讀取，憑證與 Microsoft 延伸以 Python 的 `cryptography` 套件與 `pyasn1`
讀取，名稱、代碼與身分註記則依照文件記載的規則推導。在 dissect.database 測試中的 Windows Server 2019 CA
公開資料庫上，其 11 筆要求的全部 528 個欄位皆一致。另以 Windows 11 本身的 ESE 依相同配置寫入一個合成
資料庫，並連同其交易記錄檔保留在 dirty 狀態：Juntei 在記憶體中重播後得到的 16 筆記錄，與以
`esentutl /r` 復原的複本相同，且全部 768 個欄位都與該複本的獨立讀取結果一致（為此讓 dissect.database
透過 `dissect.util` 的解碼器支援 Windows 11 ESE 的 LZ4 壓縮）。CA 所儲存的序號、雜湊與有效期間，在兩個
資料庫中都與憑證一致。

## CryptnetUrlCache { #cryptneturlcache }

`parse-file cryptnet-url-cache` 會依照 Microsoft 在 `wincrypt.h` 中記載的結構，自行讀取這些檔案。沒有任何
公開的資料集包含這些檔案，因此測試使用合成快取。AbdulRhman Alfaifi 的
[CryptnetURLCacheParser](https://github.com/AbdulRhmanAlfaifi/CryptnetURLCacheParser)
從它能讀取的每個項目中，讀取到相同的 URL、最後同步時間、Last-Modified 時間、內容大小、ETag 與 Content
MD5。這種檔案結構也已在不公開的真實快取上驗證過。

## DPAPI { #dpapi }

`parse-dpapi` 會自行讀取這些檔案並執行密碼學運算：雜湊與加密演算法使用 RustCrypto 的 crate，網域備份金鑰的 RSA 步驟則使用 `num-bigint`（`rsa` crate 有一則尚未解決的時序攻擊安全公告 RUSTSEC-2023-0071，因此未採用）。每一項機密資訊都與 Fortra 的 impacket 0.13.1 比較過：主金鑰、CREDHIST、認證資訊、保存庫與 Wi-Fi 金鑰使用其 `dpapi` 模組，`SYSTEM` 與 `SECURITY` 登錄區中的 `DPAPI_SYSTEM` 使用 `secretsdump`，瀏覽器應用程式繫結加密的步驟（AES-GCM 與 ChaCha20-Poly1305）則另外以 pycryptodome 執行。比較時只是執行 impacket；Juntei 並未包含它的任何程式碼。

| 測試檔案 | 金鑰資料 | 比較的機密資訊 | 差異 |
|---|---|---:|---:|
| 合成收集資料（`synthetic/C`） | 本機密碼、兩個 NT 雜湊、取自登錄區的 `DPAPI_SYSTEM` | 29 項，以及兩個 `DPAPI_SYSTEM` 值 | 0 |
| 合成網域帳戶（`synthetic/C/Users`） | 網域備份金鑰（`.pvk`） | 3 | 0 |
| 變更密碼後的 Windows 11 26H2 帳戶（`lab/after`） | 新密碼，搭配 CREDHIST 鏈 | 15 | 0 |
| 同一帳戶變更密碼前的狀態（`lab/before`） | 舊密碼 | 1 | 0 |

合成資料比較的機密資訊是收集資料中的每一項，只有一個以明文儲存的 Wi-Fi 金鑰除外。其中包括 Windows Vista 樣式的 HMAC-SHA-1 與 3DES 主金鑰、只能透過 CREDHIST 開啟的金鑰、網域帳戶的兩種 NT 雜湊形式，以及以目前與舊的 `DPAPI_SYSTEM` 保護的機器金鑰與 SYSTEM 使用者金鑰。在實驗室電腦上，以該電腦自己的 `SYSTEM` 與 `SECURITY` 登錄區及機器金鑰執行時，還開啟了 Windows 為該帳戶儲存的排程工作認證資訊、以機器金鑰保護的 Wi-Fi 金鑰，以及應用程式繫結的瀏覽器金鑰。這些瀏覽器金鑰的內容是為測試而製作的（旗標 1、2、3 與一把未經額外處理的金鑰），外層的兩層 DPAPI 則由 Windows 分別以 SYSTEM 與該帳戶的身分寫入。impacket 得出相同的 24 項機密資訊。這些檔案含有該電腦的金鑰，因此不公開。Juntei 的測試也會確認：未指定 `--reveal` 時，任何機密資訊都不會出現在 CSV、JSON 或 JSONL 輸出、摘要、記錄檔或超級時間軸中；損毀或被截斷的檔案會被回報，而不會中斷執行。詳細資訊與總和檢查碼請參閱 `test_files/dpapi/README.md`。

## 主檔案表 { #master-file-table }

[ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) 的 mft crate 是 Omer
Ben-Amram 的 [mft](https://github.com/omerbenamram/mft) crate 之維護分支。在八個 `$MFT` 檔案中——包括該 crate 的
範例、NIST 駭客入侵案例，以及六個 DFIR Artifact Museum 檔案——共 1,048,733 列 CSV 的資料列與欄位
依序與參考剖析器一致。比較涵蓋預設輸出、`--all-times`、
`--short-names` 與 `--cutoff`；時間戳記的呈現方式則是刻意保留的差異。

## NTFS 交易記錄 ($LogFile) { #ntfs-transaction-log-logfile }

[ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) 的 logfile crate 以
[Sootmark ntfslog](https://github.com/Sootmark/ntfslog) 為基礎進行維護。其驗證涵蓋六份完整的 DFIR
Artifact Museum 記錄、公開的 1.1 版與 2.0 版測試資料、解碼後的 redo/undo 中繼資料，以及與獨立剖析之 NTFS 資料
相互比較的日誌寫入。詳細的涵蓋範圍與已知差異，請參閱該剖析器儲存庫。

Juntei 另外加入了 CLI 測試：在公開的 go-ntfs 測試磁碟區（2,129 筆記錄）上比較每個 CSV 欄位與 JSON 及 JSONL，
驗證分開的 redo/undo 資料與原始酬載長度、測試損毀的記錄、
拒絕覆寫證據，並防止目前的 MFT 路徑追蹤到被重複使用的記錄編號。
迴歸測試案例會區分受影響的 MFT 記錄與其寫入時所經由的開啟中屬性、
檢查扁平的目錄項目／資料屬性中繼資料，並防止跨磁碟區的 MFT 配對。
多磁碟區的 `auto-parse` 測試則涵蓋分開的 CSV 檔案，以及帶有出處資訊的單一 JSONL 檔案。

此命令也在六份私人收集的 Windows 記錄上進行過檢查：所匯出的全部 708,465 筆 CSV
記錄均與 JSONL 逐欄一致，且各主機的 `auto-parse` 匯出也保留了相同的記錄
筆數。這些來源證據並未隨儲存庫散布。這些檢查驗證的是輸出的
一致性，而非每一筆記錄下來的交易都代表一個已完成的使用者動作。

## PowerShell 文字記錄 { #powershell-transcripts }

`parse-file powershell-transcript` 會自行讀取這些檔案。plaso 的英文與德文 Windows PowerShell 5.1 文字記錄，產生了
plaso 測試所預期的標頭值、命令與輸出。PowerShell 7.6.6 寫入的文字記錄（使用叫用標頭的互動式工作階段、一次
`-Command` 執行、最精簡的標頭及其後附加的工作階段、遭強制結束的工作階段，以及原則文字記錄）都能逐一工作階段
正確讀取。

## Unix Shell 與 REPL 歷程記錄 { #unix-shell-and-repl-histories }

`parse-file shell-history` 會依照寫入與讀取這些檔案的各個程式（bash 5.3、zsh、fish、ksh93、CPython 3.14、
libedit 以及 Node.js 22 與 24）的程式碼，自行讀取這些檔案。plaso 的 bash、zsh 與 fish 範例，產生了 plaso
測試所預期的項目與時間。bash、zsh、fish、ksh93、Python、libedit 與 Node.js 為測試寫入了歷程記錄，而每個程式
讀回自己的檔案時，得到的命令與時間都與 Juntei 相同：`history -r`（bash，設定 `HISTTIMEFORMAT`）、
`fc -R`（zsh）、`history`（fish）、`hist -l`（ksh93）、`read_history_file`（Python 的新 REPL）、
`read_history()`（libedit）與 `setupHistory()`（Node.js 24）。另以 Python 分別讀取每個測試檔案，也得到相同的
資料列，CSV 與 JSON 皆然。

## Prefetch { #prefetch }

[ys-prefetch-parser](https://github.com/Yamato-Security/ys-prefetch-parser) 是
ForensicRS 的 [frnsc-prefetch](https://github.com/ForensicRS/frnsc-prefetch) 之維護分支。其解碼輸出曾與
libyal 獨立的 Prefetch 實作 [libscca](https://github.com/libyal/libscca)
進行比較。

## 程式相容性助理記錄檔 { #program-compatibility-assistant-logs }

`parse-file pca` 會自行讀取這些檔案。在 DFIRArtifactMuseum 的 Windows 11 22H2 檔案上，結果與 Andrew Rathbun 的
[PCAParser](https://github.com/AndrewRathbun/PCAParser) 的全部 231 列逐欄位相同；plaso 的測試檔案也產生了
plaso 的 PCA 剖析器所預期的值。

## .NET CLR 使用記錄檔 { #net-clr-usage-logs }

`parse-file clr-usage-logs` 會自行讀取這些記錄檔。為了比較而以 Python 另外撰寫、與 Juntei 不共用任何程式碼的獨立讀取程式（以 Python 的 `csv` 模組讀取值，並以規則運算式讀取執行階段的三種行格式），在測試集全部 31 個記錄檔的每個欄位上，無論是 CSV、JSON 或 JSONL 輸出，都得到相同的值，而且回報問題的記錄檔也與 Juntei 回報問題的記錄檔完全一致。這些記錄檔包括 `clr.dll` 4.8.10011.0 在 Windows 11 版本 26H2（ARM64）實驗室 VM 上寫入的 19 個記錄檔，來自以使用者、SYSTEM、LocalService 與 NetworkService 身分，在 x64、x86 與 ARM64 執行階段中執行的測試程式與 Windows PowerShell；以及 12 個合成記錄檔：空的、填滿 NUL 的、被截斷的、有填補的、UTF-16 與帶位元組順序標記的 UTF-8、LF 換行、不是 UTF-8 的位元組、一行 60,000 個字元、格式錯誤的行、混合的架構，以及封裝應用程式的資料夾。這些 VM 執行也確認了執行階段寫入記錄檔的時機：只在正常關閉時寫入、24 小時內最多一次、會取代整個檔案、絕不超過 32 KiB，而且在該組建上只有設定了 `AllowPotentiallyInsecureAutoNgenBehaviors` 才會寫入。

## USN 日誌 { #usn-journal }

[ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) 的 usn crate 是
[Sootmark usn](https://github.com/Sootmark/usn) 的維護分支。在六份真實的日誌上，只要獨立剖析器能解析出路徑，
Juntei 考量時間因素的父路徑都與其一致。Juntei
也解析出了比較對象未能解析的 4,321 筆記錄。其擷取器在 880 MB 的 `$MFT` 資料上測試時，
沒有產生任何錯誤的記錄。

## 目錄索引 ($I30) { #directory-indexes-i30 }

[ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) mft crate 中的 `i30` 模組會讀取 INDX
記錄及其 slack。在以 ntfs-3g 建立之磁碟區的兩個 `$I30` 資料流（Juntei 的
`test_files/i30/`）以及三個由 Windows 寫入的公開 `$I30` 範例上，其使用中與位於
slack 中的項目，均與 Maxim Suhanov 的 [dfir_ntfs](https://github.com/msuhanov/dfir_ntfs) 一致，名稱與時間
也相同。當 dfir_ntfs 回報超過 32 位元的父參照（父參照被覆寫的位元組）時，
Juntei 會將父項目保留為空白。

## 開機磁區 ($Boot) { #boot-sector-boot }

[ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) 的 boot crate 是 Yamato
Security 自行開發的。在 DFIR Artifact Museum 的五個公開 `$Boot` 檔案（Windows 10、11 與
Server 2012 R2）上，每個欄位都與參考剖析器一致。在以 `mkntfs` 建立、磁區大小為 512、
1,024 與 4,096 位元組，叢集大小為 4 KiB 至 64 KiB 的磁碟區上，大小、`$MFT` 與 `$MFTMirr`
叢集以及序號均與 The Sleuth Kit 的 `fsstat` 一致。Museum 的 Windows 11 `$Boot`
具有與同一主機之 LNK 檔案所記錄相同的磁碟區序號，且這五個檔案具有
相同的開機程式碼。

## 安全性描述元 ($Secure:$SDS) { #security-descriptors-securesds }

[ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) 的 secure crate 是 Yamato
Security 自行開發的。在 Museum 的五個 `$SDS` 資料流（7,808 個描述元、60,781 個 ACE）中，
安全性 ID、雜湊、位移、擁有者、群組、控制旗標與 ACE 數量均與參考
剖析器一致，且每個 ACE 的類型、旗標、遮罩、SID 與物件類型均與 `dissect.ntfs` 一致。每個
記錄的雜湊都屬於其描述元，每份鏡像副本都與其項目一致，且每個描述元都有
SDDL，包括其 3,384 個回呼 ACE 的條件。

## SRUM { #srum }

[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) 以 Sootmark 的
[ese](https://github.com/Sootmark/ese) 與 [srum](https://github.com/Sootmark/srum) crate 為基礎。在
11 個真實資料庫中，所輸出之 45,255 筆項目的每個欄位，都與對 `dissect.esedb` 所提供之值
進行的獨立解碼結果一致。

## 使用者存取記錄 { #user-access-logging }

`parse-ese ual` 使用相同的 ESE 讀取器讀取 UAL 資料庫。在 16 個真實資料庫（308 筆資料列，
其中 145 筆為用戶端資料列）中，每個值都與對 `dissect.esedb` 所提供之值進行的獨立解碼結果一致。
在每一筆用戶端資料列中，有計數的日子都從 `InsertDate` 的 UTC 日期開始、到 `LastAccess` 的
UTC 日期為止，且其總和等於 `TotalAccesses`。

## Active Directory 帳戶 { #active-directory-accounts }

`parse-ese ntds` 使用與 `gpo-analysis` 相同的 ESE 讀取器與相同的交易記錄重播來讀取 `ntds.dit`。每個安全性主體的每個匯出欄位（`SourceFile` 與 `Problems` 除外）都與獨立的讀取結果比較過：物件及其屬性使用 Fox-IT 的 dissect.database 1.1，`link_table` 的資料列使用 dissect 的 ESE 讀取器，而 impacket 的 ESE 讀取器（0.13.1）逐列讀取這些資料列，也得到相同的結果。比較用的指令碼依據 Microsoft 的規格，自行解碼群組成員資格中繼資料、刪除的複寫中繼資料、LargeInteger 時間，以及帳戶與群組旗標。

| 資料庫 | 安全性主體 | 比較的值 | 差異 |
|---|---:|---:|---:|
| DFIR Artifact Museum 的網域控制站，依原樣（`--no-log-replay`） | 97 | 4,365 | 0 |
| 同一個資料庫，重播記錄檔後（dissect 讀取 `ese-recover` 寫出的副本） | 97 | 4,365 | 0 |
| GOAD 網域控制站（dissect.database 的測試） | 183 | 8,235 | 0 |
| dissect.database 的 `fve` 樣本 | 93 | 4,185 | 0 |
| dissect.database 的 `large` 樣本 | 41,346 | 1,860,570 | 0 |

兩個 ESE 讀取器對 `link_table` 的每一筆資料列（84、137、90 與 29,063 筆）都一致。GOAD 資料庫有一項已移除的群組成員資格：其值的中繼資料所記錄的移除時間，與其 `link_deltime` 在同一秒。沒有任何樣本含有限制委派或以資源為基礎的限制委派、群組受管理的服務帳戶、設有到期日的帳戶或已停用的成員資格，因此由單元測試以合成的值涵蓋這些情況。測試也會確認機密屬性的任何值（密碼雜湊、補充認證、信任與 LSA 機密值、PEK）都不會出現在任何輸出格式中。AD LDS 資料庫只會回報而不會讀取，被截斷或損毀的副本則會保留可讀取的部分。詳細資料與檢查碼請見 `test_files/ntds/README.md`。

## 網頁瀏覽器 { #web-browsers }

[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) 是 Sootmark 的 browser、
sqlite 與 plist crate 之維護分支，是在相同的資料庫上與另一個 Rust 函式庫以及 Plaso、
Velociraptor（SQLiteHunter）與 Hindsight 比較後選定的。`parse-sqlite browser` 曾在 38 個公開資料庫上，
與以 `sqlite3` 函式庫讀取各資料庫連同其 `-wal` 檔案之複本的結果進行比較：這些資料庫包括 Plaso 的
測試檔案（Chrome 8 至 68、Firefox 2 至 118）、由 Chromium 150 與 Firefox 140 建立的設定檔，以及
ys-browser-parser 的表單歷程測試資料庫。全部 293 筆造訪、21 筆下載、692 個 Cookie 與 41 筆表單項目
皆一致。已刪除的項目只在確實有項目被刪除之處才被復原：即從 Firefox 140 歷程中刪除的兩個網頁與兩筆
造訪（連同其時間、URL 與標題），以及測試資料庫中已刪除的表單項目。

## Windows 時間軸 { #windows-timeline }

`parse-sqlite activities-cache` 以 [ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) 的 SQLite
讀取器讀取 `ActivitiesCache.db`，並套用其 `-wal` 檔案。比較的對象是 DFIR Artifact Museum 的三個公開資料庫
（兩個來自 Windows 10，一個來自 Windows 11，後者的資料表全都位於 `-wal` 檔案中）以及合成資料庫：

- 與以 Python 的 `sqlite3` 函式庫讀取各資料庫連同其 `-wal` 檔案之複本、再另行解碼各欄位的結果比較：
  84 筆活動的全部 2,637 個值皆一致，合成記錄的全部 285 個值亦然；
- 與 `dissect.database` 自有的 SQLite 與 WAL 讀取器比較：比較的全部 1,255 個值皆一致；
- 與 Plaso 的 `windows_timeline` 剖析器比較：其 33 個應用程式使用中事件的開始時間、應用程式與持續時間
  皆相同，其他 44 個事件的開始時間、顯示名稱與描述亦相同（讀取的是不含設定活動的複本，因為這些活動的
  base64 酬載會使 Plaso 的查詢中止）。

另外也以 `sqlite3` 讀取了博物館資料庫 `-wal` 檔案的每一個已認可狀態（分別為 57 次與 146 次認可）：其中
沒有任何活動被刪除，Juntei 也未復原任何活動。記錄檔保留的較舊資料列版本，是仍在資料表中之活動的較早
狀態。在合成資料庫中，已刪除的活動與已上傳的作業，正是 Juntei 復原的兩個資料列。

## Capability Access Manager { #capability-access-manager }

`parse-sqlite capability-access` 以 [ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) 的 SQLite
讀取器讀取 `CapabilityAccessManager.db` 與 `CapabilityConsentStorage.db`，並套用其 `-wal` 檔案。由於找不到
授權允許收錄的公開資料庫，資料列的意義是在 Windows 11 實驗室 VM（組建 26300）上確認的：讓 PowerShell 與
一個測試程式分別以使用者與 SYSTEM 身分使用位置，同時以指令碼記錄時間。每次使用都在結束時產生一個資料列，
其開始與結束時間與記錄的時間相差不到 0.05 秒；`FileID` 字串是 `0000` 後接程式檔案的 SHA-1（以 `sha1sum`
確認）；14 項設定與登錄檔 `ConsentStore` 機碼的 `Value` 一致（1 `Allow`、2 `Deny`、3 `Prompt`）。

- 與以 Python 的 `sqlite3` 函式庫讀取各資料庫連同其 `-wal` 檔案之複本、再另行解碼查閱值、時間、SHA-1
  與設定名稱的結果比較：測試資料庫中 44 筆現存記錄的全部 434 個值皆一致，測試期間取得的四份 VM 本身資料庫
  複本（每份最多 89 筆記錄）的每一個值亦然。
- 以 `sqlite3` 讀取了每個 `-wal` 檔案的每一個已認可狀態：Juntei 從 `-wal` 訊框復原的已刪除資料列存在於
  較早的狀態中、不在最後的狀態中，而未認可的資料列則不在任何狀態中。
- dissect.target 的 `cam` 外掛程式測試及其測試資料庫（僅在本機使用，未收錄）：同一筆 Edge 麥克風使用、
  錄音機使用與身分識別資料列，以及其三個現存資料列的全部 38 個值皆一致。

## 診斷資料 { #diagnostic-data }

`parse-sqlite event-transcript` 以同一個 SQLite 讀取器讀取 `EventTranscript.db`。比較的對象是 Plaso 的公開
資料庫（Windows 10，2,526 個事件）、Windows 11 實驗室 VM 的資料庫（22 個事件，連同其 `-wal` 檔案）以及
合成資料庫：

- 與 Plaso 的測試比較：2,526 個事件，以及第一個事件的名稱、雜湊、時間、關鍵字、記錄的二進位檔、
  產生者、提供者群組、酬載大小、iKey 與版本皆相同；
- 與以 Python 的 `sqlite3` 函式庫讀取各資料庫連同其 `-wal` 檔案之複本、再另行解碼時間、查閱值、標籤與
  酬載的結果比較：測試資料庫中 2,543 個現存事件的全部 50,860 個值皆一致，VM 的 22 個事件的全部 440 個值
  亦然；
- 以 `sqlite3` 讀取了合成資料庫 `-wal` 檔案的每一個已認可狀態：Juntei 從 `-wal` 訊框復原的已刪除事件
  存在於較早的狀態中、不在最後的狀態中，而未認可的事件則不在任何狀態中。

在 Plaso 的資料庫中，每個事件的 `timestamp` 都等於其酬載的 `time`。在實驗室 VM 上，事件時間比系統時鐘
落後 4 天又 10 小時，且每個事件落後的量都相同；`AppInteractivitySummary` 酬載的 `AggregationStartTime`
則顯示系統時鐘的時間。

## Windows 通知 { #windows-notifications }

`parse-sqlite notifications` 以 [ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) 的 SQLite
讀取器讀取 `wpndatabase.db`，並套用其 `-wal` 檔案。比較的對象是 Plaso 的公開 Windows 10 資料庫，以及為測試
製作的資料庫：其中兩個重現了 Windows 11 組建 26300 在實驗室 VM 上，為以三個應用程式 ID 從 PowerShell 發出的
虛構快顯通知所儲存的內容（一個的所有變更仍在 `-wal` 檔案中，另一個則經過精簡、移除與檢查點之後），另有涵蓋
每一種通知類型、特殊值與損毀酬載的合成資料庫。

- 一支與 Juntei 不共用任何程式碼的 Python 指令碼，以 Python 的 `sqlite3` 函式庫讀取各資料庫的複本，自行轉換
  時間，並以 ElementTree 讀取酬載：122 筆現存記錄的 1,566 個值中，除了一個之外全部一致。不一致的是一個由合成
  酬載的文件類型宣告所定義的實體，ElementTree 會將其展開，而 Juntei 則依原樣保留。在實驗室 VM 本身資料庫的
  四份複本上（含有其他應用程式的真實通知，未公開），每份 263 至 274 筆記錄、最多 2,724 個值皆一致。
- 以 `sqlite3` 讀取了每個 `-wal` 檔案的每一個已認可狀態：Juntei 順利復原的每一則已刪除通知，都是某個較早
  狀態中的資料列，其 ID、類型、順序、標籤、送達時間與酬載皆相同（兩個重現資料庫中分別為 2 筆中的 2 筆與 34 筆中的 33 筆，
  VM 的一份複本中為 79 筆中的 77 筆）。其餘的則是符合資料列形狀、但沒有有效時間的資料，並會在 `Problems` 中註明。
- Plaso 為其資料庫準備的測試值（第一個處理常式與快顯通知及其時間）皆相同。
- 在實驗室 VM 上，每則快顯通知的送達時間都落在指令碼發出通知前後所記錄的時間之間，到期時間是指令碼所設定的
  時間（未設定時為三天後），開機時間與 WMI 回報的時間一致，而處理常式的建立時間與該應用程式的第一則快顯通知
  一致。

## Internet Explorer 與舊版 Edge（WebCache） { #internet-explorer-and-legacy-edge-webcache }

`parse-ese webcache` 使用 [ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser)
讀取 `WebCacheV01.dat`。它曾在 Plaso 的兩個公開 WebCache 資料庫上與 `dissect.database` 的 ESE 讀取器
進行比較：一個是 Internet Explorer 11 的資料庫，另一個是處於 dirty 狀態、含有舊版 Edge 瀏覽歷程記錄、
下載與 Cookie 的 Windows 10 資料庫。全部 4,156 筆資料列逐值一致：44 個容器、182 筆歷程記錄項目、
6 筆下載、170 個 Cookie 與 3,754 筆其他項目。比較時另行獨立解碼了下載記錄。資料庫標記為已刪除的
記錄，在兩邊皆予以排除。

## Windows Search 索引 { #windows-search-index }

`parse-ese windows-search` 使用 [ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) 的 ESE 讀取器
讀取 `Windows.edb`。它曾在三個公開索引（皆維持 dirty 狀態）上與 libyal 的 `esedbexport` 及 Stroz Friedberg 的
SIDR 進行比較：Plaso 的 Windows 7 索引（`SystemIndex_0A`），以及 DFIR Artifact Museum 的 Windows 10 與
Windows 11 索引（`SystemIndex_PropertyStore`，ESE 格式修訂版 110 與 200）。每一個路徑、擁有者、類型、電腦名稱、
大小與時間均比對相符：Windows 11 屬性存放區的 6,691 個值與 `esedbexport` 比對，Windows 10 的 6,332 個值與
SIDR 比對，Windows 7 三種編碼的字串則與 `esedbexport` 比對。Windows 10 索引的一部分只存在於其分支頁面未指向的
葉頁面中；兩個工具都讀取了這些頁面，Juntei 亦然。有一個收集器資料行依設計而有所不同：項目一經編目，ESE 就會將
`Priority` 標示為 NULL，而兩個工具都是從記錄中殘留的位元組印出此值。

`parse-sqlite windows-search` 使用 [ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) 的 SQLite
讀取器讀取 Windows 11 22H2 及之後版本的 SQLite 索引。它曾在 DFIR Artifact Museum 的 22H2 資料庫組上，與 Python 的
`sqlite3` 模組（須先註冊收集器的語言定序才能開啟 `Windows-gather.db`），以及依中繼資料列所指名的 variant 型別
對每一個值進行的獨立解碼進行比較。全部 572 個項目均比對相符，包括全部 20,646 個屬性值與 572 個收集器資料列：
即 13,536 個 CSV 值與 25,954 個 JSON 值。只讀取 `Windows.db` 的 Fox-IT dissect.target `search` 外掛程式，在 3,736 個
路徑、大小、類型、摘要與時間上與之一致（誤差在其浮點數轉換所損失的 2 微秒以內）。該外掛程式自己的 SQLite 讀取器
會略過儲存在 B 樹內部儲存格中的 227 個值，而 SQLite 與 Juntei 都會讀取這些值。一組最新資料列只存在於其預寫式記錄中
的合成資料庫，其讀取結果與 SQLite 的讀取方式相同，且未變更任何檔案。

## Outlook { #outlook }

`parse-file outlook` 使用 [ys-outlook-parser](https://github.com/Yamato-Security/ys-outlook-parser)
讀取 PST、OST、`.msg` 與 `.oft` 檔案；其 PST 與 OST 讀取器是 Microsoft 的
[outlook-pst-rs](https://github.com/microsoft/outlook-pst-rs) 之分支，而其 `.msg` 讀取器則是依據
Microsoft 的公開規格撰寫而成。

- **PST 與 OST**：66 個公開的 PST 與 OST 檔案（Apache Tika、artemis、Aspose.Email 範例、DFIR
  Artifact Museum、Enron、GroupDocs 範例、java-libpst、libyal 的測試資料、outlook-pst-rs 與
  pst-extractor）曾與 libpff 逐一屬性進行比較：涵蓋每個存放區、資料夾、郵件、收件者與附件的每一個
  屬性，以及每個附件的資料。324,175 個值相同，且沒有任何無法解釋的差異。其餘部分為：只有
  ys-outlook-parser 讀得到的內容（libpff 無法讀取之郵件、收件者與附件，以及一個它無法開啟之存放區的
  15,846 個值；隱藏項目的 8,223 個值）、其資料列標示為不存在、libpff 卻以空白或零呈現的收件者儲存格
  （49,077 個）、依 MAPI 方式計算的資料夾 entry ID 與類型（2,004 個），以及 libpff 以原始資料呈現的
  物件與內嵌郵件（480 個）。其中有兩個檔案，兩邊的讀取器都完全無法讀取。
- **`.msg` 與 `.oft`**：214 個公開檔案，含 2,404 個郵件、收件者與附件以及 41,002 個屬性，曾與
  extract-msg 進行比較：110,114 個值相同，而不同的 791 個值都各有解釋：其中 601 個是 extract-msg 在
  時間上的錯誤，35 個來自它以錯誤字碼頁解碼的 ANSI 檔案，其餘則是它遺漏或額外加入的內容。
- **損毀的輸入**：超過 260,000 個經變異的 `.msg` 檔案與 160,000 個經變異的 PST，以及特製的檔案，
  皆在未發生當機、停滯或記憶體無限制增長的情況下讀取完成。

## LNK 捷徑 { #lnk-shortcuts }

[ys-lnk-parser](https://github.com/Yamato-Security/ys-lnk-parser) 是
Sootmark 的 [shell](https://github.com/Sootmark/shell) crate 之維護分支。它曾在 1,118 個公開
捷徑上進行比較。在與參考剖析器共有的 30 個 CSV 欄位中，有 16 個個別值不同：
13 個目標路徑涉及損毀、截斷、預留位置、MTP 或控制台項目；兩份
額外資料區塊清單涉及未知或截斷的區塊；以及一個參考剖析器從不同位元組讀取的
MFT 參照。Juntei 會回報損毀的結構，而不是默默地
將其正規化。

## Jump Lists { #jump-lists }

[ys-jump-lists-parser](https://github.com/Yamato-Security/ys-jump-lists-parser) 使用 Sootmark 的
複合檔案與 Jump List 相關成果，內嵌的連結則由 `ys-lnk-parser` 解碼。在 77 個公開的
Jump Lists 中，全部 13,057 個共同比較的儲存格——包括精確到 100 ns 的時間戳記——都與
參考剖析器一致。參考剖析器拒絕處理的六個檔案（空白的自訂清單、缺少頁尾，或
並非 Jump List 的檔案），Juntei 則加以解碼或明確地回報。

## 記事本索引標籤 { #notepad-tabs }

`parse-file notepad-tabs` 自行讀取這些檔案。另外有一個為了比較而撰寫的 Python 讀取程式，依據 ogmini 與 AbdulRhman Alfaifi 對此格式的說明寫成，與 Juntei 不共用任何程式碼。它在實驗室、ogmini 與合成測試檔案的 63 筆記錄共 1,449 個欄位中，以及實驗室工作階段的另外四個快照中，都得到相同的值。唯一的差異出現在損毀的合成檔案上：Juntei 會保留可讀取的部分，而較嚴格的讀取程式不會。這些差異包括被截斷的文字、被截斷之編輯區塊中可讀取的部分、沒有索引標籤檔案之狀態檔案的記錄、被截斷之視窗副本的記錄，以及由唯一一份索引標籤清單完整的視窗副本（未通過其 CRC32 檢查）所決定的索引標籤位置。晚於 9999 年的檔案時間在 Juntei 中為空，並附上問題說明。

Alfaifi 的 [notepad_parser](https://github.com/AbdulRhmanAlfaifi/notepad_parser) 0.2.0（從原始碼建置）讀取了 125 個索引標籤檔案：工作階段中八個時間點的實驗室檔案、ogmini 的檔案、合成檔案，以及 notepad_parser 本身的範例，其中較大的範例未收錄於 Juntei 的測試中。比較的 1,541 個值全都與 Juntei 的一致：索引標籤類型、路徑、大小、檔案時間（依 notepad_parser 的顯示方式精確到秒）、SHA-256、編碼、行尾符號、套用編輯區塊後的文字、區塊數量，以及沒有狀態檔案之索引標籤的選取範圍與設定。

實驗室檔案來自 VM 上 Windows 11 的記事本 11.2609，以按鍵操作。每個檔案索引標籤保存的時間都與檔案的上次寫入時間相同，精確到 100 奈秒，無論該時間是在記事本開啟檔案之前設定的，還是記事本本身儲存後留下的；而每個索引標籤重播後的文字，都與輸入的內容相符。

## 資源回收筒 { #recycle-bin }

`parse-file recycle-bin` 是 Juntei 自有的剖析器。在 [rifiuti2](https://github.com/abelcheung/rifiuti2)
的公開樣本上，rifiuti2 能讀取的每一筆記錄，其刪除時間（精確到秒，與 rifiuti2 的顯示方式相同）、
大小與路徑都一致：共 25 筆記錄，來自三個存放 Windows Vista 與 Windows 10 `$I` 檔案的資料夾。
Juntei 也能讀取 rifiuti2 拒絕處理的內容：混用兩種 `$I` 版本的資料夾、
沒有路徑的 `$I` 標頭，以及遭截斷的記錄，並逐一回報其損毀情形。
Plaso 測試資料中的 `$I` 檔案，得出的時間、大小與路徑都與 Plaso 測試的預期值相同。

## RDP 點陣圖快取 { #rdp-bitmap-cache }

`parse-file rdp-cache` 是 Juntei 自有的剖析器。在 CODE BLUE 2026 CTF 收集資料的六台主機之一 kofu 上，其三個
`Cache????.bin` 檔案中的 1,911 個圖塊，每一個都與 [bmc-tools](https://github.com/ANSSI-FR/bmc-tools) 產生的
影像逐像素相同。ApoorvCTF 2025「Phantom Connection」題目公開的 `Cache0000.bin` 中的 1,980 個圖塊也是如此，
其中 105 個為 64 × 48 像素。bmc-tools 將每個圖塊都當成 64 像素寬來讀取，因此位於畫面右緣、較窄的圖塊
輸出後會變形；Juntei 則依各圖塊本身的寬度讀取。

目前找不到含有圖塊的公開 `.bmc` 快取：上述樣本與其他 Windows 10 及更新版本的用戶端一樣，只有一個空的
`bcache24.bmc`。因此，`.bmc` 的讀取是以依照該格式建構的檔案來測試：四種色彩深度的未壓縮圖塊、後面接著
較早圖塊尾端的較小圖塊、損毀的槽位，以及 3,000 個隨機產生、以 RLE 壓縮的 16 位元圖塊，涵蓋 MS-RDPBCGR 3.1.9
的每一種指令（order），且沒有任何指令延續超過圖塊第一列的結尾。Juntei 與 bmc-tools 將這 3,000 個圖塊全部
解碼為相同的像素。當某個指令從第一列開始並延續到該列之後時，兩者的結果就會不同：Juntei 遵循規格與
FreeRDP 的解碼器，在整個指令中沿用第一列的規則，而 bmc-tools 則會在指令中途改變規則。

## 縮圖快取 { #thumbnail-caches }

`parse-file thumbcache` 是 Juntei 自有的剖析器。另一套為此比較而以 Python 撰寫、與 Juntei 不共用任何程式碼的
獨立讀取實作，在各種格式版本的快取中，對 830 個項目與索引項目的每一個欄位（共 18,234 個欄位）都讀取到相同的值。
這些快取包括：DFIR Artifact Museum 的 Windows 10 與 Windows 11 快取、[dissect.thumbcache](https://github.com/fox-it/dissect.thumbcache)
的 Windows Vista、7、8.1、10 與 11 測試快取、dfirlabs 的 [Greendale 範例](https://github.com/dfirlabs/greendale-specimens)中的
Windows 7 快取、Windows 11 版本 26H2 在實驗室 VM 上為測試用影像建立縮圖前後所寫入的快取，以及 Windows Vista 至 11 的
合成快取。Windows 寫入的快取中，每一個標頭與資料的總和檢查碼都相符，也沒有從中擷取（carving）出任何項目。
Juntei 的測試包含 Museum 的 Windows 11 快取、實驗室 VM 上三張測試影像的項目，以及合成快取，並包含損毀的檔案。

以獨立程式執行的 dissect.thumbcache 讀取到相同的 820 個項目，其快取 ID、識別碼、副檔名與影像的 SHA-256 都相同；
它不讀取 Windows 8 的快取（格式版本 30）。它也讀取到相同的索引項目，但 Windows 8.1 的索引除外：它讀取每個槽位時
都晚了 4 個位元組，因此它在其中讀到的快取 ID 含有旗標位元組，而它從自己的 Windows 8.1 測試索引讀到的 51 個快取 ID，沒有
一個是旁邊快取中某個項目的 ID。Juntei 從位移 120 開始讀取槽位：槽位數量與檔案大小決定了槽位位於該處，而從該處
讀取時，槽位的位移會指向具有相同快取 ID 的項目。目前沒有 Windows 8 寫入的快取可用；合成快取依循 libwtcdb 的說明。

這些快取 ID 就是 Windows Search 所保存的 ID。在實驗室 VM 上，Windows 透過其縮圖 API（`IThumbnailCache`）傳回的
縮圖 ID 與檔案的 `System.ThumbnailCacheId`，都是其項目的 `CacheID` 值，而該 VM 的 `Windows.db` 中有 13 個項目
連結到其快取。依[將縮圖連結到其檔案](../artifacts/thumbcache.md#link-a-thumbnail-to-its-file)所述的方法，Museum 的
Windows 11 與 Windows 10 索引分別連結 7 個與 8 個項目（後者的正常關閉副本與 dirty 副本皆然），Greendale 的
Windows 7 索引則連結 5 個。

## ShimCache { #shimcache }

[ys-shimcache-parser](https://github.com/Yamato-Security/ys-shimcache-parser) 是
Security Ronin 的
[shimcache-forensic](https://github.com/SecurityRonin/shimcache-forensic) 之維護分支，並加入了登錄區與
交易記錄的支援。在 20 個公開的 `SYSTEM` 登錄區（24 個控制集與 7,290 個項目）以及 17 個
獨立的 AppCompatCache 值上，每個項目的路徑、時間、執行旗標、旗標與
位置都與參考剖析器的輸出一致。

## Microsoft Defender 隔離資料 { #microsoft-defender-quarantine }

[ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser) 是
Sootmark 的
[defender](https://github.com/Sootmark/defender) crate 之維護分支。由剖析器的測試工具以 Defender
格式寫入的隔離資料夾，可由獨立的
`dissect.target` 隔離資料讀取器一致地解碼。

## Microsoft Defender 防護記錄檔 { #microsoft-defender-protection-logs }

`parse-file defender-logs` 以同一個剖析器的 `read_mplog` 讀取這些記錄檔。在 DFIRArtifactMuseum 的三份公開防護記錄檔上，
此剖析器讀取了 Intrinsec 的 [mplog_parser](https://github.com/Intrinsec/mplog_parser) 所讀取的每一列，以及該工具遺漏的項目。
Juntei 的測試會從記錄檔本身的文字計算每一種項目的數量，並檢查剖析器讀取的每一個值都位於某個欄位或 `Details` 中。

## 遠端存取工具記錄檔 { #remote-access-tool-logs }

`parse-file remote-access` 會自行讀取這些工具的文字記錄檔。來自 DLEAPP 實驗室資料的 Windows 11 上的
AnyDesk 9.8.3 與 Ubuntu 上的 AnyDesk 8.1.0，產生了 DLEAPP 預期的每一筆連線資料列、傳輸資料列與追蹤事件，
且行號與時間皆相同；只有兩筆命令列不同，差異在於 Juntei 會移除的尾端空格。來自 plaso 測試檔案的
TeamViewer 15.50.5，其連線清單產生了與 plaso 相同的值，其記錄檔則產生了與 plaso 相同的 1,013 筆項目；
以其 `Start:` 行的時區偏移換算後，記錄檔中的工作階段與傳入連線的開始與結束相符。測試也會針對相同的
要求，將 AnyDesk 的連線清單與其追蹤記錄檔比對。找不到可以公開的真實 Atera 或 ScreenConnect 檔案：它們的
測試使用依 Synacktiv、JPCERT/CC 與趨勢科技公開的記錄行（Atera）以及 .NET 設定格式（ScreenConnect）撰寫的檔案。

## 排程工作檔案 { #scheduled-task-files }

`parse-file scheduled-tasks` 依照 Microsoft 的工作排程器結構描述自行讀取 XML。為了比較而以 Python 的 ElementTree 另外撰寫的獨立讀取程式，在 DFIR Artifact Museum 的 Windows 10 與 Windows Server 2022 電腦上全部 204 個工作檔案中，對註冊資訊、設定、觸發程序（含每個邊界的基準）、主體與動作的值，共 5,976 個欄位，都得到與 Juntei 相同的結果；CSV 輸出也與 JSONL 保有相同的值。合成的測試檔案涵蓋每種觸發程序與動作類型、每項設定、兩種位元組順序的 UTF-16、UTF-8、填補、未知元素與損毀的檔案；ElementTree 會拒絕讀取損毀的檔案，因此測試會檢查 Juntei 從中保留了什麼。

工作排程器 1.0 的 `.job` 檔案依照 Microsoft [MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18) 第 2.4 節讀取，並以 plaso 的 `winjob` 剖析器作為第二個參考依據。為了比較而僅依規格以 Python 的 `struct` 模組另外撰寫的獨立讀取程式，會讀取固定長度區段的每個欄位、上次執行時間、字串、使用者資料與保留資料、每個觸發程序的值（含每種觸發程序類型的日、週與月），以及工作簽章。它的 `SCHED_*` 名稱取自 Microsoft 的工作排程器錯誤與成功常數清單，該清單與 Juntei 的表格有相同的 43 個名稱。在 plaso 的 Windows 7 測試檔案 `wintask.job` 與 17 個含 `.job` 內容的合成檔案上，全部 3,181 個欄位都得到相同的值，CSV 輸出也與 JSONL 保有相同的值（792 個儲存格）。`wintask.job` 也得到 plaso 測試所預期的值：上次執行於 2013-08-24 12:42:00.112、自 2013-07-12 15:42 起且沒有結束日期的每日觸發程序，以及程式、參數與作者 `Brian`。合成檔案涵蓋 Windows Vista、7、8、8.1 與 10 的產品版本、每個欄位與觸發程序類型、狀態代碼、工作簽章、未知的版本與值、指向檔案外的位移、比檔案還長的字串、超出檔案所能容納的觸發程序數量、300 個觸發程序，以及被截斷的檔案。在 3,000 份隨機變更、插入或截掉位元組的副本上，對於仍含有工作的 2,952 份副本，兩種讀取在全部 280,413 個欄位上都一致，而且 Juntei 能讀完每一份副本而不中斷。規格稱為觸發程序陣列大小的欄位，Juntei 會依照 Windows 的寫法與 plaso 的讀法，當作觸發程序的數量讀取。找不到其他以相容授權公開的 `.job` 檔案（DFIR Artifact Museum 只有工作 XML）。

## Windows 防火牆記錄檔 { #windows-firewall-logs }

`parse-file firewall` 會依每個記錄檔的 `#Fields` 標頭自行讀取記錄檔。為了比較而以 Python 另外撰寫、與 Juntei 不共用任何程式碼的獨立讀取程式，在 16 個測試記錄檔全部 530 筆記錄的每個欄位（11,660 個欄位）上，無論是 CSV、JSON 或 JSONL 輸出，都得到相同的值，每筆記錄的問題數量也相同。這些記錄檔包括 Windows 11 版本 26H2 在實驗室 VM 上寫入的三個記錄檔（含一行 `INFO-EVENTS-LOST` 的目前記錄檔，以及來自不同次輪替的兩個 `pfirewall.log.old` 檔案，其中一個含有 NUL 填補；所有位址皆已替換）、17 欄位配置的 plaso 公開測試記錄檔，以及合成記錄檔，涵蓋 Windows Vista 到 Windows 10 的配置、其他欄位順序與時間格式、重複與缺少的標頭，以及損毀的行。plaso 的記錄檔產生了 plaso 測試所預期的 15 筆項目，以及測試針對其中一筆檢查的全部十個值：時間、兩端的位址與連接埠、大小、TCP 旗標，以及序號、確認號碼與視窗大小。Juntei 的測試也會將 Windows 11 記錄檔的每筆記錄與其所在行的欄位比對。

## 網頁伺服器存取記錄檔 { #web-server-access-logs }

`parse-file web-access-logs` 依照 Apache httpd 的 mod_log_config、Nginx 的記錄模組與 Tomcat 的 AccessLogValve 所記載的格式，自行讀取記錄檔。測試用的記錄檔包括：plaso 的 Apache 測試記錄檔、DFIR Artifact Museum 的一份 Nginx 記錄檔、Apache httpd 2.4.71、Nginx 1.30.6 與 Apache Tomcat 10.1.63 為測試寫入的記錄檔（以 common 與 combined 格式、Apache 的 `vhost_common`、Debian 的 `vhost_combined`、Nginx 的 `main`，以及含額外欄位之格式寫成的十個記錄檔），以及合成檔案。伺服器寫入的記錄檔包含相同的 29 筆要求，其中有攻擊，也有各伺服器所寫入的跳脫字元。合成檔案涵蓋罕見的變體、損毀的行、輪替與 gzip 壓縮的副本，以及不是存取記錄檔的檔案。

為了比較而以 Python 另外撰寫的獨立讀取程式，以依所記載格式建立的規則運算式比對每一行，並依各伺服器原始碼中的跳脫規則解碼。在 23 個存取記錄檔共 391 行中，它找出相同的 11 行非存取記錄行，並在其餘 380 行的每一行中得到相同的 18 個值（共 6,840 個值），CSV 輸出也與 JSONL 保有相同的值（9,384 個儲存格）。plaso 的 Apache 測試記錄檔得到 plaso 測試所預期的 14 筆項目與其值；Juntei 也保留了 plaso 以警告略過的第 8 行，並解碼 plaso 保留原樣的 `\"`。

在 Sigma 掃描方面，每個檔案的要求都被寫入具有相同欄位的 IIS W3C 記錄檔，再以 `parse-file iis --sigma` 掃描。適用於兩者的 20 條內建偵測規則，在相同的 362 筆要求上產生相同的 148 筆警示。在 3,000 份隨機變更、插入或截掉位元組的測試檔案副本上，Juntei 讀完了每個檔案而不中斷。

## 從登錄檔衍生的跡證 { #registry-derived-artifacts }

[ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser) 會與
[yarp](https://github.com/msuhanov/yarp) 比較已配置的機碼、值、dirty 登錄區的交易重播、
可用 cell 復原、cell slack、登錄區 bin 之外的資料，以及因重播而被移除或取代的記錄。
各跡證特定的比較包括：

- 來自 Windows 7 與 dirty Windows 11 `SYSTEM` 登錄區的服務、值與失敗動作；
- 在九個公開 `NTUSER.DAT` 登錄區上，以 yarp 與 libfwsi 解碼的 RecentDocs；
- 在涵蓋 Windows 7–11、Server 2012 R2 與 Server 2022 的七個公開 `SOFTWARE` 登錄區上，
  以 yarp 獨立解碼的排程工作；以及
- 在七個公開 `SAM` 登錄區上，與 `dissect.target` 比較的 SAM 帳戶結構。

完整的參考工具、格式研究、規格與公開證據來源清單，請參閱[致謝](../acknowledgements.md)。

## WMI 存放庫 { #wmi-repository }

已使用 Windows 7、Windows 10 22H2、Windows 11、Windows Server 2016 和 2019 的資料測試。

在三個公開的 Windows 7 存放庫中，全部 5,936 個索引執行個體都與修正後的 python-cim 參考結果相符，包括命名空間、類別、24,356 個屬性值及精確至微秒的兩個標頭時間。內嵌物件依位移比對。

[Mandiant FLARE, Windows 7](https://github.com/mandiant/flare-wmi/tree/b0a5a094ff9ca7d7a1c4fc711dc00c74dec4b6b1/python-cim/tests/repos/win7) · [Sootmark WMI, python-cim](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)

```bash
cargo test --locked --test wmi_repository_cli
```
