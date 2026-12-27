# Аналіз групової політики { #group-policy-analysis }

Зловмисники, які контролюють домен, часто використовують групову політику, щоб дістатися до всіх
комп'ютерів одразу: негайне заплановане завдання, скрипт запуску або новий локальний адміністратор у GPO
спрацьовує на кожному комп'ютері, до якого застосовується цей GPO, під час наступного оновлення політики.
`juntei gpo-analysis` офлайн відтворює групову політику з `ntds.dit` контролера домену, а також із SYSVOL і
зібраних комп'ютерів, якщо вони у вас є, щоб відповісти на запитання:

- які GPO існують, які з них змінилися, коли змінився кожен параметр і на якому контролері домену;
- що вони роблять (заплановані завдання, скрипти, локальні групи, служби, значення реєстру, права
  користувачів);
- де вони зв'язані та хто може їх редагувати;
- до кого вони застосовуються і що, за даними кожного зібраного комп'ютера, на ньому було застосовано;
- що є в одному джерелі, але відсутнє в іншому (GPO лише в SYSVOL, посилання на відсутній GPO, GPO лише в
  журналах транзакцій «брудної» бази даних).

[Посібник із групової політики](../artifacts/group-policy-ad.md) пояснює докази, кожну таблицю і те, наскільки
можна довіряти кожному значенню.

## Використання { #usage }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei gpo-analysis -f <NTDS.DIT> -o <DIR> [OPTIONS]

Input:
  -d, --directory <DIR>  Evidence directory: its ntds.dit databases, SYSVOL and collected computers are used
  -f, --file <FILE>      File path to one ntds.dit (the transaction logs beside it are searched as well)
      --sysvol <DIR>     SYSVOL: a Policies folder, the SYSVOL folder or a collection holding it
      --hosts <DIR>      Collected computers whose registry and Group Policy cache confirm what applied
      --no-log-replay    Read ntds.dit without replaying logs. Still search the logs for GPO GUIDs

Output:
  -o, --output <DIR>        Directory to save the tables in
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl
  -C, --clobber             Overwrite files when saving
      --affected-limit <N>  Save at most this many Affected rows per GPO (the counts in GPOs stay complete)
      --no-affected         Leave out the Affected table (the counts in GPOs stay complete)

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

## Приклади { #examples }

```bash
# A domain controller's database alone
juntei gpo-analysis -f DC01/C/Windows/NTDS/ntds.dit -o gpo

# With SYSVOL and the collected computers
juntei gpo-analysis -f DC01/C/Windows/NTDS/ntds.dit --sysvol DC01/C/Windows/SYSVOL --hosts collection/ -o gpo

# A collection: the databases, SYSVOL and the computers are found in it
juntei gpo-analysis -d collection/ -o gpo -t jsonl

# A large domain: keep every count, save at most 1,000 Affected rows per GPO
juntei gpo-analysis -f ntds.dit -o gpo --affected-limit 1000
```

## Вхідні дані { #inputs }

- `-f` читає один файл `ntds.dit` і шукає його журнали транзакцій і контрольну точку.
- `-d` читає кожен `ntds.dit` у каталозі (якщо баз даних кілька, для кожної створюється окрема підпапка
  виводу), папки GPO в SYSVOL (`Policies\{GUID}`, зокрема в `SYSVOL_DFSR`) і кожен зібраний комп'ютер,
  знайдений так само, як їх знаходить `auto-parse`.
- `--sysvol` указує SYSVOL, якщо він розташований деінде: папку `Policies`, папку `SYSVOL` або збірку, що
  його містить. Копії в приватних папках реплікації DFS (`DfsrPrivate`) також читаються та позначаються
  відповідним чином.
- `--hosts` указує збірку комп'ютерів. Juntei читає кущ `SOFTWARE` кожного комп'ютера, `NTUSER.DAT` його
  користувачів, кеш групової політики та локальну політику (`System32\GroupPolicy`), відтворюючи журнали
  транзакцій кущів.

`auto-parse` використовує шлях до SYSVOL із `Netlogon\Parameters\SysVol`, навіть якщо `ntds.dit` і SYSVOL розташовані на різних дисках. Виберіть папку з томами контролера домену. `gpo-analysis -d` перелічує інші копії у `Files` і `Settings` та пояснює причини виключення з порівняння в `Problems`. Щоб порівняти конкретну пару, використовуйте `-f` разом із `--sysvol`.

Файли політик і стан групової політики на комп'ютерах читаються парсерами `parse-file group-policy` і
`parse-registry group-policy`; див.
[посібник із файлів групової політики та її стану в реєстрі](../artifacts/group-policy.md).

Нічого не розшифровується: хеші паролів і ключ шифрування бази даних ніколи не читаються, а про `cpassword`
у налаштуваннях групової політики (Group Policy Preferences) повідомляється лише те, що він є, без його
значення. Вхідні дані лише читаються, а каталог виводу має бути поза ними.

## Таблиці виводу { #output-tables }

Кожен запуск записує ті самі 13 таблиць `GPO-<Table>.csv` (або `.json` чи `.jsonl`), навіть якщо якась
із них порожня (на запит можна пропустити лише таблицю Affected):

| Таблиця | Один рядок на |
|---|---|
| `GPOs` | GPO: стан, версії, розширення, фільтр WMI, власник, час останньої зміни кожного важливого атрибута, посилання, кількість облікових записів, до яких він застосовується, порівняння із SYSVOL і комп'ютерами, теги |
| `Links` | Запис `gPLink` у домені, OU або сайті: порядок посилань, увімкнення, примусове застосування, блокування успадкування, чи застосовує його клієнт і коли посилання контейнера востаннє змінювалися |
| `Permissions` | Запис DACL об'єкта GPO та його власник: «Застосувати групову політику», «Читання», права, що дозволяють редагувати GPO, і редактори, які не є стандартними |
| `WMIFilters` | Фільтр WMI: ім'я, автор, запити, часові позначки, GPO, що його використовують |
| `Affected` | Половина GPO і користувач або комп'ютер, до якого вона застосовується (або якого виключає запис заборони), із посиланням, ланцюжком груп, що надає застосування, оцінкою фільтра WMI та підтвердженням із комп'ютера |
| `Changes` | Атрибут GPO, контейнера, що на нього посилається (`gPLink`, `gPOptions`), або фільтра WMI за метаданими реплікації: коли він востаннє змінився, його версія і контролер домену, на якому зроблено зміну |
| `Settings` | Запис `parse-file group-policy` для папки GPO в SYSVOL, у кеші групової політики комп'ютера або в локальній політиці, з назвою GPO і тегами |
| `Files` | Файл цих папок із розміром, часовими позначками у знайденому вигляді та SHA-256 |
| `AppliedOnHosts` | GPO, який зібраний комп'ютер указує як застосований або відхилений для комп'ютера чи користувача |
| `Orphans` | GUID об'єкта GPO, знайдений в одному джерелі, але відсутній в іншому |
| `TransactionLogs` | Файл із набору журналів транзакцій поруч із базою даних |
| `TransactionLogHits` | GUID об'єкта GPO, знайдений у журналі транзакцій |
| `Problems` | Виявлена проблема: стан бази даних, відсутні журнали, пошкоджені записи, файли, які не вдалося прочитати |

## Порядок розслідування { #investigation-workflow }

1. Спершу прочитайте `GPO-Problems`. У базі даних у стані «брудного» завершення роботи можуть бути
   відсутні найновіші зміни: див. [«Брудна» база даних](#a-dirty-database).
2. У `GPOs` відсортуйте за `Created`, `Changed` і стовпцями `*Changed`, щоб знайти нові та нещодавно
   змінені GPO. Прочитайте `Tags`: на `VersionMismatch`, `UnexpectedEditor`, `UnregisteredExtension`,
   `VersionZeroWithSettings`, `InTransactionLog` і `NoSysvolFolder` варто звернути увагу.
3. У `Changes` простежте важливі атрибути (`gPLink` контейнера, `versionNumber`,
   `nTSecurityDescriptor`, `gPCMachineExtensionNames`) разом із контролером домену, який зробив кожну
   зміну.
4. У `Permissions` шукайте рядки `UnexpectedEditor`: облікові записи, які можуть редагувати GPO, але не
   є стандартними редакторами.
5. У `Settings` відфільтруйте за тегами `ImmediateTask`, `ScheduledTask`, `Script`,
   `LocalAdminChange`, `cpassword`, `UserRight`, `Autostart` і `DefenderPolicy` та порівняйте
   `Changed` із часовими позначками в `Changes`.
6. В `Orphans` і `TransactionLogHits` шукайте GPO, про які знає лише SYSVOL, окремий комп'ютер або
   журнали транзакцій.
7. В `Affected` подивіться, до кого застосовується GPO, а потім підтвердьте це за допомогою
   `HostEvidence` і `AppliedOnHosts`, а також журналів подій групової політики комп'ютерів
   (проаналізованих за допомогою [Hayabusa](https://github.com/Yamato-Security/hayabusa)).
8. Створіть [суперхронологію](super-timeline.md), щоб розмістити створення GPO, зміни посилань і зміни
   налаштувань серед інших доказів.

## Межі інтерпретації { #interpretation-limits }

- Членство в групах, стан облікових записів і посилання відповідають моменту створення копії бази даних, а
  не моменту застосування GPO.
- Метадані реплікації дають лише останню зміну кожного атрибута та його версію (скільки разів він
  змінювався).
- Сайти комп'ютерів не записуються в розділі домену: посилання на сайтах перелічуються, але не
  розв'язуються, тому GPO, зв'язаний із сайтом, не має рядків в `Affected`.
- Обробка в режимі замикання (loopback) не розв'язується. Параметр замикання позначається тегом
  `Loopback` у `Settings`.
- Фільтри WMI оцінюються за об'єктом комп'ютера лише для простих запитів до `Win32_OperatingSystem` і
  `Win32_ComputerSystem`; результат це вказує, а користувачі отримують `Unknown`. Рядок з оцінкою `Fail`
  зберігається.
- Фільтрування безпеки моделює обліковий запис, його групи (вкладені, основну групу), Everyone,
  Authenticated Users, а для контролерів домену — ENTERPRISE DOMAIN CONTROLLERS і групи BUILTIN домену.
  SID сеансу входу (INTERACTIVE, NETWORK, This Organization) не моделюються.
- Зазвичай клієнти обробляють лише ті розширення на стороні клієнта, які названо в списках розширень GPO в
  AD; GPO, у SYSVOL якого є параметри для розширення, якого немає в списку, міг ніколи не спрацювати.
  Вирішальними є докази з комп'ютера та журнали подій групової політики.
- Контролер домену, який є глобальним каталогом, також зберігає копії інших доменів лісу лише для читання,
  що містять тільки атрибути часткового набору атрибутів. Їхні GPO, контейнери й посилання перелічуються з
  установленим `PartialReplica`, але не порівнюються із SYSVOL чи з комп'ютерами, а їхні користувачі й
  комп'ютери не розв'язуються. Аналізуйте кожен домен за базою даних одного з його власних контролерів
  домену.
- Кожен домен має власні Default Domain Policy і Default Domain Controllers Policy з однаковими GUID у всіх
  доменах, тому папки GPO та записи комп'ютерів зіставляються за доменом і GUID. `SYSVOL\domain\Policies`
  вважається власним доменом контролера домену; `SYSVOL\<domain>\Policies` і `sysvol\<domain>\Policies` у
  кеші називають домен. Запис комп'ютера бере домен із `DSPath` об'єкта GPO, його шляху в SYSVOL або його
  посилання, а якщо їх немає — з власного DN комп'ютера. Записи для доменів, яких база даних не містить
  повністю, перелічуються в `AppliedOnHosts` як `Other domain (not analyzed)`; вони не підраховуються і не
  вважаються осиротілими (orphans).

## «Брудна» база даних { #a-dirty-database }

Останні зміни групової політики можуть бути лише в журналах. Спочатку Juntei перевіряє папки, зазначені в реєстрі контролера домену (`NTDS\Parameters`), потім папку з `ntds.dit` (зазвичай `Windows\NTDS`). Якщо відповідних налаштувань у реєстрі немає, Juntei також може використати `Windows\Logs`. Журнали відтворюються в пам’яті, а докази залишаються незмінними. Якщо безпечне відтворення неможливе або задано `--no-log-replay`, Juntei читає оригінальні сторінки. Але й тоді він шукає в журналах GUID об’єктів GPO. Сам GUID не доводить, що транзакцію зафіксовано.

Щоб отримати узгоджену копію, відновіть копію всієї папки на комп'ютері з Windows. Ніколи не виконуйте це
на оригінальних доказах:

```bat
:: a copy of the NTDS folder: ntds.dit, every edb*.log and edb.chk
esentutl /mh C:\Case\NTDS\ntds.dit
esentutl /r edb /l C:\Case\NTDS /s C:\Case\NTDS /d C:\Case\NTDS
esentutl /mh C:\Case\NTDS\ntds.dit
```

Другий дамп заголовка має містити `State: Clean Shutdown`. Потім запустіть `gpo-analysis` на відновленій
копії. Якщо журнали не було зібрано, зміни, які були лише в них, цим методом не повернути.

## В auto-parse і super-timeline { #in-auto-parse-and-super-timeline }

[`auto-parse`](auto-parse.md) запускає `gpo-analysis` на кожному зібраному комп'ютері, що містить
`ntds.dit`, задаючи як `--hosts` усі докази, тож кожен зібраний комп'ютер підтверджує, що було застосовано.
Таблиці розміщуються в `LateralMovement` як `GPO-<Table>.csv` (JSON — у `LateralMovement/GPO/`) разом із
`GPO-logs.txt`. [`super-timeline`](super-timeline.md) позначає створення та зміну GPO і фільтрів WMI та
останню зміну кожного атрибута. Редагування налаштувань і обробка групової політики на кожному комп'ютері
беруться з файлів політик і стану в реєстрі, які `auto-parse` також аналізує для кожного комп'ютера.
