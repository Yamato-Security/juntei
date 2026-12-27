# थंबनेल कैश { #thumbnail-cache }

## Thumbnail cache क्या दर्ज करता है { #what-the-thumbnail-cache-records }

Explorer pictures, videos, documents, फ़ोल्डरों और दूसरी फ़ाइलों के जो thumbnails दिखाता है, उन्हें हर
उपयोगकर्ता की profile में एक cache में सहेजता है, ताकि उसे वे दोबारा न बनाने पड़ें। Open और Save As dialogs,
और shell से thumbnails माँगने वाले दूसरे programs भी इसी cache का उपयोग करते हैं। हर thumbnail उसी image के
रूप में रखा जाता है जो Windows ने बनाई थी (BMP, JPEG या PNG), एक 64-bit cache ID के अंतर्गत। Windows Search
हर indexed फ़ाइल के लिए यही ID रखता है (`System.ThumbnailCacheId`), जिससे thumbnail अपनी फ़ाइल के path से
जुड़ जाता है।

फ़ाइल के delete या move होने के बाद, या उसे रखने वाली drive हटा दिए जाने के बाद भी thumbnail cache में बना
रहता है, जब तक cache साफ़ नहीं किया जाता (उदाहरण के लिए Disk Cleanup के *Thumbnails* विकल्प से) या Windows
उसे फिर से नहीं बनाता। यह दिखाता है कि thumbnail बनते समय फ़ाइल कैसी दिखती थी।

| Windows | Format version | Cache फ़ाइलें |
|---|---|---|
| Windows Vista | 20 | `thumbcache_32.db`, `_96`, `_256`, `_1024`, `_sr` |
| Windows 7 | 21 | Windows Vista जैसी ही |
| Windows 8 | 30 | `thumbcache_16.db`, `_32`, `_48`, `_96`, `_256`, `_1024`, `_sr`, `_wide`, `_exif` |
| Windows 8.1 | 31 | Windows 8 वाली, साथ में `_1600` और `_wide_alternate` |
| Windows 10 और 11 | 32 | `thumbcache_16.db`, `_32`, `_48`, `_96`, `_256`, `_768`, `_1280`, `_1920`, `_2560`, `_sr`, `_wide`, `_exif`, `_wide_alternate`, `_custom_stream` |

संख्या उस फ़ाइल के thumbnails का सबसे बड़ा आकार है: उनकी लंबी भुजा अधिकतम उतने pixels की होती है।
Microsoft यह document नहीं करता कि `sr`, `wide`, `exif`, `wide_alternate` और `custom_stream` में क्या रहता
है। हर version में `thumbcache_idx.db` भी होती है, एक index जो हर cache ID के लिए हर cache फ़ाइल में entry
का offset बताता है। Windows Vista का index उस फ़ाइल का last modification time भी रखता है जिससे हर thumbnail
बना था। उसी फ़ोल्डर की `iconcache_*.db` फ़ाइलों में icons होते हैं, thumbnails नहीं, और Juntei उन्हें नहीं
पढ़ता।

<span class="evidence-strength">सर्वोत्तम निष्कर्ष:</span> उपयोगकर्ता के रूप में चल रहे किसी program ने,
आमतौर पर Explorer ने, किसी ऐसी फ़ाइल या फ़ोल्डर का thumbnail माँगा जिसमें उस समय यही सामग्री थी। Cache न यह
दर्ज करता है कि ऐसा कब हुआ, न ही ज़्यादातर entries के लिए यह कि फ़ाइल कहाँ थी: path Windows Search index से
मिल सकता है।

## स्थान और संग्रह { #locations-and-collection }

```text
%LOCALAPPDATA%\Microsoft\Windows\Explorer\thumbcache_*.db       the cache files
%LOCALAPPDATA%\Microsoft\Windows\Explorer\thumbcache_idx.db     the index
```

हर profile का पूरा `Explorer` फ़ोल्डर एकत्र करें, volume shadow copies से भी: किसी पुरानी copy में ऐसे
thumbnails हो सकते हैं जो मौजूदा फ़ाइलों में अब नहीं हैं। Thumbnails को paths से जोड़ने के लिए उसके साथ
Windows Search index (`Windows.edb`, या Windows 11 22H2 और बाद के संस्करणों में `Windows.db`) भी एकत्र करें।
उपयोगकर्ता के sign in रहते समय Explorer इन फ़ाइलों में लिखता है।

## विश्लेषक के लिए सावधानियाँ { #analyst-cautions }

- Caches में कोई समय नहीं होता। केवल Windows Vista के index में एक समय है, source फ़ाइल का last
  modification time (`FileModified`), जो न thumbnail बनने का समय है, न उसके दिखाए जाने का। Cache फ़ाइलों के
  `$MFT` और USN Journal records दिखाते हैं कि वे कब बदलीं।
- Cache ID किसी फ़ाइल की पहचान है, किसी image की नहीं: Windows किसी फ़ाइल के सभी thumbnails को, हर आकार में
  एक, एक ही ID देता है। यह image का hash नहीं है। Windows Search इसे indexed फ़ाइल के लिए रखता है, इसलिए किसी
  ऐसी फ़ाइल के thumbnail को, जो कभी index नहीं हुई, इस तरीके से किसी path से नहीं जोड़ा जा सकता।
- `Identifier` आमतौर पर lowercase hexadecimal में cache ID होता है, शुरुआती शून्यों के बिना। कुछ items के
  लिए Windows कुछ और लिखता है: कोई drive (`C:\`), किसी shell folder का class identifier
  (`::{645FF040-5081-101B-9F08-00AA002F954E}` रीसायकल बिन है), या volume का label, उसका serial number और
  फ़ाइल का NTFS file reference number, hexadecimal में और `?` से अलग किए हुए (`?180b1e67?1000000006353` ऐसे
  volume पर, जिसका कोई label नहीं है और जिसका serial number 180B-1E67 है, sequence number 1 वाली MFT entry
  0x6353 है)। Yogesh Khatri ने पाया कि Windows 8 और बाद के संस्करण removable drives और network shares पर
  मौजूद फ़ाइलों के लिए, और कुछ deleted फ़ाइलों के लिए, फ़ाइल का नाम या UNC path भी लिख सकते हैं। Windows
  Search में कुछ न होने पर भी ये identifiers सुराग हैं।
- `HeaderChecksum` और `DataChecksum` वे CRC-64 checksums हैं जो Windows ने लिखे। `invalid` का मतलब है कि
  Windows के लिखने के बाद entry क्षतिग्रस्त हुई या बदली गई। 1,024 bytes से लंबे data के लिए Windows का
  checksum केवल पहले 1,024 bytes और उनके बाद हर 400 bytes में से 4 bytes को cover करता है, इसलिए `valid` यह
  साबित नहीं करता कि कोई भी byte नहीं बदला। `SHA256` पूरी image को cover करता है।
- `Width` और `Height` image से ही आते हैं; Windows 8 से, `StoredWidth` और `StoredHeight` वह हैं जो entry का
  header बताता है। Windows द्वारा लिखे गए जिन caches का परीक्षण हुआ, उन सभी में ये एक जैसे हैं।
- `InIndex` तब `false` होता है जब index entry की ओर point नहीं करता: उदाहरण के लिए फ़ाइल में बची किसी
  thumbnail की पुरानी copy, या cache फ़ाइल से अलग समय पर copy किया गया index। `Cache` के बिना वाली row एक
  index entry है जिसकी cache entries पढ़ी नहीं गईं: cache फ़ाइलें एकत्र नहीं की गईं, या उनमें अब वह thumbnail
  नहीं है।
- Carved entries (`Carved` का मान `true`) किसी cache फ़ाइल के free space में या क्षति के बाद मिली थीं: ऐसे
  thumbnails जिन्हें Windows अब उपयोग नहीं करता। Windows द्वारा लिखे गए जिन caches का परीक्षण हुआ, उनमें से
  किसी में भी ऐसी entry नहीं थी।
- Windows 8.1 और बाद के संस्करण ऐसे `IndexFlags` values लिखते हैं जिनमें अक्सर source image का आकार होता है
  (900 × 600 की picture के लिए `0x0000000000384258`), लेकिन इस पर भरोसा नहीं किया जा सकता। Juntei उन्हें
  जैसे लिखे गए वैसे ही दिखाता है।

## Juntei से parse करें { #parse-with-juntei }

```text
Usage: juntei parse-file thumbcache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find thumbcache_*.db files
  -f, --file <FILE>      Parse one cache file (with the thumbcache_idx.db beside it) or an index

Output:
  -o, --output <FILE>       Save one record per entry
  -t, --output-type <TYPE>  csv, json, or jsonl
  -x, --extract <DIR>       Save each cached image, a folder per cache file
  -C, --clobber             Overwrite existing output and images
```

```bash
juntei parse-file thumbcache -d evidence/ -o thumbcache.csv --extract thumbnails/
juntei parse-file thumbcache -f Explorer/thumbcache_256.db -t jsonl
juntei parse-file thumbcache -d evidence/ -t jsonl | jq 'select((.Identifier // "") | test("[?:]"))'
```

CSV डिफ़ॉल्ट फ़ाइल format है। `-t csv`, `-t json` या `-t jsonl` के साथ `-o` न देने पर records stdout पर
लिखे जाते हैं। दोनों में से कोई विकल्प न देने पर केवल सारांश दिखता है: पढ़ी गई cache फ़ाइलें और indexes,
image data वाली और carved entries, बिना cache entry वाली index entries, checksum mismatch वाली entries, और
उपयोगकर्ता के अनुसार entries। Output कभी भी किसी input फ़ाइल के ऊपर नहीं लिखा जाता, `-C` के साथ भी नहीं।

`-d` के साथ, Juntei `thumbcache_*.db` नाम वाली फ़ाइलें फ़ोल्डर-दर-फ़ोल्डर पढ़ता है और हर फ़ोल्डर की cache
फ़ाइलों को उसी फ़ोल्डर की `thumbcache_idx.db` से मिलाता है। Thumbnail cache के नाम वाली कोई फ़ाइल, जो असल में
thumbnail cache नहीं है, summary में गिनी जाती है और छोड़ दी जाती है। `-f` के साथ, Juntei फ़ाइल को पढ़ता है,
उसका नाम चाहे जो हो, और cache फ़ाइल को उसके बगल वाली `thumbcache_idx.db` के साथ पढ़ा जाता है, अगर वह मौजूद
हो।

क्षति run को नहीं रोकती। Juntei पहली entry से शुरू करके entries का पीछा करता है; जहाँ किसी entry का पीछा नहीं
किया जा सकता, वहाँ वह फ़ाइल के बाकी हिस्से में ऐसी entries खोजता है जिनका header checksum मेल खाता हो, और
free space को भी इसी तरह खोजता है। जो entry अधूरी कटी हो, फ़ाइल में मौजूद bytes से ज़्यादा bytes का दावा करती
हो, या जिसका identifier या image entry के अंत से आगे जाता हो, वह जितना पढ़ा जा सका उतना रखती है, और
`Problems` बताता है कि क्या गलत था। 4 GiB से बड़ी cache फ़ाइलें, 64 MiB से बड़े indexes और Windows 8 के
pre-release caches (versions 26 और 28) नहीं पढ़े जाते।

### इमेज { #images }

`--extract` image data वाली हर cache फ़ाइल के लिए एक फ़ोल्डर बनाता है, `<DIR>/<user>/<cache file>/`, या जब
path में किसी उपयोगकर्ता का नाम न हो तो `<DIR>/<cache file>/`। जब दो cache फ़ाइलों के लिए एक ही फ़ोल्डर बनता,
जैसे कोई cache फ़ाइल और volume shadow copy से ली गई उसकी copy, तो दूसरे फ़ोल्डर के नाम में एक संख्या जोड़ी
जाती है (`thumbcache_256.db_2`)। हर image वैसे ही सहेजी जाती है जैसे Windows ने उसे रखा था, और उसका नाम उसकी
cache फ़ाइल और `EntryIndex` के आधार पर रखा जाता है: `thumbcache_256.db_0007.jpg`, type के अनुसार `.bmp`,
`.jpg` या `.png` के साथ, या `.bin` के साथ जब data ऐसी image न हो जिसे Juntei पहचानता है। बिना data वाली
entries के लिए कुछ नहीं सहेजा जाता। पहले से मौजूद image `-C` के बिना नहीं बदली जाती, और उसकी entry का
`Problems` यह बताता है। Cache फ़ाइलें स्वयं कभी नहीं बदली जातीं, `-C` के साथ भी नहीं।

## आउटपुट fields { #output-fields }

| Field | अर्थ |
|---|---|
| `SourceFile` | Cache फ़ाइल, या बिना cache entry वाली index entry के लिए `thumbcache_idx.db`, input directory के सापेक्ष (`-f` के साथ उसका नाम)। |
| `User` | वह उपयोगकर्ता जिसके profile फ़ोल्डर में फ़ाइल है, उसके path से। |
| `Cache` | वह cache जिसमें entry है, फ़ाइल के header से: `16` से `2560` तक, `sr`, `wide`, `exif`, `wide_alternate` या `custom_stream` (ऐसे type के लिए `type 14` जिसका नाम वह version नहीं बताता)। Index entry के लिए खाली। |
| `EntryIndex` | फ़ाइल में entry की संख्या, फ़ाइल के क्रम में 0 से गिनी गई, जैसी उसकी image के नाम में है। |
| `CacheID` | Cache ID, 16 hexadecimal अंक। देखें [Thumbnail को उसकी फ़ाइल से जोड़ें](#link-a-thumbnail-to-its-file)। |
| `Identifier` | Entry की identifier string। ऊपर दी गई सावधानियाँ देखें। |
| `ImageType` | Data के signature से `BMP`, `JPEG` या `PNG`, या `unknown`। Entry में data न होने पर खाली। |
| `Width`, `Height` | Image का आकार pixels में, उसके header से। |
| `DataSize` | Image data का आकार bytes में, जैसा entry का header बताता है। बिना thumbnail वाली entry के लिए 0। |
| `SHA256` | Image data का SHA-256। |
| `ImageFile` | `--extract` के साथ: सहेजी गई image। |
| `FileModified` | Windows Vista: उस फ़ाइल का last modification time जिससे thumbnail बना था, index से (UTC)। |
| `InIndex` | `true` जब index इस entry की ओर point करता है, `false` जब नहीं करता, और खाली जब cache फ़ाइल के बगल में उसी version का कोई index नहीं पढ़ा गया। |
| `IndexCaches` | वे caches जिनके नाम index इस cache ID के लिए बताता है, `; ` से जोड़े गए। |
| `IndexFlags` | Cache ID की index entry के flags, जैसे लिखे गए वैसे hexadecimal में। |
| `HeaderChecksum`, `DataChecksum` | `valid` या `invalid`: entry के CRC-64 checksums मेल खाते हैं या नहीं। Data न पढ़ा जा सके तो `DataChecksum` खाली रहता है। |
| `Extension` | Windows Vista: entry में रखा file extension। |
| `StoredWidth`, `StoredHeight` | Windows 8 और बाद के संस्करण: entry के header में thumbnail का आकार। |
| `FormatVersion`, `WrittenBy` | Format version और उसे लिखने वाले Windows versions: `Windows Vista`, `Windows 7`, `Windows 8`, `Windows 8.1` या `Windows 10 or 11`। |
| `Offset` | Cache फ़ाइल में entry कहाँ से शुरू होती है, या index में index entry कहाँ से। |
| `Carved` | Free space में या क्षति के बाद मिली entry के लिए `true`। |
| `Problems` | क्षति: अधूरी कटी entry, अपनी entry से आगे जाने वाला identifier या image, ऐसे आकार जो किसी entry के नहीं हो सकते, ऐसी image जिसे सहेजा नहीं जा सका, ऐसी index entry जो किसी ऐसे offset की ओर point करती है जहाँ cache फ़ाइल में उसके cache ID वाली कोई entry नहीं है। इसे suppress न करें। |

JSON और JSONL में यही fields होते हैं: numbers और booleans typed होते हैं, जो values किसी entry में नहीं हैं
उनके लिए `null` होता है, और `IndexCaches` और `Problems` lists होती हैं। किसी एक entry से बाहर की क्षति, जैसे
अंतिम entry के बाद का data या ऐसा index जिसका header उसमें मौजूद entries से ज़्यादा entries गिनता है, run के
messages में बताई जाती है।

## Thumbnail को उसकी फ़ाइल से जोड़ें { #link-a-thumbnail-to-its-file }

Windows Search index हर item की properties में `System_ThumbnailCacheId` रखता है: CSV output में
`OtherProperties` में, और JSON और JSONL में `Properties` में। `parse-ese windows-search` (`Windows.edb`) और
`parse-sqlite windows-search` (Windows 11 22H2 और बाद के संस्करणों का `Windows.db`) दोनों इसे decimal संख्या
के रूप में दिखाते हैं; 16 अंकों वाले hexadecimal में लिखने पर यही `CacheID` है। यह script हर उस indexed item
का path print करती है जिसका thumbnail है, साथ में वह cache भी जिसमें thumbnail रखा है:

```bash
juntei parse-file thumbcache -d evidence/ -t jsonl > thumbcache.jsonl
juntei parse-ese windows-search -d evidence/ -t jsonl > search.jsonl
python3 link-thumbnails.py thumbcache.jsonl search.jsonl
```

```python
import json, sys

thumbs = {}
for line in open(sys.argv[1], encoding="utf-8"):
    row = json.loads(line)
    thumbs.setdefault(row["CacheID"], []).append(row)

for line in open(sys.argv[2], encoding="utf-8"):
    item = json.loads(line)
    for prop in item.get("Properties") or []:
        if prop["Name"] == "System_ThumbnailCacheId" and isinstance(prop["Value"], int):
            cache_id = f"{prop['Value']:016X}"
            for row in thumbs.get(cache_id, []):
                print(item["ItemPath"], cache_id, row["Cache"], row["SourceFile"], sep="\t")
```

जिस thumbnail का cache ID index में नहीं है, उसे फिर भी volume shadow copy से मिली index की किसी पुरानी copy
से, उसके `Identifier` से, या आँखों से देखकर मिलाया जा सकता है।

## Timeline व्यवहार { #timeline-behavior }

`auto-parse` entries को `FileExistence/Thumbcache.csv` (या `.json`/`.jsonl`) के रूप में सहेजता है और उन्हें
संयुक्त `-j` timeline में जोड़ता है। यह images नहीं सहेजता: उनके लिए एकत्र किए गए फ़ोल्डरों पर
`parse-file thumbcache --extract` चलाएँ। Disk images से cache फ़ाइलें और indexes कॉपी किए जाते हैं। `-Z`
Windows Vista के `FileModified` times को अपने offset पर दिखाता है।

`super-timeline` हर Windows Vista `FileModified` time से एक event बनाता है,
`Thumbnail source file last modified (Windows Vista thumbnail index)`, जिसमें cache ID, cache और image का
विवरण होता है। Thumbnail रखने वाला हर cache एक row देता है, और इसलिए उसी time वाला एक event भी। Windows 7 और
बाद के संस्करणों के caches में कोई समय नहीं होता, इसलिए `super-timeline` उनसे कोई event नहीं बनाता।

## जाँच की रणनीति { #investigation-strategy }

1. `--extract` से images सहेजें और उन्हें देखें: pictures, documents, folder previews और video frames ऐसी
   सामग्री दिखा सकते हैं जो बाद में delete कर दी गई।
2. ऊपर बताए अनुसार, Windows Search index से cache IDs को paths से जोड़ें। जो entries नहीं जुड़तीं, उनका
   `Identifier` देखें: drives, volumes, removable media और network paths computer की अपनी disks से बाहर की
   फ़ाइलों की ओर इशारा करते हैं।
3. `SHA256` values की तुलना उपयोगकर्ताओं के बीच, computers के बीच और कहीं और मिली images से करें: दो profiles
   में एक जैसा thumbnail संकेत देता है कि दोनों उपयोगकर्ताओं ने एक ही picture देखी।
4. Thumbnails कब लिखे गए, इसका दायरा सीमित करने के लिए cache फ़ाइलों के `$MFT` times और USN Journal records,
   और volume shadow copies में उनकी copies का उपयोग करें।

## परीक्षित संस्करण { #tested-versions }

Tests में ये उपयोग होते हैं: DFIR Artifact Museum के सार्वजनिक Windows 11 caches और उसी computer का Windows
Search database (cache ID से 7 links); Windows 11 version 26H2 (build 26300) द्वारा एक lab VM पर tests के लिए
बनाई गई images से लिखे गए caches, जिनके cache IDs Windows ने अपने thumbnail API और Windows Search property के
ज़रिए बताए; और क्षतिग्रस्त फ़ाइलों सहित हर format version के synthetic caches। fox-it के dissect.thumbcache के
Windows Vista, 7, 8.1, 10 और 11 के test caches, Greendale specimens के Windows 7 caches और museum के Windows 10
caches भी पढ़े गए और उनकी तुलना की गई, लेकिन वे tests का हिस्सा नहीं हैं। Windows 8 द्वारा लिखा कोई cache
(version 30) उपलब्ध नहीं था: वह version प्रकाशित layout का पालन करता है। देखें
[पार्सर सत्यापन](../resources/validation.md#thumbnail-caches)।

## अधिक जानकारी { #further-details }

- [Windows Search इंडेक्स](windows-search.md): उन फ़ाइलों के paths जिनके ये thumbnails हैं
- [रीसायकल बिन](recycle-bin.md), [$MFT](mft.md) और [USN जर्नल](usn-journal.md): क्या वे फ़ाइलें अब भी मौजूद हैं
- [libwtcdb: Windows Explorer thumbnail cache database format](https://github.com/libyal/libwtcdb/blob/main/documentation/Windows%20Explorer%20Thumbnail%20Cache%20database%20format.asciidoc)
- [Thumbcache Viewer](https://github.com/thumbcacheviewer/thumbcacheviewer)
- [dissect.thumbcache](https://github.com/fox-it/dissect.thumbcache)
- [Velociraptor Artifact Exchange: Windows.Forensics.ThumbCache](https://github.com/Velocidex/velociraptor-docs/blob/master/content/exchange/artifacts/ThumbCache.yaml)
