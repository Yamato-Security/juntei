# スケジュールされたタスクのファイル { #scheduled-task-files }

## ファイルに記録される内容 { #what-the-files-record }

タスク スケジューラ 2.0 (Windows Vista 以降) は、登録されたすべてのタスクを `C:\Windows\System32\Tasks` の下に XML ファイルとして保存します。ファイル名はタスクの名前で、拡張子はありません。フォルダーの構成もタスク自体のパスと同じで、たとえば `\Microsoft\Windows\Defrag\ScheduledDefrag` は `Tasks\Microsoft\Windows\Defrag\ScheduledDefrag` になります。ファイルはバイト順マーク付きの UTF-16LE です。`schtasks /query /xml` とタスク スケジューラのコンソールも、同じ XML をエクスポートします。

各ファイルは Microsoft のタスク スケジューラ スキーマに従っています。

- **`RegistrationInfo`**: タスクの URI (名前)、作成者、説明、登録日、ソース、バージョン、ドキュメント、セキュリティ記述子です。
- **`Triggers`**: タスクが開始するタイミングです。指定した時刻、毎日・毎週・毎月のスケジュール、起動時、ログオン時、アイドル時、イベント ログのイベントの発生時、タスクの登録時、セッションの状態の変化時 (接続、切断、ロック、ロック解除)、そして Windows 8 以降の組み込みタスクでは WNF の状態の変化時があります。各トリガーには、省略可能な開始境界と終了境界 (トリガーが有効になる日時と期限が切れる日時)、繰り返し、遅延、時間制限があります。
- **`Principals`**: タスクを実行するアカウント (ユーザーまたはグループ)、そのログオンの種類と実行レベルです。
- **`Settings`**: タスクが有効かどうか、非表示かどうか、時間制限、アイドル、ネットワーク、電源、再起動の設定などです。
- **`Actions`**: 実行するものです。引数と作業ディレクトリを指定したプログラム、COM ハンドラー (クラス ID とデータ)、古いシステムでは電子メールとメッセージ ボックスがあります。

Windows Vista 以降は、古いタスク スケジューラ 1.0 のインターフェイスを通じて登録された各タスクについて、タスク XML に加えてバイナリの `.job` ファイルも `C:\Windows\Tasks` に書き込みます。これらのタスクを登録するのは、`at.exe` や、古いインストーラーや一部のアップデーターのように古いインターフェイスを使うプログラムです。ファイル名はタスクの名前で、たとえば `At1.job` はタスク `\At1` です。この形式の仕様には、このファイルを書き込む製品バージョンとして Windows Vista、7、8、8.1、10 のものが挙げられています。形式は、Microsoft の [MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18) のセクション 2.4 に次のように記載されています。

- **固定長セクション** (68 バイト): ファイルを書き込んだ Windows のバージョン (製品バージョン)、ファイル形式のバージョン、ジョブの UUID、文字列とトリガーのオフセット、再試行とアイドルの設定、優先度、最大実行時間、そして**最後の実行**の終了コード、状態、時刻です。
- **可変長セクション**: 実行中のインスタンスの数、プログラム (アプリケーション名)、そのパラメーターと作業ディレクトリ、作成者、コメント、タスクを作成したプログラムが保存したデータ、予約データ (最後の開始エラー)、トリガー、省略可能なジョブ署名です。トリガーは、開始日と開始時刻から、1 回だけ、毎日、毎週、毎月の指定日または指定曜日、アイドル時、起動時、ログオン時にタスクを開始します。終了日、継続時間、繰り返し間隔は省略可能です。

<span class="evidence-strength">この証拠から判断できること:</span> この定義のタスクがコンピューターに登録されていたと判断できます。つまり、これらのトリガーが発生すると、これらのアクションがこのアカウントで実行されます。タスクが実行されたかどうか、いつ実行されたかは、タスク XML からはわかりません。最終実行時刻のある `.job` ファイルからは、タスク スケジューラ サービスが最後にそのタスクを開始したのがそのローカル時刻であることと、そのときの状態と終了コードがわかります。それより前の実行は残りません。

## 保存場所と収集 { #location-and-collection }

```text
C:\Windows\System32\Tasks\<folder>\<task name>
C:\Windows\Tasks\<task name>.job
```

`System32\Tasks` ツリー全体と `Windows\Tasks` の `.job` ファイルを、`SOFTWARE` ハイブ (その `TaskCache` キーには、各タスクのレジストリ側の情報と最終実行時刻があります) と `Microsoft-Windows-TaskScheduler/Operational` イベント ログと一緒に収集してください。ディレクトリ入力と `auto-parse` は、各 `Windows\System32\Tasks` フォルダーの下にあるすべてのファイルと、各 `Windows\Tasks` フォルダーの直下にある `.job` ファイルを読み取ります。`Windows\Tasks` にある `SA.DAT` (サービスの状態ファイル) と `desktop.ini` は、タスク ファイルではありません。`-d` に指定したフォルダー自体の名前が `Tasks` の場合 (コピーした `Tasks` フォルダー)、その中のすべてのファイルを読み取り、タスク名はそのフォルダーを起点にします。その直下にある `.job` ファイルは `.job` ファイルとして読み取ります。`-f` は、任意の場所にある 1 つのタスク ファイル、`.job` ファイル、またはエクスポートされた XML ファイルを読み取ります。`Tasks` フォルダーの外では、タスクは URI で、`.job` ファイルはファイル名から `.job` を除いたもの (`\At1`) で名前が付けられます。各ファイルは内容で判別して読み取ります。`.job` という名前で保存されたタスク XML は XML として、別の名前の `.job` ファイルは `.job` ファイルとして読み取ります。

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

`.job` ファイルについては、次の点に注意してください。

- **`.job` ファイルに残るのは最後の実行だけです。** 実行のたびに `LastRunTime`、`ExitCode`、`Status` が上書きされます。それより前の実行は、タスク スケジューラのイベント ログに記録されています。一度も実行されていないタスクには最終実行時刻がなく、状態は `SCHED_S_TASK_HAS_NOT_RUN` です。
- **最終実行時刻はローカル時刻です。** タイムゾーンのない SYSTEMTIME で、サービスが書き込んだときのコンピューターのローカル時刻です。`LastRunTimeZone` は `Local` です。変換する前に、その日付でのコンピューターのタイムゾーン (`SYSTEM` ハイブ) を確認し、`super-timeline` には `--assume-offset` を指定してください。Juntei は、保存されている曜日が日付と合っているかを確認し、合わない場合は報告します。
- **終了コードは最後の実行のものです。** `ExitCode` は、最後の実行が終わっている場合 (`SCHED_S_TASK_READY`) はプログラムの終了コードです。実行中の場合や、タスクが一度も実行されていない場合は、何も示しません。プログラムを開始できなかったエラーも終了コードとして渡されます。`Status` はタスクの状態で、準備完了、実行中、無効、未実行、強制終了 (実行が止められた)、またはそのほかの `SCHED_S_*` か `SCHED_E_*` の値です。`JobDetails.StartError` には最後の開始エラーが入ります。名前のある値は、`SCHED_S_TASK_RUNNING (0x00041301)` のように名前付きで表示されます。
- **`.job` ファイルには実行アカウントがありません。** アカウントはファイルではなくサービスが保存するため、`User` は空です。`Author` は、タスクを作成したプログラムが書き込んだ自由なテキストです (多くの場合、タスクを作成したユーザーです)。同じ名前のタスク XML にアカウントがあります。
- **同じタスクが 2 回現れることがあります。** 1.0 のインターフェイスを通じて登録されたタスクには、`.job` ファイルとタスク XML の両方があります。両方のレコードの `TaskName` は同じ (`\At1`) で、`Format` で区別できます。XML にはアカウントと登録情報が、`.job` ファイルには最後の実行があります。タスク XML のない `.job` ファイルがある場合やその逆の場合は、一方が削除されたか、コピーして置かれた可能性があります。
- **署名は検証しません。** Windows は、所有者の SID、UUID、プログラムのハッシュで `.job` ファイルに署名することがあります。署名は `JobDetails.Signature` に保持されますが、そのコンピューターの鍵がなければ検証できません。
- **未定義のフラグ ビットは珍しくありません。** Windows が書き込むファイルでは、仕様に名前のないタスク フラグのビットが立っていることがあります。plaso の Windows 7 のテスト ファイルでは `0x20800000` が立っています。これらは `Settings.UndefinedFlags` に保持され、それだけでは改ざんの兆候ではありません。
- **オフセットと長さは検証します。** すべてのオフセット、文字列の長さ、トリガーの数を、ファイルと照らし合わせて確認します。破損したファイルからは、読み取れたものが残ります。ファイルの終わりを越える文字列は読み取れる部分が残り、トリガーの前のデータが読み取れない場合はオフセットからトリガーを探し、デコードするトリガーは 256 個までです。未知の製品バージョンやファイル バージョン、トリガーの種類、優先度は `Problems` に報告され、それでもファイルは読み取ります。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-file scheduled-tasks <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Windows\System32\Tasks folders and Windows\Tasks\*.job files (or read a copied Tasks folder)
  -f, --file <FILE>      Parse one task file, .job file or exported task XML

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file scheduled-tasks -d evidence/ -o scheduled-tasks.csv
juntei parse-file scheduled-tasks -d evidence/ -t jsonl | jq 'select(.Hidden == true)'
juntei parse-file scheduled-tasks -f exported-task.xml -t json
juntei parse-file scheduled-tasks -f At1.job -t json
```

既定のファイル形式は CSV です。`-t csv`、`-t json`、`-t jsonl` を指定して `-o` を指定しない場合、レコードは標準出力に書き込まれます。どちらも指定しない場合は、概要だけが表示されます。概要には、タスク (無効なタスクと非表示のタスクの数を含む)、形式 (`.job` ファイルがある場合は、最終実行時刻のあるものの数を含む)、種類別のアクションとトリガー、タスクを実行するアカウント、URI がパスと異なるタスク、`\Microsoft\` 以外の各タスクが実行するもの (`.job` ファイルの場合は最後の実行を含む) が表示されます。既存の出力を上書きするには `-C` を追加してください。`-C` を指定しても、入力ファイルの上に出力が書き込まれることはありません。

Juntei は、**アクションごとに 1 つのレコード**を、タスクごとにパスの順で書き込みます。アクションが 3 つあるタスクからは 3 つのレコードが作られ、アクションのないタスクからも 1 つのレコードが作られます。各レコードにはタスク全体の情報が含まれるため、コマンド、アカウント、設定で絞り込むだけで、結合しなくてもタスクが見つかります。また、行は TaskCache の行と対応します。トリガーは `Triggers` に `Every 2 weeks on Monday and Friday from 2024-03-04T22:30:00-05:00` や `At logon of any user, delay 30 seconds` のような文として入り、`TriggerDetails` にはすべての内容が入ります。`.job` ファイルにはプログラムが 1 つしかないため、レコードは 1 つです。アプリケーション名が `Command`、パラメーターが `Args`、コメントが `Description` になり、トリガーはタスク XML のトリガーと同じ言い回しで示されます (`Every 3 days from 2024-03-05T09:00:00 (local time)`)。

読み取りには上限があります。8 MiB を超えるファイルは読み取りません。1 つのファイルから読み取るのは、要素 65,536 個、深さ 128 階層、トリガー、アクション、プリンシパルそれぞれ 256 個、そして 1 個あたり 16,384 文字までの未知の要素 256 個までです。文書型宣言は使用せず、エンティティは決して展開しません。`.job` ファイルは、トリガー 256 個と、その後ろにある 4,096 バイトのデータまで読み取ります。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `RegistrationDate` | 書かれたままの `RegistrationInfo/Date` です。タスクにない場合は空です。ファイル システムの時刻ではなく、タスクがいつ作成されたかの証明にもなりません。 |
| `RegistrationTimeZone` | 日付の基準です。`Local` (オフセットなし、コンピューターのローカル時刻)、`UTC`、またはオフセット (`+09:00`) です。値が日付でない場合は空です。 |
| `LastRunTime` | `.job` ファイルの最後の実行で、書かれたまま (`2024-03-05T09:14:22.123`) のコンピューターのローカル時刻です。タスクが実行されていない場合、タスク XML の場合、値が日時でない場合は空です (生の値は `JobDetails.LastRunSystemTime` にあります)。 |
| `LastRunTimeZone` | 最終実行時刻がある場合は `Local` です。 |
| `TaskName` | `Tasks` フォルダーの下でのタスクのパス (`\Microsoft\Windows\Defrag\ScheduledDefrag`)、または `.job` ファイルの名前から `.job` を除いたもの (`\At1`) です。`Tasks` フォルダーの外では、タスク XML の URI です (URI がない場合はファイル名)。 |
| `Enabled`, `Hidden` | タスクの `Settings/Enabled` と `Settings/Hidden` です。ファイルに記載がない場合は、スキーマの既定値 (有効、非表示ではない) になります。`.job` ファイルでは、その `TASK_FLAG_DISABLED` フラグと `TASK_FLAG_HIDDEN` フラグです。値が true でも false でもない場合は空です。 |
| `ActionIndex` | タスク内でのアクションの位置で、0 から始まります。アクションのないタスクでは空です。 |
| `ActionCount` | タスクにあるアクションの数です。 |
| `ActionType` | `Exec`、`ComHandler`、`SendEmail`、`ShowMessage` のいずれかです (これ以外の名前は、破損したファイルや作られたファイルにだけ現れ、`Problems` に記録されます)。 |
| `Command`, `Args`, `WorkingDirectory` | プログラム アクションのコマンド、引数、作業ディレクトリ (`.job` ファイルではアプリケーション名、パラメーター、作業ディレクトリ) で、書かれたままです。環境変数は展開しません。 |
| `COM-ClassID` | COM ハンドラーのクラス ID です。 |
| `ActionData` | COM ハンドラーのデータ (要素を含む場合は書かれたままの XML)、電子メールの `From -> To: Subject`、またはメッセージの `Title: Body` です。 |
| `User` | アクションを実行するアカウントです。既知の SID には名前が付きます。`.job` ファイルはアカウントを記録しないため、空です。 |
| `UserSource` | `Principal UserId` または `Principal GroupId` です。 |
| `LogonType`, `RunLevel` | プリンシパルのログオンの種類 (`InteractiveToken`、`Password`、`S4U`、…) と実行レベル (`LeastPrivilege` または `HighestAvailable`) です。 |
| `Triggers` | すべてのトリガーを、ファイル内の順に文章で示します。オフセットのない境界には `(local time)` が付きます。`.job` ファイルの日付にはすべて付きます。 |
| `ExitCode` | `.job` ファイルにある最後の実行の終了コードを 16 進数で示します。`SCHED_*` の値の場合は名前も付きます。 |
| `Status` | `.job` ファイルの状態です。`SCHED_S_TASK_READY (0x00041300)`、`SCHED_S_TASK_RUNNING`、`SCHED_S_TASK_HAS_NOT_RUN`、`SCHED_S_TASK_DISABLED`、`SCHED_S_TASK_TERMINATED`、またはそのほかの値です。 |
| `Author`, `Description`, `URI` | 書かれたままの登録情報です (`.job` ファイルでは作成者とコメントで、URI はありません)。 |
| `PathMatchesURI` | URI がタスクのパスと一致するかどうかです (先頭のバックスラッシュと大文字・小文字の違いは無視します)。`Tasks` フォルダーの外で `-f` を使った場合と、URI がない場合は空です。 |
| `TaskSource`, `TaskVersion`, `Documentation` | `RegistrationInfo/Source`、`Version`、`Documentation` です。 |
| `SecurityDescriptor` | `RegistrationInfo/SecurityDescriptor` で、書かれたままの SDDL 文字列です。 |
| `Context` | アクションの `Context` が指定するプリンシパル ID です。 |
| `UserID`, `GroupID` | そのプリンシパルの、書かれたままの `UserId` と `GroupId` です。 |
| `Settings` | すべての設定を書かれたまま (`"true"`、`"PT72H"`) 示します。入れ子の設定 (`IdleSettings`、`NetworkSettings`、`RestartOnFailure`、`MaintenanceSettings`) はオブジェクトになります。`.job` ファイルでは、`ErrorRetryCount`、`ErrorRetryIntervalMinutes`、`IdleDeadlineMinutes`、`IdleWaitMinutes`、`Priority` (優先度クラス)、`MaximumRunTimeMilliseconds`、そして `FlagNames` と `UndefinedFlags` 付きの `Flags` です。 |
| `TriggerDetails` | トリガーごとに 1 つのオブジェクトです。`Type`、`ID` と書かれたままのすべての値、`StartBoundaryTimeZone` と `EndBoundaryTimeZone`、スケジュール、繰り返し、イベント トリガーの `Subscription` と `ValueQueries` が含まれます。`UserID` にはその `User` 名が付きます。`.job` ファイルでは、`Type` (`ONCE`、`DAILY`、`WEEKLY`、`MONTHLYDATE`、`MONTHLYDOW`、`EVENT_ON_IDLE`、`EVENT_AT_SYSTEMSTART`、`EVENT_AT_LOGON`)、`BeginDate`、`StartTime`、`EndDate`、`DurationMinutes`、`IntervalMinutes`、`FlagNames` 付きの `Flags`、種類に応じた `DaysInterval`、`WeeksInterval`、`DaysOfWeek`、`DaysOfMonth`、`WhichWeek`、`Months`、生の `TriggerSpecific` の値、`TriggerSize` です。 |
| `PrincipalDetails` | プリンシパルごとに 1 つのオブジェクトで、すべての値と `User` または `Group` の名前が含まれます。 |
| `ActionDetails` | レコードのアクションのすべての値です (電子メールの `HeaderFields` と `Attachments` を含みます)。 |
| `TaskData` | タスク自体の `Data` 要素、または 16 進数で示した `.job` ファイルのユーザー データです。 |
| `JobDetails` | `.job` ファイルのそのほかの内容です。`ProductVersion` と `ProductName` (ファイルを書き込んだ Windows のバージョン)、`FileVersion`、`UUID`、`ApplicationNameOffset`、`TriggerOffset`、`LastRunSystemTime` (生のフィールド)、`RunningInstanceCount`、`UserDataSize`、`StartError` と `TaskFlags` 付きの `ReservedDataSize`、`TriggerCount`、`Signature`、トリガーの後ろにあるデータが含まれます。タスク XML では空です。 |
| `UnknownXML` | スキーマにない要素と属性、または別の名前空間にある要素と属性を、書かれたまま、その場所とともに示します (`Task/Settings: <Shiny>true</Shiny>`)。 |
| `Format`, `FormatVersion` | `XML` と `<Task>` の `version` 属性 (タスクがどのスキーマのバージョン向けに保存されたか)、または `JOB` と `.job` ファイルの形式バージョン (`1`) です。 |
| `SourceFile` | タスク ファイルです。入力ディレクトリからの相対パス、`-f` の場合はファイル名です。 |
| `Problems` | XML のエラーと読み取りが止まった場所、日付やブール値ではない値、コマンドやクラス ID の欠落、どのプリンシパルも指していない `Context`、複数のプリンシパル、有効な UTF-16 や UTF-8 ではないテキストです。`.job` ファイルでは、ファイルに収まらないオフセット、長さ、数、未知のバージョン、優先度、トリガーの種類、有効でない日付と時刻、トリガーの後ろにある署名ではないデータです。省略しないでください。 |

CSV では、テキストのリストは `; ` で連結され、詳細はコンパクトな JSON になります。JSON と JSONL は同じフィールドを保持します。`Enabled`、`Hidden`、`PathMatchesURI` はブール値、`ActionIndex` と `ActionCount` は数値、`Triggers`、`UnknownXML`、`Problems` はリスト、詳細 (`JobDetails` を含む) はオブジェクトとリストで、空の値は `null` です。

## タイムラインでの扱い { #timeline-behavior }

`auto-parse` は、レコードを `Persistence/ScheduledTasks.csv` (または `.json`/`.jsonl`) に保存し、統合された `-j` タイムラインに追加します。`super-timeline` は、アクションごとに、そのタスクの `RegistrationDate` の時点で `Scheduled task registration date (as written in the task)` のイベントを 1 つ作成します。タスク名をパス、アカウントをユーザーとし、コマンドまたはクラス ID を詳細に入れます。オフセットのない日付はローカル時刻であり、`--assume-offset` が必要です。`.job` ファイルのタスクは、その `LastRunTime` の時点で `Scheduled task last recorded run (.job file)` のイベントになり、コマンド、終了コード、状態が詳細に入ります。これはタスク スケジューラ サービスが記録した実行で、最後の 1 回だけです。常にローカル時刻のため、`--assume-offset` が必要です。どちらの時刻もないタスクは、解析結果にだけ残ります。トリガーの境界と日付はイベントになりません。これらはスケジュールであり、実際に起きた出来事ではないからです。

## 調査戦略 { #investigation-strategy }

1. 概要にある、`\Microsoft\` 以外のタスクが実行するコマンドのリストを読みます。次に、`\Microsoft\` 内のタスクのうち、コマンドが Windows のプログラムではないものを探します。
2. 非表示のタスク、`LogonType` が `Password` または `S4U` のタスク、`RunLevel` が `HighestAvailable` のタスク、そしてユーザーが書き込めるフォルダー (`AppData`、`ProgramData`、`Users\Public`、`Temp`) にあるコマンドや、スクリプト ホストを実行するコマンド (`powershell -enc`、`cmd /c`、`mshta`、`rundll32`、`regsvr32`、`wscript`) で絞り込みます。
3. 短い繰り返し間隔と、プログラムを動かし続けるログオン、起動、イベントのトリガーを確認します。
4. `TaskName` と `ActionIndex` で `parse-registry taskcache` の結果と比較し、その最終実行時刻と結果を確認します。
5. タスク名を、セキュリティ イベント 4698 から 4702、およびタスク スケジューラのイベント 106 (登録)、140 (更新)、141 (削除)、200 と 201 (アクションの開始と完了) と関連付けます。コマンドについては、Prefetch とプロセス作成イベントと関連付けます。
6. `.job` ファイルは、古いインターフェイスを通じて登録されたタスク (`at` のジョブや古いインストーラー) を示します。同じ `TaskName` のタスク XML と比較します。

## テストしたバージョン { #tested-versions }

DFIR Artifact Museum にある Windows 10 と Windows Server 2022 のタスク ファイル (204 個すべて。そのうち 15 個は Juntei のテストに含まれています) と、すべての種類のトリガーとアクション、すべての設定、両方のバイト順の UTF-16、UTF-8、パディング、未知の要素、破損したファイルを網羅する合成ファイルを使用しています。Python の ElementTree による独立した読み取りでも、204 個の公開ファイルすべてで同じ値が得られます。

`.job` ファイルは、plaso のテスト データにある Windows 7 のファイル (`wintask.job`) と、Windows Vista、7、8、8.1、10 の製品バージョンで仕様から作成した合成ファイルを使用しています。合成ファイルは、すべてのフィールド、すべての種類のトリガー、状態コード、ジョブ署名、破損したファイルを網羅しています。Python の `struct` モジュールによる独立した読み取りでも、すべてのファイルで同じ値が得られ、`wintask.job` からは plaso のテストが期待する値が得られます。互換性のあるライセンスで公開されているほかの `.job` ファイルは見つからなかったため、Windows Vista、8、8.1、10 が書き込んだファイルはテストしていません。

## さらに詳しい情報 { #further-details }

- [タスクスケジューラキャッシュ](taskcache.md): 各タスクのレジストリ側の情報と最終実行時刻
- [Persistence Hunter](../commands/persistence-hunter.md): タスクのアクションを、ほかの永続化の仕組みと合わせてスコア付けします
- [Microsoft: タスク スケジューラ スキーマ](https://learn.microsoft.com/en-us/windows/win32/taskschd/task-scheduler-schema)
- [Microsoft: MS-TSCH セクション 2.4、.JOB ファイル形式](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18)
- [Microsoft: タスク スケジューラのエラー定数と成功定数](https://learn.microsoft.com/en-us/windows/win32/taskschd/task-scheduler-error-and-success-constants)
- [plaso: Windows タスク スケジューラのジョブ ファイル パーサー](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/winjob.py)
- [Microsoft: schtasks](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/schtasks)
- [MITRE ATT&CK T1053.005 スケジュールされたタスク](https://attack.mitre.org/techniques/T1053/005/)
- [DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum)
