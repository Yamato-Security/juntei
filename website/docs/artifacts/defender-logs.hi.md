# Microsoft Defender सुरक्षा लॉग { #microsoft-defender-protection-logs }

## लॉग क्या दर्ज करते हैं { #what-the-logs-record }

Microsoft Defender event logs से अलग, troubleshooting के लिए अपने text logs भी लिखता है। Event logs के roll
over हो जाने या clear कर दिए जाने के बाद भी इनमें अक्सर यह बचा रहता है कि क्या चला और क्या पाया गया।
`parse-file defender-logs` ये पढ़ता है:

- **Protection logs** (`MPLog-<date>-<time>.log`):
  - वे programs जिनके लिए Defender ने files scan कीं, हर program के process ID और उस file के साथ जिस पर उसने
    सबसे अधिक समय लगाया (`EstimatedImpact`), और process scan की गिनतियाँ (`ProcessCounts`);
  - detections (`DetectionAdd`, `DetectionEvent`), उनके बारे में क्या किया गया (`DetectionClean`,
    `ThreatAction`), और वे scans जिन्होंने उन्हें पाया (`ResourceScan`);
  - Defender द्वारा report की गई command lines (`Threat`, `Lowfi`), और process memory में scans और detections
    (`EmsScan`, `EmsDetection`);
  - cloud में lookup की गई files, उनके SHA-1 और SHA-256 के साथ (`SdnQuery`), वे files जिन्हें file system
    filter ने block किया या scan नहीं कर सका (`BlockedFile`, `UnsuccessfulScan`), वे files जिनका निर्णय
    Defender ने cache करना बंद कर दिया (`FilterCachingDisabled`), और files के मूल नाम
    (`OriginalFileName`);
  - behavior monitoring telemetry: एक process, उसके ID, image path, SHA-256 और उस behavior signature के साथ
    जिससे वह मेल खाया (`BmTelemetry`);
  - path और process exclusions (`Exclusion`, `ProcessExclusion`), real-time protection की settings और उनमें
    बदलाव (`RtpPerf`, `RtpConfigChange`), और service log के headers (`LogHeader`)।
- **Detection logs** (`MPDetection-<date>-<time>.log`): service का शुरू और बंद होना, और product, engine
  और signatures के versions (`ServiceStarted`, `ServiceStopped`, `Version`)।

इन logs की अधिकांश lines Defender के अपने troubleshooting messages होती हैं। Juntei ऊपर सूचीबद्ध entries
export करता है।

<span class="evidence-strength">सर्वोत्तम निष्कर्ष:</span> Defender ने दर्ज समय पर entry दर्ज की।
`EstimatedImpact` या `BmTelemetry` entry में मौजूद program उस समय चल रहा था जब Defender ने उसके लिए scan
किया। Detection product का निर्णय है; यह नहीं दिखाता कि threat चला, और remediation entry यह नहीं दिखाती कि
उसे पूरी तरह हटा दिया गया।

## स्थान और संग्रह { #location-and-collection }

```text
C:\ProgramData\Microsoft\Windows Defender\Support\MPLog-<date>-<time>.log
C:\ProgramData\Microsoft\Windows Defender\Support\MPDetection-<date>-<time>.log
```

Directory input और `auto-parse` इन logs को उनके नामों से, किसी भी folder में, खोजते हैं। `Support` में
Defender की अन्य files, जैसे `MpCmdRun.log`, अलग formats में होती हैं और पढ़ी नहीं जातीं। Defender समय के
साथ नए logs शुरू करता है और उनमें से केवल कुछ को रखता है, इसलिए वे कितने पीछे तक जाते हैं, यह अलग-अलग होता
है। पूरा `Support` folder एकत्र करें। Kumade इसे डिफ़ॉल्ट रूप से Defender folder के बाकी हिस्से के साथ
एकत्र करता है।

Detection history और quarantine अलग artifacts हैं:
[Defender पहचान इतिहास](defender-history.md) और [Defender क्वारंटीन](defender-quarantine.md) देखें।

## विश्लेषक के लिए सावधानियाँ { #analyst-cautions }

- **समय।** `TimeZone` बताता है कि हर `Time` कैसे लिखा गया:
  - `UTC`: line `Z` पर समाप्त होने वाला समय, या offset वाला समय लिखती है, जिसे Juntei UTC में बदल देता है।
    नए logs `Z` के बिना भी समय लिखते हैं: ऐसे समय उस service log के अंदर UTC के रूप में पढ़े जाते हैं जिसका
    header (`Current time: … UTC`) उसकी पहली समय वाली line से 60 सेकंड के भीतर हो।
  - `Local`: resource scan और threat action blocks computer का local time लिखते हैं, महीना पहले
    (`03-10-2022 14:49:22`)। तब `Time` में कोई offset नहीं होता: `super-timeline` उसे केवल
    `--assume-offset` के साथ उपयोग करता है।
  - `Unknown`: अपने zone के बिना लिखा गया कोई अन्य समय, जैसे detection log का समय, या ऐसे log की किसी line
    का समय जिसका header उसे UTC नहीं दिखाता।

  Juntei कभी भी file के अपने समयों से समय नहीं लेता।
- **Behavior monitoring entry का समय उसके process के बनने का समय होता है**, जो Defender द्वारा लिखे गए
  FILETIME (`ProcessCreationTime`) से लिया जाता है। Block वह local time भी रखता है जो Defender ने लिखा
  (`Details` में `CreationTime`)।
- **Process scan की गिनतियों का अपना कोई समय नहीं होता।** `ProcessCounts` अपने से पहले वाली समय वाली line
  का समय लेता है, यानी scan की शुरुआत का।
- **Exclusion lines में Defender की अपनी exclusions भी होती हैं।** हर बार real-time protection शुरू होने पर
  Defender अपनी exclusions लिखता है, जिनमें उसके अपने programs और Windows Error Reporting के लिए built-in
  exclusions भी शामिल हैं। Exclusion line का समय वह है जब Defender ने उसे लिखा, न कि जब exclusion जोड़ी गई।
- **Paths वैसे ही लिखे जाते हैं जैसे Defender ने उन्हें लिखा**: drive letter वाला path, `\Device\HarddiskVolume<n>`
  path या `\\?\` path, कभी-कभी archive member (`->`) के साथ।

## Juntei से parse करें { #parse-with-juntei }

```text
Usage: juntei parse-file defender-logs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find MPLog-*.log and MPDetection-*.log
  -f, --file <FILE>      Parse one log

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file defender-logs -d evidence/ -o defender-logs.csv
juntei parse-file defender-logs -d evidence/ -t jsonl \
  | jq 'select(.EntryType == "DetectionAdd" or .EntryType == "Threat")'
juntei parse-file defender-logs -f MPLog-20220310-113238.log -o mplog.csv
```

CSV डिफ़ॉल्ट फ़ाइल format है। `-t csv`, `-t json` या `-t jsonl` के साथ `-o` न देने पर records stdout पर
लिखे जाते हैं। दोनों में से कोई विकल्प न देने पर केवल सारांश दिखता है: गिने गए logs और entries, सबसे अधिक
बार नामित threats, और log की गई exclusions। मौजूदा output को overwrite करने के लिए `-C` जोड़ें। Output कभी
भी किसी input फ़ाइल के ऊपर नहीं लिखा जाता, `-C` के साथ भी नहीं।

Juntei हर entry के लिए एक record लिखता है, file और line के क्रम में। क्षति run को नहीं रोकती। खाली log,
जैसे केवल byte order mark वाला detection log, report करके छोड़ दिया जाता है। बीच में कटा block, या ऐसा text
जो valid UTF-16 या UTF-8 नहीं है, अपने records रखता है, और `Problems` बताता है कि क्या गलत था।

## आउटपुट fields { #output-fields }

| फ़ील्ड | व्याख्या |
|---|---|
| `Time` | Entry का समय: UTC (RFC 3339, `Z` पर समाप्त), या offset रहित समय (`YYYY-MM-DD HH:MM:SS`) जब log अपना zone नहीं लिखता। Precision वही है जो लिखी गई। Entry का कोई समय न होने पर खाली, जैसे protection शुरू होने से पहले लिखा गया real-time protection log (`RTP Start:N/A`)। |
| `TimeZone` | `UTC`, `Local` या `Unknown`। ऊपर दी गई सावधानियाँ देखें। |
| `Log` | `MPLog` या `MPDetection`। |
| `EntryType` | `EstimatedImpact`, `ProcessCounts`, `DetectionAdd`, `DetectionEvent`, `DetectionClean`, `ThreatAction`, `ResourceScan`, `Threat`, `Lowfi`, `EmsScan`, `EmsDetection`, `SdnQuery`, `BlockedFile`, `UnsuccessfulScan`, `FilterCachingDisabled`, `OriginalFileName`, `BmTelemetry`, `Exclusion`, `ProcessExclusion`, `RtpPerf`, `RtpConfigChange`, `LogHeader`, `ServiceStarted`, `ServiceStopped` या `Version`। |
| `ThreatName` | Threat या signature का नाम, जैसे `Trojan:BAT/Vigorf.A`। |
| `Process` | Process: वह program जिसके लिए Defender ने scan किया, वह process जिसने blocked file खोली, memory में scan किया गया process, या behavior monitoring entry का image path। |
| `ProcessID` | Defender द्वारा लिखा गया process ID। |
| `Path` | वह file जिसके बारे में entry है: detect, scan, block, lookup या exclude की गई file। |
| `CommandLine` | `Threat` या `Lowfi` entry की command line। यदि पहचान का लक्ष्य `CmdLine:` से शुरू होता है तो इस फ़ील्ड में कमांड भी दिखता है। `;internalCmdLine:` होने पर उसके पहले का भाग दिखता है। पूरा लक्ष्य `Details` में रहता है। |
| `SHA1` | किसी file का SHA-1: cloud lookup का, या उस file का जिस पर threat action ने कार्रवाई की। |
| `SHA256` | किसी file का SHA-256: cloud lookup का, या behavior monitoring entry की image का। |
| `Action` | क्या किया गया, जैसे `MP_THREAT_ACTION_QUARANTINE` या `quarantine`। |
| `Details` | बाकी हर value, Defender द्वारा लिखे गए label के अंतर्गत, लिखे गए क्रम में (CSV में `Label: value; …`)। JSON में, उन values का एक object; एक से अधिक बार लिखे गए label, जैसे किसी block के resources, की सभी values एक सूची में होती हैं। |
| `SourceFile` | पढ़ी गई फ़ाइल, input directory के सापेक्ष, या `-f` के साथ उसका नाम। |
| `Line` | वह line जिससे entry शुरू होती है। |
| `Problems` | बीच में कटा block, invalid text, या non-Unicode path। इसे suppress न करें। |

जिस value का अपना column है, वह `Details` में दोहराई नहीं जाती। जब कोई entry एक label को एक से अधिक बार
लिखती है, तो पहली value column में होती है और बाकी `Details` में रहती हैं। JSON और JSONL वही fields रखते
हैं: `Line` एक संख्या है, `Problems` एक सूची, और खाली values `null` होती हैं।

## Timeline व्यवहार { #timeline-behavior }

`auto-parse` records को `SecurityProducts/DefenderLogs.csv` (या `.json`/`.jsonl`) के रूप में सहेजता है और
उन्हें संयुक्त `-j` timeline में जोड़ता है। `-Z` के साथ, UTC समय उस offset में दिखाए जाते हैं; local और
अज्ञात zone वाले समय जैसे हैं वैसे ही छोड़ दिए जाते हैं। `super-timeline` हर record के `Time` से एक event
बनाता है, जिसे इस बात से label किया जाता है कि Defender ने क्या दर्ज किया, जैसे `Defender detection added`,
`Defender scanned files for a process` या `Process created (Defender behavior monitoring)`। Offset रहित
समय केवल `--assume-offset` के साथ event बनता है।

## जाँच की रणनीति { #investigation-strategy }

1. Detections (`DetectionAdd`, `DetectionEvent`), उनके threats और paths, और उनके बारे में क्या किया गया
   (`DetectionClean`, `ThreatAction`), सूचीबद्ध करें। उनकी तुलना [पहचान इतिहास](defender-history.md) से
   करें: logs में ऐसे detections बचे रह सकते हैं जिनकी history files अब मौजूद नहीं हैं।
2. `Threat` और `Lowfi` command lines पढ़ें: Defender संदिग्ध command lines report करता है, जैसे credentials
   dump करना या task schedule करना। Low-fidelity report (`Lowfi`) किसी चीज़ को block नहीं करती।
3. `EstimatedImpact` और `BmTelemetry` entries के programs सूचीबद्ध करें: हर एक उस समय अपने process ID के साथ
   चल रहा था। ऐसे tools खोजें जिनका कोई अन्य निशान नहीं है।
4. `SdnQuery` और `BmTelemetry` entries की SHA-1 और SHA-256 values को indicators के रूप में लें, और उन्हें
   दूसरे computers के logs में खोजें।
5. `Exclusion` और `ProcessExclusion` entries में ऐसे paths जाँचें जो Defender के अपने नहीं हैं: attacker
   द्वारा जोड़ी गई exclusion उसके tools को scan होने से बचाती है।
6. Defender के event logs, Prefetch, Amcache और USN Journal से पुष्टि करें।

## परीक्षित संस्करण { #tested-versions }

परीक्षण सार्वजनिक फ़ाइलों का उपयोग करते हैं और logs के अपने text में entries गिनते हैं:

- DFIRArtifactMuseum से, APT Simulator runs के बाद के Windows 10 और Windows Server 2022 के protection logs,
  और Belkasoft के CTF के logs। Parser तीनों protection logs से हर वह row पढ़ता है जो Intrinsec का
  `mplog_parser` पढ़ता है, और वे entries भी जो उससे छूट जाती हैं (क्रमांकित `DETECTION_ADD#1` lines, अन्य
  sources के detection events, और अधिक unsuccessful scans और EMS scans)।
- उसी CTF का एक detection log, और एक खाली detection log।
- Parser के tests के लिए, CrowdStrike, Intrinsec और artefacts.help द्वारा documented line shapes में लिखा
  गया एक protection log, उन entries के साथ जो सार्वजनिक logs में नहीं हैं।
- बीच में कटे blocks, UTF-16 में बचा एक अकेला अंतिम byte, और `Support` folder की अन्य files।

## अधिक जानकारी { #further-details }

- [Defender पहचान इतिहास](defender-history.md): हर detection के लिए एक file
- [Defender क्वारंटीन](defender-quarantine.md): quarantine की गई files
- [CrowdStrike: How to Use Microsoft Protection Logging for Forensic Investigations](https://www.crowdstrike.com/en-us/blog/how-to-use-microsoft-protection-logging-for-forensic-investigations/)
- [Intrinsec mplog_parser](https://github.com/Intrinsec/mplog_parser)
- [ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser)
