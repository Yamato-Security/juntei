# DPAPI の資格情報とキー { #dpapi-credentials-and-keys }

## DPAPI が保護するもの { #what-dpapi-protects }

Data Protection API (DPAPI) は、Windows や多くのプログラムがシークレットをディスクに保存するための仕組みです。資格情報マネージャーや Vault に保存されたパスワード、Wi-Fi のキー、スケジュールされたタスクのパスワード、Chromium 系ブラウザが保存したパスワードと Cookie の暗号化に使うキーなどがこれで保護されています。各シークレットは、マスターキーで暗号化された DPAPI の「BLOB」です。マスターキーは、その所有者だけが持つもの、つまりユーザーのパスワード、またはコンピューター自身のシークレットの場合は LSA シークレットの `DPAPI_SYSTEM` で暗号化されて保存されています。

`juntei parse-dpapi` は、これらのファイルをまとめて読み取ります。BLOB は、そこに指定されたマスターキーがなければほとんど意味を持たないためです。

- **キーがない場合**は、暗号化されずに保存されている情報を報告します。各マスターキーのバージョン、アルゴリズム、ラウンド数、セクション、優先キーかどうか (優先キーであればその有効期限)、各 CREDHIST エントリのアルゴリズム、各 Vault 資格情報のスキーマ、フレンドリ名、最終書き込み時刻、各 Wi-Fi プロファイルのネットワーク名とセキュリティ、各ブラウザのキーの種類、そして保護されたすべての項目について、必要なマスターキーとその所有者です。
- **パスワード、NT ハッシュ、ドメインのバックアップキー、マスターキー、`DPAPI_SYSTEM` のいずれかがある場合**は、マスターキーを復号し、CREDHIST のチェーンをたどって以前のパスワードで作られたキーも復号したうえで、保護された項目を読み取ります。各資格情報のターゲット、ユーザー名、種類、永続性、最終書き込み時刻と、各 Vault 資格情報のターゲットとユーザー名です。
- **シークレットそのもの** (パスワード、Wi-Fi のキー、ブラウザのキー、マスターキー) は、`--reveal` を指定した場合にだけ書き込まれます。指定しない場合、出力には各シークレットの長さだけが示されます。[シークレットと `--reveal`](#reveal) を参照してください。

<span class="evidence-strength">この証拠から判断できること:</span> このアカウントは、このターゲットの資格情報をこのユーザー名で保存し、その資格情報が最後に書き込まれたのはこの時刻です。または、コンピューターはこの Wi-Fi ネットワークのキーを保存していました。保存された資格情報からわかるのは、誰かがそのプロファイルで資格情報を保存したことです。それが使われたことも、いつ使われたかもわかりません。

## ファイルとそれぞれからわかること { #files-and-what-each-proves }

| レコード | ファイル | わかること |
|---|---|---|
| `MasterKey` | `Protect\<SID>\<GUID>` | アカウントが DPAPI のキーを持っていたこと、およびどのキーがいつまで優先キーだったか。キーのアルゴリズムから、キーを作った Windows の世代がわかります (Windows 7 以降は SHA-512 と AES-256、それより前は SHA-1 の HMAC と 3DES)。`DomainKey` セクションがあればドメイン アカウントです。`Preferred` の有効期限から 90 日を引くと、現在のキーが作られたおおよその時期になります。 |
| `MasterKey` | `Preferred` | どのマスターキーが現在のキーで、Windows がいつ新しいキーを作るか。有効期限はそのキーの行に示されます。`-f` を指定した場合は、このファイルが指定するキーを同じフォルダーから読み取ります。 |
| `CredHist` | `Protect\CREDHIST` | アカウントのパスワードが変更されたこと。以前のパスワード 1 つにつき 1 つのエントリがあります。エントリを復号すると以前のパスワードのハッシュが得られ、そのパスワードでまだ暗号化されているマスターキーを復号できます。 |
| `Credential` | `Microsoft\Credentials\<32 hex digits>` | 資格情報マネージャーのエントリ。保存されたリモート デスクトップ、ネットワーク共有、その他の Windows 資格情報 (`cmdkey`、「資格情報を記憶する」) です。SYSTEM のプロファイルでは、別のアカウントで実行するよう設定されたスケジュールされたタスクのパスワードも含まれます。キーがない場合に読み取れるのは、必要なマスターキーと説明だけです。 |
| `VaultPolicy` | `Vault\<GUID>\Policy.vpol` | Vault (`Web Credentials` または `Windows Credentials`) と、その 2 つのキーを復号するマスターキー。 |
| `VaultCredential` | `Vault\<GUID>\<GUID>.vcrd` | Vault のエントリ。Internet Explorer と従来の Edge の Web パスワード、およびアプリが Windows の `PasswordVault` で保存したパスワードです。スキーマ、フレンドリ名、最終書き込み時刻は暗号化されていません。ターゲット、ユーザー名、シークレットを読み取るには Vault のキーが必要です。 |
| `WifiProfile` | `Wlansvc\Profiles\Interfaces\<interface>\<profile>.xml` | コンピューターがこの無線ネットワークを知っていたこと。ネットワークの名前、認証、暗号化がわかります。キーは SYSTEM のマシンキーで保護されています。 |
| `BrowserKey` | `User Data\Local State` | Chromium 系ブラウザ (Chrome、Edge、Brave、Opera、Vivaldi など) にこのユーザーのプロファイルがあったこと、およびブラウザが保存したパスワードと Cookie の暗号化に使うキー (`encrypted_key`、Chrome 127 以降はアプリバインド暗号化の `app_bound_encrypted_key`)。 |

`parse-dpapi` が読み取るのはブラウザのキーだけです。`Login Data` や `Cookies` は復号しません。これらの暗号化されていないフィールドは [Web ブラウザ](browser.md) のページで説明しているコマンドで読み取れます。

## 保存場所と収集 { #location-and-collection }

```text
%APPDATA%\Microsoft\Protect\<SID>\<GUID>, Preferred       each user's master keys
%APPDATA%\Microsoft\Protect\CREDHIST                       each user's password history
%APPDATA%\Microsoft\Credentials\                           roaming credentials (Enterprise)
%LOCALAPPDATA%\Microsoft\Credentials\                      local credentials (Local machine)
%LOCALAPPDATA%\Microsoft\Vault\<GUID>\, %APPDATA%\Microsoft\Vault\<GUID>\
%LOCALAPPDATA%\<vendor>\<browser>\User Data\Local State   (Opera: %APPDATA%\Opera Software\Opera Stable\Local State)
C:\Windows\System32\Microsoft\Protect\S-1-5-18\            machine keys
C:\Windows\System32\Microsoft\Protect\S-1-5-18\User\       SYSTEM's user keys
C:\Windows\System32\config\systemprofile\AppData\...       SYSTEM's credentials and vaults
C:\Windows\ServiceProfiles\LocalService\..., NetworkService\...
C:\ProgramData\Microsoft\Vault\
C:\ProgramData\Microsoft\Wlansvc\Profiles\Interfaces\<interface GUID>\<profile GUID>.xml
C:\Windows\System32\config\SYSTEM, SECURITY                DPAPI_SYSTEM (with their logs)
```

ユーザーの `Protect` フォルダーは、資格情報や Vault と一緒にフォルダーごと収集してください。BLOB はマスターキーがなければ復号できず、以前のパスワードで作られたマスターキーを復号するには `CREDHIST` が必要です。`Protect` フォルダーは隠しフォルダーで、マシンキーは SYSTEM しか読み取れません。ディレクトリ入力では、Windows がこれらのファイルを保存する場所をもとに、どの深さにあってもファイルを見つけます。そのため、収集データやマウントしたイメージのフォルダーをそのまま指定できます。`DPAPI_SYSTEM` は、同じフォルダーにある `SYSTEM` と `SECURITY` のハイブから、または見つかった `SYSTEM` と `SECURITY` のハイブがそれぞれ 1 つだけの場合はその 2 つから、トランザクション ログを再生したうえで読み取ります。`-f` は名前に関係なく 1 つのファイルを読み取り、名前または内容から種類を判別します。`--master-keys <DIR>` を指定すると、別の場所で収集したマスターキーのフォルダーも読み取ります。

## 復号に使うキー { #key-material }

どのキーで何を復号できるかを次に示します。

| キー | 復号できるもの |
|---|---|
| `--password [USER=]PASSWORD` | そのユーザーのマスターキー。ローカル アカウントはパスワードの SHA-1 でマスターキーを保護し、ドメイン アカウントは NT ハッシュで保護します。Windows 10 バージョン 1607 以降のドメイン アカウントは、NT ハッシュから PBKDF2 で導出したキーを使います。Juntei はこの 3 つの形式をすべて試します。 |
| `--ntlm-hash [USER=]HASH` | ドメイン アカウントのマスターキー (NT ハッシュを使う両方の形式)。ローカル アカウントのキーを復号するにはパスワードそのものが必要なため、このオプションでは復号できません。 |
| `--pvk FILE` | パスワードに関係なく、すべてのドメイン ユーザーのマスターキー。マスターキーの `DomainKey` セクションを使って復号します。ファイルは、ドメインの DPAPI バックアップキーを暗号化されていない `.pvk` ファイル (RSA 秘密キー) にしたもので、一般的なツールがエクスポートする形式です。 |
| `--dpapi-system HEX` | SYSTEM のマシンキーとユーザーキー、および LOCAL SERVICE と NETWORK SERVICE のキー。これで Wi-Fi のキー、SYSTEM の資格情報 (スケジュールされたタスクのパスワード)、アプリバインド暗号化されたブラウザのキーの SYSTEM の層を復号できます。このキーを試すのは、SYSTEM の `Protect` フォルダー (`Windows\System32\Microsoft\Protect\S-1-5-18` とその `User` フォルダー) と、LOCAL SERVICE と NETWORK SERVICE のプロファイルにあるマスターキーのうち、収集データのどの `Users` フォルダーにも含まれないもの、および `-f` で指定したマスターキーのうち、SID が不明なものかサービスの SID を持つものだけです。マシンキー、ユーザーキーの順に指定します (合わせて 16 進数で 40 バイト。`0x`、`:`、空白は無視されます。バージョンを含む 44 バイトのシークレットも使えます)。このオプションを指定しない場合は、`-d` で見つかった `SYSTEM` と `SECURITY` のハイブから、現在の値と以前の値を読み取ります。 |
| `--master-key GUID:HEX` | そのマスターキーで保護された項目。64 バイトのキーか、その 20 バイトの SHA-1 で指定します (メモリ イメージから取り出したキーなど)。各項目の署名をそのキーで検証するため、キーが誤っていれば `Wrong password or key` になります。マスターキー自体の行には `GivenKey` と示され、キーは出力されません。 |
| `CREDHIST` (`-d` で検出) | 現在のパスワードまたはハッシュで復号すると、最新のエントリから 1 つ前のパスワードのハッシュが得られます。そのハッシュで次のエントリを復号でき、以降も同様に続きます。これらのパスワードのいずれかでまだ暗号化されているマスターキーも復号できます (`KeySource` は `CredHist`)。 |

パスワードやハッシュをユーザーに結び付けるには `USER=` を使います。`USER` には、`--password analyst=...` のようにプロファイル フォルダーの名前を指定するか、`--ntlm-hash S-1-5-21-...-1105=...` のように SID を指定します。`USER=` のない値は、すべてのユーザーに対して試されます。Windows のユーザー名には `=` を使えないため、最初の `=` までがユーザーとして扱われます。`=` を含むパスワードをすべてのユーザーに試すには、`*=PASSWORD` の形で指定してください。どのオプションも繰り返し指定できます。`Protect\<SID>` フォルダーの外にあるマスターキーは、SID を指定した値でのみ試されます。SID がキーの一部だからです。

Windows は 90 日ごとに新しいマスターキーを作り、古いキーも保持するため、古い BLOB も引き続き復号できます。ユーザーがパスワードを変更すると、Windows は既存のマスターキーを新しいパスワードで暗号化し直し、古いパスワードを CREDHIST に追加します。シャドウ コピーや以前の収集データにあるような、変更前のマスターキー ファイルは古いパスワードで暗号化されたままですが、CREDHIST を使えば復号できます。管理者がパスワードをリセットした場合、Windows は古いパスワードを知らないため、古いパスワードは CREDHIST に追加されません。その場合、古いパスワードで暗号化されたキーは、古いパスワードそのものかドメインのバックアップキーでしか復号できません。

## シークレットと `--reveal` { #reveal }

`-o` には、証拠データのフォルダーの外にある、アクセスを制限した保存先を指定してください。レポートの出力先にシンボリックリンクは指定できません。`-C` を指定した場合も、新しいファイルの書き込みが成功してから以前のレポートを置き換えます。Linux と macOS では、既定で所有者だけがファイルにアクセスできます。Windows では保存先フォルダーのアクセス許可を確認してください。標準出力をリダイレクトする場合、ファイルの作成はシェルが行います。

`--reveal` を指定しない場合も出力の列は同じですが、`Secret` と `SecretFormat` は空になり、`SecretLength` にシークレットの長さがバイト単位で示されます。シークレットのハッシュなど、シークレットから導出した値は一切書き込みません。`--reveal` を指定すると、Juntei は出力に復号されたパスワードとキーが含まれることを警告する 1 行のメッセージを標準エラー出力に表示し、`Secret` には次の値が入ります。

- 資格情報または Vault 資格情報のシークレット。制御文字を含まない有効なテキストであればテキストとして、そうでなければ 16 進数で (`Hex`) 書き込みます。ドメインのパスワード (`CredentialType` が `Domain password` と `Domain visible password`) と Vault 資格情報は、UTF-16LE として読み取ります (`SecretFormat` は `UTF-16LE`)。その他の資格情報には、保存したプログラムが書き込んだものがそのまま入っています。Windows 自身のツールは UTF-16LE で書き込み、それ以外のプログラム (Git の credential helper など) は UTF-8 で書き込むことがよくあります。Juntei は、有効な UTF-8 のテキストであれば UTF-8 として、そうでなければ UTF-16LE として表示します。どちらとしてもテキストとして読めるバイト列もあり (UTF-16LE のテキスト `東山` は UTF-8 のテキスト `qgq\` になります)、その場合は、シークレットが UTF-16LE のテキストとしても読めることが `Problems` に示されます。
- Wi-Fi のキー。プロファイルに書かれているとおりに書き込みます (パスフレーズはテキスト、生のキーは 16 進数)。
- 16 進数で書き込むもの: マスターキー (64 バイト)、Vault ポリシーの 2 つのキーを続けたもの、ブラウザのキー (32 バイト)、CREDHIST エントリにある以前のパスワードの SHA-1 と NT ハッシュをこの順に続けたもの (36 バイト)。

コマンド ラインで指定したパスワード、ハッシュ、キーは、出力、ログ、`Problems`、エラー メッセージのいずれにも書き込まれません。オプションの値の形式が正しくない場合、メッセージに示されるのはオプションの名前で、値は示されません。ただし、これらはシェルの履歴や解析用コンピューターのプロセス ログに残る可能性があります。シークレットを書き出した出力は、元になった証拠と同じように厳重に管理してください。`auto-parse` がシークレットを出力することはなく、パスワードも受け付けません。

## 法的・倫理的な利用 { #legal-and-ethical-use }

証拠を保有している場合でも、資格情報を復号するには、令状、所有者の同意、組織のポリシーなどの法的な権限が必要になることがあります。使用を許可されたパスワード、ハッシュ、キーだけを使い、調査に必要なものだけを復号し、明らかにしたシークレットは証拠として扱ってください。明示的に許可されていない限り、復元した資格情報を使ってシステムやサービスにログオンしないでください。

## 分析時の注意点 { #analyst-cautions }

- **時刻はファイルの内容からのみ取得します。** マスターキーと CREDHIST エントリには時刻がありません。資格情報マネージャーのファイルの最終書き込み時刻は暗号化された部分にあるため、ファイルを復号できたときにだけ示されます。Vault 資格情報の最終書き込み時刻は暗号化されていません。ファイル システムの時刻は使いません。
- **資格情報はログオンではありません。** 保存された資格情報からわかるのは、そのプロファイルで資格情報が保存されたことです。使われたと判断する前に、接続元と接続先の両方でログオン イベント、RDP と SMB のログを確認してください。
- **`Wrong password or key` にはいくつかの原因があります。** パスワードの誤り、別のアカウントのパスワード、ローカル アカウントへの NT ハッシュの指定、以前のパスワードで作られたキーに対して CREDHIST がないこと、別のコンピューターのマスターキーなどです。`Master key missing` は、項目が指定するマスターキーが見つからなかったことを意味します。所有者の `Protect` フォルダーを収集するか、`--master-keys` で指定してください。
- **ユーザー** は、プロファイル フォルダーと、同じプロファイル内の `Protect\<SID>` フォルダーから判断します (`UserSource`)。マスターキーが見つかった項目には、プロファイルからユーザーがわからない場合や、プロファイルが別のユーザーを示す場合に、そのキーの所有者が割り当てられます (`Master key`)。SYSTEM のキーで復号する Wi-Fi のキーや、2 つの SID のキーを持つプロファイル フォルダーにある項目がこれに当たります。CREDHIST エントリには、それが属する SID が記録されています。
- **アプリバインド暗号化されたブラウザのキー。** Chrome 127 以降は、キーを 3 つの層で暗号化します。フラグで示される Chrome の昇格サービスによる処理、次にユーザーの DPAPI キー、最後に SYSTEM のユーザーキーです。Juntei はこれらを逆の順序で復号します。フラグ `1` (AES-256-GCM) と `2` (ChaCha20-Poly1305) は復号できます。フラグ `3` は Windows の CNG キー ストレージにあるキーでキーを暗号化する方式で、Juntei はそのキーを読み取らないため、`Not supported` として報告し、フラグを `Flags` に示します。フラグの処理なしで保存されたキー (32 バイト) は、そのまま読み取ります。
- **破損** は報告されますが、処理は止まりません。途中で切れたファイルや破損したファイルからは読み取れた内容を残し、何が問題だったかを `Problems` に示します。CREDHIST エントリが破損していると、チェーンはそのエントリで止まり、それより前のパスワードにはたどり着けません。PBKDF2 のラウンド数が 100,000 を超えるマスターキーと CREDHIST エントリ (Windows 10 と 11 が書き込むのは 8,000) は試行しません。また、仕込まれたファイルによって処理が止まらないように、1 回の実行で PBKDF2 のラウンド数が合計 100,000,000 (約 1 分) に達すると、それ以降はキーを試行しません。どちらも `Not tried` として報告されます。この上限に達した場合は、各パスワードやハッシュをそのユーザーにだけ指定する (`USER=`) か、解析するファイルを減らしてください。

## Juntei で解析する { #parse-with-juntei }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-dpapi <-d <DIR>|-f <FILE>> [OPTIONS]

Input:
  -d, --directory <DIR>    Directory to search recursively for master keys, CREDHIST, credentials, vaults, Wi-Fi profiles, Chromium Local State files and SYSTEM and SECURITY hives
  -f, --file <FILE>        File path to one master key, Preferred, CREDHIST, credential, vault (.vpol, .vcrd), Wi-Fi profile (.xml) or Local State file
      --master-keys <DIR>  Directory to search for master keys as well (repeatable)

Keys:
      --password <[USER=]PASSWORD>  A user's password: [USER=]PASSWORD, USER a profile folder name or SID; without USER= it is tried for every user, and *=PASSWORD tries a password containing = for every user (repeatable)
      --ntlm-hash <[USER=]HASH>     A user's NT hash: [USER=]HASH, 32 hexadecimal digits (repeatable)
      --pvk <FILE>                  Domain backup key: an unencrypted .pvk file, for domain users' master keys (repeatable)
      --master-key <GUID:HEX>       A decrypted master key: GUID:HEX, the 64-byte key or its 20-byte SHA-1 (repeatable)
      --dpapi-system <HEX>          DPAPI_SYSTEM: the machine key then the user key in hexadecimal (repeatable). Read from SYSTEM and SECURITY hives that -d finds

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving
      --reveal              Write decrypted passwords and keys to the Secret column (otherwise only their length)

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
# What is there, without keys (and what the collected hives' DPAPI_SYSTEM opens)
juntei parse-dpapi -d evidence/HOST1 -o dpapi.csv
# A user's password, with the secrets
juntei parse-dpapi -d evidence/HOST1 --password 'analyst=<password>' --reveal -o dpapi-revealed.csv
# Every domain user, with the domain backup key
juntei parse-dpapi -d evidence/ --pvk backupkey.pvk -t jsonl
# One credential file, with its owner's Protect folder collected elsewhere
juntei parse-dpapi -f Credentials/<FILE> --master-keys Protect/ --ntlm-hash '<SID>=<hash>'
```

`-o` も `-t` も指定しない場合は、概要だけが表示されます。概要には、見つかったファイル、マスターキー、ハイブから得た `DPAPI_SYSTEM` の値の数、種類ごとのレコード数とそのうち復号できた数が含まれます。`-o` を指定せずに `-t csv`、`-t json`、`-t jsonl` を指定すると、レコードは標準出力に書き込まれます。既存の出力を上書きするには `-C` を追加します。ファイルが 1 つも見つからない場合、Juntei は `No DPAPI files (...) were found in <DIR>` と表示します。16 MiB (`Local State` は 64 MiB) を超えるファイルは報告され、読み取られません。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `RecordType` | `MasterKey`、`CredHist`、`Credential`、`VaultPolicy`、`VaultCredential`、`WifiProfile`、`BrowserKey` のいずれか。 |
| `Decrypted` | 保護された部分を復号できた場合 (または Wi-Fi のキーが暗号化されていない場合) は `Yes`、それ以外は `No`。 |
| `KeySource` | 復号に使ったもの: `Password`、`NTLMHash`、`CredHist` (CREDHIST から得た以前のパスワード)、`DomainBackupKey`、`DPAPISystem`、`GivenKey`、`Unprotected` (暗号化されていない Wi-Fi のキー)。アプリバインド暗号化されたブラウザのキーでは、層ごとに示します。 |
| `Reason` | 復号できなかった理由: `No key given`、`Wrong password or key`、`Master key missing`、`Master key damaged`、`Vault policy missing`、`Damaged`、`Not supported`、`Not tried`、`No secret stored`。 |
| `MasterKeyGUID` | マスターキーの GUID、または項目に必要なマスターキーの GUID (アプリバインド暗号化のキーでは、SYSTEM のキー、ユーザーのキーの順に 2 つ)。 |
| `User`, `UserSID`, `UserSource` | 所有者と、その根拠: `Profile folder`、`Protect folder`、`System profile`、`Master key`、`CREDHIST entry`。 |
| `LastWritten` | 資格情報 (復号できた場合) または Vault 資格情報の最終書き込み時刻 (UTC)。 |
| `PreferredExpiryTime`, `Preferred` | マスターキーについて、`Preferred` ファイルがそのキーに設定している有効期限 (UTC) と、そのファイルがそのキーを指定しているかどうか。 |
| `Version`, `Flags` | マスターキーまたは CREDHIST エントリのバージョンとマスターキーのフラグ。資格情報のフラグ。アプリバインド暗号化のキーのフラグ。 |
| `HashAlgorithm`, `CipherAlgorithm`, `Rounds` | マスターキーまたは CREDHIST エントリの保護方法。`SHA-512`、`AES-256`、`8000` など。 |
| `Sections` | マスターキー ファイルのセクション: `MasterKey`、`BackupKey`、`CredHist`、`DomainKey`。 |
| `CredHistGUID`, `DomainKeyGUID` | マスターキーまたはエントリのリンク先の CREDHIST エントリと、ドメインのバックアップキーの GUID。 |
| `Description` | BLOB の説明。`Local Credential Data`、`Enterprise Credential Data`、`Google Chrome` など。 |
| `Name` | Vault の名前、Vault 資格情報のフレンドリ名、または Wi-Fi プロファイルの名前。 |
| `Target`, `TargetAlias`, `Identity` | 資格情報の用途 (`Domain:target=TERMSRV/rdp.example.test` や `LegacyGeneric:target=...` など)、その別名、一緒に保存されたユーザー名。Vault 資格情報では、リソースとユーザー名。 |
| `CredentialType`, `Persist` | `Generic`、`Domain password`、`Domain certificate`、`Domain visible password` など。`Session`、`Local machine`、`Enterprise` (プロファイルとともにローミングされます)。 |
| `Comment`, `CredentialAttributes` | 資格情報のコメントと属性の名前。属性の値はシークレットを含む可能性があるため書き込みません。 |
| `Schema` | Vault 資格情報のスキーマ名。`.vsch` ファイルまたは Windows の既知のスキーマから取得し、どちらにもなければ GUID。 |
| `SSID`, `Authentication`, `Encryption`, `KeyType` | Wi-Fi ネットワークの名前とセキュリティ、キーの種類 (`passPhrase` または `networkKey`)。ブラウザのキーでは `encrypted_key` または `app_bound_encrypted_key`。 |
| `Browser`, `ProfilePath` | `Local State` のパスから判断したブラウザと、その `User Data` フォルダー。 |
| `Secret`, `SecretLength`, `SecretFormat` | [シークレットと `--reveal`](#reveal) を参照してください。 |
| `SourceFile` | 入力ディレクトリからの相対パスで示したファイル。 |
| `Problems` | 途中で切れたファイルや破損したファイル、署名がマスターキーと一致しない BLOB、不明なレイアウトなどの注記。省略しないでください。 |

JSON と JSONL も同じフィールドを持ちます。数値は数値として、`Problems` はリストとして書き込まれ、空の値は `null` になります。

## 自動解析 { #automatic-parsing }

`auto-parse` は、収集した各コンピューターに対して `parse-dpapi -d` を実行し、レコードを `Accounts/DPAPI.csv` (または `.json`/`.jsonl`) として `DPAPI-logs.txt` とともに保存します。パスワードは指定せず、シークレットも一切出力しません。レコードに含まれるのは、上記のメタデータと、コンピューター自身の `DPAPI_SYSTEM` で復号できるもの (Wi-Fi プロファイル、SYSTEM の資格情報とマシンキー) で、シークレットは長さだけです。それ以外を復号するには、キーを指定して `parse-dpapi` を自分で実行してください。VHDX と E01 のイメージでは、DPAPI のファイル、Vault のスキーマ、`SYSTEM` と `SECURITY` のハイブがステージングされます。

## タイムラインでの扱い { #timeline-behavior }

`super-timeline` は 3 種類のイベントを作ります。詳細には、ユーザー、マスターキー、キーの復号元と、資格情報のターゲット、ユーザー名、種類、コメントが含まれます。`--reveal` を指定して作った出力からでも、シークレットを含むイベントは作られません。

| イベント | 元のフィールド | パス |
|---|---|---|
| `Credential Manager credential last written` | 復号できた資格情報の `LastWritten` | ターゲット。なければファイル |
| `Vault credential last written` | `LastWritten` | ターゲット。なければファイル |
| `DPAPI preferred master key expires` | `PreferredExpiryTime` | マスターキーの GUID |

有効期限は期日であり、実際に起きた出来事ではありません。ただし、現在のキーの時期を示します。Windows はキーを作ってから 90 日後を有効期限に設定するため、有効期限の約 90 日前にそのプロファイルで DPAPI が使われていたことがわかります。

## 調査戦略 { #investigation-strategy }

1. まずキーを指定せずに `parse-dpapi` を実行するか、`Accounts/DPAPI.csv` を読みます。シークレットに触れることなく、どのプロファイルに資格情報や Vault があるか、コンピューターがどの Wi-Fi ネットワークを知っていたか、コンピューター自身のキーで何が復号できるかがわかります。
2. 復号できた SYSTEM の資格情報を読みます。`Domain:batch=TaskScheduler:Task:{GUID}` というターゲットはパスワード付きで保存されたスケジュールされたタスクで、ユーザー名はタスクを実行するアカウントを示します。[スケジュールされたタスクのファイル](scheduled-tasks.md) や [タスクスケジューラキャッシュ](taskcache.md) と比較してください。
3. 許可を得ていて、キーがある場合は、ユーザーの資格情報を復号します。`TERMSRV/<host>` というターゲットは保存されたリモート デスクトップのログオン、`Domain:target=<host>` はネットワーク共有やその他の Windows ログオンです。[リモートアクセス (ユーザー側)](remote-access.md)、[RDP ビットマップキャッシュ](rdp-cache.md)、接続先コンピューターのログオン イベントと比較してください。
4. `LastWritten` と優先キーの有効期限を使って資格情報が保存された時期をタイムラインに位置付け、CREDHIST のエントリからパスワードの変更回数を数えます。

## テストしたバージョン { #tested-versions }

テストには、Juntei 独自のジェネレーターが書き込む合成の収集データ (`test_files/dpapi/`) を使っています。この収集データには、3 つのパスワードを持つローカル アカウント、Vista 形式の HMAC-SHA-1 と 3DES のマスターキー、CREDHIST のチェーン、8 つの資格情報マネージャーのファイル、Web 資格情報とアプリの資格情報を持つ Vault、アプリバインド暗号化のフラグ 1、2、3 を持つ Chrome、Edge、Brave、Chromium のキー、ドメインのバックアップキーとともに 2 つのドメイン アカウント、`DPAPI_SYSTEM` を含む SYSTEM と SECURITY のハイブ、マシンキーと SYSTEM のユーザーキー、スケジュールされたタスクの資格情報、Wi-Fi プロファイル、16 個の破損ファイルが含まれます。実際のパスワード変更は、Windows 11 バージョン 26H2 (ビルド 26300) が一時的なローカル アカウントのために書き込んだファイルで確認しています。変更前と変更後のマスターキー、CREDHIST、6 つの資格情報、2 つの資格情報を持つ Vault、Edge 159 と Brave 1.101 (Chromium 159) のキーです。impacket の `dpapi` モジュールと `secretsdump` でも、これらのシークレットはすべて同じ値に復号されます。[パーサーの検証](../resources/validation.md#dpapi) を参照してください。ラボのコンピューターの Edge と Brave はアプリバインド暗号化のキーを書き込まなかったため、フラグの処理は、テスト用に作った内容で確認しました。合成ファイルの中の内容と、ラボのコンピューターで Windows が書き込んだ 2 つの DPAPI の層の中の内容です。Chrome 自身が書き込んだキーは入手できませんでした。

## さらに詳しい情報 { #further-details }

- [LSA シークレット](lsa-secrets.md): コンピューターが `DPAPI_SYSTEM` を保持しているかどうかと、それが設定された時刻
- [SAM ローカル アカウント](sam.md) と [Active Directory のアカウント](ntds.md): SID に対応するアカウント
- [Web ブラウザ](browser.md): ブラウザの履歴、ダウンロード、Cookie
- [ネットワーク](networks.md): コンピューターが Wi-Fi ネットワークに接続した時刻
- [Microsoft: CryptProtectData](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata)
- [Microsoft: Data Protection API のトラブルシューティング方法](https://learn.microsoft.com/en-us/troubleshoot/windows-server/certificates-and-public-key-infrastructure-pki/troubleshoot-dpapi)
- [Microsoft: CREDENTIALW 構造体](https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw)
- [impacket の DPAPI モジュール](https://github.com/fortra/impacket/blob/master/impacket/dpapi.py)
