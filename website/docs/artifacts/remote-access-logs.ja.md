# リモートアクセスツールのログ { #remote-access-tool-logs }

## ログに記録される情報 { #what-the-logs-record }

リモートアクセスツールは、そのツールが動作しているコンピューターに独自のログを書き込みます。これらのツールは署名されていて、許可されていることも多いため、攻撃者は対話的なアクセスとファイル転送のためにインストールします。ログには、相手側の ID、名前、アドレス、接続が承認された方法、接続の開始と終了、送信されたファイル、実行されたコマンドが記録されます。`parse-file remote-access` は次のログを読み取ります。

- **AnyDesk:**
  - `connection_trace.txt`: 接続要求ごとに 1 行です。方向、要求がどのように終わったか (ローカルのユーザーが受け入れた要求は `User`、パスワードは `Passwd`、保存されたログイン情報は `Token`、拒否は `REJECTED`)、相手側の AnyDesk ID が記録されます。
  - `file_transfer_trace.txt`: 各ファイル転送の開始と完了が、ファイル名とともに記録されます。
  - トレース ログ (`ad.trace`、`ad_svc.trace`、カスタム ビルドのログ): セッション要求、相手側の ID、アドレス、オペレーティング システムとバージョン、認証の結果、各セッションの終了、ファイルの送信元フォルダー、AnyDesk の起動時のコマンドラインが記録されます。
- **TeamViewer:**
  - `Connections_incoming.txt`: 終了した各着信接続が、相手側の ID と名前、開始と終了、ローカルのユーザー、接続の種類とともに記録されます。
  - `Connections.txt`: 各発信接続が、名前以外は同じフィールドとともに記録されます。
  - `TeamViewer<version>_Logfile.log`: 着信と発信のセッション要求、各セッションの参加者、相手側のアドレス、ファイル転送、各セッションの終了が記録されます。
- **Splashtop Streamer:**
  - `SPLog.txt`: 接続してきたクライアントとその名前とアドレス、セッション、ファイル転送、切断が記録されます。
  - `FTCLog.txt`: ファイル転送ごとに 1 行です。ファイル、そのサイズ、方向、結果、相手側の名前とアドレスが記録されます。
- **RustDesk:** `log` フォルダー内のログに、各接続の接続元アドレス、認証の方法、接続が閉じた理由が記録されます。
- **Atera:** 各エージェント パッケージの `log.txt` です。コンソールのターミナル (`AgentPackageRunCommandInteractive`) は、技術者が実行した各コマンド、それを実行したフォルダー、その出力を書き込みます。
- **ScreenConnect:** クライアントの `user.config` です。クライアントが接続したリレー ホストとそれぞれの名前解決先のアドレス (`HostToAddressMap`)、ファイルを最後に送信した元のフォルダー (`SendFilesDirectory`) が記録されます。時刻は含まれません。

<span class="evidence-strength">この証拠から判断できること:</span> 記録された時刻に、記載の ID またはアドレスとの接続と、ログにあるファイル転送を、ツールが記録しました。接続のレコードだけでは、相手側に誰がいたのか、セッション中に何をしたのかはわかりません。ログオン、プロセスの作成、ファイル システムの証拠で裏付けてください。

## 保存場所と収集 { #location-and-collection }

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

インストールされた AnyDesk はサービスのファイルを `ProgramData` に書き込み、ポータブル版はユーザーの `AppData` に書き込みます。カスタム ビルドの AnyDesk は `ad_<name>` サブフォルダーを使用します。TeamViewer は `TeamViewer<version>_Logfile.log` をプログラムの横に書き込み、インストールせずに実行した場合はユーザーの `AppData` にも書き込みます。ディレクトリ入力と `auto-parse` は、これらのログを名前で見つけます。ほかのプログラムも同じ名前を使うため、`Connections.txt` は `TeamViewer` フォルダー内にある場合だけ、RustDesk のログは `RustDesk` フォルダー内にある場合だけ読み取ります。Atera の `log.txt` は `AgentPackage<name>` フォルダー内にある場合だけ、`user.config` は `ScreenConnect Client` フォルダー内にある場合だけ読み取ります。1 つのファイルを読み取るには `-f` を使用してください。その場合も、読み取り方はファイル名とフォルダーで決まります。

これらのツールはログをローテーションし (`ad.trace.old`、`TeamViewer15_Logfile_OLD.log`)、最近のログだけを残します。ローテーションされたコピーも含めて、フォルダー全体を収集してください。Kumade は、AnyDesk、TeamViewer、Splashtop、RustDesk のログを既定で収集します。オプションの `--remote-logs` グループでは Atera のパッケージ ログが追加され、`--remote-profiles` では ScreenConnect の `user.config` がユーザー プロファイルとシステム プロファイルからも追加されます。

ScreenConnect のクライアントは、接続、コマンド、ファイル転送をファイルではなく Application イベント ログに書き込みます。これらは Hayabusa で読み取ってください。セルフホストの ScreenConnect サーバーはセッションを `App_Data\Session.db` に保存しますが、このコマンドはまだこのファイルの読み取りに対応していません。

## 分析時の注意点 { #analyst-cautions }

- **時刻の基準はツールやログによって異なります。** `TimeZone` は、各 `Time` がどのように作られたかを示します。
  - `UTC`: ツールが UTC で書き込んでいます。AnyDesk のトレース ログは UTC で書き込み、Windows では AnyDesk の 2 つのリストも UTC で書き込みます。TeamViewer の 2 つの接続リストも UTC で書き込みます。
  - `+09:00` などのオフセット: ログにオフセットが書き込まれています。RustDesk はすべての行にオフセットを書き込みます。TeamViewer は、ログの `Start:` 行にコンピューターのオフセットを書き込みます。各行は直前の `Start:` 行のオフセットを使い、それらすべてより前にある行は最初の行のオフセットを使います。実行中に時計が変更されると (夏時間の切り替え)、次の `Start:` 行までの時刻が 1 時間ずれます。
  - `Local`: オフセットが書き込まれていない、コンピューターのローカル時刻です (Splashtop の `FTCLog.txt`、Atera のログ、Linux と macOS での AnyDesk のリスト、`Start:` 行のない TeamViewer のログ)。この場合は `Time` にもオフセットがなく、`super-timeline` は `--assume-offset` を指定した場合にだけこの時刻を使用します。
  - `Local (no year)`: Splashtop の `SPLog.txt` は年を書かずに月と日を書き込むため、`Time` は空です。`TimeWritten` には、書かれたとおりの時刻が残ります。

  Juntei がファイル自体の日時から時刻を取ることはありません。
- **Atera は、コンピューターの地域設定の形式で日付を書き込みます。** たとえば、日本語環境のコンピューターでは `2022/12/27`、フランス語環境のコンピューターでは `01/09/2022` のようになります。Juntei は、日と月の順序をファイル全体から判断します。13 日以降の日付があれば、順序がわかります。順序のわかる日付がない場合、`Time` は空になり、`Problems` にその理由が示されます。`TimeWritten` を、そのコンピューターの地域設定に従って読んでください。
- **AnyDesk のリストは分単位で、失敗した試行は記録されません。** Windows では、受け入れられなかったパスワードの試行には独自の行がありません。試行 (`AuthenticationFailed`) と、各セッションが開始・終了した秒単位の時刻は、トレース ログで確認してください。
- **誰のアドレスでしょうか?** AnyDesk の `Logged in from` 行 (`Detail` に `relay` がある `RemoteAddress`) は、相手側が AnyDesk のリレーを経由して接続してきたアドレスを示します。両方のコンピューターが同じパブリック アドレスを共有している場合は、どちらの側でも同じアドレスになります。`External address` (`LocalAddress`) は、このコンピューター自身のパブリック アドレスです。`[address] Incoming connection` は直接接続での相手側のアドレスで、多くの場合はプライベート アドレスです。
- **方向は、ログを書き込んだ側から見たものです。** `file_transfer_trace.txt` では、このコンピューターに送られたファイルは `download`、このコンピューターから送られたファイルは `upload` です。TeamViewer の `Send file` はこのコンピューターからの送信で、`Write file` は受信したファイルをこのコンピューターに書き込む処理です。
- **相手側の ID は人物を表すものではありません。** ID が識別するのはインストールです。攻撃者はどのコンピューターにもツールをインストールでき、バージョンによってはユーザーがエイリアスを設定できます。
- **TeamViewer の参加者には、このコンピューターも含まれます。** TeamViewer がログインに使った ID を持つ `Participant` では、その ID は `RemoteID` ではなく `LocalID` に入ります。
- **`127.0.0.1` からの Splashtop の接続**は Splashtop 自身のプロセスによるもので、イベントからは除外されます。`--all-lines` を指定すれば、すべての行が残ります。
- **すべてのメッセージがイベントになるわけではありません。** Juntei は、`EventType` に挙げたメッセージを報告します。ツールはバージョンによってメッセージを変えるため、`--all-lines` を追加してすべての行を残し、`Message` を検索してください。

## Juntei で解析する { #parse-with-juntei }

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

既定のファイル形式は CSV です。`-t csv`、`-t json`、`-t jsonl` を指定して `-o` を指定しない場合、レコードは標準出力に書き込まれます。どちらも指定しない場合は、概要だけが表示されます。概要には、数えたログとイベントの件数と、最も多く見られたリモート ID、リモート アドレス、ファイルが表示されます。既存の出力を上書きするには `-C` を追加してください。`-C` を指定しても、入力ファイルの上に出力が書き込まれることはありません。

Juntei は、イベントごとに 1 つのレコードを、ファイルと行の順に書き込みます。`--all-lines` を指定すると、それ以外の行もそれぞれレコードになり、その `EventType` は `Line` になります。各 `Start:` 行の後に TeamViewer が書き込むブロックや、複数行にわたるメッセージの続きのように、独自の時刻を持たない行は、その前の行の `Message` に追加されます。

破損があっても処理は止まりません。空のログのように、そのログの形式の行が 1 つもないファイルは、報告したうえでスキップします。存在しない日付を持つ行は `Time` のないレコードとして残り、`Problems` にその理由が示されます。有効な UTF-8 でも UTF-16 でもないファイルは無効なバイトを置き換えて読み取り、`Problems` にその旨が示されます。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `Time` | イベントの時刻です。ツールが UTC またはオフセットを書き込む場合は UTC (RFC 3339、末尾は `Z`)、どちらも書き込まない場合はオフセットなしのローカル時刻です。完全な日付がない場合 (Splashtop の `SPLog.txt`)、時刻がまったくない場合 (ScreenConnect の `user.config`)、日と月を区別できない場合 (Atera) は空になります。精度は書かれているとおりです。 |
| `EndTime` | TeamViewer の接続リストにある、接続の終了 (UTC)。 |
| `TimeWritten` | ログに書かれているとおりの日付と時刻。 |
| `TimeZone` | `Time` の作り方: `UTC`、`+09:00` などの書き込まれたオフセット、`Local`、または `Local (no year)`。オフセットが不正な場合、`Time` は空欄になります。理由は `Problems` で確認できます。 |
| `Tool` | `AnyDesk`、`TeamViewer`、`Splashtop`、`RustDesk`、`Atera`、または `ScreenConnect`。 |
| `EventType` | `Connection`、`ConnectionRequest`、`ConnectionAccepted`、`SessionRequest`、`SessionStart`、`SessionEnd`、`Participant`、`ParticipantRemoved`、`RemoteID`、`RemoteAddress`、`RemoteInfo`、`LocalID`、`LocalAddress`、`Authentication`、`AuthenticationFailed`、`FileTransfer`、`CommandLine`、`Command`、`CommandOutput`、`WorkingDirectory`、`Setting`、または `--all-lines` 指定時の `Line`。 |
| `Direction` | ログに記載がある場合の、ログを書き込んだ側から見た `Incoming` または `Outgoing`。 |
| `RemoteID` | 接続相手の AnyDesk または TeamViewer の ID。AnyDesk の `RemoteAddress` には、同じプロセスとスレッド (記録がある場合はファイバーも同じ) の直前の ID を一度だけ対応付けます。 |
| `RemoteName` | 相手側が名乗ったとおりの名前: コンピューター名、TeamViewer のアカウント名、または Splashtop の表示名。ScreenConnect の場合はリレー ホストです。 |
| `RemoteAddress` | 書かれているとおりの、相手側のアドレスとポート。 |
| `LocalID` | 同じログの前の行から得た、このコンピューターの AnyDesk または TeamViewer の ID。 |
| `LocalAddress` | AnyDesk から見た、このコンピューターのパブリック アドレス (`External address`)。 |
| `LocalUser` | TeamViewer が接続について記録した Windows ユーザー。 |
| `ProfileUser` | ログがあるプロファイル、つまり `AppData` の 1 つ上のフォルダーです (RustDesk のサービスの場合は `LocalService` など)。プロファイルの外にあるログでは空です。 |
| `Authentication` | 書かれているとおりの、接続の承認方法: AnyDesk の `User`、`Passwd`、`Token`、`REJECTED`、`Authenticated by local user`、`Passphrase not accepted`、Splashtop の `ok`。 |
| `ConnectionType` | `RemoteControl` や `FileTransfer` などの、TeamViewer の接続の種類。 |
| `ConnectionID` | TeamViewer の接続 GUID、Splashtop のセッション ID、または RustDesk の接続番号 (`#7`)。 |
| `File` | 書かれているとおりの、転送のファイルまたはフォルダー、Atera の作業フォルダー、または ScreenConnect の `SendFilesDirectory`。 |
| `FileAction` | ファイルに対して行われたこと (`download start`、`upload finish`、`prepare`、`send`、`write`、`upload completed` など)。 |
| `Detail` | イベントのその他の情報: リレー、フィンガープリント、オペレーティング システムやバージョン、セッションが閉じた理由、転送の方法とサイズ、コマンドライン、Atera のコマンドやその出力、ScreenConnect の設定。 |
| `Message` | 継続行を含む元の記録。ScreenConnect の中継先が複数ある場合、`Setting` に設定の XML 全体を、各 `RemoteAddress` に該当するホストとアドレスの対応を記録します。 |
| `Log` | ツールのどのログか: `connection_trace`、`file_transfer_trace`、`trace`、`Connections_incoming`、`Connections`、`Logfile`、`SPLog`、`FTCLog`、`log`、`package log`、または `user.config`。 |
| `SourceFile` | 読み取ったファイル。入力ディレクトリからの相対パス、`-f` の場合はファイル名です。 |
| `Line` | ファイル内での行番号。`user.config` では、その設定が始まる行です。 |
| `Problems` | 存在しない日付、無効なテキスト、または Unicode ではないパス。省略しないでください。 |

JSON と JSONL は同じフィールドを保持します。`Line` は数値、`Problems` はリストで、空の値は `null` です。

## タイムラインでの扱い { #timeline-behavior }

`auto-parse` は、レコードを `LateralMovement/RemoteAccessLogs.csv` (または `.json`/`.jsonl`) に保存し、統合された `-j` タイムラインに追加します。`-Z` を指定すると、UTC の時刻はそのオフセットで表示されます。`TimeWritten` とローカル時刻はそのまま残ります。`super-timeline` は、各レコードの `Time` から 1 つのイベントを作り、`AnyDesk session request` のようにツールとイベントでラベルを付けます。接続の `EndTime` からは 2 つ目のイベントを作ります。オフセットのないローカル時刻は `--assume-offset` を指定した場合にだけイベントになり、完全な日付のないレコードは時刻なしとして数えられます。

## 調査戦略 { #investigation-strategy }

1. `Connection` レコードを一覧にし、相手側の ID、各要求の承認方法 (`Authentication`)、その日時を確認します。`Passwd` または `Token` による接続は、キーボードの前に誰もいなくても承認されます。
2. それらの ID をトレース ログと TeamViewer のログで調べ、接続元のアドレス (`RemoteAddress`) と、セッションの正確な開始と終了を確認します。
3. `FileTransfer` レコードを一覧にして、持ち込まれたツールや持ち出されたデータを探し、そのファイル名を `$MFT`、USN ジャーナル、Defender で追跡します。
4. `CommandLine` レコードで `--install`、`--set-password`、`--start-with-win` を確認します。これらは無人インストールを示します。Atera の `Command` と `CommandOutput` レコードを読み、何が実行され、何が返されたかを確認します。
5. ScreenConnect のリレー ホストとアドレスを指標として使います。ほかのコンピューターで同じインスタンスが見つかれば、同じ操作者を示します。
6. サービスの作成とログオンのイベント、ツールの初回実行を示す Prefetch と Amcache、そしてアドレスについてはファイアウォールやプロキシのログで裏付けます。

## テストしたバージョン { #tested-versions }

テストには、ほかのツールが独立して読み取った結果のある公開ファイルを使用しています。

- DLEAPP のラボ データにある、Windows 11 上の AnyDesk 9.8.3 と Ubuntu 上の AnyDesk 8.1.0。DLEAPP の期待される結果と照合しています。
- plaso のテスト ファイルにある、Windows 10 上の TeamViewer 15.50.5。plaso の TeamViewer パーサーと照合しています。ログにあるセッションを UTC で表すと、着信接続の開始と終了に一致します。
- DFIRArtifactMuseum にある、Synacktiv のラボで記録された AnyDesk 7.0 と Splashtop 3.52 のログの抜粋。
- テスト用に RustDesk の形式で作成した RustDesk のログ。
- Synacktiv (フランス語環境のコンピューター) と、JPCERT/CC およびトレンドマイクロ (日本語環境のコンピューター) が公開した行から、テスト用に作成した Atera のコマンド ログ。それぞれ日が先の形式と年が先の形式として読み取ります。
- テスト用に作成した ScreenConnect の `user.config`。比較できる公開ファイルは見つかりませんでした。
- 空のファイル、別の内容のファイル、有効な UTF-8 でも UTF-16 でもないテキスト、存在しない日付。

新しい Splashtop のログのレイアウトと TeamViewer 10 は、公開されている解説記事に掲載された行で確認しました。ScreenConnect のサーバー データベース (`Session.db`) は、まだ読み取りに対応していません。時刻の保存方法を示す公開サンプルがないためです。

## さらに詳しい情報 { #further-details }

- [リモートアクセス (ユーザー側)](remote-access.md): ユーザーがこのコンピューターから行った接続
- [Synacktiv: Legitimate RATs: a comprehensive forensic analysis of the usual suspects](https://www.synacktiv.com/en/publications/legitimate-rats-a-comprehensive-forensic-analysis-of-the-usual-suspects)
- [AnyDesk: トレース ファイルとは](https://support.anydesk.com/docs/what-are-trace-files)
- [TeamViewer: ログ ファイルの場所](https://www.teamviewer.com/en/global/support/knowledge-base/teamviewer-classic/contact-support/find-your-log-files/)
- [DLEAPP の AnyDesk アーティファクト](https://github.com/abrignoni/DLEAPP/blob/main/scripts/artifacts/anyDesk.py)
- [plaso の TeamViewer パーサー](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/teamviewer.py)
- [RustDesk](https://github.com/rustdesk/rustdesk)
- [JPCERT/CC とトレンドマイクロ: Analysis on legit tools abused in human operated ransomware (JSAC 2023)](https://jsac.jpcert.or.jp/archive/2023/pdf/JSAC2023_1_1_yamashige-nakatani-tanaka_en.pdf)
