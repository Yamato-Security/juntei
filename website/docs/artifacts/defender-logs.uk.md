# Журнали захисту Microsoft Defender { #microsoft-defender-protection-logs }

## Що записують журнали { #what-the-logs-record }

Microsoft Defender веде власні текстові журнали для усунення неполадок, окремо від журналів подій.
Вони часто ще містять відомості про те, що запускалося й що було знайдено, коли журнали подій уже
перезаписано або очищено. `parse-file defender-logs` читає:

- **Журнали захисту** (`MPLog-<date>-<time>.log`):
  - програми, для яких Defender сканував файли, з ідентифікатором процесу кожної програми та файлом, на
    який пішло найбільше часу (`EstimatedImpact`), а також лічильники сканування процесу
    (`ProcessCounts`);
  - виявлення (`DetectionAdd`, `DetectionEvent`), що з ними було зроблено (`DetectionClean`,
    `ThreatAction`), і сканування, які їх знайшли (`ResourceScan`);
  - командні рядки, про які повідомив Defender (`Threat`, `Lowfi`), а також сканування й виявлення в
    пам'яті процесів (`EmsScan`, `EmsDetection`);
  - файли, перевірені в хмарі, з їхніми SHA-1 і SHA-256 (`SdnQuery`), файли, які фільтр файлової системи
    заблокував або не зміг просканувати (`BlockedFile`, `UnsuccessfulScan`), файли, вердикт для яких
    Defender перестав кешувати (`FilterCachingDisabled`), і початкові назви файлів (`OriginalFileName`);
  - телеметрію моніторингу поведінки: процес із його ідентифікатором, шляхом до виконуваного файлу,
    SHA-256 і поведінковою сигнатурою, якій він відповідав (`BmTelemetry`);
  - винятки для шляхів і процесів (`Exclusion`, `ProcessExclusion`), налаштування та зміни захисту в
    реальному часі (`RtpPerf`, `RtpConfigChange`) і заголовки журналів служби (`LogHeader`).
- **Журнали виявлень** (`MPDetection-<date>-<time>.log`): запуски й зупинки служби та версії продукту,
  рушія й сигнатур (`ServiceStarted`, `ServiceStopped`, `Version`).

Більшість рядків у цих журналах — власні повідомлення Defender для усунення неполадок. Juntei
експортує записи, перелічені вище.

<span class="evidence-strength">Найобґрунтованіший висновок:</span> Defender зробив запис у
зазначений у ньому час. Програма в записі `EstimatedImpact` або `BmTelemetry` працювала, коли Defender
сканував файли для неї. Виявлення — це вердикт продукту; воно не показує, що загрозу було запущено, а
запис про усунення загрози не показує, що її було повністю видалено.

## Розташування та збирання { #location-and-collection }

```text
C:\ProgramData\Microsoft\Windows Defender\Support\MPLog-<date>-<time>.log
C:\ProgramData\Microsoft\Windows Defender\Support\MPDetection-<date>-<time>.log
```

Вхідний каталог і `auto-parse` знаходять журнали за назвами в будь-якій папці. Інші файли Defender у
`Support`, як-от `MpCmdRun.log`, мають інші формати й не читаються. Defender із часом починає нові
журнали й зберігає лише частину з них, тому те, наскільки далеко в минуле вони сягають, різниться.
Збирайте всю папку `Support`. Kumade типово збирає її разом з рештою папки Defender.

Історія виявлень і карантин — окремі артефакти: див.
[Історія виявлень Defender](defender-history.md) і [Карантин Defender](defender-quarantine.md).

## Застереження для аналітика { #analyst-cautions }

- **Час.** `TimeZone` показує, як записано кожне значення `Time`:
  - `UTC`: рядок записує час, що закінчується на `Z` або має зміщення, і Juntei переводить його в UTC.
    Новіші журнали записують час і без `Z`: його читають як UTC усередині журналу служби, заголовок
    якого (`Current time: … UTC`) відстоїть від його першого рядка з часом не більше ніж на 60 секунд.
  - `Local`: блоки сканування ресурсів і дій щодо загроз записують місцевий час комп'ютера, місяць
    першим (`03-10-2022 14:49:22`). Тоді `Time` не має зміщення: `super-timeline` використовує його
    лише з `--assume-offset`.
  - `Unknown`: інший час, записаний без часового поясу, як-от у журналі виявлень або в рядку журналу,
    заголовок якого не показує, що це UTC.

  Juntei ніколи не бере час із власних часових позначок файлу.
- **Запис моніторингу поведінки датовано часом створення його процесу** — за FILETIME, який записує
  Defender (`ProcessCreationTime`). Блок також зберігає місцевий час, записаний Defender
  (`CreationTime` у `Details`).
- **Лічильники сканування процесу не мають власного часу.** `ProcessCounts` бере час попереднього
  рядка з часом, тобто початку сканування.
- **Рядки винятків перелічують і власні винятки Defender.** Щоразу, коли запускається захист у
  реальному часі, Defender записує свої винятки, зокрема вбудовані — для власних програм і для служби
  Windows Error Reporting. Час рядка винятку — це момент, коли Defender його записав, а не коли виняток
  було додано.
- **Шляхи подано так, як їх записав Defender**: шлях із літерою диска, шлях
  `\Device\HarddiskVolume<n>` або шлях `\\?\`, іноді з елементом архіву (`->`).

## Аналіз за допомогою Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file defender-logs <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find MPLog-*.log and MPDetection-*.log
  -f, --file <FILE>      Parse one log

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file defender-logs -d evidence/ -o defender-logs.csv
juntei parse-file defender-logs -d evidence/ -t jsonl \
  | jq 'select(.EntryType == "DetectionAdd" or .EntryType == "Threat")'
juntei parse-file defender-logs -f MPLog-20220310-113238.log -o mplog.csv
```

Типовий формат файлу — CSV. З `-t csv`, `-t json` або `-t jsonl` без `-o` записи надходять у stdout.
Без обох параметрів відображається лише підсумок: кількість журналів і записів, загрози, що
згадуються найчастіше, і зафіксовані винятки. Додайте `-C`, щоб перезаписати наявний результат. Вивід
ніколи не записується поверх одного з вхідних файлів, навіть із `-C`.

Juntei створює один вихідний запис на кожен запис журналу в порядку файлів і рядків. Пошкодження не
зупиняє роботу. Про порожній журнал, як-от журнал виявлень, що містить лише маркер порядку байтів,
повідомляється, і його пропущено. Обрізаний блок або текст, що не є коректним UTF-16 чи UTF-8, зберігає
свої записи, а `Problems` повідомляє, що було не так.

## Поля виводу { #output-fields }

| Поле | Інтерпретація |
|---|---|
| `Time` | Час запису: UTC (RFC 3339, закінчується на `Z`) або час без зміщення (`YYYY-MM-DD HH:MM:SS`), якщо журнал не записує свого часового поясу. Точність — та, з якою час записано. Порожнє, якщо запис не має часу, як-от журнал захисту в реальному часі, записаний до запуску захисту (`RTP Start:N/A`). |
| `TimeZone` | `UTC`, `Local` або `Unknown`. Див. застереження вище. |
| `Log` | `MPLog` або `MPDetection`. |
| `EntryType` | `EstimatedImpact`, `ProcessCounts`, `DetectionAdd`, `DetectionEvent`, `DetectionClean`, `ThreatAction`, `ResourceScan`, `Threat`, `Lowfi`, `EmsScan`, `EmsDetection`, `SdnQuery`, `BlockedFile`, `UnsuccessfulScan`, `FilterCachingDisabled`, `OriginalFileName`, `BmTelemetry`, `Exclusion`, `ProcessExclusion`, `RtpPerf`, `RtpConfigChange`, `LogHeader`, `ServiceStarted`, `ServiceStopped` або `Version`. |
| `ThreatName` | Назва загрози або сигнатури, як-от `Trojan:BAT/Vigorf.A`. |
| `Process` | Процес: програма, для якої Defender сканував файли, процес, що відкрив заблокований файл, процес, просканований у пам'яті, або шлях до виконуваного файлу із запису моніторингу поведінки. |
| `ProcessID` | Ідентифікатор процесу, записаний Defender. |
| `Path` | Файл, якого стосується запис: виявлений, просканований, заблокований, перевірений у хмарі або виключений файл. |
| `CommandLine` | Командний рядок запису `Threat` або `Lowfi`. Для цілі виявлення з префіксом `CmdLine:` тут також показано команду до необов’язкового маркера `;internalCmdLine:`. Повна ціль залишається в `Details`. |
| `SHA1` | SHA-1 файлу: із хмарної перевірки або файлу, на який була спрямована дія щодо загрози. |
| `SHA256` | SHA-256 файлу: із хмарної перевірки або виконуваного файлу із запису моніторингу поведінки. |
| `Action` | Що було зроблено, як-от `MP_THREAT_ACTION_QUARANTINE` або `quarantine`. |
| `Details` | Усі інші значення під мітками, які записав Defender, у порядку запису (`Label: value; …` у CSV). У JSON — об'єкт із цими значеннями; мітка, записана більше одного разу, як-от ресурси блоку, має всі свої значення в списку. |
| `SourceFile` | Прочитаний файл: шлях відносно вхідного каталогу або його назва з `-f`. |
| `Line` | Рядок, з якого починається запис. |
| `Problems` | Обрізаний блок, недійсний текст або шлях не в Unicode. Не приховуйте. |

Значення, що має власний стовпець, не повторюється в `Details`. Якщо запис містить мітку більше одного
разу, перше значення потрапляє в стовпець, а решта залишається в `Details`. JSON і JSONL мають ті самі
поля: `Line` — число, `Problems` — список, а порожні значення дорівнюють `null`.

## Поведінка в хронології { #timeline-behavior }

`auto-parse` зберігає записи як `SecurityProducts/DefenderLogs.csv` (або `.json`/`.jsonl`) і додає їх
до об'єднаної хронології `-j`. З `-Z` часи в UTC відображаються з цим зміщенням; місцеві й невідомі
часи залишаються без змін. `super-timeline` створює одну подію з `Time` кожного запису з позначкою
того, що зафіксував Defender, як-от `Defender detection added`,
`Defender scanned files for a process` або `Process created (Defender behavior monitoring)`. Час без
зміщення стає подією лише з `--assume-offset`.

## Стратегія розслідування { #investigation-strategy }

1. Перелічіть виявлення (`DetectionAdd`, `DetectionEvent`), їхні загрози та шляхи, а також що з ними
   було зроблено (`DetectionClean`, `ThreatAction`). Порівняйте їх з
   [історією виявлень](defender-history.md): журнали можуть зберігати виявлення, файлів історії яких
   уже немає.
2. Прочитайте командні рядки `Threat` і `Lowfi`: Defender повідомляє про підозрілі командні рядки,
   як-от вивантаження облікових даних або планування завдання. Звіт низької достовірності (`Lowfi`)
   нічого не блокує.
3. Перелічіть програми в записах `EstimatedImpact` і `BmTelemetry`: кожна з них працювала в той час, з
   указаним ідентифікатором процесу. Шукайте інструменти, які не мають інших слідів.
4. Візьміть значення SHA-1 і SHA-256 із записів `SdnQuery` і `BmTelemetry` як індикатори та шукайте їх
   у журналах інших комп'ютерів.
5. Перевірте записи `Exclusion` і `ProcessExclusion` на шляхи, що не належать самому Defender:
   виняток, доданий зловмисником, захищає його інструменти від сканування.
6. Підтверджуйте журналами подій Defender, даними Prefetch, Amcache і журналом USN.

## Перевірені версії { #tested-versions }

Тести використовують публічні файли й підраховують записи у власному тексті журналів:

- Журнали захисту Windows 10 і Windows Server 2022 після запусків APT Simulator, а також журнали CTF
  від Belkasoft, з DFIRArtifactMuseum. Парсер читає кожен рядок, який `mplog_parser` від Intrinsec
  читає з трьох журналів захисту, а також записи, які той пропускає (нумеровані рядки
  `DETECTION_ADD#1`, події виявлення з інших джерел, додаткові невдалі сканування та сканування EMS).
- Журнал виявлень із того самого CTF і порожній журнал виявлень.
- Журнал захисту, написаний для тестів парсера у форматах рядків, які документують CrowdStrike,
  Intrinsec і artefacts.help, із записами, яких бракує в публічних журналах.
- Обрізані блоки, зайвий останній байт у UTF-16 та інші файли в папці `Support`.

## Додаткові відомості { #further-details }

- [Історія виявлень Defender](defender-history.md): один файл на кожне виявлення
- [Карантин Defender](defender-quarantine.md): файли в карантині
- [CrowdStrike: як використовувати Microsoft Protection Logging для криміналістичних розслідувань](https://www.crowdstrike.com/en-us/blog/how-to-use-microsoft-protection-logging-for-forensic-investigations/)
- [Intrinsec mplog_parser](https://github.com/Intrinsec/mplog_parser)
- [ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser)
