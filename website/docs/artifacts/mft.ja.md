# マスター ファイル テーブル (`$MFT`) { #master-file-table-mft }

## MFT とは { #what-the-mft-is }

NTFS は、すべてのファイルとディレクトリをマスター ファイル テーブル内のレコードで表します。レコードには、名前、親の参照、タイムスタンプ、サイズ、フラグ、セキュリティ識別子、再解析情報、データ ストリームのメタデータなどの属性が含まれます。小さなファイルの内容や代替データ ストリームは **常駐 (resident)** になることがあります。つまり、そのバイト列が MFT レコード自体の中に格納されます。

MFT はボリューム全体の割り当て済みレコードと削除済みレコードを対象とするため、調査の基礎になります。通常のディレクトリ参照では表示されなくなったファイルでも、そのファイルが存在したこと、どこにリンクされていたか、削除されたかどうか、メタデータがどのように変化したかを示せます。

<span class="evidence-strength">この証拠から判断できること:</span> 表示されたメタデータを持つ NTFS ファイルレコードが収集時点で存在した、または未割り当てレコード内に残っていました。MFT 単独では、実行やユーザーの意図を証明できません。

## 保存場所と収集 { #location-and-collection }

```text
C:\$MFT
```

`$MFT` は保護された NTFS メタデータです。NTFS に RAW アクセスできるフォレンジック取得ツールやトリアージ ツールで収集してください。通常のユーザー モードのコピーでは、普通は読み取れません。可能であれば、`$J`、`$LogFile`、ボリュームのメタデータもあわせて収集します。

## 分析時の注意点 { #analyst-cautions }

- 削除されたレコードは、一部が上書きされていたり、レコード番号が再利用されていたりすることがあります。
- `SN` は同じエントリ番号の世代を区別します。エントリ番号 **と** シーケンス番号の両方を照合してください。
- `$STANDARD_INFORMATION` (`0x10`) と `$FILE_NAME` (`0x30`) のタイムスタンプは、更新のされ方が異なります。どちらも改ざんできないわけではありません。
- `SI<FN`、`uSecZeros`、`Copied` は手がかりであり、タイムストンピングを自動的に判定するものではありません。
- ハード リンクがあると、1 つのファイル レコードに複数の `$FILE_NAME` 属性とパスができます。
- NTFS は、複数の名前 (DOS 8.3 形式を含む)、代替データ ストリーム、拡張レコードを保存できます。
- アクセス時刻の更新は、無効になっていたり、遅れたり、まとめて行われたりすることがあります。
- フル パスは親レコードをたどって再構築します。`[Orphaned]`、`[Unknown]`、`PathUnknown` は、親階層の欠落、再利用、破損を示すもので、実際のディレクトリ名ではありません。
- FILE レコードの **スラック** (使用中のサイズより後ろのバイト) には、以前に保持していた名前が残ることがあります。具体的には、インデックスがインデックス アロケーションに移った小さなディレクトリのインデックス エントリ (その多くは移動先でまだ使用中です)、以前の名前、再利用されたレコードの以前の使用者です。復元された名前には `$STANDARD_INFORMATION` がなく、名前のエントリ ヘッダーが上書きされていることもあります。レコードの使用中サイズや属性からスラックの開始位置がわからない場合は、そのレコードからは何も復元せず、その行の `ParseErrors` に `slack not read` とその理由を記録します。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-ntfs mft <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find $MFT files
  -f, --file <FILE>      Parse one $MFT

Filtering:
  -r, --ranges <RANGES>  Parse selected entry numbers (example: 0-15,30)

Output:
  -o, --output <PATH>                   Save records
  -t, --output-type <TYPE>              csv, ys-ntfs-parser-csv, json, jsonl
  -e, --extract-resident-streams <DIR>  Extract resident $DATA streams

CSV Output:
  -a, --all-times      Include every $FILE_NAME time
  -s, --short-names    Include DOS 8.3-name rows
      --cutoff <DATE>  Keep recent SI-created or SI-modified records

Records:
  -x, --recover-slack  Recover file names from FILE record slack

Resident Data:
  -i, --include-resident-data      Put resident $DATA in the CSV
  -E, --resident-extensions <EXT>  Only these extensions (ex: ps1,bat,vbs,js)
  -M, --resident-max-size <BYTES>  Only data up to this size

Inspection:
  -D, --dump-entry <ENTRY>           Show one entry in full detail
  -L, --list-directory <ENTRY|PATH>  List a directory's contents
```

```bash
juntei parse-ntfs mft -f '$MFT' -o mft.csv
juntei parse-ntfs mft -f '$MFT' --cutoff '2026-10-20T00:00:00Z' -a -o recent.csv
juntei parse-ntfs mft -f '$MFT' -t jsonl -r 32000-32100 | jq .
juntei parse-ntfs mft -f '$MFT' -x -o mft-with-slack.csv
juntei parse-ntfs mft -f '$MFT' -i -E ps1,bat,vbs,js -o scripts.csv
juntei parse-ntfs mft -f '$MFT' -D 0x270-5
juntei parse-ntfs mft -f '$MFT' -L '\Users\alice\Downloads'
```

`-e` で抽出した常駐ストリームは絶対に実行しないでください。Juntei が `.dontrun` という名前を付けるのはそのためです。`-i` で出力される常駐データの列も同じバイト列なので、信頼できない内容として扱ってください。

`-D` は 1 つのエントリを表示します。ヘッダー、すべての属性 (データ ランを含む)、`-t json -x` と同じ形式のスラック内の名前、続いてレコードのバイト列です。`-L` は、ディレクトリ内の使用中と削除済みのすべての名前を、エントリ番号とシーケンス番号、種類、サイズ、更新時刻とともに一覧表示します。ディレクトリはエントリ (`30`、`0x1E`、`30-1`) またはパス (`\Windows\System32`、`C:/Windows`。大文字と小文字は区別しません) で指定します。

## CSV 出力フィールド { #csv-output-fields }

| フィールド | 解釈 |
|---|---|
| `EntryNum` (Entry Number) | MFT レコード番号。レコード番号は再利用されるため、`SN` と組み合わせてください。 |
| `SN` (Sequence Number) | NTFS の参照で使われる世代カウンター。不一致から、古くなった関係や削除済みの関係がわかることがあります。 |
| `InUse` | 収集時点の割り当てフラグ。`false` はレコードが空き (削除済み) であることを意味し、すべてのバイトが無傷であることを意味するわけではありません。 |
| `ParentEntryNum` (ParentEntryNumber), `ParentSN` (Parent Sequence Number) | `$FILE_NAME` にある親ディレクトリの参照。両方の値を検証してください。 |
| `ParentPath` | 再構築した親パス。不明や孤立を示すマーカーは、親階層を解決できなかったことを示します。 |
| `File` (Filename) | この行の `$FILE_NAME` またはストリームから得た名前。1 つのレコードが複数の行になることがあります。 |
| `Ext` (Extension) | 名前から取り出した参考用の拡張子。ファイル形式を確実に判定したものではありません。 |
| `Size` (File Size) | 行またはストリームに関連付けられた論理サイズ。スパースや圧縮の場合、割り当てサイズとは異なることがあります。 |
| `RefCnt` (Reference Count) | NTFS のハード リンク参照カウント。残っている名前の数との比較は慎重に行ってください。 |
| `ReparseTarget` | ジャンクションやシンボリック リンクなど、対応している再解析ポイントのデコード済みのターゲット。パスがリダイレクトされることがあります。 |
| `Dir` (Directory) | レコードにディレクトリ フラグがあるかどうか。 |
| `HasADS` (Has Alternate Data Streams) | レコードに名前付きの代替データ ストリームが含まれます。それだけで悪意があるとは言えません。 |
| `IsADS` (Is Alternate Data Stream) | この行は、名前のないファイル データではなく、名前付きの代替データ ストリームを表します。 |
| `SI<FN` (Standard Information Before File Name) | SI の作成時刻が、それと異なる FN の作成時刻より前です。コピーやタイムストンピングと、正当な原因の両方を調べてください。 |
| `uSecZeros` (Microsecond Zeros) | SI の作成時刻または更新時刻が、ちょうどミリ秒の境界にあります。タイムストンピングを示す弱いヒューリスティックにすぎません。 |
| `Copied` | 更新時刻が作成時刻より前です。ファイルのコピーと一致することが多く、攻撃者の行動の証拠ではありません。 |
| `SI-Flags` (Standard Information Flags) | `$STANDARD_INFORMATION` のファイル属性・フラグ。隠しフラグやシステム フラグは、調査の手がかりになることがあります。 |
| `Type` (Name Type) | `$FILE_NAME` の名前空間 (Win32、DOS、POSIX、またはその組み合わせ)。名前の二重計上を避けるために使います。 |
| `DataModified (SI)`, `Accessed (SI)`, `MetadataChanged (SI)`, `Created (SI)` | SI の時刻。タイムラインでよく使われるフィールドですが、ユーザー モードのツールでいくつかを変更できます。 |
| `DataModified (FN)`, `Accessed (FN)`, `MetadataChanged (FN)`, `Created (FN)` | FN の時刻。更新のされ方が異なり、一般に通常の API では変更しにくいものの、変更できないわけではありません。 |
| `USN` (Update Sequence Number) | レコードの SI 属性に関連付けられた最後の USN。その USN が残っていれば、`$J` を調べる手がかりになります。 |
| `LogfileSN` (Logfile Sequence Number) | FILE レコード ヘッダーにある NTFS `$LogFile` のシーケンス番号。低レベルのトランザクション分析に役立ちます。 |
| `SID` (Security ID) | NTFS `$Secure` へのインデックス。それ自体は Windows の SID ではありません。ファイルの所有者と ACL を知るには、[`parse-ntfs secure-sds`](secure-sds.md) の `SecurityID` と結合してください。 |
| `ObjectID-FileDroid` | 存在する場合のオブジェクト ID (分散リンク トラッキングの識別子)。LNK やジャンプ リストの Droid と関連付けます。 |
| `LoggedUtilStream` | 対応している場合は、デコードした `$LOGGED_UTILITY_STREAM` の内容。見慣れない値は確認してください。 |
| `ZoneID-Contents` | 常駐している `Zone.Identifier` の内容 (ZoneId やダウンロード URL など)。存在しない、削除されている、または非常駐の場合があります。 |
| `SourceFile` | 入力の `$MFT`。複数のホストやボリュームを結合する場合に欠かせません。 |
| `ResidentDataBase64`, `ResidentDataHex`, `ResidentDataASCII` | `-i` 指定時: 行の常駐 `$DATA` (ファイル本体または代替データ ストリーム) の内容。Base64、バイト列 (`41-42`)、および印刷可能な ASCII の場合はテキスト。データが非常駐の場合や、`-E`/`-M` で除外された場合は空です。 |
| `ParseErrors` | この行に影響する破損や、未対応の関係。フィルタリングの際もこの列は絶対に削除しないでください。 |
| `FromSlack` | `-x` 指定時: FILE レコードのスラックから復元した名前では `True`。その `EntryNum` と `SN` は名前が指していたファイルのもの (エントリ ヘッダーが上書きされていた場合は空) で、復元したタイムスタンプは `(FN)` 列に入り、`InUse` は `False` です。 |
| `SlackRecord`, `SlackOffset` | `-x` 指定時: 名前が残っていたスラックを持つ FILE レコード (内部に書かれたレコード番号ではなく `$MFT` 内の位置で示します。拡張レコードの場合は、その名前が基本レコードとともに一覧表示されていても、拡張レコード自身の位置です) と、`$MFT` 内での名前のバイト オフセット。スラック行の `ParseErrors` はそのレコードの問題 (`fixup values do not match` など) で、復元したバイト列が影響を受けている可能性があります。 |
| `CopyOfEntryInUse` | `-x` 指定時: 使用中のファイルが、同じディレクトリでまだこの名前を持っています (参照が残っている場合は、同じファイルであることも示します)。注目すべきなのは、使用中のどのファイルも持っていない名前です。削除された名前、名前変更前の名前、または再利用されたレコードの以前の使用者の名前です。 |

タイムスタンプ列は MACB の順序 (Modified、Accessed、Changed、Birth = 作成) に従います: `DataModified` SI/FN、`Accessed` SI/FN、`MetadataChanged` SI/FN、最後に `Created` SI/FN。

`(SI)` は `$STANDARD_INFORMATION`、`(FN)` は `$FILE_NAME` を意味します。完全なレコードでは、これらが各時刻の通常の出所です。SI 属性がない通常のファイル名行では、既存の代替処理により、FN の作成時刻が `Created (FN)` に入り、FN の変更・レコード変更・アクセス時刻が、それぞれ `DataModified (SI)`、`MetadataChanged (SI)`、`Accessed (SI)` に入ります。復元されたスラック行では、4 種類すべての時刻が `(FN)` 列に入り、SI 列は空です。通常行の代替値は、**独立した SI の証拠ではありません**。時刻の出所を判断する際は、元の JSON 属性とスラックの出所情報を確認してください。

`-t ys-ntfs-parser-csv` (旧名の `ys-mft-parser-csv` も引き続き使用できます) は、メンテナンスされているパーサーのエントリ単位のスキーマを使います。上記の読みやすい列名は、既定の `-t csv` 出力 (`auto-parse` の `MFT.csv` を含む) に適用されます。JSON/JSONL はすべての属性 (常駐 `$DATA` を 16 進数で含む) と `FullPath` を保持します。調査用のフラットな CSV では省かれる低レベルの構造が必要な場合に使ってください。`-x` 指定時は、各 JSON エントリに `SlackFileNames` も含まれます。

## 調査戦略 { #investigation-strategy }

1. 時間範囲で絞り込みますが、削除済みのレコードと両方のタイムスタンプ セットは残しておきます。
2. フル パス、疑わしい二重拡張子、ADS、ステージング用ディレクトリ、既知のハッシュや名前を検索します。`-x` を使う場合は、使用中のどのファイルも持っていないスラックの名前 (`CopyOfEntryInUse` が `False`) も含めます。`-i -E ps1,bat,vbs,js` を使うと、小さなスクリプトを CSV から直接読めます。
3. エントリ番号とシーケンス番号、`USN` を手がかりに USN ジャーナルを調べます。
4. Prefetch、LNK、ジャンプ リストにある MFT 参照を対象のレコードと比較します。
5. 削除を、Defender の隔離や USN の `FILE_DELETE`・名前変更の記録と関連付けます。

## さらに詳しい情報 { #further-details }

- [Microsoft: マスター ファイル テーブル](https://learn.microsoft.com/en-us/windows/win32/fileio/master-file-table)
- [Microsoft Open Specifications: NTFS](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-ntfs/)
- [ys-ntfs-parser の mft クレート](https://github.com/Yamato-Security/ys-ntfs-parser/tree/main/mft)
- [Omer Ben-Amram の mft パーサー](https://github.com/omerbenamram/mft)
- [libfsntfs のフォーマット ドキュメント](https://github.com/libyal/libfsntfs/tree/main/documentation)
