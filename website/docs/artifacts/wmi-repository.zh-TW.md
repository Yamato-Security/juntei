# WMI 存放庫 { #wmi-repository }

**什麼事件會觸發已儲存的命令或指令碼？觸發時會執行什麼？**

Windows Management Instrumentation (WMI) 讓系統管理員在條件成立時觸發指定的動作，例如在服務狀態變更時寫入記錄。重新開機後訂閱仍可能存在。請一併檢查條件、動作及帳戶，再判斷是否符合預期。

**索引中的訂閱紀錄不能證明訂閱已啟用或曾經執行。**

## 取得一致的複本 { #collection }

從同一部電腦的同一份快照取得資料檔、索引及所有可用的對應檔，並放在同一個資料夾。至少需要一份可讀的對應檔。其他時間的備份可能指向不同的頁面。請分析複本，勿重建存放庫。

```text
Windows\System32\wbem\Repository\
├── OBJECTS.DATA
├── INDEX.BTR
├── MAPPING1.MAP
├── MAPPING2.MAP
└── MAPPING3.MAP
```

## 使用 Juntei 剖析 { #parsing }

使用 `-d` 遞迴搜尋或用 `-f` 指定單一資料檔。只有在輸入來自同一部已知主機時才指定 `--computer`。指定 `-t` 但未指定 `-o` 時，紀錄會寫至標準輸出。輸出檔案預設為 CSV，含換行的指令碼適合使用 JSONL。

```bash
juntei parse-file wmi-repository -d evidence/ -o wmi.csv
juntei parse-file wmi-repository -f Repository/OBJECTS.DATA --computer LAB01 -o wmi.jsonl -t jsonl
juntei auto-parse -d evidence/ -o parsed/ -j combined.jsonl
```

`auto-parse` → `parsed/<host>/Persistence/WMIRepository.csv` · `WMIRepository-logs.txt`

## 追蹤訂閱 { #subscriptions }

從 `Binding` 資料列開始。在同一主機的同一來源檔案內，將 `FilterRecordID` 和 `ConsumerRecordID` 分別與 `RecordID` 比對。篩選器定義監視條件，取用者定義動作。監視的命名空間與儲存訂閱的位置可能不同。

```bash
jq -c 'select(.RecordType == "Binding") | {SourceFile, RecordID, FilterRecordID, ConsumerRecordID}' wmi.jsonl
```

`tests/wmi_repository_cli.rs` · `LAB01` · `root\Lab`

| `RecordType` | `RecordID` | 欄位 |
| --- | --- | --- |
| `Binding` | `9.108` | `FilterRecordID = 6.106` · `ConsumerRecordID = 7.107` |
| `Filter` | `6.106` | `EventNamespace = root\Other` · `Query = SELECT * FROM Example` |
| `Consumer` | `7.107` | `Name = Viewer` · `ScriptingEngine = Demo` |

`Resolved` · `Unresolved` · `Ambiguous` · `MissingReference` · `UnsupportedReference`

參照若遺失、指向遠端、無法唯一識別或格式不受支援，仍會保留原文。缺少目標可能是蒐集不完整。請勿僅依相似名稱或跨不同複本建立關聯。

建立者可能記錄為系統管理員群組。建立者、動作執行帳戶及已登入的使用者可能都不同。

比對預期的軟體清單。從 WMI Activity 記錄或 Sysmon 事件 19–21 尋找註冊證據。要確認執行，請另查 Security 4688 或 Sysmon 1 等處理程序建立事件。請將所有指令碼視為不受信任的文字。

## 輸出欄位 { #fields }

| 欄位 | 判讀方式 |
| --- | --- |
| `RecordType`, `State` | 資料列類型和解碼狀態。類別定義結構，執行個體保存值。 |
| `Comp`, `CompSource` | 主機名稱及其來源。自動剖析會記錄辨識主機的方法，未知時留空。 |
| `User`, `UserSource`, `CreatorSID` | 建立者 SID 及可辨識的已知名稱。無法解析時保留 SID。 |
| `Namespace`, `NamespaceSource`, `ChildNamespace` | 命名空間、辨識依據及命名空間項目的完整子路徑。 |
| `NamespaceOwnerSID`, `NamespaceDACL` | 命名空間安全性描述元的擁有者和按原順序記錄的自主存取權限。存取遮罩為 WMI 權限數值。屬性保留原始位元組。 |
| `Class`, `SuperClass`, `Name` | 類別、父類別及執行個體名稱（如有）。 |
| `EventNamespace`, `QueryLanguage`, `Query`, `EventAccess` | 篩選器指定的事件來源、查詢語言、條件及存取限制。 |
| `ExecutablePath`, `CommandLineTemplate` | 已儲存的執行檔和命令範本。引數可能含有待替換的值。 |
| `ScriptingEngine`, `ScriptFileName`, `ScriptText` | 指令碼引擎、參照檔案和內嵌內容。只有檔名時並不包含檔案內容。 |
| `Filter`, `Consumer`, `MaintainSecurityContext` | 篩選器與取用者的原始路徑，以及是否保留安全性內容。 |
| `FilterStatus`, `FilterRecordID`, `ConsumerStatus`, `ConsumerRecordID` | 各端點的解析結果，以及唯一符合的本機紀錄 ID。 |
| `ClassTimeUTC`, `InstanceTime1UTC`, `InstanceTime2UTC` | UTC 標頭時間，並非建立時間。請參閱[時間軸行為](#timeline-behavior)。 |
| `Properties` | 類別顯示宣告的屬性型別，執行個體顯示帶有型別的值。CSV 在一個儲存格內以 JSON 儲存相同物件。`CIMObjectOffset` 指向資料區域內的位移，不會遞迴解碼內嵌物件。 |
| `SourceFile`, `IndexFile`, `MappingFile`, `MappingGeneration` | 來源相對路徑與同資料夾內的相關檔名。選用可讀的最新一代對應檔。 |
| `IndexKey`, `IndexPage`, `RecordID` | 索引路徑、邏輯索引頁及物件識別碼（邏輯物件頁加項目 ID）。識別時請一併使用來源檔案。 |
| `LogicalPage`, `Offset`, `Size` | 邏輯物件頁、第一個片段的實體位元組位移與索引所記錄的位元組長度。後續頁面可能不連續。 |
| `Problems` | 讀取或解碼錯誤。判斷某個值不存在前請先檢查。 |

## 時間軸行為 { #timeline-behavior }

標頭時間並非物件建立或變更的時間。在 Windows 11 上測試時，WMI 服務執行期間寫入的類別與執行個體，記錄的是服務開啟存放庫的時間，每次寫入再加上 100 奈秒。服務啟動數天後建立的物件，記錄的仍是啟動時間。`InstanceTime2UTC` 與該執行個體所屬類別的 `ClassTimeUTC` 相同。

`ClassTimeUTC` 與 `InstanceTime1UTC` 只能說明 Windows 在該時間或之後最後一次寫入物件。因此 `super-timeline` 不會將 WMI 紀錄放入時間軸，而是計入無時間紀錄。若要確認註冊時間，請查看 WMI Activity 記錄或 Sysmon 事件 19–21。

## 範圍與限制 { #limits }

Juntei 會將同一檔案中的物件對應表和索引對應表配對使用。若同一世代的副本有差異，會優先選擇完整的一組，其次選擇能解碼最多記錄的一組。只有在較新的世代中連一個物件都無法解碼時，才會嘗試較舊的世代。若有無法讀取的對應檔案，結果同樣視為不完整，因為無法得知其世代，而它可能是最新的世代。請查看 `MappingFile` 和 `Problems`，確認使用的檔案及原因。

Juntei 比較副本時也會檢查時間戳記、建立者 SID 和命名空間權限。若記錄數與問題數都相同，會優先選擇能解析兩端的繫結較多的副本，再比較已解析的端點總數。若仍無差異，則依檔名排序選擇第一份副本，並註明評分相同。

`Indexed` 表示可從選定的索引找到。`IndexWithWarnings` 表示存放庫有問題。`Partial` 保留可用欄位。`Undecoded` 表示輸入或物件有問題。這些狀態無法判定訂閱是否仍有效或已刪除。

[Persistence Hunter](../persistence-hunter/index.md#wmi_event_subscription) 另行搜尋原始資料中刪除後可能殘留的字串。重建存放庫或重複使用頁面可能清除舊證據。兩種方法都不會列舉即時 WMI 提供者。

支援 Vista 世代使用 64 字元識別碼的 2.2 格式，不支援舊版 XP 格式。索引走訪與解碼資料量的上限會隨存放庫檔案大小增加，因此大型伺服器的存放庫也能完整讀取。繼承深度同樣有限制。達到任何上限時都會在輸出中說明。

已使用 Windows 7、Windows 10 22H2、Windows 11、Windows Server 2016 和 2019 的資料測試。

## 延伸閱讀 { #further-details }

- [`parse-file wmi-repository`](../commands/execution.md#parse-file-wmi-repository) · [WMI 存放庫](../resources/validation.md#wmi-repository)
- Microsoft Learn · [WMI](https://learn.microsoft.com/en-us/windows/win32/wmisdk/receiving-events-at-all-times) · [`__EventFilter`](https://learn.microsoft.com/en-us/windows/win32/wmisdk/--eventfilter) · [`__FilterToConsumerBinding`](https://learn.microsoft.com/en-us/windows/win32/wmisdk/--filtertoconsumerbinding)
- [Sysmon 1, 19–21](https://learn.microsoft.com/en-us/sysinternals/downloads/sysmon) · [Security 4688](https://learn.microsoft.com/en-us/windows/security/threat-protection/auditing/event-4688)
- [Joachim Metz, dtformats](https://github.com/libyal/dtformats/blob/main/documentation/WMI%20repository%20file%20format.asciidoc) · [Mandiant FLARE, python-cim](https://github.com/mandiant/flare-wmi/tree/master/python-cim) · [Sootmark WMI](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)
