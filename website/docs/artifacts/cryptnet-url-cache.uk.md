# CryptnetUrlCache { #cryptneturlcache }

## Що записує кеш { #what-the-cache-records }

CryptoAPI веде на диску кеш усього, що завантажує за URL: списків відкликаних сертифікатів (CRL),
відповідей OCSP, сертифікатів видавців і списків довіри сертифікатів Windows Update. Кожен обліковий
запис має власний кеш. `certutil -urlcache` використовує той самий кеш, тож файл, який зловмисник
завантажив командою `certutil -urlcache -f <URL> <file>`, залишається в ньому під URL, з якого його
отримано, а не лише за шляхом, куди його збережено.

Кожен запис кешу складається з двох файлів з однаковою назвою:

- **`MetaData\<name>`**: 116-байтовий заголовок, за ним URL і ETag сервера в UTF-16LE. Заголовок
  містить час останньої синхронізації, розмір вмісту і три структури, які Microsoft описує в
  `wincrypt.h`: `CRYPTNET_URL_CACHE_PRE_FETCH_INFO` (тип об'єкта, стан попереднього завантаження та
  час this-update і next-update для CRL або відповіді OCSP),
  `CRYPTNET_URL_CACHE_FLUSH_INFO` (коли запис можна вилучити) і
  `CRYPTNET_URL_CACHE_RESPONSE_INFO` (час HTTP Last-Modified, max-age і ETag).
- **`Content\<name>`**: завантажені байти без жодних змін.

Назва — це MD5 від URL в UTF-16LE, записаний великими літерами. Назва відповіді OCSP має попереду ще
один хеш: `<hash>_<MD5 of the URL>`.

<span class="evidence-strength">Найобґрунтованіший висновок:</span> процес, що працював від імені
облікового запису цього кешу, завантажив URL або перевірив актуальність його кешованої копії в час
останньої синхронізації. Файл Content — це те, що повернув сервер. Кеш не записує, яка саме програма
надіслала запит.

## Розташування та збирання { #location-and-collection }

```text
C:\Users\<user>\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Users\<user>\AppData\Local\Packages\<package>\AC\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\System32\config\systemprofile\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\SysWOW64\config\systemprofile\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\ServiceProfiles\LocalService\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
C:\Windows\ServiceProfiles\NetworkService\AppData\LocalLow\Microsoft\CryptnetUrlCache\{MetaData,Content}
```

Шлях `Packages` — це кеш контейнера програми (app container), що належить програмі з Microsoft Store
або вбудованій програмі. Збирайте обидві підпапки кожного кешу. Самі лише файли MetaData дають URL і
час, але не завантажений вміст. Вхідний каталог і `auto-parse` знаходять кожну папку
`CryptnetUrlCache`, а папку, скопійовану під іншою назвою, буде прочитано, якщо вона має підпапки
`MetaData` або `Content`. Kumade типово збирає кеш `AppData\LocalLow` кожного профілю, зокрема кеші
SYSTEM і службових облікових записів.

## Застереження для аналітика { #analyst-cautions }

- **Більшість записів — це власні перевірки сертифікатів Windows.** CRL, відповіді OCSP, сертифікати
  видавців і CAB-файли списків довіри з `ctldl.windowsupdate.com` є на кожному комп'ютері. Спершу
  дивіться на завантаження, вміст яких не є даними сертифікатів. Підсумок перелічує їх: це все, крім
  вмісту ASN.1 (DER), PEM, порожнього вмісту та CAB-файлів із типами об'єктів списків довіри.
- **Зберігається лише остання синхронізація.** Повторне завантаження того самого URL замінює запис,
  тож час останньої синхронізації — це останнє завантаження або повторна перевірка, а не перше.
  Інший рядок запиту — це інший URL та інший запис.
- **Обліковий запис указує на власника кешу, а не на дію користувача.** `certutil`, запущений
  користувачем, записує в кеш цього користувача. Запущений від імені SYSTEM, наприклад зі служби або
  запланованим завданням, він записує в `systemprofile`. Служби, що працюють від імені LocalService
  або NetworkService, записують у власні кеші. Juntei зберігає обліковий запис у `Profile`, а пакет
  контейнера програми — у `Package`.
- **Перевірте повноту збору, перш ніж робити висновок про видалення.** Файл може бути відсутнім через неповний збір, карантин або видалення. `certutil -urlcache <URL> delete` видаляє один запис, а `certutil -urlcache * delete` видаляє всі записи. Перегляньте `Problems`. Якщо кілька назв різняться лише регістром, Juntei утворює пари лише за однозначного точного збігу.
- **Час сервера описує файл на сервері.** `LastModified`, ETag, `ThisUpdate`,
  `NextUpdate` і `PublishTime` надходять від сервера або із завантаженого об'єкта. Вони можуть
  пов'язати той самий корисний вміст, розміщений деінде, але не свідчать про активність на комп'ютері.
- **Час указано в UTC.** Усі значення часу — це FILETIME в UTC.
- **Перевірте назву.** `NameMatchesURL` має значення `false` у разі розбіжності. Коли URL неможливо перевірити, поле порожнє. Сама розбіжність не визначає походження файлу. Перегляньте `Problems`.

## Аналіз за допомогою Juntei { #parse-with-juntei }

```text
Usage: juntei parse-file cryptnet-url-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find CryptnetUrlCache folders
  -f, --file <FILE>      Parse one MetaData file (and its Content file)

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-file cryptnet-url-cache -d evidence/ -o cryptnet-url-cache.csv
juntei parse-file cryptnet-url-cache -d evidence/ -t jsonl | jq 'select(.ContentKind == "PE")'
juntei parse-file cryptnet-url-cache -f CryptnetUrlCache/MetaData/42144B09D3FB4C625C8B9515846C4CD0
```

Типовий формат файлу — CSV. З `-t csv`, `-t json` або `-t jsonl` без `-o` записи надходять у stdout.
Без обох параметрів відображається лише підсумок: кількість кешів і записів за обліковими записами,
типи об'єктів і види вмісту, завантаження, які не є даними сертифікатів, і записи без файлу Content.
Додайте `-C`, щоб перезаписати наявний результат. Вивід ніколи не записується поверх одного з вхідних
файлів, навіть із `-C`.

Juntei створює по одному вихідному запису на кожен запис кешу: кеш за кешем у порядку шляхів, а в
межах кешу — за назвою файлу. З `-f` файл Content читається з папки `Content`, що лежить поруч із
папкою MetaData. Пошкодження не зупиняє роботу: якщо файл MetaData закороткий для свого заголовка,
URL або ETag виходить за кінець файлу чи заголовок має іншу структуру, зберігається все, що вдалося
прочитати, а `Problems` пояснює, що було не так.

## Поля виводу { #output-fields }

| Поле | Інтерпретація |
|---|---|
| `LastSyncTime` | Коли Windows востаннє завантажила URL або перевірила його кешовану копію (UTC, RFC 3339). Порожнє для файлу Content без відповідного файлу MetaData. |
| `URL` | URL у тому вигляді, у якому його запитали, разом із рядком запиту. |
| `Host` | Ім'я хоста або адреса з URL. |
| `Profile` | Обліковий запис кешу: папка під `Users` або `ServiceProfiles`, `SYSTEM` або `SYSTEM (SysWOW64)`. Порожнє, якщо зі шляху цього не видно. |
| `Package` | Пакет контейнера програми для кешу під `Packages\<package>\AC`. |
| `ObjectType` | `None` (даних про попереднє завантаження немає, що саме по собі не доводить використання `certutil -urlcache`), `Blob`, `CRL`, `OCSP`, `AutoRootCab`, `DisallowedCertCab` або `PinRulesCab` (списки довіри Windows Update) чи `Unknown (n)`. |
| `ContentKind` | Що показують перші байти файлу Content: `PE`, `ELF`, `CAB`, `ZIP`, `7z`, `RAR`, `GZIP`, `OLE`, `PDF`, `PEM`, `ASN.1` (одна структура DER завбільшки з увесь файл), `Text`, `Data` або `Empty`. Порожнє, якщо файлу Content немає. |
| `ContentSize` | Розмір за даними MetaData. Якщо даних немає, використовується розмір файлу Content, який вдалося прочитати. |
| `MD5`, `SHA1`, `SHA256` | Хеші файлу Content. |
| `ETag` | ETag сервера в надісланому вигляді, разом із лапками. |
| `LastModified` | Заголовок `Last-Modified` від сервера (UTC). |
| `MaxAge` | `Cache-Control: max-age` від сервера, у секундах. |
| `ResponseType` | `HTTP` або `None`, якщо подробиці HTTP-відповіді не збереглися. |
| `ResponseFlags` | `Validated`, якщо кешовану копію звірено із сервером, а також будь-який інший прапорець у шістнадцятковому вигляді. |
| `ThisUpdate`, `NextUpdate` | Час this-update і next-update для CRL, відповіді OCSP або списку довіри (UTC). |
| `PublishTime` | Очікуваний час публікації наступного оновлення, якщо відомий (UTC). |
| `PreFetchStatus` | Фонове оновлення CRL, відповіді OCSP або списку довіри, яке виконує Windows: `Pending`, `OCSP offline` (помилка 4304), `Unchanged` (помилка 4350), `Invalid content` (помилка 13) або `Error n`. |
| `ExpireTime` | Час закінчення строку дії об’єкта (UTC). Видалення залежить від політики кешу. |
| `FlushExemptSeconds` | `Default` (значення реєстру `CryptnetDefaultFlushExemptSeconds`, 28 днів, якщо його не змінено), `Disabled` (запис ніколи не вилучається) або кількість секунд. |
| `ProxyID` | Частина хешу MD5, який Windows обчислює із заголовків `Via`, ETag і `Last-Modified` відповіді, у шістнадцятковому вигляді. Порожнє, якщо дорівнює нулю. |
| `NameMatchesURL` | Чи є назва файлу (без можливого префікса `<hash>_`) MD5 від URL. |
| `SourceFile` | Файл MetaData відносно вхідного каталогу. |
| `ContentFile` | Файл Content відносно вхідного каталогу. |
| `Problems` | Відсутній або пошкоджений файл, розмір чи назва, що не збігаються, або текст, який не є коректним UTF-16. Не приховуйте. |

JSON і JSONL мають ті самі поля: `ContentSize` і `MaxAge` — числа, `NameMatchesURL` — логічне
значення, `Problems` — список, а порожні значення дорівнюють `null`.

## Поведінка в хронології { #timeline-behavior }

`auto-parse` зберігає записи як `NetworkActivity/CryptnetUrlCache.csv` (або `.json`/`.jsonl`)
і додає їх до об'єднаної хронології `-j`. `super-timeline` створює одну подію на кожен запис кешу з
його `LastSyncTime` — `CryptnetUrlCache download or revalidation`, — де шляхом є URL, а користувачем —
обліковий запис кешу. Час сервера залишається в подробицях.

## Стратегія розслідування { #investigation-strategy }

1. Перегляньте в підсумку перелік завантажень, які не є даними сертифікатів: виконуваних файлів,
   сценаріїв, архівів і документів, отриманих за URL.
2. Перевірте записи з IP-адрес і незнайомих вузлів, зокрема в кешах SYSTEM і службових облікових записів. Якщо `ObjectType` має значення `None`, перегляньте вміст і зіставте записи з журналами процесів, щоб визначити програму.
3. Перевірте хеші в джерелах розвідки загроз і на диску: збережену копію могли перейменувати або
   видалити, тоді як кеш досі її зберігає.
4. Порівняйте час останньої синхронізації з подіями створення процесів (Security 4688 або Sysmon 1)
   для `certutil.exe` і з Prefetch, а також перевірте записи, у яких бракує файлу Content.

## Перевірені версії { #tested-versions }

Жодна публічна колекція не містить файлів CryptnetUrlCache, тому тести використовують синтетичні кеші,
записані у форматі Windows: кеші користувача, контейнера програми, SYSTEM і NetworkService,
завантаження в стилі `certutil`, CRL, відповіді OCSP, CAB-файли списків довіри, запис без файлу
Content, файл Content без файлу MetaData і пошкоджені файли MetaData. CryptnetURLCacheParser
Абдулрахмана Алфайфі читає з них ті самі URL, значення часу, розміри, ETag і MD5. Формат також
перевірено на реальних кешах, які не є публічними.

## Додаткові відомості { #further-details }

- [Мережі](networks.md): мережеві профілі та інтерфейси
- [Prefetch](prefetch.md): коли запускався `certutil.exe`
- [Microsoft: CRYPTNET_URL_CACHE_PRE_FETCH_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_pre_fetch_info)
- [Microsoft: CRYPTNET_URL_CACHE_FLUSH_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_flush_info)
- [Microsoft: CRYPTNET_URL_CACHE_RESPONSE_INFO](https://learn.microsoft.com/en-us/windows/win32/api/wincrypt/ns-wincrypt-cryptnet_url_cache_response_info)
- [Microsoft: certutil](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/certutil)
- [CryptnetURLCacheParser](https://github.com/AbdulRhmanAlfaifi/CryptnetURLCacheParser)
