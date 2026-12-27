# 縮圖快取 { #thumbnail-cache }

## 縮圖快取記錄了什麼 { #what-the-thumbnail-cache-records }

檔案總管會將它為圖片、影片、文件、資料夾與其他檔案顯示的縮圖，儲存在每位使用者設定檔中的快取裡，這樣就
不必再重新產生。開啟與另存新檔對話方塊，以及其他向殼層要求縮圖的程式，也使用同一個快取。每張縮圖都以
Windows 產生的影像（BMP、JPEG 或 PNG）保存在一個 64 位元的快取 ID 之下。Windows Search 會為它建立索引的
每個檔案儲存同一個 ID（`System.ThumbnailCacheId`），因此能將縮圖連結到其檔案的路徑。

即使檔案已被刪除或移動，或存放它的磁碟機已被移除，縮圖仍會留在快取中，直到快取被清除（例如使用磁碟清理的
「縮圖」選項）或 Windows 重建快取為止。它呈現的是建立縮圖當時檔案的樣子。

| Windows | 格式版本 | 快取檔案 |
|---|---|---|
| Windows Vista | 20 | `thumbcache_32.db`、`_96`、`_256`、`_1024`、`_sr` |
| Windows 7 | 21 | 與 Windows Vista 相同 |
| Windows 8 | 30 | `thumbcache_16.db`、`_32`、`_48`、`_96`、`_256`、`_1024`、`_sr`、`_wide`、`_exif` |
| Windows 8.1 | 31 | Windows 8 的檔案，再加上 `_1600` 與 `_wide_alternate` |
| Windows 10 與 11 | 32 | `thumbcache_16.db`、`_32`、`_48`、`_96`、`_256`、`_768`、`_1280`、`_1920`、`_2560`、`_sr`、`_wide`、`_exif`、`_wide_alternate`、`_custom_stream` |

數字是該檔案中縮圖的最大尺寸：縮圖的長邊最多為該像素數。Microsoft 並未說明 `sr`、`wide`、`exif`、
`wide_alternate` 與 `custom_stream` 保存了什麼。每個版本也都有 `thumbcache_idx.db`，這是一個索引，針對每個
快取 ID 提供該項目在各快取檔案中的位移。Windows Vista 的索引還保存了產生每張縮圖之來源檔案的最後修改時間。
同一資料夾中的 `iconcache_*.db` 檔案保存的是圖示，而非縮圖，Juntei 不會讀取它們。

<span class="evidence-strength">最佳結論：</span>某個以該使用者身分執行的程式（通常是檔案總管），曾要求為
當時具有此內容的檔案或資料夾產生縮圖。快取既不記錄那是何時發生的，對大多數項目而言也不記錄檔案位於何處：
Windows Search 索引可以提供路徑。

## 位置與收集 { #locations-and-collection }

```text
%LOCALAPPDATA%\Microsoft\Windows\Explorer\thumbcache_*.db       the cache files
%LOCALAPPDATA%\Microsoft\Windows\Explorer\thumbcache_idx.db     the index
```

請收集每個設定檔的整個 `Explorer` 資料夾，也要從磁碟區陰影複製中收集：較舊的副本可能保有目前檔案中已不存在
的縮圖。請一併收集 Windows Search 索引（`Windows.edb`，或 Windows 11 22H2 及之後版本的 `Windows.db`），以便將
縮圖連結到路徑。使用者登入期間，檔案總管會持續寫入這些檔案。

## 分析注意事項 { #analyst-cautions }

- 快取沒有時間。只有 Windows Vista 的索引有一個時間，即來源檔案的最後修改時間（`FileModified`），它既不是
  縮圖建立的時間，也不是縮圖顯示的時間。快取檔案的 `$MFT` 與 USN Journal 記錄會顯示這些檔案何時變更。
- 快取 ID 識別的是檔案，而不是影像：Windows 會為一個檔案的所有縮圖（每種大小各一張）指定相同的 ID。它不是
  影像的雜湊。Windows Search 會為已建立索引的檔案儲存此 ID，因此從未建立索引之檔案的縮圖，無法以這種方式
  連結到路徑。
- `Identifier` 通常是以小寫十六進位表示、不含前導零的快取 ID。對某些項目，Windows 會寫入其他內容：磁碟機
  （`C:\`）、殼層資料夾的類別識別碼（`::{645FF040-5081-101B-9F08-00AA002F954E}` 是資源回收筒），或是以 `?`
  分隔的磁碟區標籤、磁碟區序號與檔案的 NTFS 檔案參照編號，後兩者以十六進位表示（`?180b1e67?1000000006353`
  是在沒有標籤、磁碟區序號為 180B-1E67 的磁碟區上，項目編號 0x6353、序號 1 的 MFT 項目）。Yogesh Khatri
  發現，Windows 8 及之後的版本也可能為卸除式磁碟機與網路共用上的檔案，以及某些已刪除的檔案，寫入檔名或
  UNC 路徑。即使 Windows Search 中查不到任何資料，這些識別碼仍是調查線索。
- `HeaderChecksum` 與 `DataChecksum` 是 Windows 寫入的 CRC-64 總和檢查碼。`invalid` 表示該項目在 Windows
  寫入後遭到損毀或變更。對於超過 1,024 位元組的資料，Windows 的總和檢查碼只涵蓋前 1,024 個位元組，以及其後
  每 400 個位元組中的 4 個位元組，因此 `valid` 並不能證明每個位元組都未經變更。`SHA256` 涵蓋整張影像。
- `Width` 與 `Height` 來自影像本身；從 Windows 8 起，`StoredWidth` 與 `StoredHeight` 是項目標頭所記載的值。
  在所有經過測試、由 Windows 寫入的快取中，兩者皆相同。
- 當索引沒有指向該項目時，`InIndex` 為 `false`：例如檔案中殘留的較舊縮圖副本，或與快取檔案在不同時間複製
  的索引。沒有 `Cache` 的資料列是一個索引項目，其快取項目並未被讀取：可能是快取檔案未被收集，或其中已不再
  保有該縮圖。
- 擷取（carving）出的項目（`Carved` 為 `true`）是在快取檔案的未使用空間中或損毀處之後找到的：也就是 Windows
  已不再使用的縮圖。經過測試、由 Windows 寫入的快取中，沒有任何一個含有這類項目。
- Windows 8.1 及之後的版本所寫入的 `IndexFlags` 值，經常保存來源影像的大小（900 × 600 的圖片為
  `0x0000000000384258`），但並不可靠。Juntei 依寫入時的原樣顯示這些值。

## 使用 Juntei 剖析 { #parse-with-juntei }

```text
Usage: juntei parse-file thumbcache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find thumbcache_*.db files
  -f, --file <FILE>      Parse one cache file (with the thumbcache_idx.db beside it) or an index

Output:
  -o, --output <FILE>       Save one record per entry
  -t, --output-type <TYPE>  csv, json, or jsonl
  -x, --extract <DIR>       Save each cached image, a folder per cache file
  -C, --clobber             Overwrite existing output and images
```

```bash
juntei parse-file thumbcache -d evidence/ -o thumbcache.csv --extract thumbnails/
juntei parse-file thumbcache -f Explorer/thumbcache_256.db -t jsonl
juntei parse-file thumbcache -d evidence/ -t jsonl | jq 'select((.Identifier // "") | test("[?:]"))'
```

CSV 是預設檔案格式。指定 `-t csv`、`-t json` 或 `-t jsonl` 而不指定 `-o` 時，記錄會寫至標準輸出。兩個選項
都不指定時，只顯示摘要：讀取的快取檔案與索引、含有影像資料的項目與擷取出的項目、沒有快取項目的索引項目、
總和檢查碼不符的項目，以及依使用者計算的項目數。即使使用 `-C`，輸出也絕不會寫入並覆蓋任何一個輸入檔案。

使用 `-d` 時，Juntei 會逐一資料夾讀取名為 `thumbcache_*.db` 的檔案，並將每個資料夾中的快取檔案與該資料夾的
`thumbcache_idx.db` 配對。名稱與縮圖快取相同、但實際上不是縮圖快取的檔案，會計入摘要並略過。使用 `-f` 時，
無論檔名為何，Juntei 都會讀取該檔案；若快取檔案旁有 `thumbcache_idx.db`，也會一併讀取。

損毀不會中斷執行。Juntei 從第一個項目開始逐一追蹤項目；當某個項目無法追蹤時，它會在檔案的其餘部分搜尋標頭
總和檢查碼相符的項目，並以相同方式搜尋未使用的空間。被截斷、宣稱的位元組數超過檔案所含，或識別碼或影像超出
項目結尾的項目，仍會保留可讀取的部分，並由 `Problems` 說明問題所在。大於 4 GiB 的快取檔案、大於 64 MiB 的索引，
以及 Windows 8 發行前版本的快取（版本 26 與 28）不會被讀取。

### 影像 { #images }

`--extract` 會為每個含有影像資料的快取檔案建立一個資料夾 `<DIR>/<user>/<cache file>/`；路徑中沒有指名使用者
時則為 `<DIR>/<cache file>/`。當兩個快取檔案會共用同一個資料夾時，例如某個快取檔案與其來自磁碟區陰影複製的
副本，第二個資料夾會加上編號（`thumbcache_256.db_2`）。每張影像都依 Windows 儲存時的原樣儲存，並以其快取
檔案與 `EntryIndex` 命名：`thumbcache_256.db_0007.jpg`，副檔名依其類型為 `.bmp`、`.jpg` 或 `.png`，資料不是
Juntei 能辨識的影像時則為 `.bin`。沒有資料的項目不會儲存任何內容。若未指定 `-C`，已存在的影像不會被取代，
並會在該項目的 `Problems` 中註明。快取檔案本身永遠不會被取代，即使指定 `-C` 也一樣。

## 輸出欄位 { #output-fields }

| 欄位 | 判讀 |
|---|---|
| `SourceFile` | 快取檔案；沒有快取項目的索引項目則為 `thumbcache_idx.db`。為相對於輸入目錄的路徑（使用 `-f` 時為其檔名）。 |
| `User` | 檔案所在設定檔資料夾所屬的使用者，取自其路徑。 |
| `Cache` | 項目所在的快取，取自其檔案標頭：`16` 至 `2560`、`sr`、`wide`、`exif`、`wide_alternate` 或 `custom_stream`（該版本未命名的類型則為 `type 14`）。索引項目則為空。 |
| `EntryIndex` | 項目在檔案中的編號，依檔案中的順序從 0 起算，與其影像的檔名所用的編號相同。 |
| `CacheID` | 快取 ID，16 個十六進位數字。請參閱[將縮圖連結到其檔案](#link-a-thumbnail-to-its-file)。 |
| `Identifier` | 項目的識別碼字串。請參閱上方的注意事項。 |
| `ImageType` | `BMP`、`JPEG` 或 `PNG`，依資料的簽章判斷，或為 `unknown`。項目沒有資料時為空。 |
| `Width`、`Height` | 影像的像素大小，取自其標頭。 |
| `DataSize` | 項目標頭所記載的影像資料大小，以位元組為單位。沒有縮圖的項目為 0。 |
| `SHA256` | 影像資料的 SHA-256。 |
| `ImageFile` | 使用 `--extract` 時：儲存的影像。 |
| `FileModified` | Windows Vista：產生縮圖之來源檔案的最後修改時間，取自索引（UTC）。 |
| `InIndex` | 索引指向此項目時為 `true`，未指向時為 `false`；若快取檔案旁沒有讀取到同一版本的索引，則為空。 |
| `IndexCaches` | 索引為該快取 ID 指名的快取，以 `; ` 連接。 |
| `IndexFlags` | 該快取 ID 之索引項目的旗標，依寫入時的原樣以十六進位表示。 |
| `HeaderChecksum`、`DataChecksum` | `valid` 或 `invalid`：項目的 CRC-64 總和檢查碼是否相符。無法讀取資料時，`DataChecksum` 為空。 |
| `Extension` | Windows Vista：項目所保存的副檔名。 |
| `StoredWidth`、`StoredHeight` | Windows 8 及之後版本：項目標頭中的縮圖大小。 |
| `FormatVersion`、`WrittenBy` | 格式版本，以及寫入該版本的 Windows 版本：`Windows Vista`、`Windows 7`、`Windows 8`、`Windows 8.1` 或 `Windows 10 or 11`。 |
| `Offset` | 項目在快取檔案中的起始位置，或索引項目在索引中的起始位置。 |
| `Carved` | 在未使用的空間中或損毀處之後找到的項目為 `true`。 |
| `Problems` | 損毀：被截斷的項目、超出其項目範圍的識別碼或影像、項目不可能具有的大小、無法儲存的影像，以及指向某個位移、但快取檔案在該處沒有具備其快取 ID 之項目的索引項目。請勿隱藏。 |

JSON 與 JSONL 保留相同的欄位，數字與布林值帶有型別，項目沒有的值為 `null`，`IndexCaches` 與 `Problems` 則為
清單。不屬於任何單一項目的損毀，例如最後一個項目之後的資料，或標頭計數的項目多於實際所含的索引，會在執行時
的訊息中回報。

## 將縮圖連結到其檔案 { #link-a-thumbnail-to-its-file }

Windows Search 索引在每個項目的屬性中保存 `System_ThumbnailCacheId`：位於 CSV 輸出的 `OtherProperties` 中，
以及 JSON 與 JSONL 的 `Properties` 中。`parse-ese windows-search`（`Windows.edb`）與 `parse-sqlite windows-search`
（Windows 11 22H2 及之後版本的 `Windows.db`）都會將其顯示為十進位數字；以 16 位數的十六進位表示時，它就是
`CacheID`。下列指令碼會印出每個具有縮圖之已建立索引項目的路徑，以及保存該縮圖的快取：

```bash
juntei parse-file thumbcache -d evidence/ -t jsonl > thumbcache.jsonl
juntei parse-ese windows-search -d evidence/ -t jsonl > search.jsonl
python3 link-thumbnails.py thumbcache.jsonl search.jsonl
```

```python
import json, sys

thumbs = {}
for line in open(sys.argv[1], encoding="utf-8"):
    row = json.loads(line)
    thumbs.setdefault(row["CacheID"], []).append(row)

for line in open(sys.argv[2], encoding="utf-8"):
    item = json.loads(line)
    for prop in item.get("Properties") or []:
        if prop["Name"] == "System_ThumbnailCacheId" and isinstance(prop["Value"], int):
            cache_id = f"{prop['Value']:016X}"
            for row in thumbs.get(cache_id, []):
                print(item["ItemPath"], cache_id, row["Cache"], row["SourceFile"], sep="\t")
```

索引中找不到其快取 ID 的縮圖，仍可藉由磁碟區陰影複製中較舊的索引副本、其 `Identifier`，或以肉眼比對。

## 時間軸行為 { #timeline-behavior }

`auto-parse` 會將項目儲存為 `FileExistence/Thumbcache.csv`（或 `.json`／`.jsonl`），並加入合併的 `-j` 時間軸。
它不會儲存影像：如需影像，請對收集到的資料夾執行 `parse-file thumbcache --extract`。從磁碟映像檔中，會複製
快取檔案與索引。使用 `-Z` 時，Windows Vista 的 `FileModified` 時間會以其時區偏移顯示。

`super-timeline` 會為每個 Windows Vista `FileModified` 時間產生一個事件
`Thumbnail source file last modified (Windows Vista thumbnail index)`，附有快取 ID、快取與影像的詳細資料。
保存該縮圖的每個快取都會產生一列，因此也會各產生一個時間相同的事件。Windows 7 及之後版本的快取沒有時間，
因此 `super-timeline` 不會從中產生事件。

## 調查策略 { #investigation-strategy }

1. 使用 `--extract` 儲存影像並逐一檢視：圖片、文件、資料夾預覽與影片畫格，可能呈現其後已被刪除的內容。
2. 如上所述，使用 Windows Search 索引將快取 ID 連結到路徑。查看無法連結之項目的 `Identifier`：磁碟機、
   磁碟區、卸除式媒體與網路路徑，指向電腦本身磁碟以外的檔案。
3. 在不同使用者之間、不同電腦之間，以及與其他地方找到的影像比較 `SHA256` 值：兩個設定檔中有相同的縮圖，
   表示兩位使用者可能看過同一張圖片。
4. 使用快取檔案的 `$MFT` 時間與 USN Journal 記錄，以及它們在磁碟區陰影複製中的副本，縮小縮圖寫入時間的範圍。

## 測試過的版本 { #tested-versions }

測試使用 DFIR Artifact Museum 公開的 Windows 11 快取，以及同一部電腦的 Windows Search 資料庫（依快取 ID 連結
7 個項目）；Windows 11 版本 26H2（組建 26300）在實驗室 VM 上為測試用影像寫入的快取，其快取 ID 由 Windows
透過其縮圖 API 與 Windows Search 屬性回報；以及每個格式版本的合成快取與損毀的檔案。fox-it 的
dissect.thumbcache 中 Windows Vista、7、8.1、10 與 11 的測試快取、Greendale 範例的 Windows 7 快取，以及
Museum 的 Windows 10 快取，也都經過讀取與比較，但不屬於測試的一部分。目前沒有 Windows 8 寫入的快取（版本 30）
可用：該版本依循公開的配置。請參閱[剖析器驗證](../resources/validation.md#thumbnail-caches)。

## 延伸資訊 { #further-details }

- [Windows Search 索引](windows-search.md)：縮圖所屬檔案的路徑
- [資源回收筒](recycle-bin.md)、[$MFT](mft.md) 與 [USN Journal](usn-journal.md)：這些檔案是否仍然存在
- [libwtcdb: Windows Explorer thumbnail cache database format](https://github.com/libyal/libwtcdb/blob/main/documentation/Windows%20Explorer%20Thumbnail%20Cache%20database%20format.asciidoc)
- [Thumbcache Viewer](https://github.com/thumbcacheviewer/thumbcacheviewer)
- [dissect.thumbcache](https://github.com/fox-it/dissect.thumbcache)
- [Velociraptor artifact exchange: Windows.Forensics.ThumbCache](https://github.com/Velocidex/velociraptor-docs/blob/master/content/exchange/artifacts/ThumbCache.yaml)
