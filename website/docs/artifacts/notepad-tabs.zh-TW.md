# 記事本索引標籤 { #notepad-tabs }

## 檔案記錄的內容 { #what-the-files-record }

Windows 11 的記事本（Microsoft Store 應用程式）啟動時，會還原上次關閉時的索引標籤，包括未儲存的文字。它將這個工作階段保存在其套件資料夾中的兩個資料夾裡：

- **`TabState`**：每個索引標籤一個 `<GUID>.bin` 檔案。從檔案開啟的索引標籤會記載該檔案的路徑、記事本讀取或儲存它時的大小與上次寫入時間，以及它的編碼與行尾符號。每個索引標籤都會記載選取範圍、設定（自動換行、由右至左閱讀順序、Unicode 控制字元，以及在支援 Markdown 的版本中的格式設定）與文字。記事本執行期間，每次變更都會以編輯區塊的形式附加在文字之後：變更的起始位置、刪除了多少字元，以及輸入或貼上的字元。記事本關閉時，會以變更後的文字覆寫舊文字，並捨棄這些區塊。在索引標籤檔案旁，記事本可能會保留兩個小型狀態檔案（`<GUID>.0.bin` 與 `<GUID>.1.bin`），其中記載該索引標籤較新的選取範圍與設定。
- **`WindowState`**：每個視窗兩份副本，`<GUID>.0.bin` 與 `<GUID>.1.bin`。每份副本依序以 ID 列出視窗的索引標籤、使用中的索引標籤，以及視窗的位置與大小。記事本會輪流寫入這兩份副本，因此較舊的那份會落後一次變更，可能仍列出剛關閉的索引標籤。

記事本不會把未儲存的文字存放在其他任何地方：在未命名索引標籤中輸入的筆記，或從未儲存的檔案變更，都只存在於這些檔案中。檔案的每個部分都以 CRC32 總和檢查碼結尾。

<span class="evidence-strength">最佳結論：</span>記事本最後一次寫入其工作階段時，這個使用者的記事本開啟著這些索引標籤，內容是這些文字，而這些檔案在記事本中開啟。這些檔案無法說明索引標籤是何時開啟的，也無法說明文字是何時輸入的。

## 位置與收集 { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\Packages\Microsoft.WindowsNotepad_8wekyb3d8bbwe\LocalState\TabState\
C:\Users\<user>\AppData\Local\Packages\Microsoft.WindowsNotepad_8wekyb3d8bbwe\LocalState\WindowState\
```

請為每個設定檔收集這兩個資料夾。目錄輸入與 `auto-parse` 會讀取名為 `TabState` 或 `WindowState` 的資料夾中，每個以 GUID 命名的檔案（`<GUID>.bin`、`<GUID>.0.bin` 與 `<GUID>.1.bin`），並將同一個 `LocalState` 資料夾下的這兩個資料夾一併讀取。使用者是套件資料夾所在的設定檔資料夾。

關閉索引標籤時，記事本會刪除它的檔案；若有未儲存的文字，會先詢問是否儲存。已關閉索引標籤的檔案可能仍以已刪除檔案的形式留在 `$MFT`、USN Journal 或未配置空間中，而較舊的 WindowState 副本也可能仍列出它。記事本的設定位於套件的 `Settings\settings.dat`，此命令不會讀取。Windows 10 及更早版本的傳統記事本不會保存工作階段，而 Notepad++ 等其他編輯器則將工作階段保存在其他位置。

## 分析注意事項 { #analyst-cautions }

- **只有最後一個工作階段。** 已儲存、已捨棄或已關閉的文字不會留在這些檔案中，記事本上次關閉時寫入文字的編輯，也不再以個別編輯的形式存在。在測試中，編輯區塊只在記事本執行期間存在於檔案中，因此從執行中的電腦收集的檔案可能含有編輯區塊。Juntei 會重播這些編輯，因此 `Text` 就是索引標籤當時顯示的內容。
- **沒有變更的已儲存檔案索引標籤不含文字。** 較新的記事本版本不會為這類索引標籤保存文字、大小或時間：文字就在檔案中。2024 年的版本則會保存文字，也會保存檔案的 SHA-256。對於有未儲存變更的索引標籤，`Text` 保存的是變更後的內容，磁碟上的檔案可能與其不同。
- **`FileModified` 是檔案的時間，而不是使用者的。** 它是記事本讀取檔案或上次儲存檔案時，該檔案的上次寫入時間，精確到 100 奈秒；記事本保存它是為了察覺磁碟上的檔案何時變更。較新的版本只在索引標籤有未儲存變更時保存它。若檔案在 `$MFT` 中的上次寫入時間與其不同，表示檔案在記事本讀取之後曾被變更。
- **已刪除的文字是重建出來的。** `DeletedText` 依序列出編輯區塊移除的字元：連續按 Backspace 或 Delete 的一串刪除是一個項目，選取後直接輸入取代的文字是另一個項目。它包含每一個打錯的字，而且只涵蓋記事本上次關閉以來的編輯。Markdown 索引標籤沒有編輯區塊：記事本會重新寫入整段文字。
- **換行與位置。** 記事本在索引標籤內以 CR 保存換行；Juntei 將其顯示為 LF。檔案本身的行尾符號在 `LineEndings` 中。選取範圍以 UTF-16 程式碼單位計算，換行算作一個單位。在測試中，一個只以 CR 換行的檔案，其 `LineEndings` 為 CRLF。
- **視窗可能落後一次變更。** 目前的 WindowState 副本，是完整且通過 CRC32 檢查的副本中較新的那份。沒有任何視窗列出的索引標籤沒有位置；請確認是否已收集所有 WindowState 檔案。
- **損毀時仍保留可讀取的部分。** 被截斷或未通過 CRC32 檢查的索引標籤檔案，會保留損毀處之前讀取到的值，並由 `Problems` 說明問題所在。損毀的編輯區塊會依讀取到的內容套用。請以其他來源核對這類文字。
- **使用者取自資料夾。** 位於設定檔套件資料夾之外的副本沒有使用者。

## 使用 Juntei 剖析 { #parse-with-juntei }

```text
Usage: juntei parse-file notepad-tabs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Notepad's TabState and WindowState folders
  -f, --file <FILE>      Parse one tab or WindowState file and the files of the same tab or window

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file notepad-tabs -d evidence/ -o notepad-tabs.csv
juntei parse-file notepad-tabs -d evidence/ -t jsonl | jq 'select(.TabStatus == "Unsaved" or .TabStatus == "Modified")'
juntei parse-file notepad-tabs -f LocalState/TabState/a5fe7595-b7c3-4a7a-9c86-a14c41a5812d.bin -t json
```

CSV 是預設檔案格式。指定 `-t csv`、`-t json` 或 `-t jsonl` 而不指定 `-o` 時，記錄會寫至標準輸出。兩個選項都不指定時，只顯示摘要：依使用者列出的記事本資料夾、依類型與狀態計算的索引標籤、WindowState 檔案，以及每個含有未儲存文字的索引標籤，並附上其文字的開頭與未儲存編輯的數量。加入 `-C` 可覆寫現有輸出。即使使用 `-C`，輸出也絕不會寫入並覆蓋任何一個輸入檔案。

使用 `-f` 時，Juntei 也會讀取同一資料夾中屬於同一個索引標籤的檔案（或同一個視窗的另一份副本），因此指定索引標籤檔案會一併讀取其狀態檔案，指定狀態檔案也會一併讀取其索引標籤檔案。名稱不同的檔案（例如匯出的副本）會依內容辨識。大於 128 MiB 的檔案不會讀取。損毀不會中斷執行：不屬於記事本或空白的檔案會列為未讀取，其他檔案則保留可讀取的部分。

## 輸出欄位 { #output-fields }

每個索引標籤檔案（或沒有索引標籤檔案的狀態檔案）是一個 `Tab` 資料列，每份 WindowState 副本是一個 `Window` 資料列。Tab 資料列依其視窗的索引標籤順序排列；Window 資料列排在它們之後，目前的副本排在最前面。

| 欄位 | 判讀 |
|---|---|
| `RecordType` | `Tab` 或 `Window`。 |
| `User`、`UserSource` | 資料夾所在的設定檔，以及 `ProfilePath`。位於設定檔之外的副本為空。 |
| `TabID` | 索引標籤的 GUID，取自其檔名。 |
| `TabType` | `File`（從檔案開啟或儲存至檔案）或 `Untitled`。沒有索引標籤檔案的狀態檔案為空。 |
| `TabStatus` | `Saved`（沒有未儲存變更的檔案索引標籤）、`Modified`（有未儲存變更的檔案索引標籤）、`Unsaved`（有文字的未命名索引標籤）或 `Empty`（沒有文字的未命名索引標籤）。檔案在記事本的未儲存旗標之前就被截斷時為空。 |
| `FilePath` | `File` 索引標籤的檔案，依記事本寫入的原樣。 |
| `FileModified` | 記事本讀取或儲存檔案時，該檔案的上次寫入時間（UTC）。請參閱上方的注意事項。 |
| `SavedFileSize` | 記事本讀取或儲存檔案時，該檔案的大小，以位元組為單位。記事本未保存大小與時間時為空。 |
| `FileSHA256` | 檔案的 SHA-256，2024 年的版本才有；較新的版本不會保存。 |
| `Encoding` | `ANSI`、`UTF-16LE`、`UTF-16BE`、`UTF-8 with BOM` 或 `UTF-8`。 |
| `LineEndings` | `CRLF`、`CR` 或 `LF`，依記事本為該檔案記錄的值。 |
| `Text` | 索引標籤的文字，已重播未儲存的編輯，換行以 LF 表示。不含文字的已儲存檔案索引標籤為空。 |
| `UnsavedChunks` | 文字之後的編輯區塊數量：記事本上次關閉以來的編輯。 |
| `DeletedText` | 編輯區塊移除的文字，每一串連續刪除為一個項目，最多 65,536 個字元。 |
| `SelectionStart`、`SelectionEnd` | 選取範圍或游標位置，以 UTF-16 程式碼單位計算。 |
| `WordWrap`、`RightToLeft`、`ShowUnicode` | 索引標籤的自動換行、由右至左閱讀順序與 Unicode 控制字元設定。 |
| `Formatting` | `Unformatted`、`Markdown` 或 `Markdown syntax`，僅支援 Markdown 的版本才有。 |
| `Options` | 設定之後的選項位元組，以十六進位表示，保留儲存時的原樣。 |
| `WindowID` | 視窗的 GUID：在 Tab 資料列上，是目前副本列出該索引標籤的視窗。 |
| `TabPosition`、`IsActiveTab` | 索引標籤在該視窗中的位置（從 1 開始），以及它是否為使用中的索引標籤。 |
| `TabCount`、`TabOrder` | 在 Window 資料列上：它列出的索引標籤數量，以及依序排列的索引標籤 ID。 |
| `ActiveTabID`、`ActiveTabPosition` | 使用中的索引標籤，以及它的位置（從 1 開始）。 |
| `MissingTabFiles` | 視窗列出、但在一併讀取的 `TabState` 資料夾中沒有索引標籤檔案的索引標籤，例如在較舊副本寫入後才關閉的索引標籤。 |
| `WindowLeft`、`WindowTop`、`WindowRight`、`WindowBottom`、`WindowWidth`、`WindowHeight` | 視窗的位置與大小，以像素為單位，保留儲存時的原樣。最大化的視窗可能從 -8 這類負值開始。 |
| `Sequence` | 狀態檔案或 WindowState 副本的序號：數字最大的最新。 |
| `IsCurrent` | 這份 WindowState 副本是否為用來決定索引標籤位置的那一份。 |
| `SlackBytes` | WindowState 副本的總和檢查碼之後的位元組數。記事本不會縮小這些檔案，因此其中可能殘留較舊索引標籤清單的片段；Juntei 只計算其數量，不會加以解碼。 |
| `SourceFile` | 索引標籤檔案、狀態檔案或 WindowState 副本，為相對於輸入目錄的路徑。 |
| `StateFile` | 顯示其選取範圍與設定的狀態檔案。這些值取自索引標籤檔案時為空。 |
| `Problems` | 未通過的 CRC32 檢查、被截斷的檔案與編輯區塊、超出範圍的值、屬於另一個版本索引標籤檔案的狀態檔案，以及視窗列出但沒有檔案的索引標籤。請勿隱藏。 |

JSON 與 JSONL 保留相同的欄位：數量、位置與視窗的值為數字，設定為 `true` 或 `false`，`DeletedText`、`TabOrder`、`MissingTabFiles` 與 `Problems` 為清單，空值為 `null`。

## 時間軸行為 { #timeline-behavior }

`auto-parse` 會將記錄儲存為 `FileAndFolderOpening/NotepadTabs.csv`（或 `.json`／`.jsonl`），並加入合併的 `-j` 時間軸。`super-timeline` 會從每個索引標籤的 `FileModified` 產生一個事件，標示為 `Notepad tab stored file modification`，並以 `FilePath` 作為路徑，附上使用者。索引標籤檔案本身的寫入時間來自 `$MFT`（[`parse-ntfs mft`](mft.md)），而不是此命令。

## 調查策略 { #investigation-strategy }

1. 閱讀摘要：含有未儲存文字的索引標籤及各自的文字開頭，會依使用者列出。
2. 閱讀 `Unsaved` 與 `Modified` 索引標籤的 `Text`，再查看 `DeletedText`，了解記事本上次關閉以來移除了哪些內容。
3. 將 `FilePath` 當作使用者在記事本中開啟過的檔案清單，並與 [Jump Lists](jump-lists.md)、[LNK 捷徑](lnk.md)、[RecentDocs](recentdocs.md) 及 `$MFT` 比較。將 `FileModified` 與檔案本身的時間比較。
4. 查看較舊的 WindowState 副本與 `MissingTabFiles`，找出最近關閉的索引標籤；並查看 `$MFT` 與 USN Journal，找出已刪除的 `TabState` 檔案，以及記事本寫入這些檔案的時間。

## 測試過的版本 { #tested-versions }

測試使用記事本 11.2609 在實驗室 VM 上的 Windows 11（組建 26300）寫入的檔案，分別在記事本執行期間與關閉之後複製：涵蓋各種編碼、使用 CRLF 與 LF 行尾的檔案索引標籤（已儲存的，以及變更後未儲存的）、含有 Backspace 與 Delete 編輯和一行日文的未命名索引標籤、未儲存就關閉的索引標籤、Markdown 索引標籤，以及第二個視窗。公開測試檔案涵蓋記事本 11.2504（ogmini 的 Notepad-State-Library）、含有由右至左阿拉伯文文字的 2024 年版本，以及支援 Markdown 的組建 26200（AbdulRhman Alfaifi 的 notepad_parser）。其餘情況由合成檔案與損毀檔案涵蓋。另外撰寫的 Python 讀取程式與 notepad_parser 都得到相同的值。請參閱[剖析器驗證](../resources/validation.md#notepad-tabs)。

## 延伸資訊 { #further-details }

- [ogmini 的 Notepad-State-Library](https://github.com/ogmini/Notepad-State-Library) 與[關於 Windows 記事本的部落格文章](https://ogmini.github.io/tags.html#Windows-Notepad)
- [AbdulRhman Alfaifi：Exploring Windows Artifacts: Notepad Files](https://u0041.co/posts/articals/exploring-windows-artifacts-notepad-files/) 與 [notepad_parser](https://github.com/AbdulRhmanAlfaifi/notepad_parser)
- [Jump Lists](jump-lists.md) 與 [LNK 捷徑](lnk.md)：使用者開啟過之檔案的其他痕跡
- [$MFT](mft.md)：索引標籤檔案本身的時間，以及已刪除的索引標籤檔案
