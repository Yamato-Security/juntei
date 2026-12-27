# PowerShell 文字記錄 { #powershell-transcripts }

## 文字記錄的內容 { #what-the-transcripts-record }

使用者執行 `Start-Transcript` 時，PowerShell 會寫入文字記錄；若已透過原則開啟文字記錄功能（群組原則設定 **Turn on PowerShell Transcription**，或 PowerShell 7 的 `powershell.config.json`），則會為每個工作階段寫入文字記錄。文字記錄是一個文字檔案，包含：

- 每個工作階段的標頭：開始時間、使用者與 RunAs 使用者、工作階段設定、電腦及其作業系統版本、主機應用程式及其完整命令列、處理程序 ID，以及 PowerShell 版本表；
- 每個命令：提示字元後接命令文字，以及主控台所顯示的輸出，包括錯誤；
- 使用叫用標頭時（`Start-Transcript -IncludeInvocationHeader`，或原則中的 **Include invocation headers**），每個命令開始的時間；
- 停止文字記錄時寫入的頁尾，其中有結束時間。

<span class="evidence-strength">最佳結論：</span>標頭中的使用者自開始時間起，在該電腦上執行了一個 PowerShell 工作階段，所記錄的命令是在該工作階段中執行，並顯示了所記錄的輸出。使用叫用標頭時，每個命令都在其記錄的時間開始。

## 位置與收集 { #locations-and-collection }

```text
C:\Users\<user>\Documents\PowerShell_transcript.<computer>.<id>.<time>.txt
C:\Users\<user>\Documents\<yyyyMMdd>\PowerShell_transcript.<computer>.<id>.<time>.txt
<OutputDirectory>\<yyyyMMdd>\PowerShell_transcript.<computer>.<id>.<time>.txt
```

未指定 `-Path` 的 `Start-Transcript` 會寫入使用者的 Documents 資料夾（Linux 與 macOS 上為 `$HOME`）。由原則開啟的文字記錄會寫入原則所設輸出目錄下的每日資料夾（`yyyyMMdd`）。未設定輸出目錄時，則寫入使用者的 Documents 資料夾，可能直接寫入，也可能寫入每日資料夾。輸出目錄通常是網路共用：請從 `HKLM\SOFTWARE\Policies\Microsoft\Windows\PowerShell\Transcription`（PowerShell 7 為 `PowerShellCore`）下的 `OutputDirectory` 讀取其位置，並一併收集。Windows PowerShell 2.0 至 4.0 將檔案命名為 `PowerShell_transcript.<time>.txt`。

目錄輸入與 `auto-parse` 會在任何資料夾中找出名為 `PowerShell_transcript.*.txt` 的檔案，比對時不區分大小寫。以 `-Path` 儲存的文字記錄可以使用任何名稱：請以 `-f` 剖析，這個選項會讀取任何含有文字記錄標頭、頁尾或命令開始時間的檔案。Kumade 會在指定 `--command-output` 時收集文字記錄。

## 分析注意事項 { #analyst-cautions }

- **時間為本機時間，且沒有時區偏移。** PowerShell 會寫入電腦的本機時間，精確到秒。與 UTC 跡證比較之前，請先找出電腦的時區（`SYSTEM` 登錄區中的 `TimeZoneInformation`）。
- **沒有叫用標頭時，命令沒有時間。** 只有工作階段的開始與結束有時間，命令則依其執行順序排列。
- **並非每個命令都會被寫入。** 以 `-Command`、`-File` 或 `-EncodedCommand` 執行的指令碼會寫入其輸出，但不會寫入其命令。使用 `-Command` 時，指令碼位於 `HostApplication` 中；使用 `-EncodedCommand` 時，則以 base64 編碼的 UTF-16LE 文字出現在其中。在 `Enter-PSSession` 中輸入的命令會連同遠端提示字元（`[SRV01]: PS C:\>`）一起寫入；`Invoke-Command` 在另一部電腦上執行的內容則不會寫入。
- **工作階段可能在沒有頁尾的情況下結束。** 關閉視窗或結束處理程序不會留下結束時間，最後一個命令的輸出也可能不完整。
- **文字記錄可能被變更或移除。** 除非輸出目錄受到保護，否則文字記錄是位於使用者可寫入資料夾中的純文字。Windows PowerShell 2.0（`powershell.exe -Version 2`，若有安裝）會忽略此原則。缺少文字記錄並不代表 PowerShell 沒有執行過。
- **Juntei 辨識的是 PowerShell 的預設提示字元**（`PS <location>>`）。在命令開始時間之後，無論提示字元為何，下一行都是命令。沒有叫用標頭時，以自訂提示字元輸入的命令會留在輸出中，而以預設提示字元開頭的輸出（例如 `Get-Help` 輸出中的範例）則會被當作命令讀取。

## 使用 Juntei 剖析 { #parse-with-juntei }

```text
Usage: juntei parse-file powershell-transcript <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find PowerShell_transcript.*.txt
  -f, --file <FILE>      Parse one transcript, with any name

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file powershell-transcript -d evidence/ -o transcripts.csv
juntei parse-file powershell-transcript -d evidence/ -t jsonl | jq -r 'select(.EntryType == "Command") | .Command'
juntei parse-file powershell-transcript -f transcript-copy.txt -o transcript.csv
```

CSV 是預設檔案格式。指定 `-t csv`、`-t json` 或 `-t jsonl` 而不指定 `-o` 時，記錄會寫至標準輸出。兩個選項都不指定時，只顯示摘要：計算出的檔案、工作階段與記錄數量、沒有結束的工作階段，以及使用者、電腦與主機應用程式。加入 `-C` 可覆寫現有輸出。即使使用 `-C`，輸出也絕不會寫入並覆蓋任何一個輸入檔案。

Juntei 會依檔案中的順序，為每個工作階段開始、命令、工作階段結束，以及工作階段以外的每段文字，各寫入一筆記錄：

- **標頭依位置讀取。** Windows PowerShell 5.1 會以系統語言寫入標題與標籤（德文寫入 `Startzeit` 與 `Befehlsstartzeit`），因此這些值是依其在標頭中的位置取得。Windows PowerShell 2.0 至 4.0 較短的標頭與 `-UseMinimalHeader` 也能讀取。
- **命令會連同其接續行一起保留。** 當命令的文字不完整時（未閉合的括號、字串、here-string 或註解，或以反引號或管線結尾的行），後續各行都屬於該命令，直到它完整為止。始終未能完整的文字只保留其第一行。命令之後以 `>> ` 開頭的行，是 PowerShell 在輸出之前為後續命令寫入的，也屬於該命令。
- **第一個命令之前的輸出屬於工作階段開始**：例如指出文字記錄檔名的那一行，或指令碼的全部輸出。
- **一個檔案可能有多個標頭。** 使用 `-Append` 附加會將工作階段加入同一個檔案，而處理程序也可能再次寫入其標頭（在使用原則文字記錄的測試中，PowerShell 7 就曾如此）：每個標頭都會開始一個新的工作階段編號。

損毀不會中斷執行。空的檔案，或沒有任何文字記錄標頭、頁尾或命令開始時間的檔案，會被回報並略過。大於 256 MiB 的檔案不會被讀取。

## 編碼 { #encoding }

PowerShell 會寫入 UTF-8（Windows PowerShell 會加上位元組順序記號），或沿用其附加之檔案的編碼。Juntei 可讀取有或沒有位元組順序記號的 UTF-8、帶有位元組順序記號的 UTF-16LE 與 UTF-16BE，以及沒有位元組順序記號的 UTF-16LE。無效的位元組會轉為 U+FFFD，並由 `Problems` 說明。CRLF 與 LF 行尾會被移除。

## 輸出欄位 { #output-fields }

| 欄位 | 判讀 |
|---|---|
| `Time` | 寫入的時間：工作階段的開始時間、命令的開始時間（使用叫用標頭時）或結束時間，以電腦的本機時間表示為 `YYYY-MM-DD HH:MM:SS`。沒有開始時間的命令與工作階段以外的文字為空。 |
| `TimeZone` | 有 `Time` 時為 `Local`。文字記錄不會寫出時區偏移。 |
| `EntryType` | `TranscriptStart`、`Command`、`TranscriptEnd`，工作階段以外的文字則為 `Output`。`InvocationHeader` 記錄的是沒有命令文字的開始時間。 |
| `Session` | 工作階段在檔案中的編號，從 1 開始。工作階段以外為空。 |
| `SessionStart` | 工作階段的開始時間。 |
| `Prompt` | 依寫入原樣的命令前提示字元：`PS C:\Users\alice>`、`PS>`、`PS C:\>>`（巢狀提示字元）或 `[SRV01]: PS C:\>`。 |
| `Location` | 提示字元中的目前資料夾。 |
| `RemoteComputer` | 遠端工作階段的電腦，取自提示字元。 |
| `Command` | 依寫入原樣的命令，包括其接續行與 `>> ` 行。 |
| `Output` | 其後的輸出，直到下一個命令、標頭或頁尾為止，不含前後的空行。在 `TranscriptStart` 上，則為第一個命令之前的輸出。 |
| `User` | 標頭中的使用者（`Username`）。 |
| `RunAsUser` | 標頭中的 RunAs 使用者。 |
| `ConfigurationName` | 工作階段設定，例如 JEA 端點。通常為空。 |
| `Machine` | 電腦名稱。 |
| `OperatingSystem` | 電腦名稱之後的作業系統版本，例如 `Microsoft Windows NT 10.0.19045.0`。 |
| `HostApplication` | 程式及其命令列，有幾行就保留幾行。 |
| `ProcessID` | 工作階段的處理程序 ID。 |
| `PowerShellVersion` | 標頭中的 `PSVersion`。 |
| `PowerShellEdition` | `Desktop`（Windows PowerShell）或 `Core`（PowerShell 7）。 |
| `Details` | 在 `TranscriptStart` 上，為標題與其他版本值（`BuildVersion`、`CLRVersion`、`GitCommitId`、`OS`、`Platform` 等）；在 `TranscriptEnd` 上，為標題。CSV 中為以 `; ` 分隔的 `Label: value` 配對，JSON 中為物件。 |
| `SourceFile` | 讀取的檔案，為相對於輸入目錄的路徑；使用 `-f` 時則為其檔名。 |
| `FirstLine`, `LastLine` | 該記錄在檔案中的第一行與最後一行。 |
| `Problems` | 不是有效日期的時間、被截短的標頭、檔案第一個標頭之前的文字、沒有對應命令的命令開始時間、無效的文字，或非 Unicode 路徑。請勿隱藏。 |

同一工作階段的每筆記錄都會重複其標頭的值，從 `User` 到 `PowerShellEdition`。JSON 與 JSONL 保留相同的欄位：`Session`、`FirstLine` 與 `LastLine` 為數字，`Problems` 為清單，`Details` 為物件，空值為 `null`。

## 時間軸行為 { #timeline-behavior }

`auto-parse` 會將記錄儲存為 `ShellHistory/PowerShellTranscripts.csv`（或 `.json`／`.jsonl`），並加入合併的 `-j` 時間軸。`-Z` 不會變更這些時間：它們沒有可供換算的時區偏移。使用 `--assume-offset` 時，`super-timeline` 會從每個 `Time` 產生一個事件：`PowerShell transcript start`、`PowerShell command (transcript)` 與 `PowerShell transcript end`。沒有開始時間的命令不會產生事件，而是計為無時間的記錄。

若只留下叫用標頭，`PowerShell invocation header (command missing)` 會保留其時間。單憑這一點無法判斷執行了哪個命令，也無法判斷它是否成功執行。

## 調查策略 { #investigation-strategy }

1. 從每個設定檔的 Documents 資料夾、原則的輸出目錄，以及 `$Transcript` 或 `-Path` 所指定的資料夾收集文字記錄。
2. 閱讀 `HostApplication`，找出以 `-Command` 執行的指令碼，並解碼 `-EncodedCommand`。
3. 在命令中搜尋下載、編碼過的命令、對 Defender 及其他安全性設定的變更、認證資訊存取與遠端工作階段，並閱讀輸出，了解哪些成功、哪些失敗。
4. 與 PowerShell 事件記錄（指令碼區塊記錄，事件 4104）、[PowerShell 歷程記錄](powershell-history.md)、處理程序建立事件及 Prefetch 交叉比對。

## 測試過的版本 { #tested-versions }

測試使用公開檔案，以及為測試而寫入的文字記錄：

- plaso 的英文與德文 Windows PowerShell 5.1 文字記錄，已與 plaso 自己的預期值比對：標頭的值，以及命令與輸出。
- PowerShell 7.6.6 在 Linux 上寫入的文字記錄：使用叫用標頭的互動式工作階段、一次 `-Command` 執行、最精簡的標頭及其後附加的工作階段、以結束處理程序方式終止的工作階段，以及原則文字記錄。
- 依 Windows PowerShell 的配置為測試而撰寫的檔案：跨多行的命令、遠端與巢狀提示字元、日期不存在的附加工作階段、以 SYSTEM 身分執行之指令碼的 UTF-16LE 原則文字記錄、Windows PowerShell 2.0 至 4.0 的標頭、缺少開頭的檔案，以及在標頭中被截短的檔案。

## 延伸資訊 { #further-details }

- [PowerShell 歷程記錄](powershell-history.md)：PSReadLine 儲存的輸入命令歷程記錄
- [Microsoft — Start-Transcript](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.host/start-transcript)
- [Microsoft — about_Group_Policy_Settings：Turn on PowerShell Transcription](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_group_policy_settings)
- [Microsoft — about_PowerShell_Config：Transcription](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_powershell_config)
- [Microsoft — about_Logging_Windows：指令碼區塊記錄](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_logging_windows)
- [plaso 的 PowerShell 文字記錄剖析器](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/powershell_transcript.py)
