# نصوص جلسات PowerShell { #powershell-transcripts }

## ما الذي تسجله نصوص الجلسات { #what-the-transcripts-record }

يكتب PowerShell نص جلسة عندما يشغّل مستخدم `Start-Transcript`، ولكل جلسة عندما يُفعَّل تدوين نصوص الجلسات بالنهج (إعداد نهج المجموعة **Turn on PowerShell Transcription**، أو `powershell.config.json` في PowerShell 7). ونص الجلسة ملف نصي يحتوي على:

- ترويسة لكل جلسة: وقت البدء، والمستخدم ومستخدم run-as، وتكوين الجلسة، والحاسوب وإصدار نظام تشغيله، والتطبيق المضيف مع سطر أوامره كاملًا، ومعرّف العملية، وجدول إصدارات PowerShell؛
- كل أمر في صورة الموجّه متبوعًا بنص الأمر، وإخراجه كما عرضته وحدة التحكم، بما في ذلك الأخطاء؛
- مع ترويسات الاستدعاء (`Start-Transcript -IncludeInvocationHeader`، أو **Include invocation headers** في النهج)، الوقت الذي بدأ فيه كل أمر؛
- تذييل يحمل وقت الانتهاء عند إيقاف تدوين نص الجلسة.

<span class="evidence-strength">أفضل استنتاج:</span> شغّل المستخدم المذكور في الترويسة جلسة PowerShell على الحاسوب بدءًا من وقت البدء، ونُفّذت الأوامر المسجلة فيها مع الإخراج المعروض. ومع ترويسات الاستدعاء، بدأ كل أمر في وقته المسجل.

## المواقع والجمع { #locations-and-collection }

```text
C:\Users\<user>\Documents\PowerShell_transcript.<computer>.<id>.<time>.txt
C:\Users\<user>\Documents\<yyyyMMdd>\PowerShell_transcript.<computer>.<id>.<time>.txt
<OutputDirectory>\<yyyyMMdd>\PowerShell_transcript.<computer>.<id>.<time>.txt
```

يكتب `Start-Transcript` دون `-Path` في مجلد المستندات الخاص بالمستخدم (`$HOME` على Linux وmacOS). أما التدوين بالنهج فيكتب في مجلد لكل يوم (`yyyyMMdd`) تحت مجلد الإخراج المحدد في النهج. وإن لم يُحدَّد مجلد إخراج، كتب في مجلد المستندات الخاص بالمستخدم، مباشرةً أو في مجلد لكل يوم. وكثيرًا ما يكون مجلد الإخراج مشاركة شبكة: اقرأه من `OutputDirectory` تحت `HKLM\SOFTWARE\Policies\Microsoft\Windows\PowerShell\Transcription` (و`PowerShellCore` في PowerShell 7) واجمعه أيضًا. وكان Windows PowerShell من 2.0 إلى 4.0 يسمّي الملف `PowerShell_transcript.<time>.txt`.

يعثر إدخال المجلد و`auto-parse` على الملفات المسماة `PowerShell_transcript.*.txt` في أي مجلد، دون تمييز حالة الأحرف. أما نص الجلسة المحفوظ باستخدام `-Path` فقد يحمل أي اسم: حلّله باستخدام `-f`، الذي يقرأ أي ملف يحتوي على ترويسة نص جلسة أو تذييل أو وقت بدء أمر. ويجمع Kumade نصوص الجلسات باستخدام `--command-output`.

## تحذيرات للمحلل { #analyst-cautions }

- **الأوقات محلية ولا إزاحة لها.** يكتب PowerShell الوقت المحلي للحاسوب حتى الثانية. حدّد المنطقة الزمنية للحاسوب (`TimeZoneInformation` في خلية `SYSTEM`) قبل المقارنة بالآثار الرقمية المسجلة بتوقيت UTC.
- **دون ترويسات الاستدعاء لا أوقات للأوامر.** لا يحمل وقتًا إلا بدء الجلسة وانتهاؤها، وتأتي الأوامر بالترتيب الذي نُفّذت به.
- **لا يُكتب كل أمر.** البرنامج النصي الذي يُشغَّل باستخدام `-Command` أو `-File` أو `-EncodedCommand` يكتب إخراجه دون أوامره. ومع `-Command` يوجد البرنامج النصي في `HostApplication`، ومع `-EncodedCommand` يوجد فيه في صورة نص UTF-16LE مرمّز بـ base64. وتُكتب الأوامر المكتوبة في `Enter-PSSession` مع الموجّه البعيد (`[SRV01]: PS C:\>`)؛ أما ما نفّذه `Invoke-Command` على الحاسوب الآخر فلا يُكتب.
- **قد تنتهي الجلسة دون تذييل.** إغلاق النافذة أو إنهاء العملية لا يترك وقت انتهاء، وقد يكون إخراج الأمر الأخير غير مكتمل.
- **يمكن تغيير نصوص الجلسات أو إزالتها.** فهي نص عادي في مجلد يستطيع المستخدم الكتابة فيه، ما لم يكن مجلد الإخراج محميًا. ويتجاهل Windows PowerShell 2.0 ‏(`powershell.exe -Version 2`، حيثما كان مثبتًا) النهج. ولا يدل غياب نص الجلسة على أن PowerShell لم يعمل.
- **يتعرّف Juntei على الموجّه الافتراضي لـ PowerShell** (`PS <location>>`). وبعد وقت بدء أمر، يكون السطر التالي هو الأمر أيًا كان الموجّه. ودون ترويسات الاستدعاء، يترك الموجّه المخصص أوامره ضمن الإخراج، ويُقرأ الإخراج الذي يبدأ بموجّه افتراضي (مثل مثال في إخراج `Get-Help`) على أنه أمر.

## التحليل باستخدام Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file powershell-transcript <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find PowerShell_transcript.*.txt
  -f, --file <FILE>      Parse one transcript, with any name

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file powershell-transcript -d evidence/ -o transcripts.csv
juntei parse-file powershell-transcript -d evidence/ -t jsonl | jq -r 'select(.EntryType == "Command") | .Command'
juntei parse-file powershell-transcript -f transcript-copy.txt -o transcript.csv
```

CSV هو تنسيق الملف الافتراضي. باستخدام `-t csv` أو `-t json` أو `-t jsonl` دون `-o`، تُكتب السجلات إلى stdout. وعند غياب الخيارين، يُعرض ملخص فقط: عدد الملفات والجلسات والسجلات، والجلسات التي لا انتهاء لها، والمستخدمون والحواسيب والتطبيقات المضيفة. أضف `-C` لاستبدال ناتج موجود. ولا يُكتب الإخراج أبدًا فوق أحد ملفات الإدخال، حتى مع `-C`.

يكتب Juntei سجلًا واحدًا لكل بدء جلسة، وأمر، وانتهاء جلسة، وكتلة نص خارج الجلسات، بترتيب الملف:

- **تُقرأ الترويسات بحسب الموضع.** يكتب Windows PowerShell 5.1 العنوان والتسميات بلغة النظام (فتكتب الألمانية `Startzeit` و`Befehlsstartzeit`)، لذا تؤخذ القيم بحسب مكانها في الترويسة. وتُقرأ أيضًا الترويسة الأقصر في Windows PowerShell من 2.0 إلى 4.0، وترويسة `-UseMinimalHeader`.
- **يُحتفظ بالأمر مع أسطر استمراره.** عندما يكون نص الأمر غير مكتمل (قوس أو سلسلة نصية أو here-string أو تعليق لم يُغلق، أو سطر ينتهي بعلامة اقتباس خلفية أو بعلامة الأنبوب)، تكون الأسطر التالية جزءًا منه حتى يكتمل. والنص الذي لا يكتمل أبدًا لا يحتفظ إلا بسطره الأول. والأسطر التي تبدأ بـ `>> ` بعد الأمر، والتي يكتبها PowerShell لأسطر الأمر اللاحقة قبل الإخراج، جزء منه أيضًا.
- **الإخراج الذي يسبق الأمر الأول يتبع بدء الجلسة**: السطر الذي يذكر اسم ملف نص الجلسة، أو إخراج برنامج نصي بأكمله.
- **قد يحتوي الملف على عدة ترويسات.** فالإلحاق باستخدام `-Append` يضيف جلسات إلى الملف نفسه، وقد تكتب العملية ترويستها مرة أخرى (كما فعل PowerShell 7 في الاختبارات مع التدوين بالنهج): وكل ترويسة تبدأ رقم جلسة جديدًا.

ولا يوقف التلف التشغيل. فالملف الفارغ، أو الملف الذي لا يحتوي على ترويسة نص جلسة أو تذييل أو وقت بدء أمر، يُبلَّغ عنه ويُتخطّى. ولا يُقرأ الملف الذي يزيد حجمه على 256 MiB.

## الترميز { #encoding }

يكتب PowerShell بترميز UTF-8 (ويضيف Windows PowerShell علامة ترتيب البايتات)، أو يحتفظ بترميز الملف الذي يُلحق به. ويقرأ Juntei ترميز UTF-8 مع علامة ترتيب البايتات أو دونها، وUTF-16LE وUTF-16BE مع علامة ترتيب البايتات، وUTF-16LE دونها. وتُستبدل البايتات غير الصالحة بالمحرف U+FFFD ويذكر `Problems` ذلك. وتُزال نهايات الأسطر CRLF وLF.

## حقول الإخراج { #output-fields }

| الحقل | التفسير |
|---|---|
| `Time` | الوقت المكتوب: وقت بدء الجلسة، أو وقت بدء الأمر (مع ترويسات الاستدعاء)، أو وقت الانتهاء، بصيغة `YYYY-MM-DD HH:MM:SS` بالوقت المحلي للحاسوب. فارغ للأمر الذي لا وقت بدء له وللنص الواقع خارج الجلسات. |
| `TimeZone` | `Local` عند وجود `Time`. ولا يذكر نص الجلسة الإزاحة. |
| `EntryType` | `TranscriptStart` أو `Command` أو `TranscriptEnd`، أو `Output` للنص الواقع خارج أي جلسة. يشير `InvocationHeader` إلى وجود وقت بدء دون نص الأمر. |
| `Session` | رقم الجلسة في الملف، بدءًا من 1. فارغ خارج الجلسات. |
| `SessionStart` | وقت بدء الجلسة. |
| `Prompt` | الموجّه الذي يسبق الأمر كما كُتب: `PS C:\Users\alice>` أو `PS>` أو `PS C:\>>` (موجّه متداخل) أو `[SRV01]: PS C:\>`. |
| `Location` | المجلد الحالي في الموجّه. |
| `RemoteComputer` | حاسوب الجلسة البعيدة، مأخوذًا من الموجّه. |
| `Command` | الأمر كما كُتب، مع أسطر استمراره وأسطر `>> `. |
| `Output` | الإخراج التالي للأمر حتى الأمر أو الترويسة أو التذييل التالي، دون الأسطر الفارغة قبله وبعده. وفي `TranscriptStart`، الإخراج الذي يسبق الأمر الأول. |
| `User` | المستخدم في الترويسة (`Username`). |
| `RunAsUser` | مستخدم run-as في الترويسة. |
| `ConfigurationName` | تكوين الجلسة، مثل نقطة نهاية JEA. فارغ عادةً. |
| `Machine` | اسم الحاسوب. |
| `OperatingSystem` | إصدار نظام التشغيل الوارد بعد اسم الحاسوب، مثل `Microsoft Windows NT 10.0.19045.0`. |
| `HostApplication` | البرنامج وسطر أوامره، في كل الأسطر التي يمتد عليها. |
| `ProcessID` | معرّف عملية الجلسة. |
| `PowerShellVersion` | قيمة `PSVersion` في الترويسة. |
| `PowerShellEdition` | `Desktop` ‏(Windows PowerShell) أو `Core` ‏(PowerShell 7). |
| `Details` | في `TranscriptStart`، العنوان وقيم الإصدارات الأخرى (`BuildVersion` و`CLRVersion` و`GitCommitId` و`OS` و`Platform` وغيرها)؛ وفي `TranscriptEnd`، العنوان. أزواج `Label: value` مفصولة بـ `; ` في CSV، وكائن في JSON. |
| `SourceFile` | الملف المقروء، نسبةً إلى مجلد الإدخال، أو اسمه مع `-f`. |
| `FirstLine`، `LastLine` | السطران الأول والأخير للسجل في الملف. |
| `Problems` | وقت ليس تاريخًا، أو ترويسة مقطوعة، أو نص يسبق أول ترويسة في الملف، أو وقت بدء أمر دون أمره، أو نص غير صالح، أو مسار ليس Unicode. لا تُخفِها. |

ويكرر كل سجل في الجلسة قيم ترويستها، من `User` إلى `PowerShellEdition`. وتحتفظ JSON وJSONL بالحقول نفسها: `Session` و`FirstLine` و`LastLine` أرقام، و`Problems` قائمة، و`Details` كائن، والقيم الفارغة `null`.

## سلوك الجدول الزمني { #timeline-behavior }

يحفظ `auto-parse` السجلات بوصفها `ShellHistory/PowerShellTranscripts.csv` (أو `.json`/`.jsonl`) ويضيفها إلى الجدول الزمني المدمج `-j`. ولا يغيّر `-Z` هذه الأوقات: إذ لا إزاحة لها تُحوَّل. وينشئ `super-timeline` مع `--assume-offset` حدثًا من كل `Time`: `PowerShell transcript start` و`PowerShell command (transcript)` و`PowerShell transcript end`. أما الأوامر التي لا وقت بدء لها فلا تُنشئ أحداثًا وتُحتسب ضمن السجلات غير المحددة بوقت.

عند بقاء ترويسة الاستدعاء وحدها، يحتفظ `PowerShell invocation header (command missing)` بوقتها. ولا يكفي ذلك وحده لمعرفة الأمر الذي نُفّذ أو ما إذا كان قد نجح.

## استراتيجية التحقيق { #investigation-strategy }

1. اجمع نصوص الجلسات من مجلد المستندات في كل ملف تعريف، ومن مجلد الإخراج المحدد في النهج، ومن المجلدات التي حددها `$Transcript` أو `-Path`.
2. اقرأ `HostApplication` بحثًا عن البرامج النصية المشغّلة باستخدام `-Command`، وفك ترميز `-EncodedCommand`.
3. ابحث في الأوامر عن عمليات التنزيل، والأوامر المرمّزة، وتغييرات Defender وإعدادات الأمان الأخرى، والوصول إلى بيانات الاعتماد، والجلسات البعيدة، واقرأ الإخراج لمعرفة ما نجح وما فشل.
4. تحقّق بالمقارنة مع سجلات أحداث PowerShell (تسجيل كتل البرامج النصية، الحدث 4104)، و[سجل PowerShell](powershell-history.md)، وأحداث إنشاء العمليات، وPrefetch.

## الإصدارات المختبرة { #tested-versions }

تستخدم الاختبارات ملفات عامة ونصوص جلسات كُتبت لها:

- نصوص جلسات Windows PowerShell 5.1 من plaso بالإنجليزية والألمانية، مع مقارنتها بالقيم التي يتوقعها plaso نفسه: قيم الترويسة، والأوامر والإخراج.
- نصوص جلسات كتبها PowerShell 7.6.6 على Linux: جلسة تفاعلية مع ترويسات الاستدعاء، وتشغيل باستخدام `-Command`، وترويسة مختصرة تليها جلسة مُلحقة، وجلسة انتهت بإنهاء العملية قسرًا، وتدوين بالنهج.
- ملفات كُتبت للاختبارات بتخطيط Windows PowerShell: أوامر على عدة أسطر، وموجّهات بعيدة ومتداخلة، وجلسة مُلحقة بتاريخ غير موجود، ونص جلسة بالنهج بترميز UTF-16LE لبرنامج نصي شُغّل بحساب SYSTEM، وترويسة Windows PowerShell من 2.0 إلى 4.0، وملف ينقصه أوله، وآخر مقطوع في ترويسته.

## مزيد من التفاصيل { #further-details }

- [سجل PowerShell](powershell-history.md): سجل PSReadLine للأوامر المكتوبة
- [Microsoft — Start-Transcript](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.host/start-transcript)
- [Microsoft — about_Group_Policy_Settings: ‏Turn on PowerShell Transcription](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_group_policy_settings)
- [Microsoft — about_PowerShell_Config: ‏Transcription](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_powershell_config)
- [Microsoft — about_Logging_Windows: تسجيل كتل البرامج النصية](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_logging_windows)
- [محلل نصوص جلسات PowerShell في plaso](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/powershell_transcript.py)
