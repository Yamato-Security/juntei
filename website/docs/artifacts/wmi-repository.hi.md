# WMI रिपॉज़िटरी { #wmi-repository }

**किस घटना पर सहेजा गया कमांड या स्क्रिप्ट चलेगा और वह क्या करेगा?**

Windows Management Instrumentation (WMI) में व्यवस्थापक किसी शर्त के पूरा होने पर कार्रवाई तय कर सकते हैं। उदाहरण के लिए, सेवा की स्थिति बदलने पर लॉग में संदेश दर्ज हो सकता है। रीस्टार्ट के बाद भी सब्सक्रिप्शन रह सकता है। यह सामान्य है या नहीं, तय करने के लिए शर्त, कार्रवाई और खाते को साथ देखें।

**इंडेक्स में सब्सक्रिप्शन मिलने से उसके सक्रिय होने या कभी चलने की पुष्टि नहीं होती।**

## एक ही समय की संगत कॉपी लें { #collection }

एक ही कंप्यूटर के एक ही स्नैपशॉट से डेटा फ़ाइल, इंडेक्स और सभी उपलब्ध मैपिंग फ़ाइलें एक फ़ोल्डर में रखें। कम से कम एक मैपिंग पढ़ने योग्य होनी चाहिए। दूसरे समय का बैकअप अलग पेज दिखा सकता है। रिपॉज़िटरी को दोबारा बनाए बिना कॉपी पर काम करें।

```text
Windows\System32\wbem\Repository\
├── OBJECTS.DATA
├── INDEX.BTR
├── MAPPING1.MAP
├── MAPPING2.MAP
└── MAPPING3.MAP
```

## Juntei से पार्स करें { #parsing }

सभी सबफ़ोल्डर खोजने के लिए `-d` और एक डेटा फ़ाइल के लिए `-f` इस्तेमाल करें। केवल एक ज्ञात होस्ट के डेटा पर `--computer` दें। `-o` के बिना `-t` देने से रिकॉर्ड मानक आउटपुट पर जाते हैं। फ़ाइल का डिफ़ॉल्ट फ़ॉर्मैट CSV है। कई पंक्तियों वाली स्क्रिप्ट के लिए JSONL उपयोगी है।

```bash
juntei parse-file wmi-repository -d evidence/ -o wmi.csv
juntei parse-file wmi-repository -f Repository/OBJECTS.DATA --computer LAB01 -o wmi.jsonl -t jsonl
juntei auto-parse -d evidence/ -o parsed/ -j combined.jsonl
```

`auto-parse` → `parsed/<host>/Persistence/WMIRepository.csv` · `WMIRepository-logs.txt`

## सब्सक्रिप्शन की कड़ियाँ देखें { #subscriptions }

`Binding` वाली पंक्तियों से शुरू करें। एक ही होस्ट और स्रोत फ़ाइल में `FilterRecordID` और `ConsumerRecordID` का मिलान संबंधित `RecordID` से करें। फ़िल्टर बताता है कि क्या देखना है और कंज़्यूमर बताता है कि क्या करना है। जिस नेमस्पेस की निगरानी होती है वह सब्सक्रिप्शन वाले नेमस्पेस से अलग हो सकता है।

```bash
jq -c 'select(.RecordType == "Binding") | {SourceFile, RecordID, FilterRecordID, ConsumerRecordID}' wmi.jsonl
```

`tests/wmi_repository_cli.rs` · `LAB01` · `root\Lab`

| `RecordType` | `RecordID` | फ़ील्ड |
| --- | --- | --- |
| `Binding` | `9.108` | `FilterRecordID = 6.106` · `ConsumerRecordID = 7.107` |
| `Filter` | `6.106` | `EventNamespace = root\Other` · `Query = SELECT * FROM Example` |
| `Consumer` | `7.107` | `Name = Viewer` · `ScriptingEngine = Demo` |

`Resolved` · `Unresolved` · `Ambiguous` · `MissingReference` · `UnsupportedReference`

लक्ष्य गायब, दूरस्थ, अस्पष्ट या असमर्थित होने पर भी मूल संदर्भ बना रहता है। अधूरे संग्रह से लक्ष्य गायब हो सकता है। केवल मिलते-जुलते नामों या अलग कॉपियों के आधार पर रिकॉर्ड न जोड़ें।

निर्माता की जगह व्यवस्थापक समूह दर्ज हो सकता है। निर्माता, कार्रवाई चलाने वाला खाता और लॉग इन उपयोगकर्ता अलग हो सकते हैं।

कार्रवाई की तुलना स्वीकृत सॉफ़्टवेयर सूची से करें। पंजीकरण के लिए WMI Activity लॉग या Sysmon इवेंट 19–21 देखें। चलने की पुष्टि के लिए Security 4688 या Sysmon 1 जैसे प्रक्रिया निर्माण रिकॉर्ड अलग से देखें। स्क्रिप्ट के टेक्स्ट को अविश्वसनीय मानें।

## आउटपुट फ़ील्ड { #fields }

| फ़ील्ड | कैसे पढ़ें |
| --- | --- |
| `RecordType`, `State` | रिकॉर्ड का प्रकार और डिकोड करने की स्थिति। क्लास संरचना तय करती है और इंस्टेंस में मान होते हैं। |
| `Comp`, `CompSource` | होस्ट और उसके नाम का स्रोत। स्वचालित पार्सिंग में पहचान का तरीका भी दर्ज होता है। अज्ञात नाम खाली रहता है। |
| `User`, `UserSource`, `CreatorSID` | निर्माता का SID और उपलब्ध होने पर उसका जाना-पहचाना नाम। पहचान न होने पर SID का संख्यात्मक रूप रहता है। |
| `Namespace`, `NamespaceSource`, `ChildNamespace` | नेमस्पेस, पहचान का आधार और चाइल्ड नेमस्पेस का पूरा पथ। |
| `NamespaceOwnerSID`, `NamespaceDACL` | नेमस्पेस के सुरक्षा डिस्क्रिप्टर का स्वामी और दर्ज क्रम में विवेकाधीन अनुमतियाँ। मास्क संख्यात्मक WMI अधिकार दिखाते हैं। मूल बाइट प्रॉपर्टी में रहते हैं। |
| `Class`, `SuperClass`, `Name` | क्लास, पेरेंट क्लास और उपलब्ध होने पर इंस्टेंस का नाम। |
| `EventNamespace`, `QueryLanguage`, `Query`, `EventAccess` | फ़िल्टर में दर्ज इवेंट स्रोत, क्वेरी भाषा, शर्त और पहुँच प्रतिबंध। |
| `ExecutablePath`, `CommandLineTemplate` | सहेजी गई निष्पादन योग्य फ़ाइल और कमांड टेम्पलेट। आर्ग्युमेंट में चलने के समय बदले जाने वाले मान हो सकते हैं। |
| `ScriptingEngine`, `ScriptFileName`, `ScriptText` | स्क्रिप्ट इंजन, संदर्भित फ़ाइल और इनलाइन टेक्स्ट। केवल फ़ाइल नाम से उसकी सामग्री नहीं मिलती। |
| `Filter`, `Consumer`, `MaintainSecurityContext` | फ़िल्टर और कंज़्यूमर के मूल पथ और सुरक्षा संदर्भ बनाए रखने की सेटिंग। |
| `FilterStatus`, `FilterRecordID`, `ConsumerStatus`, `ConsumerRecordID` | हर संदर्भ की स्थिति और एक ही मिलान मिलने पर स्थानीय रिकॉर्ड ID। |
| `ClassTimeUTC`, `InstanceTime1UTC`, `InstanceTime2UTC` | UTC में हेडर समय। ये निर्माण समय नहीं हैं। [टाइमलाइन व्यवहार](#timeline-behavior) देखें। |
| `Properties` | क्लास में घोषित प्रॉपर्टी के प्रकार या इंस्टेंस के प्रकार सहित मान। CSV में वही ऑब्जेक्ट एक सेल में JSON के रूप में रहता है। `CIMObjectOffset` डेटा क्षेत्र की स्थिति बताता है। अंदर के ऑब्जेक्ट को बार-बार खोलकर डिकोड नहीं किया जाता। |
| `SourceFile`, `IndexFile`, `MappingFile`, `MappingGeneration` | स्रोत का सापेक्ष पथ और उसी फ़ोल्डर की सहायक फ़ाइलों के नाम। पढ़ने योग्य सबसे नई मैपिंग चुनी जाती है। |
| `IndexKey`, `IndexPage`, `RecordID` | इंडेक्स पथ, लॉजिकल इंडेक्स पेज और ऑब्जेक्ट की पहचान (लॉजिकल पेज और एंट्री ID)। पहचान के साथ स्रोत फ़ाइल भी रखें। |
| `LogicalPage`, `Offset`, `Size` | लॉजिकल ऑब्जेक्ट पेज, पहले हिस्से का भौतिक बाइट ऑफ़सेट और इंडेक्स में दर्ज बाइट लंबाई। अगले पेज अलग-अलग जगह हो सकते हैं। |
| `Problems` | पढ़ने या डिकोड करने की त्रुटियाँ। कोई मान अनुपस्थित मानने से पहले इन्हें जाँचें। |

## टाइमलाइन व्यवहार { #timeline-behavior }

हेडर समय यह नहीं बताते कि ऑब्जेक्ट कब बना या बदला। Windows 11 पर परीक्षणों में, WMI सेवा चलते समय लिखी गई हर क्लास और इंस्टेंस को वह समय मिला जब सेवा ने रिपॉज़िटरी खोली थी, और हर लेखन पर 100 नैनोसेकंड जुड़ते गए। सेवा शुरू होने के कई दिन बाद बनाए गए ऑब्जेक्ट में भी शुरुआत का समय दिखा। `InstanceTime2UTC` इंस्टेंस की क्लास का `ClassTimeUTC` दोहराता है।

`ClassTimeUTC` और `InstanceTime1UTC` केवल इतना बताते हैं कि Windows ने ऑब्जेक्ट को आख़िरी बार उस समय या उसके बाद लिखा। इसलिए `super-timeline` WMI पंक्तियों को टाइमलाइन पर नहीं रखता और उन्हें बिना समय के गिनता है। पंजीकरण का समय जानने के लिए WMI Activity लॉग या Sysmon इवेंट 19–21 देखें।

## दायरा और सीमाएँ { #limits }

Juntei एक ही फ़ाइल के ऑब्जेक्ट मैप और इंडेक्स मैप को साथ रखता है। एक ही पीढ़ी की प्रतियों में अंतर होने पर पहले पूरी जोड़ी को और फिर सबसे ज़्यादा रिकॉर्ड डिकोड करने वाली जोड़ी को प्राथमिकता मिलती है। जब नई पीढ़ी का एक भी ऑब्जेक्ट डिकोड नहीं होता, तभी पुरानी पीढ़ी आज़माई जाती है। कोई मैप फ़ाइल न पढ़ी जा सके तो भी इन्वेंटरी अधूरी मानी जाती है, क्योंकि उसकी पीढ़ी अज्ञात है और वह सबसे नई हो सकती है। चुनी गई प्रति और कारण के लिए `MappingFile` और `Problems` देखें।

प्रतियों की तुलना करते समय Juntei टाइमस्टैम्प, निर्माता के SID और नेमस्पेस की अनुमतियों की जाँच करता है। रिकॉर्ड और समस्याओं की संख्या समान होने पर वह पहले उस प्रति को चुनता है जिसमें अधिक बाइंडिंग के दोनों सिरे पहचाने गए हैं। इसके बाद वह पहचाने गए सभी सिरों की संख्या की तुलना करता है। फिर भी बराबरी होने पर वह नाम के क्रम में पहली फ़ाइल चुनता है और बराबरी की सूचना देता है।

`Indexed` का अर्थ है चुने गए इंडेक्स से उपलब्ध। `IndexWithWarnings` रिपॉज़िटरी की समस्या दर्शाता है। `Partial` उपयोगी फ़ील्ड बचाता है। `Undecoded` इनपुट या ऑब्जेक्ट की समस्या बताता है। इनसे सक्रिय और हटाए गए सब्सक्रिप्शन में अंतर नहीं किया जा सकता।

[Persistence Hunter](../persistence-hunter/index.md#wmi_event_subscription) मूल डेटा में ऐसे स्ट्रिंग अलग से खोजता है जो हटाने के बाद भी रह सकते हैं। रिपॉज़िटरी दोबारा बनाने या पेज फिर इस्तेमाल करने से पुराने साक्ष्य मिट सकते हैं। दोनों तरीकों में चालू WMI प्रदाताओं की सूची नहीं ली जाती।

Vista से शुरू हुए 2.2 फ़ॉर्मैट में 64 वर्णों की पहचान समर्थित है। पुराना XP फ़ॉर्मैट समर्थित नहीं है। इंडेक्स खोज और डिकोड किए गए डेटा की सीमाएँ रिपॉज़िटरी फ़ाइलों के आकार के साथ बढ़ती हैं, इसलिए बड़े सर्वर की रिपॉज़िटरी भी पूरी पढ़ी जाती है। इनहेरिटेंस की गहराई भी सीमित है। कोई भी सीमा पहुँचने पर आउटपुट में सूचना मिलती है।

Windows 7, Windows 10 22H2, Windows 11 और Windows Server 2016 व 2019 के डेटा से परीक्षण किया गया।

## अधिक जानकारी { #further-details }

- [`parse-file wmi-repository`](../commands/execution.md#parse-file-wmi-repository) · [WMI रिपॉज़िटरी](../resources/validation.md#wmi-repository)
- Microsoft Learn · [WMI](https://learn.microsoft.com/en-us/windows/win32/wmisdk/receiving-events-at-all-times) · [`__EventFilter`](https://learn.microsoft.com/en-us/windows/win32/wmisdk/--eventfilter) · [`__FilterToConsumerBinding`](https://learn.microsoft.com/en-us/windows/win32/wmisdk/--filtertoconsumerbinding)
- [Sysmon 1, 19–21](https://learn.microsoft.com/en-us/sysinternals/downloads/sysmon) · [Security 4688](https://learn.microsoft.com/en-us/windows/security/threat-protection/auditing/event-4688)
- [Joachim Metz, dtformats](https://github.com/libyal/dtformats/blob/main/documentation/WMI%20repository%20file%20format.asciidoc) · [Mandiant FLARE, python-cim](https://github.com/mandiant/flare-wmi/tree/master/python-cim) · [Sootmark WMI](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)
