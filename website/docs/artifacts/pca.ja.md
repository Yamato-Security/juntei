# プログラム互換性アシスタントのログ { #program-compatibility-assistant-logs }

## ログに記録される情報 { #what-the-logs-record }

プログラム互換性アシスタント (PCA) サービス (`PcaSvc`) は、プログラムに互換性の問題がないかを監視します。Windows 11 22H2 以降は、3 つのテキスト ファイルも保持します。`parse-file pca` は次のファイルを読み取ります。

- **`PcaAppLaunchDic.txt`**: プログラムごとに 1 行です。フル パスと、プログラムが最後に起動された時刻 (`LastLaunch`) が記録されます。プログラムを再び実行すると、その行が更新されます。Sygnia のテストでは、デスクトップやほかのプログラムのウィンドウ (エクスプローラー、ブラウザーのダウンロード ページ、7-Zip) からの起動が、RDP 経由の場合も含めて記録されていました。一方、コマンドラインから、スケジュールされたタスクによって、または PsExec で行った起動は記録されていませんでした。
- **`PcaGeneralDb0.txt` と `PcaGeneralDb1.txt`**: 互換性イベントごとに 1 行です。その時刻、レコードの種類、プログラムのパス、ファイルの説明、ベンダー、バージョン、プログラム ID、メッセージが記録されます。Sygnia は 4 つのレコードの種類を特定しました。
  - `0`: インストール中に失敗した、または途中で終了されたインストーラー (`InstallerFailed`) です。
  - `1`: Windows がブロックしたドライバー (`DriverBlocked`) です。`BlockReasonHvci` などの理由が付きます。
  - `2`: 0 以外の終了コードで終了したプログラム (`AbnormalExit`) です。その終了コードが付きます。
  - `3`: PCA リゾルバーの呼び出し (`PcaResolve`) です。リゾルバーの名前と結果が付きます。

<span class="evidence-strength">この証拠から判断できること:</span> 記録されたパスのプログラムが、記録された時刻に起動された (`LastLaunch`)、または実行されて記録されたコードで終了した (`AbnormalExit`) と判断できます。起動時刻は、起動ディクショナリに記録された最後の起動にすぎません。エントリがないことは、プログラムが一度も実行されなかったことを示すものではありません。

## 保存場所と収集 { #location-and-collection }

```text
C:\Windows\appcompat\pca\PcaAppLaunchDic.txt
C:\Windows\appcompat\pca\PcaGeneralDb0.txt
C:\Windows\appcompat\pca\PcaGeneralDb1.txt
```

ディレクトリ入力と `auto-parse` は、これらのファイルを名前で見つけます。ファイルがどのフォルダーにあってもかまいません。Windows は一方の一般データベースが約 2 MB に達するまでそこに書き込み、その後もう一方を消去してそちらに書き込みを続けます。そのため、2 ～ 4 MB 分のイベントが保持されます。`pca` フォルダー全体を収集してください。Kumade は既定でこのフォルダーを収集します。

プログラム互換性アシスタントのレジストリ データ (`Compatibility Assistant\Store`) は別のアーティファクトです。[アプリケーションの互換性](appcompat.md)を参照してください。

## 分析時の注意点 { #analyst-cautions }

- **時刻は UTC です。** Sygnia は、起動ディクショナリの時刻が UTC であることを確認しました。一般データベースも同じ時計を使用します。公開されているテスト VM では、MusicBee の最後の起動が 16:07:48.304 で、それによって作られた PCA リゾルブのレコードが 16:07:48.536 です。
- **一部の起動だけが記録されます。** コマンドライン、スクリプト、サービス、スケジュールされたタスクから、またはリモートで開始されたプログラムは、起動の行を残しません。公開されているテスト VM では、FreeFileSync に、最後に記録された起動より後の異常終了があります。起動ディクショナリに記録されない方法で、再び実行されたということです。
- **起動の行から時刻が失われることがあります。** Windows は起動ディクショナリを ANSI コード ページ (CP-1252) で書き込み、キリル文字や日本語の文字など、そのコード ページにない最初の文字で行を切ります。途中までのパスは `Time` なしで残り、`Problems` にその理由が示されます。Sygnia は、その後 Windows がこのファイルに新しいプログラムを追加しなくなることも確認しました。
- **一般データベースはパスを変えて記録します。** パスは小文字になり、ドライブ文字は削除され、フォルダーは `%programfiles%` や `%USERPROFILE%` などの変数に置き換えられることが多く、ユーザー名も置き換えられます (`%USERNAME%`、または `\users\` の後の `x` の文字)。起動ディクショナリやほかのアーティファクトとは、パスの末尾で照合してください。
- **`ProgramID` は Amcache のプログラム ID です。** Amcache の `InventoryApplication` と `InventoryApplicationFile` でこの ID を検索してください。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-file pca <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find PcaAppLaunchDic.txt and PcaGeneralDb<n>.txt
  -f, --file <FILE>      Parse one file

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file pca -d evidence/ -o pca.csv
juntei parse-file pca -d evidence/ -t jsonl | jq 'select(.EventType == "LastLaunch")'
juntei parse-file pca -f PcaGeneralDb0.txt -o pca-db0.csv
```

既定のファイル形式は CSV です。`-t csv`、`-t json`、`-t jsonl` を指定して `-o` を指定しない場合、レコードは標準出力に書き込まれます。どちらも指定しない場合は、概要だけが表示されます。概要には、数えたファイルとレコードの件数、最新の起動、異常終了が最も多いプログラムが表示されます。既存の出力を上書きするには `-C` を追加してください。`-C` を指定しても、入力ファイルの上に出力が書き込まれることはありません。

Juntei は、行ごとに 1 つのレコードを、ファイル内の順に書き込みます。破損があっても処理は止まりません。空のファイルや、名前は一致してもその形式の行が 1 つもないファイルは、報告したうえでスキップします。途中で切れた行や存在しない日付を持つ行はレコードとして残り、`Problems` に何が問題だったかが示されます。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `Time` | 書き込まれた時刻を UTC (RFC 3339、末尾は `Z`) で、ミリ秒まで示します。行に有効な時刻がない場合は空です。 |
| `TimeZone` | `Time` がある場合は `UTC`。 |
| `Log` | `PcaAppLaunchDic`、`PcaGeneralDb0`、または `PcaGeneralDb1`。 |
| `EventType` | `LastLaunch`、`InstallerFailed`、`DriverBlocked`、`AbnormalExit`、`PcaResolve`、またはほかのレコードの種類の場合は `Other`。 |
| `RecordType` | 書かれているとおりの、一般データベースのレコードの種類 (`0` から `4`)。ほかのツールでは実行ステータス (run status) と呼ばれています。 |
| `Path` | 書かれているとおりのプログラムのパス。 |
| `PathUser` | ボリューム直下の `Users` にあるプロファイルのフォルダー名です。匿名化された名前、ネットワーク共有、別の階層にある同名のフォルダーは空欄になります。パスだけでは実行したユーザーを特定できません。 |
| `Description` | 一般データベースから得たファイルの説明。 |
| `Vendor` | 一般データベースから得たファイルのベンダー (会社)。 |
| `Version` | 一般データベースから得たファイルのバージョン。 |
| `ProgramID` | 一般データベースから得た Amcache のプログラム ID。 |
| `ExitCode` | メッセージから得た、異常終了の終了コード (`0xc0000005`)。 |
| `Message` | 書かれているとおりの、一般データベースのメッセージ。 |
| `SourceFile` | 読み取ったファイル。入力ディレクトリからの相対パス、`-f` の場合はファイル名です。 |
| `Line` | ファイル内での行番号。 |
| `Problems` | 切れた行や破損した行、無効なテキスト、または Unicode ではないパス。省略しないでください。 |

JSON と JSONL は同じフィールドを保持します。`Line` は数値、`Problems` はリストで、空の値は `null` です。

## タイムラインでの扱い { #timeline-behavior }

`auto-parse` は、レコードを `ProcessExecution/PCA.csv` (または `.json`/`.jsonl`) に保存し、統合された `-j` タイムラインに追加します。`-Z` を指定すると、時刻はそのオフセットで表示されます。`super-timeline` は、各レコードの `Time` から 1 つのイベントを作ります。イベントは `PCA last launch`、`PCA abnormal process exit`、`PCA installer failed`、`PCA driver blocked`、または `PCA resolve called` です。

## 調査戦略 { #investigation-strategy }

1. ユーザーが書き込めるフォルダー (`Downloads`、`AppData`、`Temp`) や、リムーバブル ドライブ、ネットワーク ドライブにある `LastLaunch` レコードと、その時刻を一覧にします。
2. ディスク上にもう存在しないプログラムを探します。ファイルが削除された後も、起動の行は残ります。
3. `AbnormalExit` レコードを読んで、クラッシュしたツールや停止されたツールを探します。`DriverBlocked` レコードでは、攻撃者が読み込もうとした脆弱なドライバーを探します。
4. `ProgramID` で Amcache と結合してファイルのハッシュを確認し、時刻を Prefetch、BAM、イベント ログと比較します。

## テストしたバージョン { #tested-versions }

テストには、ほかのツールが独立して読み取った結果のある公開ファイルを使用しています。

- DFIRArtifactMuseum にある Windows 11 Pro 22H2 のファイル。Andrew Rathbun の解説記事で使われた VM のもので、同氏の PCAParser と照合しています。231 行すべてで、すべてのフィールドが一致します。
- plaso のテスト ファイル。plaso の PCA パーサーと照合しています。
- Sygnia の研究をもとにテスト用に作成したファイル。CP-1252 のパス、CP-1252 にない文字で切れた行、CRLF の改行、一般データベースの各種類のレコード 1 つずつ、途中で切れた行、存在しない日付、空のファイルです。

## さらに詳しい情報 { #further-details }

- [アプリケーションの互換性](appcompat.md): プログラム互換性アシスタントのレジストリ データ
- [Amcache](amcache.md): プログラム ID とそのハッシュ
- [Sygnia: Diving into the new Windows 11 PCA artifact](https://www.sygnia.co/blog/new-windows-11-pca-artifact/)
- [AboutDFIR: New Windows 11 Pro (22H2) Evidence of Execution Artifact](https://aboutdfir.com/new-windows-11-pro-22h2-evidence-of-execution-artifact/)
- [PCAParser](https://github.com/AndrewRathbun/PCAParser)
- [plaso の PCA パーサー](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/winpca.py)
