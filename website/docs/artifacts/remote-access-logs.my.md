# အဝေးမှ ဝင်ရောက်သည့် ကိရိယာ မှတ်တမ်းများ { #remote-access-tool-logs }

## Log များတွင် မှတ်တမ်းတင်သည့်အရာ { #what-the-logs-record }

Remote access tool များသည် ၎င်းတို့ run နေသော ကွန်ပျူတာပေါ်တွင် ကိုယ်ပိုင် log များကို ရေးသားသည်။ ဤ tool များသည်
signed ဖြစ်ပြီး မကြာခဏ ခွင့်ပြုထားသောကြောင့် တိုက်ခိုက်သူများသည် interactive access နှင့် ဖိုင်လွှဲပြောင်းခြင်းအတွက်
၎င်းတို့ကို install လုပ်ကြသည်။ ၎င်းတို့၏ log များတွင် အခြားတစ်ဖက်၏ ID၊ အမည်နှင့် လိပ်စာ၊ ချိတ်ဆက်မှုကို မည်သို့
အတည်ပြုခဲ့သည်၊ ၎င်း မည်သည့်အချိန်တွင် စတင်ပြီး ပြီးဆုံးခဲ့သည်၊ မည်သည့်ဖိုင်များကို ပို့ခဲ့သည်နှင့် မည်သည့် command များကို
run ခဲ့သည်တို့ကို မှတ်တမ်းတင်သည်။ `parse-file remote-access` သည် အောက်ပါတို့ကို ဖတ်သည်-

- **AnyDesk:**
  - `connection_trace.txt`: ချိတ်ဆက်မှု တောင်းဆိုချက် တစ်ခုလျှင် စာကြောင်းတစ်ကြောင်း၊ ၎င်း၏ direction၊ ၎င်း မည်သို့
    ပြီးဆုံးခဲ့သည် (local အသုံးပြုသူက လက်ခံခဲ့သော တောင်းဆိုချက်အတွက် `User`၊ password အတွက် `Passwd`၊ သိမ်းဆည်းထားသော
    login အတွက် `Token` နှင့် `REJECTED`) နှင့် အခြားတစ်ဖက်၏ AnyDesk ID တို့နှင့်အတူ၊
  - `file_transfer_trace.txt`: ဖိုင်လွှဲပြောင်းမှု တစ်ခုစီ၏ စတင်ချိန်နှင့် ပြီးဆုံးချိန်၊ ဖိုင်အမည်နှင့်အတူ၊
  - trace log များ (`ad.trace`၊ `ad_svc.trace` နှင့် custom build များ၏ log များ)- session တောင်းဆိုချက်များ၊
    အခြားတစ်ဖက်၏ ID၊ လိပ်စာ၊ operating system နှင့် version၊ authentication ရလဒ်များ၊ session တစ်ခုစီ၏ အဆုံး၊
    ဖိုင်များ ပို့ခဲ့သည့် ဖိုင်တွဲများနှင့် AnyDesk ကို စတင်ခဲ့သည့် command line များ။
- **TeamViewer:**
  - `Connections_incoming.txt`: ပြီးဆုံးသွားသော အဝင် ချိတ်ဆက်မှု တစ်ခုစီ၊ အခြားတစ်ဖက်၏ ID နှင့် အမည်၊ စတင်ချိန်နှင့်
    ပြီးဆုံးချိန်၊ local အသုံးပြုသူနှင့် connection type တို့နှင့်အတူ၊
  - `Connections.txt`: အထွက် ချိတ်ဆက်မှု တစ်ခုစီ၊ အမည်မှလွဲ၍ တူညီသော field များနှင့်အတူ၊
  - `TeamViewer<version>_Logfile.log`: အဝင်နှင့် အထွက် session တောင်းဆိုချက်များ၊ session တစ်ခုစီ၏ participant
    များ၊ အခြားတစ်ဖက်၏ လိပ်စာ၊ ဖိုင်လွှဲပြောင်းမှုများနှင့် session တစ်ခုစီ၏ အဆုံး။
- **Splashtop Streamer:**
  - `SPLog.txt`: ချိတ်ဆက်လာသော client များ ၎င်းတို့၏ အမည်နှင့် လိပ်စာများနှင့်အတူ၊ session များ၊ ဖိုင်လွှဲပြောင်းမှုများနှင့်
    ချိတ်ဆက်မှု ဖြတ်တောက်ခြင်းများ၊
  - `FTCLog.txt`: ဖိုင်လွှဲပြောင်းမှု တစ်ခုလျှင် စာကြောင်းတစ်ကြောင်း၊ ဖိုင်၊ ၎င်း၏ အရွယ်အစား၊ direction၊ ရလဒ်နှင့်
    အခြားတစ်ဖက်၏ အမည်နှင့် လိပ်စာ တို့နှင့်အတူ။
- **RustDesk:** ၎င်း၏ `log` ဖိုင်တွဲ ရှိ log များ- ချိတ်ဆက်မှု တစ်ခုစီ လာခဲ့သည့် လိပ်စာ၊ ၎င်းကို မည်သို့ authenticate
  လုပ်ခဲ့သည်နှင့် ၎င်း အဘယ်ကြောင့် ပိတ်သွားသည်။
- **Atera:** agent package တစ်ခုစီ၏ `log.txt`။ console ၏ terminal
  (`AgentPackageRunCommandInteractive`) သည် technician က run ခဲ့သော command တစ်ခုစီ၊ ၎င်းကို run ခဲ့သည့်
  ဖိုင်တွဲနှင့် ၎င်း၏ output ကို ရေးသည်။
- **ScreenConnect:** client ၏ `user.config`- client ချိတ်ဆက်ခဲ့သော relay host များ၊ ၎င်းတို့ တစ်ခုစီ resolve
  ဖြစ်ခဲ့သည့် လိပ်စာ (`HostToAddressMap`) နှင့် ဖိုင်များကို နောက်ဆုံး ပို့ခဲ့သည့် ဖိုင်တွဲ (`SendFilesDirectory`)
  တို့နှင့်အတူ။ ၎င်းတွင် အချိန် လုံးဝ မပါပါ။

<span class="evidence-strength">အကောင်းဆုံး ကောက်ချက်:</span> tool သည် မှတ်တမ်းတင်ထားသော အချိန်တွင် ဖော်ပြထားသော ID
သို့မဟုတ် လိပ်စာနှင့် ချိတ်ဆက်မှုတစ်ခုကို မှတ်တမ်းတင်ခဲ့ပြီး ၎င်း log လုပ်ခဲ့သော လွှဲပြောင်းမှုများကိုလည်း မှတ်တမ်းတင်ခဲ့သည်။
ချိတ်ဆက်မှု record တစ်ခုက အခြားတစ်ဖက်တွင် မည်သူ ထိုင်နေခဲ့သည် သို့မဟုတ် session အတွင်း ၎င်းတို့ ဘာလုပ်ခဲ့သည်ကို
မပြပါ။ Logon များ၊ process ဖန်တီးမှုနှင့် file system အထောက်အထားများဖြင့် တိုက်ဆိုင်စစ်ဆေးပါ။

## တည်နေရာနှင့် စုဆောင်းခြင်း { #location-and-collection }

```text
C:\ProgramData\AnyDesk\connection_trace.txt
C:\ProgramData\AnyDesk\file_transfer_trace.txt
C:\ProgramData\AnyDesk\ad_svc.trace
C:\Users\<user>\AppData\Roaming\AnyDesk\ad.trace
C:\Users\<user>\AppData\Roaming\AnyDesk\connection_trace.txt
C:\Program Files\TeamViewer\Connections_incoming.txt
C:\Program Files\TeamViewer\TeamViewer15_Logfile.log
C:\Users\<user>\AppData\Roaming\TeamViewer\Connections.txt
C:\Program Files (x86)\Splashtop\Splashtop Remote\Server\log\SPLog.txt
C:\Program Files (x86)\Splashtop\Splashtop Remote\Server\log\FTCLog.txt
C:\Windows\ServiceProfiles\LocalService\AppData\Roaming\RustDesk\log\server\
C:\Users\<user>\AppData\Roaming\RustDesk\log\
C:\Program Files\ATERA Networks\AteraAgent\Packages\AgentPackageRunCommandInteractive\log.txt
C:\ProgramData\ScreenConnect Client (<id>)\user.config
C:\Windows\SysWOW64\config\systemprofile\AppData\Local\ScreenConnect Client (<id>)\user.config
```

Install လုပ်ထားသော AnyDesk သည် ၎င်း၏ service ဖိုင်များကို `ProgramData` တွင် ရေးသည်။ portable မိတ္တူသည်
အသုံးပြုသူ၏ `AppData` တွင် ရေးသည်။ Custom AnyDesk build များသည် `ad_<name>` ဖိုင်တွဲခွဲများကို အသုံးပြုသည်။
TeamViewer သည် `TeamViewer<version>_Logfile.log` ကို program ၏ ဘေးတွင် ရေးပြီး install မလုပ်ဘဲ run သည့်အခါ
အသုံးပြုသူ၏ `AppData` တွင်လည်း ရေးသည်။ Directory input နှင့် `auto-parse` သည် ဤ log များကို ၎င်းတို့၏ အမည်ဖြင့်
ရှာဖွေသည်- အခြား program များကလည်း တူညီသော အမည်များကို အသုံးပြုသောကြောင့် `Connections.txt` ကို `TeamViewer`
ဖိုင်တွဲ အတွင်းတွင်သာ၊ RustDesk ၏ log များကို `RustDesk` ဖိုင်တွဲ အတွင်းတွင်သာ ရှာသည်။ Atera ၏ `log.txt` ကို
`AgentPackage<name>` ဖိုင်တွဲ အတွင်းတွင်သာ၊ `user.config` ကို `ScreenConnect Client` ဖိုင်တွဲ အတွင်းတွင်သာ ဖတ်သည်။
ဖိုင်တစ်ခုတည်းအတွက် `-f` ကို အသုံးပြုပါ။ ထိုအခါတွင်လည်း ဖိုင်ကို မည်သို့ ဖတ်မည်ကို ၎င်း၏ အမည်နှင့် ဖိုင်တွဲများက
ဆုံးဖြတ်သည်။

Tool များသည် ၎င်းတို့၏ log များကို rotate လုပ်ပြီး (`ad.trace.old`၊ `TeamViewer15_Logfile_OLD.log`) မကြာသေးမီက
log များကိုသာ ထိန်းထားသည်။ ဖိုင်တွဲ တစ်ခုလုံးကို rotate လုပ်ထားသော မိတ္တူများနှင့်အတူ စုဆောင်းပါ။ Kumade သည်
AnyDesk၊ TeamViewer၊ Splashtop နှင့် RustDesk log များကို မူလအတိုင်း စုဆောင်းသည်။ ရွေးချယ်နိုင်သော `--remote-logs`
group သည် Atera ၏ package log များကို ထပ်ထည့်ပြီး `--remote-profiles` သည် ScreenConnect ၏ `user.config` ကို
ထပ်ထည့်ကာ user နှင့် system profile များမှလည်း စုဆောင်းသည်။

ScreenConnect ၏ client သည် ၎င်း၏ ချိတ်ဆက်မှုများ၊ command များနှင့် ဖိုင်လွှဲပြောင်းမှုများကို ဖိုင်များတွင် မဟုတ်ဘဲ
Application event log တွင် ရေးသည်- ၎င်းတို့ကို Hayabusa ဖြင့် ဖတ်ပါ။ ကိုယ်တိုင် host လုပ်ထားသော ScreenConnect
server သည် ၎င်း၏ session များကို `App_Data\Session.db` တွင် ထိန်းထားပြီး ဤ command က ၎င်းကို မဖတ်နိုင်သေးပါ။

## စိစစ်သူများ သတိပြုရန် { #analyst-cautions }

- **Tool များနှင့် log များအကြား နာရီများ ကွဲပြားသည်။** `TimeZone` က `Time` တစ်ခုစီကို မည်သို့ ပြုလုပ်ခဲ့သည်ကို
  ဖော်ပြသည်-
  - `UTC`: tool က UTC ကို ရေးသည်။ AnyDesk ၏ trace log များသည် ထိုသို့ ရေးပြီး Windows ပေါ်တွင် AnyDesk ၏ စာရင်း
    နှစ်ခုလည်း ထိုသို့ ရေးသည်။ TeamViewer ၏ connection စာရင်း နှစ်ခုလည်း UTC ကို ရေးသည်။
  - `+09:00` ကဲ့သို့ offset- log က ၎င်းကို ရေးသည်။ RustDesk သည် ၎င်းကို စာကြောင်းတိုင်းတွင် ရေးသည်။ TeamViewer သည်
    ကွန်ပျူတာ၏ offset ကို ၎င်း၏ log ရှိ `Start:` စာကြောင်းများတွင် ရေးသည်- စာကြောင်းတစ်ကြောင်းစီသည် ၎င်းရှေ့ရှိ
    `Start:` စာကြောင်း၏ offset ကို ယူပြီး ၎င်းတို့အားလုံး၏ အပေါ်ရှိ စာကြောင်းများသည် ပထမတစ်ကြောင်း၏ offset ကို
    ယူသည်။ run နေစဉ် နာရီ ပြောင်းလဲမှု (daylight saving time) သည် နောက် `Start:` စာကြောင်း အထိ အချိန်များကို
    တစ်နာရီ ရွှေ့စေသည်။
  - `Local`: offset ရေးမထားသော ကွန်ပျူတာ၏ local time (Splashtop ၏ `FTCLog.txt`၊ Atera ၏ log များ၊ Linux နှင့်
    macOS ပေါ်ရှိ AnyDesk ၏ စာရင်းများ၊ `Start:` စာကြောင်း မပါသော TeamViewer log)။ ထိုအခါ `Time` တွင်လည်း offset မပါပါ-
    `super-timeline` သည် ၎င်းကို `--assume-offset` ပါမှသာ အသုံးပြုသည်။
  - `Local (no year)`: Splashtop ၏ `SPLog.txt` သည် လနှင့် ရက်ကို နှစ်မပါဘဲ ရေးသောကြောင့် `Time` သည် ဗလာ
    ဖြစ်သည်။ `TimeWritten` က ရေးထားသည့်အတိုင်း အချိန်ကို ထိန်းထားသည်။

  Juntei သည် ဖိုင်၏ ကိုယ်ပိုင်အချိန်များမှ အချိန်ကို ဘယ်တော့မှ မယူပါ။
- **Atera သည် ရက်စွဲများကို ကွန်ပျူတာ၏ regional format ဖြင့် ရေးသည်။** ဥပမာ ဂျပန် ကွန်ပျူတာတွင် `2022/12/27`
  နှင့် ပြင်သစ် ကွန်ပျူတာတွင် `01/09/2022` ဖြစ်သည်။ Juntei သည် ရက်နှင့် လ၏ အစီအစဉ်ကို ဖိုင်တစ်ခုလုံးမှ ဖတ်သည်-
  ၁၂ ရက်နေ့ထက် နောက်ကျသော ရက်တစ်ခုက ၎င်းကို ပြသည်။ မည်သည့် ရက်စွဲကမျှ ၎င်းကို မပြသည့်အခါ `Time` သည် ဗလာ
  ဖြစ်ပြီး `Problems` က အကြောင်းရင်းကို ဖော်ပြသည်- `TimeWritten` ကို ကွန်ပျူတာ၏ regional setting များဖြင့် ဖတ်ပါ။
- **AnyDesk ၏ စာရင်းများသည် မိနစ်အထိသာ တိကျပြီး မအောင်မြင်သော ကြိုးပမ်းမှုများကို ချန်လှပ်ထားသည်။** Windows
  ပေါ်တွင် လက်မခံခဲ့သော password ကြိုးပမ်းမှုများအတွက် သီးခြား စာကြောင်း မရှိပါ။ ကြိုးပမ်းမှုများ
  (`AuthenticationFailed`) နှင့် session တစ်ခုစီ စတင်ခဲ့ပြီး ပြီးဆုံးခဲ့သည့် စက္ကန့်ကို သိရန် trace log များကို ဖတ်ပါ။
- **မည်သူ၏ လိပ်စာ ဖြစ်သနည်း။** AnyDesk ၏ `Logged in from` စာကြောင်း (`Detail` တွင် `relay` ပါသော
  `RemoteAddress`) သည် အခြားတစ်ဖက်က AnyDesk ၏ relay မှတစ်ဆင့် ချိတ်ဆက်ခဲ့သည့် လိပ်စာကို ပေးသည်။ ကွန်ပျူတာ
  နှစ်လုံးလုံး public လိပ်စာ တစ်ခုတည်းကို မျှဝေသုံးစွဲသည့်အခါ ၎င်းသည် နှစ်ဖက်လုံးတွင် တူညီသည်။ `External address`
  (`LocalAddress`) သည် ဤကွန်ပျူတာ၏ ကိုယ်ပိုင် public လိပ်စာ ဖြစ်သည်။ `[address] Incoming connection` သည်
  တိုက်ရိုက် ချိတ်ဆက်မှုတွင် အခြားတစ်ဖက်၏ လိပ်စာ ဖြစ်ပြီး မကြာခဏ private လိပ်စာ ဖြစ်သည်။
- **Direction ကို log ရေးသော ဘက်မှ ကြည့်သည်။** `file_transfer_trace.txt` တွင် ဤကွန်ပျူတာသို့ ပို့ထားသော ဖိုင်သည်
  `download` ဖြစ်ပြီး ဤကွန်ပျူတာမှ ပို့ထားသော ဖိုင်သည် `upload` ဖြစ်သည်။ TeamViewer ၏ `Send file` သည်
  ဤကွန်ပျူတာမှ ပို့သည်။ `Write file` သည် လက်ခံရရှိသော ဖိုင်ကို ဤနေရာတွင် ရေးသည်။
- **အခြားတစ်ဖက်၏ ID သည် လူတစ်ဦး မဟုတ်ပါ။** ၎င်းသည် installation တစ်ခုကို ခွဲခြားသတ်မှတ်သည်။ တိုက်ခိုက်သူသည် tool
  ကို မည်သည့်ကွန်ပျူတာတွင်မဆို install လုပ်နိုင်ပြီး version အချို့တွင် အသုံးပြုသူက alias သတ်မှတ်နိုင်သည်။
- **TeamViewer ၏ participant များတွင် ဤကွန်ပျူတာလည်း ပါဝင်သည်။** TeamViewer login ဝင်ခဲ့သော ID နှင့် တူညီသော ID
  ပါသည့် `Participant` တွင် ထို ID ကို `RemoteID` တွင် မဟုတ်ဘဲ `LocalID` တွင် ထားသည်။
- **Splashtop ၏ `127.0.0.1` မှ ချိတ်ဆက်မှုများ** သည် ၎င်း၏ ကိုယ်ပိုင် process များ ဖြစ်ပြီး event များမှ
  ချန်လှပ်ထားသည်။ `--all-lines` ဖြင့် စာကြောင်းတိုင်း ရှိနေဆဲ ဖြစ်သည်။
- **Message တိုင်းသည် event မဟုတ်ပါ။** Juntei သည် `EventType` အောက်တွင် ဖော်ပြထားသော message များကို
  ဖော်ပြသည်။ Tool များသည် version များအကြား ၎င်းတို့၏ message များကို ပြောင်းလဲသည်- စာကြောင်းတိုင်းကို ထိန်းထားရန်
  `--all-lines` ကို ထည့်ပြီး `Message` တွင် ရှာဖွေပါ။

## Juntei ဖြင့် ခွဲခြမ်းစိတ်ဖြာခြင်း { #parse-with-juntei }

```text
Usage: juntei parse-file remote-access <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find AnyDesk, TeamViewer, Splashtop and RustDesk logs
  -f, --file <FILE>      Parse one log
  -a, --all-lines        Keep every log line, not only the events

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file remote-access -d evidence/ -o remote-access-logs.csv
juntei parse-file remote-access -d evidence/ -t jsonl \
  | jq 'select(.EventType == "Connection" or .EventType == "FileTransfer")'
juntei parse-file remote-access -f TeamViewer15_Logfile.log --all-lines -o teamviewer.csv
```

မူလဖိုင်ပုံစံမှာ CSV ဖြစ်သည်။ `-t csv`၊ `-t json` သို့မဟုတ် `-t jsonl` ပါပြီး `-o` မပါလျှင် record များကို stdout သို့
ရေးသည်။ ရွေးချယ်စရာနှစ်ခုလုံး မပါလျှင် အနှစ်ချုပ်သာ ပြသည်- ရေတွက်ထားသော log များနှင့် event များ၊ အများဆုံး
တွေ့ရသော remote ID များ၊ remote လိပ်စာများနှင့် ဖိုင်များ။ ရှိပြီးသား output ကို ထပ်ရေးရန် `-C` ထည့်ပါ။ `-C`
ပါသော်လည်း output ကို input ဖိုင်တစ်ခုခုပေါ်သို့ ဘယ်တော့မှ ထပ်မရေးပါ။

Juntei သည် event တစ်ခုလျှင် record တစ်ခုကို ဖိုင်နှင့် စာကြောင်း အစီအစဉ်အတိုင်း ရေးသည်။ `--all-lines` ပါလျှင် အခြား
စာကြောင်းတိုင်းသည်လည်း `Line` ကို ၎င်း၏ `EventType` အဖြစ် ထားသော record တစ်ခု ဖြစ်သည်။ TeamViewer က `Start:`
စာကြောင်း တစ်ခုစီ၏ နောက်တွင် ရေးသော block သို့မဟုတ် စာကြောင်းများစွာ ဖြတ်၍ ဆက်နေသော message ၏ ကျန်အပိုင်း
ကဲ့သို့ ကိုယ်ပိုင်အချိန် မပါသော စာကြောင်းကို ၎င်းရှေ့ရှိ စာကြောင်း၏ `Message` တွင် ပေါင်းထည့်သည်။

ပျက်စီးမှုက run ကို မရပ်တန့်စေပါ။ ဗလာ log ကဲ့သို့ ၎င်း၏ log ပုံစံရှိ စာကြောင်း တစ်ကြောင်းမျှ မပါသော ဖိုင်ကို
ဖော်ပြပြီး ကျော်သွားသည်။ မရှိသော ရက်စွဲပါသည့် စာကြောင်းသည် `Time` မပါဘဲ ၎င်း၏ record ကို ထိန်းထားပြီး `Problems`
က အကြောင်းရင်းကို ဖော်ပြသည်။ မှန်ကန်သော UTF-8 သို့မဟုတ် UTF-16 မဟုတ်သော ဖိုင်ကို မမှန်ကန်သော byte များကို
အစားထိုး၍ ဖတ်ပြီး `Problems` က ထိုအကြောင်းကို ဖော်ပြသည်။

## ထုတ်ယူမှု field များ { #output-fields }

| Field | အဓိပ္ပာယ်ဖော်ပုံ |
|---|---|
| `Time` | Event ၏ အချိန်- tool က UTC သို့မဟုတ် offset ကို ရေးသည့်အခါ UTC (RFC 3339၊ `Z` ဖြင့် အဆုံးသတ်)၊ နှစ်ခုစလုံး မရေးသည့်အခါ offset မပါသော local time၊ ရက်စွဲအပြည့်အစုံ မရှိလျှင် (Splashtop ၏ `SPLog.txt`)၊ အချိန် လုံးဝ မရှိလျှင် (ScreenConnect ၏ `user.config`) သို့မဟုတ် ရက်နှင့် လကို ခွဲခြား၍ မရလျှင် (Atera) ဗလာ။ တိကျမှုသည် ရေးထားသည့်အတိုင်း ဖြစ်သည်။ |
| `EndTime` | TeamViewer ၏ connection စာရင်းများအတွက် ချိတ်ဆက်မှု၏ အဆုံး (UTC)။ |
| `TimeWritten` | log ရေးထားသည့်အတိုင်း အတိအကျ ရက်စွဲနှင့် အချိန်။ |
| `TimeZone` | `Time` ကို မည်သို့ ပြုလုပ်ခဲ့သည်- `UTC`၊ `+09:00` ကဲ့သို့ ရေးထားသော offset၊ `Local` သို့မဟုတ် `Local (no year)`။ အချိန်ကွာခြားချက် မမှန်လျှင် `Time` ကို အလွတ်ထားသည်။ `Problems` ကို ကြည့်ပါ။ |
| `Tool` | `AnyDesk`၊ `TeamViewer`၊ `Splashtop`၊ `RustDesk`၊ `Atera` သို့မဟုတ် `ScreenConnect`။ |
| `EventType` | `Connection`၊ `ConnectionRequest`၊ `ConnectionAccepted`၊ `SessionRequest`၊ `SessionStart`၊ `SessionEnd`၊ `Participant`၊ `ParticipantRemoved`၊ `RemoteID`၊ `RemoteAddress`၊ `RemoteInfo`၊ `LocalID`၊ `LocalAddress`၊ `Authentication`၊ `AuthenticationFailed`၊ `FileTransfer`၊ `CommandLine`၊ `Command`၊ `CommandOutput`၊ `WorkingDirectory`၊ `Setting` သို့မဟုတ် `--all-lines` ပါလျှင် `Line`။ |
| `Direction` | log က ဖော်ပြသည့်အခါ log ရေးသော ဘက်မှ ကြည့်၍ `Incoming` သို့မဟုတ် `Outgoing`။ |
| `RemoteID` | တစ်ဖက်စက်၏ AnyDesk သို့မဟုတ် TeamViewer ID ဖြစ်သည်။ AnyDesk `RemoteAddress` အတွက် Juntei သည် တူညီသော process နှင့် thread တွင် ရှေ့တစ်ကြောင်း၌ မှတ်တမ်းတင်ထားသော ID ကို တစ်ကြိမ်သာ အသုံးပြုသည်။ fiber ကိုပါ မှတ်တမ်းတင်ထားလျှင် ၎င်းလည်း တူရမည်။ |
| `RemoteName` | အခြားတစ်ဖက်က ပေးခဲ့သည့်အတိုင်း ၎င်း၏ အမည်- ကွန်ပျူတာအမည်၊ TeamViewer account အမည် သို့မဟုတ် Splashtop display name။ ScreenConnect အတွက် relay host။ |
| `RemoteAddress` | ရေးထားသည့်အတိုင်း အခြားတစ်ဖက်၏ လိပ်စာနှင့် port။ |
| `LocalID` | တူညီသော log ရှိ ရှေ့စာကြောင်းများမှ ရရှိသော ဤကွန်ပျူတာ၏ AnyDesk သို့မဟုတ် TeamViewer ID။ |
| `LocalAddress` | AnyDesk မြင်ခဲ့သည့်အတိုင်း ဤကွန်ပျူတာ၏ public လိပ်စာ (`External address`)။ |
| `LocalUser` | ချိတ်ဆက်မှုတစ်ခုအတွက် TeamViewer မှတ်တမ်းတင်ခဲ့သော Windows အသုံးပြုသူ။ |
| `ProfileUser` | log ရှိနေသော profile- RustDesk ၏ service အတွက် `LocalService` ကဲ့သို့ `AppData` ၏ အပေါ်ရှိ ဖိုင်တွဲ။ profile ပြင်ပရှိ log များအတွက် ဗလာ။ |
| `Authentication` | ချိတ်ဆက်မှုကို မည်သို့ အတည်ပြုခဲ့သည်ကို ရေးထားသည့်အတိုင်း- AnyDesk ၏ `User`၊ `Passwd`၊ `Token` သို့မဟုတ် `REJECTED`၊ `Authenticated by local user`၊ `Passphrase not accepted`၊ Splashtop ၏ `ok`။ |
| `ConnectionType` | `RemoteControl` သို့မဟုတ် `FileTransfer` ကဲ့သို့ TeamViewer ၏ connection type။ |
| `ConnectionID` | TeamViewer ၏ connection GUID၊ Splashtop ၏ session ID သို့မဟုတ် RustDesk ၏ connection နံပါတ် (`#7`)။ |
| `File` | ရေးထားသည့်အတိုင်း လွှဲပြောင်းမှု၏ ဖိုင် သို့မဟုတ် ဖိုင်တွဲ၊ Atera ၏ working ဖိုင်တွဲ သို့မဟုတ် ScreenConnect ၏ `SendFilesDirectory`။ |
| `FileAction` | ၎င်းကို ဘာဖြစ်ခဲ့သည်- `download start`၊ `upload finish`၊ `prepare`၊ `send`၊ `write` သို့မဟုတ် `upload completed` ကဲ့သို့။ |
| `Detail` | Event ၏ ကျန်အပိုင်း- relay၊ fingerprint၊ operating system သို့မဟုတ် version၊ session ပိတ်ခဲ့သည့် အကြောင်းရင်း၊ လွှဲပြောင်းနည်းနှင့် အရွယ်အစား၊ command line၊ Atera command သို့မဟုတ် ၎င်း၏ output၊ ScreenConnect setting။ |
| `Message` | ဆက်ရေးထားသော စာကြောင်းများပါဝင်သည့် မူရင်းမှတ်တမ်း။ ScreenConnect relay များစွာရှိလျှင် `Setting` တွင် XML မှတ်တမ်းအပြည့်အစုံကို သိမ်းပြီး `RemoteAddress` တစ်ခုစီတွင် သက်ဆိုင်ရာ host နှင့် လိပ်စာအတွဲကို သိမ်းသည်။ |
| `Log` | tool ၏ မည်သည့် log ဖြစ်သည်- `connection_trace`၊ `file_transfer_trace`၊ `trace`၊ `Connections_incoming`၊ `Connections`၊ `Logfile`၊ `SPLog`၊ `FTCLog`၊ `log`၊ `package log` သို့မဟုတ် `user.config`။ |
| `SourceFile` | ဖတ်ခဲ့သော ဖိုင်၊ input directory မှ စတင်သော relative path သို့မဟုတ် `-f` ဖြင့် ၎င်း၏ အမည်။ |
| `Line` | ဖိုင်အတွင်း စာကြောင်း၏ နံပါတ်။ `user.config` အတွက် setting စတင်သည့် စာကြောင်း။ |
| `Problems` | မရှိသော ရက်စွဲ၊ မမှန်ကန်သော စာသား သို့မဟုတ် Unicode မဟုတ်သော path။ မဖျောက်ပါနှင့်။ |

JSON နှင့် JSONL သည် တူညီသော field များကို ထိန်းထားသည်- `Line` သည် နံပါတ်၊ `Problems` သည် စာရင်း ဖြစ်ပြီး ဗလာ
value များသည် `null` ဖြစ်သည်။

## Timeline အပြုအမူ { #timeline-behavior }

`auto-parse` သည် record များကို `LateralMovement/RemoteAccessLogs.csv` (သို့မဟုတ် `.json`/`.jsonl`) အဖြစ်
သိမ်းဆည်းပြီး ပေါင်းစပ်ထားသော `-j` timeline ထဲသို့ ထည့်သည်။ `-Z` ပါလျှင် UTC အချိန်များကို ထို offset ဖြင့် ပြသည်။
`TimeWritten` နှင့် local time များကို မူလအတိုင်း ထားသည်။ `super-timeline` သည် record တစ်ခုစီ၏ `Time` မှ event
တစ်ခုကို `AnyDesk session request` ကဲ့သို့ tool နှင့် event ဖြင့် label တပ်၍ ဖန်တီးပြီး ချိတ်ဆက်မှု၏ `EndTime` မှ
ဒုတိယ event တစ်ခုကို ဖန်တီးသည်။ offset မပါသော local time သည် `--assume-offset` ပါမှသာ event ဖြစ်လာပြီး
ရက်စွဲအပြည့်အစုံ မပါသော record ကို အချိန်မပါသော record အဖြစ် ရေတွက်သည်။

## စုံစမ်းစစ်ဆေးမှု ဗျူဟာ { #investigation-strategy }

1. `Connection` record များကို စာရင်းပြုစုပါ- အခြားတစ်ဖက်၏ ID များ၊ တောင်းဆိုချက် တစ်ခုစီကို မည်သို့
   အတည်ပြုခဲ့သည် (`Authentication`) နှင့် မည်သည့်အချိန်တွင်။ `Passwd` သို့မဟုတ် `Token` ချိတ်ဆက်မှုအတွက် keyboard
   ရှေ့တွင် မည်သူမျှ ရှိနေရန် မလိုအပ်ခဲ့ပါ။
2. ထို ID များ ချိတ်ဆက်ခဲ့သည့် လိပ်စာများ (`RemoteAddress`) နှင့် session ၏ တိကျသော စတင်ချိန်နှင့် ပြီးဆုံးချိန်ကို
   သိရန် ၎င်းတို့ကို trace log များနှင့် TeamViewer ၏ log တွင် ရှာပါ။
3. သယ်ဆောင်လာခဲ့သော tool များ သို့မဟုတ် ထုတ်ယူသွားခဲ့သော ဒေတာများအတွက် `FileTransfer` record များကို
   စာရင်းပြုစုပြီး ဖိုင်အမည်များကို `$MFT`၊ USN Journal နှင့် Defender သို့ pivot လုပ်ပါ။
4. `CommandLine` record များတွင် `--install`၊ `--set-password` သို့မဟုတ် `--start-with-win` ကို စစ်ဆေးပါ-
   ၎င်းတို့သည် unattended installation ကို ညွှန်ပြသည်။ ဘာကို run ခဲ့ပြီး ၎င်းက ဘာပြန်ပေးခဲ့သည်ကို သိရန် Atera ၏
   `Command` နှင့် `CommandOutput` record များကို ဖတ်ပါ။
5. ScreenConnect ၏ relay host များနှင့် လိပ်စာများကို indicator များအဖြစ် ယူပါ- အခြား ကွန်ပျူတာများပေါ်ရှိ တူညီသော
   instance သည် တူညီသော operator ကို ညွှန်ပြသည်။
6. tool ၏ ပထမဆုံး run ကို service ဖန်တီးမှုနှင့် logon event များ၊ Prefetch နှင့် Amcache တို့ဖြင့်လည်းကောင်း၊
   လိပ်စာများကို firewall သို့မဟုတ် proxy log များဖြင့်လည်းကောင်း တိုက်ဆိုင်စစ်ဆေးပါ။

## စမ်းသပ်ထားသော ဗားရှင်းများ { #tested-versions }

စမ်းသပ်မှုများသည် အခြား tool များက သီးခြားလွတ်လပ်စွာ ဖတ်ရှုထားသော ရလဒ်များပါသည့် အများသုံး ဖိုင်များကို အသုံးပြုသည်-

- DLEAPP ၏ lab ဒေတာမှ Windows 11 ပေါ်ရှိ AnyDesk 9.8.3 နှင့် Ubuntu ပေါ်ရှိ AnyDesk 8.1.0၊ DLEAPP ၏
  မျှော်လင့်ထားသော ရလဒ်များနှင့် တိုက်စစ်ထားသည်။
- plaso ၏ စမ်းသပ်ဖိုင်များမှ Windows 10 ပေါ်ရှိ TeamViewer 15.50.5၊ plaso ၏ TeamViewer parser များနှင့်
  တိုက်စစ်ထားသည်။ UTC ဖြင့် ကြည့်လျှင် log ရှိ session သည် အဝင် ချိတ်ဆက်မှု၏ စတင်ချိန်နှင့် ပြီးဆုံးချိန် ဖြစ်သည်။
- Synacktiv ၏ lab မှ ရရှိသော DFIRArtifactMuseum ရှိ AnyDesk 7.0 နှင့် Splashtop 3.52 log များ၏ ကောက်နုတ်ချက်များ။
- RustDesk ၏ ပုံစံဖြင့် စမ်းသပ်မှုများအတွက် ရေးထားသော RustDesk log တစ်ခု။
- Synacktiv (ပြင်သစ် ကွန်ပျူတာ) နှင့် JPCERT/CC နှင့် Trend Micro (ဂျပန် ကွန်ပျူတာ) တို့ ထုတ်ပြန်ခဲ့သော စာကြောင်းများမှ
  စမ်းသပ်မှုများအတွက် ရေးထားသော Atera command log များ၊ ရက်ကို ရှေ့ထား၍ နှင့် နှစ်ကို ရှေ့ထား၍ ဖတ်သည်။
- စမ်းသပ်မှုများအတွက် ရေးထားသော ScreenConnect `user.config` တစ်ခု- နှိုင်းယှဉ်ရန် အများသုံး ဖိုင် မတွေ့ရပါ။
- ဗလာ ဖိုင်များ၊ အခြား အကြောင်းအရာပါသော ဖိုင်များ၊ မှန်ကန်သော UTF-8 သို့မဟုတ် UTF-16 မဟုတ်သော စာသားနှင့်
  မရှိသော ရက်စွဲများ။

Splashtop ၏ ပိုသစ်သော log layout နှင့် TeamViewer 10 ကို အများသုံး write-up များမှ စာကြောင်းများဖြင့်
စစ်ဆေးထားသည်။ ScreenConnect ၏ server database (`Session.db`) ကို မဖတ်နိုင်သေးပါ- ၎င်းက ၎င်း၏ အချိန်များကို
မည်သို့ သိမ်းဆည်းသည်ကို ပြသော အများသုံး နမူနာ မရှိပါ။

## နောက်ထပ် အသေးစိတ်များ { #further-details }

- [အဝေးမှ ဝင်ရောက်မှု (အသုံးပြုသူဘက်)](remote-access.md)- အသုံးပြုသူက ဤကွန်ပျူတာမှ ပြုလုပ်ခဲ့သော ချိတ်ဆက်မှုများ
- [Synacktiv: Legitimate RATs: a comprehensive forensic analysis of the usual suspects](https://www.synacktiv.com/en/publications/legitimate-rats-a-comprehensive-forensic-analysis-of-the-usual-suspects)
- [AnyDesk: What are trace files?](https://support.anydesk.com/docs/what-are-trace-files)
- [TeamViewer: Find your log files](https://www.teamviewer.com/en/global/support/knowledge-base/teamviewer-classic/contact-support/find-your-log-files/)
- [DLEAPP AnyDesk artifacts](https://github.com/abrignoni/DLEAPP/blob/main/scripts/artifacts/anyDesk.py)
- [plaso TeamViewer parsers](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/teamviewer.py)
- [RustDesk](https://github.com/rustdesk/rustdesk)
- [JPCERT/CC and Trend Micro: Analysis on legit tools abused in human operated ransomware (JSAC 2023)](https://jsac.jpcert.or.jp/archive/2023/pdf/JSAC2023_1_1_yamashige-nakatani-tanaka_en.pdf)
