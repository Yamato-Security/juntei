# Облікові записи Active Directory { #active-directory-accounts }

## Що записує база даних { #what-the-database-records }

Контролер домену зберігає свою копію Active Directory в `ntds.dit` — базі даних ESE. Кожен об'єкт домену — це
рядок її таблиці `datatable`: користувачі, комп'ютери, групи, керовані облікові записи служб, облікові записи
довіри та зовнішні суб'єкти безпеки, які представляють облікові записи інших доменів і добре відомі
ідентичності. Глобальний каталог містить також часткову копію інших доменів лісу, доступну лише для читання.
Членство в групах — це рядки `link_table`, по одному на кожне значення атрибута `member` кожної групи.

`parse-ese ntds` перелічує всі суб'єкти безпеки в базі даних, включно з видаленими, і для кожного наводить:

- ідентифікацію: ім'я облікового запису, UPN, SID, RID, розрізнювальне ім'я та GUID об'єкта
- стан облікового запису: прапорці `userAccountControl` за назвами, `adminCount`, основну групу, область дії
  та вид групи, SPN і делегування
- опис, ім'я хоста й операційну систему
- час: створення, зміни, встановлення пароля, обидва види останнього входу, останній неправильний пароль,
  закінчення строку дії та видалення
- пряме членство в групах за назвою та SID із часом додавання кожного членства, а також уже вилучене
  членство з часом вилучення

Це допомагає відповісти на такі запитання: які облікові записи було створено або видалено близько часу
вторгнення, які облікові записи можуть делегувати, які позначено як захищені за допомогою `adminCount`, які
облікові записи входили через цей контролер домену й коли, а також кого й коли додали до привілейованої групи.

Хеші паролів, історії паролів, ключі Kerberos, паролі довіри та інші секрети ніколи не читаються. Див.
[Секрети](#secrets).

## Розташування та збирання { #location-and-collection }

```text
C:\Windows\NTDS\ntds.dit, edb.log, edbNNNNN.log, edb.chk
C:\Windows\Logs\edb*.log
C:\Windows\System32\config\SYSTEM
```

Папка бази даних може бути іншою: кущ `SYSTEM` контролера домену вказує її в `Services\NTDS\Parameters`
разом із папками журналів транзакцій і контрольної точки, які можуть бути на іншому томі. Збирайте всю папку
разом із журналами. Поки контролер домену працює, база даних відкрита, тому копія, знята з тіньової копії тому,
зазвичай «брудна»: її найновіші зміни є лише в журналах. Juntei відтворює їх у пам'яті, як описано в
[Відтворення журналів ESE](../commands/ese-recover.md). Копія для встановлення з носія (`ntdsutil ifm`) уже
узгоджена.

База даних містить усі хеші паролів домену, зашифровані ключем, що зберігається в кущі `SYSTEM`. Juntei
ніколи їх не читає, але вони все одно лишаються у файлі: зберігайте й передавайте його як найчутливішу частину
доказів.

Кожен контролер домену має власну копію. Репліковані атрибути збігаються між контролерами, щойно реплікація
надолужить зміни; атрибути, які не реплікуються, як-от `lastLogon` і `badPasswordTime`, різняться, тож коли
важливі входи, збирайте всі контролери домену.

Екземпляр AD LDS (ADAM) зберігає свій каталог в `adamntds.dit`. Його схема не має атрибутів облікових
записів, тому `parse-ese ntds` повідомляє, що не читав його, замість того щоб перелічувати його об'єкти.

## Застереження для аналітика { #analyst-cautions }

- **Значення часу означають різне.** `Created`, `PasswordLastSet`, `LastLogonTimestamp`,
  `AccountExpiration` і `DeletionTime` реплікуються: на кожному контролері домену значення однакове.
  `LastLogon` і `BadPasswordTime` належать лише цьому контролеру домену, а `Changed` — це час, коли цей
  контролер домену востаннє записав об'єкт, зокрема й під час реплікованої зміни.
- **`LastLogonTimestamp` відстає.** Windows оновлює його, лише якщо збережене значення старше за
  `msDS-LogonTimeSyncInterval` (типово 14 днів мінус випадкова частина до 5 днів), тому воно може відставати
  від останнього входу до 14 днів. Воно придатне для пошуку застарілих облікових записів, а не для датування
  входу.
- **Порожній час може означати 0.** Windows записує 0 для входу чи неправильного пароля, яких ніколи не було,
  і для `accountExpires`, строк якого ніколи не настане; те саме означає й 0x7FFFFFFFFFFFFFFF. Juntei залишає
  такі значення порожніми замість 1601 чи 30828. `PasswordLastSet`, що дорівнює 0, означає, що пароль ніколи не
  встановлювали або його треба змінити під час наступного входу.
- **Видалені об'єкти втрачають атрибути.** Без кошика AD видалений об'єкт стає надгробком (tombstone), який
  зберігає лише деякі атрибути (серед них SID, ім'я облікового запису та останній батьківський контейнер) і
  втрачає членство в групах. З кошиком видалений об'єкт зберігає свої атрибути протягом часу життя видалених
  об'єктів (типово 180 днів), а потім стає надгробком. Надгробки вилучаються після закінчення часу життя
  надгробків (типово 180 днів). `Deleted` має значення `true` в обох випадках.
- **Часткова копія неповна.** Копія іншого домену в глобальному каталозі містить лише атрибути з часткового
  набору атрибутів. Типово до нього не входять `PasswordLastSet`, `LastLogon`, `BadPasswordTime`,
  `AdminCount` та операційна система, а членів зберігають лише універсальні групи. `PartialReplica` позначає
  такі суб'єкти безпеки; решту читайте з власного контролера домену того іншого домену.
- **Час членства потребує реплікації зв'язаних значень.** Членство, додане до того, як ліс почав
  використовувати реплікацію зв'язаних значень (функціональний рівень лісу Windows Server 2003), не має часу.
  Вилучене членство лишається в базі даних, доки не мине час життя надгробків.
- **`adminCount` не скидається.** Його встановлюють у 1, коли обліковий запис був у захищеній групі, і Windows
  не очищує його, коли обліковий запис залишає групу. Це підказка, а не поточне членство.
- **Параметр делегування — це конфігурація.** Він показує, що Kerberos дозволяє для облікового запису, а не те,
  що делегування використовувалося. Щоб перевірити використання, перегляньте журнали подій Security
  контролерів домену (події 4769 і 4624).
- **Членство в групах пряме.** Членство через вкладені групи та основну групу не розгортається: переходьте за
  `MemberOf` до записів груп і читайте `PrimaryGroup`.

## Аналіз за допомогою Juntei { #parse-with-juntei }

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

Типовий формат файлу — CSV. З `-t json` або `-t jsonl` без `-o` записи надходять у stdout. Без обох
параметрів відображається лише підсумок:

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

Підсумок також повідомляє, чи було відтворено журнали, і перелічує бази даних AD LDS, файли, які не є базами
даних Active Directory, і проблеми. Додайте `-C`, щоб перезаписати наявний результат. Вивід ніколи не
записується поверх одного з вхідних файлів, навіть із `-C`.

Juntei створює по одному запису на кожен суб'єкт безпеки в порядку бази даних, базу за базою. Вид визначається
за класами об'єкта, а для облікових записів — за `userAccountControl`: комп'ютер із `server_trust_account` — це
контролер домену, комп'ютер із `partial_secrets_account` — контролер домену лише для читання, а користувач з
`interdomain_trust_account` — обліковий запис довіри. Об'єкти інших класів, як-от контакти й об'єкти
`trustedDomain`, не є суб'єктами безпеки й пропускаються.

З бази даних, яку не вдається прочитати повністю, зберігається прочитане: обрізаний або пошкоджений файл дає
суб'єкти безпеки зі сторінок, які вдалося прочитати, або повідомлення про те, чому це не база даних Active
Directory. Пошкодження ніколи не зупиняє Juntei.

## Поля виводу { #output-fields }

У CSV елементи списків об'єднуються через `|`, у JSON і JSONL списки — це масиви. Час подано в UTC у форматі
RFC 3339.

| Поле | Інтерпретація |
|---|---|
| `Domain` | DNS-ім'я домену, до якого належить суб'єкт безпеки. Порожнє для добре відомих суб'єктів безпеки з розділу конфігурації. |
| `AccountName` | `sAMAccountName`. Імена облікових записів комп'ютерів, керованих облікових записів служб і облікових записів довіри закінчуються на `$`. Порожнє для зовнішніх суб'єктів безпеки. |
| `UserPrincipalName` | `userPrincipalName`, якщо задано. |
| `ObjectType` | `User`, `Computer`, `Domain controller`, `Read-only domain controller`, `Managed service account`, `Group managed service account`, `Delegated managed service account`, `Trust account`, `Group` або `Foreign security principal`. |
| `ObjectClass` | Найконкретніший клас об'єкта, як-от `user`, `inetOrgPerson`, `computer` або `msDS-GroupManagedServiceAccount`. |
| `SID` | `objectSid`. |
| `RID` | Відносний ідентифікатор SID для SID, що мають два або більше значень subauthority. |
| `DistinguishedName` | DN об'єкта, побудоване за деревом бази даних, з екранованими комами та іншими спеціальними символами. DN видаленого об'єкта розташоване під `CN=Deleted Objects` і містить в імені `\0ADEL:<GUID>`. |
| `ObjectGUID` | `objectGUID`. |
| `Deleted` | `true` для видаленого об'єкта (`isDeleted`): надгробка або об'єкта в кошику. |
| `Enabled` | `false`, якщо `userAccountControl` містить `disabled`. Порожнє для груп і зовнішніх суб'єктів безпеки. |
| `UserAccountControlFlags` | Прапорці `userAccountControl` за назвами: `script`, `disabled`, `home_directory_required`, `locked_out`, `password_not_required`, `password_cant_change`, `encrypted_text_password_allowed`, `temporary_duplicate_account`, `normal_account`, `interdomain_trust_account`, `workstation_trust_account`, `server_trust_account`, `dont_expire_password`, `mns_logon_account`, `smartcard_required`, `trusted_for_delegation`, `not_delegated`, `use_des_key_only`, `dont_require_preauth`, `password_expired`, `trusted_to_auth_for_delegation`, `no_auth_data_required`, `partial_secrets_account` і `use_aes_keys`. Інші біти записуються в шістнадцятковому вигляді. Windows обчислює `locked_out` і `password_expired` під час запиту й не підтримує їх актуальними в збереженому значенні. |
| `UserAccountControl` | Збережене значення як число. |
| `AdminCount` | `adminCount`: 1, якщо обліковий запис перебуває або перебував у захищеній групі. |
| `PrimaryGroupID` | `primaryGroupID`: RID основної групи облікового запису (513 Domain Users, 515 Domain Computers, 516 Domain Controllers). |
| `PrimaryGroup` | Назва основної групи, якщо вона є в базі даних. |
| `GroupType` | Область дії та вид групи: `builtin`, `global`, `domain_local` або `universal` (а також `app_basic` чи `app_query`), потім `security` або `distribution`. |
| `ServicePrincipalNames` | `servicePrincipalName`. Квиток служби для облікового запису користувача з SPN може запросити будь-який користувач домену. |
| `Delegation` | `unconstrained` (`trusted_for_delegation`), `protocol_transition` (`trusted_to_auth_for_delegation`), `constrained` (задано `msDS-AllowedToDelegateTo`) і `resource_based` (задано `msDS-AllowedToActOnBehalfOfOtherIdentity`). |
| `AllowedToDelegateTo` | Служби обмеженого делегування з `msDS-AllowedToDelegateTo`. |
| `AllowedToActOnBehalfOf` | Прямі кандидати на делегування на основі ресурсів у `msDS-AllowedToActOnBehalfOfOtherIdentity` у вигляді `name (SID)` або SID. Juntei перевіряє право керування доступом і застосовні прямі заборони. Членство в групах та умовні дозволи можуть змінити фактичний доступ. |
| `Description` | `description`. |
| `HostName` | `dNSHostName` комп'ютера. |
| `OperatingSystem`, `OperatingSystemVersion` | `operatingSystem` і `operatingSystemVersion` комп'ютера в тому вигляді, у якому комп'ютер записав їх востаннє. |
| `Created` | `whenCreated`: коли об'єкт було створено, на контролері домену, який його створив (цілі секунди). |
| `Changed` | `whenChanged`: коли цей контролер домену востаннє записав об'єкт (цілі секунди). |
| `PasswordLastSet` | `pwdLastSet`. Порожнє для 0: пароль ніколи не встановлювали або його треба змінити під час наступного входу. |
| `LastLogon` | `lastLogon`: останній вхід, який обробив цей контролер домену. Не реплікується. |
| `LastLogonTimestamp` | `lastLogonTimestamp`: реплікований останній вхід, що відстає до 14 днів. |
| `BadPasswordTime` | `badPasswordTime`: остання спроба неправильного пароля на цьому контролері домену. Не реплікується. |
| `AccountExpiration` | `accountExpires`, якщо це дата. Порожнє для 0 і для «ніколи» (0x7FFFFFFFFFFFFFFF). |
| `DeletionTime` | Коли об'єкт було видалено: час у метаданих реплікації його атрибута `isDeleted` з контролера домену, на якому його видалили (цілі секунди). |
| `LastKnownParent` | Контейнер видаленого об'єкта до видалення. |
| `MemberOf`, `MemberOfSID` | Групи, прямим членом яких суб'єкт безпеки є зараз, за назвою та SID. Назви мають вигляд `DOMAIN\name` для доменних суб'єктів безпеки, `BUILTIN\name` для вбудованих груп, а добре відомі ідентичності названо так, як їх показує Windows. |
| `MemberOfAddedTime` | Для кожної групи в `MemberOf` — коли членство востаннє додано (метадані реплікації значення `member`). Порожнє для членства, доданого до реплікації зв'язаних значень. |
| `RemovedFrom`, `RemovedFromSID` | Групи, з яких суб'єкт безпеки вилучено і вилучені значення яких база даних досі зберігає. Тут також перелічується деактивоване значення (`link_deactivetime`), якого немає в жодному публічному зразку. |
| `RemovedFromAddedTime` | Для кожної групи в `RemovedFrom` — коли членство було додано вперше. |
| `RemovedFromTime` | Для кожної групи в `RemovedFrom` — коли членство було вилучено. Порожнє для деактивованого значення. |
| `Members`, `MemberSID` | Поточні прямі члени групи за назвою та SID. Член з іншого домену або добре відома ідентичність зберігається як зовнішній суб'єкт безпеки: Juntei називає його за обліковим записом із тим самим SID, якщо такий є в базі даних (у частковій копії глобального каталогу), за добре відомою назвою, а інакше — за SID. |
| `PartialReplica` | `true` для суб'єкта безпеки з часткової копії іншого домену в глобальному каталозі, доступної лише для читання. |
| `SourceDC` | Контролер домену, якому належить ця база даних. |
| `SourceFile` | База даних відносно вхідного каталогу. |
| `Problems` | Значення, яке не вдалося прочитати, як-от пошкоджений дескриптор безпеки делегування або пошкоджені метадані реплікації. Не приховуйте. |

JSON і JSONL мають ті самі поля: `RID`, `UserAccountControl`, `AdminCount` і `PrimaryGroupID` — числа,
`Deleted`, `Enabled` і `PartialReplica` — логічні значення, списки — масиви, а порожні значення дорівнюють
`null`.

## Секрети { #secrets }

Ще до декодування будь-якого значення Juntei пропускає стовпці цих атрибутів у кожній таблиці, яку читає, і
очищує їх у кожному рядку: `unicodePwd`, `dBCSPwd`, `ntPwdHistory`, `lmPwdHistory`,
`supplementalCredentials`, `currentValue`, `priorValue`, `trustAuthIncoming`,
`trustAuthOutgoing`, `initialAuthIncoming`, `initialAuthOutgoing`, `pekList`,
`msDS-ExecuteScriptPassword`, `msDS-ManagedPassword`, `msFVE-RecoveryPassword`,
`msFVE-KeyPackage`, `msTPM-OwnerInformation`, `msTPM-OwnerInformationTemp`,
`msPKIDPAPIMasterKeys`, `msPKIAccountCredentials`, `userPassword`, `unixUserPassword` і паролі LAPS
(`ms-Mcs-AdmPwd`, `msLAPS-Password`, `msLAPS-EncryptedPassword`,
`msLAPS-EncryptedPasswordHistory`, `msLAPS-EncryptedDSRMPassword` і
`msLAPS-EncryptedDSRMPasswordHistory`). Тести перевіряють, що жодне з їхніх значень не потрапляє у вивід
CSV, JSON чи JSONL або в підсумок.

## Автоматичний аналіз { #automatic-parsing }

`auto-parse` запускає `parse-ese ntds` для кожного зібраного комп'ютера, на якому є `ntds.dit`, і зберігає
записи як `LateralMovement/NTDS.csv` (або `.json`/`.jsonl`) поруч із таблицями `GPO-<Table>` від
[`gpo-analysis`](../commands/gpo-analysis.md). Якщо кущ `SYSTEM` комп'ютера вказує на базу даних на іншому томі
зібраних даних, читається саме вона. З образів VHDX і E01 база даних та її журнали копіюються під час
підготовки.

## Поведінка в хронології { #timeline-behavior }

`super-timeline` створює для кожного суб'єкта безпеки такі події: користувачем є ім'я облікового запису (для
облікових записів), шляхом — DN, а в подробицях наведено вид, домен, SID, прапорці та делегування:

| Подія | Джерело |
|---|---|
| `<kind> created (whenCreated)` | `Created` |
| `Password last set (pwdLastSet)` | `PasswordLastSet` |
| `Last logon on this domain controller (lastLogon)` | `LastLogon` |
| `Last logon, replicated (lastLogonTimestamp, up to 14 days behind)` | `LastLogonTimestamp` |
| `Account expires (accountExpires)` | `AccountExpiration`, лише якщо це дата |
| `<kind> deleted (isDeleted replication metadata)` | `DeletionTime` |
| `Added to group <group> (member value metadata)` | `MemberOfAddedTime` |
| `First added to group <group> (member value metadata)` | `RemovedFromAddedTime` |
| `Removed from group <group> (member value metadata)` | `RemovedFromTime` |

`Changed` і `BadPasswordTime` залишаються в записах, але не створюють подій. Дата закінчення строку дії — це налаштований крайній
термін, а не подія, яка відбулася.

## Стратегія розслідування { #investigation-strategy }

1. Відсортуйте за `Created` і `DeletionTime` навколо часу інциденту: шукайте облікові записи, створені й
   видалені зловмисником, і неочікувані облікові записи комп'ютерів (типово будь-який користувач домену може
   додати десять).
2. Перегляньте час членства в привілейованих групах (Domain Admins, Enterprise Admins, Administrators,
   Backup Operators, DnsAdmins тощо), як `MemberOfAddedTime`, так і стовпці `RemovedFrom`: короткочасне
   членство залишає лише вилучене значення.
3. Перевірте делегування: `unconstrained` поза контролерами домену, `protocol_transition` і
   `AllowedToActOnBehalfOf` на комп'ютерах — зловмисник може задати його, щоб захопити комп'ютер.
4. Перевірте облікові записи користувачів із `ServicePrincipalNames` (цілі Kerberoasting),
   `dont_require_preauth` (AS-REP roasting), `password_not_required` і `dont_expire_password`.
5. Порівняйте `LastLogon` у базах даних різних контролерів домену й підтвердьте входи їхніми журналами подій
   Security (4624, 4768 і 4769).
6. Зіставте зміни облікових записів із подіями 4720, 4726, 4728, 4732, 4756 і 4738 на контролерах домену,
   а з [Груповими політиками в Active Directory](group-policy-ad.md) — зміни політик, зроблені в той самий
   час.

## Перевірені версії { #tested-versions }

У тестах використано дві публічні бази даних: контролер домену Windows Server 2012 R2 з DFIR Artifact Museum
(«брудна», разом із журналом транзакцій) і контролер домену лабораторії GOAD з тестів dissect.database
(Windows Server 2019, глобальний каталог із частковою копією дочірнього домену, три довіри, видалені об'єкти та
вилучене членство в групі). Кожен стовпець кожного суб'єкта безпеки в обох базах, а також у зразках `large` і
`fve` з dissect.database (ще 41 439 суб'єктів безпеки), збігається з незалежним прочитанням за допомогою
dissect.database, а рядки `link_table` додатково звіряє зчитувач ESE з impacket. Також протестовано базу даних
AD LDS і пошкоджені копії. Див. [Перевірка парсерів](../resources/validation.md#active-directory-accounts).

Жодна публічна база даних не містить обмеженого делегування чи делегування на основі ресурсів, групового
керованого облікового запису служби або облікового запису з датою закінчення строку дії. Їх покривають модульні
тести із синтетичними значеннями.

## Додаткові відомості { #further-details }

- [Групові політики в Active Directory](group-policy-ad.md): GPO в тій самій базі даних
- [Відтворення журналів ESE](../commands/ese-recover.md): як знаходяться та відтворюються журнали транзакцій
- [Локальні облікові записи SAM](sam.md): локальні облікові записи рядових серверів і робочих станцій
- [Microsoft: User-Account-Control attribute](https://learn.microsoft.com/en-us/windows/win32/adschema/a-useraccountcontrol)
- [Microsoft: \[MS-ADTS\] Active Directory Technical Specification](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-adts/d2435927-0999-4c62-8c6d-13ba31a52e1a)
- [Microsoft: \[MS-DRSR\] VALUE_META_DATA_EXT_V1](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-drsr/5c5dbe7f-a9d6-4f8b-ac41-5cfb5b0bb2a5)
- [Microsoft: Active Directory Recycle Bin](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/get-started/adac/active-directory-recycle-bin)
- [dissect.database](https://github.com/fox-it/dissect.database)
