# साक्ष्य संग्रह { #collecting-evidence }

Juntei Windows से पहले ही एकत्र की गई files को parse करता है। भरोसेमंद acquisition tool का उपयोग करें और जहाँ संभव हो मूल metadata सुरक्षित रखें।

[auto-parse --vhdx](../commands/auto-parse.md#vhdx-disk-images): Linux / macOS / Windows.

[auto-parse --e01](../commands/auto-parse.md#e01-and-ex01-disk-images): Linux / macOS / Windows.

## सामान्य स्थान { #common-locations }

| आर्टिफ़ैक्ट | सामान्य स्थान |
|---|---|
| Amcache | `C:\Windows\AppCompat\Programs\Amcache.hve` |
| `$MFT` | NTFS volume metadata file `C:\$MFT` |
| `$LogFile` | NTFS volume metadata file `C:\$LogFile` |
| Prefetch | `C:\Windows\Prefetch\*.pf` |
| USN Journal | NTFS metadata stream `C:\$Extend\$UsnJrnl:$J` |
| SRUM | `C:\Windows\System32\sru\SRUDB.dat` |
| User Access Logging (Windows Server) | `C:\Windows\System32\LogFiles\Sum\` |
| Internet Explorer और लेगेसी Edge (WebCache) | `%LOCALAPPDATA%\Microsoft\Windows\WebCache\` |
| Windows Search index | `C:\ProgramData\Microsoft\Search\Data\Applications\Windows\Windows.edb` (Windows 7 से 11 21H2 तक; 22H2 से `Windows.db` और `Windows-gather.db`) |
| Windows टाइमलाइन | `%LOCALAPPDATA%\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db`, उसकी `-wal` और `-shm` files के साथ |
| Windows सूचनाएँ | `%LOCALAPPDATA%\Microsoft\Windows\Notifications\wpndatabase.db`, उसकी `-wal` और `-shm` files के साथ |
| Outlook | `%LOCALAPPDATA%\Microsoft\Outlook\*.ost`, `%USERPROFILE%\Documents\Outlook Files\*.pst` (Outlook 2010 से पहले `%LOCALAPPDATA%\Microsoft\Outlook\*.pst`), `%APPDATA%\Microsoft\Templates\*.oft`, और `.msg` files, वे जहाँ कहीं भी save की गई हों |
| वेब ब्राउज़र | `%LOCALAPPDATA%\Google\Chrome\User Data\`, `%LOCALAPPDATA%\Microsoft\Edge\User Data\`, `%APPDATA%\Mozilla\Firefox\Profiles\` और अन्य browsers के profile folders |
| LNK / Recent | `%APPDATA%\Microsoft\Windows\Recent\*.lnk` और अन्य उपयोगकर्ता/system स्थान |
| Jump Lists | `%APPDATA%\Microsoft\Windows\Recent\AutomaticDestinations` और `CustomDestinations` |
| RDP बिटमैप कैश | `%LOCALAPPDATA%\Microsoft\Terminal Server Client\Cache\` |
| Recycle Bin | हर volume पर `$Recycle.Bin\<SID>\$I*` और `$R*` |
| ShimCache | `SYSTEM` hive: `...\Session Manager\AppCompatCache\AppCompatCache` |
| Defender quarantine | `C:\ProgramData\Microsoft\Windows Defender\Quarantine` |
| Active Directory database (domain controllers) | `C:\Windows\NTDS\ntds.dit`, साथ में `edb*.log` और `edb.chk` |
| SYSVOL (domain controllers) | `C:\Windows\SYSVOL\domain\Policies\` (migrated domains पर `SYSVOL_DFSR`) |
| समूह नीति cache और स्थानीय नीति | `C:\Windows\System32\GroupPolicy\` |
| Machine registry | `C:\Windows\System32\config\SYSTEM`, `SOFTWARE`, `SAM`, `SECURITY` |
| User registry | `%USERPROFILE%\NTUSER.DAT`, `%LOCALAPPDATA%\Microsoft\Windows\UsrClass.dat` |

## Files जिन्हें साथ रखना आवश्यक है { #files-that-must-travel-together }

नीचे दिए गए ESE डेटाबेस के लिए Juntei डिफ़ॉल्ट रूप से ट्रांज़ैक्शन लॉग को मेमोरी में रीप्ले करने की कोशिश करता है। हर डेटाबेस के साथ उससे मेल खाने वाले लॉग का पूरा क्रम और चेकपॉइंट फ़ाइल एकत्र करें। अगर रीप्ले संभव नहीं है तो Juntei कारण बताता है और मूल डेटाबेस पढ़ता है। यह मानने से पहले कि हाल के बदलाव शामिल हैं, रीप्ले की स्थिति जाँचें।

- Registry hives को साथ की `.LOG`, `.LOG1` और `.LOG2` files के साथ संग्रहित करें। Hive dirty होने पर Juntei
  registry commands और ShimCache के लिए logs को replay कर सकता है।
- SRUM का `SRUDB.dat` उसके बगल वाले `SRU*.log` transaction logs और `SRU.chk` के साथ संग्रहित करें। Database dirty
  होने पर Juntei logs को memory में replay करता है; उनके बिना, केवल logs में मौजूद records उपलब्ध नहीं होते।
- जहाँ संभव हो, `$MFT` को `$Extend/$J` के साथ संग्रहित करें। USN record parent file references संग्रहीत करता है,
  पूर्ण path नहीं; MFT path resolution को बेहतर बनाता है।
- `$LogFile` को उसी volume के `$MFT` के साथ, समय में यथासंभव निकट, संग्रहित करें। `$LogFile` तेज़ी से
  wrap होता है; बाद में संग्रह करने पर पहले के redo/undo records पूरी तरह खो सकते हैं।
- Account और Wi-Fi profile नामों को resolve करने के लिए SRUM को मेल खाने वाले `SOFTWARE` hive के साथ संग्रहित करें।
- पूरी User Access Logging `Sum` directory संग्रहित करें: `SystemIdentity.mdb` roles के नाम देता है और वार्षिक
  `{GUID}.mdb` databases को सूचीबद्ध करता है। SRUM की तरह, dirty database के बगल वाले `Svc*.log` transaction
  logs और `Svc.chk` को Juntei replay करता है।
- Browser databases को उनके बगल वाली `-wal` files (`places.sqlite-wal`, `cookies.sqlite-wal`) के साथ
  संग्रहित करें: सबसे नए बदलाव, और वे पुराने page versions जिनसे deleted entries recover की जाती हैं, केवल
  तब तक वहाँ रहते हैं जब तक browser checkpoint नहीं करता।
- `ActivitiesCache.db` को उसके बगल वाली `ActivitiesCache.db-wal` file के साथ संग्रहित करें। Service सबसे
  नई activities `-wal` file में रखती है, और Windows 11 पर हर table वहीं हो सकती है जबकि database file एक
  खाली page होती है।
- `wpndatabase.db` को उसके बगल वाली `wpndatabase.db-wal` file के साथ संग्रहित करें: सबसे नई
  notifications और pages के वे पुराने versions जिनसे deleted notifications recover की जाती हैं, तब तक
  `-wal` file में रहते हैं जब तक SQLite log को database में copy नहीं कर देता, जो default रूप से तब होता
  है जब log में लगभग 1,000 pages हो जाते हैं।
- पूरा `WebCache` folder संग्रहित करें: उपयोगकर्ता के logged on रहते Windows `WebCacheV01.dat` को खुला
  रखता है, और उसके सबसे नए बदलाव केवल `V01*.log` transaction logs में होते हैं, जिन्हें Juntei memory में replay करता है।
- Windows Search का पूरा `Applications\Windows` folder किसी image, volume shadow copy से, या `WSearch`
  service को रोकने के बाद संग्रहित करें: service के चलते रहते `Windows.edb` खुला रहता है, और उसके सबसे नए
  बदलाव केवल `MSS*.log` transaction logs में होते हैं, जिन्हें Juntei memory में replay करता है। Windows 11 22H2 और
  बाद में, `Windows.db` और `Windows-gather.db` के सबसे नए बदलाव उनकी `-wal` files में होते हैं, जिन्हें
  Juntei पढ़ता है: उन्हें भी संग्रहित करें।
- Outlook की OST और PST files को Outlook बंद करके, या disk image या volume shadow copy से संग्रहित
  करें: Outlook चलते समय उन्हें खुला रखता है। Default folders के बाहर भी PSTs खोजें: उपयोगकर्ता archives को
  अन्य folders, drives और file shares पर ले जाते हैं।
- पूरा Defender `Quarantine` tree संग्रहित करें ताकि Entries, ResourceData और Resources का मिलान किया जा सके।
- किसी domain controller का पूरा NTDS folder (`ntds.dit`, हर `edb*.log` और `edb.chk`) एक ही समय पर,
  उसी domain controller के SYSVOL के साथ संग्रहित करें। Database के सबसे नए बदलाव केवल logs में हो सकते
  हैं, जिन्हें Juntei memory में replay करता है:
  [Dirty database](../commands/gpo-analysis.md#a-dirty-database) देखें।

## Live system के लिए सावधानियाँ { #live-system-cautions }

Copy के दौरान खुली files बदल सकती हैं। Registry hives और ESE databases आंतरिक रूप से dirty हो सकते हैं।
ShimCache अपनी सबसे नई in-memory entries को shutdown तक flush नहीं कर सकता। Volume snapshots या raw access का उपयोग करने वाला
forensic collection tool सामान्य file copy से बेहतर है।

## सुरक्षा { #safety }

साक्ष्य में malware, exploit samples, दुर्भावनापूर्ण LNK files और spreadsheet-formula text हो सकते हैं।
एक पृथक system पर विश्लेषण करें, recover किए गए streams को execute न करें, और `--extract` का उपयोग केवल तभी करें जब आप
खतरनाक content को संभालने का इरादा रखते हों। अछूते source को अलग से सुरक्षित रखें।
