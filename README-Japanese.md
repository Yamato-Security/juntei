<p align="center">
  <img src="./art/Juntei_Goddess%20of%20Digital%20Forensics_small.png" alt="デジタルフォレンジックの女神 Juntei" width="65%">
</p>

<h1 align="center">Juntei</h1>

<p align="center">
  <a href="README.md">English</a> | <strong>日本語</strong>
</p>

Juntei は、[Yamato Security](https://github.com/Yamato-Security) が開発する Windows の
フォレンジックアーティファクト解析ツールです。[Hayabusa](https://github.com/Yamato-Security/hayabusa)
の姉妹ツールとして、イベントログ以外のアーティファクトを解析します。

Juntei という名前は、深い慈悲の心を持つ仏教の尊格「准胝観音」に由来します。
英語では「Pure Avalokitesvara」とも呼ばれます。その慈悲の心で調査を支え、たくさんの腕を使って、
必要な Windows DFIR アーティファクトを解析してくれます。

## [Juntei ドキュメントはこちら →](https://yamato-security.github.io/juntei/ja/)

**Juntei のドキュメントでは、インストールと使い方、証拠の収集、対応する各アーティファクトの解析方法、
出力フィールドの解釈、フォレンジック調査で陥りやすい誤りについて解説しています。**

## 対応アーティファクト

Juntei は **72 分類、計 295 種類**の Windows フォレンジックアーティファクトに対応しています。
各表の「対応数」は解析できるアーティファクトの種類数です。たとえば BAM と DAM は同じ分類に含まれますが、別々に数えます。
[解析コマンド別の内訳と集計方法](https://yamato-security.github.io/juntei/ja/overview/supported-evidence/#individual-artifacts)をご覧ください。

`juntei auto-parse -d <EVIDENCE> -o <OUTPUT>` を実行すると、収集済みの複数の Windows システムを
自動検出し、対応するすべてのアーティファクトを並列に解析します。結果はコンピュータと証拠のカテゴリ別に
整理され、各結果の隣に `<artifact>-logs.txt` が保存されます。`-j <FILE>` を追加すると、CSV や JSON の
結果を残したまま、コンピュータ名を付与した SIEM 向けの JSONL ファイルも作成できます。

個別に解析する場合は、`parse-ese`、`parse-file`、`parse-ntfs`、`parse-registry`、`parse-sqlite` を使用します。
例: `juntei parse-file prefetch -d <EVIDENCE> -o prefetch.csv`。

稼働中のシステムからコピーした ESE データベース (`SRUDB.dat`、`WebCacheV01.dat`、`Windows.edb`、UAL の
`.mdb` ファイル) は、通常ダーティな状態です。最新の変更はトランザクションログにしか残っていません。
Juntei は、ダーティなデータベースの隣にあるログを、`esentutl /r` がコピーに対して行うのと同じようにメモリ上で
再生します。どのファイルも変更しません。`juntei ese-recover -f <FILE> -o <FILE>` は、他のツールのために
復旧済みのコピーを書き出します。
再生する内容、再生を拒否する場合、`esentutl /r` との違いについては
[ESE ログの再生のガイド](https://yamato-security.github.io/juntei/ja/commands/ese-recover/)を参照してください。

`juntei auto-parse --vhdx -d <IMAGE_OR_DIR> -o <OUTPUT>` は、**Linux、macOS、Windows** で
FUSE、OS へのマウントや管理者権限なしに VHDX を解析します。パーサー用の専用一時コピーを作成するため、
十分な一時ディスク容量が必要です。`juntei mount <IMAGE> <MOUNTPOINT>` は、Linux の FUSE を使って
他のプログラムにイメージを読み取り専用で公開する用途で引き続き利用できます。
一時コピーは既定で出力先のファイルシステムに作成されます。コピーと結果の両方に必要な空き容量を確保し、
別のディスクを使う場合は `--temp-dir <DIR>` を指定してください。Ctrl+C はパーサーを停止して専用コピーを削除します。
どちらも [Yamato Security/ys-vhdx-parser](https://github.com/Yamato-Security/ys-vhdx-parser) を使用します。

`--e01` を追加すると、[ys-e01-parser](https://github.com/Yamato-Security/ys-e01-parser) で
物理 E01/Ex01 イメージも解析できます。分割イメージは最初のセグメントを指定し、関連する全セグメントを
元の名前のまま同じ場所に置いてください。混在したディレクトリには `--vhdx --e01` を使用します。
E01 も同じ読み取り専用のネイティブ処理と専用一時領域を使用します。

[`juntei persistence-hunter`](https://yamato-security.github.io/juntei/ja/commands/persistence-hunter/)
では、レジストリハイブ、スケジュールタスク、スタートアップファイル、WMI、BITS を横断して永続化の痕跡を調べます。
[PyrsistenceSniper](https://github.com/hexastrike/PyrsistenceSniper) を Rust に移植したもので、
131 種類のチェック、許可・ブロックのプロファイル設定、根拠となる証拠、CSV・JSON・JSONL 出力に対応します。
検出される候補は永続化に関する設定を示すもので、それだけで侵害や実行が証明されるわけではありません。
各チェックのカバレッジを確認すると、未収集の証拠や、一部しか読み取れなかった証拠を把握できます。

[`juntei gpo-analysis`](https://yamato-security.github.io/juntei/ja/commands/gpo-analysis/)
では、ドメインコントローラーの `ntds.dit` から、SYSVOL と収集したコンピュータも使って、グループ ポリシーを
オフラインで再構成します。どの GPO がいつ変更されたか（レプリケーションのメタデータから属性ごとに）、
どこにリンクされているか、誰が編集できるか、誰に適用されるか（継承のブロック、強制されたリンク、
セキュリティ フィルター、WMI フィルターの推定）、SYSVOL のフォルダーにあるスケジュールタスク、スクリプト、
ローカル Administrators の変更、各コンピュータが適用したと記録している内容を示します。SYSVOL、コンピュータ、
ダーティな状態のデータベースのトランザクションログにだけ存在する GPO も一覧にします。

消去または削除されたイベントログの復元には `juntei carve-evtx -f <IMAGE> -o <RESULTS>` を使います。
E01 または VHDX のイメージ、RAW のディスク、ページファイル、メモリイメージからイベントログのチャンクを
探し、削除されたログを `$MFT` から復元し、現行ログにまだある内容を除外して、Hayabusa 向けにチャネルごとに
一つの `.evtx` を書き出します。チャンクの見つかった場所や重複排除の方法は
[イベントログのカービングガイド](https://yamato-security.github.io/juntei/ja/commands/carve-evtx/)を参照してください。

収集済みファイルの YARA スキャンには `juntei yara-scan -d <EVIDENCE> -o <RESULTS>` を使います。
既定では YARA Forge の **Core** ルールをダウンロードします。`--ruleset extended` または
`--ruleset full` でルールセットを選択でき、`--rules <FILE_OR_DIRECTORY>` を指定するとローカルルールでオフラインスキャンができます。
対象範囲、リソース制限、結果の解釈は
[YARA スキャンガイド](https://yamato-security.github.io/juntei/ja/commands/yara-scan/)を参照してください。

### プロセスの実行

| アーティファクト | 形式 | 対応数 |
| --- | --- | ---: |
| **[BAM / DAM](https://yamato-security.github.io/juntei/ja/artifacts/bam/)** (`SYSTEM`) — ユーザーごとの各プログラムの最終実行時刻。SAM と ProfileList からユーザー名を補完します。 | Registry | 2 |
| **[アプリケーション互換性](https://yamato-security.github.io/juntei/ja/artifacts/appcompat/)** (`SOFTWARE`、`NTUSER.DAT`) — 互換性レイヤー、Program Compatibility Assistant が実行を認識したプログラム、CIT のプログラム・モジュール使用情報、カスタム互換性データベース。 | Registry | 7 |
| **[Prefetch](https://yamato-security.github.io/juntei/ja/artifacts/prefetch/)** (`*.pf`) — プログラムの実行回数、直近の実行時刻、参照ファイル。 | File | 1 |
| **[プログラム互換性アシスタントのログ](https://yamato-security.github.io/juntei/ja/artifacts/pca/)** (Windows 11 の `PcaAppLaunchDic.txt`、`PcaGeneralDb*.txt`) — 各プログラムの最後の起動、異常終了とその終了コード、ブロックされたドライバー、失敗したインストーラー。Amcache のプログラム ID も記録します。 | File | 2 |
| **[.NET CLR 使用状況ログ](https://yamato-security.github.io/juntei/ja/artifacts/clr-usage-logs/)** (`CLR_v4.0\UsageLogs\*.log`) — 各プロファイルで実行された .NET Framework のプログラムの名前と、ランタイムのアーキテクチャ、プログラムが読み込んだ GAC アセンブリとネイティブイメージを示します。ログには時刻が記録されません。 | File | 1 |
| **[SRUM](https://yamato-security.github.io/juntei/ja/artifacts/srum/)** (`SRUDB.dat`) — アプリケーションとユーザーのリソース使用情報。ネットワーク送受信バイト数などを含みます。 | ESE | 14 |
| **[UserAssist](https://yamato-security.github.io/juntei/ja/artifacts/userassist/)** (`NTUSER.DAT`) — ユーザーが Explorer から起動したプログラムとショートカット。実行回数、フォーカス時間、最終実行時刻を含みます。 | Registry | 1 |
| **[FeatureUsage とピン留め](https://yamato-security.github.io/juntei/ja/artifacts/featureusage/)** (`NTUSER.DAT`) — アプリの切り替え・起動・クリックの回数、最近使ったアプリとファイル、タスクバーのピン留め、スタートメニューのプログラム。 | Registry | 4 |
| **[MuiCache](https://yamato-security.github.io/juntei/ja/artifacts/muicache/)** (`UsrClass.dat`) — ユーザーのシェルプロファイルにキャッシュされたプログラムのパス、説明、会社名。 | Registry | 1 |
| **[Windows タイムライン](https://yamato-security.github.io/juntei/ja/artifacts/activities-cache/)** (`ActivitiesCache.db`) — アカウントごとのアクティビティ履歴。開いたアプリケーションとファイル、アプリケーションの使用時間、コピーと貼り付け、同期されたクリップボードのテキストを、アップロード待ちの操作と復元した削除済みアクティビティとともに、`-wal` ファイルを適用して読み取ります。同期されたアクティビティは別のデバイスのものである場合があります。 | SQLite | 3 |
| **[Capability Access Manager](https://yamato-security.github.io/juntei/ja/artifacts/capability-access/)** (`CapabilityAccessManager.db`、`CapabilityConsentStorage.db`) — アプリやプログラムがカメラ、マイク、位置情報などの機能を使った開始・終了時刻とユーザーの SID、アクセスがオフのときに要求したアプリ、プライバシー設定。削除された行も復元し、`-wal` ファイルを適用して読み取ります。 | SQLite | 4 |

### ファイルシステムとファイルの存在

| アーティファクト | 形式 | 対応数 |
| --- | --- | ---: |
| **[Master File Table](https://yamato-security.github.io/juntei/ja/artifacts/mft/)** (`$MFT`) — ファイルとディレクトリのレコード、パス、タイムスタンプ、代替データストリーム、削除済みエントリ。 | NTFS | 1 |
| **[トランザクションログ](https://yamato-security.github.io/juntei/ja/artifacts/logfile/)** (`$LogFile`) — 以前のファイル名、タイムスタンプ、ディレクトリエントリが残ることのある Redo / Undo メタデータ。 | NTFS | 1 |
| **[USN ジャーナル](https://yamato-security.github.io/juntei/ja/artifacts/usn-journal/)** (`$UsnJrnl:$J`) — ファイルの作成、変更、名前変更、削除に関する記録。 | NTFS | 1 |
| **[ディレクトリインデックス](https://yamato-security.github.io/juntei/ja/artifacts/i30/)** (`$I30`) — ディレクトリエントリ、およびインデックススラックに残る可能性がある削除前・名前変更前のファイル名。 | NTFS | 1 |
| **[セキュリティ記述子](https://yamato-security.github.io/juntei/ja/artifacts/secure-sds/)** (`$Secure:$SDS`) — `$MFT` のセキュリティ ID に対応するファイルの所有者、DACL、SACL。可読形式と SDDL で出力します。 | NTFS | 1 |
| **[ブートセクタ](https://yamato-security.github.io/juntei/ja/artifacts/boot/)** (`$Boot`) — ボリュームシリアル番号（LNK と Prefetch に記録されるもの）、ディスク構成、`$MFT` の位置、ホスト間で比較できるブートコードのハッシュ。 | NTFS | 1 |
| **[Amcache](https://yamato-security.github.io/juntei/ja/artifacts/amcache/)** (`Amcache.hve`) — 実行可能ファイルのパス、ハッシュ、発行元メタデータ、デバイスのインベントリ。エントリが存在するだけでは実行を証明できません。 | Registry | 2 |
| **[ShimCache / AppCompatCache](https://yamato-security.github.io/juntei/ja/artifacts/shimcache/)** (`SYSTEM` ハイブ) — キャッシュされたアプリケーションのパス、タイムスタンプ、互換性フラグ。エントリが存在するだけでは実行を証明できません。 | Registry | 1 |
| **[ごみ箱](https://yamato-security.github.io/juntei/ja/artifacts/recycle-bin/)** (`$I` ファイル) — ユーザーがごみ箱に移動したファイルとフォルダー。元のパス、サイズ、削除日時、ユーザーと、削除された内容がまだごみ箱にあるかを記録します。 | File | 1 |
| **[Windows Search のインデックス](https://yamato-security.github.io/juntei/ja/artifacts/windows-search/)** (`Windows.edb`、`Windows.db`、`Windows-gather.db`) — Windows Search がインデックスを作成したすべてのファイル、フォルダー、メール、Web ページ。パス、サイズ、所有者、ファイルの日時、インデックス作成日時、タイトル、作成者、本文の抜粋、コンピューター名を含み、その後削除された項目も次のクロールまで残ります。Windows 7 から Windows 11 21H2 までは `Windows.edb` から、Windows 11 22H2 以降は SQLite データベースからライトアヘッドログ（`-wal`）も含めて読み取り、1 つの表にまとめます。 | ESE、SQLite | 2 |
| **[サムネイルキャッシュ](https://yamato-security.github.io/juntei/ja/artifacts/thumbcache/)** (`thumbcache_*.db`、`thumbcache_idx.db`) — Windows のシェルがユーザーの画像、動画、文書、フォルダーについてキャッシュしたサムネイル（Windows Vista から Windows 11 まで）。それぞれのキャッシュ ID（Windows Search のインデックスでファイルのパスと結び付けられます）、画像の形式、縦横のサイズ、SHA-256 を記録し、チェックサムを検証します。画像を保存でき、空き領域に残ったエントリも復元します。 | File | 2 |

### ファイルとフォルダのオープン

| アーティファクト | 形式 | 対応数 |
| --- | --- | ---: |
| **[ショートカット](https://yamato-security.github.io/juntei/ja/artifacts/lnk/)** (`*.lnk`) — リンク先のパス、引数、タイムスタンプ、ボリューム、ネットワーク共有、作成元コンピュータの情報。 | File | 1 |
| **[Microsoft Office](https://yamato-security.github.io/juntei/ja/artifacts/office/)** (`NTUSER.DAT` の `Software\Microsoft\Office`) — 各アプリが開いた文書・フォルダとその時刻、ユーザーがマクロを許可した文書（Trusted Documents）、マクロ設定と信頼できる場所。 | Registry | 5 |
| **[Jump Lists](https://yamato-security.github.io/juntei/ja/artifacts/jump-lists/)** (`*.automaticDestinations-ms`、`*.customDestinations-ms`) — アプリごとの最近使った項目とピン留め項目、使用状況メタデータ、埋め込まれたショートカット。 | File | 2 |
| **[MRU リスト](https://yamato-security.github.io/juntei/ja/artifacts/mru/)** (`NTUSER.DAT` の `RunMRU`、`TypedPaths`、`WordWheelQuery`、`TypedURLs` など) — 「ファイル名を指定して実行」のコマンド、Explorer に入力したパスと検索、Internet Explorer に入力した URL と時刻、ペイントとワードパッドの最近使ったファイル。 | Registry | 6 |
| **[最近使った文書](https://yamato-security.github.io/juntei/ja/artifacts/recentdocs/)** (`NTUSER.DAT` の `RecentDocs`) — 最近アクセスしたファイルとフォルダ。直近に使った順に記録されます。 | Registry | 1 |
| **[ファイルを開く・名前を付けて保存ダイアログ](https://yamato-security.github.io/juntei/ja/artifacts/opensavemru/)** (`NTUSER.DAT` の `ComDlg32`) — 共通ダイアログで開いた・保存したファイルを拡張子別に記録し、使用したプログラムとフォルダも示します。 | Registry | 5 |
| **[ShellBags](https://yamato-security.github.io/juntei/ja/artifacts/shellbags/)** (`UsrClass.dat`、`NTUSER.DAT` の `BagMRU`) — ユーザーが Explorer で開いたフォルダのフルパス。リムーバブルドライブ、ネットワーク共有、ポータブルデバイス、ZIP、FTP を含みます。 | Registry | 1 |
| **[メモ帳のタブ](https://yamato-security.github.io/juntei/ja/artifacts/notepad-tabs/)** (`TabState`、`WindowState`) — Windows 11 のメモ帳がセッションをまたいで保持するタブ。保存したファイルのパス、エンコード、設定、未保存のタブと未保存の変更のテキスト（編集を再現します）、各ウィンドウのタブの並び順を示します。 | File | 2 |

### 外部デバイス

| アーティファクト | 形式 | 対応数 |
| --- | --- | ---: |
| **[USB デバイス](https://yamato-security.github.io/juntei/ja/artifacts/usb/)** (`SYSTEM`、`SOFTWARE`、`NTUSER.DAT`) — USB ストレージ、USB・ポータブルデバイスのシリアル番号とインストール・接続・取り外し時刻、ボリュームのドライブ文字・名前・シリアル番号、マウントしたユーザー。 | Registry | 7 |

### レジストリ

| アーティファクト | 形式 | 対応数 |
| --- | --- | ---: |
| **[レジストリハイブ](https://yamato-security.github.io/juntei/ja/artifacts/registry/)** (`SYSTEM`、`SOFTWARE`、`NTUSER.DAT` など) — キー、値、設定、トランザクションログの再生、復元可能な削除済みレコード。 | Registry | 1 |

### 自動起動と永続化

| アーティファクト | 形式 | 対応数 |
| --- | --- | ---: |
| **[サービス](https://yamato-security.github.io/juntei/ja/artifacts/services/)** (`SYSTEM` ハイブ) — サービスとドライバのパス、自動起動設定、実行アカウント、障害時の動作。 | Registry | 1 |
| **[スケジュールタスク](https://yamato-security.github.io/juntei/ja/artifacts/taskcache/)** (`SOFTWARE` の `TaskCache`) — キャッシュされたタスク名、実行アクション、実行メタデータ、隠されたタスクの兆候。 | Registry | 1 |
| **[スケジュールタスクのファイル](https://yamato-security.github.io/juntei/ja/artifacts/scheduled-tasks/)** (`Windows\System32\Tasks`、`Windows\Tasks\*.job`) — 各タスクのアクション、実行アカウント、タイムゾーンの基準付きで文章にしたトリガー、すべての設定、非表示と無効のタスク、登録情報を記録します。タスク スケジューラ 1.0 の `.job` ファイルからは、最終実行日時、終了コード、状態も記録します。 | File | 2 |
| **[WMI リポジトリ](https://yamato-security.github.io/juntei/ja/artifacts/wmi-repository/)** (`OBJECTS.DATA`, `INDEX.BTR`, `MAPPING*.MAP`) — 名前空間、クラス、インスタンス、イベント フィルターとコンシューマーの関連付け | File | 1 |
| **[レジストリの自動起動設定](https://yamato-security.github.io/juntei/ja/artifacts/persistence/)** (`SOFTWARE`、`SYSTEM`、`NTUSER.DAT`、`UsrClass.dat`) — Run キー、Winlogon、Image File Execution Options、AppInit / AppCert DLL、LSA パッケージ、COM ハイジャックなどの自動起動箇所と、対応する ATT&CK テクニック。 | Registry | 31 |
| **[ブート構成](https://yamato-security.github.io/juntei/ja/artifacts/bcd/)** (`BCD`) — ブートエントリと設定。回復機能の無効化、起動エラーの無視、テスト署名、整合性チェックの無効化、セーフモードなど。 | Registry | 1 |

### アカウントの使用

| アーティファクト | 形式 | 対応数 |
| --- | --- | ---: |
| **[ローカルアカウント](https://yamato-security.github.io/juntei/ja/artifacts/sam/)** (`SAM`) — ローカルユーザー名、RID、アカウントフラグ、記録されたログオンとパスワードのメタデータ。 | Registry | 1 |
| **[LSA シークレット](https://yamato-security.github.io/juntei/ja/artifacts/lsa-secrets/)** (`SECURITY`) — LSA が保持するシークレット（自動ログオン、サービスアカウント、コンピュータアカウントのパスワードなど）の種類と設定時刻、使用中のキャッシュ済みドメインログオン。名前と時刻のみを扱い、復号は行いません。 | Registry | 2 |
| **[AD CS 証明機関のデータベース](https://yamato-security.github.io/juntei/ja/artifacts/certlog/)** (`<CA name>.edb`) — 証明書要求とその処理結果、発行された証明書、要求者と証明書の名前の差異に関する注記、公開された証明書失効リスト（CRL）。 | ESE | 2 |
| **[DPAPI の資格情報とキー](https://yamato-security.github.io/juntei/ja/artifacts/dpapi/)** (`Protect\<SID>`、`Preferred`、`CREDHIST`、`Credentials`、`Policy.vpol`、`*.vcrd`、Wi-Fi プロファイル、`Local State`) — アカウントごとの DPAPI マスターキーとパスワード履歴、資格情報マネージャーと Vault の資格情報、Wi-Fi のキー、Chromium 系ブラウザのキーです。ターゲット、ユーザー名、時刻を示し、パスワード、NT ハッシュ、ドメインのバックアップキーのいずれかがあれば、シークレットそのものも復号します（出力するのは `--reveal` を指定した場合だけです）。 | File | 8 |

### アプリケーション

| アーティファクト | 形式 | 対応数 |
| --- | --- | ---: |
| **[インストール済みプログラム](https://yamato-security.github.io/juntei/ja/artifacts/installed-programs/)** (`SOFTWARE`、`NTUSER.DAT`) — コンピュータ全体・ユーザー別のインストール情報、Windows Installer 製品、App Paths、WSL ディストリビューション、パッケージアプリ。インストール日とキーの時刻を含みます。 | Registry | 5 |
| **[アプリケーション履歴](https://yamato-security.github.io/juntei/ja/artifacts/app-history/)** (`NTUSER.DAT`) — ユーザーが実行した Sysinternals ツール、WinRAR・7-Zip・WinZip のアーカイブとフォルダの履歴、OneDrive アカウント、Adobe の最近使ったファイル、TeamViewer と CCleaner の値。 | Registry | 19 |

### 横展開

| アーティファクト | 形式 | 対応数 |
| --- | --- | ---: |
| **[リモートアクセス（ユーザー側）](https://yamato-security.github.io/juntei/ja/artifacts/remote-access/)** (`NTUSER.DAT`) — ユーザーが Remote Desktop、PuTTY、WinSCP で接続したコンピュータ、使用アカウント、承認した SSH ホスト鍵とフィンガープリント、割り当てたドライブと共有。 | Registry | 11 |
| **[リモートアクセスツールのログ](https://yamato-security.github.io/juntei/ja/artifacts/remote-access-logs/)** (AnyDesk の `connection_trace.txt`、`file_transfer_trace.txt`、`*.trace`、TeamViewer の `Connections_incoming.txt`、`Connections.txt`、`TeamViewer*_Logfile.log`、Splashtop の `SPLog.txt`、`FTCLog.txt`、RustDesk のログ、Atera の `Packages\AgentPackage*\log.txt`、ScreenConnect の `user.config`) — 接続相手の ID、名前、アドレス、接続の承認方法、セッションの要求と終了、ファイル転送、AnyDesk のコマンドライン、Atera で実行されたコマンドとその出力、ScreenConnect の中継サーバー。各時刻を書かれたとおりに残し、UTC への変換の根拠も記録します。 | File | 11 |
| **[ユーザーアクセスログ (UAL)](https://yamato-security.github.io/juntei/ja/artifacts/ual/)** (`Current.mdb`、`{GUID}.mdb`、`SystemIdentity.mdb`) — Windows Server の役割（ファイル共有、Active Directory、DHCP、IIS など）を使用したクライアントのアドレスとアカウント、日ごとの要求回数。 | ESE | 7 |
| **[Active Directory のグループ ポリシー](https://yamato-security.github.io/juntei/ja/artifacts/group-policy-ad/)** (`ntds.dit`) — ドメインコントローラーの GPO と属性ごとの変更日時、リンク、アクセス許可、WMI フィルター、適用されるユーザーとコンピュータです。SYSVOL や各コンピュータが適用した内容と照合します。 | ESE | 3 |
| **[Active Directory のアカウント](https://yamato-security.github.io/juntei/ja/artifacts/ntds/)** (`ntds.dit`) — ドメインコントローラーのユーザー、コンピューター、グループ、管理されたサービスアカウント、信頼アカウントです。削除されたものも含め、アカウントのフラグ、SPN、委任、パスワード・ログオン・削除の日時、直接のグループメンバーシップとその追加・削除の日時を示します。パスワードハッシュは読み取りません。 | ESE | 1 |
| **[RDP ビットマップキャッシュ](https://yamato-security.github.io/juntei/ja/artifacts/rdp-cache/)** (`Cache????.bin`、`bcache*.bmc`) — ユーザーがリモートデスクトップクライアントで見たリモート画面のタイル。RdpCacheStitcher 用の画像と、キャッシュファイルごとのコラージュ画像として保存します。古いクライアントの圧縮タイルにも対応します。 | File | 1 |

### システム情報

| アーティファクト | 形式 | 対応数 |
| --- | --- | ---: |
| **[システム情報](https://yamato-security.github.io/juntei/ja/artifacts/system-info/)** (`SYSTEM`、`SOFTWARE`、`SAM`、`SECURITY`) — コンピュータ名・ドメイン名、Windows のバージョンとインストール日、タイムゾーンと記録された現地時刻、最終シャットダウン、最後のユーザー、プロファイル、SID。 | Registry | 13 |
| **[監査ポリシー](https://yamato-security.github.io/juntei/ja/artifacts/auditpol/)** (`SECURITY` の `PolAdtEv`) — セキュリティイベントの記録設定をサブカテゴリ別に示します。記録がないことを判断材料にできない場合の把握に役立ちます。 | Registry | 1 |
| **[グループポリシーのファイル](https://yamato-security.github.io/juntei/ja/artifacts/group-policy/#files)** — ローカルポリシー、キャッシュ、レジストリ設定、セキュリティテンプレート、基本設定、スクリプトの登録内容。 | File | 8 |
| **[レジストリに残るグループポリシーの状態](https://yamato-security.github.io/juntei/ja/artifacts/group-policy/#registry)** — コンピューターとユーザーのポリシーリンク、一覧、履歴、ドメインコントローラー、処理時刻。 | Registry | 10 |
| **[診断データ](https://yamato-security.github.io/juntei/ja/artifacts/event-transcript/)** (`EventTranscript.db`) — 診断データ ビューアーのために Windows が保存した診断データのイベント。各イベントの時刻、名前、記録したプログラム、ユーザーの SID、プライバシータグ、JSON のペイロード (アプリの起動と使用、デバイス、ソフトウェアのインベントリ、閲覧など) を、復元した削除済みイベントとともに `-wal` ファイルを適用して読み取ります。ビューアーがオンの間だけ存在します。 | SQLite | 1 |

### シェル履歴

| アーティファクト | 形式 | 対応数 |
| --- | --- | ---: |
| **[PowerShell 履歴](https://yamato-security.github.io/juntei/ja/artifacts/powershell-history/)** (`PSReadLine\*_history.txt`) — 保存されたコマンドラインとユーザー、ホスト、ソース行番号、ファイル更新時刻。コマンドの実行タイムスタンプはありません。 | File | 1 |
| **[PowerShell トランスクリプト](https://yamato-security.github.io/juntei/ja/artifacts/powershell-transcripts/)** (`PowerShell_transcript.*.txt`) — セッションごとのユーザー、コンピューター、ホストアプリケーション、プロセスと、コマンドとその出力。呼び出しヘッダーがある場合は各コマンドの開始時刻も含みます。時刻はコンピューターのローカル時刻です。 | File | 1 |
| **[Unix シェル、Python、Node.js の履歴](https://yamato-security.github.io/juntei/ja/artifacts/shell-history/)** (`.bash_history`、`.sh_history`、`.zsh_history`、`.zhistory`、`fish_history`、`.python_history`、`.node_repl_history`) — Git Bash、WSL などの Unix シェルと Python・Node.js の REPL で入力されたコマンド。ユーザープロファイルと WSL のホームフォルダーから読み取り、ユーザー、WSL のディストリビューション、bash・zsh・fish が書き込んだ時刻も記録します。 | File | 6 |

### ブラウザの活動

| アーティファクト | 形式 | 対応数 |
| --- | --- | ---: |
| **[Web ブラウザ](https://yamato-security.github.io/juntei/ja/artifacts/browser/)** (`History`、`Cookies`、`Web Data`、`places.sqlite`、`cookies.sqlite`、`formhistory.sqlite`) — Chrome、Edge、Brave、Opera、Vivaldi、Firefox など Chromium 系・Firefox 系ブラウザの閲覧履歴、ダウンロード、Cookie、フォーム入力履歴。ライトアヘッドログ（`-wal`）も含めて読み、削除された閲覧履歴、ページ、ダウンロード、フォーム入力を復元します。 | SQLite | 8 |
| **[Internet Explorer と従来の Edge](https://yamato-security.github.io/juntei/ja/artifacts/webcache/)** (`WebCacheV01.dat`) — Internet Explorer 10・11、従来の Edge、Windows のインターネット機能 (WinINet) を使うその他のプログラムの閲覧履歴（ページタイトル付き。エクスプローラーで開いたローカルファイルを含む）、ダウンロード、Cookie、キャッシュファイル。キャッシュファイルごとにディスク上のパスと HTTP ヘッダーも示します。 | ESE | 5 |

### コミュニケーション

| アーティファクト | 形式 | 対応数 |
| --- | --- | ---: |
| **[Outlook](https://yamato-security.github.io/juntei/ja/artifacts/outlook/)** (`*.pst`、`*.ost`、`*.msg`、`*.oft`) — PST・OST ストア（Outlook 2013 以降の OST を含む）のフォルダーとアイテム、保存されたメッセージとテンプレート。差出人、受信者、日時、添付ファイル（SHA-256、抽出も可能）付きのメール、添付ファイルに埋め込まれたアイテム、連絡先、予定表アイテム、タスク、フォルダーの非表示アイテム、保存されているすべてのプロパティ。 | File | 4 |
| **[Windows の通知](https://yamato-security.github.io/juntei/ja/artifacts/notifications/)** (`wpndatabase.db`) — ユーザーごとのトースト、タイル、バッジ、raw 通知を、送信したアプリ、到着日時と有効期限、タグとグループ、ペイロードのタイトル、本文、起動引数、画像、アクションとともに読み取ります。通知に登録したすべてのアプリとその設定、プッシュチャネルも読み取ります。`-wal` ファイルを適用し、削除された通知も復元します。データベースにある通知は Windows が受け取ったことを示しますが、ユーザーが見たことは示しません。 | SQLite | 4 |

### ネットワークの活動

| アーティファクト | 形式 | 対応数 |
| --- | --- | ---: |
| **[BITS ジョブ](https://yamato-security.github.io/juntei/ja/artifacts/bits/)** (`qmgr.db`) — Background Intelligent Transfer Service (BITS) でプログラムが登録したダウンロードとアップロード。ファイルごとの URL とローカルパス、ジョブの所有者、状態、エラー、プロキシ、ジョブの終了時に BITS が実行するコマンド、ジョブの日時を示します。データベースファイルに残る以前のジョブも復元します。 | ESE | 1 |
| **[CryptnetUrlCache](https://yamato-security.github.io/juntei/ja/artifacts/cryptnet-url-cache/)** (`CryptnetUrlCache\MetaData`、`Content`) — CryptoAPI と `certutil -urlcache` がダウンロードした URL。それぞれの最終同期時刻、HTTP 応答の詳細、コンテンツのハッシュと種類も記録します。 | File | 2 |
| **[IIS W3C と HTTPERR のログ](https://yamato-security.github.io/juntei/ja/commands/execution/#parse-file-iis)** — サイトへのリクエスト、HTTP.sys のエラー、任意の Sigma 検知結果と元の行番号。 | File | 2 |
| **[Apache、Nginx、Tomcat のアクセスログ](https://yamato-security.github.io/juntei/ja/artifacts/web-access-logs/)** (`access.log`、`access_log`、`localhost_access_log.*.txt`) — Common と Combined のログ形式のリクエストを、UTC の時刻と記録されたオフセット、任意の Sigma 検知結果、元の行番号とともに出力します。 | File | 3 |
| **[ネットワーク](https://yamato-security.github.io/juntei/ja/artifacts/networks/)** (`SOFTWARE`、`SYSTEM`) — 接続したネットワークと UTC の初回・最終接続時刻、ゲートウェイの MAC アドレス、DNS サフィックス、インターフェースと DHCP リース、共有、ポートプロキシ、永続ルート。 | Registry | 7 |
| **[Windows ファイアウォールのログ](https://yamato-security.github.io/juntei/ja/artifacts/firewall/)** (`pfirewall.log`、`pfirewall.log.old`) — Windows ファイアウォールが許可した接続と破棄したパケット。プロトコル、アドレス、ポート、方向、TCP と ICMP の詳細、最近の Windows 11 ではプロセス ID、Windows が記録できなかった行数を示します。各行はログ自身のフィールド一覧に従って読み、時刻は書かれたままのローカル時刻で示します。 | File | 1 |

### セキュリティ製品

| アーティファクト | 形式 | 対応数 |
| --- | --- | ---: |
| **[Microsoft Defender の検出履歴](https://yamato-security.github.io/juntei/ja/artifacts/defender-history/)** (`Scans\History\Service\DetectionHistory`) — 隔離されなかった脅威を含むすべての検出。脅威、状態と結果、ユーザー、プロセス、リソース、ハッシュ、検出と修復の時刻。 | File | 1 |
| **[Microsoft Defender の保護ログ](https://yamato-security.github.io/juntei/ja/artifacts/defender-logs/)** (`Support\MPLog-*.log`、`Support\MPDetection-*.log`) — Defender がファイルをスキャンしたプログラム、検出と修復、報告されたコマンドライン、ハッシュ付きのクラウド照会、ブロックされたファイル、動作監視、除外設定、サービスの起動とバージョン。各時刻を書かれたとおりに残します。 | File | 2 |
| **[Microsoft Defender の隔離データ](https://yamato-security.github.io/juntei/ja/artifacts/defender-quarantine/)** (`Quarantine\Entries`、`ResourceData`、`Resources`) — 脅威の記録、元のパス、ハッシュ、ダウンロード元、復元可能な隔離コンテンツ。 | File | 3 |
| **[セキュリティ設定](https://yamato-security.github.io/juntei/ja/artifacts/security-settings/)** (`SOFTWARE`、`SYSTEM`、`NTUSER.DAT`) — Defender と除外設定、UAC、WDigest・LSA の保護、RDP、ファイアウォール、SMBv1、PowerShell ログ、AMSI、イベントログ設定。既定の保護を弱める設定にフラグを付けます。 | Registry | 18 |

## 謝辞

Juntei は、DFIR とオープンソースのコミュニティーの成果を活用しています。主なものは次のとおりです。

- Yamato Security のパーサーは、Sootmark、Security Ronin、ForensicRS、Omer Ben-Amram 氏、Microsoft のパーサーをフォーク元や基盤にしています。
- IIS ルールは、[Sigma](https://github.com/SigmaHQ/sigma)、SigmaHQ のコミュニティー、IIS の検知ルールの作者（[IIS ルールの出典](THIRD_PARTY_NOTICES/iis/README.md)を参照）の成果に基づいています。
- `yara-scan` では、[YARA Forge](https://github.com/YARAHQ/yara-forge) のルールパッケージを [Boreal](https://github.com/vthib/boreal) で評価します。
- `persistence-hunter` のチェック項目は、Hexastrike の [PyrsistenceSniper](https://github.com/Hexastrike/PyrsistenceSniper) を元にしています。
- 形式の調査と独立した検証には、Joachim Metz 氏の libyal プロジェクト、Maxim Suhanov 氏の調査とツール、Fox-IT の dissect、Plaso、Velociraptor が役立っています。
- テスト用の証拠は、Andrew Rathbun 氏の [DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum) をはじめとする公開コレクションから得ています。

すべての参考プロジェクト、仕様、テストデータの出典は、[謝辞の詳細](https://yamato-security.github.io/juntei/ja/acknowledgements/)に記載しています。

## コントリビューション

変更を提出する前に[コントリビューションガイド](CONTRIBUTING.md)を確認してください。

## ライセンス

Juntei は [Reciprocal Public License 1.5](LICENSE)（RPL-1.5）で公開されています。
使用するクレート、サードパーティのコードとデータのライセンスは [`THIRD_PARTY_NOTICES`](THIRD_PARTY_NOTICES/) を、
テストファイルのライセンスは [`test_files`](test_files/) 内の各ファイルに付属する文書を参照してください。
