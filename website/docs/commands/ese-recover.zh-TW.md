# ESE 交易記錄重播 { #ese-log-replay }

SRUM（`SRUDB.dat`）、Internet Explorer 與舊版 Edge 的 WebCache（`WebCacheV01.dat`）、Windows Search 索引（`Windows.edb`）以及使用者存取記錄（`Current.mdb` 與其他 `.mdb` 檔案）都是 Extensible Storage Engine（ESE）資料庫。ESE 會先將每項變更寫入其交易記錄，之後才寫入資料庫檔案。因此，在 Windows 開啟資料庫期間複製的資料庫通常處於 *dirty* 狀態：其標頭記載為 Dirty Shutdown，已認可交易的最新變更仍只存在於記錄檔中。

Juntei 會讀取這些記錄檔，並如同 Windows 本身的軟復原（`esentutl /r`）一樣在記憶體中重播，且不會變更資料庫或記錄檔。

## 記錄串流的檔案 { #files-of-a-log-stream }

記錄檔位於資料庫旁，並共用一個三個字元的基本名稱：

| 檔案 | 內容 |
|---|---|
| `<base>.log` | 目前的記錄世代 |
| `<base>XXXXX.log`、`<base>XXXXXXXX.log` | 已寫完的世代，以十六進位編號 |
| `<base>.chk` | 檢查點：重播的起點 |
| `<base>res00001.jrs`、`<base>tmp.log` | 預留記錄檔，重播時不需要 |

| 資料庫 | 資料夾 | 基本名稱 |
|---|---|---|
| `SRUDB.dat` | `C:\Windows\System32\sru\` | `SRU` |
| `WebCacheV01.dat` | `%LOCALAPPDATA%\Microsoft\Windows\WebCache\` | `V01` |
| `Windows.edb` | `C:\ProgramData\Microsoft\Search\Data\Applications\Windows\` | `MSS`、`edb`（`*.jtx`、`*.jcp`） |
| `qmgr.db` | `C:\ProgramData\Microsoft\Network\Downloader\` | `edb` |
| `<CA name>.edb` | `C:\Windows\System32\CertLog\` | `edb` |
| `ntds.dit` | `C:\Windows\NTDS\`、`C:\Windows\Logs\` | `edb` |
| `Current.mdb`、`{GUID}.mdb`、`SystemIdentity.mdb` | `C:\Windows\System32\LogFiles\Sum\` | `Svc` |

請連同整個資料夾收集每個資料庫，讓記錄檔一併收集。若資料夾中也有其他資料庫的記錄檔，Juntei 會依檔案內的簽章辨識屬於此資料庫的記錄檔，不論檔名為何，並略過其餘檔案。

若只要讀取資料庫檔案而不使用記錄檔，請使用 `auto-parse --no-log-replay`。此時表格和 JSONL 時間軸只會顯示檔案本身的內容。使用 `ese-recover` 時，可用 `-l` 指定唯一要尋找記錄檔的資料夾。即使使用 `-C`，復原後的複本也絕不會取代原始資料庫或其記錄檔。

### 網域控制站的記錄檔位於其他資料夾 { #domain-controller-logs-in-another-folder }

網域控制站會將 Active Directory 資料庫存放在 `ntds.dit`，通常與記錄檔一起放在 `C:\Windows\NTDS`。系統管理員可以將記錄檔和檢查點移到其他資料夾，常見的是放在另一個磁碟機，例如 `D:\NTDS\Logs`。這時 Juntei 必須先找到這些檔案，才能重播記錄檔。

這些檔案的位置記錄在網域控制站 `SYSTEM` 登錄區中 `Services\NTDS\Parameters` 下的三個值：

| 登錄值 | 指向的位置 |
|---|---|
| `DSA Database file` | `ntds.dit` |
| `Database log files path` | 記錄檔（`edb.log`、`edb00001.log` 等）的資料夾 |
| `DSA Working Directory` | 檢查點（`edb.chk`）的資料夾 |

若收集資料中有此登錄區，且 `ntds.dit` 是從登錄區指定的位置收集的，Juntei 會在登錄區指定的資料夾中尋找記錄檔和檢查點。這些資料夾可以位於同一份收集資料的另一個磁碟機。Juntei 會依資料夾名稱辨識磁碟機：名稱可以是磁碟機代號，例如 `C` 或 `D`，也可以是編號，例如 `Volume2` 或 `Volume-2`。只有當資料夾中的記錄檔屬於此資料庫時，Juntei 才會使用該資料夾。

若沒有此登錄區，Juntei 也會在 `Windows\NTDS` 旁的 `Windows\Logs` 資料夾中尋找，有些網域控制站會將記錄檔放在這裡。

## 在解析器中 { #in-the-parsers }

當資料庫處於 dirty 狀態，且其記錄檔與檢查點位於旁邊時，`parse-ese bits`、`parse-ese certlog`、`parse-ese ntds`、`parse-ese srum`、`parse-ese ual`、`parse-ese webcache` 與 `parse-ese windows-search` 預設會重播記錄檔。主控台會說明重播了哪些內容：

```text
SRUDB.dat: recovered the dirty database in memory with its transaction logs (SRU.chk and 12 log files): generations 0x7 to 0xC (2026-12-17 06:55:05.642 UTC to 2026-12-17 06:55:05.811 UTC), 3356 log records, 237 page changes redone (1415 already in the file), 61 transactions committed, 0 left open and rolled back.
```

結果摘要會統計以此方式復原的資料庫（`Recovered with transaction logs (in memory)`）以及仍處於 dirty 狀態的資料庫。在 [`auto-parse`](auto-parse.md) 中，`manifest.json` 內每個工作的記錄會在 `EseLogReplay` 中列出 dirty 的資料庫：使用的檔案、世代、記錄項目數與交易數，或拒絕重播的原因。使用 `--vhdx` 或 `--e01` 時，複製出的資料庫旁的記錄串流檔案也會一併複製。

`--no-log-replay` 會如同舊版 Juntei 一樣，依原樣讀取 dirty 的資料庫。可用來查看檔案本身所含的內容，例如與重播後的結果比較。

## 拒絕重播的情況 { #when-replay-is-refused }

Juntei 寧可拒絕也不猜測。拒絕時，它會依原樣讀取資料庫、顯示原因、將其回報為問題，並將該資料庫計為仍處於 dirty 狀態。下列情況會拒絕重播：

- 某個記錄世代遺失、損毀或來自其他記錄串流（每個世代都必須接續前一個世代，且建立時間與總和檢查碼相符）；
- 資料庫需要比找到的最新記錄檔更新的記錄世代；
- 記錄項目屬於 Juntei 不重播的類型：資料庫縮減、頁面移動、清除（scrubbing）或 Windows 7 的記錄格式；
- 某個頁面與記錄檔所預期的不符；
- 重播需要保留超過 1 GiB 的已變更頁面、讀取超過 5,000 萬筆記錄項目，或讀取超過 4 GiB 的記錄檔。

旁邊沒有屬於自己的記錄串流的 dirty 資料庫，會和以前一樣依原樣讀取，並計為仍處於 dirty 狀態。

## `ese-recover` { #ese-recover }

`juntei ese-recover` 會寫出 dirty 資料庫的已復原副本：重播其記錄檔，並將標頭標記為 Clean Shutdown，供只讀取一致資料庫的工具使用。資料庫與記錄檔只會被讀取，即使使用 `-C`，副本也絕不會寫入其中任何一個檔案。

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei ese-recover -f <FILE> -o <FILE> [OPTIONS]

Input:
  -f, --file <FILE>  The dirty ESE database (SRUDB.dat, WebCacheV01.dat, Windows.edb, Current.mdb, ntds.dit, ...)
  -l, --logs <DIR>   Override log discovery with this folder (.log/.chk or .jtx/.jcp)

Output:
  -o, --output <FILE>  The recovered copy to write (never one of the inputs, which are only read)
  -C, --clobber        Overwrite the output file

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei ese-recover -f SRUDB.dat -o SRUDB-recovered.dat
juntei ese-recover -f evidence/WebCacheV01.dat -l evidence/WebCache -o WebCacheV01-recovered.dat
```

主控台會列出重播的檔案、世代及其時間、各項計數，以及資料庫與副本的 SHA-256。已正常關閉的資料庫會原封不動地複製。找不到資料庫的記錄檔或重播遭拒絕時，`ese-recover` 會以狀態碼 1 結束，且不寫入任何內容。

## 與 `esentutl /r` 的比較 { #comparison-with-esentutl-r }

| | Juntei | `esentutl /r` |
|---|---|---|
| 證據檔案 | 僅讀取：重播在記憶體中進行，或由 `ese-recover` 寫入新檔案 | 會就地變更資料庫與記錄檔，因此請在副本上執行 |
| 平台 | Linux、macOS 與 Windows | 僅限 Windows |
| 資料庫版本 | Windows 8 與 Windows Server 2012 以後的記錄檔 | 其本身的 ESE 版本所支援的版本：較舊的 Windows 可能會拒絕較新的資料庫 |
| 記錄檔遺失或損毀 | 拒絕並說明原因；依原樣讀取資料庫 | 以錯誤停止 |
| 未完成的交易 | 回復（rollback） | 回復（rollback） |
| Windows 7 記錄檔 | 拒絕 | 由支援這類記錄檔的 Windows 版本重播 |

## 驗證 { #validation }

此重播功能移植自 Microsoft Extensible Storage Engine（MIT 授權）的復原程式碼，位於 [ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) 中。在以 Windows 11 的 ESE 產生的 19 個情境（插入、頁面分割、更新、刪除與合併、長值、次要索引、託管（escrow）更新、未完成的交易、4、8 與 32 KB 頁面，以及較舊的資料庫格式），以及一個來自實際系統的 dirty Windows 11 `SRUDB.dat` 上，它所產生的每個資料表、索引與長值都與 Windows 本身的復原結果相同。由於沒有可供測試的樣本，Windows 7 的記錄檔會被拒絕。
