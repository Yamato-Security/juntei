# Windows レジストリ ハイブ { #windows-registry-hives }

## レジストリ ハイブとは { #what-registry-hives-are }

Windows レジストリは、システムとユーザーの設定をバイナリのハイブ ファイルに保存します。キーはツリー構造をなし、キーの下の値には型付きのデータが入ります。レジストリのアーティファクトからは、永続化、インストールされたソフトウェア、サービス、アカウント、ネットワーク設定、ユーザーの活動、セキュリティ設定など、Windows の状態のほぼすべてがわかります。

Juntei の汎用リーダーは、どのプライマリ ハイブもデコードし、トランザクション ログを再生し、破損を報告します。また、削除済みのセルや空きセル、セル スラック、残存データ、ログ再生前の状態、トランザクション ログにだけ残るレコードを復元できます。

<span class="evidence-strength">この証拠から判断できること:</span> ハイブ内に、そのキーや値の状態が存在した、または復元可能な形で残っていました。キーの最終書き込み時刻が示すのは、キーが変更されたことです。どの値を変更したか、理由は何かまでは分かりません。

## 主なハイブと場所 { #common-hives-and-locations }

| ハイブ | 一般的なパス | 証拠の例 |
|---|---|---|
| `SYSTEM` | `C:\Windows\System32\config\SYSTEM` | サービス、ドライバー、コントロール セット、ホスト名、マウントされたデバイス、ShimCache |
| `SOFTWARE` | `C:\Windows\System32\config\SOFTWARE` | インストールされたソフトウェア、TaskCache、プロファイル、Windows の設定 |
| `SAM` | `C:\Windows\System32\config\SAM` | ローカル アカウントとアカウントのメタデータ |
| `SECURITY` | `C:\Windows\System32\config\SECURITY` | ローカル セキュリティ ポリシーとシークレットのメタデータ (読み取れる範囲はアクセス権による) |
| `DEFAULT` | `C:\Windows\System32\config\DEFAULT` | 既定のシステム プロファイルの設定 |
| `NTUSER.DAT` | `C:\Users\<user>\NTUSER.DAT` | ユーザー設定、Run キー、RecentDocs、アプリケーションの活動 |
| `UsrClass.dat` | `%LOCALAPPDATA%\Microsoft\Windows\UsrClass.dat` | シェル クラス、COM とユーザーのシェル操作 |
| `Amcache.hve` | `C:\Windows\AppCompat\Programs\Amcache.hve` | アプリケーションのインベントリ (内容を解釈した出力には `parse-registry amcache` を使用) |

隣にある `.LOG`、`.LOG1`、`.LOG2` ファイルも収集してください。Windows の実行中にコピーしたハイブはダーティな場合があります。トランザクション ログには、コミット済みでもプライマリ ファイルにはまだ反映されていない状態が含まれています。

## 分析時の注意点 { #analyst-cautions }

- キーの最終書き込みタイムスタンプは、個々の値ではなく**キー**に対するものです。
- 通常、レジストリの値には独自のタイムスタンプがありません。
- `CurrentControlSet` は、`SYSTEM\Select` によって解決される、アナリストと Windows が使う別名です。実際に保存されているキーではありません。
- 削除されたレコードは、一部しか残っていない、古い、複数の復元元で重複している、上書きされている、といった場合があります。
- トランザクション ログにだけあるレコードは、過去の状態や途中の状態を示します。報告では `RecoveredFrom` (どこから復元したか) を説明してください。
- `absent_value` の結果は、照会したキーは存在するものの、解析した状態にはその値がないことを意味します。その値が一度も存在しなかったことを証明するものではありません。
- 文字列、パス、コマンドラインは設定であり、設定された動作が実行された証拠ではありません。
- 適用できるログがないダーティ ハイブでは、最新の状態が欠けていたり、古い状態が見えたりすることがあります。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-registry read <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find primary registry hives
  -f, --file <FILE>      Parse one hive
      --log1 <FILE>      Supply first transaction log explicitly
      --log2 <FILE>      Supply second transaction log explicitly
      --no-logs          Intentionally read the primary file without replay

Filtering:
  -k, --key <PATH>             Exact key (case-insensitive)
      --key-regex <REGEX>      Key-path regular expression
      --value <NAME>           Exact value name ("" is default)
      --value-regex <REGEX>    Value-name regular expression
      --data-regex <REGEX>     Rendered-data regular expression
      --timeline-start <DATE>  Key last-write lower bound
      --timeline-end <DATE>    Key last-write upper bound
      --recover-deleted        Recover deleted and transaction-history records

Output:
  -o, --output <FILE>       Save CSV/JSON/JSONL
  -t, --output-type <TYPE>  csv, json, or jsonl
      --raw-data            Include exact bytes for every value
      --qword-as-filetime   Also render REG_QWORD as FILETIME
```

```bash
# Inspect one persistence key
juntei parse-registry read -f NTUSER.DAT \
  -k 'Software\Microsoft\Windows\CurrentVersion\Run' -o run.csv

# Search allocated and recoverable values for a path/name
juntei parse-registry read -f SYSTEM --recover-deleted \
  --data-regex 'powershell|cmd\.exe|users\\public' -t jsonl

# Show raw and decoded data for forensic validation
juntei parse-registry read -f SOFTWARE --raw-data -o software.jsonl -t jsonl
```

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `Host` | 利用できるシステムの情報から求めたホスト名。Juntei が確実に特定できない場合は空です。 |
| `HiveType` | 検出されたハイブの種類 (`SYSTEM`、`SOFTWARE`、`NTUSER.DAT` など)。パスの解釈に使います。 |
| `SourcePath` | 入力ハイブそのもの。ディレクトリ モードで複数のホストやユーザーのハイブをまとめて読み取る場合に欠かせません。 |
| `RecordType` | `key`、`value`、`default_value`、または `absent_value`。値がないという結果は、その照会と解析した状態についてだけ言えることです。 |
| `KeyPath` | ハイブのルートからのパス。`[unknown]` は、削除された親キーをたどれなかった部分を示します。 |
| `KeyLastWrittenUTC` | キー全体の最終更新日時。どの値が変更されたかはわかりません。 |
| `ValueName` | 値の名前。既定の (名前のない) 値の場合は空です。 |
| `ValueType` | レジストリの型 (`REG_SZ`、`REG_DWORD`、`REG_BINARY` など)。型によって解釈が変わります。 |
| `ValueData` | 型に応じて表示した値。複数文字列の値は、JSON ではリストのままです。 |
| `DataSize` | 値に記録されているサイズ。生のバイト列や `Problems` と比べてください。 |
| `ValueDataRaw` | デコードに失敗した場合、または `--raw-data` を指定した場合の、正確なバイト列。検証のために保存してください。 |
| `ValueU64` | DWORD/QWORD の数値全体。JavaScript で精度が失われない表現です。 |
| `ValueFiletimeUTC` | QWORD を FILETIME として表示したもの (オプション)。キーのスキーマで FILETIME と決まっている場合にだけ意味があります。 |
| `AllocationStatus` | `allocated`、`deleted_complete`、`deleted_partial`、`residual_value_only`、または `transaction_log_recovered`。信頼度を左右します。 |
| `RecoveredFrom` | `free_cell`、`cell_slack`、`remnant_data`、`before_replay`、または `SYSTEM.LOG1#1234` などのログ エントリ。 |
| `TransactionLogStatus` | このレコードとハイブについての `clean`、`replayed`、`unchanged`、または `not_applied`。 |
| `LogsApplied` | Juntei が再生したトランザクション ログのファイル名。報告書に記録してください。 |
| `Problems` | 破損、欠けているセル、型の不一致、たどれないリストや親キー、その他の制約。 |

## 復元状態の解釈 { #recovery-status-interpretation }

| ステータス | 意味 |
|---|---|
| `deleted_complete` | 削除されたキーまたは値が、既知のパスとデータをすべて保ったまま復元されました。それでも過去の状態であり、現在有効な状態ではありません。 |
| `deleted_partial` | パス、値リスト、値、データの一部が上書きされたか、読み取れません。再利用されたセルの内容で欠けた部分を埋めないでください。 |
| `residual_value_only` | 値は残っていますが、キーの情報が十分ではありません。`KeyPath` がない場合があります。 |
| `transaction_log_recovered` | ログ再生前の状態またはログ内のバージョンにだけ存在し、現在の割り当て済みレコードにも空きレコードにも存在しない状態です。 |

## 調査戦略 { #investigation-strategy }

1. 調べるキーが決まっている場合は、そのキーを正確に指定して始めます。手がかりを探すときは、正規表現やデータの検索を使います。
2. 内容を見る前に、`TransactionLogStatus`、`AllocationStatus`、`RecoveredFrom`、`Problems` を確認してください。
3. データは、そのキーについて文書化されたスキーマに従って解釈します。`REG_BINARY` は、それ自体では意味がわかりません。
4. 設定を、実行時の証拠 (イベント ログ、Prefetch、SRUM、サービスやタスク) と照合します。
5. 新しいフィールドや解釈が分かれるフィールドについては、生データを保存してください。

## さらに詳しい情報 { #further-details }

- [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser)
- [Maxim Suhanov によるレジストリ形式の仕様](https://github.com/msuhanov/regf)
- [yarp レジストリ パーサー](https://github.com/msuhanov/yarp)
- [libyal libregf](https://github.com/libyal/libregf)
- [Microsoft: レジストリ値の型](https://learn.microsoft.com/en-us/windows/win32/sysinfo/registry-value-types)
