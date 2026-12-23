# CryptnetUrlCache { #cryptneturlcache }

## 快取記錄了什麼 { #what-the-cache-records }

CryptoAPI 會將它依 URL 下載的內容快取在磁碟上：憑證撤銷清單（CRL）、OCSP 回應、簽發者憑證，以及
Windows Update 的憑證信任清單。每個帳戶都有自己的快取。`certutil -urlcache` 也使用同一個快取，因此
攻擊者以 `certutil -urlcache -f <URL> <file>` 下載的檔案，除了留在其儲存路徑之外，也會以其來源 URL
留在這個快取中。

每個項目由兩個同名的檔案組成：

- **`MetaData\<name>`**：116 位元組的標頭，接著是以 UTF-16LE 編碼的 URL 與伺服器的 ETag。標頭包含
  最後同步時間、內容大小，以及 Microsoft 在 `wincrypt.h` 中記載的三個結構：
  `CRYPTNET_URL_CACHE_PRE_FETCH_INFO`（物件類型、預先擷取狀態，以及 CRL 或 OCSP 回應的 this-update
  與 next-update 時間）、`CRYPTNET_URL_CACHE_FLUSH_INFO`（項目何時可被移除）與
  `CRYPTNET_URL_CACHE_RESPONSE_INFO`（HTTP Last-Modified 時間、max-age 與 ETag）。
- **`Content\<name>`**：下載的位元組，未經任何更動。

檔名是以 UTF-16LE 編碼之 URL 的大寫 MD5。OCSP 回應的檔名前面還有第二個雜湊：
`<hash>_<MD5 of the URL>`。

<span class="evidence-strength">最佳結論：</span>以該快取所屬帳戶執行的某個處理程序，曾在最後同步時間
下載該 URL，或檢查其快取副本是否仍為最新。Content 檔案即伺服器所傳回的內容。快取不會記錄是哪個程式
發出了要求。

## 位置與收集 { #location-and-collection }

```text
C:\Users\<user>\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Users\<user>\AppData\Local\Packages\<package>\AC\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\System32\config\systemprofile\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\SysWOW64\config\systemprofile\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\ServiceProfiles\LocalService\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\ServiceProfiles\NetworkService\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
```

`Packages` 路徑是應用程式容器的快取，屬於 Microsoft Store 應用程式或內建應用程式。請收集每個快取的
兩個子資料夾。只有 MetaData 檔案時，可以得知 URL 與時間，但無法取得下載的內容。目錄輸入與
`auto-parse` 會找出每個 `CryptnetUrlCache` 資料夾；以其他名稱複製的資料夾，只要含有 `MetaData` 或
`Content` 子資料夾，也會被讀取。Kumade 預設會收集每個設定檔的 `AppData\LocalLow` 快取，包括 SYSTEM
與各服務帳戶的快取。

## 分析注意事項 { #analyst-cautions }

- **大多數項目是 Windows 本身的憑證檢查。** CRL、OCSP 回應、簽發者憑證，以及來自
  `ctldl.windowsupdate.com` 的信任清單 CAB，在每部電腦上都會出現。請先查看內容不是憑證資料的下載。
  摘要會列出這些下載：也就是 ASN.1（DER）、PEM 與空白內容，以及信任清單物件類型的 CAB 以外的所有下載。
- **只保留最後一次同步。** 再次下載相同的 URL 會取代該項目，因此最後同步時間是最近一次的下載或
  重新驗證，而不是第一次。查詢字串不同就是不同的 URL，也是不同的項目。
- **帳戶代表快取的擁有者，而非使用者的操作。** 使用者執行的 `certutil` 會寫入該使用者的快取。以
  SYSTEM 身分執行時（例如從服務或排程工作執行），則會寫入 `systemprofile`。以 LocalService 或
  NetworkService 身分執行的服務會寫入各自的快取。Juntei 會將帳戶放在 `Profile`，並將應用程式容器的
  套件放在 `Package`。
- **項目可能被刪除。** `certutil -urlcache <URL> delete` 會移除一個項目，
  `certutil -urlcache * delete` 則會移除所有項目。Windows 會為每個項目寫入 Content 檔案，即使內容為空
  也一樣；因此，缺少 Content 檔案的 MetaData 檔案，表示內容是事後被移除的（手動移除，或遭防毒軟體
  隔離）。Juntei 會保留這類項目，並在 `Problems` 中說明。缺少 MetaData 檔案的 Content 檔案也會連同其
  雜湊一併回報。
- **伺服器的時間描述的是伺服器上的檔案。** `LastModified`、ETag、`ThisUpdate`、`NextUpdate` 與
  `PublishTime` 來自伺服器或下載的物件。它們可以將存放在其他位置的相同酬載關聯起來，但並不代表
  電腦上的活動。
- **時間為 UTC。** 所有時間都是 UTC 的 FILETIME。
- **檔名不是其 URL 的 MD5**，表示檔案曾被重新命名，或是由 CryptoAPI 以外的程式放置。此時
  `NameMatchesURL` 為 `false`，並由 `Problems` 說明。

## 使用 Juntei 剖析 { #parse-with-juntei }

```text
Usage: juntei parse-file cryptnet-url-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find CryptnetUrlCache folders
  -f, --file <FILE>      Parse one MetaData file (and its Content file)

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file cryptnet-url-cache -d evidence/ -o cryptnet-url-cache.csv
juntei parse-file cryptnet-url-cache -d evidence/ -t jsonl | jq 'select(.ContentKind == "PE")'
juntei parse-file cryptnet-url-cache -f CryptnetUrlCache/MetaData/42144B09D3FB4C625C8B9515846C4CD0
```

CSV 是預設檔案格式。指定 `-t csv`、`-t json` 或 `-t jsonl` 而不指定 `-o` 時，記錄會寫至標準輸出。兩個選項
都不指定時，只顯示摘要：依帳戶計算的快取與項目數量、物件類型與內容種類、不是憑證資料的下載，以及缺少
Content 檔案的項目。加入 `-C` 可覆寫現有輸出。即使使用 `-C`，輸出也絕不會寫入並覆蓋任何一個輸入檔案。

Juntei 會為每個項目寫入一筆記錄，依路徑順序逐一處理各快取，再依檔名排序。使用 `-f` 時，會從 MetaData
資料夾旁的 `Content` 資料夾讀取 Content 檔案。損毀不會中斷執行：MetaData 檔案短於其標頭、URL 或 ETag
超出檔案結尾，或標頭為其他配置時，仍會保留可讀取的部分，並由 `Problems` 說明問題所在。

## 輸出欄位 { #output-fields }

| 欄位 | 判讀 |
|---|---|
| `LastSyncTime` | Windows 最後一次下載該 URL 或檢查其快取副本的時間（UTC，RFC 3339）。缺少 MetaData 檔案的 Content 檔案則為空。 |
| `URL` | 依要求原樣的 URL，包含其查詢字串。 |
| `Host` | URL 的主機名稱或位址。 |
| `Profile` | 快取所屬的帳戶：`Users` 或 `ServiceProfiles` 下的資料夾、`SYSTEM` 或 `SYSTEM (SysWOW64)`。無法從路徑得知時為空。 |
| `Package` | 位於 `Packages\<package>\AC` 下的快取所屬的應用程式容器套件。 |
| `ObjectType` | `None`（一般下載，例如來自 `certutil -urlcache`）、`Blob`、`CRL`、`OCSP`、`AutoRootCab`、`DisallowedCertCab` 或 `PinRulesCab`（Windows Update 的信任清單），或 `Unknown (n)`。 |
| `ContentKind` | 依 Content 檔案開頭位元組判斷的種類：`PE`、`ELF`、`CAB`、`ZIP`、`7z`、`RAR`、`GZIP`、`OLE`、`PDF`、`PEM`、`ASN.1`（一個與檔案同樣大小的 DER 結構）、`Text`、`Data` 或 `Empty`。沒有 Content 檔案時為空。 |
| `ContentSize` | MetaData 檔案所記載的內容大小；沒有 MetaData 檔案時則為 Content 檔案的大小。 |
| `MD5`、`SHA1`、`SHA256` | Content 檔案的雜湊。 |
| `ETag` | 伺服器所傳送的 ETag 原樣，包含其引號。 |
| `LastModified` | 伺服器的 `Last-Modified` 標頭（UTC）。 |
| `MaxAge` | 伺服器的 `Cache-Control: max-age`，以秒為單位。 |
| `ResponseType` | `HTTP`；未保留 HTTP 回應詳細資料時為 `None`。 |
| `ResponseFlags` | 快取副本曾與伺服器核對時為 `Validated`，其他旗標則以十六進位表示。 |
| `ThisUpdate`、`NextUpdate` | CRL、OCSP 回應或信任清單的 this-update 與 next-update 時間（UTC）。 |
| `PublishTime` | 信任清單的發布時間（UTC）。 |
| `PreFetchStatus` | Windows 在背景重新整理 CRL、OCSP 回應或信任清單的狀態：`Pending`、`OCSP offline`（錯誤 4304）、`Unchanged`（錯誤 4350）、`Invalid content`（錯誤 13）或 `Error n`。一般下載為空。 |
| `ExpireTime` | Windows 可以移除該項目的時間（UTC）。 |
| `FlushExemptSeconds` | `Default`（`CryptnetDefaultFlushExemptSeconds` 登錄值，未變更時為 28 天）、`Disabled`（永不移除）或秒數。 |
| `ProxyID` | Windows 從回應的 `Via`、ETag 與 `Last-Modified` 標頭計算出的 MD5 雜湊的一部分，以十六進位表示。為零時為空。 |
| `NameMatchesURL` | 檔名（去除任何 `<hash>_` 之後）是否為該 URL 的 MD5。 |
| `SourceFile` | MetaData 檔案，為相對於輸入目錄的路徑。 |
| `ContentFile` | Content 檔案，為相對於輸入目錄的路徑。 |
| `Problems` | 遺失或損毀的檔案、不相符的大小或名稱，或不是有效 UTF-16 的文字。請勿隱藏。 |

JSON 與 JSONL 保留相同的欄位：`ContentSize` 與 `MaxAge` 為數字，`NameMatchesURL` 為布林值，`Problems`
為清單，空值為 `null`。

## 時間軸行為 { #timeline-behavior }

`auto-parse` 會將記錄儲存為 `NetworkActivity/CryptnetUrlCache.csv`（或 `.json`／`.jsonl`），並加入合併的
`-j` 時間軸。`super-timeline` 會在每個項目的 `LastSyncTime` 產生一個事件
`CryptnetUrlCache download or revalidation`，以 URL 作為路徑，並以快取所屬的帳戶作為使用者。伺服器的
時間則保留在詳細資料中。

## 調查策略 { #investigation-strategy }

1. 閱讀摘要中不是憑證資料的下載清單：依 URL 擷取的執行檔、指令碼、壓縮檔與文件。
2. 尋找來自 IP 位址或陌生主機的一般下載（`ObjectType` 為 `None`），以及 SYSTEM 與各服務帳戶快取中的
   項目。
3. 在威脅情資與磁碟上搜尋這些雜湊：已儲存的副本可能已被重新命名或刪除，但快取中仍保有它。
4. 將最後同步時間與 `certutil.exe` 的處理程序建立事件（Security 4688 或 Sysmon 1）以及 Prefetch 比較，
   並檢查缺少 Content 檔案的項目。

## 測試過的版本 { #tested-versions }

沒有任何公開的資料集包含 CryptnetUrlCache 檔案，因此測試使用依 Windows 所用配置寫入的合成快取：使用者、
應用程式容器、SYSTEM 與 NetworkService 的快取、`certutil` 式的下載、CRL、OCSP 回應、信任清單 CAB、一個
缺少 Content 檔案的項目、一個缺少 MetaData 檔案的 Content 檔案，以及損毀的 MetaData 檔案。AbdulRhman
Alfaifi 的 CryptnetURLCacheParser 從這些快取中讀取到相同的 URL、時間、大小、ETag 與 MD5。此配置也已在
不公開的真實快取上驗證過。

## 延伸資訊 { #further-details }

- [網路](networks.md)：網路設定檔與介面
- [Prefetch](prefetch.md)：`certutil.exe` 的執行時間
- [Microsoft: CRYPTNET_URL_CACHE_PRE_FETCH_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_pre_fetch_info)
- [Microsoft: CRYPTNET_URL_CACHE_FLUSH_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_flush_info)
- [Microsoft: CRYPTNET_URL_CACHE_RESPONSE_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_response_info)
- [Microsoft: certutil](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/certutil)
- [CryptnetURLCacheParser](https://github.com/AbdulRhmanAlfaifi/CryptnetURLCacheParser)
