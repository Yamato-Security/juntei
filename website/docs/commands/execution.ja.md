# ファイルコマンド { #file-commands }

`parse-file` は、アーティファクト固有のファイル (Prefetch、ショートカット、ジャンプ リスト、.NET Framework の使用状況ログ、CryptoAPI の URL キャッシュ、Defender の検出履歴、ログ、隔離ファイル、Windows ファイアウォールのログ、Windows 11 のメモ帳が保存したタブ、PowerShell の履歴とトランスクリプト、Outlook の PST、OST、MSG、OFT ファイル、ごみ箱のインデックス ファイル、タスク スケジューラのタスク ファイル、AnyDesk、TeamViewer、Splashtop、RustDesk、Atera、ScreenConnect のログ、IIS、Apache、Nginx、Tomcat のアクセスログ、Unix シェルと、Python と Node.js のプロンプトの履歴、およびエクスプローラーのサムネイルキャッシュ) を処理します。自動ジャンプ リストは複合ファイルのコンテナーを使用し、カスタム ジャンプ リストはそれとは異なるバイナリ レイアウトを使用しますが、どちらも同じコマンドで処理します。

Windows 11 22H2+ · [プログラム互換性アシスタントのログ](../artifacts/pca.md) · `PcaAppLaunchDic.txt` · `PcaGeneralDb*.txt`

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file <COMMAND> [OPTIONS]

Commands:
  clr-usage-logs         Parse the .NET Framework's assembly usage logs (CLR_v4.0\UsageLogs\<program>.log)
  cryptnet-url-cache     Parse CryptoAPI's URL cache (certutil -urlcache downloads, CRLs and OCSP responses)
  defender-history       Parse Defender detection history
  defender-logs          Parse Defender MPLog and MPDetection logs
  defender-quarantine    Parse Defender quarantine
  firewall               Parse Windows Firewall logs (pfirewall.log and pfirewall.log.old)
  group-policy           Read cached, local and SYSVOL Group Policy files
  help                   Print this message or the help of the given subcommand(s)
  iis                    Parse IIS W3C and HTTPERR logs and optionally evaluate Sigma rules
  jump-lists             Parse Jump Lists
  lnk                    Parse shortcuts
  notepad-tabs           Parse Windows 11 Notepad's saved tabs and windows (TabState and WindowState)
  outlook                Parse Outlook PST, OST, MSG and OFT files
  pca                    Parse Windows 11 Program Compatibility Assistant logs
  powershell-history     Parse PowerShell command history (PSReadLine)
  powershell-transcript  Parse PowerShell transcripts (Start-Transcript and transcription policy)
  prefetch               Parse Prefetch files
  rdp-cache              Parse RDP bitmap caches (Cache????.bin and bcache*.bmc) and save their screen tiles as images
  recycle-bin            Parse Recycle Bin index files ($I files)
  remote-access          Parse AnyDesk, TeamViewer, Splashtop, RustDesk, Atera and ScreenConnect logs
  scheduled-tasks        Parse scheduled task definitions (Windows\System32\Tasks XML, Windows\Tasks .job files and exports)
  shell-history          Parse Unix shell, Python and Node.js command histories (Git Bash and WSL)
  thumbcache             Parse Windows thumbnail caches (thumbcache_*.db) and save their images
  web-access-logs        Parse Apache, Nginx and Tomcat access logs and optionally evaluate Sigma rules
  wmi-repository         Inventory WMI repository classes, instances and permanent event subscriptions

Options:
  -h, --help  Print help
```

## `parse-file clr-usage-logs` { #parse-file-clr-usage-logs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file clr-usage-logs <INPUT> [OPTIONS]

Read the logs the .NET Framework 4 runtime writes for Auto NGen: UsageLogs\<program>.log in the
CLR_v4.0, CLR_v4.0_32 and CLR_v4.0_ARM64 folders of each profile's AppData\Local\Microsoft. One row
per log, with the program it is named after, the user from the profile path and the GAC assemblies
and native images the program loaded. The logs hold no times.

Input:
  -d, --directory <DIR>  Directory to search recursively for CLR usage logs (.log files in Microsoft\CLR_*\UsageLogs folders)
  -f, --file <FILE>      File path to one CLR usage log

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file clr-usage-logs -d evidence/ -o clr-usage-logs.csv
juntei parse-file clr-usage-logs -f Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/powershell.exe.log -t json
```

ログごとに 1 つのレコードを出力します。レコードには、ログの名前の由来であるプログラム、プロファイルのパスから得たユーザー、ランタイムのアーキテクチャと、ログの各行から得たバインド コンテキスト、GAC アセンブリ、ネイティブ イメージが含まれます。ログには日時がないため、代わりにファイルの `$MFT` の日時を参照してください。概要には、ユーザーとプログラムが一覧表示されます。[.NET CLR 使用状況ログ](../artifacts/clr-usage-logs.md)を参照してください。

## `parse-file cryptnet-url-cache` { #parse-file-cryptnet-url-cache }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file cryptnet-url-cache <INPUT> [OPTIONS]

Read the MetaData and Content files of each CryptnetUrlCache folder: the URL, last sync time and HTTP
response details of everything CryptoAPI and certutil -urlcache downloaded, with the content's hashes.

Input:
  -d, --directory <DIR>  Directory to search recursively for CryptnetUrlCache folders
  -f, --file <FILE>      File path to one MetaData file (its Content file is read from ..\Content)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file cryptnet-url-cache -d evidence/ -o cryptnet-url-cache.csv
juntei parse-file cryptnet-url-cache -f CryptnetUrlCache/MetaData/42144B09D3FB4C625C8B9515846C4CD0 -t jsonl
```

キャッシュのエントリごとに 1 つのレコードを、URL、最終同期時刻 (UTC)、サーバーの応答の詳細、コンテンツの種類とハッシュとともに出力します。概要には、`certutil -urlcache` で取得したファイルなど、証明書データではないダウンロードが一覧表示されます。[CryptnetUrlCache](../artifacts/cryptnet-url-cache.md)を参照してください。

## `parse-file defender-history` { #parse-file-defender-history }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file defender-history <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for detection history files (Scans\History\Service\DetectionHistory\<nn>\<GUID>)
  -f, --file <FILE>      File path to one detection history file (DetectionHistory\<nn>\<GUID>)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file defender-history -d evidence/ -o defender-history.csv
juntei parse-file defender-history -f DetectionHistory/02/6AFE33A0-19BA-4FFF-892F-B700539D7D63 -t jsonl
```

Defender が隔離しなかった脅威も含め、各検出のリソースごとに 1 つのレコードを出力します。[Defender の検出履歴](../artifacts/defender-history.md) を参照してください。

## `parse-file defender-logs` { #parse-file-defender-logs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file defender-logs <INPUT> [OPTIONS]

Read the protection logs (MPLog-*.log) and detection logs (MPDetection-*.log) in
ProgramData\Microsoft\Windows Defender\Support.

Input:
  -d, --directory <DIR>  Directory to search recursively for Defender logs (MPLog-*.log and MPDetection-*.log)
  -f, --file <FILE>      File path to one Defender log (MPLog-*.log or MPDetection-*.log)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file defender-logs -d evidence/ -o defender-logs.csv
juntei parse-file defender-logs -f MPLog-20220310-113238.log -t jsonl
```

Defender の保護ログと検出ログが書き込むエントリごとに 1 つのレコードを出力します。スキャンされたプログラム、検出とそれに対して行われた処理、コマンドライン、ハッシュ付きのクラウド照会、ブロックされたファイル、動作監視、除外、サービスの開始とバージョンが含まれます。[Defender の保護ログ](../artifacts/defender-logs.md) を参照してください。

## `parse-file defender-quarantine` { #parse-file-defender-quarantine }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file defender-quarantine <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Defender quarantine folders (a volume, a Quarantine folder, a collection of hosts)
  -f, --file <FILE>      File path to one quarantine entry (Quarantine\Entries\{GUID})

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
      --extract <DIR>       Write quarantined files (likely malware, never run) with a .quarantined extension
  -C, --clobber             Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file defender-quarantine -d evidence/ -o quarantine.csv
juntei parse-file defender-quarantine -d evidence/ -o quarantine.csv --extract isolated-output/
```

抽出時には、バイナリのセキュリティ ストリームをそのまま保存し、所有者、アクセス許可、SDDL を記載した読みやすい `.security_descriptor.txt` レポートも作成します。[Defender 隔離](../artifacts/defender-quarantine.md) を参照してください。

## `parse-file firewall` { #parse-file-firewall }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file firewall <INPUT> [OPTIONS]

Read Windows Firewall's text logs: pfirewall.log and pfirewall.log.old in
Windows\System32\LogFiles\Firewall, or a log at another path. One row per allowed connection,
dropped packet or lost-events line, each read by the log's #Fields header. Times stay as written, in
the computer's local time.

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows Firewall logs (pfirewall.log, pfirewall.log.old and .log or .old files with the firewall's header)
  -f, --file <FILE>      File path to one Windows Firewall log

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file firewall -d evidence/ -o firewall.csv
juntei parse-file firewall -f Windows/System32/LogFiles/Firewall/pfirewall.log -t jsonl
```

ログの 1 行ごとに 1 つのレコードを出力します。対象は、ファイアウォールが許可した接続、破棄したパケット、イベントの欠落を示す行です。各行はログ自身の `#Fields` ヘッダーに従って読み取り、時刻はコンピューターのローカル時刻で書かれたとおりに出力します。概要には、破棄されたパケットの送信元と、ローカル ポートごとの許可された受信接続が一覧表示されます。[Windows ファイアウォールのログ](../artifacts/firewall.md)を参照してください。

## `parse-file group-policy` { #parse-file-group-policy }

[グループポリシーのファイル](../artifacts/group-policy.md#files) — ローカルポリシー、キャッシュされたテンプレート、レジストリ設定、セキュリティテンプレート、基本設定、スクリプトの登録内容

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file group-policy <INPUT> [OPTIONS]

Read GPT.ini, Registry.pol, GptTmpl.inf, preference XML, policy comments and script registrations.

Input:
  -d, --directory <DIR>  Directory to search recursively for Group Policy evidence
  -f, --file <FILE>      Path to one input file

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. With -t and without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```shell
juntei parse-file group-policy -d evidence/ -o GroupPolicy.csv
juntei parse-file group-policy -f Registry.pol -t jsonl
```

## `parse-file iis` { #parse-file-iis }

IIS W3C ログは、各リクエストの時点で有効なフィールドヘッダーに従って解析します。アクセス時刻は UTC です。パスとクエリのエンコードは記録どおりに保持します。元の証拠はファイル名と行番号で確認できます。

`cs-uri-stem` を含む `#Fields:` ヘッダーがある IIS の `.log` ファイルを使用します。Juntei は、最初の対応するヘッダーより前の行をスキップします。

Juntei は、`#Fields:` ヘッダーに `cs-uri` と `s-reason` がある HTTP.sys のエラーログにも対応しています。既定の保存先は `Windows/System32/LogFiles/HTTPERR` です。`LogType` を `HTTPERR` に絞り、`ErrorReason` と `QueueName` を確認してください。HTTP.sys は、リクエストが IIS に届く前にエラーを記録することがあります。ステータスが記録されていなくても、それだけではリクエストの結果を判断できません。これらのエラーには単一レコードの Sigma ルールが適用されますが、IIS の相関ルールの対象からは除外されます。

`LoggedURI` には HTTP.sys が記録した `cs-uri` の値全体が入ります。記録時にデコードや切り詰めが行われている場合があるため、最初の `?` を境に分けた `URIStem` と `URIQuery` は目安です。

独自の相関ルールが使うベース ルールに HTTPERR のレコードが一致すると、スキャンごとに 1 回警告が表示され、抑制されたアラートの件数が示されます。個別のアラートを残すには、Sigma の `correlation` ブロックに `generate: true` を指定してください。その場合も、HTTPERR のレコードは相関分析の対象外です。

IIS2heal 由来のルールは、不審なユーザーエージェント、ペイロードの断片、Web シェルの可能性があるパスを検出します。相関ルールの一つは、同じクライアントとサイトでリダイレクトまたはアクセス拒否の後、30 分未満で `200` が返されたリクエストを調べます。二つのパスは表記が異なり、正規化すると一致する必要があります。後のリクエストの `cs-username` に `-` が記録されている場合が対象です。列自体がない場合は対象外です。

```sh
juntei parse-file iis -d evidence -o iis-results --sigma
juntei parse-file iis -f httperr1.log -o http-errors --sigma
juntei parse-file iis -f u_ex261210.log -o json-results -t jsonl --sigma-rules local-rules
juntei auto-parse -d evidence -o parsed --sigma
```

Sigma スキャンは任意です。同梱ルールには NemesIIS と IIS2Bleed のリクエスト指標が含まれます。探索や失敗した試行でも検知されるため、コード実行の有無は HTTP ステータスと端末側の証拠を照合して判断してください。`--sigma-rules` では Sigma の相関ルールも読み込めます。同梱の IIS2Bleed 相関ルールは、8.3 形式の短いファイル名へのリクエストに続いて、同じクライアントに範囲応答が返された場合に検知します。サーバーとサイトが一致するリクエストを関連付けます。IIS ログにこれらの項目がない場合は、サイトごとにディレクトリを分け、ローテーションしたログを同じディレクトリにまとめてください。

[共通の IIS ルール](https://github.com/Yamato-Security/iis-sigma-rules)は、デコードした URI から SQL インジェクション、クロスサイトスクリプティング、OS コマンドインジェクション、パストラバーサル、サーバーサイドリクエストフォージェリを検知します。ペイロードを調べる 6 件のルールは通常の `404` 応答を除外します。ただし、`404.5`、`404.11`、`404.18`、`404.19` は IIS の要求フィルターが試行をブロックした可能性があるため、ペイロードが一致すればこれらの応答でも検知します。ログのエクスポート時には `sc-substatus` を残してください。標準の W3C ログには POST の本文が記録されません。

IIS ログから Exchange の ProxyShell に特徴的なルーティング、Exchange の静的ファイルへの不審な POST、SharePoint の ToolShell の痕跡、ワイルドカードを使った 8.3 形式の短いファイル名の探索、F5 iControl の Bash エンドポイントへの POST も検知します。記録されている場合は `cs-uri-query` と `cs(Referer)` も残してください。

このほか、機密ファイルへのリクエスト、強制ブラウジング、アップロード用フォルダー内のスクリプトへのアクセス、スキャナーのユーザーエージェントも検知します。`304` 応答にファイルの内容は含まれません。スクリプトのパスへの `PUT` の成功は、WebDAV の `MOVE` や `COPY` よりも高い優先度で検知されます。移動先やコピー先はファイル操作の記録で確認してください。パスワード推測のルールは、同じクライアントから同じサイトへの IIS ログオンが 5 分以内に 20 回以上失敗すると検知します。

CVE-2026-105519 のルールは、`cs-uri-stem` と `cs-uri-query` を結合し、パスとクエリの境界に現れるトラバーサルのパターンを検知します。サーバーがエラーを返した試行も検知対象です。`200` 応答だけでは認可の回避に成功したとは判断できません。

Juntei は IIS ログで FTP、SMTP、NNTP と識別できた通信を解析対象から除外します。アクセスの多いサーバーではリクエストが数百万件になることがあるため、[`super-timeline`](super-timeline.md) は既定では Sigma アラートだけを追加します。すべてのリクエストを追加するには `--include-iis-requests` を指定してください。

Apache、Nginx、Tomcat には [`parse-file web-access-logs`](#parse-file-web-access-logs) を使用してください。同じリクエストの列を出力し、IIS 専用ではないルールを実行します。

[IIS W3C](https://learn.microsoft.com/en-us/iis/configuration/system.applicationhost/sites/site/logfile/) · [Sigma / NemesIIS](https://github.com/Yamato-Security/juntei/blob/dev/THIRD_PARTY_NOTICES/iis/README.md)

## `parse-file jump-lists` { #parse-file-jump-lists }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file jump-lists <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for jump lists (*.automaticDestinations-ms, *.customDestinations-ms)
  -f, --file <FILE>      File path to one jump list
      --code-page <CP>   Code page of text in links that isn't Unicode: the system's ANSI code page (932 for Japanese) [default: 1252]

Output:
  -o, --output <PATH>       Save every entry: a directory of CSV tables, or a file (json, jsonl)
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, json and jsonl are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file jump-lists -d evidence/ -o jump-lists
juntei parse-file jump-lists -f sample.automaticDestinations-ms -t jsonl | jq .
```

[Jump Lists](../artifacts/jump-lists.md)を参照してください。

## `parse-file lnk` { #parse-file-lnk }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file lnk <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for shortcuts (*.lnk)
  -f, --file <FILE>      File path to one shortcut
      --code-page <CP>   Code page of text that isn't Unicode: the system's ANSI code page (932 for Japanese) [default: 1252]

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file lnk -d evidence/ -o lnk.csv
juntei parse-file lnk -f suspicious.lnk -t jsonl | jq .
```

[LNK ショートカット](../artifacts/lnk.md) を参照してください。

## `parse-file notepad-tabs` { #parse-file-notepad-tabs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file notepad-tabs <INPUT> [OPTIONS]

Read the files Windows 11 Notepad keeps its session in (LocalState\TabState and WindowState in its
package folder): each tab's file path, encoding, settings and text, with unsaved edits replayed, and
each window's tab order and position.

Input:
  -d, --directory <DIR>  Directory to search recursively for Notepad's TabState and WindowState folders
  -f, --file <FILE>      File path to one tab or WindowState file (the files of the same tab or window beside it are read too)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file notepad-tabs -d evidence/ -o notepad-tabs.csv
juntei parse-file notepad-tabs -f LocalState/TabState/a5fe7595-b7c3-4a7a-9c86-a14c41a5812d.bin -t jsonl
```

タブごとに 1 つ、WindowState のコピーごとに 1 つのレコードを出力します。タブのレコードには、保存されたファイルのパス、エンコーディング、改行コード、設定、テキストが含まれます。テキストには、その後ろにメモ帳が保持している未保存の編集を再現します。ウィンドウのレコードには、タブの並び順、アクティブなタブ、位置とサイズが含まれます。概要には、未保存のテキストがあるすべてのタブが一覧表示されます。[メモ帳のタブ](../artifacts/notepad-tabs.md)を参照してください。

## `parse-file outlook` { #parse-file-outlook }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file outlook <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Outlook files (*.pst, *.ost, *.msg, *.oft)
  -f, --file <FILE>      File path to one PST, OST, MSG or OFT file (told apart by its contents, whatever its name)
      --code-page <CP>   Code page of text that isn't Unicode, for items that don't give theirs: the system's ANSI code page (932 for Japanese) [default: 1252]

Output:
  -o, --output <PATH>              Save every row: a directory of CSV tables, or a file (json, jsonl)
  -t, --output-type <TYPE>         Output type: csv (default), json, jsonl. Without -o, json and jsonl rows are written to stdout
      --properties                 Also write every property of the stores, folders, items, recipients and attachments (the Properties table)
      --extract-attachments <DIR>  Write each attachment's data once to DIR, named by its SHA-256 (attachments can be malware: never run them)
  -C, --clobber                    Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file outlook -d Users -o outlook-csv
juntei parse-file outlook -f mailbox.ost -t jsonl | jq 'select(.Table == "Items")'
juntei parse-file outlook -f invoice.msg -o msg-csv --properties --extract-attachments isolated-output/
```

出力されるテーブルは、読み取ったファイル、そのフォルダー、すべてのアイテム (フォルダーの非表示アイテムと、添付ファイルに埋め込まれたアイテムを含みます)、受信者、添付ファイル、連絡先、予定表アイテム、タスクです。`--properties` を指定すると、保存されているとおりのすべてのプロパティも出力します。[Outlook](../artifacts/outlook.md)を参照してください。

## `parse-file pca` { #parse-file-pca }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file pca <INPUT> [OPTIONS]

Read PcaAppLaunchDic.txt (each program's last launch) and PcaGeneralDb0.txt and PcaGeneralDb1.txt
(abnormal exits and other compatibility events) in C:\Windows\appcompat\pca.

Input:
  -d, --directory <DIR>  Directory to search recursively for PcaAppLaunchDic.txt and PcaGeneralDb<n>.txt
  -f, --file <FILE>      File path to one PCA log (PcaAppLaunchDic.txt or PcaGeneralDb<n>.txt)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file pca -d evidence/ -o pca.csv
juntei parse-file pca -f PcaAppLaunchDic.txt -t jsonl
```

起動ディクショナリ (各プログラムの最後の起動) と一般データベース (異常終了、ブロックされたドライバー、失敗したインストーラー、リゾルバーの呼び出し) の 1 行ごとに 1 つのレコードを、書かれているとおりの UTC 時刻とともに出力します。[プログラム互換性アシスタントのログ](../artifacts/pca.md)を参照してください。

## `parse-file powershell-history` { #parse-file-powershell-history }

```text
Usage: juntei parse-file powershell-history <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find PSReadLine history files (PSReadLine\*_history.txt)
  -f, --file <FILE>      Parse one history file, including a renamed copy

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  csv (default), json, jsonl
  -C, --clobber             Overwrite files when saving

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file powershell-history -d evidence/ -o powershell-history.csv
juntei parse-file powershell-history -f copied-history.txt -t jsonl
```

`-o` を省略してレコードを標準出力に書くには `-t` を指定します。両方とも省略すると概要を表示します。`json` は個別に整形したオブジェクト、`jsonl` は 1 行に 1 オブジェクトを書き込みます。単独のコマンドには `-Z` オプションがありません。エンコーディングと解釈については [PowerShell 履歴](../artifacts/powershell-history.md)を参照してください。

## `parse-file powershell-transcript` { #parse-file-powershell-transcript }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file powershell-transcript <INPUT> [OPTIONS]

Read the transcripts that Start-Transcript and transcription policy write
(PowerShell_transcript.<computer>.<id>.<time>.txt): each session's header, commands, output and end.

Input:
  -d, --directory <DIR>  Directory to search recursively for PowerShell_transcript.*.txt
  -f, --file <FILE>      File path to one PowerShell transcript (any name)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file powershell-transcript -d evidence/ -o transcripts.csv
juntei parse-file powershell-transcript -f transcript-copy.txt -t jsonl
```

セッションの開始、コマンド (その出力を含む)、セッションの終了ごとに 1 つのレコードを、PowerShell がコンピューターのローカル時刻で書き込んだ時刻とともに出力します。コマンドに時刻が付くのは、呼び出しヘッダーがある場合だけです。[PowerShell トランスクリプト](../artifacts/powershell-transcripts.md)を参照してください。

## `parse-file prefetch` { #parse-file-prefetch }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file prefetch <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for prefetch files (*.pf)
  -f, --file <FILE>      File path to one prefetch file

Records:
  -T, --timeline  One record per execution (the last 8 run times of every file), sorted by time

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. With -t and without -o, records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file prefetch -d evidence/ -o prefetch.csv
juntei parse-file prefetch -d evidence/ -T -o prefetch-timeline.csv
```

[Prefetch](../artifacts/prefetch.md)を参照してください。

## `parse-file rdp-cache` { #parse-file-rdp-cache }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file rdp-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for RDP bitmap caches (Cache????.bin, bcache*.bmc)
  -f, --file <FILE>      File path to one RDP bitmap cache file

Output:
  -o, --output <FILE>       Save every tile's record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -x, --extract <DIR>       Save each cache file's tiles as BMP images (for RdpCacheStitcher) and a PNG collage, a folder per cache file
      --collage-only        With --extract, save only the collages
      --collage-width <N>   Tiles per row of the collages [default: 64]
  -C, --clobber             Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file rdp-cache -d evidence/ -o rdp-cache.csv --extract rdp-cache/
juntei parse-file rdp-cache -f Cache0000.bin --extract rdp-cache/ --collage-only
```

[RDP ビットマップキャッシュ](../artifacts/rdp-cache.md)を参照してください。

## `parse-file recycle-bin` { #parse-file-recycle-bin }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file recycle-bin <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Recycle Bin index files ($I files)
  -f, --file <FILE>      File path to one $I file

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file recycle-bin -d evidence/ -o recycle-bin.csv
juntei parse-file recycle-bin -f '$IABC123.docx' -t jsonl | jq .
```

[ごみ箱](../artifacts/recycle-bin.md) を参照してください。

## `parse-file remote-access` { #parse-file-remote-access }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file remote-access <INPUT> [OPTIONS]

Read connection_trace.txt, file_transfer_trace.txt and *.trace (AnyDesk), Connections_incoming.txt,
Connections.txt and TeamViewer*_Logfile.log (TeamViewer), SPLog.txt and FTCLog.txt (Splashtop),
the logs in a RustDesk folder, Atera's package logs (Packages\AgentPackage*\log.txt) and a
ScreenConnect client's user.config.

Input:
  -d, --directory <DIR>  Directory to search recursively for AnyDesk, TeamViewer, Splashtop, RustDesk, Atera and ScreenConnect logs
  -f, --file <FILE>      File path to one log (connection_trace.txt, ad_svc.trace, Connections_incoming.txt, TeamViewer15_Logfile.log, SPLog.txt…)
  -a, --all-lines        Include every log line, not only connections, sessions, addresses and file transfers

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file remote-access -d evidence/ -o remote-access-logs.csv
juntei parse-file remote-access -f "C:/ProgramData/AnyDesk/connection_trace.txt" -t jsonl
```

接続、セッション要求、リモート ID またはアドレス、認証、ファイル転送、コマンド、セッションの終了ごとに 1 つのレコードを出力します。各レコードには、書かれているとおりの行と時刻、および UTC 時刻の根拠が含まれます。[リモートアクセスツールのログ](../artifacts/remote-access-logs.md) を参照してください。

## `parse-file shell-history` { #parse-file-shell-history }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file shell-history <INPUT> [OPTIONS]

Read .bash_history, .sh_history (bash or ksh93), .zsh_history, .zhistory, fish_history (in
.local\share\fish), .python_history and .node_repl_history in user profiles and WSL home folders:
one row per command, with the time the shell wrote for it (bash time stamps, zsh EXTENDED_HISTORY,
fish).

Input:
  -d, --directory <DIR>  Directory to search recursively for history files in user profiles and WSL home folders
  -f, --file <FILE>      File path to one history file (another name is recognized by its content)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file shell-history -d evidence/ -o shell-history.csv
juntei parse-file shell-history -f copied/.zsh_history -t jsonl
```

履歴のエントリごとに 1 つのレコードをファイル内の順に出力します。各レコードには、ユーザー、WSL ディストリビューション、シェルがそのエントリについて書き込んだ時刻 (bash のタイムスタンプ、zsh の `EXTENDED_HISTORY`、fish) が UTC で含まれます。ほとんどのエントリには時刻がありません。[Unix シェルと REPL の履歴](../artifacts/shell-history.md) を参照してください。

## `parse-file scheduled-tasks` { #parse-file-scheduled-tasks }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file scheduled-tasks <INPUT> [OPTIONS]

Read the Task Scheduler's task definitions (the XML files in Windows\System32\Tasks), Task Scheduler 1.0's
.job files (Windows\Tasks) and exported task XML: one record per action, with the task's registration details,
principal, settings and triggers, and a .job file's last run time, exit code and status.

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows\System32\Tasks folders and Windows\Tasks\*.job files (or a copied Tasks folder)
  -f, --file <FILE>      File path to one task file, .job file or exported task XML

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file scheduled-tasks -d evidence/ -o scheduled-tasks.csv
juntei parse-file scheduled-tasks -f exported-task.xml -t jsonl
juntei parse-file scheduled-tasks -f At1.job -t json
```

各タスクのアクションごとに 1 つのレコード (アクションのないタスクでは 1 つ) を出力します。各レコードには、コマンドまたは COM ハンドラー、タスクを実行するアカウント、文章で表したトリガー、すべての設定、登録情報が含まれます。タスク スケジューラ 1.0 の `.job` ファイル (`Windows\Tasks\*.job`) も同じ列に出力され、さらに最終実行時刻 (ローカル時刻)、終了コード、状態が加わります。これらのファイルにはアカウントは記録されません。時刻は書かれたままで、どのタイムゾーンを基準にしているかも示します。概要には、`\Microsoft\` 以外のタスクが実行するコマンドが表示されます。[スケジュールされたタスクのファイル](../artifacts/scheduled-tasks.md) を参照してください。

## `parse-file thumbcache` { #parse-file-thumbcache }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file thumbcache <INPUT> [OPTIONS]

Read Explorer's thumbnail caches (thumbcache_16.db to thumbcache_2560.db, thumbcache_sr.db, thumbcache_wide.db,
thumbcache_exif.db, thumbcache_wide_alternate.db, thumbcache_custom_stream.db) and thumbcache_idx.db from
Windows Vista to Windows 11: one row per cached entry with its cache ID, image type, size, SHA-256 and checksum
results. Windows Search keeps the same cache ID for each indexed file (System.ThumbnailCacheId).

Input:
  -d, --directory <DIR>  Directory to search recursively for thumbnail caches (thumbcache_*.db)
  -f, --file <FILE>      File path to one thumbnail cache file or thumbcache_idx.db (a cache file is read with the thumbcache_idx.db beside it)

Output:
  -o, --output <FILE>       Save every entry's record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -x, --extract <DIR>       Save each cached image as Windows stored it (BMP, JPEG or PNG), a folder per cache file
  -C, --clobber             Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file thumbcache -d evidence/ -o thumbcache.csv --extract thumbnails/
juntei parse-file thumbcache -f Explorer/thumbcache_256.db -t jsonl
```

キャッシュされたサムネイルごとに 1 つのレコードを出力します。各レコードには、キャッシュ ID、識別子、画像の形式とサイズ、SHA-256、Windows のチェックサムが一致するかどうかが含まれ、`thumbcache_idx.db` からは同じキャッシュ ID を保持するキャッシュが加わります。`--extract` は、各画像を Windows が保存したとおりの形式で、キャッシュ ファイルごとのフォルダーに保存します。キャッシュ ID は Windows Search の `System.ThumbnailCacheId` で、これによってサムネイルをそのファイルのパスと結び付けられます。[サムネイルキャッシュ](../artifacts/thumbcache.md) を参照してください。

## `parse-file web-access-logs` { #parse-file-web-access-logs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file web-access-logs <INPUT> -o <DIR> [OPTIONS]

Read the access logs of Apache httpd (including XAMPP), Nginx and Apache Tomcat in the Common and
Combined Log Formats, with or without a virtual host and extra fields, plain or gzip-compressed: one
request per line with its time in UTC and the logged UTC offset, in the request model of parse-file iis.

Input:
  -d, --directory <DIR>  Directory to search recursively for access logs (recognized by their content)
  -f, --file <FILE>      File path to one access log (plain text or gzip)
      --computer <NAME>  Computer name for the Comp column

Output:
  -o, --output <DIR>        Directory to save WebAccessLogs-Requests and WebAccessLogs-SigmaAlerts in
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl
  -C, --clobber             Replace existing result tables

Sigma:
      --sigma               Scan the requests with the bundled webserver Sigma rules that are not IIS-only
      --sigma-rules <PATH>  Also load webserver rules from a YAML file or directory (enables the scan)
      --rule-notices        Print source credits and license texts for the bundled rules

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file web-access-logs -d evidence/ -o web-logs --sigma
juntei parse-file web-access-logs -f access.log.2.gz -o web-logs -t jsonl
```

Common Log Format と Combined Log Format のログから、リクエストごとに 1 つのレコードを `parse-file iis` と同じリクエストの列で出力します。仮想ホストや追加フィールドの有無、プレーン テキストか gzip 圧縮かは問いません。列には、UTC の時刻と記録された UTC オフセット、クライアント、メソッド、パス、クエリに分けたリクエスト、ステータス、サイズ、ユーザー、ユーザーエージェント、参照元 (Referer) が含まれます。エスケープはデコードされ、`Raw` には記録されたとおりの行が残ります。アクセスログの行ではない行もレコードとして残り、その理由が `Problems` に示されます。ディレクトリ入力では、ログを内容で識別します。`--sigma` は、IIS 専用ではない 21 個の同梱 Web サーバー ルールでリクエストをスキャンします。[Web アクセスログ](../artifacts/web-access-logs.md) を参照してください。

## `parse-file wmi-repository` { #parse-file-wmi-repository }

[WMI リポジトリ](../artifacts/wmi-repository.md) · 名前空間、クラス、インスタンス、イベント フィルターとコンシューマーの関連付け

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file wmi-repository <INPUT> [OPTIONS]

Read offline WMI repository files together. Keep OBJECTS.DATA, INDEX.BTR and MAPPING1.MAP to
MAPPING3.MAP in the same directory. Each binding links to its filter and consumer by record ID
when both can be identified. A subscription record does not establish execution.

Input:
  -d, --directory <DIR>  Directory to search recursively for WMI repositories
  -f, --file <FILE>      One OBJECTS.DATA file beside its index and mapping files
      --computer <NAME>  Attribute these repositories to a known computer

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, write the records to stdout
  -C, --clobber             Overwrite the output file

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file wmi-repository -d evidence/ -o wmi.csv
juntei parse-file wmi-repository -f Repository/OBJECTS.DATA --computer LAB01 -o wmi.jsonl -t jsonl
```
