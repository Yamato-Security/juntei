# Comandos ESE { #ese-commands }

`parse-ese` trata bancos de dados do Extensible Storage Engine. O `SRUDB.dat` do SRUM é um banco de dados ESE;
o hive SOFTWARE opcional enriquece os nomes de contas e de redes Wi-Fi. Os bancos de dados do Registro de
acesso do usuário do Windows Server (`Current.mdb`, `{GUID}.mdb` e `SystemIdentity.mdb`) também são bancos
de dados ESE, assim como o `WebCacheV01.dat`, onde o Internet Explorer e o Edge legado guardam seu histórico,
downloads, cookies e cache, o `Windows.edb`, o índice do Windows Search até o Windows 11 21H2 (o índice
SQLite do 22H2 e posteriores é lido pelo [`parse-sqlite windows-search`](sqlite.md#parse-sqlite-windows-search)),
e o `qmgr.db`, a fila de trabalhos do Serviço de Transferência Inteligente em Segundo Plano (BITS) do Windows 10
e posteriores.
O `ntds.dit`, o banco de dados do Active Directory de um controlador de domínio, também é um banco de dados ESE.
O mesmo vale para o banco de dados de uma autoridade de certificação dos Serviços de Certificados
do Active Directory, o `<CA name>.edb` em `Windows\System32\CertLog`.

Um banco de dados copiado de um sistema em execução costuma estar sujo (dirty): suas alterações mais recentes ainda
ficam apenas nos seus logs de transação. Por padrão, todo comando `parse-ese` reproduz em memória os logs ao lado de
um banco de dados sujo, sem alterar nenhum arquivo, e informa o que reproduziu; `--no-log-replay` lê o banco de dados
como ele está. O [`ese-recover`](ese-recover.md) grava uma cópia recuperada. Consulte [Reprodução de logs do ESE](ese-recover.md).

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

Consulte [Trabalhos do BITS](../artifacts/bits.md).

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

Consulte [Banco de dados da autoridade de certificação do AD CS](../artifacts/certlog.md).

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

Um registro por usuário, computador, controlador de domínio, conta de serviço gerenciada, conta de
confiança, grupo e entidade de segurança externa, inclusive os excluídos. Hashes de senha e outros
segredos nunca são lidos. Bancos de dados de instâncias do AD LDS são informados, mas não lidos. Consulte
[Contas do Active Directory](../artifacts/ntds.md).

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

Consulte [SRUM](../artifacts/srum.md).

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

Consulte [Registro de acesso do usuário (UAL)](../artifacts/ual.md).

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

Consulte [Internet Explorer e Edge legado](../artifacts/webcache.md).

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

Consulte [Índice do Windows Search](../artifacts/windows-search.md).
