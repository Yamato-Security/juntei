# LSA シークレット { #lsa-secrets }

## LSA シークレットとは { #what-they-are }

ローカル セキュリティ機関 (LSA) は、`SECURITY` ハイブにシークレットを保存します。シークレットには、自動ログオンのパスワード、サービスの実行アカウントのパスワード、コンピューター アカウントのドメイン パスワード、DPAPI のシステム キー、キャッシュされたドメイン ログオンの暗号化に使うキーがあります。LSA はキャッシュされたドメイン ログオンも保持しているため、ドメイン ユーザーはドメイン コントローラーに接続できなくてもサインインできます。

`parse-registry lsa-secrets` は、システムが保持するシークレットとそれぞれが設定された時刻、キャッシュされたログオンを何件保持して何件使用しているかを一覧表示します。**読み取るのは名前と時刻だけです。何も復号せず、シークレットのバイト列の読み取りも書き込みも行いません。** Juntei は証拠を読み取るツールであり、資格情報は抽出しません。

<span class="evidence-strength">この証拠から判断できること:</span> システムはこの名前のシークレットを保持しており、それはこの時刻に設定されました。サービスのシークレット (`_SC_<service>`) は、そのサービスの実行アカウントのパスワードを LSA が保存していることを意味します。

## 場所 { #location }

```text
C:\Windows\System32\config\SECURITY
Policy\Secrets\<name>\CurrVal    the current value (encrypted)
Policy\Secrets\<name>\OldVal     the previous value
Policy\Secrets\<name>\CupdTime   when the current value was set (FILETIME)
Policy\Secrets\<name>\OupdTime   when the previous value was set
Cache\NL$1 … NL$n                cached domain logons, one slot each
Cache\NL$Control                 how many slots Windows keeps
```

| 名前 | 種類 | 内容 |
|---|---|---|
| `DefaultPassword` | `autologon` | Winlogon が自動サインインに使うパスワード。 |
| `_SC_<service>` | `service_account` | `<service>` の実行アカウントのパスワード。 |
| `$MACHINE.ACC` | `machine_account` | ドメインにおけるコンピューター アカウントのパスワード。 |
| `DPAPI_SYSTEM` | `dpapi_system` | システムの DPAPI キー。 |
| `NL$KM` | `cached_logon_key` | キャッシュされたログオンの暗号化に使われるキー。 |
| `L$_SQSA_<SID>` | `security_questions` | ローカル アカウントのセキュリティの質問 (Windows 10 以降)。 |
| `RasDialParams!<SID>#n`, `L$_Ras…` | `ras_credentials` | ダイヤルアップと VPN の資格情報。 |
| `L$…`, `G$…`, `M$…` | `local`, `global`, `machine` | その他のプライベート データ。`LsaStorePrivateData` が付けるプレフィックスで分類します。 |

`SECURITY` とそのトランザクション ログ、およびホスト名がわかる同じシステムの `SYSTEM` ハイブを収集します。

## 分析時の注意点 { #analyst-cautions }

- **値ではなく名前と時刻。** 値にデータがあるかどうかはサイズから判断します。内容は読み取りません。
- **`DefaultPassword` があっても自動ログオンとは限りません。** このシークレットは、自動サインインしたことのないシステムも含め、ほとんどのシステムに存在します。自動ログオンが構成されているかどうかは、`SOFTWARE` の `Microsoft\Windows NT\CurrentVersion\Winlogon` (`AutoAdminLogon`、`DefaultUserName`) でわかります。`CurrentSetUTC` が最近の時刻であれば、説明が必要な変更です。
- **サービスのシークレット:** `_SC_<service>` は、パスワードを持つアカウントでサービスを実行するよう設定されたときに作られます。`parse-registry services` (`ObjectName`) と比較し、最近インストールされたサービスや不明なサービスを探します。サービスが削除された後もシークレットが残ることがあります。
- **時刻:** `CurrentSetUTC` と `OldSetUTC` は、Windows が現在の値と以前の値を設定した時刻です。`$MACHINE.ACC` のパスワードは既定で 30 日ごとに変更されるため、その時刻も更新されていきます。`KeyLastWrittenUTC` と `CurrVal`/`OldVal` キーの時刻は、シークレットが最後に変更された時刻の目安になります。
- **キャッシュされたログオン:** レコードにユーザー名が記録されているスロットは使用中です。レコードのヘッダーは暗号化されておらず、読み取るのはユーザー名の長さだけです。`CachedLogonsKept` は `NL$Control` に記録された数で、`CachedLogonsCount` (既定値は 10) に従います。使用中のスロットがあれば、ドメイン ユーザーが対話型でサインインしたことを意味し、その資格情報はハイブからオフラインで解読される可能性があります。ユーザー名は暗号化されており、デコードしません。完全なヘッダーと整合するユーザー名の長さを持つ、検証済みのバイナリ レコードだけを使用中として数えます。`Problems` に破損したスロットが報告されている場合、使用中の数は検証済みのスロットだけを数えたものです。破損したスロットを空とは解釈しないでください。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-registry lsa-secrets <INPUT> [OPTIONS]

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
juntei parse-registry lsa-secrets -d collection/ -o lsa-secrets.csv
juntei parse-registry lsa-secrets -f SECURITY -t jsonl | jq 'select(.Kind == "service_account")'
```

概要には、ハイブごとに各シークレットとその種類、設定された時刻が表示されます。続いて、LSA がアカウントのパスワードを保存しているサービスの名前と、使用中のキャッシュされたログオン スロットの数が表示されます。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `Host`, `SourcePath` | ホスト (システムの `SYSTEM` ハイブから)、および `SECURITY` ハイブ。 |
| `Secret`, `Kind` | シークレットの名前と種類 (上の表を参照)。キャッシュされたログオンのレコードでは `Cache` と `cached_logons`。 |
| `ServiceName`, `UserSID` | `_SC_` シークレットの対象となるサービスと、名前に含まれるユーザーの SID (`L$_SQSA_`、`RasDialParams`)。 |
| `CurrentSetUTC`, `OldSetUTC` | `CupdTime` と `OupdTime`: 現在の値と以前の値が設定された時刻。 |
| `HasCurrentValue`, `HasOldValue` | `CurrVal` と `OldVal` にデータがあるかどうか。 |
| `CurrentValueLastWrittenUTC`, `OldValueLastWrittenUTC`, `KeyLastWrittenUTC` | `CurrVal` キー、`OldVal` キー、シークレットのキーの最終書き込み時刻。 |
| `CachedLogons`, `CachedLogonsInUse`, `CachedLogonsKept` | キャッシュされたログオンのレコード: スロット、使用中のスロット、および `NL$Control` の数。 |
| `TransactionLogStatus`, `LogsApplied` | レジストリ復旧の状況。 |
| `Problems` | 不正な形式または範囲外の時刻 (時刻のメタデータだけを表示します)、破損したキャッシュ ヘッダー、キャッシュ値の型の誤り、読み取れないキー。 |

## 調査戦略 { #investigation-strategy }

1. 不明なサービスや最近インストールされたサービスの `_SC_` シークレットを探し、`parse-registry services` やイベント 7045 (サービスのインストール) と照合します。
2. `DefaultPassword` の時刻を `Winlogon` の自動ログオン設定と照らし合わせます。
3. ドメイン メンバーでは、使用中のキャッシュされたログオン スロットと、`Cache` の最終書き込み時刻を記録します。
4. シークレットの時刻をタイムラインと比較します。侵入が疑われる期間に設定されたシークレットは、新しいサービス アカウント、自動ログオンの設定、マシン アカウントの変更を示している可能性があります。

## さらに詳しい情報 { #further-details }

- [Microsoft: プライベート データ オブジェクト](https://learn.microsoft.com/en-us/windows/win32/secmgmt/private-data-object)
- [Microsoft: キャッシュされたドメイン ログオン情報](https://learn.microsoft.com/en-us/troubleshoot/windows-server/user-profiles-and-logon/cached-domain-logon-information)
- [libyal winreg-kb: キャッシュされた資格情報](https://github.com/libyal/winreg-kb/blob/main/docs/sources/system-keys/Cached-credentials.md)
- [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser)
