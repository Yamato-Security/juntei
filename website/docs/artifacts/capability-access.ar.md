# Capability Access Manager (CapabilityAccessManager.db) { #capability-access-manager-capabilityaccessmanagerdb }

## ما الذي تسجله قاعدتا البيانات { #what-the-databases-record }

تحدد إعدادات الخصوصية في Windows التطبيقات المسموح لها باستخدام الكاميرا والميكروفون والموقع وغيرها من
القدرات الحساسة. وتفرض خدمة Capability Access Manager ‏(`camsvc`) هذه الإعدادات، وفي الإصدارات الحديثة
من Windows 11 تسجّل كل استخدام في قاعدة بيانات SQLite:

- تحتفظ **`CapabilityAccessManager.db`** بصف واحد لكل استخدام لقدرة ما: من تطبيق محزّم
  (`PackagedUsageHistory`، مع اسم عائلة الحزمة) أو من برنامج سطح مكتب (`NonPackagedUsageHistory`، مع
  مساره ووصف ملفه وتجزئة SHA-1 للملف)، مع معرّف SID للمستخدم ووقتَي البدء والانتهاء. وتحتفظ أيضًا
  بالبرامج التي طلبت قدرة ما وهي معطّلة للجميع (`NonPackagedGlobalPromptHistory`،
  `PackagedGlobalPromptHistory`)، وبمعرّفات الملفات والبرامج التي رُصدت لكل مسار برنامج
  (`NonPackagedIdentityRelationship`). وتوجد كل قيمة أخرى في جدول بحث (`Capabilities`،
  `BinaryFullPaths`، `Users`، `AppNames` وغيرها)، ولا تحمل الصفوف إلا معرّفاتها.
- تحتفظ **`CapabilityConsentStorage.db`** بإعدادات الخصوصية: زر التبديل للكمبيوتر كله (`SystemGlobal`)،
  وزر التبديل لكل مستخدم (`UserGlobal`)، وزر التبديل لتطبيقات سطح المكتب لدى كل مستخدم
  (`ClassicGlobal`)، وإعداد كل مستخدم لكل تطبيق محزّم (`App`).

على جهاز افتراضي في المختبر (Windows 11، البنية 26300)، لم يكتب Windows صف الاستخدام إلا عند انتهاء
الاستخدام، صفًا واحدًا لكل استخدام: فالبرنامج الذي استخدم الموقع مرتين حصل على صفين. ولا يوجد في قاعدة
البيانات أي استخدام كان لا يزال جاريًا عند نسخها.

<span class="evidence-strength">أفضل استنتاج:</span> استخدم البرنامج الموجود في هذا المسار، أو التطبيق
المحزّم، القدرةَ بين وقتَي البدء والانتهاء، تحت معرّف SID الخاص بالمستخدم. ولا يذكر الصف ما فعله البرنامج
بالكاميرا أو الميكروفون أو الموقع، ولا من كان أمام لوحة المفاتيح.

### مفاتيح ConsentStore في سجل Windows { #the-registrys-consentstore-keys }

توجد الإعدادات نفسها في سجل Windows، تحت
`Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\<capability>`: في `HKLM`
للكمبيوتر كله، وفي `NTUSER.DAT` الخاص بكل مستخدم لزر تبديل المستخدم، مع مفتاح فرعي `NonPackaged`
لتطبيقات سطح المكتب ومفتاح فرعي لكل عائلة حزم. وتكون قيمة `Value` فيها `Allow` أو `Deny` أو `Prompt`،
أي 1 و2 و3 في قاعدة البيانات. وقبل قاعدة البيانات، لم يكن Windows يحتفظ هناك إلا بآخر استخدام لكل تطبيق،
بصيغة FILETIME في القيمتين `LastUsedTimeStart` و`LastUsedTimeStop` لمفتاح فرعي لكل عائلة حزم أو لكل مسار
برنامج سطح مكتب (مع `#` بدلًا من `\`).

لا يقرأ `parse-sqlite capability-access` مفاتيح `ConsentStore`. اقرأها باستخدام
[`parse-registry read`](registry.md):

```bash
juntei parse-registry read -f NTUSER.DAT --key-regex 'CapabilityAccessManager\\ConsentStore' \
  --qword-as-filetime -o consentstore.csv
```

## الموقع والجمع { #location-and-collection }

```text
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db-wal
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db-shm
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db-wal
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db-shm
```

يضم زوج واحد من قواعد البيانات كل مستخدمي الكمبيوتر. وتعمل القاعدتان في وضع سجل الكتابة المسبقة
(write-ahead log، WAL) في SQLite، وتُبقيهما الخدمة مفتوحتين. وعلى الجهاز الافتراضي في المختبر، كانت كل
صفوف الاختبار في `CapabilityAccessManager.db-wal` وحده: فبدونه كانت جداول ملف قاعدة البيانات فارغة. اجمع
دائمًا ملفات `-wal`؛ أما ملفات `-shm` فليست إلا فهرسًا للسجل، ولا حاجة إليها. ولأن الخدمة تُبقي الملفات
مفتوحة، انسخها من نسخة ظل لوحدة التخزين (volume shadow copy) أو باستخدام أداة جمع تقرأ الملفات المقفلة.
ويقرأ إدخال المجلد و`auto-parse` قاعدتَي البيانات كلتيهما على أي عمق مع الملفات المجاورة لهما؛ استخدم
`-f` لقاعدة بيانات واحدة.

## تحذيرات للمحلل { #analyst-cautions }

- الأوقات بصيغة FILETIME بتوقيت UTC. و`StartTime` هو وقت بدء الاستخدام و`StopTime` وقت انتهائه؛
  و`DurationSeconds` هو الفرق بينهما. ويُحتفظ بوقت الانتهاء الذي يسبق وقت البدء، ويُذكر في `Problems`.
- يُكتب الصف عند انتهاء الاستخدام. فالبرنامج الذي كان لا يزال يسجّل عند جمع الكمبيوتر ليس له صف لذلك
  الاستخدام، وقد لا يكون للبرنامج الذي انتهى فجأة صف أيضًا.
- تدل القيمة 1 في `AccessBlocked` على استخدام حظرته الإعدادات: ولمثل هذا الصف في الاختبارات وقت انتهاء
  فقط، ولا مدة له.
- للاستخدام بحساب SYSTEM، مثل استخدام خدمة ما، القيمة 0 في `UserSid` في قاعدة بيانات الجهاز الافتراضي،
  ولذلك لا يحمل سجله معرّف SID لمستخدم؛ ويوجد اسم الخدمة في `ServiceName` عندما يكتبه Windows. وتُسمّى
  معرّفات SID المعروفة في `User`؛ أما معرّف SID لحساب محلي أو حساب مجال فلا يُحَل إلى اسم، لأن قاعدة
  البيانات لا تحتوي على اسم.
- `AppName` هو وصف ملف البرنامج كما قرأه Windows من الملف؛ ويمكن تغييره في ملف أُعيدت تسميته أو زُوّر.
  ويحدد `SHA1` ‏(من `FileID`) الملف الذي شُغّل.
- يعني صف المطالبة العامة أن البرنامج طلب القدرة وهي معطّلة للجميع. وعلى الجهاز الافتراضي، كتب طلبٌ أثناء
  تعطيل الموقع للكمبيوتر كله صفًا بلا `ShownTime`: فلم تُعرض أي مطالبة.
- لم يمنع رفضُ الوصول لتطبيقات سطح المكتب البرنامجَ من الطلب: فعلى الجهاز الافتراضي لم يكتب الطلب إلا
  سلاسل البرنامج في جداول البحث، دون أي صف استخدام أو مطالبة.
- تُحفظ `Label` و`Context` و`AccessGUID` و`ProgramID` كما هي مخزنة. ومعناها غير موثّق، وكانت قيمتها 0
  في استخدامات الجهاز الافتراضي. ولـ `ProgramID` شكل معرّفات البرامج في Amcache.
- كانت الجداول التي ينتهي اسمها بـ `WithConsentID` والجدول `ShowGlobalPrompts` فارغة على الجهاز
  الافتراضي: وتُحفظ قيمها أرقامًا، دون نطاق أو اسم إعداد.
- يحتفظ ملف `-wal` بإصدارات أقدم من الصفحات. وتُستعاد الصفوف المحذوفة التي بقيت هناك أو في المساحة الحرة
  بقيمة `Status` هي `Deleted`، مع درجة ثقة ومكان العثور عليها. ولا تُكتب الإصدارات السابقة من الصفوف
  التي لا تزال في الجداول، مثل إعداد قبل تغييره. أما السجلات المستخرجة (carved) التي لا يستطيع الجدول
  احتواء قيمها (والمعاد بناؤها من شكل الجدول) فتُستبعد وتُحتسب ضمن مشكلات قاعدة البيانات.

## التحليل باستخدام Juntei { #parse-with-juntei }

```text
Usage: juntei parse-sqlite capability-access <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for CapabilityAccessManager.db and
                         CapabilityConsentStorage.db
  -f, --file <FILE>      File path to one of the databases (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite capability-access -d CapabilityAccessManager -o capability-access.csv
juntei parse-sqlite capability-access -f CapabilityAccessManager.db -t jsonl \
  | jq 'select(.RecordType == "Usage") | {StartTime, StopTime, Capability, BinaryPath, PackageFamilyName, UserSID}'
```

CSV هو تنسيق الملف الافتراضي. باستخدام `-t csv` أو `-t json` أو `-t jsonl` دون `-o`، تُكتب السجلات
إلى stdout. عند غياب الخيارين، يُعرض ملخص فقط. أضف `-C` لاستبدال ناتج موجود. ولا يُكتب الإخراج أبدًا
فوق قاعدتَي البيانات أو ملفات `-wal` أو `-shm` الخاصة بهما، حتى مع `-C`.

يقرأ Juntei قاعدتَي البيانات دون SQLite ودون تغييرهما، مطبّقًا الإطارات المثبَّتة (committed) في كل ملف
`-wal` كما يفعل SQLite. ويكتب سجلًا واحدًا لكل صف استخدام ومطالبة وهوية ولكل إعداد، مع استبدال كل معرّف
بقيمته في جدول البحث، ثم الصفوف المحذوفة المستعادة. ويُعثر على الجداول والأعمدة بأسمائها، ولذلك يُقرأ
المخطط الأقدم أيضًا (الذي لا يحتوي على العمودين `Context` و`BinaryName` ولا على الجدولين
`PackagedGlobalPromptHistory` و`BinaryNames`)؛ أما الأعمدة التي لا يفسرها فتحتفظ بقيمها في
`OtherColumns`.

يعدّ الملخص قواعد البيانات (وعدد ما طُبّق عليه منها ملف `-wal`)، والاستخدامات، والاستخدامات حسب القدرة،
والتطبيقات والبرامج، ومعرّفات SID للمستخدمين، والاستخدامات المحظورة، ونطاق أوقات الاستخدام، وصفوف
المطالبات والهويات، والإعدادات، والصفوف المحذوفة المستعادة، وصفوف إطارات السجل غير المثبَّتة أو غير
الصالحة، والمشكلات. ويُبلَّغ عن قاعدة البيانات التي يكون ملف `-wal` الخاص بها مفقودًا أو غير قابل للقراءة
أو تالفًا، وتُقرأ قدر الإمكان. ويُبلَّغ عن أي ملف يحمل أحد الاسمين وليس إحدى قاعدتَي البيانات هاتين
ويُتخطّى؛ وتُقرأ الملفات الأخرى مع ذلك.

## حقول الإخراج { #output-fields }

| الحقل | التفسير |
|---|---|
| `SourceFile` | قاعدة البيانات المقروءة، نسبةً إلى مجلد الإدخال، أو اسمها مع `-f`. |
| `RecordType` | `Usage` (استخدام لقدرة)، أو `GlobalPrompt` (طلب أثناء تعطيل القدرة للجميع)، أو `Identity` (معرّفا الملف والبرنامج لمسار برنامج)، أو `Consent` (إعداد خصوصية). |
| `Table` | الجدول الذي يوجد فيه الصف. |
| `Status` | تشير `Live` إلى الصفوف الحالية و`Deleted` إلى الصفوف المحذوفة المستردة. تدل `Uncommitted` على معاملة غير مثبّتة و`InvalidWAL` على إطار سجل غير صالح. تظل الفئتان الأخيرتان في التصدير وتُستبعدان من عدد الصفوف المحذوفة ومن `super-timeline`. |
| `StartTime`، `StopTime` | وقتا بدء الاستخدام وانتهائه (UTC)، من `LastUsedTimeStart` و`LastUsedTimeStop`. ويكونان فارغين عند القيمة 0. |
| `DurationSeconds` | `StopTime` ناقص `StartTime`، بالثواني، عندما يكون كلاهما معيَّنًا ولا يسبق الانتهاءُ البدءَ. |
| `ShownTime` | قيمة `ShownTime` في صف المطالبة (UTC): وقت عرض المطالبة. ويكون فارغًا عند القيمة 0 (لم تُعرض أي مطالبة). |
| `LastObservedTime` | قيمة `LastObservedTime` في صف الهوية (UTC). |
| `Capability` | القدرة كما يسمّيها Windows: `webcam`، `microphone`، `location`، `humanPresence`، `systemAIModels` وغيرها. |
| `AppType` | `Packaged` (تطبيق محزّم) أو `NonPackaged` (برنامج سطح مكتب). |
| `PackageFamilyName` | اسم عائلة الحزمة للتطبيق المحزّم. |
| `BinaryPath`، `BinaryName` | المسار الكامل لبرنامج سطح المكتب؛ واسم ملف البرنامج في صف المطالبة. |
| `AppName` | اسم التطبيق: وصف الملف لبرنامج سطح المكتب، واسم العرض للتطبيق المحزّم. |
| `ServiceName` | الخدمة التي استخدمت القدرة، عندما يكتبها Windows. |
| `UserSID`، `User`، `UserSource` | معرّف SID للمستخدم كما هو مخزن. ولا يسمّي `User` إلا معرّفات SID المعروفة (`UserSource` هو `WellKnownSID`)؛ ويكون فارغًا لأي معرّف SID آخر. |
| `AccessBlocked` | 1 عندما حظرت الإعدادات الاستخدام، و0 إن لم تحظره. |
| `Scope`، `Setting`، `SettingValue` | نطاق الإعداد (`System`، و`User`، و`DesktopApps` لكل تطبيقات سطح المكتب لدى المستخدم، و`App` لتطبيق محزّم واحد)، واسمه (`Allow`، `Deny`، `Prompt`) ورقمه. ولا اسم للأرقام الأخرى. |
| `ConsentID` | معرّف الموافقة لصف من جداول `WithConsentID`. |
| `FileID`، `SHA1` | معرّف ملف البرنامج (`0000` متبوعًا بتجزئة SHA-1 للملف) وتجزئة SHA-1 تلك. |
| `ProgramID`، `AccessGUID`، `Label`، `Context` | كما هي مخزنة؛ وتكون أعمدة المعرّفات فارغة عند القيمة 0. |
| `RowID` | معرّف الصف في جدوله. ولا معرّف صفوف لجداول الإعدادات. |
| `OtherColumns` | أعمدة الصف التي لا تُفسَّر، مع قيمها. |
| `Confidence`، `RecoveredFrom`، `LostColumns` | للصف المستعاد: مدى اليقين من مطابقته لجدوله، ومكان العثور على سجله (الصفحة، أو الإزاحة، أو المساحة الحرة، أو إطار أقدم في `-wal`)، والأعمدة التي فُقدت قيمها. |
| `Problems` | المعرّفات غير الموجودة في جدول البحث الخاص بها، والأوقات التي ليست أوقاتًا، ووقت الانتهاء الذي يسبق وقت البدء، والتلف. لا تُخفِها. |

والوقت الذي ليس قيمة FILETIME بعد عام 1980 يُستبعد من حقله ويُذكر في `Problems`. وتحتفظ JSON وJSONL
بالحقول نفسها بالترتيب نفسه وبقيم ذات أنواع: تبقى الأرقام أرقامًا، وتكون القيم المفقودة `null`. ويكون
`OtherColumns` كائنًا و`LostColumns` قائمة.

## سلوك الجدول الزمني { #timeline-behavior }

يحفظ `auto-parse` السجلات بوصفها `ProcessExecution/CapabilityAccess.csv` (أو `.json`/`.jsonl`) ويضيفها
إلى الجدول الزمني المدمج `-j`. وينشئ `super-timeline` حدثًا واحدًا لكل وقت من أوقات الاستخدام:

| الحقل | الحدث |
|---|---|
| `StartTime` | `Capability use started (<capability>)` |
| `StopTime` | `Capability use stopped (<capability>)` |

ويُصنَّف كلاهما على أنه `recorded_activity`. ومسار الحدث هو مسار البرنامج، وإلا فاسم عائلة الحزمة،
ومستخدمه هو الاسم المعروف، وإلا فمعرّف SID. وتبقى سجلات المطالبات والهويات والإعدادات في الإخراج المحلل
فقط.

## استراتيجية التحقيق { #investigation-strategy }

1. رشّح `RecordType` إلى `Usage` ورتّب حسب `StartTime`: لمعرفة البرامج التي استخدمت الكاميرا أو
   الميكروفون أو الموقع أثناء الحادث، ولأي مدة، وتحت أي معرّف SID.
2. ابحث عن برامج سطح المكتب في مجلدات غير معتادة (`Users\<name>\AppData`، `ProgramData`، `Temp`) وعن
   أدوات الوصول عن بُعد التي تستخدم الميكروفون أو الكاميرا. وقارن `SHA1` بـ Amcache وبالملفات المعروفة.
3. اقرأ سجلات `Consent` لمعرفة الإعدادات وقت الجمع، وسجلات `GlobalPrompt` لمعرفة البرامج التي طلبت
   الوصول وهو معطّل.
4. انظر إلى الصفوف التي قيمة `Status` فيها `Deleted`: أي الاستخدامات الأقدم التي أزالها Windows من
   الجداول.
5. تحقق من ذلك باستخدام [Prefetch](prefetch.md) و[BAM](bam.md) و[Amcache](amcache.md) و[SRUM](srum.md)
   وأحداث إنشاء العمليات.

## الإصدارات المختبرة { #tested-versions }

- قاعدتا بيانات جهاز افتراضي في المختبر من Windows 11 ‏(البنية 26300، وإصدارا المخطط 1538 و257):
  استخدامات للموقع من PowerShell ومن برنامج اختبار بحساب مستخدم وبحساب SYSTEM، وطلب أثناء تعطيل الموقع،
  و14 إعدادًا جرى التحقق منها مقابل مفاتيح `ConsentStore` في سجل Windows. وقد أُعيد بناء الصفوف وفق
  تعريفات الجداول في الجهاز الافتراضي، وكلها في ملفات `-wal` كما كانت على الجهاز.
- قواعد بيانات اصطناعية: كل الجداول، والتطبيقات المحزّمة، والمراجع التي لا تشير إلى شيء، واستخدام محظور،
  واستخدام من خدمة، وصفوف محذوفة وغير مثبَّتة، والمخطط الأقدم (1537)، والملفات التالفة والمفقودة والغريبة.
- قاعدة بيانات الاختبار في dissect.target ‏(استخدامات Edge ومسجّل الصوت)، استُخدمت محليًا: تطابق القيم
  اختبارها.

وقورنت النتائج بقراءة مستقلة أجرتها الوحدة `sqlite3` في Python. راجع
[التحقق من المحللات](../resources/validation.md#capability-access-manager).

## مزيد من التفاصيل { #further-details }

- [Microsoft — Policy CSP: Privacy (إعدادات وصول التطبيقات حسب القدرة)](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy)
- [SQLite — Write-Ahead Logging](https://www.sqlite.org/wal.html)
- [dissect.target — المكوّن الإضافي Capability Access Manager](https://github.com/fox-it/dissect.target/blob/main/dissect/target/plugins/os/windows/cam.py)
