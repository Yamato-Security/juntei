# سجلات مساعد توافق البرامج { #program-compatibility-assistant-logs }

## ما الذي تسجله السجلات { #what-the-logs-record }

تراقب خدمة Program Compatibility Assistant ‏(PCA) ‏(`PcaSvc`) البرامج بحثًا عن مشكلات التوافق. ومنذ
Windows 11 22H2، تحتفظ أيضًا بثلاثة ملفات نصية. ويقرأ `parse-file pca`:

- **`PcaAppLaunchDic.txt`**: سطر واحد لكل برنامج، مع مساره الكامل وآخر وقت شُغّل فيه البرنامج
  (`LastLaunch`). وعند تشغيل البرنامج مرة أخرى يُحدَّث سطره. ووجدت اختبارات Sygnia عمليات التشغيل من سطح
  المكتب ومن نوافذ برامج أخرى (Explorer، وصفحة التنزيلات في متصفح، و7-Zip)، وكذلك عبر RDP، لكنها لم تجد
  عمليات التشغيل من سطر الأوامر أو بمهمة مجدولة أو باستخدام PsExec.
- **`PcaGeneralDb0.txt` و`PcaGeneralDb1.txt`**: سطر واحد لكل حدث توافق، مع وقته، ونوع السجل، ومسار
  البرنامج، ووصف الملف ومورّده وإصداره، ومعرّف البرنامج، ورسالة. وقد حدّدت Sygnia أربعة أنواع من
  السجلات:
  - `0`، مُثبّت فشل أو أُنهي أثناء التثبيت (`InstallerFailed`)؛
  - `1`، برنامج تشغيل حظره Windows ‏(`DriverBlocked`)، مع سبب مثل `BlockReasonHvci`؛
  - `2`، برنامج خرج برمز خروج غير صفري (`AbnormalExit`)، مع الرمز؛
  - `3`، استدعاء لأداة حلّ (resolver) في PCA ‏(`PcaResolve`)، مع اسمها ونتيجتها.

<span class="evidence-strength">أفضل استنتاج:</span> شُغّل البرنامج الموجود في المسار المسجل في الوقت
المسجل (`LastLaunch`)، أو عمل ثم خرج بالرمز المسجل (`AbnormalExit`). ووقت التشغيل ليس إلا آخر تشغيل
سجّله قاموس التشغيل. ولا يدل غياب الإدخالات على أن برنامجًا لم يعمل قط.

## الموقع والجمع { #location-and-collection }

```text
C:\Windows\appcompat\pca\PcaAppLaunchDic.txt
C:\Windows\appcompat\pca\PcaGeneralDb0.txt
C:\Windows\appcompat\pca\PcaGeneralDb1.txt
```

يعثر إدخال المجلد و`auto-parse` على الملفات بأسمائها، في أي مجلد. ويكتب Windows في إحدى قاعدتي البيانات
العامتين حتى يبلغ حجمها نحو 2 MB، ثم يمسح الأخرى ويتابع الكتابة فيها، لذا يُحتفظ بما بين 2 و4 MB من
الأحداث. اجمع مجلد `pca` بأكمله. ويجمعه Kumade افتراضيًا.

أما بيانات سجل Windows الخاصة بـ Program Compatibility Assistant ‏(`Compatibility Assistant\Store`) فهي أثر
رقمي منفصل: راجع [توافق التطبيقات](appcompat.md).

## تحذيرات للمحلل { #analyst-cautions }

- **الأوقات بتوقيت UTC.** وجدت Sygnia أن أوقات قاموس التشغيل بتوقيت UTC. وتستخدم قاعدتا البيانات
  العامتان الساعة نفسها: على الجهاز الافتراضي للاختبار العام، يقع آخر تشغيل لـ MusicBee في 16:07:48.304،
  وسجل PCA resolve الذي نتج عنه في 16:07:48.536.
- **لا تُسجَّل إلا بعض عمليات التشغيل.** البرنامج الذي يُبدأ من سطر الأوامر أو من برنامج نصي أو خدمة أو
  مهمة مجدولة أو عن بُعد لا يترك سطر تشغيل. وعلى الجهاز الافتراضي للاختبار العام، توجد لـ FreeFileSync
  حالات خروج غير طبيعي بعد آخر تشغيل مسجل له: أي أنه عمل مرة أخرى بطريقة لم يسجلها قاموس التشغيل.
- **قد يفقد سطر التشغيل وقته.** يكتب Windows قاموس التشغيل بصفحة ترميز ANSI ‏(CP-1252) ويقطع السطر عند
  أول حرف خارجها، مثل حرف سيريلي أو ياباني. ويُحتفظ بالمسار الجزئي دون `Time`، ويذكر `Problems` السبب.
  ووجدت Sygnia أيضًا أن Windows يتوقف بعد ذلك عن إضافة برامج جديدة إلى الملف.
- **تغيّر قاعدتا البيانات العامتان المسارات.** فمساراتهما بأحرف صغيرة، ويُحذف حرف محرك الأقراص، وكثيرًا
  ما تُستبدل المجلدات بمتغيرات مثل `%programfiles%` و`%USERPROFILE%`، ويُستبدل اسم المستخدم
  (`%USERNAME%`، أو أحرف `x` بعد `\users\`). طابِقها مع قاموس التشغيل والآثار الرقمية الأخرى بنهاياتها.
- **`ProgramID` هو معرّف البرنامج في Amcache.** ابحث عنه في `InventoryApplication`
  و`InventoryApplicationFile` في Amcache.

## التحليل باستخدام Juntei { #parse-with-juntei }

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

CSV هو تنسيق الملف الافتراضي. باستخدام `-t csv` أو `-t json` أو `-t jsonl` دون `-o`، تُكتب السجلات
إلى stdout. وعند غياب الخيارين، يُعرض ملخص فقط: عدد الملفات والسجلات، وأحدث عمليات التشغيل، والبرامج
التي لديها أكثر حالات الخروج غير الطبيعي. أضف `-C` لاستبدال ناتج موجود. ولا يُكتب الإخراج أبدًا فوق أحد
ملفات الإدخال، حتى مع `-C`.

يكتب Juntei سجلًا واحدًا لكل سطر، بترتيب الملف. ولا يوقف التلف التشغيل. فالملف الفارغ، أو الملف الذي يحمل
الاسم لكنه لا يحتوي على أي سطر بتنسيقه، يُبلَّغ عنه ويُتخطّى. أما السطر المقطوع أو الذي يحمل تاريخًا غير
موجود فيحتفظ بسجله، ويذكر `Problems` ما كان خاطئًا.

## حقول الإخراج { #output-fields }

| الحقل | التفسير |
|---|---|
| `Time` | الوقت المكتوب، بتوقيت UTC ‏(RFC 3339، وينتهي بـ `Z`)، حتى الملّي ثانية. فارغ عندما لا يحمل السطر وقتًا صالحًا. |
| `TimeZone` | `UTC` عند وجود `Time`. |
| `Log` | `PcaAppLaunchDic` أو `PcaGeneralDb0` أو `PcaGeneralDb1`. |
| `EventType` | `LastLaunch`، `InstallerFailed`، `DriverBlocked`، `AbnormalExit`، `PcaResolve`، أو `Other` لنوع سجل آخر. |
| `RecordType` | نوع السجل في قاعدة البيانات العامة كما كُتب (من `0` إلى `4`). وتسميه أدوات أخرى حالة التشغيل (run status). |
| `Path` | مسار البرنامج كما كُتب. |
| `PathUser` | مجلد ملف التعريف ضمن `Users` في جذر وحدة التخزين. يبقى الحقل فارغًا للأسماء المخفية ومشاركات الشبكة والمجلدات المتداخلة في مواقع أخرى. لا يكفي المسار وحده لتحديد من شغّل البرنامج. |
| `Description` | وصف الملف، من قاعدة البيانات العامة. |
| `Vendor` | مورّد الملف (الشركة)، من قاعدة البيانات العامة. |
| `Version` | إصدار الملف، من قاعدة البيانات العامة. |
| `ProgramID` | معرّف البرنامج في Amcache، من قاعدة البيانات العامة. |
| `ExitCode` | رمز الخروج في حالة الخروج غير الطبيعي، من الرسالة (`0xc0000005`). |
| `Message` | رسالة قاعدة البيانات العامة كما كُتبت. |
| `SourceFile` | الملف المقروء، نسبةً إلى مجلد الإدخال، أو اسمه مع `-f`. |
| `Line` | رقم السطر في الملف. |
| `Problems` | سطر مقطوع أو تالف، أو نص غير صالح، أو مسار ليس Unicode. لا تُخفِها. |

تحتفظ JSON وJSONL بالحقول نفسها: `Line` رقم، و`Problems` قائمة، والقيم الفارغة `null`.

## سلوك الجدول الزمني { #timeline-behavior }

يحفظ `auto-parse` السجلات بوصفها `ProcessExecution/PCA.csv` (أو `.json`/`.jsonl`) ويضيفها إلى الجدول
الزمني المدمج `-j`. ومع `-Z`، تُعرض الأوقات بتلك الإزاحة. وينشئ `super-timeline` حدثًا واحدًا من `Time`
في كل سجل: `PCA last launch` أو `PCA abnormal process exit` أو `PCA installer failed` أو
`PCA driver blocked` أو `PCA resolve called`.

## استراتيجية التحقيق { #investigation-strategy }

1. اسرد سجلات `LastLaunch` في المجلدات التي يستطيع المستخدم الكتابة فيها (`Downloads`، `AppData`،
   `Temp`) وعلى محركات الأقراص القابلة للإزالة أو محركات أقراص الشبكة، مع أوقاتها.
2. ابحث عن البرامج التي لم تعد موجودة على القرص: إذ يبقى سطر التشغيل بعد حذف الملف.
3. اقرأ سجلات `AbnormalExit` بحثًا عن أدوات تعطلت أو أُوقفت، وسجلات `DriverBlocked` بحثًا عن برامج تشغيل
   بها ثغرات حاول مهاجم تحميلها.
4. اربط `ProgramID` بـ Amcache للحصول على تجزئات الملف، وقارن الأوقات بـ Prefetch وBAM وسجلات الأحداث.

## الإصدارات المختبرة { #tested-versions }

تستخدم الاختبارات ملفات عامة قرأت أدوات أخرى نتائجها بشكل مستقل:

- ملفات Windows 11 Pro 22H2 من DFIRArtifactMuseum، من الجهاز الافتراضي المستخدم في مقالة Andrew Rathbun،
  مع مقارنتها بأداته PCAParser: الصفوف الـ 231 كلها، وكل حقل متطابق.
- ملفات اختبار plaso، مع مقارنتها بمحللات PCA في plaso.
- ملفات كُتبت للاختبارات استنادًا إلى أبحاث Sygnia: مسار بترميز CP-1252، وسطر مقطوع عند حرف خارج
  CP-1252، ونهايات أسطر CRLF، وسجل واحد من كل نوع في قاعدة البيانات العامة، وأسطر مقطوعة، وتواريخ غير
  موجودة، وملف فارغ.

## مزيد من التفاصيل { #further-details }

- [توافق التطبيقات](appcompat.md): بيانات سجل Windows الخاصة بـ Program Compatibility Assistant
- [Amcache](amcache.md): معرّفات البرامج، مع التجزئات
- [Sygnia: Diving into the new Windows 11 PCA artifact](https://www.sygnia.co/blog/new-windows-11-pca-artifact/)
- [AboutDFIR: New Windows 11 Pro (22H2) Evidence of Execution Artifact](https://aboutdfir.com/new-windows-11-pro-22h2-evidence-of-execution-artifact/)
- [PCAParser](https://github.com/AndrewRathbun/PCAParser)
- [محللات PCA في plaso](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/winpca.py)
