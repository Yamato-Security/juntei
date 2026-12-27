# Persistence Hunter { #persistence-hunter }

永続化とは、再起動、サインイン、スケジュールされたトリガー、そのほかのイベントの後に、プログラムが再び実行されるようにすることです。攻撃者は、この目的に通常の Windows の設定を利用できます。多くの正規のプログラムもまったく同じ仕組みを使っているため、永続化のエントリが見つかっても、それは分析の出発点にすぎません。

`juntei persistence-hunter` は、[Hexastrike の PyrsistenceSniper](https://github.com/hexastrike/PyrsistenceSniper) を Rust でネイティブに移植したもので、131 個のチェックを備えています。PyrsistenceSniper のカタログにある 130 個のチェックに、ネイティブのスタート メニュー COM チェックを加えたものです。

各仕組みの説明、証拠の場所、検出結果の調べ方については、[131 チェックの永続化ガイド](../persistence-hunter/index.md) を参照してください。[永続化の謝辞](../persistence-hunter/acknowledgements.md) では、カタログのもとになった Python と PowerShell のプロジェクトを紹介しています。

## 使用法 { #usage }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei persistence-hunter -d <EVIDENCE> [OPTIONS]

Input:
  -d, --directory <DIR>  Evidence directory (a mounted Windows volume or a collection of hosts)
  -f, --file <FILE>      One registry hive (filesystem checks need a directory)
      --no-logs          Read dirty hives without replaying transaction logs

Filtering:
      --profile <FILE>               Replace the bundled allow/block profile with a YAML profile
      --min-severity <MIN_SEVERITY>  Minimum classification to include: info, low, medium, high [default: medium] [possible values: info, low, medium, high]
      --check <ID>                   Run only these check or ATT&CK IDs (comma separated; repeatable) [alias: --technique]

General Options:
  -h, --help         Show the help menu
      --list-checks  Show every available check and its ATT&CK technique

Analysis:
      --no-timeline  Skip MFT and event-log timestamp correlation
      --mft <FILE>   MFT to use for timestamp correlation (one host only)

Performance:
  -T, --threads <N>  Worker threads (default: logical CPU count)

Output:
  -o, --output <FILE>              Save findings to a file
  -t, --output-type <OUTPUT_TYPE>  Output type: csv (default), json, jsonl; without -o, write data to stdout [possible values: csv, json, jsonl]
      --coverage <FILE>            Save per-check coverage and errors to CSV
  -C, --clobber                    Overwrite output files

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

## 最初のスキャン { #first-scan }

```bash
juntei persistence-hunter -d evidence/ -o PersistenceHunter.csv --coverage Coverage.csv
```

証拠には、マウントした Windows ボリューム、Velociraptor の収集データ、または収集した複数のコンピューターを含むディレクトリを指定できます。分析中、コンピューターは別々に扱われ、すべての結果に `Comp` が含まれます。Windows のパスを解決するときは、収集時にエスケープされたファイル名をデコードします。

1 つのハイブの場合:

```bash
juntei persistence-hunter -f SOFTWARE -o software-persistence.csv --no-timeline
```

1 つのハイブだけでは、別のハイブやファイル システムの証拠を必要とするチェックは実行できません。結果が空であることに意味があると判断する前に、カバレッジ レポートを確認してください。

チェック ID と、その ATT&CK へのマッピングを一覧表示します。

```bash
juntei persistence-hunter --list-checks
juntei persistence-hunter -d evidence/ --check run_keys,windows_service_image_path -o focused.csv
```

`--list-checks` が表示するチェック ID か、`T1547.001` などの ATT&CK ID を指定します。`T1547` のような親 ID を指定すると、そのサブテクニックが選択されます。`--technique` は `--check` の別名です。検出結果には、各チェックのテクニック、説明、参考リンクが含まれます。

## 並列スキャン { #parallel-scans }

このコマンドは共有のワーカー プールを使用し、既定のワーカー数は論理 CPU の数です。`-T, --threads <N>` でワーカー数を指定できます。シングルスレッドでスキャンするには `-T 1` を指定します。

```bash
juntei persistence-hunter -d evidence/ --min-severity info -T 4 -o PersistenceHunter.csv
```

証拠の検出、互いに独立したチェック、ペイロードのメタデータ、MFT/EVTX のタイムライン ソースは並列で処理されます。ホストの読み込まれたレジストリ ハイブは読み取り専用で共有され、同じペイロードのメタデータのキャッシュは 1 回だけ初期化されます。収集データ全体でハイブのメモリ使用量が何倍にもならないように、ホストは 1 台ずつ読み込みます。検出結果、カバレッジ、タイムスタンプの選択、警告の順序は、スレッド数が変わっても同じです。

`auto-parse` はすでにパーサーのプロセスを並列で実行しているため、各 `persistence-hunter` 子プロセスには 1 つのワーカーを割り当てます。そちら自体の `-T` オプションは、同時に実行するパーサー プロセスの数を制御します。

## 収集する証拠 { #evidence-to-collect }

| ソース | チェックの例 |
|---|---|
| `SYSTEM` と、その横にあるトランザクション ログ | サービス、サービスの回復コマンド、LSA パッケージ、ブート設定、認証プロバイダー |
| `SOFTWARE` と、その横にあるトランザクション ログ | Run キー、Winlogon、IFEO、COM の登録、TaskCache、Office の設定 |
| 各ユーザーの `NTUSER.DAT` と `UsrClass.dat` | ユーザーの自動起動、環境変数、COM のオーバーライド、Office の設定 |
| `SAM` と `SOFTWARE` | RID の異常、隠しアカウント、ローカルの Administrators グループの異常なメンバー |
| `Windows/System32/Tasks` | スケジュールされたタスクのコマンドと COM ハンドラー、TaskCache との比較 |
| ユーザーごとのスタート メニューにある `.library-ms` ファイルと、CLSID を名前に持つフォルダー | COM のアクティベーション トリガーの候補 (対応するユーザーまたはコンピューターのクラス登録と結び付けます) |
| スタートアップ フォルダー、PowerShell プロファイル、Office テンプレート、ターミナルの設定 | ユーザーまたはシステムのトリガーで実行されるファイルとコマンド |
| WMI の `OBJECTS.DATA` | イベント コンシューマーのインスタンスと、フィルターとコンシューマーのバインディング |
| BITS の `qmgr.db` または `qmgr*.dat` | 復元された通知コマンドと所有者の SID |
| `$MFT` と関連する EVTX ファイル | 独立したタイムスタンプの関連付け |
| 参照されている実行ファイル、DLL、カタログ ファイル | SHA256 ハッシュと、参考情報としての PE/証明書のメタデータ |

レジストリのトランザクション ログは、ある場合は再生されます。`--no-logs` を指定すると、ハイブを収集したままの状態で読み取ります。再生されていないダーティ ハイブには最近の変更が含まれていない可能性があり、そのことはカバレッジに報告されます。稼働中のシステムの状態を調べるチェックには、現在のコントロール セットを使います。DSRM バックドアのチェックでは、`ControlSet001`、`ControlSet002`、`CurrentControlSet` があれば、それらも調べます。その設定が有効だと説明する前に、報告されたパスを `SYSTEM\\Select` と照合してください。そのほかの過去のコントロール セットは、個別のレジストリ パーサー コマンドで調べられます。

ハイブの読み取りでは、コンピューターごとに 1 GiB の入力上限を共有します。コンピューター全体のハイブは、ユーザーのハイブより先に読み取られます。上限に収まらない入力やトランザクション ログは、部分的なカバレッジとして名前が記録されます。ほかの読み取り可能なハイブや、ファイルに基づくチェックは続行されます。ハイブがどのハイブなのかを確定できるのは、標準のハイブの場所か、明示的に指定したエクスポートだけです。ユーザーの一時ディレクトリにあるコピーが、そのユーザーの実際のハイブの代わりに使われることはありません。SOFTWARE に記録された元のシステム ドライブは、取得したシステム ボリュームに対応付けられます。そのため、元の `C:` ボリュームを証拠用の別のドライブ名でマウントしても、ペイロードのメタデータは失われません。

`auto-parse` もハンターを実行し、各コンピューターのディレクトリ内に `Persistence/PersistenceHunter.csv` (または `.json`/`.jsonl`) を保存し、その横に `PersistenceHunter-logs.txt` を保存します。検出結果は、オプションの `-j <FILE>` SIEM タイムラインにも含まれます。自動解析では `--min-severity info` を使い、許可ルールに一致したエントリも含めて、設定の完全な一覧を残します。

## COM の登録とアクティベーション トリガー { #com-registrations-and-activation-triggers }

`scheduled_task_files` チェックは、タスク XML の `Actions Context` と、それに一致する `Principal id` を使って、各アクションのプリンシパルを選びます。グループのプリンシパルはグループのまま保持されます。その場合、どの個々のユーザーのクラス登録が使われるかは確定できません。

COM ハンドラーの候補は、ネイティブのクラス ビューと 32 ビットのクラス ビューで別々に解決されます。対象になるのは、該当するユーザーについて取得した `UsrClass.dat`/`NTUSER.DAT` と、コンピューターの `SOFTWARE` だけです。SID のプリンシパルは、取得した `ProfileList` のパスを通じて結び付けます。`HOST\user` や `DOMAIN\user` を含むアカウント名では、修飾なしの `user` プロファイルよりも、一致する `user.DOMAIN` プロファイルを優先します。ローカル ホストの別名と `.\user` では、取得したホスト名を使ってサフィックスを照合し、完全に一致するサフィックスをほかのホストの別名より優先します。修飾なしのプロファイルが候補になるのは、修飾されたプロファイルがどれも一致しない場合だけです。このような一致にはすべて、`Description` で明示的に **フォルダー名によるヒューリスティック** というラベルが付きます。アカウントの所有者やドメインのメンバーシップを証明するものではありません。あいまいな一致は未解決のまま残され、検出結果の説明とカバレッジの両方に報告されます。修飾されたプロファイルの間であいまいさがあっても、修飾なしのプロファイルへのフォールバックは行いません。この処理は `Volatile Environment` に依存しません。このキーは通常メモリ上にしかなく、レジストリ ハイブと一緒には保存されないためです。ユーザー側に同じ CLSID がある場合、コンピューター側のその CLSID の子キーはユーザー側に隠されて使われません。グループのプリンシパルではコンピューターの COM 候補を使い、その制限を検出結果の説明に残します。通常のグループ プリンシパルがあるだけでは、カバレッジが部分的になったり、エラーの概要の枠を消費したりすることはありません。

リゾルバーは `InprocServer32` と `LocalServer32` をたどり、マネージドの `CodeBase` パス (バージョンのサブキーを含む) を使い、AppID の `LocalService` を、収集した SYSTEM のサービスの `ImagePath` と結び付けます。AppID の実行ファイル名の関連付けは保持しますが、ベース名だけでは実行ファイルの完全なパスは確定できません。ローカルの `file:` CodeBase URL はデコードし、リモートの URL はアクセスせずに記録します。登録が見つからない場合は、CLSID を `ResolutionStatus: unresolved_com_class` とともに残し、パスとハッシュのフィールドは空、`Exists` は不明になります。

`start_menu_com` チェックは、ユーザーごとのスタート メニューにある `.library-ms` の XML の URL を読み取り、CLSID を名前に持つフォルダー (空のディレクトリも含む) を集めます。トリガーのパス、CLSID、候補のサーバー、レジストリ上の出所を報告します。ファイルだけを取得する方法では空のディレクトリは保存できず、ユーザー ハイブがないとユーザーごとの登録を完全には調べられません。シンボリック リンクはたどりません。これらは設定上の候補です。アーキテクチャ、昇格、UAC、ポリシー、アクティベーション コンテキストによって、登録が実際に使われるかどうかが変わることがあります。実行は、プロセス、モジュールの読み込み、そのほかの独立した証拠で裏付けてください。

## 分類とプロファイル { #classification-and-profiles }

既定の最小分類は `medium` です。同梱の許可リストに一致したエントリも含めて、すべての一覧を確認するには、次のようにします。

```bash
juntei persistence-hunter -d evidence/ --min-severity info -o all-persistence.csv
```

!!! warning "不完全な収集データをレビューするときは、すべての重大度を含めてください"
    範囲の広い許可ルールは、署名者の情報がない場合や異なる場合でも、攻撃者のコマンドに部分的に一致することがあります。アップストリームは部分一致を `LOW` に分類しますが、手動で実行するコマンドの既定のしきい値 `medium` では、これが表示されません。Windows ディレクトリの下にある悪意のあるスケジュールされたタスクが、これに該当することがあります。完全な調査には `--min-severity info` を使い、`PolicyReason`、`SignerStatus`、コマンド、ソースの証拠をあわせて確認してください。`auto-parse` は、これらのエントリをすでに残しています。

| 分類 | 意味 |
|---|---|
| `HIGH` | 設定されたブロック ルールに完全に一致しました |
| `MEDIUM` | どの許可ルールにもブロック ルールにも一致しませんでした |
| `LOW` | 許可ルールのハード条件には一致しましたが、署名者のメタデータが一致しなかったか、利用できませんでした |
| `INFO` | 許可ルールに完全に一致しました |

これらはポリシーによる分類であり、侵害の確率を測定したものではありません。既定の `MEDIUM` のエントリは、マルウェアの証拠ではありません。`INFO` は、ファイルに有効な署名があることも、攻撃者がそのファイルを悪用していないことも示すものではありません。許可ルールへの部分一致は既定のしきい値を下回るため、収集データが少ない場合や許可リストを調整する場合は、`--min-severity low` または `info` を指定してください。

`--profile profile.yaml` で YAML プロファイルを指定します。このプロファイルは、同梱のプロファイルを**置き換えます**。選択したファイル内のグローバル ルールとチェックごとのルールは組み合わされ、完全に一致したブロック ルールが 1 つでもあれば、それが優先されます。例:

```yaml
allow: []
block:
  - reason: Example known-bad command fragment
    value_matches: 'example-malicious-loader\.exe'
checks:
  windows_service_image_path:
    enabled: true
    allow:
      - reason: Organization's expected service path
        value_matches: '^C:\\Program Files\\ExampleCorp\\Agent\\agent\.exe$'
        signer: ExampleCorp
```

使用できるルールの条件は、`path_matches`、`value_matches`、`hash` (SHA256 の 16 進数 64 桁)、`not_lolbin`、`signer` (大文字と小文字を区別しない部分文字列) です。指定したハード条件はすべて一致する必要があります。署名者のメタデータは、上で説明したソフト条件です。正規表現には Rust の正規表現構文を使います。先読み・後読みと後方参照はサポートされていません。不明なチェック ID、無効な正規表現、不明なプロファイル フィールドは、ポリシーを黙って緩めるのではなく、エラーになります。

## 出力フィールド { #output-fields }

既定のファイル形式は CSV です。読みやすい JSON オブジェクトには `-t json` を、1 行に 1 オブジェクトのコンパクトな出力には `-t jsonl` を使います。`-o` を指定せずに `-t` を明示した場合は、データだけが標準出力に書き込まれ、カバレッジの警告は標準エラー出力に送られます。どちらのオプションも指定しない場合、Juntei は概要と最大 30 件の候補を表示します。

| フィールド | 解釈のしかた |
|---|---|
| `Comp`, `CheckID`, `Technique`, `MitreID` | その行がどのコンピューターの、どの永続化の仕組みを示しているか |
| `Path`, `Value` | レジストリの場所、ファイル、タスク、または復元されたレコードと、その設定内容 |
| `Description`, `References` | その仕組みが重要な理由と、詳しい情報の参照先 |
| `AccessGained` | その仕組みの通常のスコープ (`USER` または `SYSTEM`。BITS では `LOCAL_SERVICE`/`NETWORK_SERVICE` も識別できます)。特定のコマンドがその権限を得たことの証明ではありません |
| `Severity`, `PolicyReason` | プロファイルによる分類、一致したポリシーの説明、部分一致や未検証の署名者に関する但し書き |
| `SourceFile`, `RecordStatus` | 収集した正確なソース (パスは指定した入力から始まります。auto-parse からは `./HOST/...`) と、割り当て/再生/復元の状況。これをたどって元の証拠を確認してください |
| `KeyLastWrite` | レジストリの**キー**のタイムスタンプ。個々の値の日時を示すものではありません |
| `LastChange`, `ChangeSource`, `ChangeEvidence` | 独立した証拠との関連付けで得た変更日時、その根拠となったソース、関連付けが成功したかどうか |
| `ResolvedPath`, `ResolutionStatus`, `Exists` | ペイロードのパスと、オフラインでの解決結果。収集されていない証拠は `false` ではなく不明になります |
| `SHA256` | 収集したペイロードのバイト列の SHA256 (読み取れる場合) |
| `Signer`, `SignerStatus` | 参考情報としての埋め込み証明書/カタログのメタデータと、その有無。証明書の信頼性と署名の有効性は検証しません |
| `IsLolbin`, `Launcher` | 設定されたランチャーまたはペイロードが同梱の LOLBAS リストにあるかどうかと、プロキシ経由で実行されるペイロードに使われるランチャー |
| `IsBuiltin`, `IsInOS-Directory` | 一般的な Windows のコマンドとシステム ディレクトリに関する参考情報。どちらのフィールドも正当性を証明するものではありません |

`rundll32.exe` のコマンドは、DLL のペイロードを指定することがあります。Juntei は、ペイロードを解決してハッシュを計算するときも、ランチャーを保持します。収集したコンピューターの外を指す参照、存在しないドライブ、大文字と小文字を区別しない照合でのあいまいな一致、解決できない環境変数が、分析者のコンピューター上のファイルで置き換えられることはありません。

## タイムスタンプと制限事項 { #timestamps-and-limitations }

ハンターは、分析用 VM にコピーされたファイルの更新日時を、攻撃のタイムスタンプとして使いません。可能な場合は、レジストリの書き込みを Sysmon のイベント 13 と、タスクのインストールを Security の 4698 またはタスク スケジューラの 106 と、サービスのインストールを System の 7045 と、ファイルに基づく設定を元の `$MFT` のタイムスタンプと関連付けます。その根拠は `ChangeSource` に示されます。イベントによって設定の変更日時がわかっても、設定されたペイロードが実行されたことの証明にはなりません。ローカルの System イベント 6011 は、以前のコンピューター名を証明できます。ハンターは、収集したコンピューターを起点とする検証済みの名前変更の連鎖をたどります。現在の `Comp` の値はそのまま残し、元のイベントのコンピューター名と、名前変更のレコードによる証拠を `ChangeSource` に記録します。証明されていない別の名前、アーカイブされたログ、転送されたログ、別の Windows インストールは、このルールでは受け入れません。

取得した ComputerName/ActiveComputerName、TCP/IP の Hostname/NV Hostname、クライアント情報のホスト名/FQDN から、ホストの別名を得ます。これにより、DNS 名と NetBIOS 名の違いや、保留中の名前変更にも対応します。ホストの識別情報が何も取得されていない場合でも、主要なログにある名前が 1 つだけであれば、識別情報が未検証であることを明示した根拠とカバレッジの警告を付けて、日時の特定に使えます。未検証の名前が複数ある場合は、どれもホストのものとはみなしません。受け入れなかった Computer の名前は、関連付けのカバレッジの制限として報告されます。それらのチャネルは、収集済みとしてマークされたままです。

単一のコンピューターについて、別途収集した MFT を指定するには `--mft <FILE>` を使います。タイムスタンプの関連付けを省略するには `--no-timeline` を使います。`NOT_RUN`、`NOT_APPLICABLE`、`NO_ARTIFACT`、`NO_MATCH`、`REJECTED` は、`LastChange` が空である理由を示します。フィールドが空でも、そのエントリが無害である証拠にはなりません。

WMI と BITS の復元は、完全なデータベース トランザクションのパーサーではなく、範囲を限定したカービングです。復元された文字列やバインディングには、古いデータや削除されたデータが含まれることがあるため、これらのレコードはほかの証拠で裏付ける必要があります。WMI のクラス スキーマだけでは、サブスクリプションとして数えません。収集したタスク XML ファイルがない TaskCache のエントリは、確認が必要な食い違いです。ただし、トリアージの収集でそのファイルが単に含まれていないだけの可能性もあります。カタログと PE のメタデータは検証されておらず、収集データに含まれていないこともあります。ユーザー補助ファイルの置き換えのチェックは、適切な参照用の署名メタデータに依存します。カタログの証拠がないだけで、すべてのユーザー補助の実行ファイルにフラグが立つことはありません。

カバレッジは、検出結果が 0 件のチェックも含め、すべてのチェックについて記録されます。`complete` は、該当する収集済みのソースが読み取られたことを意味します。収集データが完全であることや、そのコンピューターにほかの永続化がないことを証明するものではありません。`partial`、`not_collected`、`failed`、`disabled` は、その限界を示します。`--coverage Coverage.csv` とパーサーのログは、検出結果と一緒に保管してください。

この移植版は Juntei の CSV/JSON/JSONL 形式を使います。アップストリームの Python プログラムを呼び出したり、オンラインのエンリッチメント サービスに問い合わせたり、アップストリームの HTML/XLSX の UI を再現したりはしません。

## さらに詳しい情報 { #further-details }

- [PyrsistenceSniper の実装とプロファイル](https://github.com/hexastrike/PyrsistenceSniper)
- [MITRE ATT&CK の永続化のテクニック](https://attack.mitre.org/tactics/TA0003/)
- [Microsoft: Autoruns](https://learn.microsoft.com/en-us/sysinternals/downloads/autoruns)
- [レジストリの自動起動の一覧](../artifacts/persistence.md)
- [サービス](../artifacts/services.md) と [TaskCache](../artifacts/taskcache.md)
