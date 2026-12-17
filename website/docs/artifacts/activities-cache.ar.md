# المخطط الزمني لـ Windows (ActivitiesCache.db) { #windows-timeline-activitiescachedb }

## ما الذي تسجله قاعدة البيانات { #what-the-database-records }

أضاف الإصدار 1803 من Windows 10 ميزة المخطط الزمني (Timeline)، وهي سجل الأنشطة الذي كانت «طريقة عرض
المهام» (Task View) تعرضه أسفل النوافذ المفتوحة. وتسجل خدمة المستخدم الخاصة بمنصة الأجهزة المتصلة
(`CDPUserSvc`) «الأنشطة» في قاعدة بيانات SQLite هي `ActivitiesCache.db`، بقاعدة واحدة لكل حساب يسجّل
الدخول إلى الكمبيوتر:

- فتح تطبيق أو ملف أو صفحة ويب (`ActivityType` 5، `Open`)، مع مسار المستند ومعرّف URI لمحتواه عندما
  يبلّغ التطبيق عنهما؛
- تطبيق قيد الاستخدام في الواجهة (`ActivityType` 6، `AppInUse`)، مع بدايته ونهايته وعدد الثواني التي
  كان المستخدم نشطًا فيها داخله؛
- نسخ أو لصق (`ActivityType` 16، `CopyPaste`)، ومع الحافظة السحابية، النص المنسوخ نفسه
  (`ActivityType` 10، `Clipboard`)؛
- إعدادات Windows التي يحفظها هناك (`ActivityType` 11، `Settings`)، مثل الإضاءة الليلية والقلم
  والإعدادات السريعة، داخل حمولة ثنائية.

يحتفظ الجدول `Activity` بالأنشطة. ويحتفظ `ActivityOperation` بالتغييرات المنتظرة في قائمة الرفع إلى
سحابة الحساب: صف واحد لكل عملية إدراج أو تحديث أو حذف في قائمة الانتظار. ويسرد `Activity_PackageId`
أسماء التطبيقات التي يمكن العثور على كل نشاط من خلالها.

عندما كان خيار «إرسال سجل أنشطتي إلى Microsoft» مفعّلًا، كانت الأنشطة تُرفع، وكانت أنشطة الأجهزة
الأخرى للحساب تُنزَّل إلى قاعدة البيانات هذه. وأوقفت Microsoft رفع الأنشطة الجديدة لحسابات Microsoft في
يوليو 2021؛ واستمرت حسابات العمل والمؤسسات التعليمية في المزامنة. ولا يتضمن Windows 11 طريقة عرض المخطط
الزمني، وقد أزال تحديثه الصادر في يناير 2024 ‏(KB5034204) خيار إرسال سجل الأنشطة من Windows 11 22H2
و23H2. ولا يزال Windows 11 يكتب قاعدة البيانات، لكن بسجلات أقل عددًا وأقصر عمرًا.

<span class="evidence-strength">أفضل استنتاج:</span> قيّد سجل أنشطة الحساب هذا النشاط، مع التطبيق
والمستند والأوقات المسجلة. والنشاط الذي جرت مزامنته من جهاز آخر للحساب نفسه موجود في قاعدة البيانات
أيضًا: فوجوده وحده لا يُظهر أن شيئًا ما قد شُغّل على الكمبيوتر الذي أُخذت منه قاعدة البيانات.

## الموقع والجمع { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db-wal
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db-shm
```

يدل اسم مجلد الحساب على الحساب: `L.<name>` للحساب المحلي، و`AAD.<identifier>` لحساب العمل أو المؤسسة
التعليمية (Microsoft Entra ID)، ومعرّف لحساب Microsoft. وقد يحتوي ملف التعريف على عدة مجلدات منها.

تعمل قاعدة البيانات في وضع سجل الكتابة المسبقة (write-ahead log، WAL) في SQLite، وتُبقيها الخدمة مفتوحة
ما دام المستخدم مسجلًا دخوله. ولا توجد أحدث تغييراتها إلا في `ActivitiesCache.db-wal` إلى أن ينسخها
SQLite إلى ملف قاعدة البيانات، وفي Windows 11 قد يكون الملف نفسه صفحة فارغة واحدة بينما تكون كل الجداول
في ملف `-wal`. اجمع دائمًا ملف `-wal` المجاور لقاعدة البيانات؛ أما ملف `-shm` فليس إلا فهرسًا للسجل،
ولا حاجة إليه لقراءته. ويقرأ إدخال المجلد و`auto-parse` كل ملف `ActivitiesCache.db` على أي عمق مع
الملفات المجاورة له؛ استخدم `-f` لقاعدة بيانات واحدة.

## تحذيرات للمحلل { #analyst-cautions }

- قد يأتي النشاط المتزامن من جهاز آخر للحساب. ويحدد `PlatformDeviceID` الجهاز الذي سجّل النشاط: فعلى
  كمبيوتر لم يُزامِن قط، تحمل كل الأنشطة القيمة نفسها. ووجود وقت في `CreatedInCloud` يعني أن السجل مرّ
  عبر سحابة الحساب. وتدل القيمة 1 في `IsLocalOnly` على نشاط محفوظ على هذا الجهاز لم يُرفع قط.
- قيمة `StartTime` لنشاط `Open` هي وقت إبلاغ التطبيق عن النشاط، وعادةً ما يكون وقت فتح الملف أو
  الصفحة. أما `EndTime` لنشاط `AppInUse` فيُغلق فترة في الواجهة قد تتضمن توقفات قصيرة (`MergedGap` في
  الحمولة، 600 ثانية في العينات). ويعدّ `ActiveDurationSeconds` الثواني التي كان المستخدم نشطًا فيها
  خلال تلك الفترة، وقد يكون أقصر من `EndTime` ناقص `StartTime`.
- `LastModifiedTime` و`LastModifiedOnClient` هما وقتا آخر تغيير للسجل من قِبل الخدمة وعلى الجهاز الذي
  سجّله. ويُحدَّث نشاط الاستخدام ما دام مستمرًا، ولذلك يقع هذان الوقتان قرب نهايته لا بدايته.
- `ExpirationTime` هو الوقت الذي يحذف فيه Windows السجل. ويقع عادةً بعد الأوقات الأخرى: بعد 30 يومًا من
  النشاط للملفات المفتوحة والتطبيقات قيد الاستخدام، وبعد 7 أيام للنسخ واللصق، وبعد سنوات للإعدادات في
  العينات. وتُحذف السجلات المنتهية الصلاحية، ولذلك تغطي الملفات المفتوحة والتطبيقات قيد الاستخدام نحو
  آخر 30 يومًا.
- تسجل واجهة Windows ‏(shell) كل برنامج بدأ تشغيله واستُخدم. أما الملفات والصفحات المفتوحة فلا تظهر إلا
  للتطبيقات التي تبلّغ عنها، مثل المفكرة وOffice وEdge القديم.
- تحتوي أنشطة `Clipboard` على النص المنسوخ، الذي قد يكون كلمة مرور أو بيانات حساسة أخرى.
- `App` هو معرّف التطبيق كما سُجّل. والمسار الذي يبدأ بمعرّف GUID لمجلد معروف
  (`{1AC14E77-…}\notepad.exe`) يُحَل في `AppPath` إلى المسار الافتراضي لذلك المجلد
  (`%windir%\system32\notepad.exe`)؛ وقد يختلف المجلد الفعلي.
- تسجّل القيمة 3 في `ActivityStatus` وعملية معلّقة قيمة `OperationType` فيها 3 (`Deleted`) عملية حذف
  لم تكتمل بعد.
- يحتفظ ملف `-wal` بإصدارات أقدم من الصفحات. وتُستعاد صفوف `Activity` و`ActivityOperation` المحذوفة
  التي بقيت هناك أو في المساحة الحرة بقيمة `Status` هي `Deleted`، مع درجة ثقة ومكان العثور عليها. ولا
  تُكتب الإصدارات السابقة من الأنشطة التي لا تزال في الجدول (فترة استخدام قبل أن تطول). وتكون ثقة
  الاستعادة عادةً `Low`، لأن أعمدة GUID تحمل بايتات، وهو ما لا يتوقعه SQLite في عمود مُعلَن بالنوع
  `GUID`.

## التحليل باستخدام Juntei { #parse-with-juntei }

```text
Usage: juntei parse-sqlite activities-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows Timeline databases
                         (ActivitiesCache.db)
  -f, --file <FILE>      File path to one ActivitiesCache.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite activities-cache -d Users -o timeline-activities.csv
juntei parse-sqlite activities-cache -f ActivitiesCache.db -t jsonl \
  | jq 'select(.ActivityTypeName == "Open") | {StartTime, App, DisplayText, Description}'
```

CSV هو تنسيق الملف الافتراضي. باستخدام `-t csv` أو `-t json` أو `-t jsonl` دون `-o`، تُكتب السجلات
إلى stdout. عند غياب الخيارين، يُعرض ملخص فقط. أضف `-C` لاستبدال ناتج موجود. ولا يُكتب الإخراج أبدًا
فوق قاعدة البيانات أو ملف `-wal` أو `-shm` الخاص بها، حتى مع `-C`.

يقرأ Juntei قاعدة البيانات دون SQLite ودون تغييرها، مطبّقًا الإطارات المثبَّتة (committed) في ملف `-wal`
الخاص بها كما يفعل SQLite. ويكتب سجلًا واحدًا لكل صف في `Activity` ولكل صف في `ActivityOperation`، مع
صفوف `Activity_PackageId` الخاصة بالنشاط نفسه، ثم الصفوف المحذوفة المستعادة. ويُعثر على الجداول وأعمدتها
بأسمائها، ولذلك تُقرأ مخططات Windows 10 الأقدم ذات الأعمدة الأقل، والمخططات الأحدث ذات الأعمدة الأكثر؛
أما الأعمدة التي لا يفسرها فتحتفظ بقيمها في `OtherColumns`.

يعدّ الملخص قواعد البيانات (وعدد ما طُبّق عليه منها ملف `-wal`)، والحسابات، والأنشطة، والعمليات المعلّقة،
والصفوف المحذوفة المستعادة، والأنشطة حسب النوع، والأنشطة المحلية فقط، والأنشطة المنشأة في السحابة،
ومعرّفات الأجهزة، ونطاق أوقات البدء، والسجلات التي لا وقت لها على الإطلاق، والمشكلات. ويُبلَّغ عن قاعدة
البيانات التي يكون ملف `-wal` الخاص بها مفقودًا أو غير قابل للقراءة أو تالفًا، وتُقرأ قدر الإمكان. ويُبلَّغ
عن أي ملف يحمل الاسم `ActivitiesCache.db` وليس قاعدة بيانات للمخطط الزمني ويُتخطّى؛ وتُقرأ قواعد البيانات
الأخرى مع ذلك.

## حقول الإخراج { #output-fields }

| الحقل | التفسير |
|---|---|
| `SourceFile` | قاعدة البيانات المقروءة، نسبةً إلى مجلد الإدخال، أو اسمها مع `-f`. |
| `User`، `UserSource` | المستخدم: مجلد ملف التعريف في مسار قاعدة البيانات (`ProfilePath`)، وإلا فالاسم الوارد في مجلد حساب من نوع `L.<name>` ‏(`AccountFolder`). |
| `AccountFolder` | المجلد الموجود في `ConnectedDevicesPlatform` الذي يحتوي على قاعدة البيانات: `L.<name>` أو `AAD.<identifier>` أو معرّف حساب Microsoft. |
| `RecordType` | `Activity` أو `ActivityOperation` (تغيير في قائمة انتظار الرفع). |
| `Status` | تشير `Live` إلى الصفوف الحالية و`Deleted` إلى الصفوف المحذوفة المستردة. تدل `Uncommitted` على معاملة غير مثبّتة و`InvalidWAL` على إطار سجل غير صالح. تظل الفئتان الأخيرتان في التصدير وتُستبعدان من عدد الصفوف المحذوفة ومن `super-timeline`. |
| `StartTime`، `EndTime` | وقتا بدء النشاط وانتهائه (UTC). ويكون `EndTime` فارغًا إذا لم يُعيَّن. |
| `ActiveDurationSeconds` | قيمة `activeDurationSeconds` في الحمولة: الثواني التي كان المستخدم نشطًا فيها داخل تطبيق قيد الاستخدام. |
| `ActivityType`، `ActivityTypeName` | رقم النوع، واسمه حيث يكون معروفًا: 5 `Open`، 6 `AppInUse`، 10 `Clipboard`، 11 `Settings`، 16 `CopyPaste`. ولا اسم للأرقام الأخرى. |
| `App`، `AppPlatform` | التطبيق من `AppId`: أول إدخال غير فارغ حسب المنصة (`packageId`، `x_exe_path`، `windows_win32`، `windows_universal`، `alternateId`، ثم أي منصة أخرى)، وتلك المنصة. |
| `AppPath` | قيمة `App` بعد حل معرّف GUID لمجلد معروف في بدايتها إلى المسار الافتراضي للمجلد؛ والمسار الكامل يبقى كما هو؛ ويكون فارغًا لاسم تطبيق مثل `Microsoft.Windows.Explorer`. |
| `AppDisplayName`، `DisplayText`، `Description`، `ContentURI` | قيم `appDisplayName` و`displayText` و`description` (وهي غالبًا مسار المستند) و`contentUri` (الملف أو الصفحة، مع معرّفي وحدة التخزين والكائن للملف) في الحمولة. |
| `PayloadType`، `UserTimezone` | قيمة `type` في الحمولة (`UserEngaged` لتطبيق قيد الاستخدام) و`userTimezone`، أي إعداد المنطقة الزمنية عند التسجيل. |
| `ClipboardText` | نص `ClipboardPayload` بعد فك ترميزه من base64. |
| `Group`، `Tag` | `Group` ‏(`Copy` أو `Paste` للنسخ أو اللصق) و`Tag`، كما هما مخزنان. |
| `ActivityStatus`، `ActivityStatusName` | 1 `Active`، 2 `Updated`، 3 `Deleted`، 4 `Ignored`. |
| `OperationType`، `OperationTypeName` | للعملية المعلّقة، بالأسماء نفسها: ما ستفعله عملية الرفع. |
| `OperationOrder` | موضع العملية المعلّقة في قائمة انتظار الرفع. ويعيد SQLite استخدام الأرقام بمجرد أن تفرغ القائمة. |
| `IsLocalOnly` | 1 للنشاط المحفوظ على هذا الجهاز فقط. |
| `CreatedInCloud` | وقت إنشاء الخدمة السحابية للسجل (UTC)؛ ويكون فارغًا للسجل الذي لم يمر عبرها قط. |
| `PlatformDeviceID` | معرّف الجهاز الذي سجّل النشاط. |
| `LastModifiedTime` | وقت آخر تغيير أجرته الخدمة على السجل (UTC). |
| `LastModifiedOnClient`، `OriginalLastModifiedOnClient` | وقت آخر تغيير للسجل على الجهاز الذي سجّله، والوقت الأسبق من النوع نفسه المحفوظ معه (UTC). |
| `ExpirationTime`، `LocalExpirationTime` | وقت حذف Windows للسجل، في كل مكان وعلى هذا الجهاز فقط (UTC). |
| `CreatedTime`، `OperationExpirationTime` | وقت وضع العملية المعلّقة في قائمة الانتظار، ووقت انتهاء صلاحيتها (UTC). |
| `ID` | معرّف النشاط، وهو GUID يُقرأ كما يخزنه Windows (المجموعات الثلاث الأولى بترتيب little-endian). وتعرض الأدوات التي تطبع البايتات بترتيبها في الملف هذه المجموعات معكوسة. |
| `ParentActivityID` | النشاط الذي ينتمي إليه هذا النشاط، مثل فترة الاستخدام التي جرى فيها النسخ؛ ويكون فارغًا إن لم يوجد. |
| `AppActivityID`، `GroupAppActivityID`، `MatchID`، `EnterpriseID` | معرّفات أعطاها التطبيق أو الخدمة للنشاط، كما هي مخزنة. |
| `PackageID-Hash` | `PackageIdHash`، وهو تجزئة (hash) لهوية التطبيق. |
| `Priority`، `ETag`، `UserActionState`، `IsRead` | كما هي مخزنة. وتزداد قيمة `ETag` مع كل تغيير في قاعدة البيانات: وتدل الفجوات على صفوف تغيّرت أو حُذفت منذ ذلك الحين. |
| `AppID` | قيمة JSON الخاصة بـ `AppId` كما هي مخزنة. |
| `PackageIDs` | صفوف `Activity_PackageId` الخاصة بالنشاط، بصيغة `platform: name` مربوطة بـ ` \| ` في CSV. |
| `Payload`، `ClipboardPayload`، `OriginalPayload` | الحمولات كما هي مخزنة (JSON، أو نص base64 لنشاط الإعدادات). |
| `OtherColumns` | أعمدة الصف التي لا تُفسَّر، مع قيمها (مثل `DdsDeviceId` و`CorrelationVector` و`ThrottleReleaseTime`). |
| `Confidence`، `RecoveredFrom`، `LostColumns` | للصف المستعاد: مدى اليقين من مطابقته لجدوله، ومكان العثور على سجله (الصفحة، أو الإزاحة، أو المساحة الحرة، أو إطار أقدم في `-wal`)، والأعمدة التي فُقدت قيمها. |
| `Problems` | القيم التي لم يُفك ترميزها، والأوقات التي ليست أوقاتًا، والتلف. لا تُخفِها. |

تُكتب الأوقات كما هي مخزنة: ثوانٍ بتوقيت Unix، بتوقيت UTC. والصفر يعني عدم التعيين ويعطي حقلًا فارغًا.
والقيمة التي ليست وقتًا (سالبة، أو أكبر من أن تكون ثوانيَ) تُستبعد من حقلها ويُذكر اسمها في `Problems`.

تحتفظ JSON وJSONL بالحقول نفسها بالترتيب نفسه وبقيم ذات أنواع: تبقى الأرقام أرقامًا، وتكون القيم
المفقودة `null`. ويكون `PackageIDs` قائمة من الكائنات تحتوي على `Platform` و`PackageName`
و`ExpirationTime`، و`OtherColumns` كائنًا، و`LostColumns` قائمة.

## سلوك الجدول الزمني { #timeline-behavior }

يحفظ `auto-parse` السجلات بوصفها `ProcessExecution/ActivitiesCache.csv` (أو `.json`/`.jsonl`) ويضيفها
إلى الجدول الزمني المدمج `-j`. وينشئ `super-timeline` حدثًا واحدًا لكل وقت معيَّن:

| الحقل | الحدث |
|---|---|
| `StartTime` | `Windows Timeline activity start (<type>)` |
| `EndTime` | `Windows Timeline activity end (<type>)` |
| `LastModifiedTime` | `Windows Timeline activity last modified` |
| `LastModifiedOnClient` | `Windows Timeline activity last modified on the client device` |
| `OriginalLastModifiedOnClient` | `Windows Timeline activity originally last modified on the client device` |
| `CreatedInCloud` | `Windows Timeline activity created in the cloud` |
| `ExpirationTime`، `LocalExpirationTime` | `Windows Timeline activity expiration (scheduled removal)`، `… local expiration (scheduled removal)` |
| `CreatedTime` | `Windows Timeline pending operation created` |
| `OperationExpirationTime` | `Windows Timeline pending operation expiration (scheduled removal)` |

يكون `<type>` اسم النوع أو `type <number>`. وتُوسَم أوقات النشاط الخاصة بالعملية المعلّقة بـ
`Windows Timeline pending operation: activity start (<type>)` وهكذا. ويُصنَّف البدء والانتهاء على أنهما
`recorded_activity`، وأوقات التعديل والسحابة على أنها `activity_metadata`، وأوقات انتهاء الصلاحية على أنها
`configuration_metadata`، أي أوقات مجدولة لا تصف شيئًا قد حدث. ومسار الحدث هو معرّف URI للمحتوى، وإلا
فالتطبيق. ويبقى السجل الذي لا يحمل أي وقت في الإخراج المحلل ويُحتسب ضمن السجلات غير المحددة بوقت.

## استراتيجية التحقيق { #investigation-strategy }

1. افحص `AccountFolder` و`PlatformDeviceID` أولًا: عُدّ معرّفات الأجهزة، وضع جانبًا أنشطة الأجهزة الأخرى
   والأنشطة التي تحمل `CreatedInCloud` قبل قراءة الباقي بوصفه نشاطًا على هذا الكمبيوتر.
2. رشّح `ActivityTypeName` إلى `Open` واقرأ `Description` و`ContentURI` لمعرفة الملفات المفتوحة، مع
   التطبيق في `App` أو `AppPath`.
3. استخدم فترات `AppInUse` و`ActiveDurationSeconds` وقيم `EndTime` الخاصة بها لمعرفة مدة استخدام
   برنامج ما، ثم طابِق `ParentActivityID` في أنشطة `CopyPaste` مع الفترة التي تنتمي إليها.
4. انظر إلى الصفوف التي قيمة `Status` فيها `Deleted` وإلى تلك التي قيمة `ActivityStatusName` فيها
   `Deleted`: أي الأنشطة التي أُزيلت من المخطط الزمني أو أزالتها الخدمة.
5. تحقق من ذلك باستخدام [Prefetch](prefetch.md) و[UserAssist](userassist.md) و[Jump Lists](jump-lists.md)
   و[LNK](lnk.md) و`$MFT`. ويمكن مقارنة معرّفي وحدة التخزين والكائن في معرّف URI للمحتوى بمعرّفات الكائنات
   التي تسجلها ملفات LNK.

## الإصدارات المختبرة { #tested-versions }

تستخدم الاختبارات قواعد بيانات عامة من DFIR Artifact Museum، وقد قرأت نتائجها بشكل مستقل الوحدة
`sqlite3` في Python وdissect.database وPlaso:

- Windows 10 ‏(إصدار المخطط 29) وكل شيء فيه داخل ملف قاعدة البيانات، وWindows 10 ‏(إصدار المخطط 28)
  ومعظم أنشطته في ملف `-wal`.
- Windows 11 ‏(إصدار المخطط 29)، وملف قاعدة بياناته صفحة فارغة وجداوله كلها في ملف `-wal`.
- قواعد بيانات اصطناعية: مخطط Windows 10 1803، والعمليات المعلّقة، ونص الحافظة، والأنشطة والعمليات
  المحذوفة، والأعمدة والأنواع غير المعروفة، والملفات التالفة والمفقودة والغريبة.

## مزيد من التفاصيل { #further-details }

- [Microsoft — سجل أنشطة Windows وخصوصيتك](https://support.microsoft.com/en-us/windows/windows-activity-history-and-your-privacy-2b279964-44ec-8c2f-e0c2-6779b07d2cbd)
- [Microsoft — KNOWNFOLDERID](https://learn.microsoft.com/en-us/windows/win32/shell/knownfolderid)
- [SQLite — Write-Ahead Logging](https://www.sqlite.org/wal.html)
- [Plaso — محلل Windows Timeline](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_timeline.py)
- [Velociraptor — تعريف ActivitiesCache في SQLiteHunter](https://github.com/Velocidex/SQLiteHunter/blob/master/definitions/Windows_ActivitiesCache.yaml)
- [artifacts-kb — قاعدة بيانات ActivitiesCache](https://artifacts-kb.readthedocs.io/en/latest/sources/windows/ActivitiesCacheDatabase.html)
- [Salt4n6 — Windows 10 Timeline forensic artefacts](https://salt4n6.com/2018/05/03/windows-10-timeline-forensic-artefacts/)
- [kacos2000 — WindowsTimeline](https://github.com/kacos2000/WindowsTimeline)
