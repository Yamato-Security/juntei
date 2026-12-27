# Perintah SQLite { #sqlite-commands }

`parse-sqlite` menangani database SQLite. Browser web menyimpan riwayat, unduhan, cookie, dan entri formulirnya
dalam database SQLite: `History`, `Cookies`, dan `Web Data` milik browser berbasis Chromium, serta
`places.sqlite`, `cookies.sqlite`, dan `formhistory.sqlite` milik Firefox. Windows 11 22H2 dan yang lebih baru
juga menyimpan indeks Windows Search dalam database SQLite: `Windows.db` dan `Windows-gather.db`. Windows
juga menyimpan Timeline-nya (`ActivitiesCache.db`) dan notifikasi setiap pengguna (`wpndatabase.db`) dalam
SQLite. Juntei membacanya tanpa SQLite, beserta perubahan terbaru dari berkas `-wal`-nya, dan tidak pernah
menulis ke dalamnya. Dari database browser, Timeline, dan notifikasi, Juntei juga memulihkan entri yang
terhapus.

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-sqlite <COMMAND> [OPTIONS]

Commands:
  activities-cache  Parse Windows Timeline databases (ActivitiesCache.db)
  browser           Parse browser history, downloads, cookies and form history
  help              Print this message or the help of the given subcommand(s)
  notifications     Parse Windows notification databases (wpndatabase.db)
  windows-search    Parse the Windows Search index of Windows 11 22H2 and later (Windows.db)

Options:
  -h, --help  Print help
```

## `parse-sqlite activities-cache` { #parse-sqlite-activities-cache }

Linimasa Windows (`ActivitiesCache.db`): aktivitas, unggahan tertunda, dan baris terhapus yang dipulihkan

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

Lihat [Linimasa Windows](../artifacts/activities-cache.md).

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

Lihat [Browser web](../artifacts/browser.md).

## `parse-sqlite notifications` { #parse-sqlite-notifications }

Notifikasi Windows (`wpndatabase.db`): toast, tile, badge, dan notifikasi raw beserta teksnya, aplikasi yang
terdaftar untuk notifikasi, channel push, dan notifikasi terhapus yang dipulihkan

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-sqlite notifications <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows notification databases (wpndatabase.db)
  -f, --file <FILE>      File path to one wpndatabase.db (its -wal file next to it is read too)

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
juntei parse-sqlite notifications -d Users -o notifications.csv
juntei parse-sqlite notifications -f wpndatabase.db -t jsonl \
  | jq 'select(.RecordType == "Notification") | {ArrivalTime, AppID, Title, Body}'
```

Satu berkas memuat setiap notifikasi, setiap aplikasi yang terdaftar untuk notifikasi (termasuk yang tidak
memiliki notifikasi), dan setiap channel push, dengan kolom `RecordType`. Lihat
[Notifikasi Windows](../artifacts/notifications.md).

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

Catatan yang dihasilkan memiliki field yang sama dengan catatan dari [`parse-ese windows-search`](user-activity.md#parse-ese-windows-search),
yang membaca `Windows.edb` pada versi-versi sebelumnya. Lihat
[Indeks Windows Search](../artifacts/windows-search.md).
