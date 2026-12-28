# 超級時間軸 { #super-timeline }

`super-timeline` 會將剖析後的跡證轉換為採用共通結構描述的事件。輸出**預設不排序**：它依照所找到的輸入檔案順序，以及各剖析器將時間戳記投影為事件的順序輸出，與各工作執行緒完成的先後無關。加上 `--sort` 即可依時間排序並合併重複項。一筆 Prefetch 記錄可能包含多個執行時間；一筆 MFT 記錄可能包含八個以上的檔案時間戳記。每個時間戳記都會成為一筆個別加上標籤的事件。如此一來，就能更容易比較來自不同來源的證據，同時不會失去每個時間戳記實際代表的意義。

請從 [`auto-parse`](auto-parse.md) 的結果著手，而不是原始的證據目錄：

```bash
juntei auto-parse -d evidence/ -o parsed/
juntei super-timeline -d parsed/ -o SuperTimeline.csv
```

請保留剖析後的檔案、清單檔與原始證據。時間軸是供分析用的投影；它不會取代那些記錄，也不會產生 Plaso 原生格式的儲存檔。

## 用法 { #usage }

```bash
# Native CSV (default)
juntei super-timeline -d parsed/ -o SuperTimeline.csv

# Chronological CSV with duplicate consolidation
juntei super-timeline -d parsed/ -o SortedTimeline.csv --sort

# Native JSON Lines
juntei super-timeline -d parsed/ -o SuperTimeline.jsonl -t jsonl

# Combine native records and an existing Hayabusa JSONL timeline
juntei super-timeline -f NativeRecords.jsonl --hayabusa Hayabusa.jsonl \
  -o SuperTimeline.jsonl -t jsonl

# Timesketch import profile; also available with CSV
juntei super-timeline -d parsed/ -o Timesketch.jsonl -t jsonl --profile timesketch

# Default: compact rows, gzip output (SuperTimeline.csv.gz)
juntei super-timeline -d parsed/ -o SuperTimeline.csv.gz

# Full detail, plain CSV
juntei super-timeline -d parsed/ -o FullTimeline.csv --full --no-compression

# One row for a record's events at the same time, listing every meaning
juntei super-timeline -d parsed/ -o SuperTimeline.csv --merge-times

# One standalone CSV needs an artifact identifier and, if unavailable, a computer name
juntei super-timeline -f MFT.csv --input-artifact mft --computer HOST01 \
  -o Host01Timeline.csv

# Reduce the time range, memory used by sorting, or number of workers
juntei super-timeline -d parsed/ -o IncidentTimeline.jsonl -t jsonl \
  --timeline-start "2026-10-20T06:00:00Z" --timeline-end "2026-10-20T14:00:00Z" \
  --sort --memory-limit 64 -T 4 --temp-dir scratch/
```

`--hayabusa FILE` 可以重複指定，也可以單獨使用。它會匯入既有的事件／警示時間戳記與規則脈絡，而不需要執行 Hayabusa。也支援 `Details` 為字串的資訊性事件。`--artifact mft,prefetch` 會將投影限制在所選的跡證識別碼。時間範圍的起訖點皆包含在內，且必須明確指定 UTC 時差或 `Z`。

### 選擇輸入來源 { #choosing-an-input }

| 輸入 | 識別方式 |
|---|---|
| `-d DIR` | `manifest.json` 提供成功完成的主要工作、跡證 ID、電腦與確切的輸出檔案。次要的 `auto-parse -j` 工作會被排除，以免同一份資料的兩份副本都被匯入。 標記為 `partial` 的 WMI 主要工作也會計入無時間記錄總數。 |
| `-f FILE` | 原生 JSON／JSONL 使用內嵌的 `Artifact` 與 `Comp` 欄位。未帶跡證標記的匯出需要 `--input-artifact`；獨立的 CSV 則一律需要此選項。 |
| `--computer NAME` | 輸入記錄沒有電腦名稱時所採用的備用值；未指定此選項時，未知的電腦會明確標示為 `Unknown`。 |
| `--hayabusa FILE` | 含有 Hayabusa 時間戳記、規則中繼資料、電腦，以及（若有的話）`EvtxFile` 的 JSONL。 |

目前的清單檔支援搬移剖析結果目錄：所記錄的絕對輸出路徑會改在新目錄之下解析。輸入（包括符號連結的目標）都必須位於該目錄之內。也支援舊版依跡證分開的 Amcache、SRUM 與 Jump Lists 目錄；類別目錄則需要明確的 `OutputFiles`。

支援採用相對於輸出之路徑、並含有扁平化多資料表匯出的目前清單檔。此命令能辨識自動剖析所排定的每一種跡證，包括較新的瀏覽器、WebCache、Outlook 與 UAL 資料表。

當清單檔指出來源為 VHDX 或 E01 映像檔時，來源參照會包含映像檔及其內部路徑，且映像檔名稱會保留在事件脈絡中。讀取剖析結果時，不需要當時的暫存工作區。

原始來源取自記錄本身，或取自不會產生歧義的清單檔命令。使用 `-d` 時，原始來源參照是相對於證據目錄的路徑，`Details.ParsedFile` 則是相對於剖析結果目錄的路徑。只有當該主機恰好有一個已收集且可唯一識別的 SRUDB.dat 時，SRUM CSV 資料表才會歸屬到該資料庫；否則 `SourceFile` 會指向剖析後的檔案，且 `Details.RawSourceAvailable` 為 `false`。

獨立輸入以其檔名作為參照。檔名相同的輸入會使用各自不同的 `./Inputs/<ID>/<filename>` 參照。位於已知證據根目錄之外的絕對原始來源路徑，則使用 `./Sources/<ID>/<filename>` 識別碼。這些不透明的參照能保留來源之間的區別，又不會匯出分析人員的絕對目錄名稱；若要查看原本的來源，請透過 `ParsedFile` 與 `InputRecord` 查閱原生記錄。證據中所記錄的路徑（例如 Windows 執行檔路徑）則維持不變。

目前的 Juntei 輸入使用縮寫標籤，例如 `Comp`、`Filename`、`Args` 與 `Attr`。MFT CSV 也接受目前的 `File`、`SN`、`ParentEntryNum`、`ParentSN`、`Type`、`USN`、`LogfileSN` 與 `HasADS` 標頭，並完整保留以序號區分的各代項目，以及 DOS／ADS 的區別。舊版匯出的標籤仍可接受，而 `SourceField` 會保留實際輸入中的拼寫。Hayabusa 輸入則保留其本身的 `Computer` 欄位。沒有事件時間戳記的開機磁區與安全性描述元中繼資料，仍保留在原始的剖析結果中；它們不會產生時間軸事件。

## 共通事件欄位 { #common-event-fields }

| 欄位 | 意義 |
|---|---|
| `Timestamp` | UTC 的 RFC 3339 格式，一律寫出九位小數，以維持一致的排序。補零並不會提高精度。 |
| `Comp` | 與輸入記錄相關聯的電腦。 |
| `Artifact` | 穩定的跡證識別碼，例如 `mft`、`prefetch`、`srum` 或 `hayabusa`。 |
| `TimestampType` | 說明該時間戳記代表的意義，例如 `MFT SI Data modified`。 |
| `User` | 轉換器能取得時所記錄的帳戶或 SID；可能為空白。 |
| `Path` | 受影響的檔案、登錄機碼，或其他跡證特有的物件。 |
| `Message` | 供時間軸檢視器顯示的簡短說明。若內容只會重複 `TimestampType: Path`，原生設定檔會將其留空；Timesketch 設定檔則一律會填入。 |
| `SourceFile` | 相對於證據的原始來源參照；若其根目錄不明，則為相對的來源識別碼；兩者皆無時，則為前述以剖析後檔案替代的參照。 |
| `SourceField` | 該時間戳記所取自的確切剖析欄位或巢狀位置。 |
| `RecordID` | 跡證特有的記錄識別值。不一定是 EVTX 的 Record ID。 |
| `Details` | 結構化的脈絡，包括原始時間戳記、精度、時間基準、時間角色、剖析後的檔案、輸入記錄／位置，以及可取得的復原／規則中繼資料。維持預設值的項目會省略，如下文所列。 |

在 CSV 中，`Details` 是一個加上引號的 JSON 儲存格；在 JSONL 中則是物件。Timesketch 設定檔會將 `Timestamp`、`TimestampType` 與 `Message` 分別改為 `datetime`、`timestamp_desc` 與 `message`，同時保留其他出處欄位。這三個欄位就是 [Timesketch 匯入時必要的三個欄位](https://timesketch.org/guides/user/import-from-json-csv/)。

`Details` 刻意只包含經過挑選的脈絡，而不是完整的二進位資料或原生記錄的每個欄位。過長的字串、陣列與物件會受到大小限制，並標記為 `ProjectionOmitted`。若要檢視完整的原生記錄，請查閱 `Details.ParsedFile`、`InputRecord`，以及（若有的話）`Location`。對 CSV 而言，記錄編號計算的是標題列之後的 CSV 記錄，而不是加上引號的儲存格內的實體行。對 JSONL 而言，它是行號；對 JSON 而言，它是頂層文件的編號再加上巢狀位置。

`-j` 彙整輸出與 `super-timeline -d` 會合併同一次收集中相同磁碟區及路徑的相同記錄。優先保留現有記錄，其次為最新歷史副本。`AlsoInShadowCopies` 列出其他來源識別碼，個別表中的 `DuplicateOf` 指向保留的來源。以 `-f` 讀取單一表格可查看所有列。`--include-collection-times` 會分別保留內容相同的捷徑與跳躍清單檔案本身的時間。

### `Details` 中省略的值 { #values-left-out-of-details }

為了讓時間軸保持精簡，`Details` 會省略維持預設值或與其他欄位重複的值。缺少某個鍵時，其意義如下：

| 鍵 | 缺少時的意義 |
|---|---|
| `Location` | 空白。 |
| `RawSourceAvailable` | `true`。 |
| `TimeBasis` | `Explicit UTC offset`：原始值帶有 UTC 時差或 `Z`。 |
| `Image` | `SourceFile` 開頭、`!/` 之前所指名的映像檔。 |
| `OriginalTimestamp` | 將 `Timestamp` 的小數寫到 `TimePrecision` 所示的位數，並以 `Z` 結尾的值。 |
| MFT `EntryNum`、`SN` | `RecordID`（`MFT:<entry>:<sequence>`）中的項目編號與序號。 |
| MFT `HasADS`、`uSecZeros`、`SI<FN`、`Copied` | `False`。 |
| MFT `InUse` | `True`。 |
| MFT `SI-Flags` | `None`。 |

這些 MFT 預設值適用於 Juntei 的 MFT CSV，該 CSV 一律含有這些欄位。原生 MFT JSON 記錄沒有這類欄位，因此其事件絕不會列出它們。

`TimePrecision` 表示最後一個記錄位數的單位：`1s`、`100ms`、`10ms`、`1ms`、`100us`、`10us`、`1us`、`100ns`、`10ns` 或 `1ns`，日期則為 `day`。它描述的是所記錄的值，而不是寫入該值的時鐘解析度。

## 各時間代表的意義 { #what-the-times-mean }

時間戳記是關於某個被記錄物件的證據。單憑它本身，並不能證明有執行或攻擊發生。各轉換器刻意保留以下區別：

| 跡證 | 在時間軸上的判讀 |
|---|---|
| MFT | SI 與 FN 的修改、存取、中繼資料變更與建立時間各自分開；各個名稱的 FN 屬性也維持各自獨立。使用 `--sort` 時，檔名資料列上重複的 SI 欄位會被合併。兩種模式都會排除 ADS 資料列中與基底檔案共用的時間。從 FILE 記錄 slack 復原的名稱，會保留各自獨立的已復原 FN 事件。若 8.3 短檔名的 FN 時間全都與同一目錄中其長檔名的時間相同，就會以 `Details.ShortName` 寫在長檔名的事件上，而不另外產生事件。只要有任何一個時間不同，該短檔名就會保留自己的事件；若目錄中有該項目的多個具短檔名的硬連結，每個短檔名也都會保留自己的事件。 |
| I30 | 所儲存的 FN／索引中繼資料，並在可取得時附上 slack／復原脈絡。這些並不是目錄索引寫入當下的時間戳記。 |
| USN Journal | 日誌記錄的時間戳記與更新原因。一筆記錄可能描述多項變更；它不一定記錄了這些變更確切的開始時間。 |
| LogFile | 所儲存的 redo／undo 時間戳記快照與檔名中繼資料。redo 與 undo 維持分開。LSN 與檔案位移是識別碼，絕不會被轉換為日期。 |
| Prefetch | 所記錄的執行時間。使用 `--sort` 時，這些時間會與相對應的 Prefetch 時間軸匯出合併。所參照的磁碟區建立中繼資料會另外加上標籤。 |
| 瀏覽器 SQLite 資料庫 | 所記錄的造訪、復原的網頁最後造訪中繼資料、下載開始／結束、Cookie 建立／存取／到期，以及表單歷程的首次／最後使用或刪除後留下的墓碑記錄。下載結束時間本身並不能證明下載成功或檔案已執行；Cookie 到期時間只是設定的期限。復原狀態、可信度與來源位置都會保留在脈絡中。 |
| Internet Explorer／舊版 Edge 的 WebCache | 所儲存的項目存取、建立／修改、到期與同步時間、下載開始、Cookie 中繼資料，以及容器的存取／清理。快取的內部管理記錄並不會自動成為使用者開啟網頁的證據。 |
| Outlook PST、OST、MSG 與 OFT | 郵件的送出／傳遞；資料夾、項目與附件的建立／修改；行事曆的開始／結束／提醒；工作的開始／到期／完成／提醒；以及明確宣告為時間型別的屬性。排定的時間並不能證明會議確實舉行、提醒確實觸發或程式確實執行。所儲存的傳遞時間並不能證明郵件已被閱讀。 |
| 使用者存取記錄（UAL） | 首次／最後一次存取中繼資料、資料庫插入／建立時間、首次／最後一次出現時間，以及所儲存的作業系統開機時間。角色、帳戶、來源位址與每日計數器則保留為脈絡。每日的日期／次數不會被轉成虛構的午夜登入事件；無時間戳記的身分與 DNS 資料列仍保留在原始的剖析結果中。 |
| 群組原則分析 | GPO 與 WMI 篩選器的建立與變更，以及取自複寫中繼資料的每個 GPO、連結與 WMI 篩選器屬性的最後一次變更（附上其版本與網域控制站）。喜好設定的編輯與群組原則處理屬於群組原則檔案與登錄狀態的事件。變更時間並不能說明是誰做了變更；SYSVOL 檔案的時間則交由 `$MFT` 判讀。 |
| [群組原則](../artifacts/group-policy.md#timeline)（`group-policy`、`registry-group-policy`） | 時間軸區分喜好設定編輯時間（UTC）、所屬登錄機碼的最後寫入時間，以及處理的開始與結束時間。原始重新整理字串缺少可靠的時差，與無時間戳記的指令碼登錄記錄一樣不納入時間軸。 |
| [Active Directory (NTDS)](../artifacts/ntds.md#timeline-behavior) | 物件建立與刪除、密碼變更、帳戶到期、群組成員異動，以及上次登入時間（此網域控制站的記錄與複寫的記錄）。複寫的上次登入時間最多可能落後 14 天。 |
| [AD CS (CertLog)](../artifacts/certlog.md#timeline-behavior) | 申請提交、處理結果確定與撤銷的時間，以及首次嘗試發佈 CRL 的時間和最後一次嘗試的時間（若兩者不同）。憑證的有效期無法證明實際使用時間。 |
| [BITS](../artifacts/bits.md#timeline-behavior) | 工作的建立、最後修改和傳輸完成時間。來源檔案的時間保留在詳細資料中。 |
| Amcache | Inventory 機碼的最後寫入時間、上層磁碟區機碼的脈絡、所記錄的安裝日期，以及 PE 連結中繼資料。僅憑出現在 Inventory 中或 LinkDate，並不能證明曾經執行。 |
| ShimCache | 所儲存的檔案修改時間、快取更新中繼資料，以及快取機碼的最後寫入時間。這些都不會自動被視為執行時間戳記。 |
| SRUM | 提供者時間戳記／彙總區間、連線開始、明確的開始／結束區間欄位，以及應用程式識別碼中繼資料。位元組數、持續時間與其他計數器都不是日期。 |
| LNK | 目標的 MAC 時間戳記、追蹤識別碼的建立時間，以及殼層項目時間。這些描述的是所儲存的目標中繼資料，不一定代表捷徑被開啟的時間。 |
| Jump Lists | 項目的最後使用中繼資料、追蹤識別碼的建立時間，以及內嵌 LNK 的目標時間。預設會省略收集端容器檔案本身的時間。 |
| 記事本索引標籤 | 每個索引標籤保存的檔案時間，標示為 `Notepad tab stored file modification`，並附上檔案路徑：這是記事本讀取或儲存檔案時，該檔案的上次寫入時間，索引標籤有未儲存變更時記事本會保存它。這不是文字輸入的時間，索引標籤檔案本身的時間則來自 `$MFT`。 |
| RDP 點陣圖快取 | 不產生事件：快取的圖塊沒有時間。其記錄仍保留在剖析後的輸入中。 |
| Windows 通知 | 每則通知送達的時間與排定的到期時間；應用程式的處理常式建立的時間（應用程式註冊接收通知）與最後變更的時間；推播通道開啟的時間與其到期時間。送達只表示 Windows 收到了該通知，並不表示使用者看過它；到期時間是排定的期限。 |
| Windows 時間軸 | 活動的開始與結束、服務與記錄裝置最後一次變更它的時間、雲端建立它的時間、其排定的到期時間，以及待上傳作業的建立與到期時間，每一項都標示其意義。同步而來的活動可能來自該帳戶的其他裝置，因此它本身並不能證明這部電腦上曾執行任何東西；到期時間是排定的期限。 |
| [Capability Access Manager](../artifacts/capability-access.md#timeline-behavior) | 每次使用的開始與結束（`Capability use started (webcam)`、`Capability use stopped (webcam)`），並以程式路徑或套件系列名稱作為路徑。提示、身分識別與設定的資料列仍保留在剖析後的輸入中。使用記錄並不能顯示程式錄下了什麼。 |
| [診斷資料](../artifacts/event-transcript.md#timeline-behavior) | 每個事件的時間，標示為 `Diagnostic data event (<event name>)`，並以記錄的二進位檔作為路徑；酬載仍保留在剖析後的輸入中。此時間是遙測用戶端的時鐘，可能與系統時鐘不同。 |
| .NET CLR 使用記錄檔 | 不產生事件：記錄檔中沒有時間。請改用各記錄檔在 `$MFT` 與 USN Journal 中的記錄。其記錄仍保留在剖析後的輸入中。 |
| PowerShell 歷程記錄 | 不產生事件：歷程記錄的各行沒有時間，而 `FileLastWriteTime` 是檔案的時間，不是命令的時間。其記錄仍保留在剖析後的輸入中。 |
| 資源回收筒 | 每個項目被移至回收筒的時間，並附上回收筒的使用者、原始路徑，以及已刪除的內容是否已被收集。這不是清空回收筒的時間，也不是項目本身的檔案時間。 |
| 遠端存取工具記錄檔 | 每個事件的時間，並以工具與事件加上標籤（`AnyDesk session request`、`TeamViewer connection`），以及連線的結束時間。不含時區偏移的本機時間需要 `--assume-offset`；Splashtop 的 `SPLog.txt` 不寫入年份，ScreenConnect 的 `user.config` 不寫入時間，因此這些記錄仍無時間戳記。 |
| Windows Search 索引 | 索引子從每個項目複製而來的建立、修改與存取時間、它為該項目建立索引的時間、Internet Explorer 歷程記錄項目的造訪時間，以及活動的開始與結束；收集器的修改時間只用於屬性存放區沒有其修改時間的項目。ESE 索引與 SQLite 索引皆是如此。建立索引的時間是索引子讀取該項目的時間，而不是使用者開啟它的時間。 |
| [縮圖快取](../artifacts/thumbcache.md#timeline-behavior) | 只有 Windows Vista 的索引有時間：來源檔案的最後修改時間，保存該縮圖的每個快取各一次。這不是縮圖建立或顯示的時間。Windows 7 及之後版本的快取不會產生事件。 |
| Defender 偵測歷程記錄 | 首次偵測、最後一次狀態變更與修復的時間，位於每筆資源記錄上。追蹤開始時間是一個被解讀為 FILETIME 的整數，只有在使用 `--include-interpreted-times` 時才會採用。 |
| Defender 隔離資料 | 項目時間戳記，以及所儲存的資源建立／存取／寫入時間。擷取時間並不是端點活動的證據。 |
| BAM、UserAssist、FeatureUsage | 存在時所記錄的活動欄位，並另外保留機碼最後寫入時間的脈絡。沒有時間的計數器不會產生事件。 |
| RecentDocs、MRU、開啟／另存新檔 MRU、ShellBags、Office | 所記錄的使用／信任／殼層項目時間及機碼脈絡。清單的機碼時間並不是清單中每個項目各自的最後使用時間。 |
| SAM 與 LSA 機密資訊 | 所記錄的帳戶登入／密碼／到期或機密資訊設定中繼資料，以及相關的機碼時間。這些並不能取代驗證事件記錄。 |
| [DPAPI](../artifacts/dpapi.md#timeline-behavior) | 認證管理員認證資訊的最後寫入時間（僅限已開啟者，因為這個時間經過加密）、保存庫認證資訊的最後寫入時間，以及慣用主金鑰的到期時間，並以目標或檔案作為路徑。即使來源是以 `--reveal` 產生的輸出，任何事件也不會包含機密資訊。主金鑰與 CREDHIST 項目本身不含任何時間。 |
| [WMI 存放庫](../artifacts/wmi-repository.md#timeline-behavior) | 不放入時間軸。存放庫標頭時間是 WMI 服務開啟存放庫的時間，而非物件建立或變更的時間。這些紀錄計入無時間紀錄。 |
| 服務、TaskCache、登錄自動啟動項目、BCD | 機碼／設定中繼資料，以及明確記錄的排程工作時間。單憑服務機碼的寫入，並不能證明服務曾經執行。 |
| 網路與 USB | 網路設定檔／租約，以及裝置安裝／連接／移除欄位，並附上登錄機碼脈絡。原生 USB 輸出中，使用者 MountPoints2 的時間會保留其對應的使用者登錄區來源。 |
| 系統資訊、已安裝程式、AppCompat、應用程式歷程 | 明確的安裝、關機、清冊／活動以及機碼中繼資料欄位。原生系統資訊的設定檔／版本陣列會保留其巢狀時間。 |
| 稽核原則、安全性設定、MuiCache、一般登錄區 | 有提供時採用機碼最後寫入時間；無時間戳記的值／計數器仍保留在原生輸入中。 |
| Persistence Hunter | 作為佐證的機碼最後寫入時間，以及相關聯的變更時間。發現項目本身既不是帶有時間戳記的安裝事件，也不是已遭入侵的判定。 |
| Windows 防火牆記錄檔 | 每一行的時間，並以防火牆所做的處置（`Windows Firewall allowed inbound connection`、`Windows Firewall dropped inbound packet`）作為標籤，`INFO-EVENTS-LOST` 行則標為 `Windows Firewall could not log every event`；路徑為通訊協定、位址與連接埠。這些時間是不含時區偏移的本機時間，因此需要 `--assume-offset`。允許的連線並不代表工作階段成功。 |
| IIS | 符合 Sigma 規則之每筆要求的記錄時間，並以規則標題作為時間戳記類型。使用 `--include-iis-requests` 即可在警示之外加入 `IIS-Requests` 的所有資料列。探測或失敗的嘗試也可能符合規則，請確認 HTTP 狀態。 |
| Apache、Nginx 與 Tomcat 存取記錄檔 | `WebAccessLogs-SigmaAlerts` 也是如此：每筆符合的要求都以其要求時間加入，並依記錄的時差轉換為 UTC。使用 `--include-web-requests` 即可加入 `WebAccessLogs-Requests` 的所有資料列；不是存取記錄行的資料列沒有時間，因此不會加入。 |
| Hayabusa | 事件／警示時間戳記，並附上規則、等級、通道、事件 ID 與可取得的詳細脈絡。多條規則以及不同的關聯規則資料列都會分開保留。 |

預設匯出會保留所有時間戳記投影，包括重複的中繼資料；只有與長檔名重複的 8.3 短檔名 FN 時間，會如上所述只寫入一次。它不會進行全域排序，也不會合併重複項。使用 `--sort` 時，重複的投影會被合併；因此資料列數可能少於以相同輸入產生的未排序匯出。時間相同、但意義或證據來源不同的多個時間戳記，在兩種模式中都會保留。判定是否重複的識別依據包括電腦、來源、跡證、記錄、時間意義與復原狀態。合併後的資料列會記錄 `DuplicateCount`，以及數量有上限的替代路徑／來源欄位。不同的來源絕不會只因路徑與時間戳記看起來相似就被合併。無法解析原始來源時，會保留輸入記錄的識別值，以免將不同次收集的資料合而為一。

`--merge-times` 會將同一筆記錄在相同時間、只有意義與來源欄位不同的事件，寫成單一資料列。此時 `TimestampType` 與 `SourceField` 會依投影順序列出所有合併的值，並以 ` | ` 分隔，例如 `MFT SI Data modified | MFT SI Metadata changed | MFT SI Created`。若要篩選某一種意義，必須在該清單中尋找。路徑、來源或 `Details` 不同的事件，仍會各自保留在自己的資料列中。

### 精度、當地時間與假設 { #precision-local-times-and-assumptions }

已知為 UTC 的欄位，以及帶有明確時差的時間戳記，都會正規化為 UTC。原始值及其所記錄的精度都會保留，包括 100 奈秒精度的 FILETIME。來源剖析器或下游的檢視器可能已將時間四捨五入；此命令無法還原已遺失的精度。

有些殼層項目／FAT 欄位即使被上游剖析器加上 `Z` 序列化，實際上仍具有當地時間的語意。時間軸會保留剖析出的值與欄位來源；它無法找回缺少的端點時區，也無法驗證上游所做的轉換。在將這類時間用於精確的跨主機關聯之前，請先查證原始跡證與端點的設定。

不帶時差、而跡證本身也未定義時區的時間戳記，會計為未解析，而不會在未告知的情況下逕自視為 UTC。若證據足以支持，請提供帶正負號的固定時差：

```bash
juntei super-timeline -f Amcache.jsonl --input-artifact amcache \
  --assume-offset "+09:00" -o Timeline.csv
```

僅有日期的值也需要此選項。其午夜基準點會被標示為具有**日精度**的假設；它並不是觀察到的午夜事件。不接受時區名稱與日光節約時間規則。缺漏、為零、無效與超出範圍的值，不會產生虛構的 epoch 事件。明確記錄的有效 1970 年日期則會保留。

預設會排除四種選用類別：

- `--include-collection-times`：收集／分析環境檔案系統上的 LNK／Jump List 來源檔案中繼資料。這些事件會標示為 `collection_filesystem`，與端點活動區隔開來。
- `--include-interpreted-times`：登錄讀取器將一般登錄 QWORD 值呈現為 FILETIME 的結果。這些事件會標示為 `interpreted_value`，因為許多這類值實際上是計數器。
- `--include-iis-requests`：所有 IIS 要求，包括觸發警示的要求。這些事件會標示為 `IIS HTTP request`。流量大的網頁伺服器可能記錄數百萬筆。
- `--include-web-requests`：所有 Apache、Nginx 與 Tomcat 要求，包括觸發警示的要求。這些事件會標示為 `Apache HTTP request`、`Nginx HTTP request` 或 `Tomcat HTTP request`（伺服器不明時為 `Web server HTTP request`）。

## 輸出與略過的記錄 { #output-and-skipped-records }

此指令**只會寫入**以 `-o` 指定的時間軸，格式由 `-t` 選擇（預設為 `csv`，或 `jsonl`）。它不會另外建立無時間戳記記錄、診斷或摘要的附屬檔案，也不會建立逐筆記錄的診斷暫存檔。先前執行留下的附屬檔案不會被更動。

預設輸出採精簡格式並使用 gzip 壓縮。例如 `-o SuperTimeline.csv` 會產生 `SuperTimeline.csv.gz`。若要輸出未壓縮檔案，請使用 `--no-compression`，檔名不要加上 `.gz`。`--full` 會保留原始訊息、詳細資料及 MFT 短檔名的獨立資料列。兩個選項可獨立使用。

精簡輸出只會在雙向配對唯一，且依日期篩選前的 FN 時間戳記相符時，才合併 MFT 短檔名。配對不明確的名稱會保留為獨立資料列。

合併後的短檔名沿用長檔名資料列的剖析後檔案、輸入記錄、位置與來源欄位。若參照不同，請查看 `Details` 中的 `ShortNameInputRecord`、`ShortNameLocation` 或 `ShortNameSourceField`，以找出短檔名的位置。Timesketch 設定檔在兩種模式下都會保留其必要的 message 欄位。

終端摘要會回報時間軸事件數與無時間戳記記錄數。無效時間戳記數與未解析時區數不為零時，會另外顯示。使用 `--sort` 時，還會回報合併的重複項數量。它也會回報有多少短檔名時間併入長檔名的事件，以及在使用 `--merge-times` 時，有多少事件被合併到另一個事件的資料列中。對於不會產生時間軸事件的記錄，以及需要完整跡證脈絡時，請保留原始的剖析結果。

尚待有正當依據的時區假設才能換算的有效日期，會計為未解析時區，而不是無效時間戳記。不會虛構任何時間戳記；沒有可用之對應時間的記錄，也不會以虛構的 epoch 事件插入時間軸。

時間有效但超出所要求範圍的記錄，會計為已篩除，而不是無時間戳記。匯出成功代表所選的剖析後輸入都已順利處理；並不代表每個跡證都已收集、每個欄位都有時間戳記，或每種攻擊都能偵測到。

CSV 匯出可能會將巢狀中繼資料扁平化：系統資訊設定檔、USB 使用者掛載點、殼層項目及其他結構化脈絡，在原生 JSON／JSONL 中可能更為完整。這些欄位很重要時，請使用原生輸入。時間軸無法重建 CSV 匯出時遺漏的資料。不支援的跡證 ID 與格式錯誤的輸入檔案會產生錯誤，而不會以含有部分結果的成功狀態結束。

## 效能與輸出安全性 { #performance-and-output-safety }

輸入會以串流方式平行處理。預設情況下，每個工作執行緒會寫出一段已格式化的事件片段；這些片段會依輸入檔案順序串接，不需要排序，也不需要重新讀取其事件結構。即使處理多個檔案，CSV 也只會有一個標題列。不論工作執行緒數量為何，輸出順序都固定不變；但這並不代表依時間先後排列。

`Input files` 顯示所選剖析後輸入與 Hayabusa 時間軸的合計大小。`Results saved` 顯示所儲存時間軸檔案的大小。兩者都與 `auto-parse` 一樣，使用易讀的 `KiB`／`MiB`／`GiB` 單位。

使用 `--sort` 時，緩衝區內容會溢寫到專用的暫存目錄，再經由有界的合併輪次產生依時間排序的輸出。排序使用完整的整數秒與奈秒，包括 1970 年之前的日期。時間相同的事件，其排列順序不論工作執行緒數量或排序預算為何都固定不變。在中間合併與最終合併期間（包括重複的合併輪次），每處理一個事件，進度列就會前進一格。進度列會在終端機上顯示，輸出被重新導向時則會隱藏。

`--memory-limit` 僅在使用 `--sort` 時適用：它是合計的**排序緩衝區預算**，而不是處理程序的 RSS 上限。輸入記錄、JSON 物件／字串的額外負擔、CSV 緩衝區與合併記錄都需要額外的記憶體。預算較小時，工作執行緒數量會減少。`--max-record-size` 限制單筆剖析輸入記錄的大小（預設 16 MiB）；多行縮排格式的 JSON 陣列／報告會算作一份頂層輸入文件。較大的文件可能需要提高上限，或者最好改用 JSONL。CSV 剖析器的預先讀取也會計入此上限。

除了最終結果之外，暫存磁碟空間還必須容納已格式化的事件片段（預設），或是展開後的排序記錄與合併輪次（`--sort`）。兩種模式都保留輸出先暫存再發布的機制，並會防止發布處理失敗之輸入的結果。一筆記錄可能產生許多事件，因此時間軸可能遠大於輸入。適當時請篩選時間範圍／跡證，並選擇有足夠可用空間的暫存磁碟區。

Ctrl+C 會以合作式取消的方式停止作業：刪除專用的排序／暫存目錄，並以代碼 `130` 結束。在 Linux 與 macOS 上，SIGTERM 與 SIGHUP 也是如此。在讀取、正規化、合併與寫入時間軸的過程中，直到開始發布為止，都會檢查是否已要求取消。無法攔截的強制終止或斷電，仍可能留下暫存檔案。

輸出檔已存在時需要 `-C`。時間軸不得覆寫輸入、清單檔、所參照的本機證據或其受保護的證據目錄。發生輸入錯誤或排序失敗時，既有的時間軸不會被更動。完成的時間軸會先暫存在目的地旁，再以不可分割的單一操作取代目的地檔案。若需要保留先前完整的匯出結果，請每次執行都使用新的輸出檔名。

## 較新的多資料表剖析器 { #newer-multi-table-parsers }

原生 JSON／JSONL 帶有各資料表的名稱。對於獨立的 CSV，瀏覽器、WebCache 與 Outlook 轉換器會依欄位結構描述辨識其資料表，因此即使重新命名 CSV，或使用自動剖析的來源後綴，也不會改變時間戳記的判讀。UAL 維持只採用其明確已知的時間戳記欄位；存取計數器與看似日期但無關的文字，不會被猜測為日期。

Outlook 屬性資料列只有在其宣告的型別為時間或多值時間型別時，才會被投影。包含日期的字串仍然是字串。內嵌郵件會保留其項目 ID 與父項參照，且附件的擷取時間不會取代所儲存的附件時間戳記。無時間戳記的檔案、收件者、連絡人或屬性資料列仍保留在原生輸出中，終端摘要會將它們計入無時間戳記記錄。

相同的 CSV 與 JSONL 輸出結構描述也適用於這些剖析器；新增跡證並不會增加數百個 CSV 欄位。跡證特有的脈絡會保留在 `Details` 中。

## 更多細節 { #further-details }

- [Timesketch CSV／JSONL 匯入](https://timesketch.org/guides/user/import-from-json-csv/)
- [Plaso 時間戳記展開與舊版 CSV](https://plaso.readthedocs.io/en/latest/sources/user/Output-format-l2tcsv.html)
- [Plaso 輸出與格式化](https://plaso.readthedocs.io/en/latest/sources/user/Output-and-formatting.html)
- [證據與判讀](../overview/evidence-model.md)
- [輸出格式](../getting-started/output-formats.md)
