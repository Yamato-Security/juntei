# Active Directory のグループ ポリシー { #group-policy-in-active-directory }

## グループ ポリシーの保存方法 { #how-group-policy-is-stored }

グループ ポリシー オブジェクト (GPO) は 2 つの部分で構成されます。

- **グループ ポリシー コンテナー** (GPC): Active Directory のドメイン パーティションで、`CN=Policies,CN=System,<domain>` の下にある `groupPolicyContainer` オブジェクトです。GPO の名前 (GUID)、表示名、状態 (`flags`: 1 はユーザーの設定を、2 はコンピューターの設定を無効にします)、バージョン (`versionNumber`: 上位 16 ビットがユーザーのバージョン、下位 16 ビットがコンピューターのバージョンです)、それぞれの構成が必要とするクライアント側の拡張機能 (`gPCMachineExtensionNames`、`gPCUserExtensionNames`)、WMI フィルター (`gPCWQLFilter`)、アクセス許可を保持します。
- **グループ ポリシー テンプレート** (GPT): SYSVOL にある `Policies\{GUID}\` フォルダーで、すべてのドメイン コントローラーにレプリケートされます。`GPT.INI` (同じバージョン) と設定を保持します。設定には、`Registry.pol`、スクリプト、セキュリティ テンプレート `GptTmpl.inf`、グループ ポリシー基本設定の XML ファイル、ソフトウェア インストールのパッケージがあります。

GPO は、リンクされるまで何もしません。ドメイン、OU、サイトの `gPLink` 属性は、リンクされた GPO を `[LDAP://<GPO DN>;<options>]` エントリとして列挙します。オプション 1 はリンクを無効にし、オプション 2 はリンクを強制します。最後のエントリがリンク順序 1 で、優先順位が最も高くなります。コンテナーの `gPOptions` が 1 の場合は継承がブロックされ、そのコンテナーより上にあるコンテナーのリンクは、強制されたものを除いて適用されなくなります。コンピューターやユーザーは、所属するドメインと、その上にある各 OU のリンクの対象になります。グループ ポリシー クライアントは、`CN=Users` や `CN=Computers` などの `CN=` コンテナーのリンクを読み取りません。

対象となる GPO がアカウントに適用されるのは、GPO のアクセス許可がそのアカウントに **読み取り** と **グループ ポリシーの適用** 拡張権限の両方を与えていて (セキュリティ フィルター処理)、さらに WMI フィルターがある場合は、フィルターのすべてのクエリがそのコンピューターで何かを返すときだけです。既定では、Authenticated Users が両方の権限を持ち、Domain Admins、Enterprise Admins、SYSTEM が GPO を編集できます。

<span class="evidence-strength">この証拠から判断できること:</span> データベースからは、コピーの時点で、どの GPO が存在し、どのようにリンクされ、誰が適用と編集をできたか、各属性が最後にいつ変更されたかがわかります。これらの規則によってどのアカウントが対象だったかもわかります。GPO が実際にコンピューターで実行されたことは、そのコンピューター自身の証拠が示します。

## コンピューターが記録する内容 { #what-the-computers-record }

各コンピューターは、最後のグループ ポリシー処理の結果を、`SOFTWARE` ハイブの `Microsoft\Windows\CurrentVersion\Group Policy` の下に記録します。

| キー | 保持する内容 |
|---|---|
| `State\Machine` と `State\<user SID>` | 最後の処理時点のアカウントの DN とサイト、および処理の開始と終了 (`Extension-List\{00000000-…}`) です。 |
| `State\…\GPO-List\<n>` | 処理されたすべての GPO です。GUID、表示名、バージョン、リンク、およびセキュリティ フィルター処理 (`AccessDenied`) または WMI フィルター (`WQLFilterPass`) によって拒否されたかどうかを保持します。 |
| `History\{CSE}\<n>` と `Shadow\{CSE}\<n>` | 各クライアント側の拡張機能がコンピューターに適用した GPO です。 |
| `NTUSER.DAT`: `Software\Microsoft\Windows\CurrentVersion\Group Policy\History\{CSE}\<n>` | ユーザーについての同じ情報です。 |

グループ ポリシーのキャッシュ (`C:\Windows\System32\GroupPolicy\DataStore\<n>\sysvol\<domain>\Policies\{GUID}\`) は、コンピューターが適用した GPO フォルダーのコピーを保持し、`C:\Windows\System32\GroupPolicy\` はローカル ポリシーを保持します。Juntei はこれらを SYSVOL と同じように読み取ります。これらのキーとファイルについては、[グループポリシーのファイルとレジストリに残る状態のガイド](group-policy.md) で説明しています。`gpo-analysis` は同じパーサーでこれらを読み取ります。対応するイベント ログは `Microsoft-Windows-GroupPolicy/Operational` ログです。イベント 5312 と 5313 は、適用された GPO と、除外された GPO をその理由 (`Denied (WMI Filter)` や `Denied (Security)` など) とともに列挙します。このログは [Hayabusa](https://github.com/Yamato-Security/hayabusa) で分析してください。`gpo-analysis` はイベント ログを読み取りません。

## 保存場所と収集 { #location-and-collection }

```text
C:\Windows\NTDS\ntds.dit, edb.log, edbNNNNN.log, edb.chk
C:\Windows\Logs\edb*.log
C:\Windows\SYSVOL\domain\Policies\{GUID}\
C:\Windows\SYSVOL_DFSR\domain\Policies\{GUID}\
C:\Windows\System32\config\SOFTWARE
C:\Users\<user>\NTUSER.DAT
C:\Windows\System32\GroupPolicy\
```

データベースのフォルダーは異なる場合があります (そのパスは、ドメイン コントローラーの `SYSTEM` ハイブの `Services\NTDS\Parameters` にあります)。フォルダー全体を収集してください。データベースはドメイン コントローラーの稼働中は開かれたままで、最新の変更は、データベースに書き込まれるまでトランザクション ログにしか存在しません。SYSVOL は同じドメイン コントローラーから収集し、ほかのコンピューターからは、`SOFTWARE` ハイブと `NTUSER.DAT` ハイブをそのトランザクション ログとともに、また `System32\GroupPolicy` フォルダーを収集してください。ログが再生されていないコピーについては、[ダーティなデータベース](../commands/gpo-analysis.md#a-dirty-database) を参照してください。

同じキーには、トランザクション ログのフォルダー (`Database log files path`) とチェックポイントのフォルダー (`DSA Working Directory`) も記録されており、別のボリュームにある場合があります。これらも収集してください。収集したデータに `SYSTEM` ハイブがあれば、Juntei はそこからログを見つけます。

## テーブルの読み方 { #reading-the-tables }

### GPOs { #gpos }

- `Domain` は GPO のドメインです。`PartialReplica` は、グローバル カタログが保持している、ほかのドメインの GPO の読み取り専用のコピーを示します。一覧には含めますが、件数の列と、SYSVOL およびホストの列は空のままです ([gpo-analysis](../commands/gpo-analysis.md) の解釈の限界を参照してください)。
- `Status`、`Flags`、`VersionNumber`、`UserVersion`、`ComputerVersion` は、AD が保持しているとおりの値です。バージョンが 0 の構成には、クライアント向けの設定がありません (`HalfEmpty` は、これによって除外されるアカウントを数えます)。
- `MachineExtensions` と `UserExtensions` は、各構成が必要とするクライアント側の拡張機能を示します。クライアントは通常、これらだけを実行します。
- `Created` と `Changed` は `whenCreated` と `whenChanged` です。`VersionChanged`、`FlagsChanged`、`PermissionsChanged`、`MachineExtensionsChanged`、`UserExtensionsChanged`、`WMI-FilterLinkChanged`、`FileSysPathChanged`、`NameChanged` は、レプリケーション メタデータから得た各属性の最後の変更です。`LastChangeDC` は、それらのうち最新の変更を行ったドメイン コントローラーです。
- `Links` は有効なリンクを数え、`LinkedTo` はすべてのリンクを列挙します。`InScopeUsers` と `InScopeComputers` はリンクの下にあるアカウントを、`AffectedUsers` と `AffectedComputers` は GPO が適用されるアカウントを数えます。`DeniedBySecurityFiltering`、`NotGranted`、`HalfDisabled`、`HalfEmpty` はそれ以外のアカウントを、`WMI-FilterPass`、`WMI-FilterFail`、`WMI-FilterUnknown` は WMI フィルターの推定結果を数えます。
- SYSVOL がある場合は、`SysvolFolder`、`SysvolVersion` (構成ごとのバージョンを含みます)、`VersionMismatch` があります。`GPT.INI` のバージョンが AD のバージョンと異なる場合は、SYSVOL がグループ ポリシーのツールを使わずに編集された可能性があります。`UnregisteredExtensions` は、SYSVOL の内容が必要とするものの、AD に記載されていない拡張機能を列挙します。
- 収集済みのコンピューターがある場合は、`CacheVersions` (各コンピューターのキャッシュにあるバージョン)、`HostsApplied`、`HostsDenied`、`HostsNotListed`、`HostVersions` があります。`HostVersionDiffers` は AD とは異なるバージョンを適用したコンピューターを数えます。これは変更の日時を絞り込むのに役立ちます。
- `Tags` は `VersionMismatch`、`NoSysvolFolder`、`Unlinked`、`UnexpectedEditor`、`Deleted`、`HostVersionDiffers`、`InTransactionLog`、`UnregisteredExtension`、`VersionZeroWithSettings`、`PartialReplica` です。

### Links { #links }

`gPLink` のエントリごとに、保存されている順序 (`Position`) で 1 行です。`LinkOrder` は GPMC が表示する順序です (1 が最も優先順位が高く、最後のエントリです)。ほかに `LinkEnabled`、`Enforced`、`BlockInheritance` (コンテナーの `gPOptions`)、および、クライアントがそのリンクを使うかどうかを示す `Applies` があります。削除されたコンテナーや `CN=` コンテナーのリンク、無効なリンク、存在しない GPO または削除された GPO へのリンクは適用されず、サイトのリンクはオフラインでは判断できません。`DuplicateLink` は、同じ `gPLink` に重ねて記載された GPO を示します (最初のエントリだけが有効です)。`PartialReplica` は、グローバル カタログが保持している、ほかのドメインのコピーにあるコンテナーのリンク、またはそのようなドメインの GPO へのリンクを示します。これらは分析しません。データベースが保持していないドメインの GPO へのリンクは、リンク先が `GPO of another domain` になります。`LinksChanged`、`LinksChangedOn`、`LinksVersion` はコンテナーの `gPLink` の最後の変更を、`BlockInheritanceChanged` は `gPOptions` の最後の変更を示します。

### Permissions { #permissions }

DACL のエントリごとに順番に 1 行あり、さらに所有者について 1 行あります。`ApplyGroupPolicy` と `Read` は、そのエントリがセキュリティ フィルター処理に必要な権限を与えるかどうかを示します。`CanEdit` と `EditRights` は、そのエントリによってトラスティが GPO を変更できるかどうか (書き込み、作成、削除、アクセス許可または所有者の変更) を示します。`UnexpectedEditor` は、Domain Admins、Enterprise Admins、SYSTEM、CREATOR OWNER 以外の編集者、またはこれら、Administrators グループ、Group Policy Creator Owners とそのメンバー以外の所有者を示します。`Inherit only` と記されたエントリは、GPO 自体には適用されません。GPO の設定を編集するには SYSVOL フォルダーへの書き込みアクセスも必要ですが、これはデータベースには記録されていません。

### Affected { #affected }

GPO の構成とアカウントの組ごとに 1 行です。コンピューターにはコンピューターの構成、ユーザーにはユーザーの構成が対応します。`Status` は `Applies` です。拒否エントリがアカウントを除外する場合は `Denied (Apply Group Policy)` または `Denied (Read)` になります (単に許可されていないだけのアカウントは、件数に含めるだけです)。`Precedence` は、そのアカウントに適用される GPO の順位です (競合した場合は 1 が優先されます)。`Link`、`LinkOrder`、`LinkEnforced`、`Inheritance`、`AllLinks` は GPO がどのようにアカウントに届くかを示し、`AllowedBy` と `AllowedChain` は、どのトラスティがグループ ポリシーの適用を許可し、どのグループを経由しているかを示します (例: `alice -> CORP\Helpdesk -> CORP\IT`)。`WMI-FilterResult` は `Pass (estimated from AD)`、`Fail (estimated from AD)`、`Unknown: <reason>`、`No WMI filter` のいずれかで、`WMI-FilterBasis` は比較した値を列挙します。`HostEvidence` は `Confirmed applied`、`Denied on host (security filtering)`、`Denied on host (WMI filter)`、`Disabled on host`、`Applied earlier (extension history only)`、`Not in the host's applied list`、`No host evidence` のいずれかで、`HostVersion` と、`AD-Version` と比較した `HostVersionStatus` が添えられます。

### Changes { #changes }

GPO、リンクしているコンテナー (`gPLink` と `gPOptions` のみ)、WMI フィルターの属性ごとに 1 行です。`Version` は属性の変更回数を数えます (1 は、設定されてから一度も変更されていないことを示します)。`Changed` と `OriginatingDC` は、最後の変更がいつ、どこで行われたかを示します。`InvocationState` は、そのドメイン コントローラーにその後新しい呼び出し ID が割り当てられた場合 (復元や、仮想マシンのスナップショットへの復帰の後) に `retired` となり、`InvocationRetiredTime` が添えられます。

### Settings と Files { #settings-and-files }

`Settings` は、すべての GPO フォルダーについての `parse-file group-policy` のレコードを同じ列で保持します ([グループポリシーのファイル](group-policy.md#files) を参照してください)。それらの列の前に `Host` (キャッシュまたはローカル ポリシーのコンピューター) と `GPO` (AD での GPO の名前) が、後に `Tags` が置かれます。`RecordType` は読み取った内容を示します。`Preference` (`Section` にアイテムが入り、タスクの場合は `Command` と `Parameters` も含みます)、`Script`、`RegistryPolicy`、`SecurityTemplate`、`PolicyMetadata` などがあります。`Changed` は基本設定のアイテムが最後に変更された時刻で、MS-GPPREF の規定により UTC です。`Tags` は設定の種類を示します (`ImmediateTask`、`ScheduledTask`、`Script`、`LocalAdminChange`、`LocalAccount`、`LocalGroup`、`cpassword`、`UserRight`、`GroupMembership`、`Service`、`FileCopy`、`Autostart`、`DefenderPolicy`、`FirewallPolicy`、`CredentialSetting`、`RemoteDesktop`、`Loopback`、`Shortcut`、`DriveMap`)。タグは意図については何も示しません。`Files` は、フォルダーのすべてのファイルを、`Source` (`SYSVOL`、`SYSVOL (DfsrPrivate copy)`、`GP cache on <computer>`、`Local policy on <computer>` のいずれか)、SHA-256、収集されたコピーの時刻、タグ `ExecutableOrScript` と `SoftwareInstallation` とともに列挙します。ファイル自体の NTFS の時刻については、ボリュームの `$MFT` を使用してください。

### AppliedOnHosts、Orphans、トランザクション ログ { #appliedonhosts-orphans-and-the-transaction-logs }

`AppliedOnHosts` には、`parse-registry group-policy` のレコードから得た、コンピューターのリスト (`List`: `State`、`History`、`Shadow`、`DataStore`、`User History`) にある GPO ごとに 1 行あります。GPO の `Domain`、AD のバージョンと比較した適用済みのバージョン、リンク、コンピューターのサイト、キーの最終書き込み時刻、最後の処理時刻を含みます。`InAD` は `Yes`、`Deleted`、`No` のいずれかで、データベースが完全には保持していないドメインの GPO の場合は `Other domain (not analyzed)` です。`Orphans` は、GPO の `Domain` とともに、`SYSVOL folder without a GPO in ntds.dit`、`SYSVOL folder of a deleted GPO`、`GPO without a SYSVOL folder`、`Link to a GPO that isn't in ntds.dit`、`Link to a deleted GPO`、`Applied on a host but not in ntds.dit`、`In a host's Group Policy cache but not in ntds.dit` を列挙します。悪意のある GPO では、このような行が唯一の証拠になることがあります。`TransactionLogHits` は、各トランザクション ログでの各 GPO の GUID の出現回数を、UTF-16 と ASCII で数えます。`ntds.dit` にない GUID の場合、その GPO のオブジェクトは再生されていないログにしか存在しない可能性があります。

## 分析時の注意点 { #analyst-cautions }

- テーブルはデータベースのコピーを反映しています。削除されたグループ メンバーシップ、以前のリンク、以前の値は失われています。レプリケーション メタデータは、各属性の最後の変更しか保持しません。
- ドメイン コントローラーの時計とレプリケーションの遅延は、ディレクトリのすべての時刻に影響します。`OriginatingDC` は変更が行われたドメイン コントローラーを示すもので、変更を行ったアカウントを示すものではありません。アカウントを示せるのはセキュリティ イベント ログ (ディレクトリ サービスの変更の監査を有効にした場合のイベント 5136) です。
- `Affected` はオフラインで適用範囲を推定したものです。サイト、ループバック処理、アイテム レベルのターゲット設定、ほとんどの WMI フィルターは判断できません。また、電源が切れていたコンピューターやオフラインだったコンピューターは何も適用していません。
- GPP の `cpassword` の値は、Microsoft が公開したキーで暗号化されています (MS14-025)。日付にかかわらず、`cpassword` の行はすべて漏えいした資格情報として扱ってください。
- 削除された GPO は、完全に削除されるまで、少数の属性だけを持った状態で `CN=Deleted Objects` に残ります。その SYSVOL フォルダーは通常、GPO と一緒に削除されます。
