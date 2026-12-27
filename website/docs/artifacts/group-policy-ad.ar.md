# نهج المجموعة في Active Directory { #group-policy-in-active-directory }

## كيف يُخزَّن نهج المجموعة { #how-group-policy-is-stored }

يتكون كائن نهج المجموعة (Group Policy object أو GPO) من جزأين:

- **حاوية نهج المجموعة** (Group Policy container أو GPC)، وهي كائن `groupPolicyContainer` في قسم المجال
  (domain partition) من Active Directory، تحت `CN=Policies,CN=System,<domain>`. وتحتفظ باسم GPO (وهو
  معرّف GUID الخاص به)، واسمه المعروض، وحالته (`flags`: القيمة 1 تعطّل إعدادات المستخدم، و2 تعطّل إعدادات
  الكمبيوتر)، وإصداره (`versionNumber`: إصدار المستخدم في البتات الـ 16 العليا، وإصدار الكمبيوتر في البتات
  الـ 16 الدنيا)، وملحقات جانب العميل (client-side extensions) التي يحتاجها كل نصف
  (`gPCMachineExtensionNames` و`gPCUserExtensionNames`)، وعامل تصفية WMI الخاص به (`gPCWQLFilter`)،
  وأذوناته؛
- **قالب نهج المجموعة** (Group Policy template أو GPT)، وهو مجلد `Policies\{GUID}\` في SYSVOL، يُنسخ
  نسخًا متماثلًا إلى كل وحدة تحكم بالمجال. ويحتوي على `GPT.INI` (الإصدار نفسه) وعلى الإعدادات:
  `Registry.pol`، والبرامج النصية، وقالب الأمان `GptTmpl.inf`، وملفات XML الخاصة بتفضيلات نهج المجموعة
  (Group Policy Preferences)، وحزم تثبيت البرامج.

لا يفعل GPO شيئًا حتى يُربط. فالسمة `gPLink` لمجال أو OU أو موقع تسرد كائنات GPO الخاصة به في صورة
إدخالات `[LDAP://<GPO DN>;<options>]`: الخيار 1 يعطّل الارتباط، والخيار 2 يفرضه (enforced). ويحمل
الإدخال الأخير ترتيب الارتباط 1، وهو الأعلى أسبقية. والقيمة 1 في `gPOptions` على حاوية تحظر التوريث (block
inheritance): فلا تعود ارتباطات الحاويات التي فوقها تنطبق، باستثناء المفروضة منها. ويقع الكمبيوتر أو
المستخدم ضمن نطاق الارتباطات الموجودة على مجاله وعلى كل OU فوقه؛ ولا يقرأ عميل نهج المجموعة الارتباطات
الموجودة على حاويات `CN=` مثل `CN=Users` و`CN=Computers`.

لا ينطبق GPO الواقع ضمن النطاق على حساب إلا إذا منحت أذوناته ذلك الحساب كلًّا من **Read** والحق الموسّع
**Apply Group Policy** (تصفية الأمان، security filtering)، وإذا كان له عامل تصفية WMI، فيجب أن يُرجع كل
استعلام في عامل التصفية شيئًا على الكمبيوتر. وافتراضيًا، يملك Authenticated Users كلا الحقين، ويمكن لـ
Domain Admins وEnterprise Admins وSYSTEM تحرير GPO.

<span class="evidence-strength">أفضل استنتاج:</span> تذكر قاعدة البيانات كائنات GPO التي كانت موجودة،
وكيف كانت مرتبطة، ومن كان يستطيع تطبيقها وتحريرها، ومتى تغيّرت كل سمة آخر مرة، وذلك حتى وقت النسخ. وهي
تُظهر الحسابات التي كانت ضمن النطاق وفق هذه القواعد؛ أما أن GPO قد عمل فعلًا على كمبيوتر ما، فتُظهره أدلة
ذلك الكمبيوتر نفسه.

## ما الذي تسجله أجهزة الكمبيوتر { #what-the-computers-record }

يسجل كل كمبيوتر نتيجة آخر معالجة لنهج المجموعة في خلية `SOFTWARE` الخاصة به، تحت
`Microsoft\Windows\CurrentVersion\Group Policy`:

| المفتاح | ما يحتويه |
|---|---|
| `State\Machine` و`State\<user SID>` | الاسم المميز (DN) للحساب وموقعه عند آخر معالجة، وبدايتها ونهايتها (`Extension-List\{00000000-…}`). |
| `State\…\GPO-List\<n>` | كل GPO جرت معالجته: معرّف GUID، والاسم المعروض، والإصدار، والارتباط، وما إذا كان قد رُفض بسبب تصفية الأمان (`AccessDenied`) أو بسبب عامل تصفية WMI الخاص به (`WQLFilterPass`). |
| `History\{CSE}\<n>` و`Shadow\{CSE}\<n>` | كائنات GPO التي طبّقها كل ملحق من ملحقات جانب العميل على الكمبيوتر. |
| `NTUSER.DAT`: `Software\Microsoft\Windows\CurrentVersion\Group Policy\History\{CSE}\<n>` | المعلومات نفسها لمستخدم. |

تحتفظ ذاكرة التخزين المؤقت لنهج المجموعة (`C:\Windows\System32\GroupPolicy\DataStore\<n>\sysvol\<domain>\Policies\{GUID}\`)
بنسخ من مجلدات GPO التي طبّقها الكمبيوتر، ويحتوي `C:\Windows\System32\GroupPolicy\` على النهج المحلي.
ويقرأها Juntei كما يقرأ SYSVOL. ويصف
[دليل ملفات نهج المجموعة وحالة نهج المجموعة في سجل Windows](group-policy.md) هذه المفاتيح والملفات،
ويقرأها `gpo-analysis` بالمحللات نفسها. والمقابل في سجلات الأحداث هو السجل
`Microsoft-Windows-GroupPolicy/Operational`: إذ يسرد الحدثان 5312 و5313 كائنات GPO المطبّقة وتلك التي
استُبعدت بالتصفية مع السبب، مثل `Denied (WMI Filter)` أو `Denied (Security)`. حلّل هذا السجل باستخدام
[Hayabusa](https://github.com/Yamato-Security/hayabusa)؛ فـ `gpo-analysis` لا يقرأ سجلات الأحداث.

## الموقع والجمع { #location-and-collection }

```text
C:\Windows\NTDS\ntds.dit, edb.log, edbNNNNN.log, edb.chk
C:\Windows\Logs\edb*.log
C:\Windows\SYSVOL\domain\Policies\{GUID}\
C:\Windows\SYSVOL_DFSR\domain\Policies\{GUID}\
C:\Windows\System32\config\SOFTWARE
C:\Users\<user>\NTUSER.DAT
C:\Windows\System32\GroupPolicy\
```

قد يختلف مجلد قاعدة البيانات (مساره موجود في خلية `SYSTEM` الخاصة بوحدة التحكم بالمجال، في
`Services\NTDS\Parameters`). اجمع المجلد بأكمله: فقاعدة البيانات تكون مفتوحة ما دامت وحدة التحكم بالمجال
تعمل، ولا توجد أحدث تغييراتها إلا في سجلات المعاملات إلى أن تُكتب في قاعدة البيانات. واجمع SYSVOL من وحدة
التحكم بالمجال نفسها، ومن أجهزة الكمبيوتر الأخرى خليتي `SOFTWARE` و`NTUSER.DAT` مع سجلات المعاملات الخاصة
بهما ومجلد `System32\GroupPolicy`. وراجع [قاعدة بيانات غير متسقة](../commands/gpo-analysis.md#a-dirty-database)
بشأن النسخة التي لم يُعَد تطبيق سجلاتها.

يحدد المفتاح نفسه مجلدي سجلات المعاملات (`Database log files path`) ونقطة التحقق (`DSA Working Directory`)، وقد يكونان على وحدة تخزين أخرى. اجمعهما أيضًا. إذا احتوت البيانات المجمعة على خلية `SYSTEM`، يجد Juntei السجلات هناك.

## قراءة الجداول { #reading-the-tables }

### GPOs { #gpos }

- `Domain` هو مجال GPO. ويَسِم `PartialReplica` نسخة للقراءة فقط في الكتالوج العمومي (global catalog)
  من كائن GPO تابع لمجال آخر: فهي تُسرد، لكن أعدادها وأعمدة SYSVOL والمضيفين الخاصة بها تبقى فارغة (راجع
  حدود التفسير في [gpo-analysis](../commands/gpo-analysis.md)).
- `Status` و`Flags` و`VersionNumber` و`UserVersion` و`ComputerVersion` كما يحتفظ بها AD. والنصف الذي
  إصداره 0 لا يحتوي على إعدادات للعميل (ويعدّ `HalfEmpty` الحسابات التي يستبعدها ذلك).
- يسمّي `MachineExtensions` و`UserExtensions` ملحقات جانب العميل التي يحتاجها النصفان. ولا يشغّل العميل
  عادةً إلا هذه الملحقات.
- `Created` و`Changed` هما `whenCreated` و`whenChanged`. أما `VersionChanged` و`FlagsChanged`
  و`PermissionsChanged` و`MachineExtensionsChanged` و`UserExtensionsChanged`
  و`WMI-FilterLinkChanged` و`FileSysPathChanged` و`NameChanged` فهي آخر تغيير لكل سمة من البيانات الوصفية
  للنسخ المتماثل؛ و`LastChangeDC` هي وحدة التحكم بالمجال التي أجرت أحدثها.
- يعدّ `Links` الارتباطات المفعّلة، ويسرد `LinkedTo` كل الارتباطات. ويعدّ `InScopeUsers`
  و`InScopeComputers` الحسابات الواقعة تحت الارتباطات؛ و`AffectedUsers` و`AffectedComputers` الحسابات
  التي ينطبق عليها GPO. ويعدّ `DeniedBySecurityFiltering` و`NotGranted` و`HalfDisabled`
  و`HalfEmpty` الحسابات الأخرى؛ و`WMI-FilterPass` و`WMI-FilterFail` و`WMI-FilterUnknown` تقديرات
  عامل تصفية WMI.
- مع SYSVOL: `SysvolFolder`، و`SysvolVersion` (مع نصفيه)، و`VersionMismatch`؛ وقد يعني اختلاف إصدار
  `GPT.INI` عن إصدار AD أن SYSVOL حُرّر دون أدوات نهج المجموعة. ويسرد `UnregisteredExtensions` الملحقات
  التي يحتاجها محتوى SYSVOL ولا يدرجها AD.
- مع أجهزة الكمبيوتر المجمّعة: `CacheVersions` (الإصدار في ذاكرة التخزين المؤقت لكل كمبيوتر)،
  و`HostsApplied` و`HostsDenied` و`HostsNotListed` و`HostVersions`؛ ويعدّ `HostVersionDiffers` أجهزة
  الكمبيوتر التي طبّقت إصدارًا غير إصدار AD، وهو ما يساعد على تأريخ التغيير.
- `Tags`: `VersionMismatch`، `NoSysvolFolder`، `Unlinked`، `UnexpectedEditor`، `Deleted`،
  `HostVersionDiffers`، `InTransactionLog`، `UnregisteredExtension`، `VersionZeroWithSettings`،
  `PartialReplica`.

### Links { #links }

صف واحد لكل إدخال `gPLink`، بالترتيب المخزن (`Position`). و`LinkOrder` هو الترتيب الذي تعرضه GPMC
(1 = الأعلى أسبقية، أي الإدخال الأخير). ثم `LinkEnabled` و`Enforced` و`BlockInheritance` (قيمة
`gPOptions` للحاوية) و`Applies`، الذي يذكر ما إذا كان العميل يستخدم الارتباط: فالارتباطات الموجودة على
حاويات محذوفة أو على حاويات `CN=`، والارتباطات المعطّلة، والارتباطات بكائنات GPO مفقودة أو محذوفة لا
تنطبق، ولا يمكن الحسم في ارتباطات المواقع دون اتصال. ويَسِم `DuplicateLink` كائن GPO المدرج مرة أخرى في
`gPLink` نفسه (لا يُحتسب إلا إدخاله الأول). ويَسِم `PartialReplica` الارتباط الموجود على حاوية من
نسخة الكتالوج العمومي لمجال آخر، أو الارتباط بكائن GPO من تلك النسخة، وهو ارتباط لا يُحلَّل؛ أما الارتباط
بكائن GPO من مجال لا تحتفظ به قاعدة البيانات فيكون هدفه `GPO of another domain`. و`LinksChanged`
و`LinksChangedOn` و`LinksVersion` هي آخر
تغيير لـ `gPLink` الخاص بالحاوية؛ و`BlockInheritanceChanged` آخر تغيير لـ `gPOptions` الخاص بها.

### Permissions { #permissions }

صف واحد لكل إدخال في DACL، بالترتيب، وصف للمالك. ويذكر `ApplyGroupPolicy` و`Read` ما إذا كان الإدخال
يمنح الحقوق التي تحتاجها تصفية الأمان؛ ويذكر `CanEdit` و`EditRights` ما إذا كان يسمح للجهة المؤتمنة
(trustee) بتغيير GPO (الكتابة، أو الإنشاء، أو الحذف، أو تغيير الأذونات أو المالك). ويَسِم `UnexpectedEditor`
أي محرّر غير Domain Admins وEnterprise Admins وSYSTEM وCREATOR OWNER، أو أي مالك غير هؤلاء ومجموعة
Administrators وGroup Policy Creator Owners وأعضائها. ولا تنطبق الإدخالات الموسومة بـ `Inherit only` على
GPO نفسه. ويحتاج تحرير إعدادات GPO أيضًا إلى إذن الكتابة في مجلده على SYSVOL، وهو ما لا تسجله قاعدة البيانات.

### Affected { #affected }

صف واحد لكل نصف من GPO وحساب: إعدادات الكمبيوتر لأجهزة الكمبيوتر، وإعدادات المستخدم للمستخدمين. وقيمة
`Status` هي `Applies`، أو `Denied (Apply Group Policy)` أو `Denied (Read)` عندما يستبعد إدخالُ رفضٍ
الحسابَ (أما الحسابات التي لم تُمنح الحق فحسب فتُعدّ فقط). ويرتّب `Precedence` كائنات GPO التي تنطبق على
الحساب (القيمة 1 تفوز عند التعارض). ويذكر `Link` و`LinkOrder` و`LinkEnforced` و`Inheritance`
و`AllLinks` كيف يصل GPO إلى الحساب؛ ويذكر `AllowedBy` و`AllowedChain` أي جهة مؤتمنة تمنح Apply Group
Policy وعبر أي مجموعات، مثل `alice -> CORP\Helpdesk -> CORP\IT`. وقيمة `WMI-FilterResult` هي
`Pass (estimated from AD)` أو `Fail (estimated from AD)` أو `Unknown: <reason>` أو `No WMI filter`،
ويسرد `WMI-FilterBasis` القيم التي جرت مقارنتها. وقيمة `HostEvidence` هي `Confirmed applied` أو
`Denied on host (security filtering)` أو `Denied on host (WMI filter)` أو `Disabled on host` أو
`Applied earlier (extension history only)` أو `Not in the host's applied list` أو `No host evidence`،
مع `HostVersion` و`HostVersionStatus` مقارنةً بـ `AD-Version`.

### Changes { #changes }

صف واحد لكل سمة من سمات GPO، أو حاوية مرتبطة (`gPLink` و`gPOptions` فقط)، أو عامل تصفية WMI. ويعدّ
`Version` تغييرات السمة (1: لم تتغير قط منذ ضبطها). ويذكر `Changed` و`OriginatingDC` متى وأين أُجري آخر
تغيير. وتكون قيمة `InvocationState` هي `retired` عندما تكون وحدة التحكم بالمجال قد أُعطيت منذ ذلك الحين
معرّف استدعاء (invocation ID) جديدًا (بعد استعادة أو بعد إرجاع لقطة جهاز افتراضي)، مع
`InvocationRetiredTime`.

### Settings وFiles { #settings-and-files }

يحتوي `Settings` على سجلات `parse-file group-policy` لكل مجلد GPO، بالأعمدة نفسها (راجع
[ملفات نهج المجموعة](group-policy.md#files))، بعد `Host` (كمبيوتر ذاكرة التخزين المؤقت أو النهج المحلي) و`GPO`
(اسم GPO في AD)، وقبل `Tags`. ويذكر `RecordType` ما الذي قُرئ: `Preference` (مع العنصر في `Section`،
و`Command` و`Parameters` الخاصة بالمهمة)، و`Script`، و`RegistryPolicy`، و`SecurityTemplate`،
و`PolicyMetadata`، وغيرها. و`Changed` هو وقت آخر تغيير لعنصر تفضيلات، بتوقيت UTC وفق MS-GPPREF. وتسمّي
`Tags` ماهية الإعداد (`ImmediateTask`، `ScheduledTask`، `Script`، `LocalAdminChange`، `LocalAccount`،
`LocalGroup`، `cpassword`، `UserRight`، `GroupMembership`، `Service`، `FileCopy`، `Autostart`،
`DefenderPolicy`، `FirewallPolicy`، `CredentialSetting`، `RemoteDesktop`، `Loopback`، `Shortcut`،
`DriveMap`)؛ ولا تقول شيئًا عن النية. ويسرد `Files` كل ملف في المجلدات، مع `Source` (`SYSVOL` أو
`SYSVOL (DfsrPrivate copy)` أو `GP cache on <computer>` أو `Local policy on <computer>`)، وSHA-256 الخاص به،
وأوقات النسخة المجمّعة، والوسمين `ExecutableOrScript` و`SoftwareInstallation`؛ أما أوقات NTFS الخاصة
بالملفات نفسها، فاستخدم `$MFT` الخاص بوحدة التخزين.

### AppliedOnHosts وOrphans وسجلات المعاملات { #appliedonhosts-orphans-and-the-transaction-logs }

يحتوي `AppliedOnHosts` على صف واحد لكل GPO في قوائم كمبيوتر ما، من سجلات
`parse-registry group-policy` (`List`: `State` و`History` و`Shadow` و`DataStore`
و`User History`)، مع `Domain` الخاص بـ GPO، والإصدار المطبّق مقارنةً بإصدار AD، والارتباط، وموقع
الكمبيوتر، ووقت آخر كتابة للمفتاح، وأوقات آخر معالجة. وتكون قيمة `InAD` هي `Yes` أو `Deleted` أو `No`،
أو `Other domain (not analyzed)` لكائن GPO من مجال لا تحتفظ به قاعدة البيانات كاملًا. ويسرد `Orphans`،
مع `Domain` الخاص بـ GPO، القيم `SYSVOL folder without a GPO in ntds.dit`
و`SYSVOL folder of a deleted GPO` و`GPO without a SYSVOL folder` و`Link to a GPO that isn't in ntds.dit`
و`Link to a deleted GPO` و`Applied on a host but not in ntds.dit`
و`In a host's Group Policy cache but not in ntds.dit`. وفي حالة GPO خبيث، قد يكون مثل هذا الصف هو الدليل
الوحيد. ويعدّ `TransactionLogHits` كل معرّف GUID لـ GPO في كل سجل معاملات، بترميزي UTF-16 وASCII؛ وبالنسبة
إلى معرّف GUID غير موجود في `ntds.dit`، قد لا يوجد كائن GPO إلا في السجل الذي لم يُعَد تطبيقه.

## تحذيرات للمحلل { #analyst-cautions }

- تعكس الجداول نسخة قاعدة البيانات. فعضويات المجموعات المزالة والارتباطات السابقة والقيم السابقة قد
  زالت؛ ولا تحتفظ البيانات الوصفية للنسخ المتماثل إلا بآخر تغيير لكل سمة.
- تؤثر ساعة وحدة التحكم بالمجال وتأخر النسخ المتماثل في كل وقت في الدليل (directory). ويسمّي `OriginatingDC`
  وحدة التحكم بالمجال التي أُجري عليها التغيير، لا الحساب الذي أجراه؛ أما سجل أحداث Security (الحدث 5136
  مع تدقيق تغييرات الدليل) فيمكنه ذلك.
- يقدّر `Affected` النطاق دون اتصال. فلا يمكن الحسم في المواقع، ومعالجة الاسترجاع (loopback processing)،
  والاستهداف على مستوى العنصر، ومعظم عوامل تصفية WMI، والكمبيوتر الذي كان مطفأً أو غير متصل لم يطبّق شيئًا.
- قيم `cpassword` في GPP مشفرة بمفتاح نشرته Microsoft ‏(MS14-025): تعامل مع أي صف `cpassword`
  على أنه بيانات اعتماد مكشوفة، أيًّا كان التاريخ.
- تبقى كائنات GPO المحذوفة في `CN=Deleted Objects` بسمات قليلة إلى أن تُزال نهائيًا (purge)؛ وعادةً ما
  يُحذف مجلدها على SYSVOL معها.
