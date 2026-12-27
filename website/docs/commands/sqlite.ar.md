# أوامر SQLite { #sqlite-commands }

يتعامل `parse-sqlite` مع قواعد بيانات SQLite. وتحتفظ متصفحات الويب بسجل التصفح والتنزيلات وملفات تعريف
الارتباط (cookies) وإدخالات النماذج في قواعد بيانات SQLite: الملفات `History` و`Cookies` و`Web Data`
في المتصفحات المبنية على Chromium، والملفات `places.sqlite` و`cookies.sqlite` و`formhistory.sqlite`
في Firefox. وتحتفظ Windows 11 22H2 والإصدارات الأحدث بفهرس Windows Search في قواعد بيانات SQLite
أيضًا: `Windows.db` و`Windows-gather.db`. ويستخدم Windows قواعد بيانات SQLite أيضًا للمخطط الزمني
لـ Windows ‏(`ActivitiesCache.db`) وإشعارات كل مستخدم (`wpndatabase.db`) وCapability Access Manager ‏(`CapabilityAccessManager.db`
و`CapabilityConsentStorage.db`) وعارض البيانات التشخيصية (`EventTranscript.db`). ويقرأها Juntei دون SQLite، مع أحدث التغييرات الموجودة في ملفات `-wal`
الخاصة بها، ولا يكتب فيها أبدًا. ومن قواعد بيانات المتصفحات والمخطط الزمني لـ Windows والإشعارات وCapability Access
Manager والبيانات التشخيصية يستعيد أيضًا الإدخالات المحذوفة.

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

المخطط الزمني لـ Windows ‏(`ActivitiesCache.db`): الأنشطة، وعمليات الرفع المعلّقة، والصفوف المحذوفة المستعادة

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

راجع [المخطط الزمني لـ Windows](../artifacts/activities-cache.md).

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

راجع [متصفحات الويب](../artifacts/browser.md).

## `parse-sqlite capability-access` { #parse-sqlite-capability-access }

Capability Access Manager ‏(`CapabilityAccessManager.db`، `CapabilityConsentStorage.db`): استخدامات
الكاميرا والميكروفون والموقع والقدرات الأخرى، والمطالبات وإعدادات الخصوصية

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

راجع [Capability Access Manager](../artifacts/capability-access.md).

## `parse-sqlite event-transcript` { #parse-sqlite-event-transcript }

البيانات التشخيصية ‏(`EventTranscript.db`): الأحداث التي احتفظ بها Windows لعارض البيانات
التشخيصية، مع وسومها وحمولاتها بصيغة JSON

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

راجع [البيانات التشخيصية](../artifacts/event-transcript.md).

## `parse-sqlite notifications` { #parse-sqlite-notifications }

إشعارات Windows ‏(`wpndatabase.db`): الإشعارات المنبثقة والمربعات والشارات والإشعارات الأولية مع نصوصها، والتطبيقات المسجلة لدى منصة الإشعارات، وقنوات الإشعارات الفورية، والإشعارات المحذوفة المستعادة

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

يضم ملف واحد كل إشعار، وكل تطبيق مسجل لدى منصة الإشعارات (حتى التطبيقات التي ليس لها أي إشعار)،
وكل قناة إشعارات فورية، مع عمود `RecordType`. راجع [إشعارات Windows](../artifacts/notifications.md).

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

للسجلات الحقول نفسها التي لسجلات [`parse-ese windows-search`](user-activity.md#parse-ese-windows-search)،
الذي يقرأ `Windows.edb` في الإصدارات السابقة. راجع [فهرس Windows Search](../artifacts/windows-search.md).
