# NTFS トランザクション ログ (`$LogFile`) { #ntfs-transaction-log-logfile }

## 概要と調査上の重要性 { #what-it-is-and-why-it-matters }

NTFS は、Windows が通常システム ボリュームに使用するファイル システムです。NTFS はクラッシュから回復できるように、ファイル システムのメタデータに加えようとしている変更を、`$LogFile` という隠しボリューム ファイルに記録します。各更新は、**redo** バイト (新しい状態) と **undo** バイト (変更をロールバックするために必要な以前の状態) を持つことができます。これは Windows イベント ログ、レジストリの `.LOG1` ファイル、[USN ジャーナル](usn-journal.md) とは別のものです。

調査では、特に以前の状態が役立ちます。undo レコードには、名前変更前のファイル名、削除されたディレクトリ エントリ、メタデータ更新前のタイムスタンプが残っていることがあります。NTFS が USN ジャーナルに書き込んだバイトを含むレコードもあり、その中には収集した `$J` にはもう存在しないレコードも含まれます。ただし、トランザクションの多くはオペレーティング システムの日常的な動作によるもので、攻撃を示すものではありません。

**例:** 削除されたインデックス エントリに `report.txt`、その後に追加されたエントリに `report.txt.encrypted` が含まれているとします。完全なファイル参照、親、トランザクション チェーン、その他のアーティファクトが一致すれば、名前変更の裏付けになります。ただし、この 2 つの名前だけでは、ランサムウェアであること、その実行者、暗号化の正確な時刻は特定できません。

## 保存場所と収集 { #location-and-collection }

```text
C:\$LogFile
D:\$LogFile
```

NTFS ボリュームごとに個別のログがあります。NTFS メタデータを読み取れるツールで取得するか、フォレンジック イメージやスナップショットからエクスポートしてください。通常の Windows のファイル コピーではアクセスできない場合があります。同じボリュームの `$MFT` と `$Extend\$UsnJrnl:$J` も、できるだけ近いタイミングで収集します。元のファイルとハッシュ値を保存してください。後から取得したログには、別の期間のアクティビティが含まれている可能性があります。

`$LogFile` は **循環ログ** で、新しいレコードが古いレコードを上書きします。保持期間はログのサイズと負荷によって異なり、数分から数時間しかない場合もあります。ファイル名や操作が見つからないことは、それが起こらなかった証拠にはなりません。

## レコードからわかることと注意点 { #what-a-record-proves-and-cautions }

- 更新は、NTFS が回復のためにログに記録したメタデータです。redo エントリ 1 つだけでは、上位レベルの操作全体が完了したことや、特定の人物がその操作を開始したことは証明できません。関連するレコード、トランザクションの完了、結果のファイル システムの状態、独立した証拠を照合してください。
- **トランザクション自体のタイムスタンプは基本的にありません。** レコードに含まれるタイムスタンプはファイルのメタデータを表すもので、古い値やコピーされた値、攻撃者が変更した値であることもあります。`CreatedOn` を名前変更やタイムスタンプ変更の時刻としてインシデント タイムラインに載せないでください。USN レコードから別のタイムスタンプが得られる場合があります。
- LSN (ログ シーケンス番号) は、**1 つのボリュームのログ内で** レコードの順序を示します。時刻ではないため、ホストやボリュームをまたいで比較してはいけません。循環バッファーの以前の周回で書かれたレコードが、新しいアクティビティと並んで残っていることがあります。
- トランザクション テーブルのスロットは再利用されます。`TransactionID` だけでなく、`TransactionFirstLSN`、`TransactionID`、クライアントの識別情報、ソースを組み合わせてグループ化してください。チェーンが、保持されているデータの外を指していることもあります。
- ファイル参照には、エントリ番号 **とシーケンス番号** が含まれます。シーケンス番号を見ないと、MFT エントリの再利用によって、無関係なファイルが同じファイルに見えることがあります。
- `$MFT` から得られるパスは、過去のパスを再構築したものではなく、**収集時点の MFT の状態** を表します。Juntei はシーケンス番号を照合し、不明な部分は不明であることを明示します。トランザクションの後に親フォルダーの名前が変更された可能性があり、ハード リンクがあると現在の名前が複数ある場合もあります。
- `TargetInferred` は、オープン属性の対応付けがログの別の部分から得られたことを示します。この対応付けは特に注意して扱ってください。解決できないインデックス エントリは、レイアウトだけを手がかりにデコードされる場合があります。名前は生のバイトや他のソースで検証してください。
- 書き込み途中で壊れたページ (torn page) はスキップされ、その前後の読み取り可能なレコードは引き続き利用できます。`Truncated` は、続きが欠落しているレコードを示します。出力を完全なものとして扱う前に、パーサーの診断を確認してください。長さ 0 の入力はエラーになります。一度も書き込まれていない、すべて `FF` のログは、行がないのが正常です。
- このパーサーは、過去の MFT を再構築するためにトランザクションを **再生しません**。任意の非常駐ファイルの内容を復元したり、収集したデータを実行したりすることもありません。DAX の CRC 保護ページには対応していません。実際の証拠による検証は、主に 4 KiB のログ ページを対象にしています。

## Juntei で解析する { #parse-with-juntei }

```bash
# Single log, current paths from an adjacent $MFT when present
juntei parse-ntfs logfile -f '$LogFile' -o logfile.csv

# Explicit MFT from the SAME volume
juntei parse-ntfs logfile -f '$LogFile' -m '$MFT' -t jsonl -o logfile.jsonl

# Multiple collected logs; SourceFile distinguishes every input
juntei parse-ntfs logfile -d evidence -o collected-logs.csv

# Preserve the underlying payloads for low-level validation
juntei parse-ntfs logfile -f '$LogFile' --raw-data -t jsonl -o logfile-raw.jsonl

# Automatic per-computer output
juntei auto-parse -d evidence -o parsed
```

すべてのオプションについては、[コマンド リファレンス](../commands/filesystem.md#parse-ntfs-logfile) を参照してください。ディレクトリ検索では、`$LogFile`、`LogFile`、それらの `.bin` 形式、および `C_$LogFile` や `C_$LogFile.bin` のような名前を、大文字と小文字を区別せずに検出します。`-f` で 1 つのファイルを指定する場合、ファイル名は任意です。

MFT の自動ペアリングでは、エクスポート時に付いたボリュームのプレフィックスを考慮します。`C_$LogFile` には `C_$MFT` を使い、`D_$LogFile.bin` にはまず `D_$MFT.bin`、次に `D_$MFT` を試します。プレフィックス付きのログが、代わりにプレフィックスのない `$MFT` を使うことはありません。プレフィックスのない `LogFile` には、`MFT` または `$MFT` も使えます。エクスポートの命名規則が異なる場合は、`-f` と `-m` を併用して対応する MFT を明示的に指定してください。

出力は LSN ごとに 1 レコードで、更新、チェックポイント、不明なクライアントのレコードも含みます。JSON は整形済みオブジェクトの連続で、JSONL は 1 行に 1 オブジェクトです。CSV のフィールド名も同じで、配列や構造化フィールドは CSV のセル内にコンパクトな JSON として格納されます。不明なスカラー値は、CSV では空、JSON では `null` です。空の配列は、デコードできた項目がなかったことを意味するだけで、項目が存在しなかったことの証明ではありません。

一度にメモリに保持されるのは、1 つのログ全体とその解析済みレコードです。MFT のパスを解決すると、メモリ使用量と処理量が増えます。`--raw-data` を使うと出力サイズが大幅に増えることがあります。メモリが少ないマシンで `auto-parse` を実行する場合は、`-T` で同時に実行するパーサー プロセスの数を制限してください。

隣接する MFT を読み取れない場合、Juntei は警告を出し、パスなしでログをエクスポートします。この場合 `MFT-Source` は null のままです。パスの付与に失敗しても、読み取れた一次証拠が破棄されることはありません。対応する MFT が見つからない場合やあいまいな場合も警告が出され、概要の `Logs without a matching MFT` の件数に計上されます。これらは解析の失敗としては数えられません。

## 出力フィールド { #output-fields }

### レコードの識別、完全性、出所 { #record-identity-integrity-and-provenance }

| フィールド | 意味と解釈 |
|---|---|
| `SourceFile`, `FileOffset` | 入力パスと、このレコードのヘッダーを読み取ったバイト オフセット。バイトの検証に使います。 |
| `LSN` | レコードのログ シーケンス番号。大きな値になりますが、タイムスタンプではなく整数です。 |
| `PreviousLSN`, `UndoNextLSN` | 直前のレコードとロールバック用レコードへのリンク。0 はリンクなしを意味します。0 以外のリンクは、保持されているデータの外を指している場合があります。 |
| `TransactionID`, `TransactionFirstLSN` | トランザクション テーブルのスロットと、このトランザクションにリンクされた最も古い LSN。スロットだけでは一意になりません。 |
| `RecordType` | `ClientRecord` (更新)、`ClientRestart` (チェックポイント)、または `Other`。 |
| `ClientIndex`, `ClientSequence` | ログ クライアントの識別情報で、通常は NTFS です。ユーザー アカウントやプロセス ID ではありません。 |
| `Flags`, `SpansPages` | 生のレコード フラグと、クライアント データが別のページに続くかどうか。ページをまたぐのは正常です。 |
| `Truncated` | この LSN の続きが欠落していることをパーサーが検出した場合は True。ファイル全体の損傷をすべてまとめて示すものではありません。 |
| `ClusterSize`, `ClusterSizeSource` | ターゲット オフセットの計算に使うクラスターあたりのバイト数。ソースは `Caller`、`Checkpoint`、`Inferred` のいずれかです。実際の値がわかっている場合は `--cluster-size` で指定してください。 |
| `LogVersion` | 読み取り可能な最新のリスタート ページのバージョンで、通常は `1.1` または `2.0`。読み取り可能なリスタート ページが残っていない場合は null。 |
| `MFT-Source` | 現在のパスの付与に使った MFT (ある場合)。同じボリュームのものである必要があります。 |

`auto-parse` の JSON/JSONL 出力には、他のパーサーと同様に `Comp` と `Artifact` が追加されます。タスクの `.txt` ログには診断情報が記録され、マニフェストにはタスクが成功、失敗、スキップのどれだったかが記録されます。回復可能な損傷がある場合、タスクは成功となり、ログの `Parse problems` の件数が 0 以外になることがあります。

### 操作と対象 { #operations-and-target }

| フィールド | 意味と解釈 |
|---|---|
| `RedoOperation`, `UndoOperation` | NTFS の操作名。不明なコードの場合は 16 進数。redo は意図した更新を、undo はその逆の操作を表します。 |
| `TargetEntryNumber`, `TargetSequenceNumber` | ファイル レコードに対する操作の場合: 影響を受ける MFT レコード番号 (シーケンス番号は推測しません)。それ以外の場合: 解決されたオープン属性を所有するファイル参照。インラインのディレクトリ インデックスの更新では、対象はエントリが表す子ではなく、ディレクトリです。 |
| `TargetAttributeType`, `TargetAttributeName` | 操作が使用するオープン属性の数値の種類と名前。ファイル レコードに対する操作では、通常は `$MFT` の `$DATA` です。主な種類: 16 (`$STANDARD_INFORMATION`)、48 (`$FILE_NAME`)、128 (`$DATA`)、144 (`$INDEX_ROOT`)、160 (`$INDEX_ALLOCATION`)、176 (`$BITMAP`)。 |
| `TargetPath` | ターゲットの完全な参照がわかっている場合は現在の MFT パス、それ以外は不明な部分を明示したパス。過去のどの世代か不明なファイル レコード操作では空です。レコード番号だけで、そのレコードを現在使っているファイルに解決してはならないためです。 |
| `OpenAttributeEntryNumber`, `OpenAttributeSequenceNumber`, `OpenAttributePath` | 操作の書き込み先となるオープン属性を所有するファイルと、その現在の MFT パス。ファイル レコードに対する操作では、影響を受けるレコードとは別に `$MFT` の情報を保持します。 |
| `TargetAttribute` | ログのオープン属性テーブル内のオフセット。属性の種類や MFT 識別子とは異なります。 |
| `TargetInferred` | ターゲットの対応付けがログの別の部分から得られた場合は True。このフラグが false でも、null のターゲットは未解決のままです。 |
| `TargetVCN`, `Lcns` | ターゲット内の仮想クラスター番号と物理クラスター番号。時刻の判断ではなく、低レベルの検証に役立ちます。 |
| `RecordOffset`, `AttributeOffset` | 属性/エントリのオフセットと、その中での更新のオフセット。 |
| `ClusterBlockOffset`, `TargetBlockSize` | 512 バイト単位のオフセットとターゲットのサイズ。 |
| `OffsetInTarget` | 影響を受けるファイル レコードまたは非常駐ストリーム内で計算したバイト オフセット。クラスター サイズと MFT レコード サイズによって変わります。 |
| `RedoLength`, `UndoLength` | 宣言されたデータ長。ゼロ埋め操作では、その分のペイロード バイトを持たずに長さだけを宣言することがあります。 |
| `RedoBytesAvailable`, `UndoBytesAvailable` | 実際にデコードに使えるペイロード バイト数。宣言された長さや操作の意味と比較してください。 |

### 閲覧用のファイル メタデータ列 { #convenient-file-metadata-columns }

これらの列には、redo 側から優先的に選んだ DOS 以外のファイル名が 1 つ表示され、redo 側にない場合は undo 側の名前が使われます。どちらの側にもファイル名がない場合、タイムスタンプ更新のフィールドは redo 側のタイムスタンプを優先し、なければ undo 側を使います。ディレクトリ エントリの更新では、時刻、サイズ、フラグも直接表示され、undo より redo が優先されます。デコードされた `$DATA` 属性は、ファイル名がない場合でもサイズを表示します。デコードされたファイル レコードでは、名前のない `$DATA` のサイズが、古い可能性のあるファイル名側のサイズより優先されます。これらの列は閲覧を補助するためのものです。変更前後を完全に比較するには、各側の個別のフィールドを使ってください。

| フィールド | 意味と解釈 |
|---|---|
| `MetadataSide` | `Redo` または `Undo`。閲覧用のファイル名/タイムスタンプ列の値をどちらの側から取ったかを示します。 |
| `EntryNumber`, `SequenceNumber` | デコードされたファイル名/ファイル レコード/属性メタデータ、または `$STANDARD_INFORMATION` タイムスタンプの部分更新が表すファイル (わかる場合はシーケンス番号も)。子を特定しないディレクトリ エントリの更新や、生のサイズ/ランリストの更新では空です。影響を受けるレコードには `TargetEntryNumber` を使ってください。 |
| `Filename` | 優先して選ばれたデコード済みの名前。DOS エイリアスやハード リンクを含むすべての名前は、各側の配列に残ります。 |
| `ParentEntryNumber`, `ParentSequenceNumber`, `ParentPath` | 親の参照と現在の MFT パス。過去のパスを再構築したものではありません。 |
| `CreatedOn`, `ContentModifiedOn`, `RecordModifiedOn`, `LastAccessedOn` | UTC のメタデータ時刻 (100 ns 単位)。トランザクションのタイムスタンプではありません。欠落した時刻や無効な時刻は空/null のままです。 |
| `FileSize`, `FileAttributes` | 選択したメタデータから得たサイズと、Windows の数値フラグ。ディレクトリ エントリの値は古い場合があります。`$DATA` 属性やデコードされたファイル レコードからは、より直接的なサイズが得られます。 |
| `AttrType` | デコードされた属性レコードの数値の種類。デコードされたディレクトリ エントリのメタデータ更新では 48。操作の対象となるオープン属性とは別のものです。 |

### redo/undo の完全なメタデータとペイロード { #complete-redoundo-metadata-and-payloads }

| フィールド | 意味と解釈 |
|---|---|
| `RedoFileNames`, `UndoFileNames` | その側でデコードされたすべての `$FILE_NAME` の配列。追加された新しい名前と、削除された古い名前を区別して保持します。 |
| `RedoTimes`, `UndoTimes` | 各側で書き込まれた `$STANDARD_INFORMATION` のタイムスタンプ。部分更新では、変更されなかったタイムスタンプは推測せず、欠落したままにします。 |
| `RedoDecoded`, `UndoDecoded` | `Kind` で識別される、構造化されたファイル レコード、属性、インデックス エントリ、ディレクトリ エントリの情報。null は、未対応の操作またはバイト不足を意味する場合があります。 |
| `JournalWriteOffset`, `JournalWriteLength` | `$DATA:$J` に書き込む redo データのオフセットとバイト数。ほかでは失われた USN レコードを取り戻せる可能性のある場所を示します。再構築したジャーナルをエクスポートするものではありません。 |
| `Checkpoint` | チェックポイントのバージョン、開始 LSN、クラスター サイズ、およびオープン属性テーブル、属性名、ダーティ ページ テーブル、トランザクション テーブルの各ダンプの LSN/長さ。 |
| `OtherRecordType` | 認識できない本体、またはデコードできない本体の生のクライアント レコードの種類。 |
| `RedoData`, `UndoData`, `OtherData` | 16 進のペイロード。`--raw-data` を指定した場合のみ出力され、それ以外は null/空です。未対応の構造や損傷した構造を検証するために保存しておいてください。 |

各ファイル名オブジェクトには、ファイルと親の参照 (`Raw`、`EntryNumber`、`SequenceNumber`)、`Name`、`NameEscaped`、`Namespace`、現在の `ParentPath`、4 つのタイムスタンプ、`Size`、`AllocatedSize`、`Attr`、`ReparseValue` が含まれます。`NameEscaped` は、無効な UTF-16 がエスケープで表されていることを示します。リパース値は、リパース タグまたは拡張属性のサイズの場合があります。

タイムスタンプ オブジェクトは、`UTC` と整数の `Filetime` の両方を保持します。センチネル値や無効な値では、元の整数を保持したまま UTC 表現が null になることがあります。`RedoTimes` と `UndoTimes` には `Created`、`Modified`、`Changed`、`Accessed` が含まれ、欠落しているメンバーの値は null です。

デコードされた `FileRecord` オブジェクトには、番号、シーケンス番号、ハード リンク数、フラグ、ベース参照、ヘッダーしか残っていないかどうか、存在する属性が含まれます。デコードされた各属性は、種類、名前、常駐状態、フラグ、ID、サイズ、割り当てサイズを保持します。`$STANDARD_INFORMATION` には、さらに 4 つの時刻、属性、所有者 ID/セキュリティ ID、クォータ、USN が加わります。これらの ID は別途解決が必要で、ファイルを変更したユーザーの証明にはなりません。インデックス エントリには、フラグ、キーの長さ、およびファイル名 (ある場合) が含まれます。ディレクトリ エントリの更新では、名前自体が記録されていなくても、4 つの時刻、サイズ、属性、リパース値が保持されます。

## 調査ワークフロー { #investigation-workflow }

1. リスタート ページの欠落、torn page、切り詰められたレコードがないか、診断を確認します。
2. `RedoFileNames` と `UndoFileNames` の両方で、疑わしいファイル名または拡張子を検索します。
3. エントリ番号 **とシーケンス番号** を照合し、トランザクションの LSN チェーンと操作を調べます。
4. redo と undo のタイムスタンプを比較して変更を探します。通常のコピー、展開、復元でもタイムスタンプは変わることがあります。差異は調査の手がかりであり、それだけでタイムストンピングと判定できるものではありません。
5. [USN ジャーナル](usn-journal.md)、[$MFT](mft.md)、[$I30](i30.md) と照合します。実行や行為者の特定には、イベント ログ、[Prefetch](prefetch.md)、ユーザー アクティビティのアーティファクトを使います。

たとえば、どちらかの側に暗号化後のファイル名を持つレコードをすべて検索するには、次のようにします。

```bash
jq 'select(any(.RedoFileNames[]?, .UndoFileNames[]?;
  .Name | endswith(".encrypted"))) |
  {LSN, TransactionID, TransactionFirstLSN, RedoOperation, UndoOperation,
   RedoFileNames, UndoFileNames}' logfile.jsonl
```

これはファイル名の検索であり、ランサムウェアを完全に検知するものではありません。ジャーナルのペイロードを調べるには、`--raw-data` を付けてエクスポートし、`JournalWriteOffset` が null 以外のレコードを選択します。`RedoData` の 16 進データは、そのオフセットに書き込まれたバイトを表します。埋め込まれた USN レコードの解析と重複排除は別の手順です。Juntei は現時点では、これらを `parse-ntfs usn-journal` の出力と統合しません。

## さらに詳しい情報 { #further-details }

- [ys-ntfs-parser の logfile crate](https://github.com/Yamato-Security/ys-ntfs-parser/tree/main/logfile): 対応している構造、検証用コーパス、既知の制限事項。
- [Sootmark ntfslog](https://github.com/Sootmark/ntfslog): アップストリームの Rust 実装。
- [libfsntfs の NTFS 形式ドキュメント](https://github.com/libyal/libfsntfs/tree/main/documentation): ログ ページ、フィックスアップ、メタデータ構造。
- [dfir_ntfs](https://github.com/msuhanov/dfir_ntfs): 独立した NTFS 解析の研究と実装。
- [Joakim Schicht の LogFileParser](https://github.com/jschicht/LogFileParser): トランザクション ログの詳細な分析。
- [Stroz Friedberg の ntfs-linker](https://github.com/strozfriedberg/ntfs-linker): NTFS の各ソースを照合してファイル履歴を作成します。
- [DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum): 実際の Windows NTFS サンプル。
- [Velocidex go-ntfs](https://github.com/Velocidex/go-ntfs): NTFS の実装と公開テスト ボリューム。
