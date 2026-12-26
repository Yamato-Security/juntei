# سجلات جدار حماية Windows { #windows-firewall-logs }

## ما الذي يسجله السجل { #what-the-log-records }

عندما يكون التسجيل مفعّلًا، يكتب جدار حماية Windows سجلًا نصيًا: سطرًا واحدًا لكل اتصال سمح به أو حزمة
أسقطها. ويذكر كل سطر البروتوكول، وعنوانَي المصدر والوجهة ومنفذيهما، والاتجاه، وحجم الحزمة، وتفاصيل TCP
أو ICMP. وتضيف إصدارات Windows 11 الحديثة معرّف العملية التي تملك المقبس (socket). والسجل مستقل عن سجلات
أحداث Security وSysmon، لذا يمكنه أن يُظهر نشاط الشبكة على حاسوب كانت فيه تلك السجلات معطّلة أو مُسحت
أو لم تُجمع قط.

يبدأ السجل بترويسة على نمط W3C، ويسمّي السطر `#Fields` حقول كل سطر يليه:

```text
#Version: 1.5
#Software: Microsoft Windows Firewall
#Time Format: Local
#Fields: date time action protocol src-ip dst-ip src-port dst-port size tcpflags tcpsyn tcpack tcpwin icmptype icmpcode info path pid

2026-12-26 22:59:39 ALLOW TCP 192.0.2.8 192.0.2.10 50438 5985 0 - 0 0 0 - - - RECEIVE 4
2026-12-26 22:59:47 INFO-EVENTS-LOST - - - - - - - - - - - - 495 -
```

ويكتب Windows Vista حتى Windows 10 القائمة نفسها دون `pid`. ويقرأ Juntei كل سطر وفق سطر
`#Fields` الذي يسبقه، لذا يقرأ التخطيطين كليهما، وقائمة حقول بترتيب آخر، والحقول التي لا يكتبها Windows.

- **`ALLOW`**: سمح جدار الحماية باتصال. ويسجله Windows مرة واحدة عند إنشاء الاتصال، لا لكل حزمة.
  و`SEND` اتصال صادر، و`RECEIVE` اتصال وارد.
- **`DROP`**: أسقط جدار الحماية حزمة، مثل محاولة اتصال واردة حظرتها قاعدة.
- **`INFO-EVENTS-LOST`**: لم يتمكن Windows من كتابة كل الأسطر. و`Info` هو عدد الأسطر المفقودة.

<span class="evidence-strength">أفضل استنتاج:</span> سمح جدار حماية الحاسوب باتصال بين هذه العناوين
والمنافذ، أو أسقط حزمة، في الوقت المسجل. ولا يذكر السجل ما إذا كان الاتصال قد نجح بعد ذلك، ولا المستخدم
الذي يقف وراءه، ولا ما أُرسل.

## الموقع والجمع { #location-and-collection }

```text
C:\Windows\System32\LogFiles\Firewall\pfirewall.log
C:\Windows\System32\LogFiles\Firewall\pfirewall.log.old
```

التسجيل معطّل افتراضيًا. ويُضبط لكل ملف تعريف (Domain وPrivate وPublic)، وبشكل منفصل للاتصالات المسموح
بها وللحزم المُسقَطة، ولا يكتب الأسطر إلا ملف التعريف الذي يكون جدار حمايته مفعّلًا. ويمكن لمسؤول أو لنهج
المجموعة تعيين مسار واسم ملف آخرين، ويمكن أن يكون لكل ملف تعريف سجله الخاص. وعندما يبلغ السجل حجمه الأقصى
(4,096 KB افتراضيًا، و32,767 KB على الأكثر)، يعيد Windows تسميته إلى `pfirewall.log.old`، فيحل محل
ملف `.old` السابق، ثم يبدأ سجلًا جديدًا. وقد يملأ حاسوب كثيف النشاط الملفين كليهما في ساعات.

توجد الإعدادات في الخلية `SYSTEM`، تحت
`ControlSet00n\Services\SharedAccess\Parameters\FirewallPolicy\<profile>\Logging`
(`LogFilePath` و`LogFileSize` و`LogDroppedPackets` و`LogSuccessfulConnections`؛ وملفات التعريف هي
`DomainProfile`، و`StandardProfile` لملف Private، و`PublicProfile`)، ويكتبها نهج المجموعة تحت
`SOFTWARE\Policies\Microsoft\WindowsFirewall\<profile>\Logging`. افحصها لتعرف ما إذا كان غياب السجل، أو
غياب الاتصالات المسموح بها، يعني أن التسجيل كان معطّلًا. وعلى حاسوب قيد التشغيل، يعرضها
`Get-NetFirewallProfile`.

اجمع المجلد `Firewall` وأي سجل في مسار تذكره الإعدادات. ويقرأ إدخال المجلد و`auto-parse` كل
`pfirewall.log` و`pfirewall.log.old`، وأي ملف `.log` أو `.old` آخر يبدأ بترويسة جدار الحماية
(`#Software: Microsoft Windows Firewall`)، مثل `domainfw.log` في مسار حدده نهج.

## تحذيرات للمحلل { #analyst-cautions }

- **الأوقات محلية.** يكتب Windows الوقت المحلي للحاسوب دون إزاحة، وتذكر الترويسة
  `#Time Format: Local`. وتكون قيمة `TimeZone` هي `Local`، أو `UTC` عندما تذكر الترويسة ذلك، أو
  `Unknown` عندما لا تذكر الترويسة شيئًا أو لا تكون للسجل ترويسة. ويحتفظ Juntei بالوقت كما كُتب. اعرف المنطقة
  الزمنية للحاسوب باستخدام `parse-registry system-info`، ومرّر إزاحتها إلى `super-timeline` باستخدام
  `--assume-offset`. وإذا امتد السجل عبر الانتقال إلى التوقيت الصيفي أو منه، فستكون الإزاحة الواحدة خاطئة
  لجزء من السجل.
- **لا يُسجَّل إلا ما ضُبط تسجيله.** دون تسجيل الحزم المُسقَطة لا توجد أسطر `DROP`، ودون تسجيل الاتصالات
  المسموح بها لا توجد أسطر `ALLOW`. ولا يسجل ملف التعريف المعطّل جدار حمايته أي شيء. وفي اختبارات على
  Windows 11، لم تترك محاولات الاتصال بمنفذ لا يستمع عليه أي برنامج أي سطر على الإطلاق، بينما سُجّلت محاولات
  الاتصال بمنفذ يستمع عليه برنامج وحظرته قاعدة على أنها `DROP`. وقد يترك فحص المنافذ أسطرًا أقل بكثير من
  الحزم التي أرسلها.
- **سطر `ALLOW` ليس جلسة ناجحة.** سمح جدار الحماية بإنشاء الاتصال. وقد تظل الخدمة ترفضه، ولا يحتوي السجل
  على مدة الجلسة ولا على البايتات المرسلة. و`Size` هو حجم الحزمة المُسقَطة؛ ويكتب Windows القيمة 0
  للاتصالات المسموح بها.
- **الاتجاه من منظور الحاسوب.** في `SEND` يكون المصدر هو الحاسوب نفسه؛ وفي `RECEIVE` تكون الوجهة هي
  الحاسوب. وقد يظهر الحاسوب الذي له عدة عناوين تحت كل منها.
- **معرّف العملية يحدد عملية، لا برنامجًا ولا مستخدمًا.** لا يوجد `ProcessID` إلا في السجلات التي تحتوي على
  الحقل `pid`. ويُعاد استخدام معرّفات العمليات، لذا طابقها مع أحداث إنشاء العمليات من الوقت نفسه
  (Security 4688 أو Sysmon 1). ومعرّف العملية 4 هو العملية System: ويُسجَّل به خادم SMB في النواة،
  وHTTP.sys (الذي يخدم WinRM وIIS)، وICMP.
- **قد تأتي الأسطر بغير ترتيبها وقد تُفقد.** يكتب Windows السجل على دفعات. ويحمل سطر `INFO-EVENTS-LOST`
  الوقت الذي كتبه فيه Windows، وقد يكون لاحقًا لأوقات الأسطر التي تليه، أما الأسطر المفقودة فقد ضاعت.
- **يمكن تغيير السجل.** فهو ملف نصي: يستطيع أي شخص يملك صلاحيات المسؤول إيقاف التسجيل أو تغيير السجل أو
  حذفه. والفجوة ليست دليلًا على العبث، لكن افحص الإعدادات، و`$MFT` ودفتر يومية USN بحثًا عن آثار الملفات.

## التحليل باستخدام Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file firewall <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find Windows Firewall logs
  -f, --file <FILE>      Parse one log

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file firewall -d evidence/ -o firewall.csv
juntei parse-file firewall -d evidence/ -t jsonl | jq 'select(.Action == "DROP")'
juntei parse-file firewall -f Windows/System32/LogFiles/Firewall/pfirewall.log
```

CSV هو تنسيق الملف الافتراضي. باستخدام `-t csv` أو `-t json` أو `-t jsonl` دون `-o`، تُكتب السجلات
إلى stdout. وعند غياب الخيارين، يُعرض ملخص فقط: ملفات السجل وإصدارات ترويساتها، والسجلات حسب الإجراء
والاتجاه، وأول وقت وآخر وقت كما كُتبا، والأسطر التي تعذّر على Windows تسجيلها، ومصادر الحزم المُسقَطة،
والاتصالات الواردة المسموح بها حسب البروتوكول والمنفذ المحلي. أضف `-C` لاستبدال ناتج موجود. ولا يُكتب
الإخراج أبدًا فوق أحد ملفات الإدخال، حتى مع `-C`.

يكتب Juntei سجلًا واحدًا لكل سطر، ملفًا تلو الآخر بترتيب المسار، ويقرأ كل ملف سطرًا سطرًا. ومع `-f`، يُقرأ
الملف أيًا كان اسمه إذا بدأ بترويسة جدار الحماية. أما السجل الذي فُقدت ترويسته، لأن بداية الملف قُطعت مثلًا،
فلا يُقرأ إلا تحت الاسمين اللذين يستخدمهما Windows (`pfirewall.log` و`pfirewall.log.old`)، وبترتيب حقول
Windows، ويذكر `Problems` ذلك. ولا يوقف التلف التشغيل: فالسطر المبتور، أو الذي يحمل قيمًا بعد حقله الأخير،
أو قيمة لا تناسب حقلها، أو بايتات NUL، أو الذي يزيد طوله على 8,192 بايت، يُحتفظ منه بما أمكن قراءته،
ويذكر `Problems` ما كان خاطئًا.

## حقول الإخراج { #output-fields }

| الحقل | التفسير |
|---|---|
| `Time` | قيمتا `date` و`time` في السطر كما كُتبتا (`YYYY-MM-DD HH:MM:SS`)، أو مع `Z` عندما تذكر الترويسة أن السجل بتوقيت UTC. فارغ عندما لا يحمل السطر تاريخًا أو وقتًا صالحًا. |
| `TimeZone` | `Local` أو `UTC` أو `Unknown`، من السطر `#Time Format` في السجل. راجع التحذيرات أعلاه. |
| `Action` | `ALLOW` أو `DROP` أو `INFO-EVENTS-LOST`. ويُحتفظ بأي إجراء آخر كما كُتب. |
| `Protocol` | `TCP` أو `UDP` أو `ICMP` (وICMPv6 أيضًا) أو رقم بروتوكول، مثل `2` لـ IGMP. |
| `SourceIP`، `SourcePort` | المكان الذي جاء منه الاتصال أو الحزمة. |
| `DestinationIP`، `DestinationPort` | المكان الذي ذهب إليه. |
| `Direction` | الحقل `path`: `SEND` (صادر)، أو `RECEIVE` (وارد)، أو `FORWARD`، أو `UNKNOWN`. |
| `ProcessID` | العملية التي تملك المقبس (`pid`، في إصدارات Windows 11 الحديثة فقط). |
| `Size` | حجم الحزمة بالبايت. 0 للاتصالات المسموح بها. |
| `TcpFlags` | علامات حزمة TCP المُسقَطة: `A` (ACK)، و`F` (FIN)، و`P` (PSH)، و`R` (RST)، و`S` (SYN)، و`U` (URG). |
| `TcpSyn`، `TcpAck` | رقما التسلسل (sequence) والإقرار (acknowledgment) في TCP. |
| `TcpWin` | حجم نافذة TCP. |
| `IcmpType`، `IcmpCode` | نوع حزمة ICMP ورمزها. |
| `Info` | في `INFO-EVENTS-LOST`، عدد الأسطر المفقودة. |
| `Details` | الحقول التي لا يكتبها Windows، والقيم الواقعة بعد الحقل الأخير (`Extra1` و`Extra2` وهكذا)، في صورة أزواج `name: value`. |
| `SourceFile` | السجل، نسبةً إلى مجلد الإدخال. |
| `Line` | رقم السطر في السجل. |
| `Problems` | سطر مبتور أو تالف، أو قيمة لا تناسب حقلها، أو سجل بلا ترويسة، أو ترويسة بلا تنسيق وقت. لا تُخفِها. |

كل `-` في السجل قيمة فارغة. وتحتفظ JSON وJSONL بالحقول نفسها: `Line` رقم، و`Details` كائن،
و`Problems` قائمة، والقيم الفارغة `null`. ولا يذكر السجل اسم حاسوب ولا مستخدم: فالحاسوب هو الذي كان السجل
على قرصه.

## سلوك الجدول الزمني { #timeline-behavior }

يحفظ `auto-parse` السجلات بوصفها `NetworkActivity/FirewallLogs.csv` (أو `.json`/`.jsonl`) ويضيفها
إلى الجدول الزمني المدمج `-j`. ومع `-Z`، تُعرض أوقات UTC بتلك الإزاحة؛ وتبقى الأوقات المحلية والأوقات
المجهولة المنطقة الزمنية كما هي. وينشئ `super-timeline` حدثًا واحدًا من `Time` في كل سطر:
`Windows Firewall allowed outbound connection`، أو `Windows Firewall allowed inbound connection`، أو
`Windows Firewall dropped inbound packet`، أو `Windows Firewall dropped outbound packet`، أو
`Windows Firewall could not log every event`، مع `TCP 192.0.2.8:50438 -> 192.0.2.10:5985` بوصفه
المسار (وعنوان IPv6 بين قوسين معقوفين). ولا يصبح الوقت المحلي حدثًا إلا مع `--assume-offset`.

يُضمَّن كل سطر. فلا يحتفظ Windows إلا بملفين على الأكثر، حجم كل منهما 32 MB على الأكثر، أي بضع مئات
الآلاف من الأسطر في كل منهما، وعمليات الفحص المحظورة والاتصالات غير المتوقعة هي ما يبحث عنه المحقق في
الجدول الزمني.

## استراتيجية التحقيق { #investigation-strategy }

1. اقرأ الملخص: تكشف مصادر الحزم المُسقَطة والاتصالات الواردة المسموح بها حسب المنفذ المحلي عمليات الفحص
   والخدمات المكشوفة بنظرة واحدة.
2. ابحث عن اتصالات واردة بمنافذ الوصول عن بُعد (RDP 3389، وSMB 445، وWinRM 5985 و5986، وSSH 22)
   من عناوين غير متوقعة، وعن اتصالات صادرة إلى عناوين غير مألوفة، لا سيما من معرّف عملية يطابق عملية مريبة.
3. افحص إعدادات التسجيل وأسطر `INFO-EVENTS-LOST` قبل أن تستنتج أن اتصالًا ما لم يحدث.
4. حوّل الأوقات بإزاحة الحاسوب، ثم قارنها بأحداث تسجيل الدخول (Security 4624 بنوع تسجيل الدخول 3 أو 10)،
   وأحداث إنشاء العمليات، واستخدام الشبكة في [SRUM](srum.md)، وسجلات الحاسوب البعيد. وحيثما كان تدقيق
   Filtering Platform Connection مفعّلًا، تسجل أحداث Security ‏5156 (مسموح) و5157 (محظور) القرارات
   نفسها مع مسار البرنامج.

## الإصدارات المختبرة { #tested-versions }

تستخدم الاختبارات سجلات كتبها Windows 11 الإصدار 26H2 (البنية 26300) على جهاز افتراضي في مختبر، فيها
حركة TCP وUDP وICMP مسموح بها ومُسقَطة عبر IPv4 وIPv6، وتدوير إلى `pfirewall.log.old`، وحشو NUL كتبه
Windows بعد الترويسة، وسطر `INFO-EVENTS-LOST` حقيقي. واستُبدلت العناوين بعناوين مخصصة للتوثيق. ويغطي
سجل الاختبار العام في Plaso والسجلات الاصطناعية التخطيط ذا الحقول الـ 17 في Windows Vista حتى Windows 10،
وتغطي السجلات الاصطناعية أيضًا السجلات في مسار آخر، والترويسات المكررة، وترتيبات الحقول وتنسيقات الوقت
الأخرى، والترويسات المفقودة، والأسطر التالفة. ويعطي Juntei القيم التي يتوقعها اختبار plaso نفسه، ويعطي قارئ
منفصل مكتوب بلغة Python القيمة نفسها في كل حقل من كل سطر. راجع
[التحقق من المحللات](../resources/validation.md#windows-firewall-logs).

## مزيد من التفاصيل { #further-details }

- [إعدادات الأمان](security-settings.md): ما إذا كانت ملفات تعريف جدار الحماية مفعّلة
- [معلومات النظام](system-info.md): المنطقة الزمنية للحاسوب، من أجل `--assume-offset`
- [SRUM](srum.md): استخدام الشبكة حسب التطبيق
- [Microsoft: تكوين تسجيل جدار حماية Windows](https://learn.microsoft.com/en-us/windows/security/threat-protection/windows-firewall/configure-the-windows-firewall-log)
- [Microsoft: Set-NetFirewallProfile](https://learn.microsoft.com/en-us/powershell/module/netsecurity/set-netfirewallprofile)
- [محلل جدار حماية Windows في plaso](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/winfirewall.py)
