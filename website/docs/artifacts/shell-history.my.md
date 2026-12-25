# Unix shell နှင့် REPL မှတ်တမ်း { #unix-shell-and-repl-history }

## History ဖိုင်များတွင် မှတ်တမ်းတင်သည့်အရာ { #what-the-histories-record }

Unix shell များနှင့် Python၊ Node.js prompt များ (REPL များ) သည် ၎င်းတို့တွင် ရိုက်ထည့်ခဲ့သော command များကို
အသုံးပြုသူ၏ home ဖိုင်တွဲထဲရှိ ဖိုင်တစ်ခုတွင် သိမ်းသည်။ Windows တွင် ဤဖိုင်များသည် Git Bash၊ Windows ပေါ်တွင်
run သော Python နှင့် Node.js နှင့် WSL distribution များ၏ Linux file system များမှ လာသည်-

| ဖိုင် | ရေးသော program | အချိန်များ |
|---|---|---|
| `.bash_history` | bash (Git Bash၊ WSL၊ Cygwin နှင့် MSYS2) | `HISTTIMEFORMAT` ကို သတ်မှတ်ထားမှသာ- command တစ်ခုစီ၏ ရှေ့တွင် `#<seconds>` စာကြောင်းတစ်ကြောင်း |
| `.sh_history` | ksh93 (binary ဖိုင်) သို့မဟုတ် POSIX mode ရှိ bash (text) | မရှိ |
| `.zsh_history`, `.zhistory` | zsh | `EXTENDED_HISTORY` ပါမှသာ- command တစ်ခုစီ၏ စတင်ချိန်နှင့် ၎င်း run ခဲ့သည့် ကြာချိန် |
| `.local\share\fish\fish_history` | fish | command တစ်ခုစီ၏ နောက်ဆုံး run ချိန် (`when`)၊ fish 4.8 နှင့် နောက်ပိုင်းတွင် command ကို တစ်ကြိမ်ထက်ပို၍ run ခဲ့လျှင် ၎င်း၏ ပထမ run ချိန် (`added_when`) |
| `.python_history` | Python ၏ prompt- GNU readline၊ libedit (macOS တွင်ကဲ့သို့) သို့မဟုတ် Python 3.13 နှင့် နောက်ပိုင်း၏ REPL အသစ် (Windows တွင်လည်း) | မရှိ |
| `.node_repl_history` | Node.js prompt (script မပါသော `node`) | မရှိ |

<span class="evidence-strength">အကောင်းဆုံး ကောက်ချက်:</span> တစ်စုံတစ်ယောက်သည် အသုံးပြုသူ၏ account (သို့မဟုတ် WSL
အသုံးပြုသူ၏ account) တွင် ထို program ၏ prompt ၌ ထို command ကို ရိုက်ထည့်ခဲ့သည်။ အချိန်ပါလျှင် shell က ၎င်းကို
မှတ်တမ်းတင်ခဲ့သည့် အချိန်တွင် ရိုက်ထည့်ခဲ့သည်။ history entry တစ်ခုသည် command အောင်မြင်ခဲ့ကြောင်း သို့မဟုတ် ၎င်း
ဘာလုပ်ခဲ့သည်ကို မပြပါ။

## တည်နေရာများနှင့် စုဆောင်းခြင်း { #locations-and-collection }

```text
C:\Users\<user>\.bash_history                      Git Bash; also .python_history, .node_repl_history and the others
C:\Users\<user>\.local\share\fish\fish_history
C:\Users\<user>\AppData\Local\Packages\<distribution package>\LocalState\rootfs\home\<user>\.bash_history
C:\Users\<user>\AppData\Local\Packages\<distribution package>\LocalState\rootfs\root\.bash_history
C:\Users\<user>\AppData\Local\lxss\home\<user>\.bash_history       the first WSL release
C:\Users\<user>\AppData\Local\lxss\root\.bash_history
C:\Users\<user>\AppData\Local\wsl\<distribution>\rootfs\home\<user>\.bash_history
C:\WSL\<distribution>\rootfs\home\<user>\.bash_history              a distribution imported to a folder
```

တူညီသော အမည်များကို ဤ home ဖိုင်တွဲ တစ်ခုစီတွင်လည်းကောင်း၊ service နှင့် system profile များ
(`C:\Windows\ServiceProfiles\<account>`၊ `C:\Windows\System32\config\systemprofile`) တွင်လည်းကောင်း ဖတ်သည်။
WSL 1 သည် distribution တစ်ခုစီ၏ ဖိုင်များကို `rootfs` ဖိုင်တွဲတစ်ခုတွင် ထားသည်။ WSL 2 သည် ၎င်းတို့ကို `ext4.vhdx`
disk တစ်ခုတွင် ထားပြီး Juntei သည် ထို disk ကို မဖတ်ပါ- history များကို ၎င်းထဲမှ ကူးထုတ်ပြီး (ဥပမာ Linux တွင်
mount လုပ်၍) `-d` သို့မဟုတ် `-f` ဖြင့် ခွဲခြမ်းစိတ်ဖြာပါ။

Directory input နှင့် `auto-parse` သည် profile သို့မဟုတ် WSL home ဖိုင်တွဲထဲရှိ ဤအမည်များကိုသာ စာလုံးအကြီးအသေး
မခွဲခြားဘဲ ဖတ်သည်- ဥပမာ `Documents` ထဲရှိ `.bash_history` ကို မဖတ်ပါ။ `HISTFILE`၊ `PYTHON_HISTORY`၊
`NODE_REPL_HISTORY` နှင့် `fish_history` variable တို့သည် history ကို အခြားအမည်ဖြင့် သို့မဟုတ် အခြားနေရာတွင်
သိမ်းစေနိုင်ပြီး Cygwin နှင့် MSYS2 တွင် ၎င်းတို့ကိုယ်ပိုင် home ဖိုင်တွဲများ ရှိသည် (`C:\cygwin64\home\<user>`၊
`C:\msys64\home\<user>`)- ထိုဖိုင်များကို `-f` ဖြင့် ခွဲခြမ်းစိတ်ဖြာပါ။ ဤ option သည် မည်သည့်ဖိုင်ကိုမဆို ဖတ်ပြီး
အမည်က မဖော်ပြလျှင် format ကို ဖိုင်၏ အကြောင်းအရာမှ သိရှိသည်။ Kumade သည် user profile များနှင့် WSL distribution
များရှိ history များကို စုဆောင်းသည်။

## စိစစ်သူများ သတိပြုရန် { #analyst-cautions }

- **entry အများစုတွင် အချိန် မပါပါ။** bash သည် ဖိုင်ကို သိမ်းခဲ့သော shell တွင် `HISTTIMEFORMAT` ကို သတ်မှတ်ထားမှသာ
  အချိန်တံဆိပ်များကို ရေးသည် (distribution အများစုက ၎င်းကို မသတ်မှတ်ပါ)။ zsh သည် `EXTENDED_HISTORY` ပါမှသာ
  ရေးပြီး Python၊ Node.js နှင့် ksh93 တို့သည် ဘယ်တော့မှ မရေးပါ။ အချိန်မပါသော entry များသည် ၎င်းတို့ကို သိမ်းခဲ့သည့်
  အစီအစဉ်အတိုင်း ရှိသည်။ ၎င်းတို့ကို အချိန်လိုင်းပေါ်တွင် နေရာချရန် ဖိုင်၏ ပြင်ဆင်ချိန်နှင့် အခြား artifact များကို
  အသုံးပြုပါ။
- **အချိန်ဆိုသည်မှာ shell က command ကို မှတ်တမ်းတင်ခဲ့သည့် အချိန် ဖြစ်သည်။** bash နှင့် fish သည် command ကို
  ရိုက်ထည့်လိုက်သည့် အချိန်ကို ၎င်း မ run မီ မှတ်သားပြီး zsh သည် ၎င်း၏ စတင်ချိန်ကို run ခဲ့သည့် ကြာချိန်နှင့်အတူ
  မှတ်သားသည်။ အကြိမ်ကြိမ် run ခဲ့သော fish item တစ်ခုသည် fish က ဖိုင်ကို ပြန်ရေးပြီးနောက် ၎င်း၏ နောက်ဆုံး run ချိန်ကို
  `when` တွင် ထိန်းထားသည်။ fish သည် command 25 ခုခန့်တိုင်း ဖိုင်ကို ပြန်ရေးသည်။ fish 4.8 နှင့် နောက်ပိုင်းသည် ပထမ
  run ချိန်ကိုလည်း item ၏ `added_when` တွင် ထိန်းထားသည်။
- **History များကို shell မှ ထွက်သည့်အခါ သိမ်းသည်။** bash၊ Python၊ Node.js နှင့် zsh (`INC_APPEND_HISTORY`
  သို့မဟုတ် `SHARE_HISTORY` ကို မသတ်မှတ်ထားလျှင်) တို့သည် session ပြီးဆုံးသည့်အခါ ၎င်းတို့၏ history ကို ရေးပြီး fish
  သည် command တစ်ခုစီ၏ နောက်တွင် ရေးသည်။ ပိတ်လိုက်သော window သို့မဟုတ် kill လုပ်ခံရသော process ကြောင့် session
  တစ်ခု ပျောက်သွားနိုင်ပြီး စုဆောင်းချိန်တွင် run နေဆဲ session ၏ command များသည် ဖိုင်ထဲတွင် မရှိပါ။
- **command တိုင်းကို မသိမ်းပါ။** အသုံးပြုသူများသည် history ကို ပိတ်နိုင် သို့မဟုတ် ရှင်းလင်းနိုင်သည်
  (`unset HISTFILE`၊ `history -c`၊ `HISTFILE=/dev/null`၊ `fish --private`)။ space ဖြင့် စသော command များ
  (bash ၏ `HISTCONTROL`၊ zsh ၏ `HIST_IGNORE_SPACE`၊ fish တွင် default အားဖြင့်) သို့မဟုတ် ထပ်နေသော command များကို
  ချန်လှပ်နိုင်ပြီး ဖိုင်ကို ပြင်ဆင် သို့မဟုတ် ဖျက်နိုင်သည်။ shell များသည် နောက်ဆုံး entry များကိုသာ ထိန်းထားသည်
  (bash သည် default အားဖြင့် 500၊ Node.js သည် 1,000)။ command တစ်ခု မရှိခြင်းက ဘာကိုမျှ မသက်သေပြပါ။
- **bash ၏ စာကြောင်းများစွာပါသော command များ။** အချိန်တံဆိပ်များ ပါလျှင် အချိန်တံဆိပ် စာကြောင်းတစ်ကြောင်း၏
  နောက်မှ နောက်အချိန်တံဆိပ်အထိ စာကြောင်းများသည် entry တစ်ခု ဖြစ်သည်။ `HISTTIMEFORMAT` သတ်မှတ်ထားသည့်အခါ bash
  က ၎င်းတို့ကို ထိုသို့ ဖတ်သည်။ `HISTTIMEFORMAT` မပါသော shell တစ်ခုက ထိုကဲ့သို့ ဖိုင်တွင် နောက်မှ ဆက်ထည့်ခဲ့သော
  command များသည် ထိုနည်းတူ မြင်ရပြီး ၎င်းတို့ရှေ့ရှိ entry ၏ အစိတ်အပိုင်း ဖြစ်သွားသည်- ရှည်လျားသော entry များကို
  စာကြောင်းတစ်ကြောင်းချင်း ဖတ်ပါ။ အချိန်တံဆိပ်များ မပါလျှင် bash သည် စာကြောင်းများစွာပါသော command ကို
  စာကြောင်းတစ်ကြောင်းတည်းတွင် (`cmdhist`) သိမ်းသည်၊ သို့မဟုတ် `lithist` ပါလျှင် သီးခြား command များနှင့်
  ခွဲခြား၍ မရနိုင်သော စာကြောင်းများစွာတွင် သိမ်းသည်။
- **Node.js သည် စာသားဟောင်းကို ချန်ထားခဲ့သည်။** Node.js သည် ၎င်း၏ history ကို ဖိုင်၏ အစပိုင်းပေါ်တွင် ထပ်ရေးပြီး
  ဖိုင်ကို မတိုစေပါ။ ထို့ကြောင့် history တိုသွားသည့်အခါ ပိုရှည်သော စာကြောင်းဟောင်းတစ်ကြောင်း၏ အဆုံးပိုင်းသည်
  စာကြောင်းအသစ်များ၏ နောက်တွင် ကျန်နေသည်- နောက်ဆုံးစာကြောင်းသည် command နှစ်ခု ရောနှောနေခြင်း ဖြစ်နိုင်သည်
  (Juntei ၏ စမ်းသပ်မှုများတွင် ထိုကဲ့သို့ တစ်ခု ပါဝင်သည်)။
- **ksh93 သည် `r` သို့မဟုတ် `hist -s` ဖြင့် run သော command ကို နှစ်ကြိမ် ရေးသည်။** ၎င်းသည် ရိုက်ထည့်ခဲ့သည့်အရာ
  (`r print`) ကို ရေးပြီး ပယ်ဖျက်ထားကြောင်း အမှတ်အသားပြုကာ run ခဲ့သော command ကို ရေးသည်။ Juntei သည် ပယ်ဖျက်ထားသော
  command ကို `EntryNumber` မပါသော row အဖြစ် ထိန်းထားသည်။
- **အသုံးပြုသူသည် ဖိုင်တွဲအမည် ဖြစ်သည်။** `User` သည် Windows profile ဖိုင်တွဲ (`Users\<name>`) သို့မဟုတ် Linux
  home ဖိုင်တွဲ (`home\<name>` သို့မဟုတ် `root`) ဖြစ်ပြီး WSL တွင် ၎င်းသည် Windows account မဟုတ်ဘဲ Linux account
  ဖြစ်သည်။ profile ဖိုင်တွဲ အမည်သည် account အမည်နှင့် ကွဲပြားနိုင်သည်။

## Juntei ဖြင့် ခွဲခြမ်းစိတ်ဖြာခြင်း { #parse-with-juntei }

```text
Usage: juntei parse-file shell-history <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find history files in profiles and WSL home folders
  -f, --file <FILE>      Parse one history file, with any name

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file shell-history -d evidence/ -o shell-history.csv
juntei parse-file shell-history -d evidence/ -t jsonl | jq -r 'select(.Time != null) | [.Time, .User, .Command] | @tsv'
juntei parse-file shell-history -f copied/.zsh_history -o zsh-history.csv
```

မူလဖိုင်ပုံစံမှာ CSV ဖြစ်သည်။ `-t csv`၊ `-t json` သို့မဟုတ် `-t jsonl` ပါပြီး `-o` မပါလျှင် record များကို stdout သို့
ရေးသည်။ ရွေးချယ်စရာနှစ်ခုလုံး မပါလျှင် အနှစ်ချုပ်သာ ပြသည်- shell တစ်ခုစီ၏ ဖိုင်များနှင့် entry များ၊ အချိန်ပါသော
entry အရေအတွက်၊ အစောဆုံးနှင့် နောက်ဆုံး အချိန်များနှင့် အသုံးပြုသူများ။ ရှိပြီးသား output ကို ထပ်ရေးရန် `-C` ထည့်ပါ။
`-C` ပါသော်လည်း output ကို input ဖိုင်တစ်ခုခုပေါ်သို့ ဘယ်တော့မှ ထပ်မရေးပါ။

Juntei သည် history entry တစ်ခုစီအတွက် record တစ်ခုကို ဖိုင်ထဲရှိ အစီအစဉ်အတိုင်း ရေးပြီး format တစ်ခုစီကို ၎င်းကို
ရေးသော program က ပြန်ဖတ်သည့်နည်းအတိုင်း ဖတ်သည်-

- **bash**- စာကြောင်းတစ်ကြောင်းလျှင် command တစ်ခု။ `#` နှင့် ဂဏန်းတစ်လုံးဖြင့် စသော စာကြောင်းသည် အချိန်တံဆိပ်
  ဖြစ်ပြီး (bash 5.3 ၏ `HIST_TIMESTAMP_START`) ၎င်း၏ နောက်ရှိ စာကြောင်းများသည် command တစ်ခု ဖြစ်သည်။ 0 ဖြစ်သော၊
  အလွန်ကြီးသော၊ 2004 မတိုင်မီ (bash က ၎င်းတို့ကို စတင်ရေးခဲ့သည့်နှစ်) ဖြစ်သော သို့မဟုတ် `#` နောက်တွင် ဂဏန်းမဟုတ်သော
  စာလုံးများ ပါသော အချိန်တံဆိပ်သည် command တစ်ခု၏ စာကြောင်း ဖြစ်နိုင်သောကြောင့် အချိန် မပေးဘဲ `Problems` က ထိုသို့ ဖော်ပြသည်။
  နောက်တွင် command မပါသော အချိန်တံဆိပ်သည် command မပါသော row တစ်ခု ဖြစ်သည်။ line feed ရှေ့ရှိ CR ကို ဖယ်ရှားသည်။
  bash သည် line feed မပါသော နောက်ဆုံးစာကြောင်းကို မဖတ်ပါ- Juntei သည် ၎င်းကို ပြပြီး ထိုအကြောင်းကို မှတ်သားသည်။
- **zsh**- `\` ဖြင့် ဆုံးသော စာကြောင်းသည် နောက်စာကြောင်းသို့ ဆက်သွားသည်။ `: <start>:<elapsed>;<command>` သည်
  စတင်ချိန်နှင့် ကြာချိန်ကို ပေးသည် (ဗားရှင်းဟောင်းများ ရေးခဲ့သော ပြီးဆုံးချိန်ကလည်း ကြာချိန်ကို ပေးသည်)။ zsh ၏
  metafied byte များကို decode လုပ်ပြီး အစရှိ `\:` သည် `:` ဖြစ်သည်။ `:` ဖြင့် စသော်လည်း ဤပုံစံ မဟုတ်သော စာကြောင်းကို
  တစ်ကြောင်းလုံး ပြသည် (zsh က ၎င်းမှ ဗလာ command တစ်ခုကို ဖတ်သည်)။
- **fish**- `- cmd:` item တစ်ခုစီကို ၎င်း၏ `when`၊ `added_when` နှင့် `paths` စာကြောင်းများနှင့်အတူ ဖတ်သည်။
  `\\` နှင့် `\n` တို့သာ escape များ ဖြစ်သည်။ fish က လျစ်လျူရှုသော စာကြောင်းများကို အကြောင်းရင်းနှင့်အတူ
  `EntryNumber` မပါသော row များအဖြစ် ထိန်းထားသည်။
- **Python**- စာကြောင်းတစ်ကြောင်းလျှင် command တစ်ခု။ REPL အသစ်သည် စာကြောင်းများစွာပါသော command ၏
  နောက်ဆုံးစာကြောင်းမှလွဲ၍ စာကြောင်းတိုင်းကို CR ဖြင့် အဆုံးသတ်သည်- ထိုစာကြောင်းများသည် command တစ်ခု ဖြစ်သည်။
  `_HiStOrY_V2_` ဖြင့် စသော ဖိုင်သည် libedit ၏ ဖိုင် ဖြစ်ပြီး ၎င်း၏ escape များ (`\040`၊ `\M-`၊ `\^`) ကို decode
  လုပ်သည်။
- **Node.js**- စာကြောင်းတစ်ကြောင်းလျှင် command တစ်ခု၊ အသစ်ဆုံးက အရင်- ပထမစာကြောင်းတွင် အမြင့်ဆုံး
  `EntryNumber` ရှိသည်။ Node.js 24 နှင့် နောက်ပိုင်းသည် စာကြောင်းများစွာပါသော command ကို စာကြောင်းတစ်ကြောင်းတည်းတွင်
  ထားပြီး ၎င်း၏ စာကြောင်းများကို ပြောင်းပြန်အစီအစဉ်ဖြင့် ၎င်းတို့ကြားတွင် CR ထည့်၍ ထားသည်- Juntei က ၎င်းတို့ကို
  ရိုက်ထည့်ခဲ့သည့် အစီအစဉ်အတိုင်း ပြသည်။
- **ksh93**- byte 0x81 ဖြင့် စသော `.sh_history` သည် ksh93 ၏ binary history ဖြစ်သည်- command များသည် NUL ဖြင့်
  ဆုံးပြီး command-number နှင့် cancel အမှတ်အသားများကြားတွင် ရှိသည်။ ထို byte မပါသော `.sh_history` ကို bash ၏
  history အဖြစ် ဖတ်သည်။

`-f` ဖြင့် ဖတ်သောအခါ အမည်သည် ဤအမည်များထဲမှ တစ်ခု မဟုတ်သော ဖိုင်ကို ၎င်း၏ အကြောင်းအရာဖြင့် ဖတ်သည်- zsh ၏
extended စာကြောင်းများ၊ bash ၏ အချိန်တံဆိပ်များ၊ fish ၏ item များ၊ libedit ၏ ပထမစာကြောင်း သို့မဟုတ် ksh93 ၏ ပထမ
byte။ အခြားစာသားကို စာကြောင်းတစ်ကြောင်းလျှင် command တစ်ခုအဖြစ် ဖတ်ပြီး format ကို မသိရှိနိုင်ကြောင်း `Problems`
က ဖော်ပြသည်။

ပျက်စီးမှုက run ကို မရပ်တန့်စေပါ။ မမှန်ကန်သော UTF-8 သည် U+FFFD ဖြစ်သွားသည်၊ 1 MiB ထက်ရှည်သော command ကို
ဖြတ်တောက်သည်၊ 256 MiB ထက်ကြီးသော ဖိုင်ကို ထိုအရွယ်အစားအထိ ဖတ်သည်၊ တစ်ခုစီအတွက် `Problems` တွင် မှတ်ချက်တစ်ခု
ပါသည်။ entry မပါသော ဖိုင် (ဗလာ သို့မဟုတ် header သာ ပါသော) ကို ဖော်ပြပြီး ကျော်သွားသည်။

## ထုတ်ယူမှု field များ { #output-fields }

| Field | အဓိပ္ပာယ်ဖော်ပုံ |
|---|---|
| `Time` | shell က command ကို မှတ်တမ်းတင်ခဲ့သည့် အချိန် (UTC)- bash ၏ အချိန်တံဆိပ်၊ zsh ၏ စတင်ချိန် သို့မဟုတ် fish ၏ `when` (၎င်း၏ နောက်ဆုံး run)။ ဖိုင်တွင် entry အတွက် အချိန် မပါလျှင် ဗလာ။ |
| `DurationSeconds` | command run ခဲ့သည့် ကြာချိန်၊ zsh ၏ extended history မှ။ |
| `FirstRunTime` | fish ၏ `added_when`- command ကို ပထမဆုံး run ခဲ့သည့် အချိန်၊ fish က ထပ်ခါထပ်ခါ run မှုများကို item တစ်ခုတည်းအဖြစ် ပေါင်းသည့်အခါ ထိန်းထားသည် (UTC)။ |
| `Shell` | `bash`၊ `sh` (bash ၏ text `.sh_history`)၊ `ksh`၊ `zsh`၊ `fish`၊ `python` သို့မဟုတ် `node`။ `-f` ဖြင့် ဖတ်သော ဖိုင်တွင် သိရှိနိုင်သော format မရှိလျှင် ဗလာ။ |
| `Command` | program က ပြန်ဖတ်သည့်အတိုင်း command၊ စာကြောင်းများစွာပါသော command ၏ line feed များနှင့်အတူ။ command မပါသော အချိန်တံဆိပ်အတွက် ဗလာ။ |
| `EntryNumber` | program ရေတွက်သည့်အတိုင်း entry ၏ နံပါတ်၊ အဟောင်းဆုံးအတွက် 1 မှ စသည်။ program မရေတွက်သော row များအတွက် ဗလာ- command မပါသော bash အချိန်တံဆိပ်၊ fish လျစ်လျူရှုသော စာကြောင်းများ၊ ပယ်ဖျက်ထားသော သို့မဟုတ် တစ်ဝက်တွင် ပြတ်နေသော ksh93 command။ |
| `LineNumber` | ဖိုင်ထဲရှိ entry ၏ ပထမစာကြောင်း။ ksh93 ၏ binary ဖိုင်အတွက် ဗလာ။ |
| `Offset` | entry ၏ ပထမစာကြောင်း သို့မဟုတ် ksh93 command ၏ byte offset။ |
| `User` | profile ဖိုင်တွဲ (`Users\<name>`၊ system profile အတွက် `SYSTEM`) သို့မဟုတ် WSL home ဖိုင်တွဲ (`home\<name>`၊ `root`) မှ ရယူထားသော အသုံးပြုသူ။ |
| `UserSource` | `ProfilePath` (Windows profile ဖိုင်တွဲ) သို့မဟုတ် `HomePath` (WSL distribution ထဲရှိ Linux home ဖိုင်တွဲ)။ |
| `Profile` | ဖိုင် သို့မဟုတ် WSL distribution ရှိရာ Windows profile ဖိုင်တွဲ။ |
| `Distribution` | WSL distribution- package အမည် (`CanonicalGroupLimited.Ubuntu_79rhkp1fndgsc`)၊ `AppData\Local\wsl` သို့မဟုတ် အခြား `WSL` ဖိုင်တွဲအောက်ရှိ ဖိုင်တွဲ၊ သို့မဟုတ် ပထမဆုံး WSL release အတွက် `lxss`။ |
| `Paths` | fish က command နှင့်အတူ သိမ်းခဲ့သော path များ။ CSV တွင် `; ` ဖြင့် ခွဲထားသည်။ |
| `SourceFile` | ဖတ်ခဲ့သော ဖိုင်၊ input directory မှ စတင်သော relative path သို့မဟုတ် `-f` ဖြင့် ၎င်း၏ အမည်။ |
| `Problems` | program ရေးသည့်ပုံစံနှင့် မကိုက်ညီသည့် မည်သည့်အရာမဆို- ထူးဆန်းသော အချိန်တံဆိပ်၊ program လျစ်လျူရှုသော စာကြောင်း၊ ပယ်ဖျက်ထားသော သို့မဟုတ် ပြတ်နေသော command၊ ဖိုင်အဆုံးတွင် line feed မပါသော စာကြောင်း၊ မမှန်ကန်သော စာသား၊ အကြောင်းအရာမှ သိရှိခဲ့သော format။ မဖျောက်ပါနှင့်။ |

JSON နှင့် JSONL သည် တူညီသော field များကို ထိန်းထားသည်- `DurationSeconds`၊ `EntryNumber`၊ `LineNumber` နှင့်
`Offset` သည် နံပါတ်များ၊ `Paths` နှင့် `Problems` သည် စာရင်းများ ဖြစ်ပြီး ဗလာ value များသည် `null` ဖြစ်သည်။

## Timeline အပြုအမူ { #timeline-behavior }

`auto-parse` သည် record များကို `ShellHistory/ShellHistory.csv` (သို့မဟုတ် `.json`/`.jsonl`) အဖြစ် သိမ်းဆည်းပြီး
ပေါင်းစပ်ထားသော `-j` timeline ထဲသို့ ထည့်သည်။ `-Z` သည် အချိန်များကို ၎င်း၏ offset ဖြင့် ပြသည်။ `super-timeline`
သည် အချိန်ပါသော entry တစ်ခုစီမှ command ကို path အဖြစ်ထား၍ `<shell> command (history)` (ဥပမာ
`bash command (history)`) event တစ်ခုကို ဖန်တီးပြီး `FirstRunTime` တစ်ခုစီမှ `<shell> command first run (history)`
event ကို ဖန်တီးသည်။ command မပါသော bash အချိန်တံဆိပ်သည် `Shell history time stamp without a command` event
ဖြစ်သည်။ အချိန်မပါသော entry များသည် event မဖန်တီးပါ။

## စုံစမ်းစစ်ဆေးမှု ဗျူဟာ { #investigation-strategy }

1. profile တိုင်း၊ service နှင့် system profile များနှင့် WSL distribution တိုင်းမှ history များကို စုဆောင်းပြီး
   WSL 2 disk များထဲမှ ၎င်းတို့ကို ကူးထုတ်ပါ။
2. download များ (`curl`၊ `wget`)၊ remote access (`ssh`၊ `scp`)၊ archive များ၊ credential ဖိုင်များ၊ history
   setting များ ပြောင်းလဲမှုနှင့် ဖျက်ထားသော ဖိုင်များကို ရှာပါ။
3. အချိန်မပါသော command များကို အချိန်ပါသော command များ၊ ဖိုင်၏ ပြင်ဆင်ချိန်နှင့် အခြား artifact များကြားတွင်
   နေရာချပါ။
4. Windows ပေါ်တွင် run ခဲ့သော program များအတွက် [PowerShell မှတ်တမ်း](powershell-history.md)၊ process ဖန်တီးမှု
   event များ၊ [Prefetch](prefetch.md) နှင့် [Amcache](amcache.md) တို့ဖြင့်လည်းကောင်း၊ command များ ဖန်တီးခဲ့သော
   ဖိုင်များဖြင့်လည်းကောင်း တိုက်ဆိုင်စစ်ဆေးပါ။

## စမ်းသပ်ထားသော ဗားရှင်းများ { #tested-versions }

စမ်းသပ်မှုများသည် အများသုံး ဖိုင်များနှင့် ၎င်းတို့အတွက် ရေးထားသော ဖိုင်များကို အသုံးပြုသည်-

- plaso ၏ bash၊ zsh နှင့် fish နမူနာများ၊ plaso ကိုယ်တိုင်၏ မျှော်လင့်ထားသော value များနှင့် တိုက်စစ်ထားသည်။
- Linux ပေါ်တွင် GNU bash 5.3 (အချိန်တံဆိပ် ပါသည်နှင့် မပါသည်၊ POSIX mode)၊ zsh 5.9 (`EXTENDED_HISTORY` ပါသည်နှင့်
  မပါသည်)၊ fish 4.9၊ ksh 93u+m 1.0.10၊ Python 3.14 (REPL အသစ်နှင့် GNU readline)၊ libedit 3.1 နှင့် Node.js 22 နှင့်
  24 တို့ ရေးခဲ့သော history များ။ တစ်ခုစီကို ရေးခဲ့သော program ကိုယ်တိုင် ပြန်ဖတ်ပြီး Juntei နှင့် တူညီသော command
  များနှင့် အချိန်များကို ရရှိသည်။
- စမ်းသပ်မှုများအတွက် ရေးထားသော ဖိုင်များ- format တစ်ခုစီရှိ ပျက်စီးနေသော ဖိုင်များနှင့် ပုံမှန်မဟုတ်သော ဖိုင်များ။

## နောက်ထပ် အသေးစိတ်များ { #further-details }

- [PowerShell မှတ်တမ်း](powershell-history.md)- PowerShell ၏ PSReadLine မှတ်တမ်း
- [GNU Bash manual: Bash History Facilities](https://www.gnu.org/software/bash/manual/html_node/Bash-History-Facilities.html)
- [zsh manual: History options](https://zsh.sourceforge.io/Doc/Release/Options.html#History)
- [fish documentation: history](https://fishshell.com/docs/current/cmds/history.html)
- [Python documentation: interactive interpreter ၏ history](https://docs.python.org/3/library/site.html#rlcompleter-config)
- [Node.js documentation: REPL persistent history](https://nodejs.org/api/repl.html#persistent-history)
- [Microsoft: WSL file system](https://learn.microsoft.com/en-us/windows/wsl/filesystems)
- [plaso bash history parser](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/bash_history.py)
