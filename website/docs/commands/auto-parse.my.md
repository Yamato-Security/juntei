# စုဆောင်းထားသော ဒေတာကို အလိုအလျောက် ခွဲခြမ်းခြင်း { #automatic-collection-parsing }

`auto-parse` သည် ကွန်ပျူတာ အများအပြားမှ Windows triage collection ကို ဖွဲ့စည်းထားသော ခွဲခြမ်းစိတ်ဖြာမှု ဖိုင်တွဲအဖြစ်
အမြန်ဆုံး ပြောင်းလဲပေးသော နည်းလမ်း ဖြစ်ပါသည်။ ၎င်းကို အထောက်အထား root နှင့် output ဖိုင်တွဲအသစ်တစ်ခု ပေးပါ။ ၎င်းသည်
စုဆောင်းထားသော စနစ်များကို ရှာဖွေတွေ့ရှိပြီး ၎င်းတို့၏ ကွန်ပျူတာအမည်များကို ခွဲခြားသတ်မှတ်ကာ ကိုက်ညီသော Juntei parser
တိုင်းကို အပြိုင် လည်ပတ်စေပါသည်။

```bash
juntei auto-parse -d <EVIDENCE> -o <OUTPUT>
```

မူလ output သည် CSV ဖြစ်ပါသည်။ ထို CSV ရလဒ်များကို ထိန်းထားရင်း `jq` သို့မဟုတ် SIEM import အတွက် JSONL timeline
တစ်ခုကို ထပ်ထည့်ပါ။

```bash
juntei auto-parse -d <EVIDENCE> -o <OUTPUT> -j <OUTPUT>/timeline.jsonl
```

!!! warning "Output နှင့် အထောက်အထား tree များကို သီးခြားထားပါ"
    Juntei သည် `<EVIDENCE>` အတွင်းရှိသော သို့မဟုတ် `<EVIDENCE>` ကို ပါဝင်သော output ဖိုင်တွဲကို လက်မခံပါ။ ၎င်းသည်
    ထုတ်လုပ်ထားသော ဒေတာကို အထောက်အထားအဖြစ် ပြန်လည်ရှာဖွေတွေ့ရှိခြင်းမှ ကာကွယ်ပြီး `--clobber` က ရင်းမြစ် collection
    ရှိ ဖိုင်များကို ထိခိုက်ခြင်းမှ ကာကွယ်ပါသည်။

## VHDX disk image များ { #vhdx-disk-images }

VHDX၊ E01 နှင့် Ex01 ပုံရိပ်များရှိ NTFS တွင် Juntei သည် စက်တွင်းရှိ Windows Overlay Filter (WOF) ဖိုင်များကို အပိုင်းလိုက် ဖတ်သည် (XPRESS4K၊ XPRESS8K၊ XPRESS16K နှင့် LZX)။ ဖြည်ထားသော အကြောင်းအရာကို စစ်ဆေးပြီး အက်ပ်ဖွင့်ရန် အမည်ကွဲများနှင့် ဖိုင်တွဲချိတ်ဆက်နေရာများကို ကျော်သွားသည်။ ဖတ်မရသော ဖိုင်များကို `ImageErrors` တွင် ဖော်ပြသည်။ ဒေါင်းလုဒ်လုပ်ပြီးသော OneDrive ဖိုင်များနှင့် OneDrive folder များကို အခြားဖိုင်နှင့် folder များကဲ့သို့ ဖတ်သည်။ Symbolic link များနှင့် online-only ဖိုင်များတွင် စက်တွင်း data မရှိသဖြင့် ဗလာ placeholder ဖြစ်ပြီး parser က ဖတ်ရန်လိုမှသာ `ImageErrors` တွင် မှတ်တမ်းတင်သည်။

`--vhdx` ဖြင့် `auto-parse` သည် [ys-vhdx-parser](https://github.com/Yamato-Security/ys-vhdx-parser) ကို သုံးကာ **Linux၊ macOS နှင့် Windows** တွင် VHDX ကို တိုက်ရိုက်ဖတ်သည်။ OS mount၊ FUSE သို့မဟုတ် administrator အခွင့်အရေး မလိုအပ်ပါ။

```bash
# A directory of images, searched recursively
juntei auto-parse -d /cases/vhdx --vhdx -o parsed
# One image
juntei auto-parse -d host1.vhdx --vhdx -o parsed -j timeline.jsonl
```

ပုံမှန် `--image-layout auto` သည် root တွင် `Windows` ရှိပြီး စုဆောင်းမှု အမှတ်အသားများ မရှိလျှင် disk ဟု သတ်မှတ်သည်။ Root ထဲသို့ ဖြည်ထားသည့် စုဆောင်းမှုအပါအဝင် logical collection များအတွက် `--image-layout collection` သည် ထုတ်ယူထားသော index များကိုသာ ဖတ်သည်။ `--image-layout disk` သည် မူရင်း disk index များကို ဖတ်ပြီး source လမ်းကြောင်းသည် `:$INDEX_ALLOCATION:$I30` ဖြင့် ဆုံးသည်။

Juntei သည် စိစစ်ရန် လိုအပ်သော ဖိုင်များကို အီမေ့ချ်ရှိ NTFS ဗော်လျူမ်များမှ သီးသန့် အလုပ်နေရာသို့ ကူးယူသည်။ ဥပမာအားဖြင့် registry hive များ၊ NTFS မက်တာဒေတာ၊ ဒေတာဘေ့စ်များ၊ IIS နှင့် အခြား ဝဘ်ဆာဗာများ၏ မှတ်တမ်းများ၊ Windows Firewall မှတ်တမ်းများ၊ PowerShell စာသားမှတ်တမ်းများ၊ shell မှတ်တမ်းများ၊ thumbnail cache များနှင့် အချိန်ဇယား သတ်မှတ်ထားသော အလုပ်များ ပါဝင်သည်။ ESE ဒေတာဘေ့စ်များအတွက် ဖိုင်တွဲတူရှိ လုပ်ငန်းစဉ် မှတ်တမ်းများနှင့် checkpoint ဖိုင်များကိုလည်း ကူးယူသည် ([ESE မှတ်တမ်း ပြန်လည်ဖွင့်ခြင်း](ese-recover.md) ကို ကြည့်ပါ)။ အခြား သာမန်ဖိုင်များကို မူလပြင်ဆင်ချိန် ပါဝင်သော ဖိုင်အလွတ်များဖြင့် ကိုယ်စားပြုလေ့ရှိသည်။ စနစ်စတင်ချိန်တွင် လုပ်ဆောင်သည့် ပရိုဂရမ်ကဲ့သို့ ဖိုင်တစ်ခု၏ အကြောင်းအရာကို လိုအပ်မှသာ `persistence-hunter` က အီမေ့ချ်မှ တိုက်ရိုက်ဖတ်သည်။

**ရလဒ်များအပြင် ကူးယူသောဖိုင်များအတွက် disk နေရာ လိုအပ်သည်။** ပံ့ပိုးလျှင် သုညဧရိယာများကို sparse အဖြစ် ရေးသည်။ အမည်၊ ဖွဲ့စည်းပုံ၊ hard link နှင့် modification time များကို ထိန်းသိမ်းသည်။ PowerShell history source modification time နှင့် LNK နှင့် Jump List source time များသည် ယာယီဖိုင်များမှ မဟုတ်ဘဲ မူရင်း NTFS metadata snapshot မှ လာသည်။ Parser error ရှိလည်း ပုံမှန်အဆုံးသတ်ပါက မိတ္တူများကို ဖယ်ရှားပြီး forced termination တွင် ကျန်နိုင်သည်။ မူရင်းကို read-only ထားပြီး pending VHDX log များကို memory ထဲတွင်သာ အသုံးချသည်။

Host ရှာဖွေမှု၊ CSV/JSON/JSONL နှင့် `-j` သည် ပုံမှန် pipeline ကို သုံးသည်။ `manifest.json` ရှိ `Image` သည် မူရင်း image ဖြစ်ပြီး `EvidenceRoot` သည် အတွင်း relative path ဖြစ်သည်။ Read error နှင့် မလုံခြုံသောအမည်များကို `ImageErrors` နှင့် `manifest.csv` failed row များတွင် မှတ်တမ်းတင်သည်။ ဖတ်နိုင်သောရလဒ်များကို ထိန်းသိမ်းပြီး input မပြည့်စုံလျှင် exit code 1 ပြန်ပေးသည်။ မလုံခြုံသော သို့မဟုတ် မရှင်းလင်းသောအမည်များကို ပြောင်းမပေးပါ။ အထက်တွင် ဖော်ပြထားသော directory index များမှလွဲ၍ alternate data stream `Zone.Identifier` ကဲ့သို့သော Named NTFS stream များကို မထုတ်ပေးသော်လည်း သာမန်ဖိုင်အဖြစ် စုဆောင်းထားသော artifact များကို အသုံးပြုနိုင်သည်။

အခြား program များအတွက် filesystem ဖော်ပြသော သီးခြား [`mount` command](mount.md) သည် Linux FUSE လိုအပ်ဆဲ ဖြစ်သည်။ `auto-parse --vhdx` က ၎င်းကို မသုံးပါ။

Staging သည် ပုံမှန်အားဖြင့် output filesystem ရှိ သီးသန့် directory ကို အသုံးပြုသည်။ အခြား disk ပေါ်ရှိ ရှိပြီးသား directory ကို ရွေးရန် `--temp-dir` ကို သုံးပါ။ မူရင်း metadata ကို output filesystem တွင် သီးခြားသိမ်းထားသဖြင့် staging disk ပြည့်လျှင်လည်း ဖတ်နိုင်ပြီးသောဖိုင်များကို parse လုပ်နိုင်သည်။ မိတ္တူနှင့် ရလဒ်နှစ်မျိုးလုံးအတွက် နေရာချန်ပါ။ Output volume ကိုယ်တိုင်ပြည့်လျှင် ရလဒ်များမသိမ်းနိုင်ပါ။ Ctrl+C သည် parser process များကို ရပ်ပြီး private workspace ကိုရှင်းကာ code 130 ဖြင့်ထွက်သည်။ SIGKILL သို့မဟုတ် မီးပျက်ခြင်းကြောင့် မိတ္တူများကျန်နိုင်သည်။ Image ရှာရာတွင် ဖတ်မရသော subdirectory များကို ကျော်သော်လည်း input root ဖတ်မရခြင်းသည် error ဖြစ်ဆဲဖြစ်သည်။

Staging directory သည် output directory ၏ အပြင်ဘက်တွင် ရှိရမည်။ Linux နှင့် macOS တွင် SIGTERM နှင့် SIGHUP သည်လည်း parser process များကို ရပ်ပြီး workspace ကို ရှင်းလင်းပေးသည်။

```bash
juntei auto-parse --vhdx -d evidence.vhdx -o parsed --temp-dir /large-disk/work
```

## E01 နှင့် Ex01 disk image များ { #e01-and-ex01-disk-images }

`--e01` သည် physical EWF1 (`.E01`) နှင့် EWF2 (`.Ex01`) image များကို **Linux၊ macOS နှင့် Windows** တွင် native အဖြစ် ဖတ်သည်။ FUSE၊ OS mount သို့မဟုတ် administrator ခွင့်ပြုချက် မလိုပါ။ [ys-e01-parser](https://github.com/Yamato-Security/ys-e01-parser) နှင့် အထက်ပါ NTFS parsing လုပ်ငန်းစဉ်ကို အသုံးပြုသည်။

အပိုင်းခွဲထားသော image ၏ ပထမ segment ကို ပေးပါ။ `.E02` အပါအဝင် ဆက်စပ်ဖိုင်အားလုံးကို မူရင်းအမည်များဖြင့် တစ်နေရာတည်းတွင် ထားပါ။ Disk အပြည့် (MBR/GPT) နှင့် NTFS volume တစ်ခုတည်းကို ပံ့ပိုးသည်။ ပုံစံနှစ်မျိုးပါသော directory အတွက် `--vhdx --e01` ကို သုံးပါ။

ယာယီနေရာနှင့် မူရင်း metadata လိုအပ်ချက်များသည် အတူတူဖြစ်သည်။ E01 image များတွင် များသောအားဖြင့် disk တစ်ခုလုံး ပါဝင်ပြီး parsing မစမီ image အားလုံးကို staging လုပ်သော်လည်း parser များ ဖတ်သောဖိုင်များကိုသာ ကူးယူသဖြင့် ပုံမှန်အားဖြင့် အသုံးပြုထားသောနေရာ၏ အစိတ်အပိုင်းအနည်းငယ်သာ လိုအပ်သည်။ Image များကို read-only ဖတ်သည်။ Acquisition အတွင်း ပျောက်နေသောဒေတာနှင့် ဖွင့်စဉ် သို့မဟုတ် ဖတ်စဉ်တွေ့သော ပျက်စီးမှုများကို `ImageErrors` နှင့် `manifest.csv` တွင် ဖော်ပြသည်။ ဖတ်နိုင်သည့်ရလဒ်များကို သိမ်းပြီး exit code 1 ပြန်ပေးသည်။ ဝင်ဖတ်သည့်ဒေတာကိုသာ စစ်ဆေးပြီး chunk အားလုံး သို့မဟုတ် media တစ်ခုလုံး၏ hash ကို မစစ်ပါ။ Logical `.L01` နှင့် `.Lx01` ဖိုင်များကို ငြင်းပယ်ပြီး password option မရှိပါ။

သီးခြား `mount` command သည် Linux FUSE လိုအပ်ဆဲဖြစ်သော်လည်း native automatic parsing အတွက် မလိုပါ။

```bash
juntei auto-parse --e01 -d evidence -o parsed
juntei auto-parse --e01 -d disk.E01 -o parsed
juntei auto-parse --vhdx --e01 -d evidence -o parsed -j timeline.jsonl
```

VHDX နှင့် E01 ပုံရိပ်များတွင် Juntei သည် `SYSTEM\MountedDevices` ကို GPT အပိုင်း၏ GUID သို့မဟုတ် MBR ဒစ်လက်မှတ်နှင့် အစဘိုက်အကွာအဝေးတို့ဖြင့် တိုက်ဆိုင်စစ်ဆေးသည်။ တစ်ခုတည်းနှင့် ကိုက်ညီမှသာ ဒရိုက်အက္ခရာ သတ်မှတ်သည်။ ထို့ကြောင့် မတူညီသော volume များပေါ်ရှိ Active Directory ဒေတာဘေ့စ်နှင့် မှတ်တမ်းများကို ရှာဖွေနိုင်သည်။ သတ်မှတ်ချက်နှင့် ၎င်း၏ရင်းမြစ်ကို `manifest.json` ထဲရှိ `ImageDriveMappings` တွင် ကြည့်ပါ။

ပုံရိပ်တစ်ခုကိုသာ စစ်ဆေးနေစဉ် ဖတ်နိုင်သော တတိယ NTFS volume သည် ဒရိုက် D ဖြစ်ကြောင်း အခြားသက်သေက အတည်ပြုပါက ပြထားသော ဘိုက်အကွာအဝေးကို စစ်ဆေးပြီး `--map-drive D=Volume-3` ကို သုံးပါ။ အခြားဒရိုက်များအတွက် အဆိုပါရွေးချယ်မှုကို ထပ်သုံးနိုင်သည်။ အက္ခရာ သို့မဟုတ် volume တစ်ခုကို နှစ်ကြိမ်မသတ်မှတ်ပါနှင့်။ ကိုယ်တိုင်သတ်မှတ်ထားသည့် တန်ဖိုးများကို ဦးစားပေးသည်။

```bash
juntei auto-parse --e01 -d disk.E01 --map-drive D=Volume-3 -o parsed
```

## Output time zone { #output-time-zone }

Parse လုပ်ထားသော timestamp များသည် analyst ကွန်ပျူတာ၏ local time zone နှင့် မသက်ဆိုင်ဘဲ မူလအားဖြင့် UTC ဖြစ်ပါသည်။ UTC
သည် Windows event-log ပုံစံ `2026-10-20T08:46:38.2001668Z` ကို အသုံးပြုပါသည်: ISO 8601 ရက်စွဲ/အချိန်၊ ရက်စွဲနှင့် အချိန်ကြားတွင်
`T` နှင့် UTC အတွက် `Z` ဖြစ်ပါသည်။ ရရှိနိုင်သော ဒဿမ ဂဏန်းများကို ထိန်းသိမ်းထားပါသည်။
`manifest.json` ၏ `GeneratedUTC` သည်လည်း ဤပုံစံကို အသုံးပြုပါသည်။ Console ၏ `Start time` နှင့် `End time`
တို့သည် output time zone မည်သို့ပင်ဖြစ်စေ `2026-11-04 09:15:02` ကဲ့သို့ analyst ကွန်ပျူတာ၏ local အချိန် ဖြစ်ပါသည်။

ပုံသေ ပြသမည့် offset ကို `-Z, --timezone` ဖြင့် ရွေးချယ်ပါ။

```bash
juntei auto-parse -d evidence/ -o parsed-jst/ --timezone "+09:00"
juntei auto-parse -d evidence/ -o parsed-offset/ -Z "-01:00"
juntei auto-parse -d evidence/ -o parsed-half-hour/ -Z "+02:30"
```

Offset သည် အပေါင်း/အနှုတ် လက္ခဏာပါသော ဂဏန်းနှစ်လုံး `HH:MM` တန်ဖိုး ဖြစ်ပါသည် (နာရီ `00–23`၊ မိနစ် `00–59`)။
`JST` ကဲ့သို့ အမည်များ၊ `+9` ကဲ့သို့ အတိုချုံ့ထားသော တန်ဖိုးများနှင့် မမှန်ကန်သော အပိုင်းအခြားများသည် ဥပမာ syntax ပါသော error
ကို ထုတ်ပေးပါသည်။ UTC အတွက် option ကို ချန်လှပ်ပါ သို့မဟုတ် `--timezone "+00:00"` ကို အသုံးပြုပါ။ ပုံသေ offset သည်
daylight saving စည်းမျဉ်းများကို အသုံးမချပါ။

Option သည် artifact တစ်ခုချင်းစီ၏ CSV၊ JSON နှင့် JSONL ရလဒ်များနှင့် ထပ်ဆောင်း `-j` JSONL export ရှိ parse လုပ်ထားသော
timestamp များနှင့် သက်ဆိုင်ပါသည်။ ဥပမာ `2026-10-20T08:46:38.2001668Z` သည်
`2026-10-20T17:46:38.2001668+09:00` ဖြစ်လာပါသည်။ နှစ်ခုလုံးသည် တူညီသော အခိုက်အတန့်ကို ဖော်ပြပါသည်။

`UTC` ဖြင့် အဆုံးသတ်သော ရှိပြီးသား အမည်များ အပါအဝင် field အမည်များသည် တည်ငြိမ်စွာ ရှိနေပါသည်။ ပြောင်းလဲထားသော တန်ဖိုးများသည်
ရွေးချယ်ထားသော offset ကို တိကျစွာ သယ်ဆောင်ပါသည်။ Manifest နှစ်ခုလုံးရှိ `OutputTimeZone` သည် တောင်းဆိုထားသော ပြသမည့်
offset ကို မှတ်တမ်းတင်ပြီး `GeneratedUTC` သည် UTC run metadata အဖြစ် ကျန်ရှိပါသည်။ Parser တစ်ခုချင်းစီ၏ log များသည် parser
များ၏ မူလ UTC အနှစ်ချုပ်များကို ထိန်းထားပါသည်။

Raw FILETIME/epoch ဂဏန်းများ၊ registry-value dictionary များ၊ ရင်းမြစ် time-zone ပြင်ဆင်မှု၊ text metadata၊ ရက်စွဲသာပါသော
တန်ဖိုးများနှင့် သိရှိထားသော offset မရှိသည့် local နာရီတန်ဖိုးများကို ထိန်းသိမ်းထားပါသည်။ Juntei သည် မသိသော local အချိန်တွင်
`Z` ကို မထည့်ပါ။ FAT မှ ဆင်းသက်လာသော shell-item နာရီများ (ShellBags/OpenSaveMRU ရှိ `Item*UTC` နှင့် LNK/Jump List
`TargetItems`) တွင် မှတ်တမ်းတင်ထားသော offset မရှိပါ။ ၎င်းတို့၏ legacy UTC label များ သို့မဟုတ် ပြသထားသော `Z` suffix သည် UTC
ဖြစ်ကြောင်း မသက်သေပြသောကြောင့် offset option က ၎င်းတို့ကို ထိန်းသိမ်းထားပါသည်။
လွတ်လပ်သော စာသား အနှစ်ချုပ်များ ပါဝင်သော CSV column များသည် ၎င်းတို့၏ မှတ်တမ်းတင်ထားသော စာသားကို ထိန်းထားပြီး
JSON/JSONL သည် nested ဖြစ်သော parse လုပ်ထားသည့် timestamp များကို ဖွဲ့စည်းထားသော field များအဖြစ် ထိန်းသိမ်းပါသည်။

UTC သည် ရှိပြီးသား parser output ကို တိုက်ရိုက် အသုံးပြုပါသည်။ သုညမဟုတ်သော offset ကို တိကျစွာ သတ်မှတ်လျှင် parser worker
တစ်ခုစီအတွင်း streaming formatting pass တစ်ခု ထပ်ထည့်ပါသည်။ ၎င်းသည် အထောက်အထားကို မပြောင်းလဲဘဲ ပြသမည့် တန်ဖိုးများကိုသာ ပြောင်းလဲပါသည်။

Offset က timestamp ကို နှစ် `0000–9999` အပြင်ဘက်သို့ ရွှေ့မည်ဆိုလျှင် ထိုတန်ဖိုးသည် ၎င်း၏ မူလ တိကျသော offset ကို ထိန်းထားပါသည်။
ဒဿမ ဂဏန်း ကိုးလုံးထက် ပိုသော တန်ဖိုးများကိုလည်း ပတ်ခြင်းမပြုဘဲ မပြောင်းလဲဘဲ ထားပါသည်။ Juntei သည် parser ၏ `*-logs.txt` ဖိုင်တွင်
warning တစ်ခုကို မှတ်တမ်းတင်ပြီး အခြား timestamp များကို ပြောင်းလဲပါသည်။ ပုံစံမမှန်သော CSV/JSON သို့မဟုတ် output error သည်
task ကို မအောင်မြင်စေဆဲ ဖြစ်ပြီး သက်ရောက်မှုရှိသော မူလ ရလဒ်ဖိုင်ကို မပြောင်းလဲဘဲ ထားပါသည်။

## ၎င်း ရှာဖွေတွေ့ရှိသည့် အရာများ { #what-it-discovers }

Juntei သည် `System32`၊ `Prefetch` သို့မဟုတ် `AppCompat` ဖိုင်တွဲ ပါဝင်သော `Windows` အမည်ရှိ ဖိုင်တွဲများကို
စာလုံးအကြီးအသေး မခွဲခြားဘဲ recursive ရှာဖွေပါသည်။ နောက်ဆုံးနှစ်ခုကို အသိအမှတ်ပြုခြင်းဖြင့် Prefetch သို့မဟုတ် Amcache သာ
ပါဝင်သော ရည်ရွယ်ချက်ရှိ collection များကိုလည်း ပံ့ပိုးပါသည်။ ၎င်းသည် `AppData\Roaming\Microsoft\Windows` ကဲ့သို့
user-profile ဖိုင်တွဲများကို ဖယ်ထုတ်ပါသည်။ `C:\Windows.old\Windows` ကဲ့သို့ nested ဖြစ်သော legacy ထည့်သွင်းမှုများကို
ထပ်နေသော ကွန်ပျူတာများ မဖြစ်စေဘဲ အပြင်ဘက် စုဆောင်းထားသော volume သို့ သတ်မှတ်ပါသည်။ မူလ အများဆုံး depth သည် 10
ဖြစ်ပါသည်။ ၎င်းသည် အောက်ပါကဲ့သို့ အသုံးများသော Velociraptor path များကို လွှမ်းခြုံပါသည်။

```text
<EVIDENCE>/<collection>/uploads/auto/C%3A/Windows
```

Collection ကို ပိုမိုနက်ရှိုင်းစွာ nest လုပ်ထားမှသာ ကန့်သတ်ချက်ကို ပြောင်းပါ။

```bash
juntei auto-parse -d evidence -o parsed --max-depth 15
```

ရှာဖွေတွေ့ရှိသော စနစ်တစ်ခုစီအတွက် ကွန်ပျူတာအမည်ကို ဤအစီအစဉ်အတိုင်း ရွေးချယ်ပါသည်။

1. အနီးဆုံး ancestor `client_info.json` ရှိ `hostname` (၎င်း၏ တန်ဖိုးကို manifest တွင် `FQDN` အဖြစ် ထိန်းထားသည်)။
2. စုဆောင်းထားသော `SYSTEM` registry hive ရှိ `ComputerName`။
3. Drive နှင့် Velociraptor `uploads/auto` scaffolding ကို ကျော်ပြီး `_F.…` ကဲ့သို့ suffix ကို ဖယ်ရှားထားသော
   အနီးဆုံး အသုံးဝင်သည့် collection ဖိုင်တွဲ အမည်။

အမည်များကို ဖိုင်တွဲအမည်များအဖြစ် အသုံးပြုရန် ဘေးကင်းအောင် ပြုလုပ်ပါသည်။ ထပ်နေသော အမည်များသည် ၎င်းတို့၏ output ဖိုင်တွဲနှင့်
`Comp` တန်ဖိုး နှစ်ခုလုံးတွင် ဂဏန်း suffix ရရှိသောကြောင့် သီးခြားစနစ်များကို JSON တွင် ခွဲခြားနိုင်ဆဲ ဖြစ်ပါသည်။
Manifest သည် hostname ကို ရှာဖွေတွေ့ရှိသည့်အတိုင်း သီးခြား `Hostname` field တွင် ထိန်းထားပါသည်။

စနစ်များကို ဖော်ပြပြီးနောက် `auto-parse` သည် `Parser tasks` ၏ အပေါ်တွင် တိုက်ရိုက် `Timezone:` စာကြောင်းတစ်ကြောင်းကို
ပုံနှိပ်ပါသည်။ ၎င်းသည် ရွေးချယ်ထားသော output timezone ကို ပြသပါသည်: မူလအားဖြင့် `UTC`၊ သို့မဟုတ် `--timezone "+09:00"`
ကို အသုံးပြုသည့်အခါ `UTC+09:00` ကဲ့သို့ တန်ဖိုး ဖြစ်ပါသည်။ Label သည် အစိမ်းရောင်ဖြစ်ပြီး တန်ဖိုးသည် အခြား အနှစ်ချုပ်
တန်ဖိုးများကဲ့သို့ terminal ၏ မူလ စာသားအရောင်ကို အသုံးပြုပါသည်။ `-K, --no-color` က စာကြောင်းကို ရိုးရိုး ထားပါသည်။
စုဆောင်းထားသော စနစ်များ၏ time-zone ပြင်ဆင်မှုကို [စနစ်အချက်အလက်](../artifacts/system-info.md) ရလဒ်များတွင်
ရရှိနိုင်ပါသည်။

## ၎င်း လည်ပတ်စေသော parser များ { #parsers-it-runs }

[**အုပ်စု 72 ခုရှိ မှုခင်းစစ်ဆေးရေး အထောက်အထား 295 မျိုး**](../overview/supported-evidence.md#individual-artifacts)

Parser တစ်ခု မအောင်မြင်ခြင်းက အခြား parser များကို မရပ်တန့်စေပါ။ `auto-parse` သည် ရှာဖွေတွေ့ရှိသော ကွန်ပျူတာတိုင်းအတွက်
ဤ job များကို လည်ပတ်စေပါသည်။ Job များသည် `parse-ntfs mft`၊ `parse-registry amcache`၊ `parse-ese srum` နှင့်
`parse-file prefetch` ကဲ့သို့ manual parsing နှင့် တူညီသော ရင်းမြစ်အလိုက် အုပ်စုဖွဲ့ထားသည့် ညွှန်ကြားချက်များကို အသုံးပြုပါသည်။

- Amcache
- [အုပ်စုမူဝါဒဖိုင်များ](../artifacts/group-policy.md#files) (`parse-file group-policy`)
- [Registry ရှိ အုပ်စုမူဝါဒ အခြေအနေ](../artifacts/group-policy.md#registry) (`parse-registry group-policy`)
- `$MFT`
- `$LogFile` NTFS redo/undo record များ
- Prefetch record များနှင့် သီးခြား Prefetch execution timeline
- USN Journal
- `$I30` directory index များ
- `$Boot` boot sector များနှင့် `$Secure:$SDS` security descriptor များ
- SRUM
- အသုံးပြုသူ ဝင်ရောက်မှု မှတ်တမ်း (UAL)
- [AD CS Certification Authority ဒေတာဘေ့စ်](../artifacts/certlog.md): CA တစ်ခု၏ certificate request တိုင်းကို
  ၎င်း၏ certificate နှင့်အတူ၊ requester မဟုတ်သော အခြား identity ကို အမည်တပ်ထားသည့်နေရာများတွင် မှတ်ချက်များနှင့်အတူ
- [လက်မှတ်ရုပ်သိမ်းစာရင်းများ](../artifacts/certlog.md#crls)
- domain controller ၏ `ntds.dit` ကို SYSVOL နှင့် စုဆောင်းထားသော ကွန်ပျူတာတိုင်းနှင့်အတူ Group Policy ခွဲခြမ်းစိတ်ဖြာခြင်း
- domain controller ၏ `ntds.dit` ရှိ Active Directory account များ- user များ၊ ကွန်ပျူတာများ၊ group များ၊ managed
  service account များနှင့် trust account များကို ၎င်းတို့၏ flag များ၊ delegation၊ အချိန်များနှင့် group membership များနှင့်အတူ
- Windows အချိန်လိုင်း (`ActivitiesCache.db`): activity များ၊ ဆိုင်းငံ့ထားသော upload များနှင့် ပြန်လည်ရယူထားသော
  ဖျက်ထားသည့် row များ
- [Capability Access Manager](../artifacts/capability-access.md) (`CapabilityAccessManager.db`,
  `CapabilityConsentStorage.db`): camera၊ microphone၊ တည်နေရာနှင့် အခြား capability များကို အသုံးပြုမှုများ၊
  prompt များနှင့် privacy setting များ
- [Diagnostic ဒေတာ](../artifacts/event-transcript.md) (`EventTranscript.db`): Diagnostic Data Viewer အတွက် Windows
  သိမ်းထားသော event များ
- Windows အသိပေးချက်များ (`wpndatabase.db`): toast၊ tile၊ badge နှင့် raw notification များကို ၎င်းတို့၏ စာသားနှင့်အတူ၊
  notification များအတွက် register လုပ်ထားသော app များ၊ push channel များနှင့် ပြန်လည်ရယူထားသော ဖျက်ထားသည့် notification များ
- ဝဘ် ဘရောက်ဇာ history၊ download များ၊ cookie များနှင့် form history (Chromium-based နှင့် Firefox-based ဘရောက်ဇာများ)
- Internet Explorer နှင့် legacy Edge ၏ WebCache: history၊ download များ၊ cookie များနှင့် cache entry များ
- BITS job များ (`qmgr.db`): URL၊ local path၊ ပိုင်ရှင်၊ state၊ error များနှင့် notification command line ပါသော
  တန်းစီထားသည့် download နှင့် upload တိုင်း၊ database မှ carve လုပ်ထားသော ယခင် record များ
- Windows Search အညွှန်း: index လုပ်ထားသော ဖိုင်၊ ဖိုင်တွဲ၊ e-mail နှင့် ဝဘ်စာမျက်နှာတိုင်းကို ၎င်း၏ metadata နှင့်
  စာသား ကောက်နုတ်ချက်နှင့်အတူ `Windows.edb` မှနှင့် Windows 11 22H2 နှင့် နောက်ပိုင်း၏ SQLite database များမှ
  table တစ်ခုတည်းတွင်
- Outlook PST၊ OST၊ MSG နှင့် OFT ဖိုင်များ: ဖိုင်တွဲများ၊ item များ၊ လက်ခံသူများ၊ ပူးတွဲဖိုင်များ၊ contact များ၊
  ပြက္ခဒိန် item များနှင့် task များ
- LNK shortcut များ
- Jump Lists
- [Notepad tab များ](../artifacts/notepad-tabs.md): Windows 11 Notepad ၏ tab များ၊ ၎င်းတို့၏ ဖိုင်များ၊ ဆက်တင်များနှင့် စာသား (မသိမ်းရသေးသော edit များကို replay လုပ်ထားသည်) နှင့် ၎င်း၏ window များ၏ tab အစီအစဉ်
- Recycle Bin: ဖျက်ထားသော item များ၏ မူလ path၊ အရွယ်အစား၊ ဖျက်ချိန်နှင့် အသုံးပြုသူ
- [Thumbnail cache များ](../artifacts/thumbcache.md): Explorer က cache လုပ်ထားသော thumbnail တစ်ခုစီ၊ ၎င်း၏ cache ID၊
  ပုံအမျိုးအစား၊ အရွယ်အစားနှင့် SHA-256 တို့နှင့်အတူ (ပုံများကို မသိမ်းဆည်းပါ)
- Scheduled task ဖိုင်များ (`Windows\System32\Tasks` နှင့် `Windows\Tasks\*.job`): task တစ်ခုစီ၏ action များ၊ account၊
  trigger များ၊ setting များနှင့် မှတ်ပုံတင်မှု အသေးစိတ်များ၊ `.job` ဖိုင်၏ နောက်ဆုံး run
- RDP bitmap cache များ: အသုံးပြုသူ မြင်ခဲ့သော အဝေးရှိ မျက်နှာပြင်များ၏ tile များ၊ cache ဖိုင်တစ်ခုစီ၏
  collage ပုံနှင့်အတူ
- AnyDesk၊ TeamViewer၊ Splashtop၊ RustDesk၊ Atera နှင့် ScreenConnect log များ: ချိတ်ဆက်မှုများ၊ session တောင်းဆိုချက်များ၊
  remote ID နှင့် လိပ်စာများ၊ authentication များ၊ ဖိုင်လွှဲပြောင်းမှုများ၊ command များနှင့် session အဆုံးများ
- ShimCache
- Persistence Hunter (allow/block profile များပါသော ရင်းမြစ်ဖြတ်ကျော် persistence စစ်ဆေးချက် 131 ခု)
- Defender detection history: detection တိုင်းကို ၎င်း၏ status၊ အသုံးပြုသူ၊ process နှင့် resource များနှင့်အတူ၊
  quarantine ဘယ်တော့မှ မလုပ်ခဲ့သော ခြိမ်းခြောက်မှုများ အပါအဝင်
- Defender quarantine metadata
- Open နှင့် Save As dialog မှတ်တမ်း
- ပြန်လည်ရယူနိုင်သော ဖျက်ထားသည့် ဒေတာ အပါအဝင် registry key နှင့် value အားလုံး
- Service များ၊ RecentDocs၊ TaskCache၊ SAM account များ၊ registry autostart တည်နေရာများ၊ UserAssist၊ BAM၊
  ထည့်သွင်းထားသော ပရိုဂရမ်များ၊ MuiCache၊ ShellBags နှင့် USB device များ
- စနစ်အချက်အလက်: အမည်များ၊ Windows ဗားရှင်း၊ time zone၊ နောက်ဆုံး shutdown၊ profile များနှင့် SID များ
- Audit policy: စနစ်ကို မည်သည့် security event များ log လုပ်ရန် သတ်မှတ်ထားခဲ့သည်
- Boot ပြင်ဆင်မှု (BCD နှင့် BCD-Template)
- ကွန်ရက် profile များ၊ interface များ၊ share များ၊ port proxy များနှင့် route များ
- LSA secret များ၏ အမည်များနှင့် အချိန်များ၊ အသုံးပြုဆဲ cached domain logon များ (မည်သည့်အရာကိုမျှ decrypt မလုပ်ပါ)
- [DPAPI credential များနှင့် key များ](../artifacts/dpapi.md): master key များ၊ CREDHIST၊ Credential Manager ဖိုင်များ၊ vault များ၊ Wi-Fi profile များနှင့် Chromium ဘရောက်ဇာ key များ၊ ကွန်ပျူတာ၏ ကိုယ်ပိုင် `DPAPI_SYSTEM` က ဖွင့်ပေးသည့်အရာများနှင့်အတူ (password မယူပါ၊ မည်သည့် secret ကိုမျှ မဖော်ပြပါ)
- [ပရိုဂရမ် ကိုက်ညီမှု အကူ မှတ်တမ်းများ](../artifacts/pca.md)
- [.NET CLR အသုံးပြုမှု မှတ်တမ်းများ](../artifacts/clr-usage-logs.md)
- [WMI သိုလှောင်ရုံ](../artifacts/wmi-repository.md)
- [PowerShell မှတ်တမ်း](../artifacts/powershell-history.md), [PowerShell transcript ဖိုင်များ](../artifacts/powershell-transcripts.md), [Unix shell နှင့် REPL မှတ်တမ်း](../artifacts/shell-history.md)
- [CryptnetUrlCache](../artifacts/cryptnet-url-cache.md)
- [Windows Firewall မှတ်တမ်းများ](../artifacts/firewall.md)
- [IIS W3C နှင့် HTTPERR လော့ဂ်များ](execution.md#parse-file-iis)
- [ဝဘ် ဝင်ရောက်မှု မှတ်တမ်းများ](../artifacts/web-access-logs.md) (Apache၊ Nginx နှင့် Tomcat)
- [Defender ကာကွယ်မှု မှတ်တမ်းများ](../artifacts/defender-logs.md)
- [အပလီကေးရှင်း လိုက်ဖက်မှု](../artifacts/appcompat.md), [FeatureUsage၊ RecentApps နှင့် Taskbar တွင် ပင်ထိုးထားသော အရာများ](../artifacts/featureusage.md), [အပလီကေးရှင်း မှတ်တမ်း](../artifacts/app-history.md)
- [နောက်ဆုံးအသုံးပြုထားသော စာရင်းများ](../artifacts/mru.md), [Microsoft Office](../artifacts/office.md), [လုံခြုံရေးဆက်တင်များ](../artifacts/security-settings.md)

Persistence Hunter သည် တစ်စိတ်တစ်ပိုင်း allow ကိုက်ညီမှုများ အပါအဝင် severity တိုင်းကို ထိန်းထားပါသည် (`--min-severity info`)။
`LOW` သည် စုံစမ်းရန် အမျိုးအစားခွဲခြားချက် ဖြစ်ပါသည်။ Signature metadata မရှိခြင်းကြောင့် အန္တရာယ်ရှိသော command များအတွက်လည်း
၎င်းကို ထုတ်ပေးနိုင်ပါသည်။ အလိုအလျောက် inventory သည် ဤ entry များကို manual ညွှန်ကြားချက်၏ မူလ medium threshold ဖြင့်
မဖယ်ရှားပါ။

Hunter သည် အလိုအလျောက် parser process တစ်ခုစီအတွင်း worker တစ်ခုကို အသုံးပြုပါသည်။ ၎င်းသည် `auto-parse -T <N>`
၏ process budget ကို child တိုင်းရှိ CPU-size pool နောက်တစ်ခုဖြင့် မြှောက်ခြင်းမှ ကာကွယ်ပါသည်။ သီးခြား
`persistence-hunter -T <N>` သည် hunter ၏ ကိုယ်ပိုင် worker thread များကို ထိန်းချုပ်ပါသည်။

CSV `$MFT` output တွင် timestamp အားလုံးနှင့် short name များ ပါဝင်ပါသည်။ Registry output တွင် raw ဒေတာနှင့်
`REG_QWORD` value များ၏ FILETIME အဓိပ္ပာယ်ဖော်ချက် ပါဝင်ပါသည်။ JSON နှင့် JSONL SRUM output တွင် value-state
metadata ပါဝင်ပါသည်။ Defender ဖိုင်များနှင့် resident `$MFT` stream များကို အလိုအလျောက် **မထုတ်ယူပါ**။

`--mft-slack` ဖြင့် `$MFT` output တွင် FILE record များ၏ slack ၌ ကျန်ရှိနေသော file name များကိုလည်း [`parse-ntfs mft -x`](../artifacts/mft.md) ရေးသည့်အတိုင်း ထည့်သွင်းပါသည်- CSV တွင် `FromSlack` အမှတ်အသားပါ row များ၊ JSON နှင့် JSONL တွင် `SlackFileNames` ဖြစ်ပါသည်။ `--code-page` ကို LNK ဖိုင်များ၊ Jump List များ၊ ShellBags နှင့် OpenSaveMRU တို့တွင် အသုံးပြုပါသည်။

စုဆောင်းမထားသော artifact သည် ပုံမှန် `skipped` task ဖြစ်ပြီး မအောင်မြင်မှု မဟုတ်ပါ။

## Output layout { #output-layout }

ရလဒ်များကို ကွန်ပျူတာနှင့် စုံစမ်းစစ်ဆေးရေး အမျိုးအစားအလိုက် စီစဉ်ထားပါသည်။ အမျိုးအစား ဖိုင်တွဲများသည် `Accounts` နှင့်
`FileAndFolderOpening` ကဲ့သို့ PascalCase ကို အသုံးပြုပါသည်။ Amcache နှင့် Jump Lists table များသည် ဖိုင်အမည် prefix များဖြင့်
၎င်းတို့၏ အမျိုးအစားများထဲတွင် တိုက်ရိုက် ရှိပါသည်။ ကွန်ပျူတာ ဖိုင်တွဲအမည်များသည် ရှာဖွေတွေ့ရှိသည့် စာလုံးပေါင်းအတိုင်း ရှိပါသည်။ ရှိပြီးသား output
ဖိုင်တွဲများကို migrate မလုပ်ပါ။ အမည်ပေးပုံ အဟောင်းမှ ပြောင်းသည့်အခါ output ဖိုင်တွဲအသစ်ကို ရွေးချယ်ပါ။ Parser တစ်ခုစီသည်
artifact ကို မစုဆောင်းထားသည့်အခါ အပါအဝင် ၎င်း၏ ရလဒ်များဘေးတွင် `<artifact>-logs.txt` ဖိုင်တစ်ခုကို ရေးသားပါသည်။
Artifact တစ်ခုစီတွင် မတူညီသော column များ ရှိသောကြောင့် CSV သည် သီးခြား table များကို ထားပါသည်။

```text
<OUTPUT>/
├── manifest.json
├── manifest.csv
├── HOST1/
│   ├── Accounts/
│   │   ├── CertLog.csv
│   │   ├── CertLog-CRLs.csv
│   │   ├── CertLog-logs.txt
│   │   ├── DPAPI.csv
│   │   ├── DPAPI-logs.txt
│   │   ├── Registry-LsaSecrets.csv
│   │   ├── Registry-LsaSecrets-logs.txt
│   │   ├── Registry-SAM.csv
│   │   └── Registry-SAM-logs.txt
│   ├── Applications/
│   │   ├── Registry-AppHistory.csv
│   │   ├── Registry-AppHistory-logs.txt
│   │   ├── Registry-InstalledPrograms.csv
│   │   └── Registry-InstalledPrograms-logs.txt
│   ├── BrowserActivity/
│   │   ├── Browser-Cookies.csv
│   │   ├── Browser-Downloads.csv
│   │   ├── Browser-FormHistory.csv
│   │   ├── Browser-History.csv
│   │   ├── Browser-logs.txt
│   │   ├── WebCache-Containers.csv
│   │   ├── WebCache-Cookies.csv
│   │   ├── WebCache-Downloads.csv
│   │   ├── WebCache-Entries.csv
│   │   ├── WebCache-History.csv
│   │   └── WebCache-logs.txt
│   ├── Communication/
│   │   ├── Notifications.csv
│   │   ├── Notifications-logs.txt
│   │   ├── Outlook-Attachments.csv
│   │   ├── Outlook-Calendar.csv
│   │   ├── Outlook-Contacts.csv
│   │   ├── Outlook-Files.csv
│   │   ├── Outlook-Folders.csv
│   │   ├── Outlook-Items.csv
│   │   ├── Outlook-Recipients.csv
│   │   ├── Outlook-Tasks.csv
│   │   └── Outlook-logs.txt
│   ├── ExternalDevices/
│   │   ├── Registry-USB.csv
│   │   └── Registry-USB-logs.txt
│   ├── FileAndFolderOpening/
│   │   ├── JumpLists-AutomaticDestinations.csv
│   │   ├── JumpLists-CustomDestinations.csv
│   │   ├── JumpLists-logs.txt
│   │   ├── LNK.csv
│   │   ├── LNK-logs.txt
│   │   ├── NotepadTabs.csv
│   │   ├── NotepadTabs-logs.txt
│   │   ├── Registry-Office.csv
│   │   ├── Registry-Office-logs.txt
│   │   ├── Registry-MRU.csv
│   │   ├── Registry-MRU-logs.txt
│   │   ├── Registry-OpenSaveMRU.csv
│   │   ├── Registry-OpenSaveMRU-logs.txt
│   │   ├── Registry-RecentDocs.csv
│   │   ├── Registry-RecentDocs-logs.txt
│   │   ├── Registry-ShellBags.csv
│   │   └── Registry-ShellBags-logs.txt
│   ├── FileExistence/
│   │   ├── RecycleBin.csv
│   │   ├── RecycleBin-logs.txt
│   │   ├── Registry-Amcache-Devices.csv
│   │   ├── Registry-Amcache-Files.csv
│   │   ├── Registry-Amcache-Summary.csv
│   │   ├── Registry-Amcache-logs.txt
│   │   ├── Registry-ShimCache.csv
│   │   ├── Registry-ShimCache-logs.txt
│   │   ├── Thumbcache.csv
│   │   ├── Thumbcache-logs.txt
│   │   ├── WindowsSearch.csv
│   │   └── WindowsSearch-logs.txt
│   ├── FileSystem/
│   │   ├── Boot.csv
│   │   ├── Boot-logs.txt
│   │   ├── I30.csv
│   │   ├── I30-logs.txt
│   │   ├── LogFile.csv
│   │   ├── LogFile-logs.txt
│   │   ├── MFT.csv
│   │   ├── MFT-logs.txt
│   │   ├── SecureSDS.csv
│   │   ├── SecureSDS-logs.txt
│   │   ├── UsnJournal.csv
│   │   └── UsnJournal-logs.txt
│   ├── NetworkActivity/
│   │   ├── BitsJobs.csv
│   │   ├── BitsJobs-logs.txt
│   │   ├── CryptnetUrlCache.csv
│   │   ├── CryptnetUrlCache-logs.txt
│   │   ├── FirewallLogs.csv
│   │   ├── FirewallLogs-logs.txt
│   │   ├── IIS-Requests.csv  # when IIS logs are found
│   │   ├── IIS-SigmaAlerts.csv  # with --sigma or --sigma-rules
│   │   ├── IIS-logs.txt
│   │   ├── Registry-Networks.csv
│   │   ├── Registry-Networks-logs.txt
│   │   ├── SRUM-NetworkConnections.csv
│   │   ├── SRUM-NetworkUsages.csv
│   │   ├── SRUM-PushNotifications.csv
│   │   ├── WebAccessLogs-Requests.csv
│   │   ├── WebAccessLogs-SigmaAlerts.csv
│   │   └── WebAccessLogs-logs.txt
│   ├── LateralMovement/
│   │   ├── GPO-GPOs.csv  # and the other GPO-<Table>.csv tables, from a domain controller
│   │   ├── GPO-logs.txt
│   │   ├── NTDS.csv  # accounts, computers and groups, from a domain controller
│   │   ├── NTDS-logs.txt
│   │   ├── RdpCache/  # collages; also every tile with --extract-rdp-tiles
│   │   ├── RdpCache.csv
│   │   ├── RdpCache-logs.txt
│   │   ├── Registry-RemoteAccess.csv
│   │   ├── Registry-RemoteAccess-logs.txt
│   │   ├── RemoteAccessLogs.csv
│   │   ├── RemoteAccessLogs-logs.txt
│   │   ├── UAL-Clients.csv
│   │   ├── UAL-RoleAccess.csv
│   │   ├── UAL-SystemIdentity.csv
│   │   └── UAL-logs.txt
│   ├── Persistence/
│   │   ├── PersistenceHunter.csv
│   │   ├── PersistenceHunter-logs.txt
│   │   ├── Registry-BCD.csv
│   │   ├── Registry-BCD-logs.txt
│   │   ├── Registry-Persistence.csv
│   │   ├── Registry-Persistence-logs.txt
│   │   ├── Registry-Services.csv
│   │   ├── Registry-Services-logs.txt
│   │   ├── Registry-TaskCache.csv
│   │   ├── Registry-TaskCache-logs.txt
│   │   ├── ScheduledTasks.csv
│   │   ├── ScheduledTasks-logs.txt
│   │   ├── WMIRepository.csv
│   │   └── WMIRepository-logs.txt
│   ├── ProcessExecution/
│   │   ├── ActivitiesCache.csv
│   │   ├── ActivitiesCache-logs.txt
│   │   ├── CapabilityAccess.csv
│   │   ├── CapabilityAccess-logs.txt
│   │   ├── Registry-AppCompat.csv
│   │   ├── Registry-AppCompat-logs.txt
│   │   ├── Registry-FeatureUsage.csv
│   │   ├── Registry-FeatureUsage-logs.txt
│   │   ├── Registry-BAM.csv
│   │   ├── Registry-BAM-logs.txt
│   │   ├── Registry-MuiCache.csv
│   │   ├── Registry-MuiCache-logs.txt
│   │   ├── Prefetch.csv
│   │   ├── Prefetch-logs.txt
│   │   ├── PrefetchTimeline.csv
│   │   ├── PrefetchTimeline-logs.txt
│   │   ├── PCA.csv
│   │   ├── PCA-logs.txt
│   │   ├── CLRUsageLogs.csv
│   │   ├── CLRUsageLogs-logs.txt
│   │   ├── SRUM-AppResourceUseInfo.csv
│   │   ├── SRUM-AppTimelineProvider.csv
│   │   ├── Registry-UserAssist.csv
│   │   └── Registry-UserAssist-logs.txt
│   ├── Registry/
│   │   ├── Registry-Dump.csv
│   │   └── Registry-Dump-logs.txt
│   ├── SecurityProducts/
│   │   ├── Registry-SecuritySettings.csv
│   │   ├── Registry-SecuritySettings-logs.txt
│   │   ├── DefenderHistory.csv
│   │   ├── DefenderHistory-logs.txt
│   │   ├── DefenderLogs.csv
│   │   ├── DefenderLogs-logs.txt
│   │   ├── DefenderQuarantine.csv
│   │   ├── DefenderQuarantine-logs.txt
│   │   └── DefenderQuarantined/  # only with -x
│   ├── ShellHistory/
│   │   ├── PowerShellHistory.csv
│   │   ├── PowerShellHistory-logs.txt
│   │   ├── PowerShellTranscripts.csv
│   │   ├── PowerShellTranscripts-logs.txt
│   │   ├── ShellHistory.csv
│   │   └── ShellHistory-logs.txt
│   └── SystemInformation/
│       ├── EventTranscript.csv
│       ├── EventTranscript-logs.txt
│       ├── GroupPolicy.csv
│       ├── GroupPolicy-logs.txt
│       ├── Registry-AuditPolicy.csv
│       ├── Registry-AuditPolicy-logs.txt
│       ├── Registry-GroupPolicy.csv
│       ├── Registry-GroupPolicy-logs.txt
│       ├── Registry-SystemInfo.csv
│       ├── Registry-SystemInfo-logs.txt
│       ├── SRUM-IdentityMap.csv
│       ├── SRUM-VfuProvider.csv
│       └── SRUM-logs.txt
└── HOST2/
    └── …
```

| အမျိုးအစား | Artifact များ |
|---|---|
| `Accounts` | SAM စက်တွင်း account များ၊ LSA secret များ၏ အမည်များနှင့် အချိန်များ၊ DPAPI master key များ၊ credential များ၊ vault များ၊ Wi-Fi profile များနှင့် ဘရောက်ဇာ key များ၊ AD CS certificate request များ |
| `Applications` | Application မှတ်တမ်း (third-party tool များ၏ ခြေရာများ) |
| `Applications` | ထည့်သွင်းထားသော ပရိုဂရမ်များ |
| `BrowserActivity` | ဝဘ် ဘရောက်ဇာ history၊ download များ၊ cookie များနှင့် form history၊ ပြန်လည်ရယူထားသော ဖျက်ထားသည့် entry များ အပါအဝင်။ Internet Explorer နှင့် legacy Edge ၏ WebCache |
| `Communication` | Outlook PST၊ OST၊ MSG နှင့် OFT ဖိုင်များ: ဖိုင်တွဲများ၊ item များ၊ လက်ခံသူများ၊ ပူးတွဲဖိုင်များ၊ contact များ၊ ပြက္ခဒိန် item များနှင့် task များ။ Windows အသိပေးချက်များ (`wpndatabase.db`) |
| `ExternalDevices` | USB device များနှင့် volume များ |
| `FileAndFolderOpening` | Jump Lists၊ LNK shortcut များ၊ Microsoft Office၊ MRU စာရင်းများ၊ Notepad tab များ၊ Open နှင့် Save As dialog များ၊ RecentDocs၊ ShellBags |
| `FileExistence` | Amcache, Recycle Bin, ShimCache, thumbnail cache များ, Windows Search အညွှန်း |
| `FileSystem` | `$Boot`, `$I30`, `$LogFile`, `$MFT`, `$Secure:$SDS`, USN Journal |
| `NetworkActivity` | BITS job များ (တန်းစီထားသော download နှင့် upload များ)။ CryptoAPI ၏ URL cache (`certutil -urlcache` download များ၊ CRL များနှင့် OCSP response များ)။ Windows Firewall log များ (ခွင့်ပြုခဲ့သော connection များနှင့် drop လုပ်ခဲ့သော packet များ)။ IIS တောင်းဆိုချက်များနှင့် `--sigma` ဖြင့် ၎င်းတို့၏ Sigma သတိပေးချက်များ။ ကွန်ရက် profile များ၊ interface များ၊ share များ၊ port proxy များနှင့် route များ၊ SRUM ချိတ်ဆက်မှုများ၊ traffic နှင့် push notification များ။ Apache၊ Nginx နှင့် Tomcat access log များနှင့် ၎င်းတို့၏ Sigma alert များ |
| `LateralMovement` | အသုံးပြုသူများ၏ အပြင်ဘက်သို့ Remote Desktop၊ PuTTY နှင့် WinSCP ချိတ်ဆက်မှုများ၊ map လုပ်ထားသော drive များနှင့် share များ။ AnyDesk၊ TeamViewer၊ Splashtop၊ RustDesk၊ Atera နှင့် ScreenConnect log များ။ RDP bitmap cache များ (အဝေးရှိ မျက်နှာပြင်များ၏ tile များ)။ အသုံးပြုသူ ဝင်ရောက်မှု မှတ်တမ်း (server တစ်ခု၏ role များကို အသုံးပြုသော client များ)။ domain controller ၏ `ntds.dit` နှင့် SYSVOL မှ Group Policy။ `ntds.dit` မှ Active Directory account များ၊ ကွန်ပျူတာများနှင့် group များ |
| `Persistence` | Persistence Hunter ၏ တွေ့ရှိချက်များ၊ boot ပြင်ဆင်မှု (BCD)၊ registry autostart များ၊ service များ၊ TaskCache၊ scheduled task ဖိုင်များ (`Windows\System32\Tasks` နှင့် `Windows\Tasks\*.job`), WMI သိုလှောင်ရုံ |
| `ProcessExecution` | Application compatibility၊ BAM နှင့် DAM၊ Capability Access Manager (camera၊ microphone နှင့် တည်နေရာ အသုံးပြုမှုများ)၊ .NET CLR အသုံးပြုမှု မှတ်တမ်းများ၊ FeatureUsage နှင့် pin များ၊ MuiCache၊ Prefetch၊ Prefetch timeline၊ SRUM application/CPU လှုပ်ရှားမှု၊ UserAssist၊ Windows အချိန်လိုင်း (`ActivitiesCache.db`) |
| `Registry` | ပြန်လည်ရယူထားသော record များ အပါအဝင် ယေဘုယျ hive key များနှင့် value များ |
| `SecurityProducts` | Defender detection history၊ Defender quarantine metadata နှင့် ရွေးချယ်နိုင်သော ထုတ်ယူထားသည့် အကြောင်းအရာ၊ လုံခြုံရေးဆက်တင်များ (Defender၊ UAC၊ credential ကာကွယ်မှု၊ RDP၊ firewall၊ logging) |
| `ShellHistory` | PowerShell PSReadLine command မှတ်တမ်း။ ဖိုင်ပြင်ဆင်ချိန်သည် metadata သာဖြစ်ပြီး command လုပ်ဆောင်ချိန်များ မပါဝင်ပါ။ Unix shell များ (Git Bash နှင့် WSL) နှင့် Python၊ Node.js prompt များ၏ မှတ်တမ်းများ |
| `SystemInformation` | အမည်များ၊ Windows ဗားရှင်း၊ time zone၊ နောက်ဆုံး shutdown၊ profile များ၊ SID များနှင့် audit policy၊ diagnostic ဒေတာ (`EventTranscript.db`)၊ SRUM စွမ်းအင်/capacity၊ identity map များနှင့် မသိသော provider များ |

အမျိုးအစားများသည် စုံစမ်းစစ်ဆေးမှုများကို စီစဉ်ရာတွင် ကူညီသော်လည်း သီးခြားလှုပ်ရှားမှုတစ်ခု၏ သက်သေ မဟုတ်ပါ။ ဥပမာ
Amcache နှင့် ShimCache entry များ တစ်ခုတည်းဖြင့် execution ကို အတည်မပြုနိုင်ပါ။ SRUM သည် resource အသုံးပြုမှုကို
မှတ်တမ်းတင်ပါသည်။ ပရိုဂရမ်တစ်ခု လည်ပတ်ခဲ့ကြောင်း ကောက်ချက်မချမီ artifact လမ်းညွှန်ကို ကိုးကားပါ။

CSV၊ JSON နှင့် JSONL တို့သည် တူညီသော အမျိုးအစားများကို အသုံးပြုပါသည်။ Parser job တစ်ခုလျှင် `<artifact>-logs.txt` ဖိုင်တစ်ခုတွင်
၎င်း၏ တိကျသော command နှင့် message များ ပါဝင်ပါသည်။ ဥပမာ `HOST1/FileSystem/MFT-logs.txt` နှင့်
`HOST1/ProcessExecution/Prefetch-logs.txt` ဖြစ်ပါသည်။ JSON နှင့် JSONL သည် တူညီသော log ဖိုင်အမည်များကို အသုံးပြုပါသည်။
Amcache နှင့် Jump Lists တို့တွင် ၎င်းတို့၏ prefix ပါသော table များဘေး၌ မျှဝေထားသော log တစ်ခုစီ ရှိပါသည်။ SRUM provider table များကို
`NetworkActivity`၊ `ProcessExecution` နှင့် `SystemInformation` တွင် တိုက်ရိုက် ထားပြီး မျှဝေထားသော
`SystemInformation/SRUM-logs.txt` ဖိုင် ရှိပါသည်။ `logs/` subdirectory များကို မဖန်တီးပါ။

မူလ CSV ဖိုင်အမည်များမှာ `Registry-SAM.csv`, `LNK.csv`, `RecycleBin.csv`, `RdpCache.csv`, `Registry-RecentDocs.csv`, `Registry-ShimCache.csv`, `LogFile.csv`,
`I30.csv`, `MFT.csv`, `UsnJournal.csv`, `Boot.csv`, `SecureSDS.csv`, `Registry-Networks.csv`, `Registry-Persistence.csv`, `Registry-Services.csv`, `Registry-TaskCache.csv`, `Registry-BCD.csv`,
`PersistenceHunter.csv`,
`PCA.csv`,
`CLRUsageLogs.csv`,
`BitsJobs.csv`,
`CryptnetUrlCache.csv`,
`FirewallLogs.csv`,
`NotepadTabs.csv`,
`WebAccessLogs-Requests.csv`, `WebAccessLogs-SigmaAlerts.csv`,
`NTDS.csv`,
`PowerShellHistory.csv`, `PowerShellTranscripts.csv`,
`ShellHistory.csv`,
`ScheduledTasks.csv`, `WMIRepository.csv`,
`Registry-LsaSecrets.csv`,
`DPAPI.csv`,
`GroupPolicy.csv`, `Registry-GroupPolicy.csv`,
`PrefetchTimeline.csv`, `Prefetch.csv`, `Registry-UserAssist.csv`, `Registry-AppCompat.csv`, `Registry-Office.csv`, `Registry-FeatureUsage.csv`, `Registry-AppHistory.csv`, `Registry-MRU.csv`, `Registry-SystemInfo.csv`, `Registry-RemoteAccess.csv`, `RemoteAccessLogs.csv`, `Registry-OpenSaveMRU.csv`, `Registry-InstalledPrograms.csv`, `Registry-BAM.csv`, `Registry-MuiCache.csv`, `Registry-ShellBags.csv`, `Registry-USB.csv`, `Registry-SecuritySettings.csv`, `Registry-AuditPolicy.csv`, `Registry-Dump.csv`,
`DefenderHistory.csv`၊ `DefenderLogs.csv`၊ `DefenderQuarantine.csv`၊ `Thumbcache.csv`၊ `WindowsSearch.csv`၊ `ActivitiesCache.csv`၊ `Notifications.csv`၊ `CapabilityAccess.csv` နှင့် `EventTranscript.csv` တို့ ဖြစ်ပါသည်။ Registry မှ ဆင်းသက်လာသော table များသည်
`Registry-ShimCache.csv`၊ `Registry-UserAssist.csv`၊ `Registry-BAM.csv` နှင့် `Registry-SystemInfo.csv` အပါအဝင် `Registry-` prefix ကို အသုံးပြုပါသည်။
ယေဘုယျ hive key များနှင့် value များသည် `Registry-Dump.csv` တွင် ရှိပါသည်။ Amcache table များမှာ
`FileExistence/Registry-Amcache-Devices.csv`၊ `Registry-Amcache-Files.csv`
နှင့် `Registry-Amcache-Summary.csv` ဖြစ်ပါသည်။ Jump Lists သည်
`FileAndFolderOpening/JumpLists-AutomaticDestinations.csv` နှင့်
`JumpLists-CustomDestinations.csv` ကို အသုံးပြုပါသည်။ Amcache သို့မဟုတ် Jump Lists subdirectory များ မရှိပါ။
SRUM table များသည် ၎င်းတို့၏ အမျိုးအစားအောက်တွင် တိုက်ရိုက် `SRUM-` ဖိုင်အမည်များကို အသုံးပြုပါသည်၊ ဥပမာ
`NetworkActivity/SRUM-NetworkConnections.csv`။
IIS တောင်းဆိုချက်များကို `NetworkActivity/IIS-Requests.csv` တွင် `IIS-logs.txt` နှင့်အတူ ထားပါသည်။ `--sigma` သို့မဟုတ်
`--sigma-rules` ကို သုံးပါက rule များနှင့် ကိုက်ညီမှုများကို `IIS-SigmaAlerts.csv` တွင် ထားပါသည်။
[IIS W3C နှင့် HTTPERR လော့ဂ်များ](execution.md#parse-file-iis) ကို ကြည့်ပါ။
အသုံးပြုသူ ဝင်ရောက်မှု မှတ်တမ်း table များသည် `LateralMovement` တွင် table တစ်ခုလျှင် ဖိုင်တစ်ခုစီ ရှိပါသည်၊ ဥပမာ
`UAL-Clients.csv` နှင့် `UAL-SystemIdentity.csv` တို့ကို `UAL-logs.txt` နှင့်အတူ ထားပါသည်။
[အသုံးပြုသူ ဝင်ရောက်မှု မှတ်တမ်း (UAL)](../artifacts/ual.md#automatic-parsing) ကို ကြည့်ပါ။
Group Policy table များသည် `LateralMovement` တွင် table တစ်ခုလျှင် ဖိုင်တစ်ခုစီ ရှိပါသည်၊ ဥပမာ
`GPO-GPOs.csv` နှင့် `GPO-Affected.csv` တို့ကို `GPO-logs.txt` နှင့်အတူ ထားပါသည်။
[Group Policy ခွဲခြမ်းစိတ်ဖြာခြင်း](gpo-analysis.md#in-auto-parse-and-super-timeline) ကို ကြည့်ပါ။
Active Directory account များသည် Group Policy table များဘေးရှိ `LateralMovement/NTDS.csv` တွင် ရှိပြီး
`NTDS-logs.txt` နှင့်အတူ ထားပါသည်။ [Active Directory အကောင့်များ](../artifacts/ntds.md#automatic-parsing) ကို ကြည့်ပါ။
DPAPI record များသည် `Accounts/DPAPI.csv` တွင် `DPAPI-logs.txt` နှင့်အတူ ရှိပါသည်။ ၎င်းတို့တွင် metadata နှင့် ကွန်ပျူတာ၏ ကိုယ်ပိုင် `DPAPI_SYSTEM` က ဖွင့်ပေးသည့်အရာများကို secret ၏ အရှည်များဖြင့်သာ ထားပါသည်။ [DPAPI credential များနှင့် key များ](../artifacts/dpapi.md#automatic-parsing) ကို ကြည့်ပါ။
RDP bitmap cache record များသည် `LateralMovement/RdpCache.csv` တွင် ရှိပြီး cache ဖိုင်တစ်ခုစီ၏ collage သည်
`LateralMovement/RdpCache/<user>/<cache file>/` တွင် ရှိပါသည်။ `--extract-rdp-tiles` ကို ပေးထားလျှင် tile
တိုင်းကိုလည်း ၎င်း၏ဘေးတွင် ထားပါသည်။ [RDP ဘစ်မက် ကက်ရှ်](../artifacts/rdp-cache.md#automatic-parsing) ကို ကြည့်ပါ။
ဝဘ် ဘရောက်ဇာ table များသည် `BrowserActivity` တွင် ရှိပါသည်: `Browser-History.csv`၊ `Browser-Downloads.csv`၊
`Browser-Cookies.csv` နှင့် `Browser-FormHistory.csv` တို့ကို `Browser-logs.txt` နှင့်အတူ ထားပါသည်။
[ဝဘ် ဘရောက်ဇာများ](../artifacts/browser.md#automatic-parsing) ကို ကြည့်ပါ။
Internet Explorer နှင့် legacy Edge ၏ WebCache table များလည်း ထိုနေရာတွင် ရှိပါသည်: `WebCache-History.csv`၊ `WebCache-Downloads.csv`၊
`WebCache-Cookies.csv`၊ `WebCache-Entries.csv` နှင့် `WebCache-Containers.csv` တို့ကို `WebCache-logs.txt` နှင့်အတူ ထားပါသည်။
[Internet Explorer နှင့် legacy Edge](../artifacts/webcache.md#automatic-parsing) ကို ကြည့်ပါ။
Outlook table များသည် `Communication` တွင် ရှိပါသည်: `Outlook-Files.csv`၊ `Outlook-Folders.csv`၊
`Outlook-Items.csv`၊ `Outlook-Recipients.csv`၊ `Outlook-Attachments.csv`၊ `Outlook-Contacts.csv`၊
`Outlook-Calendar.csv` နှင့် `Outlook-Tasks.csv` တို့ကို `Outlook-logs.txt` နှင့်အတူ ထားပါသည်။
[Outlook](../artifacts/outlook.md#automatic-parsing) ကို ကြည့်ပါ။ Windows အသိပေးချက်များသည်
`Communication/Notifications.csv` တွင် `Notifications-logs.txt` နှင့်အတူ ရှိပါသည်။
[Windows အသိပေးချက်များ](../artifacts/notifications.md#timeline-behavior) ကို ကြည့်ပါ။
[SRUM နေရာချထားမှု table အပြည့်အစုံ](../artifacts/srum.md#categorized-auto-parse-output) ကို ကြည့်ပါ။

Log များသည် `Registry-SAM-logs.txt`၊ `PrefetchTimeline-logs.txt`
နှင့် `Registry-UserAssist-logs.txt` ကဲ့သို့ စာလုံးကြီးဖြင့် စသော artifact အမည်နှင့် ကိုက်ညီပါသည်။ JSON/JSONL ဖိုင်များသည် တူညီသော stem များကို
အသုံးပြုပါသည်၊ ဥပမာ `MFT.jsonl`။ Query များအတွက် record ၏ `Artifact` identifier သည် `mft` ဖြစ်ပါသည်။ Table အများအပြားပါသော output များတွင်
၎င်းတို့၏ table များဘေး၌ `Registry-Amcache-logs.txt` သို့မဟုတ် `JumpLists-logs.txt` ရှိပါသည်။ မျှဝေထားသော SRUM log သည်
`SystemInformation` တွင် ရှိပါသည်။


`manifest.json` သည် မူလ ရှာဖွေတွေ့ရှိထားသော `Hostname`၊ တစ်မူထူးခြားသော output/record `Comp`
identity၊ hostname ၏ ဇစ်မြစ်၊ အထောက်အထား path များ၊ artifact `Category`၊ command line များ၊ ကြာချိန်၊ exit
code၊ ရလဒ် path၊ log path၊ တောင်းဆိုထားသော JSONL timeline နှင့် export error မည်သည်မဆို၊ Defender ထုတ်ယူမှုကို တောင်းဆိုခဲ့/မတောင်းဆိုခဲ့
နှင့် task တစ်ခုစီ
အောင်မြင်ခဲ့သည်၊ ရလဒ်တစ်စိတ်တစ်ပိုင်း ရရှိခဲ့သည်၊ ကျော်ခဲ့သည် သို့မဟုတ် မအောင်မြင်ခဲ့သည်ကို မှတ်တမ်းတင်ပါသည်။ Dirty ESE database များကို ဖတ်ခဲ့သော task သည်
၎င်းတို့ကို `EseLogReplay` တွင် replay လုပ်ခဲ့သော transaction log များ သို့မဟုတ် replay မလုပ်ခဲ့ရသည့် အကြောင်းရင်းနှင့်အတူ
စာရင်းပြုစုပါသည်။

Auto-parse သည် absolute path ကို မရေးသားသောကြောင့် အထောက်အထား၊ ရလဒ်များ သို့မဟုတ် Juntei တို့သည် ခွဲခြမ်းစိတ်ဖြာရေး စနစ်ပေါ်တွင်
မည်သည့်နေရာ၌ ရှိသည်ကို မပြသဘဲ ရလဒ်များကို မျှဝေနိုင်ပါသည်။

- အထောက်အထား path များသည် အထောက်အထား ဖိုင်တွဲမှ relative path များ ဖြစ်ပါသည်။ Terminal သည် ကွန်ပျူတာတစ်ခုစီကို
  အထောက်အထားအတွင်းရှိ ၎င်း၏ ဖိုင်တွဲနှင့်အတူ ဖော်ပြပြီး (`HOST1: ./HOST1_F`) parser များသည် အထောက်အထား ဖိုင်တွဲတွင် လည်ပတ်ကာ
  ထိုကဲ့သို့ path များကို ရရှိပါသည်။ ရလဒ်များ၏ ရင်းမြစ် path column များ (`SourceFile`, `SourcePath`, …)၊ log များ
  နှင့် manifest များ၏ `EvidenceRoot` နှင့် `WindowsDirectories` သည် ဖိုင်တစ်ခုစီ အထောက်အထားအတွင်း မည်သည့်နေရာတွင်
  ရှိသည်ကို ပြသပါသည် (`./HOST1_F/C/Windows/Prefetch/CMD.EXE-6D6290C5.pf`)။
- Manifest များနှင့် log များ၏ ရလဒ် path များ (`Output`, `OutputFiles`, `Log`, `JSON-Timeline`၊ `Command` ရှိ
  output path များ) နှင့် Defender ၏ `ExtractedFile` တို့သည် output ဖိုင်တွဲမှ relative path များ ဖြစ်ပါသည်
  (`./HOST1/ProcessExecution/Prefetch.csv`၊ ၎င်းဘေးရှိ timeline အတွက် `../siem.jsonl`)။ `Command`
  သည် ပရိုဂရမ်အမည် (`juntei`) ဖြင့် စတင်ပါသည်။ ၎င်း၏ အထောက်အထား path များသည် အထောက်အထား ဖိုင်တွဲမှ relative ဖြစ်ပြီး
  output path များသည် output ဖိုင်တွဲမှ relative ဖြစ်ပါသည်။
- `EvidenceDirectory` နှင့် `OutputDirectory` တို့သည် ဖိုင်တွဲနှစ်ခု၏ အမည်များ ဖြစ်ပါသည်။ `ManifestVersion` 2
  သည် output ဖိုင်တွဲမှ ရလဒ် path များကို မှတ်တမ်းတင်သော manifest များကို အမှတ်အသားပြုပါသည်။ ယခင် manifest များတွင်
  `ManifestVersion` မရှိဘဲ ၎င်းတို့ကို `-o` သို့ ပေးထားသည့်အတိုင်း မှတ်တမ်းတင်ပါသည်။ `-C` rerun သည် နှစ်မျိုးလုံးကို ဖတ်ပါသည်။
- Terminal သည် output သို့မဟုတ် timeline path ကို relative ဖြစ်လျှင် ပေးထားသည့်အတိုင်း ပြသပြီး absolute ဖြစ်လျှင်
  လက်ရှိ ဖိုင်တွဲမှ ပြသပါသည် (`../results/`)။

Parallel process အရေအတွက်ပြီးနောက် terminal သည် တွေ့ရှိသော Windows စနစ်များ၏ ဖိုင်များ၏ စုစုပေါင်း size ကို
ပြသပါသည် (`Total filesize: 26.1 MiB`)။

Progress message သည် လက်ရှိ ကွန်ပျူတာနှင့် artifact ကို ခန့်မှန်း input size နှင့်အတူ ပြသပါသည်၊ ဥပမာ
`HOST1 / prefetch (~2.0 MiB)`။ ဖိုင်အုပ်စုတစ်ခုသည် ၎င်းတို့၏ ပေါင်းစပ် size ကို အသုံးပြုပါသည်။ MFT၊ LogFile သို့မဟုတ်
USN Journal task တစ်ခုစီသည် ၎င်း၏ တစ်ခုချင်း input size ကို ပြသပါသည်။ ခန့်မှန်းချက်များသည် အကူအညီ transaction log များနှင့်
ဖြည့်စွက်ဖိုင်များကို မပါဝင်ဘဲ parse လုပ်ထားသော output ၏ size ကို ကြိုမခန့်မှန်းပါ။

`manifest.csv` သည် တူညီသော task index ကို spreadsheet နှင့် အဆင်ပြေသော table အဖြစ် parser task တစ်ခုလျှင်
row တစ်ခုဖြင့် ပေးပါသည်။ ၎င်းတွင် `Comp`၊ မူလ `Hostname`၊ `FQDN`၊ `HostnameSource`၊ `EvidenceRoot`၊
`Artifact`, `Category`, `OutputType`, `Purpose`, `Status`, `DurationMs`, `ExitCode`, `Output`, `OutputFiles`, `Log`,
`Error` နှင့် `Command` ပါဝင်ပါသည်။ `Purpose` သည် အမျိုးအစားခွဲထားသော ရလဒ်များအတွက် `artifact` သို့မဟုတ် CSV နှင့်အတူ
အသုံးပြုသော ထပ်ဆောင်း native JSONL pass အတွက် `json_timeline` ဖြစ်ပါသည်။ `OutputType` သည် တကယ့် parser output ပုံစံ ဖြစ်ပါသည်။
`Command` သည် executable နှင့် ၎င်း၏ argument များ၏ JSON array ဖြစ်ပြီး space များနှင့် quoting ကို ထိန်းသိမ်းပါသည်။
SRUM အတွက် `Output` သည် ကွန်ပျူတာ ဖိုင်တွဲ ဖြစ်ပြီး `OutputFiles` သည် ၎င်း၏ တိကျသော provider output path များ၏
JSON array ဖြစ်ကာ `Category` သည် မျှဝေထားသော log တည်နေရာ (`SystemInformation`) ကို ဖော်ပြပါသည်။
ဖိုင်များကို တစ်ခုချင်းစီ အမျိုးအစားခွဲထားပြီး `OutputFiles` သည် JSON manifest တွင်လည်း ပါဝင်ပါသည်။

ပြန်လည်စစ်ဆေးရန် လိုအပ်သော task များကို ရှာရန် `Status` ကို `skipped` သို့မဟုတ် `failed` ဖြင့် စစ်ထုတ်ပါ။ ကျော်ခဲ့သော task ၏ `Error`
သည် ဗလာ ဖြစ်နိုင်ပြီး ရှင်းလင်းချက်ကို ၎င်း၏ `Log` ဖိုင်တွင် တွေ့နိုင်ပါသည်။

`partial` ဟု ဖော်ပြထားသော WMI လုပ်ငန်းများကိုလည်း စစ်ဆေးပါ။ အချက်အလက် အပြည့်အစုံ မဖတ်နိုင်လျှင် သို့မဟုတ် အဟောင်းမျိုးဆက်ကို သုံးရလျှင် `auto-parse` သည် ဖတ်နိုင်သည့်အတန်းများကို သိမ်းပြီး တောင်းဆိုပါက ပေါင်းစည်းထားသော JSONL ဖိုင်တွင်ပါ ထည့်ကာ ကုဒ် 1 ဖြင့် အဆုံးသတ်သည်။ မျိုးဆက်တူ အခြားမိတ္တူမှ အပြည့်အဝ ပြန်ရလျှင် သတိပေးချက်သာ ထုတ်သည်။

Terminal အနှစ်ချုပ်တွင် manifest နှစ်ခုလုံး၊ parser log များနှင့် ထုတ်ယူထားသော ဖိုင်များ အပါအဝင် output ဖိုင်တွဲအောက်တွင်
လက်ရှိရှိသော ပုံမှန်ဖိုင်များ၏ စုစုပေါင်း အရေအတွက်နှင့် size ပါဝင်ပါသည်။ Symbolic link များကို မလိုက်ပါ။ Size များကို
`Total filesize` နှင့် တူညီသော formatter ဖြင့် `KiB`၊ `MiB` နှင့် `GiB` ကဲ့သို့ ယူနစ်များဖြင့် အလိုအလျောက် ချိန်ညှိပါသည်။

```text
Results saved: output/ ( 125 files / 40.5 MiB )
```

ရင်းမြစ် database အများအပြားကို စုဆောင်းထားသည့်အခါ Amcache နှင့် SRUM table များသည် `-Source1`၊ `-Source2` စသည်တို့ကို
အသုံးပြုပါသည်။ မျှဝေထားသော parser log သည် မူလမှ နောက်ဆုံး path များကို မှတ်တမ်းတင်ပြီး JSON/JSONL
record များသည် ရင်းမြစ် provenance ကို ထိန်းထားပါသည်။ CSV Amcache/Jump Lists task များသည် ၎င်းတို့၏ တိကျသော table path များကို
manifest `OutputFiles` တွင် ဖော်ပြပြီး ၎င်းတို့၏ `Output` သည် စုံစမ်းစစ်ဆေးရေး အမျိုးအစား ဖိုင်တွဲ ဖြစ်ပါသည်။ JSON နှင့် JSONL
Amcache နှင့် Jump Lists export များသည် `Registry-Amcache.json[l]` နှင့်
`JumpLists.json[l]` အမည်ရှိ ဖိုင်တစ်ခုတည်းများ ဖြစ်ပြီးသား ဖြစ်ပါသည်။ ပေါင်းစပ်ထားသော `-j` timeline သည် တူညီသော record အကြောင်းအရာများနှင့် `Artifact` တန်ဖိုးများကို ထိန်းထားပါသည်။
`--clobber` သည် ယခင် အမည်များ အပါအဝင် မှတ်တမ်းတင်ထားသော output များကို ရှင်းလင်းရန် ယခင် manifest ကို အသုံးပြုပြီး
မသက်ဆိုင်သော အမျိုးအစား ဖိုင်များကို ထိန်းသိမ်းပါသည်။ ပုံမှန် volume တစ်ခုတည်း collection သည် `$MFT` နှင့် USN Journal record များကို
`FileSystem/MFT.csv` နှင့် `FileSystem/UsnJournal.csv` သို့ တိုက်ရိုက် ရေးသားပါသည်။ ထပ်ဆောင်း စုဆောင်းထားသော volume များသည်
`FileSystem/MFT-2.csv` နှင့် `FileSystem/MFT-2-logs.txt` ကဲ့သို့ နံပါတ်တပ်ထားသော ညီအစ်ကို ဖိုင်များကို အသုံးပြုပါသည်။

## Kumade ၏ Shadow Copy များ { #kumade-shadow-copies }

Kumade မှ ထုတ်ယူထားသော ဖိုင်တွဲတစ်ခုလုံးကို `-d` ဖြင့် သတ်မှတ်ပါ။ `Plan.json` သို့မဟုတ်
`Manifest.jsonl` ကို volume ဖိုင်တွဲများနှင့်အတူ ထားပါ။ Snapshot ပြုလုပ်ရန် သို့မဟုတ် mount လုပ်ရန်
မလိုပါ။ `C/VSS1_…` ပုံစံဟောင်းတွင် လက်ရှိဖိုင်များကို သီးခြားကူးယူရန် ရလဒ်ဖိုင်တွဲ၌ ယာယီနေရာ
လိုအပ်သည်။

ရင်းမြစ်တစ်ခုစီတွင် ကိုယ်ပိုင်စာရင်းရှိသည်။ `SourceVolume` နှင့် `KumadeSourceID` က volume နှင့်
ရင်းမြစ်ဖိုင်တွဲကို ဖော်ပြသည်။ `SourceKind` က တိုက်ရိုက်စုဆောင်းမှု (`Live`)၊ စုဆောင်းချိန်တွင်
ပြုလုပ်သော snapshot (`CollectorSnapshot`) နှင့် ယခင် snapshot (`Historical`) တို့ကို ခွဲခြားသည်။ ID
နှင့် ဖန်တီးချိန်ကို သိရှိပါက `ShadowCopyID` နှင့် `ShadowCopyCreatedUTC` တွင် ဖော်ပြသည်။

ယခင်ရင်းမြစ်ဖိုင်တွဲရှိ `SystemInformation/ShadowCopyFindings.csv` ကို ဖွင့်ပြီး
မိတ္တူဟောင်းတွင်သာရှိသော EVTX မှတ်တမ်းများ၊ registry key များနှင့် ပျောက်ဆုံးသွားသော သို့မဟုတ်
ပြောင်းလဲသွားသော တန်ဖိုးများကို ကြည့်ပါ။ `ComparisonUnavailable` သည် နှိုင်းယှဉ်၍မရသည့် အပိုင်းကို
ပြသည်။ သိမ်းဆည်းကာလ၊ မှတ်တမ်းအလှည့်ကျပြောင်းခြင်းနှင့် စုဆောင်းမှုအတိုင်းအတာကြောင့်လည်း
ကွာခြားနိုင်သည်။ ဖြစ်ရပ်အချိန် သို့မဟုတ် key ကို နောက်ဆုံးရေးချိန်ဖြင့် အချက်အလက် ပျောက်ဆုံးချိန်ကို
အတည်မပြုနိုင်ပါ။

## JSON နှင့် SIEM ထည့်သွင်းခြင်း { #json-and-siem-ingestion }

JSON သို့မဟုတ် JSONL record တိုင်းသည် top-level field နှစ်ခုကို ရရှိပါသည်။

- `Comp`: ရင်းမြစ်စနစ်။
- `Artifact`: record ကို ထုတ်ပေးခဲ့သော Juntei parser၊ ဥပမာ `mft` သို့မဟုတ် `prefetch-timeline`။

`-j, --json-timeline <FILE>` သည် တစ်ခုချင်း ရလဒ်ပုံစံ မည်သို့ပင်ဖြစ်စေ ထပ်ဆောင်း JSONL ဖိုင်တစ်ခုကို ဖန်တီးပါသည်။
အမျိုးအစားခွဲထားသော output အားလုံးနှင့် ၎င်းတို့၏ log များကို ထိန်းထားပါသည်။

```bash
# Default CSV tables plus a SIEM timeline
juntei auto-parse -d evidence -o parsed -j parsed/timeline.jsonl

# Pretty JSON results plus a SIEM timeline
juntei auto-parse -d evidence -o parsed-json -t json -j parsed-json/timeline.jsonl

# Individual JSONL results plus a consolidated JSONL timeline
juntei auto-parse -d evidence -o parsed-jsonl -t jsonl -j parsed-jsonl/timeline.jsonl
```

ဖိုင်အမည်ကို ပေးထားသည့်အတိုင်း အသုံးပြုပါသည်။ Relative path များသည် လက်ရှိ working directory မှ relative ဖြစ်ပါသည်။
၎င်းသည် output root၊ အခြား reserve မလုပ်ထားသော output subdirectory သို့မဟုတ် output ဖိုင်တွဲ၏ အပြင်ဘက်တွင် ရှိနိုင်ပါသည်။
အထောက်အထား၊ manifest များ၊ ကွန်ပျူတာတစ်ခုချင်းစီ၏ ရလဒ်/log များနှင့် ယာယီ parser ဖိုင်တွဲများကို ဦးတည်ရာအဖြစ် အသုံးမပြုနိုင်ပါ။
ရှိပြီးသား ဖိုင်တစ်ခုအတွက် `-C` လိုအပ်ပါသည်။ မအောင်မြင်သော export သည် ၎င်းကို မထိခိုက်ဘဲ ထားပါသည်။

**CSV mode** တွင် Juntei သည် SIEM ဖိုင်က CSV table များ ချန်လှပ်နိုင်သော ဂဏန်းနှင့် boolean type များ၊ nested ဒေတာ၊ raw
field များနှင့် metadata ကို ထိန်းသိမ်းနိုင်ရန် ထပ်ဆောင်း native JSONL pass တစ်ခုကို လုပ်ဆောင်ပါသည်။ ထပ်ဆောင်း job များသည်
တူညီသော `-T` concurrency ကန့်သတ်ချက်ကို မျှဝေပြီး quarantine အကြောင်းအရာများကို ထပ်မံ မထုတ်ယူဘဲ သီးခြား
`*-json-timeline-logs.txt` sidecar log များ ရှိပါသည်။ Manifest နှစ်ခုလုံးသည် ၎င်းတို့၏ ရည်ရွယ်ချက်နှင့် output ပုံစံကို
ခွဲခြားပါသည်။ ယာယီ JSONL ဖိုင်များကို အောင်မြင်သော run ပြီးနောက် ဖယ်ရှားပြီး parser သို့မဟုတ် export မအောင်မြင်လျှင်
ထိန်းထားပါသည်။ ထပ်ဆောင်း လုပ်ဆောင်ချိန်နှင့် ယာယီ disk နေရာအတွက် စီစဉ်ထားပါ။

**JSON mode** တွင် Juntei သည် အထောက်အထားကို ပြန်လည် parse မလုပ်ဘဲ ရှိပြီးသား ရလဒ်များကို compact JSONL အဖြစ် stream လုပ်ပါသည်။
Amcache အစီရင်ခံစာများကို native JSONL ကဲ့သို့ တူညီသော တစ်ခုချင်း summary၊ file နှင့် device record များအဖြစ်
ချဲ့ထွင်ပါသည်။ **JSONL mode** တွင် ရှိပြီးသား annotate လုပ်ထားသော record များကို တိုက်ရိုက် ပေါင်းစပ်ပါသည်။
Mode အားလုံးသည် တူညီသော SIEM record ဖွဲ့စည်းပုံကို အသုံးပြုပါသည်။ Dataset သည် native timestamp များနှင့် artifact
field များကို ထိန်းထားပြီး ဘုံ event timestamp တစ်ခုကို တီထွင်ခြင်း သို့မဟုတ် မတူညီသော artifact များကို တစ်ကမ္ဘာလုံးဆိုင်ရာ စီခြင်း မပြုလုပ်ပါ။

ယခင်အစီရင်ခံစာတွင် `Findings` ဇယား ပါရှိမှသာ ထိန်းသိမ်းထားပြီး parser အသစ်၏ output တွင် ၎င်းကို မဖန်တီးပါ။

```bash
jq -c 'select(.Comp == "HOST1" and .Artifact == "prefetch")' parsed/timeline.jsonl
jq -r 'select(.Artifact == "mft") | .FullPath? // empty' parsed/timeline.jsonl
```

`manifest.json` သည် တောင်းဆိုထားသော `JSON-Timeline` path နှင့် `JSON-TimelineError` မည်သည်မဆိုကို မှတ်တမ်းတင်ပါသည်။ ၎င်း၏ task
record များနှင့် `manifest.csv` တို့သည် ထိန်းထားသော artifact output များကို ညွှန်ပြဆဲ ဖြစ်ပါသည်။ အောင်မြင်သော CSV timeline-only
job များသည် ဖျက်ထားသော ယာယီဖိုင်များအစား နောက်ဆုံး JSONL ဖိုင်ကို ကိုးကားပါသည်။ မည်သည့် parser မဆို မအောင်မြင်လျှင်
run သည် မအောင်မြင်စွာ ထွက်ပြီး timeline တွင် အောင်မြင်သော ရလဒ်များသာ ပါဝင်ပါသည်။ ၎င်းကို ပြည့်စုံသည်ဟု မမှတ်ယူမီ manifest များ
နှင့် အမျိုးအစား log များကို စစ်ဆေးပါ။ ဖိုင်အရေအတွက်/size အနှစ်ချုပ်သည် output ဖိုင်တွဲအတွင်းရှိ ဖိုင်များကို လွှမ်းခြုံပြီး
ပြင်ပ timeline ကို `JSONL timeline: <FILE>` အဖြစ် သီးခြား အစီရင်ခံပါသည်။

## စွမ်းဆောင်ရည် { #performance }

Parser job များသည် သီးခြား process များ ဖြစ်သောကြောင့် CPU အသုံးများသော artifact များကို တစ်ပြိုင်နက် လည်ပတ်နိုင်ပြီး
parser တစ်ခုရှိ ပျက်စီးမှုက run တစ်ခုလုံးကို မရပ်တန့်စေနိုင်ပါ။ မူလအားဖြင့် Juntei သည် logical CPU အရေအတွက်ကို အသုံးပြုပါသည်။
အထောက်အထားသည် နှေးကွေးသော disk ပေါ်တွင် ရှိသည့်အခါ သို့မဟုတ် စနစ်တွင် memory နည်းသည့်အခါ concurrency ကို ကန့်သတ်ပါ။

```bash
juntei auto-parse -d evidence -o parsed -T 4
```

## အသုံးပြုပုံ { #usage }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei auto-parse -d <EVIDENCE> -o <OUTPUT> [OPTIONS]

Web Server Sigma:
      --sigma               Scan IIS, Apache, Nginx and Tomcat requests with the bundled webserver Sigma rules
      --sigma-rules <PATH>  Also load webserver rules from a YAML file or directory (enables the scan)

Input:
  -d, --directory <EVIDENCE>       Evidence directory containing one or more collected Windows systems
      --max-depth <DEPTH>          Maximum directory depth at which to discover a Windows directory [default: 10]
      --vhdx                       Parse VHDX images natively on Linux, macOS and Windows (read-only; temporary disk space required)
      --e01                        Parse E01/Ex01 images natively (split images from their first segment; temporary disk space required)
      --temp-dir <DIR>             Directory for private image staging (default: output filesystem)
      --image-layout <LAYOUT>      Source layout for native directory indexes (auto detects Windows at the volume root) [default: auto] [possible values: auto, disk, collection]
      --map-drive <LETTER=VOLUME>  Assign a drive letter in one image, e.g. D=Volume-3 (repeatable)
      --no-log-replay              Read ESE databases without replaying transaction logs

Output:
  -o, --output <DIR>                  New directory in which to create per-computer results
  -t, --output-type <TYPE>            Output type: csv (default), json, or jsonl [default: csv]
  -j, --json-timeline <FILE>          Create a single JSONL timeline to import into a SIEM
  -Z, --timezone <OFFSET>             Display parsed timestamps using a fixed UTC offset (UTC by default) [default: +00:00]
  -C, --clobber                       Overwrite outputs in an existing directory (never deletes unrelated files)
  -x, --extract-defender-quarantined  Extract Defender-quarantined files
      --extract-rdp-tiles             Save each RDP bitmap cache tile as a BMP image too, not only the collages

Performance:
  -T, --threads <N>  Parser processes to run at once (default: logical CPU count)

Parsing:
      --code-page <NUMBER>  Windows code page for ANSI strings in LNK files, Jump Lists, ShellBags and OpenSaveMRU [default: 1252]
      --mft-slack           Recover the file names left in the slack of $MFT records

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

ဖြစ်နိုင်သည့်အခါ output ဖိုင်တွဲအသစ်ကို အသုံးပြုပါ။ `-C` သည် ဤ run အတွက် ထုတ်လုပ်ထားသော တိကျသည့် target များကိုသာ
ဖယ်ရှားခြင်း သို့မဟုတ် ထပ်ရေးခြင်း ပြုလုပ်သောကြောင့် ယခု မရှိတော့သော artifact သည် ခေတ်မမီသော ရလဒ်ကို မချန်ထားနိုင်ပါ။ ၎င်းသည်
မသက်ဆိုင်သော ဖိုင်များ သို့မဟုတ် output tree တစ်ခုလုံးကို မဖျက်ပါ။ ၎င်းသည် parse မလုပ်မီ ကွန်ပျူတာတစ်ခုစီ၏
`SecurityProducts/DefenderQuarantined/` နှင့် `LateralMovement/RdpCache/` ဖိုင်တွဲများကိုလည်းကောင်း၊ ယခင် flat
layout မှ reserve လုပ်ထားသော `defender-quarantined/` ဖိုင်တွဲကိုလည်းကောင်း run အသစ်က `-x` သို့မဟုတ်
`--extract-rdp-tiles` ကို အသုံးပြုသည်ဖြစ်စေ မပြုသည်ဖြစ်စေ ဖယ်ရှားပါသည်။

ယခင် flat layout မှ ပြောင်းသည့်အခါ output ဖိုင်တွဲအသစ်ကို အသုံးပြုပါ။ ယခင် CSV/JSON ဖိုင်များကို
အလိုအလျောက် နေရာမရွှေ့ မဖျက်ပါ။

!!! danger "ထုတ်ယူထားသော Defender အကြောင်းအရာကို malware အဖြစ် သဘောထားပါ"
    `-x, --extract-defender-quarantined` သည် quarantine လုပ်ထားသော အကြောင်းအရာကို ကွန်ပျူတာတစ်ခုစီ၏
    `SecurityProducts/DefenderQuarantined/` ဖိုင်တွဲအောက်ရှိ disk သို့ ရေးသားပါသည်။ ပြန်လည်ရယူထားသော binary stream များသည် `.quarantined` ဖြင့် အဆုံးသတ်ပြီး Juntei
    သည် execute ခွင့်ကို ဖယ်ရှားပါသည်။ Binary security descriptor တစ်ခုစီသည် ပိုင်ဆိုင်မှု၊ ခွင့်ပြုချက်များနှင့် SDDL ပါဝင်သော ဖတ်ရှုနိုင်သည့် `.security_descriptor.txt`
    အစီရင်ခံစာကိုလည်း ရရှိပါသည်။ ပြန်လည်ရယူထားသော payload များကို ဘယ်တော့မှ execute မလုပ်ပါနှင့်။ သီးခြားခွဲထားသော
    ခွဲခြမ်းစိတ်ဖြာရေး စနစ်ကို အသုံးပြုပြီး antivirus သို့မဟုတ် EDR software က ပြန်လည်ရယူထားသော အကြောင်းအရာအပေါ် alert ပေးခြင်း သို့မဟုတ် ဖယ်ရှားခြင်းကို မျှော်လင့်ထားပါ။

အစီရင်ခံစာ field များနှင့် ၎င်းတို့၏ forensic ကန့်သတ်ချက်များအတွက် [ပြန်လည်ရယူထားသော security descriptor ကို ဖတ်ရှုခြင်း](../artifacts/defender-quarantine.md#reading-the-recovered-security-descriptor)
ကို ကြည့်ပါ။

Auto-parse သည် အသုံးပြုသူများ၏ remote ချိတ်ဆက်မှုများ (RDP၊ PuTTY၊ WinSCP နှင့် map လုပ်ထားသော drive များ) ကိုလည်း ဖတ်ပါသည်။

## အချိန်အစဉ်လိုက် စူပါအချိန်လိုင်း တည်ဆောက်ခြင်း { #build-a-chronological-super-timeline }

Parse လုပ်ပြီးနောက် မှတ်တမ်းတင်ထားသော timestamp များကို label တပ်ထားသော event များအဖြစ် ချဲ့ထွင်ရန်
[`super-timeline`](super-timeline.md) ကို အသုံးပြုပါ။ ကွန်ပျူတာများနှင့် artifact များအားလုံးမှ event များကို
အချိန်အစဉ်လိုက် တစ်ဆက်တည်း စီရန် `--sort` ကို ထည့်ပါ:

```bash
juntei super-timeline -d output/ -o SuperTimeline.csv --sort
```

ရှိပြီးသား `-j, --json-timeline` export သည် native record များကို ပေါင်းစပ်ထားသော JSONL ဖိုင်အဖြစ် ဆက်လက် ရှိနေပါသည်။
၎င်းသည် parser schema များကို ထိန်းထားပြီး timestamp field များကို မချဲ့ထွင်သကဲ့သို့ event များကိုလည်း မစီပါ။
အထောက်အထားအဆင့် ပြန်လည်သုံးသပ်ရန်အတွက် ၎င်းနှင့် parser တစ်ခုချင်းစီ၏ ရလဒ်များကို ထိန်းသိမ်းထားပါ။

## PowerShell မှတ်တမ်း { #powershell-history }

`PSReadLine` folder အတွင်း တိုက်ရိုက်ရှိသော `<Host>_history.txt` ဖိုင်များကို directory အဆင့်ဆင့် ရှာဖွေပြီး VHDX/E01 staging လုပ်စဉ် ကူးယူသည်။ Folder ပြင်ပရှိ တူညီသောနောက်ဆက်ပါဖိုင်များကို ချန်လှပ်သည်။ အမည်ပြောင်းထားသော သို့မဟုတ် စိတ်ကြိုက်နေရာရှိ မိတ္တူများကို `parse-file powershell-history -f <FILE>` ဖြင့် တိတိကျကျ ခွဲခြမ်းစိတ်ဖြာပါ။

ရလဒ်များကို `ShellHistory/PowerShellHistory.csv` (သို့မဟုတ် ရွေးထားသည့်ပုံစံအလိုက် `.json`/`.jsonl`) အဖြစ် သိမ်းပြီး ပုံမှန် manifest နှင့် parser log entry များ ပါဝင်သည်။ `FileLastWriteTime` သည် မူရင်း image metadata အပါအဝင် မူရင်းဖိုင်ပြင်ဆင်ချိန်ဖြစ်ပြီး command လုပ်ဆောင်ချိန် လုံးဝမဟုတ်ပါ။ `auto-parse -Z` သည် အခြား output အချိန်များနှင့်အတူ ၎င်း၏ပြသသည့်အချိန်ကွာဟချက်ကို ပြောင်းသည်။ သီးခြား parser တွင် `-Z` ရွေးချယ်စရာ မရှိပါ။ ပေါင်းစပ်ထားသော `-j` timeline တွင် မှတ်တမ်း row များ ပါဝင်သည်။ ၎င်းတို့တွင် အချိန် မပါသောကြောင့် `super-timeline` သည် ၎င်းတို့မှ event မဖန်တီးဘဲ အချိန်မပါသော record များအဖြစ် ရေတွက်သည်။ [PowerShell မှတ်တမ်း](../artifacts/powershell-history.md) ကို ကြည့်ပါ။

## PowerShell transcript ဖိုင်များ { #powershell-transcripts }

`PowerShell_transcript.*.txt` အမည်ရှိ ဖိုင်များကို မည်သည့် folder တွင်မဆို ရှာဖွေပြီး VHDX/E01 staging လုပ်စဉ် ကူးယူသည်။ ရလဒ်များကို `ShellHistory/PowerShellTranscripts.csv` (သို့မဟုတ် ရွေးထားသည့်ပုံစံအလိုက် `.json`/`.jsonl`) အဖြစ် သိမ်းသည်။ အချိန်များသည် offset မပါသော ကွန်ပျူတာ၏ local time ဖြစ်သောကြောင့် `-Z` သည် ၎င်းတို့ကို ရေးထားသည့်အတိုင်း ထားပြီး `super-timeline` သည် ၎င်းတို့ကို အချိန်လိုင်းပေါ်တွင် နေရာချရန် `--assume-offset` လိုအပ်သည်။ စတင်ချိန် မပါသော command များသည် ခွဲခြမ်းစိတ်ဖြာထားသော ရလဒ်များတွင်သာ ကျန်သည်။ [PowerShell transcript ဖိုင်များ](../artifacts/powershell-transcripts.md) ကို ကြည့်ပါ။

## Unix shell နှင့် REPL မှတ်တမ်းများ { #unix-shell-and-repl-histories }

`.bash_history`၊ `.sh_history`၊ `.zsh_history`၊ `.zhistory`၊ `.local\share\fish\fish_history`၊ `.python_history` နှင့် `.node_repl_history` ဖိုင်များကို အသုံးပြုသူ၊ service နှင့် system profile များတွင်လည်းကောင်း၊ WSL distribution များ၏ home folder များ (`rootfs\home\<user>` နှင့် `rootfs\root`၊ ပထမဆုံး WSL release ၏ `lxss\home\<user>` နှင့် `lxss\root`) တွင်လည်းကောင်း ရှာဖွေပြီး VHDX/E01 staging လုပ်စဉ် ကူးယူသည်။ အခြား folder များရှိ တူညီသောအမည်ရှိ ဖိုင်များကို ချန်လှပ်သည်။ ရလဒ်များကို `ShellHistory/ShellHistory.csv` (သို့မဟုတ် ရွေးထားသည့်ပုံစံအလိုက် `.json`/`.jsonl`) အဖြစ် သိမ်းသည်။ အချိန်များသည် UTC ဖြစ်သောကြောင့် `-Z` သည် ၎င်းတို့ကို ၎င်း၏ offset ဖြင့် ပြသပြီး `super-timeline` သည် အချိန်ပါသော entry တစ်ခုစီမှ event တစ်ခုကို ဖန်တီးသည်။ entry အများစုတွင် အချိန် မပါသဖြင့် ခွဲခြမ်းစိတ်ဖြာထားသော ရလဒ်များတွင်သာ ကျန်သည်။ [Unix shell နှင့် REPL မှတ်တမ်း](../artifacts/shell-history.md) ကို ကြည့်ပါ။

## Notepad tab များ { #notepad-tabs }

`TabState` နှင့် `WindowState` folder များထဲရှိ GUID ဖြင့် အမည်ပေးထားသော ဖိုင်များ (`<GUID>.bin`၊ `<GUID>.0.bin` နှင့် `<GUID>.1.bin`) ကို မည်သည့် profile တွင်မဆို ရှာဖွေပြီး VHDX/E01 staging လုပ်စဉ် ကူးယူသည်။ အခြား folder များရှိ တူညီသောအမည်ရှိ ဖိုင်များကို ချန်လှပ်သည်။ ရလဒ်များကို `FileAndFolderOpening/NotepadTabs.csv` (သို့မဟုတ် ရွေးထားသည့်ပုံစံအလိုက် `.json`/`.jsonl`) အဖြစ် သိမ်းသည်။ Notepad သိမ်းထားသော ဖိုင်အချိန်များသည် UTC ဖြစ်သောကြောင့် `-Z` သည် ၎င်းတို့ကို ၎င်း၏ offset ဖြင့် ပြသပြီး `super-timeline` သည် tab တစ်ခုစီတွင် သိမ်းထားသော ဖိုင်အချိန်မှ event တစ်ခုကို ဖန်တီးသည်။ [Notepad tab များ](../artifacts/notepad-tabs.md) ကို ကြည့်ပါ။

## Thumbnail cache များ { #thumbnail-caches }

`thumbcache_idx.db` အပါအဝင် `thumbcache_*.db` ဖိုင်များကို မည်သည့် folder တွင်မဆို ရှာဖွေပြီး VHDX/E01 staging လုပ်စဉ် ကူးယူသည်။ ရလဒ်များကို `FileExistence/Thumbcache.csv` (သို့မဟုတ် ရွေးထားသည့်ပုံစံအလိုက် `.json`/`.jsonl`) အဖြစ် cache လုပ်ထားသော thumbnail တစ်ခုလျှင် row တစ်ခုဖြင့် သိမ်းသည်။ ပုံများကို မသိမ်းဆည်းပါ- ၎င်းတို့ကို ရရန် စုဆောင်းထားသော `Explorer` folder များပေါ်တွင် `parse-file thumbcache --extract <DIR>` ကို run ပါ။ Windows Vista ၏ index တွင်သာ အချိန် ပါပြီး ၎င်းတို့မှာ မူရင်းဖိုင်များ၏ နောက်ဆုံး ပြင်ဆင်ချိန်များ ဖြစ်သည်- `-Z` သည် ၎င်းတို့ကို ၎င်း၏ offset ဖြင့် ပြသပြီး `super-timeline` သည် တစ်ခုစီမှ event တစ်ခုကို ဖန်တီးသည်။ [Thumbnail ကက်ရှ်](../artifacts/thumbcache.md) ကို ကြည့်ပါ။
