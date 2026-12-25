# PowerShell ट्रांसक्रिप्ट { #powershell-transcripts }

## ट्रांसक्रिप्ट क्या दर्ज करते हैं { #what-the-transcripts-record }

जब कोई उपयोगकर्ता `Start-Transcript` चलाता है, तब PowerShell एक transcript लिखता है, और जब नीति द्वारा
transcription चालू हो (समूह नीति की setting **Turn on PowerShell Transcription**, या PowerShell 7 के लिए
`powershell.config.json`), तब हर session के लिए। Transcript एक text file है, जिसमें होते हैं:

- हर session का एक header: शुरू होने का समय, उपयोगकर्ता और run-as उपयोगकर्ता, session configuration,
  computer और उसका OS version, host application अपनी पूरी command line के साथ, process ID और PowerShell
  version table;
- हर command, prompt और उसके बाद command के text के रूप में, और उसका output वैसा ही जैसा console ने
  दिखाया, errors सहित;
- invocation headers के साथ (`Start-Transcript -IncludeInvocationHeader`, या नीति में **Include invocation
  headers**), हर command के शुरू होने का समय;
- transcript रोके जाने पर, समाप्ति के समय वाला एक footer।

<span class="evidence-strength">सर्वोत्तम निष्कर्ष:</span> header में दर्ज उपयोगकर्ता ने शुरू होने के समय से उस
computer पर एक PowerShell session चलाया, और दर्ज commands उसी session में चले और उन्होंने दर्ज output
दिखाया। Invocation headers के साथ, हर command अपने दर्ज समय पर शुरू हुआ।

## स्थान और संग्रह { #locations-and-collection }

```text
C:\Users\<user>\Documents\PowerShell_transcript.<computer>.<id>.<time>.txt
C:\Users\<user>\Documents\<yyyyMMdd>\PowerShell_transcript.<computer>.<id>.<time>.txt
<OutputDirectory>\<yyyyMMdd>\PowerShell_transcript.<computer>.<id>.<time>.txt
```

`-Path` के बिना `Start-Transcript` उपयोगकर्ता के Documents folder में लिखता है (Linux और macOS पर `$HOME`
में)। नीति द्वारा transcription, नीति की output directory के नीचे हर दिन के एक folder (`yyyyMMdd`) में लिखता
है। Output directory तय न होने पर यह उपयोगकर्ता के Documents folder में लिखता है, सीधे या हर दिन के folder
में। Output directory अक्सर एक network share होती है:
इसे `HKLM\SOFTWARE\Policies\Microsoft\Windows\PowerShell\Transcription` के नीचे `OutputDirectory` से पढ़ें
(PowerShell 7 के लिए `PowerShellCore`) और उसे भी एकत्र करें। Windows PowerShell 2.0 से 4.0 तक file का नाम
`PowerShell_transcript.<time>.txt` रखते थे।

Directory input और `auto-parse` किसी भी folder में `PowerShell_transcript.*.txt` नाम वाली files खोजते हैं,
बड़े-छोटे अक्षरों का भेद किए बिना। `-Path` से सहेजे गए transcript का कोई भी नाम हो सकता है: उसे `-f` से
parse करें, जो ऐसी किसी भी file को पढ़ता है जिसमें transcript header, footer या command start time हो।
Kumade `--command-output` के साथ transcripts एकत्र करता है।

## विश्लेषक के लिए सावधानियाँ { #analyst-cautions }

- **समय local हैं और उनमें कोई offset नहीं होता।** PowerShell computer का local time सेकंड तक लिखता है।
  UTC आर्टिफ़ैक्ट से तुलना करने से पहले computer का time zone पता करें (`SYSTEM` hive में
  `TimeZoneInformation`)।
- **Invocation headers के बिना commands का कोई समय नहीं होता।** केवल session के शुरू और अंत का समय होता
  है, और commands उसी क्रम में होते हैं जिसमें वे चले।
- **हर command लिखा नहीं जाता।** `-Command`, `-File` या `-EncodedCommand` से चलाई गई script अपना output
  लिखती है, लेकिन अपने commands नहीं। `-Command` के लिए script `HostApplication` में होती है, और
  `-EncodedCommand` के लिए वहीं base64 UTF-16LE text के रूप में। `Enter-PSSession` में टाइप किए गए commands
  remote prompt (`[SRV01]: PS C:\>`) के साथ लिखे जाते हैं; `Invoke-Command` ने दूसरे computer पर जो चलाया,
  वह नहीं लिखा जाता।
- **Session footer के बिना भी समाप्त हो सकता है।** Window बंद करने या process समाप्त करने पर कोई end time
  नहीं बचता, और आख़िरी command का output अधूरा हो सकता है।
- **Transcripts बदले या हटाए जा सकते हैं।** जब तक output directory सुरक्षित न हो, वे ऐसे folder में plain
  text होते हैं जिसमें उपयोगकर्ता लिख सकता है। Windows PowerShell 2.0 (`powershell.exe -Version 2`, जहाँ
  यह installed है) नीति को अनदेखा करता है। Transcript का न होना यह नहीं दिखाता कि PowerShell नहीं चला।
- **Juntei PowerShell का default prompt पहचानता है** (`PS <location>>`)। Command start time के बाद अगली
  line command होती है, prompt चाहे जो भी हो। Invocation headers के बिना, custom prompt वाले commands output
  में ही रह जाते हैं, और default prompt से शुरू होने वाला output (जैसे `Get-Help` output में कोई उदाहरण)
  command के रूप में पढ़ा जाता है।

## Juntei से parse करें { #parse-with-juntei }

```text
Usage: juntei parse-file powershell-transcript <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find PowerShell_transcript.*.txt
  -f, --file <FILE>      Parse one transcript, with any name

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file powershell-transcript -d evidence/ -o transcripts.csv
juntei parse-file powershell-transcript -d evidence/ -t jsonl | jq -r 'select(.EntryType == "Command") | .Command'
juntei parse-file powershell-transcript -f transcript-copy.txt -o transcript.csv
```

CSV डिफ़ॉल्ट फ़ाइल format है। `-t csv`, `-t json` या `-t jsonl` के साथ `-o` न देने पर records stdout पर
लिखे जाते हैं। दोनों में से कोई विकल्प न देने पर केवल सारांश दिखता है: गिनी गई files, sessions और records,
बिना अंत वाले sessions, और users, computers और host applications। मौजूदा output को overwrite करने के लिए
`-C` जोड़ें। Output कभी भी किसी input फ़ाइल के ऊपर नहीं लिखा जाता, `-C` के साथ भी नहीं।

Juntei हर session start, command, session end और session के बाहर के text के हर block के लिए एक record
लिखता है, file के क्रम में:

- **Headers उनकी स्थिति के आधार पर पढ़े जाते हैं।** Windows PowerShell 5.1 title और labels system की भाषा
  में लिखता है (German में `Startzeit` और `Befehlsstartzeit`), इसलिए values header में उनकी जगह से ली
  जाती हैं। Windows PowerShell 2.0 से 4.0 का छोटा header और `-UseMinimalHeader` भी पढ़े जाते हैं।
- **Command अपनी continuation lines के साथ रखा जाता है।** जब command का text अधूरा हो (खुला bracket,
  string, here-string या comment, या backtick या pipe पर समाप्त होने वाली line), तो अगली lines उसका हिस्सा
  होती हैं, जब तक वह पूरा न हो जाए। जो text कभी पूरा नहीं होता, उसकी केवल पहली line रखी जाती है। Command के
  बाद `>> ` से शुरू होने वाली lines, जिन्हें PowerShell output से पहले आगे के commands के लिए लिखता है, भी
  उसी का हिस्सा होती हैं।
- **पहले command से पहले का output session start का हिस्सा है**: वह line जो transcript file का नाम बताती
  है, या किसी script का पूरा output।
- **एक file में कई headers हो सकते हैं।** `-Append` से जोड़ने पर उसी file में sessions जुड़ते हैं, और
  कोई process अपना header फिर से लिख सकता है (tests में नीति द्वारा transcription के साथ PowerShell 7 ने
  ऐसा किया): हर header एक नया session number शुरू करता है।

क्षति run को नहीं रोकती। खाली file, या ऐसी file जिसमें कोई transcript header, footer या command start
time नहीं है, report करके छोड़ दी जाती है। 256 MiB से बड़ी file नहीं पढ़ी जाती।

## एन्कोडिंग { #encoding }

PowerShell UTF-8 लिखता है (Windows PowerShell byte order mark के साथ), या जिस file में वह जोड़ता है
उसकी encoding बनाए रखता है। Juntei byte order mark के साथ या उसके बिना UTF-8, byte order mark के साथ
UTF-16LE और UTF-16BE, और उसके बिना UTF-16LE पढ़ता है। Invalid bytes U+FFFD बन जाते हैं और `Problems`
यह बताता है। CRLF और LF line endings हटा दिए जाते हैं।

## आउटपुट fields { #output-fields }

| Field | व्याख्या |
|---|---|
| `Time` | लिखा गया समय: session का start time, command का start time (invocation headers के साथ) या end time, computer के local time में `YYYY-MM-DD HH:MM:SS` के रूप में। बिना start time वाले command और session के बाहर के text के लिए खाली। |
| `TimeZone` | `Time` होने पर `Local`। Transcript offset नहीं बताता। |
| `EntryType` | `TranscriptStart`, `Command`, `TranscriptEnd`, या किसी भी session के बाहर के text के लिए `Output`। शुरू होने का समय हो लेकिन कमांड का टेक्स्ट न हो तो `InvocationHeader` लिखा जाता है। |
| `Session` | File में session की संख्या, 1 से। Session के बाहर खाली। |
| `SessionStart` | Session का start time। |
| `Prompt` | Command से पहले का prompt, जैसा लिखा गया: `PS C:\Users\alice>`, `PS>`, `PS C:\>>` (nested prompt) या `[SRV01]: PS C:\>`। |
| `Location` | Prompt में दिखाया गया current folder। |
| `RemoteComputer` | Remote session का computer, prompt से। |
| `Command` | Command जैसा लिखा गया, अपनी continuation lines और `>> ` lines के साथ। |
| `Output` | उसके बाद आने वाला output, अगले command, header या footer तक, उसके पहले और बाद की खाली lines के बिना। `TranscriptStart` पर, पहले command से पहले का output। |
| `User` | Header में दर्ज उपयोगकर्ता (`Username`)। |
| `RunAsUser` | Header में दर्ज run-as उपयोगकर्ता। |
| `ConfigurationName` | Session configuration, जैसे कोई JEA endpoint। आम तौर पर खाली। |
| `Machine` | Computer का नाम। |
| `OperatingSystem` | Computer के नाम के बाद लिखा OS version, जैसे `Microsoft Windows NT 10.0.19045.0`। |
| `HostApplication` | Program और उसकी command line, जितनी lines में वह लिखी गई है उतनी lines में। |
| `ProcessID` | Session का process ID। |
| `PowerShellVersion` | Header में `PSVersion`। |
| `PowerShellEdition` | `Desktop` (Windows PowerShell) या `Core` (PowerShell 7)। |
| `Details` | `TranscriptStart` पर, title और अन्य version values (`BuildVersion`, `CLRVersion`, `GitCommitId`, `OS`, `Platform` और अन्य); `TranscriptEnd` पर, title। CSV में `; ` से अलग किए गए `Label: value` जोड़े, JSON में एक object। |
| `SourceFile` | पढ़ी गई file, input directory के सापेक्ष, या `-f` के साथ उसका नाम। |
| `FirstLine`, `LastLine` | File में record की पहली और आख़िरी line। |
| `Problems` | ऐसा समय जो कोई वास्तविक तारीख नहीं है, बीच में कटा header, file के पहले header से पहले का text, बिना command वाला command start time, invalid text या non-Unicode path। इसे suppress न करें। |

किसी session का हर record उसके header की values दोहराता है, `User` से `PowerShellEdition` तक। JSON और
JSONL वही fields रखते हैं: `Session`, `FirstLine` और `LastLine` संख्याएँ हैं, `Problems` एक सूची,
`Details` एक object, और खाली values `null` होती हैं।

## Timeline व्यवहार { #timeline-behavior }

`auto-parse` records को `ShellHistory/PowerShellTranscripts.csv` (या `.json`/`.jsonl`) के रूप में सहेजता है
और उन्हें संयुक्त `-j` timeline में जोड़ता है। `-Z` इन समयों को नहीं बदलता: इनमें बदलने के लिए कोई offset
नहीं है। `--assume-offset` के साथ `super-timeline` हर `Time` से एक event बनाता है:
`PowerShell transcript start`, `PowerShell command (transcript)` और `PowerShell transcript end`। बिना start
time वाले commands कोई event नहीं बनाते और उन्हें बिना समय वाले records के रूप में गिना जाता है।

सिर्फ़ इन्वोकेशन हेडर बचा हो तो `PowerShell invocation header (command missing)` उसका समय दर्ज करता है। इससे अकेले यह तय नहीं किया जा सकता कि कौन सी कमांड चली या वह सफल हुई या नहीं।

## जाँच की रणनीति { #investigation-strategy }

1. हर profile के Documents folder, नीति की output directory और उन folders से transcripts एकत्र करें जिनका
   नाम `$Transcript` या `-Path` में दिया गया था।
2. `-Command` से चलाई गई scripts के लिए `HostApplication` पढ़ें और `-EncodedCommand` को decode करें।
3. Commands में downloads, encoded commands, Defender और अन्य security settings में बदलाव, credential
   access और remote sessions खोजें, और output पढ़कर देखें कि क्या सफल हुआ और क्या विफल।
4. PowerShell event logs (script block logging, event 4104), [PowerShell इतिहास](powershell-history.md),
   process creation events और Prefetch से पुष्टि करें।

## परीक्षित संस्करण { #tested-versions }

परीक्षण सार्वजनिक files और उनके लिए लिखे गए transcripts का उपयोग करते हैं:

- plaso के English और German Windows PowerShell 5.1 transcripts, plaso की अपनी अपेक्षित values से जाँचे
  गए: header values, और commands और output।
- Linux पर PowerShell 7.6.6 द्वारा लिखे गए transcripts: invocation headers वाला एक interactive session,
  एक `-Command` run, एक minimal header जिसके बाद append किया गया session है, process को kill करके समाप्त
  किया गया session, और नीति द्वारा transcription।
- Tests के लिए Windows PowerShell के layout में लिखी गई files: कई lines वाले commands, remote और nested
  prompts, ऐसी तारीख वाला appended session जो मौजूद ही नहीं है, SYSTEM के रूप में चलाई गई script का
  UTF-16LE policy transcript, Windows PowerShell 2.0 से 4.0 का header, अपनी शुरुआत के बिना एक file, और
  header में ही कटी एक file।

## अधिक जानकारी { #further-details }

- [PowerShell इतिहास](powershell-history.md): टाइप किए गए commands का PSReadLine इतिहास
- [Microsoft — Start-Transcript](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.host/start-transcript)
- [Microsoft — about_Group_Policy_Settings: Turn on PowerShell Transcription](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_group_policy_settings)
- [Microsoft — about_PowerShell_Config: Transcription](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_powershell_config)
- [Microsoft — about_Logging_Windows: script block logging](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_logging_windows)
- [plaso PowerShell transcript parser](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/powershell_transcript.py)
