# Capability Access Manager (CapabilityAccessManager.db) { #capability-access-manager-capabilityaccessmanagerdb }

## データベースの内容 { #what-the-databases-record }

Windows のプライバシー設定は、カメラ、マイク、位置情報などの機密性の高い機能をどのアプリが使えるかを決めます。Capability Access Manager サービス (`camsvc`) はこの設定を適用し、最近の Windows 11 のバージョンでは、すべての使用を SQLite データベースに記録します。

- **`CapabilityAccessManager.db`** は、機能の使用ごとに 1 行を保持します。パッケージ アプリによる使用 (`PackagedUsageHistory`。パッケージ ファミリ名を含みます) と、デスクトップ プログラムによる使用 (`NonPackagedUsageHistory`。パス、ファイルの説明、ファイルの SHA-1 を含みます) があり、ユーザーの SID と開始時刻、終了時刻も記録されます。また、すべてのユーザーに対して機能がオフのときにその機能を要求したプログラム (`NonPackagedGlobalPromptHistory`、`PackagedGlobalPromptHistory`) と、プログラムのパスごとに確認されたファイル ID とプログラム ID (`NonPackagedIdentityRelationship`) も保持します。そのほかの値はすべてルックアップ テーブル (`Capabilities`、`BinaryFullPaths`、`Users`、`AppNames` など) にあり、各行はその ID を保持します。
- **`CapabilityConsentStorage.db`** は、プライバシー設定を保持します。コンピューター全体のスイッチ (`SystemGlobal`)、各ユーザーのスイッチ (`UserGlobal`)、各ユーザーのデスクトップ アプリ用のスイッチ (`ClassicGlobal`)、各ユーザーのパッケージ アプリごとの設定 (`App`) です。

ラボ VM (Windows 11 ビルド 26300) では、Windows は使用が終了したときにだけ使用の行を書き込み、1 回の使用につき 1 行でした。位置情報を 2 回使ったプログラムには 2 行がありました。データベースをコピーした時点でまだ続いていた使用は含まれません。

<span class="evidence-strength">この証拠から判断できること:</span> このパスのプログラム、またはこのパッケージ アプリが、開始時刻から終了時刻までの間、そのユーザーの SID で機能を使用しました。行からは、プログラムがカメラ、マイク、位置情報を使って何をしたかも、誰がキーボードの前にいたかもわかりません。

### レジストリの ConsentStore キー { #the-registrys-consentstore-keys }

同じ設定は、レジストリの `Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\<capability>` の下にもあります。コンピューター全体の設定は `HKLM` にあり、ユーザーのスイッチは各ユーザーの `NTUSER.DAT` にあり、その下にデスクトップ アプリ用の `NonPackaged` サブキーと、パッケージ ファミリごとのサブキーがあります。その `Value` は `Allow`、`Deny`、`Prompt` で、データベースの 1、2、3 にあたります。データベースが導入される前、Windows はアプリごとに最後の使用だけをここに保持していました。パッケージ ファミリごと、またはデスクトップ プログラムのパスごと (`\` の代わりに `#`) のサブキーにある `LastUsedTimeStart` と `LastUsedTimeStop` の値に、FILETIME として保存されます。

`parse-sqlite capability-access` は `ConsentStore` キーを読み取りません。[`parse-registry read`](registry.md) で読み取ってください。

```bash
juntei parse-registry read -f NTUSER.DAT --key-regex 'CapabilityAccessManager\\ConsentStore' \
  --qword-as-filetime -o consentstore.csv
```

## 保存場所と収集 { #location-and-collection }

```text
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db-wal
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db-shm
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db-wal
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db-shm
```

1 組のデータベースに、コンピューターのすべてのユーザーの記録が入っています。データベースは SQLite のライトアヘッドログ (WAL) モードで使用され、サービスが開いたままにしています。ラボ VM では、テストのすべての行が `CapabilityAccessManager.db-wal` にしかなく、それがないとデータベース ファイルのテーブルは空でした。必ず `-wal` ファイルも収集してください。`-shm` ファイルはログのインデックスにすぎず、必要ありません。サービスがファイルを開いたままにしているため、ボリューム シャドウ コピーから、またはロックされたファイルを読み取れるコレクターでコピーしてください。ディレクトリ入力と `auto-parse` は、任意の深さにある両方のデータベースを、隣にあるファイルとともに読み取ります。1 つのデータベースには `-f` を使用してください。

## アナリストへの注意事項 { #analyst-cautions }

- 時刻は UTC の FILETIME です。`StartTime` は使用が始まった時刻、`StopTime` は終わった時刻で、`DurationSeconds` はその差です。終了が開始より前の場合もそのまま保持し、`Problems` に記載します。
- 行は使用が終了したときに書き込まれます。コンピューターを収集した時点でまだ記録中だったプログラムには、その使用の行がありません。異常終了したプログラムにも行がない場合があります。
- `AccessBlocked` が 1 の行は、設定によってブロックされた使用です。テストでは、このような行には終了時刻しかなく、継続時間もありません。
- サービスによる使用など、SYSTEM としての使用は、ラボ VM のデータベースでは `UserSid` が 0 です。そのため、そのレコードにはユーザーの SID がありません。Windows がサービス名を書き込んだ場合は、`ServiceName` に入ります。既知の SID は `User` に名前が入ります。ローカル アカウントやドメイン アカウントの SID は、データベースに名前が含まれていないため、名前に解決されません。
- `AppName` は、Windows がファイルから読み取ったプログラムのファイルの説明です。名前を変えたファイルや偽装したファイルでは、書き換えられている可能性があります。`SHA1` (`FileID` から取得) は、実行されたファイルを識別します。
- グローバル プロンプトの行は、すべてのユーザーに対して機能がオフのときに、プログラムがその機能を要求したことを示します。ラボ VM では、コンピューター全体で位置情報がオフのときに要求すると、`ShownTime` のない行が書き込まれました。プロンプトは表示されていません。
- デスクトップ アプリを拒否しても、プログラムの要求は止まりませんでした。ラボ VM では、要求によってプログラムの文字列がルックアップ テーブルに書き込まれただけで、使用の行もプロンプトの行もありませんでした。
- `Label`、`Context`、`AccessGUID`、`ProgramID` は、保存されているとおりに保持します。これらの意味は文書化されておらず、ラボ VM の使用ではすべて 0 でした。`ProgramID` は Amcache のプログラム ID と同じ形式です。
- 名前が `WithConsentID` と `ShowGlobalPrompts` で終わるテーブルは、ラボ VM では空でした。その値は、スコープや設定名を付けずに数値のまま保持します。
- `-wal` ファイルには、古いバージョンのページが残ります。そこや空き領域に残っている削除された行は、`Status` が `Deleted` の行として、信頼度と見つかった場所とともに復元されます。テーブルに現存する行の以前のバージョン (変更前の設定など) は書き出されません。テーブルが保持できない値を持つカービングしたレコード (テーブルの構造から再構築したもの) は除外し、データベースの問題として数えます。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-sqlite capability-access <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for CapabilityAccessManager.db and
                         CapabilityConsentStorage.db
  -f, --file <FILE>      File path to one of the databases (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite capability-access -d CapabilityAccessManager -o capability-access.csv
juntei parse-sqlite capability-access -f CapabilityAccessManager.db -t jsonl \
  | jq 'select(.RecordType == "Usage") | {StartTime, StopTime, Capability, BinaryPath, PackageFamilyName, UserSID}'
```

既定のファイル形式は CSV です。`-t csv`、`-t json`、`-t jsonl` を指定して `-o` を指定しない場合、レコードは標準出力に書き込まれます。どちらも指定しない場合は、概要だけが表示されます。既存の出力を上書きするには `-C` を追加してください。`-C` を指定しても、データベースやその `-wal` ファイル、`-shm` ファイルの上に出力が書き込まれることはありません。

Juntei は、SQLite を使わず、データベースを変更せずに読み取り、各 `-wal` ファイルのコミット済みのフレームを SQLite と同じように適用します。使用、プロンプト、ID の行ごと、および設定ごとに 1 つのレコードを書き込み、すべての ID をルックアップ テーブルの値に置き換えます。その後に、復元した削除済みの行を書き込みます。テーブルと列は名前で見つけるため、古いスキーマ (`Context` 列と `BinaryName` 列、`PackagedGlobalPromptHistory` テーブルと `BinaryNames` テーブルがないもの) も読み取れます。解釈しない列の値は `OtherColumns` に保持されます。

概要には、データベース数 (およびそのうち `-wal` ファイルを適用した数)、使用の数、機能ごとの使用の数、アプリとプログラムの数、ユーザーの SID の数、ブロックされた使用の数、使用時刻の範囲、プロンプトと ID の行数、設定の数、復元した削除済みの行数、コミットされていないログフレームまたは無効なログフレームの行数、問題の数が示されます。`-wal` ファイルがない、読み取れない、または破損しているデータベースは、その旨を報告したうえで、できる限り読み取ります。これらのデータベースのファイル名を持ちながら、そのデータベースではないファイルは、報告したうえでスキップします。ほかのファイルは引き続き読み取ります。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `SourceFile` | 読み取ったデータベース。入力ディレクトリからの相対パス、`-f` の場合はファイル名です。 |
| `RecordType` | `Usage` (機能の使用)、`GlobalPrompt` (すべてのユーザーに対して機能がオフのときの要求)、`Identity` (プログラムのパスのファイル ID とプログラム ID)、`Consent` (プライバシー設定)。 |
| `Table` | 行があるテーブル。 |
| `Status` | `Live` は現存する行、`Deleted` は復元した削除済みの行を示します。`Uncommitted` はコミットされていないトランザクション、`InvalidWAL` は無効なログフレームに由来する行です。後者の 2 種類も出力されますが、削除件数と `super-timeline` の対象からは除外されます。 |
| `StartTime`, `StopTime` | 使用が始まった時刻と終わった時刻 (UTC)。`LastUsedTimeStart` と `LastUsedTimeStop` から取得します。0 の場合は空です。 |
| `DurationSeconds` | `StopTime` から `StartTime` を引いた秒数。両方が設定され、終了が開始より前でない場合に入ります。 |
| `ShownTime` | プロンプトの行の `ShownTime` (UTC)。プロンプトが表示された時刻です。0 の場合 (プロンプトが表示されなかった場合) は空です。 |
| `LastObservedTime` | ID の行の `LastObservedTime` (UTC)。 |
| `Capability` | Windows での名前のとおりの機能: `webcam`、`microphone`、`location`、`humanPresence`、`systemAIModels` など。 |
| `AppType` | `Packaged` (パッケージ アプリ) または `NonPackaged` (デスクトップ プログラム)。 |
| `PackageFamilyName` | パッケージ アプリのパッケージ ファミリ名。 |
| `BinaryPath`, `BinaryName` | デスクトップ プログラムのフル パス。プロンプトの行では、プログラムのファイル名。 |
| `AppName` | アプリの名前。デスクトップ プログラムではファイルの説明、パッケージ アプリでは表示名です。 |
| `ServiceName` | 機能を使用したサービス。Windows が書き込んだ場合に入ります。 |
| `UserSID`, `User`, `UserSource` | 保存されているとおりのユーザーの SID。`User` は既知の SID にだけ名前を付け (`UserSource` は `WellKnownSID`)、それ以外の SID では空です。 |
| `AccessBlocked` | 設定によって使用がブロックされた場合は 1、そうでない場合は 0。 |
| `Scope`, `Setting`, `SettingValue` | 設定のスコープ (`System`、`User`、ユーザーのすべてのデスクトップ アプリを表す `DesktopApps`、1 つのパッケージ アプリを表す `App`)、設定の名前 (`Allow`、`Deny`、`Prompt`)、その番号。それ以外の番号には名前がありません。 |
| `ConsentID` | `WithConsentID` テーブルの行の同意 ID。 |
| `FileID`, `SHA1` | プログラム ファイルの ID (`0000` の後にファイルの SHA-1 が続くもの) と、その SHA-1。 |
| `ProgramID`, `AccessGUID`, `Label`, `Context` | 保存されているとおり。ID の列は 0 の場合は空です。 |
| `RowID` | テーブル内での行の ID。設定のテーブルには行 ID がありません。 |
| `OtherColumns` | 行のうち解釈されない列とその値。 |
| `Confidence`, `RecoveredFrom`, `LostColumns` | 復元された行について、テーブルとの対応付けの確かさ、レコードが見つかった場所 (ページ、オフセット、空き領域、または古い `-wal` フレーム)、値が失われた列。 |
| `Problems` | ルックアップ テーブルにない ID、時刻ではない時刻、開始より前の終了、破損。省略しないでください。 |

1980 年以降の FILETIME ではない時刻は、そのフィールドから除外され、`Problems` に記載されます。JSON と JSONL は、同じフィールドを同じ順序で、型付きの値で保持します。数値は数値のままで、ない値は `null` です。`OtherColumns` はオブジェクト、`LostColumns` はリストです。

## タイムラインでの扱い { #timeline-behavior }

`auto-parse` は、レコードを `ProcessExecution/CapabilityAccess.csv` (または `.json`/`.jsonl`) に保存し、統合された `-j` タイムラインに追加します。`super-timeline` は、使用の時刻ごとに 1 つのイベントを作成します。

| フィールド | イベント |
|---|---|
| `StartTime` | `Capability use started (<capability>)` |
| `StopTime` | `Capability use stopped (<capability>)` |

どちらも `recorded_activity` です。イベントのパスはプログラムのパスで、ない場合はパッケージ ファミリ名です。イベントのユーザーは既知の SID の名前で、ない場合は SID です。プロンプト、ID、設定のレコードは、解析済みの出力にだけ残ります。

## 調査の進め方 { #investigation-strategy }

1. `RecordType` を `Usage` で絞り込み、`StartTime` で並べ替えます。インシデントの期間中に、どのプログラムが、どのくらいの時間、どの SID でカメラ、マイク、位置情報を使用したかがわかります。
2. 通常とは異なるフォルダー (`Users\<name>\AppData`、`ProgramData`、`Temp`) にあるデスクトップ プログラムや、マイクやカメラを使用しているリモートアクセス ツールを探します。`SHA1` を Amcache や既知のファイルと照合します。
3. `Consent` レコードで収集時点の設定を確認し、`GlobalPrompt` レコードでアクセスがオフのときに要求したプログラムを確認します。
4. `Status` が `Deleted` の行を確認します。Windows がテーブルから削除した、以前の使用です。
5. [Prefetch](prefetch.md)、[BAM](bam.md)、[Amcache](amcache.md)、[SRUM](srum.md)、プロセス作成イベントで裏付けます。

## テストしたバージョン { #tested-versions }

- Windows 11 ビルド 26300 のラボ VM のデータベース (スキーマ バージョン 1538 と 257): PowerShell とテスト プログラムがユーザーとして、また SYSTEM として位置情報を使用したもの、位置情報がオフのときの要求、レジストリの `ConsentStore` キーと照合した 14 個の設定。行は VM のテーブル定義で再構築し、VM と同じようにすべて `-wal` ファイルに置いています。
- 合成データベース: すべてのテーブル、パッケージ アプリ、参照先が存在しない参照、ブロックされた使用、サービスによる使用、削除された行とコミットされていない行、古いスキーマ (1537)、破損したファイル、存在しないファイル、別の種類のファイル。
- dissect.target のテスト データベース (Edge とサウンド レコーダーの使用。ローカルで使用): 値はそのテストと一致します。

結果は、Python の `sqlite3` モジュールによる独立した読み取り結果と照合しています。[パーサーの検証](../resources/validation.md#capability-access-manager)を参照してください。

## 詳細情報 { #further-details }

- [Microsoft — Policy CSP: Privacy (機能ごとのアプリのアクセス設定)](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy)
- [SQLite — ライトアヘッドログ](https://www.sqlite.org/wal.html)
- [dissect.target — Capability Access Manager プラグイン](https://github.com/fox-it/dissect.target/blob/main/dissect/target/plugins/os/windows/cam.py)
