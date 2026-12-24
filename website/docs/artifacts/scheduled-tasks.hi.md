# शेड्यूल्ड टास्क फ़ाइलें { #scheduled-task-files }

## फ़ाइलें क्या दर्ज करती हैं { #what-the-files-record }

Task Scheduler 2.0 (Windows Vista और बाद के versions) हर registered task को `C:\Windows\System32\Tasks`
के नीचे एक XML file के रूप में रखता है। File का नाम task का नाम होता है, बिना extension के, और वह task के
अपने folders जैसे folders में रहती है: `\Microsoft\Windows\Defrag\ScheduledDefrag` की file
`Tasks\Microsoft\Windows\Defrag\ScheduledDefrag` है। ये files byte order mark के साथ UTF-16LE में होती हैं।
`schtasks /query /xml` और Task Scheduler console भी यही XML export करते हैं।

हर file Microsoft के Task Scheduler schema का पालन करती है:

- **`RegistrationInfo`**: task का URI (उसका नाम), author, description, registration date, source, version,
  documentation और security descriptor।
- **`Triggers`**: task कब शुरू होता है: किसी तय समय पर, daily, weekly या monthly schedule पर, startup पर,
  logon पर, idle होने पर, किसी event log event पर, register होने पर, session बदलने पर (connect, disconnect,
  lock या unlock) और, Windows 8 और बाद के versions के built-in tasks में, किसी WNF state के बदलने पर। हर
  trigger में वैकल्पिक start और end boundaries (वह कब सक्रिय होता है और कब expire होता है), repetition,
  delays और एक time limit होती है।
- **`Principals`**: वह account जिससे task चलता है (एक user या एक group), उसका logon type और run level।
- **`Settings`**: task enabled है या नहीं और hidden है या नहीं, उसकी time limit, idle, network, power और
  restart settings, और भी बहुत कुछ।
- **`Actions`**: task क्या चलाता है: arguments और working directory के साथ programs, COM handlers (एक class
  ID और data) और, पुराने systems पर, e-mails और message boxes।

Windows Vista और बाद के versions पुराने Task Scheduler 1.0 interface से register किए गए हर task के लिए task
XML के साथ-साथ `C:\Windows\Tasks` में एक binary `.job` file भी लिखते हैं। ऐसे task `at.exe` से, या पुराने
interface का उपयोग करने वाले किसी program से register होते हैं, जैसे कोई पुराना installer या कुछ updaters।
File का नाम task के नाम पर होता है: `At1.job` task `\At1` है। Format की specification इसे लिखने वालों में
Windows Vista, 7, 8, 8.1 और 10 के product versions गिनाती है। Microsoft के
[MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18)
का section 2.4 इस format का वर्णन करता है:

- **एक fixed-length हिस्सा** (68 bytes): file लिखने वाला Windows version (product version), file format version,
  job का UUID, उसकी strings और triggers के offsets, retry और idle settings, priority, maximum run time, और
  **सबसे हाल के run** का exit code, status और समय।
- **एक variable-length हिस्सा**: कितने instances चल रहे हैं, program (application name), उसके parameters और
  working directory, author, एक comment, task बनाने वाले program द्वारा रखा गया data, reserved data (आखिरी
  start error), triggers और एक वैकल्पिक job signature। Triggers task को एक बार, daily, weekly, तय तारीखों पर या
  तय weekdays पर monthly, idle होने पर, startup पर या logon पर शुरू करते हैं, एक begin date और start time से,
  वैकल्पिक end date, duration और repetition interval के साथ।

<span class="evidence-strength">सर्वोत्तम निष्कर्ष:</span> इस definition वाला task computer पर register किया
गया था: जब ये triggers fire होते हैं, तो ये actions इस account से चलते हैं। Task XML यह नहीं दिखाता कि task
चला या नहीं, या कब चला। Last run time वाली `.job` file दिखाती है कि Task Scheduler service ने task को आखिरी बार
उस local time पर, उस status और exit code के साथ शुरू किया; पहले के runs नहीं रखे जाते।

## स्थान और संग्रह { #location-and-collection }

```text
C:\Windows\System32\Tasks\<folder>\<task name>
C:\Windows\Tasks\<task name>.job
```

पूरे `System32\Tasks` tree और `Windows\Tasks` की `.job` files को `SOFTWARE` hive (उसकी `TaskCache` key में हर
task का registry वाला हिस्सा और उसके last run times होते हैं) और `Microsoft-Windows-TaskScheduler/Operational`
event log के साथ एकत्र करें। Directory input और `auto-parse` हर `Windows\System32\Tasks` folder के नीचे की हर
file और हर `Windows\Tasks` folder में सीधे रखी `.job` files पढ़ते हैं। `Windows\Tasks` में `SA.DAT` (service
की state file) और `desktop.ini` task files नहीं हैं। जब `-d` वाले folder का नाम ही `Tasks` हो (एक copy किया गया
`Tasks` folder), तो उसकी हर
file पढ़ी जाती है और task names उसी folder से शुरू होते हैं; उसमें सीधे रखी `.job` files, `.job` files के रूप में
पढ़ी जाती हैं। `-f` कहीं से भी एक task file, `.job` file या exported XML file पढ़ता है; `Tasks` folder के बाहर
task का नाम उसके URI से रखा जाता है, और `.job` file का नाम बिना `.job` के उसके file name से (`\At1`)। हर file उसकी content के आधार पर
पढ़ी जाती है: `.job` नाम से सहेजा गया task XML, XML के रूप में पढ़ा जाता है, और किसी दूसरे नाम वाली `.job`
file, `.job` file के रूप में।

## विश्लेषक के लिए सावधानियाँ { #analyst-cautions }

- **Registration date वही है जो register करने वाले program ने लिखी।** `RegistrationInfo/Date` XML से आती
  है, file system से नहीं। Console और `schtasks /create` आम तौर पर registration का समय लिखते हैं, लेकिन
  कोई installer या हमलावर का tool इसे छोड़ सकता है या कोई भी value लिख सकता है, और built-in tasks में अक्सर
  पुरानी तारीखें (2005 से 2010) होती हैं, उस समय की जब Microsoft ने उन्हें लिखा था।
- **ज़्यादातर समयों में offset नहीं होता।** Registration date और trigger boundaries XML dates के रूप में लिखी
  जाती हैं। Offset के बिना वे computer का local time होती हैं; `Z` का अर्थ UTC है, और कुछ में `-08:00` जैसा
  offset होता है। Juntei हर value को जैसी लिखी है वैसी ही रखता है और `RegistrationTimeZone` में और हर
  boundary के `StartBoundaryTimeZone` या `EndBoundaryTimeZone` में बताता है कि उसका आधार क्या है (`Local`,
  `UTC` या offset)।
- **Trigger एक schedule है, execution नहीं।** Start boundary वह समय है जब कोई trigger सक्रिय होता है, और
  यह task के register होने से बहुत पहले या बहुत बाद का हो सकता है। यह नहीं दिखाता कि task चला। Last run time
  और result [TaskCache](taskcache.md) में होते हैं; Task Scheduler log हर run दर्ज करता है (events 100, 102,
  200 और 201)।
- **File और registry में अंतर हो सकता है।** Task Scheduler हर task की एक copy `TaskCache` में रखता है।
  छेड़छाड़, अधूरे registration या क्षति के बाद कोई task एक जगह हो सकता है और दूसरी जगह नहीं, या दोनों जगह
  उसके actions अलग हो सकते हैं। दोनों की तुलना करें: इस command और `parse-registry taskcache` की action rows
  में `TaskName` और zero-based `ActionIndex` एक जैसे होते हैं।
- **यहाँ `Hidden` task की setting है।** `Settings/Hidden` किसी task को console में छिपा देता है, जब तक
  "Show Hidden Tasks" न चुना जाए। कई built-in tasks इसका उपयोग करते हैं। TaskCache का `Hidden` एक अलग चीज़
  है: ऐसा task जिसकी registry entries उसे छिपाने के लिए बदली गईं।
- **नाम, authors और descriptions free text हैं।** Built-in tasks
  `$(@%SystemRoot%\system32\defragsvc.dll,-801)` जैसी resource strings का उपयोग करते हैं। Task register करने
  वाला कोई भी व्यक्ति कोई भी author लिख सकता है, इसलिए कोई task Microsoft का होने का दावा कर सकता है और
  `\Microsoft\` folder में रह सकता है।
- **ऐसा URI जो file का path नहीं है** बताता है कि file का नाम बदला गया या उसे किसी दूसरे नाम से copy करके
  रखा गया। तब `PathMatchesURI` `false` होता है और सारांश ऐसे tasks की सूची देता है। कुछ built-in tasks के
  URI की शुरुआत में backslash नहीं होता; इसे अंतर नहीं गिना जाता।
- **Account principal का होता है।** Actions उस principal के रूप में चलते हैं जिसका नाम उनका `Context` देता
  है, या `Context` न होने पर इकलौते principal के रूप में। `User` उस principal का user है, या user न होने पर
  उसका group (`UserSource` बताता है कि कौन-सा)। Juntei `S-1-5-18` (`NT AUTHORITY\SYSTEM`) और `S-1-5-4`
  (`INTERACTIVE`) जैसे well-known SIDs को नाम देता है; बाकी SIDs जैसे लिखे हैं वैसे ही रहते हैं। `LogonType`
  `Password` का अर्थ है कि task register करते समय एक password संग्रहीत किया गया था, और `RunLevel`
  `HighestAvailable` task को account के सबसे ऊँचे अधिकारों के साथ चलाता है (administrator के लिए elevated)।
- **COM handler action एक DLL चलाता है।** कौन-सी DLL, यह जानने के लिए उसकी class ID को `SOFTWARE` hive
  (`Classes\CLSID\{…}\InprocServer32`) में खोजें।
- **E-mail और message actions पुराने हैं।** Windows 8 और बाद के versions इन्हें support नहीं करते; हाल ही
  में register किए गए task में ऐसा action असामान्य है।
- **क्षति होने पर भी जो पढ़ा गया, वह रहता है।** बीच में कटी या टूटे XML वाली file एक record देती है, जिसमें
  क्षति से पहले पढ़ी गई values होती हैं, और `Problems` बताता है कि पढ़ना कहाँ रुका। जो elements और
  attributes schema में नहीं हैं, वे `UnknownXML` में जैसे लिखे हैं वैसे ही रखे जाते हैं। जो files task XML
  नहीं हैं (खाली file, किसी दूसरी तरह का XML), उनके नाम output में न पढ़ी गई files के रूप में दिए जाते हैं और
  उन्हें सारांश में गिना जाता है।

`.job` files के लिए:

- **`.job` file केवल सबसे हाल का run रखती है।** हर run `LastRunTime`, `ExitCode` और `Status` को overwrite कर
  देता है। पहले के runs Task Scheduler event log में होते हैं। जो task कभी नहीं चला, उसका कोई last run time
  नहीं होता और उसका status `SCHED_S_TASK_HAS_NOT_RUN` होता है।
- **Last run time local time है।** यह बिना time zone वाला एक SYSTEMTIME है: service के लिखते समय computer का
  local time। `LastRunTimeZone` `Local` होता है। इसे convert करने से पहले उस तारीख के लिए computer का time zone
  (`SYSTEM` hive) जाँचें, और `super-timeline` को `--assume-offset` दें। Juntei संग्रहीत weekday को तारीख से
  मिलाकर जाँचता है और मेल न होने पर इसकी सूचना देता है।
- **Exit code आखिरी run का होता है।** जब आखिरी run पूरा हो चुका हो (`SCHED_S_TASK_READY`), तब `ExitCode`
  program का exit code है; run चलते समय, या task के कभी न चलने पर, इससे कुछ पता नहीं चलता। Program को शुरू
  होने से रोकने वाली error exit code के ज़रिए दी जाती है। `Status` task की स्थिति
  है: ready, running, disabled, has not run, terminated (run रोक दिया गया) या कोई दूसरी `SCHED_S_*` या
  `SCHED_E_*` value। `JobDetails.StartError` में आखिरी start error होती है। जिन values का नाम है, वे नाम के साथ
  दिखती हैं, जैसे `SCHED_S_TASK_RUNNING (0x00041301)`।
- **`.job` file में run-as account नहीं होता।** Account को service संग्रहीत करती है, file नहीं, इसलिए `User`
  खाली रहता है। `Author` task बनाने वाले program का लिखा free text है (अक्सर वह user जिसने task बनाया)। उसी
  नाम के task XML में account होता है।
- **एक ही task दो बार दिख सकता है।** 1.0 interface से register किए गए task की एक `.job` file भी होती है और
  task XML भी। दोनों records का `TaskName` (`\At1`) एक ही होता है; `Format` उन्हें
  अलग करता है। XML में account और registration details होते हैं, `.job` file में last run। Task XML के
  बिना `.job` file, या इसका उल्टा, इस बात का संकेत हो सकता है कि एक को हटाया गया या बाहर से copy करके रखा
  गया।
- **Signature जाँचा नहीं जाता।** Windows किसी `.job` file को उसके owner के SID, UUID और program के hash से sign
  कर सकता है। Signature `JobDetails.Signature` में रखा जाता है, लेकिन computer की key के बिना उसे जाँचा नहीं जा
  सकता।
- **Undefined flag bits सामान्य हैं।** Windows की लिखी files ऐसे task flag bits set कर सकती हैं जिनका
  specification में कोई नाम नहीं है; plaso की Windows 7 test file `0x20800000` set करती है। ये
  `Settings.UndefinedFlags` में रखे जाते हैं और अपने-आप में छेड़छाड़ का संकेत नहीं हैं।
- **Offsets और lengths जाँचे जाते हैं।** हर offset, string length और trigger count को file से मिलाकर जाँचा जाता
  है। क्षतिग्रस्त file में जो पढ़ा जा सका, वह रहता है: file के अंत से आगे जाने वाली string का पढ़ने योग्य हिस्सा
  रहता है, उनसे पहले का data न पढ़ा जा सके तो triggers उनके offset से ढूँढे जाते हैं, और ज़्यादा से ज़्यादा 256
  triggers decode किए जाते हैं। अज्ञात product या file versions, trigger types और priorities `Problems` में बताए
  जाते हैं और file फिर भी पढ़ी जाती है।

## Juntei से parse करें { #parse-with-juntei }

```text
Usage: juntei parse-file scheduled-tasks <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Windows\System32\Tasks folders and Windows\Tasks\*.job files (or read a copied Tasks folder)
  -f, --file <FILE>      Parse one task file, .job file or exported task XML

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file scheduled-tasks -d evidence/ -o scheduled-tasks.csv
juntei parse-file scheduled-tasks -d evidence/ -t jsonl | jq 'select(.Hidden == true)'
juntei parse-file scheduled-tasks -f exported-task.xml -t json
juntei parse-file scheduled-tasks -f At1.job -t json
```

CSV डिफ़ॉल्ट फ़ाइल format है। `-t csv`, `-t json` या `-t jsonl` के साथ `-o` न देने पर records stdout पर लिखे
जाते हैं। दोनों में से कोई विकल्प न देने पर केवल सारांश दिखता है: tasks (साथ में कितने disabled और hidden
हैं), formats (`.job` files होने पर, साथ में यह कि कितनों में last run time है), type के अनुसार actions और
triggers, वे accounts जिनसे tasks चलते हैं, वे tasks जिनका URI उनका path नहीं है, और `\Microsoft\` के बाहर का
हर task क्या चलाता है (`.job` file के last run के साथ)। मौजूदा output को overwrite करने के लिए `-C` जोड़ें।
Output कभी भी किसी input फ़ाइल के ऊपर नहीं लिखा जाता, `-C` के साथ भी नहीं।

Juntei **हर action के लिए एक record** लिखता है, task-दर-task, path के क्रम में। तीन actions वाला task तीन
records देता है, और बिना actions वाला task भी एक record देता है। हर record में पूरा task होता है, इसलिए किसी
command, account या setting पर लगाया गया filter बिना join के task ढूँढ लेता है, और rows TaskCache की rows से
मेल खाती हैं। Triggers `Triggers` में वाक्यों के रूप में होते हैं, जैसे
`Every 2 weeks on Monday and Friday from 2024-03-04T22:30:00-05:00` या
`At logon of any user, delay 30 seconds`, और पूरे विवरण के साथ `TriggerDetails` में। `.job` file में एक ही
program होता है, इसलिए वह एक record देती है: उसका application name `Command` है, उसके parameters `Args` और
उसका comment `Description`, और उसके triggers उन्हीं शब्दों में लिखे जाते हैं जिनमें task XML के triggers
(`Every 3 days from 2024-03-05T09:00:00 (local time)`)।

पढ़ने की सीमाएँ तय हैं: 8 MiB से बड़ी files नहीं पढ़ी जातीं, और एक file को 65,536 elements तक, 128 levels की
गहराई तक, triggers, actions और principals में से हर एक के 256 तक, और 16,384 characters तक के 256 unknown
elements तक पढ़ा जाता है। Document type declaration का उपयोग नहीं किया जाता और entities कभी expand नहीं की
जातीं। `.job` file को 256 triggers तक और उनके बाद के 4,096 bytes data तक पढ़ा जाता है।

## आउटपुट fields { #output-fields }

| Field | व्याख्या |
|---|---|
| `RegistrationDate` | `RegistrationInfo/Date` जैसी लिखी है। Task में यह न हो तो खाली। यह file system का समय नहीं है, और इस बात का प्रमाण भी नहीं कि task कब बनाया गया। |
| `RegistrationTimeZone` | Date का आधार: `Local` (कोई offset नहीं; computer का local time), `UTC` या offset (`+09:00`)। Value date न हो तो खाली। |
| `LastRunTime` | `.job` file का सबसे हाल का run, जैसा लिखा है (`2024-03-05T09:14:22.123`), computer के local time में। Task न चला हो, task XML के लिए, और value date और time न हो तो खाली (raw values `JobDetails.LastRunSystemTime` में होती हैं)। |
| `LastRunTimeZone` | Last run time होने पर `Local`। |
| `TaskName` | `Tasks` folder के नीचे task का path (`\Microsoft\Windows\Defrag\ScheduledDefrag`), या `.job` file का नाम बिना `.job` के (`\At1`)। `Tasks` folder के बाहर, task XML का URI (URI न हो तो file का नाम)। |
| `Enabled`, `Hidden` | Task का `Settings/Enabled` और `Settings/Hidden`, file में न लिखा हो तो schema के defaults (enabled, hidden नहीं) के साथ; `.job` file के लिए, उसके `TASK_FLAG_DISABLED` और `TASK_FLAG_HIDDEN` flags। Value true या false न हो तो खाली। |
| `ActionIndex` | Task में action का स्थान, 0 से। बिना actions वाले task के लिए खाली। |
| `ActionCount` | Task में कितने actions हैं। |
| `ActionType` | `Exec`, `ComHandler`, `SendEmail` या `ShowMessage` (कोई दूसरा नाम केवल क्षतिग्रस्त या गढ़ी गई file में आता है, और `Problems` उसकी सूचना देता है)। |
| `Command`, `Args`, `WorkingDirectory` | Program action का command, arguments और working directory (`.job` file का application name, parameters और working directory), जैसे लिखे हैं: environment variables expand नहीं किए जाते। |
| `COM-ClassID` | COM handler की class ID। |
| `ActionData` | COM handler का data (जब उसमें elements हों, तो उसका XML जैसा लिखा है), e-mail का `From -> To: Subject` या message का `Title: Body`। |
| `User` | वह account जिससे actions चलते हैं, well-known SIDs के नामों के साथ। `.job` file के लिए खाली, क्योंकि वह इसे दर्ज नहीं करती। |
| `UserSource` | `Principal UserId` या `Principal GroupId`। |
| `LogonType`, `RunLevel` | Principal का logon type (`InteractiveToken`, `Password`, `S4U`, …) और run level (`LeastPrivilege` या `HighestAvailable`)। |
| `Triggers` | हर trigger शब्दों में, file के क्रम में। Offset के बिना boundaries पर `(local time)` लिखा होता है, और `.job` file की सभी dates पर भी। |
| `ExitCode` | `.job` file में आखिरी run का exit code, hexadecimal में, और `SCHED_*` value होने पर उसके नाम के साथ। |
| `Status` | `.job` file का status: `SCHED_S_TASK_READY (0x00041300)`, `SCHED_S_TASK_RUNNING`, `SCHED_S_TASK_HAS_NOT_RUN`, `SCHED_S_TASK_DISABLED`, `SCHED_S_TASK_TERMINATED` या कोई दूसरी value। |
| `Author`, `Description`, `URI` | Registration details जैसी लिखी हैं (`.job` file का author और comment; उसमें URI नहीं होता)। |
| `PathMatchesURI` | क्या URI task का path है (शुरुआती backslash और बड़े-छोटे अक्षरों को अनदेखा करते हुए)। `Tasks` folder के बाहर `-f` के साथ, या URI न होने पर, खाली। |
| `TaskSource`, `TaskVersion`, `Documentation` | `RegistrationInfo/Source`, `Version` और `Documentation`। |
| `SecurityDescriptor` | `RegistrationInfo/SecurityDescriptor`, जैसी लिखी है वैसी एक SDDL string। |
| `Context` | वह principal ID जिसका नाम actions का `Context` देता है। |
| `UserID`, `GroupID` | उस principal के `UserId` और `GroupId`, जैसे लिखे हैं। |
| `Settings` | हर setting जैसी लिखी है (`"true"`, `"PT72H"`), और nested settings (`IdleSettings`, `NetworkSettings`, `RestartOnFailure`, `MaintenanceSettings`) objects के रूप में। `.job` file के लिए: `ErrorRetryCount`, `ErrorRetryIntervalMinutes`, `IdleDeadlineMinutes`, `IdleWaitMinutes`, `Priority` (priority class), `MaximumRunTimeMilliseconds`, और `FlagNames` व `UndefinedFlags` के साथ `Flags`। |
| `TriggerDetails` | हर trigger के लिए एक object: `Type`, `ID` और हर value जैसी लिखी है, `StartBoundaryTimeZone` और `EndBoundaryTimeZone`, schedules, repetition, और event trigger का `Subscription` और `ValueQueries`। `UserID` के साथ उसका `User` नाम भी आता है। `.job` file के लिए: `Type` (`ONCE`, `DAILY`, `WEEKLY`, `MONTHLYDATE`, `MONTHLYDOW`, `EVENT_ON_IDLE`, `EVENT_AT_SYSTEMSTART`, `EVENT_AT_LOGON`), `BeginDate`, `StartTime`, `EndDate`, `DurationMinutes`, `IntervalMinutes`, `FlagNames` के साथ `Flags`, type के अनुसार `DaysInterval`, `WeeksInterval`, `DaysOfWeek`, `DaysOfMonth`, `WhichWeek` और `Months`, raw `TriggerSpecific` values और `TriggerSize`। |
| `PrincipalDetails` | हर principal के लिए एक object, हर value और `User` या `Group` नाम के साथ। |
| `ActionDetails` | Record के action की हर value (e-mail के `HeaderFields` और `Attachments` सहित)। |
| `TaskData` | Task का अपना `Data` element, या `.job` file का user data hexadecimal में। |
| `JobDetails` | `.job` file का बाकी हिस्सा: `ProductVersion` और `ProductName` (file लिखने वाला Windows version), `FileVersion`, `UUID`, `ApplicationNameOffset`, `TriggerOffset`, `LastRunSystemTime` (raw fields), `RunningInstanceCount`, `UserDataSize`, `StartError` और `TaskFlags` के साथ `ReservedDataSize`, `TriggerCount`, `Signature` और triggers के बाद का data। Task XML के लिए खाली। |
| `UnknownXML` | वे elements और attributes जो schema में नहीं हैं, या किसी दूसरे namespace में हैं, जैसे लिखे हैं, इस जानकारी के साथ कि वे कहाँ हैं (`Task/Settings: <Shiny>true</Shiny>`)। |
| `Format`, `FormatVersion` | `XML` और `<Task>` का `version` attribute (वह schema version जिसके लिए task सहेजा गया था), या `JOB` और `.job` file का format version (`1`)। |
| `SourceFile` | Task file, input directory के सापेक्ष (`-f` के साथ उसका नाम)। |
| `Problems` | XML errors और पढ़ना कहाँ रुका, ऐसी values जो dates या Booleans नहीं हैं, लापता commands या class IDs, ऐसा `Context` जो किसी principal का नाम नहीं देता, एक से ज़्यादा principal, और ऐसा text जो valid UTF-16 या UTF-8 नहीं है। `.job` file के लिए: ऐसे offsets, lengths और counts जो file में फ़िट नहीं होते, अज्ञात versions, priorities और trigger types, अमान्य dates और times, और triggers के बाद का ऐसा data जो signature नहीं है। इसे suppress न करें। |

CSV में text की सूचियाँ `; ` से जोड़ी जाती हैं और details compact JSON होती हैं। JSON और JSONL वही fields
रखते हैं: `Enabled`, `Hidden` और `PathMatchesURI` Booleans हैं, `ActionIndex` और `ActionCount` संख्याएँ हैं,
`Triggers`, `UnknownXML` और `Problems` सूचियाँ हैं, details (`JobDetails` सहित) objects और सूचियाँ हैं, और
खाली values `null` होती हैं।

## Timeline व्यवहार { #timeline-behavior }

`auto-parse` records को `Persistence/ScheduledTasks.csv` (या `.json`/`.jsonl`) के रूप में सहेजता है और उन्हें
संयुक्त `-j` timeline में जोड़ता है। `super-timeline` हर action के लिए उसके task की `RegistrationDate` पर एक
event बनाता है, `Scheduled task registration date (as written in the task)`, जिसमें task का नाम path के रूप
में, account user के रूप में और command या class ID details में होता है। Offset के बिना date local time होती
है और उसके लिए `--assume-offset` चाहिए। `.job` file का task उसके `LastRunTime` पर एक event बनता है,
`Scheduled task last recorded run (.job file)`, जिसमें command, exit code और status details में होते हैं: यह
Task Scheduler service द्वारा दर्ज किया गया एक execution है, और केवल सबसे हाल का। यह हमेशा local time होता है,
इसलिए इसके लिए `--assume-offset` चाहिए। जिस task में इन दोनों में से कोई समय नहीं है, वह केवल parse किए गए
output में रहता है। Trigger boundaries और dates कभी events नहीं बनतीं: वे schedules हैं, घटी हुई घटनाएँ नहीं।

## जाँच की रणनीति { #investigation-strategy }

1. सारांश में दी गई उन commands की सूची पढ़ें जिन्हें `\Microsoft\` के बाहर के tasks चलाते हैं, फिर
   `\Microsoft\` के अंदर ऐसे tasks खोजें जिनका command कोई Windows program नहीं है।
2. Hidden tasks, `LogonType` `Password` या `S4U`, `RunLevel` `HighestAvailable`, और ऐसे commands के लिए
   filter करें जो user-writable folders (`AppData`, `ProgramData`, `Users\Public`, `Temp`) में हैं या script
   hosts चलाते हैं (`powershell -enc`, `cmd /c`, `mshta`, `rundll32`, `regsvr32`, `wscript`)।
3. छोटे repetition intervals और logon, startup और event triggers जाँचें, जो किसी program को लगातार चलाए
   रखते हैं।
4. `TaskName` और `ActionIndex` के आधार पर `parse-registry taskcache` से तुलना करें, और उसका last run time और
   result जाँचें।
5. Task के नाम को Security events 4698 से 4702 और Task Scheduler events 106 (registered), 140 (updated), 141
   (deleted) और 200 और 201 (action started और completed) से, और command के लिए Prefetch और process creation
   events से correlate करें।
6. `.job` file पुराने interface से register किया गया task दिखाती है (एक `at` job या कोई पुराना installer);
   उसकी तुलना उसी `TaskName` वाले task XML से करें।

## परीक्षित संस्करण { #tested-versions }

DFIR Artifact Museum से Windows 10 और Windows Server 2022 की task files (सभी 204, जिनमें से 15 Juntei के tests
में हैं) और synthetic files, जो हर trigger और action type, हर setting, दोनों byte orders में UTF-16, UTF-8,
padding, unknown elements और क्षतिग्रस्त files को cover करती हैं। Python के ElementTree से की गई एक स्वतंत्र
reading सभी 204 सार्वजनिक files में वही values पाती है।

`.job` files: plaso के test data में मौजूद Windows 7 की file (`wintask.job`) और specification से लिखी गई
synthetic files, Windows Vista, 7, 8, 8.1 और 10 के product versions के साथ, जो हर field, हर trigger
type, status codes, job signature और क्षतिग्रस्त files को cover करती हैं। Python के `struct` module से की गई एक
स्वतंत्र reading इन सभी में वही values पाती है, और `wintask.job` वे values देती है जिनकी plaso के tests अपेक्षा
करते हैं। Compatible license वाली कोई दूसरी सार्वजनिक `.job` files नहीं मिलीं, इसलिए Windows Vista, 8, 8.1
और 10 की लिखी files का परीक्षण नहीं हुआ है।

## अधिक जानकारी { #further-details }

- [टास्क शेड्यूलर कैश](taskcache.md): हर task का registry वाला हिस्सा, last run times के साथ
- [Persistence Hunter](../commands/persistence-hunter.md): task actions को दूसरे persistence के साथ score करता
  है
- [Microsoft: Task Scheduler schema](https://learn.microsoft.com/en-us/windows/win32/taskschd/task-scheduler-schema)
- [Microsoft: MS-TSCH section 2.4, .JOB File Format](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18)
- [Microsoft: Task Scheduler error and success constants](https://learn.microsoft.com/en-us/windows/win32/taskschd/task-scheduler-error-and-success-constants)
- [plaso: Windows Task Scheduler job file parser](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/winjob.py)
- [Microsoft: schtasks](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/schtasks)
- [MITRE ATT&CK T1053.005 Scheduled Task](https://attack.mitre.org/techniques/T1053/005/)
- [DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum)
