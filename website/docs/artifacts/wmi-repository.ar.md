# مستودع WMI { #wmi-repository }

**ما الحدث الذي سيؤدي إلى تشغيل أمر أو نص برمجي محفوظ، وماذا سيشغّل؟**

تسمح أدوات إدارة Windows ‏(WMI) للمسؤول بتحديد إجراء عند تحقق شرط معين. مثلاً، قد يؤدي تغيير خدمة إلى تسجيل رسالة. ويمكن أن يحتفظ Windows بالاشتراك بعد إعادة التشغيل. افحص الشرط والإجراء والحساب معاً قبل الحكم على ما إذا كان السلوك متوقعاً.

**وجود اشتراك في الفهرس لا يثبت أنه مفعّل أو أنه نُفّذ من قبل.**

## جمع نسخة متسقة { #collection }

احتفظ بملف البيانات والفهرس وجميع ملفات التعيين المتاحة من الجهاز نفسه واللقطة نفسها معاً. يلزم ملف تعيين واحد صالح على الأقل. قد تشير نسخة احتياطية من وقت آخر إلى صفحات مختلفة. اعمل على نسخة دون إعادة إنشاء المستودع.

```text
Windows\System32\wbem\Repository\
├── OBJECTS.DATA
├── INDEX.BTR
├── MAPPING1.MAP
├── MAPPING2.MAP
└── MAPPING3.MAP
```

## التحليل باستخدام Juntei { #parsing }

استخدم `-d` للبحث داخل المجلدات الفرعية أو `-f` لملف بيانات واحد. حدد `--computer` فقط إذا كان المصدر جهازاً واحداً معروفاً. عند استخدام `-t` دون `-o` تُرسل السجلات إلى المخرجات القياسية. تنسيق الملفات الافتراضي هو CSV. يناسب JSONL النصوص البرمجية المتعددة الأسطر.

```bash
juntei parse-file wmi-repository -d evidence/ -o wmi.csv
juntei parse-file wmi-repository -f Repository/OBJECTS.DATA --computer LAB01 -o wmi.jsonl -t jsonl
juntei auto-parse -d evidence/ -o parsed/ -j combined.jsonl
```

`auto-parse` → `parsed/<host>/Persistence/WMIRepository.csv` · `WMIRepository-logs.txt`

## تتبّع اشتراك { #subscriptions }

ابدأ بصفوف `Binding`. ضمن الجهاز وملف المصدر نفسيهما، طابق `FilterRecordID` و`ConsumerRecordID` مع `RecordID`. يحدد المرشح ما سيراقبه Windows ويحدد المستهلك الإجراء. قد تختلف مساحة الأسماء المراقبة عن تلك التي تخزن الاشتراك.

```bash
jq -c 'select(.RecordType == "Binding") | {SourceFile, RecordID, FilterRecordID, ConsumerRecordID}' wmi.jsonl
```

`tests/wmi_repository_cli.rs` · `LAB01` · `root\Lab`

| `RecordType` | `RecordID` | الحقل |
| --- | --- | --- |
| `Binding` | `9.108` | `FilterRecordID = 6.106` · `ConsumerRecordID = 7.107` |
| `Filter` | `6.106` | `EventNamespace = root\Other` · `Query = SELECT * FROM Example` |
| `Consumer` | `7.107` | `Name = Viewer` · `ScriptingEngine = Demo` |

`Resolved` · `Unresolved` · `Ambiguous` · `MissingReference` · `UnsupportedReference`

تُحفظ النصوص الأصلية للمراجع المفقودة والبعيدة والملتبسة وغير المدعومة. قد يعني غياب الهدف أن الجمع لم يكتمل. تجنب ربط سجلات من نسخ مختلفة أو بناء على تشابه الأسماء.

قد يسجل النظام مجموعة المسؤولين بدلاً من الشخص الذي أنشأ الاشتراك. وقد تختلف هوية المنشئ عن حساب التنفيذ والمستخدم المسجل دخوله.

قارن الإجراء بقائمة البرامج المتوقعة. ابحث عن التسجيل في سجل نشاط WMI أو أحداث Sysmon من 19 إلى 21. لإثبات التنفيذ ابحث بشكل مستقل عن إنشاء عملية مثل Security 4688 أو Sysmon 1. تعامل مع كل النصوص البرمجية على أنها بيانات غير موثوقة.

## حقول المخرجات { #fields }

| الحقل | طريقة التفسير |
| --- | --- |
| `RecordType`, `State` | نوع الصف وحالة فك الترميز. تصف الفئة البنية ويحمل المثيل القيم. |
| `Comp`, `CompSource` | الجهاز ومصدر اسمه. يسجل التحليل التلقائي طريقة اكتشاف الجهاز. يبقى الحقل فارغاً عند تعذر تحديده. |
| `User`, `UserSource`, `CreatorSID` | معرّف SID للمنشئ وتسميته المعروفة إن توفرت. يبقى المعرّف رقمياً إذا تعذر تفسيره. |
| `Namespace`, `NamespaceSource`, `ChildNamespace` | مساحة الأسماء وأساس تحديدها والمسار الكامل لمساحة الأسماء الفرعية. |
| `NamespaceOwnerSID`, `NamespaceDACL` | المالك والأذونات التقديرية في واصف أمان مساحة الأسماء بترتيبها المسجل. أقنعة الوصول قيم رقمية لحقوق WMI. تبقى البايتات الأصلية ضمن الخصائص. |
| `Class`, `SuperClass`, `Name` | الفئة والفئة الأم واسم المثيل إن وُجد. |
| `EventNamespace`, `QueryLanguage`, `Query`, `EventAccess` | مصدر الحدث ولغة الاستعلام والشرط وقيد الوصول الذي يحدده المرشح. |
| `ExecutablePath`, `CommandLineTemplate` | البرنامج التنفيذي وقالب الأمر كما تم تخزينهما. قد تتضمن الوسائط قيماً قابلة للاستبدال. |
| `ScriptingEngine`, `ScriptFileName`, `ScriptText` | محرك النصوص البرمجية وملف النص المشار إليه والمحتوى المضمن. لا يتضمن اسم الملف وحده محتوياته. |
| `Filter`, `Consumer`, `MaintainSecurityContext` | مسارا المرشح والمستهلك الأصليان وما إذا كان يجب الاحتفاظ بسياق الأمان. |
| `FilterStatus`, `FilterRecordID`, `ConsumerStatus`, `ConsumerRecordID` | نتيجة تحديد كل طرف ومعرّف السجل المحلي عند وجود تطابق وحيد. |
| `ClassTimeUTC`, `InstanceTime1UTC`, `InstanceTime2UTC` | أوقات الترويسة بالتوقيت العالمي المنسق. ليست أوقات إنشاء. راجع [التعامل مع الخط الزمني](#timeline-behavior). |
| `Properties` | أنواع الخصائص المعلنة للفئات أو القيم ذات الأنواع المحددة للمثيلات. يخزن CSV الكائن نفسه بتنسيق JSON في خلية واحدة. يشير `CIMObjectOffset` إلى موضع في منطقة البيانات. لا يفك المحلل ترميز الكائنات المضمنة بشكل متكرر. |
| `SourceFile`, `IndexFile`, `MappingFile`, `MappingGeneration` | مسار المصدر النسبي وأسماء الملفات المرافقة في المجلد نفسه. يُختار أحدث جيل صالح من ملفات التعيين. |
| `IndexKey`, `IndexPage`, `RecordID` | مسار الفهرس وصفحة الفهرس المنطقية وهوية الكائن (صفحة الكائن المنطقية ومعرّف الإدخال). ضمّن ملف المصدر في الهوية. |
| `LogicalPage`, `Offset`, `Size` | صفحة الكائن المنطقية والإزاحة الفعلية لأول جزء بالبايت والطول المفهرس بالبايت. قد لا تكون الصفحات التالية متجاورة. |
| `Problems` | أخطاء القراءة أو فك الترميز. راجعها قبل اعتبار القيمة المفقودة دليلاً على غيابها. |

## التعامل مع الخط الزمني { #timeline-behavior }

لا تدل أوقات الترويسة على وقت إنشاء الكائن أو تغييره. في اختبارات على Windows 11، حصلت كل فئة ومثيل كُتبا أثناء تشغيل خدمة WMI على الوقت الذي فتحت فيه الخدمة المستودع، مضافاً إليه 100 نانوثانية لكل عملية كتابة. وأظهر كائن أُنشئ بعد بدء الخدمة بأيام وقت البدء. يكرر `InstanceTime2UTC` قيمة `ClassTimeUTC` لفئة المثيل.

لا يدل `ClassTimeUTC` و`InstanceTime1UTC` إلا على أن Windows كتب الكائن آخر مرة في ذلك الوقت أو بعده. لذلك لا يضع `super-timeline` صفوف WMI على الخط الزمني ويحسبها ضمن السجلات غير المؤقتة. لتحديد وقت التسجيل، ابحث في سجل نشاط WMI أو أحداث Sysmon من 19 إلى 21.

## التغطية والحدود { #limits }

يستخدم Juntei خريطة الكائنات وخريطة الفهرس من الملف نفسه معًا. عند اختلاف نسخ الجيل نفسه يفضّل الزوج المكتمل، ثم الزوج الذي يتيح فك ترميز أكبر عدد من السجلات. ولا يجرّب جيلًا أقدم إلا إذا تعذّر فك ترميز أي كائن من الجيل الأحدث. ويُعدّ الجرد غير مكتمل أيضًا إذا تعذّرت قراءة أحد ملفات الخرائط، لأن جيله غير معروف وقد يكون الأحدث. راجع `MappingFile` و`Problems` لمعرفة النسخة المستخدمة وسبب اختيارها.

يتحقق Juntei عند مقارنة النسخ من الطوابع الزمنية ومعرّفات الأمان (SID) للمنشئين وأذونات مساحات الأسماء. إذا تساوى عدد السجلات وعدد المشكلات، يُفضِّل النسخة التي أمكن فيها تحديد طرفي أكبر عدد من الارتباطات، ثم يقارن العدد الإجمالي للأطراف التي أمكن تحديدها. إذا استمر التعادل، يختار أول ملف بحسب ترتيب أسماء الملفات ويُبلغ عن التعادل.

تعني `Indexed` أن السجل متاح عبر الفهرس المختار. تشير `IndexWithWarnings` إلى مشكلة في المستودع. تحتفظ `Partial` بالحقول المقروءة. تدل `Undecoded` على مشكلة في المدخلات أو الكائن. لا تميز هذه الحالات الاشتراكات النشطة حالياً من المحذوفة.

يبحث [Persistence Hunter](../persistence-hunter/index.md#wmi_event_subscription) بشكل منفصل في البيانات الخام عن سلاسل معينة قد تبقى بعد الحذف. قد تضيع الأدلة القديمة عند إعادة بناء المستودع أو إعادة استخدام الصفحات. لا تسرد أي من الطريقتين موفري WMI العاملين حالياً.

يدعم القارئ تنسيق 2.2 منذ Vista بمعرّفات من 64 حرفاً. لا يدعم تنسيق XP القديم. تزداد حدود اجتياز الفهرس وحجم البيانات المفكوكة مع حجم ملفات المستودع، لذا يُقرأ مستودع الخادم الكبير بالكامل. عمق الوراثة محدود أيضاً. ويُذكر في المخرجات أي حد يتم بلوغه.

اختُبر على Windows 7 وWindows 10 22H2 وWindows 11 وWindows Server 2016 و2019.

## مزيد من التفاصيل { #further-details }

- [`parse-file wmi-repository`](../commands/execution.md#parse-file-wmi-repository) · [مستودع WMI](../resources/validation.md#wmi-repository)
- Microsoft Learn · [WMI](https://learn.microsoft.com/en-us/windows/win32/wmisdk/receiving-events-at-all-times) · [`__EventFilter`](https://learn.microsoft.com/en-us/windows/win32/wmisdk/--eventfilter) · [`__FilterToConsumerBinding`](https://learn.microsoft.com/en-us/windows/win32/wmisdk/--filtertoconsumerbinding)
- [Sysmon 1, 19–21](https://learn.microsoft.com/en-us/sysinternals/downloads/sysmon) · [Security 4688](https://learn.microsoft.com/en-us/windows/security/threat-protection/auditing/event-4688)
- [Joachim Metz, dtformats](https://github.com/libyal/dtformats/blob/main/documentation/WMI%20repository%20file%20format.asciidoc) · [Mandiant FLARE, python-cim](https://github.com/mandiant/flare-wmi/tree/master/python-cim) · [Sootmark WMI](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)
