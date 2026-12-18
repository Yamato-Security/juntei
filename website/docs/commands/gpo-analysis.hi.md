# समूह नीति विश्लेषण { #group-policy-analysis }

जो हमलावर किसी domain पर नियंत्रण कर लेते हैं, वे अक्सर एक साथ हर computer तक पहुँचने के लिए समूह नीति (Group
Policy) का उपयोग करते हैं: किसी GPO में रखा गया immediate scheduled task, startup script या नया local
administrator उन सभी computers पर अगले policy refresh पर चलता है जिन पर वह GPO लागू होता है। `juntei gpo-analysis`
किसी domain controller के `ntds.dit` से समूह नीति को offline दोबारा बनाता है, और आपके पास SYSVOL और संग्रहित
computers हों तो उनका भी उपयोग करता है, ताकि इन प्रश्नों के उत्तर मिल सकें:

- कौन-से GPOs मौजूद हैं, कौन-से बदले, हर setting कब बदली और किस domain controller पर;
- वे क्या करते हैं (scheduled tasks, scripts, local groups, services, registry values, user rights);
- वे कहाँ linked हैं, और उन्हें कौन edit कर सकता है;
- वे किन पर लागू होते हैं, और हर संग्रहित computer के अनुसार उसने क्या लागू किया;
- क्या एक स्रोत में मौजूद है पर दूसरे में नहीं (केवल SYSVOL में मौजूद GPO, किसी अनुपस्थित GPO का link, dirty
  database के केवल transaction logs में मौजूद GPO)।

[समूह नीति मार्गदर्शिका](../artifacts/group-policy-ad.md) साक्ष्य, हर table, और हर मान पर कितना भरोसा किया जा सकता
है, इसकी व्याख्या करती है।

## उपयोग { #usage }

```text
Version: 1.3.1 (IIS Armageddon Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei gpo-analysis -f <NTDS.DIT> -o <DIR> [OPTIONS]

Input:
  -d, --directory <DIR>  Evidence directory: its ntds.dit databases, SYSVOL and collected computers are used
  -f, --file <FILE>      File path to one ntds.dit (the transaction logs beside it are searched as well)
      --sysvol <DIR>     SYSVOL: a Policies folder, the SYSVOL folder or a collection holding it
      --hosts <DIR>      Collected computers whose registry and Group Policy cache confirm what applied
      --no-log-replay    Read ntds.dit without replaying logs. Still search the logs for GPO GUIDs

Output:
  -o, --output <DIR>        Directory to save the tables in
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl
  -C, --clobber             Overwrite files when saving
      --affected-limit <N>  Save at most this many Affected rows per GPO (the counts in GPOs stay complete)
      --no-affected         Leave out the Affected table (the counts in GPOs stay complete)

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

## उदाहरण { #examples }

```bash
# A domain controller's database alone
juntei gpo-analysis -f DC01/C/Windows/NTDS/ntds.dit -o gpo

# With SYSVOL and the collected computers
juntei gpo-analysis -f DC01/C/Windows/NTDS/ntds.dit --sysvol DC01/C/Windows/SYSVOL --hosts collection/ -o gpo

# A collection: the databases, SYSVOL and the computers are found in it
juntei gpo-analysis -d collection/ -o gpo -t jsonl

# A large domain: keep every count, save at most 1,000 Affected rows per GPO
juntei gpo-analysis -f ntds.dit -o gpo --affected-limit 1000
```

## इनपुट { #inputs }

- `-f` एक `ntds.dit` फ़ाइल पढ़ता है और उसके ट्रांज़ैक्शन लॉग और चेकपॉइंट खोजता है।
- `-d` directory के अंतर्गत हर `ntds.dit` (कई databases होने पर हर database के लिए output का एक
  subfolder), SYSVOL के GPO folders (`Policies\{GUID}`, `SYSVOL_DFSR` के अंतर्गत भी) और हर संग्रहित computer
  पढ़ता है, जिन्हें उसी तरह खोजा जाता है जैसे `auto-parse` खोजता है।
- `--sysvol` SYSVOL का स्थान बताता है जब वह कहीं और हो: एक `Policies` folder, `SYSVOL` folder, या कोई
  collection जिसमें वह हो। DFS Replication के private folders (`DfsrPrivate`) में मौजूद copies भी पढ़ी जाती हैं
  और उन पर उसी रूप में label लगाया जाता है।
- `--hosts` computers के collection का स्थान बताता है। Juntei हर computer का `SOFTWARE` hive, उसके
  उपयोगकर्ताओं के `NTUSER.DAT`, उसका समूह नीति cache और उसकी स्थानीय नीति (`System32\GroupPolicy`) पढ़ता है, और
  hives के transaction logs replay करता है।

`ntds.dit` और SYSVOL अलग-अलग ड्राइव पर होने पर भी `auto-parse`, `Netlogon\Parameters\SysVol` में दर्ज SYSVOL पथ का उपयोग करता है। वह फ़ोल्डर चुनें जिसमें डोमेन कंट्रोलर के सभी वॉल्यूम हैं। `gpo-analysis -d` अन्य प्रतियों को `Files` और `Settings` में सूचीबद्ध करता है और उन्हें तुलना से बाहर रखने का कारण `Problems` में बताता है। किसी विशेष जोड़ी की तुलना के लिए `-f` के साथ `--sysvol` का उपयोग करें।

नीति files और computers की समूह नीति स्थिति `parse-file group-policy` और `parse-registry group-policy` के
parsers से पढ़ी जाती हैं; देखें
[समूह नीति की फ़ाइलों और रजिस्ट्री में उसकी स्थिति की guide](../artifacts/group-policy.md)।

कुछ भी decrypt नहीं किया जाता: password hashes और database की encryption key कभी नहीं पढ़ी जातीं, और समूह नीति
वरीयताओं (Group Policy Preferences) के `cpassword` को उसके मान के बिना केवल मौजूद होने के रूप में रिपोर्ट किया जाता
है। Inputs को केवल पढ़ा जाता है, और output directory उनके बाहर होनी चाहिए।

## आउटपुट tables { #output-tables }

हर run वही 13 tables लिखता है, `GPO-<Table>.csv` (या `.json` या `.jsonl`), भले ही कोई table खाली हो (अनुरोध पर केवल Affected table को छोड़ा जा सकता है):

| Table | हर row किसकी है |
|---|---|
| `GPOs` | GPO: status, versions, extensions, WMI filter, owner, हर महत्वपूर्ण attribute के अंतिम बदलाव के समय, links, यह किन पर लागू होता है उसकी गिनतियाँ, SYSVOL और hosts से तुलना, tags |
| `Links` | किसी domain, OU या site पर `gPLink` entry: link order, enabled, enforced, block inheritance, client उसे लागू करता है या नहीं, और container के links आखिरी बार कब बदले |
| `Permissions` | किसी GPO के DACL की entry, और उसका owner: Apply Group Policy, Read, GPO को edit करने देने वाले अधिकार, और ऐसे editors जो default नहीं हैं |
| `WMIFilters` | WMI filter: नाम, author, queries, समय, उसे उपयोग करने वाले GPOs |
| `Affected` | GPO का एक भाग (computer या user settings) और वह उपयोगकर्ता या computer जिस पर वह लागू होता है (या जिसे कोई deny entry बाहर रखती है), साथ में link, अनुमति देने वाली group chain, WMI filter का अनुमान और host की पुष्टि |
| `Changes` | Replication metadata से किसी GPO का, किसी linking container (`gPLink`, `gPOptions`) का या किसी WMI filter का attribute: वह आखिरी बार कब बदला, उसका version और originating domain controller |
| `Settings` | SYSVOL के, किसी computer के समूह नीति cache के या स्थानीय नीति के किसी GPO folder के लिए `parse-file group-policy` का record, GPO के नाम और tags के साथ |
| `Files` | उन folders की file, उसके size, मिले हुए रूप के समयों और SHA-256 के साथ |
| `AppliedOnHosts` | ऐसा GPO जिसे कोई संग्रहित computer, अपने लिए या किसी उपयोगकर्ता के लिए, applied या denied के रूप में सूचीबद्ध करता है |
| `Orphans` | ऐसा GPO GUID जो एक स्रोत में मिला पर दूसरे में अनुपस्थित है |
| `TransactionLogs` | Database के बगल वाले transaction log set की file |
| `TransactionLogHits` | किसी transaction log में मिला GPO GUID |
| `Problems` | सामने आई समस्या: database की स्थिति, अनुपस्थित logs, क्षतिग्रस्त records, न पढ़ी जा सकने वाली files |

## जाँच का workflow { #investigation-workflow }

1. सबसे पहले `GPO-Problems` पढ़ें। Dirty shutdown स्थिति वाले database में उसके सबसे नए बदलाव न होना संभव है:
   [Dirty database](#a-dirty-database) देखें।
2. `GPOs` में, नए और हाल में बदले गए GPOs खोजने के लिए `Created`, `Changed` और `*Changed` columns के अनुसार
   sort करें। `Tags` पढ़ें: `VersionMismatch`, `UnexpectedEditor`, `UnregisteredExtension`,
   `VersionZeroWithSettings`, `InTransactionLog` और `NoSysvolFolder` पर ध्यान देना चाहिए।
3. `Changes` में महत्वपूर्ण attributes (किसी container का `gPLink`, `versionNumber`,
   `nTSecurityDescriptor`, `gPCMachineExtensionNames`) को, हर बदलाव करने वाले domain controller के साथ, देखें।
4. `Permissions` में `UnexpectedEditor` rows खोजें: ऐसे accounts जो किसी GPO को edit कर सकते हैं लेकिन default
   editors नहीं हैं।
5. `Settings` में tags `ImmediateTask`, `ScheduledTask`, `Script`,
   `LocalAdminChange`, `cpassword`, `UserRight`, `Autostart` और `DefenderPolicy` पर filter करें, और
   `Changed` की तुलना `Changes` के समयों से करें।
6. `Orphans` और `TransactionLogHits` में ऐसे GPOs खोजें जिन्हें केवल SYSVOL, कोई computer या transaction logs
   जानते हैं।
7. `Affected` में देखें कि कोई GPO किन पर लागू होता है, फिर `HostEvidence` और `AppliedOnHosts` से, और computers
   के समूह नीति event logs से (जिनका विश्लेषण [Hayabusa](https://github.com/Yamato-Security/hayabusa) से किया
   जाए) इसकी पुष्टि करें।
8. GPO निर्माण, link बदलावों और preference बदलावों को अन्य साक्ष्यों के बीच रखने के लिए एक
   [सुपर टाइमलाइन](super-timeline.md) बनाएँ।

## व्याख्या की सीमाएँ { #interpretation-limits }

- Group membership, account की स्थिति और links database copy के समय के अनुसार होते हैं, उस समय के अनुसार नहीं
  जब कोई GPO लागू हुआ था।
- Replication metadata हर attribute का केवल अंतिम बदलाव देता है, उसके version के साथ (वह कितनी बार बदला)।
- Computers की sites domain partition में दर्ज नहीं होतीं: site links सूचीबद्ध किए जाते हैं लेकिन resolve नहीं किए
  जाते, इसलिए site से linked GPO की कोई `Affected` rows नहीं होतीं।
- Loopback processing resolve नहीं की जाती। Loopback setting को `Settings` में `Loopback` tag दिया जाता है।
- WMI filters का अनुमान computer object से केवल `Win32_OperatingSystem` और `Win32_ComputerSystem` पर सरल
  queries के लिए लगाया जाता है; परिणाम यह बात बताता है, और उपयोगकर्ताओं को `Unknown` मिलता है। `Fail` अनुमान वाली
  row हटाई नहीं जाती।
- Security filtering account, उसके groups (nested, primary group), Everyone, Authenticated Users और, domain
  controllers के लिए, ENTERPRISE DOMAIN CONTROLLERS और domain के BUILTIN groups को model करती है। Logon-session
  SIDs (INTERACTIVE, NETWORK, This Organization) को model नहीं किया जाता।
- Clients सामान्यतः केवल वही client-side extensions process करते हैं जिनके नाम GPO की AD extension lists में
  हैं; जिस GPO के SYSVOL में किसी असूचीबद्ध extension की settings हैं, वह शायद कभी चला ही न हो। इसका निर्णय host
  evidence और समूह नीति event logs करते हैं।
- जो domain controller global catalog भी है, वह forest के अन्य domains की read-only copies भी रखता है, जिनमें केवल
  partial attribute set के attributes होते हैं। उनके GPOs, containers और links `PartialReplica` set करके सूचीबद्ध
  किए जाते हैं, लेकिन उनकी तुलना SYSVOL या computers से नहीं की जाती, और उनके उपयोगकर्ता और computers resolve नहीं
  किए जाते। हर domain का विश्लेषण उसके अपने किसी domain controller के database से करें।
- हर domain की अपनी Default Domain Policy और Default Domain Controllers Policy होती है, जिनके GUIDs हर domain में
  एक जैसे होते हैं, इसलिए GPO folders और computers की entries का मिलान domain और GUID से किया जाता है।
  `SYSVOL\domain\Policies` को domain controller का अपना domain माना जाता है; `SYSVOL\<domain>\Policies` और cache
  का `sysvol\<domain>\Policies` domain का नाम बताते हैं। किसी computer की entry अपना domain GPO के `DSPath`, उसके
  SYSVOL path या उसके link से लेती है, अन्यथा computer के अपने DN से। जिन domains को database पूरी तरह नहीं रखता,
  उनकी entries `AppliedOnHosts` में `Other domain (not analyzed)` के रूप में सूचीबद्ध की जाती हैं; उन्हें गिना नहीं
  जाता और वे orphans नहीं होतीं।

## Dirty database { #a-dirty-database }

ग्रुप पॉलिसी के सबसे हाल के बदलाव केवल लॉग में हो सकते हैं। Juntei पहले डोमेन कंट्रोलर की रजिस्ट्री (`NTDS\Parameters`) में दिए गए फ़ोल्डर देखता है, फिर `ntds.dit` वाला फ़ोल्डर (आमतौर पर `Windows\NTDS`)। रजिस्ट्री में मेल खाती सेटिंग न मिलने पर यह `Windows\Logs` भी देख सकता है। यह साक्ष्य बदले बिना मेमोरी में लॉग रीप्ले करता है। अगर रीप्ले सुरक्षित नहीं है या आपने `--no-log-replay` दिया है, तो Juntei मूल पेज पढ़ता है। यह तब भी लॉग में GPO के GUID खोजता है। केवल GUID मिलने से यह साबित नहीं होता कि ट्रांज़ैक्शन कमिट हुआ था।

Consistent copy पाने के लिए, पूरे folder की एक copy को किसी Windows computer पर recover करें। इसे कभी मूल
साक्ष्य पर न चलाएँ:

```bat
:: a copy of the NTDS folder: ntds.dit, every edb*.log and edb.chk
esentutl /mh C:\Case\NTDS\ntds.dit
esentutl /r edb /l C:\Case\NTDS /s C:\Case\NTDS /d C:\Case\NTDS
esentutl /mh C:\Case\NTDS\ntds.dit
```

दूसरे header dump में `State: Clean Shutdown` होना चाहिए। फिर recover की गई copy पर `gpo-analysis` चलाएँ। यदि
logs संग्रहित नहीं किए गए थे, तो जो बदलाव केवल उनमें थे वे इस विधि से वापस नहीं मिल सकते।

## auto-parse और super-timeline में { #in-auto-parse-and-super-timeline }

[`auto-parse`](auto-parse.md) हर उस संग्रहित computer पर `gpo-analysis` चलाता है जिसमें `ntds.dit` हो, और
`--hosts` को पूरे साक्ष्य पर set करता है, ताकि हर संग्रहित computer पुष्टि करे कि क्या लागू हुआ। Tables
`LateralMovement` में `GPO-<Table>.csv` के रूप में होती हैं (JSON `LateralMovement/GPO/` में), साथ में
`GPO-logs.txt`। [`super-timeline`](super-timeline.md) GPO और WMI filter के निर्माण और बदलाव और हर attribute के
अंतिम बदलाव को label करता है। Preference के संपादन और हर computer की समूह नीति processing उन नीति files और
registry स्थिति से आते हैं, जिन्हें `auto-parse` हर computer के लिए भी parse करता है।
