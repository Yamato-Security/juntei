# PowerShell トランスクリプト { #powershell-transcripts }

## トランスクリプトに記録される内容 { #what-the-transcripts-record }

PowerShell は、ユーザーが `Start-Transcript` を実行したときにトランスクリプトを書き込みます。ポリシーでトランスクリプションが有効になっている場合 (グループ ポリシーの設定 **Turn on PowerShell Transcription**、または PowerShell 7 の `powershell.config.json`) は、すべてのセッションについて書き込みます。トランスクリプトは、次の内容を含むテキスト ファイルです。

- セッションごとのヘッダー: 開始時刻、ユーザーと RunAs ユーザー、セッション構成、コンピューターとその OS のバージョン、コマンドライン全体を含むホスト アプリケーション、プロセス ID、PowerShell のバージョン テーブル
- 各コマンド: プロンプトに続くコマンドのテキストと、コンソールに表示されたとおりの出力 (エラーを含む)
- 呼び出しヘッダーを有効にした場合 (`Start-Transcript -IncludeInvocationHeader`、またはポリシーの **Include invocation headers**) は、各コマンドの開始時刻
- トランスクリプトが停止されたときに書き込まれる、終了時刻を含むフッター

<span class="evidence-strength">この証拠から判断できること:</span> ヘッダーにあるユーザーが、開始時刻からそのコンピューターで PowerShell セッションを実行し、記録されたコマンドがそのセッションで実行されて、記録された出力が表示されたと判断できます。呼び出しヘッダーがある場合は、各コマンドが記録された時刻に開始されたと判断できます。

## 保存場所と収集 { #locations-and-collection }

```text
C:\Users\<user>\Documents\PowerShell_transcript.<computer>.<id>.<time>.txt
C:\Users\<user>\Documents\<yyyyMMdd>\PowerShell_transcript.<computer>.<id>.<time>.txt
<OutputDirectory>\<yyyyMMdd>\PowerShell_transcript.<computer>.<id>.<time>.txt
```

`-Path` を指定しない `Start-Transcript` は、ユーザーのドキュメント フォルダー (Linux と macOS では `$HOME`) に書き込みます。ポリシーによるトランスクリプションは、ポリシーの出力ディレクトリの下に日ごとのフォルダー (`yyyyMMdd`) を作って書き込みます。出力ディレクトリがない場合は、ユーザーのドキュメント フォルダーに、直接または日ごとのフォルダーを作って書き込みます。出力ディレクトリはネットワーク共有であることが多いため、`HKLM\SOFTWARE\Policies\Microsoft\Windows\PowerShell\Transcription` (PowerShell 7 では `PowerShellCore`) の `OutputDirectory` で場所を確認し、そこも収集してください。Windows PowerShell 2.0 ～ 4.0 では、ファイル名は `PowerShell_transcript.<time>.txt` でした。

ディレクトリ入力と `auto-parse` は、`PowerShell_transcript.*.txt` という名前のファイルを、どのフォルダーにあっても、大文字と小文字を区別せずに見つけます。`-Path` で保存されたトランスクリプトには任意の名前を付けられます。そのようなファイルは `-f` で解析してください。このオプションは、トランスクリプトのヘッダー、フッター、またはコマンドの開始時刻があるファイルであれば、名前に関係なく読み取ります。Kumade は `--command-output` を指定するとトランスクリプトを収集します。

## 分析時の注意点 { #analyst-cautions }

- **時刻はローカル時刻で、オフセットがありません。** PowerShell は、コンピューターのローカル時刻を秒単位で書き込みます。UTC のアーティファクトと比較する前に、コンピューターのタイム ゾーン (`SYSTEM` ハイブの `TimeZoneInformation`) を確認してください。
- **呼び出しヘッダーがない場合、コマンドには時刻がありません。** 時刻があるのはセッションの開始と終了だけで、コマンドは実行された順に並んでいます。
- **すべてのコマンドが書き込まれるわけではありません。** `-Command`、`-File`、`-EncodedCommand` で実行されたスクリプトは、出力を書き込みますが、コマンドは書き込みません。`-Command` の場合、スクリプトは `HostApplication` にあり、`-EncodedCommand` の場合は base64 でエンコードされた UTF-16LE のテキストとしてそこにあります。`Enter-PSSession` で入力されたコマンドは、リモートのプロンプト (`[SRV01]: PS C:\>`) とともに書き込まれます。一方、`Invoke-Command` が相手のコンピューターで実行した内容は書き込まれません。
- **フッターなしで終わるセッションもあります。** ウィンドウを閉じたりプロセスを終了したりすると、終了時刻は残らず、最後のコマンドの出力が不完全になることがあります。
- **トランスクリプトは変更や削除が可能です。** 出力ディレクトリが保護されていない限り、トランスクリプトはユーザーが書き込めるフォルダーにあるプレーン テキストです。Windows PowerShell 2.0 (インストールされている場合の `powershell.exe -Version 2`) はポリシーを無視します。トランスクリプトがないことは、PowerShell が実行されなかったことを示すものではありません。
- **Juntei が認識するのは PowerShell の既定のプロンプト (`PS <location>>`) です。** コマンドの開始時刻の後では、プロンプトがどのような形でも、次の行をコマンドとして扱います。呼び出しヘッダーがない場合、カスタム プロンプトで入力されたコマンドは出力の中に残ります。また、既定のプロンプトで始まる出力 (`Get-Help` の出力にある例など) はコマンドとして読み取られます。

## Juntei で解析する { #parse-with-juntei }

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

既定のファイル形式は CSV です。`-t csv`、`-t json`、`-t jsonl` を指定して `-o` を指定しない場合、レコードは標準出力に書き込まれます。どちらも指定しない場合は、概要だけが表示されます。概要には、数えたファイル、セッション、レコードの件数、終了のないセッション、およびユーザー、コンピューター、ホスト アプリケーションが表示されます。既存の出力を上書きするには `-C` を追加してください。`-C` を指定しても、入力ファイルの上に出力が書き込まれることはありません。

Juntei は、セッションの開始、コマンド、セッションの終了、およびセッション外のテキストのまとまりごとに 1 つのレコードを、ファイル内の順に書き込みます。

- **ヘッダーは位置で読み取ります。** Windows PowerShell 5.1 はタイトルとラベルをシステムの言語で書き込む (ドイツ語では `Startzeit` や `Befehlsstartzeit`) ため、値はヘッダー内の位置で取得します。Windows PowerShell 2.0 ～ 4.0 の短いヘッダーと、`-UseMinimalHeader` のヘッダーも読み取ります。
- **コマンドは継続行とともに保持します。** コマンドのテキストが完結していない場合 (閉じていない括弧、文字列、ヒア文字列、コメント、またはバッククォートやパイプで終わる行)、完結するまで次の行をコマンドの一部とします。最後まで完結しない場合は、最初の行だけをコマンドとして残します。コマンドの後にある `>> ` で始まる行は、出力の前に PowerShell が続きのコマンドとして書き込むもので、これもコマンドの一部とします。
- **最初のコマンドより前の出力は、セッションの開始に属します。** トランスクリプト ファイルの名前を示す行や、スクリプトの出力全体がこれに当たります。
- **1 つのファイルに複数のヘッダーが書かれることがあります。** `-Append` で追記すると、同じファイルにセッションが追加されます。また、プロセスがヘッダーをもう一度書き込むこともあります (テストでは、ポリシーによるトランスクリプションで PowerShell 7 がそうしました)。ヘッダーごとに新しいセッション番号が始まります。

破損があっても処理は止まりません。空のファイルや、トランスクリプトのヘッダー、フッター、コマンドの開始時刻のいずれもないファイルは、報告したうえでスキップします。256 MiB を超えるファイルは読み取りません。

## 文字エンコーディング { #encoding }

PowerShell は UTF-8 で書き込みます (Windows PowerShell の場合はバイト オーダー マーク付き)。追記する場合は、追記先のファイルのエンコーディングを引き継ぎます。Juntei は、バイト オーダー マークの有無にかかわらず UTF-8 を、バイト オーダー マーク付きの UTF-16LE と UTF-16BE を、そしてバイト オーダー マークなしの UTF-16LE を読み取ります。無効なバイトは U+FFFD になり、`Problems` にその旨が示されます。CRLF と LF の改行は削除します。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `Time` | 書き込まれた時刻です。セッションの開始時刻、コマンドの開始時刻 (呼び出しヘッダーがある場合)、または終了時刻を、コンピューターのローカル時刻で `YYYY-MM-DD HH:MM:SS` の形式で示します。開始時刻のないコマンドと、セッション外のテキストでは空です。 |
| `TimeZone` | `Time` がある場合は `Local`。トランスクリプトにはオフセットが書かれていません。 |
| `EntryType` | `TranscriptStart`、`Command`、`TranscriptEnd`、またはセッション外のテキストの場合は `Output`。 開始時刻だけが残り、コマンド本文がない場合は `InvocationHeader`。 |
| `Session` | ファイル内でのセッションの番号 (1 から)。セッション外では空です。 |
| `SessionStart` | セッションの開始時刻。 |
| `Prompt` | 書かれているとおりの、コマンドの前のプロンプト。`PS C:\Users\alice>`、`PS>`、`PS C:\>>` (入れ子のプロンプト)、または `[SRV01]: PS C:\>` です。 |
| `Location` | プロンプトにある現在のフォルダー。 |
| `RemoteComputer` | プロンプトから得た、リモート セッションのコンピューター。 |
| `Command` | 書かれているとおりのコマンド。継続行と `>> ` の行を含みます。 |
| `Output` | 後に続く出力です。次のコマンド、ヘッダー、またはフッターまでの範囲で、前後の空行は含みません。`TranscriptStart` では、最初のコマンドより前の出力です。 |
| `User` | ヘッダーにあるユーザー (`Username`)。 |
| `RunAsUser` | ヘッダーにある RunAs ユーザー。 |
| `ConfigurationName` | JEA エンドポイントなどのセッション構成。通常は空です。 |
| `Machine` | コンピューター名。 |
| `OperatingSystem` | コンピューター名の後にある OS のバージョン (`Microsoft Windows NT 10.0.19045.0` など)。 |
| `HostApplication` | プログラムとそのコマンドライン。複数行にわたる場合は、そのすべての行を含みます。 |
| `ProcessID` | セッションのプロセス ID。 |
| `PowerShellVersion` | ヘッダーにある `PSVersion`。 |
| `PowerShellEdition` | `Desktop` (Windows PowerShell) または `Core` (PowerShell 7)。 |
| `Details` | `TranscriptStart` では、タイトルとそのほかのバージョンの値 (`BuildVersion`、`CLRVersion`、`GitCommitId`、`OS`、`Platform` など)、`TranscriptEnd` ではタイトルです。CSV では `; ` で区切った `Label: value` の組、JSON ではオブジェクトです。 |
| `SourceFile` | 読み取ったファイル。入力ディレクトリからの相対パス、`-f` の場合はファイル名です。 |
| `FirstLine`, `LastLine` | ファイル内でのレコードの最初と最後の行。 |
| `Problems` | 日付として読めない時刻、途中で切れたヘッダー、ファイルの最初のヘッダーより前のテキスト、対応するコマンドのないコマンドの開始時刻、無効なテキスト、または Unicode ではないパス。省略しないでください。 |

セッションのどのレコードにも、`User` から `PowerShellEdition` までのヘッダーの値が繰り返し入ります。JSON と JSONL は同じフィールドを保持します。`Session`、`FirstLine`、`LastLine` は数値、`Problems` はリスト、`Details` はオブジェクトで、空の値は `null` です。

## タイムラインでの扱い { #timeline-behavior }

`auto-parse` は、レコードを `ShellHistory/PowerShellTranscripts.csv` (または `.json`/`.jsonl`) に保存し、統合された `-j` タイムラインに追加します。これらの時刻には変換するオフセットがないため、`-Z` を指定しても変わりません。`super-timeline` は、`--assume-offset` を指定した場合に、各 `Time` から 1 つのイベントを作ります。イベントは `PowerShell transcript start`、`PowerShell command (transcript)`、`PowerShell transcript end` です。開始時刻のないコマンドはイベントにならず、時刻なしレコードとして数えられます。

呼び出しヘッダーだけが残っている場合、`PowerShell invocation header (command missing)` にその時刻を記録します。これだけでは、どのコマンドが実行されたか、また実行に成功したかは判断できません。

## 調査戦略 { #investigation-strategy }

1. すべてのプロファイルのドキュメント フォルダー、ポリシーの出力ディレクトリ、および `$Transcript` や `-Path` で指定されたフォルダーから、トランスクリプトを収集します。
2. `HostApplication` を読んで `-Command` で実行されたスクリプトを確認し、`-EncodedCommand` をデコードします。
3. コマンドの中から、ダウンロード、エンコードされたコマンド、Defender やそのほかのセキュリティ設定の変更、資格情報へのアクセス、リモート セッションを探します。出力も読んで、何が成功し、何が失敗したかを確認します。
4. PowerShell のイベント ログ (スクリプトブロックログ、イベント 4104)、[PowerShell 履歴](powershell-history.md)、プロセス作成イベント、Prefetch で裏付けます。

## テストしたバージョン { #tested-versions }

テストには、公開ファイルと、テストのために書き込んだトランスクリプトを使用しています。

- plaso にある、英語とドイツ語の Windows PowerShell 5.1 のトランスクリプト。ヘッダーの値、コマンド、出力を、plaso 自身の期待値と照合しています。
- Linux 上の PowerShell 7.6.6 が書き込んだトランスクリプト。呼び出しヘッダー付きの対話型セッション、`-Command` での実行、最小限のヘッダーとその後に追記されたセッション、プロセスを強制終了して終わったセッション、ポリシーによるトランスクリプションです。
- Windows PowerShell の形式でテスト用に作成したファイル。複数行にわたるコマンド、リモートと入れ子のプロンプト、存在しない日付を持つ追記されたセッション、SYSTEM として実行されたスクリプトの UTF-16LE のポリシー トランスクリプト、Windows PowerShell 2.0 ～ 4.0 のヘッダー、先頭が欠けたファイル、ヘッダーの途中で切れたファイルです。

## さらに詳しい情報 { #further-details }

- [PowerShell 履歴](powershell-history.md): 入力されたコマンドの PSReadLine 履歴
- [Microsoft — Start-Transcript](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.host/start-transcript)
- [Microsoft — about_Group_Policy_Settings: Turn on PowerShell Transcription](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_group_policy_settings)
- [Microsoft — about_PowerShell_Config: Transcription](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_powershell_config)
- [Microsoft — about_Logging_Windows: スクリプトブロックログ](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_logging_windows)
- [plaso の PowerShell トランスクリプト パーサー](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/powershell_transcript.py)
