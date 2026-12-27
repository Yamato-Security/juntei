# Datos de diagnóstico (EventTranscript.db) { #diagnostic-data-eventtranscriptdb }

## Qué registra la base de datos { #what-the-database-records }

Windows envía datos de diagnóstico a Microsoft mediante el servicio Experiencias del usuario y telemetría asociadas
(Connected User Experiences and Telemetry, `DiagTrack`). Con **Activar el Visor de datos de diagnóstico**
(Configuración > Privacidad y seguridad > Diagnósticos y comentarios, en Ver datos de diagnóstico), el servicio
también guarda una copia de cada evento en una base de datos SQLite, `EventTranscript.db`, para que la muestre la
aplicación Visor de datos de diagnóstico. La opción está desactivada de forma predeterminada, por lo que la mayoría
de los equipos no tienen esta base de datos.

Cada evento tiene un nombre (como `Win32kTraceLogging.AppInteractivitySummary` o
`Microsoft.NotepadApp.ProcessLaunchStart`), una hora, el SID del usuario al que se refiere (vacío para el sistema),
el binario que lo registró, el productor (Windows, Microsoft Edge y otros) y una carga útil JSON: `data` contiene
los campos propios del evento y `ext`, el dispositivo, el sistema operativo, la aplicación y el usuario de los que
procede. Unas etiquetas de privacidad clasifican los eventos: Browsing History (historial de exploración), Product
and Service Usage (uso de productos y servicios), Product and Service Performance (rendimiento de productos y
servicios), Software Setup and Inventory (instalación e inventario de software), Device Connectivity and
Configuration (conectividad y configuración de dispositivos) y otras. Entre los eventos útiles para una
investigación están:

- `Win32kTraceLogging.AppInteractivitySummary`: una aplicación en primer plano, con su `AggregationStartTime`, el
  tiempo que tuvo el foco y los segundos de entrada de teclado, de ratón y de otro tipo, por identificador y versión
  de la aplicación;
- los eventos `…HistoryJournal…` de Microsoft Edge (con la etiqueta Browsing History): las páginas a las que se
  navegó, con `navigationUrl`, el título de la página, la pestaña y la página de referencia;
- inicios de aplicaciones (`Microsoft.NotepadApp.ProcessLaunchStart` y otros), eventos de instalación y de
  actualización de software, y dispositivos y sus controladores.

<span class="evidence-strength">Mejor conclusión:</span> el cliente de telemetría registró este evento, con esta
carga útil, a la hora del evento según su propio reloj. Lo que muestra un evento depende de su productor y de su
carga útil: muchos eventos son resúmenes periódicos o informes de estado, no acciones.

## Ubicación y recopilación { #location-and-collection }

```text
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db-wal
C:\ProgramData\Microsoft\Diagnosis\EventTranscript\EventTranscript.db-shm
```

La base de datos solo existe mientras el visor está activado: al desactivarlo, se elimina la base de datos. El
servicio la mantiene abierta en el modo de registro de escritura anticipada (WAL) de SQLite, por lo que sus eventos
más recientes solo están en `EventTranscript.db-wal` hasta que SQLite los copia al archivo de la base de datos.
Recopile siempre el archivo `-wal`; el archivo `-shm` es solo un índice del WAL y no se necesita. Copie los
archivos desde una instantánea de volumen o con una herramienta de recopilación que lea archivos bloqueados. La
entrada de directorio y `auto-parse` leen cada `EventTranscript.db` a cualquier profundidad, junto con los archivos
que la acompañan; utilice `-f` para una sola base de datos.

La configuración está en el Registro: `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Diagnostics\DiagTrack\EventTranscriptKey`
(`EnableEventTranscript` 1 mientras el visor está activado) y el nivel de datos de diagnóstico, en
`HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\DataCollection` (`AllowTelemetry` 3 para los datos de
diagnóstico opcionales). Juntei no los lee.

## Precauciones para el analista { #analyst-cautions }

- `Time` es la columna `timestamp` del evento, un FILETIME en UTC. Es el mismo instante que el `time` de la carga
  útil en todas las bases de datos probadas. Sin embargo, es el reloj del cliente de telemetría, que puede diferir
  del reloj del sistema: en una máquina virtual de laboratorio que se había pausado y reanudado, todas las horas de
  los eventos iban 4 días y 10 horas por detrás del reloj del sistema, porque Windows adelantó el reloj del sistema
  tras cada reanudación y el reloj del cliente de telemetría no lo siguió. Compare algunos eventos con otras fuentes
  antes de confiar en las horas. Un evento `AppInteractivitySummary` ayuda: su hora es el final de su agregación,
  así que su `AggregationStartTime` más `AggregationDurationMS` debería quedar cerca de la hora del evento, y en la
  base de datos de la máquina virtual de laboratorio su `AggregationStartTime` procedía del reloj del sistema.
- De forma predeterminada, la base de datos guarda hasta 1 GB o 30 días de eventos, lo que ocurra primero, y los
  eventos más antiguos se eliminan (según la documentación de Microsoft sobre el Visor de datos de diagnóstico; la
  aplicación del visor puede cambiar los límites). `TelClientSynthetic.EventTranscriptEnabled_0` registra cuándo se
  activó el visor: fue el primer evento en la máquina virtual de laboratorio.
- `UserSID` está vacío en los eventos del sistema. Los SID conocidos se nombran en `User`; el SID de una cuenta
  local o de dominio no se resuelve a un nombre, porque la base de datos no lo contiene. Los valores
  `ext.user.localId` y `ext.device.localId` de la carga útil son identificadores del usuario y del dispositivo para
  la telemetría, no nombres.
- `LoggingBinary` es el programa o la DLL que registró el evento (`svchost_?<dll>?` para un servicio dentro de
  `svchost.exe`, un nombre completo de paquete para una aplicación empaquetada, `?unknown?` cuando Windows no lo
  sabía). No siempre es el programa del que trata el evento: lea la carga útil.
- Las etiquetas proceden de las propias tablas de la base de datos (`event_tags` y `tag_descriptions`), en inglés
  cuando la base de datos tiene un nombre en inglés.
- Una carga útil se conserva como el objeto JSON que es. Una carga útil que no es un objeto JSON, o que ocupa más
  de 1 MiB, se conserva como texto (cortado en 1 MiB) y se nombra en `Problems`.
- El archivo `-wal` conserva versiones anteriores de las páginas. Los eventos eliminados que sobreviven allí o en
  el espacio libre se recuperan con `Status` `Deleted`, una confianza y el lugar donde se encontraron. No se
  escriben las copias de eventos que siguen en la tabla; los registros recuperados (carving) sin hora
  (reconstruidos a partir de la forma de la tabla) se omiten y se cuentan entre los problemas de la base de datos.

## Análisis con Juntei { #parse-with-juntei }

```text
Usage: juntei parse-sqlite event-transcript <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for EventTranscript.db
  -f, --file <FILE>      File path to EventTranscript.db (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite event-transcript -d EventTranscript -o event-transcript.csv
juntei parse-sqlite event-transcript -f EventTranscript.db -t jsonl \
  | jq 'select(.EventName | test("HistoryJournal")) | {Time, url: .Payload.data.navigationUrl}'
```

CSV es el formato de archivo predeterminado. Con `-t csv`, `-t json` o `-t jsonl` y sin `-o`, los registros se
escriben en stdout. Sin ninguna de las dos opciones, solo se muestra un resumen. Añada `-C` para sobrescribir una
salida existente. La salida nunca se escribe sobre la base de datos ni sobre su archivo `-wal` o `-shm`, ni
siquiera con `-C`.

Juntei lee la base de datos sin SQLite y sin modificarla, aplicando los frames confirmados de su archivo `-wal`
como lo haría SQLite. Escribe un registro por cada fila de `events_persisted`, con su productor, su grupo de
proveedores, sus etiquetas y sus categorías tomados de sus tablas, y después los eventos eliminados recuperados.
Las columnas se localizan por su nombre, por lo que se leen tanto los nombres de productor de la `user_version` 11
(`producer_id_text`) como los de la 12 (`producer_id_name`), y una base de datos sin las tablas de consulta conserva
sus identificadores. Se leen hasta 5 000 000 de eventos de cada base de datos.

El resumen cuenta las bases de datos (y a cuántas se les aplicó un archivo `-wal`), los eventos, los nombres de
evento, los eventos por productor, los SID de usuario, el intervalo de horas de los eventos, los eventos sin hora,
los eventos eliminados recuperados, las filas de frames del registro sin confirmar o no válidos y los problemas.
Una base de datos cuyo archivo `-wal` falta, no se puede leer o está dañado se notifica y se lee en la medida de lo
posible. Un archivo llamado `EventTranscript.db` que no es esta base de datos se notifica y se omite; las demás
bases de datos se siguen leyendo.

## Campos de salida { #output-fields }

| Campo | Interpretación |
|---|---|
| `SourceFile` | La base de datos leída, relativa al directorio de entrada, o su nombre con `-f`. |
| `Status` | `Live` identifica filas actuales y `Deleted` filas eliminadas recuperadas. `Uncommitted` marca las filas de una transacción sin confirmar e `InvalidWAL`, las de una trama de registro no válida. Ambas categorías se conservan en la exportación y se excluyen del recuento de eliminaciones y de `super-timeline`. |
| `Time` | La hora del evento (UTC), de `timestamp`, según el reloj del cliente de telemetría. |
| `EventName`, `EventNameHash` | `full_event_name` (el nombre del proveedor y el del evento) y su hash, que usan las tablas de etiquetas. |
| `Producer`, `ProducerID` | El nombre del productor según `producers` (Windows, Microsoft Edge y otros) y su identificador. |
| `ProviderGroupGUID`, `ProviderGroupID` | El GUID del grupo de proveedores según `provider_groups`, y su identificador. |
| `LoggingBinary`, `FriendlyLoggingBinary` | El binario que registró el evento y su nombre descriptivo, sin los caracteres NUL con los que terminan algunas filas. |
| `UserSID`, `User`, `UserSource` | El SID al que se refiere el evento, tal como está almacenado. `User` solo nombra los SID conocidos (`UserSource` `WellKnownSID`); vacío para cualquier otro SID. |
| `Tags` | Las etiquetas de privacidad del evento, de `event_tags` y `tag_descriptions` (separadas por `, ` en CSV). Una etiqueta sin descripción conserva su número. |
| `Categories` | Las categorías del evento, de `event_categories` y `categories`, cuando la base de datos tiene alguna. |
| `EventKeywords`, `IsCore`, `CompressedPayloadSize` | Tal como están almacenados: los bits de palabras clave del evento, si es un evento principal y el tamaño comprimido de la carga útil al enviarse. |
| `Payload` | La carga útil JSON: texto JSON compacto en CSV y el propio objeto en JSON y JSONL. Texto cuando no es un objeto JSON o es demasiado larga (consulte `Problems`). |
| `RowID` | El identificador de fila del evento. |
| `OtherColumns` | Columnas de la fila que no se interpretan y tienen un valor (de `extra1` a `extra3`). |
| `Confidence`, `RecoveredFrom`, `LostColumns` | En una fila recuperada: con qué seguridad se asocia a su tabla, dónde se encontró su registro (página, desplazamiento, espacio libre o un frame anterior del `-wal`) y las columnas cuyos valores se perdieron. |
| `Problems` | Horas que no son horas, identificadores que no están en su tabla, cargas útiles que no son objetos JSON o que se cortaron, y daños. No lo suprima. |

Una hora de 0 produce un campo vacío; una hora que no es un FILETIME posterior a 1980 se omite de su campo y se
nombra en `Problems`. JSON y JSONL tienen los mismos campos en el mismo orden con valores tipados: los números
siguen siendo números y los valores ausentes son `null`. `Tags`, `Categories` y `LostColumns` son listas;
`Payload` y `OtherColumns`, objetos. `auto-parse -Z` convierte `Time` y deja la carga útil tal como está
almacenada.

## Comportamiento en la línea de tiempo { #timeline-behavior }

`auto-parse` guarda los registros como `SystemInformation/EventTranscript.csv` (o `.json`/`.jsonl`) y los añade a
la línea de tiempo combinada de `-j`. `super-timeline` genera un evento por cada evento con hora:

| Campo | Evento |
|---|---|
| `Time` | `Diagnostic data event (<event name>)` |

Es `recorded_activity`. La ruta del evento es el binario que lo registró; su usuario es el nombre conocido o, si no
lo hay, el SID. La carga útil permanece solo en la salida analizada. Un evento sin hora permanece en la salida
analizada y se cuenta como sin hora.

## Estrategia de investigación { #investigation-strategy }

1. Compruebe primero el reloj: compare las horas del primer y del último evento con la hora de la recopilación, y
   el `AggregationStartTime` de un evento `AppInteractivitySummary` con la hora de ese evento.
2. Filtre `Tags` por Browsing History y lea `Payload.data.navigationUrl` para conocer las páginas a las que navegó
   Edge.
3. Lea los eventos `AppInteractivitySummary` para conocer las aplicaciones en primer plano, durante cuánto tiempo y
   con cuánta entrada, y los eventos de inicio de aplicaciones para conocer los programas iniciados.
4. Busque en `Tags` la etiqueta Software Setup and Inventory para conocer el software instalado, actualizado o
   eliminado.
5. Corrobore con [Navegadores web](browser.md), [Escala de tiempo de Windows](activities-cache.md),
   [SRUM](srum.md), [Prefetch](prefetch.md) y los registros de eventos.

## Versiones probadas { #tested-versions }

- La base de datos pública de Plaso: Windows 10, compilación 19041, `user_version` 11, 2526 eventos de Windows y de
  Microsoft Edge; los valores coinciden con la prueba de Plaso.
- La base de datos de una máquina virtual de laboratorio: Windows 11, compilación 26300, `user_version` 12, con su
  archivo `-wal`. Seis de sus eventos se conservan en las pruebas, con los identificadores sustituidos.
- Bases de datos sintéticas: etiquetas en dos idiomas, categorías, productores y grupos de proveedores que no
  apuntan a nada, cargas útiles que no son JSON o que son demasiado largas, horas ausentes, eventos eliminados y sin
  confirmar, la tabla de eventos sin sus tablas de consulta, y archivos dañados, ausentes y ajenos.

Los resultados se compararon con una lectura independiente del módulo `sqlite3` de Python. Consulte
[Validación de analizadores](../resources/validation.md#diagnostic-data).

## Más información { #further-details }

- [Microsoft — Visor de datos de diagnóstico](https://learn.microsoft.com/en-us/windows/privacy/diagnostic-data-viewer-overview)
- [SQLite — registro de escritura anticipada](https://www.sqlite.org/wal.html)
- [Plaso — analizador de EventTranscript](https://github.com/log2timeline/plaso/blob/main/plaso/parsers/sqlite_plugins/windows_eventtranscript.py)
