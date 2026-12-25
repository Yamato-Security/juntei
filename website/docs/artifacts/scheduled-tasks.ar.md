# ملفات المهام المجدولة { #scheduled-task-files }

## ما الذي تسجله الملفات { #what-the-files-record }

يحتفظ Task Scheduler 2.0 ‏(Windows Vista والإصدارات الأحدث) بكل مهمة مسجّلة في ملف XML تحت
`C:\Windows\System32\Tasks`. ويحمل الملف اسم المهمة دون امتداد، داخل مجلدات تطابق مجلدات المهمة نفسها:
فالمهمة `\Microsoft\Windows\Defrag\ScheduledDefrag` هي الملف
`Tasks\Microsoft\Windows\Defrag\ScheduledDefrag`. والملفات بترميز UTF-16LE مع علامة ترتيب البايتات.
ويُصدِّر `schtasks /query /xml` ووحدة تحكم Task Scheduler ملفات XML نفسها.

يتبع كل ملف مخطط Task Scheduler من Microsoft:

- **`RegistrationInfo`**: معرّف URI للمهمة (اسمها)، ومؤلفها، ووصفها، وتاريخ تسجيلها، ومصدرها، وإصدارها،
  ووثائقها، وواصف الأمان الخاص بها.
- **`Triggers`**: متى تبدأ المهمة: في وقت محدد، أو وفق جدول يومي أو أسبوعي أو شهري، أو عند بدء تشغيل النظام،
  أو عند تسجيل الدخول، أو عند الخمول، أو عند وقوع حدث في سجل الأحداث، أو عند تسجيل المهمة، أو عند تغيّر حالة
  الجلسة (الاتصال أو قطع الاتصال أو القفل أو إلغاء القفل)، وفي المهام المضمّنة في Windows 8 والإصدارات الأحدث،
  عند تغيّر حالة WNF. ولكل مشغّل حدّا بدء وانتهاء (start/end boundary) اختياريان يحددان متى يصبح نشطًا ومتى
  تنتهي صلاحيته، إضافةً إلى التكرار والتأخيرات والحد الزمني.
- **`Principals`**: الحساب الذي تعمل به المهمة (مستخدم أو مجموعة)، ونوع تسجيل الدخول (logon type) ومستوى
  الامتيازات (run level).
- **`Settings`**: هل المهمة ممكّنة ومخفية، وحدّها الزمني، وإعدادات الخمول والشبكة والطاقة وإعادة التشغيل،
  وغير ذلك.
- **`Actions`**: ما تشغّله المهمة: برامج مع وسيطاتها ومجلد العمل، ومعالجات COM (معرّف فئة وبيانات)، وفي الأنظمة
  القديمة، رسائل بريد إلكتروني ومربعات رسائل.

<span class="evidence-strength">أفضل استنتاج:</span> سُجّلت على الحاسوب مهمة بهذا التعريف: تعمل هذه الإجراءات
بهذا الحساب عندما تنطلق هذه المشغّلات. ولا يُظهر الملف ما إذا كانت المهمة قد عملت ولا متى.

## الموقع والجمع { #location-and-collection }

```text
C:\Windows\System32\Tasks\<folder>\<task name>
```

اجمع شجرة `Tasks` كاملة مع خلية `SOFTWARE` (إذ يحتفظ مفتاحها `TaskCache` بجانب سجل Windows من كل مهمة
وبأوقات آخر تشغيل لها) وسجل الأحداث `Microsoft-Windows-TaskScheduler/Operational`. ويقرأ إدخال المجلد
و`auto-parse` كل ملف تحت كل مجلد `Windows\System32\Tasks`. وعندما يكون مجلد `-d` نفسه باسم `Tasks` (مجلد
`Tasks` منسوخ)، يُقرأ كل ملف فيه وتبدأ أسماء المهام منه. ويقرأ `-f` ملف مهمة واحدًا أو ملف XML مُصدَّرًا من
أي مكان؛ وخارج مجلد `Tasks` تُسمّى المهمة بمعرّف URI الخاص بها.

لا يقرأ Juntei بعدُ ملفات `.job` الخاصة بـ Task Scheduler 1.0 في `C:\Windows\Tasks`.

## تحذيرات للمحلل { #analyst-cautions }

- **تاريخ التسجيل هو ما كتبه البرنامج الذي سجّل المهمة.** يأتي `RegistrationInfo/Date` من XML، لا من
  نظام الملفات. وتكتب وحدة التحكم و`schtasks /create` عادةً وقت التسجيل، لكن برنامج التثبيت أو أداة المهاجم
  قد لا يكتبانه أصلًا أو يكتبان أي قيمة، وكثيرًا ما تحمل المهام المضمّنة تواريخ قديمة (من 2005 إلى 2010) تعود
  إلى الوقت الذي كتبتها فيه Microsoft.
- **معظم الأوقات بلا إزاحة.** يُكتب تاريخ التسجيل وحدود المشغّلات بصيغة تواريخ XML. ومن دون إزاحة تكون
  بالتوقيت المحلي للحاسوب؛ وتعني `Z` التوقيت UTC، ولبعضها إزاحة مثل `-08:00`. ويحتفظ Juntei بكل قيمة كما
  كُتبت، ويذكر أساسها في `RegistrationTimeZone` وفي `StartBoundaryTimeZone` أو `EndBoundaryTimeZone`
  لكل حد (`Local` أو `UTC` أو الإزاحة).
- **المشغّل جدول زمني، لا تنفيذ.** حد البدء هو الوقت الذي يصبح فيه المشغّل نشطًا، وقد يسبق تسجيل المهمة أو
  يليه بوقت طويل. ولا يدل على أن المهمة عملت. ووقت آخر تشغيل ونتيجته موجودان في [TaskCache](taskcache.md)؛
  ويدوّن سجل Task Scheduler كل تشغيل (الأحداث 100 و102 و200 و201).
- **قد يختلف الملف عن سجل Windows.** يحتفظ Task Scheduler بنسخة من كل مهمة في `TaskCache`. وبعد العبث،
  أو التسجيل غير المكتمل، أو التلف، قد توجد المهمة في أحدهما دون الآخر، أو تكون لها إجراءات مختلفة في كل منهما.
  قارن بينهما: تشترك صفوف الإجراءات في هذا الأمر وفي `parse-registry taskcache` في `TaskName`
  و`ActionIndex` الذي يبدأ من الصفر.
- **`Hidden` هنا هو إعداد المهمة.** يُخفي `Settings/Hidden` المهمة في وحدة التحكم ما لم يُختر
  "Show Hidden Tasks". وتستخدمه مهام مضمّنة كثيرة. أما `Hidden` في TaskCache فشيء مختلف: مهمة غُيّرت
  إدخالاتها في سجل Windows لإخفائها.
- **الأسماء والمؤلفون والأوصاف نص حر.** تستخدم المهام المضمّنة سلاسل موارد مثل
  `$(@%SystemRoot%\system32\defragsvc.dll,-801)`. ويستطيع كل من يسجّل مهمة أن يكتب أي مؤلف، لذا قد تدّعي
  مهمةٌ أنها من Microsoft وتقع في المجلد `\Microsoft\`.
- **معرّف URI الذي لا يطابق مسار الملف** يعني أن الملف أُعيدت تسميته أو نُسخ إلى المجلد باسم آخر. وتكون
  قيمة `PathMatchesURI` هي `false`، ويسرد الملخص هذه المهام. ولبعض المهام المضمّنة معرّف URI بلا شرطة مائلة
  عكسية في بدايته، ولا يُعدّ ذلك اختلافًا.
- **الحساب هو حساب الكيان الأمني (principal).** تعمل الإجراءات بالكيان الأمني الذي يسمّيه `Context` الخاص
  بها، أو بالكيان الأمني الوحيد عند غياب `Context`. و`User` هو مستخدم ذلك الكيان الأمني، أو مجموعته إن لم
  يكن له مستخدم (ويوضح `UserSource` أيهما). ويسمّي Juntei معرّفات SID المعروفة مثل `S-1-5-18`
  ‏(`NT AUTHORITY\SYSTEM`) و`S-1-5-4` ‏(`INTERACTIVE`)؛ وتبقى معرّفات SID الأخرى كما كُتبت. وتعني القيمة
  `Password` في `LogonType` أن كلمة مرور خُزّنت عند تسجيل المهمة، وتعني القيمة `HighestAvailable` في
  `RunLevel` تشغيل المهمة بأعلى امتيازات الحساب (أي بامتيازات مرتفعة إن كان الحساب مسؤولًا).
- **إجراء معالج COM يشغّل ملف DLL.** ابحث عن معرّف الفئة الخاص به في خلية `SOFTWARE`
  ‏(`Classes\CLSID\{…}\InprocServer32`) لمعرفة أي ملف هو.
- **إجراءات البريد الإلكتروني والرسائل قديمة.** لم يعد Windows 8 والإصدارات الأحدث تدعمها؛ ووجود أحدها في
  مهمة سُجّلت حديثًا أمر غير معتاد.
- **التلف لا يُضيّع ما قُرئ.** يعطي الملف المبتور أو ذو XML المعطوب سجلًا بالقيم التي قُرئت قبل موضع التلف،
  ويذكر `Problems` أين توقفت القراءة. وتُحفظ العناصر والسمات غير الموجودة في المخطط كما كُتبت في
  `UnknownXML`. أما الملفات التي ليست XML لمهام (ملف فارغ، أو نوع آخر من XML) فتُذكر أسماؤها في الإخراج على
  أنها لم تُقرأ، وتُحصى في الملخص.

## التحليل باستخدام Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file scheduled-tasks <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Windows\System32\Tasks folders (or read a copied Tasks folder)
  -f, --file <FILE>      Parse one task file or exported task XML

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file scheduled-tasks -d evidence/ -o scheduled-tasks.csv
juntei parse-file scheduled-tasks -d evidence/ -t jsonl | jq 'select(.Hidden == true)'
juntei parse-file scheduled-tasks -f exported-task.xml -t json
```

CSV هو تنسيق الملف الافتراضي. باستخدام `-t csv` أو `-t json` أو `-t jsonl` دون `-o`، تُكتب السجلات
إلى stdout. وعند غياب الخيارين، يُعرض ملخص فقط: المهام (مع عدد المعطّل منها والمخفي)، والإجراءات والمشغّلات
بحسب النوع، والحسابات التي تعمل بها المهام، والمهام التي لا يطابق معرّف URI الخاص بها مسارها، وما تشغّله كل
مهمة خارج `\Microsoft\`. أضف `-C` لاستبدال ناتج موجود. ولا يُكتب الإخراج أبدًا فوق أحد ملفات الإدخال، حتى
مع `-C`.

يكتب Juntei **سجلًا واحدًا لكل إجراء**، مهمةً بعد مهمة بترتيب المسارات. فالمهمة ذات الإجراءات الثلاثة تعطي
ثلاثة سجلات، والمهمة التي لا إجراءات لها تعطي سجلًا واحدًا مع ذلك. ويحمل كل سجل المهمة كاملة، لذا فإن تصفية
السجلات بحسب أمر أو حساب أو إعداد تجد المهمة دون ربط (join)، وتتوافق الصفوف مع صفوف TaskCache. وتأتي
المشغّلات في `Triggers` على هيئة جمل، مثل
`Every 2 weeks on Monday and Friday from 2024-03-04T22:30:00-05:00` أو
`At logon of any user, delay 30 seconds`، وكاملةً في `TriggerDetails`.

القراءة محدودة: لا تُقرأ الملفات الأكبر من 8 MiB، ويُقرأ الملف حتى 65,536 عنصرًا، وبعمق 128 مستوى، وحتى 256
من كلٍّ من المشغّلات والإجراءات والكيانات الأمنية، و256 عنصرًا غير معروف بطول يصل إلى 16,384 محرفًا لكل
منها. ولا يُستخدم تعريف نوع المستند (document type declaration)، ولا تُوسَّع كيانات XML ‏(entities) أبدًا.

## حقول الإخراج { #output-fields }

| الحقل | التفسير |
|---|---|
| `RegistrationDate` | `RegistrationInfo/Date` كما كُتب. فارغ عندما لا يكون للمهمة تاريخ تسجيل. ليس وقتًا من نظام الملفات، وليس دليلًا على وقت إنشاء المهمة. |
| `RegistrationTimeZone` | أساس التاريخ: `Local` (بلا إزاحة؛ التوقيت المحلي للحاسوب)، أو `UTC`، أو الإزاحة (`+09:00`). فارغ عندما لا تكون القيمة تاريخًا. |
| `TaskName` | مسار المهمة تحت مجلد `Tasks` ‏(`\Microsoft\Windows\Defrag\ScheduledDefrag`). وخارج مجلد `Tasks`، معرّف URI الخاص بها (أو اسم الملف إن لم يكن لها URI). |
| `Enabled`، `Hidden` | `Settings/Enabled` و`Settings/Hidden` الخاصان بالمهمة، مع القيم الافتراضية في المخطط (ممكّنة، وغير مخفية) عندما لا يذكرهما الملف. فارغ عندما لا تكون القيمة true أو false. |
| `ActionIndex` | موضع الإجراء في المهمة، بدءًا من 0. فارغ للمهمة التي لا إجراءات لها. |
| `ActionCount` | عدد إجراءات المهمة. |
| `ActionType` | `Exec` أو `ComHandler` أو `SendEmail` أو `ShowMessage` (ولا يظهر اسم آخر إلا في ملف تالف أو مختلَق، ويُبلغ عنه `Problems`). |
| `Command`، `Args`، `WorkingDirectory` | أمر إجراء البرنامج ووسيطاته ومجلد عمله، كما كُتبت: لا تُوسَّع متغيرات البيئة. |
| `COM-ClassID` | معرّف فئة معالج COM. |
| `ActionData` | بيانات معالج COM (نص XML الخاص بها كما كُتب عندما تحتوي على عناصر)، أو `From -> To: Subject` للبريد الإلكتروني، أو `Title: Body` للرسالة. |
| `User` | الحساب الذي تعمل به الإجراءات، مع تسمية معرّفات SID المعروفة. |
| `UserSource` | `Principal UserId` أو `Principal GroupId`. |
| `LogonType`، `RunLevel` | نوع تسجيل الدخول للكيان الأمني (`InteractiveToken`، `Password`، `S4U`، …) ومستوى امتيازاته (`LeastPrivilege` أو `HighestAvailable`). |
| `Triggers` | كل مشغّل بالكلمات، بترتيب الملف. وتُعلَّم الحدود التي لا إزاحة لها بـ `(local time)`. |
| `Author`، `Description`، `URI` | تفاصيل التسجيل كما كُتبت. |
| `PathMatchesURI` | ما إذا كان معرّف URI هو مسار المهمة (مع تجاهل الشرطة المائلة العكسية في البداية وحالة الأحرف). فارغ مع `-f` خارج مجلد `Tasks` أو عند غياب URI. |
| `TaskSource`، `TaskVersion`، `Documentation` | `RegistrationInfo/Source` و`Version` و`Documentation`. |
| `SecurityDescriptor` | `RegistrationInfo/SecurityDescriptor`، وهو سلسلة SDDL كما كُتبت. |
| `Context` | معرّف الكيان الأمني الذي يسمّيه `Context` الخاص بالإجراءات. |
| `UserID`، `GroupID` | `UserId` و`GroupId` لذلك الكيان الأمني كما كُتبا. |
| `Settings` | كل إعداد كما كُتب (`"true"`، `"PT72H"`)، والإعدادات المتداخلة (`IdleSettings`، `NetworkSettings`، `RestartOnFailure`، `MaintenanceSettings`) بوصفها كائنات. |
| `TriggerDetails` | كائن واحد لكل مشغّل: `Type` و`ID` وكل قيمة كما كُتبت، و`StartBoundaryTimeZone` و`EndBoundaryTimeZone`، والجداول الزمنية، والتكرار، و`Subscription` و`ValueQueries` لمشغّل الأحداث. ويأتي `UserID` مع اسمه في `User`. |
| `PrincipalDetails` | كائن واحد لكل كيان أمني، مع كل قيمة والاسم في `User` أو `Group`. |
| `ActionDetails` | كل قيم إجراء السجل (بما فيها `HeaderFields` و`Attachments` للبريد الإلكتروني). |
| `TaskData` | العنصر `Data` الخاص بالمهمة نفسها. |
| `UnknownXML` | العناصر والسمات غير الموجودة في المخطط، أو الموجودة في مساحة أسماء أخرى، كما كُتبت، مع موضعها (`Task/Settings: <Shiny>true</Shiny>`). |
| `Format`، `FormatVersion` | `XML` والسمة `version` للعنصر `<Task>`: إصدار المخطط الذي حُفظت المهمة له. |
| `SourceFile` | ملف المهمة، نسبةً إلى مجلد الإدخال (أو اسمه مع `-f`). |
| `Problems` | أخطاء XML وموضع توقف القراءة، والقيم التي ليست تواريخ أو قيمًا منطقية، والأوامر أو معرّفات الفئات المفقودة، و`Context` لا يسمّي أي كيان أمني، ووجود أكثر من كيان أمني، والنص الذي ليس UTF-16 أو UTF-8 صالحًا. لا تُخفِها. |

وفي CSV تُضم قوائم النصوص بالفاصل `; `، وتكون التفاصيل JSON مضغوطًا. وتحتفظ JSON وJSONL بالحقول نفسها:
`Enabled` و`Hidden` و`PathMatchesURI` قيم منطقية، و`ActionIndex` و`ActionCount` أرقام، و`Triggers`
و`UnknownXML` و`Problems` قوائم، والتفاصيل كائنات وقوائم، والقيم الفارغة `null`.

## سلوك الجدول الزمني { #timeline-behavior }

يحفظ `auto-parse` السجلات بوصفها `Persistence/ScheduledTasks.csv` (أو `.json`/`.jsonl`) ويضيفها إلى
الجدول الزمني المدمج `-j`. وينشئ `super-timeline` حدثًا واحدًا لكل إجراء عند `RegistrationDate` الخاص
بمهمته، هو `Scheduled task registration date (as written in the task)`، مع اسم المهمة بوصفه المسار،
والحساب بوصفه المستخدم، والأمر أو معرّف الفئة في التفاصيل. والتاريخ الذي لا إزاحة له توقيت محلي ويحتاج إلى
`--assume-offset`. وتبقى المهمة التي لا تاريخ تسجيل لها في الإخراج المحلل فقط. ولا تصبح حدود المشغّلات
أحداثًا أبدًا: فهي جداول زمنية، لا أشياء حدثت.

## استراتيجية التحقيق { #investigation-strategy }

1. اقرأ في الملخص قائمة الأوامر التي تشغّلها المهام خارج `\Microsoft\`، ثم ابحث عن مهام داخل `\Microsoft\` لا يكون
   أمرها برنامجًا من برامج Windows.
2. صفِّ السجلات بحثًا عن المهام المخفية، و`LogonType` بقيمة `Password` أو `S4U`، و`RunLevel` بقيمة
   `HighestAvailable`، والأوامر الموجودة في مجلدات يستطيع المستخدم الكتابة فيها (`AppData`، `ProgramData`،
   `Users\Public`، `Temp`) أو التي تشغّل مضيفات البرامج النصية (`powershell -enc`، `cmd /c`، `mshta`،
   `rundll32`، `regsvr32`، `wscript`).
3. تحقّق من فترات التكرار القصيرة ومن مشغّلات تسجيل الدخول وبدء التشغيل والأحداث، التي تُبقي برنامجًا قيد
   التشغيل.
4. قارن مع `parse-registry taskcache` بحسب `TaskName` و`ActionIndex`، وتحقّق من وقت آخر تشغيل ونتيجته
   فيه.
5. اربط اسم المهمة بأحداث Security من 4698 إلى 4702، وبأحداث Task Scheduler ‏106 (التسجيل)، و140
   (التحديث)، و141 (الحذف)، و200 و201 (بدء الإجراء واكتماله)، وبـ Prefetch وأحداث إنشاء العمليات الخاصة بالأمر.

## الإصدارات المختبرة { #tested-versions }

ملفات مهام من Windows 10 وWindows Server 2022 مأخوذة من DFIR Artifact Museum (جميعها، وعددها 204، منها 15
في اختبارات Juntei)، وملفات اصطناعية تغطي كل أنواع المشغّلات والإجراءات، وكل إعداد، وUTF-16 بترتيبَي
البايتات، وUTF-8، والحشو، والعناصر غير المعروفة، والملفات التالفة. وتجد قراءة مستقلة باستخدام ElementTree
في Python القيم نفسها في الملفات العامة الـ 204 جميعها.

## مزيد من التفاصيل { #further-details }

- [ذاكرة التخزين المؤقت لجدولة المهام](taskcache.md): جانب سجل Windows من كل مهمة، مع أوقات آخر تشغيل
- [Persistence Hunter](../commands/persistence-hunter.md): يمنح إجراءات المهام درجات إلى جانب آليات
  الاستمرارية الأخرى
- [Microsoft: مخطط Task Scheduler](https://learn.microsoft.com/en-us/windows/win32/taskschd/task-scheduler-schema)
- [Microsoft: ‏schtasks](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/schtasks)
- [MITRE ATT&CK T1053.005 Scheduled Task](https://attack.mitre.org/techniques/T1053/005/)
- [DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum)
