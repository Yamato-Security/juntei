# Microsoft Defender の保護ログ { #microsoft-defender-protection-logs }

## ログに記録される情報 { #what-the-logs-record }

Microsoft Defender は、イベント ログとは別に、トラブルシューティング用の独自のテキスト ログを書き込みます。イベント ログが上書きされたり消去されたりした後でも、これらのログには、何が実行され、何が見つかったかが残っていることがよくあります。`parse-file defender-logs` は次のログを読み取ります。

- **保護ログ** (`MPLog-<date>-<time>.log`):
  - Defender がファイルをスキャンするきっかけとなったプログラムと、各プログラムのプロセス ID、スキャンに最も時間がかかったファイル (`EstimatedImpact`)、およびプロセス スキャンの件数 (`ProcessCounts`)
  - 検出 (`DetectionAdd`、`DetectionEvent`)、それに対して行われた処理 (`DetectionClean`、`ThreatAction`)、およびそれを見つけたスキャン (`ResourceScan`)
  - Defender が報告したコマンドライン (`Threat`、`Lowfi`)、およびプロセス メモリ内のスキャンと検出 (`EmsScan`、`EmsDetection`)
  - クラウドで照会されたファイルとその SHA-1 および SHA-256 (`SdnQuery`)、ファイル システム フィルターがブロックしたファイルやスキャンできなかったファイル (`BlockedFile`、`UnsuccessfulScan`)、Defender が判定のキャッシュをやめたファイル (`FilterCachingDisabled`)、およびファイルの元の名前 (`OriginalFileName`)
  - 動作監視のテレメトリ: プロセスとその ID、イメージ パス、SHA-256、一致した動作シグネチャ (`BmTelemetry`)
  - パスとプロセスの除外 (`Exclusion`、`ProcessExclusion`)、リアルタイム保護の設定とその変更 (`RtpPerf`、`RtpConfigChange`)、およびサービス ログのヘッダー (`LogHeader`)
- **検出ログ** (`MPDetection-<date>-<time>.log`): サービスの開始と停止、および製品、エンジン、シグネチャのバージョン (`ServiceStarted`、`ServiceStopped`、`Version`)

これらのログの行のほとんどは、Defender 自身のトラブルシューティング用のメッセージです。Juntei は、上に挙げたエントリを出力します。

<span class="evidence-strength">この証拠から判断できること:</span> 記録された時刻に、Defender がそのエントリを記録しました。`EstimatedImpact` または `BmTelemetry` のエントリにあるプログラムは、Defender がそのプログラムのためにスキャンした時点で実行中でした。検出は製品の判定であり、脅威が実行されたことを示すものではありません。また、修復のエントリは、脅威が完全に削除されたことを示すものではありません。

## 保存場所と収集 { #location-and-collection }

```text
C:\ProgramData\Microsoft\Windows Defender\Support\MPLog-<date>-<time>.log
C:\ProgramData\Microsoft\Windows Defender\Support\MPDetection-<date>-<time>.log
```

ディレクトリ入力と `auto-parse` は、どのフォルダーにあっても、これらのログを名前で見つけます。`Support` にある Defender のほかのファイル (`MpCmdRun.log` など) は別の形式なので、読み取りません。Defender は時間の経過とともに新しいログを作り、その一部だけを残すため、どこまでさかのぼれるかは場合によって異なります。`Support` フォルダー全体を収集してください。Kumade は、Defender フォルダーのほかの部分とともに、このフォルダーを既定で収集します。

検出履歴と隔離は別のアーティファクトです。[Defender の検出履歴](defender-history.md) と [Defender の隔離データ](defender-quarantine.md) を参照してください。

## アナリストへの注意事項 { #analyst-cautions }

- **時刻の書き方。** `TimeZone` は、各 `Time` がどのように書かれていたかを示します。
  - `UTC`: 行に `Z` で終わる時刻、またはオフセット付きの時刻が書かれていて、Juntei がそれを UTC にします。新しいログは `Z` のない時刻も書き込みます。このような時刻は、ヘッダー (`Current time: … UTC`) が最初の時刻付きの行から 60 秒以内にあるサービス ログの中では、UTC として読み取ります。
  - `Local`: リソース スキャンと脅威への処理のブロックは、コンピューターのローカル時刻を月が先の形式で書き込みます (`03-10-2022 14:49:22`)。この場合は `Time` にオフセットがなく、`super-timeline` は `--assume-offset` を指定した場合にだけこの時刻を使用します。
  - `Unknown`: タイム ゾーンなしで書かれたそのほかの時刻です。検出ログの時刻や、ヘッダーから UTC であることがわからないログの行の時刻などがあります。

  Juntei がファイル自体の日時から時刻を取ることはありません。
- **動作監視のエントリの日時は、そのプロセスの作成時刻です。** この時刻は、Defender が書き込む FILETIME (`ProcessCreationTime`) から取ります。このブロックには、Defender が書き込んだローカル時刻 (`Details` の `CreationTime`) も残ります。
- **プロセス スキャンの件数には、独自の時刻がありません。** `ProcessCounts` は、その前にある時刻付きの行の時刻、つまりスキャンの開始時刻を使います。
- **除外の行には、Defender 自身の除外も含まれます。** リアルタイム保護が開始するたびに、Defender は除外を書き込みます。これには、Defender 自身のプログラムと Windows エラー報告のための組み込みの除外も含まれます。除外の行の時刻は Defender がその行を書き込んだ時刻であり、除外が追加された時刻ではありません。
- **パスは Defender が書いたとおりです。** ドライブ文字のパス、`\Device\HarddiskVolume<n>` のパス、または `\\?\` のパスで、アーカイブ内のファイル (`->`) を含むこともあります。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-file defender-logs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find MPLog-*.log and MPDetection-*.log
  -f, --file <FILE>      Parse one log

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file defender-logs -d evidence/ -o defender-logs.csv
juntei parse-file defender-logs -d evidence/ -t jsonl \
  | jq 'select(.EntryType == "DetectionAdd" or .EntryType == "Threat")'
juntei parse-file defender-logs -f MPLog-20220310-113238.log -o mplog.csv
```

既定のファイル形式は CSV です。`-t csv`、`-t json`、`-t jsonl` を指定して `-o` を指定しない場合、レコードは標準出力に書き込まれます。どちらも指定しない場合は、概要だけが表示されます。概要には、数えたログとエントリの件数、最も多く名前が挙がった脅威、記録された除外が表示されます。既存の出力を上書きするには `-C` を追加してください。`-C` を指定しても、入力ファイルの上に出力が書き込まれることはありません。

Juntei は、エントリごとに 1 つのレコードを、ファイルと行の順に書き込みます。破損があっても処理は止まりません。バイト オーダー マークしかない検出ログのような空のログは、報告したうえでスキップします。途中で切れたブロックや、有効な UTF-16 でも UTF-8 でもないテキストはレコードを保持し、`Problems` に何が問題だったかが示されます。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `Time` | エントリの時刻です。UTC (RFC 3339、末尾は `Z`)、またはログにタイム ゾーンが書かれていない場合はオフセットなしの時刻 (`YYYY-MM-DD HH:MM:SS`) です。精度は書かれているとおりです。保護が開始する前に書かれたリアルタイム保護のログ (`RTP Start:N/A`) のように、エントリに時刻がない場合は空です。 |
| `TimeZone` | `UTC`、`Local`、または `Unknown`。上記の注意事項を参照してください。 |
| `Log` | `MPLog` または `MPDetection`。 |
| `EntryType` | `EstimatedImpact`、`ProcessCounts`、`DetectionAdd`、`DetectionEvent`、`DetectionClean`、`ThreatAction`、`ResourceScan`、`Threat`、`Lowfi`、`EmsScan`、`EmsDetection`、`SdnQuery`、`BlockedFile`、`UnsuccessfulScan`、`FilterCachingDisabled`、`OriginalFileName`、`BmTelemetry`、`Exclusion`、`ProcessExclusion`、`RtpPerf`、`RtpConfigChange`、`LogHeader`、`ServiceStarted`、`ServiceStopped`、または `Version`。 |
| `ThreatName` | `Trojan:BAT/Vigorf.A` などの、脅威名またはシグネチャ名。 |
| `Process` | プロセス: Defender がスキャンするきっかけとなったプログラム、ブロックされたファイルを開いたプロセス、メモリ内でスキャンされたプロセス、または動作監視のエントリのイメージ パス。 |
| `ProcessID` | Defender が書き込んだプロセス ID。 |
| `Path` | エントリの対象となるファイル: 検出、スキャン、ブロック、照会、または除外されたファイル。 |
| `CommandLine` | `Threat` または `Lowfi` のエントリのコマンドライン。 検出対象が `CmdLine:` で始まる場合は、後続の `;internalCmdLine:` があればその直前までをコマンドラインとして表示します。対象の全文は `Details` に残ります。 |
| `SHA1` | ファイルの SHA-1。クラウドで照会されたファイル、または脅威への処理の対象になったファイルの値です。 |
| `SHA256` | ファイルの SHA-256。クラウドで照会されたファイル、または動作監視のエントリのイメージの値です。 |
| `Action` | `MP_THREAT_ACTION_QUARANTINE` や `quarantine` などの、行われた処理。 |
| `Details` | そのほかのすべての値。Defender が書いたラベルとともに、書かれた順に保持します (CSV では `Label: value; …`)。JSON ではそれらの値のオブジェクトになり、ブロックのリソースのように複数回書かれたラベルは、すべての値をリストで持ちます。 |
| `SourceFile` | 読み取ったファイル。入力ディレクトリからの相対パス、`-f` の場合はファイル名です。 |
| `Line` | エントリが始まる行。 |
| `Problems` | 途中で切れたブロック、無効なテキスト、または Unicode ではないパス。省略しないでください。 |

独自の列を持つ値は、`Details` で繰り返されません。エントリが同じラベルを複数回書いている場合、最初の値が列に入り、それ以外の値は `Details` に残ります。JSON と JSONL は同じフィールドを保持します。`Line` は数値、`Problems` はリストで、空の値は `null` です。

## タイムラインでの扱い { #timeline-behavior }

`auto-parse` は、レコードを `SecurityProducts/DefenderLogs.csv` (または `.json`/`.jsonl`) に保存し、統合された `-j` タイムラインに追加します。`-Z` を指定すると、UTC の時刻はそのオフセットで表示されます。ローカル時刻と不明な時刻はそのまま残ります。`super-timeline` は、各レコードの `Time` から 1 つのイベントを作り、`Defender detection added`、`Defender scanned files for a process`、`Process created (Defender behavior monitoring)` のように、Defender が記録した内容でラベルを付けます。オフセットのない時刻は、`--assume-offset` を指定した場合にだけイベントになります。

## 調査の進め方 { #investigation-strategy }

1. 検出 (`DetectionAdd`、`DetectionEvent`) とその脅威とパス、およびそれに対して行われた処理 (`DetectionClean`、`ThreatAction`) を一覧にします。それらを [検出履歴](defender-history.md) と比較します。履歴ファイルが失われた検出が、ログには残っていることがあります。
2. `Threat` と `Lowfi` のコマンドラインを読みます。Defender は、資格情報のダンプやタスクのスケジュール登録など、不審なコマンドラインを報告します。低忠実度の報告 (`Lowfi`) は、何もブロックしません。
3. `EstimatedImpact` と `BmTelemetry` のエントリにあるプログラムを一覧にします。それぞれ、その時刻に、そのプロセス ID で実行中でした。ほかに痕跡のないツールを探します。
4. `SdnQuery` と `BmTelemetry` のエントリにある SHA-1 と SHA-256 の値を指標として使い、ほかのコンピューターのログでそれらを検索します。
5. `Exclusion` と `ProcessExclusion` のエントリで、Defender 自身のものではないパスを確認します。攻撃者が追加した除外があると、攻撃者のツールはスキャンされません。
6. Defender のイベント ログ、Prefetch、Amcache、USN ジャーナルで裏付けます。

## テストしたバージョン { #tested-versions }

テストでは公開ファイルを使用し、ログ自体のテキストにあるエントリを数えています。

- DFIRArtifactMuseum にある、APT Simulator を実行した後の Windows 10 と Windows Server 2022 の保護ログ、および Belkasoft の CTF のログ。パーサーは、3 つの保護ログから Intrinsec の `mplog_parser` が読み取るすべての行に加えて、そのツールが見落とすエントリ (番号付きの `DETECTION_ADD#1` の行、ほかのソースの検出イベント、そのほかのスキャン失敗と EMS スキャン) も読み取ります。
- 同じ CTF の検出ログと、空の検出ログ。
- CrowdStrike、Intrinsec、artefacts.help が文書化している行の形式で、パーサーのテスト用に作成した保護ログ。公開ログにないエントリを含みます。
- 途中で切れたブロック、UTF-16 の末尾にある端数の 1 バイト、`Support` フォルダー内のほかのファイル。

## 詳細情報 { #further-details }

- [Defender の検出履歴](defender-history.md): 検出ごとに 1 つのファイル
- [Defender の隔離データ](defender-quarantine.md): 隔離されたファイル
- [CrowdStrike: How to Use Microsoft Protection Logging for Forensic Investigations](https://www.crowdstrike.com/en-us/blog/how-to-use-microsoft-protection-logging-for-forensic-investigations/)
- [Intrinsec mplog_parser](https://github.com/Intrinsec/mplog_parser)
- [ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser)
