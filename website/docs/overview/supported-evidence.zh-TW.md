# 支援的證據類型 { #supported-evidence }

[**72 類，共 295 種鑑識跡證**](#individual-artifacts)

| 證據來源 | Juntei 命令 | 最適合的用途 | 重要限制 |
|---|---|---|---|
| Amcache | `parse-registry amcache` | 檔案清單、路徑、SHA-1、PE 中繼資料、裝置 | 存在不等於執行；發行者並非簽章驗證 |
| NTFS `$MFT` | `parse-ntfs mft` | 檔案、已刪除的記錄、路徑、時間戳記、ADS | 被重複使用的記錄與時間戳記竄改可能造成誤導 |
| NTFS `$LogFile` | `parse-ntfs logfile` | redo／undo 中繼資料、舊名稱與時間戳記、對 USN 日誌的寫入 | 循環保留時間短；中繼資料時間並非交易時間；不進行重播 |
| Prefetch | `parse-file prefetch` | 程式執行、執行次數、最近的執行時間、載入的檔案 | 只保留有限的執行時間歷程 |
| 程式相容性助理記錄檔（Windows 11） | `parse-file pca` | 每個程式的最後一次啟動、附結束代碼的異常結束、遭封鎖的驅動程式與失敗的安裝程式，並附有 Amcache 程式 ID | 只有部分啟動會被記錄（從命令列或排程工作啟動的不會）；啟動時間只是最後一次啟動 |
| .NET CLR 使用記錄檔 | `parse-file clr-usage-logs` | 以各帳戶身分執行過的 .NET Framework 程式的名稱，以及它們載入的 GAC 組件與原生映像 | 檔案中沒有時間（請改看其 `$MFT` 時間）；只在正常結束時寫入，最多一天一次，且在測試過的執行階段組建上，只有設定了某個登錄值時才會寫入 |
| USN 日誌 `$J` | `parse-ntfs usn-journal` | 建立、刪除、重新命名、寫入、歷史路徑 | 循環日誌；記錄的是變更，而非檔案內容 |
| 目錄索引 `$I30` | `parse-ntfs i30` | 目錄中的檔案；殘留於索引 slack 中、可能已刪除或已重新命名之檔案的名稱、時間與大小 | slack 並不完整，也無法說明項目何時被移除 |
| NTFS 開機磁區 `$Boot` | `parse-ntfs boot` | LNK、Jump Lists 與 Prefetch 所記錄的磁碟區序號；幾何資訊與 `$MFT` 位置；可跨主機比較的開機程式碼雜湊值 | 序號可能被變更或重複；開機程式碼不同只是線索，並非 bootkit 的證明 |
| NTFS 安全性描述元 `$Secure:$SDS` | `parse-ntfs secure-sds` | 依 `$MFT` 的 `SID` 取得檔案的擁有者與 ACL；NULL DACL 與寬鬆的 ACL | 擁有者可被變更；ACL 說明誰可以存取，而非誰實際存取過 |
| SRUM | `parse-ese srum` | 各應用程式／使用者的網路與資源使用情形 | 通常為彙總資料；無法作為封包或目的地層級的證明 |
| 使用者存取記錄 (UAL) | `parse-ese ual` | 哪些用戶端位址與帳戶在哪幾天使用了 Windows Server 的角色（檔案共用、Active Directory、DHCP、IIS） | 要求以天為單位計數，而非逐筆記錄；位址可能是 NAT 或 Proxy；dirty 的 `Current.mdb` 會缺少最新的變更 |
| Internet Explorer 與舊版 Edge（WebCache） | `parse-ese webcache` | 造訪過的網頁與在檔案總管中開啟的本機檔案、下載的檔案及其來源、Cookie、快取的檔案及其 HTTP 標頭 | 一筆歷程記錄項目是一個 URL 及其最後一次造訪，而非每一次造訪；不會復原已刪除的項目；dirty 的資料庫會缺少最新的變更 |
| [IIS W3C 與 HTTPERR 記錄檔](../commands/execution.md#parse-file-iis) | `parse-file iis` | 網頁要求、狀態碼、HTTP.sys 錯誤與選用的 Sigma 規則比對結果 | HTTP.sys 可能在要求抵達 IIS 前就拒絕它。符合規則並不能證明攻擊成功。 |
| [Apache、Nginx 與 Tomcat 存取記錄檔](../artifacts/web-access-logs.md) | `parse-file web-access-logs` | 網頁要求及其 UTC 時間與記錄的 UTC 時差、狀態碼、使用者、使用者代理程式與選用的 Sigma 規則比對結果 | 不含要求本文；用戶端可能是 Proxy；符合規則並不能證明攻擊成功。 |
| Windows Search 索引 | `parse-ese windows-search`（`Windows.edb`）、`parse-sqlite windows-search`（`Windows.db`，Windows 11 22H2 及之後版本） | 索引子讀取過的每一個檔案、資料夾、電子郵件與網頁，連同其路徑、大小、擁有者、檔案時間、建立索引的時間、標題、作者、文字摘錄與電腦名稱；自上次編目以來已刪除的項目 | 這些時間是索引子複製的副本；索引顯示的是索引子曾讀取某個項目，而非使用者曾開啟它；dirty 的 `Windows.edb` 會缺少其交易記錄檔中的變更，而未連同其 `-wal` 檔案一起收集的 SQLite 資料庫會缺少其最新的變更 |
| 縮圖快取 | `parse-file thumbcache` | 檔案總管為使用者的圖片、影片、文件與資料夾建立的縮圖，可能在檔案消失後仍然存在：每張影像（以 `--extract` 儲存）、其 SHA-256 與快取 ID（Windows Search 索引會將快取 ID 連結到檔案的路徑）；擷取（carving）出的項目 | 除了 Windows Vista 的來源修改時間之外沒有任何時間；大多數項目不會指名其檔案；磁碟清理可能會清除這些快取 |
| 網頁瀏覽器（Chromium 與 Firefox 系列） | `parse-sqlite browser` | 造訪過的網頁及造訪方式、下載的檔案及其來源、Cookie、在網頁表單中輸入的值；復原已刪除的造訪、下載與表單項目 | 一次造訪可能是重新導向、框架或其他程式開啟的網頁；Chromium 的 Cookie 值經過加密；瀏覽器將已刪除的項目清零或執行檢查點後，這些項目即無法復原 |
| Windows 時間軸（`ActivitiesCache.db`） | `parse-sqlite activities-cache` | 使用者開啟的應用程式與檔案、應用程式的使用時間長度、複製與貼上，以及同步的剪貼簿文字，皆依帳戶區分；復原待上傳的作業與已刪除的活動 | 活動可能是從該帳戶的其他裝置同步而來；只有會回報活動的應用程式才會記下其開啟的檔案；記錄約在 30 天後到期（複製與貼上為 7 天） |
| [Capability Access Manager](../artifacts/capability-access.md)（`CapabilityAccessManager.db`、`CapabilityConsentStorage.db`） | `parse-sqlite capability-access` | 哪些封裝應用程式與傳統型程式使用了相機、麥克風、位置與其他功能，使用的時間（開始與結束）以及使用者 SID；在存取關閉時提出要求的應用程式；隱私權設定；復原已刪除的資料列 | 資料列在使用結束時才寫入，因此進行中的使用不會出現；僅限較新的 Windows 11（較早的版本只在登錄檔的 `ConsentStore` 機碼中保存最後一次使用，此命令不讀取這些機碼） |
| [診斷資料](../artifacts/event-transcript.md)（`EventTranscript.db`） | `parse-sqlite event-transcript` | Windows 傳送的診斷資料事件：應用程式焦點與輸入摘要、應用程式啟動、Edge 的瀏覽、軟體與裝置事件，連同其標籤與 JSON 酬載；復原已刪除的事件 | 只在診斷資料檢視器開啟期間存在；預設最多保存 30 天或 1 GB；時間是遙測用戶端的時鐘，可能與系統時鐘有所偏差 |
| Outlook（PST、OST、MSG、OFT） | `parse-file outlook` | 電子郵件及其寄件者、收件者、時間與附件；連絡人、行事曆項目與工作；資料夾、隱藏的設定項目，以及依原樣儲存的每一個屬性 | 寄件者的地址可能遭偽造；已不在任何資料夾中的項目不會被復原；尚不讀取離線通訊錄、自動完成與其他 Outlook 檔案 |
| Windows 通知（`wpndatabase.db`） | `parse-sqlite notifications` | 每位使用者的應用程式送出的快顯通知、動態磚、徽章與原始通知，附有其送達與到期時間，以及酬載中的文字、啟動引數、圖片與動作；每一個已註冊接收通知的應用程式及其設定；推播通道；復原的已刪除通知 | 通知只表示 Windows 收到了它，並不表示使用者看過；Windows 只保留尚未到期的通知，且每個應用程式只保留最新的幾則；文字是應用程式寫入的內容；不讀取早期 Windows 10 的 `appdb.dat` |
| LNK 捷徑 | `parse-file lnk` | 開啟過的目標、參數、磁碟區、共用資料夾、來源機器 | 即使目標從未執行，也可以建立捷徑 |
| Jump Lists | `parse-file jump-lists` | 應用程式開啟過的項目、釘選、使用情形與內嵌的 LNK 資料 | 行為與保留方式因應用程式而異 |
| 記事本索引標籤 | `parse-file notepad-tabs` | 在 Windows 11 記事本中輸入但從未儲存的文字、檔案的未儲存變更（已重播編輯）、在記事本中開啟的檔案，以及視窗的索引標籤順序 | 只有最後一個工作階段；沒有輸入的時間；在較新的版本中，已儲存檔案的索引標籤不含文字 |
| PowerShell PSReadLine 歷程記錄 | `parse-file powershell-history` | 儲存的命令列、使用者、主機及來源行號 | 沒有逐一命令的時間戳記；檔案修改時間僅為中繼資料 |
| PowerShell 文字記錄 | `parse-file powershell-transcript` | 命令及其輸出；每個工作階段的使用者、電腦、主機應用程式與處理程序；使用叫用標頭時，每個命令的開始時間 | 本機時間不含時區偏移；沒有叫用標頭時，命令沒有時間；以 `-Command` 執行的指令碼不會記錄任何命令 |
| Unix Shell 與 REPL 歷程記錄（Git Bash、WSL、Python、Node.js） | `parse-file shell-history` | 在 bash、zsh、fish、ksh93 以及 Python 與 Node.js 提示字元中輸入的命令，附有使用者、WSL 發行版，以及 shell 有寫入時的時間 | 大多數項目沒有時間（bash 只有在設定 `HISTTIMEFORMAT` 時才寫入時間戳記）；大多數 shell 在結束時才儲存歷程記錄，且歷程記錄可以關閉或編輯；不讀取 WSL 2 磁碟 |
| RDP 點陣圖快取（`Cache????.bin`、`bcache*.bmc`） | `parse-file rdp-cache` | 使用者透過遠端桌面用戶端看過的遠端畫面圖塊，會另存為影像，並為每個快取檔案產生一張拼貼圖 | 沒有時間或電腦名稱；一個快取混雜了許多工作階段；圖塊只是畫面的片段，而非完整畫面 |
| 資源回收筒（`$I` 檔案） | `parse-file recycle-bin` | 使用者刪除到回收筒的項目：原始路徑、大小、刪除時間、使用者，以及已刪除的內容是否仍在 | Shift+Delete 與大多數程式會略過回收筒；清空回收筒會刪除 `$I` 檔案 |
| 遠端存取工具記錄檔（AnyDesk、TeamViewer、Splashtop、RustDesk、Atera、ScreenConnect） | `parse-file remote-access` | 連線及對方的 ID、名稱與位址、每個連線的獲准方式、工作階段的開始與結束、檔案傳輸、AnyDesk 命令列、透過 Atera 執行的命令及其輸出、ScreenConnect 中繼主機 | 連線記錄無法說明另一端是誰，也無法說明對方做了什麼；各工具與各記錄檔的時鐘不同 |
| ShimCache | `parse-registry shimcache` | 歷史執行檔路徑與相容性檢查 | 快取可能要到關機時才寫出；單一項目不等於執行 |
| Defender 偵測歷程記錄 | `parse-file defender-history` | 每一次偵測，包括從未被隔離的偵測：威脅、狀態、使用者、處理程序、資源、雜湊值 | 偵測是產品的判定，並不能證明威脅曾經執行或已被移除 |
| Defender 防護記錄檔（`MPLog`、`MPDetection`） | `parse-file defender-logs` | Defender 為其掃描檔案的程式、偵測與修復、回報的命令列、附帶雜湊值的雲端查詢、遭封鎖的檔案、行為監控、排除項目、服務的啟動與版本 | 保留期間不一；部分區塊寫入不含時區偏移的本機時間；偵測是產品的判定 |
| Defender 隔離資料 | `parse-file defender-quarantine` | 偵測、原始路徑、雜湊值、下載來源、復原的位元組 | 偵測名稱是產品的判定；擷取具有危險性 |
| 登錄區 | `parse-registry read` | 設定、持續存取、已刪除／重播的值 | 機碼時間並非值的時間；即時登錄區需要交易記錄 |
| 服務 | `parse-registry services` | 服務／驅動程式的持續存取與失敗動作 | 設定並不能證明服務曾啟動 |
| RecentDocs | `parse-registry recent-docs` | 每位使用者最近開啟的檔案與資料夾 | 只有每份清單中最近的項目能取得站得住腳的開啟時間 |
| Microsoft Office | `parse-registry office` | 各 Office 應用程式開啟過的文件與資料夾及其時間；使用者啟用了巨集的文件；巨集設定與信任的位置 | 啟用巨集並不能證明巨集曾執行；信任記錄的路徑依 Office 寫入的方式儲存 |
| 開啟與另存新檔對話方塊 | `parse-registry open-save-mru` | 透過通用對話方塊開啟或儲存的檔案（依副檔名區分），以及使用這些對話方塊的程式與資料夾 | 只有每份清單中最近的項目附有時間；無法區分開啟與儲存 |
| TaskCache | `parse-registry taskcache` | 排程工作的動作、中繼資料、隱藏的工作 | 若要取得執行期證明，請與工作 XML 及事件記錄交叉比對 |
| 排程工作檔案 | `parse-file scheduled-tasks` | 每個工作的動作、帳戶、以文字描述的觸發程序及其時區基準、設定與註冊資訊；`.job` 檔案的上次執行時間、結束代碼與狀態 | 註冊日期由註冊該工作的一方寫入，可能缺少或不實；觸發程序是排程，而非執行；`.job` 檔案只保留上次執行，且為本機時間，也不記錄帳戶 |
| [WMI 存放庫](../artifacts/wmi-repository.md) | `parse-file wmi-repository` | 命名空間、類別、執行個體，以及事件篩選器與取用者之間的關聯 | 索引中的訂閱紀錄不能證明訂閱已啟用或曾經執行。 |
| 開機設定 (BCD) | `parse-registry bcd` | 開機項目；關閉復原、忽略失敗、測試簽署、關閉完整性檢查、安全模式，以及各項的設定時間 | 存放區常未被收集（EFI 系統磁碟分割、`\Boot`）；設定會被繼承 |
| 登錄自動啟動項目 | `parse-registry persistence` | Run 機碼、Winlogon、IFEO、AppInit/AppCert DLL、LSA 套件、COM 劫持及其他自動啟動位置 | 是設定，而非執行的證明；大多數項目是 Windows 的預設值 |
| 應用程式相容性 | `parse-registry app-compat` | 相容性層、程式相容性助理觀察到執行過的程式、CIT 程式與模組使用情形、自訂 shim 資料庫 | 程式相容性助理項目不帶執行時間；CIT 資料大多來自 Windows 7 與 8 |
| FeatureUsage、RecentApps、釘選項目 | `parse-registry feature-usage` | 使用者切換到、啟動或點擊各應用程式的頻率；最近使用的應用程式及其檔案；工作列釘選項目與「開始」功能表程式 | 計數沒有時間；計算的是視窗切換，而非啟動 |
| ShellBags | `parse-registry shell-bags` | 使用者在檔案總管與對話方塊中開啟過的資料夾（包括卸除式、網路、可攜式裝置、ZIP 及已刪除的資料夾），以完整路徑呈現 | 只有每個機碼中最近的項目能取得站得住腳的開啟時間；項目時間屬於資料夾，而非瀏覽行為 |
| BAM / DAM | `parse-registry bam` | 每位使用者最後一次執行各程式的時間，包括從卸除式與網路裝置執行 | 每個程式與使用者只有一個時間，且僅涵蓋近期活動；呈現的是裝置路徑，而非磁碟機代號 |
| USB 裝置 | `parse-registry usb` | USB 儲存裝置與其他裝置、序號、安裝／連接／移除時間、磁碟機代號、磁碟區名稱與序號、掛載過裝置的使用者 | 只保留最後一次連接與移除；磁碟機代號會被重複使用 |
| MuiCache | `parse-registry muicache` | 與使用者 Shell 設定檔相關聯的快取程式路徑、描述與公司 | 沒有個別程式的時間；設定檔不一定是處理程序的帳戶，且中繼資料可被偽造 |
| UserAssist | `parse-registry user-assist` | 使用者從檔案總管啟動的程式與捷徑，以及執行次數、焦點時間與最後執行時間 | 只計算從檔案總管的啟動；新設定檔會預先植入預設項目 |
| BITS 工作（`qmgr.db`） | `parse-ese bits` | 以 BITS 排入佇列的下載與上傳：URL、本機路徑、擁有者、狀態、錯誤、Proxy、工作結束時執行的通知命令、工作的時間，以及從檔案中擷取（carving）的較早版本 | 已完成的工作會離開佇列；狀態以 BITS 最後一次儲存時為準；不讀取 Windows Vista 至 8.1 的 `qmgr0.dat` 與 `qmgr1.dat` |
| CryptnetUrlCache | `parse-file cryptnet-url-cache` | CryptoAPI 與 `certutil -urlcache` 下載的 URL，以及最後同步時間、HTTP 回應詳細資料與內容的雜湊 | 每個 URL 只保留最後一次同步；大多數項目是 Windows 本身的憑證檢查 |
| Windows 防火牆記錄檔 | `parse-file firewall` | 防火牆允許的連線與丟棄的封包，以及通訊協定、位址、連接埠、方向，在較新的 Windows 11 上還有處理程序 ID | 預設為關閉，且只記錄已設定的項目；本機時間不含時區偏移；只保留一個輪替後的檔案 |
| 網路 | `parse-registry networks` | 加入過的網路及其首次／最後連線時間、閘道 MAC、介面與 DHCP 租約、共用資料夾、連接埠 Proxy、路由 | 設定檔時間為當地時間，並以目前的時區轉換；「Network 2」之類的名稱會重複出現 |
| 安全性設定 | `parse-registry security-settings` | Defender（及其排除項目）、UAC、WDigest／LSA 保護、RDP、防火牆、SMBv1、PowerShell 記錄與 AMSI、事件記錄與證據相關設定，並標示削弱預設值的設定 | 被削弱的設定並非遭入侵的證明；不存在的值（Windows 的預設值）不會被回報 |
| 應用程式歷程 | `parse-registry app-history` | 使用者執行過的 Sysinternals 工具、壓縮檔與資料夾歷程（WinRAR、7-Zip、WinZip）、OneDrive 帳戶、Adobe 最近使用的檔案、TeamViewer 與 CCleaner 的值 | 大多數清單項目沒有時間；只有每份清單中最近的項目附有時間 |
| MRU 清單 | `parse-registry mru` | 「執行」對話方塊的命令、在檔案總管輸入的路徑、檔案總管的搜尋、在 Internet Explorer 輸入的網址（附時間）、小畫家與 WordPad 的檔案 | 除了輸入的網址之外，只有每份清單中最近的項目附有時間；輸入過不等於執行過 |
| 遠端存取（使用者端） | `parse-registry remote-access` | 使用者以遠端桌面、PuTTY 與 WinSCP 連線過的電腦、已接受的 SSH 主機金鑰、對應的磁碟機與共用資料夾 | 儲存或輸入過的目標不等於連線成功；清單機碼的所有項目只共用一個時間 |
| 已安裝程式 | `parse-registry installed-programs` | 已安裝的程式（全機與個別使用者）、Windows Installer 產品、App Paths、WSL 發行版與封裝應用程式 | 安裝日期由安裝程式寫入；乾淨解除安裝的程式不會留下項目 |
| AD CS 憑證授權單位資料庫 · [憑證撤銷清單](../artifacts/certlog.md#crls) | `parse-ese certlog` | CA 收到的每一筆憑證要求：由誰在何時提出、是否已核發、遭拒或撤銷，以及憑證的名稱、用途與 SID；憑證指定了要求者以外的身分時會加上註記 | 註記是線索而非定論；名稱只在同一個資料庫內比對；不搭配交易記錄檔讀取的 dirty 資料庫會缺少最新的要求 |
| SAM | `parse-registry sam` | 本機帳戶、旗標、RID、登入／密碼中繼資料 | 僅限本機帳戶；最後登入值並非完整的登入歷程 |
| LSA 機密資訊 | `parse-registry lsa-secrets` | LSA 持有哪些機密資訊（自動登入、服務帳戶、電腦帳戶）及其設定時間；使用中的快取網域登入 | 只有名稱與時間，不解密任何內容；即使沒有設定自動登入，也可能存在 `DefaultPassword` |
| [DPAPI 認證資訊與金鑰](../artifacts/dpapi.md)（主金鑰、`CREDHIST`、認證管理員、保存庫、Wi-Fi 設定檔、Chromium 的 `Local State`） | `parse-dpapi` | 已儲存的 Windows 認證資訊及其目標、使用者名稱與最後寫入時間、保存庫項目、Wi-Fi 網路、密碼變更與慣用金鑰的到期時間；有密碼、NT 雜湊、網域備份金鑰或 `DPAPI_SYSTEM` 時，還能取得機密資訊本身（僅限指定 `--reveal` 時） | 已儲存的認證資訊不能證明曾被使用；使用者的認證資訊需要該帳戶的金鑰資料；不會解密瀏覽器的密碼與 Cookie |
| 稽核原則 | `parse-registry auditpol` | 系統被設定為記錄哪些安全性事件，因而得知哪些事件本來就不會被記錄 | 這是登錄區最後一次寫入時的原則；變更會由事件 4719 記錄 |
| [Active Directory 帳戶](../artifacts/ntds.md) (`ntds.dit`) | `parse-ese ntds` | 使用者、電腦、群組、受管理的服務帳戶與信任帳戶，包括已刪除者：帳戶旗標、SPN 與委派；建立、密碼、登入與刪除時間；群組成員資格及其加入與移除的時間 | `lastLogon` 與 `badPasswordTime` 只屬於一台網域控制站；`lastLogonTimestamp` 最多落後 14 天；通用類別目錄所保存的另一個網域的副本缺少許多帳戶屬性；墓碑（tombstone）只保留少數屬性 |
| [Active Directory 群組原則](../artifacts/group-policy-ad.md) (`ntds.dit`) | `gpo-analysis` | 網域控制站上的 GPO、連結、權限與適用範圍 | 有連結不代表電腦已套用原則。請比對端點的登錄與快取的原則檔案。 |
| 群組原則檔案 | `parse-file group-policy` | 本機原則、快取範本、登錄設定、安全性範本、喜好設定及指令碼登錄資訊 | 本機快取不完整時，Windows 仍可能保留連結。指令碼已登錄並不能證明它曾執行。 |
| 群組原則登錄狀態 | `parse-registry group-policy` | 電腦與使用者的原則連結、清單、歷程記錄、網域控制站及處理時間 | 只有登錄痕跡而沒有對應檔案，可能是收集不完整或快取已更新。報告執行前，請先查核該主機的處理程序建立事件。 |
| 系統資訊 | `parse-registry system-info` | 電腦與網域名稱、Windows 版本與安裝日期、時區、上次關機、上次登入的使用者、設定檔、SID | 這是收集當時的設定；`InstallDate` 會隨功能更新而變動，而 Windows 11 會自稱為 Windows 10 |

## 72 類，共 295 種鑑識跡證 { #individual-artifacts }

以檔案類型、登錄跡證或資料庫記錄集為單位計算。BAM 和 DAM 分開計算。Windows Search 的 ESE 和 SQLite 版本歸入同一類。複本、輪替的記錄檔、復原檔案、磁碟映像檔和偵測規則均不另計。

<div class="artifact-inventory" markdown>

| 命令 | 數量 | 鑑識跡證 |
|---|---:|---|
--8<-- "artifact-inventory.md"

</div>

## 收集資料的類型 { #collection-types }

| 證據來源 | Juntei 命令 | 最適合的用途 | 重要限制 |
|---|---|---|---|
| VHDX 磁碟映像檔 | `mount`、`auto-parse --vhdx` | NTFS → CSV / JSON / JSONL | `auto-parse`：Linux/macOS/Windows，使用暫存檔；`mount`：Linux/FUSE。在具名 NTFS 串流中，`auto-parse` 僅擷取目錄索引（`$I30`），不擷取 `Zone.Identifier` 等替代資料串流 |
| E01 / Ex01 磁碟映像檔 | `mount`、`auto-parse --e01` | NTFS → CSV / JSON / JSONL | `auto-parse`：Linux/macOS/Windows，使用暫存檔；`mount`：Linux/FUSE。在具名 NTFS 串流中，`auto-parse` 僅擷取目錄索引（`$I30`），不擷取 `Zone.Identifier` 等替代資料串流 |

Juntei 可以使用 `-f` 接受單一跡證，或使用 `-d` 以遞迴方式搜尋收集資料。
目錄模式是為常見的分類（triage）收集資料目錄結構而設計，其中每台主機都包含
`C/Windows/System32/config/SYSTEM` 或 `C/Users/alice/NTUSER.DAT` 之類的路徑。

在分析複製而來的登錄或 ESE 資料庫之前，請先參閱[收集證據](../getting-started/collection.md)：
相關的交易記錄對於重建 Windows 當時所見的狀態可能至關重要。
