# SQLite Komutları { #sqlite-commands }

`parse-sqlite`, SQLite veritabanlarını işler. Web tarayıcıları geçmişlerini, indirmelerini, çerezlerini ve
form girdilerini SQLite veritabanlarında saklar: Chromium tabanlı tarayıcıların `History`, `Cookies` ve
`Web Data` dosyaları ile Firefox'un `places.sqlite`, `cookies.sqlite` ve `formhistory.sqlite` dosyaları.
Windows 11 22H2 ve sonrası Windows Search dizinini de SQLite veritabanlarında tutar: `Windows.db` ve
`Windows-gather.db`. Juntei bunları SQLite kullanmadan, `-wal` dosyalarındaki en yeni değişikliklerle
birlikte okur ve onlara hiçbir zaman yazmaz. Tarayıcı veritabanlarından ayrıca silinmiş girdileri de
kurtarır.

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-sqlite <COMMAND> [OPTIONS]

Commands:
  activities-cache   Parse Windows Timeline databases (ActivitiesCache.db)
  browser            Parse browser history, downloads, cookies and form history
  capability-access  Parse the Capability Access Manager databases (camera, microphone and location use)
  event-transcript   Parse the diagnostic data that Diagnostic Data Viewer shows (EventTranscript.db)
  help               Print this message or the help of the given subcommand(s)
  windows-search     Parse the Windows Search index of Windows 11 22H2 and later (Windows.db)

Options:
  -h, --help  Print help
```

## `parse-sqlite activities-cache` { #parse-sqlite-activities-cache }

Windows Zaman Çizelgesi (`ActivitiesCache.db`): etkinlikler, bekleyen yüklemeler ve kurtarılan silinmiş satırlar

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-sqlite activities-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows Timeline databases (ActivitiesCache.db)
  -f, --file <FILE>      File path to one ActivitiesCache.db (its -wal file next to it is read too)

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
juntei parse-sqlite activities-cache -d Users -o timeline-activities.csv
juntei parse-sqlite activities-cache -f ActivitiesCache.db -t jsonl | jq 'select(.ActivityTypeName == "Open")'
```

Bkz. [Windows Zaman Çizelgesi](../artifacts/activities-cache.md).

## `parse-sqlite browser` { #parse-sqlite-browser }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-sqlite browser <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for browser databases (History, Cookies, Web Data, places.sqlite, cookies.sqlite, formhistory.sqlite, ...)
  -f, --file <FILE>      File path to one browser database (its -wal file next to it is read too)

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
juntei parse-sqlite browser -d Users -o browser-csv
juntei parse-sqlite browser -f places.sqlite -t jsonl | jq 'select(.Status == "Deleted")'
```

Bkz. [Web Tarayıcıları](../artifacts/browser.md).

## `parse-sqlite windows-search` { #parse-sqlite-windows-search }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-sqlite windows-search <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows Search indexes (Windows.db with Windows-gather.db in the same folder; Windows.edb is named for parse-ese windows-search)
  -f, --file <FILE>      File path to one Windows.db or Windows-gather.db (the other one and each one's -wal file next to it are read too)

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
juntei parse-sqlite windows-search -f Windows.db -o windows-search.csv
juntei parse-sqlite windows-search -d evidence/ -t jsonl \
  | jq 'select(.Store == "file") | {ItemPath, DateModified, GatherTime, FileOwner}'
```

Kayıtlar, önceki sürümlerin `Windows.edb` dosyasını okuyan
[`parse-ese windows-search`](user-activity.md#parse-ese-windows-search) komutunun kayıtlarıyla aynı
alanlara sahiptir. Bkz. [Windows Search Dizini](../artifacts/windows-search.md).
