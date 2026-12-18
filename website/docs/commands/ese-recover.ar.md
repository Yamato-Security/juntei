# إعادة تشغيل سجلات ESE { #ese-log-replay }

إن SRUM ‏(`SRUDB.dat`)، وذاكرة WebCache الخاصة بـ Internet Explorer وEdge القديم (`WebCacheV01.dat`)، وفهرس
Windows Search ‏(`Windows.edb`)، وتسجيل وصول المستخدمين User Access Logging ‏(`Current.mdb` وملفات `.mdb`
الأخرى) كلها قواعد بيانات Extensible Storage Engine ‏(ESE). يكتب ESE كل تغيير في سجلات معاملاته أولًا، ثم في
ملف قاعدة البيانات لاحقًا. لذلك تكون قاعدة البيانات المنسوخة بينما كان Windows يفتحها عادةً *غير متسقة* (dirty):
إذ تذكر ترويستها Dirty Shutdown، ولا تزال أحدث تغييرات المعاملات المؤكَّدة (committed) في السجلات فقط.

يقرأ Juntei تلك السجلات ويعيد تشغيلها في الذاكرة، كما يفعل الاسترداد المرن (soft recovery) الخاص بـ Windows
نفسه (`esentutl /r`)، دون تغيير قاعدة البيانات أو السجلات.

## ملفات دفق السجلات { #files-of-a-log-stream }

توجد السجلات بجانب قاعدة البيانات وتشترك في اسم أساسي من ثلاثة أحرف:

| الملف | المحتوى |
|---|---|
| `<base>.log` | الجيل (generation) الحالي من السجل |
| `<base>XXXXX.log`, `<base>XXXXXXXX.log` | الأجيال المكتملة، مرقّمة بالنظام الست عشري |
| `<base>.chk` | نقطة التحقق (checkpoint): حيث تبدأ إعادة التشغيل |
| `<base>res00001.jrs`, `<base>tmp.log` | سجلات احتياطية، لا حاجة إليها لإعادة التشغيل |

| قاعدة البيانات | المجلد | الاسم الأساسي |
|---|---|---|
| `SRUDB.dat` | `C:\Windows\System32\sru\` | `SRU` |
| `WebCacheV01.dat` | `%LOCALAPPDATA%\Microsoft\Windows\WebCache\` | `V01` |
| `Windows.edb` | `C:\ProgramData\Microsoft\Search\Data\Applications\Windows\` | `MSS`, `edb` (`*.jtx`, `*.jcp`) |
| `ntds.dit` | `C:\Windows\NTDS\`, `C:\Windows\Logs\` | `edb` |
| `Current.mdb`, `{GUID}.mdb`, `SystemIdentity.mdb` | `C:\Windows\System32\LogFiles\Sum\` | `Svc` |

يستخدم `auto-parse --no-log-replay` الصفحات الأصلية للجداول والخط الزمني بصيغة JSONL. عند تحديد `-l` يبحث `ese-recover` في المجلد المحدد فقط. حتى مع `-C` لا يمكن استبدال قاعدة البيانات الأصلية أو سجلاتها.

قد تحفظ وحدة التحكم بالمجال سجلاتها ونقطة التحقق بعيدًا عن `ntds.dit`. تحدد خلية `SYSTEM` الخاصة بها مجلداتها في `Services\NTDS\Parameters` (`Database log files path` و`DSA Working Directory`). إذا احتوت البيانات المجمعة على هذه الخلية وكان `ntds.dit` في المسار الذي تحدده، يبحث Juntei في تلك المجلدات على أي وحدة تخزين من البيانات المجمعة نفسها، ولا يستخدم إلا مجلدًا يحتوي على تدفق سجلات قاعدة البيانات. يَعُدّ Juntei المجلد وحدة تخزين إذا كان اسمه حرف محرك أقراص (`C` أو `C:` أو `C%3A` أو `%5C%5C.%5CC%3A` في Velociraptor) أو كان مرقّمًا (`Volume2` أو `Volume-2`). وبدون الخلية يبحث Juntei في `Windows\Logs`.

اجمع المجلد بأكمله. يستخدم Juntei دفق السجلات الذي تحمل ملفاته توقيع السجل الخاص بقاعدة البيانات، أيًا كان
اسمه الأساسي، ويستبعد ملفات أي دفق آخر.

## في المحللات { #in-the-parsers }

تعيد `parse-ese srum` و`parse-ese ual` و`parse-ese webcache` و`parse-ese windows-search` تشغيل السجلات
افتراضيًا عندما تكون قاعدة البيانات غير متسقة وتكون سجلاتها ونقطة التحقق بجانبها. وتذكر الطرفية ما أُعيد تشغيله:

```text
SRUDB.dat: recovered the dirty database in memory with its transaction logs (SRU.chk and 12 log files): generations 0x7 to 0xC (2026-12-17 06:55:05.642 UTC to 2026-12-17 06:55:05.811 UTC), 3356 log records, 237 page changes redone (1415 already in the file), 61 transactions committed, 0 left open and rolled back.
```

يحتسب ملخص النتائج قواعد البيانات المستعادة بهذه الطريقة (`Recovered with transaction logs (in memory)`)
وتلك التي لا تزال غير متسقة. وتحت [`auto-parse`](auto-parse.md)، يسرد سجل كل مهمة في `manifest.json` قواعد
البيانات غير المتسقة في `EseLogReplay`: الملفات المستخدمة، والأجيال، وأعداد قيود السجل والمعاملات، أو سبب رفض
إعادة التشغيل. ومع `--vhdx` أو `--e01`، تُنسخ ملفات دفق السجلات الموجودة بجانب قاعدة بيانات منسوخة معها.

يقرأ `--no-log-replay` قاعدة البيانات غير المتسقة كما هي، كما كانت تفعل الإصدارات السابقة من Juntei. استخدمه
لترى ما يحويه الملف وحده، مثلًا لمقارنته بالنتيجة بعد إعادة التشغيل.

## عندما تُرفض إعادة التشغيل { #when-replay-is-refused }

يرفض Juntei بدلًا من أن يخمّن. وعندئذ يقرأ قاعدة البيانات كما هي، ويطبع السبب، ويُبلغ عنه بوصفه مشكلة، ويحتسب
قاعدة البيانات على أنها تُركت غير متسقة. ويرفض في الحالات التالية:

- إذا كان أحد أجيال السجل مفقودًا أو تالفًا أو آتيًا من دفق سجلات آخر (يجب أن يلي كل جيل الجيل الذي قبله، مع
  تطابق أوقات الإنشاء والمجاميع الاختبارية)؛
- إذا احتاجت قاعدة البيانات إلى جيل سجل أحدث من أحدث سجل عُثر عليه؛
- إذا كان أحد قيود السجل من نوع لا يعيد Juntei تشغيله: تقليص قاعدة البيانات، أو نقل الصفحات، أو المسح
  (scrubbing)، أو تنسيق سجلات Windows 7؛
- إذا لم تكن إحدى الصفحات كما تتوقع السجلات؛
- إذا كانت إعادة التشغيل ستحتفظ بأكثر من 1 GiB من الصفحات المعدّلة، أو تقرأ أكثر من 50 مليون قيد سجل، أو تقرأ
  أكثر من 4 GiB من السجلات.

تُقرأ قاعدة البيانات غير المتسقة التي ليس بجانبها دفق سجلات خاص بها كما هي، وتُحتسب على أنها تُركت غير
متسقة، كما كان الحال من قبل.

## `ese-recover` { #ese-recover }

يكتب `juntei ese-recover` نسخة مستعادة من قاعدة بيانات غير متسقة: أُعيد تشغيل سجلاتها ووُسمت ترويستها
بـ Clean Shutdown، لاستخدامها في الأدوات التي لا تقرأ إلا قواعد البيانات المتسقة. ولا تُقرأ قاعدة البيانات
والسجلات إلا قراءةً، ولا تكون النسخة أبدًا أحدها، حتى مع `-C`.

```text
Version: 1.3.1 (IIS Armageddon Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei ese-recover -f <FILE> -o <FILE> [OPTIONS]

Input:
  -f, --file <FILE>  The dirty ESE database (SRUDB.dat, WebCacheV01.dat, Windows.edb, Current.mdb, ntds.dit, ...)
  -l, --logs <DIR>   Override log discovery with this folder (.log/.chk or .jtx/.jcp)

Output:
  -o, --output <FILE>  The recovered copy to write (never one of the inputs, which are only read)
  -C, --clobber        Overwrite the output file

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei ese-recover -f SRUDB.dat -o SRUDB-recovered.dat
juntei ese-recover -f evidence/WebCacheV01.dat -l evidence/WebCache -o WebCacheV01-recovered.dat
```

تسرد الطرفية الملفات التي أُعيد تشغيلها، والأجيال وأوقاتها، والأعداد، وقيمة SHA-256 لقاعدة البيانات وللنسخة.
وتُنسخ قاعدة البيانات التي أُغلقت بشكل سليم مسبقًا دون تغيير. وعندما لا يُعثر على سجلات لقاعدة البيانات أو
تُرفض إعادة التشغيل، ينتهي `ese-recover` بحالة الخروج 1 ولا يكتب شيئًا.

## المقارنة مع `esentutl /r` { #comparison-with-esentutl-r }

| | Juntei | `esentutl /r` |
|---|---|---|
| ملفات الأدلة | تُقرأ فقط: تجري إعادة التشغيل في الذاكرة، أو تُكتب إلى ملف جديد بواسطة `ese-recover` | يغيّر قاعدة البيانات والسجلات في مكانها، لذا شغّله على نسخة |
| المنصة | Linux وmacOS وWindows | Windows فقط |
| إصدارات قاعدة البيانات | السجلات من Windows 8 وWindows Server 2012 فما بعد | ما يدعمه إصدار ESE الخاص به: قد يرفض Windows الأقدم قاعدة بيانات أحدث |
| السجلات المفقودة أو التالفة | تُرفض مع ذكر السبب؛ وتُقرأ قاعدة البيانات كما هي | يتوقف مع خطأ |
| المعاملات التي تُركت مفتوحة | يُتراجع عنها (rollback) | يُتراجع عنها (rollback) |
| سجلات Windows 7 | تُرفض | يعيد تشغيلها إصدار Windows يدعمها |

## التحقق { #validation }

إعادة التشغيل نقلٌ (port) لشيفرة الاسترداد في Extensible Storage Engine من Microsoft ‏(ترخيص MIT)، وهي موجودة
في [ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser). وكل جدول وفهرس وقيمة طويلة (long value)
تنتجها تطابق ما ينتجه الاسترداد الخاص بـ Windows نفسه في 19 سيناريو أُنشئت باستخدام ESE في Windows 11 (عمليات
الإدراج، وتقسيم الصفحات، والتحديثات، والحذف والدمج، والقيم الطويلة، والفهارس الثانوية، وتحديثات escrow،
والمعاملات التي تُركت مفتوحة، والصفحات بحجم 4 و8 و32 KB، وتنسيقات قواعد البيانات الأقدم)، وفي ملف `SRUDB.dat`
غير متسق من Windows 11 مأخوذ من نظام حقيقي. وتُرفض سجلات Windows 7 لعدم توفر عينات لاختبارها.
