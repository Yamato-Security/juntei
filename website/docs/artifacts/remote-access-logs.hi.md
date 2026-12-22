# रिमोट एक्सेस टूल लॉग { #remote-access-tool-logs }

## लॉग क्या दर्ज करते हैं { #what-the-logs-record }

Remote access tools जिस computer पर चलते हैं, उसी पर अपने logs लिखते हैं। Attackers इन tools को
interactive access और file transfers के लिए install करते हैं, क्योंकि ये signed होते हैं और अक्सर allowed
होते हैं। इनके logs दूसरे पक्ष का ID, नाम और address, connection को कैसे approve किया गया, वह कब शुरू हुआ और
कब समाप्त हुआ, कौन-सी files भेजी गईं और कौन-से commands चलाए गए, यह सब दर्ज करते हैं। `parse-file remote-access`
ये पढ़ता है:

- **AnyDesk:**
  - `connection_trace.txt`: हर connection request के लिए एक line, उसकी direction, वह कैसे समाप्त हुआ
    (`User` उस request के लिए जिसे local उपयोगकर्ता ने स्वीकार किया, `Passwd` password के लिए, `Token` सहेजे गए
    login के लिए, और `REJECTED`) और दूसरे पक्ष के AnyDesk ID के साथ;
  - `file_transfer_trace.txt`: हर file transfer की शुरुआत और समाप्ति, file के नाम के साथ;
  - trace logs (`ad.trace`, `ad_svc.trace` और custom builds के logs): session requests, दूसरे पक्ष का ID,
    address, operating system और version, authentication के परिणाम, हर session का अंत, वे folders जिनसे
    files भेजी गईं, और वे command lines जिनके साथ AnyDesk शुरू किया गया।
- **TeamViewer:**
  - `Connections_incoming.txt`: हर समाप्त हुआ incoming connection, दूसरे पक्ष के ID और नाम, शुरुआत और अंत,
    local उपयोगकर्ता और connection type के साथ;
  - `Connections.txt`: हर outgoing connection, नाम को छोड़कर उन्हीं fields के साथ;
  - `TeamViewer<version>_Logfile.log`: incoming और outgoing session requests, हर session के participants,
    दूसरे पक्ष का address, file transfers और हर session का अंत।
- **Splashtop Streamer:**
  - `SPLog.txt`: connect होने वाले clients उनके नामों और addresses के साथ, sessions, file transfers और
    disconnections;
  - `FTCLog.txt`: हर file transfer के लिए एक line, file, उसके आकार, direction, परिणाम और दूसरे पक्ष के नाम
    और address के साथ।
- **RustDesk:** उसके `log` folder के logs: हर connection किस address से आया, उसे कैसे authenticate किया गया
  और वह क्यों बंद हुआ।
- **Atera:** हर agent package का `log.txt`। Console का terminal (`AgentPackageRunCommandInteractive`) technician
  द्वारा चलाया गया हर command, वह जिस folder में चला, और उसका output लिखता है।
- **ScreenConnect:** client का `user.config`: वे relay hosts जिनसे client connect हुआ, हर host जिस address पर
  resolve हुआ उसके साथ (`HostToAddressMap`), और वह folder जिससे files आख़िरी बार भेजी गईं
  (`SendFilesDirectory`)। इसमें कोई समय नहीं होता।

<span class="evidence-strength">सर्वोत्तम निष्कर्ष:</span> tool ने दर्ज समय पर सूचीबद्ध ID या address के साथ
एक connection दर्ज किया, और साथ ही वे transfers भी जो उसने log किए। Connection record यह नहीं दिखाता कि दूसरे
पक्ष पर कौन बैठा था या उसने session के दौरान क्या किया। Logons, process creation और file system साक्ष्य से
पुष्टि करें।

## स्थान और संग्रह { #location-and-collection }

```text
C:\ProgramData\AnyDesk\connection_trace.txt
C:\ProgramData\AnyDesk\file_transfer_trace.txt
C:\ProgramData\AnyDesk\ad_svc.trace
C:\Users\<user>\AppData\Roaming\AnyDesk\ad.trace
C:\Users\<user>\AppData\Roaming\AnyDesk\connection_trace.txt
C:\Program Files\TeamViewer\Connections_incoming.txt
C:\Program Files\TeamViewer\TeamViewer15_Logfile.log
C:\Users\<user>\AppData\Roaming\TeamViewer\Connections.txt
C:\Program Files (x86)\Splashtop\Splashtop Remote\Server\log\SPLog.txt
C:\Program Files (x86)\Splashtop\Splashtop Remote\Server\log\FTCLog.txt
C:\Windows\ServiceProfiles\LocalService\AppData\Roaming\RustDesk\log\server\
C:\Users\<user>\AppData\Roaming\RustDesk\log\
C:\Program Files\ATERA Networks\AteraAgent\Packages\AgentPackageRunCommandInteractive\log.txt
C:\ProgramData\ScreenConnect Client (<id>)\user.config
C:\Windows\SysWOW64\config\systemprofile\AppData\Local\ScreenConnect Client (<id>)\user.config
```

Install किया गया AnyDesk अपनी service files `ProgramData` में लिखता है; portable copy उपयोगकर्ता के `AppData`
में लिखती है। Custom AnyDesk builds `ad_<name>` subfolders का उपयोग करते हैं। TeamViewer
`TeamViewer<version>_Logfile.log` को program के बगल में लिखता है, और जब वह install किए बिना चलता है तो
उपयोगकर्ता के `AppData` में भी। Directory input और `auto-parse` इन logs को उनके नामों से खोजते हैं:
`Connections.txt` केवल `TeamViewer` folder में और RustDesk के logs केवल `RustDesk` folder में, क्योंकि अन्य
programs भी यही नाम उपयोग करते हैं। Atera का `log.txt` केवल `AgentPackage<name>` folder में और `user.config`
केवल `ScreenConnect Client` folder में पढ़ा जाता है। एक file के लिए `-f` का उपयोग करें; तब भी उसका नाम और
उसके folders ही तय करते हैं कि उसे कैसे पढ़ा जाएगा।

Tools अपने logs rotate करते हैं (`ad.trace.old`, `TeamViewer15_Logfile_OLD.log`) और केवल हाल के logs रखते
हैं। पूरे folders को rotated copies सहित एकत्र करें। Kumade डिफ़ॉल्ट रूप से AnyDesk, TeamViewer, Splashtop और
RustDesk logs एकत्र करता है। उसका वैकल्पिक `--remote-logs` group Atera के package logs जोड़ता है, और
`--remote-profiles` ScreenConnect का `user.config` जोड़ता है, जिसे वह user और system profiles से भी एकत्र करता है।

ScreenConnect का client अपने connections, commands और file transfers files में नहीं, बल्कि Application event
log में लिखता है; उन्हें Hayabusa से पढ़ें। Self-hosted ScreenConnect server अपने sessions
`App_Data\Session.db` में रखता है, जिसे यह command अभी नहीं पढ़ता।

## विश्लेषक के लिए सावधानियाँ { #analyst-cautions }

- **Tools और logs की clocks अलग-अलग होती हैं।** `TimeZone` बताता है कि हर `Time` कैसे बनाया गया:
  - `UTC`: tool UTC लिखता है। AnyDesk के trace logs ऐसा करते हैं, और Windows पर AnyDesk की दोनों lists भी।
    TeamViewer की दोनों connection lists भी UTC लिखती हैं।
  - `+09:00` जैसा offset: log उसे लिखता है। RustDesk उसे हर line पर लिखता है। TeamViewer अपने log की
    `Start:` lines में computer का offset लिखता है: हर line अपने से पहले वाली `Start:` line का offset लेती है,
    और उन सबसे ऊपर की lines पहली वाली का। किसी run के दौरान clock बदलने पर (daylight saving time) समय
    अगली `Start:` line तक एक घंटा खिसक जाते हैं।
  - `Local`: computer का local time, बिना किसी लिखे गए offset के (Splashtop का `FTCLog.txt`, Atera के logs,
    Linux और macOS पर AnyDesk की lists, बिना `Start:` line वाला TeamViewer log)। तब `Time` में भी कोई
    offset नहीं होता: `super-timeline` उसे केवल `--assume-offset` के साथ उपयोग करता है।
  - `Local (no year)`: Splashtop का `SPLog.txt` वर्ष के बिना महीना और दिन लिखता है, इसलिए `Time` खाली रहता
    है। `TimeWritten` समय को वैसा ही रखता है जैसा लिखा गया।

  Juntei कभी भी file के अपने समयों से समय नहीं लेता।
- **Atera तारीखें computer के regional format में लिखता है**, जैसे Japanese computer पर `2022/12/27` और French
  computer पर `01/09/2022`। Juntei दिन और महीने का क्रम पूरी file से पढ़ता है: 12 के बाद का कोई दिन क्रम स्पष्ट
  कर देता है। जब कोई भी तारीख इसे स्पष्ट नहीं करती, तो `Time` खाली रहता है और `Problems` कारण बताता है;
  `TimeWritten` को computer की regional settings के अनुसार पढ़ें।
- **AnyDesk की lists केवल मिनट तक सटीक होती हैं और असफल प्रयास छोड़ देती हैं।** Windows पर, स्वीकार न किए
  गए password प्रयासों की अपनी कोई line नहीं होती। प्रयासों (`AuthenticationFailed`) और हर session के शुरू और
  समाप्त होने के सटीक सेकंड के लिए trace logs पढ़ें।
- **Address किसका है?** AnyDesk की `Logged in from` line (`Detail` में `relay` के साथ `RemoteAddress`) वह
  address देती है जिससे दूसरा पक्ष AnyDesk के relay के ज़रिए connect हुआ। जब दोनों computers एक ही public
  address साझा करते हैं, तो यह दोनों ओर एक जैसा होता है। `External address` (`LocalAddress`) इस computer का
  अपना public address है। `[address] Incoming connection` direct connection पर दूसरे पक्ष का address है,
  जो अक्सर private होता है।
- **Direction उस पक्ष की दृष्टि से है जिसने log लिखा।** `file_transfer_trace.txt` में, इस computer को भेजी
  गई file `download` है, और इससे भेजी गई file `upload`। TeamViewer का `Send file` इस computer से भेजता है;
  `Write file` प्राप्त file को यहाँ लिखता है।
- **दूसरे पक्ष का ID कोई व्यक्ति नहीं है।** यह एक installation की पहचान करता है। Attacker tool को किसी भी
  computer पर install कर सकता है, और कुछ versions उपयोगकर्ता को alias set करने देते हैं।
- **TeamViewer के participants में यह computer भी शामिल होता है।** जिस `Participant` का ID वही है जिससे
  TeamViewer ने login किया, उसका ID `LocalID` में होता है, `RemoteID` में नहीं।
- **Splashtop के `127.0.0.1` से आए connections** उसकी अपनी processes हैं और events से बाहर रखे जाते हैं।
  `--all-lines` के साथ हर line फिर भी मौजूद रहती है।
- **हर message event नहीं है।** Juntei वे messages report करता है जो `EventType` में सूचीबद्ध हैं। Tools
  versions के बीच अपने messages बदलते रहते हैं: हर line रखने के लिए `--all-lines` जोड़ें, और `Message` में
  खोजें।

## Juntei से parse करें { #parse-with-juntei }

```text
Usage: juntei parse-file remote-access <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find AnyDesk, TeamViewer, Splashtop and RustDesk logs
  -f, --file <FILE>      Parse one log
  -a, --all-lines        Keep every log line, not only the events

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file remote-access -d evidence/ -o remote-access-logs.csv
juntei parse-file remote-access -d evidence/ -t jsonl \
  | jq 'select(.EventType == "Connection" or .EventType == "FileTransfer")'
juntei parse-file remote-access -f TeamViewer15_Logfile.log --all-lines -o teamviewer.csv
```

CSV डिफ़ॉल्ट फ़ाइल format है। `-t csv`, `-t json` या `-t jsonl` के साथ `-o` न देने पर records stdout पर
लिखे जाते हैं। दोनों में से कोई विकल्प न देने पर केवल सारांश दिखता है: गिने गए logs और events, और सबसे अधिक
बार दिखे remote IDs, remote addresses और files। मौजूदा output को overwrite करने के लिए `-C` जोड़ें। Output
कभी भी किसी input फ़ाइल के ऊपर नहीं लिखा जाता, `-C` के साथ भी नहीं।

Juntei हर event के लिए एक record लिखता है, file और line के क्रम में। `--all-lines` के साथ बाकी हर line भी
एक record होती है, जिसका `EventType` `Line` होता है। जिस line का अपना कोई समय नहीं होता, जैसे वह block जो
TeamViewer हर `Start:` line के बाद लिखता है, या कई lines में फैले message का शेष भाग, वह अपने से पहले वाली
line के `Message` में जोड़ दी जाती है।

क्षति run को नहीं रोकती। जिस file में उसके log के format की एक भी line नहीं है, जैसे खाली log, वह report
करके छोड़ दी जाती है। जिस line की तारीख मौजूद ही नहीं है, उसका record `Time` के बिना रहता है, और `Problems`
कारण बताता है। जो file valid UTF-8 या UTF-16 नहीं है, उसे invalid bytes बदलकर पढ़ा जाता है, और `Problems`
यह बताता है।

## आउटपुट fields { #output-fields }

| Field | व्याख्या |
|---|---|
| `Time` | Event का समय: UTC (RFC 3339, `Z` पर समाप्त) जब tool UTC या offset लिखता है, offset रहित local time जब वह दोनों में से कुछ नहीं लिखता, या खाली जब कोई पूरी तारीख नहीं होती (Splashtop का `SPLog.txt`), कोई समय ही नहीं होता (ScreenConnect का `user.config`) या दिन और महीने में अंतर करने का कोई तरीका नहीं होता (Atera)। Precision वही है जो लिखी गई। |
| `EndTime` | Connection का अंत, TeamViewer की connection lists के लिए (UTC)। |
| `TimeWritten` | तारीख और समय ठीक वैसे ही जैसे log उन्हें लिखता है। |
| `TimeZone` | `Time` कैसे बनाया गया: `UTC`, `+09:00` जैसा लिखा गया offset, `Local` या `Local (no year)`। ऑफ़सेट अमान्य होने पर `Time` खाली रहता है। `Problems` देखें। |
| `Tool` | `AnyDesk`, `TeamViewer`, `Splashtop`, `RustDesk`, `Atera` या `ScreenConnect`। |
| `EventType` | `Connection`, `ConnectionRequest`, `ConnectionAccepted`, `SessionRequest`, `SessionStart`, `SessionEnd`, `Participant`, `ParticipantRemoved`, `RemoteID`, `RemoteAddress`, `RemoteInfo`, `LocalID`, `LocalAddress`, `Authentication`, `AuthenticationFailed`, `FileTransfer`, `CommandLine`, `Command`, `CommandOutput`, `WorkingDirectory`, `Setting`, या `--all-lines` के साथ `Line`। |
| `Direction` | `Incoming` या `Outgoing`, log लिखने वाले पक्ष की दृष्टि से, जब log यह बताता है। |
| `RemoteID` | दूसरे छोर की AnyDesk या TeamViewer ID। AnyDesk के `RemoteAddress` के लिए Juntei उसी प्रोसेस और थ्रेड में ठीक पहले दर्ज ID को केवल एक बार इस्तेमाल करता है। फ़ाइबर दर्ज हो तो उसका भी मेल खाना ज़रूरी है। |
| `RemoteName` | दूसरे पक्ष का नाम, जैसा उसने स्वयं दिया: computer का नाम, TeamViewer account का नाम या Splashtop display name। ScreenConnect के लिए, relay host। |
| `RemoteAddress` | दूसरे पक्ष का address और port, जैसा लिखा गया। |
| `LocalID` | इस computer का AnyDesk या TeamViewer ID, उसी log की पहले की lines से। |
| `LocalAddress` | इस computer का public address, जैसा AnyDesk ने उसे देखा (`External address`)। |
| `LocalUser` | वह Windows उपयोगकर्ता जिसे TeamViewer ने किसी connection के लिए दर्ज किया। |
| `ProfileUser` | वह profile जिसमें log है: `AppData` के ऊपर वाला folder, जैसे RustDesk की service के लिए `LocalService`। Profile के बाहर के logs के लिए खाली। |
| `Authentication` | Connection को कैसे approve किया गया, जैसा लिखा गया: AnyDesk का `User`, `Passwd`, `Token` या `REJECTED`, `Authenticated by local user`, `Passphrase not accepted`, Splashtop का `ok`। |
| `ConnectionType` | TeamViewer का connection type, जैसे `RemoteControl` या `FileTransfer`। |
| `ConnectionID` | TeamViewer का connection GUID, Splashtop का session ID, या RustDesk का connection number (`#7`)। |
| `File` | Transfer की file या folder, Atera का working folder, या ScreenConnect का `SendFilesDirectory`, जैसा लिखा गया। |
| `FileAction` | उसके साथ क्या हुआ, जैसे `download start`, `upload finish`, `prepare`, `send`, `write` या `upload completed`। |
| `Detail` | Event का बाकी हिस्सा: relay, fingerprint, operating system या version, session बंद होने का कारण, transfer method और आकार, command line, Atera का command या उसका output, ScreenConnect की कोई setting। |
| `Message` | मूल प्रविष्टि और उससे जुड़ी अगली पंक्तियाँ। ScreenConnect में कई रिले होने पर `Setting` में सेटिंग की पूरी XML प्रविष्टि रहती है और हर `RemoteAddress` में संबंधित होस्ट और पते की मैपिंग रहती है। |
| `Log` | Tool के logs में से कौन-सा: `connection_trace`, `file_transfer_trace`, `trace`, `Connections_incoming`, `Connections`, `Logfile`, `SPLog`, `FTCLog`, `log`, `package log` या `user.config`। |
| `SourceFile` | पढ़ी गई file, input directory के सापेक्ष, या `-f` के साथ उसका नाम। |
| `Line` | File में line की संख्या; `user.config` के लिए, वह line जिससे setting शुरू होती है। |
| `Problems` | ऐसी तारीख जो मौजूद नहीं है, invalid text, या non-Unicode path। इसे suppress न करें। |

JSON और JSONL वही fields रखते हैं: `Line` एक संख्या है, `Problems` एक सूची, और खाली values `null` होती हैं।

## Timeline व्यवहार { #timeline-behavior }

`auto-parse` records को `LateralMovement/RemoteAccessLogs.csv` (या `.json`/`.jsonl`) के रूप में सहेजता है और
उन्हें संयुक्त `-j` timeline में जोड़ता है। `-Z` के साथ, UTC समय उस offset में दिखाए जाते हैं; `TimeWritten`
और local समय जैसे हैं वैसे ही छोड़ दिए जाते हैं। `super-timeline` हर record के `Time` से एक event बनाता है,
जिसे tool और event के नाम से label किया जाता है, जैसे `AnyDesk session request`, और किसी connection के
`EndTime` से दूसरा event। Offset रहित local time केवल `--assume-offset` के साथ event बनता है, और पूरी तारीख
के बिना वाला record बिना समय वाले record के रूप में गिना जाता है।

## जाँच की रणनीति { #investigation-strategy }

1. `Connection` records सूचीबद्ध करें: दूसरे पक्ष के IDs, हर request कैसे approve हुआ (`Authentication`) और
   कब। `Passwd` या `Token` connection के लिए keyboard पर किसी के मौजूद होने की ज़रूरत नहीं थी।
2. उन IDs को trace logs और TeamViewer के log में खोजें: वे किन addresses से connect हुए (`RemoteAddress`),
   और session की सटीक शुरुआत और अंत।
3. भीतर लाए गए tools या बाहर ले जाए गए data के लिए `FileTransfer` records सूचीबद्ध करें, और file names को
   `$MFT`, USN Journal और Defender में pivot करें।
4. `CommandLine` records में `--install`, `--set-password` या `--start-with-win` जाँचें: ये unattended
   installation के संकेत हैं। क्या चलाया गया और उसने क्या लौटाया, यह जानने के लिए Atera के `Command` और
   `CommandOutput` records पढ़ें।
5. ScreenConnect के relay hosts और addresses को indicators के रूप में लें: दूसरे computers पर वही instance उसी
   operator की ओर इशारा करता है।
6. Tool के पहले run के लिए service creation और logon events, Prefetch और Amcache से, और addresses के लिए
   firewall या proxy logs से पुष्टि करें।

## परीक्षित संस्करण { #tested-versions }

परीक्षण ऐसी सार्वजनिक फ़ाइलों का उपयोग करते हैं जिनके परिणाम अन्य tools स्वतंत्र रूप से पढ़ते हैं:

- Windows 11 पर AnyDesk 9.8.3 और Ubuntu पर AnyDesk 8.1.0, DLEAPP के lab data से, जिन्हें DLEAPP के अपेक्षित
  परिणामों से जाँचा गया।
- Windows 10 पर TeamViewer 15.50.5, plaso की test files से, जिसे plaso के TeamViewer parsers से जाँचा गया।
  UTC में log का session ठीक incoming connection की शुरुआत और अंत पर है।
- DFIRArtifactMuseum से AnyDesk 7.0 और Splashtop 3.52 logs के अंश, Synacktiv के lab से।
- RustDesk के format में tests के लिए लिखा गया एक RustDesk log।
- Atera के command logs, जो tests के लिए Synacktiv (एक French computer) और JPCERT/CC तथा Trend Micro (एक Japanese
  computer) द्वारा प्रकाशित lines से लिखे गए, और जिन्हें दिन-पहले और वर्ष-पहले क्रम में पढ़ा गया।
- Tests के लिए लिखा गया एक ScreenConnect `user.config`; तुलना के लिए कोई सार्वजनिक file नहीं मिली।
- खाली files, अन्य सामग्री वाली files, ऐसा text जो valid UTF-8 या UTF-16 नहीं है, और ऐसी तारीखें जो मौजूद
  नहीं हैं।

Splashtop के नए log layout और TeamViewer 10 को सार्वजनिक write-ups की lines से जाँचा गया। ScreenConnect का
server database (`Session.db`) अभी पढ़ा नहीं जाता: कोई सार्वजनिक sample यह नहीं दिखाता कि वह अपने समय कैसे
संग्रहीत करता है।

## अधिक जानकारी { #further-details }

- [रिमोट एक्सेस (उपयोगकर्ता पक्ष)](remote-access.md): वे connections जो किसी उपयोगकर्ता ने इस computer से किए
- [Synacktiv: Legitimate RATs: a comprehensive forensic analysis of the usual suspects](https://www.synacktiv.com/en/publications/legitimate-rats-a-comprehensive-forensic-analysis-of-the-usual-suspects)
- [AnyDesk: What are trace files?](https://support.anydesk.com/docs/what-are-trace-files)
- [TeamViewer: Find your log files](https://www.teamviewer.com/en/global/support/knowledge-base/teamviewer-classic/contact-support/find-your-log-files/)
- [DLEAPP AnyDesk artifacts](https://github.com/abrignoni/DLEAPP/blob/main/scripts/artifacts/anyDesk.py)
- [plaso TeamViewer parsers](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/teamviewer.py)
- [RustDesk](https://github.com/rustdesk/rustdesk)
- [JPCERT/CC और Trend Micro: Analysis on legit tools abused in human operated ransomware (JSAC 2023)](https://jsac.jpcert.or.jp/archive/2023/pdf/JSAC2023_1_1_yamashige-nakatani-tanaka_en.pdf)
