# 診断データ (EventTranscript.db) { #diagnostic-data-eventtranscriptdb }

## データベースの内容 { #what-the-database-records }

Windows は、Connected User Experiences and Telemetry サービス (`DiagTrack`) を通じて Microsoft に診断データを送信します。**「診断データ ビューアーを有効にする」** (「設定」>「プライバシーとセキュリティ」>「診断とフィードバック」の「診断データの表示」) をオンにすると、このサービスは、診断データ ビューアー アプリで表示するために、すべてのイベントのコピーを SQLite データベース `EventTranscript.db` にも保存します。この設定は既定でオフのため、ほとんどのコンピューターにはこのデータベースがありません。

各イベントには、名前 (`Win32kTraceLogging.AppInteractivitySummary` や `Microsoft.NotepadApp.ProcessLaunchStart` など)、時刻、イベントが関係するユーザーの SID (システムの場合は空)、イベントを記録したバイナリ、プロデューサー (Windows、Microsoft Edge など)、JSON のペイロードがあります。ペイロードの `data` にはイベント固有のフィールドが、`ext` にはイベントの送信元のデバイス、オペレーティング システム、アプリ、ユーザーが入ります。イベントは、Browsing History、Product and Service Usage、Product and Service Performance、Software Setup and Inventory、Device Connectivity and Configuration などのプライバシー タグで分類されます。調査に使えるイベントには、次のものがあります。

- `Win32kTraceLogging.AppInteractivitySummary`: 前面にあったアプリ。アプリ ID とバージョンごとに、`AggregationStartTime`、フォーカスがあった時間、キーボード、マウスなどの入力があった秒数が記録されます。
- Microsoft Edge の `…HistoryJournal…` イベント (Browsing History のタグ付き): 移動先のページ。`navigationUrl`、ページのタイトル、タブ、参照元が記録されます。
- アプリの起動 (`Microsoft.NotepadApp.ProcessLaunchStart` など)、ソフトウェアのインストールと更新のイベント、デバイスとそのドライバー。

<span class="evidence-strength">この証拠から判断できること:</span> テレメトリ クライアントが、このペイロードを持つこのイベントを、自身の時計によるイベントの時刻に記録しました。イベントが何を示すかは、そのプロデューサーとペイロードによって異なります。多くのイベントは定期的な集計や状態の報告であり、操作を表すものではありません。

## 保存場所と収集 { #location-and-collection }

```text
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db-wal
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db-shm
```

データベースは、ビューアーがオンの間だけ存在します。オフにするとデータベースは削除されます。サービスはデータベースを SQLite のライトアヘッドログ (WAL) モードで開いたままにしているため、最新のイベントは、SQLite がデータベース ファイルにコピーするまでは `EventTranscript.db-wal` にしか存在しません。必ず `-wal` ファイルも収集してください。`-shm` ファイルはログのインデックスにすぎず、必要ありません。ファイルは、ボリューム シャドウ コピーから、またはロックされたファイルを読み取れるコレクターでコピーしてください。ディレクトリ入力と `auto-parse` は、任意の深さにあるすべての `EventTranscript.db` を、隣にあるファイルとともに読み取ります。1 つのデータベースには `-f` を使用してください。

設定はレジストリにあります。`HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Diagnostics\DiagTrack\EventTranscriptKey` (ビューアーがオンの間は `EnableEventTranscript` が 1) と、診断データのレベルを示す `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\DataCollection` (オプションの診断データでは `AllowTelemetry` が 3) です。Juntei はこれらを読み取りません。

## アナリストへの注意事項 { #analyst-cautions }

- `Time` はイベントの `timestamp` 列で、UTC の FILETIME です。テストしたすべてのデータベースで、ペイロードの `time` と同じ時点を示していました。ただし、これはテレメトリ クライアントの時計によるもので、システムの時計とは異なる場合があります。一時停止と再開を繰り返したラボ VM では、すべてのイベントの時刻がシステムの時計より 4 日と 10 時間遅れていました。再開のたびに Windows がシステムの時計を進めた一方で、テレメトリ クライアントの時計は追従しなかったためです。時刻に頼る前に、いくつかのイベントをほかのソースと比較してください。`AppInteractivitySummary` イベントが役立ちます。その時刻は集計の終わりにあたるため、`AggregationStartTime` に `AggregationDurationMS` を足した値はイベントの時刻に近くなるはずです。また、ラボ VM のデータベースでは、その `AggregationStartTime` はシステムの時計によるものでした。
- 既定では、データベースは最大 1 GB または 30 日分のイベントを保持し、いずれかに先に達すると古いイベントから削除されます (Microsoft の診断データ ビューアーの文書によります。上限はビューアー アプリで変更できます)。`TelClientSynthetic.EventTranscriptEnabled_0` は、ビューアーがオンにされた時刻を記録します。ラボ VM では、これが最初のイベントでした。
- システムのイベントでは `UserSID` が空です。既知の SID は `User` に名前が入ります。ローカル アカウントやドメイン アカウントの SID は、データベースに名前が含まれていないため、名前に解決されません。ペイロードの `ext.user.localId` と `ext.device.localId` は、テレメトリ用のユーザーとデバイスの識別子であり、名前ではありません。
- `LoggingBinary` は、イベントを記録したプログラムまたは DLL です (`svchost.exe` 内のサービスでは `svchost_?<dll>?`、パッケージ アプリではパッケージの完全名、Windows が把握していない場合は `?unknown?`)。イベントの対象となるプログラムと同じとは限らないため、ペイロードを読んで確認してください。
- タグは、データベース自身のテーブル (`event_tags` と `tag_descriptions`) から取得します。データベースに英語の名前がある場合は、英語で出力します。
- ペイロードは、JSON オブジェクトのまま保持します。JSON オブジェクトではないペイロードや 1 MiB を超えるペイロードはテキストとして保持し (1 MiB で切り詰めます)、`Problems` に記載します。
- `-wal` ファイルには、古いバージョンのページが残ります。そこや空き領域に残っている削除されたイベントは、`Status` が `Deleted` の行として、信頼度と見つかった場所とともに復元されます。テーブルに現存するイベントのコピーは書き出されません。時刻のないカービングしたレコード (テーブルの構造から再構築したもの) は除外し、データベースの問題として数えます。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-sqlite event-transcript <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for EventTranscript.db
  -f, --file <FILE>      File path to EventTranscript.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite event-transcript -d EventTranscript -o event-transcript.csv
juntei parse-sqlite event-transcript -f EventTranscript.db -t jsonl \
  | jq 'select(.EventName | test("HistoryJournal")) | {Time, url: .Payload.data.navigationUrl}'
```

既定のファイル形式は CSV です。`-t csv`、`-t json`、`-t jsonl` を指定して `-o` を指定しない場合、レコードは標準出力に書き込まれます。どちらも指定しない場合は、概要だけが表示されます。既存の出力を上書きするには `-C` を追加してください。`-C` を指定しても、データベースやその `-wal` ファイル、`-shm` ファイルの上に出力が書き込まれることはありません。

Juntei は、SQLite を使わず、データベースを変更せずに読み取り、`-wal` ファイルのコミット済みのフレームを SQLite と同じように適用します。`events_persisted` の行ごとに 1 つのレコードを書き込み、プロデューサー、プロバイダー グループ、タグ、カテゴリをそれぞれのテーブルから添えます。その後に、復元した削除済みのイベントを書き込みます。列は名前で見つけるため、`user_version` 11 (`producer_id_text`) と 12 (`producer_id_name`) のどちらのプロデューサー名も読み取れます。ルックアップ テーブルのないデータベースでは、ID をそのまま保持します。1 つのデータベースから読み取るイベントは最大 5,000,000 件です。

概要には、データベース数 (およびそのうち `-wal` ファイルを適用した数)、イベント数、イベント名の数、プロデューサーごとのイベント数、ユーザーの SID の数、イベントの時刻の範囲、時刻のないイベント数、復元した削除済みのイベント数、コミットされていないログフレームまたは無効なログフレームの行数、問題の数が示されます。`-wal` ファイルがない、読み取れない、または破損しているデータベースは、その旨を報告したうえで、できる限り読み取ります。`EventTranscript.db` という名前でもこのデータベースではないファイルは、報告したうえでスキップします。ほかのデータベースは引き続き読み取ります。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `SourceFile` | 読み取ったデータベース。入力ディレクトリからの相対パス、`-f` の場合はファイル名です。 |
| `Status` | `Live` は現存する行、`Deleted` は復元した削除済みの行を示します。`Uncommitted` はコミットされていないトランザクション、`InvalidWAL` は無効なログフレームに由来する行です。後者の 2 種類も出力されますが、削除件数と `super-timeline` の対象からは除外されます。 |
| `Time` | イベントの時刻 (UTC)。`timestamp` から取得した、テレメトリ クライアントの時計による時刻です。 |
| `EventName`, `EventNameHash` | `full_event_name` (プロバイダーの名前とイベントの名前) と、タグのテーブルが使うそのハッシュ。 |
| `Producer`, `ProducerID` | `producers` から取得したプロデューサーの名前 (Windows、Microsoft Edge など) と、その ID。 |
| `ProviderGroupGUID`, `ProviderGroupID` | `provider_groups` から取得したプロバイダー グループの GUID と、その ID。 |
| `LoggingBinary`, `FriendlyLoggingBinary` | イベントを記録したバイナリとそのフレンドリ名。一部の行の末尾にある NUL 文字は除きます。 |
| `UserSID`, `User`, `UserSource` | 保存されているとおりの、イベントが関係する SID。`User` は既知の SID にだけ名前を付け (`UserSource` は `WellKnownSID`)、それ以外の SID では空です。 |
| `Tags` | `event_tags` と `tag_descriptions` から取得したイベントのプライバシー タグ (CSV では `, ` で区切ります)。説明のないタグは番号のままです。 |
| `Categories` | `event_categories` と `categories` から取得したイベントのカテゴリ。データベースにある場合だけ入ります。 |
| `EventKeywords`, `IsCore`, `CompressedPayloadSize` | 保存されているとおり。イベントのキーワードのビット、コア イベントかどうか、送信時のペイロードの圧縮後のサイズです。 |
| `Payload` | JSON のペイロード。CSV ではコンパクトな JSON テキスト、JSON と JSONL ではオブジェクトそのものです。JSON オブジェクトではない場合や長すぎる場合はテキストになります (`Problems` を参照)。 |
| `RowID` | イベントの行 ID。 |
| `OtherColumns` | 行のうち解釈されず、値を持つ列 (`extra1` から `extra3`)。 |
| `Confidence`, `RecoveredFrom`, `LostColumns` | 復元された行について、テーブルとの対応付けの確かさ、レコードが見つかった場所 (ページ、オフセット、空き領域、または古い `-wal` フレーム)、値が失われた列。 |
| `Problems` | 時刻ではない時刻、テーブルにない ID、JSON オブジェクトではないペイロードや切り詰められたペイロード、破損。省略しないでください。 |

時刻が 0 の場合、フィールドは空になります。1980 年以降の FILETIME ではない時刻は、そのフィールドから除外され、`Problems` に記載されます。JSON と JSONL は、同じフィールドを同じ順序で、型付きの値で保持します。数値は数値のままで、ない値は `null` です。`Tags`、`Categories`、`LostColumns` はリスト、`Payload` と `OtherColumns` はオブジェクトです。`auto-parse -Z` は `Time` の表示オフセットを変更し、ペイロードは保存されているとおりに残します。

## タイムラインでの扱い { #timeline-behavior }

`auto-parse` は、レコードを `SystemInformation/EventTranscript.csv` (または `.json`/`.jsonl`) に保存し、統合された `-j` タイムラインに追加します。`super-timeline` は、時刻のあるイベントごとに 1 つのイベントを作成します。

| フィールド | イベント |
|---|---|
| `Time` | `Diagnostic data event (<event name>)` |

種類は `recorded_activity` です。イベントのパスはログを記録したバイナリで、ユーザーは既知の SID の名前、ない場合は SID です。ペイロードは解析済みの出力にだけ残ります。時刻のないイベントは解析済みの出力に残り、時刻なしとして数えられます。

## 調査の進め方 { #investigation-strategy }

1. まず時計を確認します。最初と最後のイベントの時刻を収集時刻と比較し、`AppInteractivitySummary` イベントの `AggregationStartTime` をそのイベントの時刻と比較します。
2. `Tags` を Browsing History で絞り込み、`Payload.data.navigationUrl` から Edge が移動したページを読み取ります。
3. `AppInteractivitySummary` イベントから、前面にあったアプリ、その時間、入力の量を読み取ります。アプリの起動イベントからは、起動されたプログラムを読み取ります。
4. `Tags` が Software Setup and Inventory のイベントから、インストール、更新、削除されたソフトウェアを確認します。
5. [Web ブラウザ](browser.md)、[Windows タイムライン](activities-cache.md)、[SRUM](srum.md)、[Prefetch](prefetch.md)、イベントログで裏付けます。

## テストしたバージョン { #tested-versions }

- Plaso の公開データベース: Windows 10 ビルド 19041、`user_version` 11、Windows と Microsoft Edge の 2,526 件のイベント。値は plaso のテストと一致します。
- ラボ VM のデータベース: Windows 11 ビルド 26300、`user_version` 12、`-wal` ファイルあり。そのうち 6 件のイベントを、識別子を置き換えてテストに含めています。
- 合成データベース: 2 つの言語のタグ、カテゴリ、参照先が存在しないプロデューサーとプロバイダー グループ、JSON ではないペイロードや長すぎるペイロード、時刻のないイベント、削除されたイベントとコミットされていないイベント、ルックアップ テーブルのないイベント テーブル、破損したファイル、存在しないファイル、別の種類のファイル。

結果は、Python の `sqlite3` モジュールによる独立した読み取り結果と照合しています。[パーサーの検証](../resources/validation.md#diagnostic-data)を参照してください。

## 詳細情報 { #further-details }

- [Microsoft — 診断データ ビューアーの概要](https://learn.microsoft.com/en-us/windows/privacy/diagnostic-data-viewer-overview)
- [SQLite — ライトアヘッドログ](https://www.sqlite.org/wal.html)
- [Plaso — EventTranscript パーサー](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_eventtranscript.py)
