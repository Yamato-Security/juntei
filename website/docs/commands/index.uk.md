# Список команд { #command-list }

Окремі парсери згруповано за типом джерела. Щоб ознайомитися з ними, виконайте `juntei --help`,
`juntei <SOURCE> --help` або `juntei <SOURCE> <ARTIFACT> --help`:

```bash
juntei parse-ntfs --help
juntei parse-registry amcache --help
juntei parse-file prefetch -d evidence/ -o prefetch.csv
```

Для збирання доказів Windows з кількох комп'ютерів використовуйте
[`juntei auto-parse -d <EVIDENCE> -o <OUTPUT>`](auto-parse.md). Ця команда викликає ті самі згруповані команди
та впорядковує результати й журнали за комп'ютерами та категоріями розслідування.

Щоб побудувати хронологію за всіма проаналізованими артефактами, використовуйте [`juntei super-timeline -d <PARSED> -o SuperTimeline.csv`](super-timeline.md). Команда розгортає позначки часу й підписує, що означає кожна з них. За замовчуванням вивід не сортується; додайте `--sort`, щоб отримати хронологічний порядок і консолідацію дублікатів. `auto-parse -j` і далі зберігає нативні записи.

## [Образи дисків](mount.md) { #disk-images }

| Команда | Вхідні дані | Докладний посібник |
|---|---|---|
| `mount` | Образ диска VHDX / E01 / Ex01 | [Монтування образів дисків](mount.md) |

## [Команди для ESE](user-activity.md) { #ese-commands }

| Команда | Вхідний артефакт | Докладний посібник |
|---|---|---|
| `parse-ese bits` | ESE `qmgr.db` (Windows 10 і новіші) | [Завдання BITS](../artifacts/bits.md) |
| `parse-ese certlog` | ESE `<CA name>.edb` у `Windows\System32\CertLog` | [База даних центру сертифікації AD CS](../artifacts/certlog.md) |
| `parse-ese ntds` | ESE `ntds.dit` (база даних Active Directory контролера домену) | [Облікові записи Active Directory](../artifacts/ntds.md) |
| `parse-ese srum` | ESE `SRUDB.dat` | [SRUM](../artifacts/srum.md) |
| `parse-ese ual` | ESE `Current.mdb`, `{GUID}.mdb`, `SystemIdentity.mdb` | [Журналювання доступу користувачів (UAL)](../artifacts/ual.md) |
| `parse-ese webcache` | ESE `WebCacheV01.dat` | [Internet Explorer і застарілий Edge](../artifacts/webcache.md) |
| `parse-ese windows-search` | ESE `Windows.edb` (від Windows 7 до Windows 11 21H2) | [Індекс Windows Search](../artifacts/windows-search.md) |

Команди `parse-ese` відтворюють у пам’яті журнали транзакцій, що лежать поруч із «брудною» базою
даних. `juntei ese-recover -f <FILE> -o <FILE>` записує відновлену копію «брудної» бази даних для
інших інструментів. Див. [Відтворення журналів ESE](ese-recover.md).

## [Команди для файлів](execution.md) { #file-commands }

| Команда | Вхідний артефакт | Докладний посібник |
|---|---|---|
| `parse-file clr-usage-logs` | `CLR_v4.0*\UsageLogs\<program>.log` | [Журнали використання .NET CLR](../artifacts/clr-usage-logs.md) |
| `parse-file cryptnet-url-cache` | `CryptnetUrlCache\MetaData` і `Content` | [CryptnetUrlCache](../artifacts/cryptnet-url-cache.md) |
| `parse-file defender-history` | `DetectionHistory\<nn>\<GUID>` | [Історія виявлень Defender](../artifacts/defender-history.md) |
| `parse-file defender-logs` | `MPLog-*.log`, `MPDetection-*.log` | [Журнали захисту Defender](../artifacts/defender-logs.md) |
| `parse-file defender-quarantine` | Дерево або запис карантину Defender | [Карантин Defender](../artifacts/defender-quarantine.md) |
| `parse-file firewall` | `pfirewall.log`, `pfirewall.log.old` і журнали за іншими шляхами | [Журнали брандмауера Windows](../artifacts/firewall.md) |
| `parse-file group-policy` | `Registry.pol`, `GPT.ini`, `GptTmpl.inf`, `scripts.ini`, `psscripts.ini`, XML | [Файли групової політики](../artifacts/group-policy.md#files) |
| `parse-file iis` | IIS W3C / HTTPERR | [Журнали IIS W3C та HTTPERR](execution.md#parse-file-iis) |
| `parse-file jump-lists` | `*.automaticDestinations-ms`, `*.customDestinations-ms` | [Jump Lists](../artifacts/jump-lists.md) |
| `parse-file lnk` | `*.lnk` | [Ярлики LNK](../artifacts/lnk.md) |
| `parse-file notepad-tabs` | Файли `TabState` і `WindowState` Блокнота | [Вкладки Блокнота](../artifacts/notepad-tabs.md) |
| `parse-file outlook` | `*.pst`, `*.ost`, `*.msg`, `*.oft` | [Outlook](../artifacts/outlook.md) |
| `parse-file powershell-history` | `PSReadLine\*_history.txt` | [Історія PowerShell](../artifacts/powershell-history.md) |
| `parse-file powershell-transcript` | `PowerShell_transcript.*.txt` | [Транскрипти PowerShell](../artifacts/powershell-transcripts.md) |
| `parse-file pca` | `PcaAppLaunchDic.txt`, `PcaGeneralDb*.txt` | [Журнали помічника із сумісності програм](../artifacts/pca.md) |
| `parse-file prefetch` | `*.pf` | [Prefetch](../artifacts/prefetch.md) |
| `parse-file rdp-cache` | `Cache????.bin`, `bcache*.bmc` | [Кеш растрових зображень RDP](../artifacts/rdp-cache.md) |
| `parse-file recycle-bin` | `$Recycle.Bin\<SID>\$I*` | [Кошик](../artifacts/recycle-bin.md) |
| `parse-file remote-access` | `connection_trace.txt`, `file_transfer_trace.txt`, `*.trace`, `Connections_incoming.txt`, `Connections.txt`, `TeamViewer*_Logfile.log`, `SPLog.txt`, `FTCLog.txt`, журнали RustDesk, `log.txt` Atera, `user.config` ScreenConnect | [Журнали інструментів віддаленого доступу](../artifacts/remote-access-logs.md) |
| `parse-file scheduled-tasks` | `Windows\System32\Tasks\...`, `Windows\Tasks\*.job`, експортований XML завдань | [Файли запланованих завдань](../artifacts/scheduled-tasks.md) |
| `parse-file shell-history` | `.bash_history`, `.sh_history`, `.zsh_history`, `.zhistory`, `fish_history`, `.python_history`, `.node_repl_history` | [Історія оболонок Unix і REPL](../artifacts/shell-history.md) |
| `parse-file thumbcache` | `thumbcache_*.db`, `thumbcache_idx.db` | [Кеш ескізів](../artifacts/thumbcache.md) |
| `parse-file web-access-logs` | `access.log`, `access_log`, `localhost_access_log.*.txt` і їхні ротовані або стиснені gzip копії | [Журнали доступу вебсерверів](../artifacts/web-access-logs.md) |
| `parse-file wmi-repository` | `OBJECTS.DATA`, `INDEX.BTR`, `MAPPING*.MAP` | [Репозиторій WMI](../artifacts/wmi-repository.md) |

## [Команди NTFS](filesystem.md) { #ntfs-commands }

| Команда | Вхідний артефакт | Докладний посібник |
|---|---|---|
| `parse-ntfs boot` | `$Boot` або образ тому NTFS | [Завантажувальний сектор ($Boot)](../artifacts/boot.md) |
| `parse-ntfs i30` | `$I30` (`$INDEX_ALLOCATION`) або образ диска | [Індекси каталогів ($I30)](../artifacts/i30.md) |
| `parse-ntfs logfile` | NTFS `$LogFile` | [Журнал транзакцій NTFS](../artifacts/logfile.md) |
| `parse-ntfs mft` | NTFS `$MFT` | [Головна файлова таблиця](../artifacts/mft.md) |
| `parse-ntfs secure-sds` | `$Secure:$SDS` (`$Secure_$SDS`) | [Дескриптори безпеки ($Secure:$SDS)](../artifacts/secure-sds.md) |
| `parse-ntfs usn-journal` | `$UsnJrnl:$J` | [Журнал USN](../artifacts/usn-journal.md) |

## [Команди для реєстру](security-registry.md) { #registry-commands }

| Команда | Вхідний артефакт | Докладний посібник |
|---|---|---|
| `parse-registry amcache` | `Amcache.hve` | [Amcache](../artifacts/amcache.md) |
| `parse-registry networks` | `SOFTWARE`, `SYSTEM` | [Мережі](../artifacts/networks.md) |
| `parse-registry lsa-secrets` | `SECURITY` | [Секрети LSA](../artifacts/lsa-secrets.md) |
| `parse-registry bcd` | `BCD` (і `BCD-Template`) | [Дані конфігурації завантаження (BCD)](../artifacts/bcd.md) |
| `parse-registry app-compat` | `SOFTWARE`, `NTUSER.DAT` | [Сумісність програм](../artifacts/appcompat.md) |
| `parse-registry auditpol` | `SECURITY` | [Політика аудиту](../artifacts/auditpol.md) |
| `parse-registry office` | `NTUSER.DAT` | [Microsoft Office](../artifacts/office.md) |
| `parse-registry feature-usage` | `NTUSER.DAT` | [FeatureUsage, RecentApps і закріплені на панелі завдань елементи](../artifacts/featureusage.md) |
| `parse-registry group-policy` | `SOFTWARE`, `NTUSER.DAT` | [Стан групової політики в реєстрі](../artifacts/group-policy.md#registry) |
| `parse-registry app-history` | `NTUSER.DAT` | [Історія програм](../artifacts/app-history.md) |
| `parse-registry mru` | `NTUSER.DAT` | [Списки MRU](../artifacts/mru.md) |
| `parse-registry bam` | `SYSTEM` (із `SAM`, `SOFTWARE` для імен користувачів) | [BAM / DAM](../artifacts/bam.md) |
| `parse-registry muicache` | `UsrClass.dat` | [MuiCache](../artifacts/muicache.md) |
| `parse-registry installed-programs` | `SOFTWARE`, `NTUSER.DAT` | [Встановлені програми](../artifacts/installed-programs.md) |
| `parse-registry open-save-mru` | `NTUSER.DAT` | [Діалоги відкриття та збереження файлів](../artifacts/opensavemru.md) |
| `parse-registry persistence` | `SOFTWARE`, `SYSTEM`, `NTUSER.DAT`, `UsrClass.dat` | [Автозапуск через реєстр](../artifacts/persistence.md) |
| `parse-registry read` | Будь-який основний кущ реєстру | [Кущі реєстру](../artifacts/registry.md) |
| `parse-registry recent-docs` | `NTUSER.DAT` | [RecentDocs](../artifacts/recentdocs.md) |
| `parse-registry remote-access` | `NTUSER.DAT` (із `SOFTWARE` для SID користувачів) | [Віддалений доступ (з боку користувача)](../artifacts/remote-access.md) |
| `parse-registry sam` | `SAM` | [Локальні облікові записи SAM](../artifacts/sam.md) |
| `parse-registry security-settings` | `SOFTWARE`, `SYSTEM`, `NTUSER.DAT` | [Параметри безпеки](../artifacts/security-settings.md) |
| `parse-registry services` | `SYSTEM` | [Служби Windows](../artifacts/services.md) |
| `parse-registry shimcache` | `SYSTEM` або експортоване значення AppCompatCache | [ShimCache](../artifacts/shimcache.md) |
| `parse-registry system-info` | `SYSTEM`, `SOFTWARE`, `SAM`, `SECURITY` однієї системи | [Відомості про систему](../artifacts/system-info.md) |
| `parse-registry taskcache` | `SOFTWARE` | [Кеш планувальника завдань](../artifacts/taskcache.md) |
| `parse-registry usb` | `SYSTEM` разом із `SOFTWARE` і `NTUSER.DAT` | [Пристрої USB](../artifacts/usb.md) |
| `parse-registry user-assist` | `NTUSER.DAT` | [UserAssist](../artifacts/userassist.md) |
| `parse-registry shell-bags` | `UsrClass.dat`, `NTUSER.DAT` | [ShellBags](../artifacts/shellbags.md) |

## [Команди для SQLite](sqlite.md) { #sqlite-commands }

| Команда | Вхідний артефакт | Докладний посібник |
|---|---|---|
| `parse-sqlite activities-cache` | `ActivitiesCache.db` (разом із файлом `-wal`) | [Часова шкала Windows](../artifacts/activities-cache.md) |
| `parse-sqlite notifications` | `wpndatabase.db` (разом із файлом `-wal`) | [Сповіщення Windows](../artifacts/notifications.md) |
| `parse-sqlite browser` | `History`, `Cookies`, `Web Data`, `places.sqlite`, `cookies.sqlite`, `formhistory.sqlite` | [Веб-браузери](../artifacts/browser.md) |
| `parse-sqlite capability-access` | `CapabilityAccessManager.db`, `CapabilityConsentStorage.db` (разом із їхніми файлами `-wal`) | [Capability Access Manager](../artifacts/capability-access.md) |
| `parse-sqlite event-transcript` | `EventTranscript.db` (разом із файлом `-wal`) | [Діагностичні дані](../artifacts/event-transcript.md) |
| `parse-sqlite windows-search` | `Windows.db`, `Windows-gather.db` (Windows 11 22H2 і новіші) | [Індекс Windows Search](../artifacts/windows-search.md) |

## Типи джерел і зміни форматів { #source-types-and-format-changes }

Групи описують формати, які Juntei наразі підтримує. `parse-registry amcache` зчитує
`Amcache.hve`; це не означає підтримки баз даних інвентаризації Amcache у форматі SQLite. Крейти парсерів
артефактів залишаються окремими, тож підтримку іншого формату зберігання можна додати незалежно.

Колишні пласкі назви парсерів замінено наведеними вище шляхами «джерело й артефакт». Указуйте
наявні параметри парсера після назви артефакту. `auto-parse` та наявні підкоманди реєстру
зберігають свої назви.

## [Persistence Hunter](persistence-hunter.md) { #persistence-hunter }

`juntei persistence-hunter` виконує пошук у кількох форматах джерел, тому це команда аналізу верхнього
рівня. Вона доповнює повну інвентаризацію конфігурації з `parse-registry persistence`
131 перевіркою, класифікацією за списками дозволу/блокування, метаданими корисного навантаження, відомостями про охоплення та зіставленням часових позначок.

## [Аналіз групової політики](gpo-analysis.md) { #group-policy-analysis }

`juntei gpo-analysis -f <NTDS.DIT> -o <DIR>` офлайн відтворює групову політику з бази даних контролера домену, а також із SYSVOL і зібраних комп'ютерів, якщо вони доступні: GPO та їхні зміни, посилання, дозволи й фільтри WMI, до кого застосовується кожен GPO, параметри в його папці SYSVOL і те, що, за даними кожного комп'ютера, на ньому було застосовано.

## [DPAPI](../artifacts/dpapi.md) { #dpapi }

`juntei parse-dpapi -d <DIR>` читає майстер-ключі DPAPI, CREDHIST, файли Диспетчера облікових даних, сховища, профілі Wi-Fi і ключі з файлів `Local State` браузерів на основі Chromium разом, однією командою, бо кожному захищеному елементу потрібен його майстер-ключ. Без ключового матеріалу команда повідомляє те, що зберігається відкрито, і те, що відкриває зібраний `DPAPI_SYSTEM`; решту відкривають `--password`, `--ntlm-hash`, `--pvk`, `--master-key` і `--dpapi-system`. Секрети записуються лише з `--reveal`.

## [Вирізання журналів подій](carve-evtx.md) { #event-log-carving }

`juntei carve-evtx -f <FILE> -o <RESULTS>` відновлює блоки журналів подій, що залишилися після очищення або видалення журналу, з образу диска, вільного простору, файлу підкачки або образу пам'яті й записує для Hayabusa по одному журналу `.evtx` на канал. В образах дисків NTFS команда пропускає блоки активних журналів і відновлює видалені журнали за даними `$MFT`.

## [Сканування YARA](yara-scan.md) { #yara-scan }

`juntei yara-scan -d <EVIDENCE> -o <RESULTS>` сканує зібрані файли, зокрема відновлені карантинні дані та резидентні дані `$MFT`, за правилами YARA. За замовчуванням завантажується пакет YARA Forge Core; `--ruleset extended` або `--ruleset full` вибирають ширший пакет, а `--rules <FILE_OR_DIRECTORY>` сканує офлайн за локальними правилами. Сканування необов'язкове й виконується окремо від `auto-parse`.

## Використання верхнього рівня { #top-level-usage }

```text
Usage: juntei <COMMAND>

Commands:
  auto-parse          Discover and parse Windows evidence
  carve-evtx          Carve event-log chunks from disk images and memory
  ese-recover         Write a recovered copy of a dirty ESE database (its transaction logs replayed)
  gpo-analysis        Reconstruct Group Policy from ntds.dit, SYSVOL and collected computers
  help                Print this message or the help of the given subcommand(s)
  mount               Mount a VHDX or E01 disk image read-only (FUSE)
  parse-dpapi         Parse and decrypt DPAPI master keys, credentials, vaults, Wi-Fi profiles and browser keys
  parse-ese           Parse ESE databases
  parse-file          Parse file artifacts
  parse-ntfs          Parse NTFS artifacts
  parse-registry      Parse registry hives
  parse-sqlite        Parse SQLite databases
  persistence-hunter  Hunt offline Windows persistence
  super-timeline      Build a forensic timeline (optionally sorted)
  yara-scan           Scan collected files with local or YARA Forge rules

Options:
  -h, --help     Print help
  -V, --version  Print version
```

Сторінки джерел відтворюють довідку щодо використання команд і наводять короткі приклади. Посібники з артефактів пояснюють
докази, поля виводу, обмеження та стратегію розслідування.
