# システム情報 { #system-information }

## システム情報とは { #what-it-is }

システムの 4 つのマシン ハイブには、アナリストがタイムラインを読む前に知っておくべき情報が記録されています。

- 名前 (NetBIOS 名、DNS ホスト名、DNS ドメイン) と、所属するドメインまたはワークグループ
- Windows のバージョン、ビルド、更新リビジョンと、Windows がインストールされた日時または最後にアップグレードされた日時
- タイムゾーン (システムが記録したローカル時刻を読み解く基準になります)
- 最後に正常にシャットダウンした日時
- プロセッサ アーキテクチャとコード ページ
- 最後にサインインしたユーザーと、これまでにサインインしたすべてのユーザーのプロファイル
- SID: コンピューターの SID (ローカル アカウントの SID はこれに RID を付けたもの) とドメインの SID
- アップグレード前の Windows のバージョン

`parse-registry system-info` は、これらすべてを含むレコードをシステムごとに 1 件書き込みます。

<span class="evidence-strength">この証拠から判断できること:</span> ハイブを収集した時点 (または最後に書き込まれた時点) のシステム構成です。キーの時刻は、構成の各部分が最後に変更された時刻を示します。

## 場所 { #location }

```text
C:\Windows\System32\config\SYSTEM     (the control set Windows used last: Select\Current)
  ControlSet00N\Control\ComputerName\ComputerName     ComputerName
  ControlSet00N\Services\Tcpip\Parameters             Hostname, Domain
  ControlSet00N\Control\TimeZoneInformation           TimeZoneKeyName, Bias, ActiveTimeBias, …
  ControlSet00N\Control\Windows                       ShutdownTime
  ControlSet00N\Control\Session Manager\Environment   PROCESSOR_ARCHITECTURE
  ControlSet00N\Control\Nls\CodePage                  ACP, OEMCP
  Setup\Source OS (Updated on M/D/YYYY HH:MM:SS)      the version before each upgrade

C:\Windows\System32\config\SOFTWARE
  Microsoft\Windows NT\CurrentVersion                 ProductName, EditionID, DisplayVersion,
                                                      CurrentBuild, UBR, InstallDate, InstallTime, …
  Microsoft\Windows NT\CurrentVersion\ProfileList     one key per profile (SID)
  Microsoft\Windows\CurrentVersion\Authentication\LogonUI   LastLoggedOnUser, …

C:\Windows\System32\config\SAM
  SAM\Domains\Account                                 V: the computer's SID at its end

C:\Windows\System32\config\SECURITY
  Policy\PolAcDmN, PolAcDmS                           the computer's name and SID
  Policy\PolPrDmN, PolPrDmS                           its domain (or workgroup) and the domain's SID
  Policy\PolDnDDN, PolDnTrN, PolDnDmG                 the domain's and forest's DNS names, GUID
  Policy\PolMachineAccountS                           the computer account's SID in the domain
```

4 つのハイブをトランザクション ログとともに収集します。どれか 1 つだけでも、そのハイブにある情報は得られます。

## 分析時の注意点 { #analyst-cautions }

- **レジストリの時刻は UTC です。タイムゾーンはそれ以外のすべてに使います。** キーの時刻、FILETIME、ほとんどのイベントの時刻は UTC です。テキスト ログ、一部のアプリケーション ログ、名前や文字列に書き込まれた日付 (`Source OS (Updated on …)` など) は、ローカル時刻の場合があります。`Bias` はローカル標準時から UTC までの差 (分) です (`UTC = local + Bias`)。`UTC-Offset` と `DaylightUTC-Offset` は 2 つのオフセットを示し、`TimeZoneDescription` は夏時間の開始日時と終了日時を示します。
- **タイムゾーンは変更されることがあります。** `TimeZoneLastWrittenUTC` はキーの最終書き込み時刻です。Windows は `ActiveTimeBias` (その時点で有効なオフセット) を更新するときにも自動的にキーを書き換えるため、この時刻が最近であっても、誰かがタイムゾーンを変更したとは限りません。イベント ログと比較してください: Security ログの 4616 (システム時刻の変更) と、System ログの `Microsoft-Windows-Kernel-General` イベントです。
- **`StandardStart` と `DaylightStart` はカーネルの `TIME_FIELDS` であり、`SYSTEMTIME` ではありません。** 曜日は最後のフィールドであり、(`SOFTWARE` にあるタイムゾーンの `TZI` 値のような) 3 番目のフィールドではありません。米国のタイムゾーンでは曜日が日曜日 (0) なので、どちらのレイアウトで読んでも同じ結果になります。Juntei はこれらを `TIME_FIELDS` としてデコードします。イースター島のタイムゾーンを使う公開データのシステム (第 1 土曜日の 22:00) では、この違いが表れます。月が 0 の場合は、夏時間がないことを意味します。
- **Windows 11 でも「Windows 10」と表示されます。** Windows 11 でも `ProductName` は `Windows 10 …` のままです。ビルド 22000 以降は Windows 11 であり、概要にもそのように表示されます。`CurrentVersion` は Windows 8.1、10、11 で `6.3` です。`Version` には、`CurrentMajorVersionNumber` (10) があればそれを使います。
- **`InstallDate` は機能アップグレードで変わります。** 新しいリリースへのインプレース アップグレード (例: 1809 から 21H2) でリセットされます。各アップグレードで置き換えられたリリースは、それぞれの `InstallDate` とともに `PreviousVersions` (`Setup\Source OS`) にあります。それらのうち最も古い `InstallDate` が、最初のインストールに最も近い日時です。`Source OS` キーの名前にある日付には、タイムゾーンが示されていません。
- **`ShutdownTime` は最後の正常なシャットダウンです。** クラッシュや電源断では更新されません。イベント ログ (6006、6008、1074) や、ハイブへの最後の書き込み時刻と比較してください。
- **`LastLoggedOnUser` はサインイン画面に表示される最後のユーザーで、** すべてのログオンを示すものではありません。リモート デスクトップ、`runas`、サービス、スケジュールされたタスクは、必ずしもこの値を設定しません。`LogonUiLastWrittenUTC` は、この値が最後に設定された時刻の目安です。
- **プロファイル:** `ProfileList` には、システム上にプロファイルを持ったことのあるすべてのユーザー (およびサービス) が記録されています。削除されたアカウントも、プロファイルが削除されるまでは含まれます。Windows 10 以降は `LocalProfileLoadTime` と `LocalProfileUnloadTime` を書き込みます。これらは最後のサインインとサインアウトのおおよその時刻です。
- **SID:** ローカル アカウントは `MachineSID-<RID>`、ドメイン アカウントは `DomainSID-<RID>` です。`MachineSID` は `SAM` から取得します (ない場合は `SECURITY` の `PolAcDmS` から取得します)。2 つは一致するはずです。一致しない場合は、異なるシステムのハイブを組み合わせた場合と同じように、`Problems` にそのことが記録されます。ワークグループでは `DomainSID` は空です。
- **1 つのディレクトリに 1 つのシステム。** `-d` では、1 つのディレクトリ内のハイブを 1 つのシステムのものとして扱います。`RegBack` のコピーや、同じ種類の 2 つ目のハイブ (`SYSTEM.old`) は、それぞれ別のレコードになります。`-f` では、指定したハイブを 1 つのシステムのものとして扱い、ほかのハイブはその隣から探します。
- **コントロール セット:** Windows が最後に使用したコントロール セットだけを読み取ります。ほかのコントロール セットは `parse-registry read` で確認できます。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-registry system-info <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find SYSTEM, SOFTWARE, SAM and SECURITY hives
  -f, --file <FILE>      A hive of one system; repeat for each
      --no-logs          Do not replay logs

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
```

```bash
juntei parse-registry system-info -d collection/ -o system-info.csv
juntei parse-registry system-info -f SYSTEM -f SOFTWARE -t jsonl \
  | jq '{Host, TimeZoneDescription, ProductName, Build, LastShutdown}'
```

概要には、システムごとに Windows のバージョン、インストール日時、タイムゾーンの説明、キーが最後に書き込まれた時点で有効だったオフセット、最後のシャットダウン、ドメインまたはワークグループ、最後にサインインしたユーザー、SID、プロファイルの数、アップグレード前のバージョンが表示されます。`auto-parse` も、見つかったシステムを一覧表示するときに、各システムのタイムゾーンを表示します。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `Host`, `SourcePath`, `SoftwarePath`, `SamPath`, `SecurityPath` | ホストと、読み取ったハイブ (`SourcePath` は `SYSTEM` ハイブ、ない場合は最初に読み取ったハイブ)。 |
| `CompName`, `Hostname`, `Domain` | NetBIOS 名 (`SYSTEM`、ない場合は `SECURITY` の `PolAcDmN`)、DNS ホスト名と DNS ドメイン (`Tcpip\Parameters`)。 |
| `PrimaryDomain`, `DNS-Domain` | コンピューターが参加しているドメインまたはワークグループ (`PolPrDmN`)、およびドメインの DNS 名 (`PolDnDDN`)。 |
| `ProductName`, `Edition`, `DisplayVersion`, `Version`, `Build`, `Ubr`, `ServicePack`, `InstallationType` | `CurrentVersion` から: 書かれたままの製品名、`EditionID`、`DisplayVersion` (ない場合は `ReleaseId`)、メジャー バージョンとマイナー バージョン (ない場合は `CurrentVersion`)、ビルド、更新ビルド リビジョン、`CSDVersion`、および `Client`、`Server`、`Server Core` のいずれか。 |
| `InstallDateUTC`, `InstallTimeUTC` | `InstallDate` (秒単位) と `InstallTime` (100 ns 単位、Windows 10 以降): インストールまたは最後の機能アップグレードの日時。 |
| `RegisteredOwner`, `RegisteredOrganization`, `SystemRoot` | 書かれたまま。 |
| `TimeZone`, `TimeZoneDescription` | `TimeZoneKeyName` (ない場合は `StandardName`) と、オフセットと夏時間の日付を含むタイムゾーンの説明。 |
| `UTC-Offset`, `DaylightUTC-Offset` | ローカル標準時の UTC からのオフセットと、夏時間のオフセット (夏時間がない場合は空)。 |
| `BiasMinutes`, `ActiveBiasMinutes`, `StandardBiasMinutes`, `DaylightBiasMinutes` | `Bias`、`ActiveTimeBias` (キーが書き込まれたときに有効)、`StandardBias`、`DaylightBias`。 |
| `StandardName`, `DaylightName` | 書かれたまま。多くの場合はリソース参照 (`@tzres.dll,-112`) です。 |
| `StandardStart`, `DaylightStart` | 標準時と夏時間の開始日時の説明 (`first Sunday of November, 02:00`)。 |
| `DynamicDaylightTimeDisabled`, `RealTimeIsUniversal` | 動的な夏時間調整が無効かどうか。ハードウェア クロックが UTC で動いているかどうか。 |
| `TimeZoneLastWrittenUTC` | タイムゾーンのキーの最終書き込み時刻。 |
| `LastShutdownUTC` | `ShutdownTime`: 最後の正常なシャットダウン。 |
| `CurrentControlSet`, `ProcessorArchitecture`, `AnsiCodePage`, `OemCodePage` | 読み取ったコントロール セット、`PROCESSOR_ARCHITECTURE`、`ACP`、`OEMCP`。 |
| `LastLoggedOnUser`, `LastLoggedOnSamUser`, `LastLoggedOnUserSID`, `LastLoggedOnDisplayName`, `LogonUiLastWrittenUTC` | サインイン画面に表示される最後のユーザーと、そのキーの最終書き込み時刻。 |
| `MachineSID`, `DomainSID`, `MachineAccountSID` | コンピューターの SID、そのドメインの SID (`PolPrDmS`)、およびドメイン内のコンピューター アカウントの SID (`PolMachineAccountS`)。 |
| `CompNameLastWrittenUTC`, `PrimaryDomainLastWrittenUTC`, `VersionLastWrittenUTC` | コンピューター名が最後に設定された時刻、ドメインまたはワークグループに最後に参加した時刻、最後に更新された時刻 (`CurrentVersion` のキー) の目安。 |
| `PreviousVersions` | 各 `Source OS` キー: バージョン、そのインストール日、キーの名前にある日付 (JSON ではそれぞれ 1 つのオブジェクト)。 |
| `Profiles` | 各プロファイル: SID、フォルダー、キーの時刻、最後のロードとアンロード (JSON ではそれぞれ 1 つのオブジェクト)。 |
| `TransactionLogStatus`, `LogsApplied` | 4 つのハイブ全体のレジストリ復旧の状況。 |
| `Problems` | 型またはサイズが正しくない値 (バイト列は保持します) と、コンピューターの SID が異なる `SAM` と `SECURITY`。 |

## 調査戦略 { #investigation-strategy }

1. まずタイムゾーンを確認します。`UTC-Offset`、夏時間の日付、タイムゾーンが最近変更されたかどうかを記録し、それを使ってローカル時刻のログを変換します。
2. バージョン、ビルド、インストール日を記録します。`PreviousVersions` でアップグレードを確認し、インストール日を、ファイル システムとイベント ログの最も古い時刻と比較します。
3. `LastShutdownUTC` を記録します。その後に活動があるのに新しいシャットダウン時刻がない場合は、クラッシュ、電源断、またはライブ収集が考えられます。
4. `MachineSID` と `DomainSID` を使って、ほかの場所 (BAM、`ProfileList`、イベント ログ) にある SID がローカル アカウントかドメイン アカウントかを区別します。最後のサインインは、プロファイルのロードとアンロードの時刻で確認します。
5. コンピューター名とドメイン名をイベント ログと関連付けます。名前変更とドメイン参加については、`CompNameLastWrittenUTC` と `PrimaryDomainLastWrittenUTC` とも関連付けます。

## さらに詳しい情報 { #further-details }

- [Microsoft: TIME_ZONE_INFORMATION](https://learn.microsoft.com/en-us/windows/win32/api/timezoneapi/ns-timezoneapi-time_zone_information)
- [Microsoft: DYNAMIC_TIME_ZONE_INFORMATION](https://learn.microsoft.com/en-us/windows/win32/api/timezoneapi/ns-timezoneapi-dynamic_time_zone_information)
- [Microsoft: TIME_FIELDS](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/wdm/ns-wdm-_time_fields)
- [Microsoft: セキュリティ識別子](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/manage/understand-security-identifiers)
- [libyal winreg-kb: タイムゾーン](https://github.com/libyal/winreg-kb/blob/main/docs/sources/system-keys/Time-zones.md)
- [libyal winreg-kb: Windows 製品情報](https://github.com/libyal/winreg-kb/blob/main/docs/sources/system-keys/Windows-product-information.md)
- [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser)
