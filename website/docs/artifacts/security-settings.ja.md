# セキュリティ設定 { #security-settings }

Juntei はアーティファクトのレコード、メタデータ、解析時の診断情報を保持します。パーサー固有の検知ルールは Juntei Pro で評価します。Persistence Hunter の既存チェックとポリシープロファイルは引き続き利用できます。

## セキュリティ設定とは { #what-they-are }

攻撃者は、見つからないようにするため、また資格情報を手に入れるために、Windows のセキュリティ設定を変更します。Microsoft Defender をオフにしたり自分のツールを除外に追加したり、Windows に平文のパスワードを保持させたり、リモート デスクトップを開放したり、ファイアウォールをオフにしたり、PowerShell のログ記録を止めたりします。これらの設定はレジストリに保存されています。

- **`SOFTWARE`:** Defender とその除外およびポリシー、UAC、リモート デスクトップとファイアウォールのポリシー、PowerShell の実行ポリシー、ログ記録のポリシー、AMSI プロバイダー、システムの復元、イベント ログのチャネル。
- **`SYSTEM`** (コントロール セットごと): `WDigest`、LSA 保護、Credential Guard、Restricted Admin、NTLM、リモート デスクトップ、ファイアウォールのプロファイル、SMBv1、最終アクセス日時、各イベント ログのサイズ。
- **`NTUSER.DAT`:** ユーザーの PowerShell の実行ポリシーとログ記録のポリシー、Windows Script Host の AMSI。

`parse-registry security-settings` は、見つかった設定をそれぞれ 1 つのレコードとして報告します。各レコードには、設定の値とその値の意味が含まれます。

<span class="evidence-strength">この証拠から判断できること:</span> ハイブが保存された時点で、この設定はこの値であり、キーの最終書き込み日時はこの日時でした。保護を弱める設定は調査の手がかりであり、侵害の証拠ではありません。管理者、グループ ポリシー、ほかのセキュリティ製品、古いバージョンの Windows もこれらの値の一部を設定します。そうしたことがよくある値については、値の意味の説明にその旨を記載しています。

## 場所 { #location }

```text
C:\Windows\System32\config\SOFTWARE
  Microsoft\Windows Defender[\Real-Time Protection|\Features|\Spynet]
  Microsoft\Windows Defender\Exclusions\Paths|Extensions|Processes|IpAddresses|TemporaryPaths
  Policies\Microsoft\Windows Defender\…
  Microsoft\Windows\CurrentVersion\Policies\System                 UAC
  Policies\Microsoft\Windows NT\Terminal Services                  RDP policy
  Policies\Microsoft\WindowsFirewall\<profile>                      firewall policy
  Microsoft\PowerShell\1\ShellIds\Microsoft.PowerShell             ExecutionPolicy
  Policies\Microsoft\Windows\PowerShell\ScriptBlockLogging|ModuleLogging|Transcription
  Microsoft\AMSI\Providers\{CLSID}
  Microsoft\Windows NT\CurrentVersion\SystemRestore                DisableSR
  Microsoft\Windows\CurrentVersion\WINEVT\Channels\<channel>       Enabled, MaxSize
C:\Windows\System32\config\SYSTEM (ControlSet00N\…)
  Control\SecurityProviders\WDigest                                UseLogonCredential
  Control\Lsa                                                      RunAsPPL, LsaCfgFlags, DisableRestrictedAdmin, LmCompatibilityLevel
  Control\Terminal Server[\WinStations\RDP-Tcp]                    fDenyTSConnections, PortNumber, UserAuthentication
  Services\SharedAccess\Parameters\FirewallPolicy\<profile>        EnableFirewall
  Services\LanmanServer\Parameters                                 SMB1
  Control\FileSystem                                               NtfsDisableLastAccessUpdate
  Services\EventLog\<log>                                          MaxSize
C:\Users\<user>\NTUSER.DAT
  Software\Microsoft\PowerShell\1\ShellIds\Microsoft.PowerShell    ExecutionPolicy
  Software\Policies\Microsoft\Windows\PowerShell\…
  Software\Microsoft\Windows Script\Settings                       AmsiEnable
```

3 つのハイブすべてを、トランザクション ログとともに収集してください。収集の直前に変更された設定は、ログにしかない場合があります。

## 分析時の注意点 { #analyst-cautions }

- **保存されている設定は、実際に有効な保護の状態とは限りません。** 収集されたレジストリ値と、破損した値リストについての診断行が報告されます。データがないことは、既定値が使われていること、収集されていないソースにあること、または別の管理の仕組みが使われていることを反映している可能性があり、保護が有効または無効であることの証拠にはなりません。保存されている値は、Windows のバージョンと管理の状況に照らして評価してください。
- **従来の Defender のフラグは無視される場合があります。** `DisableAntiSpyware` と `DisableAntivirus` は、Defender が停止したことを証明しません。これらが適用されるかどうかは、プラットフォームのバージョン、オンボーディング、改ざん防止によって異なります。これらの従来の設定については [Microsoft の説明](https://learn.microsoft.com/en-us/windows-hardware/customize/desktop/unattend/security-malware-windows-defender-disableantispyware) を参照してください。
- **最近の管理された除外は、レジストリの取得データには含まれない場合があります。** プラットフォーム 4.18.25110.6 以降、Defender for Endpoint の構成管理を使用しているデバイスでは、除外の設定を取得するのに、サポートされている Defender の PowerShell コマンドレットが必要です。そのため、オフラインのレジストリに除外がなくても、除外が存在しないとは言えません。[Microsoft の構成ガイダンス](https://learn.microsoft.com/en-us/defender-endpoint/troubleshoot-settings) を参照してください。
- **保護が弱められていても、悪意があるとは限りません。** 例:
  - `DisableAntiSpyware` = 1 は、ほかのウイルス対策ソフトが登録されている間、Windows によっても設定されます。
  - サーバーでは、リモート デスクトップを意図的に開放していることがあります。
  - Windows 7 は、イベント ログのサイズが小さく、最終アクセス日時も更新しませんでした。
- **既定値はバージョンによって異なります。** 以前は既定だった値もあります。
  - `NtfsDisableLastAccessUpdate` は、Windows のバージョンとポリシーに照らして解釈してください。Windows 10 1803 以降では、`0x80000001` は最終アクセス日時の更新が無効になっているユーザー管理モードを表します。この値だけでは、誰が設定したのかはわからず、対話的に変更されたことの証明にもなりません。
  - `RunAsPPL`、`LsaCfgFlags`、`UseLogonCredential` は、Windows のバージョンによって既定値が変わっています。ホストのバージョンに合わせて解釈してください。
- **Defender の除外:** パス、拡張子、プロセス、アドレスごとに 1 つのレコードになります。除外は保護を弱める可能性があるため、`TemporaryPaths` も含めて、その範囲と設定元を確認してください。キー名だけでは、無害な除外とも攻撃者の活動とも判断できません。ユーザーが書き込めるフォルダー、`.ps1`/`.exe` の拡張子、LOLBins (`rundll32.exe`、`powershell.exe`) を探してください。
- **ポリシー キー** (`Policy` = True) は、グループ ポリシーやツールのほか、ポリシーがローカル設定より優先されることを知っている攻撃者によっても書き込まれます。ドメインの GPO と照合してください。
- **イベント ログのチャネル:** セキュリティに関係する 25 のチャネルだけが、Windows が既定でそれぞれを有効にしているかどうかとともに報告されます。たとえば、`TaskScheduler/Operational` と `DNS-Client/Operational` は既定では無効です。そのほかのチャネルには `parse-registry read` を使用してください。
- **キーの日時:** `KeyLastWrittenUTC` はキーの日時なので、この値が変更された日時とは限りません。`Policies` キー全体が一度に書き込まれることはよくあります。
- **コントロール セット:** 既定では、Windows が最後に使用したコントロール セットを読み取ります。`--all-control-sets` を指定すると、すべてのコントロール セットを読み取ります。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-registry security-settings <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find SOFTWARE, SYSTEM and NTUSER.DAT hives
  -f, --file <FILE>      Parse one hive
      --log1/--log2      Supply transaction logs explicitly
      --no-logs          Do not replay logs

Filtering:
      --all-control-sets  Every control set, not only the one in use

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
```

```bash
juntei parse-registry security-settings -d evidence/ -o settings.csv
juntei parse-registry security-settings -d evidence/ -t jsonl \
  | jq -r '[.Host, .Area, .KeyPath, .ValueName, .Value, .Meaning] | @tsv'
```

概要には、エリアごとの設定の数と、取得された Defender の除外の一覧が表示されます。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `Host`, `SourcePath`, `HiveType` | ホスト、ハイブ、およびそのタイプ (`SOFTWARE`、`SYSTEM`、`NTUSER.DAT`)。 |
| `ControlSet`, `IsCurrentControlSet` | `SYSTEM` の場合: コントロール セットと、それが Windows が最後に使用したものかどうか。`Select\Current` がない、または無効な場合は不明です。 |
| `User`, `UserSID` | `NTUSER.DAT` の場合: プロファイル フォルダーの名前、およびシステムの `ProfileList` からのユーザーの SID。 |
| `Area` | `defender`, `uac`, `credentials`, `remote_access`, `network`, `powershell`, `evidence`. |
| `Setting` | 設定の種類: `defender_disable_realtime_monitoring`、`defender_exclusion_path`、`uac_local_account_token_filter_policy`、`wdigest_use_logon_credential`、`rdp_deny_connections`、`powershell_script_block_logging`、`event_channel_enabled`、… |
| `Value` | 値: 10 進数の数値、文字列、または除外そのもの。値がその設定の型でない場合は空です。 |
| `Meaning` | 値の意味。 |
| `Policy` | キーが `Policies` キーの下にあるかどうか。 |
| `KeyPath`, `ValueName` | キーと値。除外では、値の名前が除外される項目です。AMSI プロバイダーには値の名前がありません。 |
| `KeyLastWrittenUTC` | キーの最終書き込み日時。 |
| `DataRaw` | 値がその設定の型でない場合の、値のバイト列 (16 進数)。 |
| `TransactionLogStatus`, `LogsApplied` | トランザクション ログによるレジストリ復旧の状況。 |
| `Problems` | 型が正しくない値と、読み取れないキー。 |

## 調査戦略 { #investigation-strategy }

1. すべてのホストを解析し、保存されている設定を比較します。1 つのホストにしかない設定は目立ちます。
2. 各 Defender の除外を、ホスト上で見つかったツールや Defender のログ (イベント 5007 に設定の変更が記録されます) と照らし合わせます。
3. キーの日時を、ログオン、サービスのインストール、プロセスの作成と関連付けます。`reg.exe`、`Set-MpPreference`、`netsh advfirewall`、`powershell` のコマンド ラインを探します (イベント 4688、Sysmon 1 と 13、PowerShell 4104)。
4. 資格情報に関する設定 (`WDigest`、`RunAsPPL`、`LocalAccountTokenFilterPolicy`、`DisableRestrictedAdmin`) については、その後に資格情報のダンプや pass-the-hash が行われていないかを調べます。
5. 既定値に戻すために削除された値には `parse-registry read --recover-deleted` を、古いコントロール セットには `--all-control-sets` を使用します。

## 詳細情報 { #further-details }

- [Microsoft: Microsoft Defender ウイルス対策の除外を構成して検証する](https://learn.microsoft.com/en-us/defender-endpoint/configure-exclusions-microsoft-defender-antivirus)
- [Microsoft: ユーザー アカウント制御の設定と構成](https://learn.microsoft.com/en-us/windows/security/application-security/application-control/user-account-control/settings-and-configuration)
- [Microsoft: 追加の LSA 保護を構成する](https://learn.microsoft.com/en-us/windows-server/security/credentials-protection-and-management/configuring-additional-lsa-protection)
- [Microsoft: about_Logging_Windows](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_logging_windows)
- [MITRE ATT&CK T1562.001: Impair Defenses: Disable or Modify Tools](https://attack.mitre.org/techniques/T1562/001/)
- [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser)
- [Microsoft: NTFS の LastAccessTime の動作](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-fsa/4e3695bd-7574-4f24-a223-b4679c065b63)
- [Microsoft: Defender の除外のリスク](https://learn.microsoft.com/en-us/defender-endpoint/defender-endpoint-exclusions-common-mistakes)
