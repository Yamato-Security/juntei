# 網頁存取記錄檔 { #web-access-logs }

## 記錄檔記錄了什麼 { #what-the-logs-record }

Apache httpd、Nginx 與 Apache Tomcat 會為每筆要求在存取記錄檔中寫入一行。在 Windows 上，它們可能隨 XAMPP 或 WampServer 安裝、來自 Apache Lounge 與 nginx.org 的建置版本，或是內含 Tomcat 的 Java 應用程式的一部分。大多數安裝都沿用預設格式，而這些格式都是 Common Log Format 的變體：

```text
203.0.113.10 - analyst [26/Dec/2026:23:06:35 +0900] "GET /private/ HTTP/1.1" 200 42
host ident user [time] "request line" status bytes
```

- **Common**（Apache 與 Tomcat 中的 `common`）：用戶端位址、ident（幾乎都是 `-`）、HTTP 驗證使用者、附有伺服器 UTC 時差的時間、要求行、狀態與回應本文的大小。
- **Combined**（三種伺服器都有的 `combined`）：與 Common 相同，後面再加上以引號括住的 `Referer` 與 `User-Agent` 標頭。
- **虛擬主機**：Apache 的 `vhost_common` 與 Debian 的 `vhost_combined` 會在行首加上網站名稱或 `name:port`。
- **額外欄位**：自訂格式在這些欄位之後加入的任何內容。例如處理時間、mod_logio 的位元組數，以及 Nginx Windows 版 `nginx.conf` 的 `main` 格式所加入的轉送位址（`"$http_x_forwarded_for"`）。

<span class="evidence-strength">最佳結論：</span>位於記錄位址的用戶端在記錄的時間將記錄的要求行傳送給伺服器，而伺服器以記錄的狀態與大小回應。記錄檔不會顯示要求本文，也不會顯示應用程式如何處理該要求。

## 位置與收集 { #location-and-collection }

```text
C:\xampp\apache\logs\access.log
C:\xampp\tomcat\logs\localhost_access_log.<date>.txt
C:\wamp64\logs\access.log
C:\Apache24\logs\access.log
C:\Program Files\Apache Software Foundation\Apache2.4\logs\access.log
C:\nginx-<version>\logs\access.log
C:\Program Files\Apache Software Foundation\Tomcat <version>\logs\localhost_access_log.<date>.txt
```

管理員經常將記錄檔移到其他磁碟機，或以網站名稱命名，因此 Juntei 依內容辨識存取記錄檔。目錄輸入與 `auto-parse` 會讀取每個名稱看似記錄檔之檔案的前 16 KiB：`.log` 檔案及其輪替副本（`access.log.1`、`access.log.2.gz`），或名稱含有 `access`、且沒有副檔名、副檔名為 `.txt` 或帶有輪替編號或日期的檔案（`access_log`、`ssl_access_log-20261226`、`localhost_access_log.2026-12-26.txt`）。只有在前 16 行中至少有一行是存取記錄行、且不少於一半是存取記錄行時，才會讀取該檔案，因此錯誤記錄檔、IIS 記錄檔與其他 `.log` 檔案都不會受到影響。gzip 壓縮的副本也以相同方式讀取。其他名稱的記錄檔請使用 `-f`。

伺服器依檔名（`nginx_access.log`、`tomcat_access.log`、Tomcat 的 `<prefix>_access_log.<date>.txt`）判斷，或依其上方四層資料夾中最近一個標示伺服器的資料夾（`xampp\apache`、`Apache24`、`nginx-1.30.6`、`Tomcat 10.1`、`apache-tomcat-10.1.63`、`wamp64`、`/var/log/nginx`、`/var/log/httpd`）判斷。位於其他資料夾、名稱也不同的記錄檔仍會被讀取，但 `Server` 為空。

請收集整個 `logs` 資料夾，包括輪替與壓縮的副本。從磁碟映像檔剖析時，會從伺服器資料夾複製名稱含有 `access` 的檔案，以及任何名稱符合上述名稱之一、且開頭是存取記錄的其他檔案。

Juntei 也會檢查帶日期的輪替記錄檔，例如 `access.log-20261226.gz`。若第一筆請求超過取樣範圍，Juntei 會先檢查開頭，並在解析時驗證完整記錄。

## 分析注意事項 { #analyst-cautions }

- **用戶端位址是連線的位址。** 在反向 Proxy 或負載平衡器後方，除非伺服器已設定為記錄轉送位址（mod_remoteip、Nginx 的 realip 模組或 Tomcat 的 `RemoteIpValve`），否則記錄的是 Proxy 的位址。轉送位址來自任何用戶端都能傳送的標頭。
- **時間是要求時間，不是寫入時間。** Apache 與 Tomcat 記錄要求抵達的時間，Nginx 則記錄要求結束的時間。每一行都在要求結束時寫入，因此耗時較長的要求，可能以較早的時間出現在較晚要求的後面。重建事件順序時，請依 `Timestamp` 排序，而不是依行的順序。
- **使用者名稱是用戶端所傳送的。** `User` 是 HTTP 驗證使用者。狀態為 `401` 時，它只是用戶端嘗試的名稱，並非經過驗證的帳戶。
- **記錄檔沒有要求本文。** 對 Web Shell 的 POST 只會顯示其路徑與查詢。請尋找檔案本身，以及由伺服器帳戶建立的處理程序。
- **狀態與大小描述的是回應。** `404` 或 `400` 代表攻擊沒有到達頁面，並不代表什麼事都沒發生。在 `common` 與 `combined` 中，`BytesSent` 是本文大小（沒有本文時為 `-`）；格式記錄 `%O` 時，則是包含標頭的大小。
- **跳脫字元會被解碼。** 伺服器會將引號、反斜線與不是可列印 ASCII 的位元組寫成跳脫字元：Apache 為 `\"`、`\\` 與 `\xhh`，Nginx 為 `\xHH`（引號為 `\x22`），Tomcat 為 `\"`、`\\` 與 `\uXXXX`。Juntei 會將其解碼：組成 UTF-8 的跳脫位元組會變成字元，控制字元與不是 UTF-8 的位元組則寫成 `\xhh`。因此，值中的 `\x41` 可能是用戶端傳送的文字，也可能是解碼後的位元組。`Raw` 保留記錄時的原始行。
- **二進位的要求行不是 HTTP。** 像 `\x16\x03\x01...` 這樣的要求行，是傳送到未加密 HTTP 連接埠的 TLS 交握：來自掃描器或設定錯誤的用戶端。
- **伺服器名稱來自檔名與資料夾名稱。** 它決定要套用哪些伺服器專用的 Sigma 規則。對於曾被重新命名或移動的記錄檔，請檢查 `Server`。

## 使用 Juntei 剖析 { #parse-with-juntei }

```text
Usage: juntei parse-file web-access-logs <INPUT> -o <DIR> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find access logs
  -f, --file <FILE>      Parse one access log (plain text or gzip)
      --computer <NAME>  Computer name for the Comp column

Output:
  -o, --output <DIR>        Save the result tables
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Replace existing result tables

Sigma:
      --sigma               Scan the requests with the bundled webserver rules
      --sigma-rules <PATH>  Also load webserver rules
      --rule-notices        Print the bundled rules' credits and licenses
```

```bash
juntei parse-file web-access-logs -d evidence/ -o web-logs --sigma
juntei parse-file web-access-logs -f access.log.2.gz -o web-logs -t jsonl
juntei parse-file web-access-logs -d C/nginx/logs -o web-logs --sigma-rules local-rules
```

Juntei 會將 `WebAccessLogs-Requests` 寫入輸出目錄；使用 `--sigma` 或 `--sigma-rules` 時，還會寫入 `WebAccessLogs-SigmaAlerts`。預設格式為 CSV，也可用 `-t` 選擇 JSON 或 JSONL。加入 `-C` 可取代現有的資料表。即使使用 `-C`，輸出也絕不會寫入並覆蓋任何一個輸入檔案。摘要會依伺服器列出記錄檔數量、要求數量、不是存取記錄行的行數，若有掃描，還會列出規則及其比對結果數量。

每一行會成為一筆資料列，依路徑順序逐一處理檔案，再依行的順序處理。單憑一行無法判斷是否以虛擬主機開頭時（例如網站與用戶端都是主機名稱），會由檔案的前 64 行決定。不是存取記錄行的行也會保留其資料列，時間為空，並附上 `Raw` 與 `Problems` 中的原因。讀取時有問題的行，例如含有伺服器未跳脫之引號的要求，或缺少結尾引號的使用者代理程式，會保留已讀取的內容並說明問題所在。超過 1 MiB 的行會回報而不讀取。損毀的 gzip 檔案會保留損毀處之前的行，且執行會以錯誤結束。

## Sigma 規則 { #sigma-rules }

`--sigma` 會以內建[網頁伺服器規則](https://github.com/Yamato-Security/iis-sigma-rules)中非 IIS 專用的規則掃描每筆要求：沒有 `service` 的規則，或 service 為 `apache`、`nginx` 或 `tomcat` 且對應該伺服器之記錄檔的規則。內建規則中有 21 條適用（20 條偵測規則與 1 條關聯規則）：SigmaHQ 的一般網頁伺服器規則（SQL 隱碼攻擊、跨網站指令碼、範本注入、路徑周遊、Java 與 JNDI 酬載、Web Shell 與 ReGeorg 字串、Windows 路徑、原始碼與 8.3 短檔名探測、偵察工具的使用者代理程式，以及 F5 iControl 端點），以及社群的 NemesIIS 與 IIS2Bleed 路徑規則。IIS 服務專用的規則，例如 Yamato Security 的 IIS 路徑周遊、強制瀏覽與密碼猜測規則，則不會套用。有三條規則讀取存取記錄檔所沒有的 `sc-win32-status`，因此在這裡永遠不會符合，以其中一條為基礎的 IIS2Bleed 關聯規則也永遠不會觸發。

每筆要求都以規則所使用的 IIS W3C 欄位名稱比對：`c-ip`、`cs-username`、`cs-method`、`cs-uri-stem`、`cs-uri-query`、`cs-version`、`sc-status` 與 `sc-bytes`。含虛擬主機的行會加上 `s-sitename` 與 `s-port`；combined 行會加上 `cs(Referer)` 與 `cs(User-Agent)`。記錄的 `-` 視為 null 值；格式中沒有的欄位則視為不存在。也會加入 `parse-file iis` 的解碼後 URI 檢視，因此同一筆要求無論出現在哪一種記錄檔，規則看到的值都相同。`--sigma-rules` 可加入您自己的規則與關聯規則；其他伺服器的規則不會套用，IIS 專用的規則則會造成錯誤。關聯規則依電腦、伺服器、虛擬主機與連接埠將要求分組；沒有虛擬主機時則依記錄檔資料夾分組。

`--rule-notices` 會輸出內建規則的出處與授權條款文字，與 `parse-file iis` 相同。

在 `auto-parse` 中，兩個解析器共用自訂規則路徑。即使自訂規則只適用於另一種伺服器，此解析器仍會執行內建規則。

## 輸出欄位 { #output-fields }

`WebAccessLogs-Requests`：

| 欄位 | 判讀 |
|---|---|
| `Comp` | 以 `--computer` 指定的電腦名稱（由 `auto-parse` 設定）。 |
| `Timestamp` | 轉換為 UTC 的記錄時間（RFC 3339）。不是存取記錄行的行則為空。 |
| `TimeZoneOffset` | 依記錄原樣的伺服器 UTC 時差，例如 `+09:00`。 |
| `SourceFile`、`SourceLine` | 記錄檔（相對於輸入目錄的路徑）及其中的行號（解壓縮後）。 |
| `Server` | 依檔名或資料夾名稱判斷的 `Apache`、`Nginx` 或 `Tomcat`。名稱無法看出時為空。 |
| `Site` | 虛擬主機，不含其連接埠。 |
| `ClientIP` | 依記錄原樣的用戶端位址或主機名稱。 |
| `Method`、`URIStem`、`URIQuery` | 要求行的方法、路徑與查詢（第一個 `?` 之後），保留記錄時的 URL 編碼。無法拆分要求行時為空。 |
| `Status` | HTTP 狀態。 |
| `ServerPort` | 行首 `name:port` 中的連接埠。 |
| `BytesSent` | 記錄的大小。為 `-` 時為空。 |
| `User`、`Ident` | HTTP 驗證使用者與 ident 欄位。 |
| `UserAgent`、`Referer` | combined 行的標頭。 |
| `HTTPVersion` | 通訊協定，例如 `HTTP/1.1`。HTTP/0.9 要求則為空。 |
| `RequestLine` | 解碼後的完整要求行。 |
| `LogFormat` | `common`、`combined`、`vhost_common` 或 `vhost_combined`。 |
| `ExtraFields` | common 或 combined 欄位之後的欄位，已解碼並去除引號。 |
| `Problems` | 某行不是存取記錄行的原因，或已讀取之行的問題所在。請勿隱藏。 |
| `Raw` | 記錄時的原始行。 |

`WebAccessLogs-SigmaAlerts` 每個規則比對結果一筆資料列：要求的 `Comp`、`Timestamp`、`TimeZoneOffset`、`SourceFile`、`SourceLine`、`Server`、`Site`、`ClientIP`、`Method`、`URIStem`、`URIQuery` 與 `Status`，接著是 `RuleTitle`、`RuleID`、`Level`、`RuleAuthor` 與 `RuleSource`。

JSON 與 JSONL 保留相同的欄位：`SourceLine` 為數字，`ExtraFields` 與 `Problems` 為清單，空值為 `null`。由於這些欄位可能含有任何文字，在 CSV 中 `Problems` 以 `; ` 連接，`ExtraFields` 則寫成 JSON 清單。

## 時間軸行為 { #timeline-behavior }

`auto-parse` 會將資料表儲存為 `NetworkActivity/WebAccessLogs-Requests.csv` 與 `NetworkActivity/WebAccessLogs-SigmaAlerts.csv`（或 `.json`／`.jsonl`），並加入合併的 `-j` 時間軸。其 `--sigma` 與 `--sigma-rules` 選項除了 IIS 記錄檔之外，也會掃描這些記錄檔。`super-timeline` 會在每個 Sigma 比對結果的要求時間加入一個事件，並以規則標題作為時間戳記類型。流量大的伺服器會記錄數百萬筆要求，因此只有指定 `--include-web-requests` 時，才會將要求本身加入為 `Apache HTTP request`、`Nginx HTTP request` 或 `Tomcat HTTP request`。

## 調查策略 { #investigation-strategy }

1. 以 `--sigma` 執行，並從警示著手：依 `ClientIP` 與規則將警示分組，再閱讀這些位址在第一個警示前後發出的每筆要求。
2. 尋找對上傳資料夾中指令碼檔案與陌生頁面的成功要求（`200`），以及同一路徑被一再要求、每次查詢都不同的情況：這些都是 Web Shell 正在被使用的跡象。
3. 篩選 `Problems` 與不是 HTTP 的要求行：掃描器與漏洞利用程式經常傳送伺服器無法讀取的行。
4. 將這些時間與網站根目錄中檔案的建立時間（`$MFT` 與 USN Journal），以及伺服器帳戶啟動的處理程序比較。

## 測試過的版本 { #tested-versions }

測試使用 Apache httpd 2.4.71、Nginx 1.30.6 與 Apache Tomcat 10.1.63 為這些測試以每種預設格式、Apache 的 `vhost_common`、Debian 的 `vhost_combined`，以及含額外欄位的格式寫入的記錄檔，plaso 公開的 Apache 測試記錄檔，DFIR Artifact Museum 的一份公開 Nginx 記錄檔，以及涵蓋罕見變體、損毀的行、輪替與壓縮的副本和不是存取記錄檔之檔案的合成記錄檔。以 Python 另外撰寫的獨立讀取程式與 plaso 的預期值都與 Juntei 一致，而將相同的要求寫成 IIS W3C 記錄檔後，`parse-file iis --sigma` 也產生相同的警示。請參閱 [剖析器驗證](../resources/validation.md)。

## 延伸資訊 { #further-details }

- [IIS W3C 與 HTTPERR 記錄檔](../commands/execution.md#parse-file-iis)：IIS 的相同要求欄位與規則
- [超級時間軸](../commands/super-timeline.md)：以 `--include-web-requests` 加入要求
- [Apache httpd: Log Files](https://httpd.apache.org/docs/2.4/logs.html) 與
  [mod_log_config](https://httpd.apache.org/docs/2.4/mod/mod_log_config.html)
- [Nginx: ngx_http_log_module](https://nginx.org/en/docs/http/ngx_http_log_module.html)
- [Apache Tomcat: Access Log Valve](https://tomcat.apache.org/tomcat-10.1-doc/config/valve.html#Access_Log_Valve)
