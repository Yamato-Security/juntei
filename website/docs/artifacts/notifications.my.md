# Windows အသိပေးချက်များ (wpndatabase.db) { #windows-notifications-wpndatabasedb }

## Database တွင် မှတ်တမ်းတင်ထားသည့်အရာ { #what-the-database-records }

App များသည် toast notification များ ပြရန်၊ ၎င်းတို့၏ Start tile များနှင့် badge များကို update လုပ်ရန်နှင့် raw push
notification များကို လက်ခံရန် Windows Push Notification Platform ကို အသုံးပြုသည်။ အသုံးပြုသူတစ်ဦးစီ၏ Windows Push
Notifications User Service (`WpnUserService_<id>`) သည် ၎င်းတို့ကို အသုံးပြုသူ၏ profile ထဲရှိ SQLite database
တစ်ခုဖြစ်သော `wpndatabase.db` တွင် သိမ်းဆည်းသည်-

- `Notification`- Windows ထိန်းသိမ်းထားသော notification တစ်ခုလျှင် row တစ်ခု၊ ၎င်း၏ အမျိုးအစား (`toast`၊ `tile`၊
  `badge` သို့မဟုတ် `raw`။ `toastCondensed` သည် placeholder တစ်ခုအဖြစ် လျှော့ချထားသော toast ကို အမှတ်အသားပြုသည်)၊ app
  က ပေးခဲ့သော XML payload (toast က ပြခဲ့သော ခေါင်းစဉ်နှင့် စာသား၊ ၎င်း၏ launch argument၊ ပုံများနှင့် ခလုတ်များ)၊ app
  ၏ tag နှင့် group၊ ၎င်း ရောက်ရှိခဲ့သည့်အချိန်နှင့် သက်တမ်းကုန်မည့်အချိန်တို့နှင့်အတူ၊
- `NotificationHandler`- platform တွင် register လုပ်ထားသော app တစ်ခုလျှင် row တစ်ခု (၎င်း၏ app ID- AppUserModelID
  တစ်ခု၊ app ပါသော package family name တစ်ခု သို့မဟုတ် desktop program တစ်ခု၏ path)၊ ၎င်း၏ အမျိုးအစားနှင့် row ကို
  ဖန်တီးခဲ့သည့်အချိန်နှင့် နောက်ဆုံး ပြောင်းလဲခဲ့သည့်အချိန်တို့နှင့်အတူ၊
- `HandlerSettings` နှင့် `HandlerAssets`- app တစ်ခုစီ၏ notification setting များနှင့် asset များ၊
- `NotificationData`- app တစ်ခုက toast ထဲသို့ bind လုပ်ထားသော value များ၊ ဥပမာ progress bar ၏ value နှင့် ခေါင်းစဉ်၊
- `WNSPushChannel`- app များက Windows Push Notification Services ဖြင့် ဖွင့်ခဲ့သော cloud push channel များ၊ ၎င်းတို့၏
  URI နှင့် အချိန်များနှင့်အတူ၊
- `TimedNotification` (Windows 11) နှင့် `TransientTable`- timer များနှင့် ပေးပို့မှု အသေးစိတ်များ၊ များသောအားဖြင့်
  ဗလာ၊
- `Metadata`- Windows က app တစ်ခုလျှင် အမျိုးအစားတစ်ခုစီ၏ notification မည်မျှ ထားသည်။

Notification တစ်ခုသည် သက်တမ်းကုန်သည်အထိ သို့မဟုတ် အသုံးပြုသူ၊ app သို့မဟုတ် app ၏ ကန့်သတ်ချက်က ၎င်းကို ဖယ်ရှားသည်အထိ
table ထဲတွင် ရှိနေသည်။ Lab VM ပေါ်တွင် app က အခြားအချိန် မသတ်မှတ်ပါက toast တစ်ခုသည် ရောက်ရှိပြီး ရက်သုံးရက်အကြာတွင်
သက်တမ်းကုန်ခဲ့သည်။ ၎င်းကို dismiss လုပ်ခြင်း သို့မဟုတ် ဖယ်ရှားခြင်းက ၎င်း၏ row ကို ဖျက်ခဲ့သည်။ App တစ်ခုလျှင် toast 20
ခု (`toast:maxCount`) ကျော်လွန်သည့်အခါ Windows သည် အဟောင်းဆုံး toast များကို ID၊ tag၊ group နှင့် အချိန်များကို
ထိန်းသိမ်းထားသော်လည်း payload မပါသည့် `toastCondensed` row များဖြင့် အစားထိုးခဲ့သည်။ Toast တစ်ခုကို tag နှင့် group
တူသော toast တစ်ခုဖြင့် အစားထိုးခြင်းက row ဟောင်းကို ဖျက်ပြီး ID အသစ်ဖြင့် row အသစ်တစ်ခု ရေးခဲ့သည်။ Schedule လုပ်ထားသော
toast ကို Windows က ပေးပို့သည့်အခါမှသာ ရေးခဲ့သည်။ Package မလုပ်ထားသော desktop app များ၏ tile များနှင့် badge များကို
မသိမ်းဆည်းခဲ့ပါ။

<span class="evidence-strength">အကောင်းဆုံး ကောက်ချက်:</span> Windows သည် ရောက်ရှိချိန်တွင် app ထံမှ notification ကို
app ပေးခဲ့သော စာသားနှင့် action များနှင့်အတူ လက်ခံရရှိခဲ့သည်။ ၎င်း ရှိနေခြင်းက အသုံးပြုသူက ၎င်းကို မြင်ခဲ့၊ ဖတ်ခဲ့
သို့မဟုတ် ၎င်းအပေါ် တုံ့ပြန်ခဲ့ကြောင်း မပြပါ။ စာသားသည်လည်း app ရေးခဲ့သည့်အတိုင်း ဖြစ်သည်။

## တည်နေရာနှင့် စုဆောင်းခြင်း { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db-wal
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db-shm
```

Database သည် SQLite ၏ write-ahead log (WAL) mode ဖြင့် ရှိပြီး အသုံးပြုသူ sign in ဝင်ထားစဉ် ဝန်ဆောင်မှုက ၎င်းကို
ဖွင့်ထားသည်။ ၎င်း၏ နောက်ဆုံး ပြောင်းလဲမှုများသည် SQLite က database ဖိုင်ထဲသို့ ကူးထည့်သည်အထိ `wpndatabase.db-wal`
တွင်သာ ရှိသည်။ မူလ setting တွင် log ၌ page 1,000 ခန့် ရှိလာသည့်အခါ ကူးထည့်သည်- lab VM ပေါ်တွင် test session တစ်ခု၏
toast အားလုံးသည် `-wal` ဖိုင်ထဲတွင်သာ ရှိနေဆဲ ဖြစ်ခဲ့သည်။ Database ဘေးရှိ `-wal` ဖိုင်ကို အမြဲ စုဆောင်းပါ။ `-shm`
ဖိုင်သည် log ၏ index တစ်ခုသာ ဖြစ်သည်။ ဖွင့်ထားသော ဖိုင်များ၏ ဖိုင်စနစ် အချိန်များသည် ၎င်းတို့၏ အကြောင်းအရာထက်
နောက်ကျနေနိုင်သောကြောင့် notification များ၏ ရက်စွဲကို ၎င်းတို့ဖြင့် မသတ်မှတ်ပါနှင့်။ Directory input နှင့်
`auto-parse` သည် မည်သည့်အဆင့်တွင်မဆို ရှိသော `wpndatabase.db` တိုင်းကို ၎င်းဘေးရှိ ဖိုင်များနှင့်အတူ ဖတ်သည်။ Database
တစ်ခုတည်းအတွက် `-f` ကို အသုံးပြုပါ။

Windows 10 ၏ အစောပိုင်း build များသည် notification များကို တူညီသော ဖိုင်တွဲထဲရှိ အခြားဖိုင်တစ်ခုဖြစ်သော `appdb.dat`
တွင် သိမ်းဆည်းခဲ့သည်။ Juntei သည် ၎င်းကို မဖတ်ပါ။

## စိစစ်သူများ သတိပြုရန် { #analyst-cautions }

- `ArrivalTime` သည် Windows က notification ကို သိမ်းဆည်းခဲ့သည့်အချိန် ဖြစ်သည်- lab VM ပေါ်တွင် ၎င်းသည် app ၏ call
  မတိုင်မီနှင့် ပြီးနောက် ချက်ချင်း log မှတ်ခဲ့သော အချိန်များကြားတွင် ရှိခဲ့သည်။ Schedule လုပ်ထားသော toast အတွက်
  ၎င်းသည် ပေးပို့ချိန် ဖြစ်သည်။
- `ExpiryTime` သည် စီစဉ်ထားသော နောက်ဆုံးသတ်မှတ်ချိန် ဖြစ်သည်- app ၏ `ExpirationTime`၊ ၎င်းမရှိပါက (lab VM ပေါ်တွင်)
  ရောက်ရှိပြီး ရက်သုံးရက်အကြာ။ စုဆောင်းချိန်တွင် အတိတ်ကာလ ဖြစ်နေသော အချိန်သည် Windows က row ကို မဖယ်ရှားရသေးကြောင်း
  ဆိုလိုသည်။
- `BootTime` သည် notification ရောက်ရှိခဲ့သည့် boot ဖြစ်သည် (`BootId`၊ lab VM ပေါ်တွင် WMI ဖော်ပြခဲ့သော boot
  အချိန်နှင့် ကိုက်ညီခဲ့သည့် FILETIME တစ်ခု)။ `ExpiresOnReboot` ကို နောက်တစ်ကြိမ် restart လုပ်သည့်အခါ notification ကို
  notification center မှ ဖယ်ရှားရန် app က တောင်းဆိုခဲ့သည့်အခါ သတ်မှတ်သည်။
- Handler တစ်ခု၏ `HandlerCreatedTime` သည် app က platform တွင် ပထမဆုံး register လုပ်ခဲ့သည့်အချိန် (lab VM ပေါ်တွင် app
  ID အသစ်တစ်ခု၏ ပထမဆုံး toast) ဖြစ်ပြီး `HandlerModifiedTime` သည် ၎င်း၏ row ကို နောက်ဆုံး ပြောင်းလဲခဲ့သည့်အချိန်
  ဖြစ်သည်။ ၎င်းတို့ကို UTC ဖြင့် စာသားအဖြစ် ရေးထားသည်။ Handler သည် ၎င်း၏ notification များထက် ပိုကြာကြာ
  ကျန်ရှိသောကြောင့် notification များ ပျောက်သွားပြီး ကြာမြင့်သည့်တိုင် app တစ်ခုက notification များ
  ပေးပို့ခဲ့ဖူးကြောင်းကို ဆက်လက် ပြနိုင်သည်။
- ခေါင်းစဉ်၊ body နှင့် ပုံများသည် app က payload ထဲသို့ ထည့်ခဲ့သည့်အရာများ ဖြစ်သည်။ App ID ကို notification ထုတ်ခဲ့သော
  program က ရွေးချယ်သည်- lab fixture များ ပြုလုပ်သကဲ့သို့ မည်သည့် program မဆို PowerShell ၏ ID သို့မဟုတ် စိတ်ကူးယဉ် ID
  တစ်ခုဖြင့် toast များ ထုတ်နိုင်သည်။
- `DisplayTimestamp` သည် app က ပြသရန် ရွေးချယ်ခဲ့သော အချိန် ဖြစ်ပြီး notification ရောက်ရှိခဲ့သည့်အချိန် မဟုတ်ပါ။ Time
  zone မပါသော value ကို ရေးထားသည့်အတိုင်း ထားသည်။
- `toastCondensed` row များတွင် စာသား မပါပါ။ ၎င်းတို့ အစားထိုးခဲ့သော toast အပြည့်အစုံသည် ဖျက်ထားသော row အဖြစ်
  ကျန်ရှိနေနိုင်သည်။
- အသုံးပြုသူ သို့မဟုတ် app က ဖယ်ရှားခဲ့သော notification များသည် table ထဲတွင် မရှိပါ။ Free space သို့မဟုတ် `-wal`
  ဖိုင်၏ page ဟောင်းများတွင် ကျန်ရှိနေသော ဖျက်ထားသည့် row များကို `Status` `Deleted`၊ confidence တစ်ခုနှင့်
  ၎င်းတို့ကို တွေ့ရှိခဲ့သည့်နေရာတို့ဖြင့် ပြန်လည်ရယူသည်။ ၎င်းတို့၏ confidence သည် များသောအားဖြင့် `Low` ဖြစ်သည်။ Row
  တစ်ခုနှင့် ပုံသဏ္ဌာန် ကိုက်ညီသော်လည်း မှန်ကန်သော အချိန် မပါသည့်အရာအတွက် ထိုအကြောင်းကို `Problems` တွင် ဖော်ပြသည်။
  Live ဖြစ်နေဆဲ row များ၏ ယခင် ဗားရှင်းများ (ID နှင့် အမျိုးအစား တူညီသည်) ကို မရေးပါ။
- `HandlerSettings` key များကို Microsoft က document မလုပ်ထားပါ။ ၎င်းတို့ကို သိမ်းဆည်းထားသည့်အတိုင်း ထားသည်။ Lab VM
  ပေါ်ရှိ desktop app အသစ်တစ်ခုတွင် `s:toast` နှင့် `s:banner` ကို 1 ဟု သတ်မှတ်ထားခဲ့သည်။
- Push channel URI များတွင် app ၏ cloud ဝန်ဆောင်မှုအတွက် access token များ ပါဝင်သည်။ ၎င်းတို့ကို အရေးကြီးသော ဒေတာအဖြစ်
  ကိုင်တွယ်ပါ။
- `DataVersion` ကို သိမ်းဆည်းထားသည့်အတိုင်း ထားသည်။ Lab VM ပေါ်တွင် bind လုပ်ထားသော ဒေတာ ပါသည့် toast တစ်ခုအပြီး
  Windows သည် ၎င်းကို row တိုင်းတွင် ပြန်ရေးခဲ့သည်။

## Juntei ဖြင့် ခွဲခြမ်းစိတ်ဖြာခြင်း { #parse-with-juntei }

```text
Usage: juntei parse-sqlite notifications <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows notification databases
                         (wpndatabase.db)
  -f, --file <FILE>      File path to one wpndatabase.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite notifications -d Users -o notifications.csv
juntei parse-sqlite notifications -f wpndatabase.db -t jsonl \
  | jq 'select(.RecordType == "Notification") | {ArrivalTime, AppID, Title, Body, Launch}'
```

မူလဖိုင်ပုံစံမှာ CSV ဖြစ်သည်။ `-t csv`၊ `-t json` သို့မဟုတ် `-t jsonl` ပါပြီး `-o` မပါလျှင် record များကို stdout သို့
ရေးသည်။ ရွေးချယ်စရာနှစ်ခုလုံး မပါလျှင် အနှစ်ချုပ်သာ ပြသည်။ ရှိပြီးသား output ကို ထပ်ရေးရန် `-C` ထည့်ပါ။ `-C`
ပါသော်လည်း output ကို database သို့မဟုတ် ၎င်း၏ `-wal` သို့မဟုတ် `-shm` ဖိုင်ပေါ်သို့ ဘယ်တော့မှ ထပ်မရေးပါ။

Juntei သည် database ကို SQLite မလိုဘဲ၊ ပြောင်းလဲခြင်းမရှိဘဲ ဖတ်ပြီး SQLite လုပ်သကဲ့သို့ ၎င်း၏ `-wal` ဖိုင်ရှိ commit
လုပ်ပြီးသော frame များကို အသုံးချသည်။ ၎င်းသည် `RecordType` column တစ်ခုပါသော ဖိုင်တစ်ခုတည်းကို ရေးသည်-

- `Notification`- `Notification` row တစ်ခုလျှင် record တစ်ခု၊ ၎င်း၏ handler ၏ app ID၊ အမျိုးအစားနှင့် အချိန်များနှင့်
  ၎င်း၏ `NotificationData` value များနှင့်အတူ၊
- `Handler`- `NotificationHandler` row တစ်ခုလျှင် record တစ်ခု၊ notification မရှိသော app များအတွက်လည်း ပါဝင်ပြီး
  ၎င်းတွင် ရှိသော live notification အရေအတွက်နှင့် ၎င်း၏ setting များနှင့် asset များနှင့်အတူ၊
- `PushChannel` နှင့် `TimedNotification`- ထို table များ၏ row တစ်ခုလျှင် record တစ်ခု၊ handler ၏ app ID နှင့်အတူ၊

ထို့နောက် ပြန်လည်ရယူထားသော ဖျက်ထားသည့် row များကို ရေးသည်။ Handler များနှင့် channel များသည် အရေအတွက် နည်းပြီး
၎င်းတို့ကို notification များနှင့် ဖိုင်တစ်ခုတည်းတွင် ထားခြင်းက app တိုင်း၏ context ကို table တစ်ခုတည်းတွင်
စုစည်းထားပေးသည်။ ၎င်းတို့ကို ခွဲထုတ်ရန် `RecordType` ဖြင့် filter လုပ်ပါ။ Table များနှင့် ၎င်းတို့၏ column များကို
အမည်ဖြင့် ရှာဖွေသောကြောင့် Windows 10 နှင့် Windows 11 schema နှစ်ခုလုံးကို ဖတ်နိုင်သည်။ အဓိပ္ပာယ်ဖော်ခြင်း မပြုသော
column များသည် ၎င်းတို့၏ value များကို `OtherColumns` တွင် ထိန်းသိမ်းထားသည်။

Payload XML ကို ၎င်း၏ document type declaration မပါဘဲ ၎င်း၏ အရွယ်အစား၊ အနက်နှင့် element အရေအတွက်အပေါ်
ကန့်သတ်ချက်များအတွင်း ဖတ်သည်။ ခေါင်းစဉ်သည် စာသားပါသော ပထမဆုံး binding ၏ ပထမဆုံး စာသား ဖြစ်ပြီး body သည် ထို binding ၏
ကျန်စာသား ဖြစ်သည်။ Attribution အဖြစ် ထားသော စာသားကို သီးခြား ထားသည်။ Tile တစ်ခုသည် ၎င်း၏ စာသားကို အရွယ်အစားတစ်ခုလျှင်
binding တစ်ခုစီတွင် ထပ်ခါထပ်ခါ ထည့်ထားသောကြောင့် ပထမတစ်ခုကိုသာ ဖတ်သည်။ Binding အားလုံး၏ template များကို
စာရင်းပြုစုသည်။ Well-formed မဖြစ်သော payload သည် ပျက်စီးမှု မတိုင်မီ ဖတ်ခဲ့သည့်အရာကို `Problems` ထဲရှိ
မှတ်ချက်တစ်ခုနှင့်အတူ ထိန်းသိမ်းထားသည်။ Raw notification များတွင် app ၏ ကိုယ်ပိုင် ဒေတာ ပါဝင်ပြီး ၎င်းကို
သိမ်းဆည်းထားသည့်အတိုင်း ထားကာ XML အဖြစ် မဖတ်ပါ။

Summary သည် database များ (နှင့် `-wal` ဖိုင် အသုံးချခဲ့သော database အရေအတွက်)၊ အသုံးပြုသူများ၊ schema ဗားရှင်းများ၊
အမျိုးအစားအလိုက် notification များ၊ notification ပါသော app များ၊ handler များ၊ push channel များ၊ ပြန်လည်ရယူခဲ့သော
ဖျက်ထားသည့် row များ၊ ရောက်ရှိချိန်များ၏ အပိုင်းအခြား၊ အချိန် တစ်ခုမျှ မပါသော record များနှင့် problem များကို
ရေတွက်သည်။ `-wal` ဖိုင် ပျောက်နေသော၊ ဖတ်မရသော သို့မဟုတ် ပျက်စီးနေသော database ကို ဖော်ပြပြီး ဖတ်နိုင်သလောက် ဖတ်သည်။
Notification database မဟုတ်သော `wpndatabase.db` ဟု အမည်ပေးထားသည့် ဖိုင်ကို ဖော်ပြပြီး ကျော်သွားသည်။ အခြား database
များကို ဆက်လက် ဖတ်သည်။

## ထုတ်ယူမှု field များ { #output-fields }

| Field | အဓိပ္ပာယ်ဖော်ပုံ |
|---|---|
| `SourceFile` | ဖတ်ခဲ့သော database၊ input directory မှ relative path သို့မဟုတ် `-f` ဖြင့်ဆိုလျှင် ၎င်း၏ အမည်။ |
| `User`, `UserSource` | အသုံးပြုသူ- database ၏ path ရှိ profile ဖိုင်တွဲ (`ProfilePath`)။ Profile ဖိုင်တွဲ အပြင်ဘက်ရှိ database အတွက် ဗလာ။ |
| `RecordType` | `Notification`၊ `Handler`၊ `PushChannel` သို့မဟုတ် `TimedNotification`။ |
| `Status` | `Live` သည် လက်ရှိရှိသော အတန်းများဖြစ်ပြီး `Deleted` သည် ဖျက်ပြီး ပြန်လည်ရယူထားသော အတန်းများဖြစ်သည်။ `Uncommitted` သည် commit မလုပ်ထားသော transaction မှ၊ `InvalidWAL` သည် မမှန်ကန်သော log frame မှ လာသည်။ နောက်ဆုံးနှစ်မျိုးကို ထုတ်ပေးသော်လည်း ဖျက်ထားသော အတန်းအရေအတွက်နှင့် `super-timeline` တွင် မထည့်ပါ။ |
| `ArrivalTime`, `ExpiryTime` | Notification ရောက်ရှိခဲ့သည့်အချိန်နှင့် သက်တမ်းကုန်မည့်အချိန် (UTC)။ |
| `NotificationType` | သိမ်းဆည်းထားသည့်အတိုင်း `toast`၊ `tile`၊ `badge`၊ `raw` သို့မဟုတ် `toastCondensed`။ |
| `AppID`, `HandlerType` | Handler ၏ app ID နှင့် အမျိုးအစား- `app:desktop` (desktop program တစ်ခု သို့မဟုတ် ၎င်း register လုပ်ခဲ့သော app ID တစ်ခု)၊ `app:immersive` (package လုပ်ထားသော app တစ်ခု) သို့မဟုတ် `app:system` (Windows component တစ်ခု)။ |
| `Title`, `Body`, `Attribution` | Payload ၏ စာသား- ပထမစာကြောင်း၊ line break များဖြင့် ပေါင်းထားသော ကျန်စာကြောင်းများနှင့် attribution အဖြစ် ထားသော စာသား။ |
| `Launch`, `ActivationType`, `Scenario` | Root element ၏ `launch` argument (toast ကို click လုပ်သည့်အခါ ဖွင့်မည့်အရာ သို့မဟုတ် app သို့ ပေးပို့မည့်အရာ)၊ `activationType` နှင့် `scenario` (ဥပမာ `reminder`၊ `alarm` သို့မဟုတ် `incomingCall`)။ |
| `Template` | Binding တစ်ခုစီ၏ template ကို `, ` ဖြင့် ပေါင်းထားသည်- toast အများစုအတွက် `ToastGeneric` နှင့် tile တစ်ခု၏ အရွယ်အစားများ၊ ဥပမာ `TileSmall, TileMedium, TileWide`။ |
| `ImageSources` | ပုံတိုင်း၏ `src`၊ CSV တွင် ` \| ` ဖြင့် ပေါင်းထားသည်။ |
| `Actions` | ခလုတ် သို့မဟုတ် menu item တစ်ခုစီ၏ `Content`၊ `Args` (၎င်း၏ `arguments`) နှင့် `ActivationType`။ CSV တွင် `content (arguments)` ကို ` \| ` ဖြင့် ပေါင်းထားသည်။ |
| `BadgeValue` | Badge တစ်ခု၏ `value`- နံပါတ်တစ်ခု သို့မဟုတ် glyph အမည်တစ်ခု။ |
| `DisplayTimestamp` | Payload ၏ `displayTimestamp` ကို UTC ဖြင့်၊ သို့မဟုတ် time zone မပါပါက ရေးထားသည့်အတိုင်း။ |
| `Tag`, `Group` | Notification အတွက် app ၏ tag နှင့် group၊ သိမ်းဆည်းထားသည့်အတိုင်း။ Tag နှင့် group တူသော notification အသစ်တစ်ခုသည် အဟောင်းကို အစားထိုးသည်။ |
| `NotificationData` | Payload ၏ `{placeholders}` ထဲသို့ bind လုပ်ထားသော value များ၊ key အလိုက်။ |
| `ExpiresOnReboot` | နောက်တစ်ကြိမ် boot တွင် notification ကို ဖယ်ရှားမည် ဟုတ်/မဟုတ်။ |
| `BootTime` | `BootId`- notification ရောက်ရှိခဲ့သည့် boot ၏ စတင်ချိန် (UTC)။ |
| `HandlerCreatedTime`, `HandlerModifiedTime` | Handler row ကို ဖန်တီးခဲ့သည့်အချိန်နှင့် နောက်ဆုံး ပြောင်းလဲခဲ့သည့်အချိန် (UTC)။ Notification နှင့် channel record များတွင် ၎င်းတို့သည် ထို record ၏ handler ကို ဖော်ပြသည်။ |
| `NotificationCount` | Handler record များတွင်- handler ၏ live notification များ။ |
| `HandlerSettings`, `HandlerAssets` | Handler record များတွင်- handler ၏ `HandlerSettings` နှင့် `HandlerAssets` row များ၊ key အလိုက်။ |
| `WNSID`, `ParentID` | Handler ၏ `WNSId` (နမူနာများတွင် desktop program အတွက် `NonImmersivePackage`၊ Windows component အတွက် `System` သို့မဟုတ် package အမည်တစ်ခု၊ package လုပ်ထားသော app များအတွက် ဗလာ) နှင့် `ParentId`။ |
| `ChannelID`, `ChannelURI` | Push channel ၏ ID နှင့် URI။ |
| `ChannelCreatedTime`, `ChannelExpiryTime` | Push channel ကို ဖွင့်ခဲ့သည့်အချိန်နှင့် ၎င်း သက်တမ်းကုန်မည့်အချိန် (UTC)။ |
| `URL` | Timed notification တစ်ခု၏ `Url`။ |
| `NotificationID`, `Order` | Notification ၏ `Id` (Windows က condense လုပ်သည့်အခါ ထိန်းသိမ်းထားသည်) နှင့် row ၏ key ဖြစ်သော `Order` (row အသစ်တစ်ခုစီအတွက် အသစ်တစ်ခု)။ |
| `HandlerID` | Handler ၏ `RecordId`။ |
| `ActivityID` | Notification ၏ `ActivityId` GUID၊ သုည အားလုံး ဖြစ်ပါက ဗလာ။ |
| `PayloadType`, `DataVersion` | သိမ်းဆည်းထားသည့်အတိုင်း။ |
| `TransientTable` | Notification ၏ `TransientTable` row များ၊ object များအဖြစ်။ |
| `Payload` | သိမ်းဆည်းထားသည့်အတိုင်း payload- XML စာသား၊ byte order mark ပါသော UTF-16 စာသားကို decode လုပ်ထားသည်၊ သို့မဟုတ် အခြား byte များအတွက် hexadecimal ဂဏန်းများ။ |
| `OtherColumns` | အဓိပ္ပာယ်ဖော်ခြင်း မပြုထားသော row ၏ column များ၊ ၎င်းတို့၏ value များနှင့်အတူ (ဥပမာ handler ၏ `WNFEventName` နှင့် `ContainerSid`၊ push channel ၏ `DeviceVersion` နှင့် timed notification ၏ `TimerEventId` နှင့် `WnfStateName`)။ |
| `Confidence`, `RecoveredFrom`, `LostColumns` | ပြန်လည်ရယူထားသော row အတွက်- ၎င်း၏ table နှင့် ကိုက်ညီမှု မည်မျှ သေချာသည်၊ ၎င်း၏ record ကို တွေ့ရှိခဲ့သည့်နေရာ (page၊ offset၊ free space သို့မဟုတ် `-wal` frame ဟောင်း) နှင့် value များ ပျောက်ဆုံးသွားသော column များ။ |
| `Problems` | Decode မလုပ်နိုင်ခဲ့သော value များ၊ အချိန်မဟုတ်သော အချိန်များ၊ payload ပျက်စီးမှု၊ ပျောက်နေသော handler များနှင့် အခြား ပျက်စီးမှုများ။ ဖုံးကွယ်မထားပါနှင့်။ |

`ArrivalTime`၊ `ExpiryTime`၊ `BootTime` နှင့် push channel အချိန်များကို FILETIME အဖြစ် သိမ်းဆည်းထားပြီး ၎င်းတို့၏
100-nanosecond တိကျမှုဖြင့် UTC ဖြင့် ရေးသည်။ Handler တစ်ခု၏ အချိန်များကို SQLite က UTC ဖြင့် ရေးသော စာသားအဖြစ်
သိမ်းဆည်းထားသည် (`YYYY-MM-DD HH:MM:SS`)။ သုညသည် သတ်မှတ်မထားကြောင်း ဆိုလိုပြီး field ဗလာ ဖြစ်စေသည်။ အချိန်မဟုတ်သော
value ကို ၎င်း၏ field မှ ချန်လှပ်ထားပြီး `Problems` တွင် ဖော်ပြသည်။

JSON နှင့် JSONL တွင် type ပါသော value များဖြင့် တူညီသော field များ တူညီသော အစီအစဉ်အတိုင်း ပါဝင်သည်- နံပါတ်များသည်
နံပါတ်အဖြစ် ကျန်ပြီး `ExpiresOnReboot` သည် `true` သို့မဟုတ် `false` ဖြစ်ကာ ပျောက်နေသော value များသည် `null` ဖြစ်သည်။
`ImageSources`၊ `Actions`၊ `TransientTable` နှင့် `LostColumns` တို့သည် list များ ဖြစ်ပြီး `NotificationData`၊
`HandlerSettings`၊ `HandlerAssets` နှင့် `OtherColumns` တို့သည် key များကို သိမ်းဆည်းထားသည့်အတိုင်း ထားသော object များ
ဖြစ်သည်။

## Timeline အပြုအမူ { #timeline-behavior }

`auto-parse` သည် record များကို `Communication/Notifications.csv` (သို့မဟုတ် `.json`/`.jsonl`) အဖြစ် သိမ်းဆည်းပြီး
ပေါင်းစပ်ထားသော `-j` timeline ထဲသို့ ထည့်သည်။ `super-timeline` သည် သတ်မှတ်ထားသော အချိန်တစ်ခုစီအတွက် event တစ်ခုစီ
ဖန်တီးသည်-

| Record | Field | Event |
|---|---|---|
| `Notification` | `ArrivalTime` | `Windows notification arrived (<type>)` |
| `Notification` | `ExpiryTime` | `Windows notification expiration (<type>, scheduled removal)` |
| `Handler` | `HandlerCreatedTime` | `Windows notification handler created (app registered for notifications)` |
| `Handler` | `HandlerModifiedTime` | `Windows notification handler last modified` (ဖန်တီးချိန်နှင့် ကွဲပြားသည့်အခါမှသာ) |
| `PushChannel` | `ChannelCreatedTime` | `Windows push notification channel created` |
| `PushChannel` | `ChannelExpiryTime` | `Windows push notification channel expiration (scheduled)` |

`<type>` သည် notification အမျိုးအစား ဖြစ်သည်။ ရောက်ရှိချိန်သည် `recorded_activity`၊ handler ၏ ဖန်တီးမှုနှင့် နောက်ဆုံး
ပြောင်းလဲမှုနှင့် channel ၏ ဖန်တီးမှုတို့သည် `activity_metadata`၊ သက်တမ်းကုန်ချိန်များသည် `configuration_metadata`
ဖြစ်ပြီး ၎င်းတို့သည် ဖြစ်ပျက်ခဲ့သည့် မည်သည့်အရာကိုမျှ မဖော်ပြသော စီစဉ်ထားသည့် အချိန်များ ဖြစ်သည်။ Event ၏ path သည် app
ID ဖြစ်သည်။ Handler တစ်ခု၏ အချိန်များသည် notification တစ်ခုစီတွင် မဟုတ်ဘဲ ၎င်း၏ ကိုယ်ပိုင် record ပေါ်တွင် တစ်ကြိမ်သာ
ပေါ်သည်။ `BootTime` နှင့် `DisplayTimestamp` တို့သည် event မဖန်တီးပါ။ အချိန် တစ်ခုမျှ မပါသော record သည် parse
လုပ်ထားသော output ထဲတွင် ကျန်ရှိပြီး အချိန်မပါသော record အဖြစ် ရေတွက်သည်။

## စုံစမ်းစစ်ဆေးမှု ဗျူဟာ { #investigation-strategy }

1. `Handler` record များကို စာရင်းပြုစုပါ- မည်သည့် app များကို notification များအတွက် register လုပ်ထားခဲ့ပြီး
   မည်သည့်အချိန်ကတည်းကနည်း။ မမျှော်လင့်ထားသော desktop program သို့မဟုတ် စိတ်ကူးယဉ်ထားပုံရသော app ID တစ်ခုကို ပိုမို
   အနီးကပ် စစ်ဆေးသင့်သည်။
2. `Notification` record များကို `ArrivalTime` အလိုက် ဖတ်ပါ- chat နှင့် mail preview များ၊ လုံခြုံရေး product ၏ alert
   များ၊ ဘရောက်ဇာ notification များ၊ reminder များနှင့် toast များက ဖွင့်မည့် launch argument များ။
3. ထိုအချိန်မှစ၍ ဖယ်ရှားခဲ့သော notification များအတွက် `Status` `Deleted` row များကို၊ toast များစွာ ပေးပို့ခဲ့သော app
   များအတွက် `toastCondensed` row များကို စစ်ဆေးပါ။
4. `ExpiryTime` ကို စုဆောင်းချိန်နှင့် နှိုင်းယှဉ်ပါ- table တွင် သက်တမ်းမကုန်သေးသော သို့မဟုတ် မဖယ်ရှားရသေးသော
   notification များနှင့် app တစ်ခုလျှင် နောက်ဆုံး notification များသာ ပါဝင်သည်။
5. App များ၏ ကိုယ်ပိုင် ဒေတာ၊ [SRUM](srum.md) ၏ push notification table၊ event log များနှင့် `AppID` တွင် ဖော်ပြထားသော
   program များအတွက် [Prefetch](prefetch.md) တို့ဖြင့် အတည်ပြုပါ။

## စမ်းသပ်ထားသော ဗားရှင်းများ { #tested-versions }

စမ်းသပ်မှုများသည် Plaso ၏ အများသုံး Windows 10 database (schema ဗားရှင်း 7) နှင့် စမ်းသပ်မှုများအတွက် ပြုလုပ်ထားသော
database များကို အသုံးပြုသည်။ ၎င်းတို့အနက် နှစ်ခုသည် PowerShell မှ app ID သုံးခုဖြင့် ထုတ်ခဲ့သော စိတ်ကူးယဉ် toast
များအတွက် Windows 11 build 26300 (schema ဗားရှင်း 8) က lab VM ပေါ်တွင် သိမ်းဆည်းခဲ့သော row များကို
ပြန်လည်ပြုလုပ်ထားသည်- တစ်ခုတွင် ပြောင်းလဲမှုများ `-wal` ဖိုင်ထဲတွင် ရှိနေဆဲ ဖြစ်ပြီး နောက်တစ်ခုသည် condense လုပ်ခြင်း၊
ဖယ်ရှားခြင်းများနှင့် checkpoint တစ်ခုအပြီး ဖြစ်သည်။ Synthetic database များတွင် notification အမျိုးအစားတိုင်း၊
ပုံမှန်မဟုတ်သော value များနှင့် ပျက်စီးနေသော payload များ၊ rollback လုပ်ထားသော transaction တစ်ခု၊ column အနည်းဆုံးသာ
ပါသော table တစ်ခုနှင့် အခြား program တစ်ခု၏ database ပါဝင်သည်။ စမ်းသပ်မှုများသည် page များကို ပျက်စီးစေခြင်း၊
ဖိုင်များကို ဖြတ်တောက်ခြင်းနှင့် log များကို ချိုးဖျက်ခြင်းတို့ကိုလည်း ပြုလုပ်သည်။ ရလဒ်များကို Python ၏ `sqlite3`
module နှင့် ElementTree ဖြင့် သီးခြားလွတ်လပ်စွာ ဖတ်ရှုမှု၊ `-wal` ဖိုင်တစ်ခုစီ၏ commit လုပ်ထားသော state တိုင်းနှင့်
Plaso ၏ test value များနှင့် နှိုင်းယှဉ်စစ်ဆေးခဲ့ပြီး lab VM ပေါ်တွင် toast များ ထုတ်ခဲ့သည့်အချိန်များနှင့် boot
အချိန်တို့နှင့်လည်း နှိုင်းယှဉ်ခဲ့သည်။

## နောက်ထပ် အသေးစိတ်များ { #further-details }

- [Microsoft — Tile, toast and badge schemas](https://learn.microsoft.com/en-us/uwp/schemas/tiles/tiles-xml-schema-portal)
- [Microsoft — Toast schema](https://learn.microsoft.com/en-us/uwp/schemas/tiles/toastschema/schema-root)
- [Microsoft — App notification content schema](https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/app-notifications-schema)
- [Microsoft — Toast progress bar and data binding](https://learn.microsoft.com/en-us/windows/apps/design/shell/tiles-and-notifications/toast-progress-bar)
- [Microsoft — ToastNotification.ExpirationTime](https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotification.expirationtime)
- [Microsoft — Windows Push Notification Services (WNS) overview](https://learn.microsoft.com/en-us/windows/apps/design/shell/tiles-and-notifications/windows-push-notification-services--wns--overview)
- [SQLite — Write-Ahead Logging](https://www.sqlite.org/wal.html)
- [Plaso — Windows push notification parser](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_push_notification.py)
- [Velociraptor — SQLiteHunter notification service definition](https://github.com/Velocidex/SQLiteHunter/blob/master/definitions/Windows_Notification_Service.yaml)
- [Velociraptor — Windows.Forensics.NotificationsDatabase](https://github.com/Velocidex/velociraptor-docs/blob/master/content/exchange/artifacts/Windows.Forensics.NotificationsDatabase.yaml)
