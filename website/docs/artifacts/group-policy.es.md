# Directiva de grupo { #group-policy }

**¿Qué directiva pudo distribuir un script de inicio a este equipo?**

Windows puede conservar un vínculo aunque falte parte de la caché. La configuración de un script por sí sola no demuestra su ejecución.

## Dónde buscar { #sources }

Conserve el árbol de directorios para identificar la directiva y el ámbito. Guarde también los registros de transacciones junto a los subárboles para su reproducción automática. En los controladores de dominio, busque las plantillas en SYSVOL.

- `%SystemRoot%\System32\GroupPolicy` · `%SystemRoot%\System32\GroupPolicyUsers\<SID>`
- `%SystemRoot%\System32\GroupPolicy\DataStore\0\sysvol\<domain>\Policies\{GUID}`
- `%ProgramData%\Microsoft\Group Policy\History` · `%LOCALAPPDATA%\Microsoft\Group Policy\History`
- `%SystemRoot%\SYSVOL\domain\Policies\{GUID}`
- `SOFTWARE\Microsoft\Windows\CurrentVersion\Group Policy`
- `NTUSER.DAT\Software\Microsoft\Windows\CurrentVersion\Group Policy`

## Analizar ambas fuentes { #commands }

```shell
juntei parse-file group-policy -d evidence/ -o policies.csv
juntei parse-registry group-policy -d evidence/ -o policy-state.csv
juntei parse-file group-policy -f Registry.pol -t jsonl
juntei parse-registry group-policy -f SOFTWARE -t jsonl
```

[`auto-parse`](../commands/auto-parse.md) → `<host>/SystemInformation/`

- `GroupPolicy.csv` (`group-policy`) — Directivas locales, plantillas en caché, valores del Registro, plantillas de seguridad, preferencias y scripts configurados
- `Registry-GroupPolicy.csv` (`registry-group-policy`) — Vínculos, listas e historial de equipo y usuario, controladores de dominio y horas de procesamiento

## Interpretar los resultados { #interpretation }

`GPO-GUID` · `Domain` · `Host` · `Scope` · `User` · `UserSID` · `ItemUID` · `ExtensionGUID`

Compare el GUID de la directiva y el dominio. Separe los registros del equipo y del usuario. Las preferencias y extensiones tienen identificadores propios. Un campo vacío indica que la fuente no aporta ese dato.

### Archivos de directiva de grupo { #files }

- `scripts.ini` · `psscripts.ini` → `Section`, `Order`, `Command`, `Parameters`. Revise el comando y sus parámetros juntos. El orden indica la posición del script, el índice de la entrada o la línea del INI. Juntei no ejecuta el comando.
- `Registry.pol` · `GptTmpl.inf` · `Preferences\*.xml` → `Name`, `Action`, `KeyPath`, `ValueName`, `ValueType`, `ValueData`. Revise el ajuste y la acción. Una directiva puede eliminar un valor. Examine los filtros de destino del elemento original antes de determinar los destinatarios.
- `GPT.ini` → `Version`, `UserVersion`, `MachineVersion`. Los 16 bits superiores de la versión de la plantilla cuentan los cambios del usuario y los 16 inferiores los del equipo.
- `GPO.cmt` · `comment.cmtx` → `PolicyComment` (`ValueData`, `Raw`).

### Estado de las directivas en el Registro { #registry }

- `GPLink-List` → `PolicyLink`. `GPO-List` → `PolicyList`. `History` · `DataStore` · `Shadow` · `ExtensionState`.
- `DisplayName` · `DSPath` · `FileSysPath` · `Link` · `Enabled` · `NoOverride` · `Disabled` · `AccessDenied` · `WQLFilterPass` · `Status` · `DCName`. Un vínculo señala una posible directiva. Revise por separado la lista, el historial, los indicadores de desactivación, los permisos y el resultado del filtro WMI. Identifique el controlador solo si consta su nombre.
- `Version` → `ContainerVersion`, `FileSystemVersion`. La lista del Registro compara las versiones del directorio y del sistema de archivos para un mismo ámbito. Investigue las diferencias.

### [`super-timeline`](../commands/super-timeline.md) { #timeline }

`Changed` · `KeyLastWritten` · `StartTime` · `EndTime` · `RefreshDateTimeRaw`

La cronología distingue la edición de la preferencia en UTC, la última escritura de la clave y el inicio y fin del procesamiento. Se omiten la fecha de actualización sin desfase fiable y los scripts configurados sin hora.

`RecordType` · `PolicySource` · `SourcePath` · `HiveType` · `TransactionLogStatus` · `LogsApplied` · `Problems` · `Raw`

Compruebe la ruta de origen, el estado de los registros y los errores de análisis. Los datos originales conservan otros ajustes. Se ocultan los atributos de contraseña del XML de preferencias, pero los argumentos y el Registro aún pueden incluir secretos.

```text
SystemInformation/Registry-GroupPolicy.csv
PolicyLink   Machine   11111111-2222-3333-4444-555555555555   Enabled=1

SystemInformation/GroupPolicy.csv
Script       Machine   11111111-2222-3333-4444-555555555555   Startup   example.cmd
```

Una entrada en el Registro sin el archivo correspondiente puede deberse a una recogida incompleta o a la actualización de la caché. Busque eventos de creación de procesos en ese equipo antes de afirmar que hubo ejecución.

Se admite texto UTF-8 y UTF-16. Se informa de archivos de más de 32 MiB y se rechaza XML con DTD. La vista del Registro cubre las claves activas. Para entradas eliminadas, utilice el lector general de subárboles.

```shell
juntei parse-registry read -f SOFTWARE --recover-deleted --key-regex 'Group Policy' -o keys.csv
```

## Más información { #further-details }

- [Microsoft Learn · Group Policy processing](https://learn.microsoft.com/en-us/windows-server/identity/ad-ds/manage/group-policy/group-policy-processing)
- [MS-GPOL · GPO list](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/78591ad0-0aac-40fe-befd-5249191f9b66) · [GPT.ini](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpol/59bb540a-64f4-4c52-9c55-5ca2fd2c0270)
- [MS-GPREG · Registry.pol](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpreg/5c092c22-bf6b-4e7f-b180-b20743d368f5) · [MS-GPSB · GptTmpl.inf](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpsb/fa15485d-ae9f-456e-a08f-81f2e5725a7e)
- [MS-GPSCR · Scripts](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gpscr/ff1fd13e-1e18-4160-9b50-0263e108e5e1) · [MS-GPPREF · XML](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-gppref/55d49337-d652-4268-95b2-cfdf21e99ca4)
- [Microsoft Learn · Group Policy Preferences history](https://learn.microsoft.com/en-us/troubleshoot/windows-server/group-policy/remove-this-item-if-it-is-no-longer-applied-option)
