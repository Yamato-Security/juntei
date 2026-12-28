# 謝辞 { #acknowledgements }

Juntei が存在するのは、DFIR およびオープンソース コミュニティがパーサー、フォーマット調査、参照出力、仕様、およびテスト証拠を公開しているためです。以下のプロジェクトは、実装、検証、フィールドの命名、アナリストが期待する出力の参考になりました。ここに掲載されていても、そのコードが Juntei に組み込まれているとは限りません。ライセンスについては各プロジェクトを参照してください。

## Yamato Security が保守するパーサーの基盤 { #parser-foundations-maintained-by-yamato-security }

| Juntei の対象 | 保守しているパーサー | アップストリーム / 基盤 |
|---|---|---|
| Amcache | [ys-amcache-parser](https://github.com/Yamato-Security/ys-amcache-parser) | [Security Ronin amcache-forensic](https://github.com/SecurityRonin/amcache-forensic) |
| `$MFT` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (`mft` クレート) | [Omer Ben-Amram mft](https://github.com/omerbenamram/mft) |
| Prefetch | [ys-prefetch-parser](https://github.com/Yamato-Security/ys-prefetch-parser) | [ForensicRS frnsc-prefetch](https://github.com/ForensicRS/frnsc-prefetch) |
| USN ジャーナル | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (`usn` クレート) | [Sootmark usn](https://github.com/Sootmark/usn) |
| NTFS `$LogFile` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (`logfile` クレート) | [Sootmark ntfslog](https://github.com/Sootmark/ntfslog) |
| ディレクトリインデックス (`$I30`) | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (`mft` クレート、`i30` モジュール) | 下記に記載したインデックス スラックの研究 |
| NTFS `$Boot`, `$Secure:$SDS` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (`boot` および `secure` クレート) | Microsoft の MS-DTYP と、下記に記載した NTFS の研究 |
| SRUM、UAL / ESE | [ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) | [Sootmark srum](https://github.com/Sootmark/srum) および [ese](https://github.com/Sootmark/ese) |
| Web ブラウザー / SQLite | [ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) | [Sootmark browser](https://github.com/Sootmark/browser)、[sqlite](https://github.com/Sootmark/sqlite) および [plist](https://github.com/Sootmark/plist) |
| LNK | [ys-lnk-parser](https://github.com/Yamato-Security/ys-lnk-parser) | [Sootmark shell](https://github.com/Sootmark/shell) |
| Jump Lists | [ys-jump-lists-parser](https://github.com/Yamato-Security/ys-jump-lists-parser) | Sootmark shell の複合ファイルと Jump List の成果 |
| ShimCache | [ys-shimcache-parser](https://github.com/Yamato-Security/ys-shimcache-parser) | [Security Ronin shimcache-forensic](https://github.com/SecurityRonin/shimcache-forensic) |
| Defender | [ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser) | [Sootmark defender](https://github.com/Sootmark/defender) |
| Outlook | [ys-outlook-parser](https://github.com/Yamato-Security/ys-outlook-parser) | [Microsoft outlook-pst-rs](https://github.com/microsoft/outlook-pst-rs) |
| VHDX ディスク イメージ (`mount`, `auto-parse --vhdx`) | [ys-vhdx-parser](https://github.com/Yamato-Security/ys-vhdx-parser) (Security Ronin の `vhdx-core`) と [ntfs-core](https://github.com/SecurityRonin/ntfs-forensic) を [fuser](https://github.com/cberner/fuser) で提供 | Microsoft の MS-VHDX |
| E01 / Ex01 (`mount`, `auto-parse --e01`) | [ys-e01-parser](https://github.com/Yamato-Security/ys-e01-parser) | [ewf-image](https://github.com/ebrig/ewf-image) (Apache-2.0); [libewf](https://github.com/libyal/libewf) (EWF1/EWF2) |
| レジストリ | [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser) | 下記に記載したレジストリ形式と復元の研究 |

## 参照ツールと独立した検証 { #reference-tools-and-independent-validation }

- [WMI リポジトリ](artifacts/wmi-repository.md) — オフライン デコーダーの実装と検証には、ファイル形式の資料と独立した参照結果を使用しました。 [Joachim Metz, dtformats](https://github.com/libyal/dtformats/blob/main/documentation/WMI%20repository%20file%20format.asciidoc) · [Mandiant FLARE, python-cim](https://github.com/mandiant/flare-wmi/tree/master/python-cim) · [Sootmark WMI](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)
- Hexastrike による [**PyrsistenceSniper**](https://github.com/hexastrike/PyrsistenceSniper) は、ネイティブ Rust 実装の `persistence-hunter` コマンドに、永続化チェックのカタログ、既定の許可リスト、LOLBAS のスナップショット、参照となる動作を提供しました。同プロジェクトの MIT ライセンスと著作権表示は `THIRD_PARTY_NOTICES/PyrsistenceSniper-LICENSE.txt` に残しています。この Python プロジェクトは、オリジナルの [PersistenceSniper](https://github.com/last-byte/PersistenceSniper) から着想を得ています。系譜の全体については、[永続化ハンティングの謝辞](persistence-hunter/acknowledgements.md)を参照してください。

- Vincent Thiberville による [**Boreal**](https://github.com/vthib/boreal) は、`yara-scan` コマンドに組み込まれた YARA 互換の Rust エンジンです (MIT または Apache-2.0。ライセンス表示は `THIRD_PARTY_NOTICES/crates.txt` にあります)。
- YARAHQ の Florian Roth が管理する [**YARA Forge**](https://github.com/YARAHQ/yara-forge) は、`yara-scan` が要求時にダウンロードする Core、Extended、Full のルールパッケージをまとめています。ルールはそれぞれの作者の著作物であり、各自のライセンスに従います。Juntei はダウンロードしたソースを結果と一緒に保存します。
- Florian Roth と Thomas Patzke が考案し、SigmaHQ のコミュニティーが管理している [**Sigma**](https://github.com/SigmaHQ/sigma) は、`parse-file iis --sigma` と `auto-parse --sigma` が使うルールの形式です。同梱の [IIS ルール](https://github.com/Yamato-Security/iis-sigma-rules)は Kumade と共通で、SigmaHQ の Web サーバールールと、BLuef0x27、OffSeq、Lars Ostmann、Axon Consulting Services の成果を取り入れたルールを含みます。各ルールの出典は [IIS ルールの出典](https://github.com/Yamato-Security/juntei/blob/main/THIRD_PARTY_NOTICES/iis/README.md)に記載しています。ルールの評価には、Johannes Pohl の [**sigma-rust**](https://github.com/jopohl/sigma-rust) を Yamato Security が[フォークしたもの](https://github.com/Yamato-Security/sigma-rust)を使っており、相関ルールにも対応しています。
- Omer Ben-Amram の [**evtx**](https://github.com/omerbenamram/evtx) は、`persistence-hunter` の変更日時の元になるイベントログと、`carve-evtx` が復元したチャンク内のレコードを読み取ります。

- Maxim Suhanov の **regf 仕様** と **yarp** を、レジストリの構造、トランザクションログの再生、削除されたレコードの復元の参考にしました。同じく彼の **dfir_ntfs** は、INDX レコードとインデックススラックのカービングのリファレンスです。
- Harel Segev の **INDXRipper** も、インデックス スラックからファイル名をカービングする際のリファレンスです。
- **dfir_ntfs**、Joakim Schicht の **LogFileParser**、Stroz Friedberg の **ntfs-linker** を、`$LogFile` の検証と解釈の参考にしました。Velocidex の **go-ntfs** は、公開された NTFS のテスト証拠を提供しました。
- Joachim Metz の libyal プロジェクトの **libregf**、**libfsntfs**、**libscca**、**libfwsi**、**libesedb**、**libpff** は、詳細な形式の調査と、独立した解析のリファレンスを提供しています。
- Fox-IT の **dissect.esedb**、**dissect.ntfs**、**dissect.target** は、検証で使用した SRUM、UAL、`$Secure:$SDS`、SAM、Defender の独立した解釈を提供しました。
- Stroz Friedberg の **SIDR** と libyal の `esedbexport` を、Windows Search インデックスを独立に読み取った比較対象にしました。そのテーブルについては libyal の **esedb-kb** のノートを、レコード形式については Microsoft が公開している **Extensible Storage Engine** のソースを参考にしています。SQLite 形式のインデックスについては、Python の **sqlite3** モジュールと Fox-IT の **dissect.target** の `search` プラグインを独立した比較対象にしました。
- **The Sleuth Kit** の `fsstat` を、`mkntfs` で作成したボリュームの NTFS ブート セクターのリファレンスにしました。
- Eric Zimmerman のツールの一部を、比較に使うフィールド名と、調査担当者が期待する出力の基準にしました。
- **regipy**、**python-registry**、**Notatin**、**artemis** は、レジストリの実装、テスト、解釈の例を提供しました。
- **LnkParse3**、AbdulRhmanAlfaifi の **lnk_parser** と **jumplist_parser**、JLECmd は、LNK / Jump List の動作を独立に確認できる実装と、公開テスト ケースを提供しました。
- Security Ronin の **prefetch-forensic** と **forensicnomicon** プロジェクトは、Juntei が示す Prefetch / Amcache / ShimCache の重要な所見の参考になりました。
- **defender-dump** と dissect.target は、Defender の隔離データの構造と安全な取り出し方を理解するための、それぞれ独立した実装を提供しています。
- Orange Cyberdefense の **wddh-parser** は Defender の検出履歴の形式を明らかにし、そのサンプルには WMI が返した値が添えられています。Plaso の `windefender_history` パーサーと Velociraptor の `Windows.Applications.DefenderHistory` アーティファクトは、独立した参考実装となりました。
- Intrinsec の **mplog_parser** は、**CrowdStrike** と **artefacts.help** によるエントリの解説とともに、Defender の保護ログの参考資料となりました。DFIR Artifact Museum は公開ログを提供しました。
- **Plaso**、**Chainsaw**、**Velociraptor** は、複数のアーティファクトについて、パーサーの比較、テスト証拠、収集を前提とした参照動作を提供しました。
- Obsidian Forensics の **Hindsight** と Velocidex の **SQLiteHunter** の定義は、ブラウザーの閲覧履歴、ダウンロード、Cookie、フォーム入力履歴の参考資料となりました。
- **Plaso** の `windows_timeline` パーサー、Velocidex の **SQLiteHunter** の ActivitiesCache 定義、**dissect.target** の activitiescache プラグインは Windows タイムラインのデータベースの参考資料となりました。Plaso と dissect.database は、独立した読み取り結果として照合に使用しています。DFIR Artifact Museum は公開テスト データベースを提供しています。
- **dissect.target** の `cam` プラグインとそのテスト データベースは、Capability Access Manager のデータベースの参考資料となりました。
- **Plaso** の EventTranscript パーサーとそのテスト データベースは、診断データ (`EventTranscript.db`) の参考資料となりました。Plaso のテスト データベースは Juntei のテストに含まれています。
- **Plaso** の `windows_push_notification` パーサーと、Velocidex の **SQLiteHunter** の通知サービス定義、そして **Velociraptor** 向けの Zane Gittins の `Windows.Forensics.NotificationsDatabase` アーティファクトは、トースト、タイル、バッジのスキーマに関する Microsoft のドキュメントとともに、Windows の通知データベースの参考資料となりました。Plaso のテスト データベースは Juntei のテストに含まれています。
- Fox-IT の **dissect.database** は `ntds.dit` の Active Directory アカウントの独立した読み取り結果となり、Fortra の **impacket** の ESE リーダーは `link_table` の 2 つ目の読み取り結果となりました。dissect.database のテストは、GOAD ラボのドメイン コントローラーと AD LDS のデータベースを提供しています。
- Fortra の **impacket** (`dpapi` モジュールと `secretsdump`) は、DPAPI のマスターキー、CREDHIST、資格情報、Vault、Wi-Fi のキー、`DPAPI_SYSTEM` の独立した読み取り結果となりました。DPAPI と資格情報マネージャーの構造に関する Microsoft の文書は、形式の参考資料となりました。Chromium のアプリバインド暗号化について公開されている研究は、そのキーのフラグの参考資料となりました。
- Fox-IT の **dissect.database** の `certlog` ツールとそのテストに含まれる William Billaud の公開 CA データベース、Microsoft の [MS-CSRA](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/)、**Velociraptor** と **artemis** の CA データベースのリーダーは、AD CS の証明機関データベースの参考資料となりました。dissect.database と Python の **cryptography** パッケージは、独立した読み取り結果として照合に使用しています。SpecterOps の調査 *Certified Pre-Owned* は、ID の注記が探す証明書テンプレートの悪用について解説しています。
- **bohops** による .NET CLR 使用状況ログの改ざんに関する研究は、ランタイムが使用状況ログを書き込む条件と `NGenAssemblyUsageLog` 設定の参考資料となりました。
- AbdulRhman Alfaifi の **CryptnetURLCacheParser** と、`wincrypt.h` の URL キャッシュ構造体に関する Microsoft の文書は、CryptnetUrlCache の参考資料となりました。
- AboutDFIR に掲載された Andrew Rathbun の解説記事と同氏の **PCAParser**、**Sygnia** の研究、**Plaso** の PCA パーサーは、プログラム互換性アシスタントのログの参考資料となりました。DFIR Artifact Museum は公開ファイルを提供しています。
- **Plaso** の PowerShell トランスクリプト パーサーと、その英語とドイツ語のテスト用トランスクリプトは、PowerShell トランスクリプトの参考資料となりました。トランスクリプトを書き込む PowerShell のソース コードも参考にしています。
- **Plaso** の bash、zsh、fish の履歴パーサーとそのテスト ファイルは、シェルの履歴の参考資料となりました。履歴を書き込み、読み取る bash、zsh、fish、ksh93、CPython、libedit、Node.js のソース コードも参考にしています。
- **Plaso** の Windows ファイアウォール パーサーとそのテスト ログは、Microsoft によるログのフィールドの説明とともに、Windows ファイアウォールのログの参考資料となりました。plaso のテスト ログは Juntei のテストに含まれています。
- ogmini の **Notepad-State-Library** (MIT) とブログ記事は、AbdulRhman Alfaifi の解説記事 *Exploring Windows Artifacts: Notepad Files*、同氏の **notepad_parser** (MIT または Apache-2.0)、**Velociraptor** の `Windows.Forensics.NotepadParser` アーティファクトとともに、Windows 11 のメモ帳のタブとウィンドウのファイルの参考資料となりました。Notepad-State-Library と notepad_parser の公開テスト ファイルは Juntei のテストに含まれており、notepad_parser は独立した読み取り結果として照合に使用しています。
- Microsoft のタスク スケジューラのスキーマは、スケジュールされたタスクのファイルの参考資料となりました。DFIR Artifact Museum は、Windows 10 と Windows Server 2022 の公開タスク ファイルを提供しました。Microsoft の [MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18) の .JOB ファイル形式はタスク スケジューラ 1.0 の `.job` ファイルの参考資料となり、**Plaso** の `winjob` パーサーを 2 つ目の参考資料としました。Plaso のテスト ファイル `wintask.job` は Juntei のテストに含まれています。
- **Apache httpd**、**Nginx**、**Apache Tomcat** のドキュメントとソース コードは、Web サーバーのアクセスログの参考資料となりました。**Plaso** の Apache アクセスログ パーサーは、独立した読み取り結果として照合に使用しています。Plaso のテスト ファイル `apache_access.log` と、DFIR Artifact Museum の Nginx ログは Juntei のテストに含まれています。
- Abel Cheung の **rifiuti2** はごみ箱の `$I` ファイルの参考実装となりました。形式については libyal の **dtformats** の文書も参考にしています。
- Alexis Brignoni の **DLEAPP** は、AnyDesk のラボ ログを、期待される結果と、実測したエンコーディングおよび時刻の基準とともに提供しました。**Plaso** の TeamViewer パーサーとテスト ファイル、DFIR Artifact Museum にあるラボ ログの抜粋を含む Synacktiv の記事 *Legitimate RATs*、Fox-IT の **dissect.target** のリモートアクセス プラグインは、AnyDesk、TeamViewer、Splashtop、RustDesk のログの参考資料となりました。JPCERT/CC とトレンドマイクロによる、ランサムウェア攻撃で悪用された正規ツールの JSAC 2023 の分析は、日本語環境のコンピューターでの Atera のコマンド ログを示しました。
- Mandiant の **BitsParser** (Apache-2.0) と ANSSI の **bits_parser** (MIT) は、BITS キューのジョブとファイルのレコードの参考資料となりました。BitsParser は `qmgr.db` の独立した読み取り結果にもなり、Fox-IT の **dissect.esedb** は、比較のために作成した 2 つ目のデコードで行を読み取りました。
- ANSSI の **bmc-tools** と、その形式に関する CERT-FR の文書、BSI の **RdpCacheStitcher**、**Velociraptor** の RDPCache アーティファクト、**dissect.target** の RDP キャッシュ プラグインは、RDP ビットマップキャッシュの参考となりました。**FreeRDP** の永続ビットマップキャッシュとインターリーブ RLE デコーダーも参考にしています。
- Joachim Metz による Windows エクスプローラーのサムネイルキャッシュ形式の **libwtcdb** ドキュメント、Eric Kutcher の **Thumbcache Viewer**、Fox-IT の **dissect.thumbcache** は、サムネイルキャッシュの参考となりました。dissect.thumbcache は独立した読み取り結果にもなりました。Yogesh Khatri の研究は、本人の **Velociraptor** の ThumbCache アーティファクトで公開されており、コンピューター自身のディスク以外にあるファイルの識別子を説明しています。DFIR Artifact Museum は公開されている Windows 10 と 11 のキャッシュを、dfirlabs の Greendale specimens は Windows 7 のキャッシュとその Windows Search のインデックスを提供しました。

## 仕様と研究 { #specifications-and-research }

シェル リンク、複合バイナリ ファイル、NTFS/SAM プロトコル、レジストリ/サービス/タスクの構造、リモート デスクトップ プロトコルに関する Open Specifications と API ドキュメントを公開してくださった Microsoft に感謝します。また、これらのアーティファクトを実務者が理解できるようにした、AppCompatCache、Amcache、SRUM、Prefetch、レジストリ、NTFS のフォレンジック研究の著者の皆様にも感謝します。

グループ ポリシーの分析は、Microsoft の [MS-ADTS](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-adts/)、[MS-DRSR](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-drsr/)、[MS-GPOL](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/)、[MS-GPPREF](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gppref/)、[MS-GPREG](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpreg/) に従っています。

## テスト証拠 { #test-evidence }

Andrew Rathbun の [DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum)、NIST CFReDS、Plaso、rifiuti2、Regipy、Artemis、Orange Cyberdefense の wddh-parser、パーサーのテスト リポジトリ、その他の適切にライセンスされたコレクションの公開証拠のおかげで、実際の Windows データを使った回帰テストができます。Juntei は、同梱するテスト ファイルの横に出典とライセンスの注記を置いています。ドメイン コントローラーのデータベースは James Smith の [The Case of the Stolen Szechuan Sauce](https://dfirmadness.com/the-stolen-szechuan-sauce/) のもので、DFIR Artifact Museum が本人の許可を得て再配布しています。

## 貢献者 { #contributors }

Juntei と Yamato Security のパーサーに貢献してくださった方、レビューしてくださった方、問題を報告してくださった方、エッジ ケースを提供してくださったユーザーの皆様に感謝します。現在の貢献者は、GitHub の [Juntei 貢献者ページ](https://github.com/Yamato-Security/juntei/graphs/contributors)に掲載されています。

## ライセンス { #license }

Juntei は [Reciprocal Public License 1.5](https://github.com/Yamato-Security/juntei/blob/main/LICENSE) (RPL-1.5) で公開されており、著作権は Shirofune Security Co., Ltd. が保有しています。ソース コードは、バージョン 1.0.0 より前は AGPLv3 で公開されていました。Juntei のビルドに使っているクレートや、その他のサードパーティのコードとデータのライセンスは、[`THIRD_PARTY_NOTICES`](https://github.com/Yamato-Security/juntei/tree/main/THIRD_PARTY_NOTICES) にあります。
