# التحقق من المحللات { #parser-validation }

تُختبر حزم المحللات التي يصونها Juntei مقابل أدلة عامة وتطبيقات
مستقلة. وتساعد هذه المقارنات على اكتشاف التراجعات واختلافات التفسير؛ لكنها
لا تجعل أي محلل معصومًا من الخطأ. احتفظ بالأدلة المصدرية، وراجع حقول المشكلات أو
التلف في كل سجل، وتحقق من النتائج ذات العواقب باستخدام أثر رقمي أو تطبيق آخر.

تحفظ البيانات أدناه معلومات التحقق التي كانت موجودة سابقًا في ملف README الرئيسي
لـ Juntei. واتبع مستودعات المحللات المرتبطة للاطلاع على بيانات الاختبار الحالية وتفاصيل التنفيذ.

## Amcache { #amcache }

يستخدم Juntei المحلل [ys-amcache-parser](https://github.com/Yamato-Security/ys-amcache-parser)، وهو
تفرّع مرخص بموجب Apache-2.0 من
[amcache-forensic](https://github.com/SecurityRonin/amcache-forensic) الخاص بـ Security Ronin. ويعرّف
[توثيق الإخراج](https://github.com/Yamato-Security/ys-amcache-parser/blob/main/docs/output.md) الخاص به
كل حقل من حقول الملفات التنفيذية والأجهزة والنتائج والملخص.

## CryptnetUrlCache { #cryptneturlcache }

يقرأ `parse-file cryptnet-url-cache` الملفات بنفسه، متّبعًا البنى التي توثقها Microsoft في `wincrypt.h`.
ولا توجد مجموعة بيانات عامة تحتوي على هذه الملفات، لذا تستخدم الاختبارات ذاكرات تخزين مؤقت اصطناعية. ويقرأ
[CryptnetURLCacheParser](https://github.com/AbdulRhmanAlfaifi/CryptnetURLCacheParser) الخاص بـ AbdulRhman Alfaifi
القيم نفسها لعنوان URL ووقت آخر مزامنة ووقت Last-Modified وحجم المحتوى وETag وتجزئة MD5 لملف Content من كل
إدخال يستطيع قراءته. كما جرى التحقق من البنية مقابل ذاكرات تخزين مؤقت حقيقية غير عامة.

## جدول الملفات الرئيسي { #master-file-table }

حزمة mft في [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) تفرّع مُصان من حزمة
[mft](https://github.com/omerbenamram/mft) الخاصة بـ Omer Ben-Amram. وعبر ثمانية ملفات `$MFT`، هي عينة
الحزمة، وقضية الاختراق من NIST، وستة ملفات من DFIR Artifact Museum، تطابقت 1,048,733 صفًا وعمودًا في CSV
بالترتيب مع محلل مرجعي. وشملت المقارنات الإخراج الافتراضي، و`--all-times`،
و`--short-names`، و`--cutoff`؛ وكان عرض الطوابع الزمنية هو الاختلاف المقصود.

## سجل معاملات NTFS ‏($LogFile) { #ntfs-transaction-log-logfile }

تُصان حزمة logfile في [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) انطلاقًا من
[Sootmark ntfslog](https://github.com/Sootmark/ntfslog). ويشمل التحقق منها ستة سجلات كاملة من DFIR
Artifact Museum، وبيانات اختبار عامة للإصدارين 1.1 و2.0، والبيانات الوصفية للإعادة/التراجع بعد فك ترميزها، وعمليات
كتابة دفتر اليومية مقارنةً ببيانات NTFS محللة بشكل مستقل. راجع مستودع المحلل للاطلاع على التغطية
التفصيلية والاختلافات المعروفة.

يضيف Juntei اختبارات لسطر الأوامر تقارن كل حقل CSV بـ JSON وJSONL على وحدة تخزين الاختبار العامة
go-ntfs ‏(2,129 سجلًا)، وتتحقق من بيانات الإعادة/التراجع المنفصلة وأطوال الحمولات الخام، وتختبر السجلات التالفة،
وترفض الكتابة فوق الأدلة، وتمنع مسارات MFT الحالية من تتبع أرقام سجلات أُعيد استخدامها.
وتميّز حالات اختبار الانحدار سجلات MFT المتأثرة عن السمة المفتوحة التي تكتب من خلالها،
وتفحص البيانات الوصفية المسطحة لإدخالات المجلدات/سمات البيانات، وتمنع إقران MFT عبر وحدات تخزين مختلفة.
وتغطي اختبارات `auto-parse` متعددة وحدات التخزين ملفات CSV منفصلة وملف JSONL واحدًا يحمل معلومات المصدر.

فُحص الأمر أيضًا على ستة سجلات Windows جُمعت بشكل خاص: تطابقت كل سجلات CSV المُصدَّرة البالغة 708,465
سجلًا مع JSONL حقلًا بحقل، واحتفظت صادرات `auto-parse` لكل مضيف بأعداد السجلات
نفسها. ولا تُوزَّع الأدلة المصدرية مع المستودع. وتتحقق هذه الفحوصات من اتساق
الإخراج، لا من أن كل معاملة مسجلة تمثل إجراءً مكتملًا من المستخدم.

## نصوص جلسات PowerShell { #powershell-transcripts }

يقرأ `parse-file powershell-transcript` الملفات بنفسه. وتعطي نصوص جلسات Windows PowerShell 5.1 من plaso بالإنجليزية والألمانية قيم الترويسة والأوامر والإخراج التي تتوقعها اختبارات plaso. أما نصوص الجلسات التي كتبها PowerShell 7.6.6 (جلسة تفاعلية مع ترويسات الاستدعاء، وتشغيل باستخدام `-Command`، وترويسة مختصرة مع جلسة مُلحقة، وجلسة أُنهيت قسرًا، وتدوين بالنهج) فتُقرأ جلسةً جلسة.

## سجلات أوامر صدفات Unix وREPL { #unix-shell-and-repl-histories }

يقرأ `parse-file shell-history` الملفات بنفسه، متّبعًا شيفرة كل برنامج يكتبها ويقرؤها: bash 5.3 وzsh وfish وksh93 وCPython 3.14 وlibedit وNode.js 22 و24. وتعطي عينات bash وzsh وfish من plaso الإدخالات والأوقات التي تتوقعها اختبارات plaso. وكتب bash وzsh وfish وksh93 وPython وlibedit وNode.js سجلات أوامر للاختبارات، وقرأ كل برنامج ملفه فأعطى الأوامر والأوقات نفسها التي يعطيها Juntei: `history -r` ‏(bash، مع `HISTTIMEFORMAT`)، و`fc -R` ‏(zsh)، و`history` ‏(fish)، و`hist -l` ‏(ksh93)، و`read_history_file` (REPL الجديد في Python)، و`read_history()` ‏(libedit)، و`setupHistory()` ‏(Node.js 24). وتعطي قراءة مستقلة بلغة Python لكل ملف اختبار الصفوف نفسها، في CSV وJSON على السواء.

## Prefetch { #prefetch }

يُعد [ys-prefetch-parser](https://github.com/Yamato-Security/ys-prefetch-parser) تفرّعًا مُصانًا من
[frnsc-prefetch](https://github.com/ForensicRS/frnsc-prefetch) الخاص بـ ForensicRS. وقد قورن إخراجه بعد فك الترميز
مع [libscca](https://github.com/libyal/libscca)، وهو تطبيق libyal المستقل لـ
Prefetch.

## سجلات مساعد توافق البرامج { #program-compatibility-assistant-logs }

يقرأ `parse-file pca` الملفات بنفسه. وعلى ملفات Windows 11 22H2 من DFIRArtifactMuseum، تتطابق الصفوف الـ 231
كلها في [PCAParser](https://github.com/AndrewRathbun/PCAParser) الخاص بـ Andrew Rathbun حقلًا بحقل، وتعطي
ملفات اختبار plaso القيم التي تتوقعها محللات PCA في plaso.

## دفتر يومية USN { #usn-journal }

حزمة usn في [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) تفرّع
مُصان من [Sootmark usn](https://github.com/Sootmark/usn). وعلى ستة دفاتر يومية حقيقية، تطابقت مسارات
الأب المراعية للزمن في Juntei مع محلل مستقل في كل مكان حلّ فيه ذلك المحلل مسارًا. كما
حلّ Juntei 4,321 سجلًا تركتها المقارنة دون حل. ولم تُنتج أداة الاستخراج الخاصة به أي سجلات
زائفة عند اختبارها على 880 MB من بيانات `$MFT`.

## فهارس المجلدات ($I30) { #directory-indexes-i30 }

تقرأ الوحدة `i30` في حزمة mft الخاصة بـ [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) سجلات INDX
ومساحتها الراكدة (slack). وعلى دفقين `$I30` من وحدة تخزين أُنشئت باستخدام ntfs-3g (‏`test_files/i30/` في
Juntei) وعلى ثلاث عينات `$I30` عامة كتبها Windows، تطابقت إدخالاتها المستخدمة والموجودة في
المساحة الراكدة مع إدخالات [dfir_ntfs](https://github.com/msuhanov/dfir_ntfs) من Maxim Suhanov، بالأسماء
والأوقات نفسها. وحيث يُبلغ dfir_ntfs عن مرجع أب يتجاوز 32 بت (بايتات كُتبت فوق
الأب)، يترك Juntei الأب فارغًا.

## قطاع الإقلاع ($Boot) { #boot-sector-boot }

حزمة boot في [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) من تطوير Yamato
Security نفسها. وعلى ملفات `$Boot` العامة الخمسة من DFIR Artifact Museum ‏(Windows 10 و11 و
Server 2012 R2)، تطابق كل حقل مع محلل مرجعي. وعلى وحدات تخزين أُنشئت باستخدام `mkntfs` بقطاعات 512
و1,024 و4,096 بايت ومجموعات (clusters) من 4 KiB إلى 64 KiB، تطابقت الأحجام، ومجموعات `$MFT` و`$MFTMirr`
والأرقام التسلسلية مع `fsstat` من The Sleuth Kit. ويحمل ملف `$Boot` الخاص بـ Windows 11 في المتحف
الرقم التسلسلي لوحدة التخزين نفسه الذي يسجله ملف LNK من المضيف نفسه، وللملفات الخمسة
شيفرة الإقلاع نفسها.

## واصفات الأمان ($Secure:$SDS) { #security-descriptors-securesds }

حزمة secure في [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) من تطوير Yamato
Security نفسها. وعبر دفقات `$SDS` الخمسة في المتحف (7,808 واصفات، و60,781 إدخال ACE)، تطابقت
معرّفات الأمان، والتجزئات، والإزاحات، والمالكون، والمجموعات، وأعلام التحكم، وأعداد إدخالات ACE مع محلل
مرجعي، وتطابق نوع كل ACE وأعلامه وقناعه وSID وأنواع كائناته مع `dissect.ntfs`. وكل
تجزئة مسجلة هي تجزئة واصفها، وكل نسخة مرآة تطابق إدخالها، ولكل واصف
تمثيل SDDL، بما في ذلك شروط إدخالات ACE من نوع callback البالغ عددها 3,384.

## SRUM { #srum }

يعتمد [ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) على حزمتي
[ese](https://github.com/Sootmark/ese) و[srum](https://github.com/Sootmark/srum) من Sootmark. وعبر
11 قاعدة بيانات حقيقية، تطابق كل عمود في الإدخالات المُخرجة البالغة 45,255 إدخالًا مع فك ترميز مستقل
للقيم التي يكشفها `dissect.esedb`.

## تسجيل وصول المستخدمين { #user-access-logging }

يقرأ `parse-ese ual` قواعد بيانات UAL بقارئ ESE نفسه. وعبر 16 قاعدة بيانات حقيقية (308 صفوف،
منها 145 صفًا للعملاء)، تطابقت كل قيمة مع فك ترميز مستقل للقيم التي يكشفها `dissect.esedb`.
وفي كل صف للعملاء، امتدت الأيام التي لها أعداد من يوم `InsertDate` بتوقيت UTC إلى يوم `LastAccess`
بتوقيت UTC، وبلغ مجموع أعدادها `TotalAccesses`.

## متصفحات الويب { #web-browsers }

يُعد [ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) تفرّعًا مُصانًا من حزم
browser وsqlite وplist الخاصة بـ Sootmark، وقد اختير بعد مقارنته بمكتبة Rust أخرى، وبـ Plaso
وVelociraptor ‏(SQLiteHunter) وHindsight على قواعد البيانات نفسها. وقورن `parse-sqlite browser`
بمكتبة `sqlite3` وهي تقرأ نسخة من كل قاعدة بيانات مع ملف `-wal` الخاص بها، عبر 38 قاعدة بيانات
عامة: ملفات اختبار Plaso ‏(Chrome من 8 إلى 68، وFirefox من 2 إلى 118)، وملفات تعريف أنشأها Chromium 150
وFirefox 140، وقواعد بيانات اختبار سجل النماذج في ys-browser-parser. وتطابقت جميع الزيارات الـ 293،
والتنزيلات الـ 21، وملفات تعريف الارتباط الـ 692، وإدخالات النماذج الـ 41. ولم تُستعد إدخالات محذوفة
إلا حيث حُذفت إدخالات فعلًا: ما حُذف من سجل Firefox 140 (صفحتان وزيارتان) بأوقاته وعناوين URL
وعناوين الصفحات، وإدخالات النماذج المحذوفة في قواعد بيانات الاختبار.

## المخطط الزمني لـ Windows { #windows-timeline }

يقرأ `parse-sqlite activities-cache` الملف `ActivitiesCache.db` باستخدام قارئ SQLite في
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser)، مطبّقًا ملف `-wal`. وقد قورن
على قواعد البيانات العامة الثلاث في DFIR Artifact Museum ‏(اثنتان من Windows 10 وواحدة من Windows 11،
جداولها كلها في ملف `-wal`) وعلى قواعد بيانات اصطناعية:

- بمكتبة `sqlite3` في Python وهي تقرأ نسخة من كل قاعدة بيانات مع ملف `-wal` الخاص بها، مع فك ترميز
  الحقول على نحو مستقل: تطابقت جميع القيم الـ 2,637 للأنشطة الـ 84، وجميع القيم الـ 285 للسجلات
  الاصطناعية؛
- بقارئ SQLite وWAL الخاص بـ `dissect.database`: تطابقت جميع القيم المقارَنة الـ 1,255؛
- بمحلل `windows_timeline` في Plaso: لأحداثه الـ 33 الخاصة بالتطبيقات قيد الاستخدام أوقات البدء
  والتطبيقات والمدد نفسها، ولأحداثه الـ 44 الأخرى أوقات البدء وأسماء العرض والأوصاف نفسها (قُرئت من نسخ
  خالية من أنشطة الإعدادات، التي توقف حمولاتها بترميز base64 استعلام Plaso).

وقُرئت أيضًا كل حالة مثبَّتة (committed) لملفات `-wal` في قواعد بيانات المتحف (57 و146 عملية تثبيت)
باستخدام `sqlite3`: لم يُحذف فيها أي نشاط، ولا يستعيد Juntei أي صف. أما إصدارات الصفوف الأقدم التي
تحتفظ بها السجلات فهي حالات سابقة لأنشطة لا تزال في الجدول. وفي قاعدة البيانات الاصطناعية، يكون النشاط
المحذوف والعملية المرفوعة هما الصفّين اللذين يستعيدهما Juntei.

## Internet Explorer وEdge القديم (WebCache) { #internet-explorer-and-legacy-edge-webcache }

يقرأ `parse-ese webcache` الملف `WebCacheV01.dat` باستخدام
[ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser). وقورن بقارئ ESE في
`dissect.database` على قاعدتي بيانات WebCache العامتين في Plaso: إحداهما من Internet Explorer 11،
والأخرى قاعدة غير متسقة من Windows 10 تضم سجل التصفح والتنزيلات وملفات تعريف الارتباط الخاصة بـ Edge
القديم. وتطابقت جميع الصفوف البالغة 4,156، قيمةً بقيمة: 44 حاوية، و182 إدخالًا من سجل التصفح، و6
تنزيلات، و170 ملف تعريف ارتباط، و3,754 إدخالًا آخر. وفكّت المقارنة ترميز سجلات التنزيل بنفسها. واستُبعدت
من الجانبين السجلات التي تعلّمها قواعد البيانات على أنها محذوفة.

## فهرس Windows Search { #windows-search-index }

يقرأ `parse-ese windows-search` الملف `Windows.edb` باستخدام قارئ ESE في
[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser). وقورن بأداة `esedbexport` من libyal
وأداة SIDR من Stroz Friedberg على ثلاثة فهارس عامة، تُركت كلها غير متسقة: فهرس Windows 7 من Plaso
‏(`SystemIndex_0A`) وفهرسا Windows 10 وWindows 11 من DFIR Artifact Museum ‏(`SystemIndex_PropertyStore`،
مراجعتا تنسيق ESE رقم 110 و200). وتطابق كل مسار ومالك ونوع واسم كمبيوتر وحجم ووقت: 6,691 قيمة من مخزن
خصائص Windows 11 مقابل `esedbexport`، و6,332 قيمة من مخزن Windows 10 مقابل SIDR، وسلاسل Windows 7
النصية بترميزاتها الثلاثة مقابل `esedbexport`. ويوجد جزء من فهرس Windows 10 في صفحات ورقية فقط لا تصل
إليها صفحات الفروع فيه؛ وتقرأها الأداتان، وكذلك يفعل Juntei. ويختلف عمود واحد من أعمدة المجمّع عن قصد:
فـ ESE يعلّم `Priority` بالقيمة NULL بمجرد الزحف إلى العنصر، بينما تطبعه الأداتان من البايتات المتبقية
في السجل.

يقرأ `parse-sqlite windows-search` فهرس SQLite في Windows 11 22H2 والإصدارات الأحدث باستخدام قارئ SQLite
في [ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser). وعلى زوج 22H2 من DFIR
Artifact Museum قورن بوحدة `sqlite3` في Python، التي تحتاج إلى تسجيل قاعدة الترتيب اللغوي (collation)
الخاصة بالمجمّع لفتح `Windows-gather.db`، وبفك ترميز مستقل لكل قيمة وفقًا لنوع المتغير (variant type)
الذي يذكره صف البيانات الوصفية الخاص بها. وتطابقت العناصر الـ 572 كلها، مع قيم الخصائص الـ 20,646 كلها
وصفوف المجمّع الـ 572: أي 13,536 قيمة في CSV و25,954 قيمة في JSON. واتفقت إضافة `search` في
dissect.target من Fox-IT، التي تقرأ `Windows.db` وحده، على 3,736 من المسارات والأحجام والأنواع والملخصات
والأوقات (ضمن حدود 2 ميكروثانية يفقدها تحويلها بالفاصلة العائمة). ويتخطى قارئ SQLite الخاص بها القيم
الـ 227 المخزنة في الخلايا الداخلية لشجرة B، التي يقرؤها SQLite وJuntei. وقُرئ زوج اصطناعي لا توجد أحدث
صفوفه إلا في سجلات الكتابة المسبقة الخاصة به كما يقرؤه SQLite، دون تغيير أي ملف.

## Outlook { #outlook }

يقرأ `parse-file outlook` ملفات PST وOST و`.msg` و`.oft` باستخدام
[ys-outlook-parser](https://github.com/Yamato-Security/ys-outlook-parser)، الذي يُعد قارئ PST وOST فيه
تفرّعًا من [outlook-pst-rs](https://github.com/microsoft/outlook-pst-rs) الخاص بـ Microsoft، أما قارئ
`.msg` فيه فمكتوب انطلاقًا من مواصفات Microsoft المفتوحة.

- **PST وOST**: قورن 66 ملفًا عامًا من ملفات PST وOST (Apache Tika، وartemis، وأمثلة Aspose.Email، وDFIR Artifact
  Museum، وEnron، وأمثلة GroupDocs، وjava-libpst، وبيانات الاختبار الخاصة بـ libyal، وoutlook-pst-rs،
  وpst-extractor) بـ libpff، خاصيةً بخاصية: كل خاصية لكل مخزن ومجلد ورسالة ومستلم ومرفق، وبيانات كل
  مرفق. وتطابقت 324,175 معلومة، ولم تختلف أي منها من دون تفسير. أما البقية فهي ما لا يقرؤه إلا
  ys-outlook-parser ‏(15,846 معلومة من رسائل ومستلمين ومرفقات يخفق فيها libpff، ومن مخزن لا يستطيع
  فتحه؛ و8,223 من العناصر المخفية)، وخلايا المستلمين التي يعطيها libpff فارغة أو صفرًا مع أن صفوفها
  تقول إنها غائبة (49,077)، ومعرّفات إدخال المجلدات وأنواعها المحسوبة كما يحسبها MAPI ‏(2,004)،
  والكائنات والرسائل المضمّنة التي يعطيها libpff على شكل بياناتها الخام (480). ولا يقرأ أيٌّ من القارئين
  ملفين من هذه الملفات إطلاقًا.
- **`.msg` و`.oft`**: قورن 214 ملفًا عامًا، تضم 2,404 من الرسائل والمستلمين والمرفقات و41,002 خاصية،
  بـ extract-msg: فتطابقت 110,114 معلومة، ولكل واحدة من المعلومات الـ 791 المختلفة تفسير: 601 منها
  أخطاء extract-msg في الأوقات، و35 مصدرها ملفات ANSI يفك ترميزها بصفحة ترميز خاطئة، والبقية ما
  يُسقطه أو يضيفه.
- **المدخلات التالفة**: قُرئ أكثر من 260,000 ملف `.msg` معدَّل عشوائيًا (mutated) و160,000 ملف PST معدَّل
  عشوائيًا، وملفات مصممة خصيصًا، من دون انهيار أو تعليق أو استهلاك غير محدود للذاكرة.

## اختصارات LNK { #lnk-shortcuts }

يُعد [ys-lnk-parser](https://github.com/Yamato-Security/ys-lnk-parser) تفرّعًا مُصانًا من حزمة
[shell](https://github.com/Sootmark/shell) الخاصة بـ Sootmark. وقد قورن عبر 1,118 اختصارًا
عامًا. ومن بين أعمدة CSV الثلاثين المشتركة مع المحلل المرجعي، اختلفت 16 قيمة فردية:
13 مسار هدف تتضمن عناصر تالفة، أو مبتورة، أو عناصر نائبة، أو MTP، أو لوحة التحكم؛ وقائمتان
لكتل البيانات الإضافية تتضمنان كتلًا غير معروفة أو مبتورة؛ ومرجع MFT واحد قرأه
المحلل المرجعي من بايتات مختلفة. ويُبلغ Juntei عن البنى التالفة بدلًا من تطبيعها
بصمت.

## Jump Lists { #jump-lists }

يستخدم [ys-jump-lists-parser](https://github.com/Yamato-Security/ys-jump-lists-parser) أعمال Sootmark
حول الملفات المركبة وJump Lists، مع فك ترميز الروابط المضمّنة بواسطة `ys-lnk-parser`. وعبر 77 ملف
Jump Lists عامًا، تطابقت كل خلايا المقارنة المشتركة البالغة 13,057 خلية، بما في ذلك الطوابع الزمنية حتى 100 نانوثانية، مع
المحلل المرجعي. أما الملفات الستة التي رفضها المرجع (قوائم مخصصة فارغة، أو تذييل مفقود، أو ملف
ليس من Jump Lists) فقد فك Juntei ترميزها أو أبلغ عنها صراحةً.

## سلة المحذوفات { #recycle-bin }

يُعد `parse-file recycle-bin` محللًا خاصًا بـ Juntei. وعلى العينات العامة لأداة
[rifiuti2](https://github.com/abelcheung/rifiuti2)، كان لكل سجل تقرؤه rifiuti2 الفهرس نفسه، ووقت الحذف
نفسه (حتى الثانية، كما تعرضه rifiuti2)، وحالة الإزالة من السلة نفسها، والحجم والمسار نفسيهما: 92 سجلًا،
منها 67 في أحد عشر ملف INFO2 من Windows 95 إلى Server 2003، و25 في ثلاثة مجلدات لملفات `$I` من
Windows Vista وWindows 10. وتطابقت مسارات ANSI في INFO2 بصفحات الترميز التي تستخدمها اختبارات rifiuti2
نفسها. ويقرأ Juntei أيضًا ما ترفضه rifiuti2: مجلدًا يمزج إصداري `$I` كليهما، وترويسة `$I` بلا مسار،
وسجلات مبتورة، مع الإبلاغ عن تلف كل منها. وتعطي ملفات `$I` وINFO2 في بيانات اختبار Plaso الأوقات
والأحجام والمسارات والفهارس ومحركات الأقراص التي تتوقعها اختبارات Plaso. وعلى صورة القرص العامة
M57-Jean من Digital Corpora ‏(Windows XP)، المقروءة باستخدام `auto-parse --e01`، يطابق سجل INFO2 ما
تعرضه rifiuti2، ويحمل الملف الموجود بجانبه في السلة، `Dc1.jpg`، الاسم الذي يمنحه له Juntei.

## ذاكرة التخزين المؤقت لصور RDP النقطية { #rdp-bitmap-cache }

يُعد `parse-file rdp-cache` محللًا خاصًا بـ Juntei. فعلى kofu، أحد المضيفين الستة في مجموعة CODE BLUE 2026
CTF، يطابق كلُّ مربع من المربعات البالغ عددها 1,911 في ملفات `Cache????.bin` الثلاثة الخاصة به، بكسلًا ببكسل،
الصورةَ التي تنتجها [bmc-tools](https://github.com/ANSSI-FR/bmc-tools). وكذلك المربعات البالغ عددها 1,980
في الملف العام `Cache0000.bin` من تحدي "Phantom Connection" في ApoorvCTF 2025، ومنها 105 مربعات بحجم
64 × 48 بكسل. وتقرأ bmc-tools كل مربع على أنه بعرض 64 بكسل، فتظهر المربعات الأضيق عند الحافة اليمنى للشاشة
مائلة؛ أما Juntei فيقرأ كل مربع بعرضه الخاص.

لم يُعثر على أي ذاكرة تخزين مؤقت `.bmc` عامة تحتوي على مربعات: فالعينات المذكورة أعلاه، شأنها شأن عملاء
Windows 10 والإصدارات الأحدث الأخرى، لا تحتوي إلا على `bcache24.bmc` فارغ. ولذلك اختُبرت قراءة `.bmc` بملفات
بُنيت وفق التنسيق: مربعات غير مضغوطة بأعماق الألوان الأربعة كلها، ومربعات صغيرة يليها ذيل مربع سابق، وخانات
تالفة، و3,000 مربع عشوائي بعمق 16 بت مضغوطة بترميز RLE تستخدم كل أوامر (orders) ‏MS-RDPBCGR 3.1.9، دون أن
يمتد أي أمر إلى ما بعد نهاية الصف الأول من المربع. ويفك Juntei وbmc-tools ترميز المربعات الثلاثة آلاف كلها إلى
البكسلات نفسها. أما حين يبدأ أمرٌ في الصف الأول ويمتد إلى ما بعده، فيختلفان: إذ يتبع Juntei المواصفة ومفكك
الترميز في FreeRDP، اللذين يُبقيان قواعد الصف الأول طوال الأمر كله، بينما تغيّر bmc-tools القواعد في منتصفه.

## ShimCache { #shimcache }

يُعد [ys-shimcache-parser](https://github.com/Yamato-Security/ys-shimcache-parser) تفرّعًا مُصانًا
من [shimcache-forensic](https://github.com/SecurityRonin/shimcache-forensic) الخاص بـ Security Ronin، مع دعم لخلايا سجل Windows
وسجلات المعاملات. وعلى 20 خلية `SYSTEM` عامة (24 مجموعة تحكم و7,290 إدخالًا) إضافةً إلى 17
قيمة AppCompatCache مستقلة، تطابق كل إدخال في المسار، والوقت، وعلم التنفيذ، والأعلام، و
الموضع مع ما أخرجه المحلل المرجعي.

## حجر Microsoft Defender { #microsoft-defender-quarantine }

يُعد [ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser)
تفرّعًا مُصانًا من حزمة
[defender](https://github.com/Sootmark/defender) الخاصة بـ Sootmark. ويفك قارئ الحجر المستقل في
`dissect.target` ترميز مجلد حجر كتبته أدوات اختبار المحلل بتنسيق Defender
بشكل متسق.

## سجلات حماية Microsoft Defender { #microsoft-defender-protection-logs }

يقرأ `parse-file defender-logs` السجلات باستخدام `read_mplog` من المحلل نفسه. وعلى سجلات الحماية العامة
الثلاثة في DFIRArtifactMuseum، يقرأ المحلل كل صف يقرؤه
[mplog_parser](https://github.com/Intrinsec/mplog_parser) من Intrinsec، إضافةً إلى الإدخالات التي
يفوّتها. وتعدّ اختبارات Juntei إدخالات كل نوع في نص السجلات نفسه، وتتحقق من أن كل قيمة يقرؤها المحلل
موجودة في عمود أو في `Details`.

## سجلات أدوات الوصول عن بُعد { #remote-access-tool-logs }

يقرأ `parse-file remote-access` السجلات النصية للأدوات بنفسه. وقد أعطى AnyDesk 9.8.3 على Windows 11
وAnyDesk 8.1.0 على Ubuntu، من بيانات مختبر DLEAPP، كل صف اتصال وصف نقل وحدث تتبع يتوقعه DLEAPP، في
الأسطر والأوقات نفسها؛ ولا يختلف سوى سطري أوامر، بالمسافة اللاحقة التي يزيلها Juntei. وأعطت قائمتا
الاتصالات في TeamViewer 15.50.5، من ملفات اختبار plaso، قيم plaso، وأعطى سجله إدخالات plaso البالغة
1,013 إدخالًا؛ وبعد التحويل بإزاحة أسطر `Start:` فيه، تطابق جلسة السجل بداية الاتصال الوارد ونهايته.
وتتحقق الاختبارات أيضًا من قائمة اتصالات AnyDesk مقابل سجلات تتبعه للطلبات نفسها. ولم يُعثر على ملفات
حقيقية من Atera أو ScreenConnect مرخّصة للاستخدام: لذا تستخدم اختباراتهما ملفات كُتبت من الأسطر التي
نشرتها Synacktiv وJPCERT/CC وTrend Micro ‏(Atera) ومن تنسيق إعدادات .NET ‏(ScreenConnect).

## ملفات المهام المجدولة { #scheduled-task-files }

يقرأ `parse-file scheduled-tasks` ملفات XML بنفسه، متّبعًا مخطط Task Scheduler من Microsoft. وتجد قراءة مستقلة
كُتبت باستخدام ElementTree في Python لغرض المقارنة قيم تفاصيل التسجيل والإعدادات والمشغّلات (مع أساس كل حد من حدودها)
والكيان الأمني والإجراءات نفسها في ملفات المهام الـ 204 جميعها من جهازَي Windows 10 وWindows Server 2022 في
DFIR Artifact Museum، أي 5,976 حقلًا في المجموع، ويحمل إخراج CSV القيم نفسها التي يحملها JSONL. وتغطي ملفات
الاختبار الاصطناعية كل أنواع المشغّلات والإجراءات، وكل إعداد، وUTF-16 بترتيبَي البايتات، وUTF-8، والحشو، والعناصر
غير المعروفة، والملفات التالفة؛ ويرفض ElementTree الملفات التالفة، لذا تتحقق الاختبارات مما يحتفظ به Juntei منها.

## الآثار الرقمية المستمدة من سجل Windows { #registry-derived-artifacts }

يُقارن [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser) مع
[yarp](https://github.com/msuhanov/yarp) فيما يخص المفاتيح المخصصة، والقيم، وإعادة تشغيل معاملات الخلايا غير المتسقة،
واستعادة الخلايا الحرة، والمساحة الراكدة للخلايا، والبيانات الموجودة خارج حاويات الخلية (hive bins)، والسجلات التي أزالتها إعادة التشغيل أو استبدلتها.
وتشمل المقارنات الخاصة بكل أثر رقمي:

- الخدمات، والقيم، وإجراءات الفشل من خلايا `SYSTEM` لـ Windows 7 وWindows 11 غير المتسقة؛
- RecentDocs بعد فك ترميزها باستخدام yarp وlibfwsi عبر تسع خلايا `NTUSER.DAT` عامة؛
- المهام المجدولة بعد فك ترميزها بشكل مستقل باستخدام yarp عبر سبع خلايا `SOFTWARE` عامة تغطي
  Windows 7–11، وServer 2012 R2، وServer 2022؛ و
- بنى حسابات SAM مقارنةً بـ `dissect.target` عبر سبع خلايا `SAM` عامة.

راجع [شكر وتقدير](../acknowledgements.md) للاطلاع على القائمة الكاملة للأدوات المرجعية، وأبحاث
التنسيقات، والمواصفات، ومصادر الأدلة العامة.
