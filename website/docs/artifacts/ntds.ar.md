# حسابات Active Directory { #active-directory-accounts }

## ما الذي تسجله قاعدة البيانات { #what-the-database-records }

تحتفظ وحدة التحكم بالمجال بنسختها من Active Directory في `ntds.dit`، وهي قاعدة بيانات ESE. وكل كائن في
المجال صفٌّ في `datatable` الخاص بها: المستخدمون، وأجهزة الكمبيوتر، والمجموعات، وحسابات الخدمة المُدارة
(managed service accounts)، وحسابات الثقة (trust accounts)، وكيانات الأمان الخارجية (foreign security
principals) التي تمثّل حسابات المجالات الأخرى والهويات المعروفة (well-known identities). ويحتفظ الكتالوج
العمومي (global catalog) أيضًا بنسخة جزئية للقراءة فقط من المجالات الأخرى في الغابة (forest). أما عضويات
المجموعات فهي صفوف في `link_table`، صف لكل قيمة في السمة `member` لكل مجموعة.

يسرد `parse-ese ntds` كل كيان أمان (security principal) في قاعدة البيانات، بما فيها المحذوفة، مع:

- هويته: اسم الحساب، وUPN، وSID، وRID، والاسم المميز (distinguished name)، ومعرّف GUID للكائن
- حالة حسابه: أعلام `userAccountControl` بأسمائها، و`adminCount`، والمجموعة الأساسية، ونطاق المجموعة
  ونوعها، وأسماء SPN، والتفويض (delegation)
- وصفه، واسم المضيف، ونظام التشغيل
- أوقاته: الإنشاء، والتغيير، وضبط كلمة المرور، ونوعا آخر تسجيل دخول، وآخر كلمة مرور خاطئة، وانتهاء الصلاحية،
  والحذف
- عضوياته المباشرة في المجموعات بالاسم وSID، مع وقت إضافة كل منها، والعضويات التي أُزيلت منذ ذلك الحين مع
  وقت إزالتها

ويجيب عن أسئلة مثل: ما الحسابات التي أُنشئت أو حُذفت في وقت قريب من الاختراق، وأي الحسابات يُسمح لها
بالتفويض، وأيها موسوم بأنه محمي عبر `adminCount`، وأي الحسابات سجّلت الدخول على وحدة التحكم بالمجال هذه
ومتى، ومن أُضيف إلى مجموعة ذات امتيازات ومتى.

لا تُقرأ أبدًا تجزئات كلمات المرور، ولا سجلات كلمات المرور السابقة، ولا مفاتيح Kerberos، ولا كلمات مرور
علاقات الثقة، ولا غيرها من الأسرار. راجع [الأسرار](#secrets).

## الموقع والجمع { #location-and-collection }

```text
C:\Windows\NTDS\ntds.dit, edb.log, edbNNNNN.log, edb.chk
C:\Windows\Logs\edb*.log
C:\Windows\System32\config\SYSTEM
```

قد يختلف مجلد قاعدة البيانات: إذ تحدده خلية `SYSTEM` الخاصة بوحدة التحكم بالمجال في
`Services\NTDS\Parameters`، مع مجلدي سجلات المعاملات ونقطة التحقق، وقد يكونان على وحدة تخزين أخرى.
اجمع المجلد بأكمله مع السجلات. فقاعدة البيانات تكون مفتوحة ما دامت وحدة التحكم بالمجال تعمل، لذا تكون النسخة
المأخوذة من نسخة الظل لوحدة التخزين (volume shadow copy) غير متسقة (dirty) عادةً: فأحدث تغييراتها لا توجد إلا
في السجلات. ويعيد Juntei تشغيلها في الذاكرة كما هو موضح في [إعادة تشغيل سجلات ESE](../commands/ese-recover.md).
أما النسخة المأخوذة بطريقة التثبيت من الوسائط (`ntdsutil ifm`) فهي متسقة أصلًا.

تحتوي قاعدة البيانات على كل تجزئات كلمات المرور في المجال، مشفّرة بمفتاح محفوظ في خلية `SYSTEM`. ولا يقرؤها
Juntei أبدًا، لكن الملف يظل يحتويها: فخزّنه وشاركه بوصفه أكثر أجزاء الأدلة حساسية.

لكل وحدة تحكم بالمجال نسختها الخاصة. وتتطابق السمات المنسوخة نسخًا متماثلًا بين وحدات التحكم بعد أن يكتمل
النسخ المتماثل؛ أما السمات التي لا تُنسخ، مثل `lastLogon` و`badPasswordTime`، فتختلف، لذا اجمع كل وحدات
التحكم بالمجال عندما تكون عمليات تسجيل الدخول مهمة.

يحتفظ مثيل AD LDS ‏(ADAM) بدليله في `adamntds.dit`. ولا يحتوي مخططه على سمات الحسابات، لذا يذكر
`parse-ese ntds` أنه لم يقرأه بدلًا من سرد كائناته.

## تحذيرات للمحلل { #analyst-cautions }

- **تختلف الأوقات في معناها.** تُنسخ `Created` و`PasswordLastSet` و`LastLogonTimestamp`
  و`AccountExpiration` و`DeletionTime` نسخًا متماثلًا: فلكل وحدة تحكم بالمجال القيمة نفسها. أما `LastLogon`
  و`BadPasswordTime` فخاصّتان بوحدة التحكم بالمجال هذه وحدها، و`Changed` هو وقت آخر كتابة لوحدة التحكم
  بالمجال هذه على الكائن، حتى لو كان التغيير قد وصلها بالنسخ المتماثل.
- **يتأخر `LastLogonTimestamp`.** لا يحدّثه Windows إلا عندما تكون القيمة المخزنة أقدم من
  `msDS-LogonTimeSyncInterval` ‏(14 يومًا افتراضيًا، ناقص جزء عشوائي يصل إلى 5 أيام)، لذا قد يتأخر حتى 14
  يومًا عن آخر تسجيل دخول. وهو مخصص للعثور على الحسابات الخاملة، لا لتأريخ تسجيل دخول.
- **قد يعني الوقت الفارغ القيمة 0.** يكتب Windows القيمة 0 لتسجيل دخول أو كلمة مرور خاطئة لم يحدثا قط، ولقيمة
  `accountExpires` التي لا تنتهي أبدًا، وهو ما تعنيه القيمة 0x7FFFFFFFFFFFFFFF أيضًا. ويترك Juntei هذه
  القيم فارغة بدلًا من كتابة 1601 أو 30828. وقيمة 0 في `PasswordLastSet` تعني أن كلمة المرور لم تُضبط قط
  أو أنه يجب تغييرها عند تسجيل الدخول التالي.
- **تفقد الكائنات المحذوفة سماتها.** من دون سلة محذوفات AD ‏(AD Recycle Bin)، يصبح الكائن المحذوف كائنًا
  مختزلًا (tombstone) لا يحتفظ إلا ببعض السمات (منها SID واسم الحساب وآخر حاوية أم) ويفقد عضوياته في
  المجموعات. ومع سلة المحذوفات، يحتفظ الكائن المحذوف بسماته طوال مدة بقاء الكائنات المحذوفة (deleted object
  lifetime، وهي 180 يومًا افتراضيًا) ثم يصبح كائنًا مختزلًا. وتُزال الكائنات المختزلة بعد انقضاء مدة بقائها
  (tombstone lifetime، وهي 180 يومًا افتراضيًا). وقيمة `Deleted` هي `true` في الحالتين.
- **النسخة الجزئية جزئية.** لا تحتفظ نسخة الكتالوج العمومي من مجال آخر إلا بسمات مجموعة السمات الجزئية
  (partial attribute set). وافتراضيًا يستبعد ذلك `PasswordLastSet` و`LastLogon` و`BadPasswordTime`
  و`AdminCount` ونظام التشغيل، ولا تحتفظ بأعضائها إلا المجموعات العامة (universal). ويَسِم `PartialReplica`
  هذه الكيانات؛ فاقرأ وحدة التحكم بالمجال الخاصة بالمجال الآخر نفسه للحصول على البقية.
- **تحتاج أوقات العضوية إلى النسخ المتماثل للقيم المرتبطة.** لا أوقات للعضويات التي أُضيفت قبل أن تستخدم الغابة
  النسخ المتماثل للقيم المرتبطة (linked value replication، المستوى الوظيفي للغابة Windows Server 2003). وتبقى
  العضوية المُزالة في قاعدة البيانات إلى أن تنقضي مدة بقاء الكائنات المختزلة.
- **`adminCount` لا يزول.** تُضبط قيمته على 1 عندما يكون الحساب عضوًا في مجموعة محمية (protected group)،
  ولا يمسحها Windows عندما يغادر الحساب المجموعة. فهو خيط للتحقيق، لا دليل على عضوية حالية.
- **إعداد التفويض تكوينٌ.** فهو يذكر ما يسمح به Kerberos للحساب، لا أن التفويض قد استُخدم. وللتحقق من
  استخدامه، افحص سجلات أحداث Security على وحدات التحكم بالمجال (الحدثان 4769 و4624).
- **عضويات المجموعات مباشرة.** لا تُوسَّع العضوية عبر المجموعات المتداخلة ولا المجموعة الأساسية: تتبّع
  `MemberOf` إلى سجلات المجموعات، واقرأ `PrimaryGroup`.

## التحليل باستخدام Juntei { #parse-with-juntei }

```text
Usage: juntei parse-ese ntds <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find ntds.dit
  -f, --file <FILE>      Parse one ntds.dit
      --no-log-replay    Read the database without replaying its transaction logs

Output:
  -o, --output <FILE>       Save every security principal
  -t, --output-type <TYPE>  csv, json or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-ese ntds -f NTDS/ntds.dit -o accounts.csv
juntei parse-ese ntds -d evidence/ -o accounts.jsonl -t jsonl
juntei parse-ese ntds -f NTDS/ntds.dit -t jsonl | jq 'select(.Delegation | index("unconstrained"))'
```

CSV هو تنسيق الملف الافتراضي. ومع `-t json` أو `-t jsonl` دون `-o`، تُكتب السجلات إلى stdout. وعند غياب
الخيارين، يُعرض ملخص فقط:

```text
Databases read: 1
Domain controllers: KINGSLANDING
Domains: sevenkingdoms.local, north.sevenkingdoms.local (partial replica)
Security principals: 183 (31 users, 1 computer, 2 domain controllers, 3 trust accounts, 102 groups, 44 foreign security principals)
Deleted: 3
From global catalog partial replicas: 72
Group memberships: 48 in effect, 1 removed
Problems: 0
```

ويذكر الملخص أيضًا ما إذا كانت السجلات قد أُعيد تشغيلها، ويسرد قواعد بيانات AD LDS، والملفات التي ليست قواعد
بيانات Active Directory، والمشكلات. أضف `-C` لاستبدال ناتج موجود. ولا يُكتب الإخراج أبدًا فوق أحد ملفات
الإدخال، حتى مع `-C`.

يكتب Juntei سجلًا واحدًا لكل كيان أمان، بترتيب قاعدة البيانات، قاعدةً تلو الأخرى. ويأتي النوع من فئات الكائن
(object classes)، ومن `userAccountControl` بالنسبة إلى الحسابات: فالكمبيوتر الذي يحمل `server_trust_account`
وحدة تحكم بالمجال، والذي يحمل `partial_secrets_account` وحدة تحكم بالمجال للقراءة فقط، والمستخدم الذي يحمل
`interdomain_trust_account` حساب ثقة. أما كائنات الفئات الأخرى، مثل جهات الاتصال (contacts) وكائنات
`trustedDomain`، فليست كيانات أمان وتُستبعد.

تحتفظ قاعدة البيانات التي تتعذر قراءتها كاملة بما قُرئ منها: فالملف المقتطع أو التالف يعطي الكيانات الموجودة
في الصفحات التي أمكن قراءتها، أو رسالة توضح سبب كونه ليس قاعدة بيانات Active Directory. ولا يتوقف Juntei
أبدًا بسبب التلف.

## حقول الإخراج { #output-fields }

تُضم القوائم بالفاصل `|` في CSV، وهي مصفوفات في JSON وJSONL. والأوقات بتوقيت UTC بتنسيق RFC 3339.

| الحقل | التفسير |
|---|---|
| `Domain` | اسم DNS للمجال الذي ينتمي إليه الكيان. فارغ لكيانات الأمان المعروفة (well-known security principals) في قسم التكوين (configuration partition). |
| `AccountName` | `sAMAccountName`. وتنتهي حسابات الكمبيوتر وحسابات الخدمة المُدارة وحسابات الثقة بالرمز `$`. فارغ لكيانات الأمان الخارجية. |
| `UserPrincipalName` | `userPrincipalName`، عند ضبطه. |
| `ObjectType` | `User`، أو `Computer`، أو `Domain controller`، أو `Read-only domain controller`، أو `Managed service account`، أو `Group managed service account`، أو `Delegated managed service account`، أو `Trust account`، أو `Group`، أو `Foreign security principal`. |
| `ObjectClass` | أكثر فئات الكائن تحديدًا، مثل `user` أو `inetOrgPerson` أو `computer` أو `msDS-GroupManagedServiceAccount`. |
| `SID` | `objectSid`. |
| `RID` | المعرّف النسبي (relative identifier) في SID، لمعرّفات SID التي تحتوي على سلطتين فرعيتين (subauthorities) أو أكثر. |
| `DistinguishedName` | الاسم المميز (DN) للكائن، مبنيًا من شجرة قاعدة البيانات، مع تهريب الفواصل والأحرف الخاصة الأخرى. ويقع DN للكائن المحذوف تحت `CN=Deleted Objects` ويحمل اسمه `\0ADEL:<GUID>`. |
| `ObjectGUID` | `objectGUID`. |
| `Deleted` | `true` للكائن المحذوف (`isDeleted`)، سواء كان كائنًا مختزلًا (tombstone) أو في سلة المحذوفات. |
| `Enabled` | `false` عندما يحتوي `userAccountControl` على `disabled`. فارغ للمجموعات وكيانات الأمان الخارجية. |
| `UserAccountControlFlags` | أعلام `userAccountControl` بأسمائها: `script`، `disabled`، `home_directory_required`، `locked_out`، `password_not_required`، `password_cant_change`، `encrypted_text_password_allowed`، `temporary_duplicate_account`، `normal_account`، `interdomain_trust_account`، `workstation_trust_account`، `server_trust_account`، `dont_expire_password`، `mns_logon_account`، `smartcard_required`، `trusted_for_delegation`، `not_delegated`، `use_des_key_only`، `dont_require_preauth`، `password_expired`، `trusted_to_auth_for_delegation`، `no_auth_data_required`، `partial_secrets_account` و`use_aes_keys`. وتُكتب البتات الأخرى بالنظام الست عشري. ويحسب Windows العلمين `locked_out` و`password_expired` عند الطلب، ولا يُبقيهما محدَّثين في القيمة المخزنة. |
| `UserAccountControl` | القيمة المخزنة رقمًا. |
| `AdminCount` | `adminCount`: القيمة 1 عندما يكون الحساب عضوًا، أو كان عضوًا، في مجموعة محمية. |
| `PrimaryGroupID` | `primaryGroupID`: معرّف RID للمجموعة الأساسية للحساب (513 Domain Users، و515 Domain Computers، و516 Domain Controllers). |
| `PrimaryGroup` | اسم المجموعة الأساسية، عندما تحتوي عليها قاعدة البيانات. |
| `GroupType` | نطاق المجموعة ونوعها: `builtin` أو `global` أو `domain_local` أو `universal` (و`app_basic` أو `app_query`)، ثم `security` أو `distribution`. |
| `ServicePrincipalNames` | `servicePrincipalName`. ويمكن لأي مستخدم في المجال طلب تذكرة خدمة (service ticket) لحساب مستخدم له SPN. |
| `Delegation` | `unconstrained` (`trusted_for_delegation`)، و`protocol_transition` (`trusted_to_auth_for_delegation`)، و`constrained` (عند ضبط `msDS-AllowedToDelegateTo`)، و`resource_based` (عند ضبط `msDS-AllowedToActOnBehalfOfOtherIdentity`). |
| `AllowedToDelegateTo` | خدمات التفويض المقيّد (constrained delegation)، من `msDS-AllowedToDelegateTo`. |
| `AllowedToActOnBehalfOf` | المرشحون المباشرون للتفويض المستند إلى الموارد في `msDS-AllowedToActOnBehalfOfOtherIdentity` بصيغة `name (SID)` أو SID. يفحص Juntei حق الوصول للتحكم وإدخالات الرفض المباشرة المنطبقة. قد تغيّر عضوية المجموعات والأذونات المشروطة الوصول الفعلي. |
| `Description` | `description`. |
| `HostName` | السمة `dNSHostName` للكمبيوتر. |
| `OperatingSystem`، `OperatingSystemVersion` | السمتان `operatingSystem` و`operatingSystemVersion` للكمبيوتر، كما كتبهما الكمبيوتر آخر مرة. |
| `Created` | `whenCreated`: وقت إنشاء الكائن، على وحدة التحكم بالمجال التي أنشأته (بثوانٍ كاملة). |
| `Changed` | `whenChanged`: وقت آخر كتابة لوحدة التحكم بالمجال هذه على الكائن (بثوانٍ كاملة). |
| `PasswordLastSet` | `pwdLastSet`. فارغ للقيمة 0: لم تُضبط كلمة المرور قط، أو يجب تغييرها عند تسجيل الدخول التالي. |
| `LastLogon` | `lastLogon`: آخر تسجيل دخول عالجته وحدة التحكم بالمجال هذه. لا يُنسخ نسخًا متماثلًا. |
| `LastLogonTimestamp` | `lastLogonTimestamp`: آخر تسجيل دخول منسوخ نسخًا متماثلًا، متأخر حتى 14 يومًا. |
| `BadPasswordTime` | `badPasswordTime`: آخر كلمة مرور خاطئة جُرّبت على وحدة التحكم بالمجال هذه. لا يُنسخ نسخًا متماثلًا. |
| `AccountExpiration` | `accountExpires`، عندما تكون تاريخًا. فارغ للقيمة 0 ولقيمة "أبدًا" (0x7FFFFFFFFFFFFFFF). |
| `DeletionTime` | وقت حذف الكائن: الوقت في البيانات الوصفية للنسخ المتماثل الخاصة بسمته `isDeleted`، من وحدة التحكم بالمجال التي حُذف عليها (بثوانٍ كاملة). |
| `LastKnownParent` | الحاوية التي كان فيها الكائن المحذوف قبل حذفه. |
| `MemberOf`، `MemberOfSID` | المجموعات التي يكون الكيان عضوًا مباشرًا فيها الآن، بالاسم وSID. والأسماء بصيغة `DOMAIN\name` لكيانات المجال، و`BUILTIN\name` للمجموعات المضمّنة، وكما يعرضها Windows للهويات المعروفة. |
| `MemberOfAddedTime` | لكل مجموعة في `MemberOf`، آخر وقت أُضيفت فيه العضوية (البيانات الوصفية للنسخ المتماثل الخاصة بقيمة `member`). فارغ للعضوية التي أُضيفت قبل النسخ المتماثل للقيم المرتبطة. |
| `RemovedFrom`، `RemovedFromSID` | المجموعات التي أُزيل منها الكيان، والتي لا تزال قاعدة البيانات تحتفظ بقيمها المُزالة. وتُسرد هنا أيضًا القيمة المُعطّلة (`link_deactivetime`)، التي لا توجد في أي عينة عامة. |
| `RemovedFromAddedTime` | لكل مجموعة في `RemovedFrom`، أول وقت أُضيفت فيه العضوية. |
| `RemovedFromTime` | لكل مجموعة في `RemovedFrom`، وقت إزالة العضوية. فارغ للقيمة المُعطّلة. |
| `Members`، `MemberSID` | الأعضاء المباشرون للمجموعة الآن، بالاسم وSID. ويُخزَّن العضو القادم من مجال آخر أو الهوية المعروفة بوصفه كيان أمان خارجيًا: ويسمّيه Juntei باسم الحساب الذي يحمل SID نفسه عندما تحتوي عليه قاعدة البيانات (في النسخة الجزئية للكتالوج العمومي)، أو باسمه المعروف، وإلا فبمعرّف SID الخاص به. |
| `PartialReplica` | `true` للكيان القادم من نسخة جزئية للقراءة فقط في الكتالوج العمومي لمجال آخر. |
| `SourceDC` | وحدة التحكم بالمجال التي تعود إليها قاعدة البيانات هذه. |
| `SourceFile` | قاعدة البيانات، نسبةً إلى مجلد الإدخال. |
| `Problems` | قيمة تعذّرت قراءتها، مثل واصف أمان تالف للتفويض أو بيانات وصفية تالفة للنسخ المتماثل. لا تُخفِها. |

تحتفظ JSON وJSONL بالحقول نفسها: `RID` و`UserAccountControl` و`AdminCount` و`PrimaryGroupID`
أرقام، و`Deleted` و`Enabled` و`PartialReplica` قيم منطقية (Boolean)، والقوائم مصفوفات، والقيم الفارغة
`null`.

## الأسرار { #secrets }

يستبعد Juntei أعمدة هذه السمات من كل جدول يقرؤه ويفرّغها في كل صف، قبل فك ترميز أي قيمة: `unicodePwd`،
`dBCSPwd`، `ntPwdHistory`، `lmPwdHistory`، `supplementalCredentials`، `currentValue`، `priorValue`،
`trustAuthIncoming`، `trustAuthOutgoing`، `initialAuthIncoming`، `initialAuthOutgoing`، `pekList`،
`msDS-ExecuteScriptPassword`، `msDS-ManagedPassword`، `msFVE-RecoveryPassword`،
`msFVE-KeyPackage`، `msTPM-OwnerInformation`، `msTPM-OwnerInformationTemp`،
`msPKIDPAPIMasterKeys`، `msPKIAccountCredentials`، `userPassword`، `unixUserPassword`، وكلمات مرور LAPS
(`ms-Mcs-AdmPwd`، `msLAPS-Password`، `msLAPS-EncryptedPassword`،
`msLAPS-EncryptedPasswordHistory`، `msLAPS-EncryptedDSRMPassword`،
`msLAPS-EncryptedDSRMPasswordHistory`). وتتحقق الاختبارات من أنه لا تصل أي قيمة من قيمها إلى إخراج CSV
أو JSON أو JSONL ولا إلى الملخص.

## التحليل التلقائي { #automatic-parsing }

يشغّل `auto-parse` الأمر `parse-ese ntds` على كل كمبيوتر مجمّع يحتوي على `ntds.dit`، ويحفظ السجلات بوصفها
`LateralMovement/NTDS.csv` (أو `.json`/`.jsonl`)، بجانب جداول `GPO-<Table>` الخاصة بـ
[`gpo-analysis`](../commands/gpo-analysis.md). وعندما تحدد خلية `SYSTEM` الخاصة بالكمبيوتر قاعدة بيانات
على وحدة تخزين أخرى من البيانات المجمّعة، تُقرأ تلك القاعدة. وتُجهّز صور VHDX وE01 قاعدة البيانات وسجلاتها
مؤقتًا.

## سلوك الجدول الزمني { #timeline-behavior }

ينشئ `super-timeline` هذه الأحداث لكل كيان أمان، مع اسم حسابه بوصفه المستخدم (للحسابات)، والاسم المميز DN
بوصفه المسار، ونوعه ومجاله وSID وأعلامه وتفويضه في التفاصيل:

| الحدث | المصدر |
|---|---|
| `<kind> created (whenCreated)` | `Created` |
| `Password last set (pwdLastSet)` | `PasswordLastSet` |
| `Last logon on this domain controller (lastLogon)` | `LastLogon` |
| `Last logon, replicated (lastLogonTimestamp, up to 14 days behind)` | `LastLogonTimestamp` |
| `Account expires (accountExpires)` | `AccountExpiration`، فقط عندما تكون تاريخًا |
| `<kind> deleted (isDeleted replication metadata)` | `DeletionTime` |
| `Added to group <group> (member value metadata)` | `MemberOfAddedTime` |
| `First added to group <group> (member value metadata)` | `RemovedFromAddedTime` |
| `Removed from group <group> (member value metadata)` | `RemovedFromTime` |

يبقى `Changed` و`BadPasswordTime` في السجلات دون أن يصبحا أحداثًا. وتاريخ انتهاء الصلاحية موعد نهائي مُكوَّن،
لا حدث وقع.

## استراتيجية التحقيق { #investigation-strategy }

1. رتّب حسب `Created` و`DeletionTime` حول وقت الحادث: الحسابات التي أنشأها متسلل وأزالها، وحسابات
   الكمبيوتر غير المتوقعة (افتراضيًا يمكن لأي مستخدم في المجال إضافة عشرة منها).
2. اقرأ أوقات العضوية في المجموعات ذات الامتيازات (Domain Admins وEnterprise Admins وAdministrators
   وBackup Operators وDnsAdmins وما شابهها)، سواء `MemberOfAddedTime` أو أعمدة `RemovedFrom`: فالعضوية
   القصيرة لا تترك إلا قيمة مُزالة.
3. افحص التفويض: `unconstrained` خارج وحدات التحكم بالمجال، و`protocol_transition`، و`AllowedToActOnBehalfOf`
   على أجهزة الكمبيوتر، إذ يمكن للمتسلل ضبطه للاستيلاء على كمبيوتر.
4. افحص حسابات المستخدمين التي لها `ServicePrincipalNames` (أهداف Kerberoasting)، و`dont_require_preauth`
   (AS-REP roasting)، و`password_not_required`، و`dont_expire_password`.
5. قارن `LastLogon` عبر قواعد بيانات وحدات التحكم بالمجال، وأكّد عمليات تسجيل الدخول بسجلات أحداث Security
   الخاصة بها (4624 و4768 و4769).
6. اربط تغييرات الحسابات بالأحداث 4720 و4726 و4728 و4732 و4756 و4738 على وحدات التحكم بالمجال، وبـ
   [نهج المجموعة في Active Directory](group-policy-ad.md) لتغييرات النهج التي أُجريت في الوقت نفسه.

## الإصدارات المختبرة { #tested-versions }

تتضمن الاختبارات قاعدتي بيانات عامتين: وحدة التحكم بالمجال العاملة بنظام Windows Server 2012 R2 من DFIR
Artifact Museum (غير متسقة، مع سجل معاملاتها)، ووحدة التحكم بالمجال في مختبر GOAD من اختبارات
dissect.database ‏(Windows Server 2019، وهي كتالوج عمومي يحمل نسخة جزئية من مجال فرعي، مع ثلاث علاقات ثقة،
وكائنات محذوفة، وعضوية مجموعة مُزالة). ويطابق كل عمود لكل كيان أمان فيهما، وفي العينتين `large` و`fve` من
dissect.database ‏(41,439 كيانًا إضافيًا)، قراءةً مستقلة باستخدام dissect.database، مع تحقق قارئ ESE في
impacket من صفوف `link_table`. واختُبرت أيضًا قاعدة بيانات AD LDS ونسخ تالفة. راجع
[التحقق من المحللات](../resources/validation.md#active-directory-accounts).

لا توجد قاعدة بيانات عامة تحتوي على تفويض مقيّد أو تفويض قائم على الموارد، أو حساب خدمة مُدار للمجموعة (group
managed service account)، أو حساب له تاريخ انتهاء صلاحية. وتغطيها اختبارات الوحدات بقيم اصطناعية.

## مزيد من التفاصيل { #further-details }

- [نهج المجموعة في Active Directory](group-policy-ad.md): كائنات GPO في قاعدة البيانات نفسها
- [إعادة تشغيل سجلات ESE](../commands/ese-recover.md): كيف يُعثر على سجلات المعاملات ويُعاد تشغيلها
- [حسابات SAM المحلية](sam.md): الحسابات المحلية للخوادم الأعضاء ومحطات العمل
- [Microsoft: السمة User-Account-Control](https://learn.microsoft.com/en-us/windows/win32/adschema/a-useraccountcontrol)
- [Microsoft: \[MS-ADTS\] Active Directory Technical Specification](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-adts/d2435927-0999-4c62-8c6d-13ba31a52e1a)
- [Microsoft: \[MS-DRSR\] VALUE_META_DATA_EXT_V1](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-drsr/5c5dbe7f-a9d6-4f8b-ac41-5cfb5b0bb2a5)
- [Microsoft: سلة محذوفات Active Directory](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/get-started/adac/active-directory-recycle-bin)
- [dissect.database](https://github.com/fox-it/dissect.database)
