# البيانات التشخيصية (EventTranscript.db) { #diagnostic-data-eventtranscriptdb }

## ما الذي تسجله قاعدة البيانات { #what-the-database-records }

يرسل Windows البيانات التشخيصية إلى Microsoft عبر خدمة Connected User Experiences and Telemetry
‏(`DiagTrack`). ومع تشغيل الإعداد **«Turn on the Diagnostic Data Viewer»** (في «الإعدادات» > «الخصوصية
والأمان» > «التشخيصات والملاحظات»، ضمن «عرض البيانات التشخيصية»)، تحتفظ الخدمة أيضًا بنسخة من كل حدث في
قاعدة بيانات SQLite هي `EventTranscript.db`، ليعرضها تطبيق «عارض البيانات التشخيصية». وهذا الإعداد معطّل
افتراضيًا، ولذلك لا توجد قاعدة البيانات على معظم أجهزة الكمبيوتر.

لكل حدث اسم (مثل `Win32kTraceLogging.AppInteractivitySummary` أو
`Microsoft.NotepadApp.ProcessLaunchStart`)، ووقت، ومعرّف SID للمستخدم الذي يخصه (فارغ للنظام)، والملف
الثنائي الذي سجّله، والمنتِج (Windows وMicrosoft Edge وغيرهما)، وحمولة بصيغة JSON: يحتوي `data` على حقول
الحدث نفسه، و`ext` على الجهاز ونظام التشغيل والتطبيق والمستخدم الذي جاء منه. وتصنّف وسوم الخصوصية
الأحداث، وتُخزَّن أسماؤها بالإنجليزية: Browsing History وProduct and Service Usage وProduct and Service
Performance وSoftware Setup and Inventory وDevice Connectivity and Configuration وغيرها. ومن الأحداث التي
يمكن أن يستفيد منها التحقيق:

- `Win32kTraceLogging.AppInteractivitySummary`: تطبيق في الواجهة، مع `AggregationStartTime` الخاص به،
  ومدة بقائه في موضع التركيز، وثواني الإدخال من لوحة المفاتيح والماوس وغيرهما، حسب معرّف التطبيق وإصداره؛
- أحداث `…HistoryJournal…` في Microsoft Edge ‏(الموسومة بـ Browsing History): الصفحات التي جرى الانتقال
  إليها، مع `navigationUrl` وعنوان الصفحة وعلامة التبويب والصفحة المُحيلة (referrer)؛
- تشغيل التطبيقات (`Microsoft.NotepadApp.ProcessLaunchStart` وغيره)، وأحداث تثبيت البرامج وتحديثها،
  والأجهزة وبرامج تشغيلها.

<span class="evidence-strength">أفضل استنتاج:</span> سجّل عميل القياس عن بُعد هذا الحدث، بهذه الحمولة، في
وقت الحدث بحسب ساعته الخاصة. وما يُظهره الحدث يتوقف على منتِجه وحمولته: فكثير من الأحداث ملخصات دورية أو
تقارير حالة، لا أفعال.

## الموقع والجمع { #location-and-collection }

```text
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db-wal
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db-shm
```

لا توجد قاعدة البيانات إلا ما دام العارض مفعّلًا: فإيقافه يحذف قاعدة البيانات. وتُبقيها الخدمة مفتوحة في
وضع سجل الكتابة المسبقة (write-ahead log، WAL) في SQLite، ولذلك لا توجد أحدث أحداثها إلا في
`EventTranscript.db-wal` إلى أن ينسخها SQLite إلى ملف قاعدة البيانات. اجمع دائمًا ملف `-wal`؛ أما ملف
`-shm` فليس إلا فهرسًا للسجل، ولا حاجة إليه. وانسخ الملفات من نسخة ظل لوحدة التخزين (volume shadow copy)
أو باستخدام أداة جمع تقرأ الملفات المقفلة. ويقرأ إدخال المجلد و`auto-parse` كل ملف `EventTranscript.db`
على أي عمق مع الملفات المجاورة له؛ استخدم `-f` لقاعدة بيانات واحدة.

توجد الإعدادات في سجل Windows: `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Diagnostics\DiagTrack\EventTranscriptKey`
‏(`EnableEventTranscript` بالقيمة 1 ما دام العارض مفعّلًا)، ومستوى البيانات التشخيصية في
`HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\DataCollection` ‏(`AllowTelemetry` بالقيمة 3
للبيانات التشخيصية الاختيارية). ولا يقرؤها Juntei.

## تحذيرات للمحلل { #analyst-cautions }

- `Time` هو عمود `timestamp` للحدث، بصيغة FILETIME بتوقيت UTC. وهو اللحظة نفسها التي تمثلها قيمة `time`
  في الحمولة في كل قاعدة بيانات مختبرة. لكنه ساعة عميل القياس عن بُعد، وقد تختلف عن ساعة النظام: فعلى
  جهاز افتراضي في المختبر أُوقف مؤقتًا ثم استُؤنف، كان وقت كل حدث متأخرًا عن ساعة النظام بـ 4 أيام و10
  ساعات، لأن Windows قدّم ساعة النظام بعد كل استئناف ولم تتبعها ساعة عميل القياس عن بُعد. قارن بعض
  الأحداث بمصادر أخرى قبل الاعتماد على الأوقات. ويساعد في ذلك حدث `AppInteractivitySummary`: فوقته هو
  نهاية فترة تجميعه، ولذلك ينبغي أن يكون مجموع `AggregationStartTime` و`AggregationDurationMS` قريبًا من
  وقت الحدث، وقد جاءت قيمة `AggregationStartTime` من ساعة النظام في قاعدة بيانات الجهاز الافتراضي.
- تحتفظ قاعدة البيانات افتراضيًا بما يصل إلى 1 GB أو 30 يومًا من الأحداث، أيهما يتحقق أولًا، وتُزال
  الأحداث الأقدم (بحسب توثيق Microsoft لعارض البيانات التشخيصية؛ ويمكن لتطبيق العارض تغيير هذين الحدّين).
  ويسجّل `TelClientSynthetic.EventTranscriptEnabled_0` وقت تشغيل العارض: وكان أول حدث على الجهاز
  الافتراضي.
- يكون `UserSID` فارغًا لأحداث النظام. وتُسمّى معرّفات SID المعروفة في `User`؛ أما معرّف SID لحساب محلي
  أو حساب مجال فلا يُحَل إلى اسم، لأن قاعدة البيانات لا تحتوي على اسم. و`ext.user.localId`
  و`ext.device.localId` في الحمولة معرّفان للمستخدم والجهاز لأغراض القياس عن بُعد، لا أسماء.
- `LoggingBinary` هو البرنامج أو ملف DLL الذي سجّل الحدث (`svchost_?<dll>?` لخدمة داخل `svchost.exe`،
  والاسم الكامل للحزمة لتطبيق محزّم، و`?unknown?` عندما لم يعرفه Windows). وليس دائمًا البرنامج الذي
  يتناوله الحدث: اقرأ الحمولة.
- تأتي الوسوم من جداول قاعدة البيانات نفسها (`event_tags` و`tag_descriptions`)، بالإنجليزية حيث يوجد في
  قاعدة البيانات اسم إنجليزي.
- تُحفظ الحمولة بوصفها كائن JSON كما هي. أما الحمولة التي ليست كائن JSON، أو التي يزيد طولها على 1 MiB،
  فتُحفظ نصًا (مقطوعًا عند 1 MiB) وتُذكر في `Problems`.
- يحتفظ ملف `-wal` بإصدارات أقدم من الصفحات. وتُستعاد الأحداث المحذوفة التي بقيت هناك أو في المساحة
  الحرة بقيمة `Status` هي `Deleted`، مع درجة ثقة ومكان العثور عليها. ولا تُكتب نسخ الأحداث التي لا تزال
  في الجدول؛ أما السجلات المستخرجة (carved) التي لا وقت لها (والمعاد بناؤها من شكل الجدول) فتُستبعد
  وتُحتسب ضمن مشكلات قاعدة البيانات.

## التحليل باستخدام Juntei { #parse-with-juntei }

```text
Usage: juntei parse-sqlite event-transcript <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for EventTranscript.db
  -f, --file <FILE>      File path to EventTranscript.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite event-transcript -d EventTranscript -o event-transcript.csv
juntei parse-sqlite event-transcript -f EventTranscript.db -t jsonl \
  | jq 'select(.EventName | test("HistoryJournal")) | {Time, url: .Payload.data.navigationUrl}'
```

CSV هو تنسيق الملف الافتراضي. باستخدام `-t csv` أو `-t json` أو `-t jsonl` دون `-o`، تُكتب السجلات
إلى stdout. عند غياب الخيارين، يُعرض ملخص فقط. أضف `-C` لاستبدال ناتج موجود. ولا يُكتب الإخراج أبدًا
فوق قاعدة البيانات أو ملف `-wal` أو `-shm` الخاص بها، حتى مع `-C`.

يقرأ Juntei قاعدة البيانات دون SQLite ودون تغييرها، مطبّقًا الإطارات المثبَّتة (committed) في ملف `-wal`
الخاص بها كما يفعل SQLite. ويكتب سجلًا واحدًا لكل صف في `events_persisted`، مع منتِجه ومجموعة موفّريه
ووسومه وفئاته من جداولها، ثم الأحداث المحذوفة المستعادة. ويُعثر على الأعمدة بأسمائها، ولذلك تُقرأ أسماء
المنتِجين في `user_version` 11 ‏(`producer_id_text`) و12 ‏(`producer_id_name`) كلتيهما، وتحتفظ قاعدة
البيانات التي لا تحتوي على جداول البحث بمعرّفاتها. ويُقرأ ما يصل إلى 5,000,000 حدث من قاعدة بيانات
واحدة.

يعدّ الملخص قواعد البيانات (وعدد ما طُبّق عليه منها ملف `-wal`)، والأحداث، وأسماء الأحداث، والأحداث حسب
المنتِج، ومعرّفات SID للمستخدمين، ونطاق أوقات الأحداث، والأحداث التي لا وقت لها، والأحداث المحذوفة
المستعادة، وصفوف إطارات السجل غير المثبَّتة أو غير الصالحة، والمشكلات. ويُبلَّغ عن قاعدة البيانات التي
يكون ملف `-wal` الخاص بها مفقودًا أو غير قابل للقراءة أو تالفًا، وتُقرأ قدر الإمكان. ويُبلَّغ عن أي ملف
يحمل الاسم `EventTranscript.db` وليس قاعدة البيانات هذه ويُتخطّى؛ وتُقرأ قواعد البيانات الأخرى مع ذلك.

## حقول الإخراج { #output-fields }

| الحقل | التفسير |
|---|---|
| `SourceFile` | قاعدة البيانات المقروءة، نسبةً إلى مجلد الإدخال، أو اسمها مع `-f`. |
| `Status` | تشير `Live` إلى الصفوف الحالية و`Deleted` إلى الصفوف المحذوفة المستردة. تدل `Uncommitted` على معاملة غير مثبّتة و`InvalidWAL` على إطار سجل غير صالح. تظل الفئتان الأخيرتان في التصدير وتُستبعدان من عدد الصفوف المحذوفة ومن `super-timeline`. |
| `Time` | وقت الحدث (UTC)، من `timestamp`، بحسب ساعة عميل القياس عن بُعد. |
| `EventName`، `EventNameHash` | `full_event_name` (اسم الموفّر واسم الحدث) وتجزئته التي تستخدمها جداول الوسوم. |
| `Producer`، `ProducerID` | اسم المنتِج من `producers` ‏(Windows وMicrosoft Edge وغيرهما) ومعرّفه. |
| `ProviderGroupGUID`، `ProviderGroupID` | معرّف GUID لمجموعة الموفّرين من `provider_groups`، ومعرّفها. |
| `LoggingBinary`، `FriendlyLoggingBinary` | الملف الثنائي الذي سجّل الحدث واسمه المألوف، دون أحرف NUL التي تنتهي بها بعض الصفوف. |
| `UserSID`، `User`، `UserSource` | معرّف SID الذي يخصه الحدث، كما هو مخزن. ولا يسمّي `User` إلا معرّفات SID المعروفة (`UserSource` هو `WellKnownSID`)؛ ويكون فارغًا لأي معرّف SID آخر. |
| `Tags` | وسوم الخصوصية للحدث، من `event_tags` و`tag_descriptions` (يفصل بينها `, ` في CSV). ويحتفظ الوسم الذي لا وصف له برقمه. |
| `Categories` | فئات الحدث، من `event_categories` و`categories`، عندما تحتوي قاعدة البيانات على أي منها. |
| `EventKeywords`، `IsCore`، `CompressedPayloadSize` | كما هي مخزنة: بتات الكلمات الأساسية للحدث، وما إذا كان حدثًا أساسيًا (core)، وحجم الحمولة المضغوطة عند إرسالها. |
| `Payload` | حمولة JSON: نص JSON مختصر (compact) في CSV، والكائن نفسه في JSON وJSONL. وتكون نصًا عندما لا تكون كائن JSON أو تكون أطول من اللازم (راجع `Problems`). |
| `RowID` | معرّف صف الحدث. |
| `OtherColumns` | أعمدة الصف التي لا تُفسَّر ولها قيمة (من `extra1` إلى `extra3`). |
| `Confidence`، `RecoveredFrom`، `LostColumns` | للصف المستعاد: مدى اليقين من مطابقته لجدوله، ومكان العثور على سجله (الصفحة، أو الإزاحة، أو المساحة الحرة، أو إطار أقدم في `-wal`)، والأعمدة التي فُقدت قيمها. |
| `Problems` | الأوقات التي ليست أوقاتًا، والمعرّفات غير الموجودة في جدولها، والحمولات التي ليست كائنات JSON أو التي قُطعت، والتلف. لا تُخفِها. |

يعطي الوقت 0 حقلًا فارغًا؛ والوقت الذي ليس قيمة FILETIME بعد عام 1980 يُستبعد من حقله ويُذكر في
`Problems`. وتحتفظ JSON وJSONL بالحقول نفسها بالترتيب نفسه وبقيم ذات أنواع: تبقى الأرقام أرقامًا، وتكون
القيم المفقودة `null`. وتكون `Tags` و`Categories` و`LostColumns` قوائم، و`Payload` و`OtherColumns`
كائنات. ويحوّل `auto-parse -Z` قيمة `Time` ويترك الحمولة كما هي مخزنة.

## سلوك الجدول الزمني { #timeline-behavior }

يحفظ `auto-parse` السجلات بوصفها `SystemInformation/EventTranscript.csv` (أو `.json`/`.jsonl`) ويضيفها
إلى الجدول الزمني المدمج `-j`. وينشئ `super-timeline` حدثًا واحدًا لكل حدث له وقت:

| الحقل | الحدث |
|---|---|
| `Time` | `Diagnostic data event (<event name>)` |

ويُصنَّف على أنه `recorded_activity`. ومسار الحدث هو الملف الثنائي الذي سجّله، ومستخدمه هو الاسم المعروف،
وإلا فمعرّف SID. وتبقى الحمولة في الإخراج المحلل فقط. ويبقى الحدث الذي لا وقت له في الإخراج المحلل
ويُحتسب ضمن الأحداث غير المحددة بوقت.

## استراتيجية التحقيق { #investigation-strategy }

1. افحص الساعة أولًا: قارن أوقات الحدث الأول والأخير بوقت الجمع، وقيمة `AggregationStartTime` في حدث
   `AppInteractivitySummary` بوقت الحدث نفسه.
2. رشّح `Tags` بحثًا عن Browsing History واقرأ `Payload.data.navigationUrl` لمعرفة الصفحات التي انتقل
   إليها Edge.
3. اقرأ أحداث `AppInteractivitySummary` لمعرفة التطبيقات التي كانت في الواجهة، ومدة ذلك، ومقدار الإدخال،
   وأحداث تشغيل التطبيقات لمعرفة البرامج التي بدأ تشغيلها.
4. انظر إلى الأحداث التي تحمل في `Tags` الوسم Software Setup and Inventory لمعرفة البرامج التي ثُبّتت أو
   حُدّثت أو أُزيلت.
5. تحقق من ذلك باستخدام [متصفحات الويب](browser.md) و[المخطط الزمني لـ Windows](activities-cache.md)
   و[SRUM](srum.md) و[Prefetch](prefetch.md) وسجلات الأحداث.

## الإصدارات المختبرة { #tested-versions }

- قاعدة بيانات Plaso العامة: Windows 10 ‏(البنية 19041)، و`user_version` 11، و2,526 حدثًا من Windows
  وMicrosoft Edge؛ وتطابق القيم اختبار Plaso.
- قاعدة بيانات جهاز افتراضي في المختبر: Windows 11 ‏(البنية 26300)، و`user_version` 12، مع ملف `-wal`
  الخاص بها. ويُحتفظ بستة من أحداثها في الاختبارات، بعد استبدال المعرّفات.
- قواعد بيانات اصطناعية: وسوم بلغتين، وفئات، ومنتِجون ومجموعات موفّرين لا تشير إلى شيء، وحمولات ليست
  JSON أو أطول من اللازم، وأوقات مفقودة، وأحداث محذوفة وغير مثبَّتة، وجدول الأحداث دون جداول البحث الخاصة
  به، والملفات التالفة والمفقودة والغريبة.

وقورنت النتائج بقراءة مستقلة أجرتها الوحدة `sqlite3` في Python. راجع
[التحقق من المحللات](../resources/validation.md#diagnostic-data).

## مزيد من التفاصيل { #further-details }

- [Microsoft — نظرة عامة على عارض البيانات التشخيصية](https://learn.microsoft.com/en-us/windows/privacy/diagnostic-data-viewer-overview)
- [SQLite — Write-Ahead Logging](https://www.sqlite.org/wal.html)
- [Plaso — محلل EventTranscript](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_eventtranscript.py)
