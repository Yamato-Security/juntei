# سجلات استخدام .NET CLR { #net-clr-usage-logs }

## ما الذي يسجله ملف السجل { #what-the-log-records }

تحتفظ بيئة تشغيل .NET Framework 4 ‏(CLR) بسجل نصي صغير لكل برنامج تشغّله، كي تتمكن Auto NGen، أي
[مهمة الصور الأصلية](https://learn.microsoft.com/en-us/dotnet/framework/tools/ngen-exe-native-image-generator#native-image-task)،
من ترجمة صور أصلية (native images) للمكتبات التي تستخدمها البرامج. ويحمل السجل اسم ملف صورة البرنامج،
ويُحفظ في ملف تعريف الحساب الذي شغّله:

```text
C:\Users\analyst\AppData\Local\Microsoft\CLR_v4.0\UsageLogs\QuillSorter.exe.log
```

تسرد أسطره سياقات الربط (binding contexts) والتجميعات (assemblies) التي حمّلها البرنامج من ذاكرة التخزين
المؤقت العمومية للتجميعات (GAC):

```text
1,"fusion","GAC",0
1,"WinRT","NotApp",1
3,"System, Version=4.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089","C:\WINDOWS\assembly\NativeImages_v4.0.30319_64\System\d973369fb896a5260fd1c55d1660e08d\System.ni.dll",0
2,"Microsoft.Activities.Build, Version=4.0.0.0, Culture=neutral, PublicKeyToken=31bf3856ad364e35",0
2,"C:\WINDOWS\system32\WinMetadata\Windows.Data.winmd",1
```

- **`1`** يعلن سياق ربط والرقم الذي تشير به الأسطر الأخرى إليه. ويبدأ سجل برنامج سطح المكتب بـ
  `fusion`/`GAC` ‏(0) و`WinRT`/`NotApp` ‏(1).
- **`3`** تجميع حمّلته بيئة التشغيل من صورته الأصلية، مع مسار الصورة.
- **`2`** تجميع حُمّل دون صورة أصلية. وفي سياق `WinRT` يكون مسار ملف بيانات تعريف Windows Runtime.

يُسمّى السجل باسم العملية لا باسم كود .NET: فالبرنامج الأصلي الذي يستضيف بيئة التشغيل، مثل
`powershell.exe`، يحصل على سجل باسمه هو. ولا يُدرج البرنامج نفسه، ولا `mscorlib`، ولا مكتبات DLL الخاصة
المحمّلة من مجلد البرنامج أو باستخدام `Assembly.LoadFrom`، ولا التجميعات المحمّلة من بايتات، ولا تجميعات
الموارد الخاصة بثقافة معينة.

<span class="evidence-strength">أفضل استنتاج:</span> عمل برنامج .NET Framework يحمل اسم ملف الصورة هذا
بحساب ملف التعريف هذا، وأُغلقت بيئة تشغيله إغلاقًا طبيعيًا مرة واحدة على الأقل. وتسرد الأسطر تجميعات GAC
الخاصة بالتشغيل الذي كتب الملف آخر مرة. ولا يحتوي السجل على مسار أو سطر أوامر أو تجزئة أو وقت.

## متى تكتب بيئة التشغيل ملف السجل ومتى تحذفه { #when-the-runtime-writes-and-deletes-a-log }

تستند هذه القواعد إلى اختبارات على Windows 11 ‏(الإصدار 26H2، ARM64) باستخدام `clr.dll` الخاص ببيئة التشغيل
بالإصدار 4.8.10011.0، في نسخه x64 وx86 وARM64، وإلى كود هذا الإصدار.

- **فقط عندما تُغلق بيئة التشغيل إغلاقًا طبيعيًا.** يُكتب السجل مرة واحدة، عندما تعود `Main` أو عندما
  يستدعي البرنامج `Environment.Exit`. أما البرنامج الذي ينتهي باستثناء غير معالج أو بـ
  `Environment.FailFast`، أو يُنهى قسرًا، فلا يكتب سجلًا، ولا يظهر سجل برنامج قيد التشغيل إلا عند خروجه.
- **مرة واحدة كل 24 ساعة على الأكثر.** عند بدء التشغيل، ومرة أخرى قبل الكتابة، تقرأ بيئة التشغيل وقت آخر
  كتابة للسجل الموجود. فإذا كُتب السجل قبل أقل من 24 ساعة، يتركه التشغيل دون تغيير.
- **يُستبدل الملف كله.** يكتب تشغيل لاحق سجلًا جديدًا فوق القديم. ويحتفظ الملف بوقت إنشائه، أما الأسطر
  فهي لأحدث تشغيل فقط.
- **لا شيء يتجاوز 32 KiB.** تُحفظ الأسطر في مخزن مؤقت حجمه 32 KiB. والتشغيل الذي لا تتسع أسطره فيه لا
  يكتب أي سجل على الإطلاق. وفي الاختبارات، كتب برنامج حمّل 440 تجميعًا من GAC سجلًا حجمه 28,985 بايت، ولم
  يكتب برنامج حمّل 500 تجميع أي سجل.
- **في هذا الإصدار، فقط مع قيمة في سجل Windows.** لا يكتب الإصدار المختبر السجلات إلا عندما تكون قيمة
  DWORD ‏`AllowPotentiallyInsecureAutoNgenBehaviors` مساوية لـ 1 في `HKLM\SOFTWARE\Microsoft\.NETFramework`
  (`HKLM\SOFTWARE\WOW6432Node\Microsoft\.NETFramework` للبرامج ذات 32 بت). ودونها لم يُكتب أي سجل. وتصف
  أبحاث عامة من عام 2021 سجلات على أجهزة بإعداداتها الافتراضية، أي أن الإصدارات الأقدم كانت تكتبها دون هذه
  القيمة. وتبقى السجلات المكتوبة قبل التحديث إلى أن تُحذف. ولم يُختبر متى بدأت بيئة التشغيل تشترط هذه
  القيمة.
- **إعدادات أخرى.** يحل إعداد بيئة التشغيل `NGenAssemblyUsageLog` (قيمة سلسلة في
  `HKLM\SOFTWARE\Microsoft\.NETFramework` أو `HKCU\SOFTWARE\Microsoft\.NETFramework`، أو متغير البيئة
  `COMPlus_NGenAssemblyUsageLog`) محل مجلد ملف التعريف: فمع `C:\Temp\ulog` كُتب السجل في
  `C:\Temp\ulog\Microsoft\CLR_v4.0\UsageLogs`. وتذكر أبحاث عامة أن المجلد غير الموجود يعني عدم كتابة أي
  سجل. ووفقًا لكود بيئة التشغيل، فإن قيمة النهج `OptimizeUsedBinaries` المضبوطة على 0 في
  `HKLM\SOFTWARE\Microsoft\.NETFramework\NGen\Policy\v4.0`، وإعداد بيئة التشغيل `UseLegacyJit` المضبوط على
  1، يوقفان التسجيل أيضًا (لم يُختبر ذلك).
- **تُحذف بعد 30 يومًا.** وفقًا لكود `NGenTask.exe`، الذي تشغّله المهام المجدولة
  `.NET Framework NGEN v4.0.30319`، تقرأ المهمة السجلات ثم تحذف تلك التي مضى على وقت آخر كتابة لها أكثر من
  30 يومًا، أو أكثر من عدد الأيام المحدد في قيمة النهج `MinDaysInDisuse` ضمن
  `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\SpaceManagement`. وهي تعالج إما ملف تعريف
  الحساب الذي تعمل به وإما كل ملفات التعريف على الجهاز. ولم يُختبر ذلك. ويبقى سجل أقدم إذا لم تعالج المهمة
  ملف التعريف الذي يوجد فيه.

## الموقع والجمع { #location-and-collection }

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

تكتب بيئة التشغيل تحت مجلد `LOCALAPPDATA` الخاص بالعملية، لذا فملف التعريف هو الحساب الذي عمل به
البرنامج. ويدل اسم المجلد على بيئة التشغيل: `CLR_v4.0` لـ x64، و`CLR_v4.0_32` لـ x86، و`CLR_v4.0_ARM64`
لـ ARM64. وعلى Windows لمعمارية ARM64، عمل برنامج AnyCPU أو x64 في بيئة تشغيل x64 عبر المحاكاة وكتب في
`CLR_v4.0`، بينما كتب Windows PowerShell الأصلي لـ ARM64 في `CLR_v4.0_ARM64`. والبرنامج ذو 32 بت الذي
يعمل بحساب SYSTEM يكتب في نسخة `SysWOW64` من ملف تعريف النظام، لأن Windows يعيد توجيه وصوله إلى الملفات.
وتحتفظ التطبيقات المحزّمة بسجلاتها تحت مجلد `AC` الخاص بحزمتها (لم يُختبر ذلك).

اجمع مجلدات `AppData\Local\Microsoft\CLR_*` من كل ملف تعريف، بما فيها ملف تعريف النظام وملفات تعريف
الخدمات. ويقرأ إدخال المجلد و`auto-parse` كل ملف `.log` في مجلد `UsageLogs` داخل مجلد `CLR_*`، أيًا كان
ملف التعريف أو المجلد الذي يوجد فيه. أما `ngen.log`، الموجود بجوار `UsageLogs`، فهو سجل مهمة NGen نفسها
ولا يُقرأ.

## قراءة الأوقات { #reading-the-times }

لا يحتوي السجل على أوقات، ولا يأخذ Juntei أي وقت من نظام الملفات. اقرأ أوقات ملف السجل من `$MFT`
(`parse-ntfs mft`) ومن دفتر يومية USN ‏(`parse-ntfs usn-journal`):

- **وقت الإنشاء:** أول إغلاق طبيعي سُجّل لاسم البرنامج هذا في هذا المجلد. وإذا حُذف السجل ثم كُتب من جديد،
  مثلًا بعد أن حذفته مهمة NGen، فهو أول تشغيل بعد ذلك.
- **وقت آخر تعديل:** التشغيل الذي كتب الأسطر الحالية، بعد 24 ساعة على الأقل من الكتابة التي سبقته.
- **عمليات التشغيل بينهما:** لا تترك في الملف أي أثر عمليات التشغيل التي تقع خلال 24 ساعة من كتابةٍ، ولا
  عمليات التشغيل التي انتهت بشكل غير طبيعي، ولا تلك التي حمّلت تجميعات أكثر مما ينبغي. وإذا كان الفرق بين
  وقتي الإنشاء والتعديل أقل من ثانية، فلم يكتب الملف إلا تشغيل مسجَّل واحد.
- **الوقت هو نهاية التشغيل.** تكتب بيئة التشغيل السجل عند إغلاق البرنامج، لذا فقد بدأ البرنامج قبل ذلك،
  بثوانٍ أو بأيام.
- **سجلات دفتر يومية USN** الخاصة بالملف تُظهر متى أُنشئ ومتى أُعيدت كتابته، ما دام الدفتر يحتفظ بها، بما
  في ذلك عمليات كتابة لم تعد أوقاته الحالية تُظهرها.

وقت الوصول ليس وقت تشغيل.

## تحذيرات للمحلل { #analyst-cautions }

- **الاسم ليس إلا اسم ملف صورة.** تحصل النسخة المعاد تسميتها على سجل باسمها الجديد، وتتشارك البرامج التي
  تحمل الاسم نفسه من مجلدات مختلفة سجلًا واحدًا. ولا يعطي السجل مسارًا ولا تجزئة.
- **ملف التعريف هو الحساب لا الشخص.** الخدمات والمهام المجدولة التي تعمل بحساب SYSTEM أو LocalService أو
  NetworkService تكتب في ملفات تعريف هذه الحسابات. والبرنامج الذي يُبدأ بحساب مستخدم آخر يكتب في ملف تعريف
  ذلك المستخدم.
- **غياب السجل لا يثبت الكثير.** قد لا يستخدم البرنامج .NET Framework، أو ربما أُنهي قسرًا أو تعطل، أو عمل
  خلال 24 ساعة من تشغيل سابق مسجل، أو حمّل تجميعات أكثر مما ينبغي، أو عمل على إصدار لا يكتب السجلات إلا مع
  `AllowPotentiallyInsecureAutoNgenBehaviors`. وربما حذفت السجل مهمة NGen أو مستخدم أو أداة تنظيف، ويمكن
  لإعدادات بيئة التشغيل المذكورة أعلاه أن توقف التسجيل.
- **الأسطر من آخر تشغيل مسجل.** ربما حمّلت عمليات التشغيل السابقة تجميعات أخرى.
- **برامج Windows نفسها تكتب سجلات أيضًا.** سجلات برامج .NET والبرامج المضيفة التي تأتي مع Windows، مثل
  `powershell.exe.log`، شائعة.
- **يمكن تغيير السجلات.** فكل منها ملف نصي في ملف تعريف الحساب نفسه.

## التحليل باستخدام Juntei { #parse-with-juntei }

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

CSV هو تنسيق الملف الافتراضي. باستخدام `-t csv` أو `-t json` أو `-t jsonl` دون `-o`، تُكتب السجلات
إلى stdout. وعند غياب الخيارين، يُعرض ملخص فقط: ملفات السجل، وأسطر التجميعات، ومجلدات بيئة التشغيل،
والمستخدمون، والبرامج. أضف `-C` لاستبدال ناتج موجود. ولا يُكتب الإخراج أبدًا فوق أحد ملفات الإدخال، حتى
مع `-C`.

يكتب Juntei سجلًا واحدًا لكل ملف سجل، بترتيب المسار. فملف السجل سجل واحد للتشغيل الذي كتبه آخر مرة: يعطي
اسم الملف البرنامج، وتعطي المجلدات المستخدم وبيئة التشغيل. وتصبح أسطره قوائم. ولو كُتب سجل لكل سطر لتكرر
البرنامج والمستخدم في كل صف، ولبدا البرنامج الذي يحمّل تجميعات كثيرة كأنه أحداث كثيرة.

مع `-f`، يُقرأ أي ملف بوصفه سجل استخدام. ويُقرأ المستخدم من المجلدات التي تعلو الملف في مساره المطلق، لذا
يحتفظ السجل المُمرَّر بـ `-f` بمستخدمه. ولا يوقف التلف التشغيل: الملف الفارغ، والملف المكوّن من بايتات NUL،
والسطر الأخير المقطوع، وحشو NUL، ونص UTF-16 أو علامة ترتيب البايتات (ولا تكتبهما بيئة التشغيل)، وفواصل
الأسطر LF، والبايتات التي ليست UTF-8، وأنواع الأسطر غير المعروفة، والأسطر المشوّهة، والإشارات إلى سياقات
غير معلنة، كلها تحتفظ بما أمكن قراءته، ويذكر `Problems` ما كان خاطئًا. ويُقرأ الملف حتى 1 MiB.

## حقول الإخراج { #output-fields }

| الحقل | التفسير |
|---|---|
| `ExecutableName` | اسم ملف السجل دون `.log`: اسم ملف صورة البرنامج، مثل `powershell.exe`. |
| `User` | الحساب الذي يحتوي ملف تعريفه على السجل: اسم المجلد ضمن `Users` أو `ServiceProfiles`، أو `SYSTEM` لملف تعريف النظام (`SYSTEM (SysWOW64)` لنسخته ذات 32 بت). فارغ عندما لا يكون السجل تحت `AppData\Local` لملف تعريف ما. |
| `UserSource` | `ProfilePath` عندما يُقرأ `User` من المجلدات، وإلا فهو فارغ. |
| `Package` | مجلد الحزمة لسجل تطبيق محزّم (`Packages\<package>\AC`). |
| `Architecture` | `x64` أو `x86` أو `ARM64`، أي بيئة التشغيل التي تكتب في المجلد. |
| `RuntimeFolder` | `CLR_v4.0` أو `CLR_v4.0_32` أو `CLR_v4.0_ARM64` أو اسم مجلد `CLR_` آخر. |
| `AssemblyCount` | عدد أسطر التجميعات (`2` و`3`). |
| `NativeImageCount` | عدد التجميعات المحمّلة من صور أصلية (أسطر `3`). |
| `AssemblyNames` | الأسماء البسيطة للتجميعات (أو اسم ملف بيانات التعريف)، بترتيب السجل. |
| `Assemblies` | أسماء العرض للتجميعات (أو مسارات ملفات بيانات التعريف) كما كُتبت. |
| `NativeImages` | مسارات الصور الأصلية في أسطر `3`. |
| `Contexts` | سياقات الربط: `0: fusion, GAC; 1: WinRT, NotApp`. |
| `SourceFile` | ملف السجل، نسبةً إلى مجلد الإدخال. |
| `Problems` | ملف فارغ أو تالف، أو ترميز آخر، أو سطر مشوّه، أو سياق غير معلن، أو صور أصلية لمعمارية غير معمارية المجلد. لا تُخفِها. |

يضم CSV عناصر القوائم بـ `; `. وفي JSON وJSONL، تكون `AssemblyNames` و`NativeImages` و`Problems` قوائم من
السلاسل، و`Assemblies` قائمة من الكائنات تحتوي على `Line` و`Assembly` و`Name` و`Version` و`Culture`
و`PublicKeyToken` و`NativeImage` و`Context` (رقم السياق)، و`Contexts` قائمة من الكائنات تحتوي على `Line`
و`ID` و`Binder` و`Scope`. والقيم الفارغة `null`.

## سلوك الجدول الزمني { #timeline-behavior }

يحفظ `auto-parse` السجلات بوصفها `ProcessExecution/CLRUsageLogs.csv` (أو `.json`/`.jsonl`) ويضيفها إلى
الجدول الزمني المدمج `-j`. ولا ينشئ `super-timeline` منها أي أحداث، لأن ملفات السجل لا تحتوي على أوقات؛
وتبقى السجلات في المدخلات المحللة. ولوضع ملف سجل على جدول زمني، استخدم سجلات `$MFT` ودفتر يومية USN الخاصة
بملفه.

## استراتيجية التحقيق { #investigation-strategy }

1. اسرد البرامج حسب المستخدم، وابحث عن أسماء ليست من برامج .NET الخاصة بـ Windows نفسه، أو عملت بحساب لم
   تكن تتوقعه.
2. اقرأ أسماء التجميعات: فهي تُظهر مكتبات .NET التي استخدمها البرنامج، مثل
   `System.Management.Automation` (محرك PowerShell) أو `System.DirectoryServices` أو `System.Net.Http`.
3. اعثر على وقتي الإنشاء والتعديل لكل ملف سجل وعلى سجلات دفتر يومية USN الخاصة به باستخدام
   `parse-ntfs mft` و`parse-ntfs usn-journal`.
4. قارن الأسماء بـ [Prefetch](prefetch.md) و[Amcache](amcache.md) و[BAM](bam.md) وأحداث إنشاء العمليات
   (Security 4688 أو Sysmon 1) للعثور على مسار البرنامج وأوقات تشغيله الأخرى.

## الإصدارات المختبرة { #tested-versions }

تستخدم الاختبارات سجلات كتبتها بيئة التشغيل على جهاز افتراضي مختبري يعمل بنظام Windows 11 الإصدار 26H2
(البنية 26300، ARM64) مع `clr.dll` 4.8.10011.0، لبرامج اختبار صغيرة بأسماء مختلَقة ولـ Windows PowerShell.
وقد عملت البرامج من جلسة WinRM، ومن جلسة المستخدم المسجّل دخوله، ومن مشاركة شبكة، ومن `%TEMP%`، وبحسابات
SYSTEM وLocalService وNetworkService، وفي بيئات التشغيل x64 وx86 وARM64. وانتهت إنهاءً طبيعيًا وغير طبيعي،
وعملت مرة أخرى خلال 24 ساعة وبعدها، وحمّلت من 3 إلى أكثر من 500 تجميع من GAC. وتغطي السجلات الاصطناعية
الملفات التالفة والمحوّلة ومجلد تطبيق محزّم. ويعطي قارئ منفصل مكتوب بلغة Python القيمة نفسها في كل حقل من
كل سجل. راجع [التحقق من المحللات](../resources/validation.md#net-clr-usage-logs).

## مزيد من التفاصيل { #further-details }

- [Prefetch](prefetch.md) و[Amcache](amcache.md) و[BAM](bam.md): آثار أخرى لتشغيل البرامج
- [جدول الملفات الرئيسي ($MFT)](mft.md) و[دفتر يومية USN](usn-journal.md): أوقات ملفات السجل
- [Microsoft: ‏Ngen.exe ومهمة الصور الأصلية](https://learn.microsoft.com/en-us/dotnet/framework/tools/ngen-exe-native-image-generator#native-image-task)
- [bohops: Investigating .NET CLR Usage Log Tampering Techniques For EDR Evasion](https://bohops.com/2021/03/16/investigating-net-clr-usage-log-tampering-techniques-for-edr-evasion/)
