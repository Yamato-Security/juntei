# WMI リポジトリ { #wmi-repository }

**どのようなイベントをきっかけに、どのコマンドやスクリプトを実行する設定になっていたか？**

Windows Management Instrumentation（WMI）では、条件を満たすと特定の処理を行うように設定できます。たとえば、サービスの状態が変化したときにメッセージをログに記録できます。再起動後も設定が残るため、条件、処理内容、アカウントを併せて調べ、正規の設定かどうかを判断します。

**インデックスにサブスクリプションが残っていても、有効だったことや実行されたことは証明できません。**

## 整合性のあるコピーを取得する { #collection }

同じコンピューターの同じスナップショットから、データ ファイル、インデックス、取得できるすべてのマッピング ファイルを同じフォルダーに保存します。読み取り可能なマッピングが少なくとも 1 つ必要です。取得時点が異なると、同じ番号が別のページを指す可能性があります。リポジトリを再構築せず、コピーを解析してください。

```text
Windows\System32\wbem\Repository\
├── OBJECTS.DATA
├── INDEX.BTR
├── MAPPING1.MAP
├── MAPPING2.MAP
└── MAPPING3.MAP
```

## Juntei での解析 { #parsing }

`-d` で再帰的に検索し、`-f` でデータ ファイルを 1 つ指定します。入力が既知の 1 台分の場合にのみ `--computer` を指定します。`-o` なしで `-t` を指定すると標準出力に書き出します。ファイル出力の既定は CSV です。改行を含むスクリプトを扱う場合は JSONL が便利です。

```bash
juntei parse-file wmi-repository -d evidence/ -o wmi.csv
juntei parse-file wmi-repository -f Repository/OBJECTS.DATA --computer LAB01 -o wmi.jsonl -t jsonl
juntei auto-parse -d evidence/ -o parsed/ -j combined.jsonl
```

`auto-parse` → `parsed/<host>/Persistence/WMIRepository.csv` · `WMIRepository-logs.txt`

## サブスクリプションを追跡する { #subscriptions }

まず `Binding` の行を見ます。同じホストの同じソース ファイル内で、`FilterRecordID` と `ConsumerRecordID` をそれぞれ `RecordID` と照合します。フィルターは監視条件、コンシューマーは実行する処理を示します。監視対象とサブスクリプションの保存先は別の名前空間の場合があります。

```bash
jq -c 'select(.RecordType == "Binding") | {SourceFile, RecordID, FilterRecordID, ConsumerRecordID}' wmi.jsonl
```

`tests/wmi_repository_cli.rs` · `LAB01` · `root\Lab`

| `RecordType` | `RecordID` | フィールド |
| --- | --- | --- |
| `Binding` | `9.108` | `FilterRecordID = 6.106` · `ConsumerRecordID = 7.107` |
| `Filter` | `6.106` | `EventNamespace = root\Other` · `Query = SELECT * FROM Example` |
| `Consumer` | `7.107` | `Name = Viewer` · `ScriptingEngine = Demo` |

`Resolved` · `Unresolved` · `Ambiguous` · `MissingReference` · `UnsupportedReference`

参照先が欠落している場合、リモートの場合、一意に特定できない場合、未対応の形式の場合も元の参照文字列が残ります。収集漏れの可能性もあります。名前が似ているだけのレコードや、別のコピーにあるレコードを関連付けないでください。

作成者として個人の代わりに管理者グループが記録される場合があります。作成者、実行時のアカウント、ログオン中のユーザーが一致するとは限りません。

処理内容を正規のソフトウェア一覧と照合します。登録の記録は WMI Activity ログや Sysmon イベント 19～21 で探します。実行の裏付けには Security 4688 や Sysmon 1 などのプロセス作成記録を別途確認します。抽出したスクリプトは実行しないでください。

## 出力フィールド { #fields }

| フィールド | 読み方 |
| --- | --- |
| `RecordType`, `State` | 行の種類とデコード状態。クラスは構造を定義し、インスタンスは値を保持します。 |
| `Comp`, `CompSource` | ホスト名とその取得元。自動解析ではホストを特定した方法を記録し、不明な場合は空欄になります。 |
| `User`, `UserSource`, `CreatorSID` | 作成者の SID と、判明した場合は既知の名前。解決できない場合は SID がそのまま残ります。 |
| `Namespace`, `NamespaceSource`, `ChildNamespace` | 名前空間、特定の根拠、名前空間エントリが示す子の完全なパス。 |
| `NamespaceOwnerSID`, `NamespaceDACL` | 名前空間のセキュリティ記述子の所有者と、記録順の随意アクセス制御エントリ。アクセス マスクは WMI の権限を表す数値です。元のバイト列はプロパティに残ります。 |
| `Class`, `SuperClass`, `Name` | クラス、親クラス、存在する場合はインスタンス名。 |
| `EventNamespace`, `QueryLanguage`, `Query`, `EventAccess` | イベントの監視先、クエリ言語、監視条件、フィルターで指定したアクセス制限。 |
| `ExecutablePath`, `CommandLineTemplate` | 記録された実行ファイルとコマンド テンプレート。引数には実行時に置き換わる部分が含まれることがあります。 |
| `ScriptingEngine`, `ScriptFileName`, `ScriptText` | スクリプト エンジン、参照先のファイル、埋め込みスクリプト。ファイル名だけでは内容は分かりません。 |
| `Filter`, `Consumer`, `MaintainSecurityContext` | フィルターとコンシューマーの元の参照パス、およびセキュリティ コンテキストを維持するかどうか。 |
| `FilterStatus`, `FilterRecordID`, `ConsumerStatus`, `ConsumerRecordID` | 各参照の解決結果と、一意に特定できた場合のローカル レコード ID。 |
| `ClassTimeUTC`, `InstanceTime1UTC`, `InstanceTime2UTC` | UTC のヘッダー時刻です。作成時刻ではありません。[タイムラインでの扱い](#timeline-behavior)を参照してください。 |
| `Properties` | クラスの場合は宣言されたプロパティの型、インスタンスの場合は型を保持した値です。CSV では 1 セル内に JSON 形式で格納します。`CIMObjectOffset` はデータ領域内の位置です。埋め込みオブジェクトは再帰的にはデコードしません。 |
| `SourceFile`, `IndexFile`, `MappingFile`, `MappingGeneration` | ソースの相対パスと同じフォルダーにある関連ファイルの名前。読み取り可能な最新世代のマッピングを選択します。 |
| `IndexKey`, `IndexPage`, `RecordID` | インデックス パス、論理インデックス ページ、オブジェクトの識別子（論理ページ番号とエントリ ID）。識別にはソース ファイルも含めます。 |
| `LogicalPage`, `Offset`, `Size` | オブジェクトの論理ページ、最初の断片の物理バイト オフセット、インデックスに記録されたバイト長。後続ページが連続しているとは限りません。 |
| `Problems` | 読み取りまたはデコード時の問題。値が存在しないと判断する前に確認します。 |

## タイムラインでの扱い { #timeline-behavior }

ヘッダー時刻は、オブジェクトを作成または変更した時刻ではありません。Windows 11 での検証では、WMI サービスの実行中に書き込まれたクラスとインスタンスに、サービスがリポジトリを開いた時刻へ書き込みごとに 100 ナノ秒を加えた値が記録されました。サービスの開始から数日後に作成したオブジェクトにも開始時刻が記録されました。`InstanceTime2UTC` はインスタンスのクラスの `ClassTimeUTC` と同じ値です。

`ClassTimeUTC` と `InstanceTime1UTC` からわかるのは、Windows がその時刻以降にオブジェクトを最後に書き込んだことだけです。そのため `super-timeline` は WMI の行をタイムラインに載せず、時刻なしとして集計します。登録の日時は WMI Activity ログや Sysmon イベント 19～21 で確認してください。

## 対応範囲と制限 { #limits }

Juntei はオブジェクトマップとインデックスマップを必ず同じファイルから読み取ります。同じ世代のコピーに違いがある場合、欠損のない組を優先し、次にデコードできたレコード数が多い組を選びます。新しい世代でオブジェクトを 1 件もデコードできない場合に限り、古い世代を試します。読み取れないマッピング ファイルがある場合も、その世代は不明で最新の可能性があるため、結果を不完全として扱います。採用したファイルと理由は `MappingFile` と `Problems` で確認できます。

コピーを比較する際には、タイムスタンプ、作成者の SID、名前空間のアクセス許可も検証します。レコード数と問題の件数が同じ場合、フィルターとコンシューマーの両方を特定できたバインドが多いコピーを優先し、次に特定できた参照先の総数を比較します。それでも差がなければ、ファイル名順で最初のコピーを選び、同点だったことを報告します。

`Indexed` は選択したインデックスから参照できることを示します。`IndexWithWarnings` はリポジトリの問題、`Partial` は一部のみデコードできた行、`Undecoded` は入力やオブジェクトを読み取れなかったことを示します。これらの状態から有効か削除済みかは判定できません。

[Persistence Hunter](../persistence-hunter/index.md#wmi_event_subscription) は削除後も残り得る文字列を別途検索します。リポジトリの再構築やページの再利用で古い記録が失われることがあります。いずれも稼働中の WMI プロバイダーに問い合わせません。

64 文字の識別子を使う Vista 世代の 2.2 形式に対応し、旧 XP 形式には対応していません。インデックスの走査量とデコード量の上限はリポジトリ ファイルのサイズに応じて増えるため、大きなサーバーのリポジトリも最後まで読み取ります。継承の深さにも上限があります。上限に達した場合は結果に記録します。

Windows 7、Windows 10 22H2、Windows 11、Windows Server 2016 および 2019 で取得したデータで検証しました。

## 詳細資料 { #further-details }

- [`parse-file wmi-repository`](../commands/execution.md#parse-file-wmi-repository) · [WMI リポジトリ](../resources/validation.md#wmi-repository)
- Microsoft Learn · [WMI](https://learn.microsoft.com/en-us/windows/win32/wmisdk/receiving-events-at-all-times) · [`__EventFilter`](https://learn.microsoft.com/en-us/windows/win32/wmisdk/--eventfilter) · [`__FilterToConsumerBinding`](https://learn.microsoft.com/en-us/windows/win32/wmisdk/--filtertoconsumerbinding)
- [Sysmon 1, 19–21](https://learn.microsoft.com/en-us/sysinternals/downloads/sysmon) · [Security 4688](https://learn.microsoft.com/en-us/windows/security/threat-protection/auditing/event-4688)
- [Joachim Metz, dtformats](https://github.com/libyal/dtformats/blob/main/documentation/WMI%20repository%20file%20format.asciidoc) · [Mandiant FLARE, python-cim](https://github.com/mandiant/flare-wmi/tree/master/python-cim) · [Sootmark WMI](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)
