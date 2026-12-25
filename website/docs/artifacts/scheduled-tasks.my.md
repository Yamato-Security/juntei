# Scheduled task ဖိုင်များ { #scheduled-task-files }

## ဖိုင်များတွင် မှတ်တမ်းတင်သည့်အရာ { #what-the-files-record }

Task Scheduler 2.0 (Windows Vista နှင့် နောက်ပိုင်း) သည် မှတ်ပုံတင်ထားသော task တိုင်းကို `C:\Windows\System32\Tasks`
အောက်တွင် XML ဖိုင်တစ်ခုအဖြစ် ထားသည်။ ဖိုင်၏ အမည်သည် extension မပါသော task ၏ အမည် ဖြစ်ပြီး task ၏ ကိုယ်ပိုင်
ဖိုင်တွဲများနှင့် တူသော ဖိုင်တွဲများထဲတွင် ရှိသည်- `\Microsoft\Windows\Defrag\ScheduledDefrag` ၏ ဖိုင်သည်
`Tasks\Microsoft\Windows\Defrag\ScheduledDefrag` ဖြစ်သည်။ ဖိုင်များသည် byte order mark ပါသော UTF-16LE ဖြစ်သည်။
`schtasks /query /xml` နှင့် Task Scheduler console တို့သည်လည်း တူညီသော XML ကို export လုပ်သည်။

ဖိုင်တစ်ခုစီသည် Microsoft ၏ Task Scheduler schema ကို လိုက်နာသည်-

- **`RegistrationInfo`**- task ၏ URI (၎င်း၏ အမည်)၊ author၊ description၊ မှတ်ပုံတင်သည့် ရက်စွဲ၊ source၊ version၊
  documentation နှင့် security descriptor။
- **`Triggers`**- task စတင်သည့်အချိန်- သတ်မှတ်ထားသော အချိန်တွင်၊ နေ့စဉ်၊ အပတ်စဉ် သို့မဟုတ် လစဉ် schedule အတိုင်း၊
  startup တွင်၊ logon တွင်၊ idle ဖြစ်သည့်အခါ၊ event log event တစ်ခု ဖြစ်ပေါ်သည့်အခါ၊ task ကို မှတ်ပုံတင်သည့်အခါ၊
  session ပြောင်းလဲသည့်အခါ (connect၊ disconnect၊ lock သို့မဟုတ် unlock) နှင့် Windows 8 နှင့် နောက်ပိုင်း၏ built-in
  task များတွင် WNF state ပြောင်းလဲသည့်အခါ။ trigger တစ်ခုစီတွင် ရွေးချယ်နိုင်သော start နှင့် end boundary များ
  (၎င်း active ဖြစ်လာမည့်အချိန်နှင့် သက်တမ်းကုန်မည့်အချိန်)၊ repetition၊ delay များနှင့် time limit ရှိသည်။
- **`Principals`**- task ကို run သည့် account (user သို့မဟုတ် group)၊ ၎င်း၏ logon type နှင့် run level။
- **`Settings`**- task ကို enable လုပ်ထားခြင်း ရှိ/မရှိ၊ hidden ဖြစ်/မဖြစ်၊ ၎င်း၏ time limit၊ idle၊ network၊ power နှင့်
  restart setting များနှင့် အခြားအရာများ။
- **`Actions`**- task က run သည့်အရာ- argument များနှင့် working directory ပါသော program များ၊ COM handler များ (class
  ID နှင့် data) နှင့် system ဟောင်းများတွင် e-mail များနှင့် message box များ။

Windows Vista နှင့် နောက်ပိုင်းတို့သည် Task Scheduler 1.0 interface ဟောင်းမှတစ်ဆင့် မှတ်ပုံတင်သော task တစ်ခုစီအတွက်
(`at.exe` ဖြင့်၊ သို့မဟုတ် installer ဟောင်း သို့မဟုတ် updater အချို့ကဲ့သို့ interface ဟောင်းကို အသုံးပြုသော program
ဖြင့်) task XML အပြင် binary `.job` ဖိုင်ကိုလည်း `C:\Windows\Tasks` တွင် ရေးသည်။ ဖိုင်ကို task ၏ အမည်ဖြင့်
အမည်ပေးထားသည်- `At1.job` သည် task `\At1` ဖြစ်သည်။ format ၏ specification သည် ၎င်းကို ရေးသော version များထဲတွင်
Windows Vista၊ 7၊ 8၊ 8.1 နှင့် 10 ၏ product version များကို ထည့်သွင်းဖော်ပြထားသည်။ Microsoft ၏
[MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18)
၏ section 2.4 သည် format ကို ဖော်ပြထားသည်-

- **fixed-length အပိုင်း** (68 byte)- ဖိုင်ကို ရေးခဲ့သော Windows version (product version)၊ file format version၊
  job ၏ UUID၊ ၎င်း၏ string များနှင့် trigger များ၏ offset များ၊ retry နှင့် idle setting များ၊ priority၊ အများဆုံး
  run ကြာချိန်နှင့် **နောက်ဆုံး run** ၏ exit code၊ status နှင့် အချိန်။
- **variable-length အပိုင်း**- run နေသော instance အရေအတွက်၊ program (application အမည်)၊ ၎င်း၏ parameter များနှင့်
  working directory၊ author၊ comment၊ task ကို ဖန်တီးသော program က သိမ်းထားသော data၊ reserved data (နောက်ဆုံး
  start error)၊ trigger များနှင့် ရွေးချယ်နိုင်သော job signature။ trigger များသည် task ကို တစ်ကြိမ်၊ နေ့စဉ်၊
  အပတ်စဉ်၊ လစဉ် ရက်စွဲအလိုက် သို့မဟုတ် ရက်သတ္တပတ်၏ နေ့အလိုက်၊ idle ဖြစ်သည့်အခါ၊ startup တွင် သို့မဟုတ် logon တွင်
  စတင်စေသည်။ begin date နှင့် start time မှ စတင်ပြီး ရွေးချယ်နိုင်သော end date၊ duration နှင့် repetition interval
  ပါသည်။

<span class="evidence-strength">အကောင်းဆုံး ကောက်ချက်:</span> ဤ definition ပါသော task ကို ကွန်ပျူတာပေါ်တွင်
မှတ်ပုံတင်ခဲ့သည်- ဤ trigger များ fire ဖြစ်သည့်အခါ ဤ action များကို ဤ account ဖြင့် run သည်။ task run ခဲ့/မခဲ့ သို့မဟုတ်
မည်သည့်အချိန်တွင် run ခဲ့သည်ကို task XML က မပြပါ။ နောက်ဆုံး run ချိန် ပါသော `.job` ဖိုင်သည် Task Scheduler service
က task ကို ထို local time တွင် ထို status နှင့် exit code ဖြင့် နောက်ဆုံး စတင်ခဲ့ကြောင်း ပြသည်။ ယခင် run များကို
မထိန်းထားပါ။

## တည်နေရာနှင့် စုဆောင်းခြင်း { #location-and-collection }

```text
C:\Windows\System32\Tasks\<folder>\<task name>
C:\Windows\Tasks\<task name>.job
```

`System32\Tasks` tree တစ်ခုလုံးနှင့် `Windows\Tasks` ၏ `.job` ဖိုင်များကို `SOFTWARE` hive (၎င်း၏ `TaskCache` key တွင်
task တိုင်း၏ registry ဘက်ခြမ်းနှင့် ၎င်း၏ နောက်ဆုံး run ချိန်များ ပါသည်) နှင့်
`Microsoft-Windows-TaskScheduler/Operational` event log တို့နှင့်အတူ စုဆောင်းပါ။ Directory input နှင့် `auto-parse`
သည် `Windows\System32\Tasks` ဖိုင်တွဲ တစ်ခုစီ၏ အောက်ရှိ ဖိုင်တိုင်းနှင့် `Windows\Tasks` ဖိုင်တွဲ တစ်ခုစီထဲတွင်
တိုက်ရိုက်ရှိသော `.job` ဖိုင်များကို ဖတ်သည်။ `Windows\Tasks` ရှိ `SA.DAT` (service ၏ state ဖိုင်)
နှင့် `desktop.ini` တို့သည် task ဖိုင်များ မဟုတ်ပါ။ `-d` ဖိုင်တွဲကိုယ်တိုင်၏ အမည်သည် `Tasks` ဖြစ်သည့်အခါ (ကူးယူထားသော
`Tasks` ဖိုင်တွဲ) ၎င်းထဲရှိ ဖိုင်တိုင်းကို ဖတ်ပြီး task အမည်များသည် ထိုဖိုင်တွဲမှ စတင်သည်။ ၎င်းထဲတွင် တိုက်ရိုက်ရှိသော
`.job` ဖိုင်များကို `.job` ဖိုင်များအဖြစ် ဖတ်သည်။ `-f` သည် မည်သည့်နေရာမှမဆို task ဖိုင်တစ်ခု၊ `.job` ဖိုင်တစ်ခု သို့မဟုတ်
export လုပ်ထားသော XML ဖိုင်တစ်ခုကို ဖတ်သည်။ `Tasks` ဖိုင်တွဲ၏ အပြင်တွင် task ကို ၎င်း၏ URI ဖြင့်၊ `.job` ဖိုင်ကို
`.job` မပါသော ၎င်း၏ ဖိုင်အမည်ဖြင့် (`\At1`) အမည်ပေးသည်။ ဖိုင်တစ်ခုစီကို ၎င်း၏ အကြောင်းအရာအလိုက် ဖတ်သည်- `.job` အမည်ဖြင့် သိမ်းထားသော
task XML ကို XML အဖြစ်၊ အခြားအမည်ဖြင့် ရှိသော `.job` ဖိုင်ကို `.job` ဖိုင်အဖြစ် ဖတ်သည်။

## စိစစ်သူများ သတိပြုရန် { #analyst-cautions }

- **မှတ်ပုံတင်သည့် ရက်စွဲသည် မှတ်ပုံတင်သော program ရေးခဲ့သည့်အတိုင်း ဖြစ်သည်။** `RegistrationInfo/Date` သည် file
  system မှ မဟုတ်ဘဲ XML မှ လာသည်။ console နှင့် `schtasks /create` တို့သည် ပုံမှန်အားဖြင့် မှတ်ပုံတင်ချိန်ကို
  ရေးသော်လည်း installer သို့မဟုတ် တိုက်ခိုက်သူ၏ tool သည် ၎င်းကို ချန်ထားနိုင်သည် သို့မဟုတ် မည်သည့် value ကိုမဆို
  ရေးနိုင်သည်။ built-in task များတွင် Microsoft က ၎င်းတို့ကို ရေးခဲ့သည့်အချိန်မှ ရက်စွဲဟောင်းများ (2005 မှ 2010)
  မကြာခဏ ပါသည်။
- **အချိန်အများစုတွင် offset မပါပါ။** မှတ်ပုံတင်သည့် ရက်စွဲနှင့် trigger boundary များကို XML ရက်စွဲများအဖြစ် ရေးသည်။
  offset မပါလျှင် ၎င်းတို့သည် ကွန်ပျူတာ၏ local time ဖြစ်သည်။ `Z` သည် UTC ကို ဆိုလိုပြီး အချို့တွင် `-08:00` ကဲ့သို့
  offset ပါသည်။ Juntei သည် value တိုင်းကို ရေးထားသည့်အတိုင်း ထိန်းထားပြီး ၎င်း၏ အခြေခံကို `RegistrationTimeZone`
  တွင်လည်းကောင်း၊ boundary တစ်ခုစီ၏ `StartBoundaryTimeZone` သို့မဟုတ် `EndBoundaryTimeZone` တွင်လည်းကောင်း
  (`Local`၊ `UTC` သို့မဟုတ် offset) ဖော်ပြသည်။
- **trigger သည် schedule ဖြစ်ပြီး execution မဟုတ်ပါ။** start boundary သည် trigger တစ်ခု active ဖြစ်လာသည့်
  အချိန်ဖြစ်ပြီး task ကို မှတ်ပုံတင်ခဲ့သည့်အချိန်ထက် အလွန်စောသော သို့မဟုတ် အလွန်နောက်ကျသော အချိန် ဖြစ်နိုင်သည်။
  ၎င်းသည် task run ခဲ့ကြောင်း မပြပါ။ နောက်ဆုံး run ချိန်နှင့် ရလဒ်သည် [TaskCache](taskcache.md) တွင် ရှိသည်။ Task
  Scheduler log သည် run တစ်ခုစီကို မှတ်တမ်းတင်သည် (event 100၊ 102၊ 200 နှင့် 201)။
- **ဖိုင်နှင့် registry တို့ ကွဲလွဲနိုင်သည်။** Task Scheduler သည် task တစ်ခုစီ၏ မိတ္တူကို `TaskCache` တွင် ထားသည်။
  ပြင်ဆင်ခံရခြင်း၊ မပြည့်စုံသော မှတ်ပုံတင်ခြင်း သို့မဟုတ် ပျက်စီးခြင်းနောက်ပိုင်း task တစ်ခုသည် တစ်ဘက်တွင် ရှိပြီး
  အခြားတစ်ဘက်တွင် မရှိခြင်း သို့မဟုတ် ဘက်တစ်ခုစီတွင် မတူညီသော action များ ရှိခြင်း ဖြစ်နိုင်သည်။ နှစ်ခုလုံးကို
  နှိုင်းယှဉ်ပါ- ဤ command နှင့် `parse-registry taskcache` ၏ action row များတွင် `TaskName` နှင့် သုညမှစသော
  `ActionIndex` တူညီစွာ ပါသည်။
- **ဤနေရာရှိ `Hidden` သည် task ၏ setting ဖြစ်သည်။** "Show Hidden Tasks" ကို မရွေးထားလျှင် `Settings/Hidden` သည်
  task ကို console တွင် ဝှက်ထားသည်။ built-in task အများအပြားက ၎င်းကို အသုံးပြုသည်။ TaskCache ၏ `Hidden` သည်
  ကွဲပြားသော အရာဖြစ်သည်- ၎င်းကို ဝှက်ရန် registry entry များကို ပြောင်းလဲထားသော task။
- **အမည်များ၊ author များနှင့် description များသည် free text ဖြစ်သည်။** built-in task များသည်
  `$(@%SystemRoot%\system32\defragsvc.dll,-801)` ကဲ့သို့ resource string များကို အသုံးပြုသည်။ task ကို မှတ်ပုံတင်သူ
  မည်သူမဆို မည်သည့် author ကိုမဆို ရေးနိုင်သောကြောင့် task တစ်ခုသည် Microsoft ၏ task ဖြစ်သည်ဟု ဆိုကာ `\Microsoft\`
  ဖိုင်တွဲထဲတွင် ရှိနေနိုင်သည်။
- **ဖိုင်၏ path မဟုတ်သော URI** သည် ဖိုင်ကို အမည်ပြောင်းခဲ့ကြောင်း သို့မဟုတ် အခြားအမည်ဖြင့် ကူးထည့်ခဲ့ကြောင်း
  ဆိုလိုသည်။ `PathMatchesURI` သည် `false` ဖြစ်ပြီး အနှစ်ချုပ်တွင် ထိုကဲ့သို့ task များကို စာရင်းပြုစုသည်။ အချို့
  built-in task များ၏ URI တွင် ရှေ့ဆုံး backslash မပါပါ။ ၎င်းကို ကွာခြားချက်အဖြစ် မရေတွက်ပါ။
- **account သည် principal ၏ account ဖြစ်သည်။** action များသည် ၎င်းတို့၏ `Context` က အမည်ပေးထားသော principal
  အဖြစ်၊ သို့မဟုတ် `Context` မရှိလျှင် တစ်ခုတည်းသော principal အဖြစ် run သည်။ `User` သည် ထို principal ၏ user
  ဖြစ်ပြီး user မရှိလျှင် ၎င်း၏ group ဖြစ်သည် (`UserSource` က မည်သည့်တစ်ခု ဖြစ်ကြောင်း ဖော်ပြသည်)။ Juntei သည်
  `S-1-5-18` (`NT AUTHORITY\SYSTEM`) နှင့် `S-1-5-4` (`INTERACTIVE`) ကဲ့သို့ well-known SID များကို အမည်ပေးသည်။ အခြား
  SID များကို ရေးထားသည့်အတိုင်း ထားသည်။ `LogonType` `Password` သည် task ကို မှတ်ပုံတင်စဉ် password တစ်ခုကို
  သိမ်းထားခဲ့ကြောင်း ဆိုလိုပြီး `RunLevel` `HighestAvailable` သည် task ကို account ၏ အမြင့်ဆုံး အခွင့်အရေးများဖြင့်
  run သည် (administrator အတွက် elevated)။
- **COM handler action သည် DLL တစ်ခုကို run သည်။** မည်သည့် DLL ဖြစ်ကြောင်း သိရန် ၎င်း၏ class ID ကို `SOFTWARE`
  hive (`Classes\CLSID\{…}\InprocServer32`) တွင် ရှာပါ။
- **E-mail နှင့် message action များသည် ခေတ်မမီတော့ပါ။** Windows 8 နှင့် နောက်ပိုင်းတွင် ၎င်းတို့ကို မပံ့ပိုးတော့ပါ။
  မကြာသေးမီက မှတ်ပုံတင်ခဲ့သော task တွင် ထိုကဲ့သို့ action တစ်ခု ပါခြင်းသည် ပုံမှန်မဟုတ်ပါ။
- **ပျက်စီးမှု ရှိသော်လည်း ဖတ်ပြီးသားအရာကို ထိန်းထားသည်။** ဖြတ်တောက်ခံရသော သို့မဟုတ် XML ပျက်နေသော ဖိုင်သည်
  ပျက်စီးမှုမတိုင်မီ ဖတ်ခဲ့သော value များပါသော record တစ်ခုကို ပေးပြီး ဖတ်ခြင်း မည်သည့်နေရာတွင် ရပ်သွားသည်ကို
  `Problems` က ဖော်ပြသည်။ schema တွင် မပါသော element များနှင့် attribute များကို `UnknownXML` တွင်
  ရေးထားသည့်အတိုင်း ထိန်းထားသည်။ task XML မဟုတ်သော ဖိုင်များ (ဗလာဖိုင်၊ အခြားအမျိုးအစား XML) ကို output တွင်
  မဖတ်ခဲ့သော ဖိုင်များအဖြစ် အမည်ဖော်ပြပြီး အနှစ်ချုပ်တွင် ရေတွက်သည်။

`.job` ဖိုင်များအတွက်-

- **`.job` ဖိုင်သည် နောက်ဆုံး run ကိုသာ ထိန်းထားသည်။** run တစ်ကြိမ်စီသည် `LastRunTime`၊ `ExitCode` နှင့် `Status`
  ကို ထပ်ရေးသည်။ ယခင် run များသည် Task Scheduler event log ၌ ရှိသည်။ တစ်ကြိမ်မျှ မ run ဖူးသော
  task တွင် နောက်ဆုံး run ချိန် မရှိဘဲ status သည် `SCHED_S_TASK_HAS_NOT_RUN` ဖြစ်သည်။
- **နောက်ဆုံး run ချိန်သည် local time ဖြစ်သည်။** ၎င်းသည် time zone မပါသော SYSTEMTIME တစ်ခုဖြစ်ပြီး service က
  ရေးခဲ့သည့်အချိန်၏ ကွန်ပျူတာ local time ဖြစ်သည်။ `LastRunTimeZone` သည် `Local` ဖြစ်သည်။ ၎င်းကို မပြောင်းမီ ထိုရက်စွဲ
  အတွက် ကွန်ပျူတာ၏ time zone (`SYSTEM` hive) ကို စစ်ဆေးပြီး `super-timeline` သို့ `--assume-offset` ကို ပေးပါ။
  Juntei သည် သိမ်းထားသော ရက်သတ္တပတ်နေ့ကို ရက်စွဲနှင့် တိုက်စစ်ပြီး မကိုက်ညီလျှင် ဖော်ပြသည်။
- **exit code သည် နောက်ဆုံး run ၏ exit code ဖြစ်သည်။** နောက်ဆုံး run ပြီးဆုံးသွားသည့်အခါ (`SCHED_S_TASK_READY`)
  `ExitCode` သည် program ၏ exit code ဖြစ်သည်။ run နေစဉ် သို့မဟုတ် task တစ်ကြိမ်မျှ မ run ဖူးလျှင် ၎င်းသည် ဘာမှ
  မဖော်ပြပါ။ program စတင်ခြင်းကို တားဆီးခဲ့သော error ကို exit code မှတစ်ဆင့် ပေးပို့သည်။ `Status` သည် task ၏ အခြေအနေ
  ဖြစ်သည်- ready၊ running၊ disabled၊ has not run၊ terminated (run ကို
  ရပ်တန့်ခဲ့သည်) သို့မဟုတ် အခြား `SCHED_S_*` သို့မဟုတ် `SCHED_E_*` value။ `JobDetails.StartError` တွင် နောက်ဆုံး
  start error ပါသည်။ အမည်ရှိသော value များကို `SCHED_S_TASK_RUNNING (0x00041301)` ကဲ့သို့ အမည်နှင့်အတူ ပြသည်။
- **`.job` ဖိုင်တွင် run-as account မပါပါ။** account ကို ဖိုင်ထဲတွင် မဟုတ်ဘဲ service က သိမ်းသောကြောင့် `User` သည်
  ဗလာ ဖြစ်သည်။ `Author` သည် task ကို ဖန်တီးသော program ရေးထားသည့် free text ဖြစ်သည် (မကြာခဏ task ကို ဖန်တီးခဲ့သော
  user)။ အမည်တူ task XML ၌ account ပါသည်။
- **task တစ်ခုတည်းသည် နှစ်ကြိမ် ပေါ်နိုင်သည်။** 1.0 interface မှတစ်ဆင့်
  မှတ်ပုံတင်ထားသော task တွင် `.job` ဖိုင်ရော task XML ပါ ရှိသည်။ record နှစ်ခုလုံးတွင် `TaskName` (`\At1`) တူညီပြီး
  `Format` က ၎င်းတို့ကို ခွဲခြားပေးသည်။ XML တွင် account နှင့် မှတ်ပုံတင်မှု အသေးစိတ်များ ပါပြီး `.job` ဖိုင်တွင်
  နောက်ဆုံး run ပါသည်။ task XML မပါသော `.job` ဖိုင် သို့မဟုတ် ၎င်း၏ ပြောင်းပြန်သည်
  တစ်ခုကို ဖျက်ခဲ့ကြောင်း သို့မဟုတ် ကူးထည့်ခဲ့ကြောင်း ဆိုလိုနိုင်သည်။
- **signature ကို မစစ်ဆေးပါ။** Windows သည် `.job` ဖိုင်ကို ၎င်း၏ owner ၏ SID၊ UUID နှင့် program ၏ hash ဖြင့်
  sign လုပ်နိုင်သည်။ signature ကို `JobDetails.Signature` တွင် ထိန်းထားသော်လည်း ကွန်ပျူတာ၏ key မပါဘဲ စစ်ဆေး၍
  မရပါ။
- **သတ်မှတ်မထားသော flag bit များသည် ပုံမှန်ဖြစ်သည်။** Windows ရေးသော ဖိုင်များသည် specification က အမည်မပေးထားသော
  task flag bit များကို set လုပ်နိုင်သည်။ plaso ၏ Windows 7 စမ်းသပ်ဖိုင်သည် `0x20800000` ကို set လုပ်ထားသည်။
  ၎င်းတို့ကို `Settings.UndefinedFlags` တွင် ထိန်းထားပြီး ၎င်းတို့ချည်းသက်သက်သည် ပြင်ဆင်ခံရခြင်း၏ လက္ခဏာ မဟုတ်ပါ။
- **offset များနှင့် length များကို စစ်ဆေးသည်။** offset၊ string length နှင့် trigger အရေအတွက် တိုင်းကို ဖိုင်နှင့်
  တိုက်စစ်သည်။ ပျက်စီးနေသော ဖိုင်သည် ဖတ်နိုင်ခဲ့သည့်အရာကို ထိန်းထားသည်- ဖိုင်အဆုံးကို ကျော်လွန်သော string သည်
  ဖတ်နိုင်သော အပိုင်းကို ထိန်းထားသည်၊ trigger များရှေ့ရှိ data ကို ဖတ်၍မရလျှင် trigger များကို ၎င်းတို့၏ offset ဖြင့်
  ရှာသည်၊ trigger အများဆုံး 256 ခုကို decode လုပ်သည်။ မသိသော product version သို့မဟုတ် file version များ၊ trigger
  အမျိုးအစားများနှင့် priority များကို `Problems` တွင် ဖော်ပြပြီး ဖိုင်ကို ဆက်ဖတ်သည်။

## Juntei ဖြင့် ခွဲခြမ်းစိတ်ဖြာခြင်း { #parse-with-juntei }

```text
Usage: juntei parse-file scheduled-tasks <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Windows\System32\Tasks folders and Windows\Tasks\*.job files (or read a copied Tasks folder)
  -f, --file <FILE>      Parse one task file, .job file or exported task XML

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file scheduled-tasks -d evidence/ -o scheduled-tasks.csv
juntei parse-file scheduled-tasks -d evidence/ -t jsonl | jq 'select(.Hidden == true)'
juntei parse-file scheduled-tasks -f exported-task.xml -t json
juntei parse-file scheduled-tasks -f At1.job -t json
```

မူလဖိုင်ပုံစံမှာ CSV ဖြစ်သည်။ `-t csv`၊ `-t json` သို့မဟုတ် `-t jsonl` ပါပြီး `-o` မပါလျှင် record များကို stdout သို့
ရေးသည်။ ရွေးချယ်စရာနှစ်ခုလုံး မပါလျှင် အနှစ်ချုပ်သာ ပြသည်- task များ (disable လုပ်ထားသော task နှင့် hidden task
အရေအတွက်နှင့်အတူ)၊ format များ (`.job` ဖိုင်များ ရှိလျှင် နောက်ဆုံး run ချိန် ပါသော ဖိုင် အရေအတွက်နှင့်အတူ)၊
အမျိုးအစားအလိုက် action များနှင့် trigger များ၊ task များကို run သည့် account များ၊ URI သည် ၎င်းတို့၏ path မဟုတ်သော
task များနှင့် `\Microsoft\` အပြင်ဘက်ရှိ task တစ်ခုစီက run သည့်အရာ (`.job` ဖိုင်၏ နောက်ဆုံး run နှင့်အတူ)။
ရှိပြီးသား output ကို ထပ်ရေးရန် `-C` ထည့်ပါ။ `-C` ပါသော်လည်း output ကို input ဖိုင်တစ်ခုခုပေါ်သို့ ဘယ်တော့မှ
ထပ်မရေးပါ။

Juntei သည် **action တစ်ခုလျှင် record တစ်ခု** ကို task တစ်ခုပြီးတစ်ခု path အစီအစဉ်အတိုင်း ရေးသည်။ action သုံးခုပါသော
task သည် record သုံးခုကို ပေးပြီး action မပါသော task သည်လည်း record တစ်ခုကို ပေးသည်။ record တစ်ခုစီတွင် task
တစ်ခုလုံး ပါသောကြောင့် command၊ account သို့မဟုတ် setting တစ်ခုအပေါ် filter လုပ်ရုံဖြင့် join မလိုဘဲ task ကို
ရှာတွေ့ပြီး row များသည် TaskCache ၏ row များနှင့် တန်းညီသည်။ trigger များကို `Triggers` တွင်
`Every 2 weeks on Monday and Friday from 2024-03-04T22:30:00-05:00` သို့မဟုတ်
`At logon of any user, delay 30 seconds` ကဲ့သို့ စာကြောင်းများအဖြစ်လည်းကောင်း၊ `TriggerDetails` တွင်
အပြည့်အစုံလည်းကောင်း ထားသည်။ `.job` ဖိုင်တွင် program တစ်ခုသာ ပါသောကြောင့် record တစ်ခုကို ပေးသည်- ၎င်း၏
application အမည်သည် `Command`၊ ၎င်း၏ parameter များသည် `Args`၊ ၎င်း၏ comment သည် `Description` ဖြစ်ပြီး ၎င်း၏
trigger များကို task XML trigger များနှင့် တူညီသော စကားလုံးများဖြင့် ဖော်ပြသည်
(`Every 3 days from 2024-03-05T09:00:00 (local time)`)။

ဖတ်ခြင်းကို ကန့်သတ်ထားသည်- 8 MiB ထက်ကြီးသော ဖိုင်များကို မဖတ်ပါ။ ဖိုင်တစ်ခုကို element 65,536 ခု၊ အဆင့် 128 ဆင့်
အနက်၊ trigger၊ action နှင့် principal တစ်မျိုးစီ 256 ခုနှင့် တစ်ခုစီ character 16,384 လုံးအထိရှိသော unknown element
256 ခုအထိ ဖတ်သည်။ document type declaration ကို အသုံးမပြုဘဲ entity များကို ဘယ်တော့မှ expand မလုပ်ပါ။ `.job`
ဖိုင်ကို trigger 256 ခုနှင့် ၎င်းတို့နောက်ရှိ data 4,096 byte အထိ ဖတ်သည်။

## ထုတ်ယူမှု field များ { #output-fields }

| Field | အဓိပ္ပာယ်ဖော်ပုံ |
|---|---|
| `RegistrationDate` | ရေးထားသည့်အတိုင်း `RegistrationInfo/Date`။ task တွင် မပါလျှင် ဗလာ။ file system အချိန် မဟုတ်သလို task ကို ဖန်တီးခဲ့သည့်အချိန်၏ သက်သေလည်း မဟုတ်ပါ။ |
| `RegistrationTimeZone` | ရက်စွဲ၏ အခြေခံ- `Local` (offset မပါ၊ ကွန်ပျူတာ၏ local time)၊ `UTC` သို့မဟုတ် offset (`+09:00`)။ value သည် ရက်စွဲ မဟုတ်လျှင် ဗလာ။ |
| `LastRunTime` | ရေးထားသည့်အတိုင်း `.job` ဖိုင်၏ နောက်ဆုံး run (`2024-03-05T09:14:22.123`)၊ ကွန်ပျူတာ၏ local time ဖြင့်။ task မ run ဖူးလျှင်၊ task XML အတွက်နှင့် value သည် ရက်စွဲနှင့် အချိန် မဟုတ်လျှင် ဗလာ (raw value များသည် `JobDetails.LastRunSystemTime` တွင် ရှိသည်)။ |
| `LastRunTimeZone` | နောက်ဆုံး run ချိန် ရှိလျှင် `Local`။ |
| `TaskName` | `Tasks` ဖိုင်တွဲအောက်ရှိ task ၏ path (`\Microsoft\Windows\Defrag\ScheduledDefrag`) သို့မဟုတ် `.job` မပါသော `.job` ဖိုင်၏ အမည် (`\At1`)။ `Tasks` ဖိုင်တွဲ၏ အပြင်တွင် task XML ၏ URI (URI မရှိလျှင် ဖိုင်အမည်)။ |
| `Enabled`, `Hidden` | task ၏ `Settings/Enabled` နှင့် `Settings/Hidden`။ ဖိုင်က မဖော်ပြလျှင် schema ၏ default များ (enable လုပ်ထား၊ hidden မဟုတ်) ကို အသုံးပြုသည်။ `.job` ဖိုင်အတွက် ၎င်း၏ `TASK_FLAG_DISABLED` နှင့် `TASK_FLAG_HIDDEN` flag များ။ value သည် true သို့မဟုတ် false မဟုတ်လျှင် ဗလာ။ |
| `ActionIndex` | task အတွင်း action ၏ နေရာ၊ 0 မှစ၍။ action မပါသော task အတွက် ဗလာ။ |
| `ActionCount` | task တွင် ပါသော action အရေအတွက်။ |
| `ActionType` | `Exec`၊ `ComHandler`၊ `SendEmail` သို့မဟုတ် `ShowMessage` (အခြားအမည်သည် ပျက်စီးနေသော သို့မဟုတ် တီထွင်ထားသော ဖိုင်တွင်သာ ပေါ်ပြီး `Problems` က ၎င်းကို ဖော်ပြသည်)။ |
| `Command`, `Args`, `WorkingDirectory` | program action ၏ command၊ argument များနှင့် working directory (`.job` ဖိုင်၏ application အမည်၊ parameter များနှင့် working directory) ကို ရေးထားသည့်အတိုင်း- environment variable များကို expand မလုပ်ပါ။ |
| `COM-ClassID` | COM handler ၏ class ID။ |
| `ActionData` | COM handler ၏ data (element များ ပါလျှင် ရေးထားသည့်အတိုင်း ၎င်း၏ XML)၊ e-mail ၏ `From -> To: Subject` သို့မဟုတ် message ၏ `Title: Body`။ |
| `User` | action များကို run သည့် account၊ well-known SID များကို အမည်ပေးထားသည်။ account ကို မှတ်တမ်းမတင်သော `.job` ဖိုင်အတွက် ဗလာ။ |
| `UserSource` | `Principal UserId` သို့မဟုတ် `Principal GroupId`။ |
| `LogonType`, `RunLevel` | principal ၏ logon type (`InteractiveToken`၊ `Password`၊ `S4U`၊ …) နှင့် run level (`LeastPrivilege` သို့မဟုတ် `HighestAvailable`)။ |
| `Triggers` | trigger တိုင်းကို စကားလုံးများဖြင့် ဖိုင်ထဲရှိ အစီအစဉ်အတိုင်း။ offset မပါသော boundary များနှင့် `.job` ဖိုင်၏ ရက်စွဲအားလုံးကို `(local time)` ဟု မှတ်သားထားသည်။ |
| `ExitCode` | `.job` ဖိုင်၏ နောက်ဆုံး run ၏ exit code ကို hexadecimal ဖြင့်၊ `SCHED_*` value ဖြစ်လျှင် ၎င်း၏ အမည်နှင့်အတူ။ |
| `Status` | `.job` ဖိုင်၏ status- `SCHED_S_TASK_READY (0x00041300)`၊ `SCHED_S_TASK_RUNNING`၊ `SCHED_S_TASK_HAS_NOT_RUN`၊ `SCHED_S_TASK_DISABLED`၊ `SCHED_S_TASK_TERMINATED` သို့မဟုတ် အခြား value။ |
| `Author`, `Description`, `URI` | ရေးထားသည့်အတိုင်း မှတ်ပုံတင်မှု အသေးစိတ်များ (`.job` ဖိုင်၏ author နှင့် comment။ ၎င်းတွင် URI မရှိပါ)။ |
| `PathMatchesURI` | URI သည် task ၏ path ဖြစ်/မဖြစ် (ရှေ့ဆုံး backslash နှင့် စာလုံးအကြီးအသေးကို လျစ်လျူရှု၍)။ `Tasks` ဖိုင်တွဲ၏ အပြင်တွင် `-f` ဖြင့် ဖတ်လျှင် သို့မဟုတ် URI မရှိလျှင် ဗလာ။ |
| `TaskSource`, `TaskVersion`, `Documentation` | `RegistrationInfo/Source`၊ `Version` နှင့် `Documentation`။ |
| `SecurityDescriptor` | `RegistrationInfo/SecurityDescriptor`၊ ရေးထားသည့်အတိုင်း SDDL string။ |
| `Context` | action များ၏ `Context` က အမည်ပေးထားသော principal ID။ |
| `UserID`, `GroupID` | ထို principal ၏ `UserId` နှင့် `GroupId` ကို ရေးထားသည့်အတိုင်း။ |
| `Settings` | setting တိုင်းကို ရေးထားသည့်အတိုင်း (`"true"`၊ `"PT72H"`)၊ nested setting များ (`IdleSettings`၊ `NetworkSettings`၊ `RestartOnFailure`၊ `MaintenanceSettings`) ကို object များအဖြစ်။ `.job` ဖိုင်အတွက်- `ErrorRetryCount`၊ `ErrorRetryIntervalMinutes`၊ `IdleDeadlineMinutes`၊ `IdleWaitMinutes`၊ `Priority` (priority class)၊ `MaximumRunTimeMilliseconds`၊ `FlagNames` နှင့် `UndefinedFlags` ပါသော `Flags`။ |
| `TriggerDetails` | trigger တစ်ခုလျှင် object တစ်ခု- `Type`၊ `ID` နှင့် ရေးထားသည့်အတိုင်း value တိုင်း၊ `StartBoundaryTimeZone` နှင့် `EndBoundaryTimeZone`၊ schedule များ၊ repetition နှင့် event trigger ၏ `Subscription` နှင့် `ValueQueries`။ `UserID` တွင် ၎င်း၏ `User` အမည် ပါလာသည်။ `.job` ဖိုင်အတွက်- `Type` (`ONCE`၊ `DAILY`၊ `WEEKLY`၊ `MONTHLYDATE`၊ `MONTHLYDOW`၊ `EVENT_ON_IDLE`၊ `EVENT_AT_SYSTEMSTART`၊ `EVENT_AT_LOGON`)၊ `BeginDate`၊ `StartTime`၊ `EndDate`၊ `DurationMinutes`၊ `IntervalMinutes`၊ `FlagNames` ပါသော `Flags`၊ အမျိုးအစားအလိုက် `DaysInterval`၊ `WeeksInterval`၊ `DaysOfWeek`၊ `DaysOfMonth`၊ `WhichWeek` နှင့် `Months`၊ raw `TriggerSpecific` value များနှင့် `TriggerSize`။ |
| `PrincipalDetails` | principal တစ်ခုလျှင် object တစ်ခု၊ value တိုင်းနှင့် `User` သို့မဟုတ် `Group` အမည်နှင့်အတူ။ |
| `ActionDetails` | record ၏ action ၏ value တိုင်း (e-mail ၏ `HeaderFields` နှင့် `Attachments` အပါအဝင်)။ |
| `TaskData` | task ၏ ကိုယ်ပိုင် `Data` element သို့မဟုတ် hexadecimal ဖြင့် `.job` ဖိုင်၏ user data။ |
| `JobDetails` | `.job` ဖိုင်၏ ကျန်အရာများ- `ProductVersion` နှင့် `ProductName` (၎င်းကို ရေးခဲ့သော Windows version)၊ `FileVersion`၊ `UUID`၊ `ApplicationNameOffset`၊ `TriggerOffset`၊ `LastRunSystemTime` (raw field များ)၊ `RunningInstanceCount`၊ `UserDataSize`၊ `StartError` နှင့် `TaskFlags` ပါသော `ReservedDataSize`၊ `TriggerCount`၊ `Signature` နှင့် trigger များနောက်ရှိ data။ task XML အတွက် ဗလာ။ |
| `UnknownXML` | schema တွင် မပါသော သို့မဟုတ် အခြား namespace တွင် ရှိသော element များနှင့် attribute များကို ရေးထားသည့်အတိုင်း ၎င်းတို့ ရှိရာနေရာနှင့်အတူ (`Task/Settings: <Shiny>true</Shiny>`)။ |
| `Format`, `FormatVersion` | `XML` နှင့် `<Task>` ၏ `version` attribute (task ကို သိမ်းစဉ် ရည်ရွယ်ခဲ့သော schema version) သို့မဟုတ် `JOB` နှင့် `.job` ဖိုင်၏ format version (`1`)။ |
| `SourceFile` | input directory နှင့် နှိုင်းယှဉ်ထားသော task ဖိုင် (`-f` ဖြင့်ဆိုလျှင် ၎င်း၏ အမည်)။ |
| `Problems` | XML error များနှင့် ဖတ်ခြင်း ရပ်သွားသည့်နေရာ၊ ရက်စွဲ သို့မဟုတ် Boolean မဟုတ်သော value များ၊ ပျောက်နေသော command များ သို့မဟုတ် class ID များ၊ မည်သည့် principal ကိုမျှ အမည်မပေးသော `Context`၊ principal တစ်ခုထက်ပိုခြင်းနှင့် မှန်ကန်သော UTF-16 သို့မဟုတ် UTF-8 မဟုတ်သော စာသား။ `.job` ဖိုင်အတွက်- ဖိုင်နှင့် မကိုက်ညီသော offset၊ length နှင့် count များ၊ မသိသော version၊ priority နှင့် trigger အမျိုးအစားများ၊ မမှန်ကန်သော ရက်စွဲနှင့် အချိန်များနှင့် signature မဟုတ်သော trigger များနောက်ရှိ data။ မဖျောက်ပါနှင့်။ |

CSV တွင် စာသားစာရင်းများကို `; ` ဖြင့် ဆက်ထားပြီး အသေးစိတ်များသည် compact JSON ဖြစ်သည်။ JSON နှင့် JSONL တို့သည်
တူညီသော field များကို ထိန်းထားသည်- `Enabled`၊ `Hidden` နှင့် `PathMatchesURI` သည် Boolean များ၊ `ActionIndex` နှင့်
`ActionCount` သည် ဂဏန်းများ၊ `Triggers`၊ `UnknownXML` နှင့် `Problems` သည် စာရင်းများ၊ အသေးစိတ်များ (`JobDetails`
အပါအဝင်) သည် object များနှင့် စာရင်းများ ဖြစ်ပြီး ဗလာ value များသည် `null` ဖြစ်သည်။

## Timeline အပြုအမူ { #timeline-behavior }

`auto-parse` သည် record များကို `Persistence/ScheduledTasks.csv` (သို့မဟုတ် `.json`/`.jsonl`) အဖြစ် သိမ်းပြီး
ပေါင်းစပ်ထားသော `-j` timeline ထဲသို့ ထည့်သည်။ `super-timeline` သည် action တစ်ခုစီအတွက် ၎င်း၏ task ၏
`RegistrationDate` တွင် event တစ်ခု၊ `Scheduled task registration date (as written in the task)` ကို ဖန်တီးပြီး
task အမည်ကို path အဖြစ်၊ account ကို user အဖြစ်နှင့် command သို့မဟုတ် class ID ကို အသေးစိတ်တွင် ထားသည်။ offset
မပါသော ရက်စွဲသည် local time ဖြစ်ပြီး `--assume-offset` လိုအပ်သည်။ `.job` ဖိုင်၏ task သည် ၎င်း၏ `LastRunTime` တွင်
event တစ်ခု၊ `Scheduled task last recorded run (.job file)` ဖြစ်လာပြီး command၊ exit code နှင့် status ကို အသေးစိတ်တွင်
ထားသည်- ၎င်းသည် Task Scheduler service မှတ်တမ်းတင်ခဲ့သော execution တစ်ခုဖြစ်ပြီး နောက်ဆုံး တစ်ကြိမ်သာ ဖြစ်သည်။
၎င်းသည် အမြဲ local time ဖြစ်သောကြောင့် `--assume-offset` လိုအပ်သည်။ အချိန်နှစ်မျိုးစလုံး မပါသော task သည်
ခွဲခြမ်းစိတ်ဖြာထားသော output တွင်သာ ကျန်သည်။ trigger boundary များနှင့် ရက်စွဲများသည် ဘယ်တော့မှ event မဖြစ်ပါ-
၎င်းတို့သည် schedule များဖြစ်ပြီး ဖြစ်ပျက်ခဲ့သော အရာများ မဟုတ်ပါ။

## စုံစမ်းစစ်ဆေးမှု ဗျူဟာ { #investigation-strategy }

1. `\Microsoft\` အပြင်ဘက်ရှိ task များက run သည့် command များကို ပြသော အနှစ်ချုပ်စာရင်းကို ဖတ်ပြီးနောက် command
   သည် Windows program မဟုတ်သော `\Microsoft\` အတွင်းရှိ task များကို ရှာပါ။
2. hidden task များ၊ `LogonType` `Password` သို့မဟုတ် `S4U`၊ `RunLevel` `HighestAvailable` နှင့် အသုံးပြုသူ
   ရေးနိုင်သော ဖိုင်တွဲများ (`AppData`၊ `ProgramData`၊ `Users\Public`၊ `Temp`) ထဲရှိ command များ သို့မဟုတ် script
   host များကို run သော command များ (`powershell -enc`၊ `cmd /c`၊ `mshta`၊ `rundll32`၊ `regsvr32`၊ `wscript`) ကို
   filter လုပ်ပါ။
3. program တစ်ခုကို ဆက်တိုက် run နေစေသော တိုတောင်းသည့် repetition interval များနှင့် logon၊ startup နှင့် event
   trigger များကို စစ်ဆေးပါ။
4. `parse-registry taskcache` နှင့် `TaskName` နှင့် `ActionIndex` အလိုက် နှိုင်းယှဉ်ပြီး ၎င်း၏ နောက်ဆုံး run ချိန်နှင့်
   ရလဒ်ကို စစ်ဆေးပါ။
5. task အမည်ကို Security event 4698 မှ 4702 နှင့် Task Scheduler event 106 (registered)၊ 140 (updated)၊ 141
   (deleted) နှင့် 200 နှင့် 201 (action started နှင့် completed) တို့နှင့်လည်းကောင်း၊ command အတွက် Prefetch နှင့်
   process ဖန်တီးမှု event များနှင့်လည်းကောင်း ချိတ်ဆက်စစ်ဆေးပါ။
6. `.job` ဖိုင်သည် interface ဟောင်းမှတစ်ဆင့် မှတ်ပုံတင်ခဲ့သော task (`at` job သို့မဟုတ် installer ဟောင်း) ကို ပြသည်။ ၎င်းကို
   `TaskName` တူသော task XML နှင့် နှိုင်းယှဉ်ပါ။

## စမ်းသပ်ထားသော ဗားရှင်းများ { #tested-versions }

DFIR Artifact Museum မှ Windows 10 နှင့် Windows Server 2022 task ဖိုင်များ (204 ခုလုံး၊ ၎င်းတို့အနက် 15 ခုသည် Juntei
၏ စမ်းသပ်မှုများတွင် ပါဝင်သည်) နှင့် trigger နှင့် action အမျိုးအစားတိုင်း၊ setting တိုင်း၊ byte order နှစ်မျိုးလုံးရှိ
UTF-16၊ UTF-8၊ padding၊ unknown element များနှင့် ပျက်စီးနေသော ဖိုင်များကို လွှမ်းခြုံသော synthetic ဖိုင်များ။ Python ၏
ElementTree ဖြင့် သီးခြားလွတ်လပ်စွာ ဖတ်ကြည့်ခြင်းသည် အများသုံး ဖိုင် 204 ခုလုံးတွင် တူညီသော value များကို တွေ့ရှိသည်။

`.job` ဖိုင်များ- plaso ၏ စမ်းသပ် data ရှိ Windows 7 ဖိုင် (`wintask.job`) နှင့် Windows Vista၊ 7၊ 8၊ 8.1 နှင့်
10 ၏ product version များဖြင့် specification မှ ရေးထားသော synthetic ဖိုင်များ ဖြစ်ပြီး ၎င်းတို့သည် field တိုင်း၊
trigger အမျိုးအစားတိုင်း၊ status code များ၊ job signature နှင့် ပျက်စီးနေသော ဖိုင်များကို လွှမ်းခြုံသည်။ Python ၏
`struct` module ဖြင့် သီးခြားလွတ်လပ်စွာ ဖတ်ကြည့်ခြင်းသည် ၎င်းတို့အားလုံးတွင် တူညီသော value များကို တွေ့ရှိပြီး
`wintask.job` သည် plaso ၏ စမ်းသပ်မှုများ မျှော်လင့်ထားသော value များကို ပေးသည်။ ကိုက်ညီသော license ဖြင့် အခြား
အများသုံး `.job` ဖိုင်များကို မတွေ့ရသောကြောင့် Windows Vista၊ 8၊ 8.1 နှင့် 10 ရေးသော ဖိုင်များကို
မစမ်းသပ်ရသေးပါ။

## နောက်ထပ် အသေးစိတ်များ { #further-details }

- [Task Scheduler cache](taskcache.md)- task တစ်ခုစီ၏ registry ဘက်ခြမ်း၊ နောက်ဆုံး run ချိန်များနှင့်အတူ
- [Persistence Hunter](../commands/persistence-hunter.md)- task action များကို အခြား persistence များနှင့်အတူ
  အမှတ်ပေးသည်
- [Microsoft: Task Scheduler schema](https://learn.microsoft.com/en-us/windows/win32/taskschd/task-scheduler-schema)
- [Microsoft: MS-TSCH section 2.4, .JOB File Format](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18)
- [Microsoft: Task Scheduler error and success constants](https://learn.microsoft.com/en-us/windows/win32/taskschd/task-scheduler-error-and-success-constants)
- [plaso: Windows Task Scheduler job file parser](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/winjob.py)
- [Microsoft: schtasks](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/schtasks)
- [MITRE ATT&CK T1053.005 Scheduled Task](https://attack.mitre.org/techniques/T1053/005/)
- [DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum)
