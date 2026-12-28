# संग्रहीत डेटा का स्वचालित विश्लेषण { #automatic-collection-parsing }

`auto-parse` कई computers के Windows triage संग्रह को एक संरचित विश्लेषण directory में बदलने का
सबसे तेज़ तरीका है। इसे evidence root और एक नई output directory दें। यह संग्रहीत systems को खोजता है,
उनके computer names की पहचान करता है, और हर संगत Juntei parser को समानांतर रूप से चलाता है।

```bash
juntei auto-parse -d <EVIDENCE> -o <OUTPUT>
```

Default आउटपुट CSV है। उन CSV परिणामों को रखते हुए `jq` या SIEM import के लिए एक JSONL timeline
जोड़ें:

```bash
juntei auto-parse -d <EVIDENCE> -o <OUTPUT> -j <OUTPUT>/timeline.jsonl
```

!!! warning "Output और evidence trees को अलग रखें"
    Juntei ऐसी output directory को अस्वीकार करता है जो `<EVIDENCE>` के अंदर हो या जिसमें `<EVIDENCE>` हो। यह
    उत्पन्न डेटा को फिर से साक्ष्य के रूप में खोजे जाने से रोकता है और `--clobber` को source संग्रह की
    files को छूने से रोकता है।

## VHDX डिस्क इमेज { #vhdx-disk-images }

VHDX, E01 और Ex01 इमेज के NTFS वॉल्यूम पर Juntei स्थानीय Windows Overlay Filter (WOF) फ़ाइलें खंडों में पढ़ता है (XPRESS4K, XPRESS8K, XPRESS16K और LZX)। यह डीकंप्रेस की गई सामग्री की जाँच करता है, ऐप चलाने वाले उपनामों और डायरेक्टरी जंक्शन को छोड़ता है और जो फ़ाइलें पढ़ी नहीं जा सकीं उन्हें `ImageErrors` में दर्ज करता है। डाउनलोड की गई OneDrive फ़ाइलें और OneDrive फ़ोल्डर अन्य फ़ाइलों और फ़ोल्डरों की तरह पढ़े जाते हैं। सिम्बॉलिक लिंक और केवल ऑनलाइन उपलब्ध फ़ाइलों में स्थानीय डेटा नहीं होता, इसलिए वे खाली प्लेसहोल्डर बनती हैं और `ImageErrors` में केवल तभी दर्ज होती हैं जब किसी पार्सर को उन्हें पढ़ना हो।

`--vhdx` के साथ `auto-parse`, [ys-vhdx-parser](https://github.com/Yamato-Security/ys-vhdx-parser) द्वारा **Linux, macOS और Windows** पर VHDX को नेटिव रूप से पढ़ता है। OS माउंट, FUSE या प्रशासक अधिकार आवश्यक नहीं हैं।

```bash
# A directory of images, searched recursively
juntei auto-parse -d /cases/vhdx --vhdx -o parsed
# One image
juntei auto-parse -d host1.vhdx --vhdx -o parsed -j timeline.jsonl
```

`--image-layout auto` के साथ, जिस वॉल्यूम के रूट में `Windows` हो और संग्रह का कोई चिह्न न हो, उसे डायरेक्टरी इंडेक्स की पुनर्प्राप्ति के लिए डिस्क माना जाता है। तार्किक संग्रह के लिए `--image-layout collection` उपयोग करें, ख़ासकर तब जब उसकी फ़ाइलें सीधे वॉल्यूम के रूट में रख दी गई हों; यह केवल निर्यात किए गए इंडेक्स पढ़ता है। डिस्क के मूल इंडेक्स को स्पष्ट रूप से पुनर्प्राप्त करने के लिए `--image-layout disk` उपयोग करें। मूल स्रोतों के पथ के अंत में `:$INDEX_ALLOCATION:$I30` होता है।

Juntei इमेज के NTFS वॉल्यूम से पार्सिंग के लिए ज़रूरी फ़ाइलें एक निजी कार्यक्षेत्र में कॉपी करता है। इनमें रजिस्ट्री हाइव, NTFS मेटाडेटा, डेटाबेस, IIS और अन्य वेब सर्वर के लॉग, Windows फ़ायरवॉल के लॉग, PowerShell ट्रांसक्रिप्ट, शेल का इतिहास, थंबनेल कैश और शेड्यूल किए गए कार्य शामिल हैं। ESE डेटाबेस के लिए Juntei उसी फ़ोल्डर में मौजूद ट्रांज़ैक्शन लॉग और चेकपॉइंट फ़ाइलें भी कॉपी करता है (देखें [ESE लॉग रीप्ले](ese-recover.md))। अन्य सामान्य फ़ाइलों की जगह आम तौर पर ऐसी खाली फ़ाइलें दिखाई देती हैं जिनमें बदलाव का मूल समय बना रहता है। किसी फ़ाइल की सामग्री की ज़रूरत पड़ने पर `persistence-hunter` उसे सीधे इमेज से पढ़ता है, जैसे स्टार्टअप एंट्री में दर्ज प्रोग्राम की सामग्री।

**परिणामों के अलावा कॉपी की गई फ़ाइलों के लिए पर्याप्त स्थान रखें।** समर्थित होने पर शून्य क्षेत्रों को स्पार्स रूप में लिखा जाता है। नाम, संरचना, हार्ड लिंक और संशोधन समय सुरक्षित रहते हैं। LNK और Jump List के स्रोत समय मूल NTFS मेटाडेटा स्नैपशॉट से आते हैं, अस्थायी फ़ाइलों से नहीं। पार्सर त्रुटियों सहित सामान्य समापन प्रतियाँ हटाता है; जबरन समाप्ति उन्हें छोड़ सकती है। स्रोत केवल पढ़ने योग्य रहता है; लंबित VHDX लॉग सिर्फ़ मेमोरी में लागू होते हैं।

होस्ट खोज, CSV/JSON/JSONL और `-j` सामान्य पाइपलाइन इस्तेमाल करते हैं। `manifest.json` का `Image` मूल इमेज बताता है; `EvidenceRoot` अंदर का सापेक्ष पथ बताता है। पढ़ने की त्रुटियाँ और असुरक्षित नाम `ImageErrors` तथा `manifest.csv` की असफल पंक्तियों में दर्ज होते हैं। पढ़े जा सकने वाले परिणाम सुरक्षित रहते हैं; अधूरा इनपुट कोड 1 देता है। असुरक्षित या अस्पष्ट नाम चुपचाप बदले नहीं जाते, बल्कि अस्वीकार किए जाते हैं। ऊपर बताए गए डायरेक्टरी इंडेक्स के अलावा, नामित NTFS स्ट्रीम, जैसे वैकल्पिक डेटा स्ट्रीम `Zone.Identifier`, निकाली नहीं जातीं; सामान्य फ़ाइलों के रूप में एकत्र आर्टिफ़ैक्ट उपलब्ध रहते हैं।

अलग [`mount` कमांड](mount.md) अन्य प्रोग्रामों को फ़ाइलसिस्टम देता है और Linux FUSE की आवश्यकता होती है। `auto-parse --vhdx` इसे उपयोग नहीं करता।

स्टेजिंग डिफ़ॉल्ट रूप से आउटपुट फ़ाइल सिस्टम पर एक निजी डायरेक्टरी का उपयोग करती है। दूसरे डिस्क की मौजूदा डायरेक्टरी चुनने के लिए `--temp-dir` उपयोग करें। मूल मेटाडेटा आउटपुट फ़ाइल सिस्टम पर अलग रखा जाता है, ताकि स्टेजिंग डिस्क भरने पर भी पढ़ने योग्य फ़ाइलें पार्स हो सकें। कॉपी और परिणाम दोनों के लिए स्थान रखें; आउटपुट वॉल्यूम भरने पर परिणाम नहीं सहेजे जा सकते। Ctrl+C पार्सर प्रक्रियाएँ रोकता है, निजी कार्यक्षेत्र साफ़ करता है और कोड 130 से निकलता है। SIGKILL या बिजली जाने से कॉपी रह सकती हैं। इमेज खोजते समय अपठनीय उपडायरेक्टरियाँ छोड़ी जाती हैं, लेकिन अपठनीय इनपुट रूट त्रुटि बना रहता है।

स्टेजिंग डायरेक्टरी आउटपुट डायरेक्टरी के बाहर होनी चाहिए। Linux और macOS पर SIGTERM और SIGHUP भी पार्सर प्रक्रियाओं को रोकते हैं और कार्यक्षेत्र साफ़ करते हैं।

```bash
juntei auto-parse --vhdx -d evidence.vhdx -o parsed --temp-dir /large-disk/work
```

## E01 और Ex01 डिस्क इमेज { #e01-and-ex01-disk-images }

`--e01` भौतिक EWF1 (`.E01`) और EWF2 (`.Ex01`) इमेज को **Linux, macOS और Windows** पर मूल रूप से पढ़ता है। FUSE, OS माउंट या व्यवस्थापक अधिकार आवश्यक नहीं हैं। यह [ys-e01-parser](https://github.com/Yamato-Security/ys-e01-parser) और ऊपर बताए गए NTFS पार्सिंग प्रवाह का उपयोग करता है।

विभाजित इमेज का पहला सेगमेंट दें। `.E02` सहित सभी संबंधित फ़ाइलें अपने मूल नामों के साथ उसी डायरेक्टरी में रखें। पूरे डिस्क (MBR/GPT) और एकल NTFS वॉल्यूम समर्थित हैं। मिश्रित डायरेक्टरी के लिए `--vhdx --e01` उपयोग करें।

अस्थायी स्थान और मूल मेटाडेटा की आवश्यकताएँ समान हैं। E01 इमेज में आम तौर पर पूरी डिस्क होती है, और पार्सिंग शुरू होने से पहले सभी इमेज स्टेज की जाती हैं, लेकिन केवल पार्सरों द्वारा पढ़ी जाने वाली फ़ाइलें कॉपी होती हैं, जो आम तौर पर उपयोग किए गए स्थान का छोटा हिस्सा होती हैं। इमेज केवल पढ़ी जाती हैं। संग्रह की कमियाँ और खोलते या पढ़ते समय मिली क्षति `ImageErrors` तथा `manifest.csv` में दर्ज होती हैं; पढ़ने योग्य परिणाम सुरक्षित रहते हैं और निकास कोड 1 होता है। केवल पढ़े गए डेटा की जाँच होती है, सभी चंक या पूरे मीडिया के हैश की नहीं। तार्किक `.L01` और `.Lx01` फ़ाइलें अस्वीकार की जाती हैं; पासवर्ड विकल्प नहीं है।

अलग `mount` कमांड को अभी भी Linux FUSE चाहिए; मूल स्वचालित पार्सिंग को नहीं।

```bash
juntei auto-parse --e01 -d evidence -o parsed
juntei auto-parse --e01 -d disk.E01 -o parsed
juntei auto-parse --vhdx --e01 -d evidence -o parsed -j timeline.jsonl
```

VHDX और E01 इमेज में Juntei, `SYSTEM\MountedDevices` का मिलान GPT पार्टीशन GUID या MBR डिस्क सिग्नेचर और बाइट ऑफसेट से करता है। ड्राइव अक्षर तभी मिलता है जब मिलान अद्वितीय हो। इससे अलग-अलग वॉल्यूम पर मौजूद Active Directory डेटाबेस और उसके लॉग ढूँढने में मदद मिलती है। प्रत्येक मैपिंग और उसका स्रोत `manifest.json` में `ImageDriveMappings` के अंतर्गत देखें।

एक इमेज का विश्लेषण करते समय, अगर अन्य साक्ष्य से पुष्टि हो कि पढ़ा जा सकने वाला तीसरा NTFS वॉल्यूम ड्राइव D है, तो दिखाया गया बाइट ऑफसेट जाँचकर `--map-drive D=Volume-3` का उपयोग करें। अन्य ड्राइव के लिए विकल्प दोहराएँ। किसी अक्षर या वॉल्यूम को दो बार न दें। मैन्युअल मैपिंग को प्राथमिकता मिलती है।

```bash
juntei auto-parse --e01 -d disk.E01 --map-drive D=Volume-3 -o parsed
```

## आउटपुट time zone { #output-time-zone }

Parse किए गए timestamps default रूप से UTC में होते हैं, विश्लेषक के computer के local time zone से स्वतंत्र। UTC
Windows event-log रूप `2026-10-20T08:46:38.2001668Z` का उपयोग करता है: एक ISO 8601 date/time, तिथि और समय के बीच `T`,
और UTC के लिए `Z`। उपलब्ध fractional अंक सुरक्षित रखे जाते हैं।
`manifest.json` का `GeneratedUTC` भी इसी रूप का उपयोग करता है। Console के `Start time` और `End time`
विश्लेषक के computer के local time में होते हैं, जैसे `2026-11-04 09:15:02`, output time
zone चाहे जो भी हो।

`-Z, --timezone` से एक निश्चित display offset चुनें:

```bash
juntei auto-parse -d evidence/ -o parsed-jst/ --timezone "+09:00"
juntei auto-parse -d evidence/ -o parsed-offset/ -Z "-01:00"
juntei auto-parse -d evidence/ -o parsed-half-hour/ -Z "+02:30"
```

Offset एक signed, दो अंकों वाला `HH:MM` value है (घंटे `00–23`, minutes `00–59`)। `JST` जैसे नाम,
`+9` जैसे छोटे values, और अमान्य ranges उदाहरण syntax के साथ error उत्पन्न करते हैं।
UTC के लिए option को छोड़ दें या `--timezone "+00:00"` का उपयोग करें। निश्चित offset daylight
saving नियम लागू नहीं करता।

यह option प्रत्येक आर्टिफ़ैक्ट के CSV, JSON और JSONL परिणामों में parse किए गए timestamps और
अतिरिक्त `-j` JSONL export पर लागू होता है। उदाहरण के लिए, `2026-10-20T08:46:38.2001668Z`
`2026-10-20T17:46:38.2001668+09:00` बन जाता है; दोनों एक ही क्षण का वर्णन करते हैं।

Field names स्थिर रहते हैं, जिनमें `UTC` पर समाप्त होने वाले मौजूदा नाम भी शामिल हैं। Convert की गई values स्पष्ट रूप से
चुना गया offset रखती हैं। दोनों manifests में `OutputTimeZone` अनुरोधित display
offset दर्ज करता है, जबकि `GeneratedUTC` UTC run metadata ही रहता है। प्रत्येक parser के logs parsers के मूल UTC summaries बनाए रखते हैं।

Raw FILETIME/epoch numbers, registry-value dictionaries, source time-zone configuration, text
metadata, केवल-तिथि values और बिना ज्ञात offset वाले local clock values सुरक्षित रखे जाते हैं। Juntei
किसी अज्ञात local time में `Z` नहीं जोड़ता। FAT से प्राप्त shell-item clocks (ShellBags/OpenSaveMRU में
`Item*UTC` और LNK/Jump List `TargetItems`) में कोई दर्ज offset नहीं होता; उनके पुराने
UTC labels या render किया गया `Z` suffix UTC सिद्ध नहीं करते, इसलिए offset option उन्हें सुरक्षित रखता है।
Free-text summaries वाले CSV columns अपना
दर्ज text बनाए रखते हैं; JSON/JSONL nested parse किए गए timestamps को संरचित fields के रूप में सुरक्षित रखता है।

UTC मौजूदा parser आउटपुट का सीधे उपयोग करता है। स्पष्ट nonzero offset प्रत्येक parser worker के भीतर एक streaming
formatting pass जोड़ता है; यह साक्ष्य बदले बिना display values बदलता है।

यदि कोई offset किसी timestamp को वर्ष `0000–9999` से बाहर ले जाए, तो वह value अपना मूल
स्पष्ट offset रखती है। नौ से अधिक fractional अंकों वाली values भी round किए जाने के बजाय
अपरिवर्तित रहती हैं। Juntei parser की `*-logs.txt` file में एक warning दर्ज करता है और अन्य
timestamps को convert करता है। Malformed CSV/JSON या output error फिर भी task को विफल करता है और प्रभावित
मूल परिणाम file को अपरिवर्तित छोड़ता है।

## यह क्या खोजता है { #what-it-discovers }

Juntei recursively `Windows` नाम की ऐसी directories खोजता है जिनमें `System32`, `Prefetch`
या `AppCompat` directory हो, case-insensitively। अंतिम दो को पहचानना ऐसे लक्षित
संग्रहों का भी समर्थन करता है जिनमें केवल Prefetch या Amcache हो। यह
`AppData\Roaming\Microsoft\Windows` जैसी user-profile directories को बाहर रखता है। `C:\Windows.old\Windows`
जैसे nested पुराने installations duplicate computers बनने के बजाय बाहरी संग्रहीत volume को सौंपे जाते हैं।
Default अधिकतम गहराई 10 है। यह सामान्य Velociraptor paths को कवर करती है, जैसे:

```text
<EVIDENCE>/<collection>/uploads/auto/C%3A/Windows
```

सीमा केवल तभी बदलें जब संग्रह अधिक गहराई में nested हो:

```bash
juntei auto-parse -d evidence -o parsed --max-depth 15
```

प्रत्येक खोजे गए system के लिए, computer name इस क्रम में चुना जाता है:

1. निकटतम ancestor `client_info.json` में `hostname` (जिसकी value manifest में `FQDN` के रूप में रखी जाती है)।
2. संग्रहीत `SYSTEM` registry hive में `ComputerName`।
3. निकटतम उपयोगी collection-directory नाम, जिसमें drive और Velociraptor `uploads/auto`
   scaffolding छोड़ दी जाती है और `_F.…` जैसा suffix हटा दिया जाता है।

नामों को directory names के रूप में उपयोग के लिए सुरक्षित बनाया जाता है। Duplicate नामों को उनकी
output directory और `Comp` value दोनों में एक संख्यात्मक suffix मिलता है, ताकि अलग-अलग systems JSON में पहचाने जा सकें।
Manifest hostname को ठीक वैसा ही, जैसा खोजा गया था, एक अलग `Hostname` field में रखता है।

Systems सूचीबद्ध करने के बाद, `auto-parse` `Parser tasks` के ठीक ऊपर एक `Timezone:` line print करता है।
यह चुना गया output timezone दिखाता है: default रूप से `UTC`, या `--timezone "+09:00"` का उपयोग होने पर
`UTC+09:00` जैसी value। Label हरा होता है और value अन्य summary values की तरह
terminal के default text color का उपयोग करती है। `-K, --no-color` line को सादा रखता है।
संग्रहीत systems का time-zone configuration
[सिस्टम जानकारी](../artifacts/system-info.md) परिणामों में उपलब्ध है।

## यह कौन-से parsers चलाता है { #parsers-it-runs }

[**72 समूहों में 295 अलग-अलग आर्टिफ़ैक्ट**](../overview/supported-evidence.md#individual-artifacts)

एक parser का विफल होना अन्य को नहीं रोकता। `auto-parse` हर खोजे गए
computer के लिए ये jobs चलाता है। Jobs manual parsing जैसे ही source-grouped commands का उपयोग करते हैं, जैसे
`parse-ntfs mft`, `parse-registry amcache`, `parse-ese srum` और `parse-file prefetch`:

- Amcache
- [समूह नीति की फ़ाइलें](../artifacts/group-policy.md#files) (`parse-file group-policy`)
- [रजिस्ट्री में समूह नीति की स्थिति](../artifacts/group-policy.md#registry) (`parse-registry group-policy`)
- `$MFT`
- `$LogFile` NTFS redo/undo records
- Prefetch records और एक अलग Prefetch execution timeline
- USN Journal
- `$I30` directory indexes
- `$Boot` boot sectors और `$Secure:$SDS` security descriptors
- SRUM
- User Access Logging (UAL)
- [AD CS प्रमाणन प्राधिकरण डेटाबेस](../artifacts/certlog.md): किसी CA का हर certificate request, उसके
  certificate के साथ, और जहाँ वह requester के अलावा किसी दूसरी identity का नाम देता है, वहाँ notes
- [प्रमाणपत्र निरस्तीकरण सूचियाँ](../artifacts/certlog.md#crls)
- किसी domain controller के `ntds.dit` का समूह नीति विश्लेषण, SYSVOL और हर संग्रहित computer के साथ
- किसी domain controller के `ntds.dit` के Active Directory accounts: users, computers, groups, managed
  service और trust accounts, उनके flags, delegation, समय और group memberships के साथ
- Windows टाइमलाइन (`ActivitiesCache.db`): activities, pending uploads और recover की गई deleted rows
- [Capability Access Manager](../artifacts/capability-access.md) (`CapabilityAccessManager.db`,
  `CapabilityConsentStorage.db`): camera, microphone, location और अन्य capabilities के उपयोग, prompts और
  privacy settings
- [डायग्नोस्टिक डेटा](../artifacts/event-transcript.md) (`EventTranscript.db`): वे events जो Windows ने
  "Diagnostic Data Viewer" के लिए रखे
- Windows सूचनाएँ (`wpndatabase.db`): toast, tile, badge और raw notifications उनके text के साथ,
  notifications के लिए registered apps, push channels और recover की गई deleted notifications
- Web browser का history, downloads, cookies और form history (Chromium- और Firefox-based browsers)
- Internet Explorer और legacy Edge का WebCache: history, downloads, cookies और cache entries
- BITS jobs (`qmgr.db`): हर queued download और upload, उसके URL, local path, owner, state, errors और
  notification command line के साथ, और database से carve किए गए पुराने records
- Windows Search index: हर indexed फ़ाइल, folder, e-mail और web page, उसके metadata और text extract के
  साथ, `Windows.edb` से और Windows 11 22H2 और बाद के SQLite databases से, एक ही table में
- Outlook PST, OST, MSG और OFT files: folders, items, recipients, attachments, contacts, calendar
  items और tasks
- LNK shortcuts
- Jump Lists
- [Notepad टैब](../artifacts/notepad-tabs.md): Windows 11 Notepad के tabs, उनकी files, settings और text (बिना सहेजे edits replay करके) के साथ, और उसकी windows का tab क्रम
- Recycle Bin: deleted items के मूल paths, sizes, deletion times और users
- [Thumbnail caches](../artifacts/thumbcache.md): Explorer द्वारा cache किया गया हर thumbnail, उसके cache ID,
  image type, size और SHA-256 के साथ (images सहेजी नहीं जातीं)
- Scheduled task files (`Windows\System32\Tasks` और `Windows\Tasks\*.job`): हर task के actions, account, triggers,
  settings और registration details, साथ ही `.job` file का last run
- RDP bitmap caches: उपयोगकर्ता द्वारा देखी गई remote screens के tiles, हर cache file की collage
  image के साथ
- AnyDesk, TeamViewer, Splashtop, RustDesk, Atera और ScreenConnect logs: connections, session
  requests, remote IDs और addresses, authentications, file transfers, commands और session ends
- ShimCache
- Persistence Hunter (allow/block profiles के साथ 131 cross-source persistence checks)
- Defender detection history: हर detection उसके status, user, process और resources के साथ,
  उन threats सहित जिन्हें कभी quarantine नहीं किया गया
- Defender quarantine metadata
- Open और Save As संवाद इतिहास
- सभी registry keys और values, recover योग्य deleted डेटा सहित
- services, RecentDocs, TaskCache, SAM accounts, registry autostart locations, UserAssist, BAM,
  installed programs, MuiCache, ShellBags और USB devices
- system जानकारी: नाम, Windows संस्करण, time zone, अंतिम shutdown, profiles और SIDs
- audit policy: system को कौन-से security events log करने के लिए सेट किया गया था
- boot configuration (BCD और BCD-Template)
- network profiles, interfaces, shares, port proxies और routes
- LSA secrets के नाम और times, और उपयोग में cached domain logons (कुछ भी decrypt नहीं किया जाता)
- [DPAPI क्रेडेंशियल और कुंजियाँ](../artifacts/dpapi.md): master keys, CREDHIST, Credential Manager files,
  vaults, Wi-Fi profiles और Chromium browser keys, साथ में वह जो computer का अपना `DPAPI_SYSTEM` खोलता है
  (कोई password नहीं लिया जाता और कोई secret reveal नहीं किया जाता)
- [प्रोग्राम संगतता सहायक लॉग](../artifacts/pca.md)
- [.NET CLR उपयोग लॉग](../artifacts/clr-usage-logs.md)
- [WMI रिपॉज़िटरी](../artifacts/wmi-repository.md)
- [PowerShell इतिहास](../artifacts/powershell-history.md), [PowerShell ट्रांसक्रिप्ट](../artifacts/powershell-transcripts.md), [Unix शेल और REPL इतिहास](../artifacts/shell-history.md)
- [CryptnetUrlCache](../artifacts/cryptnet-url-cache.md)
- [Windows फ़ायरवॉल लॉग](../artifacts/firewall.md)
- [IIS W3C और HTTPERR लॉग](execution.md#parse-file-iis)
- [वेब एक्सेस लॉग](../artifacts/web-access-logs.md) (Apache, Nginx और Tomcat)
- [Defender सुरक्षा लॉग](../artifacts/defender-logs.md)
- [ऐप्लिकेशन संगतता](../artifacts/appcompat.md), [FeatureUsage, RecentApps और Taskbar पिन](../artifacts/featureusage.md), [ऐप्लिकेशन इतिहास](../artifacts/app-history.md)
- [हाल में उपयोग की गई (MRU) सूचियाँ](../artifacts/mru.md), [Microsoft Office](../artifacts/office.md), [सुरक्षा सेटिंग](../artifacts/security-settings.md)

Persistence Hunter हर severity (`--min-severity info`) को बनाए रखता है, जिसमें आंशिक allow matches भी शामिल हैं।
`LOW` जाँच के लिए एक वर्गीकरण है; signature metadata का अनुपस्थित होना दुर्भावनापूर्ण
commands के लिए भी इसे उत्पन्न कर सकता है। स्वचालित inventory manual command के
default medium threshold का उपयोग करके इन entries को नहीं छोड़ती।

Hunter प्रत्येक स्वचालित parser process के भीतर एक worker का उपयोग करता है। यह `auto-parse -T <N>` को
हर child में किसी अन्य CPU-आकार के pool से अपने process budget को गुणा करने से रोकता है। स्वतंत्र
`persistence-hunter -T <N>` hunter के अपने worker threads को नियंत्रित करता है।

CSV `$MFT` आउटपुट में सभी timestamps और short names शामिल होते हैं। Registry आउटपुट में raw डेटा और
`REG_QWORD` values की FILETIME व्याख्या शामिल होती है। JSON और JSONL SRUM आउटपुट में value-state
metadata शामिल होता है। Defender files और resident `$MFT` streams स्वचालित रूप से **extract नहीं** किए जाते।

`--mft-slack` के साथ, `$MFT` आउटपुट में FILE records के slack में बचे file names भी शामिल होते हैं, उसी रूप में जैसे [`parse-ntfs mft -x`](../artifacts/mft.md) उन्हें लिखता है: CSV में `FromSlack` से चिह्नित rows, और JSON तथा JSONL में `SlackFileNames`। `--code-page` LNK files, Jump Lists, ShellBags और OpenSaveMRU पर लागू होता है।

जो आर्टिफ़ैक्ट संग्रहित नहीं किया गया, वह एक सामान्य `skipped` task है, विफलता नहीं।

## आउटपुट layout { #output-layout }

परिणाम computer और जाँच श्रेणी के अनुसार व्यवस्थित होते हैं। श्रेणी directories
PascalCase का उपयोग करती हैं, जैसे `Accounts` और `FileAndFolderOpening`। Amcache और Jump Lists tables
filename prefixes के साथ सीधे अपनी श्रेणियों में रहती हैं। Computer directory names अपनी खोजी गई spelling बनाए रखते हैं। मौजूदा output
directories migrate नहीं की जातीं; पुराने naming से बदलते समय एक नई output directory चुनें। प्रत्येक parser अपने परिणामों के बगल में एक
`<artifact>-logs.txt` file लिखता है, तब भी जब आर्टिफ़ैक्ट संग्रहित नहीं किया गया था।
CSV अलग-अलग tables रखता है क्योंकि प्रत्येक आर्टिफ़ैक्ट के columns अलग होते हैं:

```text
<OUTPUT>/
├── manifest.json
├── manifest.csv
├── HOST1/
│   ├── Accounts/
│   │   ├── CertLog.csv
│   │   ├── CertLog-CRLs.csv
│   │   ├── CertLog-logs.txt
│   │   ├── DPAPI.csv
│   │   ├── DPAPI-logs.txt
│   │   ├── Registry-LsaSecrets.csv
│   │   ├── Registry-LsaSecrets-logs.txt
│   │   ├── Registry-SAM.csv
│   │   └── Registry-SAM-logs.txt
│   ├── Applications/
│   │   ├── Registry-AppHistory.csv
│   │   ├── Registry-AppHistory-logs.txt
│   │   ├── Registry-InstalledPrograms.csv
│   │   └── Registry-InstalledPrograms-logs.txt
│   ├── BrowserActivity/
│   │   ├── Browser-Cookies.csv
│   │   ├── Browser-Downloads.csv
│   │   ├── Browser-FormHistory.csv
│   │   ├── Browser-History.csv
│   │   ├── Browser-logs.txt
│   │   ├── WebCache-Containers.csv
│   │   ├── WebCache-Cookies.csv
│   │   ├── WebCache-Downloads.csv
│   │   ├── WebCache-Entries.csv
│   │   ├── WebCache-History.csv
│   │   └── WebCache-logs.txt
│   ├── Communication/
│   │   ├── Notifications.csv
│   │   ├── Notifications-logs.txt
│   │   ├── Outlook-Attachments.csv
│   │   ├── Outlook-Calendar.csv
│   │   ├── Outlook-Contacts.csv
│   │   ├── Outlook-Files.csv
│   │   ├── Outlook-Folders.csv
│   │   ├── Outlook-Items.csv
│   │   ├── Outlook-Recipients.csv
│   │   ├── Outlook-Tasks.csv
│   │   └── Outlook-logs.txt
│   ├── ExternalDevices/
│   │   ├── Registry-USB.csv
│   │   └── Registry-USB-logs.txt
│   ├── FileAndFolderOpening/
│   │   ├── JumpLists-AutomaticDestinations.csv
│   │   ├── JumpLists-CustomDestinations.csv
│   │   ├── JumpLists-logs.txt
│   │   ├── LNK.csv
│   │   ├── LNK-logs.txt
│   │   ├── NotepadTabs.csv
│   │   ├── NotepadTabs-logs.txt
│   │   ├── Registry-Office.csv
│   │   ├── Registry-Office-logs.txt
│   │   ├── Registry-MRU.csv
│   │   ├── Registry-MRU-logs.txt
│   │   ├── Registry-OpenSaveMRU.csv
│   │   ├── Registry-OpenSaveMRU-logs.txt
│   │   ├── Registry-RecentDocs.csv
│   │   ├── Registry-RecentDocs-logs.txt
│   │   ├── Registry-ShellBags.csv
│   │   └── Registry-ShellBags-logs.txt
│   ├── FileExistence/
│   │   ├── RecycleBin.csv
│   │   ├── RecycleBin-logs.txt
│   │   ├── Registry-Amcache-Devices.csv
│   │   ├── Registry-Amcache-Files.csv
│   │   ├── Registry-Amcache-Summary.csv
│   │   ├── Registry-Amcache-logs.txt
│   │   ├── Registry-ShimCache.csv
│   │   ├── Registry-ShimCache-logs.txt
│   │   ├── Thumbcache.csv
│   │   ├── Thumbcache-logs.txt
│   │   ├── WindowsSearch.csv
│   │   └── WindowsSearch-logs.txt
│   ├── FileSystem/
│   │   ├── Boot.csv
│   │   ├── Boot-logs.txt
│   │   ├── I30.csv
│   │   ├── I30-logs.txt
│   │   ├── LogFile.csv
│   │   ├── LogFile-logs.txt
│   │   ├── MFT.csv
│   │   ├── MFT-logs.txt
│   │   ├── SecureSDS.csv
│   │   ├── SecureSDS-logs.txt
│   │   ├── UsnJournal.csv
│   │   └── UsnJournal-logs.txt
│   ├── NetworkActivity/
│   │   ├── BitsJobs.csv
│   │   ├── BitsJobs-logs.txt
│   │   ├── CryptnetUrlCache.csv
│   │   ├── CryptnetUrlCache-logs.txt
│   │   ├── FirewallLogs.csv
│   │   ├── FirewallLogs-logs.txt
│   │   ├── IIS-Requests.csv  # when IIS logs are found
│   │   ├── IIS-SigmaAlerts.csv  # with --sigma or --sigma-rules
│   │   ├── IIS-logs.txt
│   │   ├── Registry-Networks.csv
│   │   ├── Registry-Networks-logs.txt
│   │   ├── SRUM-NetworkConnections.csv
│   │   ├── SRUM-NetworkUsages.csv
│   │   ├── SRUM-PushNotifications.csv
│   │   ├── WebAccessLogs-Requests.csv
│   │   ├── WebAccessLogs-SigmaAlerts.csv
│   │   └── WebAccessLogs-logs.txt
│   ├── LateralMovement/
│   │   ├── GPO-GPOs.csv  # and the other GPO-<Table>.csv tables, from a domain controller
│   │   ├── GPO-logs.txt
│   │   ├── NTDS.csv  # accounts, computers and groups, from a domain controller
│   │   ├── NTDS-logs.txt
│   │   ├── RdpCache/  # collages; also every tile with --extract-rdp-tiles
│   │   ├── RdpCache.csv
│   │   ├── RdpCache-logs.txt
│   │   ├── Registry-RemoteAccess.csv
│   │   ├── Registry-RemoteAccess-logs.txt
│   │   ├── RemoteAccessLogs.csv
│   │   ├── RemoteAccessLogs-logs.txt
│   │   ├── UAL-Clients.csv
│   │   ├── UAL-RoleAccess.csv
│   │   ├── UAL-SystemIdentity.csv
│   │   └── UAL-logs.txt
│   ├── Persistence/
│   │   ├── PersistenceHunter.csv
│   │   ├── PersistenceHunter-logs.txt
│   │   ├── Registry-BCD.csv
│   │   ├── Registry-BCD-logs.txt
│   │   ├── Registry-Persistence.csv
│   │   ├── Registry-Persistence-logs.txt
│   │   ├── Registry-Services.csv
│   │   ├── Registry-Services-logs.txt
│   │   ├── Registry-TaskCache.csv
│   │   ├── Registry-TaskCache-logs.txt
│   │   ├── ScheduledTasks.csv
│   │   ├── ScheduledTasks-logs.txt
│   │   ├── WMIRepository.csv
│   │   └── WMIRepository-logs.txt
│   ├── ProcessExecution/
│   │   ├── ActivitiesCache.csv
│   │   ├── ActivitiesCache-logs.txt
│   │   ├── CapabilityAccess.csv
│   │   ├── CapabilityAccess-logs.txt
│   │   ├── Registry-AppCompat.csv
│   │   ├── Registry-AppCompat-logs.txt
│   │   ├── Registry-FeatureUsage.csv
│   │   ├── Registry-FeatureUsage-logs.txt
│   │   ├── Registry-BAM.csv
│   │   ├── Registry-BAM-logs.txt
│   │   ├── Registry-MuiCache.csv
│   │   ├── Registry-MuiCache-logs.txt
│   │   ├── Prefetch.csv
│   │   ├── Prefetch-logs.txt
│   │   ├── PrefetchTimeline.csv
│   │   ├── PrefetchTimeline-logs.txt
│   │   ├── PCA.csv
│   │   ├── PCA-logs.txt
│   │   ├── CLRUsageLogs.csv
│   │   ├── CLRUsageLogs-logs.txt
│   │   ├── SRUM-AppResourceUseInfo.csv
│   │   ├── SRUM-AppTimelineProvider.csv
│   │   ├── Registry-UserAssist.csv
│   │   └── Registry-UserAssist-logs.txt
│   ├── Registry/
│   │   ├── Registry-Dump.csv
│   │   └── Registry-Dump-logs.txt
│   ├── SecurityProducts/
│   │   ├── Registry-SecuritySettings.csv
│   │   ├── Registry-SecuritySettings-logs.txt
│   │   ├── DefenderHistory.csv
│   │   ├── DefenderHistory-logs.txt
│   │   ├── DefenderLogs.csv
│   │   ├── DefenderLogs-logs.txt
│   │   ├── DefenderQuarantine.csv
│   │   ├── DefenderQuarantine-logs.txt
│   │   └── DefenderQuarantined/  # only with -x
│   ├── ShellHistory/
│   │   ├── PowerShellHistory.csv
│   │   ├── PowerShellHistory-logs.txt
│   │   ├── PowerShellTranscripts.csv
│   │   ├── PowerShellTranscripts-logs.txt
│   │   ├── ShellHistory.csv
│   │   └── ShellHistory-logs.txt
│   └── SystemInformation/
│       ├── EventTranscript.csv
│       ├── EventTranscript-logs.txt
│       ├── GroupPolicy.csv
│       ├── GroupPolicy-logs.txt
│       ├── Registry-AuditPolicy.csv
│       ├── Registry-AuditPolicy-logs.txt
│       ├── Registry-GroupPolicy.csv
│       ├── Registry-GroupPolicy-logs.txt
│       ├── Registry-SystemInfo.csv
│       ├── Registry-SystemInfo-logs.txt
│       ├── SRUM-IdentityMap.csv
│       ├── SRUM-VfuProvider.csv
│       └── SRUM-logs.txt
└── HOST2/
    └── …
```

| श्रेणी | आर्टिफ़ैक्ट |
|---|---|
| `Accounts` | SAM स्थानीय खाते, LSA secrets के नाम और times, DPAPI master keys, credentials, vaults, Wi-Fi profiles और browser keys, AD CS certificate requests |
| `Applications` | ऐप्लिकेशन इतिहास (third-party tools के निशान) |
| `Applications` | इंस्टॉल किए गए प्रोग्राम |
| `BrowserActivity` | Web browser का history, downloads, cookies और form history, recover की गई deleted entries सहित; Internet Explorer और legacy Edge का WebCache |
| `Communication` | Outlook PST, OST, MSG और OFT files: folders, items, recipients, attachments, contacts, calendar items और tasks; Windows सूचनाएँ (`wpndatabase.db`) |
| `ExternalDevices` | USB devices और volumes |
| `FileAndFolderOpening` | Jump Lists, LNK shortcuts, Microsoft Office, MRU lists, Notepad tabs, Open और Save As संवाद, RecentDocs, ShellBags |
| `FileExistence` | Amcache, Recycle Bin, ShimCache, thumbnail caches, Windows Search index |
| `FileSystem` | `$Boot`, `$I30`, `$LogFile`, `$MFT`, `$Secure:$SDS`, USN Journal |
| `NetworkActivity` | BITS jobs (queued downloads और uploads); CryptoAPI का URL cache (`certutil -urlcache` downloads, CRLs और OCSP responses); Windows Firewall logs (allowed connections और dropped packets); IIS requests और, `--sigma` के साथ, उनके Sigma alerts; network profiles, interfaces, shares, port proxies और routes; SRUM connections, traffic और push notifications; Apache, Nginx और Tomcat के access logs, उनके Sigma alerts के साथ |
| `LateralMovement` | उपयोगकर्ताओं के outbound Remote Desktop, PuTTY और WinSCP connections, mapped drives और shares; AnyDesk, TeamViewer, Splashtop, RustDesk, Atera और ScreenConnect logs; RDP bitmap caches (remote screens के tiles); User Access Logging (किसी server के roles के clients); किसी domain controller के `ntds.dit` और SYSVOL से समूह नीति; `ntds.dit` से Active Directory accounts, computers और groups |
| `Persistence` | Persistence Hunter के findings, boot configuration (BCD), registry autostarts, services, TaskCache, scheduled task files (`Windows\System32\Tasks` और `Windows\Tasks\*.job`), WMI रिपॉज़िटरी |
| `ProcessExecution` | Application compatibility, BAM और DAM, Capability Access Manager (camera, microphone और location के उपयोग), .NET CLR usage logs, FeatureUsage और pins, MuiCache, Prefetch, Prefetch timeline, SRUM application/CPU गतिविधि, UserAssist, Windows टाइमलाइन (`ActivitiesCache.db`) |
| `Registry` | सामान्य hive keys और values, recover किए गए records सहित |
| `SecurityProducts` | Defender detection history; Defender quarantine metadata और वैकल्पिक रूप से extract किया गया content; security settings (Defender, UAC, credential protection, RDP, firewall, logging) |
| `ShellHistory` | PowerShell PSReadLine कमांड इतिहास; फ़ाइल संशोधन समय मेटाडेटा है, कमांड निष्पादन समय नहीं होते; Unix शेल (Git Bash और WSL) और Python तथा Node.js प्रॉम्प्ट के इतिहास |
| `SystemInformation` | नाम, Windows संस्करण, time zone, अंतिम shutdown, profiles, SIDs और audit policy; डायग्नोस्टिक डेटा (`EventTranscript.db`); SRUM energy/capacity, identity maps और अज्ञात providers |

श्रेणियाँ जाँच को व्यवस्थित करने में मदद करती हैं; वे किसी विशेष गतिविधि का प्रमाण नहीं हैं। उदाहरण के लिए,
केवल Amcache और ShimCache entries execution स्थापित नहीं करतीं। SRUM resource उपयोग दर्ज करता है;
किसी program के चलने के बारे में निष्कर्ष निकालने से पहले आर्टिफ़ैक्ट मार्गदर्शिका देखें।

CSV, JSON और JSONL समान श्रेणियों का उपयोग करते हैं। प्रत्येक parser job के लिए एक `<artifact>-logs.txt` file में उसका
सटीक command और messages होते हैं; उदाहरण के लिए, `HOST1/FileSystem/MFT-logs.txt` और
`HOST1/ProcessExecution/Prefetch-logs.txt`। JSON और JSONL समान log filenames का उपयोग करते हैं।
Amcache और Jump Lists प्रत्येक के लिए उनकी prefixed tables के बगल में एक साझा log होता है। SRUM provider tables सीधे
`NetworkActivity`, `ProcessExecution` और `SystemInformation` में रखी जाती हैं, एक साझा
`SystemInformation/SRUM-logs.txt` file के साथ। कोई `logs/` subdirectories नहीं बनाई जातीं।

Default CSV filenames `Registry-SAM.csv`, `LNK.csv`, `RecycleBin.csv`, `RdpCache.csv`, `Registry-RecentDocs.csv`, `Registry-ShimCache.csv`, `LogFile.csv`,
`I30.csv`, `MFT.csv`, `UsnJournal.csv`, `Boot.csv`, `SecureSDS.csv`, `Registry-Networks.csv`, `Registry-Persistence.csv`, `Registry-Services.csv`, `Registry-TaskCache.csv`, `Registry-BCD.csv`,
`PersistenceHunter.csv`,
`PCA.csv`,
`CLRUsageLogs.csv`,
`BitsJobs.csv`,
`CryptnetUrlCache.csv`,
`FirewallLogs.csv`,
`NotepadTabs.csv`,
`WebAccessLogs-Requests.csv`, `WebAccessLogs-SigmaAlerts.csv`,
`NTDS.csv`,
`PowerShellHistory.csv`, `PowerShellTranscripts.csv`,
`ShellHistory.csv`,
`ScheduledTasks.csv`, `WMIRepository.csv`,
`Registry-LsaSecrets.csv`,
`DPAPI.csv`,
`GroupPolicy.csv`, `Registry-GroupPolicy.csv`,
`PrefetchTimeline.csv`, `Prefetch.csv`, `Registry-UserAssist.csv`, `Registry-AppCompat.csv`, `Registry-Office.csv`, `Registry-FeatureUsage.csv`, `Registry-AppHistory.csv`, `Registry-MRU.csv`, `Registry-SystemInfo.csv`, `Registry-RemoteAccess.csv`, `RemoteAccessLogs.csv`, `Registry-OpenSaveMRU.csv`, `Registry-InstalledPrograms.csv`, `Registry-BAM.csv`, `Registry-MuiCache.csv`, `Registry-ShellBags.csv`, `Registry-USB.csv`, `Registry-SecuritySettings.csv`, `Registry-AuditPolicy.csv`, `Registry-Dump.csv`,
`DefenderHistory.csv`, `DefenderLogs.csv`, `DefenderQuarantine.csv`, `Thumbcache.csv`, `WindowsSearch.csv`, `ActivitiesCache.csv`, `Notifications.csv`, `CapabilityAccess.csv` और `EventTranscript.csv` हैं। Registry से प्राप्त tables `Registry-` prefix का उपयोग करती हैं, जिनमें
`Registry-ShimCache.csv`, `Registry-UserAssist.csv`, `Registry-BAM.csv` और `Registry-SystemInfo.csv` शामिल हैं।
सामान्य hive keys और values `Registry-Dump.csv` में होते हैं। Amcache tables
`FileExistence/Registry-Amcache-Devices.csv`, `Registry-Amcache-Files.csv`
और `Registry-Amcache-Summary.csv` हैं। Jump Lists
`FileAndFolderOpening/JumpLists-AutomaticDestinations.csv` और
`JumpLists-CustomDestinations.csv` का उपयोग करती हैं। Amcache या Jump Lists की कोई subdirectories नहीं होतीं।
SRUM tables अपनी श्रेणी के ठीक अंतर्गत `SRUM-` filenames का उपयोग करती हैं, उदाहरण के लिए
`NetworkActivity/SRUM-NetworkConnections.csv`।
IIS requests `NetworkActivity/IIS-Requests.csv` में होते हैं, साथ में `IIS-logs.txt`। `--sigma` या
`--sigma-rules` देने पर rule matches `IIS-SigmaAlerts.csv` में होते हैं;
[IIS W3C और HTTPERR लॉग](execution.md#parse-file-iis) देखें।
User Access Logging tables `LateralMovement` में होती हैं, हर table के लिए एक file, जैसे
`UAL-Clients.csv` और `UAL-SystemIdentity.csv`, साथ में `UAL-logs.txt`;
[उपयोगकर्ता एक्सेस लॉगिंग (UAL)](../artifacts/ual.md#automatic-parsing) देखें।
समूह नीति tables `LateralMovement` में होती हैं, हर table के लिए एक file, जैसे `GPO-GPOs.csv` और
`GPO-Affected.csv`, साथ में `GPO-logs.txt`;
[समूह नीति विश्लेषण](gpo-analysis.md#in-auto-parse-and-super-timeline) देखें।
Active Directory accounts समूह नीति tables के पास `LateralMovement/NTDS.csv` में होते हैं, साथ में
`NTDS-logs.txt`; [Active Directory खाते](../artifacts/ntds.md#automatic-parsing) देखें।
DPAPI records `Accounts/DPAPI.csv` में होते हैं, साथ में `DPAPI-logs.txt`। इनमें metadata और वह होता है जो
computer का अपना `DPAPI_SYSTEM` खोलता है, secrets की केवल lengths के साथ;
[DPAPI क्रेडेंशियल और कुंजियाँ](../artifacts/dpapi.md#automatic-parsing) देखें।
RDP bitmap cache records `LateralMovement/RdpCache.csv` में होते हैं, और हर cache file का collage
`LateralMovement/RdpCache/<user>/<cache file>/` में होता है, और `--extract-rdp-tiles` दिए जाने पर उसके पास
हर tile भी; [RDP बिटमैप कैश](../artifacts/rdp-cache.md#automatic-parsing) देखें।
Web browser tables `BrowserActivity` में होती हैं: `Browser-History.csv`, `Browser-Downloads.csv`,
`Browser-Cookies.csv` और `Browser-FormHistory.csv`, साथ में `Browser-logs.txt`;
[वेब ब्राउज़र](../artifacts/browser.md#automatic-parsing) देखें।
Internet Explorer और legacy Edge की WebCache tables भी वहीं होती हैं: `WebCache-History.csv`, `WebCache-Downloads.csv`,
`WebCache-Cookies.csv`, `WebCache-Entries.csv` और `WebCache-Containers.csv`, साथ में `WebCache-logs.txt`;
[Internet Explorer और लेगेसी Edge](../artifacts/webcache.md#automatic-parsing) देखें।
Outlook tables `Communication` में होती हैं: `Outlook-Files.csv`, `Outlook-Folders.csv`,
`Outlook-Items.csv`, `Outlook-Recipients.csv`, `Outlook-Attachments.csv`, `Outlook-Contacts.csv`,
`Outlook-Calendar.csv` और `Outlook-Tasks.csv`, साथ में `Outlook-logs.txt`;
[Outlook](../artifacts/outlook.md#automatic-parsing) देखें। Windows सूचनाएँ `Communication/Notifications.csv`
में होती हैं, साथ में `Notifications-logs.txt`;
[Windows सूचनाएँ](../artifacts/notifications.md#timeline-behavior) देखें।
[पूरी SRUM placement table](../artifacts/srum.md#categorized-auto-parse-output) देखें।

Logs capitalized आर्टिफ़ैक्ट नाम से मेल खाते हैं, जैसे `Registry-SAM-logs.txt`, `PrefetchTimeline-logs.txt`
और `Registry-UserAssist-logs.txt`। JSON/JSONL files समान stems का उपयोग करती हैं, उदाहरण के लिए `MFT.jsonl`; queries के लिए
record का `Artifact` identifier `mft` है। Multi-table outputs की tables के बगल में
`Registry-Amcache-logs.txt` या `JumpLists-logs.txt` होता है। साझा SRUM log
`SystemInformation` में होता है।


`manifest.json` मूल खोजा गया `Hostname`, अद्वितीय output/record `Comp`
पहचान, hostname का स्रोत, evidence paths, आर्टिफ़ैक्ट `Category`, command lines, अवधि, exit
code, result path, log path, अनुरोधित JSONL timeline और कोई भी export error, क्या Defender extraction का अनुरोध किया गया था,
और क्या प्रत्येक task
सफल हुआ, आंशिक परिणाम मिले, skip हुआ या विफल हुआ, यह दर्ज करता है। जिस task ने dirty ESE databases पढ़े, वह उन्हें
`EseLogReplay` में सूचीबद्ध करता है, साथ में replay किए गए transaction logs या उन्हें replay न करने का कारण।

Auto-parse कोई absolute path नहीं लिखता, इसलिए परिणामों को यह दिखाए बिना साझा किया जा सकता है कि विश्लेषण system पर साक्ष्य,
परिणाम या Juntei कहाँ हैं:

- Evidence paths evidence directory के सापेक्ष होते हैं। Terminal प्रत्येक computer को साक्ष्य में उसकी
  directory के साथ सूचीबद्ध करता है (`HOST1: ./HOST1_F`), और parsers evidence directory में चलते हैं और
  उन्हें ऐसे ही paths दिए जाते हैं। परिणामों के source path columns (`SourceFile`, `SourcePath`, …), logs
  और manifests के `EvidenceRoot` तथा `WindowsDirectories` दिखाते हैं कि प्रत्येक file साक्ष्य में कहाँ है
  (`./HOST1_F/C/Windows/Prefetch/CMD.EXE-6D6290C5.pf`)।
- Manifests और logs के result paths (`Output`, `OutputFiles`, `Log`, `JSON-Timeline`, `Command` में
  output paths) और Defender का `ExtractedFile` output directory के सापेक्ष होते हैं
  (`./HOST1/ProcessExecution/Prefetch.csv`, इसके बगल की timeline के लिए `../siem.jsonl`)। `Command`
  program के नाम (`juntei`) से शुरू होता है; इसके evidence paths evidence
  directory के सापेक्ष और इसके output paths output directory के सापेक्ष होते हैं।
- `EvidenceDirectory` और `OutputDirectory` दोनों directories के नाम हैं। `ManifestVersion` 2
  उन manifests को चिह्नित करता है जो output directory से result paths दर्ज करते हैं; पुराने manifests में कोई
  `ManifestVersion` नहीं होता और वे इन्हें वैसे दर्ज करते हैं जैसे `-o` को दिए गए थे। `-C` rerun दोनों को पढ़ता है।
- Terminal output या timeline path को relative होने पर वैसे ही दिखाता है जैसा दिया गया था, और absolute होने पर
  current directory से (`../results/`)।

Parallel processes की संख्या के बाद, terminal मिले Windows systems की files का कुल आकार दिखाता है
(`Total filesize: 26.1 MiB`)।

Progress message सक्रिय computer और आर्टिफ़ैक्ट दिखाता है, उसके बाद अनुमानित input
आकार, उदाहरण के लिए `HOST1 / prefetch (~2.0 MiB)`। Files का समूह उनके संयुक्त आकार का उपयोग करता है; प्रत्येक
MFT, LogFile या USN Journal task अपना अलग input आकार दिखाता है। अनुमानों में सहायक transaction
logs और enrichment files शामिल नहीं होते और ये parse किए गए आउटपुट के आकार का पूर्वानुमान नहीं लगाते।

`manifest.csv` वही task index spreadsheet-अनुकूल table के रूप में देता है, प्रत्येक
parser task के लिए एक row के साथ। इसमें `Comp`, मूल `Hostname`, `FQDN`, `HostnameSource`, `EvidenceRoot`,
`Artifact`, `Category`, `OutputType`, `Purpose`, `Status`, `DurationMs`, `ExitCode`, `Output`, `OutputFiles`, `Log`,
`Error` और `Command` शामिल हैं। `Purpose` वर्गीकृत परिणामों के लिए `artifact` या CSV के साथ उपयोग किए गए
अतिरिक्त native JSONL pass के लिए `json_timeline` होता है। `OutputType` वास्तविक parser output format है।
`Command` executable और उसके arguments का JSON array है, जो spaces और quoting को सुरक्षित रखता है।
SRUM के लिए, `Output` computer directory है, `OutputFiles` उसके सटीक
provider output paths का JSON array है, और `Category` साझा log स्थान (`SystemInformation`) का नाम देता है।
Files को अलग-अलग वर्गीकृत किया जाता है; `OutputFiles` JSON manifest में भी दिखाई देता है।

समीक्षा की आवश्यकता वाले tasks खोजने के लिए `Status` को `skipped` या `failed` पर filter करें; skip हुए task का `Error`
खाली हो सकता है, और उसकी व्याख्या उसकी `Log` file में होती है।

`partial` वाले WMI टास्क भी जाँचें। कुछ डेटा डिकोड न होने या पुरानी पीढ़ी की ज़रूरत पड़ने पर `auto-parse` पढ़ी जा सकने वाली पंक्तियाँ रखता है, अनुरोध करने पर उन्हें संयुक्त JSONL निर्यात में भी शामिल करता है और कोड 1 के साथ बंद होता है। उसी पीढ़ी की दूसरी प्रति से सभी रिकॉर्ड मिल जाने पर केवल चेतावनी मिलती है।

Terminal summary में output directory के नीचे वर्तमान में मौजूद regular files की कुल संख्या और आकार शामिल होता है,
जिसमें दोनों manifests, parser logs और extract की गई files शामिल हैं। Symbolic links को
follow नहीं किया जाता। आकार `Total filesize` जैसे ही formatter का उपयोग करके स्वचालित रूप से scale होते हैं,
`KiB`, `MiB` और `GiB` जैसी units के साथ:

```text
Results saved: output/ ( 125 files / 40.5 MiB )
```

जब कई source databases संग्रहित किए गए हों, तो Amcache और SRUM tables `-Source1`, `-Source2` आदि का उपयोग करती हैं।
साझा parser log मूल-से-अंतिम paths दर्ज करता है, और JSON/JSONL
records source provenance बनाए रखते हैं। CSV Amcache/Jump Lists tasks अपने सटीक table paths को
manifest `OutputFiles` में सूचीबद्ध करते हैं; उनका `Output` जाँच श्रेणी की directory है। JSON और JSONL
Amcache और Jump Lists exports पहले से ही `Registry-Amcache.json[l]` और
`JumpLists.json[l]` नाम की एकल files होते हैं। संयुक्त `-j` timeline समान record contents और `Artifact` values बनाए रखती है।
`--clobber` पिछले manifest का उपयोग करके दर्ज outputs को साफ़ करता है, पुराने नामों सहित,
जबकि असंबंधित श्रेणी files को सुरक्षित रखता है। एक सामान्य single-volume संग्रह `$MFT` और USN Journal records को सीधे
`FileSystem/MFT.csv` और `FileSystem/UsnJournal.csv` में लिखता है। अतिरिक्त संग्रहीत volumes क्रमांकित
sibling files का उपयोग करते हैं, जैसे `FileSystem/MFT-2.csv` और `FileSystem/MFT-2-logs.txt`।

## Kumade की शैडो कॉपियाँ { #kumade-shadow-copies }

`-d` में Kumade का पूरा निर्यात फ़ोल्डर दें। `Plan.json` या `Manifest.jsonl` को वॉल्यूम फ़ोल्डरों के
साथ रखें। स्नैपशॉट बनाने या माउंट करने की ज़रूरत नहीं है। पुराने `C/VSS1_…` प्रारूप में मौजूदा
फ़ाइलों की अलग कॉपी के लिए आउटपुट फ़ोल्डर में अस्थायी जगह चाहिए।

हर स्रोत की सूची अलग है। `SourceVolume` और `KumadeSourceID` वॉल्यूम और स्रोत फ़ोल्डर बताते हैं।
`SourceKind` सीधे संग्रह (`Live`), संग्रह के समय बनाए गए स्नैपशॉट (`CollectorSnapshot`) और पुराने
स्नैपशॉट (`Historical`) में अंतर बताता है। उपलब्ध होने पर `ShadowCopyID` और `ShadowCopyCreatedUTC`
में स्नैपशॉट की आईडी और उसे बनाने का समय मिलता है।

पुराने स्रोत के फ़ोल्डर में `SystemInformation/ShadowCopyFindings.csv` खोलें। इसमें केवल पुरानी कॉपी
में मिले EVTX रिकॉर्ड और रजिस्ट्री कुंजियाँ तथा गायब या बदले हुए मान दिखते हैं।
`ComparisonUnavailable` का अर्थ है कि तुलना नहीं हो सकी। लॉग रखने की अवधि, रोटेशन और संग्रह के दायरे
से भी अंतर आ सकते हैं। घटना या कुंजी में आखिरी बार लिखने के समय से यह तय नहीं होता कि डेटा कब गायब
हुआ।

## JSON और SIEM ingestion { #json-and-siem-ingestion }

प्रत्येक JSON या JSONL record को दो top-level fields मिलते हैं:

- `Comp`: source system।
- `Artifact`: वह Juntei parser जिसने record उत्पन्न किया, जैसे `mft` या `prefetch-timeline`।

`-j, --json-timeline <FILE>` अलग-अलग परिणामों के format की परवाह किए बिना एक अतिरिक्त JSONL file बनाता है।
सभी वर्गीकृत outputs और उनके logs बनाए रखे जाते हैं:

```bash
# Default CSV tables plus a SIEM timeline
juntei auto-parse -d evidence -o parsed -j parsed/timeline.jsonl

# Pretty JSON results plus a SIEM timeline
juntei auto-parse -d evidence -o parsed-json -t json -j parsed-json/timeline.jsonl

# Individual JSONL results plus a consolidated JSONL timeline
juntei auto-parse -d evidence -o parsed-jsonl -t jsonl -j parsed-jsonl/timeline.jsonl
```

Filename का उपयोग वैसे ही किया जाता है जैसा दिया गया है; relative paths current working directory के सापेक्ष होते हैं।
यह output root में, किसी अन्य non-reserved output subdirectory में, या output
directory के बाहर हो सकता है। Evidence, manifests, प्रत्येक computer के results/logs और अस्थायी parser directories को
destination के रूप में उपयोग नहीं किया जा सकता। मौजूदा file के लिए `-C` आवश्यक है; विफल export उसे अक्षुण्ण छोड़ता है।

**CSV mode** में, Juntei एक अतिरिक्त native JSONL pass करता है ताकि SIEM file
संख्यात्मक और boolean types, nested डेटा, raw fields और metadata को सुरक्षित रखे, जिन्हें CSV tables छोड़ सकती हैं।
अतिरिक्त jobs समान `-T` concurrency सीमा साझा करते हैं, quarantine contents को फिर से extract नहीं करते, और
उनके अलग `*-json-timeline-logs.txt` sidecar logs होते हैं। दोनों manifests उनके उद्देश्य और
output format में भेद करते हैं। सफल run के बाद अस्थायी JSONL files हटा दी जाती हैं; यदि कोई
parser या export विफल हो तो उन्हें बनाए रखा जाता है। अतिरिक्त processing समय और अस्थायी disk space की योजना बनाएँ।

**JSON mode** में, Juntei साक्ष्य को फिर से parse किए बिना मौजूदा परिणामों को compact JSONL में stream करता है।
Amcache reports को native JSONL जैसे ही अलग-अलग summary, file और device
records में विस्तारित किया जाता है। **JSONL mode** में, मौजूदा annotated records को सीधे संयुक्त किया जाता है।
सभी modes समान SIEM record संरचना का उपयोग करते हैं। Dataset native timestamps और आर्टिफ़ैक्ट
fields बनाए रखता है; यह कोई सामान्य event timestamp नहीं गढ़ता और न ही विषम आर्टिफ़ैक्ट को वैश्विक रूप से sort करता है।

`Findings` तालिका केवल पुराने रिपोर्ट में मौजूद होने पर सुरक्षित रखी जाती है; नया पार्सर आउटपुट इसे नहीं बनाता।

```bash
jq -c 'select(.Comp == "HOST1" and .Artifact == "prefetch")' parsed/timeline.jsonl
jq -r 'select(.Artifact == "mft") | .FullPath? // empty' parsed/timeline.jsonl
```

`manifest.json` अनुरोधित `JSON-Timeline` path और कोई भी `JSON-TimelineError` दर्ज करता है। इसके task
records, और `manifest.csv`, अभी भी बनाए रखे गए आर्टिफ़ैक्ट outputs की ओर संकेत करते हैं। सफल CSV केवल-timeline
jobs हटाई गई अस्थायी files के बजाय अंतिम JSONL file का संदर्भ देते हैं। यदि कोई parser विफल होता है, तो
run असफल रूप से समाप्त होता है और timeline में केवल सफल परिणाम होते हैं; इसे पूर्ण मानने से पहले manifests
और श्रेणी logs की जाँच करें। File-count/size summary output directory के अंदर की files को कवर करता है;
बाहरी timeline की रिपोर्ट अलग से `JSONL timeline: <FILE>` के रूप में की जाती है।

## प्रदर्शन { #performance }

Parser jobs अलग processes होते हैं, इसलिए CPU-भारी आर्टिफ़ैक्ट एक साथ चल सकते हैं और किसी
एक parser में क्षति पूरे run को समाप्त नहीं कर सकती। Default रूप से, Juntei logical CPU count का उपयोग करता है। जब साक्ष्य
धीमी disk पर हो या system में कम memory हो, तो concurrency सीमित करें:

```bash
juntei auto-parse -d evidence -o parsed -T 4
```

## उपयोग { #usage }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei auto-parse -d <EVIDENCE> -o <OUTPUT> [OPTIONS]

Web Server Sigma:
      --sigma               Scan IIS, Apache, Nginx and Tomcat requests with the bundled webserver Sigma rules
      --sigma-rules <PATH>  Also load webserver rules from a YAML file or directory (enables the scan)

Input:
  -d, --directory <EVIDENCE>       Evidence directory containing one or more collected Windows systems
      --max-depth <DEPTH>          Maximum directory depth at which to discover a Windows directory [default: 10]
      --vhdx                       Parse VHDX images natively on Linux, macOS and Windows (read-only; temporary disk space required)
      --e01                        Parse E01/Ex01 images natively (split images from their first segment; temporary disk space required)
      --temp-dir <DIR>             Directory for private image staging (default: output filesystem)
      --image-layout <LAYOUT>      Source layout for native directory indexes (auto detects Windows at the volume root) [default: auto] [possible values: auto, disk, collection]
      --map-drive <LETTER=VOLUME>  Assign a drive letter in one image, e.g. D=Volume-3 (repeatable)
      --no-log-replay              Read ESE databases without replaying transaction logs

Output:
  -o, --output <DIR>                  New directory in which to create per-computer results
  -t, --output-type <TYPE>            Output type: csv (default), json, or jsonl [default: csv]
  -j, --json-timeline <FILE>          Create a single JSONL timeline to import into a SIEM
  -Z, --timezone <OFFSET>             Display parsed timestamps using a fixed UTC offset (UTC by default) [default: +00:00]
  -C, --clobber                       Overwrite outputs in an existing directory (never deletes unrelated files)
  -x, --extract-defender-quarantined  Extract Defender-quarantined files
      --extract-rdp-tiles             Save each RDP bitmap cache tile as a BMP image too, not only the collages

Performance:
  -T, --threads <N>  Parser processes to run at once (default: logical CPU count)

Parsing:
      --code-page <NUMBER>  Windows code page for ANSI strings in LNK files, Jump Lists, ShellBags and OpenSaveMRU [default: 1252]
      --mft-slack           Recover the file names left in the slack of $MFT records

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

जहाँ व्यावहारिक हो, नई output directory का उपयोग करें। `-C` इस run के लिए केवल सटीक उत्पन्न
targets को हटाता या overwrite करता है, ताकि अब अनुपस्थित कोई आर्टिफ़ैक्ट पुराना परिणाम न छोड़ सके। यह
असंबंधित files या पूरे output tree को delete नहीं करता। यह parsing से पहले प्रत्येक computer की
`SecurityProducts/DefenderQuarantined/` और `LateralMovement/RdpCache/` directories, और पिछले flat layout की
आरक्षित `defender-quarantined/` directory को भी हटाता है, चाहे नया run `-x` या `--extract-rdp-tiles` का
उपयोग करे या नहीं।

पुराने flat layout से बदलते समय नई output directory का उपयोग करें। पुरानी CSV/JSON files
स्वचालित रूप से स्थानांतरित या delete नहीं की जातीं।

!!! danger "Extract किए गए Defender content को malware मानें"
    `-x, --extract-defender-quarantined` quarantined content को प्रत्येक computer की
    `SecurityProducts/DefenderQuarantined/` directory के अंतर्गत disk पर लिखता है। Recover की गई binary streams `.quarantined` पर समाप्त होती हैं, और Juntei
    execute permission हटा देता है। प्रत्येक binary security descriptor को ownership, permissions और SDDL के साथ एक पठनीय `.security_descriptor.txt`
    report भी मिलती है। Recover किए गए payloads को कभी execute न करें। एक पृथक
    विश्लेषण system का उपयोग करें और अपेक्षा रखें कि antivirus या EDR software recover किए गए content पर alert करेगा या उसे हटा देगा।

Report fields और उनकी forensic सीमाओं के लिए [recover किए गए security descriptor को पढ़ना](../artifacts/defender-quarantine.md#reading-the-recovered-security-descriptor)
देखें।

Auto-parse उपयोगकर्ताओं के remote connections (RDP, PuTTY, WinSCP और mapped drives) भी पढ़ता है।

## एक कालानुक्रमिक सुपर टाइमलाइन बनाएँ { #build-a-chronological-super-timeline }

पार्सिंग के बाद, दर्ज टाइमस्टैम्प को लेबल वाले ईवेंट में विस्तारित करने के लिए [`super-timeline`](super-timeline.md) का उपयोग करें। इन ईवेंट को सभी कंप्यूटरों और आर्टिफ़ैक्ट में एक साथ सॉर्ट करने के लिए `--sort` जोड़ें:

```bash
juntei super-timeline -d output/ -o SuperTimeline.csv --sort
```

मौजूदा `-j, --json-timeline` एक्सपोर्ट पहले की तरह नेटिव रिकॉर्ड की एक संयुक्त JSONL फ़ाइल ही है। यह पार्सरों के स्कीमा सुरक्षित रखता है; यह न तो टाइमस्टैम्प फ़ील्ड को विस्तारित करता है और न ही ईवेंट सॉर्ट करता है। साक्ष्य-स्तर की समीक्षा के लिए इसे और अलग-अलग पार्सरों के परिणामों को सुरक्षित रखें।

## PowerShell इतिहास { #powershell-history }

`PSReadLine` फ़ोल्डर में सीधे मौजूद `<Host>_history.txt` फ़ाइलें रिकर्सिव रूप से खोजी जाती हैं और VHDX/E01 स्टेजिंग में कॉपी होती हैं। फ़ोल्डर के बाहर इसी प्रत्यय वाली अन्य फ़ाइलें शामिल नहीं होतीं; बदले हुए नाम या स्थान वाली प्रतियाँ स्पष्ट रूप से `parse-file powershell-history -f <FILE>` से पार्स करें।

परिणाम `ShellHistory/PowerShellHistory.csv` (या चुने प्रारूप के लिए `.json`/`.jsonl`) में सहेजे जाते हैं, साथ में सामान्य मैनिफ़ेस्ट और पार्सर लॉग प्रविष्टियाँ होती हैं। `FileLastWriteTime` स्रोत फ़ाइल का संशोधन समय है, जिसमें मूल इमेज मेटाडेटा शामिल है; यह कभी कमांड निष्पादन समय नहीं है। `auto-parse -Z` अन्य आउटपुट समयों के साथ इसका प्रदर्शित ऑफ़सेट बदलता है; स्वतंत्र पार्सर में `-Z` विकल्प नहीं है। संयुक्त `-j` टाइमलाइन में इतिहास की पंक्तियाँ शामिल होती हैं। उनका कोई समय नहीं होता, इसलिए `super-timeline` उनसे कोई इवेंट नहीं बनाता और उन्हें बिना समय वाले रिकॉर्ड के रूप में गिनता है। [PowerShell इतिहास](../artifacts/powershell-history.md) देखें।

## PowerShell ट्रांसक्रिप्ट { #powershell-transcripts }

`PowerShell_transcript.*.txt` नाम वाली फ़ाइलें किसी भी फ़ोल्डर में खोजी जाती हैं और VHDX/E01 स्टेजिंग में कॉपी होती हैं। परिणाम `ShellHistory/PowerShellTranscripts.csv` (या चुने प्रारूप के लिए `.json`/`.jsonl`) में सहेजे जाते हैं। समय कंप्यूटर का स्थानीय समय है, बिना ऑफ़सेट के, इसलिए `-Z` उन्हें वैसे ही छोड़ देता है जैसे वे लिखे गए थे, और उन्हें टाइमलाइन में सही जगह रखने के लिए `super-timeline` को `--assume-offset` चाहिए। बिना शुरुआती समय वाली कमांड केवल पार्स किए गए परिणामों में रहती हैं। [PowerShell ट्रांसक्रिप्ट](../artifacts/powershell-transcripts.md) देखें।

## Unix शेल और REPL इतिहास { #unix-shell-and-repl-histories }

`.bash_history`, `.sh_history`, `.zsh_history`, `.zhistory`, `.local\share\fish\fish_history`, `.python_history` और `.node_repl_history` उपयोगकर्ता, सेवा और सिस्टम प्रोफ़ाइलों में और WSL डिस्ट्रीब्यूशन के होम फ़ोल्डरों (`rootfs\home\<user>` और `rootfs\root`, और पहली WSL रिलीज़ के `lxss\home\<user>` और `lxss\root`) में खोजी जाती हैं, और VHDX/E01 स्टेजिंग में कॉपी होती हैं। दूसरे फ़ोल्डरों में इन्हीं नामों वाली फ़ाइलें शामिल नहीं होतीं। परिणाम `ShellHistory/ShellHistory.csv` (या चुने प्रारूप के लिए `.json`/`.jsonl`) में सहेजे जाते हैं। समय UTC में हैं, इसलिए `-Z` उन्हें अपने ऑफ़सेट पर दिखाता है, और `super-timeline` समय वाली हर प्रविष्टि से एक इवेंट बनाता है। ज़्यादातर प्रविष्टियों का कोई समय नहीं होता, और वे केवल पार्स किए गए परिणामों में रहती हैं। [Unix शेल और REPL इतिहास](../artifacts/shell-history.md) देखें।

## Notepad टैब { #notepad-tabs }

`TabState` और `WindowState` फ़ोल्डरों में GUID के नाम वाली फ़ाइलें (`<GUID>.bin`, `<GUID>.0.bin` और `<GUID>.1.bin`) किसी भी प्रोफ़ाइल में खोजी जाती हैं, और VHDX/E01 स्टेजिंग में कॉपी होती हैं। दूसरे फ़ोल्डरों में इन्हीं नामों वाली फ़ाइलें शामिल नहीं होतीं। परिणाम `FileAndFolderOpening/NotepadTabs.csv` (या चुने प्रारूप के लिए `.json`/`.jsonl`) में सहेजे जाते हैं। संग्रहीत फ़ाइल समय UTC में हैं, इसलिए `-Z` उन्हें अपने ऑफ़सेट पर दिखाता है, और `super-timeline` हर टैब के संग्रहीत फ़ाइल समय से एक इवेंट बनाता है। [Notepad टैब](../artifacts/notepad-tabs.md) देखें।

## थंबनेल कैश { #thumbnail-caches }

`thumbcache_idx.db` सहित `thumbcache_*.db` फ़ाइलें किसी भी फ़ोल्डर में खोजी जाती हैं और VHDX/E01 स्टेजिंग में कॉपी होती हैं। परिणाम `FileExistence/Thumbcache.csv` (या चुने प्रारूप के लिए `.json`/`.jsonl`) में सहेजे जाते हैं, हर कैश किए गए थंबनेल के लिए एक पंक्ति। इमेज सहेजी नहीं जातीं; उनके लिए एकत्र किए गए `Explorer` फ़ोल्डरों पर `parse-file thumbcache --extract <DIR>` चलाएँ। केवल Windows Vista के इंडेक्स में समय होते हैं, यानी स्रोत फ़ाइलों के अंतिम संशोधन समय: `-Z` उन्हें अपने ऑफ़सेट पर दिखाता है, और `super-timeline` हर एक से एक इवेंट बनाता है। [थंबनेल कैश](../artifacts/thumbcache.md) देखें।
