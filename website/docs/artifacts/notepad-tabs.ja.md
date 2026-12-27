# メモ帳のタブ { #notepad-tabs }

## ファイルに記録される内容 { #what-the-files-record }

Windows 11 のメモ帳 (Microsoft Store アプリ) は、前回閉じたときのタブを、未保存のテキストも含めて復元して起動します。メモ帳は、このセッションをパッケージ フォルダー内の 2 つのフォルダーに保存します。

- **`TabState`**: タブごとに 1 つの `<GUID>.bin` ファイルがあります。ファイルから開いたタブには、そのファイルのパス、メモ帳が読み込んだときまたは保存したときのファイルのサイズと最終書き込み時刻、エンコーディング、改行コードが記録されます。どのタブにも、選択範囲、設定 (右端での折り返し、右から左への読み取り順序、Unicode 制御文字、および Markdown に対応したバージョンでは書式設定)、テキストが記録されます。メモ帳の実行中は、変更のたびにテキストの後ろに編集チャンクが追加されます。編集チャンクには、変更の開始位置、削除された文字数、入力または貼り付けられた文字が記録されます。メモ帳は終了するときに、変更後のテキストで元のテキストを上書きし、チャンクを破棄します。タブ ファイルの隣には、そのタブの新しい選択範囲と設定を記録した小さな状態ファイルが 2 つ (`<GUID>.0.bin` と `<GUID>.1.bin`) 置かれることがあります。
- **`WindowState`**: ウィンドウごとに `<GUID>.0.bin` と `<GUID>.1.bin` の 2 つのコピーがあります。各コピーには、ウィンドウのタブの ID が順に並び、アクティブなタブと、ウィンドウの位置とサイズが記録されます。メモ帳は 2 つのコピーを交互に書き込むため、古いほうのコピーは変更 1 回分遅れており、閉じたばかりのタブがまだ載っていることがあります。

メモ帳は、未保存のテキストをこれらのファイル以外のどこにも保存しません。無題のタブに入力したメモや、保存されなかったファイルへの変更は、これらのファイルにしかありません。ファイルの各部分の末尾には CRC32 チェックサムがあります。

<span class="evidence-strength">この証拠から判断できること:</span> メモ帳が最後にセッションを書き込んだ時点で、このユーザーのメモ帳でこれらのタブがこのテキストとともに開かれており、これらのファイルが開かれていたと判断できます。タブがいつ開かれたか、テキストがいつ入力されたかは、これらのファイルからはわかりません。

## 保存場所と収集 { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\Packages\Microsoft.WindowsNotepad_8wekyb3d8bbwe\LocalState\TabState\
C:\Users\<user>\AppData\Local\Packages\Microsoft.WindowsNotepad_8wekyb3d8bbwe\LocalState\WindowState\
```

すべてのプロファイルについて、両方のフォルダーを収集してください。ディレクトリ入力と `auto-parse` は、`TabState` または `WindowState` という名前のフォルダーにある、GUID の名前を持つすべてのファイル (`<GUID>.bin`、`<GUID>.0.bin`、`<GUID>.1.bin`) を読み取ります。同じ `LocalState` フォルダーの下にある 2 つのフォルダーは、まとめて読み取ります。ユーザーは、パッケージ フォルダーがあるプロファイル フォルダーから判断します。

タブを閉じると、メモ帳はそのタブのファイルを削除します (未保存のテキストがある場合は、保存するかどうかを確認した後で削除します)。閉じたタブのファイルは、`$MFT`、USN ジャーナル、または未割り当て領域に削除済みファイルとして残ることがあり、古いほうの WindowState コピーにそのタブがまだ載っていることもあります。メモ帳の設定はパッケージの `Settings\settings.dat` にありますが、このコマンドはこれを読み取りません。Windows 10 以前の従来のメモ帳はセッションを保存しません。また、Notepad++ などのほかのエディターは、セッションを別の場所に保存します。

## 分析時の注意点 { #analyst-cautions }

- **最後のセッションだけです。** 保存したテキスト、破棄したテキスト、閉じたタブのテキストは、これらのファイルには残りません。メモ帳が前回終了したときにテキストに書き込んだ編集も、個々の編集としては残りません。テストでは、編集チャンクがファイルにあったのはメモ帳の実行中だけでした。そのため、稼働中のコンピューターから収集したファイルには編集チャンクが含まれていることがあります。Juntei は編集チャンクを再現するため、`Text` はタブに表示されていた内容になります。
- **変更のない保存済みファイルのタブには、テキストがありません。** 最近のバージョンのメモ帳は、このようなタブのテキスト、サイズ、時刻を保存しません。テキストはファイルにあるからです。2024 年のバージョンは、テキストとファイルの SHA-256 も保存していました。未保存の変更があるタブでは、`Text` には変更後の内容が入っており、ディスク上のファイルとは異なる場合があります。
- **`FileModified` はファイルの時刻であり、ユーザーの操作の時刻ではありません。** これは、メモ帳がファイルを読み込んだとき、または最後に保存したときのファイルの最終書き込み時刻で、100 ナノ秒単位です。メモ帳は、ディスク上でファイルが変更されたことに気付くためにこの時刻を保持しています。最近のバージョンは、タブに未保存の変更がある間だけこの時刻を保存します。ファイルの `$MFT` の最終書き込み時刻と異なる場合は、メモ帳が読み込んだ後にファイルが変更されています。
- **削除されたテキストは再構成したものです。** `DeletedText` は、編集チャンクが削除した文字を順に並べたものです。Backspace キーや Delete キーを続けて押した削除は 1 つのエントリになり、選択して上書き入力したテキストは別のエントリになります。入力ミスもすべて含まれ、対象はメモ帳が前回終了してからの編集だけです。Markdown のタブには編集チャンクがありません。メモ帳はテキスト全体を書き直します。
- **改行と位置。** メモ帳はタブ内の改行を CR として保持しますが、Juntei は LF として表示します。ファイル自体の改行コードは `LineEndings` にあります。選択範囲は UTF-16 のコード単位で数え、改行は 1 単位として数えます。テストでは、改行が CR だけのファイルで `LineEndings` が CRLF になりました。
- **ウィンドウは変更 1 回分遅れていることがあります。** 現在の WindowState コピーは、欠けがなく CRC32 チェックに合格するコピーのうち、新しいほうです。どのウィンドウにも載っていないタブには位置がありません。WindowState ファイルがすべて収集されたかどうかを確認してください。
- **破損があっても、読み取れる部分は残します。** 途中で切れているタブ ファイルや CRC32 チェックに失敗したタブ ファイルでは、破損箇所より前に読み取った値を残し、`Problems` に問題の内容を示します。破損した編集チャンクは、読み取ったとおりに適用します。このようなテキストは、ほかのソースと照合してください。
- **ユーザーはフォルダーから判断します。** プロファイルのパッケージ フォルダー以外の場所にあるコピーには、ユーザーがありません。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-file notepad-tabs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Notepad's TabState and WindowState folders
  -f, --file <FILE>      Parse one tab or WindowState file and the files of the same tab or window

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file notepad-tabs -d evidence/ -o notepad-tabs.csv
juntei parse-file notepad-tabs -d evidence/ -t jsonl | jq 'select(.TabStatus == "Unsaved" or .TabStatus == "Modified")'
juntei parse-file notepad-tabs -f LocalState/TabState/a5fe7595-b7c3-4a7a-9c86-a14c41a5812d.bin -t json
```

既定のファイル形式は CSV です。`-t csv`、`-t json`、`-t jsonl` を指定して `-o` を指定しない場合、レコードは標準出力に書き込まれます。どちらも指定しない場合は、概要だけが表示されます。概要には、ユーザーごとのメモ帳のフォルダー、種類と状態ごとのタブ、WindowState ファイル、および未保存のテキストがあるすべてのタブが、テキストの冒頭と未保存の編集の数とともに表示されます。既存の出力を上書きするには `-C` を追加してください。`-C` を指定しても、入力ファイルの上に出力が書き込まれることはありません。

`-f` を指定すると、Juntei は同じフォルダーにある同じタブのファイル (または同じウィンドウのもう一方のコピー) も読み取ります。そのため、タブ ファイルを指定すると状態ファイルも、状態ファイルを指定するとタブ ファイルも読み取られます。エクスポートしたコピーなど、別の名前のファイルは内容から判別します。128 MiB を超えるファイルは読み取りません。破損があっても処理は止まりません。メモ帳のものではないファイルや空のファイルは読み取らなかったファイルとして一覧に示し、それ以外は読み取れた内容を残します。

## 出力フィールド { #output-fields }

各タブ ファイル (またはタブ ファイルのない状態ファイル) は `Tab` 行に、各 WindowState コピーは `Window` 行になります。Tab 行はウィンドウのタブの順に並び、Window 行はその後に、現在のコピーを先頭にして並びます。

| フィールド | 解釈 |
|---|---|
| `RecordType` | `Tab` または `Window` です。 |
| `User`、`UserSource` | フォルダーがあるプロファイルと、`ProfilePath` です。プロファイル外のコピーでは空です。 |
| `TabID` | ファイル名から得たタブの GUID です。 |
| `TabType` | `File` (ファイルから開いた、またはファイルに保存したタブ) または `Untitled` です。タブ ファイルのない状態ファイルでは空です。 |
| `TabStatus` | `Saved` (未保存の変更がないファイルのタブ)、`Modified` (未保存の変更があるファイルのタブ)、`Unsaved` (テキストがある無題のタブ)、`Empty` (テキストがない無題のタブ) のいずれかです。メモ帳の未保存フラグより前でファイルが切れている場合は空です。 |
| `FilePath` | `File` タブのファイルです。メモ帳が書き込んだとおりに示します。 |
| `FileModified` | メモ帳がファイルを読み込んだとき、または保存したときのファイルの最終書き込み時刻 (UTC) です。上の注意点を参照してください。 |
| `SavedFileSize` | メモ帳がファイルを読み込んだとき、または保存したときのファイルのサイズ (バイト) です。メモ帳がサイズと時刻を保存していない場合は空です。 |
| `FileSHA256` | ファイルの SHA-256 です。2024 年のバージョンが保存しており、最近のバージョンは保存しません。 |
| `Encoding` | `ANSI`、`UTF-16LE`、`UTF-16BE`、`UTF-8 with BOM`、`UTF-8` のいずれかです。 |
| `LineEndings` | メモ帳がファイルについて記録した改行コードで、`CRLF`、`CR`、`LF` のいずれかです。 |
| `Text` | 未保存の編集を再現し、改行を LF にしたタブのテキストです。テキストを保持していない保存済みファイルのタブでは空です。 |
| `UnsavedChunks` | テキストの後ろにある編集チャンクの数です。メモ帳が前回終了してからの編集を表します。 |
| `DeletedText` | 編集チャンクが削除したテキストです。連続した削除ごとに 1 つのエントリで、最大 65,536 文字です。 |
| `SelectionStart`、`SelectionEnd` | 選択範囲またはカーソルの位置です (UTF-16 のコード単位)。 |
| `WordWrap`、`RightToLeft`、`ShowUnicode` | タブの右端での折り返し、右から左への読み取り順序、Unicode 制御文字の表示の設定です。 |
| `Formatting` | `Unformatted`、`Markdown`、`Markdown syntax` のいずれかです。Markdown に対応したバージョンで記録されます。 |
| `Options` | 設定の後ろにあるオプションのバイトを、保存されたとおりに 16 進数で示します。 |
| `WindowID` | ウィンドウの GUID です。Tab 行では、現在のコピーにそのタブが載っているウィンドウです。 |
| `TabPosition`、`IsActiveTab` | そのウィンドウ内でのタブの位置 (1 から数えます) と、アクティブなタブだったかどうかです。 |
| `TabCount`、`TabOrder` | Window 行で、ウィンドウに載っているタブの数と、その ID の並びです。 |
| `ActiveTabID`、`ActiveTabPosition` | アクティブなタブと、その位置 (1 から数えます) です。 |
| `MissingTabFiles` | ウィンドウに載っているのに、一緒に読み取った `TabState` フォルダーにタブ ファイルがないタブです。古いほうのコピーが書き込まれた後に閉じたタブなどです。 |
| `WindowLeft`、`WindowTop`、`WindowRight`、`WindowBottom`、`WindowWidth`、`WindowHeight` | ウィンドウの位置とサイズ (ピクセル) を、保存されたとおりに示します。最大化したウィンドウは、-8 のような負の値から始まることがあります。 |
| `Sequence` | 状態ファイルまたは WindowState コピーのシーケンス番号です。最も大きいものが最新です。 |
| `IsCurrent` | この WindowState コピーが、タブの配置に使われたコピーかどうかです。 |
| `SlackBytes` | WindowState コピーのチェックサムの後ろにあるバイト数です。メモ帳はファイルを縮めないため、古いタブの一覧の一部が残っていることがあります。Juntei はこのバイト数を数えますが、デコードはしません。 |
| `SourceFile` | タブ ファイル、状態ファイル、または WindowState コピーです。入力ディレクトリからの相対パスで示します。 |
| `StateFile` | 選択範囲と設定を表示している状態ファイルです。タブ ファイルの値を表示している場合は空です。 |
| `Problems` | CRC32 チェックの失敗、途中で切れたファイルや編集チャンク、範囲外の値、別のバージョンのタブ ファイルに属する状態ファイル、ウィンドウに載っているのにファイルがないタブです。省略しないでください。 |

JSON と JSONL は同じフィールドを保持します。数、位置、ウィンドウの値は数値、設定は `true` または `false`、`DeletedText`、`TabOrder`、`MissingTabFiles`、`Problems` はリストで、空の値は `null` です。

## タイムラインでの扱い { #timeline-behavior }

`auto-parse` は、レコードを `FileAndFolderOpening/NotepadTabs.csv` (または `.json`/`.jsonl`) に保存し、統合された `-j` タイムラインに追加します。`super-timeline` は、各タブの `FileModified` から `Notepad tab stored file modification` というイベントを 1 つ作り、`FilePath` をパスとして、ユーザーとともに入れます。タブ ファイル自体が書き込まれた時刻は、このコマンドではなく `$MFT` ([`parse-ntfs mft`](mft.md)) から得られます。

## 調査戦略 { #investigation-strategy }

1. 概要を読みます。未保存のテキストがあるタブとその冒頭が、ユーザーごとに一覧表示されます。
2. `Unsaved` と `Modified` のタブの `Text` を読み、続いて `DeletedText` で、メモ帳が前回終了してから削除された内容を確認します。
3. `FilePath` を、ユーザーがメモ帳で開いていたファイルの一覧として使い、[Jump Lists](jump-lists.md)、[LNK のショートカット](lnk.md)、[RecentDocs](recentdocs.md)、`$MFT` と比較します。`FileModified` は、ファイル自体の時刻と比較します。
4. 最近閉じたタブについては、古いほうの WindowState コピーと `MissingTabFiles` を確認します。削除された `TabState` ファイルと、メモ帳がファイルを書き込んだ時刻については、`$MFT` と USN ジャーナルを確認します。

## テストしたバージョン { #tested-versions }

テストには、ラボの VM 上の Windows 11 (ビルド 26300) でメモ帳 11.2609 が書き込み、メモ帳の実行中と終了後にコピーしたファイルを使用しています。対象は、すべてのエンコーディングと CRLF および LF の改行によるファイルのタブ (保存したものと、変更して保存しなかったもの)、Backspace と Delete による編集と日本語の行を含む無題のタブ、保存せずに閉じたタブ、Markdown のタブ、2 つ目のウィンドウです。公開テスト ファイルは、メモ帳 11.2504 (ogmini の Notepad-State-Library)、右から左に書くアラビア語のテキストを含む 2024 年のバージョン、Markdown に対応したビルド 26200 (AbdulRhman Alfaifi の notepad_parser) を対象としています。それ以外は、合成したファイルと破損したファイルで確認しています。独立した Python のリーダーと notepad_parser は、同じ値を出力します。[パーサーの検証](../resources/validation.md#notepad-tabs)を参照してください。

## さらに詳しい情報 { #further-details }

- [ogmini の Notepad-State-Library](https://github.com/ogmini/Notepad-State-Library) と [Windows のメモ帳に関するブログ記事](https://ogmini.github.io/tags.html#Windows-Notepad)
- [AbdulRhman Alfaifi: Exploring Windows Artifacts: Notepad Files](https://u0041.co/posts/articals/exploring-windows-artifacts-notepad-files/) と [notepad_parser](https://github.com/AbdulRhmanAlfaifi/notepad_parser)
- [Jump Lists](jump-lists.md) と [LNK のショートカット](lnk.md): ユーザーが開いたファイルのほかの痕跡
- [$MFT](mft.md): タブ ファイル自体の時刻と、削除されたタブ ファイル
