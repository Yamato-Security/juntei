# Súper línea de tiempo { #super-timeline }

`super-timeline` convierte los artefactos analizados en eventos con un esquema común. La salida **no se ordena de forma predeterminada**: sigue el orden en que se descubrieron los archivos de entrada y el orden de proyección de cada analizador, con independencia del orden en que terminen los hilos de trabajo. Añada `--sort` para obtener un orden cronológico y consolidar los duplicados. Un registro de Prefetch puede contener varias horas de ejecución; un registro de la MFT puede contener ocho o más marcas de tiempo de archivo. Cada una se convierte en un evento con su propia etiqueta. Así resulta más fácil comparar evidencias de distintas fuentes sin perder lo que significa realmente cada marca de tiempo.

Comience por los resultados de [`auto-parse`](auto-parse.md), no por el directorio de evidencias original:

```bash
juntei auto-parse -d evidence/ -o parsed/
juntei super-timeline -d parsed/ -o SuperTimeline.csv
```

Conserve los archivos analizados, los manifiestos y las evidencias originales. La línea de tiempo es una proyección para el análisis; no sustituye a esos registros ni crea un archivo de almacenamiento nativo de Plaso.

## Uso { #usage }

```bash
# Native CSV (default)
juntei super-timeline -d parsed/ -o SuperTimeline.csv

# Chronological CSV with duplicate consolidation
juntei super-timeline -d parsed/ -o SortedTimeline.csv --sort

# Native JSON Lines
juntei super-timeline -d parsed/ -o SuperTimeline.jsonl -t jsonl

# Combine native records and an existing Hayabusa JSONL timeline
juntei super-timeline -f NativeRecords.jsonl --hayabusa Hayabusa.jsonl \
  -o SuperTimeline.jsonl -t jsonl

# Timesketch import profile; also available with CSV
juntei super-timeline -d parsed/ -o Timesketch.jsonl -t jsonl --profile timesketch

# Default: compact rows, gzip output (SuperTimeline.csv.gz)
juntei super-timeline -d parsed/ -o SuperTimeline.csv.gz

# Full detail, plain CSV
juntei super-timeline -d parsed/ -o FullTimeline.csv --full --no-compression

# One row for a record's events at the same time, listing every meaning
juntei super-timeline -d parsed/ -o SuperTimeline.csv --merge-times

# One standalone CSV needs an artifact identifier and, if unavailable, a computer name
juntei super-timeline -f MFT.csv --input-artifact mft --computer HOST01 \
  -o Host01Timeline.csv

# Reduce the time range, memory used by sorting, or number of workers
juntei super-timeline -d parsed/ -o IncidentTimeline.jsonl -t jsonl \
  --timeline-start "2026-10-20T06:00:00Z" --timeline-end "2026-10-20T14:00:00Z" \
  --sort --memory-limit 64 -T 4 --temp-dir scratch/
```

`--hayabusa FILE` puede repetirse o usarse por sí solo. Importa las marcas de tiempo de eventos y alertas existentes y el contexto de las reglas sin ejecutar Hayabusa. Se admiten los eventos informativos cuyo `Details` es una cadena. `--artifact mft,prefetch` limita la proyección a los identificadores de artefacto seleccionados. Los límites temporales son inclusivos y requieren un desplazamiento UTC explícito o `Z`.

### Elección de la entrada { #choosing-an-input }

| Entrada | Cómo se identifica |
|---|---|
| `-d DIR` | `manifest.json` proporciona las tareas primarias completadas correctamente, los ID de artefacto, los equipos y los archivos de salida exactos. Las tareas secundarias de `auto-parse -j` se excluyen para no importar ambas copias. Las filas de tareas WMI principales con estado `partial` también cuentan como registros sin marca de tiempo. |
| `-f FILE` | El JSON/JSONL nativo usa los campos `Artifact` y `Comp` incrustados. Las exportaciones sin etiquetar necesitan `--input-artifact`; un CSV independiente siempre lo requiere. |
| `--computer NAME` | Valor de reserva cuando el registro de entrada no tiene nombre de equipo; si no se indica, un equipo desconocido figura explícitamente como `Unknown`. |
| `--hayabusa FILE` | JSONL con las marcas de tiempo de Hayabusa, los metadatos de las reglas, el equipo y, cuando existe, `EvtxFile`. |

Los manifiestos actuales permiten reubicar el directorio de resultados del análisis: las rutas de salida absolutas registradas se resuelven dentro del nuevo directorio. Las entradas deben permanecer dentro de él, incluidos los destinos de los enlaces simbólicos. Se admiten los directorios heredados por artefacto de Amcache, SRUM y Jump Lists; los directorios de categoría necesitan `OutputFiles` explícitos.

Se admiten los manifiestos actuales con rutas relativas a la salida y las exportaciones de varias tablas aplanadas. El comando reconoce todos los artefactos que programa el análisis automático, incluidas las tablas más recientes de navegadores, WebCache, Outlook y UAL.

Cuando un manifiesto identifica una imagen VHDX o E01, las referencias de origen incluyen la imagen y la ruta interna, y el nombre de la imagen se conserva en el contexto del evento. No se necesita el espacio temporal de preparación para leer los resultados analizados.

El origen sin procesar se toma del registro o de un comando del manifiesto que no sea ambiguo. Con `-d`, las referencias al origen sin procesar son relativas al directorio de evidencias, y `Details.ParsedFile` es relativo al directorio de resultados del análisis. Las tablas CSV de SRUM se asignan a una base de datos solo cuando el host tiene un único SRUDB.dat recopilado que pueda identificarse sin ambigüedad. De lo contrario, `SourceFile` apunta al archivo analizado y `Details.RawSourceAvailable` es `false`.

Una entrada independiente se referencia por su nombre de archivo. Las entradas con el mismo nombre de archivo usan referencias `./Inputs/<ID>/<filename>` distintas. Las rutas absolutas de origen sin procesar situadas fuera de las raíces de evidencias conocidas usan identificadores `./Sources/<ID>/<filename>`. Estas referencias opacas mantienen la distinción entre orígenes sin exportar los nombres de directorio absolutos del analista; para identificar el origen real, consulte el registro nativo mediante `ParsedFile` y `InputRecord`. Las rutas registradas en la evidencia, como las rutas de ejecutables de Windows, no se modifican.

Las entradas actuales de Juntei usan etiquetas abreviadas como `Comp`, `Filename`, `Args` y `Attr`. El CSV de la MFT también acepta los encabezados actuales `File`, `SN`, `ParentEntryNum`, `ParentSN`, `Type`, `USN`, `LogfileSN` y `HasADS`, y mantiene intactas las generaciones de números de secuencia y las distinciones DOS/ADS. Se siguen aceptando las etiquetas exportadas más antiguas, y `SourceField` conserva la grafía de la entrada real. La entrada de Hayabusa conserva su propio campo `Computer`. Los metadatos del sector de arranque y de los descriptores de seguridad sin marcas de tiempo de eventos permanecen en los resultados analizados originales; no crean eventos en la línea de tiempo.

## Campos comunes de los eventos { #common-event-fields }

| Campo | Significado |
|---|---|
| `Timestamp` | Hora UTC en formato RFC 3339, escrita con nueve dígitos fraccionarios para que el orden sea coherente. Los ceros de relleno no añaden precisión. |
| `Comp` | Equipo asociado al registro de entrada. |
| `Artifact` | Identificador estable del artefacto, como `mft`, `prefetch`, `srum` o `hayabusa`. |
| `TimestampType` | Descripción del significado de la marca de tiempo, como `MFT SI Data modified`. |
| `User` | Cuenta o SID registrados, cuando el adaptador dispone de ellos; puede estar vacío. |
| `Path` | Archivo, clave del Registro u otro objeto afectado, según el artefacto. |
| `Message` | Descripción breve para un visor de líneas de tiempo. El perfil nativo lo deja vacío cuando solo repetiría `TimestampType: Path`; el perfil de Timesketch siempre lo rellena. |
| `SourceFile` | Referencia al origen sin procesar relativa a las evidencias, o un identificador de origen relativo cuando se desconoce su raíz; en los demás casos, el archivo analizado como alternativa, tal como se describe más arriba. |
| `SourceField` | Campo analizado exacto o ubicación anidada de la que procede la marca de tiempo. |
| `RecordID` | Identidad del registro, propia de cada artefacto. No es necesariamente un Record ID de EVTX. |
| `Details` | Contexto estructurado que incluye la marca de tiempo original, la precisión, la base horaria, el papel de la hora, el archivo analizado, el registro o la ubicación de entrada y los metadatos de recuperación o de reglas disponibles. Se omiten los valores que tienen su valor predeterminado, como se indica más abajo. |

En CSV, `Details` es una celda JSON entre comillas. En JSONL es un objeto. El perfil de Timesketch cambia `Timestamp`, `TimestampType` y `Message` por `datetime`, `timestamp_desc` y `message`, respectivamente, y mantiene los demás campos de procedencia. Esos son los [tres campos obligatorios para importar en Timesketch](https://timesketch.org/guides/user/import-from-json-csv/).

`Details` contiene deliberadamente un contexto seleccionado, no los datos binarios completos ni todos los campos del registro nativo. Las cadenas, matrices y objetos largos se acotan y se marcan con `ProjectionOmitted`. Para examinar el registro nativo completo, consulte `Details.ParsedFile`, `InputRecord` y, cuando existe, `Location`. En CSV, el número de registro cuenta los registros CSV posteriores al encabezado, no las líneas físicas dentro de celdas entre comillas. En JSONL es el número de línea; en JSON es el número de documento de nivel superior más una ubicación anidada.

La salida conjunta de `-j` y `super-timeline -d` agrupan registros idénticos de la misma ruta y
volumen dentro de una adquisición. Se conserva el registro actual o, en su ausencia, la copia
histórica más reciente. `AlsoInShadowCopies` enumera los demás orígenes y `DuplicateOf` señala el
origen conservado en las tablas individuales. Use `-f` con una tabla para ver todas sus filas.
`--include-collection-times` conserva las horas propias de cada archivo de acceso directo y lista de
accesos frecuentes aunque el contenido sea idéntico.

### Valores omitidos en `Details` { #values-left-out-of-details }

Para que la línea de tiempo ocupe poco, `Details` omite los valores que tienen su valor predeterminado o que repiten otra columna. Una clave ausente significa:

| Clave | Si no aparece |
|---|---|
| `Location` | Vacío. |
| `RawSourceAvailable` | `true`. |
| `TimeBasis` | `Explicit UTC offset`: el valor original tenía un desplazamiento UTC o `Z`. |
| `Image` | La imagen indicada al principio de `SourceFile`, antes de `!/`. |
| `OriginalTimestamp` | `Timestamp` con tantos dígitos fraccionarios como indique `TimePrecision`, terminado en `Z`. |
| MFT `EntryNum`, `SN` | Los números de entrada y de secuencia de `RecordID` (`MFT:<entry>:<sequence>`). |
| MFT `HasADS`, `uSecZeros`, `SI<FN`, `Copied` | `False`. |
| MFT `InUse` | `True`. |
| MFT `SI-Flags` | `None`. |

Estos valores predeterminados de la MFT se aplican al CSV de la MFT de Juntei, que siempre tiene esas columnas. Los registros JSON nativos de la MFT no tienen esos campos, por lo que sus eventos nunca los incluyen.

`TimePrecision` indica la unidad del último dígito registrado: `1s`, `100ms`, `10ms`, `1ms`, `100us`, `10us`, `1us`, `100ns`, `10ns` o `1ns`, o `day` para una fecha. Describe el valor registrado, no la resolución del reloj que lo escribió.

## Qué significan las marcas de tiempo { #what-the-times-mean }

Una marca de tiempo es una evidencia sobre un objeto registrado. Por sí sola, no prueba una ejecución ni un ataque. Los adaptadores mantienen deliberadamente estas distinciones:

| Artefactos | Interpretación en la línea de tiempo |
|---|---|
| MFT | Las horas de modificación, acceso, cambio de metadatos y creación de SI y de FN se mantienen separadas; cada atributo FN con nombre sigue siendo distinto. Con `--sort`, se consolidan los campos SI repetidos en las filas de nombres de archivo. En ambos modos se excluyen las horas del archivo base que comparten las filas de ADS. Los nombres recuperados del espacio residual (slack) de los registros FILE conservan sus propios eventos de FN recuperado. Un nombre corto 8.3 cuyas horas de FN coinciden todas con las de su nombre largo en el mismo directorio se escribe como `Details.ShortName` en los eventos del nombre largo, en lugar de generar eventos propios. Un nombre corto con alguna hora distinta conserva sus propios eventos, y lo mismo ocurre con cada nombre corto cuando el directorio contiene varios vínculos físicos (hard links) de la entrada con nombres cortos. |
| I30 | Metadatos de FN o del índice almacenados, con el contexto de espacio residual o de recuperación cuando está disponible. No son marcas de tiempo de la escritura en el índice del directorio. |
| Diario USN | Marca de tiempo del registro del diario y motivos de actualización. Un registro puede describir varios cambios; no registra necesariamente la hora exacta en que empezaron. |
| LogFile | Instantáneas almacenadas de marcas de tiempo en los datos de rehacer y deshacer (redo/undo), y metadatos de nombres de archivo. Rehacer y deshacer se mantienen separados. Los LSN y los desplazamientos dentro del archivo son identificadores y nunca se convierten en fechas. |
| Prefetch | Horas de ejecución registradas. Con `--sort`, se consolidan con la exportación de la línea de tiempo de Prefetch correspondiente. Los metadatos de creación de los volúmenes referenciados se etiquetan por separado. |
| Bases de datos SQLite de navegadores | Visitas registradas, metadatos de última visita de páginas recuperadas, inicio y fin de descargas, creación, acceso y caducidad de cookies, y primer y último uso del historial de formularios o sus registros de eliminación. El fin de una descarga no prueba por sí solo que esta se completara ni que se ejecutara nada; la caducidad de una cookie es un plazo configurado. El estado de recuperación, la confianza y el origen se conservan en el contexto. |
| WebCache de Internet Explorer y del Edge heredado | Acceso, creación y modificación, caducidad y sincronización de las entradas almacenadas, inicios de descarga, metadatos de cookies y acceso y limpieza de contenedores. Los datos de gestión interna de la caché no son automáticamente una evidencia de que un usuario abriera una página. |
| Archivos PST, OST, MSG y OFT de Outlook | Envío y entrega de mensajes; creación y modificación de carpetas, elementos y adjuntos; inicio, fin y recordatorios del calendario; inicio, vencimiento, finalización y recordatorios de tareas; y propiedades con un tipo de hora explícito. Las horas programadas no prueban que se celebrara una reunión, que saltara un recordatorio ni que se ejecutara un programa. Una hora de entrega almacenada no prueba que se leyera el mensaje. |
| Registro de acceso de usuarios (UAL) | Metadatos de primer y último acceso, inserción y creación en la base de datos, primera y última vez que se vio, y hora de arranque del sistema operativo almacenada. El rol, la cuenta, la dirección de origen y los contadores diarios siguen siendo contexto. Las fechas y los recuentos diarios no se convierten en inicios de sesión inventados a medianoche; las filas de identidad y de DNS sin hora permanecen en los resultados analizados originales. |
| Análisis de directivas de grupo | Creación y cambio de GPO y de filtros WMI y el último cambio de cada atributo de GPO, de vínculo y de filtro WMI según los metadatos de replicación (con su versión y su controlador de dominio). Las ediciones de preferencias y el procesamiento de directivas de grupo son eventos de los archivos de directiva de grupo y del estado de las directivas en el Registro. Una hora de cambio no indica quién hizo el cambio; las horas de los archivos de SYSVOL quedan para la `$MFT`. |
| [Directiva de grupo](../artifacts/group-policy.md#timeline) (`group-policy`, `registry-group-policy`) | La línea de tiempo distingue la edición de una preferencia en UTC, la última escritura de la clave que la contiene y las horas de inicio y fin del procesamiento. La cadena original de actualización no tiene un desfase fiable. Queda fuera de la línea de tiempo, al igual que los scripts registrados sin hora. |
| [Active Directory (NTDS)](../artifacts/ntds.md#timeline-behavior) | Creación y eliminación de objetos, cambios de contraseña, caducidad de cuentas, cambios de pertenencia a grupos y último inicio de sesión, en este controlador de dominio y replicado. El último inicio de sesión replicado puede tener hasta 14 días de retraso. |
| [AD CS (CertLog)](../artifacts/certlog.md#timeline-behavior) | Envío y resolución de solicitudes, revocación y primer intento de publicación de la CRL, además del último si la hora es distinta. El periodo de validez del certificado no demuestra cuándo se utilizó. |
| [BITS](../artifacts/bits.md#timeline-behavior) | Creación del trabajo, última modificación y finalización de la transferencia. La hora del archivo de origen se conserva en los detalles. |
| Amcache | Últimas escrituras de las claves de inventario, contexto de la clave del volumen principal, fechas de instalación registradas y metadatos de enlace del PE. La presencia en el inventario o LinkDate no prueban por sí solos la ejecución. |
| ShimCache | Hora de modificación del archivo almacenada, metadatos de actualización de la caché y última escritura de la clave de la caché. Ninguna es automáticamente una marca de tiempo de ejecución. |
| SRUM | Marca de tiempo o intervalo de agregación del proveedor, inicio de la conexión, campos explícitos de intervalo de inicio y fin, y metadatos del identificador de la aplicación. Los bytes, la duración y otros contadores no son fechas. |
| LNK | Marcas de tiempo MAC del destino, creación del identificador de seguimiento y horas de los elementos del shell. Describen metadatos almacenados del destino, no necesariamente cuándo se abrió el acceso directo. |
| Jump Lists | Metadatos de último uso de las entradas, creación del identificador de seguimiento y horas del destino de los LNK incrustados. De forma predeterminada se omiten las horas de los archivos contenedores en el sistema de recopilación. |
| Pestañas del Bloc de notas | La hora de archivo almacenada de cada pestaña, etiquetada como `Notepad tab stored file modification`, con la ruta del archivo: la hora de última escritura del archivo cuando el Bloc de notas lo leyó o lo guardó, que el Bloc de notas conserva mientras la pestaña tiene cambios sin guardar. No es el momento en que se escribió el texto, y las horas propias de los archivos de pestaña proceden de la `$MFT`. |
| Caché de mapas de bits de RDP | Ningún evento: las teselas almacenadas en caché no tienen horas. Sus registros permanecen en la entrada analizada. |
| Notificaciones de Windows | Cuándo llegó cada notificación y cuándo está previsto que caduque; cuándo se creó el controlador de una aplicación (la aplicación se registró para recibir notificaciones) y cuándo cambió por última vez; cuándo se abrió un canal push y cuándo caduca. Una llegada demuestra que Windows recibió la notificación, no que el usuario la viera; los vencimientos son plazos programados. |
| Escala de tiempo de Windows | El inicio y el fin de una actividad, cuándo la cambiaron por última vez el servicio y el dispositivo que la registró, cuándo la creó la nube, su vencimiento programado y la creación y el vencimiento de una subida pendiente, cada uno etiquetado con lo que significa. Una actividad sincronizada puede proceder de otro dispositivo de la cuenta, por lo que no demuestra por sí sola que se ejecutara nada en este equipo; los vencimientos son plazos programados. |
| [Capability Access Manager](../artifacts/capability-access.md#timeline-behavior) | El inicio y el fin de cada uso (`Capability use started (webcam)`, `Capability use stopped (webcam)`), con la ruta del programa o el nombre de familia del paquete como ruta. Las filas de avisos, de identidades y de configuración permanecen en la entrada analizada. Un uso no muestra qué grabó el programa. |
| [Datos de diagnóstico](../artifacts/event-transcript.md#timeline-behavior) | La hora de cada evento, etiquetada como `Diagnostic data event (<event name>)`, con el binario que lo registró como ruta; la carga útil permanece en la entrada analizada. La hora es la del reloj del cliente de telemetría, que puede diferir del reloj del sistema. |
| Registros de uso del CLR de .NET | Ningún evento: los archivos no contienen horas. Use los registros de `$MFT` y del Diario USN de cada archivo. Sus registros permanecen en la entrada analizada. |
| Historial de PowerShell | Ningún evento: las líneas del historial no tienen horas, y `FileLastWriteTime` es la hora del archivo, no la de un comando. Sus registros permanecen en la entrada analizada. |
| Papelera de reciclaje | Cuándo se movió cada elemento a la papelera, con el usuario de la papelera, la ruta original y si se recopiló el contenido eliminado. No es cuándo se vació la papelera ni las horas de archivo propias del elemento. |
| Registros de herramientas de acceso remoto | La hora de cada evento, etiquetada con la herramienta y el evento (`AnyDesk session request`, `TeamViewer connection`), y el final de una conexión. Una hora local sin desfase necesita `--assume-offset`; el `SPLog.txt` de Splashtop no escribe el año y el `user.config` de ScreenConnect ninguna hora, por lo que sus registros quedan sin hora. |
| Índice de Windows Search | Las horas de creación, modificación y acceso que el indizador copió de cada elemento, la hora en que indizó el elemento, la hora de visita de un elemento del historial de Internet Explorer y el inicio y el fin de una actividad; la hora de modificación del recopilador solo en un elemento para el que el almacén de propiedades no contiene ninguna hora de modificación. Lo mismo para el índice ESE y el índice SQLite. Una hora de indización es cuándo leyó el indizador el elemento, no cuándo lo abrió un usuario. |
| [Cachés de miniaturas](../artifacts/thumbcache.md#timeline-behavior) | Solo el índice de Windows Vista tiene horas: la de la última modificación del archivo de origen, una vez por cada caché que contiene la miniatura. No es cuándo se creó ni cuándo se mostró la miniatura. Las cachés de Windows 7 y posteriores no generan eventos. |
| Historial de detecciones de Defender | Horas de la detección inicial, del último cambio de estado y de la corrección, en el registro de cada recurso. La hora de inicio del seguimiento es un entero leído como FILETIME, que solo se usa con `--include-interpreted-times`. |
| Cuarentena de Defender | Marca de tiempo de la entrada y horas almacenadas de creación, acceso y escritura del recurso. Las horas de extracción no son evidencia de actividad en el equipo investigado. |
| BAM, UserAssist, FeatureUsage | Campos de actividad registrados, cuando existen, con el contexto de la última escritura de la clave diferenciado. Un contador sin hora no genera un evento. |
| RecentDocs, MRU, MRU de Abrir/Guardar, ShellBags, Office | Horas registradas de uso, de confianza y de los elementos del shell, y contexto de la clave. La hora de la clave de una lista no es la hora de último uso de cada uno de sus elementos. |
| SAM y secretos LSA | Metadatos registrados de inicio de sesión, contraseña y caducidad de las cuentas o de establecimiento de secretos, y horas de las claves relacionadas. No sustituyen a los registros de eventos de autenticación. |
| [DPAPI](../artifacts/dpapi.md#timeline-behavior) | La última escritura de una credencial del Administrador de credenciales (solo una vez abierta: su hora está cifrada), la última escritura de una credencial de la bóveda y la caducidad de la clave maestra preferida, con el destino o el archivo como ruta. Ningún evento contiene un secreto, ni siquiera a partir de una salida generada con `--reveal`. Las claves maestras y las entradas de CREDHIST no tienen horas propias. |
| [Repositorio WMI](../artifacts/wmi-repository.md#timeline-behavior) | No se colocan en la cronología. Las horas de encabezado del repositorio indican cuándo el servicio WMI abrió el repositorio, no cuándo se creó o modificó un objeto. Las filas cuentan como registros sin fecha. |
| Servicios, TaskCache, inicios automáticos del Registro, BCD | Metadatos de claves y de configuración, y horas de tareas registradas explícitamente. Las escrituras en claves de servicio no prueban por sí solas que el servicio se ejecutara. |
| Redes y USB | Campos de perfil y concesión de red, y de instalación, llegada y retirada de dispositivos, con el contexto de la clave del Registro. En la salida nativa de USB, las horas de MountPoints2 de cada usuario conservan como origen el hive de usuario correspondiente. |
| Información del sistema, programas instalados, AppCompat, historial de aplicaciones | Campos explícitos de instalación, apagado, inventario o actividad, y metadatos de las claves. Las matrices nativas de perfiles y versiones de Información del sistema conservan sus horas anidadas. |
| Directiva de auditoría, configuración de seguridad, MuiCache, Registro genérico | Horas de última escritura de las claves, cuando se proporcionan; los valores y contadores sin hora siguen disponibles en la entrada nativa. |
| Persistence Hunter | Última escritura de la clave que respalda el hallazgo y hora del cambio correlacionado. Un hallazgo no es en sí mismo una instalación con marca de tiempo ni un veredicto de que el sistema esté comprometido. |
| Registros del Firewall de Windows | La hora de cada línea, etiquetada con lo que hizo el firewall (`Windows Firewall allowed inbound connection`, `Windows Firewall dropped inbound packet`) o, en una línea `INFO-EVENTS-LOST`, con `Windows Firewall could not log every event`; el protocolo, las direcciones y los puertos forman la ruta. Las horas son locales sin desfase, por lo que necesitan `--assume-offset`. Una conexión permitida no demuestra que la sesión llegara a funcionar. |
| IIS | Hora registrada de cada solicitud que coincidió con una regla Sigma; el título de la regla es el tipo de marca de tiempo. Use `--include-iis-requests` para añadir a las alertas todas las filas de `IIS-Requests`. Una coincidencia puede ser un sondeo o un intento fallido, así que compruebe el estado HTTP. |
| Registros de acceso de Apache, Nginx y Tomcat | Lo mismo para `WebAccessLogs-SigmaAlerts`: cada coincidencia a la hora de su solicitud, convertida a UTC a partir del desfase registrado. Use `--include-web-requests` para añadir todas las filas de `WebAccessLogs-Requests`; las líneas que no son líneas de registro de acceso no tienen hora y se omiten. |
| Hayabusa | Marca de tiempo del evento o de la alerta con la regla, el nivel, el canal, el ID de evento y el contexto de detalle disponible. Las coincidencias de varias reglas y las filas de correlación distintas se mantienen separadas. |

La exportación predeterminada conserva todas las proyecciones de marcas de tiempo, incluidos los metadatos repetidos; solo las horas de FN de un nombre corto 8.3 que repiten las de su nombre largo se escriben una sola vez, como se describe más arriba. No realiza ninguna ordenación global ni consolidación de duplicados. Con `--sort`, las proyecciones duplicadas se consolidan, por lo que puede haber menos filas que en una exportación sin ordenar de las mismas entradas. En ambos modos se conservan las marcas de tiempo iguales que tienen significados o fuentes de evidencia diferentes. Para identificar un duplicado se tienen en cuenta el equipo, el origen, el artefacto, el registro, el significado de la hora y el estado de recuperación. Las filas consolidadas registran `DuplicateCount` y un número limitado de rutas y campos de origen alternativos. Nunca se fusionan orígenes distintos solo porque sus rutas y marcas de tiempo se parezcan. Cuando no se puede resolver el origen sin procesar, se conserva la identidad del registro de entrada para no fusionar capturas diferentes.

`--merge-times` escribe una sola fila para los eventos de un registro con la misma hora cuando solo difieren en su significado y su campo de origen. `TimestampType` y `SourceField` enumeran entonces todos los valores fusionados en el orden de proyección, separados por ` | `, por ejemplo `MFT SI Data modified | MFT SI Metadata changed | MFT SI Created`. Un filtro por un único significado debe buscarlo dentro de la lista. Los eventos con una ruta, un origen o un `Details` distintos permanecen en sus propias filas.

### Precisión, horas locales y supuestos { #precision-local-times-and-assumptions }

Los campos que se sabe que están en UTC y las marcas de tiempo con un desplazamiento explícito se normalizan a UTC. Se conservan los valores originales y su precisión registrada, incluidos los FILETIME de 100 ns. Es posible que un analizador de origen o un visor posterior ya hayan redondeado una hora; este comando no puede recuperar la precisión perdida.

Algunos campos de elementos del shell o FAT tienen semántica de hora local aunque un analizador previo los serialice con `Z`. La línea de tiempo conserva el valor analizado y el origen del campo; no puede recuperar la zona horaria del equipo investigado, que no consta, ni validar una conversión previa. Compruebe el artefacto sin procesar y la configuración del equipo antes de usar una hora de este tipo para una correlación precisa entre equipos.

Una marca de tiempo sin zona horaria (naive), cuya zona horaria tampoco define el artefacto, se cuenta como no resuelta, en lugar de tratarse silenciosamente como UTC. Si la evidencia lo justifica, indique un desfase fijo con signo:

```bash
juntei super-timeline -f Amcache.jsonl --input-artifact amcache \
  --assume-offset "+09:00" -o Timeline.csv
```

Los valores que solo contienen una fecha también requieren esa opción. Su anclaje a medianoche se etiqueta como un supuesto con **precisión de día**; no es un evento observado a medianoche. No se aceptan nombres de zonas horarias ni reglas de horario de verano. Los valores ausentes, cero, no válidos o fuera de rango no generan eventos sintéticos en la fecha de época (epoch). Sí se conserva una fecha válida de 1970 registrada explícitamente.

Cuatro categorías opcionales se excluyen de forma predeterminada:

- `--include-collection-times`: metadatos de los archivos de origen LNK y Jump List en el sistema de archivos de recopilación o de análisis. Estos eventos se etiquetan como `collection_filesystem`, separados de la actividad del equipo investigado.
- `--include-interpreted-times`: valores QWORD genéricos del Registro que el lector del Registro representa como FILETIME. Se etiquetan como `interpreted_value` porque muchos de esos valores son en realidad contadores.
- `--include-iis-requests`: todas las solicitudes de IIS, incluidas las que generaron alertas. Se etiquetan como `IIS HTTP request`. Un servidor web con mucho tráfico puede registrar millones.
- `--include-web-requests`: todas las solicitudes de Apache, Nginx y Tomcat, incluidas las que generaron alertas. Se
  etiquetan como `Apache HTTP request`, `Nginx HTTP request` o `Tomcat HTTP request`
  (`Web server HTTP request` cuando no se conoce el servidor).

## Registros de salida y omitidos { #output-and-skipped-records }

El comando escribe **solo la línea de tiempo** seleccionada con `-o`, en el formato elegido con `-t` (`csv` por defecto, o `jsonl`). No crea archivos complementarios de registros sin hora, de diagnóstico ni de resumen, ni archivos temporales (spools) de diagnóstico por registro. Los archivos complementarios existentes de ejecuciones anteriores no se modifican.

Por defecto, la salida es compacta y se comprime con gzip. Por ejemplo, `-o SuperTimeline.csv` crea `SuperTimeline.csv.gz`. Para un archivo sin comprimir, use `--no-compression` y un nombre sin el sufijo `.gz`. Use `--full` para conservar todos los mensajes y detalles originales y las filas separadas de los nombres cortos de la MFT. Las dos opciones son independientes entre sí.

Un nombre corto de la MFT solo se agrupa si la correspondencia es única en ambos sentidos y las marcas de tiempo FN coinciden antes de filtrar por fecha. Los nombres ambiguos conservan filas independientes.

Un nombre agrupado usa el archivo analizado, el registro de entrada, la ubicación y el campo de origen de la fila del nombre largo. Cuando una referencia difiere, consulte `ShortNameInputRecord`, `ShortNameLocation` o `ShortNameSourceField` en `Details` para localizar el nombre corto. Timesketch conserva su mensaje obligatorio en ambos modos.

El resumen del terminal indica el número de eventos de la línea de tiempo y de registros sin hora. Los recuentos de marcas de tiempo no válidas y de zonas horarias no resueltas se muestran por separado cuando no son cero. Con `--sort`, también indica el número de duplicados consolidados. Indica además cuántas horas de nombres cortos se conservaron en el nombre largo y, con `--merge-times`, cuántos eventos se fusionaron en la fila de otro evento. Conserve los resultados analizados originales para los registros que no producen un evento de línea de tiempo y para el contexto completo del artefacto.

Las fechas válidas que esperan una suposición justificada de zona horaria cuentan como zonas horarias no resueltas, en lugar de marcas de tiempo no válidas. No se inventa ninguna marca de tiempo, y los registros sin una hora asignada utilizable no se insertan en la línea de tiempo como eventos de época sintéticos.

Los registros con horas válidas fuera del intervalo solicitado se cuentan como filtrados, no como registros sin hora. Una exportación correcta significa que las entradas analizadas seleccionadas se procesaron correctamente; no significa que se hayan recopilado todos los artefactos, que cada campo tenga una marca de tiempo o que cada ataque sea detectable.

Las exportaciones CSV pueden aplanar metadatos anidados: los perfiles de Información del sistema, los puntos de montaje de usuario de USB, los elementos del shell y otros contextos estructurados pueden ser más completos en JSON/JSONL nativo. Use la entrada nativa cuando esos campos sean importantes. La línea de tiempo no puede reconstruir datos que una exportación CSV haya omitido. Los ID de artefacto no admitidos y los archivos de entrada mal formados provocan un error, en lugar de un resultado correcto con datos parciales.

## Rendimiento y seguridad de la salida { #performance-and-output-safety }

Las entradas se leen en flujo y se procesan en paralelo. De forma predeterminada, cada hilo de trabajo escribe un fragmento de eventos con formato; los fragmentos se concatenan en el orden de los archivos de entrada, sin ordenarlos ni volver a leer sus estructuras de eventos. El CSV tiene un único encabezado aunque se procesen varios archivos. El orden de salida es determinista sea cual sea el número de hilos de trabajo; no implica un orden cronológico.

`Input files` muestra el tamaño combinado de las entradas analizadas seleccionadas y de las líneas de tiempo de Hayabusa. `Results saved` muestra el tamaño del archivo de línea de tiempo guardado. Ambos utilizan las mismas unidades `KiB`/`MiB`/`GiB` legibles por humanos que `auto-parse`.

Con `--sort`, los búferes se vuelcan a un directorio temporal privado y, a continuación, unas pasadas de fusión acotadas producen una salida cronológica. La ordenación usa los segundos enteros completos y los nanosegundos, incluidas las fechas anteriores a 1970. El orden entre horas iguales es determinista sea cual sea el número de hilos de trabajo y el presupuesto de ordenación. Una barra de progreso avanza por cada evento procesado durante las fusiones intermedias y finales, incluidas las pasadas repetidas. Aparece en una terminal y se oculta cuando la salida se redirige.

`--memory-limit` solo se aplica con `--sort`: es el **presupuesto total del búfer de ordenación**, no un límite de RSS del proceso. Los registros de entrada, la sobrecarga de los objetos y cadenas JSON, los búferes CSV y los registros de fusión requieren memoria adicional. El número de hilos de trabajo se reduce con presupuestos pequeños. `--max-record-size` limita el tamaño de un registro de entrada analizado (16 MiB de forma predeterminada); una matriz o un informe JSON con formato legible cuenta como un único documento de entrada de nivel superior. Los documentos más grandes pueden necesitar un límite mayor o, preferiblemente, JSONL. La lectura anticipada del analizador CSV también cuenta para este límite.

El espacio temporal en disco debe dar cabida a los fragmentos de eventos con formato (modo predeterminado) o a los registros de ordenación expandidos y las pasadas de fusión (`--sort`), además de a los resultados finales. Ambos modos mantienen la preparación temporal de la salida y la protección que impide publicar resultados de entradas fallidas. Un registro puede generar muchos eventos, por lo que la línea de tiempo puede ser mucho mayor que la entrada. Filtre por intervalo de tiempo o por artefactos cuando proceda y elija un volumen temporal con suficiente espacio libre.

Ctrl+C cancela de forma cooperativa, elimina los directorios privados de ordenación/preparación y sale con el código `130`. En Linux y macOS esto también se aplica a SIGTERM y SIGHUP. La cancelación se comprueba mientras se lee, normaliza, fusiona y escribe la línea de tiempo, antes de que comience la publicación. Una terminación que no se puede capturar o un corte de energía pueden seguir dejando archivos temporales.

Las salidas existentes requieren `-C`. La línea de tiempo no debe sobrescribir entradas, manifiestos, evidencia local referenciada o sus directorios de evidencia protegida. Los errores de entrada o de ordenación dejan intacta la línea de tiempo existente. La línea de tiempo completa se coloca junto a su destino y lo reemplaza atómicamente. Utilice un nuevo nombre de archivo de salida para cada ejecución cuando sea importante conservar una exportación completa anterior.

## Analizadores de varias tablas más recientes { #newer-multi-table-parsers }

El JSON/JSONL nativo incluye el nombre de cada tabla. En un CSV independiente, los adaptadores de navegadores, WebCache y Outlook identifican la tabla por su esquema de columnas, de modo que cambiar el nombre del CSV o usar los sufijos de origen del análisis automático no altera la interpretación de las marcas de tiempo. UAL mantiene sus campos de marca de tiempo conocidos y explícitos; los contadores de acceso y el texto no relacionado que parezca una fecha no se interpretan como fechas por suposición.

Las filas de propiedades de Outlook solo se proyectan cuando su tipo declarado es un tipo de hora simple o multivalor. Una cadena que contiene una fecha sigue siendo una cadena. Los mensajes incrustados conservan sus ID de elemento y sus referencias al elemento principal, y las horas de extracción de los adjuntos no sustituyen a las marcas de tiempo almacenadas de los adjuntos. Las filas de archivos, destinatarios, contactos o propiedades sin marca de tiempo permanecen en la salida nativa, y el resumen del terminal las cuenta como registros sin hora.

Los mismos esquemas de salida CSV y JSONL se aplican a estos analizadores; añadir un artefacto nuevo no añade cientos de columnas CSV. El contexto específico de cada artefacto permanece en `Details`.

## Más información { #further-details }

- [Importación CSV/JSONL en Timesketch](https://timesketch.org/guides/user/import-from-json-csv/)
- [Expansión de marcas de tiempo y CSV heredado de Plaso](https://plaso.readthedocs.io/en/latest/sources/user/Output-format-l2tcsv.html)
- [Salida y formato de Plaso](https://plaso.readthedocs.io/en/latest/sources/user/Output-and-formatting.html)
- [Evidencia e interpretación](../overview/evidence-model.md)
- [Formatos de salida](../getting-started/output-formats.md)
