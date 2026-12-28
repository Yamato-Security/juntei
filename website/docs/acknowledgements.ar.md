# شكر وتقدير { #acknowledgements }

يوجد Juntei لأن مجتمعات DFIR والمصادر المفتوحة نشرت محللات، وأبحاثًا حول التنسيقات، ومخرجات مرجعية،
ومواصفات، وأدلة اختبار. وقد أسهمت المشاريع أدناه في التنفيذ أو التحقق أو تسمية الحقول أو تحديد
المخرجات المتوقعة للمحلل. ولا يعني إدراج مشروع ما أن شيفرته مضمّنة في Juntei؛ راجع كل مشروع لمعرفة ترخيصه.

## أسس المحللات التي تصونها Yamato Security { #parser-foundations-maintained-by-yamato-security }

| مجال Juntei | المحلل المُصان | المشروع الأصلي/الأساس |
|---|---|---|
| Amcache | [ys-amcache-parser](https://github.com/Yamato-Security/ys-amcache-parser) | [Security Ronin amcache-forensic](https://github.com/SecurityRonin/amcache-forensic) |
| `$MFT` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (حزمة `mft`) | [Omer Ben-Amram mft](https://github.com/omerbenamram/mft) |
| Prefetch | [ys-prefetch-parser](https://github.com/Yamato-Security/ys-prefetch-parser) | [ForensicRS frnsc-prefetch](https://github.com/ForensicRS/frnsc-prefetch) |
| دفتر يومية USN | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (حزمة `usn`) | [Sootmark usn](https://github.com/Sootmark/usn) |
| NTFS `$LogFile` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (حزمة `logfile`) | [Sootmark ntfslog](https://github.com/Sootmark/ntfslog) |
| فهارس المجلدات (`$I30`) | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (حزمة `mft`، الوحدة `i30`) | أبحاث المساحة الراكدة (slack) في الفهارس المذكورة أدناه |
| NTFS `$Boot`، `$Secure:$SDS` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (الحزمتان `boot` و`secure`) | مواصفة MS-DTYP من Microsoft وأبحاث NTFS المذكورة أدناه |
| SRUM، UAL / ESE | [ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) | [Sootmark srum](https://github.com/Sootmark/srum) و[ese](https://github.com/Sootmark/ese) |
| متصفحات الويب / SQLite | [ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) | [Sootmark browser](https://github.com/Sootmark/browser) و[sqlite](https://github.com/Sootmark/sqlite) و[plist](https://github.com/Sootmark/plist) |
| LNK | [ys-lnk-parser](https://github.com/Yamato-Security/ys-lnk-parser) | [Sootmark shell](https://github.com/Sootmark/shell) |
| Jump Lists | [ys-jump-lists-parser](https://github.com/Yamato-Security/ys-jump-lists-parser) | أعمال Sootmark shell حول الملفات المركبة وJump Lists |
| ShimCache | [ys-shimcache-parser](https://github.com/Yamato-Security/ys-shimcache-parser) | [Security Ronin shimcache-forensic](https://github.com/SecurityRonin/shimcache-forensic) |
| Defender | [ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser) | [Sootmark defender](https://github.com/Sootmark/defender) |
| Outlook | [ys-outlook-parser](https://github.com/Yamato-Security/ys-outlook-parser) | [Microsoft outlook-pst-rs](https://github.com/microsoft/outlook-pst-rs) |
| صور أقراص VHDX ‏(`mount`, `auto-parse --vhdx`) | [ys-vhdx-parser](https://github.com/Yamato-Security/ys-vhdx-parser) (Security Ronin `vhdx-core`) و[ntfs-core](https://github.com/SecurityRonin/ntfs-forensic)، ويُقدَّم ذلك عبر [fuser](https://github.com/cberner/fuser) | مواصفة MS-VHDX من Microsoft |
| E01 / Ex01 (`mount`, `auto-parse --e01`) | [ys-e01-parser](https://github.com/Yamato-Security/ys-e01-parser) | [ewf-image](https://github.com/ebrig/ewf-image) (Apache-2.0); [libewf](https://github.com/libyal/libewf) (EWF1/EWF2) |
| سجل Windows | [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser) | أبحاث تنسيق سجل Windows واستعادته المذكورة أدناه |

## الأدوات المرجعية والتحقق المستقل { #reference-tools-and-independent-validation }

- [مستودع WMI](artifacts/wmi-repository.md) — استند تطوير المحلل غير المتصل واختباراته إلى أوصاف التنسيق والنتائج المرجعية المستقلة. [Joachim Metz, dtformats](https://github.com/libyal/dtformats/blob/main/documentation/WMI%20repository%20file%20format.asciidoc) · [Mandiant FLARE, python-cim](https://github.com/mandiant/flare-wmi/tree/master/python-cim) · [Sootmark WMI](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)
- قدّم مشروع [**PyrsistenceSniper**](https://github.com/hexastrike/PyrsistenceSniper) من Hexastrike
  فهرس فحوصات الاستمرارية، وقائمة السماح الافتراضية، ولقطة LOLBAS، والسلوك المرجعي للأمر
  `persistence-hunter` المكتوب أصلًا بلغة Rust. ويُحتفظ بترخيص MIT الخاص به وإشعار حقوق النشر في
  `THIRD_PARTY_NOTICES/PyrsistenceSniper-LICENSE.txt`. وقد ألهم مشروع
  [PersistenceSniper](https://github.com/last-byte/PersistenceSniper) الأصلي مشروعَ Python؛
  راجع [شكر وتقدير Persistence Hunter](persistence-hunter/acknowledgements.md) للاطلاع على سلسلة النسب الكاملة.

- [**Boreal**](https://github.com/vthib/boreal)، من Vincent Thiberville، هو محرك Rust المتوافق مع YARA والمُضمَّن في الأمر `yara-scan` (ترخيص MIT أو Apache-2.0؛ وإشعاره في `THIRD_PARTY_NOTICES/crates.txt`).
- [**YARA Forge**](https://github.com/YARAHQ/yara-forge)، الذي يصونه Florian Roth ضمن YARAHQ، ينسّق حزم القواعد Core وExtended وFull التي يُنزّلها `yara-scan` عند الطلب. وتبقى القواعد من عمل مؤلفيها وفق تراخيصهم الخاصة؛ ويحفظ Juntei المصدر المُنزَّل مع كل مجموعة نتائج.
- [**Sigma**](https://github.com/SigmaHQ/sigma)، الذي أنشأه Florian Roth وThomas Patzke ويصونه مجتمع SigmaHQ، هو صيغة القواعد التي يستخدمها `parse-file iis --sigma` و`auto-parse --sigma`. وتضم [قواعد IIS](https://github.com/Yamato-Security/iis-sigma-rules) المضمّنة، المشتركة مع Kumade، قواعد خوادم الويب من SigmaHQ وأعمالًا مقتبسة من BLuef0x27 وOffSeq وLars Ostmann وAxon Consulting Services. وتنسب [مصادر قواعد IIS](https://github.com/Yamato-Security/juntei/blob/main/THIRD_PARTY_NOTICES/iis/README.md) كل قاعدة إلى مصدرها. ويقيّم هذه القواعد، بما فيها قواعد الارتباط، [الـ fork](https://github.com/Yamato-Security/sigma-rust) الذي تصونه Yamato Security من [**sigma-rust**](https://github.com/jopohl/sigma-rust) لـ Johannes Pohl.
- تقرأ مكتبة [**evtx**](https://github.com/omerbenamram/evtx) لـ Omer Ben-Amram سجلات الأحداث التي تستند إليها أوقات التغيير في `persistence-hunter`، والسجلات الموجودة في الكتل التي يستعيدها `carve-evtx`.

- أسهمت **مواصفة regf** وأداة **yarp** من Maxim Suhanov في بنى سجل Windows، وإعادة تطبيق سجلات
  المعاملات، واستعادة السجلات المحذوفة؛ وكانت أداته **dfir_ntfs** المرجع لسجلات INDX واستخراج
  البيانات من المساحة الراكدة (slack) في الفهارس.
- تُعد أداة **INDXRipper** من Harel Segev مرجعًا إضافيًا لاستخراج أسماء الملفات من المساحة الراكدة في الفهارس.
- أسهمت **dfir_ntfs**، وأداة **LogFileParser** من Joakim Schicht، وأداة **ntfs-linker** من Stroz Friedberg
  في التحقق من `$LogFile` وتفسيره؛ وقدّمت مكتبة **go-ntfs** من Velocidex أدلة اختبار NTFS عامة.
- توفر مشاريع Joachim Metz / libyal ‏**libregf** و**libfsntfs** و**libscca** و**libfwsi** و**libesedb**
  و**libpff** أبحاثًا تفصيلية حول التنسيقات ومراجع تحليل مستقلة.
- قدّمت **dissect.esedb** و**dissect.ntfs** و**dissect.target** من Fox-IT تفسيرات مستقلة لـ SRUM وUAL
  و`$Secure:$SDS` وSAM وDefender استُخدمت أثناء التحقق.
- كانت أداة **SIDR** من Stroz Friedberg وأداة `esedbexport` من libyal القراءتين المستقلتين لفهرس Windows Search،
  مع ملاحظات **esedb-kb** من libyal عن جداوله، والشفرة المصدرية لـ **Extensible Storage Engine** التي نشرتها
  Microsoft لتنسيق السجلات. وكانت وحدة **sqlite3** في Python وإضافة `search` في **dissect.target** من
  Fox-IT القراءتين المستقلتين لصيغته في SQLite.
- كانت أداة `fsstat` من **The Sleuth Kit** المرجعَ لقطاعات الإقلاع في NTFS لوحدات التخزين المنشأة باستخدام
  `mkntfs`.
- حدّدت بعض أدوات Eric Zimmerman أسماء الحقول وتوقعات الفاحصين المستخدمة في المقارنات.
- قدّمت **regipy** و**python-registry** و**Notatin** و**artemis** تطبيقات لسجل Windows،
  أو اختبارات، أو تفسيرات لعينات.
- قدّمت **LnkParse3**، وأداتا **lnk_parser** و**jumplist_parser** من AbdulRhmanAlfaifi، وأداة JLECmd
  سلوكًا مستقلًا لـ LNK/Jump Lists وحالات اختبار عامة.
- أسهم مشروع **prefetch-forensic** من Security Ronin ومشروع **forensicnomicon** في ملاحظات Juntei
  عالية القيمة حول Prefetch/Amcache/ShimCache.
- توفر **defender-dump** وdissect.target تطبيقين منفصلين لفهم بنى حجر Defender
  وسلوك الاستخراج الآمن.
- عرضت أداة **wddh-parser** من Orange Cyberdefense تنسيق سجل اكتشافات Defender، وتأتي عيّناتها مع
  القيم التي أبلغت عنها WMI لها. وكان محلل `windefender_history` في Plaso وأثر
  `Windows.Applications.DefenderHistory` في Velociraptor مرجعين مستقلين.
- كانت أداة **mplog_parser** من Intrinsec المرجع لسجلات حماية Defender، إلى جانب أوصاف **CrowdStrike**
  و**artefacts.help** لإدخالاتها؛ ووفّر DFIR Artifact Museum سجلات عامة.
- قدّمت **Plaso** و**Chainsaw** و**Velociraptor** مقارنات للمحللات، أو أدلة اختبار، أو سلوكًا
  مرجعيًا موجهًا نحو الجمع عبر عدة آثار رقمية.
- كانت أداة **Hindsight** من Obsidian Forensics وتعريفات **SQLiteHunter** من Velocidex مرجعين لسجل
  التصفح والتنزيلات وملفات تعريف الارتباط وسجل النماذج.
- كان المحلل `windows_timeline` في **Plaso** وتعريف ActivitiesCache في **SQLiteHunter** من Velocidex
  والمكوّن الإضافي activitiescache في **dissect.target** مراجع لقاعدة بيانات المخطط الزمني لـ Windows،
  وقدّم Plaso وdissect.database قراءات مستقلة؛ وأتاح DFIR Artifact Museum قواعد بيانات الاختبار العامة
  الخاصة به.
- كان المكوّن الإضافي `cam` في **dissect.target** وقاعدة بيانات الاختبار الخاصة به مرجعَين لقاعدتَي بيانات
  Capability Access Manager.
- كان محلل EventTranscript في **Plaso** وقاعدة بيانات الاختبار الخاصة به مرجعَين للبيانات التشخيصية
  (`EventTranscript.db`)؛ وتوجد قاعدة بيانات الاختبار من Plaso في اختبارات Juntei.
- كان المحلل `windows_push_notification` في **Plaso** وتعريف خدمة الإشعارات في **SQLiteHunter** من
  Velocidex، مع أثر `Windows.Forensics.NotificationsDatabase` الذي كتبه Zane Gittins لـ
  **Velociraptor**، مراجعَ لقاعدة بيانات إشعارات Windows، إلى جانب توثيق Microsoft لمخططات الإشعارات
  المنبثقة والمربعات والشارات؛ وقاعدة بيانات الاختبار الخاصة بـ Plaso مضمَّنة في اختبارات Juntei.
- كانت **dissect.database** من Fox-IT القراءةَ المستقلة لحسابات Active Directory في `ntds.dit`، مع قارئ ESE
  في **impacket** من Fortra قراءةً ثانية لـ `link_table`. وقدّمت اختبارات dissect.database قاعدة بيانات
  وحدة التحكم بالمجال في مختبر GOAD وقاعدة بيانات AD LDS.
- كانت **impacket** من Fortra (وحدتها `dpapi` و`secretsdump`) القراءةَ المستقلة للمفاتيح الرئيسية لـ DPAPI
  وCREDHIST وبيانات الاعتماد والخزائن ومفاتيح Wi-Fi و`DPAPI_SYSTEM`، مع وثائق Microsoft عن DPAPI وبنى إدارة
  بيانات الاعتماد مرجعًا للتنسيقات. وكانت الأبحاث المنشورة عن التشفير المرتبط بالتطبيق في Chromium المرجعَ
  لعلامات مفاتيحه.
- كانت أداة `certlog` في **dissect.database** من Fox-IT وقاعدة بيانات المرجع المصدق العامة من William Billaud في
  اختباراتها، ووثيقة
  [MS-CSRA](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/) من Microsoft، وقارئا قاعدة بيانات
  المرجع المصدق في **Velociraptor** و**artemis** مراجعَ لقواعد بيانات المرجع المصدق في AD CS؛ وقدّمت dissect.database
  مع حزمة **cryptography** في Python القراءةَ المستقلة. ووصفت أبحاث *Certified Pre-Owned* من SpecterOps إساءة استخدام
  قوالب الشهادات التي تبحث عنها ملاحظات الهوية.
- كانت أبحاث **bohops** حول التلاعب بسجلات استخدام .NET CLR مرجعًا لمعرفة متى تكتب بيئة التشغيل سجلات
  الاستخدام، ولإعداد `NGenAssemblyUsageLog`.
- كانت أداة **CryptnetURLCacheParser** من AbdulRhman Alfaifi وتوثيق Microsoft لبنى ذاكرة التخزين المؤقت
  لعناوين URL في `wincrypt.h` مراجعَ لـ CryptnetUrlCache.
- كانت مقالة Andrew Rathbun على AboutDFIR وأداته **PCAParser**، وأبحاث **Sygnia**، ومحللات PCA في
  **Plaso** مراجعَ لسجلات مساعد توافق البرامج؛ وأتاح DFIR Artifact Museum ملفات عامة.
- كان محلل نصوص جلسات PowerShell في **Plaso** ونصوص جلسات الاختبار الإنجليزية والألمانية الخاصة به مراجعَ لنصوص جلسات PowerShell، إلى جانب الشيفرة المصدرية لـ PowerShell التي تكتبها.
- كانت محللات سجلات أوامر bash وzsh وfish في **Plaso** وملفات الاختبار الخاصة بها مراجعَ لسجلات أوامر الصدفات، إلى جانب الشيفرة المصدرية لـ bash وzsh وfish وksh93 وCPython وlibedit وNode.js، التي تكتبها وتقرؤها.
- كان محلل جدار حماية Windows في **Plaso** وسجل الاختبار الخاص به مرجعَين لسجلات جدار حماية Windows، إلى جانب توثيق Microsoft لحقول السجل؛ ويوجد سجل الاختبار من plaso في اختبارات Juntei.
- كانت **Notepad-State-Library** ‏(MIT) من ogmini وتدويناته المرجعَ لملفات علامات التبويب والنوافذ في Notepad على Windows 11، إلى جانب مقالة AbdulRhman Alfaifi ‏*Exploring Windows Artifacts: Notepad Files*، وأداته **notepad_parser** ‏(MIT أو Apache-2.0)، والأثر `Windows.Forensics.NotepadParser` في **Velociraptor**. وتوجد ملفات الاختبار العامة من Notepad-State-Library وnotepad_parser في اختبارات Juntei، وقدّم notepad_parser قراءةً مستقلة.
- كان مخطط Task Scheduler من Microsoft المرجعَ لملفات المهام المجدولة؛ وأتاح DFIR Artifact Museum ملفات مهام
  عامة من Windows 10 وWindows Server 2022. وكان تنسيق ملفات .JOB في
  [MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18)
  من Microsoft المرجعَ لملفات `.job` الخاصة بـ Task Scheduler 1.0، مع المحلل `winjob` في **Plaso** مرجعًا ثانيًا؛
  ويوجد ملف الاختبار `wintask.job` من Plaso في اختبارات Juntei.
- كانت وثائق **Apache httpd** و**Nginx** و**Apache Tomcat** وشيفرتها المصدرية المراجعَ لسجلات الوصول في خوادم
  الويب، مع محلل سجلات الوصول في Apache من **Plaso** قراءةً مستقلة؛ ويوجد ملف الاختبار `apache_access.log` من
  Plaso وسجل Nginx من DFIR Artifact Museum في اختبارات Juntei.
- كانت أداة **rifiuti2** من Abel Cheung المرجع لملفات `$I` في سلة المحذوفات، إلى جانب
  توثيق libyal لهذا التنسيق في **dtformats**.
- قدّمت أداة **DLEAPP** من Alexis Brignoni سجلات AnyDesk من المختبر مع نتائجها المتوقعة وترميزاتها
  وساعاتها المقيسة. وكانت محللات TeamViewer وملفات الاختبار في **Plaso**، ومقالة Synacktiv ‏*Legitimate RATs*
  مع مقتطفات سجلات مختبرها في DFIR Artifact Museum، والمكوّنات الإضافية للوصول عن بُعد في **dissect.target**
  من Fox-IT، مراجعَ لسجلات AnyDesk وTeamViewer وSplashtop وRustDesk. وأظهر تحليل JPCERT/CC وTrend Micro
  في JSAC 2023 للأدوات المشروعة التي يُساء استخدامها في هجمات برامج الفدية سجلَّ أوامر Atera على حاسوب
  ياباني.
- كانت أداة **BitsParser** من Mandiant ‏(ترخيص Apache-2.0) وأداة **bits_parser** من ANSSI ‏(ترخيص MIT) مرجعَين لسجلات
  المهام والملفات في قوائم انتظار BITS. وكانت BitsParser أيضًا قراءةً مستقلة لـ `qmgr.db`، وقرأت **dissect.esedb** من
  Fox-IT الصفوف لفك ترميز ثانٍ كُتب من أجل المقارنة.
- كانت أداة **bmc-tools** من ANSSI ونشرة CERT-FR عن التنسيق، وأداة **RdpCacheStitcher** من BSI، وأثر
  RDPCache في **Velociraptor**، ومكوّن ذاكرة التخزين المؤقت لـ RDP الإضافي في **dissect.target**، مراجعَ لذاكرات
  التخزين المؤقت لصور RDP النقطية، إلى جانب ذاكرة التخزين المؤقت الدائمة للصور النقطية ومفكك ضغط interleaved RLE
  في **FreeRDP**.
- كانت وثائق **libwtcdb** التي كتبها Joachim Metz عن تنسيق ذاكرة التخزين المؤقت للصور المصغّرة في Windows
  Explorer، وأداة **Thumbcache Viewer** من Eric Kutcher، و**dissect.thumbcache** من Fox-IT، مراجعَ لذاكرات
  التخزين المؤقت للصور المصغّرة، وكانت dissect.thumbcache أيضًا قراءةً مستقلة. ووصف بحث Yogesh Khatri، المنشور
  في أثر ThumbCache الذي كتبه لـ **Velociraptor**، معرّفاتِ الملفات الموجودة خارج أقراص الكمبيوتر نفسه. وقدّم
  DFIR Artifact Museum ذاكرات تخزين مؤقت عامة من Windows 10 و11، وقدّمت عينات Greendale من dfirlabs ذاكرات
  تخزين مؤقت من Windows 7 مع فهرس Windows Search الخاص بها.

## المواصفات والأبحاث { #specifications-and-research }

نشكر Microsoft على نشر المواصفات المفتوحة (Open Specifications) الخاصة بـ Shell Links، والملفات الثنائية المركبة،
وبروتوكولات NTFS/SAM، وبنى سجل Windows/الخدمات/المهام، وبروتوكول سطح المكتب البعيد (Remote Desktop Protocol)، ووثائق واجهات API. كما نشكر
مؤلفي الأبحاث الجنائية حول AppCompatCache وAmcache وSRUM وPrefetch وسجل Windows وNTFS، التي جعلت
هذه الآثار الرقمية مفهومة للممارسين.

يتّبع تحليل نهج المجموعة مواصفات Microsoft التالية:
[MS-ADTS](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-adts/)،
و[MS-DRSR](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-drsr/)،
و[MS-GPOL](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/)،
و[MS-GPPREF](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gppref/)،
و[MS-GPREG](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpreg/).

## أدلة الاختبار { #test-evidence }

تتيح الأدلة العامة من
[DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum) الخاص بـ Andrew Rathbun، وNIST CFReDS، وPlaso،
وrifiuti2، وRegipy، وArtemis، وwddh-parser من Orange Cyberdefense، ومستودعات اختبار المحللات، وغيرها من المجموعات المرخصة على النحو الصحيح، إجراءَ اختبارات
الانحدار على بيانات Windows حقيقية. ويحتفظ Juntei بملاحظات الإسناد/الترخيص بجانب ملفات
الاختبار المضمّنة. وتأتي قاعدة بيانات وحدة التحكم بالمجال من
[The Case of the Stolen Szechuan Sauce](https://dfirmadness.com/the-stolen-szechuan-sauce/) الخاصة بـ James Smith،
التي يعيد DFIR Artifact Museum توزيعها بإذنه.

## المساهمون { #contributors }

شكرًا لكل مساهم في Juntei وفي محللات Yamato Security، ولكل مراجع ومُبلّغ عن مشكلة ومستخدم
قدّم حالات حدّية. ويُدرج المساهمون الحاليون حسب GitHub في
[صفحة مساهمي Juntei](https://github.com/Yamato-Security/juntei/graphs/contributors).

## الترخيص { #license }

يُصدر Juntei بموجب
[Reciprocal Public License 1.5](https://github.com/Yamato-Security/juntei/blob/main/LICENSE)
(RPL-1.5)، وحقوق النشر لشركة Shirofune Security Co., Ltd. وقد نُشرت شيفرته المصدرية بموجب
AGPLv3 قبل الإصدار 1.0.0. وتوجد تراخيص الحزم وغيرها من الشيفرات والبيانات التابعة لجهات خارجية التي
بُني بها في
[`THIRD_PARTY_NOTICES`](https://github.com/Yamato-Security/juntei/tree/main/THIRD_PARTY_NOTICES).
