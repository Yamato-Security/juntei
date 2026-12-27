# SQLite ညွှန်ကြားချက်များ { #sqlite-commands }

`parse-sqlite` သည် SQLite database များကို ကိုင်တွယ်သည်။ ဝဘ် ဘရောက်ဇာများသည် ၎င်းတို့၏ history၊ download များ၊ cookie များနှင့်
form entry များကို SQLite database များတွင် သိမ်းဆည်းသည်။ ဥပမာ Chromium-based ဘရောက်ဇာများ၏ `History`၊ `Cookies` နှင့်
`Web Data`၊ Firefox ၏ `places.sqlite`၊ `cookies.sqlite` နှင့် `formhistory.sqlite` တို့ ဖြစ်သည်။ Windows 11 22H2 နှင့်
နောက်ပိုင်းတို့သည်လည်း Windows Search အညွှန်းကို SQLite database များဖြစ်သော `Windows.db` နှင့် `Windows-gather.db`
တို့တွင် သိမ်းဆည်းသည်။ Windows သည် Windows အချိန်လိုင်း (`ActivitiesCache.db`)၊ အသုံးပြုသူတစ်ဦးစီ၏ notification များ (`wpndatabase.db`)၊ Capability Access Manager
(`CapabilityAccessManager.db` နှင့် `CapabilityConsentStorage.db`) နှင့် Diagnostic Data Viewer
(`EventTranscript.db`) တို့အတွက်လည်း SQLite ကို အသုံးပြုသည်။ Juntei သည် ၎င်းတို့ကို SQLite မလိုဘဲ ၎င်းတို့၏
`-wal` ဖိုင်များရှိ နောက်ဆုံး ပြောင်းလဲမှုများနှင့်အတူ ဖတ်ပြီး ၎င်းတို့ထဲသို့ ဘယ်တော့မှ မရေးပါ။ ဘရောက်ဇာ၊ Windows
အချိန်လိုင်း၊ notification၊ Capability Access Manager နှင့် diagnostic ဒေတာ database များမှမူ ဖျက်ထားသော entry များကိုလည်း
ပြန်လည်ရယူသည်။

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

Windows အချိန်လိုင်း (`ActivitiesCache.db`): activity များ၊ ဆိုင်းငံ့ထားသော upload များနှင့် ပြန်လည်ရယူထားသော ဖျက်ထားသည့် row များ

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

[Windows အချိန်လိုင်း](../artifacts/activities-cache.md) ကို ကြည့်ပါ။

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

[ဝဘ် ဘရောက်ဇာများ](../artifacts/browser.md) ကို ကြည့်ပါ။

## `parse-sqlite capability-access` { #parse-sqlite-capability-access }

Capability Access Manager (`CapabilityAccessManager.db`, `CapabilityConsentStorage.db`): camera၊ microphone၊
တည်နေရာနှင့် အခြား capability များကို အသုံးပြုမှုများ၊ prompt များနှင့် privacy setting များ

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

[Capability Access Manager](../artifacts/capability-access.md) ကို ကြည့်ပါ။

## `parse-sqlite event-transcript` { #parse-sqlite-event-transcript }

Diagnostic ဒေတာ (`EventTranscript.db`): Diagnostic Data Viewer အတွက် Windows သိမ်းထားသော event များကို ၎င်းတို့၏
tag များနှင့် JSON payload များနှင့်အတူ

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

[Diagnostic ဒေတာ](../artifacts/event-transcript.md) ကို ကြည့်ပါ။

## `parse-sqlite notifications` { #parse-sqlite-notifications }

Windows အသိပေးချက်များ (`wpndatabase.db`): toast၊ tile၊ badge နှင့် raw notification များကို ၎င်းတို့၏ စာသားနှင့်အတူ၊ notification များအတွက် register လုပ်ထားသော app များ၊ push channel များနှင့် ပြန်လည်ရယူထားသော ဖျက်ထားသည့် notification များ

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

ဖိုင်တစ်ခုတည်းတွင် notification တိုင်း၊ notification များအတွက် register လုပ်ထားသော app တိုင်း (notification မရှိသော
app များလည်း အပါအဝင်) နှင့် push channel တိုင်းကို `RecordType` column တစ်ခုဖြင့် ထားသည်။
[Windows အသိပေးချက်များ](../artifacts/notifications.md) ကို ကြည့်ပါ။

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

Record များတွင် Windows ဗားရှင်းဟောင်းများ၏ `Windows.edb` ကို ဖတ်သော [`parse-ese windows-search`](user-activity.md#parse-ese-windows-search)
၏ record များနှင့် တူညီသော field များ ပါသည်။
[Windows Search အညွှန်း](../artifacts/windows-search.md) ကို ကြည့်ပါ။
