# MuiCache { #muicache }

## MuiCache とは { #what-muicache-is }

ユーザーがプログラムを起動すると、Windows はシェルに表示する名前をプログラムのバージョン リソースから読み取り (`FileDescription`。たとえば `cmd.exe` の場合は「Windows コマンド プロセッサ」)、ユーザーごとに `MuiCache` にキャッシュします。Windows 8 以降では、会社名 (`CompanyName`) もキャッシュします。キャッシュのキーはプログラムのフル パスです。

- **Windows 8 以降:** プログラムごとに 2 つの値 (`<path>.FriendlyAppName` と `<path>.ApplicationCompany`)。
- **Windows Vista と 7:** プログラムごとに 1 つの値 (`<path>`) があり、フレンドリ名を保持します。

MuiCache からは、ユーザーのシェル セッションでのプログラム実行の手がかりが得られます。リムーバブル ドライブ、ネットワーク共有、すでに存在しないフォルダーにあったプログラムも含まれ、ファイル自体が示した名前と会社名もわかります。

<span class="evidence-strength">この証拠から判断できること:</span> このシェル プロファイルに、ファイルのパス、説明、会社名がキャッシュされていました。他の実行アーティファクトと関連付けてください。このプロファイルは、プロセスの実行アカウントを特定するものではありません。MuiCache にプログラムごとの時刻や実行回数はありません。

## 場所 { #location }

```text
C:\Users\<user>\AppData\Local\Microsoft\Windows\UsrClass.dat     Windows Vista and later
Local Settings\Software\Microsoft\Windows\Shell\MuiCache
```

`LangID` (キャッシュされた文字列の言語) はプログラムではないため、除外します。`@<file>,-<number>` (`@shell32.dll,-22019`) という名前の値は、シェルが自身のメニューやファイルの種類のためにキャッシュしたリソース文字列で、プログラムではありません。これらは除外し、件数を概要に表示します。`NTUSER.DAT` には MuiCache はありません。

すべてのプロファイルの `UsrClass.dat` をトランザクション ログとともに収集し、ホスト名とユーザー名を得るために、システムの `SYSTEM` と `SOFTWARE` ハイブも収集してください。

## 分析時の注意点 { #analyst-cautions }

- **プロファイルの所有者がプロセスのアカウントとは限りません。** 別のアカウントで起動されたプログラムが、このユーザーのセッションにウィンドウを表示し、このユーザーのキャッシュにメタデータを残すことがあります。`User` と `UserSID` が示すのはハイブの所有者で、プロセスのセキュリティ コンテキストではありません。
- **プログラムごとの時刻はありません。** `KeyLastWrittenUTC` はキーの最終書き込み日時で、キー内のいずれかのプログラムに対する最新の変更を示します。特定のプログラムが実行された日時ではありません。時刻は Prefetch、BAM、UserAssist、イベント ログからわかります。
- **ユーザーが手動で起動したプログラムだけではありません。** `Open with` (「プログラムから開く」)、シェル拡張、インストーラーの子プロセスなど、シェル自身が読み込んだ DLL やプログラムも現れることがあります。例として `explorerframe.dll` や `shell32.dll` があります。
- **名前はファイルに由来します。** `FriendlyAppName` と `AppCompany` は、実行時にファイルのバージョン リソースに書かれていた内容です。マルウェアはどんな説明や会社名でも名乗れます。名前を変えたツールは元の説明を保持するので、そこから正体がわかることがあります (名前は `svchost.exe` なのに、フレンドリ名がリモート アクセス ツールのものになっているファイルなど)。
- **エントリはパスごとに 1 つです。** 同じプログラムをもう一度実行してもエントリは増えませんが、別のパスにあるコピーを実行するとエントリが増えます。ファイルが削除された後も、プログラムのエントリが残ることがあります。
- **1 つのパスに両方の形式がある場合。** 1 つのパスに両方の形式のフレンドリ名がある場合 (アップグレードされたプロファイル)、それぞれを別のレコードにするので、どちらの値も失われません。
- **破損した値。** 文字列でない値、有効な UTF-16 でない値、全体を読み取れない値は、バイト列 (`FriendlyAppNameRaw`、`AppCompanyRaw`) を保持し、`Problems` に報告します。無効な UTF-16 があると、表示されるテキストに置換文字が入ることもあります。元のバイト列は Raw の列で確認してください。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-registry muicache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find UsrClass.dat hives
  -f, --file <FILE>      Parse one UsrClass.dat
      --log1/--log2      Supply transaction logs explicitly
      --no-logs          Do not replay logs

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
```

```bash
juntei parse-registry muicache -d evidence/ -o muicache.csv
juntei parse-registry muicache -f UsrClass.dat -t jsonl \
  | jq 'select(.Path | test("\\\\(Users|ProgramData|Temp)\\\\"; "i"))'
```

概要には、Windows フォルダーと Program Files フォルダーの外 (ユーザー フォルダー、ほかのドライブ、ネットワーク共有) にあるプログラムとそのユーザー、除外したリソース文字列の数が表示されます。別の名前の Program Files フォルダー (他の言語の Windows で使われるもの) にあるプログラムも表示されます。相対パスや、環境変数のフォルダーの外に出るパスも表示されたままです。通常のドライブ パスは、`.` と `..` の要素を解決してから判定します。その際、調査担当者のファイル システムにはアクセスしません。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `Host`, `User`, `UserSID`, `SourcePath` | ホスト、プロファイル フォルダーの名前、ユーザーの SID (`UsrClass.dat` のルート キーの名前から取得。取得できない場合はシステムの `ProfileList` から取得)、ハイブ。 |
| `HiveType` | `UsrClass.dat`。 |
| `Path` | プログラムのパス: `.FriendlyAppName` または `.ApplicationCompany` を除いた値の名前。 |
| `FriendlyAppName` | プログラムの説明 (`<path>.FriendlyAppName` または `<path>`)。 |
| `AppCompany` | プログラムの会社名 (`<path>.ApplicationCompany`。Windows 8 以降)。 |
| `KeyPath`, `KeyLastWrittenUTC` | MuiCache キーと、その最終書き込み日時 (キー内のいずれかのプログラムに対する最新の変更)。 |
| `FriendlyAppNameRaw`, `AppCompanyRaw` | 値のバイト列 (16 進数)。正しくデコードできるテキストでない場合に出力します。 |
| `TransactionLogStatus`, `LogsApplied` | レジストリ復元のコンテキスト。ログがそのプログラムの値のいずれかを書き込んだ場合は `replayed`。 |
| `Problems` | 文字列でない値、有効な UTF-16 でない値、読み取れない値。 |

## 調査戦略 { #investigation-strategy }

1. ユーザーが書き込める場所 (`\Users\`、`Downloads`、`Temp`、`ProgramData`)、ほかのドライブ、ネットワーク共有にあるプログラムと、管理ツール、リモート アクセス ツール、アーカイブ ツールを確認します。
2. ファイル名をフレンドリ名や会社名と比べます。一致しない場合、名前を変えたツールや、別のファイルを装ったファイルが見つかることがあります。
3. Prefetch、BAM、UserAssist (実行日時)、Amcache と ShimCache (ファイルのハッシュと存在)、`$MFT` (ファイルがまだあるかどうか) と突き合わせます。
4. 削除された MuiCache の値は、`UsrClass.dat` に対して `parse-registry read --recover-deleted` を使って探します。

## さらに詳しい情報 { #further-details }

- [Microsoft: VERSIONINFO リソース](https://learn.microsoft.com/en-us/windows/win32/menurc/versioninfo-resource)
- [Cyber Triage: MuiCache の実験、GUI セッション、プロセス アカウントの制約](https://www.cybertriage.com/blog/muicache-2026-guide/)
- [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser)
