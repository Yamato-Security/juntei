# Windows Firewall မှတ်တမ်းများ { #windows-firewall-logs }

## Log တွင် မှတ်တမ်းတင်သည့်အရာ { #what-the-log-records }

logging ဖွင့်ထားသည့်အခါ Windows Firewall သည် text log တစ်ခုကို ရေးသည်- ၎င်းက ခွင့်ပြုခဲ့သော connection တစ်ခုစီ
သို့မဟုတ် drop လုပ်ခဲ့သော packet တစ်ခုစီအတွက် စာကြောင်းတစ်ကြောင်း။ စာကြောင်းတစ်ကြောင်းစီတွင် protocol၊ source နှင့်
destination address များနှင့် port များ၊ direction၊ packet ၏ အရွယ်အစားနှင့် TCP သို့မဟုတ် ICMP အသေးစိတ်များ
ပါဝင်သည်။ မကြာသေးမီ Windows 11 version များသည် socket ကို ပိုင်ဆိုင်သော process ၏ ID ကိုပါ ထည့်သည်။ ဤ log သည်
Security နှင့် Sysmon event log များနှင့် သီးခြားဖြစ်သောကြောင့် ထို log များကို ပိတ်ထားခဲ့သော၊ ရှင်းလင်းဖျက်ပစ်ခဲ့သော
သို့မဟုတ် လုံးဝ မစုဆောင်းခဲ့သော ကွန်ပျူတာပေါ်တွင်ပင် ကွန်ရက် လှုပ်ရှားမှုကို ပြနိုင်သည်။

log သည် W3C ပုံစံ header ဖြင့် စတင်ပြီး `#Fields` စာကြောင်းက ၎င်းနောက်ရှိ စာကြောင်းတိုင်း၏ field များကို
အမည်ပေးသည်-

```text
#Version: 1.5
#Software: Microsoft Windows Firewall
#Time Format: Local
#Fields: date time action protocol src-ip dst-ip src-port dst-port size tcpflags tcpsyn tcpack tcpwin icmptype icmpcode info path pid

2026-12-26 22:59:39 ALLOW TCP 192.0.2.8 192.0.2.10 50438 5985 0 - 0 0 0 - - - RECEIVE 4
2026-12-26 22:59:47 INFO-EVENTS-LOST - - - - - - - - - - - - 495 -
```

Windows Vista မှ Windows 10 အထိသည် တူညီသော စာရင်းကို `pid` မပါဘဲ ရေးသည်။ Juntei သည် စာကြောင်းတစ်ကြောင်းစီကို
၎င်းအပေါ်ရှိ `#Fields` စာကြောင်းအတိုင်း ဖတ်သောကြောင့် layout နှစ်မျိုးလုံး၊ အခြားအစီအစဉ်ရှိ field စာရင်းနှင့် Windows
မရေးသော field များကိုပါ ဖတ်နိုင်သည်။

- **`ALLOW`**: firewall က connection တစ်ခုကို ခွင့်ပြုခဲ့သည်။ Windows သည် ၎င်းကို packet တိုင်းအတွက် မဟုတ်ဘဲ
  connection တည်ဆောက်သည့်အခါ တစ်ကြိမ်သာ မှတ်တမ်းတင်သည်။ `SEND` သည် outbound၊ `RECEIVE` သည် inbound ဖြစ်သည်။
- **`DROP`**: firewall က packet တစ်ခုကို drop လုပ်ခဲ့သည်၊ ဥပမာ rule တစ်ခုက ပိတ်ဆို့ခဲ့သော inbound connection
  ကြိုးပမ်းမှု။
- **`INFO-EVENTS-LOST`**: Windows က စာကြောင်းအားလုံးကို မရေးနိုင်ခဲ့ပါ။ `Info` သည် ပျောက်ဆုံးသွားသော စာကြောင်း
  အရေအတွက် ဖြစ်သည်။

<span class="evidence-strength">အကောင်းဆုံး ကောက်ချက်:</span> ကွန်ပျူတာ၏ firewall သည် မှတ်တမ်းတင်ထားသော
အချိန်တွင် ဤ address များနှင့် port များအကြား connection တစ်ခုကို ခွင့်ပြုခဲ့သည်၊ သို့မဟုတ် packet တစ်ခုကို drop
လုပ်ခဲ့သည်။ connection သည် ထို့နောက် အလုပ်ဖြစ်ခဲ့သလား၊ မည်သည့် အသုံးပြုသူက နောက်ကွယ်တွင် ရှိခဲ့သလား သို့မဟုတ်
ဘာကို ပို့ခဲ့သလဲဆိုသည်ကို log က မဖော်ပြပါ။

## တည်နေရာနှင့် စုဆောင်းခြင်း { #location-and-collection }

```text
C:\Windows\System32\LogFiles\Firewall\pfirewall.log
C:\Windows\System32\LogFiles\Firewall\pfirewall.log.old
```

logging ကို မူလအတိုင်း ပိတ်ထားသည်။ ၎င်းကို profile တစ်ခုစီ (Domain၊ Private နှင့် Public) အတွက်၊ ခွင့်ပြုခဲ့သော
connection များနှင့် drop လုပ်ခဲ့သော packet များအတွက် သီးခြားစီ သတ်မှတ်ပြီး firewall ဖွင့်ထားသော profile ကသာ
စာကြောင်းများကို ရေးသည်။ administrator သို့မဟုတ် Group Policy က အခြား path နှင့် ဖိုင်အမည်ကို သတ်မှတ်နိုင်ပြီး
profile တစ်ခုစီတွင် ကိုယ်ပိုင် log ရှိနိုင်သည်။ log သည် ၎င်း၏ အများဆုံး အရွယ်အစား (မူလ 4,096 KB၊ အများဆုံး
32,767 KB) သို့ ရောက်သည့်အခါ Windows သည် ၎င်းကို `pfirewall.log.old` ဟု အမည်ပြောင်းပြီး ယခင် `.old` ဖိုင်ကို
အစားထိုးကာ log အသစ်တစ်ခု စတင်သည်။ အလုပ်များသော ကွန်ပျူတာတစ်လုံးသည် ဖိုင်နှစ်ခုလုံးကို နာရီပိုင်းအတွင်း
ပြည့်စေနိုင်သည်။

ဆက်တင်များသည် `SYSTEM` hive ရှိ
`ControlSet00n\Services\SharedAccess\Parameters\FirewallPolicy\<profile>\Logging` အောက်တွင် ရှိပြီး
(`LogFilePath`၊ `LogFileSize`၊ `LogDroppedPackets` နှင့် `LogSuccessfulConnections`။ profile များမှာ
`DomainProfile`၊ Private အတွက် `StandardProfile` နှင့် `PublicProfile` ဖြစ်သည်) Group Policy က ၎င်းတို့ကို
`SOFTWARE\Policies\Microsoft\WindowsFirewall\<profile>\Logging` အောက်တွင် ရေးသည်။ log မရှိခြင်း သို့မဟုတ်
ခွင့်ပြုခဲ့သော connection များ မရှိခြင်းသည် logging ပိတ်ထားခြင်းကြောင့် ဟုတ်မဟုတ် သိရန် ၎င်းတို့ကို စစ်ဆေးပါ။ live
ကွန်ပျူတာပေါ်တွင် `Get-NetFirewallProfile` က ၎င်းတို့ကို ပြသည်။

`Firewall` ဖိုင်တွဲနှင့် ဆက်တင်များတွင် ဖော်ပြထားသော path ရှိ မည်သည့် log ကိုမဆို စုဆောင်းပါ။ Directory input နှင့်
`auto-parse` သည် `pfirewall.log` နှင့် `pfirewall.log.old` တိုင်းကို ဖတ်ပြီး firewall ၏ header
(`#Software: Microsoft Windows Firewall`) ဖြင့် စတင်သော အခြား `.log` သို့မဟုတ် `.old` ဖိုင်များကိုလည်း ဖတ်သည်၊
ဥပမာ policy တစ်ခုက သတ်မှတ်ထားသော path ရှိ `domainfw.log`။

## စိစစ်သူများ သတိပြုရန် { #analyst-cautions }

- **အချိန်များသည် local ဖြစ်သည်။** Windows သည် ကွန်ပျူတာ၏ local time ကို offset မပါဘဲ ရေးပြီး header က
  `#Time Format: Local` ဟု ဖော်ပြသည်။ `TimeZone` သည် `Local` ဖြစ်သည်၊ header က UTC ဟု ဖော်ပြလျှင် `UTC`၊ header
  က မဖော်ပြလျှင် သို့မဟုတ် log တွင် header မရှိလျှင် `Unknown` ဖြစ်သည်။ Juntei သည် အချိန်ကို ရေးထားသည့်အတိုင်း
  ထိန်းထားသည်။ ကွန်ပျူတာ၏ time zone ကို `parse-registry system-info` ဖြင့် ရှာပြီး ၎င်း၏ offset ကို
  `--assume-offset` ဖြင့် `super-timeline` သို့ ပေးပါ။ log ကာလအတွင်း daylight saving time သို့ ပြောင်းခြင်း
  သို့မဟုတ် ၎င်းမှ ပြန်ပြောင်းခြင်း ရှိခဲ့လျှင် offset တစ်ခုတည်းသည် log ၏ အစိတ်အပိုင်းတစ်ခုအတွက် မှားနေမည်။
- **သတ်မှတ်ထားသည်ကိုသာ မှတ်တမ်းတင်သည်။** drop လုပ်ခဲ့သော packet များအတွက် logging မရှိလျှင် `DROP` စာကြောင်း
  မရှိဘဲ ခွင့်ပြုခဲ့သော connection များအတွက် logging မရှိလျှင် `ALLOW` စာကြောင်း မရှိပါ။ firewall ပိတ်ထားသော
  profile သည် ဘာမှ မှတ်တမ်းမတင်ပါ။ Windows 11 ပေါ်ရှိ စမ်းသပ်မှုများတွင် မည်သည့် ပရိုဂရမ်မျှ listen မလုပ်နေသော port
  သို့ connection ကြိုးပမ်းမှုများသည် စာကြောင်း လုံးဝ မကျန်ခဲ့ဘဲ rule တစ်ခုက ပိတ်ဆို့ထားသော listen လုပ်နေသည့် port
  သို့ ကြိုးပမ်းမှုများကိုမူ `DROP` အဖြစ် မှတ်တမ်းတင်ခဲ့သည်။ port scan တစ်ခုသည် ၎င်းပို့ခဲ့သော packet များထက်
  အများကြီး နည်းသော စာကြောင်းများကိုသာ ချန်ထားနိုင်သည်။
- **`ALLOW` စာကြောင်းသည် အောင်မြင်သော session မဟုတ်ပါ။** firewall က connection ကို တည်ဆောက်ခွင့်ပြုခဲ့သည်။
  service က ၎င်းကို ငြင်းပယ်နိုင်သေးပြီး log တွင် session ၏ ကြာချိန် သို့မဟုတ် ပို့ခဲ့သော byte များ မပါပါ။ `Size`
  သည် drop လုပ်ခဲ့သော packet ၏ အရွယ်အစား ဖြစ်သည်။ ခွင့်ပြုခဲ့သော connection များအတွက် Windows က 0 ဟု ရေးသည်။
- **Direction သည် ကွန်ပျူတာ၏ ရှုထောင့်မှ ဖြစ်သည်။** `SEND` တွင် source သည် ကွန်ပျူတာကိုယ်တိုင် ဖြစ်ပြီး
  `RECEIVE` တွင် destination သည် ကွန်ပျူတာကိုယ်တိုင် ဖြစ်သည်။ address အများအပြားရှိသော ကွန်ပျူတာသည် ၎င်းတို့
  တစ်ခုစီအောက်တွင် ပေါ်လာနိုင်သည်။
- **Process ID သည် process တစ်ခုကို ဖော်ပြပြီး ပရိုဂရမ် သို့မဟုတ် အသုံးပြုသူကို မဖော်ပြပါ။** `ProcessID` သည်
  `pid` field ပါသော log များတွင်သာ ရှိသည်။ process ID များကို ပြန်လည်အသုံးပြုသောကြောင့် ၎င်းတို့ကို တူညီသော
  အချိန်မှ process ဖန်တီးမှု event များ (Security 4688 သို့မဟုတ် Sysmon 1) နှင့် တိုက်ဆိုင်စစ်ဆေးပါ။ Process ID 4
  သည် System process ဖြစ်သည်- kernel ၏ SMB server၊ HTTP.sys (WinRM နှင့် IIS ကို ဝန်ဆောင်မှုပေးသည်) နှင့် ICMP
  တို့ကို ၎င်းဖြင့် မှတ်တမ်းတင်သည်။
- **စာကြောင်းများသည် အစီအစဉ်မကျ ဖြစ်နိုင်ပြီး ပျောက်ဆုံးနိုင်သည်။** Windows သည် log ကို အသုတ်လိုက် ရေးသည်။
  `INFO-EVENTS-LOST` စာကြောင်းတွင် Windows က ၎င်းကို ရေးခဲ့သည့်အချိန် ပါပြီး ထိုအချိန်သည် ၎င်းနောက်ရှိ
  စာကြောင်းများထက် နောက်ကျနိုင်သည်။ ပျောက်ဆုံးသွားသော စာကြောင်းများကို ပြန်မရနိုင်ပါ။
- **Log ကို ပြောင်းလဲနိုင်သည်။** ၎င်းသည် text ဖိုင်တစ်ခု ဖြစ်သည်- administrator အခွင့်အရေးရှိသူ မည်သူမဆို logging
  ကို ပိတ်နိုင်၊ log ကို ပြင်နိုင် သို့မဟုတ် ဖျက်နိုင်သည်။ ကွက်လပ်တစ်ခုသည် လက်ဆော့ပြင်ဆင်မှု၏ သက်သေ မဟုတ်သော်လည်း
  ဆက်တင်များကို စစ်ဆေးပြီး ထိုဖိုင်များအတွက် `$MFT` နှင့် USN Journal ကိုလည်း စစ်ဆေးပါ။

## Juntei ဖြင့် ခွဲခြမ်းစိတ်ဖြာခြင်း { #parse-with-juntei }

```text
Usage: juntei parse-file firewall <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Windows Firewall logs
  -f, --file <FILE>      Parse one log

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file firewall -d evidence/ -o firewall.csv
juntei parse-file firewall -d evidence/ -t jsonl | jq 'select(.Action == "DROP")'
juntei parse-file firewall -f Windows/System32/LogFiles/Firewall/pfirewall.log
```

မူလဖိုင်ပုံစံမှာ CSV ဖြစ်သည်။ `-t csv`၊ `-t json` သို့မဟုတ် `-t jsonl` ပါပြီး `-o` မပါလျှင် record များကို stdout သို့
ရေးသည်။ ရွေးချယ်စရာနှစ်ခုလုံး မပါလျှင် အနှစ်ချုပ်သာ ပြသည်- log များနှင့် ၎င်းတို့၏ header version များ၊ action နှင့်
direction အလိုက် record များ၊ ရေးထားသည့်အတိုင်း ပထမဆုံးနှင့် နောက်ဆုံး အချိန်၊ Windows မှတ်တမ်းမတင်နိုင်ခဲ့သော
စာကြောင်းများ၊ drop လုပ်ခဲ့သော packet များ၏ ရင်းမြစ်များနှင့် protocol နှင့် local port အလိုက် ခွင့်ပြုခဲ့သော inbound
connection များ။ ရှိပြီးသား output ကို ထပ်ရေးရန် `-C` ထည့်ပါ။ `-C` ပါသော်လည်း output ကို input ဖိုင်တစ်ခုခုပေါ်သို့
ဘယ်တော့မှ ထပ်မရေးပါ။

Juntei သည် စာကြောင်းတစ်ကြောင်းလျှင် record တစ်ခုကို log အလိုက် path အစီအစဉ်အတိုင်း ရေးပြီး log တစ်ခုစီကို တစ်ကြိမ်လျှင်
စာကြောင်းတစ်ကြောင်း ဖတ်သည်။ `-f` ပါလျှင် ဖိုင်သည် firewall ၏ header ဖြင့် စတင်ပါက မည်သည့် ဖိုင်အမည်ကိုမဆို ဖတ်သည်။
header ပျောက်နေသော log (ဥပမာ ဖိုင်၏ အစပိုင်း ပြတ်သွားသောကြောင့်) ကို Windows ၏ အမည်များ (`pfirewall.log` နှင့်
`pfirewall.log.old`) ဖြစ်မှသာ Windows ၏ field အစီအစဉ်ဖြင့် ဖတ်ပြီး `Problems` က ထိုသို့ ဖော်ပြသည်။ ပျက်စီးမှုက run
ကို မရပ်တန့်စေပါ- ပြတ်တောက်နေသော၊ ၎င်း၏ နောက်ဆုံး field နောက်တွင် value များ ပါနေသော၊ ၎င်း၏ field နှင့် မကိုက်ညီသော
value ပါသော၊ NUL byte များ ပါဝင်သော သို့မဟုတ် 8,192 byte ထက် ရှည်သော စာကြောင်းသည် ဖတ်နိုင်သမျှကို ထိန်းထားပြီး
`Problems` က ဘာမှားနေသည်ကို ဖော်ပြသည်။

## ထုတ်ယူမှု field များ { #output-fields }

| Field | အဓိပ္ပာယ်ဖော်ပုံ |
|---|---|
| `Time` | ရေးထားသည့်အတိုင်း စာကြောင်း၏ `date` နှင့် `time` (`YYYY-MM-DD HH:MM:SS`)၊ သို့မဟုတ် log သည် UTC ဖြစ်ကြောင်း header က ဖော်ပြလျှင် `Z` နှင့်အတူ။ စာကြောင်းတွင် မှန်ကန်သော ရက်စွဲ သို့မဟုတ် အချိန် မရှိလျှင် ဗလာ။ |
| `TimeZone` | log ၏ `#Time Format` စာကြောင်းမှ `Local`၊ `UTC` သို့မဟုတ် `Unknown`။ အထက်ပါ သတိပြုရန်များကို ကြည့်ပါ။ |
| `Action` | `ALLOW`၊ `DROP` သို့မဟုတ် `INFO-EVENTS-LOST`။ အခြား action မှန်သမျှကို ရေးထားသည့်အတိုင်း ထိန်းထားသည်။ |
| `Protocol` | `TCP`၊ `UDP`၊ `ICMP` (ICMPv6 လည်း အပါအဝင်) သို့မဟုတ် IGMP အတွက် `2` ကဲ့သို့ protocol နံပါတ်။ |
| `SourceIP`, `SourcePort` | connection သို့မဟုတ် packet လာခဲ့သည့်နေရာ။ |
| `DestinationIP`, `DestinationPort` | ၎င်း သွားခဲ့သည့်နေရာ။ |
| `Direction` | `path` field- `SEND` (outbound)၊ `RECEIVE` (inbound)၊ `FORWARD` သို့မဟုတ် `UNKNOWN`။ |
| `ProcessID` | socket ကို ပိုင်ဆိုင်သော process (`pid`၊ မကြာသေးမီ Windows 11 version များတွင်သာ)။ |
| `Size` | packet ၏ အရွယ်အစား၊ byte ဖြင့်။ ခွင့်ပြုခဲ့သော connection များအတွက် 0။ |
| `TcpFlags` | drop လုပ်ခဲ့သော TCP packet ၏ flag များ- `A` (ACK)၊ `F` (FIN)၊ `P` (PSH)၊ `R` (RST)၊ `S` (SYN) နှင့် `U` (URG)။ |
| `TcpSyn`, `TcpAck` | TCP sequence နှင့် acknowledgment နံပါတ်များ။ |
| `TcpWin` | TCP window အရွယ်အစား။ |
| `IcmpType`, `IcmpCode` | ICMP packet ၏ type နှင့် code။ |
| `Info` | `INFO-EVENTS-LOST` အတွက် ပျောက်ဆုံးသွားသော စာကြောင်း အရေအတွက်။ |
| `Details` | Windows မရေးသော field များနှင့် နောက်ဆုံး field နောက်ရှိ value များ (`Extra1`၊ `Extra2` စသည်)၊ `name: value` အတွဲများအဖြစ်။ |
| `SourceFile` | log၊ input directory မှ စတင်သော relative path။ |
| `Line` | log အတွင်းရှိ စာကြောင်းနံပါတ်။ |
| `LinePart` | NUL ဘိုက်များကြောင့် စာကြောင်းတစ်ကြောင်းကို အပိုင်းများ ခွဲထားပါက 1 မှ စသော အပိုင်းနံပါတ်။ မခွဲထားပါက ကွက်လပ်ဖြစ်သည်။ |
| `Problems` | ပြတ်တောက်နေသော သို့မဟုတ် ပျက်စီးနေသော စာကြောင်း၊ ၎င်း၏ field နှင့် မကိုက်ညီသော value၊ header မပါသော log သို့မဟုတ် time format မပါသော header။ မဖျောက်ပါနှင့်။ |

log ရှိ `-` တစ်ခုစီသည် ဗလာ value ဖြစ်သည်။ JSON နှင့် JSONL သည် တူညီသော field များကို ထိန်းထားသည်- `Line` သည်
နံပါတ်၊ `Details` သည် object၊ `Problems` သည် စာရင်း ဖြစ်ပြီး ဗလာ value များသည် `null` ဖြစ်သည်။ log တွင်
ကွန်ပျူတာ သို့မဟုတ် အသုံးပြုသူ အမည် မပါပါ- ကွန်ပျူတာသည် log ကို သိမ်းထားသည့် disk ရှိသော ကွန်ပျူတာ ဖြစ်သည်။

## Timeline အပြုအမူ { #timeline-behavior }

`auto-parse` သည် record များကို `NetworkActivity/FirewallLogs.csv` (သို့မဟုတ် `.json`/`.jsonl`) အဖြစ် သိမ်းဆည်းပြီး
ပေါင်းစပ်ထားသော `-j` timeline ထဲသို့ ထည့်သည်။ `-Z` ပါလျှင် UTC အချိန်များကို ထို offset ဖြင့် ပြပြီး local နှင့်
unknown အချိန်များကို မူလအတိုင်း ထားသည်။ `super-timeline` သည် စာကြောင်းတစ်ကြောင်းစီ၏ `Time` မှ event တစ်ခု
ဖန်တီးသည်- `Windows Firewall allowed outbound connection`၊ `Windows Firewall allowed inbound connection`၊
`Windows Firewall dropped inbound packet`၊ `Windows Firewall dropped outbound packet` သို့မဟုတ်
`Windows Firewall could not log every event` ဖြစ်ပြီး `TCP 192.0.2.8:50438 -> 192.0.2.10:5985` ကို path အဖြစ်
ထားသည် (IPv6 address ကို square bracket အတွင်း)။ local time သည် `--assume-offset` ပါမှသာ event ဖြစ်လာသည်။

စာကြောင်းတိုင်း ပါဝင်သည်။ Windows သည် တစ်ခုလျှင် 32 MB အထိရှိသော ဖိုင် အများဆုံး နှစ်ခုကိုသာ ထိန်းထားပြီး ဖိုင်တစ်ခုစီတွင်
စာကြောင်း သိန်းဂဏန်းခန့် ရှိသည်။ ပိတ်ဆို့ခံရသော scan များနှင့် မမျှော်လင့်ထားသော connection များသည် စုံစမ်းစစ်ဆေးသူက
timeline တွင် ရှာဖွေသည့်အရာများပင် ဖြစ်သည်။

## စုံစမ်းစစ်ဆေးမှု ဗျူဟာ { #investigation-strategy }

1. အနှစ်ချုပ်ကို ဖတ်ပါ- drop လုပ်ခဲ့သော packet များ၏ ရင်းမြစ်များနှင့် local port အလိုက် ခွင့်ပြုခဲ့သော inbound
   connection များက scan များနှင့် ပြင်ပသို့ ဖွင့်ထားသော service များကို တစ်ချက်ကြည့်ရုံဖြင့် ပြသည်။
2. မမျှော်လင့်ထားသော address များမှ remote access port များ (RDP 3389၊ SMB 445၊ WinRM 5985 နှင့် 5986၊ SSH 22)
   သို့ inbound connection များကိုလည်းကောင်း၊ မရင်းနှီးသော address များသို့ outbound connection များကိုလည်းကောင်း
   ရှာပါ၊ အထူးသဖြင့် သံသယဖြစ်ဖွယ် process တစ်ခုနှင့် ကိုက်ညီသော process ID မှ ဖြစ်လျှင်။
3. connection တစ်ခု မဖြစ်ခဲ့ဟု ကောက်ချက်မချမီ logging ဆက်တင်များနှင့် `INFO-EVENTS-LOST` စာကြောင်းများကို
   စစ်ဆေးပါ။
4. အချိန်များကို ကွန်ပျူတာ၏ offset ဖြင့် ပြောင်းပြီးနောက် logon event များ (logon type 3 သို့မဟုတ် 10 ပါသော Security
   4624)၊ process ဖန်တီးမှု event များ၊ [SRUM](srum.md) ၏ ကွန်ရက်အသုံးပြုမှုနှင့် အဝေးရှိ ကွန်ပျူတာ၏ log များနှင့်
   နှိုင်းယှဉ်ပါ။ Filtering Platform Connection auditing ဖွင့်ထားခဲ့လျှင် Security event 5156 (ခွင့်ပြု) နှင့် 5157
   (ပိတ်ဆို့) တို့သည် တူညီသော ဆုံးဖြတ်ချက်များကို ပရိုဂရမ်၏ path နှင့်အတူ မှတ်တမ်းတင်သည်။

## စမ်းသပ်ထားသော ဗားရှင်းများ { #tested-versions }

စမ်းသပ်မှုများတွင် Windows 11 version 26H2 (build 26300) က lab VM ပေါ်တွင် ရေးခဲ့သော log များကို အသုံးပြုသည်- IPv4
နှင့် IPv6 ပေါ်ရှိ ခွင့်ပြုခဲ့သောနှင့် drop လုပ်ခဲ့သော TCP၊ UDP နှင့် ICMP traffic၊ `pfirewall.log.old` သို့ rotation
တစ်ကြိမ်၊ header နောက်တွင် Windows ရေးခဲ့သော NUL padding နှင့် တကယ့် `INFO-EVENTS-LOST` စာကြောင်းတစ်ကြောင်း
ပါဝင်သည်။ address များကို documentation address များဖြင့် အစားထိုးထားသည်။ Plaso ၏ အများသုံး စမ်းသပ် log နှင့်
synthetic log များသည် Windows Vista မှ Windows 10 အထိ၏ 17-field layout ကို လွှမ်းခြုံပြီး synthetic log များသည်
အခြား path ရှိ log များ၊ ထပ်နေသော header များ၊ အခြား field အစီအစဉ်များနှင့် time format များ၊ ပျောက်နေသော header
များနှင့် ပျက်စီးနေသော စာကြောင်းများကိုလည်း လွှမ်းခြုံသည်။ Juntei သည် plaso ၏ ကိုယ်ပိုင် စမ်းသပ်မှု မျှော်လင့်ထားသော
value များကို ပေးပြီး သီးခြား Python reader တစ်ခုသည် စာကြောင်းတိုင်း၏ field တိုင်းတွင် တူညီသော value ကို ပေးသည်။
[Parser မှန်ကန်မှု စစ်ဆေးခြင်း](../resources/validation.md#windows-firewall-logs) ကို ကြည့်ပါ။

## နောက်ထပ် အသေးစိတ်များ { #further-details }

- [လုံခြုံရေးဆက်တင်များ](security-settings.md)- firewall profile များ ဖွင့်ထားခြင်း ရှိ/မရှိ
- [စနစ်အချက်အလက်](system-info.md)- `--assume-offset` အတွက် ကွန်ပျူတာ၏ time zone
- [SRUM](srum.md)- အပလီကေးရှင်းအလိုက် ကွန်ရက်အသုံးပြုမှု
- [Microsoft: Windows Firewall logging ကို configure လုပ်ခြင်း](https://learn.microsoft.com/en-us/windows/security/threat-protection/windows-firewall/configure-the-windows-firewall-log)
- [Microsoft: Set-NetFirewallProfile](https://learn.microsoft.com/en-us/powershell/module/netsecurity/set-netfirewallprofile)
- [plaso ၏ Windows Firewall parser](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/winfirewall.py)
