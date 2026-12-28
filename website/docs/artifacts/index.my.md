# အထောက်အထား လမ်းညွှန် { #artifact-guide }

[**အုပ်စု 72 ခုရှိ မှုခင်းစစ်ဆေးရေး အထောက်အထား 295 မျိုး**](../overview/supported-evidence.md#individual-artifacts)

Windows သည် ဖိုင်စနစ်၊ registry၊ compatibility ဒေတာဘေ့စ်များ၊ user-interface မှတ်တမ်း၊ resource accounting နှင့်
လုံခြုံရေးထုတ်ကုန်များတွင် တစ်ခုနှင့်တစ်ခု ထပ်နေသော ခြေရာများကို ထိန်းသိမ်းထားသည်။ Juntei သည် ဤရင်းမြစ်များကို
ခွဲခြမ်းစိတ်ဖြာပေးသော်လည်း ရင်းမြစ်တစ်ခုစီ၏ အဓိပ္ပာယ်ကို စုံစမ်းစစ်ဆေးသူက ဆက်လက် အဓိပ္ပာယ်ဖော်ရမည် ဖြစ်သည်။

## မေးခွန်းအလိုက် အထောက်အထားကို ရွေးချယ်ပါ { #choose-an-artifact-by-question }

| စုံစမ်းစစ်ဆေးရေး မေးခွန်း | ဤနေရာမှ စတင်ပါ | အတည်ပြုရန် |
|---|---|---|
| ဤကွန်ပျူတာသို့ စက်ဖွင့်ချိန်တွင် အလုပ်လုပ်မည့် စခရစ်ကို မည်သည့်မူဝါဒမှ ပေးပို့ခဲ့နိုင်သနည်း။ | [Registry ရှိ အုပ်စုမူဝါဒ အခြေအနေ](group-policy.md#registry) | [အုပ်စုမူဝါဒဖိုင်များ](group-policy.md#files), [Prefetch](prefetch.md) |
| မည်သည့် PowerShell command စာကြောင်းများကို သိမ်းထားသနည်း။ | [PowerShell မှတ်တမ်း](powershell-history.md) | PowerShell event log၊ process telemetry၊ Prefetch |
| PowerShell session တစ်ခုက ဘာကို run ခဲ့ပြီး ဘာကို ပြသခဲ့သနည်း။ | [PowerShell transcript ဖိုင်များ](powershell-transcripts.md) | [PowerShell မှတ်တမ်း](powershell-history.md)၊ PowerShell event log၊ process telemetry |
| Git Bash၊ WSL distribution တစ်ခု သို့မဟုတ် Python နှင့် Node.js prompt များတွင် ဘာကို ရိုက်ထည့်ခဲ့သနည်း။ | [Unix shell နှင့် REPL မှတ်တမ်း](shell-history.md) | [PowerShell မှတ်တမ်း](powershell-history.md)၊ process ဖန်တီးမှု event များ၊ [Prefetch](prefetch.md)၊ `$MFT` နှင့် USN ဂျာနယ် |
| ဤ executable ကို run ခဲ့သလား။ | [Prefetch](prefetch.md) | [ShimCache](shimcache.md)၊ [SRUM](srum.md)၊ event log များ |
| Windows 11 ပေါ်တွင် အသုံးပြုသူက ပရိုဂရမ်တစ်ခုကို နောက်ဆုံး မည်သည့်အချိန်တွင် စတင်ဖွင့်ခဲ့ပြီး ၎င်း crash ဖြစ်ခဲ့သလား။ | [ပရိုဂရမ် ကိုက်ညီမှု အကူ မှတ်တမ်းများ](pca.md) | [Amcache](amcache.md)၊ [Prefetch](prefetch.md)၊ [BAM](bam.md) |
| အကောင့်တစ်ခုစီဖြင့် မည်သည့် .NET Framework ပရိုဂရမ်များ run ခဲ့ပြီး ၎င်းတို့က မည်သည့် library များကို load လုပ်ခဲ့သနည်း။ | [.NET CLR အသုံးပြုမှု မှတ်တမ်းများ](clr-usage-logs.md) | [Prefetch](prefetch.md)၊ [Amcache](amcache.md)၊ process ဖန်တီးမှု event များ၊ `$MFT` နှင့် USN ဂျာနယ် |
| ဤဖိုင် တစ်ချိန်ချိန်တွင် တည်ရှိခဲ့သလား။ | [Amcache](amcache.md)၊ [$MFT](mft.md) | [USN ဂျာနယ်](usn-journal.md)၊ [$I30](i30.md)၊ [Windows Search အညွှန်း](windows-search.md)၊ ShimCache |
| ဤကွန်ပျူတာပေါ်တွင် မည်သည့် ဖိုင်များ၊ e-mail များနှင့် စာမျက်နှာများ ရှိခဲ့ပြီး စာရွက်စာတမ်းတစ်ခုတွင် မည်သည့်အရာ ပါခဲ့သနည်း။ | [Windows Search အညွှန်း](windows-search.md) | [$MFT](mft.md)၊ [USN ဂျာနယ်](usn-journal.md)၊ [Outlook](outlook.md)၊ [ဝဘ် ဘရောက်ဇာများ](browser.md) |
| အသုံးပြုသူ ကြည့်ရှုခဲ့သော ပုံများ၊ ဗီဒီယိုများနှင့် စာရွက်စာတမ်းများသည် ဖျက်ပြီးနောက်တွင်ပင် မည်သို့ ပုံပေါ်ခဲ့သနည်း။ | [Thumbnail ကက်ရှ်](thumbcache.md) | [Windows Search အညွှန်း](windows-search.md)၊ [အမှိုက်ပုံး (Recycle Bin)](recycle-bin.md)၊ [$MFT](mft.md)၊ [USN ဂျာနယ်](usn-journal.md) |
| ဖိုင်တစ်ခုကို မည်သည့်အချိန်တွင် ဖန်တီး၊ အမည်ပြောင်း သို့မဟုတ် ဖျက်ခဲ့သနည်း။ | [USN ဂျာနယ်](usn-journal.md) | [$MFT](mft.md)၊ [$I30](i30.md)၊ Defender quarantine |
| အသုံးပြုသူက မည်သည့်အရာကို Recycle Bin ထဲသို့ မည်သည့်အချိန်တွင် ဖျက်ခဲ့သနည်း။ | [အမှိုက်ပုံး (Recycle Bin)](recycle-bin.md) | [USN ဂျာနယ်](usn-journal.md)၊ [$MFT](mft.md)၊ [LNK](lnk.md)၊ [Jump Lists](jump-lists.md) |
| Metadata ပြောင်းလဲမှုမတိုင်မီ မည်သည့်အမည် သို့မဟုတ် timestamp ရှိခဲ့သနည်း။ | [$LogFile](logfile.md) | [$MFT](mft.md)၊ [USN ဂျာနယ်](usn-journal.md)၊ [$I30](i30.md) |
| ဖိုင်တစ်ခုကို မည်သူပိုင်ဆိုင်ပြီး မည်သူ ပြောင်းလဲနိုင်သနည်း။ | [$MFT](mft.md) နှင့်အတူ [$Secure:$SDS](secure-sds.md) | [SAM](sam.md)၊ Security event log များ |
| ဖြတ်လမ်း သို့မဟုတ် Prefetch ဖိုင်၏ ပစ်မှတ်သည် မည်သည့် volume ပေါ်တွင် ရှိခဲ့သနည်း။ | [$Boot](boot.md) | [LNK](lnk.md)၊ [Prefetch](prefetch.md)၊ [USB စက်ပစ္စည်းများ](usb.md) |
| အသုံးပြုသူက မည်သည့်အရာကို ဖွင့်ခဲ့သနည်း။ | [Jump Lists](jump-lists.md)၊ [LNK](lnk.md)၊ [RecentDocs](recentdocs.md) | [Windows အချိန်လိုင်း](activities-cache.md)၊ SRUM၊ Prefetch |
| Notepad တွင် ဘာကို ရိုက်ထည့်ပြီး ဘယ်တော့မှ မသိမ်းခဲ့သနည်း၊ ၎င်းတွင် မည်သည့် ဖိုင်များကို ဖွင့်ထားခဲ့သနည်း။ | [Notepad tab များ](notepad-tabs.md) | [Jump Lists](jump-lists.md)၊ [LNK](lnk.md)၊ [RecentDocs](recentdocs.md)၊ `$MFT` နှင့် USN ဂျာနယ် |
| အသုံးပြုသူက မည်သည့် program များနှင့် ဖိုင်များကို ဖွင့်ခဲ့ပြီး program များကို မည်မျှ ကြာကြာ အသုံးပြုခဲ့သနည်း။ | [Windows အချိန်လိုင်း](activities-cache.md) | [Prefetch](prefetch.md)၊ [UserAssist](userassist.md)၊ [Jump Lists](jump-lists.md)၊ [LNK](lnk.md) |
| မည်သည့် program များက camera၊ microphone သို့မဟုတ် တည်နေရာကို မည်သည့်အချိန်တွင် အသုံးပြုခဲ့သနည်း။ | [Capability Access Manager](capability-access.md) | [Prefetch](prefetch.md)၊ [Amcache](amcache.md)၊ [BAM](bam.md)၊ process ဖန်တီးမှု event များ |
| အသုံးပြုခဲ့သော app များ၊ device များနှင့် စာမျက်နှာများအကြောင်း Windows ၏ diagnostic ဒေတာက ဘာကို မှတ်တမ်းတင်ခဲ့သနည်း။ | [Diagnostic ဒေတာ](event-transcript.md) | [ဝဘ် ဘရောက်ဇာများ](browser.md)၊ [Windows အချိန်လိုင်း](activities-cache.md)၊ [SRUM](srum.md)၊ event log များ |
| ပရိုဂရမ်တစ်ခုက ဒေတာ ပမာဏများစွာ လွှဲပြောင်းခဲ့သလား။ | [SRUM](srum.md) | Firewall၊ proxy၊ DNS၊ packet သို့မဟုတ် EDR telemetry |
| အသုံးပြုသူက မည်သည့် website များကို ကြည့်ရှုခဲ့ပြီး မည်သည့်အရာများကို download လုပ်ခဲ့သနည်း။ | [ဝဘ် ဘရောက်ဇာများ](browser.md)၊ [Internet Explorer နှင့် legacy Edge](webcache.md) | Proxy နှင့် DNS log များ၊ `$MFT` နှင့် USN Journal၊ Defender၊ SRUM |
| Firewall က မည်သည့် connection များကို ခွင့်ပြုခဲ့သနည်း သို့မဟုတ် ပိတ်ဆို့ခဲ့သနည်း၊ ၎င်းတို့သည် မည်သည့် address များမှ မည်သည့် port များသို့ ဖြစ်သနည်း။ | [Windows Firewall မှတ်တမ်းများ](firewall.md) | Security 5156 နှင့် 5157 event များ၊ [SRUM](srum.md)၊ [ကွန်ရက်များ](networks.md)၊ proxy၊ DNS နှင့် အဝေးရှိ ကွန်ပျူတာများ၏ log များ |
| `certutil` သို့မဟုတ် Windows က URL မှတစ်ဆင့် မည်သည့်အရာကို download လုပ်ခဲ့ပြီး ထိုဖိုင်သည် cache ထဲတွင် ရှိနေဆဲလား။ | [CryptnetUrlCache](cryptnet-url-cache.md) | [Prefetch](prefetch.md)၊ process ဖန်တီးမှု event များ၊ proxy နှင့် DNS log များ၊ `$MFT` နှင့် USN Journal |
| program တစ်ခုက BITS ဖြင့် download သို့မဟုတ် upload လုပ်ရန် မည်သည့်အရာကို တန်းစီထားခဲ့ပြီး job ပြီးဆုံးသည့်အခါ မည်သည့်အရာ run မည်နည်း။ | [BITS job များ](bits.md) | BITS-Client event log၊ process ဖန်တီးမှု event များ၊ [Prefetch](prefetch.md)၊ `$MFT` နှင့် USN Journal၊ proxy log များ |
| အသုံးပြုသူက မည်သူနှင့် e-mail အပြန်အလှန် ပေးပို့ခဲ့ပြီး မည်သည့်အရာများကို ပူးတွဲထားခဲ့သနည်း။ | [Outlook](outlook.md) | Mail server နှင့် gateway log များ၊ `$MFT` နှင့် USN Journal၊ Defender၊ LNK နှင့် Jump Lists |
| မည်သည့် app များက notification များ ပြခဲ့ပြီး message၊ alert နှင့် reminder များတွင် မည်သို့ ရေးထားသနည်း။ | [Windows အသိပေးချက်များ](notifications.md) | App များ၏ ကိုယ်ပိုင် ဒေတာ၊ [SRUM](srum.md)၊ [Outlook](outlook.md)၊ [ဝဘ် ဘရောက်ဇာများ](browser.md) |
| မည်သည့် ဝဘ်တောင်းဆိုချက်များ IIS သို့ ရောက်ပြီး မည်သည်တို့ကို HTTP.sys က ငြင်းပယ်ခဲ့သနည်း။ | [IIS W3C နှင့် HTTPERR လော့ဂ်များ](../commands/execution.md#parse-file-iis) | ဝဘ်အက်ပ် လော့ဂ်များနှင့် ပရိုဆက်စ်ဖန်တီးသည့် ဖြစ်ရပ်များ |
| မည်သည့် ဝဘ်တောင်းဆိုချက်များ Apache၊ Nginx သို့မဟုတ် Tomcat server သို့ ရောက်ခဲ့ပြီး တိုက်ခိုက်မှုနှင့် တူသော တောင်းဆိုချက် ရှိခဲ့သလား။ | [ဝဘ် ဝင်ရောက်မှု မှတ်တမ်းများ](web-access-logs.md) | ဝဘ်အက်ပ် လော့ဂ်များ၊ web root ထဲရှိ ဖိုင်များ (`$MFT` နှင့် USN Journal)၊ ပရိုဆက်စ်ဖန်တီးသည့် ဖြစ်ရပ်များ |
| ဤ server ကို မည်သည့် client များနှင့် account များက မည်သည့်နေ့များတွင် အသုံးပြုခဲ့သနည်း။ | [အသုံးပြုသူ ဝင်ရောက်မှု မှတ်တမ်း (UAL)](ual.md) | Security event log များ၊ SMB နှင့် RDP log များ၊ firewall log များ |
| AnyDesk၊ TeamViewer၊ Splashtop၊ RustDesk၊ Atera သို့မဟုတ် ScreenConnect ဖြင့် မည်သူ ချိတ်ဆက်ခဲ့သနည်း၊ မည်သည့်နေရာမှနည်း၊ ဘာကို လွှဲပြောင်းခဲ့သနည်း သို့မဟုတ် run ခဲ့သနည်း။ | [အဝေးမှ ဝင်ရောက်သည့် ကိရိယာ မှတ်တမ်းများ](remote-access-logs.md) | Service ဖန်တီးမှုနှင့် logon event များ၊ [Prefetch](prefetch.md)၊ [Amcache](amcache.md)၊ firewall နှင့် proxy log များ |
| အသုံးပြုသူက Remote Desktop ဖြင့် ရောက်ရှိခဲ့သော ကွန်ပျူတာများပေါ်တွင် မည်သည့်အရာများကို မြင်ခဲ့သနည်း။ | [RDP ဘစ်မက် ကက်ရှ်](rdp-cache.md) | [အဝေးမှ ဝင်ရောက်မှု (အသုံးပြုသူဘက်)](remote-access.md)၊ [Jump Lists](jump-lists.md)၊ အဝေးရှိ ကွန်ပျူတာများ၏ logon event များနှင့် [UAL](ual.md) |
| မည်သည့် domain account များကို ဖန်တီးခဲ့သနည်း၊ ဖျက်ခဲ့သနည်း သို့မဟုတ် privileged group များထဲသို့ ထည့်ခဲ့သနည်း၊ မည်သည့် account များက delegate လုပ်နိုင်သနည်း။ | [Active Directory အကောင့်များ](ntds.md) | Domain controller များ၏ Security event log များ (4720၊ 4726၊ 4728၊ 4732၊ 4756)၊ [Active Directory ရှိ Group Policy](group-policy-ad.md) |
| GPO တစ်ခုသည် task များ၊ script များ သို့မဟုတ် administrator များကို ကွန်ပျူတာများစွာသို့ ဖြန့်ခဲ့သလား၊ မည်သည့် ကွန်ပျူတာများသို့နည်း။ | [Active Directory ရှိ Group Policy](group-policy-ad.md) | ကွန်ပျူတာများ၏ Group Policy event log များ၊ [Task Scheduler cache](taskcache.md)၊ [ဝန်ဆောင်မှုများ](services.md)၊ [SAM](sam.md) |
| အမြဲတမ်းဝင်ရောက်နိုင်မှု (persistence) ကို ပြင်ဆင်ထားခဲ့သလား။ | [ဝန်ဆောင်မှုများ](services.md)၊ [TaskCache](taskcache.md)၊ [Registry](registry.md) | Event log များ၊ Prefetch၊ `$MFT` |
| မည်သည့် scheduled task များကို မှတ်ပုံတင်ထားပြီး ၎င်းတို့သည် ဘာကို run သနည်း၊ မည်သည့် account ဖြင့် မည်သည့်အချိန်တွင် စတင်သနည်း။ `.job` task တစ်ခုကို နောက်ဆုံး မည်သည့်အချိန်တွင် run ခဲ့သနည်း။ | [Scheduled task ဖိုင်များ](scheduled-tasks.md) | [TaskCache](taskcache.md)၊ Task Scheduler နှင့် Security event log များ၊ [Prefetch](prefetch.md) |
| မည်သည့်ဖြစ်ရပ်ကြောင့် သိမ်းထားသည့် command သို့မဟုတ် script စတင်မည်နည်း။ မည်သည်ကို လုပ်ဆောင်မည်နည်း။ | [WMI သိုလှောင်ရုံ](wmi-repository.md) | WMI-Activity, Sysmon 19–21, Security 4688 |
| Defender က မည်သည့်အရာကို detect လုပ်ခဲ့ပြီး ၎င်းအပေါ် မည်သို့ ဆောင်ရွက်ခဲ့သနည်း။ | [Defender ရှာဖွေတွေ့ရှိမှု မှတ်တမ်း](defender-history.md) | [Defender သီးခြားခွဲထားသော ဒေတာ](defender-quarantine.md)၊ event log များ |
| Defender က မည်သည့် program များကို scan လုပ်ခဲ့ပြီး မည်သည့် command line များနှင့် ဖိုင်များကို ဖော်ပြခဲ့သနည်း။ | [Defender ကာကွယ်မှု မှတ်တမ်းများ](defender-logs.md) | [Defender ရှာဖွေတွေ့ရှိမှု မှတ်တမ်း](defender-history.md)၊ [Prefetch](prefetch.md)၊ event log များ |
| Defender က မည်သည့်အရာကို ဖယ်ရှားခဲ့သနည်း။ | [Defender သီးခြားခွဲထားသော ဒေတာ](defender-quarantine.md) | Event log များ၊ `$MFT`၊ USN Journal |
| Local အကောင့်များကို ထပ်ထည့်ခဲ့ သို့မဟုတ် ပြောင်းလဲခဲ့သလား။ | [SAM](sam.md) | Security event log များနှင့် registry transaction မှတ်တမ်း |
| အသုံးပြုသူတစ်ဦးသည် မည်သည့် server နှင့် site များအတွက် မည်သည့် credential များကို သိမ်းထားခဲ့သနည်း။ ကွန်ပျူတာသည် မည်သည့် Wi-Fi ကွန်ရက်များကို သိခဲ့သနည်း။ | [DPAPI credential များနှင့် key များ](dpapi.md) | Logon event များ (4624 နှင့် explicit credential ဖြင့် 4648)၊ [အဝေးမှ ဝင်ရောက်မှု (အသုံးပြုသူဘက်)](remote-access.md)၊ [ကွန်ရက်များ](networks.md)၊ [LSA လျှို့ဝှက်ဒေတာ](lsa-secrets.md) |
| CA ထံမှ မည်သူက certificate ရခဲ့ပြီး မည်သည့် identity အတွက်နည်း။ ၎င်းဖြင့် အခြားသူအဖြစ် logon ဝင်နိုင်သလား။ | [AD CS Certification Authority ဒေတာဘေ့စ်](certlog.md) | Domain controller များ၏ Security log များ (certificate field များပါသော event 4768)၊ CA audit event များ၊ [UAL](ual.md) |

## Field များမတိုင်မီ သတိပေးချက်များကို ဖတ်ပါ { #read-warnings-before-fields }

အထောက်အထား စာမျက်နှာတိုင်းသည် တူညီသော အစီအစဉ်ကို လိုက်နာသည်-

1. **၎င်း ဆိုသည်မှာ** နှင့် ၎င်းက ဖြေဆိုနိုင်သော မေးခွန်းများ။
2. **၎င်းကို ရှာဖွေရမည့်နေရာ** နှင့် စုဆောင်းခြင်းက ၎င်းကို မည်သို့ သက်ရောက်သည်။
3. **၎င်းက သက်သေပြသည့်အရာ—နှင့် သက်သေမပြသည့်အရာ။**
4. Juntei ဖြင့် **၎င်းကို ခွဲခြမ်းစိတ်ဖြာပုံ**။
5. **ထုတ်ယူမှု field တိုင်းကို ဖတ်ရှုပုံ**။
6. လွတ်လပ်သော အထောက်အထားများနှင့် **၎င်းကို ချိတ်ဆက်စစ်ဆေးပုံ**။
7. အနိမ့်ပိုင်းအဆင့် သုတေသနအတွက် **နောက်ထပ် အသေးစိတ်များ**။

!!! danger "ပုံမှန်မဟုတ်သော မှတ်တမ်းများကို အန္တရာယ်ရှိသည့် လုပ်ဆောင်မှု၏ သက်သေအဖြစ် မသတ်မှတ်ပါနှင့်"
    Juntei သည် ဆန်းစစ်သူက အဓိပ္ပာယ်ဖော်ရန် သက်သေများကို ခွဲခြမ်းဖတ်ရှုသည်။ Persistence Hunter စစ်ဆေးမှုများကို ဆက်လက်အသုံးပြုနိုင်သော်လည်း သတ်မှတ်ထားသော startup entry သည် တရားဝင် စီမံခန့်ခွဲမှု၏ အစိတ်အပိုင်းလည်း ဖြစ်နိုင်သည်။ အန္တရာယ်ရှိသည်ဟု မဆုံးဖြတ်မီ တွေ့ရှိချက်များကို အခြေအနေနှင့် သီးခြားသက်သေများဖြင့် ဆက်စပ်စစ်ဆေးပါ။
