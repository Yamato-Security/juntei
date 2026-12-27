# 証拠の収集 { #collecting-evidence }

Juntei は Windows から収集済みのファイルを解析します。信頼できる取得ツールを使用し、可能な限り元のメタデータを保存してください。

[auto-parse --vhdx](../commands/auto-parse.md#vhdx-disk-images): Linux / macOS / Windows.

[auto-parse --e01](../commands/auto-parse.md#e01-and-ex01-disk-images): Linux / macOS / Windows.

## 主な保存場所 { #common-locations }

| アーティファクト | 一般的な場所 |
|---|---|
| Amcache | `C:\Windows\AppCompat\Programs\Amcache.hve` |
| `$MFT` | NTFS ボリューム メタデータ ファイル `C:\$MFT` |
| `$LogFile` | NTFS ボリューム メタデータ ファイル `C:\$LogFile` |
| Prefetch | `C:\Windows\Prefetch\*.pf` |
| USN ジャーナル | NTFS メタデータ ストリーム `C:\$Extend\$UsnJrnl:$J` |
| SRUM | `C:\Windows\System32\sru\SRUDB.dat` |
| ユーザーアクセスログ (Windows Server) | `C:\Windows\System32\LogFiles\Sum\` |
| Internet Explorer と従来の Edge (WebCache) | `%LOCALAPPDATA%\Microsoft\Windows\WebCache\` |
| Windows Search のインデックス | `C:\ProgramData\Microsoft\Search\Data\Applications\Windows\Windows.edb` (Windows 7 から 11 21H2 まで。22H2 以降は `Windows.db` と `Windows-gather.db`) |
| Windows タイムライン | `%LOCALAPPDATA%\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db` と、その `-wal` ファイルおよび `-shm` ファイル |
| Windows の通知 | `%LOCALAPPDATA%\Microsoft\Windows\Notifications\wpndatabase.db` と、その `-wal` ファイルおよび `-shm` ファイル |
| Outlook | `%LOCALAPPDATA%\Microsoft\Outlook\*.ost`、`%USERPROFILE%\Documents\Outlook Files\*.pst` (Outlook 2010 より前は `%LOCALAPPDATA%\Microsoft\Outlook\*.pst`)、`%APPDATA%\Microsoft\Templates\*.oft`、および保存先にある `.msg` ファイル |
| Web ブラウザ | `%LOCALAPPDATA%\Google\Chrome\User Data\`、`%LOCALAPPDATA%\Microsoft\Edge\User Data\`、`%APPDATA%\Mozilla\Firefox\Profiles\`、およびその他のブラウザのプロファイル フォルダー |
| LNK / Recent | `%APPDATA%\Microsoft\Windows\Recent\*.lnk` およびその他のユーザー/システムの場所 |
| Jump Lists | `%APPDATA%\Microsoft\Windows\Recent\AutomaticDestinations` および `CustomDestinations` |
| RDP ビットマップキャッシュ | `%LOCALAPPDATA%\Microsoft\Terminal Server Client\Cache\` |
| ごみ箱 | すべてのボリュームの `$Recycle.Bin\<SID>\$I*` と `$R*` |
| ShimCache | `SYSTEM` ハイブ: `...\Session Manager\AppCompatCache\AppCompatCache` |
| Defender 隔離 | `C:\ProgramData\Microsoft\Windows Defender\Quarantine` |
| Active Directory データベース (ドメイン コントローラー) | `C:\Windows\NTDS\ntds.dit` と `edb*.log`、`edb.chk` |
| SYSVOL (ドメイン コントローラー) | `C:\Windows\SYSVOL\domain\Policies\` (移行済みのドメインでは `SYSVOL_DFSR`) |
| グループ ポリシーのキャッシュとローカル ポリシー | `C:\Windows\System32\GroupPolicy\` |
| コンピューターのレジストリ | `C:\Windows\System32\config\SYSTEM`、`SOFTWARE`、`SAM`、`SECURITY` |
| ユーザーのレジストリ | `%USERPROFILE%\NTUSER.DAT`、`%LOCALAPPDATA%\Microsoft\Windows\UsrClass.dat` |

## 一緒に収集すべきファイル { #files-that-must-travel-together }

以下の ESE データベースについては、既定でトランザクションログの再生をメモリ上で試みます。各データベースと一緒に、対応する一連のログとチェックポイントを漏れなく収集してください。再生できない場合、Juntei は理由を表示し、元のデータベースをそのまま読み取ります。最新の変更が反映されているかを判断する前に、再生結果を確認してください。

- レジストリ ハイブは、隣にある `.LOG`、`.LOG1`、`.LOG2` ファイルと一緒に収集します。ハイブがダーティな場合、Juntei はレジストリ コマンドと ShimCache の解析でこれらのログを再生できます。
- SRUM の `SRUDB.dat` は、隣にあるトランザクション ログ `SRU*.log` と `SRU.chk` と一緒に収集します。データベースがダーティな場合、Juntei はログをメモリ上で再生します。ログがなければ、ログにしか存在しないレコードは取得できません。
- 可能な場合は、`$Extend/$J` と一緒に `$MFT` も収集します。USN レコードには完全なパスではなく親ファイルの参照が保存されているため、MFT があるとパスを解決しやすくなります。
- `$LogFile` は、同じボリュームの `$MFT` とできるだけ近いタイミングで収集します。`$LogFile` はすぐに先頭に戻って上書きされるため、収集が遅れると、それ以前の REDO/UNDO レコードがすべて失われることがあります。
- アカウント名と Wi-Fi プロファイル名を解決できるように、SRUM は同じコンピューターの `SOFTWARE` ハイブと一緒に収集します。
- ユーザーアクセスログの `Sum` ディレクトリ全体を収集します。`SystemIdentity.mdb` には役割の名前と、年ごとの `{GUID}.mdb` データベースの一覧が記録されています。SRUM と同様に、Juntei はダーティなデータベースの隣にあるトランザクション ログ `Svc*.log` と `Svc.chk` を再生します。
- ブラウザのデータベースは、隣にある `-wal` ファイル (`places.sqlite-wal`、`cookies.sqlite-wal`) と一緒に収集します。最新の変更と、削除済みエントリの復元元となる古いバージョンのページは、ブラウザがチェックポイントを行うまでそこにしか存在しません。
- `ActivitiesCache.db` は、隣にある `ActivitiesCache.db-wal` ファイルと一緒に収集します。サービスは最新のアクティビティを `-wal` ファイルに保持します。Windows 11 では、すべてのテーブルがこのファイルにあり、データベース ファイル自体は空のページだけということもあります。
- `wpndatabase.db` は、隣にある `wpndatabase.db-wal` ファイルと一緒に収集します。最新の通知と、削除された通知を復元する元になる古いバージョンのページは、SQLite がログをデータベースにコピーするまで `-wal` ファイルに残ります。このコピーは、既定ではログが約 1,000 ページになった時点で行われます。
- `WebCache` フォルダー全体を収集します。Windows はユーザーがログオンしている間 `WebCacheV01.dat` を開いたままにしており、その最新の変更は `V01*.log` トランザクション ログにしか存在しません。Juntei はこのログをメモリ上で再生します。
- Windows Search の `Applications\Windows` フォルダー全体を、イメージまたはボリューム シャドウ コピーから収集するか、`WSearch` サービスを停止してから収集します。サービスの実行中 `Windows.edb` は開かれたままで、その最新の変更は `MSS*.log` トランザクション ログにしか存在しません。Juntei はこのログをメモリ上で再生します。Windows 11 22H2 以降では、`Windows.db` と `Windows-gather.db` の最新の変更はそれぞれの `-wal` ファイルにあり、Juntei はこれを読み取ります。これらのファイルも収集してください。
- Outlook の OST と PST ファイルは、Outlook を終了した状態で収集するか、ディスク イメージまたはボリューム シャドウ コピーから収集します。Outlook は実行中これらのファイルを開いたままにします。既定のフォルダー以外にある PST も探してください。ユーザーがアーカイブを他のフォルダー、ドライブ、ファイル共有に移していることがあります。
- Entries、ResourceData、Resources を照合できるように、Defender の `Quarantine` ツリー全体を収集します。
- ドメイン コントローラーの NTDS フォルダー全体 (`ntds.dit`、すべての `edb*.log`、`edb.chk`) を同じ時点で収集し、同じドメイン コントローラーから SYSVOL も収集します。データベースの最新の変更はログにしか存在しないことがあります。Juntei はログをメモリ上で再生します。[ダーティなデータベース](../commands/gpo-analysis.md#a-dirty-database) を参照してください。

## ライブシステムに関する注意事項 { #live-system-cautions }

開いているファイルはコピー中に変更される可能性があります。レジストリ ハイブと ESE データベースは、内部的にダーティな状態である可能性があります。ShimCache は、メモリ上の最新のエントリをシャットダウンまで書き出さないことがあります。通常のファイル コピーよりも、ボリューム スナップショットまたは RAW アクセスを使用するフォレンジック収集ツールの方が適しています。

## 安全性 { #safety }

証拠には、マルウェア、エクスプロイト サンプル、悪意のある LNK ファイル、スプレッドシートの数式テキストが含まれる可能性があります。分離されたシステムで分析し、復元されたストリームを実行せず、危険なコンテンツを処理する場合にのみ `--extract` を使用してください。手を加えていない元の証拠は、別に保管してください。
