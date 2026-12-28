# Parser မှန်ကန်မှု စစ်ဆေးခြင်း { #parser-validation }

Juntei က ထိန်းသိမ်းသော parser crate များကို အများသုံး အထောက်အထားများနှင့် လွတ်လပ်သော implementation များဖြင့်
စမ်းသပ်ထားပါသည်။ ဤနှိုင်းယှဉ်ချက်များသည် regression များနှင့် အဓိပ္ပာယ်ဖော်ပုံ ကွဲပြားမှုများကို ရှာဖွေရာတွင် ကူညီသော်လည်း
မည်သည့် parser ကိုမျှ အမှားကင်းစေခြင်း မရှိပါ။ ရင်းမြစ် အထောက်အထားကို ထိန်းသိမ်းပါ၊ record တစ်ခုစီ၏ problem သို့မဟုတ်
damage field များကို ပြန်လည်စစ်ဆေးပါ၊ အရေးကြီးသော တွေ့ရှိချက်များကို အခြား artifact သို့မဟုတ် implementation ဖြင့် အတည်ပြုပါ။

အောက်ပါဖော်ပြချက်များသည် ယခင်က Juntei ၏ ပင်မ README တွင် ထားရှိခဲ့သော မှန်ကန်မှု စစ်ဆေးခြင်း အချက်အလက်များကို
ထိန်းသိမ်းထားခြင်း ဖြစ်ပါသည်။ လက်ရှိ test fixture များနှင့် implementation အသေးစိတ်များအတွက် link ပါသော parser repository များကို ကြည့်ပါ။

## Amcache { #amcache }

Juntei သည် Security Ronin ၏
[amcache-forensic](https://github.com/SecurityRonin/amcache-forensic) ၏ Apache-2.0 fork ဖြစ်သော
[ys-amcache-parser](https://github.com/Yamato-Security/ys-amcache-parser) ကို အသုံးပြုပါသည်။ ၎င်း၏
[output စာတမ်း](https://github.com/Yamato-Security/ys-amcache-parser/blob/main/docs/output.md)
သည် executable၊ device၊ finding နှင့် summary field တိုင်းကို သတ်မှတ်ပါသည်။

## BITS job များ { #bits-jobs }

`parse-ese bits` သည် `qmgr.db` ကို
[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) ၏ ESE reader ဖြင့် ဖတ်ပြီး job နှင့် ဖိုင်
record များကို ကိုယ်တိုင် decode လုပ်ပါသည်။ Microsoft သည် ၎င်းတို့ကို မှတ်တမ်းပြုမထားပါ။ အများသုံး queue တစ်ခုမျှ
မရရှိနိုင်သောကြောင့် စမ်းသပ်မှုများတွင် ဤရည်ရွယ်ချက်အတွက် lab ကွန်ပျူတာတစ်လုံးပေါ်တွင် ပြုလုပ်ထားသော job 16 ခုပါသည့်
တကယ့် Windows 11 queue (build 26300) ကို sanitize လုပ်ပြီး အသုံးပြုပါသည်။ ထို job များအတွက် ကူးယူထားသော queue ကို
BITS က load လုပ်ပြီးချင်း Windows က အစီရင်ခံခဲ့သည့်အရာ (`Get-BitsTransfer -AllUsers` နှင့်
`bitsadmin /info /verbose`) နှင့် value 568 ခု တူညီခဲ့ပါသည်- အမည်များ၊ description များ၊ type များ၊ state များ၊
priority များ၊ integrity level များပါသော ပိုင်ရှင်များ၊ notification command line များနှင့် flag များ၊ job ၏
အချိန်သုံးခု၊ proxy များ၊ ACL flag များ၊ error များ၊ retry setting များ၊ transfer policy များ၊ HTTP method များ၊ reply
ဖိုင်များနှင့် ဖိုင်တစ်ခုစီ၏ URL၊ local path၊ အရွယ်အစားနှင့် transfer ပြီးသော byte များ။ Fox-IT ၏ `dissect.esedb` ဖြင့်
row များကို ဖတ်သော လွတ်လပ်သည့် Python decoding တစ်ခုက carve လုပ်ထားသော record များ အပါအဝင် တူညီသော record 58 ခုကို
value 2,552 ခုလုံးနှင့်အတူ ထုတ်ပေးခဲ့ပါသည်။ Mandiant ၏ [BitsParser](https://github.com/fireeye/BitsParser) သည်
၎င်း၏ layout ရောက်နိုင်သမျှ နေရာများတွင် တူညီသော အမည်များ၊ description များ၊ state များ၊ priority များ၊ ပိုင်ရှင်များ၊
notification command များ၊ ဖန်တီးချိန်များ၊ path များ၊ URL များနှင့် အရွယ်အစားများကို ဖတ်ခဲ့ပါသည်။ ၎င်းသည် upload job
များ သို့မဟုတ် upload ဖိုင်များကို မဖတ်ပါ၊ error ရှိသော job ၏ အချိန်များကိုလည်း မဖတ်ပါ။ ၎င်း၏ `ModifiedTime` သည်
Windows က အစီရင်ခံသော modification time မဟုတ်ဘဲ job ထဲတွင် သိမ်းဆည်းထားသော အခြားအချိန်တစ်ခု ဖြစ်ပါသည်။

Windows ကိုယ်တိုင်၏ ESE ဖြင့် ပြုလုပ်ထားသော dirty queue တစ်ခု (commit လုပ်ပြီးသော ပြောင်းလဲမှုများ၊ ဖယ်ရှားမှုတစ်ခုနှင့်
ဖွင့်ထားဆဲ transaction တစ်ခု) ကို Windows ၏ `esentutl /r` က recover လုပ်သည့်အတိုင်း ၎င်း၏ log ကို replay လုပ်ပြီး
ဖတ်ပါသည်- တူညီသော job 15 ခုနှင့် ဖိုင် 18 ခု။ log ကို sanitize မလုပ်နိုင်သောကြောင့် ထုတ်ပြန်မထားသော တကယ့် dirty
မိတ္တူတစ်ခုသည် Windows က ၎င်းကို recover လုပ်ခဲ့သည့် ရလဒ်နှင့် တူညီသော row များကို ပေးခဲ့ပါသည်။ ANSSI ၏
[bits_parser](https://github.com/ANSSI-FR/bits_parser) သည် Windows Vista မှ 8.1 အထိ၏ `qmgr0.dat` နှင့် `qmgr1.dat`
queue များကို ဖတ်ပါသည်။ Juntei သည် ၎င်းတို့ကို မဖတ်သေးပါ- reader တစ်ခုကို တူညီသော စံနှုန်းအထိ validate လုပ်ရန်
၎င်းတို့၏ အများသုံး sample မရရှိနိုင်ခဲ့ပါ။

## AD CS certification authority ဒေတာဘေ့စ် { #ad-cs-certification-authority-database }

`parse-ese certlog` သည် CA database ကို
[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) ၏ ESE reader ဖြင့် ဖတ်ပြီး certificate များကို
၎င်းတို့၏ DER encoding အတွက် ကိုယ်ပိုင် reader ဖြင့် decode လုပ်ပါသည်။ ၎င်းကို သီးခြားလွတ်လပ်သော ဖတ်ရှုမှုတစ်ခုနှင့်
နှိုင်းယှဉ်ခဲ့ပါသည်- row များအတွက် `dissect.database` ၏ ESE reader၊ certificate များနှင့် Microsoft extension များအတွက်
Python ၏ `cryptography` package နှင့် `pyasn1`၊ အမည်များ၊ code များနှင့် identity မှတ်ချက်များအတွက် မှတ်တမ်းပြုထားသော
စည်းမျဉ်းများ။ dissect.database ၏ test များမှ Windows Server 2019 CA ၏ အများသုံး database တွင် ၎င်း၏ request 11 ခု၏
field 528 ခုလုံး ကိုက်ညီခဲ့ပါသည်။ Windows 11 ကိုယ်ပိုင် ESE ဖြင့် တူညီသော layout အတိုင်း ရေးထားသော synthetic database
တစ်ခုကို ၎င်း၏ transaction log များနှင့်အတူ dirty အဖြစ် ချန်ထားခဲ့ပါသည်- Juntei ၏ memory ထဲ replay သည်
`esentutl /r` ဖြင့် recover လုပ်ထားသော ၎င်း၏ မိတ္တူနှင့် တူညီသော record 16 ခုကို ပေးခဲ့ပြီး field 768 ခုလုံးသည်
ထိုမိတ္တူကို သီးခြားလွတ်လပ်စွာ ဖတ်ရှုမှုနှင့် ကိုက်ညီခဲ့ပါသည် (dissect.database ကို `dissect.util` ၏ decoder ဖြင့်
Windows 11 ESE ၏ LZ4 compression ကို ဖတ်နိုင်အောင် ပြင်ဆင်ခဲ့ပါသည်)။ CA သိမ်းဆည်းထားသော serial number များ၊ hash
များနှင့် validity တို့သည် database နှစ်ခုလုံးရှိ certificate များနှင့် ကိုက်ညီခဲ့ပါသည်။

## CryptnetUrlCache { #cryptneturlcache }

`parse-file cryptnet-url-cache` သည် Microsoft က `wincrypt.h` တွင် မှတ်တမ်းပြုထားသော structure များအတိုင်း ဖိုင်များကို
ကိုယ်တိုင် ဖတ်ပါသည်။ ဤဖိုင်များ ပါဝင်သော အများသုံး collection မရှိသောကြောင့် စမ်းသပ်မှုများတွင် synthetic cache များကို
အသုံးပြုပါသည်။ AbdulRhman Alfaifi ၏ [CryptnetURLCacheParser](https://github.com/AbdulRhmanAlfaifi/CryptnetURLCacheParser)
သည် ၎င်းဖတ်နိုင်သော entry တိုင်းမှ တူညီသော URL၊ နောက်ဆုံး sync အချိန်၊ Last-Modified အချိန်၊ content အရွယ်အစား၊ ETag
နှင့် Content MD5 တို့ကို ဖတ်ပါသည်။ Layout ကို အများသုံး မဟုတ်သော တကယ့် cache များနှင့်လည်း တိုက်စစ်ထားပါသည်။

## DPAPI { #dpapi }

`parse-dpapi` သည် ဖိုင်များကို ဖတ်ပြီး cryptography ကို ကိုယ်တိုင် လုပ်ဆောင်ပါသည်။ hash များနှင့် cipher များအတွက် RustCrypto ၏ crate များကို၊ domain backup key များ၏ RSA အဆင့်အတွက် `num-bigint` ကို အသုံးပြုပါသည် (`rsa` crate တွင် ဖြေရှင်းမပြီးသေးသော timing advisory RUSTSEC-2023-0071 ရှိသောကြောင့် ရှောင်ခဲ့ပါသည်)။ Secret တိုင်းကို Fortra ၏ impacket 0.13.1 နှင့် နှိုင်းယှဉ်ခဲ့ပါသည်- master key များ၊ CREDHIST၊ credential များ၊ vault များနှင့် Wi-Fi key များအတွက် ၎င်း၏ `dpapi` module ကို၊ `SYSTEM` နှင့် `SECURITY` hive များမှ `DPAPI_SYSTEM` အတွက် `secretsdump` ကို အသုံးပြုခဲ့ပြီး app-bound ဘရောက်ဇာ အဆင့်များ (AES-GCM နှင့် ChaCha20-Poly1305) ကို pycryptodome ဖြင့် သီးခြား လုပ်ဆောင်ခဲ့ပါသည်။ နှိုင်းယှဉ်မှုသည် impacket ကို run ရုံသာ ဖြစ်ပြီး ၎င်း၏ code တစ်စုံတစ်ရာမျှ Juntei တွင် မပါဝင်ပါ။

| စမ်းသပ်ဖိုင်များ | Key material | နှိုင်းယှဉ်ခဲ့သော secret | ကွာခြားမှု |
|---|---|---:|---:|
| Synthetic collection (`synthetic/C`) | Local password၊ NT hash နှစ်ခု၊ hive များမှ `DPAPI_SYSTEM` | 29 နှင့် `DPAPI_SYSTEM` value နှစ်ခုလုံး | 0 |
| Synthetic domain အကောင့်များ (`synthetic/C/Users`) | Domain backup key (`.pvk`) | 3 | 0 |
| Password ပြောင်းပြီးနောက် Windows 11 26H2 အကောင့် (`lab/after`) | Password အသစ်နှင့် CREDHIST chain | 15 | 0 |
| ပြောင်းလဲမှု မတိုင်မီ ထိုအကောင့်ပင် (`lab/before`) | Password အဟောင်း | 1 | 0 |

Synthetic secret များသည် စာသားအတိုင်း သိမ်းထားသော Wi-Fi key တစ်ခုမှလွဲ၍ collection ထဲရှိ secret အားလုံး ဖြစ်ပါသည်။ ၎င်းတို့တွင် Windows Vista ပုံစံ HMAC-SHA-1 နှင့် 3DES master key တစ်ခု၊ CREDHIST မှတစ်ဆင့်သာ ဖွင့်နိုင်သော key များ၊ domain အကောင့်များ၏ NT hash ပုံစံ နှစ်မျိုးလုံးနှင့် လက်ရှိနှင့် ယခင် `DPAPI_SYSTEM` အောက်ရှိ machine key နှင့် SYSTEM user key များ ပါဝင်ပါသည်။ Lab ကွန်ပျူတာပေါ်တွင် ၎င်း၏ ကိုယ်ပိုင် `SYSTEM` နှင့် `SECURITY` hive များနှင့် machine key များဖြင့် run သည့်အခါ Windows က ထိုအကောင့်အတွက် သိမ်းထားသော scheduled task credential တစ်ခု၊ machine key ဖြင့် ကာကွယ်ထားသော Wi-Fi key တစ်ခုနှင့် app-bound ဘရောက်ဇာ key များကိုလည်း ဖွင့်နိုင်ခဲ့ပါသည်။ ထို ဘရောက်ဇာ key များ၏ DPAPI အလွှာနှစ်ခုကို Windows က SYSTEM အဖြစ်နှင့် ထိုအကောင့်အဖြစ် ရေးခဲ့ပြီး အတွင်းရှိ အကြောင်းအရာကို test အတွက် ပြုလုပ်ထားခြင်း ဖြစ်ပါသည် (flag 1၊ 2 နှင့် 3 နှင့် ရိုးရိုး key တစ်ခု)- impacket သည် တူညီသော secret 24 ခုကို ပေးခဲ့ပါသည်။ ထိုဖိုင်များတွင် ကွန်ပျူတာ၏ key များ ပါဝင်သောကြောင့် ထုတ်ပြန်မထားပါ။ `--reveal` မပါဘဲ မည်သည့် secret ကမျှ CSV၊ JSON သို့မဟုတ် JSONL output၊ အနှစ်ချုပ်၊ log သို့မဟုတ် super timeline သို့ မရောက်ကြောင်းနှင့် ပျက်စီးနေသော ဖိုင်များနှင့် အဆုံးထိ မပါသော ဖိုင်များကို run ကို မရပ်ဘဲ အစီရင်ခံကြောင်းကိုလည်း Juntei ၏ test များက စစ်ဆေးပါသည်။ အသေးစိတ်နှင့် checksum များကို `test_files/dpapi/README.md` တွင် ကြည့်ပါ။

## ပင်မဖိုင်ဇယား { #master-file-table }

[ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) ၏ mft crate သည် Omer
Ben-Amram ၏ [mft](https://github.com/omerbenamram/mft) crate ၏ ထိန်းသိမ်းထားသော fork ဖြစ်ပါသည်။ `$MFT` ဖိုင် ရှစ်ခု—crate ၏
နမူနာ၊ NIST hacking case နှင့် DFIR Artifact Museum ဖိုင် ခြောက်ခု—တွင် CSV row နှင့် column 1,048,733 ခုသည် ကိုးကား
parser နှင့် အစီအစဉ်အတိုင်း ကိုက်ညီခဲ့ပါသည်။ နှိုင်းယှဉ်ချက်များတွင် မူလ output၊ `--all-times`၊
`--short-names` နှင့် `--cutoff` ပါဝင်ပြီး timestamp ပြသပုံသည် ရည်ရွယ်ချက်ရှိရှိ ကွဲပြားချက် ဖြစ်ခဲ့ပါသည်။

## NTFS transaction log ($LogFile) { #ntfs-transaction-log-logfile }

[ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) ၏ logfile crate ကို
[Sootmark ntfslog](https://github.com/Sootmark/ntfslog) မှ ထိန်းသိမ်းထားပါသည်။ ၎င်း၏ မှန်ကန်မှု စစ်ဆေးခြင်းတွင် DFIR
Artifact Museum ၏ ပြည့်စုံသော log ခြောက်ခု၊ အများသုံး ဗားရှင်း 1.1 နှင့် 2.0 fixture များ၊ decode လုပ်ထားသော redo/undo metadata
နှင့် လွတ်လပ်စွာ parse လုပ်ထားသော NTFS ဒေတာနှင့် နှိုင်းယှဉ်ထားသော journal write များ ပါဝင်ပါသည်။ အသေးစိတ် coverage နှင့်
သိရှိထားသော ကွဲပြားချက်များအတွက် parser repository ကို ကြည့်ပါ။

Juntei သည် အများသုံး go-ntfs test volume (record 2,129 ခု) ပေါ်တွင် CSV field တိုင်းကို JSON နှင့် JSONL တို့နှင့် နှိုင်းယှဉ်သော၊
သီးခြား redo/undo ဒေတာနှင့် raw payload အရှည်များကို အတည်ပြုသော၊ ပျက်စီးနေသော log များကို စမ်းသပ်သော၊ အထောက်အထားကို
ထပ်ရေးခြင်းကို ငြင်းပယ်သော နှင့် လက်ရှိ MFT path များကို ပြန်လည်အသုံးပြုထားသော record number များနောက်သို့ မလိုက်စေသော CLI
စမ်းသပ်ချက်များကို ထပ်ထည့်ထားပါသည်။ Regression ကိစ္စများသည် သက်ရောက်မှုရှိသော MFT record များကို ၎င်းတို့ ရေးသားရာ
ဖွင့်ထားသော attribute မှ ခွဲခြားပြီး flat directory-entry/data-attribute metadata ကို စစ်ဆေးကာ volume ဖြတ်ကျော် MFT တွဲဖက်ခြင်းကို ကာကွယ်ပါသည်။
Volume အများအပြား `auto-parse` စမ်းသပ်ချက်များသည် သီးခြား CSV ဖိုင်များနှင့် provenance ပါသော JSONL ဖိုင်တစ်ခုတည်းကို လွှမ်းခြုံပါသည်။

ညွှန်ကြားချက်ကို ကိုယ်ပိုင် စုဆောင်းထားသော Windows log ခြောက်ခုပေါ်တွင်လည်း စစ်ဆေးခဲ့ပါသည်: export လုပ်ထားသော CSV
record 708,465 ခုလုံးသည် JSONL နှင့် field တစ်ခုချင်း ကိုက်ညီခဲ့ပြီး host တစ်ခုချင်းစီ၏ `auto-parse` export များသည် တူညီသော record
အရေအတွက်များကို ထိန်းထားခဲ့ပါသည်။ ရင်းမြစ် အထောက်အထားကို repository နှင့်အတူ ဖြန့်ဝေမထားပါ။ ဤစစ်ဆေးချက်များသည် output
ကိုက်ညီမှုကို အတည်ပြုခြင်းသာ ဖြစ်ပြီး log ထဲရှိ transaction တိုင်းသည် ပြီးမြောက်ခဲ့သော အသုံးပြုသူ လုပ်ဆောင်ချက်ကို ကိုယ်စားပြုကြောင်း မဟုတ်ပါ။

## PowerShell transcript ဖိုင်များ { #powershell-transcripts }

`parse-file powershell-transcript` သည် ဖိုင်များကို ကိုယ်တိုင် ဖတ်ပါသည်။ plaso ၏ အင်္ဂလိပ်နှင့် ဂျာမန်ဘာသာ Windows
PowerShell 5.1 transcript များသည် plaso ၏ စမ်းသပ်မှုများ မျှော်လင့်ထားသော header value များ၊ command များနှင့်
output ကို ပေးပါသည်။ PowerShell 7.6.6 ရေးခဲ့သော transcript များ (invocation header များပါသော interactive session၊
`-Command` run တစ်ခု၊ append လုပ်ထားသော session ပါသည့် minimal header တစ်ခု၊ kill လုပ်ခံရသော session တစ်ခုနှင့်
မူဝါဒဖြင့် transcription) ကို session တစ်ခုချင်းစီ ဖတ်ပါသည်။

## Unix shell နှင့် REPL မှတ်တမ်းများ { #unix-shell-and-repl-histories }

`parse-file shell-history` သည် ဖိုင်များကို ကိုယ်တိုင် ဖတ်ပြီး ၎င်းတို့ကို ရေးသားကာ ဖတ်သော program တစ်ခုစီ၏ code ကို
လိုက်နာပါသည်- bash 5.3၊ zsh၊ fish၊ ksh93၊ CPython 3.14၊ libedit နှင့် Node.js 22 နှင့် 24။ plaso ၏ bash၊ zsh နှင့် fish
နမူနာများသည် plaso ၏ စမ်းသပ်မှုများ မျှော်လင့်ထားသော entry များနှင့် အချိန်များကို ပေးပါသည်။ bash၊ zsh၊ fish၊ ksh93၊
Python၊ libedit နှင့် Node.js တို့သည် စမ်းသပ်မှုများအတွက် history များကို ရေးခဲ့ပြီး program တစ်ခုစီက ၎င်း၏ ဖိုင်ကို
ပြန်ဖတ်ရာတွင် Juntei နှင့် တူညီသော command များနှင့် အချိန်များကို ရရှိပါသည်- `history -r` (bash၊ `HISTTIMEFORMAT`
ဖြင့်)၊ `fc -R` (zsh)၊ `history` (fish)၊ `hist -l` (ksh93)၊ `read_history_file` (Python ၏ REPL အသစ်)၊
`read_history()` (libedit) နှင့် `setupHistory()` (Node.js 24)။ စမ်းသပ်ဖိုင်တိုင်းကို Python ဖြင့် သီးခြားဖတ်ကြည့်ခြင်းကလည်း
CSV နှင့် JSON နှစ်မျိုးလုံးတွင် တူညီသော row များကို ပေးပါသည်။

## Prefetch { #prefetch }

[ys-prefetch-parser](https://github.com/Yamato-Security/ys-prefetch-parser) သည်
ForensicRS ၏ [frnsc-prefetch](https://github.com/ForensicRS/frnsc-prefetch) ၏ ထိန်းသိမ်းထားသော fork ဖြစ်ပါသည်။ ၎င်း၏ decode
လုပ်ထားသော output ကို libyal ၏ လွတ်လပ်သော Prefetch implementation ဖြစ်သည့် [libscca](https://github.com/libyal/libscca)
နှင့် နှိုင်းယှဉ်ခဲ့ပါသည်။

## ပရိုဂရမ် ကိုက်ညီမှု အကူ မှတ်တမ်းများ { #program-compatibility-assistant-logs }

`parse-file pca` သည် ဖိုင်များကို ကိုယ်တိုင် ဖတ်ပါသည်။ DFIRArtifactMuseum ၏ Windows 11 22H2 ဖိုင်များတွင် Andrew Rathbun ၏
[PCAParser](https://github.com/AndrewRathbun/PCAParser) ၏ row 231 ခုလုံးသည် field တိုင်း တူညီပြီး plaso ၏ စမ်းသပ်ဖိုင်များသည်
plaso ၏ PCA parser များ မျှော်လင့်ထားသော value များကို ပေးပါသည်။

## .NET CLR အသုံးပြုမှု မှတ်တမ်းများ { #net-clr-usage-logs }

`parse-file clr-usage-logs` သည် log များကို ကိုယ်တိုင် ဖတ်ပါသည်။ နှိုင်းယှဉ်ရန်အတွက် Python ဖြင့် ရေးထားပြီး Juntei နှင့်
code မျှဝေခြင်း မရှိသော သီးခြားလွတ်လပ်သော ဖတ်ရှုမှုတစ်ခု (value များအတွက် Python ၏ `csv` module နှင့် runtime ၏ စာကြောင်း
ပုံစံ သုံးမျိုးအတွက် regular expression များ) သည် စမ်းသပ်အစုရှိ log 31 ခုလုံး၏ column တိုင်းတွင် CSV၊ JSON နှင့် JSONL output
အားလုံး၌ တူညီသော value ကို တွေ့ရှိပြီး Juntei က problem ဖော်ပြသော log များအတွက်သာ problem များကို ဖော်ပြပါသည်။ log များမှာ
Windows 11 version 26H2 (ARM64) lab VM ပေါ်တွင် `clr.dll` 4.8.10011.0 က ရေးခဲ့သော log 19 ခု (စမ်းသပ်ပရိုဂရမ်များနှင့် Windows
PowerShell ကို အသုံးပြုသူ၊ SYSTEM၊ LocalService နှင့် NetworkService အဖြစ် x64၊ x86 နှင့် ARM64 runtime များတွင် run ခဲ့သည်)
နှင့် synthetic log 12 ခု ဖြစ်ပါသည်- ဗလာ၊ NUL ဖြင့် ပြည့်နေသော၊ ပြတ်နေသော၊ padding ပါသော၊ UTF-16 နှင့် byte order mark ပါသော
UTF-8၊ LF line break များ၊ UTF-8 မဟုတ်သော byte များ၊ စာလုံး 60,000 ပါသော စာကြောင်းတစ်ကြောင်း၊ ပုံစံမမှန်သော စာကြောင်းများ၊
ရောနှောနေသော architecture များနှင့် packaged app တစ်ခု၏ ဖိုင်တွဲ။ VM run များက runtime သည် log ကို မည်သည့်အခါ ရေးသည်ကိုလည်း
အတည်ပြုခဲ့ပါသည်- ပုံမှန် shutdown ဖြစ်ချိန်တွင်သာ၊ 24 နာရီအတွင်း အများဆုံး တစ်ကြိမ်၊ ဖိုင်ကို အစားထိုး၍၊ 32 KiB ထက် ဘယ်တော့မှ
မကျော်ဘဲ ထို build တွင် `AllowPotentiallyInsecureAutoNgenBehaviors` သတ်မှတ်ထားမှသာ ရေးပါသည်။

## USN ဂျာနယ် { #usn-journal }

[ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) ၏ usn crate သည်
[Sootmark usn](https://github.com/Sootmark/usn) ၏ ထိန်းသိမ်းထားသော fork ဖြစ်ပါသည်။ တကယ့် journal ခြောက်ခုပေါ်တွင် Juntei ၏
အချိန်ကို သိရှိသော parent path များသည် လွတ်လပ်သော parser တစ်ခုက path ကို ဖြေရှင်းနိုင်ခဲ့သည့်နေရာတိုင်းတွင် ကိုက်ညီခဲ့ပါသည်။ Juntei
သည် နှိုင်းယှဉ်မှုက ဖြေရှင်းမရဘဲ ချန်ထားခဲ့သော record 4,321 ခုကိုလည်း ဖြေရှင်းခဲ့ပါသည်။ ၎င်း၏ carver သည် `$MFT` ဒေတာ 880 MB ဖြင့်
စမ်းသပ်စဉ် မှားယွင်းသော record တစ်ခုမျှ မထုတ်ပေးခဲ့ပါ။

## ဖိုင်တွဲ အညွှန်းများ ($I30) { #directory-indexes-i30 }

[ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) ၏ mft crate ၏ `i30` module သည် INDX
record များနှင့် ၎င်းတို့၏ slack ကို ဖတ်ပါသည်။ ntfs-3g ဖြင့် တည်ဆောက်ထားသော volume ၏ `$I30` stream နှစ်ခု (Juntei ၏
`test_files/i30/`) နှင့် Windows ရေးသားထားသော အများသုံး `$I30` နမူနာ သုံးခုပေါ်တွင် ၎င်း၏ အသုံးပြုဆဲနှင့် slack ရှိ entry များသည်
Maxim Suhanov ၏ [dfir_ntfs](https://github.com/msuhanov/dfir_ntfs) ၏ entry များနှင့် အမည်များနှင့် အချိန်များ တူညီစွာ
ကိုက်ညီခဲ့ပါသည်။ dfir_ntfs က 32 bit ကျော်သော parent reference (parent ကို ထပ်ရေးသွားသော byte များ) ကို အစီရင်ခံသည့်နေရာတွင်
Juntei သည် parent ကို ဗလာထားပါသည်။

## Boot sector ($Boot) { #boot-sector-boot }

[ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) ၏ boot crate သည် Yamato
Security ၏ ကိုယ်ပိုင် ဖြစ်ပါသည်။ DFIR Artifact Museum ၏ အများသုံး `$Boot` ဖိုင် ငါးခု (Windows 10၊ 11 နှင့်
Server 2012 R2) ပေါ်တွင် field တိုင်းသည် ကိုးကား parser နှင့် ကိုက်ညီခဲ့ပါသည်။ 512-၊
1,024- နှင့် 4,096-byte sector များနှင့် 4 KiB မှ 64 KiB cluster များဖြင့် `mkntfs` ဖြင့် ပြုလုပ်ထားသော volume များပေါ်တွင် size များ၊ `$MFT` နှင့် `$MFTMirr`
cluster များနှင့် serial number များသည် The Sleuth Kit ၏ `fsstat` နှင့် ကိုက်ညီခဲ့ပါသည်။ Museum ၏ Windows 11 `$Boot`
တွင် တူညီသော host ၏ LNK ဖိုင်က မှတ်တမ်းတင်ထားသော volume serial number ရှိပြီး ဖိုင်ငါးခုလုံးတွင် တူညီသော boot code ရှိပါသည်။

## လုံခြုံရေးဖော်ပြချက်များ ($Secure:$SDS) { #security-descriptors-securesds }

[ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) ၏ secure crate သည် Yamato
Security ၏ ကိုယ်ပိုင် ဖြစ်ပါသည်။ Museum ၏ `$SDS` stream ငါးခု (descriptor 7,808 ခု၊ ACE 60,781 ခု) တွင်
security ID များ၊ hash များ၊ offset များ၊ owner များ၊ group များ၊ control flag များနှင့် ACE အရေအတွက်များသည် ကိုးကား parser
နှင့် ကိုက်ညီခဲ့ပြီး ACE တိုင်း၏ type၊ flag များ၊ mask၊ SID နှင့် object type များသည် `dissect.ntfs` နှင့် ကိုက်ညီခဲ့ပါသည်။ မှတ်တမ်းတင်ထားသော
hash တိုင်းသည် ၎င်း၏ descriptor ၏ hash ဖြစ်ပြီး mirror မိတ္တူတိုင်းသည် ၎င်း၏ entry နှင့် ကိုက်ညီကာ descriptor တိုင်းတွင် ၎င်း၏
callback ACE 3,384 ခု၏ condition များ အပါအဝင် SDDL ရှိပါသည်။

## SRUM { #srum }

[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) သည် Sootmark ၏
[ese](https://github.com/Sootmark/ese) နှင့် [srum](https://github.com/Sootmark/srum) crate များကို အခြေခံထားပါသည်။ တကယ့်
database 11 ခုတွင် ထုတ်ပေးခဲ့သော entry 45,255 ခုရှိ column တိုင်းသည် `dissect.esedb` က ဖော်ပြသော တန်ဖိုးများ၏
လွတ်လပ်သော decoding နှင့် ကိုက်ညီခဲ့ပါသည်။

## အသုံးပြုသူ ဝင်ရောက်မှု မှတ်တမ်း { #user-access-logging }

`parse-ese ual` သည် UAL database များကို တူညီသော ESE reader ဖြင့် ဖတ်ပါသည်။ တကယ့် database 16 ခု (row 308 ခု၊
၎င်းတို့အနက် 145 ခုသည် client row များ) တွင် value တိုင်းသည် `dissect.esedb` က ဖော်ပြသော တန်ဖိုးများ၏
လွတ်လပ်သော decoding နှင့် ကိုက်ညီခဲ့ပါသည်။ Client row တိုင်းတွင် အရေအတွက်ရှိသော နေ့များသည် `InsertDate` ၏ UTC နေ့မှ
`LastAccess` ၏ UTC နေ့အထိ ရှိခဲ့ပြီး ၎င်းတို့၏ ပေါင်းလဒ်သည် `TotalAccesses` နှင့် ညီခဲ့ပါသည်။

## Active Directory အကောင့်များ { #active-directory-accounts }

`parse-ese ntds` သည် `ntds.dit` ကို `gpo-analysis` နှင့် တူညီသော ESE reader နှင့် တူညီသော transaction log replay
ဖြင့် ဖတ်ပါသည်။ Principal တိုင်း၏ export လုပ်သော column တိုင်း (`SourceFile` နှင့် `Problems` မှလွဲ၍ အားလုံး) ကို
သီးခြားလွတ်လပ်သော ဖတ်ရှုမှုတစ်ခုနှင့် နှိုင်းယှဉ်ခဲ့ပါသည်- object များနှင့် ၎င်းတို့၏ attribute များအတွက် Fox-IT ၏
dissect.database 1.1 ကိုလည်းကောင်း၊ `link_table` ၏ row များအတွက် dissect ၏ ESE reader ကိုလည်းကောင်း အသုံးပြုခဲ့ပြီး
ထို row များကို impacket ၏ ESE reader (0.13.1) ကလည်း row တစ်ခုချင်းစီ တူညီစွာ ဖတ်ခဲ့ပါသည်။ နှိုင်းယှဉ်သည့် script
သည် group membership metadata၊ ဖျက်ခြင်းများ၏ replication metadata၊ LargeInteger အချိန်များနှင့် account နှင့် group
flag များကို Microsoft ၏ specification များအတိုင်း ကိုယ်တိုင် decode လုပ်ခဲ့ပါသည်။

| Database | Principal | နှိုင်းယှဉ်ခဲ့သော value | ကွာခြားမှု |
|---|---:|---:|---:|
| DFIR Artifact Museum domain controller၊ မူလအတိုင်း (`--no-log-replay`) | 97 | 4,365 | 0 |
| ထို database ပင်၊ log များကို replay လုပ်ပြီး (`ese-recover` ရေးသော မိတ္တူကို dissect က ဖတ်သည်) | 97 | 4,365 | 0 |
| GOAD domain controller (dissect.database ၏ test များ) | 183 | 8,235 | 0 |
| dissect.database ၏ `fve` နမူနာ | 93 | 4,185 | 0 |
| dissect.database ၏ `large` နမူနာ | 41,346 | 1,860,570 | 0 |

ESE reader နှစ်ခုသည် `link_table` ၏ row တိုင်း (row 84၊ 137၊ 90 နှင့် 29,063 ခု) တွင် ကိုက်ညီခဲ့ပါသည်။ GOAD
database တွင် ဖယ်ရှားထားသော group membership တစ်ခု ရှိပါသည်- ၎င်း၏ value ၏ metadata က ဖယ်ရှားချိန်ကို ၎င်း၏
`link_deltime` နှင့် တူညီသော စက္ကန့်အဖြစ် ဖော်ပြပါသည်။ မည်သည့် နမူနာတွင်မျှ constrained သို့မဟုတ် resource-based
delegation၊ group managed service account၊ သက်တမ်းကုန်ရက် ပါသော account သို့မဟုတ် deactivate လုပ်ထားသော membership
မပါသောကြောင့် unit test များက ၎င်းတို့ကို synthetic value များဖြင့် စစ်ဆေးပါသည်။ Test များသည် လျှို့ဝှက် attribute
(password hash များ၊ supplemental credential များ၊ trust နှင့် LSA secret value များ၊ PEK) ၏ value တစ်ခုမျှ မည်သည့်
output format ထဲသို့မျှ မရောက်ကြောင်းကိုလည်း စစ်ဆေးပါသည်။ AD LDS database ကို ဖော်ပြသော်လည်း မဖတ်ပါ။
ဖြတ်တောက်ခံထားရသော မိတ္တူများနှင့် ပျက်စီးနေသော မိတ္တူများသည် ဖတ်နိုင်သမျှကို ထိန်းထားပါသည်။ အသေးစိတ်နှင့် checksum
များသည် `test_files/ntds/README.md` တွင် ရှိပါသည်။

## ဝဘ် ဘရောက်ဇာများ { #web-browsers }

[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) သည် Sootmark ၏ browser၊ sqlite နှင့်
plist crate များ၏ ထိန်းသိမ်းထားသော fork ဖြစ်ပြီး အခြား Rust library တစ်ခုနှင့်လည်းကောင်း၊ တူညီသော database များပေါ်တွင်
Plaso၊ Velociraptor (SQLiteHunter) နှင့် Hindsight တို့နှင့်လည်းကောင်း နှိုင်းယှဉ်ပြီးနောက် ရွေးချယ်ခဲ့ခြင်း ဖြစ်ပါသည်။
`parse-sqlite browser` ကို database တစ်ခုစီ၏ မိတ္တူကို ၎င်း၏ `-wal` ဖိုင်နှင့်အတူ ဖတ်သော `sqlite3` library နှင့်
အများသုံး database 38 ခုပေါ်တွင် နှိုင်းယှဉ်ခဲ့ပါသည်: Plaso ၏ test ဖိုင်များ (Chrome 8 မှ 68၊ Firefox 2 မှ 118)၊
Chromium 150 နှင့် Firefox 140 တို့က ဖန်တီးထားသော profile များနှင့် ys-browser-parser ၏ form history test database
များ။ Visit 293 ခု၊ download 21 ခု၊ cookie 692 ခုနှင့် form entry 41 ခု အားလုံး ကိုက်ညီခဲ့ပါသည်။ ဖျက်ထားသော entry
များကို entry များ အမှန်တကယ် ဖျက်ခံထားရသည့်နေရာတွင်သာ ပြန်လည်ရယူခဲ့ပါသည်: Firefox 140 history မှ ဖျက်ထားသော
စာမျက်နှာ နှစ်ခုနှင့် visit နှစ်ခု (၎င်းတို့၏ အချိန်၊ URL နှင့် title များနှင့်အတူ) နှင့် test database များ၏ ဖျက်ထားသော
form entry များ ဖြစ်ပါသည်။

## Windows အချိန်လိုင်း { #windows-timeline }

`parse-sqlite activities-cache` သည် `ActivitiesCache.db` ကို
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) ၏ SQLite reader ဖြင့် `-wal` ဖိုင်ကို
အသုံးချကာ ဖတ်ပါသည်။ ၎င်းကို DFIR Artifact Museum ၏ အများသုံး database သုံးခု (Windows 10 မှ နှစ်ခုနှင့် table
အားလုံး `-wal` ဖိုင်ထဲတွင် ရှိသော Windows 11 မှ တစ်ခု) နှင့် synthetic database များပေါ်တွင် နှိုင်းယှဉ်ခဲ့ပါသည်:

- Database တစ်ခုစီ၏ မိတ္တူကို ၎င်း၏ `-wal` ဖိုင်နှင့်အတူ ဖတ်သော Python ၏ `sqlite3` library နှင့် field များကို
  သီးခြား decode လုပ်ပြီး နှိုင်းယှဉ်ခဲ့ရာ activity 84 ခု၏ value 2,637 ခု အားလုံးနှင့် synthetic record များ၏ value
  285 ခု အားလုံး ကိုက်ညီခဲ့ပါသည်။
- `dissect.database` ၏ ကိုယ်ပိုင် SQLite နှင့် WAL reader နှင့် နှိုင်းယှဉ်ရာ နှိုင်းယှဉ်ခဲ့သော value 1,255 ခု အားလုံး
  ကိုက်ညီခဲ့ပါသည်။
- Plaso ၏ `windows_timeline` parser နှင့် နှိုင်းယှဉ်ရာ ၎င်း၏ application-in-use event 33 ခုတွင် တူညီသော
  စတင်ချိန်များ၊ application များနှင့် ကြာချိန်များ ရှိပြီး ၎င်း၏ အခြား event 44 ခုတွင် တူညီသော စတင်ချိန်များ၊
  display name များနှင့် description များ ရှိပါသည် (base64 payload များက Plaso ၏ query ကို ရပ်တန့်စေသော setting
  activity များကို ဖယ်ထားသည့် မိတ္တူများမှ ဖတ်ခဲ့ပါသည်)။

Museum database များ၏ `-wal` ဖိုင်များရှိ commit လုပ်ထားသော state တိုင်း (commit 57 ခုနှင့် 146 ခု) ကိုလည်း
`sqlite3` ဖြင့် ဖတ်ခဲ့ပါသည်: ၎င်းတို့တွင် မည်သည့် activity ကိုမျှ မဖျက်ခဲ့ဘဲ Juntei ကလည်း တစ်ခုမျှ ပြန်လည်မရယူပါ။
Log များက ထိန်းသိမ်းထားသော row ဗားရှင်းဟောင်းများသည် table ထဲတွင် ရှိနေဆဲ activity များ၏ ယခင် state များ
ဖြစ်ပါသည်။ Synthetic database တွင် ဖျက်ထားသော activity နှင့် upload လုပ်ပြီးသော operation တို့သည် Juntei
ပြန်လည်ရယူသော row နှစ်ခု ဖြစ်ပါသည်။

## Capability Access Manager { #capability-access-manager }

`parse-sqlite capability-access` သည် `CapabilityAccessManager.db` နှင့်
`CapabilityConsentStorage.db` ကို [ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) ၏
SQLite reader ဖြင့် `-wal` ဖိုင်များကို အသုံးချကာ ဖတ်ပါသည်။ Commit လုပ်ခွင့်ပြုသော license ဖြင့် အများသုံး database
တစ်ခုမျှ မတွေ့သောကြောင့် row များ၏ အဓိပ္ပာယ်ကို Windows 11 lab VM (build 26300) ပေါ်တွင် စစ်ဆေးခဲ့ပါသည်- script များက
အချိန်များကို မှတ်တမ်းတင်နေစဉ် PowerShell နှင့် test program တစ်ခုက တည်နေရာကို အသုံးပြုသူအဖြစ်နှင့် SYSTEM အဖြစ်
အသုံးပြုခဲ့ပါသည်။ အသုံးပြုမှုတစ်ခုစီသည် ရပ်တန့်သည့်အခါ row တစ်ခု ရရှိခဲ့ပြီး ၎င်း၏ စတင်ချိန်နှင့် ရပ်တန့်ချိန်တို့သည်
မှတ်တမ်းတင်ထားသော အချိန်များနှင့် 0.05 စက္ကန့်အတွင်း ကိုက်ညီခဲ့ပါသည်။ `FileID` string များသည် `0000` နောက်တွင် program
ဖိုင်များ၏ SHA-1 (`sha1sum` ဖြင့် စစ်ဆေးထားသည်) ဆက်ပါသော string များ ဖြစ်ပြီး setting 14 ခုသည် registry ၏ `ConsentStore` key များ၏
`Value` (1 `Allow`၊ 2 `Deny`၊ 3 `Prompt`) နှင့် ကိုက်ညီခဲ့ပါသည်။

- Database တစ်ခုစီ၏ မိတ္တူကို ၎င်း၏ `-wal` ဖိုင်နှင့်အတူ ဖတ်သော Python ၏ `sqlite3` library နှင့် lookup များ၊
  အချိန်များ၊ SHA-1 နှင့် setting အမည်များကို သီးခြား decode လုပ်ပြီး နှိုင်းယှဉ်ရာ test database များ၏ live record
  44 ခု၏ value 434 ခု အားလုံး ကိုက်ညီခဲ့ပြီး စမ်းသပ်နေစဉ် ယူထားသော VM ၏ ကိုယ်ပိုင် database မိတ္တူ လေးခု (တစ်ခုလျှင်
  record 89 ခုအထိ) ၏ value တိုင်းလည်း ကိုက်ညီခဲ့ပါသည်။
- `-wal` ဖိုင်တစ်ခုစီ၏ commit လုပ်ထားသော state တိုင်းကို `sqlite3` ဖြင့် ဖတ်ခဲ့ပါသည်- Juntei က `-wal` frame များမှ
  ပြန်လည်ရယူသော ဖျက်ထားသည့် row များသည် ယခင် state တစ်ခုတွင် ရှိပြီး နောက်ဆုံး state တွင် မရှိပါ။ Commit
  မလုပ်ထားသော row သည် မည်သည့် state တွင်မျှ မရှိပါ။
- dissect.target ၏ `cam` plugin test နှင့် ၎င်း၏ test database (local တွင်သာ အသုံးပြုပြီး commit မလုပ်ထားပါ)- Edge
  microphone အသုံးပြုမှု၊ Sound Recorder အသုံးပြုမှုနှင့် identity row တို့ တူညီပြီး ၎င်း၏ live row သုံးခု၏ value 38
  ခု အားလုံး ကိုက်ညီခဲ့ပါသည်။

## Diagnostic ဒေတာ { #diagnostic-data }

`parse-sqlite event-transcript` သည် `EventTranscript.db` ကို တူညီသော SQLite reader ဖြင့် ဖတ်ပါသည်။ ၎င်းကို
Plaso ၏ အများသုံး database (Windows 10၊ event 2,526 ခု)၊ Windows 11 lab VM ၏ database (event 22 ခု၊ ၎င်း၏ `-wal`
ဖိုင်နှင့်အတူ) နှင့် synthetic database များပေါ်တွင် နှိုင်းယှဉ်ခဲ့ပါသည်:

- Plaso ၏ test နှင့်- event 2,526 ခုနှင့် ပထမ event ၏ အမည်၊ hash၊ အချိန်၊ keyword များ၊ logging binary များ၊
  producer၊ provider group၊ payload အရွယ်အစား၊ iKey နှင့် version တို့ ကိုက်ညီခဲ့ပါသည်။
- Database တစ်ခုစီ၏ မိတ္တူကို ၎င်း၏ `-wal` ဖိုင်နှင့်အတူ ဖတ်သော Python ၏ `sqlite3` library နှင့် အချိန်များ၊
  lookup များ၊ tag များနှင့် payload များကို သီးခြား decode လုပ်ပြီး နှိုင်းယှဉ်ရာ test database များ၏ live event
  2,543 ခု၏ value 50,860 ခု အားလုံးနှင့် VM ၏ event 22 ခု၏ value 440 ခု အားလုံး ကိုက်ညီခဲ့ပါသည်။
- Synthetic database ၏ `-wal` ဖိုင်ရှိ commit လုပ်ထားသော state တိုင်းကို `sqlite3` ဖြင့် ဖတ်ခဲ့ပါသည်- Juntei က
  `-wal` frame တစ်ခုမှ ပြန်လည်ရယူသော ဖျက်ထားသည့် event သည် ယခင် state တစ်ခုတွင် ရှိပြီး နောက်ဆုံး state တွင်
  မရှိပါ။ Commit မလုပ်ထားသော event သည် မည်သည့် state တွင်မျှ မရှိပါ။

Plaso ၏ database တွင် event တိုင်း၏ `timestamp` သည် ၎င်း၏ payload ၏ `time` ဖြစ်ပါသည်။ Lab VM ပေါ်တွင် event
အချိန်များသည် system နာရီထက် 4 ရက် 10 နာရီ နောက်ကျနေခဲ့ပြီး event တိုင်းအတွက် ပမာဏ တူညီခဲ့ပါသည်။
`AppInteractivitySummary` payload တစ်ခု၏ `AggregationStartTime` က system နာရီကို ပြခဲ့ပါသည်။

## Windows အသိပေးချက်များ { #windows-notifications }

`parse-sqlite notifications` သည် `wpndatabase.db` ကို
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) ၏ SQLite reader ဖြင့် `-wal` ဖိုင်ကို
အသုံးချကာ ဖတ်ပါသည်။ ၎င်းကို Plaso ၏ အများသုံး Windows 10 database နှင့် test များအတွက် ပြုလုပ်ထားသော database
များပေါ်တွင် နှိုင်းယှဉ်ခဲ့ပါသည်: PowerShell မှ app ID သုံးခုဖြင့် ထုတ်ခဲ့သော စိတ်ကူးယဉ် toast များအတွက် Windows 11
build 26300 က lab VM ပေါ်တွင် သိမ်းဆည်းခဲ့သည်ကို ပြန်လည်ပြုလုပ်ထားသော database နှစ်ခု (ပြောင်းလဲမှုတိုင်း `-wal`
ဖိုင်ထဲတွင် ရှိနေဆဲ ဖြစ်သော တစ်ခုနှင့် condense လုပ်ခြင်း၊ ဖယ်ရှားခြင်းများနှင့် checkpoint တစ်ခုအပြီး တစ်ခု) နှင့်
notification အမျိုးအစားတိုင်း၊ ပုံမှန်မဟုတ်သော value များနှင့် ပျက်စီးနေသော payload များ ပါဝင်သော synthetic database
များ ဖြစ်ပါသည်။

- Juntei နှင့် code မျှဝေမထားသော Python script တစ်ခုသည် database တစ်ခုစီ၏ မိတ္တူကို Python ၏ `sqlite3` library
  ဖြင့် ဖတ်ပြီး အချိန်များကို ကိုယ်တိုင် ပြောင်းလဲကာ payload များကို ElementTree ဖြင့် ဖတ်ခဲ့ပါသည်: live record 122 ခု၏
  value 1,566 ခု အားလုံးသည် တစ်ခုမှလွဲ၍ ကိုက်ညီခဲ့ပါသည်။ ထိုတစ်ခုမှာ synthetic payload တစ်ခု၏ document type
  declaration က သတ်မှတ်ထားသော entity တစ်ခု ဖြစ်ပြီး ElementTree က ၎င်းကို ချဲ့ထွင်ဖော်ပြသော်လည်း Juntei က
  ရေးထားသည့်အတိုင်း ထားပါသည်။ အခြား app များ၏ တကယ့် notification များ ပါဝင်သော lab VM ၏ ကိုယ်ပိုင် database ၏
  မိတ္တူ လေးခု (ထုတ်ပြန်ထားခြင်း မရှိ) တွင် record 263 ခုမှ 274 ခုအထိနှင့် value အများဆုံး 2,724 ခုအထိ တစ်ခုစီ
  ကိုက်ညီခဲ့ပါသည်။
- `-wal` ဖိုင်တစ်ခုစီ၏ commit လုပ်ထားသော state တိုင်းကို `sqlite3` ဖြင့် ဖတ်ခဲ့ပါသည်: Juntei က ပြဿနာမရှိဘဲ
  ပြန်လည်ရယူသော ဖျက်ထားသည့် notification တစ်ခုစီသည် ယခင် state တစ်ခု၏ row ဖြစ်ပြီး ID၊ အမျိုးအစား၊ order၊ tag၊
  ရောက်ရှိချိန်နှင့် payload တူညီပါသည် (replay နှစ်ခုတွင် 2 ခုအနက် 2 ခုနှင့် 34 ခုအနက် 33 ခု၊ VM မှ မိတ္တူတစ်ခုတွင်
  79 ခုအနက် 77 ခု)။ ကျန်သည်များမှာ row တစ်ခုနှင့် ပုံသဏ္ဌာန် ကိုက်ညီသော်လည်း မှန်ကန်သော အချိန် မပါသည့်အရာများ ဖြစ်ပြီး
  ထိုအကြောင်းကို `Problems` တွင် ဖော်ပြပါသည်။
- Plaso ၏ database အတွက် test value များ (ပထမ handler နှင့် toast ကို ၎င်းတို့၏ အချိန်များနှင့်အတူ) တူညီပါသည်။
- Lab VM ပေါ်တွင် toast တစ်ခုစီ၏ ရောက်ရှိချိန်သည် script က ၎င်းကို မထုတ်မီနှင့် ထုတ်ပြီးနောက် log မှတ်ခဲ့သော
  အချိန်များကြားတွင် ရှိခဲ့ပြီး သက်တမ်းကုန်ချိန်သည် script သတ်မှတ်ခဲ့သည့်အချိန် (သို့မဟုတ် ရက်သုံးရက်အကြာ) ဖြစ်ခဲ့ကာ
  boot အချိန်သည် WMI ဖော်ပြခဲ့သည့်အချိန်နှင့် ကိုက်ညီခဲ့ပြီး handler တစ်ခု၏ ဖန်တီးချိန်သည် app ၏ ပထမဆုံး toast နှင့်
  ကိုက်ညီခဲ့ပါသည်။

## Internet Explorer နှင့် legacy Edge (WebCache) { #internet-explorer-and-legacy-edge-webcache }

`parse-ese webcache` သည် `WebCacheV01.dat` ကို
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) ဖြင့် ဖတ်ပါသည်။ ၎င်းကို Plaso ၏ အများသုံး
WebCache database နှစ်ခုပေါ်တွင် `dissect.database` ၏ ESE reader နှင့် နှိုင်းယှဉ်ခဲ့ပါသည်: Internet Explorer 11 ၏
database တစ်ခုနှင့် legacy Edge ၏ history၊ download များနှင့် cookie များ ပါဝင်သော Windows 10 ၏ dirty database
တစ်ခု ဖြစ်ပါသည်။ Row 4,156 ခု အားလုံးသည် value တစ်ခုချင်းစီအထိ ကိုက်ညီခဲ့ပါသည်: container 44 ခု၊ history entry
182 ခု၊ download 6 ခု၊ cookie 170 ခုနှင့် အခြား entry 3,754 ခု။ နှိုင်းယှဉ်မှုသည် download record များကို ကိုယ်ပိုင်နည်းဖြင့်
သီးခြား decode လုပ်ခဲ့ပါသည်။ Database များက ဖျက်ထားသည်ဟု အမှတ်အသားပြုထားသော record များကို နှစ်ဖက်စလုံးမှ
ချန်လှပ်ထားခဲ့ပါသည်။

## Windows Search အညွှန်း { #windows-search-index }

`parse-ese windows-search` သည် `Windows.edb` ကို
[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) ၏ ESE reader ဖြင့် ဖတ်ပါသည်။ ၎င်းကို dirty
အဖြစ် ထားရှိသော အများသုံး အညွှန်း သုံးခုပေါ်တွင် libyal ၏ `esedbexport` နှင့် Stroz Friedberg ၏ SIDR တို့နှင့်
နှိုင်းယှဉ်ခဲ့ပါသည်: Plaso ၏ Windows 7 အညွှန်း (`SystemIndex_0A`) နှင့် DFIR Artifact Museum ၏ Windows 10 နှင့်
Windows 11 အညွှန်းများ (`SystemIndex_PropertyStore`၊ ESE format revision 110 နှင့် 200) ဖြစ်ပါသည်။ Path၊ ပိုင်ရှင်၊
အမျိုးအစား၊ ကွန်ပျူတာ အမည်၊ အရွယ်အစားနှင့် အချိန်တိုင်း နှိုင်းယှဉ်ရာတွင် တူညီခဲ့ပါသည်: Windows 11 property store ၏
value 6,691 ခုကို `esedbexport` နှင့်၊ Windows 10 property store ၏ value 6,332 ခုကို SIDR နှင့်၊ Windows 7 string
များကို ၎င်းတို့၏ encoding သုံးမျိုးဖြင့် `esedbexport` နှင့် နှိုင်းယှဉ်ခဲ့ပါသည်။ Windows 10 အညွှန်း၏ တစ်စိတ်တစ်ပိုင်းသည်
၎င်း၏ branch page များက မရောက်ရှိသော leaf page များတွင်သာ ရှိပါသည်။ Tool နှစ်ခုလုံးက ၎င်းတို့ကို ဖတ်ပြီး Juntei
ကလည်း ဖတ်ပါသည်။ Gatherer column တစ်ခုသည် ဒီဇိုင်းအရ ကွဲပြားပါသည်: item ကို crawl လုပ်ပြီးသည်နှင့် ESE က `Priority`
ကို NULL အဖြစ် အမှတ်အသားပြုပြီး tool နှစ်ခုလုံးက ၎င်းကို record ထဲတွင် ကျန်ရှိသော byte များမှ ပုံနှိပ်ဖော်ပြပါသည်။

`parse-sqlite windows-search` သည် Windows 11 22H2 နှင့် နောက်ပိုင်း၏ SQLite အညွှန်းကို
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) ၏ SQLite reader ဖြင့် ဖတ်ပါသည်။ DFIR Artifact
Museum ၏ 22H2 database အတွဲပေါ်တွင် ၎င်းကို `Windows-gather.db` ကို ဖွင့်ရန် gatherer ၏ linguistic collation ကို
register လုပ်ထားရန် လိုအပ်သော Python ၏ `sqlite3` module နှင့်လည်းကောင်း၊ value တိုင်းကို ၎င်း၏ metadata row က
အမည်ဖော်ပြထားသော variant type အတိုင်း သီးခြားလွတ်လပ်စွာ decode လုပ်ခြင်းနှင့်လည်းကောင်း နှိုင်းယှဉ်ခဲ့ပါသည်။ Item
572 ခုလုံး ကိုက်ညီခဲ့ပြီး property value 20,646 ခုလုံးနှင့် gatherer row 572 ခုလည်း ကိုက်ညီခဲ့ပါသည်: CSV value 13,536
ခုနှင့် JSON value 25,954 ခု ဖြစ်ပါသည်။ `Windows.db` ကိုသာ ဖတ်သော Fox-IT ၏ dissect.target `search` plugin သည်
path၊ အရွယ်အစား၊ အမျိုးအစား၊ summary နှင့် အချိန် 3,736 ခုတွင် ကိုက်ညီခဲ့ပါသည် (၎င်း၏ floating-point ပြောင်းလဲမှုကြောင့်
ဆုံးရှုံးသော 2 microsecond အတွင်း)။ ၎င်း၏ ကိုယ်ပိုင် SQLite reader သည် SQLite နှင့် Juntei ဖတ်သော interior b-tree
cell များတွင် သိမ်းဆည်းထားသည့် value 227 ခုကို ကျော်သွားပါသည်။ နောက်ဆုံး row များသည် ၎င်း၏ write-ahead log များတွင်သာ
ရှိသော synthetic database အတွဲကို မည်သည့် ဖိုင်ကိုမျှ မပြောင်းလဲဘဲ SQLite ဖတ်သကဲ့သို့ ဖတ်ခဲ့ပါသည်။

## Outlook { #outlook }

`parse-file outlook` သည် PST၊ OST၊ `.msg` နှင့် `.oft` ဖိုင်များကို
[ys-outlook-parser](https://github.com/Yamato-Security/ys-outlook-parser) ဖြင့် ဖတ်ပါသည်။ ၎င်း၏ PST နှင့် OST
reader သည် Microsoft ၏ [outlook-pst-rs](https://github.com/microsoft/outlook-pst-rs) ၏ fork ဖြစ်ပြီး ၎င်း၏ `.msg`
reader ကို Microsoft ၏ open specification များမှ ရေးသားထားပါသည်။

- **PST နှင့် OST**: အများသုံး PST နှင့် OST ဖိုင် 66 ခု (Apache Tika၊ artemis၊ Aspose.Email ၏ ဥပမာများ၊ DFIR
  Artifact Museum၊ Enron၊ GroupDocs ၏ ဥပမာများ၊ java-libpst၊ libyal ၏ test data၊ outlook-pst-rs နှင့်
  pst-extractor) ကို libpff နှင့် property တစ်ခုချင်းစီ နှိုင်းယှဉ်ခဲ့ပါသည်: store၊ ဖိုင်တွဲ၊ message၊ လက်ခံသူနှင့်
  ပူးတွဲဖိုင် တိုင်း၏ property တိုင်းနှင့် ပူးတွဲဖိုင်တိုင်း၏ data။ အချက်အလက် 324,175 ခု တူညီခဲ့ပြီး ရှင်းလင်းချက်
  မရှိဘဲ ကွဲပြားသည့် အချက် တစ်ခုမျှ မရှိပါ။ ကျန်အချက်များမှာ ys-outlook-parser တစ်ခုတည်းသာ ဖတ်နိုင်သော အရာများ
  (libpff မအောင်မြင်သော message များ၊ လက်ခံသူများနှင့် ပူးတွဲဖိုင်များ၏ အချက် 15,846 ခုနှင့် ၎င်း မဖွင့်နိုင်သော
  store တစ်ခု၏ အချက်များ၊ ဝှက်ထားသော item များ၏ အချက် 8,223 ခု)၊ row များက မရှိကြောင်း ဖော်ပြထားသော်လည်း
  libpff က ဗလာ သို့မဟုတ် သုည အဖြစ် ပေးသော လက်ခံသူ cell များ (49,077)၊ MAPI ကဲ့သို့ တွက်ချက်ထားသော ဖိုင်တွဲ
  entry id များနှင့် type များ (2,004) နှင့် libpff က ၎င်းတို့၏ raw data အဖြစ် ပေးသော object များနှင့် ထည့်သွင်းထားသော
  message များ (480) ဖြစ်ပါသည်။ ဖိုင်နှစ်ခုကို reader နှစ်ခုစလုံး လုံးဝ မဖတ်နိုင်ပါ။
- **`.msg` နှင့် `.oft`**: message များ၊ လက်ခံသူများနှင့် ပူးတွဲဖိုင်များ 2,404 ခုနှင့် property 41,002 ခု ပါဝင်သော
  အများသုံး ဖိုင် 214 ခုကို extract-msg နှင့် နှိုင်းယှဉ်ခဲ့ပါသည်: အချက် 110,114 ခု တူညီခဲ့ပြီး ကွဲပြားသော 791 ခု
  တစ်ခုစီတိုင်းကို ရှင်းပြနိုင်ပါသည်: 601 ခုမှာ အချိန်များဆိုင်ရာ extract-msg ၏ အမှားများ၊ 35 ခုမှာ ၎င်းက မှားယွင်းသော
  code page ဖြင့် decode လုပ်သော ANSI ဖိုင်များမှ လာခြင်း ဖြစ်ပြီး ကျန်အချက်များမှာ ၎င်းက ချန်လှပ်သော သို့မဟုတ်
  ထပ်ထည့်သော အရာများ ဖြစ်ပါသည်။
- **ပျက်စီးနေသော input**: mutate လုပ်ထားသော `.msg` ဖိုင် 260,000 ကျော်နှင့် mutate လုပ်ထားသော PST 160,000 ခုနှင့်
  crafted ဖိုင်များကို crash၊ hang သို့မဟုတ် အကန့်အသတ်မဲ့ memory အသုံးပြုမှု မရှိဘဲ ဖတ်ခဲ့ပါသည်။

## LNK ဖြတ်လမ်းများ { #lnk-shortcuts }

[ys-lnk-parser](https://github.com/Yamato-Security/ys-lnk-parser) သည်
Sootmark ၏ [shell](https://github.com/Sootmark/shell) crate ၏ ထိန်းသိမ်းထားသော fork ဖြစ်ပါသည်။ ၎င်းကို အများသုံး shortcut
1,118 ခုဖြင့် နှိုင်းယှဉ်ခဲ့ပါသည်။ ကိုးကား parser နှင့် မျှဝေသော CSV column 30 ခုထဲမှ တစ်ခုချင်း တန်ဖိုး 16 ခု ကွဲပြားခဲ့ပါသည်:
ပျက်စီးနေသော၊ ဖြတ်တောက်ခံရသော၊ placeholder၊ MTP သို့မဟုတ် Control Panel item များ ပါဝင်သော target path 13 ခု၊ မသိသော
သို့မဟုတ် ဖြတ်တောက်ခံရသော block များ ပါဝင်သော extra-data-block list နှစ်ခုနှင့် ကိုးကား parser က မတူညီသော byte များမှ
ဖတ်ခဲ့သော MFT reference တစ်ခု ဖြစ်ပါသည်။ Juntei သည် ပျက်စီးနေသော ဖွဲ့စည်းပုံများကို တိတ်တဆိတ် normalize မလုပ်ဘဲ အစီရင်ခံပါသည်။

## Jump Lists { #jump-lists }

[ys-jump-lists-parser](https://github.com/Yamato-Security/ys-jump-lists-parser) သည် Sootmark ၏
compound-file နှင့် Jump List လုပ်ငန်းကို အသုံးပြုပြီး ထည့်သွင်းထားသော link များကို `ys-lnk-parser` ဖြင့် decode လုပ်ပါသည်။ အများသုံး
Jump List 77 ခုတွင် 100 ns အထိ timestamp များ အပါအဝင် မျှဝေထားသော နှိုင်းယှဉ် cell 13,057 ခုလုံးသည် ကိုးကား parser နှင့်
ကိုက်ညီခဲ့ပါသည်။ ကိုးကား parser က ငြင်းပယ်ခဲ့သော ဖိုင်ခြောက်ခု (ဗလာ custom list များ၊ footer ပျောက်နေခြင်း သို့မဟုတ်
Jump List မဟုတ်သော ဖိုင်) ကို Juntei က decode လုပ်ခဲ့ခြင်း သို့မဟုတ် ရှင်းလင်းစွာ အစီရင်ခံခဲ့ခြင်း ဖြစ်ပါသည်။

## Notepad tab များ { #notepad-tabs }

`parse-file notepad-tabs` သည် ဖိုင်များကို ကိုယ်တိုင် ဖတ်သည်။ ogmini နှင့် AbdulRhman Alfaifi တို့၏ format ဖော်ပြချက်များမှ နှိုင်းယှဉ်ရန်အတွက် ရေးထားပြီး Juntei နှင့် code မျှဝေမထားသော သီးခြား Python reader တစ်ခုသည် lab၊ ogmini နှင့် synthetic စမ်းသပ်ဖိုင်များ၏ record 63 ခုရှိ field 1,449 ခုလုံးတွင်လည်းကောင်း၊ lab session ၏ နောက်ထပ် snapshot လေးခုတွင်လည်းကောင်း တူညီသော value ကို ပေးသည်။ ကွာခြားချက်များသည် ပျက်စီးနေသော synthetic ဖိုင်များတွင်သာ ရှိပြီး ထိုနေရာတွင် Juntei သည် ဖတ်နိုင်သမျှကို ထိန်းထားသော်လည်း ပိုတင်းကျပ်သော reader က မထိန်းပါ- ပြတ်နေသော စာသား၊ ပြတ်နေသော edit chunk ၏ ဖတ်နိုင်သော အပိုင်း၊ tab ဖိုင်မရှိသော state ဖိုင်များ၏ record များ၊ ပြတ်နေသော window copy ၏ record များနှင့် tab စာရင်း ပြည့်စုံသော တစ်ခုတည်းသော window copy (၎င်း၏ CRC32 စစ်ဆေးမှု မအောင်မြင်ပါ) က နေရာချထားသော tab။ ခုနှစ် 9999 ကျော်သော ဖိုင်အချိန်သည် Juntei တွင် ဗလာဖြစ်ပြီး problem တစ်ခုနှင့်အတူ ပါသည်။

source မှ build လုပ်ထားသော Alfaifi ၏ [notepad_parser](https://github.com/AbdulRhmanAlfaifi/notepad_parser) 0.2.0 သည် tab ဖိုင် 125 ခုကို ဖတ်သည်- session ၏ အချိန်မှတ် ရှစ်ခုရှိ lab ဖိုင်များ၊ ogmini ၏ ဖိုင်များ၊ synthetic ဖိုင်များနှင့် notepad_parser ၏ ကိုယ်ပိုင် နမူနာများ၊ ၎င်းတို့ထဲမှ ကြီးမားသော နမူနာများကို Juntei ၏ စမ်းသပ်မှုများတွင် ထည့်မထားပါ။ နှိုင်းယှဉ်ခဲ့သော value 1,541 ခုလုံးသည် Juntei ၏ value များနှင့် ကိုက်ညီသည်- tab အမျိုးအစား၊ path၊ အရွယ်အစား၊ ဖိုင်အချိန် (notepad_parser ပြသသည့်အတိုင်း စက္ကန့်အထိ)၊ SHA-256၊ encoding၊ line ending များ၊ edit chunk များကို အသုံးချထားသော စာသား၊ chunk အရေအတွက်နှင့် state ဖိုင်မရှိသော tab များအတွက် selection နှင့် ဆက်တင်များ။

lab ဖိုင်များသည် VM ပေါ်တွင် keystroke များဖြင့် မောင်းနှင်ခဲ့သော Windows 11 ပေါ်ရှိ Notepad 11.2609 မှ ဖြစ်သည်။ file tab တစ်ခုစီ၏ သိမ်းထားသော အချိန်သည် Notepad က ဖိုင်ကို မဖွင့်မီ သတ်မှတ်ထားသည့်အတိုင်း သို့မဟုတ် Notepad ၏ ကိုယ်ပိုင် save က ချန်ထားခဲ့သည့်အတိုင်း ဖိုင်၏ နောက်ဆုံး ရေးသားချိန်နှင့် 100 နာနိုစက္ကန့်အထိ တူညီပြီး tab တိုင်း၏ replay လုပ်ထားသော စာသားသည် ရိုက်ထည့်ခဲ့သည့်အရာနှင့် ကိုက်ညီသည်။

## အမှိုက်ပုံး (Recycle Bin) { #recycle-bin }

`parse-file recycle-bin` သည် Juntei ၏ ကိုယ်ပိုင် parser ဖြစ်ပါသည်။ [rifiuti2](https://github.com/abelcheung/rifiuti2) ၏
အများသုံး sample များပေါ်တွင် rifiuti2 ဖတ်နိုင်သော record တိုင်း၏ ဖျက်ချိန် (rifiuti2 ပြသသည့်အတိုင်း စက္ကန့်အထိ)၊
အရွယ်အစားနှင့် path တို့သည် တူညီခဲ့ပါသည်- Windows Vista နှင့် Windows 10 `$I` ဖိုင်များ ပါသော ဖိုင်တွဲ သုံးခုမှ
record 25 ခု ဖြစ်ပါသည်။ Juntei သည် rifiuti2 ငြင်းပယ်သည့်အရာများကိုလည်း ဖတ်ပါသည်- `$I` ဗားရှင်း နှစ်မျိုးလုံး ရောနှောနေသော
ဖိုင်တွဲ၊ path မပါသော `$I` header နှင့် ဖြတ်တောက်ခံထားရသော record များ ဖြစ်ပြီး တစ်ခုချင်းစီ၏ ပျက်စီးမှုကို
အစီရင်ခံပါသည်။ Plaso ၏ test ဒေတာရှိ `$I` ဖိုင်များသည် Plaso ၏ test များ မျှော်လင့်ထားသော အချိန်၊ အရွယ်အစားနှင့်
path များကို ပေးပါသည်။

## RDP ဘစ်မက် ကက်ရှ် { #rdp-bitmap-cache }

`parse-file rdp-cache` သည် Juntei ၏ ကိုယ်ပိုင် parser ဖြစ်ပါသည်။ CODE BLUE 2026 CTF collection ၏ host ခြောက်ခုအနက်
တစ်ခုဖြစ်သော kofu ပေါ်တွင် ၎င်း၏ `Cache????.bin` ဖိုင် သုံးခုမှ tile 1,911 ခုစလုံးသည်
[bmc-tools](https://github.com/ANSSI-FR/bmc-tools) ထုတ်ပေးသော ပုံနှင့် pixel တိုင်း တူညီပါသည်။ ApoorvCTF 2025 ၏
"Phantom Connection" challenge ၏ အများသုံး `Cache0000.bin` မှ tile 1,980 ခုလည်း ထိုနည်းတူ ဖြစ်ပြီး ၎င်းတို့အနက်
105 ခုသည် 64 × 48 pixel ဖြစ်ပါသည်။ bmc-tools သည် tile တိုင်းကို 64 pixel အကျယ်ဟု ယူဆ၍ ဖတ်သောကြောင့် မျက်နှာပြင်၏
ညာဘက်အစွန်းရှိ ပိုကျဉ်းသော tile များသည် စောင်းနေသကဲ့သို့ ထွက်လာပါသည်။ Juntei မူ tile တစ်ခုစီကို ၎င်း၏ ကိုယ်ပိုင်
အကျယ်ဖြင့် ဖတ်ပါသည်။

tile များ ပါဝင်သော အများသုံး `.bmc` cache ကို မတွေ့ရှိခဲ့ပါ- အထက်ပါ sample များတွင် Windows 10 နှင့် နောက်ပိုင်း
အခြား client များကဲ့သို့ ဗလာ `bcache24.bmc` တစ်ခုသာ ရှိပါသည်။ ထို့ကြောင့် `.bmc` ဖတ်ခြင်းကို format အတိုင်း
တည်ဆောက်ထားသော ဖိုင်များဖြင့် စမ်းသပ်ခဲ့ပါသည်- color depth လေးမျိုးလုံး၏ compress မလုပ်ထားသော tile များ၊ နောက်တွင်
ယခင် tile ၏ အဆုံးပိုင်း လိုက်ပါလာသော သေးငယ်သည့် tile များ၊ ပျက်စီးနေသော slot များနှင့် MS-RDPBCGR 3.1.9 ၏ order
တိုင်းကို အသုံးပြုသော ကျပန်း RLE-compressed 16-bit tile 3,000 ခု ဖြစ်ပါသည်။ ထို tile များတွင် tile ၏ ပထမ row ၏
အဆုံးကို ကျော်လွန်သွားသော order မရှိပါ။ Juntei နှင့် bmc-tools တို့သည် 3,000 ခုစလုံးကို တူညီသော pixel များအဖြစ်
decode လုပ်ပါသည်။ order တစ်ခုသည် ပထမ row တွင် စတင်ပြီး ထို row ကို ကျော်လွန်၍ ဆက်သွားသည့်အခါ နှစ်ခု၏ ရလဒ်
ကွဲပြားပါသည်- Juntei သည် order တစ်ခုလုံးအတွက် ပထမ row ၏ စည်းမျဉ်းများကို ဆက်ထိန်းထားသော specification နှင့်
FreeRDP ၏ decoder ကို လိုက်နာပြီး bmc-tools မူ order ၏ အလယ်တွင် စည်းမျဉ်းကို ပြောင်းလဲပါသည်။

## Thumbnail cache များ { #thumbnail-caches }

`parse-file thumbcache` သည် Juntei ၏ ကိုယ်ပိုင် parser ဖြစ်ပါသည်။ နှိုင်းယှဉ်ရန်အတွက် Python ဖြင့် ရေးသားထားပြီး Juntei
နှင့် code မျှဝေခြင်း မရှိသော သီးခြားလွတ်လပ်သည့် ဖတ်ရှုမှုတစ်ခုသည် format ဗားရှင်းတိုင်း၏ cache များရှိ entry နှင့်
index entry 830 ခု (field 18,234 ခု) ၏ field တိုင်းတွင် တူညီသော value ကို တွေ့ရှိပါသည်- DFIR Artifact Museum ၏
Windows 10 နှင့် Windows 11 cache များ၊ [dissect.thumbcache](https://github.com/fox-it/dissect.thumbcache) ၏
Windows Vista၊ 7၊ 8.1၊ 10 နှင့် 11 test cache များ၊ dfirlabs ၏
[Greendale specimens](https://github.com/dfirlabs/greendale-specimens) ၏ Windows 7 cache များ၊ စမ်းသပ်မှုအတွက်
ပြုလုပ်ထားသော ပုံများ၏ thumbnail များကို မဖန်တီးမီနှင့် ဖန်တီးပြီးနောက် lab VM ပေါ်ရှိ Windows 11 version 26H2 က
ရေးခဲ့သော cache များနှင့် Windows Vista မှ 11 အထိ synthetic cache များ ဖြစ်ပါသည်။ Windows ရေးခဲ့သော cache များ၏
header နှင့် data checksum တိုင်း ကိုက်ညီပြီး ၎င်းတို့မှ carve လုပ်ခဲ့သော entry တစ်ခုမျှ မရှိပါ။ Juntei ၏
စမ်းသပ်မှုများတွင် DFIR Artifact Museum ၏ Windows 11 cache များ၊ lab VM မှ test ပုံ သုံးပုံ၏ entry များနှင့်
ပျက်စီးနေသော ဖိုင်များ ပါဝင်သည့် synthetic cache များ ပါဝင်ပါသည်။

သီးခြား program အဖြစ် run ထားသော dissect.thumbcache သည် တူညီသော entry 820 ခုကို တူညီသော cache ID များ၊
identifier များ၊ extension များနှင့် ပုံ၏ SHA-256 များဖြင့် ဖတ်ပါသည်။ ၎င်းသည် Windows 8 cache များ (format version
30) ကို မဖတ်ပါ။ တူညီသော index entry များကိုလည်း ဖတ်ပါသည်။ ခြွင်းချက်မှာ Windows 8.1 index များ ဖြစ်ပြီး ထိုနေရာတွင်
၎င်းသည် slot တိုင်းကို 4 byte နောက်ကျ၍ ဖတ်ပါသည်- ထိုနေရာရှိ ၎င်း၏ cache ID များတွင် flag byte များ ပါနေပြီး ၎င်း၏
ကိုယ်ပိုင် Windows 8.1 test index မှ ၎င်းဖတ်သော cache ID 51 ခုအနက် တစ်ခုမျှ ဘေးရှိ cache များထဲမှ entry တစ်ခု၏ ID မဟုတ်ပါ။ Juntei
သည် slot များကို byte 120 မှ စ၍ ဖတ်ပါသည်- ၎င်းသည် slot အရေအတွက်နှင့် ဖိုင်အရွယ်အစားအရ slot များ ရှိရမည့်နေရာ
ဖြစ်ပြီး ၎င်းတို့၏ offset များက တူညီသော cache ID ပါသည့် entry များကို ညွှန်ပြသည့်နေရာလည်း ဖြစ်ပါသည်။ Windows 8
ရေးခဲ့သော cache များကို မရရှိခဲ့ပါ။ synthetic cache များသည် libwtcdb ၏ ဖော်ပြချက်အတိုင်း ဖြစ်ပါသည်။

cache ID များသည် Windows Search ထိန်းထားသော ID များ ဖြစ်ပါသည်။ lab VM ပေါ်တွင် Windows က ၎င်း၏ thumbnail API
(`IThumbnailCache`) မှတစ်ဆင့် ပြန်ပေးခဲ့သော thumbnail ID များနှင့် ဖိုင်များ၏ `System.ThumbnailCacheId` တို့သည်
၎င်းတို့၏ entry များ၏ `CacheID` value များ ဖြစ်ခဲ့ပြီး VM ၏ `Windows.db` ရှိ item 13 ခုသည် ၎င်း၏ cache များနှင့်
ချိတ်ဆက်ပါသည်။ DFIR Artifact Museum ၏ Windows 11 နှင့် Windows 10 အညွှန်းများသည် item 7 ခုနှင့် 8 ခုကို
(နောက်တစ်ခုမှာ ၎င်း၏ clean နှင့် dirty မိတ္တူ နှစ်ခုစလုံးတွင်) ချိတ်ဆက်ပြီး Greendale ၏ Windows 7 အညွှန်းသည် 5 ခုကို
ချိတ်ဆက်ပါသည်။ [Thumbnail တစ်ခုကို ၎င်း၏ ဖိုင်နှင့် ချိတ်ဆက်ခြင်း](../artifacts/thumbcache.md#link-a-thumbnail-to-its-file)
တွင် ဖော်ပြထားသည့်အတိုင်း ဖြစ်ပါသည်။

## ShimCache { #shimcache }

[ys-shimcache-parser](https://github.com/Yamato-Security/ys-shimcache-parser) သည် Security Ronin ၏
[shimcache-forensic](https://github.com/SecurityRonin/shimcache-forensic) ၏ registry-hive နှင့်
transaction-log ပံ့ပိုးမှုပါသော ထိန်းသိမ်းထားသည့် fork ဖြစ်ပါသည်။ အများသုံး `SYSTEM` hive 20 ခု (control set 24 ခုနှင့် entry 7,290 ခု) နှင့်
သီးခြား AppCompatCache value 17 ခုပေါ်တွင် entry တိုင်းသည် ကိုးကား parser က ထုတ်ပေးသော path၊ အချိန်၊ execution flag၊ flag များနှင့်
position တို့နှင့် ကိုက်ညီခဲ့ပါသည်။

## Microsoft Defender quarantine { #microsoft-defender-quarantine }

[ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser) သည်
Sootmark ၏ [defender](https://github.com/Sootmark/defender) crate ၏ ထိန်းသိမ်းထားသော fork ဖြစ်ပါသည်။ Parser ၏ test tooling
က Defender ပုံစံဖြင့် ရေးသားထားသော quarantine ဖိုင်တွဲကို လွတ်လပ်သော `dissect.target` quarantine reader က ကိုက်ညီစွာ
decode လုပ်ပါသည်။

## Microsoft Defender ကာကွယ်မှု မှတ်တမ်းများ { #microsoft-defender-protection-logs }

`parse-file defender-logs` သည် တူညီသော parser ၏ `read_mplog` ဖြင့် log များကို ဖတ်ပါသည်။ DFIRArtifactMuseum ၏
အများသုံး protection log သုံးခုတွင် parser သည် Intrinsec ၏ [mplog_parser](https://github.com/Intrinsec/mplog_parser) ဖတ်သော row
တိုင်းကို ဖတ်ပြီး ထို parser လွတ်သွားသော entry များကိုလည်း ဖတ်ပါသည်။ Juntei ၏ စမ်းသပ်မှုများသည် log များ၏ ကိုယ်ပိုင် စာသားထဲရှိ
entry များကို အမျိုးအစားအလိုက် ရေတွက်ပြီး parser ဖတ်သော value တိုင်းသည် column တစ်ခုခု သို့မဟုတ် `Details` ထဲတွင် ရှိကြောင်း
စစ်ဆေးပါသည်။

## အဝေးမှ ဝင်ရောက်သည့် ကိရိယာ မှတ်တမ်းများ { #remote-access-tool-logs }

`parse-file remote-access` သည် tool များ၏ text log များကို ကိုယ်တိုင် ဖတ်ပါသည်။ DLEAPP ၏ lab ဒေတာမှ Windows 11
ပေါ်ရှိ AnyDesk 9.8.3 နှင့် Ubuntu ပေါ်ရှိ AnyDesk 8.1.0 တို့သည် DLEAPP မျှော်လင့်ထားသော connection row၊ transfer
row နှင့် trace event တိုင်းကို တူညီသော စာကြောင်းများနှင့် အချိန်များတွင် ပေးခဲ့ပါသည်။ Juntei ဖယ်ရှားသော နောက်ဆုံးရှိ
space ကြောင့် command line နှစ်ခုသာ ကွဲပြားပါသည်။ plaso ၏ စမ်းသပ်ဖိုင်များမှ TeamViewer 15.50.5 ၏ connection
စာရင်းများသည် plaso ၏ value များကို ပေးခဲ့ပြီး ၎င်း၏ log သည် plaso ၏ entry 1,013 ခုကို ပေးခဲ့ပါသည်။ ၎င်း၏ `Start:`
စာကြောင်းများ၏ offset ဖြင့် ပြောင်းလဲလိုက်သောအခါ log ၏ session သည် အဝင် ချိတ်ဆက်မှု၏ စတင်ချိန်နှင့် ပြီးဆုံးချိန်နှင့်
ကိုက်ညီပါသည်။ စမ်းသပ်မှုများသည် တူညီသော တောင်းဆိုချက်များအတွက် AnyDesk ၏ connection စာရင်းကို ၎င်း၏ trace များနှင့်လည်း
တိုက်စစ်ပါသည်။ ထုတ်ဝေခွင့်ရှိသော အစစ်အမှန် Atera သို့မဟုတ် ScreenConnect ဖိုင်များကို မတွေ့ရပါ- ၎င်းတို့၏ စမ်းသပ်မှုများသည်
Synacktiv၊ JPCERT/CC နှင့် Trend Micro ထုတ်ပြန်ခဲ့သော စာကြောင်းများ (Atera) နှင့် .NET ၏ settings format (ScreenConnect)
မှ ရေးထားသော ဖိုင်များကို အသုံးပြုပါသည်။

## Scheduled task ဖိုင်များ { #scheduled-task-files }

`parse-file scheduled-tasks` သည် Microsoft ၏ Task Scheduler schema ကို လိုက်နာ၍ XML ကို ကိုယ်တိုင် ဖတ်ပါသည်။ နှိုင်းယှဉ်ရန်
အတွက် Python ၏ ElementTree ဖြင့် ရေးထားသော သီးခြားလွတ်လပ်သော ဖတ်ရှုမှုတစ်ခုသည် DFIR Artifact Museum ၏ Windows 10
နှင့် Windows Server 2022 စက်များမှ task ဖိုင် 204 ခုလုံးတွင် တူညီသော မှတ်ပုံတင်မှု အသေးစိတ်များ၊ setting များ၊ trigger
များ (boundary တိုင်း၏ အခြေခံနှင့်အတူ)၊ principal နှင့် action value များကို စုစုပေါင်း field 5,976 ခု တွေ့ရှိပြီး CSV
output တွင် JSONL နှင့် တူညီသော value များ ပါဝင်ပါသည်။ synthetic စမ်းသပ်ဖိုင်များသည် trigger နှင့် action
အမျိုးအစားတိုင်း၊ setting တိုင်း၊ byte order နှစ်မျိုးလုံးရှိ UTF-16၊ UTF-8၊ padding၊ unknown element များနှင့်
ပျက်စီးနေသော ဖိုင်များကို လွှမ်းခြုံပါသည်။ ElementTree သည် ပျက်စီးနေသော ဖိုင်များကို လက်မခံသောကြောင့် စမ်းသပ်မှုများသည်
Juntei က ၎င်းတို့မှ ထိန်းထားသည့်အရာကို စစ်ဆေးပါသည်။

Task Scheduler 1.0 `.job` ဖိုင်များကို Microsoft ၏
[MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18)
၏ section 2.4 အတိုင်း ဖတ်ပြီး plaso ၏ `winjob` parser ကို ဒုတိယ ကိုးကားချက်အဖြစ် အသုံးပြုပါသည်။ နှိုင်းယှဉ်ရန်အတွက်
specification တစ်ခုတည်းကို အခြေခံ၍ Python ၏ `struct` module ဖြင့် ရေးထားသော သီးခြားလွတ်လပ်သော ဖတ်ရှုမှုတစ်ခုသည်
fixed-length အပိုင်း၏ field တိုင်း၊ နောက်ဆုံး run ချိန်၊ string များ၊ user data နှင့် reserved data၊ trigger value
တိုင်း (trigger အမျိုးအစားတစ်ခုစီ၏ ရက်၊ အပတ်နှင့် လများနှင့်အတူ) နှင့် job signature ကို ဖတ်ပါသည်။ ၎င်းသည်
`SCHED_*` အမည်များကို Microsoft ၏ Task Scheduler error နှင့် success constant စာရင်းမှ ယူပြီး ထိုစာရင်းတွင် Juntei ၏
table နှင့် တူညီသော အမည် 43 ခု ပါဝင်ပါသည်။ plaso ၏ Windows 7 စမ်းသပ်ဖိုင် `wintask.job` နှင့် `.job` content ပါသော
synthetic ဖိုင် 17 ခုတွင် ၎င်းသည် field 3,181 ခုလုံး၌ တူညီသော value များကို တွေ့ရှိပြီး CSV output တွင် JSONL နှင့်
တူညီသော value များ ပါဝင်ပါသည် (cell 792 ခု)။ `wintask.job` သည် plaso ၏ စမ်းသပ်မှုများ မျှော်လင့်ထားသော value
များကိုလည်း ပေးပါသည်- 2013-08-24 12:42:00.112 တွင် နောက်ဆုံး run၊ end date မပါဘဲ 2013-07-12 15:42 မှ စသော daily
trigger၊ program၊ parameter များနှင့် author `Brian`။ synthetic ဖိုင်များသည် Windows Vista၊ 7၊ 8၊ 8.1 နှင့် 10
၏ product version များ၊ field နှင့် trigger အမျိုးအစားတိုင်း၊ status code များ၊ job signature၊ မသိသော version နှင့်
value များ၊ ဖိုင်အပြင်ဘက်သို့ ညွှန်သော offset များ၊ ဖိုင်ထက် ရှည်သော string များ၊ ဖိုင်ထက် ကြီးသော trigger
အရေအတွက်များ၊ trigger 300 ခုနှင့် ဖြတ်တောက်ခံထားရသော ဖိုင်များကို လွှမ်းခြုံပါသည်။ ဤဖိုင်များ၏ byte များကို
ကျပန်း ပြောင်းလဲ၊ ထည့်သွင်း သို့မဟုတ် ဖြတ်ထားသော မိတ္တူ 3,000 ခုတွင် task တစ်ခု ကျန်ရှိနေသေးသော မိတ္တူ 2,952 ခု၏
field 280,413 ခုလုံး၌ ဖတ်ရှုမှု နှစ်ခု ကိုက်ညီပြီး Juntei သည် မိတ္တူတိုင်းကို ရပ်တန့်မသွားဘဲ ဖတ်ပါသည်။ specification
က trigger array ၏ size ဟု ခေါ်သော field ကို Juntei သည် Windows ရေးသည့်အတိုင်းနှင့် plaso ဖတ်သည့်အတိုင်း trigger
အရေအတွက်အဖြစ် ဖတ်ပါသည်။ ကိုက်ညီသော license ဖြင့် အခြား အများသုံး `.job` ဖိုင်များကို မတွေ့ရပါ (DFIR Artifact Museum
တွင် task XML သာ ရှိပါသည်)။

## Windows Firewall မှတ်တမ်းများ { #windows-firewall-logs }

`parse-file firewall` သည် log တစ်ခုစီ၏ `#Fields` header အတိုင်း log များကို ကိုယ်တိုင် ဖတ်ပါသည်။ နှိုင်းယှဉ်ရန်အတွက်
Python ဖြင့် ရေးထားပြီး Juntei နှင့် code မျှဝေခြင်း မရှိသော သီးခြားလွတ်လပ်သော ဖတ်ရှုမှုတစ်ခုသည် စမ်းသပ် log 16 ခုရှိ
record 530 ခုလုံး၏ field တိုင်းတွင် (field 11,660 ခု) CSV၊ JSON နှင့် JSONL output အားလုံး၌ တူညီသော value ကို
တွေ့ရှိပြီး record တစ်ခုစီရှိ problem အရေအတွက်လည်း တူညီပါသည်။ log များမှာ Windows 11 version 26H2 က lab VM ပေါ်တွင်
ရေးခဲ့သော log သုံးခု (`INFO-EVENTS-LOST` စာကြောင်းတစ်ကြောင်း ပါသော လက်ရှိ log နှင့်
မတူညီသော rotation များမှ `pfirewall.log.old` ဖိုင် နှစ်ခု၊ ၎င်းတို့ထဲမှ တစ်ခုတွင် NUL padding ပါသည်၊ address တိုင်းကို အစားထိုးထားသည်)၊ 17-field layout ရှိ plaso ၏
အများသုံး စမ်းသပ် log နှင့် Windows Vista မှ Windows 10 အထိ၏ layout၊ အခြား field အစီအစဉ်များနှင့် time format များ၊
ထပ်နေသော နှင့် ပျောက်နေသော header များနှင့် ပျက်စီးနေသော စာကြောင်းများ ပါဝင်သော synthetic log များ ဖြစ်ပါသည်။
plaso ၏ log သည် plaso ၏ စမ်းသပ်မှုများ မျှော်လင့်ထားသော entry 15 ခုကို ပေးပြီး ၎င်းတို့ထဲမှ တစ်ခုအတွက် စစ်ဆေးသော
value ဆယ်ခုလုံးကိုလည်း ပေးပါသည်- အချိန်၊ address နှင့် port နှစ်ခုစလုံး၊ size၊ TCP flag များနှင့် sequence၊
acknowledgment နှင့် window နံပါတ်များ။ Juntei ၏ စမ်းသပ်မှုများသည် Windows 11 log များ၏ record တိုင်းကို ၎င်း၏
စာကြောင်းရှိ field များနှင့်လည်း နှိုင်းယှဉ်ပါသည်။

## ဝဘ်ဆာဗာ access log များ { #web-server-access-logs }

`parse-file web-access-logs` သည် Apache httpd ၏ mod_log_config၊ Nginx ၏ log module နှင့် Tomcat ၏ AccessLogValve
တို့၏ စာတမ်းပြုစုထားသော format များကို လိုက်နာ၍ log များကို ကိုယ်တိုင် ဖတ်ပါသည်။ စမ်းသပ် log များမှာ plaso ၏
Apache စမ်းသပ် log၊ DFIR Artifact Museum မှ Nginx log တစ်ခု၊ Apache httpd 2.4.71၊ Nginx 1.30.6 နှင့် Apache
Tomcat 10.1.63 တို့က စမ်းသပ်မှုများအတွက် (common နှင့် combined format များ၊ Apache ၏ `vhost_common`၊ Debian ၏
`vhost_combined`၊ Nginx ၏ `main` နှင့် အပို field များပါသော format များဖြင့် log ဆယ်ခု) တူညီသော request 29 ခုကို
ရေးခဲ့သော log များ
(၎င်းတို့ထဲတွင် တိုက်ခိုက်မှုများနှင့် server တစ်ခုစီ ရေးသော escape များ ပါဝင်သည်) နှင့် ရှားပါးသော ပုံစံကွဲများ၊
ပျက်စီးနေသော စာကြောင်းများ၊ rotate လုပ်ထားသော မိတ္တူများ၊ gzip မိတ္တူများနှင့် access log မဟုတ်သော ဖိုင်များ ပါသော
synthetic ဖိုင်များ ဖြစ်ပါသည်။

နှိုင်းယှဉ်ရန်အတွက် Python ဖြင့် ရေးထားသော သီးခြားလွတ်လပ်သော ဖတ်ရှုမှုတစ်ခုသည် စာကြောင်းတစ်ကြောင်းစီကို
စာတမ်းပြုစုထားသော format များမှ တည်ဆောက်ထားသော regular expression များဖြင့် ကိုက်ညီမှု စစ်ဆေးပြီး escape များကို
server တစ်ခုစီ၏ source code မှ ယူထားသော ၎င်း၏ စည်းမျဉ်းများဖြင့် decode လုပ်ပါသည်။ access log 23 ခု၊ စာကြောင်း
391 ကြောင်းတွင် ၎င်းသည် access log စာကြောင်း မဟုတ်သော တူညီသည့် စာကြောင်း 11 ကြောင်းကို တွေ့ရှိပြီး ကျန်စာကြောင်း
380 ကြောင်း တစ်ကြောင်းစီတွင် တူညီသော value 18 ခုစီ (value 6,840 ခု) ကို တွေ့ရှိပါသည်။ CSV output တွင် JSONL နှင့်
တူညီသော value များ ပါဝင်ပါသည် (cell 9,384 ခု)။ plaso ၏ Apache စမ်းသပ် log သည် plaso ၏ စမ်းသပ်မှုများ
မျှော်လင့်ထားသော entry 14 ခုနှင့် value များကို ပေးပါသည်။ Juntei သည် plaso က warning ဖြင့် ကျော်သွားသော စာကြောင်း
8 ကိုလည်း ထိန်းထားပြီး plaso က မပြောင်းဘဲ ထားသော `\"` ကို decode လုပ်ပါသည်။

Sigma scan အတွက် ဖိုင်တိုင်း၏ request များကို တူညီသော field များပါသည့် IIS W3C log တစ်ခုထဲသို့ ရေးပြီး
`parse-file iis --sigma` ဖြင့် scan လုပ်ခဲ့ပါသည်။ နှစ်မျိုးလုံးတွင် အကျုံးဝင်သော ပါဝင်ပြီးသား detection rule 20 ခုသည်
တူညီသော request 362 ခုပေါ်တွင် တူညီသော alert 148 ခုကို ပေးခဲ့ပါသည်။ စမ်းသပ်ဖိုင်များ၏ byte များကို ကျပန်း
ပြောင်းလဲ၊ ထည့်သွင်း သို့မဟုတ် ဖြတ်ထားသော မိတ္တူ 3,000 ခုတွင် Juntei သည် ဖိုင်တိုင်းကို ရပ်တန့်မသွားဘဲ ဖတ်ခဲ့ပါသည်။

## Registry မှ ဆင်းသက်လာသော artifact များ { #registry-derived-artifacts }

[ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser) ကို allocate လုပ်ထားသော key များ၊ value များ၊
dirty-hive transaction replay၊ free-cell ပြန်လည်ရယူမှု၊ cell slack၊ hive bin များအပြင်ဘက်ရှိ ဒေတာနှင့် replay ကြောင့် ဖယ်ရှားခံရသော
သို့မဟုတ် အစားထိုးခံရသော record များအတွက် [yarp](https://github.com/msuhanov/yarp) နှင့် နှိုင်းယှဉ်ထားပါသည်။
Artifact အလိုက် နှိုင်းယှဉ်ချက်များတွင် အောက်ပါတို့ ပါဝင်ပါသည်။

- Windows 7 နှင့် dirty Windows 11 `SYSTEM` hive များမှ service များ၊ value များနှင့် failure action များ၊
- အများသုံး `NTUSER.DAT` hive ကိုးခုတွင် yarp နှင့် libfwsi ဖြင့် decode လုပ်ထားသော RecentDocs၊
- Windows 7–11၊ Server 2012 R2 နှင့် Server 2022 ကို လွှမ်းခြုံသော အများသုံး `SOFTWARE` hive ခုနစ်ခုတွင် yarp ဖြင့်
  လွတ်လပ်စွာ decode လုပ်ထားသော scheduled task များ၊ နှင့်
- အများသုံး `SAM` hive ခုနစ်ခုတွင် `dissect.target` နှင့် နှိုင်းယှဉ်ထားသော SAM account ဖွဲ့စည်းပုံများ။

ကိုးကား tool များ၊ ဖိုင်ပုံစံ သုတေသန၊ spec များနှင့် အများသုံး အထောက်အထား ရင်းမြစ်များ၏ စာရင်းအပြည့်အစုံအတွက်
[ကျေးဇူးတင်လွှာ](../acknowledgements.md) ကို ကြည့်ပါ။

## WMI သိုလှောင်ရုံ { #wmi-repository }

Windows 7၊ Windows 10 22H2၊ Windows 11 နှင့် Windows Server 2016၊ 2019 တွင် စမ်းသပ်ထားသည်။

အများပြည်သူရနိုင်သည့် Windows 7 သိုလှောင်ရုံသုံးခုမှ instance 5,936 ခုလုံးသည် ပြင်ဆင်ထားသည့် python-cim ရလဒ်နှင့် ကိုက်ညီသည်။ Namespace၊ class၊ property တန်ဖိုး 24,356 ခုနှင့် ခေါင်းစီးအချိန်နှစ်ခုကို မိုက်ခရိုစက္ကန့်အထိ စစ်ခဲ့သည်။ အတွင်းထည့် object များကို offset ဖြင့် နှိုင်းယှဉ်ခဲ့သည်။

[Mandiant FLARE, Windows 7](https://github.com/mandiant/flare-wmi/tree/b0a5a094ff9ca7d7a1c4fc711dc00c74dec4b6b1/python-cim/tests/repos/win7) · [Sootmark WMI, python-cim](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)

```bash
cargo test --locked --test wmi_repository_cli
```
