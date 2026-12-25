# Unix シェルと REPL の履歴 { #unix-shell-and-repl-history }

## 履歴に記録される内容 { #what-the-histories-record }

Unix シェルと、Python と Node.js のプロンプト (REPL) は、入力されたコマンドをユーザーのホーム フォルダーにあるファイルに保存します。Windows 上のこれらのファイルは、Git Bash、Windows で実行した Python と Node.js、そして WSL ディストリビューションの Linux ファイル システムが残したものです。

| ファイル | 書き込むプログラム | 時刻 |
|---|---|---|
| `.bash_history` | bash (Git Bash、WSL、Cygwin、MSYS2) | `HISTTIMEFORMAT` が設定されていた場合のみ。各コマンドの前に `#<seconds>` の行があります |
| `.sh_history` | ksh93 (バイナリ ファイル)、または POSIX モードの bash (テキスト) | なし |
| `.zsh_history`、`.zhistory` | zsh | `EXTENDED_HISTORY` の場合のみ。各コマンドの開始時刻と実行時間 |
| `.local\share\fish\fish_history` | fish | 各コマンドの最後の実行 (`when`)。fish 4.8 以降では、複数回実行されたコマンドの最初の実行 (`added_when`) も |
| `.python_history` | Python のプロンプト。GNU readline、libedit (macOS など)、または Python 3.13 以降の新しい REPL (Windows でも使われます) | なし |
| `.node_repl_history` | Node.js のプロンプト (スクリプトを指定しない `node`) | なし |

<span class="evidence-strength">この証拠から判断できること:</span> そのユーザーのアカウント (または WSL のユーザー) で、誰かがそのプログラムのプロンプトにコマンドを入力したと判断できます。時刻がある場合は、シェルがそれを記録した時刻に入力されたと判断できます。履歴のエントリからは、コマンドが成功したかどうかや、コマンドが何をしたかはわかりません。

## 保存場所と収集 { #locations-and-collection }

```text
C:\Users\<user>\.bash_history                      Git Bash; also .python_history, .node_repl_history and the others
C:\Users\<user>\.local\share\fish\fish_history
C:\Users\<user>\AppData\Local\Packages\<distribution package>\LocalState\rootfs\home\<user>\.bash_history
C:\Users\<user>\AppData\Local\Packages\<distribution package>\LocalState\rootfs\root\.bash_history
C:\Users\<user>\AppData\Local\lxss\home\<user>\.bash_history       the first WSL release
C:\Users\<user>\AppData\Local\lxss\root\.bash_history
C:\Users\<user>\AppData\Local\wsl\<distribution>\rootfs\home\<user>\.bash_history
C:\WSL\<distribution>\rootfs\home\<user>\.bash_history              a distribution imported to a folder
```

これらのどのホーム フォルダーでも、またサービス プロファイルとシステム プロファイル (`C:\Windows\ServiceProfiles\<account>`、`C:\Windows\System32\config\systemprofile`) でも、同じ名前のファイルを読み取ります。WSL 1 は、各ディストリビューションのファイルを `rootfs` フォルダーに保存します。WSL 2 はそれらを `ext4.vhdx` ディスクに保存しますが、Juntei はこのディスクを読み取りません。ディスクから履歴をコピーし (たとえば Linux でマウントして)、`-d` または `-f` で解析してください。

ディレクトリ入力と `auto-parse` は、プロファイルまたは WSL のホーム フォルダーにある、これらの名前のファイルだけを、大文字と小文字を区別せずに読み取ります。たとえば、`Documents` にある `.bash_history` は読み取りません。`HISTFILE`、`PYTHON_HISTORY`、`NODE_REPL_HISTORY`、`fish_history` 変数を使うと、履歴を別の名前で、または別の場所に保存できます。また、Cygwin と MSYS2 には独自のホーム フォルダー (`C:\cygwin64\home\<user>`、`C:\msys64\home\<user>`) があります。こうしたファイルは `-f` で解析してください。このオプションはどのファイルでも読み取り、名前から形式がわからない場合は内容から形式を判別します。Kumade は、ユーザー プロファイルと WSL ディストリビューションにある履歴を収集します。

## 分析時の注意点 { #analyst-cautions }

- **ほとんどのエントリには時刻がありません。** bash がタイムスタンプを書き込むのは、ファイルを保存したシェルで `HISTTIMEFORMAT` が設定されていた場合だけです (ほとんどのディストリビューションは設定していません)。zsh は `EXTENDED_HISTORY` が有効な場合だけ書き込み、Python、Node.js、ksh93 は一切書き込みません。時刻のないエントリは、保存された順に並んでいます。ファイルの更新日時やほかのアーティファクトを使って、時系列上の位置を絞り込んでください。
- **時刻は、シェルがコマンドを記録した時刻です。** bash と fish はコマンドが入力された時刻 (実行前) を記録し、zsh は開始時刻と実行時間を記録します。fish は約 25 コマンドごとにファイルを書き直し、その後は、複数回実行された項目の `when` に最後の実行時刻が残ります。fish 4.8 以降では、最初の実行時刻も項目の `added_when` に残ります。
- **履歴はシェルの終了時に保存されます。** bash、Python、Node.js、zsh (`INC_APPEND_HISTORY` または `SHARE_HISTORY` が設定されていない場合) はセッションの終了時に履歴を書き込み、fish はコマンドごとに書き込みます。ウィンドウを閉じたりプロセスを強制終了したりすると、そのセッションが残らないことがあります。また、収集時にまだ実行中だったセッションのコマンドはファイルにありません。
- **すべてのコマンドが保存されるわけではありません。** ユーザーは、履歴を無効にしたり消去したりできます (`unset HISTFILE`、`history -c`、`HISTFILE=/dev/null`、`fish --private`)。スペースで始まるコマンド (bash の `HISTCONTROL`、zsh の `HIST_IGNORE_SPACE`、fish は既定で) や繰り返されたコマンドを保存しないようにしたり、ファイルを編集または削除したりすることもできます。また、シェルは最新のエントリだけを保持します (既定で bash は 500 件、Node.js は 1,000 件)。コマンドがないことは、何の証明にもなりません。
- **bash の複数行コマンド。** タイムスタンプがある場合は、タイムスタンプの行の後から次のタイムスタンプの行までが 1 つのエントリになります。これは、`HISTTIMEFORMAT` が設定されているときの bash の読み取り方と同じです。`HISTTIMEFORMAT` を設定していないシェルが後からそのようなファイルに追記したコマンドも同じように見えるため、直前のエントリの一部になります。長いエントリは 1 行ずつ読んでください。タイムスタンプがない場合、bash は複数行のコマンドを 1 行に保存します (`cmdhist`)。`lithist` が設定されている場合は複数の行に保存しますが、それらの行は別々のコマンドと区別できません。
- **Node.js は古いテキストを残します。** Node.js は、ファイルを切り詰めずに、ファイルの先頭から履歴を上書きします。そのため、履歴が短くなると、以前の長い行の末尾が新しい行の後に残ります。最後の行が 2 つのコマンドの混ざったものになることがあります (Juntei のテストにもその例があります)。
- **ksh93 は、`r` や `hist -s` で実行したコマンドを 2 回書き込みます。** 入力された内容 (`r print`) を書き込んで取り消しの印を付け、続いて実際に実行されたコマンドを書き込みます。Juntei は、取り消されたコマンドを `EntryNumber` のないレコードとして残します。
- **ユーザーはフォルダー名です。** `User` は、Windows のプロファイル フォルダー (`Users\<name>`) か、Linux のホーム フォルダー (`home\<name>` または `root`) です。後者は WSL 内の Linux のアカウントであり、Windows のアカウントではありません。プロファイル フォルダーの名前は、アカウント名と異なる場合があります。

## Juntei で解析する { #parse-with-juntei }

```text
Usage: juntei parse-file shell-history <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find history files in profiles and WSL home folders
  -f, --file <FILE>      Parse one history file, with any name

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file shell-history -d evidence/ -o shell-history.csv
juntei parse-file shell-history -d evidence/ -t jsonl | jq -r 'select(.Time != null) | [.Time, .User, .Command] | @tsv'
juntei parse-file shell-history -f copied/.zsh_history -o zsh-history.csv
```

既定のファイル形式は CSV です。`-t csv`、`-t json`、`-t jsonl` を指定して `-o` を指定しない場合、レコードは標準出力に書き込まれます。どちらも指定しない場合は、概要だけが表示されます。概要には、シェルごとのファイルとエントリの件数、時刻のあるエントリの件数、最も古い時刻と最も新しい時刻、およびユーザーが表示されます。既存の出力を上書きするには `-C` を追加してください。`-C` を指定しても、入力ファイルの上に出力が書き込まれることはありません。

Juntei は、履歴のエントリごとに 1 つのレコードをファイル内の順に書き込みます。各形式は、それを書き込むプログラムが読み戻すのと同じ方法で読み取ります。

- **bash**: 1 行に 1 つのコマンドです。`#` で始まり、その後に数字が続く行はタイムスタンプで (bash 5.3 の `HIST_TIMESTAMP_START`)、その後の行が 1 つのコマンドになります。値が 0 のもの、大きすぎるもの、2004 年 (bash がタイムスタンプを書き始めた年) より前のもの、`#` の後に数字以外の文字を含むものは、コマンドの行である可能性があるため時刻として扱わず、`Problems` にその旨を示します。後にコマンドがないタイムスタンプは、コマンドのないレコードになります。改行の前の CR は削除します。bash は改行のない最後の行を読み取りませんが、Juntei はその行を表示し、その旨を記録します。
- **zsh**: `\` で終わる行は次の行に続きます。`: <start>:<elapsed>;<command>` から開始時刻と実行時間を得ます (古いバージョンが書き込む終了時刻からも実行時間を求めます)。zsh のメタ化されたバイトはデコードし、先頭の `\:` は `:` として扱います。`:` で始まっていてもこの形式ではない行は、行全体を表示します (zsh はこの行から空のコマンドを読み取ります)。
- **fish**: 各 `- cmd:` 項目を、その `when`、`added_when`、`paths` の行とともに読み取ります。エスケープは `\\` と `\n` だけです。fish が無視する行は、`EntryNumber` のないレコードとして理由とともに残します。
- **Python**: 1 行に 1 つのコマンドです。新しい REPL は、複数行のコマンドの最後の行を除く各行を CR で終えます。それらの行は 1 つのコマンドになります。`_HiStOrY_V2_` で始まるファイルは libedit のもので、そのエスケープ (`\040`、`\M-`、`\^`) をデコードします。
- **Node.js**: 1 行に 1 つのコマンドで、新しいものが先にあります。最初の行の `EntryNumber` が最も大きくなります。Node.js 24 以降は、複数行のコマンドを 1 行に保存し、その各行を逆順に CR で区切って並べます。Juntei はそれらを入力された順に表示します。
- **ksh93**: バイト 0x81 で始まる `.sh_history` は ksh93 のバイナリ履歴です。コマンドは NUL で終わり、コマンド番号の印と取り消しの印の間にあります。0x81 で始まらない `.sh_history` は bash の履歴として読み取ります。

`-f` を指定した場合、名前がこれらのどれでもないファイルは内容で判別します。手がかりは、zsh の拡張形式の行、bash のタイムスタンプ、fish の項目、libedit の最初の行、ksh93 の最初のバイトです。それ以外のテキストは 1 行に 1 つのコマンドとして読み取り、形式を判別できなかったことを `Problems` に示します。

破損があっても処理は止まりません。無効な UTF-8 は U+FFFD になり、1 MiB を超えるコマンドは切り詰め、256 MiB を超えるファイルはそのサイズまで読み取ります。いずれの場合も `Problems` に記録します。エントリのないファイル (空のファイル、またはヘッダーだけのファイル) は、報告したうえでスキップします。

## 出力フィールド { #output-fields }

| フィールド | 解釈 |
|---|---|
| `Time` | シェルがコマンドを記録した時刻 (UTC) です。bash のタイムスタンプ、zsh の開始時刻、または fish の `when` (最後の実行) です。ファイルにそのエントリの時刻がない場合は空です。 |
| `DurationSeconds` | zsh の拡張履歴から得た、コマンドの実行時間です。 |
| `FirstRunTime` | fish の `added_when` です。コマンドを最初に実行した時刻 (UTC) で、fish が繰り返しの実行を 1 つの項目にまとめても残ります。 |
| `Shell` | `bash`、`sh` (bash のテキストの `.sh_history`)、`ksh`、`zsh`、`fish`、`python`、`node` のいずれかです。`-f` で読み取ったファイルの形式を判別できなかった場合は空です。 |
| `Command` | プログラムが読み戻すとおりのコマンドです。複数行のコマンドでは改行を含みます。コマンドのないタイムスタンプでは空です。 |
| `EntryNumber` | プログラムが数えるとおりのエントリの番号で、最も古いものが 1 です。プログラムが数えないレコードでは空です。対象は、コマンドのない bash のタイムスタンプ、fish が無視する行、取り消されたか途中で切れた ksh93 のコマンドです。 |
| `LineNumber` | ファイル内でのエントリの最初の行です。ksh93 のバイナリ ファイルでは空です。 |
| `Offset` | エントリの最初の行、または ksh93 のコマンドのバイト オフセットです。 |
| `User` | プロファイル フォルダー (`Users\<name>`、システム プロファイルの場合は `SYSTEM`) または WSL のホーム フォルダー (`home\<name>`、`root`) から得たユーザーです。 |
| `UserSource` | `ProfilePath` (Windows のプロファイル フォルダー) または `HomePath` (WSL ディストリビューション内の Linux のホーム フォルダー) です。 |
| `Profile` | ファイル、または WSL ディストリビューションがある Windows のプロファイル フォルダーです。 |
| `Distribution` | WSL ディストリビューションです。パッケージ名 (`CanonicalGroupLimited.Ubuntu_79rhkp1fndgsc`)、`AppData\Local\wsl` またはほかの `WSL` フォルダーの下のフォルダー名、最初の WSL リリースの場合は `lxss` です。 |
| `Paths` | fish がコマンドとともに保存したパスです。CSV では `; ` で区切ります。 |
| `SourceFile` | 読み取ったファイルです。入力ディレクトリからの相対パス、`-f` の場合はファイル名です。 |
| `Problems` | プログラムが書き込む形と異なる点です。おかしなタイムスタンプ、プログラムが無視する行、取り消されたコマンドや途中で切れたコマンド、ファイル末尾の改行のない行、無効なテキスト、内容から判別した形式などです。省略しないでください。 |

JSON と JSONL は同じフィールドを保持します。`DurationSeconds`、`EntryNumber`、`LineNumber`、`Offset` は数値、`Paths` と `Problems` はリストで、空の値は `null` です。

## タイムラインでの扱い { #timeline-behavior }

`auto-parse` は、レコードを `ShellHistory/ShellHistory.csv` (または `.json`/`.jsonl`) に保存し、統合された `-j` タイムラインに追加します。`-Z` を指定すると、時刻はそのオフセットで表示されます。`super-timeline` は、時刻のある各エントリから `<shell> command (history)` (`bash command (history)` など) のイベントを作り、コマンドをパスとして入れます。また、各 `FirstRunTime` から `<shell> command first run (history)` のイベントを作ります。コマンドのない bash のタイムスタンプは、`Shell history time stamp without a command` イベントになります。時刻のないエントリはイベントになりません。

## 調査戦略 { #investigation-strategy }

1. すべてのプロファイル、サービス プロファイルとシステム プロファイル、すべての WSL ディストリビューションから履歴を収集し、WSL 2 のディスクからも履歴をコピーします。
2. ダウンロード (`curl`、`wget`)、リモート アクセス (`ssh`、`scp`)、アーカイブ、資格情報ファイル、履歴の設定の変更、ファイルの削除を探します。
3. 時刻のないコマンドを、時刻のあるコマンド、ファイルの更新日時、ほかのアーティファクトの間に位置付けます。
4. [PowerShell 履歴](powershell-history.md)、プロセス作成イベント、Windows で実行されたプログラムについては [Prefetch](prefetch.md) と [Amcache](amcache.md)、そしてコマンドが作成したファイルで裏付けます。

## テストしたバージョン { #tested-versions }

テストには、公開ファイルと、テストのために書き込んだファイルを使用しています。

- plaso にある bash、zsh、fish のサンプル。plaso 自身の期待値と照合しています。
- GNU bash 5.3 (タイムスタンプあり・なし、および POSIX モード)、zsh 5.9 (`EXTENDED_HISTORY` あり・なし)、fish 4.9、ksh 93u+m 1.0.10、Python 3.14 (新しい REPL と GNU readline)、libedit 3.1、Node.js 22 と 24 が Linux 上で書き込んだ履歴。それぞれを書き込んだプログラム自身で読み戻し、Juntei と同じコマンドと時刻が得られることを確認しています。
- テスト用に作成したファイル。各形式の、破損したファイルや通常とは異なるファイルです。

## さらに詳しい情報 { #further-details }

- [PowerShell 履歴](powershell-history.md): PowerShell の PSReadLine 履歴
- [GNU Bash マニュアル: Bash History Facilities](https://www.gnu.org/software/bash/manual/html_node/Bash-History-Facilities.html)
- [zsh マニュアル: History options](https://zsh.sourceforge.io/Doc/Release/Options.html#History)
- [fish ドキュメント: history](https://fishshell.com/docs/current/cmds/history.html)
- [Python ドキュメント: 対話型インタープリターの履歴](https://docs.python.org/3/library/site.html#rlcompleter-config)
- [Node.js ドキュメント: REPL の永続的な履歴](https://nodejs.org/api/repl.html#persistent-history)
- [Microsoft: WSL のファイル システム](https://learn.microsoft.com/en-us/windows/wsl/filesystems)
- [plaso の bash 履歴パーサー](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/bash_history.py)
