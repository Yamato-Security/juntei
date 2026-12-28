# دليل الآثار الرقمية { #artifact-guide }

[**295 أثرًا رقميًا ضمن 72 فئة**](../overview/supported-evidence.md#individual-artifacts)

يحتفظ Windows بآثار متداخلة في نظام الملفات، وسجل Windows، وقواعد بيانات التوافق، وسجل واجهة
المستخدم، ومحاسبة الموارد، ومنتجات الأمان. يحلل Juntei هذه المصادر، لكن يبقى على المحقق أن يفسّر ما
يعنيه كل مصدر.

## اختر الأثر الرقمي حسب السؤال { #choose-an-artifact-by-question }

| سؤال التحقيق | ابدأ من هنا | أكّد باستخدام |
|---|---|---|
| ما النهج الذي ربما وزّع برنامجًا نصيًا لبدء التشغيل على هذا الحاسوب؟ | [حالة نهج المجموعة في السجل](group-policy.md#registry) | [ملفات نهج المجموعة](group-policy.md#files), [Prefetch](prefetch.md) |
| ما أسطر أوامر PowerShell التي حُفظت؟ | [سجل PowerShell](powershell-history.md) | سجلات أحداث PowerShell، بيانات مراقبة العمليات، Prefetch |
| ما الذي شغّلته جلسة PowerShell، وما الذي عرضته؟ | [نصوص جلسات PowerShell](powershell-transcripts.md) | [سجل PowerShell](powershell-history.md)، سجلات أحداث PowerShell، بيانات مراقبة العمليات |
| ما الذي كُتب في Git Bash، أو في توزيعة WSL، أو في موجّهات Python وNode.js؟ | [سجل أوامر صدفات Unix وREPL](shell-history.md) | [سجل PowerShell](powershell-history.md)، أحداث إنشاء العمليات، [Prefetch](prefetch.md)، `$MFT` ودفتر يومية USN |
| هل شُغّل هذا الملف التنفيذي؟ | [Prefetch](prefetch.md) | [ShimCache](shimcache.md)، [SRUM](srum.md)، سجلات الأحداث |
| متى شغّل المستخدم برنامجًا آخر مرة على Windows 11، وهل تعطّل؟ | [سجلات مساعد توافق البرامج](pca.md) | [Amcache](amcache.md)، [Prefetch](prefetch.md)، [BAM](bam.md) |
| ما برامج .NET Framework التي عملت بكل حساب، وما المكتبات التي حمّلتها؟ | [سجلات استخدام .NET CLR](clr-usage-logs.md) | [Prefetch](prefetch.md)، [Amcache](amcache.md)، أحداث إنشاء العمليات، `$MFT` ودفتر يومية USN |
| هل كان هذا الملف موجودًا في أي وقت؟ | [Amcache](amcache.md)، [$MFT](mft.md) | [دفتر يومية USN](usn-journal.md)، [$I30](i30.md)، [فهرس Windows Search](windows-search.md)، ShimCache |
| ما الملفات ورسائل البريد الإلكتروني والصفحات التي كانت على هذا الكمبيوتر، وماذا جاء في مستند ما؟ | [فهرس Windows Search](windows-search.md) | [$MFT](mft.md)، [دفتر يومية USN](usn-journal.md)، [Outlook](outlook.md)، [متصفحات الويب](browser.md) |
| كيف كانت تبدو الصور ومقاطع الفيديو والمستندات التي تصفحها المستخدم، حتى بعد حذفها؟ | [ذاكرة التخزين المؤقت للصور المصغّرة](thumbcache.md) | [فهرس Windows Search](windows-search.md)، [سلة المحذوفات](recycle-bin.md)، [$MFT](mft.md)، [دفتر يومية USN](usn-journal.md) |
| متى أُنشئ ملف أو أُعيدت تسميته أو حُذف؟ | [دفتر يومية USN](usn-journal.md) | [$MFT](mft.md)، [$I30](i30.md)، حجر Defender |
| ما الذي حذفه المستخدم إلى سلة المحذوفات، ومتى؟ | [سلة المحذوفات](recycle-bin.md) | [دفتر يومية USN](usn-journal.md)، [$MFT](mft.md)، [LNK](lnk.md)، [Jump Lists](jump-lists.md) |
| ما الاسم أو الطابع الزمني الذي كان موجودًا قبل تغيير البيانات الوصفية؟ | [$LogFile](logfile.md) | [$MFT](mft.md)، [دفتر يومية USN](usn-journal.md)، [$I30](i30.md) |
| من يملك الملف، ومن يحق له تغييره؟ | [$Secure:$SDS](secure-sds.md) مع [$MFT](mft.md) | [SAM](sam.md)، سجلات أحداث Security |
| على أي وحدة تخزين كان هدف اختصار أو ملف Prefetch؟ | [$Boot](boot.md) | [LNK](lnk.md)، [Prefetch](prefetch.md)، [أجهزة USB](usb.md) |
| ماذا فتح المستخدم؟ | [Jump Lists](jump-lists.md)، [LNK](lnk.md)، [RecentDocs](recentdocs.md) | [المخطط الزمني لـ Windows](activities-cache.md)، SRUM، Prefetch |
| ما الذي كُتب في Notepad ولم يُحفظ قط، وما الملفات التي كانت مفتوحة فيه؟ | [علامات تبويب Notepad](notepad-tabs.md) | [Jump Lists](jump-lists.md)، [LNK](lnk.md)، [RecentDocs](recentdocs.md)، و`$MFT` ودفتر يومية USN |
| ما البرامج والملفات التي فتحها المستخدم، وكم من الوقت استُخدمت البرامج؟ | [المخطط الزمني لـ Windows](activities-cache.md) | [Prefetch](prefetch.md)، [UserAssist](userassist.md)، [Jump Lists](jump-lists.md)، [LNK](lnk.md) |
| ما البرامج التي استخدمت الكاميرا أو الميكروفون أو الموقع، ومتى؟ | [Capability Access Manager](capability-access.md) | [Prefetch](prefetch.md)، [Amcache](amcache.md)، [BAM](bam.md)، أحداث إنشاء العمليات |
| ماذا سجّلت البيانات التشخيصية في Windows عن التطبيقات والأجهزة والصفحات المستخدمة؟ | [البيانات التشخيصية](event-transcript.md) | [متصفحات الويب](browser.md)، [المخطط الزمني لـ Windows](activities-cache.md)، [SRUM](srum.md)، سجلات الأحداث |
| هل نقل برنامج ما كمية كبيرة من البيانات؟ | [SRUM](srum.md) | الجدار الناري، أو الوكيل (proxy)، أو DNS، أو الحزم، أو بيانات EDR |
| ما مواقع الويب التي زارها المستخدم، وماذا نزّل؟ | [متصفحات الويب](browser.md)، [Internet Explorer وEdge القديم](webcache.md) | سجلات الوكيل (proxy) وDNS، و`$MFT` ودفتر يومية USN، وDefender، وSRUM |
| ما الاتصالات التي سمح بها جدار الحماية أو حظرها، ومن أي عناوين وإلى أي منافذ؟ | [سجلات جدار حماية Windows](firewall.md) | أحداث Security ‏5156 و5157، و[SRUM](srum.md)، و[الشبكات](networks.md)، وسجلات الوكيل (proxy) وDNS وأجهزة الكمبيوتر البعيدة |
| ماذا نزّل `certutil` أو Windows عبر عنوان URL، وهل لا يزال الملف في ذاكرة التخزين المؤقت؟ | [CryptnetUrlCache](cryptnet-url-cache.md) | [Prefetch](prefetch.md)، وأحداث إنشاء العمليات، وسجلات الوكيل (proxy) وDNS، و`$MFT` ودفتر يومية USN |
| ما الذي أدرجه برنامج في قائمة انتظار BITS للتنزيل أو الرفع، وما الذي يعمل عند انتهاء المهمة؟ | [مهام BITS](bits.md) | سجل أحداث BITS-Client، وأحداث إنشاء العمليات، و[Prefetch](prefetch.md)، و`$MFT` ودفتر يومية USN، وسجلات الوكيل (proxy) |
| مع من تبادل المستخدم رسائل البريد الإلكتروني، وماذا أُرفق بها؟ | [Outlook](outlook.md) | سجلات خادم البريد وبوابة البريد، و`$MFT` ودفتر يومية USN، وDefender، وLNK وJump Lists |
| ما التطبيقات التي عرضت إشعارات، وماذا قالت الرسائل والتنبيهات والتذكيرات؟ | [إشعارات Windows](notifications.md) | بيانات التطبيقات نفسها، و[SRUM](srum.md)، و[Outlook](outlook.md)، و[متصفحات الويب](browser.md) |
| ما طلبات الويب التي وصلت إلى IIS وأيّها رفضها HTTP.sys؟ | [سجلات IIS W3C وHTTPERR](../commands/execution.md#parse-file-iis) | سجلات تطبيقات الويب وأحداث إنشاء العمليات |
| ما الطلبات التي وصلت إلى خادم Apache أو Nginx أو Tomcat، وهل بدا أيٌّ منها هجومًا؟ | [سجلات الوصول إلى الويب](web-access-logs.md) | سجلات تطبيقات الويب، والملفات في جذر الويب (`$MFT` ودفتر يومية USN)، وأحداث إنشاء العمليات |
| ما العملاء والحسابات التي استخدمت هذا الخادم، وفي أي أيام؟ | [تسجيل وصول المستخدمين (UAL)](ual.md) | سجلات أحداث Security، وسجلات SMB وRDP، وسجلات الجدار الناري |
| من اتصل عبر AnyDesk أو TeamViewer أو Splashtop أو RustDesk أو Atera أو ScreenConnect، ومن أين، وما الذي نقله أو شغّله؟ | [سجلات أدوات الوصول عن بُعد](remote-access-logs.md) | أحداث إنشاء الخدمات وتسجيل الدخول، و[Prefetch](prefetch.md)، و[Amcache](amcache.md)، وسجلات الجدار الناري والوكيل (proxy) |
| ماذا رأى المستخدم على أجهزة الكمبيوتر التي وصل إليها عبر سطح المكتب البعيد؟ | [ذاكرة التخزين المؤقت لصور RDP النقطية](rdp-cache.md) | [الوصول عن بُعد (جهة المستخدم)](remote-access.md)، و[Jump Lists](jump-lists.md)، وأحداث تسجيل الدخول على أجهزة الكمبيوتر البعيدة، و[UAL](ual.md) |
| ما حسابات المجال التي أُنشئت أو حُذفت أو أُضيفت إلى مجموعات ذات امتيازات، وأيها يُسمح له بالتفويض (delegation)؟ | [حسابات Active Directory](ntds.md) | سجلات أحداث Security على وحدات التحكم بالمجال (4720، 4726، 4728، 4732، 4756)، [نهج المجموعة في Active Directory](group-policy-ad.md) |
| هل دفع GPO مهامّ مجدولة أو برامج نصية أو مسؤولين إلى أجهزة كمبيوتر كثيرة، وإلى أيها؟ | [نهج المجموعة في Active Directory](group-policy-ad.md) | سجلات أحداث نهج المجموعة على أجهزة الكمبيوتر، [ذاكرة التخزين المؤقت لجدولة المهام](taskcache.md)، [الخدمات](services.md)، [SAM](sam.md) |
| هل جرى تكوين آلية استمرارية؟ | [الخدمات](services.md)، [TaskCache](taskcache.md)، [سجل Windows](registry.md) | سجلات الأحداث، Prefetch، `$MFT` |
| ما المهام المجدولة المسجّلة، وماذا تشغّل، وبأي حساب، ومتى تبدأ؟ ومتى عملت مهمة `.job` آخر مرة؟ | [ملفات المهام المجدولة](scheduled-tasks.md) | [TaskCache](taskcache.md)، سجلات أحداث Task Scheduler وSecurity، [Prefetch](prefetch.md) |
| ما الحدث الذي سيؤدي إلى تشغيل أمر أو نص برمجي محفوظ، وماذا سيشغّل؟ | [مستودع WMI](wmi-repository.md) | WMI-Activity, Sysmon 19–21, Security 4688 |
| ما الذي اكتشفه Defender، وماذا فعل حياله؟ | [سجل اكتشافات Defender](defender-history.md) | [حجر Defender](defender-quarantine.md)، سجلات الأحداث |
| ما البرامج التي فحصها Defender، وما أسطر الأوامر والملفات التي أبلغ عنها؟ | [سجلات حماية Defender](defender-logs.md) | [سجل اكتشافات Defender](defender-history.md)، [Prefetch](prefetch.md)، سجلات الأحداث |
| ما الذي أزاله Defender؟ | [حجر Defender](defender-quarantine.md) | سجلات الأحداث، `$MFT`، دفتر يومية USN |
| هل أُضيفت حسابات محلية أو غُيّرت؟ | [SAM](sam.md) | سجلات أحداث Security وسجل معاملات سجل Windows |
| ما بيانات الاعتماد التي حفظها المستخدم، ولأي خوادم ومواقع، وما شبكات Wi-Fi التي عرفها الكمبيوتر؟ | [بيانات الاعتماد والمفاتيح في DPAPI](dpapi.md) | أحداث تسجيل الدخول (4624، و4648 مع بيانات اعتماد صريحة)، و[الوصول عن بُعد (جهة المستخدم)](remote-access.md)، و[الشبكات](networks.md)، و[أسرار LSA](lsa-secrets.md) |
| من حصل على شهادة من المرجع المصدق، ولأي هوية؟ وهل يمكن تسجيل الدخول بها باسم شخص آخر؟ | [قاعدة بيانات المرجع المصدق في AD CS](certlog.md) | سجلات أحداث Security على وحدات التحكم بالمجال (الحدث 4768 مع حقول الشهادة)، وأحداث تدقيق المرجع المصدق، و[UAL](ual.md) |

## اقرأ التحذيرات قبل الحقول { #read-warnings-before-fields }

تتبع كل صفحة من صفحات الآثار الرقمية التسلسل نفسه:

1. **ما هو الأثر** والأسئلة التي يمكنه الإجابة عنها.
2. **أين تجده** وكيف يؤثر الجمع فيه.
3. **ما الذي يثبته—وما الذي لا يثبته.**
4. **كيف تحلله** باستخدام Juntei.
5. **كيف تقرأ كل حقل من حقول الإخراج.**
6. **كيف تربطه** بأدلة مستقلة.
7. **مزيد من التفاصيل** للبحث على المستوى المنخفض.

!!! danger "لا تعتبر السجلات غير المعتادة دليلًا على نشاط خبيث"
    يحلل Juntei الأدلة كي يفسرها المحلل. تظل فحوص Persistence Hunter متاحة، لكن إدخال بدء التشغيل المُعدّ قد يكون أيضًا جزءًا من إدارة مشروعة. اربط الملاحظات بالسياق وبأدلة مستقلة قبل الحكم بأنها خبيثة.
