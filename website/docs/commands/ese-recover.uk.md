# Відтворення журналів ESE { #ese-log-replay }

SRUM (`SRUDB.dat`), WebCache Internet Explorer і застарілого Edge (`WebCacheV01.dat`), індекс
Windows Search (`Windows.edb`) і журналювання доступу користувачів (User Access Logging: `Current.mdb`
та інші файли `.mdb`) — це бази даних Extensible Storage Engine (ESE). ESE спершу записує кожну зміну
до своїх журналів транзакцій і лише пізніше — до файлу бази даних. Тому база даних, скопійована, поки
Windows тримала її відкритою, зазвичай *«брудна»* (dirty): її заголовок повідомляє Dirty Shutdown, а
найновіші зміни зафіксованих транзакцій досі є лише в журналах.

Juntei читає ці журнали та відтворює їх у пам’яті, як це робить власне м’яке відновлення Windows
(`esentutl /r`), не змінюючи ні бази даних, ні журналів.

## Файли потоку журналів { #files-of-a-log-stream }

Журнали лежать поруч із базою даних і мають спільне базове ім’я з трьох символів:

| Файл | Вміст |
|---|---|
| `<base>.log` | Поточне покоління журналу |
| `<base>XXXXX.log`, `<base>XXXXXXXX.log` | Завершені покоління, пронумеровані в шістнадцятковому вигляді |
| `<base>.chk` | Контрольна точка: з неї починається відтворення |
| `<base>res00001.jrs`, `<base>tmp.log` | Резервні журнали, для відтворення не потрібні |

| База даних | Папка | Базове ім’я |
|---|---|---|
| `SRUDB.dat` | `C:\Windows\System32\sru\` | `SRU` |
| `WebCacheV01.dat` | `%LOCALAPPDATA%\Microsoft\Windows\WebCache\` | `V01` |
| `Windows.edb` | `C:\ProgramData\Microsoft\Search\Data\Applications\Windows\` | `MSS`, `edb` (`*.jtx`, `*.jcp`) |
| `ntds.dit` | `C:\Windows\NTDS\`, `C:\Windows\Logs\` | `edb` |
| `Current.mdb`, `{GUID}.mdb`, `SystemIdentity.mdb` | `C:\Windows\System32\LogFiles\Sum\` | `Svc` |

`auto-parse --no-log-replay` використовує вихідні сторінки і для таблиць, і для часової шкали JSONL. З параметром `-l` команда `ese-recover` шукає лише у вказаному каталозі. Навіть із `-C` вихідну базу даних і журнали перезаписати неможливо.

Збирайте всю папку. Juntei використовує той потік журналів, файли якого мають підпис журналу бази
даних, яким би не було його базове ім’я, і пропускає файли будь-якого іншого потоку.

## У парсерах { #in-the-parsers }

`parse-ese srum`, `parse-ese ual`, `parse-ese webcache` і `parse-ese windows-search` за замовчуванням
відтворюють журнали, коли база даних «брудна», а її журнали та контрольна точка лежать поруч із нею.
Консоль повідомляє, що було відтворено:

```text
SRUDB.dat: recovered the dirty database in memory with its transaction logs (SRU.chk and 12 log files): generations 0x7 to 0xC (2026-12-17 06:55:05.642 UTC to 2026-12-17 06:55:05.811 UTC), 3356 log records, 237 page changes redone (1415 already in the file), 61 transactions committed, 0 left open and rolled back.
```

Підсумок результатів рахує бази даних, відновлені в такий спосіб
(`Recovered with transaction logs (in memory)`), і ті, що лишилися «брудними». У
[`auto-parse`](auto-parse.md) запис кожного завдання в `manifest.json` перелічує «брудні» бази даних
у `EseLogReplay`: використані файли, покоління, кількість записів і транзакцій або причину, з якої
відтворення відхилено. З `--vhdx` або `--e01` файли потоку журналів, що лежать поруч зі скопійованою
базою даних, копіюються разом із нею.

`--no-log-replay` читає «брудну» базу даних такою, як вона є, як це робили попередні версії Juntei.
Використовуйте цей параметр, щоб побачити, що містить сам файл, наприклад щоб порівняти його з
відтвореним результатом.

## Коли відтворення відхиляється { #when-replay-is-refused }

Juntei радше відмовляється, ніж вгадує. У такому разі він читає базу даних такою, як вона є, виводить
причину, повідомляє про це як про проблему й рахує базу даних як залишену «брудною». Він відмовляється,
коли:

- покоління журналу відсутнє, пошкоджене або походить з іншого потоку журналів (кожне покоління має
  йти за попереднім, зі збіжними часами створення та контрольними сумами);
- базі даних потрібне покоління журналу, новіше за найновіший знайдений журнал;
- запис журналу має тип, який Juntei не відтворює: стискання бази даних, переміщення сторінок,
  очищення (scrubbing) або формат журналу Windows 7;
- сторінка не така, якою її очікують журнали;
- відтворення утримувало б понад 1 GiB змінених сторінок, прочитало б понад 50 мільйонів записів
  журналу або понад 4 GiB журналів.

«Брудна» база даних, поруч із якою немає її власного потоку журналів, читається такою, як вона є, і
рахується як залишена «брудною», як і раніше.

## `ese-recover` { #ese-recover }

`juntei ese-recover` записує відновлену копію «брудної» бази даних: з відтвореними журналами та
заголовком, позначеним як Clean Shutdown, для інструментів, які читають лише узгоджені бази даних.
База даних і журнали лише читаються, а копія ніколи не може бути одним із цих файлів, навіть з `-C`.

```text
Version: 1.3.1 (IIS Armageddon Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei ese-recover -f <FILE> -o <FILE> [OPTIONS]

Input:
  -f, --file <FILE>  The dirty ESE database (SRUDB.dat, WebCacheV01.dat, Windows.edb, Current.mdb, ntds.dit, ...)
  -l, --logs <DIR>   Override log discovery with this folder (.log/.chk or .jtx/.jcp)

Output:
  -o, --output <FILE>  The recovered copy to write (never one of the inputs, which are only read)
  -C, --clobber        Overwrite the output file

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei ese-recover -f SRUDB.dat -o SRUDB-recovered.dat
juntei ese-recover -f evidence/WebCacheV01.dat -l evidence/WebCache -o WebCacheV01-recovered.dat
```

Консоль перелічує відтворені файли, покоління та їхні часи, лічильники, а також SHA-256 бази даних і
копії. База даних, яку вже коректно закрито, копіюється без змін. Якщо журналів бази даних не знайдено
або відтворення відхилено, `ese-recover` завершується з кодом стану 1 і нічого не записує.

## Порівняння з `esentutl /r` { #comparison-with-esentutl-r }

| | Juntei | `esentutl /r` |
|---|---|---|
| Файли доказів | Лише читаються: відтворення відбувається в пам’яті або записується в новий файл командою `ese-recover` | Змінює базу даних і журнали на місці, тому запускайте його на копії |
| Платформа | Linux, macOS і Windows | Лише Windows |
| Версії баз даних | Журнали з Windows 8 і Windows Server 2012 та новіших | Ті, що підтримує його власна версія ESE: старіша Windows може відхилити новішу базу даних |
| Відсутні або пошкоджені журнали | Відхиляється із зазначенням причини; база даних читається такою, як вона є | Зупиняється з помилкою |
| Транзакції, залишені відкритими | Відкочуються | Відкочуються |
| Журнали Windows 7 | Відхиляються | Відтворюються версією Windows, яка їх підтримує |

## Перевірка { #validation }

Відтворення — це порт коду відновлення Extensible Storage Engine від Microsoft (ліцензія MIT) у
[ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser). Кожна таблиця, кожен індекс і
кожне довге значення, які воно дає, збігаються з результатом власного відновлення Windows у
19 сценаріях, згенерованих за допомогою ESE з Windows 11 (вставлення, розщеплення сторінок, оновлення,
видалення та злиття, довгі значення, вторинні індекси, оновлення escrow, транзакції, залишені
відкритими, сторінки розміром 4, 8 і 32 КБ та старіші формати баз даних), а також на «брудному»
`SRUDB.dat` з Windows 11, узятому з реальної системи. Журнали Windows 7 відхиляються, оскільки не було
зразків, на яких їх можна було б перевірити.
