# ESE लॉग रीप्ले { #ese-log-replay }

SRUM (`SRUDB.dat`), Internet Explorer और लेगेसी Edge का WebCache (`WebCacheV01.dat`), Windows Search
इंडेक्स (`Windows.edb`) और User Access Logging (`Current.mdb` और अन्य `.mdb` फ़ाइलें) Extensible Storage
Engine (ESE) डेटाबेस हैं। ESE हर बदलाव को पहले अपने ट्रांज़ैक्शन लॉग में लिखता है और बाद में डेटाबेस
फ़ाइल में। इसलिए जिस समय Windows ने डेटाबेस खुला रखा हो, उस समय कॉपी किया गया डेटाबेस आमतौर पर *dirty*
होता है: उसका हेडर Dirty Shutdown बताता है, और कमिट हो चुके ट्रांज़ैक्शन के सबसे नए बदलाव अब भी केवल
लॉग में होते हैं।

Juntei इन लॉग को पढ़ता है और उन्हें मेमोरी में रीप्ले करता है, जैसे Windows की अपनी सॉफ़्ट रिकवरी
(`esentutl /r`) करती है, और इस दौरान डेटाबेस या लॉग को नहीं बदलता।

## लॉग स्ट्रीम की फ़ाइलें { #files-of-a-log-stream }

लॉग डेटाबेस के पास रहते हैं और उनका तीन अक्षरों का एक साझा बेस नाम होता है:

| फ़ाइल | सामग्री |
|---|---|
| `<base>.log` | वर्तमान लॉग जनरेशन |
| `<base>XXXXX.log`, `<base>XXXXXXXX.log` | पूरी हो चुकी जनरेशन, हेक्साडेसिमल में क्रमांकित |
| `<base>.chk` | चेकपॉइंट: जहाँ से रीप्ले शुरू होता है |
| `<base>res00001.jrs`, `<base>tmp.log` | रिज़र्व लॉग, रीप्ले के लिए ज़रूरी नहीं |

| डेटाबेस | फ़ोल्डर | बेस नाम |
|---|---|---|
| `SRUDB.dat` | `C:\Windows\System32\sru\` | `SRU` |
| `WebCacheV01.dat` | `%LOCALAPPDATA%\Microsoft\Windows\WebCache\` | `V01` |
| `Windows.edb` | `C:\ProgramData\Microsoft\Search\Data\Applications\Windows\` | `MSS`, `edb` (`*.jtx`, `*.jcp`) |
| `qmgr.db` | `C:\ProgramData\Microsoft\Network\Downloader\` | `edb` |
| `<CA name>.edb` | `C:\Windows\System32\CertLog\` | `edb` |
| `ntds.dit` | `C:\Windows\NTDS\`, `C:\Windows\Logs\` | `edb` |
| `Current.mdb`, `{GUID}.mdb`, `SystemIdentity.mdb` | `C:\Windows\System32\LogFiles\Sum\` | `Svc` |

हर डेटाबेस को उसके पूरे फ़ोल्डर के साथ एकत्र करें, ताकि उसकी लॉग फ़ाइलें भी साथ आएँ। अगर फ़ोल्डर में किसी दूसरे डेटाबेस के लॉग भी हों, तो Juntei इस डेटाबेस की लॉग फ़ाइलों को उनके अंदर के सिग्नेचर से पहचानता है, चाहे उनके नाम कुछ भी हों, और बाकी फ़ाइलों को छोड़ देता है।

किसी डेटाबेस फ़ाइल को उसके लॉग के बिना पढ़ने के लिए `auto-parse --no-log-replay` इस्तेमाल करें। तब टेबल और JSONL टाइमलाइन में केवल वही दिखता है जो फ़ाइल में खुद है। `ese-recover` में `-l` वह एकमात्र फ़ोल्डर तय करता है जिसमें लॉग खोजे जाते हैं। रिकवर की गई कॉपी कभी भी मूल डेटाबेस या उसके लॉग की जगह नहीं लेती, `-C` के साथ भी नहीं।

### किसी दूसरे फ़ोल्डर में domain controller के लॉग { #domain-controller-logs-in-another-folder }

domain controller अपना Active Directory डेटाबेस `ntds.dit` में रखता है, जो आमतौर पर अपनी लॉग फ़ाइलों के साथ `C:\Windows\NTDS` में होता है। administrator लॉग फ़ाइलों और checkpoint को किसी दूसरे फ़ोल्डर में ले जा सकता है, अक्सर किसी दूसरी drive पर, जैसे `D:\NTDS\Logs`। तब Juntei को लॉग रीप्ले करने से पहले उन्हें ढूँढना पड़ता है।

domain controller का `SYSTEM` registry hive इन फ़ाइलों की जगह `Services\NTDS\Parameters` के तीन मानों में दर्ज करता है:

| registry मान | किसकी जगह |
|---|---|
| `DSA Database file` | `ntds.dit` |
| `Database log files path` | लॉग फ़ाइलें (`edb.log`, `edb00001.log` आदि) |
| `DSA Working Directory` | checkpoint (`edb.chk`) |

अगर collection में यह hive है और `ntds.dit` उसी जगह से एकत्र किया गया है जो hive बताता है, तो Juntei hive के बताए फ़ोल्डरों में लॉग और checkpoint खोजता है। ये फ़ोल्डर उसी collection की किसी दूसरी drive पर भी हो सकते हैं। Juntei drives को उनके फ़ोल्डर के नाम से पहचानता है: drive letter, जैसे `C` या `D`, या कोई संख्या, जैसे `Volume2` या `Volume-2`। वह कोई फ़ोल्डर तभी इस्तेमाल करता है जब उसमें मौजूद लॉग फ़ाइलें इसी डेटाबेस की हों।

hive न होने पर Juntei `Windows\NTDS` के बगल वाले `Windows\Logs` फ़ोल्डर में भी खोजता है, जहाँ कुछ domain controller अपने लॉग रखते हैं।

## पार्सरों में { #in-the-parsers }

जब डेटाबेस dirty हो और उसके लॉग तथा चेकपॉइंट उसके पास हों, तो `parse-ese bits`, `parse-ese certlog`, `parse-ese ntds`, `parse-ese srum`, `parse-ese ual`,
`parse-ese webcache` और `parse-ese windows-search` डिफ़ॉल्ट रूप से लॉग रीप्ले करते हैं। कंसोल बताता है कि
क्या रीप्ले किया गया:

```text
SRUDB.dat: recovered the dirty database in memory with its transaction logs (SRU.chk and 12 log files): generations 0x7 to 0xC (2026-12-17 06:55:05.642 UTC to 2026-12-17 06:55:05.811 UTC), 3356 log records, 237 page changes redone (1415 already in the file), 61 transactions committed, 0 left open and rolled back.
```

परिणामों का सारांश इस तरह रिकवर किए गए डेटाबेस
(`Recovered with transaction logs (in memory)`) और अब भी dirty डेटाबेस गिनता है।
[`auto-parse`](auto-parse.md) में, `manifest.json` में हर task का रिकॉर्ड dirty डेटाबेस को
`EseLogReplay` में सूचीबद्ध करता है: उपयोग की गई फ़ाइलें, जनरेशन, रिकॉर्ड और ट्रांज़ैक्शन की संख्याएँ, या
रीप्ले अस्वीकार होने का कारण। `--vhdx` या `--e01` के साथ, कॉपी किए गए डेटाबेस के पास मौजूद लॉग स्ट्रीम
फ़ाइलें भी उसके साथ कॉपी की जाती हैं।

`--no-log-replay` dirty डेटाबेस को जैसा है वैसा पढ़ता है, जैसा Juntei के पिछले संस्करण करते थे। केवल फ़ाइल
में क्या है, यह देखने के लिए इसका उपयोग करें, उदाहरण के लिए उसकी तुलना रीप्ले किए गए परिणाम से करने के
लिए।

## रीप्ले कब अस्वीकार होता है { #when-replay-is-refused }

Juntei अनुमान लगाने के बजाय अस्वीकार करता है। तब वह डेटाबेस को जैसा है वैसा पढ़ता है, कारण दिखाता है,
उसे समस्या के रूप में रिपोर्ट करता है और डेटाबेस को dirty छोड़े गए डेटाबेस के रूप में गिनता है। वह तब
अस्वीकार करता है जब:

- कोई लॉग जनरेशन गायब हो, क्षतिग्रस्त हो या किसी अन्य लॉग स्ट्रीम से आई हो (हर जनरेशन को अपने से पहले
  वाली जनरेशन के ठीक बाद आना चाहिए, और उनके निर्माण समय तथा चेकसम मेल खाने चाहिए);
- डेटाबेस को मिले हुए सबसे नए लॉग से भी नई लॉग जनरेशन चाहिए;
- कोई लॉग रिकॉर्ड ऐसे प्रकार का हो जिसे Juntei रीप्ले नहीं करता: डेटाबेस छोटा करना, पेज स्थानांतरित करना,
  स्क्रबिंग या Windows 7 का लॉग फ़ॉर्मेट;
- कोई पेज वैसा न हो जैसा लॉग अपेक्षा करते हैं;
- रीप्ले को 1 GiB से अधिक बदले हुए पेज रखने पड़ें, 50 मिलियन से अधिक लॉग रिकॉर्ड पढ़ने पड़ें या 4 GiB
  से अधिक लॉग पढ़ने पड़ें।

जिस dirty डेटाबेस के पास उसकी अपनी लॉग स्ट्रीम नहीं है, उसे पहले की तरह जैसा है वैसा पढ़ा जाता है और
dirty छोड़े गए डेटाबेस के रूप में गिना जाता है।

## `ese-recover` { #ese-recover }

`juntei ese-recover` dirty डेटाबेस की रिकवर की गई कॉपी लिखता है: उसके लॉग रीप्ले किए हुए और हेडर
Clean Shutdown के रूप में चिह्नित, उन टूल के लिए जो केवल सुसंगत डेटाबेस पढ़ते हैं। डेटाबेस और लॉग केवल
पढ़े जाते हैं, और कॉपी कभी इनमें से कोई फ़ाइल नहीं होती, `-C` के साथ भी नहीं।

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei ese-recover -f <FILE> -o <FILE> [OPTIONS]

Input:
  -f, --file <FILE>  The dirty ESE database (SRUDB.dat, WebCacheV01.dat, Windows.edb, Current.mdb, ntds.dit, ...)
  -l, --logs <DIR>   Override log discovery with this folder (.log/.chk or .jtx/.jcp)

Output:
  -o, --output <FILE>  The recovered copy to write (never one of the inputs, which are only read)
  -C, --clobber        Overwrite the output file

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei ese-recover -f SRUDB.dat -o SRUDB-recovered.dat
juntei ese-recover -f evidence/WebCacheV01.dat -l evidence/WebCache -o WebCacheV01-recovered.dat
```

कंसोल रीप्ले की गई फ़ाइलें, जनरेशन और उनके समय, संख्याएँ, और डेटाबेस तथा कॉपी का SHA-256 सूचीबद्ध करता
है। जो डेटाबेस पहले से ठीक से बंद हुआ हो, वह बिना बदलाव के कॉपी किया जाता है। जब डेटाबेस का कोई लॉग नहीं
मिलता या रीप्ले अस्वीकार हो जाता है, तो `ese-recover` स्टेटस 1 के साथ बाहर निकलता है और कुछ नहीं लिखता।

## `esentutl /r` से तुलना { #comparison-with-esentutl-r }

| | Juntei | `esentutl /r` |
|---|---|---|
| साक्ष्य फ़ाइलें | केवल पढ़ी जाती हैं: रीप्ले मेमोरी में होता है, या `ese-recover` द्वारा नई फ़ाइल में लिखा जाता है | डेटाबेस और लॉग को उसी जगह बदलता है, इसलिए इसे कॉपी पर चलाएँ |
| प्लेटफ़ॉर्म | Linux, macOS और Windows | केवल Windows |
| डेटाबेस संस्करण | Windows 8 और Windows Server 2012 और उसके बाद के लॉग | वे जिन्हें उसका अपना ESE संस्करण समर्थित करता है: पुराना Windows नए डेटाबेस को अस्वीकार कर सकता है |
| गायब या क्षतिग्रस्त लॉग | कारण सहित अस्वीकार; डेटाबेस जैसा है वैसा पढ़ा जाता है | त्रुटि के साथ रुक जाता है |
| खुले छूटे ट्रांज़ैक्शन | रोल बैक किए जाते हैं | रोल बैक किए जाते हैं |
| Windows 7 लॉग | अस्वीकार | उन्हें समर्थित करने वाले Windows संस्करण द्वारा रीप्ले किए जाते हैं |

## सत्यापन { #validation }

रीप्ले Microsoft के Extensible Storage Engine (MIT लाइसेंस) के रिकवरी कोड का पोर्ट है, जो
[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) में है। इससे मिलने वाली हर तालिका,
इंडेक्स और लॉन्ग वैल्यू, Windows 11 के ESE से बनाए गए 19 परिदृश्यों (इन्सर्ट, पेज स्प्लिट, अपडेट, डिलीट
और मर्ज, लॉन्ग वैल्यू, सेकेंडरी इंडेक्स, escrow अपडेट, खुले छूटे ट्रांज़ैक्शन, 4, 8 और 32 KB के पेज और
पुराने डेटाबेस फ़ॉर्मेट) पर और एक वास्तविक सिस्टम से लिए गए dirty Windows 11 `SRUDB.dat` पर, Windows की
अपनी रिकवरी के परिणाम के बराबर है। Windows 7 लॉग अस्वीकार किए जाते हैं, क्योंकि उनका परीक्षण करने के लिए
कोई नमूने उपलब्ध नहीं थे।
