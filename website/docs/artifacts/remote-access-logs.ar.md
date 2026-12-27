# سجلات أدوات الوصول عن بُعد { #remote-access-tool-logs }

## ما الذي تسجله السجلات { #what-the-logs-record }

تكتب أدوات الوصول عن بُعد سجلاتها الخاصة على الحاسوب الذي تعمل عليه. ويثبّت المهاجمون هذه الأدوات
للوصول التفاعلي ونقل الملفات لأنها موقّعة رقميًا وكثيرًا ما يُسمح بها. وتسجّل سجلاتها معرّف الطرف
الآخر واسمه وعنوانه، وكيف جرت الموافقة على الاتصال، ومتى بدأ وانتهى، والملفات التي أُرسلت والأوامر
التي شُغّلت. ويقرأ `parse-file remote-access`:

- **AnyDesk:**
  - `connection_trace.txt`: سطر واحد لكل طلب اتصال، مع اتجاهه، وكيف انتهى (`User` لطلب قبله
    المستخدم المحلي، و`Passwd` لكلمة مرور، و`Token` لتسجيل دخول محفوظ، و`REJECTED`)، ومعرّف AnyDesk
    الخاص بالطرف الآخر؛
  - `file_transfer_trace.txt`: بداية كل عملية نقل ملف ونهايتها، مع اسم الملف؛
  - سجلات التتبع (`ad.trace` و`ad_svc.trace` وسجلات الإصدارات المخصصة): طلبات الجلسات، ومعرّف
    الطرف الآخر وعنوانه ونظام تشغيله وإصداره، ونتائج المصادقة، ونهاية كل جلسة، والمجلدات التي أُرسلت
    منها الملفات، وأسطر الأوامر التي شُغّل بها AnyDesk.
- **TeamViewer:**
  - `Connections_incoming.txt`: كل اتصال وارد انتهى، مع معرّف الطرف الآخر واسمه، والبداية والنهاية،
    والمستخدم المحلي، ونوع الاتصال؛
  - `Connections.txt`: كل اتصال صادر، بالحقول نفسها باستثناء الاسم؛
  - `TeamViewer<version>_Logfile.log`: طلبات الجلسات الواردة والصادرة، والمشاركون في كل جلسة،
    وعنوان الطرف الآخر، وعمليات نقل الملفات، ونهاية كل جلسة.
- **Splashtop Streamer:**
  - `SPLog.txt`: العملاء المتصلون بأسمائهم وعناوينهم، والجلسات، وعمليات نقل الملفات، وقطع الاتصال؛
  - `FTCLog.txt`: سطر واحد لكل عملية نقل ملف، مع الملف وحجمه واتجاهه ونتيجته، واسم الطرف الآخر
    وعنوانه.
- **RustDesk:** السجلات في مجلد `log` الخاص به: العنوان الذي جاء منه كل اتصال، وكيف جرت مصادقته،
  وسبب إغلاقه.
- **Atera:** ملف `log.txt` الخاص بكل حزمة من حزم الوكيل. وتكتب طرفية وحدة التحكم
  (`AgentPackageRunCommandInteractive`) كل أمر شغّله الفني، والمجلد الذي شُغّل فيه، وناتجه.
- **ScreenConnect:** ملف `user.config` الخاص بالعميل: خوادم الترحيل (relay) التي اتصل بها العميل،
  مع العنوان الذي حُلّ إليه اسم كل منها (`HostToAddressMap`)، والمجلد الذي أُرسلت منه الملفات آخر
  مرة (`SendFilesDirectory`). ولا يحتوي على أي أوقات.

<span class="evidence-strength">أفضل استنتاج:</span> سجّلت الأداة اتصالًا بالمعرّف أو العنوان
المدرج في الوقت المسجل، وعمليات النقل التي سجّلتها. ولا يُظهر سجل الاتصال من كان على الطرف الآخر
ولا ما فعله خلال الجلسة. تحقّق من ذلك بمقارنته بعمليات تسجيل الدخول وإنشاء العمليات وأدلة نظام
الملفات.

## الموقع والجمع { #location-and-collection }

```text
C:\ProgramData\AnyDesk\connection_trace.txt
C:\ProgramData\AnyDesk\file_transfer_trace.txt
C:\ProgramData\AnyDesk\ad_svc.trace
C:\Users\<user>\AppData\Roaming\AnyDesk\ad.trace
C:\Users\<user>\AppData\Roaming\AnyDesk\connection_trace.txt
C:\Program Files\TeamViewer\Connections_incoming.txt
C:\Program Files\TeamViewer\TeamViewer15_Logfile.log
C:\Users\<user>\AppData\Roaming\TeamViewer\Connections.txt
C:\Program Files (x86)\Splashtop\Splashtop Remote\Server\log\SPLog.txt
C:\Program Files (x86)\Splashtop\Splashtop Remote\Server\log\FTCLog.txt
C:\Windows\ServiceProfiles\LocalService\AppData\Roaming\RustDesk\log\server\
C:\Users\<user>\AppData\Roaming\RustDesk\log\
C:\Program Files\ATERA Networks\AteraAgent\Packages\AgentPackageRunCommandInteractive\log.txt
C:\ProgramData\ScreenConnect Client (<id>)\user.config
C:\Windows\SysWOW64\config\systemprofile\AppData\Local\ScreenConnect Client (<id>)\user.config
```

يكتب AnyDesk المثبّت ملفات خدمته في `ProgramData`؛ أما النسخة المحمولة فتكتب في `AppData` الخاص
بالمستخدم. وتستخدم إصدارات AnyDesk المخصصة مجلدات فرعية `ad_<name>`. ويكتب TeamViewer الملف
`TeamViewer<version>_Logfile.log` بجانب البرنامج، وكذلك في `AppData` الخاص بالمستخدم عندما يعمل دون
تثبيت. ويعثر إدخال المجلد و`auto-parse` على هذه السجلات بأسمائها: `Connections.txt` في مجلد
`TeamViewer` فقط، وسجلات RustDesk في مجلد `RustDesk` فقط، لأن برامج أخرى تستخدم الأسماء نفسها.
ولا يُقرأ `log.txt` الخاص بـ Atera إلا في مجلد `AgentPackage<name>`، ولا يُقرأ `user.config` إلا في
مجلد `ScreenConnect Client`. استخدم `-f` لملف واحد؛ ويظل اسمه والمجلدات التي يقع فيها هي ما يحدد
طريقة قراءته.

وتدوّر الأدوات سجلاتها (`ad.trace.old`، `TeamViewer15_Logfile_OLD.log`) ولا تحتفظ إلا بالحديثة
منها. اجمع المجلدات بأكملها مع النسخ المدوّرة. ويجمع Kumade سجلات AnyDesk وTeamViewer وSplashtop
وRustDesk افتراضيًا. وتضيف مجموعته الاختيارية `--remote-logs` سجلات حزم Atera، ويضيف `--remote-profiles`
ملف `user.config` الخاص بـ ScreenConnect، ويجمعه أيضًا من ملفات تعريف المستخدمين والنظام.

يكتب عميل ScreenConnect اتصالاته وأوامره وعمليات نقل الملفات في سجل أحداث Application، لا في
ملفات؛ فاقرأها باستخدام Hayabusa. ويحتفظ خادم ScreenConnect المستضاف ذاتيًا بجلساته في
`App_Data\Session.db`، وهو ما لا يقرؤه هذا الأمر بعد.

## تحذيرات للمحلل { #analyst-cautions }

- **تختلف الساعات بين الأدوات والسجلات.** يبيّن `TimeZone` كيف نتج كل `Time`:
  - `UTC`: تكتب الأداة بتوقيت UTC. وهذا ما تفعله سجلات التتبع في AnyDesk، وكذلك قائمتا AnyDesk
    على Windows. وتكتب قائمتا الاتصالات في TeamViewer بتوقيت UTC أيضًا.
  - إزاحة مثل `+09:00`: يكتبها السجل. فـ RustDesk يكتبها في كل سطر. ويكتب TeamViewer إزاحة الحاسوب
    في أسطر `Start:` من سجله: يأخذ كل سطر إزاحة سطر `Start:` الذي يسبقه، وتأخذ الأسطر الواقعة فوقها
    جميعًا إزاحة أولها. ويؤدي تغيير الساعة أثناء التشغيل (التوقيت الصيفي) إلى إزاحة الأوقات ساعةً
    حتى سطر `Start:` التالي.
  - `Local`: الوقت المحلي للحاسوب، دون كتابة إزاحة (`FTCLog.txt` في Splashtop، وسجلات Atera،
    وقائمتا AnyDesk على Linux وmacOS، وسجل TeamViewer الذي لا يحتوي على سطر `Start:`). وعندئذ لا
    يحمل `Time` إزاحة أيضًا: ولا يستخدمه `super-timeline` إلا مع `--assume-offset`.
  - `Local (no year)`: يكتب `SPLog.txt` في Splashtop الشهر واليوم دون السنة، لذا يكون `Time`
    فارغًا. ويحتفظ `TimeWritten` بالوقت كما كُتب.

  لا يأخذ Juntei وقتًا من أوقات الملف نفسه أبدًا.
- **يكتب Atera التواريخ بالتنسيق الإقليمي للحاسوب**، مثل `2022/12/27` على حاسوب ياباني
  و`01/09/2022` على حاسوب فرنسي. ويستنتج Juntei ترتيب اليوم والشهر من الملف كله: فاليوم الذي يتجاوز
  12 يكشف هذا الترتيب. وعندما لا يكشفه أي تاريخ، يكون `Time` فارغًا ويذكر `Problems` السبب؛ فاقرأ
  `TimeWritten` وفق الإعدادات الإقليمية لذلك الحاسوب.
- **قائمتا AnyDesk بدقة الدقيقة وتُسقطان المحاولات الفاشلة.** على Windows، لا يكون لمحاولات كلمة
  المرور غير المقبولة سطر خاص بها. اقرأ سجلات التتبع لمعرفة المحاولات (`AuthenticationFailed`)
  والثانية التي بدأت فيها كل جلسة وانتهت.
- **لمن هذا العنوان؟** يعطي سطر `Logged in from` في AnyDesk ‏(`RemoteAddress` مع `relay` في
  `Detail`) العنوان الذي اتصل منه الطرف الآخر عبر خادم الترحيل (relay) في AnyDesk. وعندما يتشارك
  الحاسوبان عنوانًا عامًا واحدًا، يكون العنوان نفسه على الجانبين. أما `External address`
  ‏(`LocalAddress`) فهو العنوان العام لهذا الحاسوب نفسه. و`[address] Incoming connection` هو عنوان
  الطرف الآخر في الاتصال المباشر، وكثيرًا ما يكون عنوانًا خاصًا.
- **الاتجاه من منظور الجانب الذي كتب السجل.** في `file_transfer_trace.txt`، يكون الملف المرسل إلى
  هذا الحاسوب `download`، والملف المرسل منه `upload`. ويرسل `Send file` في TeamViewer من هذا
  الحاسوب؛ ويكتب `Write file` هنا ملفًا مستلمًا.
- **معرّف الطرف الآخر ليس شخصًا.** إنه يحدد عملية تثبيت. ويمكن للمهاجم تثبيت الأداة على أي حاسوب،
  وتتيح بعض الإصدارات للمستخدم تعيين اسم مستعار.
- **يشمل المشاركون في TeamViewer هذا الحاسوب.** فالسجل `Participant` الذي يكون معرّفه هو المعرّف
  الذي سجّل TeamViewer الدخول به يحمل هذا المعرّف في `LocalID`، لا في `RemoteID`.
- **اتصالات Splashtop من `127.0.0.1`** هي عملياته الخاصة، وتُستبعد من الأحداث. ويبقى كل سطر
  موجودًا مع `--all-lines`.
- **ليست كل رسالة حدثًا.** يُبلغ Juntei عن الرسائل المدرجة ضمن `EventType`. وتغيّر الأدوات رسائلها
  بين الإصدارات: أضف `--all-lines` للاحتفاظ بكل سطر، وابحث في `Message`.

## التحليل باستخدام Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file remote-access <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find AnyDesk, TeamViewer, Splashtop and RustDesk logs
  -f, --file <FILE>      Parse one log
  -a, --all-lines        Keep every log line, not only the events

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file remote-access -d evidence/ -o remote-access-logs.csv
juntei parse-file remote-access -d evidence/ -t jsonl \
  | jq 'select(.EventType == "Connection" or .EventType == "FileTransfer")'
juntei parse-file remote-access -f TeamViewer15_Logfile.log --all-lines -o teamviewer.csv
```

CSV هو تنسيق الملف الافتراضي. باستخدام `-t csv` أو `-t json` أو `-t jsonl` دون `-o`، تُكتب السجلات
إلى stdout. وعند غياب الخيارين، يُعرض ملخص فقط: عدد ملفات السجل والأحداث، والمعرّفات البعيدة
والعناوين البعيدة والملفات الأكثر ظهورًا. أضف `-C` لاستبدال ناتج موجود. ولا يُكتب الإخراج أبدًا فوق
أحد ملفات الإدخال، حتى مع `-C`.

يكتب Juntei سجلًا واحدًا لكل حدث، بترتيب الملفات والأسطر. ومع `--all-lines`، يصبح كل سطر آخر سجلًا
أيضًا، وتكون قيمة `EventType` فيه `Line`. أما السطر الذي لا يحمل وقتًا خاصًا به، مثل الكتلة التي
يكتبها TeamViewer بعد كل سطر `Start:` أو بقية رسالة تمتد على عدة أسطر، فيُضاف إلى `Message` الخاص
بالسطر الذي يسبقه.

لا يوقف التلف التشغيل. فالملف الذي لا يحتوي على أي سطر بتنسيق سجله، مثل سجل فارغ، يُبلَّغ عنه
ويُتخطّى. ويحتفظ السطر الذي يحمل تاريخًا غير موجود بسجله دون `Time`، ويذكر `Problems` السبب.
ويُقرأ الملف الذي ليس نص UTF-8 أو UTF-16 صالحًا مع استبدال بايتاته غير الصالحة، ويذكر `Problems`
ذلك.

## حقول الإخراج { #output-fields }

| الحقل | التفسير |
|---|---|
| `Time` | وقت الحدث: بتوقيت UTC ‏(RFC 3339، وينتهي بـ `Z`) عندما تكتب الأداة UTC أو إزاحة، أو وقت محلي دون إزاحة عندما لا تكتب أيًّا منهما، أو فارغ عندما لا يوجد تاريخ كامل (`SPLog.txt` في Splashtop)، أو لا يوجد وقت أصلًا (`user.config` في ScreenConnect)، أو لا سبيل إلى تمييز اليوم من الشهر (Atera). والدقة هي الدقة المكتوبة. |
| `EndTime` | نهاية الاتصال، في قائمتي الاتصالات في TeamViewer ‏(UTC). |
| `TimeWritten` | التاريخ والوقت تمامًا كما يكتبهما السجل. |
| `TimeZone` | كيف نتج `Time`: `UTC`، أو إزاحة مكتوبة مثل `+09:00`، أو `Local` أو `Local (no year)`. إذا كانت الإزاحة الزمنية غير صالحة يبقى `Time` فارغًا. راجع `Problems`. |
| `Tool` | `AnyDesk` أو `TeamViewer` أو `Splashtop` أو `RustDesk` أو `Atera` أو `ScreenConnect`. |
| `EventType` | `Connection`، `ConnectionRequest`، `ConnectionAccepted`، `SessionRequest`، `SessionStart`، `SessionEnd`، `Participant`، `ParticipantRemoved`، `RemoteID`، `RemoteAddress`، `RemoteInfo`، `LocalID`، `LocalAddress`، `Authentication`، `AuthenticationFailed`، `FileTransfer`، `CommandLine`، `Command`، `CommandOutput`، `WorkingDirectory`، `Setting`، أو `Line` مع `--all-lines`. |
| `Direction` | `Incoming` أو `Outgoing`، من منظور الجانب الذي كتب السجل، عندما يذكر السجل ذلك. |
| `RemoteID` | معرّف AnyDesk أو TeamViewer للطرف الآخر. عند تسجيل `RemoteAddress` في AnyDesk يستخدم Juntei المعرّف السابق مباشرة مرة واحدة فقط ضمن العملية وخيط التنفيذ نفسيهما. وإذا سُجّل معرّف الـ fiber فيجب أن يتطابق أيضًا. |
| `RemoteName` | اسم الطرف الآخر كما قدّمه: اسم حاسوب، أو اسم حساب TeamViewer، أو اسم عرض في Splashtop. وفي ScreenConnect، هو خادم الترحيل. |
| `RemoteAddress` | عنوان الطرف الآخر ومنفذه، كما كُتبا. |
| `LocalID` | معرّف AnyDesk أو TeamViewer الخاص بهذا الحاسوب، من الأسطر السابقة في السجل نفسه. |
| `LocalAddress` | العنوان العام لهذا الحاسوب، كما رآه AnyDesk ‏(`External address`). |
| `LocalUser` | مستخدم Windows الذي سجّله TeamViewer للاتصال. |
| `ProfileUser` | ملف التعريف الذي يقع فيه السجل: المجلد الذي يعلو `AppData`، مثل `LocalService` لخدمة RustDesk. ويكون فارغًا للسجلات الواقعة خارج ملفات التعريف. |
| `Authentication` | كيف جرت الموافقة على الاتصال، كما كُتب: `User` أو `Passwd` أو `Token` أو `REJECTED` في AnyDesk، و`Authenticated by local user`، و`Passphrase not accepted`، و`ok` في Splashtop. |
| `ConnectionType` | نوع الاتصال في TeamViewer، مثل `RemoteControl` أو `FileTransfer`. |
| `ConnectionID` | معرّف GUID للاتصال في TeamViewer، أو معرّف الجلسة في Splashtop، أو رقم الاتصال في RustDesk ‏(`#7`). |
| `File` | ملف عملية النقل أو مجلدها، أو مجلد العمل في Atera، أو `SendFilesDirectory` في ScreenConnect، كما كُتب. |
| `FileAction` | ما حدث له، مثل `download start` أو `upload finish` أو `prepare` أو `send` أو `write` أو `upload completed`. |
| `Detail` | بقية الحدث: خادم الترحيل، أو بصمة، أو نظام التشغيل أو الإصدار، أو سبب إغلاق الجلسة، أو طريقة النقل وحجمه، أو سطر الأوامر، أو أمر Atera أو ناتجه، أو أحد إعدادات ScreenConnect. |
| `Message` | السجل الأصلي مع أسطره التكميلية. عند وجود عدة مرحّلات في ScreenConnect يحتفظ `Setting` بإدخال XML الكامل، ويحتفظ كل سجل `RemoteAddress` بالربط الخاص به بين المضيف والعنوان. |
| `Log` | أي سجلات الأداة: `connection_trace`، `file_transfer_trace`، `trace`، `Connections_incoming`، `Connections`، `Logfile`، `SPLog`، `FTCLog`، `log`، `package log` أو `user.config`. |
| `SourceFile` | الملف المقروء، نسبةً إلى مجلد الإدخال، أو اسمه مع `-f`. |
| `Line` | رقم السطر في الملف؛ وفي `user.config`، السطر الذي يبدأ فيه الإعداد. |
| `Problems` | تاريخ غير موجود، أو نص غير صالح، أو مسار ليس Unicode. لا تُخفِها. |

تحتفظ JSON وJSONL بالحقول نفسها: `Line` رقم، و`Problems` قائمة، والقيم الفارغة `null`.

## سلوك الجدول الزمني { #timeline-behavior }

يحفظ `auto-parse` السجلات بوصفها `LateralMovement/RemoteAccessLogs.csv` (أو `.json`/`.jsonl`)
ويضيفها إلى الجدول الزمني المدمج `-j`. ومع `-Z`، تُعرض أوقات UTC بتلك الإزاحة؛ ويبقى `TimeWritten`
والأوقات المحلية كما هي. وينشئ `super-timeline` حدثًا واحدًا من `Time` في كل سجل، موسومًا بالأداة
والحدث، مثل `AnyDesk session request`، وحدثًا ثانيًا من `EndTime` الخاص بالاتصال. ولا يصبح الوقت
المحلي الذي لا إزاحة له حدثًا إلا مع `--assume-offset`، ويُحتسب السجل الذي لا يحمل تاريخًا كاملًا
ضمن السجلات غير المحددة بوقت.

## استراتيجية التحقيق { #investigation-strategy }

1. اسرد سجلات `Connection`: معرّفات الطرف الآخر، وكيف جرت الموافقة على كل طلب (`Authentication`)
   ومتى. فاتصال `Passwd` أو `Token` لم يحتج إلى وجود أحد أمام لوحة المفاتيح.
2. ابحث عن تلك المعرّفات في سجلات التتبع وسجل TeamViewer لمعرفة العناوين التي اتصلت منها
   (`RemoteAddress`) والبداية والنهاية الدقيقتين للجلسة.
3. اسرد سجلات `FileTransfer` بحثًا عن الأدوات التي أُدخلت أو البيانات التي أُخرجت، وانطلق من أسماء
   الملفات إلى `$MFT` ودفتر يومية USN وDefender.
4. افحص سجلات `CommandLine` بحثًا عن `--install` أو `--set-password` أو `--start-with-win`: أي
   تثبيت غير مراقَب. واقرأ سجلات `Command` و`CommandOutput` في Atera لمعرفة ما شُغّل وما أعاده.
5. اعتبر خوادم الترحيل في ScreenConnect وعناوينها مؤشرات: فظهور المثيل نفسه على حواسيب أخرى يشير
   إلى المشغّل نفسه.
6. تحقّق من ذلك بمقارنته بأحداث إنشاء الخدمات وتسجيل الدخول، وبـ Prefetch وAmcache لمعرفة أول تشغيل
   للأداة، وبسجلات الجدار الناري أو الوكيل (proxy) للعناوين.

## الإصدارات المختبرة { #tested-versions }

تستخدم الاختبارات ملفات عامة قرأت أدوات أخرى نتائجها بشكل مستقل:

- AnyDesk 9.8.3 على Windows 11 وAnyDesk 8.1.0 على Ubuntu، من بيانات مختبر DLEAPP، مع مقارنتهما
  بالنتائج المتوقعة لدى DLEAPP.
- TeamViewer 15.50.5 على Windows 10، من ملفات اختبار plaso، مع مقارنته بمحللات TeamViewer في plaso.
  وجلسة السجل، بتوقيت UTC، هي بداية الاتصال الوارد ونهايته.
- مقتطفات من سجلات AnyDesk 7.0 وSplashtop 3.52 في DFIRArtifactMuseum، من مختبر Synacktiv.
- سجل RustDesk كُتب للاختبارات بتنسيق RustDesk.
- سجلات أوامر Atera كُتبت للاختبارات من الأسطر التي نشرتها Synacktiv (حاسوب فرنسي) وJPCERT/CC
  وTrend Micro (حاسوب ياباني)، وتُقرأ بترتيب اليوم أولًا وبترتيب السنة أولًا.
- ملف `user.config` لـ ScreenConnect كُتب للاختبارات؛ إذ لم يُعثر على ملف عام للمقارنة به.
- ملفات فارغة، وملفات ذات محتوى آخر، ونص ليس UTF-8 أو UTF-16 صالحًا، وتواريخ غير موجودة.

وقد جرى التحقق من التخطيط الأحدث لسجل Splashtop ومن TeamViewer 10 بأسطر من مقالات منشورة للعموم.
ولا تُقرأ قاعدة بيانات خادم ScreenConnect ‏(`Session.db`) بعد: إذ لا توجد عينة عامة تُظهر كيف
تخزّن أوقاتها.

## مزيد من التفاصيل { #further-details }

- [الوصول عن بُعد (جهة المستخدم)](remote-access.md): الاتصالات التي أجراها المستخدم من هذا الحاسوب
- [Synacktiv: Legitimate RATs: a comprehensive forensic analysis of the usual suspects](https://www.synacktiv.com/en/publications/legitimate-rats-a-comprehensive-forensic-analysis-of-the-usual-suspects)
- [AnyDesk: ما ملفات التتبع؟](https://support.anydesk.com/docs/what-are-trace-files)
- [TeamViewer: العثور على ملفات السجل](https://www.teamviewer.com/en/global/support/knowledge-base/teamviewer-classic/contact-support/find-your-log-files/)
- [آثار AnyDesk الرقمية في DLEAPP](https://github.com/abrignoni/DLEAPP/blob/main/scripts/artifacts/anyDesk.py)
- [محللات TeamViewer في plaso](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/teamviewer.py)
- [RustDesk](https://github.com/rustdesk/rustdesk)
- [JPCERT/CC وTrend Micro: Analysis on legit tools abused in human operated ransomware (JSAC 2023)](https://jsac.jpcert.or.jp/archive/2023/pdf/JSAC2023_1_1_yamashige-nakatani-tanaka_en.pdf)
