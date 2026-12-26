# База даних центру сертифікації AD CS { #ad-cs-certification-authority-database }

## Що записує база даних { #what-the-database-records }

Центр сертифікації (ЦС) служб сертифікатів Active Directory (AD CS) зберігає кожен отриманий запит на
сертифікат у базі даних ESE, названій за іменем ЦС. Чотири її таблиці показують, хто який сертифікат
запросив і чим завершився запит:

- `Requests`: один рядок на запит: обліковий запис, для якого призначено сертифікат (`$RequesterName`),
  обліковий запис, що подав запит (`$CallerName`), коли ЦС отримав і розглянув запит, його результат
  (видано, очікує, відхилено, збій або відкликано), код і повідомлення стану, а також час і причина
  відкликання.
- `Certificates`: виданий сертифікат і копія його полів, яку зберігає ЦС (серійний номер, строк дії,
  суб'єкт, шаблон, довжина ключа, хеш SHA-1).
- `RequestAttributes`: пари «ім'я — значення», що надійшли разом із запитом, наприклад шаблон, комп'ютер,
  з якого надіслано запит, і атрибут `SAN`.
- `CertificateExtensions`: розширення сертифіката або запиту, за яким сертифікат не видано, і хто додав
  кожне з них (запит, модуль політики, адміністратор).

Juntei створює один запис на кожен запит, поєднуючи його з трьома іншими таблицями. Він декодує виданий
сертифікат: серійний номер, строк дії, суб'єкт і видавця, альтернативні імена суб'єкта (UPN, DNS-ім'я,
адреса електронної пошти, URL та інші), розширене використання ключа й політики застосування, шаблон і
розширення SID (`szOID_NTDS_CA_SECURITY_EXT`, 1.3.6.1.4.1.311.25.2). Він додає примітку, якщо запит або
його сертифікат вказує іншу ідентичність, ніж запитувач, і зазначає, чи дозволяє сертифікат автентифікацію
клієнта. Саме так проявляється зловживання шаблонами сертифікатів на зразок ESC1: користувач запитує
сертифікат на ім'я адміністратора домену, а потім може з ним увійти як цей адміністратор.

<span class="evidence-strength">Найобґрунтованіший висновок:</span> ЦС отримав запит від облікового запису
запитувача в записаний час і, як записано, видав сертифікат, відхилив запит або не зміг його обробити;
виданий сертифікат містить записані ідентичності й дозволяє записані призначення.

## Розташування та збирання { #location-and-collection }

```text
C:\Windows\System32\CertLog\<CA name>.edb
C:\Windows\System32\CertLog\edb.chk, edb*.log, edbres*.jrs   (transaction logs)
```

Значення реєстру `DBDirectory` і `DBLogDirectory` у
`HKLM\SYSTEM\CurrentControlSet\Services\CertSvc\Configuration` можуть перенести базу даних і її журнали до
іншої папки. Служба ЦС тримає базу даних відкритою, поки працює: зберіть усю папку `CertLog` за допомогою
криміналістичного збирача або з тіньової копії тому чи скористайтеся резервною копією, створеною командою
`certutil -backupDB`, яка містить базу даних і її журнали.

!!! warning "«Брудні» бази даних"
    База даних, скопійована з працюючого ЦС, зазвичай «брудна»: найновіші запити та зміни можуть досі бути
    лише в її журналах транзакцій. Juntei відтворює журнали, що лежать поруч із базою даних, у пам'яті, не
    змінюючи жодного файлу, і повідомляє про це. `--no-log-replay` читає базу даних у зібраному вигляді.
    Див. [Відтворення журналів ESE](../commands/ese-recover.md).

З `-d` Juntei читає кожен файл `.edb` у папці з назвою `CertLog` і кожен інший файл `.edb`, каталог якого
містить таблицю ЦС `Requests` (перенесена база даних або резервна копія). `auto-parse` і підготовка
образів дисків шукають лише в папках `CertLog`, а журнали мають лежати поруч із базою даних.

## Застереження для аналітика { #analyst-cautions }

- **Примітка — це зачіпка, а не вердикт.** Сертифікати вебсерверів містять імена хостів, агенти реєстрації
  запитують сертифікати для інших користувачів, а перейменований обліковий запис зберігає свої сертифікати.
  Перш ніж робити висновок, перегляньте шаблон, відправника та атрибути запиту.
- **Запитувач і відправник.** `Requester` — обліковий запис, для якого призначено сертифікат; `Caller` подав
  запит. Вони різняться, коли агент реєстрації реєструє сертифікат від імені іншого користувача (цим
  зловживає ESC3).
- **`UPN` — це запис ЦС, а не сертифіката.** У перевірених базах даних `$UPN` містить UPN запитувача в
  Active Directory, коли шаблон формує суб'єкт з Active Directory, і порожній, коли суб'єкт надається в
  запиті. MS-CSRA від Microsoft описує його як UPN з альтернативного імені суб'єкта. Juntei вважає UPN у
  SAN, що збігається з ним, власним UPN запитувача, тож обліковий запис, UPN якого змінили в Active
  Directory перед реєстрацією (ESC9 і ESC10), примітки не отримує.
- **SID порівнюються в межах бази даних.** SID зіставляється з обліковим записом лише через власні
  сертифікати цього облікового запису в тій самій базі даних. Без них розпізнається лише вбудований
  обліковий запис Administrator домену (RID 500).
- **Відхилений або невдалий запит показує, що саме запитували.** Його імена й призначення беруться з його
  рядків у `CertificateExtensions` (`ExtensionSource` має значення `CertificateExtensions`), а не із
  сертифіката.
- **Годинник ЦС.** `SubmittedTime`, `ResolvedTime` і `RevokedTime` — це час ЦС в UTC. `NotBefore`
  зазвичай на 10 хвилин раніше від подання запиту, щоб урахувати розбіжність годинників.
  `RevocationEffectiveTime` вибирає адміністратор, який відкликав сертифікат, і цей час може бути в
  минулому.
- **Відкликаний не означає непридатний.** Відкликаний сертифікат працює, доки контролери домену не
  побачать CRL, у якому його перелічено.
- **Пропуски не доводять видалення.** Адміністратори можуть видаляти рядки (`certutil -deleterow`), але
  ESE також може пропустити `RequestID` після перезапуску ЦС: синтетична тестова база даних Juntei,
  записана власним ESE Windows, має такий пропуск.

## Аналіз за допомогою Juntei { #parse-with-juntei }

```text
Usage: juntei parse-ese certlog <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Recursively find CA databases (.edb in CertLog folders, or with the CA tables)
  -f, --file <FILE>      Parse one CA database, whatever its name
      --no-log-replay    Read a dirty database as it is

Output:
  -o, --output <FILE>       Save records
  -t, --output-type <TYPE>  csv, json, or jsonl
  -C, --clobber             Overwrite an existing output
```

```bash
juntei parse-ese certlog -d CertLog -o certlog.csv
juntei parse-ese certlog -f EXAMPLE-CA.edb -t jsonl | jq 'select(.IdentityNotes | length > 0)'
juntei parse-ese certlog -f EXAMPLE-CA.edb -t jsonl \
  | jq 'select(.ClientAuthentication | length > 0) | {RequestID, Requester, SanUPN, Template}'
```

Типовий формат файлу — CSV. З `-t json` або `-t jsonl` без `-o` записи надходять у stdout. Інакше, без
`-o`, відображається лише підсумок: запити за результатами, декодовані сертифікати, запити з примітками про
ідентичність і запити, сертифікат яких дозволяє автентифікацію клієнта для іншої ідентичності. Додайте
`-C`, щоб перезаписати наявний результат. Вивід ніколи не записується поверх одного з вхідних файлів, навіть
із `-C`.

Записи йдуть база за базою в порядку шляхів, а в межах бази — за `RequestID`. Рядок сертифіката без рядка
запиту стає окремим записом із приміткою в `Problems`. Пошкодження не зупиняє роботу: якщо сторінку
неможливо прочитати, таблиці немає або сертифікат неможливо декодувати, зберігається все, що вдалося
прочитати, а `Problems` або повідомлення пояснюють, що було не так. Таблиця `CRLs` не читається.

## Поля виводу { #output-fields }

| Поле | Інтерпретація |
|---|---|
| `SubmittedTime` | Коли ЦС отримав запит (`SubmittedWhen`, UTC). |
| `ResolvedTime` | Коли ЦС видав сертифікат, відхилив запит або зафіксував збій (`ResolvedWhen`, UTC); для запиту, виданого з черги очікування, — коли сертифікат видано. |
| `RevokedTime` | Коли записано відкликання (`RevokedWhen`, UTC). |
| `RevocationEffectiveTime` | З якого моменту діє відкликання (`RevokedEffectiveWhen`, UTC), як його встановив адміністратор. |
| `RequestID` | Номер запиту в базі даних. |
| `Disposition`, `DispositionValue` | Чим завершився запит, і збережене число (див. [Результати запитів](#dispositions)). |
| `Requester` | Обліковий запис, для якого призначено запит (`DOMAIN\user`; облікові записи комп'ютерів закінчуються на `$`). |
| `Caller` | Обліковий запис, який подав запит. |
| `RequestMachine` | DNS-ім'я комп'ютера, з якого надіслано запит, з атрибута `rmd`, або його ім'я з `ccm`. |
| `Template` | Ім'я шаблону: атрибут `CertificateTemplate`, розширення імені шаблону в сертифікаті або `$CertificateTemplate` ЦС, якщо це ім'я. |
| `TemplateOID` | Ідентифікатор об'єкта шаблону для шаблонів версії 2 і новіших. |
| `SubjectDN` | Суб'єкт сертифіката так, як його записав ЦС або як він міститься в сертифікаті. |
| `RequestSubjectDN` | Суб'єкт, якого вимагав запит. |
| `UPN` | `$UPN` ЦС (див. застереження вище). |
| `SanUPN`, `SanDNS`, `SanEmail`, `SanURL` | Альтернативні імена суб'єкта цих типів. |
| `SanSID` | SID в URL-адресах SAN у формі строгого зіставлення `tag:microsoft.com,2022-09-14:sid:<SID>`. |
| `SanOther` | Інші альтернативні імена суб'єкта: `GUID={…}` (GUID об'єкта каталогу комп'ютера), `IP=`, `DirName=`, `RID=` і `<OID>=#<hex>` для інших імен. |
| `ExtensionSID` | SID у розширенні SID, яке Windows використовує для строгого зіставлення сертифікатів. |
| `ExtensionSource` | Звідки прочитано імена, призначення та SID: `Certificate` або `CertificateExtensions` для запиту без сертифіката. |
| `RequestedSAN` | Атрибут запиту `SAN` у тому вигляді, у якому його надіслав запитувач (`upn=…&dns=…`). ЦС використовує його, лише якщо встановлено `EDITF_ATTRIBUTESUBJECTALTNAME2` (ESC6). |
| `EnhancedKeyUsage`, `ApplicationPolicies` | Призначення з цих двох розширень за назвами (ідентифікатори об'єктів без назви залишаються як є). |
| `ClientAuthentication` | Призначення, що дають сертифікату змогу автентифікувати клієнта: `Client Authentication`, `Smart Card Logon`, `PKINIT Client Authentication` або `Any Purpose`, або `No EKU (any purpose)` для сертифіката без жодного з двох розширень. Порожнє, якщо жоден сертифікат не декодовано. |
| `IdentityNotes` | Де запит або його сертифікат вказує іншу ідентичність (див. [Примітки про ідентичність](#identity-notes)). |
| `SerialNumber` | Серійний номер сертифіката в шістнадцятковому вигляді, малими літерами. |
| `NotBefore`, `NotAfter` | Строк дії сертифіката (UTC, цілі секунди). |
| `CertificateHash` | Хеш SHA-1 (відбиток) сертифіката. |
| `KeyAlgorithm`, `KeyLength` | Алгоритм відкритого ключа та його довжина в бітах. |
| `IssuerDN` | Видавець сертифіката. |
| `RequestType`, `RequestTypeValue` | Формат запиту і спосіб його надходження (`PKCS10, Full Response`), а також збережене число. |
| `RequestFlags`, `RequestFlagsValue` | Прапорці запиту за назвами (`Force UTF-8`, `Enroll on behalf of`, `Renewal`, `Publish error` та інші), а також збережене число. |
| `StatusCode`, `Status` | Результат як HRESULT і його назва (`CERTSRV_E_TEMPLATE_DENIED`). |
| `DispositionMessage` | Повідомлення ЦС, наприклад `Denied by Policy Module` із причиною або `Resubmitted by DOMAIN\admin`. |
| `RevocationReason`, `RevocationReasonValue` | Чому сертифікат відкликано (`Key compromise`, `Superseded`, `Certificate hold` та інші), а також збережене число. Порожнє, якщо сертифікат не відкликано. |
| `RequestAttributes` | Кожен атрибут запиту у вигляді `name=value`. |
| `Extensions` | Кожен рядок `CertificateExtensions` для запиту: ідентифікатор об'єкта, назва, хто його додав і чи є він критичним або вимкненим. |
| `SourceFile` | База даних відносно вхідного каталогу. |
| `Problems` | Що не вдалося прочитати, а також стовпці ЦС, які не збігаються із сертифікатом. Не приховуйте. |

JSON і JSONL мають ті самі поля в тому самому порядку: числа залишаються числами, списки є масивами, а
порожні значення дорівнюють `null`. У CSV елементи списку розділено символом `|`.

## Результати запитів { #dispositions }

| Значення | `Disposition` | Що означає |
|---:|---|---|
| 8 | `Active` | Обробляється |
| 9 | `Pending` | Очікує, поки диспетчер сертифікатів видасть сертифікат або відхилить запит |
| 12 | `Foreign certificate` | Сертифікат, імпортований з іншого ЦС |
| 15 | `CA certificate` | Власний сертифікат ЦС |
| 16 | `CA certificate chain` | Сертифікат із ланцюжка ЦС |
| 17 | `KRA certificate` | Сертифікат агента відновлення ключів |
| 20 | `Issued` | Видано |
| 21 | `Revoked` | Видано, а потім відкликано |
| 30 | `Failed` | ЦС не зміг обробити запит, наприклад запит, у якому не вказано шаблон |
| 31 | `Denied` | Відхилено модулем політики або диспетчером сертифікатів |

## Примітки про ідентичність { #identity-notes }

Кожна примітка повідомляє, що знайдено; примітки йдуть у такому порядку:

| Примітка | Коли |
|---|---|
| `Allows client authentication for an identity other than the requester: …` | Є одна з шести приміток під нею, аж до примітки про RID 500, і сертифікат дозволяє автентифікацію клієнта (призначення перелічено). |
| `SAN UPN … does not match the requester …` | Частина UPN з іменем користувача не є іменем облікового запису запитувача, і UPN не є `$UPN` ЦС. |
| `SAN DNS name … does not match the requesting computer …` | Комп'ютер запитав сертифікат для імені хоста, яке не є його власним (батьківські домени його власного імені не позначаються). |
| `SAN DNS name … is in a client authentication certificate requested by a user account` | Користувач запитав сертифікат автентифікації клієнта, що містить ім'я хоста. |
| `SID … is in the SID extension of the certificate that … requested (request …)` | SID у розширенні SID або в URL SAN належить іншому обліковому запису, судячи з власного сертифіката цього облікового запису в базі даних. |
| `SID … differs from SID … in the SID extension of the requester's certificate of request …` | Власні сертифікати запитувача містять інший SID. |
| `SID … is a domain's built-in Administrator account (RID 500)` | SID закінчується на `-500`, запитувач не є обліковим записом з іменем `Administrator`, і жоден сертифікат у базі даних не показує, чий це SID. |
| `SAN URL SID … differs from the SID extension …` | Сертифікат містить два різні SID. |
| `The SAN request attribute asked for … (…)` | Атрибут `SAN` запитував UPN, DNS-ім'я або URL з SID, що не належить запитувачу; примітка також повідомляє, чи є це значення у виданому сертифікаті. |
| `Submitted by … on behalf of …` | Відправник не є запитувачем. |

## Поведінка в хронології { #timeline-behavior }

`auto-parse` зберігає записи як `Accounts/CertLog.csv` (або `.json`/`.jsonl`) і додає їх до об'єднаної
хронології `-j`; `-Z` перетворює всі поля часу, зокрема `NotBefore` і `NotAfter`. `super-timeline`
створює до трьох подій на запит, де користувачем є запитувач, а шляхом — перший UPN у SAN, за його
відсутності — перше DNS-ім'я в SAN, а якщо немає і його, то суб'єкт:

| Поле | Подія |
|---|---|
| `SubmittedTime` | `AD CS certificate request submitted` |
| `ResolvedTime` | `AD CS certificate issued`, `AD CS certificate request denied`, `AD CS certificate request failed` або `AD CS certificate request resolved` для інших результатів |
| `RevokedTime` | `AD CS certificate revoked` |

Строк дії, час, з якого діє відкликання, і примітки про ідентичність залишаються в подробицях.

## Стратегія розслідування { #investigation-strategy }

1. Почніть із кількості в підсумку сертифікатів автентифікації клієнта для іншої ідентичності й перегляньте
   `IdentityNotes`, `Template` і `RequestAttributes` цих записів.
2. Для підозрілого сертифіката знайдіть у журналах Security контролерів домену автентифікацію Kerberos з
   ним (подія 4768 з полями сертифіката) і входи через Schannel, а також пошукайте серійний номер і відбиток
   в інших доказах.
3. Перевірте, які шаблони використовувалися з атрибутом `SAN` або із суб'єктом, наданим у запиті, і які
   облікові записи їх запитували; порівняйте з налаштуваннями шаблонів в Active Directory.
4. Порівняйте `Caller` і `Requester`, щоб виявити дії агентів реєстрації, а `DispositionMessage` — щоб
   знайти запити, які повторно подав диспетчер сертифікатів.
5. Перевірте, чи відкликано підозрілі сертифікати (`RevokedTime`) і чи відтоді опубліковано CRL, у якому
   їх перелічено.

## Перевірені версії { #tested-versions }

Тести використовують публічну базу даних ЦС Windows Server 2019 із тестів fox-it/dissect.database, що
містить три запити ESC1, і синтетичну базу даних, записану власним ESE Windows 11 у тому самому форматі та
залишену «брудною» разом із журналами транзакцій. Кожне поле кожного запиту порівняно з прочитанням за
допомогою dissect.database і пакета `cryptography` мови Python; див.
[Перевірка парсерів](../resources/validation.md#ad-cs-certification-authority-database).

## Додаткові відомості { #further-details }

- [Microsoft: MS-CSRA, Certificate Services Remote Administration Protocol](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-csra/)
- [Microsoft: KB5014754, certificate-based authentication changes on Windows domain controllers](https://support.microsoft.com/en-us/topic/kb5014754-certificate-based-authentication-changes-on-windows-domain-controllers-ad2c23b0-15d8-4340-a468-4d4f3b188f16)
- [Microsoft: certutil](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/certutil)
- [SpecterOps: Certified Pre-Owned](https://specterops.io/wp-content/uploads/sites/3/2022/06/Certified_Pre-Owned.pdf)
- [fox-it/dissect.database](https://github.com/fox-it/dissect.database)
- [Velociraptor: Windows.ADCS.CertificateAuthority.EDB](https://docs.velociraptor.app/exchange/artifacts/pages/windows.adcs.certificateauthority.edb/)
- [Журналювання доступу користувачів (UAL)](ual.md): клієнти ролі ЦС за днями
