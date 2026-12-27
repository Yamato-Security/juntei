# アプリケーション履歴 { #application-history }

## ツールが残す痕跡 { #what-tools-leave-behind }

多くのサードパーティ ツールは、設定と履歴をユーザーの `NTUSER.DAT` に保存します。その中には、攻撃者が使うツールや、持ち出す前のデータをまとめるために使うツールがいくつもあります。Sysinternals ツール、アーカイバー、クラウド同期クライアント、リモート アクセス ツールです。Juntei は次のものを読み取ります。

| アプリケーション | `HKCU\Software` の下のキー | わかること |
|---|---|---|
| Sysinternals | `Sysinternals\<tool>` | ユーザーがライセンスに同意した (`EulaAccepted`) 各ツール: PsExec、ProcDump、Sysmon など |
| WinRAR | `WinRAR\ArcHistory`, `DialogEditHistory\ArcName`, `DialogEditHistory\ExtrPath` | 開いたアーカイブ。ダイアログに入力されたアーカイブ名と展開先フォルダー |
| 7-Zip | `7-Zip\Compression\ArcHistory`, `Extraction\PathHistory`, `FM\FolderHistory`, `FM\CopyHistory`, `FM\PanelPath0/1` | 作成したアーカイブ。展開先フォルダー。ファイル マネージャーで参照したフォルダーとコピー先のフォルダー |
| WinZip | `Nico Mak Computing\WinZip\filemenu`, `extract`, `mru\archives` | [ファイル] メニューに表示されるアーカイブ、展開先フォルダー、最近使ったアーカイブ |
| OneDrive | `Microsoft\OneDrive\Accounts\<account>` | 各アカウントのメール アドレス、ローカル フォルダー、名前。同期しているライブラリ (`ScopeIdToMountPointPathCache`) とフォルダー (`Tenants\<tenant>`) |
| Adobe Acrobat と Reader | `Adobe\{Acrobat Reader,Adobe Acrobat}\<version>\AVGeneral\cRecentFiles`, `cRecentFolders` | 最近開いた PDF ファイルとフォルダー (ファイル名、サイズ、日付を含む) |
| TeamViewer | `TeamViewer` (古いバージョンでは `Version<N>` も) | すべての値: アカウント名とユーザー名、ファイル転送の開始フォルダー (`<partner ID>?<local>|<remote>`) など |
| CCleaner | `Piriform\CCleaner` | すべての値: 何を消去する設定になっているか、`UpdateKey` など |

<span class="evidence-strength">この証拠から判断できること:</span> このユーザーがツールを実行した (またはライセンスに同意した)、ツールがこれらのアーカイブやフォルダーを開いた、作成した、または展開した、あるいはこのクラウド アカウントがこのユーザー用に設定されたと判断できます。ほとんどの履歴にはエントリごとの時刻がありません。日時がわかるのは最新のエントリだけで、リストのキーの最終書き込み日時がその日時になります。

## 保存場所 { #location }

```text
C:\Users\<user>\NTUSER.DAT
  Software\Sysinternals\<tool>                         EulaAccepted
  Software\WinRAR\ArcHistory                           0, 1, … (0 the most recent)
  Software\7-Zip\Compression                           ArcHistory (REG_BINARY UTF-16 list)
  Software\Microsoft\OneDrive\Accounts\<account>       UserEmail, UserFolder, …
  Software\Adobe\Acrobat Reader\<version>\AVGeneral\cRecentFiles\c1, c2, …
```

すべてのユーザーの `NTUSER.DAT` をトランザクション ログとともに収集してください。ユーザーの SID を得るために、システムの `SOFTWARE` も収集してください。

## 分析時の注意点 { #analyst-cautions }

- **Sysinternals の EULA への同意。** `FirstUsedUTC` は、キーの値が読み取り可能な `EulaAccepted` (値は `1`) だけの場合に、キーの最終書き込み日時から推定した初回使用日時です。EULA が拒否された場合や破損している場合は、この推定値はありません。レジストリの設定は事前に構成したり、コピーしたり、編集したりすることもできるため、実行とその日時はほかのアーティファクトで裏付けてください。設定をこのキーに保存するツール (Process Explorer、Autoruns など) は、後でキーを書き換えます。その場合、`FirstUsedUTC` は空になり、`KeyLastWrittenUTC` は最後に設定を変更した日時にすぎません。`-accepteula` を付けて実行したツールや、別のユーザーとして実行したツール (PsExec のリモート側は SYSTEM として実行されます) は、そのツールを実行したユーザーのキーに書き込みます。
- **時刻ではなく順序。** リストのエントリには順序があります (`MRU-Position` 0 が最新) が、日時がわかるのは最新のエントリだけで、リストのキーの最終書き込み日時がその日時です。それより古いエントリは、それ以前の不明な日時に使われたものです。
- **入力された名前。** WinRAR の `ArcName` は、アーカイブを作成するときに入力されたアーカイブ名で、多くの場合はフォルダーを含まないファイル名です。
- **Adobe のパス** は、Adobe が書き込んだ形のまま保持します (`/C/Users/alice/a.pdf` は `C:\Users\alice\a.pdf` のことです)。`sDate` (`Details` 内) は PDF の日付文字列で、書き込まれたまま保持します。
- **CCleaner の `UpdateKey`** はタイム ゾーンのない現地時刻で、書き込まれたまま保持します。
- **TeamViewer。** 接続ログはレジストリ値ではなく、ファイル (`Connections_incoming.txt`、`TeamViewer*_Logfile.log`) です。これらも収集してください。
- **履歴がない場合。** ユーザーやツールは、これらの履歴を消去できます (CCleaner 自体にもその機能があります)。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-registry app-history <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find NTUSER.DAT hives
  -f, --file <FILE>      Parse one NTUSER.DAT hive
      --log1/--log2      Supply transaction logs explicitly
      --no-logs          Do not replay logs

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
```

```bash
juntei parse-registry app-history -d evidence/ -o app-history.csv
juntei parse-registry app-history -f NTUSER.DAT -t jsonl \
  | jq 'select(.App == "Sysinternals" and .FirstUsed != null)'
```

概要には、Sysinternals の初回使用推定値 (新しいものから順に)、各リストで最後に使われたアーカイブとフォルダー、OneDrive アカウントが表示されます。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `Host`, `SourcePath` | ホストと `NTUSER.DAT`。 |
| `User`, `UserSID` | プロファイル フォルダーの名前と、システムの `ProfileList` から得たその SID。 |
| `App` | `Sysinternals`、`WinRAR`、`7-Zip`、`WinZip`、`OneDrive`、`Adobe Acrobat Reader`、`Adobe Acrobat`、`TeamViewer`、`CCleaner` のいずれか。 |
| `Item` | Sysinternals のツール、リスト (`ArcHistory`、`ExtrPath`、`FolderHistory`、`filemenu`、`cRecentFiles` など)、OneDrive アカウントまたはその同期フォルダーのキー、または値の名前。 |
| `MRU-Position` | リスト内でのエントリの位置。0 が最新です。 |
| `Path` | アーカイブ、フォルダー、またはドキュメント。 |
| `Value` | `EulaAccepted`、OneDrive アカウントのメール アドレスまたは同期しているライブラリの ID、TeamViewer または CCleaner の値。 |
| `FirstUsedUTC` | EULA への同意から推定した初回使用日時 (上記の注意点を参照)。 |
| `Details` | OneDrive アカウントの `DisplayName`、`UserCID`、`ConfiguredTenantId` など。Adobe のドキュメントの `Version`、`tFileName`、`uFileSize`、`uPageCount`、`sDate`。 |
| `KeyPath`, `KeyLastWrittenUTC`, `ValueName` | レコードの取得元と、そのキーが最後に変更された日時。 |
| `DataRaw` | デコードできない場合の値のバイト列 (16 進数)。 |
| `TransactionLogStatus`, `LogsApplied` | レジストリの復旧に関する情報。 |
| `Problems` | デコードまたは読み取りができなかったデータ。 |

## 調査戦略 { #investigation-strategy }

1. 一般のユーザーが実行しない Sysinternals ツール (PsExec、ProcDump、PsLoggedOn、SDelete) と、その EULA のタイムスタンプを探します。
2. インシデント前後のアーカイブ名と展開先フォルダーを確認します。たとえば、データがシステムから持ち出される前に `ProgramData`、`Temp`、ユーザーのフォルダーで作成されたアーカイブです。
3. 組織のものではない OneDrive アカウントや、TeamViewer のアカウント名とファイル転送フォルダーを確認します。
4. Prefetch、Amcache、BAM、UserAssist (ツールの実行)、`$MFT` と USN ジャーナル (アーカイブのファイル)、LNK ファイルとジャンプ リスト (開いたドキュメント)、イベント ログと関連付けます。

## さらに詳しい情報 { #further-details }

- [Microsoft: Sysinternals](https://learn.microsoft.com/en-us/sysinternals/)
- [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser)
