# ကျေးဇူးတင်လွှာ { #acknowledgements }

DFIR နှင့် open-source အသိုင်းအဝိုင်းများက parser များ၊ ဖိုင်ပုံစံ သုတေသနများ၊ ကိုးကားရန် output များ၊
spec များနှင့် စမ်းသပ်ရန် အထောက်အထားများကို ထုတ်ဝေပေးခဲ့သောကြောင့် Juntei ဖြစ်ပေါ်လာခြင်း ဖြစ်ပါသည်။
အောက်ပါ project များသည် implementation၊ မှန်ကန်မှု စစ်ဆေးခြင်း၊ field အမည်ပေးခြင်း သို့မဟုတ် analyst များ
မျှော်လင့်သည့် output တို့အတွက် အထောက်အကူ ဖြစ်ခဲ့ပါသည်။ ဤစာရင်းတွင် ပါဝင်ခြင်းသည် ၎င်းတို့၏ code ကို
Juntei ထဲတွင် ထည့်သွင်းထားသည်ဟု မဆိုလိုပါ။ license အတွက် project တစ်ခုချင်းစီကို ကိုးကားပါ။

## Yamato Security က ထိန်းသိမ်းသော parser အခြေခံများ { #parser-foundations-maintained-by-yamato-security }

| Juntei နယ်ပယ် | ထိန်းသိမ်းထားသော parser | Upstream/အခြေခံ |
|---|---|---|
| Amcache | [ys-amcache-parser](https://github.com/Yamato-Security/ys-amcache-parser) | [Security Ronin amcache-forensic](https://github.com/SecurityRonin/amcache-forensic) |
| `$MFT` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (`mft` crate) | [Omer Ben-Amram mft](https://github.com/omerbenamram/mft) |
| Prefetch | [ys-prefetch-parser](https://github.com/Yamato-Security/ys-prefetch-parser) | [ForensicRS frnsc-prefetch](https://github.com/ForensicRS/frnsc-prefetch) |
| USN Journal | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (`usn` crate) | [Sootmark usn](https://github.com/Sootmark/usn) |
| NTFS `$LogFile` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (`logfile` crate) | [Sootmark ntfslog](https://github.com/Sootmark/ntfslog) |
| Directory index များ (`$I30`) | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (`mft` crate၊ `i30` module) | အောက်တွင် ဖော်ပြထားသော index-slack သုတေသန |
| NTFS `$Boot`, `$Secure:$SDS` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (`boot` နှင့် `secure` crate များ) | Microsoft ၏ MS-DTYP နှင့် အောက်တွင် ဖော်ပြထားသော NTFS သုတေသန |
| SRUM, UAL / ESE | [ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) | [Sootmark srum](https://github.com/Sootmark/srum) နှင့် [ese](https://github.com/Sootmark/ese) |
| ဝဘ် ဘရောက်ဇာများ / SQLite | [ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) | [Sootmark browser](https://github.com/Sootmark/browser)၊ [sqlite](https://github.com/Sootmark/sqlite) နှင့် [plist](https://github.com/Sootmark/plist) |
| LNK | [ys-lnk-parser](https://github.com/Yamato-Security/ys-lnk-parser) | [Sootmark shell](https://github.com/Sootmark/shell) |
| Jump Lists | [ys-jump-lists-parser](https://github.com/Yamato-Security/ys-jump-lists-parser) | Sootmark shell ၏ compound-file နှင့် Jump List လုပ်ငန်း |
| ShimCache | [ys-shimcache-parser](https://github.com/Yamato-Security/ys-shimcache-parser) | [Security Ronin shimcache-forensic](https://github.com/SecurityRonin/shimcache-forensic) |
| Defender | [ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser) | [Sootmark defender](https://github.com/Sootmark/defender) |
| Outlook | [ys-outlook-parser](https://github.com/Yamato-Security/ys-outlook-parser) | [Microsoft outlook-pst-rs](https://github.com/microsoft/outlook-pst-rs) |
| VHDX disk image များ (`mount`, `auto-parse --vhdx`) | [ys-vhdx-parser](https://github.com/Yamato-Security/ys-vhdx-parser) (Security Ronin `vhdx-core`) နှင့် [ntfs-core](https://github.com/SecurityRonin/ntfs-forensic)၊ [fuser](https://github.com/cberner/fuser) ဖြင့် serve လုပ်သည် | Microsoft ၏ MS-VHDX |
| E01 / Ex01 (`mount`, `auto-parse --e01`) | [ys-e01-parser](https://github.com/Yamato-Security/ys-e01-parser) | [ewf-image](https://github.com/ebrig/ewf-image) (Apache-2.0); [libewf](https://github.com/libyal/libewf) (EWF1/EWF2) |
| Registry | [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser) | အောက်တွင် ဖော်ပြထားသော registry ဖိုင်ပုံစံနှင့် ပြန်လည်ရယူခြင်း သုတေသန |

## ကိုးကားသည့် tool များနှင့် လွတ်လပ်သော မှန်ကန်မှု စစ်ဆေးခြင်း { #reference-tools-and-independent-validation }

- [WMI သိုလှောင်ရုံ](artifacts/wmi-repository.md) — ဖိုင်ပုံစံ ရှင်းလင်းချက်များနှင့် သီးခြားရည်ညွှန်းရလဒ်များကို အော့ဖ်လိုင်းဖတ်စနစ်နှင့် စမ်းသပ်မှုတွင် အသုံးပြုခဲ့သည်။ [Joachim Metz, dtformats](https://github.com/libyal/dtformats/blob/main/documentation/WMI%20repository%20file%20format.asciidoc) · [Mandiant FLARE, python-cim](https://github.com/mandiant/flare-wmi/tree/master/python-cim) · [Sootmark WMI](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)
- Hexastrike ၏ [**PyrsistenceSniper**](https://github.com/hexastrike/PyrsistenceSniper) သည် native Rust
  `persistence-hunter` ညွှန်ကြားချက်အတွက် persistence စစ်ဆေးချက် catalogue၊ မူလ allowlist၊ LOLBAS snapshot
  နှင့် ကိုးကားရန် အပြုအမူကို ပံ့ပိုးပေးခဲ့ပါသည်။ ၎င်း၏ MIT license နှင့် မူပိုင်ခွင့် ကြေညာချက်ကို
  `THIRD_PARTY_NOTICES/PyrsistenceSniper-LICENSE.txt` တွင် ထိန်းသိမ်းထားပါသည်။ မူလ
  [PersistenceSniper](https://github.com/last-byte/PersistenceSniper) သည် Python project ကို စိတ်ကူးရစေခဲ့ပါသည်။
  မျိုးရိုးစဉ်ဆက် အပြည့်အစုံအတွက် [persistence ကျေးဇူးတင်လွှာ](persistence-hunter/acknowledgements.md) ကို ကြည့်ပါ။

- Vincent Thiberville ၏ [**Boreal**](https://github.com/vthib/boreal) သည် `yara-scan` command တွင် ထည့်သွင်းတည်ဆောက်ထားသော YARA နှင့် ကိုက်ညီသည့် Rust engine ဖြစ်သည် (MIT သို့မဟုတ် Apache-2.0၊ ၎င်း၏ notice ကို `THIRD_PARTY_NOTICES/crates.txt` တွင် ထားရှိသည်)။
- YARAHQ အောက်တွင် Florian Roth ထိန်းသိမ်းသော [**YARA Forge**](https://github.com/YARAHQ/yara-forge) သည် `yara-scan` က တောင်းဆိုမှုအရ ဒေါင်းလုဒ်လုပ်သည့် Core၊ Extended နှင့် Full rule package များကို စုစည်းထားသည်။ Rule များသည် ၎င်းတို့၏ မူလရေးသားသူများ၏ လက်ရာအဖြစ် ၎င်းတို့၏ လိုင်စင်များအောက်တွင် ဆက်ရှိနေပြီး Juntei သည် ဒေါင်းလုဒ်လုပ်ထားသော source ကို ရလဒ်အစုတစ်ခုစီနှင့်အတူ သိမ်းဆည်းသည်။
- Florian Roth နှင့် Thomas Patzke တို့ ဖန်တီးပြီး SigmaHQ community က ထိန်းသိမ်းသော [**Sigma**](https://github.com/SigmaHQ/sigma) သည် `parse-file iis --sigma` နှင့် `auto-parse --sigma` အသုံးပြုသည့် rule ပုံစံ ဖြစ်သည်။ Kumade နှင့် မျှဝေသုံးသော ပါဝင်ပြီးသား [IIS rule များ](https://github.com/Yamato-Security/iis-sigma-rules) တွင် SigmaHQ ၏ web server rule များနှင့် BLuef0x27၊ OffSeq၊ Lars Ostmann နှင့် Axon Consulting Services တို့၏ လက်ရာများမှ ပြုပြင်ယူထားသော rule များ ပါဝင်သည်။ [IIS rule ရင်းမြစ်များ](https://github.com/Yamato-Security/juntei/blob/main/THIRD_PARTY_NOTICES/iis/README.md) တွင် တစ်ခုချင်းစီ၏ မူလရင်းမြစ်ကို ဖော်ပြထားသည်။ Johannes Pohl ၏ [**sigma-rust**](https://github.com/jopohl/sigma-rust) ကို Yamato Security က ထိန်းသိမ်းသော [fork](https://github.com/Yamato-Security/sigma-rust) သည် correlation rule များအပါအဝင် ထို rule များကို အကဲဖြတ်သည်။
- Omer Ben-Amram ၏ [**evtx**](https://github.com/omerbenamram/evtx) သည် `persistence-hunter` ၏ ပြောင်းလဲချိန်များ အခြေခံသည့် event log များနှင့် `carve-evtx` ပြန်လည်ရယူသော chunk များအတွင်းရှိ record များကို ဖတ်သည်။

- Maxim Suhanov ၏ **regf specification** နှင့် **yarp** တို့သည် registry ဖွဲ့စည်းပုံများ၊ transaction-log
  replay နှင့် ဖျက်ထားသော record များ ပြန်လည်ရယူခြင်းအတွက် အထောက်အကူ ဖြစ်ခဲ့ပြီး ၎င်း၏ **dfir_ntfs** သည်
  INDX record များနှင့် index-slack carving အတွက် ကိုးကားချက် ဖြစ်ခဲ့ပါသည်။
- Harel Segev ၏ **INDXRipper** သည် index slack မှ ဖိုင်အမည်များကို carving လုပ်ရန် နောက်ထပ် ကိုးကားချက် ဖြစ်ပါသည်။
- **dfir_ntfs**၊ Joakim Schicht ၏ **LogFileParser** နှင့် Stroz Friedberg ၏ **ntfs-linker** တို့သည်
  `$LogFile` မှန်ကန်မှု စစ်ဆေးခြင်းနှင့် အဓိပ္ပာယ်ဖော်ခြင်းအတွက် အထောက်အကူ ဖြစ်ခဲ့ပြီး Velocidex ၏ **go-ntfs** သည်
  အများသုံး NTFS စမ်းသပ်အထောက်အထားများကို ပံ့ပိုးပေးခဲ့ပါသည်။
- Joachim Metz / libyal project များဖြစ်သော **libregf**၊ **libfsntfs**၊ **libscca**၊ **libfwsi**၊ **libesedb** နှင့်
  **libpff** တို့သည် အသေးစိတ် ဖိုင်ပုံစံ သုတေသနနှင့် လွတ်လပ်သော parsing ကိုးကားချက်များကို ပေးပါသည်။
- Fox-IT ၏ **dissect.esedb**၊ **dissect.ntfs** နှင့် **dissect.target** တို့သည် မှန်ကန်မှု စစ်ဆေးစဉ်
  အသုံးပြုခဲ့သော SRUM၊ UAL၊ `$Secure:$SDS`၊ SAM နှင့် Defender တို့၏ လွတ်လပ်သော အဓိပ္ပာယ်ဖော်ချက်များကို ပေးခဲ့ပါသည်။
- Stroz Friedberg ၏ **SIDR** နှင့် libyal ၏ `esedbexport` တို့သည် Windows Search အညွှန်း၏ လွတ်လပ်သော
  ဖတ်ရှုမှုများ ဖြစ်ခဲ့ပြီး ၎င်း၏ table များအကြောင်း libyal ၏ **esedb-kb** မှတ်စုများနှင့် record format အတွက်
  Microsoft က ထုတ်ပြန်ထားသော **Extensible Storage Engine** source တို့ကို အသုံးပြုခဲ့ပါသည်။ Python ၏ **sqlite3**
  module နှင့် Fox-IT ၏ **dissect.target** `search` plugin တို့သည် ၎င်း၏ SQLite ပုံစံ၏ လွတ်လပ်သော ဖတ်ရှုမှုများ
  ဖြစ်ခဲ့ပါသည်။
- `mkntfs` ဖြင့် ပြုလုပ်ထားသော volume များ၏ NTFS boot sector များအတွက် **The Sleuth Kit** ၏ `fsstat` သည်
  ကိုးကားချက် ဖြစ်ခဲ့ပါသည်။
- Eric Zimmerman ၏ tool အချို့သည် နှိုင်းယှဉ်ရာတွင် အသုံးပြုခဲ့သော field အမည်များနှင့် စစ်ဆေးသူများ၏ မျှော်လင့်ချက်များကို
  ချမှတ်ပေးခဲ့ပါသည်။
- **regipy**၊ **python-registry**၊ **Notatin** နှင့် **artemis** တို့သည် registry implementation များ၊
  စမ်းသပ်ချက်များ သို့မဟုတ် နမူနာ အဓိပ္ပာယ်ဖော်ချက်များကို ပေးခဲ့ပါသည်။
- **LnkParse3**၊ AbdulRhmanAlfaifi ၏ **lnk_parser** နှင့် **jumplist_parser** နှင့် JLECmd တို့သည်
  LNK/Jump List ၏ လွတ်လပ်သော အပြုအမူနှင့် အများသုံး စမ်းသပ်ကိစ္စများကို ပေးခဲ့ပါသည်။
- Security Ronin ၏ **prefetch-forensic** နှင့် **forensicnomicon** project တို့သည် Juntei ၏
  တန်ဖိုးမြင့် Prefetch/Amcache/ShimCache ရှုမြင်ချက်များအတွက် အထောက်အကူ ဖြစ်ခဲ့ပါသည်။
- **defender-dump** နှင့် dissect.target တို့သည် Defender quarantine ဖွဲ့စည်းပုံများနှင့် ဘေးကင်းသော
  ထုတ်ယူမှု အပြုအမူကို နားလည်ရန် သီးခြား implementation များကို ပေးပါသည်။
- Orange Cyberdefense ၏ **wddh-parser** သည် Defender detection history format ကို ရှင်းလင်းဖော်ပြခဲ့ပြီး ၎င်း၏
  နမူနာများတွင် WMI က ၎င်းတို့အတွက် ဖော်ပြခဲ့သော value များ ပါဝင်ပါသည်။ Plaso ၏ `windefender_history` parser နှင့်
  Velociraptor ၏ `Windows.Applications.DefenderHistory` artifact တို့သည် သီးခြားလွတ်လပ်သော ကိုးကားချက်များ ဖြစ်ခဲ့ပါသည်။
- Intrinsec ၏ **mplog_parser** နှင့် **CrowdStrike**၊ **artefacts.help** တို့၏ entry ဖော်ပြချက်များသည် Defender ၏
  protection log များအတွက် ကိုးကားချက်များ ဖြစ်ခဲ့ပါသည်။ DFIR Artifact Museum သည် အများသုံး log များကို ပံ့ပိုးပေးခဲ့ပါသည်။
- **Plaso**၊ **Chainsaw** နှင့် **Velociraptor** တို့သည် artifact အများအပြားတွင် parser နှိုင်းယှဉ်ချက်များ၊
  စမ်းသပ်အထောက်အထားများ သို့မဟုတ် စုဆောင်းမှုအခြေပြု ကိုးကားရန် အပြုအမူကို ပေးခဲ့ပါသည်။
- Obsidian Forensics ၏ **Hindsight** နှင့် Velocidex ၏ **SQLiteHunter** definition များသည် ဘရောက်ဇာ history၊
  download များ၊ cookie များနှင့် form history အတွက် ကိုးကားချက်များ ဖြစ်ခဲ့ပါသည်။
- **Plaso** ၏ `windows_timeline` parser၊ Velocidex ၏ **SQLiteHunter** ActivitiesCache definition နှင့်
  **dissect.target** ၏ activitiescache plugin တို့သည် Windows အချိန်လိုင်း database အတွက် ကိုးကားချက်များ
  ဖြစ်ခဲ့ပြီး Plaso နှင့် dissect.database တို့သည် သီးခြားလွတ်လပ်သော ဖတ်ရှုမှုများ ဖြစ်ခဲ့ပါသည်။ DFIR Artifact
  Museum က ၎င်း၏ အများသုံး test database များကို ပံ့ပိုးပေးခဲ့ပါသည်။
- **dissect.target** ၏ `cam` plugin နှင့် ၎င်း၏ test database တို့သည် Capability Access Manager ၏ database
  များအတွက် ကိုးကားချက်များ ဖြစ်ခဲ့ပါသည်။
- **Plaso** ၏ EventTranscript parser နှင့် ၎င်း၏ test database တို့သည် diagnostic ဒေတာ (`EventTranscript.db`)
  အတွက် ကိုးကားချက်များ ဖြစ်ခဲ့ပါသည်။ Plaso ၏ test database ကို Juntei ၏ test များတွင် ထည့်သွင်းထားပါသည်။
- **Plaso** ၏ `windows_push_notification` parser နှင့် Velocidex ၏ **SQLiteHunter** notification service
  definition တို့သည် **Velociraptor** အတွက် Zane Gittins ရေးသားသော `Windows.Forensics.NotificationsDatabase`
  artifact နှင့်အတူ Windows အသိပေးချက် database အတွက် ကိုးကားချက်များ ဖြစ်ခဲ့ပြီး toast၊ tile နှင့် badge
  schema များအကြောင်း Microsoft ၏ documentation ကိုလည်း ကိုးကားခဲ့ပါသည်။ Plaso ၏ test database သည် Juntei ၏ test
  များထဲတွင် ပါဝင်ပါသည်။
- Fox-IT ၏ **dissect.database** သည် `ntds.dit` ရှိ Active Directory account များအတွက် သီးခြားလွတ်လပ်သော
  ဖတ်ရှုမှု ဖြစ်ခဲ့ပြီး Fortra ၏ **impacket** ESE reader သည် `link_table` ၏ ဒုတိယ ဖတ်ရှုမှု ဖြစ်ခဲ့ပါသည်။
  dissect.database ၏ test များက GOAD lab domain controller နှင့် AD LDS database များကို ပံ့ပိုးပေးခဲ့ပါသည်။
- Fortra ၏ **impacket** (၎င်း၏ `dpapi` module နှင့် `secretsdump`) သည် DPAPI master key များ၊ CREDHIST၊ credential များ၊ vault များ၊ Wi-Fi key များနှင့် `DPAPI_SYSTEM` အတွက် သီးခြားလွတ်လပ်သော ဖတ်ရှုမှု ဖြစ်ခဲ့ပြီး DPAPI နှင့် Credential Manager structure များအကြောင်း Microsoft ၏ documentation သည် format များအတွက် ကိုးကားချက် ဖြစ်ခဲ့ပါသည်။ Chromium ၏ app-bound encryption အကြောင်း ထုတ်ပြန်ထားသော သုတေသနသည် ၎င်း၏ key flag များအတွက် ကိုးကားချက် ဖြစ်ခဲ့ပါသည်။
- Fox-IT ၏ **dissect.database** `certlog` tool နှင့် ၎င်း၏ test များရှိ William Billaud ၏ အများသုံး CA database၊
  Microsoft ၏ [MS-CSRA](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/) နှင့် **Velociraptor** နှင့်
  **artemis** တို့၏ CA database reader များသည် AD CS certification authority database များအတွက် ကိုးကားချက်များ
  ဖြစ်ခဲ့ပြီး Python ၏ **cryptography** package နှင့်အတူ dissect.database သည် သီးခြားလွတ်လပ်သော ဖတ်ရှုမှု
  ဖြစ်ခဲ့ပါသည်။ SpecterOps ၏ *Certified Pre-Owned* သုတေသနက identity မှတ်ချက်များ ရှာဖွေသော certificate template
  အလွဲသုံးစားမှုကို ဖော်ပြခဲ့ပါသည်။
- .NET CLR အသုံးပြုမှု မှတ်တမ်းများကို လိမ်လည်ပြင်ဆင်ခြင်းဆိုင်ရာ **bohops** ၏ သုတေသနသည် runtime က အသုံးပြုမှု မှတ်တမ်းများကို
  မည်သည့်အခါ ရေးသည်နှင့် `NGenAssemblyUsageLog` setting အတွက် ကိုးကားချက် ဖြစ်ခဲ့ပါသည်။
- AbdulRhman Alfaifi ၏ **CryptnetURLCacheParser** နှင့် `wincrypt.h` URL cache structure များအကြောင်း Microsoft ၏
  စာတမ်းတို့သည် CryptnetUrlCache အတွက် ကိုးကားချက်များ ဖြစ်ခဲ့ပါသည်။
- AboutDFIR ပေါ်ရှိ Andrew Rathbun ၏ write-up နှင့် ၎င်း၏ **PCAParser**၊ **Sygnia** ၏ သုတေသနနှင့် **Plaso** ၏ PCA
  parser များသည် Program Compatibility Assistant log များအတွက် ကိုးကားချက်များ ဖြစ်ခဲ့ပါသည်။ DFIR Artifact Museum
  က အများသုံး ဖိုင်များကို ပံ့ပိုးပေးခဲ့ပါသည်။
- **Plaso** ၏ PowerShell transcript parser နှင့် ၎င်း၏ အင်္ဂလိပ်နှင့် ဂျာမန်ဘာသာ စမ်းသပ် transcript များသည် ၎င်းတို့ကို
  ရေးသော PowerShell source code နှင့်အတူ PowerShell transcript ဖိုင်များအတွက် ကိုးကားချက်များ ဖြစ်ခဲ့ပါသည်။
- **Plaso** ၏ bash၊ zsh နှင့် fish history parser များနှင့် ၎င်းတို့၏ test ဖိုင်များသည် shell history များကို ရေးသားပြီး
  ဖတ်သော bash၊ zsh၊ fish၊ ksh93၊ CPython၊ libedit နှင့် Node.js ၏ source code နှင့်အတူ ထို history များအတွက်
  ကိုးကားချက်များ ဖြစ်ခဲ့ပါသည်။
- **Plaso** ၏ Windows Firewall parser နှင့် ၎င်း၏ test log တို့သည် log ၏ field များအကြောင်း Microsoft ၏ စာတမ်းနှင့်အတူ
  Windows Firewall log များအတွက် ကိုးကားချက်များ ဖြစ်ခဲ့ပါသည်။ plaso ၏ test log သည် Juntei ၏ စမ်းသပ်မှုများတွင် ပါဝင်ပါသည်။
- ogmini ၏ **Notepad-State-Library** (MIT) နှင့် blog post များသည် AbdulRhman Alfaifi ၏ ဆောင်းပါး *Exploring Windows Artifacts: Notepad Files*၊ သူ၏ **notepad_parser** (MIT သို့မဟုတ် Apache-2.0) နှင့် **Velociraptor** ၏ `Windows.Forensics.NotepadParser` artifact တို့နှင့်အတူ Windows 11 Notepad ၏ tab နှင့် window ဖိုင်များအတွက် ကိုးကားချက်များ ဖြစ်ခဲ့ပါသည်။ Notepad-State-Library နှင့် notepad_parser ၏ အများသုံး test ဖိုင်များသည် Juntei ၏ စမ်းသပ်မှုများတွင် ပါဝင်ပြီး notepad_parser သည် သီးခြားလွတ်လပ်သော ဖတ်ရှုမှု ဖြစ်ခဲ့ပါသည်။
- Microsoft ၏ Task Scheduler schema သည် scheduled task ဖိုင်များအတွက် ကိုးကားချက် ဖြစ်ခဲ့ပြီး DFIR Artifact
  Museum က Windows 10 နှင့် Windows Server 2022 မှ အများသုံး task ဖိုင်များကို ပံ့ပိုးပေးခဲ့ပါသည်။ Microsoft ၏
  [MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18)
  ရှိ .JOB file format သည် Task Scheduler 1.0 `.job` ဖိုင်များအတွက် ကိုးကားချက် ဖြစ်ခဲ့ပြီး **Plaso** ၏ `winjob`
  parser သည် ဒုတိယ ကိုးကားချက် ဖြစ်ခဲ့ပါသည်။ Plaso ၏ `wintask.job` စမ်းသပ်ဖိုင်သည် Juntei ၏ စမ်းသပ်မှုများတွင်
  ပါဝင်ပါသည်။
- **Apache httpd**၊ **Nginx** နှင့် **Apache Tomcat** တို့၏ documentation နှင့် source code သည် web server access
  log များအတွက် ကိုးကားချက် ဖြစ်ခဲ့ပြီး **Plaso** ၏ Apache access log parser သည် သီးခြားလွတ်လပ်သော ဖတ်ရှုမှုတစ်ခု
  ဖြစ်ခဲ့ပါသည်။ Plaso ၏ `apache_access.log` စမ်းသပ်ဖိုင်နှင့် DFIR Artifact Museum မှ Nginx log တစ်ခုသည် Juntei ၏
  စမ်းသပ်မှုများတွင် ပါဝင်ပါသည်။
- Abel Cheung ၏ **rifiuti2** သည် Recycle Bin ၏ `$I` ဖိုင်များအတွက် ကိုးကားချက် ဖြစ်ခဲ့ပြီး libyal ၏
  **dtformats** စာတမ်းက ထို format ကို ရှင်းပြထားပါသည်။
- Alexis Brignoni ၏ **DLEAPP** သည် AnyDesk lab log များကို ၎င်းတို့၏ မျှော်လင့်ထားသော ရလဒ်များ၊ တိုင်းတာထားသော
  encoding များနှင့် နာရီများနှင့်အတူ ပံ့ပိုးပေးခဲ့ပါသည်။ **Plaso** ၏ TeamViewer parser များနှင့် စမ်းသပ်ဖိုင်များ၊ DFIR
  Artifact Museum ရှိ ၎င်း၏ lab log ကောက်နုတ်ချက်များနှင့်အတူ Synacktiv ၏ *Legitimate RATs* ဆောင်းပါး၊ Fox-IT ၏
  **dissect.target** remote access plugin များတို့သည် AnyDesk၊ TeamViewer၊ Splashtop နှင့် RustDesk log များအတွက်
  ကိုးကားချက်များ ဖြစ်ခဲ့ပါသည်။ ransomware တိုက်ခိုက်မှုများတွင် အလွဲသုံးစားလုပ်ခံရသော တရားဝင် tool များအကြောင်း
  JPCERT/CC နှင့် Trend Micro ၏ JSAC 2023 ခွဲခြမ်းစိတ်ဖြာချက်က ဂျပန် ကွန်ပျူတာတစ်လုံးပေါ်ရှိ Atera ၏ command log ကို
  ပြသခဲ့ပါသည်။
- Mandiant ၏ **BitsParser** (Apache-2.0) နှင့် ANSSI ၏ **bits_parser** (MIT) တို့သည် BITS queue များ၏ job နှင့်
  file record များအတွက် ကိုးကားချက်များ ဖြစ်ခဲ့ပါသည်။ BitsParser သည် `qmgr.db` ၏ လွတ်လပ်သော ဖတ်ရှုမှုတစ်ခုလည်း
  ဖြစ်ခဲ့ပြီး နှိုင်းယှဉ်ရန်အတွက် ရေးသားထားသော ဒုတိယ decoding တစ်ခုအတွက် Fox-IT ၏ **dissect.esedb** က row များကို
  ဖတ်ခဲ့ပါသည်။
- ANSSI ၏ **bmc-tools** နှင့် format အကြောင်း ၎င်း၏ CERT-FR bulletin၊ BSI ၏ **RdpCacheStitcher**၊
  **Velociraptor** ၏ RDPCache artifact နှင့် **dissect.target** ၏ RDP cache plugin တို့သည် RDP bitmap cache
  များအတွက် ကိုးကားချက်များ ဖြစ်ခဲ့ပြီး **FreeRDP** ၏ persistent bitmap cache နှင့် interleaved RLE decoder
  တို့ကိုလည်း ကိုးကားခဲ့ပါသည်။
- Windows Explorer thumbnail cache format အကြောင်း Joachim Metz ၏ **libwtcdb** စာတမ်း၊ Eric Kutcher ၏
  **Thumbcache Viewer** နှင့် Fox-IT ၏ **dissect.thumbcache** တို့သည် thumbnail cache များအတွက် ကိုးကားချက်များ
  ဖြစ်ခဲ့ပြီး dissect.thumbcache သည် လွတ်လပ်သော ဖတ်ရှုမှုတစ်ခုလည်း ဖြစ်ခဲ့ပါသည်။ Yogesh Khatri ၏ သုတေသနကို ၎င်း၏
  **Velociraptor** ThumbCache artifact တွင် ထုတ်ပြန်ထားပြီး ကွန်ပျူတာ၏ ကိုယ်ပိုင် disk များ ပြင်ပရှိ ဖိုင်များ၏
  identifier များကို ဖော်ပြခဲ့ပါသည်။ DFIR Artifact Museum က အများသုံး Windows 10 နှင့် 11 cache များကို
  ပံ့ပိုးပေးခဲ့ပြီး dfirlabs ၏ Greendale specimens က Windows 7 cache များကို ၎င်းတို့၏ Windows Search အညွှန်းနှင့်အတူ
  ပံ့ပိုးပေးခဲ့ပါသည်။

## Spec များနှင့် သုတေသန { #specifications-and-research }

Shell Links၊ Compound Binary Files၊ NTFS/SAM protocol များ၊ registry/service/task ဖွဲ့စည်းပုံများ၊
Remote Desktop Protocol နှင့် API စာတမ်းများအတွက် Open Specifications ကို ထုတ်ဝေပေးသည့် Microsoft ကို ကျေးဇူးတင်ပါသည်။ ထို့အပြင်
ဤ artifact များကို လက်တွေ့လုပ်ကိုင်သူများ နားလည်နိုင်စေခဲ့သော AppCompatCache၊ Amcache၊ SRUM၊ Prefetch၊
registry နှင့် NTFS forensic သုတေသန စာရေးသူများကိုလည်း ကျေးဇူးတင်ပါသည်။

Group Policy ခွဲခြမ်းစိတ်ဖြာခြင်းသည် Microsoft ၏
[MS-ADTS](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-adts/)၊
[MS-DRSR](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-drsr/)၊
[MS-GPOL](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/)၊
[MS-GPPREF](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gppref/) နှင့်
[MS-GPREG](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpreg/) တို့ကို လိုက်နာပါသည်။

## စမ်းသပ်အထောက်အထား { #test-evidence }

Andrew Rathbun ၏
[DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum)၊ NIST CFReDS၊ Plaso၊
rifiuti2၊ Regipy၊ Artemis၊ Orange Cyberdefense ၏ wddh-parser၊ parser စမ်းသပ် repository များနှင့် license မှန်ကန်စွာ ပါရှိသော အခြား collection များမှ
အများသုံး အထောက်အထားများကြောင့် တကယ့် Windows ဒေတာဖြင့် regression စမ်းသပ်ခြင်း ပြုလုပ်နိုင်ပါသည်။
Juntei သည် ထည့်သွင်းထားသော စမ်းသပ်ဖိုင်များ၏ ဘေးတွင် attribution/license မှတ်စုများကို ထားရှိပါသည်။ Domain controller database သည်
James Smith ၏ [The Case of the Stolen Szechuan Sauce](https://dfirmadness.com/the-stolen-szechuan-sauce/) မှ ဖြစ်ပြီး DFIR Artifact Museum က
၎င်း၏ ခွင့်ပြုချက်ဖြင့် ပြန်လည်ဖြန့်ဝေထားပါသည်။

## ပါဝင်ကူညီသူများ { #contributors }

Juntei နှင့် Yamato Security parser များတွင် ပါဝင်ကူညီသူ၊ ပြန်လည်သုံးသပ်သူ၊ issue တင်ပြသူနှင့် edge case များကို
ပေးပို့ခဲ့သော အသုံးပြုသူ အားလုံးကို ကျေးဇူးတင်ပါသည်။ လက်ရှိ ပါဝင်ကူညီသူများကို GitHub ၏
[Juntei ပါဝင်ကူညီသူများ စာမျက်နှာ](https://github.com/Yamato-Security/juntei/graphs/contributors) တွင် ဖော်ပြထားပါသည်။

## License { #license }

Juntei ကို
[Reciprocal Public License 1.5](https://github.com/Yamato-Security/juntei/blob/main/LICENSE)
(RPL-1.5) ဖြင့် ထုတ်ဝေထားပြီး မူပိုင်ခွင့်မှာ Shirofune Security Co., Ltd. ဖြစ်ပါသည်။ ၎င်း၏ source code ကို
ဗားရှင်း 1.0.0 မတိုင်မီက AGPLv3 ဖြင့် ထုတ်ဝေခဲ့ပါသည်။ ၎င်းကို တည်ဆောက်ရာတွင် အသုံးပြုထားသော crate များနှင့်
အခြား third-party code နှင့် ဒေတာတို့၏ license များကို
[`THIRD_PARTY_NOTICES`](https://github.com/Yamato-Security/juntei/tree/main/THIRD_PARTY_NOTICES) တွင် ကြည့်နိုင်ပါသည်။
