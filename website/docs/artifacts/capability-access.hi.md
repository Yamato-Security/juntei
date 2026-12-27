# Capability Access Manager (CapabilityAccessManager.db) { #capability-access-manager-capabilityaccessmanagerdb }

## Databases में क्या दर्ज होता है { #what-the-databases-record }

Windows की privacy settings तय करती हैं कि कौन-से apps camera, microphone, location और अन्य संवेदनशील
capabilities का उपयोग कर सकते हैं। Capability Access Manager service (`camsvc`) इन settings को लागू करती
है और, हाल के Windows 11 संस्करणों में, हर उपयोग को एक SQLite database में दर्ज करती है:

- **`CapabilityAccessManager.db`** किसी capability के हर उपयोग के लिए एक row रखता है: किसी packaged app
  द्वारा उपयोग (`PackagedUsageHistory`, उसके package family name के साथ) या किसी desktop program द्वारा
  उपयोग (`NonPackagedUsageHistory`, उसके path, उसके file description और file के SHA-1 के साथ), और साथ में
  user का SID और start और stop times। इसमें वे programs भी दर्ज रहते हैं जिन्होंने किसी capability के लिए
  तब अनुमति माँगी जब वह सभी के लिए बंद थी (`NonPackagedGlobalPromptHistory`,
  `PackagedGlobalPromptHistory`), और हर program path के लिए देखे गए file और program IDs
  (`NonPackagedIdentityRelationship`)। बाकी हर value किसी lookup table (`Capabilities`,
  `BinaryFullPaths`, `Users`, `AppNames` और अन्य) में होता है, और rows में केवल उनके IDs होते हैं।
- **`CapabilityConsentStorage.db`** privacy settings रखता है: पूरे computer का switch (`SystemGlobal`),
  हर user का switch (`UserGlobal`), desktop apps के लिए हर user का switch (`ClassicGlobal`) और हर packaged
  app के लिए हर user की setting (`App`)।

एक lab VM (Windows 11 build 26300) पर Windows ने usage row केवल तब लिखी जब उपयोग रुका, और हर उपयोग के लिए
एक row: जिस program ने location का दो बार उपयोग किया, उसकी दो rows बनीं। Database copy करते समय जो उपयोग
अभी चल रहा था, वह उसमें नहीं होता।

<span class="evidence-strength">सर्वोत्तम निष्कर्ष:</span> इस path वाले program ने, या packaged app ने, start
और stop times के बीच, user के SID के तहत capability का उपयोग किया। Row यह नहीं बताती कि program ने camera,
microphone या location के साथ क्या किया, या keyboard पर कौन था।

### Registry की ConsentStore keys { #the-registrys-consentstore-keys }

वही settings registry में भी हैं,
`Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\<capability>` के नीचे:
पूरे computer के लिए `HKLM` में, और हर user के `NTUSER.DAT` में user के switch के लिए, जिसके नीचे
desktop apps के लिए एक `NonPackaged` subkey और हर package family के लिए एक subkey होती है। उनका `Value` `Allow`, `Deny`
या `Prompt` होता है, जो database के 1, 2 और 3 हैं। Database से पहले Windows वहाँ हर app का केवल आख़िरी
उपयोग रखता था: हर package family या हर desktop program path (`\` की जगह `#`) की एक subkey में,
`LastUsedTimeStart` और `LastUsedTimeStop` values में FILETIMEs के रूप में।

`parse-sqlite capability-access` `ConsentStore` keys नहीं पढ़ता। उन्हें
[`parse-registry read`](registry.md) से पढ़ें:

```bash
juntei parse-registry read -f NTUSER.DAT --key-regex 'CapabilityAccessManager\\ConsentStore' \
  --qword-as-filetime -o consentstore.csv
```
## स्थान और संग्रह { #location-and-collection }

```text
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db-wal
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db-shm
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db-wal
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db-shm
```
Computer के सभी users के लिए databases की एक ही जोड़ी होती है। वे SQLite के write-ahead log (WAL) mode में
हैं और service उन्हें खुला रखती है। Lab VM पर test की हर row केवल `CapabilityAccessManager.db-wal` में थी:
उसके बिना database file की tables खाली थीं। `-wal` files हमेशा एकत्र करें; `-shm` files log का केवल एक
index हैं और उनकी ज़रूरत नहीं है। Service files को खुला रखती है, इसलिए उन्हें किसी volume shadow copy से या
locked files पढ़ सकने वाले collector से copy करें। Directory input और `auto-parse` दोनों databases को किसी भी
गहराई पर उनके बगल वाली files के साथ पढ़ते हैं; एक database के लिए `-f` का उपयोग करें।

## विश्लेषक के लिए सावधानियाँ { #analyst-cautions }

- समय UTC में FILETIMEs हैं। `StartTime` वह समय है जब उपयोग शुरू हुआ और `StopTime` वह जब वह रुका;
  `DurationSeconds` दोनों का अंतर है। Start से पहले का stop रखा जाता है और `Problems` में उसका नाम दिया
  जाता है।
- Row तब लिखी जाती है जब उपयोग रुकता है। संग्रह के समय जो program अभी record कर रहा था, उसके उस उपयोग की
  कोई row नहीं होती, और अचानक बंद हुए program की भी शायद कोई row न हो।
- `AccessBlocked` 1 ऐसे उपयोग को चिह्नित करता है जिसे settings ने block किया: tests में ऐसी row में केवल stop
  time होता है, और कोई duration नहीं।
- SYSTEM के रूप में हुए उपयोग का, जैसे किसी service के उपयोग का, lab VM के database में `UserSid` 0 है,
  इसलिए उसके record में कोई user SID नहीं होता; Windows ने service का नाम लिखा हो तो वह `ServiceName` में
  होता है। Well-known SIDs के नाम `User` में दिए जाते हैं; किसी local या domain account का SID नाम में
  resolve नहीं किया जाता, क्योंकि database में नाम नहीं होता।
- `AppName` program का file description है, जैसा Windows ने उसे file से पढ़ा; rename की गई या forged file में
  इसे बदला जा सकता है। `SHA1` (`FileID` से) उस file की पहचान करता है जो चली।
- Global prompt row का अर्थ है कि program ने तब अनुमति माँगी जब capability सभी के लिए बंद थी। Lab VM पर,
  पूरे computer के लिए location बंद होने के दौरान किए गए request ने बिना `ShownTime` वाली row लिखी: कोई prompt
  नहीं दिखाया गया।
- Desktop apps के लिए access deny करने से program का अनुमति माँगना नहीं रुका: lab VM पर request ने केवल
  program की strings lookup tables में लिखीं, कोई usage या prompt row नहीं।
- `Label`, `Context`, `AccessGUID` और `ProgramID` जैसे संग्रहीत हैं वैसे ही रखे जाते हैं। उनका अर्थ
  documented नहीं है; lab VM के उपयोगों में वे 0 थे। `ProgramID` का रूप Amcache के program IDs जैसा है।
- जिन tables के नाम के अंत में `WithConsentID` और `ShowGlobalPrompts` है, वे lab VM पर खाली थीं: उनके values
  संख्याओं के रूप में रखे जाते हैं, बिना scope या setting name के।
- `-wal` file pages के पुराने versions रखती है। वहाँ या free space में बची deleted rows `Status` `Deleted`
  के साथ, एक confidence और उनके मिलने की जगह सहित recover की जाती हैं। Tables में अब भी मौजूद rows के पहले
  के versions, जैसे बदलने से पहले की कोई setting, नहीं लिखे जाते। जिन carved records के values table में
  रखे ही नहीं जा सकते (table के ढाँचे से दोबारा बनाए गए), उन्हें छोड़ दिया जाता है और database के problems
  में गिना जाता है।

## Juntei से parse करें { #parse-with-juntei }

```text
Usage: juntei parse-sqlite capability-access <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for CapabilityAccessManager.db and
                         CapabilityConsentStorage.db
  -f, --file <FILE>      File path to one of the databases (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```
```bash
juntei parse-sqlite capability-access -d CapabilityAccessManager -o capability-access.csv
juntei parse-sqlite capability-access -f CapabilityAccessManager.db -t jsonl \
  | jq 'select(.RecordType == "Usage") | {StartTime, StopTime, Capability, BinaryPath, PackageFamilyName, UserSID}'
```
CSV डिफ़ॉल्ट फ़ाइल format है। `-t csv`, `-t json` या `-t jsonl` के साथ `-o` न देने पर records stdout पर
लिखे जाते हैं। दोनों में से कोई विकल्प न देने पर केवल सारांश दिखता है। मौजूदा output को overwrite करने के
लिए `-C` जोड़ें। Output कभी भी databases या उनकी `-wal` या `-shm` files के ऊपर नहीं लिखा जाता, `-C` के साथ
भी नहीं।

Juntei databases को SQLite के बिना और उन्हें बदले बिना पढ़ता है, और हर `-wal` file के committed frames को
वैसे ही लागू करता है जैसे SQLite करता। यह हर usage, prompt और identity row के लिए और हर setting के लिए एक
record लिखता है, जिसमें हर ID की जगह उसकी lookup table का value होता है, और फिर recover की गई deleted rows।
Tables और columns नाम से ढूँढ़े जाते हैं, इसलिए पुराना schema (`Context` और `BinaryName` columns और
`PackagedGlobalPromptHistory` और `BinaryNames` tables के बिना) भी पढ़ा जाता है; जिन columns की यह व्याख्या
नहीं करता, उनके values `OtherColumns` में रहते हैं।

सारांश में databases (और कितनों पर `-wal` file लागू हुई), उपयोग, capability के अनुसार उपयोग, apps और
programs, user SIDs, block किए गए उपयोग, usage times की range, prompt और identity rows, settings, recover की
गई deleted rows, uncommitted या invalid log frames की rows, और problems गिने जाते हैं। जिस database की `-wal`
file लापता, अपठनीय या क्षतिग्रस्त हो, उसे report किया जाता है और जितना संभव हो उतना पढ़ा जाता है। इनमें से
किसी नाम वाली ऐसी file जो इन databases में से कोई नहीं है, report करके छोड़ दी जाती है; बाकी files फिर भी
पढ़ी जाती हैं।

## आउटपुट fields { #output-fields }

| फ़ील्ड | व्याख्या |
|---|---|
| `SourceFile` | पढ़ा गया database, input directory के सापेक्ष, या `-f` के साथ उसका नाम। |
| `RecordType` | `Usage` (किसी capability का उपयोग), `GlobalPrompt` (capability के सभी के लिए बंद होने के दौरान किया गया request), `Identity` (किसी program path के file और program IDs) या `Consent` (कोई privacy setting)। |
| `Table` | वह table जिसमें row है। |
| `Status` | `Live` मौजूदा पंक्तियाँ और `Deleted` पुनर्प्राप्त की गई हटाई गई पंक्तियाँ दर्शाता है। `Uncommitted` बिना कमिट वाले लेनदेन और `InvalidWAL` अमान्य लॉग फ़्रेम से मिली पंक्तियाँ दर्शाता है। ये दोनों निर्यात में रहती हैं, पर हटाई गई पंक्तियों की गिनती और `super-timeline` में शामिल नहीं होतीं। |
| `StartTime`, `StopTime` | उपयोग कब शुरू हुआ और कब रुका (UTC), `LastUsedTimeStart` और `LastUsedTimeStop` से। 0 होने पर खाली। |
| `DurationSeconds` | `StopTime` घटा `StartTime`, seconds में, जब दोनों set हों और stop, start से पहले का न हो। |
| `ShownTime` | किसी prompt row का `ShownTime` (UTC): prompt कब दिखाया गया। 0 होने पर खाली (कोई prompt नहीं दिखाया गया)। |
| `LastObservedTime` | किसी identity row का `LastObservedTime` (UTC)। |
| `Capability` | Capability, उसी नाम से जो Windows उसे देता है: `webcam`, `microphone`, `location`, `humanPresence`, `systemAIModels` और अन्य। |
| `AppType` | `Packaged` (कोई packaged app) या `NonPackaged` (कोई desktop program)। |
| `PackageFamilyName` | किसी packaged app का package family name। |
| `BinaryPath`, `BinaryName` | किसी desktop program का पूरा path; prompt row में program का file name। |
| `AppName` | App का नाम: desktop program का file description, packaged app का display name। |
| `ServiceName` | वह service जिसने capability का उपयोग किया, जब Windows ने उसका नाम लिखा हो। |
| `UserSID`, `User`, `UserSource` | User का SID, जैसा संग्रहीत है। `User` केवल well-known SIDs के नाम देता है (`UserSource` `WellKnownSID`); किसी अन्य SID के लिए खाली। |
| `AccessBlocked` | Settings ने उपयोग block किया हो तो 1, अन्यथा 0। |
| `Scope`, `Setting`, `SettingValue` | किसी setting का scope (`System`, `User`, user के सभी desktop apps के लिए `DesktopApps`, एक packaged app के लिए `App`), उसका नाम (`Allow`, `Deny`, `Prompt`) और उसकी संख्या। अन्य संख्याओं का कोई नाम नहीं। |
| `ConsentID` | `WithConsentID` tables की किसी row का consent ID। |
| `FileID`, `SHA1` | Program file का ID (`0000` के बाद file का SHA-1) और वह SHA-1। |
| `ProgramID`, `AccessGUID`, `Label`, `Context` | जैसे संग्रहीत हैं; ID columns 0 होने पर खाली। |
| `RowID` | Row का उसकी table में ID। Settings tables में कोई row ID नहीं होता। |
| `OtherColumns` | Row के वे columns जिनकी व्याख्या नहीं की गई, उनके values के साथ। |
| `Confidence`, `RecoveredFrom`, `LostColumns` | Recover की गई row के लिए: उसकी table से मिलान कितना निश्चित है, उसका record कहाँ मिला (page, offset, free space या कोई पुराना `-wal` frame), और वे columns जिनके values खो गए। |
| `Problems` | ऐसे IDs जो अपनी lookup table में नहीं हैं, जो समय समय नहीं हैं, start से पहले का stop, और क्षति। इसे दबाएँ नहीं। |

जो समय 1980 के बाद का FILETIME नहीं है, उसे उसके field से बाहर रखा जाता है और `Problems` में उसका नाम दिया
जाता है। JSON और JSONL में वही fields उसी क्रम में typed values के साथ होते हैं: संख्याएँ संख्या ही रहती हैं
और लापता values `null` होती हैं। `OtherColumns` एक object है और `LostColumns` एक list।

## Timeline व्यवहार { #timeline-behavior }

`auto-parse` records को `ProcessExecution/CapabilityAccess.csv` (या `.json`/`.jsonl`) के रूप में सहेजता है
और उन्हें संयुक्त `-j` timeline में जोड़ता है। `super-timeline` किसी उपयोग के हर समय के लिए एक event बनाता
है:

| फ़ील्ड | Event |
|---|---|
| `StartTime` | `Capability use started (<capability>)` |
| `StopTime` | `Capability use stopped (<capability>)` |

दोनों `recorded_activity` हैं। Event का path program का path है, अन्यथा package family name, और उसका user
well-known नाम है, अन्यथा SID। Prompt, identity और setting records केवल parse किए गए output में रहते हैं।

## जाँच की रणनीति { #investigation-strategy }

1. `RecordType` को `Usage` पर filter करें और `StartTime` के अनुसार sort करें: incident के दौरान किन programs
   ने camera, microphone या location का उपयोग किया, कितनी देर और किस SID के तहत।
2. असामान्य folders (`Users\<name>\AppData`, `ProgramData`, `Temp`) में मौजूद desktop programs और microphone
   या camera का उपयोग करने वाले remote access tools देखें। `SHA1` को Amcache और ज्ञात files से मिलाएँ।
3. संग्रह के समय की settings के लिए `Consent` records पढ़ें, और access बंद होने के दौरान अनुमति माँगने वाले
   programs के लिए `GlobalPrompt` records।
4. `Status` `Deleted` वाली rows देखें: पुराने उपयोग जिन्हें Windows ने tables से हटा दिया।
5. [Prefetch](prefetch.md), [BAM](bam.md), [Amcache](amcache.md),
   [SRUM](srum.md) और process creation events से पुष्टि करें।

## परीक्षित संस्करण { #tested-versions }

- Windows 11 build 26300 के एक lab VM के databases (schema versions 1538 और 257): PowerShell और एक test
  program द्वारा, एक user के रूप में और SYSTEM के रूप में, location के उपयोग, location बंद होने के दौरान किया
  गया एक request, और registry की `ConsentStore` keys से जाँची गई 14 settings। Rows VM की table definitions
  में दोबारा बनाई गई हैं, और VM की तरह सभी `-wal` files में हैं।
- Synthetic databases: हर table, packaged apps, ऐसे references जो किसी row की ओर इशारा नहीं करते, एक block
  किया गया उपयोग, किसी service का उपयोग, deleted और uncommitted rows, पुराना schema (1537), और क्षतिग्रस्त,
  लापता और अन्य प्रकार की files।
- dissect.target का test database (Edge और Sound Recorder के उपयोग), local रूप से उपयोग किया गया: values उसके
  test से मेल खाते हैं।

परिणामों की तुलना Python के `sqlite3` module द्वारा की गई एक स्वतंत्र reading से की गई।
[पार्सर सत्यापन](../resources/validation.md#capability-access-manager) देखें।

## अधिक जानकारी { #further-details }

- [Microsoft — Policy CSP: Privacy (the app access settings by capability)](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy)
- [SQLite — Write-Ahead Logging](https://www.sqlite.org/wal.html)
- [dissect.target — Capability Access Manager plugin](https://github.com/fox-it/dissect.target/blob/main/dissect/target/plugins/os/windows/cam.py)
