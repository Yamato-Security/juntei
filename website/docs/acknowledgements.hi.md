# आभार { #acknowledgements }

Juntei इसलिए अस्तित्व में है क्योंकि DFIR और open-source समुदायों ने parser, फ़ॉर्मैट शोध,
संदर्भ आउटपुट, specification और परीक्षण साक्ष्य प्रकाशित किए। नीचे दिए गए projects ने implementation,
सत्यापन, field naming या विश्लेषक के अपेक्षित आउटपुट को दिशा दी। सूची में होने का अर्थ यह नहीं है कि
उनका code Juntei में शामिल है; प्रत्येक project की license के लिए उसी project को देखें।

## Yamato Security द्वारा अनुरक्षित parser आधार { #parser-foundations-maintained-by-yamato-security }

| Juntei क्षेत्र | अनुरक्षित parser | Upstream/आधार |
|---|---|---|
| Amcache | [ys-amcache-parser](https://github.com/Yamato-Security/ys-amcache-parser) | [Security Ronin amcache-forensic](https://github.com/SecurityRonin/amcache-forensic) |
| `$MFT` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (`mft` crate) | [Omer Ben-Amram mft](https://github.com/omerbenamram/mft) |
| Prefetch | [ys-prefetch-parser](https://github.com/Yamato-Security/ys-prefetch-parser) | [ForensicRS frnsc-prefetch](https://github.com/ForensicRS/frnsc-prefetch) |
| USN जर्नल | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (`usn` crate) | [Sootmark usn](https://github.com/Sootmark/usn) |
| NTFS `$LogFile` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (`logfile` crate) | [Sootmark ntfslog](https://github.com/Sootmark/ntfslog) |
| डायरेक्टरी इंडेक्स (`$I30`) | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (`mft` crate, `i30` module) | नीचे श्रेय दिया गया index-slack शोध |
| NTFS `$Boot`, `$Secure:$SDS` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (`boot` और `secure` crates) | Microsoft का MS-DTYP और नीचे श्रेय दिया गया NTFS शोध |
| SRUM, UAL / ESE | [ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) | [Sootmark srum](https://github.com/Sootmark/srum) और [ese](https://github.com/Sootmark/ese) |
| वेब ब्राउज़र / SQLite | [ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) | [Sootmark browser](https://github.com/Sootmark/browser), [sqlite](https://github.com/Sootmark/sqlite) और [plist](https://github.com/Sootmark/plist) |
| LNK | [ys-lnk-parser](https://github.com/Yamato-Security/ys-lnk-parser) | [Sootmark shell](https://github.com/Sootmark/shell) |
| Jump Lists | [ys-jump-lists-parser](https://github.com/Yamato-Security/ys-jump-lists-parser) | Sootmark shell का compound-file और Jump List कार्य |
| ShimCache | [ys-shimcache-parser](https://github.com/Yamato-Security/ys-shimcache-parser) | [Security Ronin shimcache-forensic](https://github.com/SecurityRonin/shimcache-forensic) |
| Defender | [ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser) | [Sootmark defender](https://github.com/Sootmark/defender) |
| Outlook | [ys-outlook-parser](https://github.com/Yamato-Security/ys-outlook-parser) | [Microsoft outlook-pst-rs](https://github.com/microsoft/outlook-pst-rs) |
| VHDX डिस्क इमेज (`mount`, `auto-parse --vhdx`) | [ys-vhdx-parser](https://github.com/Yamato-Security/ys-vhdx-parser) (Security Ronin `vhdx-core`) और [ntfs-core](https://github.com/SecurityRonin/ntfs-forensic), जिन्हें [fuser](https://github.com/cberner/fuser) के ज़रिए serve किया जाता है | Microsoft का MS-VHDX |
| E01 / Ex01 (`mount`, `auto-parse --e01`) | [ys-e01-parser](https://github.com/Yamato-Security/ys-e01-parser) | [ewf-image](https://github.com/ebrig/ewf-image) (Apache-2.0); [libewf](https://github.com/libyal/libewf) (EWF1/EWF2) |
| रेजिस्ट्री | [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser) | नीचे श्रेय दिया गया registry-format और recovery शोध |

## संदर्भ tools और स्वतंत्र सत्यापन { #reference-tools-and-independent-validation }

- [WMI रिपॉज़िटरी](artifacts/wmi-repository.md) — ऑफ़लाइन डिकोडर और उसके परीक्षण बनाने में फ़ॉर्मैट के विवरण और स्वतंत्र नतीजों का उपयोग किया गया। [Joachim Metz, dtformats](https://github.com/libyal/dtformats/blob/main/documentation/WMI%20repository%20file%20format.asciidoc) · [Mandiant FLARE, python-cim](https://github.com/mandiant/flare-wmi/tree/master/python-cim) · [Sootmark WMI](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)
- Hexastrike के [**PyrsistenceSniper**](https://github.com/hexastrike/PyrsistenceSniper) ने native Rust
  `persistence-hunter` command के लिए persistence check catalogue, default allowlist, LOLBAS snapshot और
  संदर्भ व्यवहार प्रदान किया। इसकी MIT license और copyright notice
  `THIRD_PARTY_NOTICES/PyrsistenceSniper-LICENSE.txt` में सुरक्षित रखी गई हैं। मूल
  [PersistenceSniper](https://github.com/last-byte/PersistenceSniper) ने इस Python project को प्रेरित किया;
  पूरी वंश-परंपरा के लिए [पर्सिस्टेंस आभार](persistence-hunter/acknowledgements.md) देखें।

- Vincent Thiberville का [**Boreal**](https://github.com/vthib/boreal) YARA-संगत Rust इंजन है, जो `yara-scan` कमांड में कंपाइल किया गया है (MIT या Apache-2.0; इसकी सूचना `THIRD_PARTY_NOTICES/crates.txt` में है)।
- YARAHQ के अंतर्गत Florian Roth द्वारा अनुरक्षित [**YARA Forge**](https://github.com/YARAHQ/yara-forge) उन Core, Extended और Full नियम पैकेजों को संकलित करता है जिन्हें `yara-scan` अनुरोध पर डाउनलोड करता है। नियम अपने-अपने लेखकों की कृति बने रहते हैं और उनके अपने लाइसेंस के अधीन हैं; Juntei डाउनलोड किए गए स्रोत को हर परिणाम सेट के साथ सहेजता है।
- Florian Roth और Thomas Patzke द्वारा बनाया गया और SigmaHQ समुदाय द्वारा अनुरक्षित [**Sigma**](https://github.com/SigmaHQ/sigma), `parse-file iis --sigma` और `auto-parse --sigma` का नियम फ़ॉर्मैट है। Kumade के साथ साझा किए गए बंडल [IIS नियमों](https://github.com/Yamato-Security/iis-sigma-rules) में SigmaHQ के वेब सर्वर नियम और BLuef0x27, OffSeq, Lars Ostmann और Axon Consulting Services के काम से अनुकूलित नियम शामिल हैं। [IIS नियमों के स्रोत](https://github.com/Yamato-Security/juntei/blob/main/THIRD_PARTY_NOTICES/iis/README.md) हर एक का श्रेय देते हैं। Johannes Pohl के [**sigma-rust**](https://github.com/jopohl/sigma-rust) का Yamato Security द्वारा अनुरक्षित [fork](https://github.com/Yamato-Security/sigma-rust) इन नियमों का मूल्यांकन करता है, जिसमें correlation नियम भी शामिल हैं।
- Omer Ben-Amram का [**evtx**](https://github.com/omerbenamram/evtx) उन event logs को पढ़ता है जिनसे `persistence-hunter` के बदलाव के समय मिलते हैं, और `carve-evtx` द्वारा पुनर्प्राप्त chunks के रिकॉर्ड भी पढ़ता है।

- Maxim Suhanov के **regf specification** और **yarp** ने registry संरचनाओं, transaction-log
  replay और हटाए गए record की recovery को दिशा दी; उनका **dfir_ntfs** INDX records और
  index-slack carving के लिए संदर्भ था।
- Harel Segev का **INDXRipper** index slack से फ़ाइल नाम carve करने के लिए एक अतिरिक्त संदर्भ है।
- **dfir_ntfs**, Joakim Schicht के **LogFileParser** और Stroz Friedberg के **ntfs-linker** ने
  `$LogFile` के सत्यापन और व्याख्या को दिशा दी; Velocidex के **go-ntfs** ने सार्वजनिक NTFS परीक्षण साक्ष्य प्रदान किए।
- Joachim Metz / libyal projects **libregf**, **libfsntfs**, **libscca**, **libfwsi**, **libesedb** और
  **libpff** विस्तृत फ़ॉर्मैट शोध और स्वतंत्र parsing संदर्भ प्रदान करते हैं।
- Fox-IT के **dissect.esedb**, **dissect.ntfs** और **dissect.target** ने सत्यापन के दौरान उपयोग की गई
  SRUM, UAL, `$Secure:$SDS`, SAM और Defender की स्वतंत्र व्याख्याएँ प्रदान कीं।
- Stroz Friedberg का **SIDR** और libyal का `esedbexport` Windows Search index की स्वतंत्र readings थे, साथ में
  उसकी tables पर libyal के **esedb-kb** notes और record format के लिए Microsoft का प्रकाशित
  **Extensible Storage Engine** source। Python का **sqlite3** module और Fox-IT के **dissect.target** का
  `search` plugin उसके SQLite रूप की स्वतंत्र readings थे।
- **The Sleuth Kit** का `fsstat` उन volumes के NTFS boot sectors के लिए संदर्भ था जो
  `mkntfs` से बनाए गए थे।
- Eric Zimmerman के कुछ tools ने तुलना में उपयोग किए गए field नाम और परीक्षक की अपेक्षाएँ स्थापित कीं।
- **regipy**, **python-registry**, **Notatin** और **artemis** ने registry implementations,
  परीक्षण या नमूना व्याख्याएँ प्रदान कीं।
- **LnkParse3**, AbdulRhmanAlfaifi के **lnk_parser** और **jumplist_parser**, तथा JLECmd ने
  स्वतंत्र LNK/Jump List व्यवहार और सार्वजनिक test cases प्रदान किए।
- Security Ronin के **prefetch-forensic** और **forensicnomicon** project ने Juntei के
  उच्च-मूल्य वाले Prefetch/Amcache/ShimCache observations को दिशा दी।
- **defender-dump** और dissect.target, Defender quarantine संरचनाओं और सुरक्षित extraction व्यवहार को
  समझने के लिए अलग implementations प्रदान करते हैं।
- Orange Cyberdefense के **wddh-parser** ने Defender detection history format को स्पष्ट किया, और उसके
  samples के साथ वे values भी मिलती हैं जो WMI ने उनके लिए report कीं। Plaso का `windefender_history` parser और
  Velociraptor का `Windows.Applications.DefenderHistory` artifact स्वतंत्र संदर्भ रहे।
- Intrinsec का **mplog_parser** Defender के protection logs के लिए संदर्भ रहा, और साथ में उनकी entries के
  **CrowdStrike** और **artefacts.help** द्वारा दिए गए विवरण भी; DFIR Artifact Museum ने सार्वजनिक logs
  प्रदान किए।
- **Plaso**, **Chainsaw** और **Velociraptor** ने कई आर्टिफ़ैक्ट में parser तुलना, परीक्षण साक्ष्य या
  संग्रह-केंद्रित संदर्भ व्यवहार प्रदान किया।
- Obsidian Forensics का **Hindsight** और Velocidex की **SQLiteHunter** definitions browser history,
  downloads, cookies और form history के लिए संदर्भ रहीं।
- **Plaso** का `windows_timeline` parser, Velocidex की **SQLiteHunter** ActivitiesCache definition और
  **dissect.target** का activitiescache plugin Windows टाइमलाइन database के लिए संदर्भ रहे, और Plaso तथा
  dissect.database ने स्वतंत्र readings दीं; DFIR Artifact Museum ने अपने सार्वजनिक test databases उपलब्ध
  कराए।
- **dissect.target** का `cam` plugin और उसका test database Capability Access Manager के databases के लिए
  संदर्भ रहे।
- **Plaso** का EventTranscript parser और उसका test database डायग्नोस्टिक डेटा (`EventTranscript.db`) के
  लिए संदर्भ रहे; Plaso का test database Juntei के tests में है।
- **Plaso** का `windows_push_notification` parser और Velocidex की **SQLiteHunter** notification service
  definition, साथ में **Velociraptor** के लिए Zane Gittins का `Windows.Forensics.NotificationsDatabase`
  artifact, Microsoft के toast, tile और badge schemas के documentation के साथ Windows notification
  database के लिए संदर्भ रहे; Plaso का test database Juntei के tests में शामिल है।
- Fox-IT का **dissect.database** `ntds.dit` में Active Directory accounts की स्वतंत्र reading रहा, और
  Fortra के **impacket** का ESE reader `link_table` की दूसरी reading रहा।
  dissect.database के tests ने GOAD lab का domain controller और AD LDS databases उपलब्ध कराए।
- Fortra का **impacket** (उसका `dpapi` module और `secretsdump`) DPAPI master keys, CREDHIST, credentials,
  vaults, Wi-Fi keys और `DPAPI_SYSTEM` की स्वतंत्र reading रहा, और DPAPI तथा Credential
  Manager structures पर Microsoft का documentation formats के लिए संदर्भ रहा। Chromium के app-bound encryption पर प्रकाशित research
  उसके key flags के लिए संदर्भ रहा।
- Fox-IT का **dissect.database** `certlog` tool और उसके tests में William Billaud का सार्वजनिक CA database,
  Microsoft का [MS-CSRA](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/), और **Velociraptor** तथा **artemis** के
  CA database readers AD CS certification authority databases के लिए संदर्भ रहे; Python के **cryptography**
  package के साथ dissect.database ने स्वतंत्र reading दी। SpecterOps के *Certified Pre-Owned* research ने उस
  certificate template abuse का वर्णन किया जिसे identity notes खोजते हैं।
- .NET CLR usage log tampering पर **bohops** का research इस बात के लिए संदर्भ रहा कि runtime usage logs कब
  लिखता है, और `NGenAssemblyUsageLog` setting के लिए भी।
- AbdulRhman Alfaifi का **CryptnetURLCacheParser** और `wincrypt.h` की URL cache structures पर Microsoft का
  documentation CryptnetUrlCache के लिए संदर्भ रहे।
- AboutDFIR पर Andrew Rathbun का write-up और उनका **PCAParser**, **Sygnia** का research और **Plaso** के PCA
  parsers प्रोग्राम संगतता सहायक लॉग के लिए संदर्भ रहे; DFIR Artifact Museum ने सार्वजनिक files उपलब्ध
  कराईं।
- **Plaso** का PowerShell transcript parser और उसके English और German test transcripts, उन्हें लिखने वाले
  PowerShell source code के साथ, PowerShell ट्रांसक्रिप्ट के लिए संदर्भ रहे।
- **Plaso** के bash, zsh और fish history parsers और उनकी test files shell histories के लिए संदर्भ रहे, साथ
  में bash, zsh, fish, ksh93, CPython, libedit और Node.js का source code भी, जो इन histories को लिखते और
  पढ़ते हैं।
- **Plaso** का Windows Firewall parser और उसका test log, log के fields पर Microsoft के documentation के साथ,
  Windows फ़ायरवॉल लॉग के लिए संदर्भ रहे; plaso का test log Juntei के tests में है।
- ogmini की **Notepad-State-Library** (MIT) और उनके blog posts Windows 11 Notepad की tab और window files के लिए संदर्भ रहे, साथ में AbdulRhman Alfaifi का write-up *Exploring Windows Artifacts: Notepad Files*, उनका **notepad_parser** (MIT या Apache-2.0) और **Velociraptor** का `Windows.Forensics.NotepadParser` artifact भी। Notepad-State-Library और notepad_parser की सार्वजनिक test files Juntei के tests में हैं, और notepad_parser एक स्वतंत्र reading रहा।
- Microsoft का Task Scheduler schema scheduled task files के लिए संदर्भ रहा; DFIR Artifact Museum ने
  Windows 10 और Windows Server 2022 की सार्वजनिक task files उपलब्ध कराईं। Task Scheduler 1.0 की `.job` files
  के लिए Microsoft के
  [MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18)
  का .JOB file format संदर्भ रहा, और **Plaso** का `winjob` parser दूसरा संदर्भ; Plaso की `wintask.job` test file
  Juntei के tests में है।
- **Apache httpd**, **Nginx** और **Apache Tomcat** के documentation और source code web server access logs के लिए
  संदर्भ रहे, और **Plaso** का Apache access log parser एक स्वतंत्र reading; Plaso की `apache_access.log` test file
  और DFIR Artifact Museum का एक Nginx log Juntei के tests में हैं।
- Abel Cheung का **rifiuti2**, libyal के **dtformats** में इस format के documentation के साथ,
  रीसायकल बिन की `$I` files के लिए संदर्भ रहा।
- Alexis Brignoni के **DLEAPP** ने AnyDesk lab logs उनके अपेक्षित परिणामों और मापे गए encodings और clocks के
  साथ प्रदान किए। **Plaso** के TeamViewer parsers और test files, Synacktiv का लेख *Legitimate RATs*, DFIR
  Artifact Museum में उसके lab logs के अंशों के साथ, और Fox-IT के **dissect.target** remote access plugins
  AnyDesk, TeamViewer, Splashtop और RustDesk logs के लिए संदर्भ रहे। Ransomware हमलों में दुरुपयोग किए गए
  वैध tools पर JPCERT/CC और Trend Micro के JSAC 2023 विश्लेषण ने एक Japanese computer पर Atera का command
  log दिखाया।
- Mandiant का **BitsParser** (Apache-2.0) और ANSSI का **bits_parser** (MIT) BITS queues के job और file
  records के लिए संदर्भ रहे। BitsParser `qmgr.db` की एक स्वतंत्र reading भी था, और Fox-IT के
  **dissect.esedb** ने तुलना के लिए लिखी गई एक दूसरी decoding के लिए rows पढ़ीं।
- ANSSI का **bmc-tools** और इस format पर उसका CERT-FR bulletin, BSI का **RdpCacheStitcher**,
  **Velociraptor** का RDPCache artifact और **dissect.target** का RDP cache plugin, **FreeRDP** के
  persistent bitmap cache और interleaved RLE decoder के साथ, RDP bitmap caches के लिए संदर्भ रहे।
- Windows Explorer thumbnail cache format पर Joachim Metz का **libwtcdb** documentation, Eric Kutcher का
  **Thumbcache Viewer** और Fox-IT का **dissect.thumbcache** thumbnail caches के लिए संदर्भ रहे, और
  dissect.thumbcache एक स्वतंत्र reading भी रहा। Yogesh Khatri के research ने, जो उनके **Velociraptor**
  ThumbCache artifact में प्रकाशित है, computer की अपनी disks से बाहर की फ़ाइलों के identifiers का वर्णन किया।
  DFIR Artifact Museum ने सार्वजनिक Windows 10 और 11 caches दिए, और dfirlabs के Greendale specimens ने Windows 7
  caches उनके Windows Search index के साथ दिए।

## Specification और शोध { #specifications-and-research }

हम Shell Links, Compound Binary Files, NTFS/SAM protocols, registry/service/task संरचनाओं, Remote Desktop
Protocol और API documentation के लिए Open Specifications प्रकाशित करने हेतु Microsoft का धन्यवाद करते हैं। हम
AppCompatCache, Amcache, SRUM, Prefetch, registry और NTFS forensic शोध के उन लेखकों का भी धन्यवाद करते हैं
जिन्होंने इन आर्टिफ़ैक्ट को practitioners के लिए समझने योग्य बनाया।

समूह नीति विश्लेषण Microsoft के
[MS-ADTS](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-adts/),
[MS-DRSR](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-drsr/),
[MS-GPOL](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/),
[MS-GPPREF](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gppref/) और
[MS-GPREG](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpreg/) का पालन करता है।

## परीक्षण साक्ष्य { #test-evidence }

Andrew Rathbun के
[DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum), NIST CFReDS, Plaso,
rifiuti2, Regipy, Artemis, Orange Cyberdefense के wddh-parser, parser test repositories और अन्य उचित रूप से licensed संग्रहों के सार्वजनिक साक्ष्य
वास्तविक Windows डेटा के विरुद्ध regression testing को संभव बनाते हैं। Juntei शामिल की गई test files के
साथ attribution/license notes रखता है। Domain controller database James Smith के
[The Case of the Stolen Szechuan Sauce](https://dfirmadness.com/the-stolen-szechuan-sauce/) से आता है, जिसे
DFIR Artifact Museum उनकी अनुमति से पुनर्वितरित करता है।

## योगदानकर्ता { #contributors }

Juntei और Yamato Security parser के प्रत्येक योगदानकर्ता, reviewer, issue reporter और उस उपयोगकर्ता
का धन्यवाद जिसने edge cases उपलब्ध कराए। वर्तमान योगदानकर्ताओं की सूची GitHub पर
[Juntei contributors page](https://github.com/Yamato-Security/juntei/graphs/contributors) पर उपलब्ध है।

## License { #license }

Juntei को
[Reciprocal Public License 1.5](https://github.com/Yamato-Security/juntei/blob/main/LICENSE)
(RPL-1.5) के अंतर्गत जारी किया गया है और इसका copyright Shirofune Security Co., Ltd. के पास है। संस्करण
1.0.0 से पहले इसका source code AGPLv3 के अंतर्गत प्रकाशित किया गया था। जिन crates तथा अन्य third-party
code और डेटा से यह बनाया गया है, उनकी licenses
[`THIRD_PARTY_NOTICES`](https://github.com/Yamato-Security/juntei/tree/main/THIRD_PARTY_NOTICES) में हैं।
