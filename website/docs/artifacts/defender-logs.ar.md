# سجلات حماية Microsoft Defender { #microsoft-defender-protection-logs }

## ما الذي تسجله السجلات { #what-the-logs-record }

يكتب Microsoft Defender سجلات نصية خاصة به لاستكشاف الأخطاء وإصلاحها، بمعزل عن سجلات الأحداث. وكثيرًا ما
تظل هذه السجلات تحتفظ بما شُغّل وما عُثر عليه بعد أن يُكتب فوق سجلات الأحداث أو تُمسح. ويقرأ
`parse-file defender-logs`:

- **سجلات الحماية** (`MPLog-<date>-<time>.log`):
  - البرامج التي فحص Defender الملفات من أجلها، مع معرّف العملية لكل برنامج والملف الذي استغرق فحصه أطول
    وقت (`EstimatedImpact`)، والأعداد الناتجة عن فحص العمليات (`ProcessCounts`)؛
  - الاكتشافات (`DetectionAdd`، `DetectionEvent`)، وما اتُّخذ حيالها (`DetectionClean`، `ThreatAction`)،
    وعمليات الفحص التي عثرت عليها (`ResourceScan`)؛
  - أسطر الأوامر التي أبلغ عنها Defender (`Threat`، `Lowfi`)، وعمليات الفحص والاكتشافات في ذاكرة العمليات
    (`EmsScan`، `EmsDetection`)؛
  - الملفات التي استُعلم عنها في السحابة، مع قيمتي SHA-1 وSHA-256 الخاصتين بها (`SdnQuery`)، والملفات التي
    حظرها مرشّح نظام الملفات أو لم يتمكن من فحصها (`BlockedFile`، `UnsuccessfulScan`)، والملفات التي توقف
    Defender عن تخزين حكمه عليها مؤقتًا (`FilterCachingDisabled`)، والأسماء الأصلية للملفات
    (`OriginalFileName`)؛
  - بيانات القياس عن بُعد (telemetry) لمراقبة السلوك: عملية مع معرّفها ومسار ملفها التنفيذي وقيمة SHA-256
    وتوقيع السلوك الذي طابقته (`BmTelemetry`)؛
  - استثناءات المسارات والعمليات (`Exclusion`، `ProcessExclusion`)، وإعدادات الحماية في الوقت الحقيقي
    وتغييراتها (`RtpPerf`، `RtpConfigChange`)، وترويسات سجل الخدمة (`LogHeader`).
- **سجلات الاكتشاف** (`MPDetection-<date>-<time>.log`): بدء الخدمة وإيقافها، وإصدارات المنتج والمحرّك
  والتوقيعات (`ServiceStarted`، `ServiceStopped`، `Version`).

معظم الأسطر في هذه السجلات رسائل استكشاف أخطاء خاصة بـ Defender نفسه. ويصدّر Juntei الإدخالات المذكورة
أعلاه.

<span class="evidence-strength">أفضل استنتاج:</span> سجّل Defender الإدخال في الوقت المسجل. والبرنامج
الوارد في إدخال `EstimatedImpact` أو `BmTelemetry` كان قيد التشغيل عندما أجرى Defender الفحص من أجله.
والاكتشاف حكم من المنتج؛ ولا يُظهر أن التهديد قد شُغّل، ولا يُظهر إدخال المعالجة أن التهديد أُزيل بالكامل.

## الموقع والجمع { #location-and-collection }

```text
C:\ProgramData\Microsoft\Windows Defender\Support\MPLog-<date>-<time>.log
C:\ProgramData\Microsoft\Windows Defender\Support\MPDetection-<date>-<time>.log
```

يعثر إدخال المجلد و`auto-parse` على السجلات بأسمائها، في أي مجلد. أما ملفات Defender الأخرى في `Support`،
مثل `MpCmdRun.log`، فهي بتنسيقات أخرى ولا تُقرأ. ويبدأ Defender سجلات جديدة بمرور الوقت ولا يحتفظ إلا
ببعضها، لذا يختلف المدى الزمني الذي تغطيه. اجمع مجلد `Support` بأكمله. ويجمعه Kumade افتراضيًا مع بقية
مجلد Defender.

سجل الاكتشافات والحجر أثران رقميان منفصلان: راجع
[سجل اكتشافات Defender](defender-history.md) و[حجر Defender](defender-quarantine.md).

## تحذيرات للمحلل { #analyst-cautions }

- **الأوقات.** يبيّن `TimeZone` كيف كُتب كل `Time`:
  - `UTC`: يكتب السطر وقتًا ينتهي بـ `Z`، أو وقتًا بإزاحة، فيحوّله Juntei إلى UTC. وتكتب السجلات الأحدث
    أيضًا أوقاتًا دون `Z`: وتُقرأ هذه بتوقيت UTC داخل سجل خدمة لا تبعد ترويسته (`Current time: … UTC`) أكثر
    من 60 ثانية عن أول سطر فيه يحمل وقتًا.
  - `Local`: تكتب كتل فحص الموارد وإجراءات التهديد الوقت المحلي للحاسوب، والشهر أولًا
    (`03-10-2022 14:49:22`). وعندئذ لا يحمل `Time` إزاحة: ولا يستخدمه `super-timeline` إلا مع
    `--assume-offset`.
  - `Unknown`: وقت آخر مكتوب دون منطقته الزمنية، مثل وقت سجل الاكتشاف، أو وقت سطر من سجل لا تُظهر ترويسته
    أنه بتوقيت UTC.

  لا يأخذ Juntei وقتًا من أوقات الملف نفسه أبدًا.
- **يُؤرَّخ إدخال مراقبة السلوك بوقت إنشاء عمليته**، من قيمة FILETIME التي يكتبها Defender
  (`ProcessCreationTime`). وتحتفظ الكتلة أيضًا بالوقت المحلي الذي كتبه Defender (`CreationTime` في
  `Details`).
- **ليس لأعداد فحص العمليات وقت خاص بها.** يأخذ `ProcessCounts` وقت السطر الذي يسبقه ويحمل وقتًا، أي بداية
  الفحص.
- **تسرد أسطر الاستثناءات استثناءات Defender نفسه أيضًا.** ففي كل مرة تبدأ فيها الحماية في الوقت الحقيقي،
  يكتب Defender استثناءاته، بما فيها الاستثناءات المضمّنة لبرامجه ولـ Windows Error Reporting. ووقت سطر
  الاستثناء هو وقت كتابة Defender له، لا وقت إضافة الاستثناء.
- **تُكتب المسارات كما كتبها Defender**: مسار بحرف محرك أقراص، أو مسار `\Device\HarddiskVolume<n>`، أو مسار
  `\\?\`، وأحيانًا مع عنصر في أرشيف (`->`).

## التحليل باستخدام Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file defender-logs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find MPLog-*.log and MPDetection-*.log
  -f, --file <FILE>      Parse one log

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file defender-logs -d evidence/ -o defender-logs.csv
juntei parse-file defender-logs -d evidence/ -t jsonl \
  | jq 'select(.EntryType == "DetectionAdd" or .EntryType == "Threat")'
juntei parse-file defender-logs -f MPLog-20220310-113238.log -o mplog.csv
```

CSV هو تنسيق الملف الافتراضي. باستخدام `-t csv` أو `-t json` أو `-t jsonl` دون `-o`، تُكتب السجلات
إلى stdout. وعند غياب الخيارين، يُعرض ملخص فقط: عدد ملفات السجل والإدخالات، والتهديدات الأكثر ذكرًا،
والاستثناءات المسجلة. أضف `-C` لاستبدال ناتج موجود. ولا يُكتب الإخراج أبدًا فوق أحد ملفات الإدخال، حتى
مع `-C`.

يكتب Juntei سجلًا واحدًا لكل إدخال، بترتيب الملفات والأسطر. لا يوقف التلف التشغيل. فالسجل الفارغ، مثل سجل
اكتشاف لا يحتوي إلا على علامة ترتيب البايتات، يُبلَّغ عنه ويُتخطّى. أما الكتلة المقتطعة، أو النص الذي ليس
UTF-16 أو UTF-8 صالحًا، فتحتفظ بسجلاتها، ويذكر `Problems` ما كان فيها من خطأ.

## حقول الإخراج { #output-fields }

| الحقل | التفسير |
|---|---|
| `Time` | وقت الإدخال: بتوقيت UTC ‏(RFC 3339، وينتهي بـ `Z`)، أو وقت دون إزاحة (`YYYY-MM-DD HH:MM:SS`) عندما لا يكتب السجل منطقته الزمنية. والدقة هي الدقة المكتوبة. ويكون فارغًا عندما لا يحمل الإدخال وقتًا، مثل سجل حماية في الوقت الحقيقي كُتب قبل بدء الحماية (`RTP Start:N/A`). |
| `TimeZone` | `UTC` أو `Local` أو `Unknown`. راجع التحذيرات أعلاه. |
| `Log` | `MPLog` أو `MPDetection`. |
| `EntryType` | `EstimatedImpact`، `ProcessCounts`، `DetectionAdd`، `DetectionEvent`، `DetectionClean`، `ThreatAction`، `ResourceScan`، `Threat`، `Lowfi`، `EmsScan`، `EmsDetection`، `SdnQuery`، `BlockedFile`، `UnsuccessfulScan`، `FilterCachingDisabled`، `OriginalFileName`، `BmTelemetry`، `Exclusion`، `ProcessExclusion`، `RtpPerf`، `RtpConfigChange`، `LogHeader`، `ServiceStarted`، `ServiceStopped` أو `Version`. |
| `ThreatName` | اسم التهديد أو التوقيع، مثل `Trojan:BAT/Vigorf.A`. |
| `Process` | العملية: البرنامج الذي أجرى Defender الفحص من أجله، أو العملية التي فتحت ملفًا محظورًا، أو العملية التي فُحصت في الذاكرة، أو مسار الملف التنفيذي في إدخال مراقبة السلوك. |
| `ProcessID` | معرّف العملية الذي كتبه Defender. |
| `Path` | الملف الذي يتناوله الإدخال: الملف الذي اكتُشف أو فُحص أو حُظر أو استُعلم عنه أو استُثني. |
| `CommandLine` | سطر الأوامر في إدخال `Threat` أو `Lowfi`. إذا بدأ هدف الكشف بـ `CmdLine:`، يعرض الحقل أيضًا الأمر حتى العلامة الاختيارية `;internalCmdLine:`. يبقى الهدف كاملًا في `Details`. |
| `SHA1` | قيمة SHA-1 لملف: ملف استعلام سحابي، أو الملف الذي طُبّق عليه إجراء التهديد. |
| `SHA256` | قيمة SHA-256 لملف: ملف استعلام سحابي، أو الملف التنفيذي في إدخال مراقبة السلوك. |
| `Action` | الإجراء المتخذ، مثل `MP_THREAT_ACTION_QUARANTINE` أو `quarantine`. |
| `Details` | كل قيمة أخرى، تحت التسمية التي كتبها Defender، بترتيب كتابتها (`Label: value; …` في CSV). وفي JSON، كائن بهذه القيم؛ والتسمية المكتوبة أكثر من مرة، مثل موارد الكتلة، تُجمع كل قيمها في قائمة. |
| `SourceFile` | الملف المقروء، نسبةً إلى مجلد الإدخال، أو اسمه مع `-f`. |
| `Line` | السطر الذي يبدأ فيه الإدخال. |
| `Problems` | كتلة مقتطعة، أو نص غير صالح، أو مسار ليس Unicode. لا تُخفِها. |

لا تتكرر في `Details` القيمة التي لها عمود خاص بها. وعندما يكتب إدخال تسمية أكثر من مرة، تكون القيمة الأولى
في العمود وتبقى البقية في `Details`. وتحتفظ JSON وJSONL بالحقول نفسها: `Line` رقم، و`Problems` قائمة،
والقيم الفارغة `null`.

## سلوك الجدول الزمني { #timeline-behavior }

يحفظ `auto-parse` السجلات بوصفها `SecurityProducts/DefenderLogs.csv` (أو `.json`/`.jsonl`)
ويضيفها إلى الجدول الزمني المدمج `-j`. ومع `-Z`، تُعرض أوقات UTC بتلك الإزاحة؛ وتبقى الأوقات المحلية
والأوقات المجهولة المنطقة الزمنية كما هي. وينشئ `super-timeline` حدثًا واحدًا من `Time` في كل سجل، موسومًا
بما سجّله Defender، مثل `Defender detection added` أو `Defender scanned files for a process` أو
`Process created (Defender behavior monitoring)`. ولا يصبح الوقت الذي لا إزاحة له حدثًا إلا مع
`--assume-offset`.

## استراتيجية التحقيق { #investigation-strategy }

1. اسرد الاكتشافات (`DetectionAdd`، `DetectionEvent`)، وتهديداتها ومساراتها، وما اتُّخذ حيالها
   (`DetectionClean`، `ThreatAction`). وقارنها بـ [سجل الاكتشافات](defender-history.md): فقد تحتفظ هذه
   السجلات باكتشافات لم تعد ملفات سجل الاكتشافات الخاصة بها موجودة.
2. اقرأ أسطر الأوامر في `Threat` و`Lowfi`: يُبلغ Defender عن أسطر الأوامر المريبة، مثل تفريغ بيانات
   الاعتماد أو جدولة مهمة. والبلاغ منخفض الدقة (`Lowfi`) لا يحظر شيئًا.
3. اسرد البرامج في إدخالات `EstimatedImpact` و`BmTelemetry`: كان كل منها قيد التشغيل في ذلك الوقت، بمعرّف
   عمليته. وابحث عن أدوات ليس لها أي أثر آخر.
4. اعتبر قيم SHA-1 وSHA-256 في إدخالات `SdnQuery` و`BmTelemetry` مؤشرات، وابحث عنها في سجلات الحواسيب
   الأخرى.
5. افحص إدخالات `Exclusion` و`ProcessExclusion` بحثًا عن مسارات لا تخص Defender نفسه: فالاستثناء الذي
   يضيفه المهاجم يمنع فحص أدواته.
6. تحقّق من ذلك بمقارنته بسجلات أحداث Defender وPrefetch وAmcache ودفتر يومية USN.

## الإصدارات المختبرة { #tested-versions }

تستخدم الاختبارات ملفات عامة وتعدّ الإدخالات في نص السجلات نفسه:

- سجلات حماية من Windows 10 وWindows Server 2022 بعد تشغيل APT Simulator، وسجلات CTF الخاص بـ Belkasoft،
  من DFIRArtifactMuseum. ويقرأ المحلل كل صف يقرؤه `mplog_parser` من Intrinsec في سجلات الحماية الثلاثة،
  والإدخالات التي يفوّتها (أسطر `DETECTION_ADD#1` المرقّمة، وأحداث الاكتشاف من مصادر أخرى، والمزيد من
  عمليات الفحص غير الناجحة وعمليات فحص EMS).
- سجل اكتشاف من CTF نفسه، وسجل اكتشاف فارغ.
- سجل حماية كُتب لاختبارات المحلل بأشكال الأسطر التي توثّقها CrowdStrike وIntrinsec وartefacts.help، مع
  الإدخالات التي تخلو منها السجلات العامة.
- كتل مقتطعة، وبايت أخير منفرد في UTF-16، وملفات أخرى في مجلد `Support`.

## مزيد من التفاصيل { #further-details }

- [سجل اكتشافات Defender](defender-history.md): ملف واحد لكل اكتشاف
- [حجر Defender](defender-quarantine.md): الملفات المحجورة
- [CrowdStrike: How to Use Microsoft Protection Logging for Forensic Investigations](https://www.crowdstrike.com/en-us/blog/how-to-use-microsoft-protection-logging-for-forensic-investigations/)
- [mplog_parser من Intrinsec](https://github.com/Intrinsec/mplog_parser)
- [ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser)
