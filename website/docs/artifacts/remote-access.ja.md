# リモートアクセス (ユーザー側) { #remote-access-user-side }

## リモート アクセスの痕跡とは { #what-it-is }

ユーザーの `NTUSER.DAT` には、そのユーザーがこのコンピューターから行ったリモート接続の痕跡が残ります。これらは横展開の接続元側の痕跡です。

- **リモート デスクトップ (`mstsc`):**
  - クライアントに入力されたコンピューター (新しい順)。
  - ユーザーがサインインしたコンピューターごとに 1 つのキー。使用したアカウント名と、ユーザーが受け入れたサーバー証明書の拇印が記録されます。
  - ユーザーがローカル デバイスの使用を許可したコンピューター。
- **PuTTY:**
  - 保存されたセッション: ホスト、ポート、アカウント、プロトコル、キー ファイル、プロキシ、ポート フォワーディング。
  - 最後に開始されたセッション。
  - ユーザーが受け入れたすべての SSH サーバー キー。
- **WinSCP:** 保存されたセッションと、受け入れた SSH サーバー キー。形式は PuTTY と同じです。
- **割り当てられたネットワーク ドライブ:** サインイン時に復元されるように割り当てられた各ドライブと、*ネットワーク ドライブの割り当て* (Map Network Drive) に入力されたパス。
- **共有:** エクスプローラーがマウントした共有 (`MountPoints2`)。

これらの痕跡からは、接続先のコンピューター自体のログが失われた後でも、アカウントが次にどこへ移動し、どの資格情報を使用したかがわかります。

<span class="evidence-strength">この証拠から判断できること:</span> このユーザーのプロファイルで、この接続先への接続が行われたか、接続が保存されました。保存されたセッションや入力された名前だけでは、接続が成功したことの証明にはなりません。受け入れたホスト キーや、`UsernameHint` がある `Servers` キーはより強い証拠で、クライアントがサーバーに到達したことを示します。

## 場所 { #location }

```text
C:\Users\<user>\NTUSER.DAT
Software\Microsoft\Terminal Server Client\Default            MRU0 … MRU9
Software\Microsoft\Terminal Server Client\Servers\<host>     UsernameHint, CertHash
Software\Microsoft\Terminal Server Client\LocalDevices       <host> = devices
Software\SimonTatham\PuTTY\Sessions\<session>
Software\SimonTatham\PuTTY\Jumplist                          Recent sessions
Software\SimonTatham\PuTTY\SshHostKeys                       <type>@<port>:<host> = key
Software\Martin Prikryl\WinSCP 2\Sessions\<session>
Software\Martin Prikryl\WinSCP 2\SshHostKeys
Network\<letter>                                             RemotePath, UserName, ProviderName
Software\Microsoft\Windows\CurrentVersion\Explorer\Map Network Drive MRU
Software\Microsoft\Windows\CurrentVersion\Explorer\MountPoints2\##server#share
```

すべてのプロファイルについて、`NTUSER.DAT` をそのトランザクション ログと一緒に収集してください。各ユーザーの SID がわかるため、システムの `SOFTWARE` も収集してください。

## 分析時の注意点 { #analyst-cautions }

- **キーの日時はリストの日時です。** `Default`、`SshHostKeys`、`Map Network Drive MRU` はリストを保持しており、キーの最終書き込み時刻はリストが最後に変更された日時です。この日時は最初の項目 (`MRU-Position` 0) のもので、他の項目にとっては上限にすぎません。`Servers\<host>`、セッション、`Network\<letter>`、共有の各キーには、それぞれ固有の日時があります。
- **保存されていても使用されたとは限りません。** PuTTY や WinSCP のセッションは、一度も接続せずに保存できます。PuTTY は、保存されたセッションを開始したときに `Recent sessions` を書き換え、サーバーに初めて到達したときにホスト キーを追加します。
- **パスワード:**
  - WinSCP は、セッション、トンネル、プロキシのパスワードを保存できます。
  - PuTTY は、プロキシのパスワードのみをプレーン テキストで保存します。
  - どの値が設定されているかは、`PasswordStored` と `Details` の `StoredPasswords` でわかります。パスワード自体がデコードされたり出力されたりすることはありません。
- **WinSCP はデフォルト値を書き込みません。** `FSProtocol` がないセッションは SFTP で、`PortNumber` がないセッションはプロトコルのデフォルト ポートを使用します。その場合、`Protocol` と `Port` は推測で埋めず、空のままになります。
- **ホスト キーのフィンガープリント**は、`ssh-keygen -l`、`ssh`、PuTTY 0.75 以降が表示するものと同じ、OpenSSH 形式の `SHA256:…` です。Juntei は、PuTTY と WinSCP が保持しているキーからフィンガープリントを計算します。サーバー自身のキー、`known_hosts` ファイル、ログと比較して、名前や IP アドレスの背後にあるサーバーを特定してください。SSH-1 のキー (`rsa`) にはフィンガープリントがありません。
- **割り当てられたネットワーク ドライブ:** `RemoteUsername` が設定されるのは、別のアカウントでドライブを割り当てた場合だけです。ユーザー自身のアカウントを使用した場合、Windows は `REG_DWORD` 0 を書き込みます。
- **共有:** `MountPoints2` には、ボリュームやドライブ文字のキーもあります。ここで報告するのはネットワーク共有 (`##server#share`) だけです。`\\server@SSL@443\DavWWWRoot` は WebDAV 共有です。
- **削除:** リストを消去した場合や、ポータブル版のクライアントを使用した場合、ここには痕跡が残りません。Jump Lists、Prefetch、`.rdp` ファイル、RDP ビットマップ キャッシュ、接続先のログと比較してください。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-registry remote-access <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find NTUSER.DAT hives
  -f, --file <FILE>      Parse one NTUSER.DAT
      --log1/--log2      Supply transaction logs explicitly
      --no-logs          Do not replay logs

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
```

```bash
juntei parse-registry remote-access -d evidence/ -o remote.csv
juntei parse-registry remote-access -f NTUSER.DAT -t jsonl \
  | jq 'select(.Client == "rdp" or .HostKeyFingerprint != null)'
```

概要には、クライアントごとの接続数が表示されます。また、キーが最後に書き込まれた接続 (新しい順) と、パスワードを保持しているセッションも表示されます。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `Host`, `User`, `UserSID`, `SourcePath` | ホスト、プロファイル フォルダーの名前、システムの `ProfileList` から得たユーザーの SID (システムの `SOFTWARE` ハイブがある場合)、およびハイブ。 |
| `Client` | `rdp`、`putty`、`winscp`、`mapped_drive`、または `network_share`。 |
| `Kind` | レコードの取得元: `rdp_mru`、`rdp_server`、`rdp_local_devices`、`putty_session`、`putty_host_key`、`winscp_session`、`winscp_host_key`、`network_drive`、`map_network_drive_mru`、`mount_point`。 |
| `Target`, `Port` | コンピューター (ホスト名または IP アドレス) とポート、または共有 (`\\server\share`)。ポートは、Windows またはクライアントがポートを書き込んでいる場合にのみ出力されます。 |
| `RemoteUsername` | 接続先で使用されたアカウント: `UsernameHint`、セッションの `UserName` (または PuTTY の `HostName` の `user@`)、割り当てられたドライブの `UserName`。 |
| `Protocol` | PuTTY の `Protocol` (`ssh`、`telnet`、`raw`、…)、WinSCP の `FSProtocol` (`sftp`、`scp`、`ftp`、`webdav`、`s3`)、割り当てられたドライブのプロバイダー (`Microsoft Windows Network`)。 |
| `MRU-Position` | リスト内の位置 (0 が最新): `MRU<n>`、`MRUList`、PuTTY の `Recent sessions`。 |
| `SessionName` | 保存されたセッションの名前 (`%20` などのエスケープはデコード済み)。 |
| `HostKeyType`, `HostKeyFingerprint`, `HostKey` | 受け入れた SSH ホスト キーのタイプ (`rsa2`、`ssh-ed25519`、`ecdsa-sha2-nistp256` など)、その OpenSSH フィンガープリント、および保存されているとおりの鍵の数値。 |
| `DriveLetter` | 割り当てられたドライブのドライブ文字。 |
| `PasswordStored` | セッションがパスワードを保持しているかどうか。パスワードはデコードしません。 |
| `Details` | その他の設定。CSV では `Name=Value; …`、JSON ではオブジェクトです: RDP 証明書の `CertHash`、`LocalDevices`、セッションのキー ファイル、プロキシ、SSH トンネル、ポート フォワーディング、リモート コマンドとディレクトリ、`StoredPasswords`、共有の `Label`、ドライブの `ConnectionType`。 |
| `KeyPath`, `ValueName` | キーと、レコードが 1 つの値に対応する場合はその値。 |
| `KeyLastWrittenUTC` | キーの最終書き込み時刻 (リストについては注意点を参照)。 |
| `DataRaw` | 値が文字列でない場合、またはデコードできない場合の値のバイト列 (16 進数)。 |
| `TransactionLogStatus`, `LogsApplied` | レジストリ回復コンテキスト。 |
| `Problems` | 型が誤っている値 (バイト列付き)、読み取れないホスト キー、存在しない値を指す `MRUList` の文字、およびリストに載っていない値。 |

## 調査戦略 { #investigation-strategy }

1. ユーザーごとに接続先をクライアント別に一覧にし、そのユーザーが本来接続するはずのシステムと照らし合わせます。管理共有 (`C$`、`ADMIN$`) や IP アドレスを探します。
2. 使用されたアカウント (`RemoteUsername`) を記録します。特にドメイン管理者や、他のコンピューターのローカル アカウントに注目します。
3. `HostKeyFingerprint` をサーバーのキーと照合し、`CertHash` を RDP サーバーの証明書と照合します。
4. 接続先のログオン イベント (4624 タイプ 10 と 3、1149)、Jump Lists と LNK ファイル (`mstsc.exe`、`putty.exe`、共有から開かれたファイル)、Prefetch、RDP ビットマップ キャッシュと関連付けます。
5. 削除されたエントリには `parse-registry read --recover-deleted` を使用し、クリアされたリストにはプロファイルの `NTUSER.DAT` の古いコピー (ボリューム シャドウ コピー、バックアップ) を使用します。

## さらに詳しい情報 { #further-details }

- [Microsoft: リモート デスクトップ接続の「コンピューター」ボックスからエントリを削除する](https://learn.microsoft.com/en-us/troubleshoot/windows-server/remote/remove-entries-from-remote-desktop-connection-computer)
- [PuTTY FAQ: PuTTY はデータをどこに保存しますか?](https://the.earth.li/~sgtatham/putty/0.83/htmldoc/AppendixA.html#faq-settings)
- [WinSCP: 構成ストレージ](https://winscp.net/eng/docs/config)
- [libyal winreg-kb: ターミナル サーバー クライアント](https://github.com/libyal/winreg-kb/blob/main/docs/sources/application-keys/Terminal-server-client.md)
- [libyal winreg-kb: マウント ポイント](https://github.com/libyal/winreg-kb/blob/main/docs/sources/explorer-keys/Mount-points.md)
- [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser)
