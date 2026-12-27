# Thumbnail ကက်ရှ် { #thumbnail-cache }

## Thumbnail ကက်ရှ်က မှတ်တမ်းတင်ထားသည့်အရာ { #what-the-thumbnail-cache-records }

Explorer သည် ပုံများ၊ ဗီဒီယိုများ၊ စာရွက်စာတမ်းများ၊ ဖိုင်တွဲများနှင့် အခြားဖိုင်များအတွက် ၎င်းပြသသော thumbnail များကို
ထပ်မံ ဖန်တီးရန် မလိုစေရန် အသုံးပြုသူ profile တစ်ခုစီရှိ cache တစ်ခုတွင် သိမ်းဆည်းသည်။ Open နှင့် Save As dialog များနှင့်
shell ထံမှ thumbnail များကို တောင်းသော အခြား program များသည်လည်း ထို cache ကိုပင် အသုံးပြုသည်။ thumbnail တစ်ခုစီကို
Windows ဖန်တီးခဲ့သော ပုံ (BMP၊ JPEG သို့မဟုတ် PNG) အဖြစ် 64-bit cache ID တစ်ခုအောက်တွင် ထိန်းထားသည်။ Windows Search
သည် ၎င်း index လုပ်သော ဖိုင်တိုင်းအတွက် တူညီသော ID ကို သိမ်းဆည်းပြီး (`System.ThumbnailCacheId`) ၎င်းက thumbnail ကို
၎င်း၏ ဖိုင်၏ path နှင့် ချိတ်ဆက်ပေးသည်။

ဖိုင်ကို ဖျက်ပြီး သို့မဟုတ် ရွှေ့ပြီးနောက်၊ သို့မဟုတ် ၎င်းရှိခဲ့သော drive ကို ဖြုတ်ပြီးနောက်တွင်ပင် cache ကို ရှင်းလင်းသည်အထိ
(ဥပမာ Disk Cleanup ၏ *Thumbnails* option ဖြင့်) သို့မဟုတ် Windows က ၎င်းကို ပြန်လည်တည်ဆောက်သည်အထိ thumbnail သည်
cache ထဲတွင် ကျန်ရှိနေသည်။ ၎င်းသည် thumbnail ဖန်တီးခဲ့ချိန်က ဖိုင် မည်သို့ ပုံပေါ်ခဲ့သည်ကို ပြသည်။

| Windows | Format ဗားရှင်း | Cache ဖိုင်များ |
|---|---|---|
| Windows Vista | 20 | `thumbcache_32.db`, `_96`, `_256`, `_1024`, `_sr` |
| Windows 7 | 21 | Windows Vista နှင့် အတူတူ |
| Windows 8 | 30 | `thumbcache_16.db`, `_32`, `_48`, `_96`, `_256`, `_1024`, `_sr`, `_wide`, `_exif` |
| Windows 8.1 | 31 | Windows 8 ၏ ဖိုင်များအပြင် `_1600` နှင့် `_wide_alternate` |
| Windows 10 နှင့် 11 | 32 | `thumbcache_16.db`, `_32`, `_48`, `_96`, `_256`, `_768`, `_1280`, `_1920`, `_2560`, `_sr`, `_wide`, `_exif`, `_wide_alternate`, `_custom_stream` |

နံပါတ်သည် ထိုဖိုင်ရှိ thumbnail များ၏ အကြီးဆုံး အရွယ်အစား ဖြစ်သည်- ၎င်းတို့၏ ရှည်သော ဘက်သည် ထို pixel အရေအတွက်ထက်
မပိုပါ။ `sr`၊ `wide`၊ `exif`၊ `wide_alternate` နှင့် `custom_stream` တို့တွင် ဘာပါသည်ကို Microsoft က မှတ်တမ်းပြုမထားပါ။
ဗားရှင်းတိုင်းတွင် `thumbcache_idx.db` လည်း ရှိသည်- ၎င်းသည် cache ID တစ်ခုစီအတွက် cache ဖိုင်တစ်ခုစီရှိ entry ၏ offset ကို
ဖော်ပြသော index ဖြစ်သည်။ Windows Vista ၏ index သည် thumbnail တစ်ခုစီကို ဖန်တီးခဲ့သော မူရင်းဖိုင်၏ နောက်ဆုံး ပြင်ဆင်ချိန်ကိုလည်း
ထိန်းထားသည်။ ထိုဖိုင်တွဲထဲရှိ `iconcache_*.db` ဖိုင်များတွင် thumbnail များ မဟုတ်ဘဲ icon များ ပါပြီး Juntei သည် ၎င်းတို့ကို
မဖတ်ပါ။

<span class="evidence-strength">အကောင်းဆုံး ကောက်ချက်:</span> အသုံးပြုသူအဖြစ် run နေသော program တစ်ခု (များသောအားဖြင့်
Explorer) သည် ထိုအချိန်က ဤအကြောင်းအရာ ပါရှိခဲ့သော ဖိုင် သို့မဟုတ် ဖိုင်တွဲတစ်ခု၏ thumbnail ကို တောင်းခဲ့သည်။ ၎င်းသည်
မည်သည့်အချိန်က ဖြစ်သည်ကိုလည်းကောင်း၊ entry အများစုအတွက် ဖိုင် မည်သည့်နေရာတွင် ရှိခဲ့သည်ကိုလည်းကောင်း cache က
မှတ်တမ်းမတင်ပါ- Windows Search အညွှန်းက path ကို ပေးနိုင်သည်။

## တည်နေရာများနှင့် စုဆောင်းခြင်း { #locations-and-collection }

```text
%LOCALAPPDATA%\Microsoft\Windows\Explorer\thumbcache_*.db       the cache files
%LOCALAPPDATA%\Microsoft\Windows\Explorer\thumbcache_idx.db     the index
```

profile တိုင်း၏ `Explorer` ဖိုင်တွဲတစ်ခုလုံးကို volume shadow copy များမှပါ စုဆောင်းပါ- ယခင် မိတ္တူတစ်ခုတွင် လက်ရှိဖိုင်များ၌
မရှိတော့သော thumbnail များ ပါနေနိုင်သည်။ thumbnail များကို path များနှင့် ချိတ်ဆက်ရန် Windows Search အညွှန်း
(`Windows.edb`၊ သို့မဟုတ် Windows 11 22H2 နှင့် နောက်ပိုင်းတွင် `Windows.db`) ကိုလည်း တွဲ၍ စုဆောင်းပါ။ အသုံးပြုသူ
sign in ဝင်ထားစဉ် Explorer သည် ဖိုင်များထဲသို့ ရေးသည်။

## စိစစ်သူများ သတိပြုရန် { #analyst-cautions }

- cache များတွင် အချိန် မပါပါ။ Windows Vista ၏ index တွင်သာ အချိန်တစ်ခု ပါပြီး ၎င်းမှာ မူရင်းဖိုင်၏ နောက်ဆုံး ပြင်ဆင်ချိန်
  (`FileModified`) ဖြစ်သည်။ ၎င်းသည် thumbnail ကို ဖန်တီးခဲ့သည့်အချိန်လည်း မဟုတ်၊ ပြသခဲ့သည့်အချိန်လည်း မဟုတ်ပါ။ cache
  ဖိုင်များ၏ `$MFT` နှင့် USN ဂျာနယ် record များက ၎င်းတို့ ပြောင်းလဲခဲ့သည့်အချိန်ကို ပြသည်။
- cache ID သည် ပုံကို မဟုတ်ဘဲ ဖိုင်ကို ဖော်ထုတ်သည်- Windows သည် ဖိုင်တစ်ခု၏ thumbnail အားလုံးကို (အရွယ်အစားတစ်ခုလျှင်
  တစ်ခုစီ) တူညီသော ID ပေးသည်။ ၎င်းသည် ပုံ၏ hash မဟုတ်ပါ။ Windows Search သည် ၎င်းကို index လုပ်ထားသော ဖိုင်အတွက်
  သိမ်းဆည်းသောကြောင့် တစ်ခါမျှ index မလုပ်ခံရသော ဖိုင်၏ thumbnail ကို ဤနည်းဖြင့် path နှင့် မချိတ်ဆက်နိုင်ပါ။
- `Identifier` သည် များသောအားဖြင့် ရှေ့ရှိ သုညများ မပါသော စာလုံးအသေး hexadecimal ဖြင့် ရေးထားသည့် cache ID ဖြစ်သည်။
  item အချို့အတွက် Windows သည် အခြားအရာကို ရေးသည်- drive တစ်ခု (`C:\`)၊ shell ဖိုင်တွဲတစ်ခု၏ class identifier
  (`::{645FF040-5081-101B-9F08-00AA002F954E}` သည် Recycle Bin ဖြစ်သည်)၊ သို့မဟုတ် volume ၏ label၊ ၎င်း၏ serial
  number နှင့် ဖိုင်၏ NTFS file reference number တို့ကို hexadecimal ဖြင့် `?` ခြား၍ ရေးထားခြင်း
  (`?180b1e67?1000000006353` သည် label မရှိဘဲ serial number 180B-1E67 ရှိသော volume ပေါ်ရှိ sequence number 1 ပါသော
  MFT entry 0x6353 ဖြစ်သည်)။ Windows 8 နှင့် နောက်ပိုင်းသည် removable drive များနှင့် network share များပေါ်ရှိ ဖိုင်များ
  အတွက်နှင့် ဖျက်ထားသော ဖိုင်အချို့အတွက် ဖိုင်အမည် သို့မဟုတ် UNC path ကိုလည်း ရေးနိုင်ကြောင်း Yogesh Khatri က
  တွေ့ရှိခဲ့သည်။ Windows Search တွင် ဘာမျှ မရှိသည့်အခါတွင်ပင် ဤ identifier များသည် သဲလွန်စများ ဖြစ်သည်။
- `HeaderChecksum` နှင့် `DataChecksum` တို့သည် Windows ရေးခဲ့သော CRC-64 checksum များ ဖြစ်သည်။ `invalid` ဆိုသည်မှာ
  Windows ရေးပြီးနောက် entry ပျက်စီးခဲ့ခြင်း သို့မဟုတ် ပြောင်းလဲခံရခြင်း ဖြစ်သည်။ 1,024 byte ထက် ရှည်သော data အတွက်
  Windows ၏ checksum သည် ပထမ 1,024 byte နှင့် ၎င်းနောက်ပိုင်း 400 byte တိုင်းမှ 4 byte ကိုသာ ခြုံငုံသောကြောင့် `valid`
  သည် byte တိုင်း မပြောင်းလဲကြောင်း မသက်သေပြပါ။ `SHA256` သည် ပုံတစ်ခုလုံးကို ခြုံငုံသည်။
- `Width` နှင့် `Height` တို့သည် ပုံကိုယ်တိုင်မှ လာသည်။ Windows 8 မှစ၍ `StoredWidth` နှင့် `StoredHeight` တို့သည်
  entry ၏ header တွင် ဖော်ပြထားသည့် တန်ဖိုးများ ဖြစ်သည်။ စမ်းသပ်ခဲ့သော Windows ရေးသည့် cache တိုင်းတွင် ၎င်းတို့
  တူညီသည်။
- index က entry ကို မညွှန်ပြသည့်အခါ `InIndex` သည် `false` ဖြစ်သည်- ဥပမာ ဖိုင်ထဲတွင် ကျန်ရစ်ခဲ့သော thumbnail ၏ ယခင်
  မိတ္တူ၊ သို့မဟုတ် cache ဖိုင်နှင့် မတူသော အချိန်တွင် ကူးယူထားသော index။ `Cache` မပါသော row သည် ၎င်း၏ cache entry
  များကို မဖတ်ခဲ့ရသော index entry ဖြစ်သည်- cache ဖိုင်များကို မစုဆောင်းခဲ့ခြင်း၊ သို့မဟုတ် ၎င်းတို့တွင် thumbnail
  မရှိတော့ခြင်း ဖြစ်သည်။
- carve လုပ်ထားသော entry များ (`Carved` သည် `true`) ကို cache ဖိုင်၏ free space တွင် သို့မဟုတ် ပျက်စီးမှုနောက်တွင်
  တွေ့ရှိခဲ့ခြင်း ဖြစ်သည်- Windows မသုံးတော့သော thumbnail များ ဖြစ်သည်။ စမ်းသပ်ခဲ့သော Windows ရေးသည့် cache များတွင်
  တစ်ခုမျှ မပါခဲ့ပါ။
- Windows 8.1 နှင့် နောက်ပိုင်းသည် မူရင်းပုံ၏ အရွယ်အစားကို မကြာခဏ ထိန်းထားသော `IndexFlags` value များကို ရေးသော်လည်း
  (900 × 600 ပုံအတွက် `0x0000000000384258`) ယုံကြည်စိတ်ချရခြင်း မရှိပါ။ Juntei သည် ၎င်းတို့ကို ရေးထားသည့်အတိုင်း
  ပြသည်။

## Juntei ဖြင့် ခွဲခြမ်းစိတ်ဖြာခြင်း { #parse-with-juntei }

```text
Usage: juntei parse-file thumbcache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find thumbcache_*.db files
  -f, --file <FILE>      Parse one cache file (with the thumbcache_idx.db beside it) or an index

Output:
  -o, --output <FILE>       Save one record per entry
  -t, --output-type <TYPE>  csv, json, or jsonl
  -x, --extract <DIR>       Save each cached image, a folder per cache file
  -C, --clobber             Overwrite existing output and images
```

```bash
juntei parse-file thumbcache -d evidence/ -o thumbcache.csv --extract thumbnails/
juntei parse-file thumbcache -f Explorer/thumbcache_256.db -t jsonl
juntei parse-file thumbcache -d evidence/ -t jsonl | jq 'select((.Identifier // "") | test("[?:]"))'
```

မူလဖိုင်ပုံစံမှာ CSV ဖြစ်သည်။ `-t csv`၊ `-t json` သို့မဟုတ် `-t jsonl` ပါပြီး `-o` မပါလျှင် record များကို stdout သို့
ရေးသည်။ ရွေးချယ်စရာနှစ်ခုလုံး မပါလျှင် အနှစ်ချုပ်သာ ပြသည်- ဖတ်ခဲ့သော cache ဖိုင်များနှင့် index များ၊ ပုံ data ပါသော
entry များနှင့် carve လုပ်ထားသော entry များ၊ cache entry မပါသော index entry များ၊ checksum မကိုက်ညီသော entry များနှင့်
အသုံးပြုသူအလိုက် entry များ။ `-C` ပါသော်လည်း output ကို input ဖိုင်တစ်ခုခုပေါ်သို့ ဘယ်တော့မှ ထပ်မရေးပါ။

`-d` ဖြင့်ဆိုလျှင် Juntei သည် `thumbcache_*.db` အမည်ရှိ ဖိုင်များကို ဖိုင်တွဲတစ်ခုချင်းစီ ဖတ်ပြီး ဖိုင်တွဲတစ်ခုစီ၏ cache
ဖိုင်များကို ၎င်း၏ `thumbcache_idx.db` နှင့် တွဲသည်။ thumbnail cache ၏ အမည်ရှိသော်လည်း thumbnail cache မဟုတ်သော
ဖိုင်ကို အနှစ်ချုပ်တွင် ရေတွက်ပြီး ကျော်သွားသည်။ `-f` ဖြင့်ဆိုလျှင် Juntei သည် ဖိုင်အမည် မည်သို့ပင် ဖြစ်စေ ထိုဖိုင်ကို
ဖတ်ပြီး cache ဖိုင်ကို ၎င်းဘေးရှိ `thumbcache_idx.db` (ရှိလျှင်) နှင့်အတူ ဖတ်သည်။

ပျက်စီးမှုက run ကို မရပ်တန့်စေပါ။ Juntei သည် entry များကို ပထမ entry မှ စ၍ လိုက်သည်။ entry တစ်ခုကို ဆက်လိုက်၍
မရသည့်နေရာတွင် ဖိုင်၏ ကျန်အပိုင်း၌ header checksum ကိုက်ညီသော entry များကို ရှာပြီး free space ကိုလည်း ထိုနည်းအတိုင်း
ရှာသည်။ ဖြတ်တောက်ခံထားရသော entry၊ ဖိုင်တွင် ရှိသည်ထက် byte ပိုများသည်ဟု ဆိုထားသော entry၊ သို့မဟုတ် entry ၏ အဆုံးကို
ကျော်လွန်နေသော identifier သို့မဟုတ် ပုံ ပါသော entry သည် ဖတ်နိုင်သမျှကို ထိန်းထားပြီး `Problems` က ဘာမှားနေသည်ကို
ဖော်ပြသည်။ 4 GiB ထက် ကြီးသော cache ဖိုင်များ၊ 64 MiB ထက် ကြီးသော index များနှင့် Windows 8 ၏ pre-release cache များ
(version 26 နှင့် 28) ကို မဖတ်ပါ။

### ပုံများ { #images }

`--extract` သည် ပုံ data ပါသော cache ဖိုင်တစ်ခုစီအတွက် ဖိုင်တွဲတစ်ခု `<DIR>/<user>/<cache file>/` ကို ဖန်တီးသည်။ path
တွင် အသုံးပြုသူ အမည် မပါလျှင် `<DIR>/<cache file>/` ဖြစ်သည်။ cache ဖိုင်နှစ်ခုသည် ဖိုင်တွဲတစ်ခုတည်းကို မျှဝေရမည့်အခါ
(ဥပမာ cache ဖိုင်တစ်ခုနှင့် volume shadow copy မှ ၎င်း၏ မိတ္တူ) ဒုတိယ ဖိုင်တွဲကို နံပါတ်တပ်သည်
(`thumbcache_256.db_2`)။ ပုံတစ်ခုစီကို Windows သိမ်းဆည်းခဲ့သည့်အတိုင်း သိမ်းဆည်းပြီး ၎င်း၏ cache ဖိုင်နှင့်
`EntryIndex` ကို အစွဲပြု၍ အမည်ပေးသည်- `thumbcache_256.db_0007.jpg`။ extension သည် ၎င်း၏ type အလိုက် `.bmp`၊
`.jpg` သို့မဟုတ် `.png` ဖြစ်ပြီး data သည် Juntei သိရှိသော ပုံ မဟုတ်လျှင် `.bin` ဖြစ်သည်။ data မပါသော entry များအတွက်
ဘာမျှ မသိမ်းဆည်းပါ။ `-C` မပါလျှင် ရှိပြီးသား ပုံကို အစားမထိုးဘဲ ၎င်း၏ entry ၏ `Problems` တွင် ထိုအကြောင်းကို
ဖော်ပြသည်။ cache ဖိုင်များကိုယ်တိုင်ကိုမူ `-C` ပါသော်လည်း ဘယ်တော့မှ အစားမထိုးပါ။

## ထုတ်ယူမှု field များ { #output-fields }

| Field | အဓိပ္ပာယ် |
|---|---|
| `SourceFile` | cache ဖိုင်၊ သို့မဟုတ် cache entry မပါသော index entry အတွက် `thumbcache_idx.db`၊ input directory မှ စတင်သော relative path ဖြင့် (`-f` ဖြင့်ဆိုလျှင် ၎င်း၏ အမည်)။ |
| `User` | ဖိုင် ရှိနေသော profile ဖိုင်တွဲ၏ အသုံးပြုသူ၊ ဖိုင်၏ path မှ ရယူသည်။ |
| `Cache` | entry ရှိနေသော cache၊ ၎င်း၏ ဖိုင် header မှ ရယူသည်- `16` မှ `2560`၊ `sr`၊ `wide`၊ `exif`၊ `wide_alternate` သို့မဟုတ် `custom_stream` (ဗားရှင်းက အမည်မပေးထားသော type အတွက် `type 14`)။ index entry အတွက် ဗလာ။ |
| `EntryIndex` | ဖိုင်ထဲရှိ entry ၏ နံပါတ်၊ ဖိုင်ထဲရှိ အစီအစဉ်အတိုင်း 0 မှ စ၍ ရေတွက်ပြီး ၎င်း၏ ပုံအမည်ထဲရှိ နံပါတ်နှင့် တူသည်။ |
| `CacheID` | cache ID၊ hexadecimal ဂဏန်း 16 လုံး။ [Thumbnail တစ်ခုကို ၎င်း၏ ဖိုင်နှင့် ချိတ်ဆက်ခြင်း](#link-a-thumbnail-to-its-file) ကို ကြည့်ပါ။ |
| `Identifier` | entry ၏ identifier string။ အထက်ပါ သတိပြုရန်အချက်များကို ကြည့်ပါ။ |
| `ImageType` | data ၏ signature မှ ရယူသော `BMP`၊ `JPEG` သို့မဟုတ် `PNG`၊ သို့မဟုတ် `unknown`။ entry တွင် data မပါလျှင် ဗလာ။ |
| `Width`, `Height` | ပုံ၏ အရွယ်အစား pixel ဖြင့်၊ ၎င်း၏ header မှ ရယူသည်။ |
| `DataSize` | entry ၏ header တွင် ဖော်ပြထားသည့်အတိုင်း ပုံ data ၏ အရွယ်အစား byte ဖြင့်။ thumbnail မပါသော entry အတွက် 0။ |
| `SHA256` | ပုံ data ၏ SHA-256။ |
| `ImageFile` | `--extract` ဖြင့်: သိမ်းဆည်းထားသော ပုံ။ |
| `FileModified` | Windows Vista: thumbnail ကို ဖန်တီးခဲ့သော မူရင်းဖိုင်၏ နောက်ဆုံး ပြင်ဆင်ချိန်၊ index မှ ရယူသည် (UTC)။ |
| `InIndex` | index က ဤ entry ကို ညွှန်ပြလျှင် `true`၊ မညွှန်ပြလျှင် `false` နှင့် cache ဖိုင်ဘေးတွင် တူညီသော ဗားရှင်း၏ index ကို မဖတ်ခဲ့ရလျှင် ဗလာ။ |
| `IndexCaches` | cache ID အတွက် index က အမည်ဖော်ပြထားသော cache များ၊ `; ` ဖြင့် ဆက်ထားသည်။ |
| `IndexFlags` | cache ID ၏ index entry ၏ flag များ၊ ရေးထားသည့်အတိုင်း hexadecimal ဖြင့်။ |
| `HeaderChecksum`, `DataChecksum` | `valid` သို့မဟုတ် `invalid`: entry ၏ CRC-64 checksum များ ကိုက်ညီခြင်း ရှိ/မရှိ။ data ကို ဖတ်၍ မရခဲ့လျှင် `DataChecksum` သည် ဗလာ ဖြစ်သည်။ |
| `Extension` | Windows Vista: entry က ထိန်းထားသော ဖိုင် extension။ |
| `StoredWidth`, `StoredHeight` | Windows 8 နှင့် နောက်ပိုင်း: entry ၏ header ရှိ thumbnail ၏ အရွယ်အစား။ |
| `FormatVersion`, `WrittenBy` | format ဗားရှင်းနှင့် ၎င်းကို ရေးသော Windows ဗားရှင်းများ- `Windows Vista`၊ `Windows 7`၊ `Windows 8`၊ `Windows 8.1` သို့မဟုတ် `Windows 10 or 11`။ |
| `Offset` | cache ဖိုင်ထဲတွင် entry စတင်သည့်နေရာ၊ သို့မဟုတ် index ထဲတွင် index entry စတင်သည့်နေရာ။ |
| `Carved` | free space တွင် သို့မဟုတ် ပျက်စီးမှုနောက်တွင် တွေ့ရှိခဲ့သော entry အတွက် `true`။ |
| `Problems` | ပျက်စီးမှု: ဖြတ်တောက်ခံထားရသော entry၊ ၎င်း၏ entry ကို ကျော်လွန်နေသော identifier သို့မဟုတ် ပုံ၊ entry တွင် မရှိနိုင်သော အရွယ်အစားများ၊ သိမ်းဆည်း၍ မရခဲ့သော ပုံ၊ ၎င်း၏ cache ID ပါသော entry မရှိသည့် cache ဖိုင်ထဲရှိ offset တစ်ခုကို ညွှန်ပြနေသော index entry။ မဖျောက်ပါနှင့်။ |

JSON နှင့် JSONL တွင် တူညီသော field များ ပါရှိပြီး ဂဏန်းများနှင့် boolean များကို ၎င်းတို့၏ type အတိုင်း ဖော်ပြကာ entry
တွင် မရှိသော value များအတွက် `null` ကို သုံးပြီး `IndexCaches` နှင့် `Problems` ကို list အဖြစ် ထားသည်။ နောက်ဆုံး
entry နောက်ရှိ data သို့မဟုတ် ၎င်းထဲတွင် ရှိသည်ထက် entry ပိုများသည်ဟု header က ရေတွက်ထားသော index ကဲ့သို့ မည်သည့်
entry တစ်ခုတည်းနှင့်မျှ မသက်ဆိုင်သော ပျက်စီးမှုကို run ၏ message များတွင် ဖော်ပြသည်။

## Thumbnail တစ်ခုကို ၎င်း၏ ဖိုင်နှင့် ချိတ်ဆက်ခြင်း { #link-a-thumbnail-to-its-file }

Windows Search အညွှန်းသည် item တစ်ခုစီ၏ property များထဲတွင် `System_ThumbnailCacheId` ကို ထိန်းထားသည်- CSV output
၏ `OtherProperties` တွင်နှင့် JSON နှင့် JSONL ၏ `Properties` တွင် ဖြစ်သည်။ `parse-ese windows-search`
(`Windows.edb`) နှင့် `parse-sqlite windows-search` (Windows 11 22H2 နှင့် နောက်ပိုင်း၏ `Windows.db`) နှစ်ခုလုံးသည်
၎င်းကို decimal နံပါတ်အဖြစ် ပြသည်။ ၎င်းကို ဂဏန်း 16 လုံးပါသော hexadecimal ဖြင့် ရေးလျှင် `CacheID` ဖြစ်သည်။ ဤ
script သည် thumbnail ရှိသော index လုပ်ထားသည့် item တိုင်း၏ path ကို ၎င်းကို ထိန်းထားသော cache နှင့်အတူ print
ထုတ်သည်-

```bash
juntei parse-file thumbcache -d evidence/ -t jsonl > thumbcache.jsonl
juntei parse-ese windows-search -d evidence/ -t jsonl > search.jsonl
python3 link-thumbnails.py thumbcache.jsonl search.jsonl
```

```python
import json, sys

thumbs = {}
for line in open(sys.argv[1], encoding="utf-8"):
    row = json.loads(line)
    thumbs.setdefault(row["CacheID"], []).append(row)

for line in open(sys.argv[2], encoding="utf-8"):
    item = json.loads(line)
    for prop in item.get("Properties") or []:
        if prop["Name"] == "System_ThumbnailCacheId" and isinstance(prop["Value"], int):
            cache_id = f"{prop['Value']:016X}"
            for row in thumbs.get(cache_id, []):
                print(item["ItemPath"], cache_id, row["Cache"], row["SourceFile"], sep="\t")
```

cache ID သည် အညွှန်းထဲတွင် မရှိသော thumbnail ကိုလည်း volume shadow copy မှ အညွှန်း၏ ယခင် မိတ္တူဖြင့်၊ ၎င်း၏
`Identifier` ဖြင့် သို့မဟုတ် မျက်စိဖြင့် ကြည့်၍ ကိုက်ညှိနိုင်သေးသည်။

## Timeline အပြုအမူ { #timeline-behavior }

`auto-parse` သည် entry များကို `FileExistence/Thumbcache.csv` (သို့မဟုတ် `.json`/`.jsonl`) အဖြစ် သိမ်းဆည်းပြီး
ပေါင်းစပ်ထားသော `-j` timeline ထဲသို့ ထည့်သည်။ ၎င်းသည် ပုံများကို မသိမ်းဆည်းပါ- ၎င်းတို့ကို ရရန် စုဆောင်းထားသော
ဖိုင်တွဲများပေါ်တွင် `parse-file thumbcache --extract` ကို run ပါ။ Disk image များမှဆိုလျှင် cache ဖိုင်များနှင့်
index များကို ကူးယူသည်။ `-Z` ဖြင့်ဆိုလျှင် Windows Vista ၏ `FileModified` အချိန်များကို ၎င်း၏ offset ဖြင့် ပြသည်။

`super-timeline` သည် Windows Vista ၏ `FileModified` အချိန်တစ်ခုစီမှ event တစ်ခုကို
`Thumbnail source file last modified (Windows Vista thumbnail index)` အဖြစ် cache ID၊ cache နှင့် ပုံ၏ အသေးစိတ်များနှင့်အတူ
ဖန်တီးသည်။ thumbnail ကို ထိန်းထားသော cache တိုင်းက row တစ်ခုစီ ထုတ်ပေးသောကြောင့် တူညီသော အချိန်ရှိ event တစ်ခုစီ
ဖြစ်လာသည်။ Windows 7 နှင့် နောက်ပိုင်း၏ cache များတွင် အချိန် မပါသောကြောင့် `super-timeline` သည် ၎င်းတို့မှ event
မဖန်တီးပါ။

## စုံစမ်းစစ်ဆေးမှု ဗျူဟာ { #investigation-strategy }

1. `--extract` ဖြင့် ပုံများကို သိမ်းဆည်းပြီး ကြည့်ရှုပါ- ပုံများ၊ စာရွက်စာတမ်းများ၊ ဖိုင်တွဲ preview များနှင့် ဗီဒီယို frame
   များသည် နောက်ပိုင်းတွင် ဖျက်လိုက်ပြီးသော အကြောင်းအရာကို ပြနိုင်သည်။
2. အထက်ပါအတိုင်း Windows Search အညွှန်းဖြင့် cache ID များကို path များနှင့် ချိတ်ဆက်ပါ။ မချိတ်ဆက်နိုင်သော entry များ၏
   `Identifier` ကို ကြည့်ပါ- drive များ၊ volume များ၊ removable media နှင့် network path များသည် ကွန်ပျူတာ၏ ကိုယ်ပိုင်
   disk များ ပြင်ပရှိ ဖိုင်များကို ညွှန်ပြသည်။
3. `SHA256` value များကို အသုံးပြုသူများအကြား၊ ကွန်ပျူတာများအကြားနှင့် အခြားနေရာတွင် တွေ့ရှိသော ပုံများနှင့် နှိုင်းယှဉ်ပါ-
   profile နှစ်ခုတွင် တူညီသော thumbnail ရှိခြင်းက အသုံးပြုသူ နှစ်ဦးစလုံး တူညီသော ပုံကို မြင်ခဲ့ကြောင်း ညွှန်ပြသည်။
4. thumbnail များကို မည်သည့်အချိန်တွင် ရေးခဲ့သည်ကို ကျဉ်းမြောင်းစေရန် cache ဖိုင်များ၏ `$MFT` အချိန်များနှင့် USN ဂျာနယ်
   record များ၊ volume shadow copy များထဲရှိ ၎င်းတို့၏ မိတ္တူများကို အသုံးပြုပါ။

## စမ်းသပ်ထားသော ဗားရှင်းများ { #tested-versions }

စမ်းသပ်မှုများတွင် DFIR Artifact Museum ၏ အများသုံး Windows 11 cache များနှင့် ထိုကွန်ပျူတာ၏ Windows Search database
(cache ID ဖြင့် ချိတ်ဆက်မှု 7 ခု)၊ စမ်းသပ်မှုအတွက် ပြုလုပ်ထားသော ပုံများအတွက် lab VM ပေါ်ရှိ Windows 11 version 26H2
(build 26300) က ရေးခဲ့ပြီး ၎င်းတို့၏ cache ID များကို Windows က ၎င်း၏ thumbnail API နှင့် Windows Search property
မှတစ်ဆင့် ဖော်ပြခဲ့သော cache များနှင့် ပျက်စီးနေသော ဖိုင်များ ပါဝင်သည့် format ဗားရှင်းတိုင်း၏ synthetic cache များကို
အသုံးပြုသည်။ fox-it ၏ dissect.thumbcache ၏ Windows Vista၊ 7၊ 8.1၊ 10 နှင့် 11 test cache များ၊ Greendale specimens ၏
Windows 7 cache များနှင့် DFIR Artifact Museum ၏ Windows 10 cache များကိုလည်း ဖတ်ပြီး နှိုင်းယှဉ်ခဲ့သော်လည်း
၎င်းတို့သည် စမ်းသပ်မှုများ၏ အစိတ်အပိုင်း မဟုတ်ပါ။ Windows 8 ရေးခဲ့သော cache များ (version 30) ကို မရရှိခဲ့ပါ-
ထိုဗားရှင်းသည် ထုတ်ပြန်ထားသော layout အတိုင်း ဖြစ်သည်။
[Parser မှန်ကန်မှု စစ်ဆေးခြင်း](../resources/validation.md#thumbnail-caches) ကို ကြည့်ပါ။

## နောက်ထပ် အသေးစိတ်များ { #further-details }

- [Windows Search အညွှန်း](windows-search.md)- thumbnail များ ပိုင်ဆိုင်သော ဖိုင်များ၏ path များ
- [အမှိုက်ပုံး (Recycle Bin)](recycle-bin.md)၊ [$MFT](mft.md) နှင့် [USN ဂျာနယ်](usn-journal.md)- ထိုဖိုင်များ ရှိနေဆဲ
  ဟုတ်မဟုတ်
- [libwtcdb: Windows Explorer thumbnail cache database format](https://github.com/libyal/libwtcdb/blob/main/documentation/Windows%20Explorer%20Thumbnail%20Cache%20database%20format.asciidoc)
- [Thumbcache Viewer](https://github.com/thumbcacheviewer/thumbcacheviewer)
- [dissect.thumbcache](https://github.com/fox-it/dissect.thumbcache)
- [Velociraptor artifact exchange: Windows.Forensics.ThumbCache](https://github.com/Velocidex/velociraptor-docs/blob/master/content/exchange/artifacts/ThumbCache.yaml)
