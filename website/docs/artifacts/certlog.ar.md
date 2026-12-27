# قاعدة بيانات المرجع المصدق في AD CS { #ad-cs-certification-authority-database }

## ما الذي تسجله قاعدة البيانات { #what-the-database-records }

يحتفظ المرجع المصدق (certification authority أو CA) في خدمات شهادات Active Directory ‏(AD CS) بكل طلب شهادة
يتلقاه في قاعدة بيانات ESE تحمل اسمه. وتبيّن أربعة من جداولها من طلب أي شهادة، وما آل إليه الطلب:

- `Requests`: صف لكل طلب، فيه الحساب الذي قُدّم الطلب من أجله (`$RequesterName`)، والحساب الذي أرسله
  (`$CallerName`)، ووقت تلقي المرجع المصدق للطلب ووقت البتّ فيه، ومآل الطلب (disposition): صادر أو معلّق أو مرفوض
  أو فاشل أو مُبطَل، ورمز الحالة ورسالتها، ووقت الإبطال وسببه.
- `Certificates`: الشهادة الصادرة ونسخة المرجع المصدق من حقولها (الرقم التسلسلي، وفترة الصلاحية، والموضوع،
  والقالب، وطول المفتاح، وتجزئة SHA-1).
- `RequestAttributes`: أزواج الاسم والقيمة التي رافقت الطلب، مثل القالب، والكمبيوتر الطالب، والسمة `SAN`.
- `CertificateExtensions`: امتدادات الشهادة، أو امتدادات طلب لم تصدر له شهادة، مع الجهة التي أضافت كل امتداد
  (الطلب، أو وحدة النهج، أو مسؤول).

يكتب Juntei سجلًا واحدًا لكل طلب، مدموجًا مع الجداول الثلاثة الأخرى. ويفك ترميز الشهادة الصادرة لاستخراج رقمها
التسلسلي وفترة صلاحيتها وموضوعها ومُصدِرها، وأسمائها البديلة للموضوع (subject alternative names، مثل UPN واسم DNS
وعنوان البريد الإلكتروني وURL وغيرها)، واستخدامات المفتاح المحسّنة (enhanced key usage) ونُهج التطبيقات، وقالبها،
وامتداد SID ‏(`szOID_NTDS_CA_SECURITY_EXT`، 1.3.6.1.4.1.311.25.2). ويدوّن ملاحظة حين يذكر الطلب أو شهادته هوية غير
هوية مقدّم الطلب، ويبيّن ما إذا كانت الشهادة تسمح بمصادقة العميل. عند التحقيق في ESC1، قد يكون مستخدم حصل على شهادة تحمل اسم مسؤول المجال. راجع سياسة ربط الشهادات في وحدة تحكم المجال وابحث عن سجل آخر يثبت المصادقة.

<span class="evidence-strength">أفضل استنتاج:</span> تلقى المرجع المصدق الطلب من الحساب الطالب في الوقت المسجل،
وأصدره أو رفضه أو فشل في معالجته كما هو مسجل؛ وتذكر الشهادة الصادرة الهويات المسجلة وتسمح بالأغراض المسجلة.

## الموقع والجمع { #location-and-collection }

```text
C:\Windows\System32\CertLog\<CA name>.edb
C:\Windows\System32\CertLog\edb.chk, edb*.log, edbres*.jrs   (transaction logs)
```

يمكن لقيمتَي سجل Windows ‏`DBDirectory` و`DBLogDirectory` ضمن
`HKLM\SYSTEM\CurrentControlSet\Services\CertSvc\Configuration` نقل قاعدة البيانات وسجلاتها إلى مجلد آخر. وتُبقي
خدمة Certificate Services قاعدة البيانات مفتوحة ما دامت تعمل: لذا اجمع مجلد `CertLog` بأكمله باستخدام أداة جمع جنائية
أو من نسخة ظل لوحدة التخزين (volume shadow copy)، أو استخدم نسخة احتياطية أُنشئت بـ `certutil -backupDB`، فهي تحتوي
على قاعدة البيانات وسجلاتها.

!!! warning "قواعد البيانات غير المتسقة"
    تكون قاعدة البيانات المنسوخة من مرجع مصدق قيد التشغيل عادةً غير متسقة (dirty): فقد تكون أحدث الطلبات والتغييرات
    لا تزال في سجلات معاملاتها فقط. ويعيد Juntei تشغيل السجلات الموجودة بجانب قاعدة البيانات في الذاكرة، دون تغيير أي
    ملف، ويذكر ذلك. أما `--no-log-replay` فيقرأ قاعدة البيانات كما جُمعت. راجع
    [إعادة تشغيل سجلات ESE](../commands/ese-recover.md).

يفحص `-d` ملفات `.edb` في `CertLog` ويتعرّف على قواعد بيانات المرجع المصدّق الأخرى من جدول `Requests`. إذا نُقلت القاعدة فحدّد مجموعة أدلة الجهاز كاملة بما فيها خلية السجل `SYSTEM`. يستخدم `auto-parse` القيم `DBDirectory` و`DBLogDirectory` و`DBSystemDirectory` للعثور على القاعدة والسجلات ونقطة التحقق في وحدات التخزين المجمعة للجهاز نفسه. يقتصر البحث على وحدة واحدة عند تحديدها. للنسخ الاحتياطية غير المسجلة داخل الصور، يفحص أول 4 MiB من ملف ESE. استخدم `-f` لملف معروف لم يظهر.

## تحذيرات للمحلل { #analyst-cautions }

- **الملاحظة مؤشر للمتابعة، لا حكم.** تذكر شهادات خوادم الويب أسماء مضيفين، ويطلب وكلاء التسجيل (enrollment agents)
  شهادات لمستخدمين آخرين، ويحتفظ الحساب الذي أُعيدت تسميته بشهاداته. لذا اقرأ القالب والجهة المرسِلة وسمات الطلب
  قبل أن تحكم.
- **مقدّم الطلب والجهة المرسِلة.** `Requester` هو الحساب الذي تصدر الشهادة له؛ و`Caller` هو الحساب الذي أرسل الطلب.
  ويختلفان عندما يسجّل وكيل تسجيل نيابةً عن مستخدم آخر (وهذا ما يستغله ESC3).
- قارن عمود `UPN` لدى المرجع المصدّق (`$UPN`) بحقل SAN في الشهادة. قد يُسجّل الاسم المعدّل قبل التسجيل. حتى مع التطابق، تظهر ملاحظة لشهادة مصادقة العميل إذا اختلف عن طلب سابق أُجيز للحساب نفسه. وتظهر ملاحظة أيضًا إذا اختلف UPN عن اسم الحساب ولم يتضمن جزء النطاق، أو أشار إلى حساب كمبيوتر أو حساب Administrator المضمّن أو حساب آخر طلب شهادات من هذا المرجع المصدّق. أما UPN الذي يختلف عن اسم الحساب فحسب، مثل UPN بصيغة البريد الإلكتروني، فلا تظهر له ملاحظة. تحقّق من تغييرات `userPrincipalName` في الحدث [5136](https://learn.microsoft.com/en-us/windows/security/threat-protection/auditing/event-5136) على وحدة تحكم المجال. لا تثبت القاعدة وحدها وقوع ESC9 أو ESC10.
- **تُقارن معرّفات SID داخل قاعدة البيانات.** لا يُربط SID بحساب إلا عبر شهادات ذلك الحساب نفسه في قاعدة البيانات
  نفسها. ومن دونها، لا يُتعرّف إلا على حساب Administrator المضمّن في المجال (RID 500).
- **الطلب المرفوض أو الفاشل يبيّن ما طُلب.** تأتي أسماؤه وأغراضه من صفوفه في `CertificateExtensions` (وتكون قيمة
  `ExtensionSource` هي `CertificateExtensions`)، لا من شهادة.
- **ساعة المرجع المصدق.** `SubmittedTime` و`ResolvedTime` و`RevokedTime` أوقات المرجع المصدق بتوقيت UTC.
  وعادةً ما يسبق `NotBefore` وقتَ تقديم الطلب بـ 10 دقائق، لاستيعاب فروق الساعات.
  أما `RevocationEffectiveTime` فيختاره المسؤول الذي أبطل الشهادة، ويمكن ضبطه على وقت في الماضي.
- لا يثبت النشر أن وحدة تحكم المجال تحقّقت من القائمة أو أن تسجيل الدخول نجح.
- **الفجوات ليست دليلًا على الحذف.** يمكن للمسؤولين حذف الصفوف (`certutil -deleterow`)، لكن ESE قد يتخطى أيضًا قيمة
  `RequestID` بعد إعادة تشغيل المرجع المصدق: فقاعدة بيانات الاختبار الاصطناعية الخاصة بـ Juntei، التي كتبها محرك ESE
  الخاص بـ Windows نفسه، فيها فجوة كهذه.

## التحليل باستخدام Juntei { #parse-with-juntei }

```text
Usage: juntei parse-ese certlog <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find CA databases (.edb in CertLog folders, or with the CA tables)
  -f, --file <FILE>      Parse one CA database, whatever its name
      --no-log-replay    Read a dirty database as it is

Output:
  -o, --output <FILE>       Save records
      --crl-output <FILE>   Also save certificate revocation lists in this format
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-ese certlog -d CertLog -o certlog.csv --crl-output crls.csv
juntei parse-ese certlog -f EXAMPLE-CA.edb -t jsonl | jq 'select(.IdentityNotes | length > 0)'
juntei parse-ese certlog -f EXAMPLE-CA.edb -t jsonl \
  | jq 'select(.ClientAuthentication | length > 0) | {RequestID, Requester, SanUPN, Template}'
```

CSV هو تنسيق الملف الافتراضي. ومع `-t json` أو `-t jsonl` ودون `-o`، تُكتب السجلات إلى stdout. وفي غير ذلك، ودون
`-o`، يُعرض ملخص فقط: الطلبات حسب مآلها، والشهادات التي فُك ترميزها، والطلبات التي لها ملاحظات هوية، والطلبات التي
تسمح شهادتها بمصادقة العميل لهوية أخرى. أضف `-C` لاستبدال ناتج موجود. ولا يُكتب الإخراج أبدًا فوق أحد ملفات الإدخال،
حتى مع `-C`.

تُرتّب الطلبات حسب مسار القاعدة ثم `RequestID`. تُحفظ الشهادات التي لا يقابلها طلب. راجع `Problems` والسجل لمعرفة النواقص وأخطاء فك الترميز.

## حقول الإخراج { #output-fields }

| الحقل | التفسير |
|---|---|
| `SubmittedTime` | وقت تلقي المرجع المصدق للطلب (`SubmittedWhen`، بتوقيت UTC). |
| `ResolvedTime` | وقت إصدار المرجع المصدق للطلب أو رفضه أو فشله (`ResolvedWhen`، بتوقيت UTC)؛ وللطلب الذي صدر من قائمة الطلبات المعلّقة، وقت إصداره. |
| `RevokedTime` | وقت تسجيل الإبطال (`RevokedWhen`، بتوقيت UTC). |
| `RevocationEffectiveTime` | الوقت الذي يسري منه الإبطال (`RevokedEffectiveWhen`، بتوقيت UTC)، كما ضبطه المسؤول. |
| `RequestID` | رقم الطلب في قاعدة البيانات. |
| `Disposition`، `DispositionValue` | مآل الطلب، والرقم المخزّن (راجع [مآلات الطلبات](#dispositions)). |
| `Requester` | الحساب الذي قُدّم الطلب من أجله (`DOMAIN\user`؛ وتنتهي حسابات الكمبيوتر بـ `$`). |
| `Caller` | الحساب الذي أرسل الطلب. |
| `RequestMachine` | اسم DNS للكمبيوتر الطالب من السمة `rmd`، أو اسمه من `ccm`. |
| `Template` | اسم القالب: السمة `CertificateTemplate`، أو امتداد اسم القالب في الشهادة، أو `$CertificateTemplate` لدى المرجع المصدق عندما يكون اسمًا. |
| `TemplateOID` | معرّف الكائن (OID) للقالب، لقوالب الإصدار 2 وما بعده. |
| `SubjectDN` | موضوع الشهادة كما سجّله المرجع المصدق، أو كما تحمله الشهادة. |
| `RequestSubjectDN` | الموضوع الذي طلبه الطلب. |
| `UPN` | قيمة `$UPN` لدى المرجع المصدق (راجع التحذيرات أعلاه). |
| `SanUPN`، `SanDNS`، `SanEmail`، `SanURL` | الأسماء البديلة للموضوع من هذه الأنواع. |
| `SanSID` | معرّفات SID الواردة في عناوين URL ضمن SAN بصيغة الربط القوي `tag:microsoft.com,2022-09-14:sid:<SID>`. |
| `SanOther` | الأسماء البديلة الأخرى للموضوع: `GUID={…}` (معرّف GUID لكائن الدليل الخاص بكمبيوتر)، و`IP=`، و`DirName=`، و`RID=`، و`<OID>=#<hex>` للأسماء الأخرى. |
| `ExtensionSID` | معرّف SID في امتداد SID، الذي يستخدمه Windows لتعيين الشهادات القوي (strong certificate mapping). |
| `ExtensionSource` | المصدر الذي قُرئت منه الأسماء والأغراض وSID: `Certificate`، أو `CertificateExtensions` لطلب بلا شهادة. |
| `RequestedSAN` | سمة الطلب `SAN` كما أرسلها مقدّم الطلب (`upn=…&dns=…`). ولا يستخدمها المرجع المصدق إلا عند ضبط `EDITF_ATTRIBUTESUBJECTALTNAME2` ‏(ESC6). |
| `EnhancedKeyUsage`، `ApplicationPolicies` | الأغراض الواردة في الامتدادين، بأسمائها (وتبقى معرّفات الكائنات التي لا اسم لها كما هي). |
| `ClientAuthentication` | الأغراض التي تتيح للشهادة مصادقة عميل: `Client Authentication`، أو `Smart Card Logon`، أو `PKINIT Client Authentication`، أو `Any Purpose`، أو `No EKU (any purpose)` لشهادة لا تحمل أيًا من الامتدادين. فارغ عندما لم يُفك ترميز أي شهادة. |
| `IdentityNotes` | المواضع التي يذكر فيها الطلب أو شهادته هوية أخرى (راجع [ملاحظات الهوية](#identity-notes)). |
| `SerialNumber` | الرقم التسلسلي للشهادة، بالنظام الست عشري بأحرف صغيرة. |
| `NotBefore`، `NotAfter` | فترة صلاحية الشهادة (بتوقيت UTC، بثوانٍ كاملة). |
| `CertificateHash` | تجزئة SHA-1 للشهادة (بصمة الإبهام). |
| `KeyAlgorithm`، `KeyLength` | خوارزمية المفتاح العام وطوله بالبت. |
| `IssuerDN` | مُصدِر الشهادة. |
| `RequestType`، `RequestTypeValue` | تنسيق الطلب وطريقة وصوله (`PKCS10, Full Response`)، والرقم المخزّن. |
| `RequestFlags`، `RequestFlagsValue` | علامات الطلب بأسمائها (`Force UTF-8`، و`Enroll on behalf of`، و`Renewal`، و`Publish error`، وغيرها)، والرقم المخزّن. |
| `StatusCode`، `Status` | النتيجة على شكل HRESULT، واسمها (`CERTSRV_E_TEMPLATE_DENIED`). |
| `DispositionMessage` | رسالة المرجع المصدق، مثل `Denied by Policy Module` مع السبب، أو `Resubmitted by DOMAIN\admin`. |
| `RevocationReason`، `RevocationReasonValue` | سبب إبطال الشهادة (`Key compromise`، و`Superseded`، و`Certificate hold`، وغيرها)، والرقم المخزّن. فارغ ما لم تُبطَل الشهادة. |
| `RequestAttributes` | كل سمات الطلب بصيغة `name=value`. |
| `Extensions` | كل صفوف `CertificateExtensions` الخاصة بالطلب: معرّف الكائن، والاسم، والجهة التي أضافته، وما إذا كان حرجًا أو معطّلًا. |
| `SourceFile` | قاعدة البيانات، نسبةً إلى مجلد الإدخال. |
| `Problems` | ما تعذرت قراءته، وأعمدة المرجع المصدق التي لا تطابق الشهادة. لا تُخفِها. |

تحتفظ JSON وJSONL بالحقول نفسها بالترتيب نفسه: تبقى الأرقام أرقامًا، والقوائم مصفوفات، والقيم الفارغة `null`.
وفي CSV، تُفصل عناصر القائمة بـ `|`.

## مآلات الطلبات { #dispositions }

| القيمة | `Disposition` | المعنى |
|---:|---|---|
| 8 | `Active` | قيد المعالجة |
| 9 | `Pending` | بانتظار أن يصدره مدير الشهادات (certificate manager) أو يرفضه |
| 12 | `Foreign certificate` | شهادة مستوردة من مرجع مصدق آخر |
| 15 | `CA certificate` | شهادة المرجع المصدق نفسه |
| 16 | `CA certificate chain` | شهادة من سلسلة المرجع المصدق |
| 17 | `KRA certificate` | شهادة وكيل استرداد المفاتيح (key recovery agent) |
| 20 | `Issued` | صادرة |
| 21 | `Revoked` | صدرت ثم أُبطلت |
| 30 | `Failed` | تعذّر على المرجع المصدق معالجته، كطلب لا يذكر أي قالب |
| 31 | `Denied` | رفضته وحدة النهج أو مدير الشهادات |

## ملاحظات الهوية { #identity-notes }

تبيّن كل ملاحظة ما عُثر عليه، بهذا الترتيب:

| الملاحظة | متى تظهر |
|---|---|
| `Allows client authentication for an identity other than the requester: …` | توجد إحدى الملاحظات الست التي تليها، حتى ملاحظة RID 500، والشهادة تسمح بمصادقة العميل (مع سرد الأغراض). |
| `SAN UPN … does not match the requester …` | جزء المستخدم في UPN ليس اسم الحساب الطالب، وUPN ليس قيمة `$UPN` لدى المرجع المصدق. |
| `SAN DNS name … does not match the requesting computer …` | طلب كمبيوترٌ شهادة لاسم مضيف ليس اسمه (ولا تُدوَّن ملاحظة للمجالات الأم لاسمه). |
| `SAN DNS name … is in a client authentication certificate requested by a user account` | طلب مستخدمٌ شهادة لمصادقة العميل تذكر اسم مضيف. |
| `SID … is in the SID extension of the certificate that … requested (request …)` | معرّف SID في امتداد SID أو في SAN URL يخص حسابًا آخر، بحسب شهادة ذلك الحساب نفسه في قاعدة البيانات. |
| `SID … differs from SID … in the SID extension of the requester's certificate of request …` | تحمل شهادات مقدّم الطلب نفسه معرّف SID آخر. |
| `SID … is a domain's built-in Administrator account (RID 500)` | ينتهي SID بـ `-500`، ومقدّم الطلب ليس حسابًا اسمه `Administrator`، ولا توجد شهادة في قاعدة البيانات تبيّن لمن يعود. |
| `SAN URL SID … differs from the SID extension …` | تذكر الشهادة معرّفَي SID مختلفين. |
| `The SAN request attribute asked for … (…)` | طلبت السمة `SAN` اسم UPN أو اسم DNS أو SID URL لا يخص مقدّم الطلب، مع بيان ما إذا كانت الشهادة الصادرة تحمله. |
| `Submitted by … on behalf of …` | الجهة المرسِلة ليست مقدّم الطلب. |
| `SAN UPN … matches the CA record …` | يتطابق SAN مع UPN المسجّل لكنه يختلف عن طلب سابق للحساب نفسه أو يختلف عن اسم الحساب بطريقة مريبة (راجع التنبيهات أعلاه). تحقّق من تغيير UPN قبل التسجيل. |

## قوائم إبطال الشهادات (CRL) { #crls }

أضف `--crl-output` إلى `-o` لحفظ جدول `CRLs` في ملف مستقل بالتنسيق نفسه، في صف لكل قائمة حتى الفارغة. يكتب `auto-parse` الملف `Accounts/CertLog-CRLs.csv` أو ما يعادله بصيغة JSON. يعرض `super-timeline` النشر الأول والمحاولة الأخيرة إن اختلف وقتها، ويتجاوز الأوقات المجدولة.

| الحقل | التفسير |
|---|---|
| `IssuerDN`, `CA-KeyID`, `CRL-RowID`, `PartitionIndex`, `CRL-Number`, `Kind`, `MinBase` | الجهة المصدرة ومفتاحها والصف والقسم ورقم القائمة ونوعها وأدنى رقم أساسي. |
| `ThisUpdateTime`, `NextUpdateTime`, `EffectiveTime`, `PropagationCompleteTime` | الصلاحية ووقت السريان والوقت المتوقع لاكتمال الانتشار. |
| `ThisPublishTime`, `LastPublishTime`, `NextPublishTime` | أول نشر وآخر محاولة وموعد النشر التالي. |
| `PublishAttempts`, `PublishFlags`, `PublishFlagsValue`, `PublishStatusCode`, `PublishError` | المحاولات والأعلام والقيمة الخام والحالة والتفاصيل. الصفر يعني أن المرجع أفاد بالنجاح. |
| `EntryCount`, `SerialNumbers`, `RemovedSerialNumbers` | العدد المسجّل والأرقام التسلسلية وما أُزيل منها. |
| `SHA256`, `SourceFile`, `Problems` | بصمة القائمة المرمّزة وقاعدة المصدر وأخطاء القراءة. |

قارن الرقم التسلسلي بالقائمة الأساسية وقوائم التغييرات ذات الصلة. قد تعني الإزالة (السبب 8) رفع التعليق. تظهر أول 65,536 قيمة لكل قائمة مع تنبيه عند الاقتطاع. لا يتحقق Juntei من التوقيع. حد قراءة القيم الطويلة هو 16 MiB لكل صف. تحقّق من أخطاء القراءة قبل استنتاج غياب رقم تسلسلي من قائمة كبيرة.

## سلوك الجدول الزمني { #timeline-behavior }

يحفظ `auto-parse` السجلات بوصفها `Accounts/CertLog.csv` (أو `.json`/`.jsonl`) ويضيفها إلى الجدول الزمني المدمج `-j`؛
ويحوّل `-Z` كل حقول الوقت، بما فيها `NotBefore` و`NotAfter`. وينشئ `super-timeline` ما يصل إلى ثلاثة أحداث لكل طلب،
مع مقدّم الطلب بوصفه المستخدم، وأول SAN UPN بوصفه المسار، وإلا فأول اسم DNS في SAN، وإلا فالموضوع:

| الحقل | الحدث |
|---|---|
| `SubmittedTime` | `AD CS certificate request submitted` |
| `ResolvedTime` | `AD CS certificate issued`، أو `AD CS certificate request denied`، أو `AD CS certificate request failed`، أو `AD CS certificate request resolved` للمآلات الأخرى |
| `RevokedTime` | `AD CS certificate revoked` |

وتبقى فترة الصلاحية ووقت سريان الإبطال وملاحظات الهوية في التفاصيل.

## استراتيجية التحقيق { #investigation-strategy }

1. ابدأ بعدد شهادات مصادقة العميل لهوية أخرى في الملخص، واقرأ `IdentityNotes` و`Template` و`RequestAttributes`
   في تلك السجلات.
2. للشهادة المشبوهة، ابحث في سجلات أحداث Security على وحدات التحكم بالمجال عن مصادقة Kerberos بها (الحدث 4768 مع
   حقول الشهادة) وعن عمليات تسجيل الدخول عبر Schannel، وابحث عن الرقم التسلسلي وبصمة الإبهام في الأدلة الأخرى.
3. تحقق من القوالب التي استُخدمت مع السمة `SAN` أو مع موضوع يحدده المسجَّل، ومن الحسابات التي طلبتها؛ وقارن ذلك
   بإعدادات القوالب في Active Directory.
4. قارن `Caller` و`Requester` لكشف نشاط وكلاء التسجيل، وراجع `DispositionMessage` لمعرفة الطلبات التي أعاد مدير
   الشهادات إرسالها.
5. تحقق مما إذا كانت الشهادات المشبوهة قد أُبطلت (`RevokedTime`)، وما إذا نُشرت منذ ذلك الحين قائمة CRL تدرجها.

## الإصدارات المختبرة { #tested-versions }

تستخدم الاختبارات قاعدة بيانات عامة لمرجع مصدق يعمل بنظام Windows Server 2019 من اختبارات fox-it/dissect.database،
فيها ثلاثة طلبات ESC1، وقاعدة بيانات اصطناعية كتبها محرك ESE الخاص بـ Windows 11 نفسه بالبنية ذاتها، وتُركت غير متسقة
مع سجلات معاملاتها. وقورن كل حقل من كل طلب بقراءة أجرتها dissect.database وحزمة `cryptography` في Python؛ راجع
[التحقق من المحللات](../resources/validation.md#ad-cs-certification-authority-database).

## مزيد من التفاصيل { #further-details }

- [Microsoft: MS-CSRA, Certificate Services Remote Administration Protocol](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/)
- [Microsoft: KB5014754، تغييرات المصادقة المستندة إلى الشهادات على وحدات التحكم بالمجال في Windows](https://support.microsoft.com/en-us/topic/kb5014754-certificate-based-authentication-changes-on-windows-domain-controllers-ad2c23b0-15d8-4340-a468-4d4f3b188f16)
- [Microsoft: certutil](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/certutil)
- [SpecterOps: Certified Pre-Owned](https://specterops.io/wp-content/uploads/sites/3/2022/06/Certified_Pre-Owned.pdf)
- [fox-it/dissect.database](https://github.com/fox-it/dissect.database)
- [Velociraptor: Windows.ADCS.CertificateAuthority.EDB](https://docs.velociraptor.app/exchange/artifacts/pages/windows.adcs.certificateauthority.edb/)
- [تسجيل وصول المستخدمين (UAL)](ual.md): عملاء دور المرجع المصدق، حسب اليوم
- [Microsoft MS-CSRA §3.1.1.4.1](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/57f94966-f12a-479b-8ba6-f085704f274e)
- [Microsoft MS-CSRA §3.1.1.4.2](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/814bb512-c0be-4812-867c-c2603a12ac8c)
- [RFC 5280 §5.3.1](https://www.rfc-editor.org/rfc/rfc5280.html#section-5.3.1)
- [Microsoft AD CS · DBDirectory](https://learn.microsoft.com/en-us/troubleshoot/windows-server/certificates-and-public-key-infrastructure-pki/move-certificate-server-database-log-files)
