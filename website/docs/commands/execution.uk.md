# Команди для файлів { #file-commands }

`parse-file` обробляє файли окремих артефактів: Prefetch, ярлики, Jump Lists, журнали використання .NET Framework, кеш URL-адрес CryptoAPI, історію виявлень, журнали й карантин Defender, журнали брандмауера Windows, збережені вкладки Блокнота Windows 11, історію й транскрипти PowerShell,
файли PST, OST, MSG і OFT Outlook, індексні файли кошика, файли завдань Task Scheduler, журнали AnyDesk, TeamViewer, Splashtop, RustDesk, Atera і ScreenConnect, журнали доступу IIS, Apache, Nginx і Tomcat, історії оболонок Unix та інтерактивних консолей Python і Node.js, а також кеші ескізів Explorer. Автоматичні Jump Lists використовують контейнер складеного
файлу (compound file); користувацькі Jump Lists мають інший двійковий формат. Обидва типи належать
до тієї самої команди артефакту.

Windows 11 22H2+ · [Журнали помічника із сумісності програм](../artifacts/pca.md) · `PcaAppLaunchDic.txt` · `PcaGeneralDb*.txt`

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file <COMMAND> [OPTIONS]

Commands:
  clr-usage-logs         Parse the .NET Framework's assembly usage logs (CLR_v4.0\UsageLogs\<program>.log)
  cryptnet-url-cache     Parse CryptoAPI's URL cache (certutil -urlcache downloads, CRLs and OCSP responses)
  defender-history       Parse Defender detection history
  defender-logs          Parse Defender MPLog and MPDetection logs
  defender-quarantine    Parse Defender quarantine
  firewall               Parse Windows Firewall logs (pfirewall.log and pfirewall.log.old)
  group-policy           Read cached, local and SYSVOL Group Policy files
  help                   Print this message or the help of the given subcommand(s)
  iis                    Parse IIS W3C and HTTPERR logs and optionally evaluate Sigma rules
  jump-lists             Parse Jump Lists
  lnk                    Parse shortcuts
  notepad-tabs           Parse Windows 11 Notepad's saved tabs and windows (TabState and WindowState)
  outlook                Parse Outlook PST, OST, MSG and OFT files
  pca                    Parse Windows 11 Program Compatibility Assistant logs
  powershell-history     Parse PowerShell command history (PSReadLine)
  powershell-transcript  Parse PowerShell transcripts (Start-Transcript and transcription policy)
  prefetch               Parse Prefetch files
  rdp-cache              Parse RDP bitmap caches (Cache????.bin and bcache*.bmc) and save their screen tiles as images
  recycle-bin            Parse Recycle Bin index files ($I files)
  remote-access          Parse AnyDesk, TeamViewer, Splashtop, RustDesk, Atera and ScreenConnect logs
  scheduled-tasks        Parse scheduled task definitions (Windows\System32\Tasks XML, Windows\Tasks .job files and exports)
  shell-history          Parse Unix shell, Python and Node.js command histories (Git Bash and WSL)
  thumbcache             Parse Windows thumbnail caches (thumbcache_*.db) and save their images
  web-access-logs        Parse Apache, Nginx and Tomcat access logs and optionally evaluate Sigma rules
  wmi-repository         Inventory WMI repository classes, instances and permanent event subscriptions

Options:
  -h, --help  Print help
```

## `parse-file clr-usage-logs` { #parse-file-clr-usage-logs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file clr-usage-logs <INPUT> [OPTIONS]

Read the logs the .NET Framework 4 runtime writes for Auto NGen: UsageLogs\<program>.log in the
CLR_v4.0, CLR_v4.0_32 and CLR_v4.0_ARM64 folders of each profile's AppData\Local\Microsoft. One row
per log, with the program it is named after, the user from the profile path and the GAC assemblies
and native images the program loaded. The logs hold no times.

Input:
  -d, --directory <DIR>  Directory to search recursively for CLR usage logs (.log files in Microsoft\CLR_*\UsageLogs folders)
  -f, --file <FILE>      File path to one CLR usage log

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file clr-usage-logs -d evidence/ -o clr-usage-logs.csv
juntei parse-file clr-usage-logs -f Users/analyst/AppData/Local/Microsoft/CLR_v4.0/UsageLogs/powershell.exe.log -t json
```

Один запис на кожен журнал: програма, за якою його названо, користувач зі шляху профілю, архітектура
середовища виконання, а також контексти прив'язки, збірки GAC і нативні образи з його рядків. Журнали
не містять часу; натомість читайте час файлів із `$MFT`. Підсумок перелічує користувачів і програми.
Див. [Журнали використання .NET CLR](../artifacts/clr-usage-logs.md).

## `parse-file cryptnet-url-cache` { #parse-file-cryptnet-url-cache }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file cryptnet-url-cache <INPUT> [OPTIONS]

Read the MetaData and Content files of each CryptnetUrlCache folder: the URL, last sync time and HTTP
response details of everything CryptoAPI and certutil -urlcache downloaded, with the content's hashes.

Input:
  -d, --directory <DIR>  Directory to search recursively for CryptnetUrlCache folders
  -f, --file <FILE>      File path to one MetaData file (its Content file is read from ..\Content)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file cryptnet-url-cache -d evidence/ -o cryptnet-url-cache.csv
juntei parse-file cryptnet-url-cache -f CryptnetUrlCache/MetaData/42144B09D3FB4C625C8B9515846C4CD0 -t jsonl
```

Один запис на кожен запис кешу з URL, часом його останньої синхронізації (UTC), подробицями відповіді
сервера, а також видом і хешами вмісту. Підсумок перелічує завантаження, які не є даними сертифікатів,
як-от файл, отриманий командою `certutil -urlcache`. Див.
[CryptnetUrlCache](../artifacts/cryptnet-url-cache.md).

## `parse-file defender-history` { #parse-file-defender-history }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file defender-history <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for detection history files (Scans\History\Service\DetectionHistory\<nn>\<GUID>)
  -f, --file <FILE>      File path to one detection history file (DetectionHistory\<nn>\<GUID>)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file defender-history -d evidence/ -o defender-history.csv
juntei parse-file defender-history -f DetectionHistory/02/6AFE33A0-19BA-4FFF-892F-B700539D7D63 -t jsonl
```

Один запис на кожен ресурс кожного виявлення, зокрема для загроз, які Defender так і не помістив у карантин.
Див. [Історія виявлень Defender](../artifacts/defender-history.md).

## `parse-file defender-logs` { #parse-file-defender-logs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file defender-logs <INPUT> [OPTIONS]

Read the protection logs (MPLog-*.log) and detection logs (MPDetection-*.log) in
ProgramData\Microsoft\Windows Defender\Support.

Input:
  -d, --directory <DIR>  Directory to search recursively for Defender logs (MPLog-*.log and MPDetection-*.log)
  -f, --file <FILE>      File path to one Defender log (MPLog-*.log or MPDetection-*.log)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file defender-logs -d evidence/ -o defender-logs.csv
juntei parse-file defender-logs -f MPLog-20220310-113238.log -t jsonl
```

Один вихідний запис на кожен запис у журналах захисту та виявлень Defender: проскановані програми,
виявлення та що з ними було зроблено, командні рядки, хмарні перевірки з хешами, заблоковані файли,
моніторинг поведінки, винятки, а також запуски й версії служби.
Див. [Журнали захисту Defender](../artifacts/defender-logs.md).

## `parse-file defender-quarantine` { #parse-file-defender-quarantine }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file defender-quarantine <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Defender quarantine folders (a volume, a Quarantine folder, a collection of hosts)
  -f, --file <FILE>      File path to one quarantine entry (Quarantine\Entries\{GUID})

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
      --extract <DIR>       Write quarantined files (likely malware, never run) with a .quarantined extension
  -C, --clobber             Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file defender-quarantine -d evidence/ -o quarantine.csv
juntei parse-file defender-quarantine -d evidence/ -o quarantine.csv --extract isolated-output/
```

Видобування зберігає двійкові потоки безпеки, а також створює зручні для читання звіти `.security_descriptor.txt` із
відомостями про власника, дозволи та SDDL. Див. [Карантин Defender](../artifacts/defender-quarantine.md).

## `parse-file firewall` { #parse-file-firewall }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file firewall <INPUT> [OPTIONS]

Read Windows Firewall's text logs: pfirewall.log and pfirewall.log.old in
Windows\System32\LogFiles\Firewall, or a log at another path. One row per allowed connection,
dropped packet or lost-events line, each read by the log's #Fields header. Times stay as written, in
the computer's local time.

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows Firewall logs (pfirewall.log, pfirewall.log.old and .log or .old files with the firewall's header)
  -f, --file <FILE>      File path to one Windows Firewall log

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file firewall -d evidence/ -o firewall.csv
juntei parse-file firewall -f Windows/System32/LogFiles/Firewall/pfirewall.log -t jsonl
```

Один запис на кожен рядок журналу: кожне підключення, яке брандмауер дозволив, кожен відкинутий пакет і
кожен рядок про втрачені події. Рядки читаються за заголовком `#Fields` самого журналу, а час залишається таким, як
його записано, — за місцевим часом комп'ютера. Підсумок перелічує джерела відкинутих пакетів і дозволені вхідні
підключення за локальним портом. Див. [Журнали брандмауера Windows](../artifacts/firewall.md).

## `parse-file group-policy` { #parse-file-group-policy }

[Файли групової політики](../artifacts/group-policy.md#files) — Локальні політики, кешовані шаблони, параметри реєстру, шаблони безпеки, налаштування та зареєстровані сценарії

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file group-policy <INPUT> [OPTIONS]

Read GPT.ini, Registry.pol, GptTmpl.inf, preference XML, policy comments and script registrations.

Input:
  -d, --directory <DIR>  Directory to search recursively for Group Policy evidence
  -f, --file <FILE>      Path to one input file

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. With -t and without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```shell
juntei parse-file group-policy -d evidence/ -o GroupPolicy.csv
juntei parse-file group-policy -f Registry.pol -t jsonl
```

## `parse-file iis` { #parse-file-iis }

Кожен запит IIS W3C аналізується за чинним на той момент заголовком полів. Час подано в UTC. Шлях і запит зберігають кодування, у якому їх записано в журнал. Файл та номер рядка вказують на оригінальний доказ.

Використовуйте файли IIS із розширенням `.log` і заголовком `#Fields:`, що містить `cs-uri-stem`. Juntei пропускає рядки до першого підтримуваного заголовка.

Juntei також читає журнали помилок HTTP.sys у `Windows/System32/LogFiles/HTTPERR`, якщо заголовок `#Fields:` містить `cs-uri` і `s-reason`. Відфільтруйте `LogType` за значенням `HTTPERR` та перевірте `ErrorReason` і `QueueName`. Помилка може виникнути до того, як запит надійде до IIS. Якщо код стану відсутній, результат невідомий. До цих помилок застосовуються правила Sigma для окремих записів, а кореляції IIS їх не враховують.

`LoggedURI` зберігає повне значення `cs-uri`, записане HTTP.sys. Оскільки HTTP.sys могла декодувати або скоротити його, поділ на `URIStem` та `URIQuery` за першим знаком `?` є приблизним.

Якщо запис HTTPERR відповідає базовому правилу власної кореляції, один раз за сканування з’являється попередження з кількістю прихованих сповіщень. Щоб зберегти окремі сповіщення, додайте `generate: true` до блоку `correlation` у Sigma. Записи HTTPERR і надалі не беруть участі в кореляції.

Правила IIS2heal виявляють підозрілі агенти користувача, фрагменти корисного навантаження та можливі шляхи до вебоболонок. Одне з правил кореляції шукає переспрямування або відмову, за якими менш ніж через 30 хвилин надійшла відповідь `200` для того самого клієнта й сайту. Шляхи мають відрізнятися написанням і збігатися після нормалізації. У другому запиті стовпець `cs-username` має містити `-`. Якщо стовпця немає, умова не виконується.

```sh
juntei parse-file iis -d evidence -o iis-results --sigma
juntei parse-file iis -f httperr1.log -o http-errors --sigma
juntei parse-file iis -f u_ex261210.log -o json-results -t jsonl --sigma-rules local-rules
juntei auto-parse -d evidence -o parsed --sigma
```

Необов’язкове сканування Sigma охоплює індикатори запитів NemesIIS та IIS2Bleed. Сповіщення може відповідати розвідці або невдалій спробі. Перевірте статус HTTP та дані кінцевої точки для підтвердження виконання коду. `--sigma-rules` також завантажує кореляційні правила Sigma. Вбудоване кореляційне правило IIS2Bleed спрацьовує, коли після запиту короткого імені 8.3 той самий клієнт отримує відповідь із діапазоном байтів. Juntei зіставляє запити за сервером і сайтом. Якщо IIS не записує ці поля, зберігайте всі файли журналу після ротації в окремому каталозі для кожного сайту.

[Спільні правила IIS](https://github.com/Yamato-Security/iis-sigma-rules) шукають у декодованому URI ознаки SQL-ін’єкцій, міжсайтового скриптингу, ін’єкцій команд ОС, обходу каталогів і підробки запитів на боці сервера. Шість правил аналізу корисного навантаження пропускають звичайні відповіді `404`. Якщо вміст збігається із шаблоном, правила спрацьовують і для `404.5`, `404.11`, `404.18` та `404.19`, бо фільтр запитів IIS міг заблокувати спробу. Під час експорту зберігайте поле `sc-substatus`. Стандартні журнали W3C не містять тіла POST-запитів.

У журналах IIS правила також виявляють характерну для ProxyShell маршрутизацію в Exchange, незвичні POST-запити до статичних ресурсів Exchange, ознаки ToolShell у SharePoint, пошук коротких імен файлів 8.3 за маскою та POST-запити до кінцевої точки Bash у F5 iControl. Зберігайте поля `cs-uri-query` і `cs(Referer)`, якщо вони є.

Інші правила позначають запити до конфіденційних шляхів, примусовий перегляд, скрипти в папках завантажень та агенти користувача сканерів. Відповідь `304` не містить даних файлу. Успішний запит `PUT` до шляху скрипту має вищий пріоритет, ніж операції `MOVE` або `COPY` через WebDAV. Перевірте операції з файлами, щоб визначити кінцевий шлях. Правило виявлення підбору пароля спрацьовує за щонайменше 20 невдалих спроб входу до IIS з одного клієнта на одному сайті протягом п’яти хвилин.

Правило CVE-2026-105519 перевіряє `cs-uri-stem` і `cs-uri-query` разом, щоб виявити ознаки обходу каталогів на межі шляху й рядка запиту. Воно виявляє спроби, навіть коли сервер повертає помилку. Сама лише відповідь `200` не доводить, що перевірку прав доступу вдалося обійти.

Juntei пропускає трафік IIS, який можна ідентифікувати як FTP, SMTP або NNTP. Завантажений сервер може записати мільйони запитів, тому [`super-timeline`](super-timeline.md) за замовчуванням додає лише сповіщення Sigma; щоб додати всі запити, вкажіть `--include-iis-requests`.

Для Apache, Nginx і Tomcat використовуйте [`parse-file web-access-logs`](#parse-file-web-access-logs): ця команда записує ті самі стовпці запитів і застосовує правила, які не призначені лише для IIS.

[IIS W3C](https://learn.microsoft.com/en-us/iis/configuration/system.applicationhost/sites/site/logfile/) · [Sigma / NemesIIS](https://github.com/Yamato-Security/juntei/blob/dev/THIRD_PARTY_NOTICES/iis/README.md)

## `parse-file jump-lists` { #parse-file-jump-lists }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file jump-lists <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for jump lists (*.automaticDestinations-ms, *.customDestinations-ms)
  -f, --file <FILE>      File path to one jump list
      --code-page <CP>   Code page of text in links that isn't Unicode: the system's ANSI code page (932 for Japanese) [default: 1252]

Output:
  -o, --output <PATH>       Save every entry: a directory of CSV tables, or a file (json, jsonl)
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, json and jsonl are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file jump-lists -d evidence/ -o jump-lists
juntei parse-file jump-lists -f sample.automaticDestinations-ms -t jsonl | jq .
```

Див. [Jump Lists](../artifacts/jump-lists.md).

## `parse-file lnk` { #parse-file-lnk }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file lnk <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for shortcuts (*.lnk)
  -f, --file <FILE>      File path to one shortcut
      --code-page <CP>   Code page of text that isn't Unicode: the system's ANSI code page (932 for Japanese) [default: 1252]

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file lnk -d evidence/ -o lnk.csv
juntei parse-file lnk -f suspicious.lnk -t jsonl | jq .
```

Див. [Ярлики LNK](../artifacts/lnk.md).

## `parse-file notepad-tabs` { #parse-file-notepad-tabs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file notepad-tabs <INPUT> [OPTIONS]

Read the files Windows 11 Notepad keeps its session in (LocalState\TabState and WindowState in its
package folder): each tab's file path, encoding, settings and text, with unsaved edits replayed, and
each window's tab order and position.

Input:
  -d, --directory <DIR>  Directory to search recursively for Notepad's TabState and WindowState folders
  -f, --file <FILE>      File path to one tab or WindowState file (the files of the same tab or window beside it are read too)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file notepad-tabs -d evidence/ -o notepad-tabs.csv
juntei parse-file notepad-tabs -f LocalState/TabState/a5fe7595-b7c3-4a7a-9c86-a14c41a5812d.bin -t jsonl
```

По одному запису на кожну вкладку й на кожну копію WindowState. Для вкладки показано шлях, кодування й закінчення рядків збереженого файлу, її налаштування і текст із відтвореними незбереженими правками, які Блокнот тримає після тексту. Для вікна показано його вкладки по порядку, активну вкладку, а також положення й розмір. Підсумок перелічує кожну вкладку з незбереженим текстом. Див. [Вкладки Блокнота](../artifacts/notepad-tabs.md).

## `parse-file outlook` { #parse-file-outlook }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file outlook <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Outlook files (*.pst, *.ost, *.msg, *.oft)
  -f, --file <FILE>      File path to one PST, OST, MSG or OFT file (told apart by its contents, whatever its name)
      --code-page <CP>   Code page of text that isn't Unicode, for items that don't give theirs: the system's ANSI code page (932 for Japanese) [default: 1252]

Output:
  -o, --output <PATH>              Save every row: a directory of CSV tables, or a file (json, jsonl)
  -t, --output-type <TYPE>         Output type: csv (default), json, jsonl. Without -o, json and jsonl rows are written to stdout
      --properties                 Also write every property of the stores, folders, items, recipients and attachments (the Properties table)
      --extract-attachments <DIR>  Write each attachment's data once to DIR, named by its SHA-256 (attachments can be malware: never run them)
  -C, --clobber                    Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file outlook -d Users -o outlook-csv
juntei parse-file outlook -f mailbox.ost -t jsonl | jq 'select(.Table == "Items")'
juntei parse-file outlook -f invoice.msg -o msg-csv --properties --extract-attachments isolated-output/
```

Таблиці містять прочитані файли, їхні папки, кожен елемент (разом із прихованими елементами папок і
елементами, вбудованими у вкладення), одержувачів, вкладення, контакти, елементи календаря та завдання,
а з `--properties` — усі властивості в збереженому вигляді. Див. [Outlook](../artifacts/outlook.md).

## `parse-file pca` { #parse-file-pca }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file pca <INPUT> [OPTIONS]

Read PcaAppLaunchDic.txt (each program's last launch) and PcaGeneralDb0.txt and PcaGeneralDb1.txt
(abnormal exits and other compatibility events) in C:\Windows\appcompat\pca.

Input:
  -d, --directory <DIR>  Directory to search recursively for PcaAppLaunchDic.txt and PcaGeneralDb<n>.txt
  -f, --file <FILE>      File path to one PCA log (PcaAppLaunchDic.txt or PcaGeneralDb<n>.txt)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file pca -d evidence/ -o pca.csv
juntei parse-file pca -f PcaAppLaunchDic.txt -t jsonl
```

Один запис на кожен рядок словника запусків (останній запуск кожної програми) і загальних баз даних
(аномальні завершення, заблоковані драйвери, невдалі встановлення та виклики засобів вирішення
проблем) з часом в UTC у записаному вигляді. Див.
[Журнали помічника із сумісності програм](../artifacts/pca.md).

## `parse-file powershell-history` { #parse-file-powershell-history }

```text
Usage: juntei parse-file powershell-history <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find PSReadLine history files (PSReadLine\*_history.txt)
  -f, --file <FILE>      Parse one history file, including a renamed copy

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  csv (default), json, jsonl
  -C, --clobber             Overwrite files when saving

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file powershell-history -d evidence/ -o powershell-history.csv
juntei parse-file powershell-history -f copied-history.txt -t jsonl
```

Без `-o` задайте `-t`, щоб писати записи у stdout; без обох параметрів команда показує підсумок. `json` записує окремі форматовані об’єкти, `jsonl` — один об’єкт на рядок. Окрема команда не має параметра `-Z`. Про кодування й тлумачення див. [Історія PowerShell](../artifacts/powershell-history.md).

## `parse-file powershell-transcript` { #parse-file-powershell-transcript }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file powershell-transcript <INPUT> [OPTIONS]

Read the transcripts that Start-Transcript and transcription policy write
(PowerShell_transcript.<computer>.<id>.<time>.txt): each session's header, commands, output and end.

Input:
  -d, --directory <DIR>  Directory to search recursively for PowerShell_transcript.*.txt
  -f, --file <FILE>      File path to one PowerShell transcript (any name)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file powershell-transcript -d evidence/ -o transcripts.csv
juntei parse-file powershell-transcript -f transcript-copy.txt -t jsonl
```

Один запис на кожен початок сеансу, команду (з її виводом) і завершення сеансу, з часом, який PowerShell записав за місцевим часом комп'ютера. Команда має час лише із заголовками виклику. Див. [Транскрипти PowerShell](../artifacts/powershell-transcripts.md).

## `parse-file prefetch` { #parse-file-prefetch }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file prefetch <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for prefetch files (*.pf)
  -f, --file <FILE>      File path to one prefetch file

Records:
  -T, --timeline  One record per execution (the last 8 run times of every file), sorted by time

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. With -t and without -o, records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file prefetch -d evidence/ -o prefetch.csv
juntei parse-file prefetch -d evidence/ -T -o prefetch-timeline.csv
```

Див. [Prefetch](../artifacts/prefetch.md).

## `parse-file rdp-cache` { #parse-file-rdp-cache }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file rdp-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for RDP bitmap caches (Cache????.bin, bcache*.bmc)
  -f, --file <FILE>      File path to one RDP bitmap cache file

Output:
  -o, --output <FILE>       Save every tile's record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -x, --extract <DIR>       Save each cache file's tiles as BMP images (for RdpCacheStitcher) and a PNG collage, a folder per cache file
      --collage-only        With --extract, save only the collages
      --collage-width <N>   Tiles per row of the collages [default: 64]
  -C, --clobber             Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file rdp-cache -d evidence/ -o rdp-cache.csv --extract rdp-cache/
juntei parse-file rdp-cache -f Cache0000.bin --extract rdp-cache/ --collage-only
```

Див. [Кеш растрових зображень RDP](../artifacts/rdp-cache.md).

## `parse-file recycle-bin` { #parse-file-recycle-bin }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file recycle-bin <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Recycle Bin index files ($I files)
  -f, --file <FILE>      File path to one $I file

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file recycle-bin -d evidence/ -o recycle-bin.csv
juntei parse-file recycle-bin -f '$IABC123.docx' -t jsonl | jq .
```

Див. [Кошик](../artifacts/recycle-bin.md).

## `parse-file remote-access` { #parse-file-remote-access }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file remote-access <INPUT> [OPTIONS]

Read connection_trace.txt, file_transfer_trace.txt and *.trace (AnyDesk), Connections_incoming.txt,
Connections.txt and TeamViewer*_Logfile.log (TeamViewer), SPLog.txt and FTCLog.txt (Splashtop),
the logs in a RustDesk folder, Atera's package logs (Packages\AgentPackage*\log.txt) and a
ScreenConnect client's user.config.

Input:
  -d, --directory <DIR>  Directory to search recursively for AnyDesk, TeamViewer, Splashtop, RustDesk, Atera and ScreenConnect logs
  -f, --file <FILE>      File path to one log (connection_trace.txt, ad_svc.trace, Connections_incoming.txt, TeamViewer15_Logfile.log, SPLog.txt…)
  -a, --all-lines        Include every log line, not only connections, sessions, addresses and file transfers

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file remote-access -d evidence/ -o remote-access-logs.csv
juntei parse-file remote-access -f "C:/ProgramData/AnyDesk/connection_trace.txt" -t jsonl
```

Один запис на кожне підключення, запит на сеанс, віддалений ID або адресу, автентифікацію, передавання
файлу, команду та завершення сеансу; кожен запис містить рядок і час у записаному вигляді, а також підставу для
його часу в UTC. Див. [Журнали інструментів віддаленого доступу](../artifacts/remote-access-logs.md).

## `parse-file shell-history` { #parse-file-shell-history }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file shell-history <INPUT> [OPTIONS]

Read .bash_history, .sh_history (bash or ksh93), .zsh_history, .zhistory, fish_history (in
.local\share\fish), .python_history and .node_repl_history in user profiles and WSL home folders:
one row per command, with the time the shell wrote for it (bash time stamps, zsh EXTENDED_HISTORY,
fish).

Input:
  -d, --directory <DIR>  Directory to search recursively for history files in user profiles and WSL home folders
  -f, --file <FILE>      File path to one history file (another name is recognized by its content)

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file shell-history -d evidence/ -o shell-history.csv
juntei parse-file shell-history -f copied/.zsh_history -t jsonl
```

Один запис виводу на кожен запис історії, у порядку файлу, з користувачем, дистрибутивом WSL і часом, який
оболонка записала для нього (часові позначки bash, `EXTENDED_HISTORY` у zsh і fish), в UTC. Більшість записів
історії часу не мають. Див. [Історія оболонок Unix і REPL](../artifacts/shell-history.md).

## `parse-file scheduled-tasks` { #parse-file-scheduled-tasks }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file scheduled-tasks <INPUT> [OPTIONS]

Read the Task Scheduler's task definitions (the XML files in Windows\System32\Tasks), Task Scheduler 1.0's
.job files (Windows\Tasks) and exported task XML: one record per action, with the task's registration details,
principal, settings and triggers, and a .job file's last run time, exit code and status.

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows\System32\Tasks folders and Windows\Tasks\*.job files (or a copied Tasks folder)
  -f, --file <FILE>      File path to one task file, .job file or exported task XML

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -C, --clobber             Overwrite files when saving

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file scheduled-tasks -d evidence/ -o scheduled-tasks.csv
juntei parse-file scheduled-tasks -f exported-task.xml -t jsonl
juntei parse-file scheduled-tasks -f At1.job -t json
```

Один запис на кожну дію кожного завдання (один для завдання без дій) з командою або обробником COM, обліковим
записом, від імені якого виконується завдання, тригерами, описаними словами, усіма параметрами та відомостями про
реєстрацію. Файли `.job` Планувальника завдань 1.0 (`Windows\Tasks\*.job`) заповнюють ті самі стовпці й додають
час останнього запуску (місцевий час), код виходу та стан; облікового запису вони не записують. Час залишається
таким, як його записано, із зазначенням основи часу. Підсумок показує команди, які запускають завдання поза
`\Microsoft\`. Див. [Файли запланованих завдань](../artifacts/scheduled-tasks.md).

## `parse-file thumbcache` { #parse-file-thumbcache }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file thumbcache <INPUT> [OPTIONS]

Read Explorer's thumbnail caches (thumbcache_16.db to thumbcache_2560.db, thumbcache_sr.db, thumbcache_wide.db,
thumbcache_exif.db, thumbcache_wide_alternate.db, thumbcache_custom_stream.db) and thumbcache_idx.db from
Windows Vista to Windows 11: one row per cached entry with its cache ID, image type, size, SHA-256 and checksum
results. Windows Search keeps the same cache ID for each indexed file (System.ThumbnailCacheId).

Input:
  -d, --directory <DIR>  Directory to search recursively for thumbnail caches (thumbcache_*.db)
  -f, --file <FILE>      File path to one thumbnail cache file or thumbcache_idx.db (a cache file is read with the thumbcache_idx.db beside it)

Output:
  -o, --output <FILE>       Save every entry's record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, the records are written to stdout
  -x, --extract <DIR>       Save each cached image as Windows stored it (BMP, JPEG or PNG), a folder per cache file
  -C, --clobber             Overwrite files when saving or extracting

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file thumbcache -d evidence/ -o thumbcache.csv --extract thumbnails/
juntei parse-file thumbcache -f Explorer/thumbcache_256.db -t jsonl
```

Один запис на кожен закешований ескіз з ідентифікатором кешу, рядком ідентифікатора, типом і розміром зображення,
SHA-256 і тим, чи збігаються контрольні суми Windows, а з `thumbcache_idx.db` — кеші, що містять той самий
ідентифікатор кешу. `--extract` зберігає кожне зображення так, як його зберегла Windows, в окрему папку для
кожного файлу кешу. Ідентифікатор кешу — це `System.ThumbnailCacheId` з Windows Search, який пов'язує ескіз зі
шляхом до його файлу. Див. [Кеш ескізів](../artifacts/thumbcache.md).

## `parse-file web-access-logs` { #parse-file-web-access-logs }

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file web-access-logs <INPUT> -o <DIR> [OPTIONS]

Read the access logs of Apache httpd (including XAMPP), Nginx and Apache Tomcat in the Common and
Combined Log Formats, with or without a virtual host and extra fields, plain or gzip-compressed: one
request per line with its time in UTC and the logged UTC offset, in the request model of parse-file iis.

Input:
  -d, --directory <DIR>  Directory to search recursively for access logs (recognized by their content)
  -f, --file <FILE>      File path to one access log (plain text or gzip)
      --computer <NAME>  Computer name for the Comp column

Output:
  -o, --output <DIR>        Directory to save WebAccessLogs-Requests and WebAccessLogs-SigmaAlerts in
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl
  -C, --clobber             Replace existing result tables

Sigma:
      --sigma               Scan the requests with the bundled webserver Sigma rules that are not IIS-only
      --sigma-rules <PATH>  Also load webserver rules from a YAML file or directory (enables the scan)
      --rule-notices        Print source credits and license texts for the bundled rules

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file web-access-logs -d evidence/ -o web-logs --sigma
juntei parse-file web-access-logs -f access.log.2.gz -o web-logs -t jsonl
```

Один запис на кожен запит у форматах Common і Combined Log Format, з віртуальним хостом і додатковими
полями чи без них, у звичайному вигляді або стиснений gzip, у стовпцях запитів `parse-file iis`: час в
UTC із записаним зміщенням, клієнт, запит, розділений на метод, шлях і рядок запиту, код стану, розмір,
користувач, агент користувача та referer. Екрановані послідовності декодуються, а `Raw` зберігає рядок
у записаному вигляді. Рядки, що не є рядками журналу доступу, зберігають свій запис із причиною в
`Problems`. Вхідний каталог розпізнає журнали за вмістом. `--sigma` перевіряє запити за вбудованими
правилами для вебсерверів, які не призначені лише для IIS (їх 21). Див.
[Журнали доступу вебсерверів](../artifacts/web-access-logs.md).

## `parse-file wmi-repository` { #parse-file-wmi-repository }

[Репозиторій WMI](../artifacts/wmi-repository.md) · Простори імен, класи, екземпляри та зв’язки між фільтрами й споживачами подій

```text
Version: 1.5.1 (Christmas Release)
Yamato Security (https://github.com/Yamato-Security/juntei - @SecurityYamato)

Usage:
  juntei parse-file wmi-repository <INPUT> [OPTIONS]

Read offline WMI repository files together. Keep OBJECTS.DATA, INDEX.BTR and MAPPING1.MAP to
MAPPING3.MAP in the same directory. Each binding links to its filter and consumer by record ID
when both can be identified. A subscription record does not establish execution.

Input:
  -d, --directory <DIR>  Directory to search recursively for WMI repositories
  -f, --file <FILE>      One OBJECTS.DATA file beside its index and mapping files
      --computer <NAME>  Attribute these repositories to a known computer

Output:
  -o, --output <FILE>       Save every record to a file
  -t, --output-type <TYPE>  Output type: csv (default), json, jsonl. Without -o, write the records to stdout
  -C, --clobber             Overwrite the output file

General Options:
  -h, --help  Show the help menu

Display Settings:
  -K, --no-color  Disable color output
  -q, --quiet     Quiet mode: do not display the launch banner
```

```bash
juntei parse-file wmi-repository -d evidence/ -o wmi.csv
juntei parse-file wmi-repository -f Repository/OBJECTS.DATA --computer LAB01 -o wmi.jsonl -t jsonl
```
