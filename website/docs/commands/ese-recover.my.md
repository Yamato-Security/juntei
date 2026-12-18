# ESE မှတ်တမ်း ပြန်လည်ဖွင့်ခြင်း { #ese-log-replay }

SRUM (`SRUDB.dat`)၊ Internet Explorer နှင့် legacy Edge ၏ WebCache (`WebCacheV01.dat`)၊ Windows Search
အညွှန်း (`Windows.edb`) နှင့် User Access Logging (`Current.mdb` နှင့် အခြား `.mdb` ဖိုင်များ) တို့သည်
Extensible Storage Engine (ESE) database များ ဖြစ်သည်။ ESE သည် ပြောင်းလဲမှုတိုင်းကို ၎င်း၏ transaction log များထဲသို့
အရင်ရေးပြီး database ဖိုင်ထဲသို့ နောက်မှ ရေးသည်။ ထို့ကြောင့် Windows က ဖွင့်ထားစဉ် ကူးယူထားသော database သည်
များသောအားဖြင့် *dirty* ဖြစ်နေသည်- ၎င်း၏ header တွင် Dirty Shutdown ဟု ဖော်ပြထားပြီး commit လုပ်ပြီးသော transaction များ၏
နောက်ဆုံး ပြောင်းလဲမှုများသည် log များတွင်သာ ရှိနေသေးသည်။

Juntei သည် ထို log များကို ဖတ်ပြီး Windows ကိုယ်တိုင်၏ soft recovery (`esentutl /r`) ကဲ့သို့ memory ထဲတွင် replay
လုပ်သည်။ Database နှင့် log များကို မပြောင်းလဲပါ။

## Log stream ၏ ဖိုင်များ { #files-of-a-log-stream }

Log များသည် database ဘေးတွင် ရှိပြီး စာလုံးသုံးလုံးပါ base name တစ်ခုကို မျှဝေသုံးသည်-

| ဖိုင် | အကြောင်းအရာ |
|---|---|
| `<base>.log` | လက်ရှိ log generation |
| `<base>XXXXX.log`, `<base>XXXXXXXX.log` | ရေးပြီးသွားသော generation များ (hexadecimal ဖြင့် နံပါတ်တပ်ထားသည်) |
| `<base>.chk` | Checkpoint- replay စတင်သည့်နေရာ |
| `<base>res00001.jrs`, `<base>tmp.log` | Reserve log များ (replay အတွက် မလိုအပ်ပါ) |

| Database | ဖိုင်တွဲ | Base name |
|---|---|---|
| `SRUDB.dat` | `C:\Windows\System32\sru\` | `SRU` |
| `WebCacheV01.dat` | `%LOCALAPPDATA%\Microsoft\Windows\WebCache\` | `V01` |
| `Windows.edb` | `C:\ProgramData\Microsoft\Search\Data\Applications\Windows\` | `MSS`, `edb` (`*.jtx`, `*.jcp`) |
| `ntds.dit` | `C:\Windows\NTDS\`, `C:\Windows\Logs\` | `edb` |
| `Current.mdb`, `{GUID}.mdb`, `SystemIdentity.mdb` | `C:\Windows\System32\LogFiles\Sum\` | `Svc` |

`auto-parse --no-log-replay` သည် ဇယားများနှင့် JSONL အချိန်လိုင်းအတွက် မူရင်းစာမျက်နှာများကို သုံးသည်။ `-l` ကိုသုံးလျှင် `ese-recover` သည် သတ်မှတ်ထားသော ဖိုင်တွဲ၌သာ ရှာသည်။ `-C` ဖြင့်ပင် မူရင်းဒေတာဘေ့စ်နှင့် မှတ်တမ်းများကို ထပ်ရေး၍မရပါ။

domain controller သည် ၎င်း၏ မှတ်တမ်းများနှင့် checkpoint ကို `ntds.dit` နှင့် သီးခြားနေရာတွင် ထားနိုင်သည်။ ၎င်း၏ `SYSTEM` hive သည် ထိုဖိုင်တွဲများကို `Services\NTDS\Parameters` (`Database log files path` နှင့် `DSA Working Directory`) တွင် ဖော်ပြသည်။ စုဆောင်းထားသော အချက်အလက်တွင် ထို hive ပါဝင်ပြီး `ntds.dit` သည် hive ဖော်ပြသော လမ်းကြောင်းတွင် ရှိလျှင် Juntei သည် တူညီသော စုဆောင်းမှု၏ မည်သည့် volume တွင်မဆို ထိုဖိုင်တွဲများကို ရှာပြီး database ၏ မှတ်တမ်း stream ပါဝင်သော ဖိုင်တွဲကိုသာ အသုံးပြုသည်။ Juntei သည် drive letter အမည်ရှိ ဖိုင်တွဲများ (`C`, `C:`, `C%3A` သို့မဟုတ် Velociraptor ၏ `%5C%5C.%5CC%3A`) နှင့် နံပါတ်တပ်ထားသော ဖိုင်တွဲများ (`Volume2` သို့မဟုတ် `Volume-2`) ကို volume အဖြစ် သတ်မှတ်သည်။ hive မရှိလျှင် Juntei သည် `Windows\Logs` တွင် ရှာသည်။

ဖိုင်တွဲ တစ်ခုလုံးကို စုဆောင်းပါ။ Juntei သည် base name မည်သို့ပင် ဖြစ်စေ database ၏ log signature ပါသော ဖိုင်များရှိသည့်
log stream ကို အသုံးပြုပြီး အခြား stream များ၏ ဖိုင်များကို ချန်လှပ်ထားသည်။

## Parser များတွင် { #in-the-parsers }

`parse-ese srum`၊ `parse-ese ual`၊ `parse-ese webcache` နှင့် `parse-ese windows-search` တို့သည် database သည်
dirty ဖြစ်ပြီး ၎င်း၏ log များနှင့် checkpoint သည် ၎င်းဘေးတွင် ရှိလျှင် မူလအားဖြင့် log များကို replay လုပ်သည်။ Console
က replay လုပ်ခဲ့သည့်အရာကို ဖော်ပြသည်-

```text
SRUDB.dat: recovered the dirty database in memory with its transaction logs (SRU.chk and 12 log files): generations 0x7 to 0xC (2026-12-17 06:55:05.642 UTC to 2026-12-17 06:55:05.811 UTC), 3356 log records, 237 page changes redone (1415 already in the file), 61 transactions committed, 0 left open and rolled back.
```

ရလဒ် summary သည် ဤနည်းဖြင့် recover လုပ်ထားသော database များ (`Recovered with transaction logs (in memory)`)
နှင့် dirty အဖြစ် ကျန်နေဆဲ database များကို ရေတွက်သည်။ [`auto-parse`](auto-parse.md) အောက်တွင် `manifest.json`
ရှိ task တစ်ခုစီ၏ record သည် dirty database များကို `EseLogReplay` တွင် စာရင်းပြုစုသည်- အသုံးပြုခဲ့သော ဖိုင်များ၊
generation များ၊ record နှင့် transaction အရေအတွက်များ သို့မဟုတ် replay ကို ငြင်းပယ်ခဲ့သည့် အကြောင်းရင်း။ `--vhdx`
သို့မဟုတ် `--e01` ဖြင့် ကူးယူသော database ဘေးရှိ log stream ဖိုင်များကို ၎င်းနှင့်အတူ ကူးယူသည်။

`--no-log-replay` သည် dirty database ကို Juntei ၏ ယခင်ဗားရှင်းများကဲ့သို့ ရှိသည့်အတိုင်း ဖတ်သည်။ ဖိုင်တစ်ခုတည်းတွင်
ဘာများ ပါရှိသည်ကို ကြည့်ရန် (ဥပမာ replay လုပ်ထားသော ရလဒ်နှင့် နှိုင်းယှဉ်ရန်) ၎င်းကို အသုံးပြုပါ။

## Replay ကို ငြင်းပယ်သည့်အခါ { #when-replay-is-refused }

Juntei သည် ခန့်မှန်းမည့်အစား ငြင်းပယ်သည်။ ထို့နောက် database ကို ရှိသည့်အတိုင်း ဖတ်ပြီး အကြောင်းရင်းကို ပြသကာ
problem အဖြစ် အစီရင်ခံပြီး database ကို dirty အဖြစ် ကျန်နေသည်ဟု ရေတွက်သည်။ အောက်ပါအခြေအနေများတွင် ငြင်းပယ်သည်-

- Log generation တစ်ခု ပျောက်နေခြင်း၊ ပျက်စီးနေခြင်း သို့မဟုတ် အခြား log stream မှ ဖြစ်နေခြင်း (generation တစ်ခုစီသည်
  ၎င်းရှေ့ရှိ generation နောက်မှ ကိုက်ညီသော ဖန်တီးချိန်များနှင့် checksum များဖြင့် ဆက်လာရမည်)
- Database သည် တွေ့ရှိသော နောက်ဆုံး log ထက် ပိုသစ်သော log generation ကို လိုအပ်ခြင်း
- Log record သည် Juntei replay မလုပ်သော အမျိုးအစား ဖြစ်ခြင်း- database ချုံ့ခြင်း၊ page ရွှေ့ခြင်း၊ scrubbing သို့မဟုတ်
  Windows 7 ၏ log format
- Page တစ်ခုသည် log များ မျှော်လင့်ထားသည့်အတိုင်း မဟုတ်ခြင်း
- Replay သည် ပြောင်းလဲထားသော page 1 GiB ထက်ပို၍ ထိန်းထားရမည်၊ log record သန်း 50 ထက်ပို၍ ဖတ်ရမည် သို့မဟုတ်
  log 4 GiB ထက်ပို၍ ဖတ်ရမည် ဖြစ်ခြင်း

ဘေးတွင် ကိုယ်ပိုင် log stream မရှိသော dirty database ကို ယခင်ကအတိုင်း ရှိသည့်အတိုင်း ဖတ်ပြီး dirty အဖြစ်
ကျန်နေသည်ဟု ရေတွက်သည်။

## `ese-recover` { #ese-recover }

`juntei ese-recover` သည် consistent database များကိုသာ ဖတ်သော tool များအတွက် dirty database ၏ recover လုပ်ထားသော
မိတ္တူကို ရေးသည်- ၎င်း၏ log များကို replay လုပ်ပြီး header ကို Clean Shutdown အဖြစ် မှတ်သားထားသည်။ Database နှင့်
log များကို ဖတ်ရုံသာ ဖတ်ပြီး `-C` ဖြင့်ပင် မိတ္တူသည် ၎င်းတို့ထဲမှ တစ်ခု ဘယ်တော့မှ မဖြစ်ပါ။

```text
Version: 1.3.1 (IIS Armageddon Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei ese-recover -f <FILE> -o <FILE> [OPTIONS]

Input:
  -f, --file <FILE>  The dirty ESE database (SRUDB.dat, WebCacheV01.dat, Windows.edb, Current.mdb, ntds.dit, ...)
  -l, --logs <DIR>   Override log discovery with this folder (.log/.chk or .jtx/.jcp)

Output:
  -o, --output <FILE>  The recovered copy to write (never one of the inputs, which are only read)
  -C, --clobber        Overwrite the output file

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei ese-recover -f SRUDB.dat -o SRUDB-recovered.dat
juntei ese-recover -f evidence/WebCacheV01.dat -l evidence/WebCache -o WebCacheV01-recovered.dat
```

Console သည် replay လုပ်ခဲ့သော ဖိုင်များ၊ generation များနှင့် ၎င်းတို့၏ အချိန်များ၊ အရေအတွက်များနှင့် database နှင့်
မိတ္တူ၏ SHA-256 ကို စာရင်းပြသည်။ ပုံမှန်အတိုင်း ပိတ်ပြီးသား database ကို မပြောင်းလဲဘဲ ကူးယူသည်။ Database ၏
log များကို မတွေ့လျှင် သို့မဟုတ် replay ကို ငြင်းပယ်လျှင် `ese-recover` သည် status 1 ဖြင့် ထွက်ပြီး ဘာမျှ မရေးပါ။

## `esentutl /r` နှင့် နှိုင်းယှဉ်ချက် { #comparison-with-esentutl-r }

| | Juntei | `esentutl /r` |
|---|---|---|
| အထောက်အထား ဖိုင်များ | ဖတ်ရုံသာ- replay ကို memory ထဲတွင် လုပ်သည် သို့မဟုတ် `ese-recover` က ဖိုင်အသစ်တစ်ခုသို့ ရေးသည် | Database နှင့် log များကို နေရာတွင်ပင် ပြောင်းလဲသောကြောင့် မိတ္တူပေါ်တွင် run ပါ |
| Platform | Linux၊ macOS နှင့် Windows | Windows သာ |
| Database ဗားရှင်းများ | Windows 8 နှင့် Windows Server 2012 မှစ၍ log များ | ၎င်း၏ ကိုယ်ပိုင် ESE ဗားရှင်းက ပံ့ပိုးသည့်ဗားရှင်းများ- Windows ဟောင်းသည် database အသစ်ကို ငြင်းပယ်နိုင်သည် |
| ပျောက်နေသော သို့မဟုတ် ပျက်စီးနေသော log များ | အကြောင်းရင်းနှင့်အတူ ငြင်းပယ်ပြီး database ကို ရှိသည့်အတိုင်း ဖတ်သည် | Error ဖြင့် ရပ်သွားသည် |
| ဖွင့်လျက် ကျန်နေသော transaction များ | Roll back လုပ်သည် | Roll back လုပ်သည် |
| Windows 7 log များ | ငြင်းပယ်သည် | ၎င်းတို့ကို ပံ့ပိုးသော Windows ဗားရှင်းက replay လုပ်သည် |

## မှန်ကန်မှု စစ်ဆေးခြင်း { #validation }

Replay သည် Microsoft ၏ Extensible Storage Engine (MIT license) ၏ recovery code ကို port လုပ်ထားခြင်း ဖြစ်ပြီး
[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) တွင် ရှိသည်။ ၎င်းပေးသော table၊ index နှင့်
long value တိုင်းသည် Windows 11 ၏ ESE ဖြင့် ဖန်တီးထားသော scenario 19 ခု (insert များ၊ page split များ၊ update များ၊
delete နှင့် merge များ၊ long value များ၊ secondary index များ၊ escrow update များ၊ ဖွင့်လျက် ကျန်နေသော transaction များ၊
4၊ 8 နှင့် 32 KB page များနှင့် database format ဟောင်းများ) နှင့် အစစ်အမှန် စနစ်မှ dirty Windows 11 `SRUDB.dat`
တစ်ခုတွင် Windows ကိုယ်တိုင်၏ recovery နှင့် တူညီသည်။ Windows 7 log များကို စမ်းသပ်ရန် နမူနာများ မရရှိနိုင်သောကြောင့်
ငြင်းပယ်သည်။
