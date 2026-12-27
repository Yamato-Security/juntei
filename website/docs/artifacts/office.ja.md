# Microsoft Office (最近使用したファイル、信頼できるドキュメント、マクロ設定) { #microsoft-office-recent-files-trusted-documents-macro-settings }

## Office が記録する情報 { #what-office-records }

Microsoft Office は、ユーザーごとに `NTUSER.DAT` の中に、バージョンとアプリケーションごとに次の情報を保存します。

- **最近使用したファイルと場所:** アプリケーションが開いたドキュメントの一覧 `File MRU` と、ドキュメントを開いたフォルダーの一覧 `Place MRU` です。各項目には最後に開かれた日時が記録されます。Microsoft 365 は、サインインしたアカウントごとのリスト (`User MRU\<account>`) も保持します。
- **信頼できるドキュメント:** ユーザーがドキュメントで *編集を有効にする* または *コンテンツの有効化* をクリックすると、Office はそれを `TrustRecords` に記録します。記録されるのは、ドキュメントのパス、信頼された日時、マクロが有効にされたかどうかです。
- **マクロ設定:** `VBAWarnings` (どのマクロを実行するか)、`BlockContentExecutionFromInternet` (インターネットから取得したファイルのマクロをブロックするかどうか)、`AccessVBOM` (プログラムが VBA プロジェクトを変更できるかどうか)、および**信頼できる場所** (そこにあるドキュメントのマクロが確認なしで実行されるフォルダー)。グループ ポリシーでも、`Software\Policies` の下で同じ設定を行えます。

悪意のあるドキュメントは、通常、ユーザーにマクロを有効にしてもらう必要があります。マクロが有効にされた信頼レコードは、ドキュメント、ユーザー、日時を結び付けます。

<span class="evidence-strength">この証拠から判断できること:</span> ユーザーがこのアプリケーションでこの文書を開き、最後に開いたのがこの時刻です。また、この時刻に文書の編集やマクロを許可したことや、Office のマクロ実行設定がこの状態だったことを示します。

## 場所 { #location }

```text
C:\Users\<user>\NTUSER.DAT
Software\Microsoft\Office\<version>\<application>\File MRU                   Item 1, Item 2, …
Software\Microsoft\Office\<version>\<application>\Place MRU
Software\Microsoft\Office\<version>\<application>\User MRU\<account>\File MRU
Software\Microsoft\Office\<version>\<application>\Security\Trusted Documents\TrustRecords
Software\Microsoft\Office\<version>\<application>\Security                   VBAWarnings, …
Software\Microsoft\Office\<version>\<application>\Security\Trusted Locations\LocationN
Software\Policies\Microsoft\Office\<version>\<application>\Security          by policy
```

バージョン: `16.0` は Office 2016 以降 (2019、2021、2024、Microsoft 365)、`15.0` は Office 2013、`14.0` は Office 2010、`12.0` は Office 2007 です。

項目は `[F00000000][T01D86AF6D3C287B0][O00000000]*C:\Users\alice\report.docx` のような形式です。`T` は最後に開かれた日時 (16 進数の FILETIME) で、`*` の後にパスが続きます。信頼レコードは 24 バイトで、ドキュメントが信頼された FILETIME の後、最後の 4 バイトにフラグがあります。フラグは、マクロが有効にされた場合は `0x7FFFFFFF`、編集だけが有効にされた場合は `0x00000001` です。

## 分析時の注意点 { #analyst-cautions }

- **日時:** `LastOpenedUTC` は各項目自体の日時です。`TrustedAtUTC` は、ユーザーがドキュメントを信頼した日時、つまり *編集を有効にする* または *コンテンツの有効化* がクリックされた時点で、最後に開かれた日時より前のことがあります。
- **マクロが有効にされたことは、実行されたことを意味しません。** `MacrosEnabled` は、ユーザーがドキュメントのマクロを有効にしたことを示しますが、マクロが実行されたことや、マクロが何をしたかを証明するものではありません。プロセス作成、Prefetch、PowerShell のログ、ドキュメント自体と照合してください。
- **パスは Office が保存した形式のままです。** 信頼レコードでは、`%USERPROFILE%`、スラッシュ区切り、`file:///` 形式の URL、URL エンコード (`%20`) を使ったパスでドキュメントが示されることがあります。クラウド上のドキュメントの MRU 項目は URL です。
- **既定値と実際に有効なポリシー:** Office は既定の信頼できる場所 (`Templates`、`XLSTART`、`STARTUP` など) を作成します。場所の `Date` は役に立つ手がかりですが、誰が作成したかの証拠にはなりません。管理者、スクリプト、ポリシー、コピーされたレジストリ設定によって作られることもあります。`VBAWarnings` がないことだけでは、実際に有効なマクロ ポリシーは判断できません。Office のバージョン、インターネットから取得したファイルに付くマーク、その他の管理設定も影響します。[インターネットからのマクロのブロックについての Microsoft の説明](https://learn.microsoft.com/en-us/DeployOffice/security/internet-macros-blocked)を参照してください。
- **削除されたドキュメント:** リストはドキュメントが削除された後も残るため、存在しないファイルがここに表示されることがあります。リストは短く、Office の *Clear unpinned items* (固定されていない項目のクリア) やクリーンアップ ツールで消去されます。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-registry office <INPUT> [OPTIONS]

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
juntei parse-registry office -d evidence/ -o office.csv
juntei parse-registry office -f NTUSER.DAT -t jsonl | jq 'select(.MacrosEnabled == true)'
```

概要には、マクロが有効にされたドキュメント、マクロをより自由に実行させる設定 (`VBAWarnings` 1、`BlockContentExecutionFromInternet` 0、`AccessVBOM` 1、`AllowNetworkLocations` 1)、ユーザーが追加した、またはポリシーで設定された信頼できる場所、最近開かれたドキュメントが表示されます。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `Host`, `User`, `UserSID`, `SourcePath` | ホスト、プロファイルの所有者 (パスまたはシェル フォルダーから取得)、システムの `ProfileList` から取得した SID、ハイブ。 |
| `OfficeVersion`, `App` | バージョンのキー (`16.0`) とアプリケーション (`Word`、`Excel`、…)。 |
| `List` | `File MRU`、`Place MRU`、`TrustRecords`、`Security`、または `Trusted Locations`。 |
| `Account` | `User MRU` リストの Microsoft 365 アカウント。 |
| `Policy` | 設定または場所がポリシーで設定されたものかどうか。 |
| `MRU-Position`, `IsMostRecent` | リスト内での項目の位置 (`Item 1` が 0 で、最新)。 |
| `Path` | ドキュメントまたはフォルダー。信頼できるドキュメントの場合は保存されたままのパス、信頼できる場所の場合はその `Path`。 |
| `LastOpenedUTC` | 項目が最後に開かれた日時。 |
| `TrustedAtUTC`, `MacrosEnabled`, `TrustFlags` | ドキュメントが信頼された日時、マクロが有効にされたかどうか、レコードのフラグ。フラグが不明な場合、`MacrosEnabled` は空になり、診断メッセージが出力されます。 |
| `Setting`, `Value` | マクロ設定と、その値と意味 (`1 (all macros enabled)`)。信頼できる場所の場合は、そのキー (`Location3`) とその他の値 (`AllowSubFolders=1; Date=…; Description=…`)。 |
| `KeyPath`, `KeyLastWrittenUTC` | キーとその最終書き込み日時。 |
| `DataRaw` | デコードできない場合の、値のバイト列 (16 進数)。 |
| `TransactionLogStatus`, `LogsApplied` | レジストリ復旧の状況 (トランザクション ログの適用)。 |
| `Problems` | `*` がない項目、日時として読み取れない日時を持つ項目、24 バイトではない信頼レコード、`Path` のない場所、型の誤り。 |

## 調査戦略 { #investigation-strategy }

1. `MacrosEnabled` が true の行から始めます。どのドキュメントで、いつ、誰がマクロを有効にしたかを確認し、そのファイル (`$MFT`、USN ジャーナル、`Zone.Identifier`)、入手元 (ブラウザとメールの履歴)、その後に何が実行されたかを調べます。
2. マクロ設定と信頼できる場所を確認します。すべてのマクロの有効化、インターネットから取得したマクロをブロックしない設定、VBA プロジェクトへのアクセス許可、ユーザーが追加した場所 (`Downloads`、`Temp`、ネットワーク共有の中など) は、既定の保護を弱めます。
3. `LastOpenedUTC` をタイムラインに配置し、リムーバブル メディアやネットワーク上の場所も含めて、ドキュメントのパスを LNK ファイル、ジャンプ リスト、RecentDocs と照合します。

## さらに詳しい情報 { #further-details }

- [Microsoft: Microsoft 365 ファイルのマクロを有効または無効にする](https://support.microsoft.com/en-us/office/enable-or-disable-macros-in-microsoft-365-files-12b036fd-d140-4e74-b45e-16fed1a7e5c6)
- [Microsoft: 信頼できるドキュメント](https://support.microsoft.com/en-us/office/trusted-documents-cf872bd8-47ec-4c02-baa5-1fdba1a11b53)
- [Microsoft: 信頼できる場所の追加、削除、または変更](https://support.microsoft.com/en-us/office/add-remove-or-change-a-trusted-location-in-microsoft-office-7ee1cdc2-483e-4cbb-bcb3-4e7c67147fb4)
- [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser)
