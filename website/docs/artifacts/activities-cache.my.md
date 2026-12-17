# Windows အချိန်လိုင်း (ActivitiesCache.db) { #windows-timeline-activitiescachedb }

## Database တွင် မှတ်တမ်းတင်ထားသည့်အရာ { #what-the-database-records }

Windows 10 ဗားရှင်း 1803 သည် Task View တွင် ဖွင့်ထားသော window များ၏ အောက်၌ ပြသခဲ့သည့် activity history ဖြစ်သော
Timeline ကို ထည့်သွင်းခဲ့သည်။ Connected Devices Platform user service (`CDPUserSvc`) သည် "activity" များကို SQLite
database တစ်ခုဖြစ်သော `ActivitiesCache.db` တွင် မှတ်တမ်းတင်သည်။ ကွန်ပျူတာသို့ sign in ဝင်သော account တစ်ခုလျှင်
database တစ်ခုစီ ရှိသည်-

- ဖွင့်ခဲ့သော application၊ ဖိုင် သို့မဟုတ် ဝဘ်စာမျက်နှာ (`ActivityType` 5၊ `Open`)- application က ဖော်ပြပါက
  စာရွက်စာတမ်း၏ path နှင့် content URI တို့နှင့်အတူ၊
- foreground တွင် အသုံးပြုနေသော application (`ActivityType` 6၊ `AppInUse`)- ၎င်း၏ စတင်ချိန်၊ ပြီးဆုံးချိန်နှင့်
  အသုံးပြုသူက ၎င်းတွင် active ဖြစ်နေခဲ့သည့် စက္ကန့်အရေအတွက်တို့နှင့်အတူ၊
- copy သို့မဟုတ် paste တစ်ခု (`ActivityType` 16၊ `CopyPaste`)၊ cloud clipboard ကို အသုံးပြုထားပါက copy လုပ်ခဲ့သော
  စာသားကိုယ်တိုင် (`ActivityType` 10၊ `Clipboard`)၊
- ထိုနေရာတွင် သိမ်းထားသော Windows setting များ (`ActivityType` 11၊ `Settings`)၊ ဥပမာ night light၊ pen နှင့် Quick
  Settings တို့ကို binary payload အဖြစ်။

`Activity` table တွင် activity များ ပါဝင်သည်။ `ActivityOperation` တွင် account ၏ cloud သို့ upload လုပ်ရန် queue ထဲ
ထည့်ထားသော ပြောင်းလဲမှုများ ပါဝင်သည်- queue ထဲရှိ insert၊ update သို့မဟုတ် deletion တစ်ခုလျှင် row တစ်ခု။
`Activity_PackageId` သည် activity တစ်ခုစီကို ရှာဖွေနိုင်သည့် application အမည်များကို စာရင်းပြုစုထားသည်။

"Send my activity history to Microsoft" ကို ဖွင့်ထားပါက activity များကို upload လုပ်ခဲ့ပြီး account ၏ အခြား device
များမှ activity များသည် ဤ database ထဲသို့ ဆင်းလာခဲ့သည်။ Microsoft သည် Microsoft account များအတွက် activity အသစ်များ
upload လုပ်ခြင်းကို 2021 ခုနှစ် ဇူလိုင်လတွင် ရပ်တန့်ခဲ့သည်။ အလုပ်နှင့် ကျောင်း account များကမူ ဆက်လက် synchronize
လုပ်ခဲ့သည်။ Windows 11 တွင် Timeline view မရှိဘဲ ၎င်း၏ 2024 ခုနှစ် ဇန်နဝါရီလ update (KB5034204) က Windows 11 22H2
နှင့် 23H2 မှ activity history ပေးပို့ရန် option ကို ဖယ်ရှားခဲ့သည်။ Windows 11 သည် database ကို ဆက်လက် ရေးသားနေဆဲ
ဖြစ်သော်လည်း record များ ပိုနည်းပြီး သက်တမ်း ပိုတိုသည်။

<span class="evidence-strength">အကောင်းဆုံး ကောက်ချက်:</span> account ၏ activity history သည် မှတ်တမ်းတင်ထားသော
application၊ စာရွက်စာတမ်းနှင့် အချိန်များဖြင့် activity ကို မှတ်တမ်းတင်ခဲ့သည်။ တူညီသော account ၏ အခြား device
တစ်ခုမှ synchronize လုပ်ထားသော activity သည်လည်း database ထဲတွင် ရှိသည်- ၎င်း ရှိနေခြင်းတစ်ခုတည်းဖြင့် database လာရာ
ကွန်ပျူတာပေါ်တွင် တစ်စုံတစ်ရာ run ခဲ့ကြောင်း မပြပါ။

## တည်နေရာနှင့် စုဆောင်းခြင်း { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db-wal
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db-shm
```

Account ဖိုင်တွဲ၏ အမည်သည် account ကို ဖော်ပြသည်- local account အတွက် `L.<name>`၊ အလုပ် သို့မဟုတ် ကျောင်း (Microsoft
Entra ID) account အတွက် `AAD.<identifier>` နှင့် Microsoft account အတွက် identifier တစ်ခု။ Profile တစ်ခုတွင်
account ဖိုင်တွဲ အများအပြား ရှိနိုင်သည်။

Database သည် SQLite ၏ write-ahead log (WAL) mode ဖြင့် ရှိပြီး အသုံးပြုသူ sign in ဝင်ထားစဉ် ဝန်ဆောင်မှုက ၎င်းကို
ဖွင့်ထားသည်။ ၎င်း၏ နောက်ဆုံး ပြောင်းလဲမှုများသည် SQLite က database ဖိုင်ထဲသို့ ကူးထည့်သည်အထိ
`ActivitiesCache.db-wal` တွင်သာ ရှိသည်။ Windows 11 တွင် database ဖိုင်ကိုယ်တိုင်သည် ဗလာ page တစ်ခုတည်း ဖြစ်နေပြီး
table တိုင်းသည် `-wal` ဖိုင်ထဲတွင် ရှိနိုင်သည်။ Database ဘေးရှိ `-wal` ဖိုင်ကို အမြဲ စုဆောင်းပါ။ `-shm` ဖိုင်သည်
log ၏ index တစ်ခုသာ ဖြစ်ပြီး log ကို ဖတ်ရန် မလိုအပ်ပါ။ Directory input နှင့် `auto-parse` သည် မည်သည့်အဆင့်တွင်မဆို
ရှိသော `ActivitiesCache.db` တိုင်းကို ၎င်းဘေးရှိ ဖိုင်များနှင့်အတူ ဖတ်သည်။ Database တစ်ခုတည်းအတွက် `-f` ကို
အသုံးပြုပါ။

## စိစစ်သူများ သတိပြုရန် { #analyst-cautions }

- Synchronize လုပ်ထားသော activity သည် account ၏ အခြား device တစ်ခုမှ လာနိုင်သည်။ `PlatformDeviceID` သည် activity
  ကို မှတ်တမ်းတင်ခဲ့သော device ကို ခွဲခြားဖော်ပြသည်- synchronize တစ်ခါမျှ မလုပ်ခဲ့သော ကွန်ပျူတာပေါ်တွင် activity
  တိုင်းတွင် တူညီသော value ပါသည်။ `CreatedInCloud` အချိန် သတ်မှတ်ထားခြင်းသည် record က account ၏ cloud ကို
  ဖြတ်သန်းခဲ့ကြောင်း ဆိုလိုသည်။ `IsLocalOnly` 1 သည် ဤ device ပေါ်တွင် ထားရှိပြီး upload တစ်ခါမျှ မလုပ်ခဲ့သော
  activity ကို အမှတ်အသားပြုသည်။
- `Open` activity တစ်ခု၏ `StartTime` သည် application က activity ကို ဖော်ပြခဲ့သည့်အချိန် ဖြစ်ပြီး များသောအားဖြင့်
  ဖိုင် သို့မဟုတ် စာမျက်နှာကို ဖွင့်ခဲ့သည့်အချိန် ဖြစ်သည်။ `AppInUse` activity တစ်ခု၏ `EndTime` သည် ခဏတာ
  ရပ်နားမှုများ ပါဝင်နိုင်သော foreground ကာလတစ်ခုကို ပိတ်သည် (payload ၏ `MergedGap`၊ နမူနာများတွင် 600 စက္ကန့်)။
  `ActiveDurationSeconds` သည် အသုံးပြုသူက ၎င်းတွင် active ဖြစ်နေခဲ့သည့် စက္ကန့်များကို ရေတွက်ပြီး `EndTime` နုတ်
  `StartTime` ထက် တိုနိုင်သည်။
- `LastModifiedTime` နှင့် `LastModifiedOnClient` တို့သည် record ကို ဝန်ဆောင်မှုက နောက်ဆုံး
  ပြောင်းလဲခဲ့သည့်အချိန်နှင့် ၎င်းကို မှတ်တမ်းတင်ခဲ့သော device ပေါ်တွင် နောက်ဆုံး ပြောင်းလဲခဲ့သည့်အချိန် ဖြစ်သည်။
  အသုံးပြုနေဆဲ activity ကို ၎င်း ဆက်လက်ဖြစ်ပေါ်နေစဉ် update လုပ်နေသောကြောင့် ဤအချိန်များသည် ၎င်း၏ အစနှင့် မဟုတ်ဘဲ
  အဆုံးနှင့် နီးသည်။
- `ExpirationTime` သည် Windows က record ကို ဖျက်မည့်အချိန် ဖြစ်သည်။ ၎င်းသည် များသောအားဖြင့် အခြားအချိန်များထက်
  နောက်ကျပြီး အနာဂတ်တွင် ရှိသည်- ဖွင့်ခဲ့သော ဖိုင်များနှင့် အသုံးပြုနေသော application များအတွက် activity ပြီးနောက်
  ရက် 30၊ copy နှင့် paste များအတွက် ရက် 7၊ နမူနာများတွင် setting များအတွက် နှစ်ပေါင်းများစွာ။ သက်တမ်းကုန်သော
  record များကို ဖျက်ပစ်သောကြောင့် ဖွင့်ခဲ့သော ဖိုင်များနှင့် အသုံးပြုနေသော application များသည် နောက်ဆုံး ရက် 30
  ခန့်ကိုသာ လွှမ်းခြုံသည်။
- Shell သည် စတင်ခဲ့ပြီး အသုံးပြုနေသော program တိုင်းကို မှတ်တမ်းတင်သည်။ ဖွင့်ခဲ့သော ဖိုင်များနှင့်
  စာမျက်နှာများကိုမူ Notepad၊ Office နှင့် legacy Edge ကဲ့သို့ ၎င်းတို့ကို ဖော်ပြသော application များအတွက်သာ
  တွေ့ရသည်။
- `Clipboard` activity များတွင် copy လုပ်ခဲ့သော စာသား ပါဝင်ပြီး ၎င်းသည် password သို့မဟုတ် အခြား အရေးကြီးသော ဒေတာ
  ဖြစ်နိုင်သည်။
- `App` သည် မှတ်တမ်းတင်ထားသည့်အတိုင်း application identifier ဖြစ်သည်။ Known folder GUID ဖြင့် စသော path
  (`{1AC14E77-…}\notepad.exe`) ကို `AppPath` တွင် ဖိုင်တွဲ၏ မူလ path (`%windir%\system32\notepad.exe`) သို့ resolve
  လုပ်ထားသည်။ တကယ့် ဖိုင်တွဲသည် ကွဲပြားနိုင်သည်။
- `ActivityStatus` 3 နှင့် ဆိုင်းငံ့ထားသော `OperationType` 3 (`Deleted`) တို့သည် မပြီးဆုံးသေးသော ဖျက်မှုကို
  မှတ်တမ်းတင်ထားသည်။
- `-wal` ဖိုင်သည် page ဗားရှင်းဟောင်းများကို ထိန်းသိမ်းထားသည်။ ထိုနေရာ သို့မဟုတ် free space တွင် ကျန်ရှိနေသော
  ဖျက်ထားသည့် `Activity` နှင့် `ActivityOperation` row များကို `Status` `Deleted`၊ confidence တစ်ခုနှင့်
  ၎င်းတို့ကို တွေ့ရှိခဲ့သည့်နေရာတို့ဖြင့် ပြန်လည်ရယူသည်။ Table ထဲတွင် ရှိနေဆဲ activity များ၏ ယခင် ဗားရှင်းများ
  (ကြာမြင့်လာခြင်း မတိုင်မီက အသုံးပြုမှု ကာလကဲ့သို့) ကို မရေးပါ။ GUID column များတွင် byte များ ပါဝင်ပြီး `GUID` ဟု
  ကြေညာထားသော column တွင် SQLite က ထိုသို့ မမျှော်လင့်သောကြောင့် ပြန်လည်ရယူမှု confidence သည် များသောအားဖြင့် `Low`
  ဖြစ်သည်။

## Juntei ဖြင့် ခွဲခြမ်းစိတ်ဖြာခြင်း { #parse-with-juntei }

```text
Usage: juntei parse-sqlite activities-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows Timeline databases
                         (ActivitiesCache.db)
  -f, --file <FILE>      File path to one ActivitiesCache.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite activities-cache -d Users -o timeline-activities.csv
juntei parse-sqlite activities-cache -f ActivitiesCache.db -t jsonl \
  | jq 'select(.ActivityTypeName == "Open") | {StartTime, App, DisplayText, Description}'
```

မူလဖိုင်ပုံစံမှာ CSV ဖြစ်သည်။ `-t csv`၊ `-t json` သို့မဟုတ် `-t jsonl` ပါပြီး `-o` မပါလျှင် record များကို stdout
သို့ ရေးသည်။ ရွေးချယ်စရာနှစ်ခုလုံး မပါလျှင် အနှစ်ချုပ်သာ ပြသည်။ ရှိပြီးသား output ကို ထပ်ရေးရန် `-C` ထည့်ပါ။ `-C`
ပါသော်လည်း output ကို database သို့မဟုတ် ၎င်း၏ `-wal` သို့မဟုတ် `-shm` ဖိုင်ပေါ်သို့ ဘယ်တော့မှ ထပ်မရေးပါ။

Juntei သည် database ကို SQLite မလိုဘဲ၊ ပြောင်းလဲခြင်းမရှိဘဲ ဖတ်ပြီး SQLite လုပ်သကဲ့သို့ ၎င်း၏ `-wal` ဖိုင်ရှိ
commit လုပ်ပြီးသော frame များကို အသုံးချသည်။ ၎င်းသည် `Activity` row တစ်ခုလျှင်နှင့် `ActivityOperation` row
တစ်ခုလျှင် record တစ်ခုစီကို တူညီသော activity ၏ `Activity_PackageId` row များနှင့်အတူ ရေးပြီး ထို့နောက်
ပြန်လည်ရယူထားသော ဖျက်ထားသည့် row များကို ရေးသည်။ Table များနှင့် ၎င်းတို့၏ column များကို အမည်ဖြင့်
ရှာဖွေသောကြောင့် column နည်းသော Windows 10 ၏ schema ဟောင်းများနှင့် column ပိုများသော schema အသစ်များကို
ဖတ်နိုင်သည်။ အဓိပ္ပာယ်ဖော်ခြင်း မပြုသော column များသည် ၎င်းတို့၏ value များကို `OtherColumns` တွင်
ထိန်းသိမ်းထားသည်။

Summary သည် database များ (နှင့် `-wal` ဖိုင် အသုံးချခဲ့သော database အရေအတွက်)၊ account များ၊ activity များ၊
ဆိုင်းငံ့ထားသော operation များနှင့် ပြန်လည်ရယူခဲ့သော ဖျက်ထားသည့် row များ၊ အမျိုးအစားအလိုက် activity များ၊
local-only activity များ၊ cloud တွင် ဖန်တီးခဲ့သော activity များ၊ device identifier များ၊ စတင်ချိန်များ၏
အပိုင်းအခြား၊ အချိန် တစ်ခုမျှ မပါသော record များနှင့် problem များကို ရေတွက်သည်။ `-wal` ဖိုင် ပျောက်နေသော၊ ဖတ်မရသော
သို့မဟုတ် ပျက်စီးနေသော database ကို ဖော်ပြပြီး ဖတ်နိုင်သလောက် ဖတ်သည်။ Timeline database မဟုတ်သော
`ActivitiesCache.db` ဟု အမည်ပေးထားသည့် ဖိုင်ကို ဖော်ပြပြီး ကျော်သွားသည်။ အခြား database များကို ဆက်လက် ဖတ်သည်။

## ထုတ်ယူမှု field များ { #output-fields }

| Field | အဓိပ္ပာယ်ဖော်ပုံ |
|---|---|
| `SourceFile` | ဖတ်ခဲ့သော database၊ input directory မှ relative path သို့မဟုတ် `-f` ဖြင့်ဆိုလျှင် ၎င်း၏ အမည်။ |
| `User`, `UserSource` | အသုံးပြုသူ- database ၏ path ရှိ profile ဖိုင်တွဲ (`ProfilePath`) သို့မဟုတ် ၎င်းမရှိပါက `L.<name>` account ဖိုင်တွဲရှိ အမည် (`AccountFolder`)။ |
| `AccountFolder` | Database ပါဝင်သော `ConnectedDevicesPlatform` အတွင်းရှိ ဖိုင်တွဲ- `L.<name>`၊ `AAD.<identifier>` သို့မဟုတ် Microsoft account identifier တစ်ခု။ |
| `RecordType` | `Activity` သို့မဟုတ် `ActivityOperation` (upload အတွက် queue ထဲ ထည့်ထားသော ပြောင်းလဲမှု)။ |
| `Status` | `Live` သည် လက်ရှိရှိသော အတန်းများဖြစ်ပြီး `Deleted` သည် ဖျက်ပြီး ပြန်လည်ရယူထားသော အတန်းများဖြစ်သည်။ `Uncommitted` သည် commit မလုပ်ထားသော transaction မှ၊ `InvalidWAL` သည် မမှန်ကန်သော log frame မှ လာသည်။ နောက်ဆုံးနှစ်မျိုးကို ထုတ်ပေးသော်လည်း ဖျက်ထားသော အတန်းအရေအတွက်နှင့် `super-timeline` တွင် မထည့်ပါ။ |
| `StartTime`, `EndTime` | Activity စတင်ခဲ့ပြီး ပြီးဆုံးခဲ့သည့်အချိန် (UTC)။ သတ်မှတ်မထားပါက `EndTime` သည် ဗလာ။ |
| `ActiveDurationSeconds` | Payload ၏ `activeDurationSeconds`- အသုံးပြုနေသော application တွင် အသုံးပြုသူ active ဖြစ်နေခဲ့သည့် စက္ကန့်များ။ |
| `ActivityType`, `ActivityTypeName` | အမျိုးအစား နံပါတ်နှင့် သိရှိထားပါက ၎င်း၏ အမည်- 5 `Open`၊ 6 `AppInUse`၊ 10 `Clipboard`၊ 11 `Settings`၊ 16 `CopyPaste`။ အခြား နံပါတ်များတွင် အမည် မရှိပါ။ |
| `App`, `AppPlatform` | `AppId` မှ application- platform အလိုက် ပထမဆုံး ဗလာမဟုတ်သော entry (`packageId`၊ `x_exe_path`၊ `windows_win32`၊ `windows_universal`၊ `alternateId`၊ ထို့နောက် အခြား မည်သည့် platform မဆို) နှင့် ထို platform။ |
| `AppPath` | ရှေ့ဆုံးရှိ known folder GUID ကို ဖိုင်တွဲ၏ မူလ path သို့ resolve လုပ်ထားသော `App`။ Path အပြည့်အစုံကို မူလအတိုင်း ထားသည်။ `Microsoft.Windows.Explorer` ကဲ့သို့ application အမည်အတွက် ဗလာ။ |
| `AppDisplayName`, `DisplayText`, `Description`, `ContentURI` | Payload ၏ `appDisplayName`၊ `displayText`၊ `description` (မကြာခဏ စာရွက်စာတမ်း၏ path) နှင့် `contentUri` (ဖိုင် သို့မဟုတ် စာမျက်နှာ၊ ဖိုင်အတွက် volume နှင့် object identifier များ ပါဝင်သည်)။ |
| `PayloadType`, `UserTimezone` | Payload ၏ `type` (အသုံးပြုနေသော application အတွက် `UserEngaged`) နှင့် မှတ်တမ်းတင်ခဲ့ချိန်က time zone setting ဖြစ်သော `userTimezone`။ |
| `ClipboardText` | base64 မှ decode လုပ်ထားသော `ClipboardPayload` ၏ စာသား။ |
| `Group`, `Tag` | သိမ်းဆည်းထားသည့်အတိုင်း `Group` (copy သို့မဟုတ် paste အတွက် `Copy` သို့မဟုတ် `Paste`) နှင့် `Tag`။ |
| `ActivityStatus`, `ActivityStatusName` | 1 `Active`၊ 2 `Updated`၊ 3 `Deleted`၊ 4 `Ignored`။ |
| `OperationType`, `OperationTypeName` | ဆိုင်းငံ့ထားသော operation အတွက် တူညီသော အမည်များဖြင့်- upload က ဘာလုပ်မည်ကို ဖော်ပြသည်။ |
| `OperationOrder` | Upload queue ထဲရှိ ဆိုင်းငံ့ထားသော operation ၏ နေရာ။ Queue ဗလာ ဖြစ်သွားသည်နှင့် SQLite က နံပါတ်များကို ပြန်လည် အသုံးပြုသည်။ |
| `IsLocalOnly` | ဤ device ပေါ်တွင်သာ ထားရှိသော activity အတွက် 1။ |
| `CreatedInCloud` | Cloud ဝန်ဆောင်မှုက record ကို ဖန်တီးခဲ့သည့်အချိန် (UTC)။ Cloud ကို တစ်ခါမျှ မဖြတ်သန်းခဲ့သော record အတွက် ဗလာ။ |
| `PlatformDeviceID` | Activity ကို မှတ်တမ်းတင်ခဲ့သော device ၏ identifier။ |
| `LastModifiedTime` | ဝန်ဆောင်မှုက record ကို နောက်ဆုံး ပြောင်းလဲခဲ့သည့်အချိန် (UTC)။ |
| `LastModifiedOnClient`, `OriginalLastModifiedOnClient` | Record ကို မှတ်တမ်းတင်ခဲ့သော device ပေါ်တွင် ၎င်းကို နောက်ဆုံး ပြောင်းလဲခဲ့သည့်အချိန်နှင့် ၎င်းနှင့်အတူ ထိန်းသိမ်းထားသော ယခင် ထိုသို့သော အချိန် (UTC)။ |
| `ExpirationTime`, `LocalExpirationTime` | Windows က record ကို နေရာအားလုံးတွင်နှင့် ဤ device ပေါ်တွင်သာ ဖျက်မည့်အချိန် (UTC)။ |
| `CreatedTime`, `OperationExpirationTime` | ဆိုင်းငံ့ထားသော operation ကို queue ထဲ ထည့်ခဲ့သည့်အချိန်နှင့် ၎င်း သက်တမ်းကုန်မည့်အချိန် (UTC)။ |
| `ID` | Activity ၏ identifier၊ Windows သိမ်းဆည်းသည့်အတိုင်း ဖတ်ထားသော GUID (ပထမ အုပ်စု သုံးစုသည် little-endian)။ Byte များကို ဖိုင်ထဲရှိ အစီအစဉ်အတိုင်း ပုံနှိပ်ဖော်ပြသော tool များသည် ထိုအုပ်စုများကို ပြောင်းပြန် ပြသည်။ |
| `ParentActivityID` | ဤ activity ပါဝင်သည့် activity၊ ဥပမာ copy တစ်ခု၏ အသုံးပြုမှု ကာလ။ မရှိပါက ဗလာ။ |
| `AppActivityID`, `GroupAppActivityID`, `MatchID`, `EnterpriseID` | Application သို့မဟုတ် ဝန်ဆောင်မှုက activity အား ပေးထားသော identifier များ၊ သိမ်းဆည်းထားသည့်အတိုင်း။ |
| `PackageID-Hash` | Application identity ၏ hash ဖြစ်သော `PackageIdHash`။ |
| `Priority`, `ETag`, `UserActionState`, `IsRead` | သိမ်းဆည်းထားသည့်အတိုင်း။ `ETag` သည် database ထဲရှိ ပြောင်းလဲမှုတိုင်းနှင့်အတူ တိုးလာသည်- ကွက်လပ်များက ထိုအချိန်မှစ၍ ပြောင်းလဲ သို့မဟုတ် ဖျက်ခဲ့သော row များကို ပြသည်။ |
| `AppID` | သိမ်းဆည်းထားသည့်အတိုင်း `AppId` JSON။ |
| `PackageIDs` | Activity ၏ `Activity_PackageId` row များ၊ CSV တွင် ` \| ` ဖြင့် ပေါင်းစပ်ထားသော `platform: name` အဖြစ်။ |
| `Payload`, `ClipboardPayload`, `OriginalPayload` | သိမ်းဆည်းထားသည့်အတိုင်း payload များ (JSON သို့မဟုတ် setting activity တစ်ခု၏ base64 စာသား)။ |
| `OtherColumns` | အဓိပ္ပာယ်ဖော်ခြင်း မပြုထားသော row ၏ column များ၊ ၎င်းတို့၏ value များနှင့်အတူ (ဥပမာ `DdsDeviceId`၊ `CorrelationVector`၊ `ThrottleReleaseTime`)။ |
| `Confidence`, `RecoveredFrom`, `LostColumns` | ပြန်လည်ရယူထားသော row အတွက်- ၎င်း၏ table နှင့် ကိုက်ညီမှု မည်မျှ သေချာသည်၊ ၎င်း၏ record ကို တွေ့ရှိခဲ့သည့်နေရာ (page၊ offset၊ free space သို့မဟုတ် `-wal` frame ဟောင်း) နှင့် value များ ပျောက်ဆုံးသွားသော column များ။ |
| `Problems` | Decode မလုပ်နိုင်ခဲ့သော value များ၊ အချိန်မဟုတ်သော အချိန်များနှင့် ပျက်စီးမှု။ ဖုံးကွယ်မထားပါနှင့်။ |

အချိန်များကို သိမ်းဆည်းထားသည့်အတိုင်း ရေးသည်- UTC ဖြင့် Unix စက္ကန့်များ။ သုညသည် သတ်မှတ်မထားကြောင်း ဆိုလိုပြီး
field ဗလာ ဖြစ်စေသည်။ အချိန်မဟုတ်သော value (အနုတ် သို့မဟုတ် စက္ကန့်အဖြစ် ယူဆရန် ကြီးလွန်းသော value) ကို ၎င်း၏ field
မှ ချန်လှပ်ထားပြီး `Problems` တွင် ဖော်ပြသည်။

JSON နှင့် JSONL တွင် type ပါသော value များဖြင့် တူညီသော field များ တူညီသော အစီအစဉ်အတိုင်း ပါဝင်သည်- နံပါတ်များသည်
နံပါတ်အဖြစ် ကျန်ပြီး ပျောက်နေသော value များသည် `null` ဖြစ်သည်။ `PackageIDs` သည် `Platform`၊ `PackageName` နှင့်
`ExpirationTime` ပါသော object များ၏ list ဖြစ်ပြီး `OtherColumns` သည် object တစ်ခု၊ `LostColumns` သည် list တစ်ခု
ဖြစ်သည်။

## Timeline အပြုအမူ { #timeline-behavior }

`auto-parse` သည် record များကို `ProcessExecution/ActivitiesCache.csv` (သို့မဟုတ် `.json`/`.jsonl`) အဖြစ်
သိမ်းဆည်းပြီး ပေါင်းစပ်ထားသော `-j` timeline ထဲသို့ ထည့်သည်။ `super-timeline` သည် သတ်မှတ်ထားသော အချိန်တစ်ခုစီအတွက်
event တစ်ခုစီ ဖန်တီးသည်-

| Field | Event |
|---|---|
| `StartTime` | `Windows Timeline activity start (<type>)` |
| `EndTime` | `Windows Timeline activity end (<type>)` |
| `LastModifiedTime` | `Windows Timeline activity last modified` |
| `LastModifiedOnClient` | `Windows Timeline activity last modified on the client device` |
| `OriginalLastModifiedOnClient` | `Windows Timeline activity originally last modified on the client device` |
| `CreatedInCloud` | `Windows Timeline activity created in the cloud` |
| `ExpirationTime`, `LocalExpirationTime` | `Windows Timeline activity expiration (scheduled removal)`, `… local expiration (scheduled removal)` |
| `CreatedTime` | `Windows Timeline pending operation created` |
| `OperationExpirationTime` | `Windows Timeline pending operation expiration (scheduled removal)` |

`<type>` သည် အမျိုးအစား အမည် သို့မဟုတ် `type <number>` ဖြစ်သည်။ ဆိုင်းငံ့ထားသော operation ၏ activity အချိန်များကို
`Windows Timeline pending operation: activity start (<type>)` စသည်ဖြင့် label တပ်ထားသည်။ စတင်ချိန်နှင့်
ပြီးဆုံးချိန်တို့သည် `recorded_activity`၊ ပြင်ဆင်ချိန်နှင့် cloud အချိန်များသည် `activity_metadata`၊
သက်တမ်းကုန်ချိန်များသည် `configuration_metadata` ဖြစ်ပြီး ၎င်းတို့သည် ဖြစ်ပျက်ခဲ့သည့် မည်သည့်အရာကိုမျှ မဖော်ပြသော
စီစဉ်ထားသည့် အချိန်များ ဖြစ်သည်။ Event ၏ path သည် content URI ဖြစ်ပြီး ၎င်းမရှိပါက application ဖြစ်သည်။ အချိန်
တစ်ခုမျှ မပါသော record သည် parse လုပ်ထားသော output ထဲတွင် ကျန်ရှိပြီး အချိန်မပါသော record အဖြစ် ရေတွက်သည်။

## စုံစမ်းစစ်ဆေးမှု ဗျူဟာ { #investigation-strategy }

1. `AccountFolder` နှင့် `PlatformDeviceID` ကို ဦးစွာ စစ်ဆေးပါ- device identifier များကို ရေတွက်ပြီး
   ကျန်ရှိသည်များကို ဤကွန်ပျူတာပေါ်ရှိ activity အဖြစ် မဖတ်မီ အခြား device များ၏ activity များနှင့် `CreatedInCloud`
   ပါသော activity များကို ဖယ်ထားပါ။
2. `ActivityTypeName` ကို `Open` ဖြင့် filter လုပ်ပြီး ဖွင့်ခဲ့သော ဖိုင်များအတွက် `Description` နှင့် `ContentURI`
   ကို `App` သို့မဟုတ် `AppPath` ရှိ application နှင့်အတူ ဖတ်ပါ။
3. Program တစ်ခုကို မည်မျှ ကြာကြာ အသုံးပြုခဲ့သည်ကို သိရန် `AppInUse` ကာလများ၊ `ActiveDurationSeconds` နှင့်
   ၎င်းတို့၏ `EndTime` ကို အသုံးပြုပါ။ ထို့နောက် `CopyPaste` activity များမှ `ParentActivityID` ကို ၎င်းတို့
   ပါဝင်သည့် ကာလနှင့် ကိုက်ညီအောင် ချိတ်ဆက်ပါ။
4. `Status` `Deleted` row များနှင့် `ActivityStatusName` `Deleted` ကို ကြည့်ပါ- Timeline မှ သို့မဟုတ် ဝန်ဆောင်မှုက
   ဖယ်ရှားခဲ့သော activity များ ဖြစ်သည်။
5. [Prefetch](prefetch.md)၊ [UserAssist](userassist.md)၊ [Jump Lists](jump-lists.md)၊ [LNK](lnk.md) နှင့် `$MFT`
   တို့ဖြင့် အတည်ပြုပါ။ Content URI ၏ volume နှင့် object identifier များကို LNK ဖိုင်များက မှတ်တမ်းတင်ထားသော
   object identifier များနှင့် နှိုင်းယှဉ်နိုင်သည်။

## စမ်းသပ်ထားသော ဗားရှင်းများ { #tested-versions }

စမ်းသပ်မှုများသည် DFIR Artifact Museum ၏ အများသုံး database များကို အသုံးပြုပြီး ရလဒ်များကို Python ၏ `sqlite3`
module၊ dissect.database နှင့် Plaso တို့က သီးခြားလွတ်လပ်စွာ ဖတ်ရှုထားသည်-

- Database ဖိုင်ထဲတွင် အရာအားလုံး ပါဝင်သော Windows 10 (schema ဗားရှင်း 29) နှင့် activity အများစုသည် `-wal`
  ဖိုင်ထဲတွင် ရှိသော Windows 10 (schema ဗားရှင်း 28)။
- Database ဖိုင်သည် ဗလာ page တစ်ခု ဖြစ်ပြီး table အားလုံးသည် `-wal` ဖိုင်ထဲတွင် ရှိသော Windows 11 (schema ဗားရှင်း
  29)။
- Synthetic database များ- Windows 10 1803 schema၊ ဆိုင်းငံ့ထားသော operation များ၊ clipboard စာသား၊ ဖျက်ထားသော
  activity များနှင့် operation များ၊ မသိသော column များနှင့် အမျိုးအစားများ၊ ပျက်စီးနေသော၊ ပျောက်နေသော နှင့်
  အခြားအမျိုးအစား ဖိုင်များ။

## နောက်ထပ် အသေးစိတ်များ { #further-details }

- [Microsoft — Windows activity history and your privacy](https://support.microsoft.com/en-us/windows/windows-activity-history-and-your-privacy-2b279964-44ec-8c2f-e0c2-6779b07d2cbd)
- [Microsoft — KNOWNFOLDERID](https://learn.microsoft.com/en-us/windows/win32/shell/knownfolderid)
- [SQLite — Write-Ahead Logging](https://www.sqlite.org/wal.html)
- [Plaso — Windows Timeline parser](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_timeline.py)
- [Velociraptor — SQLiteHunter ActivitiesCache definition](https://github.com/Velocidex/SQLiteHunter/blob/master/definitions/Windows_ActivitiesCache.yaml)
- [artifacts-kb — ActivitiesCache database](https://artifacts-kb.readthedocs.io/en/latest/sources/windows/ActivitiesCacheDatabase.html)
- [Salt4n6 — Windows 10 Timeline forensic artefacts](https://salt4n6.com/2018/05/03/windows-10-timeline-forensic-artefacts/)
- [kacos2000 — WindowsTimeline](https://github.com/kacos2000/WindowsTimeline)
