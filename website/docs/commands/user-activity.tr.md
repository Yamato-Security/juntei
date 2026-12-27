# ESE Komutları { #ese-commands }

`parse-ese`, Extensible Storage Engine veritabanlarını okur.

- SRUM, kaynak kullanımını `SRUDB.dat` dosyasına kaydeder. İsteğe bağlı SOFTWARE kovanı hesap ve Wi-Fi ağ adlarını sağlar.
- Windows Server, kullanıcı erişim günlüklerini `Current.mdb`, `{GUID}.mdb` ve `SystemIdentity.mdb` dosyalarında tutar.
- Internet Explorer ve eski Edge, geçmişi, indirmeleri, tanımlama bilgilerini ve önbellek girdilerini `WebCacheV01.dat` dosyasına kaydeder.
- Windows Search, Windows 11 21H2 dahil olmak üzere bu sürüme kadar `Windows.edb` dosyasını kullandı. 22H2 ve sonraki sürümlerin SQLite dizinleri için [`parse-sqlite windows-search`](sqlite.md#parse-sqlite-windows-search) komutunu kullanın.
- Windows 10 ve sonraki sürümlerde Arka Plan Akıllı Aktarım Hizmeti (BITS) iş kuyruğunu `qmgr.db` dosyasında tutar.
- Etki alanı denetleyicileri Active Directory hesaplarını ve gruplarını `ntds.dit` dosyasında depolar.
- Active Directory Sertifika Hizmetleri sertifika yetkilisi genellikle `<CA name>.edb` dosyasını `Windows\System32\CertLog` klasöründe tutar.

Çalışan bir sistemden kopyalanan veritabanının son değişiklikleri henüz yalnızca işlem günlüklerinde olabilir. Her `parse-ese` komutu varsayılan olarak günlükleri bellekte yeniden yürütmeyi dener. Bu mümkün değilse Juntei nedenini bildirir ve veritabanını toplandığı haliyle okur. Kaynak dosyalar değişmez. Yeniden yürütmeyi atlamak için `--no-log-replay`, kurtarılmış bir kopya yazmak için [`ese-recover`](ese-recover.md) kullanın. Bkz. [ESE Günlüklerinin Yeniden Oynatılması](ese-recover.md).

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

Bkz. [BITS İşleri](../artifacts/bits.md).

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

Bkz. [AD CS Sertifika Yetkilisi Veritabanı](../artifacts/certlog.md).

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

Silinmiş olanlar dahil her kullanıcı, bilgisayar, etki alanı denetleyicisi, yönetilen hizmet hesabı,
güven hesabı, grup ve yabancı güvenlik sorumlusu için bir kayıt yazılır. Parola karmaları ve diğer
sırlar hiçbir zaman okunmaz. AD LDS örneklerinin veritabanları bildirilir, ancak okunmaz. Bkz.
[Active Directory Hesapları](../artifacts/ntds.md).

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

Bkz. [SRUM](../artifacts/srum.md).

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

Bkz. [Kullanıcı Erişim Günlüğü (UAL)](../artifacts/ual.md).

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

Bkz. [Internet Explorer ve Eski Edge](../artifacts/webcache.md).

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

Bkz. [Windows Search Dizini](../artifacts/windows-search.md).
