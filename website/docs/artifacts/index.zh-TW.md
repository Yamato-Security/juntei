# 跡證指南 { #artifact-guide }

[**72 類，共 295 種鑑識跡證**](../overview/supported-evidence.md#individual-artifacts)

Windows 會在檔案系統、登錄、相容性資料庫、使用者介面歷程、資源用量統計與資安產品中
保留彼此重疊的痕跡。Juntei 會解析這些來源，但每個來源代表什麼意義，仍須由調查人員判讀。

## 依問題選擇跡證 { #choose-an-artifact-by-question }

| 調查問題 | 從這裡開始 | 佐證來源 |
|---|---|---|
| 哪個原則可能將啟動指令碼部署到這部電腦？ | [群組原則登錄狀態](group-policy.md#registry) | [群組原則檔案](group-policy.md#files)、[Prefetch](prefetch.md) |
| 儲存了哪些 PowerShell 命令列？ | [PowerShell 歷程記錄](powershell-history.md) | PowerShell 事件記錄、處理程序遙測、Prefetch |
| PowerShell 工作階段執行了什麼，又顯示了什麼？ | [PowerShell 文字記錄](powershell-transcripts.md) | [PowerShell 歷程記錄](powershell-history.md)、PowerShell 事件記錄、處理程序遙測 |
| 在 Git Bash、WSL 發行版或 Python 與 Node.js 的提示字元中輸入了什麼？ | [Unix Shell 與 REPL 歷程記錄](shell-history.md) | [PowerShell 歷程記錄](powershell-history.md)、處理程序建立事件、[Prefetch](prefetch.md)、`$MFT` 與 USN Journal |
| 這個執行檔是否曾經執行？ | [Prefetch](prefetch.md) | [ShimCache](shimcache.md)、[SRUM](srum.md)、事件記錄 |
| 使用者最後一次在 Windows 11 上啟動某個程式是什麼時候，它是否當機了？ | [程式相容性助理記錄檔](pca.md) | [Amcache](amcache.md)、[Prefetch](prefetch.md)、[BAM](bam.md) |
| 各帳戶執行過哪些 .NET Framework 程式，它們又載入了哪些程式庫？ | [.NET CLR 使用記錄檔](clr-usage-logs.md) | [Prefetch](prefetch.md)、[Amcache](amcache.md)、處理程序建立事件、`$MFT` 與 USN Journal |
| 這個檔案是否曾經存在？ | [Amcache](amcache.md)、[$MFT](mft.md) | [USN Journal](usn-journal.md)、[$I30](i30.md)、[Windows Search 索引](windows-search.md)、ShimCache |
| 這部電腦上曾有哪些檔案、電子郵件與網頁，而文件中寫了什麼？ | [Windows Search 索引](windows-search.md) | [$MFT](mft.md)、[USN Journal](usn-journal.md)、[Outlook](outlook.md)、[網頁瀏覽器](browser.md) |
| 使用者瀏覽過的圖片、影片與文件長什麼樣子，即使已被刪除？ | [縮圖快取](thumbcache.md) | [Windows Search 索引](windows-search.md)、[資源回收筒](recycle-bin.md)、[$MFT](mft.md)、[USN Journal](usn-journal.md) |
| 檔案是何時被建立、重新命名或刪除的？ | [USN Journal](usn-journal.md) | [$MFT](mft.md)、[$I30](i30.md)、Defender 隔離資料 |
| 使用者將哪些項目刪除到資源回收筒，又是何時刪除的？ | [資源回收筒](recycle-bin.md) | [USN Journal](usn-journal.md)、[$MFT](mft.md)、[LNK](lnk.md)、[Jump Lists](jump-lists.md) |
| 中繼資料變更之前存在的是什麼名稱或時間戳記？ | [$LogFile](logfile.md) | [$MFT](mft.md)、[USN Journal](usn-journal.md)、[$I30](i30.md) |
| 檔案的擁有者是誰，誰可以變更它？ | [$Secure:$SDS](secure-sds.md) 搭配 [$MFT](mft.md) | [SAM](sam.md)、Security 事件記錄 |
| 捷徑或 Prefetch 檔案的目標位於哪個磁碟區？ | [$Boot](boot.md) | [LNK](lnk.md)、[Prefetch](prefetch.md)、[USB 裝置](usb.md) |
| 使用者開啟了什麼？ | [Jump Lists](jump-lists.md)、[LNK](lnk.md)、[RecentDocs](recentdocs.md) | [Windows 時間軸](activities-cache.md)、SRUM、Prefetch |
| 在記事本中輸入但從未儲存的是什麼文字？記事本中開啟了哪些檔案？ | [記事本索引標籤](notepad-tabs.md) | [Jump Lists](jump-lists.md)、[LNK](lnk.md)、[RecentDocs](recentdocs.md)、`$MFT` 與 USN Journal |
| 使用者開啟了哪些程式與檔案，這些程式又使用了多久？ | [Windows 時間軸](activities-cache.md) | [Prefetch](prefetch.md)、[UserAssist](userassist.md)、[Jump Lists](jump-lists.md)、[LNK](lnk.md) |
| 哪些程式使用了相機、麥克風或位置，又是在何時？ | [Capability Access Manager](capability-access.md) | [Prefetch](prefetch.md)、[Amcache](amcache.md)、[BAM](bam.md)、處理程序建立事件 |
| Windows 的診斷資料記錄了哪些關於所用應用程式、裝置與網頁的資訊？ | [診斷資料](event-transcript.md) | [網頁瀏覽器](browser.md)、[Windows 時間軸](activities-cache.md)、[SRUM](srum.md)、事件記錄 |
| 是否有程式傳輸了大量資料？ | [SRUM](srum.md) | 防火牆、Proxy、DNS、封包或 EDR 遙測資料 |
| 使用者造訪了哪些網站，又下載了什麼？ | [網頁瀏覽器](browser.md)、[Internet Explorer 與舊版 Edge](webcache.md) | Proxy 與 DNS 記錄、`$MFT` 與 USN Journal、Defender、SRUM |
| 防火牆允許或封鎖了哪些連線？來自哪些位址、連往哪些連接埠？ | [Windows 防火牆記錄檔](firewall.md) | Security 5156 與 5157 事件、[SRUM](srum.md)、[網路](networks.md)、Proxy 與 DNS 記錄、遠端電腦的記錄 |
| `certutil` 或 Windows 依 URL 下載了什麼，該檔案是否仍在快取中？ | [CryptnetUrlCache](cryptnet-url-cache.md) | [Prefetch](prefetch.md)、處理程序建立事件、Proxy 與 DNS 記錄、`$MFT` 與 USN Journal |
| 程式以 BITS 將什麼排入佇列下載或上傳，工作結束時又會執行什麼？ | [BITS 工作](bits.md) | BITS-Client 事件記錄、處理程序建立事件、[Prefetch](prefetch.md)、`$MFT` 與 USN Journal、Proxy 記錄 |
| 使用者與誰往來電子郵件，又附加了什麼？ | [Outlook](outlook.md) | 郵件伺服器與閘道記錄、`$MFT` 與 USN Journal、Defender、LNK 與 Jump Lists |
| 哪些應用程式顯示過通知？訊息、警示與提醒的內容是什麼？ | [Windows 通知](notifications.md) | 應用程式本身的資料、[SRUM](srum.md)、[Outlook](outlook.md)、[網頁瀏覽器](browser.md) |
| 哪些網頁要求到達 IIS，哪些被 HTTP.sys 拒絕？ | [IIS W3C 與 HTTPERR 記錄檔](../commands/execution.md#parse-file-iis) | 網頁應用程式記錄檔與處理程序建立事件 |
| 哪些要求到達了 Apache、Nginx 或 Tomcat 伺服器，其中是否有看似攻擊的要求？ | [網頁存取記錄檔](web-access-logs.md) | 網頁應用程式記錄檔、網站根目錄中的檔案（`$MFT` 與 USN Journal）、處理程序建立事件 |
| 哪些用戶端與帳戶使用過這台伺服器，又是在哪幾天？ | [使用者存取記錄 (UAL)](ual.md) | Security 事件記錄、SMB 與 RDP 記錄、防火牆記錄 |
| 誰透過 AnyDesk、TeamViewer、Splashtop、RustDesk、Atera 或 ScreenConnect 連線、從哪裡連線，又傳輸或執行了什麼？ | [遠端存取工具記錄檔](remote-access-logs.md) | 服務建立與登入事件、[Prefetch](prefetch.md)、[Amcache](amcache.md)、防火牆與 Proxy 記錄 |
| 使用者在透過遠端桌面連上的電腦上看到了什麼？ | [RDP 點陣圖快取](rdp-cache.md) | [遠端存取（使用者端）](remote-access.md)、[Jump Lists](jump-lists.md)、遠端電腦的登入事件與 [UAL](ual.md) |
| 哪些網域帳戶被建立、刪除或加入特殊權限群組？又有哪些帳戶可以委派？ | [Active Directory 帳戶](ntds.md) | 網域控制站的 Security 事件記錄（4720、4726、4728、4732、4756）、[Active Directory 中的群組原則](group-policy-ad.md) |
| GPO 是否將工作、指令碼或系統管理員推送到許多電腦上，又推送到了哪些電腦？ | [Active Directory 中的群組原則](group-policy-ad.md) | 各電腦的群組原則事件記錄、[工作排程器快取](taskcache.md)、[服務](services.md)、[SAM](sam.md) |
| 是否設定了持續存取機制？ | [服務](services.md)、[TaskCache](taskcache.md)、[登錄](registry.md) | 事件記錄、Prefetch、`$MFT` |
| 註冊了哪些排程工作？它們執行什麼、以哪個帳戶執行、何時啟動？`.job` 工作上次是何時執行的？ | [排程工作檔案](scheduled-tasks.md) | [TaskCache](taskcache.md)、工作排程器與 Security 事件記錄、[Prefetch](prefetch.md) |
| 什麼事件會觸發已儲存的命令或指令碼？觸發時會執行什麼？ | [WMI 存放庫](wmi-repository.md) | WMI-Activity, Sysmon 19–21, Security 4688 |
| Defender 偵測到了什麼，又採取了什麼處置？ | [Defender 偵測歷程記錄](defender-history.md) | [Defender 隔離資料](defender-quarantine.md)、事件記錄 |
| Defender 掃描了哪些程式，又回報了哪些命令列與檔案？ | [Defender 防護記錄檔](defender-logs.md) | [Defender 偵測歷程記錄](defender-history.md)、[Prefetch](prefetch.md)、事件記錄 |
| Defender 移除了什麼？ | [Defender 隔離資料](defender-quarantine.md) | 事件記錄、`$MFT`、USN Journal |
| 是否新增或變更了本機帳戶？ | [SAM](sam.md) | Security 事件記錄與登錄交易歷程 |
| 使用者為哪些伺服器與網站儲存了哪些認證資訊？電腦認得哪些 Wi-Fi 網路？ | [DPAPI 認證資訊與金鑰](dpapi.md) | 登入事件（4624，以及使用明確認證資訊的 4648）、[遠端存取（使用者端）](remote-access.md)、[網路](networks.md)、[LSA 機密資訊](lsa-secrets.md) |
| 誰從 CA 取得了憑證，憑證又是以哪個身分核發的？能否用它以他人身分登入？ | [AD CS 憑證授權單位資料庫](certlog.md) | 網域控制站的 Security 事件記錄（含憑證欄位的事件 4768）、CA 稽核事件、[UAL](ual.md) |

## 先讀警告，再看欄位 { #read-warnings-before-fields }

每個跡證頁面都依循相同的順序：

1. **這是什麼**，以及它能回答哪些問題。
2. **在哪裡找到它**，以及收集方式對它的影響。
3. **它能證明什麼，以及不能證明什麼。**
4. **如何使用 Juntei 解析它。**
5. **如何判讀每個輸出欄位。**
6. **如何將它與獨立證據進行關聯分析。**
7. **進一步資訊**，供深入的底層研究之用。

!!! danger "不要將不尋常的記錄視為惡意行為的證明"
    Juntei 剖析證據供分析人員解讀。Persistence Hunter 檢查仍可使用，但設定的啟動項目也可能來自合法的管理作業。在判定為惡意行為前，請結合脈絡與獨立證據進行驗證。
