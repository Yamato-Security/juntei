# CryptnetUrlCache { #cryptneturlcache }

## Cache တွင် မှတ်တမ်းတင်သည့်အရာ { #what-the-cache-records }

CryptoAPI သည် URL ဖြင့် download လုပ်သမျှကို disk ပေါ်ရှိ cache တစ်ခုတွင် သိမ်းထားသည်- certificate revocation list
(CRL) များ၊ OCSP response များ၊ issuer certificate များနှင့် Windows Update ၏ certificate trust list များ။ account
တစ်ခုစီတွင် ကိုယ်ပိုင် cache ရှိသည်။ `certutil -urlcache` သည်လည်း ဤ cache ကိုပင် အသုံးပြုသောကြောင့် တိုက်ခိုက်သူက
`certutil -urlcache -f <URL> <file>` ဖြင့် download လုပ်ခဲ့သော ဖိုင်သည် သိမ်းဆည်းခဲ့သည့် path တွင်သာမက ဤ cache ထဲတွင်လည်း
၎င်းလာခဲ့သော URL အောက်၌ ကျန်ရှိနေသည်။

entry တစ်ခုစီသည် အမည်တူ ဖိုင်နှစ်ခု ဖြစ်သည်-

- **`MetaData\<name>`**: 116 byte header တစ်ခု၊ ထို့နောက် UTF-16LE ဖြင့် URL နှင့် server ၏ ETag။ header တွင်
  နောက်ဆုံး sync အချိန်၊ content အရွယ်အစားနှင့် Microsoft က `wincrypt.h` တွင် မှတ်တမ်းပြုထားသော structure သုံးခု
  ပါဝင်သည်- `CRYPTNET_URL_CACHE_PRE_FETCH_INFO` (object type၊ pre-fetch status နှင့် CRL သို့မဟုတ် OCSP response ၏
  this-update နှင့် next-update အချိန်များ)၊
  `CRYPTNET_URL_CACHE_FLUSH_INFO` (entry ကို ဖယ်ရှားနိုင်သည့် အချိန်) နှင့်
  `CRYPTNET_URL_CACHE_RESPONSE_INFO` (HTTP Last-Modified အချိန်၊ max-age နှင့် ETag)။
- **`Content\<name>`**: download လုပ်ခဲ့သော byte များ၊ ပြောင်းလဲခြင်း မရှိဘဲ။

အမည်သည် UTF-16LE ဖြင့် URL ၏ စာလုံးအကြီး MD5 ဖြစ်သည်။ OCSP response ၏ အမည်တွင် ရှေ့၌ hash နောက်တစ်ခု ပါသည်-
`<hash>_<MD5 of the URL>`။

<span class="evidence-strength">အကောင်းဆုံး ကောက်ချက်:</span> cache ပိုင်ရှင် account အဖြစ် run နေသော process တစ်ခုသည်
နောက်ဆုံး sync အချိန်တွင် URL ကို download လုပ်ခဲ့သည်၊ သို့မဟုတ် cache ထဲရှိ မိတ္တူ မပြောင်းလဲသေးကြောင်း စစ်ဆေးခဲ့သည်။
Content ဖိုင်သည် server က ပြန်ပေးခဲ့သည့်အရာ ဖြစ်သည်။ မည်သည့် ပရိုဂရမ်က request လုပ်ခဲ့သည်ကို cache က မှတ်တမ်းမတင်ပါ။

## တည်နေရာနှင့် စုဆောင်းခြင်း { #location-and-collection }

```text
C:\Users\<user>\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Users\<user>\AppData\Local\Packages\<package>\AC\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\System32\config\systemprofile\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\SysWOW64\config\systemprofile\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\ServiceProfiles\LocalService\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\ServiceProfiles\NetworkService\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
```

`Packages` path သည် Microsoft Store app သို့မဟုတ် built-in app အတွက် app container တစ်ခု၏ cache ဖြစ်သည်။ cache တိုင်း၏
subfolder နှစ်ခုလုံးကို စုဆောင်းပါ။ MetaData ဖိုင်များတစ်ခုတည်းဖြင့် URL များနှင့် အချိန်များကို ရသော်လည်း download လုပ်ခဲ့သော
content ကို မရပါ။ Directory input နှင့် `auto-parse` သည် `CryptnetUrlCache` ဖိုင်တွဲတိုင်းကို ရှာဖွေပြီး အခြားအမည်ဖြင့်
ကူးယူထားသော ဖိုင်တွဲတွင် `MetaData` သို့မဟုတ် `Content` subfolder များ ရှိလျှင် ၎င်းကိုလည်း ဖတ်သည်။ Kumade သည် SYSTEM
နှင့် service account များ၏ cache များ အပါအဝင် profile တိုင်း၏ `AppData\LocalLow` cache ကို မူလအတိုင်း စုဆောင်းသည်။

## စိစစ်သူများ သတိပြုရန် { #analyst-cautions }

- **entry အများစုသည် Windows ကိုယ်တိုင်၏ certificate စစ်ဆေးမှုများ ဖြစ်သည်။** CRL များ၊ OCSP response များ၊ issuer
  certificate များနှင့် `ctldl.windowsupdate.com` မှ trust list CAB များသည် ကွန်ပျူတာတိုင်းတွင် ပေါ်လာသည်။ content
  သည် certificate ဒေတာ မဟုတ်သော download များကို ဦးစွာ ကြည့်ပါ။ အနှစ်ချုပ်တွင် ၎င်းတို့ကို စာရင်းပြုစုပြသည်- ASN.1
  (DER)၊ PEM နှင့် ဗလာ content များနှင့် trust list object type များ၏ CAB များမှလွဲ၍ အားလုံး။
- **နောက်ဆုံး sync ကိုသာ ထိန်းထားသည်။** တူညီသော URL ကို ထပ်မံ download လုပ်လျှင် entry ကို အစားထိုးသွားသောကြောင့်
  နောက်ဆုံး sync အချိန်သည် ပထမဆုံး မဟုတ်ဘဲ နောက်ဆုံး download သို့မဟုတ် revalidation ဖြစ်သည်။ query string
  မတူလျှင် URL မတူဘဲ entry လည်း မတူပါ။
- **account သည် cache ၏ account ဖြစ်ပြီး အသုံးပြုသူ၏ လုပ်ဆောင်ချက် မဟုတ်ပါ။** အသုံးပြုသူတစ်ဦး run သော `certutil`
  သည် ထိုအသုံးပြုသူ၏ cache သို့ ရေးသည်။ ဥပမာ service သို့မဟုတ် scheduled task မှ SYSTEM အဖြစ် run လျှင်
  `systemprofile` သို့ ရေးသည်။ LocalService သို့မဟုတ် NetworkService အဖြစ် run သော service များသည် ၎င်းတို့၏ cache
  သို့ ရေးသည်။ Juntei သည် account ကို `Profile` တွင်လည်းကောင်း၊ app container ၏ package ကို `Package` တွင်လည်းကောင်း
  ထည့်သည်။
- **entry များကို ဖျက်နိုင်သည်။** `certutil -urlcache <URL> delete` သည် entry တစ်ခုကို ဖယ်ရှားပြီး
  `certutil -urlcache * delete` သည် အားလုံးကို ဖယ်ရှားသည်။ Windows သည် ဗလာ entry ပင်ဖြစ်စေ entry တိုင်း၏ Content
  ဖိုင်ကို ရေးသောကြောင့် ၎င်း၏ Content ဖိုင် မပါသော MetaData ဖိုင်တစ်ခုသည် content ကို နောက်ပိုင်းတွင် (လက်ဖြင့်
  သို့မဟုတ် ၎င်းကို quarantine လုပ်ခဲ့သော antivirus က) ဖယ်ရှားခဲ့ကြောင်း ဆိုလိုသည်။ Juntei သည် ထိုကဲ့သို့သော
  entry များကို ထိန်းထားပြီး `Problems` တွင် ဖော်ပြသည်။ ၎င်း၏ MetaData ဖိုင် မပါသော Content ဖိုင်ကိုလည်း ၎င်း၏ hash
  များနှင့်အတူ ဖော်ပြသည်။
- **server ၏ အချိန်များသည် server ပေါ်ရှိ ဖိုင်ကို ဖော်ပြသည်။** `LastModified`၊ ETag၊ `ThisUpdate`၊
  `NextUpdate` နှင့် `PublishTime` တို့သည် server သို့မဟုတ် download လုပ်ခဲ့သော object မှ လာသည်။ ၎င်းတို့က အခြားနေရာတွင်
  host လုပ်ထားသော တူညီသည့် payload ကို ချိတ်ဆက်ပေးနိုင်သော်လည်း ကွန်ပျူတာပေါ်ရှိ လှုပ်ရှားမှု မဟုတ်ပါ။
- **အချိန်များသည် UTC ဖြစ်သည်။** အချိန်အားလုံးသည် UTC ဖြင့် FILETIME များ ဖြစ်သည်။
- **၎င်း၏ URL ၏ MD5 မဟုတ်သော အမည်** သည် ဖိုင်များကို အမည်ပြောင်းခဲ့သည်၊ သို့မဟုတ် CryptoAPI မဟုတ်သော တစ်စုံတစ်ရာက
  ထိုနေရာတွင် ထည့်ခဲ့သည်ဟု ဆိုလိုသည်။ `NameMatchesURL` သည် `false` ဖြစ်ပြီး `Problems` က ထိုသို့ ဖော်ပြသည်။

## Juntei ဖြင့် ခွဲခြမ်းစိတ်ဖြာခြင်း { #parse-with-juntei }

```text
Usage: juntei parse-file cryptnet-url-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find CryptnetUrlCache folders
  -f, --file <FILE>      Parse one MetaData file (and its Content file)

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file cryptnet-url-cache -d evidence/ -o cryptnet-url-cache.csv
juntei parse-file cryptnet-url-cache -d evidence/ -t jsonl | jq 'select(.ContentKind == "PE")'
juntei parse-file cryptnet-url-cache -f CryptnetUrlCache/MetaData/42144B09D3FB4C625C8B9515846C4CD0
```

မူလဖိုင်ပုံစံမှာ CSV ဖြစ်သည်။ `-t csv`၊ `-t json` သို့မဟုတ် `-t jsonl` ပါပြီး `-o` မပါလျှင် record များကို stdout သို့
ရေးသည်။ ရွေးချယ်စရာနှစ်ခုလုံး မပါလျှင် အနှစ်ချုပ်သာ ပြသည်- account အလိုက် ရေတွက်ထားသော cache များနှင့် entry များ၊
object type များနှင့် content အမျိုးအစားများ၊ certificate ဒေတာ မဟုတ်သော download များနှင့် Content ဖိုင် ပျောက်နေသော
entry များ။ ရှိပြီးသား output ကို ထပ်ရေးရန် `-C` ထည့်ပါ။ `-C` ပါသော်လည်း output ကို input ဖိုင်တစ်ခုခုပေါ်သို့
ဘယ်တော့မှ ထပ်မရေးပါ။

Juntei သည် entry တစ်ခုလျှင် record တစ်ခုကို cache အလိုက် path အစီအစဉ်အတိုင်း၊ ထို့နောက် ဖိုင်အမည်အလိုက် ရေးသည်။ `-f`
ပါလျှင် Content ဖိုင်ကို MetaData ဖိုင်တွဲဘေးရှိ `Content` ဖိုင်တွဲမှ ဖတ်သည်။ ပျက်စီးမှုက run ကို မရပ်တန့်စေပါ- ၎င်း၏
header အတွက် တိုလွန်းသော MetaData ဖိုင်၊ ဖိုင်၏ အဆုံးကို ကျော်လွန်နေသော URL သို့မဟုတ် ETag၊ သို့မဟုတ် အခြား layout ရှိသော
header တို့သည် ဖတ်နိုင်သမျှကို ထိန်းထားပြီး `Problems` က ဘာမှားနေသည်ကို ဖော်ပြသည်။

## ထုတ်ယူမှု field များ { #output-fields }

| Field | အဓိပ္ပာယ်ဖော်ပုံ |
|---|---|
| `LastSyncTime` | Windows က URL ကို နောက်ဆုံး download လုပ်ခဲ့သည့် သို့မဟုတ် cache ထဲရှိ ၎င်း၏ မိတ္တူကို စစ်ဆေးခဲ့သည့် အချိန် (UTC၊ RFC 3339)။ ၎င်း၏ MetaData ဖိုင် မပါသော Content ဖိုင်အတွက် ဗလာ။ |
| `URL` | request လုပ်ခဲ့သည့်အတိုင်း URL၊ ၎င်း၏ query string နှင့်အတူ။ |
| `Host` | URL ၏ host အမည် သို့မဟုတ် address။ |
| `Profile` | cache ၏ account- `Users` သို့မဟုတ် `ServiceProfiles` အောက်ရှိ ဖိုင်တွဲ၊ `SYSTEM` သို့မဟုတ် `SYSTEM (SysWOW64)`။ path က မပြလျှင် ဗလာ။ |
| `Package` | `Packages\<package>\AC` အောက်ရှိ cache အတွက် app container ၏ package။ |
| `ObjectType` | `None` (`certutil -urlcache` မှကဲ့သို့ ရိုးရိုး download)၊ `Blob`၊ `CRL`၊ `OCSP`၊ `AutoRootCab`၊ `DisallowedCertCab` သို့မဟုတ် `PinRulesCab` (Windows Update ၏ trust list များ)၊ သို့မဟုတ် `Unknown (n)`။ |
| `ContentKind` | Content ဖိုင်၏ ပထမ byte များက ပြသည့်အရာ- `PE`၊ `ELF`၊ `CAB`၊ `ZIP`၊ `7z`၊ `RAR`၊ `GZIP`၊ `OLE`၊ `PDF`၊ `PEM`၊ `ASN.1` (ဖိုင်အရွယ်အစားရှိ DER structure တစ်ခု)၊ `Text`၊ `Data` သို့မဟုတ် `Empty`။ Content ဖိုင် မရှိလျှင် ဗလာ။ |
| `ContentSize` | MetaData ဖိုင်က ဖော်ပြသော content အရွယ်အစား၊ သို့မဟုတ် MetaData ဖိုင် မရှိလျှင် Content ဖိုင်၏ အရွယ်အစား။ |
| `MD5`, `SHA1`, `SHA256` | Content ဖိုင်၏ hash များ။ |
| `ETag` | ပို့ခဲ့သည့်အတိုင်း server ၏ ETag၊ ၎င်း၏ quote များနှင့်အတူ။ |
| `LastModified` | server ၏ `Last-Modified` header (UTC)။ |
| `MaxAge` | server ၏ `Cache-Control: max-age`၊ စက္ကန့်ဖြင့်။ |
| `ResponseType` | `HTTP`၊ သို့မဟုတ် HTTP response အသေးစိတ် မထိန်းထားလျှင် `None`။ |
| `ResponseFlags` | cache ထဲရှိ မိတ္တူကို server နှင့် တိုက်စစ်ခဲ့လျှင် `Validated` နှင့် အခြား flag မှန်သမျှကို hex ဖြင့်။ |
| `ThisUpdate`, `NextUpdate` | CRL၊ OCSP response သို့မဟုတ် trust list ၏ this-update နှင့် next-update အချိန်များ (UTC)။ |
| `PublishTime` | trust list ၏ publish အချိန် (UTC)။ |
| `PreFetchStatus` | CRL၊ OCSP response သို့မဟုတ် trust list ကို Windows က နောက်ခံတွင် refresh လုပ်ခြင်း- `Pending`၊ `OCSP offline` (error 4304)၊ `Unchanged` (error 4350)၊ `Invalid content` (error 13) သို့မဟုတ် `Error n`။ ရိုးရိုး download အတွက် ဗလာ။ |
| `ExpireTime` | Windows က entry ကို ဖယ်ရှားနိုင်သည့် အချိန် (UTC)။ |
| `FlushExemptSeconds` | `Default` (`CryptnetDefaultFlushExemptSeconds` registry value၊ မပြောင်းထားလျှင် 28 ရက်)၊ `Disabled` (ဘယ်တော့မှ မဖယ်ရှား) သို့မဟုတ် စက္ကန့် အရေအတွက်။ |
| `ProxyID` | response ၏ `Via`၊ ETag နှင့် `Last-Modified` header များမှ Windows တွက်ချက်သော MD5 hash ၏ အစိတ်အပိုင်း၊ hex ဖြင့်။ သုည ဖြစ်လျှင် ဗလာ။ |
| `NameMatchesURL` | ဖိုင်၏ အမည် (`<hash>_` ပါလျှင် ၎င်း၏ နောက်ပိုင်း) သည် URL ၏ MD5 ဟုတ်မဟုတ်။ |
| `SourceFile` | MetaData ဖိုင်၊ input directory မှ စတင်သော relative path။ |
| `ContentFile` | Content ဖိုင်၊ input directory မှ စတင်သော relative path။ |
| `Problems` | ပျောက်နေသော သို့မဟုတ် ပျက်စီးနေသော ဖိုင်၊ မကိုက်ညီသော အရွယ်အစား သို့မဟုတ် အမည်၊ သို့မဟုတ် မှန်ကန်သော UTF-16 မဟုတ်သော စာသား။ မဖျောက်ပါနှင့်။ |

JSON နှင့် JSONL သည် တူညီသော field များကို ထိန်းထားသည်- `ContentSize` နှင့် `MaxAge` သည် နံပါတ်များ၊ `NameMatchesURL`
သည် Boolean၊ `Problems` သည် စာရင်း ဖြစ်ပြီး ဗလာ value များသည် `null` ဖြစ်သည်။

## Timeline အပြုအမူ { #timeline-behavior }

`auto-parse` သည် record များကို `NetworkActivity/CryptnetUrlCache.csv` (သို့မဟုတ် `.json`/`.jsonl`) အဖြစ် သိမ်းဆည်းပြီး
ပေါင်းစပ်ထားသော `-j` timeline ထဲသို့ ထည့်သည်။ `super-timeline` သည် entry တစ်ခုလျှင် event တစ်ခုကို ၎င်း၏
`LastSyncTime` တွင် `CryptnetUrlCache download or revalidation` အဖြစ် ဖန်တီးပြီး URL ကို path အဖြစ်၊ cache ၏ account
ကို user အဖြစ် ထားသည်။ server ၏ အချိန်များသည် details ထဲတွင် ကျန်ရှိသည်။

## စုံစမ်းစစ်ဆေးမှု ဗျူဟာ { #investigation-strategy }

1. အနှစ်ချုပ်ရှိ certificate ဒေတာ မဟုတ်သော download စာရင်းကို ဖတ်ပါ- URL ဖြင့် ရယူခဲ့သော executable များ၊ script များ၊
   archive များနှင့် စာရွက်စာတမ်းများ။
2. IP address များ သို့မဟုတ် မရင်းနှီးသော host များမှ ရိုးရိုး download များ (`ObjectType` `None`) ကိုလည်းကောင်း၊ SYSTEM
   နှင့် service account များ၏ cache များရှိ entry များကိုလည်းကောင်း ရှာပါ။
3. hash များကို threat intelligence တွင်နှင့် disk ပေါ်တွင် ရှာပါ- cache က ထိန်းထားဆဲ ဖြစ်နေစဉ် သိမ်းဆည်းထားသော မိတ္တူကို
   အမည်ပြောင်းခဲ့ခြင်း သို့မဟုတ် ဖျက်ခဲ့ခြင်း ဖြစ်နိုင်သည်။
4. နောက်ဆုံး sync အချိန်များကို `certutil.exe` အတွက် process ဖန်တီးမှု event များ (Security 4688 သို့မဟုတ် Sysmon 1)
   နှင့်လည်းကောင်း၊ Prefetch နှင့်လည်းကောင်း နှိုင်းယှဉ်ပြီး Content ဖိုင် ပျောက်နေသော entry များကို စစ်ဆေးပါ။

## စမ်းသပ်ထားသော ဗားရှင်းများ { #tested-versions }

မည်သည့် အများသုံး collection တွင်မျှ CryptnetUrlCache ဖိုင်များ မပါသောကြောင့် စမ်းသပ်မှုများတွင် Windows အသုံးပြုသော
layout အတိုင်း ရေးထားသည့် synthetic cache များကို အသုံးပြုသည်- အသုံးပြုသူ၊ app container၊ SYSTEM နှင့် NetworkService
cache များ၊ `certutil` ပုံစံ download များ၊ CRL များ၊ OCSP response များ၊ trust list CAB များ၊ ၎င်း၏ Content ဖိုင် မပါသော
entry တစ်ခု၊ ၎င်း၏ MetaData ဖိုင် မပါသော Content ဖိုင်တစ်ခုနှင့် ပျက်စီးနေသော MetaData ဖိုင်များ။ AbdulRhman Alfaifi ၏
CryptnetURLCacheParser သည် ၎င်းတို့မှ တူညီသော URL များ၊ အချိန်များ၊ အရွယ်အစားများ၊ ETag များနှင့် MD5 များကို ဖတ်သည်။
layout ကို အများသုံး မဟုတ်သော တကယ့် cache များနှင့်လည်း တိုက်စစ်ထားသည်။

## နောက်ထပ် အသေးစိတ်များ { #further-details }

- [ကွန်ရက်များ](networks.md)- ကွန်ရက် profile များနှင့် interface များ
- [Prefetch](prefetch.md)- `certutil.exe` run ခဲ့သည့် အချိန်
- [Microsoft: CRYPTNET_URL_CACHE_PRE_FETCH_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_pre_fetch_info)
- [Microsoft: CRYPTNET_URL_CACHE_FLUSH_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_flush_info)
- [Microsoft: CRYPTNET_URL_CACHE_RESPONSE_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_response_info)
- [Microsoft: certutil](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/certutil)
- [CryptnetURLCacheParser](https://github.com/AbdulRhmanAlfaifi/CryptnetURLCacheParser)
