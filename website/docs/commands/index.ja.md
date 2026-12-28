# コマンド一覧 { #command-list }

個々のパーサーは、ソースの種類ごとにグループ化されています。`juntei --help`、`juntei <SOURCE> --help`、`juntei <SOURCE> <ARTIFACT> --help` を実行すると、各パーサーを確認できます。

```bash
juntei parse-ntfs --help
juntei parse-registry amcache --help
juntei parse-file prefetch -d evidence/ -o prefetch.csv
```

複数のコンピューターから収集した Windows の証拠には、[`juntei auto-parse -d <EVIDENCE> -o <OUTPUT>`](auto-parse.md) を使用します。このコマンドは同じグループ化されたコマンドを呼び出し、結果とログをコンピューターと調査カテゴリごとに整理します。

解析済みのアーティファクト全体にわたるタイムラインには、[`juntei super-timeline -d <PARSED> -o SuperTimeline.csv`](super-timeline.md) を使用します。各タイムスタンプを展開し、その意味をラベル付けします。既定では並べ替えません。`--sort` を指定すると時系列に並べ替え、重複を統合します。`auto-parse -j` は引き続き元の形式のレコードを保持します。

## [ディスクイメージ](mount.md) { #disk-images }

| コマンド | 入力 | 詳細ガイド |
|---|---|---|
| `mount` | VHDX / E01 / Ex01 ディスクイメージ | [ディスクイメージのマウント](mount.md) |

## [ESE コマンド](user-activity.md) { #ese-commands }

| コマンド | 入力アーティファクト | 詳細ガイド |
|---|---|---|
| `parse-ese bits` | ESE `qmgr.db` (Windows 10 以降) | [BITS ジョブ](../artifacts/bits.md) |
| `parse-ese certlog` | `Windows\System32\CertLog` 内の ESE `<CA name>.edb` | [AD CS 証明機関データベース](../artifacts/certlog.md) |
| `parse-ese ntds` | ESE `ntds.dit` (ドメイン コントローラーの Active Directory データベース) | [Active Directory のアカウント](../artifacts/ntds.md) |
| `parse-ese srum` | ESE `SRUDB.dat` | [SRUM](../artifacts/srum.md) |
| `parse-ese ual` | ESE `Current.mdb`、`{GUID}.mdb`、`SystemIdentity.mdb` | [ユーザーアクセスログ (UAL)](../artifacts/ual.md) |
| `parse-ese webcache` | ESE `WebCacheV01.dat` | [Internet Explorer と従来の Edge](../artifacts/webcache.md) |
| `parse-ese windows-search` | ESE `Windows.edb` (Windows 7 から Windows 11 21H2 まで) | [Windows Search のインデックス](../artifacts/windows-search.md) |

`parse-ese` コマンドは、ダーティなデータベースの隣にあるトランザクション ログをメモリ上で再生します。`juntei ese-recover -f <FILE> -o <FILE>` は、他のツールのために、ダーティなデータベースの復旧済みコピーを書き出します。詳しくは [ESE ログの再生](ese-recover.md) を参照してください。

## [ファイルコマンド](execution.md) { #file-commands }

| コマンド | 入力アーティファクト | 詳細ガイド |
|---|---|---|
| `parse-file clr-usage-logs` | `CLR_v4.0*\UsageLogs\<program>.log` | [.NET CLR 使用状況ログ](../artifacts/clr-usage-logs.md) |
| `parse-file cryptnet-url-cache` | `CryptnetUrlCache\MetaData` と `Content` | [CryptnetUrlCache](../artifacts/cryptnet-url-cache.md) |
| `parse-file defender-history` | `DetectionHistory\<nn>\<GUID>` | [Defender の検出履歴](../artifacts/defender-history.md) |
| `parse-file defender-logs` | `MPLog-*.log`, `MPDetection-*.log` | [Defender の保護ログ](../artifacts/defender-logs.md) |
| `parse-file defender-quarantine` | Defender 隔離ツリーまたはエントリ | [Defender 隔離](../artifacts/defender-quarantine.md) |
| `parse-file firewall` | `pfirewall.log`、`pfirewall.log.old`、およびほかのパスにあるログ | [Windows ファイアウォールのログ](../artifacts/firewall.md) |
| `parse-file group-policy` | `Registry.pol`, `GPT.ini`, `GptTmpl.inf`, `scripts.ini`, `psscripts.ini`, XML | [グループポリシーのファイル](../artifacts/group-policy.md#files) |
| `parse-file iis` | IIS W3C / HTTPERR | [IIS W3C ログと HTTPERR ログ](execution.md#parse-file-iis) |
| `parse-file jump-lists` | `*.automaticDestinations-ms`, `*.customDestinations-ms` | [Jump Lists](../artifacts/jump-lists.md) |
| `parse-file lnk` | `*.lnk` | [LNK ショートカット](../artifacts/lnk.md) |
| `parse-file notepad-tabs` | メモ帳の `TabState` と `WindowState` のファイル | [メモ帳のタブ](../artifacts/notepad-tabs.md) |
| `parse-file outlook` | `*.pst`, `*.ost`, `*.msg`, `*.oft` | [Outlook](../artifacts/outlook.md) |
| `parse-file powershell-history` | `PSReadLine\*_history.txt` | [PowerShell 履歴](../artifacts/powershell-history.md) |
| `parse-file powershell-transcript` | `PowerShell_transcript.*.txt` | [PowerShell トランスクリプト](../artifacts/powershell-transcripts.md) |
| `parse-file pca` | `PcaAppLaunchDic.txt`、`PcaGeneralDb*.txt` | [プログラム互換性アシスタントのログ](../artifacts/pca.md) |
| `parse-file prefetch` | `*.pf` | [Prefetch](../artifacts/prefetch.md) |
| `parse-file rdp-cache` | `Cache????.bin`、`bcache*.bmc` | [RDP ビットマップキャッシュ](../artifacts/rdp-cache.md) |
| `parse-file recycle-bin` | `$Recycle.Bin\<SID>\$I*` | [ごみ箱](../artifacts/recycle-bin.md) |
| `parse-file remote-access` | `connection_trace.txt`、`file_transfer_trace.txt`、`*.trace`、`Connections_incoming.txt`、`Connections.txt`、`TeamViewer*_Logfile.log`、`SPLog.txt`、`FTCLog.txt`、RustDesk のログ、Atera の `log.txt`、ScreenConnect の `user.config` | [リモートアクセスツールのログ](../artifacts/remote-access-logs.md) |
| `parse-file scheduled-tasks` | `Windows\System32\Tasks\...`、`Windows\Tasks\*.job`、エクスポートされたタスク XML | [スケジュールされたタスクのファイル](../artifacts/scheduled-tasks.md) |
| `parse-file shell-history` | `.bash_history`、`.sh_history`、`.zsh_history`、`.zhistory`、`fish_history`、`.python_history`、`.node_repl_history` | [Unix シェルと REPL の履歴](../artifacts/shell-history.md) |
| `parse-file thumbcache` | `thumbcache_*.db`、`thumbcache_idx.db` | [サムネイルキャッシュ](../artifacts/thumbcache.md) |
| `parse-file web-access-logs` | `access.log`、`access_log`、`localhost_access_log.*.txt` と、そのローテーションされたコピーや gzip 圧縮されたコピー | [Web アクセスログ](../artifacts/web-access-logs.md) |
| `parse-file wmi-repository` | `OBJECTS.DATA`, `INDEX.BTR`, `MAPPING*.MAP` | [WMI リポジトリ](../artifacts/wmi-repository.md) |

## [NTFS コマンド](filesystem.md) { #ntfs-commands }

| コマンド | 入力アーティファクト | 詳細ガイド |
|---|---|---|
| `parse-ntfs boot` | `$Boot`、または NTFS ボリューム イメージ | [ブート セクター ($Boot)](../artifacts/boot.md) |
| `parse-ntfs i30` | `$I30` (`$INDEX_ALLOCATION`)、またはディスク イメージ | [ディレクトリインデックス ($I30)](../artifacts/i30.md) |
| `parse-ntfs logfile` | NTFS `$LogFile` | [NTFS トランザクション ログ](../artifacts/logfile.md) |
| `parse-ntfs mft` | NTFS `$MFT` | [マスター ファイル テーブル](../artifacts/mft.md) |
| `parse-ntfs secure-sds` | `$Secure:$SDS` (`$Secure_$SDS`) | [セキュリティ記述子 ($Secure:$SDS)](../artifacts/secure-sds.md) |
| `parse-ntfs usn-journal` | `$UsnJrnl:$J` | [USN ジャーナル](../artifacts/usn-journal.md) |

## [レジストリコマンド](security-registry.md) { #registry-commands }

| コマンド | 入力アーティファクト | 詳細ガイド |
|---|---|---|
| `parse-registry amcache` | `Amcache.hve` | [Amcache](../artifacts/amcache.md) |
| `parse-registry networks` | `SOFTWARE`, `SYSTEM` | [ネットワーク](../artifacts/networks.md) |
| `parse-registry lsa-secrets` | `SECURITY` | [LSA シークレット](../artifacts/lsa-secrets.md) |
| `parse-registry bcd` | `BCD` (および `BCD-Template`) | [ブート構成データ (BCD)](../artifacts/bcd.md) |
| `parse-registry app-compat` | `SOFTWARE`, `NTUSER.DAT` | [アプリケーションの互換性](../artifacts/appcompat.md) |
| `parse-registry auditpol` | `SECURITY` | [監査ポリシー](../artifacts/auditpol.md) |
| `parse-registry office` | `NTUSER.DAT` | [Microsoft Office](../artifacts/office.md) |
| `parse-registry feature-usage` | `NTUSER.DAT` | [FeatureUsage、RecentApps、タスクバーのピン留め](../artifacts/featureusage.md) |
| `parse-registry group-policy` | `SOFTWARE`, `NTUSER.DAT` | [レジストリに残るグループポリシーの状態](../artifacts/group-policy.md#registry) |
| `parse-registry app-history` | `NTUSER.DAT` | [アプリケーション履歴](../artifacts/app-history.md) |
| `parse-registry mru` | `NTUSER.DAT` | [MRU リスト](../artifacts/mru.md) |
| `parse-registry bam` | `SYSTEM` (ユーザー名には `SAM`、`SOFTWARE` を使用) | [BAM および DAM](../artifacts/bam.md) |
| `parse-registry muicache` | `UsrClass.dat` | [MuiCache](../artifacts/muicache.md) |
| `parse-registry installed-programs` | `SOFTWARE`, `NTUSER.DAT` | [インストールされているプログラム](../artifacts/installed-programs.md) |
| `parse-registry open-save-mru` | `NTUSER.DAT` | [「開く」および「名前を付けて保存」ダイアログ](../artifacts/opensavemru.md) |
| `parse-registry persistence` | `SOFTWARE`, `SYSTEM`, `NTUSER.DAT`, `UsrClass.dat` | [レジストリの自動起動](../artifacts/persistence.md) |
| `parse-registry read` | 任意のプライマリ レジストリ ハイブ | [レジストリ ハイブ](../artifacts/registry.md) |
| `parse-registry recent-docs` | `NTUSER.DAT` | [RecentDocs](../artifacts/recentdocs.md) |
| `parse-registry remote-access` | `NTUSER.DAT` (ユーザー SID には `SOFTWARE`) | [リモート アクセス (ユーザー側)](../artifacts/remote-access.md) |
| `parse-registry sam` | `SAM` | [SAM ローカル アカウント](../artifacts/sam.md) |
| `parse-registry security-settings` | `SOFTWARE`, `SYSTEM`, `NTUSER.DAT` | [セキュリティ設定](../artifacts/security-settings.md) |
| `parse-registry services` | `SYSTEM` | [Windows サービス](../artifacts/services.md) |
| `parse-registry shimcache` | `SYSTEM` またはエクスポートされた AppCompatCache 値 | [ShimCache](../artifacts/shimcache.md) |
| `parse-registry system-info` | 1 つのシステムの `SYSTEM`、`SOFTWARE`、`SAM`、`SECURITY` | [システム情報](../artifacts/system-info.md) |
| `parse-registry taskcache` | `SOFTWARE` | [タスク スケジューラ キャッシュ](../artifacts/taskcache.md) |
| `parse-registry usb` | `SYSTEM` (`SOFTWARE` と `NTUSER.DAT` も使用) | [USB デバイス](../artifacts/usb.md) |
| `parse-registry user-assist` | `NTUSER.DAT` | [UserAssist](../artifacts/userassist.md) |
| `parse-registry shell-bags` | `UsrClass.dat`, `NTUSER.DAT` | [ShellBags](../artifacts/shellbags.md) |

## [SQLite コマンド](sqlite.md) { #sqlite-commands }

| コマンド | 入力アーティファクト | 詳細ガイド |
|---|---|---|
| `parse-sqlite activities-cache` | `ActivitiesCache.db` (その `-wal` ファイルとともに) | [Windows タイムライン](../artifacts/activities-cache.md) |
| `parse-sqlite notifications` | `wpndatabase.db` (その `-wal` ファイルとともに) | [Windows の通知](../artifacts/notifications.md) |
| `parse-sqlite browser` | `History`, `Cookies`, `Web Data`, `places.sqlite`, `cookies.sqlite`, `formhistory.sqlite` | [Web ブラウザ](../artifacts/browser.md) |
| `parse-sqlite capability-access` | `CapabilityAccessManager.db`, `CapabilityConsentStorage.db` (それぞれの `-wal` ファイルとともに) | [Capability Access Manager](../artifacts/capability-access.md) |
| `parse-sqlite event-transcript` | `EventTranscript.db` (その `-wal` ファイルとともに) | [診断データ](../artifacts/event-transcript.md) |
| `parse-sqlite windows-search` | `Windows.db`, `Windows-gather.db` (Windows 11 22H2 以降) | [Windows Search のインデックス](../artifacts/windows-search.md) |

## ソースの種類とフォーマットの変更 { #source-types-and-format-changes }

グループは、Juntei が現在対応している形式を表しています。`parse-registry amcache` は `Amcache.hve` を読み取りますが、SQLite 形式の Amcache インベントリ データベースに対応しているという意味ではありません。アーティファクト パーサーのクレートは分かれたままなので、別の保存形式への対応を個別に追加できます。

以前のフラットなパーサー名は、上記の「ソース + アーティファクト」形式のパスに置き換えられました。既存のパーサー オプションは、アーティファクト名の後にそのまま指定してください。`auto-parse` と既存のレジストリ サブコマンドの名前は変わりません。

## [Persistence Hunter](persistence-hunter.md) { #persistence-hunter }

`juntei persistence-hunter` は複数のソース形式にまたがってハンティングを行うため、トップレベルの分析コマンドになっています。`parse-registry persistence` による設定の完全なインベントリを、131 項目のチェック、許可/ブロックの分類、ペイロードのメタデータ、カバレッジ、タイムスタンプの相関で補完します。

## [グループ ポリシー分析](gpo-analysis.md) { #group-policy-analysis }

`juntei gpo-analysis -f <NTDS.DIT> -o <DIR>` は、ドメイン コントローラーのデータベースから、利用できる場合は SYSVOL と収集済みのコンピューターも使って、グループ ポリシーをオフラインで再構築します。GPO とその変更、リンク、アクセス許可、WMI フィルター、各 GPO の適用対象、SYSVOL フォルダー内の設定、および各コンピューターが適用したと記録している内容がわかります。

## [DPAPI](../artifacts/dpapi.md) { #dpapi }

`juntei parse-dpapi -d <DIR>` は、DPAPI のマスターキー、CREDHIST、資格情報マネージャーのファイル、Vault、Wi-Fi プロファイル、Chromium 系ブラウザの `Local State` ファイルにあるキーを、1 つのコマンドでまとめて読み取ります。保護された各項目を復号するには、そのマスターキーが必要だからです。キーがない場合は、暗号化されずに保存されている情報と、収集した `DPAPI_SYSTEM` で復号できるものを報告します。それ以外は `--password`、`--ntlm-hash`、`--pvk`、`--master-key`、`--dpapi-system` で復号できます。シークレットは `--reveal` を指定した場合にだけ書き込まれます。

## [イベントログのカービング](carve-evtx.md) { #event-log-carving }

`juntei carve-evtx -f <FILE> -o <RESULTS>` は、ログの消去や削除のあとに残ったイベントログのチャンクを、ディスクイメージ、空き領域、ページファイル、メモリイメージから復元し、Hayabusa 向けにチャネルごとに一つの `.evtx` ログを書き出します。NTFS のディスクイメージでは、現行ログのチャンクを除外し、削除されたログを `$MFT` から復元します。

## [YARAスキャン](yara-scan.md) { #yara-scan }

`juntei yara-scan -d <EVIDENCE> -o <RESULTS>` は、復元した隔離ペイロードや `$MFT` のレジデントデータを含む収集済みファイルを YARA ルールでスキャンします。既定では YARA Forge の Core パッケージをダウンロードします。`--ruleset extended` または `--ruleset full` でより広いパッケージを選択でき、`--rules <FILE_OR_DIRECTORY>` を指定するとローカルルールでオフラインスキャンができます。このスキャンはオプトインで、`auto-parse` とは別に実行します。

## トップレベルの使用法 { #top-level-usage }

```text
Usage: juntei <COMMAND>

Commands:
  auto-parse          Discover and parse Windows evidence
  carve-evtx          Carve event-log chunks from disk images and memory
  ese-recover         Write a recovered copy of a dirty ESE database (its transaction logs replayed)
  gpo-analysis        Reconstruct Group Policy from ntds.dit, SYSVOL and collected computers
  help                Print this message or the help of the given subcommand(s)
  mount               Mount a VHDX or E01 disk image read-only (FUSE)
  parse-dpapi         Parse and decrypt DPAPI master keys, credentials, vaults, Wi-Fi profiles and browser keys
  parse-ese           Parse ESE databases
  parse-file          Parse file artifacts
  parse-ntfs          Parse NTFS artifacts
  parse-registry      Parse registry hives
  parse-sqlite        Parse SQLite databases
  persistence-hunter  Hunt offline Windows persistence
  super-timeline      Build a forensic timeline (optionally sorted)
  yara-scan           Scan collected files with local or YARA Forge rules

Options:
  -h, --help     Print help
  -V, --version  Print version
```

ソース ページではコマンドの使用法を再現し、短い例を示しています。アーティファクト ガイドでは、証拠、出力フィールド、制限、および調査戦略について説明します。
