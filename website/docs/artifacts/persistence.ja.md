# レジストリの自動起動 { #registry-autostarts }

## 自動起動とは { #what-they-are }

Windows は、レジストリの多くの場所の設定に従ってプログラムを起動し、DLL を読み込みます。そのタイミングは、ブート時、ログオン時、プログラムの開始時または終了時、`cmd.exe` が開いたとき、COM クラスが作成されたとき、あるいはスプーラー、LSA、netsh、タイム サービスがプラグインを読み込むときです。攻撃者はこれらの場所を永続化、権限昇格、DLL インジェクションに使いますが、正規のソフトウェアも使います。Juntei は、`SOFTWARE`、`SYSTEM`、`NTUSER.DAT`、`UsrClass.dat` からこれらを読み取り、1 つの表にまとめます。プログラム、DLL、パッケージごとに 1 つのレコードを書き込み、それぞれに MITRE ATT&CK のテクニックをタグ付けします。

<span class="evidence-strength">この証拠から判断できること:</span> このプログラムまたは DLL が起動・読み込みされるよう、ハイブ内に設定されていました。実行そのものを証明するものではありません。実行されるには、各仕組みが必要とする条件 (ログオン、デバッグ対象のプログラムの起動、クラスの作成など) がそろう必要があり、実行を示す別の証拠も必要です。

## 保存場所 { #locations }

| ハイブ | 読み取る内容 |
|---|---|
| `SOFTWARE` | `Microsoft\Windows\CurrentVersion\Run`、`RunOnce` (+`Setup`)、`RunOnceEx`、`RunServices(Once)`、`Policies\Explorer\Run` と、それらの `Wow6432Node` およびターミナル サーバーのインストール モードのコピー。`Explorer\StartupApproved\Run`、`Run32`、`StartupFolder`。`Winlogon` (`Shell`、`Userinit`、`Taskman`、`AppSetup`、`GinaDLL` など、および `Notify`)。`Windows` の `AppInit_DLLs` と `LoadAppInit_DLLs`。`Image File Execution Options\*` の `Debugger` (`UseFilter` を含む) と `VerifierDlls`。`SilentProcessExit\*` の `MonitorProcess`。`Active Setup\Installed Components\*` の `StubPath`。`NetSh`。`Command Processor` の `AutoRun` |
| `SYSTEM` | `Control\Session Manager` (`BootExecute`、`SetupExecute`、`Execute`、`PendingFileRenameOperations`、`KnownDLLs`、`AppCertDlls`、`Environment` の .NET プロファイラー変数)。`Control\Lsa` の `Authentication`、`Security`、`Notification Packages` (+`OSConfig`)。`SecurityProviders`。`Control\Print` のモニター、プロバイダー、プリント プロセッサー。`Services\W32Time\TimeProviders` |
| `NTUSER.DAT` | ユーザーの `Run` キーと `StartupApproved`。`Windows NT\CurrentVersion\Windows` の `Load` と `Run`。`Winlogon` の `Shell`。`Environment` (`UserInitMprLogonScript`、.NET プロファイラー)。`Control Panel\Desktop` の `SCRNSAVE.EXE`。`PackagedAppXDebug`。`Command Processor` の `AutoRun`。`Software\Classes` (`UsrClass.dat` として読み取ります) |
| `UsrClass.dat` | `CLSID\*\InprocServer32` と `LocalServer32` (`Wow6432Node` の下のものも)。プログラムの種類 (`exefile`、`batfile`、`scrfile` など) と、自動昇格するプログラムが起動するもの (`ms-settings`、`mscfile`、`Folder` など) の `shell\open\command`。`ActivatableClasses\…\DebugInformation` |

各ハイブをトランザクション ログとともに収集してください。ユーザー ハイブは `Users\<name>\NTUSER.DAT` と `Users\<name>\AppData\Local\Microsoft\Windows\UsrClass.dat` にあります。

## 分析時の注意点 { #analyst-cautions }

- **既定の項目も報告されます。** クリーンなシステムでは、ほとんどのレコードは Windows の既定の項目です。
  - `Userinit` は `userinit.exe` です。
  - `Shell` は `explorer.exe` です。
  - `KnownDLLs`、LSA パッケージ、プリント モニター、netsh ヘルパー、Active Setup コンポーネントには、どれも標準のエントリがあります。

  同じバージョンのクリーンなビルドと異なるものを探してください。
- **`StartupApproved` が対象とするのは、タスク マネージャーのスタートアップ一覧だけです。** そこで `Run` のエントリやスタートアップ フォルダーのファイルが無効にされているかどうかと、無効にされた日時を示します。対応する `Run` の値がないエントリは、詳細に "only in StartupApproved" と記載して報告します。削除された自動起動がわかる場合があります。
- **`OverridesMachineRegistration` にはシステムの `SOFTWARE` ハイブが必要です。** ユーザーの COM クラスやコマンドはこのハイブと照合されます。このハイブは、ホストの `SYSTEM` ハイブと同じ方法で見つけます。オーバーライドは COM ハイジャックのパターン (T1546.015) です。ただし、OneDrive などのユーザーごとのインストールも、何もオーバーライドしない独自のクラスを登録します。
- **`ImagePath` と `Args` は、判別できる場合にだけコマンド ラインから分割します。**
  - 引用符で囲まれたプログラムは、閉じ引用符の位置で分割します。
  - フォルダーを含まない最初の単語は、プログラムとみなします (`cmd /c …`)。
  - それ以外の場合は、プログラムの拡張子で終わる最も短い先頭部分で分割します。

  スペースを含み、引用符で囲まれていないパスでは、別のプログラム (`C:\Program.exe`) が存在すると、そちらが実行される可能性があります。
- **`VerifierDlls` と `MonitorProcess` の `Enabled` は `GlobalFlag` で決まります。** `VerifierDlls` が読み込まれるのは、`0x100` がある場合だけです。`MonitorProcess` が実行されるのは、`0x200` があり、かつ `SilentProcessExit\<program>` の `ReportingMode` に `0x1` がある場合だけです。モードが `2` (ダンプ) または `4` (通知) の場合は何も実行されず、`Details` にモードのフラグ名が示されます。
- **`KeyLastWrittenUTC` は、値ではなくキーの最終書き込み日時です。** 複数の値が同じ日時を共有します。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-registry persistence <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find SOFTWARE, SYSTEM, NTUSER.DAT and UsrClass.dat hives
  -f, --file <FILE>      Parse one of them
      --log1/--log2      Supply transaction logs explicitly
      --no-logs          Do not replay logs

Filtering:
      --all-control-sets  Every control set of a SYSTEM hive, not only the one in use

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
```

```bash
juntei parse-registry persistence -d collection/ -o persistence.csv
juntei parse-registry persistence -f NTUSER.DAT -t jsonl \
  | jq 'select(.Mechanism != "com_server" or .OverridesMachineRegistration == true)'
```

概要には、仕組みごとのレコード件数が表示されます。また、`Run` の値がなくなった `StartupApproved\Run` と `Run32` のエントリ (スタートアップ フォルダーのファイルには、なくなる値がありません) と、コンピューター全体の登録をオーバーライドするユーザーの COM クラスとコマンドも一覧表示されます。

ほかの `parse-registry` コマンドと同様に、読み取るファイルのいずれかを `-o` に指定すると、`-C` を指定しても拒否します。対象は、ハイブ、そのトランザクション ログ、システムの SYSTEM ハイブと SOFTWARE ハイブで、パス、シンボリック リンク、ハード リンクのどれで指定した場合も同じです。判別できない場合は書き込みません。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `Host`, `SourcePath`, `HiveType` | ホスト、読み取ったハイブ、その種類。 |
| `User`, `UserSID` | ユーザー ハイブの場合: プロファイル フォルダーと SID。SID は `UsrClass.dat` のルート キーの名前から、それがなければシステムの `ProfileList` から取得します。 |
| `Mechanism` | `run`, `run_once`, `winlogon`, `ifeo_debugger`, `silent_process_exit`, `appinit_dlls`, `appcert_dlls`, `boot_execute`, `lsa_security_package`, `com_server`, `uac_bypass_command`, … |
| `AttackTechnique` | 当てはまる場合は MITRE ATT&CK のテクニック (`T1547.001`、`T1546.012` など)。 |
| `KeyPath`, `ValueName` | ハイブのルートの下のキー (名前は書き込まれたとおり) と値 (空の場合は既定値)。 |
| `Data` | 値のテキスト、またはリストの 1 項目。読み取れない場合や、エントリが `StartupApproved` にしかない場合は空です。 |
| `ImagePath`, `Args` | プログラムまたは DLL と引数。両者を区別できる場合に値があります (上記を参照)。 |
| `Enabled`, `DisabledAtUTC` | `StartupApproved`、`LoadAppInit_DLLs`、`GlobalFlag` (`ReportingMode` を含む)、`UseFilter`、`IsInstalled`、タイム プロバイダーの `Enabled`、`ScreenSaveActive` が示す状態。どれにも示されていない場合は空です。 |
| `Details` | 追加情報: 保留中の名前変更の内容、COM クラスの名前、`ReportingMode`、`FilterFullPath`、Active Setup の `ShellComponent` など。 |
| `OverridesMachineRegistration` | ユーザーの COM クラスまたはコマンドの場合: コンピューターにも同じものが登録されているかどうか。システムの `SOFTWARE` ハイブがない場合は空です。 |
| `WOW64` | `Wow6432Node` の下にあるもの: 32 ビット プログラム用。 |
| `KeyLastWrittenUTC` | キーの最終書き込み日時。 |
| `DataRaw` | テキストではない場合、または有効な UTF-16 ではない場合の値のバイト列 (16 進数)。 |
| `TransactionLogStatus`, `LogsApplied` | レジストリの復旧に関する情報。 |
| `Problems` | 誤った値の型、読み取れないデータ、サイズが正しくない `StartupApproved` エントリ。 |

## 調査戦略 { #investigation-strategy }

1. まず概要を確認します。
   - コンピューター全体の登録をオーバーライドする COM クラスとコマンド。
   - `Run` の値がない `StartupApproved` エントリ。
   - 通常はエントリがほとんどない仕組み (`ifeo_debugger`、`silent_process_exit`、`appinit_dlls`、`appcert_dlls`、`uac_bypass_command`、`file_association`、`logon_script`、`dotnet_profiler`)。
2. LSA パッケージ、`BootExecute`、`KnownDLLs`、プリント モニター、netsh ヘルパーを、同じバージョンの Windows のクリーンなビルドと比較します。
3. `ImagePath` をファイル システム ($MFT、ハッシュ、署名) と照合し、ユーザー プロファイル、`ProgramData`、`Temp` のパスを確認します。
4. `KeyLastWrittenUTC` を、Security ログと Sysmon のレジストリ イベント、プロセス作成、Prefetch、Amcache と関連付けます。
5. `parse-registry read --recover-deleted` を使って、これらのキーから削除された自動起動を探します。

## さらに詳しい情報 { #further-details }

- [MITRE ATT&CK T1547 Boot or Logon Autostart Execution](https://attack.mitre.org/techniques/T1547/)
- [MITRE ATT&CK T1546 Event Triggered Execution](https://attack.mitre.org/techniques/T1546/)
- [Microsoft: Run および RunOnce レジストリ キー](https://learn.microsoft.com/en-us/windows/win32/setupapi/run-and-runonce-registry-keys)
- [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser)
