# ESE 命令 { #ese-commands }

`parse-ese` 可讀取 Extensible Storage Engine 資料庫。

- SRUM 會將資源使用情形記錄在 `SRUDB.dat`。若另行提供 SOFTWARE 登錄區，還能解析帳戶名稱和 Wi-Fi 名稱。
- Windows Server 會將使用者存取記錄儲存在 `Current.mdb`、`{GUID}.mdb` 和 `SystemIdentity.mdb`。
- Internet Explorer 和舊版 Edge 會將瀏覽歷程記錄、下載、Cookie 和快取項目儲存在 `WebCacheV01.dat`。
- 截至 Windows 11 21H2，Windows Search 一直使用 `Windows.edb`。若要讀取 22H2 以後版本的 SQLite 索引，請使用 [`parse-sqlite windows-search`](sqlite.md#parse-sqlite-windows-search)。
- 從 Windows 10 起，背景智慧型傳送服務 (BITS) 會將工作佇列儲存在 `qmgr.db`。
- 網域控制站將 Active Directory 帳戶和群組儲存在 `ntds.dit`。
- Active Directory 憑證服務的憑證授權單位通常將 `<CA name>.edb` 儲存在 `Windows\System32\CertLog`。

從執行中的系統複製資料庫時，某些最新變更可能只存在於交易記錄中。每個 `parse-ese` 命令預設都會嘗試在記憶體中重播記錄。如果無法重播，Juntei 會說明原因，並直接讀取收集時的資料庫。來源檔案保持不變。使用 `--no-log-replay` 可略過重播，使用 [`ese-recover`](ese-recover.md) 則可寫出復原後的複本。詳見[ESE 交易記錄重播](ese-recover.md)。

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

請參閱 [BITS 工作](../artifacts/bits.md)。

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

請參閱 [AD CS 憑證授權單位資料庫](../artifacts/certlog.md)。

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

每個使用者、電腦、網域控制站、受管理的服務帳戶、信任帳戶、群組與外部安全性主體各一筆記錄，包括已刪除者。
絕不讀取密碼雜湊與其他機密。AD LDS 執行個體資料庫只會回報而不會讀取。請參閱 [Active Directory 帳戶](../artifacts/ntds.md)。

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

請參閱 [SRUM](../artifacts/srum.md)。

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

請參閱 [使用者存取記錄 (UAL)](../artifacts/ual.md)。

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

請參閱 [Internet Explorer 與舊版 Edge](../artifacts/webcache.md)。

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

請參閱 [Windows Search 索引](../artifacts/windows-search.md)。
