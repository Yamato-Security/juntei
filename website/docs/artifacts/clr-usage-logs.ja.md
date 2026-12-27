# .NET CLR 使用状況ログ { #net-clr-usage-logs }

## ログに記録される情報 { #what-the-log-records }

.NET Framework 4 のランタイム (CLR) は、実行するプログラムごとに小さなテキストのログを保持します。これは、Auto NGen、つまり[ネイティブ イメージ タスク](https://learn.microsoft.com/en-us/dotnet/framework/tools/ngen-exe-native-image-generator#native-image-task)が、プログラムの使うライブラリのネイティブ イメージをコンパイルできるようにするためです。ログにはプログラムのイメージ ファイルにちなんだ名前が付き、そのプログラムを実行したアカウントのプロファイルに保存されます。

```text
C:\Users\analyst\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\QuillSorter.exe.log
```

ログの各行には、バインド コンテキストと、プログラムがグローバル アセンブリ キャッシュ (GAC) から読み込んだアセンブリが記録されます。

```text
1,"fusion","GAC",0
1,"WinRT","NotApp",1
3,"System, Version=4.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089","C:\WINDOWS\assembly\NativeImages_v4.0.30319_64\System\d973369fb896a5260fd1c55d1660e08d\System.ni.dll",0
2,"Microsoft.Activities.Build, Version=4.0.0.0, Culture=neutral, PublicKeyToken=31bf3856ad364e35",0
2,"C:\WINDOWS\system32\WinMetadata\Windows.Data.winmd",1
```

- **`1`** は、バインド コンテキストと、ほかの行がそのコンテキストを参照するときの番号を宣言します。デスクトップ プログラムのログは、`fusion`/`GAC` (0) と `WinRT`/`NotApp` (1) で始まります。
- **`3`** は、ランタイムがネイティブ イメージから読み込んだアセンブリで、そのイメージのパスが付きます。
- **`2`** は、ネイティブ イメージを使わずに読み込まれたアセンブリです。`WinRT` コンテキストでは、Windows ランタイムのメタデータ ファイルのパスになります。

ログの名前は、.NET のコードではなくプロセスにちなみます。`powershell.exe` のようにランタイムをホストするネイティブ プログラムには、そのプログラム自身の名前でログが作られます。プログラム自体、`mscorlib`、プログラムのフォルダーから、または `Assembly.LoadFrom` で読み込まれたプライベート DLL、バイト列から読み込まれたアセンブリ、カルチャ固有のリソース アセンブリは記録されません。

<span class="evidence-strength">この証拠から判断できること:</span> このイメージ ファイル名の .NET Framework プログラムが、このプロファイルのアカウントとして少なくとも 1 回実行され、そのランタイムが正常にシャットダウンしたと判断できます。各行は、ファイルを最後に書き込んだ実行で読み込まれた GAC アセンブリを示します。ログにはパス、コマンドライン、ハッシュ、日時がありません。

## ランタイムがログを書き込む条件と、ログが削除される条件 { #when-the-runtime-writes-and-deletes-a-log }

以下の規則は、Windows 11 (バージョン 26H2、ARM64) でランタイムの `clr.dll` 4.8.10011.0 の x64、x86、ARM64 の各ビルドを使ったテストと、そのビルドのコードから得たものです。

- **ランタイムが正常にシャットダウンしたときだけ書き込まれます。** ログは、`Main` から戻ったとき、またはプログラムが `Environment.Exit` を呼び出したときに 1 回書き込まれます。ハンドルされない例外や `Environment.FailFast` で終了したプログラム、または強制終了されたプログラムはログを書き込みません。実行中のプログラムのログは、そのプログラムが終了したときに初めて現れます。
- **書き込みは 24 時間に多くても 1 回です。** ランタイムは起動時と書き込みの直前に、既存のログの最終書き込み時刻を読み取ります。ログが書き込まれてから 24 時間たっていなければ、その実行ではログは変更されません。
- **ファイル全体が置き換えられます。** 後の実行は、古いログの上に新しいログを書き込みます。ファイルの作成時刻は変わらず、各行は最新の実行のものだけになります。
- **32 KiB を超えるログは書き込まれません。** 各行は 32 KiB のバッファーに保持されます。行が収まらない実行では、ログはまったく書き込まれません。テストでは、440 個の GAC アセンブリを読み込んだプログラムは 28,985 バイトのログを書き込み、500 個を読み込んだプログラムはログを書き込みませんでした。
- **このビルドでは、レジストリ値がある場合だけ書き込まれます。** テストしたビルドは、`HKLM\SOFTWARE\Microsoft\.NETFramework` (32 ビット プログラムの場合は `HKLM\SOFTWARE\WOW6432Node\Microsoft\.NETFramework`) の DWORD 値 `AllowPotentiallyInsecureAutoNgenBehaviors` が 1 の場合にだけログを書き込みます。この値がないと、ログは書き込まれませんでした。2021 年の公開研究では既定の設定のコンピューターにログがあったと説明されているため、以前のビルドはこの値がなくてもログを書き込んでいたことになります。更新前に書き込まれたログは、削除されるまで残ります。ランタイムがいつからこの値を必要とするようになったかはテストしていません。
- **その他の設定。** ランタイムの設定 `NGenAssemblyUsageLog` (`HKLM\SOFTWARE\Microsoft\.NETFramework` または `HKCU\SOFTWARE\Microsoft\.NETFramework` の文字列値、または環境変数 `COMPlus_NGenAssemblyUsageLog`) は、プロファイルのフォルダーの代わりに使われます。`C:\Temp\ulog` を指定すると、ログは `C:\Temp\ulog\Microsoft\CLR_v4.0\UsageLogs` に書き込まれました。公開研究によると、存在しないフォルダーを指定するとログはまったく書き込まれません。ランタイムのコードによると、`HKLM\SOFTWARE\Microsoft\.NETFramework\NGen\Policy\v4.0` のポリシー値 `OptimizeUsedBinaries` を 0 にした場合と、ランタイムの設定 `UseLegacyJit` を 1 にした場合も、ログの記録は無効になります (テストしていません)。
- **30 日後に削除されます。** `.NET Framework NGEN v4.0.30319` のスケジュールされたタスクが実行する `NGenTask.exe` のコードによると、このタスクはログを読み取った後、最終書き込み時刻から 30 日を超えたログ、または `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\SpaceManagement` のポリシー値 `MinDaysInDisuse` の日数より古いログを削除します。処理するのは、タスクを実行するアカウントのプロファイルか、コンピューター上のすべてのプロファイルのどちらかです。これはテストしていません。タスクがそのプロファイルを処理していなければ、古いログも残ります。

## 保存場所と収集 { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Users\<user>\AppData\Local\Microsoft\CLR_v4.0_32\UsageLogs\<program>.log
C:\Users\<user>\AppData\Local\Microsoft\CLR_v4.0_ARM64\UsageLogs\<program>.log
C:\Users\<user>\AppData\Local\Packages\<package>\AC\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Windows\System32\config\systemprofile\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Windows\SysWOW64\config\systemprofile\AppData\Local\Microsoft\CLR_v4.0_32\UsageLogs\<program>.log
C:\Windows\ServiceProfiles\LocalService\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Windows\ServiceProfiles\NetworkService\AppData\Local\Microsoft\CLR_v4.0_32\UsageLogs\<program>.log
```

ランタイムはプロセスの `LOCALAPPDATA` フォルダーの下に書き込むため、プロファイルはプログラムを実行したアカウントを示します。フォルダー名はランタイムを示し、x64 は `CLR_v4.0`、x86 は `CLR_v4.0_32`、ARM64 は `CLR_v4.0_ARM64` です。ARM64 の Windows では、AnyCPU または x64 のプログラムはエミュレーション下の x64 ランタイムで実行されて `CLR_v4.0` に書き込み、ネイティブの ARM64 版 Windows PowerShell は `CLR_v4.0_ARM64` に書き込みました。SYSTEM として実行される 32 ビット プログラムは、Windows がファイル アクセスをリダイレクトするため、システム プロファイルの `SysWOW64` 側のコピーに書き込みます。パッケージ アプリは、パッケージの `AC` フォルダーの下にログを保存します (テストしていません)。

システム プロファイルとサービス プロファイルを含め、すべてのプロファイルの `AppData\Local\Microsoft\CLR_*` フォルダーを収集してください。ディレクトリ入力と `auto-parse` は、`CLR_*` フォルダー内の `UsageLogs` フォルダーにあるすべての `.log` ファイルを、どのプロファイルやフォルダーにあっても読み取ります。`UsageLogs` の隣にある `ngen.log` は NGen タスク自身のログで、読み取りません。

## 日時の読み方 { #reading-the-times }

ログには日時がなく、Juntei はファイル システムからも日時を取得しません。ログ ファイルの日時は、`$MFT` (`parse-ntfs mft`) と USN ジャーナル (`parse-ntfs usn-journal`) から読み取ってください。

- **作成時刻:** このフォルダーで、このプログラム名について記録された最初の正常なシャットダウンです。NGen タスクによる削除など、ログが削除されてから再び書き込まれた場合は、その後の最初の実行です。
- **最終更新時刻:** 現在の各行を書き込んだ実行です。その前の書き込みから少なくとも 24 時間後になります。
- **その間の実行:** 書き込みから 24 時間以内の実行、異常終了した実行、アセンブリを読み込みすぎた実行は、ファイルに痕跡を残しません。作成時刻と更新時刻の差が 1 秒以内であれば、ファイルを書き込んだ記録済みの実行は 1 回だけです。
- **時刻は実行の終了を示します。** ランタイムはプログラムのシャットダウン時にログを書き込むため、プログラムはそれより数秒から数日前に開始されています。
- ファイルの **USN ジャーナルのレコード**は、ジャーナルに残っている間は、ファイルが作成された時刻と書き直された時刻を示します。現在のタイムスタンプにはもう表れていない書き込みも含まれます。

アクセス時刻は実行時刻ではありません。

## 分析時の注意点 { #analyst-cautions }

- **名前はイメージ ファイル名にすぎません。** 名前を変更したコピーには新しい名前でログが作られ、別々のフォルダーにある同じ名前のプログラムは 1 つのログを共有します。ログにはパスもハッシュもありません。
- **プロファイルが示すのはアカウントで、人ではありません。** SYSTEM、LocalService、NetworkService として実行されるサービスやスケジュールされたタスクは、それらのアカウントのプロファイルに書き込みます。別のユーザーとして開始されたプログラムは、そのユーザーのプロファイルに書き込みます。
- **ログがないことからわかることはほとんどありません。** そのプログラムは .NET Framework を使っていないか、強制終了またはクラッシュしたか、記録された以前の実行から 24 時間以内に実行されたか、アセンブリを読み込みすぎたか、`AllowPotentiallyInsecureAutoNgenBehaviors` がある場合にだけログを書き込むビルドで実行された可能性があります。NGen タスク、ユーザー、クリーンアップ ツールがログを削除した可能性もあり、前述のランタイムの設定でログの記録が無効になることもあります。
- **各行は最後に記録された実行のものです。** それ以前の実行では、別のアセンブリを読み込んでいた可能性があります。
- **Windows 自体のプログラムもログを書き込みます。** `powershell.exe.log` など、Windows に付属する .NET プログラムやホストのログはよく見られます。
- **ログは改変できます。** どのログも、アカウント自身のプロファイルにあるテキスト ファイルです。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-file clr-usage-logs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find CLR usage logs
  -f, --file <FILE>      Parse one log

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file clr-usage-logs -d evidence/ -o clr-usage-logs.csv
juntei parse-file clr-usage-logs -d evidence/ -t jsonl | jq 'select(.User == "SYSTEM")'
juntei parse-file clr-usage-logs -f Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/powershell.exe.log -t json
```

既定のファイル形式は CSV です。`-t csv`、`-t json`、`-t jsonl` を指定して `-o` を指定しない場合、レコードは標準出力に書き込まれます。どちらも指定しない場合は、概要だけが表示されます。概要には、ログ、アセンブリの行、ランタイムのフォルダー、ユーザー、プログラムが表示されます。既存の出力を上書きするには `-C` を追加してください。`-C` を指定しても、入力ファイルの上に出力が書き込まれることはありません。

Juntei は、ログごとに 1 つのレコードをパスの順に書き込みます。1 つのログは、それを最後に書き込んだ実行についての 1 つのレコードです。ファイル名からプログラムが、フォルダーからユーザーとランタイムがわかります。ログの各行はリストになります。行ごとに 1 つのレコードにすると、すべての行でプログラムとユーザーが繰り返され、多くのアセンブリを読み込むプログラムが多数のイベントのように見えてしまいます。

`-f` を指定すると、どのファイルも使用状況ログとして読み取ります。ユーザーはファイルの絶対パスで上位にあるフォルダーから読み取るため、`-f` で指定したログでもユーザーは失われません。破損があっても処理は止まりません。空のファイル、NUL バイトだけのファイル、途中で切れた最後の行、NUL のパディング、UTF-16 のテキストやバイト オーダー マーク (ランタイムはどちらも書き込みません)、LF の改行、UTF-8 ではないバイト、未知の種類の行、不正な形式の行、宣言されていないコンテキストへの参照があっても、読み取れた内容は残り、`Problems` に何が問題だったかが示されます。ファイルは 1 MiB まで読み取ります。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `ExecutableName` | ログのファイル名から `.log` を除いたもので、`powershell.exe` のようなプログラムのイメージ ファイル名です。 |
| `User` | ログがあるプロファイルのアカウントです。`Users` または `ServiceProfiles` の下のフォルダー名、システム プロファイルの場合は `SYSTEM` (その 32 ビット側のコピーの場合は `SYSTEM (SysWOW64)`) です。ログがプロファイルの `AppData\Local` の下にない場合は空です。 |
| `UserSource` | `User` をフォルダーから読み取った場合は `ProfilePath`、それ以外の場合は空です。 |
| `Package` | パッケージ アプリのログの場合の、パッケージのフォルダー (`Packages\<package>\AC`)。 |
| `Architecture` | `x64`、`x86`、または `ARM64`。そのフォルダーに書き込むランタイムです。 |
| `RuntimeFolder` | `CLR_v4.0`、`CLR_v4.0_32`、`CLR_v4.0_ARM64`、またはそれ以外の `CLR_` で始まるフォルダー名。 |
| `AssemblyCount` | アセンブリの行 (`2` と `3`) の数。 |
| `NativeImageCount` | ネイティブ イメージから読み込まれたアセンブリ (`3` の行) の数。 |
| `AssemblyNames` | アセンブリの簡易名 (またはメタデータ ファイルの名前) を、ログ内の順に並べたもの。 |
| `Assemblies` | 書かれているとおりのアセンブリの表示名 (またはメタデータ ファイルのパス)。 |
| `NativeImages` | `3` の行のネイティブ イメージのパス。 |
| `Contexts` | バインド コンテキスト: `0: fusion, GAC; 1: WinRT, NotApp`。 |
| `SourceFile` | 入力ディレクトリからの相対パスで示したログ。 |
| `Problems` | 空または破損したファイル、別のエンコーディング、不正な形式の行、宣言されていないコンテキスト、またはフォルダーとは別のアーキテクチャのネイティブ イメージ。省略しないでください。 |

CSV では、リストを `; ` で連結します。JSON と JSONL では、`AssemblyNames`、`NativeImages`、`Problems` は文字列のリストです。`Assemblies` は `Line`、`Assembly`、`Name`、`Version`、`Culture`、`PublicKeyToken`、`NativeImage`、`Context` (コンテキストの番号) を持つオブジェクトのリスト、`Contexts` は `Line`、`ID`、`Binder`、`Scope` を持つオブジェクトのリストです。空の値は `null` です。

## タイムラインでの扱い { #timeline-behavior }

`auto-parse` は、レコードを `ProcessExecution/CLRUsageLogs.csv` (または `.json`/`.jsonl`) に保存し、統合された `-j` タイムラインに追加します。ログには日時がないため、`super-timeline` はこれらのレコードからイベントを作りません。レコードは解析結果に残ります。ログをタイムラインに載せるには、そのファイルの `$MFT` と USN ジャーナルのレコードを使用してください。

## 調査戦略 { #investigation-strategy }

1. ユーザーごとにプログラムを一覧にし、Windows 自体の .NET プログラムではない名前や、想定外のアカウントで実行された名前を探します。
2. アセンブリ名を読みます。アセンブリ名からは、`System.Management.Automation` (PowerShell のエンジン)、`System.DirectoryServices`、`System.Net.Http` など、プログラムが使った .NET ライブラリがわかります。
3. `parse-ntfs mft` と `parse-ntfs usn-journal` で、各ログの作成時刻と更新時刻、USN ジャーナルのレコードを調べます。
4. 名前を [Prefetch](prefetch.md)、[Amcache](amcache.md)、[BAM](bam.md)、プロセス作成イベント (Security 4688 または Sysmon 1) と照合して、プログラムのパスとほかの実行時刻を調べます。

## テストしたバージョン { #tested-versions }

テストには、Windows 11 バージョン 26H2 (ビルド 26300、ARM64) のラボの VM で、`clr.dll` 4.8.10011.0 のランタイムが書き込んだログを使用しています。対象は、架空の名前を付けた小さなテスト プログラムと Windows PowerShell です。プログラムは、WinRM セッション、ログオン中のユーザーのセッション、ネットワーク共有、`%TEMP%` から、SYSTEM、LocalService、NetworkService として、x64、x86、ARM64 の各ランタイムで実行しました。正常終了と異常終了の両方があり、24 時間以内と 24 時間後に再実行し、読み込んだ GAC アセンブリは 3 個から 500 個超までです。合成ログは、破損したファイル、変換されたファイル、パッケージ アプリのフォルダーを網羅しています。別途作成した Python の読み取り処理は、すべてのログのすべてのフィールドで同じ値を得ます。[パーサーの検証](../resources/validation.md#net-clr-usage-logs)を参照してください。

## さらに詳しい情報 { #further-details }

- [Prefetch](prefetch.md)、[Amcache](amcache.md)、[BAM](bam.md): プログラムの実行を示すほかの痕跡
- [マスター ファイル テーブル ($MFT)](mft.md) と [USN ジャーナル](usn-journal.md): ログ ファイルの日時
- [Microsoft: Ngen.exe とネイティブ イメージ タスク](https://learn.microsoft.com/en-us/dotnet/framework/tools/ngen-exe-native-image-generator#native-image-task)
- [bohops: Investigating .NET CLR Usage Log Tampering Techniques For EDR Evasion](https://bohops.com/2021/03/16/investigating-net-clr-usage-log-tampering-techniques-for-edr-evasion/)
