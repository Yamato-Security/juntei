# Windows の通知 (wpndatabase.db) { #windows-notifications-wpndatabasedb }

## データベースの内容 { #what-the-database-records }

アプリは Windows プッシュ通知プラットフォームを使用して、トースト通知を表示したり、スタートのタイルとバッジを更新したり、raw プッシュ通知を受け取ったりします。ユーザーごとの Windows プッシュ通知ユーザー サービス (`WpnUserService_<id>`) は、これらをユーザーのプロファイル内にある SQLite データベース `wpndatabase.db` に保持します。

- `Notification`: Windows が保持している通知ごとに 1 行です。種類 (`toast`、`tile`、`badge`、`raw`。`toastCondensed` はプレースホルダーに縮約されたトーストを示します)、アプリが渡した XML ペイロード (トーストに表示されたタイトルとテキスト、起動引数、画像、ボタン)、アプリのタグとグループ、到着日時と有効期限が記録されます。
- `NotificationHandler`: プラットフォームに登録されたアプリごとに 1 行です。アプリ ID (AppUserModelID、パッケージ ファミリ名とそのアプリ、またはデスクトップ プログラムのパス)、種類、行が作成された日時と最後に変更された日時が記録されます。
- `HandlerSettings` と `HandlerAssets`: 各アプリの通知の設定とアセット。
- `NotificationData`: アプリがトーストにバインドした値。プログレス バーの値やタイトルなどです。
- `WNSPushChannel`: アプリが Windows プッシュ通知サービスで開いたクラウドのプッシュ チャネルと、その URI と時刻。
- `TimedNotification` (Windows 11) と `TransientTable`: タイマーと配信の詳細。通常は空です。
- `Metadata`: Windows がアプリごとに保持する、種類別の通知の数。

通知は、期限切れになるか、ユーザー、アプリ、またはアプリの上限によって削除されるまでテーブルに残ります。ラボの VM では、アプリが別の時刻を設定しない限り、トーストは到着の 3 日後に期限切れになりました。トーストを閉じたり削除したりすると、その行は削除されました。また、アプリごとのトーストが 20 件 (`toast:maxCount`) を超えると、Windows は最も古いトーストを `toastCondensed` の行に置き換えました。この行は ID、タグ、グループ、時刻を保持しますが、ペイロードはありません。トーストを同じタグとグループを持つトーストで置き換えると、古い行が削除され、新しい ID を持つ新しい行が書き込まれました。スケジュールされたトーストは、Windows が配信した時点で初めて書き込まれました。パッケージ化されていないデスクトップ アプリのタイルとバッジは保存されませんでした。

<span class="evidence-strength">この証拠から判断できること:</span> Windows は到着日時にアプリから通知を受け取り、その通知にはアプリが指定したテキストとアクションが含まれていました。通知が存在しても、ユーザーがそれを見た、読んだ、または操作したことは示されません。また、テキストはアプリが書いたものです。

## 保存場所と収集 { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db-wal
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db-shm
```

データベースは SQLite のライトアヘッドログ (WAL) モードで使用され、ユーザーがサインインしている間はサービスが開いたままにしています。最新の変更は、SQLite がデータベース ファイルにコピーするまでは `wpndatabase.db-wal` にしか存在しません。このコピーは、既定ではログが約 1,000 ページになった時点で行われます。ラボの VM では、テスト セッションのトーストはすべて、まだ `-wal` ファイルにしかありませんでした。必ずデータベースの隣にある `-wal` ファイルも収集してください。`-shm` ファイルはログのインデックスにすぎません。開いているファイルのファイル システムの時刻は内容より遅れていることがあるため、通知の日時をこれらの時刻で判断しないでください。ディレクトリ入力と `auto-parse` は、任意の深さにあるすべての `wpndatabase.db` を、隣にあるファイルとともに読み取ります。1 つのデータベースには `-f` を使用してください。

初期のビルドの Windows 10 は、同じフォルダーにある別のファイル `appdb.dat` に通知を保持していました。Juntei はこのファイルを読み取りません。

## アナリストへの注意事項 { #analyst-cautions }

- `ArrivalTime` は、Windows が通知を保存した日時です。ラボの VM では、アプリの呼び出しの直前と直後に記録した時刻の間に収まりました。スケジュールされたトーストでは、配信された日時です。
- `ExpiryTime` は予定された期限です。アプリの `ExpirationTime`、それがない場合は (ラボの VM では) 到着の 3 日後です。収集時点で過去の日時になっている場合は、Windows がまだその行を削除していなかったということです。
- `BootTime` は、通知が到着したときのブートを示します (`BootId`。ラボの VM では WMI が報告したブート時刻と一致した FILETIME です)。`ExpiresOnReboot` は、次回の再起動時に通知を通知センターから削除するようアプリが求めた場合に設定されます。
- ハンドラーの `HandlerCreatedTime` はアプリが初めてプラットフォームに登録した日時 (ラボの VM では、新しいアプリ ID の最初のトースト)、`HandlerModifiedTime` はその行が最後に変更された日時です。これらは UTC のテキストとして書き込まれています。ハンドラーは通知よりも長く残るため、通知が消えてからずっと後でも、アプリが通知を送ったことを示せる場合があります。
- タイトル、本文、画像は、アプリがペイロードに入れたものです。アプリ ID は、通知を表示したプログラムが選びます。ラボのテスト データがそうしているように、どのプログラムでも PowerShell の ID や架空の ID でトーストを表示できます。
- `DisplayTimestamp` は、アプリが表示用に選んだ時刻であり、通知が到着した日時ではありません。タイム ゾーンのない値は書かれたとおりに保持されます。
- `toastCondensed` の行にはテキストがありません。置き換えられた完全なトーストが、削除済みの行として残っていることがあります。
- ユーザーまたはアプリが削除した通知は、テーブルにはありません。空き領域や `-wal` ファイル内の古いページに残っている削除済みの行は、`Status` が `Deleted` の行として、信頼度と見つかった場所とともに復元されます。信頼度は通常 `Low` です。行の形には合うものの有効な時刻を持たないものは、そのことが `Problems` に記載されます。現存する行 (ID と種類が同じもの) の以前のバージョンは書き出されません。
- `HandlerSettings` のキーは Microsoft が文書化しておらず、保存されているとおりに保持されます。ラボの VM で新しく通知を送ったデスクトップ アプリでは、`s:toast` と `s:banner` が 1 に設定されていました。
- プッシュ チャネルの URI には、アプリのクラウド サービスのアクセス トークンが含まれます。機密情報として扱ってください。
- `DataVersion` は保存されているとおりに保持されます。ラボの VM では、データをバインドしたトーストの後に、Windows がすべての行でこの値を書き換えました。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-sqlite notifications <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows notification databases
                         (wpndatabase.db)
  -f, --file <FILE>      File path to one wpndatabase.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite notifications -d Users -o notifications.csv
juntei parse-sqlite notifications -f wpndatabase.db -t jsonl \
  | jq 'select(.RecordType == "Notification") | {ArrivalTime, AppID, Title, Body, Launch}'
```

既定のファイル形式は CSV です。`-t csv`、`-t json`、`-t jsonl` を指定して `-o` を指定しない場合、レコードは標準出力に書き込まれます。どちらも指定しない場合は、概要だけが表示されます。既存の出力を上書きするには `-C` を追加してください。`-C` を指定しても、データベースやその `-wal` ファイル、`-shm` ファイルの上に出力が書き込まれることはありません。

Juntei は、SQLite を使わず、データベースを変更せずに読み取り、`-wal` ファイルのコミット済みのフレームを SQLite と同じように適用します。`RecordType` 列を持つ 1 つのファイルに、次のレコードを書き込みます。

- `Notification`: `Notification` の行ごとに 1 つのレコード。ハンドラーのアプリ ID、種類、時刻と、`NotificationData` の値を含みます。
- `Handler`: `NotificationHandler` の行ごとに 1 つのレコード。通知のないアプリのものも含みます。現存する通知の数と、設定とアセットを含みます。
- `PushChannel` と `TimedNotification`: それぞれのテーブルの行ごとに 1 つのレコード。ハンドラーのアプリ ID を含みます。

その後に、復元した削除済みの行を書き込みます。ハンドラーとチャネルは数が少なく、通知と同じファイルに入れることで、各アプリのコンテキストを 1 つのテーブルにまとめられます。分けるには `RecordType` で絞り込んでください。テーブルとその列は名前で見つけるため、Windows 10 と Windows 11 のどちらのスキーマも読み取れます。解釈しない列の値は `OtherColumns` に保持されます。

ペイロードの XML は、文書型宣言を除き、サイズ、深さ、要素数の制限の範囲内で読み取ります。タイトルはテキストを持つ最初のバインディングの最初のテキスト、本文はそのバインディングの残りのテキストです。帰属表示 (attribution) として配置されたテキストは別に保持します。タイルはサイズごとのバインディングで同じテキストを繰り返すため、最初のバインディングだけを読み取りますが、テンプレートはすべて列挙します。整形式でないペイロードは、破損箇所より前に読み取った内容を保持し、`Problems` にその旨を記載します。raw 通知はアプリ独自のデータを持つため、保存されているとおりに保持し、XML としては読み取りません。

概要には、データベース数 (およびそのうち `-wal` ファイルを適用した数)、ユーザー数、スキーマのバージョン、種類別の通知数、通知のあるアプリ数、ハンドラー数、プッシュ チャネル数、復元した削除済みの行数、到着日時の範囲、時刻がまったくないレコード数、問題の数が示されます。`-wal` ファイルがない、読み取れない、または破損しているデータベースは、その旨を報告したうえで、できる限り読み取ります。`wpndatabase.db` という名前でも通知のデータベースではないファイルは、報告したうえでスキップします。ほかのデータベースは引き続き読み取ります。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `SourceFile` | 読み取ったデータベース。入力ディレクトリからの相対パス、`-f` の場合はファイル名です。 |
| `User`, `UserSource` | ユーザー。データベースのパスに含まれるプロファイル フォルダー (`ProfilePath`) です。プロファイル フォルダーの外にあるデータベースでは空です。 |
| `RecordType` | `Notification`、`Handler`、`PushChannel`、または `TimedNotification`。 |
| `Status` | `Live` は現存する行、`Deleted` は復元した削除済みの行を示します。`Uncommitted` はコミットされていないトランザクション、`InvalidWAL` は無効なログフレームに由来する行です。後者の 2 種類も出力されますが、削除件数と `super-timeline` の対象からは除外されます。 |
| `ArrivalTime`, `ExpiryTime` | 通知が到着した日時と、期限切れになる日時 (UTC)。 |
| `NotificationType` | 保存されているとおりの `toast`、`tile`、`badge`、`raw`、または `toastCondensed`。 |
| `AppID`, `HandlerType` | ハンドラーのアプリ ID と種類。種類は `app:desktop` (デスクトップ プログラム、またはそのプログラムが登録したアプリ ID)、`app:immersive` (パッケージ化されたアプリ)、`app:system` (Windows のコンポーネント) です。 |
| `Title`, `Body`, `Attribution` | ペイロードのテキスト。最初の行、改行で結合したそれ以外の行、帰属表示として配置されたテキストです。 |
| `Launch`, `ActivationType`, `Scenario` | ルート要素の `launch` 引数 (トーストをクリックしたときに開くもの、またはアプリに渡すもの)、`activationType`、`scenario` (`reminder`、`alarm`、`incomingCall` など)。 |
| `Template` | 各バインディングのテンプレートを `, ` で結合したもの。ほとんどのトーストでは `ToastGeneric`、タイルでは `TileSmall, TileMedium, TileWide` のようなサイズです。 |
| `ImageSources` | すべての画像の `src`。CSV では ` \| ` で結合します。 |
| `Actions` | 各ボタンまたはメニュー項目の `Content`、`Args` (その `arguments`)、`ActivationType`。CSV では `content (arguments)` の形式で ` \| ` で結合します。 |
| `BadgeValue` | バッジの `value`。数値またはグリフ名です。 |
| `DisplayTimestamp` | ペイロードの `displayTimestamp` (UTC)。タイム ゾーンがない場合は書かれたとおりです。 |
| `Tag`, `Group` | アプリがその通知に付けたタグとグループ (保存されているとおり)。同じタグとグループを持つ新しい通知は、古い通知を置き換えます。 |
| `NotificationData` | ペイロードの `{placeholders}` にバインドされた値 (キーごと)。 |
| `ExpiresOnReboot` | 次回のブート時に通知が削除されるかどうか。 |
| `BootTime` | `BootId`。通知が到着したブートの開始日時 (UTC) です。 |
| `HandlerCreatedTime`, `HandlerModifiedTime` | ハンドラーの行が作成された日時と最後に変更された日時 (UTC)。通知とチャネルのレコードでは、そのレコードのハンドラーの日時です。 |
| `NotificationCount` | ハンドラーのレコードで、そのハンドラーの現存する通知の数。 |
| `HandlerSettings`, `HandlerAssets` | ハンドラーのレコードで、そのハンドラーの `HandlerSettings` と `HandlerAssets` の行 (キーごと)。 |
| `WNSID`, `ParentID` | ハンドラーの `WNSId` (サンプルでは、デスクトップ プログラムは `NonImmersivePackage`、Windows のコンポーネントは `System` またはパッケージ名、パッケージ化されたアプリは空) と `ParentId`。 |
| `ChannelID`, `ChannelURI` | プッシュ チャネルの ID と URI。 |
| `ChannelCreatedTime`, `ChannelExpiryTime` | プッシュ チャネルが開かれた日時と、期限切れになる日時 (UTC)。 |
| `URL` | 時間指定の通知の `Url`。 |
| `NotificationID`, `Order` | 通知の `Id` (Windows が縮約しても保持されます) と、行のキーである `Order` (新しい行ごとに新しい値になります)。 |
| `HandlerID` | ハンドラーの `RecordId`。 |
| `ActivityID` | 通知の `ActivityId` GUID。すべてゼロの場合は空です。 |
| `PayloadType`, `DataVersion` | 保存されているとおり。 |
| `TransientTable` | 通知の `TransientTable` の行 (オブジェクトとして)。 |
| `Payload` | 保存されているとおりのペイロード。XML のテキスト、バイト順マーク付きの UTF-16 をデコードしたテキスト、またはそれ以外のバイトでは 16 進数の文字列です。 |
| `OtherColumns` | 行のうち解釈されない列とその値 (例: ハンドラーの `WNFEventName` と `ContainerSid`、プッシュ チャネルの `DeviceVersion`、時間指定の通知の `TimerEventId` と `WnfStateName`)。 |
| `Confidence`, `RecoveredFrom`, `LostColumns` | 復元された行について、テーブルとの対応付けの確かさ、レコードが見つかった場所 (ページ、オフセット、空き領域、または古い `-wal` フレーム)、値が失われた列。 |
| `Problems` | デコードできなかった値、時刻ではない時刻、ペイロードの破損、見つからないハンドラー、その他の破損。省略しないでください。 |

`ArrivalTime`、`ExpiryTime`、`BootTime` とプッシュ チャネルの時刻は FILETIME として保存されており、100 ナノ秒の精度のまま UTC で書き込まれます。ハンドラーの時刻は、SQLite が UTC で書き込むテキスト (`YYYY-MM-DD HH:MM:SS`) として保存されています。0 は未設定を意味し、フィールドは空になります。時刻ではない値はフィールドから除外され、`Problems` に記載されます。

JSON と JSONL は、同じフィールドを同じ順序で、型付きの値で保持します。数値は数値のままで、`ExpiresOnReboot` は `true` または `false`、ない値は `null` です。`ImageSources`、`Actions`、`TransientTable`、`LostColumns` はリスト、`NotificationData`、`HandlerSettings`、`HandlerAssets`、`OtherColumns` はオブジェクトで、オブジェクトのキーは保存されているとおりに保持されます。

## タイムラインでの扱い { #timeline-behavior }

`auto-parse` は、レコードを `Communication/Notifications.csv` (または `.json`/`.jsonl`) に保存し、統合された `-j` タイムラインに追加します。`super-timeline` は、設定されている時刻ごとに 1 つのイベントを作成します。

| レコード | フィールド | イベント |
|---|---|---|
| `Notification` | `ArrivalTime` | `Windows notification arrived (<type>)` |
| `Notification` | `ExpiryTime` | `Windows notification expiration (<type>, scheduled removal)` |
| `Handler` | `HandlerCreatedTime` | `Windows notification handler created (app registered for notifications)` |
| `Handler` | `HandlerModifiedTime` | `Windows notification handler last modified` (作成日時と異なる場合のみ) |
| `PushChannel` | `ChannelCreatedTime` | `Windows push notification channel created` |
| `PushChannel` | `ChannelExpiryTime` | `Windows push notification channel expiration (scheduled)` |

`<type>` は通知の種類です。到着は `recorded_activity`、ハンドラーの作成と最終変更、およびチャネルの作成は `activity_metadata`、有効期限は `configuration_metadata` です。有効期限は予定された時刻であり、実際に起きたことを表すものではありません。イベントのパスはアプリ ID です。ハンドラーの時刻は、各通知ではなく、ハンドラー自体のレコードに 1 回だけ現れます。`BootTime` と `DisplayTimestamp` からはイベントを作成しません。時刻がまったくないレコードは解析済みの出力に残り、時刻なしとして数えられます。

## 調査の進め方 { #investigation-strategy }

1. `Handler` のレコードを一覧表示し、どのアプリがいつから通知に登録されていたかを確認します。予期しないデスクトップ プログラムや、架空のように見えるアプリ ID は、詳しく調べる価値があります。
2. `Notification` のレコードを `ArrivalTime` の順に読みます。チャットやメールのプレビュー、セキュリティ製品のアラート、ブラウザの通知、リマインダー、トーストが開く起動引数がわかります。
3. `Status` が `Deleted` の行で、その後に削除された通知を確認します。`toastCondensed` の行からは、多くのトーストを送ったアプリがわかります。
4. `ExpiryTime` を収集時刻と比較します。テーブルにあるのは、まだ期限切れにも削除にもなっていない通知だけで、それもアプリごとの最新の通知に限られます。
5. アプリ自体のデータ、[SRUM](srum.md) のプッシュ通知のテーブル、イベント ログ、`AppID` に記載されたプログラムの [Prefetch](prefetch.md) で裏付けます。

## テストしたバージョン { #tested-versions }

テストには、Plaso の公開されている Windows 10 のデータベース (スキーマ バージョン 7) と、テスト用に作成したデータベースを使用しています。そのうち 2 つは、ラボの VM で PowerShell から 3 つのアプリ ID で表示した架空のトーストについて、Windows 11 ビルド 26300 (スキーマ バージョン 8) が保存した行を再現したものです。1 つは変更がまだ `-wal` ファイルにあるもの、もう 1 つは縮約、削除、チェックポイントの後のものです。合成データベースには、すべての種類の通知、特殊な値、破損したペイロード、ロールバックされたトランザクション、最小限のテーブル、別のプログラムのデータベースが含まれます。テストでは、ページを破損させたり、ファイルを途中で切ったり、ログを壊したりもします。結果は、Python の `sqlite3` モジュールと ElementTree による独立した読み取り結果、各 `-wal` ファイルのコミットされたすべての状態、Plaso のテストの値と照合し、ラボの VM では、トーストを表示した時刻とブート時刻とも照合しました。

## 詳細情報 { #further-details }

- [Microsoft — タイル、トースト、バッジのスキーマ](https://learn.microsoft.com/en-us/uwp/schemas/tiles/tiles-xml-schema-portal)
- [Microsoft — トーストのスキーマ](https://learn.microsoft.com/en-us/uwp/schemas/tiles/toastschema/schema-root)
- [Microsoft — アプリ通知のコンテンツのスキーマ](https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/app-notifications-schema)
- [Microsoft — トーストのプログレス バーとデータ バインディング](https://learn.microsoft.com/en-us/windows/apps/design/shell/tiles-and-notifications/toast-progress-bar)
- [Microsoft — ToastNotification.ExpirationTime](https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotification.expirationtime)
- [Microsoft — Windows プッシュ通知サービス (WNS) の概要](https://learn.microsoft.com/en-us/windows/apps/design/shell/tiles-and-notifications/windows-push-notification-services--wns--overview)
- [SQLite — ライトアヘッドログ](https://www.sqlite.org/wal.html)
- [Plaso — Windows のプッシュ通知のパーサー](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_push_notification.py)
- [Velociraptor — SQLiteHunter の通知サービス定義](https://github.com/Velocidex/SQLiteHunter/blob/master/definitions/Windows_Notification_Service.yaml)
- [Velociraptor — Windows.Forensics.NotificationsDatabase](https://github.com/Velocidex/velociraptor-docs/blob/master/content/exchange/artifacts/Windows.Forensics.NotificationsDatabase.yaml)
