# Microsoft Defender ကာကွယ်မှု မှတ်တမ်းများ { #microsoft-defender-protection-logs }

## Log များတွင် မှတ်တမ်းတင်သည့်အရာ { #what-the-logs-record }

Microsoft Defender သည် event log များနှင့် သီးခြားစွာ troubleshooting အတွက် ကိုယ်ပိုင် text log များကို ရေးသားသည်။
Event log များ လှည့်ပတ်ထပ်ရေးခံရပြီးနောက် သို့မဟုတ် ရှင်းလင်းခံရပြီးနောက်တွင်ပင် ဤ log များတွင် ဘာ run ခဲ့သည်နှင့် ဘာတွေ့ခဲ့သည်ကို
မကြာခဏ ကျန်ရှိနေတတ်သည်။ `parse-file defender-logs` သည် အောက်ပါတို့ကို ဖတ်သည်-

- **Protection log (ကာကွယ်မှု မှတ်တမ်း) များ** (`MPLog-<date>-<time>.log`):
  - Defender က ဖိုင်များကို scan လုပ်ပေးခဲ့သော program များ၊ program တစ်ခုစီ၏ process ID နှင့် scan လုပ်ရာတွင်
    အချိန်အကြာဆုံး ကုန်ခဲ့သော ဖိုင် (`EstimatedImpact`) တို့နှင့်အတူ၊ process scan တစ်ခု၏ အရေအတွက်များ (`ProcessCounts`)၊
  - detection များ (`DetectionAdd`၊ `DetectionEvent`)၊ ၎င်းတို့အပေါ် ဘာလုပ်ခဲ့သည် (`DetectionClean`၊ `ThreatAction`) နှင့်
    ၎င်းတို့ကို တွေ့ရှိခဲ့သော scan များ (`ResourceScan`)၊
  - Defender ဖော်ပြခဲ့သော command line များ (`Threat`၊ `Lowfi`) နှင့် process memory အတွင်းရှိ scan များနှင့် detection များ
    (`EmsScan`၊ `EmsDetection`)၊
  - cloud တွင် lookup လုပ်ခဲ့သော ဖိုင်များ ၎င်းတို့၏ SHA-1 နှင့် SHA-256 နှင့်အတူ (`SdnQuery`)၊ file system filter က block
    လုပ်ခဲ့သော သို့မဟုတ် scan မလုပ်နိုင်ခဲ့သော ဖိုင်များ (`BlockedFile`၊ `UnsuccessfulScan`)၊ Defender က ၎င်းတို့၏ စီရင်ချက်ကို
    cache လုပ်ခြင်း ရပ်လိုက်သော ဖိုင်များ (`FilterCachingDisabled`) နှင့် ဖိုင်များ၏ မူလအမည်များ (`OriginalFileName`)၊
  - behavior monitoring telemetry- process တစ်ခု၊ ၎င်း၏ ID၊ image path၊ SHA-256 နှင့် ၎င်း ကိုက်ညီခဲ့သော behavior signature
    (`BmTelemetry`)၊
  - path နှင့် process exclusion များ (`Exclusion`၊ `ProcessExclusion`)၊ real-time protection setting များနှင့် ပြောင်းလဲမှုများ
    (`RtpPerf`၊ `RtpConfigChange`) နှင့် service log header များ (`LogHeader`)။
- **Detection log များ** (`MPDetection-<date>-<time>.log`): service ၏ စတင်မှုများနှင့် ရပ်တန့်မှုများ၊ product၊ engine နှင့်
  signature များ၏ version များ (`ServiceStarted`၊ `ServiceStopped`၊ `Version`)။

ဤ log များရှိ စာကြောင်းအများစုသည် Defender ၏ ကိုယ်ပိုင် troubleshooting message များ ဖြစ်သည်။ Juntei သည် အထက်တွင်
ဖော်ပြထားသော entry များကို export လုပ်သည်။

<span class="evidence-strength">အကောင်းဆုံး ကောက်ချက်:</span> Defender သည် entry ကို မှတ်တမ်းတင်ထားသော အချိန်တွင်
မှတ်တမ်းတင်ခဲ့သည်။ `EstimatedImpact` သို့မဟုတ် `BmTelemetry` entry ရှိ program သည် Defender က ၎င်းအတွက် scan လုပ်ခဲ့ချိန်တွင်
run နေခဲ့သည်။ Detection သည် ထုတ်ကုန်၏ စီရင်ချက် ဖြစ်သည်- ၎င်းက ခြိမ်းခြောက်မှု run ခဲ့ကြောင်း မပြသလို remediation entry
တစ်ခုကလည်း ခြိမ်းခြောက်မှုကို လုံးဝ ဖယ်ရှားခဲ့ကြောင်း မပြပါ။

## တည်နေရာနှင့် စုဆောင်းခြင်း { #location-and-collection }

```text
C:\ProgramData\Microsoft\Windows Defender\Support\MPLog-<date>-<time>.log
C:\ProgramData\Microsoft\Windows Defender\Support\MPDetection-<date>-<time>.log
```

Directory input နှင့် `auto-parse` သည် log များကို ၎င်းတို့၏ အမည်ဖြင့် မည်သည့် ဖိုင်တွဲတွင်မဆို ရှာဖွေသည်။ `Support` ရှိ
Defender ၏ အခြားဖိုင်များ ဥပမာ `MpCmdRun.log` သည် အခြား format များ ဖြစ်ပြီး ၎င်းတို့ကို မဖတ်ပါ။ Defender သည်
အချိန်ကြာလာသည်နှင့်အမျှ log အသစ်များကို စတင်ပြီး ၎င်းတို့အနက် အချို့ကိုသာ ထိန်းထားသောကြောင့် log များ မည်မျှ နောက်ကြောင်းပြန်
ရောက်သည်မှာ ကွဲပြားသည်။ `Support` ဖိုင်တွဲ တစ်ခုလုံးကို စုဆောင်းပါ။ Kumade သည် ၎င်းကို Defender ဖိုင်တွဲ၏ ကျန်အပိုင်းနှင့်အတူ
မူလအတိုင်း စုဆောင်းသည်။

Detection history နှင့် quarantine တို့သည် သီးခြား artifact များ ဖြစ်သည်- [Defender ရှာဖွေတွေ့ရှိမှု မှတ်တမ်း](defender-history.md)
နှင့် [Defender သီးခြားခွဲထားသော ဒေတာ](defender-quarantine.md) ကို ကြည့်ပါ။

## စိစစ်သူများ သတိပြုရန် { #analyst-cautions }

- **အချိန်များ။** `TimeZone` က `Time` တစ်ခုစီကို မည်သို့ ရေးထားသည်ကို ဖော်ပြသည်-
  - `UTC`: စာကြောင်းသည် `Z` ဖြင့် အဆုံးသတ်သော သို့မဟုတ် offset ပါသော အချိန်ကို ရေးပြီး Juntei က ၎င်းကို UTC အဖြစ်
    ပြောင်းသည်။ ပိုသစ်သော log များသည် `Z` မပါသော အချိန်များကိုလည်း ရေးသည်- header (`Current time: … UTC`) သည် ၎င်း၏
    ပထမဆုံး အချိန်ပါသော စာကြောင်းနှင့် 60 စက္ကန့်အတွင်း ရှိသော service log အတွင်းတွင် ၎င်းတို့ကို UTC အဖြစ် ဖတ်သည်။
  - `Local`: resource scan နှင့် threat action block များသည် ကွန်ပျူတာ၏ local time ကို လကို ရှေ့ထား၍ ရေးသည်
    (`03-10-2022 14:49:22`)။ ထိုအခါ `Time` တွင် offset မပါပါ- `super-timeline` သည် ၎င်းကို `--assume-offset` ပါမှသာ
    အသုံးပြုသည်။
  - `Unknown`: detection log ၏ အချိန် သို့မဟုတ် header က UTC ဖြစ်ကြောင်း မပြသော log ၏ စာကြောင်းကဲ့သို့ zone မပါဘဲ
    ရေးထားသော အခြား အချိန်။

  Juntei သည် ဖိုင်၏ ကိုယ်ပိုင်အချိန်များမှ အချိန်ကို ဘယ်တော့မှ မယူပါ။
- **Behavior monitoring entry ကို ၎င်း၏ process ဖန်တီးချိန်ဖြင့် အချိန်သတ်မှတ်သည်**- Defender ရေးသော FILETIME
  (`ProcessCreationTime`) မှ ယူသည်။ Block သည် Defender ရေးခဲ့သော local time (`Details` ရှိ `CreationTime`) ကိုလည်း
  ထိန်းထားသည်။
- **Process scan တစ်ခု၏ အရေအတွက်များတွင် ကိုယ်ပိုင်အချိန် မရှိပါ။** `ProcessCounts` သည် ၎င်းရှေ့ရှိ အချိန်ပါသော
  စာကြောင်း၏ အချိန်ဖြစ်သည့် scan ၏ စတင်ချိန်ကို ယူသည်။
- **Exclusion စာကြောင်းများတွင် Defender ၏ ကိုယ်ပိုင် exclusion များလည်း ပါဝင်သည်။** Real-time protection စတင်တိုင်း
  Defender သည် ၎င်း၏ exclusion များကို ရေးပြီး ၎င်း၏ ကိုယ်ပိုင် program များနှင့် Windows Error Reporting အတွက် built-in
  exclusion များလည်း ပါဝင်သည်။ Exclusion စာကြောင်း၏ အချိန်သည် Defender က ၎င်းကို ရေးခဲ့သည့်အချိန် ဖြစ်ပြီး exclusion ကို
  ထည့်ခဲ့သည့်အချိန် မဟုတ်ပါ။
- **Path များကို Defender ရေးထားသည့်အတိုင်း ထားသည်**- drive letter path၊ `\Device\HarddiskVolume<n>` path သို့မဟုတ်
  `\\?\` path ဖြစ်ပြီး တစ်ခါတစ်ရံ archive member (`->`) ပါသည်။

## Juntei ဖြင့် ခွဲခြမ်းစိတ်ဖြာခြင်း { #parse-with-juntei }

```text
Usage: juntei parse-file defender-logs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find MPLog-*.log and MPDetection-*.log
  -f, --file <FILE>      Parse one log

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file defender-logs -d evidence/ -o defender-logs.csv
juntei parse-file defender-logs -d evidence/ -t jsonl \
  | jq 'select(.EntryType == "DetectionAdd" or .EntryType == "Threat")'
juntei parse-file defender-logs -f MPLog-20220310-113238.log -o mplog.csv
```

မူလဖိုင်ပုံစံမှာ CSV ဖြစ်သည်။ `-t csv`၊ `-t json` သို့မဟုတ် `-t jsonl` ပါပြီး `-o` မပါလျှင် record များကို stdout သို့
ရေးသည်။ ရွေးချယ်စရာနှစ်ခုလုံး မပါလျှင် အနှစ်ချုပ်သာ ပြသည်- ရေတွက်ထားသော log များနှင့် entry များ၊ အများဆုံး
အမည်ဖော်ပြခံရသော ခြိမ်းခြောက်မှုများနှင့် log တွင် မှတ်တမ်းတင်ထားသော exclusion များ။ ရှိပြီးသား output ကို ထပ်ရေးရန် `-C`
ထည့်ပါ။ `-C` ပါသော်လည်း output ကို input ဖိုင်တစ်ခုခုပေါ်သို့ ဘယ်တော့မှ ထပ်မရေးပါ။

Juntei သည် entry တစ်ခုလျှင် record တစ်ခုကို ဖိုင်နှင့် စာကြောင်း အစီအစဉ်အတိုင်း ရေးသည်။ ပျက်စီးမှုက run ကို မရပ်တန့်စေပါ။
Byte order mark သာ ပါသော detection log ကဲ့သို့ ဗလာ log ကို ဖော်ပြပြီး ကျော်သွားသည်။ အဆုံးမတိုင်မီ ပြတ်တောက်နေသော block
သို့မဟုတ် မှန်ကန်သော UTF-16 သို့မဟုတ် UTF-8 မဟုတ်သော စာသားသည် ၎င်း၏ record များကို ထိန်းထားပြီး `Problems` က
ဘာမှားနေသည်ကို ဖော်ပြသည်။

## ထုတ်ယူမှု field များ { #output-fields }

| Field | အဓိပ္ပာယ်ဖော်ပုံ |
|---|---|
| `Time` | Entry ၏ အချိန်- UTC (RFC 3339၊ `Z` ဖြင့် အဆုံးသတ်) သို့မဟုတ် log က ၎င်း၏ zone ကို မရေးသည့်အခါ offset မပါသော အချိန် (`YYYY-MM-DD HH:MM:SS`)။ တိကျမှုသည် ရေးထားသည့်အတိုင်း ဖြစ်သည်။ Protection မစတင်မီ ရေးခဲ့သော real-time protection log (`RTP Start:N/A`) ကဲ့သို့ entry တွင် အချိန် မပါလျှင် ဗလာ။ |
| `TimeZone` | `UTC`၊ `Local` သို့မဟုတ် `Unknown`။ အထက်ရှိ သတိပြုရန်များကို ကြည့်ပါ။ |
| `Log` | `MPLog` သို့မဟုတ် `MPDetection`။ |
| `EntryType` | `EstimatedImpact`၊ `ProcessCounts`၊ `DetectionAdd`၊ `DetectionEvent`၊ `DetectionClean`၊ `ThreatAction`၊ `ResourceScan`၊ `Threat`၊ `Lowfi`၊ `EmsScan`၊ `EmsDetection`၊ `SdnQuery`၊ `BlockedFile`၊ `UnsuccessfulScan`၊ `FilterCachingDisabled`၊ `OriginalFileName`၊ `BmTelemetry`၊ `Exclusion`၊ `ProcessExclusion`၊ `RtpPerf`၊ `RtpConfigChange`၊ `LogHeader`၊ `ServiceStarted`၊ `ServiceStopped` သို့မဟုတ် `Version`။ |
| `ThreatName` | `Trojan:BAT/Vigorf.A` ကဲ့သို့ ခြိမ်းခြောက်မှု သို့မဟုတ် signature အမည်။ |
| `Process` | Process- Defender က scan လုပ်ပေးခဲ့သော program၊ block လုပ်ခံရသော ဖိုင်ကို ဖွင့်ခဲ့သော process၊ memory အတွင်း scan လုပ်ခံရသော process သို့မဟုတ် behavior monitoring entry ၏ image path။ |
| `ProcessID` | Defender ရေးခဲ့သော process ID။ |
| `Path` | Entry နှင့် သက်ဆိုင်သော ဖိုင်- detect၊ scan၊ block၊ lookup သို့မဟုတ် exclude လုပ်ခံရသော ဖိုင်။ |
| `CommandLine` | `Threat` သို့မဟုတ် `Lowfi` entry ၏ command line။ ရှာတွေ့သည့် ပစ်မှတ်သည် `CmdLine:` ဖြင့်စပါက `;internalCmdLine:` အမှတ်အသား ရှိလျှင် ယင်းမတိုင်မီအထိ command ကိုလည်း ပြသည်။ ပစ်မှတ်အပြည့်အစုံကို `Details` တွင် သိမ်းထားသည်။ |
| `SHA1` | ဖိုင်တစ်ခု၏ SHA-1- cloud lookup ၏ ဖိုင် သို့မဟုတ် threat action က လုပ်ဆောင်ခဲ့သော ဖိုင်။ |
| `SHA256` | ဖိုင်တစ်ခု၏ SHA-256- cloud lookup ၏ ဖိုင် သို့မဟုတ် behavior monitoring entry ၏ image။ |
| `Action` | `MP_THREAT_ACTION_QUARANTINE` သို့မဟုတ် `quarantine` ကဲ့သို့ လုပ်ဆောင်ခဲ့သည့်အရာ။ |
| `Details` | အခြား value တိုင်း၊ Defender ရေးခဲ့သော label အောက်တွင် ရေးထားသည့် အစီအစဉ်အတိုင်း (CSV တွင် `Label: value; …`)။ JSON တွင် ထို value များ၏ object တစ်ခု ဖြစ်သည်။ Block ၏ resource များကဲ့သို့ တစ်ကြိမ်ထက်ပို၍ ရေးထားသော label တွင် ၎င်း၏ value အားလုံးကို list တစ်ခုအဖြစ် ထားသည်။ |
| `SourceFile` | ဖတ်ခဲ့သော ဖိုင်၊ input directory မှ relative path သို့မဟုတ် `-f` ဖြင့်ဆိုလျှင် ၎င်း၏ အမည်။ |
| `Line` | Entry စတင်သည့် စာကြောင်း။ |
| `Problems` | အဆုံးမတိုင်မီ ပြတ်တောက်နေသော block၊ မမှန်ကန်သော စာသား သို့မဟုတ် Unicode မဟုတ်သော path။ ဖုံးကွယ်မထားပါနှင့်။ |

ကိုယ်ပိုင် column ရှိသော value ကို `Details` တွင် ထပ်မဖော်ပြပါ။ Entry တစ်ခုက label တစ်ခုကို တစ်ကြိမ်ထက်ပို၍ ရေးသည့်အခါ
ပထမ value သည် column ထဲတွင် ရှိပြီး ကျန် value များသည် `Details` တွင် ကျန်ရှိသည်။ JSON နှင့် JSONL သည် တူညီသော field
များကို ထိန်းထားသည်- `Line` သည် နံပါတ်၊ `Problems` သည် စာရင်း ဖြစ်ပြီး ဗလာ value များသည် `null` ဖြစ်သည်။

## Timeline အပြုအမူ { #timeline-behavior }

`auto-parse` သည် record များကို `SecurityProducts/DefenderLogs.csv` (သို့မဟုတ် `.json`/`.jsonl`) အဖြစ် သိမ်းဆည်းပြီး
ပေါင်းစပ်ထားသော `-j` timeline ထဲသို့ ထည့်သည်။ `-Z` ပါလျှင် UTC အချိန်များကို ထို offset ဖြင့် ပြသည်။ local နှင့် unknown
အချိန်များကို မူလအတိုင်း ထားသည်။ `super-timeline` သည် record တစ်ခုစီ၏ `Time` မှ event တစ်ခုကို `Defender detection added`၊
`Defender scanned files for a process` သို့မဟုတ် `Process created (Defender behavior monitoring)` ကဲ့သို့ Defender
မှတ်တမ်းတင်ခဲ့သည့်အရာဖြင့် label တပ်၍ ဖန်တီးသည်။ offset မပါသော အချိန်သည် `--assume-offset` ပါမှသာ event ဖြစ်လာသည်။

## စုံစမ်းစစ်ဆေးမှု ဗျူဟာ { #investigation-strategy }

1. Detection များ (`DetectionAdd`၊ `DetectionEvent`)၊ ၎င်းတို့၏ ခြိမ်းခြောက်မှုများနှင့် path များ၊ ၎င်းတို့အပေါ် ဘာလုပ်ခဲ့သည်
   (`DetectionClean`၊ `ThreatAction`) တို့ကို စာရင်းပြုစုပါ။ ၎င်းတို့ကို [detection history](defender-history.md) နှင့်
   နှိုင်းယှဉ်ပါ- history ဖိုင်များ ပျောက်သွားပြီးသော detection များကို log များက ထိန်းထားနိုင်သည်။
2. `Threat` နှင့် `Lowfi` command line များကို ဖတ်ပါ- Defender သည် credential များကို dump လုပ်ခြင်း သို့မဟုတ် task တစ်ခုကို
   schedule လုပ်ခြင်းကဲ့သို့ သံသယဖြစ်ဖွယ် command line များကို ဖော်ပြသည်။ Low-fidelity report (`Lowfi`) သည် မည်သည့်အရာကိုမျှ
   block မလုပ်ပါ။
3. `EstimatedImpact` နှင့် `BmTelemetry` entry များရှိ program များကို စာရင်းပြုစုပါ- တစ်ခုစီသည် ထိုအချိန်တွင် ၎င်း၏ process ID
   နှင့်အတူ run နေခဲ့သည်။ အခြား သဲလွန်စ မရှိသော tool များကို ရှာပါ။
4. `SdnQuery` နှင့် `BmTelemetry` entry များ၏ SHA-1 နှင့် SHA-256 value များကို indicator များအဖြစ် ယူပြီး အခြား ကွန်ပျူတာများ၏
   log များတွင် ၎င်းတို့ကို ရှာပါ။
5. Defender ၏ ကိုယ်ပိုင် မဟုတ်သော path များအတွက် `Exclusion` နှင့် `ProcessExclusion` entry များကို စစ်ဆေးပါ- တိုက်ခိုက်သူ
   ထည့်ခဲ့သော exclusion သည် ၎င်းတို့၏ tool များကို scan မလုပ်ခံရအောင် တားဆီးပေးသည်။
6. Defender ၏ event log များ၊ Prefetch၊ Amcache နှင့် USN Journal တို့ဖြင့် တိုက်ဆိုင်စစ်ဆေးပါ။

## စမ်းသပ်ထားသော ဗားရှင်းများ { #tested-versions }

စမ်းသပ်မှုများသည် အများသုံး ဖိုင်များကို အသုံးပြုပြီး log များ၏ ကိုယ်ပိုင် စာသားထဲရှိ entry များကို ရေတွက်သည်-

- DFIRArtifactMuseum မှ APT Simulator run ပြီးနောက် Windows 10 နှင့် Windows Server 2022 ၏ protection log များနှင့်
  Belkasoft ၏ CTF ၏ log များ။ Parser သည် protection log သုံးခုမှ Intrinsec ၏ `mplog_parser` ဖတ်သော row တိုင်းကို ဖတ်ပြီး
  ထို parser လွတ်သွားသော entry များကိုလည်း ဖတ်သည် (နံပါတ်တပ်ထားသော `DETECTION_ADD#1` စာကြောင်းများ၊ အခြား source များ၏
  detection event များ၊ နောက်ထပ် မအောင်မြင်သော scan များနှင့် EMS scan များ)။
- တူညီသော CTF မှ detection log တစ်ခုနှင့် ဗလာ detection log တစ်ခု။
- CrowdStrike၊ Intrinsec နှင့် artefacts.help တို့ မှတ်တမ်းပြုထားသော စာကြောင်းပုံစံများဖြင့် parser ၏ စမ်းသပ်မှုများအတွက်
  ရေးထားသော protection log တစ်ခု၊ အများသုံး log များတွင် မပါသော entry များနှင့်အတူ။
- အဆုံးမတိုင်မီ ပြတ်တောက်နေသော block များ၊ UTF-16 တွင် အစုံမပြည့်သော နောက်ဆုံး byte နှင့် `Support` ဖိုင်တွဲရှိ အခြားဖိုင်များ။

## နောက်ထပ် အသေးစိတ်များ { #further-details }

- [Defender ရှာဖွေတွေ့ရှိမှု မှတ်တမ်း](defender-history.md)- detection တစ်ခုလျှင် ဖိုင်တစ်ခု
- [Defender သီးခြားခွဲထားသော ဒေတာ](defender-quarantine.md)- quarantine လုပ်ထားသော ဖိုင်များ
- [CrowdStrike: How to Use Microsoft Protection Logging for Forensic Investigations](https://www.crowdstrike.com/en-us/blog/how-to-use-microsoft-protection-logging-for-forensic-investigations/)
- [Intrinsec mplog_parser](https://github.com/Intrinsec/mplog_parser)
- [ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser)
