# .NET CLR उपयोग लॉग { #net-clr-usage-logs }

## लॉग क्या दर्ज करता है { #what-the-log-records }

.NET Framework 4 runtime (CLR) अपने द्वारा चलाए गए हर program के लिए एक छोटा text log रखता है, ताकि Auto
NGen, यानी [native image task](https://learn.microsoft.com/en-us/dotnet/framework/tools/ngen-exe-native-image-generator#native-image-task),
programs द्वारा उपयोग की जाने वाली libraries की native images compile कर सके। Log का नाम program की image
file के नाम पर होता है, और वह उस account के profile में रखा जाता है जिसने program चलाया:

```text
C:\Users\analyst\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\QuillSorter.exe.log
```

इसकी lines उन binding contexts और global assembly cache (GAC) की उन assemblies को सूचीबद्ध करती हैं जिन्हें
program ने load किया:

```text
1,"fusion","GAC",0
1,"WinRT","NotApp",1
3,"System, Version=4.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089","C:\WINDOWS\assembly\NativeImages_v4.0.30319_64\System\d973369fb896a5260fd1c55d1660e08d\System.ni.dll",0
2,"Microsoft.Activities.Build, Version=4.0.0.0, Culture=neutral, PublicKeyToken=31bf3856ad364e35",0
2,"C:\WINDOWS\system32\WinMetadata\Windows.Data.winmd",1
```

- **`1`** एक binding context घोषित करती है, और वह संख्या भी जिससे बाकी lines उसका उल्लेख करती हैं। किसी
  desktop program का log `fusion`/`GAC` (0) और `WinRT`/`NotApp` (1) से शुरू होता है।
- **`3`** ऐसी assembly है जिसे runtime ने उसकी native image से load किया, image के path के साथ।
- **`2`** ऐसी assembly है जो native image के बिना load हुई। `WinRT` context में यह किसी Windows Runtime
  metadata file का path होती है।

Log का नाम process के नाम पर होता है, .NET code के नाम पर नहीं: runtime को host करने वाला कोई native program,
जैसे `powershell.exe`, अपने ही नाम से log पाता है। खुद program, `mscorlib`, program के folder से या
`Assembly.LoadFrom` से load की गई private DLLs, bytes से load की गई assemblies और culture-specific resource
assemblies सूचीबद्ध नहीं होतीं।

<span class="evidence-strength">सर्वोत्तम निष्कर्ष:</span> इस image file नाम वाला कोई .NET Framework program
इस profile के account के रूप में चला, और उसका runtime कम से कम एक बार सामान्य रूप से बंद हुआ। Lines उस run
की GAC assemblies सूचीबद्ध करती हैं जिसने file को आख़िरी बार लिखा। Log में कोई path, command line, hash या
समय नहीं होता।

## Runtime log कब लिखता और कब हटाता है { #when-the-runtime-writes-and-deletes-a-log }

ये नियम Windows 11 (version 26H2, ARM64) पर runtime के `clr.dll` 4.8.10011.0 के x64, x86 और ARM64 builds के
साथ किए गए परीक्षणों से, और उस build के code से लिए गए हैं।

- **केवल तब, जब runtime सामान्य रूप से बंद होता है।** Log एक बार लिखा जाता है, जब `Main` return करता है
  या program `Environment.Exit` call करता है। जो program किसी unhandled exception या `Environment.FailFast`
  के साथ समाप्त होता है, या जिसे kill किया जाता है, वह कोई log नहीं लिखता, और चल रहे program का log तभी
  दिखाई देता है जब वह बंद होता है।
- **24 घंटे में अधिकतम एक बार।** Startup पर, और लिखने से पहले एक बार फिर, runtime मौजूदा log का last
  write time पढ़ता है। अगर log 24 घंटे से कम समय पहले लिखा गया था, तो वह run उसे नहीं बदलता।
- **पूरी file बदल दी जाती है।** बाद का run पुराने log के ऊपर नया log लिखता है। File अपना creation time
  बनाए रखती है, और lines केवल सबसे नए run की होती हैं।
- **32 KiB से बड़ा कुछ नहीं।** Lines एक 32 KiB buffer में रखी जाती हैं। जिस run की lines उसमें नहीं समातीं,
  वह कोई log नहीं लिखता। परीक्षणों में 440 GAC assemblies load करने वाले program ने 28,985 bytes का log
  लिखा, और 500 load करने वाले ने कोई log नहीं लिखा।
- **इस build पर केवल एक registry value के साथ।** परीक्षित build log तभी लिखता है जब DWORD value
  `AllowPotentiallyInsecureAutoNgenBehaviors`, `HKLM\SOFTWARE\Microsoft\.NETFramework` में
  (32-bit programs के लिए `HKLM\SOFTWARE\WOW6432Node\Microsoft\.NETFramework` में) 1 हो। इसके बिना कोई log
  नहीं लिखा गया। 2021 का सार्वजनिक research default settings वाले computers पर logs का वर्णन करता है, इसलिए
  पुराने builds इस value के बिना भी logs लिखते थे। किसी update से पहले लिखे गए logs तब तक बने रहते हैं जब
  तक उन्हें हटाया न जाए। Runtime ने यह value कब से माँगनी शुरू की, इसका परीक्षण नहीं किया गया।
- **अन्य settings।** Runtime setting `NGenAssemblyUsageLog` (`HKLM\SOFTWARE\Microsoft\.NETFramework` या
  `HKCU\SOFTWARE\Microsoft\.NETFramework` में एक string value, या environment variable
  `COMPlus_NGenAssemblyUsageLog`) profile folder की जगह ले लेती है: `C:\Temp\ulog` के साथ, log
  `C:\Temp\ulog\Microsoft\CLR_v4.0\UsageLogs` में लिखा गया। सार्वजनिक research के अनुसार, अगर folder
  मौजूद नहीं है तो कोई log नहीं लिखा जाता। Runtime के code के अनुसार,
  `HKLM\SOFTWARE\Microsoft\.NETFramework\NGen\Policy\v4.0` में 0 पर set policy value `OptimizeUsedBinaries`
  और 1 पर set runtime setting `UseLegacyJit` भी logging बंद कर देती हैं (परीक्षण नहीं किया गया)।
- **30 दिन बाद हटा दिए जाते हैं।** `NGenTask.exe` के code के अनुसार, जिसे
  `.NET Framework NGEN v4.0.30319` scheduled tasks चलाते हैं, task logs पढ़ता है और फिर उन logs को हटा देता
  है जिनका last write time 30 दिन से पुराना है, या
  `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\SpaceManagement` में policy value
  `MinDaysInDisuse` में दिए गए दिनों की संख्या से पुराना है। यह या तो उस account का profile process करता है
  जिसके रूप में यह चलता है, या computer के हर profile को। इसका परीक्षण नहीं किया गया। जब task ने किसी log का
  profile process नहीं किया हो, तो पुराना log बना रहता है।

## स्थान और संग्रह { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Users\<user>\AppData\Local\Microsoft\CLR_v4.0_32\UsageLogs\<program>.log
C:\Users\<user>\AppData\Local\Microsoft\CLR_v4.0_ARM64\UsageLogs\<program>.log
C:\Users\<user>\AppData\Local\Packages\<package>\AC\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Windows\System32\config\systemprofile\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Windows\SysWOW64\config\systemprofile\AppData\Local\Microsoft\CLR_v4.0_32\UsageLogs\<program>.log
C:\Windows\ServiceProfiles\LocalService\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\<program>.log
C:\Windows\ServiceProfiles\NetworkService\AppData\Local\Microsoft\CLR_v4.0_32\UsageLogs\<program>.log
```

Runtime process के `LOCALAPPDATA` folder के नीचे लिखता है, इसलिए profile उसी account का होता है जिसके रूप
में program चला। Folder का नाम runtime बताता है: x64 के लिए `CLR_v4.0`, x86 के लिए `CLR_v4.0_32` और ARM64
के लिए `CLR_v4.0_ARM64`। ARM64 Windows पर, कोई AnyCPU या x64 program emulation के तहत x64 runtime में चला और
`CLR_v4.0` में लिखा, जबकि native ARM64 Windows PowerShell ने `CLR_v4.0_ARM64` में लिखा। SYSTEM के रूप में
चलने वाला 32-bit program system profile की `SysWOW64` copy में लिखता है, क्योंकि Windows उसके file access को
redirect करता है। Packaged apps अपने logs अपने package के `AC` folder के नीचे रखते हैं (परीक्षण नहीं किया
गया)।

System और service profiles सहित हर profile के `AppData\Local\Microsoft\CLR_*` folders एकत्र करें। Directory
input और `auto-parse` किसी `CLR_*` folder के `UsageLogs` folder में मौजूद हर `.log` file पढ़ते हैं, चाहे वह
किसी भी profile या folder में हो। `UsageLogs` के बगल में मौजूद `ngen.log` NGen task का अपना log है और पढ़ा
नहीं जाता।

## समय पढ़ना { #reading-the-times }

Log में कोई समय नहीं होता, और Juntei file system से भी कोई समय नहीं लेता। Log file के समय `$MFT`
(`parse-ntfs mft`) और USN जर्नल (`parse-ntfs usn-journal`) से पढ़ें:

- **Creation time:** इस folder में इस program नाम के लिए दर्ज पहला सामान्य shutdown। अगर log हटाकर फिर से
  लिखा गया था, उदाहरण के लिए NGen task द्वारा हटाए जाने के बाद, तो यह उसके बाद का पहला run है।
- **Last modification time:** वह run जिसने मौजूदा lines लिखीं, पिछली बार लिखे जाने के कम से कम 24 घंटे बाद।
- **बीच के runs:** किसी write के 24 घंटे के भीतर हुए runs, असामान्य रूप से समाप्त हुए runs और बहुत अधिक
  assemblies load करने वाले runs file में कोई निशान नहीं छोड़ते। अगर creation और modification times में एक
  second से कम का अंतर है, तो file को केवल एक दर्ज run ने लिखा।
- **समय run का अंत है।** Runtime log तब लिखता है जब program बंद होता है, इसलिए program उससे पहले शुरू हुआ
  था, कुछ seconds या कुछ दिन पहले।
- **File के USN जर्नल records** दिखाते हैं कि वह कब बनाई गई और कब फिर से लिखी गई, जब तक journal उन्हें
  रखता है, उन writes सहित जिन्हें उसके मौजूदा समय अब नहीं दिखाते।

Access time किसी run का समय नहीं है।

## विश्लेषक के लिए सावधानियाँ { #analyst-cautions }

- **नाम केवल एक image file नाम है।** किसी renamed copy को उसके नए नाम से log मिलता है, और अलग-अलग folders
  के एक ही नाम वाले programs एक ही log साझा करते हैं। Log कोई path या hash नहीं देता।
- **Profile account है, व्यक्ति नहीं।** SYSTEM, LocalService या NetworkService के रूप में चलने वाली services
  और scheduled tasks उन accounts के profiles में लिखती हैं। किसी दूसरे user के रूप में शुरू किया गया program
  उस user के profile में लिखता है।
- **Log का न होना बहुत कम साबित करता है।** हो सकता है program .NET Framework का उपयोग न करता हो, उसे kill
  किया गया हो या वह crash हुआ हो, वह किसी पिछले दर्ज run के 24 घंटे के भीतर चला हो, उसने बहुत अधिक
  assemblies load की हों, या वह ऐसे build पर चला हो जो logs केवल
  `AllowPotentiallyInsecureAutoNgenBehaviors` के साथ लिखता है। NGen task, किसी user या किसी cleanup tool ने
  log हटा दिया हो सकता है, और ऊपर बताई गई runtime settings logging बंद कर सकती हैं।
- **Lines आख़िरी दर्ज run की हैं।** पहले के runs ने दूसरी assemblies load की हो सकती हैं।
- **Windows के अपने programs भी logs लिखते हैं।** Windows के साथ आने वाले .NET programs और hosts के logs,
  जैसे `powershell.exe.log`, आम हैं।
- **Logs बदले जा सकते हैं।** हर log account के अपने profile में एक text file है।

## Juntei से parse करें { #parse-with-juntei }

```text
Usage: juntei parse-file clr-usage-logs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find CLR usage logs
  -f, --file <FILE>      Parse one log

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file clr-usage-logs -d evidence/ -o clr-usage-logs.csv
juntei parse-file clr-usage-logs -d evidence/ -t jsonl | jq 'select(.User == "SYSTEM")'
juntei parse-file clr-usage-logs -f Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/powershell.exe.log -t json
```

CSV डिफ़ॉल्ट फ़ाइल format है। `-t csv`, `-t json` या `-t jsonl` के साथ `-o` न देने पर records stdout पर
लिखे जाते हैं। दोनों में से कोई विकल्प न देने पर केवल सारांश दिखता है: logs, assembly lines, runtime
folders, users और programs। मौजूदा output को overwrite करने के लिए `-C` जोड़ें। Output कभी भी किसी input
फ़ाइल के ऊपर नहीं लिखा जाता, `-C` के साथ भी नहीं।

Juntei हर log के लिए एक record लिखता है, path के क्रम में। एक log उस run का एक record है जिसने उसे आख़िरी
बार लिखा: file का नाम program देता है और folders user और runtime देते हैं। उसकी lines सूचियाँ बन जाती हैं।
हर line के लिए एक record हर row में program और user को दोहराता, और बहुत सारी assemblies load करने वाला
program बहुत सारे events जैसा दिखता।

`-f` के साथ, कोई भी file usage log के रूप में पढ़ी जाती है। User file के absolute path में उसके ऊपर के
folders से पढ़ा जाता है, इसलिए `-f` से दिया गया log भी अपना user बनाए रखता है। क्षति run को नहीं रोकती: खाली
file, NUL bytes से भरी file, कटी हुई आख़िरी line, NUL padding, UTF-16 text या byte order mark (जिन्हें runtime
नहीं लिखता), LF line breaks, ऐसे bytes जो UTF-8 नहीं हैं, अज्ञात line types, malformed lines और undeclared
contexts के references, जो कुछ पढ़ा जा सका उसे बनाए रखते हैं, और `Problems` बताता है कि क्या गलत था। किसी
file को 1 MiB तक पढ़ा जाता है।

## आउटपुट fields { #output-fields }

| Field | व्याख्या |
|---|---|
| `ExecutableName` | `.log` के बिना log का file नाम: program की image file का नाम, जैसे `powershell.exe`। |
| `User` | वह account जिसके profile में log है: `Users` या `ServiceProfiles` के नीचे folder का नाम, या system profile के लिए `SYSTEM` (उसकी 32-bit copy के लिए `SYSTEM (SysWOW64)`)। जब log किसी profile के `AppData\Local` के नीचे नहीं होता तो खाली। |
| `UserSource` | जब `User` folders से पढ़ा गया हो तो `ProfilePath`, अन्यथा खाली। |
| `Package` | किसी packaged app के log का package folder (`Packages\<package>\AC`)। |
| `Architecture` | `x64`, `x86` या `ARM64`, वह runtime जो इस folder में लिखता है। |
| `RuntimeFolder` | `CLR_v4.0`, `CLR_v4.0_32`, `CLR_v4.0_ARM64` या कोई अन्य `CLR_` folder नाम। |
| `AssemblyCount` | Assembly lines की संख्या (`2` और `3`)। |
| `NativeImageCount` | Native images से load की गई assemblies की संख्या (`3` lines)। |
| `AssemblyNames` | Assemblies के simple names (या किसी metadata file का नाम), log के क्रम में। |
| `Assemblies` | Assemblies के display names (या metadata file paths), जैसा लिखा गया। |
| `NativeImages` | `3` lines के native image paths। |
| `Contexts` | Binding contexts: `0: fusion, GAC; 1: WinRT, NotApp`। |
| `SourceFile` | Log, input directory के सापेक्ष। |
| `Problems` | खाली या क्षतिग्रस्त file, कोई दूसरी encoding, malformed line, undeclared context, या folder से अलग architecture की native images। इसे suppress न करें। |

CSV सूचियों को `; ` से जोड़ता है। JSON और JSONL में `AssemblyNames`, `NativeImages` और `Problems` strings की
सूचियाँ हैं, `Assemblies` ऐसे objects की सूची है जिनमें `Line`, `Assembly`, `Name`, `Version`, `Culture`,
`PublicKeyToken`, `NativeImage` और `Context` (context की संख्या) हैं, और `Contexts` ऐसे objects की सूची है
जिनमें `Line`, `ID`, `Binder` और `Scope` हैं। खाली values `null` होती हैं।

## Timeline व्यवहार { #timeline-behavior }

`auto-parse` records को `ProcessExecution/CLRUsageLogs.csv` (या `.json`/`.jsonl`) के रूप में सहेजता है और
उन्हें संयुक्त `-j` timeline में जोड़ता है। `super-timeline` इनसे कोई event नहीं बनाता, क्योंकि logs में कोई
समय नहीं होता; records parse किए गए input में बने रहते हैं। किसी log को timeline पर रखने के लिए उसकी file
के `$MFT` और USN जर्नल records का उपयोग करें।

## जाँच की रणनीति { #investigation-strategy }

1. Programs को user के अनुसार सूचीबद्ध करें, और ऐसे नाम खोजें जो Windows के अपने .NET programs नहीं हैं या
   जो किसी अप्रत्याशित account के रूप में चले।
2. Assembly names पढ़ें: वे दिखाते हैं कि किसी program ने कौन-सी .NET libraries उपयोग कीं, जैसे
   `System.Management.Automation` (PowerShell engine), `System.DirectoryServices` या `System.Net.Http`।
3. हर log के creation और modification times और USN जर्नल records `parse-ntfs mft` और
   `parse-ntfs usn-journal` से खोजें।
4. Program का path और उसके दूसरे run times खोजने के लिए नामों की तुलना [Prefetch](prefetch.md),
   [Amcache](amcache.md), [BAM](bam.md) और process creation events (Security 4688 या Sysmon 1) से करें।

## परीक्षित संस्करण { #tested-versions }

परीक्षण उन logs का उपयोग करते हैं जिन्हें runtime ने Windows 11 version 26H2 (build 26300, ARM64) की एक lab
VM पर `clr.dll` 4.8.10011.0 के साथ, गढ़े गए नामों वाले छोटे test programs और Windows PowerShell के लिए लिखा।
Programs एक WinRM session, logged-on user के session, एक network share और `%TEMP%` से, SYSTEM,
LocalService और NetworkService के रूप में, और x64, x86 और ARM64 runtimes में चले। वे सामान्य और असामान्य
दोनों तरह से समाप्त हुए, 24 घंटे के भीतर और 24 घंटे बाद फिर से चले, और उन्होंने 3 से लेकर 500 से अधिक GAC
assemblies load कीं। Synthetic logs क्षतिग्रस्त और convert की गई files और एक packaged app के folder को कवर
करते हैं। एक अलग Python reader हर log के हर field में वही value देता है।
[पार्सर सत्यापन](../resources/validation.md#net-clr-usage-logs) देखें।

## अधिक जानकारी { #further-details }

- [Prefetch](prefetch.md), [Amcache](amcache.md) और [BAM](bam.md): program runs के अन्य निशान
- [मास्टर फ़ाइल टेबल ($MFT)](mft.md) और [USN जर्नल](usn-journal.md): log files के समय
- [Microsoft: Ngen.exe and the native image task](https://learn.microsoft.com/en-us/dotnet/framework/tools/ngen-exe-native-image-generator#native-image-task)
- [bohops: Investigating .NET CLR Usage Log Tampering Techniques For EDR Evasion](https://bohops.com/2021/03/16/investigating-net-clr-usage-log-tampering-techniques-for-edr-evasion/)
