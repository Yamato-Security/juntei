# جمع الأدلة { #collecting-evidence }

يحلل Juntei الملفات التي جُمعت مسبقًا من Windows. استخدم أداة اقتناء موثوقة وحافظ على البيانات الوصفية الأصلية كلما أمكن.

[auto-parse --vhdx](../commands/auto-parse.md#vhdx-disk-images): Linux / macOS / Windows.

[auto-parse --e01](../commands/auto-parse.md#e01-and-ex01-disk-images): Linux / macOS / Windows.

## المواقع الشائعة { #common-locations }

| الأثر الرقمي | الموقع المعتاد |
|---|---|
| Amcache | `C:\Windows\AppCompat\Programs\Amcache.hve` |
| `$MFT` | ملف البيانات الوصفية لوحدة تخزين NTFS ‏`C:\$MFT` |
| `$LogFile` | ملف البيانات الوصفية لوحدة تخزين NTFS ‏`C:\$LogFile` |
| Prefetch | `C:\Windows\Prefetch\*.pf` |
| دفتر يومية USN | دفق البيانات الوصفية لـ NTFS ‏`C:\$Extend\$UsnJrnl:$J` |
| SRUM | `C:\Windows\System32\sru\SRUDB.dat` |
| تسجيل وصول المستخدمين (Windows Server) | `C:\Windows\System32\LogFiles\Sum\` |
| Internet Explorer وEdge القديم (WebCache) | `%LOCALAPPDATA%\Microsoft\Windows\WebCache\` |
| فهرس Windows Search | `C:\ProgramData\Microsoft\Search\Data\Applications\Windows\Windows.edb` ‏(من Windows 7 حتى 11 21H2؛ و`Windows.db` و`Windows-gather.db` بدءًا من 22H2) |
| المخطط الزمني لـ Windows | `%LOCALAPPDATA%\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db` مع ملفي `-wal` و`-shm` الخاصين به |
| إشعارات Windows | `%LOCALAPPDATA%\Microsoft\Windows\Notifications\wpndatabase.db` مع ملفي `-wal` و`-shm` الخاصين به |
| Outlook | `%LOCALAPPDATA%\Microsoft\Outlook\*.ost`، `%USERPROFILE%\Documents\Outlook Files\*.pst` ‏(`%LOCALAPPDATA%\Microsoft\Outlook\*.pst` قبل Outlook 2010)، `%APPDATA%\Microsoft\Templates\*.oft`، وملفات `.msg` أينما حُفظت |
| متصفحات الويب | `%LOCALAPPDATA%\Google\Chrome\User Data\`، و`%LOCALAPPDATA%\Microsoft\Edge\User Data\`، و`%APPDATA%\Mozilla\Firefox\Profiles\`، ومجلدات ملفات التعريف الخاصة بالمتصفحات الأخرى |
| LNK / Recent | `%APPDATA%\Microsoft\Windows\Recent\*.lnk` ومواقع أخرى للمستخدم/النظام |
| Jump Lists | `%APPDATA%\Microsoft\Windows\Recent\AutomaticDestinations` و`CustomDestinations` |
| ذاكرة التخزين المؤقت لصور RDP النقطية | `%LOCALAPPDATA%\Microsoft\Terminal Server Client\Cache\` |
| سلة المحذوفات | `$Recycle.Bin\<SID>\$I*` و`$R*` على كل وحدة تخزين |
| ShimCache | خلية `SYSTEM`: ‏`...\Session Manager\AppCompatCache\AppCompatCache` |
| حجر Defender | `C:\ProgramData\Microsoft\Windows Defender\Quarantine` |
| قاعدة بيانات Active Directory (وحدات التحكم بالمجال) | `C:\Windows\NTDS\ntds.dit` مع `edb*.log` و`edb.chk` |
| SYSVOL (وحدات التحكم بالمجال) | `C:\Windows\SYSVOL\domain\Policies\` (`SYSVOL_DFSR` في المجالات التي رُحّلت إلى DFSR) |
| ذاكرة التخزين المؤقت لنهج المجموعة والنهج المحلي | `C:\Windows\System32\GroupPolicy\` |
| سجل Windows للجهاز | `C:\Windows\System32\config\SYSTEM`، `SOFTWARE`، `SAM`، `SECURITY` |
| سجل Windows للمستخدم | `%USERPROFILE%\NTUSER.DAT`، `%LOCALAPPDATA%\Microsoft\Windows\UsrClass.dat` |

## الملفات التي يجب جمعها معًا { #files-that-must-travel-together }

يحاول Juntei افتراضيًا إعادة تطبيق سجلات المعاملات في الذاكرة لقواعد بيانات ESE الواردة أدناه. اجمع مع كل قاعدة بيانات التسلسل الكامل للسجلات المطابقة وملف نقطة التحقق. إذا تعذرت إعادة التطبيق، يوضح Juntei السبب ويقرأ قاعدة البيانات الأصلية. تحقق من حالة إعادة التطبيق قبل افتراض أن البيانات تتضمن التغييرات الأخيرة.

- اجمع خلايا سجل Windows مع ملفات `.LOG` و`.LOG1` و`.LOG2` المجاورة. ويمكن لـ Juntei إعادة تطبيق السجلات
  لأوامر سجل Windows ولـ ShimCache عندما تكون الخلية غير متسقة (dirty).
- اجمع `SRUDB.dat` الخاص بـ SRUM مع سجلات المعاملات `SRU*.log` و`SRU.chk` الموجودة بجانبه. وعندما تكون
  قاعدة البيانات غير متسقة، يعيد Juntei تطبيق السجلات في الذاكرة؛ ومن دونها تكون القيود الموجودة في السجلات
  فقط غير متاحة.
- اجمع `$MFT` بجانب `$Extend/$J` عندما يكون ذلك ممكنًا. فسجل USN يخزن مراجع ملفات الأب،
  لا مسارًا كاملًا؛ ويحسّن MFT حل المسارات.
- اجمع `$LogFile` مع `$MFT` لوحدة التخزين نفسها في أقرب وقت ممكن. فـ `$LogFile` يلتف
  بسرعة؛ وقد يؤدي الجمع اللاحق إلى فقدان سجلات الإعادة/التراجع (redo/undo) الأقدم بالكامل.
- اجمع SRUM مع خلية `SOFTWARE` المطابقة لحل أسماء الحسابات وملفات تعريف Wi-Fi.
- اجمع مجلد `Sum` الخاص بتسجيل وصول المستخدمين بأكمله: فـ `SystemIdentity.mdb` يعطي أسماء الأدوار
  ويسرد قواعد بيانات `{GUID}.mdb` السنوية. وكما في SRUM، يعيد Juntei تطبيق سجلات المعاملات `Svc*.log`
  و`Svc.chk` الموجودة بجانب قاعدة بيانات غير متسقة.
- اجمع قواعد بيانات المتصفحات مع ملفات `-wal` المجاورة لها (`places.sqlite-wal`،
  `cookies.sqlite-wal`): فأحدث التغييرات، وإصدارات الصفحات الأقدم التي تُستعاد منها الإدخالات المحذوفة،
  لا توجد هناك إلا إلى أن ينفذ المتصفح نقطة تحقق (checkpoint).
- اجمع `ActivitiesCache.db` مع ملف `ActivitiesCache.db-wal` المجاور له. فالخدمة تحتفظ بأحدث الأنشطة في
  ملف `-wal`، وفي Windows 11 قد تكون كل الجداول هناك بينما ملف قاعدة البيانات صفحة فارغة.
- اجمع `wpndatabase.db` مع ملف `wpndatabase.db-wal` المجاور له: فأحدث الإشعارات والإصدارات الأقدم من
  الصفحات التي تُستعاد منها الإشعارات المحذوفة تبقى في ملف `-wal` إلى أن ينسخ SQLite السجل إلى قاعدة
  البيانات، وهو ما يحدث افتراضيًا عندما يبلغ السجل نحو 1,000 صفحة.
- اجمع مجلد `WebCache` بأكمله: فـ Windows يُبقي `WebCacheV01.dat` مفتوحًا ما دام المستخدم مسجلًا دخوله،
  ولا توجد أحدث تغييراته إلا في سجلات المعاملات `V01*.log`، التي يعيد Juntei تطبيقها في الذاكرة.
- اجمع مجلد `Applications\Windows` الخاص بـ Windows Search بأكمله من صورة، أو من نسخة ظل لوحدة التخزين، أو بعد
  إيقاف خدمة `WSearch`: فالملف `Windows.edb` مفتوح ما دامت الخدمة تعمل، ولا توجد أحدث تغييراته إلا في
  سجلات المعاملات `MSS*.log`، التي يعيد Juntei تطبيقها في الذاكرة. وفي Windows 11 22H2 والإصدارات الأحدث، توجد
  أحدث تغييرات `Windows.db` و`Windows-gather.db` في ملفات `-wal` الخاصة بهما، التي يقرؤها Juntei: فاجمعها
  أيضًا.
- اجمع ملفات OST وPST الخاصة بـ Outlook وOutlook مغلق، أو من صورة قرص أو نسخة ظل لوحدة التخزين
  (volume shadow copy): فـ Outlook يُبقيها مفتوحة ما دام يعمل. وابحث أيضًا عن ملفات PST خارج المجلدات
  الافتراضية: فالمستخدمون ينقلون الأرشيفات إلى مجلدات ومحركات أقراص ومشاركات ملفات أخرى.
- اجمع شجرة `Quarantine` الخاصة بـ Defender بأكملها حتى يمكن مطابقة Entries وResourceData وResources.
- اجمع مجلد NTDS بأكمله من وحدة التحكم بالمجال (`ntds.dit` وكل ملفات `edb*.log` و`edb.chk`) في
  لحظة زمنية واحدة، مع SYSVOL من وحدة التحكم بالمجال نفسها. فقد لا توجد أحدث تغييرات قاعدة البيانات إلا
  في سجلات المعاملات، التي يعيد Juntei تطبيقها في الذاكرة: راجع
  [قاعدة بيانات غير متسقة](../commands/gpo-analysis.md#a-dirty-database).

## تحذيرات للأنظمة الحية { #live-system-cautions }

قد تتغير الملفات المفتوحة أثناء النسخ. وقد تكون خلايا سجل Windows وقواعد بيانات ESE غير متسقة داخليًا.
وقد لا يفرّغ ShimCache أحدث إدخالاته الموجودة في الذاكرة حتى إيقاف التشغيل. ويُفضَّل استخدام أداة جمع جنائية
تستخدم لقطات وحدات التخزين أو الوصول الخام على النسخ العادي للملفات.

## السلامة { #safety }

قد تحتوي الأدلة على برمجيات خبيثة، وعينات استغلال، وملفات LNK ضارة، ونصوص صيغ جداول بيانات.
حلّل على نظام معزول، ولا تنفّذ الدفقات المستعادة، ولا تستخدم `--extract` إلا عندما
تعتزم التعامل مع محتوى خطير. واحتفظ بالمصدر الأصلي دون مساس بشكل منفصل.
