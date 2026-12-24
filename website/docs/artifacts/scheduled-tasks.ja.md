# スケジュールされたタスクのファイル { #scheduled-task-files }

## ファイルに記録される内容 { #what-the-files-record }

タスク スケジューラ 2.0 (Windows Vista 以降) は、登録されたすべてのタスクを `C:\Windows\System32\Tasks` の下に XML ファイルとして保存します。ファイル名はタスクの名前で、拡張子はありません。フォルダーの構成もタスク自体のパスと同じで、たとえば `\Microsoft\Windows\Defrag\ScheduledDefrag` は `Tasks\Microsoft\Windows\Defrag\ScheduledDefrag` になります。ファイルはバイト順マーク付きの UTF-16LE です。`schtasks /query /xml` とタスク スケジューラのコンソールも、同じ XML をエクスポートします。

各ファイルは Microsoft のタスク スケジューラ スキーマに従っています。

- **`RegistrationInfo`**: タスクの URI (名前)、作成者、説明、登録日、ソース、バージョン、ドキュメント、セキュリティ記述子です。
- **`Triggers`**: タスクが開始するタイミングです。指定した時刻、毎日・毎週・毎月のスケジュール、起動時、ログオン時、アイドル時、イベント ログのイベントの発生時、タスクの登録時、セッションの状態の変化時 (接続、切断、ロック、ロック解除)、そして Windows 8 以降の組み込みタスクでは WNF の状態の変化時があります。各トリガーには、省略可能な開始境界と終了境界 (トリガーが有効になる日時と期限が切れる日時)、繰り返し、遅延、時間制限があります。
- **`Principals`**: タスクを実行するアカウント (ユーザーまたはグループ)、そのログオンの種類と実行レベルです。
- **`Settings`**: タスクが有効かどうか、非表示かどうか、時間制限、アイドル、ネットワーク、電源、再起動の設定などです。
- **`Actions`**: 実行するものです。引数と作業ディレクトリを指定したプログラム、COM ハンドラー (クラス ID とデータ)、古いシステムでは電子メールとメッセージ ボックスがあります。

<span class="evidence-strength">この証拠から判断できること:</span> この定義のタスクがコンピューターに登録されていたと判断できます。つまり、これらのトリガーが発生すると、これらのアクションがこのアカウントで実行されます。タスクが実行されたかどうか、いつ実行されたかは、ファイルからはわかりません。

## 保存場所と収集 { #location-and-collection }

```text
C:\Windows\System32\Tasks\<folder>\<task name>
```

`Tasks` ツリー全体を、`SOFTWARE` ハイブ (その `TaskCache` キーには、各タスクのレジストリ側の情報と最終実行時刻があります) と `Microsoft-Windows-TaskScheduler/Operational` イベント ログと一緒に収集してください。ディレクトリ入力と `auto-parse` は、各 `Windows\System32\Tasks` フォルダーの下にあるすべてのファイルを読み取ります。`-d` に指定したフォルダー自体の名前が `Tasks` の場合 (コピーした `Tasks` フォルダー)、その中のすべてのファイルを読み取り、タスク名はそのフォルダーを起点にします。`-f` は、任意の場所にある 1 つのタスク ファイルまたはエクスポートされた XML ファイルを読み取ります。`Tasks` フォルダーの外では、タスクは URI で名前が付けられます。

`C:\Windows\Tasks` にあるタスク スケジューラ 1.0 の `.job` ファイルは、まだ読み取りません。

## 分析時の注意点 { #analyst-cautions }

- **登録日は、登録したプログラムが書き込んだ値です。** `RegistrationInfo/Date` は XML から取得するもので、ファイル システムの時刻ではありません。コンソールと `schtasks /create` は通常、登録した時刻を書き込みますが、インストーラーや攻撃者のツールは、この値を省略したり任意の値を書き込んだりできます。また、組み込みタスクには、Microsoft がタスクを作成したときの古い日付 (2005 年から 2010 年) が入っていることがよくあります。
- **ほとんどの時刻にはオフセットがありません。** 登録日とトリガーの境界は、XML の日付として書かれています。オフセットがない場合はコンピューターのローカル時刻で、`Z` は UTC を意味します。`-08:00` のようなオフセットが付いているものもあります。Juntei はすべての値を書かれたまま保持し、どの基準の時刻かを `RegistrationTimeZone` と、各境界の `StartBoundaryTimeZone` または `EndBoundaryTimeZone` に示します (`Local`、`UTC`、またはオフセット)。
- **トリガーはスケジュールであり、実行ではありません。** 開始境界はトリガーが有効になる日時で、タスクが登録されたよりずっと前のことも、ずっと後のこともあります。タスクが実行されたことを示すものではありません。最終実行時刻と結果は [TaskCache](taskcache.md) にあり、タスク スケジューラのログには各実行が記録されます (イベント 100、102、200、201)。
- **ファイルとレジストリの内容が一致しないことがあります。** タスク スケジューラは、各タスクのコピーを `TaskCache` に保持しています。改ざん、不完全な登録、破損の後では、タスクが一方にしかなかったり、それぞれに異なるアクションがあったりすることがあります。両方を比較してください。このコマンドと `parse-registry taskcache` のアクションの行は、`TaskName` と 0 から始まる `ActionIndex` が共通です。
- **ここでの `Hidden` はタスクの設定です。** `Settings/Hidden` が設定されたタスクは、「非表示のタスクを表示する」を選択しない限りコンソールに表示されません。多くの組み込みタスクがこの設定を使っています。TaskCache の `Hidden` は別のもので、レジストリのエントリを変更して隠されたタスクを示します。
- **名前、作成者、説明は自由なテキストです。** 組み込みタスクは、`$(@%SystemRoot%\system32\defragsvc.dll,-801)` のようなリソース文字列を使います。タスクを登録する人は誰でも任意の作成者を書き込めるため、Microsoft のタスクを装って `\Microsoft\` フォルダーに置かれたタスクもありえます。
- **URI がファイルのパスと異なる場合**は、ファイルの名前が変更されたか、別の名前でコピーされたことを意味します。`PathMatchesURI` は `false` になり、概要にそのようなタスクが表示されます。組み込みタスクの中には URI の先頭にバックスラッシュがないものがありますが、これは違いとして数えません。
- **アカウントはプリンシパルのものです。** アクションは、その `Context` が指定するプリンシパルとして実行されます。`Context` がない場合は、唯一のプリンシパルとして実行されます。`User` はそのプリンシパルのユーザーで、ユーザーがない場合はグループです (どちらかは `UserSource` に示されます)。Juntei は、`S-1-5-18` (`NT AUTHORITY\SYSTEM`) や `S-1-5-4` (`INTERACTIVE`) のような既知の SID に名前を付けます。それ以外の SID は書かれたままです。`LogonType` が `Password` の場合は、タスクの登録時にパスワードが保存されたことを意味します。`RunLevel` が `HighestAvailable` の場合、タスクはそのアカウントの最も高い権限で実行されます (管理者の場合は昇格した状態で実行されます)。
- **COM ハンドラーのアクションは DLL を実行します。** どの DLL かを調べるには、`SOFTWARE` ハイブでそのクラス ID を検索してください (`Classes\CLSID\{…}\InprocServer32`)。
- **電子メールとメッセージのアクションは古いものです。** Windows 8 以降ではサポートされていません。最近登録されたタスクにこれがあるのは珍しいことです。
- **破損していても、読み取った内容は残ります。** 途中で切れたファイルや XML が壊れたファイルからは、破損箇所の前までに読み取った値を持つレコードが作られ、`Problems` にどこで読み取りが止まったかが示されます。スキーマにない要素と属性は、`UnknownXML` に書かれたまま保持されます。タスク XML ではないファイル (空のファイル、別の種類の XML) は、読み取らなかったファイルとして出力に名前が示され、概要で数えられます。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-file scheduled-tasks <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Windows\System32\Tasks folders (or read a copied Tasks folder)
  -f, --file <FILE>      Parse one task file or exported task XML

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file scheduled-tasks -d evidence/ -o scheduled-tasks.csv
juntei parse-file scheduled-tasks -d evidence/ -t jsonl | jq 'select(.Hidden == true)'
juntei parse-file scheduled-tasks -f exported-task.xml -t json
```

既定のファイル形式は CSV です。`-t csv`、`-t json`、`-t jsonl` を指定して `-o` を指定しない場合、レコードは標準出力に書き込まれます。どちらも指定しない場合は、概要だけが表示されます。概要には、タスク (無効なタスクと非表示のタスクの数を含む)、種類別のアクションとトリガー、タスクを実行するアカウント、URI がパスと異なるタスク、`\Microsoft\` 以外の各タスクが実行するものが表示されます。既存の出力を上書きするには `-C` を追加してください。`-C` を指定しても、入力ファイルの上に出力が書き込まれることはありません。

Juntei は、**アクションごとに 1 つのレコード**を、タスクごとにパスの順で書き込みます。アクションが 3 つあるタスクからは 3 つのレコードが作られ、アクションのないタスクからも 1 つのレコードが作られます。各レコードにはタスク全体の情報が含まれるため、コマンド、アカウント、設定で絞り込むだけで、結合しなくてもタスクが見つかります。また、行は TaskCache の行と対応します。トリガーは `Triggers` に `Every 2 weeks on Monday and Friday from 2024-03-04T22:30:00-05:00` や `At logon of any user, delay 30 seconds` のような文として入り、`TriggerDetails` にはすべての内容が入ります。

読み取りには上限があります。8 MiB を超えるファイルは読み取りません。1 つのファイルから読み取るのは、要素 65,536 個、深さ 128 階層、トリガー、アクション、プリンシパルそれぞれ 256 個、そして 1 個あたり 16,384 文字までの未知の要素 256 個までです。文書型宣言は使用せず、エンティティは決して展開しません。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `RegistrationDate` | 書かれたままの `RegistrationInfo/Date` です。タスクにない場合は空です。ファイル システムの時刻ではなく、タスクがいつ作成されたかの証明にもなりません。 |
| `RegistrationTimeZone` | 日付の基準です。`Local` (オフセットなし、コンピューターのローカル時刻)、`UTC`、またはオフセット (`+09:00`) です。値が日付でない場合は空です。 |
| `TaskName` | `Tasks` フォルダーの下でのタスクのパスです (`\Microsoft\Windows\Defrag\ScheduledDefrag`)。`Tasks` フォルダーの外では URI です (URI がない場合はファイル名)。 |
| `Enabled`, `Hidden` | タスクの `Settings/Enabled` と `Settings/Hidden` です。ファイルに記載がない場合は、スキーマの既定値 (有効、非表示ではない) になります。値が true でも false でもない場合は空です。 |
| `ActionIndex` | タスク内でのアクションの位置で、0 から始まります。アクションのないタスクでは空です。 |
| `ActionCount` | タスクにあるアクションの数です。 |
| `ActionType` | `Exec`、`ComHandler`、`SendEmail`、`ShowMessage` のいずれかです (これ以外の名前は、破損したファイルや作られたファイルにだけ現れ、`Problems` に記録されます)。 |
| `Command`, `Args`, `WorkingDirectory` | プログラム アクションのコマンド、引数、作業ディレクトリで、書かれたままです。環境変数は展開しません。 |
| `COM-ClassID` | COM ハンドラーのクラス ID です。 |
| `ActionData` | COM ハンドラーのデータ (要素を含む場合は書かれたままの XML)、電子メールの `From -> To: Subject`、またはメッセージの `Title: Body` です。 |
| `User` | アクションを実行するアカウントです。既知の SID には名前が付きます。 |
| `UserSource` | `Principal UserId` または `Principal GroupId` です。 |
| `LogonType`, `RunLevel` | プリンシパルのログオンの種類 (`InteractiveToken`、`Password`、`S4U`、…) と実行レベル (`LeastPrivilege` または `HighestAvailable`) です。 |
| `Triggers` | すべてのトリガーを、ファイル内の順に文章で示します。オフセットのない境界には `(local time)` が付きます。 |
| `Author`, `Description`, `URI` | 書かれたままの登録情報です。 |
| `PathMatchesURI` | URI がタスクのパスと一致するかどうかです (先頭のバックスラッシュと大文字・小文字の違いは無視します)。`Tasks` フォルダーの外で `-f` を使った場合と、URI がない場合は空です。 |
| `TaskSource`, `TaskVersion`, `Documentation` | `RegistrationInfo/Source`、`Version`、`Documentation` です。 |
| `SecurityDescriptor` | `RegistrationInfo/SecurityDescriptor` で、書かれたままの SDDL 文字列です。 |
| `Context` | アクションの `Context` が指定するプリンシパル ID です。 |
| `UserID`, `GroupID` | そのプリンシパルの、書かれたままの `UserId` と `GroupId` です。 |
| `Settings` | すべての設定を書かれたまま (`"true"`、`"PT72H"`) 示します。入れ子の設定 (`IdleSettings`、`NetworkSettings`、`RestartOnFailure`、`MaintenanceSettings`) はオブジェクトになります。 |
| `TriggerDetails` | トリガーごとに 1 つのオブジェクトです。`Type`、`ID` と書かれたままのすべての値、`StartBoundaryTimeZone` と `EndBoundaryTimeZone`、スケジュール、繰り返し、イベント トリガーの `Subscription` と `ValueQueries` が含まれます。`UserID` にはその `User` 名が付きます。 |
| `PrincipalDetails` | プリンシパルごとに 1 つのオブジェクトで、すべての値と `User` または `Group` の名前が含まれます。 |
| `ActionDetails` | レコードのアクションのすべての値です (電子メールの `HeaderFields` と `Attachments` を含みます)。 |
| `TaskData` | タスク自体の `Data` 要素です。 |
| `UnknownXML` | スキーマにない要素と属性、または別の名前空間にある要素と属性を、書かれたまま、その場所とともに示します (`Task/Settings: <Shiny>true</Shiny>`)。 |
| `Format`, `FormatVersion` | `XML` と、`<Task>` の `version` 属性です。この属性は、タスクがどのスキーマのバージョン向けに保存されたかを示します。 |
| `SourceFile` | タスク ファイルです。入力ディレクトリからの相対パス、`-f` の場合はファイル名です。 |
| `Problems` | XML のエラーと読み取りが止まった場所、日付やブール値ではない値、コマンドやクラス ID の欠落、どのプリンシパルも指していない `Context`、複数のプリンシパル、有効な UTF-16 や UTF-8 ではないテキストです。省略しないでください。 |

CSV では、テキストのリストは `; ` で連結され、詳細はコンパクトな JSON になります。JSON と JSONL は同じフィールドを保持します。`Enabled`、`Hidden`、`PathMatchesURI` はブール値、`ActionIndex` と `ActionCount` は数値、`Triggers`、`UnknownXML`、`Problems` はリスト、詳細はオブジェクトとリストで、空の値は `null` です。

## タイムラインでの扱い { #timeline-behavior }

`auto-parse` は、レコードを `Persistence/ScheduledTasks.csv` (または `.json`/`.jsonl`) に保存し、統合された `-j` タイムラインに追加します。`super-timeline` は、アクションごとに、そのタスクの `RegistrationDate` の時点で `Scheduled task registration date (as written in the task)` のイベントを 1 つ作成します。タスク名をパス、アカウントをユーザーとし、コマンドまたはクラス ID を詳細に入れます。オフセットのない日付はローカル時刻であり、`--assume-offset` が必要です。登録日のないタスクは、解析結果にだけ残ります。トリガーの境界はイベントになりません。境界はスケジュールであり、実際に起きた出来事ではないからです。

## 調査戦略 { #investigation-strategy }

1. 概要にある、`\Microsoft\` 以外のタスクが実行するコマンドのリストを読みます。次に、`\Microsoft\` 内のタスクのうち、コマンドが Windows のプログラムではないものを探します。
2. 非表示のタスク、`LogonType` が `Password` または `S4U` のタスク、`RunLevel` が `HighestAvailable` のタスク、そしてユーザーが書き込めるフォルダー (`AppData`、`ProgramData`、`Users\Public`、`Temp`) にあるコマンドや、スクリプト ホストを実行するコマンド (`powershell -enc`、`cmd /c`、`mshta`、`rundll32`、`regsvr32`、`wscript`) で絞り込みます。
3. 短い繰り返し間隔と、プログラムを動かし続けるログオン、起動、イベントのトリガーを確認します。
4. `TaskName` と `ActionIndex` で `parse-registry taskcache` の結果と比較し、その最終実行時刻と結果を確認します。
5. タスク名を、セキュリティ イベント 4698 から 4702、およびタスク スケジューラのイベント 106 (登録)、140 (更新)、141 (削除)、200 と 201 (アクションの開始と完了) と関連付けます。コマンドについては、Prefetch とプロセス作成イベントと関連付けます。

## テストしたバージョン { #tested-versions }

DFIR Artifact Museum にある Windows 10 と Windows Server 2022 のタスク ファイル (204 個すべて。そのうち 15 個は Juntei のテストに含まれています) と、すべての種類のトリガーとアクション、すべての設定、両方のバイト順の UTF-16、UTF-8、パディング、未知の要素、破損したファイルを網羅する合成ファイルを使用しています。Python の ElementTree による独立した読み取りでも、204 個の公開ファイルすべてで同じ値が得られます。

## さらに詳しい情報 { #further-details }

- [タスクスケジューラキャッシュ](taskcache.md): 各タスクのレジストリ側の情報と最終実行時刻
- [Persistence Hunter](../commands/persistence-hunter.md): タスクのアクションを、ほかの永続化の仕組みと合わせてスコア付けします
- [Microsoft: タスク スケジューラ スキーマ](https://learn.microsoft.com/en-us/windows/win32/taskschd/task-scheduler-schema)
- [Microsoft: schtasks](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/schtasks)
- [MITRE ATT&CK T1053.005 スケジュールされたタスク](https://attack.mitre.org/techniques/T1053/005/)
- [DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum)
