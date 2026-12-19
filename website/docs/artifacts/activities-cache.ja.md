# Windows タイムライン (ActivitiesCache.db) { #windows-timeline-activitiescachedb }

## データベースの内容 { #what-the-database-records }

Windows 10 バージョン 1803 で追加されたタイムラインは、タスク ビューで開いているウィンドウの下に表示されていたアクティビティの履歴です。Connected Devices Platform ユーザー サービス (`CDPUserSvc`) は、「アクティビティ」を SQLite データベースである `ActivitiesCache.db` に記録します。このデータベースは、コンピューターにサインインするアカウントごとに 1 つあります。

- 開いたアプリケーション、ファイル、Web ページ (`ActivityType` 5、`Open`)。アプリケーションが報告する場合は、ドキュメントのパスとコンテンツ URI も記録されます。
- 前面で使用中のアプリケーション (`ActivityType` 6、`AppInUse`)。使用の開始と終了、およびユーザーがそのアプリケーションで実際に操作していた秒数が記録されます。
- コピーまたは貼り付け (`ActivityType` 16、`CopyPaste`)。クラウド クリップボードを使用している場合は、コピーされたテキストそのもの (`ActivityType` 10、`Clipboard`) も記録されます。
- Windows がここに保持する設定 (`ActivityType` 11、`Settings`)。夜間モード、ペン、クイック設定などで、バイナリのペイロードとして保存されます。

アクティビティは `Activity` テーブルに保存されます。`ActivityOperation` は、アカウントのクラウドへのアップロードを待つ変更を保持します。キューに入れられた挿入、更新、削除ごとに 1 行です。`Activity_PackageId` は、各アクティビティの検索に使われるアプリケーション名を列挙します。

「アクティビティの履歴を Microsoft に送信する」がオンの場合、アクティビティがアップロードされ、そのアカウントの他のデバイスのアクティビティがこのデータベースにダウンロードされていました。Microsoft は 2021 年 7 月に Microsoft アカウントの新しいアクティビティのアップロードを停止しましたが、職場または学校アカウントでは同期が続きました。Windows 11 にはタイムラインの画面がなく、2024 年 1 月の更新プログラム (KB5034204) で、Windows 11 22H2 と 23H2 からアクティビティの履歴を送信するオプションが削除されました。Windows 11 も引き続きこのデータベースに書き込みますが、レコードは少なく、保持される期間も短くなっています。

<span class="evidence-strength">この証拠から判断できること:</span> アカウントのアクティビティの履歴が、記録されたアプリケーション、ドキュメント、時刻とともにそのアクティビティを記録しました。同じアカウントの別のデバイスから同期されたアクティビティもデータベースに含まれます。その存在だけでは、データベースの取得元のコンピューターで何かが実行されたことは示されません。

## 保存場所と収集 { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db-wal
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db-shm
```

アカウント フォルダーの名前は、アカウントを示します。ローカル アカウントは `L.<name>`、職場または学校 (Microsoft Entra ID) のアカウントは `AAD.<identifier>`、Microsoft アカウントは識別子です。1 つのプロファイルに複数のアカウント フォルダーがあることもあります。

データベースは SQLite のライトアヘッドログ (WAL) モードで使用され、ユーザーがサインインしている間はサービスが開いたままにしています。最新の変更は、SQLite がデータベース ファイルにコピーするまでは `ActivitiesCache.db-wal` にしか存在しません。Windows 11 では、ファイル自体が空の 1 ページだけで、すべてのテーブルが `-wal` ファイルにあることもあります。必ずデータベースの隣にある `-wal` ファイルも収集してください。`-shm` ファイルはログのインデックスにすぎず、読み取りには必要ありません。ディレクトリ入力と `auto-parse` は、任意の深さにあるすべての `ActivitiesCache.db` を、隣にあるファイルとともに読み取ります。1 つのデータベースには `-f` を使用してください。

## アナリストへの注意事項 { #analyst-cautions }

- 同期されたアクティビティは、アカウントの別のデバイスから来たものである可能性があります。`PlatformDeviceID` は、アクティビティを記録したデバイスを識別します。一度も同期していないコンピューターでは、すべてのアクティビティが同じ値を持ちます。`CreatedInCloud` に時刻が設定されている場合、そのレコードはアカウントのクラウドを経由しています。`IsLocalOnly` が 1 のアクティビティは、このデバイスにだけ保持され、一度もアップロードされていません。
- `Open` アクティビティの `StartTime` は、アプリケーションがアクティビティを報告した時刻で、通常はファイルやページを開いた時刻です。`AppInUse` アクティビティの `EndTime` は前面で使用されていた期間の終わりを示しますが、この期間には短い中断が含まれることがあります (ペイロードの `MergedGap`。サンプルでは 600 秒)。`ActiveDurationSeconds` は、その間にユーザーが実際に操作していた秒数で、`EndTime` から `StartTime` を引いた時間より短くなることがあります。
- `LastModifiedTime` と `LastModifiedOnClient` は、それぞれサービスと、アクティビティを記録したデバイスで、レコードが最後に変更された時刻です。使用中のアクティビティは続いている間に更新されるため、これらの時刻は開始ではなく終了の近くになります。
- `ExpirationTime` は、Windows がレコードを削除する時刻です。通常はほかの時刻よりも後の日時で、サンプルでは、開いたファイルと使用中のアプリケーションはアクティビティの 30 日後、コピーと貼り付けは 7 日後、設定は数年後でした。期限切れのレコードは削除されるため、開いたファイルと使用中のアプリケーションは直近の約 30 日分しか残りません。
- シェルは、起動して使用されたすべてのプログラムを記録します。開いたファイルやページが記録されるのは、メモ帳、Office、従来の Edge など、それらを報告するアプリケーションだけです。
- `Clipboard` アクティビティは、コピーされたテキストを保持します。パスワードやその他の機密データが含まれていることがあります。
- `App` は、記録されたとおりのアプリケーション識別子です。既知のフォルダーの GUID で始まるパス (`{1AC14E77-…}\notepad.exe`) は、`AppPath` でそのフォルダーの既定のパス (`%windir%\system32\notepad.exe`) に解決されます。実際のフォルダーは異なる場合があります。
- `ActivityStatus` の 3 と、保留中の `OperationType` の 3 (`Deleted`) は、まだ完了していない削除を記録しています。
- `-wal` ファイルには、古いバージョンのページが残ります。そこや空き領域に残っている、削除された `Activity` と `ActivityOperation` の行は、`Status` が `Deleted` の行として、信頼度と見つかった場所とともに復元されます。テーブルに現存するアクティビティの以前のバージョン (延びる前の使用期間など) は書き出されません。GUID の列はバイト列を保持していますが、SQLite は `GUID` と宣言された列にバイト列を想定していないため、復元の信頼度は通常 `Low` になります。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-sqlite activities-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows Timeline databases
                         (ActivitiesCache.db)
  -f, --file <FILE>      File path to one ActivitiesCache.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite activities-cache -d Users -o timeline-activities.csv
juntei parse-sqlite activities-cache -f ActivitiesCache.db -t jsonl \
  | jq 'select(.ActivityTypeName == "Open") | {StartTime, App, DisplayText, Description}'
```

既定のファイル形式は CSV です。`-t csv`、`-t json`、`-t jsonl` を指定して `-o` を指定しない場合、レコードは標準出力に書き込まれます。どちらも指定しない場合は、概要だけが表示されます。既存の出力を上書きするには `-C` を追加してください。`-C` を指定しても、データベースやその `-wal` ファイル、`-shm` ファイルの上に出力が書き込まれることはありません。

Juntei は、SQLite を使わず、データベースを変更せずに読み取り、`-wal` ファイルのコミット済みのフレームを SQLite と同じように適用します。`Activity` の行と `ActivityOperation` の行ごとに 1 つのレコードを書き込み、同じアクティビティの `Activity_PackageId` の行を添えます。その後に、復元した削除済みの行を書き込みます。テーブルとその列は名前で見つけるため、列が少ない古い Windows 10 のスキーマも、列が多い新しいスキーマも読み取れます。解釈しない列の値は `OtherColumns` に保持されます。

概要には、データベース数 (およびそのうち `-wal` ファイルを適用した数)、アカウント数、アクティビティ数、保留中の操作数、復元した削除済みの行数、種類ごとのアクティビティ数、ローカル専用のアクティビティ数、クラウドで作成されたアクティビティ数、デバイス識別子の数、開始時刻の範囲、時刻がまったくないレコード数、問題の数が示されます。`-wal` ファイルがない、読み取れない、または破損しているデータベースは、その旨を報告したうえで、できる限り読み取ります。`ActivitiesCache.db` という名前でもタイムラインのデータベースではないファイルは、報告したうえでスキップします。ほかのデータベースは引き続き読み取ります。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `SourceFile` | 読み取ったデータベース。入力ディレクトリからの相対パス、`-f` の場合はファイル名です。 |
| `User`, `UserSource` | ユーザー。データベースのパスに含まれるプロファイル フォルダー (`ProfilePath`)、それがなければ `L.<name>` アカウント フォルダーの名前 (`AccountFolder`) です。 |
| `AccountFolder` | データベースを含む `ConnectedDevicesPlatform` 内のフォルダー。`L.<name>`、`AAD.<identifier>`、または Microsoft アカウントの識別子です。 |
| `RecordType` | `Activity` または `ActivityOperation` (アップロードを待つ変更)。 |
| `Status` | `Live` は現存する行、`Deleted` は復元した削除済みの行を示します。`Uncommitted` はコミットされていないトランザクション、`InvalidWAL` は無効なログフレームに由来する行です。後者の 2 種類も出力されますが、削除件数と `super-timeline` の対象からは除外されます。 |
| `StartTime`, `EndTime` | アクティビティの開始時刻と終了時刻 (UTC)。`EndTime` は、設定されていない場合は空です。 |
| `ActiveDurationSeconds` | ペイロードの `activeDurationSeconds`。使用中のアプリケーションでユーザーが実際に操作していた秒数です。 |
| `ActivityType`, `ActivityTypeName` | 種類の番号と、わかっている場合はその名前。5 `Open`、6 `AppInUse`、10 `Clipboard`、11 `Settings`、16 `CopyPaste` です。それ以外の番号には名前がありません。 |
| `App`, `AppPlatform` | `AppId` から取得したアプリケーション。プラットフォームの順 (`packageId`、`x_exe_path`、`windows_win32`、`windows_universal`、`alternateId`、その後はその他のもの) で最初の空でないエントリと、そのプラットフォームです。 |
| `AppPath` | 先頭の既知のフォルダー GUID をフォルダーの既定のパスに解決した `App`。完全なパスはそのままで、`Microsoft.Windows.Explorer` のようなアプリケーション名の場合は空です。 |
| `AppDisplayName`, `DisplayText`, `Description`, `ContentURI` | ペイロードの `appDisplayName`、`displayText`、`description` (多くの場合はドキュメントのパス)、`contentUri` (ファイルまたはページ。ファイルの場合はボリューム識別子とオブジェクト識別子を含みます)。 |
| `PayloadType`, `UserTimezone` | ペイロードの `type` (使用中のアプリケーションでは `UserEngaged`) と、記録時のタイム ゾーン設定である `userTimezone`。 |
| `ClipboardText` | base64 からデコードした `ClipboardPayload` のテキスト。 |
| `Group`, `Tag` | 保存されているとおりの `Group` (コピーまたは貼り付けでは `Copy` または `Paste`) と `Tag`。 |
| `ActivityStatus`, `ActivityStatusName` | 1 `Active`、2 `Updated`、3 `Deleted`、4 `Ignored`。 |
| `OperationType`, `OperationTypeName` | 保留中の操作について、アップロードで何が行われるかを同じ名前で示します。 |
| `OperationOrder` | アップロード キュー内での保留中の操作の位置。キューが空になると、SQLite はこの番号を再利用します。 |
| `IsLocalOnly` | このデバイスにだけ保持されるアクティビティでは 1。 |
| `CreatedInCloud` | クラウド サービスがレコードを作成した時刻 (UTC)。クラウドを経由していないレコードでは空です。 |
| `PlatformDeviceID` | アクティビティを記録したデバイスの識別子。 |
| `LastModifiedTime` | サービスがレコードを最後に変更した時刻 (UTC)。 |
| `LastModifiedOnClient`, `OriginalLastModifiedOnClient` | アクティビティを記録したデバイスでレコードが最後に変更された時刻と、それとともに保持されている以前の同じ種類の時刻 (UTC)。 |
| `ExpirationTime`, `LocalExpirationTime` | Windows がレコードを削除する時刻。すべての場所での時刻と、このデバイスだけでの時刻です (UTC)。 |
| `CreatedTime`, `OperationExpirationTime` | 保留中の操作がキューに入れられた時刻と、その有効期限 (UTC)。 |
| `ID` | アクティビティの識別子。Windows が保存する形式で読み取った GUID です (最初の 3 つのグループはリトル エンディアン)。バイトをファイル内の順序のまま表示するツールでは、これらのグループが逆順になります。 |
| `ParentActivityID` | このアクティビティが属するアクティビティ (コピーが属する使用期間など)。ない場合は空です。 |
| `AppActivityID`, `GroupAppActivityID`, `MatchID`, `EnterpriseID` | アプリケーションまたはサービスがアクティビティに付けた識別子 (保存されているとおり)。 |
| `PackageID-Hash` | `PackageIdHash`。アプリケーションの ID のハッシュです。 |
| `Priority`, `ETag`, `UserActionState`, `IsRead` | 保存されているとおり。`ETag` はデータベース内で変更があるたびに増えるため、値の飛びは、その後に変更または削除された行があることを示します。 |
| `AppID` | 保存されているとおりの `AppId` の JSON。 |
| `PackageIDs` | アクティビティの `Activity_PackageId` の行。CSV では `platform: name` を ` \| ` で結合します。 |
| `Payload`, `ClipboardPayload`, `OriginalPayload` | 保存されているとおりのペイロード (JSON、または設定のアクティビティでは base64 のテキスト)。 |
| `OtherColumns` | 行のうち解釈されない列とその値 (例: `DdsDeviceId`、`CorrelationVector`、`ThrottleReleaseTime`)。 |
| `Confidence`, `RecoveredFrom`, `LostColumns` | 復元された行について、テーブルとの対応付けの確かさ、レコードが見つかった場所 (ページ、オフセット、空き領域、または古い `-wal` フレーム)、値が失われた列。 |
| `Problems` | デコードできなかった値、時刻ではない時刻、破損。省略しないでください。 |

時刻は保存されているとおり、UTC の Unix 秒で書き込まれます。0 は未設定を意味し、フィールドは空になります。時刻ではない値 (負の値、または秒としては大きすぎる値) はフィールドから除外され、`Problems` に記載されます。

JSON と JSONL は、同じフィールドを同じ順序で、型付きの値で保持します。数値は数値のままで、ない値は `null` です。`PackageIDs` は `Platform`、`PackageName`、`ExpirationTime` を持つオブジェクトのリスト、`OtherColumns` はオブジェクト、`LostColumns` はリストです。

## タイムラインでの扱い { #timeline-behavior }

`auto-parse` は、レコードを `ProcessExecution/ActivitiesCache.csv` (または `.json`/`.jsonl`) に保存し、統合された `-j` タイムラインに追加します。`super-timeline` は、設定されている時刻ごとに 1 つのイベントを作成します。

| フィールド | イベント |
|---|---|
| `StartTime` | `Windows Timeline activity start (<type>)` |
| `EndTime` | `Windows Timeline activity end (<type>)` |
| `LastModifiedTime` | `Windows Timeline activity last modified` |
| `LastModifiedOnClient` | `Windows Timeline activity last modified on the client device` |
| `OriginalLastModifiedOnClient` | `Windows Timeline activity originally last modified on the client device` |
| `CreatedInCloud` | `Windows Timeline activity created in the cloud` |
| `ExpirationTime`, `LocalExpirationTime` | `Windows Timeline activity expiration (scheduled removal)`, `… local expiration (scheduled removal)` |
| `CreatedTime` | `Windows Timeline pending operation created` |
| `OperationExpirationTime` | `Windows Timeline pending operation expiration (scheduled removal)` |

`<type>` は種類の名前、または `type <number>` です。保留中の操作のアクティビティの時刻には、`Windows Timeline pending operation: activity start (<type>)` などのラベルが付きます。開始と終了は `recorded_activity`、変更とクラウドの時刻は `activity_metadata`、有効期限は `configuration_metadata` です。有効期限は予定された時刻であり、実際に起きたことを表すものではありません。イベントのパスはコンテンツ URI で、ない場合はアプリケーションです。時刻がまったくないレコードは解析済みの出力に残り、時刻なしとして数えられます。

## 調査の進め方 { #investigation-strategy }

1. まず `AccountFolder` と `PlatformDeviceID` を確認します。デバイス識別子の数を数え、ほかのデバイスのアクティビティと `CreatedInCloud` のあるアクティビティを除外してから、残りをこのコンピューター上のアクティビティとして読み取ります。
2. `ActivityTypeName` を `Open` で絞り込み、`Description` と `ContentURI` から開いたファイルを、`App` または `AppPath` からそのアプリケーションを読み取ります。
3. `AppInUse` の期間、`ActiveDurationSeconds`、その `EndTime` から、プログラムが使用された時間を確認します。次に、`CopyPaste` アクティビティの `ParentActivityID` を、それが属する期間と照合します。
4. `Status` が `Deleted` の行と、`ActivityStatusName` が `Deleted` の行を確認します。タイムラインから、またはサービスによって削除されたアクティビティです。
5. [Prefetch](prefetch.md)、[UserAssist](userassist.md)、[Jump Lists](jump-lists.md)、[LNK](lnk.md)、`$MFT` で裏付けます。コンテンツ URI のボリューム識別子とオブジェクト識別子は、LNK ファイルが記録するオブジェクト識別子と比較できます。

## テストしたバージョン { #tested-versions }

テストには DFIR Artifact Museum の公開データベースを使用し、Python の `sqlite3` モジュール、dissect.database、Plaso で独立して読み取った結果と照合しています。

- Windows 10 (スキーマ バージョン 29) で、すべてがデータベース ファイルにあるもの。Windows 10 (スキーマ バージョン 28) で、ほとんどのアクティビティが `-wal` ファイルにあるもの。
- Windows 11 (スキーマ バージョン 29) で、データベース ファイルが空のページで、テーブルがすべて `-wal` ファイルにあるもの。
- 合成データベース: Windows 10 1803 のスキーマ、保留中の操作、クリップボードのテキスト、削除されたアクティビティと操作、未知の列と種類、破損したファイル、存在しないファイル、別の種類のファイル。

## 詳細情報 { #further-details }

- [Microsoft — Windows のアクティビティの履歴とプライバシー](https://support.microsoft.com/en-us/windows/windows-activity-history-and-your-privacy-2b279964-44ec-8c2f-e0c2-6779b07d2cbd)
- [Microsoft — KNOWNFOLDERID](https://learn.microsoft.com/en-us/windows/win32/shell/knownfolderid)
- [SQLite — ライトアヘッドログ](https://www.sqlite.org/wal.html)
- [Plaso — Windows タイムラインのパーサー](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_timeline.py)
- [Velociraptor — SQLiteHunter の ActivitiesCache 定義](https://github.com/Velocidex/SQLiteHunter/blob/master/definitions/Windows_ActivitiesCache.yaml)
- [artifacts-kb — ActivitiesCache データベース](https://artifacts-kb.readthedocs.io/en/latest/sources/windows/ActivitiesCacheDatabase.html)
- [Salt4n6 — Windows 10 タイムラインのフォレンジック アーティファクト](https://salt4n6.com/2018/05/03/windows-10-timeline-forensic-artefacts/)
- [kacos2000 — WindowsTimeline](https://github.com/kacos2000/WindowsTimeline)
