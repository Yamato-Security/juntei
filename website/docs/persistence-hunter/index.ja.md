# Persistence Hunter { #persistence-hunter }

永続化とは、コードを再び実行させるための仕組みです。Windows の起動時、ユーザーのサインイン時、アプリケーションを開いたとき、スケジュールされた時刻になったとき、あるいはそのほかのイベントが起きたときに、コードが実行されます。攻撃者は、正規のソフトウェアが更新、デバイスのサポート、セキュリティ、管理に使うのと同じ設定を悪用できます。

`juntei persistence-hunter` は、取得した Windows の証拠をオフラインで調べ、これらの仕組みと、関連するアカウントや保護設定の異常を対象とする **131 個のチェック** を実行します。レジストリ ハイブ、タスク ファイル、スクリプト、アプリケーションの設定、一部のデータベースのレコードを読み取ります。

このページでは、実装されているすべてのチェックを説明します。すべてのオプション、出力フィールド、プロファイル、タイムスタンプの扱いについては、[コマンド ガイド](../commands/persistence-hunter.md) を参照してください。[謝辞](acknowledgements.md) には、Python の PyrsistenceSniper プロジェクトと、元になった PowerShell の PersistenceSniper ツールへのリンクがあります。

## 調査を開始する { #start-an-investigation }

```bash
juntei persistence-hunter -d evidence/ --min-severity info -o PersistenceHunter.csv --coverage Coverage.csv
```

候補をすべて一覧にするには、`--min-severity info` を使います。手動で実行するコマンドの既定値は `medium` です。そのプロファイルでは、ペイロードや署名者の証拠がないために完全な比較ができない場合でも、許可ルールへの部分一致を `LOW` に分類することがあります。許可ルールへの一致も、見慣れないエントリであることも、それだけで悪意の有無を決めるものではありません。`auto-parse` はすでにすべての重大度を残しており、検出結果を各コンピューターの `Persistence/` カテゴリに書き込みます。

特定の仕組みに絞るには、以下の各チェックの **チェック ID** をコピーします。

```bash
juntei persistence-hunter --list-checks
juntei persistence-hunter -d evidence/ --check run_keys,scheduled_task_files --min-severity info -o focused.csv
```

このコマンドは、既定で共有のワーカー プールを使います。ワーカーを 4 つにするには `-T 4` を、シングルスレッドでスキャンするには `-T 1` を追加します。入力には複数のコンピューターを含めることができ、それぞれの証拠は別々に扱われます。

## 検出結果を証拠として読む { #read-findings-as-evidence }

| 確認したいこと | 調べる項目 |
|---|---|
| 何が、どこに設定されていたか | `CheckId`、`Path`、引数を含む `Value` 全体。`SourceFile` をたどって、取得したハイブ、ファイル、データベースを確認します。 |
| 対象は収集データの中に存在するか | `ResolvedPath`、`ResolutionStatus`、`Exists`。収集されていない参照、あいまいな参照、サポートされていない参照は不明として扱われます。Juntei が分析者のコンピューターにあるファイルで代用することはありません。 |
| 設定は有効か | 実際のトリガー、有効化フラグ、選択されたコントロール セット、Windows とアプリケーションのバージョン、ユーザー、アーキテクチャ。一部のチェックは、有効でない設定もあえて残します。 |
| これは攻撃か | `Severity` と `PolicyReason` は、プロファイルとの一致を説明するものであり、判定ではありません。想定されるソフトウェア、コマンド全体、ファイルのハッシュ、実行を示す別の証拠、前後のタイムラインと比較してください。 |
| 誰が実行できたか | `AccessGained` は、スコープや状況を示す手がかりです。コンピューター全体の設定には `SYSTEM` と示されることがよくありますが、起動されたプロセスが SYSTEM として実行されたことの証明にはなりません。タスクのプリンシパルや BITS の所有者 SID がある場合は、より具体的な状況がわかります。 |
| いつ変更されたか | `KeyLastWrite` は、レジストリ キー全体の日時を示します。`LastChange`、`ChangeSource`、`ChangeEvidence` は、可能な場合に行われる MFT/EVTX との別の関連付けの結果を示します。どちらも、それだけでペイロードの実行日時を示すものではありません。 |
| 復元された状態はどの程度信頼できるか | トランザクション ログの再生で得られた証拠、カービングで得られた証拠、破損した証拠、欠けている証拠、限られた証拠について、`RecordStatus`、`Coverage.csv`、警告を確認します。復元された過去のレコードは、現在はもう有効でない場合があります。 |
| 名前が示された発行元は信頼できるか | `Signer` と `SignerStatus` は、参考情報としての PE/証明書/カタログのメタデータです。Juntei は、Authenticode 署名や証明書の信頼性を検証しません。 |

検出結果がないからといって、永続化がないことの証明にはなりません。カバレッジの行が `complete` であることは、該当する収集済みのソースを読み取ったことを意味します。取得したデータに、関連するすべてのファイル、すべてのユーザー、考えられるすべての Windows の永続化の仕組みが含まれていることを意味するわけではありません。ほかのカバレッジの状態は、ソースがないチェック、一部しか処理できなかったチェック、無効にされたチェック、失敗したチェックを示します。このハンターは、ライブ メモリ、ネットワーク、クラウド ID を調べるものではありません。

## カタログと場所の表記 { #catalogue-and-location-notation }

カタログは PyrsistenceSniper をもとにしており、ネイティブの `start_menu_com` チェックを加えています。以下の説明は、Juntei のネイティブの動作を、証拠に関する制限も含めて記載したものです。**レジストリに基づくチェックが 116 個、ファイル/リポジトリに基づくチェックが 15 個**あります。一部のファイルのチェックはレジストリのデータも組み合わせて使うため、これらは実装上の数であり、互いに重ならない取得要件の数ではありません。以下では、仕組みを調査の目的ごとにグループ分けし、各グループ内ではチェック ID のアルファベット順に並べています。

- `HKLM\SYSTEM`、`HKLM\SOFTWARE`、`HKLM\SAM` は、取得したコンピューターのハイブを指します。通常は `Windows\System32\config` から収集され、トランザクション ログがあれば一緒に収集されます。
- `HKU\<user>` は、該当するユーザーの取得済みハイブを意味します。ほとんどのユーザー設定は NTUSER.DAT から読み取ります。クラスの登録は、該当箇所に記載したとおり、`AppData\Local\Microsoft\Windows\UsrClass.dat` から読み取る場合があります。
- `<ControlSet>` は、SYSTEM で選択されている使用中のコントロール セットを意味します。DSRM のチェックで追加で調べる過去のコントロール セットの場所は、以下に明記しています。それらを確認するときは、`SYSTEM\Select` も確認してください。
- `<name>` は、パスの中で変化する部分を表します。レジストリの対象を示す表では、`<child>` は直下の子キーの登録を意味し、無制限に再帰的にたどることを意味するものではありません。明示的に再帰的にたどるチェックでは、そのたどり方を別に説明しています。Office のパスの角かっこは、省略可能なバージョンを示します。
- 表には、そのチェックが選択する実際のコンピューターとユーザーのビューを記載しています。32 ビットのビューは、実装されている場合に記載しています。すべてのチェックが、考えられるすべてのアーキテクチャやビューを調べるとは考えないでください。
- 汎用的な値のチェックは、空ではない設定済みのエントリを出力します。該当する場合は、複数文字列の各要素や数値のゼロも含みます。これらのチェック自体は、悪意のあるペイロード、有効なトリガー、実行の成功を条件としていません。より絞り込んだ条件を使うチェックでは、チェックごとにその条件を記載しています。

ATT&CK ID は、カタログから引き継いだマッピングであり、さらに調べるためのリンクです。悪用される可能性を示すものであり、攻撃者がそのテクニックを実行したという判定ではありません。保護設定や診断に関するチェックは、単独の永続化の仕組みではなく、悪用を可能にする条件を示している場合があります。

| 仕組みのグループ | チェック数 |
|---|---:|
| [ブート、サインイン、スタートアップ](#boot-sign-in-and-startup) | 32 |
| [サービスとシステム拡張](#services-and-system-extensions) | 13 |
| [スケジュールされたタスク](#scheduled-tasks) | 3 |
| [WMI、BITS、その他のイベント トリガー](#wmi-bits-and-other-event-triggers) | 11 |
| [エクスプローラー、COM、ファイルまたは URL のハンドラー](#explorer-com-and-file-or-url-handlers) | 15 |
| [Office アプリケーションとアドイン](#office-applications-and-add-ins) | 7 |
| [デバッガー、クラッシュ ハンドラー、互換性シム](#debuggers-crash-handlers-and-compatibility-shims) | 13 |
| [.NET ランタイムとプロファイラーの設定](#net-runtime-and-profiler-settings) | 7 |
| [DLL と実行ファイルの検索先のオーバーライド](#dll-and-executable-lookup-overrides) | 18 |
| [アカウントとサインイン画面での表示](#accounts-and-sign-in-visibility) | 4 |
| [認証コンポーネントと資格情報の保護](#authentication-components-and-credential-protection) | 8 |
| **合計** | **131** |

## ブート、サインイン、スタートアップ { #boot-sign-in-and-startup }

これらの設定は、ブート、サインイン、デスクトップの初期化の間にコマンドやライブラリが実行されるようにします。Windows のバージョンと該当するユーザーを確認してください。設定が古くて使われていない場合や、無効になっている場合、攻撃者ではなくキオスク用に設定されている場合もあります。

### Active Setup {#active_setup}

**チェック ID:** `active_setup` · **カタログの ATT&CK:** [T1547.014](https://attack.mitre.org/techniques/T1547/014/)

**Juntei がチェックする内容:** ネイティブ ビューと 32 ビット ビューで、コンピューター全体の Active Setup コンポーネントの登録から `StubPath` を読み取ります。Windows は、ユーザーのプロファイルを準備するときにこれらのコマンドを使うことがあります。このチェックは、プレースホルダーとして使われる値 `U` と `/UserInstall` そのものはスキップします。

**調べる証拠:**

- `HKLM\SOFTWARE\Microsoft\Active Setup\Installed Components\<component>\StubPath` と、対応する `Wow6432Node` のツリー。

**調査方法:** 各コンポーネントを、インストールされている製品と照らし合わせ、コマンドの引数を調べます。コンピューター全体の登録によって、サインインするユーザーのセッションで実行が行われることがあります。出力の `SYSTEM` というラベルは設定のスコープを示すものであり、実行されたプロセスのトークンを証明するものではありません。

### Boot Execute {#boot_execute}

**チェック ID:** `boot_execute` · **カタログの ATT&CK:** [T1547.001](https://attack.mitre.org/techniques/T1547/001/)

**Juntei がチェックする内容:** Session Manager の `BootExecute` 複数文字列値を読み取り、空ではない各エントリを個別に保持します。ブートの初期段階に実行されるよう設定されたコマンドを記録します。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SYSTEM\<ControlSet>\Control\Session Manager` | `BootExecute` |

**調査方法:** `autocheck autochk *` はよく見られる既定値で、ディスク ツールが正規のエントリを追加することもあります。追加されたコマンドとそのファイルを調べてください。ただし、既定以外のエントリがすべて実行された、あるいは悪意があると決めつけないでください。

### Boot Verification Program {#boot_verification_program}

**チェック ID:** `boot_verification_program` · **カタログの ATT&CK:** [T1547.001](https://attack.mitre.org/techniques/T1547/001/)

**Juntei がチェックする内容:** `BootVerificationProgram` の `ImagePath` を読み取ります。これは、ブートの検証に関連する実行ファイルの場所です。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SYSTEM\<ControlSet>\Control\BootVerificationProgram` | `ImagePath` |

**調査方法:** この古い仕組みが、取得した Windows のバージョンとブート構成で使われるかどうかを確認します。対象のファイルを解決し、その用途を、想定されるブート管理ソフトウェアと比較します。

### Explorer の Load 値 {#explorer_load}

**チェック ID:** `explorer_load` · **カタログの ATT&CK:** [T1547.001](https://attack.mitre.org/techniques/T1547/001/)

**Juntei がチェックする内容:** Windows のサインイン時の初期化設定に関連する `Load` 値を、コンピューターとユーザーのハイブから読み取ります。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Windows` | `Load` |
| `HKU\<user>\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Windows` | `Load` |

**調査方法:** 見慣れないコマンド、ユーザーが書き込める場所、コンテンツを取得またはデコードする引数を調べます。この仕組みが使われるかどうかと、実際に実行されたかどうかは、別々に確認してください。結果が空でも、ほかのサインイン時の仕組みまで調べたことにはなりません。

### Font Drivers {#font_drivers}

**チェック ID:** `font_drivers` · **カタログの ATT&CK:** [T1547](https://attack.mitre.org/techniques/T1547/)

**Juntei がチェックする内容:** 旧来の `Font Drivers` レジストリ キーにある空ではない値を、ライブラリの登録の候補として列挙します。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Font Drivers` | 空ではないすべての値 |

**調査方法:** これは、通常とは異なる旧来の設定箇所として扱ってください。ライブラリが読み込まれうると結論づける前に、その Windows のバージョンでサポートされているかどうかと、参照されているライブラリを確認し、実際に使われたことをプロセスやイメージの読み込みの証拠で裏付けてください。

### グループ ポリシー拡張 DLL {#gp_extension_dlls}

**チェック ID:** `gp_extension_dlls` · **カタログの ATT&CK:** [T1574.001](https://attack.mitre.org/techniques/T1574/001/)

**Juntei がチェックする内容:** Winlogon の下にある直下の各グループ ポリシー拡張の登録から `DllName` を読み取ります。これらの DLL は、ポリシーの処理を拡張します。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon\GPExtensions\<child>` | `DllName` |

**調査方法:** 管理製品やセキュリティ製品が拡張をインストールすることがあります。拡張の GUID と DLL を想定される製品と照らし合わせ、実行されたと判断する前に、ポリシーの処理とイメージの読み込みの証拠を調べてください。

### グループ ポリシー スクリプト {#gp_scripts}

**チェック ID:** `gp_scripts` · **カタログの ATT&CK:** [T1037.001](https://attack.mitre.org/techniques/T1037/001/)

**Juntei がチェックする内容:** 取得したローカル グループ ポリシーの登録ファイル `scripts.ini` と `psscripts.ini` から、コマンドとパラメーターの組を解析します。ユーザーごとのローカル ポリシーの保存場所も対象です。スタートアップ/シャットダウンとログオン/ログオフのセクションでは、設定されたコマンドと引数をそのまま保持し、コンピューターのセクションとユーザーのセクションを区別します。

**調べる証拠:**

- `Windows\System32\GroupPolicy\Machine\Scripts\scripts.ini` / `psscripts.ini` と、それに相当する `GroupPolicy\User\Scripts` のファイル。
- `Windows\System32\GroupPolicyUsers\<SID>\User\Scripts\scripts.ini` / `psscripts.ini`。

**調査方法:** 調べるのは、実装されているローカル ポリシーの登録場所だけです。SYSVOL/GPO の完全な監査ではありません。ポリシー ディレクトリの下の別の場所にスクリプト ファイルが置かれているだけでは、登録されているとはいえません。登録を、ポリシーの処理と実行の証拠と関連付けてください。

### ログオン スクリプト (UserInitMprLogonScript) {#logon_scripts}

**チェック ID:** `logon_scripts` · **カタログの ATT&CK:** [T1037.001](https://attack.mitre.org/techniques/T1037/001/)

**Juntei がチェックする内容:** ユーザーの `UserInitMprLogonScript` 環境変数の値を読み取ります。この値で、そのユーザーのサインイン時に実行するスクリプトを指定できます。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKU\<user>\Environment` | `UserInitMprLogonScript` |

**調査方法:** 承認されたログオン スクリプトと比較し、実際のスクリプトを調べます。この値は、その後にサインインや実行があったことを証明するものではありません。また、ドメインから配布されるスクリプトについては、ポリシーに関する追加の証拠が必要です。

### Platform Execute {#platform_execute}

**チェック ID:** `platform_execute` · **カタログの ATT&CK:** [T1547.001](https://attack.mitre.org/techniques/T1547/001/)

**Juntei がチェックする内容:** Session Manager の空ではない各 `PlatformExecute` エントリを読み取ります。プラットフォームに関連するブート時の初期化のために指定されたプログラムがわかります。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SYSTEM\<ControlSet>\Control\Session Manager` | `PlatformExecute` |

**調査方法:** ハードウェアやプロビジョニングのワークフローで、エントリの存在を説明できる場合があります。この Windows ビルドのブート処理でこの値が使われるかどうかを確認し、値の名前から攻撃だと推測するのではなく、参照されているイメージを調べてください。

### RDP クライアント拡張 DLL {#rdp_clx_dll}

**チェック ID:** `rdp_clx_dll` · **カタログの ATT&CK:** [T1547.001](https://attack.mitre.org/techniques/T1547/001/)

**Juntei がチェックする内容:** ターミナル サーバーの既定のユーザー構成にある `ClxDllPath` を、RDP に関連する拡張の場所の候補として読み取ります。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SYSTEM\<ControlSet>\Control\Terminal Server\DefaultUserConfiguration` | `ClxDllPath` |

**調査方法:** Windows と RDP のバージョン、インストールされている拡張を確認します。DLL が設定されていれば、イメージの読み込みを分析する手がかりになります。レジストリの値だけでは、RDP 接続や DLL の読み込みが行われたことはわかりません。

### RDP 仮想チャネル DLL {#rdp_virtual_channel}

**チェック ID:** `rdp_virtual_channel` · **カタログの ATT&CK:** [T1547.001](https://attack.mitre.org/techniques/T1547/001/)

**Juntei がチェックする内容:** コンピューター全体の Terminal Server Client の `Default\AddIns` の登録の下にある値を列挙します。バイナリ値は可能な場合 UTF-16LE としてデコードし、使用できる拡張のパスを残します。

**調べる証拠:**

- `HKLM\SOFTWARE\Microsoft\Terminal Server Client\Default\AddIns\<add-in>`: すべての値。

**調査方法:** RDP クライアントやデバイス リダイレクトの製品は、正規にアドインを登録します。実際の DLL やコマンドと、関連するクライアントのセッションを調べてください。アドインの下の値がすべて実行ファイルのパスであるとは限りません。

### RDP WDS スタートアップ プログラム {#rdp_wds_startup}

**チェック ID:** `rdp_wds_startup` · **カタログの ATT&CK:** [T1547.001](https://attack.mitre.org/techniques/T1547/001/)

**Juntei がチェックする内容:** RDP の Windows ステーション ドライバーの設定から `StartupPrograms` を読み取ります。リモート セッションの開始時に実行するよう設定されたプログラムがわかります。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SYSTEM\<ControlSet>\Control\Terminal Server\Wds\rdpwd` | `StartupPrograms` |

**調査方法:** `rdpclip` はよく見られるエントリです。追加されたエントリとホストの RDP の設定を調べ、設定されたプログラムが実際に起動したかどうかは、セッションやプロセスの記録で判断してください。

### レジストリの Run キー {#run_keys}

**チェック ID:** `run_keys` · **カタログの ATT&CK:** [T1547.001](https://attack.mitre.org/techniques/T1547/001/)

**Juntei がチェックする内容:** コンピューターとユーザーのハイブから Run、RunOnce、RunEx、RunOnceEx、ポリシーの Explorer Run の値を列挙し、表に記載したコンピューターの 32 ビットのキーも列挙します。RunEx/RunOnceEx のセクションは、上限と循環のチェックを設けてたどります。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Run` | 空ではないすべての値 |
| `HKU\<user>\SOFTWARE\Microsoft\Windows\CurrentVersion\Run` | 空ではないすべての値 |
| `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\RunOnce` | 空ではないすべての値 |
| `HKU\<user>\SOFTWARE\Microsoft\Windows\CurrentVersion\RunOnce` | 空ではないすべての値 |
| `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\RunEx` | 空ではないすべての値 |
| `HKU\<user>\SOFTWARE\Microsoft\Windows\CurrentVersion\RunEx` | 空ではないすべての値 |
| `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\RunOnceEx` | 空ではないすべての値 |
| `HKU\<user>\SOFTWARE\Microsoft\Windows\CurrentVersion\RunOnceEx` | 空ではないすべての値 |
| `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Explorer\Run` | 空ではないすべての値 |
| `HKU\<user>\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Explorer\Run` | 空ではないすべての値 |
| `HKLM\SOFTWARE\Wow6432Node\Microsoft\Windows\CurrentVersion\Run` | 空ではないすべての値 |
| `HKLM\SOFTWARE\Wow6432Node\Microsoft\Windows\CurrentVersion\RunOnce` | 空ではないすべての値 |
| `HKLM\SOFTWARE\Wow6432Node\Microsoft\Windows\CurrentVersion\RunOnceEx` | 空ではないすべての値 |

**調査方法:** ソフトウェアの更新プログラムやタスク トレイのアプリケーションがよく見られます。実行ファイル、コマンドの引数、ユーザーのコンテキストを比較してください。RunOnce のエントリは使われた後に消えることがあります。取得した状態は、過去のサインインの完全な履歴ではありません。

### RunServices (レガシー) {#run_services}

**チェック ID:** `run_services` · **カタログの ATT&CK:** [T1547.001](https://attack.mitre.org/techniques/T1547/001/)

**Juntei がチェックする内容:** コンピューター全体の旧来の `RunServices` キーにある値を列挙します。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\RunServices` | 空ではないすべての値 |

**調査方法:** これは過去に使われていた設定箇所であり、最新の Windows ビルドで実行されることを保証するものではありません。対象を調べ、そのオペレーティング システムで使われる仕組みかどうかを確認したうえで、実行を示す別の証拠を探してください。

### RunServicesOnce (レガシー) {#run_services_once}

**チェック ID:** `run_services_once` · **カタログの ATT&CK:** [T1547.001](https://attack.mitre.org/techniques/T1547/001/)

**Juntei がチェックする内容:** コンピューター全体の旧来の `RunServicesOnce` キーにある値を列挙します。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\RunServicesOnce` | 空ではないすべての値 |

**調査方法:** 空ではない値は、設定上の手がかりとして扱ってください。証拠の取得元の Windows のバージョンがこの仕組みをサポートしているか、展開ソフトウェアや互換性のためのソフトウェアでエントリの存在を説明できるかを確認します。

### S0 Initial Command {#s0_initial_command}

**チェック ID:** `s0_initial_command` · **カタログの ATT&CK:** [T1547.001](https://attack.mitre.org/techniques/T1547/001/)

**Juntei がチェックする内容:** Session Manager から `S0InitialCommand` を、セッション 0 の初期化コマンドの候補として読み取ります。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SYSTEM\<ControlSet>\Control\Session Manager` | `S0InitialCommand` |

**調査方法:** 取得した Windows のビルドとブートの状態で、この設定が使われるかどうかを確認します。設定されたコマンドは、ブート時に実行されたことをタイムスタンプ付きで記録したものではありません。そのファイルを調べ、ブートやプロセスのテレメトリと関連付けてください。

### Session Manager の Execute {#session_manager_execute}

**チェック ID:** `session_manager_execute` · **カタログの ATT&CK:** [T1547.001](https://attack.mitre.org/techniques/T1547/001/)

**Juntei がチェックする内容:** Session Manager から空ではない `Execute` エントリを読み取り、セッションの初期化のために指定されたプログラムを示します。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SYSTEM\<ControlSet>\Control\Session Manager` | `Execute` |

**調査方法:** 想定されるイメージのベースラインと比較し、見慣れないネイティブ実行ファイルやパスを調べます。実行されたと主張する前に、変更の後に該当するブートやセッションがあったかどうかを確認してください。

### Session Manager の SubSystems {#session_manager_subsystems}

**チェック ID:** `session_manager_subsystems` · **カタログの ATT&CK:** [T1547](https://attack.mitre.org/techniques/T1547/)

**Juntei がチェックする内容:** Session Manager の `SubSystems` キーにある `Windows` 値を読み取ります。この値は、Windows サブシステムのコマンドを設定します。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SYSTEM\<ControlSet>\Control\Session Manager\SubSystems` | `Windows` |

**調査方法:** 通常のコマンドは長く、バージョンによって異なります。値全体と引数を、同じビルドの信頼できるベースラインと比較してください。重要なサブシステムの設定を変更すると、起動できなくなることもあります。

### Setup Execute {#setup_execute}

**チェック ID:** `setup_execute` · **カタログの ATT&CK:** [T1547.001](https://attack.mitre.org/techniques/T1547/001/)

**Juntei がチェックする内容:** Session Manager の `SetupExecute` エントリを読み取り、起動時に実行するよう設定されたセットアップ関連のコマンドを対象にします。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SYSTEM\<ControlSet>\Control\Session Manager` | `SetupExecute` |

**調査方法:** インストール、アップグレード、回復の作業で、正規のエントリが作成されることがあります。この設定を永続化によるものと判断する前に、セットアップのログや参照されているイメージと照らし合わせてください。

### Shell Folders によるスタートアップ フォルダーのリダイレクト {#shell_folders_startup}

**チェック ID:** `shell_folders_startup` · **カタログの ATT&CK:** [T1547.001](https://attack.mitre.org/techniques/T1547/001/)

**Juntei がチェックする内容:** Shell Folders と User Shell Folders の両方にある `Startup` と `Common Startup` を、既定のスタートアップ フォルダーの場所と比較します。既定以外へのリダイレクトを報告し、収集されたリダイレクト先のフォルダーの内容も調べます。

**調べる証拠:**

- `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Shell Folders` と `User Shell Folders`: `Common Startup`。
- NTUSER.DAT 内の同等の `Software\Microsoft\Windows\CurrentVersion\Explorer` の設定: `Startup`。加えて、リダイレクト先で取得されたファイル。

**調査方法:** リダイレクトされたスタートアップ フォルダーは自動起動を隠すことがありますが、正規のリダイレクトもあります。パスは取得した証拠の中で解決できる必要があります。リダイレクト先が収集されていない場合は不明であり、フォルダーが空だったことの証明にはなりません。

### Shell Launcher のオーバーライド {#shell_launcher}

**チェック ID:** `shell_launcher` · **カタログの ATT&CK:** [T1547.001](https://attack.mitre.org/techniques/T1547/001/)

**Juntei がチェックする内容:** SOFTWARE から、ポリシーの `Shell` 値と、`system.ini` の boot セクションの Shell の対応付けを読み取ります。これらは、シェルを選択するための別の設定箇所です。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Policies\Microsoft\Windows\System` | `Shell` |
| `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\IniFileMapping\system.ini\boot` | `Shell` |

**調査方法:** キオスクやアプリケーション専用のアプライアンスでは、意図的に Explorer を置き換えることがあります。選択されているシェルをコンピューターの役割と比較し、該当するセッションでその設定が有効だったことを確認してください。

### スタートアップ フォルダー {#startup_folder}

**チェック ID:** `startup_folder` · **カタログの ATT&CK:** [T1547.001](https://attack.mitre.org/techniques/T1547/001/)

**Juntei がチェックする内容:** ユーザーごとの既定のスタートアップ フォルダーと共通のスタートアップ フォルダーの直下にあるファイルを調べます。スタートアップ フォルダーのリダイレクトがあれば、最初に見つかったものに従います。収集された `.lnk` を解析できる場合は、ショートカットのリンク先も復元します。

**調べる証拠:**

- `ProgramData\Microsoft\Windows\Start Menu\Programs\Startup` と `Users\<user>\AppData\Roaming\Microsoft\Windows\Start Menu\Programs\Startup`。
- コンピューターとユーザーの Shell Folders および User Shell Folders の設定にある、該当する `Common Startup` / `Startup` のリダイレクト。

**調査方法:** スタートアップのリンクやファイルによって、サインイン時に正規のアプリケーションが起動することがあります。ファイル名だけでなく、リンク先の引数も調べてください。共通のフォルダーは共有の設定場所であり、起動されたプログラムが SYSTEM のトークンを使ったことを証明するものではありません。

### ターミナル サービスの初期プログラム {#ts_initial_program}

**チェック ID:** `ts_initial_program` · **カタログの ATT&CK:** [T1547.001](https://attack.mitre.org/techniques/T1547/001/)

**Juntei がチェックする内容:** ターミナル サービスのポリシーの `InitialProgram` と、コンピューターのターミナル サーバーのインストール モード用の Run/RunOnce/RunOnceEx の設定を読み取ります。入れ子になった RunOnceEx のセクションも、範囲を制限してたどります。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Policies\Microsoft\Windows NT\Terminal Services` | `InitialProgram` |
| `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Terminal Server\Install\Software\Microsoft\Windows\CurrentVersion\Run` | 空ではないすべての値 |
| `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Terminal Server\Install\Software\Microsoft\Windows\CurrentVersion\RunOnce` | 空ではないすべての値 |
| `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Terminal Server\Install\Software\Microsoft\Windows\CurrentVersion\RunOnceEx` | 空ではないすべての値 |

**調査方法:** リモート アプリケーションの展開で、これらの設定が意図的に使われることがあります。影響を受けるセッションを特定し、設定されたコマンドをプロセスの証拠でたどってください。登録だけでは、リモート ログオンがあったことはわかりません。

### Winlogon AppSetup {#winlogon_appsetup}

**チェック ID:** `winlogon_appsetup` · **カタログの ATT&CK:** [T1547.004](https://attack.mitre.org/techniques/T1547/004/)

**Juntei がチェックする内容:** Winlogon から `AppSetup` を読み取り、カンマ区切りのエントリを個別の候補に分割します。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon` | `AppSetup` |

**調査方法:** 各コンポーネントを、想定される Windows のセットアップやサインイン関連のソフトウェアと比較します。一覧の各エントリは、それぞれ実行が確認されたことを示すものではありません。また、その意味は Windows のバージョンや展開の状態によって変わることがあります。

### Winlogon GinaDLL {#winlogon_gina_dll}

**チェック ID:** `winlogon_gina_dll` · **カタログの ATT&CK:** [T1547.004](https://attack.mitre.org/techniques/T1547/004/)

**Juntei がチェックする内容:** 旧来の Winlogon の `GinaDLL` 置き換え設定を読み取ります。GINA は、以前の Windows で使われていたサインインの拡張モデルです。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon` | `GinaDLL` |

**調査方法:** Windows Vista 以降は `GinaDLL` を無視するため、この値は以前の設定の残骸か資格情報の窃取を狙った試みであり、有効なログオン拡張機能ではありません。参照されている DLL と、値が書き込まれた時期を検査します。

**さらに詳しい情報:** [Microsoft ドキュメント](https://learn.microsoft.com/en-us/windows/win32/secauthn/gina)。

### Winlogon MPNotify {#winlogon_mpnotify}

**チェック ID:** `winlogon_mpnotify` · **カタログの ATT&CK:** [T1547.004](https://attack.mitre.org/techniques/T1547/004/)

**Juntei がチェックする内容:** Winlogon の `mpnotify` のコマンド/ライブラリの設定を読み取ります。これは、サインインに関連する拡張の設定箇所です。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon` | `mpnotify` |

**調査方法:** 対象と引数を、同じバージョンの Windows のベースラインと比較します。コードが実行されたと判断する前に、バージョンによる動作の違いを確認し、その後のサインインと関連付けてください。

### Winlogon の Notify パッケージ {#winlogon_notify_packages}

**チェック ID:** `winlogon_notify_packages` · **カタログの ATT&CK:** [T1547.004](https://attack.mitre.org/techniques/T1547/004/)

**Juntei がチェックする内容:** Winlogon の `Notify` の直下にある各パッケージの登録から `DllName` を読み取ります。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon\Notify\<child>` | `DllName` |

**調査方法:** 通知パッケージは旧来の拡張の仕組みです。取得した Windows のバージョンがこれらを読み込むかどうかを確認し、承認された認証ソフトウェアと、説明のつかないライブラリを区別してください。

### Winlogon Shell {#winlogon_shell}

**チェック ID:** `winlogon_shell` · **カタログの ATT&CK:** [T1547.004](https://attack.mitre.org/techniques/T1547/004/)

**Juntei がチェックする内容:** コンピューター全体とユーザーごとの Winlogon の `Shell` 値を読み取り、デスクトップのシェルとして何が選択されているかを示します。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon` | `Shell` |
| `HKU\<user>\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon` | `Shell` |

**調査方法:** Explorer が一般的ですが、キオスクでは別のシェルを使うことがあります。追加されたコマンドや見慣れないパスを調べ、サインイン時にどのユーザーの有効な設定が適用されたかを判断してください。

### Winlogon System {#winlogon_system}

**チェック ID:** `winlogon_system` · **カタログの ATT&CK:** [T1547.004](https://attack.mitre.org/techniques/T1547/004/)

**Juntei がチェックする内容:** Winlogon の `System` 値を読み取り、カンマ区切りのエントリを個別の候補に分けます。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon` | `System` |

**調査方法:** これは、Windows のバージョンによって扱いが変わるサインイン設定の手がかりとして扱ってください。一覧を実行履歴とみなすのではなく、参照されているすべてのコンポーネントを調べ、実行の証拠で裏付けてください。

### Winlogon Taskman {#winlogon_taskman}

**チェック ID:** `winlogon_taskman` · **カタログの ATT&CK:** [T1547.004](https://attack.mitre.org/techniques/T1547/004/)

**Juntei がチェックする内容:** コンピューターとユーザーの Winlogon の `Taskman` 値を読み取り、タスク管理の代わりに使われるコマンドを調べます。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon` | `Taskman` |
| `HKU\<user>\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon` | `Taskman` |

**調査方法:** Windows のどの機能がこの設定を使うのか、また対象が想定どおりのものかを判断します。置き換えが設定されていても、ユーザーがその機能を呼び出したことの証明にはなりません。

### Winlogon Userinit {#winlogon_userinit}

**チェック ID:** `winlogon_userinit` · **カタログの ATT&CK:** [T1547.004](https://attack.mitre.org/techniques/T1547/004/)

**Juntei がチェックする内容:** コンピューターとユーザーの Winlogon の `Userinit` 値を読み取り、カンマ区切りのプログラムを分割します。末尾の空の項目は無視します。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon` | `Userinit` |
| `HKU\<user>\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon` | `Userinit` |

**調査方法:** 通常のエントリは、多くの場合 `userinit.exe` を指します。追加のエントリや変更されたパスを調べてください。該当するユーザーと、その後のサインインがあったことを確認します。`KeyLastWrite` はキー全体のものであり、この値に固有のものではありません。

### Winlogon VMApplet {#winlogon_vmapplet}

**チェック ID:** `winlogon_vmapplet` · **カタログの ATT&CK:** [T1547.004](https://attack.mitre.org/techniques/T1547/004/)

**Juntei がチェックする内容:** Winlogon の `VMApplet` コマンド設定を読み取ります。これは、システム アプレットを起動する古い設定箇所です。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon` | `VMApplet` |

**調査方法:** そのオペレーティング システムでこの設定が使われるかどうかと、想定されるアプレットを確認します。想定外のコマンドは調べる価値がありますが、それを起動するインターフェイスが開かれたことを示すものではありません。

## サービスとシステム拡張 { #services-and-system-extensions }

Windows のサービスや拡張可能なシステム コンポーネントには、実行ファイルや DLL を読み込む正規の方法が数多くあります。設定されたターゲットを、想定される製品、サービス アカウント、開始の設定、証拠ソースで裏付けられるインストール履歴と比較してください。

### DiagTrack DLL {#diagtrack_dll}

**チェック ID:** `diagtrack_dll` · **カタログの ATT&CK:** [T1574.001](https://attack.mitre.org/techniques/T1574/001/)

**Juntei がチェックする内容:** DiagTrack サービスの `ImagePath` を読み取ります。カタログでは DLL を想定した名前が付いていますが、このチェックが調べるのは、サービスに設定されたイメージのコマンドです。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SYSTEM\<ControlSet>\Services\DiagTrack` | `ImagePath` |

**調査方法:** サービスのベースラインや、サービス全般を対象とするチェックの結果と比較してください。同じ設定から複数のチェック結果が出ることがあります。候補の件数は、別々の攻撃の件数ではありません。

### DiagTrack Listener DLL {#diagtrack_listener_dll}

**チェック ID:** `diagtrack_listener_dll` · **カタログの ATT&CK:** [T1574.001](https://attack.mitre.org/techniques/T1574/001/)

**Juntei がチェックする内容:** DiagTrack-Listener の AutoLogger 設定から `FileName` を読み取ります。これは ETW の AutoLogger の設定であり、DLL が読み込まれた証拠ではありません。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SYSTEM\<ControlSet>\Control\WMI\Autologger\DiagTrack-Listener` | `FileName` |

**調査方法:** 生の値と、Windows のログ記録の設定を調べてください。カタログはこれを DLL のテクニックに分類していますが、このチェックは、値が読み込み可能な DLL であることを検証せず、この値を通じて実行されたことも証明しません。

### Netsh ヘルパー DLL {#netsh_helper}

**チェック ID:** `netsh_helper` · **カタログの ATT&CK:** [T1546.007](https://attack.mitre.org/techniques/T1546/007/)

**Juntei がチェックする内容:** コンピューター全体の `NetSh` ヘルパー登録キーにある、空でない値を列挙します。ヘルパーは、DLL で実装したコマンドで `netsh.exe` を拡張できます。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Microsoft\NetSh` | 空でないすべての値 |

**調査方法:** ネットワーク製品がヘルパーをインストールすることがあります。各値を想定される製品と照合し、解決されたライブラリを調べたうえで、関連する netsh の実行やイメージの読み込みを探してください。

### 印刷モニター {#print_monitors}

**チェック ID:** `print_monitors` · **カタログの ATT&CK:** [T1547.010](https://attack.mitre.org/techniques/T1547/010/)

**Juntei がチェックする内容:** 現在のコントロール セットで、直下にある各印刷モニターの登録から `Driver` を読み取ります。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SYSTEM\<ControlSet>\Control\Print\Monitors\<child>` | `Driver` |

**調査方法:** 印刷ソフトウェアやポート モニターは、正規の目的でスプーラーを拡張します。DLL と製品のメタデータをプリンターの一覧と比較し、スプーラーやイメージの読み込みの証拠で、実際に読み込まれたことを確認してください。

### 印刷プロセッサ {#print_processors}

**チェック ID:** `print_processors` · **カタログの ATT&CK:** [T1547.012](https://attack.mitre.org/techniques/T1547/012/)

**Juntei がチェックする内容:** x64 と x86 の印刷プロセッサの登録ツリーの下にある `Driver` を読み取ります。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SYSTEM\<ControlSet>\Control\Print\Environments\Windows x64\Print Processors\<child>` | `Driver` |
| `HKLM\SYSTEM\<ControlSet>\Control\Print\Environments\Windows NT x86\Print Processors\<child>` | `Driver` |

**調査方法:** サードパーティのプリンター スイートは、見慣れた Windows 既定のプロセッサ以外にもプロセッサを追加することがあります。悪意があると判断する前に、両方のアーキテクチャ、実際の DLL、インストールされているプリンター ソフトウェアを確認してください。

### サービス コントロール マネージャー拡張機能 {#scm_extension}

**チェック ID:** `scm_extension` · **カタログの ATT&CK:** [T1547.001](https://attack.mitre.org/techniques/T1547/001/)

**Juntei がチェックする内容:** サービス マネージャーの拡張ポイントである `ServiceControlManagerExtension` にある、空でない値を列挙します。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SYSTEM\<ControlSet>\Control\ServiceControlManagerExtension` | 空でないすべての値 |

**調査方法:** 指定されたライブラリと、この Windows のビルドがこの設定を使うかどうかを調べてください。ブートやサービスのアクティビティと関連付けてください。このチェックは登録を一覧にするもので、拡張機能が読み込まれたことを証明するものではありません。

### DNS サーバー レベル プラグイン DLL {#server_level_plugin_dll}

**チェック ID:** `server_level_plugin_dll` · **カタログの ATT&CK:** [T1574.001](https://attack.mitre.org/techniques/T1574/001/)

**Juntei がチェックする内容:** 現在の SYSTEM のコントロール セットで、DNS サービスの `ServerLevelPluginDll` 設定を読み取ります。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SYSTEM\<ControlSet>\Services\DNS\Parameters` | `ServerLevelPluginDll` |

**調査方法:** これは、DNS サーバーの役割を実行しているシステム (一部のドメイン コントローラーを含む) に関係します。DLL、サービス アカウント、サービスの再起動や読み込みの証拠を調べてください。役割が動作していない場合やインストールされていない場合は、結論が変わります。

### サービス障害時のコマンド {#service_failure_command}

**チェック ID:** `service_failure_command` · **カタログの ATT&CK:** [T1543.003](https://attack.mitre.org/techniques/T1543/003/)

**Juntei がチェックする内容:** 現在のコントロール セットで各サービスの `FailureCommand` を読み取り、設定された回復コマンドを明らかにします。

**調べる証拠:**

- `HKLM\SYSTEM\<ControlSet>\Services\<service>\FailureCommand`

**調査方法:** このコマンドが実行されるのは、サービスの回復アクションでこのコマンドが選択されていて、該当する障害が起きた場合だけです。回復の設定と、障害やプロセスの記録を調べてください。この値だけでは、回復アクションが有効であることは確定しません。

### SNMP 拡張エージェント DLL {#snmp_extension_agent}

**チェック ID:** `snmp_extension_agent` · **カタログの ATT&CK:** [T1574](https://attack.mitre.org/techniques/T1574/)

**Juntei がチェックする内容:** SNMP サービスの `ExtensionAgents` 登録キーにある値を列挙します。値は、DLL のパスを直接示すのではなく、別のレジストリの場所を示していることがあります。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SYSTEM\<ControlSet>\Services\SNMP\Parameters\ExtensionAgents` | 空でないすべての値 |

**調査方法:** 間接的な登録は手作業でたどってライブラリを特定し、SNMP がインストールされて使われていることを確認してください。この出力にある未解決の文字列は、DLL が存在しないことや悪意があることの証拠ではありません。

### タイム プロバイダー {#time_providers}

**チェック ID:** `time_providers` · **カタログの ATT&CK:** [T1547.003](https://attack.mitre.org/techniques/T1547/003/)

**Juntei がチェックする内容:** Windows Time の `TimeProviders` の直下にある登録から `DllName` を読み取ります。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SYSTEM\<ControlSet>\Services\W32Time\TimeProviders\<child>` | `DllName` |

**調査方法:** プロバイダーの有効化の設定と Windows Time サービスの状態は、別に確認してください。DLL のパスのチェックは、プロバイダーが有効であることを条件にしていません。時刻同期製品が、正規の代替プロバイダーを提供していることもあります。

### Windows サービス (ServiceDll) {#windows_service_dll}

**チェック ID:** `windows_service_dll` · **カタログの ATT&CK:** [T1543.003](https://attack.mitre.org/techniques/T1543/003/)

**Juntei がチェックする内容:** 現在の SYSTEM のコントロール セットで、各サービスの下にある `Parameters\ServiceDll` を読み取り、利用できる場合はサービス固有のタイムスタンプの証拠を付けます。

**調べる証拠:**

- `HKLM\SYSTEM\<ControlSet>\Services\<service>\Parameters\ServiceDll`

**調査方法:** `svchost.exe` のような共有ホストは、ペイロードの DLL ではありません。ライブラリ、サービス アカウント、開始状態と、対応するサービスのインストールやイメージの読み込みの証拠を調べてください。登録があっても、サービスが実行されたことの証明にはなりません。

**さらに詳しい情報:** [Microsoft ドキュメント](https://docs.microsoft.com/en-us/windows/win32/services/service-programs)。

### Windows サービス (ImagePath) {#windows_service_image_path}

**チェック ID:** `windows_service_image_path` · **カタログの ATT&CK:** [T1543.003](https://attack.mitre.org/techniques/T1543/003/)

**Juntei がチェックする内容:** 現在のコントロール セットで、サービスの `ImagePath` のコマンドを読み取ります。ImagePath がなく、種類が 1、2、8 のドライバーでは、暗黙のターゲットである `System32\drivers\<service>.sys` を保持します。

**調べる証拠:**

- `HKLM\SYSTEM\<ControlSet>\Services\<service>`: `ImagePath`、`Type`、補足的なサービスのメタデータ

**調査方法:** サービス アカウントと開始の設定は、出力にあるコンピューター全体のスコープのラベルとは別に確認してください。無効な登録や手動開始の登録も、一覧に含まれます。タイムスタンプには、あいまいな共有の実行ファイル パスよりも、サービス名に基づく証拠が優先して使われます。

**さらに詳しい情報:** [Microsoft ドキュメント](https://docs.microsoft.com/en-us/windows/win32/services/service-programs)。

### Windows Update サービスのスタートアップ DLL {#wu_service_startup_dll}

**チェック ID:** `wu_service_startup_dll` · **カタログの ATT&CK:** [T1574.001](https://attack.mitre.org/techniques/T1574/001/)

**Juntei がチェックする内容:** 現在のコントロール セットから、Windows Update サービスの `Parameters\ServiceDll` を読み取ります。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SYSTEM\<ControlSet>\Services\wuauserv\Parameters` | `ServiceDll` |

**調査方法:** このライブラリを、Windows のビルドと更新プログラムの適用状態が同じシステムのものと比較してください。これは汎用の ServiceDll の一覧と重複しており、別の 2 つ目の侵害を示すものではありません。

## スケジュールされたタスク { #scheduled-tasks }

タスク スケジューラは、XML ファイルと SOFTWARE ハイブの両方に設定を保存します。これらのソースはあわせて確認してください。タスクは、一度も実行されずに登録されていることがあります。また、収集データが不完全だと、非表示のタスクやゴースト タスクのように見えることがあります。

### スケジュールされたゴースト タスク {#ghost_task}

**チェック ID:** `ghost_task` · **カタログの ATT&CK:** [T1053.005](https://attack.mitre.org/techniques/T1053/005/)

**Juntei がチェックする内容:** SOFTWARE の TaskCache にある `Tree` と `Tasks` の登録を比較し、収集データにタスク ファイルがある場合は、対応するタスク XML ファイルを探します。

**調べる証拠:**

- `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Schedule\TaskCache\Tree` と `TaskCache\Tasks`
- ファイル システムとの比較に使う、取得した `Windows\System32\Tasks\<task path>` ファイル

**調査方法:** 対応する相手が見つからないのは、削除されたタスクや古いタスク、組み込みの登録、不完全な収集データが原因の場合があります。XML が 1 つも収集されていない場合、ファイル システムとの比較はできません。タスクが隠されている、または悪意があると判断する前に、カバレッジと、具体的にどこが食い違っているかを確認してください。

### 非表示のスケジュールされたタスク {#hidden_scheduled_task}

**チェック ID:** `hidden_scheduled_task` · **カタログの ATT&CK:** [T1053.005](https://attack.mitre.org/techniques/T1053/005/)

**Juntei がチェックする内容:** TaskCache の Tree の登録で、`SD` 値がないか、バイナリのセキュリティ記述子が空になっていないかを確認します。これらは、通常の列挙からタスクを隠す手口に関係する状態です。

**調べる証拠:**

- `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Schedule\TaskCache\Tree\<task>`: `SD` の有無とデータ、および TaskCache で対応する登録のメタデータ

**調査方法:** SD がない、または空であることは特定の設定上の異常であり、タスクが実行されたことや、悪意があることの証明ではありません。XML の `Hidden` 設定や任意の ACL の問題は別の状態であり、このチェックの判定条件ではありません。

**さらに詳しい情報:** [Microsoft ドキュメント](https://www.microsoft.com/en-us/security/blog/2022/04/12/tarrask-malware-uses-scheduled-task-defense-evasion/)。

### スケジュールされたタスク (XML ファイル) {#scheduled_task_files}

**チェック ID:** `scheduled_task_files` · **カタログの ATT&CK:** [T1053.005](https://attack.mitre.org/techniques/T1053/005/)

**Juntei がチェックする内容:** 取得したタスク XML を解析し、Exec のコマンドと引数、COM ハンドラーのクラス ID とデータを取り出します。プリンシパルは `Actions Context`/`Principal id` で選び、ユーザーとグループの ID を別々に保持して、SYSTEM、USER、UNKNOWN のいずれかを報告します。解決できなかった COM アクションも出力に残ります。

**調べる証拠:**

- `Windows\System32\Tasks\<task path>` の XML ファイル (Exec、ComHandler、利用可能なプリンシパルのフィールドを含む)
- 対応するユーザーについて取得した `UsrClass.dat` と NTUSER の `Software\Classes`、およびコンピューターの SOFTWARE の `Classes\CLSID` (ネイティブ ビューと 32 ビット ビュー)
- SID のプリンシパルに使う、取得した SOFTWARE の `ProfileList`。名前付きのプリンシパルでは、一意に一致する `user.DOMAIN` フォルダーを優先し、次に取得したローカル ホストのサフィックスを持つフォルダー、最後に修飾なしの `user` フォルダーを使います。これらの一致には、ヒューリスティックであることを示すラベルが明示的に付きます。本当にあいまいな場合は未解決のまま残し、そのことを検出結果とカバレッジに記録します。揮発性のレジストリ キーは必要ありません。
- マネージドの `CodeBase` (バージョンのサブキーを含む)、AppID の関連付け、AppID の `LocalService` に対応する SYSTEM のサービスの `ImagePath`

COM サーバーの候補には、`Description` にレジストリ上の出所が含まれます。実行ファイル名だけの AppID の関連付けは、推測したディレクトリを割り当てず、未解決のまま残します。ローカルの `file:` URL はデコードし、リモートの URL はネットワークにアクセスせずにそのまま記録します。ユーザー クラスのオーバーライドは、そのプロファイルだけに適用されます。また、ユーザー側の CLSID が不完全でも、それによって隠されたコンピューター側の登録にフォールバックすることはありません。プリンシパルがグループだけのタスクでは、個々のユーザーを特定できないという制限を説明に記載したうえで、コンピューター側の候補を残します。このとき、カバレッジのエラーの概要に定型的な通知は追加しません。

**調査方法:** ソースの XML とイベント ログで、トリガー、有効かどうか、プリンシパル、実行履歴を確認してください。作成されたタスクが一度も実行されないこともあります。未解決の COM ハンドラーも候補であることに変わりはありません。プリンシパルのデータがない場合やグループだけの場合に、それを SYSTEM とみなさないでください。

## WMI、BITS、その他のイベント トリガー { #wmi-bits-and-other-event-triggers }

Windows Management Instrumentation (WMI) は、システム管理のための仕組みです。Background Intelligent Transfer Service (BITS) は、バックグラウンドでの転送を行います。どちらも、イベントをきっかけに実行されるコマンドを保持できます。管理イベント、転送の通知、アプリケーションの起動、ユーザーの操作を待つ仕組みもあります。保存されたトリガーは設定の証拠として役立ちますが、存在するだけでは、そのトリガーが作動したことは確定しません。

### ユーザー補助機能のバックドア {#accessibility_tools}

**チェック ID:** `accessibility_tools` · **カタログの ATT&CK:** [T1546.008](https://attack.mitre.org/techniques/T1546/008/)

**Juntei がチェックする内容:** 収集した参照用のバイナリから、使用可能な Microsoft カタログのメタデータが得られることを前提に、収集した System32 の 7 つのユーザー補助バイナリを、PE の OriginalFilename と証明書/カタログのメタデータで比較します。

**調べる証拠:**

- `Windows\System32\sethc.exe`、`osk.exe`、`narrator.exe`、`magnify.exe`、`utilman.exe`、`atbroker.exe`、`DisplaySwitch.exe`
- 参照用のメタデータとして収集した `Windows\System32\winlogon.exe`、`cmd.exe`、または `notepad.exe` と、該当する収集済みのカタログ

**調査方法:** メタデータから、名前を変えたファイルへの置き換えが疑われることはありますが、Juntei は署名も証明書の信頼性も検証しません。必要なカタログを含まない少量の収集データでは、署名がないように見えるファイルをすべてバックドアとして扱うことはせず、比較のカバレッジが不完全であると報告します。

### ユーザー補助機能 {#assistive_technology}

**チェック ID:** `assistive_technology` · **カタログの ATT&CK:** [T1546.008](https://attack.mitre.org/techniques/T1546/008/)

**Juntei がチェックする内容:** ネイティブと 32 ビットの SOFTWARE ビューで、登録されたユーザー補助機能の `StartExe` と `StartParams` のコマンドを読み取り、ユーザーのハイブと DEFAULT ハイブから、有効になっているユーザー補助機能の `Configuration` エントリを読み取ります。数値や文字列以外の StartExe のプレースホルダーはスキップします。

**調べる証拠:**

- `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Accessibility\ATs\<feature>`: `StartExe` と `StartParams`。コンピューターの `Wow6432Node` ビューも対象です。
- NTUSER.DAT の `HKU\<user>\Software\Microsoft\Windows NT\CurrentVersion\Accessibility\Configuration` と、DEFAULT ハイブにある同等の設定

**調査方法:** ユーザー補助ソフトウェアは正規のものです。有効になっている機能の名前と、実際に登録されている実行ファイルを区別したうえで、ターゲットと、サインイン時やデスクトップでの実行の証拠を調べてください。これは、ユーザー補助の実行ファイルそのものを置き換える手口とは別のものです。

**さらに詳しい情報:** [テクニックの解説 (hexacorn.com)](https://www.hexacorn.com/blog/2016/07/22/beyond-good-ol-run-key-part-42/)。

### BITS ジョブの通知コマンド {#bits_notify_command}

**チェック ID:** `bits_notify_command` · **カタログの ATT&CK:** [T1197](https://attack.mitre.org/techniques/T1197/)

**Juntei がチェックする内容:** 取得した `qmgr.db`、`qmgr0.dat`、`qmgr1.dat` から、長さ付き文字列で記録された BITS ジョブのレコードを復元し、空でない通知プログラム、パラメーター、ジョブ ID、所有者の SID を保持します。

**調べる証拠:**

- `ProgramData\Microsoft\Network\Downloader\qmgr.db`、`qmgr0.dat`、`qmgr1.dat`

**調査方法:** これらはカービングで得たレコードです。割り当て済みかどうかや現在のジョブの状態は検証されず、古いジョブや削除されたジョブが含まれることがあります。データベースの MFT の書き込み時刻は、コンテナーに関する弱い証拠であり、通知が実行された時刻ではありません。所有者の SID で、SYSTEM、ローカル サービス、ネットワーク サービス、ユーザーを区別できます。

### Command Processor の AutoRun {#cmd_autorun}

**チェック ID:** `cmd_autorun` · **カタログの ATT&CK:** [T1546](https://attack.mitre.org/techniques/T1546/)

**Juntei がチェックする内容:** コンピューターとユーザーの Command Processor の `AutoRun` コマンドを読み取ります。これは、コマンド プロンプトの起動時の動作に影響する設定です。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Microsoft\Command Processor` | `AutoRun` |
| `HKU\<user>\SOFTWARE\Microsoft\Command Processor` | `AutoRun` |

**調査方法:** 開発ツールやシェルのカスタマイズで値が設定されていることもあります。`cmd.exe /d` は AutoRun を実行しないため、設定があるだけでは、cmd.exe が起動するたびにそのコマンドが実行されたことにはなりません。コマンドの内容と、起動元のプロセスの引数を調べてください。

**さらに詳しい情報:** [Microsoft ドキュメント](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/cmd)。

### ErrorHandler.cmd による永続化 {#error_handler_cmd}

**チェック ID:** `error_handler_cmd` · **カタログの ATT&CK:** [T1546](https://attack.mitre.org/techniques/T1546/)

**Juntei がチェックする内容:** 収集した `Windows\System32\ErrorHandler.cmd` スクリプトがあれば、エラー ハンドラーによる永続化の候補として報告します。

**調べる証拠:**

- `Windows\System32\ErrorHandler.cmd`

**調査方法:** ファイルがあるだけでは、該当する Windows の回復処理やエラー処理がこれを呼び出したことの証明にはなりません。スクリプトを読み、その由来を調べ、セットアップ、エラー、プロセスの証拠と関連付けてください。

### Power Automate Desktop のフロー {#power_automate}

**チェック ID:** `power_automate` · **カタログの ATT&CK:** [T1546](https://attack.mitre.org/techniques/T1546/)

**Juntei がチェックする内容:** 各ユーザーの Power Automate Desktop の `flows` と `scripts` の保存場所の下にある、取得したフローやスクリプトのディレクトリを探し、見つかった各フローを 1 回ずつ報告します。

**調べる証拠:**

- `Users\<user>\AppData\Local\Microsoft\Power Automate Desktop\flows\<flow>\...` と `scripts\<flow>\...`

**調査方法:** これで特定できるのは保存された自動化処理であり、すべてのスケジュール トリガーや、実行されたフローがわかるわけではありません。自動で実行される永続化や悪意のある永続化として扱う前に、フローの内容と、外部からの起動の設定を調べてください。

### PowerShell プロファイル {#powershell_profiles}

**チェック ID:** `powershell_profiles` · **カタログの ATT&CK:** [T1546.013](https://attack.mitre.org/techniques/T1546/013/)

**Juntei がチェックする内容:** Windows PowerShell と PowerShell の既知のインストール ディレクトリやプロファイル ディレクトリにある、profile.ps1 形式のファイルを探します。ユーザーの Documents、見つかった OneDrive の Documents、収集された Documents のリダイレクト先も対象です。

**調べる証拠:**

- `Windows\System32\WindowsPowerShell\v1.0` と `Windows\SysWOW64\WindowsPowerShell\v1.0` の直下にある、名前が `profile.ps1` で終わるファイル
- ユーザーごとの `Documents\WindowsPowerShell` と `Documents\PowerShell` (取得した Documents のリダイレクト先と、見つかった OneDrive の Documents フォルダーを含む)
- `Program Files\PowerShell` または `Program Files (x86)\PowerShell` の下にあるバージョン ディレクトリの直下にある、名前が `profile.ps1` で終わるファイル

**調査方法:** プロファイルには、無害なカスタマイズが含まれていることがあります。スクリプトを読み、呼び出されるペイロードをたどってください。`-NoProfile` を付けて PowerShell を起動すると、プロファイルは読み込まれません。ファイルがあるだけでは、プロファイルが実行されたことや、内容に悪意があることの証明にはなりません。

### スクリーンセーバーのハイジャック {#screensaver}

**チェック ID:** `screensaver` · **カタログの ATT&CK:** [T1546.002](https://attack.mitre.org/techniques/T1546/002/)

**Juntei がチェックする内容:** 各ユーザーの Desktop キーにある `SCRNSAVE.EXE` 値を読み取り、設定されたスクリーンセーバーの実行ファイルを特定します。

**調べる証拠:**

- NTUSER.DAT の `HKU\<user>\Control Panel\Desktop\SCRNSAVE.EXE`

**調査方法:** 承認済みのスクリーンセーバーと比較し、ターゲットを調べてください。実際に起動しうるかどうかは、ほかのデスクトップ設定、セッションの状態、タイムアウトで決まります。パスが保存されているだけでは、スクリーンセーバーが起動したことの証明にはなりません。

### Telemetry Controller のコマンド {#telemetry_controller}

**チェック ID:** `telemetry_controller` · **カタログの ATT&CK:** [T1546](https://attack.mitre.org/techniques/T1546/)

**Juntei がチェックする内容:** TelemetryController とその直下の子キーの登録から、`Binary`、`Command`、`MaintenanceCommand` を読み取ります。

**調べる証拠:**

- `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\TelemetryController` とその直下の子キー: `Binary`、`Command`、`MaintenanceCommand`

**調査方法:** 選択される実行ファイルと引数を、同じ Windows ビルドやメンテナンス ソフトウェアのものと比較してください。レジストリにコマンドがあっても、メンテナンスのトリガーが作動したことにはなりません。

### Windows Terminal のカスタム プロファイル {#windows_terminal}

**チェック ID:** `windows_terminal` · **カタログの ATT&CK:** [T1546](https://attack.mitre.org/techniques/T1546/)

**Juntei がチェックする内容:** パッケージ版、プレビュー版、パッケージ化されていない版の Windows Terminal の JSON/JSONC 設定を解析し、プロファイルや既定値の `commandline` 設定のうち、空でないものを報告します。

**調べる証拠:**

- `Users\<user>\AppData\Local\Packages\Microsoft.WindowsTerminal_8wekyb3d8bbwe\LocalState\settings.json` と、WindowsTerminalPreview の同等のファイル
- `Users\<user>\AppData\Local\Microsoft\Windows Terminal\settings.json`: 旧形式の profiles 配列、`profiles.list`、`profiles.defaults` の commandline フィールド

**調査方法:** 通常のシェルは当然ここに表示されます。選択されているプロファイルや既定のプロファイルを特定し、見慣れないコマンドや起動引数を調べてください。プロファイルが保存されているだけでは、起動されたことにはなりません。

### WMI イベント サブスクリプション {#wmi_event_subscription}

**チェック ID:** `wmi_event_subscription` · **カタログの ATT&CK:** [T1546.003](https://attack.mitre.org/techniques/T1546/003/)

**Juntei がチェックする内容:** 取得した WMI の OBJECTS.DATA リポジトリから、既知のイベント コンシューマーのインスタンスと、フィルターとコンシューマーのバインディングの参照をカービングします。既知のクラスには、コマンド ライン、アクティブ スクリプト、ログ ファイル、イベント ログ、SMTP の各コンシューマーが含まれます。

**調べる証拠:**

- `Windows\System32\wbem\Repository\OBJECTS.DATA` と `Repository\FS\OBJECTS.DATA`

**調査方法:** リポジトリから生のデータが見つかっても、古いもの、バインドされていないもの、過去のものである可能性があります。出力にはその但し書きが残ります。カービングでは、現在有効なサブスクリプションの関係を完全には再構築できず、トリガーが作動したことも証明できません。リポジトリ ファイルの書き込み時刻は、サブスクリプションの作成時刻や実行時刻ではありません。

## エクスプローラー、COM、ファイルまたは URL のハンドラー { #explorer-com-and-file-or-url-handlers }

Component Object Model (COM) を使うと、アプリケーションは登録されたソフトウェア コンポーネントをアクティブ化できます。Windows シェルは、登録されたハンドラーを使って、ファイル、URL、フォルダー、特殊なオブジェクトを開きます。COM の識別子 (CLSID) はコンポーネントを識別し、ProgID は一部のコンポーネントに読みやすい名前を付けます。各登録をたどり、それが選択するコマンドや DLL を確認してください。

### App Paths のハイジャック {#app_paths}

**チェック ID:** `app_paths` · **カタログの ATT&CK:** [T1546](https://attack.mitre.org/techniques/T1546/)

**Juntei がチェックする内容:** コンピューター全体の `App Paths` 登録の下にある既定値を読み取ります。これらは、シェル経由で起動するときのアプリケーションの検索先をリダイレクトできます。

**調べる証拠:**

- `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\<application>` の既定値

**調査方法:** App Paths の登録はインストールされたアプリケーションによく見られるもので、すべてのプロセスの起動を一律に書き換えるものではありません。登録された名前とイメージを想定されるソフトウェアと比較し、関連するシェルやプロセスの証拠を調べてください。

### COM オブジェクトのハイジャック {#com_treat_as}

**チェック ID:** `com_treat_as` · **カタログの ATT&CK:** [T1546.015](https://attack.mitre.org/techniques/T1546/015/)

**Juntei がチェックする内容:** サポートされているネイティブ/32 ビットのクラス ストア全体で、COM の `TreatAs` リダイレクトと、コンピューターの CLSID を隠すユーザーごとの InprocServer32/LocalServer32 の登録を探します。TreatAs のターゲットは、同じユーザーのクラスとコンピューターのクラスを使って解決します。

**調べる証拠:**

- `HKLM\SOFTWARE\Classes\CLSID\<CLSID>` と、コンピューターの `Classes\Wow6432Node` ビュー
- NTUSER.DAT にあるユーザーごとの `Software\Classes\CLSID` と、UsrClass.dat にある `CLSID` (実装されている `Wow6432Node` ビューを含む): `TreatAs`、`InprocServer32`、`LocalServer32` の既定値

**調査方法:** ユーザーごとのオーバーライドは管理者権限なしで設定できる場合がありますが、正規のソフトウェアが登録することもあります。選択されるクラスと DLL や実行ファイルをたどり、アーキテクチャとアクティベーションのコンテキストを評価し、COM が実際にアクティブ化されたことを別の証拠で裏付けてください。

### ディスク クリーンアップ ハンドラーのハイジャック {#disk_cleanup_handler}

**チェック ID:** `disk_cleanup_handler` · **カタログの ATT&CK:** [T1546.015](https://attack.mitre.org/techniques/T1546/015/)

**Juntei がチェックする内容:** ディスク クリーンアップの VolumeCaches ハンドラーの CLSID を読み取り、解決できるコンピューターの COM InprocServer32 の登録をたどって、そのライブラリを特定します。

**調べる証拠:**

- `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\VolumeCaches\<handler>` の既定値の CLSID と `Classes\CLSID\<CLSID>\InprocServer32`

**調査方法:** ハンドラーが実行されるには、該当するクリーンアップの処理から呼び出される必要があります。このチェックは未解決のハンドラーを出力しないため、取得データが不完全な場合は、レジストリ パーサーで生の登録を調べてください。

### エクスプローラーの AppKey オーバーライド {#explorer_app_key}

**チェック ID:** `explorer_app_key` · **カタログの ATT&CK:** [T1547.001](https://attack.mitre.org/techniques/T1547/001/)

**Juntei がチェックする内容:** Explorer の `AppKey` の直下にある子キーから `ShellExecute` と `Association` の値を読み取ります。対象は、キーボードのアプリケーション キーで選択されるコマンドやアクションです。

**調べる証拠:**

- `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\AppKey\<key>`: `ShellExecute` と `Association`

**調査方法:** キーボード ユーティリティや OEM ツールが、これらの値を定義していることがあります。関連付けの名前はファイル パスではなく、さらに別のレジストリをたどる必要がある場合があります。これを作動させるユーザーの操作を確認してください。

### ブラウザー ヘルパー オブジェクト {#explorer_bho}

**チェック ID:** `explorer_bho` · **カタログの ATT&CK:** [T1547.001](https://attack.mitre.org/techniques/T1547/001/)

**Juntei がチェックする内容:** Browser Helper Objects の CLSID の登録を読み取り、可能な場合はコンピューターの InprocServer32 のライブラリを解決します。解決できないクラス ID も出力に残ります。

**調べる証拠:**

- `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Browser Helper Objects\<CLSID>` と、コンピューターの `Classes\CLSID\<CLSID>\InprocServer32` の既定値

**調査方法:** これは対応するブラウザーやエクスプローラーの動作に関係するもので、特にレガシー環境で重要です。承認済みのブラウザー拡張やセキュリティ拡張が表示されることもあります。BHO が登録されていても、現在のブラウザーがそれを読み込んだことの証明にはなりません。

### エクスプローラーのデスクトップ CLSID ハイジャック {#explorer_clsid_hijack}

**チェック ID:** `explorer_clsid_hijack` · **カタログの ATT&CK:** [T1546.015](https://attack.mitre.org/techniques/T1546/015/)

**Juntei がチェックする内容:** 下の表にある、エクスプローラーの特殊な名前空間の 3 つの CLSID について、コンピューターとユーザーのクラス ストアから、設定されたシェルの open コマンドを読み取ります。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Classes\CLSID\{52205fd8-5dfb-447d-801a-d0b52f2e83e1}\shell\opennewwindow\command` | `(Default)` |
| `HKU\<user>\SOFTWARE\Classes\CLSID\{52205fd8-5dfb-447d-801a-d0b52f2e83e1}\shell\opennewwindow\command` | `(Default)` |
| `HKLM\SOFTWARE\Classes\CLSID\{20D04FE0-3AEA-1069-A2D8-08002B30309D}\shell\open\command` | `(Default)` |
| `HKU\<user>\SOFTWARE\Classes\CLSID\{20D04FE0-3AEA-1069-A2D8-08002B30309D}\shell\open\command` | `(Default)` |
| `HKLM\SOFTWARE\Classes\CLSID\{450D8FBA-AD25-11D0-98A8-0800361B1103}\shell\open\command` | `(Default)` |
| `HKU\<user>\SOFTWARE\Classes\CLSID\{450D8FBA-AD25-11D0-98A8-0800361B1103}\shell\open\command` | `(Default)` |

**調査方法:** デスクトップ、マイ コンピューター、マイ ドキュメントのコマンド ハンドラーを、条件の合うベースラインと比較してください。このチェックが調べるのは選ばれた CLSID とパスだけであり、エクスプローラーの名前空間のハイジャックとして考えられるすべての手口を調べるわけではありません。

### エクスプローラーのコンテキスト メニュー ハンドラー {#explorer_context_menu}

**チェック ID:** `explorer_context_menu` · **カタログの ATT&CK:** [T1547.001](https://attack.mitre.org/techniques/T1547/001/)

**Juntei がチェックする内容:** Directory、Directory Background、Folder、Drive、AllFilesystemObjects、`*` のコンテキスト メニュー ハンドラーを列挙し、可能な場合はクラス ID をたどって、収集された DLL の登録を特定します。

**調べる証拠:**

- コンピューターの `HKLM\SOFTWARE\Classes` とユーザーの UsrClass.dat のクラス ストア: `<subject>\shellex\ContextMenuHandlers\<handler>` の既定値と、対応する COM ライブラリの登録

**調査方法:** アーカイブ ツール、セキュリティ製品、クラウド クライアントによる右クリック メニューの拡張はよくあるものです。実際のハンドラーと、それを作動させる操作を調べてください。未解決の GUID は、DLL が存在しなかった証拠ではなく、有用な手がかりとして残ります。

### ファイルの関連付けのハイジャック {#file_association_hijack}

**チェック ID:** `file_association_hijack` · **カタログの ATT&CK:** [T1546.001](https://attack.mitre.org/techniques/T1546/001/)

**Juntei がチェックする内容:** `.txt`、`.pdf`、`.doc`、`.docx`、`.html`、`.htm`、`.js`、`.vbs`、`.hta`、`.exe`、`.bat`、`.cmd`、`.ps1` について、拡張子そのものと、解決された ProgID の `shell\open\command` の登録を調べます。

**調べる証拠:**

- コンピューターの `HKLM\SOFTWARE\Classes` とユーザーの UsrClass.dat のクラス ストア: 選択された `<extension>` の既定値と、`<extension-or-ProgID>\shell\open\command` の既定値

**調査方法:** 想定されるアプリケーションと比較し、コマンドの引数を調べてください。対象は定められた拡張子のセットだけで、すべてのファイルの種類を調べるわけでも、UserChoice を含めた実際の関連付けの解決を完全に再現するわけでもありません。コマンドが保存されているだけでは、ドキュメントが開かれたことの証明にはなりません。

### プロトコル ハンドラーのハイジャック {#protocol_handler_hijack}

**チェック ID:** `protocol_handler_hijack` · **カタログの ATT&CK:** [T1546.001](https://attack.mitre.org/techniques/T1546/001/)

**Juntei がチェックする内容:** http、https、mailto、ms-msdt、ms-officecmd の URL を開くコマンドと、見つかった `URL Protocol` の登録、および該当するユーザーのオーバーライドを読み取ります。

**調べる証拠:**

- コンピューターの `HKLM\SOFTWARE\Classes` とユーザーの UsrClass.dat のクラス ストア: `URL Protocol` のマーカーと `<scheme>\shell\open\command` の既定値

**調査方法:** ブラウザーやアプリケーションのインストーラーは、正規の目的でスキームを登録します。コマンドと引数をたどり、そのスキームの本来の用途を評価し、URL を開いた証拠やプロセスの証拠と関連付けてください。

### ごみ箱の COM 拡張ハンドラー {#recycle_bin_com_extension}

**チェック ID:** `recycle_bin_com_extension` · **カタログの ATT&CK:** [T1546.015](https://attack.mitre.org/techniques/T1546/015/)

**Juntei がチェックする内容:** 下の表にあるごみ箱の CLSID について、open/empty/explore のコマンドのオーバーライドと、直下にあるコンテキスト メニューやドラッグ アンド ドロップのハンドラーの登録を読み取ります。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Classes\CLSID\{645FF040-5081-101B-9F08-00AA002F954E}\shell\open\command` | `(Default)` |
| `HKLM\SOFTWARE\Classes\CLSID\{645FF040-5081-101B-9F08-00AA002F954E}\shell\empty\command` | `(Default)` |
| `HKLM\SOFTWARE\Classes\CLSID\{645FF040-5081-101B-9F08-00AA002F954E}\shell\explore\command` | `(Default)` |
| `HKLM\SOFTWARE\Classes\CLSID\{645FF040-5081-101B-9F08-00AA002F954E}\shellex\ContextMenuHandlers\<child>` | `(Default)` |
| `HKLM\SOFTWARE\Classes\CLSID\{645FF040-5081-101B-9F08-00AA002F954E}\shellex\DragDropHandlers\<child>` | `(Default)` |

**調査方法:** 承認済みのシェル拡張と比較してください。報告される値の中には、直接解決されたライブラリではなく、COM の識別子もあります。コードが実行されたと断定する前に、参照されているクラスとユーザーの操作を調べてください。

### 検索プロトコル ハンドラーのハイジャック {#search_protocol_handler}

**チェック ID:** `search_protocol_handler` · **カタログの ATT&CK:** [T1546.001](https://attack.mitre.org/techniques/T1546/001/)

**Juntei がチェックする内容:** コンピューターとユーザーの `search-ms\shell\open\command` の既定のハンドラーを読み取ります。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Classes\search-ms\shell\open\command` | `(Default)` |
| `HKU\<user>\Software\Classes\search-ms\shell\open\command` | `(Default)` |

**調査方法:** ハンドラーが変更されると、search-ms の URL を開いたときの動作が変わることがありますが、存在するだけではエクスプロイトが配信された証拠にはなりません。Windows の既定値と比較し、そのハンドラーを使う URL やプロセスのアクティビティを調べてください。

### SharedTaskScheduler {#shared_task_scheduler}

**チェック ID:** `shared_task_scheduler` · **カタログの ATT&CK:** [T1546](https://attack.mitre.org/techniques/T1546/)

**Juntei がチェックする内容:** Explorer キーにある空でない `SharedTaskScheduler` の値を、登録されたシェル コンポーネントとして列挙します。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\SharedTaskScheduler` | 空でないすべての値 |

**調査方法:** 値は、実行ファイルのパスではなく COM クラスを参照していることがあります。そのサーバーの登録をたどり、オペレーティング システムの動作、拡張機能の由来、関連するシェルの読み込みの証拠を確認してください。

### ShellExecuteHooks {#shell_execute_hooks}

**チェック ID:** `shell_execute_hooks` · **カタログの ATT&CK:** [T1546](https://attack.mitre.org/techniques/T1546/)

**Juntei がチェックする内容:** Explorer キーにある空でない `ShellExecuteHooks` の値を列挙します。対象は、旧来のシェル実行フックの登録です。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\ShellExecuteHooks` | 空でないすべての値 |

**調査方法:** 参照されている CLSID を解決し、その Windows のビルドとポリシーでフックが許可されているかどうかを確認してください。旧来の登録は使われていないこともあります。値そのものは、シェルの実行を観測したものではありません。

### スタート メニューのライブラリと CLSID フォルダーによる COM の永続化 {#start_menu_com}

**チェック ID:** `start_menu_com` · **カタログの ATT&CK:** [T1546.015](https://attack.mitre.org/techniques/T1546/015/)

**Juntei がチェックする内容:** `Users\<user>\AppData\Roaming\Microsoft\Windows\Start Menu` の下で、`simpleLocation` の URL が COM の CLSID を参照している `.library-ms` ライブラリ XML ファイルと、`<name>.{CLSID}` という名前のディレクトリを探します。これらのオブジェクトをエクスプローラーで操作すると、COM のコードがアクティブ化されることがあります。このチェックは、取得された空のディレクトリも対象にします。シンボリック リンクはたどりません。スタート メニューの外にある通常のライブラリ ファイルや、XML のコメント内の GUID は、このチェックでは報告されません。

**調べる証拠:**

- ユーザーごとのスタート メニューにある `.library-ms` ファイルと、CLSID を名前に持つディレクトリ エントリ
- 対応するユーザーについて取得したクラス登録と、コンピューターの SOFTWARE (アーキテクチャごとに別々に扱います)
- スケジュールされたタスクと同じリゾルバーで解決する、マネージドの CodeBase/AppID/サービスの設定

**調査方法:** `Path` と `SourceFile` は、アクティベーションのトリガーとなるアーティファクトを示します。`Value` には候補のサーバー コマンドが入り、解決できない場合は CLSID が入ります。`Description` は、トリガーを CLSID と、取得したレジストリ上の出所に結び付けます。`ResolvedPath`/`SHA256` が示すのは、解決されて収集されたペイロードだけです。実行ファイル名だけの AppID の関連付けは、未解決のまま残ります。トリガーが正規のものであることもあり、存在するだけでは、サインイン、アクティベーション、実行、攻撃のいずれも証明されません。ライブラリの URL、クラスの登録、ペイロード、ユーザーのコンテキスト、独立した実行ログを調べてください。

**収集時の注意:** ファイルだけを収集する方法では、空のディレクトリが含まれないことがあります。調べるのは、ユーザーの標準のスタート メニューのパスです。リダイレクトされたスタート メニューや、エクスプローラーのほかの名前空間の場所は、このチェックの対象外です。ハイブがない場合や登録を解決できない場合は、候補を残したうえで、カバレッジが部分的になります。タスクのアーキテクチャ、昇格、ポリシーによって、実際の COM の検索動作が変わることがあります。

**さらに詳しい情報:** [元の提案と研究者のクレジット](https://github.com/last-byte/PersistenceSniper/pull/32)、[COM のユーザーごととコンピューター全体の統合ビュー](https://learn.microsoft.com/en-us/windows/win32/sysinfo/merged-view-of-hkey-classes-root)、[MITRE の COM ハイジャック](https://attack.mitre.org/techniques/T1546/015/)。

### TypeLib による COM ハイジャック {#typelib_hijack}

**チェック ID:** `typelib_hijack` · **カタログの ATT&CK:** [T1546.015](https://attack.mitre.org/techniques/T1546/015/)

**Juntei がチェックする内容:** ユーザーごとの UsrClass.dat で、TypeLib の GUID/バージョン/ロケールの下にある win32/win64 の登録を読み取り、パスとスクリプト モニカーの値を保持します。末尾の数値のリソース インデックスは、ターゲット ファイルを解決するときにだけ取り除きます。

**調べる証拠:**

- 取得した各 UsrClass.dat にある `TypeLib\<GUID>\<version>\<locale>\win32` と `win64` の既定値

**調査方法:** タイプ ライブラリは、正規の DLL、別のファイル、スクリプト モニカーを指していることがあります。このチェックは、これらの登録を一覧にします。既定と異なるパスをすべて攻撃とみなすのではなく、影響を受けるアプリケーションを評価し、タイプ ライブラリが読み込まれたことを裏付けてください。

## Office アプリケーションとアドイン { #office-applications-and-add-ins }

Office は、正規のアドイン、テンプレート、アプリケーション固有の拡張機能をサポートしています。不審な登録が機能するかどうかは、特定の Office のバージョン、アプリケーション、読み込み設定、ユーザーの操作に左右される場合があります。設定があるだけでは、マクロが実行されたことは証明されません。

### Office アドインの登録 {#office_addins}

**チェック ID:** `office_addins` · **カタログの ATT&CK:** [T1137.006](https://attack.mitre.org/techniques/T1137/006/)

**Juntei がチェックする内容:** バージョン番号のない Office ルートと 14.0/15.0/16.0 の Office ルートにある Word、Excel、PowerPoint、Outlook、Access のアドインを列挙します。実装済みのマシン側のクイック実行 (Click-to-Run) ストアと、ユーザー側のルートも対象です。明示的な Manifest/FileName/Path の値があればそれを保持し、なければ対象となる COM ベースのエントリを解決します。どちらにも LoadBehavior の情報を添えます。

**調べる証拠:**

- `HKLM\SOFTWARE\Microsoft\Office\[<version>\]<application>\Addins\<add-in>` と、実装済みのマシン側のクイック実行にある同等のキー。
- NTUSER.DAT の `HKU\<user>\Software\Microsoft\Office\[<version>\]<application>\Addins\<add-in>`。SOFTWARE、NTUSER.DAT、UsrClass.dat にある、対応するマシン/ユーザーの COM クラス。

**調査方法:** アドインは一般的な業務用ソフトウェアです。LoadBehavior、アプリケーションとバージョン、マニフェスト、実際のペイロード、想定されるベンダーを確認してください。このチェックは、インストールされているすべての形式のアドインや、すべての登録ビューが収集または読み込まれていることを保証するものではありません。

### Office AI アドイン ハイジャック {#office_ai_hijack}

**チェック ID:** `office_ai_hijack` · **カタログの ATT&CK:** [T1137.006](https://attack.mitre.org/techniques/T1137/006/)

**Juntei がチェックする内容:** Office 16.0 のクイック実行にある Common AI の登録場所の値を列挙します。

**調べる証拠:**

- `HKLM\SOFTWARE\Microsoft\Office\ClickToRun\REGISTRY\MACHINE\Software\Microsoft\Office\16.0\Common\AI`: すべての値。

**調査方法:** 見慣れない値やパスを、インストールされている Office のビルドと比較します。値があっても、どの Office 機能がその値を使ったのかはわかりません。また、その値が実行可能コードを選択したことの証明にもなりません。

### Office DLL オーバーライド {#office_dll_override}

**チェック ID:** `office_dll_override` · **カタログの ATT&CK:** [T1137](https://attack.mitre.org/techniques/T1137/)

**Juntei がチェックする内容:** バージョン番号のない設定と 14.0/15.0/16.0 の設定について、Word/PowerPoint のルートにある `WwlibtDll` と `PPCoreTDLL` を読み取ります。実装済みのクイック実行のルートとユーザー側のルートも対象です。

**調べる証拠:**

- マシン/ユーザーの `Microsoft\Office\[<version>\]Word` と `PowerPoint` の設定、および実装済みのマシン側のクイック実行の Office ツリー: `WwlibtDll` と `PPCoreTDLL`。

**調査方法:** どのアプリケーション/ビルドがこのオーバーライドを認識するかを確認し、ライブラリとその出所を調べ、Office の起動やイメージの読み込みと関連付けます。オーバーライドが設定されているだけでは、実行の証明にはなりません。

### Office の既定のテンプレート {#office_templates}

**チェック ID:** `office_templates` · **カタログの ATT&CK:** [T1137.001](https://attack.mitre.org/techniques/T1137/001/)

**Juntei がチェックする内容:** 収集された Normal.dotm/NormalEmail.dotm と、認識できる Word の Startup フォルダーおよび Excel の XLSTART フォルダーの直下にあるファイルを一覧にします。Office のインストール先にあるスタートアップ フォルダーも対象です。

**調べる証拠:**

- `Users\<user>\AppData\Roaming\Microsoft\Templates\Normal.dotm` と `NormalEmail.dotm`。
- ローミングの AppData にあるユーザーの `Microsoft\Word\STARTUP` と `Microsoft\Excel\XLSTART` の直下のファイル。
- Program Files と Program Files (x86) にある、認識できる Office の `<version>\STARTUP` / `XLSTART` フォルダーと `root\<version>\STARTUP` / `XLSTART` フォルダーの直下のファイル。

**調査方法:** テンプレートは正規のものである場合もあれば、実行可能な内容を含まない場合もあります。このチェックでは、Juntei はマクロを抽出も実行もしません。文書の内部構造、マクロのポリシー、アプリケーションの動作を調べてください。マシン全体のインストール パスにあっても、SYSTEM のプロセス トークンで実行されるとは限りません。

### Office Test DLL {#office_test_dll}

**チェック ID:** `office_test_dll` · **カタログの ATT&CK:** [T1137.002](https://attack.mitre.org/techniques/T1137/002/)

**Juntei がチェックする内容:** 表に示したマシン/ユーザーのビューと 32 ビットのマシン ビューから、Office Test の Special Perf キーにある値を列挙します。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Microsoft\Office Test\Special\Perf` | 空ではないすべての値 |
| `HKLM\SOFTWARE\Wow6432Node\Microsoft\Office Test\Special\Perf` | 空ではないすべての値 |
| `HKU\<user>\SOFTWARE\Microsoft\Office Test\Special\Perf` | 空ではないすべての値 |

**調査方法:** 想定外のオーバーライドは、Office のバージョンとペイロードの検証が必要な手がかりとして扱います。このチェックは設定を報告するもので、特定の Office のインストールがその値を読み込むかどうかを試すものではありません。

### Outlook ホームページ攻撃 {#outlook_home_page}

**チェック ID:** `outlook_home_page` · **カタログの ATT&CK:** [T1137.004](https://attack.mitre.org/techniques/T1137/004/)

**Juntei がチェックする内容:** Office のバージョン 14.0、15.0、16.0 について、ユーザーの Outlook WebView の子キーの下にある `URL` を読み取ります。

**調べる証拠:**

- NTUSER.DAT の `HKU\<user>\Software\Microsoft\Office\<14.0|15.0|16.0>\Outlook\WebView\<folder>\URL`。

**調査方法:** フォルダーのホーム ページは正規のものである場合もあり、動作は Outlook のバージョンやセキュリティ更新プログラムによって異なります。URL/内容と実際に適用されているポリシーを調べ、Outlook、Web、プロセスの証拠と関連付けます。

### VBA モニター DLL ハイジャック {#vba_monitors}

**チェック ID:** `vba_monitors` · **カタログの ATT&CK:** [T1137](https://attack.mitre.org/techniques/T1137/)

**Juntei がチェックする内容:** マシンとユーザーごとのクラス ストアで、実装済みの VBA モニター関連の 2 つの CLSID の InprocServer32 値を読み取ります。

**調べる証拠:**

- マシンの SOFTWARE にある `Classes\CLSID\{13B4E945-2B11-4B60-94A9-B6CDE52F6F93}\InprocServer32` と `{0002E157-0000-0000-C000-000000000046}`、およびユーザーの UsrClass.dat にある同等の登録。

**調査方法:** 選択されているライブラリを、インストールされている Office/VBA 環境と比較します。これは特定の CLSID に絞ったチェックであり、すべての VBA 拡張機能の一覧でも、マクロが実行された証明でもありません。

## デバッガー、クラッシュ ハンドラー、互換性シム { #debuggers-crash-handlers-and-compatibility-shims }

デバッガーやエラー ハンドラーは、アプリケーションの起動、クラッシュ、ハング、終了の際に実行されることがあります。アプリケーション互換性データベースも起動に影響することがあります。報告されたコマンドだけでなく、前提となる設定と、きっかけとなるプログラムもあわせて調べてください。

### AeDebug デバッガー ハイジャック {#ae_debug}

**チェック ID:** `ae_debug` · **カタログの ATT&CK:** [T1546.012](https://attack.mitre.org/techniques/T1546/012/)

**Juntei がチェックする内容:** ジャストインタイムのクラッシュ デバッグ設定に使われる、ネイティブと 32 ビットの AeDebug の `Debugger` コマンドを読み取ります。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\AeDebug` | `Debugger` |
| `HKLM\SOFTWARE\Wow6432Node\Microsoft\Windows NT\CurrentVersion\AeDebug` | `Debugger` |

**調査方法:** 開発用やデバッグ用のソフトウェアが、正規にこの値を設定することがあります。デバッガーのコマンド全体と、クラッシュをきっかけに起動されるための前提条件を調べ、アプリケーション エラーやプロセスのイベントと関連付けます。

### AeDebug の保護されたプロセス用デバッガー {#ae_debug_protected}

**チェック ID:** `ae_debug_protected` · **カタログの ATT&CK:** [T1546.012](https://attack.mitre.org/techniques/T1546/012/)

**Juntei がチェックする内容:** 保護されたプロセスのデバッグに使われる、ネイティブと 32 ビットの AeDebugProtected の `Debugger` コマンドを読み取ります。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\AeDebugProtected` | `Debugger` |
| `HKLM\SOFTWARE\Wow6432Node\Microsoft\Windows NT\CurrentVersion\AeDebugProtected` | `Debugger` |

**調査方法:** そのオペレーティング システムのビルドと保護ポリシーで、設定されたコマンドが使われうるかを確認します。デバッガーが保存されていても、保護されたプロセスがクラッシュしたことや、そのコマンドが実行されたことの証明にはなりません。

### Image File Execution Options デバッガー {#ifeo_debugger}

**チェック ID:** `ifeo_debugger` · **カタログの ATT&CK:** [T1546.012](https://attack.mitre.org/techniques/T1546/012/)

**Juntei がチェックする内容:** ネイティブ/32 ビットの Image File Execution Options の登録を、入れ子のフィルター キーも含めて検索し、`Debugger` 値を探します。

**調べる証拠:**

- `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\<image>\...\Debugger` (入れ子のフィルター キーと、マシンの `Wow6432Node` ビューを含む)。

**調査方法:** 名前で指定されたイメージを起動すると、このデバッガーが選ばれることがあります。イメージ/フィルターの範囲とデバッガーの引数を調べてください。開発者向けツールも IFEO を使うことがあります。実行を確かめるには、対象イメージの起動を追跡します。

### IFEO の委任 NTDLL {#ifeo_delegated_ntdll}

**チェック ID:** `ifeo_delegated_ntdll` · **カタログの ATT&CK:** [T1546.012](https://attack.mitre.org/techniques/T1546/012/)

**Juntei がチェックする内容:** ネイティブ/32 ビットの Image File Execution Options の登録を、入れ子のキーも含めて検索し、`VerifierDlls` のオーバーライドを探します。

**調べる証拠:**

- `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\<image>\...\VerifierDlls` (入れ子のキーと、マシンの `Wow6432Node` ビューを含む)。

**調査方法:** このチェックが判定に使うのは、設定された VerifierDlls 値だけです。Verifier や委任のすべての前提条件が有効になっていることを証明するものではありません。インジェクションの経路が機能すると判断する前に、該当するフラグ、Windows のバージョン、ペイロードを確認してください。

### サイレントプロセス終了モニター {#ifeo_silent_process_exit}

**チェック ID:** `ifeo_silent_process_exit` · **カタログの ATT&CK:** [T1546.012](https://attack.mitre.org/techniques/T1546/012/)

**Juntei がチェックする内容:** ネイティブ/32 ビットの SilentProcessExit の登録を、入れ子のキーも含めて検索し、`MonitorProcess` を探します。

**調べる証拠:**

- `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\SilentProcessExit\<image>\...\MonitorProcess` (入れ子のキーと、マシンの `Wow6432Node` ビューを含む)。

**調査方法:** サイレント終了の監視が働くには、関連するレポートの設定や IFEO の設定も必要です。それらの設定と、監視対象のイメージの終了イベントを調べてください。正規の診断ツールが監視を設定している場合もあります。

### アプリケーションシミング {#installed_sdb}

**チェック ID:** `installed_sdb` · **カタログの ATT&CK:** [T1546.011](https://attack.mitre.org/techniques/T1546/011/)

**Juntei がチェックする内容:** インストール済みのアプリケーション互換性データベースについて、InstalledSDB の直下の登録から `DatabasePath` を読み取ります。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\InstalledSDB\<child>` | `DatabasePath` |

**調査方法:** 互換性の修正は正規のものである場合があります。SDB の内容、対象の実行ファイル、インストール履歴を調べてください。データベースが登録されていても、どのシムが含まれているかはわからず、対応するアプリケーションが実行されたことの証明にもなりません。

### LSM デバッガー ハイジャック {#lsm_debugger}

**チェック ID:** `lsm_debugger` · **カタログの ATT&CK:** [T1546.012](https://attack.mitre.org/techniques/T1546/012/)

**Juntei がチェックする内容:** ネイティブと 32 ビットのマシン ビューで、`lsm.exe` 用の SilentProcessExit の下にある `MonitorProcess` だけを読み取ります。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\SilentProcessExit\lsm.exe` | `MonitorProcess` |
| `HKLM\SOFTWARE\Wow6432Node\Microsoft\Windows NT\CurrentVersion\SilentProcessExit\lsm.exe` | `MonitorProcess` |

**調査方法:** このチェックは、より広い SilentProcessExit の一覧と重複します。この設定を実行された永続化として扱う前に、前提となるフラグと、関連する LSM の終了を確認してください。別個の検出結果の数を評価するときは、同じエントリを 1 回だけ数えます。

### MiniDump 補助 DLL {#minidump_auxiliary_dlls}

**チェック ID:** `minidump_auxiliary_dlls` · **カタログの ATT&CK:** [T1574.001](https://attack.mitre.org/techniques/T1574/001/)

**Juntei がチェックする内容:** MiniDumpAuxiliaryDlls にある名前付きの空でない値を列挙します。値の名前はきっかけとなるモジュールとして、値のデータは選択される対象として保持します。

**調べる証拠:**

- `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\MiniDumpAuxiliaryDlls`: きっかけとなるモジュールを示す値の名前と、対象を示すデータ。

**調査方法:** きっかけとなるモジュールと補助 DLL の両方を調べてください。クラッシュ/ミニダンプのツールでエントリの説明がつく場合があります。また、登録があっても、ダンプ処理がそのライブラリを読み込んだことにはなりません。

### アプリケーションシミング {#shim_custom}

**チェック ID:** `shim_custom` · **カタログの ATT&CK:** [T1546.011](https://attack.mitre.org/techniques/T1546/011/)

**Juntei がチェックする内容:** AppCompatFlags の Custom の直下にあるアプリケーション キーから `.sdb` という名前の値を読み取り、アプリケーションとデータベースの対応関係を保持します。

**調べる証拠:**

- `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Custom\<application>`: `.sdb` で終わる値の名前。

**調査方法:** これらの対応関係を、InstalledSDB と実際の互換性データベースと突き合わせます。ファイル名の対応関係だけでは、データベースの動作はわからず、対応するアプリケーションが起動したことも示せません。

### WER デバッガー ハイジャック {#wer_debugger}

**チェック ID:** `wer_debugger` · **カタログの ATT&CK:** [T1546](https://attack.mitre.org/techniques/T1546/)

**Juntei がチェックする内容:** ネイティブ/32 ビットの Windows Error Reporting の `Debugger` 値を読み取ります。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Microsoft\Windows\Windows Error Reporting` | `Debugger` |
| `HKLM\SOFTWARE\Wow6432Node\Microsoft\Windows\Windows Error Reporting` | `Debugger` |

**調査方法:** 正規の診断ソフトウェアがデバッガーを設定することがあります。コマンド全体と関連するクラッシュ イベントを調べてください。登録されていても、Windows Error Reporting がそのコマンドを起動したことの証明にはなりません。

### WER Hangs デバッガー ハイジャック {#wer_hangs}

**チェック ID:** `wer_hangs` · **カタログの ATT&CK:** [T1546](https://attack.mitre.org/techniques/T1546/)

**Juntei がチェックする内容:** ネイティブ/32 ビットの Windows Error Reporting の Hangs にある `Debugger` 値を読み取ります。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Microsoft\Windows\Windows Error Reporting\Hangs` | `Debugger` |
| `HKLM\SOFTWARE\Wow6432Node\Microsoft\Windows\Windows Error Reporting\Hangs` | `Debugger` |

**調査方法:** ハングを処理する流れでこの設定が呼び出されるかどうかを確認し、対象のプログラムを調べてください。レジストリへの書き込みをデバッガーの実行とみなさず、アプリケーションのハングやプロセスの記録と関連付けます。

### WER ReflectDebugger ハイジャック {#wer_reflect_debugger}

**チェック ID:** `wer_reflect_debugger` · **カタログの ATT&CK:** [T1546](https://attack.mitre.org/techniques/T1546/)

**Juntei がチェックする内容:** ネイティブ/32 ビットの Windows Error Reporting の `ReflectDebugger` 値を読み取ります。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Microsoft\Windows\Windows Error Reporting` | `ReflectDebugger` |
| `HKLM\SOFTWARE\Wow6432Node\Microsoft\Windows\Windows Error Reporting` | `ReflectDebugger` |

**調査方法:** 承認済みの診断設定と比較し、その Windows のバージョンとトリガーでこの設定が使われるかを確かめます。実行されたと判断する前に、コマンドの引数を調べ、クラッシュやプロセスの裏付けを探してください。

### WER ランタイム例外モジュール {#wer_runtime_exception}

**チェック ID:** `wer_runtime_exception` · **カタログの ATT&CK:** [T1546](https://attack.mitre.org/techniques/T1546/)

**Juntei がチェックする内容:** ネイティブ/32 ビットの RuntimeExceptionHelperModules の下にある値の名前を列挙します。ここでは、ライブラリのパスは値の名前に入っており、データに入っているとは限りません。

**調べる証拠:**

- `HKLM\SOFTWARE\Microsoft\Windows\Windows Error Reporting\RuntimeExceptionHelperModules` と、マシンの `Wow6432Node` ビュー: 値の名前。

**調査方法:** 名前で示されたモジュールと、アプリケーション/ランタイムの状況を調べてください。データにある小さな数値はペイロードのパスではありません。また、登録だけでは、ヘルパーが読み込まれたことは証明されません。

## .NET ランタイムとプロファイラーの設定 { #net-runtime-and-profiler-settings }

マネージド ランタイムは、アプリケーションのコードより先に、プロファイラー、スタートアップ アセンブリ、デバッグ用ライブラリを読み込むことがあります。これらの設定は、開発者や監視製品も使います。ランタイム、プロセスのアーキテクチャ、有効化フラグ、そして新しく起動したプロセスがその設定を引き継ぎうるかを確認してください。

### AppDomainManager インジェクション {#appdomain_manager}

**チェック ID:** `appdomain_manager` · **カタログの ATT&CK:** [T1574.014](https://attack.mitre.org/techniques/T1574/014/)

**Juntei がチェックする内容:** マシン/ユーザーの環境変数 `APPDOMAIN_MANAGER_ASM` と `APPDOMAIN_MANAGER_TYPE` を読み取ります。これらは、カスタムの .NET AppDomain マネージャーのアセンブリと型を選択する変数です。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SYSTEM\<ControlSet>\Control\Session Manager\Environment` | `APPDOMAIN_MANAGER_ASM` |
| `HKLM\SYSTEM\<ControlSet>\Control\Session Manager\Environment` | `APPDOMAIN_MANAGER_TYPE` |
| `HKU\<user>\Environment` | `APPDOMAIN_MANAGER_ASM` |
| `HKU\<user>\Environment` | `APPDOMAIN_MANAGER_TYPE` |

**調査方法:** アプリケーションが意図してカスタム マネージャーを使うこともあります。アセンブリと型を組み合わせて解決し、ランタイムとの互換性とプロセスへの継承を確認してください。片方の変数だけ、あるいはキーのタイムスタンプだけでは、マネージド アプリケーションがそれを読み込んだことは証明されません。

### .NET CLR プロファイラー ハイジャック {#cor_profiler}

**チェック ID:** `cor_profiler` · **カタログの ATT&CK:** [T1574.012](https://attack.mitre.org/techniques/T1574/012/)

**Juntei がチェックする内容:** マシン/ユーザーの COR プロファイリング用の環境設定と、各サービスの Environment 複数行文字列にある同名のエントリを読み取ります。有効化フラグ、プロファイラーの識別子、アーキテクチャ別のパスを保持します。

**調べる証拠:**

- `HKLM\SYSTEM\<ControlSet>\Control\Session Manager\Environment` と、収集された各ユーザーの NTUSER.DAT の `Environment`。
- `HKLM\SYSTEM\<ControlSet>\Services\<service>\Environment`: 複数行文字列にある COR の名前付き設定。

**調査方法:** プロファイラーは正規の監視にも使われます。有効化フラグ、CLSID、DLL のパスは、それぞれ別の設定です。各行をプロファイラーが実行された記録とみなさず、実際に有効になっていたかどうかと、関係する .NET プロセスを確認してください。

### .NET Core CLR プロファイラー ハイジャック {#coreclr_profiler}

**チェック ID:** `coreclr_profiler` · **カタログの ATT&CK:** [T1574.012](https://attack.mitre.org/techniques/T1574/012/)

**Juntei がチェックする内容:** これに対応するマシン/ユーザーの CORECLR プロファイリング用の環境設定と、サービスの Environment にある同名のエントリを、アーキテクチャ別のパスも含めて読み取ります。

**調べる証拠:**

- `HKLM\SYSTEM\<ControlSet>\Control\Session Manager\Environment` と、収集された各ユーザーの NTUSER.DAT の `Environment`。
- `HKLM\SYSTEM\<ControlSet>\Services\<service>\Environment`: 複数行文字列にある CORECLR の名前付き設定。

**調査方法:** .NET ランタイム、アーキテクチャ、有効化フラグ、ライブラリを検証してください。承認済みのオブザーバビリティ製品がこれらの設定を行うことがあります。また、既存のプロセスは、新しく変更された環境を引き継がない場合があります。

### .NET DbgManagedDebugger ハイジャック {#dotnet_dbg_managed_debugger}

**チェック ID:** `dotnet_dbg_managed_debugger` · **カタログの ATT&CK:** [T1546](https://attack.mitre.org/techniques/T1546/)

**Juntei がチェックする内容:** 表に示したマシン/ユーザーの `.NETFramework` の `DbgManagedDebugger` 設定を読み取ります。マシンの 32 ビットのパスも明示的に対象にしています。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Microsoft\.NETFramework` | `DbgManagedDebugger` |
| `HKU\<user>\SOFTWARE\Microsoft\.NETFramework` | `DbgManagedDebugger` |
| `HKLM\SOFTWARE\Wow6432Node\Microsoft\.NETFramework` | `DbgManagedDebugger` |

**調査方法:** 該当する .NET ランタイム/デバッグのポリシーがこのコマンドを使うかどうかを確認します。開発者向けツールで説明がつく場合もあります。実行を確かめるには、マネージド コードのクラッシュやプロセスの作成と関連付けます。

### .NET Framework COR_PROFILER レジストリ キー {#dotnet_framework_profiler}

**チェック ID:** `dotnet_framework_profiler` · **カタログの ATT&CK:** [T1574.012](https://attack.mitre.org/techniques/T1574/012/)

**Juntei がチェックする内容:** 表に示した `.NETFramework` のレジストリ ビューから、`COR_PROFILER`、`COR_PROFILER_PATH`、`COR_ENABLE_PROFILING` を読み取ります。環境変数を調べるプロファイラーのチェックを補うものです。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Microsoft\.NETFramework` | `COR_PROFILER` |
| `HKLM\SOFTWARE\Wow6432Node\Microsoft\.NETFramework` | `COR_PROFILER` |
| `HKU\<user>\SOFTWARE\Microsoft\.NETFramework` | `COR_PROFILER` |
| `HKLM\SOFTWARE\Microsoft\.NETFramework` | `COR_PROFILER_PATH` |
| `HKLM\SOFTWARE\Wow6432Node\Microsoft\.NETFramework` | `COR_PROFILER_PATH` |
| `HKU\<user>\SOFTWARE\Microsoft\.NETFramework` | `COR_PROFILER_PATH` |
| `HKLM\SOFTWARE\Microsoft\.NETFramework` | `COR_ENABLE_PROFILING` |
| `HKLM\SOFTWARE\Wow6432Node\Microsoft\.NETFramework` | `COR_ENABLE_PROFILING` |
| `HKU\<user>\SOFTWARE\Microsoft\.NETFramework` | `COR_ENABLE_PROFILING` |

**調査方法:** これらの値をまとめて評価し、ランタイムがそのレジストリの場所を参照するかどうかを確認してください。設定されたプロファイリング ツールは正規のものである場合があります。有効化フラグだけがあっても、特定の DLL が読み込まれたと解釈しないでください。

### DOTNET_STARTUP_HOOKS {#dotnet_startup_hooks}

**チェック ID:** `dotnet_startup_hooks` · **カタログの ATT&CK:** [T1574.012](https://attack.mitre.org/techniques/T1574/012/)

**Juntei がチェックする内容:** マシン/ユーザーの環境変数 `DOTNET_STARTUP_HOOKS` の値を読み取ります。この値で、対応する .NET ランタイムが読み込むスタートアップ フックのアセンブリを選択できます。

**調べる証拠:**

- `HKLM\SYSTEM\<ControlSet>\Control\Session Manager\Environment\DOTNET_STARTUP_HOOKS` と、各ユーザーの NTUSER.DAT の `Environment\DOTNET_STARTUP_HOOKS`。

**調査方法:** 複数のアセンブリが指定されていないか値全体を調べ、ランタイムが対応しているかを確認してください。このチェックは、サービス固有のスタートアップ フック環境を列挙しません。また、いずれかのプロセスがその値を引き継いで使ったことも証明しません。

### 既知のマネージド デバッグ DLL {#known_managed_debugging_dlls}

**チェック ID:** `known_managed_debugging_dlls` · **カタログの ATT&CK:** [T1574.001](https://attack.mitre.org/techniques/T1574/001/)

**Juntei がチェックする内容:** `.NETFramework` の `KnownManagedDebuggingDlls` の登録を、マネージド デバッガーのライブラリ オーバーライドの候補として読み取ります。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Microsoft\.NETFramework` | `KnownManagedDebuggingDlls` |

**調査方法:** インストールされている開発/ランタイム ツールと比較し、きっかけとなるデバッガーを特定します。レジストリ エントリは、デバッガーのセッションやライブラリの読み込みを証明するものではありません。

## DLL と実行ファイルの検索先のオーバーライド { #dll-and-executable-lookup-overrides }

これらのチェックは、ライブラリの明示的な場所や、コンポーネントがコードを探す方法に影響する設定を調べます。パスのオーバーライドや検索ポリシーの弱体化は調査の手がかりですが、実行に至るには、ペイロードと、それを読み込む互換性のあるコンポーネントも必要です。

### AppCert DLL {#appcert_dlls}

**チェック ID:** `appcert_dlls` · **カタログの ATT&CK:** [T1546.009](https://attack.mitre.org/techniques/T1546/009/)

**Juntei がチェックする内容:** Session Manager の AppCertDlls にある空でない登録を列挙します。これは、プロセス作成 API に関係するライブラリの拡張ポイントです。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SYSTEM\<ControlSet>\Control\Session Manager\AppCertDlls` | 空ではないすべての値 |

**調査方法:** 各ライブラリとそのインストール元を調べてください。この仕組みが該当するかどうかと、実行時に読み込まれたかどうかは、別々に判断します。タイムラインに通常のプロセス作成があるだけでは、設定された DLL が読み込まれた証明にはなりません。

### AppInit DLL {#appinit_dlls}

**チェック ID:** `appinit_dlls` · **カタログの ATT&CK:** [T1546.010](https://attack.mitre.org/techniques/T1546/010/)

**Juntei がチェックする内容:** ネイティブ/32 ビットの `AppInit_DLLs` を読み取ってライブラリの一覧を分割し、各候補に `LoadAppInit_DLLs` と `RequireSignedAppInit_DLLs` の情報 (ある場合) を付け加えます。

**調べる証拠:**

- `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Windows`: `AppInit_DLLs`、`LoadAppInit_DLLs`、`RequireSignedAppInit_DLLs`。マシンの `Wow6432Node` ビューも対象です。

**調査方法:** LoadAppInit_DLLs フラグが 0 の場合は、明示的に非アクティブとして示されます。Windows のバージョン、セキュア ブート、署名の要件も読み込みに影響します。AppInit DLL が実行されたと主張する前に、実際に有効な設定を確認してください。

**さらに詳しい情報:** [Microsoft ドキュメント](https://learn.microsoft.com/en-us/windows/win32/dlls/secure-boot-and-appinit-dlls)。

### AutodialDLL オーバーライド {#autodial_dll}

**チェック ID:** `autodial_dll` · **カタログの ATT&CK:** [T1574.001](https://attack.mitre.org/techniques/T1574/001/)

**Juntei がチェックする内容:** WinSock2 の Parameters にある `AutodialDLL` オーバーライドを読み取ります。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SYSTEM\<ControlSet>\Services\WinSock2\Parameters` | `AutodialDLL` |

**調査方法:** この設定を使うネットワーク機能と、証拠元の Windows のバージョンを確認してください。実際の DLL と、ネットワーク/プロセスの動作を確認します。オーバーライドがあるだけでは、有効な読み込みや悪意のある読み込みがあったことにはなりません。

### CHM ヘルパー DLL {#chm_helper_dll}

**チェック ID:** `chm_helper_dll` · **カタログの ATT&CK:** [T1574.001](https://attack.mitre.org/techniques/T1574/001/)

**Juntei がチェックする内容:** HtmlHelp Author の下にある `Location` を読み取ります。ヘルプ関連のライブラリ/場所をオーバーライドできる箇所です。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Microsoft\HtmlHelp Author` | `Location` |

**調査方法:** このシステムで、関係するヘルプ コンポーネントがこの値を使うかどうかを確認し、選択されているファイルを調べてください。レジストリのオーバーライドは、CHM ドキュメントが開かれたことの証明ではありません。

### NL6 ContentIndex DLL オーバーライド {#content_index_dll}

**チェック ID:** `content_index_dll` · **カタログの ATT&CK:** [T1574](https://attack.mitre.org/techniques/T1574/)

**Juntei がチェックする内容:** アクティブなコントロール セットの ContentIndex の Language の直下にある登録から `DLLOverridePath` を読み取ります。

**調べる証拠:**

- `HKLM\SYSTEM\<ControlSet>\Control\ContentIndex\Language\<language>\DLLOverridePath`。

**調査方法:** 言語/検索コンポーネントは Windows のビルドによって異なる場合があります。ライブラリと、対応するインストール済みのコンポーネントを調べてください。読み込みを裏付けるには、実際のインデックス作成プロセスを追跡します。

### 暗号 ExpoOffload DLL {#crypto_expo_offload}

**チェック ID:** `crypto_expo_offload` · **カタログの ATT&CK:** [T1574.001](https://attack.mitre.org/techniques/T1574/001/)

**Juntei がチェックする内容:** Cryptography の Offload にある `ExpoOffload` 値を、暗号ライブラリのオーバーライド候補として読み取ります。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Microsoft\Cryptography\Offload` | `ExpoOffload` |

**調査方法:** その機能/ビルドに該当するかを確認し、選択されているライブラリの出所を調べてください。珍しい値があるからといって、資格情報の窃取やコードの実行の証拠とみなさないでください。

### Direct3D ソフトウェア ラスタライザー DLL {#direct3d_dll}

**チェック ID:** `direct3d_dll` · **カタログの ATT&CK:** [T1574.001](https://attack.mitre.org/techniques/T1574/001/)

**Juntei がチェックする内容:** Direct3D の Drivers にある `SoftwareRasterizer` のライブラリ オーバーライドを読み取ります。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Microsoft\Direct3D\Drivers` | `SoftwareRasterizer` |

**調査方法:** グラフィックス関連や互換性のためのソフトウェアが、ラスタライザーの設定に影響することがあります。DLL と、互換性のある Direct3D アプリケーションの動作を調べてください。パスが保存されていても、読み込まれたことの証明にはなりません。

### DLL 検索順序の弱体化 {#dll_search_mode}

**チェック ID:** `dll_search_mode` · **カタログの ATT&CK:** [T1574.001](https://attack.mitre.org/techniques/T1574/001/)

**Juntei がチェックする内容:** アクティブな Session Manager の `SafeDllSearchMode` または `CWDIllegalInDllSearch` を、その値を解析した結果が 0 の場合にだけ報告します。これらは検索ポリシーの条件であり、選択されたペイロードではありません。

**調べる証拠:**

- `HKLM\SYSTEM\<ControlSet>\Control\Session Manager`: `SafeDllSearchMode` と `CWDIllegalInDllSearch`。

**調査方法:** 検索ポリシーが弱められていると、別の検索順序攻撃がしやすくなる場合があります。仕込まれた DLL を特定するものでも、実行を証明するものでもありません。0 以外の値や存在しない値は、このチェックでは出力されません。実際に有効な既定値とポリシーは別に評価してください。

**さらに詳しい情報:** [Microsoft ドキュメント](https://learn.microsoft.com/en-us/windows/win32/dlls/dynamic-link-library-security)。

### KnownDLLs の除外 {#exclude_from_known_dlls}

**チェック ID:** `exclude_from_known_dlls` · **カタログの ATT&CK:** [T1574.001](https://attack.mitre.org/techniques/T1574/001/)

**Juntei がチェックする内容:** Session Manager の空でない `ExcludeFromKnownDlls` エントリを、保護された DLL/既知の DLL の検索動作に対する変更として読み取ります。

**調べる証拠:**

- `HKLM\SYSTEM\<ControlSet>\Control\Session Manager\ExcludeFromKnownDlls`。

**調査方法:** 除外が示すのは検索の条件であり、置き換えに使われたライブラリそのものではありません。影響を受けるアプリケーションと、DLL が置かれうる検索場所を見つけ、通常とは異なるイメージの読み込みを裏付けてください。

**さらに詳しい情報:** [Microsoft ドキュメント](https://learn.microsoft.com/en-us/windows/win32/dlls/dynamic-link-library-search-order)。

### hhctrl.ocx DLL オーバーライド {#hhctrl_ocx_dll}

**チェック ID:** `hhctrl_ocx_dll` · **カタログの ATT&CK:** [T1574.001](https://attack.mitre.org/techniques/T1574/001/)

**Juntei がチェックする内容:** 実装済みの HTML Help コントロールの CLSID について、ネイティブ/32 ビットのマシンのクラス ストアと、対応しているユーザーのクラス ストアにある InprocServer32 のオーバーライドを読み取ります。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Classes\CLSID\{adb880a6-d8ff-11cf-9377-00aa003b7a11}\InprocServer32` | `(Default)` |
| `HKLM\SOFTWARE\Classes\Wow6432Node\CLSID\{adb880a6-d8ff-11cf-9377-00aa003b7a11}\InprocServer32` | `(Default)` |
| `HKU\<user>\SOFTWARE\Classes\CLSID\{adb880a6-d8ff-11cf-9377-00aa003b7a11}\InprocServer32` | `(Default)` |
| `HKU\<user>\Software\Classes\Wow6432Node\CLSID\{adb880a6-d8ff-11cf-9377-00aa003b7a11}\InprocServer32` | `(Default)` |

**調査方法:** どのアプリケーションとアーキテクチャがこのコントロールを有効化するかを特定してください。登録された DLL と、ヘルプ関連の動作を調べます。COM の登録は、HTML Help がコンテンツを表示したことの証明ではありません。

### 既知の DLL {#known_dlls}

**チェック ID:** `known_dlls` · **カタログの ATT&CK:** [T1574.001](https://attack.mitre.org/techniques/T1574/001/)

**Juntei がチェックする内容:** アクティブな Session Manager の KnownDLLs キーにある名前付きの値を列挙します。

**調べる証拠:**

- `HKLM\SYSTEM\<ControlSet>\Control\Session Manager\KnownDLLs`: 名前付きの値。

**調査方法:** 多くのエントリは想定どおりの Windows ライブラリであり、ペイロードのパスではなく補助的な設定である値もあります。キー全体を、同じビルドの信頼できる環境と比較してください。このチェックは、アーキテクチャ別の代替の KnownDLLs ツリーまですべてスキャンするわけではありません。

### LSA 拡張機能 DLL {#lsa_extensions}

**チェック ID:** `lsa_extensions` · **カタログの ATT&CK:** [T1574.001](https://attack.mitre.org/techniques/T1574/001/)

**Juntei がチェックする内容:** LsaExtensionConfig の LsaSrv の設定から `Extensions` を読み取ります。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SYSTEM\<ControlSet>\Control\LsaExtensionConfig\LsaSrv` | `Extensions` |

**調査方法:** セキュリティ ソフトウェアが認証コンポーネントを拡張することがあります。実際のライブラリと、証拠元の Windows のバージョンとの互換性を調べ、LSASS によるイメージの読み込みなど、使用を示す独立した証拠を探してください。

### MAPI32 DLL パス オーバーライド {#mapi32_dll_path}

**チェック ID:** `mapi32_dll_path` · **カタログの ATT&CK:** [T1574.001](https://attack.mitre.org/techniques/T1574/001/)

**Juntei がチェックする内容:** ネイティブと 32 ビットのマシン ビューで、Mail クライアントの直下の登録にある `DLLPathEx` と `DLLPath` を読み取ります。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Clients\Mail\<child>` | `DLLPathEx` |
| `HKLM\SOFTWARE\Wow6432Node\Clients\Mail\<child>` | `DLLPathEx` |
| `HKLM\SOFTWARE\Clients\Mail\<child>` | `DLLPath` |
| `HKLM\SOFTWARE\Wow6432Node\Clients\Mail\<child>` | `DLLPath` |

**調査方法:** メール クライアントは正規の MAPI プロバイダーを登録します。どのクライアント/プロバイダーが選択されていたかを確認し、実際のライブラリを調べてください。プロバイダーがインストールされていても、インシデントの期間中にアプリケーションが MAPI を使ったことの証明にはなりません。

### MSDTC XA DLL {#msdtc_xa_dll}

**チェック ID:** `msdtc_xa_dll` · **カタログの ATT&CK:** [T1574.001](https://attack.mitre.org/techniques/T1574/001/)

**Juntei がチェックする内容:** MSDTC の MTxOCI の設定から `OracleXaLib` と `OracleOciLib` を読み取ります。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Microsoft\MSDTC\MTxOCI` | `OracleXaLib` |
| `HKLM\SOFTWARE\Microsoft\MSDTC\MTxOCI` | `OracleOciLib` |

**調査方法:** データベース連携のために、これらのライブラリが正規に必要な場合があります。トランザクション コーディネーターの設定と、インストールされているデータベース ソフトウェアを確認してください。設定されたパスが実行されたと決めつけず、サービス/モジュールの使用と関連付けます。

### NLDP DLL オーバーライド {#nldp_dll}

**チェック ID:** `nldp_dll` · **カタログの ATT&CK:** [T1574.001](https://attack.mitre.org/techniques/T1574/001/)

**Juntei がチェックする内容:** NlsData の `DllOverridePath` 設定値を読み取ります。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\NlsData` | `DllOverridePath` |

**調査方法:** 対象のライブラリ、Windows のビルド、このオーバーライドを使いうる自然言語コンポーネントを確認してください。この値は、インデックス作成や言語処理が行われたことを示すものではありません。

### RDP TestDVCPlugin DLL {#rdp_test_dvc_plugin}

**チェック ID:** `rdp_test_dvc_plugin` · **カタログの ATT&CK:** [T1574.001](https://attack.mitre.org/techniques/T1574/001/)

**Juntei がチェックする内容:** マシンの Terminal Server Client にある `TestDVCPlugin` ライブラリ設定を読み取ります。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Microsoft\Terminal Server Client` | `TestDVCPlugin` |

**調査方法:** 見慣れないテスト用プラグインと、バージョンごとの動作を調べてください。実行を確かめるには、互換性のあるクライアント セッションとライブラリの読み込みが必要です。レジストリの値だけでは、そのどちらも示せません。

### 検索インデクサー DLL オーバーライド {#search_indexer_dll}

**チェック ID:** `search_indexer_dll` · **カタログの ATT&CK:** [T1574.001](https://attack.mitre.org/techniques/T1574/001/)

**Juntei がチェックする内容:** SOFTWARE から Windows Search の `DllPath` オーバーライドを読み取ります。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SOFTWARE\Microsoft\Windows Search` | `DllPath` |

**調査方法:** 対応する Search コンポーネント/バージョンを特定し、対象のファイルを調べてください。Windows Search サービスが動いていない状態や、設定が使われていない状態は、悪意のあるライブラリの読み込みが観測された状態とは別物です。

### Winsock AutoProxy DLL {#winsock_auto_proxy}

**チェック ID:** `winsock_auto_proxy` · **カタログの ATT&CK:** [T1574.001](https://attack.mitre.org/techniques/T1574/001/)

**Juntei がチェックする内容:** NameSpace_Catalog5 の Catalog_Entries と Catalog_Entries64 の直下の登録にある `LibraryPath` を読み取ります。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SYSTEM\<ControlSet>\Services\WinSock2\Parameters\NameSpace_Catalog5\Catalog_Entries\<child>` | `LibraryPath` |
| `HKLM\SYSTEM\<ControlSet>\Services\WinSock2\Parameters\NameSpace_Catalog5\Catalog_Entries64\<child>` | `LibraryPath` |

**調査方法:** ネットワーク プロバイダーは正規のものである場合があります。両方のアーキテクチャ、プロバイダーの出所、関連するネットワーク アプリケーション/イメージ読み込みの証拠を確認してください。これは名前空間プロバイダーに絞った検索であり、考えられるすべての Winsock 拡張を対象にするものではありません。

## アカウントとサインイン画面での表示 { #accounts-and-sign-in-visibility }

ローカル アカウントのレコードと、サインイン画面での表示に関する設定から、ID ベースの永続化が見つかることがあります。これらのチェックは収集された SAM ハイブと SOFTWARE ハイブを調べるもので、Active Directory のアカウント、ドメイン グループのメンバーシップ、過去のログオンの一覧ではありません。

### Administrators グループのメンバーシップ {#admin_group_membership}

**チェック ID:** `admin_group_membership` · **カタログの ATT&CK:** [T1098](https://attack.mitre.org/techniques/T1098/)

**Juntei がチェックする内容:** SAM からローカルの Administrators エイリアスのメンバー一覧をデコードします。報告するのは、非表示のアカウントを指すローカル マシンの SID と、収集された SAM にアカウントもグループも存在しないローカル マシンの SID です。

**調べる証拠:**

- SAM ハイブの `SAM\Domains\Builtin\Aliases\00000220\C` と、`SAM\Domains\Account` の下にあるマシン SID/ユーザー/グループのレコード。
- 非表示の名前との突き合わせに使う `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon\SpecialAccounts\UserList`。

**調査方法:** これは特定の異常に絞ったチェックであり、すべての管理者の一覧ではありません。外部/ドメインの SID は、存在しないローカル ユーザーとしては評価されません。悪意のあるメンバーシップだと結論づける前に、削除されたアカウント、収集のタイミング、不完全なハイブの可能性を調べる必要があります。

### 非表示のローカルアカウント {#hidden_account}

**チェック ID:** `hidden_account` · **カタログの ATT&CK:** [T1564.002](https://attack.mitre.org/techniques/T1564/002/)

**Juntei がチェックする内容:** Winlogon の SpecialAccounts の UserList にある数値 0 の値を報告します。これらは、通常のサインイン画面に表示されない名前を示します。

**調べる証拠:**

- `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon\SpecialAccounts\UserList`: アカウント名の値。

**調査方法:** サービス アカウントやメンテナンス用のアカウントは、意図して非表示にされることがあります。また、この値は、その名前のアカウントが存在することや、管理者であることを示すものではありません。SAM のアカウント レコードやログオンの動作と突き合わせてください。

### RID ハイジャック {#rid_hijacking}

**チェック ID:** `rid_hijacking` · **カタログの ATT&CK:** [T1098](https://attack.mitre.org/techniques/T1098/)

**Juntei がチェックする内容:** SAM のアカウントのサブキー名にある 16 進数の RID と、その F 値のオフセット 0x30 に格納されている RID を比較し、一致しないものを報告します。

**調べる証拠:**

- SAM ハイブの `SAM\Domains\Account\Users\<hexadecimal RID>\F`。

**調査方法:** 不一致はアカウント レコードの重大な異常ですが、破損や収集時の問題の分析が必要になる場合もあります。元のバイト、トランザクション ログの状態、アカウント/ログオンの記録を調べてください。このチェックは、誰がレコードを変更したかを証明するものではありません。

### RID Suborner (非表示の管理者アカウント) {#rid_suborner}

**チェック ID:** `rid_suborner` · **カタログの ATT&CK:** [T1098](https://attack.mitre.org/techniques/T1098/)

**Juntei がチェックする内容:** サブキーの RID が 500 ではないのに、F 値の RID が 500 である SAM アカウントを報告します。これは、管理者の ID をすり替える、より限定されたパターンです。

**調べる証拠:**

- SAM ハイブの `SAM\Domains\Account\Users\<hexadecimal RID>\F`。

**調査方法:** このチェックは、一般的な RID 不一致のチェックと重複します。カタログ上の名前に反して、非表示のサインイン設定は判定の条件に含まれていません。アカウントの表示状態、権限、実際のアカウントの使用は別に確認してください。

## 認証コンポーネントと資格情報の保護 { #authentication-components-and-credential-protection }

ローカル セキュリティ機関 (LSA) は、LSASS と関連コンポーネントを通じてセキュリティ機能を担います。認証パッケージ、パスワード フィルター、ネットワーク プロバイダーは、正規のセキュリティ ソフトウェアである場合もあれば、資格情報に継続的にアクセスするための経路である場合もあります。このうち 2 つのチェックは、自動起動する実行ファイルではなく、保護設定を一覧にします。ホストの役割、Windows のバージョン、実際に有効なポリシーに照らして解釈してください。

### AMSI プロバイダー DLL {#amsi_providers}

**チェック ID:** `amsi_providers` · **カタログの ATT&CK:** [T1546.015](https://attack.mitre.org/techniques/T1546/015/)

**Juntei がチェックする内容:** マシンの AMSI プロバイダーの CLSID を列挙し、可能な場合はネイティブ/32 ビットの InprocServer32 のライブラリを解決します。解決できない登録は、クラス ID のまま保持します。

**調べる証拠:**

- `HKLM\SOFTWARE\Microsoft\AMSI\Providers\<CLSID>` と、解決できる `Classes\CLSID` / `Classes\Wow6432Node\CLSID` の InprocServer32 の登録。

**調査方法:** ウイルス対策製品やセキュリティ製品は、正規に AMSI プロバイダーを登録します。プロバイダー/ライブラリの出所と実際の読み込みを確認してください。登録があっても、AMSI が回避されたことや、プロバイダーが悪意のあるものであることの証明にはなりません。

### 認証パッケージ {#authentication_packages}

**チェック ID:** `authentication_packages` · **カタログの ATT&CK:** [T1547.002](https://attack.mitre.org/techniques/T1547/002/)

**Juntei がチェックする内容:** アクティブなコントロール セットから、LSA の `Authentication Packages` にある空でないエントリを 1 つずつ読み取ります。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SYSTEM\<ControlSet>\Control\Lsa` | `Authentication Packages` |

**調査方法:** 証拠元の Windows のビルドと、インストールされている認証ソフトウェアと比較します。既定以外のパッケージが正規のものである場合もあります。資格情報の傍受があったと結論づける前に、DLL を解決し、読み込みや資格情報に関する動作を裏付けてください。

### DSRM 管理者ログオン動作 {#dsrm_backdoor}

**チェック ID:** `dsrm_backdoor` · **カタログの ATT&CK:** [T1547.001](https://attack.mitre.org/techniques/T1547/001/)

**Juntei がチェックする内容:** 実装済みの ControlSet001、ControlSet002、CurrentControlSet の場所で、数値の `DsrmAdminLogonBehavior=2` を報告します。この設定により、DSRM アカウントを通常の復旧時以外にも使えるようになる場合があります。

**調べる証拠:**

- `HKLM\SYSTEM\ControlSet001\Control\Lsa\DsrmAdminLogonBehavior`、および存在する場合は ControlSet002 と CurrentControlSet。

**調査方法:** 主にドメイン コントローラーに関係します。SYSTEM の Select を使って、どのコントロール セットがアクティブかを確認してください。過去のコントロール セットで一致しても、それが有効だったとは限りません。この値は、攻撃者が DSRM のパスワードを知っていたことや、ログオンしたことを証明するものではありません。

### Credential Guard の構成 {#lsa_cfg_flags}

**チェック ID:** `lsa_cfg_flags` · **カタログの ATT&CK:** [T1547.008](https://attack.mitre.org/techniques/T1547/008/)

**Juntei がチェックする内容:** 設定されている LSA の `LsaCfgFlags` 値を読み取ります。0 だけでなく、通常の有効化の値も対象です。これは、自動起動する実行ファイルではなく、Credential Guard の構成を一覧にするものです。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SYSTEM\<ControlSet>\Control\Lsa` | `LsaCfgFlags` |

**調査方法:** Windows のバージョン、ファームウェア/セキュリティの前提条件、実際に有効なポリシーとあわせて値を解釈してください。保存された 0 や値がないことだけでは、攻撃者による変更、実際の保護状態、資格情報の窃取のいずれも確定しません。

### LSA パスワードフィルター {#lsa_password_filter}

**チェック ID:** `lsa_password_filter` · **カタログの ATT&CK:** [T1556.002](https://attack.mitre.org/techniques/T1556/002/)

**Juntei がチェックする内容:** LSA の `Notification Packages` を読み取ります。パスのないライブラリ名は、収集された Windows の System32 ディレクトリを基準に解決し、必要に応じて `.dll` を付け加えます。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SYSTEM\<ControlSet>\Control\Lsa` | `Notification Packages` |

**調査方法:** パスワード ポリシー製品は、よくフィルターをインストールします。ライブラリと読み込みの証拠を調べ、フィルターが設定されていることと、パスワードの変更や資格情報の傍受が実際に起きた証拠とを区別してください。

### LSASS PPL 保護ステータス {#lsa_run_as_ppl}

**チェック ID:** `lsa_run_as_ppl` · **カタログの ATT&CK:** [T1547.008](https://attack.mitre.org/techniques/T1547/008/)

**Juntei がチェックする内容:** 設定されている LSA の `RunAsPPL` 値を、0 以外の値も含めて読み取ります。これは保護設定の一覧であり、LSASS が保護なしで実行されたかどうかを判定するものではありません。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SYSTEM\<ControlSet>\Control\Lsa` | `RunAsPPL` |

**調査方法:** 実際の LSA 保護は、Windows のバージョン、ポリシー、ファームウェアによるロック、再起動の状態によって決まります。値がないために行が出力されなくても、それは保護を測定した結果ではありません。実際の保護状態の評価には、システムや実行時の独立した証拠を使ってください。

### ネットワークプロバイダー DLL {#network_provider_dll}

**チェック ID:** `network_provider_dll` · **カタログの ATT&CK:** [T1556.008](https://attack.mitre.org/techniques/T1556/008/)

**Juntei がチェックする内容:** アクティブな SYSTEM のコントロール セットで、各サービスの下にある `NetworkProvider\ProviderPath` を読み取ります。

**調べる証拠:**

- `HKLM\SYSTEM\<ControlSet>\Services\<service>\NetworkProvider\ProviderPath`。

**調査方法:** ネットワーク ログオン プロバイダーは正規のものである場合があります。プロバイダーの順序と適用範囲、インストールされているネットワーク/セキュリティ ソフトウェア、実際のライブラリの読み込みを確認してください。ProviderPath 値だけでは、資格情報の傍受は証明されません。

### セキュリティパッケージ {#security_packages}

**チェック ID:** `security_packages` · **カタログの ATT&CK:** [T1547.005](https://attack.mitre.org/techniques/T1547/005/)

**Juntei がチェックする内容:** LSA の `Security Packages` にある空でないエントリを 1 つずつ読み取ります。これらは、設定されたセキュリティ サポート プロバイダーです。

**調べる証拠:**

| レジストリ キー | 調べる値 |
|---|---|
| `HKLM\SYSTEM\<ControlSet>\Control\Lsa` | `Security Packages` |

**調査方法:** 想定される Windows/セキュリティ製品のベースラインと比較し、各ライブラリを調べてください。設定があっても、プロバイダーが読み込まれたこと、資格情報を取得したこと、インシデント中に追加されたことのいずれも証明されません。

## 候補から結論までの進め方 { #work-from-a-candidate-to-a-conclusion }

1. `SourceFile` が示す元のソースを開きます。値全体、XML のアクション、スクリプト、または復元されたデータベース レコードと、それが属するユーザー/ホストを正確に確認します。
2. その仕組みが動作しうるかを判断します。有効化フラグ、ランタイムまたは Windows のバージョン、サービス/タスクの状態、必要なトリガー、ユーザー、アーキテクチャ、アクティブなコントロール セットを確認します。
3. 選択されているプログラム、DLL、スクリプト、アセンブリを調べます。収集したバイト列のハッシュを取り、引数と内容を確認します。見覚えのある Windows のランチャーや発行元の文字列があっても、正規かどうかは決まりません。
4. 独立した証拠を使って、実際に何が起きたかを確かめます。たとえば、プロセスの作成、Sysmon のイメージ読み込み、タスク スケジューラの実行記録、サービスの動作、Prefetch、関連ファイルです。設定変更のイベントは、設定が変わったことを証明できても、ペイロードが実行されたことまでは証明しません。
5. 元のソースのタイムスタンプと、記録された相関の出所を使ってタイムラインを作成します。キーの書き込み、インストールの変更、ファイル/コンテナーの書き込み、実行は、それぞれ別の事実として扱います。
6. 検出結果だけでなく、限界も記録します。たとえば、ハイブの欠落、対象ファイルの欠落、不明なタスク プリンシパル、検証されていない署名者のメタデータ、カービングで得た過去のレコード、裏付けられないトリガーです。

コマンドの構文、プロファイル、すべての出力フィールド、カバレッジの状態については、[Persistence Hunter コマンド ガイド](../commands/persistence-hunter.md) に戻ってください。[アーティファクト ガイド](../artifacts/index.md) では元になるソースを説明しています。[謝辞](acknowledgements.md) では、上流の永続化ツールを紹介しています。
