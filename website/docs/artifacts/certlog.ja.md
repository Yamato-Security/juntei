# AD CS 証明機関データベース { #ad-cs-certification-authority-database }

## データベースに記録される情報 { #what-the-database-records }

Active Directory 証明書サービス (AD CS) の証明機関 (CA) は、受け付けたすべての証明書要求を、CA の名前が付いた ESE データベースに保存します。誰がどの証明書を要求し、その要求がどうなったかは、次の 4 つのテーブルからわかります。

- `Requests`: 要求ごとに 1 行です。証明書の対象となるアカウント (`$RequesterName`)、要求を送信したアカウント (`$CallerName`)、CA が要求を受け付けた時刻と処理した時刻、処理結果 (発行、保留、拒否、失敗、失効)、状態コードとメッセージ、失効の時刻と理由を保持します。
- `Certificates`: 発行された証明書と、CA が保持するそのフィールドのコピー (シリアル番号、有効期間、サブジェクト、テンプレート、キー長、SHA-1 ハッシュ) です。
- `RequestAttributes`: 要求とともに送られた名前と値の組です。テンプレート、要求元のコンピューター、`SAN` 属性などがあります。
- `CertificateExtensions`: 証明書の拡張機能 (発行されなかった要求の場合は、要求の拡張機能) と、それぞれを追加したのが誰か (要求、ポリシー モジュール、管理者) です。

Juntei は、ほかの 3 つのテーブルを結合して、要求ごとに 1 つのレコードを書き込みます。発行された証明書はデコードされ、シリアル番号、有効期間、サブジェクトと発行者、サブジェクト代替名 (UPN、DNS 名、電子メール アドレス、URL など)、拡張キー使用法とアプリケーション ポリシー、テンプレート、SID 拡張機能 (`szOID_NTDS_CA_SECURITY_EXT`、1.3.6.1.4.1.311.25.2) が取り出されます。要求またはその証明書が要求者以外の ID を指定している場合は、そのことを注記し、あわせて証明書でクライアント認証ができるかどうかも示します。例えば ESC1 の調査では、ユーザーがドメイン管理者の名前を含む証明書を取得した形跡を探します。ドメインコントローラーの証明書マッピング設定を確認し、実際の認証を示す記録と照合してください。

<span class="evidence-strength">この証拠から判断できること:</span> CA は、記録された時刻に、要求したアカウントから要求を受け付け、記録どおりに発行、拒否、または失敗として処理しました。発行された証明書は、記録された ID を指定しており、記録された用途に使用できます。

## 保存場所と収集 { #location-and-collection }

```text
C:\Windows\System32\CertLog\<CA name>.edb
C:\Windows\System32\CertLog\edb.chk, edb*.log, edbres*.jrs   (transaction logs)
```

`HKLM\SYSTEM\CurrentControlSet\Services\CertSvc\Configuration` の下のレジストリ値 `DBDirectory` と `DBLogDirectory` によって、データベースとそのログが別のフォルダーに移されている場合があります。証明書サービスは、実行中はデータベースを開いたままにします。フォレンジック コレクターを使うか、ボリューム シャドウ コピーから `CertLog` フォルダー全体を収集してください。または、`certutil -backupDB` で作成したバックアップを使用してください。このバックアップには、データベースとそのログが含まれます。

!!! warning "ダーティなデータベース"
    稼働中の CA からコピーしたデータベースは、通常ダーティな状態です。最新の要求や変更が、まだトランザクション ログにしか存在しないことがあります。Juntei は、データベースに対応するログを、元のファイルを変更せずにメモリ上で再生し、その旨を表示します。`--no-log-replay` を指定すると、データベースを収集されたままの状態で読み取ります。詳しくは [ESE ログの再生](../commands/ese-recover.md) を参照してください。

`-d` は `CertLog` 配下の `.edb` を調べ、ほかの場所にある CA データベースも `Requests` テーブルで識別します。移動後の CA を調べるには、収集した `SYSTEM` ハイブを含むホスト全体を指定します。`auto-parse` は同一ホストの収集済みドライブ内で `DBDirectory`、`DBLogDirectory`、`DBSystemDirectory` を参照し、データベース、ログ、チェックポイントを探します。ドライブを 1 つだけ指定した場合は、その範囲内を調べます。イメージ内の未登録のバックアップは ESE ファイルの先頭 4 MiB を調べて識別します。見つからない場合は既知のファイルを `-f` で指定してください。

## 分析時の注意点 { #analyst-cautions }

- **注記は手がかりであり、結論ではありません。** Web サーバーの証明書はホスト名を指定しますし、登録エージェントはほかのユーザーのために証明書を要求します。また、名前を変更したアカウントも、それまでの証明書を保持し続けます。判断する前に、テンプレート、呼び出し元、要求属性を確認してください。
- **要求者と呼び出し元。** `Requester` は証明書の対象となるアカウントで、`Caller` は要求を送信したアカウントです。登録エージェントがほかのユーザーの代理で登録すると、両者は異なります (ESC3 はこれを悪用します)。
- CA の `UPN` 列（`$UPN`）と証明書の SAN を比較します。登録前に変更された名前を CA が記録することもあります。クライアント認証用の証明書では両者が一致していても、同一アカウントの過去の発行記録と異なれば注記が付きます。要求者のアカウント名と異なり、ドメイン部分がない場合や、コンピューター アカウント、ビルトインの Administrator、この CA に証明書を要求した別のアカウントを示す場合も注記が付きます。メールアドレス形式の UPN のように、アカウント名と異なるだけでは注記は付きません。ドメインコントローラーのイベント [5136](https://learn.microsoft.com/en-us/windows/security/threat-protection/auditing/event-5136) で `userPrincipalName` の変更を確認してください。このデータベースだけでは ESC9 や ESC10 と断定できません。
- **SID の照合はデータベース内で行います。** SID がアカウントに結び付けられるのは、同じデータベースにあるそのアカウント自身の証明書を通じてだけです。そうした証明書がない場合に認識できるのは、ドメインの組み込み Administrator アカウント (RID 500) だけです。
- **拒否または失敗した要求からは、何が要求されたかがわかります。** その名前と用途は、証明書ではなく `CertificateExtensions` の行から取得されます (`ExtensionSource` は `CertificateExtensions` になります)。
- **CA の時計。** `SubmittedTime`、`ResolvedTime`、`RevokedTime` は CA の時刻で、UTC です。`NotBefore` は、時計のずれを見込んで、通常は送信の 10 分前になります。`RevocationEffectiveTime` は証明書を失効させた管理者が選ぶ時刻で、過去の時刻にすることもできます。
- 公開記録だけでは、ドメインコントローラーがリストを確認したか、ログオンに成功したかは分かりません。
- **欠番は削除の証拠ではありません。** 管理者は行を削除できます (`certutil -deleterow`) が、CA の再起動後に ESE が `RequestID` を飛ばすこともあります。Windows 自身の ESE で書き込んだ Juntei の合成テスト データベースにも、このような欠番があります。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-ese certlog <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find CA databases (.edb in CertLog folders, or with the CA tables)
  -f, --file <FILE>      Parse one CA database, whatever its name
      --no-log-replay    Read a dirty database as it is

Output:
  -o, --output <FILE>       Save records
      --crl-output <FILE>   Also save certificate revocation lists in this format
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-ese certlog -d CertLog -o certlog.csv --crl-output crls.csv
juntei parse-ese certlog -f EXAMPLE-CA.edb -t jsonl | jq 'select(.IdentityNotes | length > 0)'
juntei parse-ese certlog -f EXAMPLE-CA.edb -t jsonl \
  | jq 'select(.ClientAuthentication | length > 0) | {RequestID, Requester, SanUPN, Template}'
```

既定のファイル形式は CSV です。`-t json` または `-t jsonl` を指定して `-o` を指定しない場合、レコードは標準出力に書き込まれます。それ以外で `-o` を指定しない場合は、概要だけが表示されます。概要には、処理結果ごとの要求数、デコードされた証明書の数、ID の注記がある要求の数、証明書でほかの ID としてクライアント認証ができる要求の数が表示されます。既存の出力を上書きするには `-C` を追加してください。`-C` を指定しても、入力ファイルの上に出力が書き込まれることはありません。

要求はデータベースのパス順、次に `RequestID` 順に並びます。要求のない証明書も保持します。欠損やデコードエラーは `Problems` とログで確認します。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `SubmittedTime` | CA が要求を受け付けた時刻 (`SubmittedWhen`、UTC)。 |
| `ResolvedTime` | CA が要求を発行、拒否、または失敗として処理した時刻 (`ResolvedWhen`、UTC)。保留キューから発行された要求の場合は、発行された時刻です。 |
| `RevokedTime` | 失効が記録された時刻 (`RevokedWhen`、UTC)。 |
| `RevocationEffectiveTime` | 失効が適用される開始時刻 (`RevokedEffectiveWhen`、UTC)。管理者が設定したとおりの値です。 |
| `RequestID` | データベース内での要求の番号。 |
| `Disposition`、`DispositionValue` | 要求がどうなったかと、保存されている数値 ([処理結果](#dispositions) を参照)。 |
| `Requester` | 要求の対象となるアカウント (`DOMAIN\user`。コンピューター アカウントは末尾が `$` です)。 |
| `Caller` | 要求を送信したアカウント。 |
| `RequestMachine` | `rmd` 属性にある要求元コンピューターの DNS 名、または `ccm` にあるその名前。 |
| `Template` | テンプレートの名前。`CertificateTemplate` 属性、証明書のテンプレート名の拡張機能、または名前が入っている場合は CA の `$CertificateTemplate` から取得します。 |
| `TemplateOID` | テンプレートのオブジェクト識別子 (バージョン 2 以降のテンプレート)。 |
| `SubjectDN` | CA が記録した証明書のサブジェクト、または証明書に含まれるサブジェクト。 |
| `RequestSubjectDN` | 要求が求めたサブジェクト。 |
| `UPN` | CA の `$UPN` (前述の注意点を参照)。 |
| `SanUPN`、`SanDNS`、`SanEmail`、`SanURL` | これらの種類のサブジェクト代替名。 |
| `SanSID` | 強力なマッピングの形式 `tag:microsoft.com,2022-09-14:sid:<SID>` の SAN URL に含まれる SID。 |
| `SanOther` | その他のサブジェクト代替名。`GUID={…}` (コンピューターのディレクトリ オブジェクトの GUID)、`IP=`、`DirName=`、`RID=`、およびその他の名前を表す `<OID>=#<hex>` です。 |
| `ExtensionSID` | SID 拡張機能の SID。Windows はこれを強力な証明書マッピングに使用します。 |
| `ExtensionSource` | 名前、用途、SID を読み取った場所。`Certificate`、または証明書のない要求の場合は `CertificateExtensions` です。 |
| `RequestedSAN` | 要求者が送信したとおりの `SAN` 要求属性 (`upn=…&dns=…`)。CA がこれを使用するのは、`EDITF_ATTRIBUTESUBJECTALTNAME2` が設定されている場合だけです (ESC6)。 |
| `EnhancedKeyUsage`、`ApplicationPolicies` | 2 つの拡張機能に含まれる用途の名前 (名前のないオブジェクト識別子はそのまま)。 |
| `ClientAuthentication` | 証明書でクライアントを認証できる用途。`Client Authentication`、`Smart Card Logon`、`PKINIT Client Authentication`、`Any Purpose` のいずれか、またはどちらの拡張機能もない証明書の場合は `No EKU (any purpose)` です。証明書がデコードされなかった場合は空です。 |
| `IdentityNotes` | 要求またはその証明書がほかの ID を指定している箇所 ([ID の注記](#identity-notes) を参照)。 |
| `SerialNumber` | 証明書のシリアル番号 (小文字の 16 進数)。 |
| `NotBefore`、`NotAfter` | 証明書の有効期間 (UTC、秒単位)。 |
| `CertificateHash` | 証明書の SHA-1 ハッシュ (拇印)。 |
| `KeyAlgorithm`、`KeyLength` | 公開キーのアルゴリズムと、ビット単位の長さ。 |
| `IssuerDN` | 証明書の発行者。 |
| `RequestType`、`RequestTypeValue` | 要求の形式と送られ方 (`PKCS10, Full Response`)、および保存されている数値。 |
| `RequestFlags`、`RequestFlagsValue` | 要求フラグの名前 (`Force UTF-8`、`Enroll on behalf of`、`Renewal`、`Publish error` など) と、保存されている数値。 |
| `StatusCode`、`Status` | HRESULT で表した結果と、その名前 (`CERTSRV_E_TEMPLATE_DENIED`)。 |
| `DispositionMessage` | CA のメッセージ。理由が付いた `Denied by Policy Module` や、`Resubmitted by DOMAIN\admin` などです。 |
| `RevocationReason`、`RevocationReasonValue` | 証明書が失効した理由 (`Key compromise`、`Superseded`、`Certificate hold` など) と、保存されている数値。証明書が失効していない場合は空です。 |
| `RequestAttributes` | すべての要求属性 (`name=value` の形式)。 |
| `Extensions` | その要求の `CertificateExtensions` のすべての行。オブジェクト識別子、名前、追加した者、重要 (critical) か無効かを示します。 |
| `SourceFile` | データベース。入力ディレクトリからの相対パスです。 |
| `Problems` | 読み取れなかった内容と、証明書と一致しない CA の列。省略しないでください。 |

JSON と JSONL は同じフィールドを同じ順序で保持します。数値は数値のまま、リストは配列になり、空の値は `null` です。CSV では、リストの項目は `|` で区切られます。

## 処理結果 { #dispositions }

| 値 | `Disposition` | 意味 |
|---:|---|---|
| 8 | `Active` | 処理中 |
| 9 | `Pending` | 証明書マネージャーによる発行または拒否を待っている |
| 12 | `Foreign certificate` | 別の CA からインポートされた証明書 |
| 15 | `CA certificate` | CA 自身の証明書 |
| 16 | `CA certificate chain` | CA のチェーンに含まれる証明書 |
| 17 | `KRA certificate` | キー回復エージェントの証明書 |
| 20 | `Issued` | 発行済み |
| 21 | `Revoked` | 発行後に失効 |
| 30 | `Failed` | CA が処理できなかった (要求でテンプレートが指定されていなかった場合など) |
| 31 | `Denied` | ポリシー モジュールまたは証明書マネージャーが拒否した |

## ID の注記 { #identity-notes }

各注記は、見つかった内容を示します。順序は次のとおりです。

| 注記 | 条件 |
|---|---|
| `Allows client authentication for an identity other than the requester: …` | この下にある 6 つの注記 (RID 500 の注記まで) のいずれかがあり、かつ証明書でクライアント認証ができる場合 (その用途が列挙されます)。 |
| `SAN UPN … does not match the requester …` | UPN のユーザー部分が要求したアカウントの名前ではなく、UPN が CA の `$UPN` でもない場合。 |
| `SAN DNS name … does not match the requesting computer …` | コンピューターが、自身のものではないホスト名の証明書を要求した場合 (自身の名前の親ドメインは注記されません)。 |
| `SAN DNS name … is in a client authentication certificate requested by a user account` | ユーザーが、ホストを指定したクライアント認証用の証明書を要求した場合。 |
| `SID … is in the SID extension of the certificate that … requested (request …)` | SID 拡張機能または SAN URL の SID が、データベース内にあるアカウント自身の証明書から、別のアカウントのものだとわかる場合。 |
| `SID … differs from SID … in the SID extension of the requester's certificate of request …` | 要求者自身の証明書に、別の SID が含まれている場合。 |
| `SID … is a domain's built-in Administrator account (RID 500)` | SID が `-500` で終わり、要求者が `Administrator` という名前のアカウントではなく、その SID の持ち主を示す証明書がデータベース内にない場合。 |
| `SAN URL SID … differs from the SID extension …` | 証明書が 2 つの異なる SID を指定している場合。 |
| `The SAN request attribute asked for … (…)` | `SAN` 属性が、要求者のものではない UPN、DNS 名、または SID URL を求めた場合。発行された証明書にそれが含まれているかどうかも示されます。 |
| `Submitted by … on behalf of …` | 呼び出し元が要求者ではない場合。 |
| `SAN UPN … matches the CA record …` | SAN と CA の記録した UPN は一致しますが、同一アカウントの過去の要求と異なるか、アカウント名と不審な形で異なります（上記の注意点を参照）。登録前の UPN の変更を調べてください。 |

## 証明書失効リスト（CRL） { #crls }

`-o` とともに `--crl-output` を指定すると、`CRLs` テーブルを同じ形式の別ファイルに保存します。空のリストも含め、リストごとに 1 行です。`auto-parse` は `Accounts/CertLog-CRLs.csv` または対応する JSON ファイルに保存します。`super-timeline` には初回公開日時と、それと異なる場合の最終公開試行日時が表示されます。予定日時は除外されます。

| フィールド | 解釈 |
|---|---|
| `IssuerDN`, `CA-KeyID`, `CRL-RowID`, `PartitionIndex`, `CRL-Number`, `Kind`, `MinBase` | 発行者と CA キー、行、パーティション、リスト番号、種別、基準となる最小の基本 CRL 番号。 |
| `ThisUpdateTime`, `NextUpdateTime`, `EffectiveTime`, `PropagationCompleteTime` | 有効期間、発効日時、配布完了の推定日時。 |
| `ThisPublishTime`, `LastPublishTime`, `NextPublishTime` | 初回公開日時、最終試行日時、次回公開予定日時。 |
| `PublishAttempts`, `PublishFlags`, `PublishFlagsValue`, `PublishStatusCode`, `PublishError` | 試行回数、フラグとその数値、状態と詳細。状態がゼロなら CA は成功を報告しています。 |
| `EntryCount`, `SerialNumbers`, `RemovedSerialNumbers` | 記録された件数、掲載されたシリアル番号と、そのうちリストから削除された番号。 |
| `SHA256`, `SourceFile`, `Problems` | エンコードされたリストのハッシュ、元のデータベース、読み取りエラー。 |

基本 CRL と該当する差分 CRL の両方でシリアル番号を確認します。削除（理由コード 8）は保留の解除を示すことがあります。各 CRL の先頭 65,536 件までを表示し、省略があれば明記します。署名の検証は行いません。長い値の読み取り上限は 1 行あたり 16 MiB です。大きなリストにシリアル番号が見当たらない場合は、読み取りエラーも確認してください。

## タイムラインでの扱い { #timeline-behavior }

`auto-parse` は、レコードを `Accounts/CertLog.csv` (または `.json`/`.jsonl`) に保存し、統合された `-j` タイムラインに追加します。`-Z` は、`NotBefore` と `NotAfter` を含むすべての時刻フィールドを変換します。`super-timeline` は、要求ごとに最大 3 つのイベントを作成します。ユーザーには要求者が入り、パスには最初の SAN UPN、それがなければ最初の SAN DNS 名、それもなければサブジェクトが入ります。

| フィールド | イベント |
|---|---|
| `SubmittedTime` | `AD CS certificate request submitted` |
| `ResolvedTime` | `AD CS certificate issued`、`AD CS certificate request denied`、`AD CS certificate request failed`、またはその他の処理結果の場合は `AD CS certificate request resolved` |
| `RevokedTime` | `AD CS certificate revoked` |

有効期間、失効の適用開始時刻、ID の注記は詳細に残ります。

## 調査戦略 { #investigation-strategy }

1. まず、概要にある「ほかの ID としてクライアント認証ができる証明書」の件数を確認し、該当するレコードの `IdentityNotes`、`Template`、`RequestAttributes` を読みます。
2. 不審な証明書については、ドメイン コントローラーのセキュリティ ログで、その証明書を使った Kerberos 認証 (証明書のフィールドを含むイベント 4768) と Schannel のログオンを検索し、ほかの証拠からもシリアル番号と拇印を探します。
3. `SAN` 属性または登録者が指定したサブジェクトとともに使われたテンプレートと、それらを要求したアカウントを確認し、Active Directory 上のテンプレートの設定と比較します。
4. 登録エージェントの活動については `Caller` と `Requester` を比較し、証明書マネージャーが再送信した要求については `DispositionMessage` を確認します。
5. 不審な証明書が失効したかどうか (`RevokedTime`) と、その後にそれらを含む CRL が公開されたかどうかを確認します。

## テストしたバージョン { #tested-versions }

テストには、fox-it/dissect.database のテストに含まれる Windows Server 2019 の CA の公開データベース (3 件の ESC1 要求を含む) と、Windows 11 自身の ESE で同じレイアウトに書き込み、トランザクション ログとともにダーティな状態のまま残した合成データベースを使用しています。すべての要求のすべてのフィールドを、dissect.database と Python の `cryptography` パッケージによる読み取り結果と比較しました。[パーサーの検証](../resources/validation.md#ad-cs-certification-authority-database) を参照してください。

## さらに詳しい情報 { #further-details }

- [Microsoft: MS-CSRA, Certificate Services Remote Administration Protocol](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/)
- [Microsoft: KB5014754、Windows ドメイン コントローラーでの証明書ベースの認証の変更](https://support.microsoft.com/en-us/topic/kb5014754-certificate-based-authentication-changes-on-windows-domain-controllers-ad2c23b0-15d8-4340-a468-4d4f3b188f16)
- [Microsoft: certutil](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/certutil)
- [SpecterOps: Certified Pre-Owned](https://specterops.io/wp-content/uploads/sites/3/2022/06/Certified_Pre-Owned.pdf)
- [fox-it/dissect.database](https://github.com/fox-it/dissect.database)
- [Velociraptor: Windows.ADCS.CertificateAuthority.EDB](https://docs.velociraptor.app/exchange/artifacts/pages/windows.adcs.certificateauthority.edb/)
- [ユーザーアクセスログ (UAL)](ual.md): CA の役割のクライアント (日ごと)
- [Microsoft MS-CSRA §3.1.1.4.1](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/57f94966-f12a-479b-8ba6-f085704f274e)
- [Microsoft MS-CSRA §3.1.1.4.2](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/814bb512-c0be-4812-867c-c2603a12ac8c)
- [RFC 5280 §5.3.1](https://www.rfc-editor.org/rfc/rfc5280.html#section-5.3.1)
- [Microsoft AD CS · DBDirectory](https://learn.microsoft.com/en-us/troubleshoot/windows-server/certificates-and-public-key-infrastructure-pki/move-certificate-server-database-log-files)
