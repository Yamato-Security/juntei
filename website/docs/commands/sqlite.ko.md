# SQLite 명령어 { #sqlite-commands }

`parse-sqlite`는 SQLite 데이터베이스를 처리합니다. 웹 브라우저는 방문 기록, 다운로드, 쿠키, 양식 입력 항목을
SQLite 데이터베이스에 저장합니다. Chromium 기반 브라우저의 `History`, `Cookies`, `Web Data`와 Firefox의
`places.sqlite`, `cookies.sqlite`, `formhistory.sqlite`가 이에 해당합니다. Windows 11 22H2 이후는 Windows Search
색인도 SQLite 데이터베이스인 `Windows.db`와 `Windows-gather.db`에 저장합니다. Windows는 타임라인
(`ActivitiesCache.db`)과 사용자별 알림(`wpndatabase.db`)도 SQLite에 저장합니다. Juntei는 SQLite 없이 이들을 읽으며,
`-wal` 파일의 최신 변경 사항까지 반영하고, 이들에 기록하는 일은 없습니다. 브라우저, 타임라인, 알림 데이터베이스에서는
삭제된 항목도 복구합니다.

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

Windows 타임라인(`ActivitiesCache.db`): 활동, 업로드 대기 중인 작업 및 복구된 삭제 행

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

[Windows 타임라인](../artifacts/activities-cache.md)을 참조하십시오.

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

[웹 브라우저](../artifacts/browser.md)를 참조하십시오.

## `parse-sqlite notifications` { #parse-sqlite-notifications }

Windows 알림(`wpndatabase.db`): 토스트, 타일, 배지, 원시 알림과 그 텍스트, 알림을 받도록 등록된 앱, 푸시 채널 및 복구된 삭제 알림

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

파일 하나에 모든 알림, 알림을 받도록 등록된 모든 앱(알림이 없는 앱 포함), 모든 푸시 채널이 `RecordType` 열과 함께
들어 있습니다. [Windows 알림](../artifacts/notifications.md)을 참조하십시오.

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

레코드의 필드는 이전 버전의 `Windows.edb`를 읽는
[`parse-ese windows-search`](user-activity.md#parse-ese-windows-search)의 레코드와 같습니다.
[Windows Search 색인](../artifacts/windows-search.md)을 참조하십시오.
