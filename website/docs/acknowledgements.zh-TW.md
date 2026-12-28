# 致謝 { #acknowledgements }

Juntei 之所以能夠存在，是因為 DFIR 與開放原始碼社群公開了剖析器、格式研究、參考輸出、規格以及測試證據。
以下專案為 Juntei 的實作、驗證、欄位命名或分析人員預期的輸出提供了依據。列於此處並不代表其程式碼已內嵌於
Juntei 中；授權條款請參閱各專案。

## 由 Yamato Security 維護的剖析器基礎 { #parser-foundations-maintained-by-yamato-security }

| Juntei 領域 | 維護的剖析器 | 上游／基礎 |
|---|---|---|
| Amcache | [ys-amcache-parser](https://github.com/Yamato-Security/ys-amcache-parser) | [Security Ronin amcache-forensic](https://github.com/SecurityRonin/amcache-forensic) |
| `$MFT` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser)（`mft` crate） | [Omer Ben-Amram mft](https://github.com/omerbenamram/mft) |
| Prefetch | [ys-prefetch-parser](https://github.com/Yamato-Security/ys-prefetch-parser) | [ForensicRS frnsc-prefetch](https://github.com/ForensicRS/frnsc-prefetch) |
| USN Journal | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser)（`usn` crate） | [Sootmark usn](https://github.com/Sootmark/usn) |
| NTFS `$LogFile` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser)（`logfile` crate） | [Sootmark ntfslog](https://github.com/Sootmark/ntfslog) |
| 目錄索引（`$I30`） | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser)（`mft` crate，`i30` 模組） | 下方致謝的索引 slack 研究 |
| NTFS `$Boot`、`$Secure:$SDS` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser)（`boot` 與 `secure` crate） | Microsoft 的 MS-DTYP 以及下方致謝的 NTFS 研究 |
| SRUM、UAL / ESE | [ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) | [Sootmark srum](https://github.com/Sootmark/srum) 與 [ese](https://github.com/Sootmark/ese) |
| 網頁瀏覽器／SQLite | [ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) | [Sootmark browser](https://github.com/Sootmark/browser)、[sqlite](https://github.com/Sootmark/sqlite) 與 [plist](https://github.com/Sootmark/plist) |
| LNK | [ys-lnk-parser](https://github.com/Yamato-Security/ys-lnk-parser) | [Sootmark shell](https://github.com/Sootmark/shell) |
| Jump Lists | [ys-jump-lists-parser](https://github.com/Yamato-Security/ys-jump-lists-parser) | Sootmark shell 的複合檔案與 Jump List 相關成果 |
| ShimCache | [ys-shimcache-parser](https://github.com/Yamato-Security/ys-shimcache-parser) | [Security Ronin shimcache-forensic](https://github.com/SecurityRonin/shimcache-forensic) |
| Defender | [ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser) | [Sootmark defender](https://github.com/Sootmark/defender) |
| Outlook | [ys-outlook-parser](https://github.com/Yamato-Security/ys-outlook-parser) | [Microsoft outlook-pst-rs](https://github.com/microsoft/outlook-pst-rs) |
| VHDX 磁碟映像檔（`mount`、`auto-parse --vhdx`） | [ys-vhdx-parser](https://github.com/Yamato-Security/ys-vhdx-parser)（Security Ronin `vhdx-core`）與 [ntfs-core](https://github.com/SecurityRonin/ntfs-forensic)，透過 [fuser](https://github.com/cberner/fuser) 提供 | Microsoft 的 MS-VHDX |
| E01／Ex01（`mount`、`auto-parse --e01`） | [ys-e01-parser](https://github.com/Yamato-Security/ys-e01-parser) | [ewf-image](https://github.com/ebrig/ewf-image)（Apache-2.0）；[libewf](https://github.com/libyal/libewf)（EWF1/EWF2） |
| Registry | [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser) | 下方致謝的登錄檔格式與復原研究 |

## 參考工具與獨立驗證 { #reference-tools-and-independent-validation }

- [WMI 存放庫](artifacts/wmi-repository.md) — 離線解碼器的實作與測試參考了檔案格式說明和獨立的驗證結果。 [Joachim Metz, dtformats](https://github.com/libyal/dtformats/blob/main/documentation/WMI%20repository%20file%20format.asciidoc) · [Mandiant FLARE, python-cim](https://github.com/mandiant/flare-wmi/tree/master/python-cim) · [Sootmark WMI](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)
- Hexastrike 的 [**PyrsistenceSniper**](https://github.com/hexastrike/PyrsistenceSniper)
  為原生 Rust 實作的 `persistence-hunter` 命令提供了持續存取檢查項目目錄、預設允許清單、LOLBAS 快照以及參考行為。
  其 MIT 授權與著作權聲明保留於 `THIRD_PARTY_NOTICES/PyrsistenceSniper-LICENSE.txt`。原始的
  [PersistenceSniper](https://github.com/last-byte/PersistenceSniper) 啟發了這個 Python 專案；
  完整的源流請參閱[持續存取相關致謝](persistence-hunter/acknowledgements.md)。

- 由 Vincent Thiberville 開發的 [**Boreal**](https://github.com/vthib/boreal) 是編譯進 `yara-scan` 命令、與 YARA 相容的 Rust 引擎（MIT 或 Apache-2.0；其授權聲明位於 `THIRD_PARTY_NOTICES/crates.txt`）。
- 由 Florian Roth 在 YARAHQ 維護的 [**YARA Forge**](https://github.com/YARAHQ/yara-forge) 彙整了 `yara-scan` 依要求下載的 Core、Extended 與 Full 規則套件。規則仍屬於各自作者的著作並依其授權條款發布；Juntei 會將下載的原始規則與每組結果一併儲存。
- 由 Florian Roth 與 Thomas Patzke 創立、SigmaHQ 社群維護的 [**Sigma**](https://github.com/SigmaHQ/sigma)，是 `parse-file iis --sigma` 與 `auto-parse --sigma` 所使用的規則格式。內建的 [IIS 規則](https://github.com/Yamato-Security/iis-sigma-rules)與 Kumade 共用，包含 SigmaHQ 的網頁伺服器規則，以及改編自 BLuef0x27、OffSeq、Lars Ostmann 與 Axon Consulting Services 的成果；[IIS 規則來源](https://github.com/Yamato-Security/juntei/blob/main/THIRD_PARTY_NOTICES/iis/README.md)列出了每一項的出處。這些規則由 Yamato Security 以 Johannes Pohl 的 [**sigma-rust**](https://github.com/jopohl/sigma-rust) 為基礎維護的 [fork](https://github.com/Yamato-Security/sigma-rust) 進行評估，並支援關聯規則。
- Omer Ben-Amram 的 [**evtx**](https://github.com/omerbenamram/evtx) 負責讀取 `persistence-hunter` 變更時間所依據的事件記錄檔，以及 `carve-evtx` 所復原區塊中的記錄。

- Maxim Suhanov 的 **regf specification** 與 **yarp** 為登錄檔結構、交易記錄重播以及已刪除記錄的復原提供了依據；
  他的 **dfir_ntfs** 則是 INDX 記錄與索引 slack 擷取（carving）的參考。
- Harel Segev 的 **INDXRipper** 是從索引 slack 擷取檔案名稱的另一項參考。
- **dfir_ntfs**、Joakim Schicht 的 **LogFileParser** 以及 Stroz Friedberg 的 **ntfs-linker** 為
  `$LogFile` 的驗證與判讀提供了依據；Velocidex 的 **go-ntfs** 提供了公開的 NTFS 測試證據。
- Joachim Metz／libyal 專案的 **libregf**、**libfsntfs**、**libscca**、**libfwsi**、**libesedb** 與
  **libpff** 提供了詳盡的格式研究與獨立的剖析參考。
- Fox-IT 的 **dissect.esedb**、**dissect.ntfs** 與 **dissect.target** 提供了驗證時所用的 SRUM、UAL、
  `$Secure:$SDS`、SAM 與 Defender 的獨立判讀結果。
- Stroz Friedberg 的 **SIDR** 與 libyal 的 `esedbexport` 是 Windows Search 索引的獨立讀取依據，並輔以 libyal 的
  **esedb-kb** 對其資料表的筆記，以及 Microsoft 公開的 **Extensible Storage Engine** 原始碼所提供的記錄格式。
  Python 的 **sqlite3** 模組與 Fox-IT 的 **dissect.target** `search` 外掛程式，則是其 SQLite 形式的獨立讀取依據。
- **The Sleuth Kit** 的 `fsstat` 是以
  `mkntfs` 建立之磁碟區 NTFS 開機磁區的參考。
- Eric Zimmerman 的部分工具確立了比較時所使用的欄位名稱與鑑識人員的預期。
- **regipy**、**python-registry**、**Notatin** 與 **artemis** 提供了登錄檔實作、
  測試或範例判讀結果。
- **LnkParse3**、AbdulRhmanAlfaifi 的 **lnk_parser** 與 **jumplist_parser**，以及 JLECmd 提供了
  獨立的 LNK／Jump List 行為與公開測試案例。
- Security Ronin 的 **prefetch-forensic** 與 **forensicnomicon** 專案為 Juntei
  高價值的 Prefetch／Amcache／ShimCache 觀察結果提供了依據。
- **defender-dump** 與 dissect.target 提供了各自獨立的實作，有助於理解 Defender
  隔離資料結構與安全的擷取行為。
- Orange Cyberdefense 的 **wddh-parser** 闡明了 Defender 偵測歷程記錄的格式，其範例也附有 WMI
  針對這些範例回報的值。Plaso 的 `windefender_history` 剖析器與 Velociraptor 的
  `Windows.Applications.DefenderHistory` 跡證定義則是獨立的參考依據。
- Intrinsec 的 **mplog_parser**，以及 **CrowdStrike** 與 **artefacts.help** 對記錄檔項目的說明，是 Defender
  防護記錄檔的參考依據；DFIR Artifact Museum 提供了公開的記錄檔。
- **Plaso**、**Chainsaw** 與 **Velociraptor** 在多種跡證上提供了剖析器比較、測試證據，
  或以收集為導向的參考行為。
- Obsidian Forensics 的 **Hindsight** 與 Velocidex 的 **SQLiteHunter** 定義，是瀏覽歷程、下載、
  Cookie 與表單歷程的參考依據。
- **Plaso** 的 `windows_timeline` 剖析器、Velocidex 的 **SQLiteHunter** ActivitiesCache 定義，以及
  **dissect.target** 的 activitiescache 外掛程式，是 Windows 時間軸資料庫的參考依據，Plaso 與
  dissect.database 則提供了獨立的讀取結果；DFIR Artifact Museum 提供了其公開的測試資料庫。
- **dissect.target** 的 `cam` 外掛程式及其測試資料庫，是 Capability Access Manager 資料庫的參考依據。
- **Plaso** 的 EventTranscript 剖析器及其測試資料庫，是診斷資料（`EventTranscript.db`）的參考依據；
  Plaso 的測試資料庫收錄在 Juntei 的測試中。
- **Plaso** 的 `windows_push_notification` 剖析器與 Velocidex 的 **SQLiteHunter** 通知服務定義，連同 Zane Gittins
  為 **Velociraptor** 撰寫的 `Windows.Forensics.NotificationsDatabase` 跡證定義，以及 Microsoft 對快顯通知、動態磚與
  徽章結構描述的說明文件，是 Windows 通知資料庫的參考依據；Plaso 的測試資料庫收錄於 Juntei 的測試中。
- Fox-IT 的 **dissect.database** 是 `ntds.dit` 中 Active Directory 帳戶的獨立讀取依據，Fortra 的 **impacket**
  ESE 讀取器則是 `link_table` 的第二個讀取依據。dissect.database 的測試提供了 GOAD 實驗室網域控制站與 AD LDS
  資料庫。
- Fortra 的 **impacket**（其 `dpapi` 模組與 `secretsdump`）是 DPAPI 主金鑰、CREDHIST、認證資訊、保存庫、Wi-Fi 金鑰與 `DPAPI_SYSTEM` 的獨立讀取依據，格式方面則參考了 Microsoft 關於 DPAPI 與認證管理員結構的說明文件。已發表的 Chromium 應用程式繫結加密研究，則是其金鑰旗標的參考依據。
- Fox-IT **dissect.database** 的 `certlog` 工具及其測試中 William Billaud 的公開 CA 資料庫、Microsoft 的
  [MS-CSRA](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/)，以及 **Velociraptor** 與
  **artemis** 的 CA 資料庫讀取器，是 AD CS 憑證授權單位資料庫的參考依據，dissect.database 搭配 Python 的
  **cryptography** 套件則提供了獨立的讀取結果。SpecterOps 的 *Certified Pre-Owned* 研究說明了身分註記所要
  找出的憑證範本濫用手法。
- **bohops** 對竄改 .NET CLR 使用記錄檔手法的研究，是執行階段何時寫入使用記錄檔以及
  `NGenAssemblyUsageLog` 設定的參考依據。
- AbdulRhman Alfaifi 的 **CryptnetURLCacheParser**，以及 Microsoft 針對 `wincrypt.h` 中 URL 快取結構的
  說明文件，是 CryptnetUrlCache 的參考依據。
- Andrew Rathbun 在 AboutDFIR 上的文章及其 **PCAParser**、**Sygnia** 的研究，以及 **Plaso** 的 PCA 剖析器，
  是程式相容性助理記錄檔的參考依據；DFIR Artifact Museum 提供了公開檔案。
- **Plaso** 的 PowerShell 文字記錄剖析器及其英文與德文測試文字記錄，是 PowerShell 文字記錄的參考依據，
  另外也參考了寫入這些文字記錄的 PowerShell 原始碼。
- **Plaso** 的 bash、zsh 與 fish 歷程記錄剖析器及其測試檔案，是 shell 歷程記錄的參考依據，另外也參考了
  寫入與讀取這些歷程記錄的 bash、zsh、fish、ksh93、CPython、libedit 與 Node.js 原始碼。
- **Plaso** 的 Windows 防火牆剖析器及其測試記錄檔，是 Windows 防火牆記錄檔的參考依據，另外也參考了
  Microsoft 對記錄檔欄位的說明文件；plaso 的測試記錄檔收錄於 Juntei 的測試中。
- ogmini 的 **Notepad-State-Library**（MIT）與部落格文章是 Windows 11 記事本索引標籤與視窗檔案的參考依據，另外也參考了 AbdulRhman Alfaifi 的文章 *Exploring Windows Artifacts: Notepad Files*、他的 **notepad_parser**（MIT 或 Apache-2.0），以及 **Velociraptor** 的 `Windows.Forensics.NotepadParser` 跡證定義。Notepad-State-Library 與 notepad_parser 的公開測試檔案收錄於 Juntei 的測試中，notepad_parser 則提供了獨立的讀取結果。
- Microsoft 的工作排程器結構描述是排程工作檔案的參考依據；DFIR Artifact Museum 提供了 Windows 10 與 Windows Server 2022 的公開工作檔案。Microsoft [MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18) 的 .JOB 檔案格式是工作排程器 1.0 `.job` 檔案的參考依據，**Plaso** 的 `winjob` 剖析器則是第二個參考依據；Plaso 的 `wintask.job` 測試檔案收錄於 Juntei 的測試中。
- **Apache httpd**、**Nginx** 與 **Apache Tomcat** 的說明文件與原始碼是網頁伺服器存取記錄檔的參考依據，
  **Plaso** 的 Apache 存取記錄剖析器則提供了獨立的讀取結果；Plaso 的 `apache_access.log` 測試檔案，以及
  DFIR Artifact Museum 的一份 Nginx 記錄檔，都收錄於 Juntei 的測試中。
- Abel Cheung 的 **rifiuti2** 是資源回收筒 `$I` 檔案的參考依據，libyal 的 **dtformats**
  文件則說明了此格式。
- Alexis Brignoni 的 **DLEAPP** 提供了附有預期結果的 AnyDesk 實驗室記錄檔，以及實測的編碼與時鐘。
  **Plaso** 的 TeamViewer 剖析器與測試檔案、Synacktiv 的文章 *Legitimate RATs* 及其收錄於
  DFIR Artifact Museum 的實驗室記錄檔摘錄，以及 Fox-IT 的 **dissect.target** 遠端存取外掛程式，是
  AnyDesk、TeamViewer、Splashtop 與 RustDesk 記錄檔的參考依據。JPCERT/CC 與趨勢科技在 JSAC 2023 對勒索軟體攻擊中
  遭濫用之合法工具的分析，呈現了日文環境電腦上的 Atera 命令記錄檔。
- Mandiant 的 **BitsParser**（Apache-2.0）與 ANSSI 的 **bits_parser**（MIT）是 BITS 佇列中工作與檔案記錄的參考依據。
  BitsParser 也是 `qmgr.db` 的獨立讀取依據，而 Fox-IT 的 **dissect.esedb** 則在為此比較而撰寫的第二套解碼中讀取資料列。
- ANSSI 的 **bmc-tools** 及其關於此格式的 CERT-FR 公告、BSI 的 **RdpCacheStitcher**、**Velociraptor** 的
  RDPCache 跡證定義，以及 **dissect.target** 的 RDP 快取外掛程式，是 RDP 點陣圖快取的參考依據；
  **FreeRDP** 的持續性點陣圖快取與交錯式 RLE 解碼器亦然。
- Joachim Metz 的 **libwtcdb** 對 Windows 檔案總管縮圖快取格式的說明文件、Eric Kutcher 的 **Thumbcache Viewer**
  與 Fox-IT 的 **dissect.thumbcache** 是縮圖快取的參考依據，dissect.thumbcache 也提供了獨立的讀取結果。
  Yogesh Khatri 發表於其 **Velociraptor** ThumbCache 跡證定義中的研究，說明了電腦本身磁碟以外之檔案的識別碼。
  DFIR Artifact Museum 提供了公開的 Windows 10 與 11 快取，dfirlabs 的 Greendale 範例則提供了 Windows 7 的快取
  及其 Windows Search 索引。

## 規格與研究 { #specifications-and-research }

感謝 Microsoft 公開 Shell Links、Compound Binary Files、NTFS／SAM 協定、登錄檔／服務／工作結構、
遠端桌面通訊協定的 Open Specifications 以及 API 文件。同時也感謝 AppCompatCache、Amcache、SRUM、Prefetch、登錄檔與 NTFS
鑑識研究的作者們，讓實務人員得以理解這些跡證。

群組原則分析依循 Microsoft 的
[MS-ADTS](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-adts/)、
[MS-DRSR](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-drsr/)、
[MS-GPOL](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/)、
[MS-GPPREF](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gppref/) 與
[MS-GPREG](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpreg/) 規格。

## 測試證據 { #test-evidence }

Andrew Rathbun 的
[DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum)、NIST CFReDS、Plaso、
rifiuti2、Regipy、Artemis、Orange Cyberdefense 的 wddh-parser、各剖析器測試儲存庫以及其他授權妥當的資料集所提供的公開證據，使得以真實 Windows
資料進行回歸測試成為可能。Juntei 會在所收錄的測試檔案旁保留出處與授權說明。網域控制站的資料庫取自 James Smith 的
[The Case of the Stolen Szechuan Sauce](https://dfirmadness.com/the-stolen-szechuan-sauce/)，
DFIR Artifact Museum 經其許可重新散布該資料庫。

## 貢獻者 { #contributors }

感謝每一位 Juntei 與 Yamato Security 剖析器的貢獻者、審查者、問題回報者，以及提供邊界案例的使用者。
目前的貢獻者列於 GitHub 的
[Juntei 貢獻者頁面](https://github.com/Yamato-Security/juntei/graphs/contributors)。

## 授權 { #license }

Juntei 以
[Reciprocal Public License 1.5](https://github.com/Yamato-Security/juntei/blob/main/LICENSE)
（RPL-1.5）發布，著作權屬於 Shirofune Security Co., Ltd.。其原始碼在 1.0.0 版之前以
AGPLv3 發布。建置時所使用的 crate 及其他第三方程式碼與資料之授權條款，請參閱
[`THIRD_PARTY_NOTICES`](https://github.com/Yamato-Security/juntei/tree/main/THIRD_PARTY_NOTICES)。
