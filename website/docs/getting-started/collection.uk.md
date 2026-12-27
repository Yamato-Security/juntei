# Збирання доказів { #collecting-evidence }

Juntei аналізує файли, уже зібрані з Windows. Використовуйте надійний засіб збору та за можливості зберігайте початкові метадані.

[auto-parse --vhdx](../commands/auto-parse.md#vhdx-disk-images): Linux / macOS / Windows.

[auto-parse --e01](../commands/auto-parse.md#e01-and-ex01-disk-images): Linux / macOS / Windows.

## Поширені розташування { #common-locations }

| Артефакт | Типове розташування |
|---|---|
| Amcache | `C:\Windows\AppCompat\Programs\Amcache.hve` |
| `$MFT` | Файл метаданих тому NTFS `C:\$MFT` |
| `$LogFile` | Файл метаданих тому NTFS `C:\$LogFile` |
| Prefetch | `C:\Windows\Prefetch\*.pf` |
| Журнал USN | Потік метаданих NTFS `C:\$Extend\$UsnJrnl:$J` |
| SRUM | `C:\Windows\System32\sru\SRUDB.dat` |
| Журналювання доступу користувачів (Windows Server) | `C:\Windows\System32\LogFiles\Sum\` |
| Internet Explorer і застарілий Edge (WebCache) | `%LOCALAPPDATA%\Microsoft\Windows\WebCache\` |
| Індекс Windows Search | `C:\ProgramData\Microsoft\Search\Data\Applications\Windows\Windows.edb` (від Windows 7 до 11 21H2; `Windows.db` і `Windows-gather.db` починаючи з 22H2) |
| Часова шкала Windows | `%LOCALAPPDATA%\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db` разом із файлами `-wal` і `-shm` |
| Сповіщення Windows | `%LOCALAPPDATA%\Microsoft\Windows\Notifications\wpndatabase.db` разом із файлами `-wal` і `-shm` |
| Outlook | `%LOCALAPPDATA%\Microsoft\Outlook\*.ost`, `%USERPROFILE%\Documents\Outlook Files\*.pst` (`%LOCALAPPDATA%\Microsoft\Outlook\*.pst` до Outlook 2010), `%APPDATA%\Microsoft\Templates\*.oft`, а також файли `.msg`, де б їх не було збережено |
| Веб-браузери | `%LOCALAPPDATA%\Google\Chrome\User Data\`, `%LOCALAPPDATA%\Microsoft\Edge\User Data\`, `%APPDATA%\Mozilla\Firefox\Profiles\` та папки профілів інших браузерів |
| LNK / Recent | `%APPDATA%\Microsoft\Windows\Recent\*.lnk` та інші розташування користувача/системи |
| Jump Lists | `%APPDATA%\Microsoft\Windows\Recent\AutomaticDestinations` і `CustomDestinations` |
| Кеш растрових зображень RDP | `%LOCALAPPDATA%\Microsoft\Terminal Server Client\Cache\` |
| Кошик | `$Recycle.Bin\<SID>\$I*` і `$R*` на кожному томі |
| ShimCache | Кущ `SYSTEM`: `...\Session Manager\AppCompatCache\AppCompatCache` |
| Карантин Defender | `C:\ProgramData\Microsoft\Windows Defender\Quarantine` |
| База даних Active Directory (контролери домену) | `C:\Windows\NTDS\ntds.dit` разом з `edb*.log` і `edb.chk` |
| SYSVOL (контролери домену) | `C:\Windows\SYSVOL\domain\Policies\` (`SYSVOL_DFSR` у мігрованих доменах) |
| Кеш групової політики та локальна політика | `C:\Windows\System32\GroupPolicy\` |
| Реєстр машини | `C:\Windows\System32\config\SYSTEM`, `SOFTWARE`, `SAM`, `SECURITY` |
| Реєстр користувача | `%USERPROFILE%\NTUSER.DAT`, `%LOCALAPPDATA%\Microsoft\Windows\UsrClass.dat` |

## Файли, які потрібно збирати разом { #files-that-must-travel-together }

Для перелічених нижче баз даних ESE Juntei за замовчуванням намагається відтворити журнали транзакцій у пам’яті. Для кожної бази даних зберіть повну послідовність відповідних журналів і файл контрольної точки. Якщо відтворення неможливе, Juntei повідомляє причину й читає початкову базу даних. Перевірте стан відтворення, перш ніж робити висновок, що найновіші зміни враховано.

- Збирайте кущі реєстру разом із розташованими поруч файлами `.LOG`, `.LOG1` і `.LOG2`. Juntei може відтворювати журнали
  для команд реєстру та ShimCache, коли кущ «брудний».
- Збирайте `SRUDB.dat` для SRUM разом із журналами транзакцій `SRU*.log` і `SRU.chk`, що лежать поруч із ним. Якщо
  база даних «брудна», Juntei відтворює журнали в пам'яті; без них записи, що існують лише в журналах, недоступні.
- За можливості збирайте `$MFT` разом із `$Extend/$J`. Запис USN зберігає посилання на батьківські файли,
  а не повний шлях; MFT покращує розв'язання шляхів.
- Збирайте `$LogFile` разом із `$MFT` того самого тому якомога ближче в часі. `$LogFile` швидко
  перезаписується по колу; при пізнішому збиранні попередні записи redo/undo можуть бути повністю втрачені.
- Збирайте SRUM разом із відповідним кущем `SOFTWARE`, щоб розв'язувати імена облікових записів і профілів Wi-Fi.
- Збирайте весь каталог `Sum` журналювання доступу користувачів: `SystemIdentity.mdb` містить назви ролей
  і перелічує щорічні бази даних `{GUID}.mdb`. Як і у випадку SRUM, Juntei відтворює журнали транзакцій
  `Svc*.log` і `Svc.chk`, що лежать поруч із «брудною» базою даних.
- Збирайте бази даних браузерів разом із файлами `-wal` поруч із ними (`places.sqlite-wal`,
  `cookies.sqlite-wal`): найновіші зміни, а також старіші версії сторінок, з яких відновлюються видалені
  записи, зберігаються там лише до контрольної точки браузера.
- Збирайте `ActivitiesCache.db` разом із файлом `ActivitiesCache.db-wal` поруч із ним. Служба тримає
  найновіші дії у файлі `-wal`, а у Windows 11 там можуть бути всі таблиці, тоді як файл бази даних —
  порожня сторінка.
- Збирайте `wpndatabase.db` разом із файлом `wpndatabase.db-wal` поруч із ним: найновіші сповіщення та
  старіші версії сторінок, з яких відновлюються видалені сповіщення, залишаються у файлі `-wal`, доки
  SQLite не перенесе журнал до бази даних, — типово тоді, коли в ньому набирається близько 1000 сторінок.
- Збирайте всю папку `WebCache`: Windows тримає `WebCacheV01.dat` відкритим, поки користувач у системі,
  а його найновіші зміни є лише в журналах транзакцій `V01*.log`, які Juntei відтворює в пам'яті.
- Збирайте всю папку `Applications\Windows` Windows Search з образу, тіньової копії тому або після зупинки
  служби `WSearch`: `Windows.edb` відкритий, поки служба працює, а його найновіші зміни є лише в журналах
  транзакцій `MSS*.log`, які Juntei відтворює в пам'яті. У Windows 11 22H2 і новіших найновіші зміни `Windows.db`
  і `Windows-gather.db` є в їхніх файлах `-wal`, які Juntei читає: збирайте їх також.
- Збирайте файли OST і PST Outlook із закритим Outlook або з образу диска чи тіньової копії тому:
  Outlook тримає їх відкритими, поки працює. Шукайте PST і поза типовими папками: користувачі
  переносять архіви в інші папки, на інші диски та у спільні файлові ресурси.
- Збирайте все дерево `Quarantine` Defender, щоб можна було зіставити Entries, ResourceData і Resources.
- Збирайте всю папку NTDS контролера домену (`ntds.dit`, кожен `edb*.log` і `edb.chk`) на один момент часу
  разом із SYSVOL з того самого контролера домену. Найновіші зміни бази даних можуть бути лише в журналах,
  які Juntei відтворює в пам'яті: див.
  [«Брудна» база даних](../commands/gpo-analysis.md#a-dirty-database).

## Застереження щодо працюючих систем { #live-system-cautions }

Відкриті файли можуть змінюватися під час копіювання. Кущі реєстру та бази даних ESE можуть бути внутрішньо «брудними».
ShimCache може не скидати свої найновіші записи з пам'яті до завершення роботи. Криміналістичний інструмент збирання,
який використовує знімки томів або сирий доступ, кращий за звичайне копіювання файлів.

## Безпека { #safety }

Докази можуть містити шкідливе програмне забезпечення, зразки експлойтів, шкідливі файли LNK і текст із формулами електронних таблиць.
Аналізуйте на ізольованій системі, не запускайте відновлені потоки і використовуйте `--extract` лише тоді, коли
маєте намір працювати з небезпечним вмістом. Зберігайте незмінене джерело окремо.
