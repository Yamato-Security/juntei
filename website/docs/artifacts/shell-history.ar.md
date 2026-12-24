# سجل أوامر صدفات Unix وREPL { #unix-shell-and-repl-history }

## ما الذي تسجله سجلات الأوامر { #what-the-histories-record }

تحفظ صدفات Unix وموجّهات Python وNode.js التفاعلية (REPL) الأوامر المكتوبة فيها في ملف داخل المجلد
الرئيسي للمستخدم. وفي Windows تأتي هذه الملفات من Git Bash، ومن Python وNode.js المشغّلين على Windows،
ومن أنظمة ملفات Linux في توزيعات WSL:

| الملف | البرنامج الذي يكتبه | الأوقات |
|---|---|---|
| `.bash_history` | bash ‏(Git Bash وWSL وCygwin وMSYS2) | فقط عند ضبط `HISTTIMEFORMAT`: سطر `#<seconds>` قبل كل أمر |
| `.sh_history` | ksh93 (ملف ثنائي)، أو bash في وضع POSIX (نص) | لا توجد |
| `.zsh_history`، `.zhistory` | zsh | فقط مع `EXTENDED_HISTORY`: وقت بدء كل أمر والمدة التي استغرقها تشغيله |
| `.local\share\fish\fish_history` | fish | آخر تشغيل لكل أمر (`when`)، وفي fish 4.8 وما بعده أول تشغيل له (`added_when`) إذا شُغّل أكثر من مرة |
| `.python_history` | موجّه Python: ‏GNU readline، أو libedit (كما في macOS)، أو REPL الجديد في Python 3.13 وما بعده (وكذلك على Windows) | لا توجد |
| `.node_repl_history` | موجّه Node.js ‏(`node` دون برنامج نصي) | لا توجد |

<span class="evidence-strength">أفضل استنتاج:</span> كتب شخصٌ الأمرَ في موجّه ذلك البرنامج ضمن حساب المستخدم
(أو حساب مستخدم WSL)، وإن وُجد وقت، ففي الوقت الذي سجّلته فيه الصدفة. ولا يدل إدخال السجل على أن الأمر
نجح ولا على ما فعله.

## المواقع والجمع { #locations-and-collection }

```text
C:\Users\<user>\.bash_history                      Git Bash; also .python_history, .node_repl_history and the others
C:\Users\<user>\.local\share\fish\fish_history
C:\Users\<user>\AppData\Local\Packages\<distribution package>\LocalState\rootfs\home\<user>\.bash_history
C:\Users\<user>\AppData\Local\Packages\<distribution package>\LocalState\rootfs\root\.bash_history
C:\Users\<user>\AppData\Local\lxss\home\<user>\.bash_history       the first WSL release
C:\Users\<user>\AppData\Local\lxss\root\.bash_history
C:\Users\<user>\AppData\Local\wsl\<distribution>\rootfs\home\<user>\.bash_history
C:\WSL\<distribution>\rootfs\home\<user>\.bash_history              a distribution imported to a folder
```

تُقرأ الأسماء نفسها في كل مجلد من هذه المجلدات الرئيسية، وفي ملفات تعريف الخدمات والنظام
(`C:\Windows\ServiceProfiles\<account>`، `C:\Windows\System32\config\systemprofile`).
ويحتفظ WSL 1 بملفات كل توزيعة في مجلد `rootfs`. أما WSL 2 فيحتفظ بها في قرص `ext4.vhdx`
لا يقرؤه Juntei: انسخ سجلات الأوامر منه (بتركيبه في Linux مثلًا) وحلّلها باستخدام `-d` أو `-f`.

لا يقرأ إدخال المجلد و`auto-parse` إلا هذه الأسماء، دون تمييز حالة الأحرف، في ملف تعريف أو مجلد رئيسي
في WSL: فملف `.bash_history` في `Documents` مثلًا لا يُقرأ. ويمكن أن تحفظ `HISTFILE`
و`PYTHON_HISTORY` و`NODE_REPL_HISTORY` والمتغير `fish_history` سجل الأوامر باسم آخر أو في مكان آخر،
ولكل من Cygwin وMSYS2 مجلدات رئيسية خاصة به (`C:\cygwin64\home\<user>`، `C:\msys64\home\<user>`):
حلّل تلك الملفات باستخدام `-f`، الذي يقرأ أي ملف ويتعرّف على التنسيق من محتواه عندما لا يدل عليه الاسم.
ويجمع Kumade سجلات الأوامر في ملفات تعريف المستخدمين وتوزيعات WSL.

## تحذيرات للمحلل { #analyst-cautions }

- **معظم الإدخالات بلا وقت.** لا يكتب bash الطوابع الزمنية إلا إذا كان `HISTTIMEFORMAT` مضبوطًا في
  الصدفة التي حفظت الملف (ومعظم التوزيعات لا تضبطه)، ولا يكتبها zsh إلا مع `EXTENDED_HISTORY`، ولا
  يكتبها Python وNode.js وksh93 أبدًا. وتأتي الإدخالات التي لا وقت لها بالترتيب الذي حُفظت به. استخدم
  وقت تعديل الملف والآثار الرقمية الأخرى لوضعها على الجدول الزمني.
- **الوقت هو وقت تسجيل الصدفة للأمر.** يدوّن bash وfish الوقت الذي يُدخَل فيه الأمر، قبل تشغيله، ويدوّن
  zsh وقت بدئه مع مدة تشغيله. والعنصر في fish الذي شُغّل عدة مرات يحتفظ بوقت آخر تشغيل له في `when`
  بمجرد أن يعيد fish كتابة الملف، وهو ما يفعله كل 25 أمرًا تقريبًا. ويحتفظ fish 4.8 وما بعده أيضًا بأول
  تشغيل، في `added_when` الخاص بالعنصر.
- **تُحفظ سجلات الأوامر عند الخروج من الصدفة.** يكتب bash وPython وNode.js وzsh (ما لم يُضبط
  `INC_APPEND_HISTORY` أو `SHARE_HISTORY`) سجل أوامرها عند انتهاء الجلسة، أما fish فيكتبه بعد كل أمر.
  وقد تؤدي نافذة أُغلقت أو عملية أُنهيت قسرًا إلى غياب جلسة بأكملها، ولا تكون أوامر الجلسة التي لا تزال
  تعمل وقت الجمع موجودة في الملف.
- **لا يُحفظ كل أمر.** يستطيع المستخدمون إيقاف السجل أو مسحه (`unset HISTFILE`،
  `history -c`، `HISTFILE=/dev/null`، `fish --private`)، واستبعاد الأوامر التي تبدأ بمسافة
  (`HISTCONTROL` في bash، و`HIST_IGNORE_SPACE` في zsh، وfish افتراضيًا) أو الأوامر المكررة، وتعديل
  الملف أو حذفه. كما لا تحتفظ الصدفات إلا بأحدث الإدخالات (500 في bash افتراضيًا، و1,000 في Node.js).
  وغياب أمر ما لا يثبت شيئًا.
- **الأوامر متعددة الأسطر في bash.** مع الطوابع الزمنية، تشكّل الأسطر الواقعة بعد سطر الطابع الزمني حتى
  الطابع التالي إدخالًا واحدًا، كما يقرؤها bash عند ضبط `HISTTIMEFORMAT`. والأوامر التي ألحقتها لاحقًا
  بمثل هذا الملف صدفةٌ لم يُضبط فيها `HISTTIMEFORMAT` تبدو بالشكل نفسه وتصبح جزءًا من الإدخال الذي
  يسبقها؛ لذا اقرأ الإدخالات الطويلة سطرًا سطرًا. ودون طوابع زمنية، يحفظ bash الأمر متعدد الأسطر في سطر
  واحد (`cmdhist`)، أو مع `lithist` في عدة أسطر لا يمكن تمييزها من أوامر منفصلة.
- **يترك Node.js نصًا قديمًا وراءه.** يكتب Node.js سجل أوامره فوق بداية الملف دون تقصيره، لذا عندما
  يقصر السجل تبقى نهاية سطر أقدم وأطول بعد الأسطر الجديدة: فقد يكون السطر الأخير مزيجًا من أمرين (وفي
  اختبارات Juntei ملف كهذا).
- **يكتب ksh93 الأمر المشغّل باستخدام `r` أو `hist -s` مرتين.** فهو يكتب ما كُتب (`r print`)،
  ويعلّمه ملغًى، ثم يكتب الأمر الذي نُفّذ. ويحتفظ Juntei بالأمر الملغى صفًّا بلا `EntryNumber`.
- **المستخدم اسم مجلد.** `User` هو مجلد ملف تعريف Windows ‏(`Users\<name>`) أو المجلد الرئيسي في
  Linux ‏(`home\<name>`، أو `root`)، وهو في WSL حساب Linux، لا حساب Windows. وقد يختلف اسم مجلد ملف
  التعريف عن اسم الحساب.

## التحليل باستخدام Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file shell-history <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find history files in profiles and WSL home folders
  -f, --file <FILE>      Parse one history file, with any name

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file shell-history -d evidence/ -o shell-history.csv
juntei parse-file shell-history -d evidence/ -t jsonl | jq -r 'select(.Time != null) | [.Time, .User, .Command] | @tsv'
juntei parse-file shell-history -f copied/.zsh_history -o zsh-history.csv
```

CSV هو تنسيق الملف الافتراضي. باستخدام `-t csv` أو `-t json` أو `-t jsonl` دون `-o`، تُكتب السجلات
إلى stdout. وعند غياب الخيارين، يُعرض ملخص فقط: الملفات والإدخالات لكل صدفة، وعدد الإدخالات التي لها
وقت، وأقدم وقت وأحدثه، والمستخدمون. أضف `-C` لاستبدال ناتج موجود. ولا يُكتب الإخراج أبدًا فوق أحد ملفات
الإدخال، حتى مع `-C`.

يكتب Juntei سجلًا واحدًا لكل إدخال في سجل الأوامر، بترتيب الملف، ويقرأ كل تنسيق بالطريقة التي يقرؤه بها
البرنامج الذي يكتبه:

- **bash**: أمر واحد في كل سطر. والسطر الذي يبدأ بـ `#` ثم رقم هو طابع زمني (`HIST_TIMESTAMP_START`
  في bash 5.3)، والأسطر التي تليه أمر واحد. والطابع الزمني الذي يساوي 0، أو الكبير جدًا، أو السابق لعام
  2004 (حين بدأ bash كتابة الطوابع الزمنية)، أو الذي يحتوي بعد `#` على محارف غير الأرقام، لا يعطي وقتًا، لأنه
  قد يكون سطرًا من أمر، ويذكر `Problems` ذلك. والطابع الزمني الذي لا يليه أمر يصبح صفًّا بلا أمر. ويُزال
  CR الذي يسبق LF. ولا يقرأ bash السطر الأخير الذي لا ينتهي بـ LF؛ أما Juntei فيعرضه ويذكر ذلك.
- **zsh**: السطر الذي ينتهي بـ `\` يستمر في السطر التالي. ويعطي `: <start>:<elapsed>;<command>`
  وقت البدء والمدة (ووقت الانتهاء الذي كانت تكتبه الإصدارات القديمة يعطي المدة أيضًا). وتُفك البايتات
  المرمّزة بطريقة metafy الخاصة بـ zsh، و`\:` في البداية تعني `:`. والسطر الذي يبدأ بـ `:` لكنه ليس
  بهذه الصيغة يُعرض كاملًا (ويقرأ منه zsh أمرًا فارغًا).
- **fish**: كل عنصر `- cmd:` مع أسطر `when` و`added_when` و`paths` الخاصة به؛ و`\\` و`\n` هما
  تسلسلا الهروب الوحيدان. وتُحفظ الأسطر التي يتجاهلها fish صفوفًا بلا `EntryNumber`، مع السبب.
- **Python**: أمر واحد في كل سطر. ويُنهي REPL الجديد كل سطر من الأمر متعدد الأسطر عدا الأخير بـ CR؛
  وتلك الأسطر أمر واحد. والملف الذي يبدأ بـ `_HiStOrY_V2_` ملف libedit، وتُفك تسلسلات الهروب فيه
  (`\040`، `\M-`، `\^`).
- **Node.js**: أمر واحد في كل سطر، والأحدث أولًا: فالسطر الأول له أعلى `EntryNumber`. ويحتفظ Node.js 24
  وما بعده بالأمر متعدد الأسطر في سطر واحد، بأسطره بترتيب معكوس يفصل بينها CR؛ ويعرضها Juntei بترتيب
  كتابتها.
- **ksh93**: ملف `.sh_history` الذي يبدأ بالبايت 0x81 هو سجل ksh93 الثنائي: تنتهي الأوامر بـ NUL، بين
  علامات أرقام الأوامر وعلامات الإلغاء. أما `.sh_history` الذي لا يبدأ بهذا البايت فيُقرأ على أنه ملف bash.

ومع `-f`، يُقرأ الملف الذي لا يحمل أحد هذه الأسماء بحسب محتواه: أسطر zsh الموسّعة، أو طوابع bash الزمنية،
أو عناصر fish، أو السطر الأول في libedit، أو البايت الأول في ksh93. ويُقرأ أي نص آخر أمرًا واحدًا في كل سطر،
ويذكر `Problems` أن التنسيق لم يُتعرَّف عليه.

ولا يوقف التلف التشغيل. فيُستبدل UTF-8 غير الصالح بالمحرف U+FFFD، ويُقتطع الأمر الأطول من 1 MiB، ويُقرأ
الملف الأكبر من 256 MiB حتى ذلك الحجم، مع ملاحظة في `Problems` في كل حالة. أما الملف الذي لا إدخالات فيه
(الفارغ، أو الذي لا يحتوي إلا على ترويسة) فيُبلَّغ عنه ويُتخطّى.

## حقول الإخراج { #output-fields }

| الحقل | التفسير |
|---|---|
| `Time` | الوقت الذي سجّلت فيه الصدفة الأمر (UTC): الطابع الزمني في bash، أو وقت البدء في zsh، أو `when` في fish (آخر تشغيل). فارغ عندما لا يحتوي الملف على وقت للإدخال. |
| `DurationSeconds` | المدة التي استغرقها تشغيل الأمر، من سجل zsh الموسّع. |
| `FirstRunTime` | قيمة `added_when` في fish: وقت أول تشغيل للأمر، ويُحتفظ به عندما يدمج fish مرات التشغيل المتكررة في عنصر واحد (UTC). |
| `Shell` | `bash`، أو `sh` (ملف `.sh_history` النصي الخاص بـ bash)، أو `ksh`، أو `zsh`، أو `fish`، أو `python`، أو `node`. فارغ عندما لا يكون للملف المقروء باستخدام `-f` تنسيق يمكن التعرّف عليه. |
| `Command` | الأمر كما يقرؤه البرنامج، مع فواصل الأسطر في الأمر متعدد الأسطر. فارغ للطابع الزمني الذي لا أمر له. |
| `EntryNumber` | رقم الإدخال كما يعدّه البرنامج، بدءًا من 1 للأقدم. فارغ للصفوف التي لا يعدّها البرنامج: طابع bash الزمني الذي لا أمر له، والأسطر التي يتجاهلها fish، وأمر ksh93 الملغى أو المبتور. |
| `LineNumber` | السطر الأول للإدخال في الملف. فارغ لملف ksh93 الثنائي. |
| `Offset` | إزاحة البايت لأول سطر في الإدخال، أو لأمر ksh93. |
| `User` | المستخدم، من مجلد ملف التعريف (`Users\<name>`، و`SYSTEM` لملف تعريف النظام) أو من المجلد الرئيسي في WSL ‏(`home\<name>`، `root`). |
| `UserSource` | `ProfilePath` (مجلد ملف تعريف Windows) أو `HomePath` (مجلد رئيسي في Linux داخل توزيعة WSL). |
| `Profile` | مجلد ملف تعريف Windows الذي يوجد فيه الملف أو توزيعة WSL. |
| `Distribution` | توزيعة WSL: اسم الحزمة (`CanonicalGroupLimited.Ubuntu_79rhkp1fndgsc`)، أو المجلد تحت `AppData\Local\wsl` أو مجلد `WSL` آخر، أو `lxss` لإصدار WSL الأول. |
| `Paths` | المسارات التي حفظها fish مع الأمر. مفصولة بـ `; ` في CSV. |
| `SourceFile` | الملف المقروء، نسبةً إلى مجلد الإدخال، أو اسمه مع `-f`. |
| `Problems` | كل ما ليس كما يكتبه البرنامج: طابع زمني غريب، أو سطر يتجاهله البرنامج، أو أمر ملغى أو مبتور، أو سطر بلا LF في نهاية الملف، أو نص غير صالح، أو تنسيق جرى التعرّف عليه من المحتوى. لا تُخفِها. |

تحتفظ JSON وJSONL بالحقول نفسها: `DurationSeconds` و`EntryNumber` و`LineNumber` و`Offset` أرقام،
و`Paths` و`Problems` قوائم، والقيم الفارغة `null`.

## سلوك الجدول الزمني { #timeline-behavior }

يحفظ `auto-parse` السجلات بوصفها `ShellHistory/ShellHistory.csv` (أو `.json`/`.jsonl`) ويضيفها إلى
الجدول الزمني المدمج `-j`. ويعرض `-Z` الأوقات بالإزاحة التي يحددها. وينشئ `super-timeline` حدثًا من كل
إدخال له وقت، هو `<shell> command (history)` (مثل `bash command (history)`)، مع الأمر بوصفه المسار، ومن
كل `FirstRunTime` حدث `<shell> command first run (history)`. والطابع الزمني في bash الذي لا أمر له يصبح
حدث `Shell history time stamp without a command`. أما الإدخالات التي لا وقت لها فلا تُنشئ أحداثًا.

## استراتيجية التحقيق { #investigation-strategy }

1. اجمع سجلات الأوامر من كل ملف تعريف، ومن ملفات تعريف الخدمات والنظام، ومن كل توزيعة WSL، وانسخها
   من أقراص WSL 2.
2. ابحث عن عمليات التنزيل (`curl`، `wget`)، والوصول عن بُعد (`ssh`، `scp`)، والأرشيفات، وملفات بيانات
   الاعتماد، وتغييرات إعدادات سجل الأوامر، والملفات المحذوفة.
3. ضع الأوامر التي لا وقت لها بين الأوامر ذات الأوقات، ووقت تعديل الملف، والآثار الرقمية الأخرى.
4. تحقّق بالمقارنة مع [سجل PowerShell](powershell-history.md)، وأحداث إنشاء العمليات،
   و[Prefetch](prefetch.md) و[Amcache](amcache.md) للبرامج المشغّلة على Windows، والملفات التي أنشأتها
   الأوامر.

## الإصدارات المختبرة { #tested-versions }

تستخدم الاختبارات ملفات عامة وملفات كُتبت لها:

- عينات bash وzsh وfish من plaso، مع مقارنتها بالقيم التي يتوقعها plaso نفسه.
- سجلات أوامر كتبها على Linux كلٌّ من GNU bash 5.3 (مع الطوابع الزمنية ودونها، وفي وضع POSIX)، وzsh 5.9
  (مع `EXTENDED_HISTORY` ودونه)، وfish 4.9، وksh 93u+m 1.0.10، وPython 3.14 (REPL الجديد وGNU readline)،
  وlibedit 3.1، وNode.js 22 و24، وقرأ كل برنامج ملفه، فأعطى الأوامر والأوقات نفسها التي يعطيها Juntei.
- ملفات كُتبت للاختبارات: ملفات تالفة وغير مألوفة بكل تنسيق.

## مزيد من التفاصيل { #further-details }

- [سجل PowerShell](powershell-history.md): سجل PSReadLine في PowerShell
- [دليل GNU Bash: ‏Bash History Facilities](https://www.gnu.org/software/bash/manual/html_node/Bash-History-Facilities.html)
- [دليل zsh: خيارات السجل](https://zsh.sourceforge.io/Doc/Release/Options.html#History)
- [توثيق fish: ‏history](https://fishshell.com/docs/current/cmds/history.html)
- [توثيق Python: سجل المفسّر التفاعلي](https://docs.python.org/3/library/site.html#rlcompleter-config)
- [توثيق Node.js: السجل الدائم لـ REPL](https://nodejs.org/api/repl.html#persistent-history)
- [Microsoft: نظام ملفات WSL](https://learn.microsoft.com/en-us/windows/wsl/filesystems)
- [محلل سجل bash في plaso](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/bash_history.py)
