# Репозиторій WMI { #wmi-repository }

**Яка подія могла б запустити збережену команду або сценарій і що саме виконалося б?**

Windows Management Instrumentation (WMI) дає адміністратору змогу визначити дію за певної умови. Наприклад, після зміни стану служби до журналу може потрапити повідомлення. Підписка може зберігатися після перезавантаження. Перевірте умову, дію й обліковий запис разом, щоб оцінити, чи очікувана така конфігурація.

**Запис підписки в індексі не доводить, що вона була активною чи спрацьовувала.**

## Збереження узгодженої копії { #collection }

Помістіть в одну теку файл даних, індекс і всі файли зіставлення з одного знімка одного комп’ютера. Потрібен принаймні один придатний файл зіставлення. Копія за інший час може вказувати на інші сторінки. Аналізуйте копію без перебудови репозиторію.

```text
Windows\System32\wbem\Repository\
├── OBJECTS.DATA
├── INDEX.BTR
├── MAPPING1.MAP
├── MAPPING2.MAP
└── MAPPING3.MAP
```

## Аналіз за допомогою Juntei { #parsing }

Використовуйте `-d` для рекурсивного пошуку або `-f` для одного файла. Указуйте `--computer` лише для даних з одного відомого комп’ютера. Ключ `-t` без `-o` спрямовує записи у стандартний вивід. Формат файла за замовчуванням — CSV. Для багаторядкових сценаріїв зручний JSONL.

```bash
juntei parse-file wmi-repository -d evidence/ -o wmi.csv
juntei parse-file wmi-repository -f Repository/OBJECTS.DATA --computer LAB01 -o wmi.jsonl -t jsonl
juntei auto-parse -d evidence/ -o parsed/ -j combined.jsonl
```

`auto-parse` → `parsed/<host>/Persistence/WMIRepository.csv` · `WMIRepository-logs.txt`

## Перевірка підписки { #subscriptions }

Почніть із рядків `Binding`. У межах одного комп’ютера й файла зіставте `FilterRecordID` та `ConsumerRecordID` з відповідними `RecordID`. Фільтр визначає умову спостереження, а споживач — дію. Простір імен, за яким ведеться спостереження, може відрізнятися від місця зберігання підписки.

```bash
jq -c 'select(.RecordType == "Binding") | {SourceFile, RecordID, FilterRecordID, ConsumerRecordID}' wmi.jsonl
```

`tests/wmi_repository_cli.rs` · `LAB01` · `root\Lab`

| `RecordType` | `RecordID` | Поле |
| --- | --- | --- |
| `Binding` | `9.108` | `FilterRecordID = 6.106` · `ConsumerRecordID = 7.107` |
| `Filter` | `6.106` | `EventNamespace = root\Other` · `Query = SELECT * FROM Example` |
| `Consumer` | `7.107` | `Name = Viewer` · `ScriptingEngine = Demo` |

`Resolved` · `Unresolved` · `Ambiguous` · `MissingReference` · `UnsupportedReference`

Текст посилання зберігається, навіть коли ціль відсутня, віддалена, неоднозначна або формат не підтримується. Причиною може бути неповний збір даних. Не об’єднуйте записи з різних копій або лише за схожістю назв.

Замість особи може бути записано групу адміністраторів. Автор, обліковий запис виконання та користувач у системі можуть бути різними.

Зіставте дію з переліком штатного ПЗ. Шукайте сліди реєстрації в журналі WMI Activity чи подіях Sysmon 19–21. Для підтвердження виконання окремо перевірте створення процесу за Security 4688 або Sysmon 1. Не довіряйте тексту сценаріїв.

## Поля виводу { #fields }

| Поле | Тлумачення |
| --- | --- |
| `RecordType`, `State` | Тип запису та стан декодування. Клас описує структуру, екземпляр містить значення. |
| `Comp`, `CompSource` | Ім’я комп’ютера та його джерело. Під час автоматичного аналізу записується спосіб визначення імені. Невідоме ім’я залишається порожнім. |
| `User`, `UserSource`, `CreatorSID` | SID автора й відоме ім’я, якщо воно доступне. Нерозпізнаний SID залишається числовим. |
| `Namespace`, `NamespaceSource`, `ChildNamespace` | Простір імен, підстава його визначення та повний шлях дочірнього простору. |
| `NamespaceOwnerSID`, `NamespaceDACL` | Власник дескриптора безпеки простору імен і дискреційні дозволи у збереженому порядку. Маски подають числові права WMI. Вихідні байти залишаються у властивостях. |
| `Class`, `SuperClass`, `Name` | Клас, батьківський клас та ім’я екземпляра, якщо воно є. |
| `EventNamespace`, `QueryLanguage`, `Query`, `EventAccess` | Джерело подій, мова запиту, умова й обмеження доступу у фільтрі. |
| `ExecutablePath`, `CommandLineTemplate` | Збережений виконуваний файл і шаблон команди. Аргументи можуть містити підстановки. |
| `ScriptingEngine`, `ScriptFileName`, `ScriptText` | Рушій сценарію, посилання на файл і вбудований текст. Саме ім’я файла не містить його вмісту. |
| `Filter`, `Consumer`, `MaintainSecurityContext` | Вихідні шляхи фільтра та споживача й ознака збереження контексту безпеки. |
| `FilterStatus`, `FilterRecordID`, `ConsumerStatus`, `ConsumerRecordID` | Результат зіставлення кожного посилання та локальний ідентифікатор запису за єдиного збігу. |
| `ClassTimeUTC`, `InstanceTime1UTC`, `InstanceTime2UTC` | Час заголовків в UTC. Це не час створення. Див. [Часова шкала](#timeline-behavior). |
| `Properties` | Типи оголошених властивостей або типізовані значення екземпляра. У CSV об’єкт записується як JSON в одній клітинці. `CIMObjectOffset` указує на зміщення в області даних. Вкладені об’єкти не декодуються рекурсивно. |
| `SourceFile`, `IndexFile`, `MappingFile`, `MappingGeneration` | Відносний шлях до джерела та супутні файли в тій самій теці. Вибирається найновіше придатне покоління зіставлень. |
| `IndexKey`, `IndexPage`, `RecordID` | Шлях в індексі, логічна сторінка індексу й ідентифікатор об’єкта (логічна сторінка та ID запису). Для ідентифікації враховуйте також файл джерела. |
| `LogicalPage`, `Offset`, `Size` | Логічна сторінка об’єкта, фізичне зміщення першого фрагмента та довжина в індексі в байтах. Наступні сторінки можуть розташовуватися окремо. |
| `Problems` | Помилки читання або декодування. Перевірте їх, перш ніж зробити висновок про відсутність значення. |

## Часова шкала { #timeline-behavior }

Час у заголовках не показує, коли об’єкт створено чи змінено. Під час тестів у Windows 11 кожен клас і екземпляр, записаний під час роботи служби WMI, отримував час, коли служба відкрила репозиторій, плюс 100 наносекунд за кожен запис. Об’єкт, створений через кілька днів після запуску служби, показував час запуску. `InstanceTime2UTC` повторює `ClassTimeUTC` класу екземпляра.

`ClassTimeUTC` і `InstanceTime1UTC` показують лише те, що Windows востаннє записала об’єкт у цей час або пізніше. Тому `super-timeline` не розміщує рядки WMI на часовій шкалі й рахує їх як записи без часу. Щоб датувати реєстрацію, шукайте її в журналі WMI Activity чи подіях Sysmon 19–21.

## Охоплення й обмеження { #limits }

Juntei завжди використовує таблиці відповідності об’єктів та індексу з одного файлу. Якщо копії одного покоління відрізняються, пріоритет має повна пара, а потім пара з найбільшою кількістю декодованих записів. Juntei перевіряє старіше покоління, лише коли не вдається декодувати жодного об’єкта з новішого. Файл таблиці відповідності, який не вдається прочитати, також робить інвентар неповним, бо його покоління невідоме і воно може бути найновішим. У полях `MappingFile` і `Problems` указано вибрану копію та причину вибору.

`Indexed` означає доступ через вибраний індекс. `IndexWithWarnings` указує на проблему репозиторію. `Partial` зберігає доступні поля. `Undecoded` указує на проблему вхідних даних або об’єкта. Ці стани не розрізняють активні й видалені підписки.

[Persistence Hunter](../persistence-hunter/index.md#wmi_event_subscription) окремо шукає в необроблених даних рядки, що могли залишитися після видалення. Перебудова або повторне використання сторінок може стерти сліди. Жоден із методів не опитує постачальників WMI у працюючій системі.

Підтримується формат 2.2 покоління Vista з 64-символьними ідентифікаторами. Старий формат XP не підтримується. Межі обходу індексу й обсягу декодованих даних зростають із розміром файлів репозиторію, тож великий серверний репозиторій читається повністю. Глибина успадкування також обмежена. Про досягнення будь-якої межі повідомляється у виводі.

Перевірено на даних із Windows 7, Windows 10 22H2, Windows 11, Windows Server 2016 і 2019.

## Додаткові матеріали { #further-details }

- [`parse-file wmi-repository`](../commands/execution.md#parse-file-wmi-repository) · [Репозиторій WMI](../resources/validation.md#wmi-repository)
- Microsoft Learn · [WMI](https://learn.microsoft.com/en-us/windows/win32/wmisdk/receiving-events-at-all-times) · [`__EventFilter`](https://learn.microsoft.com/en-us/windows/win32/wmisdk/--eventfilter) · [`__FilterToConsumerBinding`](https://learn.microsoft.com/en-us/windows/win32/wmisdk/--filtertoconsumerbinding)
- [Sysmon 1, 19–21](https://learn.microsoft.com/en-us/sysinternals/downloads/sysmon) · [Security 4688](https://learn.microsoft.com/en-us/windows/security/threat-protection/auditing/event-4688)
- [Joachim Metz, dtformats](https://github.com/libyal/dtformats/blob/main/documentation/WMI%20repository%20file%20format.asciidoc) · [Mandiant FLARE, python-cim](https://github.com/mandiant/flare-wmi/tree/master/python-cim) · [Sootmark WMI](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)
