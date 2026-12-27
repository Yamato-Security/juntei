# Notepad tab များ { #notepad-tabs }

## ဖိုင်များတွင် မှတ်တမ်းတင်သည့်အရာ { #what-the-files-record }

Microsoft Store app ဖြစ်သော Windows 11 Notepad သည် နောက်ဆုံး ပိတ်ခဲ့စဉ်က ဖွင့်ထားသော tab များကို မသိမ်းရသေးသော စာသားများ အပါအဝင် ပြန်ဖွင့်ပြီး စတင်သည်။ ၎င်းသည် ထို session ကို ၎င်း၏ package folder ထဲရှိ folder နှစ်ခုတွင် သိမ်းထားသည်-

- **`TabState`**: tab တစ်ခုလျှင် `<GUID>.bin` ဖိုင်တစ်ခု။ ဖိုင်မှ ဖွင့်ထားသော tab တွင် ထိုဖိုင်၏ path၊ Notepad က ဖိုင်ကို ဖတ်ခဲ့သည့် သို့မဟုတ် သိမ်းခဲ့သည့်အချိန်က ဖိုင်၏ အရွယ်အစားနှင့် နောက်ဆုံး ရေးသားချိန်၊ encoding နှင့် line ending များ ပါသည်။ tab တိုင်းတွင် selection၊ ဆက်တင်များ (word wrap၊ right-to-left ဖတ်ရှုမှု အစီအစဉ်၊ Unicode control character များနှင့် Markdown ကို ပံ့ပိုးသော version များတွင် formatting) နှင့် စာသား ပါသည်။ Notepad run နေစဉ် ပြောင်းလဲမှုတစ်ခုစီကို စာသားနောက်တွင် edit chunk တစ်ခုအဖြစ် ထပ်ထည့်သည်- ပြောင်းလဲမှု စတင်သည့်နေရာ၊ ဖျက်ခဲ့သော character အရေအတွက်နှင့် ရိုက်ထည့်ခဲ့သော သို့မဟုတ် paste လုပ်ခဲ့သော character များ။ Notepad ပိတ်သည့်အခါ ပြောင်းလဲထားသော စာသားကို စာသားအဟောင်းပေါ်တွင် ထပ်ရေးပြီး chunk များကို ဖယ်ရှားသည်။ tab ဖိုင်၏ ဘေးတွင် Notepad သည် ထို tab အတွက် ပိုသစ်သော selection နှင့် ဆက်တင်များပါသည့် state ဖိုင်ငယ် နှစ်ခု (`<GUID>.0.bin` နှင့် `<GUID>.1.bin`) ကို ထားနိုင်သည်။
- **`WindowState`**: window တစ်ခုလျှင် copy နှစ်ခု၊ `<GUID>.0.bin` နှင့် `<GUID>.1.bin`။ copy တစ်ခုစီတွင် window ၏ tab များကို ၎င်းတို့၏ ID များဖြင့် အစီအစဉ်အတိုင်း စာရင်းပြုထားပြီး active tab နှင့် window ၏ တည်နေရာနှင့် အရွယ်အစား ပါသည်။ Notepad သည် copy များကို အလှည့်ကျ ရေးသောကြောင့် အဟောင်းသည် ပြောင်းလဲမှုတစ်ခုစာ နောက်ကျနေပြီး ပိတ်လိုက်ခါစ tab တစ်ခုကို စာရင်းတွင် ပြနေဆဲ ဖြစ်နိုင်သည်။

Notepad သည် မသိမ်းရသေးသော စာသားကို အခြားမည်သည့်နေရာတွင်မျှ မသိမ်းပါ- untitled tab တွင် ရိုက်ထားသော မှတ်စု သို့မဟုတ် ဘယ်တော့မှ မသိမ်းခဲ့သော ဖိုင်ပြောင်းလဲမှုများသည် ဤဖိုင်များတွင်သာ ရှိသည်။ ဖိုင်များ၏ အစိတ်အပိုင်းတိုင်းသည် CRC32 checksum ဖြင့် ဆုံးသည်။

<span class="evidence-strength">အကောင်းဆုံး ကောက်ချက်:</span> Notepad က ၎င်း၏ session ကို နောက်ဆုံး ရေးခဲ့သည့်အချိန်တွင် ဤအသုံးပြုသူ၏ Notepad တွင် ဤ tab များကို ဤစာသားများနှင့်အတူ ဖွင့်ထားခဲ့ပြီး ဤဖိုင်များကို ၎င်းတွင် ဖွင့်ထားခဲ့သည်။ tab တစ်ခုကို မည်သည့်အချိန်က ဖွင့်ခဲ့သည် သို့မဟုတ် စာသားကို မည်သည့်အချိန်က ရိုက်ခဲ့သည်ကို ဖိုင်များက မဖော်ပြပါ။

## တည်နေရာနှင့် စုဆောင်းခြင်း { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\Packages\Microsoft.WindowsNotepad_8wekyb3d8bbwe\LocalState\TabState\
C:\Users\<user>\AppData\Local\Packages\Microsoft.WindowsNotepad_8wekyb3d8bbwe\LocalState\WindowState\
```

profile တိုင်းအတွက် folder နှစ်ခုလုံးကို စုဆောင်းပါ။ Directory input နှင့် `auto-parse` သည် `TabState` သို့မဟုတ် `WindowState` ဟု အမည်ရှိသော folder ထဲရှိ GUID ဖြင့် အမည်ပေးထားသော ဖိုင်တိုင်း (`<GUID>.bin`၊ `<GUID>.0.bin` နှင့် `<GUID>.1.bin`) ကို ဖတ်ပြီး တူညီသော `LocalState` folder အောက်ရှိ folder နှစ်ခုကို အတူတကွ ဖတ်သည်။ အသုံးပြုသူသည် package folder ရှိရာ profile folder ဖြစ်သည်။

tab တစ်ခုကို ပိတ်သည့်အခါ မသိမ်းရသေးသော စာသားကို သိမ်းမလား မေးပြီးနောက် Notepad သည် ၎င်း၏ ဖိုင်များကို ဖျက်သည်။ ပိတ်ထားသော tab ၏ ဖိုင်သည် `$MFT`၊ USN Journal သို့မဟုတ် unallocated space တွင် ဖျက်ထားသော ဖိုင်အဖြစ် ကျန်နေနိုင်ပြီး WindowState copy အဟောင်းက ၎င်းကို စာရင်းတွင် ပြနေဆဲ ဖြစ်နိုင်သည်။ Notepad ၏ ဆက်တင်များသည် package ၏ `Settings\settings.dat` တွင် ရှိပြီး ဤ command က ၎င်းကို မဖတ်ပါ။ Windows 10 နှင့် ယခင် version များ၏ classic Notepad သည် session မသိမ်းပါ၊ Notepad++ ကဲ့သို့ အခြား editor များသည် ၎င်းတို့၏ session ကို အခြားနေရာတွင် သိမ်းသည်။

## စိစစ်သူများ သတိပြုရန် { #analyst-cautions }

- **နောက်ဆုံး session သာ ရှိသည်။** သိမ်းပြီးသော၊ စွန့်ပစ်ခဲ့သော သို့မဟုတ် ပိတ်ခဲ့သော စာသားသည် ဤဖိုင်များတွင် မရှိတော့ပါ၊ Notepad နောက်ဆုံး ပိတ်ခဲ့စဉ်က စာသားထဲသို့ ရေးထည့်ခဲ့သော edit များလည်း edit တစ်ခုချင်းအဖြစ် မကျန်တော့ပါ။ စမ်းသပ်မှုများတွင် edit chunk များသည် Notepad run နေစဉ်သာ ဖိုင်များထဲတွင် ရှိခဲ့သောကြောင့် run နေသော ကွန်ပျူတာမှ စုဆောင်းထားသော ဖိုင်များတွင် ၎င်းတို့ ပါနိုင်သည်။ Juntei သည် ၎င်းတို့ကို replay လုပ်သောကြောင့် `Text` သည် tab က ပြသခဲ့သည့်အရာ ဖြစ်သည်။
- **ပြောင်းလဲမှု မရှိသော သိမ်းပြီးဖိုင်၏ tab တွင် စာသား မပါပါ။** မကြာသေးမီ Notepad version များသည် ထိုကဲ့သို့ tab အတွက် စာသား၊ အရွယ်အစား သို့မဟုတ် အချိန် မသိမ်းပါ- စာသားသည် ဖိုင်ထဲတွင် ရှိသည်။ 2024 ခုနှစ် version များသည် စာသားနှင့် ဖိုင်၏ SHA-256 ကိုပါ သိမ်းခဲ့သည်။ မသိမ်းရသေးသော ပြောင်းလဲမှုများပါသော tab အတွက် `Text` တွင် ပြောင်းလဲထားသော အကြောင်းအရာ ပါပြီး disk ပေါ်ရှိ ဖိုင်နှင့် ကွဲပြားနိုင်သည်။
- **`FileModified` သည် ဖိုင်၏ အချိန်ဖြစ်ပြီး အသုံးပြုသူ၏ အချိန် မဟုတ်ပါ။** ၎င်းသည် Notepad က ဖိုင်ကို ဖတ်ခဲ့သည့် သို့မဟုတ် နောက်ဆုံး သိမ်းခဲ့သည့်အချိန်က ဖိုင်၏ နောက်ဆုံး ရေးသားချိန်ဖြစ်ပြီး 100 နာနိုစက္ကန့်အထိ တိကျသည်။ disk ပေါ်ရှိ ဖိုင် ပြောင်းလဲသည့်အခါ သိရှိနိုင်ရန် Notepad က ၎င်းကို ထိန်းထားသည်။ မကြာသေးမီ version များသည် tab တွင် မသိမ်းရသေးသော ပြောင်းလဲမှုများ ရှိနေစဉ်သာ ၎င်းကို သိမ်းသည်။ ဖိုင်၏ `$MFT` နောက်ဆုံး ရေးသားချိန် ကွဲပြားနေလျှင် Notepad က ဖတ်ပြီးနောက် ဖိုင် ပြောင်းလဲခဲ့သည်။
- **ဖျက်ထားသော စာသားသည် ပြန်လည်တည်ဆောက်ထားခြင်း ဖြစ်သည်။** `DeletedText` သည် edit chunk များက ဖယ်ရှားခဲ့သော character များကို အစီအစဉ်အတိုင်း စာရင်းပြုသည်- Backspace သို့မဟုတ် Delete ကို ဆက်တိုက် နှိပ်ခြင်းသည် entry တစ်ခု ဖြစ်ပြီး ရွေးထားသော စာသားကို ထပ်ရိုက်ခြင်းသည် နောက်ထပ် entry တစ်ခု ဖြစ်သည်။ ၎င်းတွင် စာလုံးပေါင်းအမှား တိုင်း ပါဝင်ပြီး Notepad နောက်ဆုံး ပိတ်ခဲ့ပြီးနောက် edit များကိုသာ လွှမ်းခြုံသည်။ Markdown tab များတွင် edit chunk မရှိပါ- Notepad သည် ၎င်းတို့၏ စာသားတစ်ခုလုံးကို ပြန်ရေးသည်။
- **Line break များနှင့် တည်နေရာများ။** Notepad သည် tab အတွင်းရှိ line break များကို CR အဖြစ် ထိန်းထားပြီး Juntei သည် ၎င်းတို့ကို LF အဖြစ် ပြသည်။ ဖိုင်၏ ကိုယ်ပိုင် line ending များသည် `LineEndings` တွင် ရှိသည်။ Selection များကို UTF-16 code unit များဖြင့် ရေတွက်ပြီး line break တစ်ခုကို တစ်ခုအဖြစ် ရေတွက်သည်။ စမ်းသပ်မှုများတွင် CR line break သာ ပါသော ဖိုင်တစ်ခုအတွက် `LineEndings` သည် CRLF ဖြစ်ခဲ့သည်။
- **Window သည် ပြောင်းလဲမှုတစ်ခုစာ နောက်ကျနေနိုင်သည်။** လက်ရှိ WindowState copy သည် ပြည့်စုံပြီး ၎င်း၏ CRC32 စစ်ဆေးမှုကို အောင်မြင်သော copy များထဲမှ ပိုသစ်သော copy ဖြစ်သည်။ မည်သည့် window ကမျှ စာရင်းတွင် မပြသော tab တွင် တည်နေရာ မရှိပါ- WindowState ဖိုင်အားလုံးကို စုဆောင်းခဲ့ခြင်း ရှိ/မရှိ စစ်ဆေးပါ။
- **ပျက်စီးမှုရှိလည်း ဖတ်နိုင်သမျှကို ထိန်းထားသည်။** ပြတ်တောက်နေသော သို့မဟုတ် CRC32 စစ်ဆေးမှု မအောင်မြင်သော tab ဖိုင်သည် ပျက်စီးမှုမတိုင်မီ ဖတ်ခဲ့သော value များကို ထိန်းထားပြီး `Problems` က ဘာမှားနေသည်ကို ဖော်ပြသည်။ ပျက်စီးနေသော edit chunk ကို ဖတ်ရသည့်အတိုင်း အသုံးချသည်။ ထိုကဲ့သို့ စာသားကို အခြား ရင်းမြစ်များနှင့် တိုက်ဆိုင်စစ်ဆေးပါ။
- **အသုံးပြုသူကို folder မှ ရယူသည်။** profile ၏ package folder အပြင်ဘက်ရှိ copy တွင် အသုံးပြုသူ မရှိပါ။

## Juntei ဖြင့် ခွဲခြမ်းစိတ်ဖြာခြင်း { #parse-with-juntei }

```text
Usage: juntei parse-file notepad-tabs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Notepad's TabState and WindowState folders
  -f, --file <FILE>      Parse one tab or WindowState file and the files of the same tab or window

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file notepad-tabs -d evidence/ -o notepad-tabs.csv
juntei parse-file notepad-tabs -d evidence/ -t jsonl | jq 'select(.TabStatus == "Unsaved" or .TabStatus == "Modified")'
juntei parse-file notepad-tabs -f LocalState/TabState/a5fe7595-b7c3-4a7a-9c86-a14c41a5812d.bin -t json
```

မူလဖိုင်ပုံစံမှာ CSV ဖြစ်သည်။ `-t csv`၊ `-t json` သို့မဟုတ် `-t jsonl` ပါပြီး `-o` မပါလျှင် record များကို stdout သို့ ရေးသည်။ ရွေးချယ်စရာနှစ်ခုလုံး မပါလျှင် အနှစ်ချုပ်သာ ပြသည်- အသုံးပြုသူအလိုက် Notepad folder များ၊ အမျိုးအစားနှင့် status အလိုက် tab များ၊ WindowState ဖိုင်များနှင့် မသိမ်းရသေးသော စာသားပါသော tab တိုင်းကို ၎င်း၏ စာသား၏ အစပိုင်းနှင့် မသိမ်းရသေးသော edit အရေအတွက်တို့နှင့်အတူ ပြသည်။ ရှိပြီးသား output ကို ထပ်ရေးရန် `-C` ထည့်ပါ။ `-C` ပါသော်လည်း output ကို input ဖိုင်တစ်ခုခုပေါ်သို့ ဘယ်တော့မှ ထပ်မရေးပါ။

`-f` ပါလျှင် Juntei သည် တူညီသော folder ထဲရှိ တူညီသော tab ၏ ဖိုင်များ (သို့မဟုတ် တူညီသော window ၏ အခြား copy) ကိုလည်း ဖတ်သည်၊ ထို့ကြောင့် tab ဖိုင်တစ်ခုသည် ၎င်း၏ state ဖိုင်များကို၊ state ဖိုင်တစ်ခုသည် ၎င်း၏ tab ဖိုင်ကို ယူလာသည်။ export လုပ်ထားသော copy ကဲ့သို့ အခြားအမည်ရှိ ဖိုင်ကို ၎င်း၏ အကြောင်းအရာဖြင့် သိရှိသည်။ 128 MiB ထက်ကြီးသော ဖိုင်များကို မဖတ်ပါ။ ပျက်စီးမှုက run ကို မရပ်တန့်စေပါ- Notepad ၏ ဖိုင် မဟုတ်သော သို့မဟုတ် ဗလာဖြစ်နေသော ဖိုင်ကို မဖတ်ခဲ့သည့်ဖိုင်အဖြစ် စာရင်းပြုပြီး ကျန်အားလုံးသည် ဖတ်နိုင်ခဲ့သမျှကို ထိန်းထားသည်။

## ထုတ်ယူမှု field များ { #output-fields }

tab ဖိုင်တစ်ခုစီ (သို့မဟုတ် tab ဖိုင်မရှိသော state ဖိုင်) သည် `Tab` row တစ်ခု ဖြစ်ပြီး WindowState copy တစ်ခုစီသည် `Window` row တစ်ခု ဖြစ်သည်။ Tab row များသည် ၎င်းတို့၏ window ၏ tab အစီအစဉ်အတိုင်း လိုက်ပြီး Window row များသည် ၎င်းတို့နောက်တွင် လာသည်၊ လက်ရှိ copy က ပထမ။

| Field | အဓိပ္ပာယ်ဖော်ပုံ |
|---|---|
| `RecordType` | `Tab` သို့မဟုတ် `Window`။ |
| `User`, `UserSource` | folder များ ရှိရာ profile နှင့် `ProfilePath`။ profile အပြင်ဘက်ရှိ copy အတွက် ဗလာ။ |
| `TabID` | tab ၏ GUID၊ ၎င်း၏ ဖိုင်အမည်မှ။ |
| `TabType` | `File` (ဖိုင်မှ ဖွင့်ထားသော သို့မဟုတ် ဖိုင်သို့ သိမ်းထားသော) သို့မဟုတ် `Untitled`။ tab ဖိုင်မရှိသော state ဖိုင်အတွက် ဗလာ။ |
| `TabStatus` | `Saved` (မသိမ်းရသေးသော ပြောင်းလဲမှု မရှိသော file tab)၊ `Modified` (မသိမ်းရသေးသော ပြောင်းလဲမှုများပါသော file tab)၊ `Unsaved` (စာသားပါသော untitled tab) သို့မဟုတ် `Empty` (စာသားမပါသော untitled tab)။ Notepad ၏ unsaved flag မတိုင်မီ ဖိုင် ပြတ်နေလျှင် ဗလာ။ |
| `FilePath` | `File` tab ၏ ဖိုင်၊ Notepad ရေးထားသည့်အတိုင်း။ |
| `FileModified` | Notepad က ဖိုင်ကို ဖတ်ခဲ့သည့် သို့မဟုတ် သိမ်းခဲ့သည့်အချိန်က ဖိုင်၏ နောက်ဆုံး ရေးသားချိန် (UTC)။ အထက်ပါ သတိပြုရန်များကို ကြည့်ပါ။ |
| `SavedFileSize` | Notepad က ဖိုင်ကို ဖတ်ခဲ့သည့် သို့မဟုတ် သိမ်းခဲ့သည့်အချိန်က ဖိုင်၏ အရွယ်အစား၊ byte ဖြင့်။ Notepad က အရွယ်အစားနှင့် အချိန် မသိမ်းခဲ့လျှင် ဗလာ။ |
| `FileSHA256` | ဖိုင်၏ SHA-256၊ 2024 ခုနှစ် version များတွင်။ မကြာသေးမီ version များက မသိမ်းပါ။ |
| `Encoding` | `ANSI`၊ `UTF-16LE`၊ `UTF-16BE`၊ `UTF-8 with BOM` သို့မဟုတ် `UTF-8`။ |
| `LineEndings` | `CRLF`၊ `CR` သို့မဟုတ် `LF`၊ Notepad က ဖိုင်အတွက် မှတ်တမ်းတင်ခဲ့သည့်အတိုင်း။ |
| `Text` | မသိမ်းရသေးသော edit များကို replay လုပ်ပြီး line break များကို LF အဖြစ် ပြထားသော tab ၏ စာသား။ စာသားမပါသော သိမ်းပြီး file tab အတွက် ဗလာ။ |
| `UnsavedChunks` | စာသားနောက်ရှိ edit chunk အရေအတွက်- Notepad နောက်ဆုံး ပိတ်ခဲ့ပြီးနောက် edit များ။ |
| `DeletedText` | edit chunk များက ဖယ်ရှားခဲ့သော စာသား၊ ဆက်တိုက် ဖျက်မှုတစ်ခုလျှင် entry တစ်ခု၊ character 65,536 လုံးအထိ။ |
| `SelectionStart`, `SelectionEnd` | selection သို့မဟုတ် cursor တည်နေရာ၊ UTF-16 code unit များဖြင့်။ |
| `WordWrap`, `RightToLeft`, `ShowUnicode` | tab ၏ word wrap၊ right-to-left ဖတ်ရှုမှု အစီအစဉ်နှင့် Unicode control character ဆက်တင်များ။ |
| `Formatting` | `Unformatted`၊ `Markdown` သို့မဟုတ် `Markdown syntax`၊ Markdown ကို ပံ့ပိုးသော version များတွင်။ |
| `Options` | ဆက်တင်များနောက်ရှိ option byte များ၊ hexadecimal ဖြင့်၊ သိမ်းထားသည့်အတိုင်း။ |
| `WindowID` | window ၏ GUID- Tab row တွင် ၎င်း၏ လက်ရှိ copy က tab ကို စာရင်းတွင် ပြသော window။ |
| `TabPosition`, `IsActiveTab` | ထို window ထဲရှိ tab ၏ နေရာ (1 မှ စ) နှင့် ၎င်းသည် active tab ဖြစ်ခဲ့ခြင်း ရှိ/မရှိ။ |
| `TabCount`, `TabOrder` | Window row တွင်- ၎င်း စာရင်းပြုထားသော tab အရေအတွက်နှင့် ၎င်းတို့၏ ID များ အစီအစဉ်အတိုင်း။ |
| `ActiveTabID`, `ActiveTabPosition` | active tab နှင့် ၎င်း၏ နေရာ (1 မှ စ)။ |
| `MissingTabFiles` | window က စာရင်းတွင် ပြသော်လည်း အတူဖတ်ခဲ့သော `TabState` folder ထဲတွင် tab ဖိုင် မရှိသော tab များ၊ ဥပမာ copy အဟောင်းကို ရေးပြီးနောက် ပိတ်ခဲ့သော tab။ |
| `WindowLeft`, `WindowTop`, `WindowRight`, `WindowBottom`, `WindowWidth`, `WindowHeight` | window ၏ တည်နေရာနှင့် အရွယ်အစား၊ pixel ဖြင့်၊ သိမ်းထားသည့်အတိုင်း။ maximize လုပ်ထားသော window သည် -8 ကဲ့သို့ အနုတ် value များမှ စနိုင်သည်။ |
| `Sequence` | state ဖိုင်၏ သို့မဟုတ် WindowState copy ၏ sequence နံပါတ်- အမြင့်ဆုံးသည် အသစ်ဆုံး ဖြစ်သည်။ |
| `IsCurrent` | ဤ WindowState copy သည် tab များ၏ နေရာကို သတ်မှတ်ရန် အသုံးပြုခဲ့သော copy ဟုတ်/မဟုတ်။ |
| `SlackBytes` | WindowState copy ၏ checksum နောက်ရှိ byte များ။ Notepad သည် ဖိုင်များကို မချုံ့သောကြောင့် ၎င်းတို့တွင် tab စာရင်းအဟောင်းများ၏ အစိတ်အပိုင်းများ ပါနိုင်သည်- Juntei သည် ၎င်းတို့ကို ရေတွက်ပြီး decode မလုပ်ပါ။ |
| `SourceFile` | tab ဖိုင်၊ state ဖိုင် သို့မဟုတ် WindowState copy၊ input directory မှ စတင်သော relative path။ |
| `StateFile` | selection နှင့် ဆက်တင်များကို ပြထားသော state ဖိုင်။ ၎င်းတို့သည် tab ဖိုင်မှ လာလျှင် ဗလာ။ |
| `Problems` | မအောင်မြင်သော CRC32 စစ်ဆေးမှုများ၊ ပြတ်နေသော ဖိုင်များနှင့် edit chunk များ၊ အပိုင်းအခြားပြင်ပ value များ၊ tab ဖိုင်၏ အခြား version တစ်ခုနှင့် သက်ဆိုင်သော state ဖိုင်များနှင့် window က စာရင်းတွင် ပြသော်လည်း ဖိုင်မရှိသော tab များ။ မဖျောက်ပါနှင့်။ |

JSON နှင့် JSONL သည် တူညီသော field များကို ထိန်းထားသည်- အရေအတွက်၊ နေရာနှင့် window value များသည် နံပါတ်များ၊ ဆက်တင်များသည် `true` သို့မဟုတ် `false`၊ `DeletedText`၊ `TabOrder`၊ `MissingTabFiles` နှင့် `Problems` သည် စာရင်းများ ဖြစ်ပြီး ဗလာ value များသည် `null` ဖြစ်သည်။

## Timeline အပြုအမူ { #timeline-behavior }

`auto-parse` သည် record များကို `FileAndFolderOpening/NotepadTabs.csv` (သို့မဟုတ် `.json`/`.jsonl`) အဖြစ် သိမ်းဆည်းပြီး ပေါင်းစပ်ထားသော `-j` timeline ထဲသို့ ထည့်သည်။ `super-timeline` သည် tab တစ်ခုစီ၏ `FileModified` မှ `Notepad tab stored file modification` ဟု label တပ်ထားသော event တစ်ခုကို ဖန်တီးပြီး `FilePath` ကို path အဖြစ်၊ အသုံးပြုသူနှင့်အတူ ထားသည်။ tab ဖိုင်များ ကိုယ်တိုင် ရေးသားခံရသည့် အချိန်များသည် ဤ command မှ မဟုတ်ဘဲ `$MFT` ([`parse-ntfs mft`](mft.md)) မှ လာသည်။

## စုံစမ်းစစ်ဆေးမှု ဗျူဟာ { #investigation-strategy }

1. အနှစ်ချုပ်ကို ဖတ်ပါ- မသိမ်းရသေးသော စာသားပါသော tab များနှင့် တစ်ခုစီ၏ အစပိုင်းကို အသုံးပြုသူအလိုက် စာရင်းပြုထားသည်။
2. `Unsaved` နှင့် `Modified` tab များ၏ `Text` ကို ဖတ်ပြီးနောက် Notepad နောက်ဆုံး ပိတ်ခဲ့ပြီးနောက် ဖယ်ရှားခဲ့သည့်အရာအတွက် `DeletedText` ကို ဖတ်ပါ။
3. `FilePath` ကို အသုံးပြုသူက Notepad တွင် ဖွင့်ထားခဲ့သော ဖိုင်စာရင်းအဖြစ် အသုံးပြုပြီး [Jump Lists](jump-lists.md)၊ [LNK ဖြတ်လမ်းများ](lnk.md)၊ [RecentDocs](recentdocs.md) နှင့် `$MFT` တို့နှင့် နှိုင်းယှဉ်ပါ။ `FileModified` ကို ဖိုင်၏ ကိုယ်ပိုင် အချိန်များနှင့် နှိုင်းယှဉ်ပါ။
4. မကြာသေးမီက ပိတ်ခဲ့သော tab အတွက် WindowState copy အဟောင်းနှင့် `MissingTabFiles` ကို ကြည့်ပြီး ဖျက်ထားသော `TabState` ဖိုင်များနှင့် Notepad က ဖိုင်များကို ရေးခဲ့သည့် အချိန်များအတွက် `$MFT` နှင့် USN Journal ကို ကြည့်ပါ။

## စမ်းသပ်ထားသော ဗားရှင်းများ { #tested-versions }

စမ်းသပ်မှုများတွင် Notepad 11.2609 က lab VM ပေါ်ရှိ Windows 11 (build 26300) တွင် ရေးခဲ့ပြီး Notepad run နေစဉ်နှင့် ပိတ်ပြီးနောက် ကူးယူခဲ့သော ဖိုင်များကို အသုံးပြုသည်- encoding တိုင်းဖြင့် CRLF နှင့် LF line ending များပါသော file tab များ (သိမ်းထားသော နှင့် မသိမ်းဘဲ ပြောင်းလဲထားသော)၊ Backspace နှင့် Delete edit များနှင့် ဂျပန်စာ စာကြောင်းတစ်ကြောင်းပါသော untitled tab၊ မသိမ်းဘဲ ပိတ်ခဲ့သော tab၊ Markdown tab နှင့် ဒုတိယ window တစ်ခု။ အများသုံး စမ်းသပ်ဖိုင်များသည် Notepad 11.2504 (ogmini ၏ Notepad-State-Library)၊ right-to-left အာရဗီစာသားပါသော 2024 ခုနှစ် version များနှင့် Markdown ပါသော build 26200 (AbdulRhman Alfaifi ၏ notepad_parser) တို့ကို လွှမ်းခြုံသည်။ synthetic ဖိုင်များနှင့် ပျက်စီးနေသော ဖိုင်များက ကျန်အရာများကို လွှမ်းခြုံသည်။ သီးခြား Python reader တစ်ခုနှင့် notepad_parser တို့သည် တူညီသော value များကို ပေးသည်။ [Parser မှန်ကန်မှု စစ်ဆေးခြင်း](../resources/validation.md#notepad-tabs) ကို ကြည့်ပါ။

## နောက်ထပ် အသေးစိတ်များ { #further-details }

- [ogmini ၏ Notepad-State-Library](https://github.com/ogmini/Notepad-State-Library) နှင့် [Windows Notepad အကြောင်း blog post များ](https://ogmini.github.io/tags.html#Windows-Notepad)
- [AbdulRhman Alfaifi: Exploring Windows Artifacts: Notepad Files](https://u0041.co/posts/articals/exploring-windows-artifacts-notepad-files/) နှင့် [notepad_parser](https://github.com/AbdulRhmanAlfaifi/notepad_parser)
- [Jump Lists](jump-lists.md) နှင့် [LNK ဖြတ်လမ်းများ](lnk.md)- အသုံးပြုသူ ဖွင့်ခဲ့သော ဖိုင်များ၏ အခြား ခြေရာများ
- [$MFT](mft.md)- tab ဖိုင်များ၏ ကိုယ်ပိုင် အချိန်များနှင့် ဖျက်ထားသော tab ဖိုင်များ
