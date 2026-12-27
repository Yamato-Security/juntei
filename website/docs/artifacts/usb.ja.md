# USB デバイス { #usb-devices }

## USB の履歴とは { #what-the-usb-history-is }

Windows は、インストールしたすべてのデバイスを記録します。USB ストレージ、そのほかの USB デバイス、ポータブル デバイス (スマートフォン、カメラ、メディア プレーヤー) については、`SYSTEM` ハイブにデバイスごとのキーがあり、その名前、シリアル番号、Windows がデバイスをインストールした日時、最後に接続を検出した日時、最後に取り外しを検出した日時が保存されます。`MountedDevices` には、各ボリュームに割り当てられたボリューム GUID とドライブ文字が記録されます。`SOFTWARE` ハイブには、エクスプローラーがポータブル デバイスとボリュームに付けた名前と、ReadyBoost が記録したボリューム シリアル番号が保存されます。各ユーザーの `NTUSER.DAT` には、そのユーザーがマウントしていたボリュームが記録されます。

`parse-registry usb` は、これらをデバイスとボリュームごとに 1 つのレコードにまとめます。どのデバイスだったか、いつインストールされて接続されたか、どのドライブ文字とボリュームが割り当てられていたか、どのユーザーがそのボリュームをマウントしていたかがわかります。

<span class="evidence-strength">この証拠から判断できること:</span> このベンダー、製品、シリアル番号のデバイスがシステムに接続され、初回・最終の接続時刻が記録されています。そのボリュームにはこのドライブ文字が付与され、これらのユーザーがマウントしていました。レジストリの記録から、コピーしたファイルは分かりません。

## 場所 { #location }

```text
C:\Windows\System32\config\SYSTEM
  ControlSet00N\Enum\USBSTOR\<Disk&Ven_…&Prod_…&Rev_…>\<serial>&<LUN>
  ControlSet00N\Enum\USB\<VID_xxxx&PID_yyyy>\<serial>
  ControlSet00N\Enum\SWD\WPDBUSENUM\<device path>
    Properties\{83da6326-97a6-4088-9453-a1923f573b29}\0064 … 0067
  MountedDevices
C:\Windows\System32\config\SOFTWARE
  Microsoft\Windows Portable Devices\Devices
  Microsoft\Windows NT\CurrentVersion\EMDMgmt
C:\Users\<user>\NTUSER.DAT
  Software\Microsoft\Windows\CurrentVersion\Explorer\MountPoints2
```

| デバイスのプロパティ | フィールド | 意味 (`devpkey.h`) |
|---|---|---|
| `0064` | `DriverLastInstalledUTC` | `DEVPKEY_Device_InstallDate`: ドライバーが最後にインストールされた日時 |
| `0065` | `DeviceFirstInstallUTC` | `DEVPKEY_Device_FirstInstallDate`: デバイスが最初にインストールされた日時 |
| `0066` | `LastArrivalUTC` | `DEVPKEY_Device_LastArrivalDate`: 最後に接続された日時 (Windows 8 以降) |
| `0067` | `LastRemovalUTC` | `DEVPKEY_Device_LastRemovalDate`: 最後に取り外された日時 (Windows 8 以降) |

Windows 8 以降は、各日時を `0064` … `0067` キーの既定値として保存します。Windows 7 は `00000064\00000000\Data` に保存します。Juntei はどちらも読み取ります。

多くの DFIR の資料は、`0064` を初回インストール、`0065` をインストールと表記しています。Juntei は上記の Microsoft の `devpkey.h` の定義に従い、各日時が記録する内容に合わせて列に名前を付けています。

`-f` または `-d` には `SYSTEM` ハイブを指定します。そのシステムの `SOFTWARE` ハイブとユーザーの `NTUSER.DAT` ハイブは、収集データでの配置どおり (`Windows\System32\config\SOFTWARE`、`Users\<user>\NTUSER.DAT`) にその隣にある場合か、ハイブがまとめてエクスポートされていて同じディレクトリかその 1 つ下の階層にある場合に見つけます。これらすべてをトランザクション ログとともに収集してください。

## レコードの結合方法 { #how-the-records-are-joined }

- **デバイス:** デバイス キーごとに 1 つのレコードです (`usbstor`、`usb`、`wpdbusenum`。`DeviceClass` に入ります)。USB ストレージ デバイスのベンダー ID と製品 ID は、同じコンテナー ID を持つ USB デバイス (なければ同じシリアル番号を持つ USB デバイス) から取得します。
- **ボリューム:** USB ストレージ デバイスのボリュームは、`MountedDevices` の `\??\Volume{GUID}` 値のうち、データがそのデバイスを示すパスになっているものです。ボリュームが 2 つあるデバイスには 2 つのレコードがあります。ドライブ文字は、同じデータを持つ `\DosDevices\X:` 値です。
- **名前とシリアル番号:** ボリューム名は、`Windows Portable Devices` と、同じデバイスを示すポータブル デバイスから取得します。ボリューム ラベルとシリアル番号は、そのデバイスを示す `EMDMgmt` キーから取得します。
- **ユーザー:** `MountPoints2` にボリュームの GUID があるユーザーと、そのキーの最終書き込み日時です。
- **デバイス キーのないボリューム** (`volume`): どのデバイス キーも示していない `MountedDevices` のボリューム (内蔵ディスクのボリュームや、`Enum` キーがなくなった取り外し済みデバイスのボリューム)、どのボリューム GUID 値ともデータが一致しないドライブ文字、ユーザーの `MountPoints2` にしかないボリュームです。
- **`SOFTWARE` にしか名前がないデバイス** (`portable_device`、`readyboost`)。

`SourceKeys` には、レコードの結合元になったすべてのキーと値が、そのハイブとともに一覧になります。

## 分析時の注意点 { #analyst-cautions }

- **ドライブ文字は再利用されます。** `MountedDevices` には、各ドライブ文字を最後に割り当てられたデバイスが残ります。ドライブ文字は、そのドライブ文字のデータがまだそのデバイスを指している場合にだけ、そのデバイスに表示されます。
- **シリアル番号は Windows が生成したものの場合があります。** インスタンスの 2 文字目が `&` の場合、デバイスがシリアル番号を報告しないため、Windows が生成したものです。その場合、`Serial` は空になります。このようなインスタンスは、別のコンピューターでは異なることがあります。
- **USB ストレージのインスタンスは論理ユニットで終わります** (`&0`)。`Serial` には含めず、`Instance` には残します。
- **日時は Windows のバージョンによって異なります。** Windows 7 にはインストール日時しかありません。`LastArrivalUTC` と `LastRemovalUTC` は最後の接続だけを示し、すべての接続を示すわけではありません。イベント ログ (`Microsoft-Windows-Partition/Diagnostic` 1006、Kernel-PnP、`DriverFrameworks-UserMode`) と `setupapi.dev.log` からは、さらに多くの情報が得られます。
- **コントロール セット:** 既定では、Windows が最後に使ったコントロール セットを読み取ります。`--all-control-sets` はすべてのコントロール セットを読み取ります。古いコントロール セットには、現在のコントロール セットにはもうないデバイスが残っていることがあります。
- **キーの最終書き込み日時は接続日時ではありません。** Windows はさまざまな理由でデバイス キーを書き換えます。
- **キーが削除されたデバイスにも痕跡が残ります。** ベンダーと製品はあるもののデバイス キーがないボリューム レコードは、`Enum` キーが (アンインストールやクリーニング ツールによって) 削除されたものの、そのボリュームが `MountedDevices` にまだ残っているデバイスです。
- **ReadyBoost のシリアル番号** はボリュームのシリアル番号 (`VolumeSerials`。`dir` で表示される形式) で、LNK ファイルや Jump Lists にも記録されます。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-registry usb <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find SYSTEM hives (with their SOFTWARE and NTUSER.DAT hives)
  -f, --file <FILE>      Parse one SYSTEM hive (with its SOFTWARE and NTUSER.DAT hives)
      --log1/--log2      Supply the SYSTEM hive's transaction logs explicitly
      --no-logs          Do not replay logs

Filtering:
      --all-control-sets  Read every control set

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
```

```bash
juntei parse-registry usb -d evidence/ -o usb.csv
juntei parse-registry usb -f C/Windows/System32/config/SYSTEM -t jsonl \
  | jq 'select(.DeviceClass == "usbstor") | {Vendor, Product, Serial, LastArrival, DriveLetters, User}'
```

概要には、最後に接続された USB ストレージ デバイス (新しい順) とそのドライブ文字、そしてデバイス キーのない USB ストレージ デバイスのボリュームの数が表示されます。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `Host` | `SYSTEM` から取得したコンピューター名。 |
| `DeviceClass` | `usbstor`、`usb`、`wpdbusenum`。デバイス キーがない場合は `volume`、`portable_device`、`readyboost`。 |
| `ControlSet` | デバイス キーのコントロール セット。 |
| `Vendor`, `Product`, `Revision` | USB ストレージ: デバイスの名前 (`Disk&Ven_…&Prod_…&Rev_…`) から取得します。ボリュームや `SOFTWARE` のキーが示すデバイスについても同様です。 |
| `Vid`, `PID` | USB のベンダー ID と製品 ID。 |
| `Serial`, `Instance` | シリアル番号と、書かれているとおりのインスタンス キーの名前。 |
| `FriendlyName`, `DeviceDesc`, `Service`, `ContainerID` | 書かれているとおりのデバイス キーの値 (`DeviceDesc` は多くの場合 `@<inf>,%…%;<text>`)。ポータブル デバイスの `FriendlyName` は、通常そのボリュームのラベルかドライブです。 |
| `DeviceFirstInstallUTC`, `DriverLastInstalledUTC`, `LastArrivalUTC`, `LastRemovalUTC` | デバイス プロパティの日時 (上記を参照)。 |
| `DriveLetters` | `MountedDevices` のデータがそのボリュームのものと一致するドライブ文字。 |
| `VolumeGUID`, `VolumeData` | ボリュームの GUID と、`MountedDevices` のデータが示すボリュームの所在 (デバイス パス、MBR ディスク署名とパーティション オフセット、または GPT パーティション)。 |
| `VolumeNames`, `VolumeSerials` | エクスプローラーがデバイスやそのボリュームに付けた名前、ReadyBoost のラベル、ボリューム シリアル番号 (`1234-ABCD`)。 |
| `User` | `MountPoints2` にそのボリュームがあるユーザーと、そのキーの最終書き込み日時 (JSON: `User`、`MountPoints2LastWritten`、`SourcePath`)。 |
| `FoundIn`, `SourceKeys` | 見つかった場所 (`Enum`、`MountedDevices`、`Windows Portable Devices`、`EMDMgmt`、`MountPoints2`) と、結合元のすべてのキーと値。 |
| `KeyPath`, `KeyLastWrittenUTC` | デバイスのインスタンス キーと、その最終書き込み日時。 |
| `SourcePath`, `SoftwarePath` | `SYSTEM` ハイブと、情報を提供した場合の `SOFTWARE` ハイブ。 |
| `TransactionLogStatus`, `LogsApplied` | レコードの結合元のハイブの、レジストリ復元のコンテキスト。 |
| `Problems` | 読み取れなかったキーと、FILETIME ではないデバイス プロパティ (そのバイト列付き)。 |

## 調査戦略 { #investigation-strategy }

1. USB ストレージ デバイスを `LastArrivalUTC` (なければ `DriverLastInstalledUTC`) で並べ替え、コンピューター自体のカード リーダーやハブを除外します。
2. 各デバイスのベンダー、製品、シリアル番号、ボリューム GUID、ドライブ文字、ボリューム シリアル番号を書き留め、LNK ファイル、Jump Lists、ShellBags、`$MFT` (そのドライブ文字やボリューム上のパス) で探します。
3. `User` で、誰がそのボリュームをマウントしていたか、それがいつか (`MountPoints2` キーの最終書き込み日時) を確認します。
4. USB ストレージ デバイスを示している `volume` レコードを探します。キーが削除されたデバイスです。
5. 最後の接続だけでなくすべての接続を確認するため、イベント ログと突き合わせます。
6. 削除されたデバイス キーは、`parse-registry read --recover-deleted` を使って探します。

## さらに詳しい情報 { #further-details }

- [Microsoft: デバイスのプロパティ (devpkey.h)](https://learn.microsoft.com/en-us/windows-hardware/drivers/install/devpkey-device-installdate)
- [Microsoft: マウント マネージャー要求のサポート](https://learn.microsoft.com/en-us/windows-hardware/drivers/storage/supporting-mount-manager-requests-in-a-storage-class-driver)
- [`devpkey.h` (Wine のヘッダーにあるとおり)](https://github.com/wine-mirror/wine/blob/master/include/devpkey.h): デバイスのプロパティ番号
- [libyal winreg-kb: USB ストレージ](https://github.com/libyal/winreg-kb/blob/main/docs/sources/system-keys/USB-storage.md)、[マウントされたデバイス](https://github.com/libyal/winreg-kb/blob/main/docs/sources/system-keys/Mounted-devices.md)、[マウント ポイント](https://github.com/libyal/winreg-kb/blob/main/docs/sources/explorer-keys/Mount-points.md)
- [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser)

ユーザーとの結合には各ハイブの取得元の識別情報を使うため、同じプロファイル名を持つエクスポート済みのハイブも別々に扱われます。`SourceKeys` には、情報を提供したユーザー ハイブのパスが残ります。関連するユーザー ハイブを探す際は、ハイブの再帰検出と同じく、シンボリック リンクをたどりません。VID/PID の対応付けには、一致する使用可能なコンテナー ID が必要です。コンテナー ID がない場合は、シリアル番号の照合で ID が一意に決まる必要があります。候補が競合する場合は不明のままとし、問題として報告します。
