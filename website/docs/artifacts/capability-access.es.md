# Capability Access Manager (CapabilityAccessManager.db) { #capability-access-manager-capabilityaccessmanagerdb }

## Qué registran las bases de datos { #what-the-databases-record }

La configuración de privacidad de Windows decide qué aplicaciones pueden usar la cámara, el micrófono, la ubicación
y otras funcionalidades sensibles. El servicio Capability Access Manager (`camsvc`) la aplica y, en las versiones
recientes de Windows 11, registra cada uso en una base de datos SQLite:

- **`CapabilityAccessManager.db`** guarda una fila por cada uso de una funcionalidad, ya sea por parte de una
  aplicación empaquetada (`PackagedUsageHistory`, con su nombre de familia del paquete) o de un programa de
  escritorio (`NonPackagedUsageHistory`, con su ruta, su descripción de archivo y el SHA-1 del archivo), con el SID
  del usuario y las horas de inicio y de fin. También guarda los programas que solicitaron una funcionalidad
  mientras estaba desactivada para todos (`NonPackagedGlobalPromptHistory`, `PackagedGlobalPromptHistory`) y los
  identificadores de archivo y de programa vistos para cada ruta de programa (`NonPackagedIdentityRelationship`).
  Todos los demás valores están en tablas de consulta (`Capabilities`, `BinaryFullPaths`, `Users`, `AppNames` y
  otras), y las filas contienen los identificadores.
- **`CapabilityConsentStorage.db`** guarda la configuración de privacidad: el interruptor de todo el equipo
  (`SystemGlobal`), el interruptor de cada usuario (`UserGlobal`), el interruptor de cada usuario para las
  aplicaciones de escritorio (`ClassicGlobal`) y la configuración de cada usuario para cada aplicación empaquetada
  (`App`).

En una máquina virtual de laboratorio (Windows 11, compilación 26300), Windows escribió una fila de uso solo cuando
el uso terminó, una fila por uso: un programa que usó la ubicación dos veces obtuvo dos filas. Un uso que seguía en
curso cuando se copió la base de datos no está en ella.

<span class="evidence-strength">Mejor conclusión:</span> el programa de esta ruta, o la aplicación empaquetada, usó
la funcionalidad entre las horas de inicio y de fin, con el SID del usuario. La fila no dice qué hizo el programa
con la cámara, el micrófono o la ubicación, ni quién estaba frente al teclado.

### Las claves ConsentStore del Registro { #the-registrys-consentstore-keys }

La misma configuración está en el Registro, en
`Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\<capability>`: en `HKLM` para todo
el equipo y, en el `NTUSER.DAT` de cada usuario, para el interruptor del usuario, con una subclave `NonPackaged` para las
aplicaciones de escritorio y una subclave por familia de paquete. Su `Value` es `Allow`, `Deny` o `Prompt`, los
valores 1, 2 y 3 de la base de datos. Antes de que existiera la base de datos, Windows solo guardaba allí el último
uso de cada aplicación, como FILETIME en los valores `LastUsedTimeStart` y `LastUsedTimeStop` de una subclave por
familia de paquete o por ruta de programa de escritorio (con `#` en lugar de `\`).

`parse-sqlite capability-access` no lee las claves `ConsentStore`. Léalas con
[`parse-registry read`](registry.md):

```bash
juntei parse-registry read -f NTUSER.DAT --key-regex 'CapabilityAccessManager\\ConsentStore' \
  --qword-as-filetime -o consentstore.csv
```

## Ubicación y recopilación { #location-and-collection }

```text
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db-wal
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityAccessManager.db-shm
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db-wal
C:\ProgramData\Microsoft\Windows\CapabilityAccessManager\CapabilityConsentStorage.db-shm
```

Un único par de bases de datos contiene a todos los usuarios del equipo. Están en el modo de registro de escritura
anticipada (WAL) de SQLite y el servicio las mantiene abiertas. En la máquina virtual de laboratorio, todas las
filas de la prueba estaban solo en `CapabilityAccessManager.db-wal`: sin él, el archivo de la base de datos tenía
las tablas vacías. Recopile siempre los archivos `-wal`; los archivos `-shm` son solo un índice del WAL y no se
necesitan. El servicio mantiene los archivos abiertos, así que cópielos desde una instantánea de volumen o con una
herramienta de recopilación que lea archivos bloqueados. La entrada de directorio y `auto-parse` leen las dos bases
de datos a cualquier profundidad, junto con los archivos que las acompañan; utilice `-f` para una sola base de
datos.

## Precauciones para el analista { #analyst-cautions }

- Las horas son FILETIME en UTC. `StartTime` es cuándo empezó el uso y `StopTime`, cuándo terminó;
  `DurationSeconds` es la diferencia. Un fin anterior al inicio se conserva y se nombra en `Problems`.
- Una fila se escribe cuando termina el uso. Un programa que seguía grabando cuando se recopiló el equipo no tiene
  fila para ese uso, y es posible que un programa que terminó de forma abrupta tampoco la tenga.
- `AccessBlocked` 1 marca un uso que la configuración bloqueó: en las pruebas, una fila así solo tiene hora de fin
  y no tiene duración.
- Un uso como SYSTEM, como el de un servicio, tiene `UserSid` 0 en la base de datos de la máquina virtual de
  laboratorio, por lo que su registro no tiene SID de usuario; el nombre de un servicio está en `ServiceName` cuando
  Windows lo escribió. Los SID conocidos se nombran en `User`; el SID de una cuenta local o de dominio no se
  resuelve a un nombre, porque la base de datos no lo contiene.
- `AppName` es la descripción de archivo del programa, tal como Windows la leyó del archivo; puede estar cambiada
  en un archivo renombrado o falsificado. `SHA1` (de `FileID`) identifica el archivo que se ejecutó.
- Una fila de aviso global significa que el programa pidió acceso mientras la funcionalidad estaba desactivada para
  todos. En la máquina virtual de laboratorio, una solicitud hecha mientras la ubicación estaba desactivada para
  todo el equipo escribió una fila sin `ShownTime`: no se mostró ningún aviso.
- Denegar el acceso a las aplicaciones de escritorio no impidió que un programa lo solicitara: en la máquina
  virtual de laboratorio, la solicitud solo escribió las cadenas del programa en las tablas de consulta, sin fila de
  uso ni de aviso.
- `Label`, `Context`, `AccessGUID` y `ProgramID` se conservan tal como están almacenados. Su significado no está
  documentado; valían 0 en los usos de la máquina virtual de laboratorio. `ProgramID` tiene la forma de los
  identificadores de programa de Amcache.
- Las tablas cuyo nombre termina en `WithConsentID` y `ShowGlobalPrompts` estaban vacías en la máquina virtual de
  laboratorio: sus valores se conservan como números, sin ámbito ni nombre de configuración.
- El archivo `-wal` conserva versiones anteriores de las páginas. Las filas eliminadas que sobreviven allí o en el
  espacio libre se recuperan con `Status` `Deleted`, una confianza y el lugar donde se encontraron. No se escriben
  las versiones anteriores de filas que siguen en las tablas, como una configuración antes de cambiar. Los
  registros recuperados (carving) cuyos valores no caben en la tabla (reconstruidos a partir de la forma de la
  tabla) se omiten y se cuentan entre los problemas de la base de datos.

## Análisis con Juntei { #parse-with-juntei }

```text
Usage: juntei parse-sqlite capability-access <INPUT> [OPTIONS]

Input:
  -d, --directory <DIR>  Directory to search recursively for CapabilityAccessManager.db and
                         CapabilityConsentStorage.db
  -f, --file <FILE>      File path to one of the databases (its -wal file next to it is read too)

Output:
  -o, --output <FILE>       Save every record to this file
  -t, --output-type <TYPE>  csv (default), json or jsonl
  -C, --clobber             Overwrite the output file when saving
```

```bash
juntei parse-sqlite capability-access -d CapabilityAccessManager -o capability-access.csv
juntei parse-sqlite capability-access -f CapabilityAccessManager.db -t jsonl \
  | jq 'select(.RecordType == "Usage") | {StartTime, StopTime, Capability, BinaryPath, PackageFamilyName, UserSID}'
```

CSV es el formato de archivo predeterminado. Con `-t csv`, `-t json` o `-t jsonl` y sin `-o`, los registros se
escriben en stdout. Sin ninguna de las dos opciones, solo se muestra un resumen. Añada `-C` para sobrescribir una
salida existente. La salida nunca se escribe sobre las bases de datos ni sobre sus archivos `-wal` o `-shm`, ni
siquiera con `-C`.

Juntei lee las bases de datos sin SQLite y sin modificarlas, aplicando los frames confirmados de cada archivo
`-wal` como lo haría SQLite. Escribe un registro por cada fila de uso, de aviso y de identidad y por cada
configuración, con cada identificador sustituido por el valor de su tabla de consulta, y después las filas
eliminadas recuperadas. Las tablas y las columnas se localizan por su nombre, por lo que también se lee el esquema
anterior (sin las columnas `Context` y `BinaryName` ni las tablas `PackagedGlobalPromptHistory` y `BinaryNames`);
las columnas que no interpreta conservan sus valores en `OtherColumns`.

El resumen cuenta las bases de datos (y a cuántas se les aplicó un archivo `-wal`), los usos, los usos por
funcionalidad, las aplicaciones y los programas, los SID de usuario, los usos bloqueados, el intervalo de horas de
uso, las filas de aviso y de identidad, las configuraciones, las filas eliminadas recuperadas, las filas de frames
del registro sin confirmar o no válidos y los problemas. Una base de datos cuyo archivo `-wal` falta, no se puede
leer o está dañado se notifica y se lee en la medida de lo posible. Un archivo con uno de esos nombres que no es
una de estas bases de datos se notifica y se omite; las demás se siguen leyendo.

## Campos de salida { #output-fields }

| Campo | Interpretación |
|---|---|
| `SourceFile` | La base de datos leída, relativa al directorio de entrada, o su nombre con `-f`. |
| `RecordType` | `Usage` (un uso de una funcionalidad), `GlobalPrompt` (una solicitud hecha mientras la funcionalidad estaba desactivada para todos), `Identity` (los identificadores de archivo y de programa de una ruta de programa) o `Consent` (una configuración de privacidad). |
| `Table` | La tabla en la que está la fila. |
| `Status` | `Live` identifica filas actuales y `Deleted` filas eliminadas recuperadas. `Uncommitted` marca las filas de una transacción sin confirmar e `InvalidWAL`, las de una trama de registro no válida. Ambas categorías se conservan en la exportación y se excluyen del recuento de eliminaciones y de `super-timeline`. |
| `StartTime`, `StopTime` | Cuándo empezó y terminó el uso (UTC), a partir de `LastUsedTimeStart` y `LastUsedTimeStop`. Vacíos cuando valen 0. |
| `DurationSeconds` | `StopTime` menos `StartTime`, en segundos, cuando ambos están establecidos y el fin no es anterior al inicio. |
| `ShownTime` | El `ShownTime` de una fila de aviso (UTC): cuándo se mostró el aviso. Vacío cuando vale 0 (no se mostró ningún aviso). |
| `LastObservedTime` | El `LastObservedTime` de una fila de identidad (UTC). |
| `Capability` | La funcionalidad, con el nombre que le da Windows: `webcam`, `microphone`, `location`, `humanPresence`, `systemAIModels` y otras. |
| `AppType` | `Packaged` (una aplicación empaquetada) o `NonPackaged` (un programa de escritorio). |
| `PackageFamilyName` | El nombre de familia del paquete de una aplicación empaquetada. |
| `BinaryPath`, `BinaryName` | La ruta completa de un programa de escritorio; el nombre de archivo del programa en una fila de aviso. |
| `AppName` | El nombre de la aplicación: la descripción de archivo de un programa de escritorio o el nombre para mostrar de una aplicación empaquetada. |
| `ServiceName` | El servicio que usó la funcionalidad, cuando Windows lo escribió. |
| `UserSID`, `User`, `UserSource` | El SID del usuario tal como está almacenado. `User` solo nombra los SID conocidos (`UserSource` `WellKnownSID`); vacío para cualquier otro SID. |
| `AccessBlocked` | 1 cuando la configuración bloqueó el uso, 0 cuando no. |
| `Scope`, `Setting`, `SettingValue` | El ámbito de una configuración (`System`, `User`, `DesktopApps` para todas las aplicaciones de escritorio del usuario, `App` para una aplicación empaquetada), su nombre (`Allow`, `Deny`, `Prompt`) y su número. Los demás números no tienen nombre. |
| `ConsentID` | El identificador de consentimiento de una fila de las tablas `WithConsentID`. |
| `FileID`, `SHA1` | El identificador del archivo del programa (`0000` seguido del SHA-1 del archivo) y ese SHA-1. |
| `ProgramID`, `AccessGUID`, `Label`, `Context` | Tal como están almacenados; en las columnas de identificadores, vacíos cuando valen 0. |
| `RowID` | El identificador de la fila en su tabla. Las tablas de configuración no tienen identificador de fila. |
| `OtherColumns` | Columnas de la fila que no se interpretan, con sus valores. |
| `Confidence`, `RecoveredFrom`, `LostColumns` | En una fila recuperada: con qué seguridad se asocia a su tabla, dónde se encontró su registro (página, desplazamiento, espacio libre o un frame anterior del `-wal`) y las columnas cuyos valores se perdieron. |
| `Problems` | Identificadores que no están en su tabla de consulta, horas que no son horas, un fin anterior al inicio y daños. No lo suprima. |

Una hora que no es un FILETIME posterior a 1980 se omite de su campo y se nombra en `Problems`. JSON y JSONL tienen
los mismos campos en el mismo orden con valores tipados: los números siguen siendo números y los valores ausentes
son `null`. `OtherColumns` es un objeto y `LostColumns`, una lista.

## Comportamiento en la línea de tiempo { #timeline-behavior }

`auto-parse` guarda los registros como `ProcessExecution/CapabilityAccess.csv` (o `.json`/`.jsonl`) y los añade a
la línea de tiempo combinada de `-j`. `super-timeline` genera un evento por cada hora de un uso:

| Campo | Evento |
|---|---|
| `StartTime` | `Capability use started (<capability>)` |
| `StopTime` | `Capability use stopped (<capability>)` |

Ambos son `recorded_activity`. La ruta del evento es la ruta del programa o, si no la hay, el nombre de familia del
paquete; su usuario es el nombre conocido o, si no lo hay, el SID. Los registros de avisos, de identidades y de
configuración permanecen solo en la salida analizada.

## Estrategia de investigación { #investigation-strategy }

1. Filtre `RecordType` por `Usage` y ordene por `StartTime`: qué programas usaron la cámara, el micrófono o la
   ubicación durante el incidente, durante cuánto tiempo y con qué SID.
2. Busque programas de escritorio en carpetas inusuales (`Users\<name>\AppData`, `ProgramData`, `Temp`) y
   herramientas de acceso remoto que usen el micrófono o la cámara. Compare `SHA1` con Amcache y con archivos
   conocidos.
3. Lea los registros `Consent` para conocer la configuración en el momento de la recopilación, y los registros
   `GlobalPrompt` para conocer los programas que pidieron acceso mientras estaba desactivado.
4. Revise las filas con `Status` `Deleted`: usos más antiguos que Windows eliminó de las tablas.
5. Corrobore con [Prefetch](prefetch.md), [BAM](bam.md), [Amcache](amcache.md), [SRUM](srum.md) y los eventos de
   creación de procesos.

## Versiones probadas { #tested-versions }

- Las bases de datos de una máquina virtual de laboratorio con Windows 11, compilación 26300 (versiones de esquema
  1538 y 257): usos de la ubicación por PowerShell y por un programa de prueba, como usuario y como SYSTEM, una
  solicitud hecha mientras la ubicación estaba desactivada y 14 configuraciones comprobadas con las claves
  `ConsentStore` del Registro. Las filas se reconstruyen en las definiciones de tabla de la máquina virtual, todas
  en los archivos `-wal`, como en la máquina virtual.
- Bases de datos sintéticas: todas las tablas, aplicaciones empaquetadas, referencias que no apuntan a nada, un uso
  bloqueado, el uso de un servicio, filas eliminadas y sin confirmar, el esquema anterior (1537), y archivos
  dañados, ausentes y ajenos.
- La base de datos de prueba de dissect.target (usos de Edge y de Grabadora de sonido), usada localmente: los
  valores coinciden con su prueba.

Los resultados se compararon con una lectura independiente del módulo `sqlite3` de Python. Consulte
[Validación de analizadores](../resources/validation.md#capability-access-manager).

## Más información { #further-details }

- [Microsoft — Policy CSP: Privacy (la configuración de acceso de las aplicaciones por funcionalidad)](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy)
- [SQLite — registro de escritura anticipada](https://www.sqlite.org/wal.html)
- [dissect.target — plugin de Capability Access Manager](https://github.com/fox-it/dissect.target/blob/main/dissect/target/plugins/os/windows/cam.py)
