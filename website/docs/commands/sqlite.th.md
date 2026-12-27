# คำสั่ง SQLite { #sqlite-commands }

`parse-sqlite` จัดการฐานข้อมูล SQLite เว็บเบราว์เซอร์เก็บประวัติ การดาวน์โหลด คุกกี้ และรายการฟอร์มไว้ใน
ฐานข้อมูล SQLite ได้แก่ `History`, `Cookies` และ `Web Data` ของเบราว์เซอร์ที่ใช้ Chromium เป็นพื้นฐาน
และ `places.sqlite`, `cookies.sqlite` และ `formhistory.sqlite` ของ Firefox ส่วน Windows 11 22H2 ขึ้นไปก็เก็บ
ดัชนี Windows Search ไว้ในฐานข้อมูล SQLite เช่นกัน ได้แก่ `Windows.db` และ `Windows-gather.db`
นอกจากนี้ Windows ยังใช้ SQLite กับไทม์ไลน์ของ Windows (`ActivitiesCache.db`) การแจ้งเตือนของผู้ใช้แต่ละคน (`wpndatabase.db`) Capability Access Manager
(`CapabilityAccessManager.db` และ `CapabilityConsentStorage.db`) และ Diagnostic Data Viewer
(`EventTranscript.db`) ด้วย Juntei อ่านฐานข้อมูลเหล่านี้
โดยไม่พึ่งไลบรารี SQLite พร้อมการเปลี่ยนแปลงล่าสุดจากไฟล์ `-wal` ของแต่ละฐานข้อมูล และไม่เขียนลงในฐานข้อมูลเหล่านี้เลย
สำหรับฐานข้อมูลของเบราว์เซอร์ ไทม์ไลน์ของ Windows, การแจ้งเตือน, Capability Access Manager และข้อมูลการวินิจฉัย
Juntei ยังกู้คืนรายการที่ถูกลบด้วย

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

ไทม์ไลน์ของ Windows (`ActivitiesCache.db`): กิจกรรม การอัปโหลดที่รอดำเนินการ และแถวที่ถูกลบซึ่งกู้คืนได้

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

ดู [ไทม์ไลน์ของ Windows](../artifacts/activities-cache.md)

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

ดู [เว็บเบราว์เซอร์](../artifacts/browser.md)

## `parse-sqlite capability-access` { #parse-sqlite-capability-access }

Capability Access Manager (`CapabilityAccessManager.db`, `CapabilityConsentStorage.db`): การใช้กล้อง
ไมโครโฟน ตำแหน่งที่ตั้ง และความสามารถอื่น ๆ คำขอสิทธิ์ และการตั้งค่าความเป็นส่วนตัว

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

ดู [Capability Access Manager](../artifacts/capability-access.md)

## `parse-sqlite event-transcript` { #parse-sqlite-event-transcript }

ข้อมูลการวินิจฉัย (`EventTranscript.db`): เหตุการณ์ที่ Windows เก็บไว้ให้ Diagnostic Data Viewer
พร้อมแท็กและเพย์โหลด JSON ของแต่ละเหตุการณ์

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

ดู [ข้อมูลการวินิจฉัย](../artifacts/event-transcript.md)

## `parse-sqlite notifications` { #parse-sqlite-notifications }

การแจ้งเตือนของ Windows (`wpndatabase.db`): การแจ้งเตือนแบบโทสต์ ไทล์ แบดจ์ และ raw พร้อมข้อความ
แอปที่ลงทะเบียนรับการแจ้งเตือน ช่องทางพุช และการแจ้งเตือนที่ถูกลบซึ่งกู้คืนได้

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

ไฟล์เดียวเก็บการแจ้งเตือนทุกรายการ แอปทุกแอปที่ลงทะเบียนรับการแจ้งเตือน (รวมถึงแอปที่ไม่มีการแจ้งเตือนเลย)
และช่องทางพุชทุกช่องทาง โดยมีคอลัมน์ `RecordType` ดู
[การแจ้งเตือนของ Windows](../artifacts/notifications.md)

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

ระเบียนมีฟิลด์เดียวกับระเบียนของ [`parse-ese windows-search`](user-activity.md#parse-ese-windows-search)
ซึ่งอ่าน `Windows.edb` ของเวอร์ชันก่อนหน้า ดู
[ดัชนี Windows Search](../artifacts/windows-search.md)
