# Групові політики в Active Directory { #group-policy-in-active-directory }

## Як зберігається групова політика { #how-group-policy-is-stored }

Об'єкт групової політики (GPO) складається з двох частин:

- **контейнер групової політики** (GPC) — об'єкт `groupPolicyContainer` у розділі домену Active Directory,
  у `CN=Policies,CN=System,<domain>`. Він містить ім'я GPO (його GUID), відображуване ім'я, стан
  (`flags`: 1 вимикає параметри користувача, 2 — параметри комп'ютера), версію (`versionNumber`: версія
  користувача у старших 16 бітах, версія комп'ютера в молодших 16 бітах), розширення на стороні клієнта,
  потрібні кожній половині (`gPCMachineExtensionNames`, `gPCUserExtensionNames`), фільтр WMI
  (`gPCWQLFilter`) і дозволи;
- **шаблон групової політики** (GPT) — папка `Policies\{GUID}\` у SYSVOL, що реплікується на кожен
  контролер домену. Він містить `GPT.INI` (ту саму версію) і параметри: `Registry.pol`, скрипти, шаблон
  безпеки `GptTmpl.inf`, XML-файли налаштувань групової політики (Group Policy Preferences) і пакети
  інсталяції програм.

GPO нічого не робить, доки його не зв'язано. Атрибут `gPLink` домену, OU або сайту перелічує його GPO як
записи `[LDAP://<GPO DN>;<options>]`: параметр 1 вимикає посилання, параметр 2 робить його примусовим.
Останній запис має порядок посилання 1 — найвищий пріоритет. `gPOptions` 1 на контейнері блокує
успадкування: посилання контейнерів вище за нього більше не застосовуються, крім примусових. Комп'ютер або
користувач перебуває в області дії посилань свого домену та кожного OU над ним; клієнт групової політики
не читає посилання на контейнерах `CN=`, як-от `CN=Users` і `CN=Computers`.

GPO в області дії застосовується до облікового запису, лише якщо його дозволи надають цьому обліковому
запису і право **Читання**, і розширене право **Застосувати групову політику** (фільтрування безпеки), а
якщо в GPO є фільтр WMI — якщо кожен запит фільтра щось повертає на комп'ютері. За замовчуванням
Authenticated Users мають обидва права, а Domain Admins, Enterprise Admins і SYSTEM можуть редагувати GPO.

<span class="evidence-strength">Найобґрунтованіший висновок:</span> база даних показує, які GPO існували,
як їх було зв'язано, хто міг їх застосовувати та редагувати і коли кожен атрибут востаннє змінювався, на
момент створення копії. Вона показує, які облікові записи потрапляли в область дії за цими правилами; те,
що GPO справді спрацював на комп'ютері, показують власні докази цього комп'ютера.

## Що записують комп'ютери { #what-the-computers-record }

Кожен комп'ютер записує результат своєї останньої обробки групової політики у свій кущ `SOFTWARE`, у
`Microsoft\Windows\CurrentVersion\Group Policy`:

| Ключ | Що містить |
|---|---|
| `State\Machine` і `State\<user SID>` | DN і сайт облікового запису під час останньої обробки, а також її початок і кінець (`Extension-List\{00000000-…}`) |
| `State\…\GPO-List\<n>` | Кожен оброблений GPO: його GUID, відображуване ім'я, версія та посилання, а також чи його відхилило фільтрування безпеки (`AccessDenied`) або фільтр WMI (`WQLFilterPass`) |
| `History\{CSE}\<n>` і `Shadow\{CSE}\<n>` | GPO, які кожне розширення на стороні клієнта застосувало до комп'ютера |
| `NTUSER.DAT`: `Software\Microsoft\Windows\CurrentVersion\Group Policy\History\{CSE}\<n>` | Те саме для користувача |

Кеш групової політики (`C:\Windows\System32\GroupPolicy\DataStore\<n>\sysvol\<domain>\Policies\{GUID}\`)
зберігає копії папок GPO, які застосував комп'ютер, а `C:\Windows\System32\GroupPolicy\` містить локальну
політику. Juntei читає їх так само, як SYSVOL.
[Посібник із файлів групової політики та її стану в реєстрі](group-policy.md) описує ці ключі й файли;
`gpo-analysis` читає їх тими самими парсерами. Відповідником у журналах подій є журнал
`Microsoft-Windows-GroupPolicy/Operational`: події 5312 і 5313 перелічують застосовані GPO та ті, що їх
відфільтровано, із причиною, як-от `Denied (WMI Filter)` або `Denied (Security)`. Аналізуйте його за
допомогою [Hayabusa](https://github.com/Yamato-Security/hayabusa); `gpo-analysis` журналів подій не читає.

## Розташування та збирання { #location-and-collection }

```text
C:\Windows\NTDS\ntds.dit, edb.log, edbNNNNN.log, edb.chk
C:\Windows\Logs\edb*.log
C:\Windows\SYSVOL\domain\Policies\{GUID}\
C:\Windows\SYSVOL_DFSR\domain\Policies\{GUID}\
C:\Windows\System32\config\SOFTWARE
C:\Users\<user>\NTUSER.DAT
C:\Windows\System32\GroupPolicy\
```

Папка бази даних може бути іншою (її шлях записано в кущі `SYSTEM` контролера домену,
`Services\NTDS\Parameters`). Збирайте всю папку: поки контролер домену працює, база даних відкрита, а її
найновіші зміни зберігаються лише в журналах транзакцій, доки їх не буде записано в базу даних. Збирайте
SYSVOL з того самого контролера домену, а з інших комп'ютерів — їхні кущі `SOFTWARE` і `NTUSER.DAT` разом
із журналами транзакцій і папку `System32\GroupPolicy`. Про копію, журнали якої не було відтворено, див.
[«Брудна» база даних](../commands/gpo-analysis.md#a-dirty-database).

Той самий розділ вказує й папки журналів транзакцій (`Database log files path`) і контрольної точки (`DSA Working Directory`), які можуть бути на іншому томі. Збирайте їх теж. Якщо зібрані дані містять кущ `SYSTEM`, Juntei знаходить журнали там.

## Читання таблиць { #reading-the-tables }

### GPOs { #gpos }

- `Domain` — домен GPO. `PartialReplica` позначає копію GPO іншого домену лише для читання в глобальному
  каталозі: її перелічено, але її лічильники та стовпці SYSVOL і комп'ютерів залишаються порожніми (див.
  межі інтерпретації в [gpo-analysis](../commands/gpo-analysis.md)).
- `Status`, `Flags`, `VersionNumber`, `UserVersion` і `ComputerVersion` у тому вигляді, у якому їх
  зберігає AD. Половина з версією 0 не має параметрів для клієнта (`HalfEmpty` підраховує облікові
  записи, які через це залишаються поза дією).
- `MachineExtensions` і `UserExtensions` називають розширення на стороні клієнта, потрібні половинам.
  Зазвичай клієнт запускає лише їх.
- `Created` і `Changed` — це `whenCreated` і `whenChanged`. `VersionChanged`, `FlagsChanged`,
  `PermissionsChanged`, `MachineExtensionsChanged`, `UserExtensionsChanged`,
  `WMI-FilterLinkChanged`, `FileSysPathChanged` і `NameChanged` — остання зміна кожного атрибута за
  метаданими реплікації; найновішу з них зробив контролер домену з `LastChangeDC`.
- `Links` підраховує ввімкнені посилання, а `LinkedTo` перелічує всі посилання. `InScopeUsers` і
  `InScopeComputers` підраховують облікові записи під посиланнями; `AffectedUsers` і `AffectedComputers` —
  ті, до яких застосовується GPO. `DeniedBySecurityFiltering`, `NotGranted`, `HalfDisabled` і
  `HalfEmpty` підраховують решту; `WMI-FilterPass`, `WMI-FilterFail` і `WMI-FilterUnknown` — оцінки
  фільтра WMI.
- Із SYSVOL: `SysvolFolder`, `SysvolVersion` (з її половинами) і `VersionMismatch`; версія в `GPT.INI`,
  відмінна від версії в AD, може означати, що SYSVOL редагували без інструментів групової політики.
  `UnregisteredExtensions` перелічує розширення, потрібні вмісту SYSVOL, яких немає в списках AD.
- Зі зібраними комп'ютерами: `CacheVersions` (версія в кеші кожного комп'ютера), `HostsApplied`,
  `HostsDenied`, `HostsNotListed` і `HostVersions`; `HostVersionDiffers` підраховує комп'ютери, які
  застосували версію, відмінну від версії в AD, що допомагає датувати зміну.
- `Tags`: `VersionMismatch`, `NoSysvolFolder`, `Unlinked`, `UnexpectedEditor`, `Deleted`,
  `HostVersionDiffers`, `InTransactionLog`, `UnregisteredExtension`, `VersionZeroWithSettings`,
  `PartialReplica`.

### Посилання (Links) { #links }

Один рядок на запис `gPLink` у збереженому порядку (`Position`). `LinkOrder` — порядок, який показує
GPMC (1 = найвищий пріоритет, останній запис). `LinkEnabled`, `Enforced`, `BlockInheritance`
(`gPOptions` контейнера) і `Applies`, що вказує, чи використовує клієнт посилання: посилання на видалених
контейнерах і на контейнерах `CN=`, вимкнені посилання та посилання на відсутні або видалені GPO не
застосовуються, а щодо посилань на сайтах офлайн вирішити неможливо. `DuplicateLink` позначає GPO,
повторно вказаний у тому самому `gPLink` (враховується лише його перший запис). `PartialReplica`
позначає посилання на контейнері копії іншого домену в глобальному каталозі або на GPO такої копії, яке не
аналізується; посилання на GPO домену, якого немає в базі даних, має ціль `GPO of another domain`.
`LinksChanged`,
`LinksChangedOn` і `LinksVersion` — остання зміна `gPLink` контейнера; `BlockInheritanceChanged` — остання
зміна його `gPOptions`.

### Дозволи (Permissions) { #permissions }

Один рядок на запис DACL у порядку їх розташування і ще один для власника. `ApplyGroupPolicy` і `Read`
вказують, чи надає запис права, потрібні для фільтрування безпеки; `CanEdit` і `EditRights` — чи дозволяє
він суб'єкту (trustee) змінювати GPO (записувати, створювати, видаляти, змінювати дозволи або власника).
`UnexpectedEditor` позначає редактора, відмінного від Domain Admins, Enterprise Admins, SYSTEM і CREATOR
OWNER, або власника, відмінного від них, групи Administrators, групи Group Policy Creator Owners та її
членів. Записи, позначені `Inherit only`, не застосовуються до самого GPO. Для редагування параметрів GPO
також потрібен доступ на запис до його папки в SYSVOL, який база даних не записує.

### Застосування (Affected) { #affected }

Один рядок на половину GPO та обліковий запис: параметри комп'ютера для комп'ютерів, параметри
користувача для користувачів. `Status` має значення `Applies` або `Denied (Apply Group Policy)` чи
`Denied (Read)`, якщо запис заборони виключає обліковий запис (облікові записи, яким права просто не
надано, лише підраховуються). `Precedence` ранжує GPO, що застосовуються до облікового запису (1 перемагає
в конфліктах). `Link`, `LinkOrder`, `LinkEnforced`, `Inheritance` і `AllLinks` показують, як GPO
доходить до облікового запису; `AllowedBy` і `AllowedChain` — який суб'єкт надає право «Застосувати
групову політику» і через які групи, наприклад `alice -> CORP\Helpdesk -> CORP\IT`. `WMI-FilterResult`
має значення `Pass (estimated from AD)`, `Fail (estimated from AD)`, `Unknown: <reason>` або
`No WMI filter`, а `WMI-FilterBasis` перелічує порівняні значення. `HostEvidence` має значення
`Confirmed applied`, `Denied on host (security filtering)`, `Denied on host (WMI filter)`,
`Disabled on host`, `Applied earlier (extension history only)`, `Not in the host's applied list` або
`No host evidence`, разом із `HostVersion` і `HostVersionStatus` порівняно з `AD-Version`.

### Зміни (Changes) { #changes }

Один рядок на атрибут GPO, контейнера, що на нього посилається (лише `gPLink`, `gPOptions`), або фільтра
WMI. `Version` підраховує зміни атрибута (1: не змінювався відтоді, як його встановлено). `Changed` і
`OriginatingDC` показують, коли і де зроблено останню зміну. `InvocationState` має значення `retired`,
якщо контролер домену відтоді отримав новий ідентифікатор виклику (invocation ID) (після відновлення або
повернення до знімка віртуальної машини), разом з `InvocationRetiredTime`.

### Параметри (Settings) і файли (Files) { #settings-and-files }

`Settings` містить записи `parse-file group-policy` для кожної папки GPO з тими самими стовпцями (див.
[Файли групової політики](group-policy.md#files)), після `Host` (комп'ютер, якому належить кеш або
локальна політика) і `GPO` (назва GPO в AD) та перед `Tags`. `RecordType` показує, що саме прочитано:
`Preference` (з елементом у `Section` і `Command` та `Parameters` завдання), `Script`,
`RegistryPolicy`, `SecurityTemplate`, `PolicyMetadata` тощо. `Changed` — час останньої зміни елемента
налаштувань, за UTC згідно з MS-GPPREF. `Tags` називають, чим є параметр (`ImmediateTask`,
`ScheduledTask`, `Script`, `LocalAdminChange`, `LocalAccount`, `LocalGroup`, `cpassword`,
`UserRight`, `GroupMembership`, `Service`, `FileCopy`, `Autostart`, `DefenderPolicy`,
`FirewallPolicy`, `CredentialSetting`, `RemoteDesktop`, `Loopback`, `Shortcut`, `DriveMap`); про
намір вони нічого не говорять. `Files` перелічує кожен файл папок із `Source` (`SYSVOL`,
`SYSVOL (DfsrPrivate copy)`, `GP cache on <computer>` або `Local policy on <computer>`), його SHA-256,
часовими позначками зібраної копії та тегами `ExecutableOrScript` і `SoftwareInstallation`; для
власних часових позначок NTFS файлів використовуйте `$MFT` тому.

### AppliedOnHosts, Orphans і журнали транзакцій { #appliedonhosts-orphans-and-the-transaction-logs }

`AppliedOnHosts` містить один рядок на GPO у списках комп'ютера, узятий із записів
`parse-registry group-policy` (`List`: `State`, `History`, `Shadow`, `DataStore`, `User History`), із
доменом GPO у `Domain`, застосованою версією порівняно з версією в AD, посиланням, сайтом комп'ютера,
часом останнього запису ключа та часом останньої обробки. `InAD` має значення `Yes`, `Deleted`, `No` або,
для GPO домену, якого база даних не містить повністю, `Other domain (not analyzed)`. `Orphans` перелічує
(із доменом GPO у `Domain`) `SYSVOL folder without a GPO in ntds.dit`, `SYSVOL folder of a deleted GPO`,
`GPO without a SYSVOL folder`, `Link to a GPO that isn't in ntds.dit`, `Link to a deleted GPO`,
`Applied on a host but not in ntds.dit` і `In a host's Group Policy cache but not in ntds.dit`. Для
шкідливого GPO такий рядок може бути єдиним доказом. `TransactionLogHits` підраховує кожен GUID об'єкта
GPO в кожному журналі транзакцій у кодуваннях UTF-16 і ASCII; для GUID, якого немає в `ntds.dit`, об'єкт
GPO може існувати лише у невідтвореному журналі.

## Застереження для аналітика { #analyst-cautions }

- Таблиці відображають копію бази даних. Вилучене членство в групах, попередні посилання та попередні
  значення втрачено; метадані реплікації зберігають лише останню зміну кожного атрибута.
- Годинник контролера домену та затримка реплікації впливають на всі часові позначки каталогу.
  `OriginatingDC` називає контролер домену, на якому зроблено зміну, а не обліковий запис, який її
  зробив; це може показати журнал подій Security (подія 5136 з аудитом змін у каталозі).
- `Affected` оцінює область дії офлайн. Сайти, обробку в режимі замикання, націлювання на рівні елемента
  та більшість фільтрів WMI визначити неможливо, а комп'ютер, який був вимкнений або офлайн, нічого не
  застосовував.
- Значення `cpassword` у GPP зашифровано ключем, який опублікувала Microsoft (MS14-025): вважайте будь-який
  рядок із `cpassword` скомпрометованими обліковими даними, незалежно від дати.
- Видалені GPO залишаються в `CN=Deleted Objects` з невеликою кількістю атрибутів, доки їх не буде остаточно
  видалено; їхню папку в SYSVOL зазвичай видаляють разом із ними.
