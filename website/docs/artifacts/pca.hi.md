# प्रोग्राम संगतता सहायक लॉग { #program-compatibility-assistant-logs }

## लॉग क्या दर्ज करते हैं { #what-the-logs-record }

Program Compatibility Assistant (PCA) सेवा (`PcaSvc`) programs में compatibility की समस्याओं पर नज़र रखती
है। Windows 11 22H2 से यह तीन text files भी रखती है। `parse-file pca` ये पढ़ता है:

- **`PcaAppLaunchDic.txt`**: हर program के लिए एक line, उसके पूरे path और उस आख़िरी समय के साथ जब program
  launch किया गया (`LastLaunch`)। Program को फिर से चलाने पर उसकी line update हो जाती है। Sygnia के परीक्षणों
  में desktop और अन्य programs की windows (Explorer, किसी browser का downloads page, 7-Zip) से किए गए
  launches दर्ज मिले, RDP के ज़रिए किए गए भी, लेकिन command line से, scheduled task द्वारा या PsExec से
  किए गए launches नहीं।
- **`PcaGeneralDb0.txt` और `PcaGeneralDb1.txt`**: हर compatibility event के लिए एक line, उसके समय, एक record
  type, program के path, फ़ाइल के description, vendor और version, उसके program ID और एक message के साथ।
  Sygnia ने चार record types पहचाने:
  - `0`, ऐसा installer जो installation के दौरान विफल हुआ या बीच में समाप्त कर दिया गया (`InstallerFailed`);
  - `1`, ऐसा driver जिसे Windows ने block किया (`DriverBlocked`), `BlockReasonHvci` जैसे कारण के साथ;
  - `2`, ऐसा program जो non-zero exit code के साथ बंद हुआ (`AbnormalExit`), उस code के साथ;
  - `3`, किसी PCA resolver को किया गया call (`PcaResolve`), उसके नाम और परिणाम के साथ।

<span class="evidence-strength">सर्वोत्तम निष्कर्ष:</span> दर्ज path वाला program दर्ज समय पर launch किया
गया था (`LastLaunch`), या वह चला और दर्ज code के साथ बंद हुआ (`AbnormalExit`)। Launch का समय केवल वह
आख़िरी launch है जिसे launch dictionary ने दर्ज किया। Entries का न होना यह नहीं दिखाता कि कोई program कभी
नहीं चला।

## स्थान और संग्रह { #location-and-collection }

```text
C:\Windows\appcompat\pca\PcaAppLaunchDic.txt
C:\Windows\appcompat\pca\PcaGeneralDb0.txt
C:\Windows\appcompat\pca\PcaGeneralDb1.txt
```

Directory input और `auto-parse` इन files को उनके नामों से खोजते हैं, किसी भी folder में। Windows एक general
database में तब तक लिखता है जब तक वह लगभग 2 MB का नहीं हो जाता, फिर दूसरे को खाली करके उसमें लिखना जारी
रखता है, इसलिए 2 से 4 MB तक के events रखे रहते हैं। पूरा `pca` folder एकत्र करें। Kumade इसे डिफ़ॉल्ट
रूप से एकत्र करता है।

Program Compatibility Assistant का registry data (`Compatibility Assistant\Store`) एक अलग आर्टिफ़ैक्ट है:
[ऐप्लिकेशन संगतता](appcompat.md) देखें।

## विश्लेषक के लिए सावधानियाँ { #analyst-cautions }

- **समय UTC में हैं।** Sygnia ने पाया कि launch dictionary के समय UTC में होते हैं। General databases भी
  उसी clock का उपयोग करते हैं: सार्वजनिक test VM पर MusicBee का आख़िरी launch 16:07:48.304 पर है, और उससे
  बना PCA resolve record 16:07:48.536 पर।
- **केवल कुछ launches दर्ज होते हैं।** Command line, script, service या scheduled task से, या remotely
  शुरू किया गया program कोई launch line नहीं छोड़ता। सार्वजनिक test VM पर FreeFileSync के अपने आख़िरी दर्ज
  launch के बाद भी abnormal exits हैं: वह फिर से ऐसे तरीके से चला जिसे launch dictionary ने दर्ज नहीं किया।
- **Launch line अपना समय खो सकती है।** Windows launch dictionary को ANSI code page (CP-1252) में लिखता है
  और line को उस code page के बाहर के पहले character पर काट देता है, जैसे कोई Cyrillic या Japanese अक्षर।
  अधूरा path `Time` के बिना रखा जाता है, और `Problems` कारण बताता है। Sygnia ने यह भी पाया कि इसके बाद
  Windows उस file में नए programs जोड़ना बंद कर देता है।
- **General databases paths बदल देते हैं।** उनके paths lower case में होते हैं, drive letter हटा दिया जाता
  है, folders को अक्सर `%programfiles%` और `%USERPROFILE%` जैसे variables से बदल दिया जाता है, और user name
  भी बदल दिया जाता है (`%USERNAME%`, या `\users\` के बाद `x` characters)। इन्हें launch dictionary और अन्य
  आर्टिफ़ैक्ट से उनके अंतिम हिस्से के आधार पर मिलाएँ।
- **`ProgramID` Amcache का program ID है।** इसे Amcache के `InventoryApplication` और
  `InventoryApplicationFile` में खोजें।

## Juntei से parse करें { #parse-with-juntei }

```text
Usage: juntei parse-file pca <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find PcaAppLaunchDic.txt and PcaGeneralDb<n>.txt
  -f, --file <FILE>      Parse one file

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file pca -d evidence/ -o pca.csv
juntei parse-file pca -d evidence/ -t jsonl | jq 'select(.EventType == "LastLaunch")'
juntei parse-file pca -f PcaGeneralDb0.txt -o pca-db0.csv
```

CSV डिफ़ॉल्ट फ़ाइल format है। `-t csv`, `-t json` या `-t jsonl` के साथ `-o` न देने पर records stdout पर
लिखे जाते हैं। दोनों में से कोई विकल्प न देने पर केवल सारांश दिखता है: गिनी गई files और records, सबसे हाल
के launches, और सबसे अधिक abnormal exits वाले programs। मौजूदा output को overwrite करने के लिए `-C` जोड़ें।
Output कभी भी किसी input फ़ाइल के ऊपर नहीं लिखा जाता, `-C` के साथ भी नहीं।

Juntei हर line के लिए एक record लिखता है, file के क्रम में। क्षति run को नहीं रोकती। खाली file, या ऐसी file
जिसका नाम तो यही है लेकिन जिसमें इस format की एक भी line नहीं है, report करके छोड़ दी जाती है। बीच में कटी
line, या ऐसी तारीख वाली line जो मौजूद ही नहीं है, अपना record रखती है, और `Problems` बताता है कि क्या
गलत था।

## आउटपुट fields { #output-fields }

| Field | व्याख्या |
|---|---|
| `Time` | लिखा गया समय, UTC के रूप में (RFC 3339, `Z` पर समाप्त), millisecond तक। जब line में कोई valid समय नहीं होता तो खाली। |
| `TimeZone` | `Time` होने पर `UTC`। |
| `Log` | `PcaAppLaunchDic`, `PcaGeneralDb0` या `PcaGeneralDb1`। |
| `EventType` | `LastLaunch`, `InstallerFailed`, `DriverBlocked`, `AbnormalExit`, `PcaResolve`, या किसी अन्य record type के लिए `Other`। |
| `RecordType` | General database का record type, जैसा लिखा गया (`0` से `4`)। अन्य tools इसे run status कहते हैं। |
| `Path` | Program का path, जैसा लिखा गया। |
| `PathUser` | वॉल्यूम की रूट पर `Users` के नीचे का प्रोफ़ाइल फ़ोल्डर। छिपे नाम, नेटवर्क शेयर या किसी अन्य फ़ोल्डर के अंदर इसी नाम के फ़ोल्डर के लिए यह खाली रहता है। केवल पाथ से यह पता नहीं चलता कि प्रोग्राम किसने चलाया। |
| `Description` | फ़ाइल का description, general database से। |
| `Vendor` | फ़ाइल का vendor (company), general database से। |
| `Version` | फ़ाइल का version, general database से। |
| `ProgramID` | Amcache का program ID, general database से। |
| `ExitCode` | Abnormal exit का exit code, message से (`0xc0000005`)। |
| `Message` | General database का message, जैसा लिखा गया। |
| `SourceFile` | पढ़ी गई file, input directory के सापेक्ष, या `-f` के साथ उसका नाम। |
| `Line` | File में line की संख्या। |
| `Problems` | कटी हुई या क्षतिग्रस्त line, invalid text, या non-Unicode path। इसे suppress न करें। |

JSON और JSONL वही fields रखते हैं: `Line` एक संख्या है, `Problems` एक सूची, और खाली values `null` होती हैं।

## Timeline व्यवहार { #timeline-behavior }

`auto-parse` records को `ProcessExecution/PCA.csv` (या `.json`/`.jsonl`) के रूप में सहेजता है और उन्हें
संयुक्त `-j` timeline में जोड़ता है। `-Z` के साथ, समय उस offset में दिखाए जाते हैं। `super-timeline` हर
record के `Time` से एक event बनाता है: `PCA last launch`, `PCA abnormal process exit`,
`PCA installer failed`, `PCA driver blocked` या `PCA resolve called`।

## जाँच की रणनीति { #investigation-strategy }

1. उन folders में, जिनमें उपयोगकर्ता लिख सकता है (`Downloads`, `AppData`, `Temp`), और removable या network
   drives पर मौजूद `LastLaunch` records उनके समय के साथ सूचीबद्ध करें।
2. ऐसे programs खोजें जो अब disk पर मौजूद नहीं हैं: file delete होने के बाद भी launch line बनी रहती है।
3. Crash हुए या रोके गए tools के लिए `AbnormalExit` records पढ़ें, और उन vulnerable drivers के लिए
   `DriverBlocked` records जिन्हें किसी attacker ने load करने की कोशिश की।
4. फ़ाइल के hashes के लिए `ProgramID` को Amcache से join करें, और समयों की तुलना Prefetch, BAM और event
   logs से करें।

## परीक्षित संस्करण { #tested-versions }

परीक्षण ऐसी सार्वजनिक फ़ाइलों का उपयोग करते हैं जिनके परिणाम अन्य tools स्वतंत्र रूप से पढ़ते हैं:

- DFIRArtifactMuseum से Windows 11 Pro 22H2 files, Andrew Rathbun के write-up वाली VM से, जिन्हें उनके
  PCAParser से जाँचा गया: सभी 231 rows, हर field बराबर।
- plaso की test files, जिन्हें plaso के PCA parsers से जाँचा गया।
- Sygnia के research के आधार पर tests के लिए लिखी गई files: एक CP-1252 path, CP-1252 के बाहर के character
  पर कटी एक line, CRLF line endings, हर type का एक general database record, बीच में कटी lines, ऐसी तारीखें
  जो मौजूद नहीं हैं, और एक खाली file।

## अधिक जानकारी { #further-details }

- [ऐप्लिकेशन संगतता](appcompat.md): Program Compatibility Assistant का registry data
- [Amcache](amcache.md): program IDs, hashes के साथ
- [Sygnia: Diving into the new Windows 11 PCA artifact](https://www.sygnia.co/blog/new-windows-11-pca-artifact/)
- [AboutDFIR: New Windows 11 Pro (22H2) Evidence of Execution Artifact](https://aboutdfir.com/new-windows-11-pro-22h2-evidence-of-execution-artifact/)
- [PCAParser](https://github.com/AndrewRathbun/PCAParser)
- [plaso PCA parsers](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/winpca.py)
