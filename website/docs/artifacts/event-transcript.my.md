# Diagnostic ဒေတာ (EventTranscript.db) { #diagnostic-data-eventtranscriptdb }

## Database တွင် မှတ်တမ်းတင်ထားသည့်အရာ { #what-the-database-records }

Windows သည် diagnostic ဒေတာကို Connected User Experiences and Telemetry ဝန်ဆောင်မှု (`DiagTrack`) မှတစ်ဆင့်
Microsoft သို့ ပေးပို့သည်။ **"Turn on the Diagnostic Data Viewer"** ("Settings > Privacy & security > Diagnostics &
feedback" ရှိ "View diagnostic data" အောက်) ကို ဖွင့်ထားပါက ဝန်ဆောင်မှုသည် event တိုင်း၏ မိတ္တူကို "Diagnostic Data
Viewer" app က ပြသနိုင်ရန် SQLite database တစ်ခုဖြစ်သော `EventTranscript.db` တွင်လည်း သိမ်းထားသည်။ ဤ setting ကို
မူလအားဖြင့် ပိတ်ထားသောကြောင့် ကွန်ပျူတာအများစုတွင် ဤ database မရှိပါ။

Event တစ်ခုစီတွင် အမည် (`Win32kTraceLogging.AppInteractivitySummary` သို့မဟုတ်
`Microsoft.NotepadApp.ProcessLaunchStart` ကဲ့သို့)၊ အချိန်၊ ၎င်းနှင့် သက်ဆိုင်သော အသုံးပြုသူ၏ SID (system အတွက်
ဗလာ)၊ ၎င်းကို မှတ်တမ်းတင်ခဲ့သော binary၊ producer (Windows၊ Microsoft Edge နှင့် အခြား) နှင့် JSON payload တစ်ခု
ပါသည်- `data` တွင် event ၏ ကိုယ်ပိုင် field များ ပါပြီး `ext` တွင် ၎င်းလာရာ device၊ operating system၊ app နှင့်
အသုံးပြုသူ ပါသည်။ Privacy tag များက event များကို အမျိုးအစားခွဲသည်- Browsing History၊ Product and Service Usage၊
Product and Service Performance၊ Software Setup and Inventory၊ Device Connectivity and Configuration နှင့် အခြား။
စုံစမ်းစစ်ဆေးမှုတွင် အသုံးဝင်နိုင်သော event များမှာ-

- `Win32kTraceLogging.AppInteractivitySummary`- foreground ရှိ app တစ်ခုကို ၎င်း၏ `AggregationStartTime`၊ focus
  ရှိနေခဲ့သည့် ကြာချိန်နှင့် keyboard၊ mouse နှင့် အခြား input ၏ စက္ကန့်များဖြင့် app ID နှင့် version အလိုက်
  ဖော်ပြသည်။
- Microsoft Edge ၏ `…HistoryJournal…` event များ (Browsing History tag ပါသည်)- navigate လုပ်ခဲ့သော စာမျက်နှာများကို
  `navigationUrl`၊ စာမျက်နှာ title၊ tab နှင့် referrer တို့ဖြင့် ဖော်ပြသည်။
- App စတင်ဖွင့်မှုများ (`Microsoft.NotepadApp.ProcessLaunchStart` နှင့် အခြား)၊ software install နှင့် update
  event များ၊ device များနှင့် ၎င်းတို့၏ driver များ။

<span class="evidence-strength">အကောင်းဆုံး ကောက်ချက်:</span> telemetry client သည် ဤ event ကို ဤ payload နှင့်အတူ
၎င်း၏ ကိုယ်ပိုင် နာရီအရ event အချိန်တွင် မှတ်တမ်းတင်ခဲ့သည်။ Event တစ်ခုက ဘာကို ပြသည်ဆိုသည်မှာ ၎င်း၏ producer နှင့်
payload ပေါ်တွင် မူတည်သည်- event အများအပြားသည် လုပ်ဆောင်ချက်များ မဟုတ်ဘဲ အချိန်အပိုင်းအခြားအလိုက် အနှစ်ချုပ်များ
သို့မဟုတ် အခြေအနေ အစီရင်ခံချက်များ ဖြစ်သည်။

## တည်နေရာနှင့် စုဆောင်းခြင်း { #location-and-collection }

```text
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db-wal
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db-shm
```

Viewer ကို ဖွင့်ထားစဉ်သာ database ရှိသည်- viewer ကို ပိတ်လိုက်လျှင် database ကို ဖျက်ပစ်သည်။ ဝန်ဆောင်မှုသည် ၎င်းကို
SQLite ၏ write-ahead log (WAL) mode ဖြင့် ဖွင့်ထားသောကြောင့် ၎င်း၏ နောက်ဆုံး event များသည် SQLite က database
ဖိုင်ထဲသို့ ကူးထည့်သည်အထိ `EventTranscript.db-wal` တွင်သာ ရှိသည်။ `-wal` ဖိုင်ကို အမြဲ စုဆောင်းပါ။ `-shm` ဖိုင်သည်
log ၏ index တစ်ခုသာ ဖြစ်ပြီး မလိုအပ်ပါ။ ဖိုင်များကို volume shadow copy မှ သို့မဟုတ် lock ချထားသော ဖိုင်များကို
ဖတ်နိုင်သည့် collector ဖြင့် ကူးယူပါ။ Directory input နှင့် `auto-parse` သည် မည်သည့်အဆင့်တွင်မဆို ရှိသော
`EventTranscript.db` တိုင်းကို ၎င်းဘေးရှိ ဖိုင်များနှင့်အတူ ဖတ်သည်။ Database တစ်ခုတည်းအတွက် `-f` ကို အသုံးပြုပါ။

Setting များသည် registry ထဲတွင် ရှိသည်- `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Diagnostics\DiagTrack\EventTranscriptKey`
(viewer ဖွင့်ထားစဉ် `EnableEventTranscript` 1) နှင့် diagnostic ဒေတာ အဆင့်ကို
`HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\DataCollection` တွင် (optional diagnostic ဒေတာအတွက်
`AllowTelemetry` 3)။ Juntei သည် ၎င်းတို့ကို မဖတ်ပါ။

## စိစစ်သူများ သတိပြုရန် { #analyst-cautions }

- `Time` သည် event ၏ `timestamp` column ဖြစ်ပြီး UTC ဖြင့် FILETIME ဖြစ်သည်။ စမ်းသပ်ခဲ့သော database တိုင်းတွင်
  ၎င်းသည် payload ၏ `time` နှင့် တူညီသော အချိန်အမှတ် ဖြစ်သည်။ သို့သော် ၎င်းသည် telemetry client ၏ နာရီ ဖြစ်ပြီး
  system နာရီနှင့် ကွာနိုင်သည်- ခေတ္တရပ်ပြီး ပြန်ဆက်ခဲ့သော lab VM တစ်ခုပေါ်တွင် event အချိန်တိုင်းသည် system
  နာရီထက် 4 ရက် 10 နာရီ နောက်ကျနေခဲ့သည်။ ပြန်ဆက်တိုင်း Windows က system နာရီကို ရှေ့သို့ တိုးပေးခဲ့သော်လည်း
  telemetry client ၏ နာရီက လိုက်မပြောင်းခဲ့သောကြောင့် ဖြစ်သည်။ အချိန်များကို အားမကိုးမီ event အချို့ကို အခြား
  source များနှင့် နှိုင်းယှဉ်ပါ။ `AppInteractivitySummary` event တစ်ခုက အထောက်အကူ ဖြစ်သည်- ၎င်း၏ အချိန်သည် ၎င်း၏
  aggregation ၏ အဆုံး ဖြစ်သောကြောင့် ၎င်း၏ `AggregationStartTime` နှင့် `AggregationDurationMS` ပေါင်းလဒ်သည် event
  အချိန်နှင့် နီးသင့်ပြီး lab VM ၏ database တွင် ၎င်း၏ `AggregationStartTime` သည် system နာရီမှ လာခဲ့သည်။
- မူလအားဖြင့် database သည် event များကို 1 GB သို့မဟုတ် ရက် 30 အထိ (မည်သည်က အရင်ရောက်သည်ဖြစ်စေ) ထိန်းထားပြီး
  ပိုဟောင်းသော event များကို ဖယ်ရှားသည် (Microsoft ၏ Diagnostic Data Viewer မှတ်တမ်းအရ ဖြစ်ပြီး viewer app က
  ကန့်သတ်ချက်များကို ပြောင်းနိုင်သည်)။ `TelClientSynthetic.EventTranscriptEnabled_0` သည် viewer ကို ဖွင့်ခဲ့သည့်
  အချိန်ကို မှတ်တမ်းတင်သည်- ၎င်းသည် lab VM ပေါ်ရှိ ပထမဆုံး event ဖြစ်ခဲ့သည်။
- System event များအတွက် `UserSID` သည် ဗလာ ဖြစ်သည်။ Well-known SID များကို `User` တွင် အမည်ဖော်ပြသည်။ Local
  သို့မဟုတ် domain account ၏ SID ကိုမူ database တွင် အမည် မပါသောကြောင့် အမည်သို့ resolve မလုပ်ပါ။ Payload ၏
  `ext.user.localId` နှင့် `ext.device.localId` တို့သည် telemetry အတွက် အသုံးပြုသူနှင့် device ၏ identifier များ
  ဖြစ်ပြီး အမည်များ မဟုတ်ပါ။
- `LoggingBinary` သည် event ကို မှတ်တမ်းတင်ခဲ့သော program သို့မဟုတ် DLL ဖြစ်သည် (`svchost.exe` ထဲရှိ service
  အတွက် `svchost_?<dll>?`၊ packaged app အတွက် package full name၊ Windows မသိခဲ့လျှင် `?unknown?`)။ ၎င်းသည် event
  က ဖော်ပြသော program အမြဲ မဟုတ်ပါ- payload ကို ဖတ်ပါ။
- Tag များသည် database ၏ ကိုယ်ပိုင် table များ (`event_tags` နှင့် `tag_descriptions`) မှ လာပြီး database တွင်
  အင်္ဂလိပ်အမည် ရှိပါက အင်္ဂလိပ်လို ဖြစ်သည်။
- Payload ကို JSON object အတိုင်း ထိန်းထားသည်။ JSON object မဟုတ်သော သို့မဟုတ် 1 MiB ထက် ရှည်သော payload ကို
  စာသားအဖြစ် (1 MiB တွင် ဖြတ်၍) ထိန်းထားပြီး `Problems` တွင် ဖော်ပြသည်။
- `-wal` ဖိုင်သည် page ဗားရှင်းဟောင်းများကို ထိန်းသိမ်းထားသည်။ ထိုနေရာ သို့မဟုတ် free space တွင် ကျန်ရှိနေသော
  ဖျက်ထားသည့် event များကို `Status` `Deleted`၊ confidence တစ်ခုနှင့် ၎င်းတို့ကို တွေ့ရှိခဲ့သည့်နေရာတို့ဖြင့်
  ပြန်လည်ရယူသည်။ Table ထဲတွင် ရှိနေဆဲ event များ၏ မိတ္တူများကို မရေးပါ။ အချိန် မပါသော carve လုပ်ထားသော record
  များ (table ၏ ပုံသဏ္ဌာန်မှ ပြန်လည်တည်ဆောက်ထားသည်) ကို ချန်လှပ်ထားပြီး database ၏ problem များတွင် ရေတွက်သည်။

## Juntei ဖြင့် ခွဲခြမ်းစိတ်ဖြာခြင်း { #parse-with-juntei }

```text
Usage: juntei parse-sqlite event-transcript <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for EventTranscript.db
  -f, --file <FILE>      File path to EventTranscript.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite event-transcript -d EventTranscript -o event-transcript.csv
juntei parse-sqlite event-transcript -f EventTranscript.db -t jsonl \
  | jq 'select(.EventName | test("HistoryJournal")) | {Time, url: .Payload.data.navigationUrl}'
```

မူလဖိုင်ပုံစံမှာ CSV ဖြစ်သည်။ `-t csv`၊ `-t json` သို့မဟုတ် `-t jsonl` ပါပြီး `-o` မပါလျှင် record များကို stdout
သို့ ရေးသည်။ ရွေးချယ်စရာနှစ်ခုလုံး မပါလျှင် အနှစ်ချုပ်သာ ပြသည်။ ရှိပြီးသား output ကို ထပ်ရေးရန် `-C` ထည့်ပါ။ `-C`
ပါသော်လည်း output ကို database သို့မဟုတ် ၎င်း၏ `-wal` သို့မဟုတ် `-shm` ဖိုင်ပေါ်သို့ ဘယ်တော့မှ ထပ်မရေးပါ။

Juntei သည် database ကို SQLite မလိုဘဲ၊ ပြောင်းလဲခြင်းမရှိဘဲ ဖတ်ပြီး SQLite လုပ်သကဲ့သို့ ၎င်း၏ `-wal` ဖိုင်ရှိ
commit လုပ်ပြီးသော frame များကို အသုံးချသည်။ ၎င်းသည် `events_persisted` ၏ row တစ်ခုလျှင် record တစ်ခုစီကို ၎င်း၏
producer၊ provider group၊ tag များနှင့် category များကို ၎င်းတို့၏ table များမှ ယူ၍ ရေးပြီး ထို့နောက်
ပြန်လည်ရယူထားသော ဖျက်ထားသည့် event များကို ရေးသည်။ Column များကို အမည်ဖြင့် ရှာဖွေသောကြောင့် `user_version` 11
(`producer_id_text`) နှင့် 12 (`producer_id_name`) ၏ producer အမည်များကို နှစ်မျိုးလုံး ဖတ်နိုင်ပြီး lookup table
များ မပါသော database သည် ၎င်း၏ ID များကို ထိန်းထားသည်။ Database တစ်ခုမှ event 5,000,000 အထိ ဖတ်သည်။

Summary သည် database များ (နှင့် `-wal` ဖိုင် အသုံးချခဲ့သော database အရေအတွက်)၊ event များ၊ event အမည်များ၊
producer အလိုက် event များ၊ user SID များ၊ event အချိန်များ၏ အပိုင်းအခြား၊ အချိန် မပါသော event များ၊
ပြန်လည်ရယူခဲ့သော ဖျက်ထားသည့် event များ၊ commit မလုပ်ထားသော သို့မဟုတ် မမှန်ကန်သော log frame များမှ row များနှင့်
problem များကို ရေတွက်သည်။ `-wal` ဖိုင် ပျောက်နေသော၊ ဖတ်မရသော သို့မဟုတ် ပျက်စီးနေသော database ကို ဖော်ပြပြီး
ဖတ်နိုင်သလောက် ဖတ်သည်။ ဤ database မဟုတ်သော `EventTranscript.db` ဟု အမည်ပေးထားသည့် ဖိုင်ကို ဖော်ပြပြီး ကျော်သွားသည်။
အခြား database များကို ဆက်လက် ဖတ်သည်။

## ထုတ်ယူမှု field များ { #output-fields }

| Field | အဓိပ္ပာယ်ဖော်ပုံ |
|---|---|
| `SourceFile` | ဖတ်ခဲ့သော database၊ input directory မှ relative path သို့မဟုတ် `-f` ဖြင့်ဆိုလျှင် ၎င်း၏ အမည်။ |
| `Status` | `Live` သည် လက်ရှိရှိသော အတန်းများဖြစ်ပြီး `Deleted` သည် ဖျက်ပြီး ပြန်လည်ရယူထားသော အတန်းများဖြစ်သည်။ `Uncommitted` သည် commit မလုပ်ထားသော transaction မှ၊ `InvalidWAL` သည် မမှန်ကန်သော log frame မှ လာသည်။ နောက်ဆုံးနှစ်မျိုးကို ထုတ်ပေးသော်လည်း ဖျက်ထားသော အတန်းအရေအတွက်နှင့် `super-timeline` တွင် မထည့်ပါ။ |
| `Time` | Telemetry client ၏ နာရီအရ `timestamp` မှ event ၏ အချိန် (UTC)။ |
| `EventName`, `EventNameHash` | `full_event_name` (provider ၏ အမည်နှင့် event ၏ အမည်) နှင့် tag table များက အသုံးပြုသော ၎င်း၏ hash။ |
| `Producer`, `ProducerID` | `producers` မှ producer ၏ အမည် (Windows၊ Microsoft Edge နှင့် အခြား) နှင့် ၎င်း၏ ID။ |
| `ProviderGroupGUID`, `ProviderGroupID` | `provider_groups` မှ provider group ၏ GUID နှင့် ၎င်း၏ ID။ |
| `LoggingBinary`, `FriendlyLoggingBinary` | Event ကို မှတ်တမ်းတင်ခဲ့သော binary နှင့် ၎င်း၏ friendly name၊ row အချို့၏ အဆုံးတွင် ပါသော NUL စာလုံးများကို ဖယ်ထားသည်။ |
| `UserSID`, `User`, `UserSource` | သိမ်းဆည်းထားသည့်အတိုင်း event နှင့် သက်ဆိုင်သော SID။ `User` သည် well-known SID များကိုသာ အမည်ဖော်ပြသည် (`UserSource` `WellKnownSID`)။ အခြား SID အတွက် ဗလာ။ |
| `Tags` | `event_tags` နှင့် `tag_descriptions` မှ event ၏ privacy tag များ (CSV တွင် ၎င်းတို့ကြား၌ `, `)။ ဖော်ပြချက် မရှိသော tag သည် ၎င်း၏ နံပါတ်ကို ထိန်းထားသည်။ |
| `Categories` | Database တွင် ရှိပါက `event_categories` နှင့် `categories` မှ event ၏ category များ။ |
| `EventKeywords`, `IsCore`, `CompressedPayloadSize` | သိမ်းဆည်းထားသည့်အတိုင်း- event ၏ keyword bit များ၊ core event ဟုတ်မဟုတ်နှင့် ပေးပို့ချိန်က payload ၏ compress လုပ်ထားသော အရွယ်အစား။ |
| `Payload` | JSON payload- CSV တွင် compact JSON စာသား၊ JSON နှင့် JSONL တွင် object ကိုယ်တိုင်။ JSON object မဟုတ်ပါက သို့မဟုတ် ရှည်လွန်းပါက စာသား (`Problems` ကို ကြည့်ပါ)။ |
| `RowID` | Event ၏ row ID။ |
| `OtherColumns` | အဓိပ္ပာယ်ဖော်ခြင်း မပြုထားဘဲ value ရှိသော row ၏ column များ (`extra1` မှ `extra3`)။ |
| `Confidence`, `RecoveredFrom`, `LostColumns` | ပြန်လည်ရယူထားသော row အတွက်- ၎င်း၏ table နှင့် ကိုက်ညီမှု မည်မျှ သေချာသည်၊ ၎င်း၏ record ကို တွေ့ရှိခဲ့သည့်နေရာ (page၊ offset၊ free space သို့မဟုတ် `-wal` frame ဟောင်း) နှင့် value များ ပျောက်ဆုံးသွားသော column များ။ |
| `Problems` | အချိန်မဟုတ်သော အချိန်များ၊ ၎င်းတို့၏ table ထဲတွင် မရှိသော ID များ၊ JSON object မဟုတ်သော သို့မဟုတ် ဖြတ်ထားသော payload များနှင့် ပျက်စီးမှု။ ဖုံးကွယ်မထားပါနှင့်။ |

0 ဖြစ်သော အချိန်သည် field ဗလာ ဖြစ်စေသည်။ 1980 နောက်ပိုင်း FILETIME မဟုတ်သော အချိန်ကို ၎င်း၏ field မှ ချန်လှပ်ထားပြီး
`Problems` တွင် ဖော်ပြသည်။ JSON နှင့် JSONL တွင် type ပါသော value များဖြင့် တူညီသော field များ တူညီသော
အစီအစဉ်အတိုင်း ပါဝင်သည်- နံပါတ်များသည် နံပါတ်အဖြစ် ကျန်ပြီး ပျောက်နေသော value များသည် `null` ဖြစ်သည်။ `Tags`၊
`Categories` နှင့် `LostColumns` တို့သည် list များ ဖြစ်ပြီး `Payload` နှင့် `OtherColumns` တို့သည် object များ
ဖြစ်သည်။ `auto-parse -Z` သည် `Time` ကို ပြောင်းလဲပြီး payload ကို သိမ်းဆည်းထားသည့်အတိုင်း ထားသည်။

## Timeline အပြုအမူ { #timeline-behavior }

`auto-parse` သည် record များကို `SystemInformation/EventTranscript.csv` (သို့မဟုတ် `.json`/`.jsonl`) အဖြစ်
သိမ်းဆည်းပြီး ပေါင်းစပ်ထားသော `-j` timeline ထဲသို့ ထည့်သည်။ `super-timeline` သည် အချိန် ပါသော event တစ်ခုလျှင်
timeline event တစ်ခုစီ ဖန်တီးသည်-

| Field | Event |
|---|---|
| `Time` | `Diagnostic data event (<event name>)` |

၎င်းသည် `recorded_activity` ဖြစ်သည်။ Event ၏ path သည် logging binary ဖြစ်ပြီး ၎င်း၏ user သည် well-known အမည်
ဖြစ်ကာ ၎င်းမရှိပါက SID ဖြစ်သည်။ Payload သည် parse လုပ်ထားသော output ထဲတွင်သာ ကျန်ရှိသည်။ အချိန် မပါသော event
သည် parse လုပ်ထားသော output ထဲတွင် ကျန်ရှိပြီး အချိန်မပါသော record အဖြစ် ရေတွက်သည်။

## စုံစမ်းစစ်ဆေးမှု ဗျူဟာ { #investigation-strategy }

1. နာရီကို ဦးစွာ စစ်ဆေးပါ- ပထမဆုံးနှင့် နောက်ဆုံး event အချိန်များကို စုဆောင်းချိန်နှင့်လည်းကောင်း၊
   `AppInteractivitySummary` event တစ်ခု၏ `AggregationStartTime` ကို ၎င်း၏ event အချိန်နှင့်လည်းကောင်း နှိုင်းယှဉ်ပါ။
2. `Tags` ကို Browsing History ဖြင့် filter လုပ်ပြီး Edge က navigate လုပ်ခဲ့သော စာမျက်နှာများအတွက်
   `Payload.data.navigationUrl` ကို ဖတ်ပါ။
3. Foreground တွင် ရှိခဲ့သော app များ၊ ကြာချိန်နှင့် input ပမာဏအတွက် `AppInteractivitySummary` event များကို
   ဖတ်ပြီး စတင်ခဲ့သော program များအတွက် app စတင်ဖွင့်မှု event များကို ဖတ်ပါ။
4. Install၊ update သို့မဟုတ် ဖယ်ရှားခဲ့သော software အတွက် `Tags` Software Setup and Inventory ကို ကြည့်ပါ။
5. [ဝဘ် ဘရောက်ဇာများ](browser.md)၊ [Windows အချိန်လိုင်း](activities-cache.md)၊ [SRUM](srum.md)၊
   [Prefetch](prefetch.md) နှင့် event log များဖြင့် အတည်ပြုပါ။

## စမ်းသပ်ထားသော ဗားရှင်းများ { #tested-versions }

- Plaso ၏ အများသုံး database- Windows 10 build 19041၊ `user_version` 11၊ Windows နှင့် Microsoft Edge ၏ event
  2,526 ခု။ Value များသည် plaso ၏ test နှင့် ကိုက်ညီသည်။
- Lab VM ၏ database- Windows 11 build 26300၊ `user_version` 12၊ ၎င်း၏ `-wal` ဖိုင်နှင့်အတူ။ ၎င်း၏ event ခြောက်ခုကို
  identifier များ အစားထိုးပြီး test များတွင် ထည့်ထားသည်။
- Synthetic database များ- ဘာသာစကား နှစ်မျိုးဖြင့် tag များ၊ category များ၊ မည်သည့်နေရာကိုမျှ မညွှန်ပြသော producer
  နှင့် provider group များ၊ JSON မဟုတ်သော သို့မဟုတ် ရှည်လွန်းသော payload များ၊ ပျောက်နေသော အချိန်များ၊ ဖျက်ထားသော
  နှင့် commit မလုပ်ထားသော event များ၊ lookup table များ မပါသော events table နှင့် ပျက်စီးနေသော၊ ပျောက်နေသော နှင့်
  အခြားအမျိုးအစား ဖိုင်များ။

ရလဒ်များကို Python ၏ `sqlite3` module ၏ သီးခြားလွတ်လပ်သော ဖတ်ရှုမှုနှင့် နှိုင်းယှဉ်ခဲ့သည်။
[Parser မှန်ကန်မှု စစ်ဆေးခြင်း](../resources/validation.md#diagnostic-data) ကို ကြည့်ပါ။

## နောက်ထပ် အသေးစိတ်များ { #further-details }

- [Microsoft — Diagnostic Data Viewer overview](https://learn.microsoft.com/en-us/windows/privacy/diagnostic-data-viewer-overview)
- [SQLite — Write-Ahead Logging](https://www.sqlite.org/wal.html)
- [Plaso — EventTranscript parser](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_eventtranscript.py)
