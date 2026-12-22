# ပရိုဂရမ် ကိုက်ညီမှု အကူ မှတ်တမ်းများ { #program-compatibility-assistant-logs }

## Log များတွင် မှတ်တမ်းတင်သည့်အရာ { #what-the-logs-record }

Program Compatibility Assistant (PCA) service (`PcaSvc`) သည် ပရိုဂရမ်များတွင် compatibility ပြဿနာများ ရှိမရှိကို
စောင့်ကြည့်သည်။ Windows 11 22H2 မှစ၍ ၎င်းသည် text ဖိုင် သုံးခုကိုလည်း ထိန်းသိမ်းထားသည်။ `parse-file pca` သည်
အောက်ပါတို့ကို ဖတ်သည်-

- **`PcaAppLaunchDic.txt`**: ပရိုဂရမ် တစ်ခုလျှင် စာကြောင်းတစ်ကြောင်း၊ path အပြည့်အစုံနှင့် ပရိုဂရမ်ကို နောက်ဆုံး
  စတင်ဖွင့်ခဲ့သည့် အချိန် (`LastLaunch`) တို့နှင့်အတူ။ ပရိုဂရမ်ကို ထပ်မံ run လျှင် ၎င်း၏ စာကြောင်းကို update လုပ်သည်။
  Sygnia ၏ စမ်းသပ်မှုများတွင် desktop နှင့် အခြားပရိုဂရမ်များ၏ window များ (Explorer၊ browser ၏ download စာမျက်နှာ၊
  7-Zip) မှ စတင်ဖွင့်ခြင်းများကို တွေ့ရပြီး RDP မှတစ်ဆင့် ဖွင့်ခြင်းကိုလည်း တွေ့ရသည်။ သို့သော် command line မှ၊
  scheduled task ဖြင့် သို့မဟုတ် PsExec ဖြင့် စတင်ဖွင့်ခြင်းများကို မတွေ့ရပါ။
- **`PcaGeneralDb0.txt` နှင့် `PcaGeneralDb1.txt`**: compatibility event တစ်ခုလျှင် စာကြောင်းတစ်ကြောင်း၊ ၎င်း၏ အချိန်၊
  record type၊ ပရိုဂရမ်၏ path၊ ဖိုင်၏ ဖော်ပြချက်၊ vendor နှင့် version၊ ၎င်း၏ program ID နှင့် message တစ်ခု
  တို့နှင့်အတူ။ Sygnia သည် record type လေးမျိုးကို ဖော်ထုတ်ခဲ့သည်-
  - `0`၊ install လုပ်နေစဉ် မအောင်မြင်ခဲ့သော သို့မဟုတ် ရပ်တန့်ခံခဲ့ရသော installer (`InstallerFailed`)၊
  - `1`၊ Windows က block လုပ်ခဲ့သော driver (`DriverBlocked`)၊ `BlockReasonHvci` ကဲ့သို့ အကြောင်းရင်းနှင့်အတူ၊
  - `2`၊ သုည မဟုတ်သော exit code ဖြင့် ထွက်သွားခဲ့သော ပရိုဂရမ် (`AbnormalExit`)၊ ထို code နှင့်အတူ၊
  - `3`၊ PCA resolver တစ်ခုကို ခေါ်ခြင်း (`PcaResolve`)၊ ၎င်း၏ အမည်နှင့် ရလဒ်နှင့်အတူ။

<span class="evidence-strength">အကောင်းဆုံး ကောက်ချက်:</span> မှတ်တမ်းတင်ထားသော path ရှိ ပရိုဂရမ်ကို မှတ်တမ်းတင်ထားသော
အချိန်တွင် စတင်ဖွင့်ခဲ့သည် (`LastLaunch`)၊ သို့မဟုတ် ၎င်း run ခဲ့ပြီး မှတ်တမ်းတင်ထားသော code ဖြင့် ထွက်သွားခဲ့သည်
(`AbnormalExit`)။ စတင်ဖွင့်ချိန်သည် launch dictionary မှတ်တမ်းတင်ခဲ့သော နောက်ဆုံး စတင်ဖွင့်မှုသာ ဖြစ်သည်။ entry များ
မရှိခြင်းက ပရိုဂရမ်တစ်ခု ဘယ်တော့မှ မ run ခဲ့ကြောင်းကို မပြပါ။

## တည်နေရာနှင့် စုဆောင်းခြင်း { #location-and-collection }

```text
C:\Windows\appcompat\pca\PcaAppLaunchDic.txt
C:\Windows\appcompat\pca\PcaGeneralDb0.txt
C:\Windows\appcompat\pca\PcaGeneralDb1.txt
```

Directory input နှင့် `auto-parse` သည် ဤဖိုင်များကို မည်သည့် ဖိုင်တွဲတွင် ရှိနေစေကာမူ ၎င်းတို့၏ အမည်ဖြင့် ရှာဖွေသည်။
Windows သည် general database တစ်ခုထဲသို့ ၎င်း၏ အရွယ်အစား 2 MB ခန့် ရောက်သည်အထိ ရေးပြီးနောက် အခြားတစ်ခုကို
ရှင်းလင်းကာ ထိုတစ်ခုတွင် ဆက်ရေးသည်။ ထို့ကြောင့် event များကို 2 MB မှ 4 MB အထိ ထိန်းထားသည်။ `pca` ဖိုင်တွဲ
တစ်ခုလုံးကို စုဆောင်းပါ။ Kumade သည် ၎င်းကို မူလအတိုင်း စုဆောင်းသည်။

Program Compatibility Assistant ၏ registry ဒေတာ (`Compatibility Assistant\Store`) သည် သီးခြား artifact တစ်ခု
ဖြစ်သည်- [အပလီကေးရှင်း လိုက်ဖက်မှု](appcompat.md) ကို ကြည့်ပါ။

## စိစစ်သူများ သတိပြုရန် { #analyst-cautions }

- **အချိန်များသည် UTC ဖြစ်သည်။** Sygnia သည် launch dictionary ၏ အချိန်များကို UTC ဟု တွေ့ရှိခဲ့သည်။ general
  database များသည်လည်း တူညီသော နာရီကို အသုံးပြုသည်- အများသုံး test VM ပေါ်တွင် MusicBee ၏ နောက်ဆုံး
  စတင်ဖွင့်မှုသည် 16:07:48.304 တွင် ဖြစ်ပြီး ၎င်းကြောင့် ဖြစ်ပေါ်ခဲ့သော PCA resolve record သည် 16:07:48.536 တွင် ဖြစ်သည်။
- **စတင်ဖွင့်မှု အချို့ကိုသာ မှတ်တမ်းတင်သည်။** command line၊ script၊ service၊ scheduled task မှ သို့မဟုတ်
  အဝေးမှ စတင်ခဲ့သော ပရိုဂရမ်သည် launch စာကြောင်း မချန်ခဲ့ပါ။ အများသုံး test VM ပေါ်တွင် FreeFileSync ၌ ၎င်း၏
  နောက်ဆုံး မှတ်တမ်းတင်ထားသော စတင်ဖွင့်မှု၏ နောက်တွင် abnormal exit များ ရှိသည်- ၎င်းသည် launch dictionary
  မှတ်တမ်းမတင်ခဲ့သော နည်းလမ်းဖြင့် ထပ်မံ run ခဲ့သည်။
- **launch စာကြောင်းတစ်ကြောင်းသည် ၎င်း၏ အချိန်ကို ဆုံးရှုံးနိုင်သည်။** Windows သည် launch dictionary ကို ANSI
  code page (CP-1252) ဖြင့် ရေးပြီး ၎င်းအပြင်ဘက်ရှိ ပထမဆုံး စာလုံး (ဥပမာ Cyrillic သို့မဟုတ် ဂျပန် စာလုံး) တွင်
  စာကြောင်းကို ဖြတ်လိုက်သည်။ မပြည့်စုံသော path ကို `Time` မပါဘဲ ထိန်းထားပြီး `Problems` က အကြောင်းရင်းကို
  ဖော်ပြသည်။ ထို့နောက် Windows သည် ပရိုဂရမ်အသစ်များကို ဖိုင်ထဲသို့ ထပ်မထည့်တော့ကြောင်းလည်း Sygnia က
  တွေ့ရှိခဲ့သည်။
- **general database များသည် path များကို ပြောင်းလဲသည်။** ၎င်းတို့၏ path များသည် စာလုံးအသေး ဖြစ်ပြီး drive letter
  ကို ဖယ်ရှားထားကာ ဖိုင်တွဲများကို `%programfiles%` နှင့် `%USERPROFILE%` ကဲ့သို့ variable များဖြင့် မကြာခဏ
  အစားထိုးထားပြီး အသုံးပြုသူအမည်ကို အစားထိုးထားသည် (`%USERNAME%` သို့မဟုတ် `\users\` နောက်ရှိ `x` စာလုံးများ)။
  ၎င်းတို့ကို launch dictionary နှင့် အခြား artifact များနှင့် path ၏ အဆုံးပိုင်းဖြင့် တိုက်ဆိုင်ပါ။
- **`ProgramID` သည် Amcache program ID ဖြစ်သည်။** ၎င်းကို Amcache ၏ `InventoryApplication` နှင့်
  `InventoryApplicationFile` တွင် ရှာပါ။

## Juntei ဖြင့် ခွဲခြမ်းစိတ်ဖြာခြင်း { #parse-with-juntei }

```text
Usage: juntei parse-file pca <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find PcaAppLaunchDic.txt and PcaGeneralDb<n>.txt
  -f, --file <FILE>      Parse one file

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file pca -d evidence/ -o pca.csv
juntei parse-file pca -d evidence/ -t jsonl | jq 'select(.EventType == "LastLaunch")'
juntei parse-file pca -f PcaGeneralDb0.txt -o pca-db0.csv
```

မူလဖိုင်ပုံစံမှာ CSV ဖြစ်သည်။ `-t csv`၊ `-t json` သို့မဟုတ် `-t jsonl` ပါပြီး `-o` မပါလျှင် record များကို stdout သို့
ရေးသည်။ ရွေးချယ်စရာနှစ်ခုလုံး မပါလျှင် အနှစ်ချုပ်သာ ပြသည်- ရေတွက်ထားသော ဖိုင်များနှင့် record များ၊ နောက်ဆုံး
စတင်ဖွင့်မှုများနှင့် abnormal exit အများဆုံး ရှိသော ပရိုဂရမ်များ။ ရှိပြီးသား output ကို ထပ်ရေးရန် `-C` ထည့်ပါ။ `-C`
ပါသော်လည်း output ကို input ဖိုင်တစ်ခုခုပေါ်သို့ ဘယ်တော့မှ ထပ်မရေးပါ။

Juntei သည် စာကြောင်း တစ်ကြောင်းလျှင် record တစ်ခုကို ဖိုင်ထဲရှိ အစီအစဉ်အတိုင်း ရေးသည်။ ပျက်စီးမှုက run ကို
မရပ်တန့်စေပါ။ ဗလာ ဖိုင် သို့မဟုတ် အမည်တူသော်လည်း ၎င်း၏ ပုံစံရှိ စာကြောင်း တစ်ကြောင်းမျှ မပါသော ဖိုင်ကို ဖော်ပြပြီး
ကျော်သွားသည်။ အဆုံးမတိုင်မီ ပြတ်သွားသော စာကြောင်း သို့မဟုတ် မရှိသော ရက်စွဲပါသည့် စာကြောင်းသည် ၎င်း၏ record ကို
ထိန်းထားပြီး `Problems` က ဘာမှားနေသည်ကို ဖော်ပြသည်။

## ထုတ်ယူမှု field များ { #output-fields }

| Field | အဓိပ္ပာယ်ဖော်ပုံ |
|---|---|
| `Time` | ရေးထားသော အချိန်၊ UTC အဖြစ် (RFC 3339၊ `Z` ဖြင့် အဆုံးသတ်)၊ millisecond အထိ။ စာကြောင်းတွင် မှန်ကန်သော အချိန် မရှိလျှင် ဗလာ။ |
| `TimeZone` | `Time` ရှိလျှင် `UTC`။ |
| `Log` | `PcaAppLaunchDic`၊ `PcaGeneralDb0` သို့မဟုတ် `PcaGeneralDb1`။ |
| `EventType` | `LastLaunch`၊ `InstallerFailed`၊ `DriverBlocked`၊ `AbnormalExit`၊ `PcaResolve` သို့မဟုတ် အခြား record type အတွက် `Other`။ |
| `RecordType` | ရေးထားသည့်အတိုင်း general database ၏ record type (`0` မှ `4`)။ အခြား tool များက ၎င်းကို run status ဟု ခေါ်သည်။ |
| `Path` | ရေးထားသည့်အတိုင်း ပရိုဂရမ်၏ path။ |
| `PathUser` | Volume ၏ အမြစ်ရှိ `Users` အောက်မှ ပရိုဖိုင်ဖိုင်တွဲ။ အမည်ကို ဖုံးထားလျှင်၊ ကွန်ရက်ပေါ်တွင် မျှဝေထားလျှင် သို့မဟုတ် အခြားဖိုင်တွဲတစ်ခုအောက်တွင် ရှိလျှင် ဗလာဖြစ်သည်။ ဖိုင်လမ်းကြောင်းတစ်ခုတည်းဖြင့် ပရိုဂရမ်ကို မည်သူဖွင့်ခဲ့သည်ကို မသိနိုင်ပါ။ |
| `Description` | general database မှ ဖိုင်၏ ဖော်ပြချက်။ |
| `Vendor` | general database မှ ဖိုင်၏ vendor (ကုမ္ပဏီ)။ |
| `Version` | general database မှ ဖိုင်၏ version။ |
| `ProgramID` | general database မှ Amcache program ID။ |
| `ExitCode` | message မှ ရယူထားသော abnormal exit ၏ exit code (`0xc0000005`)။ |
| `Message` | ရေးထားသည့်အတိုင်း general database ၏ message။ |
| `SourceFile` | ဖတ်ခဲ့သော ဖိုင်၊ input directory မှ စတင်သော relative path သို့မဟုတ် `-f` ဖြင့် ၎င်း၏ အမည်။ |
| `Line` | ဖိုင်အတွင်း စာကြောင်း၏ နံပါတ်။ |
| `Problems` | ပြတ်နေသော သို့မဟုတ် ပျက်စီးနေသော စာကြောင်း၊ မမှန်ကန်သော စာသား သို့မဟုတ် Unicode မဟုတ်သော path။ မဖျောက်ပါနှင့်။ |

JSON နှင့် JSONL သည် တူညီသော field များကို ထိန်းထားသည်- `Line` သည် နံပါတ်၊ `Problems` သည် စာရင်း ဖြစ်ပြီး ဗလာ
value များသည် `null` ဖြစ်သည်။

## Timeline အပြုအမူ { #timeline-behavior }

`auto-parse` သည် record များကို `ProcessExecution/PCA.csv` (သို့မဟုတ် `.json`/`.jsonl`) အဖြစ် သိမ်းဆည်းပြီး
ပေါင်းစပ်ထားသော `-j` timeline ထဲသို့ ထည့်သည်။ `-Z` ပါလျှင် အချိန်များကို ထို offset ဖြင့် ပြသည်။ `super-timeline` သည်
record တစ်ခုစီ၏ `Time` မှ event တစ်ခုကို ဖန်တီးသည်- `PCA last launch`၊ `PCA abnormal process exit`၊
`PCA installer failed`၊ `PCA driver blocked` သို့မဟုတ် `PCA resolve called`။

## စုံစမ်းစစ်ဆေးမှု ဗျူဟာ { #investigation-strategy }

1. အသုံးပြုသူ ရေးသားနိုင်သော ဖိုင်တွဲများ (`Downloads`၊ `AppData`၊ `Temp`) နှင့် removable သို့မဟုတ် network drive
   များပေါ်ရှိ `LastLaunch` record များနှင့် ၎င်းတို့၏ အချိန်များကို စာရင်းပြုစုပါ။
2. disk ပေါ်တွင် မရှိတော့သော ပရိုဂရမ်များကို ရှာပါ- ဖိုင်ကို ဖျက်ပြီးနောက်တွင်လည်း launch စာကြောင်း ကျန်ရှိနေသည်။
3. crash ဖြစ်ခဲ့သော သို့မဟုတ် ရပ်တန့်ခံခဲ့ရသော tool များအတွက် `AbnormalExit` record များကို ဖတ်ပြီး တိုက်ခိုက်သူက load
   လုပ်ရန် ကြိုးစားခဲ့သော အားနည်းချက်ရှိ driver များအတွက် `DriverBlocked` record များကို ဖတ်ပါ။
4. ဖိုင်၏ hash များကို ရရန် `ProgramID` ကို Amcache နှင့် ချိတ်ဆက်ပြီး အချိန်များကို Prefetch၊ BAM နှင့် event log များနှင့်
   နှိုင်းယှဉ်ပါ။

## စမ်းသပ်ထားသော ဗားရှင်းများ { #tested-versions }

စမ်းသပ်မှုများသည် အခြား tool များက သီးခြားလွတ်လပ်စွာ ဖတ်ရှုထားသော ရလဒ်များပါသည့် အများသုံး ဖိုင်များကို အသုံးပြုသည်-

- Andrew Rathbun ၏ write-up ရှိ VM မှ ရရှိသော DFIRArtifactMuseum ရှိ Windows 11 Pro 22H2 ဖိုင်များ၊ ၎င်း၏ PCAParser
  နှင့် တိုက်စစ်ထားသည်- row 231 ခုလုံး၊ field တိုင်း တူညီသည်။
- plaso ၏ စမ်းသပ်ဖိုင်များ၊ plaso ၏ PCA parser များနှင့် တိုက်စစ်ထားသည်။
- Sygnia ၏ သုတေသနမှ စမ်းသပ်မှုများအတွက် ရေးထားသော ဖိုင်များ- CP-1252 path တစ်ခု၊ CP-1252 အပြင်ဘက်ရှိ စာလုံးတစ်လုံးတွင်
  ဖြတ်ထားသော စာကြောင်းတစ်ကြောင်း၊ CRLF စာကြောင်းအဆုံးများ၊ type တစ်ခုစီ၏ general database record တစ်ခုစီ၊
  အဆုံးမတိုင်မီ ပြတ်သွားသော စာကြောင်းများ၊ မရှိသော ရက်စွဲများနှင့် ဗလာ ဖိုင်တစ်ခု။

## နောက်ထပ် အသေးစိတ်များ { #further-details }

- [အပလီကေးရှင်း လိုက်ဖက်မှု](appcompat.md)- Program Compatibility Assistant ၏ registry ဒေတာ
- [Amcache](amcache.md)- program ID များ၊ hash များနှင့်အတူ
- [Sygnia: Diving into the new Windows 11 PCA artifact](https://www.sygnia.co/blog/new-windows-11-pca-artifact/)
- [AboutDFIR: New Windows 11 Pro (22H2) Evidence of Execution Artifact](https://aboutdfir.com/new-windows-11-pro-22h2-evidence-of-execution-artifact/)
- [PCAParser](https://github.com/AndrewRathbun/PCAParser)
- [plaso PCA parsers](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/winpca.py)
