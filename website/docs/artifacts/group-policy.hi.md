# समूह नीति { #group-policy }

**इस कंप्यूटर पर स्टार्टअप स्क्रिप्ट किस नीति से आई हो सकती है?**

स्थानीय कैश अधूरा होने पर भी Windows में लिंक बचा रह सकता है। केवल पंजीकरण से स्क्रिप्ट का चलना साबित नहीं होता।

## कहाँ देखें { #sources }

नीति और उसका दायरा पहचानने के लिए फ़ोल्डरों की मूल संरचना बनाए रखें। हाइव के साथ उसके ट्रांज़ैक्शन लॉग भी रखें ताकि वे अपने आप रीप्ले हो सकें। डोमेन नियंत्रक के SYSVOL में भी टेम्पलेट मिल सकते हैं।

- `%SystemRoot%\System32\GroupPolicy` · `%SystemRoot%\System32\GroupPolicyUsers\<SID>`
- `%SystemRoot%\System32\GroupPolicy\DataStore\0\sysvol\<domain>\Policies\{GUID}`
- `%ProgramData%\Microsoft\Group Policy\History` · `%LOCALAPPDATA%\Microsoft\Group Policy\History`
- `%SystemRoot%\SYSVOL\domain\Policies\{GUID}`
- `SOFTWARE\Microsoft\Windows\CurrentVersion\Group Policy`
- `NTUSER.DAT\Software\Microsoft\Windows\CurrentVersion\Group Policy`

## दोनों स्रोतों का विश्लेषण { #commands }

```shell
juntei parse-file group-policy -d evidence/ -o policies.csv
juntei parse-registry group-policy -d evidence/ -o policy-state.csv
juntei parse-file group-policy -f Registry.pol -t jsonl
juntei parse-registry group-policy -f SOFTWARE -t jsonl
```

[`auto-parse`](../commands/auto-parse.md) → `<host>/SystemInformation/`

- `GroupPolicy.csv` (`group-policy`) — स्थानीय नीतियाँ, कैश में रखे टेम्पलेट, रजिस्ट्री सेटिंग, सुरक्षा टेम्पलेट, प्राथमिकताएँ और स्क्रिप्ट के पंजीकरण
- `Registry-GroupPolicy.csv` (`registry-group-policy`) — कंप्यूटर और उपयोगकर्ता की नीति के लिंक, सूची, इतिहास, डोमेन नियंत्रक और प्रोसेसिंग का समय

## नतीजे समझें { #interpretation }

`GPO-GUID` · `Domain` · `Host` · `Scope` · `User` · `UserSID` · `ItemUID` · `ExtensionGUID`

नीति के GUID और डोमेन का दोनों स्रोतों में मिलान करें। कंप्यूटर और उपयोगकर्ता के रिकॉर्ड अलग रखें। प्राथमिकता और एक्सटेंशन के अपने पहचानकर्ता होते हैं। खाली फ़ील्ड का अर्थ है कि स्रोत में वह जानकारी नहीं है।

### समूह नीति की फ़ाइलें { #files }

- `scripts.ini` · `psscripts.ini` → `Section`, `Order`, `Command`, `Parameters`. कमांड और पैरामीटर साथ देखें। क्रम से स्क्रिप्ट का नंबर, नीति की प्रविष्टि का इंडेक्स या INI की पंक्ति पता चलती है। Juntei कमांड नहीं चलाता।
- `Registry.pol` · `GptTmpl.inf` · `Preferences\*.xml` → `Name`, `Action`, `KeyPath`, `ValueName`, `ValueType`, `ValueData`. सेटिंग और कार्रवाई देखें। नीति किसी मान को हटा भी सकती है। किन लोगों को नीति मिली, यह तय करने से पहले मूल आइटम के लक्ष्य फ़िल्टर देखें।
- `GPT.ini` → `Version`, `UserVersion`, `MachineVersion`. टेम्पलेट संस्करण के ऊपरी 16 बिट उपयोगकर्ता के बदलाव और निचले 16 बिट कंप्यूटर के बदलाव गिनते हैं।
- `GPO.cmt` · `comment.cmtx` → `PolicyComment` (`ValueData`, `Raw`).

### रजिस्ट्री में समूह नीति की स्थिति { #registry }

- `GPLink-List` → `PolicyLink`. `GPO-List` → `PolicyList`. `History` · `DataStore` · `Shadow` · `ExtensionState`.
- `DisplayName` · `DSPath` · `FileSysPath` · `Link` · `Enabled` · `NoOverride` · `Disabled` · `AccessDenied` · `WQLFilterPass` · `Status` · `DCName`. लिंक संभावित नीति बताता है। सूची, प्रोसेसिंग का इतिहास, अक्षम होने के संकेत, पहुँच की जाँच और WMI फ़िल्टर के परिणाम अलग-अलग देखें। नियंत्रक की पहचान तभी करें जब उसका नाम दर्ज हो।
- `Version` → `ContainerVersion`, `FileSystemVersion`. रजिस्ट्री की सूची में एक ही दायरे के लिए डायरेक्टरी और फ़ाइल सिस्टम के संस्करणों की तुलना करें। अंतर मिले तो जाँचें।

### [`super-timeline`](../commands/super-timeline.md) { #timeline }

`Changed` · `KeyLastWritten` · `StartTime` · `EndTime` · `RefreshDateTimeRaw`

टाइमलाइन में प्राथमिकता के संपादन का UTC समय, कुंजी में आखिरी बार लिखने का समय और प्रोसेसिंग के शुरू व खत्म होने का समय अलग होते हैं। भरोसेमंद समय अंतर के बिना रिफ़्रेश का मूल समय और बिना समय वाली स्क्रिप्ट की प्रविष्टियाँ इसमें शामिल नहीं होतीं।

`RecordType` · `PolicySource` · `SourcePath` · `HiveType` · `TransactionLogStatus` · `LogsApplied` · `Problems` · `Raw`

स्रोत का पथ, लॉग की स्थिति और पार्सिंग की समस्याएँ देखें। मूल डेटा में अतिरिक्त सेटिंग मिलती हैं। प्राथमिकता XML में पासवर्ड विशेषताएँ छिपाई जाती हैं। आर्ग्युमेंट और रजिस्ट्री डेटा में गोपनीय जानकारी बच सकती है।

```text
SystemInformation/Registry-GroupPolicy.csv
PolicyLink   Machine   11111111-2222-3333-4444-555555555555   Enabled=1

SystemInformation/GroupPolicy.csv
Script       Machine   11111111-2222-3333-4444-555555555555   Startup   example.cmd
```

रजिस्ट्री में संकेत होने पर भी फ़ाइल न मिलने का कारण अधूरा संग्रह या कैश अपडेट हो सकता है। स्क्रिप्ट चलने की पुष्टि के लिए उसी कंप्यूटर पर प्रोसेस बनने की घटनाएँ देखें।

UTF-8 और UTF-16 पाठ समर्थित हैं। 32 MiB से बड़ी फ़ाइल की सूचना मिलती है और DTD वाला XML अस्वीकार होता है। रजिस्ट्री दृश्य में सक्रिय कुंजियाँ दिखती हैं। हटाई गई प्रविष्टियों के लिए सामान्य हाइव रीडर इस्तेमाल करें।

```shell
juntei parse-registry read -f SOFTWARE --recover-deleted --key-regex 'Group Policy' -o keys.csv
```

## अधिक जानकारी { #further-details }

- [Microsoft Learn · Group Policy processing](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/manage/group-policy/group-policy-processing)
- [MS-GPOL · GPO list](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/78591ad0-0aac-40fe-befd-5249191f9b66) · [GPT.ini](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/59bb540a-64f4-4c52-9c55-5ca2fd2c0270)
- [MS-GPREG · Registry.pol](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpreg/5c092c22-bf6b-4e7f-b180-b20743d368f5) · [MS-GPSB · GptTmpl.inf](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpsb/fa15485d-ae9f-456e-a08f-81f2e5725a7e)
- [MS-GPSCR · Scripts](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpscr/ff1fd13e-1e18-4160-9b50-0263e108e5e1) · [MS-GPPREF · XML](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gppref/55d49337-d652-4268-95b2-cfdf21e99ca4)
- [Microsoft Learn · Group Policy Preferences history](https://learn.microsoft.com/en-us/troubleshoot/windows-server/group-policy/remove-this-item-if-it-is-no-longer-applied-option)
