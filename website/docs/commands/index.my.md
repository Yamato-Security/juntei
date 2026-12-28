# ညွှန်ကြားချက်စာရင်း { #command-list }

Parser တစ်ခုချင်းစီကို ၎င်းတို့၏ source အမျိုးအစားအလိုက် အုပ်စုဖွဲ့ထားသည်။ ၎င်းတို့ကို လေ့လာရန် `juntei --help`၊
`juntei <SOURCE> --help` သို့မဟုတ် `juntei <SOURCE> <ARTIFACT> --help` ကို run ပါ-

```bash
juntei parse-ntfs --help
juntei parse-registry amcache --help
juntei parse-file prefetch -d evidence/ -o prefetch.csv
```

ကွန်ပျူတာများစွာပါဝင်သော Windows အထောက်အထား စုဆောင်းမှုအတွက်
[`juntei auto-parse -d <EVIDENCE> -o <OUTPUT>`](auto-parse.md) ကို အသုံးပြုပါ။ ၎င်းသည် အုပ်စုဖွဲ့ထားသော တူညီသည့်
ညွှန်ကြားချက်များကို ခေါ်ယူပြီး ရလဒ်များနှင့် log များကို ကွန်ပျူတာနှင့် စုံစမ်းစစ်ဆေးရေး category အလိုက် စီစဉ်ပေးသည်။

Parse လုပ်ထားသော artifact များအားလုံးကို ခြုံငုံသည့် timeline အတွက်
[`juntei super-timeline -d <PARSED> -o SuperTimeline.csv`](super-timeline.md) ကို အသုံးပြုပါ။
၎င်းသည် timestamp များကို event များအဖြစ် ချဲ့ထွင်ပြီး ၎င်းတို့၏ အဓိပ္ပာယ်ကို label တပ်ပေးသည်။ Output ကို မူလအားဖြင့်
စီမထားပါ။ အချိန်အစဉ်လိုက် စီရန်နှင့် ထပ်နေသည်များ ပေါင်းစည်းရန် `--sort` ကို ထည့်ပါ။ `auto-parse -j` သည် native
record များကို ဆက်လက် ထိန်းသိမ်းထားသည်။

## [Disk image များ](mount.md) { #disk-images }

| ညွှန်ကြားချက် | Input | အသေးစိတ် လမ်းညွှန် |
|---|---|---|
| `mount` | VHDX / E01 / Ex01 disk image | [Disk image များကို mount လုပ်ခြင်း](mount.md) |

## [ESE ညွှန်ကြားချက်များ](user-activity.md) { #ese-commands }

| ညွှန်ကြားချက် | Input အထောက်အထား | အသေးစိတ် လမ်းညွှန် |
|---|---|---|
| `parse-ese bits` | ESE `qmgr.db` (Windows 10 နှင့် နောက်ပိုင်း) | [BITS job များ](../artifacts/bits.md) |
| `parse-ese certlog` | `Windows\System32\CertLog` ရှိ ESE `<CA name>.edb` | [AD CS Certification Authority ဒေတာဘေ့စ်](../artifacts/certlog.md) |
| `parse-ese ntds` | ESE `ntds.dit` (domain controller ၏ Active Directory database) | [Active Directory အကောင့်များ](../artifacts/ntds.md) |
| `parse-ese srum` | ESE `SRUDB.dat` | [SRUM](../artifacts/srum.md) |
| `parse-ese ual` | ESE `Current.mdb`, `{GUID}.mdb`, `SystemIdentity.mdb` | [အသုံးပြုသူ ဝင်ရောက်မှု မှတ်တမ်း (UAL)](../artifacts/ual.md) |
| `parse-ese webcache` | ESE `WebCacheV01.dat` | [Internet Explorer နှင့် legacy Edge](../artifacts/webcache.md) |
| `parse-ese windows-search` | ESE `Windows.edb` (Windows 7 မှ Windows 11 21H2 အထိ) | [Windows Search အညွှန်း](../artifacts/windows-search.md) |

`parse-ese` ညွှန်ကြားချက်များသည် dirty database ဘေးရှိ transaction log များကို memory ထဲတွင် replay လုပ်သည်။
`juntei ese-recover -f <FILE> -o <FILE>` သည် အခြား tool များအတွက် dirty database ၏ recover လုပ်ထားသော မိတ္တူကို ရေးသည်။
[ESE မှတ်တမ်း ပြန်လည်ဖွင့်ခြင်း](ese-recover.md) ကို ကြည့်ပါ။

## [ဖိုင် ညွှန်ကြားချက်များ](execution.md) { #file-commands }

| ညွှန်ကြားချက် | Input အထောက်အထား | အသေးစိတ် လမ်းညွှန် |
|---|---|---|
| `parse-file clr-usage-logs` | `CLR_v4.0*\UsageLogs\<program>.log` | [.NET CLR အသုံးပြုမှု မှတ်တမ်းများ](../artifacts/clr-usage-logs.md) |
| `parse-file cryptnet-url-cache` | `CryptnetUrlCache\MetaData` နှင့် `Content` | [CryptnetUrlCache](../artifacts/cryptnet-url-cache.md) |
| `parse-file defender-history` | `DetectionHistory\<nn>\<GUID>` | [Defender ရှာဖွေတွေ့ရှိမှု မှတ်တမ်း](../artifacts/defender-history.md) |
| `parse-file defender-logs` | `MPLog-*.log`, `MPDetection-*.log` | [Defender ကာကွယ်မှု မှတ်တမ်းများ](../artifacts/defender-logs.md) |
| `parse-file defender-quarantine` | Defender quarantine tree သို့မဟုတ် entry | [Defender သီးခြားခွဲထားသော ဒေတာ](../artifacts/defender-quarantine.md) |
| `parse-file firewall` | `pfirewall.log`၊ `pfirewall.log.old` နှင့် အခြား path များရှိ log များ | [Windows Firewall မှတ်တမ်းများ](../artifacts/firewall.md) |
| `parse-file group-policy` | `Registry.pol`, `GPT.ini`, `GptTmpl.inf`, `scripts.ini`, `psscripts.ini`, XML | [အုပ်စုမူဝါဒဖိုင်များ](../artifacts/group-policy.md#files) |
| `parse-file iis` | IIS W3C / HTTPERR | [IIS W3C နှင့် HTTPERR လော့ဂ်များ](execution.md#parse-file-iis) |
| `parse-file jump-lists` | `*.automaticDestinations-ms`, `*.customDestinations-ms` | [Jump Lists](../artifacts/jump-lists.md) |
| `parse-file lnk` | `*.lnk` | [LNK ဖြတ်လမ်းများ](../artifacts/lnk.md) |
| `parse-file notepad-tabs` | Notepad ၏ `TabState` နှင့် `WindowState` ဖိုင်များ | [Notepad tab များ](../artifacts/notepad-tabs.md) |
| `parse-file outlook` | `*.pst`, `*.ost`, `*.msg`, `*.oft` | [Outlook](../artifacts/outlook.md) |
| `parse-file powershell-history` | `PSReadLine\*_history.txt` | [PowerShell မှတ်တမ်း](../artifacts/powershell-history.md) |
| `parse-file powershell-transcript` | `PowerShell_transcript.*.txt` | [PowerShell transcript ဖိုင်များ](../artifacts/powershell-transcripts.md) |
| `parse-file pca` | `PcaAppLaunchDic.txt`, `PcaGeneralDb*.txt` | [ပရိုဂရမ် ကိုက်ညီမှု အကူ မှတ်တမ်းများ](../artifacts/pca.md) |
| `parse-file prefetch` | `*.pf` | [Prefetch](../artifacts/prefetch.md) |
| `parse-file rdp-cache` | `Cache????.bin`, `bcache*.bmc` | [RDP ဘစ်မက် ကက်ရှ်](../artifacts/rdp-cache.md) |
| `parse-file recycle-bin` | `$Recycle.Bin\<SID>\$I*` | [အမှိုက်ပုံး (Recycle Bin)](../artifacts/recycle-bin.md) |
| `parse-file remote-access` | `connection_trace.txt`, `file_transfer_trace.txt`, `*.trace`, `Connections_incoming.txt`, `Connections.txt`, `TeamViewer*_Logfile.log`, `SPLog.txt`, `FTCLog.txt`, RustDesk log များ, Atera ၏ `log.txt`, ScreenConnect ၏ `user.config` | [အဝေးမှ ဝင်ရောက်သည့် ကိရိယာ မှတ်တမ်းများ](../artifacts/remote-access-logs.md) |
| `parse-file scheduled-tasks` | `Windows\System32\Tasks\...`, `Windows\Tasks\*.job`, export လုပ်ထားသော task XML | [Scheduled task ဖိုင်များ](../artifacts/scheduled-tasks.md) |
| `parse-file shell-history` | `.bash_history`, `.sh_history`, `.zsh_history`, `.zhistory`, `fish_history`, `.python_history`, `.node_repl_history` | [Unix shell နှင့် REPL မှတ်တမ်း](../artifacts/shell-history.md) |
| `parse-file thumbcache` | `thumbcache_*.db`, `thumbcache_idx.db` | [Thumbnail ကက်ရှ်](../artifacts/thumbcache.md) |
| `parse-file web-access-logs` | `access.log`, `access_log`, `localhost_access_log.*.txt` နှင့် ၎င်းတို့၏ rotate လုပ်ထားသော သို့မဟုတ် gzip မိတ္တူများ | [ဝဘ် ဝင်ရောက်မှု မှတ်တမ်းများ](../artifacts/web-access-logs.md) |
| `parse-file wmi-repository` | `OBJECTS.DATA`, `INDEX.BTR`, `MAPPING*.MAP` | [WMI သိုလှောင်ရုံ](../artifacts/wmi-repository.md) |

## [NTFS ညွှန်ကြားချက်များ](filesystem.md) { #ntfs-commands }

| ညွှန်ကြားချက် | Input အထောက်အထား | အသေးစိတ် လမ်းညွှန် |
|---|---|---|
| `parse-ntfs boot` | `$Boot` သို့မဟုတ် NTFS volume image | [Boot sector ($Boot)](../artifacts/boot.md) |
| `parse-ntfs i30` | `$I30` (`$INDEX_ALLOCATION`) သို့မဟုတ် disk image | [ဖိုင်တွဲ အညွှန်းများ ($I30)](../artifacts/i30.md) |
| `parse-ntfs logfile` | NTFS `$LogFile` | [NTFS အပြောင်းအလဲမှတ်တမ်း](../artifacts/logfile.md) |
| `parse-ntfs mft` | NTFS `$MFT` | [ပင်မဖိုင်ဇယား](../artifacts/mft.md) |
| `parse-ntfs secure-sds` | `$Secure:$SDS` (`$Secure_$SDS`) | [လုံခြုံရေးဖော်ပြချက်များ ($Secure:$SDS)](../artifacts/secure-sds.md) |
| `parse-ntfs usn-journal` | `$UsnJrnl:$J` | [USN ဂျာနယ်](../artifacts/usn-journal.md) |

## [Registry ညွှန်ကြားချက်များ](security-registry.md) { #registry-commands }

| ညွှန်ကြားချက် | Input အထောက်အထား | အသေးစိတ် လမ်းညွှန် |
|---|---|---|
| `parse-registry amcache` | `Amcache.hve` | [Amcache](../artifacts/amcache.md) |
| `parse-registry networks` | `SOFTWARE`, `SYSTEM` | [ကွန်ရက်များ](../artifacts/networks.md) |
| `parse-registry lsa-secrets` | `SECURITY` | [LSA လျှို့ဝှက်ဒေတာ](../artifacts/lsa-secrets.md) |
| `parse-registry bcd` | `BCD` (နှင့် `BCD-Template`) | [Boot ပြင်ဆင်မှု ဒေတာ (BCD)](../artifacts/bcd.md) |
| `parse-registry app-compat` | `SOFTWARE`, `NTUSER.DAT` | [အပလီကေးရှင်း လိုက်ဖက်မှု](../artifacts/appcompat.md) |
| `parse-registry auditpol` | `SECURITY` | [စစ်ဆေးမှတ်တမ်း မူဝါဒ](../artifacts/auditpol.md) |
| `parse-registry office` | `NTUSER.DAT` | [Microsoft Office](../artifacts/office.md) |
| `parse-registry feature-usage` | `NTUSER.DAT` | [FeatureUsage၊ RecentApps နှင့် Taskbar တွင် ပင်ထိုးထားသော အရာများ](../artifacts/featureusage.md) |
| `parse-registry group-policy` | `SOFTWARE`, `NTUSER.DAT` | [Registry ရှိ အုပ်စုမူဝါဒ အခြေအနေ](../artifacts/group-policy.md#registry) |
| `parse-registry app-history` | `NTUSER.DAT` | [အပလီကေးရှင်း မှတ်တမ်း](../artifacts/app-history.md) |
| `parse-registry mru` | `NTUSER.DAT` | [နောက်ဆုံးအသုံးပြုထားသော စာရင်းများ](../artifacts/mru.md) |
| `parse-registry bam` | `SYSTEM` (အသုံးပြုသူအမည်များအတွက် `SAM`, `SOFTWARE` နှင့်အတူ) | [BAM / DAM](../artifacts/bam.md) |
| `parse-registry muicache` | `UsrClass.dat` | [MuiCache](../artifacts/muicache.md) |
| `parse-registry installed-programs` | `SOFTWARE`, `NTUSER.DAT` | [ထည့်သွင်းထားသော ပရိုဂရမ်များ](../artifacts/installed-programs.md) |
| `parse-registry open-save-mru` | `NTUSER.DAT` | [ဖွင့်ရန်နှင့် အမည်သစ်ဖြင့် သိမ်းရန် dialog များ](../artifacts/opensavemru.md) |
| `parse-registry persistence` | `SOFTWARE`, `SYSTEM`, `NTUSER.DAT`, `UsrClass.dat` | [Registry အလိုအလျောက် စတင်မှု](../artifacts/persistence.md) |
| `parse-registry read` | မည်သည့် primary registry hive မဆို | [Registry hive များ](../artifacts/registry.md) |
| `parse-registry recent-docs` | `NTUSER.DAT` | [RecentDocs](../artifacts/recentdocs.md) |
| `parse-registry remote-access` | `NTUSER.DAT` (အသုံးပြုသူ SID များအတွက် `SOFTWARE` နှင့်အတူ) | [အဝေးမှ ဝင်ရောက်မှု (အသုံးပြုသူဘက်)](../artifacts/remote-access.md) |
| `parse-registry sam` | `SAM` | [SAM စက်တွင်းအကောင့်များ](../artifacts/sam.md) |
| `parse-registry security-settings` | `SOFTWARE`, `SYSTEM`, `NTUSER.DAT` | [လုံခြုံရေးဆက်တင်များ](../artifacts/security-settings.md) |
| `parse-registry services` | `SYSTEM` | [Windows ဝန်ဆောင်မှုများ](../artifacts/services.md) |
| `parse-registry shimcache` | `SYSTEM` သို့မဟုတ် export လုပ်ထားသော AppCompatCache တန်ဖိုး | [ShimCache](../artifacts/shimcache.md) |
| `parse-registry system-info` | စနစ်တစ်ခု၏ `SYSTEM`, `SOFTWARE`, `SAM`, `SECURITY` | [စနစ်အချက်အလက်](../artifacts/system-info.md) |
| `parse-registry taskcache` | `SOFTWARE` | [Task Scheduler cache](../artifacts/taskcache.md) |
| `parse-registry usb` | `SYSTEM`၊ `SOFTWARE` နှင့် `NTUSER.DAT` နှင့်အတူ | [USB စက်ပစ္စည်းများ](../artifacts/usb.md) |
| `parse-registry user-assist` | `NTUSER.DAT` | [UserAssist](../artifacts/userassist.md) |
| `parse-registry shell-bags` | `UsrClass.dat`, `NTUSER.DAT` | [ShellBags](../artifacts/shellbags.md) |

## [SQLite ညွှန်ကြားချက်များ](sqlite.md) { #sqlite-commands }

| ညွှန်ကြားချက် | Input အထောက်အထား | အသေးစိတ် လမ်းညွှန် |
|---|---|---|
| `parse-sqlite activities-cache` | `ActivitiesCache.db` (၎င်း၏ `-wal` ဖိုင်နှင့်အတူ) | [Windows အချိန်လိုင်း](../artifacts/activities-cache.md) |
| `parse-sqlite notifications` | `wpndatabase.db` (၎င်း၏ `-wal` ဖိုင်နှင့်အတူ) | [Windows အသိပေးချက်များ](../artifacts/notifications.md) |
| `parse-sqlite browser` | `History`, `Cookies`, `Web Data`, `places.sqlite`, `cookies.sqlite`, `formhistory.sqlite` | [ဝဘ် ဘရောက်ဇာများ](../artifacts/browser.md) |
| `parse-sqlite capability-access` | `CapabilityAccessManager.db`, `CapabilityConsentStorage.db` (၎င်းတို့၏ `-wal` ဖိုင်များနှင့်အတူ) | [Capability Access Manager](../artifacts/capability-access.md) |
| `parse-sqlite event-transcript` | `EventTranscript.db` (၎င်း၏ `-wal` ဖိုင်နှင့်အတူ) | [Diagnostic ဒေတာ](../artifacts/event-transcript.md) |
| `parse-sqlite windows-search` | `Windows.db`, `Windows-gather.db` (Windows 11 22H2 နှင့် နောက်ပိုင်း) | [Windows Search အညွှန်း](../artifacts/windows-search.md) |

## Source အမျိုးအစားများနှင့် format ပြောင်းလဲမှုများ { #source-types-and-format-changes }

အုပ်စုများသည် Juntei လက်ရှိ ပံ့ပိုးထားသော format များကို ဖော်ပြသည်။ `parse-registry amcache` သည် `Amcache.hve` ကို
ဖတ်သည်။ ၎င်းသည် SQLite Amcache inventory ဒေတာဘေ့စ်များကို ပံ့ပိုးသည်ဟု မဆိုလိုပါ။ အခြား storage format အတွက် ပံ့ပိုးမှုကို
သီးခြားလွတ်လပ်စွာ ထပ်ထည့်နိုင်ရန် artifact parser crate များကို သီးခြားစီ ထားရှိသည်။

ယခင် flat parser အမည်များကို အထက်ပါ source-and-artifact path များဖြင့် အစားထိုးထားသည်။ ရှိပြီးသား parser option များကို
artifact အမည်နောက်တွင် ဆက်ထားပါ။ `auto-parse` နှင့် ရှိပြီးသား registry subcommand များသည် ၎င်းတို့၏ အမည်များကို
ဆက်လက် ထိန်းသိမ်းထားသည်။

## [Persistence Hunter](persistence-hunter.md) { #persistence-hunter }

`juntei persistence-hunter` သည် source format များစွာကို ဖြတ်ကျော်၍ ရှာဖွေသောကြောင့် ထိပ်တန်းအဆင့် ခွဲခြမ်းစိတ်ဖြာရေး
ညွှန်ကြားချက် ဖြစ်သည်။ ၎င်းသည် `parse-registry persistence` မှ ပြင်ဆင်မှု စာရင်းအပြည့်အစုံကို စစ်ဆေးမှု 131 ခု၊
allow/block အမျိုးအစားခွဲခြင်း၊ payload metadata၊ coverage နှင့် timestamp ချိတ်ဆက်စစ်ဆေးမှုတို့ဖြင့် ဖြည့်စွက်ပေးသည်။

## [Group Policy ခွဲခြမ်းစိတ်ဖြာခြင်း](gpo-analysis.md) { #group-policy-analysis }

`juntei gpo-analysis -f <NTDS.DIT> -o <DIR>` သည် domain controller ၏ database မှ Group Policy ကို offline ပြန်လည်တည်ဆောက်ပြီး SYSVOL နှင့် စုဆောင်းထားသော ကွန်ပျူတာများ ရရှိနိုင်ပါက ၎င်းတို့ကိုပါ အသုံးပြုသည်- GPO များနှင့် ၎င်းတို့၏ ပြောင်းလဲမှုများ၊ link များ၊ permission များနှင့် WMI filter များ၊ GPO တစ်ခုစီ သက်ရောက်သည့် account များ၊ ၎င်း၏ SYSVOL ဖိုင်တွဲရှိ setting များနှင့် ကွန်ပျူတာတစ်လုံးစီက apply လုပ်ခဲ့သည်ဟု ဖော်ပြသည့်အရာများ။

## [DPAPI](../artifacts/dpapi.md) { #dpapi }

`juntei parse-dpapi -d <DIR>` သည် DPAPI master key များ၊ CREDHIST၊ Credential Manager ဖိုင်များ၊ vault များ၊ Wi-Fi profile များနှင့် Chromium ဘရောက်ဇာများ၏ `Local State` ဖိုင်များရှိ key များကို ညွှန်ကြားချက်တစ်ခုတည်းဖြင့် အတူတကွ ဖတ်သည်။ ကာကွယ်ထားသော item တစ်ခုစီကို ဖွင့်ရန် ၎င်း၏ master key လိုအပ်သောကြောင့် ဖြစ်သည်။ Key material မပါလျှင် စာသားအတိုင်း သိမ်းထားသည့်အရာများနှင့် စုဆောင်းထားသော `DPAPI_SYSTEM` က ဖွင့်ပေးနိုင်သည့်အရာများကို ဖော်ပြသည်။ ကျန်အရာများကို `--password`၊ `--ntlm-hash`၊ `--pvk`၊ `--master-key` နှင့် `--dpapi-system` ဖြင့် ဖွင့်သည်။ Secret များကို `--reveal` ပါမှသာ ရေးသည်။

## [Event log များကို carve လုပ်ခြင်း](carve-evtx.md) { #event-log-carving }

`juntei carve-evtx -f <FILE> -o <RESULTS>` သည် log ကို clear လုပ်ပြီးနောက် သို့မဟုတ် ဖျက်ပြီးနောက် ကျန်ရှိနေသော event log chunk များကို disk image၊ free space၊ pagefile သို့မဟုတ် memory image မှ ပြန်လည်ရယူပြီး Hayabusa အတွက် channel တစ်ခုလျှင် `.evtx` log တစ်ခုစီ ရေးပေးသည်။ NTFS disk image များတွင် live log များ၏ chunk များကို ချန်လှပ်ပြီး ဖျက်ထားသော log များကို `$MFT` မှ ပြန်တည်ဆောက်သည်။

## [YARA စစ်ဆေးမှု](yara-scan.md) { #yara-scan }

`juntei yara-scan -d <EVIDENCE> -o <RESULTS>` သည် ပြန်လည်ရယူထားသော quarantine payload များနှင့် `$MFT` ၏ resident data အပါအဝင် စုဆောင်းထားသော ဖိုင်များကို YARA rule များဖြင့် စစ်ဆေးသည်။ မူလအားဖြင့် YARA Forge Core package ကို ဒေါင်းလုဒ်လုပ်သည်။ `--ruleset extended` သို့မဟုတ် `--ruleset full` ဖြင့် ပိုကျယ်ပြန့်သော package ကို ရွေးချယ်နိုင်ပြီး `--rules <FILE_OR_DIRECTORY>` ဖြင့် local rule များကို အသုံးပြု၍ အော့ဖ်လိုင်း စစ်ဆေးနိုင်သည်။ ဤစစ်ဆေးမှုသည် ရွေးချယ်နိုင်သော လုပ်ဆောင်ချက်ဖြစ်ပြီး `auto-parse` နှင့် သီးခြားဖြစ်သည်။

## ထိပ်တန်းအဆင့် အသုံးပြုပုံ { #top-level-usage }

```text
Usage: juntei <COMMAND>

Commands:
  auto-parse          Discover and parse Windows evidence
  carve-evtx          Carve event-log chunks from disk images and memory
  ese-recover         Write a recovered copy of a dirty ESE database (its transaction logs replayed)
  gpo-analysis        Reconstruct Group Policy from ntds.dit, SYSVOL and collected computers
  help                Print this message or the help of the given subcommand(s)
  mount               Mount a VHDX or E01 disk image read-only (FUSE)
  parse-dpapi         Parse and decrypt DPAPI master keys, credentials, vaults, Wi-Fi profiles and browser keys
  parse-ese           Parse ESE databases
  parse-file          Parse file artifacts
  parse-ntfs          Parse NTFS artifacts
  parse-registry      Parse registry hives
  parse-sqlite        Parse SQLite databases
  persistence-hunter  Hunt offline Windows persistence
  super-timeline      Build a forensic timeline (optionally sorted)
  yara-scan           Scan collected files with local or YARA Forge rules

Options:
  -h, --help     Print help
  -V, --version  Print version
```

Source စာမျက်နှာများသည် ညွှန်ကြားချက် အသုံးပြုပုံကို ပြန်လည်ဖော်ပြပြီး ဥပမာတိုများ ပေးသည်။ အထောက်အထား လမ်းညွှန်များသည်
အထောက်အထား၊ ထုတ်ယူမှု field များ၊ ကန့်သတ်ချက်များနှင့် စုံစမ်းစစ်ဆေးမှု ဗျူဟာကို ရှင်းပြသည်။
