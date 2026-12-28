# パーサーの検証 { #parser-validation }

Juntei が保守しているパーサー クレートは、公開されている証拠と、独立した別の実装を使ってテストしています。こうした比較はリグレッションや解釈の違いを見つけるのに役立ちますが、どのパーサーにも誤りがないことを保証するものではありません。元の証拠を保全し、各レコードの問題や破損を示すフィールドを確認したうえで、重要な発見は別のアーティファクトや別の実装でも検証してください。

以下の内容は、以前 Juntei のメインの README に記載していた検証情報を引き継いだものです。最新のテスト フィクスチャと実装の詳細は、リンク先の各パーサーのリポジトリを参照してください。

## Amcache { #amcache }

Juntei は、Security Ronin の [amcache-forensic](https://github.com/SecurityRonin/amcache-forensic) を Apache-2.0 ライセンスに基づいてフォークした [ys-amcache-parser](https://github.com/Yamato-Security/ys-amcache-parser) を使用しています。実行ファイル、デバイス、検出結果、サマリーのすべてのフィールドは、ys-amcache-parser の[出力ドキュメント](https://github.com/Yamato-Security/ys-amcache-parser/blob/main/docs/output.md)で定義されています。

## BITS ジョブ { #bits-jobs }

`parse-ese bits` は、[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) の ESE リーダーで `qmgr.db` を読み取り、ジョブとファイルのレコードは独自にデコードします。これらのレコードは Microsoft が文書化していません。公開されているキューがなかったため、テストには、ラボのコンピューターで検証用に作成した 16 個のジョブを含む実際の Windows 11 (ビルド 26300) のキューを、サニタイズして使用しています。これらのジョブについて、コピーしたキューを BITS が読み込んだ直後に Windows が報告した内容 (`Get-BitsTransfer -AllUsers` と `bitsadmin /info /verbose`) と、568 個の値が一致しました。対象は、名前、説明、種類、状態、優先度、所有者とその整合性レベル、通知コマンドラインとフラグ、ジョブの 3 つの時刻、プロキシ、ACL フラグ、エラー、再試行の設定、転送ポリシー、HTTP メソッド、応答ファイル、および各ファイルの URL、ローカル パス、サイズ、転送済みバイト数です。Fox-IT の `dissect.esedb` で行を読み取る独立した Python のデコードでも、カービングしたレコードを含めて同じ 58 件のレコードが得られ、2,552 個の値がすべて一致しました。Mandiant の [BitsParser](https://github.com/fireeye/BitsParser) は、そのレイアウトが対応している範囲で、同じ名前、説明、状態、優先度、所有者、通知コマンド、作成時刻、パス、URL、サイズを読み取りました。ただし、アップロード ジョブとアップロードのファイルは読み取らず、エラーを抱えたジョブの時刻も読み取りません。また、BitsParser の `ModifiedTime` は、ジョブに保存されている別の時刻であり、Windows が報告する変更時刻ではありません。

Windows 自身の ESE で作成したダーティなキュー (コミット済みの変更、削除、未完了のトランザクションを含む) は、Windows の `esentutl /r` による復旧と同じようにログを再生して読み取られ、同じ 15 個のジョブと 18 個のファイルが得られます。ログをサニタイズできないため公開していない実際のダーティなコピーでも、Windows で復旧した場合と同じ行が得られました。ANSSI の [bits_parser](https://github.com/ANSSI-FR/bits_parser) は Windows Vista から 8.1 の `qmgr0.dat` と `qmgr1.dat` のキューを読み取りますが、Juntei はまだこれらを読み取りません。同じ水準でリーダーを検証するための公開サンプルがなかったためです。

## AD CS 証明機関データベース { #ad-cs-certification-authority-database }

`parse-ese certlog` は、[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) の ESE リーダーで CA データベースを読み取り、証明書は DER エンコードを読む独自のリーダーでデコードします。比較には、独立した読み取り結果を使用しました。行は `dissect.database` の ESE リーダーで、証明書と Microsoft 独自の拡張機能は Python の `cryptography` パッケージと `pyasn1` で読み取り、名前、コード、ID の注記は文書化された規則に従って求めました。dissect.database のテストに含まれる Windows Server 2019 の CA の公開データベースでは、11 件の要求の 528 個のフィールドがすべて一致しました。Windows 11 自身の ESE で同じレイアウトに書き込んだ合成データベースは、トランザクション ログとともにダーティな状態のまま残しました。Juntei がメモリ上で再生した結果は、`esentutl /r` で復旧したコピーと同じ 16 件のレコードとなり、768 個のフィールドすべてが、そのコピーの独立した読み取り結果と一致しました (dissect.database は、`dissect.util` のデコーダーを使って Windows 11 の ESE の LZ4 圧縮を読めるようにしました)。CA が保存しているシリアル番号、ハッシュ、有効期間は、どちらのデータベースでも証明書と一致しました。

## CryptnetUrlCache { #cryptneturlcache }

`parse-file cryptnet-url-cache` は、Microsoft が `wincrypt.h` で文書化している構造体に従って、ファイルを独自に読み取ります。これらのファイルを含む公開コレクションはないため、テストには合成キャッシュを使用しています。AbdulRhman Alfaifi の [CryptnetURLCacheParser](https://github.com/AbdulRhmanAlfaifi/CryptnetURLCacheParser) は、読み取れるすべてのエントリから同じ URL、最終同期時刻、Last-Modified 時刻、コンテンツのサイズ、ETag、Content の MD5 を読み取ります。レイアウトは、公開されていない実際のキャッシュでも確認しました。

## DPAPI { #dpapi }

`parse-dpapi` は、ファイルの読み取りと暗号処理を独自に行います。ハッシュと暗号には RustCrypto のクレートを、ドメインのバックアップキーの RSA の処理には `num-bigint` を使っています (`rsa` クレートは、未解決のタイミング攻撃に関するアドバイザリ RUSTSEC-2023-0071 があるため使っていません)。すべてのシークレットを Fortra の impacket 0.13.1 と比較しました。マスターキー、CREDHIST、資格情報、Vault、Wi-Fi のキーは `dpapi` モジュールと、`SYSTEM` と `SECURITY` のハイブから得る `DPAPI_SYSTEM` は `secretsdump` と比較し、アプリバインド暗号化されたブラウザのキーの処理 (AES-GCM と ChaCha20-Poly1305) は pycryptodome で別に行いました。比較では impacket を実行しただけで、そのコードは Juntei には一切含まれていません。

| テスト ファイル | キー | 比較したシークレット | 相違 |
|---|---|---:|---:|
| 合成の収集データ (`synthetic/C`) | ローカルのパスワード、2 つの NT ハッシュ、ハイブから得た `DPAPI_SYSTEM` | 29 個と、`DPAPI_SYSTEM` の 2 つの値 | 0 |
| 合成のドメイン アカウント (`synthetic/C/Users`) | ドメインのバックアップキー (`.pvk`) | 3 | 0 |
| パスワード変更後の Windows 11 26H2 のアカウント (`lab/after`) | 新しいパスワードと CREDHIST のチェーン | 15 | 0 |
| 変更前の同じアカウント (`lab/before`) | 古いパスワード | 1 | 0 |

合成データで比較したシークレットは、暗号化されずに保存された Wi-Fi のキー 1 つを除く、収集データ内のすべてのシークレットです。これには、Windows Vista 形式の HMAC-SHA-1 と 3DES のマスターキー、CREDHIST を通じてのみ復号できるキー、ドメイン アカウントの NT ハッシュの両方の形式、現在と以前の `DPAPI_SYSTEM` で保護されたマシンキーと SYSTEM のユーザーキーが含まれます。ラボのコンピューターでは、そのコンピューター自身の `SYSTEM` と `SECURITY` のハイブとマシンキーを使った実行で、さらに次のものも復号できました。Windows がそのアカウントのために保存したスケジュールされたタスクの資格情報、マシンキーで保護された Wi-Fi のキー、そしてアプリバインド暗号化されたブラウザのキーです。このブラウザのキーは、テスト用に作った内容 (フラグ 1、2、3 と、追加の処理がないキー) を、Windows が SYSTEM として、またそのアカウントとして、2 つの DPAPI の層で包んだものです。impacket でも同じ 24 個のシークレットが得られました。これらのファイルにはコンピューターのキーが含まれるため、公開していません。Juntei のテストでは、`--reveal` を指定しない限り、CSV、JSON、JSONL の出力、概要、ログ、統合タイムラインのいずれにもシークレットが出ないこと、および破損したファイルや途中で切れたファイルが、実行を止めずに報告されることも確認しています。詳細とチェックサムは `test_files/dpapi/README.md` にあります。

## マスターファイルテーブル { #master-file-table }

[ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) の mft クレートは、Omer Ben-Amram の [mft](https://github.com/omerbenamram/mft) クレートの保守フォークです。8 つの `$MFT` ファイル (クレートのサンプル、NIST のハッキング事例、DFIR Artifact Museum の 6 ファイル) で、CSV の 1,048,733 行が、列も含めて順序どおりに参照パーサーと一致しました。比較の対象は、デフォルトの出力、`--all-times`、`--short-names`、`--cutoff` です。タイムスタンプの表示形式だけは意図的に異なります。

## NTFS トランザクション ログ ($LogFile) { #ntfs-transaction-log-logfile }

[ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) の logfile クレートは、[Sootmark ntfslog](https://github.com/Sootmark/ntfslog) をもとに保守しています。検証の対象は、DFIR Artifact Museum の完全なログ 6 つ、バージョン 1.1 と 2.0 の公開フィクスチャ、デコードした redo/undo メタデータ、そして独立に解析した NTFS データと照合したジャーナルの書き込みです。対象範囲の詳細と既知の違いは、パーサーのリポジトリを参照してください。

Juntei 側では、さらに CLI テストを追加しています。これらのテストは、公開されている go-ntfs のテスト ボリューム (2,129 レコード) ですべての CSV フィールドを JSON および JSONL と比較し、redo と undo のデータが別々に出力されることと生のペイロード長を検証し、破損したログでもテストし、証拠の上書きを拒否すること、レコード番号が再利用されている場合に現在の MFT パスを当てはめないことを確認します。リグレッション テストでは、影響を受けた MFT レコードと、書き込みに使われたオープン属性とを区別し、フラットな形式のディレクトリ エントリ／データ属性メタデータを確認し、別のボリュームの MFT と組み合わせてしまうことを防ぎます。複数ボリュームでの `auto-parse` のテストでは、ボリュームごとの CSV ファイルと、出所の情報を含む 1 つの JSONL ファイルの両方を確認します。

このコマンドは、非公開で収集した Windows のログ 6 つでも確認しました。出力した CSV の 708,465 レコードすべてがフィールド単位で JSONL と一致し、ホストごとの `auto-parse` の出力でもレコード数は変わりませんでした。元の証拠はリポジトリでは配布していません。これらの確認で検証しているのは出力の一貫性であり、ログに記録された各トランザクションが、完了したユーザー操作を表しているかどうかではありません。

## PowerShell トランスクリプト { #powershell-transcripts }

`parse-file powershell-transcript` はファイルを独自に読み取ります。plaso にある英語とドイツ語の Windows PowerShell 5.1 のトランスクリプトでは、plaso のテストが期待するヘッダーの値、コマンド、出力が得られます。PowerShell 7.6.6 が書き込んだトランスクリプト (呼び出しヘッダー付きの対話型セッション、`-Command` での実行、最小限のヘッダーと追記されたセッション、強制終了されたセッション、ポリシーによるトランスクリプション) は、セッションごとに正しく読み取れることを確認しています。

## Unix シェルと REPL の履歴 { #unix-shell-and-repl-histories }

`parse-file shell-history` は、ファイルを書き込み、読み取る各プログラム (bash 5.3、zsh、fish、ksh93、CPython 3.14、libedit、Node.js 22 と 24) のコードに従って、ファイルを独自に読み取ります。plaso にある bash、zsh、fish のサンプルでは、plaso のテストが期待するエントリと時刻が得られます。テスト用の履歴は bash、zsh、fish、ksh93、Python、libedit、Node.js が書き込み、各プログラムが自身のファイルを読み戻した結果は、コマンドも時刻も Juntei と一致しました。読み戻しには、`history -r` (bash、`HISTTIMEFORMAT` を設定)、`fc -R` (zsh)、`history` (fish)、`hist -l` (ksh93)、`read_history_file` (Python の新しい REPL)、`read_history()` (libedit)、`setupHistory()` (Node.js 24) を使用しました。すべてのテスト ファイルを Python で別途読み取った結果も、CSV と JSON のどちらでも同じレコードになります。

## Prefetch { #prefetch }

[ys-prefetch-parser](https://github.com/Yamato-Security/ys-prefetch-parser) は、ForensicRS の [frnsc-prefetch](https://github.com/ForensicRS/frnsc-prefetch) の保守フォークです。デコードされた出力は、libyal の独立した Prefetch 実装である [libscca](https://github.com/libyal/libscca) と比較されました。

## プログラム互換性アシスタントのログ { #program-compatibility-assistant-logs }

`parse-file pca` はファイルを独自に読み取ります。DFIRArtifactMuseum の Windows 11 22H2 のファイルでは、Andrew Rathbun の [PCAParser](https://github.com/AndrewRathbun/PCAParser) の 231 行すべてがフィールドごとに一致し、plaso のテスト ファイルでは plaso の PCA パーサーが期待する値が得られます。

## .NET CLR 使用状況ログ { #net-clr-usage-logs }

`parse-file clr-usage-logs` はログを独自に読み取ります。比較のために Python で別途作成した、Juntei とコードを共有しない読み取り処理 (値は Python の `csv` モジュールで、ランタイムの 3 種類の行の形式は正規表現で読み取ります) は、テスト セットの 31 個のログすべてで、CSV、JSON、JSONL のどの出力でも、すべての列で同じ値を得ます。問題を報告するログも、Juntei が問題を報告するログとちょうど一致します。テストに使ったログは、Windows 11 バージョン 26H2 (ARM64) のラボの VM で `clr.dll` 4.8.10011.0 が書き込んだ 19 個のログと、12 個の合成ログです。前者は、テスト プログラムと Windows PowerShell を、ユーザー、SYSTEM、LocalService、NetworkService として、x64、x86、ARM64 の各ランタイムで実行したときのものです。合成ログは、空のファイル、NUL で埋められたファイル、途中で切れたファイル、パディングのあるファイル、UTF-16 とバイト オーダー マーク付きの UTF-8、LF の改行、UTF-8 ではないバイト、60,000 文字の行、不正な形式の行、異なるアーキテクチャの混在、パッケージ アプリのフォルダーです。VM での実行では、ランタイムがログを書き込む条件も確認しました。書き込みは正常なシャットダウン時だけで、24 時間に多くても 1 回、ファイル全体を置き換え、32 KiB を超えることはなく、このビルドでは `AllowPotentiallyInsecureAutoNgenBehaviors` が設定されている場合に限られます。

## USN ジャーナル { #usn-journal }

[ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) の usn クレートは、[Sootmark usn](https://github.com/Sootmark/usn) の保守フォークです。実際のジャーナル 6 つで、Juntei が時刻を考慮して求めた親パスは、独立した別のパーサーがパスを解決できたすべての箇所で、そのパーサーと一致しました。さらに Juntei は、比較対象のパーサーでは未解決のままだった 4,321 レコードも解決しました。カーバーは、880 MB の `$MFT` データでテストしても、誤ったレコードを 1 件も生成しませんでした。

## ディレクトリインデックス ($I30) { #directory-indexes-i30 }

[ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) の mft クレートにある `i30` モジュールは、INDX レコードとそのスラックを読み取ります。ntfs-3g で作成したボリュームの 2 つの `$I30` ストリーム (Juntei の `test_files/i30/`) と、Windows が書き込んだ公開の `$I30` サンプル 3 つで、使用中のエントリとスラック内のエントリは Maxim Suhanov の [dfir_ntfs](https://github.com/msuhanov/dfir_ntfs) のものと一致し、名前も日時も同じでした。dfir_ntfs が 32 ビットを超える親参照を報告する箇所 (親参照の部分が別のバイトで上書きされている箇所) では、Juntei は親を空のままにします。

## ブートセクタ ($Boot) { #boot-sector-boot }

[ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) の boot クレートは Yamato Security 独自のものです。DFIR Artifact Museum の公開 `$Boot` ファイル 5 つ (Windows 10、11、Server 2012 R2) では、すべてのフィールドが参照パーサーと一致しました。`mkntfs` で作成した、セクター サイズ 512、1,024、4,096 バイト、クラスター サイズ 4 KiB ～ 64 KiB のボリュームでは、各サイズ、`$MFT` と `$MFTMirr` のクラスター、シリアル番号が The Sleuth Kit の `fsstat` と一致しました。DFIR Artifact Museum の Windows 11 の `$Boot` には、同じホストの LNK ファイルに記録されているボリューム シリアル番号が入っており、5 つのファイルのブート コードはすべて同じです。

## セキュリティ記述子 ($Secure:$SDS) { #security-descriptors-securesds }

[ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) の secure クレートは Yamato Security 独自のものです。DFIR Artifact Museum の 5 つの `$SDS` ストリーム (記述子 7,808 個、ACE 60,781 個) で、セキュリティ ID、ハッシュ、オフセット、所有者、グループ、制御フラグ、ACE の数が参照パーサーと一致し、すべての ACE の種類、フラグ、マスク、SID、オブジェクト タイプが `dissect.ntfs` と一致しました。記録されているハッシュはすべてその記述子のものであり、ミラーのコピーはすべて対応するエントリと一致し、すべての記述子に SDDL があります。その SDDL には、3,384 個のコールバック ACE の条件も含まれます。

## SRUM { #srum }

[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) は、Sootmark の [ese](https://github.com/Sootmark/ese) および [srum](https://github.com/Sootmark/srum) クレートに基づいています。実際のデータベース 11 個で、出力された 45,255 件のエントリのすべての列が、`dissect.esedb` で読み出した値を独立にデコードした結果と一致しました。

## ユーザーアクセスログ { #user-access-logging }

`parse-ese ual` は、同じ ESE リーダーで UAL データベースを読み取ります。実際のデータベース 16 個 (308 行、うちクライアント行 145 行) で、すべての値が `dissect.esedb` で読み出した値を独立にデコードした結果と一致しました。すべてのクライアント行で、要求数のある日は `InsertDate` の UTC 日に始まって `LastAccess` の UTC 日に終わり、その合計は `TotalAccesses` と一致しました。

## Active Directory のアカウント { #active-directory-accounts }

`parse-ese ntds` は、`gpo-analysis` と同じ ESE リーダーと同じトランザクション ログの再生処理で `ntds.dit` を読み取ります。すべてのプリンシパルについて、出力されるすべての列 (`SourceFile` と `Problems` を除く) を独立した読み取り結果と比較しました。オブジェクトとその属性には Fox-IT の dissect.database 1.1 を、`link_table` の行には dissect の ESE リーダーを使用しました。これらの行は、impacket の ESE リーダー (0.13.1) で読み取っても 1 行ずつ同じでした。グループ メンバーシップのメタデータ、削除のレプリケーション メタデータ、LargeInteger の時刻、アカウントとグループのフラグは、比較スクリプトが Microsoft の仕様をもとに独自にデコードしました。

| データベース | プリンシパル | 比較した値 | 相違 |
|---|---:|---:|---:|
| DFIR Artifact Museum のドメイン コントローラー、そのままの状態 (`--no-log-replay`) | 97 | 4,365 | 0 |
| 同じデータベース、ログを再生 (`ese-recover` が書き出したコピーを dissect で読み取り) | 97 | 4,365 | 0 |
| GOAD のドメイン コントローラー (dissect.database のテスト) | 183 | 8,235 | 0 |
| dissect.database の `fve` サンプル | 93 | 4,185 | 0 |
| dissect.database の `large` サンプル | 41,346 | 1,860,570 | 0 |

2 つの ESE リーダーは、`link_table` のすべての行 (84 行、137 行、90 行、29,063 行) で一致しました。GOAD のデータベースには削除されたグループ メンバーシップがあり、その値のメタデータが示す削除時刻は、`link_deltime` と同じ秒です。制約付き委任やリソースベースの制約付き委任、グループの管理されたサービス アカウント、有効期限のあるアカウント、無効化されたメンバーシップを含むサンプルはないため、これらは合成した値を使った単体テストで確認しています。テストでは、シークレット属性の値 (パスワード ハッシュ、補足資格情報、信頼と LSA シークレットの値、PEK) がどの出力形式にも含まれないことも確認しています。AD LDS のデータベースは読み取らずに報告し、途中で切れたコピーや破損したコピーからは読み取れる部分を残します。詳細とチェックサムは `test_files/ntds/README.md` にあります。

## Web ブラウザ { #web-browsers }

[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) は、Sootmark の browser、sqlite、plist クレートの保守フォークで、同じデータベースを対象に別の Rust ライブラリ、および Plaso、Velociraptor (SQLiteHunter)、Hindsight と比較したうえで選定しました。`parse-sqlite browser` は、38 の公開データベースで、各データベースのコピーを `-wal` ファイルとともに読み取った `sqlite3` ライブラリの結果と比較しました。対象は、Plaso のテスト ファイル (Chrome 8 ～ 68、Firefox 2 ～ 118)、Chromium 150 と Firefox 140 で作成したプロファイル、および ys-browser-parser のフォーム入力履歴のテスト データベースです。293 件の閲覧、21 件のダウンロード、692 件の Cookie、41 件のフォーム入力がすべて一致しました。削除済みエントリが復元されたのは、実際にエントリが削除されていた箇所だけでした。すなわち、Firefox 140 の履歴から削除された 2 つのページと 2 件の閲覧 (時刻、URL、タイトルを含む) と、テスト データベースの削除されたフォーム入力です。

## Windows タイムライン { #windows-timeline }

`parse-sqlite activities-cache` は、[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) の SQLite リーダーで `ActivitiesCache.db` を読み取り、`-wal` ファイルを適用します。DFIR Artifact Museum の 3 つの公開データベース (Windows 10 のもの 2 つと、すべてのテーブルが `-wal` ファイルにある Windows 11 のもの 1 つ) と合成データベースを対象に、次のものと比較しました。

- 各データベースのコピーを `-wal` ファイルとともに読み取った Python の `sqlite3` ライブラリの結果 (フィールドは別にデコード): 84 件のアクティビティの 2,637 個の値と、合成レコードの 285 個の値がすべて一致しました。
- `dissect.database` 独自の SQLite および WAL リーダー: 比較した 1,255 個の値がすべて一致しました。
- Plaso の `windows_timeline` パーサー: 使用中のアプリケーションを表す 33 件のイベントは開始時刻、アプリケーション、継続時間が同じで、それ以外の 44 件のイベントは開始時刻、表示名、説明が同じでした (設定のアクティビティを除いたコピーから読み取りました。その base64 のペイロードで Plaso のクエリが止まるためです)。

ミュージアムのデータベースの `-wal` ファイルについては、コミットされたすべての状態 (57 回と 146 回のコミット) も `sqlite3` で読み取りました。その中で削除されたアクティビティはなく、Juntei も何も復元しません。ログに残る古いバージョンの行は、テーブルに現存するアクティビティの以前の状態です。合成データベースでは、削除されたアクティビティとアップロード済みの操作が、Juntei が復元する 2 つの行です。

## Capability Access Manager { #capability-access-manager }

`parse-sqlite capability-access` は、[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) の SQLite リーダーで `CapabilityAccessManager.db` と `CapabilityConsentStorage.db` を読み取り、`-wal` ファイルを適用します。リポジトリに含めることを認めるライセンスの公開データベースが見つからなかったため、行の意味は Windows 11 のラボ VM (ビルド 26300) で確認しました。PowerShell とテスト プログラムに、ユーザーとして、また SYSTEM として位置情報を使わせ、その時刻をスクリプトで記録しました。各使用は終了したときに 1 行となり、開始時刻と終了時刻は記録した時刻との差が 0.05 秒以内でした。`FileID` の文字列は `0000` の後にプログラム ファイルの SHA-1 が続くもので (`sha1sum` で確認)、14 個の設定はレジストリの `ConsentStore` キーの `Value` と一致しました (1 が `Allow`、2 が `Deny`、3 が `Prompt`)。

- 各データベースのコピーを `-wal` ファイルとともに読み取った Python の `sqlite3` ライブラリの結果 (ルックアップ テーブルの値、時刻、SHA-1、設定名は別にデコード): テスト データベースの現存する 44 件のレコードの 434 個の値がすべて一致しました。テスト中に取得した VM 自身のデータベースの 4 つのコピー (それぞれ最大 89 件のレコード) も、すべての値が一致しました。
- 各 `-wal` ファイルのコミットされたすべての状態を `sqlite3` で読み取りました。Juntei が `-wal` フレームから復元する削除済みの行は、以前の状態にあって最後の状態にはなく、コミットされていない行はどの状態にもありません。
- dissect.target の `cam` プラグインのテストとそのテスト データベース (ローカルで使用し、リポジトリには含めていません): Edge のマイクの使用、サウンド レコーダーの使用、ID の行が同じで、現存する 3 行の 38 個の値がすべて一致しました。

## 診断データ { #diagnostic-data }

`parse-sqlite event-transcript` は、同じ SQLite リーダーで `EventTranscript.db` を読み取ります。Plaso の公開データベース (Windows 10、2,526 件のイベント)、Windows 11 のラボ VM のデータベース (22 件のイベント、`-wal` ファイルあり)、合成データベースを対象に、次のものと比較しました。

- Plaso のテスト: 2,526 件のイベントと、最初のイベントの名前、ハッシュ、時刻、キーワード、ログを記録したバイナリ、プロデューサー、プロバイダー グループ、ペイロードのサイズ、iKey、バージョンが一致しました。
- 各データベースのコピーを `-wal` ファイルとともに読み取った Python の `sqlite3` ライブラリの結果 (時刻、ルックアップ テーブルの値、タグ、ペイロードは別にデコード): テスト データベースの現存する 2,543 件のイベントの 50,860 個の値と、VM の 22 件のイベントの 440 個の値がすべて一致しました。
- 合成データベースの `-wal` ファイルのコミットされたすべての状態を `sqlite3` で読み取りました。Juntei が `-wal` フレームから復元する削除済みのイベントは、以前の状態にあって最後の状態にはなく、コミットされていないイベントはどの状態にもありません。

Plaso のデータベースでは、すべてのイベントの `timestamp` がペイロードの `time` と同じです。ラボ VM では、イベントの時刻がシステムの時計より 4 日と 10 時間遅れており、その差はすべてのイベントで同じでした。`AppInteractivitySummary` のペイロードの `AggregationStartTime` は、システムの時計の時刻を示していました。

## Windows の通知 { #windows-notifications }

`parse-sqlite notifications` は、[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) の SQLite リーダーで `wpndatabase.db` を読み取り、`-wal` ファイルを適用します。Plaso の公開されている Windows 10 のデータベースと、テスト用に作成したデータベースで比較しました。テスト用のデータベースは、ラボの VM で PowerShell から 3 つのアプリ ID で表示した架空のトーストについて Windows 11 ビルド 26300 が保存した内容を再現する 2 つのデータベース (すべての変更がまだ `-wal` ファイルにあるものと、縮約、削除、チェックポイントの後のもの) と、すべての種類の通知、特殊な値、破損したペイロードを含む合成データベースです。

- Juntei とコードを共有しない Python スクリプトで、各データベースのコピーを Python の `sqlite3` ライブラリで読み取り、時刻を独自に変換し、ペイロードを ElementTree で読み取りました。現存する 122 件のレコードの 1,566 個の値は、1 つを除いてすべて一致しました。一致しなかったのは、合成ペイロードの文書型宣言が定義しているエンティティで、ElementTree はこれを展開し、Juntei は書かれたとおりに保持します。ほかのアプリの実際の通知 (公開していません) を含む、ラボの VM 自体のデータベースの 4 つのコピーでは、それぞれ 263〜274 件のレコードと最大 2,724 個の値が一致しました。
- 各 `-wal` ファイルのコミットされたすべての状態を `sqlite3` で読み取りました。Juntei が問題なく復元した削除済みの通知はどれも、以前の状態にあった行で、ID、種類、順序、タグ、到着日時、ペイロードが同じでした (2 つの再現では 2 件中 2 件と 34 件中 33 件、VM からのコピーでは 79 件中 77 件)。それ以外は、行の形には合うものの有効な時刻を持たないもので、そのことが `Problems` に記載されます。
- Plaso がそのデータベースに対して用意しているテストの値 (最初のハンドラーとトースト、およびそれらの時刻) は同じでした。
- ラボの VM では、各トーストの到着日時はスクリプトがトーストを表示する直前と直後に記録した時刻の間にあり、有効期限はスクリプトが設定したもの (設定しなかった場合は 3 日後) でした。ブート時刻は WMI が報告したものと一致し、ハンドラーの作成日時はそのアプリの最初のトーストの日時と一致しました。

## Internet Explorer と従来の Edge (WebCache) { #internet-explorer-and-legacy-edge-webcache }

`parse-ese webcache` は、[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) を使用して `WebCacheV01.dat` を読み取ります。Plaso の 2 つの公開 WebCache データベース (Internet Explorer 11 のものと、従来の Edge の閲覧履歴、ダウンロード、Cookie を含む Windows 10 のダーティなもの) で、`dissect.database` の ESE リーダーと比較しました。4,156 行すべてが値ごとに一致しました。内訳は、44 のコンテナー、182 件の履歴エントリ、6 件のダウンロード、170 件の Cookie、3,754 件のその他のエントリです。比較側では、ダウンロード レコードを独自にデコードしました。データベースが削除済みとしてフラグを付けているレコードは、どちらからも除外しました。

## Windows Search のインデックス { #windows-search-index }

`parse-ese windows-search` は、[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) の ESE リーダーを使用して `Windows.edb` を読み取ります。3 つの公開インデックス (いずれもダーティなまま) で、libyal の `esedbexport` および Stroz Friedberg の SIDR と比較しました。対象は、Plaso の Windows 7 のインデックス (`SystemIndex_0A`) と、DFIR Artifact Museum の Windows 10 および Windows 11 のインデックス (`SystemIndex_PropertyStore`、ESE 形式リビジョン 110 と 200) です。すべてのパス、所有者、種類、コンピューター名、サイズ、日時が一致しました。内訳は、Windows 11 のプロパティ ストアの 6,691 個の値 (`esedbexport` と比較)、Windows 10 のプロパティ ストアの 6,332 個の値 (SIDR と比較)、および 3 種類のエンコーディングによる Windows 7 の文字列 (`esedbexport` と比較) です。Windows 10 のインデックスの一部は、ブランチ ページから到達できないリーフ ページにしか存在しません。両ツールともこれらを読み取っており、Juntei も同様です。ギャザラーの 1 つの列は設計上異なります。ESE は項目がクロールされると `Priority` を NULL にしますが、両ツールはレコードに残ったバイトからこの値を出力します。

`parse-sqlite windows-search` は、[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) の SQLite リーダーを使用して、Windows 11 22H2 以降の SQLite のインデックスを読み取ります。DFIR Artifact Museum の 22H2 のデータベースのペアで、Python の `sqlite3` モジュール、および各値をそのメタデータ行が示すバリアント型に従って独立にデコードした結果と比較しました。このモジュールで `Windows-gather.db` を開くには、ギャザラーの言語照合順序を登録する必要があります。572 項目すべてが、20,646 個のプロパティ値すべておよび 572 行のギャザラー行とともに一致しました。CSV では 13,536 個、JSON では 25,954 個の値です。`Windows.db` だけを読み取る Fox-IT の dissect.target の `search` プラグインとは、3,736 個のパス、サイズ、種類、要約、日時が一致しました (その浮動小数点変換で失われる 2 マイクロ秒の範囲内)。このプラグイン独自の SQLite リーダーは、B ツリーの内部セルに格納された 227 個の値を読み飛ばしますが、SQLite と Juntei はこれらを読み取ります。最新の行がライトアヘッドログにしかない合成のペアは、どのファイルも変更することなく、SQLite が読み取るとおりに読み取られました。

## Outlook { #outlook }

`parse-file outlook` は、[ys-outlook-parser](https://github.com/Yamato-Security/ys-outlook-parser) を使用して PST、OST、`.msg`、`.oft` ファイルを読み取ります。その PST と OST のリーダーは Microsoft の [outlook-pst-rs](https://github.com/microsoft/outlook-pst-rs) のフォークで、`.msg` のリーダーは Microsoft のオープン仕様に基づいて作成されています。

- **PST と OST**: 66 の公開 PST および OST ファイル (Apache Tika、artemis、Aspose.Email のサンプル、DFIR Artifact Museum、Enron、GroupDocs のサンプル、java-libpst、libyal のテスト データ、outlook-pst-rs、pst-extractor) を、libpff とプロパティ単位で比較しました。対象は、すべてのストア、フォルダー、メッセージ、受信者、添付ファイルのすべてのプロパティと、すべての添付ファイルのデータです。324,175 個の値が一致し、説明のつかない差異はありませんでした。残りは、ys-outlook-parser だけが読み取るもの (libpff が読み取りに失敗するメッセージ、受信者、添付ファイル、および libpff が開けないストアの 15,846 個の値と、非表示アイテムの 8,223 個の値)、行の情報では存在しないとされているのに libpff が空またはゼロとして返す受信者のセル (49,077 個)、MAPI と同じ方法で算出したフォルダーのエントリ ID と種類 (2,004 個)、libpff が生データとして返すオブジェクトと埋め込みメッセージ (480 個) です。うち 2 つのファイルは、どちらのリーダーもまったく読み取れません。
- **`.msg` と `.oft`**: 2,404 のメッセージ、受信者、添付ファイルと 41,002 のプロパティを含む 214 の公開ファイルを extract-msg と比較しました。110,114 個の値が一致し、異なる 791 個にはすべて説明がつきます。601 個は extract-msg の時刻の誤り、35 個は extract-msg が誤ったコード ページでデコードする ANSI ファイルに由来し、残りは extract-msg が省略または追加するものです。
- **損傷した入力**: 260,000 を超える変異させた `.msg` ファイル、160,000 を超える変異させた PST、および細工したファイルを、クラッシュ、ハング、メモリの際限ない消費を起こすことなく読み取りました。

## LNK のショートカット { #lnk-shortcuts }

[ys-lnk-parser](https://github.com/Yamato-Security/ys-lnk-parser) は、Sootmark の [shell](https://github.com/Sootmark/shell) クレートの保守フォークです。公開されている 1,118 個のショートカットで比較しました。参照パーサーと共通する 30 の CSV 列で、異なっていた値は 16 個です。内訳は、破損した項目、切り詰められた項目、プレースホルダー、MTP、コントロール パネルの項目を含むターゲット パスが 13 個、不明なブロックや切り詰められたブロックを含む追加データ ブロックの一覧が 2 個、参照パーサーが別のバイトから読み取った MFT 参照が 1 個です。Juntei は、破損した構造を黙って正規化せず、破損として報告します。

## Jump Lists { #jump-lists }

[ys-jump-lists-parser](https://github.com/Yamato-Security/ys-jump-lists-parser) は、Sootmark による複合ファイルと Jump List の実装を利用しており、埋め込まれたリンクは `ys-lnk-parser` でデコードします。公開されている 77 個の Jump List で、比較対象として共通する 13,057 個のセルすべてが、100 ns 単位のタイムスタンプも含めて参照パーサーと一致しました。参照パーサーが読み取りを拒否した 6 つのファイル (空のカスタム リスト、フッターが欠けたファイル、Jump List ではないファイル) は、Juntei がデコードするか、明示的に報告しました。

## メモ帳のタブ { #notepad-tabs }

`parse-file notepad-tabs` は、ファイルを独自に読み取ります。比較のために ogmini と AbdulRhman Alfaifi による形式の説明から作成し、Juntei とコードを共有しない独立した Python のリーダーは、ラボ、ogmini、合成のテスト ファイルの 63 件のレコードにある 1,449 個のフィールドすべてと、ラボのセッションの 4 つの追加のスナップショットで、Juntei と同じ値を出力します。異なるのは破損した合成ファイルだけで、Juntei は読み取れる部分を残し、より厳格なリーダーは残しません。対象は、途中で切れたテキスト、途中で切れた編集チャンクの読み取れる部分、タブ ファイルのない状態ファイルのレコード、途中で切れたウィンドウのコピーのレコード、およびタブの一覧が完全な唯一のウィンドウのコピー (CRC32 チェックには失敗します) によるタブの配置です。9999 年より後のファイルの時刻は、Juntei では空になり、問題として報告されます。

ソースからビルドした Alfaifi の [notepad_parser](https://github.com/AbdulRhmanAlfaifi/notepad_parser) 0.2.0 で、125 個のタブ ファイルを読み取りました。対象は、セッション中の 8 つの時点のラボのファイル、ogmini のファイル、合成ファイル、および notepad_parser 自身のサンプルです。サンプルのうち大きなものは、Juntei のテストには含めていません。比較した 1,541 個の値は、すべて Juntei と一致しました。比較したのは、タブの種類、パス、サイズ、ファイルの時刻 (notepad_parser の表示に合わせて秒単位)、SHA-256、エンコーディング、改行コード、編集チャンクを適用したテキスト、チャンクの数、および状態ファイルのないタブの選択範囲と設定です。

ラボのファイルは、VM 上の Windows 11 でキー入力によって操作したメモ帳 11.2609 のものです。各ファイルのタブに記録された時刻は、メモ帳が開く前に設定したファイルの最終書き込み時刻、またはメモ帳自身の保存によるファイルの最終書き込み時刻と、100 ナノ秒単位まで一致します。また、すべてのタブの再現したテキストは、入力した内容と一致します。

## ごみ箱 { #recycle-bin }

`parse-file recycle-bin` は Juntei 独自のパーサーです。[rifiuti2](https://github.com/abelcheung/rifiuti2) の公開サンプルでは、rifiuti2 が読み取るすべてのレコードで、削除日時 (rifiuti2 の表示どおり秒単位)、サイズ、パスが一致しました。対象は Windows Vista と Windows 10 の `$I` ファイルのフォルダー 3 つにある 25 レコードです。Juntei は rifiuti2 が拒否するもの、つまり両方の `$I` バージョンが混在するフォルダー、パスのない `$I` ヘッダー、切り詰められたレコードも読み取り、それぞれの破損を報告します。Plaso のテスト データにある `$I` ファイルでは、Plaso のテストが期待する日時、サイズ、パスが得られます。

## RDP ビットマップキャッシュ { #rdp-bitmap-cache }

`parse-file rdp-cache` は Juntei 独自のパーサーです。CODE BLUE 2026 CTF のコレクションに含まれる 6 台のホストの 1 つである kofu では、3 つの `Cache????.bin` ファイルにある 1,911 個のタイルのすべてが、[bmc-tools](https://github.com/ANSSI-FR/bmc-tools) が作成する画像とピクセル単位で一致します。ApoorvCTF 2025 の「Phantom Connection」チャレンジで公開されている `Cache0000.bin` の 1,980 個のタイルも同様で、そのうち 105 個は 64 × 48 ピクセルです。bmc-tools はすべてのタイルを幅 64 ピクセルとして読み取るため、画面の右端にある幅の狭いタイルは歪んで出力されます。Juntei は各タイルをそれぞれの幅で読み取ります。

タイルを含む公開の `.bmc` キャッシュは見つかりませんでした。上記のサンプルは、ほかの Windows 10 以降のクライアントと同様に、空の `bcache24.bmc` しか持っていません。そのため `.bmc` の読み取りは、形式どおりに作成したファイルでテストしました。4 種類すべての色深度の非圧縮タイル、小さいタイルの後に以前のタイルの末尾が続くもの、破損したスロット、そして MS-RDPBCGR 3.1.9 のすべてのオーダーを使う、RLE 圧縮されたランダムな 16 ビット タイル 3,000 個です。この 3,000 個では、タイルの最初の行の終わりを越えて続くオーダーはありません。Juntei と bmc-tools は 3,000 個すべてを同じピクセルにデコードします。オーダーが最初の行で始まり、その行を越えて続く場合は、両者の結果が異なります。Juntei は仕様と FreeRDP のデコーダーに従ってオーダー全体で最初の行の規則を使い続けますが、bmc-tools はオーダーの途中で規則を切り替えます。

## サムネイルキャッシュ { #thumbnail-caches }

`parse-file thumbcache` は Juntei 独自のパーサーです。比較のために Python で書いた、Juntei とコードを共有しない独立した読み取り処理は、すべての形式バージョンのキャッシュにある 830 個のエントリとインデックス エントリ (18,234 個のフィールド) について、すべてのフィールドで同じ値を得ます。対象は、DFIR Artifact Museum の Windows 10 と Windows 11 のキャッシュ、[dissect.thumbcache](https://github.com/fox-it/dissect.thumbcache) のテスト用の Windows Vista、7、8.1、10、11 のキャッシュ、dfirlabs の [Greendale specimens](https://github.com/dfirlabs/greendale-specimens) の Windows 7 のキャッシュ、ラボの VM で Windows 11 バージョン 26H2 が、テスト用に作成した画像のサムネイルを作る前と後に書き込んだキャッシュ、Windows Vista から 11 までの合成キャッシュです。Windows が書き込んだキャッシュでは、すべてのヘッダーとデータのチェックサムが一致し、カービングされたエントリはありませんでした。Juntei のテストには、DFIR Artifact Museum の Windows 11 のキャッシュ、ラボの VM から得た 3 つのテスト画像のエントリ、破損したファイルを含む合成キャッシュが含まれています。

別のプログラムとして実行した dissect.thumbcache は、同じ 820 個のエントリを、同じキャッシュ ID、識別子、拡張子、画像の SHA-256 とともに読み取ります。ただし、Windows 8 のキャッシュ (形式バージョン 30) は読み取りません。インデックス エントリも同じものを読み取りますが、Windows 8.1 のインデックスだけは例外で、すべてのスロットを 4 バイト後ろにずれた位置から読み取ります。そのため、そこでのキャッシュ ID にはフラグのバイトが入り、dissect.thumbcache が自身の Windows 8.1 のテスト用インデックスから読み取る 51 個のキャッシュ ID のうち、隣にあるキャッシュのエントリの ID と一致するものは 1 つもありません。Juntei はスロットをオフセット 120 から読み取ります。これはスロット数とファイル サイズから決まる位置であり、そこから読み取ったスロットのオフセットは、同じキャッシュ ID を持つエントリを指します。Windows 8 が書き込んだキャッシュは入手できなかったため、合成キャッシュは libwtcdb の説明に従って作成しました。

キャッシュ ID は、Windows Search が保持しているものと同じです。ラボの VM では、Windows がサムネイル API (`IThumbnailCache`) を通じて返したサムネイル ID と、ファイルの `System.ThumbnailCacheId` が、それぞれのエントリの `CacheID` の値と一致し、VM の `Windows.db` の 13 項目がそのキャッシュと結び付きます。[サムネイルをファイルと結び付ける](../artifacts/thumbcache.md#link-a-thumbnail-to-its-file)で説明している方法で、DFIR Artifact Museum の Windows 11 と Windows 10 のインデックスはそれぞれ 7 項目と 8 項目 (後者はクリーンなコピーとダーティなコピーのどちらでも)、Greendale の Windows 7 のインデックスは 5 項目を結び付けます。

## ShimCache { #shimcache }

[ys-shimcache-parser](https://github.com/Yamato-Security/ys-shimcache-parser) は、Security Ronin の [shimcache-forensic](https://github.com/SecurityRonin/shimcache-forensic) の保守フォークで、レジストリ ハイブとトランザクション ログの読み取りに対応しています。公開されている 20 個の `SYSTEM` ハイブ (コントロール セット 24 個、エントリ 7,290 個) と、単体の AppCompatCache 値 17 個で、すべてのエントリのパス、日時、実行フラグ、フラグ、位置が参照パーサーの出力と一致しました。

## Microsoft Defender 隔離 { #microsoft-defender-quarantine }

[ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser) は、Sootmark の [defender](https://github.com/Sootmark/defender) クレートの保守フォークです。パーサーのテスト用ツールが Defender の形式で書き込んだ隔離フォルダーは、独立した実装である `dissect.target` の隔離リーダーでも矛盾なくデコードされます。

## Microsoft Defender の保護ログ { #microsoft-defender-protection-logs }

`parse-file defender-logs` は、同じパーサーの `read_mplog` でログを読み取ります。DFIRArtifactMuseum の 3 つの公開保護ログでは、Intrinsec の [mplog_parser](https://github.com/Intrinsec/mplog_parser) が読み取るすべての行に加えて、そのツールが見落とすエントリもパーサーが読み取ります。Juntei のテストは、ログ自体のテキストにあるエントリを種類ごとに数え、パーサーが読み取るすべての値が列または `Details` に入っていることを確認します。

## リモートアクセスツールのログ { #remote-access-tool-logs }

`parse-file remote-access` は、ツールのテキスト ログを独自に読み取ります。DLEAPP のラボ データにある Windows 11 上の AnyDesk 9.8.3 と Ubuntu 上の AnyDesk 8.1.0 では、DLEAPP が期待するすべての接続行、転送行、トレース イベントが、同じ行と時刻で得られました。異なるのは 2 つのコマンドラインだけで、その差は Juntei が削除する末尾の空白です。plaso のテスト ファイルにある TeamViewer 15.50.5 では、接続リストから plaso と同じ値が、ログから plaso と同じ 1,013 個のエントリが得られました。ログの `Start:` 行のオフセットで変換すると、ログにあるセッションは着信接続の開始と終了に一致します。テストでは、同じ要求について、AnyDesk の接続リストをトレースとも照合しています。公開してよい実際の Atera や ScreenConnect のファイルは見つかりませんでした。そのため、これらのテストでは、Synacktiv、JPCERT/CC、トレンドマイクロが公開した行 (Atera) と、.NET の設定形式 (ScreenConnect) をもとに作成したファイルを使用しています。

## スケジュールされたタスクのファイル { #scheduled-task-files }

`parse-file scheduled-tasks` は、Microsoft のタスク スケジューラ スキーマに従って XML を独自に読み取ります。比較のために Python の ElementTree で別途作成した読み取り処理は、DFIR Artifact Museum にある Windows 10 と Windows Server 2022 のマシンの 204 個のタスク ファイルすべてで、登録情報、設定、トリガー (すべての境界の基準を含む)、プリンシパル、アクションについて、合計 5,976 個のフィールドで Juntei と同じ値を得ます。また、CSV 出力には JSONL と同じ値が含まれます。合成したテスト ファイルは、すべての種類のトリガーとアクション、すべての設定、両方のバイト順の UTF-16、UTF-8、パディング、未知の要素、破損したファイルを網羅しています。ElementTree は破損したファイルを読み取らないため、テストでは、それらのファイルから Juntei が何を残すかを確認しています。

タスク スケジューラ 1.0 の `.job` ファイルは、Microsoft の [MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18) のセクション 2.4 に従って読み取り、plaso の `winjob` パーサーを 2 つ目の参考資料としています。比較のために仕様だけをもとに Python の `struct` モジュールで別途作成した読み取り処理は、固定長セクションのすべてのフィールド、最終実行時刻、文字列、ユーザー データと予約データ、すべてのトリガーの値 (トリガーの種類ごとの日、週、月を含む)、ジョブ署名を読み取ります。`SCHED_*` の名前は、Microsoft のタスク スケジューラのエラー定数と成功定数の一覧から取っており、この一覧には Juntei の表と同じ 43 個の名前があります。plaso の Windows 7 のテスト ファイル `wintask.job` と、`.job` の内容を持つ 17 個の合成ファイルでは、3,181 個のフィールドすべてで同じ値が得られ、CSV 出力には JSONL と同じ値が含まれます (792 セル)。`wintask.job` からは、plaso のテストが期待する値も得られます。最終実行は 2013-08-24 12:42:00.112、毎日のトリガーは終了日なしの 2013-07-12 15:42 から、そしてプログラム、パラメーター、作成者 `Brian` です。合成ファイルは、Windows Vista、7、8、8.1、10 の製品バージョン、すべてのフィールドとトリガーの種類、状態コード、ジョブ署名、未知のバージョンと値、ファイルの外を指すオフセット、ファイルより長い文字列、ファイルに収まらないトリガー数、300 個のトリガー、途中で切れたファイルを網羅しています。これらのファイルのバイトをランダムに変更、挿入、切り捨てた 3,000 個のコピーでは、タスクが残っている 2,952 個のコピーの 280,413 個のフィールドすべてで 2 つの読み取り結果が一致し、Juntei はすべてのコピーを止まることなく読み取ります。仕様がトリガー配列のサイズと呼ぶフィールドを、Juntei は、Windows の書き込み方と plaso の読み取り方に合わせて、トリガーの数として読み取ります。互換性のあるライセンスで公開されているほかの `.job` ファイルは見つかりませんでした (DFIR Artifact Museum にあるのはタスク XML だけです)。

## Windows ファイアウォールのログ { #windows-firewall-logs }

`parse-file firewall` は、各ログの `#Fields` ヘッダーに従ってログを独自に読み取ります。比較のために Python で別途作成した、Juntei とコードを共有しない読み取り処理は、16 個のテスト ログにある 530 件のレコードすべてのフィールド (11,660 個) で、CSV、JSON、JSONL のどの出力でも同じ値を得ます。各レコードの問題の数も一致します。テスト ログは、Windows 11 バージョン 26H2 がラボの VM で書き込んだ 3 つのログ (`INFO-EVENTS-LOST` 行を 1 つ含む現在のログと、別々のローテーションで作られた 2 つの `pfirewall.log.old` ファイル。そのうち 1 つには NUL のパディングがあり、アドレスはすべて置き換えています)、17 フィールドのレイアウトの plaso の公開テスト ログ、そして Windows Vista から Windows 10 までのレイアウト、別のフィールド順と時刻形式、繰り返されるヘッダーとないヘッダー、破損した行を含む合成ログです。plaso のログからは、plaso のテストが期待する 15 個のエントリと、そのうちの 1 つについてテストが確認する 10 個の値すべてが得られます。時刻、両方のアドレスとポート、サイズ、TCP フラグ、シーケンス番号、確認応答番号、ウィンドウ サイズです。Juntei のテストでは、Windows 11 のログのすべてのレコードを、その元の行のフィールドとも照合しています。

## Web サーバーのアクセスログ { #web-server-access-logs }

`parse-file web-access-logs` は、Apache httpd の mod_log_config、Nginx のログ モジュール、Tomcat の AccessLogValve の文書化された形式に従って、ログを独自に読み取ります。テストに使用するログは、plaso の Apache テスト ログ、DFIR Artifact Museum の Nginx ログ、Apache httpd 2.4.71、Nginx 1.30.6、Apache Tomcat 10.1.63 がテストのために書き込んだログ (common 形式と combined 形式、Apache の `vhost_common`、Debian の `vhost_combined`、Nginx の `main`、追加フィールドのある形式による 10 個のログ)、そして合成ファイルです。サーバーが書き込んだログには、攻撃や各サーバーが書き込むエスケープを含む、同じ 29 個のリクエストが記録されています。合成ファイルは、まれな変種、破損した行、ローテーションされたコピーと gzip 圧縮されたコピー、アクセスログではないファイルを網羅しています。

比較のために Python で別途作成した読み取り処理は、文書化された形式から作った正規表現で各行を照合し、各サーバーのソース コードから取ったエスケープの規則でデコードします。23 個のアクセスログ (391 行) で、この読み取り処理は、アクセスログの行ではない同じ 11 行を見つけ、残りの 380 行のそれぞれで同じ 18 個の値 (計 6,840 個) を得ます。また、CSV 出力には JSONL と同じ値が含まれます (9,384 セル)。plaso の Apache テスト ログからは、plaso のテストが期待する 14 個のエントリと値が得られます。さらに Juntei は、plaso が警告を出してスキップする 8 行目も残し、plaso がそのまま残す `\"` をデコードします。

Sigma スキャンについては、各ファイルのリクエストを同じフィールドを持つ IIS W3C ログに書き出し、`parse-file iis --sigma` でスキャンしました。両方に適用される 20 個の同梱検知ルールは、同じ 362 個のリクエストで同じ 148 件のアラートを出しました。テスト ファイルのバイトをランダムに変更、挿入、切り捨てた 3,000 個のコピーでは、Juntei はすべてのファイルを止まることなく読み取りました。

## レジストリ由来のアーティファクト { #registry-derived-artifacts }

[ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser) は、割り当て済みのキーと値、ダーティ ハイブでのトランザクション ログの再生、空きセルからの復元、セル スラック、ハイブ ビンの外にあるデータ、再生によって削除または置き換えられたレコードについて、[yarp](https://github.com/msuhanov/yarp) と比較しています。アーティファクトごとの比較には、次のものがあります。

- Windows 7 とダーティな Windows 11 の `SYSTEM` ハイブにあるサービス、値、障害時のアクション
- 公開されている 9 つの `NTUSER.DAT` ハイブで、yarp と libfwsi を使ってデコードした RecentDocs
- Windows 7 ～ 11、Server 2012 R2、Server 2022 にわたる、公開されている 7 つの `SOFTWARE` ハイブで、yarp を使って独立にデコードしたスケジュールされたタスク
- 公開されている 7 つの `SAM` ハイブで、`dissect.target` と比較した SAM アカウントの構造

参照したツール、形式の調査、仕様、公開されている証拠の入手元の一覧は、[謝辞](../acknowledgements.md)を参照してください。

## WMI リポジトリ { #wmi-repository }

Windows 7、Windows 10 22H2、Windows 11、Windows Server 2016 および 2019 で取得したデータで検証しました。

公開されている Windows 7 の 3 つのリポジトリで、インデックス上の全 5,936 インスタンスが修正済み python-cim の参照結果と一致しました。名前空間、クラス、24,356 個のプロパティ値、ヘッダーの 2 つの時刻をマイクロ秒単位で比較しました。埋め込みオブジェクトはオフセットで比較しました。

[Mandiant FLARE, Windows 7](https://github.com/mandiant/flare-wmi/tree/b0a5a094ff9ca7d7a1c4fc711dc00c74dec4b6b1/python-cim/tests/repos/win7) · [Sootmark WMI, python-cim](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)

```bash
cargo test --locked --test wmi_repository_cli
```
