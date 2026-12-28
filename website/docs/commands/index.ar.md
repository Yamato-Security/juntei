# قائمة الأوامر { #command-list }

تُجمَّع المحللات الفردية حسب نوع مصدرها. شغّل `juntei --help`
أو `juntei <SOURCE> --help` أو `juntei <SOURCE> <ARTIFACT> --help` لاستكشافها:

```bash
juntei parse-ntfs --help
juntei parse-registry amcache --help
juntei parse-file prefetch -d evidence/ -o prefetch.csv
```

لمجموعة أدلة Windows مجمعة من عدة حواسيب، استخدم
[`juntei auto-parse -d <EVIDENCE> -o <OUTPUT>`](auto-parse.md). فهو يستدعي الأوامر المجمعة نفسها،
وينظّم النتائج والسجلات حسب الحاسوب وفئة التحقيق.

للحصول على جدول زمني يشمل الآثار الرقمية المحللة، استخدم
[`juntei super-timeline -d <PARSED> -o SuperTimeline.csv`](super-timeline.md).
فهو يوسّع الطوابع الزمنية ويَسِم معنى كلٍّ منها. والإخراج غير مرتب افتراضيًا؛ أضف `--sort` للحصول على
ترتيب زمني ودمج للتكرارات. ويواصل `auto-parse -j` الاحتفاظ بالسجلات الأصلية.

## [صور الأقراص](mount.md) { #disk-images }

| الأمر | المُدخل | الدليل التفصيلي |
|---|---|---|
| `mount` | صورة قرص VHDX / E01 / Ex01 ‏ | [تحميل صور الأقراص](mount.md) |

## [أوامر ESE](user-activity.md) { #ese-commands }

| الأمر | الأثر الرقمي المُدخل | الدليل التفصيلي |
|---|---|---|
| `parse-ese bits` | ملف ESE `qmgr.db` ‏(Windows 10 والإصدارات الأحدث) | [مهام BITS](../artifacts/bits.md) |
| `parse-ese certlog` | ملف ESE `<CA name>.edb` في `Windows\System32\CertLog` | [قاعدة بيانات المرجع المصدق في AD CS](../artifacts/certlog.md) |
| `parse-ese ntds` | ملف ESE `ntds.dit` (قاعدة بيانات Active Directory على وحدة التحكم بالمجال) | [حسابات Active Directory](../artifacts/ntds.md) |
| `parse-ese srum` | ملف ESE `SRUDB.dat` | [SRUM](../artifacts/srum.md) |
| `parse-ese ual` | ملفات ESE `Current.mdb` و`{GUID}.mdb` و`SystemIdentity.mdb` | [تسجيل وصول المستخدمين (UAL)](../artifacts/ual.md) |
| `parse-ese webcache` | ملف ESE `WebCacheV01.dat` | [Internet Explorer وEdge القديم](../artifacts/webcache.md) |
| `parse-ese windows-search` | ملف ESE `Windows.edb` ‏(من Windows 7 حتى Windows 11 21H2) | [فهرس Windows Search](../artifacts/windows-search.md) |

تعيد أوامر `parse-ese` تطبيق سجلات المعاملات الموجودة بجانب قاعدة بيانات غير متسقة في الذاكرة.
ويكتب `juntei ese-recover -f <FILE> -o <FILE>` نسخة مستعادة من قاعدة بيانات غير متسقة لاستخدامها في أدوات
أخرى. راجع [إعادة تطبيق سجلات ESE](ese-recover.md).

## [أوامر الملفات](execution.md) { #file-commands }

| الأمر | الأثر الرقمي المُدخل | الدليل التفصيلي |
|---|---|---|
| `parse-file clr-usage-logs` | `CLR_v4.0*\UsageLogs\<program>.log` | [سجلات استخدام .NET CLR](../artifacts/clr-usage-logs.md) |
| `parse-file cryptnet-url-cache` | `CryptnetUrlCache\MetaData` و`Content` | [CryptnetUrlCache](../artifacts/cryptnet-url-cache.md) |
| `parse-file defender-history` | `DetectionHistory\<nn>\<GUID>` | [سجل اكتشافات Defender](../artifacts/defender-history.md) |
| `parse-file defender-logs` | `MPLog-*.log`، `MPDetection-*.log` | [سجلات حماية Defender](../artifacts/defender-logs.md) |
| `parse-file defender-quarantine` | شجرة حجر Defender أو أحد إدخالاتها | [حجر Defender](../artifacts/defender-quarantine.md) |
| `parse-file firewall` | `pfirewall.log`، `pfirewall.log.old` والسجلات في مسارات أخرى | [سجلات جدار حماية Windows](../artifacts/firewall.md) |
| `parse-file group-policy` | `Registry.pol`, `GPT.ini`, `GptTmpl.inf`, `scripts.ini`, `psscripts.ini`, XML | [ملفات نهج المجموعة](../artifacts/group-policy.md#files) |
| `parse-file iis` | IIS W3C / HTTPERR | [سجلات IIS W3C وHTTPERR](execution.md#parse-file-iis) |
| `parse-file jump-lists` | `*.automaticDestinations-ms`، `*.customDestinations-ms` | [Jump Lists](../artifacts/jump-lists.md) |
| `parse-file lnk` | `*.lnk` | [اختصارات LNK](../artifacts/lnk.md) |
| `parse-file notepad-tabs` | ملفات `TabState` و`WindowState` الخاصة بـ Notepad | [علامات تبويب Notepad](../artifacts/notepad-tabs.md) |
| `parse-file outlook` | `*.pst`، `*.ost`، `*.msg`، `*.oft` | [Outlook](../artifacts/outlook.md) |
| `parse-file powershell-history` | `PSReadLine\*_history.txt` | [سجل PowerShell](../artifacts/powershell-history.md) |
| `parse-file powershell-transcript` | `PowerShell_transcript.*.txt` | [نصوص جلسات PowerShell](../artifacts/powershell-transcripts.md) |
| `parse-file pca` | `PcaAppLaunchDic.txt`، `PcaGeneralDb*.txt` | [سجلات مساعد توافق البرامج](../artifacts/pca.md) |
| `parse-file prefetch` | `*.pf` | [Prefetch](../artifacts/prefetch.md) |
| `parse-file rdp-cache` | `Cache????.bin`، `bcache*.bmc` | [ذاكرة التخزين المؤقت لصور RDP النقطية](../artifacts/rdp-cache.md) |
| `parse-file recycle-bin` | `$Recycle.Bin\<SID>\$I*` | [سلة المحذوفات](../artifacts/recycle-bin.md) |
| `parse-file remote-access` | `connection_trace.txt`، `file_transfer_trace.txt`، `*.trace`، `Connections_incoming.txt`، `Connections.txt`، `TeamViewer*_Logfile.log`، `SPLog.txt`، `FTCLog.txt`، سجلات RustDesk، و`log.txt` الخاص بـ Atera، و`user.config` الخاص بـ ScreenConnect | [سجلات أدوات الوصول عن بُعد](../artifacts/remote-access-logs.md) |
| `parse-file scheduled-tasks` | `Windows\System32\Tasks\...`، و`Windows\Tasks\*.job`، وملفات XML المُصدَّرة للمهام | [ملفات المهام المجدولة](../artifacts/scheduled-tasks.md) |
| `parse-file shell-history` | `.bash_history`، `.sh_history`، `.zsh_history`، `.zhistory`، `fish_history`، `.python_history`، `.node_repl_history` | [سجل أوامر صدفات Unix وREPL](../artifacts/shell-history.md) |
| `parse-file thumbcache` | `thumbcache_*.db`، `thumbcache_idx.db` | [ذاكرة التخزين المؤقت للصور المصغّرة](../artifacts/thumbcache.md) |
| `parse-file web-access-logs` | `access.log`، `access_log`، `localhost_access_log.*.txt` والنسخ المدوّرة أو المضغوطة بـ gzip | [سجلات الوصول إلى الويب](../artifacts/web-access-logs.md) |
| `parse-file wmi-repository` | `OBJECTS.DATA`, `INDEX.BTR`, `MAPPING*.MAP` | [مستودع WMI](../artifacts/wmi-repository.md) |

## [أوامر NTFS](filesystem.md) { #ntfs-commands }

| الأمر | الأثر الرقمي المُدخل | الدليل التفصيلي |
|---|---|---|
| `parse-ntfs boot` | `$Boot`، أو صورة وحدة تخزين NTFS | [قطاع الإقلاع ($Boot)](../artifacts/boot.md) |
| `parse-ntfs i30` | `$I30` (`$INDEX_ALLOCATION`)، أو صورة قرص | [فهارس المجلدات ($I30)](../artifacts/i30.md) |
| `parse-ntfs logfile` | الملف `$LogFile` في NTFS | [سجل معاملات NTFS](../artifacts/logfile.md) |
| `parse-ntfs mft` | الملف `$MFT` في NTFS | [جدول الملفات الرئيسي](../artifacts/mft.md) |
| `parse-ntfs secure-sds` | `$Secure:$SDS` (`$Secure_$SDS`) | [واصفات الأمان ($Secure:$SDS)](../artifacts/secure-sds.md) |
| `parse-ntfs usn-journal` | `$UsnJrnl:$J` | [دفتر يومية USN](../artifacts/usn-journal.md) |

## [أوامر سجل Windows](security-registry.md) { #registry-commands }

| الأمر | الأثر الرقمي المُدخل | الدليل التفصيلي |
|---|---|---|
| `parse-registry amcache` | `Amcache.hve` | [Amcache](../artifacts/amcache.md) |
| `parse-registry networks` | `SOFTWARE`، `SYSTEM` | [الشبكات](../artifacts/networks.md) |
| `parse-registry lsa-secrets` | `SECURITY` | [أسرار LSA](../artifacts/lsa-secrets.md) |
| `parse-registry bcd` | `BCD` (و`BCD-Template`) | [بيانات تكوين الإقلاع (BCD)](../artifacts/bcd.md) |
| `parse-registry app-compat` | `SOFTWARE`، `NTUSER.DAT` | [توافق التطبيقات](../artifacts/appcompat.md) |
| `parse-registry auditpol` | `SECURITY` | [نهج التدقيق](../artifacts/auditpol.md) |
| `parse-registry office` | `NTUSER.DAT` | [Microsoft Office](../artifacts/office.md) |
| `parse-registry feature-usage` | `NTUSER.DAT` | [FeatureUsage وRecentApps والعناصر المثبتة على شريط المهام](../artifacts/featureusage.md) |
| `parse-registry group-policy` | `SOFTWARE`, `NTUSER.DAT` | [حالة نهج المجموعة في السجل](../artifacts/group-policy.md#registry) |
| `parse-registry app-history` | `NTUSER.DAT` | [سجل التطبيقات](../artifacts/app-history.md) |
| `parse-registry mru` | `NTUSER.DAT` | [قوائم العناصر المستخدمة مؤخرًا (MRU)](../artifacts/mru.md) |
| `parse-registry bam` | `SYSTEM` (مع `SAM` و`SOFTWARE` لأسماء المستخدمين) | [BAM / DAM](../artifacts/bam.md) |
| `parse-registry muicache` | `UsrClass.dat` | [MuiCache](../artifacts/muicache.md) |
| `parse-registry installed-programs` | `SOFTWARE`، `NTUSER.DAT` | [البرامج المثبتة](../artifacts/installed-programs.md) |
| `parse-registry open-save-mru` | `NTUSER.DAT` | [مربعات حوار الفتح والحفظ باسم](../artifacts/opensavemru.md) |
| `parse-registry persistence` | `SOFTWARE`، `SYSTEM`، `NTUSER.DAT`، `UsrClass.dat` | [التشغيل التلقائي عبر سجل Windows](../artifacts/persistence.md) |
| `parse-registry read` | أي خلية أساسية من خلايا سجل Windows | [خلايا سجل Windows](../artifacts/registry.md) |
| `parse-registry recent-docs` | `NTUSER.DAT` | [RecentDocs](../artifacts/recentdocs.md) |
| `parse-registry remote-access` | `NTUSER.DAT` (مع `SOFTWARE` لمعرّفات SID الخاصة بالمستخدمين) | [الوصول عن بُعد (جهة المستخدم)](../artifacts/remote-access.md) |
| `parse-registry sam` | `SAM` | [حسابات SAM المحلية](../artifacts/sam.md) |
| `parse-registry security-settings` | `SOFTWARE`، `SYSTEM`، `NTUSER.DAT` | [إعدادات الأمان](../artifacts/security-settings.md) |
| `parse-registry services` | `SYSTEM` | [خدمات Windows](../artifacts/services.md) |
| `parse-registry shimcache` | `SYSTEM` أو قيمة AppCompatCache مُصدَّرة | [ShimCache](../artifacts/shimcache.md) |
| `parse-registry system-info` | `SYSTEM` و`SOFTWARE` و`SAM` و`SECURITY` لنظام واحد | [معلومات النظام](../artifacts/system-info.md) |
| `parse-registry taskcache` | `SOFTWARE` | [ذاكرة التخزين المؤقت لجدولة المهام](../artifacts/taskcache.md) |
| `parse-registry usb` | `SYSTEM`، مع `SOFTWARE` و`NTUSER.DAT` | [أجهزة USB](../artifacts/usb.md) |
| `parse-registry user-assist` | `NTUSER.DAT` | [UserAssist](../artifacts/userassist.md) |
| `parse-registry shell-bags` | `UsrClass.dat`، `NTUSER.DAT` | [ShellBags](../artifacts/shellbags.md) |

## [أوامر SQLite](sqlite.md) { #sqlite-commands }

| الأمر | الأثر الرقمي المُدخل | الدليل التفصيلي |
|---|---|---|
| `parse-sqlite activities-cache` | `ActivitiesCache.db` ‏(مع ملف `-wal` الخاص به) | [المخطط الزمني لـ Windows](../artifacts/activities-cache.md) |
| `parse-sqlite notifications` | `wpndatabase.db` ‏(مع ملف `-wal` الخاص به) | [إشعارات Windows](../artifacts/notifications.md) |
| `parse-sqlite browser` | `History`، `Cookies`، `Web Data`، `places.sqlite`، `cookies.sqlite`، `formhistory.sqlite` | [متصفحات الويب](../artifacts/browser.md) |
| `parse-sqlite capability-access` | `CapabilityAccessManager.db`، `CapabilityConsentStorage.db` ‏(مع ملفَّي `-wal` الخاصين بهما) | [Capability Access Manager](../artifacts/capability-access.md) |
| `parse-sqlite event-transcript` | `EventTranscript.db` ‏(مع ملف `-wal` الخاص به) | [البيانات التشخيصية](../artifacts/event-transcript.md) |
| `parse-sqlite windows-search` | `Windows.db`، `Windows-gather.db` ‏(Windows 11 22H2 والإصدارات الأحدث) | [فهرس Windows Search](../artifacts/windows-search.md) |

## أنواع المصادر وتغييرات التنسيق { #source-types-and-format-changes }

تصف المجموعات التنسيقات التي يدعمها Juntei حاليًا. يقرأ `parse-registry amcache` الملف
`Amcache.hve`؛ ولا يعني ذلك دعم قواعد بيانات جرد Amcache بتنسيق SQLite. وتظل حزم (crates)
محللات الآثار الرقمية منفصلة، بحيث يمكن إضافة دعم تنسيق تخزين آخر بشكل مستقل.

استُبدلت أسماء المحللات السابقة ذات المستوى الواحد بمسارات المصدر والأثر الرقمي الموضحة أعلاه.
ضع خيارات المحلل الحالية بعد اسم الأثر الرقمي كما هي. ويحتفظ `auto-parse` والأوامر الفرعية
الحالية لسجل Windows بأسمائها.

## [Persistence Hunter](persistence-hunter.md) { #persistence-hunter }

يبحث `juntei persistence-hunter` عبر عدة تنسيقات مصدرية، ولذلك فهو أمر تحليل من المستوى الأعلى.
وهو يكمّل الجرد الكامل للتكوين الذي يوفره `parse-registry persistence` بما يلي: 131 فحصًا،
وتصنيف السماح/الحظر، والبيانات الوصفية للحمولة، والتغطية، والربط بين الطوابع الزمنية.

## [تحليل نهج المجموعة](gpo-analysis.md) { #group-policy-analysis }

يعيد `juntei gpo-analysis -f <NTDS.DIT> -o <DIR>` بناء نهج المجموعة دون اتصال من قاعدة بيانات وحدة تحكم بالمجال، مع SYSVOL وأجهزة الكمبيوتر المجمّعة عند توفرها: كائنات GPO وتغييراتها، وارتباطاتها، وأذوناتها، وعوامل تصفية WMI الخاصة بها، ومن ينطبق عليه كل GPO، والإعدادات الموجودة في مجلده على SYSVOL، وما يذكر كل كمبيوتر أنه طبّقه.

## [DPAPI](../artifacts/dpapi.md) { #dpapi }

يقرأ `juntei parse-dpapi -d <DIR>` المفاتيح الرئيسية لـ DPAPI وCREDHIST وملفات إدارة بيانات الاعتماد والخزائن وملفات تعريف Wi-Fi والمفاتيح الموجودة في ملفات `Local State` لمتصفحات Chromium معًا، بأمر واحد، لأن كل عنصر محمي يحتاج إلى مفتاحه الرئيسي. ودون مواد المفاتيح، يُبلغ عمّا هو مخزَّن بنص واضح وعمّا يفتحه `DPAPI_SYSTEM` المجمّع؛ ويفتح الباقيَ كلٌّ من `--password` و`--ntlm-hash` و`--pvk` و`--master-key` و`--dpapi-system`. ولا تُكتب الأسرار إلا مع `--reveal`.

## [استخلاص سجلات الأحداث](carve-evtx.md) { #event-log-carving }

يستعيد `juntei carve-evtx -f <FILE> -o <RESULTS>` مقاطع سجلات الأحداث التي تبقى بعد مسح ملف سجل أو حذفه، من صورة قرص أو مساحة حرة أو ملف ترحيل الصفحات أو صورة ذاكرة، ويكتب ملف سجل `.evtx` واحدًا لكل قناة لاستخدامه في Hayabusa. وفي صور أقراص NTFS يستبعد مقاطع سجلات الأحداث النشطة ويعيد بناء ملفات السجل المحذوفة من `$MFT`.

## [فحص YARA](yara-scan.md) { #yara-scan }

يفحص `juntei yara-scan -d <EVIDENCE> -o <RESULTS>` الملفات المجمّعة، بما فيها حمولات الحجر المستعادة والبيانات المقيمة في `$MFT`، بقواعد YARA. ويُنزّل افتراضيًا حزمة YARA Forge Core؛ ويختار `--ruleset extended` أو `--ruleset full` حزمة أوسع، بينما يفحص `--rules <FILE_OR_DIRECTORY>` دون اتصال بقواعد محلية. هذا الفحص اختياري ومنفصل عن `auto-parse`.

## الاستخدام على المستوى الأعلى { #top-level-usage }

```text
Usage: juntei <COMMAND>

Commands:
  auto-parse          Discover and parse Windows evidence
  carve-evtx          Carve event-log chunks from disk images and memory
  ese-recover         Write a recovered copy of a dirty ESE database (its transaction logs replayed)
  gpo-analysis        Reconstruct Group Policy from ntds.dit, SYSVOL and collected computers
  help                Print this message or the help of the given subcommand(s)
  mount               Mount a VHDX or E01 disk image read-only (FUSE)
  parse-dpapi         Parse and decrypt DPAPI master keys, credentials, vaults, Wi-Fi profiles and browser keys
  parse-ese           Parse ESE databases
  parse-file          Parse file artifacts
  parse-ntfs          Parse NTFS artifacts
  parse-registry      Parse registry hives
  parse-sqlite        Parse SQLite databases
  persistence-hunter  Hunt offline Windows persistence
  super-timeline      Build a forensic timeline (optionally sorted)
  yara-scan           Scan collected files with local or YARA Forge rules

Options:
  -h, --help     Print help
  -V, --version  Print version
```

تعرض صفحات المصادر طريقة استخدام الأوامر وتقدم أمثلة قصيرة. أما الأدلة الإرشادية للآثار الرقمية
فتشرح الأدلة، وحقول الإخراج، والقيود، واستراتيجية التحقيق.
