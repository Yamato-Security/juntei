# 謝辞 { #acknowledgements }

Juntei が存在するのは、DFIR およびオープンソース コミュニティがパーサー、フォーマット調査、参照出力、仕様、およびテスト証拠を公開しているためです。以下のプロジェクトでは、実装、検証、フィールドの命名、または予想されるアナリストの出力について説明します。リストに掲載されていることは、そのコードが Juntei に埋め込まれていることを意味するものではありません。ライセンスについては各プロジェクトを参照してください。

## Yamato Security によって維持されるパーサーの基盤 { #parser-foundations-maintained-by-yamato-security }

| Junteiエリア | 保守されたパーサー | 上流・基礎 |
|---|---|---|
| Amcache | [ys-amcache-parser](https://github.com/Yamato-Security/ys-amcache-parser) | [Security Ronin amcache-forensic](https://github.com/SecurityRonin/amcache-forensic) |
| `$MFT` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (`mft` クレート) | [オマー・ベン・アムラム mft](https://github.com/omerbenamram/mft) |
| Prefetch | [ys-プリフェッチ-パーサー](https://github.com/Yamato-Security/ys-prefetch-parser) | [ForensicRS frnsc-prefetch](https://github.com/ForensicRS/frnsc-prefetch) |
| USN ジャーナル | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (`usn` クレート) | [Sootmark usn](https://github.com/Sootmark/usn) |
| NTFS `$LogFile` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (`logfile` クレート) | [Sootmark ntfslog](https://github.com/Sootmark/ntfslog) |
| ディレクトリインデックス (`$I30`) | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (`mft` クレート、`i30` モジュール) | 指数スラックに関する研究のクレジットは以下の通り |
| NTFS `$Boot`, `$Secure:$SDS` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (`boot` および `secure` クレート) | Microsoft の MS-DTYP および NTFS の研究は以下にクレジットされています |
| SRUM、UAL / ESE | [ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) | [Sootmark srum](https://github.com/Sootmark/srum) および [ese](https://github.com/Sootmark/ese) |
| Web ブラウザ / SQLite | [ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) | [Sootmark browser](https://github.com/Sootmark/browser)、[sqlite](https://github.com/Sootmark/sqlite) および [plist](https://github.com/Sootmark/plist) |
| LNK | [ys-lnk-parser](https://github.com/Yamato-Security/ys-lnk-parser) | [Sootmark シェル](https://github.com/Sootmark/shell) |
| Jump Lists | [ys-ジャンプリスト-パーサー](https://github.com/Yamato-Security/ys-jump-lists-parser) | Sootmark シェル複合ファイルとジャンプ リストが機能する |
| ShimCache | [ys-shimcache-parser](https://github.com/Yamato-Security/ys-shimcache-parser) | [セキュリティ Ronin shimcache-forensic](https://github.com/SecurityRonin/shimcache-forensic) |
| Defender | [ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser) | [コートマークディフェンダー](https://github.com/Sootmark/defender) |
| Outlook | [ys-outlook-parser](https://github.com/Yamato-Security/ys-outlook-parser) | [Microsoft outlook-pst-rs](https://github.com/microsoft/outlook-pst-rs) |
| VHDX ディスクイメージ (`mount`, `auto-parse --vhdx`) | [ys-vhdx-parser](https://github.com/Yamato-Security/ys-vhdx-parser) (Security Ronin `vhdx-core`) と [ntfs-core](https://github.com/SecurityRonin/ntfs-forensic)、[fuser](https://github.com/cberner/fuser) で提供 | Microsoft の MS-VHDX |
| E01 / Ex01 (`mount`, `auto-parse --e01`) | [ys-e01-parser](https://github.com/Yamato-Security/ys-e01-parser) | [ewf-image](https://github.com/ebrig/ewf-image) (Apache-2.0); [libewf](https://github.com/libyal/libewf) (EWF1/EWF2) |
| レジストリ | [ys-レジストリ-パーサー](https://github.com/Yamato-Security/ys-registry-parser) | レジストリ形式と回復に関する研究のクレジットは以下に記載されています |

## 参照ツールと独立した検証 { #reference-tools-and-independent-validation }

- Hexastrike による [**PyrsistenceSniper**](https://github.com/hexastrike/PyrsistenceSniper) は、永続性チェック カタログ、デフォルトのホワイトリスト、LOLBAS スナップショット、およびネイティブ Rust `persistence-hunter` コマンドの参照動作を提供しました。 MIT ライセンスと著作権表示は `THIRD_PARTY_NOTICES/PyrsistenceSniper-LICENSE.txt` に保持されます。オリジナルの [PersistenceSniper](https://github.com/last-byte/PersistenceSniper) は、Python プロジェクトにインスピレーションを与えました。完全な系統については、[永続性確認](persistence-hunter/acknowledgements.md)を参照してください。

- Vincent Thiberville による [**Boreal**](https://github.com/vthib/boreal) は、`yara-scan` コマンドに組み込まれた YARA 互換の Rust エンジンです（MIT または Apache-2.0。表示は `THIRD_PARTY_NOTICES/crates.txt` にあります）。
- YARAHQ の Florian Roth が管理する [**YARA Forge**](https://github.com/YARAHQ/yara-forge) は、`yara-scan` が要求時にダウンロードする Core、Extended、Full のルールパッケージをまとめています。ルールはそれぞれの作者の著作物であり、各自のライセンスに従います。Juntei はダウンロードしたソースを結果と一緒に保存します。
- Florian Roth と Thomas Patzke が考案し、SigmaHQ のコミュニティーが管理している [**Sigma**](https://github.com/SigmaHQ/sigma) は、`parse-file iis --sigma` と `auto-parse --sigma` が使うルールの形式です。同梱の [IIS ルール](https://github.com/Yamato-Security/iis-sigma-rules)は Kumade と共通で、SigmaHQ の Web サーバールールと、BLuef0x27、OffSeq、Lars Ostmann、Axon Consulting Services の成果を取り入れたルールを含みます。各ルールの出典は [IIS ルールの出典](https://github.com/Yamato-Security/juntei/blob/main/THIRD_PARTY_NOTICES/iis/README.md)に記載しています。ルールの評価には、Johannes Pohl の [**sigma-rust**](https://github.com/jopohl/sigma-rust) を Yamato Security が[フォークしたもの](https://github.com/Yamato-Security/sigma-rust)を使っており、相関ルールにも対応しています。
- Omer Ben-Amram の [**evtx**](https://github.com/omerbenamram/evtx) は、`persistence-hunter` の変更日時の元になるイベントログと、`carve-evtx` が復元したチャンク内のレコードを読み取ります。

- Maxim Suhanov の **regf 仕様** と **yarp** を、レジストリの構造、トランザクションログの再生、削除されたレコードの復元の参考にしました。同じく彼の **dfir_ntfs** は、INDX レコードとインデックススラックのカービングのリファレンスです。
- Harel Segev の **INDXRipper** は、インデックス スラックからファイル名を切り出すためのさらなる参考資料です。
- **dfir_ntfs**、Joakim Schicht の **LogFileParser**、Stroz Friedberg の **ntfs-linker** を、`$LogFile` の検証と解釈の参考にしました。Velocidex の **go-ntfs** は、公開された NTFS のテスト証拠を提供しました。
- Joachim Metz の libyal プロジェクトの **libregf**、**libfsntfs**、**libscca**、**libfwsi**、**libesedb**、**libpff** は、詳細な形式の調査と、独立した解析のリファレンスを提供しています。
- Fox-IT の **dissect.esedb**、**dissect.ntfs**、**dissect.target** は、検証で使用した SRUM、UAL、`$Secure:$SDS`、SAM、Defender の独立した解釈を提供しました。
- Stroz Friedberg の **SIDR** と libyal の `esedbexport` は、Windows Search のインデックスの独立した読み取り結果となりました。また、そのテーブルについては libyal の **esedb-kb** のノートを、レコード形式については Microsoft が公開している **Extensible Storage Engine** のソースを参考にしています。Python の **sqlite3** モジュールと Fox-IT の **dissect.target** の `search` プラグインは、その SQLite 形式の独立した読み取り結果となりました。
- **Sleuth Kit** の `fsstat` は、`mkntfs` で作成されたボリュームの NTFS ブート セクターのリファレンスでした。
- Eric Zimmerman のツールの一部は、比較に使用されるフィールド名と検査者の期待値を確立しました。
- **regipy**、**python-registry**、**Notatin**、および **artemis** が提供するレジストリ実装、テスト、またはサンプル解釈。
- **LnkParse3**、AbdulRhmanAlfaifi の **lnk_parser** および **jumplist_parser**、および JLECmd は独立して提供されますLNK/ジャンプ リストの動作と公開テスト ケース。
- Security Ronin の **prefetch-forensic** および **forensicnomicon** プロジェクトは、Juntei の高価値 Prefetch/Amcache/ShimCache を通知しました。観察。
- **defender-dump** および dissect.target は、Defender 隔離構造と安全な抽出動作を理解するための個別の実装を提供します。
- Orange Cyberdefense の **wddh-parser** は Defender の検出履歴の形式を明らかにし、そのサンプルには WMI が返した値が添えられています。Plaso の `windefender_history` パーサーと Velociraptor の `Windows.Applications.DefenderHistory` アーティファクトは、独立した参考実装となりました。
- Intrinsec の **mplog_parser** は、**CrowdStrike** と **artefacts.help** によるエントリの解説とともに、Defender の保護ログの参考資料となりました。DFIR Artifact Museum は公開ログを提供しました。
- **Plaso**、**Chainsaw**、および **Velociraptor** は、複数のアーティファクトにわたるパーサー比較、テスト証拠、またはコレクション指向の参照動作を提供しました。
- Obsidian Forensics の **Hindsight** と Velocidex の **SQLiteHunter** の定義は、ブラウザの閲覧履歴、ダウンロード、Cookie、フォーム入力履歴の参考資料となりました。
- **Plaso** の `windows_timeline` パーサー、Velocidex の **SQLiteHunter** の ActivitiesCache 定義、**dissect.target** の activitiescache プラグインは Windows タイムラインのデータベースの参考資料となりました。Plaso と dissect.database は、独立した読み取り結果として照合に使用しています。DFIR Artifact Museum は公開テスト データベースを提供しています。
- Fox-IT の **dissect.database** は `ntds.dit` の Active Directory アカウントの独立した読み取り結果となり、Fortra の **impacket** の ESE リーダーは `link_table` の 2 つ目の読み取り結果となりました。dissect.database のテストは、GOAD ラボのドメイン コントローラーと AD LDS のデータベースを提供しています。
- Fox-IT の **dissect.database** の `certlog` ツールとそのテストに含まれる William Billaud の公開 CA データベース、Microsoft の [MS-CSRA](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/)、**Velociraptor** と **artemis** の CA データベースのリーダーは、AD CS の証明機関データベースの参考資料となりました。dissect.database と Python の **cryptography** パッケージは、独立した読み取り結果として照合に使用しています。SpecterOps の調査 *Certified Pre-Owned* は、ID の注記が探す証明書テンプレートの悪用について解説しています。
- AbdulRhman Alfaifi の **CryptnetURLCacheParser** と、`wincrypt.h` の URL キャッシュ構造体に関する Microsoft の文書は、CryptnetUrlCache の参考資料となりました。
- AboutDFIR に掲載された Andrew Rathbun の解説記事と同氏の **PCAParser**、**Sygnia** の研究、**Plaso** の PCA パーサーは、プログラム互換性アシスタントのログの参考資料となりました。DFIR Artifact Museum は公開ファイルを提供しています。
- **Plaso** の PowerShell トランスクリプト パーサーと、その英語とドイツ語のテスト用トランスクリプトは、PowerShell トランスクリプトの参考資料となりました。トランスクリプトを書き込む PowerShell のソース コードも参考にしています。
- **Plaso** の bash、zsh、fish の履歴パーサーとそのテスト ファイルは、シェルの履歴の参考資料となりました。履歴を書き込み、読み取る bash、zsh、fish、ksh93、CPython、libedit、Node.js のソース コードも参考にしています。
- **Plaso** の Windows ファイアウォール パーサーとそのテスト ログは、Microsoft によるログのフィールドの説明とともに、Windows ファイアウォールのログの参考資料となりました。plaso のテスト ログは Juntei のテストに含まれています。
- Microsoft のタスク スケジューラ スキーマは、スケジュールされたタスクのファイルの参考資料となりました。DFIR Artifact Museum は、Windows 10 と Windows Server 2022 の公開タスク ファイルを提供しました。Microsoft の [MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18) の .JOB ファイル形式はタスク スケジューラ 1.0 の `.job` ファイルの参考資料となり、**Plaso** の `winjob` パーサーを 2 つ目の参考資料としました。Plaso のテスト ファイル `wintask.job` は Juntei のテストに含まれています。
- **Apache httpd**、**Nginx**、**Apache Tomcat** のドキュメントとソース コードは、Web サーバーのアクセスログの参考資料となりました。**Plaso** の Apache アクセスログ パーサーは、独立した読み取り結果として照合に使用しています。Plaso のテスト ファイル `apache_access.log` と、DFIR Artifact Museum の Nginx ログは Juntei のテストに含まれています。
- Abel Cheung の **rifiuti2** はごみ箱の `$I` ファイルの参考実装となり、libyal の **dtformats** の文書がその形式を説明しています。
- Alexis Brignoni の **DLEAPP** は、期待される結果付きの AnyDesk のラボ ログと、エンコーディングと時計の測定結果を提供しました。**Plaso** の TeamViewer パーサーとテスト ファイル、DFIR Artifact Museum にあるラボ ログの抜粋を含む Synacktiv の記事 *Legitimate RATs*、Fox-IT の **dissect.target** のリモートアクセス プラグインは、AnyDesk、TeamViewer、Splashtop、RustDesk のログの参考資料となりました。JPCERT/CC とトレンドマイクロによる、ランサムウェア攻撃で悪用された正規ツールの JSAC 2023 の分析は、日本語環境のコンピューターでの Atera のコマンド ログを示しました。
- Mandiant の **BitsParser** (Apache-2.0) と ANSSI の **bits_parser** (MIT) は、BITS キューのジョブとファイルのレコードの参考資料となりました。BitsParser は `qmgr.db` の独立した読み取り結果にもなり、Fox-IT の **dissect.esedb** は、比較のために作成した 2 つ目のデコードで行を読み取りました。
- ANSSI の **bmc-tools** と、その形式に関する CERT-FR の文書、BSI の **RdpCacheStitcher**、**Velociraptor** の RDPCache アーティファクト、**dissect.target** の RDP キャッシュ プラグインは、RDP ビットマップキャッシュの参考となりました。**FreeRDP** の永続ビットマップキャッシュとインターリーブ RLE デコーダーも参考にしています。

## 仕様と研究 { #specifications-and-research }

シェル リンク、複合バイナリ ファイル、NTFS/SAM プロトコル、レジストリ/サービス/タスク構造、リモート デスクトップ プロトコル、および API ドキュメントのオープン仕様を公開してくださった Microsoft に感謝します。また、これらのアーティファクトを実務者に理解できるようにした AppCompatCache、Amcache、SRUM、Prefetch、レジストリ、および NTFS フォレンジック研究の作成者にも感謝します。

グループ ポリシーの分析は、Microsoft の [MS-ADTS](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-adts/)、[MS-DRSR](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-drsr/)、[MS-GPOL](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/)、[MS-GPPREF](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gppref/)、[MS-GPREG](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpreg/) に従っています。

## テスト証拠 { #test-evidence }

Andrew Rathbun の [DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum)、NIST CFReDS、Plaso、rifiuti2、Regipy、Artemis、Orange Cyberdefense の wddh-parser、パーサー テスト リポジトリ、およびその他の適切にライセンスされたコレクションからの公開証拠により、実際の Windows データに対する回帰テストが可能になります。 Juntei は、付属のテスト ファイルの横に帰属/ライセンス ノートを保持します。ドメイン コントローラーのデータベースは James Smith の [The Case of the Stolen Szechuan Sauce](https://dfirmadness.com/the-stolen-szechuan-sauce/) のもので、DFIR Artifact Museum が本人の許可を得て再配布しています。

## 貢献者 { #contributors }

Juntei および Yamato Security パーサーの寄稿者、レビュー担当者、問題報告者、およびエッジ ケースを提供したユーザーの皆様に感謝します。現在の貢献者は、[Juntei 貢献者ページ](https://github.com/Yamato-Security/juntei/graphs/contributors) に GitHub によってリストされています。

## ライセンス { #license }

Juntei は、[Reciprocal Public License 1.5](https://github.com/Yamato-Security/juntei/blob/main/LICENSE) (RPL-1.5) および著作権白船セキュリティ株式会社に基づいてリリースされています。そのソース コードは、バージョン 1.0.0 よりも前に AGPLv3 で公開されていました。クレートおよびそれを使用して構築されたその他のサードパーティ コードおよびデータのライセンスは、[`THIRD_PARTY_NOTICES`](https://github.com/Yamato-Security/juntei/tree/main/THIRD_PARTY_NOTICES) にあります。
