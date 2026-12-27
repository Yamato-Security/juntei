# Notepad टैब { #notepad-tabs }

## फ़ाइलें क्या दर्ज करती हैं { #what-the-files-record }

Windows 11 का Notepad, यानी Microsoft Store app, उन्हीं tabs के साथ खुलता है जो पिछली बार बंद होते समय उसमें खुले थे, बिना सहेजे text सहित। यह session वह अपने package folder के दो folders में रखता है:

- **`TabState`**: हर tab के लिए एक `<GUID>.bin` file। File से खोले गए tab में file का path, Notepad के file पढ़ने या सहेजने के समय उसका size और last write time, और उसकी encoding और line endings होती हैं। हर tab में selection, settings (word wrap, right to left, Unicode control characters और, Markdown support वाले versions में, formatting) और text होता है। Notepad के चलते समय हर बदलाव text के बाद एक edit chunk के रूप में जोड़ा जाता है: बदलाव कहाँ से शुरू होता है, कितने characters हटाए गए, और कौन-से characters टाइप या paste किए गए। बंद होते समय Notepad बदला हुआ text पुराने text के ऊपर लिख देता है और chunks हटा देता है। Tab file के बगल में Notepad दो छोटी state files (`<GUID>.0.bin` और `<GUID>.1.bin`) रख सकता है, जिनमें उस tab का नया selection और settings होते हैं।
- **`WindowState`**: हर window के लिए दो copies, `<GUID>.0.bin` और `<GUID>.1.bin`। हर copy में window के tabs उनकी IDs से क्रम में, active tab, और window की position और size दर्ज होते हैं। Notepad copies को बारी-बारी से लिखता है, इसलिए पुरानी copy एक बदलाव पीछे रहती है और उसमें अभी-अभी बंद किया गया tab अब भी हो सकता है।

Notepad बिना सहेजा text कहीं और नहीं रखता: untitled tab में टाइप किया गया note, या किसी file में किए गए ऐसे बदलाव जो कभी सहेजे नहीं गए, केवल इन्हीं files में होते हैं। Files का हर हिस्सा एक CRC32 checksum पर समाप्त होता है।

<span class="evidence-strength">सर्वोत्तम निष्कर्ष:</span> जब Notepad ने आख़िरी बार अपना session लिखा, तब इस उपयोगकर्ता के Notepad में ये tabs इसी text के साथ खुले थे, और ये files उसमें खुली थीं। Files यह नहीं बतातीं कि कोई tab कब खोला गया या text कब टाइप किया गया।

## स्थान और संग्रह { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\Packages\Microsoft.WindowsNotepad_8wekyb3d8bbwe\LocalState\TabState\
C:\Users\<user>\AppData\Local\Packages\Microsoft.WindowsNotepad_8wekyb3d8bbwe\LocalState\WindowState\
```

हर profile के लिए दोनों folders एकत्र करें। Directory input और `auto-parse`, `TabState` या `WindowState` नाम के folder में GUID के नाम वाली हर file (`<GUID>.bin`, `<GUID>.0.bin` और `<GUID>.1.bin`) पढ़ते हैं, और एक ही `LocalState` folder के नीचे के दोनों folders को साथ पढ़ते हैं। उपयोगकर्ता वह profile folder है जिसमें package folder है।

Tab बंद करने पर Notepad उसकी files हटा देता है, बिना सहेजे text को सहेजने के बारे में पूछने के बाद। बंद किए गए tab की file `$MFT`, USN Journal या unallocated space में deleted file के रूप में बची रह सकती है, और पुरानी WindowState copy में उसका नाम अब भी हो सकता है। Notepad की settings package की `Settings\settings.dat` में होती हैं, जिसे यह command नहीं पढ़ता। Windows 10 और उससे पहले का classic Notepad कोई session नहीं रखता, और Notepad++ जैसे दूसरे editors अपना session कहीं और रखते हैं।

## विश्लेषक के लिए सावधानियाँ { #analyst-cautions }

- **केवल आख़िरी session।** सहेजा गया, छोड़ा गया या बंद किया गया text इन files में नहीं रहता, और न ही वे edits जिन्हें Notepad ने पिछली बार बंद होते समय text में लिख दिया। Tests में edit chunks files में केवल तब मिले जब Notepad चल रहा था, इसलिए चालू computer से एकत्र की गई files में वे हो सकते हैं। Juntei उन्हें replay करता है, इसलिए `Text` वही है जो tab में दिख रहा था।
- **बिना बदलाव वाली सहेजी गई file के tab में कोई text नहीं होता।** Notepad के हाल के versions ऐसे tab के लिए कोई text, size या time नहीं रखते: text file में ही है। 2024 के versions text और file का SHA-256 भी रखते थे। बिना सहेजे बदलावों वाले tab में `Text` में बदलाव होते हैं, और disk पर मौजूद file अलग हो सकती है।
- **`FileModified` file का समय है, उपयोगकर्ता का नहीं।** यह file का वह last write time है जो Notepad के उसे पढ़ने या आख़िरी बार सहेजने के समय था, 100 nanoseconds तक; Notepad इसे यह पहचानने के लिए रखता है कि disk पर file बदल गई है। हाल के versions इसे केवल तब रखते हैं जब tab में बिना सहेजे बदलाव हों। अगर file का `$MFT` last write time अलग है, तो file Notepad के पढ़ने के बाद बदली है।
- **हटाया गया text एक reconstruction है।** `DeletedText` edit chunks द्वारा हटाए गए characters को क्रम से सूचीबद्ध करता है: लगातार कई बार Backspace या Delete दबाना एक entry है, और select करके जिस text के ऊपर टाइप किया गया वह दूसरी entry है। इसमें हर typo शामिल होता है, और यह केवल Notepad के पिछली बार बंद होने के बाद के edits को कवर करता है। Markdown tabs में edit chunks नहीं होते: Notepad उनका पूरा text फिर से लिखता है।
- **Line breaks और positions।** Notepad tab के भीतर line breaks को CR के रूप में रखता है; Juntei उन्हें LF के रूप में दिखाता है। File की अपनी line endings `LineEndings` में हैं। Selections UTF-16 code units में गिने जाते हैं, और line break एक unit गिना जाता है। Tests में, जिस file में line breaks केवल CR थे, उसका `LineEndings` CRLF था।
- **Window एक बदलाव पीछे हो सकती है।** Current WindowState copy वह नई copy है जो पूरी है और अपनी CRC32 check पास करती है। जिस tab को कोई window सूचीबद्ध नहीं करती, उसकी कोई position नहीं होती; जाँचें कि सभी WindowState files एकत्र की गईं या नहीं।
- **क्षति होने पर भी जो पढ़ा जा सके वह रखा जाता है।** जो tab file बीच में कटी हो या CRC32 check में fail हो, उसमें क्षति से पहले पढ़ी गई values रखी जाती हैं, और `Problems` बताता है कि क्या गड़बड़ है। क्षतिग्रस्त edit chunk जैसा पढ़ा गया वैसा ही लागू किया जाता है। ऐसे text को दूसरे sources से मिलाकर जाँचें।
- **उपयोगकर्ता folder से आता है।** Profile के package folder से बाहर की copy का कोई उपयोगकर्ता नहीं होता।

## Juntei से parse करें { #parse-with-juntei }

```text
Usage: juntei parse-file notepad-tabs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Notepad's TabState and WindowState folders
  -f, --file <FILE>      Parse one tab or WindowState file and the files of the same tab or window

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file notepad-tabs -d evidence/ -o notepad-tabs.csv
juntei parse-file notepad-tabs -d evidence/ -t jsonl | jq 'select(.TabStatus == "Unsaved" or .TabStatus == "Modified")'
juntei parse-file notepad-tabs -f LocalState/TabState/a5fe7595-b7c3-4a7a-9c86-a14c41a5812d.bin -t json
```

CSV डिफ़ॉल्ट फ़ाइल format है। `-t csv`, `-t json` या `-t jsonl` के साथ `-o` न देने पर records stdout पर लिखे जाते हैं। दोनों में से कोई विकल्प न देने पर केवल सारांश दिखता है: उपयोगकर्ता के अनुसार Notepad folders, type और status के अनुसार tabs, WindowState files, और बिना सहेजे text वाला हर tab, उसके text की शुरुआत और बिना सहेजे edits की संख्या के साथ। मौजूदा output को overwrite करने के लिए `-C` जोड़ें। Output कभी भी किसी input फ़ाइल के ऊपर नहीं लिखा जाता, `-C` के साथ भी नहीं।

`-f` के साथ Juntei उसी folder में उसी tab की files (या उसी window की दूसरी copy) भी पढ़ता है, इसलिए tab file के साथ उसकी state files, और state file के साथ उसकी tab file भी पढ़ी जाती है। दूसरे नाम वाली file, जैसे export की गई copy, उसकी सामग्री से पहचानी जाती है। 128 MiB से बड़ी files नहीं पढ़ी जातीं। क्षति run को नहीं रोकती: जो file Notepad की नहीं है या खाली है, उसे न पढ़ी गई file के रूप में सूचीबद्ध किया जाता है, और बाकी सब में जो पढ़ा जा सका वह रखा जाता है।

## आउटपुट fields { #output-fields }

हर tab file (या tab file के बिना state file) एक `Tab` row है, और हर WindowState copy एक `Window` row। Tab rows अपनी window के tab क्रम में आती हैं; Window rows उनके बाद आती हैं, current copy पहले।

| Field | व्याख्या |
|---|---|
| `RecordType` | `Tab` या `Window`। |
| `User`, `UserSource` | वह profile जिसमें folders हैं, और `ProfilePath`। Profile से बाहर की copy के लिए खाली। |
| `TabID` | Tab का GUID, उसकी file के नाम से। |
| `TabType` | `File` (file से खोला गया या file में सहेजा गया) या `Untitled`। Tab file के बिना state file के लिए खाली। |
| `TabStatus` | `Saved` (ऐसा file tab जिसमें कोई बिना सहेजा बदलाव नहीं है), `Modified` (बिना सहेजे बदलावों वाला file tab), `Unsaved` (text वाला untitled tab) या `Empty` (बिना text वाला untitled tab)। अगर file Notepad के unsaved flag से पहले ही कट जाती है तो खाली। |
| `FilePath` | `File` tab की file, जैसी Notepad ने लिखी। |
| `FileModified` | Notepad के file पढ़ने या सहेजने के समय उसका last write time, UTC में। ऊपर दी गई सावधानियाँ देखें। |
| `SavedFileSize` | Notepad के file पढ़ने या सहेजने के समय उसका size, bytes में। अगर Notepad ने size और time नहीं रखा तो खाली। |
| `FileSHA256` | File का SHA-256, 2024 के versions में; हाल के versions यह नहीं रखते। |
| `Encoding` | `ANSI`, `UTF-16LE`, `UTF-16BE`, `UTF-8 with BOM` या `UTF-8`। |
| `LineEndings` | `CRLF`, `CR` या `LF`, जैसा Notepad ने file के लिए दर्ज किया। |
| `Text` | Tab का text, बिना सहेजे edits replay करके और line breaks को LF बनाकर। ऐसे saved file tab के लिए खाली जिसमें कोई text नहीं है। |
| `UnsavedChunks` | Text के बाद के edit chunks की संख्या: Notepad के पिछली बार बंद होने के बाद के edits। |
| `DeletedText` | Edit chunks द्वारा हटाया गया text, लगातार deletions के हर क्रम के लिए एक entry, अधिकतम 65,536 characters। |
| `SelectionStart`, `SelectionEnd` | Selection या cursor की position, UTF-16 code units में। |
| `WordWrap`, `RightToLeft`, `ShowUnicode` | Tab की word wrap, right-to-left reading order और Unicode control characters settings। |
| `Formatting` | `Unformatted`, `Markdown` या `Markdown syntax`, Markdown support वाले versions में। |
| `Options` | Settings के बाद के option bytes, hexadecimal में, जैसे संग्रहीत हैं। |
| `WindowID` | Window का GUID: Tab row पर, वह window जिसकी current copy इस tab को सूचीबद्ध करती है। |
| `TabPosition`, `IsActiveTab` | उस window में tab का स्थान, 1 से, और क्या वह active tab था। |
| `TabCount`, `TabOrder` | Window row पर: window कितने tabs सूचीबद्ध करती है, और क्रम से उनकी IDs। |
| `ActiveTabID`, `ActiveTabPosition` | Active tab, और 1 से उसका स्थान। |
| `MissingTabFiles` | वे tabs जिन्हें window सूचीबद्ध करती है लेकिन उसके साथ पढ़े गए `TabState` folder में जिनकी tab file नहीं है, जैसे पुरानी copy लिखे जाने के बाद बंद किया गया tab। |
| `WindowLeft`, `WindowTop`, `WindowRight`, `WindowBottom`, `WindowWidth`, `WindowHeight` | Window की position और size, pixels में, जैसे संग्रहीत हैं। Maximized window -8 जैसी negative values से शुरू हो सकती है। |
| `Sequence` | State file या WindowState copy का sequence number: सबसे बड़ा सबसे नया है। |
| `IsCurrent` | क्या यह WindowState copy वही है जिससे tabs की जगह तय की जाती है। |
| `SlackBytes` | WindowState copy के checksum के बाद के bytes। Notepad files को छोटा नहीं करता, इसलिए उनमें पुरानी tab lists के हिस्से हो सकते हैं; Juntei इन bytes को गिनता है, decode नहीं करता। |
| `SourceFile` | Tab file, state file या WindowState copy, input directory के सापेक्ष। |
| `StateFile` | वह state file जिसका selection और settings दिखाए गए हैं। जब वे tab file से आते हैं तो खाली। |
| `Problems` | Fail हुई CRC32 checks, कटी हुई files और edit chunks, सीमा से बाहर की values, tab file के किसी दूसरे version की state files, और window द्वारा सूचीबद्ध ऐसे tabs जिनकी कोई file नहीं है। इसे suppress न करें। |

JSON और JSONL वही fields रखते हैं: counts, positions और window values संख्याएँ हैं, settings `true` या `false` हैं, `DeletedText`, `TabOrder`, `MissingTabFiles` और `Problems` सूचियाँ हैं, और खाली values `null` होती हैं।

## Timeline व्यवहार { #timeline-behavior }

`auto-parse` records को `FileAndFolderOpening/NotepadTabs.csv` (या `.json`/`.jsonl`) के रूप में सहेजता है और उन्हें संयुक्त `-j` timeline में जोड़ता है। `super-timeline` हर tab के `FileModified` से एक event बनाता है, `Notepad tab stored file modification`, जिसमें `FilePath` path के रूप में और उपयोगकर्ता होता है। Tab files खुद कब लिखी गईं, यह इस command से नहीं, `$MFT` ([`parse-ntfs mft`](mft.md)) से पता चलता है।

## जाँच की रणनीति { #investigation-strategy }

1. सारांश पढ़ें: बिना सहेजे text वाले tabs और हर tab के text की शुरुआत उपयोगकर्ता के अनुसार सूचीबद्ध होती है।
2. `Unsaved` और `Modified` tabs का `Text` पढ़ें, फिर `DeletedText` पढ़ें कि Notepad के पिछली बार बंद होने के बाद क्या हटाया गया।
3. `FilePath` को उन files की सूची के रूप में उपयोग करें जो उपयोगकर्ता ने Notepad में खोल रखी थीं, और उसकी तुलना [Jump Lists](jump-lists.md), [LNK शॉर्टकट](lnk.md), [RecentDocs](recentdocs.md) और `$MFT` से करें। `FileModified` की तुलना file के अपने times से करें।
4. हाल ही में बंद किए गए tab के लिए पुरानी WindowState copy और `MissingTabFiles` देखें, और deleted `TabState` files तथा Notepad के files लिखने के times के लिए `$MFT` और USN Journal देखें।

## परीक्षित संस्करण { #tested-versions }

Tests एक lab VM में Windows 11 (build 26300) पर Notepad 11.2609 द्वारा लिखी गई files का उपयोग करते हैं: हर encoding में CRLF और LF line endings वाले file tabs, सहेजे गए और बिना सहेजे बदले गए; Backspace और Delete edits और एक Japanese line वाला untitled tab; बिना सहेजे बंद किया गया tab; एक Markdown tab और एक दूसरी window। ये files Notepad के चलते समय और उसके बंद होने के बाद copy की गईं। सार्वजनिक test files Notepad 11.2504 (ogmini की Notepad-State-Library), right-to-left Arabic text वाले 2024 के versions और Markdown वाले build 26200 (AbdulRhman Alfaifi का notepad_parser) को कवर करती हैं। Synthetic और क्षतिग्रस्त files बाकी को कवर करती हैं। एक स्वतंत्र Python reader और notepad_parser वही values देते हैं। [पार्सर सत्यापन](../resources/validation.md#notepad-tabs) देखें।

## अधिक जानकारी { #further-details }

- [ogmini की Notepad-State-Library](https://github.com/ogmini/Notepad-State-Library) और [Windows Notepad पर blog posts](https://ogmini.github.io/tags.html#Windows-Notepad)
- [AbdulRhman Alfaifi: Exploring Windows Artifacts: Notepad Files](https://u0041.co/posts/articals/exploring-windows-artifacts-notepad-files/) और [notepad_parser](https://github.com/AbdulRhmanAlfaifi/notepad_parser)
- [Jump Lists](jump-lists.md) और [LNK शॉर्टकट](lnk.md): उपयोगकर्ता द्वारा खोली गई files के दूसरे निशान
- [$MFT](mft.md): tab files के अपने times और deleted tab files
