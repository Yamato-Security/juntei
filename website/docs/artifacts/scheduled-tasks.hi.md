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

<span class="evidence-strength">सर्वोत्तम निष्कर्ष:</span> इस definition वाला task computer पर register किया
गया था: जब ये triggers fire होते हैं, तो ये actions इस account से चलते हैं। File यह नहीं दिखाती कि task चला
या नहीं, या कब चला।

## स्थान और संग्रह { #location-and-collection }

```text
C:\Windows\System32\Tasks\<folder>\<task name>
```

पूरा `Tasks` tree, `SOFTWARE` hive (उसकी `TaskCache` key में हर task का registry वाला हिस्सा और उसके last
run times होते हैं) और `Microsoft-Windows-TaskScheduler/Operational` event log के साथ एकत्र करें। Directory
input और `auto-parse` हर `Windows\System32\Tasks` folder के नीचे की हर file पढ़ते हैं। जब `-d` वाले folder
का नाम ही `Tasks` हो (एक copy किया गया `Tasks` folder), तो उसकी हर file पढ़ी जाती है और task names उसी
folder से शुरू होते हैं। `-f` कहीं से भी एक task file या exported XML file पढ़ता है; `Tasks` folder के बाहर
task का नाम उसके URI से रखा जाता है।

Task Scheduler 1.0 की `.job` files, जो `C:\Windows\Tasks` में होती हैं, अभी नहीं पढ़ी जातीं।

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

## Juntei से parse करें { #parse-with-juntei }

```text
Usage: juntei parse-file scheduled-tasks <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Windows\System32\Tasks folders (or read a copied Tasks folder)
  -f, --file <FILE>      Parse one task file or exported task XML

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file scheduled-tasks -d evidence/ -o scheduled-tasks.csv
juntei parse-file scheduled-tasks -d evidence/ -t jsonl | jq 'select(.Hidden == true)'
juntei parse-file scheduled-tasks -f exported-task.xml -t json
```

CSV डिफ़ॉल्ट फ़ाइल format है। `-t csv`, `-t json` या `-t jsonl` के साथ `-o` न देने पर records stdout पर लिखे
जाते हैं। दोनों में से कोई विकल्प न देने पर केवल सारांश दिखता है: tasks (साथ में कितने disabled और hidden
हैं), type के अनुसार actions और triggers, वे accounts जिनसे tasks चलते हैं, वे tasks जिनका URI उनका path
नहीं है, और `\Microsoft\` के बाहर का हर task क्या चलाता है। मौजूदा output को overwrite करने के लिए `-C`
जोड़ें। Output कभी भी किसी input फ़ाइल के ऊपर नहीं लिखा जाता, `-C` के साथ भी नहीं।

Juntei **हर action के लिए एक record** लिखता है, task-दर-task, path के क्रम में। तीन actions वाला task तीन
records देता है, और बिना actions वाला task भी एक record देता है। हर record में पूरा task होता है, इसलिए किसी
command, account या setting पर लगाया गया filter बिना join के task ढूँढ लेता है, और rows TaskCache की rows से
मेल खाती हैं। Triggers `Triggers` में वाक्यों के रूप में होते हैं, जैसे
`Every 2 weeks on Monday and Friday from 2024-03-04T22:30:00-05:00` या
`At logon of any user, delay 30 seconds`, और पूरे विवरण के साथ `TriggerDetails` में।

पढ़ने की सीमाएँ तय हैं: 8 MiB से बड़ी files नहीं पढ़ी जातीं, और एक file को 65,536 elements तक, 128 levels की
गहराई तक, triggers, actions और principals में से हर एक के 256 तक, और 16,384 characters तक के 256 unknown
elements तक पढ़ा जाता है। Document type declaration का उपयोग नहीं किया जाता और entities कभी expand नहीं की
जातीं।

## आउटपुट fields { #output-fields }

| Field | व्याख्या |
|---|---|
| `RegistrationDate` | `RegistrationInfo/Date` जैसी लिखी है। Task में यह न हो तो खाली। यह file system का समय नहीं है, और इस बात का प्रमाण भी नहीं कि task कब बनाया गया। |
| `RegistrationTimeZone` | Date का आधार: `Local` (कोई offset नहीं; computer का local time), `UTC` या offset (`+09:00`)। Value date न हो तो खाली। |
| `TaskName` | `Tasks` folder के नीचे task का path (`\Microsoft\Windows\Defrag\ScheduledDefrag`)। `Tasks` folder के बाहर, उसका URI (URI न हो तो file का नाम)। |
| `Enabled`, `Hidden` | Task का `Settings/Enabled` और `Settings/Hidden`, file में न लिखा हो तो schema के defaults (enabled, hidden नहीं) के साथ। Value true या false न हो तो खाली। |
| `ActionIndex` | Task में action का स्थान, 0 से। बिना actions वाले task के लिए खाली। |
| `ActionCount` | Task में कितने actions हैं। |
| `ActionType` | `Exec`, `ComHandler`, `SendEmail` या `ShowMessage` (कोई दूसरा नाम केवल क्षतिग्रस्त या गढ़ी गई file में आता है, और `Problems` उसकी सूचना देता है)। |
| `Command`, `Args`, `WorkingDirectory` | Program action का command, arguments और working directory, जैसे लिखे हैं: environment variables expand नहीं किए जाते। |
| `COM-ClassID` | COM handler की class ID। |
| `ActionData` | COM handler का data (जब उसमें elements हों, तो उसका XML जैसा लिखा है), e-mail का `From -> To: Subject` या message का `Title: Body`। |
| `User` | वह account जिससे actions चलते हैं, well-known SIDs के नामों के साथ। |
| `UserSource` | `Principal UserId` या `Principal GroupId`। |
| `LogonType`, `RunLevel` | Principal का logon type (`InteractiveToken`, `Password`, `S4U`, …) और run level (`LeastPrivilege` या `HighestAvailable`)। |
| `Triggers` | हर trigger शब्दों में, file के क्रम में। Offset के बिना boundaries पर `(local time)` लिखा होता है। |
| `Author`, `Description`, `URI` | Registration details जैसी लिखी हैं। |
| `PathMatchesURI` | क्या URI task का path है (शुरुआती backslash और बड़े-छोटे अक्षरों को अनदेखा करते हुए)। `Tasks` folder के बाहर `-f` के साथ, या URI न होने पर, खाली। |
| `TaskSource`, `TaskVersion`, `Documentation` | `RegistrationInfo/Source`, `Version` और `Documentation`। |
| `SecurityDescriptor` | `RegistrationInfo/SecurityDescriptor`, जैसी लिखी है वैसी एक SDDL string। |
| `Context` | वह principal ID जिसका नाम actions का `Context` देता है। |
| `UserID`, `GroupID` | उस principal के `UserId` और `GroupId`, जैसे लिखे हैं। |
| `Settings` | हर setting जैसी लिखी है (`"true"`, `"PT72H"`), और nested settings (`IdleSettings`, `NetworkSettings`, `RestartOnFailure`, `MaintenanceSettings`) objects के रूप में। |
| `TriggerDetails` | हर trigger के लिए एक object: `Type`, `ID` और हर value जैसी लिखी है, `StartBoundaryTimeZone` और `EndBoundaryTimeZone`, schedules, repetition, और event trigger का `Subscription` और `ValueQueries`। `UserID` के साथ उसका `User` नाम भी आता है। |
| `PrincipalDetails` | हर principal के लिए एक object, हर value और `User` या `Group` नाम के साथ। |
| `ActionDetails` | Record के action की हर value (e-mail के `HeaderFields` और `Attachments` सहित)। |
| `TaskData` | Task का अपना `Data` element। |
| `UnknownXML` | वे elements और attributes जो schema में नहीं हैं, या किसी दूसरे namespace में हैं, जैसे लिखे हैं, इस जानकारी के साथ कि वे कहाँ हैं (`Task/Settings: <Shiny>true</Shiny>`)। |
| `Format`, `FormatVersion` | `XML` और `<Task>` का `version` attribute: वह schema version जिसके लिए task सहेजा गया था। |
| `SourceFile` | Task file, input directory के सापेक्ष (`-f` के साथ उसका नाम)। |
| `Problems` | XML errors और पढ़ना कहाँ रुका, ऐसी values जो dates या Booleans नहीं हैं, लापता commands या class IDs, ऐसा `Context` जो किसी principal का नाम नहीं देता, एक से ज़्यादा principal, और ऐसा text जो valid UTF-16 या UTF-8 नहीं है। इसे suppress न करें। |

CSV में text की सूचियाँ `; ` से जोड़ी जाती हैं और details compact JSON होती हैं। JSON और JSONL वही fields
रखते हैं: `Enabled`, `Hidden` और `PathMatchesURI` Booleans हैं, `ActionIndex` और `ActionCount` संख्याएँ हैं,
`Triggers`, `UnknownXML` और `Problems` सूचियाँ हैं, details objects और सूचियाँ हैं, और खाली values `null`
होती हैं।

## Timeline व्यवहार { #timeline-behavior }

`auto-parse` records को `Persistence/ScheduledTasks.csv` (या `.json`/`.jsonl`) के रूप में सहेजता है और उन्हें
संयुक्त `-j` timeline में जोड़ता है। `super-timeline` हर action के लिए उसके task की `RegistrationDate` पर एक
event बनाता है, `Scheduled task registration date (as written in the task)`, जिसमें task का नाम path के रूप
में, account user के रूप में और command या class ID details में होता है। Offset के बिना date local time होती
है और उसके लिए `--assume-offset` चाहिए। बिना registration date वाला task केवल parse किए गए output में रहता
है। Trigger boundaries कभी events नहीं बनतीं: वे schedules हैं, घटी हुई घटनाएँ नहीं।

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

## परीक्षित संस्करण { #tested-versions }

DFIR Artifact Museum से Windows 10 और Windows Server 2022 की task files (सभी 204, जिनमें से 15 Juntei के tests
में हैं) और synthetic files, जो हर trigger और action type, हर setting, दोनों byte orders में UTF-16, UTF-8,
padding, unknown elements और क्षतिग्रस्त files को cover करती हैं। Python के ElementTree से की गई एक स्वतंत्र
reading सभी 204 सार्वजनिक files में वही values पाती है।

## अधिक जानकारी { #further-details }

- [टास्क शेड्यूलर कैश](taskcache.md): हर task का registry वाला हिस्सा, last run times के साथ
- [Persistence Hunter](../commands/persistence-hunter.md): task actions को दूसरे persistence के साथ score करता
  है
- [Microsoft: Task Scheduler schema](https://learn.microsoft.com/en-us/windows/win32/taskschd/task-scheduler-schema)
- [Microsoft: schtasks](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/schtasks)
- [MITRE ATT&CK T1053.005 Scheduled Task](https://attack.mitre.org/techniques/T1053/005/)
- [DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum)
