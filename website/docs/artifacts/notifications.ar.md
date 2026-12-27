# إشعارات Windows (wpndatabase.db) { #windows-notifications-wpndatabasedb }

## ما الذي تسجله قاعدة البيانات { #what-the-database-records }

تستخدم التطبيقات منصة الإشعارات الفورية في Windows ‏(Windows Push Notification Platform) لعرض الإشعارات
المنبثقة (toast)، وتحديث مربعاتها وشاراتها (badges) في قائمة «ابدأ»، وتلقي الإشعارات الفورية الأولية
(raw). وتحتفظ خدمة المستخدم للإشعارات الفورية في Windows ‏(`WpnUserService_<id>`) الخاصة بكل مستخدم بها
في قاعدة بيانات SQLite هي `wpndatabase.db` داخل ملف تعريف المستخدم:

- `Notification`: صف واحد لكل إشعار يحتفظ به Windows، مع نوعه (`toast` أو `tile` أو `badge` أو `raw`؛
  وتدل `toastCondensed` على إشعار منبثق اختُزل إلى عنصر نائب)، وحمولة XML التي قدّمها التطبيق (العنوان
  والنص اللذان عرضهما الإشعار المنبثق، ووسيطة التشغيل، والصور والأزرار)، ووسم التطبيق ومجموعته، ووقت
  وصوله ووقت انتهاء صلاحيته؛
- `NotificationHandler`: صف واحد لكل تطبيق مسجل لدى المنصة (معرّف التطبيق: AppUserModelID، أو اسم عائلة
  حزمة مع اسم التطبيق فيها، أو مسار برنامج سطح مكتب)، مع نوعه ووقتي إنشاء الصف وآخر تغيير له؛
- `HandlerSettings` و`HandlerAssets`: إعدادات الإشعارات لكل تطبيق وأصوله؛
- `NotificationData`: القيم التي ربطها تطبيق بإشعار منبثق، مثل قيمة شريط التقدم وعنوانه؛
- `WNSPushChannel`: قنوات الإشعارات الفورية السحابية التي فتحتها التطبيقات عبر خدمات الإشعارات الفورية
  في Windows ‏(WNS)، مع معرّف URI لكل منها وأوقاتها؛
- `TimedNotification` ‏(Windows 11) و`TransientTable`: المؤقّتات وتفاصيل التسليم، وعادةً ما يكونان
  فارغين؛
- `Metadata`: عدد الإشعارات التي يحتفظ بها Windows من كل نوع لكل تطبيق.

يبقى الإشعار في الجدول إلى أن تنتهي صلاحيته أو إلى أن يزيله المستخدم أو التطبيق أو الحد الخاص بالتطبيق.
وعلى الجهاز الافتراضي المختبري، انتهت صلاحية الإشعار المنبثق بعد ثلاثة أيام من وصوله ما لم يعيّن
التطبيق وقتًا آخر؛ وأدى تجاهل الإشعار أو إزالته إلى حذف صفه؛ وبعد تجاوز 20 إشعارًا منبثقًا لكل تطبيق
(`toast:maxCount`) استبدل Windows أقدم الإشعارات المنبثقة بصفوف `toastCondensed` تحتفظ بالمعرّف والوسم
والمجموعة والأوقات دون الحمولة. وأدى استبدال إشعار منبثق بآخر له الوسم والمجموعة نفسهما إلى حذف الصف
القديم وكتابة صف جديد بمعرّف جديد. ولم يُكتب الإشعار المنبثق المجدول إلا عندما سلّمه Windows. ولم تُخزَّن
مربعات وشارات تطبيقات سطح المكتب غير المحزّمة.

<span class="evidence-strength">أفضل استنتاج:</span> تلقى Windows الإشعار من التطبيق في وقت الوصول، مع
النص والإجراءات التي أعطاها له التطبيق. ووجوده لا يُظهر أن المستخدم رآه أو قرأه أو تصرّف بناءً عليه، والنص
هو ما كتبه التطبيق.

## الموقع والجمع { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db-wal
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db-shm
```

تعمل قاعدة البيانات في وضع سجل الكتابة المسبقة (write-ahead log، WAL) في SQLite، وتُبقيها الخدمة مفتوحة
ما دام المستخدم مسجلًا دخوله. ولا توجد أحدث تغييراتها إلا في `wpndatabase.db-wal` إلى أن ينسخها SQLite
إلى ملف قاعدة البيانات، وهو ما يحدث افتراضيًا عندما يبلغ السجل نحو 1,000 صفحة: فعلى الجهاز الافتراضي
المختبري كانت كل الإشعارات المنبثقة في جلسة اختبار لا تزال في ملف `-wal` وحده. اجمع دائمًا ملف `-wal`
المجاور لقاعدة البيانات؛ أما ملف `-shm` فليس إلا فهرسًا للسجل. وقد تتأخر أوقات نظام الملفات للملفات
المفتوحة عن محتواها، فلا تؤرّخ الإشعارات بها. ويقرأ إدخال المجلد و`auto-parse` كل ملف `wpndatabase.db`
على أي عمق مع الملفات المجاورة له؛ استخدم `-f` لقاعدة بيانات واحدة.

احتفظت الإصدارات الأولى من Windows 10 بالإشعارات في ملف مختلف في المجلد نفسه هو `appdb.dat`. ولا
يقرؤه Juntei.

## تحذيرات للمحلل { #analyst-cautions }

- `ArrivalTime` هو الوقت الذي خزّن فيه Windows الإشعار: وعلى الجهاز الافتراضي المختبري وقع بين الوقتين
  المسجلين قبل استدعاء التطبيق وبعده مباشرة. وفي الإشعار المنبثق المجدول يكون وقت التسليم.
- `ExpiryTime` موعد نهائي مجدول: قيمة `ExpirationTime` التي عيّنها التطبيق، وإلا (على الجهاز الافتراضي
  المختبري) فبعد ثلاثة أيام من الوصول. والوقت الواقع في الماضي عند الجمع يعني أن Windows لم يكن قد أزال
  الصف بعد.
- `BootTime` هو الإقلاع الذي وصل فيه الإشعار (`BootId`، وهو FILETIME طابق على الجهاز الافتراضي المختبري
  وقت الإقلاع الذي أبلغ عنه WMI). ويُعيَّن `ExpiresOnReboot` عندما يطلب التطبيق أن يغادر الإشعار مركز
  الإشعارات عند إعادة التشغيل التالية.
- قيمة `HandlerCreatedTime` للمعالج (handler) هي وقت تسجيل التطبيق لدى المنصة أول مرة (على الجهاز
  الافتراضي المختبري، أول إشعار منبثق لمعرّف تطبيق جديد)، و`HandlerModifiedTime` هو وقت آخر تغيير لصفه.
  ويُكتبان نصًا بتوقيت UTC. ويبقى المعالج بعد زوال إشعاراته، ولذلك قد يُظهر أن تطبيقًا أرسل إشعارات بعد
  زوالها بوقت طويل.
- العنوان والنص الأساسي والصور هي ما وضعه التطبيق في الحمولة. ويختار معرّفَ التطبيق البرنامجُ الذي أطلق
  الإشعار: فيمكن لأي برنامج أن يطلق إشعارات منبثقة تحت معرّف PowerShell أو تحت معرّف مختلق، كما تفعل
  بيانات الاختبار المختبرية.
- `DisplayTimestamp` وقت اختار التطبيق عرضه، وليس وقت وصول الإشعار. والقيمة التي لا منطقة زمنية لها
  تُحفظ كما كُتبت.
- لا تحتوي صفوف `toastCondensed` على نص. وقد يبقى الإشعار المنبثق الكامل الذي حلّت محله صفًا محذوفًا.
- لا توجد في الجدول الإشعارات التي أزالها المستخدم أو التطبيق. وتُستعاد الصفوف المحذوفة التي بقيت في
  المساحة الحرة أو في صفحات أقدم من ملف `-wal` بقيمة `Status` هي `Deleted`، مع درجة ثقة ومكان العثور
  عليها. وتكون ثقتها عادةً `Low`؛ والشكل الذي يلائم صفًا لكنه لا يحمل وقتًا صالحًا يُذكر ذلك عنه في
  `Problems`. ولا تُكتب الإصدارات السابقة من الصفوف التي لا تزال حالية (المعرّف والنوع نفسهما).
- مفاتيح `HandlerSettings` غير موثقة من Microsoft، وتُحفظ كما هي مخزنة. وكان لتطبيق سطح مكتب جديد على
  الجهاز الافتراضي المختبري `s:toast` و`s:banner` بالقيمة 1.
- تحمل معرّفات URI لقنوات الإشعارات الفورية رموز وصول إلى الخدمة السحابية للتطبيق. فتعامل معها على أنها
  بيانات حساسة.
- تُحفظ قيمة `DataVersion` كما هي مخزنة. وعلى الجهاز الافتراضي المختبري، أعاد Windows كتابتها في كل صف
  بعد إشعار منبثق يحمل بيانات مربوطة.

## التحليل باستخدام Juntei { #parse-with-juntei }

```text
Usage: juntei parse-sqlite notifications <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows notification databases
                         (wpndatabase.db)
  -f, --file <FILE>      File path to one wpndatabase.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite notifications -d Users -o notifications.csv
juntei parse-sqlite notifications -f wpndatabase.db -t jsonl \
  | jq 'select(.RecordType == "Notification") | {ArrivalTime, AppID, Title, Body, Launch}'
```

CSV هو تنسيق الملف الافتراضي. باستخدام `-t csv` أو `-t json` أو `-t jsonl` دون `-o`، تُكتب السجلات
إلى stdout. عند غياب الخيارين، يُعرض ملخص فقط. أضف `-C` لاستبدال ناتج موجود. ولا يُكتب الإخراج أبدًا
فوق قاعدة البيانات أو ملف `-wal` أو `-shm` الخاص بها، حتى مع `-C`.

يقرأ Juntei قاعدة البيانات دون SQLite ودون تغييرها، مطبّقًا الإطارات المثبَّتة (committed) في ملف `-wal`
الخاص بها كما يفعل SQLite. ويكتب ملفًا واحدًا فيه عمود `RecordType`:

- `Notification`: سجل واحد لكل صف في `Notification`، مع معرّف تطبيق معالجه ونوعه وأوقاته، وقيم
  `NotificationData` الخاصة به؛
- `Handler`: سجل واحد لكل صف في `NotificationHandler`، حتى للتطبيقات التي لا إشعارات لها، مع عدد
  إشعاراته الحالية وإعداداته وأصوله؛
- `PushChannel` و`TimedNotification`: سجل واحد لكل صف في هذين الجدولين، مع معرّف تطبيق المعالج؛

ثم الصفوف المحذوفة المستعادة. والمعالجات والقنوات قليلة، وإبقاؤها في الملف نفسه مع الإشعارات يجمع سياق
كل تطبيق في جدول واحد؛ رشّح حسب `RecordType` للفصل بينها. ويُعثر على الجداول وأعمدتها بأسمائها، ولذلك
يُقرأ مخططا Windows 10 وWindows 11 كلاهما؛ أما الأعمدة التي لا تُفسَّر فتحتفظ بقيمها في `OtherColumns`.

تُقرأ حمولة XML دون إعلان نوع المستند (document type declaration) الخاص بها، وضمن حدود لحجمها وعمقها
وعدد عناصرها. والعنوان هو أول نص في أول ربط (binding) يحتوي على نص، والنص الأساسي هو بقية نص ذلك
الربط؛ ويُحفظ النص الموضوع بوصفه إسنادًا (attribution) على حدة. ويكرر المربع نصه في ربط لكل حجم، ولذلك
لا يُقرأ إلا الأول؛ وتُسرد قوالب جميعها. والحمولة غير السليمة البنية تحتفظ بما قُرئ قبل التلف، مع ملاحظة
في `Problems`. وتحمل الإشعارات الأولية بيانات التطبيق نفسه، وتُحفظ كما هي مخزنة ولا تُقرأ بوصفها XML.

يعدّ الملخص قواعد البيانات (وعدد ما طُبّق عليه منها ملف `-wal`)، والمستخدمين، وإصدارات المخطط،
والإشعارات حسب النوع، والتطبيقات التي لها إشعارات، والمعالجات، وقنوات الإشعارات الفورية، والصفوف
المحذوفة المستعادة، ونطاق أوقات الوصول، والسجلات التي لا وقت لها على الإطلاق، والمشكلات. ويُبلَّغ عن
قاعدة البيانات التي يكون ملف `-wal` الخاص بها مفقودًا أو غير قابل للقراءة أو تالفًا، وتُقرأ قدر الإمكان.
ويُبلَّغ عن أي ملف يحمل الاسم `wpndatabase.db` وليس قاعدة بيانات إشعارات ويُتخطّى؛ وتُقرأ قواعد البيانات
الأخرى مع ذلك.

## حقول الإخراج { #output-fields }

| الحقل | التفسير |
|---|---|
| `SourceFile` | قاعدة البيانات المقروءة، نسبةً إلى مجلد الإدخال، أو اسمها مع `-f`. |
| `User`، `UserSource` | المستخدم: مجلد ملف التعريف في مسار قاعدة البيانات (`ProfilePath`). ويكون فارغًا لقاعدة بيانات خارج مجلد ملف تعريف. |
| `RecordType` | `Notification` أو `Handler` أو `PushChannel` أو `TimedNotification`. |
| `Status` | تشير `Live` إلى الصفوف الحالية و`Deleted` إلى الصفوف المحذوفة المستردة. تدل `Uncommitted` على معاملة غير مثبّتة و`InvalidWAL` على إطار سجل غير صالح. تظل الفئتان الأخيرتان في التصدير وتُستبعدان من عدد الصفوف المحذوفة ومن `super-timeline`. |
| `ArrivalTime`، `ExpiryTime` | وقت وصول الإشعار ووقت انتهاء صلاحيته (UTC). |
| `NotificationType` | `toast` أو `tile` أو `badge` أو `raw` أو `toastCondensed`، كما خُزّن. |
| `AppID`، `HandlerType` | معرّف تطبيق المعالج ونوعه: `app:desktop` (برنامج سطح مكتب أو معرّف تطبيق سجّله)، أو `app:immersive` (تطبيق محزّم)، أو `app:system` (مكوّن من Windows). |
| `Title`، `Body`، `Attribution` | نص الحمولة: السطر الأول؛ والأسطر الأخرى مربوطة بفواصل أسطر؛ والنص الموضوع بوصفه إسنادًا. |
| `Launch`، `ActivationType`، `Scenario` | وسيطة `launch` في العنصر الجذر (ما يفتحه النقر على الإشعار المنبثق أو ما يمرره إلى التطبيق)، و`activationType` و`scenario` (مثل `reminder` أو `alarm` أو `incomingCall`). |
| `Template` | قالب كل ربط، مربوطة بـ `, `: ‏`ToastGeneric` لمعظم الإشعارات المنبثقة، وأحجام المربع، مثل `TileSmall, TileMedium, TileWide`. |
| `ImageSources` | قيمة `src` لكل صورة، مربوطة بـ ` \| ` في CSV. |
| `Actions` | قيم `Content` و`Args` (أي `arguments`) و`ActivationType` لكل زر أو عنصر قائمة؛ وفي CSV بصيغة `content (arguments)` مربوطة بـ ` \| `. |
| `BadgeValue` | قيمة `value` للشارة: رقم أو اسم رمز (glyph). |
| `DisplayTimestamp` | قيمة `displayTimestamp` في الحمولة بتوقيت UTC، أو كما كُتبت إذا لم تكن لها منطقة زمنية. |
| `Tag`، `Group` | وسم التطبيق ومجموعته للإشعار، كما هما مخزنان. والإشعار الجديد الذي له الوسم والمجموعة نفسهما يحل محل القديم. |
| `NotificationData` | القيم المربوطة بالعناصر النائبة `{placeholders}` في الحمولة، حسب المفتاح. |
| `ExpiresOnReboot` | ما إذا كان الإشعار يُزال عند الإقلاع التالي. |
| `BootTime` | `BootId`: بداية الإقلاع الذي وصل فيه الإشعار (UTC). |
| `HandlerCreatedTime`، `HandlerModifiedTime` | وقت إنشاء صف المعالج ووقت آخر تغيير له (UTC). وفي سجلات الإشعارات والقنوات يصفان معالج السجل. |
| `NotificationCount` | في سجلات المعالجات: الإشعارات الحالية للمعالج. |
| `HandlerSettings`، `HandlerAssets` | في سجلات المعالجات: صفوف `HandlerSettings` و`HandlerAssets` الخاصة بالمعالج، حسب المفتاح. |
| `WNSID`، `ParentID` | قيمة `WNSId` للمعالج (في العينات `NonImmersivePackage` لبرنامج سطح المكتب؛ و`System` أو اسم حزمة لمكوّن من Windows؛ وفارغة للتطبيقات المحزّمة) و`ParentId`. |
| `ChannelID`، `ChannelURI` | معرّف قناة الإشعارات الفورية ومعرّف URI الخاص بها. |
| `ChannelCreatedTime`، `ChannelExpiryTime` | وقت فتح قناة الإشعارات الفورية ووقت انتهاء صلاحيتها (UTC). |
| `URL` | قيمة `Url` للإشعار المؤقّت. |
| `NotificationID`، `Order` | قيمة `Id` للإشعار (تبقى عندما يكثّفه Windows) و`Order`، وهو مفتاح الصف (قيمة جديدة لكل صف جديد). |
| `HandlerID` | قيمة `RecordId` للمعالج. |
| `ActivityID` | معرّف GUID ‏`ActivityId` للإشعار؛ ويكون فارغًا إذا كان كله أصفارًا. |
| `PayloadType`، `DataVersion` | كما هما مخزنان. |
| `TransientTable` | صفوف `TransientTable` الخاصة بالإشعار، بوصفها كائنات. |
| `Payload` | الحمولة كما هي مخزنة: نص XML، أو نص UTF-16 ذو علامة ترتيب البايتات بعد فك ترميزه، أو أرقام ست عشرية للبايتات الأخرى. |
| `OtherColumns` | أعمدة الصف التي لا تُفسَّر، مع قيمها (مثل `WNFEventName` و`ContainerSid` للمعالج، و`DeviceVersion` لقناة الإشعارات الفورية، و`TimerEventId` و`WnfStateName` للإشعار المؤقّت). |
| `Confidence`، `RecoveredFrom`، `LostColumns` | للصف المستعاد: مدى اليقين من مطابقته لجدوله، ومكان العثور على سجله (الصفحة، أو الإزاحة، أو المساحة الحرة، أو إطار أقدم في `-wal`)، والأعمدة التي فُقدت قيمها. |
| `Problems` | القيم التي لم يُفك ترميزها، والأوقات التي ليست أوقاتًا، وتلف الحمولة، والمعالجات المفقودة، وغير ذلك من التلف. لا تُخفِها. |

تُخزَّن `ArrivalTime` و`ExpiryTime` و`BootTime` وأوقات قنوات الإشعارات الفورية بصيغة FILETIME، وتُكتب
بتوقيت UTC بدقتها البالغة 100 نانوثانية. وتُخزَّن أوقات المعالج نصًا يكتبه SQLite بتوقيت UTC
(`YYYY-MM-DD HH:MM:SS`). والصفر يعني عدم التعيين ويعطي حقلًا فارغًا. والقيمة التي ليست وقتًا تُستبعد من
حقلها ويُذكر اسمها في `Problems`.

تحتفظ JSON وJSONL بالحقول نفسها بالترتيب نفسه وبقيم ذات أنواع: تبقى الأرقام أرقامًا، وتكون
`ExpiresOnReboot` إما `true` أو `false`، وتكون القيم المفقودة `null`. وتكون `ImageSources` و`Actions`
و`TransientTable` و`LostColumns` قوائم، و`NotificationData` و`HandlerSettings` و`HandlerAssets`
و`OtherColumns` كائنات تُحفظ مفاتيحها كما هي مخزنة.

## سلوك الجدول الزمني { #timeline-behavior }

يحفظ `auto-parse` السجلات بوصفها `Communication/Notifications.csv` (أو `.json`/`.jsonl`) ويضيفها إلى
الجدول الزمني المدمج `-j`. وينشئ `super-timeline` حدثًا واحدًا لكل وقت معيَّن:

| السجل | الحقل | الحدث |
|---|---|---|
| `Notification` | `ArrivalTime` | `Windows notification arrived (<type>)` |
| `Notification` | `ExpiryTime` | `Windows notification expiration (<type>, scheduled removal)` |
| `Handler` | `HandlerCreatedTime` | `Windows notification handler created (app registered for notifications)` |
| `Handler` | `HandlerModifiedTime` | `Windows notification handler last modified` (only when it differs from the creation) |
| `PushChannel` | `ChannelCreatedTime` | `Windows push notification channel created` |
| `PushChannel` | `ChannelExpiryTime` | `Windows push notification channel expiration (scheduled)` |

يكون `<type>` نوع الإشعار. ويُصنَّف الوصول على أنه `recorded_activity`، وإنشاء المعالج وآخر تغيير له
وإنشاء القناة على أنها `activity_metadata`، وأوقات انتهاء الصلاحية على أنها `configuration_metadata`، أي
أوقات مجدولة لا تصف شيئًا قد حدث. ومسار الحدث هو معرّف التطبيق. وتظهر أوقات المعالج مرة واحدة في سجله
الخاص، لا في كل إشعار. ولا تُنشئ `BootTime` و`DisplayTimestamp` أحداثًا. ويبقى السجل الذي لا يحمل أي وقت
في الإخراج المحلل ويُحتسب ضمن السجلات غير المحددة بوقت.

## استراتيجية التحقيق { #investigation-strategy }

1. اسرد سجلات `Handler`: أي التطبيقات كانت مسجلة لتلقي الإشعارات، ومنذ متى. ويستحق برنامج سطح مكتب غير
   متوقع، أو معرّف تطبيق يبدو مختلقًا، نظرة أدق.
2. اقرأ سجلات `Notification` حسب `ArrivalTime`: معاينات الدردشة والبريد، وتنبيهات منتجات الأمان، وإشعارات
   المتصفحات، والتذكيرات، ووسيطات التشغيل التي كانت الإشعارات المنبثقة ستفتحها.
3. افحص الصفوف التي قيمة `Status` فيها `Deleted` بحثًا عن إشعارات أُزيلت منذ ذلك الحين، وصفوف
   `toastCondensed` بحثًا عن تطبيقات أرسلت كثيرًا من الإشعارات المنبثقة.
4. قارن `ExpiryTime` بوقت الجمع: فالجدول لا يحتفظ إلا بالإشعارات التي لم تكن صلاحيتها قد انتهت ولم تكن قد
   أُزيلت بعد، وبأحدثها فقط لكل تطبيق.
5. تحقق من ذلك باستخدام بيانات التطبيقات نفسها، وجدول الإشعارات الفورية في [SRUM](srum.md)، وسجلات
   الأحداث، و[Prefetch](prefetch.md) للبرامج المذكورة في `AppID`.

## الإصدارات المختبرة { #tested-versions }

تستخدم الاختبارات قاعدة بيانات Windows 10 العامة من Plaso ‏(إصدار المخطط 7) وقواعد بيانات أُعدّت لها.
اثنتان منها تعيدان إنتاج الصفوف التي خزّنها Windows 11 ‏(البنية 26300، إصدار المخطط 8) على جهاز افتراضي
مختبري لإشعارات منبثقة وهمية أُطلقت من PowerShell تحت ثلاثة معرّفات تطبيقات: إحداهما والتغييرات لا تزال
في ملف `-wal`، والأخرى بعد التكثيف وعمليات الإزالة ونقطة تحقق (checkpoint). وتضم قواعد البيانات الاصطناعية
كل أنواع الإشعارات وقيمًا غريبة وحمولات تالفة، ومعاملة متراجَعًا عنها، وجدولًا بالحد الأدنى، وقاعدة بيانات
لبرنامج آخر؛ كما تُتلف الاختبارات صفحات وتقتطع ملفات وتكسر سجلات. وقد تُحقِّق من النتائج بمقارنتها بقراءة
مستقلة باستخدام الوحدة `sqlite3` في Python وElementTree، وبكل حالة مثبَّتة لكل ملف `-wal`، وبقيم الاختبار
في Plaso، وعلى الجهاز الافتراضي المختبري بأوقات إطلاق الإشعارات المنبثقة ووقت الإقلاع.

## مزيد من التفاصيل { #further-details }

- [Microsoft — مخططات المربعات والإشعارات المنبثقة والشارات](https://learn.microsoft.com/en-us/uwp/schemas/tiles/tiles-xml-schema-portal)
- [Microsoft — مخطط الإشعارات المنبثقة](https://learn.microsoft.com/en-us/uwp/schemas/tiles/toastschema/schema-root)
- [Microsoft — مخطط محتوى إشعارات التطبيقات](https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/app-notifications-schema)
- [Microsoft — شريط التقدم وربط البيانات في الإشعارات المنبثقة](https://learn.microsoft.com/en-us/windows/apps/design/shell/tiles-and-notifications/toast-progress-bar)
- [Microsoft — ToastNotification.ExpirationTime](https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotification.expirationtime)
- [Microsoft — نظرة عامة على خدمات الإشعارات الفورية في Windows ‏(WNS)](https://learn.microsoft.com/en-us/windows/apps/design/shell/tiles-and-notifications/windows-push-notification-services--wns--overview)
- [SQLite — Write-Ahead Logging](https://www.sqlite.org/wal.html)
- [Plaso — محلل الإشعارات الفورية في Windows](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_push_notification.py)
- [Velociraptor — تعريف خدمة الإشعارات في SQLiteHunter](https://github.com/Velocidex/SQLiteHunter/blob/master/definitions/Windows_Notification_Service.yaml)
- [Velociraptor — Windows.Forensics.NotificationsDatabase](https://github.com/Velocidex/velociraptor-docs/blob/master/content/exchange/artifacts/Windows.Forensics.NotificationsDatabase.yaml)
