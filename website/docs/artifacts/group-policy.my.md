# အုပ်စုမူဝါဒ { #group-policy }

**ဤကွန်ပျူတာသို့ စက်ဖွင့်ချိန်တွင် အလုပ်လုပ်မည့် စခရစ်ကို မည်သည့်မူဝါဒမှ ပေးပို့ခဲ့နိုင်သနည်း။**

စက်တွင်းကက်ရှ် မပြည့်စုံလျှင်ပင် Windows တွင် လင့်ခ် ကျန်နိုင်သည်။ စခရစ်ကို မှတ်ပုံတင်ထားရုံဖြင့် လုပ်ဆောင်ခဲ့ကြောင်း မသက်သေပြနိုင်ပါ။

## ရှာဖွေရမည့်နေရာများ { #sources }

မူဝါဒနှင့် သက်ရောက်သည့်နယ်ပယ်ကို သိနိုင်ရန် ဖိုင်တွဲဖွဲ့စည်းပုံကို ထိန်းသိမ်းပါ။ အလိုအလျောက် ပြန်လည်ဖတ်နိုင်ရန် hive ဖိုင်ဘေးရှိ ပြောင်းလဲမှုမှတ်တမ်းများကိုပါ သိမ်းပါ။ ဒိုမိန်းထိန်းချုပ်စက်၏ SYSVOL တွင်လည်း ပုံစံများ ရှိနိုင်သည်။

- `%SystemRoot%\System32\GroupPolicy` · `%SystemRoot%\System32\GroupPolicyUsers\<SID>`
- `%SystemRoot%\System32\GroupPolicy\DataStore\0\sysvol\<domain>\Policies\{GUID}`
- `%ProgramData%\Microsoft\Group Policy\History` · `%LOCALAPPDATA%\Microsoft\Group Policy\History`
- `%SystemRoot%\SYSVOL\domain\Policies\{GUID}`
- `SOFTWARE\Microsoft\Windows\CurrentVersion\Group Policy`
- `NTUSER.DAT\Software\Microsoft\Windows\CurrentVersion\Group Policy`

## ရင်းမြစ်နှစ်ခုလုံးကို ဖတ်ခြင်း { #commands }

```shell
juntei parse-file group-policy -d evidence/ -o policies.csv
juntei parse-registry group-policy -d evidence/ -o policy-state.csv
juntei parse-file group-policy -f Registry.pol -t jsonl
juntei parse-registry group-policy -f SOFTWARE -t jsonl
```

[`auto-parse`](../commands/auto-parse.md) → `<host>/SystemInformation/`

- `GroupPolicy.csv` (`group-policy`) — စက်တွင်းမူဝါဒများ၊ ကက်ရှ်ထဲရှိ ပုံစံများ၊ Registry ဆက်တင်များ၊ လုံခြုံရေးပုံစံများ၊ စိတ်ကြိုက်ဆက်တင်များနှင့် စခရစ်မှတ်ပုံတင်ထားမှုများ
- `Registry-GroupPolicy.csv` (`registry-group-policy`) — ကွန်ပျူတာနှင့် အသုံးပြုသူအလိုက် မူဝါဒလင့်ခ်များ၊ စာရင်းများ၊ မှတ်တမ်း၊ ဒိုမိန်းထိန်းချုပ်စက်များနှင့် လုပ်ဆောင်ချိန်များ

## ရလဒ်ကို ဖတ်နည်း { #interpretation }

`GPO-GUID` · `Domain` · `Host` · `Scope` · `User` · `UserSID` · `ItemUID` · `ExtensionGUID`

ရင်းမြစ်နှစ်ခုရှိ မူဝါဒ GUID နှင့် ဒိုမိန်းကို တိုက်ဆိုင်စစ်ပြီး စက်နှင့် အသုံးပြုသူမှတ်တမ်းများကို ခွဲပါ။ စိတ်ကြိုက်ဆက်တင်နှင့် တိုးချဲ့အစိတ်အပိုင်းတို့တွင် ကိုယ်ပိုင် ID ရှိသည်။ ကွက်လပ်ဖြစ်နေပါက ထိုအချက်ကို ရင်းမြစ်၌ မတွေ့ရပါ။

### အုပ်စုမူဝါဒဖိုင်များ { #files }

- `scripts.ini` · `psscripts.ini` → `Section`, `Order`, `Command`, `Parameters`. အမိန့်နှင့် ပါရာမီတာများကို တွဲစစ်ပါ။ အစဉ်အမှတ်သည် စခရစ်နံပါတ်၊ မူဝါဒစာရင်းအမှတ် သို့မဟုတ် INI စာကြောင်းနံပါတ် ဖြစ်သည်။ Juntei က အမိန့်ကို မလုပ်ဆောင်ပါ။
- `Registry.pol` · `GptTmpl.inf` · `Preferences\*.xml` → `Name`, `Action`, `KeyPath`, `ValueName`, `ValueType`, `ValueData`. ဆက်တင်နှင့် လုပ်ဆောင်ချက်ကို စစ်ပါ။ မူဝါဒက တန်ဖိုးတစ်ခုကို ဖျက်နိုင်သည်။ လက်ခံသူကို မသတ်မှတ်မီ မူရင်းဆက်တင်၏ ရွေးချယ်စည်းကမ်းများကို စစ်ပါ။
- `GPT.ini` → `Version`, `UserVersion`, `MachineVersion`. ပုံစံဗားရှင်း၏ အပေါ် ၁၆ ဘစ်က အသုံးပြုသူဆိုင်ရာ ပြောင်းလဲမှုများကို ရေတွက်ပြီး အောက် ၁၆ ဘစ်က စက်ဆိုင်ရာ ပြောင်းလဲမှုများကို ရေတွက်သည်။
- `GPO.cmt` · `comment.cmtx` → `PolicyComment` (`ValueData`, `Raw`).

### Registry ရှိ အုပ်စုမူဝါဒ အခြေအနေ { #registry }

- `GPLink-List` → `PolicyLink`. `GPO-List` → `PolicyList`. `History` · `DataStore` · `Shadow` · `ExtensionState`.
- `DisplayName` · `DSPath` · `FileSysPath` · `Link` · `Enabled` · `NoOverride` · `Disabled` · `AccessDenied` · `WQLFilterPass` · `Status` · `DCName`. လင့်ခ်က သက်ဆိုင်နိုင်သော မူဝါဒကို ညွှန်သည်။ စာရင်း၊ လုပ်ဆောင်မှုမှတ်တမ်း၊ ပိတ်ထားမှု၊ ဝင်ရောက်ခွင့်နှင့် WMI စစ်ထုတ်မှုရလဒ်ကို သီးခြားစစ်ပါ။ အမည်မှတ်တမ်းရှိမှသာ ဒိုမိန်းထိန်းချုပ်စက်ကို သတ်မှတ်ပါ။
- `Version` → `ContainerVersion`, `FileSystemVersion`. Registry စာရင်းတွင် နယ်ပယ်တစ်ခုတည်းအတွက် ဒိုက်ရက်ထရီနှင့် ဖိုင်စနစ်ဗားရှင်းများကို နှိုင်းယှဉ်ပါ။ ကွာခြားချက်ရှိလျှင် စုံစမ်းပါ။

### [`super-timeline`](../commands/super-timeline.md) { #timeline }

`Changed` · `KeyLastWritten` · `StartTime` · `EndTime` · `RefreshDateTimeRaw`

အချိန်ဇယားတွင် စိတ်ကြိုက်ဆက်တင် ပြင်ချိန် (UTC)၊ ကီးကို နောက်ဆုံးရေးချိန်၊ လုပ်ငန်းစချိန်နှင့် ပြီးချိန်ကို ခွဲဖော်ပြသည်။ အချိန်ဇုန်ကွာခြားချက် မသေချာသော ပြန်လည်မွမ်းမံချိန်နှင့် အချိန်မပါသော စခရစ်စာရင်းများကို မထည့်ပါ။

`RecordType` · `PolicySource` · `SourcePath` · `HiveType` · `TransactionLogStatus` · `LogsApplied` · `Problems` · `Raw`

ရင်းမြစ်လမ်းကြောင်း၊ မှတ်တမ်းအခြေအနေနှင့် ဖတ်ရှုမှုအမှားများကို စစ်ပါ။ မူရင်းဒေတာတွင် အခြားဆက်တင်များပါသည်။ XML မှ စကားဝှက်အကွက်များကို ဖုံးထားသော်လည်း အမိန့်ပါ အချက်များနှင့် Registry တွင် လျှို့ဝှက်ချက်များ ပါနိုင်သည်။

```text
SystemInformation/Registry-GroupPolicy.csv
PolicyLink   Machine   11111111-2222-3333-4444-555555555555   Enabled=1

SystemInformation/GroupPolicy.csv
Script       Machine   11111111-2222-3333-4444-555555555555   Startup   example.cmd
```

ဖိုင်မတွေ့ဘဲ Registry မှတ်တမ်းသာ ကျန်နေပါက စုဆောင်းမှု မပြည့်စုံခြင်း သို့မဟုတ် ကက်ရှ်အသစ်ပြောင်းထားခြင်း ဖြစ်နိုင်သည်။ လုပ်ဆောင်ခဲ့ကြောင်း မတင်ပြမီ ထိုစက်၏ ပရိုဆက်ဖန်တီးမှု ဖြစ်ရပ်များကို စစ်ပါ။

UTF-8 နှင့် UTF-16 စာသားတို့ကို ဖတ်နိုင်သည်။ 32 MiB ထက်ကြီးသော ဖိုင်များကို အမှားပြပြီး DTD ပါသော XML ကို ငြင်းပယ်သည်။ Registry မြင်ကွင်းတွင် လက်ရှိကီးများသာ ပါသည်။ ဖျက်ပြီးသည့် မှတ်တမ်းများအတွက် အထွေထွေ hive ဖတ်စနစ်ကို သုံးပါ။

```shell
juntei parse-registry read -f SOFTWARE --recover-deleted --key-regex 'Group Policy' -o keys.csv
```

## အသေးစိတ်အချက်များ { #further-details }

- [Microsoft Learn · Group Policy processing](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/manage/group-policy/group-policy-processing)
- [MS-GPOL · GPO list](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/78591ad0-0aac-40fe-befd-5249191f9b66) · [GPT.ini](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/59bb540a-64f4-4c52-9c55-5ca2fd2c0270)
- [MS-GPREG · Registry.pol](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpreg/5c092c22-bf6b-4e7f-b180-b20743d368f5) · [MS-GPSB · GptTmpl.inf](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpsb/fa15485d-ae9f-456e-a08f-81f2e5725a7e)
- [MS-GPSCR · Scripts](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpscr/ff1fd13e-1e18-4160-9b50-0263e108e5e1) · [MS-GPPREF · XML](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gppref/55d49337-d652-4268-95b2-cfdf21e99ca4)
- [Microsoft Learn · Group Policy Preferences history](https://learn.microsoft.com/en-us/troubleshoot/windows-server/group-policy/remove-this-item-if-it-is-no-longer-applied-option)
