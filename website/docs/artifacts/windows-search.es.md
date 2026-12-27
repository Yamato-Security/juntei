# Índice de Windows Search { #windows-search-index }

## Qué registra el índice { #what-the-index-records }

Windows Search (el servicio `WSearch`) rastrea los perfiles de usuario, el menú Inicio, los buzones de Outlook, el
historial de Internet Explorer, los archivos sin conexión y todo lo demás que esté dentro de su ámbito, y guarda lo
que leyó en un índice. Hasta Windows 11 21H2, el índice es `Windows.edb`, una base de datos ESE. Windows 11 22H2 y
posteriores guardan las mismas tablas en bases de datos SQLite: el almacén de propiedades en `Windows.db` y las tablas
del recopilador en `Windows-gather.db`. Dos partes del índice importan en una investigación:

- el **almacén de propiedades** (property store; `SystemIndex_PropertyStore`, o `SystemIndex_0A` en Windows 7, o
  `SystemIndex_1_PropertyStore` en `Windows.db`, con una fila por valor), con las propiedades indizadas de cada
  elemento: su ruta, nombre, tipo y tamaño, su propietario, las horas de creación, modificación y acceso que el
  indizador copió del archivo, cuándo lo leyó el indizador, el título y el autor de un documento, el comienzo de su
  texto, el nombre del equipo y cientos de propiedades más;
- las tablas del **recopilador** (gatherer; `SystemIndex_Gthr`, `SystemIndex_GthrPth`), con el registro propio del
  rastreador de cada elemento: su ruta URL, su hora de modificación cuando se puso en cola, el número y los
  indicadores del rastreo, y un contador de eliminaciones.

Un elemento permanece en el índice después de que el archivo, el mensaje o la página hayan desaparecido, hasta que
el rastreador advierte la eliminación. Por ello, el índice nombra archivos que ya no existen, con sus metadatos y un
extracto de su texto tal como estaban cuando se indizaron.

<span class="evidence-strength">Mejor conclusión:</span> el indizador leyó el elemento en la ruta registrada, con
los metadatos registrados, en `GatherTime`, en el equipo indicado. El índice demuestra que el archivo existía y qué
contenía. No demuestra que un usuario lo abriera.

## Ubicación y recopilación { #location-and-collection }

```text
C:\ProgramData\Microsoft\Search\Data\Applications\Windows\Windows.edb
C:\ProgramData\Microsoft\Search\Data\Applications\Windows\Windows.db
C:\ProgramData\Microsoft\Search\Data\Applications\Windows\Windows-gather.db
```

Desde Windows 7 hasta Windows 11 21H2, y en las versiones de Windows Server de los mismos años, el índice se guarda en
`Windows.edb`, que lee `parse-ese windows-search`. Windows 11 22H2 y posteriores lo guardan en bases de datos SQLite
en la misma carpeta, que lee `parse-sqlite windows-search`: `Windows.db` con `Windows-gather.db` junto a ella, cada
una con su archivo `-wal`. `Windows-usn.db`, que también está ahí, no se lee. Un sistema actualizado a 22H2 puede
conservar su antiguo `Windows.edb` junto a las nuevas bases de datos.

Recopile toda la carpeta `Applications\Windows` desde una imagen de disco, una instantánea de volumen o tras detener
el servicio `WSearch`: las bases de datos están abiertas mientras el servicio se ejecuta. Los cambios más recientes
de `Windows.edb` solo están en los registros de transacciones `MSS*.log`. Juntei los reproduce en memoria cuando
estos registros y `MSS.chk` están junto a un índice sucio, sin modificar ningún archivo (consulte
[Reproducción de registros de ESE](../commands/ese-recover.md)); sin ellos, o con `--no-log-replay`, el índice queda sucio, y
la salida lo indica y lee lo que hay en disco. Los cambios más recientes
de las bases de datos SQLite están en sus archivos `-wal`, que Juntei lee sin modificarlos ni modificar las bases de
datos; recopílelos con las bases de datos, o faltarán esos cambios. Con `-d`, cada comando lee todos los índices de
su formato a cualquier profundidad y nombra los del otro formato para el otro comando. `auto-parse` lee ambos
formatos en la misma salida. Utilice `-f` para un solo archivo.

## Precauciones para el analista { #analyst-cautions }

- Analice una copia inmutable de la evidencia. No modifique ni trunque la base de datos mientras se lee: Juntei
  proyecta el archivo en memoria para acceder a él de forma eficiente.
- `GatherTime` es cuándo leyó el indizador el elemento, no cuándo un usuario lo creó, modificó o abrió. La
  indización se ejecuta en segundo plano, a menudo de minutos a horas después de un cambio, y se detiene mientras
  el equipo está ocupado o funciona con batería.
- `DateCreated`, `DateModified` y `DateAccessed` son copias que el indizador tomó del archivo. Se actualizan
  cuando el elemento se indiza de nuevo, por lo que describen el archivo tal como estaba en `GatherTime`.
- `ItemPath` es la ruta de visualización. `ItemURL` y `GatherPath` son las URL del rastreador: `file:` para
  archivos (con el volumen como `[GUID]` en Windows 8 y posteriores), `iehistory://{SID}/` para el historial de
  Internet Explorer, `mapi://` para elementos de Outlook, `csc://{SID}/` para archivos sin conexión y
  `winrt://{SID}/` para el contenido de las aplicaciones de Windows.
- `User` es el perfil nombrado en la ruta del elemento (`C:\Users\<name>\…`). Indica dónde estaba el elemento,
  no quién lo creó; `FileOwner` es el propietario del archivo tal como lo vio el indizador.
- `AutoSummary` es el comienzo del texto del elemento. Puede citar un documento que desde entonces se eliminó o
  se cifró, y es un extracto truncado, no el documento.
- Una base de datos sucia leída sin sus registros puede contener páginas a las que sus páginas de rama todavía no llegan. Juntei sigue la
  cadena propia de las páginas hoja e indica en el resumen cuántas leyó de esa forma. Sus cambios más recientes
  siguen estando en los registros de transacciones.
- Un elemento en las tablas del recopilador sin fila en el almacén de propiedades (`InTables` es `Gthr`) se puso
  en cola o se rastreó, y sus propiedades aún no se escribieron o ya se eliminaron. Su ruta, su nombre y sus horas
  del recopilador siguen ahí.
- Windows 7 almacena las cadenas en una codificación propia, comprimida y ofuscada. Juntei la decodifica; un valor
  que no se decodifica se queda en hexadecimal, con una nota en `Problems`.
- El índice SQLite nombra el tipo de cada propiedad en su tabla de metadatos, y Juntei decodifica cada valor según
  ese tipo. Un valor que no se ajusta a su tipo se queda tal como está almacenado, con una nota en `Problems`.
  `System_ThumbnailCacheId` es un número en ambos índices. [Caché de miniaturas](thumbcache.md#link-a-thumbnail-to-its-file)
  explica cómo relacionarlo con las cachés de miniaturas.

## Análisis con Juntei { #parse-with-juntei }

```text
Usage: juntei parse-ese windows-search <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows Search indexes
                         (Windows.edb; the SQLite Windows.db of Windows 11 22H2 and later is
                         named for parse-sqlite windows-search)
  -f, --file <FILE>      File path to one Windows.edb

Output:
  -o, --output <FILE>       Save every indexed item to this file
  -t, --output-type <TYPE>  csv (default), json, or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```text
Usage: juntei parse-sqlite windows-search <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for Windows Search indexes (Windows.db
                         with Windows-gather.db in the same folder; Windows.edb is named for
                         parse-ese windows-search)
  -f, --file <FILE>      File path to one Windows.db or Windows-gather.db (the other one and
                         each one's -wal file next to it are read too)

Output:
  -o, --output <FILE>       Save every indexed item to this file
  -t, --output-type <TYPE>  csv (default), json, or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-ese windows-search -f Windows.edb -o windows-search.csv
juntei parse-sqlite windows-search -f Windows.db -o windows-search-22h2.csv
juntei parse-sqlite windows-search -d evidence/ -t jsonl \
  | jq 'select(.Store == "file") | {ItemPath, DateModified, GatherTime, FileOwner, AutoSummary}'
```

CSV es el formato de archivo predeterminado. Con `-t csv`, `-t json` o `-t jsonl` y sin `-o`, los registros se
escriben en stdout. Sin ninguna de las dos opciones, solo se muestra un resumen. Añada `-C` para sobrescribir una salida
existente. La salida nunca se escribe sobre uno de los archivos de entrada, ni siquiera con `-C`.

Juntei escribe un registro por cada elemento indizado, uniendo el almacén de propiedades y las tablas del
recopilador por el identificador del elemento. Ambos comandos escriben los mismos campos, por lo que los resultados
de todas las versiones de Windows caben en una sola tabla. El resumen cuenta las bases de datos por esquema, las
sucias, las bases de datos SQLite leídas con sus registros de escritura anticipada, los elementos presentes en ambas
tablas, solo en el recopilador y solo en el almacén de propiedades, las carpetas, los elementos marcados como
eliminados, los elementos por almacén, los elementos sin hora almacenada y los problemas.

`parse-sqlite windows-search -f` acepta cualquiera de las dos bases de datos SQLite y lee la otra que está junto a
ella, también cuando ambas se han renombrado de la misma forma (`Host-Windows.db` con `Host-Windows-gather.db`). Sin
`Windows-gather.db`, los elementos no tienen campos del recopilador; sin `Windows.db`, los registros del recopilador
se leen solos.

Los daños no detienen la ejecución. Una base de datos truncada conserva los elementos que contienen sus páginas
restantes, y el resumen indica lo que no se pudo leer. Un archivo llamado `Windows.edb` o `Windows.db` que no es un
índice de Windows Search se notifica y se omite. Las demás bases de datos se siguen leyendo.

## Campos de salida { #output-fields }

| Campo | Interpretación |
|---|---|
| `DocumentID` | El identificador del elemento en el índice: el `WorkID` del almacén de propiedades (`DocID` en Windows 7, `WorkId` en `Windows.db`) y el `DocumentID` de la fila del recopilador. |
| `InTables` | `Gthr+PropertyStore`, `Gthr` (un elemento en cola o rastreado sin propiedades) o `PropertyStore`. |
| `ItemPath` | `System_ItemPathDisplay`: la ruta tal como la muestra Windows. Vacío cuando el almacén de propiedades no tiene fila. |
| `ItemURL` | `System_ItemUrl`: la URL del rastreador para el elemento (`file:`, `iehistory://`, `mapi://`, `csc://`, `winrt://`). |
| `GatherPath` | La ruta del recopilador, compuesta a partir del árbol de ámbitos y del nombre de archivo de la fila. |
| `Name` | `System_ItemName`, o el nombre de archivo de la fila del recopilador. |
| `ItemType`, `ItemTypeText` | `System_ItemType` (la extensión, o `Directory`) y su nombre para mostrar. |
| `Kind` | `System_Kind`: `document`, `folder`, `link`, `program`, `email`, `picture`, …; varios se unen con `\|`. |
| `MimeType` | `System_MIMEType`. |
| `Store` | `System_Search_Store`: `file`, `mapi` (Outlook), `iehistory`, `csc` (archivos sin conexión) o `winrt` (aplicaciones de Windows). |
| `IsFolder`, `IsDeleted` | `System_IsFolder` y `System_IsDeleted`, tal como están almacenados. |
| `DeletedCount` | El contador de eliminaciones de la fila del recopilador. |
| `Size` | `System_Size` en bytes. Vacío en las carpetas, que contienen un marcador de posición. |
| `FileAttributes` | `System_FileAttributes` como número (16 directorio, 32 archivo [archive], 2 oculto, …). |
| `FileOwner` | `System_FileOwner` (`DOMAIN\user`) tal como lo leyó el indizador. |
| `DateCreated`, `DateModified`, `DateAccessed` | Las horas del archivo tal como las copió el indizador (UTC). |
| `ItemDate` | `System_ItemDate`: la fecha propia del elemento, como la hora de envío de un mensaje o la fecha de captura de una foto; en un archivo, normalmente su hora de modificación con precisión de segundos. |
| `GatherTime` | `System_Search_GatherTime`: cuándo leyó el indizador el elemento (UTC). |
| `GatherLastModified` | El `LastModified` de la fila del recopilador: la hora de modificación del elemento cuando el rastreador lo puso en cola (UTC). Cero o un tick indica una hora sin definir y solo se conserva en los datos originales del recopilador. |
| `Title`, `Author` | `System_Title` y `System_Author`. |
| `AutoSummary` | `System_Search_AutoSummary`: el comienzo del texto del elemento. |
| `CompName` | `System_ComputerName`: el equipo al que pertenece el índice. |
| `TargetURL`, `DateVisited` | La URL y la hora de visita de un elemento del historial de Internet Explorer (`System_Link_TargetUrl`, `System_Link_DateVisited`). |
| `ActivityApp`, `ActivityText`, `ActivityContentURI`, `ActivityStartTime`, `ActivityEndTime` | Un elemento del historial de actividades de Windows 10 (`System_Activity_*`, `System_ActivityHistory_*`). |
| `User`, `UserSource` | El perfil nombrado en la ruta del elemento, y de qué ruta se leyó (`ItemPath`, `ItemURL` o `GatherPath`). Vacío fuera de un perfil. |
| `ScopeID`, `SDID` | Los identificadores de ámbito y de descriptor de seguridad de la fila del recopilador. |
| `CrawlNumber` | El `CrawlNumberCrawled` de la fila del recopilador. |
| `GatherFlags` | Los `TransactionFlags` de la fila del recopilador, como número de 32 bits con signo en ambos formatos. |
| `Priority` | La prioridad de rastreo de un elemento todavía en cola. ESE la marca como NULL en cuanto el elemento se rastrea, por lo que está vacía en la mayoría de los elementos. |
| `PropertyCount` | Cuántas propiedades contiene el almacén de propiedades para el elemento. |
| `OtherProperties` | Todas las demás propiedades, como `Name=Value` separadas por `; `. |
| `SourceFile` | La base de datos leída, relativa al directorio de entrada, o su nombre con `-f`. En el índice SQLite, `Windows.db`, o `Windows-gather.db` cuando se lee sola. |
| `Problems` | Valores que no se decodificaron, horas que no son horas, filas duplicadas y daños. No lo suprima. Consulte las advertencias de la base de datos sobre archivos WAL ausentes y tramas omitidas. Que falte el WAL puede ser normal tras un punto de control. |

JSON y JSONL conservan los mismos campos con valores tipados: los números siguen siendo números y los valores ausentes son
`null`. En lugar de `OtherProperties` tienen `Properties`, cada propiedad del elemento con su nombre, su
identificador numérico, su tipo (el tipo de columna ESE, o el tipo de variante como `VT_LPWSTR` o `VT_FILETIME` en
el índice SQLite) y su valor, y en el caso de una hora su número bruto de ticks FILETIME junto a la hora que
representa. `Gather` contiene las columnas de la fila del recopilador.

## Comportamiento en la línea de tiempo { #timeline-behavior }

`auto-parse` guarda los registros de ambos formatos como `FileExistence/WindowsSearch.csv` (o `.json`/`.jsonl`) y
los añade a la línea de tiempo combinada de `-j`. `super-timeline` genera eventos a partir de `DateCreated`, `DateModified` y
`DateAccessed` (las horas del archivo tal como las registró Windows Search), de `GatherTime` (cuándo se indizó el
elemento), del `DateVisited` de un elemento del historial de Internet Explorer y de `ActivityStartTime` y
`ActivityEndTime` de una actividad. `GatherLastModified` solo se convierte en evento en un elemento para el que el
almacén de propiedades no contiene ninguna hora de modificación. Un elemento sin ninguna de estas horas permanece en
la salida analizada y se cuenta como sin hora.

## Estrategia de investigación { #investigation-strategy }

1. Filtre `Store` por `file` y busque en `ItemPath`, `Name` y `AutoSummary` los archivos, nombres y palabras del
   caso. El índice nombra archivos que desde entonces se eliminaron.
2. Lea `GatherTime` como la última hora en que el archivo existía con los metadatos registrados, y `DateModified`
   como su hora de modificación en ese momento.
3. Use `FileOwner` y `User` para asociar un archivo a una cuenta, y confírmelo después con `$MFT`, el Diario USN
   y `$Secure:$SDS`.
4. Para el correo electrónico (`Store` `mapi`) y el historial de Internet Explorer (`iehistory`), pivote hacia los
   archivos de Outlook y la WebCache para obtener los registros completos.
5. Compare el índice entre equipos: `CompName` nombra el equipo al que pertenece el índice, y un índice recopilado
   de una imagen nombra los archivos de esa imagen.

## Versiones probadas { #tested-versions }

Las pruebas usan índices públicos con resultados que otras herramientas leyeron de forma independiente:

- El índice de Windows 7 de plaso (`SystemIndex_0A`), cotejado con `esedbexport` de libyal, incluidas las
  codificaciones de cadenas de Windows 7.
- El índice de Windows 10 de DFIRArtifactMuseum, dejado sucio, cotejado con SIDR de Stroz Friedberg, y su índice
  de Windows 11 (revisión 200 del formato ESE), cotejado con `esedbexport`.
- El índice SQLite de Windows 11 22H2 de DFIRArtifactMuseum, cotejado con el módulo `sqlite3` de Python y con una
  decodificación independiente de cada valor (los 572 elementos y los 20 646 valores), y con el complemento `search`
  de dissect.target de Fox-IT.
- Un par SQLite sintético cuyas filas más recientes solo están en sus registros de escritura anticipada, con valores
  que no se ajustan a sus tipos.
- Bases de datos truncadas, vacías o de otro tipo.

## Más información { #further-details }

- [Microsoft: información general sobre Windows Search](https://learn.microsoft.com/en-us/windows/win32/search/-search-3x-wds-overview)
- [Microsoft: Extensible Storage Engine](https://learn.microsoft.com/en-us/windows/win32/extensible-storage-engine/extensible-storage-engine)
- [SQLite: formato de archivo de base de datos](https://www.sqlite.org/fileformat2.html)
- [Microsoft: PROPVARIANT y sus tipos de variante](https://learn.microsoft.com/en-us/windows/win32/api/propidlbase/ns-propidlbase-propvariant)
- [libesedb: formato de archivo de las bases de datos ESE](https://github.com/libyal/libesedb/blob/main/documentation/Extensible%20Storage%20Engine%20%28ESE%29%20Database%20File%20%28EDB%29%20format.asciidoc)
- [esedb-kb: Windows Search](https://github.com/libyal/esedb-kb/blob/main/documentation/Windows%20Search.asciidoc)
- [Stroz Friedberg: SIDR](https://github.com/strozfriedberg/sidr)
- [Microsoft: código fuente de Extensible Storage Engine](https://github.com/microsoft/Extensible-Storage-Engine)
