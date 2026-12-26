# سجلات الوصول إلى الويب { #web-access-logs }

## ما الذي تسجله السجلات { #what-the-logs-record }

يكتب Apache httpd وNginx وApache Tomcat سطرًا واحدًا لكل طلب في سجلات الوصول الخاصة بها. وعلى Windows تُثبَّت
هذه الخوادم مع XAMPP أو WampServer، أو من إصدارات Apache Lounge وnginx.org، أو ضمن تطبيقات Java التي تضم
Tomcat. وتُبقي معظم عمليات التثبيت على التنسيقات الافتراضية، وكلها صيغ من Common Log Format:

```text
203.0.113.10 - analyst [26/Dec/2026:23:06:35 +0900] "GET /private/ HTTP/1.1" 200 42
host ident user [time] "request line" status bytes
```

- **Common** ‏(`common` في Apache وTomcat): عنوان العميل، والحقل ident (وهو `-` في أغلب الأحيان)، ومستخدم
  مصادقة HTTP، والوقت مع إزاحة UTC الخاصة بالخادم، وسطر الطلب، والحالة، وحجم متن الاستجابة.
- **Combined** ‏(`combined` في الخوادم الثلاثة): الحقول نفسها، ثم الترويستان `Referer` و`User-Agent` بين علامات
  اقتباس.
- **المضيف الافتراضي (virtual host)**: يضع `vhost_common` في Apache و`vhost_combined` في Debian اسم الموقع، أو
  `name:port`، في بداية السطر.
- **الحقول الإضافية**: كل ما يضيفه تنسيق مخصص بعد هذه الحقول، مثل الوقت المستغرق، وأعداد البايتات في mod_logio،
  والعنوان المُمرَّر (`"$http_x_forwarded_for"`) الذي يضيفه التنسيق `main` في ملف `nginx.conf` الخاص بـ Nginx
  على Windows.

<span class="evidence-strength">أفضل استنتاج:</span> أرسل عميل من العنوان المسجل سطر الطلب المسجل إلى الخادم في
الوقت المسجل، وردّ الخادم بالحالة والحجم المسجلين. ولا يُظهر السجل متن الطلب ولا ما فعله التطبيق به.

## الموقع والجمع { #location-and-collection }

```text
C:\xampp\apache\logs\access.log
C:\xampp\tomcat\logs\localhost_access_log.<date>.txt
C:\wamp64\logs\access.log
C:\Apache24\logs\access.log
C:\Program Files\Apache Software Foundation\Apache2.4\logs\access.log
C:\nginx-<version>\logs\access.log
C:\Program Files\Apache Software Foundation\Tomcat <version>\logs\localhost_access_log.<date>.txt
```

كثيرًا ما ينقل المسؤولون السجلات إلى محرك أقراص آخر أو يسمّونها باسم الموقع، لذا يتعرّف Juntei على سجلات الوصول
من محتواها. ويقرأ إدخال المجلد و`auto-parse` أول 16 KiB من كل ملف يبدو اسمه اسم سجل: ملف `.log` ونسخه المدوّرة
(`access.log.1`، `access.log.2.gz`)، أو ملف يتضمن اسمه `access` وليس له امتداد، أو له امتداد `.txt`، أو رقم
تدوير أو تاريخ (`access_log`، `ssl_access_log-20261226`، `localhost_access_log.2026-12-26.txt`). ويُقرأ الملف
عندما يكون سطر واحد على الأقل من أسطره الـ 16 الأولى سطرَ سجل وصول، ويكون نصفها على الأقل كذلك، فتُترك سجلات
الأخطاء وسجلات IIS وملفات `.log` الأخرى دون قراءة. وتُقرأ النسخ المضغوطة بـ gzip بالطريقة نفسها. استخدم `-f`
لسجل يحمل أي اسم آخر.

ويُستنتج الخادم من اسم الملف (`nginx_access.log`، `tomcat_access.log`، و`<prefix>_access_log.<date>.txt` في
Tomcat) أو من أقرب مجلد يسمّي خادمًا بين المجلدات الأربعة التي تعلوه (`xampp\apache`، `Apache24`، `nginx-1.30.6`،
`Tomcat 10.1`، `apache-tomcat-10.1.63`، `wamp64`، `/var/log/nginx`، `/var/log/httpd`). ويظل السجل الذي يحمل
اسمًا آخر في مجلد آخر مقروءًا، مع `Server` فارغ.

اجمع مجلد `logs` بأكمله، بما فيه النسخ المدوّرة والمضغوطة. وينسخ التجهيز المؤقت لصور الأقراص الملفاتِ التي يتضمن
اسمها `access` من مجلدات الخوادم، وأي ملف آخر يحمل أحد الأسماء المذكورة أعلاه وتكون بدايته سجل وصول.

يفحص Juntei أيضًا ملفات السجل المدوّرة المؤرخة مثل `access.log-20261226.gz`. إذا ملأ الطلب الأول العينة كلها، يفحص بدايته ثم يتحقق من السجل كاملًا أثناء التحليل.

## تحذيرات للمحلل { #analyst-cautions }

- **عنوان العميل هو عنوان الاتصال.** فخلف وكيل عكسي (reverse proxy) أو موازن أحمال يكون عنوانَ الوكيل، ما لم
  يُضبط الخادم لتسجيل العنوان المُمرَّر (mod_remoteip، أو وحدة realip في Nginx، أو `RemoteIpValve` في Tomcat).
  ويأتي العنوان المُمرَّر من ترويسة يستطيع أي عميل إرسالها.
- **الأوقات أوقات الطلبات، لا أوقات الكتابة.** يسجّل Apache وTomcat وقت وصول الطلب، ويسجّل Nginx وقت انتهائه.
  ويُكتب كل سطر عند انتهاء الطلب، لذا قد يأتي طلب بطيء بعد طلبات لاحقة رغم أن وقته أسبق. رتّب حسب `Timestamp`
  لا حسب ترتيب الأسطر عند بناء تسلسل الأحداث.
- **اسم المستخدم هو ما أرسله العميل.** `User` هو مستخدم مصادقة HTTP. ومع الحالة `401` يكون الاسم الذي جرّبه
  العميل، لا حسابًا جرى التحقق منه.
- **لا يحتوي السجل على متون الطلبات.** فطلب POST إلى صدفة ويب (web shell) لا يُظهر سوى مساره واستعلامه. ابحث عن
  الملفات نفسها وعن العمليات التي أنشأها حساب الخادم.
- **تصف الحالة والحجم الاستجابة.** فالحالة `404` أو `400` تعني أن الهجوم لم يصل إلى صفحة، لا أن شيئًا لم يحدث.
  و`BytesSent` هو حجم المتن في `common` و`combined` (و`-` إن لم يكن هناك متن)، والحجم مع الترويسات عندما يسجّل
  التنسيق `%O`.
- **تُفك تسلسلات الهروب.** تكتب الخوادم علامات الاقتباس والشرطات المائلة العكسية والبايتات التي ليست من أحرف ASCII
  القابلة للطباعة في صورة تسلسلات هروب (escapes): يكتب Apache ‏`\"` و`\\` و`\xhh`، ويكتب Nginx ‏`\xHH` (و`\x22`
  لعلامة الاقتباس)، ويكتب Tomcat ‏`\"` و`\\` و`\uXXXX`. ويفكها Juntei: فالبايتات المهرَّبة التي تشكّل UTF-8 تصبح
  أحرفًا، وتُكتب أحرف التحكم والبايتات التي ليست UTF-8 بالصيغة `\xhh`. ولهذا قد تكون `\x41` في قيمةٍ نصًا أرسله
  العميل أو بايتًا مفكوكًا. ويحتفظ `Raw` بالسطر كما سُجّل.
- **أسطر الطلبات الثنائية ليست HTTP.** فسطر طلب مثل `\x16\x03\x01...` هو مصافحة TLS أُرسلت إلى منفذ HTTP عادي:
  من أداة فحص أو من عميل ضُبط على نحو خاطئ.
- **يأتي اسم الخادم من أسماء الملفات والمجلدات.** وهو يحدد قواعد Sigma الخاصة بالخوادم التي تنطبق. تحقّق من
  `Server` في السجلات التي أُعيدت تسميتها أو نُقلت.

## التحليل باستخدام Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file web-access-logs <INPUT> -o <DIR> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find access logs
  -f, --file <FILE>      Parse one access log (plain text or gzip)
      --computer <NAME>  Computer name for the Comp column

Output:
  -o, --output <DIR>        Save the result tables
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Replace existing result tables

Sigma:
      --sigma               Scan the requests with the bundled webserver rules
      --sigma-rules <PATH>  Also load webserver rules
      --rule-notices        Print the bundled rules' credits and licenses
```

```bash
juntei parse-file web-access-logs -d evidence/ -o web-logs --sigma
juntei parse-file web-access-logs -f access.log.2.gz -o web-logs -t jsonl
juntei parse-file web-access-logs -d C/nginx/logs -o web-logs --sigma-rules local-rules
```

يكتب Juntei الجدول `WebAccessLogs-Requests`، ومع `--sigma` أو `--sigma-rules` الجدول `WebAccessLogs-SigmaAlerts` أيضًا،
في مجلد الإخراج، بتنسيق CSV افتراضيًا أو JSON أو JSONL مع `-t`. أضف `-C` لاستبدال الجداول الموجودة. ولا يُكتب
الإخراج أبدًا فوق أحد ملفات الإدخال، حتى مع `-C`. ويَعدّ الملخص السجلات حسب الخادم، والطلبات، والأسطر التي ليست
أسطر سجل وصول، ومع الفحص يَعدّ القواعد ومطابقاتها.

ويصبح كل سطر صفًا واحدًا، ملفًا بعد ملف بترتيب المسارات وسطرًا بعد سطر. وتحدد الأسطر الـ 64 الأولى من الملف ما
إذا كانت أسطره تبدأ بمضيف افتراضي عندما لا يكفي السطر وحده لمعرفة ذلك، كأن يكون كلٌّ من الموقع والعميل اسمَ
مضيف. ويحتفظ السطر الذي ليس سطر سجل وصول بصفّه، مع وقت فارغ و`Raw` والسبب في `Problems`. أما الأسطر التي تُقرأ
مع مشكلة، مثل طلب فيه علامات اقتباس لم يهرّبها الخادم أو وكيل مستخدم بلا علامة الاقتباس الختامية، فتحتفظ بما
قُرئ وتذكر ما كان خاطئًا. ويُبلَّغ عن الأسطر الأطول من 1 MiB ولا تُقرأ. ويحتفظ ملف gzip التالف بالأسطر التي تسبق
موضع التلف، وينتهي التشغيل بخطأ.

## قواعد Sigma { #sigma-rules }

يفحص `--sigma` كل طلب باستخدام [قواعد خوادم الويب](https://github.com/Yamato-Security/iis-sigma-rules) المضمّنة
غير المقتصرة على IIS: القواعد التي لا تحمل `service`، أو التي تكون خدمتها `apache` أو `nginx` أو `tomcat` لسجلٍّ
من ذلك الخادم. وتنطبق 21 قاعدة من القواعد المضمّنة (20 قاعدة اكتشاف وقاعدة ارتباط واحدة): قواعد خوادم الويب
العامة من SigmaHQ (حقن SQL، والبرمجة النصية عبر المواقع، وحقن القوالب، واجتياز المسارات، وحمولات Java وJNDI،
وسلاسل أصداف الويب وReGeorg، ومسارات Windows، واستكشاف الشيفرة المصدرية والأسماء القصيرة، ووكلاء المستخدم لأدوات
الاستطلاع، ونقطة نهاية F5 iControl) وقواعد المسارات المجتمعية NemesIIS وIIS2Bleed. أما القواعد الخاصة بخدمة IIS،
مثل قواعد Yamato Security لاجتياز المسارات والتصفح القسري وتخمين كلمات المرور في IIS، فتُستبعد. وتقرأ ثلاث قواعد
الحقل `sc-win32-status` الذي لا تحتويه سجلات الوصول، لذا لا تطابق هنا أبدًا، ولا تنطلق أبدًا قاعدة ارتباط
IIS2Bleed المبنية على إحداها.

ويُطابَق كل طلب بأسماء حقول IIS W3C التي تستخدمها القواعد: `c-ip` و`cs-username` و`cs-method` و`cs-uri-stem`
و`cs-uri-query` و`cs-version` و`sc-status` و`sc-bytes`. وتضيف الأسطر التي تحمل مضيفًا افتراضيًا الحقلين
`s-sitename` و`s-port`؛ وتضيف أسطر combined الحقلين `cs(Referer)` و`cs(User-Agent)`. والقيمة `-` المسجلة قيمة
null؛ أما الحقل الذي لا يتضمنه التنسيق فيكون مفقودًا (missing). وتُضاف طرق عرض URI المفكوكة الترميز التي يوفرها
`parse-file iis`، فترى القواعد القيم نفسها للطلب نفسه في أي من السجلين. ويضيف `--sigma-rules` قواعدك وقواعد
الارتباط الخاصة بك؛ ولا تُطبَّق القواعد الخاصة بخادم آخر، وتُعد القواعد المقتصرة على IIS خطأً. وتجمع قواعد
الارتباط الطلبات حسب الحاسوب والخادم والمضيف الافتراضي والمنفذ، أو حسب مجلد السجل عند غياب المضيف الافتراضي.

ويطبع `--rule-notices` إشارات المصادر ونصوص التراخيص للقواعد المضمّنة، كما في `parse-file iis`.

في `auto-parse` يشترك المحللان في مسار القواعد المخصصة. إذا كانت هذه القواعد تخص نوع الخادم الآخر فقط، يظل هذا المحلل يطبق القواعد المضمّنة.

## حقول الإخراج { #output-fields }

`WebAccessLogs-Requests`:

| الحقل | التفسير |
|---|---|
| `Comp` | اسم الحاسوب المعطى عبر `--computer` (يضبطه `auto-parse`). |
| `Timestamp` | الوقت المسجل بعد تحويله إلى UTC ‏(RFC 3339). ويكون فارغًا للسطر الذي ليس سطر سجل وصول. |
| `TimeZoneOffset` | إزاحة UTC الخاصة بالخادم كما سُجّلت، مثل `+09:00`. |
| `SourceFile`، `SourceLine` | السجل، نسبةً إلى مجلد الإدخال، ورقم السطر فيه (بعد فك الضغط). |
| `Server` | `Apache` أو `Nginx` أو `Tomcat`، من اسم الملف أو المجلد. ويكون فارغًا عندما لا تكشف الأسماء ذلك. |
| `Site` | المضيف الافتراضي، دون منفذه. |
| `ClientIP` | عنوان العميل أو اسم مضيفه كما سُجّل. |
| `Method`، `URIStem`، `URIQuery` | طريقة سطر الطلب ومساره واستعلامه (ما بعد أول `?`)، بترميز URL كما سُجّل. وتكون فارغة عندما يتعذر تقسيم سطر الطلب. |
| `Status` | حالة HTTP. |
| `ServerPort` | المنفذ من `name:port` في بداية السطر. |
| `BytesSent` | الحجم المسجل. ويكون فارغًا مع `-`. |
| `User`، `Ident` | مستخدم مصادقة HTTP والحقل ident. |
| `UserAgent`، `Referer` | ترويستا سطر combined. |
| `HTTPVersion` | البروتوكول، مثل `HTTP/1.1`. ويكون فارغًا لطلب HTTP/0.9. |
| `RequestLine` | سطر الطلب كاملًا، بعد فك ترميزه. |
| `LogFormat` | `common` أو `combined` أو `vhost_common` أو `vhost_combined`. |
| `ExtraFields` | الحقول التي تلي حقول common أو combined، بعد فك ترميزها ودون علامات الاقتباس المحيطة بها. |
| `Problems` | سبب كون السطر ليس سطر سجل وصول، أو ما كان خاطئًا في سطر قُرئ. لا تُخفِها. |
| `Raw` | السطر كما سُجّل. |

يحتوي `WebAccessLogs-SigmaAlerts` على صف واحد لكل مطابقة قاعدة: `Comp` و`Timestamp` و`TimeZoneOffset` و`SourceFile`
و`SourceLine` و`Server` و`Site` و`ClientIP` و`Method` و`URIStem` و`URIQuery` و`Status` الخاصة بالطلب، ثم
`RuleTitle` و`RuleID` و`Level` و`RuleAuthor` و`RuleSource`.

وتحتفظ JSON وJSONL بالحقول نفسها: `SourceLine` رقم، و`ExtraFields` و`Problems` قائمتان، والقيم الفارغة `null`.
وفي CSV، تُضم عناصر `Problems` بالفاصل `; `، ويُكتب `ExtraFields` قائمةَ JSON، لأن الحقول قد تحمل أي نص.

## سلوك الجدول الزمني { #timeline-behavior }

يحفظ `auto-parse` الجداول بوصفها `NetworkActivity/WebAccessLogs-Requests.csv` و
`NetworkActivity/WebAccessLogs-SigmaAlerts.csv` (أو `.json`/`.jsonl`)، ويضيفها إلى الجدول الزمني المدمج `-j`.
ويفحص خياراه `--sigma` و`--sigma-rules` هذه السجلات إلى جانب سجلات IIS. ويضيف `super-timeline` كل مطابقة
Sigma عند وقت طلبها، مع عنوان القاعدة بوصفه نوع الطابع الزمني. ولأن الخادم المزدحم يسجّل ملايين الطلبات، لا
تُضاف الطلبات نفسها إلا مع `--include-web-requests`، وتُوسم بـ `Apache HTTP request` أو `Nginx HTTP request` أو
`Tomcat HTTP request`.

## استراتيجية التحقيق { #investigation-strategy }

1. شغّل الأمر مع `--sigma` وابدأ من التنبيهات: اجمعها حسب `ClientIP` والقاعدة، ثم اقرأ كل طلب من تلك العناوين
   في الفترة المحيطة بأول تنبيه.
2. ابحث عن الطلبات الناجحة (`200`) إلى ملفات البرامج النصية في مجلدات الرفع وإلى صفحات غير مألوفة، وعن مسار
   واحد يُطلب مرة بعد مرة باستعلام مختلف في كل مرة: فهذه علامات صدفة ويب قيد الاستخدام.
3. رشّح `Problems` وأسطر الطلبات التي ليست HTTP: فأدوات الفحص والاستغلال كثيرًا ما ترسل أسطرًا لم يستطع الخادم
   قراءتها.
4. قارن الأوقات بإنشاء الملفات في جذر الويب (`$MFT` ودفتر يومية USN) وبالعمليات التي بدأها حساب الخادم.

## الإصدارات المختبرة { #tested-versions }

تستخدم الاختبارات سجلات كتبها Apache httpd 2.4.71 وNginx 1.30.6 وApache Tomcat 10.1.63 لهذه الاختبارات بكل
تنسيق افتراضي، وبتنسيق `vhost_common` في Apache وتنسيق `vhost_combined` في Debian، وسجلات ذات حقول إضافية، وسجل اختبار
Apache العام في plaso، وسجل Nginx عامًا من DFIR Artifact Museum، وسجلات اصطناعية بصيغ نادرة وأسطر تالفة ونسخ
مدوّرة ومضغوطة وملفات ليست سجلات وصول. وتتفق قراءة مستقلة بلغة Python والقيم التي يتوقعها plaso مع Juntei، وتعطي
الطلبات نفسها، مكتوبةً بوصفها سجل IIS W3C، التنبيهات نفسها في `parse-file iis --sigma`. راجع
[التحقق من المحللات](../resources/validation.md).

## مزيد من التفاصيل { #further-details }

- [سجلات IIS W3C وHTTPERR](../commands/execution.md#parse-file-iis): أعمدة الطلبات والقواعد نفسها لـ IIS
- [الجدول الزمني الشامل](../commands/super-timeline.md): إضافة الطلبات باستخدام `--include-web-requests`
- [Apache httpd: Log Files](https://httpd.apache.org/docs/2.4/logs.html) و
  [mod_log_config](https://httpd.apache.org/docs/2.4/mod/mod_log_config.html)
- [Nginx: ngx_http_log_module](https://nginx.org/en/docs/http/ngx_http_log_module.html)
- [Apache Tomcat: Access Log Valve](https://tomcat.apache.org/tomcat-10.1-doc/config/valve.html#Access_Log_Valve)
