# 監査ポリシー { #audit-policy }

## 監査ポリシーとは { #what-it-is }

監査ポリシーは、Windows がどのセキュリティ イベントをセキュリティ イベント ログに記録するかを決めます。ポリシーはサブカテゴリごとに設定され (Windows 10 と 11 では 59 個)、それぞれ成功、失敗、その両方を記録するか、何も記録しません。

ポリシーが `auditpol`、ローカル セキュリティ ポリシー、グループ ポリシーのどれで設定されたものであっても、LSA は有効なポリシーを `SECURITY` ハイブに保存します。

<span class="evidence-strength">この証拠から判断できること:</span> ハイブの最終書き込み時点で、これらのイベントを記録する、または記録しない設定になっていました。あるサブカテゴリの監査が無効なら、そのイベントがないことから活動の有無は判断できません。

## 場所 { #location }

```text
C:\Windows\System32\config\SECURITY
Policy\PolAdtEv          (default value)
```

Windows Vista 以降の値には、12 バイトのヘッダー、カテゴリ順に並んだサブカテゴリごとの設定、各カテゴリのサブカテゴリ数がこの順に入っています。バージョンによる違いはこのサブカテゴリ数だけで、新しいバージョンはカテゴリの末尾にサブカテゴリを追加しています (読み取った Windows 8.x と Server 2012 R2 のハイブでは 56 個、Windows 10、11、Server 2022 では 59 個)。カテゴリごとに設定が 1 つずつ並ぶ値 (Vista より前の Windows のレイアウト) はデコードしません。Juntei はレコードを 1 つ書き込み、値のバイトを `DataRaw` に、サポートされていないレイアウトであることを `Problems` に記録します。

`SECURITY` をそのトランザクション ログとともに収集してください。ホスト名がわかるように、そのシステムの `SYSTEM` ハイブも収集してください。

## 分析時の注意点 { #analyst-cautions }

- **不明なデータは不明のまま扱います。** サポートされていないリビジョンは、診断情報とともにそのまま保持します。設定フラグが不明な場合、`Success` と `Failure` は空になり、監査されている設定の数にも含めません。カウント テーブルが破損していても、予約済みのワードが別の監査設定として扱われることはありません。キャプチャには、名前と GUID の一覧にない追加のスロットが含まれることがあります。それらの設定と数値の `SubcategoryID` は、名前と GUID を空にして保持します。対応付けられないスロットがあること自体は、破損の証拠ではありません。


- **順序は Windows 独自のものです。** カテゴリ内の設定は、サブカテゴリの GUID 順ではなく、メッセージ ID 順に並んでいます。特殊なログオン (`%%12548`、ログオン/ログオフのインデックス 4) は IPsec クイック モードより前にあります。GUID 順で読み取るツールは、Windows 10 の既定値を、特殊なログオンが「監査なし」、IPsec クイック モードが「成功」と報告してしまいます。`SubcategoryID` はイベント 4719 (システム監査ポリシーが変更されました) に記録される ID と同じなので、両者を照合できます。
- **記録されるのは有効なポリシーで、その設定元ではありません。** グループ ポリシーとローカル ポリシーは同じ値を書き込みます。何を適用する予定だったかは、グループ ポリシーの `audit.csv` (SYSVOL と `C:\Windows\System32\GroupPolicy` にある、ポリシーの `Machine\Microsoft\Windows NT\Audit\audit.csv`) でわかります。
- **時間の経過による変化:** `KeyLastWrittenUTC` は、ポリシーが最後に変更されたおおよその日時です。イベント 4719 は変更のたびに記録されます (セキュリティ ログに残っている限り)。攻撃者は監査をオフにし、その後で再びオンに戻すことができます。
- **サブカテゴリとカテゴリ:** Windows Vista 以降では、Windows はサブカテゴリの設定を使用します (`SCENoApplyLegacyAuditPolicy` セキュリティ オプションがオフで、従来のカテゴリ単位のポリシーがそれを上書きしている場合を除きます)。
- **イベント:** `Events` には、Microsoft の高度な監査ポリシー設定のドキュメントに基づいて、各サブカテゴリの主なイベントが入ります。これらは調査で通常探すイベントであり、そのサブカテゴリが記録するすべてのイベントではありません。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-registry auditpol <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find SECURITY hives
  -f, --file <FILE>      Parse one SECURITY hive
      --log1/--log2      Supply transaction logs explicitly
      --no-logs          Do not replay logs

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
```

```bash
juntei parse-registry auditpol -d collection/ -o auditpol.csv
juntei parse-registry auditpol -f SECURITY -t jsonl | jq -r 'select(.Setting == "none") | .Subcategory'
```

概要には、ハイブごとに、レイアウト、監査されている設定の数、ポリシーが最後に書き込まれた日時が表示されます。続いて、成功と失敗の両方、成功のみ、失敗のみで監査されている項目を一覧にし、最後に監査されていないサブカテゴリをその主なイベントとともに示します。これらのイベントは、取得したポリシーでは無効になっています。ただし、それより前の活動の時点でも同じポリシーだったとは限りません。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `Host`, `SourcePath` | ホスト (システムの `SYSTEM` ハイブから取得) と `SECURITY` ハイブ。 |
| `Layout` | `subcategories`。値をデコードできない場合は空です。 |
| `Category`, `Subcategory` | `auditpol` での名前。 |
| `SubcategoryGUID`, `SubcategoryID` | サブカテゴリの GUID と、イベント 4719 に記録される形式のメッセージ ID (`%%12548`)。 |
| `Setting` | `none`、`success`、`failure`、または `success_and_failure`。 |
| `Success`, `Failure` | 成功と失敗を記録するかどうか。 |
| `Events` | サブカテゴリの主なイベント ID。 |
| `KeyLastWrittenUTC` | `PolAdtEv` の最終書き込み日時。ポリシーが最後に変更されたおおよその日時です。 |
| `DataRaw` | 値全体をデコードできない場合の、値のバイト列 (16 進数)。 |
| `TransactionLogStatus`, `LogsApplied` | レジストリ復旧の状況 (トランザクション ログの適用)。 |
| `Problems` | 不明またはサポートされていないレイアウトやサイズ、合計が合わないカウント、3 を超える値。 |

## 調査戦略 { #investigation-strategy }

1. 何かが起きなかったと結論付ける前に、そのサブカテゴリが監査されていたかを確認してください: プロセス作成 (4688)、ログオン (4624、4625)、特殊なログオン (4672)、その他のオブジェクト アクセス イベント (スケジュールされたタスク、4698)、セキュリティ システムの拡張 (サービスのインストール、4697)、ユーザー アカウントの管理とセキュリティ グループの管理 (4720、4732)、ファイル共有 (5140)、Kerberos (4768、4769)。
2. ポリシーとセキュリティ ログを比較します。現在は監査されていないサブカテゴリのイベントがログにある場合、ポリシーが変更されています。イベント 4719 と、最近の `KeyLastWrittenUTC` を探してください。
3. グループ ポリシーの `audit.csv` と比較し、ドメイン全体のポリシーかローカルでの変更かを見分けます。
4. `PolAdtEv` の以前のバージョンは、`parse-registry read --recover-deleted` とトランザクション ログで探します。

## さらに詳しい情報 { #further-details }

- [Microsoft: 高度なセキュリティ監査ポリシー設定](https://learn.microsoft.com/en-us/previous-versions/windows/it-pro/windows-10/security/threat-protection/auditing/advanced-security-audit-policy-settings)
- [Microsoft: 監査定数 (サブカテゴリ GUID)](https://learn.microsoft.com/en-us/windows/win32/secauthz/auditing-constants)
- [Microsoft: 4719(S) システム監査ポリシーが変更されました](https://learn.microsoft.com/en-us/previous-versions/windows/it-pro/windows-10/security/threat-protection/auditing/event-4719)
- [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser)
