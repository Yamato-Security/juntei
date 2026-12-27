# サムネイルキャッシュ { #thumbnail-cache }

## サムネイルキャッシュに記録される情報 { #what-the-thumbnail-cache-records }

エクスプローラーは、画像、動画、ドキュメント、フォルダーなどのファイルについて表示したサムネイルを、再び作成しなくて済むように、各ユーザーのプロファイル内のキャッシュに保存します。「開く」ダイアログや「名前を付けて保存」ダイアログなど、シェルにサムネイルを要求するほかのプログラムも同じキャッシュを使用します。各サムネイルは、Windows が作成した画像 (BMP、JPEG、PNG) のまま、64 ビットのキャッシュ ID の下に保存されます。Windows Search は、インデックスを作成するすべてのファイルについて同じ ID (`System.ThumbnailCacheId`) を保存するため、この ID によってサムネイルをそのファイルのパスと結び付けられます。

サムネイルは、ファイルが削除または移動されたり、ファイルがあったドライブが取り外されたりした後も、キャッシュが消去される (たとえばディスク クリーンアップの *縮小表示* オプションで) か、Windows がキャッシュを再構築するまで残ります。サムネイルは、作成された時点でファイルがどのような見た目だったかを示します。

| Windows | 形式バージョン | キャッシュ ファイル |
|---|---|---|
| Windows Vista | 20 | `thumbcache_32.db`、`_96`、`_256`、`_1024`、`_sr` |
| Windows 7 | 21 | Windows Vista と同じ |
| Windows 8 | 30 | `thumbcache_16.db`、`_32`、`_48`、`_96`、`_256`、`_1024`、`_sr`、`_wide`、`_exif` |
| Windows 8.1 | 31 | Windows 8 のファイルに `_1600` と `_wide_alternate` を追加 |
| Windows 10 と 11 | 32 | `thumbcache_16.db`、`_32`、`_48`、`_96`、`_256`、`_768`、`_1280`、`_1920`、`_2560`、`_sr`、`_wide`、`_exif`、`_wide_alternate`、`_custom_stream` |

数字は、そのファイルにあるサムネイルの最大サイズです。サムネイルの長辺は、最大でその数のピクセルです。`sr`、`wide`、`exif`、`wide_alternate`、`custom_stream` に何が保存されるかは、Microsoft は文書化していません。どのバージョンにも、インデックスである `thumbcache_idx.db` があり、キャッシュ ID ごとに、各キャッシュ ファイル内のエントリのオフセットを示します。Windows Vista のインデックスには、各サムネイルの作成元のファイルの最終更新日時も保存されています。同じフォルダーにある `iconcache_*.db` ファイルはサムネイルではなくアイコンを保存するもので、Juntei は読み取りません。

<span class="evidence-strength">この証拠から判断できること:</span> ユーザーとして実行されていたプログラム (通常はエクスプローラー) が、その時点でこの内容を持っていたファイルまたはフォルダーのサムネイルを要求したと判断できます。それがいつだったかも、ほとんどのエントリではファイルがどこにあったかも、キャッシュには記録されません。パスは Windows Search のインデックスからわかることがあります。

## 保存場所と収集 { #locations-and-collection }

```text
%LOCALAPPDATA%\Microsoft\Windows\Explorer\thumbcache_*.db       the cache files
%LOCALAPPDATA%\Microsoft\Windows\Explorer\thumbcache_idx.db     the index
```

すべてのプロファイルの `Explorer` フォルダー全体を、ボリューム シャドウ コピーからも収集してください。古いコピーには、現在のファイルにはもうないサムネイルが残っていることがあります。サムネイルをパスと結び付けるために、Windows Search のインデックス (`Windows.edb`、Windows 11 22H2 以降では `Windows.db`) も一緒に収集してください。ユーザーがサインインしている間、エクスプローラーはこれらのファイルに書き込みます。

## 分析時の注意点 { #analyst-cautions }

- キャッシュには時刻がありません。時刻があるのは Windows Vista のインデックスだけで、元のファイルの最終更新日時 (`FileModified`) です。これは、サムネイルが作成された日時でも表示された日時でもありません。キャッシュ ファイルがいつ変更されたかは、それらの `$MFT` と USN ジャーナルのレコードからわかります。
- キャッシュ ID は、画像ではなくファイルを識別します。Windows は、1 つのファイルのすべてのサムネイル (サイズごとに 1 つ) に同じ ID を付けます。画像のハッシュではありません。Windows Search はインデックスを作成したファイルについてこの ID を保存するため、一度もインデックスが作成されなかったファイルのサムネイルは、この方法ではパスと結び付けられません。
- `Identifier` は通常、キャッシュ ID を、先頭のゼロを除いた小文字の 16 進数で表したものです。一部の項目では、Windows は別のものを書き込みます。ドライブ (`C:\`)、シェル フォルダーのクラス識別子 (`::{645FF040-5081-101B-9F08-00AA002F954E}` はごみ箱)、または、ボリュームのラベル、シリアル番号、ファイルの NTFS ファイル参照番号を 16 進数で表して `?` で区切ったもの (`?180b1e67?1000000006353` は、ラベルがなくシリアル番号が 180B-1E67 のボリュームにある、シーケンス番号 1 の MFT エントリ 0x6353) です。Yogesh Khatri は、Windows 8 以降では、リムーバブル ドライブやネットワーク共有上のファイルと一部の削除されたファイルについて、ファイル名や UNC パスが書き込まれることもあると明らかにしました。これらの識別子は、Windows Search に何も残っていなくても手がかりになります。
- `HeaderChecksum` と `DataChecksum` は、Windows が書き込んだ CRC-64 チェックサムです。`invalid` は、Windows が書き込んだ後にエントリが破損したか変更されたことを意味します。1,024 バイトを超えるデータでは、Windows のチェックサムが対象にするのは最初の 1,024 バイトと、その後の 400 バイトごとの 4 バイトだけなので、`valid` でもすべてのバイトが変更されていないとは言い切れません。`SHA256` は画像全体を対象にしています。
- `Width` と `Height` は画像自体から得た値です。Windows 8 以降の `StoredWidth` と `StoredHeight` は、エントリのヘッダーに書かれている値です。テストした、Windows が書き込んだすべてのキャッシュで、両者は同じでした。
- `InIndex` は、インデックスがそのエントリを指していない場合に `false` になります。たとえば、ファイル内に残ったサムネイルの古いコピーや、キャッシュ ファイルとは異なる時点でコピーされたインデックスの場合です。`Cache` のない行は、キャッシュのエントリが読み取られなかったインデックス エントリです。キャッシュ ファイルが収集されていないか、キャッシュ ファイルにそのサムネイルがもう残っていません。
- カービングしたエントリ (`Carved` が `true`) は、キャッシュ ファイルの空き領域や破損箇所の後で見つかったもので、Windows がもう使っていないサムネイルです。テストした、Windows が書き込んだキャッシュには 1 つもありませんでした。
- Windows 8.1 以降が書き込む `IndexFlags` の値には、多くの場合、元の画像のサイズが含まれています (900 × 600 の画像なら `0x0000000000384258`) が、確実ではありません。Juntei は書かれたとおりに表示します。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-file thumbcache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find thumbcache_*.db files
  -f, --file <FILE>      Parse one cache file (with the thumbcache_idx.db beside it) or an index

Output:
  -o, --output <FILE>       Save one record per entry
  -t, --output-type <TYPE>  csv, json, or jsonl
  -x, --extract <DIR>       Save each cached image, a folder per cache file
  -C, --clobber             Overwrite existing output and images
```

```bash
juntei parse-file thumbcache -d evidence/ -o thumbcache.csv --extract thumbnails/
juntei parse-file thumbcache -f Explorer/thumbcache_256.db -t jsonl
juntei parse-file thumbcache -d evidence/ -t jsonl | jq 'select((.Identifier // "") | test("[?:]"))'
```

既定のファイル形式は CSV です。`-t csv`、`-t json`、`-t jsonl` を指定して `-o` を指定しない場合、レコードは標準出力に書き込まれます。どちらも指定しない場合は、概要だけが表示されます。概要には、読み取ったキャッシュ ファイルとインデックス、画像データのあるエントリとカービングしたエントリ、キャッシュのエントリがないインデックス エントリ、チェックサムが一致しないエントリ、ユーザーごとのエントリが表示されます。`-C` を指定しても、入力ファイルの上に出力が書き込まれることはありません。

`-d` を指定すると、Juntei は `thumbcache_*.db` という名前のファイルをフォルダーごとに読み取り、各フォルダーのキャッシュ ファイルをそのフォルダーの `thumbcache_idx.db` と照合します。サムネイルキャッシュの名前を持っていても実際にはサムネイルキャッシュではないファイルは、概要で件数に数えたうえでスキップします。`-f` を指定すると、Juntei は名前に関係なくそのファイルを読み取ります。キャッシュ ファイルは、隣に `thumbcache_idx.db` があれば、それと一緒に読み取ります。

破損があっても処理は止まりません。Juntei は最初のエントリから順にエントリをたどります。たどれないエントリがあると、ファイルの残りの部分からヘッダーのチェックサムが一致するエントリを探し、空き領域も同じ方法で探します。途中で切れているエントリ、ファイルにあるより多くのバイト数を示しているエントリ、識別子や画像がエントリの末尾を越えるエントリは、読み取れた部分を残し、`Problems` に何が問題だったかを示します。4 GiB を超えるキャッシュ ファイル、64 MiB を超えるインデックス、Windows 8 のプレリリース版のキャッシュ (バージョン 26 と 28) は読み取りません。

### 画像 { #images }

`--extract` は、画像データのあるキャッシュ ファイルごとに `<DIR>/<user>/<cache file>/` というフォルダーを作成します。パスにユーザーが含まれない場合は `<DIR>/<cache file>/` です。キャッシュ ファイルとそのボリューム シャドウ コピー内のコピーのように、2 つのキャッシュ ファイルのフォルダーが重なる場合は、2 つ目のフォルダーに番号が付きます (`thumbcache_256.db_2`)。各画像は Windows が保存したとおりの形式で保存され、キャッシュ ファイルの名前と `EntryIndex` から `thumbcache_256.db_0007.jpg` のように名前が付きます。拡張子は種類に応じて `.bmp`、`.jpg`、`.png` のいずれかで、Juntei が認識できる画像ではないデータの場合は `.bin` です。データのないエントリは何も保存しません。既存の画像は `-C` なしでは置き換えられず、そのエントリの `Problems` にその旨が記録されます。キャッシュ ファイル自体は、`-C` を指定しても置き換えられることはありません。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `SourceFile` | キャッシュ ファイル。キャッシュのエントリがないインデックス エントリの場合は `thumbcache_idx.db` です。入力ディレクトリからの相対パスです (`-f` の場合はファイル名)。 |
| `User` | ファイルがあるプロファイル フォルダーのユーザー (パスから判断)。 |
| `Cache` | エントリがあるキャッシュ (ファイル ヘッダーから判断)。`16` から `2560`、`sr`、`wide`、`exif`、`wide_alternate`、`custom_stream` のいずれかです (そのバージョンで名前のない種類の場合は `type 14`)。インデックス エントリの場合は空です。 |
| `EntryIndex` | ファイル内でのエントリの番号。ファイル内の順序で 0 から数え、画像の名前に含まれる番号と同じです。 |
| `CacheID` | キャッシュ ID (16 桁の 16 進数)。[サムネイルをファイルと結び付ける](#link-a-thumbnail-to-its-file)を参照してください。 |
| `Identifier` | エントリの識別子の文字列。上記の注意点を参照してください。 |
| `ImageType` | データのシグネチャから判断した `BMP`、`JPEG`、`PNG`、または `unknown`。エントリにデータがない場合は空です。 |
| `Width`、`Height` | 画像のヘッダーから得た、画像のサイズ (ピクセル単位)。 |
| `DataSize` | エントリのヘッダーに書かれている、画像データのサイズ (バイト単位)。サムネイルのないエントリでは 0 です。 |
| `SHA256` | 画像データの SHA-256。 |
| `ImageFile` | `--extract` 指定時: 保存した画像。 |
| `FileModified` | Windows Vista: サムネイルの作成元のファイルの最終更新日時 (インデックスから取得、UTC)。 |
| `InIndex` | インデックスがこのエントリを指している場合は `true`、指していない場合は `false`。同じバージョンのインデックスをキャッシュ ファイルの隣で読み取らなかった場合は空です。 |
| `IndexCaches` | インデックスがそのキャッシュ ID について示すキャッシュ。`; ` で区切ります。 |
| `IndexFlags` | キャッシュ ID のインデックス エントリのフラグ (書かれたままの 16 進数)。 |
| `HeaderChecksum`、`DataChecksum` | `valid` または `invalid`。エントリの CRC-64 チェックサムが一致するかどうかです。データを読み取れなかった場合、`DataChecksum` は空です。 |
| `Extension` | Windows Vista: エントリに保存されているファイルの拡張子。 |
| `StoredWidth`、`StoredHeight` | Windows 8 以降: エントリのヘッダーに書かれているサムネイルのサイズ。 |
| `FormatVersion`、`WrittenBy` | 形式バージョンと、それを書き込む Windows のバージョン。`Windows Vista`、`Windows 7`、`Windows 8`、`Windows 8.1`、`Windows 10 or 11` のいずれかです。 |
| `Offset` | キャッシュ ファイル内でエントリが始まる位置。インデックス エントリの場合はインデックス内の位置です。 |
| `Carved` | 空き領域や破損箇所の後で見つかったエントリの場合は `true`。 |
| `Problems` | 破損: 途中で切れているエントリ、エントリの末尾を越える識別子や画像、エントリとしてあり得ないサイズ、保存できなかった画像、キャッシュ ファイルの中でそのキャッシュ ID のエントリがないオフセットを指すインデックス エントリ。省略しないでください。 |

JSON と JSONL のフィールドは同じで、数値と真偽値には型が付き、エントリにない値は `null`、`IndexCaches` と `Problems` はリストになります。最後のエントリの後にあるデータや、ヘッダーに書かれた件数より実際のエントリが少ないインデックスなど、どのエントリにも属さない破損は、実行時のメッセージで報告されます。

## サムネイルをファイルと結び付ける { #link-a-thumbnail-to-its-file }

Windows Search のインデックスは、各項目のプロパティの中に `System_ThumbnailCacheId` を保持しています。CSV 出力では `OtherProperties` に、JSON と JSONL では `Properties` に含まれます。`parse-ese windows-search` (`Windows.edb`) と `parse-sqlite windows-search` (Windows 11 22H2 以降の `Windows.db`) は、どちらもこれを 10 進数で表示します。16 桁の 16 進数で表すと、`CacheID` になります。次のスクリプトは、サムネイルのあるインデックス済みの各項目のパスを、そのサムネイルを保持するキャッシュとともに出力します。

```bash
juntei parse-file thumbcache -d evidence/ -t jsonl > thumbcache.jsonl
juntei parse-ese windows-search -d evidence/ -t jsonl > search.jsonl
python3 link-thumbnails.py thumbcache.jsonl search.jsonl
```

```python
import json, sys

thumbs = {}
for line in open(sys.argv[1], encoding="utf-8"):
    row = json.loads(line)
    thumbs.setdefault(row["CacheID"], []).append(row)

for line in open(sys.argv[2], encoding="utf-8"):
    item = json.loads(line)
    for prop in item.get("Properties") or []:
        if prop["Name"] == "System_ThumbnailCacheId" and isinstance(prop["Value"], int):
            cache_id = f"{prop['Value']:016X}"
            for row in thumbs.get(cache_id, []):
                print(item["ItemPath"], cache_id, row["Cache"], row["SourceFile"], sep="\t")
```

キャッシュ ID がインデックスにないサムネイルも、ボリューム シャドウ コピーにあるインデックスの古いコピーや、`Identifier`、または目視によって照合できることがあります。

## タイムラインでの扱い { #timeline-behavior }

`auto-parse` は、エントリを `FileExistence/Thumbcache.csv` (または `.json`/`.jsonl`) に保存し、統合された `-j` タイムラインに追加します。画像は保存しません。画像が必要な場合は、収集したフォルダーに対して `parse-file thumbcache --extract` を実行してください。ディスク イメージからは、キャッシュ ファイルとインデックスがコピーされます。`-Z` を指定すると、Windows Vista の `FileModified` の時刻はそのオフセットで表示されます。

`super-timeline` は、Windows Vista の各 `FileModified` の時刻から `Thumbnail source file last modified (Windows Vista thumbnail index)` というイベントを 1 つ作り、キャッシュ ID、キャッシュ、画像の詳細を含めます。サムネイルを保持するキャッシュごとに行が 1 つあるため、同じ時刻のイベントがキャッシュの数だけできます。Windows 7 以降のキャッシュには時刻がないため、`super-timeline` はそこからイベントを作りません。

## 調査戦略 { #investigation-strategy }

1. `--extract` で画像を保存し、目を通します。画像、ドキュメント、フォルダーのプレビュー、動画のフレームから、その後削除された内容がわかることがあります。
2. 上記のとおり、Windows Search のインデックスを使ってキャッシュ ID をパスと結び付けます。結び付かないエントリの `Identifier` を確認します。ドライブ、ボリューム、リムーバブル メディア、ネットワーク パスは、コンピューター自身のディスク以外にあるファイルを示します。
3. `SHA256` の値を、ユーザー間、コンピューター間、ほかの場所で見つかった画像との間で比較します。2 つのプロファイルに同一のサムネイルがあれば、両方のユーザーが同じ画像を見たことがうかがえます。
4. キャッシュ ファイルの `$MFT` の日時と USN ジャーナルのレコード、およびボリューム シャドウ コピー内のそれらのコピーを使って、サムネイルが書き込まれた時期を絞り込みます。

## テストしたバージョン { #tested-versions }

テストには、DFIR Artifact Museum が公開している Windows 11 のキャッシュと同じコンピューターの Windows Search のデータベース (キャッシュ ID による結び付きが 7 件)、ラボの VM で Windows 11 バージョン 26H2 (ビルド 26300) がテスト用に作成した画像について書き込んだキャッシュ (Windows がサムネイル API と Windows Search のプロパティを通じて報告したキャッシュ ID を含む)、破損したファイルを含む、すべての形式バージョンの合成キャッシュを使用しています。fox-it の dissect.thumbcache にあるテスト用の Windows Vista、7、8.1、10、11 のキャッシュ、Greendale specimens の Windows 7 のキャッシュ、DFIR Artifact Museum の Windows 10 のキャッシュも読み取って比較しましたが、これらはテストには含まれていません。Windows 8 が書き込んだキャッシュ (バージョン 30) は入手できなかったため、このバージョンは公開されているレイアウトに従っています。[パーサーの検証](../resources/validation.md#thumbnail-caches)を参照してください。

## さらに詳しい情報 { #further-details }

- [Windows Search のインデックス](windows-search.md): サムネイルが属するファイルのパス
- [ごみ箱](recycle-bin.md)、[$MFT](mft.md)、[USN ジャーナル](usn-journal.md): それらのファイルがまだ存在するかどうか
- [libwtcdb: Windows Explorer thumbnail cache database format](https://github.com/libyal/libwtcdb/blob/main/documentation/Windows%20Explorer%20Thumbnail%20Cache%20database%20format.asciidoc)
- [Thumbcache Viewer](https://github.com/thumbcacheviewer/thumbcacheviewer)
- [dissect.thumbcache](https://github.com/fox-it/dissect.thumbcache)
- [Velociraptor のアーティファクト エクスチェンジ: Windows.Forensics.ThumbCache](https://github.com/Velocidex/velociraptor-docs/blob/master/content/exchange/artifacts/ThumbCache.yaml)
