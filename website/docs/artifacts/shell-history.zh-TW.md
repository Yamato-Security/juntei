# Unix Shell 與 REPL 歷程記錄 { #unix-shell-and-repl-history }

## 歷程記錄的內容 { #what-the-histories-record }

Unix shell 以及 Python 與 Node.js 的提示字元（REPL）會將在其中輸入的命令儲存到使用者主資料夾中的檔案。在 Windows 上，這些檔案來自 Git Bash、在 Windows 上執行的 Python 與 Node.js，以及 WSL 發行版的 Linux 檔案系統：

| 檔案 | 寫入者 | 時間 |
|---|---|---|
| `.bash_history` | bash（Git Bash、WSL、Cygwin 與 MSYS2） | 僅在設定了 `HISTTIMEFORMAT` 時：每個命令之前有一行 `#<seconds>` |
| `.sh_history` | ksh93（二進位檔案），或 POSIX 模式的 bash（文字） | 無 |
| `.zsh_history`、`.zhistory` | zsh | 僅在使用 `EXTENDED_HISTORY` 時：每個命令的開始時間與執行了多久 |
| `.local\share\fish\fish_history` | fish | 每個命令最後一次執行的時間（`when`）；在 fish 4.8 及更新版本中，執行過不只一次的命令還有第一次執行的時間（`added_when`） |
| `.python_history` | Python 的提示字元：GNU readline、libedit（例如 macOS 上），或 Python 3.13 及更新版本的新 REPL（在 Windows 上也是） | 無 |
| `.node_repl_history` | Node.js 的提示字元（不指定指令碼執行的 `node`） | 無 |

<span class="evidence-strength">最佳結論：</span>有人在該使用者的帳戶（或 WSL 使用者的帳戶）中，於該程式的提示字元輸入了這個命令；若有時間，則是在 shell 記錄的那個時間輸入的。歷程記錄項目無法說明命令是否成功，也無法說明它做了什麼。

## 位置與收集 { #locations-and-collection }

```text
C:\Users\<user>\.bash_history                      Git Bash; also .python_history, .node_repl_history and the others
C:\Users\<user>\.local\share\fish\fish_history
C:\Users\<user>\AppData\Local\Packages\<distribution package>\LocalState\rootfs\home\<user>\.bash_history
C:\Users\<user>\AppData\Local\Packages\<distribution package>\LocalState\rootfs\root\.bash_history
C:\Users\<user>\AppData\Local\lxss\home\<user>\.bash_history       the first WSL release
C:\Users\<user>\AppData\Local\lxss\root\.bash_history
C:\Users\<user>\AppData\Local\wsl\<distribution>\rootfs\home\<user>\.bash_history
C:\WSL\<distribution>\rootfs\home\<user>\.bash_history              a distribution imported to a folder
```

在上述每一個主資料夾，以及服務與系統設定檔（`C:\Windows\ServiceProfiles\<account>`、`C:\Windows\System32\config\systemprofile`）中，都會讀取相同名稱的檔案。WSL 1 將每個發行版的檔案存放在 `rootfs` 資料夾中。WSL 2 則將它們存放在 `ext4.vhdx` 磁碟中，Juntei 不會讀取這個磁碟：請將歷程記錄從磁碟中複製出來（例如在 Linux 中掛接該磁碟），再以 `-d` 或 `-f` 剖析。

目錄輸入與 `auto-parse` 只會讀取設定檔或 WSL 主資料夾中的這些名稱，比對時不區分大小寫：例如位於 `Documents` 中的 `.bash_history` 不會被讀取。`HISTFILE`、`PYTHON_HISTORY`、`NODE_REPL_HISTORY` 與 `fish_history` 變數可以讓歷程記錄以其他名稱或在其他位置儲存，而 Cygwin 與 MSYS2 也有各自的主資料夾（`C:\cygwin64\home\<user>`、`C:\msys64\home\<user>`）：請以 `-f` 剖析這些檔案。這個選項可讀取任何檔案，並在無法從名稱判斷格式時，依內容辨識格式。Kumade 會收集使用者設定檔與 WSL 發行版中的歷程記錄。

## 分析注意事項 { #analyst-cautions }

- **大多數項目沒有時間。** bash 只有在儲存檔案的 shell 中設定了 `HISTTIMEFORMAT` 時才會寫入時間戳記（大多數發行版都不會設定），zsh 只有在使用 `EXTENDED_HISTORY` 時才會寫入，而 Python、Node.js 與 ksh93 從不寫入。沒有時間的項目依儲存順序排列。請利用檔案的修改時間與其他跡證推定它們在時間軸上的位置。
- **時間是 shell 記錄命令的時間。** bash 與 fish 會記下命令輸入的時間，也就是執行之前；zsh 則記下開始時間與執行了多久。fish 重寫檔案後（大約每 25 個命令重寫一次），執行過多次的 fish 項目會在 `when` 中保留最後一次執行的時間。fish 4.8 及更新版本還會在該項目的 `added_when` 中保留第一次執行的時間。
- **歷程記錄在 shell 結束時才會儲存。** bash、Python、Node.js 與 zsh（除非設定了 `INC_APPEND_HISTORY` 或 `SHARE_HISTORY`）會在工作階段結束時寫入歷程記錄，fish 則在每個命令之後寫入。關閉視窗或強制結束處理程序，可能使某個工作階段沒有被記錄下來；而在收集時仍在執行的工作階段，其命令不會出現在檔案中。
- **並非每個命令都會被儲存。** 使用者可以關閉或清除歷程記錄（`unset HISTFILE`、`history -c`、`HISTFILE=/dev/null`、`fish --private`），不儲存以空格開頭的命令（bash 的 `HISTCONTROL`、zsh 的 `HIST_IGNORE_SPACE`，fish 則預設如此）或重複的命令，也可以編輯或刪除檔案。各 shell 也只保留最新的項目（bash 預設 500 筆，Node.js 為 1,000 筆）。缺少某個命令無法證明任何事。
- **bash 的多行命令。** 有時間戳記時，時間戳記行之後到下一個時間戳記行之前的各行構成一個項目，這與設定 `HISTTIMEFORMAT` 時 bash 的讀取方式相同。未設定 `HISTTIMEFORMAT` 的 shell 之後附加到這類檔案的命令看起來完全相同，會成為前一個項目的一部分；請逐行閱讀較長的項目。沒有時間戳記時，bash 會將多行命令存成一行（`cmdhist`），或在使用 `lithist` 時存成多行，而這些行與各自獨立的命令無法區分。
- **Node.js 會留下舊的文字。** Node.js 會從檔案開頭覆寫歷程記錄，但不會截短檔案，因此當歷程記錄變短時，較舊、較長的那一行的結尾會留在新的各行之後：最後一行可能是兩個命令混在一起（Juntei 的測試中就有一個這樣的例子）。
- **ksh93 會將以 `r` 或 `hist -s` 執行的命令寫入兩次。** 它會寫入輸入的內容（`r print`），將其標示為已取消，再寫入實際執行的命令。Juntei 會將已取消的命令保留為沒有 `EntryNumber` 的資料列。
- **使用者是資料夾名稱。** `User` 是 Windows 設定檔資料夾（`Users\<name>`）或 Linux 主資料夾（`home\<name>` 或 `root`），後者在 WSL 中是 Linux 帳戶，而非 Windows 帳戶。設定檔資料夾的名稱可能與帳戶名稱不同。

## 使用 Juntei 剖析 { #parse-with-juntei }

```text
Usage: juntei parse-file shell-history <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find history files in profiles and WSL home folders
  -f, --file <FILE>      Parse one history file, with any name

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file shell-history -d evidence/ -o shell-history.csv
juntei parse-file shell-history -d evidence/ -t jsonl | jq -r 'select(.Time != null) | [.Time, .User, .Command] | @tsv'
juntei parse-file shell-history -f copied/.zsh_history -o zsh-history.csv
```

CSV 是預設檔案格式。指定 `-t csv`、`-t json` 或 `-t jsonl` 而不指定 `-o` 時，記錄會寫至標準輸出。兩個選項都不指定時，只顯示摘要：每種 shell 的檔案與項目數量、有時間的項目數量、最早與最晚的時間，以及使用者。加入 `-C` 可覆寫現有輸出。即使使用 `-C`，輸出也絕不會寫入並覆蓋任何一個輸入檔案。

Juntei 會依檔案中的順序，為每個歷程記錄項目寫入一筆記錄，並以寫入該格式的程式讀回它的方式來讀取每種格式：

- **bash**：每行一個命令。以 `#` 開頭、後接數字的行是時間戳記（bash 5.3 的 `HIST_TIMESTAMP_START`），其後的各行構成一個命令。值為 0、過大、早於 2004 年（bash 開始寫入時間戳記的年份），或 `#` 之後含有數字以外字元的時間戳記，可能是命令中的一行，因此不會當作時間，並由 `Problems` 說明。後面沒有命令的時間戳記會成為沒有命令的資料列。換行字元之前的 CR 會被移除。bash 不會讀取沒有換行字元的最後一行；Juntei 會顯示這一行並加以註明。
- **zsh**：以 `\` 結尾的行會延續到下一行。`: <start>:<elapsed>;<command>` 提供開始時間與執行時間長度（舊版寫入的結束時間也能算出執行時間長度）。zsh 經 metafy 處理的位元組會被解碼，開頭的 `\:` 則視為 `:`。以 `:` 開頭但不符合此格式的行會完整顯示（zsh 會從中讀出一個空命令）。
- **fish**：每個 `- cmd:` 項目及其 `when`、`added_when` 與 `paths` 行；`\\` 與 `\n` 是僅有的跳脫序列。fish 會忽略的行會保留為沒有 `EntryNumber` 的資料列，並附上原因。
- **Python**：每行一個命令。新的 REPL 會以 CR 結束多行命令中除最後一行以外的每一行；這些行構成一個命令。以 `_HiStOrY_V2_` 開頭的檔案屬於 libedit，其跳脫序列（`\040`、`\M-`、`\^`）會被解碼。
- **Node.js**：每行一個命令，最新的在前：第一行的 `EntryNumber` 最大。Node.js 24 及更新版本會將多行命令存成一行，其中各行以相反順序排列並以 CR 分隔；Juntei 會依輸入的順序顯示。
- **ksh93**：以位元組 0x81 開頭的 `.sh_history` 是 ksh93 的二進位歷程記錄：命令以 NUL 結尾，位於命令編號標記與取消標記之間。不是以此位元組開頭的 `.sh_history` 會當作 bash 的檔案讀取。

使用 `-f` 時，名稱不屬於上述任何一種的檔案會依內容判斷：zsh 的延伸格式行、bash 的時間戳記、fish 的項目、libedit 的第一行，或 ksh93 的第一個位元組。其他文字則以每行一個命令讀取，並由 `Problems` 說明無法辨識格式。

損毀不會中斷執行。無效的 UTF-8 會轉為 U+FFFD，超過 1 MiB 的命令會被截斷，大於 256 MiB 的檔案只讀取到該大小，每種情況都會在 `Problems` 中註明。沒有任何項目的檔案（空的，或只有標頭）會被回報並略過。

## 輸出欄位 { #output-fields }

| 欄位 | 判讀 |
|---|---|
| `Time` | shell 記錄命令的時間（UTC）：bash 的時間戳記、zsh 的開始時間，或 fish 的 `when`（最後一次執行）。檔案中沒有該項目的時間時為空。 |
| `DurationSeconds` | 命令執行了多久，取自 zsh 的延伸歷程記錄。 |
| `FirstRunTime` | fish 的 `added_when`：命令第一次執行的時間，在 fish 將重複的執行合併為一個項目時仍會保留（UTC）。 |
| `Shell` | `bash`、`sh`（bash 的文字 `.sh_history`）、`ksh`、`zsh`、`fish`、`python` 或 `node`。以 `-f` 讀取的檔案無法辨識格式時為空。 |
| `Command` | 程式讀回時的命令原樣，多行命令包含其換行字元。沒有命令的時間戳記為空。 |
| `EntryNumber` | 依程式計算方式的項目編號，最舊的為 1。程式不計入的資料列為空：沒有命令的 bash 時間戳記、fish 會忽略的行、已取消或被截斷的 ksh93 命令。 |
| `LineNumber` | 項目在檔案中的第一行。ksh93 的二進位檔案為空。 |
| `Offset` | 項目第一行或 ksh93 命令的位元組位移。 |
| `User` | 使用者，取自設定檔資料夾（`Users\<name>`，系統設定檔為 `SYSTEM`）或 WSL 主資料夾（`home\<name>`、`root`）。 |
| `UserSource` | `ProfilePath`（Windows 設定檔資料夾）或 `HomePath`（WSL 發行版中的 Linux 主資料夾）。 |
| `Profile` | 該檔案或 WSL 發行版所在的 Windows 設定檔資料夾。 |
| `Distribution` | WSL 發行版：套件名稱（`CanonicalGroupLimited.Ubuntu_79rhkp1fndgsc`）、`AppData\Local\wsl` 或其他 `WSL` 資料夾下的資料夾，或第一版 WSL 的 `lxss`。 |
| `Paths` | fish 隨命令儲存的路徑。CSV 中以 `; ` 分隔。 |
| `SourceFile` | 讀取的檔案，為相對於輸入目錄的路徑；使用 `-f` 時則為其檔名。 |
| `Problems` | 任何與程式寫入方式不符之處：異常的時間戳記、程式會忽略的行、已取消或被截斷的命令、檔案結尾沒有換行字元的行、無效的文字、依內容辨識出的格式。請勿隱藏。 |

JSON 與 JSONL 保留相同的欄位：`DurationSeconds`、`EntryNumber`、`LineNumber` 與 `Offset` 為數字，`Paths` 與 `Problems` 為清單，空值為 `null`。

## 時間軸行為 { #timeline-behavior }

`auto-parse` 會將記錄儲存為 `ShellHistory/ShellHistory.csv`（或 `.json`／`.jsonl`），並加入合併的 `-j` 時間軸。`-Z` 會以其時區偏移顯示這些時間。`super-timeline` 會為每個有時間的項目產生一個 `<shell> command (history)` 事件（例如 `bash command (history)`），並以命令作為路徑；也會為每個 `FirstRunTime` 產生 `<shell> command first run (history)` 事件。沒有命令的 bash 時間戳記會成為 `Shell history time stamp without a command` 事件。沒有時間的項目不會產生事件。

## 調查策略 { #investigation-strategy }

1. 從每個設定檔、服務與系統設定檔以及每個 WSL 發行版收集歷程記錄，並從 WSL 2 磁碟中複製出來。
2. 搜尋下載（`curl`、`wget`）、遠端存取（`ssh`、`scp`）、壓縮檔、認證資訊檔案、歷程記錄設定的變更，以及刪除的檔案。
3. 將沒有時間的命令，放到有時間的命令、檔案的修改時間與其他跡證之間定位。
4. 與 [PowerShell 歷程記錄](powershell-history.md)、處理程序建立事件、在 Windows 上執行之程式的 [Prefetch](prefetch.md) 與 [Amcache](amcache.md)，以及這些命令建立的檔案交叉比對。

## 測試過的版本 { #tested-versions }

測試使用公開檔案，以及為測試而寫入的檔案：

- plaso 的 bash、zsh 與 fish 範例，已與 plaso 自己的預期值比對。
- GNU bash 5.3（有與沒有時間戳記，以及 POSIX 模式）、zsh 5.9（有與沒有 `EXTENDED_HISTORY`）、fish 4.9、ksh 93u+m 1.0.10、Python 3.14（新的 REPL 與 GNU readline）、libedit 3.1，以及 Node.js 22 與 24 在 Linux 上寫入的歷程記錄，每個檔案都由寫入它的程式讀回，得到的命令與時間都與 Juntei 相同。
- 為測試而撰寫的檔案：每種格式中損毀與不尋常的檔案。

## 延伸資訊 { #further-details }

- [PowerShell 歷程記錄](powershell-history.md)：PowerShell 的 PSReadLine 歷程記錄
- [GNU Bash 手冊：Bash History Facilities](https://www.gnu.org/software/bash/manual/html_node/Bash-History-Facilities.html)
- [zsh 手冊：History options](https://zsh.sourceforge.io/Doc/Release/Options.html#History)
- [fish 說明文件：history](https://fishshell.com/docs/current/cmds/history.html)
- [Python 說明文件：互動式直譯器的歷程記錄](https://docs.python.org/3/library/site.html#rlcompleter-config)
- [Node.js 說明文件：REPL 的持續性歷程記錄](https://nodejs.org/api/repl.html#persistent-history)
- [Microsoft：WSL 檔案系統](https://learn.microsoft.com/en-us/windows/wsl/filesystems)
- [plaso 的 bash 歷程記錄剖析器](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/bash_history.py)
