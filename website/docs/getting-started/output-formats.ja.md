# 出力フォーマット { #output-formats }

## ターミナルサマリー { #terminal-summaries }

`-o` も構造化出力の `-t` も指定しない場合、コマンドは通常、件数、時間範囲、破損、重要度の高い発見事項を表示します。概要を見れば、大量の出力を作成する前に対象の範囲を把握できます。

## CSV { #csv }

CSV は既定の保存形式です。表計算ツール、SQL へのインポート、タイムライン ビューアーで扱いやすい形式です。アーティファクトに異なる種類のレコードが含まれるパーサー (Amcache、Jump Lists、SRUM) は、複数のテーブルを作成します。

!!! warning "証拠の列はテキストとして扱ってください"
    パスやコマンド ラインは、`=`、`+`、`-`、`@` で始まることがあります。表計算ソフトでは数式として解釈される場合があります。すべてのフィールドをテキストとしてインポートするか、フォレンジック用途で安全な CSV ビューアーを使用してください。Juntei は証拠の文字列を変更せずにそのまま保持します。

## フィールド名 { #field-names }

CSV の列ヘッダーと JSON/JSONL のフィールド名は、Amcache や `auto-parse` のマニフェストも含め、PascalCase を使用します。頭字語は大文字のままです: `ProcessID`、`TimestampUTC`、`UserSID`、`SHA256`。頭字語の後に続く単語はハイフンで区切ります: `IP-Address`、`MFT-Entry`、`USN-Journal`。`jq` では、ハイフンを含むフィールドを引用符で囲みます: `.["IP-Address"]`。

既定の MFT CSV では、`EntryNum`、`Ext`、`Dir`、`HasADS`、`Size`、`Created (SI)`、`Created (FN)` などの短く読みやすい見出しを使用します。完全な CSV スキーマについては [MFT フィールド リファレンス](../artifacts/mft.md) を参照してください。タイムスタンプのペアは MACB の順序 (DataModified、Accessed、MetadataChanged、Created) に従い、SI が FN の前に来ます。CSV ツールでは、スペースや記号を含む見出しを引用符で囲んでください。

証拠の値は元の表記のままです。`Details`/`DataRaw` の下のレジストリ値名や、`ZoneIdentifier` の下の `Zone.Identifier` の名前など、ソースに由来する辞書のキーも変更しません。SRUM の `ValueState` と `Raw` の辞書は、データ列と同じラベルを使用します。正規化によって名前が衝突した場合は、フィールドを黙って削除せずに報告します。

これにより、以前のエクスポートのスキーマは変わります。既存の結果を再生成し、保存済みのクエリを更新してください (たとえば、`.record_type` は `.RecordType` に、Amcache の `full_path` は `FullPath` になります)。人が読むためのテキスト レポートや、入力・設定ファイルの形式は、従来の規則のままです。

## 省略されたフィールド名 { #abbreviated-field-names }

次のラベルは、自動解析やマニフェストを含む CSV、JSON、JSONL のエクスポートに適用されます。古い結果を再生成するときは、保存済みの `jq`、`xsv`、スプレッドシートのフィルターを更新してください。変わるのは出力のラベルだけで、証拠の値と生のレジストリ値の名前は元の表記のままです。

| 以前のラベル | 現在のラベル |
|---|---|
| `ADS` | `HasADS` |
| `Application` | `App` |
| `ApplicationCompany` | `AppCompany` |
| `ApplicationCompanyRaw` | `AppCompanyRaw` |
| `ApplicationPath` | `AppPath` |
| `Arguments` | `Args` |
| `Attributes` | `Attr` |
| `AttributeType` | `AttrType` |
| `BytesRecvd` | `BytesReceived` |
| `Computer` | `Comp` |
| `ComputerName` | `CompName` |
| `ComputerNameLastWrittenUTC` | `CompNameLastWrittenUTC` |
| `Directories` | `Dir` |
| `FileName` | `Filename` |
| `MicrosecondZeros` | `ZeroU-Secs` |
| `SI-BeforeFN` | `SI<FN` |
| `UserName` | `User` |
| `Username` | `User` |
| `UserNameSource` | `UserSource` |
| `Users` | `User` |

MFT の CSV 出力には専用の列名 `File` (Filename)、`SN` (Sequence Number)、`ParentEntryNum` (ParentEntryNumber)、`ParentSN` (Parent Sequence Number)、`USN` (Update Sequence Number)、`LogfileSN` (Logfile Sequence Number)、`SID` (Security ID)、`Type` (Name Type)、`RefCnt` (Reference Count) を使用します。`auto-parse` の MFT CSV も同じ列名です。[MFT の出力フィールド](../artifacts/mft.md#csv-output-fields)を参照してください。

システム情報のネイティブ JSON の時刻フィールドは `CompNameLastWritten` です (CSV では `CompNameLastWrittenUTC`)。`HasADS` はブール値のフラグです。Prefetch の `Dir` には、記録されたディレクトリの一覧が入ります。`User` はアーティファクトごとの型のままです。アカウント名の場合は文字列、USB の出力では関連するユーザーのリストです。実行したアカウントを示すものではありません。クエリでは記号を引用符で囲みます: `."SI<FN"`、`.["ZeroU-Secs"]`。

## JSON { #json }

JSON は結果全体を 1 つのドキュメントとして保存します。フラットな CSV では必ずしも表現できない配列、入れ子の構造、null、大きな整数、値の区別を保持します。

```bash
juntei parse-file lnk -f sample.lnk -o lnk.json -t json
```

## JSON Lines { #json-lines }

JSONL は、1 行に 1 つの独立した JSON オブジェクトを書き込みます。ストリーム処理に向いており、`jq` とも自然に組み合わせられます。

```bash
juntei parse-registry services -d evidence/ -t jsonl \
  | jq -c 'select(.StartType == "automatic") | {Host, ServiceName, ImagePath}'
```

構造化された出力を標準出力に送る場合、Juntei は進行状況とメッセージを標準エラー出力に送るため、パイプにはデータだけが渡されます。

`auto-parse -j timeline.jsonl` は、カテゴリ別の CSV の結果を残したまま、複数ホストの収集データ全体をまとめた JSONL データセットを追加で作成します。個々の結果の形式を変更するには、`-t json` または `-t jsonl` を追加します。各レコードには `Comp` と `Artifact` のフィールドがあるため、SIEM に取り込んだ後も、どこから来たレコードかがわかります。

## UTC と精度 { #utc-and-precision }

Juntei は、形式が許す限り、解析した時刻を RFC 3339 に従って UTC で出力します。100 ナノ秒の精度を持つアーティファクトもあれば、秒単位、FAT 時刻、集計間隔だけを保存するものや、時刻をまったく保存しないものもあります。桁数が多くても正確とは限りません。必ずアーティファクトのページで説明されている元のフィールドを理解してください。

UTC は Windows イベント ログと同じ `2026-10-20T08:46:38.2001668Z` の形式で表し、利用できる小数部の精度を保持します。`auto-parse -Z "+09:00"` は、すべての結果形式とオプションの `-j` エクスポートで、解析した時刻を明示的な固定オフセット付きで表示します。既定は UTC で、Juntei を実行するコンピューターの設定には左右されません。生の値と、タイムゾーンのないローカル時刻は記録されたままです。[出力のタイムゾーン](../commands/auto-parse.md#output-time-zone) を参照してください。

## 破損と欠損値 { #damage-and-missing-values }

空欄、`null`、`NA`、`Problems`、パーサー固有の状態フィールドには意味があります。アーティファクトに値が保存されていなかった、レコードが破損していた、形式がその値に対応していない、パーサーが解決できなかった、といった可能性があります。空の値をすべてゼロに置き換えないでください。

## 正規化されたタイムライン { #normalized-timeline }

[`super-timeline`](../commands/super-timeline.md) は、時刻の意味を示すラベルとソース参照を備えた共通の CSV/JSONL イベントスキーマを作成します。デフォルトでは並べ替えず、`--sort` を指定すると時系列への並べ替えと重複統合を行います。Timesketch のインポート用プロファイルにも対応しています。各パーサーのネイティブ出力と `auto-parse -j` は、既存のスキーマを保ちます。
