# Windows टाइमलाइन (ActivitiesCache.db) { #windows-timeline-activitiescachedb }

## Database में क्या दर्ज होता है { #what-the-database-records }

Windows 10 version 1803 ने Timeline जोड़ा: वह activity history जिसे Task View खुली windows के नीचे दिखाता
था। Connected Devices Platform user service (`CDPUserSvc`) "activities" को `ActivitiesCache.db` नामक एक
SQLite database में दर्ज करती है, computer में sign in करने वाले हर account के लिए एक database:

- खोला गया कोई application, फ़ाइल या web page (`ActivityType` 5, `Open`), और application के बताने पर
  document का path और content URI;
- foreground में उपयोग में रहा कोई application (`ActivityType` 6, `AppInUse`), उसकी शुरुआत, उसके अंत और
  उन seconds के साथ जिनमें user उसमें सक्रिय था;
- कोई copy या paste (`ActivityType` 16, `CopyPaste`), और cloud clipboard के साथ, copy किया गया text
  स्वयं (`ActivityType` 10, `Clipboard`);
- Windows की वे settings जो वह वहाँ रखता है (`ActivityType` 11, `Settings`), जैसे night light, pen और
  Quick Settings, एक binary payload में।

`Activity` table में activities होती हैं। `ActivityOperation` में account के cloud पर upload के लिए queue
में डाले गए बदलाव होते हैं: queue में डाले गए हर insert, update या deletion के लिए एक row।
`Activity_PackageId` उन application नामों की सूची देता है जिनसे हर activity ढूँढ़ी जा सकती है।

"Send my activity history to Microsoft" चालू होने पर activities upload होती थीं, और account के अन्य devices
की activities इस database में आ जाती थीं। Microsoft ने July 2021 में Microsoft accounts के लिए नई
activities upload करना बंद कर दिया; work और school accounts synchronize होते रहे। Windows 11 में कोई
Timeline view नहीं है, और उसके January 2024 update (KB5034204) ने Windows 11 22H2 और 23H2 से activity
history भेजने का option हटा दिया। Windows 11 अब भी database लिखता है, लेकिन कम और कम समय तक रहने वाले
records के साथ।

<span class="evidence-strength">सर्वोत्तम निष्कर्ष:</span> account की activity history ने activity को दर्ज
application, document और समयों के साथ दर्ज किया। उसी account के किसी अन्य device से synchronize हुई activity
भी database में होती है: केवल उसकी मौजूदगी यह नहीं दिखाती कि जिस computer से database लिया गया, उस पर कुछ
चला।

## स्थान और संग्रह { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db-wal
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db-shm
```

Account folder का नाम account बताता है: local account के लिए `L.<name>`, work या school (Microsoft Entra
ID) account के लिए `AAD.<identifier>`, और Microsoft account के लिए एक identifier। एक profile में ऐसे कई
folders हो सकते हैं।

Database SQLite के write-ahead log (WAL) mode में है, और user के sign in रहने तक service उसे खुला रखती है।
उसके सबसे नए बदलाव तब तक केवल `ActivitiesCache.db-wal` में रहते हैं जब तक SQLite उन्हें database file में
copy नहीं कर देता, और Windows 11 पर file स्वयं एक अकेला खाली page हो सकती है जबकि हर table `-wal` file में
होती है। Database के बगल वाली `-wal` file हमेशा एकत्र करें; `-shm` file log का केवल एक index है और उसे
पढ़ने के लिए ज़रूरी नहीं है। Directory input और `auto-parse` किसी भी गहराई पर मौजूद हर `ActivitiesCache.db`
को उसके बगल वाली files के साथ पढ़ते हैं; एक database के लिए `-f` का उपयोग करें।

## विश्लेषक के लिए सावधानियाँ { #analyst-cautions }

- Synchronize हुई activity account के किसी अन्य device से आ सकती है। `PlatformDeviceID` उस device की पहचान
  करता है जिसने activity दर्ज की: जिस computer ने कभी synchronize नहीं किया, उस पर हर activity का मान एक ही
  होता है। `CreatedInCloud` में समय होने का अर्थ है कि record account के cloud से होकर गुज़रा।
  `IsLocalOnly` 1 ऐसी activity को चिह्नित करता है जो इसी device पर रखी गई और कभी upload नहीं हुई।
- किसी `Open` activity का `StartTime` वह समय है जब application ने activity बताई, सामान्यतः जब file या
  page खोला गया। किसी `AppInUse` activity का `EndTime` foreground में बिताई एक अवधि को बंद करता है जिसमें
  छोटे विराम शामिल हो सकते हैं (payload का `MergedGap`, samples में 600 seconds)। `ActiveDurationSeconds`
  उन seconds को गिनता है जिनमें user उस अवधि में सक्रिय था, और यह `EndTime` घटा `StartTime` से कम हो
  सकता है।
- `LastModifiedTime` और `LastModifiedOnClient` वे समय हैं जब record को आखिरी बार service ने और उसे दर्ज
  करने वाले device पर बदला गया। उपयोग में रहे application की activity उसके चलते रहने तक update होती रहती है,
  इसलिए ये समय उसके अंत के पास होते हैं, शुरुआत के पास नहीं।
- `ExpirationTime` वह समय है जब Windows record को delete करेगा। यह सामान्यतः अन्य समयों से आगे का होता है:
  खोली गई files और उपयोग में रहे applications के लिए activity के 30 दिन बाद, copies और pastes के लिए 7
  दिन बाद, और samples में settings के लिए कई वर्ष बाद। Expire हुए records delete हो जाते हैं, इसलिए खोली गई
  files और उपयोग में रहे applications लगभग पिछले 30 दिनों को कवर करते हैं।
- Shell शुरू किया गया और उपयोग में रहा हर program दर्ज करता है। खोली गई files और pages केवल उन
  applications के लिए दिखते हैं जो उन्हें बताते हैं, जैसे Notepad, Office और legacy Edge।
- `Clipboard` activities में copy किया गया text होता है, जो कोई password या अन्य संवेदनशील data हो सकता है।
- `App` application identifier है जैसा दर्ज किया गया। किसी known folder GUID से शुरू होने वाला path
  (`{1AC14E77-…}\notepad.exe`) `AppPath` में उस folder के default path में resolve किया जाता है
  (`%windir%\system32\notepad.exe`); वास्तविक folder अलग हो सकता है।
- `ActivityStatus` 3 और pending `OperationType` 3 (`Deleted`) ऐसा deletion दर्ज करते हैं जो अभी पूरा नहीं
  हुआ।
- `-wal` file pages के पुराने versions रखती है। वहाँ या free space में बची deleted `Activity` और
  `ActivityOperation` rows `Status` `Deleted` के साथ, एक confidence और उनके मिलने की जगह सहित recover की
  जाती हैं। Table में अब भी मौजूद activities के पहले के versions (किसी in-use अवधि का उसके बढ़ने से पहले का
  रूप) नहीं लिखे जाते। Recovery confidence सामान्यतः `Low` होता है, क्योंकि GUID columns में bytes होते हैं,
  जिनकी SQLite `GUID` के रूप में declare किए गए column में अपेक्षा नहीं करता।

## Juntei से parse करें { #parse-with-juntei }

```text
Usage: juntei parse-sqlite activities-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows Timeline databases
                         (ActivitiesCache.db)
  -f, --file <FILE>      File path to one ActivitiesCache.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite activities-cache -d Users -o timeline-activities.csv
juntei parse-sqlite activities-cache -f ActivitiesCache.db -t jsonl \
  | jq 'select(.ActivityTypeName == "Open") | {StartTime, App, DisplayText, Description}'
```

CSV डिफ़ॉल्ट फ़ाइल format है। `-t csv`, `-t json` या `-t jsonl` के साथ `-o` न देने पर records stdout पर
लिखे जाते हैं। दोनों में से कोई विकल्प न देने पर केवल सारांश दिखता है। मौजूदा output को overwrite करने के
लिए `-C` जोड़ें। Output कभी भी database या उसकी `-wal` या `-shm` file के ऊपर नहीं लिखा जाता, `-C` के साथ
भी नहीं।

Juntei database को SQLite के बिना और उसे बदले बिना पढ़ता है, और उसकी `-wal` file के committed frames को
वैसे ही लागू करता है जैसे SQLite करता। यह हर `Activity` row और हर `ActivityOperation` row के लिए एक record
लिखता है, उसी activity की `Activity_PackageId` rows के साथ, और फिर recover की गई deleted rows। Tables और
उनके columns नाम से ढूँढ़े जाते हैं, इसलिए कम columns वाले पुराने Windows 10 schemas और अधिक columns वाले
नए schemas, दोनों पढ़े जाते हैं; जिन columns की Juntei व्याख्या नहीं करता, उनके values `OtherColumns` में
रहते हैं।

सारांश में databases (और कितनों पर `-wal` file लागू हुई), accounts, activities, pending operations और
recover की गई deleted rows, type के अनुसार activities, केवल local activities, cloud में बनी activities,
device identifiers, start times की range, बिना किसी समय वाले records, और problems गिने जाते हैं। जिस
database की `-wal` file लापता, अपठनीय या क्षतिग्रस्त हो, उसे report किया जाता है और जितना संभव हो उतना
पढ़ा जाता है। `ActivitiesCache.db` नाम की ऐसी file जो Timeline database नहीं है, report करके छोड़ दी जाती
है; बाकी databases फिर भी पढ़े जाते हैं।

## आउटपुट fields { #output-fields }

| फ़ील्ड | व्याख्या |
|---|---|
| `SourceFile` | पढ़ा गया database, input directory के सापेक्ष, या `-f` के साथ उसका नाम। |
| `User`, `UserSource` | User: database के path में profile folder (`ProfilePath`), अन्यथा किसी `L.<name>` account folder में नाम (`AccountFolder`)। |
| `AccountFolder` | `ConnectedDevicesPlatform` में वह folder जिसमें database है: `L.<name>`, `AAD.<identifier>` या कोई Microsoft account identifier। |
| `RecordType` | `Activity` या `ActivityOperation` (upload के लिए queue में डाला गया बदलाव)। |
| `Status` | `Live` मौजूदा पंक्तियाँ और `Deleted` पुनर्प्राप्त की गई हटाई गई पंक्तियाँ दर्शाता है। `Uncommitted` बिना कमिट वाले लेनदेन और `InvalidWAL` अमान्य लॉग फ़्रेम से मिली पंक्तियाँ दर्शाता है। ये दोनों निर्यात में रहती हैं, पर हटाई गई पंक्तियों की गिनती और `super-timeline` में शामिल नहीं होतीं। |
| `StartTime`, `EndTime` | Activity कब शुरू और कब समाप्त हुई (UTC)। Set न होने पर `EndTime` खाली। |
| `ActiveDurationSeconds` | Payload का `activeDurationSeconds`: उपयोग में रहे application में user के सक्रिय रहने के seconds। |
| `ActivityType`, `ActivityTypeName` | Type number, और जहाँ ज्ञात हो उसका नाम: 5 `Open`, 6 `AppInUse`, 10 `Clipboard`, 11 `Settings`, 16 `CopyPaste`। अन्य numbers का कोई नाम नहीं। |
| `App`, `AppPlatform` | `AppId` से application: platform के अनुसार पहली non-empty entry (`packageId`, `x_exe_path`, `windows_win32`, `windows_universal`, `alternateId`, फिर कोई भी अन्य), और वह platform। |
| `AppPath` | `App`, जिसमें शुरुआती known folder GUID को folder के default path में resolve किया गया हो; पूरा path जैसा है वैसा; `Microsoft.Windows.Explorer` जैसे application नाम के लिए खाली। |
| `AppDisplayName`, `DisplayText`, `Description`, `ContentURI` | Payload के `appDisplayName`, `displayText`, `description` (अक्सर document का path) और `contentUri` (file या page, file के लिए volume और object identifiers के साथ)। |
| `PayloadType`, `UserTimezone` | Payload का `type` (उपयोग में रहे application के लिए `UserEngaged`) और `userTimezone`, दर्ज किए जाते समय की time zone setting। |
| `ClipboardText` | `ClipboardPayload` का text, base64 से decode किया हुआ। |
| `Group`, `Tag` | `Group` (copy या paste के लिए `Copy` या `Paste`) और `Tag`, जैसे संग्रहीत हैं। |
| `ActivityStatus`, `ActivityStatusName` | 1 `Active`, 2 `Updated`, 3 `Deleted`, 4 `Ignored`। |
| `OperationType`, `OperationTypeName` | Pending operation के लिए, उन्हीं नामों के साथ: upload क्या करेगा। |
| `OperationOrder` | Upload queue में pending operation का स्थान। Queue खाली होने पर SQLite numbers दोबारा उपयोग करता है। |
| `IsLocalOnly` | केवल इसी device पर रखी गई activity के लिए 1। |
| `CreatedInCloud` | Cloud service ने record कब बनाया (UTC); जो record कभी उससे होकर नहीं गुज़रा, उसके लिए खाली। |
| `PlatformDeviceID` | Activity दर्ज करने वाले device का identifier। |
| `LastModifiedTime` | Service ने record को आखिरी बार कब बदला (UTC)। |
| `LastModifiedOnClient`, `OriginalLastModifiedOnClient` | Record को दर्ज करने वाले device पर उसे आखिरी बार कब बदला गया, और उसके साथ रखा गया ऐसा ही पहले का समय (UTC)। |
| `ExpirationTime`, `LocalExpirationTime` | Windows record को कब delete करेगा, हर जगह और केवल इसी device पर (UTC)। |
| `CreatedTime`, `OperationExpirationTime` | Pending operation कब queue में डाला गया, और कब expire होगा (UTC)। |
| `ID` | Activity का identifier, एक GUID जिसे वैसे पढ़ा जाता है जैसे Windows उसे संग्रहीत करता है (पहले तीन groups little-endian)। जो tools bytes को file के क्रम में print करते हैं, वे इन groups को उलटा दिखाते हैं। |
| `ParentActivityID` | वह activity जिससे यह activity संबंधित है, जैसे किसी copy की in-use अवधि; न होने पर खाली। |
| `AppActivityID`, `GroupAppActivityID`, `MatchID`, `EnterpriseID` | Application या service द्वारा activity को दिए गए identifiers, जैसे संग्रहीत हैं। |
| `PackageID-Hash` | `PackageIdHash`, application identity का एक hash। |
| `Priority`, `ETag`, `UserActionState`, `IsRead` | जैसे संग्रहीत हैं। Database में हर बदलाव के साथ `ETag` बढ़ता है: gaps उन rows को दिखाते हैं जो तब से बदली या delete की गईं। |
| `AppID` | `AppId` JSON, जैसा संग्रहीत है। |
| `PackageIDs` | Activity की `Activity_PackageId` rows, `platform: name`, CSV में ` \| ` से जोड़ी गईं। |
| `Payload`, `ClipboardPayload`, `OriginalPayload` | Payloads जैसे संग्रहीत हैं (JSON, या settings activity का base64 text)। |
| `OtherColumns` | Row के वे columns जिनकी व्याख्या नहीं की गई, उनके values के साथ (उदाहरण के लिए `DdsDeviceId`, `CorrelationVector`, `ThrottleReleaseTime`)। |
| `Confidence`, `RecoveredFrom`, `LostColumns` | Recover की गई row के लिए: उसकी table से मिलान कितना निश्चित है, उसका record कहाँ मिला (page, offset, free space या कोई पुराना `-wal` frame), और वे columns जिनके values खो गए। |
| `Problems` | जो values decode नहीं हुईं, जो समय समय नहीं हैं, और क्षति। इसे दबाएँ नहीं। |

समय वैसे ही लिखे जाते हैं जैसे संग्रहीत हैं: Unix seconds, UTC में। Zero का अर्थ है set नहीं, और इससे field
खाली रहता है। जो value समय नहीं है (negative, या seconds होने के लिए बहुत बड़ी) उसे उसके field से बाहर रखा
जाता है और `Problems` में उसका नाम दिया जाता है।

JSON और JSONL में वही fields उसी क्रम में typed values के साथ होते हैं: संख्याएँ संख्या ही रहती हैं और
लापता values `null` होती हैं। `PackageIDs` objects की एक list है जिनमें `Platform`, `PackageName` और
`ExpirationTime` होते हैं, `OtherColumns` एक object है, और `LostColumns` एक list।

## Timeline व्यवहार { #timeline-behavior }

`auto-parse` records को `ProcessExecution/ActivitiesCache.csv` (या `.json`/`.jsonl`) के रूप में सहेजता है
और उन्हें संयुक्त `-j` timeline में जोड़ता है। `super-timeline` set किए गए हर समय के लिए एक event बनाता है:

| फ़ील्ड | Event |
|---|---|
| `StartTime` | `Windows Timeline activity start (<type>)` |
| `EndTime` | `Windows Timeline activity end (<type>)` |
| `LastModifiedTime` | `Windows Timeline activity last modified` |
| `LastModifiedOnClient` | `Windows Timeline activity last modified on the client device` |
| `OriginalLastModifiedOnClient` | `Windows Timeline activity originally last modified on the client device` |
| `CreatedInCloud` | `Windows Timeline activity created in the cloud` |
| `ExpirationTime`, `LocalExpirationTime` | `Windows Timeline activity expiration (scheduled removal)`, `… local expiration (scheduled removal)` |
| `CreatedTime` | `Windows Timeline pending operation created` |
| `OperationExpirationTime` | `Windows Timeline pending operation expiration (scheduled removal)` |

`<type>` type का नाम या `type <number>` होता है। किसी pending operation के activity समयों को
`Windows Timeline pending operation: activity start (<type>)` आदि label दिया जाता है। Start और end
`recorded_activity` हैं; modification और cloud समय `activity_metadata`; expirations
`configuration_metadata`, यानी scheduled समय जो किसी घटित बात का वर्णन नहीं करते। Event का path content URI
है, अन्यथा application। बिना किसी समय वाला record parse किए गए output में रहता है और बिना समय वाले record के
रूप में गिना जाता है।

## जाँच की रणनीति { #investigation-strategy }

1. पहले `AccountFolder` और `PlatformDeviceID` जाँचें: device identifiers गिनें, और बाकी को इस computer पर
   हुई activity के रूप में पढ़ने से पहले अन्य devices की activities और `CreatedInCloud` वाली activities को
   अलग रखें।
2. `ActivityTypeName` को `Open` पर filter करें और खोली गई files के लिए `Description` और `ContentURI` पढ़ें,
   application के लिए `App` या `AppPath`।
3. कोई program कितनी देर उपयोग हुआ, यह देखने के लिए `AppInUse` अवधियों, `ActiveDurationSeconds` और उनके
   `EndTime` का उपयोग करें, फिर `CopyPaste` activities के `ParentActivityID` को उस अवधि से मिलाएँ जिससे वे
   संबंधित हैं।
4. `Status` `Deleted` वाली rows और `ActivityStatusName` `Deleted` वाली rows देखें: Timeline से या service
   द्वारा हटाई गई activities।
5. [Prefetch](prefetch.md), [UserAssist](userassist.md), [Jump Lists](jump-lists.md), [LNK](lnk.md) और
   `$MFT` से पुष्टि करें। Content URI के volume और object identifiers की तुलना उन object identifiers से की जा
   सकती है जो LNK files दर्ज करती हैं।

## परीक्षित संस्करण { #tested-versions }

परीक्षण DFIR Artifact Museum के सार्वजनिक databases का उपयोग करते हैं, जिनके परिणाम Python के `sqlite3`
module, dissect.database और Plaso ने स्वतंत्र रूप से पढ़े:

- Windows 10 (schema version 29), जिसमें सब कुछ database file में है, और Windows 10 (schema version 28),
  जिसमें अधिकांश activities `-wal` file में हैं।
- Windows 11 (schema version 29), जिसकी database file एक खाली page है और जिसकी सभी tables `-wal` file में
  हैं।
- Synthetic databases: Windows 10 1803 schema, pending operations, clipboard text, deleted activities और
  operations, अज्ञात columns और types, और क्षतिग्रस्त, लापता और अन्य प्रकार की files।

## अधिक जानकारी { #further-details }

- [Microsoft — Windows activity history and your privacy](https://support.microsoft.com/en-us/windows/windows-activity-history-and-your-privacy-2b279964-44ec-8c2f-e0c2-6779b07d2cbd)
- [Microsoft — KNOWNFOLDERID](https://learn.microsoft.com/en-us/windows/win32/shell/knownfolderid)
- [SQLite — Write-Ahead Logging](https://www.sqlite.org/wal.html)
- [Plaso — Windows Timeline parser](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_timeline.py)
- [Velociraptor — SQLiteHunter ActivitiesCache definition](https://github.com/Velocidex/SQLiteHunter/blob/master/definitions/Windows_ActivitiesCache.yaml)
- [artifacts-kb — ActivitiesCache database](https://artifacts-kb.readthedocs.io/en/latest/sources/windows/ActivitiesCacheDatabase.html)
- [Salt4n6 — Windows 10 Timeline forensic artefacts](https://salt4n6.com/2018/05/03/windows-10-timeline-forensic-artefacts/)
- [kacos2000 — WindowsTimeline](https://github.com/kacos2000/WindowsTimeline)
