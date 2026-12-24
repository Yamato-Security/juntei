# PowerShell transcript ဖိုင်များ { #powershell-transcripts }

## Transcript များတွင် မှတ်တမ်းတင်သည့်အရာ { #what-the-transcripts-record }

အသုံးပြုသူက `Start-Transcript` ကို run သည့်အခါ PowerShell သည် transcript တစ်ခုကို ရေးသည်။ မူဝါဒဖြင့်
transcription ကို ဖွင့်ထားလျှင်လည်း session တိုင်းအတွက် ရေးသည် (အုပ်စုမူဝါဒ setting **Turn on PowerShell
Transcription** သို့မဟုတ် PowerShell 7 အတွက် `powershell.config.json`)။ Transcript သည် အောက်ပါတို့ ပါဝင်သော
text ဖိုင်တစ်ခု ဖြစ်သည်-

- session တစ်ခုစီအတွက် header တစ်ခု- စတင်ချိန်၊ အသုံးပြုသူနှင့် run-as အသုံးပြုသူ၊ session configuration၊
  ကွန်ပျူတာနှင့် ၎င်း၏ OS version၊ command line အပြည့်အစုံပါသော host application၊ process ID နှင့် PowerShell
  version table၊
- command တစ်ခုစီကို prompt နှင့် ၎င်းနောက်မှ command စာသားအဖြစ်၊ ၎င်း၏ output ကို error များအပါအဝင် console
  ပြသခဲ့သည့်အတိုင်း၊
- invocation header များ ပါလျှင် (`Start-Transcript -IncludeInvocationHeader` သို့မဟုတ် မူဝါဒရှိ **Include
  invocation headers**) command တစ်ခုစီ စတင်ခဲ့သည့် အချိန်၊
- transcript ကို ရပ်လိုက်သည့်အခါ ပြီးဆုံးချိန်ပါသော footer တစ်ခု။

<span class="evidence-strength">အကောင်းဆုံး ကောက်ချက်:</span> header ရှိ အသုံးပြုသူသည် စတင်ချိန်မှစ၍ ထိုကွန်ပျူတာပေါ်တွင်
PowerShell session တစ်ခုကို run ခဲ့ပြီး မှတ်တမ်းတင်ထားသော command များကို ထို session အတွင်း run ခဲ့ကာ ပြထားသော
output ထွက်ခဲ့သည်။ invocation header များ ပါလျှင် command တစ်ခုစီသည် ၎င်း၏ မှတ်တမ်းတင်ထားသော အချိန်တွင်
စတင်ခဲ့သည်။

## တည်နေရာများနှင့် စုဆောင်းခြင်း { #locations-and-collection }

```text
C:\Users\<user>\Documents\PowerShell_transcript.<computer>.<id>.<time>.txt
C:\Users\<user>\Documents\<yyyyMMdd>\PowerShell_transcript.<computer>.<id>.<time>.txt
<OutputDirectory>\<yyyyMMdd>\PowerShell_transcript.<computer>.<id>.<time>.txt
```

`-Path` မပါသော `Start-Transcript` သည် အသုံးပြုသူ၏ Documents ဖိုင်တွဲသို့ ရေးသည် (Linux နှင့် macOS တွင် `$HOME`)။
မူဝါဒဖြင့် transcription သည် မူဝါဒ၏ output directory အောက်ရှိ နေ့တစ်နေ့လျှင် ဖိုင်တွဲတစ်ခု (`yyyyMMdd`) ထဲသို့
ရေးသည်။ output directory မသတ်မှတ်ထားလျှင် အသုံးပြုသူ၏ Documents ဖိုင်တွဲထဲသို့ တိုက်ရိုက် သို့မဟုတ်
နေ့တစ်နေ့လျှင် ဖိုင်တွဲတစ်ခုထဲသို့ ရေးသည်။ output directory သည် မကြာခဏ network share ဖြစ်တတ်သည်-
၎င်းကို `HKLM\SOFTWARE\Policies\Microsoft\Windows\PowerShell\Transcription` (PowerShell 7 အတွက်
`PowerShellCore`) အောက်ရှိ `OutputDirectory` မှ ဖတ်ပြီး ထို directory ကိုလည်း စုဆောင်းပါ။ Windows PowerShell 2.0
မှ 4.0 အထိသည် ဖိုင်ကို `PowerShell_transcript.<time>.txt` ဟု အမည်ပေးခဲ့သည်။

Directory input နှင့် `auto-parse` သည် `PowerShell_transcript.*.txt` အမည်ရှိ ဖိုင်များကို မည်သည့် ဖိုင်တွဲတွင်မဆို
စာလုံးအကြီးအသေး မခွဲခြားဘဲ ရှာဖွေသည်။ `-Path` ဖြင့် သိမ်းထားသော transcript တွင် မည်သည့်အမည်မဆို ရှိနိုင်သည်-
၎င်းကို `-f` ဖြင့် ခွဲခြမ်းစိတ်ဖြာပါ။ ဤ option သည် transcript header၊ footer သို့မဟုတ် command start time ပါသော
မည်သည့်ဖိုင်ကိုမဆို ဖတ်သည်။ Kumade သည် transcript များကို `--command-output` ဖြင့် စုဆောင်းသည်။

## စိစစ်သူများ သတိပြုရန် { #analyst-cautions }

- **အချိန်များသည် local time ဖြစ်ပြီး offset မပါပါ။** PowerShell သည် ကွန်ပျူတာ၏ local time ကို စက္ကန့်အထိ
  ရေးသည်။ UTC artifact များနှင့် မနှိုင်းယှဉ်မီ ကွန်ပျူတာ၏ time zone (`SYSTEM` hive ရှိ `TimeZoneInformation`)
  ကို ရှာပါ။
- **invocation header များ မပါလျှင် command များတွင် အချိန် မပါပါ။** session ၏ စတင်ချိန်နှင့် ပြီးဆုံးချိန်တွင်သာ
  အချိန် ပါပြီး command များကို ၎င်းတို့ run ခဲ့သည့် အစီအစဉ်အတိုင်း ထားသည်။
- **command တိုင်းကို မရေးပါ။** `-Command`၊ `-File` သို့မဟုတ် `-EncodedCommand` ဖြင့် run သော script သည် ၎င်း၏
  output ကို ရေးသော်လည်း ၎င်း၏ command များကို မရေးပါ။ `-Command` အတွက် script သည် `HostApplication` တွင်
  ရှိပြီး `-EncodedCommand` အတွက် ထိုနေရာတွင်ပင် base64 UTF-16LE စာသားအဖြစ် ရှိသည်။ `Enter-PSSession` တွင်
  ရိုက်ထည့်သော command များကို remote prompt (`[SRV01]: PS C:\>`) နှင့်အတူ ရေးသည်။ `Invoke-Command` က အခြား
  ကွန်ပျူတာပေါ်တွင် run ခဲ့သည်ကိုမူ မရေးပါ။
- **session တစ်ခုသည် footer မပါဘဲ ပြီးဆုံးနိုင်သည်။** window ကို ပိတ်ခြင်း သို့မဟုတ် process ကို အဆုံးသတ်ခြင်းက
  ပြီးဆုံးချိန်ကို မချန်ခဲ့ဘဲ နောက်ဆုံး command ၏ output မပြည့်စုံနိုင်ပါ။
- **Transcript များကို ပြောင်းလဲ သို့မဟုတ် ဖယ်ရှားနိုင်သည်။** output directory ကို ကာကွယ်မထားလျှင် ၎င်းတို့သည်
  အသုံးပြုသူ ရေးနိုင်သော ဖိုင်တွဲထဲရှိ plain text ဖိုင်များ ဖြစ်သည်။ Windows PowerShell 2.0 (`powershell.exe -Version 2`၊
  install လုပ်ထားသည့် ကွန်ပျူတာများတွင်) သည် မူဝါဒကို လျစ်လျူရှုသည်။ transcript မရှိခြင်းက PowerShell မ run
  ခဲ့ကြောင်းကို မပြပါ။
- **Juntei သည် PowerShell ၏ default prompt ကို သိရှိသည်** (`PS <location>>`)။ command start time နောက်တွင်
  prompt မည်သို့ပင်ဖြစ်စေ နောက်စာကြောင်းသည် command ဖြစ်သည်။ invocation header များ မပါလျှင် custom prompt
  ၏ command များသည် output ထဲတွင် ကျန်နေပြီး default prompt ဖြင့် စသော output (ဥပမာ `Get-Help` output ရှိ
  နမူနာ) ကို command အဖြစ် ဖတ်သည်။

## Juntei ဖြင့် ခွဲခြမ်းစိတ်ဖြာခြင်း { #parse-with-juntei }

```text
Usage: juntei parse-file powershell-transcript <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find PowerShell_transcript.*.txt
  -f, --file <FILE>      Parse one transcript, with any name

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file powershell-transcript -d evidence/ -o transcripts.csv
juntei parse-file powershell-transcript -d evidence/ -t jsonl | jq -r 'select(.EntryType == "Command") | .Command'
juntei parse-file powershell-transcript -f transcript-copy.txt -o transcript.csv
```

မူလဖိုင်ပုံစံမှာ CSV ဖြစ်သည်။ `-t csv`၊ `-t json` သို့မဟုတ် `-t jsonl` ပါပြီး `-o` မပါလျှင် record များကို stdout သို့
ရေးသည်။ ရွေးချယ်စရာနှစ်ခုလုံး မပါလျှင် အနှစ်ချုပ်သာ ပြသည်- ရေတွက်ထားသော ဖိုင်များ၊ session များနှင့် record များ၊
ပြီးဆုံးချိန် မပါသော session များနှင့် အသုံးပြုသူများ၊ ကွန်ပျူတာများနှင့် host application များ။ ရှိပြီးသား output ကို
ထပ်ရေးရန် `-C` ထည့်ပါ။ `-C` ပါသော်လည်း output ကို input ဖိုင်တစ်ခုခုပေါ်သို့ ဘယ်တော့မှ ထပ်မရေးပါ။

Juntei သည် session စတင်မှု၊ command၊ session ပြီးဆုံးမှုနှင့် session အပြင်ဘက်ရှိ စာသား block တစ်ခုစီအတွက်
record တစ်ခုကို ဖိုင်ထဲရှိ အစီအစဉ်အတိုင်း ရေးသည်-

- **header များကို နေရာအလိုက် ဖတ်သည်။** Windows PowerShell 5.1 သည် ခေါင်းစဉ်နှင့် label များကို system ၏
  ဘာသာစကားဖြင့် ရေးသည် (ဂျာမန်ဘာသာတွင် `Startzeit` နှင့် `Befehlsstartzeit` ဟု ရေးသည်)။ ထို့ကြောင့် value များကို
  header ထဲရှိ ၎င်းတို့၏ နေရာဖြင့် ယူသည်။ Windows PowerShell 2.0 မှ 4.0 ၏ ပိုတိုသော header နှင့်
  `-UseMinimalHeader` ကိုလည်း ဖတ်သည်။
- **command ကို ၎င်း၏ ဆက်ကြောင်း (continuation line) များနှင့်အတူ ထားသည်။** command ၏ စာသား မပြည့်စုံသေးလျှင်
  (ဖွင့်ထားပြီး မပိတ်ရသေးသော bracket၊ string၊ here-string သို့မဟုတ် comment၊ သို့မဟုတ် backtick သို့မဟုတ် pipe
  ဖြင့် ဆုံးသော စာကြောင်း) ၎င်း ပြည့်စုံသည်အထိ နောက်စာကြောင်းများသည် ၎င်း၏ အစိတ်အပိုင်း ဖြစ်သည်။ ဘယ်တော့မှ
  မပြည့်စုံသော စာသားသည် ၎င်း၏ ပထမစာကြောင်းကိုသာ ထိန်းထားသည်။ command နောက်တွင် `>> ` ဖြင့် စသော စာကြောင်းများ
  (PowerShell က output မတိုင်မီ နောက်ထပ် command များအတွက် ရေးသည်) သည်လည်း ၎င်း၏ အစိတ်အပိုင်း ဖြစ်သည်။
- **ပထမ command မတိုင်မီ output သည် session စတင်မှုနှင့် သက်ဆိုင်သည်**- transcript ဖိုင်၏ အမည်ကို ဖော်ပြသော
  စာကြောင်း သို့မဟုတ် script တစ်ခု၏ output တစ်ခုလုံး။
- **ဖိုင်တစ်ခုတွင် header အများအပြား ရှိနိုင်သည်။** `-Append` ဖြင့် ဆက်ရေးခြင်းက တူညီသော ဖိုင်ထဲသို့ session
  များကို ထပ်ထည့်ပြီး process တစ်ခုသည် ၎င်း၏ header ကို ထပ်ရေးနိုင်သည် (စမ်းသပ်မှုများတွင် မူဝါဒဖြင့် transcription
  လုပ်သောအခါ PowerShell 7 က ထိုသို့ ရေးခဲ့သည်)- header တစ်ခုစီက session နံပါတ် အသစ်တစ်ခုကို စတင်သည်။

ပျက်စီးမှုက run ကို မရပ်တန့်စေပါ။ ဗလာ ဖိုင် သို့မဟုတ် transcript header၊ footer သို့မဟုတ် command start time
မပါသော ဖိုင်ကို ဖော်ပြပြီး ကျော်သွားသည်။ 256 MiB ထက် ကြီးသော ဖိုင်ကို မဖတ်ပါ။

## စာသားကုဒ် { #encoding }

PowerShell သည် UTF-8 ဖြင့် ရေးသည် (Windows PowerShell သည် byte order mark နှင့်အတူ ရေးသည်) သို့မဟုတ် ၎င်း
ဆက်ရေးသော ဖိုင်၏ စာသားကုဒ်ကို ဆက်ထိန်းသည်။ Juntei သည် byte order mark ပါသော သို့မဟုတ် မပါသော UTF-8၊
byte order mark ပါသော UTF-16LE နှင့် UTF-16BE နှင့် byte order mark မပါသော UTF-16LE ကို ဖတ်သည်။ မမှန်ကန်သော
byte များသည် U+FFFD ဖြစ်သွားပြီး `Problems` က ထိုသို့ ဖော်ပြသည်။ CRLF နှင့် LF စာကြောင်းအဆုံးများကို ဖယ်ရှားသည်။

## ထုတ်ယူမှု field များ { #output-fields }

| Field | အဓိပ္ပာယ်ဖော်ပုံ |
|---|---|
| `Time` | ရေးထားသော အချိန်- session ၏ စတင်ချိန်၊ command ၏ စတင်ချိန် (invocation header များ ပါလျှင်) သို့မဟုတ် ပြီးဆုံးချိန်၊ ကွန်ပျူတာ၏ local time ဖြင့် `YYYY-MM-DD HH:MM:SS` အဖြစ်။ စတင်ချိန် မပါသော command နှင့် session အပြင်ဘက်ရှိ စာသားအတွက် ဗလာ။ |
| `TimeZone` | `Time` ရှိလျှင် `Local`။ transcript က offset ကို မဖော်ပြပါ။ |
| `EntryType` | `TranscriptStart`၊ `Command`၊ `TranscriptEnd` သို့မဟုတ် မည်သည့် session ၏ အပြင်ဘက်တွင်မဆို ရှိသော စာသားအတွက် `Output`။ စတင်ချိန်သာရှိပြီး ကွန်မန်းစာသားမရှိလျှင် `InvocationHeader` ဟု ဖော်ပြသည်။ |
| `Session` | ဖိုင်အတွင်း session ၏ နံပါတ်၊ 1 မှ စသည်။ session အပြင်ဘက်တွင် ဗလာ။ |
| `SessionStart` | session ၏ စတင်ချိန်။ |
| `Prompt` | ရေးထားသည့်အတိုင်း command ရှေ့ရှိ prompt- `PS C:\Users\alice>`၊ `PS>`၊ `PS C:\>>` (nested prompt) သို့မဟုတ် `[SRV01]: PS C:\>`။ |
| `Location` | prompt ထဲရှိ လက်ရှိ ဖိုင်တွဲ။ |
| `RemoteComputer` | prompt မှ ရယူထားသော remote session ၏ ကွန်ပျူတာ။ |
| `Command` | ရေးထားသည့်အတိုင်း command၊ ၎င်း၏ ဆက်ကြောင်းများနှင့် `>> ` စာကြောင်းများနှင့်အတူ။ |
| `Output` | နောက်တွင် လိုက်လာသော output၊ နောက် command၊ header သို့မဟုတ် footer အထိ၊ ၎င်း၏ ရှေ့နှင့် နောက်ရှိ ဗလာစာကြောင်းများ မပါဘဲ။ `TranscriptStart` တွင် ပထမ command မတိုင်မီ output။ |
| `User` | header ရှိ အသုံးပြုသူ (`Username`)။ |
| `RunAsUser` | header ရှိ run-as အသုံးပြုသူ။ |
| `ConfigurationName` | session configuration၊ ဥပမာ JEA endpoint။ များသောအားဖြင့် ဗလာ။ |
| `Machine` | ကွန်ပျူတာ အမည်။ |
| `OperatingSystem` | ကွန်ပျူတာ အမည်နောက်ရှိ OS version၊ ဥပမာ `Microsoft Windows NT 10.0.19045.0`။ |
| `HostApplication` | ပရိုဂရမ်နှင့် ၎င်း၏ command line၊ ၎င်းတွင် ရှိသလောက် စာကြောင်းများဖြင့်။ |
| `ProcessID` | session ၏ process ID။ |
| `PowerShellVersion` | header ရှိ `PSVersion`။ |
| `PowerShellEdition` | `Desktop` (Windows PowerShell) သို့မဟုတ် `Core` (PowerShell 7)။ |
| `Details` | `TranscriptStart` တွင် ခေါင်းစဉ်နှင့် အခြား version value များ (`BuildVersion`၊ `CLRVersion`၊ `GitCommitId`၊ `OS`၊ `Platform` နှင့် အခြားများ)၊ `TranscriptEnd` တွင် ခေါင်းစဉ်။ CSV တွင် `; ` ဖြင့် ခွဲထားသော `Label: value` အတွဲများ၊ JSON တွင် object တစ်ခု။ |
| `SourceFile` | ဖတ်ခဲ့သော ဖိုင်၊ input directory မှ စတင်သော relative path သို့မဟုတ် `-f` ဖြင့် ၎င်း၏ အမည်။ |
| `FirstLine`, `LastLine` | ဖိုင်အတွင်း record ၏ ပထမနှင့် နောက်ဆုံး စာကြောင်းများ။ |
| `Problems` | ရက်စွဲ မမှန်ကန်သော အချိန်၊ ပြတ်နေသော header၊ ဖိုင်၏ ပထမ header မတိုင်မီ စာသား၊ ၎င်း၏ command မပါသော command start time၊ မမှန်ကန်သော စာသား သို့မဟုတ် Unicode မဟုတ်သော path။ မဖျောက်ပါနှင့်။ |

session တစ်ခု၏ record တိုင်းသည် `User` မှ `PowerShellEdition` အထိ ၎င်း၏ header value များကို ထပ်ဖော်ပြသည်။
JSON နှင့် JSONL သည် တူညီသော field များကို ထိန်းထားသည်- `Session`၊ `FirstLine` နှင့် `LastLine` သည် နံပါတ်များ၊
`Problems` သည် စာရင်း၊ `Details` သည် object ဖြစ်ပြီး ဗလာ value များသည် `null` ဖြစ်သည်။

## Timeline အပြုအမူ { #timeline-behavior }

`auto-parse` သည် record များကို `ShellHistory/PowerShellTranscripts.csv` (သို့မဟုတ် `.json`/`.jsonl`) အဖြစ်
သိမ်းဆည်းပြီး ပေါင်းစပ်ထားသော `-j` timeline ထဲသို့ ထည့်သည်။ `-Z` သည် ဤအချိန်များကို မပြောင်းပါ- ၎င်းတို့တွင်
ပြောင်းရန် offset မရှိပါ။ `--assume-offset` ပါသော `super-timeline` သည် `Time` တစ်ခုစီမှ event တစ်ခုကို ဖန်တီးသည်-
`PowerShell transcript start`၊ `PowerShell command (transcript)` နှင့် `PowerShell transcript end`။ စတင်ချိန်
မပါသော command များသည် event မဖန်တီးဘဲ အချိန်မပါသော record များအဖြစ် ရေတွက်ခံရသည်။

ခေါ်ယူမှု ခေါင်းစီးသာ ကျန်ပါက `PowerShell invocation header (command missing)` တွင် ထိုအချိန်ကို မှတ်တမ်းတင်သည်။ ယင်းတစ်ခုတည်းဖြင့် မည်သည့်ကွန်မန်းကို လုပ်ဆောင်ခဲ့သည်၊ အောင်မြင်ခဲ့သည်ကို မဆုံးဖြတ်နိုင်ပါ။

## စုံစမ်းစစ်ဆေးမှု ဗျူဟာ { #investigation-strategy }

1. profile တိုင်း၏ Documents ဖိုင်တွဲ၊ မူဝါဒ၏ output directory နှင့် `$Transcript` သို့မဟုတ် `-Path` က
   သတ်မှတ်ခဲ့သော ဖိုင်တွဲများမှ transcript များကို စုဆောင်းပါ။
2. `-Command` ဖြင့် run ခဲ့သော script များအတွက် `HostApplication` ကို ဖတ်ပြီး `-EncodedCommand` ကို decode လုပ်ပါ။
3. command များထဲတွင် download များ၊ encode လုပ်ထားသော command များ၊ Defender နှင့် အခြား security setting
   များကို ပြောင်းလဲမှုများ၊ credential ရယူမှုနှင့် remote session များကို ရှာပြီး ဘာအောင်မြင်ခဲ့သည်၊ ဘာမအောင်မြင်ခဲ့သည်ကို
   output တွင် ဖတ်ပါ။
4. PowerShell event log များ (script block logging၊ event 4104)၊ [PowerShell မှတ်တမ်း](powershell-history.md)၊
   process ဖန်တီးမှု event များနှင့် Prefetch တို့ဖြင့် တိုက်ဆိုင်စစ်ဆေးပါ။

## စမ်းသပ်ထားသော ဗားရှင်းများ { #tested-versions }

စမ်းသပ်မှုများသည် အများသုံး ဖိုင်များနှင့် ၎င်းတို့အတွက် ရေးထားသော transcript များကို အသုံးပြုသည်-

- plaso ၏ အင်္ဂလိပ်နှင့် ဂျာမန်ဘာသာ Windows PowerShell 5.1 transcript များ၊ plaso ကိုယ်တိုင်၏ မျှော်လင့်ထားသော
  value များနှင့် တိုက်စစ်ထားသည်- header value များ၊ command များနှင့် output။
- Linux ပေါ်တွင် PowerShell 7.6.6 ရေးခဲ့သော transcript များ- invocation header များပါသော interactive session
  တစ်ခု၊ `-Command` run တစ်ခု၊ နောက်တွင် append လုပ်ထားသော session တစ်ခု လိုက်ပါသည့် minimal header တစ်ခု၊
  process ကို kill လုပ်၍ အဆုံးသတ်ခဲ့သော session တစ်ခုနှင့် မူဝါဒဖြင့် transcription။
- Windows PowerShell ၏ layout ဖြင့် စမ်းသပ်မှုများအတွက် ရေးထားသော ဖိုင်များ- စာကြောင်းများစွာပါသော command များ၊
  remote နှင့် nested prompt များ၊ မရှိသော ရက်စွဲပါသည့် append လုပ်ထားသော session တစ်ခု၊ SYSTEM အဖြစ် run ခဲ့သော
  script ၏ UTF-16LE မူဝါဒ transcript တစ်ခု၊ Windows PowerShell 2.0 မှ 4.0 ၏ header၊ အစပိုင်း မပါသော ဖိုင်တစ်ခုနှင့်
  header ထဲတွင် ပြတ်သွားသော ဖိုင်တစ်ခု။

## နောက်ထပ် အသေးစိတ်များ { #further-details }

- [PowerShell မှတ်တမ်း](powershell-history.md)- ရိုက်ထည့်ခဲ့သော command များ၏ PSReadLine မှတ်တမ်း
- [Microsoft — Start-Transcript](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.host/start-transcript)
- [Microsoft — about_Group_Policy_Settings: Turn on PowerShell Transcription](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_group_policy_settings)
- [Microsoft — about_PowerShell_Config: Transcription](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_powershell_config)
- [Microsoft — about_Logging_Windows: script block logging](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_logging_windows)
- [plaso PowerShell transcript parser](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/powershell_transcript.py)
