# ESE ログの再生 { #ese-log-replay }

SRUM (`SRUDB.dat`)、Internet Explorer と従来の Edge の WebCache (`WebCacheV01.dat`)、Windows Search のインデックス (`Windows.edb`)、ユーザーアクセスログ (`Current.mdb` とその他の `.mdb` ファイル) は、Extensible Storage Engine (ESE) データベースです。ESE はすべての変更をまずトランザクション ログに書き込み、データベース ファイルにはその後で書き込みます。そのため、Windows が開いている間にコピーしたデータベースは、通常*ダーティ*な状態です。ヘッダーには Dirty Shutdown と記録されており、コミット済みのトランザクションの最新の変更はまだログにしか存在しません。

Juntei はこれらのログを読み取り、Windows 自身のソフト リカバリ (`esentutl /r`) と同じようにメモリ上で再生します。データベースもログも変更しません。

## ログ ストリームのファイル { #files-of-a-log-stream }

ログはデータベースの隣にあり、3 文字の共通のベース名を持ちます。

| ファイル | 内容 |
|---|---|
| `<base>.log` | 現在のログ世代です。 |
| `<base>XXXXX.log`、`<base>XXXXXXXX.log` | 書き終えた世代で、16 進数で番号が付いています。 |
| `<base>.chk` | チェックポイントです。再生の開始位置を示します。 |
| `<base>res00001.jrs`、`<base>tmp.log` | 予備のログです。再生には必要ありません。 |

| データベース | フォルダー | ベース名 |
|---|---|---|
| `SRUDB.dat` | `C:\Windows\System32\sru\` | `SRU` |
| `WebCacheV01.dat` | `%LOCALAPPDATA%\Microsoft\Windows\WebCache\` | `V01` |
| `Windows.edb` | `C:\ProgramData\Microsoft\Search\Data\Applications\Windows\` | `MSS`, `edb` (`*.jtx`, `*.jcp`) |
| `qmgr.db` | `C:\ProgramData\Microsoft\Network\Downloader\` | `edb` |
| `<CA name>.edb` | `C:\Windows\System32\CertLog\` | `edb` |
| `ntds.dit` | `C:\Windows\NTDS\`, `C:\Windows\Logs\` | `edb` |
| `Current.mdb`、`{GUID}.mdb`、`SystemIdentity.mdb` | `C:\Windows\System32\LogFiles\Sum\` | `Svc` |

データベースは、ログ ファイルも含まれるように、フォルダーごと収集してください。フォルダーに別のデータベースのログもある場合、Juntei はファイル内のシグネチャによって、ファイル名にかかわらずこのデータベースのログ ファイルを見分け、それ以外は無視します。

ログを使わずにデータベース ファイルだけを読み取るには、`auto-parse --no-log-replay` を使用します。この場合、テーブルと JSONL タイムラインには、ファイル自体に含まれる内容だけが表示されます。`ese-recover` では、`-l` でログを探すフォルダーを 1 つだけ指定できます。`-C` を指定しても、復旧したコピーで元のデータベースやログが置き換えられることはありません。

### 別のフォルダーにあるドメイン コントローラーのログ { #domain-controller-logs-in-another-folder }

ドメイン コントローラーは、Active Directory のデータベースを `ntds.dit` に保存します。通常はログ ファイルと一緒に `C:\Windows\NTDS` にあります。管理者は、ログ ファイルとチェックポイントを別のフォルダーに移動できます。`D:\NTDS\Logs` のように、別のドライブに置くこともよくあります。その場合、Juntei はログを再生する前に、まずその場所を見つける必要があります。

これらのファイルの場所は、ドメイン コントローラーの `SYSTEM` レジストリ ハイブにある `Services\NTDS\Parameters` の 3 つの値に記録されています。

| レジストリ値 | 示す場所 |
|---|---|
| `DSA Database file` | `ntds.dit` の場所です。 |
| `Database log files path` | ログ ファイル (`edb.log`、`edb00001.log` など) のフォルダーです。 |
| `DSA Working Directory` | チェックポイント (`edb.chk`) のフォルダーです。 |

収集したデータにこのハイブがあり、ハイブが示す場所から `ntds.dit` を収集している場合、Juntei はハイブが示すフォルダーでログとチェックポイントを探します。これらのフォルダーは、同じ収集データの別のドライブにあってもかまいません。Juntei は、フォルダー名でドライブを見分けます。名前は、`C` や `D` のようなドライブ文字か、`Volume2` や `Volume-2` のような番号です。フォルダー内のログ ファイルがこのデータベースのものである場合にだけ、そのフォルダーを使用します。

ハイブがない場合は、`Windows\NTDS` の隣にある `Windows\Logs` フォルダーも探します。ドメイン コントローラーによっては、ここにログを置いています。

## パーサーでの再生 { #in-the-parsers }

`parse-ese bits`、`parse-ese certlog`、`parse-ese ntds`、`parse-ese srum`、`parse-ese ual`、`parse-ese webcache`、`parse-ese windows-search` は、データベースがダーティな場合、既定でログの再生を試みます。コンソールには再生結果が表示され、再生できなかった場合はその理由が表示されます。

```text
SRUDB.dat: recovered the dirty database in memory with its transaction logs (SRU.chk and 12 log files): generations 0x7 to 0xC (2026-12-17 06:55:05.642 UTC to 2026-12-17 06:55:05.811 UTC), 3356 log records, 237 page changes redone (1415 already in the file), 61 transactions committed, 0 left open and rolled back.
```

結果の概要には、この方法で復旧したデータベースの数 (`Recovered with transaction logs (in memory)`) と、ダーティなままのデータベースの数が示されます。[`auto-parse`](auto-parse.md) では、`manifest.json` にある各タスクのレコードが、ダーティなデータベースを `EseLogReplay` に列挙します。使用したファイル、世代、レコード数とトランザクション数、または再生を拒否した理由が記録されます。`--vhdx` または `--e01` を指定した場合、コピーされるデータベースの隣にあるログ ストリームのファイルも一緒にコピーされます。

`--no-log-replay` は、以前のバージョンの Juntei と同じように、ダーティなデータベースをそのまま読み取ります。ファイル単体に何が含まれているかを確認したい場合、たとえば再生後の結果と比較したい場合に使用してください。

## 再生を拒否する場合 { #when-replay-is-refused }

Juntei は推測で処理を進めず、再生を拒否します。拒否した場合は、データベースをそのまま読み取り、理由を表示し、問題として報告したうえで、そのデータベースをダーティなままのデータベースとして数えます。次の場合に拒否します。

- ログ世代が欠落している、破損している、または別のログ ストリームのものである場合です (各世代は、作成時刻とチェックサムが一致した状態で、直前の世代に続いている必要があります)。
- データベースが、見つかった最新のログよりも新しいログ世代を必要とする場合です。
- Juntei が再生しない種類のログ レコードがある場合です。データベースの縮小、ページの移動、スクラブ、Windows 7 のログ形式がこれに当たります。
- ページの状態が、ログが想定しているものと異なる場合です。
- 再生のために 1 GiB を超える変更済みページを保持する、5,000 万件を超えるログ レコードを読み取る、または 4 GiB を超えるログを読み取ることになる場合です。

専用のログ ストリームが隣にないダーティなデータベースは、これまでどおりそのまま読み取られ、ダーティなままのデータベースとして数えられます。

## `ese-recover` { #ese-recover }

`juntei ese-recover` は、ダーティなデータベースの復旧済みコピーを書き出します。このコピーではログが再生され、ヘッダーが Clean Shutdown とマークされているため、整合性のあるデータベースしか読み取れないツールでも使用できます。データベースとログは読み取るだけで、`-C` を指定した場合でも、コピーがそれらのいずれかを上書きすることはありません。

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei ese-recover -f <FILE> -o <FILE> [OPTIONS]

Input:
  -f, --file <FILE>  The dirty ESE database (SRUDB.dat, WebCacheV01.dat, Windows.edb, Current.mdb, ntds.dit, ...)
  -l, --logs <DIR>   Override log discovery with this folder (.log/.chk or .jtx/.jcp)

Output:
  -o, --output <FILE>  The recovered copy to write (never one of the inputs, which are only read)
  -C, --clobber        Overwrite the output file

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei ese-recover -f SRUDB.dat -o SRUDB-recovered.dat
juntei ese-recover -f evidence/WebCacheV01.dat -l evidence/WebCache -o WebCacheV01-recovered.dat
```

コンソールには、再生したファイル、世代とその時刻、各種の件数、データベースとコピーの SHA-256 が表示されます。すでに正常にシャットダウンされているデータベースは、変更せずにそのままコピーされます。データベースのログが見つからない場合や再生が拒否された場合、`ese-recover` は終了ステータス 1 で終了し、何も書き出しません。

## `esentutl /r` との比較 { #comparison-with-esentutl-r }

| | Juntei | `esentutl /r` |
|---|---|---|
| 証拠ファイル | 読み取るだけです。再生はメモリ上で行うか、`ese-recover` で新しいファイルに書き出します。 | データベースとログをその場で変更するため、コピーに対して実行してください。 |
| プラットフォーム | Linux、macOS、Windows で動作します。 | Windows でのみ動作します。 |
| データベースのバージョン | Windows 8 および Windows Server 2012 以降のログに対応しています。 | 自身の ESE バージョンが対応するものに限られます。古い Windows では新しいデータベースを拒否することがあります。 |
| ログの欠落や破損 | 理由を示して拒否し、データベースはそのまま読み取ります。 | エラーで停止します。 |
| 開いたままのトランザクション | ロールバックします。 | ロールバックします。 |
| Windows 7 のログ | 拒否します。 | そのログに対応している Windows のバージョンで再生します。 |

## 検証 { #validation }

この再生機能は、Microsoft の Extensible Storage Engine (MIT ライセンス) の復旧コードを移植したもので、[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) に含まれています。Windows 11 の ESE で生成した 19 のシナリオ (挿入、ページ分割、更新、削除とマージ、ロング値、セカンダリ インデックス、エスクロー更新、開いたままのトランザクション、4 KB・8 KB・32 KB のページ、古いデータベース形式) と、実際のシステムから取得したダーティな Windows 11 の `SRUDB.dat` において、再生で得られるすべてのテーブル、インデックス、ロング値は、Windows 自身の復旧の結果と一致します。Windows 7 のログは、テストに使えるサンプルがなかったため拒否します。
