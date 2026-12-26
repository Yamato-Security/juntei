# BITS ジョブ { #bits-jobs }

## キューに記録される情報 { #what-the-queue-records }

バックグラウンド インテリジェント転送サービス (BITS) は、プログラムに代わってバックグラウンドでファイルをダウンロード、アップロードします。Windows Update、Microsoft Edge、Defender をはじめ多くのプログラムが BITS を使用しており、`bitsadmin` や PowerShell の `Start-BitsTransfer` も同様です。各転送は 1 つの**ジョブ**で、1 つ以上の**ファイル**を持ちます。BITS はキューを ESE データベース `qmgr.db` に保存します。ジョブごとに `Jobs` テーブルの 1 行、ファイルごとに `Files` テーブルの 1 行があり、それぞれ GUID とバイナリのレコードで構成されます。

ジョブには、名前、説明、種類 (ダウンロード、アップロード、アップロード応答)、状態、優先度、所有者の SID、ジョブを作成したプログラム、ジョブの完了時または失敗時に BITS が所有者として実行する通知コマンドライン (任意)、プロキシの設定、エラー、再試行の設定、そして 3 つの時刻 (ジョブの作成時刻、最終変更時刻、転送の完了時刻) が保存されます。ファイルには、URL、ローカル パス、一時ファイル名、サイズ、バイト範囲、転送元でのファイルの時刻が保存されます。

攻撃者は、ツールのダウンロードや、後でプログラムを再び実行するために BITS を使用します。通知コマンドラインはジョブが完了または失敗するたびに実行され、ジョブは何日も待機できます (MITRE ATT&CK [T1197](https://attack.mitre.org/techniques/T1197/))。

<span class="evidence-strength">この証拠から判断できること:</span> 所有者として実行されていたプログラムが作成時刻にそのファイルの転送をキューに入れ、BITS が最後に保存した時点でジョブは出力どおりの状態、サイズ、エラーだったと判断できます。現在のジョブにある通知コマンドラインは、ジョブの終了時に実行されます。通知プログラムがすでに実行されたかどうかは、キューには記録されません。

## 保存場所と収集 { #location-and-collection }

```text
C:\ProgramData\Microsoft\Network\Downloader\qmgr.db
C:\ProgramData\Microsoft\Network\Downloader\edb.log, edb00001.log, ..., edb.chk, edbres*.jrs
```

`Downloader` フォルダー全体を収集してください。BITS はデータベースを開いたままにしているため、稼働中のコンピューターからのコピーは通常ダーティな状態です。最新の変更は、隣にあるトランザクション ログ (`edb*.log`) とチェックポイント (`edb.chk`) にしか存在しません。`parse-ese bits` は、すべての `parse-ese` コマンドと同様に、これらをメモリ上で再生します。[ESE ログの再生](../commands/ese-recover.md) を参照してください。ディレクトリ入力と `auto-parse` はすべての `qmgr.db` を見つけ、ディスク イメージのステージングではログも一緒にコピーされます。

Windows Vista から 8.1 (および Server 2008 から 2012 R2) では、キューは別の形式の `qmgr0.dat` と `qmgr1.dat` に保存されていました。`parse-ese bits` はまだこれらを読み取りません。ディレクトリを検索した場合は、これらのファイルを読み取っていないものとして一覧表示し、処理を続けます。

## 分析時の注意点 { #analyst-cautions }

- **完了したジョブはキューから消えます。** ジョブを作成したプログラムがジョブを完了またはキャンセルすると、ジョブは削除されます。そのため、現在のジョブは、待機中、失敗中、中断中のジョブか、転送は済んだもののまだ確認されていないジョブです。ジョブの以前のバージョンや削除されたジョブのレコードは、データベース ファイル内に残っていることがあります。Juntei はこれらをカービングし、`Carved` レコードとして出力します。
- **状態は最後に保存された時点のものです。** BITS がジョブを書き込むのは、プロパティが変わるたびではなく、ジョブの状態が変わったときです。そのため、新しい説明は後で保存されるまで反映されていないことがあります。テストでは、一時的なエラーが発生しているジョブは `Queued` として保存されていたため、一時的なエラーの状態は一度も現れない可能性があります。
- **ほとんどのジョブは正当なものです。** Windows Update、Edge などのアップデーターは、毎日 BITS を使用しています。通知コマンドライン、`bitsadmin.exe` や `powershell.exe` が作成したジョブ、IP アドレスや見慣れないホストへの URL、ユーザー フォルダー、`Temp` フォルダー、`ProgramData` フォルダー内のローカル パスに注目してください。
- **所有者は SID で記録されます。** Juntei は、既知のアカウント (SYSTEM、LOCAL SERVICE、NETWORK SERVICE) の名前を `User` に出力します。その他の SID は、SAM、`ProfileList` キー、または Active Directory で調べてください。通知コマンドラインは所有者として実行されます。
- **作成者は最初のプログラムです。** `CreatorProgram` はジョブを作成したプログラムです。後でジョブを変更したプログラムは記録されません。
- **カービングしたレコードはジョブそのものではなく、1 つのバージョンです。** カービングしたジョブは、そのバージョンのフィールドと時刻を示し、その時点でのファイルの GUID を一覧表示します。Juntei が GUID を使ってカービングしたジョブとファイルを結び付けることはありません。`FileID` の値を手作業で照合し、同じ `JobID` の現在のジョブと比較してください。
- **空き領域には他のプログラムのレコードも残っています。** Edge の古い更新など、ジョブのないカービングしたファイル レコードはよく見られます。これらはファイルが転送されたことを示しますが、いつ転送されたかはわかりません。
- **カスタム ヘッダーは暗号化されています。** BITS は、ジョブのカスタム HTTP ヘッダーを DPAPI で保護します。`CustomHeaders` は、ジョブにカスタム ヘッダーがあるかどうかだけを示します。
- **転送元の時刻はサーバーの時刻です。** `SourceFileTime` は、ダウンロードの場合はサーバーがファイルについて返した時刻、アップロードの場合はローカル ファイルの最終書き込み時刻です。このコンピューター上の活動を示すものではありません。
- **時刻は UTC です。** すべての時刻は UTC の FILETIME です。
- **Windows 11 でテストしています。** レコードのレイアウトは文書化されていません。Windows 11 (ビルド 26300) で解明し、確認しました。別のバージョンでレイアウトが異なるフィールドがあると、そのレコードの読み取りはそこで止まります。その場合も読み取れた部分は残り、`Problems` に読み取りが止まった位置が示されます。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-ese bits <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find qmgr.db files
  -f, --file <FILE>      Parse one qmgr.db
      --no-log-replay    Read a dirty qmgr.db as it is

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-ese bits -d evidence/ -o bits.csv
juntei parse-ese bits -f qmgr.db -t jsonl | jq 'select(.NotifyCommandLine != null)'
juntei parse-ese bits -f qmgr.db -t jsonl | jq 'select(.Record == "Current") | {JobName, State, RemoteName, LocalName}'
```

既定の CSV 形式で保存するには `-o` を指定します。出力ファイルを指定せずに `-t json` または `-t jsonl` を指定すると、レコードが標準出力に書き込まれます。それ以外の場合、端末には現在のジョブとファイル、カービングで復元したジョブとファイル、現在のジョブの状態別・所有者別の集計、重複を除いた先頭 20 件の通知コマンドが表示されます。既存のレポートを上書きするには `-C` を指定します。入力データベースとそのトランザクションログ、ディレクトリ検索で見つかった旧形式のキューは保護されます。レコードを 1 件も読み取れなかった場合、既存のレポートはそのまま残ります。

Juntei は、各ジョブのファイルごとに 1 つのレコードを、ジョブのフィールドを繰り返して書き込みます。ファイルのないジョブは 1 つのレコードになります。最初に現在のジョブをテーブルの順に書き込み、そのファイルはジョブが列挙している順に並べます。続いて、カービングしたジョブをデータベース ファイル内に現れる順に、どのジョブにも含まれない現在のファイル、カービングしたファイルをデータベース ファイル内に現れる順に書き込みます。同じ内容のカービングしたレコードは 1 回だけ書き込まれ、現在のレコードのコピーは除外されます。破損があっても処理は止まりません。最後まで読み取れないレコードは読み取れた部分を残し、`Problems` に読み取りが止まった位置を示します。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `CreationTime` | ジョブが作成された時刻 (UTC、RFC 3339)。 |
| `ModificationTime` | ジョブが最後に変更された時刻 (UTC)。 |
| `TransferCompletionTime` | ジョブのすべてのファイルの転送が完了した時刻 (UTC)。完了するまでは空です。 |
| `JobName` | プログラムが設定した、ジョブの表示名。 |
| `Description` | ジョブの説明。 |
| `JobID` | ジョブの GUID。`bitsadmin` と同じ形式で表示します。 |
| `JobType` | `Download`、`Upload`、または `UploadReply`。 |
| `State` | `Queued`、`Connecting`、`Transferring`、`Suspended`、`Error`、`TransientError`、`Transferred`、`Acknowledged`、または `Cancelled`。 |
| `Priority` | `Foreground`、`High`、`Normal`、または `Low`。 |
| `OwnerSID` | ジョブの所有者の SID。 |
| `User` | 既知の SID の場合の、所有者の名前。 |
| `OwnerIntegrity` | BITS が所有者のトークンについて記録した整合性レベル。`Low`、`Medium`、`High`、`System` など、または 16 進数の RID です。 |
| `OwnerElevated` | 所有者のトークンが昇格されていたかどうか。 |
| `CreatorProgram` | ジョブを作成したプログラム。 |
| `NotifyCommandLine` | ジョブの完了時または失敗時に BITS が実行するコマンド。BITS はパラメーターの先頭にもう一度プログラムを保存していることが多く、その場合はパラメーターだけを、それ以外の場合はプログラムに続けてパラメーターを示します。 |
| `NotifyProgram`、`NotifyParameters` | 保存されているとおりの通知プログラムとそのパラメーター。 |
| `NotifyFlags` | ジョブが通知するタイミング。`JobTransferred`、`JobError`、`Disable`、`JobModification`、`FileTransferred`、`FileRangesTransferred`、または `None` です。 |
| `FileCount` | ジョブに含まれるファイルの数。 |
| `FileIndex` | ジョブのリストにおけるファイルの位置 (1 から数えます)。 |
| `FileID` | ファイルの GUID。カービングしたファイルの場合は、その周囲のデータベースの行がまだ残っているときだけ出力されます。 |
| `RemoteName` | リモート ファイルの URL または UNC パス (アップロードの場合は送信先)。 |
| `LocalName` | ローカル ファイル。 |
| `TempName` | BITS がダウンロード中に使用し、完了後に名前を変更する一時ファイル (`BIT*.tmp`)。 |
| `BytesTotal` | ファイルのサイズ。BITS がサイズを把握していない間は空です。 |
| `BytesTransferred` | 転送済みのバイト数。 |
| `Ranges` | ダウンロードするバイト範囲。`offset:length` の形式で示します (`eof` は末尾まで)。ファイル全体の場合は空です。 |
| `SourceFileTime` | ダウンロードの場合はリモート ファイルの、アップロードの場合はローカル ファイルの最終書き込み時刻 (UTC)。 |
| `VolumePath` | ローカル ファイルがあるボリューム。ボリューム GUID パスで示します。 |
| `ReplyFile` | アップロード応答ジョブの応答ファイル。 |
| `HttpMethod` | `GET`。アップロードの場合は `BITS_POST`。 |
| `ProxyUsage` | `Preconfig` (システムの設定)、`NoProxy`、`Override`、または `AutoDetect`。 |
| `ProxyList`、`ProxyBypassList` | `Override` の場合の、プロキシと、プロキシを経由しないホスト。 |
| `CustomHeaders` | ジョブにカスタム HTTP ヘッダーがあるかどうか (暗号化して保存されるため、内容は表示されません)。 |
| `ACL-Flags` | ファイルのセキュリティ記述子のうち、BITS がコピーする部分。`Owner`、`Group`、`Dacl`、`Sacl`、または `None` です。 |
| `ErrorCode` | ジョブの最後のエラー。`0x80072EE2` (タイムアウト) などの HRESULT です。 |
| `ErrorContext` | エラーが発生した場所。`LocalFile`、`RemoteFile`、`GeneralTransport`、`RemoteApplication` などです。 |
| `TransientErrorCount` | ジョブで発生した一時的なエラーの回数。 |
| `RetryDelay` | 一時的なエラーの後、BITS が再試行するまで待機する秒数。 |
| `NoProgressTimeout` | 進行がないまま経過すると、一時的なエラーがエラーに変わるまでの秒数。 |
| `MaxDownloadTime` | ジョブが転送に費やせる秒数。 |
| `TransferPolicy` | ジョブが転送に使用できるネットワークのコスト。16 進数の `BITS_COST_STATE` フラグで示します (`0x800000FF` は常に転送)。 |
| `Record` | `Jobs` または `Files` テーブルの行の場合は `Current`、ファイルのバイト列から見つかったレコードの場合は `Carved`。 |
| `Page` | 行またはカービングしたレコードがあるデータベースのページ。 |
| `Offset` | カービングしたレコードのファイル内での開始位置。 |
| `SourceFile` | データベース。入力ディレクトリからの相対パスです。 |
| `Problems` | 最後まで読み取れなかったレコード、GUID がそのレコードの GUID と異なる行、どのジョブにも含まれないファイル、または行がないジョブのファイル。省略しないでください。 |

JSON と JSONL は同じフィールドを保持します。サイズ、件数、秒数、`Page`、`Offset` は数値、`OwnerElevated` と `CustomHeaders` はブール値、`Ranges` はリストで、空の値は `null` です。

## タイムラインでの扱い { #timeline-behavior }

`auto-parse` は、レコードを `NetworkActivity/BitsJobs.csv` (または `.json`/`.jsonl`) に保存し、統合された `-j` タイムラインに追加します。`super-timeline` は、レコードごとに最大 3 つのイベントを作ります。ジョブの `CreationTime` (`BITS job created`)、`ModificationTime` (`BITS job last modified`)、`TransferCompletionTime` (`BITS job transfer completed`) の各イベントで、パスには URL が、ユーザーには所有者が入ります。`SourceFileTime` は詳細に残ります。カービングしたレコードはイベント ID にオフセットを含むため、そのイベントが現在のジョブのイベントと統合されることはありません。

## 調査戦略 { #investigation-strategy }

1. 概要にある通知コマンドライン (現在のものとカービングしたもの) を確認し、それらが実行するプログラムを特定します。
2. `bitsadmin.exe`、`powershell.exe` など、アップデーターではないプログラムが作成したジョブと、IP アドレスや見慣れないホストへの URL を絞り込みます。
3. ファイルの保存先 (`LocalName`、`TempName`) を `$MFT`、USN ジャーナル、Defender の履歴で確認し、まだ残っているファイルのハッシュを取得します。
4. カービングしたレコードを現在のジョブと比較します。削除されたジョブや、以前の URL、コマンドラインが見つかることがあります。
5. 時刻を `Microsoft-Windows-Bits-Client/Operational` イベント ログ (イベント 3、59、60: ジョブの作成、転送の開始、転送の停止) や、`bitsadmin.exe` のプロセス作成イベントと照合します。

## テストしたバージョン { #tested-versions }

テストには、検証用に作成した 16 個のジョブを含む実際の Windows 11 (ビルド 26300) のキューを使用しています。SYSTEM と NETWORK SERVICE のジョブ、アップロードとアップロード応答、通知コマンドライン、プロキシ経由で転送する複数のファイル、転送済み、失敗、中断のジョブ、ASCII 以外の文字を含む名前があり、空き領域にはジョブの以前のバージョンと古い Edge のダウンロードが残っています。同じジョブについて `Get-BitsTransfer` と `bitsadmin` が報告した内容と 568 個の値が一致し、独立した読み取りでも同じレコードが得られました。Windows 自身の ESE で作成した合成のダーティなキューは、Windows の復旧と同じように読み取られます。Mandiant の BitsParser は、そのレイアウトが対応している範囲で同じ値を読み取ります。Windows 10 のキューはテストしていません。[パーサーの検証](../resources/validation.md#bits-jobs) を参照してください。

## さらに詳しい情報 { #further-details }

- [CryptnetUrlCache](cryptnet-url-cache.md): CryptoAPI と `certutil` がダウンロードしたもの
- [Persistence Hunter](../commands/persistence-hunter.md): BITS の通知コマンドラインをカービングします
- [Microsoft: Background Intelligent Transfer Service](https://learn.microsoft.com/en-us/windows/win32/bits/background-intelligent-transfer-service-portal)
- [Microsoft: BG_JOB_STATE](https://learn.microsoft.com/en-us/windows/win32/api/bits/ne-bits-bg_job_state)
- [Microsoft: IBackgroundCopyJob2::SetNotifyCmdLine](https://learn.microsoft.com/en-us/windows/win32/api/bits1_5/nf-bits1_5-ibackgroundcopyjob2-setnotifycmdline)
- [Microsoft: bitsadmin](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/bitsadmin)
- [MITRE ATT&CK: BITS Jobs (T1197)](https://attack.mitre.org/techniques/T1197/)
- [BitsParser](https://github.com/fireeye/BitsParser)
