# Журнали інструментів віддаленого доступу { #remote-access-tool-logs }

## Що записують журнали { #what-the-logs-record }

Інструменти віддаленого доступу ведуть власні журнали на комп'ютері, де вони працюють. Зловмисники
встановлюють ці інструменти для інтерактивного доступу й передавання файлів, бо вони підписані й часто
дозволені. Журнали фіксують ідентифікатор (ID), ім'я та адресу іншої сторони, спосіб схвалення
підключення, час його початку й завершення, надіслані файли та виконані команди.
`parse-file remote-access` читає:

- **AnyDesk:**
  - `connection_trace.txt`: по рядку на кожен запит на підключення з його напрямком, результатом
    (`User` для запиту, який прийняв локальний користувач, `Passwd` для пароля, `Token` для
    збереженого входу та `REJECTED`) та AnyDesk ID іншої сторони;
  - `file_transfer_trace.txt`: початок і завершення кожного передавання файлу з назвою файлу;
  - журнали трасування (`ad.trace`, `ad_svc.trace` і журнали власних збірок): запити на сеанс, ID,
    адреса, операційна система та версія іншої сторони, результати автентифікації, завершення кожного
    сеансу, папки, з яких надсилалися файли, і командні рядки, з якими запускався AnyDesk.
- **TeamViewer:**
  - `Connections_incoming.txt`: кожне завершене вхідне підключення з ID та ім'ям іншої сторони,
    початком і кінцем, локальним користувачем і типом підключення;
  - `Connections.txt`: кожне вихідне підключення з тими самими полями, крім імені;
  - `TeamViewer<version>_Logfile.log`: вхідні та вихідні запити на сеанс, учасники кожного сеансу,
    адреса іншої сторони, передавання файлів і завершення кожного сеансу.
- **Splashtop Streamer:**
  - `SPLog.txt`: клієнти, що підключаються, з їхніми іменами та адресами, сеанси, передавання файлів і
    відключення;
  - `FTCLog.txt`: по рядку на кожне передавання файлу з файлом, його розміром, напрямком, результатом,
    а також ім'ям та адресою іншої сторони.
- **RustDesk:** журнали в його папці `log`: адреса, з якої надійшло кожне підключення, спосіб
  автентифікації та причина закриття.
- **Atera:** `log.txt` кожного пакета агента. Термінал консолі
  (`AgentPackageRunCommandInteractive`) записує кожну команду, яку виконав технік, папку, у якій її
  виконано, і її вивід.
- **ScreenConnect:** `user.config` клієнта: хости-ретранслятори, до яких підключався клієнт, з адресою,
  у яку розв'язався кожен із них (`HostToAddressMap`), і папка, з якої востаннє надсилалися файли
  (`SendFilesDirectory`). Часових позначок у ньому немає.

<span class="evidence-strength">Найобґрунтованіший висновок:</span> інструмент зафіксував підключення
з указаним ID або адресою в записаний час, а також передавання, які він занотував. Запис про
підключення не показує, хто був по той бік і що ця людина робила під час сеансу. Підтверджуйте
даними про входи в систему, створення процесів і доказами з файлової системи.

## Розташування та збирання { #location-and-collection }

```text
C:\ProgramData\AnyDesk\connection_trace.txt
C:\ProgramData\AnyDesk\file_transfer_trace.txt
C:\ProgramData\AnyDesk\ad_svc.trace
C:\Users\<user>\AppData\Roaming\AnyDesk\ad.trace
C:\Users\<user>\AppData\Roaming\AnyDesk\connection_trace.txt
C:\Program Files\TeamViewer\Connections_incoming.txt
C:\Program Files\TeamViewer\TeamViewer15_Logfile.log
C:\Users\<user>\AppData\Roaming\TeamViewer\Connections.txt
C:\Program Files (x86)\Splashtop\Splashtop Remote\Server\log\SPLog.txt
C:\Program Files (x86)\Splashtop\Splashtop Remote\Server\log\FTCLog.txt
C:\Windows\ServiceProfiles\LocalService\AppData\Roaming\RustDesk\log\server\
C:\Users\<user>\AppData\Roaming\RustDesk\log\
C:\Program Files\ATERA Networks\AteraAgent\Packages\AgentPackageRunCommandInteractive\log.txt
C:\ProgramData\ScreenConnect Client (<id>)\user.config
C:\Windows\SysWOW64\config\systemprofile\AppData\Local\ScreenConnect Client (<id>)\user.config
```

Установлений AnyDesk записує свої службові файли в `ProgramData`; портативна копія записує їх в
`AppData` користувача. Власні збірки AnyDesk використовують підпапки `ad_<name>`. TeamViewer записує
`TeamViewer<version>_Logfile.log` поруч із програмою, а також в `AppData` користувача, коли працює без
установлення. Вхідний каталог і `auto-parse` знаходять ці журнали за назвами: `Connections.txt` — лише
в папці `TeamViewer`, а журнали RustDesk — лише в папці `RustDesk`, бо інші програми використовують
такі самі назви. `log.txt` Atera читається лише в папці `AgentPackage<name>`, а `user.config` — лише
в папці `ScreenConnect Client`. Для окремого файлу використовуйте `-f`; спосіб його читання все одно
визначають його назва й папки.

Інструменти виконують ротацію журналів (`ad.trace.old`, `TeamViewer15_Logfile_OLD.log`) і зберігають
лише останні. Збирайте папки повністю, разом із ротованими копіями. Kumade типово збирає журнали
AnyDesk, TeamViewer, Splashtop і RustDesk. Його необов'язкова група `--remote-logs` додає журнали пакетів Atera, а
`--remote-profiles` додає `user.config` ScreenConnect, також із профілів користувачів і системного профілю.

Клієнт ScreenConnect записує свої підключення, команди й передавання файлів не у файли, а в журнал
подій Application; читайте їх за допомогою Hayabusa. Самостійно розгорнутий сервер ScreenConnect
зберігає свої сеанси в `App_Data\Session.db`, який ця команда поки що не читає.

## Застереження для аналітика { #analyst-cautions }

- **Годинники різняться між інструментами та журналами.** `TimeZone` показує, як отримано кожне
  значення `Time`:
  - `UTC`: інструмент пише UTC. Так роблять журнали трасування AnyDesk, а у Windows — і обидва списки
    AnyDesk. Обидва списки підключень TeamViewer також пишуть UTC.
  - Зміщення, як-от `+09:00`: його записує журнал. RustDesk записує його в кожному рядку. TeamViewer
    записує зміщення комп'ютера в рядках `Start:` свого журналу: кожен рядок бере зміщення
    попереднього рядка `Start:`, а рядки, що стоять вище за всі такі рядки, — зміщення першого з них.
    Зміна часу під час роботи (перехід на літній час) зсуває часи на годину до наступного рядка
    `Start:`.
  - `Local`: місцевий час комп'ютера без записаного зміщення (`FTCLog.txt` у Splashtop, журнали
    Atera, списки AnyDesk у Linux і macOS, журнал TeamViewer без рядка `Start:`). Тоді `Time` теж не має
    зміщення: `super-timeline` використовує його лише з `--assume-offset`.
  - `Local (no year)`: `SPLog.txt` у Splashtop записує місяць і день без року, тому
    `Time` порожнє. `TimeWritten` зберігає час у записаному вигляді.

  Juntei ніколи не бере час із власних часових позначок файлу.
- **Atera записує дати в регіональному форматі комп'ютера**, як-от `2022/12/27` на японському
  комп'ютері та `01/09/2022` на французькому. Juntei визначає порядок дня й місяця за всім файлом: його
  видає день, більший за 12. Якщо жодна дата цього не показує, `Time` порожнє, а `Problems` пояснює
  причину; читайте `TimeWritten` з урахуванням регіональних налаштувань комп'ютера.
- **Списки AnyDesk мають точність до хвилини й не містять невдалих спроб.** У Windows спроби введення
  пароля, які не було прийнято, не мають окремого рядка. Спроби (`AuthenticationFailed`) і секунду,
  коли кожен сеанс почався й завершився, шукайте в журналах трасування.
- **Чия це адреса?** Рядок AnyDesk `Logged in from` (`RemoteAddress` з `relay` у
  `Detail`) дає адресу, з якої інша сторона підключилася через ретранслятор AnyDesk. Якщо обидва
  комп'ютери мають спільну публічну адресу, вона однакова з обох боків. `External address`
  (`LocalAddress`) — власна публічна адреса цього комп'ютера. `[address] Incoming connection` — адреса
  іншої сторони за прямого підключення, часто приватна.
- **Напрямок указано з боку, що записав журнал.** У `file_transfer_trace.txt` файл, надісланий на цей
  комп'ютер, — це `download`, а надісланий із нього — `upload`. `Send file` у TeamViewer надсилає з
  цього комп'ютера; `Write file` записує тут отриманий файл.
- **ID іншої сторони — це не людина.** Він ідентифікує встановлення. Зловмисник може встановити
  інструмент на будь-який комп'ютер, а деякі версії дозволяють користувачеві задати псевдонім.
- **Серед учасників TeamViewer є й цей комп'ютер.** `Participant`, чий ID збігається з тим, під яким
  увійшов TeamViewer, має цей ID у `LocalID`, а не в `RemoteID`.
- **Підключення Splashtop з `127.0.0.1`** належать його власним процесам і не потрапляють до подій.
  З `--all-lines` усі рядки все одно є у виводі.
- **Не кожне повідомлення є подією.** Juntei видає як події лише повідомлення, перелічені в
  `EventType`. Інструменти змінюють свої повідомлення від версії до версії: додайте `--all-lines`, щоб
  зберегти кожен рядок, і шукайте в `Message`.

## Аналіз за допомогою Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file remote-access <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find AnyDesk, TeamViewer, Splashtop and RustDesk logs
  -f, --file <FILE>      Parse one log
  -a, --all-lines        Keep every log line, not only the events

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file remote-access -d evidence/ -o remote-access-logs.csv
juntei parse-file remote-access -d evidence/ -t jsonl \
  | jq 'select(.EventType == "Connection" or .EventType == "FileTransfer")'
juntei parse-file remote-access -f TeamViewer15_Logfile.log --all-lines -o teamviewer.csv
```

Типовий формат файлу — CSV. З `-t csv`, `-t json` або `-t jsonl` без `-o` записи надходять у stdout.
Без обох параметрів відображається лише підсумок: кількість журналів і подій, а також ID віддалених
сторін, віддалені адреси та файли, що трапляються найчастіше. Додайте `-C`, щоб перезаписати наявний
результат. Вивід ніколи не записується поверх одного з вхідних файлів, навіть із `-C`.

Juntei створює один запис на кожну подію в порядку файлів і рядків. З `--all-lines` кожен інший рядок
теж стає записом із `Line` як `EventType`. Рядок без власного часу, як-от блок, який TeamViewer пише
після кожного рядка `Start:`, або продовження повідомлення на кількох рядках, додається до `Message`
попереднього рядка.

Пошкодження не зупиняє роботу. Про файл без жодного рядка у форматі його журналу, як-от порожній
журнал, повідомляється, і його пропущено. Рядок із датою, якої не існує, зберігає свій запис без
`Time`, а `Problems` пояснює причину. Файл, що не є коректним UTF-8 чи UTF-16, читається із заміною
недійсних байтів, і `Problems` про це повідомляє.

## Поля виводу { #output-fields }

| Поле | Інтерпретація |
|---|---|
| `Time` | Час події: UTC (RFC 3339, закінчується на `Z`), коли інструмент пише UTC або зміщення; місцевий час без зміщення, коли він не пише ні того, ні іншого; порожнє, коли немає повної дати (`SPLog.txt` у Splashtop), немає часу взагалі (`user.config` у ScreenConnect) або неможливо відрізнити день від місяця (Atera). Точність — та, з якою час записано. |
| `EndTime` | Завершення підключення для списків підключень TeamViewer (UTC). |
| `TimeWritten` | Дата й час точно так, як їх записує журнал. |
| `TimeZone` | Як отримано `Time`: `UTC`, записане зміщення, як-от `+09:00`, `Local` або `Local (no year)`. У разі некоректного часового зміщення поле `Time` залишається порожнім. Див. `Problems`. |
| `Tool` | `AnyDesk`, `TeamViewer`, `Splashtop`, `RustDesk`, `Atera` або `ScreenConnect`. |
| `EventType` | `Connection`, `ConnectionRequest`, `ConnectionAccepted`, `SessionRequest`, `SessionStart`, `SessionEnd`, `Participant`, `ParticipantRemoved`, `RemoteID`, `RemoteAddress`, `RemoteInfo`, `LocalID`, `LocalAddress`, `Authentication`, `AuthenticationFailed`, `FileTransfer`, `CommandLine`, `Command`, `CommandOutput`, `WorkingDirectory`, `Setting` або `Line` з `--all-lines`. |
| `Direction` | `Incoming` або `Outgoing` з боку, що записав журнал, якщо журнал це вказує. |
| `RemoteID` | Ідентифікатор AnyDesk або TeamViewer віддаленої сторони. Для `RemoteAddress` в AnyDesk Juntei лише раз використовує попередній ідентифікатор з того самого процесу й потоку. Якщо записано волокно, воно теж має збігатися. |
| `RemoteName` | Ім'я іншої сторони, як вона сама його вказала: ім'я комп'ютера, ім'я облікового запису TeamViewer або відображуване ім'я Splashtop. Для ScreenConnect — хост-ретранслятор. |
| `RemoteAddress` | Адреса й порт іншої сторони у записаному вигляді. |
| `LocalID` | AnyDesk ID або TeamViewer ID цього комп'ютера з попередніх рядків того самого журналу. |
| `LocalAddress` | Публічна адреса цього комп'ютера, як її бачив AnyDesk (`External address`). |
| `LocalUser` | Користувач Windows, якого TeamViewer зафіксував для підключення. |
| `ProfileUser` | Профіль, у якому лежить журнал: папка над `AppData`, як-от `LocalService` для служби RustDesk. Порожнє для журналів поза профілем. |
| `Authentication` | Як схвалено підключення, у записаному вигляді: `User`, `Passwd`, `Token` або `REJECTED` в AnyDesk, `Authenticated by local user`, `Passphrase not accepted`, `ok` у Splashtop. |
| `ConnectionType` | Тип підключення TeamViewer, як-от `RemoteControl` або `FileTransfer`. |
| `ConnectionID` | GUID підключення TeamViewer, ID сеансу Splashtop або номер підключення RustDesk (`#7`). |
| `File` | Файл або папка передавання, робоча папка Atera або `SendFilesDirectory` у ScreenConnect у записаному вигляді. |
| `FileAction` | Що з ним сталося, як-от `download start`, `upload finish`, `prepare`, `send`, `write` або `upload completed`. |
| `Detail` | Решта події: ретранслятор, відбиток, операційна система або версія, причина закриття сеансу, спосіб і розмір передавання, командний рядок, команда Atera або її вивід, параметр ScreenConnect. |
| `Message` | Початковий запис разом із рядками продовження. Якщо в ScreenConnect кілька ретрансляторів, `Setting` зберігає весь XML-запис, а кожен запис `RemoteAddress` зберігає відповідну пару вузла й адреси. |
| `Log` | Який це журнал інструмента: `connection_trace`, `file_transfer_trace`, `trace`, `Connections_incoming`, `Connections`, `Logfile`, `SPLog`, `FTCLog`, `log`, `package log` або `user.config`. |
| `SourceFile` | Прочитаний файл: шлях відносно вхідного каталогу або його назва з `-f`. |
| `Line` | Номер рядка у файлі; для `user.config` — рядок, з якого починається параметр. |
| `Problems` | Дата, якої не існує, недійсний текст або шлях не в Unicode. Не приховуйте. |

JSON і JSONL мають ті самі поля: `Line` — число, `Problems` — список, а порожні значення дорівнюють
`null`.

## Поведінка в хронології { #timeline-behavior }

`auto-parse` зберігає записи як `LateralMovement/RemoteAccessLogs.csv` (або `.json`/`.jsonl`) і додає
їх до об'єднаної хронології `-j`. З `-Z` часи в UTC відображаються з цим зміщенням; `TimeWritten` і
місцеві часи залишаються без змін. `super-timeline` створює одну подію з `Time` кожного запису з
позначкою інструмента та події, як-от `AnyDesk session request`, і другу — з `EndTime` підключення.
Місцевий час без зміщення стає подією лише з `--assume-offset`, а запис без повної дати зараховується
до записів без часу.

## Стратегія розслідування { #investigation-strategy }

1. Складіть перелік записів `Connection`: ID іншої сторони, як було схвалено кожен запит
   (`Authentication`) і коли. Для підключення `Passwd` або `Token` нікому не потрібно було сидіти за
   клавіатурою.
2. Знайдіть ці ID у журналах трасування та журналі TeamViewer, щоб дізнатися адреси, з яких вони
   підключалися (`RemoteAddress`), і точний початок та кінець сеансу.
3. Перегляньте записи `FileTransfer`, щоб знайти занесені інструменти або винесені дані, і
   використовуйте назви файлів як точки переходу до `$MFT`, журналу USN і Defender.
4. Перевірте записи `CommandLine` на `--install`, `--set-password` або `--start-with-win`: це ознаки
   встановлення для доступу без участі користувача. Читайте записи Atera `Command` і `CommandOutput`,
   щоб побачити, що було виконано і що це повернуло.
5. Використовуйте хости-ретранслятори та адреси ScreenConnect як індикатори: той самий екземпляр на
   інших комп'ютерах указує на того самого оператора.
6. Підтверджуйте подіями створення служб і входу в систему, даними Prefetch і Amcache про перший запуск
   інструмента, а для адрес — журналами брандмауера або проксі.

## Перевірені версії { #tested-versions }

Тести використовують публічні файли, результати яких незалежно прочитали інші інструменти:

- AnyDesk 9.8.3 у Windows 11 та AnyDesk 8.1.0 в Ubuntu з лабораторних даних DLEAPP, звірені з
  очікуваними результатами DLEAPP.
- TeamViewer 15.50.5 у Windows 10 з тестових файлів plaso, звірений із парсерами TeamViewer у plaso.
  Сеанс у журналі, в UTC, збігається з початком і кінцем вхідного підключення.
- Уривки журналів AnyDesk 7.0 і Splashtop 3.52 з DFIRArtifactMuseum, отримані в лабораторії
  Synacktiv.
- Журнал RustDesk, написаний для тестів у форматі RustDesk.
- Журнали команд Atera, написані для тестів на основі рядків, які опублікували Synacktiv (французький
  комп'ютер), а також JPCERT/CC і Trend Micro (японський комп'ютер); їх прочитано з днем на першому
  місці та з роком на першому місці.
- `user.config` ScreenConnect, написаний для тестів; публічного файлу для порівняння не знайдено.
- Порожні файли, файли з іншим вмістом, текст, що не є коректним UTF-8 чи UTF-16, і дати, яких не
  існує.

Новішу структуру журналу Splashtop і TeamViewer 10 перевірено на рядках із публічних описів.
База даних сервера ScreenConnect (`Session.db`) поки що не читається: жоден публічний зразок не
показує, як у ній зберігаються часи.

## Додаткові відомості { #further-details }

- [Віддалений доступ (з боку користувача)](remote-access.md): підключення, які користувач здійснював із цього комп'ютера
- [Synacktiv: Legitimate RATs — комплексний криміналістичний аналіз звичних підозрюваних](https://www.synacktiv.com/en/publications/legitimate-rats-a-comprehensive-forensic-analysis-of-the-usual-suspects)
- [AnyDesk: Що таке файли трасування?](https://support.anydesk.com/docs/what-are-trace-files)
- [TeamViewer: Як знайти файли журналів](https://www.teamviewer.com/en/global/support/knowledge-base/teamviewer-classic/contact-support/find-your-log-files/)
- [Артефакти AnyDesk у DLEAPP](https://github.com/abrignoni/DLEAPP/blob/main/scripts/artifacts/anyDesk.py)
- [Парсери TeamViewer у plaso](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/text_plugins/teamviewer.py)
- [RustDesk](https://github.com/rustdesk/rustdesk)
- [JPCERT/CC і Trend Micro: аналіз легітимних інструментів, якими зловживають в атаках програм-вимагачів під керуванням людей (JSAC 2023)](https://jsac.jpcert.or.jp/archive/2023/pdf/JSAC2023_1_1_yamashige-nakatani-tanaka_en.pdf)
