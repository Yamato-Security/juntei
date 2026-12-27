# Windows सूचनाएँ (wpndatabase.db) { #windows-notifications-wpndatabasedb }

## Database में क्या दर्ज होता है { #what-the-database-records }

Apps toast notifications दिखाने, अपनी Start tiles और badges update करने और raw push notifications पाने
के लिए Windows Push Notification Platform का उपयोग करते हैं। हर user की Windows Push Notifications User
Service (`WpnUserService_<id>`) इन्हें user की profile में एक SQLite database, `wpndatabase.db`, में
रखती है:

- `Notification`: Windows द्वारा रखे गए हर notification के लिए एक row, उसके type (`toast`, `tile`,
  `badge` या `raw`; `toastCondensed` ऐसे toast को चिह्नित करता है जिसे एक placeholder तक घटा दिया गया
  हो), app द्वारा दिए गए XML payload (toast में दिखा title और text, उसका launch argument, images और
  buttons), app के tag और group, और उसके आने और expire होने के समय के साथ;
- `NotificationHandler`: platform के साथ registered हर app के लिए एक row (उसका app ID: एक
  AppUserModelID, app के साथ एक package family name, या किसी desktop program का path), उसके type और row
  के बनने और आखिरी बार बदलने के समय के साथ;
- `HandlerSettings` और `HandlerAssets`: हर app की notification settings और assets;
- `NotificationData`: वे values जो किसी app ने toast में bind कीं, जैसे progress bar का value और title;
- `WNSPushChannel`: Windows Push Notification Services के साथ apps द्वारा खोले गए cloud push channels,
  उनके URI और समयों के साथ;
- `TimedNotification` (Windows 11) और `TransientTable`: timers और delivery details, सामान्यतः खाली;
- `Metadata`: Windows हर app के लिए हर type के कितने notifications रखता है।

कोई notification table में तब तक रहता है जब तक वह expire न हो जाए, या user, app या app की limit उसे
हटा न दे। Lab VM पर, अगर app ने कोई और समय set नहीं किया, तो toast आने के तीन दिन बाद expire हुआ;
उसे dismiss करने या हटाने से उसकी row delete हो गई; और हर app के 20 toasts (`toast:maxCount`) से आगे
Windows ने सबसे पुराने toasts को `toastCondensed` rows से बदल दिया, जो ID, tag, group और समय रखती हैं
लेकिन payload नहीं। किसी toast को उसी tag और group वाले दूसरे toast से बदलने पर पुरानी row delete हुई और
नए ID के साथ एक नई row लिखी गई। Scheduled toast तभी लिखा गया जब Windows ने उसे deliver किया। जो desktop
apps packaged नहीं हैं, उनकी tiles और badges संग्रहीत नहीं हुईं।

<span class="evidence-strength">सर्वोत्तम निष्कर्ष:</span> Windows को arrival time पर app से notification
मिला, उसी text और actions के साथ जो app ने दिए। उसकी मौजूदगी यह नहीं दिखाती कि user ने उसे देखा, पढ़ा
या उस पर कोई कार्रवाई की, और text वही है जो app ने लिखा।

## स्थान और संग्रह { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db-wal
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db-shm
```

Database SQLite के write-ahead log (WAL) mode में है, और user के sign in रहने तक service उसे खुला रखती है।
उसके सबसे नए बदलाव तब तक केवल `wpndatabase.db-wal` में रहते हैं जब तक SQLite उन्हें database file में
copy नहीं कर देता, जो default रूप से तब होता है जब log में लगभग 1,000 pages हो जाते हैं: lab VM पर एक
test session के सभी toasts अब भी केवल `-wal` file में थे। Database के बगल वाली `-wal` file हमेशा एकत्र
करें; `-shm` file log का केवल एक index है। खुली files के file system समय उनकी सामग्री से पीछे रह सकते हैं,
इसलिए notifications की तारीख उनसे तय न करें। Directory input और `auto-parse` किसी भी गहराई पर मौजूद हर
`wpndatabase.db` को उसके बगल वाली files के साथ पढ़ते हैं; एक database के लिए `-f` का उपयोग करें।

Windows 10 के शुरुआती builds notifications को उसी folder की एक अलग file, `appdb.dat`, में रखते थे।
Juntei उसे नहीं पढ़ता।

## विश्लेषक के लिए सावधानियाँ { #analyst-cautions }

- `ArrivalTime` वह समय है जब Windows ने notification संग्रहीत किया: lab VM पर यह app की call से ठीक
  पहले और ठीक बाद log किए गए समयों के बीच पड़ा। Scheduled toast के लिए यह delivery का समय है।
- `ExpiryTime` एक scheduled समय-सीमा है: app का `ExpirationTime`, अन्यथा (lab VM पर) arrival के तीन दिन
  बाद। Collection के समय अतीत का समय होने का अर्थ है कि Windows ने row अभी तक नहीं हटाई थी।
- `BootTime` वह boot है जिसमें notification आया (`BootId`, एक FILETIME जो lab VM पर WMI द्वारा report
  किए गए boot time से मेल खाया)। `ExpiresOnReboot` तब set होता है जब app ने चाहा कि अगले restart पर
  notification, notification center से हट जाए।
- किसी handler का `HandlerCreatedTime` वह समय है जब app ने पहली बार platform के साथ register किया (lab VM
  पर, किसी नए app ID का पहला toast), और `HandlerModifiedTime` वह समय जब उसकी row आखिरी बार बदली। ये UTC
  में text के रूप में लिखे जाते हैं। Handler अपने notifications से अधिक समय तक बना रहता है, इसलिए यह
  दिखा सकता है कि किसी app ने notifications भेजे, उनके हट जाने के काफ़ी समय बाद भी।
- Title, body और images वही हैं जो app ने payload में रखे। App ID वह program चुनता है जिसने notification
  भेजा: कोई भी program PowerShell के ID या किसी गढ़े हुए ID के तहत toasts भेज सकता है, जैसा lab fixtures
  करते हैं।
- `DisplayTimestamp` वह समय है जिसे app ने दिखाने के लिए चुना, notification के आने का समय नहीं। Time zone
  के बिना वाला value जैसा लिखा है वैसा रखा जाता है।
- `toastCondensed` rows में कोई text नहीं होता। जिस पूरे toast को उन्होंने बदला, वह deleted row के रूप में
  बचा रह सकता है।
- User या app द्वारा हटाए गए notifications table में नहीं होते। Free space में या `-wal` file के पुराने
  pages में बची deleted rows `Status` `Deleted` के साथ, एक confidence और उनके मिलने की जगह सहित recover की
  जाती हैं। उनका confidence सामान्यतः `Low` होता है; जो shape किसी row में fit होता है लेकिन जिसमें कोई
  valid समय नहीं होता, वह `Problems` में यह बताता है। जो rows अब भी live हैं, उनके पहले के versions (वही ID
  और type) नहीं लिखे जाते।
- `HandlerSettings` keys Microsoft द्वारा documented नहीं हैं और जैसी संग्रहीत हैं वैसी रखी जाती हैं। Lab
  VM पर एक नए desktop app में `s:toast` और `s:banner` 1 पर set थे।
- Push channel URIs में app की cloud service के access tokens होते हैं। इन्हें संवेदनशील मानें।
- `DataVersion` जैसा संग्रहीत है वैसा रखा जाता है। Lab VM पर, bound data वाले toast के बाद Windows ने इसे
  हर row में दोबारा लिखा।

## Juntei से parse करें { #parse-with-juntei }

```text
Usage: juntei parse-sqlite notifications <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows notification databases
                         (wpndatabase.db)
  -f, --file <FILE>      File path to one wpndatabase.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite notifications -d Users -o notifications.csv
juntei parse-sqlite notifications -f wpndatabase.db -t jsonl \
  | jq 'select(.RecordType == "Notification") | {ArrivalTime, AppID, Title, Body, Launch}'
```

CSV डिफ़ॉल्ट फ़ाइल format है। `-t csv`, `-t json` या `-t jsonl` के साथ `-o` न देने पर records stdout पर
लिखे जाते हैं। दोनों में से कोई विकल्प न देने पर केवल सारांश दिखता है। मौजूदा output को overwrite करने के
लिए `-C` जोड़ें। Output कभी भी database या उसकी `-wal` या `-shm` file के ऊपर नहीं लिखा जाता, `-C` के साथ
भी नहीं।

Juntei database को SQLite के बिना और उसे बदले बिना पढ़ता है, और उसकी `-wal` file के committed frames को
वैसे ही लागू करता है जैसे SQLite करता। यह `RecordType` column वाली एक file लिखता है:

- `Notification`: हर `Notification` row के लिए एक record, उसके handler के app ID, type और समयों और उसकी
  `NotificationData` values के साथ;
- `Handler`: हर `NotificationHandler` row के लिए एक record, बिना notifications वाले apps के लिए भी, उसके
  कितने live notifications हैं, और उसकी settings और assets के साथ;
- `PushChannel` और `TimedNotification`: उन tables की हर row के लिए एक record, handler के app ID के साथ;

फिर recover की गई deleted rows। Handlers और channels कम होते हैं, और उन्हें notifications वाली file में ही
रखने से हर app का context एक ही table में रहता है; उन्हें अलग करने के लिए `RecordType` पर filter करें।
Tables और उनके columns नाम से ढूँढ़े जाते हैं, इसलिए Windows 10 और Windows 11 के schemas, दोनों पढ़े जाते
हैं; जिन columns की व्याख्या नहीं की जाती, उनके values `OtherColumns` में रहते हैं।

Payload XML को उसके document type declaration के बिना, उसके आकार, गहराई और elements की संख्या की सीमाओं
के भीतर पढ़ा जाता है। Title text वाले पहले binding का पहला text है, और body उसी binding का बाकी text;
attribution के रूप में रखा गया text अलग रखा जाता है। Tile अपना text हर size के लिए एक binding में दोहराता
है, इसलिए केवल पहला पढ़ा जाता है; सभी के templates सूचीबद्ध किए जाते हैं। जो payload well-formed नहीं है,
उसमें damage से पहले तक पढ़ा गया हिस्सा रहता है, और `Problems` में एक note होता है। Raw notifications में
app का अपना data होता है, जो जैसा संग्रहीत है वैसा रखा जाता है और XML के रूप में नहीं पढ़ा जाता।

सारांश में databases (और कितनों पर `-wal` file लागू हुई), users, schema versions, type के अनुसार
notifications, notifications वाले apps, handlers, push channels, recover की गई deleted rows, arrival times
की range, बिना किसी समय वाले records, और problems गिने जाते हैं। जिस database की `-wal` file लापता,
अपठनीय या क्षतिग्रस्त हो, उसे report किया जाता है और जितना संभव हो उतना पढ़ा जाता है। `wpndatabase.db`
नाम की ऐसी file जो notification database नहीं है, report करके छोड़ दी जाती है; बाकी databases फिर भी पढ़े
जाते हैं।

## आउटपुट fields { #output-fields }

| फ़ील्ड | व्याख्या |
|---|---|
| `SourceFile` | पढ़ा गया database, input directory के सापेक्ष, या `-f` के साथ उसका नाम। |
| `User`, `UserSource` | User: database के path में profile folder (`ProfilePath`)। Profile folder के बाहर के database के लिए खाली। |
| `RecordType` | `Notification`, `Handler`, `PushChannel` या `TimedNotification`। |
| `Status` | `Live` मौजूदा पंक्तियाँ और `Deleted` पुनर्प्राप्त की गई हटाई गई पंक्तियाँ दर्शाता है। `Uncommitted` बिना कमिट वाले लेनदेन और `InvalidWAL` अमान्य लॉग फ़्रेम से मिली पंक्तियाँ दर्शाता है। ये दोनों निर्यात में रहती हैं, पर हटाई गई पंक्तियों की गिनती और `super-timeline` में शामिल नहीं होतीं। |
| `ArrivalTime`, `ExpiryTime` | Notification कब आया और कब expire होगा (UTC)। |
| `NotificationType` | `toast`, `tile`, `badge`, `raw` या `toastCondensed`, जैसा संग्रहीत है। |
| `AppID`, `HandlerType` | Handler का app ID और type: `app:desktop` (कोई desktop program या उसके द्वारा register किया गया app ID), `app:immersive` (packaged app) या `app:system` (Windows component)। |
| `Title`, `Body`, `Attribution` | Payload का text: पहली line; बाकी lines, line breaks से जोड़ी गईं; attribution के रूप में रखा गया text। |
| `Launch`, `ActivationType`, `Scenario` | Root element का `launch` argument (toast पर click करने से क्या खुलता है या app को क्या पास होता है), `activationType` और `scenario` (जैसे `reminder`, `alarm` या `incomingCall`)। |
| `Template` | हर binding का template, `, ` से जोड़ा गया: अधिकांश toasts के लिए `ToastGeneric`, और tile के sizes, जैसे `TileSmall, TileMedium, TileWide`। |
| `ImageSources` | हर image का `src`, CSV में ` \| ` से जोड़ा गया। |
| `Actions` | हर button या menu item का `Content`, `Args` (उसके `arguments`) और `ActivationType`; CSV में `content (arguments)`, ` \| ` से जोड़े गए। |
| `BadgeValue` | Badge का `value`: कोई number या glyph का नाम। |
| `DisplayTimestamp` | Payload का `displayTimestamp`, UTC में, या time zone न होने पर जैसा लिखा है। |
| `Tag`, `Group` | Notification के लिए app का tag और group, जैसे संग्रहीत हैं। उसी tag और group वाला नया notification पुराने की जगह ले लेता है। |
| `NotificationData` | Payload के `{placeholders}` में bind किए गए values, key के अनुसार। |
| `ExpiresOnReboot` | क्या notification अगले boot पर हटा दिया जाता है। |
| `BootTime` | `BootId`: उस boot की शुरुआत जिसमें notification आया (UTC)। |
| `HandlerCreatedTime`, `HandlerModifiedTime` | Handler row कब बनी और आखिरी बार कब बदली (UTC)। Notification और channel records पर ये record के handler का वर्णन करते हैं। |
| `NotificationCount` | Handler records पर: handler के live notifications। |
| `HandlerSettings`, `HandlerAssets` | Handler records पर: handler की `HandlerSettings` और `HandlerAssets` rows, key के अनुसार। |
| `WNSID`, `ParentID` | Handler का `WNSId` (samples में desktop program के लिए `NonImmersivePackage`; Windows component के लिए `System` या कोई package नाम; packaged apps के लिए खाली) और `ParentId`। |
| `ChannelID`, `ChannelURI` | Push channel का ID और URI। |
| `ChannelCreatedTime`, `ChannelExpiryTime` | Push channel कब खुला और कब expire होगा (UTC)। |
| `URL` | Timed notification का `Url`। |
| `NotificationID`, `Order` | Notification का `Id` (Windows के उसे condense करने पर भी बना रहता है) और `Order`, row की key (हर नई row के लिए नई)। |
| `HandlerID` | Handler का `RecordId`। |
| `ActivityID` | Notification का `ActivityId` GUID; सभी zeros होने पर खाली। |
| `PayloadType`, `DataVersion` | जैसे संग्रहीत हैं। |
| `TransientTable` | Notification की `TransientTable` rows, objects के रूप में। |
| `Payload` | Payload जैसा संग्रहीत है: XML text, byte order mark वाला UTF-16 text decode करके, या अन्य bytes के लिए hexadecimal digits। |
| `OtherColumns` | Row के वे columns जिनकी व्याख्या नहीं की गई, उनके values के साथ (उदाहरण के लिए handler के `WNFEventName` और `ContainerSid`, push channel का `DeviceVersion`, और timed notification के `TimerEventId` और `WnfStateName`)। |
| `Confidence`, `RecoveredFrom`, `LostColumns` | Recover की गई row के लिए: उसकी table से मिलान कितना निश्चित है, उसका record कहाँ मिला (page, offset, free space या कोई पुराना `-wal` frame), और वे columns जिनके values खो गए। |
| `Problems` | जो values decode नहीं हुईं, जो समय समय नहीं हैं, payload की क्षति, लापता handlers और अन्य क्षति। इसे दबाएँ नहीं। |

`ArrivalTime`, `ExpiryTime`, `BootTime` और push channel के समय FILETIMEs के रूप में संग्रहीत होते हैं और
अपनी 100-nanosecond precision के साथ UTC में लिखे जाते हैं। Handler के समय text के रूप में संग्रहीत होते
हैं जिसे SQLite UTC में लिखता है (`YYYY-MM-DD HH:MM:SS`)। Zero का अर्थ है set नहीं, और इससे field खाली
रहता है। जो value समय नहीं है, उसे उसके field से बाहर रखा जाता है और `Problems` में उसका नाम दिया जाता है।

JSON और JSONL में वही fields उसी क्रम में typed values के साथ होते हैं: संख्याएँ संख्या ही रहती हैं,
`ExpiresOnReboot` `true` या `false` होता है, और लापता values `null` होती हैं। `ImageSources`, `Actions`,
`TransientTable` और `LostColumns` lists हैं, और `NotificationData`, `HandlerSettings`, `HandlerAssets` और
`OtherColumns` objects हैं जिनकी keys जैसी संग्रहीत हैं वैसी रखी जाती हैं।

## Timeline व्यवहार { #timeline-behavior }

`auto-parse` records को `Communication/Notifications.csv` (या `.json`/`.jsonl`) के रूप में सहेजता है और
उन्हें संयुक्त `-j` timeline में जोड़ता है। `super-timeline` set किए गए हर समय के लिए एक event बनाता है:

| Record | फ़ील्ड | Event |
|---|---|---|
| `Notification` | `ArrivalTime` | `Windows notification arrived (<type>)` |
| `Notification` | `ExpiryTime` | `Windows notification expiration (<type>, scheduled removal)` |
| `Handler` | `HandlerCreatedTime` | `Windows notification handler created (app registered for notifications)` |
| `Handler` | `HandlerModifiedTime` | `Windows notification handler last modified` (only when it differs from the creation) |
| `PushChannel` | `ChannelCreatedTime` | `Windows push notification channel created` |
| `PushChannel` | `ChannelExpiryTime` | `Windows push notification channel expiration (scheduled)` |

`<type>` notification type है। Arrival `recorded_activity` है; handler का बनना और आखिरी बदलाव, और channel
का बनना `activity_metadata`; expirations `configuration_metadata`, यानी scheduled समय जो किसी घटित बात का
वर्णन नहीं करते। Event का path app ID है। Handler के समय एक ही बार, उसके अपने record पर दिखते हैं, हर
notification पर नहीं। `BootTime` और `DisplayTimestamp` से कोई event नहीं बनता। बिना किसी समय वाला record
parse किए गए output में रहता है और बिना समय वाले record के रूप में गिना जाता है।

## जाँच की रणनीति { #investigation-strategy }

1. `Handler` records की सूची देखें: कौन-से apps notifications के लिए registered थे, और कब से। कोई अप्रत्याशित
   desktop program या गढ़ा हुआ दिखने वाला app ID करीब से देखने लायक है।
2. `Notification` records को `ArrivalTime` के क्रम में पढ़ें: chat और mail previews, security product
   alerts, browser notifications, reminders और वे launch arguments जिन्हें toasts खोलते।
3. तब से हटाए गए notifications के लिए `Status` `Deleted` वाली rows जाँचें, और बहुत सारे toasts भेजने वाले
   apps के लिए `toastCondensed` rows।
4. `ExpiryTime` की तुलना collection के समय से करें: table में केवल वे notifications होते हैं जो अभी expire
   नहीं हुए थे या हटाए नहीं गए थे, और हर app के केवल सबसे नए notifications।
5. Apps के अपने data, [SRUM](srum.md) की push notification table, event logs और `AppID` में नामित programs
   के लिए [Prefetch](prefetch.md) से पुष्टि करें।

## परीक्षित संस्करण { #tested-versions }

परीक्षण Plaso के सार्वजनिक Windows 10 database (schema version 7) और उनके लिए बनाए गए databases का उपयोग
करते हैं। इनमें से दो उन rows को replay करते हैं जो Windows 11 build 26300 (schema version 8) ने एक lab VM
पर PowerShell से तीन app IDs के तहत भेजे गए काल्पनिक toasts के लिए संग्रहीत कीं: एक में बदलाव अब भी
`-wal` file में हैं, दूसरा condensing, removals और एक checkpoint के बाद का है। Synthetic databases में हर
notification type, असामान्य values और क्षतिग्रस्त payloads, एक rolled-back transaction, एक minimal table
और किसी अन्य program का database हैं; tests pages को क्षतिग्रस्त भी करते हैं, files को काटते हैं और logs
तोड़ते हैं। परिणामों को Python के `sqlite3` module और ElementTree से की गई एक स्वतंत्र reading, हर `-wal`
file की हर committed state और Plaso के test values से, और lab VM पर toasts भेजे जाने के समयों और boot time
से जाँचा गया।

## अधिक जानकारी { #further-details }

- [Microsoft — Tile, toast and badge schemas](https://learn.microsoft.com/en-us/uwp/schemas/tiles/tiles-xml-schema-portal)
- [Microsoft — Toast schema](https://learn.microsoft.com/en-us/uwp/schemas/tiles/toastschema/schema-root)
- [Microsoft — App notification content schema](https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/app-notifications-schema)
- [Microsoft — Toast progress bar and data binding](https://learn.microsoft.com/en-us/windows/apps/design/shell/tiles-and-notifications/toast-progress-bar)
- [Microsoft — ToastNotification.ExpirationTime](https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotification.expirationtime)
- [Microsoft — Windows Push Notification Services (WNS) overview](https://learn.microsoft.com/en-us/windows/apps/design/shell/tiles-and-notifications/windows-push-notification-services--wns--overview)
- [SQLite — Write-Ahead Logging](https://www.sqlite.org/wal.html)
- [Plaso — Windows push notification parser](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_push_notification.py)
- [Velociraptor — SQLiteHunter notification service definition](https://github.com/Velocidex/SQLiteHunter/blob/master/definitions/Windows_Notification_Service.yaml)
- [Velociraptor — Windows.Forensics.NotificationsDatabase](https://github.com/Velocidex/velociraptor-docs/blob/master/content/exchange/artifacts/Windows.Forensics.NotificationsDatabase.yaml)
