# .NET CLR 使用記錄檔 { #net-clr-usage-logs }

## 記錄檔記錄了什麼 { #what-the-log-records }

.NET Framework 4 執行階段（CLR）會為它執行的每個程式保存一個小型文字記錄檔，讓 Auto NGen，也就是
[原生映像工作](https://learn.microsoft.com/en-us/dotnet/framework/tools/ngen-exe-native-image-generator#native-image-task)，
能為程式所使用的程式庫編譯原生映像。記錄檔以程式的映像檔案命名，保存在執行該程式之帳戶的設定檔中：

```text
C:\Users\analyst\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\QuillSorter.exe.log
```

記錄檔的各行列出繫結內容，以及程式從全域組件快取（GAC）載入的組件：

```text
1,"fusion","GAC",0
1,"WinRT","NotApp",1
3,"System, Version=4.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089","C:\WINDOWS\assembly\NativeImages_v4.0.30319_64\System\d973369fb896a5260fd1c55d1660e08d\System.ni.dll",0
2,"Microsoft.Activities.Build, Version=4.0.0.0, Culture=neutral, PublicKeyToken=31bf3856ad364e35",0
2,"C:\WINDOWS\system32\WinMetadata\Windows.Data.winmd",1
```

- **`1`** 宣告一個繫結內容，以及其他行用來參照它的編號。桌面程式的記錄檔以 `fusion`/`GAC`（0）與
  `WinRT`/`NotApp`（1）開頭。
- **`3`** 是執行階段從其原生映像載入的組件，並附有該映像的路徑。
- **`2`** 是未使用原生映像而載入的組件。在 `WinRT` 內容中，它是 Windows 執行階段中繼資料檔案的路徑。

記錄檔是以處理程序命名，而不是以 .NET 程式碼命名：裝載執行階段的原生程式（例如 `powershell.exe`）會以
它自己的名稱取得一個記錄檔。程式本身、`mscorlib`、從程式資料夾或以 `Assembly.LoadFrom` 載入的私用 DLL、從
位元組載入的組件，以及特定文化特性的資源組件，都不會列出。

<span class="evidence-strength">最佳結論：</span>具有此映像檔案名稱的 .NET Framework 程式曾以此設定檔的
帳戶身分執行，且其執行階段至少正常關閉過一次。各行列出的是最後寫入該檔案的那次執行所載入的 GAC 組件。
記錄檔沒有路徑、命令列、雜湊或時間。

## 執行階段何時寫入與刪除記錄檔 { #when-the-runtime-writes-and-deletes-a-log }

以下規則來自在 Windows 11（版本 26H2，ARM64）上，以執行階段的 `clr.dll` 4.8.10011.0 的 x64、x86 與 ARM64
組建所做的測試，以及該組建的程式碼。

- **只在執行階段正常關閉時寫入。** 記錄檔只會在 `Main` 傳回或程式呼叫 `Environment.Exit` 時寫入一次。因
  未處理的例外狀況或 `Environment.FailFast` 而結束的程式，或被強制結束的程式，不會寫入記錄檔；正在執行的程式
  的記錄檔要到它結束時才會出現。
- **每 24 小時最多一次。** 執行階段會在啟動時讀取現有記錄檔的最後寫入時間，並在寫入前再讀取一次。如果
  記錄檔是在不到 24 小時前寫入的，該次執行不會變更它。
- **取代整個檔案。** 後來的執行會以新的記錄檔覆寫舊的記錄檔。檔案保留其建立時間，而各行只屬於最近一次執行。
- **超過 32 KiB 就不寫入。** 各行保存在 32 KiB 的緩衝區中。各行放不下的執行完全不會寫入記錄檔。在測試中，
  載入 440 個 GAC 組件的程式寫入了 28,985 位元組的記錄檔，而載入 500 個的程式則沒有寫入。
- **在此組建上，只有設定了登錄值才會寫入。** 測試的組建只有在
  `HKLM\SOFTWARE\Microsoft\.NETFramework`（32 位元程式為
  `HKLM\SOFTWARE\WOW6432Node\Microsoft\.NETFramework`）中的 DWORD 值
  `AllowPotentiallyInsecureAutoNgenBehaviors` 為 1 時才會寫入記錄檔。沒有此值時，不會寫入任何記錄檔。2021 年的
  公開研究描述了預設設定電腦上的記錄檔，因此較早的組建不需要此值也會寫入。更新前寫入的記錄檔會保留到被刪除
  為止。執行階段從何時開始要求此值，並未測試。
- **其他設定。** 執行階段設定 `NGenAssemblyUsageLog`（`HKLM\SOFTWARE\Microsoft\.NETFramework` 或
  `HKCU\SOFTWARE\Microsoft\.NETFramework` 中的字串值，或環境變數 `COMPlus_NGenAssemblyUsageLog`）會取代設定檔
  資料夾：設為 `C:\Temp\ulog` 時，記錄檔寫入了 `C:\Temp\ulog\Microsoft\CLR_v4.0\UsageLogs`。公開研究指出，
  指定不存在的資料夾時，完全不會產生記錄檔。根據執行階段的程式碼，將
  `HKLM\SOFTWARE\Microsoft\.NETFramework\NGen\Policy\v4.0` 中的原則值 `OptimizeUsedBinaries` 設為 0，以及將
  執行階段設定 `UseLegacyJit` 設為 1，也會關閉記錄功能（未測試）。
- **30 天後刪除。** 根據 `NGenTask.exe`（由 `.NET Framework NGEN v4.0.30319` 排程工作執行）的程式碼，此工作
  會讀取記錄檔，然後刪除最後寫入時間超過 30 天的記錄檔，或早於
  `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\SpaceManagement` 下原則值 `MinDaysInDisuse` 所指
  天數的記錄檔。它處理的是執行此工作之帳戶的設定檔，或電腦上的所有設定檔。此部分未測試。若此工作尚未處理某個
  設定檔，其中較舊的記錄檔就會保留。

## 位置與收集 { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Users\<user>\AppData\Local\Microsoft\CLR_v4.0_32\UsageLogs\<program>.log
C:\Users\<user>\AppData\Local\Microsoft\CLR_v4.0_ARM64\UsageLogs\<program>.log
C:\Users\<user>\AppData\Local\Packages\<package>\AC\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Windows\System32\config\systemprofile\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Windows\SysWOW64\config\systemprofile\AppData\Local\Microsoft\CLR_v4.0_32\UsageLogs\<program>.log
C:\Windows\ServiceProfiles\LocalService\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Windows\ServiceProfiles\NetworkService\AppData\Local\Microsoft\CLR_v4.0_32\UsageLogs\<program>.log
```

執行階段會寫入處理程序的 `LOCALAPPDATA` 資料夾之下，因此設定檔就是執行該程式的帳戶。資料夾名稱表示執行階段：
x64 為 `CLR_v4.0`、x86 為 `CLR_v4.0_32`、ARM64 為 `CLR_v4.0_ARM64`。在 ARM64 Windows 上，AnyCPU 或 x64 程式
是在模擬下的 x64 執行階段中執行，並寫入 `CLR_v4.0`；而原生 ARM64 的 Windows PowerShell 則寫入
`CLR_v4.0_ARM64`。以 SYSTEM 身分執行的 32 位元程式會寫入系統設定檔的 `SysWOW64` 複本，因為 Windows 會重新導向
其檔案存取。封裝應用程式會將記錄檔保存在其套件的 `AC` 資料夾之下（未測試）。

請收集每個設定檔的 `AppData\Local\Microsoft\CLR_*` 資料夾，包括系統與服務設定檔。目錄輸入與 `auto-parse`
會讀取 `CLR_*` 資料夾中 `UsageLogs` 資料夾內的每個 `.log` 檔案，不論它位於哪個設定檔或資料夾。位於
`UsageLogs` 旁的 `ngen.log` 是 NGen 工作本身的記錄檔，不會讀取。

## 判讀時間 { #reading-the-times }

記錄檔中沒有時間，Juntei 也不從檔案系統取得任何時間。請從 `$MFT`（`parse-ntfs mft`）與 USN Journal
（`parse-ntfs usn-journal`）讀取記錄檔的檔案時間：

- **建立時間：** 此資料夾中此程式名稱第一次被記錄的正常關閉。如果記錄檔曾被刪除後又重新寫入（例如 NGen
  工作刪除它之後），則是在那之後的第一次執行。
- **最後修改時間：** 寫入目前各行的那次執行，距離前一次寫入至少 24 小時。
- **兩者之間的執行：** 在一次寫入後 24 小時內的執行、異常結束的執行，以及載入太多組件的執行，都不會在檔案中
  留下痕跡。建立時間與修改時間相差不到一秒，表示只有一次被記錄的執行寫入了該檔案。
- **時間是執行的結束。** 執行階段在程式關閉時寫入記錄檔，因此程式是在更早之前啟動的，可能早了幾秒，也可能
  早了幾天。
- 該檔案的 **USN Journal 記錄**，只要日誌仍保有它們，就會顯示檔案何時建立與重新寫入，包括其目前時間已不再
  顯示的寫入。

存取時間不是執行時間。

## 分析注意事項 { #analyst-cautions }

- **名稱只是映像檔案名稱。** 重新命名的複本會以新名稱取得記錄檔，而來自不同資料夾的同名程式會共用一個記錄檔。
  記錄檔不提供路徑或雜湊。
- **設定檔代表帳戶，而不是人。** 以 SYSTEM、LocalService 或 NetworkService 身分執行的服務與排程工作，會寫入
  這些帳戶的設定檔。以其他使用者身分啟動的程式，會寫入該使用者的設定檔。
- **沒有記錄檔幾乎證明不了什麼。** 該程式可能沒有使用 .NET Framework、可能被強制結束或當機、可能在先前被記錄
  的執行後 24 小時內執行、可能載入了太多組件，或可能是在只有設定了
  `AllowPotentiallyInsecureAutoNgenBehaviors` 才寫入記錄檔的組建上執行。NGen 工作、使用者或清理工具也可能
  已刪除記錄檔，而上述執行階段設定也可能關閉記錄功能。
- **各行來自最後一次被記錄的執行。** 較早的執行可能載入了其他組件。
- **Windows 自己的程式也會寫入記錄檔。** Windows 隨附的 .NET 程式與主機的記錄檔（例如
  `powershell.exe.log`）很常見。
- **記錄檔可以被修改。** 每個記錄檔都是位於該帳戶自己設定檔中的文字檔案。

## 使用 Juntei 剖析 { #parse-with-juntei }

```text
Usage: juntei parse-file clr-usage-logs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find CLR usage logs
  -f, --file <FILE>      Parse one log

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file clr-usage-logs -d evidence/ -o clr-usage-logs.csv
juntei parse-file clr-usage-logs -d evidence/ -t jsonl | jq 'select(.User == "SYSTEM")'
juntei parse-file clr-usage-logs -f Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/powershell.exe.log -t json
```

CSV 是預設檔案格式。指定 `-t csv`、`-t json` 或 `-t jsonl` 而不指定 `-o` 時，記錄會寫至標準輸出。兩個選項
都不指定時，只顯示摘要：記錄檔、組件行、執行階段資料夾、使用者與程式。加入 `-C` 可覆寫現有輸出。即使使用
`-C`，輸出也絕不會寫入並覆蓋任何一個輸入檔案。

Juntei 會依路徑順序，為每個記錄檔寫入一筆記錄。一個記錄檔就是最後寫入它的那次執行的一筆記錄：檔名提供程式，
資料夾提供使用者與執行階段。其各行會變成清單。若每行一筆記錄，每一列都會重複程式與使用者，也會讓載入許多
組件的程式看起來像許多事件。

使用 `-f` 時，任何檔案都會被當作使用記錄檔讀取。使用者是從檔案絕對路徑中位於其上方的資料夾讀取，因此以 `-f`
指定的記錄檔仍會保有其使用者。損毀不會中斷執行：空的檔案、全為 NUL 位元組的檔案、被截斷的最後一行、NUL
填補、UTF-16 文字或位元組順序標記（執行階段不會寫入這兩者）、LF 換行、不是 UTF-8 的位元組、未知的行類型、
格式錯誤的行，以及對未宣告內容的參照，都會保留可讀取的部分，並由 `Problems` 說明問題所在。每個檔案最多讀取
1 MiB。

## 輸出欄位 { #output-fields }

| 欄位 | 判讀 |
|---|---|
| `ExecutableName` | 記錄檔的檔名去掉 `.log`：程式的映像檔案名稱，例如 `powershell.exe`。 |
| `User` | 保存該記錄檔之設定檔的帳戶：`Users` 或 `ServiceProfiles` 下的資料夾名稱，系統設定檔則為 `SYSTEM`（其 32 位元複本為 `SYSTEM (SysWOW64)`）。記錄檔不在設定檔的 `AppData\Local` 之下時為空。 |
| `UserSource` | 從資料夾讀取 `User` 時為 `ProfilePath`，否則為空。 |
| `Package` | 封裝應用程式之記錄檔的套件資料夾（`Packages\<package>\AC`）。 |
| `Architecture` | `x64`、`x86` 或 `ARM64`，即寫入該資料夾的執行階段。 |
| `RuntimeFolder` | `CLR_v4.0`、`CLR_v4.0_32`、`CLR_v4.0_ARM64` 或其他 `CLR_` 資料夾名稱。 |
| `AssemblyCount` | 組件行（`2` 與 `3`）的數量。 |
| `NativeImageCount` | 從原生映像載入的組件（`3` 行）的數量。 |
| `AssemblyNames` | 組件的簡單名稱（或中繼資料檔案的名稱），依記錄檔中的順序排列。 |
| `Assemblies` | 依寫入原樣的組件顯示名稱（或中繼資料檔案路徑）。 |
| `NativeImages` | `3` 行的原生映像路徑。 |
| `Contexts` | 繫結內容：`0: fusion, GAC; 1: WinRT, NotApp`。 |
| `SourceFile` | 記錄檔，為相對於輸入目錄的路徑。 |
| `Problems` | 空的或損毀的檔案、其他編碼、格式錯誤的行、未宣告的內容，或與資料夾架構不同的原生映像。請勿隱藏。 |

CSV 以 `; ` 連接清單。在 JSON 與 JSONL 中，`AssemblyNames`、`NativeImages` 與 `Problems` 是字串清單；
`Assemblies` 是物件清單，包含 `Line`、`Assembly`、`Name`、`Version`、`Culture`、`PublicKeyToken`、
`NativeImage` 與 `Context`（內容編號）；`Contexts` 是物件清單，包含 `Line`、`ID`、`Binder` 與 `Scope`。空值
為 `null`。

## 時間軸行為 { #timeline-behavior }

`auto-parse` 會將記錄儲存為 `ProcessExecution/CLRUsageLogs.csv`（或 `.json`／`.jsonl`），並加入合併的 `-j`
時間軸。由於記錄檔中沒有時間，`super-timeline` 不會從它們產生事件；這些記錄仍保留在剖析後的輸入中。若要將
記錄檔放上時間軸，請使用其檔案的 `$MFT` 與 USN Journal 記錄。

## 調查策略 { #investigation-strategy }

1. 依使用者列出程式，找出不是 Windows 自己的 .NET 程式的名稱，或以意料之外的帳戶執行的程式。
2. 閱讀組件名稱：它們顯示程式使用了哪些 .NET 程式庫，例如 `System.Management.Automation`（PowerShell
   引擎）、`System.DirectoryServices` 或 `System.Net.Http`。
3. 使用 `parse-ntfs mft` 與 `parse-ntfs usn-journal`，找出每個記錄檔的建立與修改時間以及 USN Journal 記錄。
4. 將名稱與 [Prefetch](prefetch.md)、[Amcache](amcache.md)、[BAM](bam.md) 及處理程序建立事件（Security 4688
   或 Sysmon 1）比較，以找出程式的路徑與其他執行時間。

## 測試過的版本 { #tested-versions }

測試使用的是執行階段在 Windows 11 版本 26H2（組建 26300，ARM64）實驗室 VM 上以 `clr.dll` 4.8.10011.0 寫入
的記錄檔，來自名稱為虛構的小型測試程式以及 Windows PowerShell。這些程式從 WinRM 工作階段、已登入使用者的
工作階段、網路共用與 `%TEMP%` 執行，以 SYSTEM、LocalService 與 NetworkService 身分執行，並在 x64、x86 與
ARM64 執行階段中執行。它們有正常結束也有異常結束，在 24 小時內與 24 小時後再次執行，並載入了 3 個到超過
500 個 GAC 組件。合成記錄檔涵蓋損毀與轉換過的檔案，以及封裝應用程式的資料夾。另外撰寫的 Python 讀取程式在
每個記錄檔的每個欄位上都得到相同的值。請參閱[剖析器驗證](../resources/validation.md#net-clr-usage-logs)。

## 延伸資訊 { #further-details }

- [Prefetch](prefetch.md)、[Amcache](amcache.md) 與 [BAM](bam.md)：程式執行的其他痕跡
- [主檔案表 ($MFT)](mft.md) 與 [USN 日誌](usn-journal.md)：記錄檔的檔案時間
- [Microsoft: Ngen.exe 與原生映像工作](https://learn.microsoft.com/en-us/dotnet/framework/tools/ngen-exe-native-image-generator#native-image-task)
- [bohops: Investigating .NET CLR Usage Log Tampering Techniques For EDR Evasion](https://bohops.com/2021/03/16/investigating-net-clr-usage-log-tampering-techniques-for-edr-evasion/)
