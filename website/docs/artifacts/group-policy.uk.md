# Групова політика { #group-policy }

**Яка політика могла розгорнути сценарій запуску на цьому комп’ютері?**

Windows може зберегти зв’язок навіть за неповного кешу. Сама реєстрація сценарію не доводить його виконання.

## Де шукати { #sources }

Збережіть дерево каталогів, щоб визначити політику та область її дії. Зберіть журнали транзакцій поряд із файлами кущів реєстру для автоматичного відтворення. На контролері домену шаблони також можуть бути в SYSVOL.

- `%SystemRoot%\System32\GroupPolicy` · `%SystemRoot%\System32\GroupPolicyUsers\<SID>`
- `%SystemRoot%\System32\GroupPolicy\DataStore\0\sysvol\<domain>\Policies\{GUID}`
- `%ProgramData%\Microsoft\Group Policy\History` · `%LOCALAPPDATA%\Microsoft\Group Policy\History`
- `%SystemRoot%\SYSVOL\domain\Policies\{GUID}`
- `SOFTWARE\Microsoft\Windows\CurrentVersion\Group Policy`
- `NTUSER.DAT\Software\Microsoft\Windows\CurrentVersion\Group Policy`

## Аналіз обох джерел { #commands }

```shell
juntei parse-file group-policy -d evidence/ -o policies.csv
juntei parse-registry group-policy -d evidence/ -o policy-state.csv
juntei parse-file group-policy -f Registry.pol -t jsonl
juntei parse-registry group-policy -f SOFTWARE -t jsonl
```

[`auto-parse`](../commands/auto-parse.md) → `<host>/SystemInformation/`

- `GroupPolicy.csv` (`group-policy`) — Локальні політики, кешовані шаблони, параметри реєстру, шаблони безпеки, налаштування та зареєстровані сценарії
- `Registry-GroupPolicy.csv` (`registry-group-policy`) — Зв’язки, списки й історія політик для комп’ютера та користувача, контролери домену й час обробки

## Як читати результати { #interpretation }

`GPO-GUID` · `Domain` · `Host` · `Scope` · `User` · `UserSID` · `ItemUID` · `ExtensionGUID`

Зіставте GUID політики та домен у двох джерелах. Розділіть записи комп’ютера й користувача. Елементи налаштувань і розширення мають власні ідентифікатори. Порожнє поле означає, що джерело не містить цих даних.

### Файли групової політики { #files }

- `scripts.ini` · `psscripts.ini` → `Section`, `Order`, `Command`, `Parameters`. Перевіряйте команду разом із параметрами. Порядок означає номер сценарію, індекс запису політики або рядок INI. Juntei не виконує команд.
- `Registry.pol` · `GptTmpl.inf` · `Preferences\*.xml` → `Name`, `Action`, `KeyPath`, `ValueName`, `ValueType`, `ValueData`. Перегляньте параметр і передбачену дію. Політика може видаляти значення. Перш ніж визначати одержувачів, перевірте фільтри націлювання у вихідному елементі.
- `GPT.ini` → `Version`, `UserVersion`, `MachineVersion`. Верхні 16 біт версії шаблону рахують зміни для користувача, нижні 16 біт — для комп’ютера.
- `GPO.cmt` · `comment.cmtx` → `PolicyComment` (`ValueData`, `Raw`).

### Стан групової політики в реєстрі { #registry }

- `GPLink-List` → `PolicyLink`. `GPO-List` → `PolicyList`. `History` · `DataStore` · `Shadow` · `ExtensionState`.
- `DisplayName` · `DSPath` · `FileSysPath` · `Link` · `Enabled` · `NoOverride` · `Disabled` · `AccessDenied` · `WQLFilterPass` · `Status` · `DCName`. Зв’язок указує на можливу політику. Окремо перевірте список, історію обробки, ознаки вимкнення, права доступу й результат фільтра WMI. Визначайте контролер лише за записаним іменем.
- `Version` → `ContainerVersion`, `FileSystemVersion`. Список у реєстрі дає змогу порівняти версії в каталозі та файловій системі для однієї області дії. Дослідіть розбіжності.

### [`super-timeline`](../commands/super-timeline.md) { #timeline }

`Changed` · `KeyLastWritten` · `StartTime` · `EndTime` · `RefreshDateTimeRaw`

Часова шкала розрізняє час редагування налаштування в UTC, останній запис у розділ реєстру, початок і кінець обробки. Час оновлення без надійного зміщення та реєстрації сценаріїв без часу не потрапляють на шкалу.

`RecordType` · `PolicySource` · `SourcePath` · `HiveType` · `TransactionLogStatus` · `LogsApplied` · `Problems` · `Raw`

Перевірте шлях до джерела, стан журналів і проблеми читання. Необроблені дані зберігають інші параметри. Атрибути паролів у XML налаштувань приховано. Аргументи й дані реєстру можуть містити секрети.

```text
SystemInformation/Registry-GroupPolicy.csv
PolicyLink   Machine   11111111-2222-3333-4444-555555555555   Enabled=1

SystemInformation/GroupPolicy.csv
Script       Machine   11111111-2222-3333-4444-555555555555   Startup   example.cmd
```

Слід у реєстрі без відповідного файлу може бути наслідком неповного збору або оновлення кешу. Перед висновком про виконання перевірте події створення процесів на комп’ютері.

Підтримується текст UTF-8 і UTF-16. Програма повідомляє про файли понад 32 MiB та відхиляє XML із DTD. Перегляд охоплює активні розділи реєстру. Для видалених записів скористайтеся загальним засобом читання кущів.

```shell
juntei parse-registry read -f SOFTWARE --recover-deleted --key-regex 'Group Policy' -o keys.csv
```

## Докладніше { #further-details }

- [Microsoft Learn · Group Policy processing](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/manage/group-policy/group-policy-processing)
- [MS-GPOL · GPO list](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/78591ad0-0aac-40fe-befd-5249191f9b66) · [GPT.ini](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/59bb540a-64f4-4c52-9c55-5ca2fd2c0270)
- [MS-GPREG · Registry.pol](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpreg/5c092c22-bf6b-4e7f-b180-b20743d368f5) · [MS-GPSB · GptTmpl.inf](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpsb/fa15485d-ae9f-456e-a08f-81f2e5725a7e)
- [MS-GPSCR · Scripts](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpscr/ff1fd13e-1e18-4160-9b50-0263e108e5e1) · [MS-GPPREF · XML](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gppref/55d49337-d652-4268-95b2-cfdf21e99ca4)
- [Microsoft Learn · Group Policy Preferences history](https://learn.microsoft.com/en-us/troubleshoot/windows-server/group-policy/remove-this-item-if-it-is-no-longer-applied-option)
