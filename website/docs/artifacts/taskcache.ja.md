# タスクスケジューラキャッシュ { #task-scheduler-cache }

## TaskCache とは { #what-taskcache-is }

Windows のタスク スケジューラは、`SOFTWARE` の下にレジストリ キャッシュを保持しています。このキャッシュは、タスクのパスを GUID、トリガーとリスト、プリンシパル、アクション、実行時のメタデータ、セキュリティ記述子に結び付けます。Juntei は、実行アクションと COM ハンドラー アクション、従来の電子メール アクションとメッセージ アクション、タスクのタイムスタンプ、そして通常のタスク スケジューラの画面から隠されたタスクの兆候をデコードします。

タスクは、永続化やリモート実行によく使われる仕組みです。攻撃者がタスクの XML ファイルを削除したり改ざんしたりした場合にも、レジストリ キャッシュが役立ちます。

<span class="evidence-strength">この証拠から判断できること:</span> TaskCache に、このタスクやアクションの設定があった、または残っていました。特定の実行を証明するには、実行時のフィールドと独立したログが必要です。

## 保存場所 { #locations }

```text
SOFTWARE\Microsoft\Windows NT\CurrentVersion\Schedule\TaskCache
C:\Windows\System32\Tasks\...   (task XML/files; collect separately)
```

`SOFTWARE` をトランザクション ログとともに収集し、`System32\Tasks` ツリー全体も収集してください。タスク スケジューラの Operational ログと Security イベント ログからは、作成、更新、実行の証拠も得られます。

## 分析時の注意点 { #analyst-cautions }

- 改ざん、削除、不完全な登録、破損の後では、レジストリ キャッシュとタスク XML の内容が食い違うことがあります。
- Juntei の `Hidden` は構造的な隠蔽 (該当する条件での Tree のリンクやセキュリティ記述子の欠落) を示すもので、通常の「Hidden」UI フラグが設定されただけのタスクを示すものではありません。
- Windows 7 は、タスクのアクションをキャッシュの `Actions` 値ではなく XML に保存します。そのため、Windows 7 ではアクションが空でも、それだけで疑わしいとは言えません。
- `LastRun` と `LastResult` は役に立ちますが、完全で改ざんできない実行履歴ではありません。
- `Context` が示すのは設定されたプリンシパルまたはコンテキストで、タスクを登録したユーザーではありません。
- COM ハンドラーの CLSID は、別途レジストリやファイルで解決する必要があります。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-registry taskcache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find SOFTWARE hives
  -f, --file <FILE>      Parse one SOFTWARE hive
      --log1/--log2      Supply transaction logs explicitly
      --no-logs          Do not replay logs

Filtering:
      --task <NAME>  Full task path or final task name

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
```

```bash
juntei parse-registry taskcache -f SOFTWARE -o tasks.csv
juntei parse-registry taskcache -f SOFTWARE -t jsonl \
  | jq 'select(.Hidden == true or (.Executable? | test("powershell|cmd|mshta"; "i")))'
```

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `Host`, `SourcePath` | ホストと、読み取った `SOFTWARE` ハイブ。 |
| `TaskName` | スケジューラ内の完全なパス。XML やイベント ログを調べるときの主な手がかりです。 |
| `TaskGUID` | Tree と Tasks のキャッシュ エントリを結び付ける GUID。関連付けの強力なキーです。 |
| `TaskIndex` | スケジューラが使う Tree/インデックスのメタデータ。参考情報であり、実行回数ではありません。 |
| `TaskLists` | トリガーや処理の種類を分類するキャッシュのリスト (`Boot`、`Logon`、`Plain`、`Maintenance`)。 |
| `Hidden` | 構造的に隠されたタスクを示す指標。改ざんと判断する前に、`InTree`、`InTasks`、記述子の状態を確認してください。 |
| `InTree`, `InTasks` | キャッシュの両側 (Tree と Tasks) にエントリがあるかどうか。つながりが欠けている場合は、削除、改ざん、不完全な登録を示している可能性があります。 |
| `HasSecurityDescriptor` | Tree のエントリに `SD` があるかどうか。該当するバージョンでは、これがないことがタスクが隠れる原因の 1 つになります。 |
| `TreeKeyLastWrittenUTC`, `TaskKeyLastWrittenUTC` | キャッシュの各側のキー単位の変更日時。正確な作成日時や実行日時ではありません。 |
| `ActionIndex` | タスク内のアクションの番号 (0 から)。1 つのタスクから複数の行が出力されることがあります。 |
| `ActionType` | `exec`、`com_handler`、`send_email`、`show_message` のいずれか。 |
| `Executable`, `Args`, `WorkingDirectory` | 実際に実行されるアクション。引用符、変数、相対パス、LOLBin に注意して解釈してください。 |
| `COM-ClassID`, `ActionData` | COM ハンドラーの CLSID とデータ、または従来の電子メール/メッセージのペイロード。CLSID は別途解決してください。 |
| `Context` | アクションとともにエンコードされたプリンシパルのコンテキスト (`LocalSystem`、`Author` など)。設定された ID であり、タスクを登録したユーザーではありません。 |
| `Author`, `URI`, `Description` | タスクのメタデータ。攻撃者が簡単に設定できるため、信頼の根拠にはなりません。 |
| `LastRegisteredUTC` | DynamicInfo の登録/更新日時 (ある場合)。 |
| `LastRunUTC`, `LastSuccessfulRunUTC`, `LastResult` | キャッシュされた実行日時と結果のメタデータ。Operational ログやプロセスの証拠と関連付けてください。 |
| `ActionsRaw` | デコードが不完全な場合や検証が必要な場合に使う、元のアクションのバイト列。 |
| `TransactionLogStatus`, `LogsApplied` | レジストリの復旧に関する情報。 |
| `Problems` | パスと GUID の不一致、誤った値の型、途中で切れたアクション構造、欠けている部分。 |

## 調査戦略 { #investigation-strategy }

1. まず、隠されたタスクや矛盾のあるタスクと、Microsoft 以外のパスを確認します。
2. 引数、作業ディレクトリ、環境変数の展開、COM の解決を含めて、実際に実行されるコマンドを再構成します。
3. レジストリのレコードをタスク XML と比較し、参照されている実行ファイルのハッシュとタイムスタンプを確認します。
4. `TaskName`、GUID、日時を、タスク スケジューラのイベント、Security の 4698/4702、プロセスのログ、Prefetch、MFT/USN と関連付けます。
5. 攻撃者がタスクを削除した場合は、削除されたレジストリ データや復旧したレジストリ データを検索します。

## さらに詳しい情報 { #further-details }

- [Microsoft: タスク スケジューラ スキーマ](https://learn.microsoft.com/en-us/windows/win32/taskschd/task-scheduler-schema)
- [Microsoft: タスク スケジューラ イベント ログ](https://learn.microsoft.com/en-us/windows/win32/taskschd/task-scheduler-1-0-events)
- [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser)
- [MITRE ATT&CK T1053.005 Scheduled Task](https://attack.mitre.org/techniques/T1053/005/)
