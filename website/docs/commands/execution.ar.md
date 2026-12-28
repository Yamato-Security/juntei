# أوامر الملفات { #file-commands }

يتعامل `parse-file` مع الملفات الخاصة بآثار رقمية محددة: Prefetch، والاختصارات، وJump Lists، وسجلات استخدام .NET Framework، وذاكرة التخزين المؤقت لعناوين URL في CryptoAPI، وسجل اكتشافات
Defender وسجلاته وحجره، وسجلات جدار حماية Windows، وعلامات التبويب المحفوظة في Notepad على Windows 11، وسجل PowerShell ونصوص جلساته، وملفات PST وOST وMSG وOFT الخاصة بـ Outlook، وملفات الفهرس في سلة المحذوفات، وملفات المهام في Task Scheduler، وسجلات AnyDesk وTeamViewer وSplashtop وRustDesk وAtera وScreenConnect، وسجلات الوصول في IIS وApache وNginx وTomcat، وسجلات أوامر صدفات Unix وموجّهات Python وNode.js، وذاكرات التخزين المؤقت للصور المصغّرة في Explorer. تستخدم Jump Lists التلقائية حاوية ملف مركّب
(compound file)؛ بينما تستخدم Jump Lists المخصصة بنية ثنائية مختلفة. وكلتاهما تتبعان أمر الأثر
الرقمي نفسه.

Windows 11 22H2+ · [سجلات مساعد توافق البرامج](../artifacts/pca.md) · `PcaAppLaunchDic.txt` · `PcaGeneralDb*.txt`

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file <COMMAND> [OPTIONS]

Commands:
  clr-usage-logs         Parse the .NET Framework's assembly usage logs (CLR_v4.0\UsageLogs\<program>.log)
  cryptnet-url-cache     Parse CryptoAPI's URL cache (certutil -urlcache downloads, CRLs and OCSP responses)
  defender-history       Parse Defender detection history
  defender-logs          Parse Defender MPLog and MPDetection logs
  defender-quarantine    Parse Defender quarantine
  firewall               Parse Windows Firewall logs (pfirewall.log and pfirewall.log.old)
  group-policy           Read cached, local and SYSVOL Group Policy files
  help                   Print this message or the help of the given subcommand(s)
  iis                    Parse IIS W3C and HTTPERR logs and optionally evaluate Sigma rules
  jump-lists             Parse Jump Lists
  lnk                    Parse shortcuts
  notepad-tabs           Parse Windows 11 Notepad's saved tabs and windows (TabState and WindowState)
  outlook                Parse Outlook PST, OST, MSG and OFT files
  pca                    Parse Windows 11 Program Compatibility Assistant logs
  powershell-history     Parse PowerShell command history (PSReadLine)
  powershell-transcript  Parse PowerShell transcripts (Start-Transcript and transcription policy)
  prefetch               Parse Prefetch files
  rdp-cache              Parse RDP bitmap caches (Cache????.bin and bcache*.bmc) and save their screen tiles as images
  recycle-bin            Parse Recycle Bin index files ($I files)
  remote-access          Parse AnyDesk, TeamViewer, Splashtop, RustDesk, Atera and ScreenConnect logs
  scheduled-tasks        Parse scheduled task definitions (Windows\System32\Tasks XML, Windows\Tasks .job files and exports)
  shell-history          Parse Unix shell, Python and Node.js command histories (Git Bash and WSL)
  thumbcache             Parse Windows thumbnail caches (thumbcache_*.db) and save their images
  web-access-logs        Parse Apache, Nginx and Tomcat access logs and optionally evaluate Sigma rules
  wmi-repository         Inventory WMI repository classes, instances and permanent event subscriptions

Options:
  -h, --help  Print help
```

## `parse-file clr-usage-logs` { #parse-file-clr-usage-logs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file clr-usage-logs <INPUT> [OPTIONS]

Read the logs the .NET Framework 4 runtime writes for Auto NGen: UsageLogs\<program>.log in the
CLR_v4.0, CLR_v4.0_32 and CLR_v4.0_ARM64 folders of each profile's AppData\Local\Microsoft. One row
per log, with the program it is named after, the user from the profile path and the GAC assemblies
and native images the program loaded. The logs hold no times.

Input:
  -d, --directory <DIR>  Directory to search recursively for CLR usage logs (.log files in Microsoft\CLR_*\UsageLogs folders)
  -f, --file <FILE>      File path to one CLR usage log

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file clr-usage-logs -d evidence/ -o clr-usage-logs.csv
juntei parse-file clr-usage-logs -f Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/powershell.exe.log -t json
```

سجل واحد لكل ملف سجل: البرنامج الذي يحمل الملف اسمه، والمستخدم من مسار ملف التعريف، ومعمارية بيئة
التشغيل، وسياقات الربط وتجميعات GAC والصور الأصلية من أسطره. ولا تحتوي ملفات السجل على أوقات؛ فاقرأ بدلًا
من ذلك أوقات الملفات في `$MFT`. ويسرد الملخص المستخدمين والبرامج. راجع
[سجلات استخدام .NET CLR](../artifacts/clr-usage-logs.md).

## `parse-file cryptnet-url-cache` { #parse-file-cryptnet-url-cache }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file cryptnet-url-cache <INPUT> [OPTIONS]

Read the MetaData and Content files of each CryptnetUrlCache folder: the URL, last sync time and HTTP
response details of everything CryptoAPI and certutil -urlcache downloaded, with the content's hashes.

Input:
  -d, --directory <DIR>  Directory to search recursively for CryptnetUrlCache folders
  -f, --file <FILE>      File path to one MetaData file (its Content file is read from ..\Content)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file cryptnet-url-cache -d evidence/ -o cryptnet-url-cache.csv
juntei parse-file cryptnet-url-cache -f CryptnetUrlCache/MetaData/42144B09D3FB4C625C8B9515846C4CD0 -t jsonl
```

سجل واحد لكل إدخال في ذاكرة التخزين المؤقت، مع عنوان URL، ووقت آخر مزامنة له (UTC)، وتفاصيل استجابة
الخادم، ونوع المحتوى وتجزئاته. ويسرد الملخص التنزيلات التي ليست بيانات شهادات، مثل ملف جُلب باستخدام
`certutil -urlcache`. راجع [CryptnetUrlCache](../artifacts/cryptnet-url-cache.md).

## `parse-file defender-history` { #parse-file-defender-history }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file defender-history <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for detection history files (Scans\History\Service\DetectionHistory\<nn>\<GUID>)
  -f, --file <FILE>      File path to one detection history file (DetectionHistory\<nn>\<GUID>)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file defender-history -d evidence/ -o defender-history.csv
juntei parse-file defender-history -f DetectionHistory/02/6AFE33A0-19BA-4FFF-892F-B700539D7D63 -t jsonl
```

سجل واحد لكل مورد من موارد كل اكتشاف، بما في ذلك التهديدات التي لم يحجرها Defender قط.
راجع [سجل اكتشافات Defender](../artifacts/defender-history.md).

## `parse-file defender-logs` { #parse-file-defender-logs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file defender-logs <INPUT> [OPTIONS]

Read the protection logs (MPLog-*.log) and detection logs (MPDetection-*.log) in
ProgramData\Microsoft\Windows Defender\Support.

Input:
  -d, --directory <DIR>  Directory to search recursively for Defender logs (MPLog-*.log and MPDetection-*.log)
  -f, --file <FILE>      File path to one Defender log (MPLog-*.log or MPDetection-*.log)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file defender-logs -d evidence/ -o defender-logs.csv
juntei parse-file defender-logs -f MPLog-20220310-113238.log -t jsonl
```

سجل واحد لكل إدخال تكتبه سجلات الحماية والاكتشاف في Defender: البرامج التي فُحصت، والاكتشافات وما
اتُّخذ حيالها، وأسطر الأوامر، والاستعلامات السحابية مع التجزئات، والملفات المحظورة، ومراقبة السلوك،
والاستثناءات، وبدء تشغيل الخدمة وإصداراتها.
راجع [سجلات حماية Defender](../artifacts/defender-logs.md).

## `parse-file defender-quarantine` { #parse-file-defender-quarantine }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file defender-quarantine <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Defender quarantine folders (a volume, a Quarantine folder, a collection of hosts)
  -f, --file <FILE>      File path to one quarantine entry (Quarantine\Entries\{GUID})

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
      --extract <DIR>       Write quarantined files (likely malware, never run) with a .quarantined extension
  -C, --clobber             Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file defender-quarantine -d evidence/ -o quarantine.csv
juntei parse-file defender-quarantine -d evidence/ -o quarantine.csv --extract isolated-output/
```

يحتفظ الاستخراج بتدفقات الأمان الثنائية، وينشئ أيضًا تقارير `.security_descriptor.txt` مقروءة تتضمن
الملكية والأذونات وSDDL. راجع [حجر Defender](../artifacts/defender-quarantine.md).

## `parse-file firewall` { #parse-file-firewall }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file firewall <INPUT> [OPTIONS]

Read Windows Firewall's text logs: pfirewall.log and pfirewall.log.old in
Windows\System32\LogFiles\Firewall, or a log at another path. One row per allowed connection,
dropped packet or lost-events line, each read by the log's #Fields header. Times stay as written, in
the computer's local time.

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows Firewall logs (pfirewall.log, pfirewall.log.old and .log or .old files with the firewall's header)
  -f, --file <FILE>      File path to one Windows Firewall log

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file firewall -d evidence/ -o firewall.csv
juntei parse-file firewall -f Windows/System32/LogFiles/Firewall/pfirewall.log -t jsonl
```

سجل واحد لكل سطر في السجل: كل اتصال سمح به جدار الحماية، وكل حزمة أسقطها، وكل سطر lost-events، ويُقرأ كل
منها وفق ترويسة `#Fields` في السجل نفسه، مع الوقت كما كُتب بالتوقيت المحلي للكمبيوتر. ويسرد الملخص مصادر
الحزم المُسقَطة والاتصالات الواردة المسموح بها حسب المنفذ المحلي. راجع [سجلات جدار حماية Windows](../artifacts/firewall.md).

## `parse-file group-policy` { #parse-file-group-policy }

[ملفات نهج المجموعة](../artifacts/group-policy.md#files) — النُهج المحلية والقوالب المخزنة مؤقتًا وإعدادات السجل وقوالب الأمان والتفضيلات والبرامج النصية المسجلة

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file group-policy <INPUT> [OPTIONS]

Read GPT.ini, Registry.pol, GptTmpl.inf, preference XML, policy comments and script registrations.

Input:
  -d, --directory <DIR>  Directory to search recursively for Group Policy evidence
  -f, --file <FILE>      Path to one input file

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. With -t and without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```shell
juntei parse-file group-policy -d evidence/ -o GroupPolicy.csv
juntei parse-file group-policy -f Registry.pol -t jsonl
```

## `parse-file iis` { #parse-file-iis }

يُقرأ كل طلب في سجل IIS W3C وفق ترويسة الحقول السارية حين تسجيله. التوقيت UTC ويحتفظ المسار والاستعلام بالترميز الأصلي. يحدد الملف المصدر ورقم السطر موضع الدليل.

استخدم ملفات IIS ذات الامتداد `.log` التي تحتوي على الحقل `cs-uri-stem` في ترويسة `#Fields:`. يتخطى Juntei الصفوف التي تسبق أول ترويسة مدعومة.

يقرأ Juntei أيضًا سجلات أخطاء HTTP.sys في `Windows/System32/LogFiles/HTTPERR` إذا تضمّن الرأس `#Fields:` الحقلين `cs-uri` و`s-reason`. اختر القيمة `HTTPERR` في `LogType` وراجع `ErrorReason` و`QueueName`. قد يقع الخطأ قبل وصول الطلب إلى IIS. لا تدل خانة الحالة الفارغة على نتيجة الطلب. تنطبق قواعد Sigma للسجل الواحد فقط وتُستبعد هذه الأخطاء من الربط بين طلبات IIS.

يحفظ `LoggedURI` قيمة `cs-uri` كما سجّلها HTTP.sys. قد يحدث فك الترميز أو الاقتطاع قبل التسجيل، لذا فإن تقسيمها عند أول `?` إلى `URIStem` و`URIQuery` تقريبي.

إذا طابق سجل HTTPERR قاعدة أساسية يستخدمها ارتباط مخصّص، يظهر تحذير واحد لكل فحص مع عدد التنبيهات المحجوبة. للاحتفاظ بالتنبيهات الفردية أضف `generate: true` إلى قسم `correlation` في Sigma. تظل سجلات HTTPERR خارج الارتباط.

ترصد قواعد IIS2heal وكلاء المستخدم المشبوهين وأجزاء الحمولات والمسارات المحتملة لأصداف الويب. تبحث إحدى قواعد الارتباط عن إعادة توجيه أو رفض تتبعه استجابة `200` خلال أقل من 30 دقيقة للعميل والموقع نفسيهما. يجب أن يختلف المساران في الكتابة ويتطابقا بعد توحيد الصيغة. يجب أن يسجل الطلب الثاني القيمة `-` في عمود `cs-username`. إذا كان العمود غائبًا فلا يتحقق الشرط.

```sh
juntei parse-file iis -d evidence -o iis-results --sigma
juntei parse-file iis -f httperr1.log -o http-errors --sigma
juntei parse-file iis -f u_ex261210.log -o json-results -t jsonl --sigma-rules local-rules
juntei auto-parse -d evidence -o parsed --sigma
```

يتضمن فحص Sigma الاختياري مؤشرات طلبات NemesIIS وIIS2Bleed. قد يصدر التنبيه عند الاستطلاع أو عند فشل المحاولة. راجع حالة HTTP وأدلة الجهاز للتحقق من تنفيذ التعليمات البرمجية. يحمّل `--sigma-rules` أيضًا قواعد ارتباط Sigma. وتنبّه قاعدة ارتباط IIS2Bleed المضمّنة عندما يعقب طلبَ اسمٍ قصير بصيغة 8.3 ردٌّ جزئي بنطاق بايتات إلى العميل نفسه. يربط Juntei الطلبات بحسب الخادم والموقع. إذا أغفل IIS هذين الحقلين، فاجمع ملفات السجل الناتجة عن التدوير لكل موقع في مجلد منفصل خاص به.

تبحث [قواعد IIS المشتركة](https://github.com/Yamato-Security/iis-sigma-rules) في عنوان URI بعد فك ترميزه عن مؤشرات حقن SQL والبرمجة النصية عبر المواقع وحقن أوامر نظام التشغيل واجتياز المجلدات وتزوير الطلبات من جانب الخادم. تتجاهل قواعد فحص الحمولة الست استجابات `404` العادية. عند تطابق الحمولة تُصدر تنبيهًا أيضًا مع `404.5` و`404.11` و`404.18` و`404.19` لأن عامل تصفية الطلبات في IIS ربما حظر المحاولة. احتفظ بحقل `sc-substatus` عند تصدير السجلات. لا تتضمن سجلات W3C القياسية متن طلبات POST.

ترصد القواعد في سجلات IIS أيضًا أنماط توجيه ProxyShell في Exchange وطلبات POST غير المعتادة إلى موارد Exchange الثابتة ومؤشرات ToolShell في SharePoint ومحاولات استكشاف أسماء الملفات القصيرة بصيغة 8.3 باستخدام أحرف البدل وطلبات POST إلى نقطة نهاية Bash في F5 iControl. احتفظ بالحقلين `cs-uri-query` و`cs(Referer)` إن توفرا.

تشير قواعد أخرى إلى طلبات المسارات الحساسة والتصفح القسري والبرامج النصية في مجلدات الرفع ووكلاء المستخدم لأدوات الفحص. لا تتضمن استجابة `304` محتوى الملف. يحظى نجاح طلب `PUT` إلى مسار برنامج نصي بأولوية أعلى من عمليتي `MOVE` أو `COPY` عبر WebDAV. راجع عمليات الملفات لتحديد الوجهة. تصدر قاعدة تخمين كلمات المرور تنبيهًا عند فشل تسجيل الدخول إلى IIS من عميل واحد على الموقع نفسه 20 مرة على الأقل خلال خمس دقائق.

تجمع قاعدة CVE-2026-105519 بين `cs-uri-stem` و`cs-uri-query` للبحث عن نمط اجتياز المجلدات عند الحد الفاصل بين المسار والاستعلام. ترصد القاعدة المحاولات حتى لو أعاد الخادم خطأً. لا تكفي الاستجابة `200` وحدها لإثبات تجاوز التحقق من الصلاحيات.

يتخطى Juntei حركة FTP وSMTP وNNTP التي يمكن تمييزها في IIS. ولأن الخادم المزدحم قد يسجّل ملايين الطلبات، لا يضيف [`super-timeline`](super-timeline.md) افتراضيًا إلا تنبيهات Sigma؛ ولإضافة جميع الطلبات استخدم `--include-iis-requests`.

أما Apache وNginx وTomcat فاستخدم لها [`parse-file web-access-logs`](#parse-file-web-access-logs)، الذي يكتب أعمدة الطلبات نفسها ويشغّل القواعد غير المقتصرة على IIS.

[IIS W3C](https://learn.microsoft.com/en-us/iis/configuration/system.applicationhost/sites/site/logfile/) · [Sigma / NemesIIS](https://github.com/Yamato-Security/juntei/blob/dev/THIRD_PARTY_NOTICES/iis/README.md)

## `parse-file jump-lists` { #parse-file-jump-lists }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file jump-lists <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for jump lists (*.automaticDestinations-ms, *.customDestinations-ms)
  -f, --file <FILE>      File path to one jump list
      --code-page <CP>   Code page of text in links that isn't Unicode: the system's ANSI code page (932 for Japanese) [default: 1252]

Output:
  -o, --output <PATH>       Save every entry: a directory of CSV tables, or a file (json, jsonl)
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, json and jsonl are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file jump-lists -d evidence/ -o jump-lists
juntei parse-file jump-lists -f sample.automaticDestinations-ms -t jsonl | jq .
```

راجع [Jump Lists](../artifacts/jump-lists.md).

## `parse-file lnk` { #parse-file-lnk }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file lnk <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for shortcuts (*.lnk)
  -f, --file <FILE>      File path to one shortcut
      --code-page <CP>   Code page of text that isn't Unicode: the system's ANSI code page (932 for Japanese) [default: 1252]

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file lnk -d evidence/ -o lnk.csv
juntei parse-file lnk -f suspicious.lnk -t jsonl | jq .
```

راجع [اختصارات LNK](../artifacts/lnk.md).

## `parse-file notepad-tabs` { #parse-file-notepad-tabs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file notepad-tabs <INPUT> [OPTIONS]

Read the files Windows 11 Notepad keeps its session in (LocalState\TabState and WindowState in its
package folder): each tab's file path, encoding, settings and text, with unsaved edits replayed, and
each window's tab order and position.

Input:
  -d, --directory <DIR>  Directory to search recursively for Notepad's TabState and WindowState folders
  -f, --file <FILE>      File path to one tab or WindowState file (the files of the same tab or window beside it are read too)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file notepad-tabs -d evidence/ -o notepad-tabs.csv
juntei parse-file notepad-tabs -f LocalState/TabState/a5fe7595-b7c3-4a7a-9c86-a14c41a5812d.bin -t jsonl
```

سجل واحد لكل علامة تبويب وسجل واحد لكل نسخة WindowState. تعرض علامة التبويب مسار ملفها المحفوظ وترميزه ونهايات أسطره، وإعداداتها، ونصها بعد إعادة تطبيق التعديلات غير المحفوظة التي يحتفظ بها Notepad بعد النص. وتعرض النافذة علامات تبويبها بالترتيب، وعلامة التبويب النشطة، وموضعها وحجمها. ويسرد الملخص كل علامة تبويب فيها نص غير محفوظ. انظر [علامات تبويب Notepad](../artifacts/notepad-tabs.md).

## `parse-file outlook` { #parse-file-outlook }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file outlook <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Outlook files (*.pst, *.ost, *.msg, *.oft)
  -f, --file <FILE>      File path to one PST, OST, MSG or OFT file (told apart by its contents, whatever its name)
      --code-page <CP>   Code page of text that isn't Unicode, for items that don't give theirs: the system's ANSI code page (932 for Japanese) [default: 1252]

Output:
  -o, --output <PATH>              Save every row: a directory of CSV tables, or a file (json, jsonl)
  -t, --output-type <TYPE>         Output type: csv (default), json, jsonl. Without -o, json and jsonl rows are written to stdout
      --properties                 Also write every property of the stores, folders, items, recipients and attachments (the Properties table)
      --extract-attachments <DIR>  Write each attachment's data once to DIR, named by its SHA-256 (attachments can be malware: never run them)
  -C, --clobber                    Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file outlook -d Users -o outlook-csv
juntei parse-file outlook -f mailbox.ost -t jsonl | jq 'select(.Table == "Items")'
juntei parse-file outlook -f invoice.msg -o msg-csv --properties --extract-attachments isolated-output/
```

الجداول هي الملفات المقروءة، ومجلداتها، وكل عنصر (مع العناصر المخفية في المجلدات والعناصر المضمّنة في
المرفقات)، والمستلمون، والمرفقات، وجهات الاتصال، وعناصر التقويم، والمهام، ومع `--properties` كل خاصية
كما خُزّنت. راجع [Outlook](../artifacts/outlook.md).

## `parse-file pca` { #parse-file-pca }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file pca <INPUT> [OPTIONS]

Read PcaAppLaunchDic.txt (each program's last launch) and PcaGeneralDb0.txt and PcaGeneralDb1.txt
(abnormal exits and other compatibility events) in C:\Windows\appcompat\pca.

Input:
  -d, --directory <DIR>  Directory to search recursively for PcaAppLaunchDic.txt and PcaGeneralDb<n>.txt
  -f, --file <FILE>      File path to one PCA log (PcaAppLaunchDic.txt or PcaGeneralDb<n>.txt)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file pca -d evidence/ -o pca.csv
juntei parse-file pca -f PcaAppLaunchDic.txt -t jsonl
```

سجل واحد لكل سطر من قاموس التشغيل (آخر تشغيل لكل برنامج) ومن قاعدتي البيانات العامتين (حالات الخروج
غير الطبيعي، وبرامج التشغيل المحظورة، والمثبّتات الفاشلة، واستدعاءات أدوات الحلّ)، مع وقته بتوقيت UTC كما
كُتب. راجع [سجلات مساعد توافق البرامج](../artifacts/pca.md).

## `parse-file powershell-history` { #parse-file-powershell-history }

```text
Usage: juntei parse-file powershell-history <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find PSReadLine history files (PSReadLine\*_history.txt)
  -f, --file <FILE>      Parse one history file, including a renamed copy

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  csv (default), json, jsonl
  -C, --clobber             Overwrite files when saving

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file powershell-history -d evidence/ -o powershell-history.csv
juntei parse-file powershell-history -f copied-history.txt -t jsonl
```

دون `-o`، حدد `-t` لكتابة السجلات إلى stdout؛ ودون الخيارين يعرض الأمر ملخصاً. يكتب `json` كائنات منفصلة منسقة للقراءة، ويكتب `jsonl` كائناً واحداً في كل سطر. لا يملك الأمر المستقل خيار `-Z`. انظر [سجل PowerShell](../artifacts/powershell-history.md) للترميز والتفسير.

## `parse-file powershell-transcript` { #parse-file-powershell-transcript }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file powershell-transcript <INPUT> [OPTIONS]

Read the transcripts that Start-Transcript and transcription policy write
(PowerShell_transcript.<computer>.<id>.<time>.txt): each session's header, commands, output and end.

Input:
  -d, --directory <DIR>  Directory to search recursively for PowerShell_transcript.*.txt
  -f, --file <FILE>      File path to one PowerShell transcript (any name)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file powershell-transcript -d evidence/ -o transcripts.csv
juntei parse-file powershell-transcript -f transcript-copy.txt -t jsonl
```

سجل واحد لكل بدء جلسة، وأمر (مع إخراجه)، وانتهاء جلسة، مع الأوقات التي كتبها PowerShell بالوقت المحلي للحاسوب. ولا يحمل الأمر وقتًا إلا مع ترويسات الاستدعاء. انظر [نصوص جلسات PowerShell](../artifacts/powershell-transcripts.md).

## `parse-file prefetch` { #parse-file-prefetch }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file prefetch <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for prefetch files (*.pf)
  -f, --file <FILE>      File path to one prefetch file

Records:
  -T, --timeline  One record per execution (the last 8 run times of every file), sorted by time

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. With -t and without -o, records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file prefetch -d evidence/ -o prefetch.csv
juntei parse-file prefetch -d evidence/ -T -o prefetch-timeline.csv
```

راجع [Prefetch](../artifacts/prefetch.md).

## `parse-file rdp-cache` { #parse-file-rdp-cache }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file rdp-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for RDP bitmap caches (Cache????.bin, bcache*.bmc)
  -f, --file <FILE>      File path to one RDP bitmap cache file

Output:
  -o, --output <FILE>       Save every tile's record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -x, --extract <DIR>       Save each cache file's tiles as BMP images (for RdpCacheStitcher) and a PNG collage, a folder per cache file
      --collage-only        With --extract, save only the collages
      --collage-width <N>   Tiles per row of the collages [default: 64]
  -C, --clobber             Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file rdp-cache -d evidence/ -o rdp-cache.csv --extract rdp-cache/
juntei parse-file rdp-cache -f Cache0000.bin --extract rdp-cache/ --collage-only
```

راجع [ذاكرة التخزين المؤقت لصور RDP النقطية](../artifacts/rdp-cache.md).

## `parse-file recycle-bin` { #parse-file-recycle-bin }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file recycle-bin <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Recycle Bin index files ($I files)
  -f, --file <FILE>      File path to one $I file

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file recycle-bin -d evidence/ -o recycle-bin.csv
juntei parse-file recycle-bin -f '$IABC123.docx' -t jsonl | jq .
```

راجع [سلة المحذوفات](../artifacts/recycle-bin.md).

## `parse-file remote-access` { #parse-file-remote-access }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file remote-access <INPUT> [OPTIONS]

Read connection_trace.txt, file_transfer_trace.txt and *.trace (AnyDesk), Connections_incoming.txt,
Connections.txt and TeamViewer*_Logfile.log (TeamViewer), SPLog.txt and FTCLog.txt (Splashtop),
the logs in a RustDesk folder, Atera's package logs (Packages\AgentPackage*\log.txt) and a
ScreenConnect client's user.config.

Input:
  -d, --directory <DIR>  Directory to search recursively for AnyDesk, TeamViewer, Splashtop, RustDesk, Atera and ScreenConnect logs
  -f, --file <FILE>      File path to one log (connection_trace.txt, ad_svc.trace, Connections_incoming.txt, TeamViewer15_Logfile.log, SPLog.txt…)
  -a, --all-lines        Include every log line, not only connections, sessions, addresses and file transfers

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file remote-access -d evidence/ -o remote-access-logs.csv
juntei parse-file remote-access -f "C:/ProgramData/AnyDesk/connection_trace.txt" -t jsonl
```

سجل واحد لكل اتصال، وطلب جلسة، ومعرّف أو عنوان بعيد، ومصادقة، وعملية نقل ملف، وأمر، ونهاية جلسة، ولكل
منها سطره كما كُتب، ووقته كما كُتب، والأساس الذي بُني عليه وقته بتوقيت UTC. راجع
[سجلات أدوات الوصول عن بُعد](../artifacts/remote-access-logs.md).

## `parse-file shell-history` { #parse-file-shell-history }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file shell-history <INPUT> [OPTIONS]

Read .bash_history, .sh_history (bash or ksh93), .zsh_history, .zhistory, fish_history (in
.local\share\fish), .python_history and .node_repl_history in user profiles and WSL home folders:
one row per command, with the time the shell wrote for it (bash time stamps, zsh EXTENDED_HISTORY,
fish).

Input:
  -d, --directory <DIR>  Directory to search recursively for history files in user profiles and WSL home folders
  -f, --file <FILE>      File path to one history file (another name is recognized by its content)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file shell-history -d evidence/ -o shell-history.csv
juntei parse-file shell-history -f copied/.zsh_history -t jsonl
```

سجل واحد لكل إدخال في سجل الأوامر، بترتيب الملف، مع المستخدم، وتوزيعة WSL، والوقت الذي كتبته الصدفة
للإدخال (الطوابع الزمنية في bash، و`EXTENDED_HISTORY` في zsh، وfish)، بتوقيت UTC. ومعظم الإدخالات لا وقت
لها. راجع [سجل أوامر صدفات Unix وREPL](../artifacts/shell-history.md).

## `parse-file scheduled-tasks` { #parse-file-scheduled-tasks }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file scheduled-tasks <INPUT> [OPTIONS]

Read the Task Scheduler's task definitions (the XML files in Windows\System32\Tasks), Task Scheduler 1.0's
.job files (Windows\Tasks) and exported task XML: one record per action, with the task's registration details,
principal, settings and triggers, and a .job file's last run time, exit code and status.

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows\System32\Tasks folders and Windows\Tasks\*.job files (or a copied Tasks folder)
  -f, --file <FILE>      File path to one task file, .job file or exported task XML

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file scheduled-tasks -d evidence/ -o scheduled-tasks.csv
juntei parse-file scheduled-tasks -f exported-task.xml -t jsonl
juntei parse-file scheduled-tasks -f At1.job -t json
```

سجل واحد لكل إجراء من إجراءات كل مهمة (وسجل واحد للمهمة التي لا إجراءات لها)، مع الأمر أو معالج COM،
والحساب الذي يعمل به، والمشغّلات مكتوبةً بالكلمات، وكل إعداد، وتفاصيل التسجيل. وتملأ ملفات `.job` الخاصة بـ
Task Scheduler 1.0 ‏(`Windows\Tasks\*.job`) الأعمدة نفسها، وتضيف وقت آخر تشغيل (بالتوقيت المحلي) ورمز الخروج
والحالة؛ لكنها لا تسجّل أي حساب. وتبقى الأوقات كما كُتبت، مع أساس منطقتها الزمنية. ويسرد الملخص الأوامر التي
تشغّلها المهام الموجودة خارج `\Microsoft\`. راجع [ملفات المهام المجدولة](../artifacts/scheduled-tasks.md).

## `parse-file thumbcache` { #parse-file-thumbcache }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file thumbcache <INPUT> [OPTIONS]

Read Explorer's thumbnail caches (thumbcache_16.db to thumbcache_2560.db, thumbcache_sr.db, thumbcache_wide.db,
thumbcache_exif.db, thumbcache_wide_alternate.db, thumbcache_custom_stream.db) and thumbcache_idx.db from
Windows Vista to Windows 11: one row per cached entry with its cache ID, image type, size, SHA-256 and checksum
results. Windows Search keeps the same cache ID for each indexed file (System.ThumbnailCacheId).

Input:
  -d, --directory <DIR>  Directory to search recursively for thumbnail caches (thumbcache_*.db)
  -f, --file <FILE>      File path to one thumbnail cache file or thumbcache_idx.db (a cache file is read with the thumbcache_idx.db beside it)

Output:
  -o, --output <FILE>       Save every entry's record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -x, --extract <DIR>       Save each cached image as Windows stored it (BMP, JPEG or PNG), a folder per cache file
  -C, --clobber             Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file thumbcache -d evidence/ -o thumbcache.csv --extract thumbnails/
juntei parse-file thumbcache -f Explorer/thumbcache_256.db -t jsonl
```

سجل واحد لكل صورة مصغّرة مخزنة مؤقتًا، مع معرّف تخزينها المؤقت، ومعرّفها، ونوع الصورة وحجمها، وتجزئة SHA-256،
وما إذا كانت المجاميع الاختبارية التي كتبها Windows متطابقة، ومن `thumbcache_idx.db` ذاكرات التخزين المؤقت التي
تحتفظ بمعرّف التخزين المؤقت نفسه. ويحفظ `--extract` كل صورة كما خزّنها Windows، في مجلد لكل ملف ذاكرة تخزين
مؤقت. ومعرّف التخزين المؤقت هو `System.ThumbnailCacheId` في Windows Search، الذي يربط الصورة المصغّرة بمسار
ملفها. راجع [ذاكرة التخزين المؤقت للصور المصغّرة](../artifacts/thumbcache.md).

## `parse-file web-access-logs` { #parse-file-web-access-logs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file web-access-logs <INPUT> -o <DIR> [OPTIONS]

Read the access logs of Apache httpd (including XAMPP), Nginx and Apache Tomcat in the Common and
Combined Log Formats, with or without a virtual host and extra fields, plain or gzip-compressed: one
request per line with its time in UTC and the logged UTC offset, in the request model of parse-file iis.

Input:
  -d, --directory <DIR>  Directory to search recursively for access logs (recognized by their content)
  -f, --file <FILE>      File path to one access log (plain text or gzip)
      --computer <NAME>  Computer name for the Comp column

Output:
  -o, --output <DIR>        Directory to save WebAccessLogs-Requests and WebAccessLogs-SigmaAlerts in
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl
  -C, --clobber             Replace existing result tables

Sigma:
      --sigma               Scan the requests with the bundled webserver Sigma rules that are not IIS-only
      --sigma-rules <PATH>  Also load webserver rules from a YAML file or directory (enables the scan)
      --rule-notices        Print source credits and license texts for the bundled rules

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file web-access-logs -d evidence/ -o web-logs --sigma
juntei parse-file web-access-logs -f access.log.2.gz -o web-logs -t jsonl
```

صف واحد لكل طلب بتنسيقَي Common Log Format وCombined Log Format، مع مضيف افتراضي وحقول إضافية أو دونهما،
نصًا عاديًا أو مضغوطًا بـ gzip، بأعمدة الطلبات في `parse-file iis`: الوقت بتوقيت UTC مع الإزاحة المسجلة، والعميل،
والطلب مقسّمًا إلى الطريقة والمسار والاستعلام، والحالة، والحجم، والمستخدم، ووكيل المستخدم، والمُحيل (Referer).
وتُفك تسلسلات الهروب، ويحتفظ `Raw` بالسطر كما سُجّل. وتحتفظ الأسطر التي ليست أسطر سجل وصول بصفّها مع السبب في
`Problems`. ويتعرّف إدخال المجلد على السجلات من محتواها. ويفحص `--sigma` الطلبات بقواعد خوادم الويب المضمّنة
الـ 21 غير المقتصرة على IIS. راجع [سجلات الوصول إلى الويب](../artifacts/web-access-logs.md).

## `parse-file wmi-repository` { #parse-file-wmi-repository }

[مستودع WMI](../artifacts/wmi-repository.md) · مساحات الأسماء والفئات والمثيلات والروابط بين مرشحات الأحداث ومستهلكيها

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file wmi-repository <INPUT> [OPTIONS]

Read offline WMI repository files together. Keep OBJECTS.DATA, INDEX.BTR and MAPPING1.MAP to
MAPPING3.MAP in the same directory. Each binding links to its filter and consumer by record ID
when both can be identified. A subscription record does not establish execution.

Input:
  -d, --directory <DIR>  Directory to search recursively for WMI repositories
  -f, --file <FILE>      One OBJECTS.DATA file beside its index and mapping files
      --computer <NAME>  Attribute these repositories to a known computer

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, write the records to stdout
  -C, --clobber             Overwrite the output file

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file wmi-repository -d evidence/ -o wmi.csv
juntei parse-file wmi-repository -f Repository/OBJECTS.DATA --computer LAB01 -o wmi.jsonl -t jsonl
```
