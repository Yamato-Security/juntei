# Команди для SQLite { #sqlite-commands }

`parse-sqlite` обробляє бази даних SQLite. Веб-браузери зберігають історію, завантаження, файли cookie та
записи форм у базах даних SQLite: `History`, `Cookies` і `Web Data` у браузерах на основі Chromium та
`places.sqlite`, `cookies.sqlite` і `formhistory.sqlite` у Firefox. Windows 11 22H2 і новіші також
зберігають індекс Windows Search у базах даних SQLite: `Windows.db` і `Windows-gather.db`. Windows також
використовує SQLite для часової шкали Windows (`ActivitiesCache.db`), сповіщень кожного користувача (`wpndatabase.db`), Capability Access Manager
(`CapabilityAccessManager.db` і `CapabilityConsentStorage.db`) і засобу перегляду діагностичних даних
(`EventTranscript.db`). Juntei читає їх без SQLite, з найновішими змінами з їхніх файлів `-wal`, і
ніколи в них не записує. З баз даних браузерів, часової шкали Windows, сповіщень, Capability Access Manager і
діагностичних даних він також відновлює видалені записи.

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
  notifications      Parse Windows notification databases (wpndatabase.db)
  windows-search     Parse the Windows Search index of Windows 11 22H2 and later (Windows.db)

Options:
  -h, --help  Print help
```

## `parse-sqlite activities-cache` { #parse-sqlite-activities-cache }

Часова шкала Windows (`ActivitiesCache.db`): дії, очікувані вивантаження та відновлені видалені рядки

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

Див. [Часова шкала Windows](../artifacts/activities-cache.md).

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

Див. [Веб-браузери](../artifacts/browser.md).

## `parse-sqlite capability-access` { #parse-sqlite-capability-access }

Capability Access Manager (`CapabilityAccessManager.db`, `CapabilityConsentStorage.db`): використання
камери, мікрофона, розташування та інших можливостей, запити й параметри конфіденційності

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-sqlite capability-access <INPUT> [OPTIONS]

Read which apps and programs used the camera, microphone, location and other capabilities, and
when (CapabilityAccessManager.db of Windows 11), and the privacy settings (CapabilityConsentStorage.db).

Input:
  -d, --directory <DIR>  Directory to search recursively for CapabilityAccessManager.db and CapabilityConsentStorage.db
  -f, --file <FILE>      File path to one of the databases (its -wal file next to it is read too)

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
juntei parse-sqlite capability-access -d CapabilityAccessManager -o capability-access.csv
juntei parse-sqlite capability-access -f CapabilityAccessManager.db -t jsonl | jq 'select(.RecordType == "Usage")'
```

Див. [Capability Access Manager](../artifacts/capability-access.md).

## `parse-sqlite event-transcript` { #parse-sqlite-event-transcript }

Діагностичні дані (`EventTranscript.db`): події, які Windows зберегла для засобу перегляду
діагностичних даних, з їхніми тегами та корисними навантаженнями JSON

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-sqlite event-transcript <INPUT> [OPTIONS]

Read the diagnostic data events Windows kept for Diagnostic Data Viewer (EventTranscript.db),
with their time, name, producer, logging binary, user SID, tags and JSON payload.

Input:
  -d, --directory <DIR>  Directory to search recursively for EventTranscript.db
  -f, --file <FILE>      File path to EventTranscript.db (its -wal file next to it is read too)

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
juntei parse-sqlite event-transcript -d EventTranscript -o event-transcript.csv
juntei parse-sqlite event-transcript -f EventTranscript.db -t jsonl | jq 'select(.Tags // [] | index("Browsing History"))'
```

Див. [Діагностичні дані](../artifacts/event-transcript.md).

## `parse-sqlite notifications` { #parse-sqlite-notifications }

Сповіщення Windows (`wpndatabase.db`): спливаючі сповіщення, плитки, індикатори та необроблені сповіщення з їхнім текстом, програми, зареєстровані для сповіщень, канали push-сповіщень і відновлені видалені сповіщення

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

Один файл зі стовпцем `RecordType` містить усі сповіщення, усі програми, зареєстровані для сповіщень
(також ті, що не мають жодного сповіщення), і всі канали push-сповіщень. Див.
[Сповіщення Windows](../artifacts/notifications.md).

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

Записи мають ті самі поля, що й записи команди
[`parse-ese windows-search`](user-activity.md#parse-ese-windows-search), яка читає `Windows.edb`
попередніх версій. Див. [Індекс Windows Search](../artifacts/windows-search.md).
