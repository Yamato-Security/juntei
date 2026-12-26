# Windows ファイアウォールのログ { #windows-firewall-logs }

## ログに記録される情報 { #what-the-log-records }

ログ記録が有効な場合、Windows ファイアウォールはテキストのログを書き込みます。許可した接続または破棄したパケットごとに 1 行です。各行には、プロトコル、送信元と宛先のアドレスとポート、方向、パケットのサイズ、TCP または ICMP の詳細が記録されます。最近の Windows 11 では、ソケットを所有するプロセスの ID も追加されます。このログは Security と Sysmon のイベント ログとは別に書き込まれるため、それらが無効だった、消去された、または収集されなかったコンピューターでも、ネットワークの活動を示すことがあります。

ログは W3C 形式に似たヘッダーで始まり、`#Fields` 行が、その後に続くすべての行のフィールドを示します。

```text
#Version: 1.5
#Software: Microsoft Windows Firewall
#Time Format: Local
#Fields: date time action protocol src-ip dst-ip src-port dst-port size tcpflags tcpsyn tcpack tcpwin icmptype icmpcode info path pid

2026-12-26 22:59:39 ALLOW TCP 192.0.2.8 192.0.2.10 50438 5985 0 - 0 0 0 - - - RECEIVE 4
2026-12-26 22:59:47 INFO-EVENTS-LOST - - - - - - - - - - - - 495 -
```

Windows Vista から Windows 10 までは、`pid` を除いた同じフィールドの一覧を書き込みます。Juntei は各行を、その上にある `#Fields` 行に従って読み取ります。そのため、両方のレイアウトに加え、フィールドの順序が異なる一覧や、Windows が書き込まないフィールドも読み取れます。

- **`ALLOW`**: ファイアウォールが接続を許可しました。Windows は、パケットごとではなく、接続が確立されるときに 1 回だけ記録します。`SEND` は送信、`RECEIVE` は受信です。
- **`DROP`**: ファイアウォールがパケットを破棄しました。たとえば、規則によってブロックされた受信接続の試行です。
- **`INFO-EVENTS-LOST`**: Windows がすべての行を書き込めませんでした。`Info` は失われた行の数です。

<span class="evidence-strength">この証拠から判断できること:</span> 記録された時刻に、コンピューターのファイアウォールがこれらのアドレスとポートの間の接続を許可した、またはパケットを破棄したと判断できます。その後に接続が成功したかどうか、どのユーザーによる接続か、何が送信されたかは、ログからはわかりません。

## 保存場所と収集 { #location-and-collection }

```text
C:\Windows\System32\LogFiles\Firewall\pfirewall.log
C:\Windows\System32\LogFiles\Firewall\pfirewall.log.old
```

ログ記録は既定で無効です。ログ記録はプロファイル (ドメイン、プライベート、パブリック) ごとに、許可された接続と破棄されたパケットについて別々に設定します。また、行を書き込むのは、ファイアウォールが有効なプロファイルだけです。管理者やグループ ポリシーは別のパスとファイル名を設定でき、プロファイルごとに別のログを使うこともできます。ログが最大サイズ (既定は 4,096 KB、上限は 32,767 KB) に達すると、Windows はログの名前を `pfirewall.log.old` に変更して以前の `.old` ファイルを置き換え、新しいログを開始します。通信の多いコンピューターでは、数時間で両方のファイルがいっぱいになることがあります。

設定は `SYSTEM` ハイブの `ControlSet00n\Services\SharedAccess\Parameters\FirewallPolicy\<profile>\Logging` にあります (`LogFilePath`、`LogFileSize`、`LogDroppedPackets`、`LogSuccessfulConnections`。プロファイルは `DomainProfile`、プライベートを表す `StandardProfile`、`PublicProfile` です)。グループ ポリシーは、設定を `SOFTWARE\Policies\Microsoft\WindowsFirewall\<profile>\Logging` に書き込みます。ログがないことや、許可された接続が記録されていないことが、ログ記録が無効だったためかどうかを判断するには、これらの設定を確認してください。稼働中のコンピューターでは、`Get-NetFirewallProfile` で設定を確認できます。

`Firewall` フォルダーと、設定で指定されたパスにあるログを収集してください。ディレクトリ入力と `auto-parse` は、すべての `pfirewall.log` と `pfirewall.log.old` に加え、ファイアウォールのヘッダー (`#Software: Microsoft Windows Firewall`) で始まるほかの `.log` または `.old` ファイルも読み取ります。たとえば、ポリシーで設定されたパスにある `domainfw.log` です。

## 分析時の注意点 { #analyst-cautions }

- **時刻はローカル時刻です。** Windows はコンピューターのローカル時刻をオフセットなしで書き込み、ヘッダーには `#Time Format: Local` と記載されます。`TimeZone` は `Local` です。ヘッダーに UTC と記載されている場合は `UTC`、ヘッダーに記載がない場合やログにヘッダーがない場合は `Unknown` になります。Juntei は時刻を書かれたとおりに残します。コンピューターのタイムゾーンを `parse-registry system-info` で確認し、そのオフセットを `--assume-offset` で `super-timeline` に指定してください。夏時間の開始または終了をまたぐログでは、1 つのオフセットではログの一部の時刻が正しくなりません。
- **設定された内容だけが記録されます。** 破棄されたパケットのログ記録が無効なら `DROP` の行はなく、許可された接続のログ記録が無効なら `ALLOW` の行はありません。ファイアウォールが無効なプロファイルは何も記録しません。Windows 11 でのテストでは、どのプログラムも待ち受けていないポートへの接続の試行は 1 行も残さず、待ち受けているポートへの試行で規則によってブロックされたものは `DROP` として記録されました。ポート スキャンで残る行は、送られたパケットよりはるかに少ないことがあります。
- **`ALLOW` の行は、セッションが成功したことを示すものではありません。** ファイアウォールは、接続の確立を許可しただけです。サービスがその接続を拒否することもあり、ログにはセッションの長さも送信されたバイト数も記録されません。`Size` は破棄されたパケットのサイズで、許可された接続では Windows は 0 を書き込みます。
- **方向はコンピューターから見たものです。** `SEND` では送信元が、`RECEIVE` では宛先が、そのコンピューター自身です。複数のアドレスを持つコンピューターは、それぞれのアドレスで現れることがあります。
- **プロセス ID が示すのはプロセスであり、プログラムやユーザーではありません。** `ProcessID` は、`pid` フィールドのあるログにだけあります。プロセス ID は再利用されるため、同じ時刻のプロセス作成イベント (Security 4688 または Sysmon 1) と照合してください。プロセス ID 4 は System プロセスです。カーネルの SMB サーバー、HTTP.sys (WinRM と IIS の通信を処理します)、ICMP は、この ID で記録されます。
- **行は順序が入れ替わったり、失われたりすることがあります。** Windows はログをまとめて書き込みます。`INFO-EVENTS-LOST` 行には Windows がその行を書き込んだ時刻が入るため、その後に続く行より遅い時刻になることがあります。失われた行は復元できません。
- **ログは改変されることがあります。** ログはテキスト ファイルなので、管理者権限があれば誰でもログ記録を無効にしたり、ログを変更したり削除したりできます。記録が途切れていることは改ざんの証明にはなりませんが、設定と、ログ ファイルについての `$MFT` と USN ジャーナルを確認してください。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-file firewall <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Windows Firewall logs
  -f, --file <FILE>      Parse one log

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file firewall -d evidence/ -o firewall.csv
juntei parse-file firewall -d evidence/ -t jsonl | jq 'select(.Action == "DROP")'
juntei parse-file firewall -f Windows/System32/LogFiles/Firewall/pfirewall.log
```

既定のファイル形式は CSV です。`-t csv`、`-t json`、`-t jsonl` を指定して `-o` を指定しない場合、レコードは標準出力に書き込まれます。どちらも指定しない場合は、概要だけが表示されます。概要には、ログとそのヘッダーのバージョン、アクションと方向ごとのレコード数、書かれたとおりの最初と最後の時刻、Windows が記録できなかった行、破棄されたパケットの送信元、許可された受信接続のプロトコルとローカル ポートごとの件数が表示されます。既存の出力を上書きするには `-C` を追加してください。`-C` を指定しても、入力ファイルの上に出力が書き込まれることはありません。

Juntei は、ログの 1 行ごとに 1 つのレコードを、ログのパス順に書き込みます。各ログは 1 行ずつ読み取ります。`-f` を指定した場合は、ファイアウォールのヘッダーで始まるファイルであれば、どの名前のファイルでも読み取ります。ファイルの先頭が切り取られているなどの理由でヘッダーがないログは、Windows が使う名前 (`pfirewall.log` と `pfirewall.log.old`) の場合にだけ Windows のフィールド順で読み取り、`Problems` にその旨を示します。破損があっても処理は止まりません。途中で切れている行、最後のフィールドの後に値がある行、フィールドに合わない値がある行、NUL バイトを含む行、8,192 バイトを超える行は、読み取れた部分を残し、`Problems` に何が問題だったかを示します。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `Time` | 行の `date` と `time` を書かれたとおりに出力したもの (`YYYY-MM-DD HH:MM:SS`)。ヘッダーでログが UTC とされている場合は `Z` を付けます。行に有効な日付または時刻がない場合は空です。 |
| `TimeZone` | ログの `#Time Format` 行から得た `Local`、`UTC`、または `Unknown`。上記の注意点を参照してください。 |
| `Action` | `ALLOW`、`DROP`、または `INFO-EVENTS-LOST`。それ以外のアクションは書かれたとおりに残します。 |
| `Protocol` | `TCP`、`UDP`、`ICMP` (ICMPv6 を含む)、またはプロトコル番号 (IGMP を表す `2` など)。 |
| `SourceIP`、`SourcePort` | 接続またはパケットの送信元。 |
| `DestinationIP`、`DestinationPort` | 接続またはパケットの宛先。 |
| `Direction` | `path` フィールド。`SEND` (送信)、`RECEIVE` (受信)、`FORWARD`、または `UNKNOWN` です。 |
| `ProcessID` | ソケットを所有するプロセス (`pid`。最近の Windows 11 のみ)。 |
| `Size` | パケットのサイズ (バイト単位)。許可された接続では 0 です。 |
| `TcpFlags` | 破棄された TCP パケットのフラグ。`A` (ACK)、`F` (FIN)、`P` (PSH)、`R` (RST)、`S` (SYN)、`U` (URG) です。 |
| `TcpSyn`、`TcpAck` | TCP のシーケンス番号と確認応答番号。 |
| `TcpWin` | TCP のウィンドウ サイズ。 |
| `IcmpType`、`IcmpCode` | ICMP パケットのタイプとコード。 |
| `Info` | `INFO-EVENTS-LOST` の場合、失われた行の数。 |
| `Details` | Windows が書き込まないフィールドと、最後のフィールドの後にある値 (`Extra1`、`Extra2` など)。`name: value` の組で示します。 |
| `SourceFile` | ログ。入力ディレクトリからの相対パスです。 |
| `Line` | ログ内の行番号。 |
| `LinePart` | NUL バイトで 1 行が複数の部分に分かれた場合の順番 (1 から始まる)。分割されていない行では空欄。 |
| `Problems` | 途中で切れた行や破損した行、フィールドに合わない値、ヘッダーのないログ、または時刻形式のないヘッダー。省略しないでください。 |

ログ内の各 `-` は空の値です。JSON と JSONL は同じフィールドを保持します。`Line` は数値、`Details` はオブジェクト、`Problems` はリストで、空の値は `null` です。ログにはコンピューター名もユーザー名も記録されません。対象のコンピューターは、そのログがあったディスクのコンピューターです。

## タイムラインでの扱い { #timeline-behavior }

`auto-parse` は、レコードを `NetworkActivity/FirewallLogs.csv` (または `.json`/`.jsonl`) に保存し、統合された `-j` タイムラインに追加します。`-Z` を指定すると、UTC の時刻はそのオフセットで表示されます。ローカル時刻と不明な時刻はそのまま残ります。`super-timeline` は、各行の `Time` から 1 つのイベントを作ります。イベントは `Windows Firewall allowed outbound connection`、`Windows Firewall allowed inbound connection`、`Windows Firewall dropped inbound packet`、`Windows Firewall dropped outbound packet`、または `Windows Firewall could not log every event` で、パスには `TCP 192.0.2.8:50438 -> 192.0.2.10:5985` のような値が入ります (IPv6 アドレスは角かっこで囲みます)。ローカル時刻は、`--assume-offset` を指定した場合にだけイベントになります。

すべての行がイベントになります。Windows が保持するファイルは最大 2 つ (それぞれ最大 32 MB、数十万行程度) にすぎず、ブロックされたスキャンや予期しない接続こそ、調査担当者がタイムラインで探すものだからです。

## 調査戦略 { #investigation-strategy }

1. 概要を確認します。破棄されたパケットの送信元と、ローカル ポートごとの許可された受信接続から、スキャンや公開されているサービスがひと目でわかります。
2. 予期しないアドレスからリモート アクセス用のポート (RDP 3389、SMB 445、WinRM 5985 と 5986、SSH 22) への受信接続と、見慣れないアドレスへの送信接続を探します。特に、不審なプロセスと一致するプロセス ID からの接続に注目します。
3. 接続がなかったと結論付ける前に、ログ記録の設定と `INFO-EVENTS-LOST` 行を確認します。
4. 時刻をコンピューターのオフセットで変換してから、ログオン イベント (ログオン タイプ 3 または 10 の Security 4624)、プロセス作成イベント、[SRUM](srum.md) のネットワーク使用状況、リモート コンピューターのログと比較します。フィルタリング プラットフォームの接続の監査が有効だった場合は、Security イベント 5156 (許可) と 5157 (ブロック) に、同じ判断がプログラムのパスとともに記録されています。

## テストしたバージョン { #tested-versions }

テストには、Windows 11 バージョン 26H2 (ビルド 26300) がラボの VM で書き込んだログを使用しています。IPv4 と IPv6 で許可および破棄された TCP、UDP、ICMP の通信、`pfirewall.log.old` へのローテーション、Windows がヘッダーの後に書き込んだ NUL のパディング、実際の `INFO-EVENTS-LOST` 行を含みます。アドレスはドキュメント用のアドレスに置き換えています。Windows Vista から Windows 10 までの 17 フィールドのレイアウトは、plaso の公開テスト ログと合成ログで確認しています。合成ログでは、別のパスにあるログ、繰り返されるヘッダー、別のフィールド順や時刻形式、ヘッダーのないログ、破損した行も確認しています。Juntei は plaso 自身のテストが期待する値を返し、別途作成した Python の読み取り処理は、すべての行のすべてのフィールドで同じ値を返します。[パーサーの検証](../resources/validation.md#windows-firewall-logs)を参照してください。

## さらに詳しい情報 { #further-details }

- [セキュリティ設定](security-settings.md): ファイアウォールのプロファイルが有効かどうか
- [システム情報](system-info.md): `--assume-offset` に使う、コンピューターのタイムゾーン
- [SRUM](srum.md): アプリケーションごとのネットワーク使用状況
- [Microsoft: Windows ファイアウォールのログを構成する](https://learn.microsoft.com/en-us/windows/security/threat-protection/windows-firewall/configure-the-windows-firewall-log)
- [Microsoft: Set-NetFirewallProfile](https://learn.microsoft.com/en-us/powershell/module/netsecurity/set-netfirewallprofile)
- [plaso の Windows ファイアウォール パーサー](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/winfirewall.py)
