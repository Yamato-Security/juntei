# RecentDocs { #recentdocs }

## RecentDocs とは { #what-recentdocs-is }

Windows エクスプローラーは、各ユーザーの `NTUSER.DAT` に、最近使用したファイルとフォルダーのリスト (MRU リスト) を保存します。ルートのリストには種類を問わず最近の項目が入り、サブキーには `.docx` などの拡張子ごとのリストと、`Folder` のリストがあります。`MRUListEx` は、番号付きの値の順序を示します。

RecentDocs は、ユーザーが操作したドキュメントを特定するのに役立ちます。その後に削除または移動されたファイルも含まれます。値には、Windows がユーザーの Recent フォルダーで使ったショートカットの名前が含まれていることもあり、LNK の証拠と突き合わせることができます。

<span class="evidence-strength">この証拠から判断できること:</span> Explorer が、そのユーザーの RecentDocs リストにこの項目を記録しました。キーの時刻が示すのは、その特定のリスト内で最も新しい項目だけです。

## 場所 { #location }

```text
C:\Users\<user>\NTUSER.DAT
Software\Microsoft\Windows\CurrentVersion\Explorer\RecentDocs
```

関係するすべてのプロファイルについて、`NTUSER.DAT` とそのトランザクション ログ、およびユーザーの Recent フォルダーにある LNK を収集してください。

## 分析時の注意点 { #analyst-cautions }

- `MRUListEx` が示すのは順序であり、各項目のタイムスタンプではありません。
- キーの最終書き込み時刻は、最後の更新の時刻です。そこから根拠をもって `LastOpenedUTC` を導けるのは、MRU 位置 0 の項目だけです。
- 同じ項目がルートのリストと拡張子のリストの両方に現れることがあります。2 回開いたものとして二重に数えないでください。
- アプリケーションやエクスプローラーの動作はさまざまで、開き方によっては RecentDocs が更新されないことがあります。
- クリーンアップ ツールやプライバシー保護ツール、リストの件数の上限によって、古い証拠は消えます。
- ファイル名は攻撃者が自由に付けられるため、ファイルの内容の種類を示す証拠にはなりません。
- ユーザーは、プロファイルのパスまたはシェル フォルダーのデータから推定しています。ユーザー名が空のものや曖昧なものは確認してください。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-registry recent-docs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find NTUSER.DAT hives
  -f, --file <FILE>      Parse one NTUSER.DAT
      --log1/--log2      Supply transaction logs explicitly
      --no-logs          Do not replay logs

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
```

```bash
juntei parse-registry recent-docs -f NTUSER.DAT -o recentdocs.csv
juntei parse-registry recent-docs -d evidence/ -t jsonl \
  | jq 'select(.Extension == ".docx" or .Extension == ".pdf")'
```

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `Host` | 収集データやシステムの情報から得られる場合のホスト名。 |
| `User` | パスまたはシェル フォルダーのパスから推定したプロファイルの所有者。空の場合は不明として扱ってください。 |
| `SourcePath` | 入力の `NTUSER.DAT`。複数のユーザーの結果をまとめる場合に欠かせません。 |
| `Extension` | サブリスト (`.docx`、`Folder` など)。ルートの RecentDocs リストでは null です。 |
| `MRU-Position` | 0 がこのリスト内で最も新しい項目です。相対的な順序であり、経過時間ではありません。 |
| `ValueIndex` | `MRUListEx` が参照する番号付きのレジストリ値。構造をたどるためだけのものです。 |
| `Filename` | デコードした項目の名前。フル パスは LNK、ジャンプ リスト、MFT、アプリケーションのデータと突き合わせて特定します。 |
| `LinkName` | シェル アイテムにエンコードされたショートカットの名前。ユーザーの Recent ディレクトリで見つかることがよくあります。 |
| `KeyLastWrittenUTC` | リストのキーが最後に変更された時刻。リスト全体についての時刻であり、各行の時刻ではありません。 |
| `LastOpenedUTC` | MRU 位置 0 の場合だけ値が入ります。その場合はキーの時刻からこの解釈が成り立つためです。 |
| `ValueDataRaw` | デコードに失敗した場合や、証拠を検証する必要がある場合に使う生のバイト。 |
| `TransactionLogStatus`, `LogsApplied` | レジストリ ログが再生されたかどうか、およびどのログが再生されたか。 |
| `Problems` | MRU の値の欠落、リストにない値、誤った型、デコードできない破損。 |

## 調査戦略 { #investigation-strategy }

1. ユーザーごとにルートのリストと拡張子のリストを分けて扱います。同じ項目の重複は慎重に除いてください。
2. 順序の判断には MRU 位置を使い、日時を主張する根拠には `LastOpenedUTC` だけを使います。
3. `LinkName`/`Filename` を、Recent の LNK、ジャンプ リスト、`$MFT`、USN ジャーナルのデータと照合します。
4. おとりの名前、二重拡張子、ネットワークやリムーバブル メディア上のターゲット、初期アクセスの前後のドキュメントを確認します。
5. 実行が問題になる場合は、アプリケーションの Prefetch/SRUM やイベント ログと突き合わせます。

## さらに詳しい情報 { #further-details }

- [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser)
- [libyal libfwsi](https://github.com/libyal/libfwsi)
- [SANS Windows Forensic Analysis ポスター](https://www.sans.org/posters/windows-forensic-analysis/)
