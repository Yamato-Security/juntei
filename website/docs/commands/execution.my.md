# ဖိုင် ညွှန်ကြားချက်များ { #file-commands }

`parse-file` သည် အထောက်အထားအမျိုးအစား သီးသန့်ဖိုင်များကို ကိုင်တွယ်သည်- Prefetch၊ ဖြတ်လမ်းများ၊ Jump Lists၊ .NET Framework ၏ အသုံးပြုမှု log များ၊ CryptoAPI ၏ URL
cache၊ Defender detection history၊ log များနှင့် quarantine၊ Windows Firewall log များ၊ Windows 11 Notepad သိမ်းထားသော tab များ၊ PowerShell မှတ်တမ်းနှင့် transcript ဖိုင်များ၊ Outlook ၏ PST၊ OST၊ MSG နှင့် OFT ဖိုင်များ၊ Recycle Bin ၏ index ဖိုင်များ၊ Task Scheduler ၏ task ဖိုင်များ၊ AnyDesk၊ TeamViewer၊ Splashtop၊ RustDesk၊ Atera နှင့် ScreenConnect ၏ log များ၊ IIS၊ Apache၊ Nginx နှင့် Tomcat ၏ access log များ၊ Unix shell များ၊ Python နှင့် Node.js prompt များ၏ မှတ်တမ်းများနှင့် Explorer ၏ thumbnail cache များ။ Automatic Jump Lists သည် compound-file container ကို
အသုံးပြုပြီး custom Jump Lists သည် မတူညီသော binary layout ကို အသုံးပြုသည်။ နှစ်မျိုးစလုံးသည် တူညီသော အထောက်အထား
ညွှန်ကြားချက်တစ်ခုတည်းတွင် ပါဝင်သည်။

Windows 11 22H2+ · [ပရိုဂရမ် ကိုက်ညီမှု အကူ မှတ်တမ်းများ](../artifacts/pca.md) · `PcaAppLaunchDic.txt` · `PcaGeneralDb*.txt`

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file <COMMAND> [OPTIONS]

Commands:
  clr-usage-logs         Parse the .NET Framework's assembly usage logs (CLR_v4.0\UsageLogs\<program>.log)
  cryptnet-url-cache     Parse CryptoAPI's URL cache (certutil -urlcache downloads, CRLs and OCSP responses)
  defender-history       Parse Defender detection history
  defender-logs          Parse Defender MPLog and MPDetection logs
  defender-quarantine    Parse Defender quarantine
  firewall               Parse Windows Firewall logs (pfirewall.log and pfirewall.log.old)
  group-policy           Read cached, local and SYSVOL Group Policy files
  help                   Print this message or the help of the given subcommand(s)
  iis                    Parse IIS W3C and HTTPERR logs and optionally evaluate Sigma rules
  jump-lists             Parse Jump Lists
  lnk                    Parse shortcuts
  notepad-tabs           Parse Windows 11 Notepad's saved tabs and windows (TabState and WindowState)
  outlook                Parse Outlook PST, OST, MSG and OFT files
  pca                    Parse Windows 11 Program Compatibility Assistant logs
  powershell-history     Parse PowerShell command history (PSReadLine)
  powershell-transcript  Parse PowerShell transcripts (Start-Transcript and transcription policy)
  prefetch               Parse Prefetch files
  rdp-cache              Parse RDP bitmap caches (Cache????.bin and bcache*.bmc) and save their screen tiles as images
  recycle-bin            Parse Recycle Bin index files ($I files)
  remote-access          Parse AnyDesk, TeamViewer, Splashtop, RustDesk, Atera and ScreenConnect logs
  scheduled-tasks        Parse scheduled task definitions (Windows\System32\Tasks XML, Windows\Tasks .job files and exports)
  shell-history          Parse Unix shell, Python and Node.js command histories (Git Bash and WSL)
  thumbcache             Parse Windows thumbnail caches (thumbcache_*.db) and save their images
  web-access-logs        Parse Apache, Nginx and Tomcat access logs and optionally evaluate Sigma rules
  wmi-repository         Inventory WMI repository classes, instances and permanent event subscriptions

Options:
  -h, --help  Print help
```

## `parse-file clr-usage-logs` { #parse-file-clr-usage-logs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file clr-usage-logs <INPUT> [OPTIONS]

Read the logs the .NET Framework 4 runtime writes for Auto NGen: UsageLogs\<program>.log in the
CLR_v4.0, CLR_v4.0_32 and CLR_v4.0_ARM64 folders of each profile's AppData\Local\Microsoft. One row
per log, with the program it is named after, the user from the profile path and the GAC assemblies
and native images the program loaded. The logs hold no times.

Input:
  -d, --directory <DIR>  Directory to search recursively for CLR usage logs (.log files in Microsoft\CLR_*\UsageLogs folders)
  -f, --file <FILE>      File path to one CLR usage log

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file clr-usage-logs -d evidence/ -o clr-usage-logs.csv
juntei parse-file clr-usage-logs -f Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/powershell.exe.log -t json
```

log တစ်ခုလျှင် record တစ်ခု ရေးပြီး တစ်ခုစီတွင် log ၏ အမည်ဖြစ်သော ပရိုဂရမ်၊ profile path မှ အသုံးပြုသူ၊ runtime ၏
architecture နှင့် log ၏ စာကြောင်းများမှ binding context များ၊ GAC assembly များနှင့် native image များ ပါဝင်သည်။ log များတွင်
အချိန် မပါပါ။ ယင်းအစား ဖိုင်များ၏ `$MFT` အချိန်များကို ဖတ်ပါ။ အနှစ်ချုပ်တွင် အသုံးပြုသူများနှင့် ပရိုဂရမ်များကို
စာရင်းပြုစုပြသည်။ [.NET CLR အသုံးပြုမှု မှတ်တမ်းများ](../artifacts/clr-usage-logs.md) ကို ကြည့်ပါ။

## `parse-file cryptnet-url-cache` { #parse-file-cryptnet-url-cache }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file cryptnet-url-cache <INPUT> [OPTIONS]

Read the MetaData and Content files of each CryptnetUrlCache folder: the URL, last sync time and HTTP
response details of everything CryptoAPI and certutil -urlcache downloaded, with the content's hashes.

Input:
  -d, --directory <DIR>  Directory to search recursively for CryptnetUrlCache folders
  -f, --file <FILE>      File path to one MetaData file (its Content file is read from ..\Content)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file cryptnet-url-cache -d evidence/ -o cryptnet-url-cache.csv
juntei parse-file cryptnet-url-cache -f CryptnetUrlCache/MetaData/42144B09D3FB4C625C8B9515846C4CD0 -t jsonl
```

cache entry တစ်ခုလျှင် record တစ်ခု ရေးပြီး တစ်ခုစီတွင် URL၊ ၎င်း၏ နောက်ဆုံး sync အချိန် (UTC)၊ server ၏ response
အသေးစိတ်များနှင့် content ၏ အမျိုးအစားနှင့် hash များ ပါဝင်သည်။ အနှစ်ချုပ်တွင် `certutil -urlcache` ဖြင့် ရယူခဲ့သော
ဖိုင်ကဲ့သို့ certificate ဒေတာ မဟုတ်သော download များကို စာရင်းပြုစုပြသည်။ [CryptnetUrlCache](../artifacts/cryptnet-url-cache.md) ကို ကြည့်ပါ။

## `parse-file defender-history` { #parse-file-defender-history }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file defender-history <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for detection history files (Scans\History\Service\DetectionHistory\<nn>\<GUID>)
  -f, --file <FILE>      File path to one detection history file (DetectionHistory\<nn>\<GUID>)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file defender-history -d evidence/ -o defender-history.csv
juntei parse-file defender-history -f DetectionHistory/02/6AFE33A0-19BA-4FFF-892F-B700539D7D63 -t jsonl
```

Detection တစ်ခုစီ၏ resource တစ်ခုလျှင် record တစ်ခု ထုတ်ပေးပြီး Defender က quarantine ဘယ်တော့မှ မလုပ်ခဲ့သော ခြိမ်းခြောက်မှုများလည်း ပါဝင်သည်။
[Defender ရှာဖွေတွေ့ရှိမှု မှတ်တမ်း](../artifacts/defender-history.md) ကို ကြည့်ပါ။

## `parse-file defender-logs` { #parse-file-defender-logs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file defender-logs <INPUT> [OPTIONS]

Read the protection logs (MPLog-*.log) and detection logs (MPDetection-*.log) in
ProgramData\Microsoft\Windows Defender\Support.

Input:
  -d, --directory <DIR>  Directory to search recursively for Defender logs (MPLog-*.log and MPDetection-*.log)
  -f, --file <FILE>      File path to one Defender log (MPLog-*.log or MPDetection-*.log)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file defender-logs -d evidence/ -o defender-logs.csv
juntei parse-file defender-logs -f MPLog-20220310-113238.log -t jsonl
```

Defender ၏ protection log များနှင့် detection log များ ရေးသော entry တစ်ခုလျှင် record တစ်ခု ထုတ်ပေးသည်- scan လုပ်ခဲ့သော
program များ၊ detection များနှင့် ၎င်းတို့အပေါ် ဘာလုပ်ခဲ့သည်၊ command line များ၊ hash များပါသော cloud lookup များ၊ block လုပ်ခံရသော
ဖိုင်များ၊ behavior monitoring၊ exclusion များနှင့် service ၏ စတင်မှုများနှင့် version များ။
[Defender ကာကွယ်မှု မှတ်တမ်းများ](../artifacts/defender-logs.md) ကို ကြည့်ပါ။

## `parse-file defender-quarantine` { #parse-file-defender-quarantine }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file defender-quarantine <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Defender quarantine folders (a volume, a Quarantine folder, a collection of hosts)
  -f, --file <FILE>      File path to one quarantine entry (Quarantine\Entries\{GUID})

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
      --extract <DIR>       Write quarantined files (likely malware, never run) with a .quarantined extension
  -C, --clobber             Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file defender-quarantine -d evidence/ -o quarantine.csv
juntei parse-file defender-quarantine -d evidence/ -o quarantine.csv --extract isolated-output/
```

ထုတ်ယူခြင်း (extraction) သည် binary security stream များကို ထိန်းသိမ်းထားပြီး ပိုင်ဆိုင်မှု၊ ခွင့်ပြုချက်များနှင့် SDDL
ပါဝင်သော ဖတ်ရှုနိုင်သည့် `.security_descriptor.txt` အစီရင်ခံစာများကိုလည်း ဖန်တီးပေးသည်။ [Defender သီးခြားခွဲထားသော ဒေတာ](../artifacts/defender-quarantine.md) ကို ကြည့်ပါ။

## `parse-file firewall` { #parse-file-firewall }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file firewall <INPUT> [OPTIONS]

Read Windows Firewall's text logs: pfirewall.log and pfirewall.log.old in
Windows\System32\LogFiles\Firewall, or a log at another path. One row per allowed connection,
dropped packet or lost-events line, each read by the log's #Fields header. Times stay as written, in
the computer's local time.

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows Firewall logs (pfirewall.log, pfirewall.log.old and .log or .old files with the firewall's header)
  -f, --file <FILE>      File path to one Windows Firewall log

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file firewall -d evidence/ -o firewall.csv
juntei parse-file firewall -f Windows/System32/LogFiles/Firewall/pfirewall.log -t jsonl
```

log ၏ စာကြောင်းတစ်ကြောင်းလျှင် record တစ်ခု ဖြစ်သည်- firewall က ခွင့်ပြုခဲ့သော connection တစ်ခုစီ၊ drop လုပ်ခဲ့သော
packet တစ်ခုစီနှင့် lost-events စာကြောင်းတစ်ကြောင်းစီကို log ၏ ကိုယ်ပိုင် `#Fields` header အတိုင်း ဖတ်ပြီး အချိန်ကို
ကွန်ပျူတာ၏ local time ဖြင့် ရေးထားသည့်အတိုင်း ထားသည်။ အနှစ်ချုပ်တွင် drop လုပ်ခဲ့သော packet များ၏ ရင်းမြစ်များနှင့်
ခွင့်ပြုခဲ့သော inbound connection များကို local port အလိုက် စာရင်းပြုစုပြသည်။
[Windows Firewall မှတ်တမ်းများ](../artifacts/firewall.md) ကို ကြည့်ပါ။

## `parse-file group-policy` { #parse-file-group-policy }

[အုပ်စုမူဝါဒဖိုင်များ](../artifacts/group-policy.md#files) — စက်တွင်းမူဝါဒများ၊ ကက်ရှ်ထဲရှိ ပုံစံများ၊ Registry ဆက်တင်များ၊ လုံခြုံရေးပုံစံများ၊ စိတ်ကြိုက်ဆက်တင်များနှင့် စခရစ်မှတ်ပုံတင်ထားမှုများ

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file group-policy <INPUT> [OPTIONS]

Read GPT.ini, Registry.pol, GptTmpl.inf, preference XML, policy comments and script registrations.

Input:
  -d, --directory <DIR>  Directory to search recursively for Group Policy evidence
  -f, --file <FILE>      Path to one input file

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. With -t and without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```shell
juntei parse-file group-policy -d evidence/ -o GroupPolicy.csv
juntei parse-file group-policy -f Registry.pol -t jsonl
```

## `parse-file iis` { #parse-file-iis }

IIS W3C တောင်းဆိုချက်တစ်ခုစီကို ထိုအချိန်ရှိ အကွက်အမည်များအတိုင်း ဖတ်သည်။ အချိန်ကို UTC ဖြင့်ပြပြီး လမ်းကြောင်းနှင့် query ၏ မူရင်း encoding ကို ထိန်းထားသည်။ မူရင်းဖိုင်နှင့် စာကြောင်းနံပါတ်ဖြင့် သက်သေကို ရှာနိုင်သည်။

`#Fields:` ခေါင်းစီးတွင် `cs-uri-stem` ပါဝင်သော IIS `.log` ဖိုင်များကို အသုံးပြုပါ။ Juntei သည် ပထမဆုံး ပံ့ပိုးထားသော ခေါင်းစီးမတိုင်မီ အတန်းများကို ကျော်သွားသည်။

Juntei သည် `Windows/System32/LogFiles/HTTPERR` ရှိ HTTP.sys အမှားမှတ်တမ်းများကိုလည်း ဖတ်နိုင်သည်။ `#Fields:` ခေါင်းစီးတွင် `cs-uri` နှင့် `s-reason` ပါရမည်။ `LogType` တွင် `HTTPERR` ကိုရွေးပြီး `ErrorReason` နှင့် `QueueName` ကိုစစ်ပါ။ တောင်းဆိုမှု IIS သို့ မရောက်မီ အမှားဖြစ်နိုင်သည်။ အခြေအနေကုဒ် မပါလျှင် ရလဒ်ကို မသိနိုင်ပါ။ မှတ်တမ်းတစ်ခုချင်းစီကို Sigma စည်းမျဉ်းများဖြင့် စစ်ပြီး IIS ဆက်စပ်စစ်ဆေးမှုတွင် ချန်လှပ်ထားသည်။

`LoggedURI` တွင် HTTP.sys မှ မှတ်တမ်းတင်ထားသော `cs-uri` တန်ဖိုးတစ်ခုလုံးကို ထိန်းသိမ်းထားသည်။ HTTP.sys က တန်ဖိုးကို ကုဒ်ဖြည်ပြီး သို့မဟုတ် ဖြတ်တောက်ပြီး ဖြစ်နိုင်သဖြင့် ပထမ `?` တွင် `URIStem` နှင့် `URIQuery` အဖြစ် ခွဲခြားထားမှုသည် ခန့်မှန်းချက်သာ ဖြစ်သည်။

HTTPERR မှတ်တမ်းတစ်ခုသည် ကိုယ်တိုင်သတ်မှတ်ထားသော ဆက်စပ်စည်းမျဉ်း၏ အခြေခံစည်းမျဉ်းနှင့် ကိုက်ညီပါက စကင်တစ်ကြိမ်လျှင် တစ်ခါသာ သတိပေးပြီး ဖော်ပြမထားသည့် အချက်ပေးချက် အရေအတွက်ကို ပြသည်။ တစ်ခုချင်းစီ၏ အချက်ပေးချက်ကို ထားရှိရန် Sigma ၏ `correlation` အပိုင်းတွင် `generate: true` ကို ထည့်ပါ။ HTTPERR မှတ်တမ်းများကို ဆက်စပ်စစ်ဆေးမှုမှ ဆက်လက် ဖယ်ထားသည်။

IIS2heal စည်းမျဉ်းများက သံသယဖြစ်ဖွယ် user agent များ၊ payload အပိုင်းအစများနှင့် web shell ဖြစ်နိုင်သည့် လမ်းကြောင်းများကို ရှာဖွေသည်။ ဆက်စပ်စစ်ဆေးသည့် စည်းမျဉ်းတစ်ခုက တူညီသော client နှင့် site အတွက် လမ်းကြောင်းပြောင်းခြင်း သို့မဟုတ် ဝင်ရောက်ခွင့်ငြင်းပယ်ခြင်းအပြီး မိနစ် 30 မပြည့်မီ `200` တုံ့ပြန်မှု ရှိမရှိ စစ်ဆေးသည်။ လမ်းကြောင်းနှစ်ခု၏ ရေးသားပုံ ကွာခြားသော်လည်း စံပုံစံသို့ ပြောင်းပြီးနောက် တူညီရမည်။ ဒုတိယတောင်းဆိုချက်၏ `cs-username` ကော်လံတွင် `-` ရှိရမည်။ ထိုကော်လံ မရှိလျှင် သတ်မှတ်ချက်နှင့် မကိုက်ညီပါ။

```sh
juntei parse-file iis -d evidence -o iis-results --sigma
juntei parse-file iis -f httperr1.log -o http-errors --sigma
juntei parse-file iis -f u_ex261210.log -o json-results -t jsonl --sigma-rules local-rules
juntei auto-parse -d evidence -o parsed --sigma
```

လိုအပ်လျှင် Sigma ဖြင့် စစ်ဆေးနိုင်ပြီး NemesIIS နှင့် IIS2Bleed တောင်းဆိုချက်ဆိုင်ရာ အညွှန်းများ ပါဝင်သည်။ စမ်းသပ်မှု သို့မဟုတ် မအောင်မြင်သော ကြိုးပမ်းမှုလည်း သတိပေးချက် ထွက်နိုင်သည်။ ကုဒ် အလုပ်လုပ်ခဲ့ခြင်းကို HTTP အခြေအနေနှင့် စက်ပေါ်ရှိ သက်သေဖြင့် အတည်ပြုပါ။ `--sigma-rules` ဖြင့် Sigma correlation စည်းမျဉ်းများကိုလည်း ဖွင့်နိုင်သည်။ ပါဝင်သော IIS2Bleed correlation စည်းမျဉ်းသည် 8.3 အတိုအမည် တောင်းဆိုချက်နောက်တွင် တူညီသော client ထံ byte-range တုံ့ပြန်ချက် ပြန်သွားသည့်အခါ သတိပေးသည်။ Juntei သည် ဆာဗာနှင့် ဝဘ်ဆိုက်အလိုက် တောင်းဆိုချက်များကို တွဲဖက်သည်။ IIS တွင် ထိုအချက်အလက်များ မပါလျှင် ဝဘ်ဆိုက်တစ်ခုစီအတွက် သီးခြားဖိုင်တွဲထားပြီး ထိုဆိုက်၏ မှတ်တမ်းဖိုင်အဟောင်းနှင့် အသစ်များကို အတူသိမ်းပါ။

[အတူသုံးသည့် IIS စည်းမျဉ်းများ](https://github.com/Yamato-Security/iis-sigma-rules) သည် ကုဒ်ဖြေထားသော URI ထဲတွင် SQL injection၊ cross-site scripting၊ စက်လည်ပတ်မှုစနစ်အတွက် command ထည့်သွင်းမှု၊ path traversal နှင့် server-side request forgery လက္ခဏာများကို ရှာဖွေသည်။ Payload ကို စစ်သော စည်းမျဉ်းခြောက်ခုသည် ပုံမှန် `404` တုံ့ပြန်ချက်များကို ကျော်သွားသည်။ IIS ၏ request filter က ကြိုးစားမှုကို ပိတ်ထားနိုင်သောကြောင့် payload ကိုက်ညီလျှင် `404.5`၊ `404.11`၊ `404.18` နှင့် `404.19` တုံ့ပြန်ချက်များအတွက်လည်း သတိပေးသည်။ မှတ်တမ်းများကို ထုတ်ယူသည့်အခါ `sc-substatus` ကို ချန်မထားပါနှင့်။ ပုံမှန် W3C မှတ်တမ်းများတွင် POST request ၏ body မပါဝင်ပါ။

IIS မှတ်တမ်းများမှ Exchange ProxyShell နှင့် ဆိုင်သော လမ်းကြောင်းပုံစံများ၊ Exchange ၏ static resource များသို့ ပုံမှန်မဟုတ်သော POST request များ၊ SharePoint ToolShell လက္ခဏာများ၊ wildcard ဖြင့် 8.3 ဖိုင်အမည်များ ရှာဖွေမှုနှင့် F5 iControl Bash endpoint သို့ POST request များကိုလည်း စစ်ဆေးသည်။ `cs-uri-query` နှင့် `cs(Referer)` ရှိလျှင် ထည့်သိမ်းပါ။

အခြားစည်းမျဉ်းများက အရေးကြီးသည့် ဖိုင်လမ်းကြောင်းများအတွက် request များ၊ forced browsing၊ upload ဖိုင်တွဲရှိ script များနှင့် scanner ၏ user agent များကို ဖော်ပြသည်။ `304` တုံ့ပြန်ချက်တွင် ဖိုင်အကြောင်းအရာ မပါပါ။ Script လမ်းကြောင်းသို့ `PUT` အောင်မြင်မှုကို WebDAV `MOVE` သို့မဟုတ် `COPY` ထက် ဦးစားပေး စစ်ဆေးပါ။ ဦးတည်ရာကို သိရန် ဖိုင်လုပ်ဆောင်မှုမှတ်တမ်းကို ကြည့်ပါ။ Client တစ်ခုက site တစ်ခုတည်းတွင် ငါးမိနစ်အတွင်း IIS သို့ အကောင့်ဝင်ရန် အနည်းဆုံး အကြိမ် 20 မအောင်မြင်ပါက စကားဝှက်ခန့်မှန်းမှု စည်းမျဉ်းက သတိပေးသည်။

CVE-2026-105519 စည်းမျဉ်းသည် `cs-uri-stem` နှင့် `cs-uri-query` ကို ပေါင်းစစ်ပြီး လမ်းကြောင်းနှင့် ကွေရီ ဆုံရာတွင် အထက်အဆင့် ဖိုင်တွဲသို့ တက်သည့် ပုံစံကို ရှာသည်။ ဆာဗာက အမှားပြန်ပေးလျှင်လည်း ကြိုးပမ်းမှုကို မှတ်သားသည်။ `200` တုံ့ပြန်ချက်တစ်ခုတည်းဖြင့် ဝင်ရောက်ခွင့် စစ်ဆေးမှုကို ကျော်လွှားနိုင်ခဲ့ကြောင်း အတည်မပြုနိုင်ပါ။

Juntei သည် IIS မှတ်တမ်းများထဲတွင် FTP၊ SMTP သို့မဟုတ် NNTP ဟု ခွဲခြားနိုင်သော traffic ကို ကျော်သွားပါသည်။ အသုံးများသော server တစ်ခုသည် တောင်းဆိုချက် သန်းပေါင်းများစွာကို မှတ်တမ်းတင်နိုင်သောကြောင့် [`super-timeline`](super-timeline.md) သည် မူလအားဖြင့် Sigma သတိပေးချက်များကိုသာ ထည့်ပါသည်။ တောင်းဆိုချက်အားလုံးကို ထည့်ရန် `--include-iis-requests` ကို သုံးပါ။

Apache၊ Nginx နှင့် Tomcat အတွက် [`parse-file web-access-logs`](#parse-file-web-access-logs) ကို သုံးပါ။ ၎င်းသည် တူညီသော တောင်းဆိုချက် ကော်လံများကို ရေးပြီး IIS သီးသန့် မဟုတ်သော စည်းမျဉ်းများဖြင့် စစ်ဆေးသည်။

[IIS W3C](https://learn.microsoft.com/en-us/iis/configuration/system.applicationhost/sites/site/logfile/) · [Sigma / NemesIIS](https://github.com/Yamato-Security/juntei/blob/dev/THIRD_PARTY_NOTICES/iis/README.md)

## `parse-file jump-lists` { #parse-file-jump-lists }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file jump-lists <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for jump lists (*.automaticDestinations-ms, *.customDestinations-ms)
  -f, --file <FILE>      File path to one jump list
      --code-page <CP>   Code page of text in links that isn't Unicode: the system's ANSI code page (932 for Japanese) [default: 1252]

Output:
  -o, --output <PATH>       Save every entry: a directory of CSV tables, or a file (json, jsonl)
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, json and jsonl are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file jump-lists -d evidence/ -o jump-lists
juntei parse-file jump-lists -f sample.automaticDestinations-ms -t jsonl | jq .
```

[Jump Lists](../artifacts/jump-lists.md) ကို ကြည့်ပါ။

## `parse-file lnk` { #parse-file-lnk }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file lnk <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for shortcuts (*.lnk)
  -f, --file <FILE>      File path to one shortcut
      --code-page <CP>   Code page of text that isn't Unicode: the system's ANSI code page (932 for Japanese) [default: 1252]

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file lnk -d evidence/ -o lnk.csv
juntei parse-file lnk -f suspicious.lnk -t jsonl | jq .
```

[LNK ဖြတ်လမ်းများ](../artifacts/lnk.md) ကို ကြည့်ပါ။

## `parse-file notepad-tabs` { #parse-file-notepad-tabs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file notepad-tabs <INPUT> [OPTIONS]

Read the files Windows 11 Notepad keeps its session in (LocalState\TabState and WindowState in its
package folder): each tab's file path, encoding, settings and text, with unsaved edits replayed, and
each window's tab order and position.

Input:
  -d, --directory <DIR>  Directory to search recursively for Notepad's TabState and WindowState folders
  -f, --file <FILE>      File path to one tab or WindowState file (the files of the same tab or window beside it are read too)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file notepad-tabs -d evidence/ -o notepad-tabs.csv
juntei parse-file notepad-tabs -f LocalState/TabState/a5fe7595-b7c3-4a7a-9c86-a14c41a5812d.bin -t jsonl
```

tab တစ်ခုလျှင် record တစ်ခုနှင့် WindowState copy တစ်ခုလျှင် record တစ်ခု ဖြစ်သည်။ tab တစ်ခုသည် ၎င်း၏ သိမ်းထားသော ဖိုင်၏ path၊ encoding နှင့် line ending များ၊ ၎င်း၏ ဆက်တင်များနှင့် စာသားကို ပြပြီး Notepad က စာသားနောက်တွင် ထိန်းထားသော မသိမ်းရသေးသော edit များကို replay လုပ်ထားသည်။ window တစ်ခုသည် ၎င်း၏ tab များကို အစီအစဉ်အတိုင်း၊ active tab နှင့် ၎င်း၏ တည်နေရာနှင့် အရွယ်အစားကို ပြသည်။ အနှစ်ချုပ်တွင် မသိမ်းရသေးသော စာသားပါသော tab တိုင်းကို စာရင်းပြုထားသည်။ [Notepad tab များ](../artifacts/notepad-tabs.md) ကို ကြည့်ပါ။

## `parse-file outlook` { #parse-file-outlook }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file outlook <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Outlook files (*.pst, *.ost, *.msg, *.oft)
  -f, --file <FILE>      File path to one PST, OST, MSG or OFT file (told apart by its contents, whatever its name)
      --code-page <CP>   Code page of text that isn't Unicode, for items that don't give theirs: the system's ANSI code page (932 for Japanese) [default: 1252]

Output:
  -o, --output <PATH>              Save every row: a directory of CSV tables, or a file (json, jsonl)
  -t, --output-type <TYPE>         Output type: csv (default), json, jsonl. Without -o, json and jsonl rows are written to stdout
      --properties                 Also write every property of the stores, folders, items, recipients and attachments (the Properties table)
      --extract-attachments <DIR>  Write each attachment's data once to DIR, named by its SHA-256 (attachments can be malware: never run them)
  -C, --clobber                    Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file outlook -d Users -o outlook-csv
juntei parse-file outlook -f mailbox.ost -t jsonl | jq 'select(.Table == "Items")'
juntei parse-file outlook -f invoice.msg -o msg-csv --properties --extract-attachments isolated-output/
```

Table များမှာ ဖတ်ခဲ့သော ဖိုင်များ၊ ၎င်းတို့၏ ဖိုင်တွဲများ၊ item တိုင်း (ဖိုင်တွဲများ၏ ဝှက်ထားသော item များနှင့်
ပူးတွဲဖိုင်များတွင် ထည့်သွင်းထားသော item များ အပါအဝင်)၊ လက်ခံသူများ၊ ပူးတွဲဖိုင်များ၊ contact များ၊ ပြက္ခဒိန် item များနှင့်
task များ ဖြစ်ပြီး `--properties` ဖြင့် သိမ်းဆည်းထားသည့်အတိုင်း property တိုင်း ဖြစ်သည်။ [Outlook](../artifacts/outlook.md) ကို ကြည့်ပါ။

## `parse-file pca` { #parse-file-pca }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file pca <INPUT> [OPTIONS]

Read PcaAppLaunchDic.txt (each program's last launch) and PcaGeneralDb0.txt and PcaGeneralDb1.txt
(abnormal exits and other compatibility events) in C:\Windows\appcompat\pca.

Input:
  -d, --directory <DIR>  Directory to search recursively for PcaAppLaunchDic.txt and PcaGeneralDb<n>.txt
  -f, --file <FILE>      File path to one PCA log (PcaAppLaunchDic.txt or PcaGeneralDb<n>.txt)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file pca -d evidence/ -o pca.csv
juntei parse-file pca -f PcaAppLaunchDic.txt -t jsonl
```

launch dictionary (ပရိုဂရမ်တစ်ခုစီ၏ နောက်ဆုံး စတင်ဖွင့်မှု) နှင့် general database များ (abnormal exit များ၊ block လုပ်ခံရသော
driver များ၊ မအောင်မြင်ခဲ့သော installer များနှင့် resolver ခေါ်ဆိုမှုများ) ၏ စာကြောင်း တစ်ကြောင်းလျှင် record တစ်ခု ရေးပြီး
တစ်ခုစီတွင် ရေးထားသည့်အတိုင်း ၎င်း၏ UTC အချိန် ပါဝင်သည်။ [ပရိုဂရမ် ကိုက်ညီမှု အကူ မှတ်တမ်းများ](../artifacts/pca.md) ကို ကြည့်ပါ။

## `parse-file powershell-history` { #parse-file-powershell-history }

```text
Usage: juntei parse-file powershell-history <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find PSReadLine history files (PSReadLine\*_history.txt)
  -f, --file <FILE>      Parse one history file, including a renamed copy

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  csv (default), json, jsonl
  -C, --clobber             Overwrite files when saving

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file powershell-history -d evidence/ -o powershell-history.csv
juntei parse-file powershell-history -f copied-history.txt -t jsonl
```

`-o` မပါဘဲ record များကို stdout သို့ရေးရန် `-t` သတ်မှတ်ပါ။ နှစ်ခုလုံး မပါလျှင် command က အနှစ်ချုပ်ပြသည်။ `json` သည် ဖတ်ရလွယ်အောင် ပုံစံချထားသည့် သီးခြား object များကို ရေးပြီး `jsonl` သည် တစ်ကြောင်းလျှင် object တစ်ခု ရေးသည်။ သီးခြား command တွင် `-Z` ရွေးချယ်စရာ မရှိပါ။ စာသားကုဒ်နှင့် အဓိပ္ပာယ်ဖော်ပုံအတွက် [PowerShell မှတ်တမ်း](../artifacts/powershell-history.md) ကို ကြည့်ပါ။

## `parse-file powershell-transcript` { #parse-file-powershell-transcript }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file powershell-transcript <INPUT> [OPTIONS]

Read the transcripts that Start-Transcript and transcription policy write
(PowerShell_transcript.<computer>.<id>.<time>.txt): each session's header, commands, output and end.

Input:
  -d, --directory <DIR>  Directory to search recursively for PowerShell_transcript.*.txt
  -f, --file <FILE>      File path to one PowerShell transcript (any name)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file powershell-transcript -d evidence/ -o transcripts.csv
juntei parse-file powershell-transcript -f transcript-copy.txt -t jsonl
```

session စတင်မှု၊ command (၎င်း၏ output နှင့်အတူ) နှင့် session ပြီးဆုံးမှု တစ်ခုစီအတွက် record တစ်ခု ရေးပြီး
PowerShell က ကွန်ပျူတာ၏ local time ဖြင့် ရေးခဲ့သော အချိန်များ ပါဝင်သည်။ invocation header များ ပါမှသာ command
တွင် အချိန် ပါသည်။ [PowerShell transcript ဖိုင်များ](../artifacts/powershell-transcripts.md) ကို ကြည့်ပါ။

## `parse-file prefetch` { #parse-file-prefetch }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file prefetch <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for prefetch files (*.pf)
  -f, --file <FILE>      File path to one prefetch file

Records:
  -T, --timeline  One record per execution (the last 8 run times of every file), sorted by time

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. With -t and without -o, records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file prefetch -d evidence/ -o prefetch.csv
juntei parse-file prefetch -d evidence/ -T -o prefetch-timeline.csv
```

[Prefetch](../artifacts/prefetch.md) ကို ကြည့်ပါ။

## `parse-file rdp-cache` { #parse-file-rdp-cache }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file rdp-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for RDP bitmap caches (Cache????.bin, bcache*.bmc)
  -f, --file <FILE>      File path to one RDP bitmap cache file

Output:
  -o, --output <FILE>       Save every tile's record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -x, --extract <DIR>       Save each cache file's tiles as BMP images (for RdpCacheStitcher) and a PNG collage, a folder per cache file
      --collage-only        With --extract, save only the collages
      --collage-width <N>   Tiles per row of the collages [default: 64]
  -C, --clobber             Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file rdp-cache -d evidence/ -o rdp-cache.csv --extract rdp-cache/
juntei parse-file rdp-cache -f Cache0000.bin --extract rdp-cache/ --collage-only
```

[RDP ဘစ်မက် ကက်ရှ်](../artifacts/rdp-cache.md) ကို ကြည့်ပါ။

## `parse-file recycle-bin` { #parse-file-recycle-bin }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file recycle-bin <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Recycle Bin index files ($I files)
  -f, --file <FILE>      File path to one $I file

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file recycle-bin -d evidence/ -o recycle-bin.csv
juntei parse-file recycle-bin -f '$IABC123.docx' -t jsonl | jq .
```

[အမှိုက်ပုံး (Recycle Bin)](../artifacts/recycle-bin.md) ကို ကြည့်ပါ။

## `parse-file remote-access` { #parse-file-remote-access }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file remote-access <INPUT> [OPTIONS]

Read connection_trace.txt, file_transfer_trace.txt and *.trace (AnyDesk), Connections_incoming.txt,
Connections.txt and TeamViewer*_Logfile.log (TeamViewer), SPLog.txt and FTCLog.txt (Splashtop),
the logs in a RustDesk folder, Atera's package logs (Packages\AgentPackage*\log.txt) and a
ScreenConnect client's user.config.

Input:
  -d, --directory <DIR>  Directory to search recursively for AnyDesk, TeamViewer, Splashtop, RustDesk, Atera and ScreenConnect logs
  -f, --file <FILE>      File path to one log (connection_trace.txt, ad_svc.trace, Connections_incoming.txt, TeamViewer15_Logfile.log, SPLog.txt…)
  -a, --all-lines        Include every log line, not only connections, sessions, addresses and file transfers

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file remote-access -d evidence/ -o remote-access-logs.csv
juntei parse-file remote-access -f "C:/ProgramData/AnyDesk/connection_trace.txt" -t jsonl
```

ချိတ်ဆက်မှု၊ session တောင်းဆိုချက်၊ remote ID သို့မဟုတ် လိပ်စာ၊ authentication၊ ဖိုင်လွှဲပြောင်းမှု၊ command နှင့်
session အဆုံး တစ်ခုစီအတွက် record တစ်ခု ရေးပြီး တစ်ခုစီတွင် ရေးထားသည့်အတိုင်း ၎င်း၏ စာကြောင်း၊ ရေးထားသည့်အတိုင်း ၎င်း၏ အချိန်နှင့်
၎င်း၏ UTC အချိန်၏ အခြေခံ ပါဝင်သည်။ [အဝေးမှ ဝင်ရောက်သည့် ကိရိယာ မှတ်တမ်းများ](../artifacts/remote-access-logs.md) ကို ကြည့်ပါ။

## `parse-file shell-history` { #parse-file-shell-history }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file shell-history <INPUT> [OPTIONS]

Read .bash_history, .sh_history (bash or ksh93), .zsh_history, .zhistory, fish_history (in
.local\share\fish), .python_history and .node_repl_history in user profiles and WSL home folders:
one row per command, with the time the shell wrote for it (bash time stamps, zsh EXTENDED_HISTORY,
fish).

Input:
  -d, --directory <DIR>  Directory to search recursively for history files in user profiles and WSL home folders
  -f, --file <FILE>      File path to one history file (another name is recognized by its content)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file shell-history -d evidence/ -o shell-history.csv
juntei parse-file shell-history -f copied/.zsh_history -t jsonl
```

history entry တစ်ခုစီအတွက် record တစ်ခုကို ဖိုင်ထဲရှိ အစီအစဉ်အတိုင်း ရေးပြီး အသုံးပြုသူ၊ WSL distribution နှင့် shell က
ထို entry အတွက် ရေးခဲ့သော အချိန် (bash ၏ အချိန်တံဆိပ်များ၊ zsh ၏ `EXTENDED_HISTORY` နှင့် fish) ကို UTC ဖြင့် ပါဝင်သည်။
entry အများစုတွင် အချိန် မပါပါ။ [Unix shell နှင့် REPL မှတ်တမ်း](../artifacts/shell-history.md) ကို ကြည့်ပါ။

## `parse-file scheduled-tasks` { #parse-file-scheduled-tasks }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file scheduled-tasks <INPUT> [OPTIONS]

Read the Task Scheduler's task definitions (the XML files in Windows\System32\Tasks), Task Scheduler 1.0's
.job files (Windows\Tasks) and exported task XML: one record per action, with the task's registration details,
principal, settings and triggers, and a .job file's last run time, exit code and status.

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows\System32\Tasks folders and Windows\Tasks\*.job files (or a copied Tasks folder)
  -f, --file <FILE>      File path to one task file, .job file or exported task XML

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file scheduled-tasks -d evidence/ -o scheduled-tasks.csv
juntei parse-file scheduled-tasks -f exported-task.xml -t jsonl
juntei parse-file scheduled-tasks -f At1.job -t json
```

task တစ်ခုစီ၏ action တစ်ခုလျှင် record တစ်ခု (action မပါသော task အတွက် တစ်ခု) ကို command သို့မဟုတ် COM handler၊
၎င်းကို run သည့် account၊ စကားလုံးဖြင့် ဖော်ပြထားသော trigger များ၊ setting တိုင်းနှင့် မှတ်ပုံတင်မှု အသေးစိတ်များနှင့်အတူ
ရေးသည်။ Task Scheduler 1.0 `.job` ဖိုင်များ (`Windows\Tasks\*.job`) သည် တူညီသော column များကို ဖြည့်ပြီး နောက်ဆုံး
run ချိန် (local time)၊ exit code နှင့် status ကို ထပ်ထည့်သည်။ ၎င်းတို့တွင် account ကို မှတ်တမ်းမတင်ပါ။ အချိန်များကို
၎င်းတို့၏ time zone အခြေခံနှင့်အတူ ရေးထားသည့်အတိုင်း ထားသည်။ `\Microsoft\` အပြင်ဘက်ရှိ task များက run သည့်
command များကို အနှစ်ချုပ်တွင် စာရင်းပြုစုသည်။ [Scheduled task ဖိုင်များ](../artifacts/scheduled-tasks.md) ကို ကြည့်ပါ။

## `parse-file thumbcache` { #parse-file-thumbcache }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file thumbcache <INPUT> [OPTIONS]

Read Explorer's thumbnail caches (thumbcache_16.db to thumbcache_2560.db, thumbcache_sr.db, thumbcache_wide.db,
thumbcache_exif.db, thumbcache_wide_alternate.db, thumbcache_custom_stream.db) and thumbcache_idx.db from
Windows Vista to Windows 11: one row per cached entry with its cache ID, image type, size, SHA-256 and checksum
results. Windows Search keeps the same cache ID for each indexed file (System.ThumbnailCacheId).

Input:
  -d, --directory <DIR>  Directory to search recursively for thumbnail caches (thumbcache_*.db)
  -f, --file <FILE>      File path to one thumbnail cache file or thumbcache_idx.db (a cache file is read with the thumbcache_idx.db beside it)

Output:
  -o, --output <FILE>       Save every entry's record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -x, --extract <DIR>       Save each cached image as Windows stored it (BMP, JPEG or PNG), a folder per cache file
  -C, --clobber             Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file thumbcache -d evidence/ -o thumbcache.csv --extract thumbnails/
juntei parse-file thumbcache -f Explorer/thumbcache_256.db -t jsonl
```

cache လုပ်ထားသော thumbnail တစ်ခုလျှင် record တစ်ခုကို ၎င်း၏ cache ID၊ identifier၊ ပုံအမျိုးအစားနှင့် အရွယ်အစား၊ SHA-256၊
Windows ၏ checksum များ ကိုက်ညီခြင်း ရှိ/မရှိနှင့် `thumbcache_idx.db` မှ တူညီသော cache ID ကို ထိန်းထားသည့် cache များနှင့်အတူ
ရေးသည်။ `--extract` သည် ပုံတစ်ခုစီကို Windows သိမ်းဆည်းခဲ့သည့်အတိုင်း cache ဖိုင်တစ်ခုလျှင် ဖိုင်တွဲတစ်ခုဖြင့် သိမ်းဆည်းသည်။
cache ID သည် Windows Search ၏ `System.ThumbnailCacheId` ဖြစ်ပြီး thumbnail ကို ၎င်း၏ ဖိုင်၏ path နှင့် ချိတ်ဆက်ပေးသည်။
[Thumbnail ကက်ရှ်](../artifacts/thumbcache.md) ကို ကြည့်ပါ။

## `parse-file web-access-logs` { #parse-file-web-access-logs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file web-access-logs <INPUT> -o <DIR> [OPTIONS]

Read the access logs of Apache httpd (including XAMPP), Nginx and Apache Tomcat in the Common and
Combined Log Formats, with or without a virtual host and extra fields, plain or gzip-compressed: one
request per line with its time in UTC and the logged UTC offset, in the request model of parse-file iis.

Input:
  -d, --directory <DIR>  Directory to search recursively for access logs (recognized by their content)
  -f, --file <FILE>      File path to one access log (plain text or gzip)
      --computer <NAME>  Computer name for the Comp column

Output:
  -o, --output <DIR>        Directory to save WebAccessLogs-Requests and WebAccessLogs-SigmaAlerts in
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl
  -C, --clobber             Replace existing result tables

Sigma:
      --sigma               Scan the requests with the bundled webserver Sigma rules that are not IIS-only
      --sigma-rules <PATH>  Also load webserver rules from a YAML file or directory (enables the scan)
      --rule-notices        Print source credits and license texts for the bundled rules

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file web-access-logs -d evidence/ -o web-logs --sigma
juntei parse-file web-access-logs -f access.log.2.gz -o web-logs -t jsonl
```

Common နှင့် Combined Log Format များရှိ request တစ်ခုလျှင် row တစ်ခုကို virtual host နှင့် အပို field များ
ပါသည်ဖြစ်စေ မပါသည်ဖြစ်စေ၊ ရိုးရိုး ဖိုင် သို့မဟုတ် gzip ဖြင့် ချုံ့ထားသော ဖိုင် ဖြစ်စေ `parse-file iis` ၏ request column
များဖြင့် ရေးသည်- မှတ်တမ်းတင်ထားသော offset နှင့်အတူ UTC အချိန်၊ client၊ method၊ path နှင့် query အဖြစ် ခွဲထားသော
request၊ status၊ အရွယ်အစား၊ user၊ user agent နှင့် referer။ Escape များကို decode လုပ်ပြီး `Raw` သည် စာကြောင်းကို
မှတ်တမ်းတင်ထားသည့်အတိုင်း ထိန်းထားသည်။ access log စာကြောင်း မဟုတ်သော စာကြောင်းများသည် `Problems` ထဲရှိ
အကြောင်းရင်းနှင့်အတူ ၎င်းတို့၏ row ကို ထိန်းထားသည်။ Directory input သည် log များကို ၎င်းတို့၏ အကြောင်းအရာဖြင့်
သိရှိသည်။ `--sigma` သည် request များကို IIS သီးသန့် မဟုတ်သော ပါဝင်ပြီးသား webserver rule 21 ခုဖြင့် scan လုပ်သည်။
[ဝဘ် ဝင်ရောက်မှု မှတ်တမ်းများ](../artifacts/web-access-logs.md) ကို ကြည့်ပါ။

## `parse-file wmi-repository` { #parse-file-wmi-repository }

[WMI သိုလှောင်ရုံ](../artifacts/wmi-repository.md) · Namespace များ၊ class များ၊ instance များနှင့် event filter နှင့် consumer များကြား ချိတ်ဆက်မှု

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file wmi-repository <INPUT> [OPTIONS]

Read offline WMI repository files together. Keep OBJECTS.DATA, INDEX.BTR and MAPPING1.MAP to
MAPPING3.MAP in the same directory. Each binding links to its filter and consumer by record ID
when both can be identified. A subscription record does not establish execution.

Input:
  -d, --directory <DIR>  Directory to search recursively for WMI repositories
  -f, --file <FILE>      One OBJECTS.DATA file beside its index and mapping files
      --computer <NAME>  Attribute these repositories to a known computer

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, write the records to stdout
  -C, --clobber             Overwrite the output file

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file wmi-repository -d evidence/ -o wmi.csv
juntei parse-file wmi-repository -f Repository/OBJECTS.DATA --computer LAB01 -o wmi.jsonl -t jsonl
```
