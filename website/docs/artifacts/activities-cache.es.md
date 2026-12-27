# Escala de tiempo de Windows (ActivitiesCache.db) { #windows-timeline-activitiescachedb }

## Qué registra la base de datos { #what-the-database-records }

Windows 10, versión 1803, añadió la Escala de tiempo (Timeline), el historial de actividad que la Vista de tareas
mostraba bajo las ventanas abiertas. El servicio de usuario de la plataforma de dispositivos conectados
(`CDPUserSvc`) registra «actividades» en una base de datos SQLite, `ActivitiesCache.db`, una por cada cuenta que
inicia sesión en el equipo:

- una aplicación, un archivo o una página web abiertos (`ActivityType` 5, `Open`), con la ruta y el URI de
  contenido del documento cuando la aplicación los notifica;
- una aplicación en uso, en primer plano (`ActivityType` 6, `AppInUse`), con su inicio, su fin y los segundos en
  que el usuario estuvo activo en ella;
- una copia o un pegado (`ActivityType` 16, `CopyPaste`) y, con el portapapeles en la nube, el propio texto copiado
  (`ActivityType` 10, `Clipboard`);
- configuraciones de Windows que guarda allí (`ActivityType` 11, `Settings`), como la luz nocturna, el lápiz y la
  configuración rápida, en una carga útil binaria.

La tabla `Activity` contiene las actividades. `ActivityOperation` contiene los cambios en cola para subirlos a la
nube de la cuenta: una fila por cada inserción, actualización o eliminación en cola. `Activity_PackageId` enumera
los nombres de aplicación por los que se puede encontrar cada actividad.

Con «Enviar mi historial de actividad a Microsoft» activado, las actividades se subían a la nube y las de los demás
dispositivos de la cuenta llegaban a esta base de datos. Microsoft dejó de subir las nuevas actividades de las
cuentas Microsoft en julio de 2021; las cuentas profesionales o educativas siguieron sincronizándose. Windows 11 no
tiene vista de Escala de tiempo, y su actualización de enero de 2024 (KB5034204) eliminó la opción de enviar el
historial de actividad de Windows 11 22H2 y 23H2. Windows 11 sigue escribiendo la base de datos, con registros
menos numerosos y de vida más corta.

<span class="evidence-strength">Mejor conclusión:</span> el historial de actividad de la cuenta registró la
actividad, con la aplicación, el documento y las horas registrados. Una actividad sincronizada desde otro
dispositivo de la misma cuenta también está en la base de datos: su mera presencia no demuestra que se ejecutara
nada en el equipo del que procede la base de datos.

## Ubicación y recopilación { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db-wal
C:\Users\<user>\AppData\Local\ConnectedDevicesPlatform\<account folder>\ActivitiesCache.db-shm
```

La carpeta de la cuenta nombra la cuenta: `L.<name>` para una cuenta local, `AAD.<identifier>` para una cuenta
profesional o educativa (Microsoft Entra ID) y un identificador para una cuenta Microsoft. Un perfil puede contener
varias.

La base de datos está en el modo de registro de escritura anticipada (WAL) de SQLite, y el servicio la mantiene
abierta mientras el usuario tiene la sesión iniciada. Sus cambios más recientes solo están en
`ActivitiesCache.db-wal` hasta que SQLite los copia al archivo de la base de datos, y en Windows 11 el propio
archivo puede ser una única página vacía, con todas las tablas en el archivo `-wal`. Recopile siempre el archivo
`-wal` que está junto a la base de datos; el archivo `-shm` es solo un índice del WAL y no se necesita para leerlo.
La entrada de directorio y `auto-parse` leen cada `ActivitiesCache.db` a cualquier profundidad, junto con los
archivos que la acompañan; utilice `-f` para una sola base de datos.

## Precauciones para el analista { #analyst-cautions }

- Una actividad sincronizada puede proceder de otro dispositivo de la cuenta. `PlatformDeviceID` identifica el
  dispositivo que registró una actividad: en un equipo que nunca se sincronizó, todas las actividades llevan el
  mismo valor. Una hora `CreatedInCloud` establecida significa que el registro pasó por la nube de la cuenta.
  `IsLocalOnly` 1 marca una actividad que se mantuvo en este dispositivo y nunca se subió.
- El `StartTime` de una actividad `Open` es cuándo la aplicación notificó la actividad, normalmente cuando se abrió
  el archivo o la página. El `EndTime` de una actividad `AppInUse` cierra un periodo en primer plano que puede
  incluir pausas breves (el `MergedGap` de la carga útil, 600 segundos en las muestras). `ActiveDurationSeconds`
  cuenta los segundos en que el usuario estuvo activo en ella y puede ser menor que `EndTime` menos `StartTime`.
- `LastModifiedTime` y `LastModifiedOnClient` indican cuándo cambió el registro por última vez el servicio y cuándo
  se cambió por última vez en el dispositivo que lo registró. Una actividad de uso se actualiza mientras dura, por
  lo que estas horas están cerca de su fin, no de su inicio.
- `ExpirationTime` es cuándo elimina Windows el registro. Suele ser posterior a las demás horas: 30 días después de
  la actividad para los archivos abiertos y las aplicaciones en uso, 7 días para las copias y los pegados, años
  para las configuraciones en las muestras. Los registros caducados se eliminan, por lo que los archivos abiertos y
  las aplicaciones en uso abarcan aproximadamente los últimos 30 días.
- El shell registra cada programa iniciado y en uso. Los archivos y las páginas abiertos solo aparecen en las
  aplicaciones que los notifican, como el Bloc de notas, Office y el Edge heredado.
- Las actividades `Clipboard` contienen texto copiado, que puede ser una contraseña u otros datos confidenciales.
- `App` es el identificador de la aplicación tal como se registró. Una ruta que empieza por el GUID de una carpeta
  conocida (`{1AC14E77-…}\notepad.exe`) se resuelve en `AppPath` a la ubicación predeterminada de esa carpeta
  (`%windir%\system32\notepad.exe`); la carpeta real puede ser otra.
- `ActivityStatus` 3 y un `OperationType` 3 (`Deleted`) pendiente registran una eliminación que todavía no se había
  completado.
- El archivo `-wal` conserva versiones anteriores de las páginas. Las filas eliminadas de `Activity` y
  `ActivityOperation` que sobreviven allí o en el espacio libre se recuperan con `Status` `Deleted`, una confianza
  y el lugar donde se encontraron. No se escriben las versiones anteriores de actividades que siguen en la tabla
  (un periodo de uso antes de alargarse). La confianza de la recuperación suele ser `Low`, porque las columnas GUID
  contienen bytes, algo que SQLite no espera en una columna declarada como `GUID`.

## Análisis con Juntei { #parse-with-juntei }

```text
Usage: juntei parse-sqlite activities-cache <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows Timeline databases
                         (ActivitiesCache.db)
  -f, --file <FILE>      File path to one ActivitiesCache.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite activities-cache -d Users -o timeline-activities.csv
juntei parse-sqlite activities-cache -f ActivitiesCache.db -t jsonl \
  | jq 'select(.ActivityTypeName == "Open") | {StartTime, App, DisplayText, Description}'
```

CSV es el formato de archivo predeterminado. Con `-t csv`, `-t json` o `-t jsonl` y sin `-o`, los registros se
escriben en stdout. Sin ninguna de las dos opciones, solo se muestra un resumen. Añada `-C` para sobrescribir una
salida existente. La salida nunca se escribe sobre la base de datos ni sobre su archivo `-wal` o `-shm`, ni
siquiera con `-C`.

Juntei lee la base de datos sin SQLite y sin modificarla, aplicando los frames confirmados de su archivo `-wal`
como lo haría SQLite. Escribe un registro por cada fila de `Activity` y por cada fila de `ActivityOperation`, con
las filas de `Activity_PackageId` de la misma actividad, y después las filas eliminadas recuperadas. Las tablas y
sus columnas se localizan por su nombre, por lo que se leen tanto los esquemas antiguos de Windows 10, con menos
columnas, como los más recientes, con más; las columnas que no interpreta conservan sus valores en `OtherColumns`.

El resumen cuenta las bases de datos (y a cuántas se les aplicó un archivo `-wal`), las cuentas, las actividades,
las operaciones pendientes y las filas eliminadas recuperadas, las actividades por tipo, las actividades solo
locales, las creadas en la nube, los identificadores de dispositivo, el intervalo de horas de inicio, los registros
sin ninguna hora y los problemas. Una base de datos cuyo archivo `-wal` falta, no se puede leer o está dañado se
notifica y se lee en la medida de lo posible. Un archivo llamado `ActivitiesCache.db` que no es una base de datos
de la Escala de tiempo se notifica y se omite; las demás bases de datos se siguen leyendo.

## Campos de salida { #output-fields }

| Campo | Interpretación |
|---|---|
| `SourceFile` | La base de datos leída, relativa al directorio de entrada, o su nombre con `-f`. |
| `User`, `UserSource` | El usuario: la carpeta del perfil en la ruta de la base de datos (`ProfilePath`) o, en su defecto, el nombre de una carpeta de cuenta `L.<name>` (`AccountFolder`). |
| `AccountFolder` | La carpeta de `ConnectedDevicesPlatform` que contiene la base de datos: `L.<name>`, `AAD.<identifier>` o un identificador de cuenta Microsoft. |
| `RecordType` | `Activity` o `ActivityOperation` (un cambio en cola para subirlo). |
| `Status` | `Live` identifica filas actuales y `Deleted` filas eliminadas recuperadas. `Uncommitted` marca las filas de una transacción sin confirmar e `InvalidWAL`, las de una trama de registro no válida. Ambas categorías se conservan en la exportación y se excluyen del recuento de eliminaciones y de `super-timeline`. |
| `StartTime`, `EndTime` | Cuándo empezó y terminó la actividad (UTC). `EndTime` está vacío cuando no está establecido. |
| `ActiveDurationSeconds` | El `activeDurationSeconds` de la carga útil: los segundos en que el usuario estuvo activo en una aplicación en uso. |
| `ActivityType`, `ActivityTypeName` | El número de tipo y, cuando se conoce, su nombre: 5 `Open`, 6 `AppInUse`, 10 `Clipboard`, 11 `Settings`, 16 `CopyPaste`. Los demás números no tienen nombre. |
| `App`, `AppPlatform` | La aplicación tomada de `AppId`: la primera entrada no vacía por plataforma (`packageId`, `x_exe_path`, `windows_win32`, `windows_universal`, `alternateId` y después cualquier otra), y esa plataforma. |
| `AppPath` | `App`, con un GUID de carpeta conocida inicial resuelto a la ruta predeterminada de la carpeta; una ruta completa, tal cual; vacío para un nombre de aplicación como `Microsoft.Windows.Explorer`. |
| `AppDisplayName`, `DisplayText`, `Description`, `ContentURI` | `appDisplayName`, `displayText`, `description` (a menudo la ruta del documento) y `contentUri` (el archivo o la página, con los identificadores de volumen y de objeto en el caso de un archivo) de la carga útil. |
| `PayloadType`, `UserTimezone` | El `type` de la carga útil (`UserEngaged` para una aplicación en uso) y `userTimezone`, la zona horaria configurada cuando se registró. |
| `ClipboardText` | El texto de `ClipboardPayload`, decodificado de base64. |
| `Group`, `Tag` | `Group` (`Copy` o `Paste` para una copia o un pegado) y `Tag`, tal como están almacenados. |
| `ActivityStatus`, `ActivityStatusName` | 1 `Active`, 2 `Updated`, 3 `Deleted`, 4 `Ignored`. |
| `OperationType`, `OperationTypeName` | En una operación pendiente, con los mismos nombres: qué hace la subida. |
| `OperationOrder` | La posición de una operación pendiente en la cola de subida. SQLite reutiliza los números cuando la cola se vacía. |
| `IsLocalOnly` | 1 para una actividad que solo se mantiene en este dispositivo. |
| `CreatedInCloud` | Cuándo creó el registro el servicio en la nube (UTC); vacío para uno que nunca pasó por él. |
| `PlatformDeviceID` | El identificador del dispositivo que registró la actividad. |
| `LastModifiedTime` | Cuándo cambió el servicio el registro por última vez (UTC). |
| `LastModifiedOnClient`, `OriginalLastModifiedOnClient` | Cuándo se cambió el registro por última vez en el dispositivo que lo registró, y la hora anterior de ese tipo que se conserva con él (UTC). |
| `ExpirationTime`, `LocalExpirationTime` | Cuándo elimina Windows el registro, en todas partes y solo en este dispositivo (UTC). |
| `CreatedTime`, `OperationExpirationTime` | Cuándo se puso en cola una operación pendiente y cuándo caduca (UTC). |
| `ID` | El identificador de la actividad, un GUID leído tal como lo almacena Windows (los tres primeros grupos en little-endian). Las herramientas que imprimen los bytes en el orden del archivo muestran esos grupos invertidos. |
| `ParentActivityID` | La actividad a la que pertenece esta, como el periodo de uso de una copia; vacío si no hay ninguna. |
| `AppActivityID`, `GroupAppActivityID`, `MatchID`, `EnterpriseID` | Identificadores que la aplicación o el servicio dieron a la actividad, tal como están almacenados. |
| `PackageID-Hash` | `PackageIdHash`, un hash de la identidad de la aplicación. |
| `Priority`, `ETag`, `UserActionState`, `IsRead` | Tal como están almacenados. `ETag` crece con cada cambio en la base de datos: los huecos indican filas cambiadas o eliminadas desde entonces. |
| `AppID` | El JSON de `AppId` tal como está almacenado. |
| `PackageIDs` | Las filas de `Activity_PackageId` de la actividad, como `platform: name`, unidas con ` \| ` en CSV. |
| `Payload`, `ClipboardPayload`, `OriginalPayload` | Las cargas útiles tal como están almacenadas (JSON, o el texto base64 de una actividad de configuración). |
| `OtherColumns` | Columnas de la fila que no se interpretan, con sus valores (por ejemplo, `DdsDeviceId`, `CorrelationVector`, `ThrottleReleaseTime`). |
| `Confidence`, `RecoveredFrom`, `LostColumns` | En una fila recuperada: con qué seguridad se asocia a su tabla, dónde se encontró su registro (página, desplazamiento, espacio libre o un frame anterior del `-wal`) y las columnas cuyos valores se perdieron. |
| `Problems` | Valores que no se decodificaron, horas que no son horas y daños. No lo suprima. |

Las horas se escriben tal como están almacenadas: segundos Unix, en UTC. Cero significa no establecido y produce un
campo vacío. Un valor que no es una hora (negativo, o demasiado grande para ser segundos) se omite de su campo y se
nombra en `Problems`.

JSON y JSONL tienen los mismos campos en el mismo orden con valores tipados: los números siguen siendo números y
los valores ausentes son `null`. `PackageIDs` es una lista de objetos con `Platform`, `PackageName` y
`ExpirationTime`; `OtherColumns`, un objeto, y `LostColumns`, una lista.

## Comportamiento en la línea de tiempo { #timeline-behavior }

`auto-parse` guarda los registros como `ProcessExecution/ActivitiesCache.csv` (o `.json`/`.jsonl`) y los añade a la
línea de tiempo combinada de `-j`. `super-timeline` genera un evento por cada hora establecida:

| Campo | Evento |
|---|---|
| `StartTime` | `Windows Timeline activity start (<type>)` |
| `EndTime` | `Windows Timeline activity end (<type>)` |
| `LastModifiedTime` | `Windows Timeline activity last modified` |
| `LastModifiedOnClient` | `Windows Timeline activity last modified on the client device` |
| `OriginalLastModifiedOnClient` | `Windows Timeline activity originally last modified on the client device` |
| `CreatedInCloud` | `Windows Timeline activity created in the cloud` |
| `ExpirationTime`, `LocalExpirationTime` | `Windows Timeline activity expiration (scheduled removal)`, `… local expiration (scheduled removal)` |
| `CreatedTime` | `Windows Timeline pending operation created` |
| `OperationExpirationTime` | `Windows Timeline pending operation expiration (scheduled removal)` |

`<type>` es el nombre del tipo o `type <number>`. Las horas de actividad de una operación pendiente se etiquetan
como `Windows Timeline pending operation: activity start (<type>)`, etc. El inicio y el fin son
`recorded_activity`; las horas de modificación y de la nube, `activity_metadata`; los vencimientos,
`configuration_metadata`, horas programadas que no describen nada que haya ocurrido. La ruta del evento es el URI
de contenido o, si no lo hay, la aplicación. Un registro sin ninguna hora permanece en la salida analizada y se
cuenta como sin hora.

## Estrategia de investigación { #investigation-strategy }

1. Compruebe primero `AccountFolder` y `PlatformDeviceID`: cuente los identificadores de dispositivo y aparte las
   actividades de otros dispositivos y las que tienen `CreatedInCloud` antes de leer el resto como actividad en
   este equipo.
2. Filtre `ActivityTypeName` por `Open` y lea `Description` y `ContentURI` para conocer los archivos abiertos, con
   la aplicación en `App` o `AppPath`.
3. Use los periodos `AppInUse`, `ActiveDurationSeconds` y su `EndTime` para ver cuánto tiempo se usó un programa, y
   después asocie el `ParentActivityID` de las actividades `CopyPaste` al periodo al que pertenecen.
4. Revise las filas con `Status` `Deleted` y con `ActivityStatusName` `Deleted`: actividades eliminadas de la
   Escala de tiempo o por el servicio.
5. Corrobore con [Prefetch](prefetch.md), [UserAssist](userassist.md), [Jump Lists](jump-lists.md), [LNK](lnk.md) y
   `$MFT`. Los identificadores de volumen y de objeto del URI de contenido pueden compararse con los
   identificadores de objeto que registran los archivos LNK.

## Versiones probadas { #tested-versions }

Las pruebas usan bases de datos públicas del DFIR Artifact Museum, con resultados leídos de forma independiente por
el módulo `sqlite3` de Python, dissect.database y Plaso:

- Windows 10 (versión de esquema 29) con todo en el archivo de la base de datos, y Windows 10 (versión de
  esquema 28) con la mayoría de las actividades en el archivo `-wal`.
- Windows 11 (versión de esquema 29), cuyo archivo de base de datos es una página vacía y cuyas tablas están todas
  en el archivo `-wal`.
- Bases de datos sintéticas: el esquema de Windows 10 1803, operaciones pendientes, texto del portapapeles,
  actividades y operaciones eliminadas, columnas y tipos desconocidos, y archivos dañados, ausentes y ajenos.

## Más información { #further-details }

- [Microsoft — Historial de actividad de Windows y privacidad](https://support.microsoft.com/en-us/windows/windows-activity-history-and-your-privacy-2b279964-44ec-8c2f-e0c2-6779b07d2cbd)
- [Microsoft — KNOWNFOLDERID](https://learn.microsoft.com/en-us/windows/win32/shell/knownfolderid)
- [SQLite — registro de escritura anticipada](https://www.sqlite.org/wal.html)
- [Plaso — analizador de la Escala de tiempo de Windows](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_timeline.py)
- [Velociraptor — definición de ActivitiesCache de SQLiteHunter](https://github.com/Velocidex/SQLiteHunter/blob/master/definitions/Windows_ActivitiesCache.yaml)
- [artifacts-kb — base de datos ActivitiesCache](https://artifacts-kb.readthedocs.io/en/latest/sources/windows/ActivitiesCacheDatabase.html)
- [Salt4n6 — artefactos forenses de la Escala de tiempo de Windows 10](https://salt4n6.com/2018/05/03/windows-10-timeline-forensic-artefacts/)
- [kacos2000 — WindowsTimeline](https://github.com/kacos2000/WindowsTimeline)
