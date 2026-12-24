# CryptnetUrlCache { #cryptneturlcache }

## Cache क्या दर्ज करता है { #what-the-cache-records }

CryptoAPI जो कुछ भी URL से download करता है, उसका एक disk cache रखता है: certificate revocation lists (CRLs),
OCSP responses, issuer certificates और Windows Update की certificate trust lists। हर account का अपना cache
होता है। `certutil -urlcache` भी इसी cache का उपयोग करता है, इसलिए attacker द्वारा
`certutil -urlcache -f <URL> <file>` से download की गई file उस path पर तो रहती ही है जहाँ उसे सहेजा गया,
साथ ही यहाँ भी उस URL के नाम से बनी रहती है जहाँ से वह आई थी।

हर entry एक ही नाम वाली दो files से बनती है:

- **`MetaData\<name>`**: 116-byte का header, उसके बाद UTF-16LE में URL और server का ETag। Header में last
  sync time, content size और तीन structures होते हैं जिन्हें Microsoft ने `wincrypt.h` में document किया
  है: `CRYPTNET_URL_CACHE_PRE_FETCH_INFO` (object type, pre-fetch status, और किसी CRL या OCSP response के
  this-update और next-update times),
  `CRYPTNET_URL_CACHE_FLUSH_INFO` (entry कब हटाई जा सकती है) और
  `CRYPTNET_URL_CACHE_RESPONSE_INFO` (HTTP Last-Modified time, max-age और ETag)।
- **`Content\<name>`**: download किए गए bytes, बिना किसी बदलाव के।

नाम UTF-16LE में URL का upper-case MD5 होता है। OCSP response के नाम के आगे एक दूसरा hash भी जुड़ा होता
है: `<hash>_<MD5 of the URL>`।

<span class="evidence-strength">सर्वोत्तम निष्कर्ष:</span> cache के account के रूप में चल रहे किसी process ने
last sync time पर वह URL download किया, या यह जाँचा कि उसकी cached copy अब भी current है। Content file वही
है जो server ने लौटाया। Cache यह दर्ज नहीं करता कि request किस program ने भेजी थी।

## स्थान और संग्रह { #location-and-collection }

```text
C:\Users\<user>\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Users\<user>\AppData\Local\Packages\<package>\AC\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\System32\config\systemprofile\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\SysWOW64\config\systemprofile\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\ServiceProfiles\LocalService\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\ServiceProfiles\NetworkService\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
```

`Packages` path किसी app container का cache है, जो किसी Microsoft Store app या built-in app का होता है। हर
cache के दोनों subfolders एकत्र करें। अकेली MetaData files URLs और times तो देती हैं, लेकिन download किया
गया content नहीं। Directory input और `auto-parse` हर `CryptnetUrlCache` folder खोजते हैं, और किसी दूसरे
नाम से copy किया गया folder भी पढ़ा जाता है, अगर उसमें `MetaData` या `Content` subfolders हों। Kumade
डिफ़ॉल्ट रूप से हर profile का `AppData\LocalLow` cache एकत्र करता है, SYSTEM और service accounts के caches
सहित।

## विश्लेषक के लिए सावधानियाँ { #analyst-cautions }

- **ज़्यादातर entries Windows की अपनी certificate checks होती हैं।** CRLs, OCSP responses, issuer
  certificates और `ctldl.windowsupdate.com` से आने वाली trust list CABs हर computer पर मिलती हैं। पहले उन
  downloads को देखें जिनका content certificate data नहीं है। सारांश इन्हें सूचीबद्ध करता है: ASN.1 (DER),
  PEM और खाली content, तथा trust list object types वाली CABs को छोड़कर बाकी सब।
- **केवल आख़िरी sync रखा जाता है।** उसी URL को फिर से download करने पर पुरानी entry की जगह नई entry आ जाती
  है, इसलिए last sync time सबसे हाल का download या revalidation है, पहला नहीं। अलग query string का मतलब
  अलग URL और अलग entry है।
- **Account cache का होता है, इससे किसी user की कार्रवाई साबित नहीं होती।** किसी user द्वारा चलाया गया
  `certutil` उसी user के cache में लिखता है। SYSTEM के रूप में चलाने पर, जैसे किसी service या scheduled task
  से, यह `systemprofile` में लिखता है। LocalService या NetworkService के रूप में चलने वाली services अपने-अपने
  cache में लिखती हैं। Juntei account को `Profile` में और app container के package को `Package` में रखता है।
- **फ़ाइल मिटाए जाने का निष्कर्ष निकालने से पहले संग्रह की जाँच करें।** अधूरे संग्रह, क्वारंटीन या हटाए जाने के कारण फ़ाइल गायब हो सकती है। `certutil -urlcache <URL> delete` एक प्रविष्टि हटाता है और `certutil -urlcache * delete` सभी प्रविष्टियाँ हटाता है। `Problems` देखें। यदि कई नामों में केवल बड़े और छोटे अक्षरों का अंतर है, तो Juntei केवल पूरी तरह और एक ही बार मेल खाने वाले नामों को जोड़ता है।
- **Server के times server की file के बारे में हैं।** `LastModified`, ETag, `ThisUpdate`,
  `NextUpdate` और `PublishTime` server से या download किए गए object से आते हैं। ये कहीं और host किए गए उसी
  payload से संबंध जोड़ने में मदद कर सकते हैं, लेकिन computer पर हुई activity नहीं दिखाते।
- **समय UTC में हैं।** सभी times UTC में FILETIMEs हैं।
- **कैश का नाम जाँचें।** नाम मेल न खाने पर `NameMatchesURL` का मान `false` होता है। यदि URL की जाँच नहीं हो सकती तो फ़ील्ड खाली रहता है। केवल नाम में अंतर से फ़ाइल का स्रोत तय नहीं होता। `Problems` देखें।

## Juntei से parse करें { #parse-with-juntei }

```text
Usage: juntei parse-file cryptnet-url-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find CryptnetUrlCache folders
  -f, --file <FILE>      Parse one MetaData file (and its Content file)

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file cryptnet-url-cache -d evidence/ -o cryptnet-url-cache.csv
juntei parse-file cryptnet-url-cache -d evidence/ -t jsonl | jq 'select(.ContentKind == "PE")'
juntei parse-file cryptnet-url-cache -f CryptnetUrlCache/MetaData/42144B09D3FB4C625C8B9515846C4CD0
```

CSV डिफ़ॉल्ट फ़ाइल format है। `-t csv`, `-t json` या `-t jsonl` के साथ `-o` न देने पर records stdout पर
लिखे जाते हैं। दोनों में से कोई विकल्प न देने पर केवल सारांश दिखता है: account के अनुसार गिने गए caches और
entries, object types और content kinds, ऐसे downloads जो certificate data नहीं हैं, और वे entries जिनकी
Content file गायब है। मौजूदा output को overwrite करने के लिए `-C` जोड़ें। Output कभी भी किसी input फ़ाइल
के ऊपर नहीं लिखा जाता, `-C` के साथ भी नहीं।

Juntei हर entry के लिए एक record लिखता है, एक-एक cache करके path के क्रम में, और फिर file name के क्रम
में। `-f` के साथ, Content file को MetaData folder के बगल वाले `Content` folder से पढ़ा जाता है। क्षति run
को नहीं रोकती: header के लिए बहुत छोटी MetaData file, file के अंत से आगे जाने वाला URL या ETag, या किसी
दूसरे layout वाला header, जितना पढ़ा जा सका उतना रखते हैं, और `Problems` बताता है कि क्या गलत था।

## आउटपुट fields { #output-fields }

| Field | व्याख्या |
|---|---|
| `LastSyncTime` | Windows ने आख़िरी बार कब URL download किया या उसकी cached copy जाँची (UTC, RFC 3339)। MetaData file के बिना मिली Content file के लिए खाली। |
| `URL` | URL, जैसा request किया गया, उसकी query string के साथ। |
| `Host` | URL का host name या address। |
| `Profile` | Cache का account: `Users` या `ServiceProfiles` के नीचे का folder, `SYSTEM` या `SYSTEM (SysWOW64)`। जब path से यह पता न चले तो खाली। |
| `Package` | App container का package, `Packages\<package>\AC` के नीचे वाले cache के लिए। |
| `ObjectType` | `None` (प्रीफ़ेच की जानकारी उपलब्ध नहीं है। इससे अकेले `certutil -urlcache` का उपयोग सिद्ध नहीं होता), `Blob`, `CRL`, `OCSP`, `AutoRootCab`, `DisallowedCertCab` या `PinRulesCab` (Windows Update की trust lists), या `Unknown (n)`। |
| `ContentKind` | Content file के शुरुआती bytes क्या दिखाते हैं: `PE`, `ELF`, `CAB`, `ZIP`, `7z`, `RAR`, `GZIP`, `OLE`, `PDF`, `PEM`, `ASN.1` (पूरी file के आकार की एक DER structure), `Text`, `Data` या `Empty`। Content file न होने पर खाली। |
| `ContentSize` | MetaData में दर्ज आकार। यदि यह उपलब्ध नहीं है तो पढ़ी जा सकी Content फ़ाइल का आकार लिया जाता है। |
| `MD5`, `SHA1`, `SHA256` | Content file के hashes। |
| `ETag` | Server का ETag, जैसा भेजा गया, quotes सहित। |
| `LastModified` | Server का `Last-Modified` header (UTC)। |
| `MaxAge` | Server का `Cache-Control: max-age`, seconds में। |
| `ResponseType` | `HTTP`, या `None` जब कोई HTTP response details नहीं रखी गईं। |
| `ResponseFlags` | `Validated` जब cached copy को server से जाँचा गया, और कोई भी अन्य flag hex में। |
| `ThisUpdate`, `NextUpdate` | किसी CRL, OCSP response या trust list के this-update और next-update times (UTC)। |
| `PublishTime` | अगले अपडेट के प्रकाशन का अपेक्षित समय, यदि उपलब्ध हो (UTC)। |
| `PreFetchStatus` | किसी CRL, OCSP response या trust list का Windows द्वारा background में किया जाने वाला refresh: `Pending`, `OCSP offline` (error 4304), `Unchanged` (error 4350), `Invalid content` (error 13) या `Error n`। |
| `ExpireTime` | ऑब्जेक्ट की वैधता समाप्त होने का समय (UTC)। फ़ाइल कब हटेगी यह कैश नीति पर निर्भर है। |
| `FlushExemptSeconds` | `Default` (`CryptnetDefaultFlushExemptSeconds` registry value, बदला न गया हो तो 28 दिन), `Disabled` (entry कभी नहीं हटाई जाती) या seconds की संख्या। |
| `ProxyID` | Response के `Via`, ETag और `Last-Modified` headers से Windows द्वारा निकाले गए MD5 hash का एक हिस्सा, hex में। शून्य होने पर खाली। |
| `NameMatchesURL` | क्या file का नाम (किसी `<hash>_` के बाद का हिस्सा) URL का MD5 है। |
| `SourceFile` | MetaData file, input directory के सापेक्ष। |
| `ContentFile` | Content file, input directory के सापेक्ष। |
| `Problems` | गायब या क्षतिग्रस्त file, मेल न खाने वाला size या नाम, या ऐसा text जो valid UTF-16 नहीं है। इसे suppress न करें। |

JSON और JSONL वही fields रखते हैं: `ContentSize` और `MaxAge` संख्याएँ हैं, `NameMatchesURL` एक Boolean है,
`Problems` एक सूची है, और खाली values `null` होती हैं।

## Timeline व्यवहार { #timeline-behavior }

`auto-parse` records को `NetworkActivity/CryptnetUrlCache.csv` (या `.json`/`.jsonl`) के रूप में सहेजता है
और उन्हें संयुक्त `-j` timeline में जोड़ता है। `super-timeline` हर entry के लिए उसके `LastSyncTime` पर एक
event बनाता है, `CryptnetUrlCache download or revalidation`, जिसमें URL path के रूप में और cache का account
user के रूप में होता है। Server के times details में रहते हैं।

## जाँच की रणनीति { #investigation-strategy }

1. सारांश में उन downloads की सूची पढ़ें जो certificate data नहीं हैं: URL से लाए गए executables,
   scripts, archives और documents।
2. SYSTEM और सेवा खातों सहित सभी खातों में IP पतों या अनजान होस्ट से आई प्रविष्टियाँ जाँचें। यदि `ObjectType` का मान `None` है तो प्रोग्राम पहचानने के लिए सामग्री और प्रोसेस लॉग का मिलान करें।
3. Hashes को threat intelligence में और disk पर खोजें: हो सकता है सहेजी गई copy का नाम बदल दिया गया हो या
   उसे delete कर दिया गया हो, जबकि cache में वह अब भी मौजूद हो।
4. Last sync times की तुलना `certutil.exe` के process creation events (Security 4688 या Sysmon 1) और
   Prefetch से करें, और उन entries को जाँचें जिनकी Content file गायब है।

## परीक्षित संस्करण { #tested-versions }

किसी भी सार्वजनिक collection में CryptnetUrlCache files नहीं हैं, इसलिए tests Windows के layout में लिखे गए
synthetic caches का उपयोग करते हैं: user, app container, SYSTEM और NetworkService caches, `certutil` जैसे
downloads, CRLs, OCSP responses, trust list CABs, Content file के बिना एक entry, MetaData file के बिना एक
Content file और क्षतिग्रस्त MetaData files। AbdulRhman Alfaifi का CryptnetURLCacheParser इनसे वही URLs,
times, sizes, ETags और MD5s पढ़ता है। Layout को ऐसे वास्तविक caches पर भी जाँचा गया जो सार्वजनिक नहीं हैं।

## अधिक जानकारी { #further-details }

- [नेटवर्क](networks.md): network profiles और interfaces
- [Prefetch](prefetch.md): `certutil.exe` कब चला
- [Microsoft: CRYPTNET_URL_CACHE_PRE_FETCH_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_pre_fetch_info)
- [Microsoft: CRYPTNET_URL_CACHE_FLUSH_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_flush_info)
- [Microsoft: CRYPTNET_URL_CACHE_RESPONSE_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_response_info)
- [Microsoft: certutil](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/certutil)
- [CryptnetURLCacheParser](https://github.com/AbdulRhmanAlfaifi/CryptnetURLCacheParser)
