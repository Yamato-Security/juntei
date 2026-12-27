# ネットワーク { #networks }

## 記録される情報 { #what-they-are }

Windows は、システムが接続したネットワークと、ネットワークの設定内容を記録しています。

- **`SOFTWARE`:**
  - **ネットワーク プロファイル** (`NetworkList\Profiles`): システムが接続したネットワークごとに 1 つあり、名前 (Wi-Fi ネットワークの場合は SSID)、カテゴリ (パブリック、プライベート、ドメイン)、接続の種類 (有線、無線、VPN、モバイル ブロードバンド)、システムが最初と最後に接続した日時が記録されます。
  - **シグネチャ** (`NetworkList\Signatures`): ゲートウェイの MAC アドレスや DNS サフィックスなど、各ネットワークを識別する情報。
  - **ネットワーク カード** (`NetworkCards`): ネットワーク アダプター。
- **`SYSTEM`** (コントロール セットごと):
  - **TCP/IP インターフェイス:** アドレス、DHCP サーバーとリース、DNS サーバー、ドメイン。
  - システムが公開している**共有** (`LanmanServer\Shares`)。
  - **ポート プロキシ** (`PortProxy`): `netsh interface portproxy` で設定されるトンネル。攻撃者は、ピボットや、別のポート経由での RDP 接続に使用します。
  - **永続的なルート。**
  - **タイム ゾーン。** プロファイルのローカル時刻を UTC に変換するために使います。

<span class="evidence-strength">この証拠から判断できること:</span> システムは、この名前とゲートウェイのネットワークに、記録された日時に初めて接続し、最後に接続しました。ハイブの保存時点で、この DHCP サーバーからこのアドレスを取得し、これらの共有とトンネルを提供していました。「Network」という名前や同じ SSID は広く使われるため、ネットワーク名だけでは場所を特定できません。

## 場所 { #location }

```text
C:\Windows\System32\config\SOFTWARE
  Microsoft\Windows NT\CurrentVersion\NetworkList\Profiles\{GUID}
      ProfileName, Description, Category, NameType, Managed, DateCreated, DateLastConnected
  Microsoft\Windows NT\CurrentVersion\NetworkList\Signatures\Managed|Unmanaged\<signature>
      ProfileGuid, DefaultGatewayMac, DnsSuffix, FirstNetwork
  Microsoft\Windows NT\CurrentVersion\NetworkCards\<n>          ServiceName, Description
C:\Windows\System32\config\SYSTEM (ControlSet00N\…)
  Services\Tcpip\Parameters\Interfaces\{GUID}                    IP, DHCP, DNS, lease times
  Services\LanmanServer\Shares                                   one value per share
  Services\PortProxy\v4tov4|v4tov6|v6tov4|v6tov6\tcp             listen = connect
  Services\Tcpip\Parameters\PersistentRoutes                     destination,mask,gateway,metric
  Control\TimeZoneInformation
```

両方のハイブを、それぞれのトランザクション ログとともに収集してください。プロファイルの日時を UTC に変換するには SYSTEM ハイブが必要です。

## 分析時の注意点 { #analyst-cautions }

- **プロファイルの日時はローカル時刻です。** `DateCreated` と `DateLastConnected` は、システムのローカル時刻で書き込まれます。
  - `FirstConnectedLocal` と `LastConnectedLocal` には、その値が記録されたまま入ります。
  - `FirstConnectedUTC` と `LastConnectedUTC` は、そのシステムの SYSTEM ハイブにあるタイム ゾーン (`TimeZone`) と夏時間の規則で変換した値です。
  - タイム ゾーンが変更される前の日時や、夏時間の規則が異なる年の日時 (2007 年より前の米国の日付など) は、その差だけずれていることがあります。
  - 読み取れる SYSTEM ハイブと有効な現在のコントロール セットがない場合は、ローカル時刻だけが出力されます。夏時間の切り替えで存在しない時刻や、繰り返されてあいまいになる時刻は、UTC のタイムスタンプを 1 つに確定できません。その場合、UTC は空になり、`Problems` にその理由が示されます。無効なオフセットや日付も変換されません。
- **最初と最後だけです。** 各プロファイルに記録されるのは最初と最後の接続 1 回ずつで、すべての接続ではありません。通常、プロファイル キーの最終書き込み日時は最後の接続と一致します。
- **名前は重複します。** Windows は、管理されていない有線ネットワークに「Network」、「Network 2」のような名前を付けます。Wi-Fi の SSID も一意ではありません。ネットワークを区別するには `GatewayMAC` と `DNS-Suffix` を使い、DHCP ログや資産台帳と照合してください。ゲートウェイの MAC アドレスは必ずしも Wi-Fi アクセス ポイントの BSSID ではなく、それだけでは物理的な場所を特定できません。
- **共有、プロキシ、ルート**は設定です。共有やポート プロキシは、設定されただけで一度も使われていないことがあります。各値には独自の日時がなく、キーの最終書き込み日時は、そのいずれかが変更された日時です。
- **インターフェイス:** アドレスのない GUID のインターフェイス キーは、設定されていないアダプターです。DHCP の場合、アドレスは最後のリースのものです。DHCP を使う前から残っている静的アドレスは、使用中としては表示されません。
- **コントロール セット:** 既定では、Windows が最後に使用したコントロール セットを読み取ります。`--all-control-sets` を指定するとすべてのコントロール セットを読み取るため、現在のコントロール セットから削除された共有やプロキシが見つかることがあります。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-registry networks <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find SOFTWARE and SYSTEM hives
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
juntei parse-registry networks -d evidence/ -o networks.csv
juntei parse-registry networks -d evidence/ -t jsonl \
  | jq 'select(.Source == "port_proxy" or .Source == "share")'
```

概要には、最近接続したネットワーク (新しい順) と、すべての共有、ポート プロキシ、永続的なルートが表示されます。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `Host`, `SourcePath` | ホストとハイブ。 |
| `ControlSet`, `IsCurrentControlSet` | SYSTEM のレコードの場合: コントロール セットと、それが Windows が最後に使用したものかどうか。 |
| `Source` | `network_profile`、`network_signature` (どのプロファイルにも属さないシグネチャ)、`network_card`、`interface`、`share`、`port_proxy`、`route`。 |
| `ProfileName` | プロファイルの名前 (Wi-Fi ネットワークの場合は SSID)。シグネチャの場合はその説明。 |
| `Category`, `ConnectionType` | `public`、`private`、`domain`。`wired`、`wireless`、`vpn`、`mobile_broadband` (それ以外は数値)。 |
| `FirstConnectedUTC`, `LastConnectedUTC` | `TimeZone` を使って UTC に変換した `DateCreated` と `DateLastConnected`。 |
| `FirstConnectedLocal`, `LastConnectedLocal` | 同じ日時を記録されたまま示したもの (ローカル時刻、ミリ秒単位)。 |
| `TimeZone` | 変換に使用したタイム ゾーン。 |
| `GatewayMAC`, `DNS-Suffix` | プロファイルのシグネチャにあるゲートウェイの MAC アドレスと DNS サフィックス (複数ある場合は `|` で区切ります)。 |
| `InterfaceGUID` | インターフェイスの GUID。ネットワーク カードの場合は `ServiceName`。 |
| `IP-Address`, `DhcpServer`, `LeaseObtainedUTC`, `LeaseExpiresUTC` | インターフェイスで使用中のアドレス、DHCP サーバー、リース。 |
| `ShareName`, `SharePath` | 共有と、それが公開しているフォルダー。 |
| `ListenAddress`, `ListenPort`, `ConnectAddress`, `ConnectPort` | ポート プロキシ: 待ち受けるアドレスとポート、および転送先。 |
| `Route` | 保存されたままの永続的なルート: `destination,netmask,gateway,metric`。 |
| `Details` | その他の値。CSV では `Name=Value; …`、JSON ではオブジェクトです。プロファイルの説明、`Managed`、最初の名前、シグネチャ キー。インターフェイスのアダプター (`NetworkCards` から取得)、サブネット マスク、ゲートウェイ、DNS サーバー、ドメイン。共有の種類、コメント、その他のフィールド。プロキシの種類。ルートの各要素。 |
| `KeyPath`, `ValueName`, `KeyLastWrittenUTC` | キー、共有・プロキシ・ルートの場合はその値、キーの最終書き込み日時。 |
| `DataRaw` | デコードできないバイト列: 有効な `SYSTEMTIME` ではない日時、文字列のリストではない共有。 |
| `TransactionLogStatus`, `LogsApplied` | レジストリ復旧の状況 (トランザクション ログの適用)。 |
| `Problems` | 型やサイズが正しくない値、ありえない日付、形式に合わない名前。 |

## 調査戦略 { #investigation-strategy }

1. プロファイルを `LastConnectedUTC` で並べ替え、インシデント前後のネットワーク (見覚えのない Wi-Fi ネットワーク、モバイル ホットスポット、VPN) を確認します。
2. `GatewayMAC` と `DNS-Suffix` を使って、同じ名前のネットワークを区別し、ホスト間で同じネットワークを照合します。
3. すべてのポート プロキシと共有を確認します。内部ホストの 3389 番や 445 番へのポート プロキシや、ステージング用フォルダー (`C:\ProgramData`、`C:\Users\Public`) の共有は手がかりになります。イベント ログ (`netsh` のプロセス作成、共有に関するイベント 5142/5144) やキーの日時と照合してください。
4. インターフェイスのアドレスとリースの日時からネットワーク上でのホストの位置を特定し、ファイアウォール、DHCP、プロキシのログと照合します。
5. 削除された共有、プロキシ、プロファイルは、`--all-control-sets` と `parse-registry read --recover-deleted` で探します。

## さらに詳しい情報 { #further-details }

- [Microsoft: netsh interface portproxy](https://learn.microsoft.com/en-us/windows-server/networking/technologies/netsh/netsh-interface-portproxy)
- [Microsoft: TIME_ZONE_INFORMATION](https://learn.microsoft.com/en-us/windows/win32/api/timezoneapi/ns-timezoneapi-time_zone_information)
- [MITRE ATT&CK T1090.001: プロキシ: 内部プロキシ](https://attack.mitre.org/techniques/T1090/001/)
- [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser)
