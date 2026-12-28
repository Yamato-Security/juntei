# アーティファクトガイド { #artifact-guide }

[**72 分類、計 295 種類のアーティファクト**](../overview/supported-evidence.md#individual-artifacts)

Windows は、ファイル システム、レジストリ、互換性データベース、ユーザー インターフェイスの履歴、リソース使用量の記録、セキュリティ製品に、互いに重なり合う痕跡を残します。Juntei はこれらのソースを解析しますが、それぞれのソースが何を意味するかは調査者が解釈する必要があります。

## 調査の問いからアーティファクトを選ぶ { #choose-an-artifact-by-question }

| 調査の問い | 最初に見るもの | 裏付けに使うもの |
|---|---|---|
| このコンピューターにスタートアップスクリプトを配布した可能性があるポリシーはどれですか? | [レジストリに残るグループポリシーの状態](group-policy.md#registry) | [グループポリシーのファイル](group-policy.md#files)、[Prefetch](prefetch.md) |
| 保存されたのはどの PowerShell コマンドラインですか？ | [PowerShell 履歴](powershell-history.md) | PowerShell イベントログ、プロセステレメトリ、Prefetch |
| PowerShell セッションで何が実行され、何が表示されましたか？ | [PowerShell トランスクリプト](powershell-transcripts.md) | [PowerShell 履歴](powershell-history.md)、PowerShell イベントログ、プロセステレメトリ |
| Git Bash、WSL ディストリビューション、Python や Node.js のプロンプトで何が入力されましたか？ | [Unix シェルと REPL の履歴](shell-history.md) | [PowerShell 履歴](powershell-history.md)、プロセス作成イベント、[Prefetch](prefetch.md)、`$MFT` と USN ジャーナル |
| この実行可能ファイルは実行されましたか? | [Prefetch](prefetch.md) | [ShimCache](shimcache.md)、[SRUM](srum.md)、イベント ログ |
| Windows 11 でユーザーがプログラムを最後に起動したのはいつで、そのプログラムはクラッシュしましたか? | [プログラム互換性アシスタントのログ](pca.md) | [Amcache](amcache.md)、[Prefetch](prefetch.md)、[BAM](bam.md) |
| 各アカウントでどの .NET Framework プログラムが実行され、どのライブラリを読み込みましたか? | [.NET CLR 使用状況ログ](clr-usage-logs.md) | [Prefetch](prefetch.md)、[Amcache](amcache.md)、プロセス作成イベント、`$MFT` と USN ジャーナル |
| このファイルは存在したことがありますか? | [Amcache](amcache.md)、[$MFT](mft.md) | [USN ジャーナル](usn-journal.md)、[$I30](i30.md)、[Windows Search のインデックス](windows-search.md)、ShimCache |
| このコンピューターにはどのファイル、電子メール、ページがあり、ドキュメントには何が書かれていましたか? | [Windows Search のインデックス](windows-search.md) | [$MFT](mft.md)、[USN ジャーナル](usn-journal.md)、[Outlook](outlook.md)、[Web ブラウザ](browser.md) |
| ユーザーが閲覧した画像、動画、ドキュメントは、削除された後でも、どのような見た目だったかわかりますか? | [サムネイルキャッシュ](thumbcache.md) | [Windows Search のインデックス](windows-search.md)、[ごみ箱](recycle-bin.md)、[$MFT](mft.md)、[USN ジャーナル](usn-journal.md) |
| ファイルが作成、名前変更、または削除されたのはいつですか? | [USN ジャーナル](usn-journal.md) | [$MFT](mft.md)、[$I30](i30.md)、Defender 隔離 |
| ユーザーはいつ、何をごみ箱に移動しましたか? | [ごみ箱](recycle-bin.md) | [USN ジャーナル](usn-journal.md)、[$MFT](mft.md)、[LNK](lnk.md)、[ジャンプ リスト](jump-lists.md) |
| メタデータが変更される前に存在していた名前またはタイムスタンプは何ですか? | [$LogFile](logfile.md) | [$MFT](mft.md)、[USN ジャーナル](usn-journal.md)、[$I30](i30.md) |
| ファイルの所有者は誰で、ファイルを変更できるのは誰ですか? | [$Secure:$SDS](secure-sds.md) と [$MFT](mft.md) | [SAM](sam.md)、セキュリティ イベント ログ |
| ショートカットまたは Prefetch ファイルのターゲットはどのボリュームにありましたか? | [$Boot](boot.md) | [LNK](lnk.md)、[Prefetch](prefetch.md)、[USB デバイス](usb.md) |
| ユーザーは何を開きましたか? | [Jump Lists](jump-lists.md)、[LNK](lnk.md)、[RecentDocs](recentdocs.md) | [Windows タイムライン](activities-cache.md)、SRUM、Prefetch |
| メモ帳で入力され、保存されなかったテキストは何ですか? メモ帳ではどのファイルが開かれていましたか? | [メモ帳のタブ](notepad-tabs.md) | [Jump Lists](jump-lists.md)、[LNK](lnk.md)、[RecentDocs](recentdocs.md)、`$MFT` と USN ジャーナル |
| ユーザーはどのプログラムとファイルを開き、プログラムをどのくらいの時間使用しましたか? | [Windows タイムライン](activities-cache.md) | [Prefetch](prefetch.md)、[UserAssist](userassist.md)、[Jump Lists](jump-lists.md)、[LNK](lnk.md) |
| どのプログラムがいつカメラ、マイク、位置情報を使用しましたか? | [Capability Access Manager](capability-access.md) | [Prefetch](prefetch.md)、[Amcache](amcache.md)、[BAM](bam.md)、プロセス作成イベント |
| 使用されたアプリ、デバイス、ページについて、Windows の診断データには何が記録されましたか? | [診断データ](event-transcript.md) | [Web ブラウザ](browser.md)、[Windows タイムライン](activities-cache.md)、[SRUM](srum.md)、イベントログ |
| プログラムが大量のデータを転送しましたか? | [SRUM](srum.md) | ファイアウォール、プロキシ、DNS、パケットまたは EDR テレメトリ |
| ユーザーはどの Web サイトを閲覧し、何をダウンロードしましたか? | [Web ブラウザ](browser.md)、[Internet Explorer と従来の Edge](webcache.md) | プロキシと DNS のログ、`$MFT` と USN ジャーナル、Defender、SRUM |
| ファイアウォールは、どのアドレスからどのポートへの接続を許可またはブロックしましたか? | [Windows ファイアウォールのログ](firewall.md) | Security 5156 と 5157 のイベント、[SRUM](srum.md)、[ネットワーク](networks.md)、プロキシと DNS のログ、リモート コンピューターのログ |
| `certutil` や Windows は URL から何をダウンロードしましたか。そのファイルはまだキャッシュに残っていますか? | [CryptnetUrlCache](cryptnet-url-cache.md) | [Prefetch](prefetch.md)、プロセス作成イベント、プロキシと DNS のログ、`$MFT` と USN ジャーナル |
| プログラムが BITS でダウンロードまたはアップロードのキューに入れたものは何ですか。ジョブが終了すると何が実行されますか? | [BITS ジョブ](bits.md) | BITS-Client のイベント ログ、プロセス作成イベント、[Prefetch](prefetch.md)、`$MFT` と USN ジャーナル、プロキシのログ |
| ユーザーは誰と電子メールをやり取りし、何が添付されていましたか? | [Outlook](outlook.md) | メール サーバーとゲートウェイのログ、`$MFT` と USN ジャーナル、Defender、LNK と Jump Lists |
| どのアプリが通知を表示し、メッセージ、アラート、リマインダーには何が書かれていましたか? | [Windows の通知](notifications.md) | アプリ自体のデータ、[SRUM](srum.md)、[Outlook](outlook.md)、[Web ブラウザ](browser.md) |
| IIS に届いた Web リクエストと、HTTP.sys に拒否された Web リクエストはどれですか? | [IIS W3C ログと HTTPERR ログ](../commands/execution.md#parse-file-iis) | Web アプリケーションのログとプロセス作成イベント |
| Apache、Nginx、Tomcat のサーバーにどのリクエストが届きましたか。攻撃のように見えるものはありましたか? | [Web アクセスログ](web-access-logs.md) | Web アプリケーションのログ、Web ルートにあるファイル (`$MFT` と USN ジャーナル)、プロセス作成イベント |
| このサーバーを利用したのはどのクライアントとアカウントで、それはどの日ですか? | [ユーザーアクセスログ (UAL)](ual.md) | セキュリティ イベント ログ、SMB と RDP のログ、ファイアウォール ログ |
| AnyDesk、TeamViewer、Splashtop、RustDesk、Atera、ScreenConnect で接続したのは誰で、どこから接続し、何を転送または実行しましたか? | [リモートアクセスツールのログ](remote-access-logs.md) | サービスの作成とログオンのイベント、[Prefetch](prefetch.md)、[Amcache](amcache.md)、ファイアウォールとプロキシのログ |
| ユーザーはリモート デスクトップで接続したコンピューター上で何を見ましたか? | [RDP ビットマップキャッシュ](rdp-cache.md) | [リモートアクセス (ユーザー側)](remote-access.md)、[Jump Lists](jump-lists.md)、接続先コンピューターのログオン イベントと [UAL](ual.md) |
| どのドメイン アカウントが作成または削除されたり、特権グループに追加されたりしましたか? 委任が可能なアカウントはどれですか? | [Active Directory のアカウント](ntds.md) | ドメイン コントローラーのセキュリティ イベント ログ (4720、4726、4728、4732、4756)、[Active Directory のグループ ポリシー](group-policy-ad.md) |
| GPO がタスク、スクリプト、管理者を多数のコンピューターに配布しましたか? 配布先はどのコンピューターですか? | [Active Directory のグループ ポリシー](group-policy-ad.md) | コンピューターのグループ ポリシーのイベント ログ、[タスクスケジューラキャッシュ](taskcache.md)、[サービス](services.md)、[SAM](sam.md) |
| 永続化が設定されていましたか? | [サービス](services.md)、[TaskCache](taskcache.md)、[レジストリ](registry.md) | イベントログ、Prefetch、`$MFT` |
| どのスケジュールされたタスクが登録されていて、それぞれ何を、どのアカウントで、いつ実行しますか? `.job` のタスクが最後に実行されたのはいつですか? | [スケジュールされたタスクのファイル](scheduled-tasks.md) | [TaskCache](taskcache.md)、タスク スケジューラとセキュリティのイベント ログ、[Prefetch](prefetch.md) |
| どのようなイベントをきっかけに、どのコマンドやスクリプトを実行する設定になっていたか？ | [WMI リポジトリ](wmi-repository.md) | WMI-Activity, Sysmon 19–21, Security 4688 |
| Defender は何を検出し、どう対処しましたか? | [Defender の検出履歴](defender-history.md) | [Defender 隔離](defender-quarantine.md)、イベント ログ |
| Defender はどのプログラムをスキャンし、どのコマンドラインとファイルを報告しましたか? | [Defender の保護ログ](defender-logs.md) | [Defender の検出履歴](defender-history.md)、[Prefetch](prefetch.md)、イベント ログ |
| Defender は何を削除しましたか? | [Defender 隔離](defender-quarantine.md) | イベント ログ、`$MFT`、USN ジャーナル |
| ローカルアカウントは追加または変更されましたか? | [SAM](sam.md) | セキュリティ イベント ログとレジストリ トランザクション履歴 |
| ユーザーはどのサーバーやサイトの資格情報を保存しましたか? コンピューターはどの Wi-Fi ネットワークを知っていましたか? | [DPAPI の資格情報とキー](dpapi.md) | ログオン イベント (4624 と、明示的な資格情報を使ったログオンの 4648)、[リモートアクセス (ユーザー側)](remote-access.md)、[ネットワーク](networks.md)、[LSA シークレット](lsa-secrets.md) |
| CA から証明書を取得したのは誰で、どの ID の証明書ですか? その証明書で別のユーザーとしてログオンできますか? | [AD CS 証明機関データベース](certlog.md) | ドメイン コントローラーのセキュリティ イベント ログ (証明書のフィールドを含むイベント 4768)、CA の監査イベント、[UAL](ual.md) |

## フィールドより先に注意点を読む { #read-warnings-before-fields }

どのアーティファクト ページも同じ順序で構成されています。

1. **何であるか**、およびどのような問いに答えられるか。
2. **どこにあるか**、および収集がそれにどう影響するか。
3. **何を証明し、何を証明しないか。**
4. Juntei で**解析する方法**。
5. **すべての出力フィールドの読み方。**
6. 独立した証拠と**関連付ける方法**。
7. 低レベルの調査のための**さらに詳しい情報**。

!!! danger "異常なレコードだけで悪意があると判断しないでください"
    Juntei は解析者が解釈するための証拠を出力します。Persistence Hunter のチェックは引き続き利用できますが、スタートアップ設定は正規の管理作業による場合もあります。悪意があると判断する前に、状況と独立した証拠で裏付けてください。
