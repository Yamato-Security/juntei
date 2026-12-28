# Подяки { #acknowledgements }

Juntei існує завдяки тому, що спільноти DFIR та відкритого коду публікували парсери, дослідження
форматів, еталонний вивід, специфікації та тестові докази. Перелічені нижче проєкти вплинули на
реалізацію, перевірку, найменування полів або очікуваний аналітиками вивід. Присутність у переліку
не означає, що їхній код вбудовано в Juntei; ліцензію кожного проєкту дивіться в самому проєкті.

## Основи парсерів, що їх підтримує Yamato Security { #parser-foundations-maintained-by-yamato-security }

| Область Juntei | Парсер, що підтримується | Першоджерело/основа |
|---|---|---|
| Amcache | [ys-amcache-parser](https://github.com/Yamato-Security/ys-amcache-parser) | [Security Ronin amcache-forensic](https://github.com/SecurityRonin/amcache-forensic) |
| `$MFT` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (крейт `mft`) | [Omer Ben-Amram mft](https://github.com/omerbenamram/mft) |
| Prefetch | [ys-prefetch-parser](https://github.com/Yamato-Security/ys-prefetch-parser) | [ForensicRS frnsc-prefetch](https://github.com/ForensicRS/frnsc-prefetch) |
| Журнал USN | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (крейт `usn`) | [Sootmark usn](https://github.com/Sootmark/usn) |
| NTFS `$LogFile` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (крейт `logfile`) | [Sootmark ntfslog](https://github.com/Sootmark/ntfslog) |
| Індекси каталогів (`$I30`) | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (крейт `mft`, модуль `i30`) | Дослідження index slack, згадані нижче |
| NTFS `$Boot`, `$Secure:$SDS` | [ys-ntfs-parser](https://github.com/Yamato-Security/ys-ntfs-parser) (крейти `boot` і `secure`) | MS-DTYP від Microsoft і дослідження NTFS, згадані нижче |
| SRUM, UAL / ESE | [ys-srum-parser](https://github.com/Yamato-Security/ys-srum-parser) | [Sootmark srum](https://github.com/Sootmark/srum) і [ese](https://github.com/Sootmark/ese) |
| Веб-браузери / SQLite | [ys-browser-parser](https://github.com/Yamato-Security/ys-browser-parser) | [Sootmark browser](https://github.com/Sootmark/browser), [sqlite](https://github.com/Sootmark/sqlite) і [plist](https://github.com/Sootmark/plist) |
| LNK | [ys-lnk-parser](https://github.com/Yamato-Security/ys-lnk-parser) | [Sootmark shell](https://github.com/Sootmark/shell) |
| Jump Lists | [ys-jump-lists-parser](https://github.com/Yamato-Security/ys-jump-lists-parser) | Робота Sootmark shell щодо складених файлів і Jump Lists |
| ShimCache | [ys-shimcache-parser](https://github.com/Yamato-Security/ys-shimcache-parser) | [Security Ronin shimcache-forensic](https://github.com/SecurityRonin/shimcache-forensic) |
| Defender | [ys-defender-history-parser](https://github.com/Yamato-Security/ys-defender-history-parser) | [Sootmark defender](https://github.com/Sootmark/defender) |
| Outlook | [ys-outlook-parser](https://github.com/Yamato-Security/ys-outlook-parser) | [Microsoft outlook-pst-rs](https://github.com/microsoft/outlook-pst-rs) |
| Образи дисків VHDX (`mount`, `auto-parse --vhdx`) | [ys-vhdx-parser](https://github.com/Yamato-Security/ys-vhdx-parser) (Security Ronin `vhdx-core`) і [ntfs-core](https://github.com/SecurityRonin/ntfs-forensic), що надаються через [fuser](https://github.com/cberner/fuser) | MS-VHDX від Microsoft |
| E01 / Ex01 (`mount`, `auto-parse --e01`) | [ys-e01-parser](https://github.com/Yamato-Security/ys-e01-parser) | [ewf-image](https://github.com/ebrig/ewf-image) (Apache-2.0); [libewf](https://github.com/libyal/libewf) (EWF1/EWF2) |
| Реєстр | [ys-registry-parser](https://github.com/Yamato-Security/ys-registry-parser) | Дослідження формату реєстру та відновлення даних, згадані нижче |

## Еталонні інструменти та незалежна перевірка { #reference-tools-and-independent-validation }

- [Репозиторій WMI](artifacts/wmi-repository.md) — Описи формату й незалежні результати використано для розробки та перевірки автономного декодера. [Joachim Metz, dtformats](https://github.com/libyal/dtformats/blob/main/documentation/WMI%20repository%20file%20format.asciidoc) · [Mandiant FLARE, python-cim](https://github.com/mandiant/flare-wmi/tree/master/python-cim) · [Sootmark WMI](https://github.com/Sootmark/wmi/tree/68c85870619a2a081d96857ab4da584858ddf360/tests/oracle)
- [**PyrsistenceSniper**](https://github.com/hexastrike/PyrsistenceSniper) від Hexastrike
  надав каталог перевірок закріплення, типовий список дозволених елементів, знімок LOLBAS та
  еталонну поведінку для нативної Rust-команди `persistence-hunter`. Його ліцензію MIT і повідомлення
  про авторські права збережено у `THIRD_PARTY_NOTICES/PyrsistenceSniper-LICENSE.txt`. Оригінальний
  [PersistenceSniper](https://github.com/last-byte/PersistenceSniper) надихнув цей Python-проєкт;
  повну історію походження див. у [подяках щодо закріплення](persistence-hunter/acknowledgements.md).

- [**Boreal**](https://github.com/vthib/boreal) Вінсента Тібервіля — сумісний із YARA рушій на Rust, вбудований у команду `yara-scan` (MIT або Apache-2.0; повідомлення міститься в `THIRD_PARTY_NOTICES/crates.txt`).
- [**YARA Forge**](https://github.com/YARAHQ/yara-forge), який Флоріан Рот супроводжує в межах YARAHQ, збирає пакети правил Core, Extended і Full, що їх `yara-scan` завантажує на вимогу. Правила залишаються творами своїх авторів під їхніми ліцензіями; Juntei зберігає завантажене джерело разом із кожним набором результатів.
- [**Sigma**](https://github.com/SigmaHQ/sigma), який створили Флоріан Рот і Томас Патцке і який підтримує спільнота SigmaHQ, — це формат правил для `parse-file iis --sigma` і `auto-parse --sigma`. Вбудовані [правила IIS](https://github.com/Yamato-Security/iis-sigma-rules), спільні з Kumade, містять правила SigmaHQ для вебсерверів і адаптовані напрацювання BLuef0x27, OffSeq, Ларса Остманна та Axon Consulting Services. [Джерела правил IIS](https://github.com/Yamato-Security/juntei/blob/main/THIRD_PARTY_NOTICES/iis/README.md) зазначають авторство кожного з них. Ці правила, зокрема кореляційні, обчислює [форк](https://github.com/Yamato-Security/sigma-rust) бібліотеки [**sigma-rust**](https://github.com/jopohl/sigma-rust) Йоганнеса Поля, який підтримує Yamato Security.
- [**evtx**](https://github.com/omerbenamram/evtx) Омера Бен-Амрама читає журнали подій, з яких `persistence-hunter` бере час змін, а також записи у фрагментах, які відновлює `carve-evtx`.

- **Специфікація regf** та **yarp** Максима Суханова вплинули на структури реєстру, відтворення
  журналів транзакцій і відновлення видалених записів; його **dfir_ntfs** був еталоном для записів INDX
  та вирізання (carving) з index slack.
- **INDXRipper** Гареля Сегева — ще один еталон для вирізання імен файлів з index slack.
- **dfir_ntfs**, **LogFileParser** Йоакима Шихта та **ntfs-linker** від Stroz Friedberg вплинули на
  перевірку та інтерпретацію `$LogFile`; **go-ntfs** від Velocidex надав публічні тестові докази NTFS.
- Проєкти Йоахима Метца / libyal — **libregf**, **libfsntfs**, **libscca**, **libfwsi**, **libesedb** і
  **libpff** — містять докладні дослідження форматів і є незалежними еталонами парсингу.
- **dissect.esedb**, **dissect.ntfs** і **dissect.target** від Fox-IT надали незалежні інтерпретації SRUM,
  UAL, `$Secure:$SDS`, SAM і Defender, використані під час перевірки.
- **SIDR** від Stroz Friedberg і `esedbexport` від libyal були незалежними читаннями індексу Windows Search,
  разом із нотатками **esedb-kb** від libyal про його таблиці та опублікованим Microsoft вихідним кодом
  **Extensible Storage Engine** для формату записів. Модуль **sqlite3** мови Python і плагін `search` з
  **dissect.target** від Fox-IT були незалежними читаннями його форми SQLite.
- `fsstat` з **The Sleuth Kit** був еталоном для завантажувальних секторів NTFS томів, створених за допомогою
  `mkntfs`.
- Деякі інструменти Еріка Ціммермана встановили назви полів і очікування експертів, використані для порівнянь.
- **regipy**, **python-registry**, **Notatin** та **artemis** надали реалізації реєстру,
  тести або приклади інтерпретацій.
- **LnkParse3**, **lnk_parser** і **jumplist_parser** від AbdulRhmanAlfaifi, а також JLECmd надали
  незалежну поведінку LNK/Jump List і публічні тестові випадки.
- **prefetch-forensic** від Security Ronin і проєкт **forensicnomicon** вплинули на
  найцінніші спостереження Juntei щодо Prefetch/Amcache/ShimCache.
- **defender-dump** і dissect.target надають окремі реалізації для розуміння структур карантину
  Defender і безпечного вилучення даних.
- **wddh-parser** від Orange Cyberdefense описав формат історії виявлень Defender, а до його зразків додано
  значення, які повідомив для них WMI. Парсер `windefender_history` у Plaso та артефакт
  `Windows.Applications.DefenderHistory` у Velociraptor слугували незалежними еталонами.
- **mplog_parser** від Intrinsec слугував еталоном для журналів захисту Defender разом з описами їхніх
  записів від **CrowdStrike** і **artefacts.help**; DFIR Artifact Museum надав публічні журнали.
- **Plaso**, **Chainsaw** і **Velociraptor** надали порівняння парсерів, тестові докази або
  еталонну поведінку, орієнтовану на збирання, для кількох артефактів.
- **Hindsight** від Obsidian Forensics і визначення **SQLiteHunter** від Velocidex слугували еталоном
  для історії, завантажень, файлів cookie та історії форм браузерів.
- Парсер `windows_timeline` від **Plaso**, визначення ActivitiesCache у **SQLiteHunter** від Velocidex і
  плагін activitiescache від **dissect.target** слугували еталоном для бази даних часової шкали Windows,
  а Plaso і dissect.database — незалежними прочитаннями; DFIR Artifact Museum надав свої публічні тестові
  бази даних.
- Плагін `cam` від **dissect.target** і його тестова база даних слугували еталоном для баз даних
  Capability Access Manager.
- Парсер EventTranscript від **Plaso** і його тестова база даних слугували еталоном для діагностичних
  даних (`EventTranscript.db`); тестова база даних Plaso входить до тестів Juntei.
- Парсер `windows_push_notification` від **Plaso**, визначення служби сповіщень у **SQLiteHunter** від
  Velocidex і артефакт `Windows.Forensics.NotificationsDatabase` для **Velociraptor** від Зейна
  Гіттінса разом із документацією Microsoft щодо схем спливаючих сповіщень, плиток та індикаторів
  слугували еталоном для бази даних сповіщень Windows; тестова база даних Plaso входить до тестів Juntei.
- **dissect.database** від Fox-IT був незалежним прочитанням облікових записів Active Directory у
  `ntds.dit`, а зчитувач ESE з **impacket** від Fortra — другим прочитанням `link_table`. Тести
  dissect.database надали бази даних контролера домену лабораторії GOAD і AD LDS.
- **impacket** від Fortra (його модуль `dpapi` і `secretsdump`) був незалежним прочитанням майстер-ключів
  DPAPI, CREDHIST, облікових даних, сховищ, ключів Wi-Fi і `DPAPI_SYSTEM`; для форматів використано також
  документацію Microsoft щодо DPAPI та структур Диспетчера облікових даних. Опубліковані дослідження шифрування з
  прив'язкою до застосунку в Chromium слугували еталоном для прапорців його ключів.
- Інструмент `certlog` з **dissect.database** від Fox-IT і публічна база даних ЦС Вільяма Бійо з його тестів,
  [MS-CSRA](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/) від Microsoft, а також
  читачі бази даних ЦС у **Velociraptor** і **artemis** слугували еталоном для баз даних центрів сертифікації
  AD CS; незалежним прочитанням був dissect.database разом із пакетом **cryptography** мови Python.
  Дослідження *Certified Pre-Owned* від SpecterOps описало зловживання шаблонами сертифікатів, ознаки якого
  шукають примітки про ідентичність.
- Дослідження **bohops** про підробку журналів використання .NET CLR допомогло з'ясувати, коли середовище
  виконання записує журнали використання, і слугувало довідкою щодо параметра `NGenAssemblyUsageLog`.
- **CryptnetURLCacheParser** Абдулрахмана Алфайфі та документація Microsoft щодо структур кешу URL-адрес
  у `wincrypt.h` слугували еталоном для CryptnetUrlCache.
- Стаття Ендрю Ратбана на AboutDFIR і його **PCAParser**, дослідження **Sygnia** та парсери PCA у
  **Plaso** слугували еталоном для журналів помічника із сумісності програм; DFIR Artifact Museum надав
  публічні файли.
- Парсер транскриптів PowerShell у **Plaso** та його англійські й німецькі тестові транскрипти разом із вихідним кодом PowerShell, який їх записує, слугували еталоном для транскриптів PowerShell.
- Парсери історії bash, zsh і fish у **Plaso** та їхні тестові файли разом із вихідним кодом bash, zsh, fish, ksh93, CPython, libedit і Node.js, які їх записують і читають, слугували еталоном для історій оболонок.
- Парсер журналів брандмауера Windows у **Plaso** та його тестовий журнал разом з документацією Microsoft щодо полів журналу слугували еталоном для журналів брандмауера Windows; тестовий журнал plaso входить до тестів Juntei.
- **Notepad-State-Library** (MIT) і дописи в блозі ogmini слугували еталоном для файлів вкладок і вікон Блокнота Windows 11 разом зі статтею Абдулрахмана Алфайфі *Exploring Windows Artifacts: Notepad Files*, його **notepad_parser** (MIT або Apache-2.0) та артефактом `Windows.Forensics.NotepadParser` у **Velociraptor**. Публічні тестові файли Notepad-State-Library і notepad_parser входять до тестів Juntei, а notepad_parser слугував незалежним прочитанням.
- Схема Task Scheduler від Microsoft слугувала еталоном для файлів запланованих завдань; DFIR Artifact Museum надав публічні файли завдань із Windows 10 і Windows Server 2022. Формат файлу .JOB з [MS-TSCH](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsch/96446df7-7683-40e0-a713-b01933b93b18) від Microsoft слугував еталоном для файлів `.job` Планувальника завдань 1.0, а парсер `winjob` у **Plaso** — другим еталоном; тестовий файл Plaso `wintask.job` входить до тестів Juntei.
- Документація та вихідний код **Apache httpd**, **Nginx** і **Apache Tomcat** слугували еталоном для журналів доступу вебсерверів, а парсер журналів доступу Apache у **Plaso** — незалежним прочитанням; тестовий файл Plaso `apache_access.log` і журнал Nginx із DFIR Artifact Museum входять до тестів Juntei.
- **rifiuti2** Абеля Чеунга разом з документацією цього формату в **dtformats** від libyal слугував
  еталоном для файлів `$I` кошика.
- **DLEAPP** Алексіса Бріньоні надав лабораторні журнали AnyDesk з очікуваними результатами, а також
  виміряними кодуваннями й налаштуваннями годинника. Парсери TeamViewer і тестові файли **Plaso**, стаття
  Synacktiv *Legitimate RATs* разом з уривками її лабораторних журналів у DFIR Artifact Museum, а також
  плагіни віддаленого доступу **dissect.target** від Fox-IT слугували еталоном для журналів AnyDesk,
  TeamViewer, Splashtop і RustDesk. Аналіз JPCERT/CC і Trend Micro на JSAC 2023 про легітимні
  інструменти, якими зловживають в атаках програм-вимагачів, показав журнал команд Atera на японському
  комп'ютері.
- **BitsParser** від Mandiant (Apache-2.0) і **bits_parser** від ANSSI (MIT) слугували еталонами для записів
  завдань і файлів у чергах BITS. BitsParser також слугував незалежним читанням `qmgr.db`, а **dissect.esedb**
  від Fox-IT читав рядки для другого декодування, написаного для порівняння.
- **bmc-tools** від ANSSI та бюлетень CERT-FR про цей формат, **RdpCacheStitcher** від BSI, артефакт RDPCache
  у **Velociraptor** і плагін кешу RDP у **dissect.target** слугували еталонами для кешів растрових зображень RDP
  разом із постійним кешем растрових зображень і декодером перемежованого (interleaved) RLE у **FreeRDP**.
- Документація формату кешу ескізів Windows Explorer у **libwtcdb** Йоахима Метца, **Thumbcache Viewer** Еріка
  Катчера та **dissect.thumbcache** від Fox-IT слугували еталонами для кешів ескізів, а dissect.thumbcache — ще й
  незалежним прочитанням. Дослідження Йогеша Кхатрі, опубліковане в його артефакті ThumbCache для **Velociraptor**,
  описало ідентифікатори файлів поза власними дисками комп'ютера. DFIR Artifact Museum надав публічні кеші
  Windows 10 і 11, а зразки Greendale від dfirlabs — кеші Windows 7 разом з їхнім індексом Windows Search.

## Специфікації та дослідження { #specifications-and-research }

Дякуємо Microsoft за публікацію Open Specifications для Shell Links, Compound Binary Files,
протоколів NTFS/SAM, структур реєстру/служб/завдань, Remote Desktop Protocol і документації API. Також дякуємо
авторам криміналістичних досліджень AppCompatCache, Amcache, SRUM, Prefetch, реєстру та NTFS, завдяки яким
ці артефакти стали зрозумілими для практиків.

Аналіз групової політики спирається на специфікації Microsoft
[MS-ADTS](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-adts/),
[MS-DRSR](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-drsr/),
[MS-GPOL](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/),
[MS-GPPREF](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gppref/) і
[MS-GPREG](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpreg/).

## Тестові докази { #test-evidence }

Публічні докази з
[DFIR Artifact Museum](https://github.com/AndrewRathbun/DFIRArtifactMuseum) Ендрю Ратбана, NIST CFReDS, Plaso,
rifiuti2, Regipy, Artemis, wddh-parser від Orange Cyberdefense, репозиторіїв тестів парсерів та інших колекцій із належним ліцензуванням роблять можливим
регресійне тестування на реальних даних Windows. Juntei зберігає примітки щодо авторства та ліцензій поруч із
включеними тестовими файлами. База даних контролера домену походить із кейсу
[The Case of the Stolen Szechuan Sauce](https://dfirmadness.com/the-stolen-szechuan-sauce/) Джеймса Сміта;
DFIR Artifact Museum поширює її з його дозволу.

## Учасники { #contributors }

Дякуємо кожному учаснику розробки, рецензенту, автору звітів про проблеми парсерів Juntei і Yamato Security, а також
користувачам, які надали граничні випадки. Поточних учасників перелічено на GitHub на
[сторінці учасників Juntei](https://github.com/Yamato-Security/juntei/graphs/contributors).

## Ліцензія { #license }

Juntei випущено під
[Reciprocal Public License 1.5](https://github.com/Yamato-Security/juntei/blob/main/LICENSE)
(RPL-1.5), авторські права належать Shirofune Security Co., Ltd. До версії 1.0.0 його вихідний код
публікувався під AGPLv3. Ліцензії крейтів та іншого стороннього коду й даних, з якими його
зібрано, наведено в
[`THIRD_PARTY_NOTICES`](https://github.com/Yamato-Security/juntei/tree/main/THIRD_PARTY_NOTICES).
