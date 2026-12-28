# စူပါအချိန်လိုင်း { #super-timeline }

`super-timeline` သည် parse လုပ်ထားသော artifact များကို ဘုံ schema တစ်ခုရှိသည့် event များအဖြစ် ပြောင်းလဲပေးပါသည်။ Output ကို **မူလအားဖြင့် စီထားခြင်း မရှိပါ**: ၎င်းသည် worker များ ပြီးဆုံးသည့် အစီအစဉ်နှင့် မသက်ဆိုင်ဘဲ ရှာဖွေတွေ့ရှိထားသော input ဖိုင် အစီအစဉ်နှင့် parser တစ်ခုစီ၏ projection အစီအစဉ်ကို လိုက်နာပါသည်။ အချိန်အစဉ်လိုက် စီရန်နှင့် ထပ်နေသည်များကို ပေါင်းစည်းရန် `--sort` ကို ထည့်ပါ။ Prefetch record တစ်ခုတွင် ပရိုဂရမ် run ခဲ့သည့်အချိန် (execution time) အများအပြား ပါဝင်နိုင်ပြီး MFT record တစ်ခုတွင် ဖိုင် timestamp ရှစ်ခု သို့မဟုတ် ထို့ထက်ပို၍ ပါဝင်နိုင်ပါသည်။ ၎င်းတို့တစ်ခုစီသည် သီးခြား label တပ်ထားသော event တစ်ခု ဖြစ်လာပါသည်။ ထို့ကြောင့် timestamp တစ်ခုစီ၏ အမှန်တကယ် အဓိပ္ပာယ်ကို မဆုံးရှုံးစေဘဲ မတူညီသော ရင်းမြစ်များမှ အထောက်အထားများကို နှိုင်းယှဉ်ရန် ပိုမိုလွယ်ကူပါသည်။

မူလ အထောက်အထား ဖိုင်တွဲမှ မဟုတ်ဘဲ [`auto-parse`](auto-parse.md) ၏ ရလဒ်များမှ စတင်ပါ:

```bash
juntei auto-parse -d evidence/ -o parsed/
juntei super-timeline -d parsed/ -o SuperTimeline.csv
```

Parse လုပ်ထားသော ဖိုင်များ၊ manifest များနှင့် မူလ အထောက်အထားကို ဆက်လက် ထိန်းသိမ်းထားပါ။ Timeline သည် ခွဲခြမ်းစိတ်ဖြာရန်အတွက် ထုတ်ယူထားသော projection တစ်ခုသာ ဖြစ်ပါသည်။ ၎င်းသည် ထို record များကို အစားမထိုးသကဲ့သို့ Plaso ၏ native storage ဖိုင်ကိုလည်း မဖန်တီးပါ။

## အသုံးပြုပုံ { #usage }

```bash
# Native CSV (default)
juntei super-timeline -d parsed/ -o SuperTimeline.csv

# Chronological CSV with duplicate consolidation
juntei super-timeline -d parsed/ -o SortedTimeline.csv --sort

# Native JSON Lines
juntei super-timeline -d parsed/ -o SuperTimeline.jsonl -t jsonl

# Combine native records and an existing Hayabusa JSONL timeline
juntei super-timeline -f NativeRecords.jsonl --hayabusa Hayabusa.jsonl \
  -o SuperTimeline.jsonl -t jsonl

# Timesketch import profile; also available with CSV
juntei super-timeline -d parsed/ -o Timesketch.jsonl -t jsonl --profile timesketch

# Default: compact rows, gzip output (SuperTimeline.csv.gz)
juntei super-timeline -d parsed/ -o SuperTimeline.csv.gz

# Full detail, plain CSV
juntei super-timeline -d parsed/ -o FullTimeline.csv --full --no-compression

# One row for a record's events at the same time, listing every meaning
juntei super-timeline -d parsed/ -o SuperTimeline.csv --merge-times

# One standalone CSV needs an artifact identifier and, if unavailable, a computer name
juntei super-timeline -f MFT.csv --input-artifact mft --computer HOST01 \
  -o Host01Timeline.csv

# Reduce the time range, memory used by sorting, or number of workers
juntei super-timeline -d parsed/ -o IncidentTimeline.jsonl -t jsonl \
  --timeline-start "2026-10-20T06:00:00Z" --timeline-end "2026-10-20T14:00:00Z" \
  --sort --memory-limit 64 -T 4 --temp-dir scratch/
```

`--hayabusa FILE` ကို အကြိမ်ကြိမ် ထပ်၍ ပေးနိုင်ပြီး အခြား input မပါဘဲ သီးသန့်လည်း အသုံးပြုနိုင်ပါသည်။ ၎င်းသည် Hayabusa ကို run စရာမလိုဘဲ ရှိပြီးသား event/alert timestamp များနှင့် rule context ကို import လုပ်ပါသည်။ `Details` သည် string ဖြစ်သော informational event များကိုလည်း ပံ့ပိုးပါသည်။ `--artifact mft,prefetch` သည် projection ကို ရွေးချယ်ထားသော artifact identifier များသို့သာ ကန့်သတ်ပါသည်။ အချိန်ကန့်သတ်ချက်များတွင် နယ်နိမိတ်တန်ဖိုးများလည်း ပါဝင်ပြီး (inclusive) UTC offset သို့မဟုတ် `Z` ကို တိကျစွာ ဖော်ပြရန် လိုအပ်ပါသည်။

### Input ရွေးချယ်ခြင်း { #choosing-an-input }

| Input | ခွဲခြားသတ်မှတ်ပုံ |
|---|---|
| `-d DIR` | `manifest.json` က အောင်မြင်ခဲ့သော primary task များ၊ artifact ID များ၊ ကွန်ပျူတာများနှင့် output ဖိုင်အတိအကျများကို ပေးပါသည်။ မိတ္တူနှစ်ခုလုံးကို import မလုပ်မိစေရန် secondary `auto-parse -j` task များကို ဖယ်ထုတ်ထားပါသည်။ `partial` ဟု ဖော်ပြထားသော မူလ WMI လုပ်ငန်း၏ အတန်းများကိုလည်း အချိန်မပါသော မှတ်တမ်းအရေအတွက်တွင် ထည့်တွက်သည်။ |
| `-f FILE` | Native JSON/JSONL သည် ၎င်းအတွင်း ပါရှိသော `Artifact` နှင့် `Comp` field များကို အသုံးပြုပါသည်။ Tag မပါသော export များအတွက် `--input-artifact` လိုအပ်ပြီး standalone CSV အတွက်မူ ၎င်းကို အမြဲ လိုအပ်ပါသည်။ |
| `--computer NAME` | Input record တွင် ကွန်ပျူတာအမည် မပါသည့်အခါ အစားထိုး အသုံးပြုမည့် တန်ဖိုး ဖြစ်ပါသည်။ ၎င်းကို မပေးထားလျှင် မသိသော ကွန်ပျူတာကို `Unknown` ဟု ရှင်းလင်းစွာ ဖော်ပြပါသည်။ |
| `--hayabusa FILE` | Hayabusa timestamp များ၊ rule metadata၊ ကွန်ပျူတာနှင့် ပါရှိပါက `EvtxFile` ပါဝင်သော JSONL။ |

လက်ရှိ manifest များသည် parse လုပ်ထားသော ဖိုင်တွဲကို နေရာရွှေ့ခြင်းကို ပံ့ပိုးပါသည်: မှတ်တမ်းတင်ထားသော absolute output path များကို ဖိုင်တွဲအသစ်အောက်တွင် ဖြေရှင်းပါသည်။ Symbolic link ၏ target များ အပါအဝင် input များသည် ထိုဖိုင်တွဲအတွင်း၌သာ ရှိရပါမည်။ Artifact တစ်ခုချင်းစီအလိုက် ခွဲထားသော legacy Amcache၊ SRUM နှင့် Jump Lists ဖိုင်တွဲများကို ပံ့ပိုးပါသည်။ Category ဖိုင်တွဲများအတွက်မူ `OutputFiles` ကို တိကျစွာ ဖော်ပြထားရန် လိုအပ်ပါသည်။

Output နှင့် နှိုင်းယှဉ်ထားသော relative path များနှင့် flatten လုပ်ထားသော multi-table export များ ပါဝင်သည့် လက်ရှိ manifest များကို ပံ့ပိုးပါသည်။ ဤညွှန်ကြားချက်သည် ပိုမိုသစ်သော ဘရောက်ဇာ၊ WebCache၊ Outlook နှင့် UAL table များ အပါအဝင် အလိုအလျောက် parsing က အစီအစဉ်ချထားသော artifact တိုင်းကို အသိအမှတ်ပြုပါသည်။

Manifest က VHDX သို့မဟုတ် E01 image ကို ဖော်ပြထားသည့်အခါ source reference များတွင် image နှင့် image အတွင်းရှိ path ပါဝင်ပြီး image အမည်ကို event context တွင် ထိန်းထားပါသည်။ Parse လုပ်ထားသော ရလဒ်များကို ဖတ်ရန် ယာယီ staging workspace မလိုအပ်ပါ။

Raw source ကို record ကိုယ်တိုင်မှ သို့မဟုတ် အဓိပ္ပာယ် မရှုပ်ထွေးသော manifest command မှ ယူပါသည်။ `-d` ဖြင့် raw-source reference များသည် အထောက်အထား ဖိုင်တွဲနှင့် နှိုင်းယှဉ်ထားသော relative path များ ဖြစ်ပြီး `Details.ParsedFile` သည် parse လုပ်ထားသော ဖိုင်တွဲနှင့် နှိုင်းယှဉ်ထားသော relative path ဖြစ်ပါသည်။ SRUM CSV table များကို host တွင် စုဆောင်းထားသော SRUDB.dat တစ်ခုတည်းသာ ရှိပြီး ၎င်းကို တိကျစွာ ခွဲခြားသိရှိနိုင်မှသာ ထို database နှင့် ချိတ်ပါသည်။ မဟုတ်ပါက `SourceFile` သည် parse လုပ်ထားသော ဖိုင်ကို ညွှန်ပြပြီး `Details.RawSourceAvailable` သည် `false` ဖြစ်ပါသည်။

Standalone input ကို ၎င်း၏ ဖိုင်အမည်ဖြင့် reference လုပ်ပါသည်။ ဖိုင်အမည်တူသော input များသည် တစ်ခုနှင့်တစ်ခု ကွဲပြားသော `./Inputs/<ID>/<filename>` reference များကို အသုံးပြုပါသည်။ သိရှိထားသော အထောက်အထား root များ၏ အပြင်ဘက်ရှိ absolute raw-source path များသည် `./Sources/<ID>/<filename>` identifier များကို အသုံးပြုပါသည်။ ဤ opaque reference များသည် analyst ၏ absolute ဖိုင်တွဲအမည်များကို export မလုပ်ဘဲ ရင်းမြစ်များကြား ကွဲပြားမှုကို ထိန်းထားပါသည်။ မူလ ရင်းမြစ်ကို သိရန် `ParsedFile` နှင့် `InputRecord` ကို အသုံးပြု၍ native record ကို ကြည့်ပါ။ Windows executable path များကဲ့သို့ အထောက်အထားထဲတွင် မှတ်တမ်းတင်ထားသော path များကိုမူ မပြောင်းလဲဘဲ ထားပါသည်။

လက်ရှိ Juntei input များသည် `Comp`၊ `Filename`၊ `Args` နှင့် `Attr` ကဲ့သို့သော အတိုကောက် label များကို အသုံးပြုပါသည်။ MFT CSV သည် လက်ရှိ `File`၊ `SN`၊ `ParentEntryNum`၊ `ParentSN`၊ `Type`၊ `USN`၊ `LogfileSN` နှင့် `HasADS` header များကိုလည်း လက်ခံပြီး sequence number ဖြင့် ခွဲခြားထားသော entry မျိုးဆက်များနှင့် DOS/ADS ကွဲပြားချက်များကို မပျက်မစီး ထိန်းထားပါသည်။ ယခင် export label များကိုလည်း ဆက်လက် လက်ခံပြီး `SourceField` တွင် အမှန်တကယ် input ထဲရှိ စာလုံးပေါင်းအတိုင်း ထိန်းထားပါသည်။ Hayabusa input သည် ၎င်း၏ ကိုယ်ပိုင် `Computer` field ကို ထိန်းထားပါသည်။ Event timestamp မပါသော boot-sector နှင့် security-descriptor metadata သည် မူလ parse လုပ်ထားသော ရလဒ်များတွင် ကျန်ရှိပြီး timeline event များကို မဖန်တီးပါ။

## ဘုံ event field များ { #common-event-fields }

| Field | အဓိပ္ပာယ် |
|---|---|
| `Timestamp` | UTC RFC 3339 ဖြစ်ပြီး အစီအစဉ် တသမတ်တည်း ဖြစ်စေရန် ဒဿမ ဂဏန်း ကိုးလုံးဖြင့် ရေးပါသည်။ Padding ဖြည့်ခြင်းက တိကျမှုကို မတိုးစေပါ။ |
| `Comp` | Input record နှင့် ဆက်စပ်သော ကွန်ပျူတာ။ |
| `Artifact` | `mft`၊ `prefetch`၊ `srum` သို့မဟုတ် `hayabusa` ကဲ့သို့ တည်ငြိမ်သော artifact identifier။ |
| `TimestampType` | `MFT SI Data modified` ကဲ့သို့ timestamp ၏ အဓိပ္ပာယ်ကို ဖော်ပြချက်။ |
| `User` | Adapter တွင် ရှိပါက မှတ်တမ်းတင်ထားသော account သို့မဟုတ် SID။ ဗလာ ဖြစ်နိုင်ပါသည်။ |
| `Path` | သက်ရောက်သော ဖိုင်၊ registry key သို့မဟုတ် artifact အလိုက် အခြား object။ |
| `Message` | Timeline viewer အတွက် အတိုချုပ် ဖော်ပြချက်။ ၎င်းသည် `TimestampType: Path` ကိုသာ ထပ်ဖော်ပြမည်ဆိုပါက native profile က ၎င်းကို ဗလာထားပါသည်။ Timesketch profile ကမူ ၎င်းကို အမြဲ ဖြည့်ပါသည်။ |
| `SourceFile` | အထောက်အထား ဖိုင်တွဲနှင့် နှိုင်းယှဉ်ထားသော raw-source reference၊ ၎င်း၏ root ကို မသိပါက relative source identifier၊ ထိုနှစ်ခုလုံး မရပါက အထက်တွင် ဖော်ပြခဲ့သည့် parse လုပ်ထားသော ဖိုင်ကို အစားထိုး (fallback) ညွှန်ပြချက်။ |
| `SourceField` | Timestamp အတွက် အသုံးပြုခဲ့သော parse လုပ်ထားသည့် field အတိအကျ သို့မဟုတ် nested တည်နေရာ။ |
| `RecordID` | Artifact အလိုက် record identity။ ၎င်းသည် EVTX Record ID ဖြစ်သည်ဟု အမြဲ မဆိုလိုပါ။ |
| `Details` | မူလ timestamp၊ တိကျမှု၊ အချိန် အခြေခံ (time basis)၊ အချိန်၏ အခန်းကဏ္ဍ (time role)၊ parse လုပ်ထားသော ဖိုင်၊ input record/တည်နေရာနှင့် ရရှိနိုင်သော recovery/rule metadata တို့ ပါဝင်သည့် ဖွဲ့စည်းထားသော context။ မူလတန်ဖိုး (default) အတိုင်း ရှိနေသော တန်ဖိုးများကို အောက်တွင် ဖော်ပြထားသည့်အတိုင်း ချန်လှပ်ထားပါသည်။ |

CSV တွင် `Details` သည် quote လုပ်ထားသော JSON cell တစ်ခု ဖြစ်ပါသည်။ JSONL တွင်မူ object တစ်ခု ဖြစ်ပါသည်။ Timesketch profile သည် အခြား provenance field များကို ထိန်းထားရင်း `Timestamp`၊ `TimestampType` နှင့် `Message` ကို `datetime`၊ `timestamp_desc` နှင့် `message` သို့ အသီးသီး ပြောင်းလဲပါသည်။ ၎င်းတို့သည် [Timesketch import အတွက် မဖြစ်မနေ လိုအပ်သော field သုံးခု](https://timesketch.org/guides/user/import-from-json-csv/) ဖြစ်ပါသည်။

`Details` တွင် binary ဒေတာ အပြည့်အစုံ သို့မဟုတ် native record field အားလုံးကို မထည့်ဘဲ ရွေးချယ်ထားသော context ကိုသာ ရည်ရွယ်ချက်ရှိရှိ ထည့်ထားပါသည်။ ရှည်လျားသော string များ၊ array များနှင့် object များကို အရွယ်အစား ကန့်သတ်ပြီး `ProjectionOmitted` ဟု အမှတ်အသား ပြုပါသည်။ Native record အပြည့်အစုံကို စစ်ဆေးရန် `Details.ParsedFile`၊ `InputRecord` နှင့် ပါရှိပါက `Location` ကို ကြည့်ပါ။ CSV အတွက် record နံပါတ်သည် header နောက်ရှိ CSV record များကို ရေတွက်ခြင်း ဖြစ်ပြီး quote လုပ်ထားသော cell များအတွင်းရှိ ရုပ်ပိုင်းဆိုင်ရာ စာကြောင်းများကို ရေတွက်ခြင်း မဟုတ်ပါ။ JSONL အတွက် ၎င်းသည် စာကြောင်းနံပါတ် ဖြစ်ပြီး JSON အတွက် ထိပ်တန်းအဆင့် document နံပါတ်နှင့် nested တည်နေရာ ဖြစ်ပါသည်။

`-j` စုပေါင်းရလဒ်နှင့် `super-timeline -d` သည် တစ်ကြိမ်တည်းစုဆောင်းထားသော volume နှင့်
လမ်းကြောင်းတူသည့် တူညီသောမှတ်တမ်းများကို စုစည်းသည်။ လက်ရှိမှတ်တမ်းကို ဦးစားပေးပြီး မရှိပါက
ယခင်မိတ္တူများအနက် နောက်ဆုံးတစ်ခုကို သုံးသည်။ `AlsoInShadowCopies` တွင် အခြားရင်းမြစ် ID များ
ပါဝင်ပြီး သီးခြားဇယားများရှိ `DuplicateOf` က ရွေးထားသည့်ရင်းမြစ်ကို ညွှန်ပြသည်။ အတန်းအားလုံးကြည့်ရန်
ဇယားကို `-f` ဖြင့် ဖွင့်ပါ။ `--include-collection-times` က အကြောင်းအရာတူသော shortcut နှင့် Jump List
ဖိုင်တစ်ခုစီ၏ အချိန်များကို သီးခြားထားသည်။

### `Details` မှ ချန်လှပ်ထားသော တန်ဖိုးများ { #values-left-out-of-details }

Timeline ကို သေးငယ်စေရန် `Details` သည် မူလတန်ဖိုး (default) အတိုင်း ရှိနေသော သို့မဟုတ် အခြား column တစ်ခုနှင့် ထပ်နေသော တန်ဖိုးကို ချန်လှပ်ထားပါသည်။ Key တစ်ခု မပါရှိခြင်း၏ အဓိပ္ပာယ်မှာ အောက်ပါအတိုင်း ဖြစ်ပါသည်:

| Key | မပါရှိသည့်အခါ အဓိပ္ပာယ် |
|---|---|
| `Location` | ဗလာ။ |
| `RawSourceAvailable` | `true`။ |
| `TimeBasis` | `Explicit UTC offset`: မူလ တန်ဖိုးတွင် UTC offset သို့မဟုတ် `Z` ပါရှိခဲ့ပါသည်။ |
| `Image` | `SourceFile` ၏ အစတွင် `!/` မတိုင်မီ ဖော်ပြထားသော image။ |
| `OriginalTimestamp` | `TimePrecision` က ပေးသည့် ဒဿမ ဂဏန်းအရေအတွက်အတိုင်း ရေးထားပြီး `Z` ဖြင့် အဆုံးသတ်သော `Timestamp`။ |
| MFT `EntryNum`၊ `SN` | `RecordID` (`MFT:<entry>:<sequence>`) ထဲရှိ entry နံပါတ်နှင့် sequence နံပါတ်။ |
| MFT `HasADS`၊ `uSecZeros`၊ `SI<FN`၊ `Copied` | `False`။ |
| MFT `InUse` | `True`။ |
| MFT `SI-Flags` | `None`။ |

ဤ MFT မူလတန်ဖိုးများသည် ထို column များ အမြဲပါရှိသော Juntei ၏ MFT CSV နှင့် သက်ဆိုင်ပါသည်။ Native MFT JSON record များတွင် ထိုကဲ့သို့သော field များ မရှိသောကြောင့် ၎င်းတို့၏ event များတွင် ထို field များကို ဘယ်သောအခါမျှ မဖော်ပြပါ။

`TimePrecision` သည် မှတ်တမ်းတင်ထားသော နောက်ဆုံး ဂဏန်း၏ ယူနစ်ကို ဖော်ပြပါသည်: `1s`၊ `100ms`၊ `10ms`၊ `1ms`၊ `100us`၊ `10us`၊ `1us`၊ `100ns`၊ `10ns` သို့မဟုတ် `1ns` ဖြစ်ပြီး ရက်စွဲအတွက်မူ `day` ဖြစ်ပါသည်။ ၎င်းသည် မှတ်တမ်းတင်ထားသော တန်ဖိုးကို ဖော်ပြခြင်း ဖြစ်ပြီး ထိုတန်ဖိုးကို ရေးခဲ့သော နာရီ၏ resolution မဟုတ်ပါ။

## အချိန်များ၏ အဓိပ္ပာယ် { #what-the-times-mean }

Timestamp သည် မှတ်တမ်းတင်ထားသော object တစ်ခုအကြောင်း အထောက်အထား ဖြစ်ပါသည်။ ၎င်းတစ်ခုတည်းဖြင့် ပရိုဂရမ် run ခဲ့ခြင်း (execution) သို့မဟုတ် တိုက်ခိုက်မှုကို သက်သေမပြနိုင်ပါ။ Adapter များသည် အောက်ပါ ကွဲပြားချက်များကို ရည်ရွယ်ချက်ရှိရှိ ထိန်းထားပါသည်:

| Artifact များ | Timeline တွင် အဓိပ္ပာယ်ဖော်ပုံ |
|---|---|
| MFT | SI နှင့် FN တို့၏ ပြင်ဆင်ချိန်၊ ဝင်ရောက်ချိန်၊ metadata ပြောင်းလဲချိန်နှင့် ဖန်တီးချိန်များကို သီးခြားစီ ထားပါသည်။ အမည်အလိုက် FN attribute များကိုလည်း တစ်ခုနှင့်တစ်ခု ခွဲခြားထားပါသည်။ `--sort` ဖြင့် filename row များပေါ်တွင် ထပ်နေသော SI field များကို ပေါင်းစည်းပါသည်။ ADS row များ၏ base ဖိုင်နှင့် မျှဝေထားသော အချိန်များကို mode နှစ်ခုလုံးတွင် ဖယ်ထုတ်ပါသည်။ FILE record ၏ slack မှ ပြန်လည်ရယူထားသော အမည်များကို ပြန်လည်ရယူထားသည့် FN event များအဖြစ် သီးခြား ထားပါသည်။ FN အချိန်အားလုံးသည် တူညီသော ဖိုင်တွဲရှိ ၎င်း၏ အမည်ရှည် (long name) ၏ အချိန်များနှင့် ကိုက်ညီသော 8.3 အမည်တို (short name) ကို သီးခြား event များအဖြစ် မရေးဘဲ အမည်ရှည်၏ event များပေါ်တွင် `Details.ShortName` အဖြစ် ရေးပါသည်။ မတူညီသော အချိန် တစ်ခုခု ရှိသည့် အမည်တိုသည် ၎င်း၏ ကိုယ်ပိုင် event များကို ဆက်ထားပါသည်။ ဖိုင်တွဲတွင် အမည်တိုပါသော entry တစ်ခုတည်း၏ hard link အများအပြား ရှိသည့်အခါ အမည်တို တစ်ခုစီသည်လည်း ၎င်း၏ ကိုယ်ပိုင် event များကို ဆက်ထားပါသည်။ |
| I30 | သိမ်းဆည်းထားသော FN/index metadata ဖြစ်ပြီး ရရှိနိုင်ပါက slack/recovery context ပါဝင်ပါသည်။ ၎င်းတို့သည် directory index ကို ရေးသားခဲ့သည့်အချိန်၏ timestamp များ မဟုတ်ပါ။ |
| USN Journal | Journal record ၏ timestamp နှင့် update reason များ။ Record တစ်ခုသည် ပြောင်းလဲမှု အများအပြားကို ဖော်ပြနိုင်ပြီး ၎င်းတို့ စတင်ခဲ့သည့် အချိန်အတိအကျကို မှတ်တမ်းတင်ထားသည်ဟု မဆိုလိုပါ။ |
| LogFile | သိမ်းဆည်းထားသော redo/undo timestamp snapshot များနှင့် filename metadata။ Redo နှင့် undo ကို သီးခြားစီ ထားပါသည်။ LSN များနှင့် ဖိုင် offset များသည် identifier များ ဖြစ်ပြီး ရက်စွဲများအဖြစ် ဘယ်သောအခါမျှ မပြောင်းလဲပါ။ |
| Prefetch | မှတ်တမ်းတင်ထားသော ပရိုဂရမ် run ခဲ့သည့်အချိန် (execution time) များ။ `--sort` ဖြင့် ၎င်းတို့ကို ကိုက်ညီသော Prefetch timeline export နှင့် ပေါင်းစည်းပါသည်။ ကိုးကားထားသော volume ဖန်တီးချိန် metadata ကို သီးခြား label တပ်ပါသည်။ |
| ဘရောက်ဇာ SQLite database များ | မှတ်တမ်းတင်ထားသော visit များ၊ ပြန်လည်ရယူထားသော စာမျက်နှာ၏ နောက်ဆုံး visit metadata၊ download စတင်ချိန်/ပြီးဆုံးချိန်၊ cookie ဖန်တီးချိန်/ဝင်ရောက်ချိန်/သက်တမ်းကုန်ချိန်နှင့် form history ၏ ပထမ/နောက်ဆုံး အသုံးပြုချိန် သို့မဟုတ် ဖျက်ခြင်းကို မှတ်ထားသော tombstone record များ။ Download ပြီးဆုံးချိန် တစ်ခုတည်းဖြင့် download အောင်မြင်ခဲ့ကြောင်း သို့မဟုတ် ဖိုင်ကို run ခဲ့ကြောင်း သက်သေမပြနိုင်ပါ။ Cookie သက်တမ်းကုန်ချိန်သည် ကြိုတင် သတ်မှတ်ထားသော နောက်ဆုံးရက် ဖြစ်ပါသည်။ Recovery အခြေအနေ၊ confidence နှင့် origin တို့ကို context တွင် ထိန်းထားပါသည်။ |
| Internet Explorer / legacy Edge WebCache | သိမ်းဆည်းထားသော entry ၏ ဝင်ရောက်ချိန်၊ ဖန်တီးချိန်/ပြင်ဆင်ချိန်၊ သက်တမ်းကုန်ချိန်နှင့် synchronization၊ download စတင်ချိန်များ၊ cookie metadata နှင့် container ဝင်ရောက်ချိန်/scavenging (ရှင်းလင်းဖယ်ရှားခြင်း)။ Cache ၏ စီမံထိန်းသိမ်းမှု မှတ်တမ်း (bookkeeping) သည် အသုံးပြုသူက စာမျက်နှာကို ဖွင့်ခဲ့ကြောင်း အလိုအလျောက် အထောက်အထား မဖြစ်ပါ။ |
| Outlook PST၊ OST၊ MSG နှင့် OFT | Message ကို submit လုပ်ခဲ့သည့်အချိန်/ရောက်ရှိခဲ့သည့်အချိန်၊ ဖိုင်တွဲ၊ item နှင့် ပူးတွဲဖိုင် ဖန်တီးချိန်/ပြင်ဆင်ချိန်၊ ပြက္ခဒိန် စတင်ချိန်/ပြီးဆုံးချိန်/reminder များ၊ task စတင်ချိန်/သတ်မှတ်ရက်/ပြီးစီးချိန်/reminder များနှင့် time type အဖြစ် တိကျစွာ သတ်မှတ်ထားသော property များ။ စီစဉ်ထားသော အချိန်များသည် အစည်းအဝေး ကျင်းပခဲ့ကြောင်း၊ reminder ပေါ်လာခဲ့ကြောင်း သို့မဟုတ် ပရိုဂရမ်တစ်ခု run ခဲ့ကြောင်း သက်သေမပြပါ။ သိမ်းဆည်းထားသော ရောက်ရှိချိန်သည် message ကို ဖတ်ခဲ့ကြောင်း သက်သေမပြပါ။ |
| အသုံးပြုသူ ဝင်ရောက်ခွင့် မှတ်တမ်း (UAL) | ပထမ/နောက်ဆုံး access metadata၊ database ထဲသို့ ထည့်သွင်းချိန်/ဖန်တီးချိန်၊ ပထမ/နောက်ဆုံး တွေ့ရှိချိန် (first/last seen) နှင့် သိမ်းဆည်းထားသော operating system boot အချိန်။ Role၊ account၊ source address နှင့် နေ့စဉ် counter များကို context အဖြစ်သာ ထားပါသည်။ နေ့စဉ် ရက်စွဲ/အရေအတွက်များမှ သန်းခေါင်ယံ logon event အတုများကို မဖန်တီးပါ။ အချိန်မပါသော identity နှင့် DNS row များသည် မူလ parse လုပ်ထားသော ရလဒ်များတွင် ကျန်ရှိပါသည်။ |
| Group Policy ခွဲခြမ်းစိတ်ဖြာခြင်း | GPO နှင့် WMI filter ဖန်တီးခြင်းနှင့် ပြောင်းလဲခြင်းနှင့် replication metadata မှ GPO၊ link နှင့် WMI filter attribute တစ်ခုစီ၏ နောက်ဆုံး ပြောင်းလဲမှု (၎င်း၏ version နှင့် domain controller နှင့်အတူ)။ Preference ပြင်ဆင်မှုများနှင့် Group Policy processing တို့သည် အုပ်စုမူဝါဒဖိုင်များနှင့် Registry ရှိ အုပ်စုမူဝါဒ အခြေအနေ၏ event များ ဖြစ်ပါသည်။ ပြောင်းလဲချိန်သည် ပြောင်းလဲမှုကို မည်သူ ပြုလုပ်ခဲ့သည်ကို မဖော်ပြပါ။ SYSVOL ဖိုင်အချိန်များကို `$MFT` ထံ ချန်ထားပါသည်။ |
| [အုပ်စုမူဝါဒ](../artifacts/group-policy.md#timeline) (`group-policy`, `registry-group-policy`) | အချိန်ဇယားတွင် စိတ်ကြိုက်ဆက်တင် ပြင်ချိန် (UTC)၊ ကီးကို နောက်ဆုံးရေးချိန်၊ လုပ်ငန်းစချိန်နှင့် ပြီးချိန်ကို ခွဲဖော်ပြသည်။ အချိန်ဇုန်ကွာခြားချက် မသေချာသော ပြန်လည်မွမ်းမံချိန်နှင့် အချိန်မပါသော စခရစ်စာရင်းများကို မထည့်ပါ။ |
| [Active Directory (NTDS)](../artifacts/ntds.md#timeline-behavior) | အရာဝတ္ထု ဖန်တီးခြင်းနှင့် ဖျက်ခြင်း၊ စကားဝှက် ပြောင်းခြင်း၊ အကောင့် သက်တမ်းကုန်ခြင်း၊ အုပ်စုဝင် အပြောင်းအလဲများနှင့် နောက်ဆုံးဝင်ရောက်ချိန် (ဤဒိုမိန်းထိန်းချုပ်စက်၏ မှတ်တမ်းနှင့် ပုံတူကူးထားသော မှတ်တမ်း)။ ပုံတူကူးထားသော နောက်ဆုံးဝင်ရောက်ချိန်သည် 14 ရက်အထိ နောက်ကျနိုင်သည်။ |
| [AD CS (CertLog)](../artifacts/certlog.md#timeline-behavior) | တောင်းဆိုချက် တင်ချိန်၊ ဆုံးဖြတ်ချိန်၊ လက်မှတ် ရုပ်သိမ်းချိန်နှင့် CRL ထုတ်ပြန်ရန် ပထမဆုံး ကြိုးစားချိန်၊ အချိန်မတူပါက နောက်ဆုံး ကြိုးစားချိန်။ လက်မှတ် သက်တမ်းသည် မည်သည့်အချိန်တွင် အသုံးပြုခဲ့သည်ကို မဖော်ပြပါ။ |
| [BITS](../artifacts/bits.md#timeline-behavior) | အလုပ်ဖန်တီးချိန်၊ နောက်ဆုံးပြင်ဆင်ချိန်နှင့် လွှဲပြောင်းပြီးဆုံးချိန်။ မူရင်းဖိုင်၏ အချိန်ကို အသေးစိတ်အချက်အလက်တွင် ထားရှိသည်။ |
| Amcache | Inventory key ၏ last-write အချိန်များ၊ parent volume key context၊ မှတ်တမ်းတင်ထားသော install ရက်စွဲများနှင့် PE link metadata။ Inventory ထဲတွင် ရှိနေခြင်း သို့မဟုတ် LinkDate တစ်ခုတည်းဖြင့် ပရိုဂရမ် run ခဲ့ကြောင်း သက်သေမပြနိုင်ပါ။ |
| ShimCache | သိမ်းဆည်းထားသော ဖိုင်ပြင်ဆင်ချိန်၊ cache update metadata နှင့် cache key ၏ last-write အချိန်။ ၎င်းတို့အနက် မည်သည့်အချိန်မျှ execution timestamp (ပရိုဂရမ် run ခဲ့သည့်အချိန်) အဖြစ် အလိုအလျောက် မမှတ်ယူနိုင်ပါ။ |
| SRUM | Provider timestamp/bucket၊ connection စတင်ချိန်၊ တိကျစွာ ဖော်ပြထားသော start/end interval field များနှင့် application identifier metadata။ Byte အရေအတွက်၊ ကြာချိန်နှင့် အခြား counter များသည် ရက်စွဲများ မဟုတ်ပါ။ |
| LNK | Target ၏ MAC timestamp များ၊ tracking identifier ဖန်တီးချိန်နှင့် shell-item အချိန်များ။ ၎င်းတို့သည် သိမ်းဆည်းထားသော target metadata ကို ဖော်ပြခြင်း ဖြစ်ပြီး shortcut ကို ဖွင့်ခဲ့သည့်အချိန်ကို အမြဲ ဖော်ပြသည် မဟုတ်ပါ။ |
| Jump Lists | Entry ၏ နောက်ဆုံး အသုံးပြုချိန် metadata၊ tracking identifier ဖန်တီးချိန်နှင့် ထည့်သွင်းပါရှိသော LNK ၏ target အချိန်များ။ မူလ setting တွင် စုဆောင်းသည့်ဘက်ရှိ container ဖိုင်အချိန်များကို ချန်လှပ်ထားပါသည်။ |
| Notepad tab များ | tab တစ်ခုစီတွင် သိမ်းထားသော ဖိုင်အချိန်၊ `Notepad tab stored file modification` ဟု label တပ်ပြီး ဖိုင်၏ path နှင့်အတူ- Notepad က ဖိုင်ကို ဖတ်ခဲ့သည့် သို့မဟုတ် သိမ်းခဲ့သည့်အချိန်က ဖိုင်၏ နောက်ဆုံး ရေးသားချိန်ဖြစ်ပြီး tab တွင် မသိမ်းရသေးသော ပြောင်းလဲမှုများ ရှိနေစဉ် Notepad က ထိန်းထားသည်။ ၎င်းသည် စာသားကို ရိုက်ခဲ့သည့်အချိန် မဟုတ်ပါ၊ tab ဖိုင်များ၏ ကိုယ်ပိုင် အချိန်များသည် `$MFT` မှ လာသည်။ |
| RDP ဘစ်မက် ကက်ရှ် | event မရှိပါ- cache ထဲရှိ tile များတွင် အချိန် မပါပါ။ ၎င်းတို့၏ record များသည် parse လုပ်ထားသော input ထဲတွင် ဆက်ရှိနေပါသည်။ |
| Windows အသိပေးချက်များ | Notification တစ်ခုစီ ရောက်ရှိခဲ့သည့်အချိန်နှင့် ၎င်း သက်တမ်းကုန်ရန် သတ်မှတ်ထားသည့်အချိန်၊ app ၏ handler ကို ဖန်တီးခဲ့သည့်အချိန် (app က notification များအတွက် register လုပ်ခဲ့သည့်အချိန်) နှင့် နောက်ဆုံး ပြောင်းလဲခဲ့သည့်အချိန်၊ push channel ကို ဖွင့်ခဲ့သည့်အချိန်နှင့် ၎င်း သက်တမ်းကုန်မည့်အချိန်။ ရောက်ရှိချိန်သည် Windows က notification ကို လက်ခံရရှိခဲ့ကြောင်း ပြသော်လည်း အသုံးပြုသူက ၎င်းကို မြင်ခဲ့ကြောင်း မပြပါ။ သက်တမ်းကုန်ချိန်များသည် စီစဉ်ထားသော နောက်ဆုံးသတ်မှတ်ချိန်များ ဖြစ်သည်။ |
| Windows အချိန်လိုင်း | Activity တစ်ခု၏ စတင်ချိန်နှင့် ပြီးဆုံးချိန်၊ ဝန်ဆောင်မှုနှင့် မှတ်တမ်းတင်သော device တို့က ၎င်းကို နောက်ဆုံး ပြောင်းလဲခဲ့သည့်အချိန်များ၊ cloud က ၎င်းကို ဖန်တီးခဲ့သည့်အချိန်၊ ၎င်း၏ စီစဉ်ထားသော သက်တမ်းကုန်ချိန်နှင့် ဆိုင်းငံ့ထားသော upload တစ်ခု၏ ဖန်တီးချိန်နှင့် သက်တမ်းကုန်ချိန်။ တစ်ခုစီကို ၎င်း၏ အဓိပ္ပာယ်ဖြင့် label တပ်ထားသည်။ Synchronize လုပ်ထားသော activity သည် account ၏ အခြား device တစ်ခုမှ လာနိုင်သောကြောင့် ၎င်းတစ်ခုတည်းဖြင့် ဤကွန်ပျူတာပေါ်တွင် တစ်စုံတစ်ရာ run ခဲ့ကြောင်း မပြပါ။ သက်တမ်းကုန်ချိန်များသည် စီစဉ်ထားသော နောက်ဆုံးသတ်မှတ်ချိန်များ ဖြစ်သည်။ |
| [Capability Access Manager](../artifacts/capability-access.md#timeline-behavior) | အသုံးပြုမှုတစ်ခုစီ၏ စတင်ချိန်နှင့် ရပ်တန့်ချိန် (`Capability use started (webcam)`, `Capability use stopped (webcam)`)၊ program path သို့မဟုတ် package family name ကို path အဖြစ် ထားသည်။ Prompt၊ identity နှင့် setting row များသည် parse လုပ်ထားသော input ထဲတွင် ဆက်ရှိနေပါသည်။ အသုံးပြုမှုတစ်ခုသည် program က ဘာကို မှတ်တမ်းတင်ခဲ့သည်ကို မပြပါ။ |
| [Diagnostic ဒေတာ](../artifacts/event-transcript.md#timeline-behavior) | Event တစ်ခုစီ၏ အချိန်ကို `Diagnostic data event (<event name>)` ဟု label တပ်ပြီး logging binary ကို path အဖြစ် ထားသည်။ Payload သည် parse လုပ်ထားသော input ထဲတွင် ဆက်ရှိနေပါသည်။ အချိန်သည် telemetry client ၏ နာရီ ဖြစ်ပြီး system နာရီနှင့် ကွာနိုင်သည်။ |
| .NET CLR အသုံးပြုမှု မှတ်တမ်းများ | event မရှိပါ- log များတွင် အချိန် မပါပါ။ log ဖိုင်တစ်ခုစီ၏ `$MFT` နှင့် USN Journal record များကို အသုံးပြုပါ။ ၎င်းတို့၏ record များသည် parse လုပ်ထားသော input ထဲတွင် ဆက်ရှိနေပါသည်။ |
| PowerShell မှတ်တမ်း | event မရှိပါ- မှတ်တမ်းစာကြောင်းများတွင် အချိန် မပါဘဲ `FileLastWriteTime` သည် command ၏အချိန်မဟုတ်ဘဲ ဖိုင်၏အချိန် ဖြစ်သည်။ ၎င်းတို့၏ record များသည် parse လုပ်ထားသော input ထဲတွင် ဆက်ရှိနေပါသည်။ |
| Recycle Bin | item တစ်ခုစီကို bin ထဲသို့ ရွှေ့ခဲ့သည့်အချိန်၊ bin ၏ အသုံးပြုသူ၊ မူလ path နှင့် ဖျက်ထားသော အကြောင်းအရာကို စုဆောင်းထားခြင်း ရှိ/မရှိ။ ၎င်းသည် bin ကို ရှင်းလင်းခဲ့သည့်အချိန် မဟုတ်သလို item ၏ ကိုယ်ပိုင် ဖိုင်အချိန်များလည်း မဟုတ်ပါ။ |
| အဝေးမှ ဝင်ရောက်သည့် ကိရိယာ မှတ်တမ်းများ | event တစ်ခုစီ၏ အချိန်ကို tool နှင့် event ဖြင့် label တပ်ထားသည် (`AnyDesk session request`၊ `TeamViewer connection`)၊ ချိတ်ဆက်မှု၏ အဆုံးလည်း ပါသည်။ offset မပါသော local time အတွက် `--assume-offset` လိုအပ်သည်။ Splashtop ၏ `SPLog.txt` သည် နှစ်ကို မရေးပြီး ScreenConnect ၏ `user.config` သည် အချိန်ကို မရေးသောကြောင့် ၎င်းတို့၏ record များသည် အချိန်မပါဘဲ ကျန်ရှိသည်။ |
| Windows Search အညွှန်း | item တစ်ခုစီမှ indexer ကူးယူခဲ့သော ဖန်တီးချိန်၊ ပြင်ဆင်ချိန်နှင့် ဝင်ရောက်ချိန်များ၊ item ကို index လုပ်ခဲ့သည့်အချိန်၊ Internet Explorer history item တစ်ခု၏ ကြည့်ရှုချိန်နှင့် activity တစ်ခု၏ စတင်ချိန်နှင့် ပြီးဆုံးချိန်။ property store တွင် ပြင်ဆင်ချိန် မပါသော item အတွက်သာ gatherer ၏ ပြင်ဆင်ချိန်။ ESE အညွှန်းနှင့် SQLite အညွှန်းအတွက် အတူတူပင် ဖြစ်သည်။ Index လုပ်ချိန်သည် indexer က item ကို ဖတ်ခဲ့သည့်အချိန် ဖြစ်ပြီး အသုံးပြုသူက ၎င်းကို ဖွင့်ခဲ့သည့်အချိန် မဟုတ်ပါ။ |
| [Thumbnail cache များ](../artifacts/thumbcache.md#timeline-behavior) | Windows Vista ၏ index တွင်သာ အချိန် ပါသည်- မူရင်းဖိုင်၏ နောက်ဆုံး ပြင်ဆင်ချိန်ဖြစ်ပြီး thumbnail ကို ထိန်းထားသော cache တစ်ခုလျှင် တစ်ကြိမ်စီ။ ၎င်းသည် thumbnail ကို ဖန်တီးခဲ့သည့် သို့မဟုတ် ပြသခဲ့သည့်အချိန် မဟုတ်ပါ။ Windows 7 နှင့် နောက်ပိုင်း၏ cache များမှ event မဖန်တီးပါ။ |
| Defender detection history | resource တစ်ခုစီ၏ record ပေါ်ရှိ ကနဦး detection၊ နောက်ဆုံး status ပြောင်းလဲမှုနှင့် remediation အချိန်များ။ Tracking စတင်ချိန်သည် FILETIME အဖြစ် ဖတ်သော integer ဖြစ်ပြီး `--include-interpreted-times` ပါမှသာ အသုံးပြုသည်။ |
| Defender quarantine | Entry ၏ timestamp နှင့် သိမ်းဆည်းထားသော resource ၏ ဖန်တီးချိန်/ဝင်ရောက်ချိန်/ရေးသားချိန်များ။ ထုတ်ယူ (extract) ခဲ့သည့်အချိန်များသည် endpoint ပေါ်ရှိ လှုပ်ရှားမှု၏ အထောက်အထား မဟုတ်ပါ။ |
| BAM၊ UserAssist၊ FeatureUsage | ရှိပါက မှတ်တမ်းတင်ထားသော လှုပ်ရှားမှု field များ ဖြစ်ပြီး key last-write context ကို သီးခြား ခွဲထားပါသည်။ အချိန်မပါသော counter သည် event ကို မဖန်တီးပါ။ |
| RecentDocs၊ MRU၊ Open/Save MRU၊ ShellBags၊ Office | မှတ်တမ်းတင်ထားသော အသုံးပြုချိန်/trust အချိန်/shell-item အချိန်များနှင့် key context။ စာရင်းတစ်ခု၏ key အချိန်သည် ထိုစာရင်းထဲရှိ item တစ်ခုချင်းစီ၏ နောက်ဆုံး အသုံးပြုချိန် မဟုတ်ပါ။ |
| SAM နှင့် LSA secret များ | မှတ်တမ်းတင်ထားသော account logon/password/expiration သို့မဟုတ် secret သတ်မှတ်ချိန် metadata နှင့် ဆက်စပ်သော key အချိန်များ။ ၎င်းတို့သည် authentication event log များကို အစားမထိုးနိုင်ပါ။ |
| [DPAPI](../artifacts/dpapi.md#timeline-behavior) | Credential Manager credential တစ်ခု၏ နောက်ဆုံးရေးသားချိန် (ဖွင့်ပြီးမှသာ- ၎င်း၏ အချိန်ကို encrypt လုပ်ထားသည်)၊ vault credential တစ်ခု၏ နောက်ဆုံးရေးသားချိန်နှင့် preferred master key ၏ သက်တမ်းကုန်ချိန်။ ပစ်မှတ် သို့မဟုတ် ဖိုင်ကို path အဖြစ် ထားသည်။ `--reveal` ဖြင့် ပြုလုပ်ထားသော output မှပင်ဖြစ်စေ မည်သည့် event တွင်မျှ secret မပါပါ။ Master key များနှင့် CREDHIST entry များတွင် ၎င်းတို့ကိုယ်ပိုင် အချိန် မရှိပါ။ |
| [WMI သိုလှောင်ရုံ](../artifacts/wmi-repository.md#timeline-behavior) | အချိန်ဇယားတွင် မထည့်ပါ။ သိုလှောင်ရုံခေါင်းစီးအချိန်များသည် WMI service က သိုလှောင်ရုံကို ဖွင့်ခဲ့သည့်အချိန်ဖြစ်ပြီး object ကို ဖန်တီးချိန် သို့မဟုတ် ပြောင်းလဲချိန် မဟုတ်ပါ။ အတန်းများကို အချိန်မဲ့ဟု ရေတွက်သည်။ |
| Service များ၊ TaskCache၊ registry persistence၊ BCD | Key/configuration metadata နှင့် တိကျစွာ မှတ်တမ်းတင်ထားသော task အချိန်များ။ Service key ကို ရေးသားခဲ့ခြင်း တစ်ခုတည်းဖြင့် service run ခဲ့ကြောင်း သက်သေမပြနိုင်ပါ။ |
| ကွန်ရက်များနှင့် USB | Network profile/lease နှင့် device install/ချိတ်ဆက်ချိန်/ဖြုတ်ချိန် field များ ဖြစ်ပြီး registry key context ပါဝင်ပါသည်။ Native USB output ရှိ အသုံးပြုသူ MountPoints2 အချိန်များသည် သက်ဆိုင်ရာ user hive ရင်းမြစ်ကို ထိန်းထားပါသည်။ |
| System Info၊ ထည့်သွင်းထားသော ပရိုဂရမ်များ၊ AppCompat၊ အပလီကေးရှင်း မှတ်တမ်း | တိကျစွာ မှတ်တမ်းတင်ထားသော install၊ shutdown၊ inventory/လှုပ်ရှားမှုနှင့် key metadata field များ။ Native System Info ၏ profile/version array များသည် ၎င်းတို့အတွင်းရှိ nested အချိန်များကို ထိန်းထားပါသည်။ |
| Audit policy၊ လုံခြုံရေးဆက်တင်များ၊ MuiCache၊ generic registry | ပေးထားပါက key last-write အချိန်များ။ အချိန်မပါသော value/counter များကို native input တွင် ဆက်လက် ရရှိနိုင်ပါသည်။ |
| Persistence Hunter | ထောက်ခံသော key ၏ last-write အချိန်နှင့် ချိတ်ဆက်စစ်ဆေးထားသော ပြောင်းလဲချိန်။ Finding တစ်ခုသည် ၎င်းကိုယ်တိုင် timestamp ပါသော install လုပ်ခြင်း သို့မဟုတ် compromise ဖြစ်ခဲ့ကြောင်း ဆုံးဖြတ်ချက် မဟုတ်ပါ။ |
| Windows Firewall မှတ်တမ်းများ | စာကြောင်းတစ်ကြောင်းစီ၏ အချိန်ကို firewall ၏ လုပ်ဆောင်ချက်ဖြင့် label တပ်ထားသည် (`Windows Firewall allowed inbound connection`၊ `Windows Firewall dropped inbound packet`)၊ `INFO-EVENTS-LOST` စာကြောင်းအတွက်မူ `Windows Firewall could not log every event` ဖြစ်သည်။ protocol၊ address များနှင့် port များကို path အဖြစ် ထားသည်။ အချိန်များသည် offset မပါသော local time ဖြစ်သောကြောင့် `--assume-offset` လိုအပ်သည်။ ခွင့်ပြုခဲ့သော connection တစ်ခုက session အောင်မြင်ခဲ့ကြောင်း မပြပါ။ |
| IIS | Sigma rule နှင့် ကိုက်ညီသော request တစ်ခုစီ၏ မှတ်တမ်းတင်ထားသော အချိန်ဖြစ်ပြီး rule ခေါင်းစဉ်ကို timestamp အမျိုးအစားအဖြစ် ပြသပါသည်။ `--include-iis-requests` ကို အသုံးပြုလျှင် alert များအပြင် `IIS-Requests` ထဲမှ အတန်းအားလုံးကိုပါ ထည့်သွင်းပါသည်။ ကိုက်ညီမှုသည် စမ်းသပ်မှု သို့မဟုတ် မအောင်မြင်သော ကြိုးပမ်းမှု ဖြစ်နိုင်သောကြောင့် HTTP status ကို စစ်ဆေးပါ။ |
| Apache၊ Nginx နှင့် Tomcat access log များ | `WebAccessLogs-SigmaAlerts` အတွက်လည်း ထိုနည်းတူပင် ဖြစ်ပါသည်- ကိုက်ညီမှု တစ်ခုစီကို ၎င်း၏ request အချိန်တွင် ထည့်ပြီး ထိုအချိန်ကို မှတ်တမ်းတင်ထားသော offset မှ UTC သို့ ပြောင်းပါသည်။ `--include-web-requests` ကို အသုံးပြုလျှင် `WebAccessLogs-Requests` ထဲမှ အတန်းအားလုံးကိုပါ ထည့်သွင်းပါသည်။ access log စာကြောင်း မဟုတ်သော အတန်းများတွင် အချိန် မပါသောကြောင့် ချန်ထားပါသည်။ |
| Hayabusa | Rule၊ level၊ channel၊ event ID နှင့် ရရှိနိုင်သော detail context တို့ ပါဝင်သည့် event/alert timestamp။ Rule အများအပြားနှင့် ကွဲပြားသော correlation row များကို သီးခြားစီ ထားပါသည်။ |

မူလ export သည် ထပ်နေသော metadata များ အပါအဝင် timestamp projection တိုင်းကို ထိန်းထားပါသည်။ အထက်တွင် ဖော်ပြခဲ့သည့်အတိုင်း ၎င်း၏ အမည်ရှည်၏ အချိန်များနှင့် ထပ်နေသော 8.3 အမည်တို၏ FN အချိန်များကိုမူ တစ်ကြိမ်သာ ရေးပါသည်။ ၎င်းသည် output တစ်ခုလုံးကို ခြုံ၍ (global) စီခြင်း သို့မဟုတ် ထပ်နေသည်များ ပေါင်းစည်းခြင်းကို မပြုလုပ်ပါ။ `--sort` ဖြင့် ထပ်နေသော projection များကို ပေါင်းစည်းပါသည်။ ထို့ကြောင့် တူညီသော input များမှ စီမထားသော export ထက် row အရေအတွက် နည်းနိုင်ပါသည်။ အဓိပ္ပာယ် သို့မဟုတ် အထောက်အထား ရင်းမြစ် ကွဲပြားသော တူညီသည့် timestamp အများအပြားကို mode နှစ်ခုလုံးတွင် ထိန်းထားပါသည်။ ထပ်နေခြင်းကို ဆုံးဖြတ်သည့် identity တွင် ကွန်ပျူတာ၊ ရင်းမြစ်၊ artifact၊ record၊ အချိန်၏ အဓိပ္ပာယ်နှင့် recovery အခြေအနေတို့ ပါဝင်ပါသည်။ ပေါင်းစည်းထားသော row များတွင် `DuplicateCount` နှင့် အရေအတွက် ကန့်သတ်ထားသော အခြား path/source field များကို မှတ်တမ်းတင်ပါသည်။ ကွဲပြားသော ရင်းမြစ်များကို ၎င်းတို့၏ path များနှင့် timestamp များ ဆင်တူသည်ဆိုရုံမျှဖြင့် ဘယ်သောအခါမျှ ပေါင်းစည်းခြင်း မပြုပါ။ Raw source ကို ဖြေရှင်း၍ မရသည့်အခါ မတူညီသော capture များကို တစ်ခုတည်းအဖြစ် မပေါင်းမိစေရန် input record ၏ identity ကို ထိန်းထားပါသည်။

`--merge-times` သည် record တစ်ခု၏ အချိန်တူ event များကို ၎င်းတို့၏ အဓိပ္ပာယ်နှင့် source field မှလွဲ၍ အခြား ကွဲပြားမှု မရှိသည့်အခါ row တစ်ခုတည်းအဖြစ် ရေးပါသည်။ ထိုအခါ `TimestampType` နှင့် `SourceField` တွင် ပေါင်းထားသော တန်ဖိုးအားလုံးကို projection အစီအစဉ်အတိုင်း ` | ` ဖြင့် ခြား၍ စာရင်းပြုစုပါသည်။ ဥပမာ `MFT SI Data modified | MFT SI Metadata changed | MFT SI Created` ဖြစ်ပါသည်။ အဓိပ္ပာယ်တစ်ခုကို filter လုပ်လိုပါက ထိုစာရင်းအတွင်း၌ ရှာဖွေရပါမည်။ Path၊ source သို့မဟုတ် `Details` ကွဲပြားသော event များသည် ၎င်းတို့၏ ကိုယ်ပိုင် row များတွင် ဆက်ရှိနေပါသည်။

### တိကျမှု၊ local အချိန်များနှင့် ယူဆချက်များ { #precision-local-times-and-assumptions }

UTC ဖြစ်ကြောင်း သိရှိထားသော field များနှင့် offset ကို တိကျစွာ ဖော်ပြထားသော timestamp များကို UTC သို့ normalize လုပ်ပါသည်။ 100 ns FILETIME များ အပါအဝင် မူလ တန်ဖိုးများနှင့် ၎င်းတို့၏ မှတ်တမ်းတင်ထားသော တိကျမှုကို ထိန်းထားပါသည်။ ရင်းမြစ် parser သို့မဟုတ် downstream viewer က အချိန်ကို ပတ် (round) ပြီးသား ဖြစ်နိုင်ပါသည်။ ဤညွှန်ကြားချက်သည် ဆုံးရှုံးသွားသော တိကျမှုကို ပြန်လည်မရယူနိုင်ပါ။

Upstream parser က `Z` ဖြင့် serialize လုပ်ထားသည့်တိုင် shell-item/FAT field အချို့သည် local time အဓိပ္ပာယ် ရှိပါသည်။ Timeline သည် parse လုပ်ထားသော တန်ဖိုးနှင့် field ၏ မူလရင်းမြစ်ကို ထိန်းထားသော်လည်း မရှိသော endpoint time zone ကို ပြန်လည်မရယူနိုင်သကဲ့သို့ upstream ပြောင်းလဲမှုကိုလည်း အတည်မပြုနိုင်ပါ။ ထိုကဲ့သို့သော အချိန်ကို host များအကြား တိကျစွာ ချိတ်ဆက်စစ်ဆေးရန် မသုံးမီ raw artifact နှင့် endpoint setting များကို စစ်ဆေးအတည်ပြုပါ။

Offset မပါဘဲ artifact ကလည်း time zone ကို မသတ်မှတ်ထားသော timestamp ကို UTC ဟု တိတ်တဆိတ် မယူဆဘဲ time zone မဖြေရှင်းရသေးသော timestamp အဖြစ် ရေတွက်ပါသည်။ အထောက်အထားက ခိုင်လုံစွာ ထောက်ခံပါက အပေါင်း/အနုတ် လက္ခဏာပါသော ပုံသေ offset တစ်ခုကို ပေးပါ:

```bash
juntei super-timeline -f Amcache.jsonl --input-artifact amcache \
  --assume-offset "+09:00" -o Timeline.csv
```

ရက်စွဲသာပါသော တန်ဖိုးများအတွက်လည်း ထို option လိုအပ်ပါသည်။ ၎င်းတို့၏ သန်းခေါင်ယံ anchor ကို **ရက်အဆင့် တိကျမှု (day precision)** ရှိသော ယူဆချက်အဖြစ် label တပ်ပါသည်။ ၎င်းသည် သန်းခေါင်ယံတွင် လေ့လာတွေ့ရှိခဲ့သော event မဟုတ်ပါ။ Time zone အမည်များနှင့် daylight saving စည်းမျဉ်းများကို လက်မခံပါ။ မရှိသော၊ သုည၊ မမှန်ကန်သော နှင့် အပိုင်းအခြား ပြင်ပရှိ တန်ဖိုးများသည် ဖန်တီးထားသော (synthetic) epoch event များကို မထုတ်ပေးပါ။ တိကျစွာ မှတ်တမ်းတင်ထားသော မှန်ကန်သည့် 1970 ရက်စွဲကိုမူ ထိန်းထားပါသည်။

ရွေးချယ်နိုင်သော category လေးခုကို မူလအားဖြင့် ဖယ်ထုတ်ထားပါသည်:

- `--include-collection-times`: စုဆောင်းမှု/ခွဲခြမ်းစိတ်ဖြာမှု filesystem ပေါ်ရှိ LNK/Jump List source ဖိုင် metadata။ ဤ event များကို endpoint လှုပ်ရှားမှုနှင့် ခွဲခြားရန် `collection_filesystem` ဟု label တပ်ပါသည်။
- `--include-interpreted-times`: registry reader က FILETIME အဖြစ် ပြသထားသော generic registry QWORD value များ။ ထိုကဲ့သို့ value အများအပြားသည် အမှန်တကယ်တွင် counter များ ဖြစ်သောကြောင့် ၎င်းတို့ကို `interpreted_value` ဟု label တပ်ပါသည်။
- `--include-iis-requests`: alert ဖြစ်ပေါ်စေသော request များအပါအဝင် IIS request အားလုံး။ ၎င်းတို့ကို `IIS HTTP request` ဟု label တပ်ပါသည်။ အသုံးများသော web server တစ်ခုသည် ထိုကဲ့သို့ request သန်းပေါင်းများစွာကို မှတ်တမ်းတင်နိုင်ပါသည်။
- `--include-web-requests`: alert ဖြစ်ပေါ်စေသော request များအပါအဝင် Apache၊ Nginx နှင့် Tomcat request အားလုံး။ ၎င်းတို့ကို `Apache HTTP request`၊ `Nginx HTTP request` သို့မဟုတ် `Tomcat HTTP request` ဟု label တပ်ပါသည် (server ကို မသိလျှင် `Web server HTTP request`)။

## Output နှင့် ကျော်သွားသော record များ { #output-and-skipped-records }

ဤ command သည် `-o` ဖြင့် ရွေးထားသော **timeline ကိုသာ** `-t` ဖြင့် ရွေးထားသော format (မူလ `csv`၊ သို့မဟုတ် `jsonl`) ဖြင့် ရေးပါသည်။ အချိန်မပါသော record များ၊ diagnostic သို့မဟုတ် summary အတွက် တွဲဖက်ဖိုင်များကို မဖန်တီးသလို record တစ်ခုချင်းစီအတွက် diagnostic spool ဖိုင်များကိုလည်း မဖန်တီးပါ။ ယခင် run များမှ ကျန်ရှိနေသော တွဲဖက်ဖိုင်များကို မထိဘဲ ထားပါသည်။

မူလအားဖြင့် output ကို ကျစ်လစ်သော (compact) ပုံစံဖြင့် ရေးပြီး gzip ဖြင့် ချုံ့သည်။ `-o SuperTimeline.csv` သုံးလျှင် `SuperTimeline.csv.gz` ရရှိသည်။ မချုံ့လိုပါက `.gz` မပါသော ဖိုင်အမည်နှင့် `--no-compression` ကို သုံးပါ။ `--full` သည် မူလမက်ဆေ့ချ်၊ အသေးစိတ်အချက်အလက်နှင့် MFT အမည်တိုများ၏ သီးခြားအတန်းများကို ထိန်းထားသည်။ ရွေးချယ်စရာနှစ်ခုကို သီးခြားသုံးနိုင်သည်။

Compact output သည် MFT အမည်တိုနှင့် အမည်ရှည်တို့ နှစ်ဖက်စလုံးမှ တစ်ခုနှင့်တစ်ခုသာ တွဲဖက်နေပြီး ရက်စွဲဖြင့် မစစ်ထုတ်မီ FN timestamp များ ကိုက်ညီမှသာ အမည်တိုကို ပေါင်းပါသည်။ မသေချာသော အမည်များကို သီးခြားအတန်းများတွင် ထားရှိသည်။

ပေါင်းထားသော အမည်တိုသည် အမည်ရှည် row ၏ parse လုပ်ထားသော ဖိုင်၊ input record၊ တည်နေရာနှင့် source field ကို အသုံးပြုပါသည်။ Reference တစ်ခု ကွဲပြားပါက အမည်တို၏ တည်နေရာကို ရှာရန် `Details` ထဲမှ `ShortNameInputRecord`၊ `ShortNameLocation` သို့မဟုတ် `ShortNameSourceField` ကို ကြည့်ပါ။ Timesketch profile သည် ၎င်းအတွက် မဖြစ်မနေ လိုအပ်သော message ကို mode နှစ်ခုလုံးတွင် ထိန်းထားပါသည်။

Terminal အနှစ်ချုပ်သည် timeline event အရေအတွက်နှင့် အချိန်မပါသော record အရေအတွက်ကို ဖော်ပြပါသည်။ မမှန်ကန်သော timestamp အရေအတွက်နှင့် time zone မဖြေရှင်းရသေးသော အရေအတွက်တို့ကို သုည မဟုတ်ပါက သီးခြားစီ ပြသပါသည်။ `--sort` ဖြင့် ပေါင်းစည်းလိုက်သော ထပ်နေသည့် event အရေအတွက်ကိုလည်း ဖော်ပြပါသည်။ အမည်ရှည်ပေါ်တွင် ထားလိုက်သော အမည်တို အချိန် အရေအတွက်နှင့် `--merge-times` ပါပါက အခြား event တစ်ခု၏ row ထဲသို့ ပေါင်းထည့်လိုက်သော event အရေအတွက်ကိုလည်း ဖော်ပြပါသည်။ Timeline event မထွက်သော record များအတွက်နှင့် artifact ၏ context အပြည့်အစုံအတွက် မူလ parse လုပ်ထားသော ရလဒ်များကို ထိန်းသိမ်းထားပါ။

ခိုင်လုံသော time zone ယူဆချက်ကို စောင့်နေသည့် မှန်ကန်သော ရက်စွဲများကို မမှန်ကန်သော timestamp အဖြစ် မဟုတ်ဘဲ time zone မဖြေရှင်းရသေးသည့်အဖြစ် ရေတွက်ပါသည်။ မည်သည့် timestamp ကိုမျှ အတုဖန်တီး မထည့်ပါ။ အသုံးပြုနိုင်သော အချိန်နှင့် ချိတ်ဆက်၍ မရသော record များကို ဖန်တီးထားသော (synthetic) epoch event များအဖြစ် timeline ထဲသို့ မထည့်ပါ။

တောင်းဆိုထားသော အချိန်အပိုင်းအခြား ပြင်ပတွင် မှန်ကန်သော အချိန်ရှိသည့် record များကို အချိန်မပါသော record များအဖြစ် မဟုတ်ဘဲ filter ဖြင့် ဖယ်ထားသော record များအဖြစ် ရေတွက်ပါသည်။ Export အောင်မြင်ခြင်းသည် ရွေးချယ်ထားသော parse လုပ်ထားသည့် input များကို အောင်မြင်စွာ process လုပ်ပြီးကြောင်းကိုသာ ဆိုလိုပါသည်။ Artifact တိုင်းကို စုဆောင်းထားကြောင်း၊ field တိုင်းတွင် timestamp ရှိကြောင်း သို့မဟုတ် တိုက်ခိုက်မှုတိုင်းကို ဖော်ထုတ်နိုင်ကြောင်း မဆိုလိုပါ။

CSV export များသည် nested metadata ကို flatten လုပ်နိုင်ပါသည်: System Info profile များ၊ USB အသုံးပြုသူ mount point များ၊ shell item များနှင့် အခြား ဖွဲ့စည်းထားသော context များသည် native JSON/JSONL တွင် ပိုမို ပြည့်စုံနိုင်ပါသည်။ ထို field များ အရေးပါသည့်အခါ native input ကို အသုံးပြုပါ။ CSV export က ချန်လှပ်ခဲ့သော ဒေတာကို timeline က ပြန်လည် တည်ဆောက်၍ မရပါ။ မပံ့ပိုးသော artifact ID များနှင့် ပုံစံမမှန်သော input ဖိုင်များသည် တစ်စိတ်တစ်ပိုင်း ရလဒ်များပါသော အောင်မြင်မှုအဖြစ် မပြီးဆုံးဘဲ error ဖြစ်စေပါသည်။

## စွမ်းဆောင်ရည်နှင့် output ဘေးကင်းမှု { #performance-and-output-safety }

Input များကို stream လုပ်ပြီး အပြိုင် process လုပ်ပါသည်။ မူလအားဖြင့် worker တစ်ခုစီသည် format လုပ်ပြီးသော event fragment တစ်ခုကို ရေးပါသည်။ Fragment များကို စီခြင်း သို့မဟုတ် ၎င်းတို့၏ event ဖွဲ့စည်းပုံများကို ပြန်ဖတ်ခြင်း မပြုဘဲ input ဖိုင် အစီအစဉ်အတိုင်း ဆက်ပေါင်းပါသည်။ ဖိုင်အများအပြားကို process လုပ်သည့်အခါတွင်ပင် CSV တွင် header တစ်ခုသာ ရှိပါသည်။ Output အစီအစဉ်သည် worker အရေအတွက် မည်မျှပင်ဖြစ်စေ အမြဲ တူညီ (deterministic) ပါသည်။ ၎င်းသည် အချိန်အစဉ်လိုက် ဖြစ်သည်ဟု မဆိုလိုပါ။

`Input files` သည် ရွေးချယ်ထားသော parse လုပ်ထားသည့် input များနှင့် Hayabusa timeline များ၏ စုစုပေါင်း အရွယ်အစားကို ပြပါသည်။ `Results saved` သည် သိမ်းဆည်းထားသော timeline ဖိုင်၏ အရွယ်အစားကို ပြပါသည်။ နှစ်ခုလုံးသည် `auto-parse` ကဲ့သို့ပင် ဖတ်ရလွယ်သော `KiB`/`MiB`/`GiB` ယူနစ်များကို အသုံးပြုပါသည်။

`--sort` ဖြင့် buffer များကို private ယာယီ ဖိုင်တွဲသို့ spill လုပ်ပြီးနောက် အကန့်အသတ်ရှိသော merge pass များက အချိန်အစဉ်လိုက် output ကို ထုတ်ပေးပါသည်။ စီရာတွင် 1970 မတိုင်မီ ရက်စွဲများ အပါအဝင် integer စက္ကန့်နှင့် nanosecond အပြည့်အစုံကို အသုံးပြုပါသည်။ အချိန်တူသော event များ၏ အစီအစဉ်သည် worker အရေအတွက်နှင့် sort budget မည်သို့ပင်ဖြစ်စေ deterministic ဖြစ်ပါသည်။ Progress bar သည် ထပ်ခါထပ်ခါ pass များ အပါအဝင် ကြားဖြတ် merge နှင့် နောက်ဆုံး merge များအတွင်း process လုပ်သော event တစ်ခုစီအတွက် ရှေ့သို့ တိုးပါသည်။ ၎င်းကို terminal တွင် ပြသပြီး output ကို redirect လုပ်ထားသည့်အခါ ဖျောက်ထားပါသည်။

`--memory-limit` သည် `--sort` နှင့်သာ သက်ဆိုင်ပါသည်: ၎င်းသည် စုစုပေါင်း **sort-buffer budget** ဖြစ်ပြီး process RSS ကန့်သတ်ချက် မဟုတ်ပါ။ Input record များ၊ JSON object/string overhead၊ CSV buffer များနှင့် merge record များအတွက် memory ထပ်မံ လိုအပ်ပါသည်။ Budget သေးငယ်ပါက worker အရေအတွက်ကို လျှော့ချပါသည်။ `--max-record-size` သည် parse လုပ်ထားသော input record တစ်ခု၏ အရွယ်အစားကို ကန့်သတ်ပါသည် (မူလ 16 MiB)။ Pretty JSON array/အစီရင်ခံစာ တစ်ခုကို ထိပ်တန်းအဆင့် input document တစ်ခုအဖြစ် ရေတွက်ပါသည်။ ပိုကြီးသော document များအတွက် ကန့်သတ်ချက်ကို မြှင့်ရန် သို့မဟုတ် ပို၍ကောင်းသည်မှာ JSONL ကို အသုံးပြုရန် လိုအပ်နိုင်ပါသည်။ CSV parser ၏ read-ahead သည်လည်း ဤကန့်သတ်ချက်ထဲသို့ ပါဝင်ပါသည်။

ယာယီ disk နေရာသည် နောက်ဆုံး ရလဒ်များအပြင် format လုပ်ထားသော event fragment များ (မူလ) သို့မဟုတ် ချဲ့ထွင်ထားသော sort record များနှင့် merge pass များ (`--sort`) ကို ဆံ့ရပါမည်။ Mode နှစ်ခုလုံးတွင် ယာယီ output staging နှင့် မအောင်မြင်သော input များ၏ ရလဒ်ကို publish မလုပ်မိစေရန် ကာကွယ်မှုကို ဆက်လက် ထားရှိပါသည်။ Record တစ်ခုမှ event အများအပြား ထွက်ပေါ်နိုင်သောကြောင့် timeline သည် input ထက် များစွာ ကြီးနိုင်ပါသည်။ သင့်လျော်သည့်အခါ အချိန်အပိုင်းအခြား/artifact များကို filter လုပ်ပြီး လုံလောက်သော နေရာလွတ်ရှိသည့် ယာယီ volume ကို ရွေးချယ်ပါ။

Ctrl+C သည် လုပ်ငန်းကို စနစ်တကျ ရပ်တန့်စေပြီး private sort/staging ဖိုင်တွဲများကို ဖယ်ရှားကာ code `130` ဖြင့် ထွက်ပါသည်။ Linux နှင့် macOS တွင် SIGTERM နှင့် SIGHUP အတွက်လည်း ထိုနည်းအတိုင်း ဖြစ်ပါသည်။ Timeline ကို ဖတ်ခြင်း၊ normalize လုပ်ခြင်း၊ merge လုပ်ခြင်းနှင့် ရေးခြင်းတို့ ပြုလုပ်နေစဉ် publish မစတင်မီအထိ ပယ်ဖျက်ရန် တောင်းဆိုထားခြင်း ရှိ/မရှိကို စစ်ဆေးပါသည်။ ဖမ်းယူ၍ မရသော ရပ်တန့်မှု သို့မဟုတ် မီးပျက်ခြင်းကြောင့် ယာယီဖိုင်များ ကျန်ရှိနိုင်ပါသေးသည်။

ရှိပြီးသား output ကို အစားထိုးရေးရန် `-C` လိုအပ်ပါသည်။ Timeline သည် input များ၊ manifest များ၊ ကိုးကားထားသော local အထောက်အထားများ သို့မဟုတ် ၎င်းတို့၏ ကာကွယ်ထားသော အထောက်အထား ဖိုင်တွဲများကို ထပ်ရေး၍ မရပါ။ Input error သို့မဟုတ် sort မအောင်မြင်မှု ဖြစ်ပါက ရှိပြီးသား timeline ကို မထိဘဲ ထားပါသည်။ ပြီးစီးသော timeline ကို ၎င်း၏ destination ဘေးတွင် stage လုပ်ပြီးမှ destination ကို atomic အစားထိုးပါသည်။ ယခင် ပြည့်စုံသော export ကို ထိန်းထားရန် အရေးကြီးပါက run တိုင်းအတွက် output ဖိုင်အမည်အသစ်ကို အသုံးပြုပါ။

## ပိုမိုသစ်သော multi-table parser များ { #newer-multi-table-parsers }

Native JSON/JSONL တွင် table အမည်တစ်ခုစီ ပါဝင်ပါသည်။ Standalone CSV အတွက် ဘရောက်ဇာ၊ WebCache နှင့် Outlook adapter များသည် column schema မှ ၎င်း၏ table ကို ခွဲခြားသိရှိသောကြောင့် CSV ကို အမည်ပြောင်းခြင်း သို့မဟုတ် အလိုအလျောက် parsing ၏ source suffix များကို အသုံးပြုခြင်းက timestamp အဓိပ္ပာယ်ဖော်ပုံကို မပြောင်းလဲစေပါ။ UAL သည် ၎င်း၏ တိကျစွာ သိရှိထားသော timestamp field များကို ထိန်းထားပါသည်။ Access counter များနှင့် မသက်ဆိုင်သော ရက်စွဲနှင့်တူသည့် စာသားများကို ရက်စွဲများအဖြစ် ခန့်မှန်းယူဆခြင်း မပြုပါ။

Outlook property row များကို ၎င်းတို့၏ ကြေညာထားသော type သည် time သို့မဟုတ် multiple-time type ဖြစ်မှသာ project လုပ်ပါသည်။ ရက်စွဲပါဝင်သော string သည် string အဖြစ်သာ ကျန်ရှိပါသည်။ Embedded message များသည် ၎င်းတို့၏ item ID များနှင့် parent reference များကို ထိန်းထားပြီး ပူးတွဲဖိုင်ကို extract လုပ်ခဲ့သည့်အချိန်များကို သိမ်းဆည်းထားသော ပူးတွဲဖိုင် timestamp များအစား အစားထိုး အသုံးမပြုပါ။ အချိန်မပါသော file၊ recipient၊ contact သို့မဟုတ် property row များသည် native output တွင် ကျန်ရှိနေပြီး terminal အနှစ်ချုပ်က ၎င်းတို့ကို အချိန်မပါသော မှတ်တမ်းများအဖြစ် ရေတွက်ပါသည်။

ဤ parser များအတွက်လည်း တူညီသော CSV နှင့် JSONL output schema များကို အသုံးပြုပါသည်။ Artifact အသစ်တစ်ခု ထပ်ထည့်ခြင်းက CSV column ရာနှင့်ချီ မတိုးစေပါ။ Artifact အလိုက် context ကို `Details` တွင်သာ ထားပါသည်။

## နောက်ထပ် အသေးစိတ်များ { #further-details }

- [Timesketch CSV/JSONL import](https://timesketch.org/guides/user/import-from-json-csv/)
- [Plaso timestamp ချဲ့ထွင်ခြင်းနှင့် legacy CSV](https://plaso.readthedocs.io/en/latest/sources/user/Output-format-l2tcsv.html)
- [Plaso output နှင့် formatting](https://plaso.readthedocs.io/en/latest/sources/user/Output-and-formatting.html)
- [အထောက်အထားနှင့် အဓိပ္ပာယ်ဖော်ခြင်း](../overview/evidence-model.md)
- [ထုတ်ယူမှု ပုံစံများ](../getting-started/output-formats.md)
