# फ़ाइल कमांड { #file-commands }

`parse-file` आर्टिफ़ैक्ट-विशिष्ट फ़ाइलों को संभालता है: Prefetch, शॉर्टकट, Jump Lists, .NET Framework के usage logs, CryptoAPI का URL cache, Defender
पहचान इतिहास, logs और क्वारंटीन, Windows Firewall logs, Windows 11 Notepad के सहेजे गए tabs, PowerShell इतिहास और ट्रांसक्रिप्ट, Outlook की PST, OST, MSG और OFT फ़ाइलें, रीसायकल बिन की index फ़ाइलें, Task Scheduler की task फ़ाइलें, AnyDesk, TeamViewer, Splashtop, RustDesk, Atera और ScreenConnect के logs, IIS, Apache, Nginx और Tomcat के access logs, Unix shells तथा Python और Node.js prompts की histories, और Explorer के thumbnail caches। Automatic Jump Lists एक compound-file
container का उपयोग करती हैं; custom Jump Lists एक अलग binary layout का उपयोग करती हैं। दोनों एक ही
आर्टिफ़ैक्ट command के अंतर्गत आती हैं।

Windows 11 22H2+ · [प्रोग्राम संगतता सहायक लॉग](../artifacts/pca.md) · `PcaAppLaunchDic.txt` · `PcaGeneralDb*.txt`

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file <COMMAND> [OPTIONS]

Commands:
  clr-usage-logs         Parse the .NET Framework's assembly usage logs (CLR_v4.0\UsageLogs\<program>.log)
  cryptnet-url-cache     Parse CryptoAPI's URL cache (certutil -urlcache downloads, CRLs and OCSP responses)
  defender-history       Parse Defender detection history
  defender-logs          Parse Defender MPLog and MPDetection logs
  defender-quarantine    Parse Defender quarantine
  firewall               Parse Windows Firewall logs (pfirewall.log and pfirewall.log.old)
  group-policy           Read cached, local and SYSVOL Group Policy files
  help                   Print this message or the help of the given subcommand(s)
  iis                    Parse IIS W3C and HTTPERR logs and optionally evaluate Sigma rules
  jump-lists             Parse Jump Lists
  lnk                    Parse shortcuts
  notepad-tabs           Parse Windows 11 Notepad's saved tabs and windows (TabState and WindowState)
  outlook                Parse Outlook PST, OST, MSG and OFT files
  pca                    Parse Windows 11 Program Compatibility Assistant logs
  powershell-history     Parse PowerShell command history (PSReadLine)
  powershell-transcript  Parse PowerShell transcripts (Start-Transcript and transcription policy)
  prefetch               Parse Prefetch files
  rdp-cache              Parse RDP bitmap caches (Cache????.bin and bcache*.bmc) and save their screen tiles as images
  recycle-bin            Parse Recycle Bin index files ($I files)
  remote-access          Parse AnyDesk, TeamViewer, Splashtop, RustDesk, Atera and ScreenConnect logs
  scheduled-tasks        Parse scheduled task definitions (Windows\System32\Tasks XML, Windows\Tasks .job files and exports)
  shell-history          Parse Unix shell, Python and Node.js command histories (Git Bash and WSL)
  thumbcache             Parse Windows thumbnail caches (thumbcache_*.db) and save their images
  web-access-logs        Parse Apache, Nginx and Tomcat access logs and optionally evaluate Sigma rules
  wmi-repository         Inventory WMI repository classes, instances and permanent event subscriptions

Options:
  -h, --help  Print help
```

## `parse-file clr-usage-logs` { #parse-file-clr-usage-logs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file clr-usage-logs <INPUT> [OPTIONS]

Read the logs the .NET Framework 4 runtime writes for Auto NGen: UsageLogs\<program>.log in the
CLR_v4.0, CLR_v4.0_32 and CLR_v4.0_ARM64 folders of each profile's AppData\Local\Microsoft. One row
per log, with the program it is named after, the user from the profile path and the GAC assemblies
and native images the program loaded. The logs hold no times.

Input:
  -d, --directory <DIR>  Directory to search recursively for CLR usage logs (.log files in Microsoft\CLR_*\UsageLogs folders)
  -f, --file <FILE>      File path to one CLR usage log

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file clr-usage-logs -d evidence/ -o clr-usage-logs.csv
juntei parse-file clr-usage-logs -f Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/powershell.exe.log -t json
```

हर log के लिए एक record: वह program जिसके नाम पर log है, profile path से user, runtime का architecture,
और उसकी lines से binding contexts, GAC assemblies और native images। Logs में कोई समय नहीं होता; इसके बजाय
files के `$MFT` समय पढ़ें। सारांश users और programs को सूचीबद्ध करता है।
[.NET CLR उपयोग लॉग](../artifacts/clr-usage-logs.md) देखें।

## `parse-file cryptnet-url-cache` { #parse-file-cryptnet-url-cache }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file cryptnet-url-cache <INPUT> [OPTIONS]

Read the MetaData and Content files of each CryptnetUrlCache folder: the URL, last sync time and HTTP
response details of everything CryptoAPI and certutil -urlcache downloaded, with the content's hashes.

Input:
  -d, --directory <DIR>  Directory to search recursively for CryptnetUrlCache folders
  -f, --file <FILE>      File path to one MetaData file (its Content file is read from ..\Content)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file cryptnet-url-cache -d evidence/ -o cryptnet-url-cache.csv
juntei parse-file cryptnet-url-cache -f CryptnetUrlCache/MetaData/42144B09D3FB4C625C8B9515846C4CD0 -t jsonl
```

हर cache entry के लिए एक record, URL, उसके last sync time (UTC), server की response details और content के
kind और hashes के साथ। सारांश उन downloads को सूचीबद्ध करता है जो certificate data नहीं हैं, जैसे
`certutil -urlcache` से लाई गई कोई file। [CryptnetUrlCache](../artifacts/cryptnet-url-cache.md) देखें।

## `parse-file defender-history` { #parse-file-defender-history }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file defender-history <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for detection history files (Scans\History\Service\DetectionHistory\<nn>\<GUID>)
  -f, --file <FILE>      File path to one detection history file (DetectionHistory\<nn>\<GUID>)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file defender-history -d evidence/ -o defender-history.csv
juntei parse-file defender-history -f DetectionHistory/02/6AFE33A0-19BA-4FFF-892F-B700539D7D63 -t jsonl
```

हर detection के हर resource के लिए एक record, उन threats सहित जिन्हें Defender ने कभी quarantine नहीं किया।
[Defender पहचान इतिहास](../artifacts/defender-history.md) देखें।

## `parse-file defender-logs` { #parse-file-defender-logs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file defender-logs <INPUT> [OPTIONS]

Read the protection logs (MPLog-*.log) and detection logs (MPDetection-*.log) in
ProgramData\Microsoft\Windows Defender\Support.

Input:
  -d, --directory <DIR>  Directory to search recursively for Defender logs (MPLog-*.log and MPDetection-*.log)
  -f, --file <FILE>      File path to one Defender log (MPLog-*.log or MPDetection-*.log)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file defender-logs -d evidence/ -o defender-logs.csv
juntei parse-file defender-logs -f MPLog-20220310-113238.log -t jsonl
```

Defender के protection और detection logs द्वारा लिखी गई हर entry के लिए एक record: scan किए गए programs,
detections और उनके बारे में क्या किया गया, command lines, hashes के साथ cloud lookups, blocked files,
behavior monitoring, exclusions, और service का शुरू होना और उसके versions।
[Defender सुरक्षा लॉग](../artifacts/defender-logs.md) देखें।

## `parse-file defender-quarantine` { #parse-file-defender-quarantine }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file defender-quarantine <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Defender quarantine folders (a volume, a Quarantine folder, a collection of hosts)
  -f, --file <FILE>      File path to one quarantine entry (Quarantine\Entries\{GUID})

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
      --extract <DIR>       Write quarantined files (likely malware, never run) with a .quarantined extension
  -C, --clobber             Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file defender-quarantine -d evidence/ -o quarantine.csv
juntei parse-file defender-quarantine -d evidence/ -o quarantine.csv --extract isolated-output/
```

Extraction binary security streams को सुरक्षित रखता है और ownership, permissions तथा SDDL के साथ पठनीय
`.security_descriptor.txt` reports भी बनाता है। [Defender क्वारंटीन](../artifacts/defender-quarantine.md) देखें।

## `parse-file firewall` { #parse-file-firewall }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file firewall <INPUT> [OPTIONS]

Read Windows Firewall's text logs: pfirewall.log and pfirewall.log.old in
Windows\System32\LogFiles\Firewall, or a log at another path. One row per allowed connection,
dropped packet or lost-events line, each read by the log's #Fields header. Times stay as written, in
the computer's local time.

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows Firewall logs (pfirewall.log, pfirewall.log.old and .log or .old files with the firewall's header)
  -f, --file <FILE>      File path to one Windows Firewall log

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file firewall -d evidence/ -o firewall.csv
juntei parse-file firewall -f Windows/System32/LogFiles/Firewall/pfirewall.log -t jsonl
```

Log की हर line के लिए एक record: firewall द्वारा allow किया गया हर connection, drop किया गया हर
packet और हर lost-events line, जिसे log के अपने `#Fields` header के अनुसार पढ़ा जाता है। समय वैसा ही रहता
है जैसा लिखा गया था, यानी computer के local time में। सारांश dropped packets के sources और local port के
अनुसार allowed inbound connections की सूची देता है। [Windows फ़ायरवॉल लॉग](../artifacts/firewall.md) देखें।

## `parse-file group-policy` { #parse-file-group-policy }

[समूह नीति की फ़ाइलें](../artifacts/group-policy.md#files) — स्थानीय नीतियाँ, कैश में रखे टेम्पलेट, रजिस्ट्री सेटिंग, सुरक्षा टेम्पलेट, प्राथमिकताएँ और स्क्रिप्ट के पंजीकरण

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file group-policy <INPUT> [OPTIONS]

Read GPT.ini, Registry.pol, GptTmpl.inf, preference XML, policy comments and script registrations.

Input:
  -d, --directory <DIR>  Directory to search recursively for Group Policy evidence
  -f, --file <FILE>      Path to one input file

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. With -t and without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```shell
juntei parse-file group-policy -d evidence/ -o GroupPolicy.csv
juntei parse-file group-policy -f Registry.pol -t jsonl
```

## `parse-file iis` { #parse-file-iis }

हर IIS W3C अनुरोध को उस समय लागू फ़ील्ड हेडर के अनुसार पढ़ा जाता है। समय UTC में है। पथ और क्वेरी की मूल एन्कोडिंग सुरक्षित रहती है। स्रोत फ़ाइल और पंक्ति संख्या से साक्ष्य ढूँढ़ें।

IIS की ऐसी `.log` फ़ाइलें इस्तेमाल करें जिनके `#Fields:` हेडर में `cs-uri-stem` शामिल हो। Juntei पहले समर्थित हेडर से पहले की पंक्तियों को छोड़ देता है।

Juntei `Windows/System32/LogFiles/HTTPERR` में HTTP.sys के त्रुटि लॉग भी पढ़ता है, बशर्ते `#Fields:` हेडर में `cs-uri` और `s-reason` हों। `LogType` में `HTTPERR` चुनकर `ErrorReason` और `QueueName` देखें। HTTP.sys अनुरोध के IIS तक पहुँचने से पहले ही त्रुटि दर्ज कर सकता है। स्थिति कोड न होने पर नतीजा अज्ञात है। एकल-रिकॉर्ड Sigma नियम इन त्रुटियों पर चलते हैं। IIS सहसंबंध में ये त्रुटियाँ शामिल नहीं होतीं।

`LoggedURI` में HTTP.sys द्वारा दर्ज `cs-uri` का पूरा मान रहता है। HTTP.sys इसे पहले ही डिकोड या छोटा कर सकता है, इसलिए पहले `?` पर `URIStem` और `URIQuery` में किया गया विभाजन अनुमानित है।

जब कोई HTTPERR रिकॉर्ड कस्टम सहसंबंध में इस्तेमाल किए गए मूल नियम से मेल खाता है, तो हर स्कैन में एक बार चेतावनी के साथ दबाए गए अलर्ट की संख्या दिखती है। अलग-अलग अलर्ट बनाए रखने के लिए Sigma के `correlation` खंड में `generate: true` जोड़ें। HTTPERR रिकॉर्ड सहसंबंध से बाहर रहेंगे।

IIS2heal के नियम संदिग्ध यूज़र एजेंट, पेलोड के अंश और संभावित वेब शेल पथों को चिह्नित करते हैं। एक सहसंबंध नियम उसी क्लाइंट और साइट के लिए रीडायरेक्ट या पहुँच अस्वीकृत होने के 30 मिनट से कम समय में मिले `200` उत्तर को खोजता है। दोनों पथ अलग तरह से लिखे होने चाहिए और सामान्यीकरण के बाद एक जैसे होने चाहिए। दूसरे अनुरोध में `cs-username` कॉलम में `-` दर्ज होना चाहिए। कॉलम न होने पर यह शर्त पूरी नहीं होती।

```sh
juntei parse-file iis -d evidence -o iis-results --sigma
juntei parse-file iis -f httperr1.log -o http-errors --sigma
juntei parse-file iis -f u_ex261210.log -o json-results -t jsonl --sigma-rules local-rules
juntei auto-parse -d evidence -o parsed --sigma
```

वैकल्पिक Sigma स्कैन में NemesIIS और IIS2Bleed अनुरोधों के संकेतक शामिल हैं। किसी probe या विफल प्रयास पर भी अलर्ट आ सकता है। कोड चलने की पुष्टि के लिए HTTP स्थिति और एंडपॉइंट साक्ष्य देखें। `--sigma-rules` Sigma सहसंबंध नियम भी लोड करता है। साथ आने वाला IIS2Bleed सहसंबंध नियम तब अलर्ट देता है जब 8.3 छोटे नाम के अनुरोध के बाद उसी क्लाइंट को बाइट-रेंज उत्तर मिलता है। Juntei सर्वर और साइट के आधार पर अनुरोधों का मिलान करता है। अगर IIS इन फ़ील्ड को दर्ज नहीं करता है, तो हर साइट के रोटेट हुए लॉग उसकी अलग डायरेक्टरी में एक साथ रखें।

[साझा IIS नियम](https://github.com/Yamato-Security/iis-sigma-rules) डिकोड किए गए URI में SQL इंजेक्शन, क्रॉस-साइट स्क्रिप्टिंग, ऑपरेटिंग सिस्टम कमांड इंजेक्शन, पाथ ट्रैवर्सल और सर्वर-साइड रिक्वेस्ट फ़ॉर्जरी के संकेत खोजते हैं। पेलोड की जाँच करने वाले छह नियम सामान्य `404` प्रतिक्रियाओं को छोड़ देते हैं। पेलोड का मिलान होने पर `404.5`, `404.11`, `404.18` और `404.19` के लिए भी अलर्ट मिलता है, क्योंकि IIS के अनुरोध फ़िल्टर ने प्रयास को रोका हो सकता है। लॉग निर्यात करते समय `sc-substatus` फ़ील्ड बनाए रखें। मानक W3C लॉग में POST अनुरोध का मुख्य भाग दर्ज नहीं होता।

ये नियम IIS लॉग में Exchange पर ProxyShell से जुड़े रूटिंग पैटर्न, Exchange के स्थिर संसाधनों पर असामान्य POST अनुरोध, SharePoint में ToolShell के संकेत, वाइल्डकार्ड से 8.3 प्रारूप वाले फ़ाइल नामों की खोज और F5 iControl के Bash एंडपॉइंट पर POST अनुरोध भी पहचानते हैं। उपलब्ध होने पर `cs-uri-query` और `cs(Referer)` बनाए रखें।

अन्य नियम संवेदनशील पाथ के अनुरोध, फ़ोर्स्ड ब्राउज़िंग, अपलोड फ़ोल्डर की स्क्रिप्ट और स्कैनर के यूज़र एजेंट चिह्नित करते हैं। `304` प्रतिक्रिया में फ़ाइल की सामग्री नहीं होती। स्क्रिप्ट के पाथ पर सफल `PUT` को WebDAV के `MOVE` या `COPY` से अधिक प्राथमिकता मिलती है। गंतव्य का पता लगाने के लिए फ़ाइल गतिविधि जाँचें। पासवर्ड का अनुमान लगाने वाला नियम तब अलर्ट देता है जब एक क्लाइंट से एक ही साइट पर पाँच मिनट में कम से कम 20 IIS लॉगऑन विफल होते हैं।

CVE-2026-105519 का नियम `cs-uri-stem` और `cs-uri-query` को जोड़कर पाथ और क्वेरी की सीमा पर डायरेक्टरी ट्रैवर्सल का पैटर्न खोजता है। सर्वर से त्रुटि मिलने पर भी यह प्रयास को चिह्नित करता है। केवल `200` प्रतिक्रिया से यह साबित नहीं होता कि प्राधिकरण जाँच को दरकिनार कर दिया गया।

Juntei IIS का पहचान योग्य FTP, SMTP और NNTP ट्रैफ़िक छोड़ देता है। व्यस्त सर्वर लाखों अनुरोध लॉग कर सकता है, इसलिए [`super-timeline`](super-timeline.md) डिफ़ॉल्ट रूप से केवल Sigma अलर्ट जोड़ता है; सभी अनुरोध जोड़ने के लिए `--include-iis-requests` दें।

Apache, Nginx और Tomcat के लिए [`parse-file web-access-logs`](#parse-file-web-access-logs) का उपयोग करें, जो वही अनुरोध कॉलम लिखता है और वे नियम चलाता है जो केवल IIS के लिए नहीं हैं।

[IIS W3C](https://learn.microsoft.com/en-us/iis/configuration/system.applicationhost/sites/site/logfile/) · [Sigma / NemesIIS](https://github.com/Yamato-Security/juntei/blob/dev/THIRD_PARTY_NOTICES/iis/README.md)

## `parse-file jump-lists` { #parse-file-jump-lists }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file jump-lists <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for jump lists (*.automaticDestinations-ms, *.customDestinations-ms)
  -f, --file <FILE>      File path to one jump list
      --code-page <CP>   Code page of text in links that isn't Unicode: the system's ANSI code page (932 for Japanese) [default: 1252]

Output:
  -o, --output <PATH>       Save every entry: a directory of CSV tables, or a file (json, jsonl)
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, json and jsonl are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file jump-lists -d evidence/ -o jump-lists
juntei parse-file jump-lists -f sample.automaticDestinations-ms -t jsonl | jq .
```

[Jump Lists](../artifacts/jump-lists.md) देखें।

## `parse-file lnk` { #parse-file-lnk }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file lnk <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for shortcuts (*.lnk)
  -f, --file <FILE>      File path to one shortcut
      --code-page <CP>   Code page of text that isn't Unicode: the system's ANSI code page (932 for Japanese) [default: 1252]

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file lnk -d evidence/ -o lnk.csv
juntei parse-file lnk -f suspicious.lnk -t jsonl | jq .
```

[LNK शॉर्टकट](../artifacts/lnk.md) देखें।

## `parse-file notepad-tabs` { #parse-file-notepad-tabs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file notepad-tabs <INPUT> [OPTIONS]

Read the files Windows 11 Notepad keeps its session in (LocalState\TabState and WindowState in its
package folder): each tab's file path, encoding, settings and text, with unsaved edits replayed, and
each window's tab order and position.

Input:
  -d, --directory <DIR>  Directory to search recursively for Notepad's TabState and WindowState folders
  -f, --file <FILE>      File path to one tab or WindowState file (the files of the same tab or window beside it are read too)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file notepad-tabs -d evidence/ -o notepad-tabs.csv
juntei parse-file notepad-tabs -f LocalState/TabState/a5fe7595-b7c3-4a7a-9c86-a14c41a5812d.bin -t jsonl
```

हर tab के लिए एक record और हर WindowState copy के लिए एक record। Tab अपनी सहेजी गई file का path, encoding और line endings, अपनी settings और अपना text दिखाता है, जिसमें Notepad द्वारा text के बाद रखे गए बिना सहेजे edits replay किए जाते हैं। Window अपने tabs क्रम में, active tab और अपनी position और size दिखाती है। सारांश बिना सहेजे text वाले हर tab की सूची देता है। [Notepad टैब](../artifacts/notepad-tabs.md) देखें।

## `parse-file outlook` { #parse-file-outlook }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file outlook <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Outlook files (*.pst, *.ost, *.msg, *.oft)
  -f, --file <FILE>      File path to one PST, OST, MSG or OFT file (told apart by its contents, whatever its name)
      --code-page <CP>   Code page of text that isn't Unicode, for items that don't give theirs: the system's ANSI code page (932 for Japanese) [default: 1252]

Output:
  -o, --output <PATH>              Save every row: a directory of CSV tables, or a file (json, jsonl)
  -t, --output-type <TYPE>         Output type: csv (default), json, jsonl. Without -o, json and jsonl rows are written to stdout
      --properties                 Also write every property of the stores, folders, items, recipients and attachments (the Properties table)
      --extract-attachments <DIR>  Write each attachment's data once to DIR, named by its SHA-256 (attachments can be malware: never run them)
  -C, --clobber                    Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file outlook -d Users -o outlook-csv
juntei parse-file outlook -f mailbox.ost -t jsonl | jq 'select(.Table == "Items")'
juntei parse-file outlook -f invoice.msg -o msg-csv --properties --extract-attachments isolated-output/
```

Tables ये हैं: पढ़ी गई फ़ाइलें, उनके folders, हर item (folders के छिपे हुए items और attachments में
embedded items सहित), recipients, attachments, contacts, calendar items और tasks, और `--properties` के
साथ हर property, जैसी stored है। [Outlook](../artifacts/outlook.md) देखें।

## `parse-file pca` { #parse-file-pca }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file pca <INPUT> [OPTIONS]

Read PcaAppLaunchDic.txt (each program's last launch) and PcaGeneralDb0.txt and PcaGeneralDb1.txt
(abnormal exits and other compatibility events) in C:\Windows\appcompat\pca.

Input:
  -d, --directory <DIR>  Directory to search recursively for PcaAppLaunchDic.txt and PcaGeneralDb<n>.txt
  -f, --file <FILE>      File path to one PCA log (PcaAppLaunchDic.txt or PcaGeneralDb<n>.txt)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file pca -d evidence/ -o pca.csv
juntei parse-file pca -f PcaAppLaunchDic.txt -t jsonl
```

Launch dictionary (हर program का आख़िरी launch) और general databases (abnormal exits, block किए गए
drivers, विफल installers और resolver calls) की हर line के लिए एक record, उसके UTC समय के साथ, जैसा लिखा
गया। [प्रोग्राम संगतता सहायक लॉग](../artifacts/pca.md) देखें।

## `parse-file powershell-history` { #parse-file-powershell-history }

```text
Usage: juntei parse-file powershell-history <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find PSReadLine history files (PSReadLine\*_history.txt)
  -f, --file <FILE>      Parse one history file, including a renamed copy

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  csv (default), json, jsonl
  -C, --clobber             Overwrite files when saving

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file powershell-history -d evidence/ -o powershell-history.csv
juntei parse-file powershell-history -f copied-history.txt -t jsonl
```

`-o` के बिना रिकॉर्ड stdout पर लिखने के लिए `-t` दें; दोनों के बिना कमांड सारांश दिखाती है। `json` अलग-अलग, पढ़ने योग्य स्वरूपित ऑब्जेक्ट लिखता है; `jsonl` प्रति पंक्ति एक ऑब्जेक्ट लिखता है। स्वतंत्र कमांड में `-Z` विकल्प नहीं है। एन्कोडिंग और अर्थ के लिए [PowerShell इतिहास](../artifacts/powershell-history.md) देखें।

## `parse-file powershell-transcript` { #parse-file-powershell-transcript }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file powershell-transcript <INPUT> [OPTIONS]

Read the transcripts that Start-Transcript and transcription policy write
(PowerShell_transcript.<computer>.<id>.<time>.txt): each session's header, commands, output and end.

Input:
  -d, --directory <DIR>  Directory to search recursively for PowerShell_transcript.*.txt
  -f, --file <FILE>      File path to one PowerShell transcript (any name)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file powershell-transcript -d evidence/ -o transcripts.csv
juntei parse-file powershell-transcript -f transcript-copy.txt -t jsonl
```

हर session start, command (उसके output के साथ) और session end के लिए एक record, उन समयों के साथ जो
PowerShell ने computer के local time में लिखे। Command का समय केवल invocation headers के साथ होता है।
[PowerShell ट्रांसक्रिप्ट](../artifacts/powershell-transcripts.md) देखें।

## `parse-file prefetch` { #parse-file-prefetch }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file prefetch <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for prefetch files (*.pf)
  -f, --file <FILE>      File path to one prefetch file

Records:
  -T, --timeline  One record per execution (the last 8 run times of every file), sorted by time

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. With -t and without -o, records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file prefetch -d evidence/ -o prefetch.csv
juntei parse-file prefetch -d evidence/ -T -o prefetch-timeline.csv
```

[Prefetch](../artifacts/prefetch.md) देखें।

## `parse-file rdp-cache` { #parse-file-rdp-cache }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file rdp-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for RDP bitmap caches (Cache????.bin, bcache*.bmc)
  -f, --file <FILE>      File path to one RDP bitmap cache file

Output:
  -o, --output <FILE>       Save every tile's record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -x, --extract <DIR>       Save each cache file's tiles as BMP images (for RdpCacheStitcher) and a PNG collage, a folder per cache file
      --collage-only        With --extract, save only the collages
      --collage-width <N>   Tiles per row of the collages [default: 64]
  -C, --clobber             Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file rdp-cache -d evidence/ -o rdp-cache.csv --extract rdp-cache/
juntei parse-file rdp-cache -f Cache0000.bin --extract rdp-cache/ --collage-only
```

[RDP बिटमैप कैश](../artifacts/rdp-cache.md) देखें।

## `parse-file recycle-bin` { #parse-file-recycle-bin }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file recycle-bin <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Recycle Bin index files ($I files)
  -f, --file <FILE>      File path to one $I file

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file recycle-bin -d evidence/ -o recycle-bin.csv
juntei parse-file recycle-bin -f '$IABC123.docx' -t jsonl | jq .
```

[रीसायकल बिन](../artifacts/recycle-bin.md) देखें।

## `parse-file remote-access` { #parse-file-remote-access }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file remote-access <INPUT> [OPTIONS]

Read connection_trace.txt, file_transfer_trace.txt and *.trace (AnyDesk), Connections_incoming.txt,
Connections.txt and TeamViewer*_Logfile.log (TeamViewer), SPLog.txt and FTCLog.txt (Splashtop),
the logs in a RustDesk folder, Atera's package logs (Packages\AgentPackage*\log.txt) and a
ScreenConnect client's user.config.

Input:
  -d, --directory <DIR>  Directory to search recursively for AnyDesk, TeamViewer, Splashtop, RustDesk, Atera and ScreenConnect logs
  -f, --file <FILE>      File path to one log (connection_trace.txt, ad_svc.trace, Connections_incoming.txt, TeamViewer15_Logfile.log, SPLog.txt…)
  -a, --all-lines        Include every log line, not only connections, sessions, addresses and file transfers

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file remote-access -d evidence/ -o remote-access-logs.csv
juntei parse-file remote-access -f "C:/ProgramData/AnyDesk/connection_trace.txt" -t jsonl
```

हर connection, session request, remote ID या address, authentication, file transfer, command और session end
के लिए एक record, हर एक के साथ उसकी line जैसी लिखी गई, उसका समय जैसा लिखा गया, और उसके UTC समय का आधार।
[रिमोट एक्सेस टूल लॉग](../artifacts/remote-access-logs.md) देखें।

## `parse-file shell-history` { #parse-file-shell-history }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file shell-history <INPUT> [OPTIONS]

Read .bash_history, .sh_history (bash or ksh93), .zsh_history, .zhistory, fish_history (in
.local\share\fish), .python_history and .node_repl_history in user profiles and WSL home folders:
one row per command, with the time the shell wrote for it (bash time stamps, zsh EXTENDED_HISTORY,
fish).

Input:
  -d, --directory <DIR>  Directory to search recursively for history files in user profiles and WSL home folders
  -f, --file <FILE>      File path to one history file (another name is recognized by its content)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file shell-history -d evidence/ -o shell-history.csv
juntei parse-file shell-history -f copied/.zsh_history -t jsonl
```

हर history entry के लिए एक record, file के क्रम में, उपयोगकर्ता, WSL distribution और उस समय के साथ जो shell ने
entry के लिए लिखा (bash time stamps, zsh का `EXTENDED_HISTORY` और fish), UTC में। ज़्यादातर entries का कोई समय
नहीं होता। [Unix शेल और REPL इतिहास](../artifacts/shell-history.md) देखें।

## `parse-file scheduled-tasks` { #parse-file-scheduled-tasks }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file scheduled-tasks <INPUT> [OPTIONS]

Read the Task Scheduler's task definitions (the XML files in Windows\System32\Tasks), Task Scheduler 1.0's
.job files (Windows\Tasks) and exported task XML: one record per action, with the task's registration details,
principal, settings and triggers, and a .job file's last run time, exit code and status.

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows\System32\Tasks folders and Windows\Tasks\*.job files (or a copied Tasks folder)
  -f, --file <FILE>      File path to one task file, .job file or exported task XML

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file scheduled-tasks -d evidence/ -o scheduled-tasks.csv
juntei parse-file scheduled-tasks -f exported-task.xml -t jsonl
juntei parse-file scheduled-tasks -f At1.job -t json
```

हर task के हर action के लिए एक record (बिना actions वाले task के लिए एक), जिसमें command या COM handler,
वह account जिससे वह चलता है, शब्दों में triggers, हर setting और registration details होती हैं। Task Scheduler
1.0 की `.job` files (`Windows\Tasks\*.job`) यही columns भरती हैं और last run time (local time), exit code और
status जोड़ती हैं; वे कोई account दर्ज नहीं करतीं। समय जैसे लिखे हैं वैसे ही रहते हैं, अपने time zone आधार के
साथ। सारांश उन commands की सूची देता है जिन्हें `\Microsoft\` के बाहर के tasks चलाते हैं।
[शेड्यूल्ड टास्क फ़ाइलें](../artifacts/scheduled-tasks.md) देखें।

## `parse-file thumbcache` { #parse-file-thumbcache }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file thumbcache <INPUT> [OPTIONS]

Read Explorer's thumbnail caches (thumbcache_16.db to thumbcache_2560.db, thumbcache_sr.db, thumbcache_wide.db,
thumbcache_exif.db, thumbcache_wide_alternate.db, thumbcache_custom_stream.db) and thumbcache_idx.db from
Windows Vista to Windows 11: one row per cached entry with its cache ID, image type, size, SHA-256 and checksum
results. Windows Search keeps the same cache ID for each indexed file (System.ThumbnailCacheId).

Input:
  -d, --directory <DIR>  Directory to search recursively for thumbnail caches (thumbcache_*.db)
  -f, --file <FILE>      File path to one thumbnail cache file or thumbcache_idx.db (a cache file is read with the thumbcache_idx.db beside it)

Output:
  -o, --output <FILE>       Save every entry's record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -x, --extract <DIR>       Save each cached image as Windows stored it (BMP, JPEG or PNG), a folder per cache file
  -C, --clobber             Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file thumbcache -d evidence/ -o thumbcache.csv --extract thumbnails/
juntei parse-file thumbcache -f Explorer/thumbcache_256.db -t jsonl
```

हर cached thumbnail के लिए एक record, जिसमें उसका cache ID, identifier, image type और size, SHA-256, यह कि
Windows के checksums मेल खाते हैं या नहीं, और `thumbcache_idx.db` से वे caches होते हैं जिनमें वही cache ID है।
`--extract` हर image को वैसे ही सहेजता है जैसे Windows ने उसे रखा था, हर cache file के लिए एक folder में।
Cache ID Windows Search का `System.ThumbnailCacheId` है, जो thumbnail को उसकी file के path से जोड़ता है।
[थंबनेल कैश](../artifacts/thumbcache.md) देखें।

## `parse-file web-access-logs` { #parse-file-web-access-logs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file web-access-logs <INPUT> -o <DIR> [OPTIONS]

Read the access logs of Apache httpd (including XAMPP), Nginx and Apache Tomcat in the Common and
Combined Log Formats, with or without a virtual host and extra fields, plain or gzip-compressed: one
request per line with its time in UTC and the logged UTC offset, in the request model of parse-file iis.

Input:
  -d, --directory <DIR>  Directory to search recursively for access logs (recognized by their content)
  -f, --file <FILE>      File path to one access log (plain text or gzip)
      --computer <NAME>  Computer name for the Comp column

Output:
  -o, --output <DIR>        Directory to save WebAccessLogs-Requests and WebAccessLogs-SigmaAlerts in
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl
  -C, --clobber             Replace existing result tables

Sigma:
      --sigma               Scan the requests with the bundled webserver Sigma rules that are not IIS-only
      --sigma-rules <PATH>  Also load webserver rules from a YAML file or directory (enables the scan)
      --rule-notices        Print source credits and license texts for the bundled rules

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file web-access-logs -d evidence/ -o web-logs --sigma
juntei parse-file web-access-logs -f access.log.2.gz -o web-logs -t jsonl
```

Common और Combined Log Formats की हर request के लिए एक row बनती है, चाहे line में virtual host और extra fields
हों या न हों, और file plain हो या gzip-compressed। Columns वही हैं जो `parse-file iis` में requests के लिए हैं: log
में दर्ज offset के साथ UTC में समय, client, method, path और query में बँटी request, status, size, user, user agent
और referer। Escapes decode किए जाते हैं और `Raw` line को वैसा ही रखता है जैसी वह log हुई थी। जो lines access log
lines नहीं हैं, वे भी अपनी row रखती हैं, और `Problems` में कारण होता है। Directory input logs को उनकी सामग्री से
पहचानता है। `--sigma` requests को उन 21 bundled webserver नियमों से scan करता है जो केवल IIS के लिए नहीं हैं।
[वेब एक्सेस लॉग](../artifacts/web-access-logs.md) देखें।

## `parse-file wmi-repository` { #parse-file-wmi-repository }

[WMI रिपॉज़िटरी](../artifacts/wmi-repository.md) · नेमस्पेस, क्लास, इंस्टेंस और इवेंट फ़िल्टर व कंज़्यूमर के बीच संबंध

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file wmi-repository <INPUT> [OPTIONS]

Read offline WMI repository files together. Keep OBJECTS.DATA, INDEX.BTR and MAPPING1.MAP to
MAPPING3.MAP in the same directory. Each binding links to its filter and consumer by record ID
when both can be identified. A subscription record does not establish execution.

Input:
  -d, --directory <DIR>  Directory to search recursively for WMI repositories
  -f, --file <FILE>      One OBJECTS.DATA file beside its index and mapping files
      --computer <NAME>  Attribute these repositories to a known computer

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, write the records to stdout
  -C, --clobber             Overwrite the output file

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file wmi-repository -d evidence/ -o wmi.csv
juntei parse-file wmi-repository -f Repository/OBJECTS.DATA --computer LAB01 -o wmi.jsonl -t jsonl
```
