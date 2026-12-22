# 遠端存取工具記錄檔 { #remote-access-tool-logs }

## 記錄檔記錄了什麼 { #what-the-logs-record }

遠端存取工具會在其執行的電腦上寫入自己的記錄檔。由於這些工具經過簽署，且通常是被允許的，攻擊者會安裝它們
來取得互動式存取與傳輸檔案。它們的記錄檔會記錄對方的 ID、名稱與位址、連線是如何獲准的、連線開始與結束的
時間、傳送了哪些檔案，以及執行了哪些命令。`parse-file remote-access` 會讀取：

- **AnyDesk：**
  - `connection_trace.txt`：每個連線要求一行，記錄其方向、要求如何結束（本機使用者接受的要求為 `User`，
    以密碼連線為 `Passwd`，以已儲存的登入資訊連線為 `Token`，遭拒為 `REJECTED`），以及對方的 AnyDesk ID；
  - `file_transfer_trace.txt`：每次檔案傳輸的開始與完成，以及檔名；
  - 追蹤記錄檔（`ad.trace`、`ad_svc.trace` 與自訂組建的記錄檔）：工作階段要求、對方的 ID、位址、
    作業系統與版本、驗證結果、每個工作階段的結束、傳送檔案的來源資料夾，以及啟動 AnyDesk 時使用的命令列。
- **TeamViewer：**
  - `Connections_incoming.txt`：每個已結束的傳入連線，包含對方的 ID 與名稱、開始與結束時間、本機使用者
    與連線類型；
  - `Connections.txt`：每個傳出連線，欄位相同，但沒有名稱；
  - `TeamViewer<version>_Logfile.log`：傳入與傳出的工作階段要求、每個工作階段的參與者、對方的位址、
    檔案傳輸，以及每個工作階段的結束。
- **Splashtop Streamer：**
  - `SPLog.txt`：連線進來的用戶端及其名稱與位址、工作階段、檔案傳輸與中斷連線；
  - `FTCLog.txt`：每次檔案傳輸一行，記錄檔案、其大小、方向、結果，以及對方的名稱與位址。
- **RustDesk：**其 `log` 資料夾中的記錄檔：每個連線的來源位址、驗證方式，以及連線關閉的原因。
- **Atera：**每個代理程式套件的 `log.txt`。主控台的終端機（`AgentPackageRunCommandInteractive`）會寫入
  技術人員執行的每個命令、執行時所在的資料夾，以及命令的輸出。
- **ScreenConnect：**用戶端的 `user.config`：用戶端連線過的中繼主機及每個主機解析到的位址
  （`HostToAddressMap`），以及最後一次傳送檔案的來源資料夾（`SendFilesDirectory`）。其中不含任何時間。

<span class="evidence-strength">最佳結論：</span>該工具在記錄的時間記錄了與所列 ID 或位址的連線，以及其記錄
下來的檔案傳輸。連線記錄並不能說明是誰坐在另一端，也無法說明對方在工作階段中做了什麼。請以登入、處理程序
建立與檔案系統證據交叉驗證。

## 位置與收集 { #location-and-collection }

```text
C:\ProgramData\AnyDesk\connection_trace.txt
C:\ProgramData\AnyDesk\file_transfer_trace.txt
C:\ProgramData\AnyDesk\ad_svc.trace
C:\Users\<user>\AppData\Roaming\AnyDesk\ad.trace
C:\Users\<user>\AppData\Roaming\AnyDesk\connection_trace.txt
C:\Program Files\TeamViewer\Connections_incoming.txt
C:\Program Files\TeamViewer\TeamViewer15_Logfile.log
C:\Users\<user>\AppData\Roaming\TeamViewer\Connections.txt
C:\Program Files (x86)\Splashtop\Splashtop Remote\Server\log\SPLog.txt
C:\Program Files (x86)\Splashtop\Splashtop Remote\Server\log\FTCLog.txt
C:\Windows\ServiceProfiles\LocalService\AppData\Roaming\RustDesk\log\server\
C:\Users\<user>\AppData\Roaming\RustDesk\log\
C:\Program Files\ATERA Networks\AteraAgent\Packages\AgentPackageRunCommandInteractive\log.txt
C:\ProgramData\ScreenConnect Client (<id>)\user.config
C:\Windows\SysWOW64\config\systemprofile\AppData\Local\ScreenConnect Client (<id>)\user.config
```

已安裝的 AnyDesk 會將其服務檔案寫入 `ProgramData`；可攜式版本則寫入使用者的 `AppData`。自訂組建的 AnyDesk
使用 `ad_<name>` 子資料夾。TeamViewer 會將 `TeamViewer<version>_Logfile.log` 寫在程式旁邊，若未經安裝即
執行，也會寫入使用者的 `AppData`。目錄輸入與 `auto-parse` 會依名稱找出這些記錄檔：由於其他程式也使用相同的
名稱，`Connections.txt` 只在 `TeamViewer` 資料夾中才會被讀取，RustDesk 的記錄檔也只在 `RustDesk` 資料夾中
才會被讀取。Atera 的 `log.txt` 只在 `AgentPackage<name>` 資料夾中才會被讀取，`user.config` 也只在
`ScreenConnect Client` 資料夾中才會被讀取。單一檔案請使用 `-f`；此時仍由其檔名與所在資料夾決定讀取方式。

這些工具會輪替其記錄檔（`ad.trace.old`、`TeamViewer15_Logfile_OLD.log`），且只保留最近的記錄檔。請連同
輪替後的副本，收集整個資料夾。Kumade 預設會收集 AnyDesk、TeamViewer、Splashtop 與 RustDesk 的記錄檔。選用的
`--remote-logs` 群組會加入 Atera 的套件記錄檔，`--remote-profiles` 則會加入 ScreenConnect 的
`user.config`，而且也會從使用者與系統設定檔中收集。

ScreenConnect 的用戶端會將其連線、命令與檔案傳輸寫入 Application 事件記錄檔，而不是寫入檔案；請使用
Hayabusa 讀取。自行架設的 ScreenConnect 伺服器會將其工作階段保存在 `App_Data\Session.db` 中，此命令目前
尚未支援讀取該檔案。

## 分析注意事項 { #analyst-cautions }

- **各工具與各記錄檔的時鐘不同。** `TimeZone` 說明每個 `Time` 是如何產生的：
  - `UTC`：工具寫入的是 UTC。AnyDesk 的追蹤記錄檔是如此，在 Windows 上，AnyDesk 的兩份清單也是如此。
    TeamViewer 的兩份連線清單也寫入 UTC。
  - 例如 `+09:00` 的時區偏移：由記錄檔寫入。RustDesk 會在每一行寫入時區偏移。TeamViewer 會在其記錄檔的
    `Start:` 行中寫入電腦的時區偏移：每一行採用其前面最近一個 `Start:` 行的時區偏移，位於所有這類行之前的
    行則採用第一個這類行的時區偏移。執行期間若時鐘變更（日光節約時間），在下一個 `Start:` 行之前，時間都會
    偏移一小時。
  - `Local`：電腦的本機時間，未寫入時區偏移（Splashtop 的 `FTCLog.txt`、Atera 的記錄檔、Linux 與 macOS 上 AnyDesk 的
    清單、沒有 `Start:` 行的 TeamViewer 記錄檔）。此時 `Time` 也沒有時區偏移：`super-timeline` 只有在
    使用 `--assume-offset` 時才會使用它。
  - `Local (no year)`：Splashtop 的 `SPLog.txt` 只寫入月與日而不寫年份，因此 `Time` 為空。
    `TimeWritten` 會保留寫入時的原樣。

  Juntei 絕不會從檔案本身的時間取得時間。
- **Atera 以電腦的地區格式寫入日期**，例如日文環境的電腦上為 `2022/12/27`，法文環境的電腦上為
  `01/09/2022`。Juntei 會從整個檔案判斷日與月的順序：只要有某個日期的「日」大於 12，就能看出順序。若沒有
  任何日期能看出順序，`Time` 會是空的，並由 `Problems` 說明原因；請依該電腦的地區設定判讀 `TimeWritten`。
- **AnyDesk 的清單只精確到分鐘，且不包含失敗的嘗試。** 在 Windows 上，未被接受的密碼嘗試不會有自己的一行。
  嘗試（`AuthenticationFailed`）以及每個工作階段開始與結束的確切秒數，請查閱追蹤記錄檔。
- **這是誰的位址？** AnyDesk 的 `Logged in from` 行（`Detail` 中含有 `relay` 的 `RemoteAddress`）提供的是
  對方透過 AnyDesk 中繼伺服器連線時所用的位址。當兩台電腦共用同一個公用位址時，兩端的這個位址會相同。
  `External address`（`LocalAddress`）是這台電腦本身的公用位址。`[address] Incoming connection` 是直接
  連線時對方的位址，通常是私人位址。
- **方向是從寫入記錄檔的一方來看的。** 在 `file_transfer_trace.txt` 中，傳送到這台電腦的檔案為
  `download`，從這台電腦傳出的檔案為 `upload`。TeamViewer 的 `Send file` 是從這台電腦傳送；`Write file`
  是將收到的檔案寫入這台電腦。
- **對方的 ID 不代表一個人。** 它識別的是一套安裝。攻擊者可以在任何電腦上安裝該工具，而且部分版本允許使用者
  設定別名。
- **TeamViewer 的參與者包含這台電腦。** 若 `Participant` 的 ID 就是 TeamViewer 登入時所用的 ID，該 ID 會
  放在 `LocalID`，而不是 `RemoteID`。
- **Splashtop 來自 `127.0.0.1` 的連線**是它自己的處理程序，因此不列入事件。使用 `--all-lines` 時，每一行
  仍然都會保留。
- **並非每則訊息都是事件。** Juntei 回報的是 `EventType` 下所列的訊息。這些工具在不同版本之間會變更其訊息：
  請加上 `--all-lines` 以保留每一行，並搜尋 `Message`。

## 使用 Juntei 剖析 { #parse-with-juntei }

```text
Usage: juntei parse-file remote-access <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find AnyDesk, TeamViewer, Splashtop and RustDesk logs
  -f, --file <FILE>      Parse one log
  -a, --all-lines        Keep every log line, not only the events

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file remote-access -d evidence/ -o remote-access-logs.csv
juntei parse-file remote-access -d evidence/ -t jsonl \
  | jq 'select(.EventType == "Connection" or .EventType == "FileTransfer")'
juntei parse-file remote-access -f TeamViewer15_Logfile.log --all-lines -o teamviewer.csv
```

CSV 是預設檔案格式。指定 `-t csv`、`-t json` 或 `-t jsonl` 而不指定 `-o` 時，記錄會寫至標準輸出。兩個選項
都不指定時，只顯示摘要：計算出的記錄檔與事件數量，以及最常出現的遠端 ID、遠端位址與檔案。加入 `-C` 可覆寫
現有輸出。即使使用 `-C`，輸出也絕不會寫入並覆蓋任何一個輸入檔案。

Juntei 會依檔案與行的順序，為每個事件寫入一筆記錄。使用 `--all-lines` 時，其他每一行也都會成為一筆記錄，其
`EventType` 為 `Line`。沒有自身時間的行，例如 TeamViewer 在每個 `Start:` 行之後寫入的區塊，或跨越多行之
訊息的其餘部分，會附加到前一行的 `Message` 中。

損毀不會中斷執行。沒有任何一行符合其記錄檔格式的檔案，例如空的記錄檔，會被回報並略過。日期不存在的行仍會
保留其記錄，但沒有 `Time`，並由 `Problems` 說明原因。不是有效 UTF-8 或 UTF-16 的檔案，會將其無效位元組
替換後讀取，並由 `Problems` 註明。

## 輸出欄位 { #output-fields }

| 欄位 | 判讀 |
|---|---|
| `Time` | 事件的時間：工具寫入 UTC 或時區偏移時為 UTC（RFC 3339，以 `Z` 結尾），兩者皆未寫入時為不含時區偏移的本機時間；沒有完整日期（Splashtop 的 `SPLog.txt`）、完全沒有時間（ScreenConnect 的 `user.config`）或無法分辨日與月（Atera）時則為空。精確度與寫入的相同。 |
| `EndTime` | TeamViewer 連線清單中連線的結束時間（UTC）。 |
| `TimeWritten` | 記錄檔所寫的原樣日期與時間。 |
| `TimeZone` | `Time` 的產生方式：`UTC`、寫入的時區偏移（例如 `+09:00`）、`Local` 或 `Local (no year)`。 若偏移量無效，`Time` 會留空，詳見 `Problems`。 |
| `Tool` | `AnyDesk`、`TeamViewer`、`Splashtop`、`RustDesk`、`Atera` 或 `ScreenConnect`。 |
| `EventType` | `Connection`、`ConnectionRequest`、`ConnectionAccepted`、`SessionRequest`、`SessionStart`、`SessionEnd`、`Participant`、`ParticipantRemoved`、`RemoteID`、`RemoteAddress`、`RemoteInfo`、`LocalID`、`LocalAddress`、`Authentication`、`AuthenticationFailed`、`FileTransfer`、`CommandLine`、`Command`、`CommandOutput`、`WorkingDirectory`、`Setting`，或使用 `--all-lines` 時的 `Line`。 |
| `Direction` | 記錄檔有說明時，從寫入記錄檔的一方來看的 `Incoming` 或 `Outgoing`。 |
| `RemoteID` | 對方的 AnyDesk 或 TeamViewer ID。對於 AnyDesk 的 `RemoteAddress`，只會使用同一處理程序和執行緒中緊接在前的 ID 一次。若有記錄纖程，也必須相同。 |
| `RemoteName` | 對方自己提供的名稱：電腦名稱、TeamViewer 帳戶名稱或 Splashtop 顯示名稱。ScreenConnect 則為中繼主機。 |
| `RemoteAddress` | 對方的位址與連接埠，依寫入的原樣。 |
| `LocalID` | 從同一記錄檔先前各行取得的這台電腦的 AnyDesk 或 TeamViewer ID。 |
| `LocalAddress` | AnyDesk 所見的這台電腦的公用位址（`External address`）。 |
| `LocalUser` | TeamViewer 為某個連線記錄的 Windows 使用者。 |
| `ProfileUser` | 記錄檔所在的設定檔：`AppData` 的上一層資料夾，例如 RustDesk 服務的 `LocalService`。位於設定檔之外的記錄檔則為空。 |
| `Authentication` | 連線的獲准方式，依寫入的原樣：AnyDesk 的 `User`、`Passwd`、`Token` 或 `REJECTED`、`Authenticated by local user`、`Passphrase not accepted`、Splashtop 的 `ok`。 |
| `ConnectionType` | TeamViewer 的連線類型，例如 `RemoteControl` 或 `FileTransfer`。 |
| `ConnectionID` | TeamViewer 的連線 GUID、Splashtop 的工作階段 ID，或 RustDesk 的連線編號（`#7`）。 |
| `File` | 傳輸的檔案或資料夾、Atera 的工作資料夾，或 ScreenConnect 的 `SendFilesDirectory`，依寫入的原樣。 |
| `FileAction` | 檔案發生了什麼事，例如 `download start`、`upload finish`、`prepare`、`send`、`write` 或 `upload completed`。 |
| `Detail` | 事件的其餘內容：中繼伺服器、指紋、作業系統或版本、工作階段關閉的原因、傳輸方式與大小、命令列、Atera 的命令或其輸出、ScreenConnect 的設定。 |
| `Message` | 含接續行的原始記錄。若 ScreenConnect 有多個中繼站，`Setting` 會保留該設定的完整 XML，每筆 `RemoteAddress` 則保留各自的主機與位址對應。 |
| `Log` | 該工具的哪一份記錄檔：`connection_trace`、`file_transfer_trace`、`trace`、`Connections_incoming`、`Connections`、`Logfile`、`SPLog`、`FTCLog`、`log`、`package log` 或 `user.config`。 |
| `SourceFile` | 讀取的檔案，為相對於輸入目錄的路徑；使用 `-f` 時則為其檔名。 |
| `Line` | 該行在檔案中的行號；`user.config` 則為該設定開始的行。 |
| `Problems` | 不存在的日期、無效的文字或非 Unicode 路徑。請勿隱藏。 |

JSON 與 JSONL 保留相同的欄位：`Line` 為數字，`Problems` 為清單，空值為 `null`。

## 時間軸行為 { #timeline-behavior }

`auto-parse` 會將記錄儲存為 `LateralMovement/RemoteAccessLogs.csv`（或 `.json`／`.jsonl`），並加入合併的
`-j` 時間軸。使用 `-Z` 時，UTC 時間會以該時區偏移顯示；`TimeWritten` 與本機時間則維持原樣。
`super-timeline` 會從每筆記錄的 `Time` 產生一個事件，並以工具與事件加上標籤，例如
`AnyDesk session request`，另外再從連線的 `EndTime` 產生第二個事件。不含時區偏移的本機時間只有在使用
`--assume-offset` 時才會成為事件，沒有完整日期的記錄則計為無時間的記錄。

## 調查策略 { #investigation-strategy }

1. 列出 `Connection` 記錄：對方的 ID、每個要求的獲准方式（`Authentication`）以及時間。以 `Passwd` 或
   `Token` 建立的連線，不需要有人在鍵盤前操作。
2. 在追蹤記錄檔與 TeamViewer 的記錄檔中查詢這些 ID，找出它們連線時的來源位址（`RemoteAddress`），以及
   工作階段確切的開始與結束時間。
3. 列出 `FileTransfer` 記錄，找出被帶入的工具或被帶走的資料，並以檔名為樞紐，查詢 `$MFT`、USN 日誌與
   Defender。
4. 檢查 `CommandLine` 記錄中是否有 `--install`、`--set-password` 或 `--start-with-win`：這代表無人值守的
   安裝。閱讀 Atera 的 `Command` 與 `CommandOutput` 記錄，了解執行了什麼，以及傳回了什麼結果。
5. 將 ScreenConnect 的中繼主機與位址當作指標：在其他電腦上出現相同的執行個體，表示是同一個操作者。
6. 以服務建立與登入事件、顯示該工具首次執行的 Prefetch 與 Amcache，以及與這些位址相關的防火牆或 Proxy
   記錄交叉驗證。

## 測試過的版本 { #tested-versions }

測試使用的是公開檔案，其結果已由其他工具獨立讀取：

- 來自 DLEAPP 實驗室資料的 Windows 11 上的 AnyDesk 9.8.3 與 Ubuntu 上的 AnyDesk 8.1.0，已與 DLEAPP 的
  預期結果比對。
- 來自 plaso 測試檔案的 Windows 10 上的 TeamViewer 15.50.5，已與 plaso 的 TeamViewer 剖析器比對。以 UTC
  表示時，記錄檔中的工作階段即為傳入連線的開始與結束。
- 來自 DFIRArtifactMuseum、取自 Synacktiv 實驗室的 AnyDesk 7.0 與 Splashtop 3.52 記錄檔摘錄。
- 一份為測試而依 RustDesk 格式撰寫的 RustDesk 記錄檔。
- 為測試而撰寫的 Atera 命令記錄檔，內容取自 Synacktiv（法文環境的電腦）以及 JPCERT/CC 與趨勢科技（日文環境
  的電腦）公開的記錄行，分別以日在前與年在前的格式讀取。
- 一份為測試而撰寫的 ScreenConnect `user.config`；找不到可供比對的公開檔案。
- 空白檔案、內容為其他資料的檔案、不是有效 UTF-8 或 UTF-16 的文字，以及不存在的日期。

較新的 Splashtop 記錄檔配置與 TeamViewer 10，則以公開分析文章中的記錄行進行檢查。目前尚未支援讀取
ScreenConnect 的伺服器資料庫（`Session.db`）：沒有任何公開樣本顯示它如何儲存時間。

## 延伸資訊 { #further-details }

- [遠端存取（使用者端）](remote-access.md)：使用者從這台電腦建立的連線
- [Synacktiv: Legitimate RATs: a comprehensive forensic analysis of the usual suspects](https://www.synacktiv.com/en/publications/legitimate-rats-a-comprehensive-forensic-analysis-of-the-usual-suspects)
- [AnyDesk：什麼是追蹤檔案？](https://support.anydesk.com/docs/what-are-trace-files)
- [TeamViewer：找出您的記錄檔](https://www.teamviewer.com/en/global/support/knowledge-base/teamviewer-classic/contact-support/find-your-log-files/)
- [DLEAPP 的 AnyDesk 跡證](https://github.com/abrignoni/DLEAPP/blob/main/scripts/artifacts/anyDesk.py)
- [plaso 的 TeamViewer 剖析器](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/teamviewer.py)
- [RustDesk](https://github.com/rustdesk/rustdesk)
- [JPCERT/CC 與趨勢科技：Analysis on legit tools abused in human operated ransomware (JSAC 2023)](https://jsac.jpcert.or.jp/archive/2023/pdf/JSAC2023_1_1_yamashige-nakatani-tanaka_en.pdf)
