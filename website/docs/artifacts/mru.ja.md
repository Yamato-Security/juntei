# MRU リスト (RunMRU、TypedPaths、WordWheelQuery、TypedURLs) { #most-recently-used-lists-runmru-typedpaths-wordwheelquery-typedurls }

## MRU リストとは { #what-the-lists-are }

Windows とそのプログラムは、ユーザーが最近入力したものや開いたものの短いリストを、そのユーザーの `NTUSER.DAT` に保存します。

- **RunMRU:** [ファイル名を指定して実行] ダイアログ (Win+R) に入力されたコマンド。`cmd`、`powershell -ep bypass`、`\\server\share`、`regedit` など。
- **TypedPaths:** エクスプローラーのアドレス バーに入力されたパス。
- **WordWheelQuery:** エクスプローラーの検索ボックスで検索された語句。
- **TypedURLs:** Internet Explorer のアドレス バーに入力されたアドレス。Windows 8 以降は、それぞれが入力された日時も `TypedURLsTime` に記録されます。
- **ペイント (Paint) と WordPad:** それぞれが最近開いたファイル (`Recent File List`)。

<span class="evidence-strength">この証拠から判断できること:</span> ユーザーがこのコマンド、パス、検索語、アドレスを入力した、またはプログラムがこのファイルを開いたと判断できます。日時がわかるのは各リストの最新のエントリだけで、キーの最終書き込み日時がその日時になります。例外は入力されたアドレスで、`TypedURLsTime` からそれぞれの日時がわかります。

## 場所 { #location }

```text
C:\Users\<user>\NTUSER.DAT
Software\Microsoft\Windows\CurrentVersion\Explorer\RunMRU          a, b, … in MRUList order
Software\Microsoft\Windows\CurrentVersion\Explorer\TypedPaths      url1 (the most recent), url2, …
Software\Microsoft\Windows\CurrentVersion\Explorer\WordWheelQuery  0, 1, … in MRUListEx order
Software\Microsoft\Internet Explorer\TypedURLs                     url1, url2, …
Software\Microsoft\Internet Explorer\TypedURLsTime                 url1, url2, … (FILETIME)
Software\Microsoft\Windows\CurrentVersion\Applets\Paint\Recent File List    File1, File2, …
Software\Microsoft\Windows\CurrentVersion\Applets\Wordpad\Recent File List  File1, File2, …
```

すべてのプロファイルについて、`NTUSER.DAT` をそのトランザクション ログとともに収集してください。

## 分析時の注意点 { #analyst-cautions }

- **日時はリストごとに 1 つです。** リストが変わるとキーの最終書き込み日時も変わるため、その日時がわかるのは最新のエントリだけです (`IsMostRecent`、`LastUsedUTC`)。ほかのエントリは順序だけがわかり、日時はありません。`TypedURLsTime` からは、入力された各アドレスの日時がわかります (`TypedTimeUTC`)。
- **入力されたことは、実行されたことを意味しません。** RunMRU は、正常に実行されたかどうかに関係なく、[ファイル名を指定して実行] ダイアログに入力された内容を記録します。Windows は各コマンドの末尾に `\1` を付けて保存しますが、Juntei はそれを取り除きます。Prefetch、BAM、UserAssist、プロセス作成イベントと照合してください。
- **リストは短いです。** 各リストは最新のエントリだけを保持し、プライバシー設定やクリーンアップ ツールによって消去されることもあります。削除された値には `parse-registry read --recover-deleted` を使用してください。
- **語句は入力されたものです。** WordWheelQuery が保持するのは入力されたテキストで、検索で見つかったものではありません。
- **順序はリストで決まります。** RunMRU では `MRUList`、WordWheelQuery では `MRUListEx` が順序を示します。それ以外のリストでは、値の番号が順序を示します (`url1` と `File1` が最新です)。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-registry mru <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find NTUSER.DAT hives
  -f, --file <FILE>      Parse one NTUSER.DAT
      --log1/--log2      Supply transaction logs explicitly
      --no-logs          Do not replay logs

Filtering:
      --list <LISTS>  runmru, typedpaths, wordwheelquery, typedurls, paint, wordpad

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
```

```bash
juntei parse-registry mru -d evidence/ -o mru.csv
juntei parse-registry mru -f NTUSER.DAT --list wordwheelquery,typedpaths -t jsonl
juntei parse-registry mru -f NTUSER.DAT --list runmru -t jsonl \
  | jq 'select(.Value | test("powershell|cmd|mshta"; "i"))'
```

概要には、リストごとのエントリ数と、日時が最も新しいエントリ (入力されたアドレスと、各リストの最新のエントリ) が新しい順に表示されます。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `Host`, `User`, `UserSID`, `SourcePath` | ホスト、プロファイルの所有者 (パスまたはシェル フォルダーから取得)、システムの `ProfileList` から取得した SID、ハイブ。 |
| `List` | `RunMRU`、`TypedPaths`、`WordWheelQuery`、`TypedURLs`、`Paint`、または `Wordpad`。 |
| `MRU-Position`, `IsMostRecent` | リスト内の位置 (0 が最新)。MRU リストにその値の名前がない場合は空です。 |
| `ValueName` | `a`, `0`, `url1`, `File1`, … |
| `Value` | コマンド (末尾の `\1` を除く)、パス、検索語、アドレス、またはファイル。 |
| `TypedTimeUTC` | `TypedURLsTime` から取得した、アドレスが入力された日時。 |
| `LastUsedUTC` | キーの最終書き込み日時。最新のエントリにだけ入ります。 |
| `KeyPath`, `KeyLastWrittenUTC` | キーとその最終書き込み日時。最新のエントリの日時であり、すべての行の日時ではありません。 |
| `DataRaw` | デコードできない場合の、値のバイト列 (16 進数)。 |
| `TransactionLogStatus`, `LogsApplied` | レジストリ復旧の状況 (トランザクション ログの適用)。 |
| `Problems` | MRU リストに名前があるのにキーにない値、MRU リストに名前がない値、名前が不正な値、型の誤り、途中で切れた語句、FILETIME ではない日時。 |

## 調査戦略 { #investigation-strategy }

1. RunMRU で、ユーザーが入力したコマンド、スクリプト、ネットワーク共有、管理ツールを確認します。
2. TypedPaths と WordWheelQuery で、ユーザーが探したフォルダーやファイル (資格情報、エクスポートしたデータ、アーカイブ、リムーバブル メディアやネットワーク上の場所) を確認します。
3. 入力されたアドレスを、`TypedTimeUTC` を使ってタイムラインに配置します。
4. Prefetch、BAM、UserAssist、ShellBags、LNK ファイル、ジャンプ リスト、ブラウザ履歴と照合します。

## さらに詳しい情報 { #further-details }

- [libyal winreg-kb: 最近使用した (MRU) キー](https://github.com/libyal/winreg-kb/blob/main/docs/sources/explorer-keys/Most-recently-used.md)
- [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser)
