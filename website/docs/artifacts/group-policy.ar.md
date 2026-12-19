# نهج المجموعة { #group-policy }

**ما النهج الذي ربما وزّع برنامجًا نصيًا لبدء التشغيل على هذا الحاسوب؟**

قد يحتفظ Windows بارتباط حتى لو كانت ذاكرة التخزين المؤقت المحلية ناقصة. تسجيل البرنامج النصي وحده لا يثبت تنفيذه.

## أماكن البحث { #sources }

احتفظ ببنية المجلدات لتحديد النهج ونطاقه. احفظ سجلات المعاملات بجوار ملفات خلايا السجل لتطبيقها تلقائيًا عند القراءة. قد توجد القوالب أيضًا في SYSVOL على وحدة تحكم المجال.

- `%SystemRoot%\System32\GroupPolicy` · `%SystemRoot%\System32\GroupPolicyUsers\<SID>`
- `%SystemRoot%\System32\GroupPolicy\DataStore\0\sysvol\<domain>\Policies\{GUID}`
- `%ProgramData%\Microsoft\Group Policy\History` · `%LOCALAPPDATA%\Microsoft\Group Policy\History`
- `%SystemRoot%\SYSVOL\domain\Policies\{GUID}`
- `SOFTWARE\Microsoft\Windows\CurrentVersion\Group Policy`
- `NTUSER.DAT\Software\Microsoft\Windows\CurrentVersion\Group Policy`

## تحليل المصدرين { #commands }

```shell
juntei parse-file group-policy -d evidence/ -o policies.csv
juntei parse-registry group-policy -d evidence/ -o policy-state.csv
juntei parse-file group-policy -f Registry.pol -t jsonl
juntei parse-registry group-policy -f SOFTWARE -t jsonl
```

[`auto-parse`](../commands/auto-parse.md) → `<host>/SystemInformation/`

- `GroupPolicy.csv` (`group-policy`) — النُهج المحلية والقوالب المخزنة مؤقتًا وإعدادات السجل وقوالب الأمان والتفضيلات والبرامج النصية المسجلة
- `Registry-GroupPolicy.csv` (`registry-group-policy`) — ارتباطات الحاسوب والمستخدم وقوائم النُهج وسجلها ووحدات تحكم المجال وأوقات المعالجة

## قراءة النتائج { #interpretation }

`GPO-GUID` · `Domain` · `Host` · `Scope` · `User` · `UserSID` · `ItemUID` · `ExtensionGUID`

طابق معرّف النهج GUID والمجال بين المصدرين ثم افصل سجلات الحاسوب عن سجلات المستخدم. لكل عنصر تفضيل ولكل ملحق معرّفه الخاص. يعني الحقل الفارغ أن المصدر لا يحتوي على هذه المعلومة.

### ملفات نهج المجموعة { #files }

- `scripts.ini` · `psscripts.ini` → `Section`, `Order`, `Command`, `Parameters`. افحص الأمر ومعاملاته معًا. يعبّر الترتيب عن رقم البرنامج النصي أو فهرس إدخال النهج أو رقم السطر في ملف INI. لا ينفّذ Juntei الأمر.
- `Registry.pol` · `GptTmpl.inf` · `Preferences\*.xml` → `Name`, `Action`, `KeyPath`, `ValueName`, `ValueType`, `ValueData`. راجع الإعداد والإجراء المقصود. يمكن للنهج حذف قيمة. افحص عوامل تصفية الاستهداف في العنصر الأصلي قبل تحديد المستفيدين.
- `GPT.ini` → `Version`, `UserVersion`, `MachineVersion`. تعدّ البتات العليا الست عشرة من إصدار القالب تغييرات المستخدم وتعدّ البتات الدنيا الست عشرة تغييرات الحاسوب.
- `GPO.cmt` · `comment.cmtx` → `PolicyComment` (`ValueData`, `Raw`).

### حالة نهج المجموعة في السجل { #registry }

- `GPLink-List` → `PolicyLink`. `GPO-List` → `PolicyList`. `History` · `DataStore` · `Shadow` · `ExtensionState`.
- `DisplayName` · `DSPath` · `FileSysPath` · `Link` · `Enabled` · `NoOverride` · `Disabled` · `AccessDenied` · `WQLFilterPass` · `Status` · `DCName`. يشير الارتباط إلى نهج محتمل. افحص القائمة وسجل المعالجة وعلامات التعطيل ونتائج فحص الوصول وتصفية WMI كلًّا على حدة. لا تحدد وحدة تحكم المجال إلا إذا سُجّل اسمها.
- `Version` → `ContainerVersion`, `FileSystemVersion`. تتيح قائمة السجل مقارنة إصداري الدليل ونظام الملفات للنطاق نفسه. تحقّق من سبب أي اختلاف.

### [`super-timeline`](../commands/super-timeline.md) { #timeline }

`Changed` · `KeyLastWritten` · `StartTime` · `EndTime` · `RefreshDateTimeRaw`

يفصل الخط الزمني بين وقت تعديل التفضيل بالتوقيت العالمي المنسق ووقت آخر كتابة للمفتاح ووقتَي بدء المعالجة وانتهائها. يستبعد وقت التحديث الذي لا يُعرف فرق توقيته بدقة وتسجيلات البرامج النصية التي لا تحمل وقتًا.

`RecordType` · `PolicySource` · `SourcePath` · `HiveType` · `TransactionLogStatus` · `LogsApplied` · `Problems` · `Raw`

تحقّق من مسار المصدر وحالة سجل المعاملات ومشكلات التحليل. تحتفظ البيانات الأولية بإعدادات إضافية. تُحجب سمات كلمات المرور في ملفات XML للتفضيلات، لكن المعاملات وبيانات السجل قد تحتوي على أسرار.

```text
SystemInformation/Registry-GroupPolicy.csv
PolicyLink   Machine   11111111-2222-3333-4444-555555555555   Enabled=1

SystemInformation/GroupPolicy.csv
Script       Machine   11111111-2222-3333-4444-555555555555   Startup   example.cmd
```

قد ينتج وجود أثر في السجل دون ملف مقابل عن جمع ناقص أو تحديث الذاكرة المؤقتة. تحقّق من أحداث إنشاء العمليات على الحاسوب قبل الإبلاغ عن التنفيذ.

يدعم المحلّل نصوص UTF-8 وUTF-16 ويبلغ عن الملفات التي تتجاوز 32 MiB ويرفض ملفات XML التي تحتوي على DTD. يعرض السجل المفاتيح النشطة. استخدم قارئ خلايا السجل العام لفحص الإدخالات المحذوفة.

```shell
juntei parse-registry read -f SOFTWARE --recover-deleted --key-regex 'Group Policy' -o keys.csv
```

## تفاصيل إضافية { #further-details }

- [Microsoft Learn · Group Policy processing](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/manage/group-policy/group-policy-processing)
- [MS-GPOL · GPO list](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/78591ad0-0aac-40fe-befd-5249191f9b66) · [GPT.ini](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/59bb540a-64f4-4c52-9c55-5ca2fd2c0270)
- [MS-GPREG · Registry.pol](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpreg/5c092c22-bf6b-4e7f-b180-b20743d368f5) · [MS-GPSB · GptTmpl.inf](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpsb/fa15485d-ae9f-456e-a08f-81f2e5725a7e)
- [MS-GPSCR · Scripts](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpscr/ff1fd13e-1e18-4160-9b50-0263e108e5e1) · [MS-GPPREF · XML](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gppref/55d49337-d652-4268-95b2-cfdf21e99ca4)
- [Microsoft Learn · Group Policy Preferences history](https://learn.microsoft.com/en-us/troubleshoot/windows-server/group-policy/remove-this-item-if-it-is-no-longer-applied-option)
