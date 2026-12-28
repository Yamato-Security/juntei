# WMI သိုလှောင်ရုံ { #wmi-repository }

**မည်သည့်ဖြစ်ရပ်ကြောင့် သိမ်းထားသည့် command သို့မဟုတ် script စတင်မည်နည်း။ မည်သည်ကို လုပ်ဆောင်မည်နည်း။**

Windows Management Instrumentation (WMI) ဖြင့် စီမံသူက အခြေအနေတစ်ခုဖြစ်လျှင် လုပ်ဆောင်ရန် သတ်မှတ်နိုင်သည်။ ဥပမာ service ပြောင်းလဲလျှင် စာတစ်စောင် မှတ်တမ်းတင်နိုင်သည်။ စက်ကိုပြန်စတင်ပြီးနောက်လည်း Windows က subscription ကို ဆက်သိမ်းထားနိုင်သည်။ ပုံမှန်ဟုတ်မဟုတ် အကဲဖြတ်ရန် အခြေအနေ၊ လုပ်ဆောင်ချက်နှင့် အကောင့်ကို တွဲစစ်ပါ။

**အညွှန်းထဲတွင် subscription ပါရှိရုံဖြင့် ဖွင့်ထားကြောင်း သို့မဟုတ် အလုပ်လုပ်ဖူးကြောင်း အတည်မပြုနိုင်ပါ။**

## ကိုက်ညီသည့် မိတ္တူတစ်စုံ ရယူခြင်း { #collection }

စက်တစ်လုံးတည်း၏ snapshot တစ်ခုတည်းမှ ဒေတာဖိုင်၊ အညွှန်းနှင့် mapping ဖိုင်အားလုံးကို အတူထားပါ။ ဖတ်နိုင်သည့် mapping အနည်းဆုံးတစ်ခု လိုသည်။ အခြားအချိန်မှ မိတ္တူသည် အခြားစာမျက်နှာများကို ညွှန်နိုင်သည်။ သိုလှောင်ရုံကို ပြန်မတည်ဆောက်ဘဲ မိတ္တူဖြင့်သာ စစ်ပါ။

```text
Windows\System32\wbem\Repository\
├── OBJECTS.DATA
├── INDEX.BTR
├── MAPPING1.MAP
├── MAPPING2.MAP
└── MAPPING3.MAP
```

## Juntei ဖြင့် ဖတ်ခြင်း { #parsing }

ဖိုင်တွဲအဆင့်ဆင့် ရှာရန် `-d`၊ ဒေတာဖိုင်တစ်ခုအတွက် `-f` ကို သုံးပါ။ မူလစက်တစ်လုံးတည်းကို သိရှိမှသာ `--computer` သတ်မှတ်ပါ။ `-o` မပါဘဲ `-t` သုံးလျှင် stdout သို့ ထုတ်သည်။ ဖိုင်အတွက် ပုံသေမှာ CSV ဖြစ်သည်။ စာကြောင်းများစွာပါသည့် script အတွက် JSONL သုံးရလွယ်သည်။

```bash
juntei parse-file wmi-repository -d evidence/ -o wmi.csv
juntei parse-file wmi-repository -f Repository/OBJECTS.DATA --computer LAB01 -o wmi.jsonl -t jsonl
juntei auto-parse -d evidence/ -o parsed/ -j combined.jsonl
```

`auto-parse` → `parsed/<host>/Persistence/WMIRepository.csv` · `WMIRepository-logs.txt`

## Subscription ကို ခြေရာခံခြင်း { #subscriptions }

`Binding` အတန်းမှ စပါ။ စက်နှင့် မူရင်းဖိုင် အတူတူအတွင်း `FilterRecordID` နှင့် `ConsumerRecordID` ကို `RecordID` နှင့် တိုက်ပါ။ Filter က Windows စောင့်ကြည့်မည့်အရာကို သတ်မှတ်ပြီး consumer က လုပ်ဆောင်ချက်ကို သတ်မှတ်သည်။ စောင့်ကြည့်သည့် namespace နှင့် subscription သိမ်းသည့် namespace ကွဲနိုင်သည်။

```bash
jq -c 'select(.RecordType == "Binding") | {SourceFile, RecordID, FilterRecordID, ConsumerRecordID}' wmi.jsonl
```

`tests/wmi_repository_cli.rs` · `LAB01` · `root\Lab`

| `RecordType` | `RecordID` | အကွက် |
| --- | --- | --- |
| `Binding` | `9.108` | `FilterRecordID = 6.106` · `ConsumerRecordID = 7.107` |
| `Filter` | `6.106` | `EventNamespace = root\Other` · `Query = SELECT * FROM Example` |
| `Consumer` | `7.107` | `Name = Viewer` · `ScriptingEngine = Demo` |

`Resolved` · `Unresolved` · `Ambiguous` · `MissingReference` · `UnsupportedReference`

ပျောက်ဆုံး၊ အဝေးရောက်၊ မသဲကွဲ သို့မဟုတ် မပံ့ပိုးသည့် အညွှန်းများကို မူလစာသားအတိုင်း ထားသည်။ ပစ်မှတ်မတွေ့ခြင်းသည် စုဆောင်းမှုမပြည့်စုံခြင်း ဖြစ်နိုင်သည်။ အမည်ဆင်တူရုံဖြင့်ဖြစ်စေ မိတ္တူမတူဘဲဖြစ်စေ မဆက်ပါနှင့်။

ဖန်တီးသူအဖြစ် စီမံသူအုပ်စုကို မှတ်ထားနိုင်သည်။ ဖန်တီးသူ၊ လုပ်ဆောင်မည့်အကောင့်နှင့် လက်ရှိဝင်ထားသူ မတူနိုင်ပါ။

မျှော်လင့်သည့် ဆော့ဖ်ဝဲစာရင်းနှင့် လုပ်ဆောင်ချက်ကို တိုက်ပါ။ WMI Activity မှတ်တမ်း သို့မဟုတ် Sysmon 19–21 တွင် မှတ်ပုံတင်မှုကို ရှာပါ။ လုပ်ဆောင်ခဲ့ကြောင်း အတည်ပြုရန် Security 4688 သို့မဟုတ် Sysmon 1 ကဲ့သို့ process ဖန်တီးမှုကို သီးခြားရှာပါ။ Script စာသားအားလုံးကို မယုံကြည်ရသော ဒေတာအဖြစ် သဘောထားပါ။

## အထွက်အကွက်များ { #fields }

| အကွက် | ဖတ်ရှုနည်း |
| --- | --- |
| `RecordType`, `State` | အတန်းအမျိုးအစားနှင့် ဖတ်နိုင်မှုအခြေအနေ။ Class က ဖွဲ့စည်းပုံကိုပြပြီး instance က တန်ဖိုးများကို သိမ်းသည်။ |
| `Comp`, `CompSource` | စက်နှင့် အမည်ရရှိရာ။ အလိုအလျောက်စိစစ်မှုတွင် စက်ရှာတွေ့ပုံကို မှတ်သည်။ မသိလျှင် ဗလာထားသည်။ |
| `User`, `UserSource`, `CreatorSID` | ဖန်တီးသူ၏ SID နှင့် ရနိုင်သည့် စံအမည်။ မသိသော SID ကို နံပါတ်အတိုင်းထားသည်။ |
| `Namespace`, `NamespaceSource`, `ChildNamespace` | Namespace၊ ရှာဖွေသည့်အခြေခံနှင့် အဆင့်အောက် namespace ၏ လမ်းကြောင်းအပြည့်။ |
| `NamespaceOwnerSID`, `NamespaceDACL` | Namespace လုံခြုံရေးဖော်ပြချက်ရှိ ပိုင်ရှင်နှင့် ခွင့်ပြုချက်များကို မူလအစဉ်အတိုင်း ပြသည်။ Access mask သည် WMI အခွင့်အရေးကိန်းဖြစ်သည်။ မူရင်း byte များကို properties ထဲတွင် ထားသည်။ |
| `Class`, `SuperClass`, `Name` | Class၊ မိခင် class နှင့် ရှိလျှင် instance အမည်။ |
| `EventNamespace`, `QueryLanguage`, `Query`, `EventAccess` | Filter ကပေးသော ဖြစ်ရပ်ရင်းမြစ်၊ query ဘာသာ၊ အခြေအနေနှင့် ဝင်ရောက်ခွင့်ကန့်သတ်ချက်။ |
| `ExecutablePath`, `CommandLineTemplate` | သိမ်းထားသည့် ပရိုဂရမ်နှင့် command ပုံစံ။ Argument တွင် အစားထိုးတန်ဖိုး ပါနိုင်သည်။ |
| `ScriptingEngine`, `ScriptFileName`, `ScriptText` | Script engine၊ ရည်ညွှန်းထားသည့် ဖိုင်နှင့် တိုက်ရိုက်ရေးထားသည့် စာသား။ ဖိုင်အမည်သာရှိလျှင် ဖိုင်ထဲမှ စာသား မပါပါ။ |
| `Filter`, `Consumer`, `MaintainSecurityContext` | မူလ filter နှင့် consumer လမ်းကြောင်းများ၊ security context ကို ဆက်ထိန်းရန် သတ်မှတ်ချက်။ |
| `FilterStatus`, `FilterRecordID`, `ConsumerStatus`, `ConsumerRecordID` | အစွန်းနှစ်ဖက်ကို ဖြေရှင်းသည့် ရလဒ်နှင့် တစ်ခုတည်းသေချာမှ တွဲပေးသည့် စက်တွင်းမှတ်တမ်း ID။ |
| `ClassTimeUTC`, `InstanceTime1UTC`, `InstanceTime2UTC` | UTC ဖြင့် ခေါင်းစီးအချိန်များဖြစ်သည်။ ဖန်တီးချိန် မဟုတ်ပါ။ [အချိန်ဇယား](#timeline-behavior) ကိုကြည့်ပါ။ |
| `Properties` | Class ၏ property အမျိုးအစားများ သို့မဟုတ် instance ၏ အမျိုးအစားပါ တန်ဖိုးများ။ CSV တွင် တူညီသည့် JSON ကို ကွက်တစ်ကွက်၌ ထားသည်။ `CIMObjectOffset` သည် ဒေတာအတွင်း တည်နေရာကို ညွှန်သည်။ ထည့်သွင်းထားသည့် object များကို အဆင့်ဆင့် မဖြည်ပါ။ |
| `SourceFile`, `IndexFile`, `MappingFile`, `MappingGeneration` | နှိုင်းရမူရင်းလမ်းကြောင်းနှင့် ဖိုင်တွဲတူ အဖော်ဖိုင်အမည်များ။ အသုံးပြုနိုင်သည့် နောက်ဆုံး mapping မျိုးဆက်ကို ရွေးသည်။ |
| `IndexKey`, `IndexPage`, `RecordID` | အညွှန်းလမ်းကြောင်း၊ အညွှန်းစာမျက်နှာနှင့် object အမှတ် (logical page နှင့် entry ID)။ မူရင်းဖိုင်ကိုပါ ထည့်စဉ်းစားပါ။ |
| `LogicalPage`, `Offset`, `Size` | Object ၏ logical page၊ ပထမပိုင်း၏ byte တည်နေရာနှင့် အညွှန်းမှ byte အရှည်။ နောက်စာမျက်နှာများ ဆက်တိုက်မဖြစ်နိုင်ပါ။ |
| `Problems` | ဖတ်ခြင်း သို့မဟုတ် ဖြည်ခြင်းအမှားများ။ တန်ဖိုးမရှိဟု မဆုံးဖြတ်မီ စစ်ပါ။ |

## အချိန်ဇယား { #timeline-behavior }

ခေါင်းစီးအချိန်များသည် object ကို ဖန်တီးချိန် သို့မဟုတ် ပြောင်းလဲချိန် မဟုတ်ပါ။ Windows 11 တွင် စမ်းသပ်ရာ WMI service လည်ပတ်နေစဉ် ရေးသားသည့် class နှင့် instance တိုင်းသည် service က သိုလှောင်ရုံကို ဖွင့်ခဲ့သည့်အချိန်ကို ရရှိပြီး ရေးသားမှုတစ်ကြိမ်လျှင် 100 နာနိုစက္ကန့် တိုးသည်။ Service စတင်ပြီး ရက်အတန်ကြာမှ ဖန်တီးသည့် object တွင်လည်း စတင်ချိန်ကိုသာ ပြသည်။ `InstanceTime2UTC` သည် instance ၏ class ၏ `ClassTimeUTC` နှင့် တူညီသည်။

`ClassTimeUTC` နှင့် `InstanceTime1UTC` က Windows သည် object ကို ထိုအချိန် သို့မဟုတ် ၎င်းနောက်ပိုင်းတွင် နောက်ဆုံးရေးခဲ့ကြောင်းကိုသာ ပြသည်။ ထို့ကြောင့် `super-timeline` သည် WMI အတန်းများကို အချိန်ဇယားတွင် မထည့်ဘဲ အချိန်မဲ့ဟု ရေတွက်သည်။ မှတ်ပုံတင်ချိန်ကို သိရန် WMI Activity မှတ်တမ်း သို့မဟုတ် Sysmon 19–21 ကို ကြည့်ပါ။

## အကျုံးဝင်မှုနှင့် ကန့်သတ်ချက်များ { #limits }

Juntei သည် ဖိုင်တစ်ခုတည်းမှ object map နှင့် index map ကို အတွဲလိုက် သုံးသည်။ မျိုးဆက်တူ မိတ္တူများ ကွာခြားပါက ပြည့်စုံသောအတွဲကို ဦးစားပေးပြီးမှ မှတ်တမ်းအများဆုံး ဖတ်နိုင်သည့်အတွဲကို ရွေးသည်။ ပိုသစ်သည့် မျိုးဆက်မှ object တစ်ခုမျှ ဖတ်မရမှသာ ပိုဟောင်းသည့် မျိုးဆက်ကို စမ်းသည်။ ဖတ်မရသည့် map ဖိုင် ရှိပါကလည်း ၎င်း၏ မျိုးဆက်ကို မသိနိုင်ပြီး အသစ်ဆုံး ဖြစ်နိုင်သဖြင့် ရလဒ်ကို မပြည့်စုံဟု သတ်မှတ်သည်။ ရွေးထားသည့်မိတ္တူနှင့် အကြောင်းရင်းကို `MappingFile` နှင့် `Problems` တွင် ကြည့်ပါ။

မိတ္တူများကို နှိုင်းယှဉ်ရာတွင် Juntei သည် အချိန်မှတ်တမ်းများ၊ ဖန်တီးသူ၏ SID နှင့် namespace ခွင့်ပြုချက်များကို စစ်ဆေးသည်။ မှတ်တမ်းအရေအတွက်နှင့် ပြဿနာအရေအတွက် တူညီပါက အစွန်းနှစ်ဖက်လုံးကို ရှာဖွေတွေ့ရှိသည့် binding ပိုများသော မိတ္တူကို ဦးစားပေးသည်။ ထို့နောက် ရှာဖွေတွေ့ရှိသည့် အစွန်းစုစုပေါင်းကို နှိုင်းယှဉ်သည်။ တူညီနေသေးပါက ဖိုင်အမည်အလိုက် စီထားသည့် ပထမဖိုင်ကို ရွေးပြီး ရမှတ်တူကြောင်း ဖော်ပြသည်။

`Indexed` သည် ရွေးထားသည့် အညွှန်းမှ ရရှိခြင်းဖြစ်သည်။ `IndexWithWarnings` သည် သိုလှောင်ရုံပြဿနာကို ပြသည်။ `Partial` က ဖတ်နိုင်သည့် အကွက်များကို ထိန်းထားသည်။ `Undecoded` က အဝင် သို့မဟုတ် object ပြဿနာကို ပြသည်။ ဤအခြေအနေများဖြင့် လက်ရှိအသုံးပြုသည့် subscription နှင့် ဖျက်ပြီးသားကို မခွဲနိုင်ပါ။

[Persistence Hunter](../persistence-hunter/index.md#wmi_event_subscription) က ဖျက်ပြီးနောက် ကျန်ရစ်နိုင်သည့် စာသားများကို ဒေတာအကြမ်းမှ သီးခြားရှာသည်။ သိုလှောင်ရုံပြန်တည်ခြင်း သို့မဟုတ် စာမျက်နှာပြန်သုံးခြင်းက သက်သေအဟောင်းကို ဖျက်နိုင်သည်။ နည်းနှစ်မျိုးလုံးသည် လက်ရှိ WMI provider များကို မစာရင်းပြုပါ။

Vista ခေတ် 2.2 ပုံစံနှင့် စာလုံး 64 လုံးပါ ID များကို ဖတ်နိုင်သည်။ XP ပုံစံဟောင်းကို မပံ့ပိုးပါ။ အညွှန်းလိုက်ရှာမှုနှင့် ဖြည်သည့်ဒေတာ ကန့်သတ်ချက်များသည် သိုလှောင်ရုံဖိုင်အရွယ်အစားနှင့်အတူ တိုးလာသဖြင့် ဆာဗာ၏ သိုလှောင်ရုံကြီးကိုလည်း အပြည့်ဖတ်သည်။ ဆက်ခံမှုအနက်ကိုလည်း ကန့်သတ်ထားသည်။ ကန့်သတ်ချက်တစ်ခုခုသို့ ရောက်သည့်အခါ အထွက်တွင် အသိပေးသည်။

Windows 7၊ Windows 10 22H2၊ Windows 11 နှင့် Windows Server 2016၊ 2019 တွင် စမ်းသပ်ထားသည်။

## အသေးစိတ် { #further-details }

- [`parse-file wmi-repository`](../commands/execution.md#parse-file-wmi-repository) · [WMI သိုလှောင်ရုံ](../resources/validation.md#wmi-repository)
- Microsoft Learn · [WMI](https://learn.microsoft.com/en-us/windows/win32/wmisdk/receiving-events-at-all-times) · [`__EventFilter`](https://learn.microsoft.com/en-us/windows/win32/wmisdk/--eventfilter) · [`__FilterToConsumerBinding`](https://learn.microsoft.com/en-us/windows/win32/wmisdk/--filtertoconsumerbinding)
- [Sysmon 1, 19–21](https://learn.microsoft.com/en-us/sysinternals/downloads/sysmon) · [Security 4688](https://learn.microsoft.com/en-us/windows/security/threat-protection/auditing/event-4688)
- [Joachim Metz, dtformats](https://github.com/libyal/dtformats/blob/main/documentation/WMI%20repository%20file%20format.asciidoc) · [Mandiant FLARE, python-cim](https://github.com/mandiant/flare-wmi/tree/master/python-cim) · [Sootmark WMI](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)
