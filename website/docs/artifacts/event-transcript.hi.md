# डायग्नोस्टिक डेटा (EventTranscript.db) { #diagnostic-data-eventtranscriptdb }

## Database में क्या दर्ज होता है { #what-the-database-records }

Windows, Connected User Experiences and Telemetry service (`DiagTrack`) के ज़रिए Microsoft को डायग्नोस्टिक
डेटा भेजता है। **"Turn on the Diagnostic Data Viewer"** चालू होने पर ("Settings > Privacy & security >
Diagnostics & feedback" में, "View diagnostic data" के अंतर्गत), service हर event की एक copy एक SQLite
database, `EventTranscript.db`, में भी रखती है, ताकि "Diagnostic Data Viewer" app उसे दिखा सके। यह setting
डिफ़ॉल्ट रूप से बंद रहती है, इसलिए ज़्यादातर computers पर यह database नहीं होता।

हर event का एक नाम (जैसे `Win32kTraceLogging.AppInteractivitySummary` या
`Microsoft.NotepadApp.ProcessLaunchStart`), एक समय, उस user का SID जिससे वह संबंधित है (system के लिए खाली),
उसे log करने वाली binary, producer (Windows, Microsoft Edge और अन्य) और एक JSON payload होता है: `data` में
event के अपने fields होते हैं, और `ext` में वह device, operating system, app और user जिनसे वह आया। Privacy
tags events को वर्गों में बाँटते हैं: Browsing History, Product and Service Usage, Product and Service
Performance, Software Setup and Inventory, Device Connectivity and Configuration और अन्य। जाँच में काम आने
वाले events में ये शामिल हैं:

- `Win32kTraceLogging.AppInteractivitySummary`: foreground में रहा कोई app, उसके
  `AggregationStartTime`, वह कितनी देर focus में रहा और keyboard, mouse और अन्य input के seconds के साथ,
  app ID और version के अनुसार;
- Microsoft Edge के `…HistoryJournal…` events (Browsing History tag वाले): जिन pages पर navigate किया गया,
  वे `navigationUrl`, page title, tab और referrer के साथ;
- app launches (`Microsoft.NotepadApp.ProcessLaunchStart` और अन्य), software installation और update events,
  devices और उनके drivers।

<span class="evidence-strength">सर्वोत्तम निष्कर्ष:</span> telemetry client ने यह event, इस payload के साथ,
अपनी घड़ी के अनुसार event time पर दर्ज किया। कोई event क्या दिखाता है, यह उसके producer और payload पर निर्भर
करता है: कई events समय-समय पर बनने वाले सारांश या state reports होते हैं, actions नहीं।

## स्थान और संग्रह { #location-and-collection }

```text
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db-wal
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db-shm
```
Database केवल तभी मौजूद रहता है जब viewer चालू हो: उसे बंद करने पर database delete हो जाता है। Service उसे
SQLite के write-ahead log (WAL) mode में खुला रखती है, इसलिए उसके सबसे नए events तब तक केवल
`EventTranscript.db-wal` में रहते हैं जब तक SQLite उन्हें database file में copy नहीं कर देता। `-wal`
file हमेशा एकत्र करें; `-shm` file log का केवल एक index है और उसकी ज़रूरत नहीं है। Files को किसी volume
shadow copy से या locked files पढ़ सकने वाले collector से copy करें। Directory input और `auto-parse` किसी भी
गहराई पर मौजूद हर `EventTranscript.db` को उसके बगल वाली files के साथ पढ़ते हैं; एक database के लिए `-f` का
उपयोग करें।

Settings registry में हैं: `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Diagnostics\DiagTrack\EventTranscriptKey`
(viewer चालू रहने पर `EnableEventTranscript` 1), और डायग्नोस्टिक डेटा का level
`HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\DataCollection` में (optional diagnostic data के
लिए `AllowTelemetry` 3)। Juntei इन्हें नहीं पढ़ता।

## विश्लेषक के लिए सावधानियाँ { #analyst-cautions }

- `Time` event का `timestamp` column है, UTC में एक FILETIME। परीक्षित हर database में यह वही क्षण है जो
  payload का `time` है। फिर भी यह telemetry client की घड़ी है, जो system clock से अलग हो सकती है: pause और
  resume किए गए एक lab VM पर हर event time system clock से 4 दिन और 10 घंटे पीछे था, क्योंकि हर resume के
  बाद Windows ने system clock आगे कर दी और telemetry client की घड़ी उसके साथ आगे नहीं बढ़ी। Times पर भरोसा
  करने से पहले कुछ events की तुलना अन्य sources से करें। इसमें `AppInteractivitySummary` event मदद करता है:
  उसका समय उसके aggregation का अंत है, इसलिए उसका `AggregationStartTime` जोड़ `AggregationDurationMS` event
  time के पास होना चाहिए, और lab VM के database में उसका `AggregationStartTime` system clock से आया था।
- डिफ़ॉल्ट रूप से database 1 GB या 30 दिनों तक के events रखता है, जो भी सीमा पहले पूरी हो, और पुराने events
  हटा दिए जाते हैं (Microsoft का "Diagnostic Data Viewer" documentation; viewer app ये सीमाएँ बदल सकता है)।
  `TelClientSynthetic.EventTranscriptEnabled_0` दर्ज करता है कि viewer कब चालू किया गया: lab VM पर यह पहला
  event था।
- System events के लिए `UserSID` खाली होता है। Well-known SIDs के नाम `User` में दिए जाते हैं; किसी local या
  domain account का SID नाम में resolve नहीं किया जाता, क्योंकि database में नाम नहीं होता। Payload के
  `ext.user.localId` और `ext.device.localId` telemetry के लिए user और device के identifiers हैं, नाम नहीं।
- `LoggingBinary` वह program या DLL है जिसने event log किया (`svchost.exe` में चलने वाली service के लिए
  `svchost_?<dll>?`, packaged app के लिए package full name, और Windows को पता न होने पर `?unknown?`)। यह
  हमेशा वह program नहीं होता जिसके बारे में event है: payload पढ़ें।
- Tags database की अपनी tables (`event_tags` और `tag_descriptions`) से आते हैं, और जहाँ database में English
  नाम हो, वहाँ English में होते हैं।
- Payload को उसी JSON object के रूप में रखा जाता है जो वह है। जो payload JSON object नहीं है, या 1 MiB से
  लंबा है, उसे text के रूप में रखा जाता है (1 MiB पर काटकर) और `Problems` में उसका नाम दिया जाता है।
- `-wal` file pages के पुराने versions रखती है। वहाँ या free space में बचे deleted events `Status`
  `Deleted` के साथ, एक confidence और उनके मिलने की जगह सहित recover किए जाते हैं। Table में अब भी मौजूद
  events की copies नहीं लिखी जातीं; बिना समय वाले carved records (table के ढाँचे से दोबारा बनाए गए) छोड़ दिए
  जाते हैं और database के problems में गिने जाते हैं।

## Juntei से parse करें { #parse-with-juntei }

```text
Usage: juntei parse-sqlite event-transcript <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for EventTranscript.db
  -f, --file <FILE>      File path to EventTranscript.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```
```bash
juntei parse-sqlite event-transcript -d EventTranscript -o event-transcript.csv
juntei parse-sqlite event-transcript -f EventTranscript.db -t jsonl \
  | jq 'select(.EventName | test("HistoryJournal")) | {Time, url: .Payload.data.navigationUrl}'
```
CSV डिफ़ॉल्ट फ़ाइल format है। `-t csv`, `-t json` या `-t jsonl` के साथ `-o` न देने पर records stdout पर
लिखे जाते हैं। दोनों में से कोई विकल्प न देने पर केवल सारांश दिखता है। मौजूदा output को overwrite करने के
लिए `-C` जोड़ें। Output कभी भी database या उसकी `-wal` या `-shm` file के ऊपर नहीं लिखा जाता, `-C` के साथ
भी नहीं।

Juntei database को SQLite के बिना और उसे बदले बिना पढ़ता है, और उसकी `-wal` file के committed frames को
वैसे ही लागू करता है जैसे SQLite करता। यह `events_persisted` की हर row के लिए एक record लिखता है, उनकी
tables से लिए गए producer, provider group, tags और categories के साथ, और फिर recover किए गए deleted events।
Columns नाम से ढूँढ़े जाते हैं, इसलिए `user_version` 11 (`producer_id_text`) और 12 (`producer_id_name`)
के producer names, दोनों पढ़े जाते हैं, और lookup tables के बिना वाले database के IDs वैसे ही रहते हैं। एक
database से अधिकतम 5,000,000 events पढ़े जाते हैं।

सारांश में databases (और कितनों पर `-wal` file लागू हुई), events, event names, producer के अनुसार events,
user SIDs, event times की range, बिना समय वाले events, recover किए गए deleted events, uncommitted या invalid
log frames की rows, और problems गिने जाते हैं। जिस database की `-wal` file लापता, अपठनीय या क्षतिग्रस्त
हो, उसे report किया जाता है और जितना संभव हो उतना पढ़ा जाता है। `EventTranscript.db` नाम की ऐसी file जो यह
database नहीं है, report करके छोड़ दी जाती है; बाकी databases फिर भी पढ़े जाते हैं।

## आउटपुट fields { #output-fields }

| फ़ील्ड | व्याख्या |
|---|---|
| `SourceFile` | पढ़ा गया database, input directory के सापेक्ष, या `-f` के साथ उसका नाम। |
| `Status` | `Live` मौजूदा पंक्तियाँ और `Deleted` पुनर्प्राप्त की गई हटाई गई पंक्तियाँ दर्शाता है। `Uncommitted` बिना कमिट वाले लेनदेन और `InvalidWAL` अमान्य लॉग फ़्रेम से मिली पंक्तियाँ दर्शाता है। ये दोनों निर्यात में रहती हैं, पर हटाई गई पंक्तियों की गिनती और `super-timeline` में शामिल नहीं होतीं। |
| `Time` | Event का समय (UTC), `timestamp` से, telemetry client की घड़ी के अनुसार। |
| `EventName`, `EventNameHash` | `full_event_name` (provider का नाम और event का नाम) और उसका hash, जिसका उपयोग tag tables करती हैं। |
| `Producer`, `ProducerID` | `producers` से producer का नाम (Windows, Microsoft Edge और अन्य) और उसका ID। |
| `ProviderGroupGUID`, `ProviderGroupID` | `provider_groups` से provider group का GUID, और उसका ID। |
| `LoggingBinary`, `FriendlyLoggingBinary` | Event log करने वाली binary और उसका friendly name, उन NUL characters के बिना जिनसे कुछ rows समाप्त होती हैं। |
| `UserSID`, `User`, `UserSource` | वह SID जिससे event संबंधित है, जैसा संग्रहीत है। `User` केवल well-known SIDs के नाम देता है (`UserSource` `WellKnownSID`); किसी अन्य SID के लिए खाली। |
| `Tags` | Event के privacy tags, `event_tags` और `tag_descriptions` से (CSV में उनके बीच `, `)। जिस tag का description नहीं है, उसकी संख्या रहती है। |
| `Categories` | Event की categories, `event_categories` और `categories` से, जब database में कोई हों। |
| `EventKeywords`, `IsCore`, `CompressedPayloadSize` | जैसे संग्रहीत हैं: event के keyword bits, क्या वह core event है, और भेजे जाते समय payload का compressed size। |
| `Payload` | JSON payload: CSV में compact JSON text, JSON और JSONL में स्वयं object। JSON object न होने या बहुत लंबा होने पर text (`Problems` देखें)। |
| `RowID` | Event का row ID। |
| `OtherColumns` | Row के वे columns जिनकी व्याख्या नहीं की गई और जिनमें कोई value है (`extra1` से `extra3`)। |
| `Confidence`, `RecoveredFrom`, `LostColumns` | Recover की गई row के लिए: उसकी table से मिलान कितना निश्चित है, उसका record कहाँ मिला (page, offset, free space या कोई पुराना `-wal` frame), और वे columns जिनके values खो गए। |
| `Problems` | जो समय समय नहीं हैं, ऐसे IDs जो अपनी table में नहीं हैं, ऐसे payloads जो JSON objects नहीं हैं या काटे गए, और क्षति। इसे दबाएँ नहीं। |

0 समय होने पर field खाली रहता है; जो समय 1980 के बाद का FILETIME नहीं है, उसे उसके field से बाहर रखा जाता
है और `Problems` में उसका नाम दिया जाता है। JSON और JSONL में वही fields उसी क्रम में typed values के साथ
होते हैं: संख्याएँ संख्या ही रहती हैं और लापता values `null` होती हैं। `Tags`, `Categories` और
`LostColumns` lists हैं, और `Payload` और `OtherColumns` objects। `auto-parse -Z` `Time` को convert करता है
और payload को वैसा ही छोड़ देता है जैसा वह संग्रहीत है।

## Timeline व्यवहार { #timeline-behavior }

`auto-parse` records को `SystemInformation/EventTranscript.csv` (या `.json`/`.jsonl`) के रूप में सहेजता
है और उन्हें संयुक्त `-j` timeline में जोड़ता है। `super-timeline` समय वाले हर event के लिए एक timeline
event बनाता है:

| फ़ील्ड | Event |
|---|---|
| `Time` | `Diagnostic data event (<event name>)` |

यह `recorded_activity` है। Event का path logging binary है और उसका user well-known नाम, अन्यथा SID। Payload
केवल parse किए गए output में रहता है। बिना समय वाला event parse किए गए output में रहता है और बिना समय वाले
event के रूप में गिना जाता है।

## जाँच की रणनीति { #investigation-strategy }

1. पहले घड़ी जाँचें: पहले और आख़िरी event times की तुलना संग्रह के समय से करें, और किसी
   `AppInteractivitySummary` event के `AggregationStartTime` की तुलना उसके event time से।
2. `Tags` को Browsing History पर filter करें, और Edge ने जिन pages पर navigate किया, उनके लिए
   `Payload.data.navigationUrl` पढ़ें।
3. Foreground में रहे apps, वे कितनी देर रहे और कितने input के साथ, यह जानने के लिए
   `AppInteractivitySummary` events पढ़ें, और शुरू किए गए programs के लिए app launch events।
4. Install, update या remove किए गए software के लिए `Tags` में Software Setup and Inventory देखें।
5. [वेब ब्राउज़र](browser.md), [Windows टाइमलाइन](activities-cache.md),
   [SRUM](srum.md), [Prefetch](prefetch.md) और event logs से पुष्टि करें।

## परीक्षित संस्करण { #tested-versions }

- Plaso का सार्वजनिक database: Windows 10 build 19041, `user_version` 11, Windows और Microsoft Edge के
  2,526 events; values plaso के test से मेल खाते हैं।
- एक lab VM का database: Windows 11 build 26300, `user_version` 12, उसकी `-wal` file के साथ। इसके छह
  events tests में रखे गए हैं, identifiers बदलकर।
- Synthetic databases: दो भाषाओं में tags, categories, ऐसे producers और provider groups जो किसी row की ओर
  इशारा नहीं करते, ऐसे payloads जो JSON नहीं हैं या बहुत लंबे हैं, लापता समय, deleted और uncommitted events,
  lookup tables के बिना events table, और क्षतिग्रस्त, लापता और अन्य प्रकार की files।

परिणामों की तुलना Python के `sqlite3` module द्वारा की गई एक स्वतंत्र reading से की गई।
[पार्सर सत्यापन](../resources/validation.md#diagnostic-data) देखें।

## अधिक जानकारी { #further-details }

- [Microsoft — Diagnostic Data Viewer overview](https://learn.microsoft.com/en-us/windows/privacy/diagnostic-data-viewer-overview)
- [SQLite — Write-Ahead Logging](https://www.sqlite.org/wal.html)
- [Plaso — EventTranscript parser](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_eventtranscript.py)
