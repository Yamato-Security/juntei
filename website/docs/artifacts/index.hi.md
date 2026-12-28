# आर्टिफ़ैक्ट मार्गदर्शिका { #artifact-guide }

[**72 समूहों में 295 अलग-अलग आर्टिफ़ैक्ट**](../overview/supported-evidence.md#individual-artifacts)

Windows file system, registry, compatibility databases,
user-interface history, resource accounting और सुरक्षा उत्पादों में एक-दूसरे से जुड़े (overlapping) निशान सुरक्षित रखता है। Juntei इन स्रोतों को parse करता है,
लेकिन जाँचकर्ता को फिर भी यह व्याख्या करनी होती है कि हर स्रोत का अर्थ क्या है।

## प्रश्न के आधार पर आर्टिफ़ैक्ट चुनें { #choose-an-artifact-by-question }

| जाँच का प्रश्न | यहाँ से शुरू करें | इनसे पुष्टि करें |
|---|---|---|
| इस कंप्यूटर पर स्टार्टअप स्क्रिप्ट किस नीति से आई हो सकती है? | [रजिस्ट्री में समूह नीति की स्थिति](group-policy.md#registry) | [समूह नीति की फ़ाइलें](group-policy.md#files), [Prefetch](prefetch.md) |
| कौन-सी PowerShell कमांड लाइनें सहेजी गई थीं? | [PowerShell इतिहास](powershell-history.md) | PowerShell इवेंट लॉग, प्रोसेस टेलीमेट्री, Prefetch |
| किसी PowerShell session ने क्या चलाया, और उसने क्या दिखाया? | [PowerShell ट्रांसक्रिप्ट](powershell-transcripts.md) | [PowerShell इतिहास](powershell-history.md), PowerShell इवेंट लॉग, प्रोसेस टेलीमेट्री |
| Git Bash, किसी WSL distribution या Python और Node.js के prompts में क्या टाइप किया गया? | [Unix शेल और REPL इतिहास](shell-history.md) | [PowerShell इतिहास](powershell-history.md), process creation events, [Prefetch](prefetch.md), `$MFT` और USN जर्नल |
| क्या यह executable चला? | [Prefetch](prefetch.md) | [ShimCache](shimcache.md), [SRUM](srum.md), event logs |
| Windows 11 पर उपयोगकर्ता ने किसी program को आख़िरी बार कब launch किया, और क्या वह crash हुआ? | [प्रोग्राम संगतता सहायक लॉग](pca.md) | [Amcache](amcache.md), [Prefetch](prefetch.md), [BAM](bam.md) |
| हर account के रूप में कौन-से .NET Framework programs चले, और उन्होंने कौन-सी libraries load कीं? | [.NET CLR उपयोग लॉग](clr-usage-logs.md) | [Prefetch](prefetch.md), [Amcache](amcache.md), process creation events, `$MFT` और USN जर्नल |
| क्या यह फ़ाइल कभी मौजूद थी? | [Amcache](amcache.md), [$MFT](mft.md) | [USN जर्नल](usn-journal.md), [$I30](i30.md), [Windows Search इंडेक्स](windows-search.md), ShimCache |
| इस computer पर कौन सी फ़ाइलें, e-mails और pages थे, और किसी document में क्या लिखा था? | [Windows Search इंडेक्स](windows-search.md) | [$MFT](mft.md), [USN जर्नल](usn-journal.md), [Outlook](outlook.md), [वेब ब्राउज़र](browser.md) |
| उपयोगकर्ता ने जो pictures, videos और documents browse किए, वे कैसे दिखते थे, भले ही वे delete हो चुके हों? | [थंबनेल कैश](thumbcache.md) | [Windows Search इंडेक्स](windows-search.md), [रीसायकल बिन](recycle-bin.md), [$MFT](mft.md), [USN जर्नल](usn-journal.md) |
| कोई फ़ाइल कब बनाई गई, rename की गई या हटाई गई? | [USN जर्नल](usn-journal.md) | [$MFT](mft.md), [$I30](i30.md), Defender क्वारंटीन |
| उपयोगकर्ता ने रीसायकल बिन में क्या delete किया, और कब? | [रीसायकल बिन](recycle-bin.md) | [USN जर्नल](usn-journal.md), [$MFT](mft.md), [LNK](lnk.md), [Jump Lists](jump-lists.md) |
| Metadata बदलाव से पहले कौन-सा नाम या timestamp मौजूद था? | [$LogFile](logfile.md) | [$MFT](mft.md), [USN जर्नल](usn-journal.md), [$I30](i30.md) |
| किसी फ़ाइल का owner कौन है, और उसे कौन बदल सकता है? | [$MFT](mft.md) के साथ [$Secure:$SDS](secure-sds.md) | [SAM](sam.md), Security event logs |
| किसी शॉर्टकट या Prefetch फ़ाइल का target किस volume पर था? | [$Boot](boot.md) | [LNK](lnk.md), [Prefetch](prefetch.md), [USB डिवाइस](usb.md) |
| उपयोगकर्ता ने क्या खोला? | [Jump Lists](jump-lists.md), [LNK](lnk.md), [RecentDocs](recentdocs.md) | [Windows टाइमलाइन](activities-cache.md), SRUM, Prefetch |
| Notepad में क्या टाइप किया गया जो कभी सहेजा नहीं गया, और उसमें कौन-सी files खुली थीं? | [Notepad टैब](notepad-tabs.md) | [Jump Lists](jump-lists.md), [LNK](lnk.md), [RecentDocs](recentdocs.md), `$MFT` और USN Journal |
| उपयोगकर्ता ने कौन-से programs और files खोले, और programs कितनी देर उपयोग में रहे? | [Windows टाइमलाइन](activities-cache.md) | [Prefetch](prefetch.md), [UserAssist](userassist.md), [Jump Lists](jump-lists.md), [LNK](lnk.md) |
| किन programs ने camera, microphone या location का उपयोग किया, और कब? | [Capability Access Manager](capability-access.md) | [Prefetch](prefetch.md), [Amcache](amcache.md), [BAM](bam.md), process creation events |
| Windows के डायग्नोस्टिक डेटा ने उपयोग किए गए apps, devices और pages के बारे में क्या दर्ज किया? | [डायग्नोस्टिक डेटा](event-transcript.md) | [वेब ब्राउज़र](browser.md), [Windows टाइमलाइन](activities-cache.md), [SRUM](srum.md), event logs |
| क्या किसी प्रोग्राम ने बड़ी मात्रा में data transfer किया? | [SRUM](srum.md) | Firewall, proxy, DNS, packet या EDR telemetry |
| उपयोगकर्ता ने किन websites पर visit किया, और क्या download किया? | [वेब ब्राउज़र](browser.md), [Internet Explorer और लेगेसी Edge](webcache.md) | Proxy और DNS logs, `$MFT` और USN Journal, Defender, SRUM |
| Firewall ने कौन-से connections allow या block किए, किन addresses से और किन ports पर? | [Windows फ़ायरवॉल लॉग](firewall.md) | Security 5156 और 5157 events, [SRUM](srum.md), [नेटवर्क](networks.md), proxy, DNS और remote computers के logs |
| `certutil` या Windows ने URL से क्या download किया, और क्या वह file अब भी cache में है? | [CryptnetUrlCache](cryptnet-url-cache.md) | [Prefetch](prefetch.md), process creation events, proxy और DNS logs, `$MFT` और USN Journal |
| किसी program ने BITS से download या upload के लिए क्या queue किया, और job ख़त्म होने पर क्या चलता है? | [BITS जॉब्स](bits.md) | BITS-Client event log, process creation events, [Prefetch](prefetch.md), `$MFT` और USN Journal, proxy logs |
| उपयोगकर्ता ने किसके साथ e-mail का आदान-प्रदान किया, और उनके साथ क्या attach था? | [Outlook](outlook.md) | Mail server और gateway logs, `$MFT` और USN Journal, Defender, LNK और Jump Lists |
| किन apps ने notifications दिखाए, और messages, alerts और reminders में क्या लिखा था? | [Windows सूचनाएँ](notifications.md) | Apps का अपना data, [SRUM](srum.md), [Outlook](outlook.md), [वेब ब्राउज़र](browser.md) |
| कौन से वेब अनुरोध IIS तक पहुँचे और किन्हें HTTP.sys ने अस्वीकार किया? | [IIS W3C और HTTPERR लॉग](../commands/execution.md#parse-file-iis) | वेब ऐप्लिकेशन लॉग और प्रोसेस बनाने के इवेंट |
| कौन से अनुरोध Apache, Nginx या Tomcat सर्वर तक पहुँचे, और क्या उनमें से कोई हमले जैसा दिखा? | [वेब एक्सेस लॉग](web-access-logs.md) | वेब ऐप्लिकेशन लॉग, वेब रूट की फ़ाइलें (`$MFT` और USN Journal), प्रोसेस बनाने के इवेंट |
| किन clients और accounts ने इस server का उपयोग किया, और किन दिनों में? | [उपयोगकर्ता एक्सेस लॉगिंग (UAL)](ual.md) | Security event logs, SMB और RDP logs, firewall logs |
| AnyDesk, TeamViewer, Splashtop, RustDesk, Atera या ScreenConnect से किसने connect किया, कहाँ से, और क्या transfer किया या चलाया? | [रिमोट एक्सेस टूल लॉग](remote-access-logs.md) | Service creation और logon events, [Prefetch](prefetch.md), [Amcache](amcache.md), firewall और proxy logs |
| उपयोगकर्ता ने Remote Desktop से जिन computers तक पहुँच बनाई, उन पर उसने क्या देखा? | [RDP बिटमैप कैश](rdp-cache.md) | [रिमोट एक्सेस (उपयोगकर्ता पक्ष)](remote-access.md), [Jump Lists](jump-lists.md), remote computers के logon events और [UAL](ual.md) |
| कौन-से domain accounts बनाए गए, हटाए गए या privileged groups में जोड़े गए, और कौन-से delegate कर सकते हैं? | [Active Directory खाते](ntds.md) | Domain controllers के Security event logs (4720, 4726, 4728, 4732, 4756), [Active Directory में समूह नीति](group-policy-ad.md) |
| क्या किसी GPO ने कई computers पर tasks, scripts या administrators भेजे, और किन computers पर? | [Active Directory में समूह नीति](group-policy-ad.md) | Computers के समूह नीति event logs, [टास्क शेड्यूलर कैश](taskcache.md), [सेवाएँ](services.md), [SAM](sam.md) |
| क्या persistence configure किया गया था? | [सेवाएँ](services.md), [TaskCache](taskcache.md), [रेजिस्ट्री](registry.md) | Event logs, Prefetch, `$MFT` |
| कौन-से scheduled tasks register हैं, वे क्या चलाते हैं, किस account से और कब शुरू होते हैं? कोई `.job` task आखिरी बार कब चला? | [शेड्यूल्ड टास्क फ़ाइलें](scheduled-tasks.md) | [TaskCache](taskcache.md), Task Scheduler और Security event logs, [Prefetch](prefetch.md) |
| किस घटना पर सहेजा गया कमांड या स्क्रिप्ट चलेगा और वह क्या करेगा? | [WMI रिपॉज़िटरी](wmi-repository.md) | WMI-Activity, Sysmon 19–21, Security 4688 |
| Defender ने क्या detect किया, और उसके बारे में क्या किया? | [Defender पहचान इतिहास](defender-history.md) | [Defender क्वारंटीन](defender-quarantine.md), event logs |
| Defender ने किन programs को scan किया, और उसने कौन-सी command lines और files report कीं? | [Defender सुरक्षा लॉग](defender-logs.md) | [Defender पहचान इतिहास](defender-history.md), [Prefetch](prefetch.md), event logs |
| Defender ने क्या हटाया? | [Defender क्वारंटीन](defender-quarantine.md) | Event logs, `$MFT`, USN Journal |
| क्या local accounts जोड़े या बदले गए? | [SAM](sam.md) | Security event logs और registry transaction history |
| किसी उपयोगकर्ता ने किन servers और sites के लिए कौन-से credentials save किए, और computer किन Wi-Fi networks को जानता था? | [DPAPI क्रेडेंशियल और कुंजियाँ](dpapi.md) | Logon events (4624, और explicit credentials वाला 4648), [रिमोट एक्सेस (उपयोगकर्ता पक्ष)](remote-access.md), [नेटवर्क](networks.md), [LSA सीक्रेट](lsa-secrets.md) |
| CA से किसे certificate मिला, और किस identity के लिए? क्या उससे किसी और के रूप में log on किया जा सकता है? | [AD CS प्रमाणन प्राधिकरण डेटाबेस](certlog.md) | Domain controllers के Security logs (certificate fields वाला event 4768), CA audit events, [UAL](ual.md) |

## Fields से पहले चेतावनियाँ पढ़ें { #read-warnings-before-fields }

हर आर्टिफ़ैक्ट पेज एक ही क्रम का पालन करता है:

1. **यह क्या है** और यह किन प्रश्नों का उत्तर दे सकता है।
2. **इसे कहाँ पाएँ** और संग्रह इसे कैसे प्रभावित करता है।
3. **यह क्या सिद्ध करता है—और क्या सिद्ध नहीं करता।**
4. Juntei से **इसे कैसे parse करें**।
5. **हर आउटपुट field को कैसे पढ़ें।**
6. स्वतंत्र साक्ष्य से **इसे कैसे correlate करें**।
7. Low-level शोध के लिए **अधिक जानकारी**।

!!! danger "असामान्य रिकॉर्ड को दुर्भावनापूर्ण गतिविधि का प्रमाण न मानें"
    Juntei विश्लेषक द्वारा व्याख्या किए जाने वाले साक्ष्य पार्स करता है। Persistence Hunter की जाँच उपलब्ध रहती हैं, लेकिन कॉन्फ़िगर की गई स्टार्टअप प्रविष्टि वैध प्रशासन का हिस्सा भी हो सकती है। दुर्भावनापूर्ण होने का निर्णय लेने से पहले संदर्भ और स्वतंत्र साक्ष्य से अवलोकनों की पुष्टि करें।
