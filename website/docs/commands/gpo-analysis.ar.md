# تحليل نهج المجموعة { #group-policy-analysis }

كثيرًا ما يستخدم المهاجمون الذين يسيطرون على مجال نهجَ المجموعة للوصول إلى كل أجهزة الكمبيوتر دفعة واحدة:
فالمهمة المجدولة الفورية أو البرنامج النصي لبدء التشغيل أو المسؤول المحلي الجديد في كائن نهج المجموعة (GPO)
يعمل على كل كمبيوتر ينطبق عليه هذا الـ GPO عند التحديث التالي للنهج. ويعيد `juntei gpo-analysis` بناء نهج
المجموعة دون اتصال من `ntds.dit` الخاص بوحدة تحكم بالمجال، مع SYSVOL وأجهزة الكمبيوتر المجمّعة عند توفرها،
للإجابة عن الأسئلة التالية:

- ما كائنات GPO الموجودة، وأيها تغيّر، ومتى تغيّر كل إعداد وعلى أي وحدة تحكم بالمجال؛
- ماذا تفعل (المهام المجدولة، والبرامج النصية، والمجموعات المحلية، والخدمات، وقيم سجل Windows، وحقوق المستخدمين)؛
- أين ترتبط، ومن يمكنه تحريرها؛
- على من تنطبق، وما الذي يذكر كل كمبيوتر مجمّع أنه طبّقه؛
- ما الموجود في مصدر وغير الموجود في آخر (GPO موجود في SYSVOL فقط، أو ارتباط بـ GPO مفقود، أو GPO
  موجود فقط في سجلات المعاملات لقاعدة بيانات غير متسقة).

يشرح [دليل نهج المجموعة](../artifacts/group-policy-ad.md) الأدلة، وكل جدول، وإلى أي حد يمكن الوثوق بكل قيمة.

## الاستخدام { #usage }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei gpo-analysis -f <NTDS.DIT> -o <DIR> [OPTIONS]

Input:
  -d, --directory <DIR>  Evidence directory: its ntds.dit databases, SYSVOL and collected computers are used
  -f, --file <FILE>      File path to one ntds.dit (the transaction logs beside it are searched as well)
      --sysvol <DIR>     SYSVOL: a Policies folder, the SYSVOL folder or a collection holding it
      --hosts <DIR>      Collected computers whose registry and Group Policy cache confirm what applied
      --no-log-replay    Read ntds.dit without replaying logs. Still search the logs for GPO GUIDs

Output:
  -o, --output <DIR>        Directory to save the tables in
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl
  -C, --clobber             Overwrite files when saving
      --affected-limit <N>  Save at most this many Affected rows per GPO (the counts in GPOs stay complete)
      --no-affected         Leave out the Affected table (the counts in GPOs stay complete)

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

## أمثلة { #examples }

```bash
# A domain controller's database alone
juntei gpo-analysis -f DC01/C/Windows/NTDS/ntds.dit -o gpo

# With SYSVOL and the collected computers
juntei gpo-analysis -f DC01/C/Windows/NTDS/ntds.dit --sysvol DC01/C/Windows/SYSVOL --hosts collection/ -o gpo

# A collection: the databases, SYSVOL and the computers are found in it
juntei gpo-analysis -d collection/ -o gpo -t jsonl

# A large domain: keep every count, save at most 1,000 Affected rows per GPO
juntei gpo-analysis -f ntds.dit -o gpo --affected-limit 1000
```

## المدخلات { #inputs }

- يقرأ `-f` ملف `ntds.dit` واحدًا ويبحث عن سجلات المعاملات ونقطة التحقق الخاصة به.
- يقرأ `-d` كل ملفات `ntds.dit` تحت المجلد (مع مجلد فرعي في الإخراج لكل قاعدة بيانات عندما تكون هناك
  عدة قواعد)، ومجلدات GPO في SYSVOL ‏(`Policies\{GUID}`، وكذلك تحت `SYSVOL_DFSR`)، وكل كمبيوتر مجمّع،
  ويعثر عليها كما يعثر عليها `auto-parse`.
- يحدد `--sysvol` موقع SYSVOL عندما يكون في مكان آخر: مجلد `Policies`، أو مجلد `SYSVOL`، أو مجموعة
  أدلة مجمّعة تحتويه. وتُقرأ النسخ الموجودة في المجلدات الخاصة بـ DFS Replication ‏(`DfsrPrivate`) وتُوسم
  على هذا الأساس.
- يحدد `--hosts` مجموعة مجمّعة من أجهزة الكمبيوتر. ويقرأ Juntei خلية `SOFTWARE` لكل كمبيوتر، وملفات
  `NTUSER.DAT` لمستخدميه، وذاكرة التخزين المؤقت لنهج المجموعة، والنهج المحلي (`System32\GroupPolicy`)،
  مع إعادة تطبيق سجلات معاملات الخلايا.

يتبع `auto-parse` مسار SYSVOL المسجّل في `Netlogon\Parameters\SysVol` حتى عندما يكون `ntds.dit` وSYSVOL على محركي أقراص مختلفين. حدد المجلد الذي يضم وحدات تخزين وحدة تحكم المجال. يسرد `gpo-analysis -d` النسخ الأخرى في `Files` و`Settings` ويوضح أسباب استبعادها من المقارنة في `Problems`. لمقارنة زوج محدد، استخدم `-f` مع `--sysvol`.

تُقرأ ملفات نهج المجموعة وحالة نهج المجموعة على أجهزة الكمبيوتر بمحللات `parse-file group-policy`
و`parse-registry group-policy`؛ راجع
[دليل ملفات نهج المجموعة وحالة نهج المجموعة في سجل Windows](../artifacts/group-policy.md).

لا يُفك تشفير أي شيء: فلا تُقرأ أبدًا تجزئات كلمات المرور ولا مفتاح تشفير قاعدة البيانات، ويُبلَّغ عن
`cpassword` الخاص بتفضيلات نهج المجموعة (Group Policy Preferences) بأنه موجود دون قيمته. والمدخلات
تُقرأ فقط، ويجب أن يكون مجلد الإخراج خارجها.

## جداول الإخراج { #output-tables }

يكتب كل تشغيل الجداول الثلاثة عشر نفسها، `GPO-<Table>.csv` (أو `.json` أو `.jsonl`)، حتى عندما يكون
أحدها فارغًا (ولا يمكن الاستغناء عند الطلب إلا عن جدول Affected):

| الجدول | صف واحد لكل |
|---|---|
| `GPOs` | GPO: الحالة، والإصدارات، والملحقات، وعامل تصفية WMI، والمالك، وأوقات آخر تغيير لكل سمة مهمة، والارتباطات، وأعداد من ينطبق عليهم، والمقارنات مع SYSVOL والمضيفين، والوسوم. |
| `Links` | إدخال `gPLink` على مجال أو OU أو موقع: ترتيب الارتباط، والتمكين، والفرض، وحظر التوريث، وما إذا كان العميل يطبّقه، ومتى تغيّرت ارتباطات الحاوية آخر مرة. |
| `Permissions` | إدخال في DACL الخاصة بـ GPO، ومالكه: Apply Group Policy، وRead، والحقوق التي تسمح بتحرير GPO، والمحرّرون غير الافتراضيين. |
| `WMIFilters` | عامل تصفية WMI: الاسم، والمؤلف، والاستعلامات، والأوقات، وكائنات GPO التي تستخدمه. |
| `Affected` | نصف GPO (الكمبيوتر أو المستخدم) والمستخدم أو الكمبيوتر الذي ينطبق عليه (أو الذي يستبعده إدخال رفض)، مع الارتباط، وسلسلة المجموعات التي تمنحه، وتقدير عامل تصفية WMI، وتأكيد المضيف. |
| `Changes` | سمة لـ GPO، أو لحاوية مرتبطة (`gPLink`، `gPOptions`)، أو لعامل تصفية WMI، من البيانات الوصفية للنسخ المتماثل: متى تغيّرت آخر مرة، وإصدارها، ووحدة التحكم بالمجال التي نشأ عليها التغيير. |
| `Settings` | سجل من `parse-file group-policy` لمجلد GPO في SYSVOL، أو في ذاكرة التخزين المؤقت لنهج المجموعة على كمبيوتر، أو في النهج المحلي، مع اسم GPO والوسوم. |
| `Files` | ملف من تلك المجلدات، مع حجمه، وأوقاته كما وُجدت، وSHA-256. |
| `AppliedOnHosts` | GPO يذكر كمبيوتر مجمّع أنه طُبّق أو رُفض، للكمبيوتر أو لمستخدم. |
| `Orphans` | معرّف GUID لـ GPO موجود في مصدر ومفقود من مصدر آخر. |
| `TransactionLogs` | ملف من مجموعة سجلات المعاملات المجاورة لقاعدة البيانات. |
| `TransactionLogHits` | معرّف GUID لـ GPO عُثر عليه في سجل معاملات. |
| `Problems` | مشكلة صودفت: حالة قاعدة البيانات، والسجلات المفقودة، والسجلات التالفة، والملفات غير المقروءة. |

## سير عمل التحقيق { #investigation-workflow }

1. اقرأ `GPO-Problems` أولًا. فقد تفتقد قاعدة البيانات التي في حالة إيقاف تشغيل غير نظيف (dirty shutdown)
   أحدث تغييراتها: راجع [قاعدة بيانات غير متسقة](#a-dirty-database).
2. في `GPOs`، رتّب حسب `Created` و`Changed` وأعمدة `*Changed` للعثور على كائنات GPO الجديدة والتي
   تغيّرت مؤخرًا. واقرأ `Tags`: فالوسوم `VersionMismatch` و`UnexpectedEditor` و`UnregisteredExtension`
   و`VersionZeroWithSettings` و`InTransactionLog` و`NoSysvolFolder` تستحق النظر.
3. في `Changes`، تتبّع السمات المهمة (`gPLink` لحاوية، و`versionNumber`،
   و`nTSecurityDescriptor`، و`gPCMachineExtensionNames`) مع وحدة التحكم بالمجال التي أجرت كل تغيير.
4. في `Permissions`، ابحث عن صفوف `UnexpectedEditor`: حسابات يمكنها تحرير GPO لكنها ليست من
   المحرّرين الافتراضيين.
5. في `Settings`، صفِّ حسب الوسوم `ImmediateTask` و`ScheduledTask` و`Script`
   و`LocalAdminChange` و`cpassword` و`UserRight` و`Autostart` و`DefenderPolicy`، وقارن
   `Changed` بالأوقات في `Changes`.
6. في `Orphans` و`TransactionLogHits`، ابحث عن كائنات GPO لا يعرفها إلا SYSVOL أو كمبيوتر ما أو
   سجلات المعاملات.
7. في `Affected`، اعرف على من ينطبق GPO، ثم أكّد ذلك باستخدام `HostEvidence`
   و`AppliedOnHosts`، وبسجلات أحداث نهج المجموعة على أجهزة الكمبيوتر (المحللة باستخدام
   [Hayabusa](https://github.com/Yamato-Security/hayabusa)).
8. أنشئ [جدولًا زمنيًا شاملًا](super-timeline.md) لوضع إنشاء كائنات GPO وتغييرات الارتباطات وتغييرات
   التفضيلات بين الأدلة الأخرى.

## حدود التفسير { #interpretation-limits }

- عضوية المجموعات وحالة الحسابات والارتباطات هي كما كانت وقت نسخ قاعدة البيانات، لا وقت تطبيق
  GPO.
- لا تعطي البيانات الوصفية للنسخ المتماثل إلا آخر تغيير لكل سمة، مع إصدارها (عدد مرات
  تغيّرها).
- لا تُسجَّل مواقع أجهزة الكمبيوتر في قسم المجال (domain partition): لذا تُسرد ارتباطات المواقع لكنها لا
  تُحَل، فلا تكون لـ GPO المرتبط بموقع صفوف في `Affected`.
- لا تُحَل معالجة الاسترجاع (loopback processing). ويُوسم إعداد الاسترجاع بـ `Loopback` في `Settings`.
- تُقدَّر عوامل تصفية WMI من كائن الكمبيوتر فقط للاستعلامات البسيطة على
  `Win32_OperatingSystem` و`Win32_ComputerSystem`؛ وتذكر النتيجة ذلك، ويحصل المستخدمون على `Unknown`.
  ويحتفظ تقدير `Fail` بصفه.
- تحاكي تصفية الأمان (security filtering) الحساب، ومجموعاته (المتداخلة، والمجموعة الأساسية)، وEveryone،
  وAuthenticated Users، ولوحدات التحكم بالمجال، ENTERPRISE DOMAIN CONTROLLERS ومجموعات BUILTIN
  الخاصة بالمجال. ولا تُحاكى معرّفات SID لجلسات تسجيل الدخول (INTERACTIVE وNETWORK وThis Organization).
- لا يعالج العملاء عادةً إلا ملحقات جانب العميل (client-side extensions) التي تسمّيها قوائم الملحقات في AD
  الخاصة بـ GPO؛ وقد لا يكون GPO قد عمل قط إذا كان SYSVOL الخاص به يحتوي على إعدادات لملحق غير مدرج.
  والفيصل هو أدلة المضيف وسجلات أحداث نهج المجموعة.
- تحتفظ وحدة التحكم بالمجال التي تكون كتالوجًا عموميًا (global catalog) أيضًا بنسخ للقراءة فقط من
  المجالات الأخرى في الغابة (forest)، لا تحتوي إلا على سمات مجموعة السمات الجزئية (partial attribute set).
  وتُسرد كائنات GPO والحاويات والارتباطات الخاصة بها مع تعيين `PartialReplica`، لكنها لا تُقارن بـ SYSVOL
  ولا بأجهزة الكمبيوتر، ولا يُحَل مستخدموها وأجهزة الكمبيوتر فيها. حلّل كل مجال بقاعدة بيانات إحدى وحدات
  التحكم بالمجال الخاصة به.
- لكل مجال Default Domain Policy وDefault Domain Controllers Policy الخاصان به، بمعرّفات GUID نفسها في كل
  مجال، لذا تُطابَق مجلدات GPO وإدخالات أجهزة الكمبيوتر حسب المجال ومعرّف GUID. ويُفهم
  `SYSVOL\domain\Policies` على أنه مجال وحدة التحكم بالمجال نفسها؛ أما `SYSVOL\<domain>\Policies`
  و`sysvol\<domain>\Policies` في ذاكرة التخزين المؤقت فيسمّيان المجال. ويأخذ إدخال الكمبيوتر مجاله من
  `DSPath` الخاص بـ GPO، أو من مسار SYSVOL الخاص به، أو من ارتباطه، وإلا فمن الاسم المميز (DN) للكمبيوتر
  نفسه. وتُسرد الإدخالات الخاصة بمجالات لا تحتفظ بها قاعدة البيانات كاملةً في `AppliedOnHosts` بالقيمة
  `Other domain (not analyzed)`؛ ولا تُحتسب ولا تُعدّ يتيمة (orphans).

## قاعدة بيانات غير متسقة { #a-dirty-database }

قد لا توجد أحدث تغييرات نهج المجموعة إلا في السجلات. يبحث Juntei أولًا في المجلدات التي يحددها سجل Windows الخاص بوحدة التحكم بالمجال (`NTDS\Parameters`)، ثم في المجلد الذي يحتوي على `ntds.dit` (عادةً `Windows\NTDS`). وعند عدم وجود إعدادات مطابقة في سجل Windows، يمكنه أيضًا استخدام `Windows\Logs`. ويعيد تطبيق السجلات في الذاكرة ويترك الأدلة دون تغيير. وإذا لم تكن إعادة التطبيق آمنة أو استخدمت `--no-log-replay`، يقرأ Juntei الصفحات الأصلية، ويظل يبحث في السجلات عن معرّفات GUID لكائنات GPO. ولا يثبت وجود المعرّف وحده أن المعاملة قد ثُبّتت (committed).

للحصول على نسخة متسقة، استرد نسخة من المجلد بأكمله على كمبيوتر يعمل بنظام Windows. ولا تشغّل هذا أبدًا على
الأدلة الأصلية:

```bat
:: a copy of the NTDS folder: ntds.dit, every edb*.log and edb.chk
esentutl /mh C:\Case\NTDS\ntds.dit
esentutl /r edb /l C:\Case\NTDS /s C:\Case\NTDS /d C:\Case\NTDS
esentutl /mh C:\Case\NTDS\ntds.dit
```

يجب أن يذكر تفريغ الترويسة الثاني `State: Clean Shutdown`. ثم شغّل `gpo-analysis` على النسخة
المستردة. وإذا لم تُجمع السجلات، فإن التغييرات التي لم تكن موجودة إلا فيها لا يمكن استعادتها بهذه
الطريقة.

## في auto-parse وsuper-timeline { #in-auto-parse-and-super-timeline }

يشغّل [`auto-parse`](auto-parse.md) الأمر `gpo-analysis` على كل كمبيوتر مجمّع يحتوي على
`ntds.dit`، مع ضبط `--hosts` على الأدلة كلها، بحيث يؤكد كل كمبيوتر مجمّع ما طُبّق عليه. وتوجد الجداول
في `LateralMovement` بأسماء `GPO-<Table>.csv` (وJSON في `LateralMovement/GPO/`)، مع
`GPO-logs.txt`. ويضع [`super-timeline`](super-timeline.md) تسميات لإنشاء كائنات GPO وعوامل تصفية WMI
وتغييرها، ولآخر تغيير لكل سمة. أما تعديلات التفضيلات ومعالجة نهج المجموعة على كل كمبيوتر فتأتي من ملفات
نهج المجموعة وحالة نهج المجموعة في سجل Windows التي يحللها `auto-parse` أيضًا لكل كمبيوتر.
