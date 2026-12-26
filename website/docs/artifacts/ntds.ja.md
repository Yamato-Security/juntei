# Active Directory のアカウント { #active-directory-accounts }

## データベースに記録される情報 { #what-the-database-records }

ドメイン コントローラーは、Active Directory のコピーを ESE データベースの `ntds.dit` に保存します。ドメインのすべてのオブジェクトは、その `datatable` の 1 行です。対象は、ユーザー、コンピューター、グループ、管理されたサービス アカウント、信頼アカウント、外部セキュリティ プリンシパルです。外部セキュリティ プリンシパルは、ほかのドメインのアカウントや既知の ID を表します。グローバル カタログは、フォレスト内のほかのドメインについても、読み取り専用の部分的なコピーを保持します。グループ メンバーシップは `link_table` の行で、各グループの `member` 属性の値ごとに 1 行あります。

`parse-ese ntds` は、データベース内のすべてのセキュリティ プリンシパルを、削除されたものも含めて、次の情報とともに一覧表示します。

- ID: アカウント名、UPN、SID、RID、識別名、オブジェクト GUID
- アカウントの状態: 名前で示した `userAccountControl` のフラグ、`adminCount`、プライマリ グループ、グループのスコープと種類、SPN、委任
- 説明、ホスト名、オペレーティング システム
- 時刻: 作成、変更、パスワードの設定、2 種類の最終ログオン、最後の不正なパスワード、有効期限、削除
- 直接のグループ メンバーシップ (名前と SID、それぞれが追加された時刻)、およびその後削除されたメンバーシップとその削除時刻

侵入の前後に作成または削除されたアカウントはどれか、委任が可能なアカウントはどれか、`adminCount` によって保護対象とされているアカウントはどれか、どのアカウントがいつこのドメイン コントローラーにログオンしたか、誰がいつ特権グループに追加されたか、といった疑問に答えられます。

パスワード ハッシュ、パスワード履歴、Kerberos キー、信頼パスワード、その他のシークレットは読み取りません。[シークレット](#secrets) を参照してください。

## 保存場所と収集 { #location-and-collection }

```text
C:\Windows\NTDS\ntds.dit, edb.log, edbNNNNN.log, edb.chk
C:\Windows\Logs\edb*.log
C:\Windows\System32\config\SYSTEM
```

データベースのフォルダーは異なる場合があります。ドメイン コントローラーの `SYSTEM` ハイブの `Services\NTDS\Parameters` に、データベースのフォルダーが、トランザクション ログとチェックポイントのフォルダーとともに記録されています。これらは別のボリュームにある場合があります。ログを含めてフォルダー全体を収集してください。データベースはドメイン コントローラーの稼働中は開かれたままなので、ボリューム シャドウ コピーから取得したコピーは通常ダーティな状態で、最新の変更はログにしか存在しません。Juntei は、[ESE ログの再生](../commands/ese-recover.md) で説明しているとおり、これらのログをメモリ上で再生します。メディアからのインストール用のコピー (`ntdsutil ifm`) は、すでに整合性のとれた状態です。

データベースには、ドメインのすべてのパスワード ハッシュが、`SYSTEM` ハイブに保存されたキーで暗号化されて含まれています。Juntei はそれらを読み取りませんが、ファイルにはそのまま含まれています。証拠の中で最も機密性の高い部分として保管し、共有してください。

ドメイン コントローラーは、それぞれ独自のコピーを持っています。レプリケートされる属性は、レプリケーションが追いつけばドメイン コントローラー間で一致します。`lastLogon` や `badPasswordTime` など、レプリケートされない属性はドメイン コントローラーごとに異なるため、ログオンが重要な場合はすべてのドメイン コントローラーを収集してください。

AD LDS (ADAM) のインスタンスは、ディレクトリを `adamntds.dit` に保存します。そのスキーマにはアカウントの属性がないため、`parse-ese ntds` はそのオブジェクトを一覧表示せず、読み取らなかったことを報告します。

## 分析時の注意点 { #analyst-cautions }

- **時刻によって意味が異なります。** `Created`、`PasswordLastSet`、`LastLogonTimestamp`、`AccountExpiration`、`DeletionTime` はレプリケートされるため、どのドメイン コントローラーでも同じ値です。`LastLogon` と `BadPasswordTime` はこのドメイン コントローラーだけの値です。`Changed` は、このドメイン コントローラーが最後にオブジェクトを書き込んだ時刻で、レプリケートされた変更の場合もこの時刻になります。
- **`LastLogonTimestamp` は遅れます。** Windows がこの値を更新するのは、保存されている値が `msDS-LogonTimeSyncInterval` (既定では 14 日から、最大 5 日のランダムな値を引いた期間) より古い場合だけです。そのため、最新のログオンより最大 14 日遅れることがあります。使われていないアカウントを見つけるための値であり、ログオンの日時を特定するためのものではありません。
- **空の時刻は 0 を意味する場合があります。** Windows は、一度も発生していないログオンや不正なパスワードの時刻に 0 を書き込みます。期限のない `accountExpires` にも 0 を書き込みますが、これは 0x7FFFFFFFFFFFFFFF でも表されます。Juntei は、1601 年や 30828 年と書く代わりに、これらを空のままにします。`PasswordLastSet` が 0 の場合は、パスワードが一度も設定されていないか、次回のログオン時に変更が必要であることを意味します。
- **削除されたオブジェクトは属性を失います。** AD のごみ箱が有効でない場合、削除されたオブジェクトは tombstone (廃棄オブジェクト) になり、一部の属性 (SID、アカウント名、最後の親など) だけを残して、グループ メンバーシップを失います。ごみ箱が有効な場合、削除されたオブジェクトは、削除済みオブジェクトの有効期間 (既定では 180 日) のあいだ属性を保持し、その後 tombstone になります。tombstone は、tombstone の有効期間 (既定では 180 日) が過ぎると消去されます。どちらの場合も `Deleted` は `true` です。
- **部分的なコピーには一部の属性しかありません。** グローバル カタログが保持するほかのドメインのコピーには、部分属性セットに含まれる属性しかありません。既定では、`PasswordLastSet`、`LastLogon`、`BadPasswordTime`、`AdminCount`、オペレーティング システムが含まれず、メンバーが残るのはユニバーサル グループだけです。`PartialReplica` はこれらのプリンシパルを示します。残りの情報は、そのドメイン自身のドメイン コントローラーのデータベースを読み取って確認してください。
- **メンバーシップの時刻にはリンク値レプリケーションが必要です。** フォレストがリンク値レプリケーション (Windows Server 2003 フォレスト機能レベル) を使い始める前に追加されたメンバーシップには、時刻がありません。削除されたメンバーシップは、tombstone の有効期間が過ぎるまでデータベースに残ります。
- **`adminCount` は残り続けます。** アカウントが保護されたグループに所属していたときに 1 が設定され、アカウントがそのグループから外れても Windows は値を消去しません。手がかりにはなりますが、現在のメンバーシップを示すものではありません。
- **委任の設定は構成にすぎません。** Kerberos がそのアカウントに何を許可するかを示すものであり、委任が使われたことを示すものではありません。委任が使われたかどうかは、ドメイン コントローラーのセキュリティ イベント ログ (イベント 4769 と 4624) で確認してください。
- **グループ メンバーシップは直接のものだけです。** 入れ子になったグループを経由したメンバーシップとプライマリ グループは展開されません。`MemberOf` をたどって各グループのレコードを確認し、`PrimaryGroup` も確認してください。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-ese ntds <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find ntds.dit
  -f, --file <FILE>      Parse one ntds.dit
      --no-log-replay    Read the database without replaying its transaction logs

Output:
  -o, --output <FILE>       Save every security principal
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-ese ntds -f NTDS/ntds.dit -o accounts.csv
juntei parse-ese ntds -d evidence/ -o accounts.jsonl -t jsonl
juntei parse-ese ntds -f NTDS/ntds.dit -t jsonl | jq 'select(.Delegation | index("unconstrained"))'
```

既定のファイル形式は CSV です。`-t json` または `-t jsonl` を指定して `-o` を指定しない場合、レコードは標準出力に書き込まれます。どちらも指定しない場合は、次のような概要だけが表示されます。

```text
Databases read: 1
Domain controllers: KINGSLANDING
Domains: sevenkingdoms.local, north.sevenkingdoms.local (partial replica)
Security principals: 183 (31 users, 1 computer, 2 domain controllers, 3 trust accounts, 102 groups, 44 foreign security principals)
Deleted: 3
From global catalog partial replicas: 72
Group memberships: 48 in effect, 1 removed
Problems: 0
```

概要には、ログを再生したかどうかも表示され、AD LDS のデータベース、Active Directory のデータベースではないファイル、問題も一覧表示されます。既存の出力を上書きするには `-C` を追加してください。`-C` を指定しても、入力ファイルの上に出力が書き込まれることはありません。

Juntei は、セキュリティ プリンシパルごとに 1 つのレコードを、データベースごとに、データベース内の順序で書き込みます。種類は、オブジェクトのクラスと、アカウントの場合は `userAccountControl` から判断します。`server_trust_account` を持つコンピューターはドメイン コントローラー、`partial_secrets_account` を持つコンピューターは読み取り専用ドメイン コントローラー、`interdomain_trust_account` を持つユーザーは信頼アカウントです。連絡先や `trustedDomain` オブジェクトなど、ほかのクラスのオブジェクトはセキュリティ プリンシパルではないため、出力に含まれません。

完全には読み取れないデータベースでも、読み取れた内容は残ります。途中で切れたファイルや破損したファイルからは、読み取れたページにあるプリンシパルが得られます。Active Directory のデータベースではないファイルについては、その理由を示すメッセージが表示されます。Juntei は破損があっても止まりません。

## 出力フィールド { #output-fields }

CSV ではリストを `|` で連結し、JSON と JSONL では配列にします。時刻は RFC 3339 形式の UTC です。

| フィールド | 解釈 |
|---|---|
| `Domain` | プリンシパルが属するドメインの DNS 名。構成パーティションにある既知のセキュリティ プリンシパルの場合は空です。 |
| `AccountName` | `sAMAccountName`。コンピューター、管理されたサービス、信頼の各アカウントは `$` で終わります。外部セキュリティ プリンシパルの場合は空です。 |
| `UserPrincipalName` | `userPrincipalName` (設定されている場合)。 |
| `ObjectType` | `User`、`Computer`、`Domain controller`、`Read-only domain controller`、`Managed service account`、`Group managed service account`、`Delegated managed service account`、`Trust account`、`Group`、`Foreign security principal` のいずれか。 |
| `ObjectClass` | オブジェクトの最も具体的なクラス。`user`、`inetOrgPerson`、`computer`、`msDS-GroupManagedServiceAccount` などです。 |
| `SID` | `objectSid`。 |
| `RID` | SID の相対識別子。サブ機関が 2 つ以上ある SID の場合に出力します。 |
| `DistinguishedName` | データベースのツリーから組み立てたオブジェクトの DN。コンマなどの特殊文字はエスケープされます。削除されたオブジェクトの DN は `CN=Deleted Objects` の下にあり、名前に `\0ADEL:<GUID>` が含まれます。 |
| `ObjectGUID` | `objectGUID`。 |
| `Deleted` | 削除されたオブジェクト (`isDeleted`) の場合は `true`。tombstone とごみ箱にあるオブジェクトの両方が該当します。 |
| `Enabled` | `userAccountControl` に `disabled` がある場合は `false`。グループと外部セキュリティ プリンシパルの場合は空です。 |
| `UserAccountControlFlags` | 名前で示した `userAccountControl` のフラグ。`script`、`disabled`、`home_directory_required`、`locked_out`、`password_not_required`、`password_cant_change`、`encrypted_text_password_allowed`、`temporary_duplicate_account`、`normal_account`、`interdomain_trust_account`、`workstation_trust_account`、`server_trust_account`、`dont_expire_password`、`mns_logon_account`、`smartcard_required`、`trusted_for_delegation`、`not_delegated`、`use_des_key_only`、`dont_require_preauth`、`password_expired`、`trusted_to_auth_for_delegation`、`no_auth_data_required`、`partial_secrets_account`、`use_aes_keys` です。その他のビットは 16 進数で示します。`locked_out` と `password_expired` は、要求されたときに Windows が計算するもので、保存されている値では最新の状態に保たれません。 |
| `UserAccountControl` | 保存されている値 (数値)。 |
| `AdminCount` | `adminCount`。アカウントが保護されたグループに所属している、または所属していた場合は 1 です。 |
| `PrimaryGroupID` | `primaryGroupID`。アカウントのプライマリ グループの RID です (513 は Domain Users、515 は Domain Computers、516 は Domain Controllers)。 |
| `PrimaryGroup` | プライマリ グループの名前 (データベースが保持している場合)。 |
| `GroupType` | グループのスコープと種類。`builtin`、`global`、`domain_local`、`universal` (および `app_basic` または `app_query`) の後に、`security` または `distribution` が続きます。 |
| `ServicePrincipalNames` | `servicePrincipalName`。SPN を持つユーザー アカウントについては、どのドメイン ユーザーでもサービス チケットを要求できます。 |
| `Delegation` | `unconstrained` (`trusted_for_delegation`)、`protocol_transition` (`trusted_to_auth_for_delegation`)、`constrained` (`msDS-AllowedToDelegateTo` が設定されている)、`resource_based` (`msDS-AllowedToActOnBehalfOfOtherIdentity` が設定されている)。 |
| `AllowedToDelegateTo` | 制約付き委任のサービス。`msDS-AllowedToDelegateTo` から取得します。 |
| `AllowedToActOnBehalfOf` | `msDS-AllowedToActOnBehalfOfOtherIdentity` にあるリソースベースの委任の直接の候補を `name (SID)` または SID で示します。制御アクセス権と直接適用される拒否を確認します。グループ所属や条件付きのアクセス許可によって有効な権限は変わります。 |
| `Description` | `description`。 |
| `HostName` | コンピューターの `dNSHostName`。 |
| `OperatingSystem`、`OperatingSystemVersion` | コンピューターの `operatingSystem` と `operatingSystemVersion`。コンピューターが最後に書き込んだ値です。 |
| `Created` | `whenCreated`。オブジェクトを作成したドメイン コントローラーでの作成時刻 (秒単位)。 |
| `Changed` | `whenChanged`。このドメイン コントローラーが最後にオブジェクトを書き込んだ時刻 (秒単位)。 |
| `PasswordLastSet` | `pwdLastSet`。0 の場合は空です (一度も設定されていないか、次回のログオン時に変更が必要)。 |
| `LastLogon` | `lastLogon`。このドメイン コントローラーが処理した最後のログオン。レプリケートされません。 |
| `LastLogonTimestamp` | `lastLogonTimestamp`。レプリケートされる最終ログオンで、最大 14 日遅れます。 |
| `BadPasswordTime` | `badPasswordTime`。このドメイン コントローラーに対して最後に誤ったパスワードが試された時刻。レプリケートされません。 |
| `AccountExpiration` | `accountExpires` (日付の場合)。0 と「無期限」(0x7FFFFFFFFFFFFFFF) の場合は空です。 |
| `DeletionTime` | オブジェクトが削除された時刻。`isDeleted` 属性のレプリケーション メタデータにある、削除が行われたドメイン コントローラーでの時刻です (秒単位)。 |
| `LastKnownParent` | 削除されたオブジェクトが削除前にあったコンテナー。 |
| `MemberOf`、`MemberOfSID` | プリンシパルが現在直接所属しているグループの名前と SID。名前は、ドメインのプリンシパルでは `DOMAIN\name`、組み込みグループでは `BUILTIN\name`、既知の ID では Windows での表示どおりです。 |
| `MemberOfAddedTime` | `MemberOf` の各グループについて、メンバーシップが最後に追加された時刻 (`member` の値のレプリケーション メタデータ)。リンク値レプリケーションより前に追加されたメンバーシップの場合は空です。 |
| `RemovedFrom`、`RemovedFromSID` | プリンシパルが削除されたグループのうち、削除された値がまだデータベースに残っているもの。無効化された値 (`link_deactivetime`) もここに含まれます (公開サンプルには存在しません)。 |
| `RemovedFromAddedTime` | `RemovedFrom` の各グループについて、メンバーシップが最初に追加された時刻。 |
| `RemovedFromTime` | `RemovedFrom` の各グループについて、メンバーシップが削除された時刻。無効化された値の場合は空です。 |
| `Members`、`MemberSID` | グループの現在の直接のメンバーの名前と SID。ほかのドメインのメンバーや既知の ID は、外部セキュリティ プリンシパルとして保存されています。Juntei は、同じ SID を持つアカウントがデータベースにあればそのアカウントの名前で (グローバル カタログの部分的なコピーの場合)、なければ既知の名前で、どちらもなければ SID で示します。 |
| `PartialReplica` | グローバル カタログが保持する、ほかのドメインの読み取り専用の部分的なコピーにあるプリンシパルの場合は `true`。 |
| `SourceDC` | このデータベースを持つドメイン コントローラー。 |
| `SourceFile` | データベース。入力ディレクトリからの相対パスです。 |
| `Problems` | 読み取れなかった値。破損した委任のセキュリティ記述子やレプリケーション メタデータなどです。省略しないでください。 |

JSON と JSONL は同じフィールドを保持します。`RID`、`UserAccountControl`、`AdminCount`、`PrimaryGroupID` は数値、`Deleted`、`Enabled`、`PartialReplica` はブール値、リストは配列で、空の値は `null` です。

## シークレット { #secrets }

Juntei は、値をデコードする前に、読み取るすべてのテーブルから次の属性の列を除外し、すべての行でその値を空にします。対象は、`unicodePwd`、`dBCSPwd`、`ntPwdHistory`、`lmPwdHistory`、`supplementalCredentials`、`currentValue`、`priorValue`、`trustAuthIncoming`、`trustAuthOutgoing`、`initialAuthIncoming`、`initialAuthOutgoing`、`pekList`、`msDS-ExecuteScriptPassword`、`msDS-ManagedPassword`、`msFVE-RecoveryPassword`、`msFVE-KeyPackage`、`msTPM-OwnerInformation`、`msTPM-OwnerInformationTemp`、`msPKIDPAPIMasterKeys`、`msPKIAccountCredentials`、`userPassword`、`unixUserPassword` と、LAPS のパスワード (`ms-Mcs-AdmPwd`、`msLAPS-Password`、`msLAPS-EncryptedPassword`、`msLAPS-EncryptedPasswordHistory`、`msLAPS-EncryptedDSRMPassword`、`msLAPS-EncryptedDSRMPasswordHistory`) です。テストでは、これらの値が CSV、JSON、JSONL の出力にも概要にも含まれないことを確認しています。

## 自動解析 { #automatic-parsing }

`auto-parse` は、`ntds.dit` を持つすべての収集済みコンピューターで `parse-ese ntds` を実行し、レコードを `LateralMovement/NTDS.csv` (または `.json`/`.jsonl`) として、[`gpo-analysis`](../commands/gpo-analysis.md) の `GPO-<Table>` テーブルの隣に保存します。コンピューターの `SYSTEM` ハイブが、収集したデータの別のボリュームにあるデータベースを示している場合は、そのデータベースを読み取ります。VHDX と E01 のイメージでは、データベースとそのログがステージングされます。

## タイムラインでの扱い { #timeline-behavior }

`super-timeline` は、プリンシパルごとに次のイベントを作成します。アカウントの場合はアカウント名をユーザーとし、DN をパスとし、種類、ドメイン、SID、フラグ、委任を詳細に入れます。

| イベント | 元のフィールド |
|---|---|
| `<kind> created (whenCreated)` | `Created` |
| `Password last set (pwdLastSet)` | `PasswordLastSet` |
| `Last logon on this domain controller (lastLogon)` | `LastLogon` |
| `Last logon, replicated (lastLogonTimestamp, up to 14 days behind)` | `LastLogonTimestamp` |
| `Account expires (accountExpires)` | `AccountExpiration` (日付の場合のみ) |
| `<kind> deleted (isDeleted replication metadata)` | `DeletionTime` |
| `Added to group <group> (member value metadata)` | `MemberOfAddedTime` |
| `First added to group <group> (member value metadata)` | `RemovedFromAddedTime` |
| `Removed from group <group> (member value metadata)` | `RemovedFromTime` |

`Changed` と `BadPasswordTime` はレコードには残りますが、イベントにはなりません。有効期限の日付は設定された期限であり、実際に起きた出来事ではありません。

## 調査戦略 { #investigation-strategy }

1. インシデントの前後を `Created` と `DeletionTime` で並べ替えます。侵入者が作成して削除したアカウントや、想定外のコンピューター アカウント (既定では、どのドメイン ユーザーでも 10 個まで追加できます) を探します。
2. 特権グループ (Domain Admins、Enterprise Admins、Administrators、Backup Operators、DnsAdmins など) のメンバーシップの時刻を、`MemberOfAddedTime` と `RemovedFrom` の列の両方で確認します。短時間だけのメンバーシップは、削除された値しか残しません。
3. 委任を確認します。ドメイン コントローラー以外での `unconstrained`、`protocol_transition`、そしてコンピューターの `AllowedToActOnBehalfOf` です。この値は、侵入者がコンピューターを乗っ取るために設定することがあります。
4. `ServicePrincipalNames` を持つユーザー アカウント (Kerberoasting の標的)、`dont_require_preauth` (AS-REP Roasting)、`password_not_required`、`dont_expire_password` を確認します。
5. 各ドメイン コントローラーのデータベースの `LastLogon` を比較し、ログオンはそれぞれのセキュリティ イベント ログ (4624、4768、4769) で確認します。
6. アカウントの変更を、ドメイン コントローラーのイベント 4720、4726、4728、4732、4756、4738 と関連付けます。同時期に行われたポリシーの変更については、[Active Directory のグループ ポリシー](group-policy-ad.md) と関連付けます。

## テストしたバージョン { #tested-versions }

テストには 2 つの公開データベースを使用しています。DFIR Artifact Museum の Windows Server 2012 R2 のドメイン コントローラー (トランザクション ログ付きのダーティなデータベース) と、dissect.database のテストに含まれる GOAD ラボのドメイン コントローラー (Windows Server 2019。子ドメインの部分的なコピーを持つグローバル カタログで、3 つの信頼、削除されたオブジェクト、削除されたグループ メンバーシップを含みます) です。両方のデータベースと、dissect.database の `large` と `fve` のサンプル (さらに 41,439 個のプリンシパル) で、すべてのプリンシパルのすべての列が dissect.database による独立した読み取り結果と一致し、`link_table` の行は impacket の ESE リーダーでも照合しています。AD LDS のデータベースと破損したコピーもテストしています。[パーサーの検証](../resources/validation.md#active-directory-accounts) を参照してください。

制約付き委任やリソースベースの制約付き委任、グループの管理されたサービス アカウント、有効期限のあるアカウントを含む公開データベースはありません。これらは合成した値を使った単体テストで確認しています。

## さらに詳しい情報 { #further-details }

- [Active Directory のグループ ポリシー](group-policy-ad.md): 同じデータベースにある GPO
- [ESE ログの再生](../commands/ese-recover.md): トランザクション ログの検出と再生の方法
- [SAM ローカル アカウント](sam.md): メンバー サーバーとワークステーションのローカル アカウント
- [Microsoft: User-Account-Control attribute](https://learn.microsoft.com/en-us/windows/win32/adschema/a-useraccountcontrol)
- [Microsoft: \[MS-ADTS\] Active Directory Technical Specification](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-adts/d2435927-0999-4c62-8c6d-13ba31a52e1a)
- [Microsoft: \[MS-DRSR\] VALUE_META_DATA_EXT_V1](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-drsr/5c5dbe7f-a9d6-4f8b-ac41-5cfb5b0bb2a5)
- [Microsoft: Active Directory Recycle Bin](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/get-started/adac/active-directory-recycle-bin)
- [dissect.database](https://github.com/fox-it/dissect.database)
