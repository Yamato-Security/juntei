# グループ ポリシー分析 { #group-policy-analysis }

ドメインを掌握した攻撃者は、グループ ポリシーを使ってすべてのコンピューターに一度に手を伸ばすことがよくあります。GPO に即時タスク、スタートアップ スクリプト、新しいローカル管理者を追加すると、その GPO が適用されるすべてのコンピューターで、次回のポリシーの更新時に実行されます。`juntei gpo-analysis` は、ドメイン コントローラーの `ntds.dit` から、SYSVOL と収集済みのコンピューターがあればそれらも使って、グループ ポリシーをオフラインで再構築します。次のことがわかります。

- 存在する GPO と変更された GPO、各設定が変更された日時とその変更が行われたドメイン コントローラー
- GPO の動作 (スケジュールされたタスク、スクリプト、ローカル グループ、サービス、レジストリ値、ユーザー権利)
- GPO のリンク先と、GPO を編集できるアカウント
- GPO の適用対象と、収集済みの各コンピューターが適用したと記録している内容
- あるソースには存在し、別のソースには存在しないもの (SYSVOL にしかない GPO、存在しない GPO へのリンク、ダーティなデータベースのトランザクション ログにしかない GPO)

[グループ ポリシーのガイド](../artifacts/group-policy-ad.md) では、証拠、すべてのテーブル、各値をどこまで信頼できるかを説明しています。

## 使用法 { #usage }

```text
Version: 1.3.1 (IIS Armageddon Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei gpo-analysis -f <NTDS.DIT> -o <DIR> [OPTIONS]

Input:
  -d, --directory <DIR>  Evidence directory: its ntds.dit databases, SYSVOL and collected computers are used
  -f, --file <FILE>      File path to one ntds.dit (the transaction logs beside it are searched as well)
      --sysvol <DIR>     SYSVOL: a Policies folder, the SYSVOL folder or a collection holding it
      --hosts <DIR>      Collected computers whose registry and Group Policy cache confirm what applied
      --no-log-replay    Read ntds.dit without replaying logs. Still search the logs for GPO GUIDs

Output:
  -o, --output <DIR>        Directory to save the tables in
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl
  -C, --clobber             Overwrite files when saving
      --affected-limit <N>  Save at most this many Affected rows per GPO (the counts in GPOs stay complete)
      --no-affected         Leave out the Affected table (the counts in GPOs stay complete)

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

## 例 { #examples }

```bash
# A domain controller's database alone
juntei gpo-analysis -f DC01/C/Windows/NTDS/ntds.dit -o gpo

# With SYSVOL and the collected computers
juntei gpo-analysis -f DC01/C/Windows/NTDS/ntds.dit --sysvol DC01/C/Windows/SYSVOL --hosts collection/ -o gpo

# A collection: the databases, SYSVOL and the computers are found in it
juntei gpo-analysis -d collection/ -o gpo -t jsonl

# A large domain: keep every count, save at most 1,000 Affected rows per GPO
juntei gpo-analysis -f ntds.dit -o gpo --affected-limit 1000
```

## 入力 { #inputs }

- `-f` は 1 つの `ntds.dit` を読み取り、対応するトランザクションログとチェックポイントを探します。
- `-d` は、ディレクトリ以下のすべての `ntds.dit` (複数ある場合は、データベースごとに出力のサブフォルダーを 1 つ作成します)、SYSVOL の GPO フォルダー (`Policies\{GUID}`。`SYSVOL_DFSR` の下にあるものも含みます)、収集済みのすべてのコンピューターを、`auto-parse` と同じ方法で見つけて読み取ります。
- `--sysvol` は、SYSVOL が別の場所にある場合にその場所を指定します。`Policies` フォルダー、`SYSVOL` フォルダー、またはそれを含むコレクションを指定できます。DFS レプリケーションのプライベート フォルダー (`DfsrPrivate`) にあるコピーも読み取り、その旨のラベルを付けます。
- `--hosts` は、コンピューターのコレクションを指定します。Juntei は、各コンピューターの `SOFTWARE` ハイブ、そのユーザーの `NTUSER.DAT`、グループ ポリシーのキャッシュ、ローカル ポリシー (`System32\GroupPolicy`) を、ハイブのトランザクション ログを再生したうえで読み取ります。

`ntds.dit` と SYSVOL が別のドライブにあっても、`auto-parse` は `Netlogon\Parameters\SysVol` に登録された SYSVOL のパスを参照します。ドメイン コントローラーの各ボリュームを含むフォルダーを指定してください。`gpo-analysis -d` は他のコピーも `Files` と `Settings` に記録し、比較から除外した理由を `Problems` に示します。比較する組み合わせを指定するには、`-f` と `--sysvol` を併用します。

ポリシーのファイルとコンピューターのグループ ポリシーの状態は、`parse-file group-policy` と `parse-registry group-policy` のパーサーで読み取ります。[グループポリシーのファイルとレジストリに残る状態のガイド](../artifacts/group-policy.md) を参照してください。

復号は一切行いません。パスワード ハッシュとデータベースの暗号化キーは読み取らず、グループ ポリシー基本設定の `cpassword` は、値を含めずに存在することだけを報告します。入力は読み取るだけで、出力ディレクトリは入力の外にある必要があります。

## 出力テーブル { #output-tables }

毎回、同じ 13 個のテーブルを `GPO-<Table>.csv` (または `.json`、`.jsonl`) として書き出します。空のテーブルも書き出します (要求に応じて省略できるのは Affected テーブルだけです)。

| テーブル | 1 行が表すもの |
|---|---|
| `GPOs` | GPO です。状態、バージョン、拡張機能、WMI フィルター、所有者、重要な各属性の最終変更時刻、リンク、適用対象の数、SYSVOL およびホストとの比較、タグを含みます。 |
| `Links` | ドメイン、OU、サイトの `gPLink` エントリです。リンク順序、有効かどうか、強制、継承のブロック、クライアントが適用するかどうか、コンテナーのリンクが最後に変更された日時を含みます。 |
| `Permissions` | GPO の DACL のエントリと、GPO の所有者です。グループ ポリシーの適用、読み取り、GPO を編集できる権限、既定以外の編集者を示します。 |
| `WMIFilters` | WMI フィルターです。名前、作成者、クエリ、時刻、そのフィルターを使う GPO を含みます。 |
| `Affected` | GPO の構成 (コンピューターの構成またはユーザーの構成) と、それが適用される (または拒否エントリによって除外される) ユーザーまたはコンピューターの組です。リンク、適用を許可するグループのつながり、WMI フィルターの推定、ホストでの確認を含みます。 |
| `Changes` | GPO、リンクしているコンテナー (`gPLink`、`gPOptions`)、WMI フィルターの属性です。レプリケーション メタデータから得た最終変更日時、バージョン、変更元のドメイン コントローラーを含みます。 |
| `Settings` | SYSVOL の GPO フォルダー、コンピューターのグループ ポリシーのキャッシュ、またはローカル ポリシーについての `parse-file group-policy` のレコードです。GPO の名前とタグを含みます。 |
| `Files` | それらのフォルダーにあるファイルです。サイズ、見つかったときの時刻、SHA-256 を含みます。 |
| `AppliedOnHosts` | 収集済みのコンピューターが、コンピューターまたはユーザーについて適用済みまたは拒否として記録している GPO です。 |
| `Orphans` | あるソースで見つかり、別のソースにはない GPO の GUID です。 |
| `TransactionLogs` | データベースの隣にあるトランザクション ログ セットのファイルです。 |
| `TransactionLogHits` | トランザクション ログで見つかった GPO の GUID です。 |
| `Problems` | 発生した問題です。データベースの状態、存在しないログ、破損したレコード、読み取れないファイルを記録します。 |

## 調査の進め方 { #investigation-workflow }

1. 最初に `GPO-Problems` を読みます。ダーティ シャットダウン状態のデータベースには、最新の変更が含まれていないことがあります。[ダーティなデータベース](#a-dirty-database) を参照してください。
2. `GPOs` を `Created`、`Changed`、`*Changed` 列で並べ替え、新しい GPO と最近変更された GPO を見つけます。`Tags` も確認します。`VersionMismatch`、`UnexpectedEditor`、`UnregisteredExtension`、`VersionZeroWithSettings`、`InTransactionLog`、`NoSysvolFolder` は確認する価値があります。
3. `Changes` で、重要な属性 (コンテナーの `gPLink`、`versionNumber`、`nTSecurityDescriptor`、`gPCMachineExtensionNames`) の変更を、それぞれの変更を行ったドメイン コントローラーとあわせてたどります。
4. `Permissions` で `UnexpectedEditor` の行を探します。GPO を編集できるものの、既定の編集者ではないアカウントです。
5. `Settings` をタグ `ImmediateTask`、`ScheduledTask`、`Script`、`LocalAdminChange`、`cpassword`、`UserRight`、`Autostart`、`DefenderPolicy` で絞り込み、`Changed` を `Changes` の時刻と比較します。
6. `Orphans` と `TransactionLogHits` で、SYSVOL、コンピューター、トランザクション ログだけが知っている GPO を探します。
7. `Affected` で GPO の適用対象を確認し、`HostEvidence` と `AppliedOnHosts`、およびコンピューターのグループ ポリシーのイベント ログ ([Hayabusa](https://github.com/Yamato-Security/hayabusa) で分析します) で裏付けます。
8. [統合タイムライン](super-timeline.md) を作成し、GPO の作成、リンクの変更、基本設定の変更をほかの証拠と並べて位置付けます。

## 解釈の限界 { #interpretation-limits }

- グループのメンバーシップ、アカウントの状態、リンクは、GPO が適用された時点ではなく、データベースのコピーの時点のものです。
- レプリケーション メタデータからわかるのは、各属性の最後の変更と、そのバージョン (変更された回数) だけです。
- コンピューターのサイトはドメイン パーティションに記録されていません。サイトのリンクは一覧にしますが解決しないため、サイトにリンクされた GPO には `Affected` の行がありません。
- ループバック処理は解決しません。ループバックの設定には、`Settings` で `Loopback` タグが付きます。
- WMI フィルターは、`Win32_OperatingSystem` と `Win32_ComputerSystem` に対する単純なクエリの場合に限り、コンピューター オブジェクトから推定します。結果にはその旨が示され、ユーザーは `Unknown` になります。推定が `Fail` の場合も行は残ります。
- セキュリティ フィルター処理では、アカウント、そのグループ (入れ子のグループとプライマリ グループを含みます)、Everyone、Authenticated Users、およびドメイン コントローラーの場合は ENTERPRISE DOMAIN CONTROLLERS とドメインの BUILTIN グループをモデル化します。ログオン セッションの SID (INTERACTIVE、NETWORK、This Organization) はモデル化しません。
- クライアントは通常、GPO の AD 上の拡張機能リストに名前があるクライアント側の拡張機能だけを処理します。リストにない拡張機能の設定を SYSVOL に持つ GPO は、一度も実行されていない可能性があります。それを判断するのは、ホストの証拠とグループ ポリシーのイベント ログです。
- グローバル カタログを兼ねるドメイン コントローラーは、フォレスト内のほかのドメインの読み取り専用のコピーも保持しています。これらのコピーには、部分属性セットに含まれる属性しかありません。それらの GPO、コンテナー、リンクは `PartialReplica` を設定して一覧にしますが、SYSVOL やコンピューターとは比較せず、そのユーザーとコンピューターも解決しません。各ドメインは、そのドメイン自身のドメイン コントローラーのいずれかのデータベースで分析してください。
- すべてのドメインがそれぞれ独自の Default Domain Policy と Default Domain Controllers Policy を持ち、その GUID はどのドメインでも同じです。そのため、GPO フォルダーとコンピューターのエントリは、ドメインと GUID で照合します。`SYSVOL\domain\Policies` はドメイン コントローラー自身のドメインのものとみなし、`SYSVOL\<domain>\Policies` とキャッシュの `sysvol\<domain>\Policies` はパスでドメインを示します。コンピューターのエントリのドメインは、GPO の `DSPath`、SYSVOL のパス、またはリンクから取得し、いずれもなければコンピューター自身の DN から取得します。データベースが完全には保持していないドメインのエントリは、`AppliedOnHosts` に `Other domain (not analyzed)` として一覧にします。これらは数に含めず、孤立したものとしても扱いません。

## ダーティなデータベース { #a-dirty-database }

グループポリシーの最新の変更がログにしか残っていない場合があります。Juntei はまずドメイン コントローラーのレジストリ (`NTDS\Parameters`) が示すフォルダー、次に `ntds.dit` と同じフォルダー (通常は `Windows\NTDS`) を確認します。対応するレジストリ設定がない場合は `Windows\Logs` も確認します。元の証拠を変更せず、対応するログをメモリ上で再生します。安全に再生できない場合や `--no-log-replay` を指定した場合は、元のページを読み取ります。この場合もログ内で GPO の GUID を検索します。GUID が見つかっただけでは、トランザクションがコミットされたとは断定できません。

整合性のあるコピーを得るには、Windows コンピューター上で、フォルダー全体のコピーを回復します。元の証拠に対しては絶対に実行しないでください。

```bat
:: a copy of the NTDS folder: ntds.dit, every edb*.log and edb.chk
esentutl /mh C:\Case\NTDS\ntds.dit
esentutl /r edb /l C:\Case\NTDS /s C:\Case\NTDS /d C:\Case\NTDS
esentutl /mh C:\Case\NTDS\ntds.dit
```

2 回目のヘッダー ダンプに `State: Clean Shutdown` と表示されている必要があります。その後、回復したコピーに対して `gpo-analysis` を実行します。ログが収集されていない場合、ログにしかなかった変更はこの方法では取り戻せません。

## auto-parse と super-timeline での扱い { #in-auto-parse-and-super-timeline }

[`auto-parse`](auto-parse.md) は、`ntds.dit` を持つ収集済みのコンピューターごとに、`--hosts` に証拠全体を指定して `gpo-analysis` を実行します。そのため、収集済みのすべてのコンピューターで、何が適用されたかを確認できます。テーブルは `LateralMovement` に `GPO-<Table>.csv` として (JSON の場合は `LateralMovement/GPO/` に) 保存され、`GPO-logs.txt` も作成されます。[`super-timeline`](super-timeline.md) は、GPO と WMI フィルターの作成と変更、および各属性の最終変更にラベルを付けます。基本設定の編集と各コンピューターのグループ ポリシー処理は、`auto-parse` がすべてのコンピューターについてあわせて解析するポリシーのファイルとレジストリに残る状態から得られます。
