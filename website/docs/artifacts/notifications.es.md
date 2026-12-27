# Notificaciones de Windows (wpndatabase.db) { #windows-notifications-wpndatabasedb }

## Qué registra la base de datos { #what-the-database-records }

Las aplicaciones usan la plataforma de notificaciones push de Windows para mostrar notificaciones del sistema
(toasts), actualizar sus iconos y distintivos del menú Inicio y recibir notificaciones push sin procesar. El
servicio de usuario de notificaciones push de Windows (`WpnUserService_<id>`) de cada usuario las guarda en una
base de datos SQLite, `wpndatabase.db`, dentro del perfil del usuario:

- `Notification`: una fila por cada notificación que conserva Windows, con su tipo (`toast`, `tile`, `badge` o
  `raw`; `toastCondensed` marca una notificación del sistema reducida a un marcador de posición), la carga útil XML
  que proporcionó la aplicación (el título y el texto que mostró la notificación, su argumento de inicio, sus
  imágenes y sus botones), la etiqueta y el grupo de la aplicación, cuándo llegó y cuándo caduca;
- `NotificationHandler`: una fila por cada aplicación registrada en la plataforma (su identificador de aplicación:
  un AppUserModelID, un nombre de familia de paquete con su aplicación o la ruta de un programa de escritorio), con
  su tipo y cuándo se creó y se modificó por última vez la fila;
- `HandlerSettings` y `HandlerAssets`: la configuración y los recursos de notificación de cada aplicación;
- `NotificationData`: valores que una aplicación vinculó a una notificación del sistema, como el valor y el título
  de una barra de progreso;
- `WNSPushChannel`: los canales push en la nube que abrieron las aplicaciones con los Servicios de notificaciones
  push de Windows (WNS), con su URI y sus horas;
- `TimedNotification` (Windows 11) y `TransientTable`: temporizadores y detalles de entrega, normalmente vacíos;
- `Metadata`: cuántas notificaciones de cada tipo conserva Windows por aplicación.

Una notificación permanece en la tabla hasta que caduca o hasta que la elimina el usuario, la aplicación o el
límite de la aplicación. En la máquina virtual del laboratorio, una notificación del sistema caducaba tres días
después de llegar, salvo que la aplicación fijara otra hora; descartarla o eliminarla borraba su fila; y, a partir
de 20 notificaciones del sistema por aplicación (`toast:maxCount`), Windows sustituía las más antiguas por filas
`toastCondensed` que conservan el identificador, la etiqueta, el grupo y las horas, pero no la carga útil.
Sustituir una notificación del sistema por otra con la misma etiqueta y el mismo grupo borraba la fila antigua y
escribía una nueva con un identificador nuevo. Una notificación del sistema programada solo se escribía cuando
Windows la entregaba. Los iconos y los distintivos de las aplicaciones de escritorio no empaquetadas no se
almacenaban.

<span class="evidence-strength">Mejor conclusión:</span> Windows recibió la notificación de la aplicación a la hora
de llegada, con el texto y las acciones que le dio la aplicación. Su presencia no demuestra que el usuario la
viera, la leyera ni actuara en consecuencia, y el texto es el que escribió la aplicación.

## Ubicación y recopilación { #location-and-collection }

```text
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db-wal
C:\Users\<user>\AppData\Local\Microsoft\Windows\Notifications\wpndatabase.db-shm
```

La base de datos está en el modo de registro de escritura anticipada (WAL) de SQLite, y el servicio la mantiene
abierta mientras el usuario tiene la sesión iniciada. Sus cambios más recientes solo están en `wpndatabase.db-wal`
hasta que SQLite los copia al archivo de la base de datos, lo que de forma predeterminada ocurre cuando el registro
alcanza unas 1000 páginas: en la máquina virtual del laboratorio, todas las notificaciones del sistema de una sesión
de prueba seguían estando solo en el archivo `-wal`. Recopile siempre el archivo `-wal` que está junto a la base de
datos; el archivo `-shm` es solo un índice del registro. Las horas del sistema de archivos de los archivos abiertos
pueden ir por detrás de su contenido, así que no feche las notificaciones a partir de ellas. La entrada de directorio y
`auto-parse` leen cada `wpndatabase.db` a cualquier profundidad, junto con los archivos que la acompañan; utilice
`-f` para una sola base de datos.

Las primeras compilaciones de Windows 10 guardaban las notificaciones en otro archivo, `appdb.dat`, en la misma
carpeta. Juntei no lo lee.

## Precauciones para el analista { #analyst-cautions }

- `ArrivalTime` es cuándo almacenó Windows la notificación: en la máquina virtual del laboratorio quedó entre las
  horas registradas justo antes y justo después de la llamada de la aplicación. En una notificación del sistema
  programada es la hora de entrega.
- `ExpiryTime` es un plazo programado: el `ExpirationTime` de la aplicación o, en su defecto (en la máquina virtual
  del laboratorio), tres días después de la llegada. Una hora ya pasada en el momento de la recopilación significa
  que Windows todavía no había eliminado la fila.
- `BootTime` es el arranque en el que llegó la notificación (`BootId`, un FILETIME que coincidió con la hora de
  arranque que informó WMI en la máquina virtual del laboratorio). `ExpiresOnReboot` está establecido cuando la
  aplicación pidió que la notificación saliera del centro de notificaciones en el siguiente reinicio.
- El `HandlerCreatedTime` de un controlador es cuándo se registró la aplicación por primera vez en la plataforma
  (en la máquina virtual del laboratorio, la primera notificación del sistema de un identificador de aplicación
  nuevo), y `HandlerModifiedTime`, cuándo cambió su fila por última vez. Se escriben como texto en UTC. Un
  controlador sobrevive a sus notificaciones, por lo que puede demostrar que una aplicación envió notificaciones
  mucho después de que estas hayan desaparecido.
- El título, el cuerpo y las imágenes son lo que la aplicación puso en la carga útil. El identificador de
  aplicación lo elige el programa que mostró la notificación: cualquier programa puede mostrar notificaciones del
  sistema con el identificador de PowerShell o con uno inventado, como hacen los datos de prueba del laboratorio.
- `DisplayTimestamp` es una hora que la aplicación eligió mostrar, no cuándo llegó la notificación. Si no tiene zona
  horaria, se conserva tal como está escrita.
- Las filas `toastCondensed` no tienen texto. La notificación del sistema completa a la que sustituyeron puede
  sobrevivir como fila eliminada.
- Las notificaciones que eliminaron el usuario o la aplicación no están en la tabla. Las filas eliminadas que
  sobreviven en el espacio libre o en páginas anteriores del archivo `-wal` se recuperan con `Status` `Deleted`, una
  confianza y el lugar donde se encontraron. Su confianza suele ser `Low`; una forma que encaja con una fila pero no
  contiene ninguna hora válida lo indica en `Problems`. No se escriben las versiones anteriores de filas que siguen
  vigentes (con el mismo identificador y el mismo tipo).
- Microsoft no documenta las claves de `HandlerSettings`, que se conservan tal como están almacenadas. Una
  aplicación de escritorio nueva en la máquina virtual del laboratorio tenía `s:toast` y `s:banner` establecidos
  en 1.
- Los URI de los canales push llevan tokens de acceso al servicio en la nube de la aplicación. Trátelos como datos
  confidenciales.
- `DataVersion` se conserva tal como está almacenado. En la máquina virtual del laboratorio, Windows lo reescribió
  en todas las filas después de una notificación del sistema con datos vinculados.

## Análisis con Juntei { #parse-with-juntei }

```text
Usage: juntei parse-sqlite notifications <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows notification databases
                         (wpndatabase.db)
  -f, --file <FILE>      File path to one wpndatabase.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite notifications -d Users -o notifications.csv
juntei parse-sqlite notifications -f wpndatabase.db -t jsonl \
  | jq 'select(.RecordType == "Notification") | {ArrivalTime, AppID, Title, Body, Launch}'
```

CSV es el formato de archivo predeterminado. Con `-t csv`, `-t json` o `-t jsonl` y sin `-o`, los registros se
escriben en stdout. Sin ninguna de las dos opciones, solo se muestra un resumen. Añada `-C` para sobrescribir una
salida existente. La salida nunca se escribe sobre la base de datos ni sobre su archivo `-wal` o `-shm`, ni
siquiera con `-C`.

Juntei lee la base de datos sin SQLite y sin modificarla, aplicando los frames confirmados de su archivo `-wal`
como lo haría SQLite. Escribe un único archivo con una columna `RecordType`:

- `Notification`: un registro por cada fila de `Notification`, con el identificador de aplicación, el tipo y las
  horas de su controlador y sus valores de `NotificationData`;
- `Handler`: un registro por cada fila de `NotificationHandler`, también para las aplicaciones sin notificaciones,
  con cuántas notificaciones vigentes tiene y su configuración y sus recursos;
- `PushChannel` y `TimedNotification`: un registro por cada fila de esas tablas, con el identificador de aplicación
  del controlador;

y después las filas eliminadas recuperadas. Los controladores y los canales son pocos, y guardarlos en el mismo
archivo que las notificaciones reúne el contexto de cada aplicación en una sola tabla; filtre por `RecordType` para
separarlos. Las tablas y sus columnas se localizan por su nombre, por lo que se leen tanto el esquema de Windows 10
como el de Windows 11; las columnas que no interpreta conservan sus valores en `OtherColumns`.

La carga útil XML se lee sin su declaración de tipo de documento, con límites de tamaño, profundidad y número de
elementos. El título es el primer texto del primer enlace (binding) que tiene texto, y el cuerpo, el resto del
texto de ese enlace; un texto colocado como atribución se guarda aparte. Un icono repite su texto en un enlace por
cada tamaño, por lo que solo se lee el primero; se enumeran las plantillas de todos. Una carga útil mal formada
conserva lo que se leyó antes del daño, con una nota en `Problems`. Las notificaciones sin procesar llevan los
datos propios de la aplicación, que se conservan tal como están almacenados y no se leen como XML.

El resumen cuenta las bases de datos (y a cuántas se les aplicó un archivo `-wal`), los usuarios, las versiones de
esquema, las notificaciones por tipo, las aplicaciones con notificaciones, los controladores, los canales push,
las filas eliminadas recuperadas, el intervalo de horas de llegada, los registros sin ninguna hora y los problemas.
Una base de datos cuyo archivo `-wal` falta, no se puede leer o está dañado se notifica y se lee en la medida de lo
posible. Un archivo llamado `wpndatabase.db` que no es una base de datos de notificaciones se notifica y se omite;
las demás bases de datos se siguen leyendo.

## Campos de salida { #output-fields }

| Campo | Interpretación |
|---|---|
| `SourceFile` | La base de datos leída, relativa al directorio de entrada, o su nombre con `-f`. |
| `User`, `UserSource` | El usuario: la carpeta del perfil en la ruta de la base de datos (`ProfilePath`). Vacío para una base de datos fuera de una carpeta de perfil. |
| `RecordType` | `Notification`, `Handler`, `PushChannel` o `TimedNotification`. |
| `Status` | `Live` identifica filas actuales y `Deleted` filas eliminadas recuperadas. `Uncommitted` marca las filas de una transacción sin confirmar e `InvalidWAL`, las de una trama de registro no válida. Ambas categorías se conservan en la exportación y se excluyen del recuento de eliminaciones y de `super-timeline`. |
| `ArrivalTime`, `ExpiryTime` | Cuándo llegó la notificación y cuándo caduca (UTC). |
| `NotificationType` | `toast`, `tile`, `badge`, `raw` o `toastCondensed`, tal como está almacenado. |
| `AppID`, `HandlerType` | El identificador de aplicación y el tipo del controlador: `app:desktop` (un programa de escritorio o un identificador de aplicación que registró), `app:immersive` (una aplicación empaquetada) o `app:system` (un componente de Windows). |
| `Title`, `Body`, `Attribution` | El texto de la carga útil: la primera línea; las demás líneas, unidas por saltos de línea; el texto colocado como atribución. |
| `Launch`, `ActivationType`, `Scenario` | El argumento `launch` del elemento raíz (lo que abre o pasa a la aplicación un clic en la notificación), `activationType` y `scenario` (como `reminder`, `alarm` o `incomingCall`). |
| `Template` | La plantilla de cada enlace, unidas con `, `: `ToastGeneric` en la mayoría de las notificaciones del sistema y los tamaños de un icono, como `TileSmall, TileMedium, TileWide`. |
| `ImageSources` | El `src` de cada imagen, unidos con ` \| ` en CSV. |
| `Actions` | El `Content`, los `Args` (su `arguments`) y el `ActivationType` de cada botón o elemento de menú; `content (arguments)` unidos con ` \| ` en CSV. |
| `BadgeValue` | El `value` de un distintivo: un número o el nombre de un glifo. |
| `DisplayTimestamp` | El `displayTimestamp` de la carga útil en UTC, o tal como está escrito si no tiene zona horaria. |
| `Tag`, `Group` | La etiqueta y el grupo que dio la aplicación a la notificación, tal como están almacenados. Una notificación nueva con la misma etiqueta y el mismo grupo sustituye a la antigua. |
| `NotificationData` | Los valores vinculados a los `{placeholders}` de la carga útil, por clave. |
| `ExpiresOnReboot` | Si la notificación se elimina en el siguiente arranque. |
| `BootTime` | `BootId`: el inicio del arranque en el que llegó la notificación (UTC). |
| `HandlerCreatedTime`, `HandlerModifiedTime` | Cuándo se creó y se modificó por última vez la fila del controlador (UTC). En los registros de notificaciones y de canales describen el controlador del registro. |
| `NotificationCount` | En los registros de controladores: las notificaciones vigentes del controlador. |
| `HandlerSettings`, `HandlerAssets` | En los registros de controladores: las filas de `HandlerSettings` y `HandlerAssets` del controlador, por clave. |
| `WNSID`, `ParentID` | El `WNSId` del controlador (en las muestras, `NonImmersivePackage` para un programa de escritorio; `System` o un nombre de paquete para un componente de Windows; vacío para las aplicaciones empaquetadas) y `ParentId`. |
| `ChannelID`, `ChannelURI` | El identificador y el URI de un canal push. |
| `ChannelCreatedTime`, `ChannelExpiryTime` | Cuándo se abrió el canal push y cuándo caduca (UTC). |
| `URL` | El `Url` de una notificación programada. |
| `NotificationID`, `Order` | El `Id` de la notificación (que se conserva cuando Windows la condensa) y `Order`, la clave de la fila (una nueva por cada fila nueva). |
| `HandlerID` | El `RecordId` del controlador. |
| `ActivityID` | El GUID `ActivityId` de la notificación; vacío cuando es todo ceros. |
| `PayloadType`, `DataVersion` | Tal como están almacenados. |
| `TransientTable` | Las filas de `TransientTable` de la notificación, como objetos. |
| `Payload` | La carga útil tal como está almacenada: texto XML, texto UTF-16 con marca de orden de bytes decodificado o dígitos hexadecimales para otros bytes. |
| `OtherColumns` | Columnas de la fila que no se interpretan, con sus valores (por ejemplo, el `WNFEventName` y el `ContainerSid` de un controlador, el `DeviceVersion` de un canal push y el `TimerEventId` y el `WnfStateName` de una notificación programada). |
| `Confidence`, `RecoveredFrom`, `LostColumns` | En una fila recuperada: con qué seguridad se asocia a su tabla, dónde se encontró su registro (página, desplazamiento, espacio libre o un frame anterior del `-wal`) y las columnas cuyos valores se perdieron. |
| `Problems` | Valores que no se decodificaron, horas que no son horas, daños en la carga útil, controladores ausentes y otros daños. No lo suprima. |

`ArrivalTime`, `ExpiryTime`, `BootTime` y las horas de los canales push se almacenan como FILETIME y se escriben en
UTC con su precisión de 100 nanosegundos. Las horas de un controlador se almacenan como texto que SQLite escribe en
UTC (`YYYY-MM-DD HH:MM:SS`). Cero significa no establecido y produce un campo vacío. Un valor que no es una hora se
omite de su campo y se nombra en `Problems`.

JSON y JSONL tienen los mismos campos en el mismo orden con valores tipados: los números siguen siendo números,
`ExpiresOnReboot` es `true` o `false` y los valores ausentes son `null`. `ImageSources`, `Actions`,
`TransientTable` y `LostColumns` son listas, y `NotificationData`, `HandlerSettings`, `HandlerAssets` y
`OtherColumns`, objetos cuyas claves se conservan tal como están almacenadas.

## Comportamiento en la línea de tiempo { #timeline-behavior }

`auto-parse` guarda los registros como `Communication/Notifications.csv` (o `.json`/`.jsonl`) y los añade a la
línea de tiempo combinada de `-j`. `super-timeline` genera un evento por cada hora establecida:

| Registro | Campo | Evento |
|---|---|---|
| `Notification` | `ArrivalTime` | `Windows notification arrived (<type>)` |
| `Notification` | `ExpiryTime` | `Windows notification expiration (<type>, scheduled removal)` |
| `Handler` | `HandlerCreatedTime` | `Windows notification handler created (app registered for notifications)` |
| `Handler` | `HandlerModifiedTime` | `Windows notification handler last modified` (solo cuando difiere de la creación) |
| `PushChannel` | `ChannelCreatedTime` | `Windows push notification channel created` |
| `PushChannel` | `ChannelExpiryTime` | `Windows push notification channel expiration (scheduled)` |

`<type>` es el tipo de notificación. La llegada es `recorded_activity`; la creación y el último cambio del
controlador y la creación del canal, `activity_metadata`; los vencimientos, `configuration_metadata`, horas programadas que no describen nada
que haya ocurrido. La ruta del evento es el identificador de aplicación. Las horas de un controlador aparecen una
sola vez, en su propio registro, no en cada notificación. `BootTime` y `DisplayTimestamp` no generan eventos. Un
registro sin ninguna hora permanece en la salida analizada y se cuenta como sin hora.

## Estrategia de investigación { #investigation-strategy }

1. Enumere los registros `Handler`: qué aplicaciones estaban registradas para recibir notificaciones y desde
   cuándo. Un programa de escritorio inesperado o un identificador de aplicación que parece inventado merece un
   examen más detenido.
2. Lea los registros `Notification` por `ArrivalTime`: vistas previas de chats y correos, alertas de productos de
   seguridad, notificaciones del navegador, recordatorios y los argumentos de inicio que abrirían las
   notificaciones del sistema.
3. Revise las filas con `Status` `Deleted` en busca de notificaciones eliminadas desde entonces, y las filas
   `toastCondensed` en busca de aplicaciones que enviaron muchas notificaciones del sistema.
4. Compare `ExpiryTime` con la hora de recopilación: la tabla solo contiene las notificaciones que todavía no
   habían caducado ni se habían eliminado, y solo las más recientes de cada aplicación.
5. Corrobore con los datos propios de las aplicaciones, la tabla de notificaciones push de [SRUM](srum.md), los
   registros de eventos y [Prefetch](prefetch.md) para los programas que nombra `AppID`.

## Versiones probadas { #tested-versions }

Las pruebas usan la base de datos pública de Windows 10 de Plaso (versión de esquema 7) y bases de datos creadas
para ellas. Dos reproducen las filas que Windows 11, compilación 26300 (versión de esquema 8), almacenó en una
máquina virtual del laboratorio para notificaciones del sistema inventadas, mostradas desde PowerShell con tres
identificadores de aplicación: una con los cambios todavía en el archivo `-wal` y otra después de condensaciones,
eliminaciones y un punto de control. Las bases de datos sintéticas contienen todos los tipos de notificación,
valores atípicos y cargas útiles dañadas, una transacción revertida, una tabla mínima y la base de datos de otro
programa; las pruebas también dañan páginas, truncan archivos y rompen registros. Los resultados se contrastaron
con una lectura independiente con el módulo `sqlite3` de Python y ElementTree, con cada estado confirmado de cada
archivo `-wal` y con los valores de prueba de Plaso, y en la máquina virtual del laboratorio con las horas en que se
mostraron las notificaciones del sistema y con la hora de arranque.

## Más información { #further-details }

- [Microsoft — esquemas de iconos, notificaciones del sistema y distintivos](https://learn.microsoft.com/en-us/uwp/schemas/tiles/tiles-xml-schema-portal)
- [Microsoft — esquema de notificaciones del sistema](https://learn.microsoft.com/en-us/uwp/schemas/tiles/toastschema/schema-root)
- [Microsoft — esquema del contenido de las notificaciones de aplicaciones](https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/app-notifications-schema)
- [Microsoft — barra de progreso y enlace de datos en las notificaciones del sistema](https://learn.microsoft.com/en-us/windows/apps/design/shell/tiles-and-notifications/toast-progress-bar)
- [Microsoft — ToastNotification.ExpirationTime](https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotification.expirationtime)
- [Microsoft — información general sobre los Servicios de notificaciones push de Windows (WNS)](https://learn.microsoft.com/en-us/windows/apps/design/shell/tiles-and-notifications/windows-push-notification-services--wns--overview)
- [SQLite — registro de escritura anticipada](https://www.sqlite.org/wal.html)
- [Plaso — analizador de notificaciones push de Windows](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_push_notification.py)
- [Velociraptor — definición del servicio de notificaciones de SQLiteHunter](https://github.com/Velocidex/SQLiteHunter/blob/master/definitions/Windows_Notification_Service.yaml)
- [Velociraptor — Windows.Forensics.NotificationsDatabase](https://github.com/Velocidex/velociraptor-docs/blob/master/content/exchange/artifacts/Windows.Forensics.NotificationsDatabase.yaml)
