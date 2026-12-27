# SQLite Commands

`parse-sqlite` handles SQLite databases. Web browsers keep their history, downloads, cookies and
form entries in SQLite databases: Chromium-based browsers' `History`, `Cookies` and `Web Data`,
and Firefox's `places.sqlite`, `cookies.sqlite` and `formhistory.sqlite`. Windows 11 22H2 and
later keep the Windows Search index in SQLite databases too: `Windows.db` and `Windows-gather.db`.
Windows also uses SQLite for Windows Timeline (`ActivitiesCache.db`), each user's notifications (`wpndatabase.db`), the Capability Access
Manager (`CapabilityAccessManager.db` and `CapabilityConsentStorage.db`) and the Diagnostic Data
Viewer (`EventTranscript.db`). Juntei reads them without SQLite, with the newest changes of their `-wal`
files, and never writes to them. From browser, Windows Timeline, notification, Capability Access Manager and
diagnostic data databases it also recovers deleted entries.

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

## `parse-sqlite activities-cache`

Windows Timeline (`ActivitiesCache.db`): activities, pending uploads and recovered deleted rows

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

See [Windows Timeline](../artifacts/activities-cache.md).

## `parse-sqlite browser`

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

See [Web Browsers](../artifacts/browser.md).

## `parse-sqlite capability-access`

Capability Access Manager (`CapabilityAccessManager.db`, `CapabilityConsentStorage.db`): uses of
the camera, microphone, location and other capabilities, prompts and privacy settings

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

See [Capability Access Manager](../artifacts/capability-access.md).

## `parse-sqlite event-transcript`

Diagnostic data (`EventTranscript.db`): the events Windows kept for Diagnostic Data Viewer, with
their tags and JSON payloads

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

See [Diagnostic Data](../artifacts/event-transcript.md).

## `parse-sqlite notifications`

Windows notifications (`wpndatabase.db`): toasts, tiles, badges and raw notifications with their
text, the apps registered for notifications, push channels and recovered deleted notifications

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

One file holds every notification, every app registered for notifications (also those without
any) and every push channel, with a `RecordType` column. See
[Windows Notifications](../artifacts/notifications.md).

## `parse-sqlite windows-search`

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

The records have the same fields as those of [`parse-ese windows-search`](user-activity.md#parse-ese-windows-search),
which reads the `Windows.edb` of earlier versions. See
[Windows Search Index](../artifacts/windows-search.md).
