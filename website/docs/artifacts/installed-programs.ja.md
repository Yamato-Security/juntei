# インストールされているプログラム { #installed-programs }

## Windows が保持するもの { #what-windows-keeps }

Windows とインストーラーは、インストールされたソフトウェアをいくつかのレジストリの一覧に記録します。各一覧にはプログラム、製品、ディストリビューション、パッケージごとに 1 つのキーがあり、Juntei はキーごとに 1 件のレコードを出力します。

| ソース | ハイブとキー | 保持しているもの |
|---|---|---|
| `uninstall` | `SOFTWARE` と `NTUSER.DAT` の `…\CurrentVersion\Uninstall\*`、および `SOFTWARE\Wow6432Node\…` | 設定アプリと *プログラムと機能* に表示される内容: 名前、バージョン、発行元、インストール日、フォルダー、アンインストール コマンド、サイズ、非表示かどうか |
| `msi_product` | `SOFTWARE\Classes\Installer\Products\*`、`NTUSER.DAT` の `Software\Microsoft\Installer\Products\*` | Windows Installer の製品: 製品名とバージョン、パッケージのファイル名、インストール元のフォルダー |
| `app_path` | `SOFTWARE` と `NTUSER.DAT` の `…\CurrentVersion\App Paths\*` | Windows が名前だけで起動するプログラム (`Win+R`、`start tool`): プログラムのパスとそのフォルダー |
| `wsl` | `NTUSER.DAT` の `…\CurrentVersion\Lxss\{GUID}` | Windows Subsystem for Linux のディストリビューション: 名前、ファイルまたはディスクの場所、WSL 1 か 2 か |
| `package` | `SOFTWARE` の `…\Appx\AppxAllUserStore` | パッケージ アプリ (Store アプリ): 全ユーザー向けにプロビジョニングされたもの、Windows 標準のもの、ステージングされたもの、プロビジョニング解除されたもの、各ユーザーのもの |

<span class="evidence-strength">この証拠から判断できること:</span> このプログラム、製品、パッケージが、すべてのユーザー向けまたはこのユーザー向けに、システムにインストール (または登録) されました。インストール日はインストーラーが書き込んだ値で、キーの最終書き込み時刻はエントリが最後に変更された時刻です。

## 場所 { #location }

```text
C:\Windows\System32\config\SOFTWARE
  Microsoft\Windows\CurrentVersion\Uninstall\<name or {ProductCode}>
  Wow6432Node\Microsoft\Windows\CurrentVersion\Uninstall\<…>          32-bit programs
  Classes\Installer\Products\<packed product code>[\SourceList]
  Microsoft\Windows\CurrentVersion\App Paths\<program.exe>
  Microsoft\Windows\CurrentVersion\Appx\AppxAllUserStore\{Applications,InboxApplications,Staged,Deprovisioned,<SID>,EndOfLife\<SID>}\<package>
C:\Users\<user>\NTUSER.DAT
  Software\Microsoft\Windows\CurrentVersion\Uninstall\<…>
  Software\Microsoft\Installer\Products\<packed product code>
  Software\Microsoft\Windows\CurrentVersion\App Paths\<program.exe>
  Software\Microsoft\Windows\CurrentVersion\Lxss\{GUID}
```

`SOFTWARE`、すべての `NTUSER.DAT`、それらのトランザクション ログを収集します。`SYSTEM` からはホスト名が、`SOFTWARE` の `ProfileList` からは各ユーザーの SID がわかります。

## 分析時の注意点 { #analyst-cautions }

- **インストール日とキーの最終書き込み時刻。** `InstallDate` はインストーラーがローカル時刻で書き込む日付 (時刻なし) です。書き込まないインストーラーも、別の形式で書き込むインストーラーもあります (その場合は書かれたまま `InstallDateRaw` に保持します)。更新によって日付が変わらないままエントリが書き換えられることも、プログラムがほとんど変わらないまま日付だけが変わることもあります。`InstallDate` と `KeyLastWrittenUTC` を比較してください。
- **アンインストールされたソフトウェア。** 正常にアンインストールされたプログラムはキーも削除されます。削除された `Uninstall` キーには `parse-registry read --recover-deleted` を、残った痕跡には Amcache、Prefetch、`$MFT` を使用します。
- **ユーザーごとの登録。** `NTUSER.DAT` のエントリから、プロファイルに登録されたソフトウェアがわかります。ただし、この範囲だけでは、誰がインストーラーを実行したかや、管理者権限が使われたかどうかはわかりません。
- **非表示のエントリ。** `SystemComponent` が設定されたエントリは *プログラムと機能* に表示されません。`DisplayName` のないエントリ (更新プログラム、コンポーネント) も表示されません。Juntei はこれらもすべて出力します。
- **製品コード。** GUID 形式の名前の `Uninstall` キーは、`ProductCode` を使ってパック形式の `msi_product` キーと照合できます。GUID 形式の名前だけでは、Windows Installer がエントリを作成したことの証明にはなりません。
- **App Paths。** プログラムの場所を見つけるための登録情報であり、実行の記録ではありません。`Path` 値には複数の検索ディレクトリが入ることがあり、インストール ディレクトリとは限りません。
- **発行元。** インストーラーが書き込んだレジストリのメタデータであり、検証済みの署名情報ではありません。
- **アーキテクチャ。** `Wow6432Node` には、64 ビット Windows 上の 32 ビット プログラムが入ります (`Architecture` は `x86`、`WOW64` は `True`)。それ以外のエントリはシステム本来のアーキテクチャです (空欄)。パッケージのアーキテクチャはパッケージ自身のものです (`x64`、`neutral` など)。
- **WSL。** `Version` は、ディストリビューションの `Flags` から得た WSL のバージョンです (`0x8` は WSL 2 の仮想マシンで動作することを示します)。ディストリビューション自体の `Version` 値 (`Details` 内) はファイル システムのバージョンで、WSL 1 のディストリビューションでも 2 になります。`BasePath` には `ext4.vhdx` (WSL 2) または `rootfs` (WSL 1) があります。中身を調べるには、これを収集してください。
- **パッケージ。** `<SID>` の一覧は各ユーザーに登録されたパッケージで、ほとんどは Windows 標準のものです。`Deprovisioned` のパッケージは新規ユーザー向けに削除されたもの、`EndOfLife\<SID>` のパッケージはそのユーザー向けに削除されたものです。
- **破損した値。** 不正な数値、誤った値の型、無効な UTF-16 は `Problems` に報告し、`DataRaw` に保持します。値が存在してもデータが 0 バイトの場合は、空の 16 進文字列を保持します。省略可能な数値フィールドが正常な空文字列の場合は、値がないものとして扱います。パッケージのバージョンは 4 つの 10 進数の要素で構成され、各要素が符号なし 16 ビットの範囲内でなければなりません。`-t` でレコードを標準出力に出力する場合も、ハイブ単位の警告は標準エラー出力に出ます。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-registry installed-programs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find SOFTWARE and NTUSER.DAT hives
  -f, --file <FILE>      Parse one SOFTWARE or NTUSER.DAT hive
      --log1/--log2      Supply transaction logs explicitly
      --no-logs          Do not replay logs

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
```

```bash
juntei parse-registry installed-programs -d evidence/ -o installed.csv
juntei parse-registry installed-programs -d evidence/ -t jsonl \
  | jq 'select(.Scope == "user" and .Source != "package")'
```

概要には、最後にインストールされたプログラム (`InstallDate` 順)、ユーザーが自分用にインストールしたもの、WSL ディストリビューションが表示されます。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `Host`, `SourcePath`, `HiveType` | ホスト、ハイブ ファイル、および `SOFTWARE` または `NTUSER.DAT`。 |
| `User`, `UserSID` | ユーザー ハイブのユーザー (そのプロファイル フォルダーと `ProfileList` SID)、またはパッケージがリストされているユーザー。 |
| `Source`, `Scope` | リスト (`uninstall`、`msi_product`、`app_path`、`wsl`、`package`)、および `machine` または `user`。 |
| `Name`, `Version`, `Publisher` | `DisplayName`、`DisplayVersion`、`Publisher`。製品の `ProductName` と `Version`。App Path のプログラム ファイル名。ディストリビューションの名前と WSL のバージョン。パッケージの名前とバージョン。 |
| `InstallDate`, `InstallDateRaw` | `YYYYMMDD` 形式で書かれている場合は日付としての `InstallDate`。それ以外の形式は書かれたまま。 |
| `KeyLastWrittenUTC` | エントリのキーが最後に変更されたとき。 |
| `InstallLocation`, `InstallSource` | `InstallLocation` (App Path の `Path`、ディストリビューションの `BasePath`、パッケージの `Path`)。`InstallSource` (製品が最後に使用したインストール元フォルダー)。 |
| `Program` | App Path のプログラム。 |
| `UninstallCommand`, `QuietUninstallCommand` | `UninstallString`, `QuietUninstallString`. |
| `SizeKB`, `SystemComponent`, `WindowsInstaller` | `EstimatedSize` (KiB 単位)。非表示かどうか。Windows Installer がインストールしたかどうか。 |
| `ProductCode` | Windows Installer の製品コード (`{GUID}`)。 |
| `Architecture`, `WOW64` | `Wow6432Node` の下の `x86`、またはパッケージのアーキテクチャ。キーが `Wow6432Node` の下にあるかどうか。 |
| `Details` | そのほかの値: `DisplayIcon`、`ModifyPath`、`ParentKeyName`、`ReleaseType`、`Inno Setup: User` (Inno Setup のインストーラーを実行したアカウント)。製品の `PackageCode`、`PackageName`。ディストリビューションの `Flags`、`State`、`DefaultUid`、`Version`、`PackageFamilyName`、`Default`。パッケージの `List`、`ResourceId`、`PublisherId`。 |
| `KeyPath` | エントリのキー。 |
| `DataRaw` | 名前が示す内容と異なる値のバイト列 (16 進数)。 |
| `TransactionLogStatus`, `LogsApplied` | レジストリ復旧の状況。 |
| `Problems` | 読み取れなかった値、または名前が示すものと異なる値。 |

## 調査戦略 { #investigation-strategy }

1. インシデント前後の時間帯で `InstallDate` と `KeyLastWrittenUTC` を並べ替え、リモート アクセス ツール、トンネリングやファイル転送のクライアント、アーカイバー、スクリプト ランタイム、セキュリティ ツールを確認します。
2. `Scope` が `user` のレコードを確認します。管理者権限なしでインストールされたソフトウェアです。
3. `InstallLocation`、`InstallSource`、`UninstallCommand` に、ユーザーが書き込み可能なフォルダー (`Downloads`、`AppData`、`Temp`、`ProgramData`) が含まれていないか確認します。
4. WSL ディストリビューションを探し、その `BasePath` を収集します。
5. Amcache と Prefetch (インストーラーとプログラムの実行)、`$MFT` (インストール フォルダーの作成)、Application イベント ログ (MsiInstaller イベント) と関連付けます。

## さらに詳しい情報 { #further-details }

- [Microsoft: Uninstall レジストリ キー](https://learn.microsoft.com/en-us/windows/win32/msi/uninstall-registry-key)
- [Microsoft: アプリの登録 (App Paths)](https://learn.microsoft.com/en-us/windows/win32/shell/app-registration)
- [Microsoft: パッケージ ID の概要](https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/package-identity-overview)
- [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser)
