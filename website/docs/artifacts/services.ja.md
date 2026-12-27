# Windows サービス { #windows-services }

## サービスの構成に記録される情報 { #what-service-configuration-records }

Windows サービスとカーネル ドライバーは、`SYSTEM` の各コントロール セットの下で構成されます。レコードには、実行可能ファイル/ドライバーまたはサービス DLL、開始モード、サービスの種類、アカウント、ロード順序グループ、遅延開始、エラー時の動作、および失敗後に Windows が実行するアクションが記録されます。

攻撃者は、永続化、権限昇格、ドライバーの読み込み、横展開のためにサービスを作成または変更します。正規のソフトウェアもまったく同じ仕組みを使用するため、パス、アカウント、署名、作成時の状況、および実行時の証拠が重要になります。

<span class="evidence-strength">この証拠から判断できること:</span> 解析したコントロール セットでは、サービスやドライバーが表示のとおりに設定されていました。設定だけでは、そのサービスが正常に開始したとは証明できません。

## 場所 { #location }

```text
SYSTEM\ControlSet00N\Services\<ServiceName>
SYSTEM\Select\Current   (which control set Windows used)
```

`SYSTEM` をそのトランザクション ログと一緒に収集してください。System ログの 7045 や Security ログの 4697 などのイベントには、インストールが記録されることがあります。サービス制御のイベントやプロセスのイベントは、実際に開始・実行されたことの裏付けになります。

## 分析時の注意点 { #analyst-cautions }

- `ImagePath` には、環境変数、引用符、引数、デバイス パス、または引用符で囲まれていないスペースを含むパスが含まれることがあります。正規化する前に、元の値をそのまま保存してください。
- `svchost.exe` がホストするサービスでは `ServiceDll` が重要です。`ImagePath` だけでは、ホストの名前しかわからない場合があります。
- `StartType=automatic` は、サービスが開始されたことや、有効なままだったことの証明にはなりません。
- `ObjectName` は設定されたアカウントであり、サービスをインストールしたユーザーとは限りません。
- ドライバーとユーザー モードのサービスでは、`ServiceType` のフラグとパスの表記規則が異なります。
- 失敗アクションによって、失敗後にサービス アカウントでコマンドが実行されることがあります。見落としやすい永続化の手段です。
- 他のコントロール セットには以前の構成が残っている場合があります。`IsCurrentControlSet` を確認してください。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-registry services <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find SYSTEM hives
  -f, --file <FILE>      Parse one SYSTEM hive
      --log1/--log2      Supply transaction logs explicitly
      --no-logs          Do not replay logs

Filtering:
      --service <NAME>    Only this service name
      --all-control-sets  Parse every ControlSet00N

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
```

```bash
juntei parse-registry services -f SYSTEM -o services.csv
juntei parse-registry services -f SYSTEM --all-control-sets -t jsonl \
  | jq 'select(.FailureCommand != null or (.ImagePath? | test("temp|public"; "i")))'
```

## 出力フィールド { #output-fields }

CSV では、`DependOnService`、`DependOnGroup`、`RequiredPrivileges` をレジストリに記録された順序の JSON 配列で出力します。`[]` は値が存在し、リストが明示的に空であることを示します。値が存在しない場合や読み取れない場合は空欄になります。読み取りエラーは `Problems` で確認できます。

| フィールド | 解釈 |
|---|---|
| `Host`, `SourcePath` | システムの識別情報と入力ハイブ。複数の収集データを扱う場合も保持してください。 |
| `ControlSet`, `IsCurrentControlSet` | 読み取り元のコントロール セットと、`Select\Current` がそれを指しているかどうか。現在の状態について述べる場合は、現在のコントロール セットを優先してください。 |
| `ServiceName` | レジストリ キー名/内部サービス名。イベントや Service Control Manager のコマンドを調べる際の有力な手がかりです。 |
| `DisplayName`, `Description` | ユーザー向けのテキスト。リソース参照の場合や、攻撃者が設定した値の場合があります。 |
| `ImagePath` | 設定されたとおりの実行可能ファイル/ドライバーのコマンド。引用符、引数、環境変数、デバイス パスを解釈してください。 |
| `ServiceDLL` | ホスト サービスが読み込む DLL。共有プロセスのサービスでは、多くの場合これが実際のペイロードです。 |
| `StartType`, `StartValue` | 開始モード (わかりやすい名前/生の値): ブート (0)、システム (1)、自動 (2)、手動 (3)、無効 (4)。 |
| `DelayedAutostart` | 自動開始のサービスが、最初のブート段階の後に開始されます。それでも永続化に使えます。 |
| `ServiceType`, `TypeValue` | フラグ (デコード済み/生の値): カーネル ドライバー、ファイル システム ドライバー、独自/共有プロセス、ユーザー サービスなど。 |
| `ErrorControl` | ブート時/開始時のエラー処理レベル。主に運用上の情報です。 |
| `ObjectName` | 設定されたサービス アカウント、またはドライバー オブジェクト名。インストールした人物の ID ではありません。 |
| `Group` | ロード順序グループ。ブート/システム ドライバーにとって特に重要です。 |
| `DependOnService`, `DependOnGroup` | 起動時に依存するサービスとロード順序グループです。指定されたサービスは先に起動する必要があります。グループの場合、Windows は各メンバーの起動を試み、少なくとも一つが実行中であれば依存条件を満たします。 |
| `RequiredPrivileges` | サービスに設定された特権です。設定がない場合、サービス コントロール マネージャーはプロセス トークンの既定の特権を使用します。プロセスを共有する場合は、各サービスが要求する特権の和集合を使用します。トークンに `SeChangeNotifyPrivilege` が既にあれば、リストに記載がなくても保持されます。 |
| `ServiceSidType` | `none`、`unrestricted`、`restricted` のいずれかです。トークンにサービス固有の SID (`NT SERVICE\<name>`) が含まれるかどうかを示し、ACL ではこの SID にアクセスを許可できます。`restricted` ではトークンが書き込み制限付きにもなります。 |
| `UserServiceFlags` | ユーザーごとのサービスのフラグを、保存されている数値のまま出力します。ユーザーごとのサービスのテンプレートとそのインスタンスにあります。 |
| `FailureResetPeriod` | 失敗の回数がリセットされるまでの秒数。`4294967295` はリセットしないことを意味します。 |
| `FailureCommand` | `run_command` の失敗アクションに設定されたコマンド。永続化の調査で特に重要なフィールドです。 |
| `RebootMessage` | `reboot` 失敗アクションの前にユーザーへ送信されるメッセージです。テキストまたはリソース参照です。 |
| `FailureActionsOnNonCrashFailures` | `True` の場合、プロセスが停止を報告せずに終了したときだけでなく、サービスが 0 以外の終了コードで停止したときにも失敗アクションを実行します。空の場合、このキーには保存されていません (ユーザーごとのサービスのインスタンスはテンプレートの設定を使うことがあります)。 |
| `FailureActions` | 保存されているすべてのアクション (`restart`、`reboot`、`run_command`、`own_restart`、`none`) と遅延を順に出力します。最後のアクションはそれ以降のすべての失敗に適用されます。[回復] タブには 1 回目、2 回目、その後の失敗しか表示されません。 |
| `FailureActionType`, `FailureActionDelayMs` | フィルタリング用に平坦化した最初のアクション。完全なリストも確認してください。 |
| `FailureActionsRaw` | デコードに失敗した場合、または宣言されたアクションの後にバイトがある場合の元のバイトです。 |
| `KeyLastWrittenUTC` | サービス キーが最後に変更された日時。インストールや開始の日時とは限りません。 |
| `TransactionLogStatus`, `LogsApplied` | レジストリ再生コンテキスト。 |
| `Problems` | 型の不一致、失敗アクションの構造の不正、または欠落しているか読み取れないフィールド。 |

## 調査戦略 { #investigation-strategy }

1. 標準以外のパス、書き込み可能なディレクトリ、通常と異なるアカウント、最近のキーの日時、および失敗アクションのコマンドを確認します。
2. 分析者のコンピューターではなく、対象ホストの構成を使って環境変数を展開します。
3. 実際の実行可能ファイルや DLL が収集されていれば、そのハッシュと署名を確認します。
4. サービス名やパスを、イベント 7045/4697、プロセス作成、Prefetch、`$MFT`、USN と関連付けます。
5. 現在のコントロール セットとそれ以外のコントロール セットを比較し、変更または削除された永続化の設定を確認します。

## さらに詳しい情報 { #further-details }

- [Microsoft: デバイスおよびドライバー サービスのレジストリ ツリー](https://learn.microsoft.com/en-us/windows-hardware/drivers/install/hklm-system-currentcontrolset-services-registry-tree)
- [Microsoft: SERVICE_STATUS / サービスの種類と状態](https://learn.microsoft.com/en-us/windows/win32/api/winsvc/ns-winsvc-service_status)
- [Microsoft: ChangeServiceConfig2 の失敗アクション](https://learn.microsoft.com/en-us/windows/win32/api/winsvc/nf-winsvc-changeserviceconfig2w)
- [Microsoft: SERVICE_REQUIRED_PRIVILEGES_INFO](https://learn.microsoft.com/en-us/windows/win32/api/winsvc/ns-winsvc-service_required_privileges_infow#remarks)
- [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser)
