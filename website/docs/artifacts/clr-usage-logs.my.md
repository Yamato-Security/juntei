# .NET CLR အသုံးပြုမှု မှတ်တမ်းများ { #net-clr-usage-logs }

## Log တွင် မှတ်တမ်းတင်သည့်အရာ { #what-the-log-records }

.NET Framework 4 runtime (CLR) သည် ၎င်း run သော ပရိုဂရမ်တစ်ခုစီအတွက် text log အသေးတစ်ခုကို ထိန်းသိမ်းထားသည်။
ယင်းမှာ Auto NGen ဖြစ်သော [native image task](https://learn.microsoft.com/en-us/dotnet/framework/tools/ngen-exe-native-image-generator#native-image-task)
က ပရိုဂရမ်များ အသုံးပြုသော library များ၏ native image များကို compile လုပ်နိုင်စေရန် ဖြစ်သည်။ log ကို ပရိုဂရမ်၏ image
ဖိုင်အမည်ဖြင့် အမည်ပေးပြီး ၎င်းကို run ခဲ့သော အကောင့်၏ profile ထဲတွင် ထားသည်-

```text
C:\Users\analyst\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\QuillSorter.exe.log
```

၎င်း၏ စာကြောင်းများတွင် binding context များနှင့် ပရိုဂရမ်က global assembly cache (GAC) မှ load လုပ်ခဲ့သော assembly
များကို စာရင်းပြုစုထားသည်-

```text
1,"fusion","GAC",0
1,"WinRT","NotApp",1
3,"System, Version=4.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089","C:\WINDOWS\assembly\NativeImages_v4.0.30319_64\System\d973369fb896a5260fd1c55d1660e08d\System.ni.dll",0
2,"Microsoft.Activities.Build, Version=4.0.0.0, Culture=neutral, PublicKeyToken=31bf3856ad364e35",0
2,"C:\WINDOWS\system32\WinMetadata\Windows.Data.winmd",1
```

- **`1`** သည် binding context တစ်ခုနှင့် အခြားစာကြောင်းများက ၎င်းကို ရည်ညွှန်းရာတွင် သုံးသော နံပါတ်ကို ကြေညာသည်။
  desktop ပရိုဂရမ်တစ်ခု၏ log သည် `fusion`/`GAC` (0) နှင့် `WinRT`/`NotApp` (1) ဖြင့် စတင်သည်။
- **`3`** သည် runtime က ၎င်း၏ native image မှ load လုပ်ခဲ့သော assembly ဖြစ်ပြီး image ၏ path ပါသည်။
- **`2`** သည် native image မပါဘဲ load လုပ်ခဲ့သော assembly ဖြစ်သည်။ `WinRT` context တွင် ၎င်းသည် Windows Runtime
  metadata ဖိုင်တစ်ခု၏ path ဖြစ်သည်။

log ကို .NET code ၏ အမည်ဖြင့် မဟုတ်ဘဲ process ၏ အမည်ဖြင့် ပေးသည်- `powershell.exe` ကဲ့သို့ runtime ကို host လုပ်သော
native ပရိုဂရမ်တစ်ခုသည် ၎င်း၏ကိုယ်ပိုင်အမည်ဖြင့် log တစ်ခု ရရှိသည်။ ပရိုဂရမ်ကိုယ်တိုင်၊ `mscorlib`၊ ပရိုဂရမ်၏ ဖိုင်တွဲမှ
သို့မဟုတ် `Assembly.LoadFrom` ဖြင့် load လုပ်ခဲ့သော private DLL များ၊ byte များမှ load လုပ်ခဲ့သော assembly များနှင့်
culture သီးသန့် resource assembly များကို စာရင်းတွင် မပါပါ။

<span class="evidence-strength">အကောင်းဆုံး ကောက်ချက်:</span> ဤ image ဖိုင်အမည်ရှိ .NET Framework ပရိုဂရမ်တစ်ခုသည် ဤ
profile ၏ အကောင့်ဖြင့် အနည်းဆုံး တစ်ကြိမ် run ခဲ့ပြီး ၎င်း၏ runtime သည် ပုံမှန်အတိုင်း shut down ဖြစ်ခဲ့သည်။ စာကြောင်းများသည်
ဖိုင်ကို နောက်ဆုံးရေးခဲ့သော run ၏ GAC assembly များကို ဖော်ပြသည်။ log တွင် path၊ command line၊ hash သို့မဟုတ် အချိန်
မပါပါ။

## Runtime က log ကို ရေးသည့်အချိန်နှင့် ဖျက်သည့်အချိန် { #when-the-runtime-writes-and-deletes-a-log }

ဤစည်းမျဉ်းများသည် Windows 11 (version 26H2၊ ARM64) ပေါ်တွင် runtime ၏ `clr.dll` 4.8.10011.0 ၏ x64၊ x86 နှင့် ARM64
build များဖြင့် ပြုလုပ်ခဲ့သော စမ်းသပ်မှုများနှင့် ထို build ၏ code မှ လာသည်။

- **runtime ပုံမှန်အတိုင်း shut down ဖြစ်မှသာ ရေးသည်။** `Main` return ပြန်သည့်အခါ သို့မဟုတ် ပရိုဂရမ်က
  `Environment.Exit` ကို ခေါ်သည့်အခါ log ကို တစ်ကြိမ် ရေးသည်။ unhandled exception သို့မဟုတ် `Environment.FailFast`
  ဖြင့် ပြီးဆုံးသော သို့မဟုတ် kill လုပ်ခံရသော ပရိုဂရမ်သည် log မရေးပါ။ run နေဆဲ ပရိုဂရမ်၏ log သည် ၎င်း ထွက်သွားမှသာ
  ပေါ်လာသည်။
- **24 နာရီတိုင်းတွင် အများဆုံး တစ်ကြိမ်။** runtime သည် စတင်ချိန်တွင်နှင့် ရေးခါနီးတွင် ထပ်မံ၍ ရှိပြီးသား log ၏
  နောက်ဆုံးရေးချိန်ကို ဖတ်သည်။ log ကို 24 နာရီ မပြည့်မီက ရေးခဲ့လျှင် ထို run သည် ၎င်းကို မပြောင်းလဲပါ။
- **ဖိုင်တစ်ခုလုံးကို အစားထိုးသည်။** နောက်ပိုင်း run တစ်ခုသည် log အဟောင်းပေါ်တွင် log အသစ်ကို ထပ်ရေးသည်။ ဖိုင်သည် ၎င်း၏
  ဖန်တီးချိန်ကို ထိန်းထားပြီး စာကြောင်းများမှာ နောက်ဆုံး run ၏ စာကြောင်းများသာ ဖြစ်သည်။
- **32 KiB ထက် ကျော်လျှင် မရေးပါ။** စာကြောင်းများကို 32 KiB buffer တစ်ခုတွင် ထားသည်။ စာကြောင်းများ မဆံ့သော run သည် log
  လုံးဝ မရေးပါ။ စမ်းသပ်မှုများတွင် GAC assembly 440 ခုကို load လုပ်ခဲ့သော ပရိုဂရမ်တစ်ခုသည် 28,985 byte ရှိ log တစ်ခုကို
  ရေးခဲ့ပြီး 500 ခု load လုပ်ခဲ့သော ပရိုဂရမ်သည် log မရေးခဲ့ပါ။
- **ဤ build တွင် registry value တစ်ခု ရှိမှသာ ရေးသည်။** စမ်းသပ်ခဲ့သော build သည်
  `HKLM\SOFTWARE\Microsoft\.NETFramework` (32-bit ပရိုဂရမ်များအတွက်
  `HKLM\SOFTWARE\WOW6432Node\Microsoft\.NETFramework`) ရှိ DWORD value
  `AllowPotentiallyInsecureAutoNgenBehaviors` သည် 1 ဖြစ်မှသာ log များကို ရေးသည်။ ၎င်းမရှိလျှင် log မရေးခဲ့ပါ။ 2021 ခုနှစ်မှ
  အများသုံး သုတေသနက မူလ setting များရှိ ကွန်ပျူတာများပေါ်ရှိ log များကို ဖော်ပြထားသောကြောင့် အစောပိုင်း build များသည်
  ဤ value မပါဘဲ ၎င်းတို့ကို ရေးခဲ့သည်။ update မတိုင်မီက ရေးခဲ့သော log များသည် ဖျက်သည်အထိ ကျန်ရှိနေသည်။ runtime က ဤ
  value ကို မည်သည့်အချိန်မှစ၍ လိုအပ်လာသည်ကို မစမ်းသပ်ခဲ့ပါ။
- **အခြား setting များ။** runtime setting `NGenAssemblyUsageLog` (`HKLM\SOFTWARE\Microsoft\.NETFramework` သို့မဟုတ်
  `HKCU\SOFTWARE\Microsoft\.NETFramework` ရှိ string value သို့မဟုတ် environment variable
  `COMPlus_NGenAssemblyUsageLog`) သည် profile ဖိုင်တွဲကို အစားထိုးသည်- `C:\Temp\ulog` ဖြင့် log ကို
  `C:\Temp\ulog\Microsoft\CLR_v4.0\UsageLogs` သို့ ရေးခဲ့သည်။ မရှိသော ဖိုင်တွဲတစ်ခုဆိုလျှင် log လုံးဝ မရှိကြောင်း အများသုံး
  သုတေသနက ဖော်ပြသည်။ runtime ၏ code အရ `HKLM\SOFTWARE\Microsoft\.NETFramework\NGen\Policy\v4.0` တွင် 0 ဟု
  သတ်မှတ်ထားသော policy value `OptimizeUsedBinaries` နှင့် 1 ဟု သတ်မှတ်ထားသော runtime setting `UseLegacyJit`
  တို့သည်လည်း log ရေးခြင်းကို ပိတ်သည် (မစမ်းသပ်ရသေးပါ)။
- **ရက် 30 ကြာလျှင် ဖျက်သည်။** `.NET Framework NGEN v4.0.30319` scheduled task များက run သော `NGenTask.exe` ၏ code
  အရ task သည် log များကို ဖတ်ပြီးနောက် နောက်ဆုံးရေးချိန်သည် ရက် 30 ထက် ပိုဟောင်းသော log များ သို့မဟုတ်
  `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\SpaceManagement` အောက်ရှိ policy value
  `MinDaysInDisuse` ၏ ရက်အရေအတွက်ထက် ပိုဟောင်းသော log များကို ဖျက်သည်။ ၎င်းသည် ၎င်းကို run သော အကောင့်၏ profile
  သို့မဟုတ် ကွန်ပျူတာပေါ်ရှိ profile အားလုံးကို လုပ်ဆောင်သည်။ ဤအချက်ကို မစမ်းသပ်ခဲ့ပါ။ task က ၎င်း၏ profile ကို
  မလုပ်ဆောင်ရသေးလျှင် ပိုဟောင်းသော log တစ်ခု ကျန်ရှိနေသည်။

## တည်နေရာနှင့် စုဆောင်းခြင်း { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Users\<user>\AppData\Local\Microsoft\CLR_v4.0_32\UsageLogs\<program>.log
C:\Users\<user>\AppData\Local\Microsoft\CLR_v4.0_ARM64\UsageLogs\<program>.log
C:\Users\<user>\AppData\Local\Packages\<package>\AC\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Windows\System32\config\systemprofile\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Windows\SysWOW64\config\systemprofile\AppData\Local\Microsoft\CLR_v4.0_32\UsageLogs\<program>.log
C:\Windows\ServiceProfiles\LocalService\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Windows\ServiceProfiles\NetworkService\AppData\Local\Microsoft\CLR_v4.0_32\UsageLogs\<program>.log
```

runtime သည် process ၏ `LOCALAPPDATA` ဖိုင်တွဲအောက်တွင် ရေးသောကြောင့် profile သည် ပရိုဂရမ်ကို run ခဲ့သော အကောင့် ဖြစ်သည်။
ဖိုင်တွဲအမည်က runtime ကို ဖော်ပြသည်- x64 အတွက် `CLR_v4.0`၊ x86 အတွက် `CLR_v4.0_32` နှင့် ARM64 အတွက်
`CLR_v4.0_ARM64`။ ARM64 Windows ပေါ်တွင် AnyCPU သို့မဟုတ် x64 ပရိုဂရမ်တစ်ခုသည် emulation အောက်ရှိ x64 runtime တွင် run
ပြီး `CLR_v4.0` သို့ ရေးခဲ့သည်။ native ARM64 Windows PowerShell မူ `CLR_v4.0_ARM64` သို့ ရေးခဲ့သည်။ SYSTEM အဖြစ် run
သော 32-bit ပရိုဂရမ်တစ်ခုသည် Windows က ၎င်း၏ ဖိုင်ဝင်ရောက်မှုကို redirect လုပ်သောကြောင့် system profile ၏ `SysWOW64`
မိတ္တူသို့ ရေးသည်။ packaged app များသည် ၎င်းတို့၏ log များကို ၎င်းတို့ package ၏ `AC` ဖိုင်တွဲအောက်တွင် ထားသည်
(မစမ်းသပ်ရသေးပါ)။

system profile နှင့် service profile များအပါအဝင် profile တိုင်း၏ `AppData\Local\Microsoft\CLR_*` ဖိုင်တွဲများကို စုဆောင်းပါ။
Directory input နှင့် `auto-parse` သည် `CLR_*` ဖိုင်တွဲတစ်ခု၏ `UsageLogs` ဖိုင်တွဲရှိ `.log` ဖိုင်တိုင်းကို မည်သည့် profile
သို့မဟုတ် ဖိုင်တွဲတွင် ရှိနေစေကာမူ ဖတ်သည်။ `UsageLogs` ဘေးရှိ `ngen.log` သည် NGen task ၏ ကိုယ်ပိုင် log ဖြစ်ပြီး မဖတ်ပါ။

## အချိန်များကို ဖတ်ခြင်း { #reading-the-times }

log တွင် အချိန် မပါဘဲ Juntei သည် file system မှလည်း အချိန် မယူပါ။ log ဖိုင်၏ အချိန်များကို `$MFT` (`parse-ntfs mft`)
နှင့် USN Journal (`parse-ntfs usn-journal`) မှ ဖတ်ပါ-

- **ဖန်တီးချိန်-** ဤဖိုင်တွဲတွင် ဤပရိုဂရမ်အမည်အတွက် မှတ်တမ်းတင်ခဲ့သော ပထမဆုံး ပုံမှန် shutdown။ ဥပမာ NGen task က
  log ကို ဖျက်ပြီးနောက်ကဲ့သို့ log ကို ဖျက်ပြီး ထပ်ရေးခဲ့လျှင် ၎င်းသည် ထို့နောက် ပထမဆုံး run ဖြစ်သည်။
- **နောက်ဆုံး ပြင်ဆင်ချိန်-** လက်ရှိ စာကြောင်းများကို ရေးခဲ့သော run ဖြစ်ပြီး ၎င်းမတိုင်မီ ရေးခဲ့ခြင်းနောက် အနည်းဆုံး 24 နာရီ
  ဖြစ်သည်။
- **ကြားရှိ run များ-** ရေးပြီး 24 နာရီအတွင်း run များ၊ ပုံမှန်မဟုတ်ဘဲ ပြီးဆုံးခဲ့သော run များနှင့် assembly များလွန်း load
  လုပ်ခဲ့သော run များသည် ဖိုင်ထဲတွင် သဲလွန်စ မချန်ပါ။ ဖန်တီးချိန်နှင့် ပြင်ဆင်ချိန် တစ်စက္ကန့်အတွင်း ကွာလျှင် မှတ်တမ်းတင်ခဲ့သော
  run တစ်ခုတည်းကသာ ဖိုင်ကို ရေးခဲ့ကြောင်း ဆိုလိုသည်။
- **အချိန်သည် run ၏ အဆုံး ဖြစ်သည်။** runtime သည် ပရိုဂရမ် shut down ဖြစ်ချိန်တွင် log ကို ရေးသောကြောင့် ပရိုဂရမ်သည်
  စက္ကန့်အနည်းငယ် သို့မဟုတ် ရက်ပေါင်းများစွာ စောပြီး စတင်ခဲ့သည်။
- ဖိုင်အတွက် **USN Journal record များ** သည် journal က ၎င်းတို့ကို ထိန်းထားဆဲ ရှိသရွေ့ ဖိုင်ကို မည်သည့်အချိန်တွင်
  ဖန်တီးခဲ့ပြီး ထပ်ရေးခဲ့သည်ကို ပြသည်။ ၎င်း၏ လက်ရှိ အချိန်များက မပြတော့သော ရေးသားမှုများလည်း ပါဝင်သည်။

access time သည် run ချိန် မဟုတ်ပါ။

## စိစစ်သူများ သတိပြုရန် { #analyst-cautions }

- **အမည်သည် image ဖိုင်အမည်သာ ဖြစ်သည်။** အမည်ပြောင်းထားသော မိတ္တူတစ်ခုသည် ၎င်း၏ အမည်သစ်ဖြင့် log ရရှိပြီး မတူညီသော
  ဖိုင်တွဲများမှ အမည်တူ ပရိုဂရမ်များသည် log တစ်ခုကို မျှဝေသုံးသည်။ log သည် path သို့မဟုတ် hash မပေးပါ။
- **profile သည် လူ မဟုတ်ဘဲ အကောင့် ဖြစ်သည်။** SYSTEM၊ LocalService သို့မဟုတ် NetworkService အဖြစ် run သော service
  များနှင့် scheduled task များသည် ထိုအကောင့်များ၏ profile များသို့ ရေးသည်။ အခြားအသုံးပြုသူအဖြစ် စတင်ခဲ့သော ပရိုဂရမ်သည်
  ထိုအသုံးပြုသူ၏ profile သို့ ရေးသည်။
- **log မရှိခြင်းက အနည်းငယ်သာ သက်သေပြသည်။** ပရိုဂရမ်သည် .NET Framework ကို မသုံးခြင်း၊ kill လုပ်ခံရခြင်း သို့မဟုတ်
  crash ဖြစ်ခြင်း၊ အစောပိုင်း မှတ်တမ်းတင်ခဲ့သော run နောက် 24 နာရီအတွင်း run ခြင်း၊ assembly များလွန်း load လုပ်ခြင်း သို့မဟုတ်
  `AllowPotentiallyInsecureAutoNgenBehaviors` ရှိမှသာ log ရေးသော build ပေါ်တွင် run ခြင်း ဖြစ်နိုင်သည်။ NGen task၊
  အသုံးပြုသူတစ်ဦး သို့မဟုတ် cleanup tool တစ်ခုက log ကို ဖျက်ခဲ့နိုင်ပြီး အထက်ပါ runtime setting များက log ရေးခြင်းကို
  ပိတ်နိုင်သည်။
- **စာကြောင်းများသည် နောက်ဆုံး မှတ်တမ်းတင်ခဲ့သော run မှ ဖြစ်သည်။** အစောပိုင်း run များက အခြား assembly များကို load
  လုပ်ခဲ့နိုင်သည်။
- **Windows ၏ ကိုယ်ပိုင် ပရိုဂရမ်များလည်း log ရေးသည်။** `powershell.exe.log` ကဲ့သို့ Windows နှင့်အတူ ပါလာသော .NET
  ပရိုဂရမ်များနှင့် host များ၏ log များကို အတွေ့ရများသည်။
- **log များကို ပြောင်းလဲနိုင်သည်။** တစ်ခုစီသည် အကောင့်၏ ကိုယ်ပိုင် profile ထဲရှိ text ဖိုင်တစ်ခု ဖြစ်သည်။

## Juntei ဖြင့် ခွဲခြမ်းစိတ်ဖြာခြင်း { #parse-with-juntei }

```text
Usage: juntei parse-file clr-usage-logs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find CLR usage logs
  -f, --file <FILE>      Parse one log

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file clr-usage-logs -d evidence/ -o clr-usage-logs.csv
juntei parse-file clr-usage-logs -d evidence/ -t jsonl | jq 'select(.User == "SYSTEM")'
juntei parse-file clr-usage-logs -f Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/powershell.exe.log -t json
```

မူလဖိုင်ပုံစံမှာ CSV ဖြစ်သည်။ `-t csv`၊ `-t json` သို့မဟုတ် `-t jsonl` ပါပြီး `-o` မပါလျှင် record များကို stdout သို့
ရေးသည်။ ရွေးချယ်စရာနှစ်ခုလုံး မပါလျှင် အနှစ်ချုပ်သာ ပြသည်- log များ၊ assembly စာကြောင်းများ၊ runtime ဖိုင်တွဲများ၊
အသုံးပြုသူများနှင့် ပရိုဂရမ်များ။ ရှိပြီးသား output ကို ထပ်ရေးရန် `-C` ထည့်ပါ။ `-C` ပါသော်လည်း output ကို input ဖိုင်တစ်ခုခု
ပေါ်သို့ ဘယ်တော့မှ ထပ်မရေးပါ။

Juntei သည် log တစ်ခုလျှင် record တစ်ခုကို path အစီအစဉ်အတိုင်း ရေးသည်။ log တစ်ခုသည် ၎င်းကို နောက်ဆုံးရေးခဲ့သော run ၏
record တစ်ခု ဖြစ်သည်- ဖိုင်အမည်က ပရိုဂရမ်ကို ပေးပြီး ဖိုင်တွဲများက အသုံးပြုသူနှင့် runtime ကို ပေးသည်။ ၎င်း၏ စာကြောင်းများသည်
စာရင်းများ ဖြစ်လာသည်။ စာကြောင်းတစ်ကြောင်းလျှင် record တစ်ခုဆိုလျှင် row တိုင်းတွင် ပရိုဂရမ်နှင့် အသုံးပြုသူ ထပ်နေပြီး
assembly အများအပြားကို load လုပ်သော ပရိုဂရမ်တစ်ခုကို event အများအပြားကဲ့သို့ ထင်ရစေမည်။

`-f` ဖြင့် မည်သည့်ဖိုင်ကိုမဆို usage log အဖြစ် ဖတ်သည်။ အသုံးပြုသူကို ဖိုင်၏ absolute path တွင် ၎င်းအထက်ရှိ ဖိုင်တွဲများမှ
ဖတ်သောကြောင့် `-f` ဖြင့် ပေးထားသော log သည် ၎င်း၏ အသုံးပြုသူကို ထိန်းထားသည်။ ပျက်စီးမှုက run ကို မရပ်တန့်စေပါ-
ဗလာ ဖိုင်၊ NUL byte များသာ ပါသော ဖိုင်၊ ပြတ်နေသော နောက်ဆုံး စာကြောင်း၊ NUL padding၊ UTF-16 စာသား သို့မဟုတ် byte order
mark (runtime က မရေးပါ)၊ LF line break များ၊ UTF-8 မဟုတ်သော byte များ၊ မသိသော စာကြောင်း type များ၊ ပုံစံမမှန်သော
စာကြောင်းများနှင့် မကြေညာထားသော context များကို ရည်ညွှန်းခြင်းတို့သည် ဖတ်နိုင်သမျှကို ထိန်းထားပြီး `Problems` က
ဘာမှားနေသည်ကို ဖော်ပြသည်။ ဖိုင်တစ်ခုကို 1 MiB အထိ ဖတ်သည်။

## ထုတ်ယူမှု field များ { #output-fields }

| Field | အဓိပ္ပာယ်ဖော်ပုံ |
|---|---|
| `ExecutableName` | `.log` မပါသော log ၏ ဖိုင်အမည်- `powershell.exe` ကဲ့သို့ ပရိုဂရမ်၏ image ဖိုင်အမည်။ |
| `User` | log ကို ထားရှိသော profile ၏ အကောင့်- `Users` သို့မဟုတ် `ServiceProfiles` အောက်ရှိ ဖိုင်တွဲအမည် သို့မဟုတ် system profile အတွက် `SYSTEM` (၎င်း၏ 32-bit မိတ္တူအတွက် `SYSTEM (SysWOW64)`)။ log သည် profile တစ်ခု၏ `AppData\Local` အောက်တွင် မရှိလျှင် ဗလာ။ |
| `UserSource` | `User` ကို ဖိုင်တွဲများမှ ဖတ်ခဲ့လျှင် `ProfilePath`၊ မဟုတ်လျှင် ဗလာ။ |
| `Package` | packaged app ၏ log အတွက် package ဖိုင်တွဲ (`Packages\<package>\AC`)။ |
| `Architecture` | `x64`၊ `x86` သို့မဟုတ် `ARM64`၊ ဖိုင်တွဲသို့ ရေးသော runtime။ |
| `RuntimeFolder` | `CLR_v4.0`၊ `CLR_v4.0_32`၊ `CLR_v4.0_ARM64` သို့မဟုတ် အခြား `CLR_` ဖိုင်တွဲအမည်။ |
| `AssemblyCount` | assembly စာကြောင်း (`2` နှင့် `3`) အရေအတွက်။ |
| `NativeImageCount` | native image များမှ load လုပ်ခဲ့သော assembly (`3` စာကြောင်း) အရေအတွက်။ |
| `AssemblyNames` | log ၏ အစီအစဉ်အတိုင်း assembly များ၏ simple name (သို့မဟုတ် metadata ဖိုင်၏ အမည်)။ |
| `Assemblies` | ရေးထားသည့်အတိုင်း assembly များ၏ display name (သို့မဟုတ် metadata ဖိုင် path)။ |
| `NativeImages` | `3` စာကြောင်းများ၏ native image path များ။ |
| `Contexts` | binding context များ- `0: fusion, GAC; 1: WinRT, NotApp`။ |
| `SourceFile` | input directory မှ စတင်သော relative path ဖြင့် log။ |
| `Problems` | ဗလာ သို့မဟုတ် ပျက်စီးနေသော ဖိုင်၊ အခြား encoding၊ ပုံစံမမှန်သော စာကြောင်း၊ မကြေညာထားသော context သို့မဟုတ် ဖိုင်တွဲ၏ architecture နှင့် မတူသော native image များ။ မဖျောက်ပါနှင့်။ |

CSV သည် စာရင်းများကို `; ` ဖြင့် ဆက်သည်။ JSON နှင့် JSONL တွင် `AssemblyNames`၊ `NativeImages` နှင့် `Problems` သည်
string စာရင်းများ ဖြစ်ပြီး `Assemblies` သည် `Line`၊ `Assembly`၊ `Name`၊ `Version`၊ `Culture`၊ `PublicKeyToken`၊
`NativeImage` နှင့် `Context` (context နံပါတ်) ပါသော object စာရင်း ဖြစ်ကာ `Contexts` သည် `Line`၊ `ID`၊ `Binder` နှင့်
`Scope` ပါသော object စာရင်း ဖြစ်သည်။ ဗလာ value များသည် `null` ဖြစ်သည်။

## Timeline အပြုအမူ { #timeline-behavior }

`auto-parse` သည် record များကို `ProcessExecution/CLRUsageLogs.csv` (သို့မဟုတ် `.json`/`.jsonl`) အဖြစ် သိမ်းဆည်းပြီး
ပေါင်းစပ်ထားသော `-j` timeline ထဲသို့ ထည့်သည်။ log များတွင် အချိန် မပါသောကြောင့် `super-timeline` သည် ၎င်းတို့မှ event
မဖန်တီးပါ။ record များသည် parse လုပ်ထားသော input ထဲတွင် ဆက်ရှိနေသည်။ log တစ်ခုကို timeline ပေါ်တင်ရန် ၎င်း၏ ဖိုင်၏ `$MFT`
နှင့် USN Journal record များကို အသုံးပြုပါ။

## စုံစမ်းစစ်ဆေးမှု ဗျူဟာ { #investigation-strategy }

1. ပရိုဂရမ်များကို အသုံးပြုသူအလိုက် စာရင်းပြုစုပြီး Windows ၏ ကိုယ်ပိုင် .NET ပရိုဂရမ်များ မဟုတ်သော အမည်များ သို့မဟုတ်
   မမျှော်လင့်ထားသော အကောင့်ဖြင့် run ခဲ့သော အမည်များကို ရှာပါ။
2. assembly အမည်များကို ဖတ်ပါ- ၎င်းတို့က ပရိုဂရမ်တစ်ခု အသုံးပြုခဲ့သော .NET library များကို ပြသည်၊ ဥပမာ
   `System.Management.Automation` (PowerShell engine)၊ `System.DirectoryServices` သို့မဟုတ် `System.Net.Http`။
3. log တစ်ခုစီ၏ ဖန်တီးချိန်နှင့် ပြင်ဆင်ချိန်များနှင့် USN Journal record များကို `parse-ntfs mft` နှင့်
   `parse-ntfs usn-journal` ဖြင့် ရှာပါ။
4. ပရိုဂရမ်၏ path နှင့် အခြား run ချိန်များကို ရှာရန် အမည်များကို [Prefetch](prefetch.md)၊ [Amcache](amcache.md)၊
   [BAM](bam.md) နှင့် process ဖန်တီးမှု event များ (Security 4688 သို့မဟုတ် Sysmon 1) နှင့် နှိုင်းယှဉ်ပါ။

## စမ်းသပ်ထားသော ဗားရှင်းများ { #tested-versions }

စမ်းသပ်မှုများသည် Windows 11 version 26H2 (build 26300၊ ARM64) lab VM ပေါ်တွင် `clr.dll` 4.8.10011.0 ဖြင့် runtime က
ရေးခဲ့သော log များကို အသုံးပြုသည်။ ၎င်းတို့မှာ စိတ်ကူးယဉ်အမည်များပါသော စမ်းသပ်ပရိုဂရမ်ငယ်များနှင့် Windows PowerShell
အတွက် ဖြစ်သည်။ ပရိုဂရမ်များကို WinRM session၊ logon ဝင်ထားသော အသုံးပြုသူ၏ session၊ network share နှင့် `%TEMP%` မှ
SYSTEM၊ LocalService နှင့် NetworkService အဖြစ် x64၊ x86 နှင့် ARM64 runtime များတွင် run ခဲ့သည်။ ၎င်းတို့သည် ပုံမှန်နှင့်
ပုံမှန်မဟုတ်ဘဲ ပြီးဆုံးခဲ့ပြီး 24 နာရီအတွင်းနှင့် 24 နာရီနောက်တွင် ထပ်မံ run ခဲ့ကာ GAC assembly 3 ခုမှ 500 ကျော်အထိ load
လုပ်ခဲ့သည်။ synthetic log များတွင် ပျက်စီးနေသော ဖိုင်များ၊ ပြောင်းလဲထားသော ဖိုင်များနှင့် packaged app တစ်ခု၏ ဖိုင်တွဲ
ပါဝင်သည်။ သီးခြား Python reader တစ်ခုသည် log တိုင်း၏ field တိုင်းတွင် တူညီသော value ကို ပေးသည်။
[Parser မှန်ကန်မှု စစ်ဆေးခြင်း](../resources/validation.md#net-clr-usage-logs) ကို ကြည့်ပါ။

## နောက်ထပ် အသေးစိတ်များ { #further-details }

- [Prefetch](prefetch.md)၊ [Amcache](amcache.md) နှင့် [BAM](bam.md)- ပရိုဂရမ် run ခြင်း၏ အခြား သဲလွန်စများ
- [ပင်မဖိုင်ဇယား ($MFT)](mft.md) နှင့် [USN ဂျာနယ်](usn-journal.md)- log ဖိုင်များ၏ အချိန်များ
- [Microsoft: Ngen.exe နှင့် native image task](https://learn.microsoft.com/en-us/dotnet/framework/tools/ngen-exe-native-image-generator#native-image-task)
- [bohops: Investigating .NET CLR Usage Log Tampering Techniques For EDR Evasion](https://bohops.com/2021/03/16/investigating-net-clr-usage-log-tampering-techniques-for-edr-evasion/)
