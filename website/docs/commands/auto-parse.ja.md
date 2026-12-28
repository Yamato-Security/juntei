# 収集データの自動解析 { #automatic-collection-parsing }

`auto-parse` は、複数のコンピューターから収集した Windows のトリアージ データを、分析しやすく整理されたディレクトリに変換する最も手軽な方法です。証拠のルートと新しい出力ディレクトリを指定すると、収集されたシステムを検出してそれぞれのコンピューター名を特定し、対応するすべての Juntei パーサーを並列に実行します。

```bash
juntei auto-parse -d <EVIDENCE> -o <OUTPUT>
```

既定の出力は CSV です。CSV の結果はそのままに、`jq` での処理や SIEM への取り込みに使う JSONL タイムラインを追加するには、次のようにします。

```bash
juntei auto-parse -d <EVIDENCE> -o <OUTPUT> -j <OUTPUT>/timeline.jsonl
```

!!! warning "出力先と証拠のディレクトリ ツリーは分けてください"
    Juntei は、`<EVIDENCE>` 内にある出力ディレクトリや、`<EVIDENCE>` を含む出力ディレクトリを受け付けません。これにより、生成したデータが証拠として再び検出されることを防ぎ、`--clobber` が元の収集データ内のファイルに触れることも防ぎます。

## VHDX ディスクイメージ { #vhdx-disk-images }

VHDX、E01、Ex01 内の NTFS で Windows Overlay Filter（WOF）による圧縮データがローカルにある場合、Juntei はチャンク単位で展開します（XPRESS4K、XPRESS8K、XPRESS16K、LZX）。展開後の内容を調べ、アプリ実行エイリアスとディレクトリのジャンクションはスキップします。読み取れないファイルは `ImageErrors` に記録します。OneDrive でダウンロード済みのファイルと OneDrive のフォルダーは、他のファイルやフォルダーと同じように読み取ります。シンボリックリンクとオンライン専用のファイルにはローカルのデータがないため、空のプレースホルダーになり、パーサーが読み取る場合にのみ `ImageErrors` に記録します。

`--vhdx` を指定すると、`auto-parse` は [ys-vhdx-parser](https://github.com/Yamato-Security/ys-vhdx-parser) を使用して
**Linux、macOS、Windows** で VHDX をネイティブに読み取ります。OS へのマウント、FUSE ドライバー、管理者権限は不要です。

```bash
# A directory of images, searched recursively
juntei auto-parse -d /cases/vhdx --vhdx -o parsed
# One image
juntei auto-parse -d host1.vhdx --vhdx -o parsed -j timeline.jsonl
```

`--image-layout auto` では、ルートに `Windows` があり収集データの目印がないボリュームをディスクとみなして、ディレクトリ インデックスを復元します。論理収集データ、特にボリュームのルート直下に展開したものには `--image-layout collection` を指定してください。この場合は収集時に書き出されたインデックスだけを読み取ります。ディスク自体のインデックスを明示的に復元するには `--image-layout disk` を指定します。ディスク自体のインデックスから得たソースは、末尾が `:$INDEX_ALLOCATION:$I30` になります。

Juntei は、イメージ内の NTFS ボリュームから解析に必要なファイルを専用の一時作業領域にコピーします。例えば、レジストリハイブ、NTFS メタデータ、データベース、IIS などの Web サーバーのログ、Windows ファイアウォールのログ、PowerShell のトランスクリプト、シェルの履歴、サムネイルキャッシュ、スケジュールされたタスクが対象です。ESE データベースの場合は、[ESE ログの再生](ese-recover.md)のために同じフォルダーのトランザクションログとチェックポイントもコピーします。その他の通常ファイルは、原則として元の更新日時を保持した空のファイルで表現します。`persistence-hunter` は、自動起動の設定が参照する実行ファイルなどの内容が必要になった時点で、イメージから直接読み取ります。

**出力結果に加えて、コピーするファイルを保存する一時ディスク容量が必要です。**
読み取りバッファーは固定サイズです。ホストのファイルシステムが対応している場合、ゼロ領域はスパース領域として書き込みます。
元のファイル名、ディレクトリ構造、ハードリンク、ファイル更新時刻を保持します。
LNK と Jump List のソース作成・更新・アクセス時刻、および PowerShell 履歴のソース更新時刻は、一時ファイルではなく元の NTFS メタデータのスナップショットから取得します。
一時ディレクトリは、パーサーエラーが報告された場合を含めて正常な終了処理で削除されますが、強制終了時には残る場合があります。
元のイメージは読み取り専用で開き、未反映の VHDX ログもメモリ上でのみ適用します。

コンピューターの検出、ホスト別の出力、CSV/JSON/JSONL、`-j` は通常の証拠ディレクトリと同じ解析処理を使用します。
`manifest.json` の `Image` は元のイメージを、`EvidenceRoot` はイメージ内の相対パスを示します。
読み取れないイメージ、ボリューム、ファイル、安全に表現できないファイル名は、`ImageErrors` と
`manifest.csv` の失敗行に記録します。読み取れる証拠の解析は継続し、不完全な入力があれば終了コードは 1 になります。
危険な名前や曖昧な名前は勝手に変更せず、エラーとして報告します。上記のディレクトリのインデックスを除き、代替データ ストリーム `Zone.Identifier` などの名前付き NTFS ストリームは抽出しません。
トリアージイメージ内に通常のファイルとして収集済みのアーティファクトは利用できます。

他のプログラムにファイルシステムを公開する [`mount` コマンド](mount.md) は、引き続き Linux の FUSE を必要とします。
`auto-parse --vhdx` はこのコマンドを使用しません。

ステージングは既定で出力先のファイルシステム上の専用ディレクトリを使用します。`--temp-dir` で別ディスク上の既存のディレクトリを指定できます。元のメタデータは出力側に別途保持するため、ステージング先が満杯でも、読み取れたファイルの解析を続行できます。コピーと結果の両方に必要な空き容量を確保してください。出力先自体が満杯の場合は結果を保存できません。Ctrl+C はパーサープロセスを停止し、専用作業領域を削除して終了コード 130 を返します。SIGKILL や電源断ではコピーが残る場合があります。イメージ検索では読み取れないサブディレクトリをスキップしますが、入力ルートが読めない場合はエラーです。

ステージング先は出力ディレクトリの外に指定してください。Linux と macOS では、SIGTERM と SIGHUP でもパーサープロセスを停止し、作業領域を削除します。

```bash
juntei auto-parse --vhdx -d evidence.vhdx -o parsed --temp-dir /large-disk/work
```

## E01 と Ex01 ディスクイメージ { #e01-and-ex01-disk-images }

`--e01` は、物理 EWF1（`.E01`）および EWF2（`.Ex01`）イメージを **Linux、macOS、Windows** でネイティブに読み取ります。FUSE、OS へのマウント、管理者権限は不要です。[ys-e01-parser](https://github.com/Yamato-Security/ys-e01-parser) と、上記と同じ NTFS 解析処理を使用します。

分割イメージは最初のセグメントを指定します。`.E02` などの関連ファイルを元の名前のまま同じディレクトリに置いてください。ディスク全体（MBR/GPT）と単一の NTFS ボリュームに対応します。両形式が混在するディレクトリには `--vhdx --e01` を使用します。

一時ディスク容量と元のメタデータに関する要件も同じです。E01 は通常ディスク全体を収録しており、すべてのイメージを解析開始前にステージングしますが、コピーするのはパーサーが読み取るファイルだけで、通常は使用容量のごく一部です。イメージは読み取り専用です。取得時の欠損や、開始時・読み取り中に見つかった破損は `ImageErrors` と `manifest.csv` に記録され、読み取れる結果を保持して終了コード 1 を返します。検査対象はアクセスしたデータであり、全チャンクやメディア全体のハッシュではありません。論理形式の `.L01`、`.Lx01` は拒否します。パスワード指定には対応しません。

別機能の `mount` コマンドには引き続き Linux FUSE が必要ですが、ネイティブ自動解析には不要です。

```bash
juntei auto-parse --e01 -d evidence -o parsed
juntei auto-parse --e01 -d disk.E01 -o parsed
juntei auto-parse --vhdx --e01 -d evidence -o parsed -j timeline.jsonl
```

VHDX と E01 イメージでは、Juntei は `SYSTEM\MountedDevices` の値を GPT のパーティション GUID または MBR のディスク署名と開始バイトオフセットと照合し、一意に特定できたボリュームにだけドライブ文字を割り当てます。Active Directory のデータベースとログが別々のボリュームにある場合も保存場所を特定できます。割り当てとその根拠は `manifest.json` の `ImageDriveMappings` で確認できます。

イメージが 1 つだけで、読み取れる NTFS ボリュームの 3 番目が D ドライブだと別の証跡から判明した場合は、表示されたバイトオフセットを確認してから `--map-drive D=Volume-3` を指定します。複数のドライブを指定するにはオプションを繰り返します。同じドライブ文字やボリュームは重複して指定できません。手動指定が優先されます。

```bash
juntei auto-parse --e01 -d disk.E01 --map-drive D=Volume-3 -o parsed
```

## 出力タイムゾーン { #output-time-zone }

解析したタイムスタンプは、分析用コンピューターのローカル タイムゾーンにかかわらず、既定で UTC で出力されます。UTC の時刻は、Windows イベント ログと同じ `2026-10-20T08:46:38.2001668Z` の形式です。ISO 8601 の日付と時刻の間に `T` を置き、末尾に UTC を表す `Z` を付けます。元の値にある小数部の桁はそのまま保持されます。`manifest.json` の `GeneratedUTC` もこの形式です。コンソールに表示される `Start time` と `End time` は、出力タイムゾーンにかかわらず、分析用コンピューターのローカル時刻 (`2026-11-04 09:15:02` など) です。

表示に使う固定オフセットは `-Z, --timezone` で指定します。

```bash
juntei auto-parse -d evidence/ -o parsed-jst/ --timezone "+09:00"
juntei auto-parse -d evidence/ -o parsed-offset/ -Z "-01:00"
juntei auto-parse -d evidence/ -o parsed-half-hour/ -Z "+02:30"
```

オフセットは、符号付きの 2 桁の `HH:MM` 形式で指定します (時は `00–23`、分は `00–59`)。`JST` などの名前、`+9` のような省略形、範囲外の値はエラーになり、正しい書式の例が表示されます。UTC で出力するには、オプションを省略するか `--timezone "+00:00"` を指定します。固定オフセットでは夏時間は考慮されません。

このオプションは、アーティファクトごとの CSV、JSON、JSONL の結果と、追加の `-j` JSONL エクスポートに含まれる解析済みのタイムスタンプに適用されます。たとえば、`2026-10-20T08:46:38.2001668Z` は `2026-10-20T17:46:38.2001668+09:00` になります。どちらも同じ時点を表します。

フィールド名は、`UTC` で終わる既存の名前も含めて変わりません。変換後の値には、選択したオフセットが明示されます。両方のマニフェストの `OutputTimeZone` には指定した表示オフセットが記録され、`GeneratedUTC` は引き続き UTC の実行メタデータです。パーサーごとのログには、各パーサーが本来出力する UTC の概要がそのまま残ります。

FILETIME やエポックの生の数値、レジストリ値の辞書、元のシステムのタイムゾーン設定、テキストのメタデータ、日付だけの値、オフセットが不明なローカル時刻は、そのまま残します。Juntei は、オフセットが不明なローカル時刻に `Z` を付けません。FAT 由来のシェル アイテムの時刻 (ShellBags/OpenSaveMRU と LNK/Jump List の `TargetItems` にある `Item*UTC`) には、オフセットが記録されていません。従来の UTC というラベルや表示上の `Z` は UTC であることを示すものではないため、オフセット オプションを指定してもこれらは変換しません。自由記述の概要を含む CSV 列は、記録されたテキストのまま残ります。JSON/JSONL では、ネストされた解析済みのタイムスタンプを構造化されたフィールドとして保持します。

UTC の場合は、パーサーの出力をそのまま使います。0 以外のオフセットを明示すると、各パーサー ワーカー内で書式を変換するストリーミング処理が 1 回加わります。変わるのは表示上の値だけで、証拠は変更されません。

オフセットを適用するとタイムスタンプが `0000–9999` 年の範囲外になる場合、その値は元の明示的なオフセットのまま残ります。小数部が 9 桁を超える値も、丸めずにそのまま残ります。このとき Juntei はパーサーの `*-logs.txt` ファイルに警告を記録し、ほかのタイムスタンプは変換します。CSV/JSON の形式が不正な場合や出力エラーが発生した場合は、引き続きタスクが失敗し、対象の元の結果ファイルは変更されません。

## 検出されるもの { #what-it-discovers }

Juntei は、`System32`、`Prefetch`、`AppCompat` のいずれかのディレクトリを含む `Windows` という名前のディレクトリを、大文字と小文字を区別せずに再帰的に検索します。後の 2 つも目印にしているため、Prefetch や Amcache だけを対象に収集したデータにも対応します。この条件により、`AppData\Roaming\Microsoft\Windows` のようなユーザー プロファイル内のディレクトリは除外されます。`C:\Windows.old\Windows` のように入れ子になった古いインストールは、別のコンピューターとして重複させず、外側の収集ボリュームに割り当てます。最大深さの既定値は 10 で、次のような一般的な Velociraptor のパスに対応できます。

```text
<EVIDENCE>/<collection>/uploads/auto/C%3A/Windows
```

収集データがこれより深い階層にある場合にだけ、上限を変更してください。

```bash
juntei auto-parse -d evidence -o parsed --max-depth 15
```

検出した各システムのコンピューター名は、次の優先順位で決まります。

1. 最も近い上位ディレクトリにある `client_info.json` の `hostname` (この値はマニフェストの `FQDN` にも残ります)。
2. 収集された `SYSTEM` レジストリ ハイブ内の `ComputerName`。
3. 名前として使える最も近い収集ディレクトリの名前。ドライブや Velociraptor の `uploads/auto` などの中間の階層は飛ばし、`_F.…` のような接尾辞は取り除きます。

名前は、ディレクトリ名として安全に使える形に変換します。名前が重複した場合は、出力ディレクトリと `Comp` の値の両方に番号の接尾辞を付けるため、JSON でも別々のシステムを区別できます。マニフェストには、検出したとおりのホスト名が別の `Hostname` フィールドに記録されます。

システムの一覧を表示した後、`auto-parse` は `Parser tasks` のすぐ上に `Timezone:` の行を 1 行表示します。この行には選択した出力タイムゾーンが表示され、既定では `UTC`、`--timezone "+09:00"` を指定した場合は `UTC+09:00` のようになります。ラベルは緑色で、値はほかの概要の値と同じく端末の既定の文字色で表示されます。`-K, --no-color` を指定すると、この行も色なしで表示されます。収集したシステム自体のタイムゾーン設定は、[システム情報](../artifacts/system-info.md)の結果で確認できます。

## 実行されるパーサー { #parsers-it-runs }

[**72 分類、計 295 種類のアーティファクト**](../overview/supported-evidence.md#individual-artifacts)

1 つのパーサーが失敗しても、ほかのパーサーは止まりません。`auto-parse` は、検出したすべてのコンピューターに対して次のジョブを実行します。各ジョブでは、手動で解析するときと同じ、ソースの種類ごとにまとめられたコマンド (`parse-ntfs mft`、`parse-registry amcache`、`parse-ese srum`、`parse-file prefetch` など) を使います。

- Amcache
- [グループポリシーのファイル](../artifacts/group-policy.md#files) (`parse-file group-policy`)
- [レジストリに残るグループポリシーの状態](../artifacts/group-policy.md#registry) (`parse-registry group-policy`)
- `$MFT`
- `$LogFile` の NTFS redo/undo レコード
- Prefetch のレコードと、別ファイルの Prefetch 実行タイムライン
- USN ジャーナル
- `$I30` ディレクトリ インデックス
- `$Boot` ブート セクターと `$Secure:$SDS` セキュリティ記述子
- SRUM
- ユーザーアクセスログ (UAL)
- [AD CS 証明機関データベース](../artifacts/certlog.md): CA が受け付けたすべての証明書要求と、その証明書、および要求者以外の ID が指定されている場合の注記
- [証明書失効リスト](../artifacts/certlog.md#crls)
- ドメイン コントローラーの `ntds.dit` を、SYSVOL とすべての収集済みコンピューターとあわせて使うグループ ポリシー分析
- ドメイン コントローラーの `ntds.dit` にある Active Directory のアカウント: ユーザー、コンピューター、グループ、管理されたサービス アカウント、信頼アカウントと、そのフラグ、委任、時刻、グループ メンバーシップ
- Windows タイムライン (`ActivitiesCache.db`): アクティビティ、アップロード待ちの操作、復元された削除済みの行
- [Capability Access Manager](../artifacts/capability-access.md) (`CapabilityAccessManager.db`、`CapabilityConsentStorage.db`): カメラ、マイク、位置情報などの機能の使用、アクセスがオフのときの要求、プライバシー設定
- [診断データ](../artifacts/event-transcript.md) (`EventTranscript.db`): 診断データ ビューアーのために Windows が保存したイベント
- Windows の通知 (`wpndatabase.db`): トースト、タイル、バッジ、raw 通知とそのテキスト、通知に登録されたアプリ、プッシュ チャネル、復元された削除済みの通知
- Web ブラウザの閲覧履歴、ダウンロード、Cookie、フォーム入力履歴 (Chromium 系および Firefox 系ブラウザ)
- Internet Explorer と従来の Edge の WebCache: 閲覧履歴、ダウンロード、Cookie、キャッシュ エントリ
- BITS ジョブ (`qmgr.db`): キューに入っている各ダウンロードとアップロードの URL、ローカル パス、所有者、状態、エラー、通知コマンドライン、およびデータベースからカービングした以前のレコード
- Windows Search のインデックス: インデックス化されたすべてのファイル、フォルダー、電子メール、Web ページと、そのメタデータおよび本文の抜粋 (`Windows.edb` と Windows 11 22H2 以降の SQLite データベースの両方から、1 つの表に出力)
- Outlook の PST、OST、MSG、OFT ファイル: フォルダー、アイテム、受信者、添付ファイル、連絡先、予定表アイテム、タスク
- LNK のショートカット
- Jump Lists
- [メモ帳のタブ](../artifacts/notepad-tabs.md): Windows 11 のメモ帳のタブ (ファイル、設定、未保存の編集を再現したテキスト) と、ウィンドウのタブの並び順
- ごみ箱: 削除された項目の元のパス、サイズ、削除日時、ユーザー
- [サムネイルキャッシュ](../artifacts/thumbcache.md): エクスプローラーがキャッシュした各サムネイルと、そのキャッシュ ID、画像の形式、サイズ、SHA-256 (画像は保存されません)
- スケジュールされたタスクのファイル (`Windows\System32\Tasks` と `Windows\Tasks\*.job`): 各タスクのアクション、アカウント、トリガー、設定、登録情報、`.job` ファイルの最後の実行
- RDP ビットマップキャッシュ: ユーザーが見たリモート画面のタイルと、キャッシュ ファイルごとのコラージュ画像
- AnyDesk、TeamViewer、Splashtop、RustDesk、Atera、ScreenConnect のログ: 接続、セッション要求、リモート ID とアドレス、認証、ファイル転送、コマンド、セッションの終了
- ShimCache
- Persistence Hunter (複数のソースにまたがる 131 の永続化チェック。許可/ブロック プロファイル付き)
- Defender の検出履歴: 隔離されなかった脅威を含む、すべての検出とその状態、ユーザー、プロセス、リソース
- Defender 隔離メタデータ
- 「開く」と「名前を付けて保存」ダイアログの履歴
- 回復可能な削除されたデータを含む、すべてのレジストリ キーと値
- サービス、RecentDocs、TaskCache、SAM アカウント、レジストリの自動起動の場所、UserAssist、BAM、インストールされたプログラム、MuiCache、ShellBags、および USB デバイス
- システム情報: 名前、Windows バージョン、タイムゾーン、最終シャットダウン、プロファイル、SID
- 監査ポリシー: システムがログに記録するように設定されているセキュリティ イベント
- ブート構成 (BCD および BCD-Template)
- ネットワーク プロファイル、インターフェイス、共有、ポート プロキシ、およびルート
- LSA シークレットの名前と時刻、および使用中のキャッシュされたドメイン ログオン (何も復号化されません)
- [DPAPI の資格情報とキー](../artifacts/dpapi.md): マスターキー、CREDHIST、資格情報マネージャーのファイル、Vault、Wi-Fi プロファイル、Chromium 系ブラウザのキー。コンピューター自身の `DPAPI_SYSTEM` で復号できるものも含みます (パスワードは受け付けず、シークレットは出力しません)
- [プログラム互換性アシスタントのログ](../artifacts/pca.md)
- [.NET CLR 使用状況ログ](../artifacts/clr-usage-logs.md)
- [WMI リポジトリ](../artifacts/wmi-repository.md)
- [PowerShell 履歴](../artifacts/powershell-history.md)、[PowerShell トランスクリプト](../artifacts/powershell-transcripts.md)、[Unix シェルと REPL の履歴](../artifacts/shell-history.md)
- [CryptnetUrlCache](../artifacts/cryptnet-url-cache.md)
- [Windows ファイアウォールのログ](../artifacts/firewall.md)
- [IIS W3C ログと HTTPERR ログ](execution.md#parse-file-iis)
- [Web アクセスログ](../artifacts/web-access-logs.md) (Apache、Nginx、Tomcat)
- [Defender の保護ログ](../artifacts/defender-logs.md)
- [アプリケーションの互換性](../artifacts/appcompat.md)、[FeatureUsage、RecentApps、タスクバーのピン留め](../artifacts/featureusage.md)、[アプリケーション履歴](../artifacts/app-history.md)
- [MRU リスト](../artifacts/mru.md)、[Microsoft Office](../artifacts/office.md)、[セキュリティ設定](../artifacts/security-settings.md)

Persistence Hunter の結果は、許可プロファイルに部分的に一致したものも含め、すべての重大度 (`--min-severity info`) を残します。`LOW` は調査が必要な分類です。署名のメタデータがないと、悪意のあるコマンドでもこの分類になることがあります。自動解析では、手動コマンドの既定のしきい値 (medium) でこれらのエントリを除外することはありません。

自動解析の各パーサー プロセス内では、Persistence Hunter はワーカーを 1 つだけ使います。これにより、子プロセスごとに CPU 数分のワーカー プールが作られて、`auto-parse -T <N>` で指定したプロセス数がさらに何倍にもなることを防ぎます。単独で実行する `persistence-hunter -T <N>` では、Persistence Hunter 自身のワーカー スレッド数を指定します。

CSV の `$MFT` 出力には、すべての時刻と短いファイル名が含まれます。レジストリの出力には、生データと `REG_QWORD` 値の FILETIME としての解釈が含まれます。SRUM の JSON・JSONL 出力には、値の状態を示すメタデータが含まれます。Defender のファイルや `$MFT` のレジデントストリームは、**自動では抽出されません**。

`--mft-slack` を指定すると、`$MFT` の出力には FILE レコードのスラックに残ったファイル名も、[`parse-ntfs mft -x`](../artifacts/mft.md) と同じ形で含まれます。CSV では `FromSlack` が付いた行、JSON・JSONL では `SlackFileNames` です。`--code-page` は LNK ファイル、Jump Lists、ShellBags、OpenSaveMRU に適用されます。

収集されなかったアーティファクトは通常の `skipped` タスクであり、失敗ではありません。

## 出力レイアウト { #output-layout }

結果はコンピューターごと、調査カテゴリごとに整理されます。カテゴリのディレクトリ名は、`Accounts` や `FileAndFolderOpening` のような PascalCase です。Amcache と Jump Lists のテーブルは、ファイル名に接頭辞を付けてカテゴリの直下に置かれます。コンピューターのディレクトリ名は、検出したときの表記のままです。既存の出力ディレクトリは新しい形式に移行されないため、以前の命名から切り替えるときは新しい出力ディレクトリを指定してください。各パーサーは、アーティファクトが収集されていなかった場合も含め、結果の隣に `<artifact>-logs.txt` ファイルを書き込みます。アーティファクトごとに列が異なるため、CSV ではテーブルを分けて出力します。

```text
<OUTPUT>/
├── manifest.json
├── manifest.csv
├── HOST1/
│   ├── Accounts/
│   │   ├── CertLog.csv
│   │   ├── CertLog-CRLs.csv
│   │   ├── CertLog-logs.txt
│   │   ├── DPAPI.csv
│   │   ├── DPAPI-logs.txt
│   │   ├── Registry-LsaSecrets.csv
│   │   ├── Registry-LsaSecrets-logs.txt
│   │   ├── Registry-SAM.csv
│   │   └── Registry-SAM-logs.txt
│   ├── Applications/
│   │   ├── Registry-AppHistory.csv
│   │   ├── Registry-AppHistory-logs.txt
│   │   ├── Registry-InstalledPrograms.csv
│   │   └── Registry-InstalledPrograms-logs.txt
│   ├── BrowserActivity/
│   │   ├── Browser-Cookies.csv
│   │   ├── Browser-Downloads.csv
│   │   ├── Browser-FormHistory.csv
│   │   ├── Browser-History.csv
│   │   ├── Browser-logs.txt
│   │   ├── WebCache-Containers.csv
│   │   ├── WebCache-Cookies.csv
│   │   ├── WebCache-Downloads.csv
│   │   ├── WebCache-Entries.csv
│   │   ├── WebCache-History.csv
│   │   └── WebCache-logs.txt
│   ├── Communication/
│   │   ├── Notifications.csv
│   │   ├── Notifications-logs.txt
│   │   ├── Outlook-Attachments.csv
│   │   ├── Outlook-Calendar.csv
│   │   ├── Outlook-Contacts.csv
│   │   ├── Outlook-Files.csv
│   │   ├── Outlook-Folders.csv
│   │   ├── Outlook-Items.csv
│   │   ├── Outlook-Recipients.csv
│   │   ├── Outlook-Tasks.csv
│   │   └── Outlook-logs.txt
│   ├── ExternalDevices/
│   │   ├── Registry-USB.csv
│   │   └── Registry-USB-logs.txt
│   ├── FileAndFolderOpening/
│   │   ├── JumpLists-AutomaticDestinations.csv
│   │   ├── JumpLists-CustomDestinations.csv
│   │   ├── JumpLists-logs.txt
│   │   ├── LNK.csv
│   │   ├── LNK-logs.txt
│   │   ├── NotepadTabs.csv
│   │   ├── NotepadTabs-logs.txt
│   │   ├── Registry-Office.csv
│   │   ├── Registry-Office-logs.txt
│   │   ├── Registry-MRU.csv
│   │   ├── Registry-MRU-logs.txt
│   │   ├── Registry-OpenSaveMRU.csv
│   │   ├── Registry-OpenSaveMRU-logs.txt
│   │   ├── Registry-RecentDocs.csv
│   │   ├── Registry-RecentDocs-logs.txt
│   │   ├── Registry-ShellBags.csv
│   │   └── Registry-ShellBags-logs.txt
│   ├── FileExistence/
│   │   ├── RecycleBin.csv
│   │   ├── RecycleBin-logs.txt
│   │   ├── Registry-Amcache-Devices.csv
│   │   ├── Registry-Amcache-Files.csv
│   │   ├── Registry-Amcache-Summary.csv
│   │   ├── Registry-Amcache-logs.txt
│   │   ├── Registry-ShimCache.csv
│   │   ├── Registry-ShimCache-logs.txt
│   │   ├── Thumbcache.csv
│   │   ├── Thumbcache-logs.txt
│   │   ├── WindowsSearch.csv
│   │   └── WindowsSearch-logs.txt
│   ├── FileSystem/
│   │   ├── Boot.csv
│   │   ├── Boot-logs.txt
│   │   ├── I30.csv
│   │   ├── I30-logs.txt
│   │   ├── LogFile.csv
│   │   ├── LogFile-logs.txt
│   │   ├── MFT.csv
│   │   ├── MFT-logs.txt
│   │   ├── SecureSDS.csv
│   │   ├── SecureSDS-logs.txt
│   │   ├── UsnJournal.csv
│   │   └── UsnJournal-logs.txt
│   ├── NetworkActivity/
│   │   ├── BitsJobs.csv
│   │   ├── BitsJobs-logs.txt
│   │   ├── CryptnetUrlCache.csv
│   │   ├── CryptnetUrlCache-logs.txt
│   │   ├── FirewallLogs.csv
│   │   ├── FirewallLogs-logs.txt
│   │   ├── IIS-Requests.csv  # when IIS logs are found
│   │   ├── IIS-SigmaAlerts.csv  # with --sigma or --sigma-rules
│   │   ├── IIS-logs.txt
│   │   ├── Registry-Networks.csv
│   │   ├── Registry-Networks-logs.txt
│   │   ├── SRUM-NetworkConnections.csv
│   │   ├── SRUM-NetworkUsages.csv
│   │   ├── SRUM-PushNotifications.csv
│   │   ├── WebAccessLogs-Requests.csv
│   │   ├── WebAccessLogs-SigmaAlerts.csv
│   │   └── WebAccessLogs-logs.txt
│   ├── LateralMovement/
│   │   ├── GPO-GPOs.csv  # and the other GPO-<Table>.csv tables, from a domain controller
│   │   ├── GPO-logs.txt
│   │   ├── NTDS.csv  # accounts, computers and groups, from a domain controller
│   │   ├── NTDS-logs.txt
│   │   ├── RdpCache/  # collages; also every tile with --extract-rdp-tiles
│   │   ├── RdpCache.csv
│   │   ├── RdpCache-logs.txt
│   │   ├── Registry-RemoteAccess.csv
│   │   ├── Registry-RemoteAccess-logs.txt
│   │   ├── RemoteAccessLogs.csv
│   │   ├── RemoteAccessLogs-logs.txt
│   │   ├── UAL-Clients.csv
│   │   ├── UAL-RoleAccess.csv
│   │   ├── UAL-SystemIdentity.csv
│   │   └── UAL-logs.txt
│   ├── Persistence/
│   │   ├── PersistenceHunter.csv
│   │   ├── PersistenceHunter-logs.txt
│   │   ├── Registry-BCD.csv
│   │   ├── Registry-BCD-logs.txt
│   │   ├── Registry-Persistence.csv
│   │   ├── Registry-Persistence-logs.txt
│   │   ├── Registry-Services.csv
│   │   ├── Registry-Services-logs.txt
│   │   ├── Registry-TaskCache.csv
│   │   ├── Registry-TaskCache-logs.txt
│   │   ├── ScheduledTasks.csv
│   │   ├── ScheduledTasks-logs.txt
│   │   ├── WMIRepository.csv
│   │   └── WMIRepository-logs.txt
│   ├── ProcessExecution/
│   │   ├── ActivitiesCache.csv
│   │   ├── ActivitiesCache-logs.txt
│   │   ├── CapabilityAccess.csv
│   │   ├── CapabilityAccess-logs.txt
│   │   ├── Registry-AppCompat.csv
│   │   ├── Registry-AppCompat-logs.txt
│   │   ├── Registry-FeatureUsage.csv
│   │   ├── Registry-FeatureUsage-logs.txt
│   │   ├── Registry-BAM.csv
│   │   ├── Registry-BAM-logs.txt
│   │   ├── Registry-MuiCache.csv
│   │   ├── Registry-MuiCache-logs.txt
│   │   ├── Prefetch.csv
│   │   ├── Prefetch-logs.txt
│   │   ├── PrefetchTimeline.csv
│   │   ├── PrefetchTimeline-logs.txt
│   │   ├── PCA.csv
│   │   ├── PCA-logs.txt
│   │   ├── CLRUsageLogs.csv
│   │   ├── CLRUsageLogs-logs.txt
│   │   ├── SRUM-AppResourceUseInfo.csv
│   │   ├── SRUM-AppTimelineProvider.csv
│   │   ├── Registry-UserAssist.csv
│   │   └── Registry-UserAssist-logs.txt
│   ├── Registry/
│   │   ├── Registry-Dump.csv
│   │   └── Registry-Dump-logs.txt
│   ├── SecurityProducts/
│   │   ├── Registry-SecuritySettings.csv
│   │   ├── Registry-SecuritySettings-logs.txt
│   │   ├── DefenderHistory.csv
│   │   ├── DefenderHistory-logs.txt
│   │   ├── DefenderLogs.csv
│   │   ├── DefenderLogs-logs.txt
│   │   ├── DefenderQuarantine.csv
│   │   ├── DefenderQuarantine-logs.txt
│   │   └── DefenderQuarantined/  # only with -x
│   ├── ShellHistory/
│   │   ├── PowerShellHistory.csv
│   │   ├── PowerShellHistory-logs.txt
│   │   ├── PowerShellTranscripts.csv
│   │   ├── PowerShellTranscripts-logs.txt
│   │   ├── ShellHistory.csv
│   │   └── ShellHistory-logs.txt
│   └── SystemInformation/
│       ├── EventTranscript.csv
│       ├── EventTranscript-logs.txt
│       ├── GroupPolicy.csv
│       ├── GroupPolicy-logs.txt
│       ├── Registry-AuditPolicy.csv
│       ├── Registry-AuditPolicy-logs.txt
│       ├── Registry-GroupPolicy.csv
│       ├── Registry-GroupPolicy-logs.txt
│       ├── Registry-SystemInfo.csv
│       ├── Registry-SystemInfo-logs.txt
│       ├── SRUM-IdentityMap.csv
│       ├── SRUM-VfuProvider.csv
│       └── SRUM-logs.txt
└── HOST2/
    └── …
```

| カテゴリ | アーティファクト |
|---|---|
| `Accounts` | SAM ローカル アカウント、LSA シークレットの名前と時刻、DPAPI のマスターキー、資格情報、Vault、Wi-Fi プロファイル、ブラウザのキー、AD CS の証明書要求 |
| `Applications` | アプリケーション履歴 (サードパーティ製ツールの痕跡) |
| `Applications` | インストールされているプログラム |
| `BrowserActivity` | Web ブラウザの閲覧履歴、ダウンロード、Cookie、フォーム入力履歴 (復元された削除済みエントリを含む)、Internet Explorer と従来の Edge の WebCache |
| `Communication` | Outlook の PST、OST、MSG、OFT ファイル: フォルダー、アイテム、受信者、添付ファイル、連絡先、予定表アイテム、タスク。Windows の通知 (`wpndatabase.db`) |
| `ExternalDevices` | USB デバイスとボリューム |
| `FileAndFolderOpening` | Jump Lists、LNK ショートカット、Microsoft Office、MRU リスト、メモ帳のタブ、「開く」と「名前を付けて保存」ダイアログ、RecentDocs、ShellBags |
| `FileExistence` | Amcache、ごみ箱、ShimCache、サムネイルキャッシュ、Windows Search のインデックス |
| `FileSystem` | `$Boot`、`$I30`、`$LogFile`、`$MFT`、`$Secure:$SDS`、USN ジャーナル |
| `NetworkActivity` | BITS ジョブ (キューに入っているダウンロードとアップロード)。CryptoAPI の URL キャッシュ (`certutil -urlcache` のダウンロード、CRL、OCSP 応答)。Windows ファイアウォールのログ (許可された接続と破棄されたパケット)。IIS のリクエストと、`--sigma` を指定した場合はその Sigma アラート。ネットワーク プロファイル、インターフェイス、共有、ポート プロキシ、およびルート。SRUM の接続、通信量、プッシュ通知。Apache、Nginx、Tomcat のアクセスログとその Sigma アラート |
| `LateralMovement` | ユーザーがリモート デスクトップ、PuTTY、WinSCP で外部に接続した記録、マップされたドライブと共有。AnyDesk、TeamViewer、Splashtop、RustDesk、Atera、ScreenConnect のログ。RDP ビットマップキャッシュ (リモート画面のタイル)。ユーザーアクセスログ (サーバーの役割のクライアント)。ドメイン コントローラーの `ntds.dit` と SYSVOL から得たグループ ポリシー。`ntds.dit` から得た Active Directory のアカウント、コンピューター、グループ |
| `Persistence` | Persistence Hunter の検出結果、ブート構成 (BCD)、レジストリ自動起動、サービス、TaskCache、スケジュールされたタスクのファイル (`Windows\System32\Tasks` と `Windows\Tasks\*.job`)、WMI リポジトリ |
| `ProcessExecution` | アプリケーションの互換性、BAM および DAM、Capability Access Manager (カメラ、マイク、位置情報の使用)、.NET CLR 使用状況ログ、FeatureUsage とピン、MuiCache、Prefetch、Prefetch タイムライン、SRUM アプリケーション/CPU アクティビティ、UserAssist、Windows タイムライン (`ActivitiesCache.db`) |
| `Registry` | ハイブ全般のキーと値 (復元したレコードを含む) |
| `SecurityProducts` | Defender の検出履歴。Defender の隔離メタデータと、指定した場合に抽出した内容。セキュリティ設定 (Defender、UAC、資格情報の保護、RDP、ファイアウォール、ログ) |
| `ShellHistory` | PowerShell PSReadLine のコマンド履歴。ファイル更新時刻はメタデータであり、コマンド実行時刻はありません。Unix シェル (Git Bash と WSL) と、Python と Node.js のプロンプトの履歴 |
| `SystemInformation` | 名前、Windows バージョン、タイムゾーン、最終シャットダウン、プロファイル、SID、監査ポリシー。診断データ (`EventTranscript.db`)。SRUM のエネルギー/容量、ID マップ、未知のプロバイダー |

カテゴリは調査を整理するためのもので、特定の行為の証拠ではありません。たとえば、Amcache や ShimCache のエントリだけでは実行を立証できません。SRUM が記録するのはリソースの使用状況です。プログラムが実行されたと結論づける前に、各アーティファクトのガイドを参照してください。

CSV、JSON、JSONL のいずれでも同じカテゴリを使います。パーサー ジョブごとに 1 つ作られる `<artifact>-logs.txt` ファイルには、実行したコマンドそのものとメッセージが記録されます。たとえば、`HOST1/FileSystem/MFT-logs.txt` や `HOST1/ProcessExecution/Prefetch-logs.txt` です。JSON と JSONL でもログのファイル名は同じです。Amcache と Jump Lists は、接頭辞付きのテーブルの隣に、それぞれ共有のログを 1 つ置きます。SRUM のプロバイダー テーブルは `NetworkActivity`、`ProcessExecution`、`SystemInformation` の直下に置かれ、ログは共有の `SystemInformation/SRUM-logs.txt` ファイルに記録されます。`logs/` サブディレクトリは作成されません。

既定の CSV ファイル名は、`Registry-SAM.csv`、`LNK.csv`、`RecycleBin.csv`、`RdpCache.csv`、`Registry-RecentDocs.csv`、`Registry-ShimCache.csv`、`LogFile.csv`、`I30.csv`、`MFT.csv`、`UsnJournal.csv`、`Boot.csv`、`SecureSDS.csv`、`Registry-Networks.csv`、`Registry-Persistence.csv`、`Registry-Services.csv`、`Registry-TaskCache.csv`、`Registry-BCD.csv`、`PersistenceHunter.csv`、`PCA.csv`、`CLRUsageLogs.csv`、`BitsJobs.csv`、`CryptnetUrlCache.csv`、`FirewallLogs.csv`、`NotepadTabs.csv`、`WebAccessLogs-Requests.csv`、`WebAccessLogs-SigmaAlerts.csv`、`NTDS.csv`、`PowerShellHistory.csv`、`PowerShellTranscripts.csv`、`ShellHistory.csv`、`ScheduledTasks.csv`、`WMIRepository.csv`、`Registry-LsaSecrets.csv`、`DPAPI.csv`、`GroupPolicy.csv`、`Registry-GroupPolicy.csv`、`PrefetchTimeline.csv`、`Prefetch.csv`、`Registry-UserAssist.csv`、`Registry-AppCompat.csv`、`Registry-Office.csv`、`Registry-FeatureUsage.csv`、`Registry-AppHistory.csv`、`Registry-MRU.csv`、`Registry-SystemInfo.csv`、`Registry-RemoteAccess.csv`、`RemoteAccessLogs.csv`、`Registry-OpenSaveMRU.csv`、`Registry-InstalledPrograms.csv`、`Registry-BAM.csv`、`Registry-MuiCache.csv`、`Registry-ShellBags.csv`、`Registry-USB.csv`、`Registry-SecuritySettings.csv`、`Registry-AuditPolicy.csv`、`Registry-Dump.csv`、`DefenderHistory.csv`、`DefenderLogs.csv`、`DefenderQuarantine.csv`、`Thumbcache.csv`、`WindowsSearch.csv`、`ActivitiesCache.csv`、`Notifications.csv`、`CapabilityAccess.csv`、`EventTranscript.csv` です。レジストリから得たテーブルには、`Registry-ShimCache.csv`、`Registry-UserAssist.csv`、`Registry-BAM.csv`、`Registry-SystemInfo.csv` のように `Registry-` 接頭辞が付きます。ハイブ全般のキーと値は `Registry-Dump.csv` にあります。Amcache のテーブルは `FileExistence/Registry-Amcache-Devices.csv`、`Registry-Amcache-Files.csv`、`Registry-Amcache-Summary.csv` です。Jump Lists は `FileAndFolderOpening/JumpLists-AutomaticDestinations.csv` と `JumpLists-CustomDestinations.csv` を使います。Amcache や Jump Lists のサブディレクトリはありません。SRUM のテーブルは、`SRUM-` で始まるファイル名でカテゴリの直下に置かれます (例: `NetworkActivity/SRUM-NetworkConnections.csv`)。IIS のリクエストは `NetworkActivity/IIS-Requests.csv` にあり、`IIS-logs.txt` も作成されます。`--sigma` または `--sigma-rules` を指定した場合、ルールに一致した結果は `IIS-SigmaAlerts.csv` に保存されます。[IIS W3C ログと HTTPERR ログ](execution.md#parse-file-iis) を参照してください。ユーザーアクセスログのテーブルは `LateralMovement` にあり、`UAL-Clients.csv` や `UAL-SystemIdentity.csv` のようにテーブルごとに 1 つのファイルとなり、`UAL-logs.txt` も作成されます。[ユーザーアクセスログ (UAL)](../artifacts/ual.md#automatic-parsing) を参照してください。グループ ポリシーのテーブルは `LateralMovement` にあり、`GPO-GPOs.csv` や `GPO-Affected.csv` のようにテーブルごとに 1 つのファイルとなり、`GPO-logs.txt` も作成されます。[グループ ポリシー分析](gpo-analysis.md#in-auto-parse-and-super-timeline) を参照してください。RDP ビットマップキャッシュのレコードは `LateralMovement/RdpCache.csv` にあり、各キャッシュ ファイルのコラージュは `LateralMovement/RdpCache/<user>/<cache file>/` にあります。`--extract-rdp-tiles` を指定した場合は、すべてのタイルがその横に保存されます。[RDP ビットマップキャッシュ](../artifacts/rdp-cache.md#automatic-parsing) を参照してください。Web ブラウザのテーブルは `BrowserActivity` にあり、`Browser-History.csv`、`Browser-Downloads.csv`、`Browser-Cookies.csv`、`Browser-FormHistory.csv` と `Browser-logs.txt` が作成されます。[Web ブラウザ](../artifacts/browser.md#automatic-parsing) を参照してください。Internet Explorer と従来の Edge の WebCache のテーブルも同じ場所にあり、`WebCache-History.csv`、`WebCache-Downloads.csv`、`WebCache-Cookies.csv`、`WebCache-Entries.csv`、`WebCache-Containers.csv` と `WebCache-logs.txt` が作成されます。[Internet Explorer と従来の Edge](../artifacts/webcache.md#automatic-parsing) を参照してください。Outlook のテーブルは `Communication` にあり、`Outlook-Files.csv`、`Outlook-Folders.csv`、`Outlook-Items.csv`、`Outlook-Recipients.csv`、`Outlook-Attachments.csv`、`Outlook-Contacts.csv`、`Outlook-Calendar.csv`、`Outlook-Tasks.csv` と `Outlook-logs.txt` が作成されます。[Outlook](../artifacts/outlook.md#automatic-parsing) を参照してください。Windows の通知は `Communication/Notifications.csv` にあり、`Notifications-logs.txt` も作成されます。[Windows の通知](../artifacts/notifications.md#timeline-behavior) を参照してください。Active Directory のアカウントは、グループ ポリシーのテーブルと同じ場所の `LateralMovement/NTDS.csv` にあり、`NTDS-logs.txt` も作成されます。[Active Directory のアカウント](../artifacts/ntds.md#automatic-parsing) を参照してください。DPAPI のレコードは `Accounts/DPAPI.csv` にあり、`DPAPI-logs.txt` も作成されます。レコードに含まれるのはメタデータと、コンピューター自身の `DPAPI_SYSTEM` で復号できるものだけで、シークレットは長さだけが記録されます。[DPAPI の資格情報とキー](../artifacts/dpapi.md#automatic-parsing) を参照してください。SRUM の各テーブルの配置先は、[SRUM の配置先の一覧](../artifacts/srum.md#categorized-auto-parse-output)を参照してください。

ログのファイル名は、`Registry-SAM-logs.txt`、`PrefetchTimeline-logs.txt`、`Registry-UserAssist-logs.txt` のように、大文字で始まるアーティファクト名に合わせています。JSON/JSONL ファイルも、拡張子を除いて同じ名前を使います (例: `MFT.jsonl`)。クエリで使うレコードの `Artifact` 識別子は `mft` です。複数のテーブルを出力するものでは、テーブルの隣に `Registry-Amcache-logs.txt` または `JumpLists-logs.txt` があります。共有の SRUM ログは `SystemInformation` にあります。


`manifest.json` には、検出した元の `Hostname`、出力とレコードで使う一意の `Comp` 識別子、ホスト名の取得元、証拠のパス、アーティファクトの `Category`、コマンドライン、所要時間、終了コード、結果のパス、ログのパス、指定した JSONL タイムラインとそのエクスポート エラー、Defender の抽出を指定したかどうか、各タスクが成功・一部成功・スキップ・失敗のどれだったかが記録されます。ダーティな ESE データベースを読み取ったタスクは、それらを `EseLogReplay` に列挙し、再生したトランザクションログ、または再生しなかった理由を示します。

auto-parse は絶対パスを一切書き込まないため、分析システム上で証拠、結果、Juntei がどこにあるかを明かさずに結果を共有できます。

- 証拠のパスは、証拠ディレクトリからの相対パスです。ターミナルには各コンピューターが証拠内のディレクトリとともに表示され (`HOST1: ./HOST1_F`)、パーサーは証拠ディレクトリで実行されて、このような相対パスを受け取ります。結果のソース パス列 (`SourceFile`、`SourcePath`、…)、ログ、マニフェストの `EvidenceRoot` と `WindowsDirectories` は、各ファイルが証拠内のどこにあるかを示します (`./HOST1_F/C/Windows/Prefetch/CMD.EXE-6D6290C5.pf`)。
- マニフェストとログに記録される結果のパス (`Output`、`OutputFiles`、`Log`、`JSON-Timeline`、`Command` 内の出力パス) と Defender の `ExtractedFile` は、出力ディレクトリからの相対パスです (`./HOST1/ProcessExecution/Prefetch.csv`、出力ディレクトリと同じ階層に置いたタイムラインなら `../siem.jsonl`)。`Command` はプログラム名 (`juntei`) で始まり、その中の証拠のパスは証拠ディレクトリからの、出力パスは出力ディレクトリからの相対パスです。
- `EvidenceDirectory` と `OutputDirectory` は、それぞれのディレクトリの名前です。`ManifestVersion` 2 は、結果のパスを出力ディレクトリからの相対パスで記録したマニフェストであることを示します。それより前のマニフェストには `ManifestVersion` がなく、結果のパスは `-o` に指定したとおりに記録されています。`-C` で再実行すると、どちらの形式も読み取れます。
- ターミナルには、出力パスやタイムラインのパスが相対パスで指定された場合はそのまま表示され、絶対パスで指定された場合は現在のディレクトリからの相対パスで表示されます (`../results/`)。

ターミナルには、並列プロセス数の次に、検出した Windows システムのファイルの合計サイズが表示されます (`Total filesize: 26.1 MiB`)。

進行状況のメッセージには、処理中のコンピューターとアーティファクトに続いて、おおよその入力サイズが表示されます (例: `HOST1 / prefetch (~2.0 MiB)`)。複数のファイルをまとめて処理するタスクでは合計サイズを、MFT、LogFile、USN ジャーナルの各タスクではそれぞれの入力サイズを表示します。この推定値には補助的なトランザクション ログや情報付加用のファイルは含まれず、解析後の出力サイズを予測するものでもありません。

`manifest.csv` は、同じタスクの一覧をスプレッドシートで扱いやすい表にしたもので、パーサー タスクごとに 1 行です。列は `Comp`、元の `Hostname`、`FQDN`、`HostnameSource`、`EvidenceRoot`、`Artifact`、`Category`、`OutputType`、`Purpose`、`Status`、`DurationMs`、`ExitCode`、`Output`、`OutputFiles`、`Log`、`Error`、`Command` です。`Purpose` は、カテゴリ別の結果では `artifact`、CSV 出力時に追加で行うネイティブ JSONL の処理では `json_timeline` です。`OutputType` はパーサーが実際に出力した形式です。`Command` は実行ファイルとその引数を並べた JSON 配列で、空白や引用符もそのまま保持されます。SRUM の場合、`Output` はコンピューターのディレクトリ、`OutputFiles` は各プロバイダーの出力パスを正確に並べた JSON 配列で、`Category` は共有ログの場所 (`SystemInformation`) を示します。ファイルは個別にカテゴリ分けされます。`OutputFiles` は JSON マニフェストにも含まれます。

確認が必要なタスクを探すには、`Status` を `skipped` または `failed` で絞り込んでください。スキップされたタスクでは `Error` が空のことがあり、その理由は `Log` ファイルに記録されています。

WMI タスクの `partial` も確認してください。デコードに欠損がある場合や古い世代を使用した場合、`auto-parse` は読み取れた行を保存し、指定があれば統合 JSONL にも含め、終了コード 1 を返します。同じ世代の別のコピーからすべて復元できた場合は、警告だけを記録します。

ターミナルの概要には、出力ディレクトリの下にある通常のファイルの合計数と合計サイズが表示されます。これには両方のマニフェスト、パーサーのログ、抽出したファイルも含まれます。シンボリック リンクはたどりません。サイズは `Total filesize` と同じ書式で、`KiB`、`MiB`、`GiB` などの単位に自動で換算されます。

```text
Results saved: output/ ( 125 files / 40.5 MiB )
```

ソース データベースが複数収集されている場合、Amcache と SRUM のテーブル名には `-Source1`、`-Source2` などが付きます。共有のパーサー ログには元のパスと最終的なパスの対応が記録され、JSON/JSONL のレコードには取得元の情報が残ります。CSV の Amcache/Jump Lists タスクでは、マニフェストの `OutputFiles` に各テーブルのパスが正確に列挙され、`Output` は調査カテゴリのディレクトリになります。JSON と JSONL の Amcache と Jump Lists の出力は、もともと `Registry-Amcache.json[l]` と `JumpLists.json[l]` という単一のファイルです。結合された `-j` タイムラインでも、レコードの内容と `Artifact` の値は同じです。`--clobber` は前回のマニフェストを使って、以前の名前のものも含めて記録済みの出力を消去し、無関係なカテゴリのファイルは残します。通常の単一ボリュームの収集データでは、`$MFT` と USN ジャーナルのレコードを `FileSystem/MFT.csv` と `FileSystem/UsnJournal.csv` に直接書き込みます。追加で収集されたボリュームには、`FileSystem/MFT-2.csv` や `FileSystem/MFT-2-logs.txt` のように番号を付けた同じ階層のファイルを使います。

## Kumade のシャドウコピー { #kumade-shadow-copies }

Kumade の収集結果全体を `-d` に指定します。`Plan.json` または `Manifest.jsonl` はボリュームのフォルダーと一緒に保管してください。スナップショットの作成やマウントは不要です。旧形式の `C/VSS1_…` では、現行ファイルを分けて処理するため、出力先に一時コピー用の空き容量が必要です。

収集元ごとに解析結果が分かれます。`SourceVolume` はボリューム、`KumadeSourceID` は収集元のフォルダーを示します。`SourceKind` で直接収集（`Live`）、収集時に作成したスナップショット（`CollectorSnapshot`）、過去のスナップショット（`Historical`）を区別できます。`ShadowCopyID` と `ShadowCopyCreatedUTC` には、判明した ID と作成日時が入ります。

過去の収集元の `SystemInformation/ShadowCopyFindings.csv` を開くと、過去のコピーにだけ残る EVTX レコードやレジストリキー、消失・変更された値が分かります。`ComparisonUnavailable` は比較できなかった箇所を示します。保存期間やログのローテーション、収集範囲でも差が生じます。キーの最終書き込み時刻やイベント時刻から消失時刻は特定できません。

## JSON および SIEM の取り込み { #json-and-siem-ingestion }

JSON と JSONL のすべてのレコードには、次の 2 つのトップレベル フィールドが付きます。

- `Comp`: 取得元のシステム。
- `Artifact`: レコードを生成した Juntei パーサー (`mft` や `prefetch-timeline` など)。

`-j, --json-timeline <FILE>` は、個々の結果の形式にかかわらず、追加の JSONL ファイルを 1 つ作成します。カテゴリ別の出力とそのログもすべて残ります。

```bash
# Default CSV tables plus a SIEM timeline
juntei auto-parse -d evidence -o parsed -j parsed/timeline.jsonl

# Pretty JSON results plus a SIEM timeline
juntei auto-parse -d evidence -o parsed-json -t json -j parsed-json/timeline.jsonl

# Individual JSONL results plus a consolidated JSONL timeline
juntei auto-parse -d evidence -o parsed-jsonl -t jsonl -j parsed-jsonl/timeline.jsonl
```

ファイル名は指定したとおりに使い、相対パスは現在の作業ディレクトリを基準にします。出力先は、出力ディレクトリのルート、予約されていない別の出力サブディレクトリ、出力ディレクトリの外のいずれでもかまいません。証拠、マニフェスト、コンピューターごとの結果やログ、パーサーの一時ディレクトリは出力先にできません。既存のファイルに書き込むには `-C` が必要です。エクスポートに失敗した場合、既存のファイルはそのまま残ります。

**CSV モード**では、Juntei はネイティブの JSONL 出力を追加で実行します。これにより SIEM 用のファイルには、CSV のテーブルでは省かれることがある数値型やブール型、ネストされたデータ、生のフィールド、メタデータが保持されます。追加のジョブも同じ `-T` の同時実行数の上限に含まれ、隔離された内容を再び抽出することはなく、ログは別の `*-json-timeline-logs.txt` ファイルに記録されます。どちらのマニフェストでも、目的と出力形式でこれらのジョブを区別します。一時的な JSONL ファイルは、実行が成功すると削除され、パーサーやエクスポートが失敗した場合は残ります。追加の処理時間と一時ディスク容量を見込んでおいてください。

**JSON モード**では、証拠を再解析せず、既存の結果をストリーミングでコンパクトな JSONL に変換します。Amcache のレポートは、ネイティブの JSONL と同じく、概要、ファイル、デバイスの個別のレコードに展開されます。**JSONL モード**では、フィールドが付加された既存のレコードをそのまま結合します。どのモードでも SIEM 用のレコード構造は同じです。データセットには各アーティファクト本来のタイムスタンプとフィールドが残ります。共通のイベント タイムスタンプを作ったり、種類の異なるアーティファクトを全体で並べ替えたりすることはありません。

過去のレポートに `Findings` テーブルがある場合は保持しますが、新しいパーサー出力では作成しません。

```bash
jq -c 'select(.Comp == "HOST1" and .Artifact == "prefetch")' parsed/timeline.jsonl
jq -r 'select(.Artifact == "mft") | .FullPath? // empty' parsed/timeline.jsonl
```

`manifest.json` には、指定した `JSON-Timeline` のパスと、発生した場合は `JSON-TimelineError` が記録されます。タスクのレコードと `manifest.csv` は、引き続き残されたアーティファクトの出力を指します。CSV モードでタイムライン用にだけ実行されて成功したジョブは、削除された一時ファイルではなく、最終的な JSONL ファイルを参照します。いずれかのパーサーが失敗すると、実行は失敗として終了し、タイムラインには成功した結果だけが含まれます。完全なものとして扱う前に、マニフェストとカテゴリのログを確認してください。ファイル数とサイズの概要は出力ディレクトリ内のファイルが対象で、出力ディレクトリの外に置いたタイムラインは `JSONL timeline: <FILE>` として別に表示されます。

## パフォーマンス { #performance }

パーサーのジョブはそれぞれ別のプロセスで動くため、CPU 負荷の高いアーティファクトを同時に処理でき、1 つのパーサーで問題が起きても実行全体が終了することはありません。既定では、論理 CPU 数と同じ数のパーサーを同時に実行します。証拠が低速なディスクにある場合やメモリが少ない場合は、同時実行数を制限してください。

```bash
juntei auto-parse -d evidence -o parsed -T 4
```

## 使用法 { #usage }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei auto-parse -d <EVIDENCE> -o <OUTPUT> [OPTIONS]

Web Server Sigma:
      --sigma               Scan IIS, Apache, Nginx and Tomcat requests with the bundled webserver Sigma rules
      --sigma-rules <PATH>  Also load webserver rules from a YAML file or directory (enables the scan)

Input:
  -d, --directory <EVIDENCE>       Evidence directory containing one or more collected Windows systems
      --max-depth <DEPTH>          Maximum directory depth at which to discover a Windows directory [default: 10]
      --vhdx                       Parse VHDX images natively on Linux, macOS and Windows (read-only; temporary disk space required)
      --e01                        Parse E01/Ex01 images natively (split images from their first segment; temporary disk space required)
      --temp-dir <DIR>             Directory for private image staging (default: output filesystem)
      --image-layout <LAYOUT>      Source layout for native directory indexes (auto detects Windows at the volume root) [default: auto] [possible values: auto, disk, collection]
      --map-drive <LETTER=VOLUME>  Assign a drive letter in one image, e.g. D=Volume-3 (repeatable)
      --no-log-replay              Read ESE databases without replaying transaction logs

Output:
  -o, --output <DIR>                  New directory in which to create per-computer results
  -t, --output-type <TYPE>            Output type: csv (default), json, or jsonl [default: csv]
  -j, --json-timeline <FILE>          Create a single JSONL timeline to import into a SIEM
  -Z, --timezone <OFFSET>             Display parsed timestamps using a fixed UTC offset (UTC by default) [default: +00:00]
  -C, --clobber                       Overwrite outputs in an existing directory (never deletes unrelated files)
  -x, --extract-defender-quarantined  Extract Defender-quarantined files
      --extract-rdp-tiles             Save each RDP bitmap cache tile as a BMP image too, not only the collages

Performance:
  -T, --threads <N>  Parser processes to run at once (default: logical CPU count)

Parsing:
      --code-page <NUMBER>  Windows code page for ANSI strings in LNK files, Jump Lists, ShellBags and OpenSaveMRU [default: 1252]
      --mft-slack           Recover the file names left in the slack of $MFT records

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

可能であれば新しい出力ディレクトリを使用してください。`-C` が削除または上書きするのは今回の実行で生成する対象だけなので、今回は収集されていないアーティファクトの古い結果が残ることはありません。無関係なファイルや出力ツリー全体を削除することはありません。また、新しい実行で `-x` や `--extract-rdp-tiles` を使うかどうかにかかわらず、解析前に各コンピューターの `SecurityProducts/DefenderQuarantined/` と `LateralMovement/RdpCache/` ディレクトリ、および以前のフラットなレイアウトで予約されていた `defender-quarantined/` ディレクトリを削除します。

以前のフラットなレイアウトから切り替える場合は、新しい出力ディレクトリを使用してください。以前の CSV/JSON ファイルは、自動的に移動も削除もされません。

!!! danger "抽出した Defender の内容はマルウェアとして扱ってください"
    `-x, --extract-defender-quarantined` は、隔離された内容を各コンピューターの `SecurityProducts/DefenderQuarantined/` ディレクトリに書き出します。復元したバイナリ ストリームのファイル名は `.quarantined` で終わり、Juntei は実行権限を外します。バイナリのセキュリティ記述子ごとに、所有者、アクセス許可、SDDL を記載した読みやすい `.security_descriptor.txt` レポートも作成します。復元したペイロードは絶対に実行しないでください。隔離された分析用システムを使い、ウイルス対策ソフトや EDR が復元した内容を検知したり削除したりすることを想定しておいてください。

レポートの各フィールドとフォレンジック上の制約については、[復元されたセキュリティ記述子の読み取り](../artifacts/defender-quarantine.md#reading-the-recovered-security-descriptor)を参照してください。

自動解析は、ユーザーのリモート接続 (RDP、PuTTY、WinSCP、およびマップされたドライブ) も読み取ります。

## 時系列を統合したタイムラインの作成 { #build-a-chronological-super-timeline }

解析後、[`super-timeline`](super-timeline.md) を使うと、記録された各時刻を意味付きのイベントに展開できます。`--sort` を指定すると、ホストやアーティファクトを横断して時系列に並べられます。

```bash
juntei super-timeline -d output/ -o SuperTimeline.csv --sort
```

既存の `-j, --json-timeline` は、各パーサーのスキーマを保ったネイティブレコードを JSONL にまとめる機能です。時刻の展開や並べ替えは行いません。詳細な証拠確認のため、このファイルと各パーサーの結果も保管してください。

## PowerShell 履歴 { #powershell-history }

`PSReadLine` フォルダ直下の `<Host>_history.txt` を再帰的に検出し、VHDX/E01 のステージング時にコピーします。このフォルダ外にある同じ接尾辞のファイルは対象外です。独自の保存場所や名前を変更したコピーは、`parse-file powershell-history -f <FILE>` で明示的に解析してください。

結果は `ShellHistory/PowerShellHistory.csv`（選択した形式に応じて `.json`/`.jsonl`）に保存し、通常のマニフェストとパーサーログにも記録します。`FileLastWriteTime` は元のイメージメタデータを含むソースファイルの更新時刻であり、コマンド実行時刻ではありません。`auto-parse -Z` は他の出力時刻とともに表示オフセットを変更しますが、単独のパーサーには `-Z` オプションがありません。結合された `-j` タイムラインには履歴の行が含まれます。これらの行には日時がないため、`super-timeline` はそこからイベントを作成せず、時刻なしレコードとして数えます。[PowerShell 履歴](../artifacts/powershell-history.md)を参照してください。

## PowerShell トランスクリプト { #powershell-transcripts }

`PowerShell_transcript.*.txt` という名前のファイルを、どのフォルダにあっても検出し、VHDX/E01 のステージング時にコピーします。結果は `ShellHistory/PowerShellTranscripts.csv`（選択した形式に応じて `.json`/`.jsonl`）に保存します。時刻はオフセットのないコンピューターのローカル時刻であるため、`-Z` を指定しても書かれたままで、`super-timeline` で時系列に配置するには `--assume-offset` が必要です。開始時刻のないコマンドは、解析結果にだけ残ります。[PowerShell トランスクリプト](../artifacts/powershell-transcripts.md)を参照してください。

## Unix シェルと REPL の履歴 { #unix-shell-and-repl-histories }

`.bash_history`、`.sh_history`、`.zsh_history`、`.zhistory`、`.local\share\fish\fish_history`、`.python_history`、`.node_repl_history` を、ユーザー、サービス、システムの各プロファイルと、WSL ディストリビューションのホーム フォルダー (`rootfs\home\<user>` と `rootfs\root`、および最初の WSL リリースの `lxss\home\<user>` と `lxss\root`) で検出し、VHDX/E01 のステージング時にコピーします。ほかのフォルダーにある同じ名前のファイルは対象外です。結果は `ShellHistory/ShellHistory.csv`（選択した形式に応じて `.json`/`.jsonl`）に保存します。時刻は UTC であるため、`-Z` を指定するとそのオフセットで表示され、`super-timeline` は時刻のある各エントリからイベントを作成します。ほとんどのエントリには時刻がなく、解析結果にだけ残ります。[Unix シェルと REPL の履歴](../artifacts/shell-history.md)を参照してください。

## メモ帳のタブ { #notepad-tabs }

`TabState` フォルダーと `WindowState` フォルダーにある GUID の名前を持つファイル (`<GUID>.bin`、`<GUID>.0.bin`、`<GUID>.1.bin`) を、どのプロファイルにあっても検出し、VHDX/E01 のステージング時にコピーします。ほかのフォルダーにある同じ名前のファイルは対象外です。結果は `FileAndFolderOpening/NotepadTabs.csv`（選択した形式に応じて `.json`/`.jsonl`）に保存します。メモ帳が記録したファイルの時刻は UTC であるため、`-Z` を指定するとそのオフセットで表示され、`super-timeline` は各タブに記録されたファイルの時刻からイベントを作成します。[メモ帳のタブ](../artifacts/notepad-tabs.md)を参照してください。

## サムネイルキャッシュ { #thumbnail-caches }

`thumbcache_idx.db` を含む `thumbcache_*.db` ファイルを、どのフォルダーにあっても検出し、VHDX/E01 のステージング時にコピーします。結果は `FileExistence/Thumbcache.csv`（選択した形式に応じて `.json`/`.jsonl`）に、キャッシュされたサムネイルごとに 1 行ずつ保存します。画像は保存しません。画像が必要な場合は、収集した `Explorer` フォルダーに対して `parse-file thumbcache --extract <DIR>` を実行してください。時刻があるのは Windows Vista のインデックスだけで、元のファイルの最終更新日時です。`-Z` を指定するとそのオフセットで表示され、`super-timeline` はそれぞれの時刻からイベントを作成します。[サムネイルキャッシュ](../artifacts/thumbcache.md)を参照してください。
