# Windows फ़ायरवॉल लॉग { #windows-firewall-logs }

## लॉग क्या दर्ज करता है { #what-the-log-records }

Logging चालू होने पर Windows Firewall एक text log लिखता है: हर उस connection के लिए एक line जिसे उसने allow
किया, या हर उस packet के लिए जिसे उसने drop किया। हर line protocol, source और destination addresses और ports,
direction, packet का आकार और TCP या ICMP details देती है। Windows 11 के हाल के versions उस process का ID भी
जोड़ते हैं जिसका socket है। यह log Security और Sysmon event logs से स्वतंत्र है, इसलिए यह उस computer पर भी
network activity दिखा सकता है जहाँ वे logs बंद थे, मिटा दिए गए थे या कभी एकत्र ही नहीं किए गए।

Log एक W3C-शैली के header से शुरू होता है, और `#Fields` line उसके बाद की हर line के fields के नाम बताती है:

```text
#Version: 1.5
#Software: Microsoft Windows Firewall
#Time Format: Local
#Fields: date time action protocol src-ip dst-ip src-port dst-port size tcpflags tcpsyn tcpack tcpwin icmptype icmpcode info path pid

2026-12-26 22:59:39 ALLOW TCP 192.0.2.8 192.0.2.10 50438 5985 0 - 0 0 0 - - - RECEIVE 4
2026-12-26 22:59:47 INFO-EVENTS-LOST - - - - - - - - - - - - 495 -
```

Windows Vista से Windows 10 तक यही सूची `pid` के बिना लिखते हैं। Juntei हर line को उसके ऊपर वाली `#Fields`
line के अनुसार पढ़ता है, इसलिए वह दोनों layouts पढ़ता है, साथ ही किसी दूसरे क्रम वाली field सूची और ऐसे fields भी
जिन्हें Windows नहीं लिखता।

- **`ALLOW`**: firewall ने एक connection allow किया। Windows इसे एक बार log करता है, जब connection स्थापित
  होता है, हर packet के लिए नहीं। `SEND` outbound है, `RECEIVE` inbound।
- **`DROP`**: firewall ने एक packet drop किया, जैसे कोई inbound connection प्रयास जिसे किसी rule ने block किया।
- **`INFO-EVENTS-LOST`**: Windows हर line नहीं लिख सका। `Info` बताता है कि कितनी lines खो गईं।

<span class="evidence-strength">सर्वोत्तम निष्कर्ष:</span> computer के firewall ने log किए गए समय पर इन
addresses और ports के बीच एक connection allow किया, या एक packet drop किया। Log यह नहीं बताता कि उसके बाद
connection काम किया या नहीं, उसके पीछे कौन-सा उपयोगकर्ता था या क्या भेजा गया।

## स्थान और संग्रह { #location-and-collection }

```text
C:\Windows\System32\LogFiles\Firewall\pfirewall.log
C:\Windows\System32\LogFiles\Firewall\pfirewall.log.old
```

Logging डिफ़ॉल्ट रूप से बंद होती है। इसे हर profile (Domain, Private और Public) के लिए set किया जाता है,
allowed connections और dropped packets के लिए अलग-अलग, और केवल वही profile lines लिखता है जिसका firewall
चालू हो। कोई administrator या Group Policy दूसरा path और file name set कर सकती है, और हर profile का अपना log
हो सकता है। जब log अपने अधिकतम आकार (डिफ़ॉल्ट रूप से 4,096 KB, अधिकतम 32,767 KB) तक पहुँचता है, तो Windows
उसका नाम बदलकर `pfirewall.log.old` कर देता है, जिससे पिछली `.old` file बदल जाती है, और एक नया log शुरू करता
है। व्यस्त computer कुछ ही घंटों में दोनों files भर सकता है।

ये settings `SYSTEM` hive में,
`ControlSet00n\Services\SharedAccess\Parameters\FirewallPolicy\<profile>\Logging` के नीचे होती हैं
(`LogFilePath`, `LogFileSize`, `LogDroppedPackets` और `LogSuccessfulConnections`; profiles `DomainProfile`,
Private के लिए `StandardProfile` और `PublicProfile` हैं), और Group Policy इन्हें
`SOFTWARE\Policies\Microsoft\WindowsFirewall\<profile>\Logging` के नीचे लिखती है। गायब log या गायब allowed
connections का मतलब यह है या नहीं कि logging बंद थी, यह जानने के लिए इन्हें जाँचें। Live computer पर
`Get-NetFirewallProfile` इन्हें दिखाता है।

`Firewall` folder एकत्र करें, और settings में बताए गए किसी भी path पर रखा log भी। Directory input और
`auto-parse` हर `pfirewall.log` और `pfirewall.log.old` पढ़ते हैं, और कोई भी दूसरी `.log` या `.old` file भी जो
firewall के header (`#Software: Microsoft Windows Firewall`) से शुरू होती है, जैसे किसी policy द्वारा set किए
गए path पर `domainfw.log`।

## विश्लेषक के लिए सावधानियाँ { #analyst-cautions }

- **समय local हैं।** Windows computer का local time बिना offset के लिखता है, और header में
  `#Time Format: Local` लिखा होता है। `TimeZone` का मान `Local` होता है, header में UTC लिखा हो तो `UTC`, और
  header में यह न लिखा हो या log में header ही न हो तो `Unknown`। Juntei समय को वैसा ही रखता है जैसा लिखा
  गया। `parse-registry system-info` से computer का time zone पता करें और उसका offset `--assume-offset` के साथ
  `super-timeline` को दें। यदि log की अवधि में daylight saving time शुरू या समाप्त हुआ हो, तो एक ही offset log
  के कुछ हिस्से के लिए गलत होगा।
- **केवल वही log होता है जो configure किया गया हो।** Dropped-packet logging के बिना कोई `DROP` lines नहीं
  होतीं, और allowed-connection logging के बिना कोई `ALLOW` lines नहीं। जिस profile का firewall बंद हो, वह कुछ
  भी log नहीं करता। Windows 11 पर tests में, ऐसे port पर connection प्रयासों की, जिस पर कोई program listen नहीं
  कर रहा था, कोई line ही नहीं बनी, जबकि listen कर रहे ऐसे port पर प्रयास, जिसे किसी rule ने block किया था,
  `DROP` के रूप में log हुए। कोई port scan जितने packets भेजता है, उससे कहीं कम lines छोड़ सकता है।
- **`ALLOW` line सफल session नहीं है।** Firewall ने connection स्थापित होने दिया। Service फिर भी उसे अस्वीकार
  कर सकती थी, और log में न session की अवधि होती है न भेजे गए bytes। `Size` किसी dropped packet का आकार है;
  allowed connections के लिए Windows 0 लिखता है।
- **Direction computer की दृष्टि से है।** `SEND` में source स्वयं computer है; `RECEIVE` में destination। कई
  addresses वाला computer उनमें से हर एक के तहत दिख सकता है।
- **Process ID एक process बताता है, कोई program या उपयोगकर्ता नहीं।** `ProcessID` केवल उन logs में होता है
  जिनमें `pid` field है। Process IDs दोबारा उपयोग होते हैं, इसलिए उन्हें उसी समय के process creation events
  (Security 4688 या Sysmon 1) से मिलाएँ। Process ID 4 System process है: kernel का SMB server, HTTP.sys (जो
  WinRM और IIS को serve करता है) और ICMP इसी के साथ log होते हैं।
- **Lines क्रम से बाहर हो सकती हैं और खो सकती हैं।** Windows log को batches में लिखता है। `INFO-EVENTS-LOST`
  line में वह समय होता है जब Windows ने उसे लिखा, जो उसके बाद की lines से बाद का हो सकता है, और खोई हुई
  lines वापस नहीं मिलतीं।
- **Log बदला जा सकता है।** यह एक text file है: administrator अधिकार वाला कोई भी व्यक्ति logging बंद कर सकता
  है, log को बदल सकता है या delete कर सकता है। कोई gap छेड़छाड़ का सबूत नहीं है, लेकिन settings जाँचें, और इन
  files के लिए `$MFT` और USN Journal भी।

## Juntei से parse करें { #parse-with-juntei }

```text
Usage: juntei parse-file firewall <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Windows Firewall logs
  -f, --file <FILE>      Parse one log

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file firewall -d evidence/ -o firewall.csv
juntei parse-file firewall -d evidence/ -t jsonl | jq 'select(.Action == "DROP")'
juntei parse-file firewall -f Windows/System32/LogFiles/Firewall/pfirewall.log
```

CSV डिफ़ॉल्ट फ़ाइल format है। `-t csv`, `-t json` या `-t jsonl` के साथ `-o` न देने पर records stdout पर
लिखे जाते हैं। दोनों में से कोई विकल्प न देने पर केवल सारांश दिखता है: logs और उनके header versions, action और
direction के अनुसार records, लिखे गए रूप में पहला और आख़िरी समय, वे lines जिन्हें Windows log नहीं कर सका,
dropped packets के sources, और protocol तथा local port के अनुसार allowed inbound connections। मौजूदा output
को overwrite करने के लिए `-C` जोड़ें। Output कभी भी किसी input फ़ाइल के ऊपर नहीं लिखा जाता, `-C` के साथ भी
नहीं।

Juntei हर line के लिए एक record लिखता है, एक-एक log करके path के क्रम में, और हर log को एक बार में एक line
पढ़ता है। `-f` के साथ कोई भी file name पढ़ा जाता है, बशर्ते file firewall के header से शुरू हो। जिस log का
header गायब हो, उदाहरण के लिए क्योंकि file की शुरुआत कट गई थी, उसे केवल Windows के नामों (`pfirewall.log` और
`pfirewall.log.old`) के तहत, Windows के field क्रम में पढ़ा जाता है, और `Problems` यह बताता है। क्षति run को
नहीं रोकती: जो line बीच में कटी हो, जिसके आख़िरी field के बाद values हों, जिसकी कोई value अपने field के
अनुरूप न हो, जिसमें NUL bytes हों या जो 8,192 bytes से लंबी हो, वह जितना पढ़ा जा सका उतना रखती है, और
`Problems` बताता है कि क्या गलत था।

## आउटपुट fields { #output-fields }

| Field | व्याख्या |
|---|---|
| `Time` | Line का `date` और `time` जैसा लिखा गया (`YYYY-MM-DD HH:MM:SS`), या header के अनुसार log UTC में हो तो `Z` के साथ। Line में valid date या time न हो तो खाली। |
| `TimeZone` | `Local`, `UTC` या `Unknown`, log की `#Time Format` line से। ऊपर दी गई सावधानियाँ देखें। |
| `Action` | `ALLOW`, `DROP` या `INFO-EVENTS-LOST`। कोई भी दूसरा action जैसा लिखा गया वैसा ही रखा जाता है। |
| `Protocol` | `TCP`, `UDP`, `ICMP` (ICMPv6 भी) या कोई protocol number, जैसे IGMP के लिए `2`। |
| `SourceIP`, `SourcePort` | Connection या packet कहाँ से आया। |
| `DestinationIP`, `DestinationPort` | वह कहाँ गया। |
| `Direction` | `path` field: `SEND` (outbound), `RECEIVE` (inbound), `FORWARD` या `UNKNOWN`। |
| `ProcessID` | वह process जिसका socket है (`pid`, केवल Windows 11 के हाल के versions में)। |
| `Size` | Packet का आकार bytes में। Allowed connections के लिए 0। |
| `TcpFlags` | किसी dropped TCP packet के flags: `A` (ACK), `F` (FIN), `P` (PSH), `R` (RST), `S` (SYN) और `U` (URG)। |
| `TcpSyn`, `TcpAck` | TCP sequence और acknowledgment numbers। |
| `TcpWin` | TCP window size। |
| `IcmpType`, `IcmpCode` | किसी ICMP packet का type और code। |
| `Info` | `INFO-EVENTS-LOST` के लिए, कितनी lines खो गईं। |
| `Details` | ऐसे fields जिन्हें Windows नहीं लिखता, और आख़िरी field के बाद की values (`Extra1`, `Extra2` आदि), `name: value` जोड़ों के रूप में। |
| `SourceFile` | Log, input directory के सापेक्ष। |
| `Line` | Log में line number। |
| `LinePart` | जब NUL बाइट किसी पंक्ति को कई भागों में बाँटते हैं, तो यह भाग संख्या 1 से शुरू होती है। पंक्ति पूरी होने पर यह फ़ील्ड खाली रहता है। |
| `Problems` | बीच में कटी या क्षतिग्रस्त line, ऐसी value जो अपने field के अनुरूप नहीं है, header के बिना log या time format के बिना header। इसे suppress न करें। |

Log में हर `-` एक खाली value है। JSON और JSONL वही fields रखते हैं: `Line` एक संख्या है, `Details` एक
object, `Problems` एक सूची, और खाली values `null` होती हैं। Log किसी computer या उपयोगकर्ता का नाम नहीं
बताता: computer वही है जिसकी disk पर log मिला।

## Timeline व्यवहार { #timeline-behavior }

`auto-parse` records को `NetworkActivity/FirewallLogs.csv` (या `.json`/`.jsonl`) के रूप में सहेजता है और
उन्हें संयुक्त `-j` timeline में जोड़ता है। `-Z` के साथ UTC times उस offset में दिखाए जाते हैं; local और
unknown times जैसे हैं वैसे ही छोड़ दिए जाते हैं। `super-timeline` हर line के `Time` से एक event बनाता है:
`Windows Firewall allowed outbound connection`, `Windows Firewall allowed inbound connection`,
`Windows Firewall dropped inbound packet`, `Windows Firewall dropped outbound packet` या
`Windows Firewall could not log every event`, जिसमें path के रूप में `TCP 192.0.2.8:50438 -> 192.0.2.10:5985`
होता है (IPv6 address brackets में)। Local time से event केवल `--assume-offset` के साथ बनता है।

हर line शामिल की जाती है। Windows अधिकतम दो files रखता है, हर एक 32 MB तक की और कुछ लाख lines वाली, और
blocked scans तथा अनपेक्षित connections ठीक वही हैं जिन्हें जाँचकर्ता timeline में खोजता है।

## जाँच की रणनीति { #investigation-strategy }

1. सारांश पढ़ें: dropped packets के sources और local port के अनुसार allowed inbound connections, scans और
   exposed services को एक नज़र में दिखा देते हैं।
2. अनपेक्षित addresses से remote access ports (RDP 3389, SMB 445, WinRM 5985 और 5986, SSH 22) पर inbound
   connections खोजें, और अनजान addresses पर outbound connections भी, ख़ासकर ऐसे process ID से जो किसी संदिग्ध
   process से मेल खाता हो।
3. यह निष्कर्ष निकालने से पहले कि कोई connection नहीं हुआ, logging settings और `INFO-EVENTS-LOST` lines
   जाँचें।
4. Computer के offset से times convert करें, फिर उनकी तुलना logon events (logon type 3 या 10 वाले Security
   4624), process creation events, [SRUM](srum.md) के network usage और remote computer के logs से करें। जहाँ
   Filtering Platform Connection auditing चालू थी, वहाँ Security events 5156 (allowed) और 5157 (blocked) वही
   निर्णय program के path के साथ दर्ज करते हैं।

## परीक्षित संस्करण { #tested-versions }

Tests उन logs का उपयोग करते हैं जो Windows 11 version 26H2 (build 26300) ने एक lab VM पर लिखे। इनमें IPv4 और
IPv6 पर allowed और dropped TCP, UDP और ICMP traffic, `pfirewall.log.old` में एक rotation, header के बाद Windows
द्वारा लिखी गई NUL padding और एक वास्तविक `INFO-EVENTS-LOST` line है। Addresses को documentation addresses से
बदल दिया गया। Plaso का सार्वजनिक test log और synthetic logs Windows Vista से Windows 10 तक के 17-field layout
को cover करते हैं, और synthetic logs दूसरे path पर रखे logs, दोहराए गए headers, दूसरे field orders और time
formats, गायब headers और क्षतिग्रस्त lines को भी cover करते हैं। Juntei वे values देता है जिनकी plaso का अपना
test अपेक्षा करता है, और एक अलग Python reader हर line के हर field में वही value देता है।
[पार्सर सत्यापन](../resources/validation.md#windows-firewall-logs) देखें।

## अधिक जानकारी { #further-details }

- [सुरक्षा सेटिंग](security-settings.md): firewall profiles चालू हैं या नहीं
- [सिस्टम जानकारी](system-info.md): computer का time zone, `--assume-offset` के लिए
- [SRUM](srum.md): application के अनुसार network usage
- [Microsoft: Configure Windows Firewall logging](https://learn.microsoft.com/en-us/windows/security/threat-protection/windows-firewall/configure-the-windows-firewall-log)
- [Microsoft: Set-NetFirewallProfile](https://learn.microsoft.com/en-us/powershell/module/netsecurity/set-netfirewallprofile)
- [plaso का Windows Firewall parser](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/winfirewall.py)
