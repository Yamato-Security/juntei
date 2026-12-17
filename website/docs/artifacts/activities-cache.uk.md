# Часова шкала Windows (ActivitiesCache.db) { #windows-timeline-activitiescachedb }

## Що записує база даних { #what-the-database-records }

Windows 10 версії 1803 додала часову шкалу (Timeline) — журнал дій, який «Подання завдань» показувало під
відкритими вікнами. Служба користувача платформи підключених пристроїв (`CDPUserSvc`) записує «дії» в
базу даних SQLite `ActivitiesCache.db`, окрему для кожного облікового запису, що входить на комп'ютер:

- відкриття програми, файлу або вебсторінки (`ActivityType` 5, `Open`) зі шляхом і URI вмісту
  документа, якщо програма їх повідомляє;
- використання програми на передньому плані (`ActivityType` 6, `AppInUse`) з початком, кінцем і
  кількістю секунд, протягом яких користувач був у ній активний;
- копіювання або вставлення (`ActivityType` 16, `CopyPaste`), а з хмарним буфером обміну — і сам
  скопійований текст (`ActivityType` 10, `Clipboard`);
- параметри Windows, які зберігаються там (`ActivityType` 11, `Settings`), як-от нічне освітлення, перо та
  швидкі настройки, у двійковому корисному навантаженні.

Таблиця `Activity` містить дії. `ActivityOperation` містить зміни, поставлені в чергу на вивантаження до
хмари облікового запису: один рядок на кожне поставлене в чергу вставлення, оновлення або видалення.
`Activity_PackageId` перелічує назви програм, за якими можна знайти кожну дію.

Коли параметр «Надсилати мій журнал дій до Microsoft» був увімкнений, дії вивантажувалися, а дії інших
пристроїв облікового запису надходили до цієї бази даних. У липні 2021 року Microsoft припинила
вивантаження нових дій для облікових записів Microsoft; робочі та навчальні облікові записи й далі
синхронізувалися. У Windows 11 немає подання часової шкали, а її січневе оновлення 2024 року
(KB5034204) вилучило параметр надсилання журналу дій із Windows 11 22H2 і 23H2. Windows 11 і далі
записує базу даних, але записів у ній менше і живуть вони коротше.

<span class="evidence-strength">Найобґрунтованіший висновок:</span> журнал дій облікового запису
зафіксував дію із записаними програмою, документом і часами. Дія, синхронізована з іншого пристрою того
самого облікового запису, теж є в базі даних: сама її наявність не доводить, що щось виконувалося на
комп'ютері, з якого взято базу даних.

## Розташування та збирання { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db-wal
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db-shm
```

Назва папки облікового запису вказує на обліковий запис: `L.<name>` для локального облікового запису,
`AAD.<identifier>` для робочого або навчального (Microsoft Entra ID) і ідентифікатор для облікового запису
Microsoft. Профіль може містити кілька таких папок.

База даних працює в режимі журналу випереджального запису (write-ahead log, WAL) SQLite, і служба
тримає її відкритою, доки користувач увійшов у систему. Її найновіші зміни є лише в
`ActivitiesCache.db-wal`, доки SQLite не перенесе їх до файлу бази даних, а у Windows 11 сам файл може
бути однією порожньою сторінкою, тоді як усі таблиці містяться у файлі `-wal`. Завжди збирайте файл
`-wal`, що лежить поруч із базою даних; файл `-shm` — лише індекс журналу, і для його читання він не
потрібен. Вхідний каталог і `auto-parse` читають кожен `ActivitiesCache.db` на будь-якій глибині разом
із файлами поруч; для однієї бази даних використовуйте `-f`.

## Застереження для аналітика { #analyst-cautions }

- Синхронізована дія може надходити з іншого пристрою облікового запису. `PlatformDeviceID` ідентифікує
  пристрій, що записав дію: на комп'ютері, який ніколи не синхронізувався, усі дії мають однакове
  значення. Заповнений час `CreatedInCloud` означає, що запис пройшов через хмару облікового запису.
  `IsLocalOnly` зі значенням 1 позначає дію, яка зберігається на цьому пристрої й ніколи не
  вивантажувалася.
- `StartTime` дії `Open` — це час, коли програма повідомила про дію, зазвичай коли файл або сторінку було
  відкрито. `EndTime` дії `AppInUse` завершує період роботи на передньому плані, який може містити
  короткі паузи (`MergedGap` корисного навантаження, 600 секунд у зразках). `ActiveDurationSeconds`
  рахує секунди, протягом яких користувач був активний у цей період, і може бути меншим за різницю
  `EndTime` мінус `StartTime`.
- `LastModifiedTime` і `LastModifiedOnClient` — це час останньої зміни запису службою та на пристрої,
  який його записав. Дія використання програми оновлюється, поки триває, тому ці часи близькі до її
  кінця, а не до початку.
- `ExpirationTime` — це час, коли Windows видалить запис. Зазвичай він пізніший за інші часи: через
  30 днів після дії для відкритих файлів і використаних програм, через 7 днів для копіювання та
  вставлення, через роки для параметрів у зразках. Записи з вичерпаним терміном видаляються, тож
  відкриті файли й використані програми охоплюють приблизно останні 30 днів.
- Оболонка записує кожну запущену й використану програму. Відкриті файли та сторінки з'являються лише
  для програм, які про них повідомляють, як-от Блокнот, Office і застарілий Edge.
- Дії `Clipboard` містять скопійований текст, яким може бути пароль або інші конфіденційні дані.
- `App` — це ідентифікатор програми в записаному вигляді. Шлях, що починається з GUID відомої папки
  (`{1AC14E77-…}\notepad.exe`), в `AppPath` розгортається до типового шляху цієї папки
  (`%windir%\system32\notepad.exe`); справжня папка може відрізнятися.
- `ActivityStatus` 3 і очікувана `OperationType` 3 (`Deleted`) фіксують видалення, яке ще не
  завершено.
- Файл `-wal` зберігає старіші версії сторінок. Видалені рядки `Activity` та `ActivityOperation`, що
  збереглися там або у вільному просторі, відновлюються зі `Status` `Deleted`, оцінкою довіри та місцем,
  де їх знайдено. Попередні версії дій, які все ще є в таблиці (період використання до того, як він
  подовжився), не записуються. Довіра до відновлення зазвичай `Low`, бо стовпці GUID містять байти, яких
  SQLite не очікує в стовпці, оголошеному як `GUID`.

## Аналіз за допомогою Juntei { #parse-with-juntei }

```text
Usage: juntei parse-sqlite activities-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows Timeline databases
                         (ActivitiesCache.db)
  -f, --file <FILE>      File path to one ActivitiesCache.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite activities-cache -d Users -o timeline-activities.csv
juntei parse-sqlite activities-cache -f ActivitiesCache.db -t jsonl \
  | jq 'select(.ActivityTypeName == "Open") | {StartTime, App, DisplayText, Description}'
```

Типовий формат файлу — CSV. З `-t csv`, `-t json` або `-t jsonl` без `-o` записи надходять у stdout.
Без обох параметрів відображається лише підсумок. Додайте `-C`, щоб перезаписати наявний результат.
Вивід ніколи не записується поверх бази даних або її файлу `-wal` чи `-shm`, навіть із `-C`.

Juntei читає базу даних без SQLite і не змінюючи її, застосовуючи зафіксовані кадри її файлу `-wal` так,
як це зробив би SQLite. Він записує один запис на кожен рядок `Activity` і на кожен рядок
`ActivityOperation` разом із рядками `Activity_PackageId` тієї самої дії, а потім відновлені видалені
рядки. Таблиці та їхні стовпці знаходяться за назвою, тож читаються як старіші схеми Windows 10 з
меншою кількістю стовпців, так і новіші з більшою; стовпці, які Juntei не інтерпретує, зберігають свої
значення в `OtherColumns`.

Підсумок підраховує бази даних (і скільки з них мали застосований файл `-wal`), облікові записи, дії,
очікувані операції та відновлені видалені рядки, дії за типом, лише локальні дії, створені в хмарі,
ідентифікатори пристроїв, діапазон часу початку, записи без жодного часу та проблеми. Про базу даних,
файл `-wal` якої відсутній, не читається або пошкоджений, повідомляється, і її прочитано, наскільки це
можливо. Про файл із назвою `ActivitiesCache.db`, який не є базою даних часової шкали, повідомляється, і
його пропущено; інші бази даних все одно читаються.

## Поля виводу { #output-fields }

| Поле | Інтерпретація |
|---|---|
| `SourceFile` | Прочитана база даних: шлях відносно вхідного каталогу або її назва з `-f`. |
| `User`, `UserSource` | Користувач: папка профілю у шляху бази даних (`ProfilePath`), а якщо її немає — ім'я в папці облікового запису `L.<name>` (`AccountFolder`). |
| `AccountFolder` | Папка в `ConnectedDevicesPlatform`, що містить базу даних: `L.<name>`, `AAD.<identifier>` або ідентифікатор облікового запису Microsoft. |
| `RecordType` | `Activity` або `ActivityOperation` (зміна, поставлена в чергу на вивантаження). |
| `Status` | `Live` позначає наявні рядки, а `Deleted` — відновлені видалені рядки. `Uncommitted` вказує на незафіксовану транзакцію, а `InvalidWAL` — на недійсний кадр журналу. Обидва типи зберігаються в експорті, але не входять до числа видалених рядків і до `super-timeline`. |
| `StartTime`, `EndTime` | Коли дія почалася й закінчилася (UTC). `EndTime` порожнє, якщо не задане. |
| `ActiveDurationSeconds` | `activeDurationSeconds` корисного навантаження: секунди, протягом яких користувач був активний у використовуваній програмі. |
| `ActivityType`, `ActivityTypeName` | Номер типу та його назва, якщо відома: 5 `Open`, 6 `AppInUse`, 10 `Clipboard`, 11 `Settings`, 16 `CopyPaste`. Інші номери назви не мають. |
| `App`, `AppPlatform` | Програма з `AppId`: перший непорожній запис за платформою (`packageId`, `x_exe_path`, `windows_win32`, `windows_universal`, `alternateId`, потім будь-яка інша) і ця платформа. |
| `AppPath` | `App`, у якому початковий GUID відомої папки розгорнуто до типового шляху папки; повний шлях — без змін; порожнє для назви програми, як-от `Microsoft.Windows.Explorer`. |
| `AppDisplayName`, `DisplayText`, `Description`, `ContentURI` | `appDisplayName`, `displayText`, `description` (часто шлях документа) і `contentUri` (файл або сторінка, для файлу — з ідентифікаторами тому та об'єкта) корисного навантаження. |
| `PayloadType`, `UserTimezone` | `type` корисного навантаження (`UserEngaged` для використовуваної програми) і `userTimezone` — налаштування часового поясу на момент запису. |
| `ClipboardText` | Текст `ClipboardPayload`, декодований із base64. |
| `Group`, `Tag` | `Group` (`Copy` або `Paste` для копіювання чи вставлення) і `Tag`, як збережено. |
| `ActivityStatus`, `ActivityStatusName` | 1 `Active`, 2 `Updated`, 3 `Deleted`, 4 `Ignored`. |
| `OperationType`, `OperationTypeName` | Для очікуваної операції, з тими самими назвами: що зробить вивантаження. |
| `OperationOrder` | Місце очікуваної операції в черзі вивантаження. SQLite повторно використовує номери, щойно черга спорожніє. |
| `IsLocalOnly` | 1 для дії, що зберігається лише на цьому пристрої. |
| `CreatedInCloud` | Коли хмарна служба створила запис (UTC); порожнє для запису, який ніколи через неї не проходив. |
| `PlatformDeviceID` | Ідентифікатор пристрою, що записав дію. |
| `LastModifiedTime` | Коли служба востаннє змінила запис (UTC). |
| `LastModifiedOnClient`, `OriginalLastModifiedOnClient` | Коли запис востаннє змінено на пристрої, що його записав, і попередній такий час, збережений разом із ним (UTC). |
| `ExpirationTime`, `LocalExpirationTime` | Коли Windows видалить запис — скрізь і лише на цьому пристрої (UTC). |
| `CreatedTime`, `OperationExpirationTime` | Коли очікувану операцію поставлено в чергу і коли спливає її термін (UTC). |
| `ID` | Ідентифікатор дії — GUID, прочитаний так, як його зберігає Windows (перші три групи little-endian). Інструменти, що виводять байти в порядку файлу, показують ці групи у зворотному порядку. |
| `ParentActivityID` | Дія, до якої належить ця, як-от період використання, під час якого зроблено копіювання; порожнє, якщо такої немає. |
| `AppActivityID`, `GroupAppActivityID`, `MatchID`, `EnterpriseID` | Ідентифікатори, які програма або служба надали дії, як збережено. |
| `PackageID-Hash` | `PackageIdHash`, хеш ідентичності програми. |
| `Priority`, `ETag`, `UserActionState`, `IsRead` | Як збережено. `ETag` зростає з кожною зміною в базі даних: пропуски вказують на рядки, змінені або видалені відтоді. |
| `AppID` | JSON `AppId`, як збережено. |
| `PackageIDs` | Рядки `Activity_PackageId` дії, `platform: name`, об'єднані через ` \| ` у CSV. |
| `Payload`, `ClipboardPayload`, `OriginalPayload` | Корисні навантаження, як збережено (JSON або текст base64 дії параметрів). |
| `OtherColumns` | Неінтерпретовані стовпці рядка з їхніми значеннями (наприклад, `DdsDeviceId`, `CorrelationVector`, `ThrottleReleaseTime`). |
| `Confidence`, `RecoveredFrom`, `LostColumns` | Для відновленого рядка: наскільки впевнено його зіставлено з таблицею, де знайдено його запис (сторінка, зміщення, вільний простір або старіший кадр `-wal`) і стовпці, значення яких утрачено. |
| `Problems` | Значення, які не декодувалися, часи, що не є часами, і пошкодження. Не приховуйте. |

Часи записуються так, як збережено: секунди Unix в UTC. Нуль означає «не задано» і дає порожнє поле.
Значення, яке не є часом (від'ємне або завелике для секунд), не потрапляє до свого поля й називається в
`Problems`.

JSON і JSONL мають ті самі поля в тому самому порядку з типізованими значеннями: числа залишаються
числами, а відсутні значення дорівнюють `null`. `PackageIDs` — це список об'єктів із `Platform`,
`PackageName` і `ExpirationTime`, `OtherColumns` — об'єкт, а `LostColumns` — список.

## Поведінка в хронології { #timeline-behavior }

`auto-parse` зберігає записи як `ProcessExecution/ActivitiesCache.csv` (або `.json`/`.jsonl`) і додає
їх до об'єднаної хронології `-j`. `super-timeline` створює одну подію на кожен заданий час:

| Поле | Подія |
|---|---|
| `StartTime` | `Windows Timeline activity start (<type>)` |
| `EndTime` | `Windows Timeline activity end (<type>)` |
| `LastModifiedTime` | `Windows Timeline activity last modified` |
| `LastModifiedOnClient` | `Windows Timeline activity last modified on the client device` |
| `OriginalLastModifiedOnClient` | `Windows Timeline activity originally last modified on the client device` |
| `CreatedInCloud` | `Windows Timeline activity created in the cloud` |
| `ExpirationTime`, `LocalExpirationTime` | `Windows Timeline activity expiration (scheduled removal)`, `… local expiration (scheduled removal)` |
| `CreatedTime` | `Windows Timeline pending operation created` |
| `OperationExpirationTime` | `Windows Timeline pending operation expiration (scheduled removal)` |

`<type>` — це назва типу або `type <number>`. Часи дії очікуваної операції позначаються як
`Windows Timeline pending operation: activity start (<type>)` і так далі. Початок і кінець мають клас
`recorded_activity`; часи зміни та хмарні часи — `activity_metadata`; терміни видалення —
`configuration_metadata`: це заплановані часи, які не описують жодної події, що відбулася. Шляхом події
є URI вмісту, а якщо його немає — програма. Запис без жодного часу залишається в результатах розбору й
зараховується до записів без часу.

## Стратегія розслідування { #investigation-strategy }

1. Спершу перевірте `AccountFolder` і `PlatformDeviceID`: підрахуйте ідентифікатори пристроїв і
   відкладіть дії інших пристроїв та дії з `CreatedInCloud`, перш ніж читати решту як активність на
   цьому комп'ютері.
2. Відфільтруйте `ActivityTypeName` за значенням `Open` і читайте `Description` та `ContentURI`, щоб
   побачити відкриті файли, а програму — в `App` або `AppPath`.
3. Використовуйте періоди `AppInUse`, `ActiveDurationSeconds` і їхній `EndTime`, щоб побачити, як довго
   використовувалася програма, а потім зіставте `ParentActivityID` дій `CopyPaste` з періодом, до якого
   вони належать.
4. Перегляньте рядки зі `Status` `Deleted` і з `ActivityStatusName` `Deleted`: це дії, вилучені з
   часової шкали або службою.
5. Підтверджуйте даними [Prefetch](prefetch.md), [UserAssist](userassist.md), [Jump Lists](jump-lists.md),
   [LNK](lnk.md) і `$MFT`. Ідентифікатори тому та об'єкта з URI вмісту можна порівняти з
   ідентифікаторами об'єктів, які записують файли LNK.

## Перевірені версії { #tested-versions }

Тести використовують публічні бази даних DFIR Artifact Museum, результати яких незалежно прочитали
модуль Python `sqlite3`, dissect.database і Plaso:

- Windows 10 (версія схеми 29), де все міститься у файлі бази даних, і Windows 10 (версія схеми 28), де
  більшість дій міститься у файлі `-wal`.
- Windows 11 (версія схеми 29), файл бази даних якої — порожня сторінка, а всі таблиці містяться у файлі
  `-wal`.
- Синтетичні бази даних: схема Windows 10 1803, очікувані операції, текст буфера обміну, видалені дії та
  операції, невідомі стовпці й типи, а також пошкоджені, відсутні та сторонні файли.

## Додаткові відомості { #further-details }

- [Microsoft — журнал дій Windows і ваша конфіденційність](https://support.microsoft.com/en-us/windows/windows-activity-history-and-your-privacy-2b279964-44ec-8c2f-e0c2-6779b07d2cbd)
- [Microsoft — KNOWNFOLDERID](https://learn.microsoft.com/en-us/windows/win32/shell/knownfolderid)
- [SQLite — Write-Ahead Logging](https://www.sqlite.org/wal.html)
- [Plaso — парсер Windows Timeline](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_timeline.py)
- [Velociraptor — визначення ActivitiesCache у SQLiteHunter](https://github.com/Velocidex/SQLiteHunter/blob/master/definitions/Windows_ActivitiesCache.yaml)
- [artifacts-kb — база даних ActivitiesCache](https://artifacts-kb.readthedocs.io/en/latest/sources/windows/ActivitiesCacheDatabase.html)
- [Salt4n6 — Windows 10 Timeline forensic artefacts](https://salt4n6.com/2018/05/03/windows-10-timeline-forensic-artefacts/)
- [kacos2000 — WindowsTimeline](https://github.com/kacos2000/WindowsTimeline)
