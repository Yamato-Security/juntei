# مهام BITS { #bits-jobs }

## ما الذي تسجله قائمة الانتظار { #what-the-queue-records }

تنزّل خدمة النقل الذكي في الخلفية (Background Intelligent Transfer Service أو BITS) الملفاتِ وترفعها في الخلفية نيابةً عن
البرامج: إذ يستخدمها Windows Update وMicrosoft Edge وDefender وبرامج أخرى كثيرة، وكذلك `bitsadmin` و`Start-BitsTransfer`
في PowerShell. وكل عملية نقل هي **مهمة (job)** تضم **ملفًا** واحدًا أو أكثر. وتحتفظ BITS بقائمة انتظارها في قاعدة بيانات ESE
هي `qmgr.db`: صف لكل مهمة في الجدول `Jobs` وصف لكل ملف في الجدول `Files`، ويتكون كل صف من GUID وسجل ثنائي.

تحتفظ المهمة باسمها ووصفها ونوعها (تنزيل أو رفع أو رفع مع رد upload-reply) وحالتها وأولويتها ومعرّف SID لمالكها، والبرنامج
الذي أنشأها، وسطر أوامر إشعار اختياري تشغّله BITS بهوية المالك عند اكتمال المهمة أو فشلها، وإعدادات الوكيل (proxy)،
والأخطاء، وإعدادات إعادة المحاولة، وثلاثة أوقات: وقت إنشاء المهمة، ووقت آخر تعديل لها، ووقت انتهاء نقلها. ويحتفظ الملف
بعنوان URL والمسار المحلي واسم الملف المؤقت والأحجام ونطاقات البايتات ووقت الملف في مصدره.

يستخدم المهاجمون BITS لتنزيل الأدوات ولتشغيل برنامج مرة أخرى لاحقًا: إذ يعمل سطر أوامر الإشعار كلما اكتملت المهمة أو فشلت،
ويمكن أن تنتظر المهمة أيامًا (MITRE ATT&CK
[T1197](https://attack.mitre.org/techniques/T1197/)).

<span class="evidence-strength">أفضل استنتاج:</span> أدرج برنامجٌ يعمل بهوية المالك نقلَ الملف في قائمة الانتظار في وقت
الإنشاء، وكانت لدى BITS عند آخر حفظ الحالةُ والأحجام والخطأ المعروضة. وسيعمل سطر أوامر الإشعار الموجود في مهمة حالية عند
انتهاء المهمة. ولا تسجل قائمة الانتظار ما إذا كان برنامج الإشعار قد عمل.

## الموقع والجمع { #location-and-collection }

```text
C:\ProgramData\Microsoft\Network\Downloader\qmgr.db
C:\ProgramData\Microsoft\Network\Downloader\edb.log, edb00001.log, ..., edb.chk, edbres*.jrs
```

اجمع مجلد `Downloader` بأكمله. تُبقي BITS قاعدة البيانات مفتوحة، لذا تكون النسخة المأخوذة من كمبيوتر قيد التشغيل غير متسقة
(dirty) عادةً: فلا توجد أحدث تغييراتها إلا في سجلات المعاملات (`edb*.log`) وملف نقطة التحقق (`edb.chk`) الموجودة بجانبها.
ويعيد `parse-ese bits` تشغيلها في الذاكرة، كما يفعل كل أمر من أوامر `parse-ese`؛ راجع
[إعادة تشغيل سجلات ESE](../commands/ese-recover.md). ويعثر إدخال المجلد و`auto-parse` على كل ملف `qmgr.db`، وعند القراءة من
صورة قرص تُنسخ السجلات مع قاعدة البيانات.

احتفظت الإصدارات من Windows Vista إلى 8.1 (ومن Server 2008 إلى 2012 R2) بقائمة الانتظار في `qmgr0.dat` و`qmgr1.dat`، وهي
صيغة أخرى. ولا يقرؤها `parse-ese bits` بعد: إذ يسردها البحث في المجلد بوصفها ملفات لم تُقرأ ثم يتابع العمل.

## تحذيرات للمحلل { #analyst-cautions }

- **تخرج المهام المكتملة من قائمة الانتظار.** تُزال المهمة عندما يُكملها البرنامج الذي أنشأها أو يلغيها، لذا فالمهام الحالية
  هي التي لا تزال تنتظر، أو تفشل، أو المعلّقة، أو التي نُقلت ولم يُقَرّ باستلامها بعد. وقد تبقى الإصدارات الأقدم من المهام
  وسجلات المهام المحذوفة في ملف قاعدة البيانات: فيستخرجها Juntei ‏(carving) ويكتبها بوصفها سجلات `Carved`.
- **الحالة هي ما كانت عليه عند آخر حفظ.** تكتب BITS المهمة عندما تتغير حالتها، لا عند كل تغيير في إحدى خصائصها: فقد يغيب
  وصف جديد حتى حفظ لاحق. وفي الاختبارات، حُفظت المهمة التي مرت بخطأ عابر بالحالة `Queued`، لذا قد لا تظهر حالة الخطأ
  العابر أبدًا.
- **معظم المهام مشروعة.** يستخدم Windows Update وEdge وأدوات التحديث الأخرى BITS كل يوم. ابحث عن أسطر أوامر الإشعار، والمهام
  التي أنشأها `bitsadmin.exe` أو `powershell.exe`، وعناوين URL التي تشير إلى عناوين IP أو مضيفين غير مألوفين، والمسارات
  المحلية في مجلدات المستخدمين أو `Temp` أو `ProgramData`.
- **المالك معرّف SID.** يضع Juntei في `User` أسماء الحسابات المعروفة (SYSTEM وLOCAL SERVICE وNETWORK SERVICE). وابحث عن
  معرّفات SID الأخرى في SAM أو المفتاح `ProfileList` أو Active Directory. ويعمل سطر أوامر الإشعار بهوية المالك.
- **المُنشئ هو البرنامج الأول.** `CreatorProgram` هو البرنامج الذي أنشأ المهمة؛ ولا يُسجَّل البرنامج الذي غيّرها لاحقًا.
- **السجل المستخرج إصدار من المهمة، لا المهمة نفسها.** تُظهر المهمة المستخرجة حقول ذلك الإصدار وأوقاته، وتسرد معرّفات GUID
  لملفاتها في ذلك الوقت. ولا يربطها Juntei أبدًا بالملفات عبر GUID: طابق قيم `FileID` يدويًا، وقارنها بالمهمة الحالية التي
  لها `JobID` نفسه.
- **تحتوي المساحة الحرة على سجلات برامج أخرى.** سجلات الملفات المستخرجة التي لا تتبع أي مهمة، مثل تحديثات Edge القديمة،
  شائعة. وهي تدل على أن ملفًا قد نُقل، لا على وقت نقله.
- **الترويسات المخصصة مشفّرة.** تحمي BITS ترويسات HTTP المخصصة للمهمة باستخدام DPAPI؛ ولا يذكر `CustomHeaders` إلا ما إذا
  كانت للمهمة ترويسات كهذه.
- **وقت المصدر هو وقت الخادم.** `SourceFileTime` هو الوقت الذي قدّمه الخادم للملف المنزّل، أو وقت آخر كتابة للملف المحلي في
  حالة الرفع. وهو ليس نشاطًا على هذا الكمبيوتر.
- **الأوقات بتوقيت UTC.** جميع الأوقات من نوع FILETIME بتوقيت UTC.
- **اختُبر على Windows 11.** تخطيط السجل غير موثق. وقد استُنتج وجرى التحقق منه على Windows 11 ‏(البنية 26300). وإذا كان أحد
  الحقول مرتبًا بشكل مختلف في إصدار آخر، تتوقف قراءة ذلك السجل، مع الاحتفاظ بما قُرئ وذكر موضع التوقف في `Problems`.

## التحليل باستخدام Juntei { #parse-with-juntei }

```text
Usage: juntei parse-ese bits <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find qmgr.db files
  -f, --file <FILE>      Parse one qmgr.db
      --no-log-replay    Read a dirty qmgr.db as it is

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-ese bits -d evidence/ -o bits.csv
juntei parse-ese bits -f qmgr.db -t jsonl | jq 'select(.NotifyCommandLine != null)'
juntei parse-ese bits -f qmgr.db -t jsonl | jq 'select(.Record == "Current") | {JobName, State, RemoteName, LocalName}'
```

استخدم `-o` لحفظ الملف بتنسيق CSV الافتراضي. عند عدم تحديد ملف إخراج، يرسل `-t json` أو `-t jsonl`
السجلات إلى الإخراج القياسي. وفي الحالات الأخرى تعرض الطرفية ملخص المهام والملفات الحالية
والمستعادة، وعدد المهام الحالية حسب الحالة والمالك، وأول 20 أمر إشعار مختلفًا. استخدم `-C` لاستبدال
تقرير سابق. يحمي Juntei قواعد البيانات المدخلة وسجلات معاملاتها وقوائم الانتظار القديمة المكتشفة عند
البحث في المجلدات. إذا لم يتمكن من قراءة أي سجل، يبقى التقرير السابق كما هو.

يكتب Juntei سجلًا واحدًا لكل ملف من ملفات كل مهمة، مع تكرار حقول المهمة، وسجلًا واحدًا للمهمة التي لا ملفات لها. وتأتي المهام
الحالية أولًا بترتيب الجدول، مع ملفاتها بالترتيب الذي تسردها به المهمة؛ ثم المهام المستخرجة بترتيب ظهورها في ملف قاعدة
البيانات، ثم الملفات الحالية التي لا تسردها أي مهمة، ثم الملفات المستخرجة بترتيب ظهورها في ملف قاعدة البيانات.
ويُكتب كل سجل مستخرج مميز مرة واحدة، وتُستبعد نسخ السجلات الحالية. ولا يوقف التلف التشغيل: فالسجل الذي تتعذر قراءته حتى
نهايته يُحتفظ منه بما قُرئ، ويذكر `Problems` موضع توقف القراءة.

## حقول الإخراج { #output-fields }

| الحقل | التفسير |
|---|---|
| `CreationTime` | وقت إنشاء المهمة (بتوقيت UTC، بتنسيق RFC 3339). |
| `ModificationTime` | آخر مرة تغيّرت فيها المهمة (UTC). |
| `TransferCompletionTime` | الوقت الذي اكتمل فيه نقل جميع ملفات المهمة (UTC). فارغ حتى ذلك الحين. |
| `JobName` | اسم العرض للمهمة، كما عيّنه البرنامج. |
| `Description` | وصف المهمة. |
| `JobID` | معرّف GUID للمهمة، كما يعرضه `bitsadmin`. |
| `JobType` | `Download` أو `Upload` أو `UploadReply`. |
| `State` | `Queued` أو `Connecting` أو `Transferring` أو `Suspended` أو `Error` أو `TransientError` أو `Transferred` أو `Acknowledged` أو `Cancelled`. |
| `Priority` | `Foreground` أو `High` أو `Normal` أو `Low`. |
| `OwnerSID` | معرّف SID لمالك المهمة. |
| `User` | اسم المالك، إذا كان معرّف SID معروفًا. |
| `OwnerIntegrity` | مستوى التكامل (integrity level) الذي سجلته BITS للرمز المميز الخاص بالمالك: `Low` أو `Medium` أو `High` أو `System` وغيرها، أو معرّف RID بالنظام الست عشري. |
| `OwnerElevated` | ما إذا كان الرمز المميز الخاص بالمالك مرفوع الصلاحيات (elevated). |
| `CreatorProgram` | البرنامج الذي أنشأ المهمة. |
| `NotifyCommandLine` | الأمر الذي تشغّله BITS عند اكتمال المهمة أو فشلها. وكثيرًا ما تخزّن BITS البرنامج مرة أخرى في بداية المعاملات: وعندئذ تكون هذه القيمة المعاملات وحدها، وإلا فهي البرنامج متبوعًا بالمعاملات. |
| `NotifyProgram`، `NotifyParameters` | برنامج الإشعار ومعاملاته، كما هي مخزنة. |
| `NotifyFlags` | متى تُرسل المهمة إشعارًا: `JobTransferred` أو `JobError` أو `Disable` أو `JobModification` أو `FileTransferred` أو `FileRangesTransferred`، أو `None`. |
| `FileCount` | عدد الملفات التي تسردها المهمة. |
| `FileIndex` | موضع الملف في قائمة المهمة، بدءًا من 1. |
| `FileID` | معرّف GUID للملف. وفي الملف المستخرج، لا يتوفر إلا إذا كان صف قاعدة البيانات المحيط به لا يزال موجودًا. |
| `RemoteName` | عنوان URL أو مسار UNC للملف البعيد (وجهة الرفع). |
| `LocalName` | الملف المحلي. |
| `TempName` | الملف المؤقت الذي تنزّل BITS إليه (`BIT*.tmp`) قبل إعادة تسميته. |
| `BytesTotal` | حجم الملف. فارغ ما دامت BITS لا تعرفه. |
| `BytesTransferred` | عدد البايتات التي نُقلت. |
| `Ranges` | نطاقات البايتات المطلوب تنزيلها، بالصيغة `offset:length` (و`eof` حتى النهاية). فارغ لتنزيل الملف كاملًا. |
| `SourceFileTime` | وقت آخر كتابة للملف البعيد في حالة التنزيل، وللملف المحلي في حالة الرفع (UTC). |
| `VolumePath` | وحدة التخزين التي يقع عليها الملف المحلي، بصيغة مسار GUID لوحدة التخزين. |
| `ReplyFile` | ملف الرد في مهمة الرفع مع رد (upload-reply). |
| `HttpMethod` | `GET`، أو `BITS_POST` لعمليات الرفع. |
| `ProxyUsage` | `Preconfig` (إعدادات النظام)، أو `NoProxy`، أو `Override`، أو `AutoDetect`. |
| `ProxyList`، `ProxyBypassList` | الوكلاء والمضيفون الذين لا يمرون عبرهم، في حالة `Override`. |
| `CustomHeaders` | ما إذا كانت للمهمة ترويسات HTTP مخصصة (مخزنة مشفّرة ولا تُعرض). |
| `ACL-Flags` | أجزاء واصفات الأمان للملفات التي تنسخها BITS: `Owner` أو `Group` أو `Dacl` أو `Sacl`، أو `None`. |
| `ErrorCode` | آخر خطأ للمهمة، وهو قيمة HRESULT مثل `0x80072EE2` (انتهت المهلة). |
| `ErrorContext` | موضع حدوث الخطأ: `LocalFile` أو `RemoteFile` أو `GeneralTransport` أو `RemoteApplication` وغيرها. |
| `TransientErrorCount` | عدد الأخطاء العابرة التي مرت بها المهمة. |
| `RetryDelay` | عدد الثواني التي تنتظرها BITS قبل إعادة المحاولة بعد خطأ عابر. |
| `NoProgressTimeout` | عدد الثواني دون تقدم قبل أن يصبح الخطأ العابر خطأً. |
| `MaxDownloadTime` | عدد الثواني التي يجوز للمهمة قضاؤها في النقل. |
| `TransferPolicy` | تكاليف الشبكة التي يجوز للمهمة النقل عبرها، بوصفها علامات `BITS_COST_STATE` بالنظام الست عشري (`0x800000FF`: دائمًا). |
| `Record` | `Current` لصف في الجدول `Jobs` أو `Files`، و`Carved` لسجل عُثر عليه في بايتات الملف. |
| `Page` | صفحة قاعدة البيانات التي تحتوي على الصف أو السجل المستخرج. |
| `Offset` | موضع بداية السجل المستخرج في الملف. |
| `SourceFile` | قاعدة البيانات، نسبةً إلى مجلد الإدخال. |
| `Problems` | سجل تعذّرت قراءته حتى نهايته، أو صف يختلف GUID الخاص به عن GUID سجله، أو ملف لا تسرده أي مهمة، أو ملف مهمة بلا صف. لا تُخفِها. |

تحتفظ JSON وJSONL بالحقول نفسها: الأحجام والأعداد والثواني و`Page` و`Offset` أرقام، و`OwnerElevated` و`CustomHeaders` قيم
منطقية (Boolean)، و`Ranges` قائمة، والقيم الفارغة `null`.

## سلوك الجدول الزمني { #timeline-behavior }

يحفظ `auto-parse` السجلات بوصفها `NetworkActivity/BitsJobs.csv` (أو `.json`/`.jsonl`) ويضيفها إلى الجدول الزمني المدمج
`-j`. وينشئ `super-timeline` ما يصل إلى ثلاثة أحداث لكل سجل، في أوقات المهمة `CreationTime` ‏(`BITS job created`)
و`ModificationTime` ‏(`BITS job last modified`) و`TransferCompletionTime` ‏(`BITS job transfer completed`)، مع عنوان URL
بوصفه المسار والمالك بوصفه المستخدم. ويبقى `SourceFileTime` في التفاصيل. ويحتفظ السجل المستخرج بإزاحته في معرّف الحدث، لذا
لا تُدمج أحداثه أبدًا مع أحداث المهمة الحالية.

## استراتيجية التحقيق { #investigation-strategy }

1. اقرأ أسطر أوامر الإشعار في الملخص، الحالية والمستخرجة، وحدّد البرامج التي تشغّلها.
2. صفِّ المهام التي أنشأها `bitsadmin.exe` أو `powershell.exe` أو برامج أخرى ليست أدوات تحديث، وعناوين URL التي تشير إلى
   عناوين IP أو مضيفين غير معتادين.
3. تحقق من المكان الذي ذهبت إليه الملفات (`LocalName`، `TempName`) في `$MFT` ودفتر يومية USN وسجل اكتشافات Defender،
   واحسب تجزئة ما لا يزال موجودًا منها.
4. قارن السجلات المستخرجة بالمهام الحالية: فقد تجد فيها مهمة محذوفة أو عنوان URL أو سطر أوامر سابقًا.
5. اربط الأوقات بسجل الأحداث `Microsoft-Windows-Bits-Client/Operational` (الأحداث 3 و59 و60: إنشاء المهمة، وبدء النقل،
   وتوقفه) وبأحداث إنشاء العمليات الخاصة بـ `bitsadmin.exe`.

## الإصدارات المختبرة { #tested-versions }

تستخدم الاختبارات قائمة انتظار حقيقية من Windows 11 ‏(البنية 26300) تضم 16 مهمة أُنشئت لهذا الغرض: مهام SYSTEM وNETWORK
SERVICE، وعمليات رفع ومهام رفع مع رد، وسطر أوامر إشعار، وعدة ملفات عبر وكيل، ومهام منقولة وفاشلة ومعلّقة، وأسماء غير ASCII،
مع إصدارات سابقة من المهام وتنزيلات Edge قديمة في المساحة الحرة. وتطابقت 568 قيمة مع ما أبلغ عنه `Get-BitsTransfer`
و`bitsadmin` للمهام نفسها، وأعطت قراءة مستقلة السجلات نفسها. وتُقرأ قائمة انتظار اصطناعية غير متسقة أُنشئت بمحرك ESE الخاص
بـ Windows نفسه كما تقرؤها استعادة Windows. وتقرأ أداة BitsParser من Mandiant القيم نفسها حيثما يصل التخطيط الذي تعرفه. ولم
تُختبر قوائم انتظار Windows 10. راجع [التحقق من المحللات](../resources/validation.md#bits-jobs).

## مزيد من التفاصيل { #further-details }

- [CryptnetUrlCache](cryptnet-url-cache.md): ما نزّلته CryptoAPI و`certutil`
- [Persistence Hunter](../commands/persistence-hunter.md): يستخرج أسطر أوامر إشعار BITS ‏(carving)
- [Microsoft: Background Intelligent Transfer Service](https://learn.microsoft.com/en-us/windows/win32/bits/background-intelligent-transfer-service-portal)
- [Microsoft: BG_JOB_STATE](https://learn.microsoft.com/en-us/windows/win32/api/bits/ne-bits-bg_job_state)
- [Microsoft: IBackgroundCopyJob2::SetNotifyCmdLine](https://learn.microsoft.com/en-us/windows/win32/api/bits1_5/nf-bits1_5-ibackgroundcopyjob2-setnotifycmdline)
- [Microsoft: bitsadmin](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/bitsadmin)
- [MITRE ATT&CK: BITS Jobs (T1197)](https://attack.mitre.org/techniques/T1197/)
- [BitsParser](https://github.com/fireeye/BitsParser)
