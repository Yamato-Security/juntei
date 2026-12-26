# वेब एक्सेस लॉग { #web-access-logs }

## लॉग क्या दर्ज करते हैं { #what-the-logs-record }

Apache httpd, Nginx और Apache Tomcat अपने access logs में हर request के लिए एक line लिखते हैं। Windows पर ये
XAMPP या WampServer के साथ, Apache Lounge और nginx.org के builds से, या Tomcat को साथ लेकर आने वाले Java
applications के हिस्से के रूप में install होते हैं। ज़्यादातर installations default formats ही रखते हैं, और वे
सभी Common Log Format के रूप हैं:

```text
203.0.113.10 - analyst [26/Dec/2026:23:06:35 +0900] "GET /private/ HTTP/1.1" 200 42
host ident user [time] "request line" status bytes
```

- **Common** (Apache और Tomcat में `common`): client का address, ident (लगभग हमेशा `-`), HTTP authentication
  user, server के UTC offset के साथ समय, request line, status और response body का size।
- **Combined** (तीनों servers में `combined`): यही सब, और उसके बाद quotes में `Referer` और `User-Agent` headers।
- **Virtual host**: Apache का `vhost_common` और Debian का `vhost_combined` line की शुरुआत में site का नाम, या
  `name:port`, जोड़ते हैं।
- **Extra fields**: कोई custom format इन fields के बाद जो कुछ भी जोड़ता है। उदाहरण के लिए request में लगा समय,
  mod_logio की byte counts और forwarded address (`"$http_x_forwarded_for"`), जिसे Nginx की Windows
  `nginx.conf` का `main` format जोड़ता है।

<span class="evidence-strength">सर्वोत्तम निष्कर्ष:</span> log में दर्ज address वाले client ने log में दर्ज समय
पर server को log में दर्ज request line भेजी, और server ने log में दर्ज status और size के साथ उत्तर दिया। Log
request body नहीं दिखाता, और यह भी नहीं कि application ने request के साथ क्या किया।

## स्थान और संग्रह { #location-and-collection }

```text
C:\xampp\apache\logs\access.log
C:\xampp\tomcat\logs\localhost_access_log.<date>.txt
C:\wamp64\logs\access.log
C:\Apache24\logs\access.log
C:\Program Files\Apache Software Foundation\Apache2.4\logs\access.log
C:\nginx-<version>\logs\access.log
C:\Program Files\Apache Software Foundation\Tomcat <version>\logs\localhost_access_log.<date>.txt
```

Administrators अक्सर logs को दूसरी drive पर ले जाते हैं या उन्हें site के नाम पर रखते हैं, इसलिए Juntei access
logs को उनकी सामग्री से पहचानता है। Directory input और `auto-parse` हर उस file के पहले 16 KiB पढ़ते हैं जिसका नाम
log जैसा दिखता है: एक `.log` file और उसकी rotated copies (`access.log.1`, `access.log.2.gz`), या ऐसी file जिसके
नाम में `access` हो और जिसका कोई extension न हो, `.txt` extension हो या rotation number या तारीख हो
(`access_log`, `ssl_access_log-20261226`, `localhost_access_log.2026-12-26.txt`)। File तब पढ़ी जाती है जब उसकी
पहली 16 lines में से कम से कम एक access log line हो और कम से कम आधी lines ऐसी हों, इसलिए error logs, IIS logs
और दूसरी `.log` files नहीं छेड़ी जातीं। Gzip-compressed copies भी इसी तरह पढ़ी जाती हैं। किसी और नाम वाले log के
लिए `-f` का उपयोग करें।

Server file के नाम से लिया जाता है (`nginx_access.log`, `tomcat_access.log`, Tomcat का
`<prefix>_access_log.<date>.txt`), या file के ऊपर के चार folders में से उस सबसे नज़दीकी folder से जिसके नाम में
किसी server का नाम हो (`xampp\apache`, `Apache24`, `nginx-1.30.6`, `Tomcat 10.1`, `apache-tomcat-10.1.63`,
`wamp64`, `/var/log/nginx`, `/var/log/httpd`)। किसी दूसरे folder में किसी दूसरे नाम वाला log भी पढ़ा जाता है,
बस उसका `Server` खाली रहता है।

पूरा `logs` folder एकत्र करें, rotated और compressed copies सहित। Disk-image staging server folders से वे files
copy करता है जिनके नाम में `access` हो, और ऊपर दिए गए नामों वाली कोई भी दूसरी file, अगर उसकी शुरुआत एक access log
है।

Juntei तारीख वाले रोटेट किए गए लॉग भी जाँचता है, जैसे `access.log-20261226.gz`। अगर पहला अनुरोध पूरे नमूने को भर देता है, तो Juntei पहले उसका शुरुआती हिस्सा जाँचता है और पार्स करते समय पूरे रिकॉर्ड की पुष्टि करता है।

## विश्लेषक के लिए सावधानियाँ { #analyst-cautions }

- **Client address connection का होता है।** Reverse proxy या load balancer के पीछे यह proxy का address होता है,
  जब तक server को forwarded address log करने के लिए set up न किया गया हो (mod_remoteip, Nginx का realip module
  या Tomcat का `RemoteIpValve`)। Forwarded address एक header से आता है, जिसे कोई भी client भेज सकता है।
- **समय request के हैं, लिखे जाने के नहीं।** Apache और Tomcat वह समय log करते हैं जब request पहुँची, और Nginx वह
  समय जब वह समाप्त हुई। हर line request समाप्त होने पर लिखी जाती है, इसलिए कोई धीमी request बाद की requests के
  बाद, लेकिन उनसे पहले के समय के साथ, आ सकती है। घटनाओं का क्रम बनाते समय line के क्रम से नहीं, `Timestamp` से
  sort करें।
- **User name वही है जो client ने भेजा।** `User` HTTP authentication user है। `401` status के साथ यह वह नाम है
  जिसे client ने आज़माया, कोई सत्यापित account नहीं।
- **Log में request bodies नहीं होतीं।** Web shell को भेजा गया POST केवल अपना path और query दिखाता है। Files को
  स्वयं खोजें, और server के account द्वारा बनाए गए processes देखें।
- **Status और size response के बारे में हैं।** `404` या `400` का अर्थ है कि attack किसी page तक नहीं पहुँचा, यह
  नहीं कि कुछ हुआ ही नहीं। `common` और `combined` में `BytesSent` body का size है (body न होने पर `-`), और जब
  format `%O` log करता है तो headers सहित size।
- **Escapes decode किए जाते हैं।** Servers quotes, backslashes और printable ASCII से बाहर के bytes को escapes के
  रूप में लिखते हैं: Apache `\"`, `\\` और `\xhh`, Nginx `\xHH` (quote के लिए `\x22`), और Tomcat `\"`, `\\` और
  `\uXXXX`। Juntei इन्हें decode करता है: जो escaped bytes मिलकर UTF-8 बनाते हैं वे characters बन जाते हैं, और
  control characters और UTF-8 न बनाने वाले bytes `\xhh` के रूप में लिखे जाते हैं। इसलिए किसी value में `\x41`
  client का भेजा हुआ text भी हो सकता है और decode किया गया byte भी। `Raw` line को वैसा ही रखता है जैसी वह log
  हुई थी।
- **Binary request lines HTTP नहीं हैं।** `\x16\x03\x01...` जैसी request line किसी plain HTTP port पर भेजा गया
  TLS handshake है: कोई scanner या गलत configure किया गया client।
- **Server का नाम file और folder के नामों से आता है।** यही तय करता है कि कौन-से server-specific Sigma नियम लागू
  होंगे। जिन logs का नाम बदला गया हो या जिन्हें दूसरी जगह ले जाया गया हो, उनके लिए `Server` जाँचें।

## Juntei से parse करें { #parse-with-juntei }

```text
Usage: juntei parse-file web-access-logs <INPUT> -o <DIR> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find access logs
  -f, --file <FILE>      Parse one access log (plain text or gzip)
      --computer <NAME>  Computer name for the Comp column

Output:
  -o, --output <DIR>        Save the result tables
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Replace existing result tables

Sigma:
      --sigma               Scan the requests with the bundled webserver rules
      --sigma-rules <PATH>  Also load webserver rules
      --rule-notices        Print the bundled rules' credits and licenses
```

```bash
juntei parse-file web-access-logs -d evidence/ -o web-logs --sigma
juntei parse-file web-access-logs -f access.log.2.gz -o web-logs -t jsonl
juntei parse-file web-access-logs -d C/nginx/logs -o web-logs --sigma-rules local-rules
```

Juntei output directory में `WebAccessLogs-Requests` और, `--sigma` या `--sigma-rules` के साथ,
`WebAccessLogs-SigmaAlerts` लिखता है: डिफ़ॉल्ट रूप से CSV, या `-t` के साथ JSON या JSONL। मौजूदा tables को बदलने के
लिए `-C` जोड़ें। Output कभी भी किसी input फ़ाइल के ऊपर नहीं लिखा जाता, `-C` के साथ भी नहीं। सारांश server के
अनुसार logs, requests, access log न होने वाली lines और, scan होने पर, नियम और उनके मिलान गिनता है।

हर line एक row बनती है: files path के क्रम में, और हर file की lines क्रम से। जब अकेली line से यह तय न हो सके
कि वह virtual host से शुरू होती है या नहीं, उदाहरण के लिए जब site और client दोनों host names हों, तो file की
पहली 64 lines यह तय करती हैं। जो line access log line नहीं है, वह भी अपनी row रखती है, जिसमें समय खाली होता
है, `Raw` भरा होता है और `Problems` में कारण होता है। जो lines किसी समस्या के साथ पढ़ी जाती हैं, जैसे ऐसी request
जिसके quotes server ने escape नहीं किए, या closing quote के बिना user agent, वे जितना पढ़ा गया उतना रखती हैं और
बताती हैं कि क्या गलत था। 1 MiB से लंबी lines report की जाती हैं, पढ़ी नहीं जातीं। क्षतिग्रस्त gzip file से
क्षति से पहले की lines रखी जाती हैं, और run एक error के साथ समाप्त होता है।

## Sigma नियम { #sigma-rules }

`--sigma` हर request को उन bundled [webserver नियमों](https://github.com/Yamato-Security/iis-sigma-rules) से scan
करता है जो केवल IIS के लिए नहीं हैं: बिना `service` वाले नियम, या वे नियम जिनकी service `apache`, `nginx` या
`tomcat` है, जब log उसी server का हो। Bundled नियमों में से 21 लागू होते हैं (20 detections और एक correlation):
SigmaHQ के generic webserver नियम (SQL injection, cross-site scripting, template injection, path traversal, Java
और JNDI payloads, web shell और ReGeorg strings, Windows paths, source code और short-name enumeration, recon tools
के user agents और F5 iControl endpoint) और community के NemesIIS और IIS2Bleed path नियम। IIS service के नियम,
जैसे Yamato Security के IIS path traversal, forced browsing और password guessing नियम, शामिल नहीं किए जाते। तीन
नियम `sc-win32-status` पढ़ते हैं, जो access logs में होता ही नहीं, इसलिए वे यहाँ कभी मेल नहीं खाते, और उनमें से
एक पर बना IIS2Bleed correlation कभी trigger नहीं होता।

हर request का मिलान उन IIS W3C field names से किया जाता है जिनका नियम उपयोग करते हैं: `c-ip`, `cs-username`,
`cs-method`, `cs-uri-stem`, `cs-uri-query`, `cs-version`, `sc-status` और `sc-bytes`। Virtual host वाली lines
`s-sitename` और `s-port` जोड़ती हैं; combined lines `cs(Referer)` और `cs(User-Agent)` जोड़ती हैं। Log में दर्ज `-`
एक null value है; जो field format में है ही नहीं, वह missing माना जाता है। `parse-file iis` के decoded URI views
भी जोड़े जाते हैं, ताकि एक ही request के लिए नियमों को दोनों में से किसी भी log में वही values दिखें।
`--sigma-rules` आपके अपने नियम और correlations जोड़ता है; किसी दूसरे server के नियम लागू नहीं होते, और केवल IIS
वाले नियम error देते हैं। Correlations requests को computer, server, virtual host और port के अनुसार group करते हैं,
या virtual host न होने पर log folder के अनुसार।

`--rule-notices` bundled नियमों के credits और license texts print करता है, जैसे `parse-file iis` में।

`auto-parse` में दोनों पार्सर कस्टम नियमों का एक ही पथ इस्तेमाल करते हैं। अगर कस्टम नियम सिर्फ दूसरे प्रकार के सर्वर पर लागू होते हैं, तब भी यह पार्सर अपने अंतर्निहित नियम चलाता है।

## आउटपुट fields { #output-fields }

`WebAccessLogs-Requests`:

| Field | व्याख्या |
|---|---|
| `Comp` | `--computer` से दिया गया computer का नाम (`auto-parse` इसे set करता है)। |
| `Timestamp` | UTC में बदला गया log का समय (RFC 3339)। जो line access log line नहीं है, उसके लिए खाली। |
| `TimeZoneOffset` | Server का UTC offset, जैसा log में लिखा है, जैसे `+09:00`। |
| `SourceFile`, `SourceLine` | Log, input directory के सापेक्ष, और उसमें line की संख्या (decompression के बाद)। |
| `Server` | `Apache`, `Nginx` या `Tomcat`, file या folder के नाम से। जब नामों से पता न चले, तो खाली। |
| `Site` | Virtual host, उसके port के बिना। |
| `ClientIP` | Client का address या host name, जैसा log में लिखा है। |
| `Method`, `URIStem`, `URIQuery` | Request line का method, उसका path और उसकी query (पहले `?` के बाद), URL encoding वैसी ही जैसी log में है। जब request line को बाँटा न जा सके, तो खाली। |
| `Status` | HTTP status। |
| `ServerPort` | Line की शुरुआत वाले `name:port` का port। |
| `BytesSent` | Log में दर्ज size। `-` होने पर खाली। |
| `User`, `Ident` | HTTP authentication user और ident field। |
| `UserAgent`, `Referer` | Combined line के headers। |
| `HTTPVersion` | Protocol, जैसे `HTTP/1.1`। HTTP/0.9 request के लिए खाली। |
| `RequestLine` | पूरी request line, decode की हुई। |
| `LogFormat` | `common`, `combined`, `vhost_common` या `vhost_combined`। |
| `ExtraFields` | Common या combined fields के बाद वाले fields, decode किए हुए और quotes के बिना। |
| `Problems` | Line access log line क्यों नहीं है, या पढ़ी गई line में क्या गलत था। इसे suppress न करें। |
| `Raw` | Line, जैसी log में लिखी है। |

`WebAccessLogs-SigmaAlerts` में हर नियम-मिलान के लिए एक row होती है: request के `Comp`, `Timestamp`, `TimeZoneOffset`,
`SourceFile`, `SourceLine`, `Server`, `Site`, `ClientIP`, `Method`, `URIStem`, `URIQuery` और `Status`, फिर
`RuleTitle`, `RuleID`, `Level`, `RuleAuthor` और `RuleSource`।

JSON और JSONL वही fields रखते हैं: `SourceLine` एक संख्या है, `ExtraFields` और `Problems` सूचियाँ हैं, और खाली
values `null` होती हैं। CSV में `Problems` को `; ` से जोड़ा जाता है और `ExtraFields` को JSON list के रूप में लिखा
जाता है, क्योंकि fields में कोई भी text हो सकता है।

## Timeline व्यवहार { #timeline-behavior }

`auto-parse` tables को `NetworkActivity/WebAccessLogs-Requests.csv` और
`NetworkActivity/WebAccessLogs-SigmaAlerts.csv` (या `.json`/`.jsonl`) के रूप में सहेजता है और उन्हें संयुक्त `-j`
timeline में जोड़ता है। उसके `--sigma` और `--sigma-rules` options IIS logs के साथ इन logs को भी scan करते हैं।
`super-timeline` हर Sigma मिलान को उसके request के समय पर जोड़ता है, जिसमें नियम का शीर्षक timestamp का प्रकार
होता है। व्यस्त server लाखों requests log करता है, इसलिए requests खुद केवल `--include-web-requests` के साथ
जोड़ी जाती हैं, `Apache HTTP request`, `Nginx HTTP request` या `Tomcat HTTP request` के रूप में।

## जाँच की रणनीति { #investigation-strategy }

1. `--sigma` के साथ चलाएँ और alerts से शुरू करें: उन्हें `ClientIP` और नियम के अनुसार group करें, फिर पहले alert
   के आसपास उन addresses की हर request पढ़ें।
2. Upload folders की script files और अपरिचित pages पर सफल requests (`200`) खोजें, और ऐसा एक path भी जो
   बार-बार माँगा गया हो, हर बार अलग query के साथ: ये इस्तेमाल हो रहे web shell के संकेत हैं।
3. `Problems` और HTTP न होने वाली request lines को filter करें: scanners और exploits अक्सर ऐसी lines भेजते हैं
   जिन्हें server पढ़ नहीं सका।
4. समयों की तुलना web root में files के बनने के समय (`$MFT` और USN Journal) से और server के account द्वारा शुरू
   किए गए processes से करें।

## परीक्षित संस्करण { #tested-versions }

परीक्षणों में ये logs उपयोग होते हैं: इन परीक्षणों के लिए Apache httpd 2.4.71, Nginx 1.30.6 और Apache Tomcat
10.1.63 द्वारा हर default format में लिखे गए logs, Apache के `vhost_common`, Debian के `vhost_combined` और extra
fields वाले logs; plaso का सार्वजनिक Apache test log; DFIR Artifact Museum का एक सार्वजनिक Nginx log; और दुर्लभ
variants, क्षतिग्रस्त lines, rotated और compressed copies और access log न होने वाली files वाले synthetic logs।
एक स्वतंत्र Python reading और plaso की अपेक्षित values Juntei से मेल खाती हैं, और IIS W3C log के रूप में लिखी
गई वही requests `parse-file iis --sigma` में वही alerts देती हैं। [पार्सर सत्यापन](../resources/validation.md)
देखें।

## अधिक जानकारी { #further-details }

- [IIS W3C और HTTPERR लॉग](../commands/execution.md#parse-file-iis): IIS के लिए वही request columns और नियम
- [सुपर टाइमलाइन](../commands/super-timeline.md): `--include-web-requests` से requests जोड़ना
- [Apache httpd: Log Files](https://httpd.apache.org/docs/2.4/logs.html) और
  [mod_log_config](https://httpd.apache.org/docs/2.4/mod/mod_log_config.html)
- [Nginx: ngx_http_log_module](https://nginx.org/en/docs/http/ngx_http_log_module.html)
- [Apache Tomcat: Access Log Valve](https://tomcat.apache.org/tomcat-10.1-doc/config/valve.html#Access_Log_Valve)
