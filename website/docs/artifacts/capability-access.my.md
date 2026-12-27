# Capability Access Manager (CapabilityAccessManager.db) { #capability-access-manager-capabilityaccessmanagerdb }

## Database များတွင် မှတ်တမ်းတင်ထားသည့်အရာ { #what-the-databases-record }

Windows ၏ privacy setting များက camera၊ microphone၊ တည်နေရာနှင့် အခြား အရေးကြီးသော capability များကို မည်သည့် app
များ အသုံးပြုခွင့်ရှိသည်ကို ဆုံးဖြတ်သည်။ Capability Access Manager ဝန်ဆောင်မှု (`camsvc`) သည် ထို setting များကို
အကောင်အထည်ဖော်ပြီး မကြာသေးမီ Windows 11 ဗားရှင်းများတွင် အသုံးပြုမှုတိုင်းကို SQLite database တစ်ခုတွင်
မှတ်တမ်းတင်သည်-

- **`CapabilityAccessManager.db`** တွင် capability အသုံးပြုမှုတစ်ခုလျှင် row တစ်ခု ရှိသည်- packaged app တစ်ခု
  (`PackagedUsageHistory`၊ ၎င်း၏ package family name နှင့်အတူ) သို့မဟုတ် desktop program တစ်ခု
  (`NonPackagedUsageHistory`၊ ၎င်း၏ path၊ file description နှင့် ဖိုင်၏ SHA-1 တို့နှင့်အတူ) ၏ အသုံးပြုမှုကို
  အသုံးပြုသူ၏ SID၊ စတင်ချိန်နှင့် ရပ်တန့်ချိန်တို့နှင့်အတူ ထားသည်။ Capability ကို လူတိုင်းအတွက် ပိတ်ထားစဉ် ၎င်းကို
  တောင်းဆိုခဲ့သော program များ (`NonPackagedGlobalPromptHistory`၊ `PackagedGlobalPromptHistory`) နှင့် program path
  တစ်ခုစီအတွက် တွေ့ရှိခဲ့သော file ID နှင့် program ID များ (`NonPackagedIdentityRelationship`) ကိုလည်း ထားသည်။
  အခြား value တိုင်းသည် lookup table တစ်ခု (`Capabilities`၊ `BinaryFullPaths`၊ `Users`၊ `AppNames` နှင့် အခြား)
  ထဲတွင် ရှိပြီး row များတွင် ID များသာ ပါသည်။
- **`CapabilityConsentStorage.db`** တွင် privacy setting များ ရှိသည်- ကွန်ပျူတာတစ်ခုလုံးအတွက် switch
  (`SystemGlobal`)၊ အသုံးပြုသူတစ်ဦးစီ၏ switch (`UserGlobal`)၊ desktop app များအတွက် အသုံးပြုသူတစ်ဦးစီ၏ switch
  (`ClassicGlobal`) နှင့် packaged app တစ်ခုစီအတွက် အသုံးပြုသူတစ်ဦးစီ၏ setting (`App`)။

Lab VM (Windows 11 build 26300) ပေါ်တွင် Windows သည် အသုံးပြုမှု ရပ်တန့်သည့်အခါမှသာ usage row ကို ရေးခဲ့ပြီး
အသုံးပြုမှုတစ်ခုလျှင် row တစ်ခု ရေးခဲ့သည်- တည်နေရာကို နှစ်ကြိမ် အသုံးပြုခဲ့သော program တစ်ခုတွင် row နှစ်ခု
ရှိခဲ့သည်။ Database ကို ကူးယူချိန်တွင် ဆက်လက်ဖြစ်ပေါ်နေဆဲ အသုံးပြုမှုသည် ၎င်းထဲတွင် မပါပါ။

<span class="evidence-strength">အကောင်းဆုံး ကောက်ချက်:</span> ဤ path ရှိ program သို့မဟုတ် packaged app သည်
အသုံးပြုသူ၏ SID အောက်တွင် စတင်ချိန်နှင့် ရပ်တန့်ချိန်ကြား capability ကို အသုံးပြုခဲ့သည်။ Program က camera၊
microphone သို့မဟုတ် တည်နေရာဖြင့် ဘာလုပ်ခဲ့သည်ကိုလည်းကောင်း၊ keyboard ရှေ့တွင် မည်သူ ရှိခဲ့သည်ကိုလည်းကောင်း row
က မဖော်ပြပါ။

### Registry ၏ ConsentStore key များ { #the-registrys-consentstore-keys }

တူညီသော setting များသည် registry ထဲတွင်လည်း
`Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\<capability>` အောက်၌ ရှိသည်-
ကွန်ပျူတာတစ်ခုလုံးအတွက် `HKLM` တွင် ရှိပြီး အသုံးပြုသူ၏ switch အတွက် အသုံးပြုသူတစ်ဦးစီ၏ `NTUSER.DAT` တွင် ရှိပြီး
ထိုအောက်တွင် desktop app များအတွက် `NonPackaged` subkey နှင့် package family တစ်ခုလျှင် subkey တစ်ခု ရှိသည်။
၎င်းတို့၏ `Value` သည် `Allow`၊ `Deny` သို့မဟုတ် `Prompt` ဖြစ်ပြီး database ၏ 1၊ 2 နှင့် 3 နှင့် ညီသည်။ Database
မပေါ်မီက Windows သည် app တစ်ခုစီ၏ နောက်ဆုံး အသုံးပြုမှုကိုသာ ထိုနေရာတွင် ထားခဲ့သည်- package family တစ်ခုလျှင်
သို့မဟုတ် desktop program path တစ်ခုလျှင် (`\` အစား `#` ဖြင့်) subkey တစ်ခု၏ `LastUsedTimeStart` နှင့်
`LastUsedTimeStop` value များတွင် FILETIME များအဖြစ် ထားခဲ့သည်။

`parse-sqlite capability-access` သည် `ConsentStore` key များကို မဖတ်ပါ။ ၎င်းတို့ကို
[`parse-registry read`](registry.md) ဖြင့် ဖတ်ပါ-

```bash
juntei parse-registry read -f NTUSER.DAT --key-regex 'CapabilityAccessManager\\ConsentStore' \
  --qword-as-filetime -o consentstore.csv
```

## တည်နေရာနှင့် စုဆောင်းခြင်း { #location-and-collection }

```text
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db-wal
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db-shm
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db-wal
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db-shm
```

ကွန်ပျူတာ၏ အသုံးပြုသူအားလုံးကို database တစ်စုံတည်းက ထိန်းထားသည်။ ၎င်းတို့သည် SQLite ၏ write-ahead log (WAL)
mode ဖြင့် ရှိပြီး ဝန်ဆောင်မှုက ၎င်းတို့ကို ဖွင့်ထားသည်။ Lab VM ပေါ်တွင် စမ်းသပ်မှု၏ row တိုင်းသည်
`CapabilityAccessManager.db-wal` ထဲတွင်သာ ရှိခဲ့သည်- ၎င်းမပါဘဲ database ဖိုင်၏ table များသည် ဗလာ ဖြစ်နေခဲ့သည်။
`-wal` ဖိုင်များကို အမြဲ စုဆောင်းပါ။ `-shm` ဖိုင်များသည် log ၏ index တစ်ခုသာ ဖြစ်ပြီး မလိုအပ်ပါ။ ဝန်ဆောင်မှုက
ဖိုင်များကို ဖွင့်ထားသောကြောင့် ၎င်းတို့ကို volume shadow copy မှ သို့မဟုတ် lock ချထားသော ဖိုင်များကို ဖတ်နိုင်သည့်
collector ဖြင့် ကူးယူပါ။ Directory input နှင့် `auto-parse` သည် မည်သည့်အဆင့်တွင်မဆို ရှိသော database နှစ်ခုလုံးကို
၎င်းတို့ဘေးရှိ ဖိုင်များနှင့်အတူ ဖတ်သည်။ Database တစ်ခုတည်းအတွက် `-f` ကို အသုံးပြုပါ။

## စိစစ်သူများ သတိပြုရန် { #analyst-cautions }

- အချိန်များသည် UTC ဖြင့် FILETIME များ ဖြစ်သည်။ `StartTime` သည် အသုံးပြုမှု စတင်ခဲ့သည့်အချိန်၊ `StopTime` သည်
  ရပ်တန့်ခဲ့သည့်အချိန် ဖြစ်ပြီး `DurationSeconds` သည် ၎င်းတို့၏ ခြားနားချက် ဖြစ်သည်။ စတင်ချိန်ထက် စောသော
  ရပ်တန့်ချိန်ကို ထိန်းထားပြီး `Problems` တွင် ဖော်ပြသည်။
- အသုံးပြုမှု ရပ်တန့်သည့်အခါ row ကို ရေးသည်။ ကွန်ပျူတာကို စုဆောင်းချိန်တွင် record လုပ်နေဆဲ program တစ်ခုတွင်
  ထိုအသုံးပြုမှုအတွက် row မရှိပါ။ ရုတ်တရက် ရပ်သွားသော program တစ်ခုတွင်လည်း row မရှိနိုင်ပါ။
- `AccessBlocked` 1 သည် setting များက ပိတ်ဆို့ခဲ့သော အသုံးပြုမှုကို အမှတ်အသားပြုသည်- စမ်းသပ်မှုများတွင် ထိုသို့သော
  row တွင် ရပ်တန့်ချိန်သာ ရှိပြီး ကြာချိန် မရှိပါ။
- ဝန်ဆောင်မှုတစ်ခု၏ အသုံးပြုမှုကဲ့သို့ SYSTEM အဖြစ် အသုံးပြုမှုတွင် lab VM ၏ database ၌ `UserSid` 0 ရှိသောကြောင့်
  ၎င်း၏ record တွင် user SID မပါပါ။ Windows က ဝန်ဆောင်မှု၏ အမည်ကို ရေးခဲ့ပါက ၎င်းသည် `ServiceName` တွင် ရှိသည်။
  Well-known SID များကို `User` တွင် အမည်ဖော်ပြသည်။ Local သို့မဟုတ် domain account ၏ SID ကိုမူ database တွင်
  အမည် မပါသောကြောင့် အမည်သို့ resolve မလုပ်ပါ။
- `AppName` သည် Windows က ဖိုင်မှ ဖတ်ခဲ့သည့်အတိုင်း program ၏ file description ဖြစ်သည်- အမည်ပြောင်းထားသော သို့မဟုတ်
  အတုလုပ်ထားသော ဖိုင်တွင် ၎င်းကို ပြောင်းထားနိုင်သည်။ `SHA1` (`FileID` မှ) သည် run ခဲ့သော ဖိုင်ကို
  ခွဲခြားဖော်ပြသည်။
- Global prompt row သည် capability ကို လူတိုင်းအတွက် ပိတ်ထားစဉ် program က တောင်းဆိုခဲ့ကြောင်း ဆိုလိုသည်။ Lab VM
  ပေါ်တွင် ကွန်ပျူတာတစ်ခုလုံးအတွက် တည်နေရာကို ပိတ်ထားစဉ် တောင်းဆိုမှုတစ်ခုက `ShownTime` မပါသော row ကို ရေးခဲ့သည်-
  prompt ကို မပြခဲ့ပါ။
- Desktop app များကို ငြင်းပယ်ထားသော်လည်း program က ဆက်လက် တောင်းဆိုနိုင်ခဲ့သည်- lab VM ပေါ်တွင် တောင်းဆိုမှုသည်
  program ၏ string များကိုသာ lookup table များထဲသို့ ရေးခဲ့ပြီး usage သို့မဟုတ် prompt row မရှိခဲ့ပါ။
- `Label`၊ `Context`၊ `AccessGUID` နှင့် `ProgramID` တို့ကို သိမ်းဆည်းထားသည့်အတိုင်း ထိန်းထားသည်။ ၎င်းတို့၏
  အဓိပ္ပာယ်ကို မှတ်တမ်းပြုထားခြင်း မရှိပါ။ Lab VM ၏ အသုံးပြုမှုများအတွက် ၎င်းတို့သည် 0 ဖြစ်ခဲ့သည်။ `ProgramID`
  သည် Amcache ၏ program ID များ၏ ပုံစံ ရှိသည်။
- အမည်သည် `WithConsentID` နှင့် `ShowGlobalPrompts` ဖြင့် ဆုံးသော table များသည် lab VM ပေါ်တွင် ဗလာ ဖြစ်ခဲ့သည်-
  ၎င်းတို့၏ value များကို scope သို့မဟုတ် setting အမည် မပါဘဲ နံပါတ်များအဖြစ် ထိန်းထားသည်။
- `-wal` ဖိုင်သည် page ဗားရှင်းဟောင်းများကို ထိန်းသိမ်းထားသည်။ ထိုနေရာ သို့မဟုတ် free space တွင် ကျန်ရှိနေသော
  ဖျက်ထားသည့် row များကို `Status` `Deleted`၊ confidence တစ်ခုနှင့် ၎င်းတို့ကို တွေ့ရှိခဲ့သည့်နေရာတို့ဖြင့်
  ပြန်လည်ရယူသည်။ Table များထဲတွင် ရှိနေဆဲ row များ၏ ယခင် ဗားရှင်းများ (ပြောင်းလဲမီက setting ကဲ့သို့) ကို
  မရေးပါ။ Table က မထိန်းနိုင်သော value များ ပါသည့် carve လုပ်ထားသော record များ (table ၏ ပုံသဏ္ဌာန်မှ
  ပြန်လည်တည်ဆောက်ထားသည်) ကို ချန်လှပ်ထားပြီး database ၏ problem များတွင် ရေတွက်သည်။

## Juntei ဖြင့် ခွဲခြမ်းစိတ်ဖြာခြင်း { #parse-with-juntei }

```text
Usage: juntei parse-sqlite capability-access <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for CapabilityAccessManager.db and
                         CapabilityConsentStorage.db
  -f, --file <FILE>      File path to one of the databases (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite capability-access -d CapabilityAccessManager -o capability-access.csv
juntei parse-sqlite capability-access -f CapabilityAccessManager.db -t jsonl \
  | jq 'select(.RecordType == "Usage") | {StartTime, StopTime, Capability, BinaryPath, PackageFamilyName, UserSID}'
```

မူလဖိုင်ပုံစံမှာ CSV ဖြစ်သည်။ `-t csv`၊ `-t json` သို့မဟုတ် `-t jsonl` ပါပြီး `-o` မပါလျှင် record များကို stdout
သို့ ရေးသည်။ ရွေးချယ်စရာနှစ်ခုလုံး မပါလျှင် အနှစ်ချုပ်သာ ပြသည်။ ရှိပြီးသား output ကို ထပ်ရေးရန် `-C` ထည့်ပါ။ `-C`
ပါသော်လည်း output ကို database များ သို့မဟုတ် ၎င်းတို့၏ `-wal` သို့မဟုတ် `-shm` ဖိုင်များပေါ်သို့ ဘယ်တော့မှ
ထပ်မရေးပါ။

Juntei သည် database များကို SQLite မလိုဘဲ၊ ပြောင်းလဲခြင်းမရှိဘဲ ဖတ်ပြီး SQLite လုပ်သကဲ့သို့ `-wal` ဖိုင်တစ်ခုစီရှိ
commit လုပ်ပြီးသော frame များကို အသုံးချသည်။ ၎င်းသည် usage၊ prompt နှင့် identity row တစ်ခုလျှင်နှင့် setting
တစ်ခုလျှင် record တစ်ခုစီကို ID တိုင်းအား ၎င်း၏ lookup table ရှိ value ဖြင့် အစားထိုးကာ ရေးပြီး ထို့နောက်
ပြန်လည်ရယူထားသော ဖျက်ထားသည့် row များကို ရေးသည်။ Table များနှင့် column များကို အမည်ဖြင့် ရှာဖွေသောကြောင့်
schema ဟောင်း (`Context` နှင့် `BinaryName` column များ၊ `PackagedGlobalPromptHistory` နှင့် `BinaryNames` table
များ မပါသော) ကိုလည်း ဖတ်နိုင်သည်။ အဓိပ္ပာယ်ဖော်ခြင်း မပြုသော column များသည် ၎င်းတို့၏ value များကို
`OtherColumns` တွင် ထိန်းသိမ်းထားသည်။

Summary သည် database များ (နှင့် `-wal` ဖိုင် အသုံးချခဲ့သော database အရေအတွက်)၊ အသုံးပြုမှုများ၊ capability
အလိုက် အသုံးပြုမှုများ၊ app နှင့် program များ၊ user SID များ၊ ပိတ်ဆို့ခံရသော အသုံးပြုမှုများ၊ usage အချိန်များ၏
အပိုင်းအခြား၊ prompt နှင့် identity row များ၊ setting များ၊ ပြန်လည်ရယူခဲ့သော ဖျက်ထားသည့် row များ၊ commit
မလုပ်ထားသော သို့မဟုတ် မမှန်ကန်သော log frame များမှ row များနှင့် problem များကို ရေတွက်သည်။ `-wal` ဖိုင်
ပျောက်နေသော၊ ဖတ်မရသော သို့မဟုတ် ပျက်စီးနေသော database ကို ဖော်ပြပြီး ဖတ်နိုင်သလောက် ဖတ်သည်။ ထိုအမည်များထဲမှ
တစ်ခု ရှိသော်လည်း ထိုကဲ့သို့ database မဟုတ်သော ဖိုင်ကို ဖော်ပြပြီး ကျော်သွားသည်။ အခြားဖိုင်များကို ဆက်လက် ဖတ်သည်။

## ထုတ်ယူမှု field များ { #output-fields }

| Field | အဓိပ္ပာယ်ဖော်ပုံ |
|---|---|
| `SourceFile` | ဖတ်ခဲ့သော database၊ input directory မှ relative path သို့မဟုတ် `-f` ဖြင့်ဆိုလျှင် ၎င်း၏ အမည်။ |
| `RecordType` | `Usage` (capability အသုံးပြုမှု)၊ `GlobalPrompt` (capability ကို လူတိုင်းအတွက် ပိတ်ထားစဉ် တောင်းဆိုမှု)၊ `Identity` (program path တစ်ခု၏ file ID နှင့် program ID များ) သို့မဟုတ် `Consent` (privacy setting)။ |
| `Table` | Row ပါဝင်သော table။ |
| `Status` | `Live` သည် လက်ရှိရှိသော အတန်းများဖြစ်ပြီး `Deleted` သည် ဖျက်ပြီး ပြန်လည်ရယူထားသော အတန်းများဖြစ်သည်။ `Uncommitted` သည် commit မလုပ်ထားသော transaction မှ၊ `InvalidWAL` သည် မမှန်ကန်သော log frame မှ လာသည်။ နောက်ဆုံးနှစ်မျိုးကို ထုတ်ပေးသော်လည်း ဖျက်ထားသော အတန်းအရေအတွက်နှင့် `super-timeline` တွင် မထည့်ပါ။ |
| `StartTime`, `StopTime` | အသုံးပြုမှု စတင်ခဲ့ပြီး ရပ်တန့်ခဲ့သည့်အချိန် (UTC)၊ `LastUsedTimeStart` နှင့် `LastUsedTimeStop` မှ။ 0 ဖြစ်ပါက ဗလာ။ |
| `DurationSeconds` | နှစ်ခုလုံး သတ်မှတ်ထားပြီး ရပ်တန့်ချိန်သည် စတင်ချိန်ထက် မစောသည့်အခါ `StopTime` နုတ် `StartTime`၊ စက္ကန့်ဖြင့်။ |
| `ShownTime` | Prompt row တစ်ခု၏ `ShownTime` (UTC)- prompt ကို ပြခဲ့သည့်အချိန်။ 0 ဖြစ်ပါက ဗလာ (prompt မပြခဲ့ပါ)။ |
| `LastObservedTime` | Identity row တစ်ခု၏ `LastObservedTime` (UTC)။ |
| `Capability` | Windows ခေါ်သည့်အတိုင်း capability- `webcam`၊ `microphone`၊ `location`၊ `humanPresence`၊ `systemAIModels` နှင့် အခြား။ |
| `AppType` | `Packaged` (packaged app) သို့မဟုတ် `NonPackaged` (desktop program)။ |
| `PackageFamilyName` | Packaged app ၏ package family name။ |
| `BinaryPath`, `BinaryName` | Desktop program ၏ path အပြည့်အစုံ၊ prompt row တွင် program ၏ ဖိုင်အမည်။ |
| `AppName` | App ၏ အမည်- desktop program ၏ file description၊ packaged app ၏ display name။ |
| `ServiceName` | Windows က ရေးခဲ့ပါက capability ကို အသုံးပြုခဲ့သော ဝန်ဆောင်မှု။ |
| `UserSID`, `User`, `UserSource` | သိမ်းဆည်းထားသည့်အတိုင်း အသုံးပြုသူ၏ SID။ `User` သည် well-known SID များကိုသာ အမည်ဖော်ပြသည် (`UserSource` `WellKnownSID`)။ အခြား SID အတွက် ဗလာ။ |
| `AccessBlocked` | Setting များက အသုံးပြုမှုကို ပိတ်ဆို့ခဲ့လျှင် 1၊ မပိတ်ဆို့ခဲ့လျှင် 0။ |
| `Scope`, `Setting`, `SettingValue` | Setting ၏ scope (`System`၊ `User`၊ အသုံးပြုသူ၏ desktop app အားလုံးအတွက် `DesktopApps`၊ packaged app တစ်ခုအတွက် `App`)၊ ၎င်း၏ အမည် (`Allow`၊ `Deny`၊ `Prompt`) နှင့် ၎င်း၏ နံပါတ်။ အခြား နံပါတ်များတွင် အမည် မရှိပါ။ |
| `ConsentID` | `WithConsentID` table များမှ row တစ်ခု၏ consent ID။ |
| `FileID`, `SHA1` | Program ဖိုင်၏ ID (`0000` နောက်တွင် ဖိုင်၏ SHA-1) နှင့် ထို SHA-1။ |
| `ProgramID`, `AccessGUID`, `Label`, `Context` | သိမ်းဆည်းထားသည့်အတိုင်း။ ID column များအတွက် 0 ဖြစ်ပါက ဗလာ။ |
| `RowID` | ၎င်း၏ table ထဲရှိ row ၏ ID။ Setting table များတွင် row ID မရှိပါ။ |
| `OtherColumns` | အဓိပ္ပာယ်ဖော်ခြင်း မပြုထားသော row ၏ column များ၊ ၎င်းတို့၏ value များနှင့်အတူ။ |
| `Confidence`, `RecoveredFrom`, `LostColumns` | ပြန်လည်ရယူထားသော row အတွက်- ၎င်း၏ table နှင့် ကိုက်ညီမှု မည်မျှ သေချာသည်၊ ၎င်း၏ record ကို တွေ့ရှိခဲ့သည့်နေရာ (page၊ offset၊ free space သို့မဟုတ် `-wal` frame ဟောင်း) နှင့် value များ ပျောက်ဆုံးသွားသော column များ။ |
| `Problems` | ၎င်းတို့၏ lookup table ထဲတွင် မရှိသော ID များ၊ အချိန်မဟုတ်သော အချိန်များ၊ စတင်ချိန်ထက် စောသော ရပ်တန့်ချိန်နှင့် ပျက်စီးမှု။ ဖုံးကွယ်မထားပါနှင့်။ |

1980 နောက်ပိုင်း FILETIME မဟုတ်သော အချိန်ကို ၎င်း၏ field မှ ချန်လှပ်ထားပြီး `Problems` တွင် ဖော်ပြသည်။ JSON နှင့်
JSONL တွင် type ပါသော value များဖြင့် တူညီသော field များ တူညီသော အစီအစဉ်အတိုင်း ပါဝင်သည်- နံပါတ်များသည်
နံပါတ်အဖြစ် ကျန်ပြီး ပျောက်နေသော value များသည် `null` ဖြစ်သည်။ `OtherColumns` သည် object တစ်ခု၊ `LostColumns`
သည် list တစ်ခု ဖြစ်သည်။

## Timeline အပြုအမူ { #timeline-behavior }

`auto-parse` သည် record များကို `ProcessExecution/CapabilityAccess.csv` (သို့မဟုတ် `.json`/`.jsonl`) အဖြစ်
သိမ်းဆည်းပြီး ပေါင်းစပ်ထားသော `-j` timeline ထဲသို့ ထည့်သည်။ `super-timeline` သည် အသုံးပြုမှုတစ်ခု၏ အချိန်တစ်ခုစီ
အတွက် event တစ်ခုစီ ဖန်တီးသည်-

| Field | Event |
|---|---|
| `StartTime` | `Capability use started (<capability>)` |
| `StopTime` | `Capability use stopped (<capability>)` |

နှစ်ခုလုံးသည် `recorded_activity` ဖြစ်သည်။ Event ၏ path သည် program path ဖြစ်ပြီး ၎င်းမရှိပါက package family name
ဖြစ်သည်။ ၎င်း၏ user သည် well-known အမည် ဖြစ်ပြီး ၎င်းမရှိပါက SID ဖြစ်သည်။ Prompt၊ identity နှင့် setting record
များသည် parse လုပ်ထားသော output ထဲတွင်သာ ကျန်ရှိသည်။

## စုံစမ်းစစ်ဆေးမှု ဗျူဟာ { #investigation-strategy }

1. `RecordType` `Usage` ကို filter လုပ်ပြီး `StartTime` အလိုက် စီပါ- incident အတွင်း မည်သည့် program များက camera၊
   microphone သို့မဟုတ် တည်နေရာကို မည်မျှကြာကြာ၊ မည်သည့် SID အောက်တွင် အသုံးပြုခဲ့သည်ကို တွေ့ရမည်။
2. ပုံမှန်မဟုတ်သော ဖိုင်တွဲများ (`Users\<name>\AppData`၊ `ProgramData`၊ `Temp`) ရှိ desktop program များနှင့်
   microphone သို့မဟုတ် camera ကို အသုံးပြုနေသော remote access tool များကို ရှာပါ။ `SHA1` ကို Amcache နှင့်
   သိရှိထားသော ဖိုင်များနှင့် တိုက်စစ်ပါ။
3. စုဆောင်းချိန်က setting များအတွက် `Consent` record များကိုလည်းကောင်း၊ access ပိတ်ထားစဉ် တောင်းဆိုခဲ့သော program
   များအတွက် `GlobalPrompt` record များကိုလည်းကောင်း ဖတ်ပါ။
4. `Status` `Deleted` row များကို ကြည့်ပါ- Windows က table များမှ ဖယ်ရှားခဲ့သော ယခင် အသုံးပြုမှုများ ဖြစ်သည်။
5. [Prefetch](prefetch.md)၊ [BAM](bam.md)၊ [Amcache](amcache.md)၊ [SRUM](srum.md) နှင့် process ဖန်တီးမှု event
   များဖြင့် အတည်ပြုပါ။

## စမ်းသပ်ထားသော ဗားရှင်းများ { #tested-versions }

- Windows 11 build 26300 မှ lab VM ၏ database များ (schema ဗားရှင်း 1538 နှင့် 257)- PowerShell နှင့် test program
  တစ်ခုက အသုံးပြုသူအဖြစ်နှင့် SYSTEM အဖြစ် တည်နေရာကို အသုံးပြုမှုများ၊ တည်နေရာကို ပိတ်ထားစဉ် တောင်းဆိုမှုတစ်ခုနှင့်
  registry ၏ `ConsentStore` key များနှင့် တိုက်စစ်ထားသော setting 14 ခု။ Row များကို VM ၏ table definition များဖြင့်
  ပြန်လည်တည်ဆောက်ထားပြီး VM ပေါ်တွင်ကဲ့သို့ အားလုံး `-wal` ဖိုင်များထဲတွင် ရှိသည်။
- Synthetic database များ- table တိုင်း၊ packaged app များ၊ မည်သည့်နေရာကိုမျှ မညွှန်ပြသော reference များ၊
  ပိတ်ဆို့ခံရသော အသုံးပြုမှု၊ ဝန်ဆောင်မှုတစ်ခု၏ အသုံးပြုမှု၊ ဖျက်ထားသော နှင့် commit မလုပ်ထားသော row များ၊ schema
  ဟောင်း (1537) နှင့် ပျက်စီးနေသော၊ ပျောက်နေသော နှင့် အခြားအမျိုးအစား ဖိုင်များ။
- dissect.target ၏ test database (Edge နှင့် Sound Recorder အသုံးပြုမှုများ)၊ local တွင်သာ အသုံးပြုထားသည်- value
  များသည် ၎င်း၏ test နှင့် ကိုက်ညီသည်။

ရလဒ်များကို Python ၏ `sqlite3` module ၏ သီးခြားလွတ်လပ်သော ဖတ်ရှုမှုနှင့် နှိုင်းယှဉ်ခဲ့သည်။
[Parser မှန်ကန်မှု စစ်ဆေးခြင်း](../resources/validation.md#capability-access-manager) ကို ကြည့်ပါ။

## နောက်ထပ် အသေးစိတ်များ { #further-details }

- [Microsoft — Policy CSP: Privacy (the app access settings by capability)](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy)
- [SQLite — Write-Ahead Logging](https://www.sqlite.org/wal.html)
- [dissect.target — Capability Access Manager plugin](https://github.com/fox-it/dissect.target/blob/main/dissect/target/plugins/os/windows/cam.py)
