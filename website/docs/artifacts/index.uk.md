# Посібник з артефактів { #artifact-guide }

[**268 окремі артефакти у 61 групах**](../overview/supported-evidence.md#individual-artifacts)

Windows зберігає сліди, що перетинаються, у файловій системі, реєстрі, базах даних сумісності,
історії інтерфейсу користувача, обліку ресурсів і засобах захисту. Juntei розбирає ці джерела,
але слідчий однаково має самостійно інтерпретувати, що означає кожне джерело.

## Вибір артефакту за запитанням { #choose-an-artifact-by-question }

| Запитання розслідування | Почніть тут | Підтвердьте за допомогою |
|---|---|---|
| Яка політика могла розгорнути сценарій запуску на цьому комп’ютері? | [Стан групової політики в реєстрі](group-policy.md#registry) | [Файли групової політики](group-policy.md#files), [Prefetch](prefetch.md) |
| Які командні рядки PowerShell було збережено? | [Історія PowerShell](powershell-history.md) | Журнали подій PowerShell, телеметрія процесів, Prefetch |
| Що виконував сеанс PowerShell і що він показував? | [Транскрипти PowerShell](powershell-transcripts.md) | [Історія PowerShell](powershell-history.md), журнали подій PowerShell, телеметрія процесів |
| Що вводили в Git Bash, у дистрибутиві WSL або в інтерактивних консолях Python і Node.js? | [Історія оболонок Unix і REPL](shell-history.md) | [Історія PowerShell](powershell-history.md), події створення процесів, [Prefetch](prefetch.md), `$MFT` і журнал USN |
| Чи запускався цей виконуваний файл? | [Prefetch](prefetch.md) | [ShimCache](shimcache.md), [SRUM](srum.md), журнали подій |
| Коли користувач востаннє запускав програму у Windows 11 і чи вона аварійно завершилася? | [Журнали помічника із сумісності програм](pca.md) | [Amcache](amcache.md), [Prefetch](prefetch.md), [BAM](bam.md) |
| Чи був цей файл колись присутній? | [Amcache](amcache.md), [$MFT](mft.md) | [Журнал USN](usn-journal.md), [$I30](i30.md), [Індекс Windows Search](windows-search.md), ShimCache |
| Які файли, листи та сторінки були на цьому комп'ютері і що було сказано в документі? | [Індекс Windows Search](windows-search.md) | [$MFT](mft.md), [Журнал USN](usn-journal.md), [Outlook](outlook.md), [Веб-браузери](browser.md) |
| Коли файл було створено, перейменовано або видалено? | [Журнал USN](usn-journal.md) | [$MFT](mft.md), [$I30](i30.md), карантин Defender |
| Що користувач видалив до кошика і коли? | [Кошик](recycle-bin.md) | [Журнал USN](usn-journal.md), [$MFT](mft.md), [LNK](lnk.md), [Jump Lists](jump-lists.md) |
| Яке ім'я або часова позначка існували до зміни метаданих? | [$LogFile](logfile.md) | [$MFT](mft.md), [журнал USN](usn-journal.md), [$I30](i30.md) |
| Кому належить файл і хто може його змінювати? | [$Secure:$SDS](secure-sds.md) разом із [$MFT](mft.md) | [SAM](sam.md), журнали подій Security |
| На якому томі була ціль ярлика або файлу Prefetch? | [$Boot](boot.md) | [LNK](lnk.md), [Prefetch](prefetch.md), [пристрої USB](usb.md) |
| Що відкривав користувач? | [Jump Lists](jump-lists.md), [LNK](lnk.md), [RecentDocs](recentdocs.md) | [Часова шкала Windows](activities-cache.md), SRUM, Prefetch |
| Які програми й файли відкривав користувач і як довго використовувалися програми? | [Часова шкала Windows](activities-cache.md) | [Prefetch](prefetch.md), [UserAssist](userassist.md), [Jump Lists](jump-lists.md), [LNK](lnk.md) |
| Чи передавала програма великий обсяг даних? | [SRUM](srum.md) | Телеметрія брандмауера, проксі, DNS, пакетів або EDR |
| Які вебсайти відвідував користувач і що він завантажував? | [Веб-браузери](browser.md), [Internet Explorer і застарілий Edge](webcache.md) | Журнали проксі та DNS, `$MFT` і журнал USN, Defender, SRUM |
| Які підключення брандмауер дозволив або заблокував, з яких адрес і на які порти? | [Журнали брандмауера Windows](firewall.md) | Події Security 5156 і 5157, [SRUM](srum.md), [Мережі](networks.md), журнали проксі, DNS і віддалених комп'ютерів |
| Що `certutil` або Windows завантажили за URL і чи файл досі є в кеші? | [CryptnetUrlCache](cryptnet-url-cache.md) | [Prefetch](prefetch.md), події створення процесів, журнали проксі та DNS, `$MFT` і журнал USN |
| З ким користувач обмінювався електронними листами і що було у вкладеннях? | [Outlook](outlook.md) | Журнали поштового сервера та поштового шлюзу, `$MFT` і журнал USN, Defender, LNK і Jump Lists |
| Які вебзапити досягли IIS, а які відхилив HTTP.sys? | [Журнали IIS W3C та HTTPERR](../commands/execution.md#parse-file-iis) | Журнали вебзастосунків і події створення процесів |
| Які запити надійшли до сервера Apache, Nginx або Tomcat і чи був якийсь із них схожий на атаку? | [Журнали доступу вебсерверів](web-access-logs.md) | Журнали вебзастосунків, файли в кореневому каталозі вебсайту (`$MFT` і журнал USN), події створення процесів |
| Які клієнти й облікові записи використовували цей сервер і в які дні? | [Журналювання доступу користувачів (UAL)](ual.md) | Журнали подій Security, журнали SMB і RDP, журнали брандмауера |
| Хто підключався через AnyDesk, TeamViewer, Splashtop, RustDesk, Atera або ScreenConnect, звідки, що передавав і що запускав? | [Журнали інструментів віддаленого доступу](remote-access-logs.md) | Події створення служб і входу в систему, [Prefetch](prefetch.md), [Amcache](amcache.md), журнали брандмауера та проксі |
| Що бачив користувач на комп'ютерах, до яких підключався через віддалений робочий стіл? | [Кеш растрових зображень RDP](rdp-cache.md) | [Віддалений доступ (з боку користувача)](remote-access.md), [Jump Lists](jump-lists.md), події входу на віддалених комп'ютерах і [UAL](ual.md) |
| Чи розгорнув GPO завдання, скрипти або адміністраторів на багатьох комп'ютерах і на яких саме? | [Групові політики в Active Directory](group-policy-ad.md) | Журнали подій групової політики на комп'ютерах, [Кеш планувальника завдань](taskcache.md), [Служби](services.md), [SAM](sam.md) |
| Чи було налаштовано закріплення? | [Служби](services.md), [TaskCache](taskcache.md), [Реєстр](registry.md) | Журнали подій, Prefetch, `$MFT` |
| Які заплановані завдання зареєстровано, що вони запускають, від імені якого облікового запису та коли запускаються? Коли востаннє запускалося завдання з файлу `.job`? | [Файли запланованих завдань](scheduled-tasks.md) | [TaskCache](taskcache.md), журнали подій Task Scheduler і Security, [Prefetch](prefetch.md) |
| Що виявив Defender і що він із цим зробив? | [Історія виявлень Defender](defender-history.md) | [Карантин Defender](defender-quarantine.md), журнали подій |
| Які програми сканував Defender і про які командні рядки та файли він повідомив? | [Журнали захисту Defender](defender-logs.md) | [Історія виявлень Defender](defender-history.md), [Prefetch](prefetch.md), журнали подій |
| Що видалив Defender? | [Карантин Defender](defender-quarantine.md) | Журнали подій, `$MFT`, журнал USN |
| Чи додавалися або змінювалися локальні облікові записи? | [SAM](sam.md) | Журнали подій Security та історія транзакцій реєстру |

## Читайте застереження перед полями { #read-warnings-before-fields }

Кожна сторінка артефакту має однакову послідовність:

1. **Що це таке** і на які запитання він може відповісти.
2. **Де його знайти** і як збирання на нього впливає.
3. **Що він доводить — і чого не доводить.**
4. **Як його розібрати** за допомогою Juntei.
5. **Як читати кожне поле виводу.**
6. **Як зіставляти його** з незалежними доказами.
7. **Додаткові відомості** для низькорівневого дослідження.

!!! danger "Не вважайте незвичні записи доказом шкідливості"
    Juntei розбирає докази для подальшої інтерпретації аналітиком. Перевірки Persistence Hunter залишаються доступними, але налаштований запис автозапуску також може бути частиною законного адміністрування. Перш ніж вважати спостереження шкідливими, зіставте їх із контекстом і незалежними доказами.
