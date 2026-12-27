# ESE コマンド { #ese-commands }

`parse-ese` は Extensible Storage Engine のデータベースを解析します。

- SRUM はリソースの使用状況を `SRUDB.dat` に記録します。SOFTWARE ハイブも指定すると、アカウント名と Wi-Fi 名を補完できます。
- Windows Server のユーザーアクセスログは `Current.mdb`、`{GUID}.mdb`、`SystemIdentity.mdb` に保存されます。
- Internet Explorer と従来の Edge は、閲覧履歴、ダウンロード、Cookie、キャッシュを `WebCacheV01.dat` に保存します。
- Windows 11 21H2 までの Windows Search は `Windows.edb` を使用します。22H2 以降の SQLite インデックスには [`parse-sqlite windows-search`](sqlite.md#parse-sqlite-windows-search) を使用してください。
- Windows 10 以降では、バックグラウンド インテリジェント転送サービス (BITS) がジョブ キューを `qmgr.db` に保存します。
- ドメイン コントローラーは Active Directory のアカウントとグループを `ntds.dit` に保存します。
- Active Directory 証明書サービスの証明機関では、通常 `<CA name>.edb` が `Windows\System32\CertLog` に保存されます。

稼働中のシステムからコピーしたデータベースは、最新の変更がまだトランザクションログにしか記録されていないダーティな状態の場合があります。各 `parse-ese` コマンドは、既定でログの再生をメモリ上で試み、結果を表示します。再生できない場合は理由を表示し、収集時のデータベースをそのまま読み取ります。元のファイルは変更しません。ログの再生を省略するには `--no-log-replay` を、復旧済みのコピーを書き出すには [`ese-recover`](ese-recover.md) を使用してください。詳しくは [ESE ログの再生](ese-recover.md) を参照してください。

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-ese <COMMAND> [OPTIONS]

Commands:
  bits            Parse BITS job queues (qmgr.db of Windows 10 and later)
  certlog         Parse AD CS certification authority databases (CertLog)
  help            Print this message or the help of the given subcommand(s)
  ntds            Parse the accounts, computers and groups of a domain controller's database (ntds.dit)
  srum            Parse SRUM databases
  ual             Parse User Access Logging (UAL) databases
  webcache        Parse Internet Explorer and legacy Edge's WebCache databases
  windows-search  Parse Windows Search indexes of Windows 7 to Windows 11 21H2 (Windows.edb)

Options:
  -h, --help  Print help
```

## `parse-ese bits` { #parse-ese-bits }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-ese bits <INPUT> [OPTIONS]

Read the Background Intelligent Transfer Service's job queue: each file of each job with the job's
owner, state, notification command line, proxy, errors and times, and older records carved from it.

Input:
  -d, --directory <DIR>  Directory to search recursively for BITS queue databases (qmgr.db)
  -f, --file <FILE>      File path to one qmgr.db
      --no-log-replay    Read a dirty qmgr.db as it is, without replaying its transaction logs (edb*.log, edb.chk)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, json and jsonl records are written to stdout
  -C, --clobber             Overwrite the output file when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-ese bits -f qmgr.db -o bits.csv
juntei parse-ese bits -d evidence/ -t jsonl \
  | jq 'select(.NotifyCommandLine != null) | {JobName, OwnerSID, NotifyCommandLine, Record}'
```

[BITS ジョブ](../artifacts/bits.md)を参照してください。

## `parse-ese certlog` { #parse-ese-certlog }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-ese certlog <INPUT> [OPTIONS]

Read an Active Directory Certificate Services CA database (<CA name>.edb in Windows\System32\CertLog):
one record per certificate request, joined with its issued certificate, request attributes and extensions.

Input:
  -d, --directory <DIR>  Directory to search recursively for CA databases (.edb files in CertLog folders and other .edb files with the CA tables)
  -f, --file <FILE>      File path to one CA database (<CA name>.edb), whatever its name
      --no-log-replay    Read a dirty database as it is, without replaying its transaction logs (edb*.log, edb.chk)

Output:
  -o, --output <FILE>       Save every certificate request to this file
      --crl-output <FILE>   Also save certificate revocation lists to a separate file in the same format
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, json and jsonl records are written to stdout
  -C, --clobber             Overwrite the output file when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-ese certlog -d CertLog -o certlog.csv --crl-output crls.csv
juntei parse-ese certlog -f EXAMPLE-CA.edb -t jsonl | jq 'select(.IdentityNotes | length > 0)'
```

[AD CS 証明機関データベース](../artifacts/certlog.md)を参照してください。

## `parse-ese ntds` { #parse-ese-ntds }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-ese ntds <INPUT> [OPTIONS]

List every user, computer, group, managed service account, trust account and foreign security
principal, deleted ones included, with account flags, delegation, times and direct group
memberships. Password hashes and other secrets are never read.

Input:
  -d, --directory <DIR>  Directory to search recursively for Active Directory databases (ntds.dit)
  -f, --file <FILE>      File path to one ntds.dit
      --no-log-replay    Read ntds.dit without replaying its transaction logs (edb*.log, edb.chk)

Output:
  -o, --output <FILE>       Save every security principal to this file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, json and jsonl records are written to stdout
  -C, --clobber             Overwrite the output file when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-ese ntds -f NTDS/ntds.dit -o accounts.csv
juntei parse-ese ntds -d evidence/ -t jsonl | jq 'select(any(.MemberOf[]?; endswith("\\Domain Admins")))'
```

ユーザー、コンピューター、ドメイン コントローラー、管理されたサービス アカウント、信頼アカウント、グループ、外部セキュリティ プリンシパルごとに、削除されたものも含めて 1 つのレコードを出力します。パスワード ハッシュやその他のシークレットは読み取りません。AD LDS のインスタンスのデータベースは、読み取らずに報告します。[Active Directory のアカウント](../artifacts/ntds.md)を参照してください。

## `parse-ese srum` { #parse-ese-srum }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-ese srum <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for SRUM databases (SRUDB.dat)
  -f, --file <FILE>      File path to one SRUM database (SRUDB.dat)
  -r, --software <FILE>  The SOFTWARE hive, for account and Wi-Fi names (default: config/SOFTWARE of the same Windows, or a SOFTWARE next to the database)
      --no-log-replay    Read a dirty database as it is, without replaying its transaction logs (SRU*.log, SRU.chk)

Output:
  -o, --output <PATH>        Save every entry: a directory of CSV tables, or a file (json, jsonl; with -d a directory with one file per database)
  -t, --output-type <TYPE>   Output type: csv (default), json, jsonl. Without -o, json and jsonl entries are written to stdout
  -C, --clobber              Overwrite files when saving
      --include-value-state  With -t json or jsonl: how each database value was read (_value_state: parsed, null, absent, unsupported, damaged) and its bytes in hex (_raw)

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-ese srum -f SRUDB.dat -r SOFTWARE -o srum-csv
juntei parse-ese srum -f SRUDB.dat -t jsonl | jq 'select(.Provider == "NetworkUsages")'
```

[SRUM](../artifacts/srum.md)を参照してください。

## `parse-ese ual` { #parse-ese-ual }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-ese ual <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for UAL databases (Current.mdb, {GUID}.mdb, SystemIdentity.mdb)
  -f, --file <FILE>      File path to one UAL database (role names come from the SystemIdentity.mdb next to it)
      --no-log-replay    Read dirty databases as they are, without replaying their transaction logs (Svc*.log, Svc.chk)

Output:
  -o, --output <PATH>       Save every row: a directory of CSV tables, or a file (json, jsonl)
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, json and jsonl rows are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-ese ual -d Sum -o ual-csv
juntei parse-ese ual -d Sum -t jsonl | jq 'select(.Table == "CLIENTS")'
```

[ユーザーアクセスログ (UAL)](../artifacts/ual.md)を参照してください。

## `parse-ese webcache` { #parse-ese-webcache }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-ese webcache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for WebCache databases (WebCacheV01.dat)
  -f, --file <FILE>      File path to one WebCache database (a dirty one is read with the transaction logs beside it)
      --no-log-replay    Read a dirty database as it is, without replaying its transaction logs (V01*.log, V01.chk)

Output:
  -o, --output <PATH>       Save every row: a directory of CSV tables, or a file (json, jsonl)
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, json and jsonl rows are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-ese webcache -d Users -o webcache-csv
juntei parse-ese webcache -f WebCacheV01.dat -t jsonl | jq 'select(.Table == "History")'
```

[Internet Explorer と従来の Edge](../artifacts/webcache.md)を参照してください。

## `parse-ese windows-search` { #parse-ese-windows-search }

```text
Usage:
  juntei parse-ese windows-search <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows Search indexes (Windows.edb; the SQLite Windows.db of Windows 11 22H2 and later is named for parse-sqlite windows-search)
  -f, --file <FILE>      File path to one Windows.edb
      --no-log-replay    Read Windows.edb without replaying transaction logs (.log/.chk or .jtx/.jcp)

Output:
  -o, --output <FILE>       Save every indexed item to this file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, json and jsonl records are written to stdout
  -C, --clobber             Overwrite the output file when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-ese windows-search -f Windows.edb -o windows-search.csv
juntei parse-ese windows-search -d evidence/ -t jsonl \
  | jq 'select(.Store == "file") | {ItemPath, DateModified, GatherTime, FileOwner}'
```

[Windows Search のインデックス](../artifacts/windows-search.md)を参照してください。
